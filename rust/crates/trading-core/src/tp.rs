use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::filters::{ProductType, SymbolFilters};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TpMode {
    NetDyn,
    Fixed,
}

/// Take-profit policy matching `lgb154.py::DynamicTpPolicy`.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicTpPolicy {
    pub name: String,
    pub use_net_protection: bool,
    pub beta_to_spacing: f64,
    pub min_net_pct: f64,
    pub max_net_pct: f64,
    pub inv_relief_factor: f64,
    pub exit_fee_buffer_pct: Decimal,
    pub decay_halflife_hours: f64,
    pub decay_floor_pct: f64,
    /// When `> 0`, accelerates decay halflife under inventory load (`hl / (1 + gain * rho^2)`)
    /// and expands initial TP with live volatility spacing (`net_vdecay`).
    pub rho_accel_gain: f64,
}

impl Default for DynamicTpPolicy {
    fn default() -> Self {
        Self {
            name: "net_dyn".into(),
            use_net_protection: true,
            beta_to_spacing: 0.85,
            min_net_pct: 0.20,
            max_net_pct: 1.20,
            inv_relief_factor: 0.35,
            exit_fee_buffer_pct: Decimal::new(5, 2), // 0.05%
            decay_halflife_hours: 0.0,
            decay_floor_pct: 0.20,
            rho_accel_gain: 0.0,
        }
    }
}

impl DynamicTpPolicy {
    #[must_use]
    pub fn target_net_pct(
        &self,
        entry_spacing_pct: f64,
        inventory_ratio: f64,
        hold_hours: f64,
    ) -> f64 {
        self.target_net_pct_with_live_spacing(entry_spacing_pct, inventory_ratio, hold_hours, None)
    }

    #[must_use]
    pub fn target_net_pct_with_live_spacing(
        &self,
        entry_spacing_pct: f64,
        inventory_ratio: f64,
        hold_hours: f64,
        live_spacing_pct: Option<f64>,
    ) -> f64 {
        let rho = inventory_ratio.clamp(0.0, 1.0);
        let eff_sp = match live_spacing_pct {
            Some(ls) if self.rho_accel_gain > 0.0 => entry_spacing_pct.max(ls),
            _ => entry_spacing_pct,
        };
        let relief = (1.0 - self.inv_relief_factor * rho).max(0.35);
        let raw = self.beta_to_spacing * eff_sp * relief;
        let base_pct = raw.clamp(self.min_net_pct, self.max_net_pct);
        if self.decay_halflife_hours > 0.0 && hold_hours > 0.0 {
            let floor_pct = base_pct.min(self.decay_floor_pct).max(0.10);
            let eff_hl =
                self.decay_halflife_hours / (1.0 + self.rho_accel_gain.max(0.0) * (rho * rho));
            let decay = (-std::f64::consts::LN_2 * hold_hours / eff_hl.max(0.25)).exp();
            return (floor_pct + (base_pct - floor_pct) * decay).max(floor_pct);
        }
        base_pct
    }
}

/// Parse TP policy specification (`legacy_ppc`, `net_dyn`, `net_dyn_<beta>_<min>_<max>_<relief>`,
/// `net_fixed_<pct>`, `net_decay_<init>_<floor>_<halflife_h>`,
/// `net_vdecay_<beta>_<min_init>_<max_init>_<floor_pct>_<halflife_h>`).
pub fn create_tp_policy(spec: &str) -> CoreResult<DynamicTpPolicy> {
    let key = spec.trim().to_ascii_lowercase();
    if key == "net_dyn" {
        return Ok(DynamicTpPolicy::default());
    }
    if matches!(key.as_str(), "legacy" | "legacy_ppc" | "ppc") {
        return Ok(DynamicTpPolicy {
            name: "legacy_ppc".into(),
            use_net_protection: false,
            ..DynamicTpPolicy::default()
        });
    }
    let parts: Vec<&str> = key.split('_').collect();
    if parts.len() == 6 && parts[0] == "net" && parts[1] == "dyn" {
        let beta: f64 = parts[2]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let lo: f64 = parts[3]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let hi: f64 = parts[4]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        let rel: f64 = parts[5]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        if beta <= 0.0
            || !(0.02..=10.0).contains(&lo)
            || !(lo..=10.0).contains(&hi)
            || !(0.0..1.0).contains(&rel)
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid net_dyn TP spec {spec:?}"
            )));
        }
        return Ok(DynamicTpPolicy {
            name: key,
            use_net_protection: true,
            beta_to_spacing: beta,
            min_net_pct: lo,
            max_net_pct: hi,
            inv_relief_factor: rel,
            ..DynamicTpPolicy::default()
        });
    }
    if parts.len() == 3 && parts[0] == "net" && parts[1] == "fixed" {
        let pct: f64 = parts[2]
            .parse()
            .map_err(|_| CoreError::UnknownSpec(spec.to_string()))?;
        if !(0.02..=10.0).contains(&pct) {
            return Err(CoreError::InvalidParameter(format!(
                "invalid net_fixed TP spec {spec:?}"
            )));
        }
        return Ok(DynamicTpPolicy {
            name: key,
            use_net_protection: true,
            beta_to_spacing: 1.0,
            min_net_pct: pct,
            max_net_pct: pct,
            inv_relief_factor: 0.0,
            ..DynamicTpPolicy::default()
        });
    }
    if parts.len() == 5 && parts[0] == "net" && parts[1] == "decay" {
        let bad = || CoreError::UnknownSpec(spec.to_string());
        let init_pct: f64 = parts[2].parse().map_err(|_| bad())?;
        let floor_pct: f64 = parts[3].parse().map_err(|_| bad())?;
        let halflife_h: f64 = parts[4].parse().map_err(|_| bad())?;
        if !(0.10 <= floor_pct
            && floor_pct <= init_pct
            && init_pct <= 10.0
            && (1.0..=720.0).contains(&halflife_h))
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid net_decay TP spec {spec:?}"
            )));
        }
        return Ok(DynamicTpPolicy {
            name: key,
            use_net_protection: true,
            beta_to_spacing: 1.0,
            min_net_pct: init_pct,
            max_net_pct: init_pct,
            inv_relief_factor: 0.0,
            decay_halflife_hours: halflife_h,
            decay_floor_pct: floor_pct,
            ..DynamicTpPolicy::default()
        });
    }
    if parts.len() == 7 && parts[0] == "net" && parts[1] == "vdecay" {
        let bad = || CoreError::UnknownSpec(spec.to_string());
        let beta: f64 = parts[2].parse().map_err(|_| bad())?;
        let min_init: f64 = parts[3].parse().map_err(|_| bad())?;
        let max_init: f64 = parts[4].parse().map_err(|_| bad())?;
        let floor_pct: f64 = parts[5].parse().map_err(|_| bad())?;
        let halflife_h: f64 = parts[6].parse().map_err(|_| bad())?;
        if !(beta.is_finite()
            && min_init.is_finite()
            && max_init.is_finite()
            && floor_pct.is_finite()
            && halflife_h.is_finite()
            && beta > 0.0
            && 0.10 <= floor_pct
            && floor_pct <= min_init
            && min_init <= max_init
            && max_init <= 10.0
            && (1.0..=720.0).contains(&halflife_h))
        {
            return Err(CoreError::InvalidParameter(format!(
                "invalid net_vdecay TP spec {spec:?}"
            )));
        }
        return Ok(DynamicTpPolicy {
            name: key,
            use_net_protection: true,
            beta_to_spacing: beta,
            min_net_pct: min_init,
            max_net_pct: max_init,
            inv_relief_factor: 0.25,
            decay_halflife_hours: halflife_h,
            decay_floor_pct: floor_pct,
            rho_accel_gain: 2.5,
            ..DynamicTpPolicy::default()
        });
    }
    Err(CoreError::UnknownSpec(spec.to_string()))
}

/// Exact COIN-M Inverse NET take-profit price threshold matching Python `lgb154.py` lines 336–354
/// and `backtest_lgb154.py` lines 293–296.
///
/// `cost_basis_coin`, `entry_fee_coin`, `funding_open_coin`, and `extra_buffer_coin` are in base
/// coin (e.g. `SOL` for `SOLUSD_PERP` or `ETH` for `ETHUSD_PERP`), while `open_qty` is in
/// contracts and `contract_size_usd` is the USD face value per contract (`$10` for `SOLUSD_PERP`).
#[allow(clippy::too_many_arguments)]
pub fn compute_coinm_tp_threshold(
    open_qty: Decimal,
    cost_basis_coin: Decimal,
    entry_fee_coin: Decimal,
    funding_open_coin: Decimal,
    contract_size_usd: Decimal,
    net_profit_pct: Decimal,
    exit_fee_buffer_pct: Decimal,
    extra_buffer_coin: Decimal,
    include_funding_cost: bool,
    allow_funding_credit_to_reduce_tp: bool,
) -> CoreResult<Option<Decimal>> {
    if open_qty <= Decimal::ZERO {
        return Ok(None);
    }
    if contract_size_usd <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "COIN-M contract_size_usd must be positive, got {contract_size_usd}"
        )));
    }
    if net_profit_pct < Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "negative NET target: {net_profit_pct}"
        )));
    }
    if exit_fee_buffer_pct < Decimal::ZERO || extra_buffer_coin < Decimal::ZERO {
        return Err(CoreError::InvalidParameter(
            "negative COIN-M fee buffer".into(),
        ));
    }
    let hundred = Decimal::from(100);
    let fund = if include_funding_cost {
        if allow_funding_credit_to_reduce_tp {
            funding_open_coin
        } else {
            funding_open_coin.min(Decimal::ZERO)
        }
    } else {
        Decimal::ZERO
    };
    let entry_fee = entry_fee_coin.max(Decimal::ZERO);
    let rate = exit_fee_buffer_pct / hundred;
    let denom = cost_basis_coin * (Decimal::ONE - net_profit_pct / hundred) - entry_fee + fund
        - extra_buffer_coin;
    if denom <= Decimal::ZERO {
        return Err(CoreError::NumericInvariant(
            "inverse TP denominator is nonpositive".into(),
        ));
    }
    Ok(Some(
        (open_qty * contract_size_usd * (Decimal::ONE + rate)) / denom,
    ))
}

/// Exact 1:1 TP sell price calculation matching `engine.py::_sync_holding_tps` (USD-M)
/// and `lgb154.py` / `backtest_lgb154.py` COIN-M Inverse NET threshold formula.
#[allow(clippy::too_many_arguments)]
pub fn compute_tp_price(
    filters: &SymbolFilters,
    tp_mode: TpMode,
    policy: &DynamicTpPolicy,
    avg_entry: Decimal,
    qty: Decimal,
    filled_buy_qty: Decimal,
    raw_buy_fee: Decimal,
    eff_tp_pct: f64,
    tp_net_pct: Decimal,
    tp_fee_buffer_pct: Decimal,
    bid: Decimal,
) -> CoreResult<Decimal> {
    filters.validate()?;
    if avg_entry <= Decimal::ZERO || qty <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(
            "avg_entry and qty must be positive".into(),
        ));
    }
    let min_maker_sell = filters.round_price_down(bid)? + filters.tick_size;
    let hundred = Decimal::from(100);
    let eps = Decimal::new(1, 12);
    let buy_fee = if filled_buy_qty > eps {
        raw_buy_fee.max(Decimal::ZERO) * (qty / filled_buy_qty)
    } else {
        Decimal::ZERO
    };

    match filters.product_type {
        ProductType::UsdM => match tp_mode {
            TpMode::NetDyn => {
                let net_pct_str = format!("{eff_tp_pct:.5}");
                let net_pct_d = Decimal::from_str(&net_pct_str)
                    .map_err(|e| CoreError::NumericInvariant(format!("invalid eff_tp_pct: {e}")))?;
                let cost_basis = avg_entry * qty;
                let exit_buf = policy.exit_fee_buffer_pct.max(tp_fee_buffer_pct);
                let profit = cost_basis * net_pct_d / hundred;
                let denom = qty * (Decimal::ONE - exit_buf / hundred);
                if denom <= Decimal::ZERO {
                    return Err(CoreError::NumericInvariant(
                        "TP denominator must be positive".into(),
                    ));
                }
                let target_tp = filters.round_price_up((cost_basis + profit + buy_fee) / denom)?;
                Ok(target_tp.max(min_maker_sell))
            }
            TpMode::Fixed => {
                let markup = Decimal::ONE + (tp_net_pct + tp_fee_buffer_pct) / hundred;
                let target_tp = filters.round_price_up(avg_entry * markup)?;
                Ok(target_tp.max(min_maker_sell))
            }
        },
        ProductType::CoinM { contract_size_usd } => {
            let cost_basis_coin = (qty * contract_size_usd) / avg_entry;
            let (net_pct_d, exit_buf) = match tp_mode {
                TpMode::NetDyn => {
                    let net_pct_str = format!("{eff_tp_pct:.5}");
                    let d = Decimal::from_str(&net_pct_str).map_err(|e| {
                        CoreError::NumericInvariant(format!("invalid eff_tp_pct: {e}"))
                    })?;
                    (d, policy.exit_fee_buffer_pct.max(tp_fee_buffer_pct))
                }
                TpMode::Fixed => (tp_net_pct, tp_fee_buffer_pct),
            };
            let threshold = compute_coinm_tp_threshold(
                qty,
                cost_basis_coin,
                buy_fee,
                Decimal::ZERO,
                contract_size_usd,
                net_pct_d,
                exit_buf,
                Decimal::ZERO,
                false,
                false,
            )?
            .ok_or_else(|| {
                CoreError::NumericInvariant("COIN-M TP threshold returned None".into())
            })?;
            let target_tp = filters.round_price_up(threshold)?;
            Ok(target_tp.max(min_maker_sell))
        }
    }
}
