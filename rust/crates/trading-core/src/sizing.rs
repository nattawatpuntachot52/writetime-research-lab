//! Closed-bar, level-aware order sizing providers (ETH per grid entry).
//!
//! Exact streaming parity with Python `alpha_mining.strategy.lgb154` SizeProviders.

use std::collections::VecDeque;

use crate::bar::Bar;
use crate::error::{CoreError, CoreResult};

fn clamp_f64(val: f64, lo: f64, hi: f64) -> f64 {
    val.max(lo).min(hi)
}

/// Strictly causal closed-bar / level-aware order sizing contract.
pub trait SizeProvider: Send {
    fn name(&self) -> &str;
    fn min_order_qty(&self) -> f64;
    fn max_order_qty(&self) -> f64;
    fn reset(&mut self);
    fn on_closed_bar(&mut self, bar: &Bar);
    /// Raw (unrounded) order quantity for an entry at `level_price`.
    fn compute_order_qty(&self, level_price: f64, inventory_ratio: f64) -> f64;
}

/// Static quantity per entry (`size_fixed_<qty>`).
#[derive(Debug, Clone)]
pub struct FixedOrderSize {
    qty: f64,
    name: String,
}

impl FixedOrderSize {
    pub fn new(qty: f64, name: Option<String>) -> CoreResult<Self> {
        if !qty.is_finite() || !(0.001..=2.0).contains(&qty) {
            return Err(CoreError::InvalidParameter(format!(
                "FixedOrderSize qty must be in [0.001, 2.0], got {qty}"
            )));
        }
        Ok(Self {
            qty,
            name: name.unwrap_or_else(|| format!("size_fixed_{qty}")),
        })
    }
}

impl SizeProvider for FixedOrderSize {
    fn name(&self) -> &str {
        &self.name
    }
    fn min_order_qty(&self) -> f64 {
        self.qty
    }
    fn max_order_qty(&self) -> f64 {
        self.qty
    }
    fn reset(&mut self) {}
    fn on_closed_bar(&mut self, _bar: &Bar) {}
    fn compute_order_qty(&self, _level_price: f64, _inventory_ratio: f64) -> f64 {
        self.qty
    }
}

/// Constant-USD value-averaging sizing (`size_usd_<target_usd>[_<min_qty>_<max_qty>]`).
///
/// Computes `target_usd / level_price` clamped to `[min_qty, max_qty]`, buying more base units at
/// lower prices. Exact parity with Python `alpha_mining.strategy.lgb154::ConstantUsdSize`.
#[derive(Debug, Clone)]
pub struct ConstantUsdSize {
    target_usd: f64,
    min_qty: f64,
    max_qty: f64,
    name: String,
}

impl ConstantUsdSize {
    pub const DEFAULT_MIN_QTY: f64 = 0.005;
    pub const DEFAULT_MAX_QTY: f64 = 0.25;

    pub fn new(
        target_usd: f64,
        min_qty: f64,
        max_qty: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        let ok = target_usd.is_finite()
            && (5.0..=5000.0).contains(&target_usd)
            && min_qty.is_finite()
            && max_qty.is_finite()
            && 0.001 <= min_qty
            && min_qty <= max_qty
            && max_qty <= 2.0;
        if !ok {
            return Err(CoreError::InvalidParameter(format!(
                "invalid ConstantUsdSize parameters: target_usd={target_usd}, bounds=[{min_qty}, {max_qty}]"
            )));
        }
        Ok(Self {
            target_usd,
            min_qty,
            max_qty,
            name: name.unwrap_or_else(|| format!("size_usd_{target_usd}")),
        })
    }

    #[must_use]
    pub const fn target_usd(&self) -> f64 {
        self.target_usd
    }
}

impl SizeProvider for ConstantUsdSize {
    fn name(&self) -> &str {
        &self.name
    }
    fn min_order_qty(&self) -> f64 {
        self.min_qty
    }
    fn max_order_qty(&self) -> f64 {
        self.max_qty
    }
    fn reset(&mut self) {}
    fn on_closed_bar(&mut self, _bar: &Bar) {}
    fn compute_order_qty(&self, level_price: f64, _inventory_ratio: f64) -> f64 {
        let raw = self.target_usd / level_price.max(1e-6);
        clamp_f64(raw, self.min_qty, self.max_qty)
    }
}

/// Depth-progressive sizing (`size_prog_<base>_<max>[_<power>]`).
///
/// Light size near the rolling 30-day high, scaling toward `max_qty` as the entry level's
/// drawdown from that high (relative to `full_dd_pct`) or the inventory ratio deepens.
#[derive(Debug, Clone)]
pub struct DepthProgressiveSize {
    base_qty: f64,
    max_qty: f64,
    power: f64,
    lookback_bars: u64,
    full_dd_pct: f64,
    name: String,
    idx: u64,
    max_deque: VecDeque<(u64, f64)>,
}

impl DepthProgressiveSize {
    pub const DEFAULT_POWER: f64 = 1.15;
    pub const DEFAULT_LOOKBACK_BARS: u64 = 43_200;
    pub const DEFAULT_FULL_DD_PCT: f64 = 35.0;

    pub fn new(
        base_qty: f64,
        max_qty: f64,
        power: f64,
        lookback_bars: u64,
        full_dd_pct: f64,
        name: Option<String>,
    ) -> CoreResult<Self> {
        let ok = base_qty.is_finite()
            && max_qty.is_finite()
            && power.is_finite()
            && 0.001 <= base_qty
            && base_qty <= max_qty
            && max_qty <= 2.0
            && power > 0.0
            && lookback_bars >= 10
            && full_dd_pct > 1.0;
        if !ok {
            return Err(CoreError::InvalidParameter(
                "invalid DepthProgressiveSize parameters".into(),
            ));
        }
        Ok(Self {
            base_qty,
            max_qty,
            power,
            lookback_bars,
            full_dd_pct,
            name: name.unwrap_or_else(|| format!("size_prog_{base_qty}_{max_qty}")),
            idx: 0,
            max_deque: VecDeque::new(),
        })
    }

    /// Current rolling reference high (None until the first closed bar).
    #[must_use]
    pub fn reference_high(&self) -> Option<f64> {
        self.max_deque.front().map(|(_, h)| *h)
    }

    #[must_use]
    pub const fn bars_seen(&self) -> u64 {
        self.idx
    }

    #[must_use]
    pub const fn lookback_bars(&self) -> u64 {
        self.lookback_bars
    }
}

impl SizeProvider for DepthProgressiveSize {
    fn name(&self) -> &str {
        &self.name
    }
    fn min_order_qty(&self) -> f64 {
        self.base_qty
    }
    fn max_order_qty(&self) -> f64 {
        self.max_qty
    }

    fn reset(&mut self) {
        self.idx = 0;
        self.max_deque.clear();
    }

    fn on_closed_bar(&mut self, bar: &Bar) {
        self.idx += 1;
        let h = bar.high.max(bar.close).max(1e-9);
        // Python: cutoff = idx - lookback (may be negative); pop while front_idx <= cutoff.
        if self.idx > self.lookback_bars {
            let cutoff = self.idx - self.lookback_bars;
            while self.max_deque.front().is_some_and(|(i, _)| *i <= cutoff) {
                self.max_deque.pop_front();
            }
        }
        while self.max_deque.back().is_some_and(|(_, v)| *v <= h) {
            self.max_deque.pop_back();
        }
        self.max_deque.push_back((self.idx, h));
    }

    fn compute_order_qty(&self, level_price: f64, inventory_ratio: f64) -> f64 {
        let ref_high = self
            .max_deque
            .front()
            .map_or_else(|| level_price.max(1e-6), |(_, h)| *h);
        let dd_pct = ((ref_high - level_price) / ref_high.max(1e-6) * 100.0).max(0.0);
        let dd_prog = clamp_f64(dd_pct / self.full_dd_pct, 0.0, 1.0);
        let inv_prog = clamp_f64(inventory_ratio, 0.0, 1.0);
        let prog = dd_prog.max(inv_prog);
        let raw = self.base_qty + (self.max_qty - self.base_qty) * prog.powf(self.power);
        clamp_f64(raw, self.base_qty, self.max_qty)
    }
}

/// Build a `SizeProvider` from a compact spec (`size_fixed_<q>`, `size_usd_<usd>[_<min>_<max>]`,
/// `size_prog_<base>_<max>[_<power>]`).
pub fn create_size_provider(spec: &str) -> CoreResult<Box<dyn SizeProvider>> {
    let key = spec.trim().to_ascii_lowercase();
    let parts: Vec<&str> = key.split('_').collect();
    let bad = || CoreError::UnknownSpec(spec.to_string());
    if parts.len() == 3 && parts[0] == "size" && parts[1] == "fixed" {
        let q: f64 = parts[2].parse().map_err(|_| bad())?;
        return Ok(Box::new(FixedOrderSize::new(q, Some(key))?));
    }
    if (parts.len() == 3 || parts.len() == 5) && parts[0] == "size" && parts[1] == "usd" {
        let target_usd: f64 = parts[2].parse().map_err(|_| bad())?;
        let (min_q, max_q) = if parts.len() == 5 {
            (
                parts[3].parse::<f64>().map_err(|_| bad())?,
                parts[4].parse::<f64>().map_err(|_| bad())?,
            )
        } else {
            (
                ConstantUsdSize::DEFAULT_MIN_QTY,
                ConstantUsdSize::DEFAULT_MAX_QTY,
            )
        };
        return Ok(Box::new(ConstantUsdSize::new(
            target_usd,
            min_q,
            max_q,
            Some(key),
        )?));
    }
    if (parts.len() == 4 || parts.len() == 5) && parts[0] == "size" && parts[1] == "prog" {
        let base: f64 = parts[2].parse().map_err(|_| bad())?;
        let max_q: f64 = parts[3].parse().map_err(|_| bad())?;
        let power: f64 = if parts.len() == 5 {
            parts[4].parse().map_err(|_| bad())?
        } else {
            DepthProgressiveSize::DEFAULT_POWER
        };
        return Ok(Box::new(DepthProgressiveSize::new(
            base,
            max_q,
            power,
            DepthProgressiveSize::DEFAULT_LOOKBACK_BARS,
            DepthProgressiveSize::DEFAULT_FULL_DD_PCT,
            Some(key),
        )?));
    }
    Err(bad())
}
