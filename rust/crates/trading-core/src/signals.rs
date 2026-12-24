use std::collections::VecDeque;

use crate::bar::{Bar, SignalValue};
use crate::error::{CoreError, CoreResult};

/// Strictly causal closed-bar signal provider contract (zero lookahead).
pub trait SignalProvider: Send {
    fn name(&self) -> &str;
    fn reset(&mut self);
    fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue;
}

/// Always-armed signal for simultaneous two-sided pure grid baselines.
#[derive(Debug, Clone)]
pub struct PureGridSignal {
    name: String,
}

impl PureGridSignal {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl SignalProvider for PureGridSignal {
    fn name(&self) -> &str {
        &self.name
    }

    fn reset(&mut self) {}

    fn on_closed_bar(&mut self, _bar: &Bar) -> SignalValue {
        SignalValue::Armed
    }
}

/// Physics Hooke's Law grid gate (`spring_hooke_<period>_<z_buy>_<z_sell>`).
///
/// Pauses buys (`-1`) when displacement `(close - ema) / atr >= z_sell` and re-arms (`+1`)
/// when displacement `<= z_buy`. Exact streaming parity with Python `SpringHookeSignal`.
#[derive(Debug, Clone)]
pub struct SpringHookeSignal {
    period: usize,
    z_buy: f64,
    z_sell: f64,
    name: String,
    ema: Option<f64>,
    atr: Option<f64>,
    prev_close: Option<f64>,
    alpha: f64,
    state: SignalValue,
}

impl SpringHookeSignal {
    pub fn new(period: usize, z_buy: f64, z_sell: f64, name: Option<String>) -> CoreResult<Self> {
        if period < 5 {
            return Err(CoreError::InvalidParameter(
                "SpringHookeSignal period must be >= 5".into(),
            ));
        }
        if !z_buy.is_finite() || !z_sell.is_finite() {
            return Err(CoreError::InvalidParameter(
                "SpringHookeSignal thresholds must be finite".into(),
            ));
        }
        let label = name.unwrap_or_else(|| format!("spring_hooke_{period}_{z_buy}_{z_sell}"));
        Ok(Self {
            period,
            z_buy,
            z_sell,
            name: label,
            ema: None,
            atr: None,
            prev_close: None,
            alpha: 2.0 / (period as f64 + 1.0),
            state: SignalValue::Armed,
        })
    }

    #[must_use]
    pub const fn period(&self) -> usize {
        self.period
    }

    #[must_use]
    pub const fn ema(&self) -> Option<f64> {
        self.ema
    }

    #[must_use]
    pub const fn atr(&self) -> Option<f64> {
        self.atr
    }
}

impl SignalProvider for SpringHookeSignal {
    fn name(&self) -> &str {
        &self.name
    }

    fn reset(&mut self) {
        self.ema = None;
        self.atr = None;
        self.prev_close = None;
        self.state = SignalValue::Armed;
    }

    fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue {
        let c = bar.close;
        let h = bar.high;
        let l = bar.low;
        let tr = match self.prev_close {
            None => h - l,
            Some(pc) => (h - l).max((h - pc).abs()).max((l - pc).abs()),
        };
        self.prev_close = Some(c);
        self.ema = Some(match self.ema {
            None => c,
            Some(prev) => self.alpha * c + (1.0 - self.alpha) * prev,
        });
        self.atr = Some(match self.atr {
            None => tr,
            Some(prev) => self.alpha * tr + (1.0 - self.alpha) * prev,
        });
        if let (Some(ema), Some(atr)) = (self.ema, self.atr) {
            if atr > 1e-12 {
                let disp = (c - ema) / atr;
                if disp <= self.z_buy {
                    self.state = SignalValue::Armed;
                } else if disp >= self.z_sell {
                    self.state = SignalValue::Paused;
                }
            }
        }
        self.state
    }
}

/// Physics Fluid Dynamics gate (`reynolds_lam_<period>_<re_max>`).
///
/// Enables grid (`+1`) in turbulent chop and pauses (`-1`) during laminar waterfall crashes where
/// net downward displacement over `period` bars exceeds `re_max` of total path length.
/// Exact streaming parity with Python `alpha_mining.strategy.lgb154::ReynoldsLaminarSignal`.
#[derive(Debug, Clone)]
pub struct ReynoldsLaminarSignal {
    period: usize,
    re_max: f64,
    name: String,
    closes: VecDeque<f64>,
    state: SignalValue,
}

impl ReynoldsLaminarSignal {
    pub fn new(period: usize, re_max: f64, name: Option<String>) -> CoreResult<Self> {
        if period < 5 {
            return Err(CoreError::InvalidParameter(
                "ReynoldsLaminarSignal period must be >= 5".into(),
            ));
        }
        if !re_max.is_finite() || re_max <= 0.0 {
            return Err(CoreError::InvalidParameter(
                "ReynoldsLaminarSignal re_max must be finite and > 0".into(),
            ));
        }
        let label = name.unwrap_or_else(|| format!("reynolds_lam_{period}_{re_max}"));
        Ok(Self {
            period,
            re_max,
            name: label,
            closes: VecDeque::with_capacity(period + 2),
            state: SignalValue::Armed,
        })
    }
}

impl SignalProvider for ReynoldsLaminarSignal {
    fn name(&self) -> &str {
        &self.name
    }

    fn reset(&mut self) {
        self.closes.clear();
        self.state = SignalValue::Armed;
    }

    fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue {
        self.closes.push_back(bar.close);
        if self.closes.len() > self.period + 1 {
            self.closes.pop_front();
        }
        if self.closes.len() <= self.period {
            return self.state;
        }
        let first = self.closes.front().copied().unwrap_or(bar.close);
        let last = self.closes.back().copied().unwrap_or(bar.close);
        let net = last - first;
        let mut path = 0.0_f64;
        for i in 1..self.closes.len() {
            path += (self.closes[i] - self.closes[i - 1]).abs();
        }
        let re_ratio = net.abs() / path.max(1e-12);
        if net < 0.0 && re_ratio >= self.re_max {
            self.state = SignalValue::Paused;
        } else {
            self.state = SignalValue::Armed;
        }
        self.state
    }
}

/// Wilder RSI trend-regime gate (`rsi_trend_<period>_<buy_below>_<sell_above>`).
///
/// Exact 1:1 streaming parity with Python `lgb154.py::RsiRegimeSignal(..., mode="trend")`:
/// - Bar 0 initializes `prev_close` and returns `Neutral (0)`.
/// - Bars `1..period` accumulate gains/losses and return `Neutral (0)`.
/// - Bar `period` seeds SMA `avg_gain = gain_sum / period`, `avg_loss = loss_sum / period`.
/// - Subsequent bars update via Wilder RMA `(prev * (period - 1) + val) / period`.
/// - `rsi > sell_above` -> `Armed (+1)`, `rsi < buy_below` -> `Paused (-1)`, else `Neutral (0)`.
#[derive(Debug, Clone)]
pub struct RsiTrendSignal {
    period: usize,
    buy_below: f64,
    sell_above: f64,
    name: String,
    prev_close: Option<f64>,
    count: usize,
    gain_sum: f64,
    loss_sum: f64,
    avg_gain: Option<f64>,
    avg_loss: Option<f64>,
    last_rsi: Option<f64>,
}

impl RsiTrendSignal {
    pub fn new(
        period: usize,
        buy_below: f64,
        sell_above: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        if period < 2 {
            return Err(CoreError::InvalidParameter(
                "RsiTrendSignal period must be >= 2".into(),
            ));
        }
        if !(buy_below.is_finite()
            && sell_above.is_finite()
            && buy_below > 0.0
            && buy_below <= sell_above
            && sell_above < 100.0)
        {
            return Err(CoreError::InvalidParameter(format!(
                "RsiTrendSignal requires 0 < buy_below <= sell_above < 100, got [{buy_below}, {sell_above}]"
            )));
        }
        let label = name.unwrap_or_else(|| format!("rsi_trend_{period}_{buy_below}_{sell_above}"));
        Ok(Self {
            period,
            buy_below,
            sell_above,
            name: label,
            prev_close: None,
            count: 0,
            gain_sum: 0.0,
            loss_sum: 0.0,
            avg_gain: None,
            avg_loss: None,
            last_rsi: None,
        })
    }

    #[must_use]
    pub const fn period(&self) -> usize {
        self.period
    }

    #[must_use]
    pub const fn buy_below(&self) -> f64 {
        self.buy_below
    }

    #[must_use]
    pub const fn sell_above(&self) -> f64 {
        self.sell_above
    }

    #[must_use]
    pub const fn rsi(&self) -> Option<f64> {
        self.last_rsi
    }
}

impl SignalProvider for RsiTrendSignal {
    fn name(&self) -> &str {
        &self.name
    }

    fn reset(&mut self) {
        self.prev_close = None;
        self.count = 0;
        self.gain_sum = 0.0;
        self.loss_sum = 0.0;
        self.avg_gain = None;
        self.avg_loss = None;
        self.last_rsi = None;
    }

    fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue {
        let c = bar.close;
        let Some(prev) = self.prev_close else {
            self.prev_close = Some(c);
            return SignalValue::Neutral;
        };
        let delta = c - prev;
        self.prev_close = Some(c);
        let gain = if delta > 0.0 { delta } else { 0.0 };
        let loss = if delta < 0.0 { -delta } else { 0.0 };
        self.count += 1;

        let period_f = self.period as f64;
        if self.count < self.period {
            self.gain_sum += gain;
            self.loss_sum += loss;
            return SignalValue::Neutral;
        }
        let (avg_gain, avg_loss) = if self.count == self.period {
            self.gain_sum += gain;
            self.loss_sum += loss;
            let ag = self.gain_sum / period_f;
            let al = self.loss_sum / period_f;
            self.avg_gain = Some(ag);
            self.avg_loss = Some(al);
            (ag, al)
        } else {
            let prev_ag = self.avg_gain.unwrap_or(0.0);
            let prev_al = self.avg_loss.unwrap_or(0.0);
            let ag = (prev_ag * (self.period - 1) as f64 + gain) / period_f;
            let al = (prev_al * (self.period - 1) as f64 + loss) / period_f;
            self.avg_gain = Some(ag);
            self.avg_loss = Some(al);
            (ag, al)
        };

        let rsi = if avg_loss == 0.0 {
            if avg_gain > 0.0 {
                100.0
            } else {
                50.0
            }
        } else {
            let rs = avg_gain / avg_loss;
            100.0 - (100.0 / (1.0 + rs))
        };
        self.last_rsi = Some(rsi);

        if rsi > self.sell_above {
            SignalValue::Armed
        } else if rsi < self.buy_below {
            SignalValue::Paused
        } else {
            SignalValue::Neutral
        }
    }
}

/// Supported higher timeframes for causal 1m -> HTF Beta signal aggregation.
fn timeframe_ms(label: &str) -> CoreResult<i64> {
    match label {
        "5m" => Ok(300_000),
        "15m" => Ok(900_000),
        "30m" => Ok(1_800_000),
        _ => Err(CoreError::InvalidParameter(format!(
            "unsupported beta signal timeframe {label:?}; expected 5m, 15m, or 30m"
        ))),
    }
}

/// Causal 1m -> higher-timeframe (`5m`/`15m`/`30m`) signal adapter.
///
/// Exact 1:1 parity with Python `TimeframeSignalAdapter`.
pub struct TimeframeSignalAdapter {
    tf_ms: i64,
    inner: Box<dyn SignalProvider>,
    name: String,
    cur_bucket: Option<i64>,
    o: f64,
    h: f64,
    l: f64,
    c: f64,
    v: f64,
    last_signal: SignalValue,
}

impl TimeframeSignalAdapter {
    pub fn new(
        timeframe: &str,
        inner: Box<dyn SignalProvider>,
        name: Option<String>,
    ) -> CoreResult<Self> {
        let tf_key = timeframe.trim().to_ascii_lowercase();
        let tf_ms = timeframe_ms(&tf_key)?;
        let label = name.unwrap_or_else(|| format!("tf{tf_key}:{}", inner.name()));
        let mut adapter = Self {
            tf_ms,
            inner,
            name: label,
            cur_bucket: None,
            o: 0.0,
            h: 0.0,
            l: 0.0,
            c: 0.0,
            v: 0.0,
            last_signal: SignalValue::Neutral,
        };
        adapter.reset();
        Ok(adapter)
    }
}

impl SignalProvider for TimeframeSignalAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn reset(&mut self) {
        self.inner.reset();
        self.cur_bucket = None;
        self.o = 0.0;
        self.h = 0.0;
        self.l = 0.0;
        self.c = 0.0;
        self.v = 0.0;
        self.last_signal = SignalValue::Neutral;
    }

    fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue {
        let bucket = bar.open_time_ms.div_euclid(self.tf_ms) * self.tf_ms;
        if let Some(prev_bucket) = self.cur_bucket {
            if bucket != prev_bucket {
                let closed = Bar {
                    open_time_ms: prev_bucket,
                    open: self.o,
                    high: self.h,
                    low: self.l,
                    close: self.c,
                    volume: self.v,
                    close_time_ms: prev_bucket + self.tf_ms - 1,
                };
                self.last_signal = self.inner.on_closed_bar(&closed);
                self.cur_bucket = None;
            }
        }

        if self.cur_bucket.is_none() {
            self.cur_bucket = Some(bucket);
            self.o = bar.open;
            self.h = bar.high;
            self.l = bar.low;
            self.c = bar.close;
            self.v = bar.volume;
        } else {
            if bar.high > self.h {
                self.h = bar.high;
            }
            if bar.low < self.l {
                self.l = bar.low;
            }
            self.c = bar.close;
            self.v += bar.volume;
        }

        if let Some(cur) = self.cur_bucket {
            if bar.open_time_ms + 60_000 >= cur + self.tf_ms {
                let closed = Bar {
                    open_time_ms: cur,
                    open: self.o,
                    high: self.h,
                    low: self.l,
                    close: self.c,
                    volume: self.v,
                    close_time_ms: cur + self.tf_ms - 1,
                };
                self.last_signal = self.inner.on_closed_bar(&closed);
                self.cur_bucket = None;
            }
        }

        self.last_signal
    }
}

/// Fast/slow EMA crossover regime gate (`ema_<fast>_<slow>`, e.g. B-529 `ema_13_55`).
///
/// Exact streaming parity with Python `lgb154.py::EmaCrossSignal`: both EMAs seed on the first
/// close; returns `Neutral (0)` until `slow_period` bars have been seen, then `Armed (+1)` when
/// `EMA_fast > EMA_slow`, `Paused (-1)` when below, `Neutral (0)` when equal.
#[derive(Debug, Clone)]
pub struct EmaCrossSignal {
    fast_period: usize,
    slow_period: usize,
    name: String,
    alpha_fast: f64,
    alpha_slow: f64,
    count: usize,
    ema_fast: Option<f64>,
    ema_slow: Option<f64>,
}

impl EmaCrossSignal {
    pub fn new(fast_period: usize, slow_period: usize, name: Option<String>) -> CoreResult<Self> {
        if fast_period < 1 || slow_period <= fast_period {
            return Err(CoreError::InvalidParameter(
                "EmaCrossSignal requires 1 <= fast_period < slow_period".into(),
            ));
        }
        Ok(Self {
            fast_period,
            slow_period,
            name: name.unwrap_or_else(|| format!("ema_{fast_period}_{slow_period}")),
            alpha_fast: 2.0 / (fast_period as f64 + 1.0),
            alpha_slow: 2.0 / (slow_period as f64 + 1.0),
            count: 0,
            ema_fast: None,
            ema_slow: None,
        })
    }

    #[must_use]
    pub const fn periods(&self) -> (usize, usize) {
        (self.fast_period, self.slow_period)
    }
}

impl SignalProvider for EmaCrossSignal {
    fn name(&self) -> &str {
        &self.name
    }

    fn reset(&mut self) {
        self.count = 0;
        self.ema_fast = None;
        self.ema_slow = None;
    }

    fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue {
        let c = bar.close;
        let (fast, slow) = match (self.ema_fast, self.ema_slow) {
            (Some(f), Some(s)) => (
                self.alpha_fast * c + (1.0 - self.alpha_fast) * f,
                self.alpha_slow * c + (1.0 - self.alpha_slow) * s,
            ),
            _ => (c, c),
        };
        self.ema_fast = Some(fast);
        self.ema_slow = Some(slow);
        self.count += 1;
        if self.count < self.slow_period {
            return SignalValue::Neutral;
        }
        if fast > slow {
            SignalValue::Armed
        } else if fast < slow {
            SignalValue::Paused
        } else {
            SignalValue::Neutral
        }
    }
}

/// Dreiss Choppiness Index Grid Signal (`choppiness_grid_<period>_<chop_min>`).
///
/// Exact 1:1 causal parity with Python `lgb154.py::ChoppinessGridSignal`:
/// - Sideways/choppy markets (`CI >= chop_min`): `+1` when `close <= ema`, `-1` above `ema`.
/// - Trending markets (`CI < chop_min`): `-1` when `close < ema` (blocks knife-catching),
///   `+1` when `close >= ema` (buys shallow pullbacks in uptrends).
#[derive(Debug, Clone)]
pub struct ChoppinessGridSignal {
    period: usize,
    chop_min: f64,
    log_n: f64,
    ema_alpha: f64,
    name: String,
    trs: VecDeque<f64>,
    highs: VecDeque<f64>,
    lows: VecDeque<f64>,
    prev_close: Option<f64>,
    ema: Option<f64>,
}

impl ChoppinessGridSignal {
    pub fn new(period: usize, chop_min: f64, name: Option<String>) -> CoreResult<Self> {
        if period < 5 || !chop_min.is_finite() || !(20.0..=80.0).contains(&chop_min) {
            return Err(CoreError::InvalidParameter(
                "ChoppinessGridSignal requires period >= 5 and 20 <= chop_min <= 80".into(),
            ));
        }
        let log_n = (period as f64).log10();
        let ema_alpha = 2.0 / (((period / 2).max(4) as f64) + 1.0);
        Ok(Self {
            period,
            chop_min,
            log_n,
            ema_alpha,
            name: name.unwrap_or_else(|| format!("choppiness_grid_{period}_{chop_min}")),
            trs: VecDeque::with_capacity(period),
            highs: VecDeque::with_capacity(period),
            lows: VecDeque::with_capacity(period),
            prev_close: None,
            ema: None,
        })
    }
}

impl SignalProvider for ChoppinessGridSignal {
    fn name(&self) -> &str {
        &self.name
    }

    fn reset(&mut self) {
        self.trs.clear();
        self.highs.clear();
        self.lows.clear();
        self.prev_close = None;
        self.ema = None;
    }

    fn on_closed_bar(&mut self, bar: &Bar) -> SignalValue {
        let c = bar.close;
        let h = bar.high;
        let l = bar.low;
        let tr = match self.prev_close {
            None => h - l,
            Some(pc) => (h - l).max((h - pc).abs()).max((l - pc).abs()),
        };
        if self.trs.len() == self.period {
            self.trs.pop_front();
        }
        if self.highs.len() == self.period {
            self.highs.pop_front();
        }
        if self.lows.len() == self.period {
            self.lows.pop_front();
        }
        self.trs.push_back(tr);
        self.highs.push_back(h);
        self.lows.push_back(l);
        let ema = match self.ema {
            None => c,
            Some(prev) => self.ema_alpha * c + (1.0 - self.ema_alpha) * prev,
        };
        self.ema = Some(ema);
        self.prev_close = Some(c);
        if self.trs.len() < self.period {
            return if c <= ema {
                SignalValue::Armed
            } else {
                SignalValue::Paused
            };
        }
        let max_h = self
            .highs
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let min_l = self.lows.iter().copied().fold(f64::INFINITY, f64::min);
        let rng = max_h - min_l;
        // Neumaier compensated sum matches CPython >= 3.12 sum().
        let mut sum_tr = 0.0_f64;
        let mut comp = 0.0_f64;
        for &x in &self.trs {
            let t = sum_tr + x;
            if sum_tr.abs() >= x.abs() {
                comp += (sum_tr - t) + x;
            } else {
                comp += (x - t) + sum_tr;
            }
            sum_tr = t;
        }
        if comp != 0.0 && comp.is_finite() {
            sum_tr += comp;
        }
        let ci = 100.0 * (sum_tr / rng.max(1e-12)).max(1.0).log10() / self.log_n;
        if ci >= self.chop_min {
            if c <= ema {
                SignalValue::Armed
            } else {
                SignalValue::Paused
            }
        } else if c < ema {
            SignalValue::Paused
        } else {
            SignalValue::Armed
        }
    }
}

/// Build a `SignalProvider` from a compact Plan Z1 spec (e.g., `tf5m:spring_hooke_45_-0.5_0.6`).
pub fn create_signal_provider(spec: &str) -> CoreResult<Box<dyn SignalProvider>> {
    let raw = spec.trim();
    if raw.is_empty() {
        return Err(CoreError::InvalidParameter(
            "signal spec must be non-empty".into(),
        ));
    }
    let sig_part = raw
        .split('@')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if let Some((tf_prefix, inner_key)) = sig_part.split_once(':') {
        if !tf_prefix.starts_with("tf") || inner_key.is_empty() || inner_key.contains(':') {
            return Err(CoreError::UnknownSpec(spec.to_string()));
        }
        let tf_label = &tf_prefix[2..];
        let inner = create_signal_provider(inner_key)?;
        let label = format!("tf{tf_label}:{}", inner.name());
        return Ok(Box::new(TimeframeSignalAdapter::new(
            tf_label,
            inner,
            Some(label),
        )?));
    }

    if matches!(sig_part.as_str(), "pure_grid" | "always_on" | "grid_only") {
        return Ok(Box::new(PureGridSignal::new("pure_grid")));
    }

    if sig_part == "ema_cross" {
        return Ok(Box::new(EmaCrossSignal::new(9, 21, None)?));
    }
    if let Some(rest) = sig_part.strip_prefix("ema_") {
        let parts: Vec<&str> = rest.split('_').collect();
        if parts.len() == 2
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        {
            let fast: usize = parts[0]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            let slow: usize = parts[1]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            return Ok(Box::new(EmaCrossSignal::new(
                fast,
                slow,
                Some(sig_part.clone()),
            )?));
        }
    }

    if let Some(rest) = sig_part.strip_prefix("spring_hooke_") {
        let parts: Vec<&str> = rest.split('_').collect();
        if parts.len() == 3 {
            let period: usize = parts[0]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            let z_buy: f64 = parts[1]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            let z_sell: f64 = parts[2]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            return Ok(Box::new(SpringHookeSignal::new(
                period,
                z_buy,
                z_sell,
                Some(sig_part),
            )?));
        }
    }

    if let Some(rest) = sig_part.strip_prefix("reynolds_lam_") {
        let parts: Vec<&str> = rest.split('_').collect();
        if parts.len() == 2 {
            let period: usize = parts[0]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            let re_max: f64 = parts[1]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            return Ok(Box::new(ReynoldsLaminarSignal::new(
                period,
                re_max,
                Some(sig_part),
            )?));
        }
    }

    if let Some(rest) = sig_part.strip_prefix("choppiness_grid_") {
        let parts: Vec<&str> = rest.split('_').collect();
        if parts.len() == 2 {
            let period: usize = parts[0]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            let chop_min: f64 = parts[1]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            return Ok(Box::new(ChoppinessGridSignal::new(
                period,
                chop_min,
                Some(sig_part),
            )?));
        }
    }

    if sig_part == "rsi_trend" {
        return Ok(Box::new(RsiTrendSignal::new(
            14,
            50.0,
            50.0,
            Some("rsi_trend_14_50_50".into()),
        )?));
    }

    if let Some(rest) = sig_part.strip_prefix("rsi_trend_") {
        let parts: Vec<&str> = rest.split('_').collect();
        if parts.len() == 3 {
            let period: usize = parts[0]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            let buy_below: f64 = parts[1]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            let sell_above: f64 = parts[2]
                .parse()
                .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
            return Ok(Box::new(RsiTrendSignal::new(
                period,
                buy_below,
                sell_above,
                Some(sig_part),
            )?));
        }
    }

    Err(CoreError::UnknownSpec(spec.to_string()))
}
