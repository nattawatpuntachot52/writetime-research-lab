use std::collections::VecDeque;

use crate::bar::Bar;
use crate::error::{CoreError, CoreResult};

fn clamp_f64(val: f64, lo: f64, hi: f64) -> f64 {
    val.max(lo).min(hi)
}

/// Dynamic or fixed grid spacing provider contract.
pub trait SpacingProvider: Send {
    fn name(&self) -> &str;
    fn min_spacing_pct(&self) -> f64;
    fn max_spacing_pct(&self) -> f64;
    fn reset(&mut self);
    fn on_closed_bar(&mut self, bar: &Bar);
    fn current_spacing_pct(&self, inventory_ratio: f64) -> f64;
}

/// Constant grid spacing provider (`fixed_<pct>`).
#[derive(Debug, Clone)]
pub struct FixedSpacing {
    pct: f64,
    name: String,
}

impl FixedSpacing {
    pub fn new(pct: f64, name: Option<String>) -> CoreResult<Self> {
        if !pct.is_finite() || !(0.02..=25.0).contains(&pct) {
            return Err(CoreError::InvalidParameter(format!(
                "invalid fixed spacing pct {pct}"
            )));
        }
        let label = name.unwrap_or_else(|| format!("fixed_{pct}"));
        Ok(Self { pct, name: label })
    }
}

impl SpacingProvider for FixedSpacing {
    fn name(&self) -> &str {
        &self.name
    }

    fn min_spacing_pct(&self) -> f64 {
        self.pct
    }

    fn max_spacing_pct(&self) -> f64 {
        self.pct
    }

    fn reset(&mut self) {}

    fn on_closed_bar(&mut self, _bar: &Bar) {}

    fn current_spacing_pct(&self, _inventory_ratio: f64) -> f64 {
        self.pct
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpacingEstimator {
    Atr,
    Parkinson,
}

/// Wilder True-Range ATR% or Parkinson High-Low Range Volatility spacing provider.
///
/// Exact 1:1 streaming parity with Python `AtrRangeSpacing`.
#[derive(Debug, Clone)]
pub struct AtrRangeSpacing {
    period: usize,
    multiplier: f64,
    estimator: SpacingEstimator,
    min_pct: f64,
    max_pct: f64,
    default_pct: f64,
    name: String,
    prev_close: Option<f64>,
    atr: Option<f64>,
    tr_sum: f64,
    count: usize,
    hl_sq_buf: VecDeque<f64>,
    hl_sq_sum: f64,
    last_vol_pct: Option<f64>,
}

impl AtrRangeSpacing {
    pub fn new(
        period: usize,
        multiplier: f64,
        estimator: SpacingEstimator,
        min_pct: f64,
        max_pct: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        if period < 2 || !multiplier.is_finite() || multiplier <= 0.0 {
            return Err(CoreError::InvalidParameter(
                "AtrRangeSpacing requires period >= 2 and multiplier > 0".into(),
            ));
        }
        if !min_pct.is_finite()
            || !max_pct.is_finite()
            || !(0.02..=25.0).contains(&min_pct)
            || !(min_pct..=25.0).contains(&max_pct)
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid spacing bounds [{min_pct}, {max_pct}]"
            )));
        }
        let est_label = match estimator {
            SpacingEstimator::Atr => "atr",
            SpacingEstimator::Parkinson => "parkinson",
        };
        let label = name.unwrap_or_else(|| format!("{est_label}_{period}_{multiplier}"));
        Ok(Self {
            period,
            multiplier,
            estimator,
            min_pct,
            max_pct,
            default_pct: clamp_f64(0.25, min_pct, max_pct),
            name: label,
            prev_close: None,
            atr: None,
            tr_sum: 0.0,
            count: 0,
            hl_sq_buf: VecDeque::with_capacity(period + 1),
            hl_sq_sum: 0.0,
            last_vol_pct: None,
        })
    }
}

impl SpacingProvider for AtrRangeSpacing {
    fn name(&self) -> &str {
        &self.name
    }

    fn min_spacing_pct(&self) -> f64 {
        self.min_pct
    }

    fn max_spacing_pct(&self) -> f64 {
        self.max_pct
    }

    fn reset(&mut self) {
        self.prev_close = None;
        self.atr = None;
        self.tr_sum = 0.0;
        self.count = 0;
        self.hl_sq_buf.clear();
        self.hl_sq_sum = 0.0;
        self.last_vol_pct = None;
    }

    fn on_closed_bar(&mut self, bar: &Bar) {
        let c = bar.close.max(1e-9);
        let h = bar.high.max(c);
        let l = bar.low.min(c).max(1e-9);
        self.count += 1;

        match self.estimator {
            SpacingEstimator::Atr => {
                let tr = match self.prev_close {
                    None => h - l,
                    Some(pc) => (h - l).max((h - pc).abs()).max((l - pc).abs()),
                };
                self.prev_close = Some(c);
                if self.count < self.period {
                    self.tr_sum += tr;
                    return;
                }
                if self.count == self.period {
                    self.tr_sum += tr;
                    self.atr = Some(self.tr_sum / self.period as f64);
                } else if let Some(prev_atr) = self.atr {
                    self.atr =
                        Some((prev_atr * (self.period - 1) as f64 + tr) / self.period as f64);
                }
                if let Some(atr) = self.atr {
                    self.last_vol_pct = Some((atr / c) * 100.0);
                }
            }
            SpacingEstimator::Parkinson => {
                let lr = (h / l).ln();
                let sq = lr * lr;
                self.hl_sq_buf.push_back(sq);
                self.hl_sq_sum += sq;
                if self.hl_sq_buf.len() > self.period {
                    if let Some(old) = self.hl_sq_buf.pop_front() {
                        self.hl_sq_sum -= old;
                    }
                }
                if (self.count & 8191) == 0 {
                    self.hl_sq_sum = self.hl_sq_buf.iter().sum();
                }
                let n = self.hl_sq_buf.len();
                if n >= self.period.min(10) {
                    let denom = 4.0 * n as f64 * std::f64::consts::LN_2;
                    self.last_vol_pct = Some(100.0 * (self.hl_sq_sum / denom).max(0.0).sqrt());
                }
            }
        }
    }

    fn current_spacing_pct(&self, _inventory_ratio: f64) -> f64 {
        match self.last_vol_pct {
            None => self.default_pct,
            Some(vol) => clamp_f64(self.multiplier * vol, self.min_pct, self.max_pct),
        }
    }
}

/// Asymmetric downside/upside log-return semideviation spacing (`asym_vol_<window>_<up>_<down>[_<min>_<max>]`).
///
/// Exact 1:1 streaming parity with Python `lgb154.py::AsymmetricDownsideVolSpacing`:
/// tightens spacing during calm/upward bars (`up_mult * max(sig_up, 0.5 * sig_dn)`) and
/// widens immediately during downward bars or downside-dominated volatility
/// (`down_mult * max(sig_dn, 0.5 * sig_up)`).
#[derive(Debug, Clone)]
pub struct AsymmetricDownsideVolSpacing {
    window: usize,
    up_mult: f64,
    down_mult: f64,
    min_pct: f64,
    max_pct: f64,
    default_pct: f64,
    name: String,
    up_sq: VecDeque<f64>,
    dn_sq: VecDeque<f64>,
    prev_close: Option<f64>,
    last_ret: f64,
}

impl AsymmetricDownsideVolSpacing {
    pub fn new(
        window: usize,
        up_mult: f64,
        down_mult: f64,
        min_pct: f64,
        max_pct: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        if window < 5
            || !up_mult.is_finite()
            || up_mult <= 0.0
            || !down_mult.is_finite()
            || down_mult <= 0.0
        {
            return Err(CoreError::InvalidParameter(
                "AsymmetricDownsideVolSpacing requires window >= 5, up_mult > 0, down_mult > 0"
                    .into(),
            ));
        }
        if !min_pct.is_finite()
            || !max_pct.is_finite()
            || !(0.02..=25.0).contains(&min_pct)
            || !(min_pct..=25.0).contains(&max_pct)
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid spacing bounds [{min_pct}, {max_pct}]"
            )));
        }
        let label = name.unwrap_or_else(|| {
            format!("asym_vol_{window}_{up_mult}_{down_mult}_{min_pct}_{max_pct}")
        });
        Ok(Self {
            window,
            up_mult,
            down_mult,
            min_pct,
            max_pct,
            default_pct: clamp_f64(0.5 * (min_pct + max_pct), min_pct, max_pct),
            name: label,
            up_sq: VecDeque::with_capacity(window),
            dn_sq: VecDeque::with_capacity(window),
            prev_close: None,
            last_ret: 0.0,
        })
    }

    #[must_use]
    pub const fn window(&self) -> usize {
        self.window
    }

    #[must_use]
    pub const fn up_mult(&self) -> f64 {
        self.up_mult
    }

    #[must_use]
    pub const fn down_mult(&self) -> f64 {
        self.down_mult
    }
}

impl SpacingProvider for AsymmetricDownsideVolSpacing {
    fn name(&self) -> &str {
        &self.name
    }

    fn min_spacing_pct(&self) -> f64 {
        self.min_pct
    }

    fn max_spacing_pct(&self) -> f64 {
        self.max_pct
    }

    fn reset(&mut self) {
        self.up_sq.clear();
        self.dn_sq.clear();
        self.prev_close = None;
        self.last_ret = 0.0;
    }

    fn on_closed_bar(&mut self, bar: &Bar) {
        let c = bar.close;
        if let Some(prev) = self.prev_close {
            if prev > 0.0 && c > 0.0 {
                let r = (c / prev).ln();
                self.last_ret = r;
                if self.up_sq.len() == self.window {
                    self.up_sq.pop_front();
                }
                if self.dn_sq.len() == self.window {
                    self.dn_sq.pop_front();
                }
                self.up_sq.push_back(if r > 0.0 { r * r } else { 0.0 });
                self.dn_sq.push_back(if r < 0.0 { r * r } else { 0.0 });
            }
        }
        self.prev_close = Some(c);
    }

    fn current_spacing_pct(&self, _inventory_ratio: f64) -> f64 {
        let n = self.up_sq.len();
        if n < 5 {
            return self.default_pct;
        }
        let nf = n as f64;
        let up_sum = python_float_sum(self.up_sq.iter().copied());
        let dn_sum = python_float_sum(self.dn_sq.iter().copied());
        let sig_up_pct = 100.0 * (up_sum / nf).sqrt();
        let sig_dn_pct = 100.0 * (dn_sum / nf).sqrt();
        let raw = if self.last_ret < 0.0 || sig_dn_pct > sig_up_pct * 1.15 {
            self.down_mult * sig_dn_pct.max(sig_up_pct * 0.5)
        } else {
            self.up_mult * sig_up_pct.max(sig_dn_pct * 0.5)
        };
        clamp_f64(raw, self.min_pct, self.max_pct)
    }
}

/// CPython >= 3.12 `sum()` over floats (Neumaier-compensated), for bit-exact Python parity.
fn python_float_sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut f_result = 0.0_f64;
    let mut c = 0.0_f64;
    for x in values {
        let t = f_result + x;
        if f_result.abs() >= x.abs() {
            c += (f_result - t) + x;
        } else {
            c += (x - t) + f_result;
        }
        f_result = t;
    }
    if c != 0.0 && c.is_finite() {
        f_result += c;
    }
    f_result
}

/// Rolling close-to-close log-return volatility spacing (`logret_<window>_<z>[_<min>_<max>]`).
///
/// Exact streaming parity with Python `LogReturnVolSpacing` (incl. its periodic 8192-step resum).
#[derive(Debug, Clone)]
pub struct LogReturnVolSpacing {
    window: usize,
    z_mult: f64,
    min_pct: f64,
    max_pct: f64,
    default_pct: f64,
    name: String,
    prev_close: Option<f64>,
    buf: VecDeque<f64>,
    sum: f64,
    sum2: f64,
    steps: u64,
    sigma_pct: Option<f64>,
}

impl LogReturnVolSpacing {
    pub fn new(
        window: usize,
        z_mult: f64,
        min_pct: f64,
        max_pct: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        if window < 5 || !z_mult.is_finite() || z_mult <= 0.0 {
            return Err(CoreError::InvalidParameter(
                "LogReturnVolSpacing requires window >= 5 and z_mult > 0".into(),
            ));
        }
        if !(min_pct.is_finite()
            && max_pct.is_finite()
            && 0.02 <= min_pct
            && min_pct <= max_pct
            && max_pct <= 25.0)
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid spacing bounds [{min_pct}, {max_pct}]"
            )));
        }
        Ok(Self {
            window,
            z_mult,
            min_pct,
            max_pct,
            default_pct: clamp_f64(0.25, min_pct, max_pct),
            name: name.unwrap_or_else(|| format!("logret_{window}_{z_mult}")),
            prev_close: None,
            buf: VecDeque::with_capacity(window + 1),
            sum: 0.0,
            sum2: 0.0,
            steps: 0,
            sigma_pct: None,
        })
    }
}

impl SpacingProvider for LogReturnVolSpacing {
    fn name(&self) -> &str {
        &self.name
    }

    fn min_spacing_pct(&self) -> f64 {
        self.min_pct
    }

    fn max_spacing_pct(&self) -> f64 {
        self.max_pct
    }

    fn reset(&mut self) {
        self.prev_close = None;
        self.buf.clear();
        self.sum = 0.0;
        self.sum2 = 0.0;
        self.steps = 0;
        self.sigma_pct = None;
    }

    fn on_closed_bar(&mut self, bar: &Bar) {
        let c = bar.close.max(1e-9);
        let Some(pc) = self.prev_close else {
            self.prev_close = Some(c);
            return;
        };
        let r = (c / pc).ln();
        self.prev_close = Some(c);
        self.buf.push_back(r);
        self.sum += r;
        self.sum2 += r * r;
        if self.buf.len() > self.window {
            if let Some(old) = self.buf.pop_front() {
                self.sum -= old;
                self.sum2 -= old * old;
            }
        }
        self.steps += 1;
        if (self.steps & 8191) == 0 {
            // Python: self._sum = sum(self._buf); self._sum2 = sum(x * x for x in self._buf)
            // CPython >= 3.12 sums floats with Neumaier compensation; mirror it exactly.
            self.sum = python_float_sum(self.buf.iter().copied());
            self.sum2 = python_float_sum(self.buf.iter().map(|x| x * x));
        }
        let n = self.buf.len();
        if n >= self.window.min(10) {
            let nf = n as f64;
            let var = ((self.sum2 - (self.sum * self.sum) / nf)
                / (n.saturating_sub(1).max(1) as f64))
                .max(0.0);
            self.sigma_pct = Some(100.0 * var.sqrt());
        }
    }

    fn current_spacing_pct(&self, _inventory_ratio: f64) -> f64 {
        match self.sigma_pct {
            None => self.default_pct,
            Some(s) => clamp_f64(self.z_mult * s, self.min_pct, self.max_pct),
        }
    }
}

/// Inventory-convex spacing (`inv_convex_<base>_<vol_mult>_<gain>[_<min>_<max>]`, B-529 family 7).
///
/// `core = max(base, vol_mult × σ_logret(60))`, `spacing = clamp(core × (1 + gain × ρ²), min, max)`
/// where `ρ` is the inventory ratio. Exact parity with Python `InventoryConvexSpacing`.
#[derive(Debug, Clone)]
pub struct InventoryConvexSpacing {
    base_pct: f64,
    vol_mult: f64,
    convex_gain: f64,
    vol: LogReturnVolSpacing,
    min_pct: f64,
    max_pct: f64,
    name: String,
}

impl InventoryConvexSpacing {
    pub const DEFAULT_WINDOW: usize = 60;

    pub fn new(
        base_pct: f64,
        vol_mult: f64,
        convex_gain: f64,
        window: usize,
        min_pct: f64,
        max_pct: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        if !(base_pct.is_finite() && vol_mult.is_finite() && convex_gain.is_finite())
            || base_pct <= 0.0
            || vol_mult < 0.0
            || convex_gain < 0.0
            || window < 5
        {
            return Err(CoreError::InvalidParameter(
                "invalid InventoryConvexSpacing parameters".into(),
            ));
        }
        if !(min_pct.is_finite()
            && max_pct.is_finite()
            && 0.02 <= min_pct
            && min_pct <= max_pct
            && max_pct <= 25.0)
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid spacing bounds [{min_pct}, {max_pct}]"
            )));
        }
        let vol = LogReturnVolSpacing::new(window, vol_mult.max(1e-6), 0.02, 25.0, None)?;
        Ok(Self {
            base_pct,
            vol_mult,
            convex_gain,
            vol,
            min_pct,
            max_pct,
            name: name.unwrap_or_else(|| {
                format!("inv_convex_{base_pct}_{vol_mult}_{convex_gain}_{min_pct}_{max_pct}")
            }),
        })
    }
}

impl SpacingProvider for InventoryConvexSpacing {
    fn name(&self) -> &str {
        &self.name
    }

    fn min_spacing_pct(&self) -> f64 {
        self.min_pct
    }

    fn max_spacing_pct(&self) -> f64 {
        self.max_pct
    }

    fn reset(&mut self) {
        self.vol.reset();
    }

    fn on_closed_bar(&mut self, bar: &Bar) {
        self.vol.on_closed_bar(bar);
    }

    fn current_spacing_pct(&self, inventory_ratio: f64) -> f64 {
        let rho = inventory_ratio.clamp(0.0, 1.0);
        let vol_comp = if self.vol_mult > 0.0 {
            self.vol.current_spacing_pct(0.0)
        } else {
            0.0
        };
        let core = self.base_pct.max(vol_comp);
        let scaled = core * (1.0 + self.convex_gain * (rho * rho));
        clamp_f64(scaled, self.min_pct, self.max_pct)
    }
}

/// Family 8 (`asym_convex`): Rebound micro-churn + asymmetric downside semivariance × inventory convexity.
///
/// Exact 1:1 streaming parity with Python `lgb154.py::AsymmetricConvexSpacing` (B-927).
#[derive(Debug, Clone)]
pub struct AsymmetricConvexSpacing {
    base_pct: f64,
    up_mult: f64,
    down_mult: f64,
    convex_gain: f64,
    asym: AsymmetricDownsideVolSpacing,
    min_pct: f64,
    max_pct: f64,
    name: String,
}

impl AsymmetricConvexSpacing {
    pub const DEFAULT_WINDOW: usize = 60;

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        base_pct: f64,
        up_mult: f64,
        down_mult: f64,
        convex_gain: f64,
        window: usize,
        min_pct: f64,
        max_pct: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        if !(base_pct.is_finite()
            && up_mult.is_finite()
            && down_mult.is_finite()
            && convex_gain.is_finite())
            || base_pct <= 0.0
            || up_mult < 0.0
            || down_mult < 0.0
            || convex_gain < 0.0
            || window < 5
        {
            return Err(CoreError::InvalidParameter(
                "invalid AsymmetricConvexSpacing parameters".into(),
            ));
        }
        if !(min_pct.is_finite()
            && max_pct.is_finite()
            && 0.02 <= min_pct
            && min_pct <= max_pct
            && max_pct <= 25.0)
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid spacing bounds [{min_pct}, {max_pct}]"
            )));
        }
        let asym = AsymmetricDownsideVolSpacing::new(
            window,
            up_mult.max(1e-6),
            down_mult.max(1e-6),
            0.02,
            25.0,
            None,
        )?;
        Ok(Self {
            base_pct,
            up_mult,
            down_mult,
            convex_gain,
            asym,
            min_pct,
            max_pct,
            name: name.unwrap_or_else(|| {
                format!(
                    "asym_convex_{base_pct}_{up_mult}_{down_mult}_{convex_gain}_{min_pct}_{max_pct}"
                )
            }),
        })
    }
}

impl SpacingProvider for AsymmetricConvexSpacing {
    fn name(&self) -> &str {
        &self.name
    }

    fn min_spacing_pct(&self) -> f64 {
        self.min_pct
    }

    fn max_spacing_pct(&self) -> f64 {
        self.max_pct
    }

    fn reset(&mut self) {
        self.asym.reset();
    }

    fn on_closed_bar(&mut self, bar: &Bar) {
        self.asym.on_closed_bar(bar);
    }

    fn current_spacing_pct(&self, inventory_ratio: f64) -> f64 {
        let rho = inventory_ratio.clamp(0.0, 1.0);
        let asym_sp = if self.up_mult > 0.0 || self.down_mult > 0.0 {
            self.asym.current_spacing_pct(rho)
        } else {
            self.base_pct
        };
        let rebound_damp = if rho < 0.35 { 0.85 } else { 1.0 };
        let core = self.base_pct.max(asym_sp * rebound_damp);
        let scaled = core * (1.0 + self.convex_gain * (rho * rho));
        clamp_f64(scaled, self.min_pct, self.max_pct)
    }
}

/// EWMA log-return volatility spacing with downside amplification (`ewma_logret_<hl>_<mult>_<down>[_<min>_<max>]`).
///
/// Exact streaming parity with Python `EwmaAsymmetricSpacing` (`ewma_asymmetric` family).
#[derive(Debug, Clone)]
pub struct EwmaAsymmetricSpacing {
    halflife: usize,
    mult: f64,
    down_boost: f64,
    decay: f64,
    min_pct: f64,
    max_pct: f64,
    default_pct: f64,
    name: String,
    prev_close: Option<f64>,
    var: Option<f64>,
}

impl EwmaAsymmetricSpacing {
    pub fn new(
        halflife: usize,
        mult: f64,
        down_boost: f64,
        min_pct: f64,
        max_pct: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        if halflife < 2
            || !mult.is_finite()
            || mult <= 0.0
            || !down_boost.is_finite()
            || down_boost < 1.0
        {
            return Err(CoreError::InvalidParameter(
                "EwmaAsymmetricSpacing requires halflife >= 2, mult > 0, down_boost >= 1.0".into(),
            ));
        }
        if !(min_pct.is_finite()
            && max_pct.is_finite()
            && 0.02 <= min_pct
            && min_pct <= max_pct
            && max_pct <= 25.0)
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid spacing bounds [{min_pct}, {max_pct}]"
            )));
        }
        let label = name.unwrap_or_else(|| format!("ewma_logret_{halflife}_{mult}_{down_boost}"));
        Ok(Self {
            halflife,
            mult,
            down_boost,
            decay: 0.5_f64.powf(1.0 / halflife as f64),
            min_pct,
            max_pct,
            default_pct: clamp_f64(0.25, min_pct, max_pct),
            name: label,
            prev_close: None,
            var: None,
        })
    }

    #[must_use]
    pub const fn halflife(&self) -> usize {
        self.halflife
    }
}

impl SpacingProvider for EwmaAsymmetricSpacing {
    fn name(&self) -> &str {
        &self.name
    }

    fn min_spacing_pct(&self) -> f64 {
        self.min_pct
    }

    fn max_spacing_pct(&self) -> f64 {
        self.max_pct
    }

    fn reset(&mut self) {
        self.prev_close = None;
        self.var = None;
    }

    fn on_closed_bar(&mut self, bar: &Bar) {
        let c = bar.close.max(1e-9);
        let Some(pc) = self.prev_close else {
            self.prev_close = Some(c);
            return;
        };
        let r = (c / pc).ln();
        self.prev_close = Some(c);
        let eff_r = if r < 0.0 { r * self.down_boost } else { r };
        let r2 = eff_r * eff_r;
        self.var = Some(match self.var {
            None => r2,
            Some(v) => self.decay * v + (1.0 - self.decay) * r2,
        });
    }

    fn current_spacing_pct(&self, _inventory_ratio: f64) -> f64 {
        match self.var {
            None => self.default_pct,
            Some(v) => {
                let sigma_pct = 100.0 * v.max(0.0).sqrt();
                clamp_f64(self.mult * sigma_pct, self.min_pct, self.max_pct)
            }
        }
    }
}

/// Build a `SpacingProvider` from a compact spec (`fixed_<pct>`, `atr_...`, `parkinson_...`, `asym_vol_...`).
pub fn create_spacing_provider(spec: &str) -> CoreResult<Box<dyn SpacingProvider>> {
    let key = spec.trim().to_ascii_lowercase();
    let parts: Vec<&str> = key.split('_').collect();
    if parts.len() == 2 && parts[0] == "fixed" {
        let pct: f64 = parts[1]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        return Ok(Box::new(FixedSpacing::new(pct, Some(key))?));
    }
    if (parts.len() == 3 || parts.len() == 5) && (parts[0] == "atr" || parts[0] == "parkinson") {
        let period: usize = parts[1]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let mult: f64 = parts[2]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let (min_pct, max_pct) = if parts.len() == 5 {
            (
                parts[3]
                    .parse::<f64>()
                    .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?,
                parts[4]
                    .parse::<f64>()
                    .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?,
            )
        } else {
            (0.16, 1.40)
        };
        let estimator = if parts[0] == "atr" {
            SpacingEstimator::Atr
        } else {
            SpacingEstimator::Parkinson
        };
        return Ok(Box::new(AtrRangeSpacing::new(
            period,
            mult,
            estimator,
            min_pct,
            max_pct,
            Some(key),
        )?));
    }
    if (parts.len() == 5 || parts.len() == 7) && parts[0] == "asym" && parts[1] == "vol" {
        let window: usize = parts[2]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let up_mult: f64 = parts[3]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let down_mult: f64 = parts[4]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let (min_pct, max_pct) = if parts.len() == 7 {
            (
                parts[5]
                    .parse::<f64>()
                    .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?,
                parts[6]
                    .parse::<f64>()
                    .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?,
            )
        } else {
            (0.2, 1.6)
        };
        return Ok(Box::new(AsymmetricDownsideVolSpacing::new(
            window,
            up_mult,
            down_mult,
            min_pct,
            max_pct,
            Some(key),
        )?));
    }
    if (parts.len() == 3 || parts.len() == 5) && parts[0] == "logret" {
        let bad = || CoreError::UnknownSpec(spec.to_string());
        let window: usize = parts[1].parse().map_err(|_| bad())?;
        let z: f64 = parts[2].parse().map_err(|_| bad())?;
        let (min_pct, max_pct) = if parts.len() == 5 {
            (
                parts[3].parse::<f64>().map_err(|_| bad())?,
                parts[4].parse::<f64>().map_err(|_| bad())?,
            )
        } else {
            (0.16, 1.40)
        };
        return Ok(Box::new(LogReturnVolSpacing::new(
            window,
            z,
            min_pct,
            max_pct,
            Some(key),
        )?));
    }
    if (parts.len() == 5 || parts.len() == 7) && parts[0] == "inv" && parts[1] == "convex" {
        let bad = || CoreError::UnknownSpec(spec.to_string());
        let base: f64 = parts[2].parse().map_err(|_| bad())?;
        let vol_mult: f64 = parts[3].parse().map_err(|_| bad())?;
        let gain: f64 = parts[4].parse().map_err(|_| bad())?;
        // Python defaults when bounds are omitted: min 0.2, max 1.8.
        let (min_pct, max_pct) = if parts.len() == 7 {
            (
                parts[5].parse::<f64>().map_err(|_| bad())?,
                parts[6].parse::<f64>().map_err(|_| bad())?,
            )
        } else {
            (0.2, 1.8)
        };
        return Ok(Box::new(InventoryConvexSpacing::new(
            base,
            vol_mult,
            gain,
            InventoryConvexSpacing::DEFAULT_WINDOW,
            min_pct,
            max_pct,
            Some(key),
        )?));
    }
    if (parts.len() == 6 || parts.len() == 8) && parts[0] == "asym" && parts[1] == "convex" {
        let bad = || CoreError::UnknownSpec(spec.to_string());
        let base: f64 = parts[2].parse().map_err(|_| bad())?;
        let up_mult: f64 = parts[3].parse().map_err(|_| bad())?;
        let down_mult: f64 = parts[4].parse().map_err(|_| bad())?;
        let convex_gain: f64 = parts[5].parse().map_err(|_| bad())?;
        // Python defaults when bounds are omitted: min 0.1, max 1.6.
        let (min_pct, max_pct) = if parts.len() == 8 {
            (
                parts[6].parse::<f64>().map_err(|_| bad())?,
                parts[7].parse::<f64>().map_err(|_| bad())?,
            )
        } else {
            (0.1, 1.6)
        };
        return Ok(Box::new(AsymmetricConvexSpacing::new(
            base,
            up_mult,
            down_mult,
            convex_gain,
            AsymmetricConvexSpacing::DEFAULT_WINDOW,
            min_pct,
            max_pct,
            Some(key),
        )?));
    }
    if (parts.len() == 5 || parts.len() == 7) && parts[0] == "ewma" && parts[1] == "logret" {
        let bad = || CoreError::UnknownSpec(spec.to_string());
        let halflife: usize = parts[2].parse().map_err(|_| bad())?;
        let mult: f64 = parts[3].parse().map_err(|_| bad())?;
        let down_boost: f64 = parts[4].parse().map_err(|_| bad())?;
        // Python defaults when bounds are omitted: min 0.16, max 1.50.
        let (min_pct, max_pct) = if parts.len() == 7 {
            (
                parts[5].parse::<f64>().map_err(|_| bad())?,
                parts[6].parse::<f64>().map_err(|_| bad())?,
            )
        } else {
            (0.16, 1.50)
        };
        return Ok(Box::new(EwmaAsymmetricSpacing::new(
            halflife,
            mult,
            down_boost,
            min_pct,
            max_pct,
            Some(key),
        )?));
    }
    Err(CoreError::UnknownSpec(spec.to_string()))
}
