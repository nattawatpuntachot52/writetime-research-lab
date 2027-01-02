use std::collections::{BTreeMap, VecDeque};
use std::str::FromStr;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use chrono::{DateTime, SecondsFormat, Utc};
use exchange_binance::{BookTicker, OrderBookSnapshot, OrderTradeUpdate};
use ledger_store::{LedgerStore, LotRecord, LotStatus, SeenTradeInput};
use risk_gate::{
    ApprovedOrder, CandidateOrder, KillSwitchState, MarketHealth, OrderInstrument, OrderSide,
    PortfolioState, RiskGate, RiskPolicy, RiskRejection, TimeInForce,
};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use trading_core::{
    compute_safe_order_qty, compute_tp_price, create_signal_provider, create_size_provider,
    create_spacing_provider, create_tp_policy, resolve_target_buy_price, round_down, Bar,
    DynamicTpPolicy, ProductType, SignalProvider, SignalValue, SizeProvider, SpacingProvider,
    SymbolFilters, TpMode,
};

use crate::config::{
    quantize_size_multiplier, valid_size_multiplier, ExecutionMode, RuntimeConfig, StrategyModel,
};
use crate::portfolio::PortfolioExposureBook;

mod dashboard;

pub(crate) const FEED_RECOVERY_MS: i64 = 30_000;
/// Tolerance for exchange event timestamp slightly ahead of synced clock (jitter / NTP step).
const FUTURE_QUOTE_SKEW_MS: i64 = 2_500;

#[derive(Default)]
struct FeedRecovery {
    since_ms: i64,
    last_receipt_ms: i64,
    last_exchange_ms: i64,
}

fn default_saved_size_multiplier() -> f64 {
    1.0
}

pub(crate) const MIN_O12_LOSS_CAP_USD: Decimal = Decimal::ONE;
pub(crate) const MAX_O12_LOSS_CAP_USD: Decimal = Decimal::from_parts(1_000_000, 0, 0, false, 0);

fn o12_cap_key(config: &RuntimeConfig) -> String {
    profile_key(config, "o12_loss_cap_usd")
}

pub(crate) fn validate_o12_loss_cap(cap: Decimal) -> Result<Decimal, String> {
    let norm = cap.normalize();
    if norm < MIN_O12_LOSS_CAP_USD || norm > MAX_O12_LOSS_CAP_USD || norm.scale() > 2 {
        return Err(format!(
            "O12 loss cap must be between ${MIN_O12_LOSS_CAP_USD} and ${MAX_O12_LOSS_CAP_USD} (at most 2 decimals)"
        ));
    }
    Ok(norm)
}

// Persist only user controls. Session, credentials, live risk observations, running status,
// provider state and watchdog pauses must never be copied into a restart profile.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedSettings {
    // Extra ETH engines keep their existing eth_max_qty allocation as the sole cap source.
    max_open_qty: Option<Decimal>,
    zone_low: Decimal,
    zone_high: Decimal,
    poll_interval_sec: f64,
    #[serde(default = "default_saved_size_multiplier")]
    size_multiplier: f64,
}

fn profile_key(config: &RuntimeConfig, field: &str) -> String {
    format!(
        "z1_v1:{}:{}:{}:{field}",
        config.mode.as_str(),
        config.symbol,
        config.client_prefix
    )
}

impl SavedSettings {
    fn from_config(cfg: &RuntimeConfig) -> Self {
        let size_multiplier = if cfg
            .active_eth_model()
            .is_some_and(StrategyModel::uses_model_sizing)
        {
            quantize_size_multiplier(cfg.size_multiplier)
                .and_then(|d| d.to_f64())
                .unwrap_or(1.0)
        } else {
            1.0
        };
        Self {
            max_open_qty: (!cfg.is_extra_eth()).then_some(cfg.max_open_qty),
            zone_low: cfg.zone_low,
            zone_high: cfg.zone_high,
            poll_interval_sec: cfg.poll_interval_sec,
            size_multiplier,
        }
    }

    fn validate(&self, extra_eth: bool) -> Result<(), String> {
        if self.max_open_qty.is_some() == extra_eth
            || self.max_open_qty.is_some_and(|cap| cap <= Decimal::ZERO)
            || self.zone_low <= Decimal::ZERO
            || self.zone_low >= self.zone_high
            || !(0.15..=10.0).contains(&self.poll_interval_sec)
            || !valid_size_multiplier(self.size_multiplier)
        {
            return Err(
                "Invalid bot settings (cap, price zone, polling interval or size multiplier)"
                    .into(),
            );
        }
        Ok(())
    }

    fn restore(cfg: &mut RuntimeConfig, ledger: &LedgerStore) -> Result<bool, String> {
        let value = ledger
            .get_meta(&profile_key(cfg, "settings"), "")
            .map_err(|e| e.to_string())?;
        if value.is_empty() {
            return Ok(false);
        }
        let saved: Self = serde_json::from_str(&value)
            .map_err(|e| format!("Cannot read saved bot settings: {e}"))?;
        saved.validate(cfg.is_extra_eth())?;
        if let Some(cap) = saved.max_open_qty {
            cfg.max_open_qty = cap;
        }
        cfg.zone_low = saved.zone_low;
        cfg.zone_high = saved.zone_high;
        cfg.poll_interval_sec = saved.poll_interval_sec;
        if let Some(model) = cfg.active_eth_model().filter(|m| m.uses_model_sizing()) {
            let mult_dec = quantize_size_multiplier(saved.size_multiplier).unwrap_or(Decimal::ONE);
            cfg.size_multiplier = mult_dec.to_f64().unwrap_or(1.0);
            cfg.max_order_qty = model
                .scaled_model_order_range(mult_dec, Decimal::new(1, 3))
                .map(|r| *r.end());
        } else {
            cfg.size_multiplier = 1.0;
        }
        Ok(true)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuntimeTelemetry {
    pub running: bool,
    #[serde(default)]
    pub drain_only: bool,
    pub warmed_up: bool,
    pub mode: ExecutionMode,
    pub ws_connected: bool,
    #[serde(default)]
    pub quote_disconnects: u64,
    #[serde(default)]
    pub awaiting_quote: bool,
    pub ws_kline_connected: bool,
    pub ws_depth_connected: bool,
    pub user_ws_connected: bool,
    pub seed_source_db: String,
    pub last_db_sync_utc: String,
    pub ws_events_total: u64,
    pub closed_bars_ws: u64,
    pub last_tick_utc: String,
    pub last_tick_ms: i64,
    pub last_bar_open_ms: i64,
    pub last_bar_open_utc: String,
    pub last_price: f64,
    pub mark_price: f64,
    pub best_bid: f64,
    pub best_ask: f64,
    pub signal_value: i8,
    pub signal_label: String,
    pub spacing_pct: f64,
    pub effective_tp_pct: f64,
    pub next_order_qty: f64,
    pub next_target_buy_price: f64,
    pub entry_gate_reason: String,
    pub fast_poll_ms: f64,
    pub last_loop_ms: f64,
    pub last_order_send_ms: f64,
    pub avg_order_send_ms: f64,
    pub last_order_cancel_ms: f64,
    pub avg_order_cancel_ms: f64,
    pub kill_switch: KillSwitchState,
    pub shadow_would_buy_count: u64,
    pub shadow_would_tp_count: u64,
    pub risk_rejections_count: u64,
    /// Active strategy model label (e.g. `B-206`, `B-280`, `B-529`); empty for non-switchable slots.
    #[serde(default)]
    pub active_model: String,
    /// Real account equity (USD) used by the portfolio 5x guard (0 = unknown).
    #[serde(default)]
    pub portfolio_equity_usd: f64,
    /// Gross bot exposure (USD, all engines: held + pending BUY notional).
    #[serde(default)]
    pub portfolio_gross_exposure_usd: f64,
    /// `portfolio_gross_exposure_usd / portfolio_equity_usd` (0 when equity unknown).
    #[serde(default)]
    pub portfolio_gross_leverage: f64,
    pub last_error: String,
}

impl Default for RuntimeTelemetry {
    fn default() -> Self {
        Self {
            running: false,
            drain_only: false,
            warmed_up: false,
            mode: ExecutionMode::Shadow,
            ws_connected: false,
            quote_disconnects: 0,
            awaiting_quote: false,
            ws_kline_connected: false,
            ws_depth_connected: false,
            user_ws_connected: false,
            seed_source_db: String::new(),
            last_db_sync_utc: String::new(),
            ws_events_total: 0,
            closed_bars_ws: 0,
            last_tick_utc: String::new(),
            last_tick_ms: 0,
            last_bar_open_ms: 0,
            last_bar_open_utc: String::new(),
            last_price: 0.0,
            mark_price: 0.0,
            best_bid: 0.0,
            best_ask: 0.0,
            signal_value: 0,
            signal_label: "WARMUP".into(),
            spacing_pct: 0.35,
            effective_tp_pct: 0.30,
            next_order_qty: 0.012,
            next_target_buy_price: 0.0,
            entry_gate_reason: "INIT".into(),
            fast_poll_ms: 0.0,
            last_loop_ms: 0.0,
            last_order_send_ms: 0.0,
            avg_order_send_ms: 0.0,
            last_order_cancel_ms: 0.0,
            avg_order_cancel_ms: 0.0,
            kill_switch: KillSwitchState::Normal,
            shadow_would_buy_count: 0,
            shadow_would_tp_count: 0,
            risk_rejections_count: 0,
            active_model: String::new(),
            portfolio_equity_usd: 0.0,
            portfolio_gross_exposure_usd: 0.0,
            portfolio_gross_leverage: 0.0,
            last_error: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineDecision {
    NoAction(String),
    ShadowWouldBuy {
        client_order_id: String,
        price: Decimal,
        qty: Decimal,
    },
    SubmitApprovedOrder(Box<ApprovedOrder>),
    RejectedByRiskGate(RiskRejection),
}

/// Concrete exchange action plan emitted by `plan_live_buy_action` for Canary/Live dispatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveBuyAction {
    NoOp(String),
    CancelOrder {
        lot_id: i64,
        client_order_id: String,
        reason: String,
    },
    ReplaceOrder {
        cancel_lot_id: i64,
        cancel_client_order_id: String,
        approved: Box<ApprovedOrder>,
    },
    PlaceOrder(Box<ApprovedOrder>),
}

/// Strategy providers for one model logic (signal + spacing + optional sizing + TP policy).
struct ModelProviders {
    signal: Box<dyn SignalProvider>,
    spacing: Box<dyn SpacingProvider>,
    size: Option<Box<dyn SizeProvider>>,
    tp_policy: DynamicTpPolicy,
}

fn build_model_providers(config: &RuntimeConfig) -> Result<ModelProviders, String> {
    let signal = create_signal_provider(&config.signal_spec).map_err(|e| e.to_string())?;
    let spacing = create_spacing_provider(&config.spacing_spec).map_err(|e| e.to_string())?;
    let tp_spec = if config.tp_spec.trim().is_empty() {
        "net_dyn"
    } else {
        config.tp_spec.as_str()
    };
    let tp_policy = create_tp_policy(tp_spec).map_err(|e| e.to_string())?;
    let size = match config.size_spec.as_deref().map(str::trim) {
        Some(spec) if !spec.is_empty() => {
            Some(create_size_provider(spec).map_err(|e| e.to_string())?)
        }
        _ => None,
    };
    Ok(ModelProviders {
        signal,
        spacing,
        size,
        tp_policy,
    })
}

/// An inactive-but-warm model kept in lock-step with closed bars so switching is instant and
/// inherited lots of that model keep their own TP logic.
struct StandbyModel {
    model: StrategyModel,
    providers: ModelProviders,
    last_signal: SignalValue,
}

/// Time-decay TP repricing cadence (8h funding-bucket refresh for `net_decay`; 1h hourly ratchet-down for `net_vdecay`).
const DECAY_REPRICE_BUCKET_MS: i64 = 8 * 3_600_000;
const VDECAY_REPRICE_BUCKET_MS: i64 = 3_600_000;
pub(crate) const PROGRESSIVE_HISTORY_BARS: usize =
    trading_core::DepthProgressiveSize::DEFAULT_LOOKBACK_BARS as usize;

fn valid_minute(bar: &Bar) -> bool {
    bar.open_time_ms >= 0
        && bar.open_time_ms.checked_add(59_999) == Some(bar.close_time_ms)
        && [bar.open, bar.high, bar.low, bar.close]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
        && bar.high >= bar.open.max(bar.close)
        && bar.low <= bar.open.min(bar.close)
}

/// Core event-driven Plan Z1 engine backed by `trading-core`, `risk-gate`, and `ledger-store`.
pub struct Z1RuntimeEngine {
    pub config: RuntimeConfig,
    pub filters: SymbolFilters,
    pub ledger: Arc<LedgerStore>,
    signal: Box<dyn SignalProvider>,
    spacing: Box<dyn SpacingProvider>,
    /// Optional level/depth-aware sizing (e.g. B-529 `size_prog_0.015_0.05`); `None` = fixed `base_order_qty`.
    size: Option<Box<dyn SizeProvider>>,
    tp_policy: DynamicTpPolicy,
    /// Active selectable model (`None` for non-switchable slots such as SOL B-428).
    active_model: Option<StrategyModel>,
    configured: bool,
    pub(crate) settings_saved: bool,
    pub(crate) manual_kill_saved: bool,
    standby: Vec<StandbyModel>,
    /// Shared cross-engine exposure book for the portfolio 5x guard.
    pub portfolio_book: Arc<PortfolioExposureBook>,
    /// Shared unbiased `exchange_server_ms - local_utc_ms` offset for clock-skew-safe freshness checks.
    pub(crate) clock_offset_ms: Arc<AtomicI64>,
    pub last_account_ms: i64,
    /// Key under which this engine publishes its exposure (engine id).
    pub exposure_key: String,
    /// Last known real account equity (USD) from the venue (0 = unknown).
    pub portfolio_equity_usd: f64,
    last_decay_bucket: Option<i64>,
    pub telemetry: RuntimeTelemetry,
    pub(crate) buy_submit_error: Option<String>,
    /// Active BUY cancel/replace errors keyed by `lot_id`; auto-cleared once the lot is
    /// resolved (canceled, filled, or confirmed resting cleanly) while permanent audit logs remain.
    pub(crate) buy_cancel_errors: BTreeMap<i64, String>,
    pub(crate) partial_cancel_attempt: Option<(i64, std::time::Instant)>,
    /// Tracks unacknowledged `OPEN_BUY` lots returning persistent `Ok(None)` (`-2013`):
    /// `lot_id -> (consecutive_misses, first_miss_ms)`.
    pub(crate) unacked_buy_missing: BTreeMap<i64, (u32, i64)>,
    pub(crate) tp_submit_errors: BTreeMap<i64, String>,
    pub(crate) tp_retry_after_ms: BTreeMap<i64, i64>,
    pub(crate) tp_check_retry_ms: i64,
    // Reconciliation must not check a just-reserved TP before the submit has returned.
    pub(crate) tp_dispatch_gate: Arc<tokio::sync::RwLock<()>>,
    pub portfolio_cash_usd: Decimal,
    pub portfolio_uni_mmr: Decimal,
    pub long_put_coverage_qty: Decimal,
    pub long_put_markup_strike: Option<Decimal>,
    pub surface_sanity_ok: bool,
    // Present only for a pause raised by the stale-feed watchdog.
    feed_recovery: Option<FeedRecovery>,
    last_shadow_buy_sig: Option<(Decimal, Decimal)>,
    last_eq_snap_check_ms: i64,
    last_eq_snap_price: f64,
    order_send_count: u64,
    order_cancel_count: u64,
    candles_1m: VecDeque<Bar>,
    // The chart retains only 1,500 bars; the progressive sizing provider retains 30 days.
    consecutive_closed_1m: usize,
    forming_bar_1m: Option<Bar>,
    pub order_book: OrderBookSnapshot,
}

impl Z1RuntimeEngine {
    pub fn new(
        mut config: RuntimeConfig,
        mut filters: SymbolFilters,
        ledger: Arc<LedgerStore>,
    ) -> Result<Self, String> {
        let mut configured = true;
        if config.is_extra_eth() {
            if ledger.bot_prefix() != config.client_prefix {
                return Err("ETH slot and ledger have different owners".into());
            }
            config.start_paused = true;
            let cap = ledger
                .get_meta("eth_max_qty", "")
                .map_err(|e| e.to_string())?;
            configured = !cap.is_empty();
            if configured {
                let saved = ledger
                    .get_meta("active_model", "")
                    .map_err(|e| e.to_string())?;
                let model = if let Some(m) = StrategyModel::parse(&saved) {
                    m
                } else if StrategyModel::is_retired_eth_model(&saved) {
                    let has_pending_buy = !ledger
                        .list_lots(Some(&[LotStatus::OpenBuy]))
                        .map_err(|e| e.to_string())?
                        .is_empty();
                    if has_pending_buy {
                        return Err(format!(
                            "Cannot auto-migrate retired ETH slot model {saved:?} with pending BUY"
                        ));
                    }
                    ledger
                        .set_meta("active_model", StrategyModel::B560.tag())
                        .map_err(|e| e.to_string())?;
                    StrategyModel::B560
                } else {
                    return Err("Unknown ETH slot model".into());
                };
                model.apply(&mut config);
                config.max_open_qty = Decimal::from_str(&cap)
                    .ok()
                    .filter(|n| *n > Decimal::ZERO)
                    .ok_or("Invalid saved ETH cap")?;
                config.initial_capital_usdc =
                    ledger.get_capital_base_usdc().map_err(|e| e.to_string())?;
                if config.initial_capital_usdc < 1.0 {
                    return Err("Invalid saved capital for ETH bot".into());
                }
            } else if ledger.lot_count().map_err(|e| e.to_string())? != 0 {
                return Err("Unconfigured ETH slot has existing lots".into());
            }
        }
        let settings_saved = configured && SavedSettings::restore(&mut config, &ledger)?;
        if configured && !config.is_extra_eth() {
            let raw_o12 = ledger
                .get_meta(&o12_cap_key(&config), "")
                .map_err(|e| e.to_string())?;
            if !raw_o12.is_empty() {
                let parsed = Decimal::from_str(raw_o12.trim())
                    .map_err(|e| format!("Cannot read saved O12 loss cap: {e}"))?;
                config.max_portfolio_loss_usd = validate_o12_loss_cap(parsed)
                    .map_err(|e| format!("Invalid saved O12 loss cap: {e}"))?;
            }
        }
        let manual_kill = if configured {
            let value = ledger
                .get_meta(&profile_key(&config, "manual_kill"), "")
                .map_err(|e| e.to_string())?;
            if value.is_empty() {
                None
            } else {
                Some(
                    serde_json::from_str::<KillSwitchState>(&value)
                        .map_err(|e| format!("Cannot read saved manual kill switch: {e}"))?,
                )
            }
        } else {
            None
        };
        if config.product_type.is_coin_m() && !filters.product_type.is_coin_m() {
            filters.product_type = config.product_type;
        }
        let ModelProviders {
            signal,
            spacing,
            size,
            tp_policy,
        } = build_model_providers(&config)?;
        let active_model = config.active_eth_model();
        if let Some(model) = active_model.filter(|m| m.uses_model_sizing()) {
            let mult_dec = quantize_size_multiplier(config.size_multiplier).unwrap_or(Decimal::ONE);
            config.size_multiplier = mult_dec.to_f64().unwrap_or(1.0);
            config.max_order_qty = model
                .scaled_model_order_range(mult_dec, filters.step_size)
                .map(|r| *r.end());
        } else {
            config.size_multiplier = 1.0;
        }
        let mut standby = Vec::new();
        if let Some(active) = active_model {
            for m in StrategyModel::ALL.into_iter().filter(|m| *m != active) {
                let mut cfg = config.clone();
                m.apply(&mut cfg);
                standby.push(StandbyModel {
                    model: m,
                    providers: build_model_providers(&cfg)?,
                    last_signal: SignalValue::Neutral,
                });
            }
        }
        let exposure_key = if config.is_extra_eth() {
            config.client_prefix.clone()
        } else {
            config.symbol.to_ascii_lowercase()
        };
        let init_spacing = spacing.current_spacing_pct(0.0);
        let init_tp_pct = match config.tp_mode {
            TpMode::NetDyn => tp_policy.target_net_pct(init_spacing, 0.0, 0.0),
            TpMode::Fixed => config.tp_net_pct.to_f64().unwrap_or(1.5),
        };
        let telemetry = RuntimeTelemetry {
            mode: config.mode,
            kill_switch: manual_kill.unwrap_or(KillSwitchState::Normal),
            running: !config.start_paused
                && matches!(config.mode, ExecutionMode::Shadow | ExecutionMode::Paper),
            spacing_pct: init_spacing,
            effective_tp_pct: init_tp_pct,
            next_order_qty: if size.is_some() {
                0.0
            } else {
                config.base_order_qty.to_f64().unwrap_or(0.012)
            },
            active_model: active_model
                .map(|m| m.label().to_string())
                .unwrap_or_default(),
            ..RuntimeTelemetry::default()
        };
        Ok(Self {
            config,
            filters,
            ledger,
            signal,
            spacing,
            size,
            tp_policy,
            active_model,
            configured,
            settings_saved,
            manual_kill_saved: manual_kill.is_some(),
            standby,
            portfolio_book: Arc::default(),
            clock_offset_ms: Arc::new(AtomicI64::new(0)),
            last_account_ms: 0,
            exposure_key,
            portfolio_equity_usd: 0.0,
            last_decay_bucket: None,
            buy_submit_error: None,
            buy_cancel_errors: BTreeMap::new(),
            partial_cancel_attempt: None,
            unacked_buy_missing: BTreeMap::new(),
            tp_submit_errors: BTreeMap::new(),
            tp_retry_after_ms: BTreeMap::new(),
            tp_check_retry_ms: 0,
            tp_dispatch_gate: Arc::default(),
            portfolio_cash_usd: if telemetry.mode.sends_live_orders() {
                Decimal::ZERO
            } else {
                Decimal::from(1000)
            },
            portfolio_uni_mmr: if telemetry.mode.sends_live_orders() {
                Decimal::ZERO
            } else {
                Decimal::from(10)
            },
            telemetry,
            long_put_coverage_qty: Decimal::ZERO,
            long_put_markup_strike: None,
            surface_sanity_ok: true,
            feed_recovery: None,
            last_shadow_buy_sig: None,
            last_eq_snap_check_ms: 0,
            last_eq_snap_price: 0.0,
            order_send_count: 0,
            order_cancel_count: 0,
            candles_1m: VecDeque::with_capacity(1536),
            consecutive_closed_1m: 0,
            forming_bar_1m: None,
            order_book: OrderBookSnapshot::default(),
        })
    }

    /// Update the cached L2 order book snapshot from REST warmup or `depth20@500ms` WS.
    pub fn on_order_book(&mut self, ob: OrderBookSnapshot) {
        if !ob.bids.is_empty() || !ob.asks.is_empty() {
            self.order_book = ob;
        }
    }

    /// Aggregate stored closed 1m bars + live forming tick bar into `1m`, `5m`, `15m`, or `30m` OHLCV candles.
    #[must_use]
    pub fn aggregated_candles(&self, tf_minutes: i64, limit: usize) -> Vec<Bar> {
        let tf = match tf_minutes {
            5 => 5,
            15 => 15,
            30 => 30,
            _ => 1,
        };
        let bucket_ms = tf * 60_000;
        let mut out: Vec<Bar> = Vec::with_capacity(self.candles_1m.len() / (tf as usize) + 2);

        let push_bar = |acc: &mut Vec<Bar>, bar: &Bar| {
            let b_open = (bar.open_time_ms / bucket_ms) * bucket_ms;
            if let Some(last) = acc.last_mut() {
                if last.open_time_ms == b_open {
                    last.high = last.high.max(bar.high);
                    last.low = last.low.min(bar.low);
                    last.close = bar.close;
                    last.volume += bar.volume;
                    last.close_time_ms = last.close_time_ms.max(bar.close_time_ms);
                    return;
                }
            }
            acc.push(Bar {
                open_time_ms: b_open,
                open: bar.open,
                high: bar.high,
                low: bar.low,
                close: bar.close,
                volume: bar.volume,
                close_time_ms: b_open + bucket_ms - 1,
            });
        };

        for b in &self.candles_1m {
            push_bar(&mut out, b);
        }
        if let Some(ref forming) = self.forming_bar_1m {
            if self
                .candles_1m
                .back()
                .is_none_or(|last| forming.open_time_ms > last.open_time_ms)
            {
                push_bar(&mut out, forming);
            }
        }
        let max_len = limit.clamp(10, 500);
        if out.len() > max_len {
            out.drain(..out.len() - max_len);
        }
        out
    }

    fn update_forming_bar(&mut self, mid_f: f64, now_ms: i64) {
        if mid_f <= 0.0 || !mid_f.is_finite() {
            return;
        }
        let cur_open = (now_ms / 60_000) * 60_000;
        match &mut self.forming_bar_1m {
            Some(b) if b.open_time_ms == cur_open => {
                b.high = b.high.max(mid_f);
                b.low = b.low.min(mid_f);
                b.close = mid_f;
            }
            slot => {
                *slot = Some(Bar {
                    open_time_ms: cur_open,
                    open: mid_f,
                    high: mid_f,
                    low: mid_f,
                    close: mid_f,
                    volume: 0.0,
                    close_time_ms: cur_open + 59_999,
                });
            }
        }
    }

    pub fn record_order_send_ms(&mut self, ms: f64) {
        let clamped = ms.max(0.0);
        self.telemetry.last_order_send_ms = clamped;
        self.order_send_count = self.order_send_count.saturating_add(1);
        let n = self.order_send_count as f64;
        self.telemetry.avg_order_send_ms += (clamped - self.telemetry.avg_order_send_ms) / n;
    }

    pub fn record_order_cancel_ms(&mut self, ms: f64) {
        let clamped = ms.max(0.0);
        self.telemetry.last_order_cancel_ms = clamped;
        self.order_cancel_count = self.order_cancel_count.saturating_add(1);
        let n = self.order_cancel_count as f64;
        self.telemetry.avg_order_cancel_ms += (clamped - self.telemetry.avg_order_cancel_ms) / n;
    }

    pub fn refresh_dynamic_tp(&mut self) {
        let inv_ratio = self.current_inventory_ratio();
        let cur_sp = self.spacing.current_spacing_pct(inv_ratio);
        self.telemetry.spacing_pct = cur_sp;
        self.telemetry.effective_tp_pct = match self.config.tp_mode {
            TpMode::NetDyn => self.tp_policy.target_net_pct(cur_sp, inv_ratio, 0.0),
            TpMode::Fixed => self.config.tp_net_pct.to_f64().unwrap_or(1.5),
        };
    }

    /// Canonical ledger model spec for order tagging (`B-560` uses its full spec so ETH `B560`
    /// never collides with COIN-M SOL `B428`).
    #[must_use]
    pub fn active_ledger_model_spec(&self) -> &str {
        match self.active_model {
            Some(m) => m.ledger_model_spec(),
            None => self.config.signal_spec.as_str(),
        }
    }

    /// A known entry tag survives switching models and recovering an orphan after a restart.
    pub(crate) fn entry_model_spec<'a>(&self, cid: &str, fallback: &'a str) -> &'a str {
        if let Some(m) = StrategyModel::from_entry_id(cid, &self.config.client_prefix) {
            return m.ledger_model_spec();
        }
        if let Some((raw_tag, _)) = cid
            .strip_prefix(&self.config.client_prefix)
            .and_then(|s| s.strip_prefix('_'))
            .and_then(|s| s.split_once('_'))
        {
            match raw_tag.trim().to_ascii_uppercase().as_str() {
                "280" | "B280" | "B-280" => return "B280",
                "529" | "B529" | "B-529" => return "B529",
                "129" | "B129" | "B-129" => return "B129",
                "179" | "B179" | "B-179" => return "B179",
                "927" | "B927" | "B-927" => return "B927",
                _ => {}
            }
        }
        fallback
    }

    fn lot_model_tag(&self, lot: &LotRecord) -> String {
        LedgerStore::model_tag(self.entry_model_spec(&lot.client_buy_id, &lot.model_spec))
    }

    pub fn format_tp_client_id(&self, lot_id: i64, tp_px: Decimal) -> String {
        let tag = self.ledger.get_lot(lot_id).ok().flatten().map_or_else(
            || LedgerStore::model_tag(self.active_ledger_model_spec()),
            |lot| self.lot_model_tag(&lot),
        );
        let norm = tp_px.normalize().to_string().replace('.', "p");
        let cid = format!("{}_{}_X{norm}_TP{lot_id}", self.config.client_prefix, tag);
        if cid.len() <= 36 {
            cid
        } else {
            format!("{}_TP{lot_id}", self.config.client_prefix)
                .chars()
                .take(36)
                .collect()
        }
    }

    #[must_use]
    pub fn order_instrument(&self) -> OrderInstrument {
        match self.filters.product_type {
            ProductType::UsdM => OrderInstrument::FuturesLinear,
            ProductType::CoinM { contract_size_usd } => {
                OrderInstrument::FuturesInverse { contract_size_usd }
            }
        }
    }

    #[must_use]
    pub fn build_risk_policy(&self) -> RiskPolicy {
        let eff_cap = self.config.effective_max_open_qty();
        let max_order_qty = self
            .active_model()
            .and_then(|model| {
                let mult = quantize_size_multiplier(self.config.size_multiplier)?;
                model
                    .scaled_model_order_range(mult, self.filters.step_size)
                    .map(|range| *range.end())
            })
            .or(self.config.max_order_qty)
            .unwrap_or_else(|| eff_cap.max(Decimal::new(20, 2)));
        RiskPolicy {
            symbol: self.config.symbol.clone(),
            client_prefix: self.config.client_prefix.clone(),
            zone_low: self.config.zone_low,
            zone_high: self.config.zone_high,
            max_open_qty: eff_cap,
            max_order_qty,
            max_portfolio_loss_usd: self.config.max_portfolio_loss_usd,
            max_carry_wing_loss_usd: Decimal::from(100),
            min_unimmr: Decimal::new(25, 1), // 2.50
            min_available_usd: Decimal::from(50),
            max_feed_stale_ms: self.config.max_feed_stale_ms,
            max_spread_bps: self.config.max_spread_bps,
            enforce_long_put_markup: self.config.enforce_long_put_markup,
            require_armed_signal_for_buy: true,
        }
    }

    /// Only the manual dashboard control persists. Automatic safety events use set_kill_switch.
    pub(crate) fn set_manual_kill_switch(
        &mut self,
        state: KillSwitchState,
        reason: &str,
    ) -> Result<(), String> {
        let value = serde_json::to_string(&state).map_err(|e| e.to_string())?;
        if let Err(err) = self
            .ledger
            .set_meta(&profile_key(&self.config, "manual_kill"), &value)
        {
            // Never let a storage fault prevent a stronger emergency stop or clear a pause.
            if state == KillSwitchState::HardKillAll
                || (state == KillSwitchState::SoftKillCarry
                    && self.telemetry.kill_switch != KillSwitchState::HardKillAll)
            {
                self.set_kill_switch(state, reason);
            }
            return Err(format!(
                "Cannot save manual kill switch. Check current state: {err}"
            ));
        }
        self.manual_kill_saved = true;
        self.set_kill_switch(state, reason);
        Ok(())
    }

    pub fn set_kill_switch(&mut self, state: KillSwitchState, reason: &str) {
        self.feed_recovery = None;
        self.telemetry.kill_switch = state;
        let _ = self.ledger.append_audit_event(
            self.config.mode.as_str(),
            "KILL_SWITCH",
            "",
            &self.config.symbol,
            &format!("{state:?}"),
            reason,
            "{}",
        );
        let _ = self.ledger.log_event(
            "WARN",
            "KILL_SWITCH",
            &format!("Kill switch -> {state:?}: {reason}"),
        );
    }

    /// Allow a 30s delivery delay at a minute boundary. A known gap resets the count immediately.
    #[must_use]
    pub fn model_history_ready(&self, now_ms: i64) -> bool {
        self.consecutive_closed_1m >= PROGRESSIVE_HISTORY_BARS
            && self
                .candles_1m
                .back()
                .is_some_and(|bar| (1..=90_000).contains(&now_ms.saturating_sub(bar.close_time_ms)))
    }

    /// Compatibility for clients that predate the shared B-280/B-529 history check.
    #[must_use]
    pub fn b529_history_ready(&self, now_ms: i64) -> bool {
        self.model_history_ready(now_ms)
    }

    /// Number of consecutive minutes to fetch before the next WS bar or on reconnect.
    pub(crate) fn missing_history_before(&self, cutoff_ms: i64) -> usize {
        if self.active_model.is_none() {
            return 0;
        }
        if self.consecutive_closed_1m < PROGRESSIVE_HISTORY_BARS {
            return PROGRESSIVE_HISTORY_BARS;
        }
        let last = self.telemetry.last_bar_open_ms;
        let missing = cutoff_ms.saturating_sub(last) / 60_000 - 1;
        missing.clamp(0, PROGRESSIVE_HISTORY_BARS as i64) as usize
    }

    /// Batch REST ingestion uses the request start time, never the response time: the last
    /// candle may have been forming on the first page of a multi-page fetch.
    pub(crate) fn ingest_history(&mut self, bars: &[Bar], cutoff_ms: i64) -> usize {
        let Some(end) = bars.iter().rposition(|bar| bar.close_time_ms < cutoff_ms) else {
            return 0;
        };
        let mut closed = &bars[..=end];
        // If the warmup was short or a past gap was already consumed, re-seed both providers
        // only from a complete, ordered window. Never rewind to a stale REST response.
        if closed.len() >= PROGRESSIVE_HISTORY_BARS
            && !self.candles_1m.is_empty()
            && self.missing_history_before(cutoff_ms) == PROGRESSIVE_HISTORY_BARS
        {
            let window = &closed[closed.len() - PROGRESSIVE_HISTORY_BARS..];
            if bars[end].open_time_ms < self.telemetry.last_bar_open_ms
                || !window.iter().all(valid_minute)
                || !window
                    .windows(2)
                    .all(|w| w[1].open_time_ms - w[0].open_time_ms == 60_000)
            {
                return 0;
            }
            closed = window;
            self.candles_1m.clear();
            self.consecutive_closed_1m = 0;
            self.signal.reset();
            self.spacing.reset();
            if let Some(size) = self.size.as_mut() {
                size.reset();
            }
            for sb in &mut self.standby {
                sb.providers.signal.reset();
                sb.providers.spacing.reset();
                if let Some(size) = sb.providers.size.as_mut() {
                    size.reset();
                }
            }
        }
        let mut fed = 0;
        for bar in closed {
            if bar.close_time_ms < cutoff_ms && self.append_closed_bar(bar) {
                fed += 1;
            }
        }
        if fed > 0 {
            self.refresh_closed_bar_state();
        }
        fed
    }

    /// Feed active and standby models exactly once for each closed minute.
    pub fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue {
        let started = Instant::now();
        if self.append_closed_bar(bar) {
            self.refresh_closed_bar_state();
            self.record_processing_latency_ms(started.elapsed().as_secs_f64() * 1000.0);
        }
        self.current_signal_value()
    }

    fn append_closed_bar(&mut self, bar: &Bar) -> bool {
        if !valid_minute(bar) {
            return false;
        }
        if let Some(last) = self.candles_1m.back() {
            if bar.open_time_ms <= last.open_time_ms {
                return false;
            }
            if bar.open_time_ms - last.open_time_ms != 60_000 {
                self.consecutive_closed_1m = 0;
            }
        }
        self.consecutive_closed_1m = (self.consecutive_closed_1m + 1).min(PROGRESSIVE_HISTORY_BARS);
        self.candles_1m.push_back(*bar);
        while self.candles_1m.len() > 1500 {
            self.candles_1m.pop_front();
        }
        if self
            .forming_bar_1m
            .as_ref()
            .is_some_and(|f| f.open_time_ms <= bar.open_time_ms)
        {
            self.forming_bar_1m = None;
        }
        let sig = self.signal.on_closed_bar(bar);
        self.spacing.on_closed_bar(bar);
        if let Some(size) = self.size.as_mut() {
            size.on_closed_bar(bar);
        }
        for sb in &mut self.standby {
            sb.last_signal = sb.providers.signal.on_closed_bar(bar);
            sb.providers.spacing.on_closed_bar(bar);
            if let Some(size) = sb.providers.size.as_mut() {
                size.on_closed_bar(bar);
            }
        }
        self.telemetry.signal_value = sig.as_i8();
        true
    }

    fn refresh_closed_bar_state(&mut self) {
        let bar = self
            .candles_1m
            .back()
            .expect("just appended a closed minute");
        self.telemetry.last_bar_open_ms = bar.open_time_ms;
        self.telemetry.last_bar_open_utc = DateTime::from_timestamp_millis(bar.open_time_ms)
            .map(|dt| dt.to_rfc3339_opts(SecondsFormat::Secs, true))
            .unwrap_or_default();
        self.telemetry.last_price = bar.close;
        if self.telemetry.mark_price <= 0.0 {
            self.telemetry.mark_price = bar.close;
        }
        self.telemetry.signal_label = match self.current_signal_value() {
            SignalValue::Armed => "ARMED (+1)".into(),
            SignalValue::Paused => "PAUSED (-1)".into(),
            SignalValue::Neutral => "NEUTRAL (0)".into(),
        };
        self.refresh_dynamic_tp();
        self.telemetry.warmed_up = true;
    }

    fn record_processing_latency_ms(&mut self, elapsed_ms: f64) {
        let clamped = elapsed_ms.max(0.0);
        self.telemetry.last_loop_ms = clamped;
        self.telemetry.fast_poll_ms = if self.telemetry.fast_poll_ms <= 0.0 {
            clamped
        } else {
            0.85 * self.telemetry.fast_poll_ms + 0.15 * clamped
        };
    }

    /// Base (pre-min-notional) entry quantity for a BUY at `level_px`.
    ///
    /// - Without a SizeProvider: the fixed `base_order_qty`.
    /// - With a SizeProvider: `round_down(size.compute(level_px, open/cap), step)`, clipped to the
    ///   remaining cap headroom and `max_order_qty` (mirrors Python `_place_buy_batch` sizing).
    fn entry_base_qty(&self, level_px: Decimal, bot_open_qty: f64) -> Decimal {
        let Some(size) = self.size.as_ref() else {
            return self.config.base_order_qty;
        };
        let cap = self.config.effective_max_open_qty();
        let cap_f = cap.to_f64().unwrap_or(1.0).max(1e-9);
        let inv_ratio = (bot_open_qty / cap_f).clamp(0.0, 1.0);
        let mult_dec =
            quantize_size_multiplier(self.config.size_multiplier).unwrap_or(Decimal::ONE);
        let mult_f = mult_dec.to_f64().unwrap_or(1.0);
        let raw = size.compute_order_qty(level_px.to_f64().unwrap_or(0.0), inv_ratio) * mult_f;
        let raw_d = Decimal::from_str(&format!("{raw:.6}")).unwrap_or(self.config.base_order_qty);
        let open_d = Decimal::from_str(&format!("{bot_open_qty:.6}")).unwrap_or(Decimal::ZERO);
        let headroom = (cap - open_d).max(Decimal::ZERO);
        let mut q = raw_d.min(headroom);
        let effective_max_q = self
            .active_model()
            .and_then(|model| {
                model
                    .scaled_model_order_range(mult_dec, self.filters.step_size)
                    .map(|range| *range.end())
            })
            .or(self.config.max_order_qty);
        if let Some(max_q) = effective_max_q {
            q = q.min(max_q);
        }
        round_down(q, self.filters.step_size).unwrap_or(Decimal::ZERO)
    }

    /// Selectable models for this slot (`[]` when switching is not supported).
    #[must_use]
    pub fn available_models(&self) -> Vec<StrategyModel> {
        if self.active_model.is_some() {
            StrategyModel::ALL.to_vec()
        } else {
            Vec::new()
        }
    }

    #[must_use]
    pub const fn active_model(&self) -> Option<StrategyModel> {
        self.active_model
    }

    #[must_use]
    pub const fn is_configured(&self) -> bool {
        self.configured
    }

    /// Only the explicit setup action can activate an unused, already-warmed slot.
    /// The per-engine lock is held throughout and setup never starts the engine.
    pub(crate) fn configure_eth_bot(
        &mut self,
        target: StrategyModel,
        cap: Decimal,
        capital: f64,
    ) -> Result<(), String> {
        if self.configured || !self.config.is_extra_eth() || self.telemetry.running {
            return Err("Select an unused ETH bot".into());
        }
        if cap <= Decimal::ZERO || !capital.is_finite() || capital < 1.0 {
            return Err("Invalid cap or capital".into());
        }
        let current = self.active_model.ok_or("No ETH strategy loaded")?;
        let swap = if target != current {
            Some(
                self.standby
                    .iter()
                    .position(|s| s.model == target)
                    .ok_or("Strategy unavailable")?,
            )
        } else {
            None
        };
        self.ledger
            .allocate_eth_bot(target.tag(), &cap.to_string(), capital)
            .map_err(|e| e.to_string())?;
        self.config.max_open_qty = cap;
        self.config.initial_capital_usdc = capital;
        self.configured = true;
        if let Some(idx) = swap {
            self.swap_model_providers(current, target, idx);
        }
        self.refresh_dynamic_tp();
        Ok(())
    }

    /// Resume a previously archived model ledger onto an unconfigured secondary ETH slot.
    pub(crate) fn resume_eth_bot_from_archive(
        &mut self,
        archive_db_path: &std::path::Path,
        target: StrategyModel,
        cap: Decimal,
        capital: f64,
    ) -> Result<(), String> {
        if self.configured || !self.config.is_extra_eth() || self.telemetry.running {
            return Err("Select an unused ETH slot to resume archived history".into());
        }
        if cap <= Decimal::ZERO || !capital.is_finite() || capital < 1.0 {
            return Err("Invalid cap or capital".into());
        }
        let current = self.active_model.ok_or("No ETH strategy loaded")?;
        let swap = if target != current {
            Some(
                self.standby
                    .iter()
                    .position(|s| s.model == target)
                    .ok_or("Strategy unavailable")?,
            )
        } else {
            None
        };
        self.ledger
            .restore_from_archive(archive_db_path, target.tag(), &cap.to_string(), capital)
            .map_err(|e| e.to_string())?;
        self.config.max_open_qty = cap;
        self.config.initial_capital_usdc = capital;
        self.config.drain_only = false;
        self.telemetry.drain_only = false;
        self.configured = true;
        if let Some(idx) = swap {
            self.swap_model_providers(current, target, idx);
        }
        self.refresh_dynamic_tp();
        Ok(())
    }

    /// Toggle Drain-Only mode: stops new BUY placements and cancels resting OPEN_BUY while
    /// preserving protective TP management until all inventory closes cleanly.
    pub(crate) fn set_drain_only(&mut self, enabled: bool) {
        self.config.drain_only = enabled;
        self.telemetry.drain_only = enabled;
        if enabled {
            self.telemetry.entry_gate_reason = "DRAIN_ONLY".into();
        }
        let _ = self.ledger.log_event(
            "INFO",
            if enabled {
                "DRAIN_ONLY_ON"
            } else {
                "DRAIN_ONLY_OFF"
            },
            if enabled {
                "Drain-Only enabled: blocking new BUY orders while letting open TPs close"
            } else {
                "Drain-Only cleared: normal BUY entries re-enabled when running"
            },
        );
    }

    /// Set or clear the optional per-sleeve O12 worst-case loss ceiling (`<= Master O12`).
    pub(crate) fn set_sleeve_o12_cap(&mut self, cap: Option<Decimal>) -> Result<(), String> {
        let validated = match cap {
            Some(raw) => Some(validate_o12_loss_cap(raw)?),
            None => None,
        };
        self.config.sleeve_o12_loss_cap_usd = validated;
        Ok(())
    }

    /// Safely archive and recycle a configured secondary ETH slot back to an unused warm slot.
    /// Keeps warmed 1m candles and strategy providers in memory so re-allocation is instant.
    pub(crate) fn retire_eth_bot(
        &mut self,
        archive_label: &str,
    ) -> Result<std::path::PathBuf, String> {
        if !self.config.is_extra_eth() {
            return Err("ไม่สามารถปลดระวางบอทหลักได้".into());
        }
        if !self.configured {
            return Err("บอท ETH ช่องนี้ยังไม่ได้ตั้งค่า".into());
        }
        if self.telemetry.running {
            return Err("กรุณาหยุดบอทก่อนปลดระวาง".into());
        }
        let backup_path = self
            .ledger
            .retire_eth_bot(archive_label)
            .map_err(|e| e.to_string())?;

        let defaults = RuntimeConfig::eth_b560_usdm_default();
        self.config.zone_low = defaults.zone_low;
        self.config.zone_high = defaults.zone_high;
        self.config.max_open_qty = defaults.max_open_qty;
        self.config.base_order_qty = defaults.base_order_qty;
        self.config.auto_min_notional = defaults.auto_min_notional;
        self.config.min_notional_usdc = defaults.min_notional_usdc;
        self.config.tp_mode = defaults.tp_mode;
        self.config.tp_net_pct = defaults.tp_net_pct;
        self.config.tp_fee_buffer_pct = defaults.tp_fee_buffer_pct;
        self.config.poll_interval_sec = defaults.poll_interval_sec;
        self.config.initial_capital_usdc = 0.0;
        self.config.size_multiplier = 1.0;
        self.config.start_paused = true;
        self.config.drain_only = false;
        self.config.sleeve_o12_loss_cap_usd = None;
        if let Some(model) = self.active_model {
            model.apply(&mut self.config);
        }

        self.configured = false;
        self.settings_saved = false;
        self.manual_kill_saved = false;
        self.telemetry.running = false;
        self.telemetry.drain_only = false;
        self.telemetry.kill_switch = KillSwitchState::Normal;
        self.telemetry.entry_gate_reason = "UNCONFIGURED".into();
        self.telemetry.next_target_buy_price = 0.0;
        self.telemetry.next_order_qty = 0.0;
        self.telemetry.last_error.clear();
        self.telemetry.shadow_would_buy_count = 0;
        self.telemetry.shadow_would_tp_count = 0;
        self.telemetry.risk_rejections_count = 0;
        self.buy_submit_error = None;
        self.buy_cancel_errors.clear();
        self.partial_cancel_attempt = None;
        self.unacked_buy_missing.clear();
        self.tp_submit_errors.clear();
        self.tp_retry_after_ms.clear();
        self.tp_check_retry_ms = 0;
        self.feed_recovery = None;
        self.last_decay_bucket = None;
        self.last_shadow_buy_sig = None;
        self.last_eq_snap_check_ms = 0;
        self.last_eq_snap_price = 0.0;

        self.portfolio_book.publish(
            &self.exposure_key,
            &self.config.symbol,
            0.0,
            BTreeMap::new(),
        );
        self.portfolio_book.register_eth_ledger(
            &self.exposure_key,
            Arc::clone(&self.ledger),
            self.config.zone_low,
        );
        self.refresh_dynamic_tp();
        Ok(backup_path)
    }

    /// Validate and save before committing any configuration changes in memory.
    pub(crate) fn save_settings(&mut self, next: &RuntimeConfig) -> Result<(), String> {
        if !self.configured || next.max_open_qty <= Decimal::ZERO {
            return Err("Invalid bot or cap".into());
        }
        let saved = SavedSettings::from_config(next);
        saved.validate(self.config.is_extra_eth())?;
        let key = profile_key(&self.config, "settings");
        let value = serde_json::to_string(&saved).map_err(|e| e.to_string())?;
        let update_cap =
            self.config.is_extra_eth() && next.max_open_qty != self.config.max_open_qty;
        let previous = if update_cap {
            Some(self.ledger.get_meta(&key, "").map_err(|e| e.to_string())?)
        } else {
            None
        };
        self.ledger
            .set_meta(&key, &value)
            .map_err(|e| e.to_string())?;
        if let Some(previous) = previous {
            if let Err(err) = self
                .ledger
                .set_meta("eth_max_qty", &next.max_open_qty.to_string())
            {
                self.ledger.set_meta(&key, &previous).map_err(|rollback| {
                    format!("Cannot save ETH cap: {err}. Settings rollback failed: {rollback}")
                })?;
                return Err(err.to_string());
            }
        }
        self.settings_saved = true;
        Ok(())
    }

    /// Persist a validated O12 worst-case loss budget (`max_portfolio_loss_usd`) on the owning
    /// ledger (primary ETH ledger for the shared ETH pool, or the slot's own ledger for non-ETH).
    pub(crate) fn save_o12_loss_cap(&mut self, cap: Decimal) -> Result<Decimal, String> {
        if !self.configured || self.config.is_extra_eth() {
            return Err(
                "O12 loss cap must be saved on the owning primary/standalone ledger".into(),
            );
        }
        let norm = validate_o12_loss_cap(cap)?;
        self.ledger
            .set_meta(&o12_cap_key(&self.config), &norm.to_string())
            .map_err(|e| e.to_string())?;
        self.config.max_portfolio_loss_usd = norm;
        Ok(norm)
    }

    /// Swap the strategy logic to `target` on the SAME portfolio (ledger, prefix, cap, zone,
    /// capital and user sizing settings are kept). Only allowed while the engine is stopped.
    pub fn switch_model(&mut self, target: StrategyModel) -> Result<(), String> {
        if !self.configured {
            return Err("Configure this ETH bot first".into());
        }
        let Some(current) = self.active_model else {
            return Err("model switching is not supported on this engine slot".into());
        };
        if current == target {
            return Ok(());
        }
        if self.telemetry.running {
            return Err("stop the bot before switching model".into());
        }
        let Some(idx) = self.standby.iter().position(|s| s.model == target) else {
            return Err(format!("model {} is not available", target.label()));
        };
        // Stopping pauses dispatch but leaves resting and in-flight entries on the ledger.
        if !self
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .map_err(|e| format!("cannot verify pending BUY orders: {e}"))?
            .is_empty()
        {
            return Err("resolve pending BUY orders and reconcile before switching model".into());
        }
        // Persist first so a write failure never leaves a different in-memory strategy active.
        self.ledger
            .set_meta("active_model", target.tag())
            .map_err(|e| format!("cannot save model selection: {e}"))?;
        self.swap_model_providers(current, target, idx);
        Ok(())
    }

    fn swap_model_providers(&mut self, current: StrategyModel, target: StrategyModel, idx: usize) {
        let incoming = self.standby.remove(idx);
        let outgoing = StandbyModel {
            model: current,
            providers: ModelProviders {
                signal: std::mem::replace(&mut self.signal, incoming.providers.signal),
                spacing: std::mem::replace(&mut self.spacing, incoming.providers.spacing),
                size: std::mem::replace(&mut self.size, incoming.providers.size),
                tp_policy: std::mem::replace(&mut self.tp_policy, incoming.providers.tp_policy),
            },
            last_signal: self.current_signal_value(),
        };
        self.standby.push(outgoing);
        target.apply(&mut self.config);
        self.active_model = Some(target);
        self.telemetry.active_model = target.label().to_string();
        self.telemetry.signal_value = incoming.last_signal.as_i8();
        self.telemetry.signal_label = match incoming.last_signal {
            SignalValue::Armed => "ARMED (+1)".into(),
            SignalValue::Paused => "PAUSED (-1)".into(),
            SignalValue::Neutral => "NEUTRAL (0)".into(),
        };
        self.refresh_dynamic_tp();
        // The progressive size is only known once the next entry level has been calculated.
        self.telemetry.next_target_buy_price = 0.0;
        self.telemetry.next_order_qty = if self.size.is_some() {
            0.0
        } else {
            self.config.base_order_qty.to_f64().unwrap_or(0.0)
        };
        let _ = self.ledger.log_event(
            "WARN",
            "MODEL_SWITCH",
            &format!(
                "Strategy model switched {} -> {} (same portfolio; inherited lots keep their own TP logic)",
                current.label(),
                target.label()
            ),
        );
    }

    /// Hours since the lot's first BUY execution (TP time-decay origin).
    fn lot_hold_hours(&self, lot: &LotRecord, now_ms: i64) -> f64 {
        let start_ms = self
            .ledger
            .first_buy_trade_ms(lot.lot_id)
            .ok()
            .flatten()
            .or_else(|| {
                DateTime::parse_from_rfc3339(&lot.created_utc)
                    .ok()
                    .map(|d| d.timestamp_millis())
                    .or_else(|| {
                        chrono::NaiveDateTime::parse_from_str(&lot.created_utc, "%Y-%m-%d %H:%M:%S")
                            .ok()
                            .map(|d| d.and_utc().timestamp_millis())
                    })
            });
        match start_ms {
            Some(s) if s > 0 && now_ms > s => (now_ms - s) as f64 / 3_600_000.0,
            _ => 0.0,
        }
    }

    /// TP policy + NET target % for a specific lot: lots opened by another (standby or retired)
    /// model keep that model's TP logic; time-decay policies use the lot's own hold time.
    fn tp_for_lot(&self, lot: &LotRecord, now_ms: i64) -> (TpMode, DynamicTpPolicy, f64) {
        let lot_tag = self.lot_model_tag(lot);
        let inv_ratio = self.current_inventory_ratio();
        if let Some(sb) = self
            .standby
            .iter()
            .find(|s| s.model.tag() == lot_tag && Some(s.model) != self.active_model)
        {
            let pol = &sb.providers.tp_policy;
            let sp = sb.providers.spacing.current_spacing_pct(inv_ratio);
            let hold = if pol.decay_halflife_hours > 0.0 {
                self.lot_hold_hours(lot, now_ms)
            } else {
                0.0
            };
            let live_sp = if pol.rho_accel_gain > 0.0 {
                Some(sp)
            } else {
                None
            };
            return (
                TpMode::NetDyn,
                pol.clone(),
                pol.target_net_pct_with_live_spacing(sp, inv_ratio, hold, live_sp),
            );
        }
        if self.config.is_eth_bot() {
            let legacy_spec = match lot_tag.as_str() {
                "B280" => Some("net_fixed_1.5"),
                "B529" => Some("net_decay_1.5_0.30_36"),
                "B129" => Some("net_fixed_4.0"),
                "B179" => Some("net_fixed_1.0"),
                "B927" => Some("net_vdecay_1.8_0.35_1.8_0.22_20"),
                _ => None,
            };
            if let Some(pol) = legacy_spec.and_then(|s| create_tp_policy(s).ok()) {
                let hold = if pol.decay_halflife_hours > 0.0 {
                    self.lot_hold_hours(lot, now_ms)
                } else {
                    0.0
                };
                let pct = pol.target_net_pct(self.telemetry.spacing_pct, inv_ratio, hold);
                return (TpMode::NetDyn, pol, pct);
            }
        }
        if self.tp_policy.decay_halflife_hours > 0.0 {
            let hold = self.lot_hold_hours(lot, now_ms);
            let live_sp = if self.tp_policy.rho_accel_gain > 0.0 {
                Some(self.telemetry.spacing_pct)
            } else {
                None
            };
            let pct = self.tp_policy.target_net_pct_with_live_spacing(
                self.telemetry.spacing_pct,
                inv_ratio,
                hold,
                live_sp,
            );
            return (TpMode::NetDyn, self.tp_policy.clone(), pct);
        }
        (
            self.config.tp_mode,
            self.tp_policy.clone(),
            self.telemetry.effective_tp_pct,
        )
    }

    /// True once per cadence bucket (1h for `net_vdecay` with `rho_accel_gain > 0`, 8h for `net_decay`).
    pub fn decay_reprice_due(&mut self, now_ms: i64) -> bool {
        let bucket_ms = if self.tp_policy.rho_accel_gain > 0.0 {
            VDECAY_REPRICE_BUCKET_MS
        } else {
            DECAY_REPRICE_BUCKET_MS
        };
        let bucket = now_ms.div_euclid(bucket_ms);
        if self.last_decay_bucket == Some(bucket) {
            return false;
        }
        self.last_decay_bucket = Some(bucket);
        true
    }

    /// Resting TPs (time-decay policies only) whose decayed target is now > 2 ticks below them.
    /// Returns `(lot_id, client_sell_id)` to cancel; the next TP sync re-posts at the decayed price.
    pub fn plan_decay_tp_reprices(&self, now_ms: i64) -> Vec<(i64, String)> {
        let open_tps = self
            .ledger
            .list_lots(Some(&[LotStatus::OpenTp]))
            .unwrap_or_default();
        let bid =
            Decimal::from_str(&format!("{:.4}", self.telemetry.best_bid)).unwrap_or(Decimal::ZERO);
        let two_ticks = (self.filters.tick_size * Decimal::from(2))
            .to_f64()
            .unwrap_or(0.0);
        let mut out = Vec::new();
        for lot in open_tps {
            if lot.client_sell_id.is_empty() || lot.tp_price <= 0.0 {
                continue;
            }
            // An untagged legacy order must never be canceled merely because the active
            // strategy changed to one that uses time decay.
            let lot_tag = self.lot_model_tag(&lot);
            if self.active_model.is_some()
                && !StrategyModel::ALL
                    .iter()
                    .any(|model| model.tag() == lot_tag)
                && !StrategyModel::is_retired_eth_model(&lot_tag)
            {
                continue;
            }
            let (mode, policy, pct) = self.tp_for_lot(&lot, now_ms);
            if policy.decay_halflife_hours <= 0.0 {
                continue;
            }
            let rem_f = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
            let (Ok(avg_entry), Ok(rem_qty), Ok(filled_buy)) = (
                Decimal::from_str(&format!("{:.4}", lot.avg_entry_price)),
                Decimal::from_str(&format!("{rem_f:.6}")),
                Decimal::from_str(&format!("{:.6}", lot.filled_buy_qty)),
            ) else {
                continue;
            };
            if rem_qty <= Decimal::ZERO || avg_entry <= Decimal::ZERO {
                continue;
            }
            let buy_fee =
                Decimal::from_str(&format!("{:.6}", lot.buy_fee_usd)).unwrap_or(Decimal::ZERO);
            let ref_bid = if bid > Decimal::ZERO { bid } else { avg_entry };
            let Ok(new_px) = compute_tp_price(
                &self.filters,
                mode,
                &policy,
                avg_entry,
                rem_qty,
                filled_buy,
                buy_fee,
                pct,
                self.config.tp_net_pct,
                self.config.tp_fee_buffer_pct,
                ref_bid,
            ) else {
                continue;
            };
            if lot.tp_price > new_px.to_f64().unwrap_or(f64::MAX) + two_ticks {
                out.push((lot.lot_id, lot.client_sell_id.clone()));
            }
        }
        out
    }

    /// USD notional of `qty` at `px` (COIN-M: contracts x contract size).
    pub(crate) fn notional_usd(&self, qty: f64, px: f64) -> f64 {
        match self
            .filters
            .product_type
            .contract_size_usd()
            .and_then(|c| c.to_f64())
        {
            Some(cs) => qty * cs,
            None => qty * px,
        }
    }

    pub(crate) fn publish_portfolio_exposure(
        &mut self,
        lots: &[LotRecord],
        mark: f64,
        now_ms: i64,
    ) {
        if !self.config.mode.sends_live_orders() {
            return;
        }
        let mut held = 0.0;
        let mut orders = BTreeMap::new();
        for lot in lots {
            match lot.status.as_str() {
                "OPEN_BUY" => {
                    orders.insert(
                        lot.client_buy_id.clone(),
                        self.notional_usd(lot.target_qty, mark.max(lot.target_buy_price)),
                    );
                }
                "HOLDING" | "OPEN_TP" => {
                    held += self.notional_usd(
                        (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0),
                        mark.max(0.0),
                    );
                }
                _ => {}
            }
        }
        self.portfolio_book
            .publish(&self.exposure_key, &self.config.symbol, held, orders);
        let v = self.portfolio_view(now_ms, None);
        self.telemetry.portfolio_equity_usd = v.equity;
        self.telemetry.portfolio_gross_exposure_usd = v.gross;
        self.telemetry.portfolio_gross_leverage = if v.equity > 0.0 {
            v.gross / v.equity
        } else {
            0.0
        };
    }

    /// Entry requires BOTH a current all-symbol snapshot and a current signed
    /// per-slot account check. Neither the dashboard capital nor free cash is equity.
    pub(crate) fn portfolio_view(
        &self,
        now_ms: i64,
        replace: Option<&str>,
    ) -> crate::portfolio::RiskView {
        let mut v = self
            .portfolio_book
            .view(now_ms, replace.map(|id| (self.config.symbol.as_str(), id)));
        let age = now_ms.saturating_sub(self.last_account_ms);
        v.fresh &= self.last_account_ms > 0
            && (0..=crate::portfolio::SNAPSHOT_TTL_MS).contains(&age)
            && self.portfolio_equity_usd.is_finite()
            && self.portfolio_equity_usd > 0.0
            && self.portfolio_uni_mmr > Decimal::ZERO;
        v.equity = v.equity.min(self.portfolio_equity_usd);
        v.mmr = v.mmr.min(self.portfolio_uni_mmr);
        v
    }

    pub(crate) fn entry_block(
        &self,
        now_ms: i64,
        replace: Option<&str>,
        incoming: f64,
    ) -> Option<String> {
        let v = self.portfolio_view(now_ms, replace);
        let lev = self.config.max_portfolio_gross_leverage;
        if v.equity <= 0.0 || !v.fresh {
            return Some("PORTFOLIO_EQUITY_UNKNOWN (missing or stale signed risk data)".into());
        }
        if v.mmr < self.build_risk_policy().min_unimmr {
            return Some(format!("PORTFOLIO_MMR_LOW ({})", v.mmr));
        }
        if !lev.is_finite()
            || !(0.0..=5.0).contains(&lev)
            || lev == 0.0
            || !incoming.is_finite()
            || incoming < 0.0
            || !v.gross.is_finite()
            || v.gross + incoming > lev * v.equity
        {
            return Some(format!(
                "PORTFOLIO_{lev}X_LIMIT (gross {:.2} + new {:.2}, equity {:.2})",
                v.gross, incoming, v.equity
            ));
        }
        if let Some(model) = self.active_model().filter(|m| m.uses_progressive_size()) {
            if !self.model_history_ready(now_ms) {
                return Some(format!(
                    "{}_WARMUP (need 30 days of closed 1m bars)",
                    model.tag()
                ));
            }
        }
        None
    }

    pub fn update_portfolio_equity(
        &mut self,
        equity_usd: f64,
        actual_equity_usd: f64,
        now_ms: i64,
    ) {
        self.portfolio_equity_usd = if equity_usd.is_finite() && actual_equity_usd.is_finite() {
            equity_usd.min(actual_equity_usd).max(0.0)
        } else {
            0.0
        };
        self.last_account_ms = now_ms;
    }

    /// Exchange min-notional floor for level-aware sizing (exchange filter + 2.5% safety buffer).
    fn size_floor_min_notional(&self) -> Decimal {
        (self.filters.min_notional * Decimal::new(1025, 3)).max(Decimal::ONE)
    }

    fn current_inventory_ratio(&self) -> f64 {
        let open_qty = self
            .ledger
            .summary(self.telemetry.mark_price)
            .map(|s| s.bot_open_qty)
            .unwrap_or(0.0);
        let cap = self
            .config
            .effective_max_open_qty()
            .to_f64()
            .unwrap_or(1.0)
            .max(1e-9);
        (open_qty / cap).clamp(0.0, 1.0)
    }

    fn current_signal_value(&self) -> SignalValue {
        match self.telemetry.signal_value {
            1 => SignalValue::Armed,
            -1 => SignalValue::Paused,
            _ => SignalValue::Neutral,
        }
    }

    /// Convert a local UTC millisecond timestamp to the Binance server clock domain.
    #[must_use]
    pub(crate) fn exchange_now_ms(&self, local_now_ms: i64) -> i64 {
        local_now_ms.saturating_add(self.clock_offset_ms.load(Ordering::Relaxed))
    }

    /// Watchdog Dead-Man's Switch: engages `SoftKillCarry` automatically if market feed stalls.
    pub fn check_watchdog(&mut self, now_ms: i64) -> bool {
        if !self.telemetry.running || self.telemetry.last_tick_ms <= 0 {
            return false;
        }
        let ex_now = self.exchange_now_ms(now_ms);
        let age = ex_now.saturating_sub(self.telemetry.last_tick_ms);
        if age > self.config.max_feed_stale_ms
            && self.telemetry.kill_switch == KillSwitchState::Normal
        {
            self.set_kill_switch(
                KillSwitchState::SoftKillCarry,
                &format!(
                    "WATCHDOG_STALE_FEED: tick age {age}ms > {}ms",
                    self.config.max_feed_stale_ms
                ),
            );
            self.telemetry.entry_gate_reason = "STALE_FEED_SOFT_KILL".into();
            self.feed_recovery = Some(FeedRecovery::default());
            return true;
        }
        false
    }

    pub(crate) fn reset_feed_window(&mut self) {
        if let Some(window) = &mut self.feed_recovery {
            *window = FeedRecovery::default();
        }
    }

    pub(crate) fn stop(&mut self) {
        self.telemetry.running = false;
        self.reset_feed_window();
    }

    fn observe_recovery_quote(&mut self, bt: &BookTicker, now_ms: i64) {
        let ex_now = self.exchange_now_ms(now_ms);
        let Some(window) = &mut self.feed_recovery else {
            return;
        };
        let max_gap = self.config.max_feed_stale_ms;
        if !self.telemetry.running
            || bt.symbol != self.config.symbol
            || bt.bid <= Decimal::ZERO
            || bt.ask <= bt.bid
            || bt.event_time_ms <= 0
            || bt.event_time_ms > ex_now.saturating_add(FUTURE_QUOTE_SKEW_MS)
            || ex_now.saturating_sub(bt.event_time_ms) > max_gap
        {
            *window = FeedRecovery::default();
            return;
        }
        if bt.event_time_ms <= window.last_exchange_ms {
            return;
        }
        if window.since_ms == 0
            || now_ms < window.last_receipt_ms
            || now_ms - window.last_receipt_ms > max_gap
            || bt.event_time_ms - window.last_exchange_ms > max_gap
        {
            window.since_ms = now_ms;
        }
        window.last_receipt_ms = now_ms;
        window.last_exchange_ms = bt.event_time_ms;
    }

    // A live reconciliation must have started after this uninterrupted window qualified.
    pub(crate) fn feed_ready(&self, checked_at_ms: i64, now_ms: i64) -> bool {
        let ex_now = self.exchange_now_ms(now_ms);
        self.feed_recovery.as_ref().is_some_and(|w| {
            self.telemetry.running
                && self.telemetry.kill_switch == KillSwitchState::SoftKillCarry
                && w.since_ms > 0
                && w.last_receipt_ms - w.since_ms >= FEED_RECOVERY_MS
                && checked_at_ms >= w.since_ms.saturating_add(FEED_RECOVERY_MS)
                && now_ms >= checked_at_ms
                && now_ms.abs_diff(checked_at_ms) <= self.config.max_feed_stale_ms as u64
                && now_ms.abs_diff(w.last_receipt_ms) <= self.config.max_feed_stale_ms as u64
                && w.last_exchange_ms <= ex_now.saturating_add(FUTURE_QUOTE_SKEW_MS)
                && ex_now.saturating_sub(w.last_exchange_ms) <= self.config.max_feed_stale_ms
        })
    }

    pub(crate) fn entry_gate_label(&self, now_ms: i64) -> &str {
        if self.telemetry.running && self.feed_recovery.is_some() {
            if self.feed_ready(now_ms, now_ms) {
                return "WATCHDOG_WAIT_EXCHANGE_RECONCILIATION";
            }
            return "WATCHDOG_WAIT_STABLE_QUOTES";
        }
        &self.telemetry.entry_gate_reason
    }

    pub fn active_error(&self) -> &str {
        if !self.telemetry.last_error.is_empty() {
            return &self.telemetry.last_error;
        }
        if let Some(error) = self.tp_submit_errors.values().next() {
            return error;
        }
        if let Some(error) = self.buy_submit_error.as_deref() {
            return error;
        }
        self.buy_cancel_errors
            .values()
            .next()
            .map_or("", String::as_str)
    }

    pub(crate) fn clear_resolved_buy_errors(&mut self) {
        self.buy_cancel_errors.retain(
            |id, _| matches!(self.ledger.get_lot(*id), Ok(Some(lot)) if lot.status == "OPEN_BUY"),
        );
    }

    pub(crate) fn clear_resolved_tp_errors(&mut self) {
        self.tp_submit_errors.retain(|id, _| {
            !matches!(self.ledger.get_lot(*id), Ok(Some(lot)) if lot.status == "CLOSED" ||
                (lot.status == "OPEN_TP" && !lot.sell_order_id.is_empty()))
        });
        self.tp_retry_after_ms
            .retain(|id, _| self.tp_submit_errors.contains_key(id));
    }

    /// Compute USD 1x buying budget (notional cost) consumed by a long position of `qty` at `entry`.
    /// - USD-M linear: `entry * qty`
    /// - COIN-M inverse (`contract_size_usd`): `qty * contract_size_usd`
    fn compute_lot_worst_case_loss_usd(&self, entry: Decimal, qty: Decimal) -> Decimal {
        if entry <= Decimal::ZERO || qty <= Decimal::ZERO {
            return Decimal::ZERO;
        }
        match self.filters.product_type {
            ProductType::UsdM => entry * qty,
            ProductType::CoinM { contract_size_usd } => qty * contract_size_usd,
        }
    }

    fn compute_portfolio_worst_case_loss_usd(
        &self,
        active_lots: &[LotRecord],
        exclude_open_buy_lot_id: Option<i64>,
    ) -> Decimal {
        let mut total = Decimal::ZERO;
        for lot in active_lots {
            match lot.status.as_str() {
                "HOLDING" | "OPEN_TP" => {
                    let rem = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                    if rem <= 1e-9 || lot.avg_entry_price <= 0.0 {
                        continue;
                    }
                    let entry = Decimal::from_str(&format!("{:.4}", lot.avg_entry_price))
                        .unwrap_or(Decimal::ZERO);
                    let qty = Decimal::from_str(&format!("{:.6}", rem)).unwrap_or(Decimal::ZERO);
                    total += self.compute_lot_worst_case_loss_usd(entry, qty);
                }
                "OPEN_BUY" => {
                    if exclude_open_buy_lot_id == Some(lot.lot_id) || lot.target_qty <= 1e-9 {
                        continue;
                    }
                    let px = Decimal::from_str(&format!("{:.4}", lot.target_buy_price))
                        .unwrap_or(Decimal::ZERO);
                    let qty = Decimal::from_str(&format!("{:.6}", lot.target_qty))
                        .unwrap_or(Decimal::ZERO);
                    total += self.compute_lot_worst_case_loss_usd(px, qty);
                }
                _ => {}
            }
        }
        total
    }

    fn maybe_record_periodic_equity_snapshot(&mut self, now_ms: i64, mark_price: f64) {
        if mark_price <= 0.0 || !mark_price.is_finite() {
            return;
        }
        if self.last_eq_snap_check_ms > 0 && self.last_eq_snap_price > 0.0 {
            let dt = now_ms.saturating_sub(self.last_eq_snap_check_ms);
            let px_move =
                (mark_price - self.last_eq_snap_price).abs() / self.last_eq_snap_price.max(1e-9);
            if dt < 30_000 && px_move < 0.0025 {
                return;
            }
        }
        if let Ok(true) = self.ledger.record_equity_snapshot(
            now_ms,
            mark_price,
            self.config
                .effective_max_open_qty()
                .to_f64()
                .unwrap_or(0.20),
            self.config.zone_low.to_f64().unwrap_or(1000.0),
            self.config.zone_high.to_f64().unwrap_or(2000.0),
            30_000,
            false,
        ) {
            self.last_eq_snap_check_ms = now_ms;
            self.last_eq_snap_price = mark_price;
        } else if self.last_eq_snap_check_ms == 0 {
            self.last_eq_snap_check_ms = now_ms;
            self.last_eq_snap_price = mark_price;
        }
    }

    /// Process a real-time WebSocket `BookTicker` frame through `trading-core` + `risk-gate`.
    pub fn on_book_ticker(&mut self, bt: &BookTicker, now_ms: i64) -> EngineDecision {
        let started = Instant::now();
        self.check_watchdog(now_ms);
        let ex_now = self.exchange_now_ms(now_ms);
        if bt.symbol != self.config.symbol
            || bt.bid <= Decimal::ZERO
            || bt.ask <= bt.bid
            || bt.event_time_ms <= 0
            || bt.event_time_ms > ex_now.saturating_add(FUTURE_QUOTE_SKEW_MS)
            || ex_now.saturating_sub(bt.event_time_ms) > self.config.max_feed_stale_ms
            || bt.event_time_ms < self.telemetry.last_tick_ms
        {
            self.reset_feed_window();
            // Keep the active safety decision visible without evaluating a stale quote.
            return match self.telemetry.kill_switch {
                KillSwitchState::SoftKillCarry => {
                    EngineDecision::RejectedByRiskGate(RiskRejection::SoftKillCarryActive)
                }
                KillSwitchState::HardKillAll => {
                    EngineDecision::RejectedByRiskGate(RiskRejection::HardKillActive)
                }
                KillSwitchState::Normal => {
                    EngineDecision::NoAction("INVALID_OR_STALE_QUOTE".into())
                }
            };
        }
        self.telemetry.awaiting_quote = false;
        self.observe_recovery_quote(bt, now_ms);
        if !self.config.mode.sends_live_orders() && self.feed_ready(now_ms, now_ms) {
            self.set_kill_switch(KillSwitchState::Normal, "WATCHDOG_RECOVERED: stable quotes");
        }
        let decision = self.evaluate_book_ticker(bt, now_ms);
        if self.telemetry.kill_switch == KillSwitchState::Normal {
            self.check_watchdog(now_ms);
        }
        self.record_processing_latency_ms(started.elapsed().as_secs_f64() * 1000.0);
        decision
    }

    fn evaluate_book_ticker(&mut self, bt: &BookTicker, now_ms: i64) -> EngineDecision {
        self.telemetry.ws_events_total = self.telemetry.ws_events_total.saturating_add(1);
        let quote_ms = bt.event_time_ms.min(self.exchange_now_ms(now_ms));
        self.telemetry.last_tick_ms = quote_ms;
        self.telemetry.last_tick_utc = DateTime::<Utc>::from_timestamp_millis(quote_ms)
            .map(|t| t.to_rfc3339_opts(SecondsFormat::Millis, true))
            .unwrap_or_default();
        self.telemetry.best_bid = bt.bid.to_f64().unwrap_or(0.0);
        self.telemetry.best_ask = bt.ask.to_f64().unwrap_or(0.0);
        let mid = (bt.bid + bt.ask) / Decimal::from(2);
        self.telemetry.mark_price = mid.to_f64().unwrap_or(0.0);
        self.telemetry.last_price = self.telemetry.mark_price;
        self.update_forming_bar(self.telemetry.mark_price, now_ms);
        // Single indexed query for active lots serves HUD projection, spacing avoidance, and O12 L_max.
        let active_lots = self
            .ledger
            .list_lots(Some(&[
                LotStatus::OpenBuy,
                LotStatus::Holding,
                LotStatus::OpenTp,
            ]))
            .unwrap_or_default();
        self.publish_portfolio_exposure(&active_lots, self.telemetry.mark_price, now_ms);
        let held_entries: Vec<Decimal> = active_lots
            .iter()
            .filter(|l| matches!(l.status.as_str(), "HOLDING" | "OPEN_TP"))
            .filter_map(|l| Decimal::from_str(&format!("{:.4}", l.avg_entry_price)).ok())
            .filter(|p| *p > Decimal::ZERO)
            .collect();
        // Inventory-aware spacing (e.g. B-529 inv_convex) must see the live inventory ratio.
        let inv_now = self.current_inventory_ratio();
        self.telemetry.spacing_pct = self.spacing.current_spacing_pct(inv_now);
        let sp_dec = Decimal::from_str(&format!("{:.4}", self.telemetry.spacing_pct))
            .unwrap_or(Decimal::new(35, 2));
        let proj_target_px =
            resolve_target_buy_price(&self.filters, bt.bid, bt.ask, sp_dec, &held_entries).ok();
        self.telemetry.next_target_buy_price =
            proj_target_px.and_then(|p| p.to_f64()).unwrap_or(0.);
        self.telemetry.next_order_qty = 0.;

        if !self.telemetry.running {
            self.telemetry.entry_gate_reason = "STOPPED".into();
            return EngineDecision::NoAction("STOPPED".into());
        }

        // Throttled periodic equity snapshot (every >= 30s or >= 0.25% move) without hot-loop DB scans.
        self.maybe_record_periodic_equity_snapshot(now_ms, self.telemetry.mark_price);

        if self.config.mode == ExecutionMode::Paper {
            return self.process_paper_tick(bt, mid, now_ms);
        }

        if self.config.drain_only {
            self.telemetry.entry_gate_reason = "DRAIN_ONLY".into();
            return EngineDecision::NoAction("DRAIN_ONLY".into());
        }

        let summary = match self.ledger.summary(self.telemetry.mark_price) {
            Ok(s) => s,
            Err(e) => {
                self.telemetry.last_error = e.to_string();
                return EngineDecision::NoAction("LEDGER_ERROR".into());
            }
        };

        let base_qty = self.entry_base_qty(proj_target_px.unwrap_or(bt.bid), summary.bot_open_qty);
        let (floor_notional, floor_auto) = if self.size.is_some() {
            (self.size_floor_min_notional(), true)
        } else {
            (self.config.min_notional_usdc, self.config.auto_min_notional)
        };
        let qty = match compute_safe_order_qty(
            bt.bid,
            &self.filters,
            base_qty,
            floor_notional,
            floor_auto,
        ) {
            Ok(q) => q,
            Err(e) => return EngineDecision::NoAction(e.to_string()),
        };
        // size_prog: exchange min-notional is a floor, never a cap, on the level-aware size.
        let qty = if self.size.is_some() {
            qty.max(base_qty)
        } else {
            qty
        };
        self.telemetry.next_order_qty = qty.to_f64().unwrap_or(0.0);

        let target_px = match proj_target_px {
            Some(p) if p > Decimal::ZERO => p,
            _ => {
                self.telemetry.entry_gate_reason = "NO_VALID_BUY_PRICE".into();
                return EngineDecision::NoAction("NO_VALID_BUY_PRICE".into());
            }
        };

        // Only the serialized dispatcher may authorize a live BUY. The WS path
        // updates quotes, inventory and projections without minting another approval.
        if self.config.mode.sends_live_orders() {
            return EngineDecision::NoAction("LIVE_DISPATCHER".into());
        }
        let (lower_collar, upper_collar) = self
            .filters
            .percent_price_bounds(mid)
            .unwrap_or((Decimal::ZERO, Decimal::ZERO));

        let risk_gate = match RiskGate::new(self.build_risk_policy()) {
            Ok(g) => g,
            Err(e) => return EngineDecision::RejectedByRiskGate(e),
        };

        let current_loss_usd = self.compute_portfolio_worst_case_loss_usd(&active_lots, None);
        let portfolio = PortfolioState {
            bot_open_qty: Decimal::from_str(&format!("{:.6}", summary.bot_open_qty))
                .unwrap_or(Decimal::ZERO),
            bot_pending_buy_qty: Decimal::from_str(&format!("{:.6}", summary.bot_pending_buy_qty))
                .unwrap_or(Decimal::ZERO),
            held_spot_inventory_qty: Decimal::ZERO,
            available_cash_usd: self.portfolio_cash_usd,
            segregated_profit_reserve_usd: Decimal::from_str(&format!(
                "{:.4}",
                summary.bot_realized_cashflow.max(0.0)
            ))
            .unwrap_or(Decimal::ZERO),
            uni_mmr: self.portfolio_uni_mmr,
            current_worst_case_loss_usd: current_loss_usd,
            long_put_coverage_qty: self.long_put_coverage_qty,
            long_put_markup_strike: self.long_put_markup_strike,
            kill_switch: self.telemetry.kill_switch,
        };

        let market = MarketHealth {
            now_ms,
            last_tick_ms: bt.event_time_ms.min(now_ms),
            bid: bt.bid,
            ask: bt.ask,
            mark_price: mid,
            lower_collar_price: lower_collar,
            upper_collar_price: upper_collar,
            signal: self.current_signal_value(),
            surface_sanity_ok: self.surface_sanity_ok,
        };

        let preview_cid = format!(
            "{}_{}_E{}_SIM_BUY",
            self.config.client_prefix,
            LedgerStore::model_tag(&self.config.signal_spec),
            target_px.normalize().to_string().replace('.', "p")
        );
        let worst_case_inc = self.compute_lot_worst_case_loss_usd(target_px, qty);
        if let Some(sleeve_cap) = self.config.sleeve_o12_loss_cap_usd {
            if current_loss_usd + worst_case_inc > sleeve_cap {
                self.telemetry.risk_rejections_count =
                    self.telemetry.risk_rejections_count.saturating_add(1);
                self.telemetry.entry_gate_reason = "SLEEVE_BUDGET_CAP_EXCEEDED".into();
                return EngineDecision::NoAction("SLEEVE_BUDGET_CAP_EXCEEDED".into());
            }
        }
        let candidate = CandidateOrder {
            client_order_id: preview_cid.chars().take(36).collect(),
            symbol: self.config.symbol.clone(),
            instrument: self.order_instrument(),
            side: OrderSide::Buy,
            price: target_px,
            qty,
            time_in_force: TimeInForce::Gtx,
            reduce_only: false,
            incremental_worst_case_loss_usd: worst_case_inc,
        };

        match risk_gate.evaluate_order(candidate, &portfolio, &market) {
            Err(rej) => {
                self.telemetry.risk_rejections_count =
                    self.telemetry.risk_rejections_count.saturating_add(1);
                self.telemetry.entry_gate_reason = format!("{rej:?}");
                EngineDecision::RejectedByRiskGate(rej)
            }
            Ok(approved) => {
                self.telemetry.entry_gate_reason = "RISK_GATE_APPROVED".into();
                match self.config.mode {
                    ExecutionMode::Shadow => {
                        let sig_key = (target_px, qty);
                        if self.last_shadow_buy_sig != Some(sig_key) {
                            self.last_shadow_buy_sig = Some(sig_key);
                            self.telemetry.shadow_would_buy_count =
                                self.telemetry.shadow_would_buy_count.saturating_add(1);
                            let _ = self.ledger.append_audit_event(
                                "SHADOW",
                                "SHADOW_WOULD_BUY",
                                &approved.order().client_order_id,
                                &self.config.symbol,
                                "APPROVED_SHADOW_ONLY",
                                "RiskGate passed; zero live order sent in SHADOW mode",
                                &format!(r#"{{"price":"{target_px}","qty":"{qty}"}}"#),
                            );
                        }
                        EngineDecision::ShadowWouldBuy {
                            client_order_id: approved.order().client_order_id.clone(),
                            price: target_px,
                            qty,
                        }
                    }
                    ExecutionMode::Paper | ExecutionMode::Canary | ExecutionMode::Live => {
                        EngineDecision::SubmitApprovedOrder(Box::new(approved))
                    }
                }
            }
        }
    }

    /// Paper Mode full simulation cycle on live WebSocket ticks (ZERO real orders sent):
    /// passive maker BUY fill -> auto TP posting -> passive maker TP fill -> Realized CF & Analytics.
    fn process_paper_tick(&mut self, bt: &BookTicker, mid: Decimal, now_ms: i64) -> EngineDecision {
        let ask_f = bt.ask.to_f64().unwrap_or(0.0);
        let bid_f = bt.bid.to_f64().unwrap_or(0.0);
        let maker_fee_rate = 0.0002_f64; // conservative 2 bps simulated maker fee
        let mut inventory_changed = false;

        let qty_unit = self.config.qty_unit();
        let coinm_cs = self
            .filters
            .product_type
            .contract_size_usd()
            .and_then(|c| c.to_f64());

        // 1. Check resting simulated OPEN_BUY lots for passive maker fill (ask <= target_buy_price)
        let open_buys = self
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap_or_default();
        for lot in &open_buys {
            if ask_f > 0.0 && ask_f <= lot.target_buy_price + 1e-9 {
                let qty = lot.target_qty;
                let fill_px = lot.target_buy_price;
                let (quote_qty, fee) = if let Some(cs) = coinm_cs {
                    let qv = qty * cs;
                    let fee_coin = if fill_px > 0.0 {
                        ((qv / fill_px) * maker_fee_rate * 1_000_000.0).round() / 1_000_000.0
                    } else {
                        0.0
                    };
                    (qv, fee_coin)
                } else {
                    let qv = qty * fill_px;
                    let fee_usd = (qv * maker_fee_rate * 10_000.0).round() / 10_000.0;
                    (qv, fee_usd)
                };
                let trade = SeenTradeInput {
                    trade_id: format!("PAPER-BUY-{}", lot.lot_id),
                    order_id: lot.buy_order_id.clone(),
                    client_order_id: lot.client_buy_id.clone(),
                    lot_id: lot.lot_id,
                    side: "BUY".into(),
                    qty,
                    price: fill_px,
                    quote_qty,
                    commission: fee,
                    realized_pnl: 0.0,
                    is_maker: true,
                    trade_time_ms: now_ms,
                };
                if self.ledger.record_seen_trade(&trade).unwrap_or(false)
                    && self
                        .ledger
                        .mark_buy_filled(lot.lot_id, qty, fill_px, fee)
                        .is_ok()
                {
                    inventory_changed = true;
                    self.refresh_dynamic_tp();
                    let _ = self.ledger.log_event(
                        "INFO",
                        "PAPER_BUY_FILLED",
                        &format!(
                            "Paper Lot #{} BUY filled {:.4} {} @ {:.3} (fee={:.6})",
                            lot.lot_id, qty, qty_unit, fill_px, fee
                        ),
                    );
                    let _ = self.ledger.append_audit_event(
                        "PAPER",
                        "PAPER_BUY_FILLED",
                        &lot.client_buy_id,
                        &self.config.symbol,
                        "FILLED_PAPER",
                        "Simulated passive maker BUY filled on ask <= limit",
                        &format!(
                            r#"{{"lot_id":{},"price":{fill_px},"qty":{qty}}}"#,
                            lot.lot_id
                        ),
                    );
                }
            }
        }

        // 2. Attach simulated OPEN_TP for any HOLDING lots through RiskGate
        //    (time-decay TPs: once per 8h bucket, release stale-high resting TPs for repricing first)
        if self.decay_reprice_due(now_ms) {
            for (lot_id, cid) in self.plan_decay_tp_reprices(now_ms) {
                if self.ledger.clear_tp_order(lot_id).is_ok() {
                    let _ = self.ledger.log_event(
                        "INFO",
                        "PAPER_TP_DECAY_REPRICE",
                        &format!("Paper Lot #{lot_id} TP {cid} released for time-decay reprice"),
                    );
                }
            }
        }
        for (lot_id, approved_tp) in self.plan_holding_tp_orders(now_ms) {
            let ord = approved_tp.order();
            let tp_px_f = ord.price.to_f64().unwrap_or(0.0);
            let sim_oid = format!("PAPER-TP-ORD-{lot_id}");
            if self
                .ledger
                .attach_tp_order(lot_id, &ord.client_order_id, &sim_oid, tp_px_f)
                .is_ok()
            {
                let _ = self.ledger.log_event(
                    "INFO",
                    "PAPER_TP_PLACED",
                    &format!(
                        "Paper Lot #{lot_id} TP posted {} @ {:.2}",
                        ord.client_order_id, tp_px_f
                    ),
                );
            }
        }

        // 3. Check resting simulated OPEN_TP lots for passive maker fill (bid >= tp_price)
        let open_tps = self
            .ledger
            .list_lots(Some(&[LotStatus::OpenTp]))
            .unwrap_or_default();
        for lot in &open_tps {
            if bid_f > 0.0 && lot.tp_price > 0.0 && bid_f >= lot.tp_price - 1e-9 {
                let rem = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                if rem <= 1e-9 {
                    continue;
                }
                let exit_px = lot.tp_price;
                let (quote_qty, fee, trade_realized) = if let Some(cs) = coinm_cs {
                    let qv = rem * cs;
                    let fee_coin = if exit_px > 0.0 {
                        ((qv / exit_px) * maker_fee_rate * 1_000_000.0).round() / 1_000_000.0
                    } else {
                        0.0
                    };
                    let pnl_coin = if lot.avg_entry_price > 0.0 && exit_px > 0.0 {
                        qv * (1.0 / lot.avg_entry_price - 1.0 / exit_px)
                    } else {
                        0.0
                    };
                    (qv, fee_coin, pnl_coin)
                } else {
                    let qv = rem * exit_px;
                    let fee_usd = (qv * maker_fee_rate * 10_000.0).round() / 10_000.0;
                    (qv, fee_usd, (exit_px - lot.avg_entry_price) * rem)
                };
                let trade = SeenTradeInput {
                    trade_id: format!("PAPER-TP-{}", lot.lot_id),
                    order_id: lot.sell_order_id.clone(),
                    client_order_id: lot.client_sell_id.clone(),
                    lot_id: lot.lot_id,
                    side: "SELL".into(),
                    qty: rem,
                    price: exit_px,
                    quote_qty,
                    commission: fee,
                    realized_pnl: trade_realized,
                    is_maker: true,
                    trade_time_ms: now_ms,
                };
                if self.ledger.record_seen_trade(&trade).unwrap_or(false) {
                    if let Ok(realized) = self.ledger.mark_tp_filled(lot.lot_id, rem, exit_px, fee)
                    {
                        inventory_changed = true;
                        self.telemetry.shadow_would_tp_count =
                            self.telemetry.shadow_would_tp_count.saturating_add(1);
                        self.refresh_dynamic_tp();
                        let _ = self.ledger.log_event(
                            "INFO",
                            "PAPER_TP_FILLED",
                            &format!(
                                "Paper Lot #{} TP CLOSED {:.4} {} @ {:.3} -> Net CF {:+.4} USD",
                                lot.lot_id, rem, qty_unit, exit_px, realized
                            ),
                        );
                        let _ = self.ledger.append_audit_event(
                            "PAPER",
                            "PAPER_TP_FILLED",
                            &lot.client_sell_id,
                            &self.config.symbol,
                            "CLOSED_PAPER",
                            "Simulated passive maker TP filled on bid >= tp_price",
                            &format!(
                                r#"{{"lot_id":{},"exit_price":{exit_px},"realized_pnl":{realized:.4}}}"#,
                                lot.lot_id
                            ),
                        );
                    }
                }
            }
        }

        if inventory_changed {
            let _ = self.ledger.record_equity_snapshot(
                now_ms,
                self.telemetry.mark_price,
                self.config
                    .effective_max_open_qty()
                    .to_f64()
                    .unwrap_or(0.20),
                self.config.zone_low.to_f64().unwrap_or(1000.0),
                self.config.zone_high.to_f64().unwrap_or(2000.0),
                0,
                true,
            );
        }

        // 4. Plan resting BUY order management using the exact same live risk planner
        match self.plan_live_buy_action(bt, mid, now_ms) {
            LiveBuyAction::NoOp(reason) => EngineDecision::NoAction(reason),
            LiveBuyAction::CancelOrder {
                lot_id,
                client_order_id,
                reason,
            } => {
                let _ = self.ledger.mark_buy_canceled(lot_id);
                let _ = self.ledger.log_event(
                    "INFO",
                    "PAPER_BUY_CANCELED",
                    &format!("Canceled paper BUY {client_order_id}: {reason}"),
                );
                EngineDecision::NoAction(reason)
            }
            LiveBuyAction::ReplaceOrder {
                cancel_lot_id,
                cancel_client_order_id,
                approved,
            } => {
                let _ = self.ledger.mark_buy_canceled(cancel_lot_id);
                let ord = approved.order();
                let px_f = ord.price.to_f64().unwrap_or(0.0);
                let qty_f = ord.qty.to_f64().unwrap_or(0.0);
                let _ = self.ledger.create_open_buy(
                    &ord.client_order_id,
                    &format!("PAPER-BUY-ORD-{now_ms}"),
                    px_f,
                    qty_f,
                    self.active_ledger_model_spec(),
                );
                self.telemetry.shadow_would_buy_count =
                    self.telemetry.shadow_would_buy_count.saturating_add(1);
                let _ = self.ledger.append_audit_event(
                    "PAPER",
                    "PAPER_BUY_REPLACED",
                    &ord.client_order_id,
                    &self.config.symbol,
                    "PLACED_PAPER",
                    &format!("Replaced stale {cancel_client_order_id}"),
                    &format!(r#"{{"price":"{}","qty":"{}"}}"#, ord.price, ord.qty),
                );
                EngineDecision::SubmitApprovedOrder(approved)
            }
            LiveBuyAction::PlaceOrder(approved) => {
                let ord = approved.order();
                let px_f = ord.price.to_f64().unwrap_or(0.0);
                let qty_f = ord.qty.to_f64().unwrap_or(0.0);
                let _ = self.ledger.create_open_buy(
                    &ord.client_order_id,
                    &format!("PAPER-BUY-ORD-{now_ms}"),
                    px_f,
                    qty_f,
                    self.active_ledger_model_spec(),
                );
                self.telemetry.shadow_would_buy_count =
                    self.telemetry.shadow_would_buy_count.saturating_add(1);
                let _ = self.ledger.log_event(
                    "INFO",
                    "PAPER_BUY_PLACED",
                    &format!(
                        "Paper BUY placed {} ({qty_f:.4} {} @ {px_f:.3})",
                        ord.client_order_id, qty_unit
                    ),
                );
                let _ = self.ledger.append_audit_event(
                    "PAPER",
                    "PAPER_BUY_PLACED",
                    &ord.client_order_id,
                    &self.config.symbol,
                    "PLACED_PAPER",
                    "Simulated maker BUY posted after RiskGate approval",
                    &format!(r#"{{"price":"{}","qty":"{}"}}"#, ord.price, ord.qty),
                );
                EngineDecision::SubmitApprovedOrder(approved)
            }
        }
    }

    /// Compute the exact BUY order action (keep, cancel, replace, or place) gated by `RiskGate`.
    pub fn plan_live_buy_action(
        &mut self,
        bt: &BookTicker,
        mid: Decimal,
        now_ms: i64,
    ) -> LiveBuyAction {
        if !self.configured {
            return LiveBuyAction::NoOp("UNCONFIGURED".into());
        }
        let active = match self.ledger.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ])) {
            Ok(lots) => lots,
            Err(_) => {
                self.portfolio_book.invalidate();
                return LiveBuyAction::NoOp("LEDGER_ERROR".into());
            }
        };
        let mark = mid.to_f64().unwrap_or(0.0);
        self.publish_portfolio_exposure(&active, mark, now_ms);
        let (open_buys, held_lots): (Vec<_>, Vec<_>) =
            active.into_iter().partition(|lot| lot.status == "OPEN_BUY");
        if open_buys.iter().any(|lot| lot.filled_buy_qty > 0.0) {
            self.telemetry.entry_gate_reason = "PARTIAL_BUY_PENDING".into();
            return LiveBuyAction::NoOp("PARTIAL_BUY_PENDING".into());
        }
        if !self.telemetry.running {
            self.telemetry.entry_gate_reason = "STOPPED".into();
            return LiveBuyAction::NoOp("STOPPED".into());
        }
        if self.config.drain_only {
            self.telemetry.entry_gate_reason = "DRAIN_ONLY".into();
            if let Some(existing) = open_buys.first() {
                return LiveBuyAction::CancelOrder {
                    lot_id: existing.lot_id,
                    client_order_id: existing.client_buy_id.clone(),
                    reason: "DRAIN_ONLY".into(),
                };
            }
            return LiveBuyAction::NoOp("DRAIN_ONLY".into());
        }

        if self.telemetry.kill_switch != KillSwitchState::Normal
            || self.telemetry.awaiting_quote
            || self.current_signal_value() != SignalValue::Armed
        {
            let reason = if self.telemetry.kill_switch != KillSwitchState::Normal {
                format!("KILL_SWITCH_{:?}", self.telemetry.kill_switch)
            } else if self.telemetry.awaiting_quote {
                "WAIT_NEW_QUOTE".into()
            } else {
                format!("SIGNAL_{}", self.telemetry.signal_label)
            };
            self.telemetry.entry_gate_reason = reason.clone();
            if let Some(existing) = open_buys.first() {
                return LiveBuyAction::CancelOrder {
                    lot_id: existing.lot_id,
                    client_order_id: existing.client_buy_id.clone(),
                    reason,
                };
            }
            return LiveBuyAction::NoOp(reason);
        }

        let summary = match self.ledger.summary(self.telemetry.mark_price) {
            Ok(s) => s,
            Err(e) => {
                self.telemetry.last_error = e.to_string();
                return LiveBuyAction::NoOp("LEDGER_ERROR".into());
            }
        };

        // Recheck existing BUYs even when their quoted prices would stay unchanged.
        if self.config.mode.sends_live_orders() {
            if let Some(reason) = self.entry_block(now_ms, None, 0.0) {
                self.telemetry.entry_gate_reason = reason.clone();
                if let Some(lot) = open_buys.first() {
                    return LiveBuyAction::CancelOrder {
                        lot_id: lot.lot_id,
                        client_order_id: lot.client_buy_id.clone(),
                        reason,
                    };
                }
                return LiveBuyAction::NoOp(reason);
            }
        }
        let held_entries: Vec<Decimal> = held_lots
            .iter()
            .filter_map(|l| Decimal::from_str(&format!("{:.4}", l.avg_entry_price)).ok())
            .filter(|p| *p > Decimal::ZERO)
            .collect();

        // Inventory-aware spacing (e.g. B-529 inv_convex) must see the live inventory ratio.
        let inv_now = self.current_inventory_ratio();
        self.telemetry.spacing_pct = self.spacing.current_spacing_pct(inv_now);
        let sp_dec = Decimal::from_str(&format!("{:.4}", self.telemetry.spacing_pct))
            .unwrap_or(Decimal::new(35, 2));
        let target_px =
            match resolve_target_buy_price(&self.filters, bt.bid, bt.ask, sp_dec, &held_entries) {
                Ok(p) if p > Decimal::ZERO => p,
                _ => {
                    self.telemetry.entry_gate_reason = "NO_VALID_BUY_PRICE".into();
                    if let Some(existing) = open_buys.first() {
                        return LiveBuyAction::CancelOrder {
                            lot_id: existing.lot_id,
                            client_order_id: existing.client_buy_id.clone(),
                            reason: "NO_VALID_BUY_PRICE".into(),
                        };
                    }
                    return LiveBuyAction::NoOp("NO_VALID_BUY_PRICE".into());
                }
            };

        let base = self.entry_base_qty(target_px, summary.bot_open_qty);
        let (notional, auto) = if self.size.is_some() {
            (self.size_floor_min_notional(), true)
        } else {
            (self.config.min_notional_usdc, self.config.auto_min_notional)
        };
        let sizing_px = if self.size.is_some() {
            target_px
        } else {
            bt.bid
        };
        let qty = match compute_safe_order_qty(sizing_px, &self.filters, base, notional, auto) {
            Ok(q) if self.size.is_some() => q.max(base),
            Ok(q) => q,
            Err(e) => return LiveBuyAction::NoOp(e.to_string()),
        };
        if let Some(model) = self.active_model() {
            let mult =
                quantize_size_multiplier(self.config.size_multiplier).unwrap_or(Decimal::ONE);
            if model
                .scaled_model_order_range(mult, self.filters.step_size)
                .is_some_and(|range| !range.contains(&qty))
            {
                let reason = format!("{}_SIZE_OUTSIDE_RANGE", model.tag());
                self.telemetry.entry_gate_reason = reason.clone();
                return LiveBuyAction::NoOp(reason);
            }
        }
        self.telemetry.next_order_qty = qty.to_f64().unwrap_or(0.0);

        let reprice_threshold = self.filters.tick_size * Decimal::from(2);
        let mut cancel_existing: Option<(i64, String, Decimal)> = None;
        if let Some(existing) = open_buys.first() {
            let ex_px = Decimal::from_str(&format!("{:.4}", existing.target_buy_price))
                .unwrap_or(Decimal::ZERO);
            let ex_qty =
                Decimal::from_str(&format!("{:.6}", existing.target_qty)).unwrap_or(Decimal::ZERO);
            if (target_px - ex_px).abs() < reprice_threshold
                && (qty - ex_qty).abs() < self.filters.step_size
            {
                self.telemetry.entry_gate_reason = format!(
                    "RESTING_BUY ({} @ {:.2})",
                    existing.client_buy_id, existing.target_buy_price
                );
                return LiveBuyAction::NoOp(self.telemetry.entry_gate_reason.clone());
            }
            cancel_existing = Some((existing.lot_id, existing.client_buy_id.clone(), ex_qty));
        }

        if self.config.mode.sends_live_orders() {
            let new_usd = self.notional_usd(
                qty.to_f64().unwrap_or(f64::INFINITY),
                mark.max(target_px.to_f64().unwrap_or(f64::INFINITY)),
            );
            let block = self.entry_block(
                now_ms,
                cancel_existing.as_ref().map(|(_, cid, _)| cid.as_str()),
                new_usd,
            );
            if let Some(reason) = block {
                self.telemetry.entry_gate_reason = reason.clone();
                if let Some((lot_id, client_order_id, _)) = cancel_existing {
                    return LiveBuyAction::CancelOrder {
                        lot_id,
                        client_order_id,
                        reason,
                    };
                }
                return LiveBuyAction::NoOp(reason);
            }
        }

        let (lower_collar, upper_collar) = self
            .filters
            .percent_price_bounds(mid)
            .unwrap_or((Decimal::ZERO, Decimal::ZERO));

        let risk_gate = match RiskGate::new(self.build_risk_policy()) {
            Ok(g) => g,
            Err(e) => {
                self.telemetry.entry_gate_reason = format!("{e:?}");
                return LiveBuyAction::NoOp(format!("{e:?}"));
            }
        };

        // When replacing an existing OPEN_BUY, subtract its pending qty and worst-case loss from committed capacity.
        let replaced_lot_id = cancel_existing.as_ref().map(|(id, _, _)| *id);
        let replaced_qty = cancel_existing
            .as_ref()
            .map(|(_, _, q)| *q)
            .unwrap_or(Decimal::ZERO);
        let pending_dec = (Decimal::from_str(&format!("{:.6}", summary.bot_pending_buy_qty))
            .unwrap_or(Decimal::ZERO)
            - replaced_qty)
            .max(Decimal::ZERO);
        let mut active_for_loss = held_lots;
        active_for_loss.extend(open_buys);
        let own_loss_usd =
            self.compute_portfolio_worst_case_loss_usd(&active_for_loss, replaced_lot_id);
        let mut current_loss_usd = own_loss_usd;
        // The dispatcher serializes all ETH entries. Independent bot caps must not
        // multiply the symbol loss budget or the account's canary size.
        if self.config.is_eth_bot() {
            let (other_qty, other_loss) =
                match self.portfolio_book.other_eth_risk(&self.exposure_key) {
                    Ok(totals) => totals,
                    Err(_) => {
                        self.telemetry.entry_gate_reason = "ETH_LEDGER_UNAVAILABLE".into();
                        return LiveBuyAction::NoOp("ETH_LEDGER_UNAVAILABLE".into());
                    }
                };
            current_loss_usd += other_loss;
            if self.config.mode == ExecutionMode::Canary {
                let own = Decimal::from_str(&format!("{:.6}", summary.bot_open_qty))
                    .unwrap_or(self.config.canary_max_open_qty);
                if other_qty + own + pending_dec + qty > self.config.canary_max_open_qty {
                    self.telemetry.entry_gate_reason = "ETH_CANARY_LIMIT".into();
                    return LiveBuyAction::NoOp("ETH_CANARY_LIMIT".into());
                }
            }
        }

        let portfolio = PortfolioState {
            bot_open_qty: Decimal::from_str(&format!("{:.6}", summary.bot_open_qty))
                .unwrap_or(Decimal::ZERO),
            bot_pending_buy_qty: pending_dec,
            held_spot_inventory_qty: Decimal::ZERO,
            available_cash_usd: self.portfolio_cash_usd,
            segregated_profit_reserve_usd: Decimal::from_str(&format!(
                "{:.4}",
                summary.bot_realized_cashflow.max(0.0)
            ))
            .unwrap_or(Decimal::ZERO),
            uni_mmr: self.portfolio_uni_mmr,
            current_worst_case_loss_usd: current_loss_usd,
            long_put_coverage_qty: self.long_put_coverage_qty,
            long_put_markup_strike: self.long_put_markup_strike,
            kill_switch: self.telemetry.kill_switch,
        };

        let market = MarketHealth {
            now_ms,
            last_tick_ms: bt.event_time_ms.min(now_ms),
            bid: bt.bid,
            ask: bt.ask,
            mark_price: mid,
            lower_collar_price: lower_collar,
            upper_collar_price: upper_collar,
            signal: self.current_signal_value(),
            surface_sanity_ok: self.surface_sanity_ok,
        };

        let cid = match self.ledger.next_client_id(
            "BUY",
            self.active_ledger_model_spec(),
            Some(target_px),
        ) {
            Ok(c) => c,
            Err(e) => {
                self.telemetry.last_error = e.to_string();
                return LiveBuyAction::NoOp("CID_GEN_ERROR".into());
            }
        };
        let worst_case_inc = self.compute_lot_worst_case_loss_usd(target_px, qty);
        if let Some(sleeve_cap) = self.config.sleeve_o12_loss_cap_usd {
            if own_loss_usd + worst_case_inc > sleeve_cap {
                self.telemetry.risk_rejections_count =
                    self.telemetry.risk_rejections_count.saturating_add(1);
                self.telemetry.entry_gate_reason = "SLEEVE_BUDGET_CAP_EXCEEDED".into();
                if let Some((lot_id, ex_cid, _)) = cancel_existing {
                    return LiveBuyAction::CancelOrder {
                        lot_id,
                        client_order_id: ex_cid,
                        reason: "SLEEVE_BUDGET_CAP_EXCEEDED".into(),
                    };
                }
                return LiveBuyAction::NoOp("SLEEVE_BUDGET_CAP_EXCEEDED".into());
            }
        }
        let candidate = CandidateOrder {
            client_order_id: cid,
            symbol: self.config.symbol.clone(),
            instrument: self.order_instrument(),
            side: OrderSide::Buy,
            price: target_px,
            qty,
            time_in_force: TimeInForce::Gtx,
            reduce_only: false,
            incremental_worst_case_loss_usd: worst_case_inc,
        };

        match risk_gate.evaluate_order(candidate, &portfolio, &market) {
            Err(rej) => {
                self.telemetry.risk_rejections_count =
                    self.telemetry.risk_rejections_count.saturating_add(1);
                self.telemetry.entry_gate_reason = format!("{rej:?}");
                if let Some((lot_id, ex_cid, _)) = cancel_existing {
                    return LiveBuyAction::CancelOrder {
                        lot_id,
                        client_order_id: ex_cid,
                        reason: format!("{rej:?}"),
                    };
                }
                LiveBuyAction::NoOp(format!("{rej:?}"))
            }
            Ok(approved) => {
                self.telemetry.entry_gate_reason = "RISK_GATE_APPROVED".into();
                if let Some((lot_id, ex_cid, _)) = cancel_existing {
                    LiveBuyAction::ReplaceOrder {
                        cancel_lot_id: lot_id,
                        cancel_client_order_id: ex_cid,
                        approved: Box::new(approved),
                    }
                } else {
                    LiveBuyAction::PlaceOrder(Box::new(approved))
                }
            }
        }
    }

    /// Build compile-time sealed `ApprovedOrder` TP sells for all `HOLDING` lots missing an active TP.
    pub fn plan_holding_tp_orders(&mut self, now_ms: i64) -> Vec<(i64, ApprovedOrder)> {
        let holding = self
            .ledger
            .list_lots(Some(&[LotStatus::Holding]))
            .unwrap_or_default();
        if holding.is_empty() {
            return Vec::new();
        }
        let gate = match RiskGate::new(self.build_risk_policy()) {
            Ok(g) => g,
            Err(e) => {
                self.telemetry.risk_rejections_count =
                    self.telemetry.risk_rejections_count.saturating_add(1);
                let msg = format!("TP planning aborted — invalid RiskPolicy: {e}");
                self.telemetry.last_error = msg.clone();
                let _ = self.ledger.log_event("WARN", "TP_POLICY_ERR", &msg);
                return Vec::new();
            }
        };
        let mut planned = Vec::new();
        let bid_fallback =
            Decimal::from_str(&format!("{:.4}", self.telemetry.best_bid)).unwrap_or(Decimal::ZERO);

        for lot in holding {
            if !lot.client_sell_id.is_empty()
                || self
                    .tp_retry_after_ms
                    .get(&lot.lot_id)
                    .is_some_and(|when| now_ms < *when)
            {
                continue;
            }
            let rem_f = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
            if rem_f <= 1e-9 || lot.avg_entry_price <= 0.0 {
                continue;
            }
            let Ok(avg_entry) = Decimal::from_str(&format!("{:.4}", lot.avg_entry_price)) else {
                continue;
            };
            let Ok(rem_qty) = Decimal::from_str(&format!("{:.6}", rem_f)) else {
                continue;
            };
            // Never round a residual position up or silently lose a smaller remainder.
            if rem_qty <= Decimal::ZERO
                || rem_qty < self.filters.min_qty
                || self.filters.step_size <= Decimal::ZERO
                || rem_qty % self.filters.step_size != Decimal::ZERO
                || !rem_qty.to_f64().is_some_and(|q| (q - rem_f).abs() < 1e-9)
            {
                self.tp_submit_errors.insert(
                    lot.lot_id,
                    format!(
                        "TP_QTY_REVIEW: lot #{} remaining {rem_f} is off step or below minimum",
                        lot.lot_id
                    ),
                );
                continue;
            }
            let Ok(filled_buy) = Decimal::from_str(&format!("{:.6}", lot.filled_buy_qty)) else {
                continue;
            };
            let buy_fee =
                Decimal::from_str(&format!("{:.6}", lot.buy_fee_usd)).unwrap_or(Decimal::ZERO);
            let bid = if bid_fallback > Decimal::ZERO {
                bid_fallback
            } else {
                avg_entry
            };
            let (lot_mode, lot_policy, lot_tp_pct) = self.tp_for_lot(&lot, now_ms);
            let tp_px = match compute_tp_price(
                &self.filters,
                lot_mode,
                &lot_policy,
                avg_entry,
                rem_qty,
                filled_buy,
                buy_fee,
                lot_tp_pct,
                self.config.tp_net_pct,
                self.config.tp_fee_buffer_pct,
                bid,
            ) {
                Ok(px) => px,
                Err(e) => {
                    let msg = format!("TP price computation failed for lot #{}: {e}", lot.lot_id);
                    self.telemetry.last_error = msg.clone();
                    let _ = self.ledger.log_event("WARN", "TP_PRICE_ERR", &msg);
                    continue;
                }
            };
            let cid = self.format_tp_client_id(lot.lot_id, tp_px);
            let cid_log = cid.clone();
            let portfolio = PortfolioState {
                bot_open_qty: rem_qty,
                bot_pending_buy_qty: Decimal::ZERO,
                held_spot_inventory_qty: Decimal::ZERO,
                available_cash_usd: self.portfolio_cash_usd,
                segregated_profit_reserve_usd: Decimal::ZERO,
                uni_mmr: self.portfolio_uni_mmr,
                current_worst_case_loss_usd: Decimal::ZERO,
                long_put_coverage_qty: self.long_put_coverage_qty,
                long_put_markup_strike: self.long_put_markup_strike,
                kill_switch: self.telemetry.kill_switch,
            };
            let market = MarketHealth {
                now_ms,
                last_tick_ms: now_ms,
                bid,
                ask: bid + self.filters.tick_size,
                mark_price: bid,
                lower_collar_price: Decimal::ZERO,
                upper_collar_price: Decimal::ZERO,
                signal: self.current_signal_value(),
                surface_sanity_ok: true,
            };
            let candidate = CandidateOrder {
                client_order_id: cid,
                symbol: self.config.symbol.clone(),
                instrument: self.order_instrument(),
                side: OrderSide::Sell,
                price: tp_px,
                qty: rem_qty,
                time_in_force: TimeInForce::Gtx,
                reduce_only: true,
                incremental_worst_case_loss_usd: Decimal::ZERO,
            };
            match gate.evaluate_order(candidate, &portfolio, &market) {
                Ok(approved) => planned.push((lot.lot_id, approved)),
                Err(rej) => {
                    self.telemetry.risk_rejections_count =
                        self.telemetry.risk_rejections_count.saturating_add(1);
                    let msg = format!("TP for lot #{} rejected by RiskGate: {rej}", lot.lot_id);
                    self.telemetry.last_error = msg.clone();
                    let _ = self.ledger.append_audit_event(
                        self.config.mode.as_str(),
                        "TP_RISK_REJECTED",
                        &cid_log,
                        &self.config.symbol,
                        "REJECTED",
                        &format!("{rej:?}"),
                        &format!(
                            r#"{{"lot_id":{},"price":"{tp_px}","qty":"{rem_qty}"}}"#,
                            lot.lot_id
                        ),
                    );
                    let _ = self.ledger.log_event("WARN", "TP_RISK_REJECTED", &msg);
                }
            }
        }
        planned
    }

    /// Real-time WebSocket fill handler: idempotently records fill, updates SQLite lot state,
    /// and computes exact TP sell intent on BUY fills.
    pub fn on_user_trade_update(
        &mut self,
        upd: &OrderTradeUpdate,
        now_ms: i64,
    ) -> Option<EngineDecision> {
        if !self.configured || !upd.symbol.eq_ignore_ascii_case(&self.config.symbol) {
            return None;
        }
        if !exchange_binance::owns_client_order_id(&self.config.client_prefix, &upd.client_order_id)
        {
            return None;
        }

        // Handle clean CANCELED / EXPIRED notifications with zero fill
        if matches!(upd.order_status.as_str(), "CANCELED" | "EXPIRED")
            && upd.cumulative_filled_qty <= Decimal::ZERO
        {
            if upd.side.eq_ignore_ascii_case("BUY") {
                if let Ok(Some(lot)) = self.ledger.find_lot_by_client_buy_id(&upd.client_order_id) {
                    if lot.status == "OPEN_BUY" && self.ledger.mark_buy_canceled(lot.lot_id).is_ok()
                    {
                        self.portfolio_book
                            .release(&self.config.symbol, &upd.client_order_id);
                        self.unacked_buy_missing.remove(&lot.lot_id);
                    }
                }
            } else if upd.side.eq_ignore_ascii_case("SELL") {
                if let Ok(Some(lot)) = self.ledger.find_lot_by_client_sell_id(&upd.client_order_id)
                {
                    let _ = self.ledger.clear_tp_if_current(
                        lot.lot_id,
                        &upd.client_order_id,
                        &upd.order_id,
                    );
                }
            }
            return Some(EngineDecision::NoAction(format!(
                "WS_ORDER_{}",
                upd.order_status
            )));
        }

        let normalized_tid = upd.trade_id.trim();
        let has_real_trade_id = !normalized_tid.is_empty() && normalized_tid != "0";
        let eff_avg_price = if upd.avg_price > Decimal::ZERO {
            upd.avg_price
        } else {
            upd.last_filled_price
        };

        // Record individual partial fills into `seen_trades` so multi-fill WS orders preserve
        // exact per-trade qty and commission WITHOUT prematurely marking the lot filled.
        if upd.order_status == "PARTIALLY_FILLED" {
            if upd.execution_type.eq_ignore_ascii_case("TRADE")
                && has_real_trade_id
                && upd.last_filled_qty > Decimal::ZERO
            {
                let partial_lot = if upd.side.eq_ignore_ascii_case("BUY") {
                    self.ledger
                        .find_lot_by_client_buy_id(&upd.client_order_id)
                        .ok()
                        .flatten()
                        .filter(|lot| {
                            lot.status == "OPEN_BUY"
                                && (lot.buy_order_id.is_empty() || lot.buy_order_id == upd.order_id)
                        })
                } else if upd.side.eq_ignore_ascii_case("SELL") {
                    self.ledger
                        .find_lot_by_client_sell_id(&upd.client_order_id)
                        .ok()
                        .flatten()
                        .filter(|lot| {
                            matches!(lot.status.as_str(), "HOLDING" | "OPEN_TP")
                                && (lot.sell_order_id.is_empty()
                                    || lot.sell_order_id == upd.order_id)
                        })
                } else {
                    None
                };
                if let Some(lot) = partial_lot {
                    let fill_px = if upd.last_filled_price > Decimal::ZERO {
                        upd.last_filled_price
                    } else {
                        eff_avg_price
                    };
                    let partial_trade = SeenTradeInput {
                        trade_id: normalized_tid.to_string(),
                        order_id: upd.order_id.clone(),
                        client_order_id: upd.client_order_id.clone(),
                        lot_id: lot.lot_id,
                        side: upd.side.clone(),
                        qty: upd.last_filled_qty.to_f64().unwrap_or(0.0),
                        price: fill_px.to_f64().unwrap_or(0.0),
                        quote_qty: self
                            .filters
                            .quote_notional(upd.last_filled_qty, fill_px)
                            .to_f64()
                            .unwrap_or(0.0),
                        commission: upd.commission.to_f64().unwrap_or(0.0),
                        realized_pnl: upd.realized_profit.to_f64().unwrap_or(0.0),
                        is_maker: upd.is_maker,
                        trade_time_ms: upd.event_time_ms,
                    };
                    let _ = self.ledger.record_seen_trade(&partial_trade);
                    return Some(EngineDecision::NoAction("WS_PARTIAL_TRADE_RECORDED".into()));
                }
            }
            return None;
        }

        // Accept terminal fill states: FILLED, or CANCELED/EXPIRED carrying a non-zero partial fill.
        let terminal_with_fill =
            matches!(upd.order_status.as_str(), "FILLED" | "CANCELED" | "EXPIRED")
                && upd.cumulative_filled_qty > Decimal::ZERO;
        if !terminal_with_fill {
            return None;
        }

        let mut matched_lot = if upd.side.eq_ignore_ascii_case("BUY") {
            self.ledger.find_lot_by_client_buy_id(&upd.client_order_id)
        } else {
            self.ledger.find_lot_by_client_sell_id(&upd.client_order_id)
        }
        .ok()
        .flatten();
        if upd.side.eq_ignore_ascii_case("SELL") {
            // The same lot and price can be re-posted. Never apply a delayed fill from
            // an earlier exchange order to its replacement, even if its CID was reused.
            if matched_lot.as_ref().is_none_or(|lot| {
                !lot.sell_order_id.is_empty() && lot.sell_order_id != upd.order_id
            }) {
                return Some(EngineDecision::NoAction("STALE_TP_UPDATE".into()));
            }
            if matches!(upd.order_status.as_str(), "CANCELED" | "EXPIRED") {
                // Cancellation events carry cumulative quantity but may have no trade ID
                // or commission. Keep the order linked until REST reconciles its fills.
                if let Some(lot) = &matched_lot {
                    if lot.sell_order_id.is_empty() && !upd.order_id.is_empty() {
                        let _ = self.ledger.confirm_tp_submission(
                            lot.lot_id,
                            &upd.client_order_id,
                            &upd.order_id,
                        );
                    }
                }
                return Some(EngineDecision::NoAction("TP_CANCEL_AWAITING_FILLS".into()));
            }
        }

        // Read-only trade_id dedup check BEFORE FILL_ALREADY_ACCOUNTED or DB mutation so
        // identical WS replays return DUPLICATE_TRADE_IGNORED cleanly with zero writes.
        if has_real_trade_id {
            match self.ledger.has_seen_trade(normalized_tid) {
                Ok(true) => {
                    return Some(EngineDecision::NoAction("DUPLICATE_TRADE_IGNORED".into()))
                }
                Err(e) => {
                    self.telemetry.last_error = e.to_string();
                    return None;
                }
                Ok(false) => {}
            }
        }

        // Check FILL_ALREADY_ACCOUNTED BEFORE calling record_seen_trade so a late WS CANCELED
        // event after REST finalize_canceled_buy_lot NEVER inserts a duplicate/synthetic row.
        let cum_qty_f = upd.cumulative_filled_qty.to_f64().unwrap_or(0.0);
        if let Some(lot) = &matched_lot {
            if lot.status == "CLOSED"
                || (upd.side.eq_ignore_ascii_case("BUY")
                    && matches!(lot.status.as_str(), "HOLDING" | "OPEN_TP")
                    && lot.filled_buy_qty + 1e-9 >= cum_qty_f)
            {
                return Some(EngineDecision::NoAction("FILL_ALREADY_ACCOUNTED".into()));
            }
        }

        if upd.side.eq_ignore_ascii_case("BUY") && matched_lot.is_none() {
            // Link the execution to its real lot before recording the trade. In particular,
            // a replayed fill must decay from its exchange time, not the time of adoption.
            let created = self.ledger.create_open_buy(
                &upd.client_order_id,
                &upd.order_id,
                eff_avg_price.to_f64().unwrap_or(0.0),
                cum_qty_f,
                self.entry_model_spec(&upd.client_order_id, self.active_ledger_model_spec()),
            );
            let id = match created {
                Ok(id) => id,
                Err(err) => {
                    self.telemetry.last_error = format!("Could not adopt BUY: {err}");
                    return None;
                }
            };
            matched_lot = Some(self.ledger.get_lot(id).ok().flatten()?);
        }
        let matched_lot_id = matched_lot.as_ref().map_or(0, |lot| lot.lot_id);

        // If this is a non-trade CANCELED/EXPIRED without a real trade_id and all partial fills
        // were already recorded into seen_trades, avoid inserting a duplicate synthetic trade row.
        let skip_synthetic_seen = !has_real_trade_id
            && !upd.execution_type.eq_ignore_ascii_case("TRADE")
            && self
                .ledger
                .sum_order_qty(&upd.order_id, &upd.side)
                .unwrap_or(0.0)
                + 1e-9
                >= cum_qty_f;
        if !skip_synthetic_seen {
            let (trade_qty, trade_px) = if upd.execution_type.eq_ignore_ascii_case("TRADE")
                && upd.last_filled_qty > Decimal::ZERO
            {
                let px = if upd.last_filled_price > Decimal::ZERO {
                    upd.last_filled_price
                } else {
                    eff_avg_price
                };
                (upd.last_filled_qty, px)
            } else {
                (upd.cumulative_filled_qty, eff_avg_price)
            };
            let trade = SeenTradeInput {
                trade_id: if has_real_trade_id {
                    normalized_tid.to_string()
                } else {
                    format!("WS-{}-{}", upd.order_id, upd.event_time_ms)
                },
                order_id: upd.order_id.clone(),
                client_order_id: upd.client_order_id.clone(),
                lot_id: matched_lot_id,
                side: upd.side.clone(),
                qty: trade_qty.to_f64().unwrap_or(0.0),
                price: trade_px.to_f64().unwrap_or(0.0),
                quote_qty: self
                    .filters
                    .quote_notional(trade_qty, trade_px)
                    .to_f64()
                    .unwrap_or(0.0),
                commission: upd.commission.to_f64().unwrap_or(0.0),
                realized_pnl: upd.realized_profit.to_f64().unwrap_or(0.0),
                is_maker: upd.is_maker,
                trade_time_ms: upd.event_time_ms,
            };
            // Strict trade_id idempotency prevents duplicate lot updates on WS reconnect replays.
            match self.ledger.record_seen_trade(&trade) {
                Ok(false) => {
                    return Some(EngineDecision::NoAction("DUPLICATE_TRADE_IGNORED".into()))
                }
                Err(e) => {
                    self.telemetry.last_error = e.to_string();
                    return None;
                }
                Ok(true) => {}
            }
        }
        if let Some(lot) = &matched_lot {
            if upd.side.eq_ignore_ascii_case("SELL")
                && lot.sell_order_id.is_empty()
                && !upd.order_id.is_empty()
            {
                if let Err(e) = self.ledger.confirm_tp_submission(
                    lot.lot_id,
                    &upd.client_order_id,
                    &upd.order_id,
                ) {
                    self.telemetry.last_error =
                        format!("Could not record TP order ID for lot #{}: {e}", lot.lot_id);
                }
            }
        }

        // Preserve total commission across multi-fill WS orders (sum_order_commission >= single frame fee).
        let upd_fee_f = upd.commission.to_f64().unwrap_or(0.0);
        let total_fee_f = self
            .ledger
            .sum_order_commission(&upd.order_id, &upd.side)
            .unwrap_or(0.0)
            .max(upd_fee_f);
        let total_fee_dec = Decimal::from_str(&format!("{total_fee_f:.8}"))
            .unwrap_or(upd.commission)
            .max(upd.commission);

        if upd.side.eq_ignore_ascii_case("BUY") {
            let fill_qty_f = cum_qty_f;
            let avg_px_f = eff_avg_price.to_f64().unwrap_or(0.0);
            let lot_id = matched_lot_id;
            if let Err(err) = self
                .ledger
                .mark_buy_filled(lot_id, fill_qty_f, avg_px_f, total_fee_f)
            {
                self.telemetry.last_error = format!("Could not record BUY lot #{lot_id}: {err}");
                return None;
            }
            self.unacked_buy_missing.remove(&lot_id);
            self.refresh_dynamic_tp();
            let qty_unit = self.config.qty_unit();
            let _ = self.ledger.log_event(
                "INFO",
                "BUY_FILLED_WS",
                &format!(
                    "Lot #{lot_id} BUY filled via WS {:.4} {} @ {:.3} (fee={:.6})",
                    fill_qty_f, qty_unit, avg_px_f, total_fee_f
                ),
            );
            let _ = self.ledger.record_equity_snapshot(
                now_ms,
                avg_px_f,
                self.config
                    .effective_max_open_qty()
                    .to_f64()
                    .unwrap_or(0.20),
                self.config.zone_low.to_f64().unwrap_or(1000.0),
                self.config.zone_high.to_f64().unwrap_or(2000.0),
                0,
                true,
            );

            let bid = Decimal::from_str(&format!("{:.4}", self.telemetry.best_bid))
                .ok()
                .filter(|b| *b > Decimal::ZERO)
                .unwrap_or(eff_avg_price);
            let lot = self.ledger.get_lot(lot_id).ok().flatten()?;
            let (lot_mode, lot_policy, lot_tp_pct) = self.tp_for_lot(&lot, now_ms);
            let tp_px = compute_tp_price(
                &self.filters,
                lot_mode,
                &lot_policy,
                eff_avg_price,
                upd.cumulative_filled_qty,
                upd.cumulative_filled_qty,
                total_fee_dec,
                lot_tp_pct,
                self.config.tp_net_pct,
                self.config.tp_fee_buffer_pct,
                bid,
            )
            .ok()?;

            let cid = self.format_tp_client_id(lot_id, tp_px);
            let gate = RiskGate::new(self.build_risk_policy()).ok()?;
            let portfolio = PortfolioState {
                bot_open_qty: upd.cumulative_filled_qty,
                bot_pending_buy_qty: Decimal::ZERO,
                held_spot_inventory_qty: Decimal::ZERO,
                available_cash_usd: self.portfolio_cash_usd,
                segregated_profit_reserve_usd: Decimal::ZERO,
                uni_mmr: self.portfolio_uni_mmr,
                current_worst_case_loss_usd: Decimal::ZERO,
                long_put_coverage_qty: self.long_put_coverage_qty,
                long_put_markup_strike: self.long_put_markup_strike,
                kill_switch: self.telemetry.kill_switch,
            };
            let market = MarketHealth {
                now_ms,
                last_tick_ms: now_ms,
                bid,
                ask: bid + self.filters.tick_size,
                mark_price: bid,
                lower_collar_price: Decimal::ZERO,
                upper_collar_price: Decimal::ZERO,
                signal: self.current_signal_value(),
                surface_sanity_ok: true,
            };
            let tp_candidate = CandidateOrder {
                client_order_id: cid,
                symbol: self.config.symbol.clone(),
                instrument: self.order_instrument(),
                side: OrderSide::Sell,
                price: tp_px,
                qty: upd.cumulative_filled_qty,
                time_in_force: TimeInForce::Gtx,
                reduce_only: true,
                incremental_worst_case_loss_usd: Decimal::ZERO,
            };
            return Some(
                match gate.evaluate_order(tp_candidate, &portfolio, &market) {
                    Ok(approved) => {
                        self.telemetry.shadow_would_tp_count =
                            self.telemetry.shadow_would_tp_count.saturating_add(1);
                        EngineDecision::SubmitApprovedOrder(Box::new(approved))
                    }
                    Err(rej) => EngineDecision::RejectedByRiskGate(rej),
                },
            );
        }

        if upd.side.eq_ignore_ascii_case("SELL") && matched_lot_id > 0 {
            let sell_qty_f = cum_qty_f;
            let exit_px_f = eff_avg_price.to_f64().unwrap_or(0.0);
            if let Ok(realized) =
                self.ledger
                    .mark_tp_filled(matched_lot_id, sell_qty_f, exit_px_f, total_fee_f)
            {
                self.refresh_dynamic_tp();
                let qty_unit = self.config.qty_unit();
                let _ = self.ledger.log_event(
                    "INFO",
                    "TP_FILLED_WS",
                    &format!(
                        "Lot #{matched_lot_id} TP CLOSED via WS {:.4} {} @ {:.3} -> Net CF {:+.4} USD",
                        sell_qty_f, qty_unit, exit_px_f, realized
                    ),
                );
                let _ = self.ledger.record_equity_snapshot(
                    now_ms,
                    exit_px_f,
                    self.config
                        .effective_max_open_qty()
                        .to_f64()
                        .unwrap_or(0.20),
                    self.config.zone_low.to_f64().unwrap_or(1000.0),
                    self.config.zone_high.to_f64().unwrap_or(2000.0),
                    0,
                    true,
                );
                return Some(EngineDecision::NoAction(format!(
                    "TP_CLOSED_LOT_{matched_lot_id}"
                )));
            }
        }

        None
    }
}
