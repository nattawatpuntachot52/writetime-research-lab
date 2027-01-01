//! Personal Inventory × 3M Quarterly Options Advisory Engine & Monthly CF-to-Option Allocation Ledger.
//!
//! Architectural & Safety Guarantees:
//! 1. **100% Advisory-Only**: Computes non-predictive `O1–O15` recommendations, `Expected Move` strikes,
//!    invariant checks (`Spot <= LP`, `Short Future <= LC`), and `2-Tranche Short Dated Future` ratchet lines.
//!    NEVER submits, modifies, or cancels any exchange order.
//! 2. **Sacred Principal Isolation (`principal_delta = 0`)**: Monthly option deductions are tracked in an
//!    isolated `options_advisor_ledger.json` store against `Realized CF` without altering bot `1x` capital or lot tables.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::{Datelike, SecondsFormat, Utc};
use exchange_binance::options_board::{
    parse_binance_option_symbol, BinanceOptionBoardSnapshot, HeldOptionsSummary, OptionLegCell,
};
use ledger_store::{LedgerStore, LotStatus};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

use crate::master_portfolio::PortfolioRegistry;
use crate::server::EngineSlot;

const ADVISOR_LEDGER_FILENAME: &str = "options_advisor_ledger.json";
const ADVISOR_SCHEMA_VERSION: u32 = 1;

fn utc_now_str() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn current_month_ym() -> String {
    let now = Utc::now();
    format!("{:04}-{:02}", now.year(), now.month())
}

fn round_dp(v: f64, dp: i32) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    let f = 10_f64.powi(dp);
    (v * f).round() / f
}

fn extract_month_ym(iso_or_date: &str) -> Option<String> {
    let s = iso_or_date.trim();
    if s.len() >= 7
        && s.as_bytes()[4] == b'-'
        && s[0..4].chars().all(|c| c.is_ascii_digit())
        && s[5..7].chars().all(|c| c.is_ascii_digit())
    {
        let mm: u32 = s[5..7].parse().ok()?;
        if (1..=12).contains(&mm) {
            return Some(s[0..7].to_string());
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OptionCfEntryKind {
    /// Deduct realized bot cashflow to pay for an Option purchase (`principal_delta = 0`).
    OptionSpend,
    /// Return settled/closed Option proceeds back into the CF reserve pool.
    OptionPayout,
    /// Optional separate cash seed dedicated strictly to the Option reserve pool.
    SeparateSeed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionCfAllocationEntry {
    pub entry_id: String,
    pub kind: OptionCfEntryKind,
    pub month_ym: String,
    pub effective_utc: String,
    pub recorded_utc: String,
    pub symbol: String,
    pub series_tag: String,
    pub option_type: Option<String>,
    pub quantity: Option<f64>,
    pub unit_price: Option<f64>,
    pub amount_usd: f64,
    #[serde(default)]
    pub external_trade_id: Option<String>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub voided: bool,
    #[serde(default)]
    pub voided_utc: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RatchetPeakState {
    pub series_key: String,
    pub armed: bool,
    pub armed_utc: Option<String>,
    pub peak_future_price: f64,
    pub peak_updated_utc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionsAdvisorPersistedState {
    pub schema_version: u32,
    #[serde(default)]
    pub allocations: Vec<OptionCfAllocationEntry>,
    #[serde(default)]
    pub ratchet_peaks: BTreeMap<String, RatchetPeakState>,
    #[serde(default)]
    pub transisquant_marked_ids: BTreeSet<String>,
}

impl Default for OptionsAdvisorPersistedState {
    fn default() -> Self {
        Self {
            schema_version: ADVISOR_SCHEMA_VERSION,
            allocations: Vec::new(),
            ratchet_peaks: BTreeMap::new(),
            transisquant_marked_ids: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordOptionCfInput {
    pub kind: OptionCfEntryKind,
    pub amount_usd: f64,
    pub effective_utc: Option<String>,
    pub month_ym: Option<String>,
    pub symbol: Option<String>,
    pub quantity: Option<f64>,
    pub unit_price: Option<f64>,
    pub external_trade_id: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyCfOptionRow {
    pub month_ym: String,
    pub earned_bot_cf_usd: f64,
    pub separate_seed_usd: f64,
    pub option_spend_usd: f64,
    pub option_payout_usd: f64,
    pub monthly_burn_pct_of_cf: Option<f64>,
    pub net_monthly_carry_usd: f64,
    pub positive_net_carry: bool,
    pub cumulative_available_cf_usd: f64,
    pub active_entries_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyCfLedgerReport {
    pub current_month_ym: String,
    pub current_month_earned_cf_usd: f64,
    pub current_month_option_spend_usd: f64,
    pub current_month_option_payout_usd: f64,
    pub current_month_net_carry_usd: f64,
    pub current_month_burn_pct: Option<f64>,
    pub total_earned_bot_cf_usd: f64,
    pub total_separate_seed_usd: f64,
    pub total_option_spend_usd: f64,
    pub total_option_payout_usd: f64,
    pub net_available_cf_reserve_usd: f64,
    pub recommended_quarter_budget_38pct_usd: f64,
    pub pm_cash_margin_buffer_62pct_usd: f64,
    pub months: Vec<MonthlyCfOptionRow>,
    pub entries: Vec<OptionCfAllocationEntry>,
    pub deducted_external_trade_ids: Vec<String>,
}

pub struct OptionsAdvisorStore {
    file_path: Option<PathBuf>,
    inner: Mutex<OptionsAdvisorPersistedState>,
}

impl OptionsAdvisorStore {
    #[must_use]
    pub fn load_for_slots(slots: &[std::sync::Arc<EngineSlot>]) -> std::sync::Arc<Self> {
        let file_path = slots.first().and_then(|primary| {
            let eng = primary.engine.lock().expect("engine mutex");
            let db_path = eng.ledger.db_path();
            if db_path.as_os_str() == ":memory:" {
                return None;
            }
            db_path.parent().map(|p| p.join(ADVISOR_LEDGER_FILENAME))
        });

        let loaded = file_path
            .as_ref()
            .filter(|p| p.is_file())
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<OptionsAdvisorPersistedState>(&raw).ok())
            .unwrap_or_default();

        std::sync::Arc::new(Self {
            file_path,
            inner: Mutex::new(loaded),
        })
    }

    fn persist_locked(
        file_path: Option<&Path>,
        state: &OptionsAdvisorPersistedState,
    ) -> Result<(), String> {
        let Some(path) = file_path else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create advisor ledger dir: {e}"))?;
        }
        let body = serde_json::to_string_pretty(state)
            .map_err(|e| format!("Cannot serialize advisor ledger: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, body).map_err(|e| format!("Cannot write advisor ledger tmp: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Cannot commit advisor ledger: {e}")
        })?;
        Ok(())
    }

    pub fn record_allocation(
        &self,
        input: RecordOptionCfInput,
    ) -> Result<OptionCfAllocationEntry, String> {
        if !input.amount_usd.is_finite()
            || input.amount_usd <= 0.0
            || input.amount_usd > 10_000_000.0
        {
            return Err("จำนวนเงินที่บันทึกต้องอยู่ระหว่าง $0.01 ถึง $10,000,000.00".into());
        }
        let now = utc_now_str();
        let eff_utc = input
            .effective_utc
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&now)
            .to_string();
        if eff_utc.len() > 64 {
            return Err("รูปแบบเวลา effective_utc ยาวเกินกำหนด".into());
        }
        let month_ym = input
            .month_ym
            .as_deref()
            .and_then(extract_month_ym)
            .or_else(|| extract_month_ym(&eff_utc))
            .unwrap_or_else(current_month_ym);

        let sym = input.symbol.unwrap_or_default().trim().to_ascii_uppercase();
        if sym.len() > 64 {
            return Err("ชื่อสัญญา symbol ยาวเกิน 64 ตัวอักษร".into());
        }
        let parsed = parse_binance_option_symbol(&sym);
        let series_tag = parsed.as_ref().map_or_else(
            || month_ym.clone(),
            |p| {
                let mtag =
                    exchange_binance::options_board::quarterly_month_tag(p.month).unwrap_or("EXP");
                format!("{}-{mtag}", p.year)
            },
        );
        let opt_type = parsed.as_ref().map(|p| {
            if p.is_call {
                "CALL".into()
            } else {
                "PUT".into()
            }
        });
        let ext_id = input
            .external_trade_id
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if ext_id.as_ref().is_some_and(|s| s.len() > 128) {
            return Err("รหัส external_trade_id ยาวเกิน 128 ตัวอักษร".into());
        }
        let clean_note = input.note.unwrap_or_default().trim().to_string();
        if clean_note.chars().count() > 280 {
            return Err("หมายเหตุยาวเกิน 280 ตัวอักษร".into());
        }

        let mut guard = self.inner.lock().expect("advisor store mutex");
        if let Some(ref eid) = ext_id {
            if guard.allocations.iter().any(|a| {
                !a.voided
                    && a.kind == input.kind
                    && a.external_trade_id.as_deref() == Some(eid.as_str())
            }) {
                return Err(format!("รายการรหัส {eid} ถูกบันทึกหักในสมุด CF ไปแล้ว"));
            }
        }

        let seq = guard.allocations.len() + 1;
        let entry = OptionCfAllocationEntry {
            entry_id: format!("optcf_{}_{seq:04}", month_ym.replace('-', "")),
            kind: input.kind,
            month_ym,
            effective_utc: eff_utc,
            recorded_utc: now,
            symbol: sym,
            series_tag,
            option_type: opt_type,
            quantity: input.quantity.filter(|q| q.is_finite() && *q > 0.0),
            unit_price: input.unit_price.filter(|p| p.is_finite() && *p >= 0.0),
            amount_usd: round_dp(input.amount_usd, 2),
            external_trade_id: ext_id,
            note: clean_note,
            voided: false,
            voided_utc: None,
        };
        guard.allocations.push(entry.clone());
        Self::persist_locked(self.file_path.as_deref(), &guard)?;
        Ok(entry)
    }

    pub fn void_allocation(&self, entry_id: &str) -> Result<OptionCfAllocationEntry, String> {
        let needle = entry_id.trim();
        let mut guard = self.inner.lock().expect("advisor store mutex");
        let idx = guard
            .allocations
            .iter()
            .position(|a| a.entry_id == needle)
            .ok_or_else(|| format!("ไม่พบรายการ {needle}"))?;
        if guard.allocations[idx].voided {
            return Err("รายการนี้ถูกยกเลิกไปแล้ว".into());
        }
        guard.allocations[idx].voided = true;
        guard.allocations[idx].voided_utc = Some(utc_now_str());
        let updated = guard.allocations[idx].clone();
        Self::persist_locked(self.file_path.as_deref(), &guard)?;
        Ok(updated)
    }

    pub fn set_transisquant_marked(
        &self,
        external_trade_id: &str,
        marked: bool,
    ) -> Result<Vec<String>, String> {
        let clean = external_trade_id.trim();
        if clean.is_empty() || clean.len() > 128 {
            return Err("external_trade_id must be 1..=128 chars".into());
        }
        let mut guard = self.inner.lock().expect("advisor store mutex");
        if marked {
            guard.transisquant_marked_ids.insert(clean.to_string());
        } else {
            guard.transisquant_marked_ids.remove(clean);
        }
        Self::persist_locked(self.file_path.as_deref(), &guard)?;
        Ok(guard.transisquant_marked_ids.iter().cloned().collect())
    }

    #[must_use]
    pub fn transisquant_marked_list(&self) -> Vec<String> {
        let guard = self.inner.lock().expect("advisor store mutex");
        guard.transisquant_marked_ids.iter().cloned().collect()
    }

    pub fn reset_ratchet_peak(&self, series_key: &str) -> Result<(), String> {
        let mut guard = self.inner.lock().expect("advisor store mutex");
        if series_key.trim().is_empty() || series_key.eq_ignore_ascii_case("ALL") {
            guard.ratchet_peaks.clear();
        } else {
            guard.ratchet_peaks.remove(series_key.trim());
        }
        Self::persist_locked(self.file_path.as_deref(), &guard)
    }

    fn update_and_get_ratchet_peak(
        &self,
        series_key: &str,
        current_future_bid: f64,
        f_arm: f64,
    ) -> RatchetPeakState {
        let mut guard = self.inner.lock().expect("advisor store mutex");
        let now = utc_now_str();
        let entry = guard
            .ratchet_peaks
            .entry(series_key.to_string())
            .or_insert_with(|| RatchetPeakState {
                series_key: series_key.to_string(),
                armed: false,
                armed_utc: None,
                peak_future_price: 0.0,
                peak_updated_utc: None,
            });
        let mut dirty = false;
        if current_future_bid > 0.0 && f_arm.is_finite() && current_future_bid >= f_arm {
            if !entry.armed {
                entry.armed = true;
                entry.armed_utc = Some(now.clone());
                entry.peak_future_price = current_future_bid;
                entry.peak_updated_utc = Some(now);
                dirty = true;
            } else if current_future_bid > entry.peak_future_price {
                entry.peak_future_price = current_future_bid;
                entry.peak_updated_utc = Some(now);
                dirty = true;
            }
        } else if entry.armed && current_future_bid > entry.peak_future_price {
            entry.peak_future_price = current_future_bid;
            entry.peak_updated_utc = Some(now);
            dirty = true;
        }
        let snap = entry.clone();
        if dirty {
            let _ = Self::persist_locked(self.file_path.as_deref(), &guard);
        }
        snap
    }

    /// Aggregate Monthly Realized Bot Cashflow (active + archived USD-M ETH sleeves)
    /// against recorded Monthly Option Spend & Payouts.
    #[must_use]
    pub fn build_monthly_cf_report(
        &self,
        slots: &[std::sync::Arc<EngineSlot>],
        portfolio: &PortfolioRegistry,
    ) -> MonthlyCfLedgerReport {
        let mut monthly_earned: BTreeMap<String, f64> = BTreeMap::new();
        let cur_ym = current_month_ym();
        monthly_earned.entry(cur_ym.clone()).or_insert(0.0);

        // 1. Sum closed lot realized PnL across active USD-M slots
        for slot in slots {
            if slot.market_kind.is_coin_m() {
                continue;
            }
            let lots = {
                let eng = slot.engine.lock().expect("engine mutex");
                if !eng.is_configured() {
                    continue;
                }
                eng.ledger
                    .list_lots(Some(&[LotStatus::Closed]))
                    .unwrap_or_default()
            };
            for lot in lots {
                let ym = extract_month_ym(&lot.updated_utc)
                    .or_else(|| extract_month_ym(&lot.created_utc))
                    .unwrap_or_else(|| cur_ym.clone());
                *monthly_earned.entry(ym).or_insert(0.0) += lot.realized_pnl_usd;
            }
        }

        // 2. Include archived USD-M sleeves so historical earned CF never disappears when switching models
        let manifest = portfolio.manifest_snapshot();
        for sleeve in manifest.sleeves {
            if !sleeve.status.is_archived() || sleeve.product_type == "COIN_M" {
                continue;
            }
            if let Some(ref db_str) = sleeve.archive_db_path {
                let p = PathBuf::from(db_str);
                if p.is_file() {
                    if let Ok(ro) = LedgerStore::open_readonly(
                        &p,
                        &sleeve.client_prefix,
                        sleeve.contract_size_usd,
                    ) {
                        if let Ok(lots) = ro.list_lots(Some(&[LotStatus::Closed])) {
                            for lot in lots {
                                let ym = extract_month_ym(&lot.updated_utc)
                                    .or_else(|| extract_month_ym(&lot.created_utc))
                                    .unwrap_or_else(|| cur_ym.clone());
                                *monthly_earned.entry(ym).or_insert(0.0) += lot.realized_pnl_usd;
                            }
                        }
                    }
                }
            }
        }

        let guard = self.inner.lock().expect("advisor store mutex");
        let mut all_months: BTreeSet<String> = monthly_earned.keys().cloned().collect();
        for a in &guard.allocations {
            if !a.voided {
                all_months.insert(a.month_ym.clone());
            }
        }

        let mut running_avail = 0.0;
        let mut total_earned = 0.0;
        let mut total_seed = 0.0;
        let mut total_spend = 0.0;
        let mut total_payout = 0.0;
        let mut month_rows_asc: Vec<MonthlyCfOptionRow> = Vec::new();

        for ym in all_months {
            let earned = round_dp(*monthly_earned.get(&ym).unwrap_or(&0.0), 2);
            let mut seed = 0.0;
            let mut spend = 0.0;
            let mut payout = 0.0;
            let mut cnt = 0usize;
            for a in guard
                .allocations
                .iter()
                .filter(|x| !x.voided && x.month_ym == ym)
            {
                cnt += 1;
                match a.kind {
                    OptionCfEntryKind::OptionSpend => spend += a.amount_usd,
                    OptionCfEntryKind::OptionPayout => payout += a.amount_usd,
                    OptionCfEntryKind::SeparateSeed => seed += a.amount_usd,
                }
            }
            seed = round_dp(seed, 2);
            spend = round_dp(spend, 2);
            payout = round_dp(payout, 2);

            total_earned += earned;
            total_seed += seed;
            total_spend += spend;
            total_payout += payout;

            let net_carry = round_dp(earned + payout - spend, 2);
            running_avail = round_dp(running_avail + earned + seed + payout - spend, 2);
            let burn_pct = if earned > 0.01 {
                Some(round_dp((spend / earned) * 100.0, 1))
            } else if spend > 0.0 {
                Some(100.0)
            } else {
                Some(0.0)
            };

            month_rows_asc.push(MonthlyCfOptionRow {
                month_ym: ym,
                earned_bot_cf_usd: earned,
                separate_seed_usd: seed,
                option_spend_usd: spend,
                option_payout_usd: payout,
                monthly_burn_pct_of_cf: burn_pct,
                net_monthly_carry_usd: net_carry,
                positive_net_carry: net_carry >= -0.005,
                cumulative_available_cf_usd: running_avail,
                active_entries_count: cnt,
            });
        }

        let cur_row = month_rows_asc
            .iter()
            .find(|r| r.month_ym == cur_ym)
            .cloned();

        month_rows_asc.reverse(); // Newest month on top for UI

        let net_avail = round_dp(
            (total_earned + total_seed + total_payout - total_spend).max(0.0),
            2,
        );
        let q_budget = round_dp((0.38 * net_avail).min(900.0), 2);
        let pm_buffer = round_dp((net_avail - q_budget).max(0.0), 2);

        let mut entries = guard.allocations.clone();
        entries.reverse();
        let deducted_ids: Vec<String> = guard
            .allocations
            .iter()
            .filter(|a| !a.voided)
            .filter_map(|a| a.external_trade_id.clone())
            .collect();

        MonthlyCfLedgerReport {
            current_month_ym: cur_ym,
            current_month_earned_cf_usd: cur_row.as_ref().map_or(0.0, |r| r.earned_bot_cf_usd),
            current_month_option_spend_usd: cur_row.as_ref().map_or(0.0, |r| r.option_spend_usd),
            current_month_option_payout_usd: cur_row.as_ref().map_or(0.0, |r| r.option_payout_usd),
            current_month_net_carry_usd: cur_row.as_ref().map_or(0.0, |r| r.net_monthly_carry_usd),
            current_month_burn_pct: cur_row.and_then(|r| r.monthly_burn_pct_of_cf),
            total_earned_bot_cf_usd: round_dp(total_earned, 2),
            total_separate_seed_usd: round_dp(total_seed, 2),
            total_option_spend_usd: round_dp(total_spend, 2),
            total_option_payout_usd: round_dp(total_payout, 2),
            net_available_cf_reserve_usd: net_avail,
            recommended_quarter_budget_38pct_usd: q_budget,
            pm_cash_margin_buffer_62pct_usd: pm_buffer,
            months: month_rows_asc,
            entries,
            deducted_external_trade_ids: deducted_ids,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotInventoryAggregate {
    pub held_spot_eth: f64,
    pub pending_buy_eth: f64,
    pub max_capacity_eth: f64,
    pub utilization_ratio_u: f64,
    pub utilization_pct: f64,
    pub weighted_avg_cost_usd: f64,
    pub current_spot_usd: f64,
    pub unrealized_pnl_usd: f64,
    pub cost_basis_drag_ratio: f64,
    pub active_eth_sleeves: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedOptionTicket {
    pub role: String,
    pub action: String, // Always "แนะนำซื้อ (พี่กด Execute เอง)"
    pub symbol: String,
    pub option_type: String,
    pub expiry_code: String,
    pub strike: f64,
    pub em_distance: f64,
    pub recommended_qty_eth: f64,
    pub bid_usd: f64,
    pub ask_usd: f64,
    pub passive_limit_price_usd: f64,
    pub estimated_cost_usd: f64,
    pub delta_unit: f64,
    pub mark_iv_pct: f64,
    pub spread_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatedFutureRatchetAdvice {
    pub active: bool,
    pub source_label: String,
    pub call_symbol: String,
    pub call_strike: f64,
    pub call_qty_eth: f64,
    pub total_ticket_cost_usd: f64,
    pub dated_future_symbol: String,
    pub current_future_bid: f64,
    pub tranche1_qty_40pct: f64,
    pub tranche1_zero_cost_future_price: f64,
    pub tranche1_reached: bool,
    pub tranche2_qty_45pct: f64,
    pub arm_line_future_price: f64,
    pub breakeven_floor_future_price: f64,
    pub trail_distance_usd: f64,
    pub armed: bool,
    pub peak_future_price: f64,
    pub dynamic_stop_sell_trigger: f64,
    pub runner_qty_15pct: f64,
    pub status_badge: String,
    pub action_guidance_pm: String,
    pub action_guidance_standard: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvariantCheckBanner {
    pub spot_le_lp_ok: bool,
    pub held_spot_eth: f64,
    pub current_lp_eth: f64,
    pub lp_deficit_eth: f64,
    pub short_future_le_lc_ok: bool,
    pub current_short_future_eth: f64,
    pub current_lc_eth: f64,
    pub no_naked_short_option_ok: bool,
    pub o3_surface_ok: bool,
    pub net_effective_delta_eth: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryOptionAdviceReport {
    pub advisory_only: bool,
    pub state_code: u8,
    pub state_title: String,
    pub state_rationale: String,
    pub target_structure_label: String,
    pub inventory: BotInventoryAggregate,
    pub invariants: InvariantCheckBanner,
    pub budget_cap_usd: f64,
    pub budget_spend_fraction_pct: f64,
    pub recommended_tickets: Vec<RecommendedOptionTicket>,
    pub total_recommended_cost_usd: f64,
    pub post_advice_lp_total_eth: f64,
    pub post_advice_lc_total_eth: f64,
    pub compressed_cost_basis_at_minus25pct: Option<f64>,
    pub ratchet: DatedFutureRatchetAdvice,
}

#[must_use]
pub fn aggregate_eth_bot_inventory(
    slots: &[std::sync::Arc<EngineSlot>],
    fallback_spot: f64,
) -> BotInventoryAggregate {
    let mut held_eth = 0.0;
    let mut pending_eth = 0.0;
    let mut max_cap = 0.0;
    let mut total_cost = 0.0;
    let mut latest_px = fallback_spot;
    let mut active_cnt = 0usize;

    for slot in slots {
        if slot.market_kind.is_coin_m() {
            continue;
        }
        let eng = slot.engine.lock().expect("engine mutex");
        if !eng.is_configured() {
            continue;
        }
        active_cnt += 1;
        let px = if eng.telemetry.mark_price > 0.0 {
            eng.telemetry.mark_price
        } else {
            eng.telemetry.last_price
        };
        if px > 0.0 {
            latest_px = px;
        }
        max_cap += eng.config.effective_max_open_qty().to_f64().unwrap_or(0.0);

        if let Ok(lots) = eng.ledger.list_lots(Some(&[
            LotStatus::Holding,
            LotStatus::OpenTp,
            LotStatus::OpenBuy,
        ])) {
            for lot in lots {
                let st = LotStatus::parse(&lot.status);
                match st {
                    LotStatus::Holding | LotStatus::OpenTp => {
                        let rem_qty = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                        if rem_qty > 1e-8 {
                            held_eth += rem_qty;
                            total_cost += rem_qty * lot.avg_entry_price;
                        }
                    }
                    LotStatus::OpenBuy => {
                        let rem_buy = (lot.target_qty - lot.filled_buy_qty).max(0.0);
                        pending_eth += rem_buy;
                    }
                    _ => {}
                }
            }
        }
    }

    let eff_cap = if max_cap > 0.05 { max_cap } else { 2.0 };
    let u = (held_eth / eff_cap).clamp(0.0, 1.0);
    let avg_cost = if held_eth > 1e-6 {
        total_cost / held_eth
    } else {
        latest_px
    };
    let unr = if held_eth > 1e-6 && latest_px > 0.0 {
        held_eth * (latest_px - avg_cost)
    } else {
        0.0
    };
    let drag = if held_eth > 1e-6 && latest_px > 0.0 {
        avg_cost / latest_px
    } else {
        1.0
    };

    BotInventoryAggregate {
        held_spot_eth: round_dp(held_eth, 4),
        pending_buy_eth: round_dp(pending_eth, 4),
        max_capacity_eth: round_dp(eff_cap, 4),
        utilization_ratio_u: round_dp(u, 4),
        utilization_pct: round_dp(u * 100.0, 1),
        weighted_avg_cost_usd: round_dp(avg_cost, 2),
        current_spot_usd: round_dp(latest_px, 2),
        unrealized_pnl_usd: round_dp(unr, 2),
        cost_basis_drag_ratio: round_dp(drag, 4),
        active_eth_sleeves: active_cnt,
    }
}

fn pick_best_wing_strike(
    board: &BinanceOptionBoardSnapshot,
    is_call: bool,
    target_em_mult: f64,
) -> Option<(f64, f64, OptionLegCell)> {
    let spot = board.spot_index_price;
    let em = board.expected_move_usd.max(1.0);
    let target_k = if is_call {
        spot + target_em_mult * em
    } else {
        (spot - target_em_mult * em).max(1.0)
    };

    let candidates: Vec<(f64, f64, &OptionLegCell)> = board
        .rows
        .iter()
        .filter_map(|r| {
            if is_call && r.strike < spot {
                return None;
            }
            if !is_call && r.strike > spot {
                return None;
            }
            let leg = if is_call {
                r.call.as_ref()?
            } else {
                r.put.as_ref()?
            };
            let px = if leg.ask > 0.0 { leg.ask } else { leg.mid };
            if px <= 0.5 {
                return None;
            }
            Some((r.strike, r.em_distance, leg))
        })
        .collect();

    // Prefer liquid strikes (`spread_pct <= 22%` when quotes exist) near `target_k` / `$35-$75` Expected Move zone
    candidates
        .iter()
        .min_by(|a, b| {
            let pen_a = if a.2.spread_pct > 25.0 {
                0.35 * em
            } else {
                0.0
            };
            let pen_b = if b.2.spread_pct > 25.0 {
                0.35 * em
            } else {
                0.0
            };
            let da = (a.0 - target_k).abs() + pen_a;
            let db = (b.0 - target_k).abs() + pen_b;
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(k, em_d, leg)| (*k, *em_d, (*leg).clone()))
}

fn floor_step_1dp(q: f64) -> f64 {
    if !q.is_finite() || q < 0.1 {
        return 0.0;
    }
    ((q * 10.0).floor()) / 10.0
}

/// Compute 100% Advisory-Only Option & Dated Future Ratchet recommendations from live bot inventory,
/// monthly CF reserve ledger, held option positions, and the live Binance 3M Option Board.
pub fn evaluate_inventory_option_advice(
    advisor_store: &OptionsAdvisorStore,
    inv: BotInventoryAggregate,
    cf_report: &MonthlyCfLedgerReport,
    held_opts: &HeldOptionsSummary,
    held_short_dated_future_eth: f64,
    board: Option<&BinanceOptionBoardSnapshot>,
) -> InventoryOptionAdviceReport {
    let u = inv.utilization_ratio_u;
    let spot = board.map_or(inv.current_spot_usd, |b| {
        if b.spot_index_price > 0.0 {
            b.spot_index_price
        } else {
            inv.current_spot_usd
        }
    });

    // Classify 4-State Inventory Cycle (O1–O15 Playbook)
    let (state_code, state_title, state_rationale, target_struct) = if u < 0.25 {
        (
            1,
            "จังหวะที่ 1: ของเบาโซนสูง (Light Inventory < 25%)".to_string(),
            "บอทถือของน้อย ความเสี่ยงดอยเก่าต่ำ แต่มีความเสี่ยงรับมีดรอบใหม่หากตลาดกลับตัวลง -> ตัดงบ Call ทิ้งเพื่อไม่เสีย Theta ฟรี แล้วเน้นซื้อ Put แถว ~1.0x EM ($40–$60/ETH) ดักรวบขาลง".to_string(),
            "Pure Put Hunter (3P : 0C — เน้น Put ล้วน ไม่มี Call)".to_string(),
        )
    } else if u >= 0.75 {
        (
            3,
            "จังหวะที่ 3: ของเต็มมือโซนล่าง (Full Inventory ≥ 75%)".to_string(),
            "บอทช้อนสะสมจนของแน่นมือ ต้องล็อกพื้น Long Put >= ของในมือ (1:1) กันหมีลูกสองไว้ก่อน แล้วเอียงงบส่วนเกินไปจัด 2 Call : 1 Put (Strap) สร้าง 'ของเสมือน' แทนของจริงที่บอทจะรินขายเร็วตอนขาขึ้น".to_string(),
            "1:1 Put Floor + 2C : 1P Strap Upside (พื้น Put กันเหว + อัด Call รันเทรนด์)".to_string(),
        )
    } else if inv.cost_basis_drag_ratio > 1.015 {
        (
            2,
            "จังหวะที่ 2: กำลังรับของขาลง (Accumulating Drawdown 25%–75%)".to_string(),
            "ราคาอยู่ต่ำกว่าต้นทุนเฉลี่ยบอท ของในมือกำลังไต่ขึ้น -> ยืนพื้น Long Put คลุมของและเพดานช้อนเป็นหลัก (2P : 1C) เพื่อให้ +Gamma บีบลดต้นทุนเฉลี่ยหากลงต่อ".to_string(),
            "Asymmetric Downside Guard (2P : 1C)".to_string(),
        )
    } else {
        (
            4,
            "จังหวะที่ 4: กำลังระบายของขาขึ้น (Unloading Into Rally 25%–75%)".to_string(),
            "ราคาสูงกว่าต้นทุนเฉลี่ย บอทกำลังทยอยขายเก็บ CF เข้าคลัง -> รักษาพื้น Put คลุมของที่เหลือ และเฝ้าเส้นสับไก Short Dated Future เพื่อแปลง Long Call ในมือเป็น Long Put ฟรีบนยอด".to_string(),
            "Balanced Relay + 2-Tranche Free-Put Ratchet".to_string(),
        )
    };

    let cur_lp = held_opts.total_long_put_qty;
    let cur_lc = held_opts.total_long_call_qty;
    let lp_deficit = round_dp((inv.held_spot_eth - cur_lp).max(0.0), 4);
    let spot_le_lp_ok = cur_lp + 1e-6 >= inv.held_spot_eth;
    let sf_le_lc_ok = held_short_dated_future_eth <= cur_lc + 1e-6;
    let no_naked_short =
        held_opts.total_short_put_qty < 1e-6 && held_opts.total_short_call_qty < 1e-6;
    let o3_ok = board.is_none_or(|b| b.o3_surface_sanity.surface_sanity_ok);

    // Determine ATM IV to apply O11 Vol-of-Vol throttle (38% normal -> 26% if IV > 55%)
    let atm_iv = board
        .and_then(|b| {
            b.rows
                .iter()
                .find(|r| r.is_atm)
                .and_then(|r| r.put.as_ref().or(r.call.as_ref()))
                .map(|l| l.mark_iv_pct)
        })
        .unwrap_or(42.0);
    let spend_frac = if atm_iv <= 55.0 { 0.38 } else { 0.26 };
    let em_target_mult = if atm_iv <= 52.0 { 1.02 } else { 1.12 };
    let budget_cap = round_dp(
        (spend_frac * cf_report.net_available_cf_reserve_usd).min(900.0),
        2,
    );

    let mut tickets: Vec<RecommendedOptionTicket> = Vec::new();
    let mut rec_lp_add = 0.0;
    let mut rec_lc_add = 0.0;
    let mut unit_delta_lp = -0.22;
    let mut unit_delta_lc = 0.22;
    let mut selected_put_strike = 0.85 * spot;
    let mut selected_call_strike = 1.15 * spot;
    let mut selected_call_sym = String::new();

    if let Some(b) = board {
        let put_cand = pick_best_wing_strike(b, false, em_target_mult);
        let call_cand = pick_best_wing_strike(b, true, em_target_mult);

        if let Some((kp, em_p, leg_p)) = put_cand {
            selected_put_strike = kp;
            if leg_p.delta.abs() > 0.01 {
                unit_delta_lp = leg_p.delta;
            }
            let px_p = if leg_p.ask > 0.0 {
                round_dp(leg_p.mid + 0.15 * (leg_p.ask - leg_p.mid), 2)
            } else {
                leg_p.mid.max(1.0)
            };

            let px_c_opt = call_cand.as_ref().map(|(kc, em_c, leg_c)| {
                let pxc = if leg_c.ask > 0.0 {
                    round_dp(leg_c.mid + 0.15 * (leg_c.ask - leg_c.mid), 2)
                } else {
                    leg_c.mid.max(1.0)
                };
                (*kc, *em_c, leg_c.clone(), pxc)
            });

            if budget_cap >= 15.0 && px_p > 0.5 {
                // Step 1: Enforce Spot <= LP 1:1 floor deficit first!
                let min_floor_need =
                    (inv.held_spot_eth.max(0.5 * inv.max_capacity_eth) - cur_lp).max(0.0);
                let max_aff_p = floor_step_1dp(budget_cap / px_p);

                let (q_p_buy, q_c_buy) = match state_code {
                    1 => {
                        // Pure Put Hunter (3P : 0C)
                        let desired_p = (1.5 * inv.max_capacity_eth - cur_lp).max(min_floor_need);
                        (floor_step_1dp(desired_p).min(max_aff_p).min(6.0), 0.0)
                    }
                    3 => {
                        // 1:1 Put Floor + 2C:1P Strap on surplus
                        let base_p = floor_step_1dp(min_floor_need).min(max_aff_p);
                        let rem = (budget_cap - base_p * px_p).max(0.0);
                        if let Some((_, _, _, px_c)) = px_c_opt {
                            let add_p = floor_step_1dp((0.25 * rem) / px_p);
                            let tot_p = round_dp((base_p + add_p).min(6.0), 1);
                            let rem2 = (budget_cap - tot_p * px_p).max(0.0);
                            let tot_c = floor_step_1dp(rem2 / px_c.max(1.0)).min(6.0);
                            (tot_p, tot_c)
                        } else {
                            (base_p, 0.0)
                        }
                    }
                    _ => {
                        // State 2 & 4: 2P : 1C asymmetric guard
                        let base_p = floor_step_1dp(min_floor_need).min(max_aff_p);
                        let rem = (budget_cap - base_p * px_p).max(0.0);
                        if let Some((_, _, _, px_c)) = px_c_opt {
                            let add_p = floor_step_1dp((0.60 * rem) / px_p);
                            let tot_p = round_dp((base_p + add_p).min(6.0), 1);
                            let rem2 = (budget_cap - tot_p * px_p).max(0.0);
                            let tot_c = floor_step_1dp(rem2 / px_c.max(1.0)).min(6.0);
                            (tot_p, tot_c)
                        } else {
                            (max_aff_p.min(6.0), 0.0)
                        }
                    }
                };

                if q_p_buy >= 0.1 {
                    rec_lp_add = q_p_buy;
                    tickets.push(RecommendedOptionTicket {
                        role: if state_code == 1 {
                            "Over-Hedge Put ดักยอด (Pure Put)".into()
                        } else {
                            "เกราะพื้น Spot <= LP & บีบต้นทุนขาลง".into()
                        },
                        action: "แนะนำซื้อ PUT (พี่กด Execute เอง)".into(),
                        symbol: leg_p.symbol.clone(),
                        option_type: "PUT".into(),
                        expiry_code: b.selected_expiry.clone(),
                        strike: kp,
                        em_distance: em_p,
                        recommended_qty_eth: q_p_buy,
                        bid_usd: leg_p.bid,
                        ask_usd: leg_p.ask,
                        passive_limit_price_usd: px_p,
                        estimated_cost_usd: round_dp(q_p_buy * px_p, 2),
                        delta_unit: leg_p.delta,
                        mark_iv_pct: leg_p.mark_iv_pct,
                        spread_pct: leg_p.spread_pct,
                    });
                }

                if q_c_buy >= 0.1 {
                    if let Some((kc, em_c, leg_c, px_c)) = px_c_opt {
                        rec_lc_add = q_c_buy;
                        selected_call_strike = kc;
                        selected_call_sym = leg_c.symbol.clone();
                        if leg_c.delta.abs() > 0.01 {
                            unit_delta_lc = leg_c.delta;
                        }
                        tickets.push(RecommendedOptionTicket {
                            role: "ของเสมือนขาขึ้น (Virtual Inventory + แปลงเป็น Put ฟรี)".into(),
                            action: "แนะนำซื้อ CALL (พี่กด Execute เอง)".into(),
                            symbol: leg_c.symbol,
                            option_type: "CALL".into(),
                            expiry_code: b.selected_expiry.clone(),
                            strike: kc,
                            em_distance: em_c,
                            recommended_qty_eth: q_c_buy,
                            bid_usd: leg_c.bid,
                            ask_usd: leg_c.ask,
                            passive_limit_price_usd: px_c,
                            estimated_cost_usd: round_dp(q_c_buy * px_c, 2),
                            delta_unit: leg_c.delta,
                            mark_iv_pct: leg_c.mark_iv_pct,
                            spread_pct: leg_c.spread_pct,
                        });
                    }
                } else if let Some((kc, _, leg_c, _)) = px_c_opt {
                    selected_call_strike = kc;
                    selected_call_sym = leg_c.symbol;
                }
            }
        }
    }

    let rec_cost: f64 = round_dp(tickets.iter().map(|t| t.estimated_cost_usd).sum(), 2);
    let post_lp = round_dp(cur_lp + rec_lp_add, 4);
    let post_lc = round_dp(cur_lc + rec_lc_add, 4);

    let net_eff_delta = round_dp(
        inv.held_spot_eth
            + (cur_lp + rec_lp_add) * unit_delta_lp
            + (cur_lc + rec_lc_add) * unit_delta_lc
            - held_short_dated_future_eth,
        3,
    );

    // Effective Cost-Basis Compression Preview on a -25% ETH drop
    let compressed_cost = if inv.held_spot_eth > 0.05 && spot > 0.0 && post_lp > 0.0 {
        let crash_spot = 0.75 * spot;
        let put_pay = (post_lp * (selected_put_strike - crash_spot).max(0.0) - rec_cost).max(0.0);
        Some(round_dp(
            (inv.weighted_avg_cost_usd - put_pay / inv.held_spot_eth).max(0.0),
            2,
        ))
    } else {
        None
    };

    // 2-Tranche Short Dated Quarterly Future Ratchet (Live Held LC preferred; fallback to Recommended LC preview)
    let held_lc_pos = held_opts
        .positions
        .iter()
        .filter(|p| p.side == "LONG" && p.option_type == "CALL" && p.quantity > 0.05)
        .max_by(|a, b| {
            a.quantity
                .partial_cmp(&b.quantity)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

    let (ratchet_src, r_sym, r_kc, r_qlc, r_cost) = if let Some(pos) = held_lc_pos {
        let est_suite_cost = if cf_report.current_month_option_spend_usd > 0.0 {
            cf_report.current_month_option_spend_usd
        } else {
            (pos.quantity * pos.entry_price * 1.5).max(50.0)
        };
        (
            "คำนวณจาก Long Call ที่ถือจริงในพอร์ต".to_string(),
            pos.symbol.clone(),
            pos.strike,
            pos.quantity,
            round_dp(est_suite_cost, 2),
        )
    } else if rec_lc_add >= 0.1 {
        (
            "จำลองล่วงหน้าจากชุดตั๋วที่แนะนำ".to_string(),
            selected_call_sym,
            selected_call_strike,
            rec_lc_add,
            rec_cost.max(40.0),
        )
    } else {
        (
            "ยังไม่มีสถานะ Long Call (โหมดถือ Put ล้วน)".to_string(),
            String::new(),
            selected_call_strike,
            0.0,
            0.0,
        )
    };

    let (df_sym, df_bid) = board.and_then(|b| b.dated_future.as_ref()).map_or_else(
        || {
            let exp = board.map_or("QUARTERLY", |b| b.selected_expiry.as_str());
            (
                format!("ETHUSDT_{exp} (ประเมินจาก Spot)"),
                round_dp(spot * 1.01, 2),
            )
        },
        |d| {
            let px = if d.bid > 0.0 {
                d.bid
            } else if d.mid > 0.0 {
                d.mid
            } else {
                spot * 1.01
            };
            (d.symbol.clone(), round_dp(px, 2))
        },
    );

    let em_90 = board.map_or(0.15 * spot, |b| b.expected_move_usd);
    let trail_dist = round_dp((0.40 * em_90).max(25.0), 2);

    let ratchet = if r_qlc >= 0.2 && r_kc > 0.0 {
        let q1 = round_dp(0.40 * r_qlc, 2);
        let q2 = round_dp(0.45 * r_qlc, 2);
        let q3 = round_dp((r_qlc - q1 - q2).max(0.0), 2);
        let q_lock_tot = (q1 + q2).max(0.1);

        let f_be1 = round_dp(r_kc + r_cost / q1.max(0.05), 2);
        let f_be_floor = round_dp(r_kc + r_cost / q_lock_tot, 2);
        let f_arm = round_dp(r_kc + 1.15 * (r_cost / q_lock_tot), 2);

        let series_key = if r_sym.is_empty() {
            format!("SIM_{r_kc:.0}")
        } else {
            r_sym.clone()
        };
        let peak_state = advisor_store.update_and_get_ratchet_peak(&series_key, df_bid, f_arm);
        let trig = if peak_state.armed {
            round_dp(f_be_floor.max(peak_state.peak_future_price - trail_dist), 2)
        } else {
            f_be_floor
        };
        let t1_hit = df_bid >= f_be1 && df_bid > 0.0;

        let (badge, pm_msg, std_msg) = if peak_state.armed && df_bid <= trig {
            (
                "สับไกล็อก! (ย่อแตะเส้น Trailing / พื้นคุ้มทุน)".to_string(),
                format!("บัญชี PM: แนะนำกด Short {df_sym} จำนวน <= {q_lock_tot:.2} ETH แถว ${df_bid:.0} เพื่อล็อกตั๋วฟรีและแปลง LC เป็น Put ฟรีบนยอด"),
                format!("บัญชีแยก Margin: แนะนำกด Sell-to-Close ขายทำกำไร {r_sym} ออก {q_lock_tot:.2} ETH เก็บเงินสดเข้าคลัง (ห้ามเปิด Short Future แยกกระเป๋า)"),
            )
        } else if peak_state.armed {
            (
                format!("ปลดเซฟแล้ว — ปล่อยรันเทรนด์ (Peak ${:.0})", peak_state.peak_future_price),
                format!("บัญชี PM: วาง/เลื่อน Stop-Sell {df_sym} จำนวน {q2:.2} ETH ตามขึ้นมาที่ ${trig:.0} (ห้ามเลื่อนลง)"),
                format!("บัญชีแยก Margin: เฝ้าขายปิด {r_sym} จำนวน {q2:.2} ETH หากราคาย่อหลุด ${trig:.0}"),
            )
        } else if t1_hit {
            (
                "แตะจุดปลดค่าตั๋วไม้ 1 (40% LC)".to_string(),
                format!("บัญชี PM: แนะนำกด Short {df_sym} ไม้แรก {q1:.2} ETH แถว ${df_bid:.0} เพื่อเอาค่าตั๋ว ${r_cost:.0} คืนครบ 100% ก่อน แล้วปล่อยอีก {q2:.2}+{q3:.2} ETH รันต่อ"),
                format!("บัญชีแยก Margin: แนะนำแบ่งขายปิด {r_sym} ออก {q1:.2} ETH เพื่อดึงเงินค่าตั๋ว ${r_cost:.0} คืนเข้าคลังก่อน"),
            )
        } else {
            (
                "นั่งทับมือ (รอทะลุเส้นปลดเซฟ)".to_string(),
                format!("ยังไม่ถึงจุดล็อก รอให้ {df_sym} (ปัจจุบัน ${df_bid:.0}) ไต่ทะลุ ${f_arm:.0} หรือไม้แรก ${f_be1:.0} ก่อนค่ะ"),
                format!("ถือตั๋วรอตามแผน ยังไม่ต้องทำรายการใดๆ จนกว่าจะแตะ ${f_arm:.0} ค่ะ"),
            )
        };

        DatedFutureRatchetAdvice {
            active: true,
            source_label: ratchet_src,
            call_symbol: r_sym,
            call_strike: r_kc,
            call_qty_eth: r_qlc,
            total_ticket_cost_usd: r_cost,
            dated_future_symbol: df_sym,
            current_future_bid: df_bid,
            tranche1_qty_40pct: q1,
            tranche1_zero_cost_future_price: f_be1,
            tranche1_reached: t1_hit,
            tranche2_qty_45pct: q2,
            arm_line_future_price: f_arm,
            breakeven_floor_future_price: f_be_floor,
            trail_distance_usd: trail_dist,
            armed: peak_state.armed,
            peak_future_price: round_dp(peak_state.peak_future_price, 2),
            dynamic_stop_sell_trigger: trig,
            runner_qty_15pct: q3,
            status_badge: badge,
            action_guidance_pm: pm_msg,
            action_guidance_standard: std_msg,
        }
    } else {
        DatedFutureRatchetAdvice {
            active: false,
            source_label: ratchet_src,
            call_symbol: String::new(),
            call_strike: 0.0,
            call_qty_eth: 0.0,
            total_ticket_cost_usd: 0.0,
            dated_future_symbol: df_sym,
            current_future_bid: df_bid,
            tranche1_qty_40pct: 0.0,
            tranche1_zero_cost_future_price: 0.0,
            tranche1_reached: false,
            tranche2_qty_45pct: 0.0,
            arm_line_future_price: 0.0,
            breakeven_floor_future_price: 0.0,
            trail_distance_usd: trail_dist,
            armed: false,
            peak_future_price: 0.0,
            dynamic_stop_sell_trigger: 0.0,
            runner_qty_15pct: 0.0,
            status_badge: "ไม่มีขา Long Call ที่ต้องเฝ้าล็อก Future".into(),
            action_guidance_pm:
                "ในโหมดถือ Put ล้วน ไม่ต้องเปิด Short Future เพิ่มค่ะ ถือตั๋ว Put รอจนจบไตรมาสได้เลย".into(),
            action_guidance_standard: "ถือตั๋ว Put รอจนจบไตรมาสได้เลยค่ะ".into(),
        }
    };

    InventoryOptionAdviceReport {
        advisory_only: true,
        state_code,
        state_title,
        state_rationale,
        target_structure_label: target_struct,
        inventory: inv.clone(),
        invariants: InvariantCheckBanner {
            spot_le_lp_ok,
            held_spot_eth: inv.held_spot_eth,
            current_lp_eth: cur_lp,
            lp_deficit_eth: lp_deficit,
            short_future_le_lc_ok: sf_le_lc_ok,
            current_short_future_eth: round_dp(held_short_dated_future_eth, 4),
            current_lc_eth: cur_lc,
            no_naked_short_option_ok: no_naked_short,
            o3_surface_ok: o3_ok,
            net_effective_delta_eth: net_eff_delta,
        },
        budget_cap_usd: budget_cap,
        budget_spend_fraction_pct: round_dp(spend_frac * 100.0, 0),
        recommended_tickets: tickets,
        total_recommended_cost_usd: rec_cost,
        post_advice_lp_total_eth: post_lp,
        post_advice_lc_total_eth: post_lc,
        compressed_cost_basis_at_minus25pct: compressed_cost,
        ratchet,
    }
}
