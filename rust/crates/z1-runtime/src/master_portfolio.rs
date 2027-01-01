//! 3-Tier Portfolio Registry & Analytics Engine (`Grand Total -> Master Portfolio -> Sub-Account`).
//!
//! Wraps existing isolated `EngineSlot` SQLite WAL ledgers without modifying legacy trade tables:
//! - Enforces capital conservation (`Σ non-archived sleeve capital <= master.capital_usd`)
//! - Enforces asset-scoped O12 risk budgets (`Σ non-archived sleeve O12 <= master.o12_cap_usd`)
//! - Preserves archived sleeve history (`status = ARCHIVED`, `allocated_capital = 0`) inside
//!   Master Portfolio and Grand Total rollups with zero double-counting on Resume vs Fresh Start.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Datelike, SecondsFormat, Utc};
use ledger_store::{EquitySnapshotRow, LedgerStore, LotRecord};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use trading_core::ProductType;

use crate::config::{RuntimeConfig, StrategyModel};
use crate::engine::validate_o12_loss_cap;
use crate::server::EngineSlot;

const MANIFEST_FILENAME: &str = "portfolio_manifest.json";
const MANIFEST_SCHEMA_VERSION: u32 = 2;
const MAX_CURVE_POINTS: usize = 240;

fn utc_now_str() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn round_dp(val: f64, decimals: i32) -> f64 {
    if !val.is_finite() {
        return 0.0;
    }
    let factor = 10_f64.powi(decimals);
    (val * factor).round() / factor
}

fn product_type_str(pt: ProductType) -> &'static str {
    match pt {
        ProductType::UsdM => "USD_M",
        ProductType::CoinM { .. } => "COIN_M",
    }
}

fn master_id_for(symbol: &str, pt: ProductType) -> String {
    let upper = symbol.trim().to_ascii_uppercase();
    let base = upper
        .strip_suffix("USDC")
        .or_else(|| upper.strip_suffix("USDT"))
        .or_else(|| upper.strip_suffix("USD_PERP"))
        .unwrap_or(&upper);
    let clean: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    let suffix = if pt.is_coin_m() && clean != "sol" {
        "_coinm"
    } else {
        ""
    };
    format!("master_{clean}{suffix}")
}

fn master_label_for(symbol: &str, pt: ProductType) -> String {
    let upper = symbol.trim().to_ascii_uppercase();
    let base = upper
        .strip_suffix("USDC")
        .or_else(|| upper.strip_suffix("USDT"))
        .or_else(|| upper.strip_suffix("USD_PERP"))
        .unwrap_or(&upper);
    let kind = if pt.is_coin_m() { "COIN-M" } else { "USD-M" };
    format!("Master {base} ({kind})")
}

fn model_tag_and_label(cfg: &RuntimeConfig, fallback_label: &str) -> (String, String) {
    if cfg.product_type.is_coin_m() {
        return ("B428".into(), "B-428".into());
    }
    if let Some(m) = cfg.active_eth_model() {
        return (m.tag().into(), m.label().into());
    }
    let tag = LedgerStore::model_tag(&cfg.signal_spec);
    if tag == "B428" {
        return ("B428".into(), "B-428".into());
    }
    if let Some(m) = StrategyModel::parse(&tag) {
        return (m.tag().into(), m.label().into());
    }
    let clean_tag = if tag.is_empty() {
        fallback_label.replace('-', "")
    } else {
        tag
    };
    (clean_tag, fallback_label.to_string())
}

fn notional_usd(qty: f64, price: f64, contract_size_usd: Option<f64>) -> f64 {
    match contract_size_usd {
        Some(cs) if cs.is_finite() && cs > 0.0 => qty * cs,
        _ => qty * price,
    }
}

fn parse_rfc3339_ms(ts: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(ts)
        .ok()
        .map(|dt| dt.timestamp_millis())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SleeveStatus {
    Active,
    DrainOnly,
    Paused,
    Archived,
}

impl SleeveStatus {
    #[must_use]
    pub const fn is_archived(self) -> bool {
        matches!(self, Self::Archived)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterPortfolioRecord {
    pub master_id: String,
    pub label: String,
    pub symbol: String,
    pub product_type: String,
    pub contract_size_usd: Option<f64>,
    pub qty_unit: String,
    pub capital_usd: f64,
    pub o12_cap_usd: f64,
    pub zone_low: f64,
    pub zone_high: f64,
    pub created_utc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SleeveRecord {
    pub sleeve_id: String,
    pub master_id: String,
    pub label: String,
    pub model_id: String,
    pub model_label: String,
    pub symbol: String,
    pub product_type: String,
    pub contract_size_usd: Option<f64>,
    pub status: SleeveStatus,
    pub slot_id: Option<String>,
    pub preferred_slot_id: Option<String>,
    pub client_prefix: String,
    pub archive_db_path: Option<String>,
    pub allocated_capital_usd: f64,
    pub historical_capital_usd: f64,
    pub max_open_qty: f64,
    pub o12_cap_usd: f64,
    pub size_multiplier: f64,
    pub created_utc: String,
    pub archived_utc: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CashflowKind {
    OpeningBalance,
    Deposit,
    WithdrawPrincipal,
    WithdrawProfit,
    TransferOut,
    TransferIn,
}

impl CashflowKind {
    #[must_use]
    pub fn parse_user_kind(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "DEPOSIT" => Some(Self::Deposit),
            "WITHDRAW_PRINCIPAL" => Some(Self::WithdrawPrincipal),
            "WITHDRAW_PROFIT" => Some(Self::WithdrawProfit),
            _ => None,
        }
    }

    #[must_use]
    pub const fn principal_delta(self, amount_usd: f64) -> f64 {
        match self {
            Self::OpeningBalance | Self::Deposit | Self::TransferIn => amount_usd,
            Self::WithdrawPrincipal | Self::TransferOut => -amount_usd,
            Self::WithdrawProfit => 0.0,
        }
    }

    /// Signed external cashflow affecting TWR sub-period boundary (excluding OpeningBalance).
    /// Set `include_transfers = true` for Master Portfolio scope, `false` for Grand Total scope.
    #[must_use]
    pub const fn twr_flow_delta(self, amount_usd: f64, include_transfers: bool) -> f64 {
        match self {
            Self::OpeningBalance => 0.0,
            Self::Deposit => amount_usd,
            Self::WithdrawPrincipal | Self::WithdrawProfit => -amount_usd,
            Self::TransferIn => {
                if include_transfers {
                    amount_usd
                } else {
                    0.0
                }
            }
            Self::TransferOut => {
                if include_transfers {
                    -amount_usd
                } else {
                    0.0
                }
            }
        }
    }

    #[must_use]
    pub const fn nav_delta(self, amount_usd: f64) -> f64 {
        match self {
            Self::OpeningBalance | Self::Deposit | Self::TransferIn => amount_usd,
            Self::WithdrawPrincipal | Self::WithdrawProfit | Self::TransferOut => -amount_usd,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TransferEndpoint {
    MasterReserve(String),
    Sleeve(String),
}

impl TransferEndpoint {
    pub fn parse(kind: &str, id: &str) -> Result<Self, String> {
        let clean_id = id.trim();
        if clean_id.is_empty() {
            return Err("กรุณาระบุรหัสพอร์ตหรือ Sub-Account".into());
        }
        match kind.trim().to_ascii_uppercase().as_str() {
            "MASTER" | "MASTER_RESERVE" | "RESERVE" => {
                Ok(Self::MasterReserve(clean_id.to_string()))
            }
            "SLEEVE" | "SUB_ACCOUNT" | "BOT" => Ok(Self::Sleeve(clean_id.to_string())),
            _ => Err("ประเภทบัญชีต้องเป็น MASTER_RESERVE หรือ SLEEVE".into()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TransferResult {
    pub transfer_kind: String,
    pub cross_master: bool,
    pub amount_usd: f64,
    pub from_master_id: String,
    pub to_master_id: String,
    pub from_sleeve_id: Option<String>,
    pub to_sleeve_id: Option<String>,
    pub transfer_group_id: Option<String>,
    pub entries: Vec<CashflowEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashflowEntry {
    pub entry_id: String,
    pub master_id: String,
    pub kind: CashflowKind,
    pub amount_usd: f64,
    pub effective_utc: String,
    pub recorded_utc: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub transfer_group_id: Option<String>,
    #[serde(default)]
    pub counterparty_master_id: Option<String>,
    #[serde(default)]
    pub master_pnl_at_effective_usd: Option<f64>,
    #[serde(default)]
    pub grand_pnl_at_effective_usd: Option<f64>,
    #[serde(default)]
    pub voided: bool,
    #[serde(default)]
    pub voided_utc: Option<String>,
    #[serde(default)]
    pub void_reason: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct MasterCashflowTotals {
    opening_capital_usd: f64,
    total_deposits_usd: f64,
    principal_withdrawn_usd: f64,
    transfer_in_usd: f64,
    transfer_out_usd: f64,
    net_principal_usd: f64,
    profit_withdrawn_usd: f64,
    active_entries_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioManifest {
    pub schema_version: u32,
    pub masters: Vec<MasterPortfolioRecord>,
    pub sleeves: Vec<SleeveRecord>,
    #[serde(default)]
    pub cashflow_ledger: Vec<CashflowEntry>,
}

impl Default for PortfolioManifest {
    fn default() -> Self {
        Self {
            schema_version: MANIFEST_SCHEMA_VERSION,
            masters: Vec::new(),
            sleeves: Vec::new(),
            cashflow_ledger: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BinancePmHealth {
    pub logged_in: bool,
    pub fresh: bool,
    pub equity_usd: f64,
    pub uni_mmr: f64,
    pub gross_exposure_usd: f64,
    pub gross_leverage: f64,
    pub max_gross_leverage: f64,
    pub snapshot_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct CurvePoint {
    ts: String,
    ts_ms: i64,
    cum_pnl_usd: f64,
}

#[derive(Debug, Clone)]
struct ClosedEvent {
    ts: String,
    ts_ms: i64,
    week: String,
    day: String,
    pnl_usd: f64,
    volume_usd: f64,
    hold_hours: Option<f64>,
}

#[derive(Debug, Clone, Default)]
struct MonthlyVolumeAccum {
    buy_turnover_usdc: f64,
    sell_turnover_usdc: f64,
    buy_vol_qty: f64,
    sell_vol_qty: f64,
    total_fees_usd: f64,
    matched_trade_count: usize,
    maker_trade_count: usize,
}

#[derive(Debug, Clone)]
struct SleeveAnalyticsInput {
    is_archived: bool,
    is_benchmark_source: bool,
    realized_pnl_usd: f64,
    closed_events: Vec<ClosedEvent>,
    snapshots: Vec<EquitySnapshotRow>,
    buy_turnover_usdc: f64,
    sell_turnover_usdc: f64,
    buy_vol_qty: f64,
    sell_vol_qty: f64,
    total_fees_usd: f64,
    matched_trade_count: usize,
    maker_trade_count: usize,
    monthly_volume: BTreeMap<String, MonthlyVolumeAccum>,
}

#[derive(Debug, Clone)]
struct SleeveStats {
    realized_pnl_usd: f64,
    unrealized_pnl_usd: f64,
    net_pnl_usd: f64,
    total_fees_usd: f64,
    closed_lots: usize,
    winning_lots: usize,
    win_rate_pct: f64,
    avg_pnl_per_lot: f64,
    avg_hold_hours: f64,
    open_lots: usize,
    open_buy_lots: usize,
    open_qty: f64,
    pending_buy_qty: f64,
    pending_buy_usd: f64,
    inventory_cost_usd: f64,
    open_notional_usd: f64,
    o12_used_usd: f64,
    max_drawdown_usd: f64,
    max_drawdown_pct: f64,
    last_trade_utc: String,
    curve: Vec<CurvePoint>,
    closed_events: Vec<ClosedEvent>,
    snapshots: Vec<EquitySnapshotRow>,
    buy_turnover_usdc: f64,
    sell_turnover_usdc: f64,
    buy_vol_qty: f64,
    sell_vol_qty: f64,
    matched_trade_count: usize,
    maker_trade_count: usize,
    monthly_volume: BTreeMap<String, MonthlyVolumeAccum>,
    last_price: f64,
    running: bool,
    drain_only: bool,
    ws_connected: bool,
    entry_gate_reason: String,
    kill_switch: String,
}

impl Default for SleeveStats {
    fn default() -> Self {
        Self {
            realized_pnl_usd: 0.0,
            unrealized_pnl_usd: 0.0,
            net_pnl_usd: 0.0,
            total_fees_usd: 0.0,
            closed_lots: 0,
            winning_lots: 0,
            win_rate_pct: 0.0,
            avg_pnl_per_lot: 0.0,
            avg_hold_hours: 0.0,
            open_lots: 0,
            open_buy_lots: 0,
            open_qty: 0.0,
            pending_buy_qty: 0.0,
            pending_buy_usd: 0.0,
            inventory_cost_usd: 0.0,
            open_notional_usd: 0.0,
            o12_used_usd: 0.0,
            max_drawdown_usd: 0.0,
            max_drawdown_pct: 0.0,
            last_trade_utc: String::new(),
            curve: Vec::new(),
            closed_events: Vec::new(),
            snapshots: Vec::new(),
            buy_turnover_usdc: 0.0,
            sell_turnover_usdc: 0.0,
            buy_vol_qty: 0.0,
            sell_vol_qty: 0.0,
            matched_trade_count: 0,
            maker_trade_count: 0,
            monthly_volume: BTreeMap::new(),
            last_price: 0.0,
            running: false,
            drain_only: false,
            ws_connected: false,
            entry_gate_reason: "ARCHIVED".into(),
            kill_switch: "Normal".into(),
        }
    }
}

pub struct PortfolioRegistry {
    manifest_path: Option<PathBuf>,
    manifest: Mutex<PortfolioManifest>,
}

impl PortfolioRegistry {
    /// Load `<primary_data_dir>/portfolio_manifest.json` or auto-migrate cleanly from the
    /// existing mounted `EngineSlot`s on first boot without losing any historical trades.
    #[must_use]
    pub fn load_or_bootstrap(slots: &[Arc<EngineSlot>]) -> Arc<Self> {
        let manifest_path = slots.first().and_then(|primary| {
            let eng = primary.engine.lock().expect("engine mutex");
            let db_path = eng.ledger.db_path();
            if db_path.as_os_str() == ":memory:" {
                return None;
            }
            db_path.parent().map(|p| p.join(MANIFEST_FILENAME))
        });

        let mut loaded = manifest_path
            .as_ref()
            .filter(|p| p.is_file())
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<PortfolioManifest>(&raw).ok());

        let registry = if let Some(ref mut manifest) = loaded {
            reconcile_manifest_with_slots(manifest, slots);
            Arc::new(Self {
                manifest_path,
                manifest: Mutex::new(manifest.clone()),
            })
        } else {
            let manifest = bootstrap_from_slots(slots);
            Arc::new(Self {
                manifest_path,
                manifest: Mutex::new(manifest),
            })
        };
        let _ = registry.persist();
        registry
    }

    pub fn manifest_snapshot(&self) -> PortfolioManifest {
        self.manifest
            .lock()
            .expect("portfolio manifest mutex")
            .clone()
    }

    fn persist_locked(
        manifest_path: Option<&Path>,
        manifest: &PortfolioManifest,
    ) -> Result<(), String> {
        let Some(path) = manifest_path else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Cannot create manifest dir: {e}"))?;
        }
        let body = serde_json::to_string_pretty(manifest)
            .map_err(|e| format!("Cannot serialize portfolio manifest: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, body).map_err(|e| format!("Cannot write manifest tmp: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Cannot commit portfolio manifest: {e}")
        })?;
        Ok(())
    }

    pub fn persist(&self) -> Result<(), String> {
        let guard = self.manifest.lock().expect("portfolio manifest mutex");
        Self::persist_locked(self.manifest_path.as_deref(), &guard)
    }

    /// Find the active/non-archived sleeve mounted on `slot_id`.
    #[must_use]
    pub fn sleeve_for_slot(&self, slot_id: &str) -> Option<SleeveRecord> {
        let guard = self.manifest.lock().expect("portfolio manifest mutex");
        guard
            .sleeves
            .iter()
            .find(|s| !s.status.is_archived() && s.slot_id.as_deref() == Some(slot_id))
            .cloned()
    }

    /// Sync manifest when `POST /api/model` swaps the active strategy model on a mounted ETH slot.
    pub fn sync_slot_model(&self, slot_id: &str, model: StrategyModel) {
        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        if let Some(sleeve) = guard
            .sleeves
            .iter_mut()
            .find(|s| !s.status.is_archived() && s.slot_id.as_deref() == Some(slot_id))
        {
            let prev_default = format!("ETH · {}", sleeve.model_label);
            if sleeve.label == prev_default {
                sleeve.label = format!("ETH · {}", model.label());
            }
            sleeve.model_id = model.tag().into();
            sleeve.model_label = model.label().into();
            let _ = Self::persist_locked(self.manifest_path.as_deref(), &guard);
        }
    }

    /// Sync runtime `running`/`drain_only` status after legacy `/api/start` or `/api/stop`.
    pub fn sync_slot_run_state(&self, slot_id: &str, running: bool, drain_only: bool) {
        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        if let Some(sleeve) = guard
            .sleeves
            .iter_mut()
            .find(|s| !s.status.is_archived() && s.slot_id.as_deref() == Some(slot_id))
        {
            sleeve.status = if drain_only {
                SleeveStatus::DrainOnly
            } else if running {
                SleeveStatus::Active
            } else {
                SleeveStatus::Paused
            };
            let _ = Self::persist_locked(self.manifest_path.as_deref(), &guard);
        }
    }

    /// Sync manifest when legacy `/api/capital` updates a slot's capital base directly.
    pub fn sync_legacy_capital(&self, slot_id: &str, new_capital_usd: f64) {
        if !new_capital_usd.is_finite() || new_capital_usd < 1.0 {
            return;
        }
        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let Some(idx) = guard
            .sleeves
            .iter()
            .position(|s| !s.status.is_archived() && s.slot_id.as_deref() == Some(slot_id))
        else {
            return;
        };
        let master_id = guard.sleeves[idx].master_id.clone();
        guard.sleeves[idx].allocated_capital_usd = round_dp(new_capital_usd, 2);
        guard.sleeves[idx].historical_capital_usd = round_dp(new_capital_usd, 2);
        let allocated_sum: f64 = guard
            .sleeves
            .iter()
            .filter(|s| s.master_id == master_id && !s.status.is_archived())
            .map(|s| s.allocated_capital_usd)
            .sum();
        if let Some(master) = guard.masters.iter_mut().find(|m| m.master_id == master_id) {
            if allocated_sum > master.capital_usd + 1e-6 {
                let delta = round_dp(allocated_sum - master.capital_usd, 2);
                let now = utc_now_str();
                let entry_id = next_cashflow_entry_id(&guard.cashflow_ledger);
                guard.cashflow_ledger.push(CashflowEntry {
                    entry_id,
                    master_id: master_id.clone(),
                    kind: CashflowKind::Deposit,
                    amount_usd: delta,
                    effective_utc: now.clone(),
                    recorded_utc: now,
                    note: "ปรับเพิ่มทุนอัตโนมัติจากคำสั่ง Legacy".into(),
                    transfer_group_id: None,
                    counterparty_master_id: None,
                    master_pnl_at_effective_usd: None,
                    grand_pnl_at_effective_usd: None,
                    voided: false,
                    voided_utc: None,
                    void_reason: None,
                });
                sync_master_capitals_from_ledger(&mut guard);
            }
        }
        let _ = Self::persist_locked(self.manifest_path.as_deref(), &guard);
    }

    /// Sync manifest when legacy `/api/sizing` updates `max_open_qty` or `size_multiplier`.
    pub fn sync_legacy_sizing(
        &self,
        slot_id: &str,
        max_open_qty: f64,
        size_multiplier: f64,
        zone_low: f64,
        zone_high: f64,
    ) {
        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let Some(idx) = guard
            .sleeves
            .iter()
            .position(|s| !s.status.is_archived() && s.slot_id.as_deref() == Some(slot_id))
        else {
            return;
        };
        let master_id = guard.sleeves[idx].master_id.clone();
        guard.sleeves[idx].max_open_qty = round_dp(max_open_qty, 6);
        guard.sleeves[idx].size_multiplier = round_dp(size_multiplier, 2);
        if let Some(master) = guard.masters.iter_mut().find(|m| m.master_id == master_id) {
            if zone_low.is_finite() && zone_low > 0.0 && zone_high > zone_low {
                master.zone_low = round_dp(zone_low, 4);
                master.zone_high = round_dp(zone_high, 4);
            }
        }
        let _ = Self::persist_locked(self.manifest_path.as_deref(), &guard);
    }

    /// Sync manifest when legacy `/api/o12` updates the Master O12 ceiling.
    /// Zero nested locks: never holds `self.manifest` while locking `slot.engine`.
    pub fn sync_legacy_o12(&self, slots: &[Arc<EngineSlot>], slot_id: &str, new_master_o12: f64) {
        let fallback_master_id = slots.iter().find(|s| s.engine_id == slot_id).map(|s| {
            let eng = s.engine.lock().expect("engine mutex");
            master_id_for(&eng.config.symbol, eng.config.product_type)
        });
        let slot_updates: Vec<(String, f64)> = {
            let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
            let master_id = guard
                .sleeves
                .iter()
                .find(|s| !s.status.is_archived() && s.slot_id.as_deref() == Some(slot_id))
                .map(|s| s.master_id.clone())
                .or(fallback_master_id);
            let Some(master_id) = master_id else {
                return;
            };
            if let Some(master) = guard.masters.iter_mut().find(|m| m.master_id == master_id) {
                master.o12_cap_usd = round_dp(new_master_o12, 2);
            }
            let updates = compute_rebalanced_sleeve_o12(&mut guard, &master_id);
            let _ = Self::persist_locked(self.manifest_path.as_deref(), &guard);
            updates
        };
        apply_sleeve_o12_updates_to_slots(slots, &slot_updates);
    }

    /// Sync manifest when legacy `POST /api/eth-bots` allocates a spare slot directly.
    /// Zero nested locks: reads `slot.engine` before acquiring `self.manifest`.
    pub fn register_legacy_slot_allocation(&self, slot: &Arc<EngineSlot>) {
        let (
            symbol,
            pt,
            model_id,
            model_label,
            client_prefix,
            cap,
            max_qty,
            mult,
            zone_low,
            zone_high,
        ) = {
            let eng = slot.engine.lock().expect("engine mutex");
            let (mid, mlabel) = model_tag_and_label(&eng.config, &slot.model_label);
            let cap = eng
                .ledger
                .get_capital_base_usdc()
                .unwrap_or(eng.config.initial_capital_usdc);
            (
                eng.config.symbol.clone(),
                eng.config.product_type,
                mid,
                mlabel,
                eng.config.client_prefix.clone(),
                cap,
                eng.config.max_open_qty.to_f64().unwrap_or(0.0),
                eng.config.size_multiplier,
                eng.config.zone_low.to_f64().unwrap_or(0.0),
                eng.config.zone_high.to_f64().unwrap_or(0.0),
            )
        };
        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let master_id = master_id_for(&symbol, pt);
        if !guard.masters.iter().any(|m| m.master_id == master_id) {
            guard.masters.push(MasterPortfolioRecord {
                master_id: master_id.clone(),
                label: master_label_for(&symbol, pt),
                symbol: symbol.clone(),
                product_type: product_type_str(pt).into(),
                contract_size_usd: pt.contract_size_usd().and_then(|c| c.to_f64()),
                qty_unit: if pt.is_coin_m() {
                    "CTS".into()
                } else {
                    "ETH".into()
                },
                capital_usd: round_dp(cap, 2),
                o12_cap_usd: round_dp(cap, 2),
                zone_low,
                zone_high,
                created_utc: utc_now_str(),
            });
        }
        // Remove any stale non-archived mapping for this slot_id.
        guard
            .sleeves
            .retain(|s| s.status.is_archived() || s.slot_id.as_deref() != Some(&slot.engine_id));
        let seq = next_sleeve_sequence(&guard.sleeves, &master_id, &model_id);
        let sleeve_id = format!(
            "sleeve_{}_{}_{}",
            master_id.trim_start_matches("master_"),
            model_id.to_ascii_lowercase(),
            seq
        );
        let label = format!(
            "{} · {}{}",
            symbol.trim_end_matches("USDC").trim_end_matches("USD_PERP"),
            model_label,
            if seq > 1 {
                format!(" #{seq}")
            } else {
                String::new()
            }
        );
        guard.sleeves.push(SleeveRecord {
            sleeve_id,
            master_id: master_id.clone(),
            label,
            model_id,
            model_label,
            symbol,
            product_type: product_type_str(pt).into(),
            contract_size_usd: pt.contract_size_usd().and_then(|c| c.to_f64()),
            status: SleeveStatus::Paused,
            slot_id: Some(slot.engine_id.clone()),
            preferred_slot_id: Some(slot.engine_id.clone()),
            client_prefix,
            archive_db_path: None,
            allocated_capital_usd: round_dp(cap, 2),
            historical_capital_usd: round_dp(cap, 2),
            max_open_qty: round_dp(max_qty, 6),
            o12_cap_usd: round_dp(cap, 2),
            size_multiplier: round_dp(mult, 2),
            created_utc: utc_now_str(),
            archived_utc: None,
        });
        let allocated_sum: f64 = guard
            .sleeves
            .iter()
            .filter(|s| s.master_id == master_id && !s.status.is_archived())
            .map(|s| s.allocated_capital_usd)
            .sum();
        let has_opening = guard.cashflow_ledger.iter().any(|e| {
            e.master_id == master_id && e.kind == CashflowKind::OpeningBalance && !e.voided
        });
        let cur_master_cap = guard
            .masters
            .iter()
            .find(|m| m.master_id == master_id)
            .map_or(0.0, |m| m.capital_usd);
        if !has_opening {
            let open_cap = round_dp(cur_master_cap.max(allocated_sum).max(1.0), 2);
            let now = utc_now_str();
            guard.cashflow_ledger.push(CashflowEntry {
                entry_id: format!("cf_open_{master_id}"),
                master_id: master_id.clone(),
                kind: CashflowKind::OpeningBalance,
                amount_usd: open_cap,
                effective_utc: now.clone(),
                recorded_utc: now,
                note: "ยอดทุนตั้งต้นยกมาอัตโนมัติ (Opening Balance)".into(),
                transfer_group_id: None,
                counterparty_master_id: None,
                master_pnl_at_effective_usd: None,
                grand_pnl_at_effective_usd: None,
                voided: false,
                voided_utc: None,
                void_reason: None,
            });
            sync_master_capitals_from_ledger(&mut guard);
        } else if allocated_sum > cur_master_cap + 1e-6 {
            let delta = round_dp(allocated_sum - cur_master_cap, 2);
            let now = utc_now_str();
            let entry_id = next_cashflow_entry_id(&guard.cashflow_ledger);
            guard.cashflow_ledger.push(CashflowEntry {
                entry_id,
                master_id: master_id.clone(),
                kind: CashflowKind::Deposit,
                amount_usd: delta,
                effective_utc: now.clone(),
                recorded_utc: now,
                note: "ปรับเพิ่มทุนอัตโนมัติจากคำสั่ง Legacy".into(),
                transfer_group_id: None,
                counterparty_master_id: None,
                master_pnl_at_effective_usd: None,
                grand_pnl_at_effective_usd: None,
                voided: false,
                voided_utc: None,
                void_reason: None,
            });
            sync_master_capitals_from_ledger(&mut guard);
        }
        let _ = Self::persist_locked(self.manifest_path.as_deref(), &guard);
    }

    /// Record a retired/archived slot into manifest (preserves archived snapshot path & P/L).
    pub fn record_archived_slot(
        &self,
        slot_id: &str,
        archive_db_path: &Path,
    ) -> Result<Option<SleeveRecord>, String> {
        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let Some(sleeve) = guard
            .sleeves
            .iter_mut()
            .find(|s| !s.status.is_archived() && s.slot_id.as_deref() == Some(slot_id))
        else {
            return Ok(None);
        };
        sleeve.status = SleeveStatus::Archived;
        sleeve.preferred_slot_id = Some(slot_id.to_string());
        sleeve.slot_id = None;
        sleeve.archive_db_path = Some(archive_db_path.to_string_lossy().into_owned());
        sleeve.allocated_capital_usd = 0.0;
        sleeve.o12_cap_usd = 0.0;
        sleeve.archived_utc = Some(utc_now_str());
        let cloned = sleeve.clone();
        Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
        Ok(Some(cloned))
    }

    /// Update a Master Portfolio's capital budget, O12 cap, or label (validating conservation).
    pub fn update_master(
        &self,
        slots: &[Arc<EngineSlot>],
        master_id: &str,
        label: Option<&str>,
        capital_usd: Option<f64>,
        o12_cap_usd: Option<f64>,
    ) -> Result<MasterPortfolioRecord, String> {
        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let Some(master_idx) = guard
            .masters
            .iter()
            .position(|m| m.master_id.eq_ignore_ascii_case(master_id))
        else {
            return Err(format!("ไม่พบ Master Portfolio: {master_id}"));
        };
        let target_master_id = guard.masters[master_idx].master_id.clone();
        let allocated_cap: f64 = guard
            .sleeves
            .iter()
            .filter(|s| s.master_id == target_master_id && !s.status.is_archived())
            .map(|s| s.allocated_capital_usd)
            .sum();
        let allocated_o12: f64 = guard
            .sleeves
            .iter()
            .filter(|s| s.master_id == target_master_id && !s.status.is_archived())
            .map(|s| s.o12_cap_usd)
            .sum();

        let current_cap = guard.masters[master_idx].capital_usd;
        if let Some(cap) = capital_usd {
            if !cap.is_finite() || cap < 1.0 {
                return Err("วงเงิน Master Portfolio ต้องไม่น้อยกว่า 1 USD".into());
            }
            if (cap - current_cap).abs() > 0.005 {
                return Err(
                    "การเพิ่มหรือลดวงเงินพอร์ตหลักต้องทำผ่านสมุดบัญชีฝาก / ถอน / โอน (Cashflow Ledger) เพื่อให้ยอดเงินต้นและ TWR %ROI ตรง 100%"
                        .into(),
                );
            }
            if cap + 1e-6 < allocated_cap {
                return Err(format!(
                    "วงเงินพอร์ตหลัก ({cap:.2}) ต่ำกว่ายอดที่แบ่งให้ Sub-Account แล้ว ({allocated_cap:.2}) กรุณาลดวงเงินหรือ Archive Sub-Account ก่อน"
                ));
            }
        }
        let (updated, master_sync) = {
            if let Some(new_label) = label.map(str::trim).filter(|s| !s.is_empty()) {
                guard.masters[master_idx].label = new_label.chars().take(64).collect();
            }
            // Hard 1x Buying Budget: Master budget cap ALWAYS tracks Master Net Principal.
            let _ = (allocated_o12, o12_cap_usd);
            guard.masters[master_idx].o12_cap_usd =
                round_dp(guard.masters[master_idx].capital_usd, 2);
            let updated = guard.masters[master_idx].clone();
            Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
            (updated, guard.masters.clone())
        };
        drop(guard);
        propagate_master_budgets_to_slots(&master_sync, slots);
        Ok(updated)
    }

    /// Record a Deposit, Principal Withdrawal, or Profit Withdrawal into the Cashflow Ledger.
    /// Zero nested locks: computes P/L snapshot before acquiring `self.manifest`.
    pub fn record_cashflow(
        &self,
        slots: &[Arc<EngineSlot>],
        master_id: &str,
        kind: CashflowKind,
        amount_usd: f64,
        effective_utc: Option<&str>,
        note: Option<&str>,
    ) -> Result<CashflowEntry, String> {
        if !matches!(
            kind,
            CashflowKind::Deposit | CashflowKind::WithdrawPrincipal | CashflowKind::WithdrawProfit
        ) {
            return Err(
                "ประเภทรายการต้องเป็น DEPOSIT, WITHDRAW_PRINCIPAL หรือ WITHDRAW_PROFIT".into(),
            );
        }
        if !amount_usd.is_finite() || !(0.01..=100_000_000.0).contains(&amount_usd) {
            return Err("จำนวนเงินต้องอยู่ระหว่าง $0.01 ถึง $100,000,000".into());
        }
        let clean_amt = round_dp(amount_usd, 2);

        let snap_manifest = self.manifest_snapshot();
        let canonical_master_id = snap_manifest
            .masters
            .iter()
            .find(|m| m.master_id.eq_ignore_ascii_case(master_id))
            .map(|m| m.master_id.clone())
            .ok_or_else(|| format!("ไม่พบ Master Portfolio: {master_id}"))?;
        let (master_realized, master_unrealized, grand_realized, grand_unrealized) =
            compute_pnl_snapshots(&snap_manifest, slots, &canonical_master_id);

        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let master = guard
            .masters
            .iter()
            .find(|m| m.master_id == canonical_master_id)
            .cloned()
            .ok_or_else(|| format!("ไม่พบ Master Portfolio: {master_id}"))?;

        let opening_ms = opening_timestamp_ms(&guard.cashflow_ledger, &master.master_id);
        let (eff_str, is_live_now) = resolve_effective_utc(effective_utc, opening_ms)?;

        let totals = compute_master_cashflow_totals(&guard.cashflow_ledger, &master.master_id);
        let allocated_cap: f64 = guard
            .sleeves
            .iter()
            .filter(|s| s.master_id == master.master_id && !s.status.is_archived())
            .map(|s| s.allocated_capital_usd)
            .sum();
        let reserve = (totals.net_principal_usd - allocated_cap).max(0.0);

        match kind {
            CashflowKind::Deposit => {}
            CashflowKind::WithdrawPrincipal => {
                if clean_amt > reserve + 1e-6 {
                    return Err(format!(
                        "ยอดถอนเงินต้น (${clean_amt:.2}) เกินวงเงินสำรองที่ว่างอยู่ (${reserve:.2}) กรุณาลดวงเงินหรือ Archive Sub-Account ก่อน"
                    ));
                }
                if totals.net_principal_usd - clean_amt < 1.0 - 1e-6 {
                    return Err("ไม่สามารถถอนเงินต้นจนพอร์ตหลักเหลือน้อยกว่า $1.00 ได้".into());
                }
            }
            CashflowKind::WithdrawProfit => {
                let withdrawable = (master_realized - totals.profit_withdrawn_usd).max(0.0);
                if clean_amt > withdrawable + 1e-6 {
                    return Err(format!(
                        "ยอดถอนกำไร (${clean_amt:.2}) เกินกำไรคงค้างที่ถอนได้ (${withdrawable:.2}) · กำไรสะสม ${master_realized:.2} / ถอนไปแล้ว ${:.2}",
                        totals.profit_withdrawn_usd
                    ));
                }
            }
            _ => unreachable!(),
        }

        let clean_note: String = note
            .map(str::trim)
            .unwrap_or("")
            .chars()
            .take(160)
            .collect();
        let entry = CashflowEntry {
            entry_id: next_cashflow_entry_id(&guard.cashflow_ledger),
            master_id: master.master_id.clone(),
            kind,
            amount_usd: clean_amt,
            effective_utc: eff_str,
            recorded_utc: utc_now_str(),
            note: clean_note,
            transfer_group_id: None,
            counterparty_master_id: None,
            master_pnl_at_effective_usd: if is_live_now {
                Some(round_dp(master_realized + master_unrealized, 4))
            } else {
                None
            },
            grand_pnl_at_effective_usd: if is_live_now {
                Some(round_dp(grand_realized + grand_unrealized, 4))
            } else {
                None
            },
            voided: false,
            voided_utc: None,
            void_reason: None,
        };
        guard.cashflow_ledger.push(entry.clone());
        sync_master_capitals_from_ledger(&mut guard);
        let masters_snap = guard.masters.clone();
        Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
        drop(guard);
        propagate_master_budgets_to_slots(&masters_snap, slots);
        Ok(entry)
    }

    /// Atomically transfer Unallocated Reserve between two Master Portfolios ($0 Grand Total net flow).
    /// Zero nested locks: computes P/L snapshots before acquiring `self.manifest`.
    pub fn record_transfer(
        &self,
        slots: &[Arc<EngineSlot>],
        from_master_id: &str,
        to_master_id: &str,
        amount_usd: f64,
        effective_utc: Option<&str>,
        note: Option<&str>,
    ) -> Result<(String, Vec<CashflowEntry>), String> {
        if !amount_usd.is_finite() || !(0.01..=100_000_000.0).contains(&amount_usd) {
            return Err("จำนวนเงินโอนต้องอยู่ระหว่าง $0.01 ถึง $100,000,000".into());
        }
        let clean_amt = round_dp(amount_usd, 2);

        let snap_manifest = self.manifest_snapshot();
        let from_id = snap_manifest
            .masters
            .iter()
            .find(|m| m.master_id.eq_ignore_ascii_case(from_master_id))
            .map(|m| m.master_id.clone())
            .ok_or_else(|| format!("ไม่พบพอร์ตต้นทาง: {from_master_id}"))?;
        let to_id = snap_manifest
            .masters
            .iter()
            .find(|m| m.master_id.eq_ignore_ascii_case(to_master_id))
            .map(|m| m.master_id.clone())
            .ok_or_else(|| format!("ไม่พบพอร์ตปลายทาง: {to_master_id}"))?;
        if from_id == to_id {
            return Err("พอร์ตต้นทางและปลายทางต้องเป็นคนละ Master Portfolio".into());
        }
        let (from_r, from_u, grand_r, grand_u) =
            compute_pnl_snapshots(&snap_manifest, slots, &from_id);
        let (to_r, to_u, _, _) = compute_pnl_snapshots(&snap_manifest, slots, &to_id);

        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let from_master = guard
            .masters
            .iter()
            .find(|m| m.master_id == from_id)
            .cloned()
            .ok_or_else(|| format!("ไม่พบพอร์ตต้นทาง: {from_master_id}"))?;
        let to_master = guard
            .masters
            .iter()
            .find(|m| m.master_id == to_id)
            .cloned()
            .ok_or_else(|| format!("ไม่พบพอร์ตปลายทาง: {to_master_id}"))?;

        let open_from = opening_timestamp_ms(&guard.cashflow_ledger, &from_master.master_id);
        let open_to = opening_timestamp_ms(&guard.cashflow_ledger, &to_master.master_id);
        let min_open = match (open_from, open_to) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        let (eff_str, is_live_now) = resolve_effective_utc(effective_utc, min_open)?;

        let from_totals =
            compute_master_cashflow_totals(&guard.cashflow_ledger, &from_master.master_id);
        let from_allocated: f64 = guard
            .sleeves
            .iter()
            .filter(|s| s.master_id == from_master.master_id && !s.status.is_archived())
            .map(|s| s.allocated_capital_usd)
            .sum();
        let from_reserve = (from_totals.net_principal_usd - from_allocated).max(0.0);
        if clean_amt > from_reserve + 1e-6 {
            return Err(format!(
                "Reserve ว่างใน {} ไม่พอโอน (เหลือ ${from_reserve:.2} แต่ขอโอน ${clean_amt:.2})",
                from_master.label
            ));
        }
        if from_totals.net_principal_usd - clean_amt < 1.0 - 1e-6 {
            return Err(format!(
                "ไม่สามารถโอนจน {} เหลือเงินต้นต่ำกว่า $1.00 ได้",
                from_master.label
            ));
        }

        let group_id = next_transfer_group_id(&guard.cashflow_ledger);
        let clean_note: String = note
            .map(str::trim)
            .unwrap_or("")
            .chars()
            .take(160)
            .collect();
        let rec_utc = utc_now_str();

        let out_id = next_cashflow_entry_id(&guard.cashflow_ledger);
        let out_entry = CashflowEntry {
            entry_id: out_id,
            master_id: from_master.master_id.clone(),
            kind: CashflowKind::TransferOut,
            amount_usd: clean_amt,
            effective_utc: eff_str.clone(),
            recorded_utc: rec_utc.clone(),
            note: clean_note.clone(),
            transfer_group_id: Some(group_id.clone()),
            counterparty_master_id: Some(to_master.master_id.clone()),
            master_pnl_at_effective_usd: if is_live_now {
                Some(round_dp(from_r + from_u, 4))
            } else {
                None
            },
            grand_pnl_at_effective_usd: if is_live_now {
                Some(round_dp(grand_r + grand_u, 4))
            } else {
                None
            },
            voided: false,
            voided_utc: None,
            void_reason: None,
        };
        guard.cashflow_ledger.push(out_entry.clone());

        let in_id = next_cashflow_entry_id(&guard.cashflow_ledger);
        let in_entry = CashflowEntry {
            entry_id: in_id,
            master_id: to_master.master_id.clone(),
            kind: CashflowKind::TransferIn,
            amount_usd: clean_amt,
            effective_utc: eff_str,
            recorded_utc: rec_utc,
            note: clean_note,
            transfer_group_id: Some(group_id.clone()),
            counterparty_master_id: Some(from_master.master_id.clone()),
            master_pnl_at_effective_usd: if is_live_now {
                Some(round_dp(to_r + to_u, 4))
            } else {
                None
            },
            grand_pnl_at_effective_usd: if is_live_now {
                Some(round_dp(grand_r + grand_u, 4))
            } else {
                None
            },
            voided: false,
            voided_utc: None,
            void_reason: None,
        };
        guard.cashflow_ledger.push(in_entry.clone());
        sync_master_capitals_from_ledger(&mut guard);
        let masters_snap = guard.masters.clone();
        Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
        drop(guard);
        propagate_master_budgets_to_slots(&masters_snap, slots);
        Ok((group_id, vec![out_entry, in_entry]))
    }

    /// Unified atomic capital/budget transfer supporting all 4 routes in 1 click:
    /// - Sub-Account -> Sub-Account (same Master: reallocates sleeve budgets, 0 fake cashflow rows)
    /// - Sub-Account -> Sub-Account (cross Master: sleeve decrease + paired Cashflow Ledger + sleeve increase)
    /// - Sub-Account <-> Master Reserve (same or cross Master)
    /// - Master Reserve -> Master Reserve / Sub-Account
    ///
    /// Enforces Safe Transfer Guard (`allocated - max(inventory_cost + pending_buy, $1.00)`) by default,
    /// allows explicit `allow_below_inventory` override ONLY on PAUSED or DRAIN_ONLY sleeves (down to `$1.00` floor),
    /// guarantees zero nested locks (`manifest` vs `slot.engine`), and rolls back slot DB/memory mutations on any failure.
    #[allow(clippy::too_many_arguments)]
    pub fn transfer_allocation(
        &self,
        slots: &[Arc<EngineSlot>],
        from: TransferEndpoint,
        to: TransferEndpoint,
        amount_usd: f64,
        allow_below_inventory: bool,
        effective_utc: Option<&str>,
        note: Option<&str>,
    ) -> Result<TransferResult, String> {
        if !amount_usd.is_finite() || !(0.01..=100_000_000.0).contains(&amount_usd) {
            return Err("จำนวนเงินโอนต้องอยู่ระหว่าง $0.01 ถึง $100,000,000".into());
        }
        let clean_amt = round_dp(amount_usd, 2);
        if clean_amt < 0.01 {
            return Err("จำนวนเงินโอนต้องอย่างน้อย $0.01".into());
        }

        // Phase 1: Snapshot manifest & resolve canonical endpoints without holding `self.manifest` lock.
        let snap_manifest = self.manifest_snapshot();
        let resolve_endpoint = |ep: &TransferEndpoint,
                                role_th: &str|
         -> Result<(String, Option<SleeveRecord>), String> {
            match ep {
                TransferEndpoint::MasterReserve(raw_mid) => {
                    let m = snap_manifest
                        .masters
                        .iter()
                        .find(|m| m.master_id.eq_ignore_ascii_case(raw_mid))
                        .ok_or_else(|| format!("ไม่พบพอร์ตหลัก{role_th}: {raw_mid}"))?;
                    Ok((m.master_id.clone(), None))
                }
                TransferEndpoint::Sleeve(raw_sid) => {
                    let sl = snap_manifest
                        .sleeves
                        .iter()
                        .find(|s| {
                            s.sleeve_id.eq_ignore_ascii_case(raw_sid)
                                || s.slot_id
                                    .as_deref()
                                    .is_some_and(|sl| sl.eq_ignore_ascii_case(raw_sid))
                        })
                        .ok_or_else(|| format!("ไม่พบ Sub-Account {role_th}: {raw_sid}"))?;
                    if sl.status.is_archived() {
                        return Err(format!(
                            "ไม่สามารถโอนงบกับ Sub-Account ที่ถูก Archive แล้ว ({})",
                            sl.label
                        ));
                    }
                    Ok((sl.master_id.clone(), Some(sl.clone())))
                }
            }
        };

        let (from_master_id, from_sleeve_snap) = resolve_endpoint(&from, "ต้นทาง")?;
        let (to_master_id, to_sleeve_snap) = resolve_endpoint(&to, "ปลายทาง")?;

        // Reject identical source and destination.
        match (&from_sleeve_snap, &to_sleeve_snap) {
            (None, None) if from_master_id == to_master_id => {
                return Err("บัญชีต้นทางและปลายทางต้องไม่ซ้ำกัน".into());
            }
            (Some(a), Some(b)) if a.sleeve_id == b.sleeve_id => {
                return Err("Sub-Account ต้นทางและปลายทางต้องไม่ซ้ำกัน".into());
            }
            (Some(a), Some(b)) if a.slot_id.is_some() && a.slot_id == b.slot_id => {
                return Err("บัญชีต้นทางและปลายทางผูกกับ Engine Slot เดียวกัน".into());
            }
            _ => {}
        }

        let from_slot_opt = match &from_sleeve_snap {
            Some(sl) => {
                let slot_id = sl.slot_id.as_deref().ok_or_else(|| {
                    format!("Sub-Account ต้นทาง ({}) ไม่ได้ผูกกับ Engine Slot", sl.label)
                })?;
                let slot = slots
                    .iter()
                    .find(|s| s.engine_id == slot_id)
                    .cloned()
                    .ok_or_else(|| format!("ไม่พบ Engine Slot ต้นทาง: {slot_id}"))?;
                Some(slot)
            }
            None => None,
        };
        let to_slot_opt = match &to_sleeve_snap {
            Some(sl) => {
                let slot_id = sl.slot_id.as_deref().ok_or_else(|| {
                    format!("Sub-Account ปลายทาง ({}) ไม่ได้ผูกกับ Engine Slot", sl.label)
                })?;
                let slot = slots
                    .iter()
                    .find(|s| s.engine_id == slot_id)
                    .cloned()
                    .ok_or_else(|| format!("ไม่พบ Engine Slot ปลายทาง: {slot_id}"))?;
                Some(slot)
            }
            None => None,
        };

        let cross_master = from_master_id != to_master_id;

        // Read live slot stats & P/L snapshots BEFORE locking `self.manifest` (zero nested locks).
        let from_live_stats = from_slot_opt.as_ref().map(|slot| {
            let zone_low = snap_manifest
                .masters
                .iter()
                .find(|m| m.master_id == from_master_id)
                .map_or(0.0, |m| m.zone_low);
            compute_live_sleeve_stats(slot, zone_low)
        });
        let pnl_snapshots = if cross_master {
            let (from_r, from_u, grand_r, grand_u) =
                compute_pnl_snapshots(&snap_manifest, slots, &from_master_id);
            let (to_r, to_u, _, _) = compute_pnl_snapshots(&snap_manifest, slots, &to_master_id);
            Some((from_r, from_u, to_r, to_u, grand_r, grand_u))
        } else {
            None
        };

        // Phase 2: Validate all business & accounting invariants under `self.manifest` lock, then drop lock.
        struct ValidatedPlan {
            from_master_label: String,
            to_master_label: String,
            from_display: String,
            to_display: String,
            from_sleeve_id: Option<String>,
            to_sleeve_id: Option<String>,
            new_from_sleeve_cap: Option<f64>,
            new_to_sleeve_cap: Option<f64>,
            eff_utc_pair: Option<(String, bool)>,
        }

        let plan = {
            let guard = self.manifest.lock().expect("portfolio manifest mutex");
            let from_master = guard
                .masters
                .iter()
                .find(|m| m.master_id == from_master_id)
                .cloned()
                .ok_or_else(|| format!("ไม่พบพอร์ตต้นทาง: {from_master_id}"))?;
            let to_master = guard
                .masters
                .iter()
                .find(|m| m.master_id == to_master_id)
                .cloned()
                .ok_or_else(|| format!("ไม่พบพอร์ตปลายทาง: {to_master_id}"))?;

            let from_sleeve = match &from_sleeve_snap {
                Some(snap) => {
                    let s = guard
                        .sleeves
                        .iter()
                        .find(|x| x.sleeve_id == snap.sleeve_id)
                        .cloned()
                        .ok_or_else(|| format!("ไม่พบ Sub-Account ต้นทาง: {}", snap.sleeve_id))?;
                    if s.status.is_archived() {
                        return Err(format!(
                            "ไม่สามารถโอนงบจาก Sub-Account ที่ถูก Archive แล้ว ({})",
                            s.label
                        ));
                    }
                    Some(s)
                }
                None => None,
            };
            let to_sleeve = match &to_sleeve_snap {
                Some(snap) => {
                    let s = guard
                        .sleeves
                        .iter()
                        .find(|x| x.sleeve_id == snap.sleeve_id)
                        .cloned()
                        .ok_or_else(|| format!("ไม่พบ Sub-Account ปลายทาง: {}", snap.sleeve_id))?;
                    if s.status.is_archived() {
                        return Err(format!(
                            "ไม่สามารถโอนงบเข้า Sub-Account ที่ถูก Archive แล้ว ({})",
                            s.label
                        ));
                    }
                    Some(s)
                }
                None => None,
            };

            let eff_utc_pair = if cross_master {
                let open_from =
                    opening_timestamp_ms(&guard.cashflow_ledger, &from_master.master_id);
                let open_to = opening_timestamp_ms(&guard.cashflow_ledger, &to_master.master_id);
                let min_open = match (open_from, open_to) {
                    (Some(a), Some(b)) => Some(a.max(b)),
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };
                Some(resolve_effective_utc(effective_utc, min_open)?)
            } else {
                None
            };

            let from_totals =
                compute_master_cashflow_totals(&guard.cashflow_ledger, &from_master.master_id);
            let from_principal = if from_totals.active_entries_count > 0 {
                from_totals.net_principal_usd
            } else {
                from_master.capital_usd
            };
            let from_allocated: f64 = guard
                .sleeves
                .iter()
                .filter(|s| s.master_id == from_master.master_id && !s.status.is_archived())
                .map(|s| s.allocated_capital_usd)
                .sum();
            let from_reserve = round_dp((from_principal - from_allocated).max(0.0), 2);

            let new_from_sleeve_cap = if let Some(ref fs) = from_sleeve {
                let stats = from_live_stats.as_ref().expect("from_live_stats present");
                let (used_buying, safe_max, hard_max) = compute_sleeve_transfer_limits(
                    fs.allocated_capital_usd,
                    stats.inventory_cost_usd,
                    stats.pending_buy_usd,
                );
                let next_cap = round_dp(fs.allocated_capital_usd - clean_amt, 2);
                if next_cap < 1.0 - 1e-6 || clean_amt > hard_max + 1e-6 {
                    return Err(format!(
                        "Sub-Account ต้นทาง ({}) ต้องคงงบอย่างน้อย $1.00 (โอนได้สูงสุด ${hard_max:.2} หรือกด Archive หลังปิดไม้ครบ)",
                        fs.label
                    ));
                }
                if !allow_below_inventory {
                    if clean_amt > safe_max + 1e-6 {
                        return Err(format!(
                            "เกินงบว่างปลอดภัยของ {} (งบปัจจุบัน ${:.2} · ใช้จริง ${used_buying:.2} · โอนปลอดภัยสูงสุด ${safe_max:.2} · หากบอทหยุด/Drain แล้ว สามารถติ๊กอนุญาตลดต่ำกว่าของค้างได้)",
                            fs.label, fs.allocated_capital_usd
                        ));
                    }
                } else if stats.running && !stats.drain_only {
                    return Err(format!(
                        "ไม่อนุญาตให้ลดงบต่ำกว่าต้นทุนของค้างขณะที่ {} กำลังรัน (ACTIVE) กรุณากดหยุดหรือเปิด Drain-Only ก่อน",
                        fs.label
                    ));
                }
                Decimal::from_f64(next_cap)
                    .and_then(|d| validate_o12_loss_cap(d).ok())
                    .ok_or_else(|| "วงเงินคงเหลือของ Sub-Account ต้นทางไม่ถูกต้อง".to_string())?;
                Some(next_cap)
            } else {
                // Source is Master Reserve.
                if clean_amt > from_reserve + 1e-6 {
                    return Err(format!(
                        "Reserve ว่างใน {} ไม่พอโอน (เหลือ ${from_reserve:.2} แต่ขอโอน ${clean_amt:.2}) — เลือกโอนตรงจาก Sub-Account ที่มีงบว่างแทนได้",
                        from_master.label
                    ));
                }
                None
            };

            let new_to_sleeve_cap = if let Some(ref ts) = to_sleeve {
                let next_cap = round_dp(ts.allocated_capital_usd + clean_amt, 2);
                Decimal::from_f64(next_cap)
                    .and_then(|d| validate_o12_loss_cap(d).ok())
                    .ok_or_else(|| {
                        "วงเงินใหม่ของ Sub-Account ปลายทางเกินขอบเขตที่ระบบรองรับ ($1–$100,000,000)"
                            .to_string()
                    })?;
                Some(next_cap)
            } else {
                None
            };

            // Enforce post-transfer conservation & minimum $1.00 Master Principal.
            let post_from_principal = if cross_master {
                round_dp(from_principal - clean_amt, 2)
            } else {
                from_principal
            };
            if post_from_principal < 1.0 - 1e-6 {
                return Err(format!(
                    "ไม่สามารถโอนจน {} เหลือเงินต้นต่ำกว่า $1.00 ได้",
                    from_master.label
                ));
            }
            let post_from_allocated = round_dp(
                from_allocated
                    - if from_sleeve.is_some() {
                        clean_amt
                    } else {
                        0.0
                    }
                    + if !cross_master && to_sleeve.is_some() {
                        clean_amt
                    } else {
                        0.0
                    },
                2,
            );
            if post_from_allocated > post_from_principal + 1e-6 {
                return Err(format!(
                    "ยอดจัดสรรหลังโอนใน {} (${post_from_allocated:.2}) เกินเงินต้นคงเหลือ (${post_from_principal:.2})",
                    from_master.label
                ));
            }

            if cross_master {
                let to_totals =
                    compute_master_cashflow_totals(&guard.cashflow_ledger, &to_master.master_id);
                let to_principal = if to_totals.active_entries_count > 0 {
                    to_totals.net_principal_usd
                } else {
                    to_master.capital_usd
                };
                let to_allocated: f64 = guard
                    .sleeves
                    .iter()
                    .filter(|s| s.master_id == to_master.master_id && !s.status.is_archived())
                    .map(|s| s.allocated_capital_usd)
                    .sum();
                let post_to_principal = round_dp(to_principal + clean_amt, 2);
                let post_to_allocated = round_dp(
                    to_allocated + if to_sleeve.is_some() { clean_amt } else { 0.0 },
                    2,
                );
                if post_to_allocated > post_to_principal + 1e-6 {
                    return Err(format!(
                        "ยอดจัดสรรหลังโอนใน {} (${post_to_allocated:.2}) เกินเงินต้นปลายทาง (${post_to_principal:.2})",
                        to_master.label
                    ));
                }
            }

            let from_display = match &from_sleeve {
                Some(s) => s.label.clone(),
                None => format!("{} (Reserve)", from_master.label),
            };
            let to_display = match &to_sleeve {
                Some(s) => s.label.clone(),
                None => format!("{} (Reserve)", to_master.label),
            };

            ValidatedPlan {
                from_master_label: from_master.label,
                to_master_label: to_master.label,
                from_display,
                to_display,
                from_sleeve_id: from_sleeve.map(|s| s.sleeve_id),
                to_sleeve_id: to_sleeve.map(|s| s.sleeve_id),
                new_from_sleeve_cap,
                new_to_sleeve_cap,
                eff_utc_pair,
            }
        };

        let _ = (&plan.from_master_label, &plan.to_master_label);
        let user_note: String = note
            .map(str::trim)
            .unwrap_or("")
            .chars()
            .take(160)
            .collect();
        let audit_route_note = if user_note.is_empty() {
            format!("โอนงบ: {} → {}", plan.from_display, plan.to_display)
        } else {
            user_note.clone()
        };
        let slot_cap_note: String = audit_route_note.chars().take(160).collect();

        // Phase 3: Apply slot mutations with strict rollback on any error.
        let mut from_rollback: Option<(Arc<EngineSlot>, f64, Option<Decimal>)> = None;
        if let (Some(slot), Some(new_cap)) = (from_slot_opt.as_ref(), plan.new_from_sleeve_cap) {
            let (prev_cap, prev_o12) = apply_slot_budget_atomic(slot, new_cap, &slot_cap_note)?;
            from_rollback = Some((Arc::clone(slot), prev_cap, prev_o12));
        }

        let mut to_rollback: Option<(Arc<EngineSlot>, f64, Option<Decimal>)> = None;
        if let (Some(slot), Some(new_cap)) = (to_slot_opt.as_ref(), plan.new_to_sleeve_cap) {
            match apply_slot_budget_atomic(slot, new_cap, &slot_cap_note) {
                Ok((prev_cap, prev_o12)) => {
                    to_rollback = Some((Arc::clone(slot), prev_cap, prev_o12));
                }
                Err(err) => {
                    if let Some((f_slot, prev_cap, prev_o12)) = from_rollback {
                        rollback_slot_budget(&f_slot, prev_cap, prev_o12);
                    }
                    return Err(err);
                }
            }
        }

        // Phase 4: Commit manifest + (if cross-master) Cashflow Ledger atomically; roll back slots on persist error.
        type TransferCommitOutput = (
            Option<String>,
            Vec<CashflowEntry>,
            Vec<MasterPortfolioRecord>,
        );
        let commit_res: Result<TransferCommitOutput, String> = {
            let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
            let pre_manifest = guard.clone();

            if let (Some(ref sid), Some(new_cap)) = (&plan.from_sleeve_id, plan.new_from_sleeve_cap)
            {
                if let Some(s) = guard.sleeves.iter_mut().find(|s| s.sleeve_id == *sid) {
                    s.allocated_capital_usd = new_cap;
                    s.historical_capital_usd = new_cap;
                    s.o12_cap_usd = new_cap;
                }
            }
            if let (Some(ref sid), Some(new_cap)) = (&plan.to_sleeve_id, plan.new_to_sleeve_cap) {
                if let Some(s) = guard.sleeves.iter_mut().find(|s| s.sleeve_id == *sid) {
                    s.allocated_capital_usd = new_cap;
                    s.historical_capital_usd = new_cap;
                    s.o12_cap_usd = new_cap;
                }
            }

            let mut transfer_group_id = None;
            let mut entries = Vec::new();
            if cross_master {
                let (eff_str, is_live_now) = plan
                    .eff_utc_pair
                    .clone()
                    .unwrap_or_else(|| (utc_now_str(), true));
                let (from_r, from_u, to_r, to_u, grand_r, grand_u) =
                    pnl_snapshots.unwrap_or((0.0, 0.0, 0.0, 0.0, 0.0, 0.0));
                let group_id = next_transfer_group_id(&guard.cashflow_ledger);
                let rec_utc = utc_now_str();
                let cf_note: String = audit_route_note.chars().take(160).collect();

                let out_id = next_cashflow_entry_id(&guard.cashflow_ledger);
                let out_entry = CashflowEntry {
                    entry_id: out_id,
                    master_id: from_master_id.clone(),
                    kind: CashflowKind::TransferOut,
                    amount_usd: clean_amt,
                    effective_utc: eff_str.clone(),
                    recorded_utc: rec_utc.clone(),
                    note: cf_note.clone(),
                    transfer_group_id: Some(group_id.clone()),
                    counterparty_master_id: Some(to_master_id.clone()),
                    master_pnl_at_effective_usd: if is_live_now {
                        Some(round_dp(from_r + from_u, 4))
                    } else {
                        None
                    },
                    grand_pnl_at_effective_usd: if is_live_now {
                        Some(round_dp(grand_r + grand_u, 4))
                    } else {
                        None
                    },
                    voided: false,
                    voided_utc: None,
                    void_reason: None,
                };
                guard.cashflow_ledger.push(out_entry.clone());

                let in_id = next_cashflow_entry_id(&guard.cashflow_ledger);
                let in_entry = CashflowEntry {
                    entry_id: in_id,
                    master_id: to_master_id.clone(),
                    kind: CashflowKind::TransferIn,
                    amount_usd: clean_amt,
                    effective_utc: eff_str,
                    recorded_utc: rec_utc,
                    note: cf_note,
                    transfer_group_id: Some(group_id.clone()),
                    counterparty_master_id: Some(from_master_id.clone()),
                    master_pnl_at_effective_usd: if is_live_now {
                        Some(round_dp(to_r + to_u, 4))
                    } else {
                        None
                    },
                    grand_pnl_at_effective_usd: if is_live_now {
                        Some(round_dp(grand_r + grand_u, 4))
                    } else {
                        None
                    },
                    voided: false,
                    voided_utc: None,
                    void_reason: None,
                };
                guard.cashflow_ledger.push(in_entry.clone());
                sync_master_capitals_from_ledger(&mut guard);
                transfer_group_id = Some(group_id);
                entries.push(out_entry);
                entries.push(in_entry);
            }

            if let Err(err) = Self::persist_locked(self.manifest_path.as_deref(), &guard) {
                *guard = pre_manifest;
                Err(err)
            } else {
                let masters_snap = guard.masters.clone();
                Ok((transfer_group_id, entries, masters_snap))
            }
        };

        let (transfer_group_id, entries, masters_snap) = match commit_res {
            Ok(v) => v,
            Err(err) => {
                if let Some((t_slot, prev_cap, prev_o12)) = to_rollback {
                    rollback_slot_budget(&t_slot, prev_cap, prev_o12);
                }
                if let Some((f_slot, prev_cap, prev_o12)) = from_rollback {
                    rollback_slot_budget(&f_slot, prev_cap, prev_o12);
                }
                return Err(err);
            }
        };

        if cross_master {
            propagate_master_budgets_to_slots(&masters_snap, slots);
        }

        let transfer_kind = match (
            cross_master,
            plan.from_sleeve_id.is_some(),
            plan.to_sleeve_id.is_some(),
        ) {
            (false, true, true) => "SAME_MASTER_SLEEVE_TO_SLEEVE",
            (false, true, false) => "SAME_MASTER_SLEEVE_TO_RESERVE",
            (false, false, true) => "SAME_MASTER_RESERVE_TO_SLEEVE",
            (false, false, false) => "SAME_MASTER_RESERVE_TO_RESERVE",
            (true, true, true) => "CROSS_MASTER_SLEEVE_TO_SLEEVE",
            (true, true, false) => "CROSS_MASTER_SLEEVE_TO_RESERVE",
            (true, false, true) => "CROSS_MASTER_RESERVE_TO_SLEEVE",
            (true, false, false) => "CROSS_MASTER_RESERVE_TO_RESERVE",
        }
        .to_string();

        Ok(TransferResult {
            transfer_kind,
            cross_master,
            amount_usd: clean_amt,
            from_master_id,
            to_master_id,
            from_sleeve_id: plan.from_sleeve_id,
            to_sleeve_id: plan.to_sleeve_id,
            transfer_group_id,
            entries,
        })
    }

    /// Audit-safe VOID of a Cashflow Ledger entry (atomically voids both legs for Transfers,
    /// enforcing post-void principal & profit conservation across all affected Masters).
    /// Zero nested locks: computes P/L snapshots before acquiring `self.manifest`.
    pub fn void_cashflow(
        &self,
        slots: &[Arc<EngineSlot>],
        entry_id: &str,
        reason: Option<&str>,
    ) -> Result<Vec<String>, String> {
        let snap_manifest = self.manifest_snapshot();
        let snap_target = snap_manifest
            .cashflow_ledger
            .iter()
            .find(|e| e.entry_id == entry_id)
            .cloned()
            .ok_or_else(|| format!("ไม่พบรายการสมุดบัญชี: {entry_id}"))?;
        let mut realized_by_master: BTreeMap<String, f64> = BTreeMap::new();
        for m in &snap_manifest.masters {
            let (m_real, _, _, _) = compute_pnl_snapshots(&snap_manifest, slots, &m.master_id);
            realized_by_master.insert(m.master_id.clone(), m_real);
        }
        let _ = snap_target;

        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let target = guard
            .cashflow_ledger
            .iter()
            .find(|e| e.entry_id == entry_id)
            .cloned()
            .ok_or_else(|| format!("ไม่พบรายการสมุดบัญชี: {entry_id}"))?;

        if target.kind == CashflowKind::OpeningBalance {
            return Err("ไม่สามารถยกเลิกรายการยอดยกมาตั้งต้น (Opening Balance) ได้".into());
        }
        if target.voided {
            return Err("รายการนี้ถูกยกเลิก (Void) ไปแล้ว".into());
        }

        let target_ids: Vec<String> = if let Some(ref gid) = target.transfer_group_id {
            guard
                .cashflow_ledger
                .iter()
                .filter(|e| e.transfer_group_id.as_deref() == Some(gid.as_str()) && !e.voided)
                .map(|e| e.entry_id.clone())
                .collect()
        } else {
            vec![target.entry_id.clone()]
        };

        let mut simulated = guard.cashflow_ledger.clone();
        let mut affected_masters: Vec<String> = Vec::new();
        for e in &mut simulated {
            if target_ids.contains(&e.entry_id) {
                e.voided = true;
                if !affected_masters.contains(&e.master_id) {
                    affected_masters.push(e.master_id.clone());
                }
            }
        }
        for mid in &affected_masters {
            let sim_tot = compute_master_cashflow_totals(&simulated, mid);
            let alloc: f64 = guard
                .sleeves
                .iter()
                .filter(|s| s.master_id == *mid && !s.status.is_archived())
                .map(|s| s.allocated_capital_usd)
                .sum();
            let m_label = guard
                .masters
                .iter()
                .find(|m| m.master_id == *mid)
                .map_or_else(|| mid.clone(), |m| m.label.clone());
            if sim_tot.net_principal_usd + 1e-6 < alloc {
                return Err(format!(
                    "ยกเลิกรายการนี้ไม่ได้ เพราะเงินต้นคงเหลือของ {m_label} (${:.2}) จะต่ำกว่ายอดที่แบ่งให้ Sub-Account Active (${alloc:.2}) กรุณาลดวงเงิน Sub-Account ก่อน",
                    sim_tot.net_principal_usd
                ));
            }
            if sim_tot.net_principal_usd < 1.0 - 1e-6 {
                return Err(format!(
                    "ยกเลิกรายการนี้ไม่ได้ เพราะเงินต้นของ {m_label} จะต่ำกว่า $1.00"
                ));
            }
            let m_realized = realized_by_master.get(mid).copied().unwrap_or(0.0);
            if sim_tot.profit_withdrawn_usd > m_realized.max(0.0) + 1e-6 {
                return Err(format!(
                    "ยกเลิกรายการนี้ไม่ได้ เพราะยอดถอนกำไรสะสมของ {m_label} จะเกินกำไรจริง"
                ));
            }
        }

        let now = utc_now_str();
        let clean_reason: String = reason
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("ยกเลิกรายการโดยผู้ใช้")
            .chars()
            .take(120)
            .collect();
        for e in &mut guard.cashflow_ledger {
            if target_ids.contains(&e.entry_id) {
                e.voided = true;
                e.voided_utc = Some(now.clone());
                e.void_reason = Some(clean_reason.clone());
            }
        }
        sync_master_capitals_from_ledger(&mut guard);
        let masters_snap = guard.masters.clone();
        Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
        drop(guard);
        propagate_master_budgets_to_slots(&masters_snap, slots);
        Ok(target_ids)
    }

    /// Correct a Master Portfolio's initial Opening Balance (e.g. after v1->v2 auto-migration
    /// summed shared capital across legacy bots) without creating a fake principal withdrawal.
    /// Re-bases historical TWR %ROI cleanly while enforcing `net_principal >= allocated_capital`.
    /// Zero nested locks: touches only `self.manifest`.
    pub fn update_opening_balance(
        &self,
        slots: &[Arc<EngineSlot>],
        master_id: &str,
        new_amount_usd: f64,
        effective_utc: Option<&str>,
        note: Option<&str>,
    ) -> Result<CashflowEntry, String> {
        if !new_amount_usd.is_finite() || !(1.0..=100_000_000.0).contains(&new_amount_usd) {
            return Err("ยอดทุนตั้งต้นต้องอยู่ระหว่าง $1.00 ถึง $100,000,000".into());
        }
        let clean_amt = round_dp(new_amount_usd, 2);

        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let master = guard
            .masters
            .iter()
            .find(|m| m.master_id.eq_ignore_ascii_case(master_id))
            .cloned()
            .ok_or_else(|| format!("ไม่พบ Master Portfolio: {master_id}"))?;

        let open_idx = guard
            .cashflow_ledger
            .iter()
            .position(|e| {
                !e.voided
                    && e.master_id == master.master_id
                    && e.kind == CashflowKind::OpeningBalance
            })
            .ok_or_else(|| format!("ไม่พบรายการยอดยกมาตั้งต้นของ {}", master.label))?;

        let new_eff_utc = if let Some(raw) = effective_utc.map(str::trim).filter(|s| !s.is_empty())
        {
            let parsed = DateTime::parse_from_rfc3339(raw)
                .map_err(|_| "รูปแบบวัน-เวลา (effective_utc) ไม่ถูกต้อง".to_string())?
                .with_timezone(&Utc);
            let ts_ms = parsed.timestamp_millis();
            let now_ms = Utc::now().timestamp_millis();
            if ts_ms > now_ms + 300_000 {
                return Err("วันที่ยอดตั้งต้นต้องไม่อยู่ในอนาคต".into());
            }
            let earliest_other = guard
                .cashflow_ledger
                .iter()
                .filter(|e| {
                    !e.voided
                        && e.master_id == master.master_id
                        && e.kind != CashflowKind::OpeningBalance
                })
                .filter_map(|e| parse_rfc3339_ms(&e.effective_utc))
                .min();
            if let Some(first_cf) = earliest_other {
                if ts_ms > first_cf {
                    return Err("วันที่ยอดตั้งต้นต้องไม่หลังรายการฝาก-ถอนแรกของพอร์ตนี้".into());
                }
            }
            Some(parsed.to_rfc3339_opts(SecondsFormat::Secs, true))
        } else {
            None
        };

        let mut simulated = guard.cashflow_ledger.clone();
        simulated[open_idx].amount_usd = clean_amt;
        let sim_tot = compute_master_cashflow_totals(&simulated, &master.master_id);
        let allocated_cap: f64 = guard
            .sleeves
            .iter()
            .filter(|s| s.master_id == master.master_id && !s.status.is_archived())
            .map(|s| s.allocated_capital_usd)
            .sum();
        if sim_tot.net_principal_usd + 1e-6 < allocated_cap {
            return Err(format!(
                "ปรับยอดตั้งต้นของ {} เป็น ${clean_amt:.2} ไม่ได้ เพราะเงินต้นสุทธิหลังปรับ (${:.2}) ต่ำกว่ายอดที่ Sub-Account Active ใช้อยู่ (${allocated_cap:.2}) กรุณากดปุ่ม 'งบ/O12' ลดวงเงิน Sub-Account ก่อน",
                master.label, sim_tot.net_principal_usd
            ));
        }
        if sim_tot.net_principal_usd < 1.0 - 1e-6 {
            return Err("เงินต้นสุทธิหลังปรับต้องไม่น้อยกว่า $1.00".into());
        }

        let prev_amt = guard.cashflow_ledger[open_idx].amount_usd;
        let default_note = format!("ปรับยอดทุนตั้งต้นเป็น ${clean_amt:.2} (เดิม ${prev_amt:.2})");
        let clean_note: String = note
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or(default_note)
            .chars()
            .take(160)
            .collect();

        guard.cashflow_ledger[open_idx].amount_usd = clean_amt;
        if let Some(eff) = new_eff_utc {
            guard.cashflow_ledger[open_idx].effective_utc = eff;
        }
        guard.cashflow_ledger[open_idx].recorded_utc = utc_now_str();
        guard.cashflow_ledger[open_idx].note = clean_note;
        let updated = guard.cashflow_ledger[open_idx].clone();

        sync_master_capitals_from_ledger(&mut guard);
        let masters_snap = guard.masters.clone();
        Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
        drop(guard);
        propagate_master_budgets_to_slots(&masters_snap, slots);
        Ok(updated)
    }

    /// Validate that allocating `requested_capital` and `requested_o12` for a sleeve inside
    /// `master_id` obeys both Master Capital Reserve and Master O12 Cap.
    pub fn validate_allocation(
        &self,
        master_id: &str,
        exclude_sleeve_id: Option<&str>,
        requested_capital: f64,
        requested_o12: Option<f64>,
    ) -> Result<(f64, f64), String> {
        if !requested_capital.is_finite() || requested_capital < 1.0 {
            return Err("วงเงินประกันของ Sub-Account ต้องอย่างน้อย 1 USD".into());
        }
        let guard = self.manifest.lock().expect("portfolio manifest mutex");
        let master = guard
            .masters
            .iter()
            .find(|m| m.master_id.eq_ignore_ascii_case(master_id))
            .ok_or_else(|| format!("ไม่พบ Master Portfolio: {master_id}"))?;

        let used_cap: f64 = guard
            .sleeves
            .iter()
            .filter(|s| {
                s.master_id == master.master_id
                    && !s.status.is_archived()
                    && exclude_sleeve_id.is_none_or(|ex| s.sleeve_id != ex)
            })
            .map(|s| s.allocated_capital_usd)
            .sum();
        let avail_cap = (master.capital_usd - used_cap).max(0.0);
        if requested_capital > avail_cap + 1e-6 {
            return Err(format!(
                "วงเงินคงเหลือใน {} ไม่พอ (เหลือ ${avail_cap:.2} แต่ขอใช้ ${requested_capital:.2})",
                master.label
            ));
        }

        let clean_cap = round_dp(requested_capital, 2);
        // Hard 1x Buying Budget: per-sleeve buying budget equals allocated_capital_usd exactly.
        let _ = requested_o12;
        Ok((clean_cap, clean_cap))
    }

    /// Find an archived sleeve by `sleeve_id` inside `master_id`.
    #[must_use]
    pub fn find_archived_sleeve(&self, master_id: &str, sleeve_id: &str) -> Option<SleeveRecord> {
        let guard = self.manifest.lock().expect("portfolio manifest mutex");
        guard
            .sleeves
            .iter()
            .find(|s| {
                s.master_id.eq_ignore_ascii_case(master_id)
                    && s.sleeve_id == sleeve_id
                    && s.status.is_archived()
            })
            .cloned()
    }

    /// Find a sleeve by `sleeve_id` or `slot_id`.
    #[must_use]
    pub fn find_sleeve(&self, sleeve_or_slot_id: &str) -> Option<SleeveRecord> {
        let guard = self.manifest.lock().expect("portfolio manifest mutex");
        guard
            .sleeves
            .iter()
            .find(|s| {
                s.sleeve_id == sleeve_or_slot_id
                    || (!s.status.is_archived() && s.slot_id.as_deref() == Some(sleeve_or_slot_id))
            })
            .cloned()
    }

    /// Register a newly created fresh sleeve or transition an archived sleeve back to Paused
    /// (zero double-counting: Resume mutates the existing SleeveRecord in place).
    /// Zero nested locks: updates `slot.engine` outside `self.manifest` lock.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_sleeve_activation(
        &self,
        master_id: &str,
        slot: &Arc<EngineSlot>,
        model: StrategyModel,
        label_override: Option<&str>,
        allocated_capital_usd: f64,
        max_open_qty: f64,
        o12_cap_usd: f64,
        resume_sleeve_id: Option<&str>,
    ) -> Result<SleeveRecord, String> {
        let master = {
            let guard = self.manifest.lock().expect("portfolio manifest mutex");
            guard
                .masters
                .iter()
                .find(|m| m.master_id.eq_ignore_ascii_case(master_id))
                .ok_or_else(|| format!("ไม่พบ Master Portfolio: {master_id}"))?
                .clone()
        };

        let _ = o12_cap_usd;
        let clean_budget = round_dp(allocated_capital_usd, 2);
        let (client_prefix, size_multiplier) = {
            let mut eng = slot.engine.lock().expect("engine mutex");
            let budget_dec =
                Decimal::from_f64(clean_budget).and_then(|d| validate_o12_loss_cap(d).ok());
            if let Some(d) = budget_dec {
                let _ = eng.set_sleeve_o12_cap(Some(d));
            }
            if let Some(m_budget) = Decimal::from_f64(round_dp(master.capital_usd, 2)) {
                eng.config.max_portfolio_loss_usd = m_budget;
            }
            (eng.config.client_prefix.clone(), eng.config.size_multiplier)
        };

        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");

        let result_record = if let Some(resume_id) = resume_sleeve_id {
            let sleeve = guard
                .sleeves
                .iter_mut()
                .find(|s| s.sleeve_id == resume_id && s.status.is_archived())
                .ok_or_else(|| format!("ไม่พบประวัติ Archived ของ {resume_id}"))?;
            sleeve.status = SleeveStatus::Paused;
            sleeve.slot_id = Some(slot.engine_id.clone());
            sleeve.preferred_slot_id = Some(slot.engine_id.clone());
            sleeve.client_prefix = client_prefix;
            sleeve.archive_db_path = None;
            sleeve.allocated_capital_usd = clean_budget;
            sleeve.historical_capital_usd = clean_budget;
            sleeve.max_open_qty = round_dp(max_open_qty, 6);
            sleeve.o12_cap_usd = clean_budget;
            sleeve.size_multiplier = round_dp(size_multiplier, 2);
            sleeve.archived_utc = None;
            if let Some(lbl) = label_override.map(str::trim).filter(|s| !s.is_empty()) {
                sleeve.label = lbl.chars().take(48).collect();
            }
            sleeve.clone()
        } else {
            let seq = next_sleeve_sequence(&guard.sleeves, &master.master_id, model.tag());
            let sleeve_id = format!(
                "sleeve_{}_{}_{}",
                master.master_id.trim_start_matches("master_"),
                model.tag().to_ascii_lowercase(),
                seq
            );
            let default_label = format!(
                "{} · {}{}",
                master.qty_unit,
                model.label(),
                if seq > 1 {
                    format!(" #{seq}")
                } else {
                    String::new()
                }
            );
            let label = label_override
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().take(48).collect())
                .unwrap_or(default_label);
            let rec = SleeveRecord {
                sleeve_id,
                master_id: master.master_id.clone(),
                label,
                model_id: model.tag().into(),
                model_label: model.label().into(),
                symbol: master.symbol.clone(),
                product_type: master.product_type.clone(),
                contract_size_usd: master.contract_size_usd,
                status: SleeveStatus::Paused,
                slot_id: Some(slot.engine_id.clone()),
                preferred_slot_id: Some(slot.engine_id.clone()),
                client_prefix,
                archive_db_path: None,
                allocated_capital_usd: clean_budget,
                historical_capital_usd: clean_budget,
                max_open_qty: round_dp(max_open_qty, 6),
                o12_cap_usd: clean_budget,
                size_multiplier: round_dp(size_multiplier, 2),
                created_utc: utc_now_str(),
                archived_utc: None,
            };
            guard.sleeves.push(rec.clone());
            rec
        };

        Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
        Ok(result_record)
    }

    /// Update an existing non-archived sleeve's budget, max_open_qty, O12 cap, or label.
    #[allow(clippy::too_many_arguments)]
    pub fn update_sleeve_budget(
        &self,
        slots: &[Arc<EngineSlot>],
        sleeve_id: &str,
        allocated_capital_usd: Option<f64>,
        max_open_qty: Option<f64>,
        o12_cap_usd: Option<f64>,
        label: Option<&str>,
    ) -> Result<SleeveRecord, String> {
        let current = self
            .find_sleeve(sleeve_id)
            .ok_or_else(|| format!("ไม่พบ Sub-Account: {sleeve_id}"))?;
        if current.status.is_archived() {
            return Err("ไม่สามารถแก้ไขวงเงินของ Sub-Account ที่ถูก Archive แล้วได้".into());
        }
        let target_cap = allocated_capital_usd.unwrap_or(current.allocated_capital_usd);
        let target_o12 = o12_cap_usd.unwrap_or(current.o12_cap_usd);
        let (valid_cap, valid_o12) = self.validate_allocation(
            &current.master_id,
            Some(&current.sleeve_id),
            target_cap,
            Some(target_o12),
        )?;

        let slot_id = current
            .slot_id
            .as_deref()
            .ok_or_else(|| "Sub-Account นี้ไม่ได้ผูกกับ Engine Slot".to_string())?;
        let slot = slots
            .iter()
            .find(|s| s.engine_id == slot_id)
            .ok_or_else(|| format!("ไม่พบ Engine Slot: {slot_id}"))?;

        {
            let mut eng = slot.engine.lock().expect("engine mutex");
            if let Some(qty) = max_open_qty {
                let qty_dec = Decimal::from_f64(qty)
                    .map(|d| d.round_dp(6).normalize())
                    .filter(|d| *d > Decimal::ZERO)
                    .ok_or_else(|| "เพดานจำนวนเหรียญ (max_open_qty) ไม่ถูกต้อง".to_string())?;
                let step = eng.filters.step_size;
                if step > Decimal::ZERO
                    && (qty_dec % step != Decimal::ZERO || qty_dec < eng.filters.min_qty)
                {
                    return Err("เพดานจำนวนเหรียญไม่ตรง step size หรือต่ำกว่าขั้นต่ำของตลาด".into());
                }
                let mut next_cfg = eng.config.clone();
                next_cfg.max_open_qty = qty_dec;
                eng.save_settings(&next_cfg)?;
                eng.config.max_open_qty = qty_dec;
            }
            if (valid_cap - current.allocated_capital_usd).abs() > 1e-6 {
                let _ = eng
                    .ledger
                    .adjust_capital(valid_cap, "set", "Master Portfolio allocation update", None)
                    .map_err(|e| e.to_string())?;
                eng.config.initial_capital_usdc = valid_cap;
            }
            let o12_dec =
                Decimal::from_f64(valid_o12).ok_or_else(|| "เพดาน O12 ไม่ถูกต้อง".to_string())?;
            eng.set_sleeve_o12_cap(Some(o12_dec))?;
        }

        let mut guard = self.manifest.lock().expect("portfolio manifest mutex");
        let sleeve = guard
            .sleeves
            .iter_mut()
            .find(|s| s.sleeve_id == current.sleeve_id)
            .ok_or_else(|| "Sub-Account หายไปจาก manifest".to_string())?;
        sleeve.allocated_capital_usd = valid_cap;
        sleeve.historical_capital_usd = valid_cap;
        sleeve.o12_cap_usd = valid_o12;
        if let Some(qty) = max_open_qty {
            sleeve.max_open_qty = round_dp(qty, 6);
        }
        if let Some(lbl) = label.map(str::trim).filter(|s| !s.is_empty()) {
            sleeve.label = lbl.chars().take(48).collect();
        }
        let updated = sleeve.clone();
        Self::persist_locked(self.manifest_path.as_deref(), &guard)?;
        Ok(updated)
    }

    /// Build the full 3-tier overview JSON payload (`Grand Total -> Masters -> Sleeves`)
    /// combining live mounted ledgers and read-only archived SQLite snapshots.
    #[must_use]
    pub fn build_overview(&self, slots: &[Arc<EngineSlot>], pm_health: BinancePmHealth) -> Value {
        let manifest = self.manifest_snapshot();
        let slot_map: BTreeMap<&str, &Arc<EngineSlot>> =
            slots.iter().map(|s| (s.engine_id.as_str(), s)).collect();

        let mut master_values = Vec::with_capacity(manifest.masters.len());
        let mut archived_by_model: BTreeMap<String, Vec<Value>> = BTreeMap::new();

        // Grand total accumulators
        let mut grand_capital = 0.0;
        let mut grand_opening_capital = 0.0;
        let mut grand_deposits = 0.0;
        let mut grand_principal_withdrawn = 0.0;
        let mut grand_profit_withdrawn = 0.0;
        let mut grand_cashflow_count = 0usize;
        let mut grand_allocated = 0.0;
        let mut grand_reserve = 0.0;
        let mut grand_realized = 0.0;
        let mut grand_unrealized = 0.0;
        let mut grand_fees = 0.0;
        let mut grand_open_notional = 0.0;
        let mut grand_inventory_cost = 0.0;
        let mut grand_pending_buy_usd = 0.0;
        let mut grand_closed_lots = 0usize;
        let mut grand_winning_lots = 0usize;
        let mut grand_open_lots = 0usize;
        let mut grand_active_sleeves = 0usize;
        let mut grand_archived_sleeves = 0usize;
        let mut grand_curves: Vec<Vec<CurvePoint>> = Vec::new();
        let mut grand_analytics_inputs: Vec<SleeveAnalyticsInput> = Vec::new();

        for master in &manifest.masters {
            let master_sleeves: Vec<&SleeveRecord> = manifest
                .sleeves
                .iter()
                .filter(|s| s.master_id == master.master_id)
                .collect();

            let mut m_allocated = 0.0;
            let mut m_o12_allocated = 0.0;
            let mut m_o12_used = 0.0;
            let mut m_realized = 0.0;
            let mut m_unrealized = 0.0;
            let mut m_fees = 0.0;
            let mut m_net_open_qty = 0.0;
            let mut m_total_max_qty = 0.0;
            let mut m_inv_cost = 0.0;
            let mut m_pending_buy_usd = 0.0;
            let mut m_open_notional = 0.0;
            let mut m_closed_lots = 0usize;
            let mut m_winning_lots = 0usize;
            let mut m_open_lots = 0usize;
            let mut m_active_count = 0usize;
            let mut m_archived_count = 0usize;
            let mut m_last_price = 0.0;
            let mut sleeve_values = Vec::with_capacity(master_sleeves.len());
            let mut master_sleeve_curves: Vec<Vec<CurvePoint>> = Vec::new();
            let mut master_analytics_inputs: Vec<SleeveAnalyticsInput> = Vec::new();
            let mut sleeve_comparison = Vec::new();

            for sleeve in &master_sleeves {
                let stats = if sleeve.status.is_archived() {
                    compute_archived_sleeve_stats(sleeve)
                } else if let Some(slot_id) = sleeve.slot_id.as_deref() {
                    if let Some(slot) = slot_map.get(slot_id) {
                        compute_live_sleeve_stats(slot, master.zone_low)
                    } else {
                        SleeveStats::default()
                    }
                } else {
                    SleeveStats::default()
                };

                if stats.last_price > 0.0 {
                    m_last_price = stats.last_price;
                }

                // Realized P/L & closed lot stats ALWAYS roll up (including Archived sleeves!).
                m_realized += stats.realized_pnl_usd;
                m_fees += stats.total_fees_usd;
                m_closed_lots += stats.closed_lots;
                m_winning_lots += stats.winning_lots;
                if !stats.curve.is_empty() {
                    master_sleeve_curves.push(stats.curve.clone());
                    grand_curves.push(stats.curve.clone());
                }

                let live_status = if sleeve.status.is_archived() {
                    m_archived_count += 1;
                    SleeveStatus::Archived
                } else {
                    m_active_count += 1;
                    m_allocated += sleeve.allocated_capital_usd;
                    m_o12_allocated += sleeve.o12_cap_usd;
                    m_o12_used += stats.o12_used_usd;
                    m_unrealized += stats.unrealized_pnl_usd;
                    m_net_open_qty += stats.open_qty;
                    m_total_max_qty += sleeve.max_open_qty;
                    m_inv_cost += stats.inventory_cost_usd;
                    m_pending_buy_usd += stats.pending_buy_usd;
                    m_open_notional += stats.open_notional_usd;
                    m_open_lots += stats.open_lots;
                    if stats.drain_only {
                        SleeveStatus::DrainOnly
                    } else if stats.running {
                        SleeveStatus::Active
                    } else {
                        SleeveStatus::Paused
                    }
                };

                let cap_denom = if sleeve.allocated_capital_usd > 0.0 {
                    sleeve.allocated_capital_usd
                } else {
                    sleeve.historical_capital_usd
                };
                let roi_pct = if cap_denom > 0.0 {
                    round_dp((stats.net_pnl_usd / cap_denom) * 100.0, 2)
                } else {
                    0.0
                };
                let eff_lev = if sleeve.allocated_capital_usd > 0.0 {
                    round_dp(stats.open_notional_usd / sleeve.allocated_capital_usd, 2)
                } else {
                    0.0
                };
                let o12_rem = (sleeve.o12_cap_usd - stats.o12_used_usd).max(0.0);
                let (used_buying_usd, safe_transferable_usd, hard_transferable_usd) =
                    if live_status.is_archived() {
                        (0.0, 0.0, 0.0)
                    } else {
                        compute_sleeve_transfer_limits(
                            sleeve.allocated_capital_usd,
                            stats.inventory_cost_usd,
                            stats.pending_buy_usd,
                        )
                    };

                let model_resumable = master.product_type == "COIN_M"
                    || StrategyModel::parse(&sleeve.model_id).is_some();
                let archive_file_ok = sleeve
                    .archive_db_path
                    .as_ref()
                    .is_some_and(|p| Path::new(p).is_file());

                if live_status.is_archived() {
                    let key = format!("{}:{}", master.master_id, sleeve.model_id);
                    archived_by_model.entry(key).or_default().push(json!({
                        "sleeve_id": sleeve.sleeve_id,
                        "label": sleeve.label,
                        "model_id": sleeve.model_id,
                        "model_label": sleeve.model_label,
                        "closed_lots": stats.closed_lots,
                        "realized_pnl_usd": round_dp(stats.realized_pnl_usd, 4),
                        "win_rate_pct": stats.win_rate_pct,
                        "historical_capital_usd": round_dp(sleeve.historical_capital_usd, 2),
                        "archived_utc": sleeve.archived_utc,
                        "can_resume": model_resumable && archive_file_ok,
                    }));
                }

                sleeve_comparison.push(json!({
                    "sleeve_id": sleeve.sleeve_id,
                    "label": sleeve.label,
                    "model_label": sleeve.model_label,
                    "status": live_status,
                    "curve": downsample_curve(&stats.curve, 120),
                }));

                let ana_in = SleeveAnalyticsInput {
                    is_archived: live_status.is_archived(),
                    is_benchmark_source: true,
                    realized_pnl_usd: stats.realized_pnl_usd,
                    closed_events: stats.closed_events.clone(),
                    snapshots: stats.snapshots.clone(),
                    buy_turnover_usdc: stats.buy_turnover_usdc,
                    sell_turnover_usdc: stats.sell_turnover_usdc,
                    buy_vol_qty: stats.buy_vol_qty,
                    sell_vol_qty: stats.sell_vol_qty,
                    total_fees_usd: stats.total_fees_usd,
                    matched_trade_count: stats.matched_trade_count,
                    maker_trade_count: stats.maker_trade_count,
                    monthly_volume: stats.monthly_volume.clone(),
                };
                let mut grand_ana_in = ana_in.clone();
                grand_ana_in.is_benchmark_source = master.symbol.eq_ignore_ascii_case("ETHUSDC");
                master_analytics_inputs.push(ana_in);
                grand_analytics_inputs.push(grand_ana_in);

                sleeve_values.push(json!({
                    "sleeve_id": sleeve.sleeve_id,
                    "master_id": sleeve.master_id,
                    "label": sleeve.label,
                    "model_id": sleeve.model_id,
                    "model_label": sleeve.model_label,
                    "symbol": sleeve.symbol,
                    "product_type": sleeve.product_type,
                    "qty_unit": master.qty_unit,
                    "status": live_status,
                    "slot_id": sleeve.slot_id,
                    "preferred_slot_id": sleeve.preferred_slot_id,
                    "client_prefix": sleeve.client_prefix,
                    "allocated_capital_usd": round_dp(sleeve.allocated_capital_usd, 2),
                    "historical_capital_usd": round_dp(sleeve.historical_capital_usd, 2),
                    "max_open_qty": round_dp(sleeve.max_open_qty, 6),
                    "size_multiplier": round_dp(sleeve.size_multiplier, 2),
                    "o12_cap_usd": round_dp(sleeve.o12_cap_usd, 2),
                    "o12_used_usd": round_dp(stats.o12_used_usd, 2),
                    "o12_remaining_usd": round_dp(o12_rem, 2),
                    "realized_pnl_usd": round_dp(stats.realized_pnl_usd, 4),
                    "unrealized_pnl_usd": round_dp(stats.unrealized_pnl_usd, 4),
                    "net_pnl_usd": round_dp(stats.net_pnl_usd, 4),
                    "total_fees_usd": round_dp(stats.total_fees_usd, 4),
                    "roi_pct": roi_pct,
                    "effective_leverage": eff_lev,
                    "closed_lots": stats.closed_lots,
                    "winning_lots": stats.winning_lots,
                    "win_rate_pct": stats.win_rate_pct,
                    "avg_pnl_per_lot": stats.avg_pnl_per_lot,
                    "avg_hold_hours": stats.avg_hold_hours,
                    "open_lots": stats.open_lots,
                    "open_buy_lots": stats.open_buy_lots,
                    "open_qty": round_dp(stats.open_qty, 6),
                    "pending_buy_qty": round_dp(stats.pending_buy_qty, 6),
                    "pending_buy_usd": round_dp(stats.pending_buy_usd, 2),
                    "inventory_cost_usd": round_dp(stats.inventory_cost_usd, 2),
                    "used_buying_usd": used_buying_usd,
                    "safe_transferable_usd": safe_transferable_usd,
                    "hard_transferable_usd": hard_transferable_usd,
                    "open_notional_usd": round_dp(stats.open_notional_usd, 2),
                    "max_drawdown_usd": stats.max_drawdown_usd,
                    "max_drawdown_pct": stats.max_drawdown_pct,
                    "last_price": round_dp(stats.last_price, 4),
                    "last_trade_utc": stats.last_trade_utc,
                    "running": stats.running,
                    "drain_only": stats.drain_only,
                    "ws_connected": stats.ws_connected,
                    "entry_gate_reason": stats.entry_gate_reason,
                    "kill_switch": stats.kill_switch,
                    "created_utc": sleeve.created_utc,
                    "archived_utc": sleeve.archived_utc,
                    "can_archive": !live_status.is_archived() && !stats.running && stats.open_lots == 0 && stats.open_buy_lots == 0,
                    "can_resume": live_status.is_archived() && model_resumable && archive_file_ok,
                }));
            }

            let cf_tot =
                compute_master_cashflow_totals(&manifest.cashflow_ledger, &master.master_id);
            let m_net_principal = if cf_tot.active_entries_count > 0 {
                cf_tot.net_principal_usd
            } else {
                master.capital_usd
            };
            let m_opening_cap = if cf_tot.opening_capital_usd > 0.0 {
                cf_tot.opening_capital_usd
            } else {
                m_net_principal
            };
            let m_reserve = (m_net_principal - m_allocated).max(0.0);
            let m_net_pnl = m_realized + m_unrealized;
            let m_retained_realized = m_realized - cf_tot.profit_withdrawn_usd;
            let m_withdrawable_profit = m_retained_realized.max(0.0);
            let m_withdrawable_principal = m_reserve.min((m_net_principal - 1.0).max(0.0));
            let m_nav = m_net_principal + m_retained_realized + m_unrealized;
            let m_simple_roi = if m_net_principal > 0.0 {
                round_dp((m_net_pnl / m_net_principal) * 100.0, 2)
            } else {
                0.0
            };
            let m_curve = merge_curves(&master_sleeve_curves);
            let m_twr_flows =
                collect_twr_flows(&manifest.cashflow_ledger, Some(&master.master_id), true);
            let m_twr_roi = compute_twr_roi_pct(
                m_opening_cap,
                &m_twr_flows,
                &m_curve,
                m_net_pnl,
                m_unrealized,
            );
            let m_roi = m_twr_roi;
            let m_eff_lev = if m_net_principal > 0.0 {
                round_dp(m_open_notional / m_net_principal, 2)
            } else {
                0.0
            };
            let m_win_rate = if m_closed_lots > 0 {
                round_dp((m_winning_lots as f64 / m_closed_lots as f64) * 100.0, 1)
            } else {
                0.0
            };
            let m_o12_rem = (master.o12_cap_usd - m_o12_used).max(0.0);
            let m_o12_unallocated = (master.o12_cap_usd - m_o12_allocated).max(0.0);
            let (m_dd_usd, m_dd_pct) = compute_max_drawdown(&m_curve, m_net_principal);
            let m_bench_label = if master.product_type == "COIN_M" {
                master.symbol.trim_end_matches("USD_PERP").to_string()
            } else {
                master.qty_unit.clone()
            };
            let m_ext_flow_pairs: Vec<(i64, f64)> = m_twr_flows
                .iter()
                .map(|(ts, delta, _)| (*ts, *delta))
                .collect();
            let m_analytics = build_consolidated_analytics(
                &master_analytics_inputs,
                m_opening_cap,
                m_net_principal,
                &m_ext_flow_pairs,
                m_open_notional,
                m_inv_cost,
                m_pending_buy_usd,
                &m_bench_label,
                Some(&master.qty_unit),
            );

            let free_slots: Vec<String> = slots
                .iter()
                .filter_map(|slot| {
                    let eng = slot.engine.lock().expect("engine mutex");
                    if !eng.is_configured()
                        && eng.config.symbol.eq_ignore_ascii_case(&master.symbol)
                        && product_type_str(eng.config.product_type) == master.product_type
                    {
                        Some(slot.engine_id.clone())
                    } else {
                        None
                    }
                })
                .collect();

            let model_options: Vec<Value> = if master.symbol.eq_ignore_ascii_case("ETHUSDC")
                && master.product_type == "USD_M"
            {
                StrategyModel::ALL
                    .into_iter()
                    .map(|m| json!({"id": m.tag(), "label": m.label(), "signal_spec": m.signal_spec()}))
                    .collect()
            } else {
                vec![
                    json!({"id": "B428", "label": "B-428", "signal_spec": "tf30m:rsi_trend_21_50_50"}),
                ]
            };

            grand_capital += m_net_principal;
            grand_opening_capital += m_opening_cap;
            grand_deposits += cf_tot.total_deposits_usd;
            grand_principal_withdrawn += cf_tot.principal_withdrawn_usd;
            grand_profit_withdrawn += cf_tot.profit_withdrawn_usd;
            grand_cashflow_count += cf_tot.active_entries_count;
            grand_allocated += m_allocated;
            grand_reserve += m_reserve;
            grand_realized += m_realized;
            grand_unrealized += m_unrealized;
            grand_fees += m_fees;
            grand_open_notional += m_open_notional;
            grand_inventory_cost += m_inv_cost;
            grand_pending_buy_usd += m_pending_buy_usd;
            grand_closed_lots += m_closed_lots;
            grand_winning_lots += m_winning_lots;
            grand_open_lots += m_open_lots;
            grand_active_sleeves += m_active_count;
            grand_archived_sleeves += m_archived_count;

            master_values.push(json!({
                "master_id": master.master_id,
                "label": master.label,
                "symbol": master.symbol,
                "product_type": master.product_type,
                "contract_size_usd": master.contract_size_usd,
                "qty_unit": master.qty_unit,
                "capital_usd": round_dp(m_net_principal, 2),
                "net_principal_usd": round_dp(m_net_principal, 2),
                "opening_capital_usd": round_dp(m_opening_cap, 2),
                "total_deposits_usd": round_dp(cf_tot.total_deposits_usd, 2),
                "principal_withdrawn_usd": round_dp(cf_tot.principal_withdrawn_usd, 2),
                "transfer_in_usd": round_dp(cf_tot.transfer_in_usd, 2),
                "transfer_out_usd": round_dp(cf_tot.transfer_out_usd, 2),
                "profit_withdrawn_usd": round_dp(cf_tot.profit_withdrawn_usd, 2),
                "retained_realized_usd": round_dp(m_retained_realized, 4),
                "withdrawable_profit_usd": round_dp(m_withdrawable_profit, 2),
                "withdrawable_principal_usd": round_dp(m_withdrawable_principal, 2),
                "cashflow_count": cf_tot.active_entries_count,
                "allocated_capital_usd": round_dp(m_allocated, 2),
                "unallocated_reserve_usd": round_dp(m_reserve, 2),
                "allocation_pct": if m_net_principal > 0.0 {
                    round_dp((m_allocated / m_net_principal) * 100.0, 1)
                } else { 0.0 },
                "o12_cap_usd": round_dp(master.o12_cap_usd, 2),
                "o12_allocated_usd": round_dp(m_o12_allocated, 2),
                "o12_unallocated_usd": round_dp(m_o12_unallocated, 2),
                "o12_used_usd": round_dp(m_o12_used, 2),
                "o12_remaining_usd": round_dp(m_o12_rem, 2),
                "zone_low": master.zone_low,
                "zone_high": master.zone_high,
                "last_price": round_dp(m_last_price, 4),
                "nav_usd": round_dp(m_nav, 2),
                "realized_pnl_usd": round_dp(m_realized, 4),
                "unrealized_pnl_usd": round_dp(m_unrealized, 4),
                "net_pnl_usd": round_dp(m_net_pnl, 4),
                "total_fees_usd": round_dp(m_fees, 4),
                "roi_pct": m_roi,
                "twr_roi_pct": m_twr_roi,
                "simple_roi_pct": m_simple_roi,
                "net_open_qty": round_dp(m_net_open_qty, 6),
                "total_max_open_qty": round_dp(m_total_max_qty, 6),
                "inventory_cost_usd": round_dp(m_inv_cost, 2),
                "open_notional_usd": round_dp(m_open_notional, 2),
                "effective_leverage": m_eff_lev,
                "closed_lots": m_closed_lots,
                "winning_lots": m_winning_lots,
                "win_rate_pct": m_win_rate,
                "open_lots": m_open_lots,
                "max_drawdown_usd": m_dd_usd,
                "max_drawdown_pct": m_dd_pct,
                "active_sleeves_count": m_active_count,
                "archived_sleeves_count": m_archived_count,
                "free_slots": free_slots,
                "model_options": model_options,
                "equity_curve": downsample_curve(&m_curve, MAX_CURVE_POINTS),
                "sleeve_curves": sleeve_comparison,
                "analytics": m_analytics,
                "sleeves": sleeve_values,
            }));
        }

        let grand_net_pnl = grand_realized + grand_unrealized;
        let grand_retained_realized = grand_realized - grand_profit_withdrawn;
        let grand_withdrawable_profit = grand_retained_realized.max(0.0);
        let grand_total_withdrawn = grand_principal_withdrawn + grand_profit_withdrawn;
        let grand_nav = grand_capital + grand_retained_realized + grand_unrealized;
        let grand_simple_roi = if grand_capital > 0.0 {
            round_dp((grand_net_pnl / grand_capital) * 100.0, 2)
        } else {
            0.0
        };
        let grand_curve = merge_curves(&grand_curves);
        let grand_twr_flows = collect_twr_flows(&manifest.cashflow_ledger, None, false);
        let grand_twr_roi = compute_twr_roi_pct(
            grand_opening_capital,
            &grand_twr_flows,
            &grand_curve,
            grand_net_pnl,
            grand_unrealized,
        );
        let grand_roi = grand_twr_roi;
        let grand_eff_lev = if grand_capital > 0.0 {
            round_dp(grand_open_notional / grand_capital, 2)
        } else {
            0.0
        };
        let grand_win_rate = if grand_closed_lots > 0 {
            round_dp(
                (grand_winning_lots as f64 / grand_closed_lots as f64) * 100.0,
                1,
            )
        } else {
            0.0
        };
        let (grand_dd_usd, grand_dd_pct) = compute_max_drawdown(&grand_curve, grand_capital);
        let grand_ext_flow_pairs: Vec<(i64, f64)> = grand_twr_flows
            .iter()
            .map(|(ts, delta, _)| (*ts, *delta))
            .collect();
        let grand_analytics = build_consolidated_analytics(
            &grand_analytics_inputs,
            grand_opening_capital,
            grand_capital,
            &grand_ext_flow_pairs,
            grand_open_notional,
            grand_inventory_cost,
            grand_pending_buy_usd,
            "ETH",
            None,
        );
        let cashflow_ledger_view = build_cashflow_ledger_view(&manifest);

        json!({
            "schema_version": MANIFEST_SCHEMA_VERSION,
            "as_of_utc": utc_now_str(),
            "grand_total": {
                "total_capital_usd": round_dp(grand_capital, 2),
                "net_principal_usd": round_dp(grand_capital, 2),
                "opening_capital_usd": round_dp(grand_opening_capital, 2),
                "total_deposits_usd": round_dp(grand_deposits, 2),
                "principal_withdrawn_usd": round_dp(grand_principal_withdrawn, 2),
                "profit_withdrawn_usd": round_dp(grand_profit_withdrawn, 2),
                "total_withdrawn_usd": round_dp(grand_total_withdrawn, 2),
                "retained_realized_usd": round_dp(grand_retained_realized, 4),
                "withdrawable_profit_usd": round_dp(grand_withdrawable_profit, 2),
                "cashflow_count": grand_cashflow_count,
                "allocated_capital_usd": round_dp(grand_allocated, 2),
                "unallocated_reserve_usd": round_dp(grand_reserve, 2),
                "allocation_pct": if grand_capital > 0.0 {
                    round_dp((grand_allocated / grand_capital) * 100.0, 1)
                } else { 0.0 },
                "grand_nav_usd": round_dp(grand_nav, 2),
                "realized_pnl_usd": round_dp(grand_realized, 4),
                "unrealized_pnl_usd": round_dp(grand_unrealized, 4),
                "net_pnl_usd": round_dp(grand_net_pnl, 4),
                "total_fees_usd": round_dp(grand_fees, 4),
                "roi_pct": grand_roi,
                "twr_roi_pct": grand_twr_roi,
                "simple_roi_pct": grand_simple_roi,
                "effective_leverage": grand_eff_lev,
                "inventory_cost_usd": round_dp(grand_inventory_cost, 2),
                "open_notional_usd": round_dp(grand_open_notional, 2),
                "closed_lots": grand_closed_lots,
                "winning_lots": grand_winning_lots,
                "win_rate_pct": grand_win_rate,
                "open_lots": grand_open_lots,
                "max_drawdown_usd": grand_dd_usd,
                "max_drawdown_pct": grand_dd_pct,
                "masters_count": master_values.len(),
                "active_sleeves_count": grand_active_sleeves,
                "archived_sleeves_count": grand_archived_sleeves,
                "equity_curve": downsample_curve(&grand_curve, MAX_CURVE_POINTS),
                "analytics": grand_analytics,
            },
            "binance_pm_health": pm_health,
            "masters": master_values,
            "archived_by_model": archived_by_model,
            "cashflow_ledger": cashflow_ledger_view,
        })
    }
}

fn next_sleeve_sequence(sleeves: &[SleeveRecord], master_id: &str, model_id: &str) -> usize {
    sleeves
        .iter()
        .filter(|s| s.master_id == master_id && s.model_id.eq_ignore_ascii_case(model_id))
        .count()
        + 1
}

fn bootstrap_from_slots(slots: &[Arc<EngineSlot>]) -> PortfolioManifest {
    let mut manifest = PortfolioManifest::default();
    let now = utc_now_str();

    for slot in slots {
        let mut eng = slot.engine.lock().expect("engine mutex");
        let symbol = eng.config.symbol.clone();
        let pt = eng.config.product_type;
        let master_id = master_id_for(&symbol, pt);
        let qty_unit = eng.config.qty_unit();
        let zone_low = eng.config.zone_low.to_f64().unwrap_or(0.0);
        let zone_high = eng.config.zone_high.to_f64().unwrap_or(0.0);
        let o12_cap = eng.config.max_portfolio_loss_usd.to_f64().unwrap_or(400.0);

        if !manifest.masters.iter().any(|m| m.master_id == master_id) {
            manifest.masters.push(MasterPortfolioRecord {
                master_id: master_id.clone(),
                label: master_label_for(&symbol, pt),
                symbol: symbol.clone(),
                product_type: product_type_str(pt).into(),
                contract_size_usd: pt.contract_size_usd().and_then(|c| c.to_f64()),
                qty_unit: qty_unit.clone(),
                capital_usd: 0.0,
                o12_cap_usd: round_dp(o12_cap, 2),
                zone_low,
                zone_high,
                created_utc: now.clone(),
            });
        }

        if !eng.is_configured() {
            continue;
        }

        let (model_id, model_label) = model_tag_and_label(&eng.config, &slot.model_label);
        let cap_usd = eng
            .ledger
            .get_capital_base_usdc()
            .ok()
            .filter(|v| v.is_finite() && *v >= 1.0)
            .unwrap_or(eng.config.initial_capital_usdc.max(1.0));
        let max_open_qty = eng.config.max_open_qty.to_f64().unwrap_or(0.0);
        let size_multiplier = eng.config.size_multiplier;
        let client_prefix = eng.config.client_prefix.clone();

        let summary = eng.ledger.summary(eng.telemetry.mark_price).ok();
        let open_count = summary
            .as_ref()
            .map_or(0, |s| s.open_buy_orders + s.holding_lots + s.open_tp_orders);
        let closed_count = summary.as_ref().map_or(0, |s| s.closed_trades);

        let should_auto_archive = eng.config.is_extra_eth()
            && !eng.telemetry.running
            && open_count == 0
            && closed_count > 0;

        let seq = next_sleeve_sequence(&manifest.sleeves, &master_id, &model_id);
        let sleeve_id = format!(
            "sleeve_{}_{}_{}",
            master_id.trim_start_matches("master_"),
            model_id.to_ascii_lowercase(),
            seq
        );
        let base_unit = if pt.is_coin_m() {
            symbol.trim_end_matches("USD_PERP").to_string()
        } else {
            qty_unit.clone()
        };
        let label = format!(
            "{base_unit} · {model_label}{}",
            if seq > 1 {
                format!(" #{seq}")
            } else {
                String::new()
            }
        );

        if let Some(master) = manifest
            .masters
            .iter_mut()
            .find(|m| m.master_id == master_id)
        {
            master.capital_usd = round_dp(master.capital_usd + cap_usd, 2);
            master.o12_cap_usd = master.capital_usd;
        }

        if should_auto_archive {
            match eng.retire_eth_bot(&format!("{}_auto_archive", slot.engine_id)) {
                Ok(backup_path) => {
                    manifest.sleeves.push(SleeveRecord {
                        sleeve_id,
                        master_id,
                        label,
                        model_id,
                        model_label,
                        symbol,
                        product_type: product_type_str(pt).into(),
                        contract_size_usd: pt.contract_size_usd().and_then(|c| c.to_f64()),
                        status: SleeveStatus::Archived,
                        slot_id: None,
                        preferred_slot_id: Some(slot.engine_id.clone()),
                        client_prefix,
                        archive_db_path: Some(backup_path.to_string_lossy().into_owned()),
                        allocated_capital_usd: 0.0,
                        historical_capital_usd: round_dp(cap_usd, 2),
                        max_open_qty: round_dp(max_open_qty, 6),
                        o12_cap_usd: 0.0,
                        size_multiplier: round_dp(size_multiplier, 2),
                        created_utc: now.clone(),
                        archived_utc: Some(now.clone()),
                    });
                    continue;
                }
                Err(_) => {
                    // Fallback: keep mounted as Paused if archival failed for any reason.
                }
            }
        }

        let status = if eng.config.drain_only {
            SleeveStatus::DrainOnly
        } else if eng.telemetry.running {
            SleeveStatus::Active
        } else {
            SleeveStatus::Paused
        };
        manifest.sleeves.push(SleeveRecord {
            sleeve_id,
            master_id,
            label,
            model_id,
            model_label,
            symbol,
            product_type: product_type_str(pt).into(),
            contract_size_usd: pt.contract_size_usd().and_then(|c| c.to_f64()),
            status,
            slot_id: Some(slot.engine_id.clone()),
            preferred_slot_id: Some(slot.engine_id.clone()),
            client_prefix,
            archive_db_path: None,
            allocated_capital_usd: round_dp(cap_usd, 2),
            historical_capital_usd: round_dp(cap_usd, 2),
            max_open_qty: round_dp(max_open_qty, 6),
            o12_cap_usd: 0.0,
            size_multiplier: round_dp(size_multiplier, 2),
            created_utc: now.clone(),
            archived_utc: None,
        });
    }

    let master_ids: Vec<String> = manifest
        .masters
        .iter()
        .map(|m| m.master_id.clone())
        .collect();
    for mid in master_ids {
        rebalance_sleeve_o12_within_master(&mut manifest, &mid, slots);
    }
    ensure_cashflow_opening_balances(&mut manifest, slots);
    manifest
}

fn reconcile_manifest_with_slots(manifest: &mut PortfolioManifest, slots: &[Arc<EngineSlot>]) {
    ensure_cashflow_opening_balances(manifest, slots);
    sync_master_capitals_from_ledger(manifest);

    let slot_map: BTreeMap<&str, &Arc<EngineSlot>> =
        slots.iter().map(|s| (s.engine_id.as_str(), s)).collect();

    for sleeve in &mut manifest.sleeves {
        if sleeve.status.is_archived() {
            sleeve.o12_cap_usd = 0.0;
            continue;
        }
        sleeve.o12_cap_usd = round_dp(sleeve.allocated_capital_usd, 2);
        let Some(slot_id) = sleeve.slot_id.as_deref() else {
            continue;
        };
        let Some(slot) = slot_map.get(slot_id) else {
            continue;
        };
        let mut eng = slot.engine.lock().expect("engine mutex");
        if !eng.is_configured() {
            continue;
        }
        if let Some(active) = eng.active_model() {
            if sleeve.model_id != active.tag() {
                let prev_default = format!("ETH · {}", sleeve.model_label);
                if sleeve.label == prev_default {
                    sleeve.label = format!("ETH · {}", active.label());
                }
                sleeve.model_id = active.tag().into();
                sleeve.model_label = active.label().into();
            }
        }
        if sleeve.status == SleeveStatus::DrainOnly {
            eng.set_drain_only(true);
        }
        if sleeve.o12_cap_usd >= 1.0 {
            if let Some(d) = Decimal::from_f64(sleeve.o12_cap_usd) {
                let _ = eng.set_sleeve_o12_cap(Some(d));
            }
        }
    }
    propagate_master_budgets_to_slots(&manifest.masters, slots);
}

fn compute_sleeve_transfer_limits(
    allocated_capital_usd: f64,
    inventory_cost_usd: f64,
    pending_buy_usd: f64,
) -> (f64, f64, f64) {
    let used_raw = (inventory_cost_usd.max(0.0) + pending_buy_usd.max(0.0)).max(0.0);
    let safe_floor = used_raw.max(1.0);
    let safe_raw = (allocated_capital_usd - safe_floor).max(0.0);
    let hard_raw = (allocated_capital_usd - 1.0).max(0.0);
    let floor_cents = |v: f64| -> f64 { ((v * 100.0 + 1e-9).floor() / 100.0).max(0.0) };
    (
        round_dp(used_raw, 2),
        floor_cents(safe_raw),
        floor_cents(hard_raw),
    )
}

fn apply_slot_budget_atomic(
    slot: &Arc<EngineSlot>,
    new_cap: f64,
    note: &str,
) -> Result<(f64, Option<Decimal>), String> {
    let mut eng = slot.engine.lock().expect("engine mutex");
    let prev_cap = eng
        .ledger
        .get_capital_base_usdc()
        .unwrap_or(eng.config.initial_capital_usdc);
    let prev_o12 = eng.config.sleeve_o12_loss_cap_usd;
    let o12_dec =
        Decimal::from_f64(new_cap).ok_or_else(|| "เพดานวงเงินซื้อ 1x ไม่ถูกต้อง".to_string())?;
    let _ = eng
        .ledger
        .adjust_capital(new_cap, "set", note, None)
        .map_err(|e| e.to_string())?;
    eng.config.initial_capital_usdc = new_cap;
    if let Err(err) = eng.set_sleeve_o12_cap(Some(o12_dec)) {
        let _ =
            eng.ledger
                .adjust_capital(prev_cap, "set", "Rollback failed portfolio transfer", None);
        eng.config.initial_capital_usdc = prev_cap;
        return Err(err);
    }
    Ok((prev_cap, prev_o12))
}

fn rollback_slot_budget(slot: &Arc<EngineSlot>, prev_cap: f64, prev_o12: Option<Decimal>) {
    let mut eng = slot.engine.lock().expect("engine mutex");
    let _ = eng
        .ledger
        .adjust_capital(prev_cap, "set", "Rollback failed portfolio transfer", None);
    eng.config.initial_capital_usdc = prev_cap;
    let _ = eng.set_sleeve_o12_cap(prev_o12);
}

fn propagate_master_budgets_to_slots(masters: &[MasterPortfolioRecord], slots: &[Arc<EngineSlot>]) {
    for master in masters {
        let Some(budget_dec) = Decimal::from_f64(round_dp(master.capital_usd, 2))
            .and_then(|d| validate_o12_loss_cap(d).ok())
        else {
            continue;
        };
        for slot in slots {
            let mut eng = slot.engine.lock().expect("engine mutex");
            if eng.config.symbol.eq_ignore_ascii_case(&master.symbol)
                && product_type_str(eng.config.product_type) == master.product_type
            {
                if !eng.config.is_extra_eth() && eng.is_configured() {
                    let _ = eng.save_o12_loss_cap(budget_dec);
                } else {
                    eng.config.max_portfolio_loss_usd = budget_dec;
                }
            }
        }
    }
}

fn compute_rebalanced_sleeve_o12(
    manifest: &mut PortfolioManifest,
    master_id: &str,
) -> Vec<(String, f64)> {
    let mut updates = Vec::new();
    for sleeve in &mut manifest.sleeves {
        if sleeve.master_id != master_id {
            continue;
        }
        if sleeve.status.is_archived() {
            sleeve.o12_cap_usd = 0.0;
            continue;
        }
        sleeve.o12_cap_usd = round_dp(sleeve.allocated_capital_usd, 2);
        if let Some(slot_id) = sleeve.slot_id.clone() {
            updates.push((slot_id, sleeve.o12_cap_usd));
        }
    }
    updates
}

fn apply_sleeve_o12_updates_to_slots(slots: &[Arc<EngineSlot>], updates: &[(String, f64)]) {
    for (slot_id, o12_usd) in updates {
        if let Some(slot) = slots.iter().find(|s| s.engine_id == *slot_id) {
            let mut eng = slot.engine.lock().expect("engine mutex");
            if let Some(d) = Decimal::from_f64(*o12_usd) {
                let _ = eng.set_sleeve_o12_cap(Some(d));
            }
        }
    }
}

fn rebalance_sleeve_o12_within_master(
    manifest: &mut PortfolioManifest,
    master_id: &str,
    slots: &[Arc<EngineSlot>],
) {
    let updates = compute_rebalanced_sleeve_o12(manifest, master_id);
    apply_sleeve_o12_updates_to_slots(slots, &updates);
}

fn compute_live_sleeve_stats(slot: &Arc<EngineSlot>, master_zone_low: f64) -> SleeveStats {
    let eng = slot.engine.lock().expect("engine mutex");
    let mark = if eng.telemetry.mark_price > 0.0 {
        eng.telemetry.mark_price
    } else {
        eng.telemetry.last_price
    };
    let contract_size = eng
        .filters
        .product_type
        .contract_size_usd()
        .and_then(|c| c.to_f64());
    let zone_low = eng.config.zone_low.to_f64().unwrap_or(master_zone_low);
    let cap_base = eng
        .ledger
        .get_capital_base_usdc()
        .unwrap_or(eng.config.initial_capital_usdc);
    let mut stats = compute_stats_from_ledger(&eng.ledger, mark, contract_size, zone_low, cap_base);
    stats.last_price = mark;
    stats.running = eng.telemetry.running;
    stats.drain_only = eng.config.drain_only;
    stats.ws_connected = eng.telemetry.ws_connected;
    stats.entry_gate_reason = eng.telemetry.entry_gate_reason.clone();
    stats.kill_switch = format!("{:?}", eng.telemetry.kill_switch);
    stats
}

fn compute_archived_sleeve_stats(sleeve: &SleeveRecord) -> SleeveStats {
    let Some(path) = sleeve.archive_db_path.as_deref() else {
        return SleeveStats::default();
    };
    let Ok(store) =
        LedgerStore::open_readonly(path, &sleeve.client_prefix, sleeve.contract_size_usd)
    else {
        return SleeveStats::default();
    };
    let cap_base = if sleeve.historical_capital_usd > 0.0 {
        sleeve.historical_capital_usd
    } else {
        store.get_capital_base_usdc().unwrap_or(1.0)
    };
    let mut stats = compute_stats_from_ledger(&store, 0.0, sleeve.contract_size_usd, 0.0, cap_base);
    stats.unrealized_pnl_usd = 0.0;
    stats.net_pnl_usd = stats.realized_pnl_usd;
    stats.o12_used_usd = 0.0;
    stats.open_lots = 0;
    stats.open_buy_lots = 0;
    stats.open_qty = 0.0;
    stats.pending_buy_qty = 0.0;
    stats.inventory_cost_usd = 0.0;
    stats.open_notional_usd = 0.0;
    stats.entry_gate_reason = "ARCHIVED".into();
    stats
}

fn compute_stats_from_ledger(
    ledger: &LedgerStore,
    mark_price: f64,
    contract_size_usd: Option<f64>,
    zone_low: f64,
    capital_base: f64,
) -> SleeveStats {
    let summary = ledger.summary(mark_price).ok();
    let all_lots = ledger.list_lots(None).unwrap_or_default();
    let trades = ledger.list_matched_trades(50_000).unwrap_or_default();
    let snapshots = ledger.list_equity_snapshots(2_500).unwrap_or_default();

    let mut closed_lots: Vec<&LotRecord> = Vec::new();
    let mut open_lots = 0usize;
    let mut open_buy_lots = 0usize;
    let mut open_qty = 0.0;
    let mut pending_buy_qty = 0.0;
    let mut pending_buy_usd = 0.0;
    let mut inv_cost_usd = 0.0;
    let mut open_notional_usd = 0.0;
    let mut o12_used_usd = 0.0;
    let mut last_trade_utc = String::new();

    let _ = zone_low;
    for lot in &all_lots {
        if !lot.updated_utc.is_empty() && lot.updated_utc > last_trade_utc {
            last_trade_utc = lot.updated_utc.clone();
        }
        match lot.status.as_str() {
            "CLOSED" => closed_lots.push(lot),
            "OPEN_BUY" => {
                open_buy_lots += 1;
                pending_buy_qty += lot.target_qty;
                let buy_cost =
                    notional_usd(lot.target_qty, lot.target_buy_price, contract_size_usd);
                pending_buy_usd += buy_cost;
                o12_used_usd += buy_cost;
            }
            "HOLDING" | "OPEN_TP" => {
                let rem = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                if rem > 1e-9 {
                    open_lots += 1;
                    open_qty += rem;
                    let cost = notional_usd(rem, lot.avg_entry_price, contract_size_usd);
                    inv_cost_usd += cost;
                    o12_used_usd += cost;
                    let ref_px = if mark_price > 0.0 {
                        mark_price
                    } else {
                        lot.avg_entry_price
                    };
                    open_notional_usd += notional_usd(rem, ref_px, contract_size_usd);
                }
            }
            _ => {}
        }
    }

    closed_lots.sort_by(|a, b| {
        a.updated_utc
            .cmp(&b.updated_utc)
            .then_with(|| a.lot_id.cmp(&b.lot_id))
    });

    let mut winning_lots = 0usize;
    let mut hold_hours_sum = 0.0;
    let mut hold_hours_cnt = 0usize;
    let mut cum_pnl = 0.0;
    let mut curve = Vec::with_capacity(closed_lots.len());
    let mut closed_events = Vec::with_capacity(closed_lots.len());

    for cl in &closed_lots {
        if cl.realized_pnl_usd > 0.0 {
            winning_lots += 1;
        }
        let mut hold_h = None;
        if let (Some(c_ms), Some(u_ms)) = (
            parse_rfc3339_ms(&cl.created_utc),
            parse_rfc3339_ms(&cl.updated_utc),
        ) {
            if u_ms >= c_ms {
                let h = (u_ms - c_ms) as f64 / 3_600_000.0;
                hold_hours_sum += h;
                hold_hours_cnt += 1;
                hold_h = Some(h);
            }
        }
        cum_pnl += cl.realized_pnl_usd;
        let ts = if cl.updated_utc.is_empty() {
            cl.created_utc.clone()
        } else {
            cl.updated_utc.clone()
        };
        let ts_ms = parse_rfc3339_ms(&ts).unwrap_or(0);
        let qty_s = if cl.filled_sell_qty > 0.0 {
            cl.filled_sell_qty
        } else {
            cl.filled_buy_qty
        };
        let vol_usd = match contract_size_usd {
            Some(cs) if cs.is_finite() && cs > 0.0 => 2.0 * qty_s * cs,
            _ => qty_s * (cl.avg_entry_price + cl.avg_exit_price),
        };
        closed_events.push(ClosedEvent {
            ts: ts.clone(),
            ts_ms,
            week: parse_iso_week(&ts),
            day: if ts.len() >= 10 {
                ts[..10].to_string()
            } else {
                "UNKNOWN".into()
            },
            pnl_usd: cl.realized_pnl_usd,
            volume_usd: vol_usd,
            hold_hours: hold_h,
        });
        curve.push(CurvePoint {
            ts,
            ts_ms,
            cum_pnl_usd: round_dp(cum_pnl, 4),
        });
    }

    let mut buy_turnover_usdc = 0.0;
    let mut sell_turnover_usdc = 0.0;
    let mut buy_vol_qty = 0.0;
    let mut sell_vol_qty = 0.0;
    let mut total_fees_usd = 0.0;
    let mut maker_trade_count = 0usize;
    let mut monthly_volume: BTreeMap<String, MonthlyVolumeAccum> = BTreeMap::new();
    for t in &trades {
        let turn = match contract_size_usd {
            Some(cs) if cs.is_finite() && cs > 0.0 => t.qty * cs,
            _ if t.quote_qty > 0.0 => t.quote_qty,
            _ => notional_usd(t.qty, t.price, contract_size_usd),
        };
        let fee_usd = match contract_size_usd {
            Some(_) if t.price > 0.0 => t.commission * t.price,
            _ => t.commission,
        };
        let ym = trade_year_month(t.trade_time_ms, &t.recorded_utc);
        let me = monthly_volume.entry(ym).or_default();
        if t.side.eq_ignore_ascii_case("BUY") {
            buy_vol_qty += t.qty;
            buy_turnover_usdc += turn;
            me.buy_vol_qty += t.qty;
            me.buy_turnover_usdc += turn;
        } else if t.side.eq_ignore_ascii_case("SELL") {
            sell_vol_qty += t.qty;
            sell_turnover_usdc += turn;
            me.sell_vol_qty += t.qty;
            me.sell_turnover_usdc += turn;
        }
        total_fees_usd += fee_usd;
        me.total_fees_usd += fee_usd;
        me.matched_trade_count += 1;
        if t.is_maker != 0 {
            maker_trade_count += 1;
            me.maker_trade_count += 1;
        }
    }
    let matched_trade_count = trades.len();

    let realized_pnl_usd = summary
        .as_ref()
        .map_or(cum_pnl, |s| s.bot_realized_cashflow);
    let unrealized_pnl_usd = if mark_price > 0.0 {
        summary.as_ref().map_or(0.0, |s| s.bot_unrealized_pnl)
    } else {
        0.0
    };
    let net_pnl_usd = realized_pnl_usd + unrealized_pnl_usd;
    let closed_cnt = closed_lots.len();
    let win_rate_pct = if closed_cnt > 0 {
        round_dp((winning_lots as f64 / closed_cnt as f64) * 100.0, 1)
    } else {
        0.0
    };
    let avg_pnl_per_lot = if closed_cnt > 0 {
        round_dp(realized_pnl_usd / closed_cnt as f64, 4)
    } else {
        0.0
    };
    let avg_hold_hours = if hold_hours_cnt > 0 {
        round_dp(hold_hours_sum / hold_hours_cnt as f64, 2)
    } else {
        0.0
    };

    let (max_dd_usd, max_dd_pct) = compute_max_drawdown(&curve, capital_base);

    SleeveStats {
        realized_pnl_usd,
        unrealized_pnl_usd,
        net_pnl_usd,
        total_fees_usd,
        closed_lots: closed_cnt,
        winning_lots,
        win_rate_pct,
        avg_pnl_per_lot,
        avg_hold_hours,
        open_lots,
        open_buy_lots,
        open_qty,
        pending_buy_qty,
        pending_buy_usd,
        inventory_cost_usd: inv_cost_usd,
        open_notional_usd,
        o12_used_usd,
        max_drawdown_usd: max_dd_usd,
        max_drawdown_pct: max_dd_pct,
        last_trade_utc,
        curve,
        closed_events,
        snapshots,
        buy_turnover_usdc,
        sell_turnover_usdc,
        buy_vol_qty,
        sell_vol_qty,
        matched_trade_count,
        maker_trade_count,
        monthly_volume,
        ..SleeveStats::default()
    }
}

fn trade_year_month(trade_time_ms: i64, recorded_utc: &str) -> String {
    if trade_time_ms > 0 {
        if let Some(dt) = DateTime::<Utc>::from_timestamp_millis(trade_time_ms) {
            return format!("{:04}-{:02}", dt.year(), dt.month());
        }
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(recorded_utc) {
        let u = dt.with_timezone(&Utc);
        return format!("{:04}-{:02}", u.year(), u.month());
    }
    if recorded_utc.len() >= 7 && recorded_utc.as_bytes()[4] == b'-' {
        return recorded_utc[..7].to_string();
    }
    "UNKNOWN".into()
}

fn parse_iso_week(ts_str: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(ts_str) {
        let iso = dt.with_timezone(&Utc).iso_week();
        return format!("{}-W{:02}", iso.year(), iso.week());
    }
    if ts_str.len() >= 10 {
        return ts_str[..10].to_string();
    }
    "UNKNOWN".into()
}

/// Build full consolidated analytics (Weekly CF, Daily CF, Accumulated CF, Aligned Equity vs Benchmark,
/// Capital Utilization history, Executed Volume & Maker Ratio, Realized Beta/Corr/MTM Drawdown/Sharpe,
/// and Profit Factor/Expectancy) across a set of sleeves (Grand Total or single Master Portfolio).
/// Applies sub-period chain-linked TWR across external cashflows so deposits/withdrawals never distort
/// return curves, Sharpe, Beta, or MTM Drawdown.
#[allow(clippy::too_many_arguments)]
fn build_consolidated_analytics(
    sleeves: &[SleeveAnalyticsInput],
    opening_capital_usd: f64,
    current_capital_usd: f64,
    external_flows: &[(i64, f64)],
    open_notional_usd: f64,
    inventory_cost_usd: f64,
    pending_buy_usd: f64,
    bench_label: &str,
    qty_unit: Option<&str>,
) -> Value {
    let safe_cap = if current_capital_usd.is_finite() && current_capital_usd > 0.0 {
        current_capital_usd
    } else {
        1.0
    };
    let open_cap = if opening_capital_usd.is_finite() && opening_capital_usd > 0.0 {
        opening_capital_usd
    } else {
        safe_cap
    };

    // 1. Merge closed-lot events chronologically for Weekly CF, Daily CF, Accumulated CF & Profit Metrics.
    let mut all_closed: Vec<&ClosedEvent> = sleeves
        .iter()
        .flat_map(|s| s.closed_events.iter())
        .collect();
    all_closed.sort_by(|a, b| a.ts_ms.cmp(&b.ts_ms).then_with(|| a.ts.cmp(&b.ts)));

    let mut weekly_map: BTreeMap<String, (f64, usize, f64)> = BTreeMap::new();
    let mut daily_map: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    let mut acc_cf_raw: Vec<Value> = Vec::with_capacity(all_closed.len());
    let mut cum_cf = 0.0;
    let mut gross_profit = 0.0;
    let mut gross_loss = 0.0;
    let mut win_cnt = 0usize;
    let mut loss_cnt = 0usize;
    let mut hold_sum = 0.0;
    let mut hold_cnt = 0usize;

    for ev in &all_closed {
        cum_cf += ev.pnl_usd;
        if ev.pnl_usd > 0.0 {
            win_cnt += 1;
            gross_profit += ev.pnl_usd;
        } else if ev.pnl_usd < 0.0 {
            loss_cnt += 1;
            gross_loss += ev.pnl_usd.abs();
        }
        if let Some(h) = ev.hold_hours {
            hold_sum += h;
            hold_cnt += 1;
        }
        let w = weekly_map.entry(ev.week.clone()).or_insert((0.0, 0, 0.0));
        w.0 += ev.pnl_usd;
        w.1 += 1;
        w.2 += ev.volume_usd;

        let d = daily_map.entry(ev.day.clone()).or_insert((0.0, 0));
        d.0 += ev.pnl_usd;
        d.1 += 1;

        acc_cf_raw.push(json!({
            "ts": ev.ts,
            "cashflow": round_dp(ev.pnl_usd, 4),
            "cum_cf": round_dp(cum_cf, 4),
        }));
    }

    let weekly_realized_cf: Vec<Value> = weekly_map
        .into_iter()
        .map(|(week, (net_cf, trades, volume_usdc))| {
            json!({
                "week": week,
                "net_cf": round_dp(net_cf, 4),
                "trades": trades,
                "volume_usdc": round_dp(volume_usdc, 2),
            })
        })
        .collect();
    let weekly_mean_cf = if weekly_realized_cf.is_empty() {
        0.0
    } else {
        round_dp(
            weekly_realized_cf
                .iter()
                .filter_map(|w| w["net_cf"].as_f64())
                .sum::<f64>()
                / weekly_realized_cf.len() as f64,
            4,
        )
    };

    let mut daily_cum = 0.0;
    let mut best_day: Option<(String, f64)> = None;
    let mut worst_day: Option<(String, f64)> = None;
    let daily_realized_cf: Vec<Value> = daily_map
        .into_iter()
        .map(|(day, (net_cf, trades))| {
            daily_cum += net_cf;
            if best_day.as_ref().is_none_or(|b| net_cf > b.1) {
                best_day = Some((day.clone(), net_cf));
            }
            if worst_day.as_ref().is_none_or(|w| net_cf < w.1) {
                worst_day = Some((day.clone(), net_cf));
            }
            json!({
                "day": day,
                "net_cf": round_dp(net_cf, 4),
                "trades": trades,
                "cum_cf": round_dp(daily_cum, 4),
            })
        })
        .collect();
    let daily_mean_cf = if daily_realized_cf.is_empty() {
        0.0
    } else {
        round_dp(daily_cum / daily_realized_cf.len() as f64, 4)
    };

    // Downsample acc_cf_raw to MAX_CURVE_POINTS if large.
    let accumulated_cf_series: Vec<Value> = if acc_cf_raw.len() <= MAX_CURVE_POINTS {
        acc_cf_raw
    } else {
        let last = acc_cf_raw.len() - 1;
        let mut out = Vec::with_capacity(MAX_CURVE_POINTS);
        let mut last_idx = usize::MAX;
        for i in 0..MAX_CURVE_POINTS {
            let idx = ((i as f64) * (last as f64) / (MAX_CURVE_POINTS - 1) as f64).round() as usize;
            if idx != last_idx {
                last_idx = idx;
                out.push(acc_cf_raw[idx].clone());
            }
        }
        out
    };

    // 2. Executed volume & fees rolled up across all sleeves.
    let buy_turn: f64 = sleeves.iter().map(|s| s.buy_turnover_usdc).sum();
    let sell_turn: f64 = sleeves.iter().map(|s| s.sell_turnover_usdc).sum();
    let total_turn = buy_turn + sell_turn;
    let buy_qty: f64 = sleeves.iter().map(|s| s.buy_vol_qty).sum();
    let sell_qty: f64 = sleeves.iter().map(|s| s.sell_vol_qty).sum();
    let total_fees: f64 = sleeves.iter().map(|s| s.total_fees_usd).sum();
    let matched_cnt: usize = sleeves.iter().map(|s| s.matched_trade_count).sum();
    let maker_cnt: usize = sleeves.iter().map(|s| s.maker_trade_count).sum();
    let maker_ratio_pct = if matched_cnt > 0 {
        round_dp((maker_cnt as f64 / matched_cnt as f64) * 100.0, 1)
    } else {
        0.0
    };
    let fee_bps = if total_turn > 0.0 {
        round_dp((total_fees / total_turn) * 10_000.0, 2)
    } else {
        0.0
    };
    let mut merged_monthly: BTreeMap<String, MonthlyVolumeAccum> = BTreeMap::new();
    for s in sleeves {
        for (ym, m) in &s.monthly_volume {
            let acc = merged_monthly.entry(ym.clone()).or_default();
            acc.buy_turnover_usdc += m.buy_turnover_usdc;
            acc.sell_turnover_usdc += m.sell_turnover_usdc;
            acc.buy_vol_qty += m.buy_vol_qty;
            acc.sell_vol_qty += m.sell_vol_qty;
            acc.total_fees_usd += m.total_fees_usd;
            acc.matched_trade_count += m.matched_trade_count;
            acc.maker_trade_count += m.maker_trade_count;
        }
    }
    let monthly_volume_json: Vec<Value> = merged_monthly
        .into_iter()
        .map(|(month, m)| {
            let m_turn = m.buy_turnover_usdc + m.sell_turnover_usdc;
            let m_qty = m.buy_vol_qty + m.sell_vol_qty;
            let m_maker_pct = if m.matched_trade_count > 0 {
                round_dp(
                    (m.maker_trade_count as f64 / m.matched_trade_count as f64) * 100.0,
                    1,
                )
            } else {
                0.0
            };
            json!({
                "month": month,
                "buy_turnover_usdc": round_dp(m.buy_turnover_usdc, 2),
                "sell_turnover_usdc": round_dp(m.sell_turnover_usdc, 2),
                "total_turnover_usdc": round_dp(m_turn, 2),
                "buy_vol_qty": round_dp(m.buy_vol_qty, 6),
                "sell_vol_qty": round_dp(m.sell_vol_qty, 6),
                "total_vol_qty": round_dp(m_qty, 6),
                "total_fees_usdc": round_dp(m.total_fees_usd, 6),
                "matched_trade_count": m.matched_trade_count,
                "maker_trade_count": m.maker_trade_count,
                "maker_ratio_pct": m_maker_pct,
            })
        })
        .collect();

    // 3. Chronologically aligned Equity Curve & Capital Utilization across all sleeves.
    // Bucket timestamps to 60s resolution and carry forward each sleeve's latest snapshot.
    // Archived sleeves freeze at their final realized P/L with 0 inventory after their last snapshot.
    let mut bucket_events: BTreeMap<i64, Vec<(usize, &EquitySnapshotRow)>> = BTreeMap::new();
    let mut last_snap_bucket: Vec<i64> = vec![0; sleeves.len()];
    for (idx, s) in sleeves.iter().enumerate() {
        for snap in &s.snapshots {
            if snap.ts_ms <= 0 {
                continue;
            }
            let bucket = (snap.ts_ms / 60_000) * 60_000;
            if bucket > last_snap_bucket[idx] {
                last_snap_bucket[idx] = bucket;
            }
            bucket_events.entry(bucket).or_default().push((idx, snap));
        }
    }

    let mut latest_delta = vec![0.0_f64; sleeves.len()];
    let mut latest_inv = vec![0.0_f64; sleeves.len()];
    let mut latest_pend = vec![0.0_f64; sleeves.len()];
    let mut latest_bench_px = 0.0_f64;
    let mut bench0 = 0.0_f64;
    let mut inception_date = String::new();
    let mut eq_raw: Vec<Value> = Vec::with_capacity(bucket_events.len());
    let mut daily_eq_map: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let mut snap_bot_rets: Vec<f64> = Vec::new();
    let mut snap_bench_rets: Vec<f64> = Vec::new();
    let mut flow_idx = 0usize;
    let mut applied_cf_usd = 0.0_f64;
    let mut period_base_eq = open_cap;
    let mut period_start_delta = 0.0_f64;
    let mut linked_twr_factor = 1.0_f64;
    let mut prev_comb_delta = 0.0_f64;
    let mut prev_twr_factor = 1.0_f64;
    let mut prev_bench = 0.0_f64;
    let mut peak_twr = 1.0_f64;
    let mut peak_nav_unadjusted = open_cap;
    let mut mtm_max_dd_usd = 0.0_f64;
    let mut mtm_max_dd_pct = 0.0_f64;

    for (bucket_ms, updates) in &bucket_events {
        let mut ts_utc = String::new();
        for &(s_idx, snap) in updates {
            latest_delta[s_idx] = snap.bot_equity_delta;
            latest_inv[s_idx] = snap.inventory_cost_usd;
            latest_pend[s_idx] = snap.pending_buy_usd;
            if sleeves[s_idx].is_benchmark_source && snap.eth_price > 0.0 {
                latest_bench_px = snap.eth_price;
                if bench0 <= 0.0 {
                    bench0 = snap.eth_price;
                }
            }
            if ts_utc.is_empty() && !snap.ts_utc.is_empty() {
                ts_utc = snap.ts_utc.clone();
            }
        }
        // Fallback if no designated benchmark source appeared yet.
        if latest_bench_px <= 0.0 {
            if let Some(&(_, snap)) = updates.iter().find(|(_, sn)| sn.eth_price > 0.0) {
                latest_bench_px = snap.eth_price;
                if bench0 <= 0.0 {
                    bench0 = snap.eth_price;
                }
            }
        }
        for (s_idx, s) in sleeves.iter().enumerate() {
            if s.is_archived && last_snap_bucket[s_idx] > 0 && *bucket_ms > last_snap_bucket[s_idx]
            {
                latest_delta[s_idx] = s.realized_pnl_usd;
                latest_inv[s_idx] = 0.0;
                latest_pend[s_idx] = 0.0;
            }
        }

        if ts_utc.is_empty() {
            ts_utc = DateTime::<Utc>::from_timestamp_millis(*bucket_ms)
                .map(|d| d.to_rfc3339_opts(SecondsFormat::Secs, true))
                .unwrap_or_default();
        }
        if inception_date.is_empty() && ts_utc.len() >= 10 {
            inception_date = ts_utc[..10].to_string();
        }

        while flow_idx < external_flows.len() && external_flows[flow_idx].0 <= *bucket_ms {
            let cf = external_flows[flow_idx].1;
            let sub_ret = if period_base_eq > 1e-6 {
                (prev_comb_delta - period_start_delta) / period_base_eq
            } else {
                0.0
            };
            linked_twr_factor *= (1.0 + sub_ret).max(0.0001);
            applied_cf_usd += cf;
            period_base_eq = (open_cap + applied_cf_usd + prev_comb_delta).max(1.0);
            period_start_delta = prev_comb_delta;
            flow_idx += 1;
        }

        let comb_delta: f64 = latest_delta.iter().sum();
        let comb_inv: f64 = latest_inv.iter().sum();
        let comb_pend: f64 = latest_pend.iter().sum();
        let nav = open_cap + applied_cf_usd + comb_delta;
        let cur_sub_ret = if period_base_eq > 1e-6 {
            (comb_delta - period_start_delta) / period_base_eq
        } else {
            0.0
        };
        let cur_twr_factor = linked_twr_factor * (1.0 + cur_sub_ret).max(0.0001);
        if cur_twr_factor > peak_twr {
            peak_twr = cur_twr_factor;
        }
        if external_flows.is_empty() && nav > peak_nav_unadjusted {
            peak_nav_unadjusted = nav;
        }
        let dd_pct = if peak_twr > 0.0 {
            ((peak_twr - cur_twr_factor).max(0.0) / peak_twr) * 100.0
        } else {
            0.0
        };
        let dd_usd = if external_flows.is_empty() {
            (peak_nav_unadjusted - nav).max(0.0)
        } else {
            (dd_pct / 100.0) * period_base_eq.max(nav)
        };
        if dd_pct > mtm_max_dd_pct + 1e-9 || (external_flows.is_empty() && dd_usd > mtm_max_dd_usd)
        {
            mtm_max_dd_usd = dd_usd;
            mtm_max_dd_pct = dd_pct;
        }

        let bot_ret_pct = (cur_twr_factor - 1.0) * 100.0;
        let bench_ret_pct = if bench0 > 0.0 && latest_bench_px > 0.0 {
            (latest_bench_px / bench0 - 1.0) * 100.0
        } else {
            0.0
        };
        let eff_cap_at_bucket = (open_cap + applied_cf_usd).max(1.0);
        let cap_util_pct = ((comb_inv + comb_pend) / eff_cap_at_bucket) * 100.0;

        if ts_utc.len() >= 10 && latest_bench_px > 0.0 {
            daily_eq_map.insert(ts_utc[..10].to_string(), (cur_twr_factor, latest_bench_px));
        }
        if !eq_raw.is_empty() && prev_twr_factor > 0.0 && prev_bench > 0.0 && latest_bench_px > 0.0
        {
            snap_bot_rets.push((cur_twr_factor - prev_twr_factor) / prev_twr_factor);
            snap_bench_rets.push((latest_bench_px - prev_bench) / prev_bench);
        }
        prev_comb_delta = comb_delta;
        prev_twr_factor = cur_twr_factor;
        if latest_bench_px > 0.0 {
            prev_bench = latest_bench_px;
        }

        eq_raw.push(json!({
            "ts": ts_utc,
            "bot_ret_pct": round_dp(bot_ret_pct, 4),
            "bench_ret_pct": round_dp(bench_ret_pct, 4),
            "nav_usd": round_dp(nav, 2),
            "inventory_cost_usd": round_dp(comb_inv, 2),
            "pending_buy_usd": round_dp(comb_pend, 2),
            "cap_util_pct": round_dp(cap_util_pct, 2),
            "drawdown_pct": round_dp(-dd_pct, 3),
        }));
    }

    let sample_count = eq_raw.len();
    let equity_vs_bench_series: Vec<Value> = if eq_raw.len() <= MAX_CURVE_POINTS {
        eq_raw
    } else {
        let last = eq_raw.len() - 1;
        let mut out = Vec::with_capacity(MAX_CURVE_POINTS);
        let mut last_idx = usize::MAX;
        for i in 0..MAX_CURVE_POINTS {
            let idx = ((i as f64) * (last as f64) / (MAX_CURVE_POINTS - 1) as f64).round() as usize;
            if idx != last_idx {
                last_idx = idx;
                out.push(eq_raw[idx].clone());
            }
        }
        out
    };

    // Compute Realized Beta, Correlation, and Annualized Sharpe (daily when >= 3 days).
    let day_count = daily_eq_map.len();
    let (reg_bot, reg_bench, daily_bot_rets) = if day_count >= 3 {
        let vals: Vec<(f64, f64)> = daily_eq_map.values().copied().collect();
        let mut db = Vec::with_capacity(vals.len() - 1);
        let mut de = Vec::with_capacity(vals.len() - 1);
        for w in vals.windows(2) {
            let (b0, e0) = w[0];
            let (b1, e1) = w[1];
            if b0 > 0.0 && e0 > 0.0 {
                db.push((b1 - b0) / b0);
                de.push((e1 - e0) / e0);
            }
        }
        let d_copy = db.clone();
        (db, de, Some(d_copy))
    } else {
        (snap_bot_rets, snap_bench_rets, None)
    };

    let (mut realized_beta, mut corr_vs_bench) = (0.0, 0.0);
    if reg_bot.len() >= 2 && reg_bot.len() == reg_bench.len() {
        let n = reg_bot.len() as f64;
        let mb = reg_bot.iter().sum::<f64>() / n;
        let me = reg_bench.iter().sum::<f64>() / n;
        let cov: f64 = reg_bot
            .iter()
            .zip(&reg_bench)
            .map(|(b, e)| (b - mb) * (e - me))
            .sum();
        let var_e: f64 = reg_bench.iter().map(|e| (e - me).powi(2)).sum();
        let var_b: f64 = reg_bot.iter().map(|b| (b - mb).powi(2)).sum();
        if var_e > 1e-18 {
            realized_beta = cov / var_e;
        }
        if var_e > 1e-18 && var_b > 1e-18 {
            corr_vs_bench = cov / (var_e * var_b).sqrt();
        }
    }

    let sharpe_ann = daily_bot_rets.and_then(|rets| {
        if rets.len() < 2 {
            return None;
        }
        let n = rets.len() as f64;
        let mean = rets.iter().sum::<f64>() / n;
        let var = rets.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (n - 1.0);
        let std = var.sqrt();
        if std > 1e-12 {
            Some(round_dp((mean / std) * 365.0_f64.sqrt(), 2))
        } else {
            None
        }
    });

    let inst_beta = round_dp(open_notional_usd / safe_cap, 4);
    let closed_cnt = all_closed.len();
    let win_rate_pct = if closed_cnt > 0 {
        round_dp((win_cnt as f64 / closed_cnt as f64) * 100.0, 1)
    } else {
        0.0
    };
    let profit_factor = if gross_loss > 1e-9 {
        Some(round_dp(gross_profit / gross_loss, 2))
    } else {
        None
    };
    let avg_win_usd = if win_cnt > 0 {
        round_dp(gross_profit / win_cnt as f64, 4)
    } else {
        0.0
    };
    let avg_loss_usd = if loss_cnt > 0 {
        round_dp(gross_loss / loss_cnt as f64, 4)
    } else {
        0.0
    };
    let expectancy_usd = if closed_cnt > 0 {
        round_dp(cum_cf / closed_cnt as f64, 4)
    } else {
        0.0
    };
    let avg_hold_hours = if hold_cnt > 0 {
        round_dp(hold_sum / hold_cnt as f64, 2)
    } else {
        0.0
    };
    let total_committed = inventory_cost_usd + pending_buy_usd;
    let cost_util_pct = round_dp((total_committed / safe_cap) * 100.0, 2);

    json!({
        "capital_base_usd": round_dp(safe_cap, 2),
        "bench_label": bench_label,
        "qty_unit": qty_unit,
        "weekly_realized_cf": weekly_realized_cf,
        "weekly_mean_cf": weekly_mean_cf,
        "daily_realized_cf": daily_realized_cf,
        "daily_mean_cf": daily_mean_cf,
        "best_day": best_day.map(|(d, v)| json!({"day": d, "net_cf": round_dp(v, 4)})),
        "worst_day": worst_day.map(|(d, v)| json!({"day": d, "net_cf": round_dp(v, 4)})),
        "accumulated_cf_series": accumulated_cf_series,
        "equity_vs_bench_series": equity_vs_bench_series,
        "capital_utilization": {
            "inventory_cost_usd": round_dp(inventory_cost_usd, 2),
            "pending_buy_usd": round_dp(pending_buy_usd, 2),
            "total_committed_usd": round_dp(total_committed, 2),
            "allocated_cap_usd": round_dp(safe_cap, 2),
            "cost_util_pct": cost_util_pct,
        },
        "executed_volume": {
            "buy_turnover_usdc": round_dp(buy_turn, 2),
            "sell_turnover_usdc": round_dp(sell_turn, 2),
            "total_turnover_usdc": round_dp(total_turn, 2),
            "buy_vol_qty": round_dp(buy_qty, 6),
            "sell_vol_qty": round_dp(sell_qty, 6),
            "total_vol_qty": round_dp(buy_qty + sell_qty, 6),
            "total_fees_usdc": round_dp(total_fees, 6),
            "fee_bps": fee_bps,
            "matched_trade_count": matched_cnt,
            "maker_trade_count": maker_cnt,
            "maker_ratio_pct": maker_ratio_pct,
            "monthly": monthly_volume_json,
        },
        "profit_metrics": {
            "closed_lots": closed_cnt,
            "winning_lots": win_cnt,
            "losing_lots": loss_cnt,
            "win_rate_pct": win_rate_pct,
            "gross_profit_usd": round_dp(gross_profit, 4),
            "gross_loss_usd": round_dp(gross_loss, 4),
            "profit_factor": profit_factor,
            "avg_win_usd": avg_win_usd,
            "avg_loss_usd": avg_loss_usd,
            "expectancy_usd": expectancy_usd,
            "avg_hold_hours": avg_hold_hours,
        },
        "beta": {
            "bench_label": bench_label,
            "realized_beta": round_dp(realized_beta, 4),
            "corr_vs_bench": round_dp(corr_vs_bench, 4),
            "instant_exposure_beta": inst_beta,
            "sample_count": sample_count,
            "day_count": day_count,
            "inception_date": inception_date,
            "mtm_max_drawdown_usd": round_dp(mtm_max_dd_usd, 2),
            "mtm_max_drawdown_pct": round_dp(mtm_max_dd_pct, 2),
            "sharpe_ann": sharpe_ann,
        },
    })
}

fn merge_curves(curves: &[Vec<CurvePoint>]) -> Vec<CurvePoint> {
    let mut events: Vec<(i64, String, f64)> = Vec::new();
    for series in curves {
        let mut prev = 0.0;
        for pt in series {
            let delta = pt.cum_pnl_usd - prev;
            prev = pt.cum_pnl_usd;
            events.push((pt.ts_ms, pt.ts.clone(), delta));
        }
    }
    events.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut merged = Vec::with_capacity(events.len());
    let mut running = 0.0;
    for (ts_ms, ts, delta) in events {
        running += delta;
        merged.push(CurvePoint {
            ts,
            ts_ms,
            cum_pnl_usd: round_dp(running, 4),
        });
    }
    merged
}

fn downsample_curve(curve: &[CurvePoint], max_points: usize) -> Vec<Value> {
    if curve.is_empty() {
        return Vec::new();
    }
    if curve.len() <= max_points {
        return curve
            .iter()
            .map(|p| json!({"ts": p.ts, "cum_pnl_usd": p.cum_pnl_usd}))
            .collect();
    }
    let last = curve.len() - 1;
    let mut out = Vec::with_capacity(max_points);
    let mut last_idx = usize::MAX;
    for i in 0..max_points {
        let idx = ((i as f64) * (last as f64) / (max_points - 1) as f64).round() as usize;
        if idx != last_idx {
            last_idx = idx;
            out.push(json!({
                "ts": curve[idx].ts,
                "cum_pnl_usd": curve[idx].cum_pnl_usd,
            }));
        }
    }
    out
}

fn compute_max_drawdown(curve: &[CurvePoint], capital_base: f64) -> (f64, f64) {
    let mut peak = 0.0_f64;
    let mut max_dd = 0.0_f64;
    for pt in curve {
        if pt.cum_pnl_usd > peak {
            peak = pt.cum_pnl_usd;
        }
        let dd = (peak - pt.cum_pnl_usd).max(0.0);
        if dd > max_dd {
            max_dd = dd;
        }
    }
    let dd_pct = if capital_base > 0.0 {
        round_dp((max_dd / capital_base) * 100.0, 2)
    } else {
        0.0
    };
    (round_dp(max_dd, 4), dd_pct)
}

/* ==================== CASHFLOW LEDGER & TWR HELPERS ==================== */

fn next_cashflow_entry_id(entries: &[CashflowEntry]) -> String {
    let max_n = entries
        .iter()
        .filter_map(|e| e.entry_id.strip_prefix("cf_")?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("cf_{:04}", max_n + 1)
}

fn next_transfer_group_id(entries: &[CashflowEntry]) -> String {
    let max_n = entries
        .iter()
        .filter_map(|e| {
            e.transfer_group_id
                .as_deref()?
                .strip_prefix("xf_")?
                .parse::<u64>()
                .ok()
        })
        .max()
        .unwrap_or(0);
    format!("xf_{:04}", max_n + 1)
}

fn opening_timestamp_ms(entries: &[CashflowEntry], master_id: &str) -> Option<i64> {
    entries
        .iter()
        .filter(|e| !e.voided && e.master_id == master_id && e.kind == CashflowKind::OpeningBalance)
        .filter_map(|e| parse_rfc3339_ms(&e.effective_utc))
        .min()
}

fn resolve_effective_utc(
    raw: Option<&str>,
    opening_ms: Option<i64>,
) -> Result<(String, bool), String> {
    let now = Utc::now();
    let now_ms = now.timestamp_millis();
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok((now.to_rfc3339_opts(SecondsFormat::Millis, true), true));
    };
    let parsed = DateTime::parse_from_rfc3339(trimmed)
        .map_err(|_| {
            "รูปแบบวัน-เวลา (effective_utc) ไม่ถูกต้อง กรุณาใช้รูปแบบ RFC3339 เช่น 2026-12-23T05:00:00Z"
                .to_string()
        })?
        .with_timezone(&Utc);
    let ts_ms = parsed.timestamp_millis();
    if ts_ms > now_ms + 300_000 {
        return Err("วัน-เวลารายการต้องไม่อยู่ในอนาคต".into());
    }
    if let Some(open_ms) = opening_ms {
        if ts_ms < open_ms {
            return Err("วัน-เวลารายการต้องไม่ก่อนวันที่ยอดยกมาตั้งต้น (Opening Balance)".into());
        }
    }
    let is_live_now = (now_ms - ts_ms).abs() <= 60_000;
    Ok((
        parsed.to_rfc3339_opts(SecondsFormat::Secs, true),
        is_live_now,
    ))
}

fn compute_master_cashflow_totals(
    entries: &[CashflowEntry],
    master_id: &str,
) -> MasterCashflowTotals {
    let mut tot = MasterCashflowTotals::default();
    for e in entries {
        if e.voided || e.master_id != master_id {
            continue;
        }
        tot.active_entries_count += 1;
        match e.kind {
            CashflowKind::OpeningBalance => tot.opening_capital_usd += e.amount_usd,
            CashflowKind::Deposit => tot.total_deposits_usd += e.amount_usd,
            CashflowKind::WithdrawPrincipal => tot.principal_withdrawn_usd += e.amount_usd,
            CashflowKind::WithdrawProfit => tot.profit_withdrawn_usd += e.amount_usd,
            CashflowKind::TransferIn => tot.transfer_in_usd += e.amount_usd,
            CashflowKind::TransferOut => tot.transfer_out_usd += e.amount_usd,
        }
    }
    tot.opening_capital_usd = round_dp(tot.opening_capital_usd, 2);
    tot.total_deposits_usd = round_dp(tot.total_deposits_usd, 2);
    tot.principal_withdrawn_usd = round_dp(tot.principal_withdrawn_usd, 2);
    tot.transfer_in_usd = round_dp(tot.transfer_in_usd, 2);
    tot.transfer_out_usd = round_dp(tot.transfer_out_usd, 2);
    tot.profit_withdrawn_usd = round_dp(tot.profit_withdrawn_usd, 2);
    tot.net_principal_usd = round_dp(
        tot.opening_capital_usd + tot.total_deposits_usd - tot.principal_withdrawn_usd
            + tot.transfer_in_usd
            - tot.transfer_out_usd,
        2,
    );
    tot
}

fn sync_master_capitals_from_ledger(manifest: &mut PortfolioManifest) {
    let ledger = manifest.cashflow_ledger.clone();
    for master in &mut manifest.masters {
        let tot = compute_master_cashflow_totals(&ledger, &master.master_id);
        if tot.active_entries_count > 0 {
            master.capital_usd = round_dp(tot.net_principal_usd.max(1.0), 2);
        }
        // Hard 1x Buying Budget: Master buying budget ALWAYS tracks Master Net Principal.
        master.o12_cap_usd = round_dp(master.capital_usd, 2);
    }
    for sleeve in &mut manifest.sleeves {
        sleeve.o12_cap_usd = if sleeve.status.is_archived() {
            0.0
        } else {
            round_dp(sleeve.allocated_capital_usd, 2)
        };
    }
}

fn earliest_master_timestamp_ms(
    manifest: &PortfolioManifest,
    slots: &[Arc<EngineSlot>],
    master_id: &str,
) -> i64 {
    let now_ms = Utc::now().timestamp_millis();
    let mut earliest = manifest
        .masters
        .iter()
        .find(|m| m.master_id == master_id)
        .and_then(|m| parse_rfc3339_ms(&m.created_utc))
        .unwrap_or(now_ms);
    let slot_map: BTreeMap<&str, &Arc<EngineSlot>> =
        slots.iter().map(|s| (s.engine_id.as_str(), s)).collect();

    for sleeve in manifest.sleeves.iter().filter(|s| s.master_id == master_id) {
        if let Some(ms) = parse_rfc3339_ms(&sleeve.created_utc) {
            earliest = earliest.min(ms);
        }
        if sleeve.status.is_archived() {
            if let Some(path) = sleeve.archive_db_path.as_deref() {
                if let Ok(store) = LedgerStore::open_readonly(
                    path,
                    &sleeve.client_prefix,
                    sleeve.contract_size_usd,
                ) {
                    if let Ok(lots) = store.list_lots(None) {
                        for lot in lots {
                            if let Some(ms) = parse_rfc3339_ms(&lot.created_utc) {
                                earliest = earliest.min(ms);
                            }
                            if let Some(ms) = parse_rfc3339_ms(&lot.updated_utc) {
                                earliest = earliest.min(ms);
                            }
                        }
                    }
                    if let Ok(snaps) = store.list_equity_snapshots(10) {
                        for sn in snaps {
                            if sn.ts_ms > 0 {
                                earliest = earliest.min(sn.ts_ms);
                            }
                        }
                    }
                }
            }
        } else if let Some(slot_id) = sleeve.slot_id.as_deref() {
            if let Some(slot) = slot_map.get(slot_id) {
                let eng = slot.engine.lock().expect("engine mutex");
                if let Ok(lots) = eng.ledger.list_lots(None) {
                    for lot in lots {
                        if let Some(ms) = parse_rfc3339_ms(&lot.created_utc) {
                            earliest = earliest.min(ms);
                        }
                        if let Some(ms) = parse_rfc3339_ms(&lot.updated_utc) {
                            earliest = earliest.min(ms);
                        }
                    }
                }
                if let Ok(snaps) = eng.ledger.list_equity_snapshots(10) {
                    for sn in snaps {
                        if sn.ts_ms > 0 {
                            earliest = earliest.min(sn.ts_ms);
                        }
                    }
                }
            }
        }
    }
    // Place Opening Balance 1 second before the earliest recorded event so all trades & backdates >= opening.
    (earliest - 1_000).min(now_ms)
}

fn ensure_cashflow_opening_balances(manifest: &mut PortfolioManifest, slots: &[Arc<EngineSlot>]) {
    let masters_snapshot: Vec<(String, f64)> = manifest
        .masters
        .iter()
        .map(|m| (m.master_id.clone(), m.capital_usd))
        .collect();
    let now = utc_now_str();
    for (mid, cap) in masters_snapshot {
        let has_opening = manifest
            .cashflow_ledger
            .iter()
            .any(|e| !e.voided && e.master_id == mid && e.kind == CashflowKind::OpeningBalance);
        if !has_opening {
            let open_ms = earliest_master_timestamp_ms(manifest, slots, &mid);
            let open_utc = DateTime::<Utc>::from_timestamp_millis(open_ms)
                .map(|d| d.to_rfc3339_opts(SecondsFormat::Secs, true))
                .unwrap_or_else(|| now.clone());
            manifest.cashflow_ledger.push(CashflowEntry {
                entry_id: format!("cf_open_{mid}"),
                master_id: mid,
                kind: CashflowKind::OpeningBalance,
                amount_usd: round_dp(cap.max(1.0), 2),
                effective_utc: open_utc,
                recorded_utc: now.clone(),
                note: "ยอดทุนตั้งต้นยกมาอัตโนมัติ (Opening Balance)".into(),
                transfer_group_id: None,
                counterparty_master_id: None,
                master_pnl_at_effective_usd: Some(0.0),
                grand_pnl_at_effective_usd: Some(0.0),
                voided: false,
                voided_utc: None,
                void_reason: None,
            });
        }
    }
    sync_master_capitals_from_ledger(manifest);
    manifest.schema_version = MANIFEST_SCHEMA_VERSION;
}

fn compute_pnl_snapshots(
    manifest: &PortfolioManifest,
    slots: &[Arc<EngineSlot>],
    target_master_id: &str,
) -> (f64, f64, f64, f64) {
    let slot_map: BTreeMap<&str, &Arc<EngineSlot>> =
        slots.iter().map(|s| (s.engine_id.as_str(), s)).collect();
    let mut m_real = 0.0;
    let mut m_unreal = 0.0;
    let mut g_real = 0.0;
    let mut g_unreal = 0.0;

    for sleeve in &manifest.sleeves {
        let zone_low = manifest
            .masters
            .iter()
            .find(|m| m.master_id == sleeve.master_id)
            .map_or(0.0, |m| m.zone_low);
        let stats = if sleeve.status.is_archived() {
            compute_archived_sleeve_stats(sleeve)
        } else if let Some(slot_id) = sleeve.slot_id.as_deref() {
            slot_map
                .get(slot_id)
                .map_or_else(SleeveStats::default, |s| {
                    compute_live_sleeve_stats(s, zone_low)
                })
        } else {
            SleeveStats::default()
        };
        g_real += stats.realized_pnl_usd;
        if !sleeve.status.is_archived() {
            g_unreal += stats.unrealized_pnl_usd;
        }
        if sleeve.master_id == target_master_id {
            m_real += stats.realized_pnl_usd;
            if !sleeve.status.is_archived() {
                m_unreal += stats.unrealized_pnl_usd;
            }
        }
    }
    (m_real, m_unreal, g_real, g_unreal)
}

/// Collect chronologically sorted external TWR cashflows: `(ts_ms, signed_delta_usd, optional_pnl_snapshot)`.
fn collect_twr_flows(
    entries: &[CashflowEntry],
    master_filter: Option<&str>,
    include_transfers: bool,
) -> Vec<(i64, f64, Option<f64>)> {
    let mut raw: Vec<(i64, usize, f64, Option<f64>)> = Vec::new();
    for (idx, e) in entries.iter().enumerate() {
        if e.voided {
            continue;
        }
        if let Some(mid) = master_filter {
            if e.master_id != mid {
                continue;
            }
        }
        let delta = e.kind.twr_flow_delta(e.amount_usd, include_transfers);
        if delta.abs() < 1e-9 {
            continue;
        }
        let ts_ms = parse_rfc3339_ms(&e.effective_utc).unwrap_or(0);
        let snap_pnl = if master_filter.is_some() {
            e.master_pnl_at_effective_usd
        } else {
            e.grand_pnl_at_effective_usd
        };
        raw.push((ts_ms, idx, delta, snap_pnl));
    }
    raw.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    raw.into_iter()
        .map(|(ts_ms, _, delta, snap_pnl)| (ts_ms, delta, snap_pnl))
        .collect()
}

fn realized_at_or_before(curve: &[CurvePoint], ts_ms: i64) -> f64 {
    let idx = curve.partition_point(|p| p.ts_ms <= ts_ms);
    if idx == 0 {
        0.0
    } else {
        curve[idx - 1].cum_pnl_usd
    }
}

/// Exact sub-period chain-linked Time-Weighted Return (TWR %ROI).
/// Eliminates distortion from Deposits, Principal Withdrawals, Profit Withdrawals, and Transfers.
fn compute_twr_roi_pct(
    opening_capital_usd: f64,
    flows: &[(i64, f64, Option<f64>)],
    realized_curve: &[CurvePoint],
    final_net_pnl_usd: f64,
    current_unrealized_usd: f64,
) -> f64 {
    if !opening_capital_usd.is_finite() || opening_capital_usd <= 0.0 {
        return 0.0;
    }
    if flows.is_empty() {
        return round_dp((final_net_pnl_usd / opening_capital_usd) * 100.0, 2);
    }

    let last_curve_ts = realized_curve.last().map_or(i64::MIN, |p| p.ts_ms);
    let mut factor = 1.0_f64;
    let mut cur_eq = opening_capital_usd;
    let mut prev_pnl = 0.0_f64;

    for &(t_k, cf_k, snap_pnl_k) in flows {
        let p_k = if let Some(sp) = snap_pnl_k {
            sp
        } else {
            let r = realized_at_or_before(realized_curve, t_k);
            if t_k >= last_curve_ts {
                r + current_unrealized_usd
            } else {
                r
            }
        };
        let delta_p = p_k - prev_pnl;
        if cur_eq > 1e-6 {
            let r_k = delta_p / cur_eq;
            factor *= (1.0 + r_k).max(0.0001);
        }
        cur_eq = (cur_eq + delta_p + cf_k).max(1.0);
        prev_pnl = p_k;
    }

    let delta_final = final_net_pnl_usd - prev_pnl;
    if cur_eq > 1e-6 {
        let r_final = delta_final / cur_eq;
        factor *= (1.0 + r_final).max(0.0001);
    }
    round_dp((factor - 1.0) * 100.0, 2)
}

fn build_cashflow_ledger_view(manifest: &PortfolioManifest) -> Vec<Value> {
    let label_map: BTreeMap<&str, &str> = manifest
        .masters
        .iter()
        .map(|m| (m.master_id.as_str(), m.label.as_str()))
        .collect();

    let mut ordered: Vec<(i64, usize, &CashflowEntry)> = manifest
        .cashflow_ledger
        .iter()
        .enumerate()
        .map(|(i, e)| (parse_rfc3339_ms(&e.effective_utc).unwrap_or(0), i, e))
        .collect();
    ordered.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let mut running_principal: BTreeMap<&str, f64> = BTreeMap::new();
    let mut rows: Vec<Value> = Vec::with_capacity(ordered.len());
    for (_, _, e) in ordered {
        let p_delta = if e.voided {
            0.0
        } else {
            e.kind.principal_delta(e.amount_usd)
        };
        let n_delta = if e.voided {
            0.0
        } else {
            e.kind.nav_delta(e.amount_usd)
        };
        let bal = running_principal.entry(e.master_id.as_str()).or_insert(0.0);
        *bal = round_dp(*bal + p_delta, 2);

        let master_label = label_map
            .get(e.master_id.as_str())
            .copied()
            .unwrap_or(e.master_id.as_str());
        let counterparty_label = e
            .counterparty_master_id
            .as_deref()
            .map(|cid| label_map.get(cid).copied().unwrap_or(cid));

        rows.push(json!({
            "entry_id": e.entry_id,
            "master_id": e.master_id,
            "master_label": master_label,
            "kind": e.kind,
            "amount_usd": round_dp(e.amount_usd, 2),
            "signed_principal_delta_usd": round_dp(p_delta, 2),
            "signed_nav_delta_usd": round_dp(n_delta, 2),
            "running_master_principal_usd": *bal,
            "effective_utc": e.effective_utc,
            "recorded_utc": e.recorded_utc,
            "note": e.note,
            "transfer_group_id": e.transfer_group_id,
            "counterparty_master_id": e.counterparty_master_id,
            "counterparty_label": counterparty_label,
            "voided": e.voided,
            "voided_utc": e.voided_utc,
            "void_reason": e.void_reason,
            "can_void": !e.voided && e.kind != CashflowKind::OpeningBalance,
        }));
    }
    rows.reverse();
    rows
}
