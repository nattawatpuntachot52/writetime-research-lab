//! Clean Read-Only Inventory × 3M Quarterly Options Allocation & Paper-Trading Engine.
//!
//! Architectural & Safety Guarantees:
//! 1. **100% Read-Only on Live Venue (`Zero Real Option Orders`)**: Never places or cancels real
//!    Binance Option or Delivery Future orders. All Katherine simulated trades execute strictly
//!    inside the isolated local Paper Portfolio (`options_advisor_state.json`) against real live
//!    Binance `Ask` (on buy) and `Bid` (on close/short-future lock) plus realistic Binance fees.
//! 2. **100% Funded by Real Bot Realized Cashflow**: Reads closed-lot realized CF directly from
//!    active + archived ETH SQLite ledgers without mutating any SQLite database or Master Principal.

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

const ADVISOR_STATE_FILENAME: &str = "options_advisor_state.json";
const ADVISOR_SCHEMA_VERSION: u32 = 3;
const AUTO_TRADE_COOLDOWN_MS: i64 = 6 * 3_600 * 1_000;

fn utc_now_str() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn utc_today_ymd() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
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

/// Official Binance Options transaction fee formula:
/// `0.03%` of underlying Spot index price per contract, capped at `12.5%` of option trade price.
#[must_use]
pub fn estimate_binance_option_fee_usd(spot_usd: f64, option_price_usd: f64, qty_eth: f64) -> f64 {
    if qty_eth <= 0.0 || option_price_usd <= 0.0 {
        return 0.0;
    }
    let per_unit = (0.0003 * spot_usd.max(0.0)).min(0.125 * option_price_usd);
    round_dp((qty_eth * per_unit).max(0.01), 4)
}

/// Realistic Binance Delivery Future taker fee (`5 bps` = `0.05%` notional).
#[must_use]
pub fn estimate_dated_future_fee_usd(future_price_usd: f64, qty_eth: f64) -> f64 {
    if qty_eth <= 0.0 || future_price_usd <= 0.0 {
        return 0.0;
    }
    round_dp((0.0005 * future_price_usd * qty_eth).max(0.01), 4)
}

fn norm_cdf(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.5;
    }
    let a1 = 0.254_829_592;
    let a2 = -0.284_496_736;
    let a3 = 1.421_413_741;
    let a4 = -1.453_152_027;
    let a5 = 1.061_405_429;
    let p = 0.327_591_1;
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let ax = x.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + p * ax);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-ax * ax).exp();
    0.5 * (1.0 + sign * y)
}

fn bs_zero_rate_price(is_call: bool, spot: f64, strike: f64, t_years: f64, sigma: f64) -> f64 {
    let intrinsic = if is_call {
        (spot - strike).max(0.0)
    } else {
        (strike - spot).max(0.0)
    };
    if spot <= 0.0 || strike <= 0.0 || t_years <= 1e-5 || sigma <= 1e-4 {
        return intrinsic;
    }
    let vol_sqrt_t = sigma * t_years.sqrt();
    let d1 = ((spot / strike).ln() + 0.5 * sigma * sigma * t_years) / vol_sqrt_t;
    let d2 = d1 - vol_sqrt_t;
    let val = if is_call {
        spot * norm_cdf(d1) - strike * norm_cdf(d2)
    } else {
        strike * norm_cdf(-d2) - spot * norm_cdf(-d1)
    };
    val.max(intrinsic)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RatchetPeakState {
    pub series_key: String,
    pub armed: bool,
    pub armed_utc: Option<String>,
    pub peak_future_price: f64,
    pub peak_updated_utc: Option<String>,
}

fn default_true() -> bool {
    true
}

fn default_cf_budget_pct() -> f64 {
    38.0
}

fn default_next_seq() -> u64 {
    1
}

fn sanitize_no_sim_text(raw: &str) -> String {
    let mut s = raw
        .replace("พอร์ตจำลอง", "พอร์ต Option")
        .replace("สัญญาจำลอง", "สัญญา")
        .replace("ทำกำไรจำลอง", "ทำกำไร")
        .replace("รีเซ็ตพอร์ตจำลอง", "รีเซ็ตพอร์ต Option")
        .replace("Paper Put", "Put")
        .replace("Paper Call", "Call")
        .replace("จำลอง", "");
    while s.contains("  ") {
        s = s.replace("  ", " ");
    }
    s.trim().to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperDiaryEntry {
    pub entry_id: String,
    pub date_ymd: String,
    pub ts_utc: String,
    pub kind: String, // "DAILY" | "TRADE" | "REGIME" | "NOTE"
    pub title: String,
    pub body: String,
    pub spot_usd: f64,
    pub bot_held_eth: f64,
    pub put_eth: f64,
    pub call_eth: f64,
    pub combined_net_pnl_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperChatBubble {
    pub speaker: String, // "katherine"
    pub tag: String,
    pub ts_utc: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperOptionPosition {
    pub position_id: String,
    pub instrument_kind: String, // "OPTION" | "DATED_FUTURE_LOCK"
    pub symbol: String,
    pub underlying: String,
    pub expiry_code: String,
    pub option_type: String, // "PUT" | "CALL" | "FUTURE_SHORT"
    pub side: String,        // "LONG" | "SHORT"
    pub strike: f64,
    pub quantity_eth: f64,
    pub opened_utc: String,
    pub opened_ms: i64,
    pub source: String, // "KATHERINE_AUTO" | "MANUAL_LAB"
    pub entry_spot_usd: f64,
    pub entry_bot_held_eth: f64,
    pub entry_state_code: u8,
    pub entry_price_usd: f64,
    pub entry_fee_usd: f64,
    pub entry_iv_pct: f64,
    pub entry_em_signed: f64,
    #[serde(default)]
    pub linked_call_position_id: Option<String>,
    pub rationale: String,
    #[serde(default)]
    pub last_bid_usd: f64,
    #[serde(default)]
    pub last_ask_usd: f64,
    #[serde(default)]
    pub last_mark_usd: f64,
    #[serde(default)]
    pub last_iv_pct: f64,
    #[serde(default)]
    pub last_delta: f64,
    #[serde(default)]
    pub last_theta_per_day_usd: f64,
    #[serde(default)]
    pub dte_days: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosedPaperPosition {
    pub position_id: String,
    pub instrument_kind: String,
    pub symbol: String,
    pub expiry_code: String,
    pub option_type: String,
    pub side: String,
    pub strike: f64,
    pub quantity_eth: f64,
    pub source: String,
    pub opened_utc: String,
    pub closed_utc: String,
    pub close_reason: String,
    pub entry_price_usd: f64,
    pub exit_price_usd: f64,
    pub total_fees_usd: f64,
    pub realized_pnl_usd: f64,
    pub lesson_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperDecisionLogEntry {
    pub ts_utc: String,
    pub action: String,
    pub symbol: String,
    pub quantity_eth: f64,
    pub exec_price_usd: f64,
    pub fee_usd: f64,
    pub bot_held_eth: f64,
    pub available_budget_after_usd: f64,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperEquityPoint {
    pub ts_utc: String,
    pub ts_ms: i64,
    pub spot_usd: f64,
    pub bot_net_pnl_usd: f64,
    pub paper_option_net_pnl_usd: f64,
    pub combined_net_pnl_usd: f64,
    pub bot_held_eth: f64,
    pub net_effective_delta_eth: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperPortfolioPersistedState {
    #[serde(default = "default_true")]
    pub auto_pilot: bool,
    #[serde(default = "default_cf_budget_pct")]
    pub cf_budget_pct: f64,
    #[serde(default)]
    pub virtual_study_capital_usd: f64,
    #[serde(default = "default_next_seq")]
    pub next_position_seq: u64,
    #[serde(default)]
    pub last_auto_trade_ms: i64,
    #[serde(default)]
    pub last_status_note: String,
    #[serde(default)]
    pub open_positions: Vec<PaperOptionPosition>,
    #[serde(default)]
    pub closed_positions: Vec<ClosedPaperPosition>,
    #[serde(default)]
    pub decision_journal: Vec<PaperDecisionLogEntry>,
    #[serde(default)]
    pub equity_history: Vec<PaperEquityPoint>,
    #[serde(default)]
    pub diary_entries: Vec<PaperDiaryEntry>,
    #[serde(default = "default_next_seq")]
    pub next_diary_seq: u64,
    #[serde(default)]
    pub last_diary_ymd: String,
    #[serde(default)]
    pub last_diary_state_code: u8,
}

impl Default for PaperPortfolioPersistedState {
    fn default() -> Self {
        Self {
            auto_pilot: true,
            cf_budget_pct: 38.0,
            virtual_study_capital_usd: 0.0,
            next_position_seq: 1,
            last_auto_trade_ms: 0,
            last_status_note: String::new(),
            open_positions: Vec::new(),
            closed_positions: Vec::new(),
            decision_journal: Vec::new(),
            equity_history: Vec::new(),
            diary_entries: Vec::new(),
            next_diary_seq: 1,
            last_diary_ymd: String::new(),
            last_diary_state_code: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionsAdvisorPersistedState {
    pub schema_version: u32,
    #[serde(default)]
    pub ratchet_peaks: BTreeMap<String, RatchetPeakState>,
    #[serde(default)]
    pub transisquant_marked_ids: BTreeSet<String>,
    #[serde(default)]
    pub paper_portfolio: PaperPortfolioPersistedState,
}

impl Default for OptionsAdvisorPersistedState {
    fn default() -> Self {
        Self {
            schema_version: ADVISOR_SCHEMA_VERSION,
            ratchet_peaks: BTreeMap::new(),
            transisquant_marked_ids: BTreeSet::new(),
            paper_portfolio: PaperPortfolioPersistedState::default(),
        }
    }
}

/// Automatic Read-Only Bot Realized CF Summary (computed directly from SQLite closed lots; no manual bookkeeping).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotRealizedCfSummary {
    pub current_month_ym: String,
    pub current_month_earned_cf_usd: f64,
    pub total_earned_bot_cf_usd: f64,
    pub recommended_budget_pct: f64,
    pub recommended_quarter_budget_usd: f64,
}

/// Live Bot Order & Inventory Behavior Pulse studied by Katherine's Paper Engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotOrderLearningPulse {
    pub active_models_summary: String,
    pub open_holding_lots: usize,
    pub open_buy_lots: usize,
    pub closed_lots_total: usize,
    pub closed_lots_7d: usize,
    pub weekly_cf_rate_usd: f64,
    pub daily_cf_rate_usd: f64,
    pub resting_buy_price_usd: Option<f64>,
    pub lowest_tp_price_usd: Option<f64>,
    pub highest_tp_price_usd: Option<f64>,
    pub heaviest_hold_zone: String,
    pub vulnerability_diagnosis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperOpenPositionView {
    pub position_id: String,
    pub instrument_kind: String,
    pub symbol: String,
    pub expiry_code: String,
    pub option_type: String,
    pub side: String,
    pub strike: f64,
    pub quantity_eth: f64,
    pub source: String,
    pub opened_utc: String,
    pub entry_price_usd: f64,
    pub entry_fee_usd: f64,
    pub entry_cost_total_usd: f64,
    pub live_bid_usd: f64,
    pub live_ask_usd: f64,
    pub live_mark_usd: f64,
    pub live_iv_pct: f64,
    #[serde(default)]
    pub dte_days: f64,
    pub live_delta_eth: f64,
    pub live_theta_per_day_usd: f64,
    pub mark_value_usd: f64,
    pub liquidation_bid_value_usd: f64,
    pub unrealized_pnl_mark_usd: f64,
    pub unrealized_pnl_bid_usd: f64,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperWalletSummary {
    pub bot_total_realized_cf_usd: f64,
    pub cf_budget_pct: f64,
    pub cf_funded_allowance_usd: f64,
    pub virtual_study_capital_usd: f64,
    pub total_paper_capital_usd: f64,
    pub open_committed_cost_usd: f64,
    pub available_cash_usd: f64,
    pub open_mark_value_usd: f64,
    pub realized_paper_pnl_usd: f64,
    pub unrealized_paper_pnl_mark_usd: f64,
    pub unrealized_paper_pnl_bid_usd: f64,
    pub net_paper_option_pnl_usd: f64,
    pub paper_wallet_nav_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombinedPortfolioMetrics {
    pub bot_realized_cf_usd: f64,
    pub bot_unrealized_pnl_usd: f64,
    pub bot_only_net_pnl_usd: f64,
    pub paper_option_net_pnl_usd: f64,
    pub combined_net_pnl_usd: f64,
    pub option_value_add_usd: f64,
    pub bot_held_eth: f64,
    pub paper_long_put_eth: f64,
    pub paper_long_call_eth: f64,
    pub paper_short_future_eth: f64,
    pub spot_le_paper_lp_ok: bool,
    pub paper_lp_coverage_pct: f64,
    pub paper_option_delta_eth: f64,
    pub net_effective_delta_eth: f64,
    pub daily_theta_burn_usd: f64,
    pub bot_daily_cf_rate_usd: f64,
    pub theta_to_cf_ratio_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombinedStressPoint {
    pub shock_pct: f64,
    pub shocked_spot_usd: f64,
    pub bot_only_pnl_change_usd: f64,
    pub combined_midlife_pnl_change_usd: f64,
    pub combined_expiry_pnl_change_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperOptionPortfolioSnapshot {
    pub paper_only: bool,
    pub auto_pilot: bool,
    pub last_status_note: String,
    pub bot_pulse: BotOrderLearningPulse,
    pub wallet: PaperWalletSummary,
    pub combined: CombinedPortfolioMetrics,
    pub open_positions: Vec<PaperOpenPositionView>,
    pub closed_positions: Vec<ClosedPaperPosition>,
    pub decision_journal: Vec<PaperDecisionLogEntry>,
    pub diary_entries: Vec<PaperDiaryEntry>,
    pub chat_messages: Vec<PaperChatBubble>,
    pub equity_history: Vec<PaperEquityPoint>,
    pub stress_curve: Vec<CombinedStressPoint>,
    /// Pre-formatted in `HeldOptionsSummary` shape so the OI Skew canvas can render Katherine's Option Skew directly!
    pub paper_skew_positions: HeldOptionsSummary,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WritePaperDiaryInput {
    pub title: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaperConfigUpdateInput {
    pub auto_pilot: Option<bool>,
    pub cf_budget_pct: Option<f64>,
    pub virtual_study_capital_usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualPaperOrderInput {
    pub symbol: String,
    pub quantity_eth: f64,
    pub rationale: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClosePaperPositionInput {
    pub position_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResetPaperPortfolioInput {
    pub confirm: bool,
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
            db_path.parent().map(|p| p.join(ADVISOR_STATE_FILENAME))
        });

        let mut loaded = file_path
            .as_ref()
            .filter(|p| p.is_file())
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<OptionsAdvisorPersistedState>(&raw).ok())
            .unwrap_or_default();
        loaded.schema_version = ADVISOR_SCHEMA_VERSION;
        if loaded.paper_portfolio.cf_budget_pct <= 0.0 {
            loaded.paper_portfolio.cf_budget_pct = 38.0;
        }
        if loaded.paper_portfolio.next_position_seq == 0 {
            loaded.paper_portfolio.next_position_seq = 1;
        }
        if loaded.paper_portfolio.next_diary_seq == 0 {
            loaded.paper_portfolio.next_diary_seq =
                (loaded.paper_portfolio.diary_entries.len() as u64) + 1;
        }
        loaded.paper_portfolio.last_status_note =
            sanitize_no_sim_text(&loaded.paper_portfolio.last_status_note);
        for p in &mut loaded.paper_portfolio.open_positions {
            p.rationale = sanitize_no_sim_text(&p.rationale);
        }
        for c in &mut loaded.paper_portfolio.closed_positions {
            c.lesson_note = sanitize_no_sim_text(&c.lesson_note);
        }
        for j in &mut loaded.paper_portfolio.decision_journal {
            j.note = sanitize_no_sim_text(&j.note);
        }
        for d in &mut loaded.paper_portfolio.diary_entries {
            d.title = sanitize_no_sim_text(&d.title);
            d.body = sanitize_no_sim_text(&d.body);
        }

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
                .map_err(|e| format!("Cannot create advisor state dir: {e}"))?;
        }
        let body = serde_json::to_string_pretty(state)
            .map_err(|e| format!("Cannot serialize advisor state: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, body).map_err(|e| format!("Cannot write advisor state tmp: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Cannot commit advisor state: {e}")
        })?;
        Ok(())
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

    pub fn update_paper_config(&self, input: &PaperConfigUpdateInput) -> Result<(), String> {
        let mut guard = self.inner.lock().expect("advisor store mutex");
        if let Some(ap) = input.auto_pilot {
            guard.paper_portfolio.auto_pilot = ap;
        }
        if let Some(pct) = input.cf_budget_pct {
            if !pct.is_finite() || !(10.0..=100.0).contains(&pct) {
                return Err("cf_budget_pct ต้องอยู่ระหว่าง 10% ถึง 100%".into());
            }
            guard.paper_portfolio.cf_budget_pct = round_dp(pct, 1);
        }
        if let Some(extra) = input.virtual_study_capital_usd {
            if !extra.is_finite() || !(0.0..=50_000.0).contains(&extra) {
                return Err("virtual_study_capital_usd ต้องอยู่ระหว่าง $0 ถึง $50,000".into());
            }
            guard.paper_portfolio.virtual_study_capital_usd = round_dp(extra, 2);
        }
        Self::persist_locked(self.file_path.as_deref(), &guard)
    }

    pub fn reset_paper_portfolio(&self, confirm: bool) -> Result<(), String> {
        if !confirm {
            return Err("กรุณายืนยัน confirm=true ก่อนรีเซ็ตพอร์ต Option".into());
        }
        let mut guard = self.inner.lock().expect("advisor store mutex");
        let keep_auto = guard.paper_portfolio.auto_pilot;
        let keep_pct = guard.paper_portfolio.cf_budget_pct;
        let keep_extra = guard.paper_portfolio.virtual_study_capital_usd;
        guard.paper_portfolio = PaperPortfolioPersistedState {
            auto_pilot: keep_auto,
            cf_budget_pct: keep_pct,
            virtual_study_capital_usd: keep_extra,
            next_position_seq: 1,
            last_auto_trade_ms: 0,
            last_status_note: "รีเซ็ตพอร์ต Option เรียบร้อย พร้อมเริ่มรอบใหม่".into(),
            open_positions: Vec::new(),
            closed_positions: Vec::new(),
            decision_journal: Vec::new(),
            equity_history: Vec::new(),
            diary_entries: Vec::new(),
            next_diary_seq: 1,
            last_diary_ymd: String::new(),
            last_diary_state_code: 0,
        };
        Self::persist_locked(self.file_path.as_deref(), &guard)
    }

    pub fn write_paper_diary_entry(
        &self,
        slots: &[std::sync::Arc<EngineSlot>],
        portfolio: &PortfolioRegistry,
        inv: &BotInventoryAggregate,
        board: Option<&BinanceOptionBoardSnapshot>,
        input: &WritePaperDiaryInput,
    ) -> Result<PaperDiaryEntry, String> {
        let cf_sum = self.summarize_bot_realized_cf(slots, portfolio, 0.38);
        let pulse = inspect_bot_order_learning_pulse(slots, portfolio, inv);
        let spot = board
            .map(|b| b.spot_index_price)
            .filter(|p| *p > 0.0)
            .unwrap_or(inv.current_spot_usd);
        let (state_code, state_short, _, _, _, put_w, call_w, _, _) = classify_inventory_state(inv);

        let mut guard = self.inner.lock().expect("advisor store mutex");
        let mut lp = 0.0;
        let mut lc = 0.0;
        let mut upnl_m = 0.0;
        let mut theta_sum = 0.0;
        for p in &guard.paper_portfolio.open_positions {
            if p.instrument_kind == "OPTION" {
                if p.option_type == "PUT" {
                    lp += p.quantity_eth;
                } else {
                    lc += p.quantity_eth;
                }
                let m = if p.last_mark_usd > 0.0 {
                    p.last_mark_usd
                } else {
                    p.entry_price_usd
                };
                upnl_m += (m - p.entry_price_usd) * p.quantity_eth - p.entry_fee_usd;
                theta_sum += p.quantity_eth * p.last_theta_per_day_usd;
            } else {
                let m = if p.last_mark_usd > 0.0 {
                    p.last_mark_usd
                } else {
                    spot
                };
                upnl_m += (p.entry_price_usd - m) * p.quantity_eth - p.entry_fee_usd;
            }
        }
        let realized_opt: f64 = guard
            .paper_portfolio
            .closed_positions
            .iter()
            .map(|c| c.realized_pnl_usd)
            .sum();
        let comb_net = round_dp(
            cf_sum.total_earned_bot_cf_usd + inv.unrealized_pnl_usd + realized_opt + upnl_m,
            2,
        );
        let avail = Self::available_paper_cash_locked(
            &guard.paper_portfolio,
            cf_sum.total_earned_bot_cf_usd,
        );

        let custom_note = input
            .note
            .as_deref()
            .map(sanitize_no_sim_text)
            .filter(|s| !s.is_empty());
        let custom_title = input
            .title
            .as_deref()
            .map(sanitize_no_sim_text)
            .filter(|s| !s.is_empty());

        let (kind, title, body) = if let Some(note_txt) = custom_note {
            (
                "NOTE".to_string(),
                custom_title.unwrap_or_else(|| {
                    format!("บันทึกเพิ่มเติม · จังหวะ {state_code} ({put_w}P:{call_w}C)")
                }),
                note_txt,
            )
        } else {
            (
                "DAILY".to_string(),
                custom_title.unwrap_or_else(|| format!("บันทึกหน้างาน · จังหวะ {state_code} {state_short}")),
                format!(
                    "วันนี้ {} ถือของ {:.3} ETH ({:.1}% ของงบ 1x · ทุนเฉลี่ย ${:.0} โซนหนัก {}) ที่ Spot ${spot:.0} หนูถือ Put {:.2} ETH คู่กับ Call {:.2} ETH ตามแผน {put_w}P:{call_w}C ค่าเสื่อมเวลาวันละ -${:.2} เทียบ CF บอท +${:.2}/วัน เหลืองบ CF สำรอง ${avail:.2} ค่ะ",
                    pulse.active_models_summary,
                    inv.held_spot_eth,
                    inv.utilization_pct,
                    inv.weighted_avg_cost_usd,
                    pulse.heaviest_hold_zone,
                    lp,
                    lc,
                    theta_sum.abs(),
                    pulse.daily_cf_rate_usd
                ),
            )
        };

        let dseq = guard.paper_portfolio.next_diary_seq.max(1);
        guard.paper_portfolio.next_diary_seq = dseq.saturating_add(1);
        let today = utc_today_ymd();
        let entry = PaperDiaryEntry {
            entry_id: format!("KD-{dseq:04}"),
            date_ymd: today.clone(),
            ts_utc: utc_now_str(),
            kind,
            title,
            body,
            spot_usd: round_dp(spot, 2),
            bot_held_eth: round_dp(inv.held_spot_eth, 3),
            put_eth: round_dp(lp, 2),
            call_eth: round_dp(lc, 2),
            combined_net_pnl_usd: comb_net,
        };
        guard.paper_portfolio.last_diary_ymd = today;
        guard.paper_portfolio.last_diary_state_code = state_code;
        guard.paper_portfolio.diary_entries.insert(0, entry.clone());
        if guard.paper_portfolio.diary_entries.len() > 180 {
            guard.paper_portfolio.diary_entries.truncate(180);
        }
        Self::persist_locked(self.file_path.as_deref(), &guard)?;
        Ok(entry)
    }

    pub fn place_manual_paper_option_order(
        &self,
        slots: &[std::sync::Arc<EngineSlot>],
        portfolio: &PortfolioRegistry,
        inv: &BotInventoryAggregate,
        board: &BinanceOptionBoardSnapshot,
        input: &ManualPaperOrderInput,
    ) -> Result<String, String> {
        let sym = input.symbol.trim().to_ascii_uppercase();
        if !input.quantity_eth.is_finite() || !(0.1..=25.0).contains(&input.quantity_eth) {
            return Err("จำนวนสัญญาต้องอยู่ระหว่าง 0.1 ถึง 25.0 ETH".into());
        }
        let qty = round_dp(input.quantity_eth, 2);
        let parsed = parse_binance_option_symbol(&sym)
            .ok_or_else(|| format!("รูปแบบชื่อสัญญา Option ไม่ถูกต้อง: {sym}"))?;

        let (strike, em_dist, leg) = board
            .rows
            .iter()
            .find_map(|r| {
                let c = r.call.as_ref().filter(|x| x.symbol == sym);
                let p = r.put.as_ref().filter(|x| x.symbol == sym);
                c.or(p).map(|l| (r.strike, r.em_distance, l.clone()))
            })
            .ok_or_else(|| format!("ไม่พบสัญญา {sym} บนกระดานที่เลือก กรุณากดรีเฟรชกระดานก่อน"))?;

        let exec_ask = if leg.ask > 0.0 { leg.ask } else { leg.mid };
        if exec_ask <= 0.0 {
            return Err(format!("สัญญา {sym} ยังไม่มีราคาเสนอขาย (Ask) บนกระดานสด"));
        }
        let spot = board.spot_index_price.max(inv.current_spot_usd);
        let fee = estimate_binance_option_fee_usd(spot, exec_ask, qty);
        let total_cost = round_dp(qty * exec_ask + fee, 2);

        let cf_sum = self.summarize_bot_realized_cf(slots, portfolio, 0.38);
        let mut guard = self.inner.lock().expect("advisor store mutex");
        let avail = Self::available_paper_cash_locked(
            &guard.paper_portfolio,
            cf_sum.total_earned_bot_cf_usd,
        );
        if total_cost > avail + 1e-6 {
            return Err(format!(
                "งบพอร์ต Option ไม่พอ: ต้องใช้ ${total_cost:.2} (Ask ${exec_ask:.2} + Fee ${fee:.2}) แต่งบคงเหลือ ${avail:.2}"
            ));
        }

        let seq = guard.paper_portfolio.next_position_seq;
        guard.paper_portfolio.next_position_seq = seq.saturating_add(1);
        let pid = format!("KP-{seq:04}");
        let now_str = utc_now_str();
        let now_ms = Utc::now().timestamp_millis();
        let opt_type = if parsed.is_call { "CALL" } else { "PUT" };
        let signed_em = if parsed.is_call { em_dist } else { -em_dist };
        let note = input
            .rationale
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map_or_else(
                || {
                    format!(
                        "เปิดสัญญาที่ราคา Ask จริง ${exec_ask:.2} ({signed_em:+.2} EM · IV {:.1}%)",
                        leg.mark_iv_pct
                    )
                },
                str::to_string,
            );

        guard
            .paper_portfolio
            .open_positions
            .push(PaperOptionPosition {
                position_id: pid.clone(),
                instrument_kind: "OPTION".into(),
                symbol: sym.clone(),
                underlying: board.underlying.clone(),
                expiry_code: parsed.expiry_code,
                option_type: opt_type.into(),
                side: "LONG".into(),
                strike,
                quantity_eth: qty,
                opened_utc: now_str.clone(),
                opened_ms: now_ms,
                source: "MANUAL_LAB".into(),
                entry_spot_usd: spot,
                entry_bot_held_eth: inv.held_spot_eth,
                entry_state_code: classify_inventory_state(inv).0,
                entry_price_usd: exec_ask,
                entry_fee_usd: fee,
                entry_iv_pct: leg.mark_iv_pct,
                entry_em_signed: signed_em,
                linked_call_position_id: None,
                rationale: note.clone(),
                last_bid_usd: leg.bid,
                last_ask_usd: exec_ask,
                last_mark_usd: if leg.mark_price > 0.0 {
                    leg.mark_price
                } else {
                    leg.mid
                },
                last_iv_pct: leg.mark_iv_pct,
                last_delta: leg.delta,
                last_theta_per_day_usd: leg.theta,
                dte_days: board.selected_dte_days,
            });

        let avail_after = round_dp((avail - total_cost).max(0.0), 2);
        Self::push_journal_locked(
            &mut guard.paper_portfolio,
            PaperDecisionLogEntry {
                ts_utc: now_str,
                action: format!("MANUAL_BUY_{opt_type}"),
                symbol: sym,
                quantity_eth: qty,
                exec_price_usd: exec_ask,
                fee_usd: fee,
                bot_held_eth: inv.held_spot_eth,
                available_budget_after_usd: avail_after,
                note,
            },
        );
        guard.paper_portfolio.last_status_note =
            format!("เปิดสัญญา {pid} สำเร็จ (Ask ${exec_ask:.2} + Fee ${fee:.2})");
        Self::persist_locked(self.file_path.as_deref(), &guard)?;
        Ok(pid)
    }

    pub fn close_paper_position(
        &self,
        slots: &[std::sync::Arc<EngineSlot>],
        portfolio: &PortfolioRegistry,
        inv: &BotInventoryAggregate,
        board: Option<&BinanceOptionBoardSnapshot>,
        position_id: &str,
    ) -> Result<ClosedPaperPosition, String> {
        let target_id = position_id.trim();
        if target_id.is_empty() {
            return Err("กรุณาระบุ position_id".into());
        }
        let cf_sum = self.summarize_bot_realized_cf(slots, portfolio, 0.38);
        let mut guard = self.inner.lock().expect("advisor store mutex");
        let idx = guard
            .paper_portfolio
            .open_positions
            .iter()
            .position(|p| p.position_id == target_id)
            .ok_or_else(|| format!("ไม่พบสัญญารหัส {target_id} ที่เปิดอยู่"))?;

        let mut pos = guard.paper_portfolio.open_positions.remove(idx);
        if let Some(b) = board {
            Self::refresh_single_position_quote(&mut pos, b);
        }
        let spot = board
            .map(|b| b.spot_index_price)
            .filter(|p| *p > 0.0)
            .unwrap_or(inv.current_spot_usd.max(pos.entry_spot_usd));

        let (exit_px, exit_fee, realized_pnl) = if pos.instrument_kind == "DATED_FUTURE_LOCK" {
            let buyback_ask = if pos.last_ask_usd > 0.0 {
                pos.last_ask_usd
            } else if pos.last_mark_usd > 0.0 {
                pos.last_mark_usd
            } else {
                spot
            };
            let ef = estimate_dated_future_fee_usd(buyback_ask, pos.quantity_eth);
            let pnl =
                (pos.entry_price_usd - buyback_ask) * pos.quantity_eth - pos.entry_fee_usd - ef;
            (buyback_ask, ef, round_dp(pnl, 2))
        } else {
            let sell_bid = if pos.last_bid_usd > 0.0 {
                pos.last_bid_usd
            } else {
                (pos.last_mark_usd * 0.96).max(0.0)
            };
            let ef = estimate_binance_option_fee_usd(spot, sell_bid, pos.quantity_eth);
            let pnl = (sell_bid - pos.entry_price_usd) * pos.quantity_eth - pos.entry_fee_usd - ef;
            (sell_bid, ef, round_dp(pnl, 2))
        };

        let now_str = utc_now_str();
        let lesson = if realized_pnl >= 0.0 {
            format!(
                "ปิดทำกำไรที่ราคาตลาดสด ${exit_px:.2} รับสุทธิ +${realized_pnl:.2} กลับเข้าคลังงบ Option"
            )
        } else {
            format!(
                "ปิดสัญญาที่ราคา Bid สด ${exit_px:.2} ขาดทุนสุทธิ -${:.2} (หักส่วนต่าง Bid/Ask และค่าธรรมเนียมแล้ว)",
                realized_pnl.abs()
            )
        };
        let closed = ClosedPaperPosition {
            position_id: pos.position_id.clone(),
            instrument_kind: pos.instrument_kind.clone(),
            symbol: pos.symbol.clone(),
            expiry_code: pos.expiry_code.clone(),
            option_type: pos.option_type.clone(),
            side: pos.side.clone(),
            strike: pos.strike,
            quantity_eth: pos.quantity_eth,
            source: pos.source.clone(),
            opened_utc: pos.opened_utc,
            closed_utc: now_str.clone(),
            close_reason: "MANUAL_CLOSE".into(),
            entry_price_usd: pos.entry_price_usd,
            exit_price_usd: round_dp(exit_px, 2),
            total_fees_usd: round_dp(pos.entry_fee_usd + exit_fee, 4),
            realized_pnl_usd: realized_pnl,
            lesson_note: lesson.clone(),
        };
        guard
            .paper_portfolio
            .closed_positions
            .insert(0, closed.clone());
        if guard.paper_portfolio.closed_positions.len() > 300 {
            guard.paper_portfolio.closed_positions.truncate(300);
        }

        // If a Long Call was closed, also close any excess linked Short Dated Future locks so naked short future is impossible
        if pos.instrument_kind == "OPTION" && pos.option_type == "CALL" {
            let rem_lc: f64 = guard
                .paper_portfolio
                .open_positions
                .iter()
                .filter(|x| x.instrument_kind == "OPTION" && x.option_type == "CALL")
                .map(|x| x.quantity_eth)
                .sum();
            let cur_sf: f64 = guard
                .paper_portfolio
                .open_positions
                .iter()
                .filter(|x| x.instrument_kind == "DATED_FUTURE_LOCK")
                .map(|x| x.quantity_eth)
                .sum();
            if cur_sf > rem_lc + 1e-6 {
                let mut excess = cur_sf - rem_lc;
                let mut i = 0;
                while i < guard.paper_portfolio.open_positions.len() && excess > 1e-6 {
                    if guard.paper_portfolio.open_positions[i].instrument_kind
                        == "DATED_FUTURE_LOCK"
                    {
                        let p_sf = guard.paper_portfolio.open_positions.remove(i);
                        excess -= p_sf.quantity_eth;
                        let px_ask = if p_sf.last_ask_usd > 0.0 {
                            p_sf.last_ask_usd
                        } else {
                            spot
                        };
                        let ef2 = estimate_dated_future_fee_usd(px_ask, p_sf.quantity_eth);
                        let pnl2 = round_dp(
                            (p_sf.entry_price_usd - px_ask) * p_sf.quantity_eth
                                - p_sf.entry_fee_usd
                                - ef2,
                            2,
                        );
                        guard.paper_portfolio.closed_positions.insert(
                            0,
                            ClosedPaperPosition {
                                position_id: p_sf.position_id,
                                instrument_kind: p_sf.instrument_kind,
                                symbol: p_sf.symbol,
                                expiry_code: p_sf.expiry_code,
                                option_type: p_sf.option_type,
                                side: p_sf.side,
                                strike: 0.0,
                                quantity_eth: p_sf.quantity_eth,
                                source: p_sf.source,
                                opened_utc: p_sf.opened_utc,
                                closed_utc: now_str.clone(),
                                close_reason: "AUTO_UNWIND_WITH_CALL".into(),
                                entry_price_usd: p_sf.entry_price_usd,
                                exit_price_usd: round_dp(px_ask, 2),
                                total_fees_usd: round_dp(p_sf.entry_fee_usd + ef2, 4),
                                realized_pnl_usd: pnl2,
                                lesson_note:
                                    "ปลด Short Dated Future อัตโนมัติเมื่อปิด Long Call เพื่อรักษากฎห้ามมี Future เกิน Option"
                                        .into(),
                            },
                        );
                    } else {
                        i += 1;
                    }
                }
            }
        }

        let avail_after = Self::available_paper_cash_locked(
            &guard.paper_portfolio,
            cf_sum.total_earned_bot_cf_usd,
        );
        Self::push_journal_locked(
            &mut guard.paper_portfolio,
            PaperDecisionLogEntry {
                ts_utc: now_str,
                action: "MANUAL_CLOSE".into(),
                symbol: closed.symbol.clone(),
                quantity_eth: closed.quantity_eth,
                exec_price_usd: closed.exit_price_usd,
                fee_usd: exit_fee,
                bot_held_eth: inv.held_spot_eth,
                available_budget_after_usd: avail_after,
                note: lesson,
            },
        );
        guard.paper_portfolio.last_status_note = format!(
            "ปิดสัญญา {} เรียบร้อย (P/L สุทธิ {:+.2} USD)",
            closed.position_id, closed.realized_pnl_usd
        );
        Self::persist_locked(self.file_path.as_deref(), &guard)?;
        Ok(closed)
    }

    fn available_paper_cash_locked(
        paper: &PaperPortfolioPersistedState,
        bot_total_cf_usd: f64,
    ) -> f64 {
        let cf_allow = round_dp((paper.cf_budget_pct / 100.0) * bot_total_cf_usd.max(0.0), 2);
        let total_cap = cf_allow + paper.virtual_study_capital_usd.max(0.0);
        let realized_opt: f64 = paper
            .closed_positions
            .iter()
            .map(|c| c.realized_pnl_usd)
            .sum();
        let open_cost: f64 = paper
            .open_positions
            .iter()
            .filter(|p| p.instrument_kind == "OPTION")
            .map(|p| p.entry_price_usd * p.quantity_eth + p.entry_fee_usd)
            .sum();
        round_dp((total_cap + realized_opt - open_cost).max(0.0), 2)
    }

    fn push_journal_locked(paper: &mut PaperPortfolioPersistedState, entry: PaperDecisionLogEntry) {
        paper.decision_journal.insert(0, entry);
        if paper.decision_journal.len() > 120 {
            paper.decision_journal.truncate(120);
        }
    }

    fn refresh_single_position_quote(
        pos: &mut PaperOptionPosition,
        board: &BinanceOptionBoardSnapshot,
    ) {
        if pos.instrument_kind == "DATED_FUTURE_LOCK" {
            if let Some(df) = board
                .all_dated_futures
                .iter()
                .find(|d| d.symbol == pos.symbol)
                .or(board
                    .dated_future
                    .as_ref()
                    .filter(|d| d.symbol == pos.symbol))
            {
                if df.bid > 0.0 {
                    pos.last_bid_usd = df.bid;
                }
                if df.ask > 0.0 {
                    pos.last_ask_usd = df.ask;
                }
                if df.mid > 0.0 {
                    pos.last_mark_usd = df.mid;
                }
            }
            return;
        }

        if pos.expiry_code == board.selected_expiry {
            pos.dte_days = board.selected_dte_days;
        }
        for row in &board.rows {
            let leg_opt = if pos.option_type == "CALL" {
                row.call.as_ref().filter(|c| c.symbol == pos.symbol)
            } else {
                row.put.as_ref().filter(|p| p.symbol == pos.symbol)
            };
            if let Some(leg) = leg_opt {
                pos.last_bid_usd = leg.bid;
                pos.last_ask_usd = leg.ask;
                pos.last_mark_usd = if leg.mark_price > 0.0 {
                    leg.mark_price
                } else {
                    leg.mid
                };
                if leg.mark_iv_pct > 0.0 {
                    pos.last_iv_pct = leg.mark_iv_pct;
                }
                pos.last_delta = leg.delta;
                pos.last_theta_per_day_usd = leg.theta;
                break;
            }
        }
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

    /// Read-only summary of realized bot cashflow across active + archived USD-M ETH sleeves.
    #[must_use]
    pub fn summarize_bot_realized_cf(
        &self,
        slots: &[std::sync::Arc<EngineSlot>],
        portfolio: &PortfolioRegistry,
        spend_frac: f64,
    ) -> BotRealizedCfSummary {
        let cur_ym = current_month_ym();
        let mut total_earned = 0.0;
        let mut cur_month_earned = 0.0;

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
                total_earned += lot.realized_pnl_usd;
                let ym = extract_month_ym(&lot.updated_utc)
                    .or_else(|| extract_month_ym(&lot.created_utc))
                    .unwrap_or_else(|| cur_ym.clone());
                if ym == cur_ym {
                    cur_month_earned += lot.realized_pnl_usd;
                }
            }
        }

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
                                total_earned += lot.realized_pnl_usd;
                                let ym = extract_month_ym(&lot.updated_utc)
                                    .or_else(|| extract_month_ym(&lot.created_utc))
                                    .unwrap_or_else(|| cur_ym.clone());
                                if ym == cur_ym {
                                    cur_month_earned += lot.realized_pnl_usd;
                                }
                            }
                        }
                    }
                }
            }
        }

        let clean_total = round_dp(total_earned.max(0.0), 2);
        let q_budget = round_dp((spend_frac * clean_total).min(900.0), 2);

        BotRealizedCfSummary {
            current_month_ym: cur_ym,
            current_month_earned_cf_usd: round_dp(cur_month_earned, 2),
            total_earned_bot_cf_usd: clean_total,
            recommended_budget_pct: round_dp(spend_frac * 100.0, 0),
            recommended_quarter_budget_usd: q_budget,
        }
    }

    /// Evaluate, mark-to-market, and (when `auto_pilot` is ON and viewing 3M Quarterly ETH)
    /// execute realistic live-Ask/Bid Paper Option & Short Dated Future Ratchet decisions.
    pub fn evaluate_paper_portfolio_cycle(
        &self,
        slots: &[std::sync::Arc<EngineSlot>],
        portfolio: &PortfolioRegistry,
        inv: &BotInventoryAggregate,
        board: Option<&BinanceOptionBoardSnapshot>,
        allow_auto_execution: bool,
    ) -> PaperOptionPortfolioSnapshot {
        let pulse = inspect_bot_order_learning_pulse(slots, portfolio, inv);
        let cf_raw = self.summarize_bot_realized_cf(slots, portfolio, 0.38);
        let bot_total_cf = cf_raw.total_earned_bot_cf_usd;
        let spot = board
            .map(|b| b.spot_index_price)
            .filter(|p| *p > 0.0)
            .unwrap_or(inv.current_spot_usd);

        let mut guard = self.inner.lock().expect("advisor store mutex");
        let mut dirty = false;
        let now_str = utc_now_str();
        let now_ms = Utc::now().timestamp_millis();
        let today_ymd = utc_today_ymd();

        // 1. Refresh quotes on all open paper positions from live board
        if let Some(b) = board {
            for pos in &mut guard.paper_portfolio.open_positions {
                Self::refresh_single_position_quote(pos, b);
            }
        }

        // 2. Settle any expired paper positions at exact intrinsic value
        if spot > 0.0 {
            let mut idx = 0;
            while idx < guard.paper_portfolio.open_positions.len() {
                let expired = !guard.paper_portfolio.open_positions[idx]
                    .expiry_code
                    .is_empty()
                    && guard.paper_portfolio.open_positions[idx].expiry_code < today_ymd;
                if expired {
                    let pos = guard.paper_portfolio.open_positions.remove(idx);
                    let settle_px = if pos.instrument_kind == "DATED_FUTURE_LOCK" {
                        spot
                    } else if pos.option_type == "CALL" {
                        (spot - pos.strike).max(0.0)
                    } else {
                        (pos.strike - spot).max(0.0)
                    };
                    let pnl = if pos.instrument_kind == "DATED_FUTURE_LOCK" {
                        round_dp(
                            (pos.entry_price_usd - settle_px) * pos.quantity_eth
                                - pos.entry_fee_usd,
                            2,
                        )
                    } else {
                        round_dp(
                            (settle_px - pos.entry_price_usd) * pos.quantity_eth
                                - pos.entry_fee_usd,
                            2,
                        )
                    };
                    let note = format!(
                        "หมดอายุซีรีส์ {} ชำระราคาตาม Intrinsic ที่ Spot ${spot:.2} (มูลค่าชำระ ${settle_px:.2} · P/L สุทธิ {pnl:+.2} USD)",
                        pos.expiry_code
                    );
                    guard.paper_portfolio.closed_positions.insert(
                        0,
                        ClosedPaperPosition {
                            position_id: pos.position_id,
                            instrument_kind: pos.instrument_kind,
                            symbol: pos.symbol.clone(),
                            expiry_code: pos.expiry_code,
                            option_type: pos.option_type,
                            side: pos.side,
                            strike: pos.strike,
                            quantity_eth: pos.quantity_eth,
                            source: pos.source,
                            opened_utc: pos.opened_utc,
                            closed_utc: now_str.clone(),
                            close_reason: "EXPIRY_SETTLED".into(),
                            entry_price_usd: pos.entry_price_usd,
                            exit_price_usd: round_dp(settle_px, 2),
                            total_fees_usd: pos.entry_fee_usd,
                            realized_pnl_usd: pnl,
                            lesson_note: note.clone(),
                        },
                    );
                    let avail_after =
                        Self::available_paper_cash_locked(&guard.paper_portfolio, bot_total_cf);
                    Self::push_journal_locked(
                        &mut guard.paper_portfolio,
                        PaperDecisionLogEntry {
                            ts_utc: now_str.clone(),
                            action: "SETTLE_EXPIRY".into(),
                            symbol: pos.symbol,
                            quantity_eth: pos.quantity_eth,
                            exec_price_usd: round_dp(settle_px, 2),
                            fee_usd: 0.0,
                            bot_held_eth: inv.held_spot_eth,
                            available_budget_after_usd: avail_after,
                            note,
                        },
                    );
                    dirty = true;
                } else {
                    idx += 1;
                }
            }
        }

        // 3. Autonomous Katherine Paper Execution (when auto_pilot == true & viewing ETH 3M Quarterly board)
        if allow_auto_execution && guard.paper_portfolio.auto_pilot {
            if let Some(b) = board.filter(|x| x.underlying == "ETH" && x.selected_is_quarterly) {
                let atm_iv = b
                    .rows
                    .iter()
                    .find(|r| r.is_atm)
                    .and_then(|r| r.put.as_ref().or(r.call.as_ref()))
                    .map_or(45.0, |l| l.mark_iv_pct);
                let em_target_mult = if atm_iv <= 68.0 { 1.05 } else { 1.25 };
                let (state_code, state_short, _, _, _, put_w, call_w, _, _) =
                    classify_inventory_state(inv);

                // 3A. Check 2-Tranche Short Dated Future Ratchet on any active Paper Long Call
                if let Some(df) = b.dated_future.as_ref().filter(|d| d.bid > 0.0) {
                    let open_calls: Vec<(String, String, f64, f64, f64)> = guard
                        .paper_portfolio
                        .open_positions
                        .iter()
                        .filter(|p| {
                            p.instrument_kind == "OPTION"
                                && p.option_type == "CALL"
                                && p.quantity_eth >= 0.20
                        })
                        .map(|p| {
                            (
                                p.position_id.clone(),
                                p.symbol.clone(),
                                p.strike,
                                p.quantity_eth,
                                p.entry_price_usd * p.quantity_eth + p.entry_fee_usd,
                            )
                        })
                        .collect();

                    for (call_pid, call_sym, call_k, call_q, call_cost) in open_calls {
                        let locked_q: f64 = guard
                            .paper_portfolio
                            .open_positions
                            .iter()
                            .filter(|p| {
                                p.instrument_kind == "DATED_FUTURE_LOCK"
                                    && p.linked_call_position_id.as_deref()
                                        == Some(call_pid.as_str())
                            })
                            .map(|p| p.quantity_eth)
                            .sum();
                        let q1_target = round_dp(0.40 * call_q, 2);
                        let f_be1 = call_k + call_cost / q1_target.max(0.05);
                        if locked_q + 0.05 < q1_target && df.bid >= f_be1 {
                            let lock_add =
                                round_dp((q1_target - locked_q).min(call_q - locked_q), 2);
                            if lock_add >= 0.05 {
                                let seq = guard.paper_portfolio.next_position_seq;
                                guard.paper_portfolio.next_position_seq = seq.saturating_add(1);
                                let pid = format!("KP-{seq:04}");
                                let fee = estimate_dated_future_fee_usd(df.bid, lock_add);
                                let note = format!(
                                    "สับไกล็อก Short {} จำนวน {lock_add:.2} ETH ที่ Bid ${:.2} (ทะลุจุดคืนค่าตั๋ว ${f_be1:.0} ของ {call_sym}) → แปลงเป็น Synthetic Put ฟรี",
                                    df.symbol, df.bid
                                );
                                guard
                                    .paper_portfolio
                                    .open_positions
                                    .push(PaperOptionPosition {
                                        position_id: pid,
                                        instrument_kind: "DATED_FUTURE_LOCK".into(),
                                        symbol: df.symbol.clone(),
                                        underlying: "ETH".into(),
                                        expiry_code: df.expiry_code.clone(),
                                        option_type: "FUTURE_SHORT".into(),
                                        side: "SHORT".into(),
                                        strike: 0.0,
                                        quantity_eth: lock_add,
                                        opened_utc: now_str.clone(),
                                        opened_ms: now_ms,
                                        source: "KATHERINE_AUTO".into(),
                                        entry_spot_usd: spot,
                                        entry_bot_held_eth: inv.held_spot_eth,
                                        entry_state_code: state_code,
                                        entry_price_usd: df.bid,
                                        entry_fee_usd: fee,
                                        entry_iv_pct: atm_iv,
                                        entry_em_signed: 0.0,
                                        linked_call_position_id: Some(call_pid),
                                        rationale: note.clone(),
                                        last_bid_usd: df.bid,
                                        last_ask_usd: df.ask,
                                        last_mark_usd: df.mid,
                                        last_iv_pct: 0.0,
                                        last_delta: -1.0,
                                        last_theta_per_day_usd: 0.0,
                                        dte_days: b.selected_dte_days,
                                    });
                                let avail_after = Self::available_paper_cash_locked(
                                    &guard.paper_portfolio,
                                    bot_total_cf,
                                );
                                Self::push_journal_locked(
                                    &mut guard.paper_portfolio,
                                    PaperDecisionLogEntry {
                                        ts_utc: now_str.clone(),
                                        action: "AUTO_LOCK_SHORT_FUTURE".into(),
                                        symbol: df.symbol.clone(),
                                        quantity_eth: lock_add,
                                        exec_price_usd: df.bid,
                                        fee_usd: fee,
                                        bot_held_eth: inv.held_spot_eth,
                                        available_budget_after_usd: avail_after,
                                        note: note.clone(),
                                    },
                                );
                                guard.paper_portfolio.last_status_note = note;
                                dirty = true;
                            }
                        }
                    }
                }

                // 3B. Priority 1: Enforce Bot Held Spot <= Active Paper Long Put Floor
                let cur_paper_lp: f64 = guard
                    .paper_portfolio
                    .open_positions
                    .iter()
                    .filter(|p| p.instrument_kind == "OPTION" && p.option_type == "PUT")
                    .map(|p| p.quantity_eth)
                    .sum();
                let cur_paper_lc: f64 = guard
                    .paper_portfolio
                    .open_positions
                    .iter()
                    .filter(|p| p.instrument_kind == "OPTION" && p.option_type == "CALL")
                    .map(|p| p.quantity_eth)
                    .sum();

                let floor_lp_target = if inv.held_spot_eth > 0.02 {
                    ceil_step_1dp(inv.held_spot_eth.max(0.10))
                } else {
                    0.20
                };

                let mut avail_cash =
                    Self::available_paper_cash_locked(&guard.paper_portfolio, bot_total_cf);

                if cur_paper_lp + 0.05 < floor_lp_target {
                    let gap_lp = round_dp(floor_lp_target - cur_paper_lp, 1);
                    if let Some((kp, signed_em_p, leg_p)) =
                        pick_best_wing_strike(b, false, em_target_mult)
                    {
                        let ask_p = if leg_p.ask > 0.0 {
                            leg_p.ask
                        } else {
                            leg_p.mid
                        };
                        if ask_p > 0.5 {
                            let unit_fee = estimate_binance_option_fee_usd(spot, ask_p, 1.0);
                            let unit_total = ask_p + unit_fee;
                            let max_afford = floor_step_1dp(avail_cash / unit_total.max(1.0));
                            let buy_q = round_dp(gap_lp.min(max_afford), 1);
                            if buy_q >= 0.10 {
                                let fee = estimate_binance_option_fee_usd(spot, ask_p, buy_q);
                                let total_cost = round_dp(buy_q * ask_p + fee, 2);
                                let seq = guard.paper_portfolio.next_position_seq;
                                guard.paper_portfolio.next_position_seq = seq.saturating_add(1);
                                let pid = format!("KP-{seq:04}");
                                let note = format!(
                                    "จังหวะ {state_code} ({state_short}): บอทถือของ {:.3} ETH (ทุนเฉลี่ย ${:.0}) → เปิด Put คลุมพื้น 1:1 จำนวน {buy_q:.1} ETH ที่ Ask ${ask_p:.2} ({signed_em_p:+.2} EM · IV {:.1}% · Fee ${fee:.2})",
                                    inv.held_spot_eth, inv.weighted_avg_cost_usd, leg_p.mark_iv_pct
                                );
                                guard
                                    .paper_portfolio
                                    .open_positions
                                    .push(PaperOptionPosition {
                                        position_id: pid,
                                        instrument_kind: "OPTION".into(),
                                        symbol: leg_p.symbol.clone(),
                                        underlying: "ETH".into(),
                                        expiry_code: b.selected_expiry.clone(),
                                        option_type: "PUT".into(),
                                        side: "LONG".into(),
                                        strike: kp,
                                        quantity_eth: buy_q,
                                        opened_utc: now_str.clone(),
                                        opened_ms: now_ms,
                                        source: "KATHERINE_AUTO".into(),
                                        entry_spot_usd: spot,
                                        entry_bot_held_eth: inv.held_spot_eth,
                                        entry_state_code: state_code,
                                        entry_price_usd: ask_p,
                                        entry_fee_usd: fee,
                                        entry_iv_pct: leg_p.mark_iv_pct,
                                        entry_em_signed: signed_em_p,
                                        linked_call_position_id: None,
                                        rationale: note.clone(),
                                        last_bid_usd: leg_p.bid,
                                        last_ask_usd: ask_p,
                                        last_mark_usd: if leg_p.mark_price > 0.0 {
                                            leg_p.mark_price
                                        } else {
                                            leg_p.mid
                                        },
                                        last_iv_pct: leg_p.mark_iv_pct,
                                        last_delta: leg_p.delta,
                                        last_theta_per_day_usd: leg_p.theta,
                                        dte_days: b.selected_dte_days,
                                    });
                                avail_cash = round_dp((avail_cash - total_cost).max(0.0), 2);
                                guard.paper_portfolio.last_auto_trade_ms = now_ms;
                                guard.paper_portfolio.last_status_note = note.clone();
                                Self::push_journal_locked(
                                    &mut guard.paper_portfolio,
                                    PaperDecisionLogEntry {
                                        ts_utc: now_str.clone(),
                                        action: "AUTO_BUY_PUT".into(),
                                        symbol: leg_p.symbol,
                                        quantity_eth: buy_q,
                                        exec_price_usd: ask_p,
                                        fee_usd: fee,
                                        bot_held_eth: inv.held_spot_eth,
                                        available_budget_after_usd: avail_cash,
                                        note,
                                    },
                                );
                                dirty = true;
                            } else if guard.paper_portfolio.last_status_note.is_empty() {
                                guard.paper_portfolio.last_status_note = format!(
                                    "รอกำไร CF บอทสะสมเพิ่ม: เกราะ Put ขาดอีก {gap_lp:.1} ETH แต่งบ CF ว่างเหลือ ${avail_cash:.2} (ตั๋ว 0.1 ETH ใช้ ~${:.2})",
                                    0.1 * unit_total
                                );
                            }
                        }
                    }
                }

                // 3C. Priority 2: State-Ratio Call Wing (States 2/3/4 when call_w > 0, cooldown elapsed, crypto ETH IV <= 85%)
                let cooldown_ok = guard.paper_portfolio.last_auto_trade_ms == 0
                    || (now_ms - guard.paper_portfolio.last_auto_trade_ms)
                        >= AUTO_TRADE_COOLDOWN_MS
                    || cur_paper_lc < 0.05;
                if call_w > 0 && cooldown_ok && atm_iv <= 85.0 && avail_cash >= 8.0 {
                    let ratio_c = f64::from(call_w) / f64::from(put_w.max(1));
                    let target_lc = round_dp((floor_lp_target * ratio_c).clamp(0.10, 2.50), 1);
                    if cur_paper_lc + 0.09 < target_lc {
                        if let Some((kc, signed_em_c, leg_c)) =
                            pick_best_wing_strike(b, true, em_target_mult)
                        {
                            let ask_c = if leg_c.ask > 0.0 {
                                leg_c.ask
                            } else {
                                leg_c.mid
                            };
                            if ask_c > 0.5 {
                                let unit_fee = estimate_binance_option_fee_usd(spot, ask_c, 1.0);
                                let unit_total = ask_c + unit_fee;
                                let deploy_cap = 0.75 * avail_cash;
                                let max_afford = floor_step_1dp(deploy_cap / unit_total.max(1.0));
                                let gap_lc = round_dp(target_lc - cur_paper_lc, 1);
                                let buy_qc = round_dp(gap_lc.min(max_afford), 1);
                                if buy_qc >= 0.10 {
                                    let fee = estimate_binance_option_fee_usd(spot, ask_c, buy_qc);
                                    let total_cost = round_dp(buy_qc * ask_c + fee, 2);
                                    let seq = guard.paper_portfolio.next_position_seq;
                                    guard.paper_portfolio.next_position_seq = seq.saturating_add(1);
                                    let pid = format!("KP-{seq:04}");
                                    let note = format!(
                                        "จังหวะ {state_code} ({state_short} · {put_w}P:{call_w}C): เติมขาขึ้น Call {buy_qc:.1} ETH ที่ Ask ${ask_c:.2} ({signed_em_c:+.2} EM · IV {:.1}%) เกาะเทรนด์และรอล็อก Short Future",
                                        leg_c.mark_iv_pct
                                    );
                                    guard.paper_portfolio.open_positions.push(
                                        PaperOptionPosition {
                                            position_id: pid,
                                            instrument_kind: "OPTION".into(),
                                            symbol: leg_c.symbol.clone(),
                                            underlying: "ETH".into(),
                                            expiry_code: b.selected_expiry.clone(),
                                            option_type: "CALL".into(),
                                            side: "LONG".into(),
                                            strike: kc,
                                            quantity_eth: buy_qc,
                                            opened_utc: now_str.clone(),
                                            opened_ms: now_ms,
                                            source: "KATHERINE_AUTO".into(),
                                            entry_spot_usd: spot,
                                            entry_bot_held_eth: inv.held_spot_eth,
                                            entry_state_code: state_code,
                                            entry_price_usd: ask_c,
                                            entry_fee_usd: fee,
                                            entry_iv_pct: leg_c.mark_iv_pct,
                                            entry_em_signed: signed_em_c,
                                            linked_call_position_id: None,
                                            rationale: note.clone(),
                                            last_bid_usd: leg_c.bid,
                                            last_ask_usd: ask_c,
                                            last_mark_usd: if leg_c.mark_price > 0.0 {
                                                leg_c.mark_price
                                            } else {
                                                leg_c.mid
                                            },
                                            last_iv_pct: leg_c.mark_iv_pct,
                                            last_delta: leg_c.delta,
                                            last_theta_per_day_usd: leg_c.theta,
                                            dte_days: b.selected_dte_days,
                                        },
                                    );
                                    avail_cash = round_dp((avail_cash - total_cost).max(0.0), 2);
                                    guard.paper_portfolio.last_auto_trade_ms = now_ms;
                                    guard.paper_portfolio.last_status_note = note.clone();
                                    Self::push_journal_locked(
                                        &mut guard.paper_portfolio,
                                        PaperDecisionLogEntry {
                                            ts_utc: now_str.clone(),
                                            action: "AUTO_BUY_CALL".into(),
                                            symbol: leg_c.symbol,
                                            quantity_eth: buy_qc,
                                            exec_price_usd: ask_c,
                                            fee_usd: fee,
                                            bot_held_eth: inv.held_spot_eth,
                                            available_budget_after_usd: avail_cash,
                                            note,
                                        },
                                    );
                                    dirty = true;
                                }
                            }
                        }
                    }
                }

                if !dirty && guard.paper_portfolio.last_status_note.is_empty() {
                    guard.paper_portfolio.last_status_note = format!(
                        "จังหวะ {state_code} ({state_short}): คลุมพื้น Put {:.2} ETH ต่อของบอท {:.3} ETH ครบแล้ว · งบ CF สำรอง ${avail_cash:.2}",
                        cur_paper_lp, inv.held_spot_eth
                    );
                }
            }
        }

        // 4. Build live MTM views, wallet summary, combined metrics, stress curve & equity history point
        let mut open_views = Vec::with_capacity(guard.paper_portfolio.open_positions.len());
        let mut open_committed = 0.0;
        let mut open_mark_val = 0.0;
        let mut upnl_mark_sum = 0.0;
        let mut upnl_bid_sum = 0.0;
        let mut paper_lp_eth = 0.0;
        let mut paper_lc_eth = 0.0;
        let mut paper_sf_eth = 0.0;
        let mut opt_delta_eth = 0.0;
        let mut daily_theta = 0.0;
        let mut skew_positions = Vec::new();

        for p in &guard.paper_portfolio.open_positions {
            let entry_cost = round_dp(p.entry_price_usd * p.quantity_eth + p.entry_fee_usd, 2);
            let (mark_val, liq_val, upnl_m, upnl_b, delta_pos, theta_pos) = if p.instrument_kind
                == "DATED_FUTURE_LOCK"
            {
                let cur_m = if p.last_mark_usd > 0.0 {
                    p.last_mark_usd
                } else {
                    spot
                };
                let cur_ask = if p.last_ask_usd > 0.0 {
                    p.last_ask_usd
                } else {
                    cur_m
                };
                let est_exit_fee = estimate_dated_future_fee_usd(cur_ask, p.quantity_eth);
                let um = (p.entry_price_usd - cur_m) * p.quantity_eth - p.entry_fee_usd;
                let ub =
                    (p.entry_price_usd - cur_ask) * p.quantity_eth - p.entry_fee_usd - est_exit_fee;
                paper_sf_eth += p.quantity_eth;
                (0.0, 0.0, um, ub, -p.quantity_eth, 0.0)
            } else {
                open_committed += entry_cost;
                let cur_m = if p.last_mark_usd > 0.0 {
                    p.last_mark_usd
                } else {
                    p.entry_price_usd
                };
                let cur_b = if p.last_bid_usd > 0.0 {
                    p.last_bid_usd
                } else {
                    (cur_m * 0.96).max(0.0)
                };
                let est_exit_fee = estimate_binance_option_fee_usd(spot, cur_b, p.quantity_eth);
                let mv = p.quantity_eth * cur_m;
                let lv = (p.quantity_eth * cur_b - est_exit_fee).max(0.0);
                let um = (cur_m - p.entry_price_usd) * p.quantity_eth - p.entry_fee_usd;
                let ub =
                    (cur_b - p.entry_price_usd) * p.quantity_eth - p.entry_fee_usd - est_exit_fee;
                if p.option_type == "PUT" {
                    paper_lp_eth += p.quantity_eth;
                } else {
                    paper_lc_eth += p.quantity_eth;
                }
                let d_eth = p.quantity_eth * p.last_delta;
                let th_usd = p.quantity_eth * p.last_theta_per_day_usd;
                open_mark_val += mv;
                opt_delta_eth += d_eth;
                daily_theta += th_usd;

                skew_positions.push(exchange_binance::options_board::HeldOptionPosition {
                    symbol: p.symbol.clone(),
                    underlying: p.underlying.clone(),
                    expiry_code: p.expiry_code.clone(),
                    is_quarterly: true,
                    strike: p.strike,
                    option_type: p.option_type.clone(),
                    side: "LONG".into(),
                    quantity: round_dp(p.quantity_eth, 4),
                    signed_qty: round_dp(p.quantity_eth, 4),
                    entry_price: round_dp(p.entry_price_usd, 2),
                    mark_price: round_dp(cur_m, 2),
                    mark_value_usd: round_dp(mv, 2),
                    unrealized_pnl_usd: round_dp(um, 2),
                });

                (mv, lv, um, ub, d_eth, th_usd)
            };

            upnl_mark_sum += upnl_m;
            upnl_bid_sum += upnl_b;
            open_views.push(PaperOpenPositionView {
                position_id: p.position_id.clone(),
                instrument_kind: p.instrument_kind.clone(),
                symbol: p.symbol.clone(),
                expiry_code: p.expiry_code.clone(),
                option_type: p.option_type.clone(),
                side: p.side.clone(),
                strike: p.strike,
                quantity_eth: round_dp(p.quantity_eth, 2),
                source: p.source.clone(),
                opened_utc: p.opened_utc.clone(),
                entry_price_usd: round_dp(p.entry_price_usd, 2),
                entry_fee_usd: round_dp(p.entry_fee_usd, 4),
                entry_cost_total_usd: entry_cost,
                live_bid_usd: round_dp(p.last_bid_usd, 2),
                live_ask_usd: round_dp(p.last_ask_usd, 2),
                live_mark_usd: round_dp(p.last_mark_usd, 2),
                live_iv_pct: round_dp(p.last_iv_pct, 1),
                dte_days: round_dp(p.dte_days, 2),
                live_delta_eth: round_dp(delta_pos, 3),
                live_theta_per_day_usd: round_dp(theta_pos, 3),
                mark_value_usd: round_dp(mark_val, 2),
                liquidation_bid_value_usd: round_dp(liq_val, 2),
                unrealized_pnl_mark_usd: round_dp(upnl_m, 2),
                unrealized_pnl_bid_usd: round_dp(upnl_b, 2),
                rationale: p.rationale.clone(),
            });
        }

        let cf_pct = guard.paper_portfolio.cf_budget_pct;
        let cf_allow = round_dp((cf_pct / 100.0) * bot_total_cf.max(0.0), 2);
        let extra_cap = guard.paper_portfolio.virtual_study_capital_usd.max(0.0);
        let total_paper_cap = round_dp(cf_allow + extra_cap, 2);
        let realized_paper_pnl: f64 = round_dp(
            guard
                .paper_portfolio
                .closed_positions
                .iter()
                .map(|c| c.realized_pnl_usd)
                .sum(),
            2,
        );
        let avail_cash_final = round_dp(
            (total_paper_cap + realized_paper_pnl - open_committed).max(0.0),
            2,
        );
        let net_paper_pnl = round_dp(realized_paper_pnl + upnl_mark_sum, 2);
        let paper_nav = round_dp(total_paper_cap + net_paper_pnl, 2);

        let wallet = PaperWalletSummary {
            bot_total_realized_cf_usd: bot_total_cf,
            cf_budget_pct: cf_pct,
            cf_funded_allowance_usd: cf_allow,
            virtual_study_capital_usd: extra_cap,
            total_paper_capital_usd: total_paper_cap,
            open_committed_cost_usd: round_dp(open_committed, 2),
            available_cash_usd: avail_cash_final,
            open_mark_value_usd: round_dp(open_mark_val, 2),
            realized_paper_pnl_usd: realized_paper_pnl,
            unrealized_paper_pnl_mark_usd: round_dp(upnl_mark_sum, 2),
            unrealized_paper_pnl_bid_usd: round_dp(upnl_bid_sum, 2),
            net_paper_option_pnl_usd: net_paper_pnl,
            paper_wallet_nav_usd: paper_nav,
        };

        let bot_only_net = round_dp(bot_total_cf + inv.unrealized_pnl_usd, 2);
        let combined_net = round_dp(bot_only_net + net_paper_pnl, 2);
        let net_eff_delta = round_dp(inv.held_spot_eth + opt_delta_eth - paper_sf_eth, 3);
        let cov_pct = if inv.held_spot_eth > 1e-4 {
            round_dp((paper_lp_eth / inv.held_spot_eth) * 100.0, 1)
        } else if paper_lp_eth > 0.0 {
            100.0
        } else {
            0.0
        };
        let theta_abs = daily_theta.abs();
        let theta_to_cf = if pulse.daily_cf_rate_usd > 0.05 {
            round_dp((theta_abs / pulse.daily_cf_rate_usd) * 100.0, 1)
        } else {
            0.0
        };

        let combined = CombinedPortfolioMetrics {
            bot_realized_cf_usd: bot_total_cf,
            bot_unrealized_pnl_usd: inv.unrealized_pnl_usd,
            bot_only_net_pnl_usd: bot_only_net,
            paper_option_net_pnl_usd: net_paper_pnl,
            combined_net_pnl_usd: combined_net,
            option_value_add_usd: net_paper_pnl,
            bot_held_eth: inv.held_spot_eth,
            paper_long_put_eth: round_dp(paper_lp_eth, 2),
            paper_long_call_eth: round_dp(paper_lc_eth, 2),
            paper_short_future_eth: round_dp(paper_sf_eth, 2),
            spot_le_paper_lp_ok: paper_lp_eth + 1e-6 >= inv.held_spot_eth,
            paper_lp_coverage_pct: cov_pct,
            paper_option_delta_eth: round_dp(opt_delta_eth, 3),
            net_effective_delta_eth: net_eff_delta,
            daily_theta_burn_usd: round_dp(daily_theta, 2),
            bot_daily_cf_rate_usd: pulse.daily_cf_rate_usd,
            theta_to_cf_ratio_pct: theta_to_cf,
        };

        // Sample time-series equity snapshot (on trade mutation or every >= 15 min)
        if spot > 0.0 {
            let should_sample = dirty
                || guard
                    .paper_portfolio
                    .equity_history
                    .last()
                    .is_none_or(|last| (now_ms - last.ts_ms) >= 15 * 60 * 1_000);
            if should_sample {
                guard.paper_portfolio.equity_history.push(PaperEquityPoint {
                    ts_utc: now_str,
                    ts_ms: now_ms,
                    spot_usd: round_dp(spot, 2),
                    bot_net_pnl_usd: bot_only_net,
                    paper_option_net_pnl_usd: net_paper_pnl,
                    combined_net_pnl_usd: combined_net,
                    bot_held_eth: inv.held_spot_eth,
                    net_effective_delta_eth: net_eff_delta,
                });
                if guard.paper_portfolio.equity_history.len() > 500 {
                    let drop_n = guard.paper_portfolio.equity_history.len() - 500;
                    guard.paper_portfolio.equity_history.drain(0..drop_n);
                }
                dirty = true;
            }
        }

        let stress_curve = build_combined_stress_curve(
            spot,
            inv.held_spot_eth,
            &guard.paper_portfolio.open_positions,
        );

        let (cur_state_code, cur_state_short, _, _, _, cur_put_w, cur_call_w, _, _) =
            classify_inventory_state(inv);
        let today_ymd = utc_today_ymd();
        let need_auto_diary = spot > 0.0
            && (guard.paper_portfolio.diary_entries.is_empty()
                || guard.paper_portfolio.last_diary_ymd != today_ymd
                || (guard.paper_portfolio.last_diary_state_code != 0
                    && guard.paper_portfolio.last_diary_state_code != cur_state_code));
        if need_auto_diary {
            let is_regime_shift = guard.paper_portfolio.last_diary_state_code != 0
                && guard.paper_portfolio.last_diary_state_code != cur_state_code;
            let dseq = guard.paper_portfolio.next_diary_seq.max(1);
            guard.paper_portfolio.next_diary_seq = dseq.saturating_add(1);
            let kind = if is_regime_shift { "REGIME" } else { "DAILY" };
            let title = if is_regime_shift {
                format!(
                    "เปลี่ยนจังหวะพอร์ต → จังหวะ {cur_state_code} {cur_state_short} ({cur_put_w}P:{cur_call_w}C)"
                )
            } else {
                format!(
                    "บันทึกประจำวัน · จังหวะ {cur_state_code} {cur_state_short} ({cur_put_w}P:{cur_call_w}C)"
                )
            };
            let body = format!(
                "วันนี้ {} ถือของ {:.3} ETH ({:.1}% ของงบ 1x · ทุนเฉลี่ย ${:.0} โซนหนัก {}) ที่ Spot ${spot:.0} หนูถือ Put {:.2} ETH คู่กับ Call {:.2} ETH จากงบกำไร CF บอท ค่าเสื่อมเวลา -${:.2}/วัน เทียบกำลังผลิต CF บอท +${:.2}/วัน และเก็บงบ CF สำรองไว้ ${avail_cash_final:.2} ค่ะ",
                pulse.active_models_summary,
                inv.held_spot_eth,
                inv.utilization_pct,
                inv.weighted_avg_cost_usd,
                pulse.heaviest_hold_zone,
                paper_lp_eth,
                paper_lc_eth,
                theta_abs,
                pulse.daily_cf_rate_usd
            );
            guard.paper_portfolio.diary_entries.insert(
                0,
                PaperDiaryEntry {
                    entry_id: format!("KD-{dseq:04}"),
                    date_ymd: today_ymd.clone(),
                    ts_utc: utc_now_str(),
                    kind: kind.into(),
                    title,
                    body,
                    spot_usd: round_dp(spot, 2),
                    bot_held_eth: round_dp(inv.held_spot_eth, 3),
                    put_eth: round_dp(paper_lp_eth, 2),
                    call_eth: round_dp(paper_lc_eth, 2),
                    combined_net_pnl_usd: combined_net,
                },
            );
            if guard.paper_portfolio.diary_entries.len() > 180 {
                guard.paper_portfolio.diary_entries.truncate(180);
            }
            guard.paper_portfolio.last_diary_ymd = today_ymd;
            guard.paper_portfolio.last_diary_state_code = cur_state_code;
            dirty = true;
        }

        if dirty {
            let _ = Self::persist_locked(self.file_path.as_deref(), &guard);
        }

        let now_chat_ts = utc_now_str();
        let mut chat_messages = Vec::with_capacity(5);
        chat_messages.push(PaperChatBubble {
            speaker: "katherine".into(),
            tag: format!("จังหวะ {cur_state_code} · {cur_put_w}P:{cur_call_w}C"),
            ts_utc: now_chat_ts.clone(),
            text: format!(
                "ตอนนี้ {} ถือของ {:.3} / {:.2} ETH ({:.1}% ของงบ 1x · ทุนเฉลี่ย ${:.0} โซนหนัก {}) อยู่{} หนูวางน้ำหนัก {}P : {}C ค่ะ",
                pulse.active_models_summary,
                inv.held_spot_eth,
                inv.max_capacity_eth,
                inv.utilization_pct,
                inv.weighted_avg_cost_usd,
                pulse.heaviest_hold_zone,
                cur_state_short,
                cur_put_w,
                cur_call_w
            ),
        });
        chat_messages.push(PaperChatBubble {
            speaker: "katherine".into(),
            tag: "เกราะ & Theta".into(),
            ts_utc: now_chat_ts.clone(),
            text: format!(
                "ในมือหนูถือ Put {:.2} ETH (คลุมของบอท {:.0}%) คู่กับ Call {:.2} ETH ค่าเสื่อมเวลา -${:.2}/วัน คิดเป็น {:.1}% ของ CF บอท (+${:.2}/วัน) เหลืองบ CF สำรอง ${:.2} ค่ะ",
                paper_lp_eth,
                cov_pct,
                paper_lc_eth,
                theta_abs,
                theta_to_cf,
                pulse.daily_cf_rate_usd,
                avail_cash_final
            ),
        });
        let crash20_line = stress_curve
            .iter()
            .find(|pt| (pt.shock_pct + 20.0).abs() < 0.1)
            .map(|pt| {
                let saved = pt.combined_expiry_pnl_change_usd - pt.bot_only_pnl_change_usd;
                format!(
                    "ถ้าตลาดทุบ -20% (${:.0}) เกราะ Option ช่วยซับแรงกระแทกคืนได้ {:+.1} USD (พอร์ตรวม {:+.1} vs บอทเพียว {:+.1} USD)",
                    pt.shocked_spot_usd,
                    saved,
                    pt.combined_expiry_pnl_change_usd,
                    pt.bot_only_pnl_change_usd
                )
            })
            .unwrap_or_else(|| "รอราคา Spot สดเพื่อคำนวณจุดซับแรงกระแทกค่ะ".into());
        let call_lock_line = guard
            .paper_portfolio
            .open_positions
            .iter()
            .find(|p| p.instrument_kind == "OPTION" && p.option_type == "CALL" && p.quantity_eth >= 0.20)
            .map(|c| {
                let q1 = (0.40 * c.quantity_eth).max(0.05);
                let cost = c.entry_price_usd * c.quantity_eth + c.entry_fee_usd;
                let f_be = c.strike + cost / q1;
                format!(
                    " และถ้าขาขึ้นวิ่งจน Dated Future แตะ ~${f_be:.0} หนูจะล็อก Short Future {:.2} ETH คืนค่าตั๋วอัตโนมัติค่ะ",
                    round_dp(q1, 2)
                )
            })
            .unwrap_or_else(|| "ค่ะ".into());
        chat_messages.push(PaperChatBubble {
            speaker: "katherine".into(),
            tag: "แผนรับมือ".into(),
            ts_utc: now_chat_ts,
            text: format!("{crash20_line}{call_lock_line}"),
        });
        if let Some(latest_j) = guard.paper_portfolio.decision_journal.first() {
            chat_messages.push(PaperChatBubble {
                speaker: "katherine".into(),
                tag: "ออเดอร์ล่าสุด".into(),
                ts_utc: latest_j.ts_utc.clone(),
                text: format!(
                    "{} · {} ({:.2} ETH @ ${:.2}, Fee ${:.2})",
                    latest_j.symbol,
                    latest_j.note,
                    latest_j.quantity_eth,
                    latest_j.exec_price_usd,
                    latest_j.fee_usd
                ),
            });
        }

        let paper_skew_positions = HeldOptionsSummary {
            logged_in: true,
            underlying: "ETH".into(),
            total_long_put_qty: round_dp(paper_lp_eth, 4),
            total_long_call_qty: round_dp(paper_lc_eth, 4),
            total_short_put_qty: 0.0,
            total_short_call_qty: 0.0,
            positions: skew_positions,
            fetch_warning: None,
        };

        PaperOptionPortfolioSnapshot {
            paper_only: true,
            auto_pilot: guard.paper_portfolio.auto_pilot,
            last_status_note: guard.paper_portfolio.last_status_note.clone(),
            bot_pulse: pulse,
            wallet,
            combined,
            open_positions: open_views,
            closed_positions: guard.paper_portfolio.closed_positions.clone(),
            decision_journal: guard.paper_portfolio.decision_journal.clone(),
            diary_entries: guard.paper_portfolio.diary_entries.clone(),
            chat_messages,
            equity_history: guard.paper_portfolio.equity_history.clone(),
            stress_curve,
            paper_skew_positions,
        }
    }
}

fn build_combined_stress_curve(
    spot: f64,
    bot_held_eth: f64,
    open_positions: &[PaperOptionPosition],
) -> Vec<CombinedStressPoint> {
    let shocks = [
        -30.0, -25.0, -20.0, -15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0,
    ];
    if spot <= 0.0 {
        return Vec::new();
    }

    shocks
        .iter()
        .map(|&pct| {
            let s_shock = spot * (1.0 + pct / 100.0);
            let bot_delta_pnl = bot_held_eth * (s_shock - spot);
            let mut opt_midlife_delta = 0.0;
            let mut opt_expiry_delta = 0.0;

            for p in open_positions {
                if p.instrument_kind == "DATED_FUTURE_LOCK" {
                    let fut_chg = -p.quantity_eth * (s_shock - spot);
                    opt_midlife_delta += fut_chg;
                    opt_expiry_delta += fut_chg;
                } else {
                    let is_call = p.option_type == "CALL";
                    let cur_mark = if p.last_mark_usd > 0.0 {
                        p.last_mark_usd
                    } else {
                        p.entry_price_usd
                    };
                    let sigma = (p.last_iv_pct / 100.0).clamp(0.15, 2.50);
                    let t_yr = (p.dte_days.max(7.0) / 365.0).max(0.01);
                    let bs_now = bs_zero_rate_price(is_call, spot, p.strike, t_yr, sigma);
                    let bs_shock = bs_zero_rate_price(is_call, s_shock, p.strike, t_yr, sigma);
                    let intrinsic_shock = if is_call {
                        (s_shock - p.strike).max(0.0)
                    } else {
                        (p.strike - s_shock).max(0.0)
                    };
                    let shocked_midlife = (cur_mark + (bs_shock - bs_now)).max(intrinsic_shock);
                    opt_midlife_delta += p.quantity_eth * (shocked_midlife - cur_mark);
                    opt_expiry_delta += p.quantity_eth * (intrinsic_shock - cur_mark);
                }
            }

            CombinedStressPoint {
                shock_pct: pct,
                shocked_spot_usd: round_dp(s_shock, 2),
                bot_only_pnl_change_usd: round_dp(bot_delta_pnl, 2),
                combined_midlife_pnl_change_usd: round_dp(bot_delta_pnl + opt_midlife_delta, 2),
                combined_expiry_pnl_change_usd: round_dp(bot_delta_pnl + opt_expiry_delta, 2),
            }
        })
        .collect()
}

fn inspect_bot_order_learning_pulse(
    slots: &[std::sync::Arc<EngineSlot>],
    portfolio: &PortfolioRegistry,
    inv: &BotInventoryAggregate,
) -> BotOrderLearningPulse {
    let mut models = Vec::new();
    let mut hold_lots_cnt = 0usize;
    let mut buy_lots_cnt = 0usize;
    let mut closed_total = 0usize;
    let mut closed_7d = 0usize;
    let mut cf_total = 0.0;
    let mut earliest_ms = i64::MAX;
    let now_ms = Utc::now().timestamp_millis();
    let cutoff_7d = now_ms - 7 * 86_400 * 1_000;
    let mut resting_buy: Option<f64> = None;
    let mut lo_tp: Option<f64> = None;
    let mut hi_tp: Option<f64> = None;
    let mut zone_buckets: BTreeMap<i64, (usize, f64)> = BTreeMap::new();

    for slot in slots {
        if slot.market_kind.is_coin_m() {
            continue;
        }
        let (model_lbl, is_run, open_lots, closed_lots) = {
            let eng = slot.engine.lock().expect("engine mutex");
            if !eng.is_configured() {
                continue;
            }
            let ol = eng
                .ledger
                .list_lots(Some(&[
                    LotStatus::Holding,
                    LotStatus::OpenTp,
                    LotStatus::OpenBuy,
                ]))
                .unwrap_or_default();
            let cl = eng
                .ledger
                .list_lots(Some(&[LotStatus::Closed]))
                .unwrap_or_default();
            (
                format!(
                    "{}:{}",
                    slot.engine_id,
                    eng.active_model()
                        .map_or("ETH", crate::config::StrategyModel::label)
                ),
                eng.telemetry.running,
                ol,
                cl,
            )
        };
        if is_run || !open_lots.is_empty() || !closed_lots.is_empty() {
            models.push(model_lbl);
        }

        for lot in open_lots {
            match LotStatus::parse(&lot.status) {
                LotStatus::Holding | LotStatus::OpenTp => {
                    let rem = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                    if rem > 1e-8 {
                        hold_lots_cnt += 1;
                        let bin = ((lot.avg_entry_price / 50.0).floor() as i64) * 50;
                        let e = zone_buckets.entry(bin).or_insert((0, 0.0));
                        e.0 += 1;
                        e.1 += rem;
                    }
                    if lot.tp_price > 0.0 {
                        lo_tp = Some(lo_tp.map_or(lot.tp_price, |v| v.min(lot.tp_price)));
                        hi_tp = Some(hi_tp.map_or(lot.tp_price, |v| v.max(lot.tp_price)));
                    }
                }
                LotStatus::OpenBuy => {
                    buy_lots_cnt += 1;
                    if lot.target_buy_price > 0.0 {
                        resting_buy = Some(
                            resting_buy
                                .map_or(lot.target_buy_price, |v| v.max(lot.target_buy_price)),
                        );
                    }
                }
                _ => {}
            }
        }

        for lot in closed_lots {
            closed_total += 1;
            cf_total += lot.realized_pnl_usd;
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&lot.updated_utc) {
                let t = dt.timestamp_millis();
                earliest_ms = earliest_ms.min(t);
                if t >= cutoff_7d {
                    closed_7d += 1;
                }
            }
        }
    }

    let manifest = portfolio.manifest_snapshot();
    for sleeve in manifest.sleeves {
        if !sleeve.status.is_archived() || sleeve.product_type == "COIN_M" {
            continue;
        }
        if let Some(ref db_str) = sleeve.archive_db_path {
            let p = PathBuf::from(db_str);
            if p.is_file() {
                if let Ok(ro) =
                    LedgerStore::open_readonly(&p, &sleeve.client_prefix, sleeve.contract_size_usd)
                {
                    if let Ok(cl) = ro.list_lots(Some(&[LotStatus::Closed])) {
                        for lot in cl {
                            closed_total += 1;
                            cf_total += lot.realized_pnl_usd;
                            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&lot.updated_utc) {
                                let t = dt.timestamp_millis();
                                earliest_ms = earliest_ms.min(t);
                                if t >= cutoff_7d {
                                    closed_7d += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let span_days = if earliest_ms < now_ms {
        ((now_ms - earliest_ms) as f64 / 86_400_000.0).max(7.0)
    } else {
        7.0
    };
    let daily_cf = round_dp((cf_total.max(0.0)) / span_days, 2);
    let weekly_cf = round_dp(daily_cf * 7.0, 2);

    let heaviest_zone = zone_buckets
        .iter()
        .max_by(|a, b| {
            a.1 .1
                .partial_cmp(&b.1 .1)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map_or_else(
            || "ยังไม่มีไม้ถือค้าง".into(),
            |(lo, (cnt, q))| format!("${lo}–${} ({q:.3} ETH · {cnt} ไม้)", lo + 50),
        );

    let diag = if inv.held_spot_eth < 0.05 {
        "บอทแทบไม่มีของค้างในมือ ความเสี่ยงดอยต่ำ → ถือ Put ขั้นต่ำคุมจังหวะรับมีดแรกและเก็บงบ CF สำรอง".to_string()
    } else if inv.utilization_ratio_u < 0.25 {
        format!(
            "บอทถือของเบา {:.3} ETH ({:.1}% ของงบ 1x · ทุน ${:.0}) โซนหนัก {} → ยืนพื้น Put ≥ {:.1} ETH โดยยังไม่จ่าย Theta ฝั่ง Call",
            inv.held_spot_eth,
            inv.utilization_pct,
            inv.weighted_avg_cost_usd,
            heaviest_zone,
            ceil_step_1dp(inv.held_spot_eth)
        )
    } else if inv.utilization_ratio_u >= 0.75 {
        format!(
            "บอทสะสมของแน่นมือ {:.3} ETH ({:.1}%) ทุน ${:.0} → ยืนพื้น Put คลุมของ 1:1 และเอียงงบไป Call (1P:2C) เกาะขาขึ้นแทนไม้ที่บอทจะรินขาย TP",
            inv.held_spot_eth, inv.utilization_pct, inv.weighted_avg_cost_usd
        )
    } else {
        format!(
            "บอทถือของกลางทาง {:.3} ETH ({:.1}% · ทุน ${:.0} · โซนหนัก {}) → บาลานซ์ Put คลุมของคู่กับ Call ตามจังหวะต้นทุน",
            inv.held_spot_eth, inv.utilization_pct, inv.weighted_avg_cost_usd, heaviest_zone
        )
    };

    BotOrderLearningPulse {
        active_models_summary: if models.is_empty() {
            "ETH Sleeves".into()
        } else {
            models.join(" + ")
        },
        open_holding_lots: hold_lots_cnt,
        open_buy_lots: buy_lots_cnt,
        closed_lots_total: closed_total,
        closed_lots_7d: closed_7d,
        weekly_cf_rate_usd: weekly_cf,
        daily_cf_rate_usd: daily_cf,
        resting_buy_price_usd: resting_buy.map(|v| round_dp(v, 2)),
        lowest_tp_price_usd: lo_tp.map(|v| round_dp(v, 2)),
        highest_tp_price_usd: hi_tp.map(|v| round_dp(v, 2)),
        heaviest_hold_zone: heaviest_zone,
        vulnerability_diagnosis: diag,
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
    pub option_type: String,
    pub weight_label: String,
    pub share_pct: f64,
    pub role: String,
    pub symbol: String,
    pub expiry_code: String,
    pub strike: f64,
    pub signed_em: f64,
    pub target_coverage_qty_eth: f64,
    pub cf_funded_qty_eth: f64,
    pub recommended_qty_eth: f64,
    pub bid_usd: f64,
    pub ask_usd: f64,
    pub passive_limit_price_usd: f64,
    pub estimated_cost_usd: f64,
    pub delta_unit: f64,
    pub mark_iv_pct: f64,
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
    pub tranche2_qty_45pct: f64,
    pub arm_line_future_price: f64,
    pub breakeven_floor_future_price: f64,
    pub trail_distance_usd: f64,
    pub armed: bool,
    pub peak_future_price: f64,
    pub dynamic_stop_sell_trigger: f64,
    pub runner_qty_15pct: f64,
    pub status_badge: String,
    pub summary_line: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvariantCheckBanner {
    pub spot_le_lp_ok: bool,
    pub held_spot_eth: f64,
    pub current_lp_eth: f64,
    pub lp_deficit_eth: f64,
    pub current_lc_eth: f64,
    pub no_naked_short_option_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryOptionAdviceReport {
    pub advisory_only: bool,
    pub state_code: u8,
    pub state_short_label: String,
    pub state_title: String,
    pub state_rationale: String,
    pub ratio_headline: String,
    pub put_weight_units: u8,
    pub call_weight_units: u8,
    pub put_share_pct: f64,
    pub call_share_pct: f64,
    pub inventory: BotInventoryAggregate,
    pub cf_summary: BotRealizedCfSummary,
    pub invariants: InvariantCheckBanner,
    pub recommended_tickets: Vec<RecommendedOptionTicket>,
    pub total_recommended_cost_usd: f64,
    pub compressed_cost_basis_at_minus25pct: Option<f64>,
    pub ratchet: DatedFutureRatchetAdvice,
}

fn classify_inventory_state(
    inv: &BotInventoryAggregate,
) -> (u8, String, String, String, String, u8, u8, f64, f64) {
    let u = inv.utilization_ratio_u;
    if u < 0.25 {
        (
            1,
            "ของเบา (<25%)".to_string(),
            "จังหวะที่ 1: ของเบาโซนสูง (Inventory < 25%)".to_string(),
            "บอทมีของในมือน้อย ความเสี่ยงดอยเก่าต่ำ แต่เสี่ยงรับมีดหากตลาดทุบลง → เน้นซื้อ Put ล้วน (ไม่ซื้อ Call เพื่อไม่เสียค่าเสื่อมเวลาฟรี)".to_string(),
            "Put 100% : Call 0% (สัดส่วน 3P : 0C)".to_string(),
            3_u8,
            0_u8,
            100.0,
            0.0,
        )
    } else if u >= 0.75 {
        (
            3,
            "ของเต็มมือ (≥75%)".to_string(),
            "จังหวะที่ 3: ของเต็มมือโซนล่าง (Inventory ≥ 75%)".to_string(),
            "บอทช้อนสะสมจนของแน่นมือ → ยืนพื้น Put คลุมของในมือ 1:1 ก่อน แล้วเน้นเอียงงบไปฝั่ง Call (2 Call : 1 Put) เพื่อถือรันเทรนด์ขาขึ้นแทนของที่บอทจะทยอยขายทำกำไร".to_string(),
            "Put 33% : Call 67% (สัดส่วน 1P : 2C หลังคลุมพื้นของ 1:1)".to_string(),
            1_u8,
            2_u8,
            33.3,
            66.7,
        )
    } else if inv.cost_basis_drag_ratio > 1.015 {
        (
            2,
            "กำลังรับของขาลง (25–75%)".to_string(),
            "จังหวะที่ 2: กำลังรับของขาลง (Inventory 25%–75%)".to_string(),
            "ราคาต่ำกว่าต้นทุนเฉลี่ยบอท → เอียงน้ำหนักไปฝั่ง Put 2 ส่วน ต่อ Call 1 ส่วน (2P : 1C) เพื่อให้กำไรจาก Put ช่วยบีบลดต้นทุนเฉลี่ยหากตลาดลงต่อ และมี Call ติดมือเผื่อดีดกลับแรง".to_string(),
            "Put 67% : Call 33% (สัดส่วน 2P : 1C)".to_string(),
            2_u8,
            1_u8,
            66.7,
            33.3,
        )
    } else {
        (
            4,
            "กำลังระบายของขาขึ้น (25–75%)".to_string(),
            "จังหวะที่ 4: กำลังระบายของขาขึ้น (Inventory 25%–75%)".to_string(),
            "ราคาสูงกว่าต้นทุนเฉลี่ย บอทกำลังรินขายเก็บ CF → ถือสมดุล 1 Put : 1 Call คลุมของที่เหลือในมือ และใช้เส้นสับไกล็อก Short Dated Future เมื่อขา Call กำไรคลุมค่าตั๋ว".to_string(),
            "Put 50% : Call 50% (สัดส่วน 1P : 1C)".to_string(),
            1_u8,
            1_u8,
            50.0,
            50.0,
        )
    }
}

#[must_use]
pub fn aggregate_eth_bot_inventory(
    slots: &[std::sync::Arc<EngineSlot>],
    portfolio: &PortfolioRegistry,
    fallback_spot: f64,
) -> BotInventoryAggregate {
    let mut sleeve_budgets: BTreeMap<String, f64> = BTreeMap::new();
    for s in portfolio.manifest_snapshot().sleeves {
        if !s.status.is_archived() && s.product_type != "COIN_M" {
            if let Some(slot_id) = s.slot_id {
                let cap_1x = s.o12_cap_usd.max(s.allocated_capital_usd);
                if cap_1x > 1.0 {
                    sleeve_budgets.insert(slot_id, cap_1x);
                }
            }
        }
    }

    let mut held_eth = 0.0;
    let mut pending_eth = 0.0;
    let mut max_cap = 0.0;
    let mut total_cost = 0.0;
    let mut latest_px = fallback_spot;
    let mut active_cnt = 0usize;
    let mut per_slot_caps: Vec<(f64, f64, f64, f64)> = Vec::new();

    for slot in slots {
        if slot.market_kind.is_coin_m() {
            continue;
        }
        let eng = slot.engine.lock().expect("engine mutex");
        if !eng.is_configured() {
            continue;
        }
        let open_lots = eng
            .ledger
            .list_lots(Some(&[
                LotStatus::Holding,
                LotStatus::OpenTp,
                LotStatus::OpenBuy,
            ]))
            .unwrap_or_default();

        let slot_cap = eng.config.effective_max_open_qty().to_f64().unwrap_or(0.0);
        if !eng.telemetry.running
            && open_lots.is_empty()
            && slot_cap <= 0.2001
            && slot.engine_id != "eth_z1"
            && slot.engine_id != "eth_02"
        {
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

        let mut slot_held = 0.0;
        let mut slot_cost = 0.0;
        for lot in open_lots {
            let st = LotStatus::parse(&lot.status);
            match st {
                LotStatus::Holding | LotStatus::OpenTp => {
                    let rem_qty = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                    if rem_qty > 1e-8 {
                        slot_held += rem_qty;
                        slot_cost += rem_qty * lot.avg_entry_price;
                    }
                }
                LotStatus::OpenBuy => {
                    let rem_buy = (lot.target_qty - lot.filled_buy_qty).max(0.0);
                    pending_eth += rem_buy;
                }
                _ => {}
            }
        }
        held_eth += slot_held;
        total_cost += slot_cost;
        let budget_1x_usd = sleeve_budgets
            .get(&slot.engine_id)
            .copied()
            .unwrap_or_else(|| eng.config.max_portfolio_loss_usd.to_f64().unwrap_or(0.0));
        per_slot_caps.push((slot_cap, budget_1x_usd, slot_held, slot_cost));
    }

    let ref_px = if latest_px > 1.0 {
        latest_px
    } else if fallback_spot > 1.0 {
        fallback_spot
    } else {
        2000.0
    };
    for (slot_qty_cap, budget_1x_usd, slot_held, slot_cost) in per_slot_caps {
        let real_slot_cap = if budget_1x_usd > 1.0 {
            let rem_budget_eth = (budget_1x_usd - slot_cost).max(0.0) / ref_px;
            slot_qty_cap.min(slot_held + rem_budget_eth)
        } else {
            slot_qty_cap
        };
        max_cap += real_slot_cap;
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

    let candidates: Vec<(f64, f64, &OptionLegCell)> = board
        .rows
        .iter()
        .filter_map(|r| {
            if r.em_distance > 1.55 {
                return None;
            }
            if is_call && r.strike <= spot {
                return None;
            }
            if !is_call && r.strike >= spot {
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
            let signed_em = if is_call {
                r.em_distance
            } else {
                -r.em_distance
            };
            Some((r.strike, signed_em, leg))
        })
        .collect();

    candidates
        .iter()
        .min_by(|a, b| {
            let px_a = if a.2.ask > 0.0 { a.2.ask } else { a.2.mid };
            let px_b = if b.2.ask > 0.0 { b.2.ask } else { b.2.mid };
            let em_err_a = (a.1.abs() - target_em_mult).abs();
            let em_err_b = (b.1.abs() - target_em_mult).abs();
            let px_pen_a = if (38.0..=68.0).contains(&px_a) {
                0.0
            } else {
                ((px_a - 52.0).abs() / 200.0).min(0.45)
            };
            let px_pen_b = if (38.0..=68.0).contains(&px_b) {
                0.0
            } else {
                ((px_b - 52.0).abs() / 200.0).min(0.45)
            };
            let spread_pen_a = if a.2.spread_pct > 25.0 { 0.35 } else { 0.0 };
            let spread_pen_b = if b.2.spread_pct > 25.0 { 0.35 } else { 0.0 };
            let score_a = em_err_a + px_pen_a + spread_pen_a;
            let score_b = em_err_b + px_pen_b + spread_pen_b;
            score_a
                .partial_cmp(&score_b)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(k, signed_em, leg)| (*k, *signed_em, (*leg).clone()))
}

fn ceil_step_1dp(q: f64) -> f64 {
    if !q.is_finite() || q <= 0.0 {
        return 0.0;
    }
    ((q * 10.0).ceil()) / 10.0
}

fn floor_step_1dp(q: f64) -> f64 {
    if !q.is_finite() || q < 0.1 {
        return 0.0;
    }
    ((q * 10.0).floor()) / 10.0
}

/// Produce the read-only Inventory × 3M Option regime diagnosis & reference targets.
pub fn evaluate_inventory_option_advice(
    advisor_store: &OptionsAdvisorStore,
    slots: &[std::sync::Arc<EngineSlot>],
    portfolio: &PortfolioRegistry,
    inv: BotInventoryAggregate,
    held_opts: &HeldOptionsSummary,
    board: Option<&BinanceOptionBoardSnapshot>,
) -> InventoryOptionAdviceReport {
    let spot = board.map_or(inv.current_spot_usd, |b| {
        if b.spot_index_price > 0.0 {
            b.spot_index_price
        } else {
            inv.current_spot_usd
        }
    });

    let atm_iv = board
        .and_then(|b| {
            b.rows
                .iter()
                .find(|r| r.is_atm)
                .and_then(|r| r.put.as_ref().or(r.call.as_ref()))
                .map(|l| l.mark_iv_pct)
        })
        .unwrap_or(45.0);
    let spend_frac = if atm_iv <= 75.0 { 0.38 } else { 0.26 };
    let em_target_mult = if atm_iv <= 68.0 { 1.05 } else { 1.25 };

    let cf_summary = advisor_store.summarize_bot_realized_cf(slots, portfolio, spend_frac);

    let (
        state_code,
        state_short,
        state_title,
        state_rationale,
        ratio_headline,
        put_w,
        call_w,
        put_pct,
        call_pct,
    ) = classify_inventory_state(&inv);

    let cur_lp = held_opts.total_long_put_qty;
    let cur_lc = held_opts.total_long_call_qty;
    let lp_deficit = round_dp((inv.held_spot_eth - cur_lp).max(0.0), 4);
    let spot_le_lp_ok = cur_lp + 1e-6 >= inv.held_spot_eth;
    let no_naked_short =
        held_opts.total_short_put_qty < 1e-6 && held_opts.total_short_call_qty < 1e-6;

    let mut tickets: Vec<RecommendedOptionTicket> = Vec::new();
    let mut selected_put_strike = 0.80 * spot;
    let mut selected_call_strike = 1.20 * spot;
    let mut selected_call_sym = String::new();
    let mut rec_lc_qty = 0.0;

    let base_inv_ref = ceil_step_1dp(inv.held_spot_eth.max(0.50));
    let cf_budget = cf_summary.recommended_quarter_budget_usd;

    if let Some(b) = board {
        let put_cand = pick_best_wing_strike(b, false, em_target_mult);
        let call_cand = pick_best_wing_strike(b, true, em_target_mult);

        let total_w = f64::from(put_w + call_w).max(1.0);
        let put_budget_share = cf_budget * (f64::from(put_w) / total_w);
        let call_budget_share = cf_budget * (f64::from(call_w) / total_w);

        if put_w > 0 {
            if let Some((kp, signed_em_p, leg_p)) = put_cand {
                selected_put_strike = kp;
                let px_p = if leg_p.ask > 0.0 {
                    round_dp(leg_p.mid + 0.15 * (leg_p.ask - leg_p.mid), 2)
                } else {
                    leg_p.mid.max(1.0)
                };
                let target_cov_p = match state_code {
                    1 => ceil_step_1dp((1.5 * base_inv_ref - cur_lp).max(lp_deficit).max(0.5)),
                    2 => ceil_step_1dp((1.2 * base_inv_ref - cur_lp).max(lp_deficit).max(0.5)),
                    _ => ceil_step_1dp(lp_deficit.max(0.5 * base_inv_ref).max(0.5)),
                };
                let cf_qty_p = floor_step_1dp(put_budget_share / px_p.max(1.0));
                let rec_q_p = if cf_qty_p >= 0.1 {
                    cf_qty_p.max(ceil_step_1dp(lp_deficit)).min(6.0)
                } else {
                    target_cov_p.min(6.0)
                };

                tickets.push(RecommendedOptionTicket {
                    option_type: "PUT".into(),
                    weight_label: format!("{put_w} ส่วน ({put_pct:.0}%)"),
                    share_pct: put_pct,
                    role: if state_code == 1 {
                        "ดักขาลงโซนของเบา (Pure Put)".into()
                    } else {
                        "เกราะคลุมของในมือ (Spot ≤ LP)".into()
                    },
                    symbol: leg_p.symbol,
                    expiry_code: b.selected_expiry.clone(),
                    strike: kp,
                    signed_em: signed_em_p,
                    target_coverage_qty_eth: target_cov_p,
                    cf_funded_qty_eth: cf_qty_p,
                    recommended_qty_eth: round_dp(rec_q_p, 1),
                    bid_usd: leg_p.bid,
                    ask_usd: leg_p.ask,
                    passive_limit_price_usd: px_p,
                    estimated_cost_usd: round_dp(rec_q_p * px_p, 2),
                    delta_unit: leg_p.delta,
                    mark_iv_pct: leg_p.mark_iv_pct,
                });
            }
        }

        if call_w > 0 {
            if let Some((kc, signed_em_c, leg_c)) = call_cand {
                selected_call_strike = kc;
                selected_call_sym = leg_c.symbol.clone();
                let px_c = if leg_c.ask > 0.0 {
                    round_dp(leg_c.mid + 0.15 * (leg_c.ask - leg_c.mid), 2)
                } else {
                    leg_c.mid.max(1.0)
                };
                let target_cov_c = match state_code {
                    3 => ceil_step_1dp((2.0 * base_inv_ref - cur_lc).max(1.0)),
                    2 => ceil_step_1dp((0.6 * base_inv_ref - cur_lc).max(0.5)),
                    _ => ceil_step_1dp((base_inv_ref - cur_lc).max(0.5)),
                };
                let cf_qty_c = floor_step_1dp(call_budget_share / px_c.max(1.0));
                let rec_q_c = if cf_qty_c >= 0.1 {
                    cf_qty_c.min(6.0)
                } else {
                    target_cov_c.min(6.0)
                };
                rec_lc_qty = round_dp(rec_q_c, 1);

                tickets.push(RecommendedOptionTicket {
                    option_type: "CALL".into(),
                    weight_label: format!("{call_w} ส่วน ({call_pct:.0}%)"),
                    share_pct: call_pct,
                    role: "ของเสมือนขาขึ้น & รอล็อก Short Future ฟรี".into(),
                    symbol: leg_c.symbol,
                    expiry_code: b.selected_expiry.clone(),
                    strike: kc,
                    signed_em: signed_em_c,
                    target_coverage_qty_eth: target_cov_c,
                    cf_funded_qty_eth: cf_qty_c,
                    recommended_qty_eth: rec_lc_qty,
                    bid_usd: leg_c.bid,
                    ask_usd: leg_c.ask,
                    passive_limit_price_usd: px_c,
                    estimated_cost_usd: round_dp(rec_lc_qty * px_c, 2),
                    delta_unit: leg_c.delta,
                    mark_iv_pct: leg_c.mark_iv_pct,
                });
            }
        }
    }

    let rec_cost: f64 = round_dp(tickets.iter().map(|t| t.estimated_cost_usd).sum(), 2);
    let rec_lp_qty = tickets
        .iter()
        .find(|t| t.option_type == "PUT")
        .map_or(0.0, |t| t.recommended_qty_eth);
    let post_lp = cur_lp + rec_lp_qty;

    let compressed_cost = if inv.held_spot_eth > 0.05 && spot > 0.0 && post_lp > 0.0 {
        let crash_spot = 0.75 * spot;
        let put_pay = (post_lp * (selected_put_strike - crash_spot).max(0.0) - rec_cost).max(0.0);
        if put_pay > 0.0 {
            Some(round_dp(
                (inv.weighted_avg_cost_usd - put_pay / inv.held_spot_eth).max(0.0),
                2,
            ))
        } else {
            None
        }
    } else {
        None
    };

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
        (
            "คำนวณจาก Long Call ที่ถือจริง".to_string(),
            pos.symbol.clone(),
            pos.strike,
            pos.quantity,
            round_dp((pos.quantity * pos.entry_price * 1.5).max(50.0), 2),
        )
    } else if rec_lc_qty >= 0.1 {
        (
            "คำนวณจากชุดสัญญาเป้าหมาย".to_string(),
            selected_call_sym,
            selected_call_strike,
            rec_lc_qty,
            rec_cost.max(40.0),
        )
    } else {
        (String::new(), String::new(), 0.0, 0.0, 0.0)
    };

    let (df_sym, df_bid) = board.and_then(|b| b.dated_future.as_ref()).map_or_else(
        || ("ETHUSDT_QUARTERLY".to_string(), round_dp(spot * 1.01, 2)),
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

        let (badge, summary_line) = if peak_state.armed && df_bid <= trig {
            (
                "ถึงจุดล็อก Short Future!".to_string(),
                format!(
                    "ราคาย่อแตะเส้นล็อก ${trig:.0} → แนะนำ Short {df_sym} ไม่เกิน {q_lock_tot:.2} ETH (ไม่เกินจำนวน Call) เพื่อเปลี่ยนเป็น Long Put ฟรี"
                ),
            )
        } else if peak_state.armed {
            (
                format!("ปลดเซฟรันเทรนด์ (Peak ${:.0})", peak_state.peak_future_price),
                format!(
                    "เลื่อนจุด Stop-Sell {df_sym} ({q2:.2} ETH) ตามขึ้นมาที่ ${trig:.0} (พื้นคุ้มทุน ${f_be_floor:.0})"
                ),
            )
        } else {
            (
                "ถือรอราคาขึ้น".to_string(),
                format!(
                    "จุดล็อกไม้ 1 (40% = {q1:.2} ETH คืนค่าตั๋วฟรี 100%) ที่ {df_sym} = ${f_be1:.0} · จุดปลดเซฟ Trailing ไม้ 2 ({q2:.2} ETH) ที่ ${f_arm:.0}"
                ),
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
            tranche2_qty_45pct: q2,
            arm_line_future_price: f_arm,
            breakeven_floor_future_price: f_be_floor,
            trail_distance_usd: trail_dist,
            armed: peak_state.armed,
            peak_future_price: round_dp(peak_state.peak_future_price, 2),
            dynamic_stop_sell_trigger: trig,
            runner_qty_15pct: q3,
            status_badge: badge,
            summary_line,
        }
    } else {
        DatedFutureRatchetAdvice {
            active: false,
            source_label: String::new(),
            call_symbol: String::new(),
            call_strike: 0.0,
            call_qty_eth: 0.0,
            total_ticket_cost_usd: 0.0,
            dated_future_symbol: df_sym,
            current_future_bid: df_bid,
            tranche1_qty_40pct: 0.0,
            tranche1_zero_cost_future_price: 0.0,
            tranche2_qty_45pct: 0.0,
            arm_line_future_price: 0.0,
            breakeven_floor_future_price: 0.0,
            trail_distance_usd: trail_dist,
            armed: false,
            peak_future_price: 0.0,
            dynamic_stop_sell_trigger: 0.0,
            runner_qty_15pct: 0.0,
            status_badge: String::new(),
            summary_line: String::new(),
        }
    };

    InventoryOptionAdviceReport {
        advisory_only: true,
        state_code,
        state_short_label: state_short,
        state_title,
        state_rationale,
        ratio_headline,
        put_weight_units: put_w,
        call_weight_units: call_w,
        put_share_pct: put_pct,
        call_share_pct: call_pct,
        inventory: inv.clone(),
        cf_summary,
        invariants: InvariantCheckBanner {
            spot_le_lp_ok,
            held_spot_eth: inv.held_spot_eth,
            current_lp_eth: cur_lp,
            lp_deficit_eth: lp_deficit,
            current_lc_eth: cur_lc,
            no_naked_short_option_ok: no_naked_short,
        },
        recommended_tickets: tickets,
        total_recommended_cost_usd: rec_cost,
        compressed_cost_basis_at_minus25pct: compressed_cost,
        ratchet,
    }
}
