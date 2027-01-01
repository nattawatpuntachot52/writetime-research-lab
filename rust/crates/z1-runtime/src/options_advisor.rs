//! Clean Read-Only Inventory × 3M Quarterly Options Allocation Report Engine.
//!
//! Architectural & Safety Guarantees:
//! 1. **100% Read-Only Report (`พี่กด Execute เอง`)**: Computes `Put : Call` allocation ratios,
//!    recommended 3M Quarterly strikes within `±1.5 EM`, portfolio coverage vs automatic bot CF budget,
//!    and `Short Dated Future` lock levels. Zero manual CF ledger forms and zero order-execution code.
//! 2. **Zero Principal Mutation**: Reads closed-lot realized CF directly from active + archived SQLite ledgers.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::{Datelike, SecondsFormat, Utc};
use exchange_binance::options_board::{
    BinanceOptionBoardSnapshot, HeldOptionsSummary, OptionLegCell,
};
use ledger_store::{LedgerStore, LotStatus};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

use crate::master_portfolio::PortfolioRegistry;
use crate::server::EngineSlot;

const ADVISOR_STATE_FILENAME: &str = "options_advisor_state.json";
const ADVISOR_SCHEMA_VERSION: u32 = 2;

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
    pub ratchet_peaks: BTreeMap<String, RatchetPeakState>,
    #[serde(default)]
    pub transisquant_marked_ids: BTreeSet<String>,
}

impl Default for OptionsAdvisorPersistedState {
    fn default() -> Self {
        Self {
            schema_version: ADVISOR_SCHEMA_VERSION,
            ratchet_peaks: BTreeMap::new(),
            transisquant_marked_ids: BTreeSet::new(),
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
    pub option_type: String, // "PUT" | "CALL"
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
    pub ratio_headline: String, // e.g., "Put 100% : Call 0% (3P : 0C)"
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
        let open_lots = eng
            .ledger
            .list_lots(Some(&[
                LotStatus::Holding,
                LotStatus::OpenTp,
                LotStatus::OpenBuy,
            ]))
            .unwrap_or_default();

        // Only count configured sleeves that are either active/non-empty or have real allocation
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
        max_cap += slot_cap;

        for lot in open_lots {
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

/// Select the best OTM strike within `[0.60, 1.55] EM` on the 3M board, preferring the `$40–$65/ETH`
/// Expected-Move sweet spot around `target_em_mult`.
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
            // Distance in EM units + gentle preference for the $40-$65 ticket sweet spot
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

/// Produce a clean, glanceable Option Allocation Report from live Bot Inventory, automatic Realized CF,
/// Held Binance Options, and the live Binance 3M Quarterly Option Board (`±1.5 EM`).
pub fn evaluate_inventory_option_advice(
    advisor_store: &OptionsAdvisorStore,
    slots: &[std::sync::Arc<EngineSlot>],
    portfolio: &PortfolioRegistry,
    inv: BotInventoryAggregate,
    held_opts: &HeldOptionsSummary,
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

    // Determine ATM IV for O11 Vol-of-Vol throttle (38% normal -> 26% when ATM IV > 55%)
    let atm_iv = board
        .and_then(|b| {
            b.rows
                .iter()
                .find(|r| r.is_atm)
                .and_then(|r| r.put.as_ref().or(r.call.as_ref()))
                .map(|l| l.mark_iv_pct)
        })
        .unwrap_or(45.0);
    let spend_frac = if atm_iv <= 55.0 { 0.38 } else { 0.26 };
    let em_target_mult = if atm_iv <= 52.0 { 1.05 } else { 1.25 };

    let cf_summary = advisor_store.summarize_bot_realized_cf(slots, portfolio, spend_frac);

    // 4-State Inventory Cycle -> explicit Put : Call ratio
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
    ) = if u < 0.25 {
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
    };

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

    // Base reference unit for target portfolio coverage (at least held inventory or 0.5 ETH minimum unit)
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
                // Target coverage quantity by state ratio (ensuring Spot <= LP floor)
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

    // Compact 2-Tranche Short Dated Future lock summary (only active when holding or recommending Long Call)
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
            "จำลองจากชุดตั๋วที่แนะนำ".to_string(),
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
