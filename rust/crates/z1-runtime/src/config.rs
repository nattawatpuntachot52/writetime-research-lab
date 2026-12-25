use clap::ValueEnum;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use trading_core::{round_down, ProductType, TpMode};

pub const MIN_SIZE_MULTIPLIER: f64 = 0.5;
pub const MAX_SIZE_MULTIPLIER: f64 = 3.0;

fn default_size_multiplier() -> f64 {
    1.0
}

/// True iff `v` is finite, in `0.5..=3.0`, and quantized to a `0.1` step.
#[must_use]
pub fn valid_size_multiplier(v: f64) -> bool {
    if !v.is_finite() || !(MIN_SIZE_MULTIPLIER..=MAX_SIZE_MULTIPLIER).contains(&v) {
        return false;
    }
    let scaled = v * 10.0;
    (scaled.round() - scaled).abs() < 1e-6
}

/// Quantize a validated progressive size multiplier to an exact 1-decimal-place `Decimal`.
#[must_use]
pub fn quantize_size_multiplier(v: f64) -> Option<Decimal> {
    if !valid_size_multiplier(v) {
        return None;
    }
    let tenths = (v * 10.0).round() as i64;
    Some(Decimal::new(tenths, 1))
}

fn default_tp_spec() -> String {
    "net_dyn".into()
}

fn default_initial_capital_usdc() -> f64 {
    750.0
}

fn default_warmup_1m_bars() -> usize {
    1500
}

fn default_max_portfolio_gross_leverage() -> f64 {
    5.0
}

/// Owner-approved strategy logics selectable for the primary ETHUSDC portfolio slot.
///
/// Switching a model only swaps the strategy logic (signal / spacing / TP / sizing); the portfolio
/// (ledger, `client_prefix`, cap, zone, capital and user sizing settings) stays the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StrategyModel {
    /// B-206: `tf5m:spring_hooke_45_-0.5_0.6` + ATR spacing + NET-dynamic TP + fixed/min-notional size.
    B206,
    /// B-280: 30m RSI trend, EWMA spacing, fixed 1.5% net TP and depth-progressive size.
    B280,
    /// B-529: `tf5m:ema_13_55` + inventory-convex spacing + NET time-decay TP + depth-progressive size.
    B529,
    /// B-129: `rsi_trend_28_50_50` (1m) + fixed 1.0% spacing + fixed 4.0% net TP + `$85` constant-USD size.
    B129,
    /// B-179: `reynolds_lam_30_0.45` (1m) + fixed 0.40% spacing + fixed 1.0% net TP + `$25` constant-USD size.
    B179,
    /// B-927: `tf5m:choppiness_grid_20_50` + asymmetric-convex spacing + vol-adaptive hourly time-decay TP + `$35` constant-USD size.
    B927,
}

impl StrategyModel {
    pub const ALL: [Self; 6] = [
        Self::B206,
        Self::B280,
        Self::B529,
        Self::B129,
        Self::B179,
        Self::B927,
    ];

    /// Ledger model tag used in client order ids (`Z1B218_<TAG>_...`).
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::B206 => "B206",
            Self::B280 => "B280",
            Self::B529 => "B529",
            Self::B129 => "B129",
            Self::B179 => "B179",
            Self::B927 => "B927",
        }
    }

    /// Human label shown in the War Room UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::B206 => "B-206",
            Self::B280 => "B-280",
            Self::B529 => "B-529",
            Self::B129 => "B-129",
            Self::B179 => "B-179",
            Self::B927 => "B-927",
        }
    }

    #[must_use]
    pub const fn signal_spec(self) -> &'static str {
        match self {
            Self::B206 => "tf5m:spring_hooke_45_-0.5_0.6",
            Self::B280 => "tf30m:rsi_trend_28_50_50",
            Self::B529 => "tf5m:ema_13_55",
            Self::B129 => "rsi_trend_28_50_50",
            Self::B179 => "reynolds_lam_30_0.45",
            Self::B927 => "tf5m:choppiness_grid_20_50",
        }
    }

    /// Parse a registered tag, label or numeric model id.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "206" | "B206" | "B-206" => Some(Self::B206),
            "280" | "B280" | "B-280" => Some(Self::B280),
            "529" | "B529" | "B-529" => Some(Self::B529),
            "129" | "B129" | "B-129" => Some(Self::B129),
            "179" | "B179" | "B-179" => Some(Self::B179),
            "927" | "B927" | "B-927" => Some(Self::B927),
            _ => None,
        }
    }

    /// The entry tag takes precedence over a stale model spec on an adopted order.
    pub(crate) fn from_entry_id(cid: &str, prefix: &str) -> Option<Self> {
        let (tag, _) = cid
            .strip_prefix(prefix)?
            .strip_prefix('_')?
            .split_once('_')?;
        Self::parse(tag)
    }

    /// Depth-progressive presets (`B-280`, `B-529`) require a 30-day rolling high window before trading.
    #[must_use]
    pub const fn uses_progressive_size(self) -> bool {
        matches!(self, Self::B280 | Self::B529)
    }

    /// Strategies that own their order sizing and TP policy (depth-progressive or constant-USD)
    /// and support `size_multiplier` (`0.5..=3.0`, step `0.1`).
    #[must_use]
    pub const fn uses_model_sizing(self) -> bool {
        matches!(
            self,
            Self::B280 | Self::B529 | Self::B129 | Self::B179 | Self::B927
        )
    }

    pub(crate) fn model_order_range(self) -> Option<std::ops::RangeInclusive<Decimal>> {
        match self {
            Self::B206 => None,
            Self::B280 => Some(Decimal::new(10, 3)..=Decimal::new(50, 3)),
            Self::B529 => Some(Decimal::new(15, 3)..=Decimal::new(50, 3)),
            Self::B129 => Some(Decimal::new(5, 3)..=Decimal::new(250, 3)),
            Self::B179 => Some(Decimal::new(5, 3)..=Decimal::new(30, 3)),
            Self::B927 => Some(Decimal::new(10, 3)..=Decimal::new(50, 3)),
        }
    }

    /// Scale the model's order qty range (`base_min..=base_max`) by `mult`, floored to `step_size`.
    /// For constant-USD models (`B-129`, `B-179`), dialing `mult < 1.0` keeps the upper bound at
    /// `base_max` so exchange min-notional flooring never triggers a false `SIZE_OUTSIDE_RANGE`.
    #[must_use]
    pub fn scaled_model_order_range(
        self,
        mult: Decimal,
        step_size: Decimal,
    ) -> Option<std::ops::RangeInclusive<Decimal>> {
        let base = self.model_order_range()?;
        let step = if step_size > Decimal::ZERO {
            step_size
        } else {
            Decimal::new(1, 3)
        };
        let lo = round_down(*base.start() * mult, step).unwrap_or(*base.start());
        let hi_mult = if self.uses_progressive_size() {
            mult
        } else {
            mult.max(Decimal::ONE)
        };
        let hi = round_down(*base.end() * hi_mult, step).unwrap_or(*base.end());
        Some(lo..=hi)
    }

    /// Backwards-compatible alias for `scaled_model_order_range`.
    #[must_use]
    pub fn scaled_progressive_order_range(
        self,
        mult: Decimal,
        step_size: Decimal,
    ) -> Option<std::ops::RangeInclusive<Decimal>> {
        self.scaled_model_order_range(mult, step_size)
    }

    /// Identify the model whose signal spec matches (`None` for B-428 / unknown specs).
    #[must_use]
    pub fn from_signal_spec(spec: &str) -> Option<Self> {
        let sig = spec.split('@').next().unwrap_or("").trim();
        Self::ALL.into_iter().find(|m| m.signal_spec() == sig)
    }

    /// Overlay this model's strategy logic onto `cfg`, leaving portfolio/user settings untouched.
    pub fn apply(self, cfg: &mut RuntimeConfig) {
        cfg.signal_spec = self.signal_spec().into();
        cfg.tp_mode = TpMode::NetDyn;
        let mult = quantize_size_multiplier(cfg.size_multiplier).unwrap_or(Decimal::ONE);
        cfg.max_order_qty = self
            .scaled_model_order_range(mult, Decimal::new(1, 3))
            .map(|range| *range.end());
        match self {
            Self::B206 => {
                cfg.spacing_spec = "atr_60_4.5_0.35_1.40".into();
                cfg.tp_spec = "net_dyn".into();
                cfg.size_spec = None;
                cfg.size_multiplier = 1.0;
            }
            Self::B280 => {
                cfg.spacing_spec = "ewma_logret_30_3.5_1.6_0.1_1.4".into();
                // Use the net-protected policy even if a previous model had a manual TP override.
                cfg.tp_spec = "net_fixed_1.5".into();
                cfg.size_spec = Some("size_prog_0.01_0.05".into());
            }
            Self::B529 => {
                cfg.spacing_spec = "inv_convex_0.3_3.2_4.5_0.3_2.0".into();
                cfg.tp_spec = "net_decay_1.5_0.30_36".into();
                cfg.size_spec = Some("size_prog_0.015_0.05".into());
            }
            Self::B129 => {
                cfg.spacing_spec = "fixed_1.0".into();
                cfg.tp_spec = "net_fixed_4.0".into();
                cfg.size_spec = Some("size_usd_85".into());
            }
            Self::B179 => {
                cfg.spacing_spec = "fixed_0.40".into();
                cfg.tp_spec = "net_fixed_1.0".into();
                cfg.size_spec = Some("size_usd_25_0.005_0.03".into());
            }
            Self::B927 => {
                cfg.spacing_spec = "asym_convex_0.1_1.8_4.2_3.0_0.1_1.4".into();
                cfg.tp_spec = "net_vdecay_1.8_0.35_1.8_0.22_20".into();
                cfg.size_spec = Some("size_usd_35_0.01_0.05".into());
            }
        }
    }
}

/// Safe Deployment Ladder execution modes (Step 2 Shadow -> Step 3 Canary -> Step 4 Live).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionMode {
    /// Connects to live WebSocket feeds, computes exact decisions & RiskGate audits, sends ZERO orders.
    Shadow,
    /// Simulates Maker order matching locally on live WebSocket ticks, sends ZERO real orders.
    Paper,
    /// Real exchange execution clamped strictly by `canary_max_open_qty` hard ceiling.
    Canary,
    /// Full live execution gated by `risk_gate::ApprovedOrder` and Kill Switches.
    Live,
}

impl ExecutionMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shadow => "SHADOW",
            Self::Paper => "PAPER",
            Self::Canary => "CANARY",
            Self::Live => "LIVE",
        }
    }

    #[must_use]
    pub const fn sends_live_orders(self) -> bool {
        matches!(self, Self::Canary | Self::Live)
    }
}

/// Complete Plan Z1 runtime configuration matching `engine.py::Z1BotConfig` + Canary/Safety caps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuntimeConfig {
    pub mode: ExecutionMode,
    pub symbol: String,
    #[serde(default)]
    pub product_type: ProductType,
    pub zone_low: Decimal,
    pub zone_high: Decimal,
    pub max_open_qty: Decimal,
    pub canary_max_open_qty: Decimal,
    pub base_order_qty: Decimal,
    #[serde(default)]
    pub max_order_qty: Option<Decimal>,
    pub auto_min_notional: bool,
    pub min_notional_usdc: Decimal,
    pub signal_spec: String,
    pub spacing_spec: String,
    #[serde(default = "default_tp_spec")]
    pub tp_spec: String,
    pub tp_mode: TpMode,
    pub tp_net_pct: Decimal,
    pub tp_fee_buffer_pct: Decimal,
    pub time_in_force: String,
    pub client_prefix: String,
    pub poll_interval_sec: f64,
    pub account_refresh_sec: f64,
    pub max_feed_stale_ms: i64,
    pub max_spread_bps: Decimal,
    pub max_portfolio_loss_usd: Decimal,
    pub enforce_long_put_markup: bool,
    #[serde(default = "default_initial_capital_usdc")]
    pub initial_capital_usdc: f64,
    /// When true, engine boots paused (`running = false`) regardless of execution mode.
    #[serde(default)]
    pub start_paused: bool,
    /// Optional depth/level-aware SizeProvider spec (e.g. `size_prog_0.01_0.05`).
    /// `None` keeps the legacy fixed `base_order_qty` sizing.
    #[serde(default)]
    pub size_spec: Option<String>,
    /// User-configurable model sizing multiplier (`0.5..=3.0`, step `0.1`, default `1.0`)
    /// for model-sized strategies (B-280, B-529, B-129, B-179). Manual-size models keep `1.0`.
    #[serde(default = "default_size_multiplier")]
    pub size_multiplier: f64,
    /// Number of closed 1m klines fetched at boot to warm signal/spacing/size state.
    #[serde(default = "default_warmup_1m_bars")]
    pub warmup_1m_bars: usize,
    /// Portfolio-wide guard: gross bot exposure (held + pending BUY notional, ALL engines) must stay
    /// <= this multiple of real account equity. New BUYs are blocked above it (live/canary only).
    #[serde(default = "default_max_portfolio_gross_leverage")]
    pub max_portfolio_gross_leverage: f64,
    /// When true, the sleeve blocks all new BUY orders and cancels any resting OPEN_BUY while
    /// keeping protective TP placement/fills/reconciliation active until inventory drains to 0.
    #[serde(default)]
    pub drain_only: bool,
    /// Optional per-sleeve O12 worst-case drawdown cap (`<= master max_portfolio_loss_usd`).
    /// When `Some`, BUY entries must satisfy both the sleeve O12 cap and the Master Asset O12 cap.
    #[serde(default)]
    pub sleeve_o12_loss_cap_usd: Option<Decimal>,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            mode: ExecutionMode::Shadow,
            symbol: "ETHUSDC".into(),
            product_type: ProductType::UsdM,
            zone_low: Decimal::from(1000),
            zone_high: Decimal::from(2000),
            max_open_qty: Decimal::new(20, 2),        // 0.20 ETH
            canary_max_open_qty: Decimal::new(10, 2), // 0.10 ETH hard ceiling in Canary mode
            base_order_qty: Decimal::new(12, 3),      // 0.012 ETH
            max_order_qty: None,
            auto_min_notional: true,
            min_notional_usdc: Decimal::new(205, 1), // 20.5 USDC
            signal_spec: "tf5m:spring_hooke_45_-0.5_0.6".into(),
            spacing_spec: "atr_60_4.5_0.35_1.40".into(),
            tp_spec: "net_dyn".into(),
            tp_mode: TpMode::NetDyn,
            tp_net_pct: Decimal::new(15, 1),       // 1.5%
            tp_fee_buffer_pct: Decimal::new(5, 2), // 0.05%
            time_in_force: "GTX".into(),
            client_prefix: "Z1B218".into(),
            poll_interval_sec: 0.25,
            account_refresh_sec: 4.0,
            max_feed_stale_ms: 5_000,
            max_spread_bps: Decimal::from(25),
            max_portfolio_loss_usd: Decimal::from(750),
            enforce_long_put_markup: false,
            initial_capital_usdc: 750.0,
            start_paused: false,
            size_spec: None,
            size_multiplier: 1.0,
            warmup_1m_bars: 1500,
            max_portfolio_gross_leverage: 5.0,
            drain_only: false,
            sleeve_o12_loss_cap_usd: None,
        }
    }
}

impl RuntimeConfig {
    /// Stable identities for the primary ETH ledger and independent ETH ledgers.
    /// A symbol alone is never enough to infer ownership.
    #[must_use]
    pub fn eth_bot_number(&self) -> Option<u8> {
        if self.product_type.is_coin_m() || !self.symbol.eq_ignore_ascii_case("ETHUSDC") {
            return None;
        }
        match self.client_prefix.as_bytes() {
            b"Z1B218" => Some(1),
            [b'Z', b'1', b'E', b'0', b'0', n @ b'2'..=b'8'] => Some(*n - b'0'),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_eth_bot(&self) -> bool {
        self.eth_bot_number().is_some()
    }

    #[must_use]
    pub fn is_extra_eth(&self) -> bool {
        self.eth_bot_number().is_some_and(|n| n > 1)
    }

    /// Owner-authorized COIN-M Inverse preset for `SOLUSD_PERP` running `B-428`
    /// (`tf30m:rsi_trend_21_50_50@asym_vol_45_2.4_5.0_1.5_4.0@net_fixed_1.5`,
    /// `$10`/contract, `Cap 30`, Capital `$600` = `10 SOL`, `Zone $28–$120`, `L_max $240`).
    ///
    /// Always boots paused (`start_paused = true`) so it NEVER auto-trades on startup.
    #[must_use]
    pub fn sol_b428_coinm_default() -> Self {
        Self {
            mode: ExecutionMode::Shadow,
            symbol: "SOLUSD_PERP".into(),
            product_type: ProductType::CoinM {
                contract_size_usd: Decimal::from(10),
            },
            zone_low: Decimal::from(28),
            zone_high: Decimal::from(120),
            max_open_qty: Decimal::from(30),
            canary_max_open_qty: Decimal::from(5),
            base_order_qty: Decimal::ONE,
            max_order_qty: Some(Decimal::ONE),
            auto_min_notional: false,
            min_notional_usdc: Decimal::from(10),
            signal_spec: "tf30m:rsi_trend_21_50_50".into(),
            spacing_spec: "asym_vol_45_2.4_5.0_1.5_4.0".into(),
            tp_spec: "net_fixed_1.5".into(),
            tp_mode: TpMode::NetDyn,
            tp_net_pct: Decimal::new(15, 1),       // 1.5%
            tp_fee_buffer_pct: Decimal::new(5, 2), // 0.05%
            time_in_force: "GTX".into(),
            client_prefix: "Z1B428".into(),
            poll_interval_sec: 0.25,
            account_refresh_sec: 4.0,
            // COIN-M SOLUSD_PERP bookTicker only emits on BBO changes and can stay quiet 5-12s.
            max_feed_stale_ms: 20_000,
            max_spread_bps: Decimal::from(25),
            max_portfolio_loss_usd: Decimal::from(600),
            enforce_long_put_markup: false,
            initial_capital_usdc: 600.0,
            start_paused: true,
            size_spec: None,
            size_multiplier: 1.0,
            warmup_1m_bars: 1500,
            max_portfolio_gross_leverage: 5.0,
            drain_only: false,
            sleeve_o12_loss_cap_usd: None,
        }
    }

    /// Select B-280 on the same, initially paused ETHUSDC ledger.
    #[must_use]
    pub fn eth_b280_usdm_default() -> Self {
        let mut cfg = Self {
            start_paused: true,
            ..Self::default()
        };
        StrategyModel::B280.apply(&mut cfg);
        cfg
    }

    /// Owner-selected USD-M preset for `ETHUSDC` running Beta `B-529`
    /// (`tf5m:ema_13_55@inv_convex_0.3_3.2_4.5_0.3_2.0@net_decay_1.5_0.30_36@size_prog_0.015_0.05`).
    ///
    /// Same ETHUSDC portfolio as B-206 (shared `client_prefix = Z1B218` + ledger): inherited lots,
    /// their TPs and realized CF carry over; new entries are tagged `Z1B218_B529_...`.
    /// Only the strategy changes. Capital, total position and loss limits match the ETH defaults.
    /// Always boots paused (`start_paused = true`).
    #[must_use]
    pub fn eth_b529_usdm_default() -> Self {
        let mut cfg = Self {
            start_paused: true,
            ..Self::default()
        };
        StrategyModel::B529.apply(&mut cfg);
        cfg
    }

    /// Owner-selected USD-M preset for `ETHUSDC` running Beta `B-129`
    /// (`rsi_trend_28_50_50@fixed_1.0@net_fixed_4.0@size_usd_85`).
    /// Always boots paused (`start_paused = true`).
    #[must_use]
    pub fn eth_b129_usdm_default() -> Self {
        let mut cfg = Self {
            start_paused: true,
            ..Self::default()
        };
        StrategyModel::B129.apply(&mut cfg);
        cfg
    }

    /// Owner-selected USD-M preset for `ETHUSDC` running Beta `B-179`
    /// (`reynolds_lam_30_0.45@fixed_0.40@net_fixed_1.0@size_usd_25_0.005_0.03`).
    /// Always boots paused (`start_paused = true`).
    #[must_use]
    pub fn eth_b179_usdm_default() -> Self {
        let mut cfg = Self {
            start_paused: true,
            ..Self::default()
        };
        StrategyModel::B179.apply(&mut cfg);
        cfg
    }

    /// Owner-selected USD-M preset for `ETHUSDC` running Beta `B-927`
    /// (`tf5m:choppiness_grid_20_50@asym_convex_0.1_1.8_4.2_3.0_0.1_1.4@net_vdecay_1.8_0.35_1.8_0.22_20@size_usd_35_0.01_0.05`).
    /// Always boots paused (`start_paused = true`).
    #[must_use]
    pub fn eth_b927_usdm_default() -> Self {
        let mut cfg = Self {
            start_paused: true,
            ..Self::default()
        };
        StrategyModel::B927.apply(&mut cfg);
        cfg
    }
    /// Effective exposure cap: strictly clamps `max_open_qty <= canary_max_open_qty` in `Canary` mode.
    #[must_use]
    pub fn effective_max_open_qty(&self) -> Decimal {
        match self.mode {
            ExecutionMode::Canary => self.max_open_qty.min(self.canary_max_open_qty),
            _ => self.max_open_qty,
        }
    }

    /// Display unit for order/position quantities (`"CTS"` for COIN-M contracts, base asset for USD-M).
    #[must_use]
    pub fn qty_unit(&self) -> String {
        if self.product_type.is_coin_m() {
            "CTS".into()
        } else {
            self.symbol
                .strip_suffix("USDC")
                .or_else(|| self.symbol.strip_suffix("USDT"))
                .unwrap_or("ETH")
                .to_string()
        }
    }

    /// Settlement / fee currency unit (`"SOL"` for `SOLUSD_PERP`, `"USDC"` for `ETHUSDC`).
    #[must_use]
    pub fn settlement_unit(&self) -> String {
        if self.product_type.is_coin_m() {
            self.symbol
                .strip_suffix("USD_PERP")
                .or_else(|| self.symbol.split("USD_").next())
                .or_else(|| self.symbol.strip_suffix("USD"))
                .filter(|s| !s.is_empty())
                .unwrap_or("COIN")
                .to_string()
        } else if self.symbol.ends_with("USDT") {
            "USDT".into()
        } else {
            "USDC".into()
        }
    }
}
