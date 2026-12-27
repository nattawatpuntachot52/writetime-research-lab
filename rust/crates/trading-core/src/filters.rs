use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};

/// Floor `value` to an exact multiple of `step` (1:1 parity with Python `ROUND_FLOOR`).
pub fn round_down(value: Decimal, step: Decimal) -> CoreResult<Decimal> {
    if step <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "step must be positive, got {step}"
        )));
    }
    let units = (value / step).round_dp_with_strategy(0, RoundingStrategy::ToNegativeInfinity);
    Ok(units * step)
}

/// Ceil `value` to an exact multiple of `step` (1:1 parity with Python `ROUND_CEILING`).
pub fn round_up(value: Decimal, step: Decimal) -> CoreResult<Decimal> {
    if step <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "step must be positive, got {step}"
        )));
    }
    let units = (value / step).round_dp_with_strategy(0, RoundingStrategy::ToPositiveInfinity);
    Ok(units * step)
}

/// Truncate `value` toward zero to a multiple of `step` (1:1 parity with Python `ROUND_DOWN`).
pub fn round_trunc(value: Decimal, step: Decimal) -> CoreResult<Decimal> {
    if step <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "step must be positive, got {step}"
        )));
    }
    let units = (value / step).round_dp_with_strategy(0, RoundingStrategy::ToZero);
    Ok(units * step)
}

/// Contract denomination and settlement convention (`USD-M` linear vs `COIN-M` inverse).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProductType {
    /// Linear USD-M perpetual/futures (e.g., `ETHUSDC`): notional = `qty * price`.
    #[default]
    UsdM,
    /// Inverse COIN-M perpetual/futures (e.g., `SOLUSD_PERP` with `$10` face value per contract):
    /// notional = `qty * contract_size_usd`, basis & PnL settled in base coin.
    CoinM { contract_size_usd: Decimal },
}

impl ProductType {
    #[must_use]
    pub const fn is_coin_m(self) -> bool {
        matches!(self, Self::CoinM { .. })
    }

    #[must_use]
    pub const fn contract_size_usd(self) -> Option<Decimal> {
        match self {
            Self::UsdM => None,
            Self::CoinM { contract_size_usd } => Some(contract_size_usd),
        }
    }

    pub fn validate(self) -> CoreResult<()> {
        if let Self::CoinM { contract_size_usd } = self {
            if contract_size_usd <= Decimal::ZERO {
                return Err(CoreError::InvalidParameter(format!(
                    "COIN-M contract_size_usd must be positive, got {contract_size_usd}"
                )));
            }
        }
        Ok(())
    }

    /// Quote-USD notional value matching Python `Lgb154Config::quote_notional`.
    ///
    /// - `UsdM`: `qty * price`
    /// - `CoinM`: `qty * contract_size_usd`
    #[must_use]
    pub fn quote_notional(self, qty: Decimal, price: Decimal) -> Decimal {
        match self {
            Self::UsdM => qty * price,
            Self::CoinM { contract_size_usd } => qty * contract_size_usd,
        }
    }

    /// Position cost basis in settlement asset (`USDC/USDT` for `UsdM`, base coin for `CoinM`).
    pub fn cost_basis(self, qty: Decimal, price: Decimal) -> CoreResult<Decimal> {
        self.validate()?;
        if qty < Decimal::ZERO {
            return Err(CoreError::InvalidParameter(format!(
                "qty must be non-negative, got {qty}"
            )));
        }
        match self {
            Self::UsdM => {
                if price <= Decimal::ZERO {
                    return Err(CoreError::InvalidParameter(format!(
                        "price must be positive, got {price}"
                    )));
                }
                Ok(qty * price)
            }
            Self::CoinM { contract_size_usd } => {
                if price <= Decimal::ZERO {
                    return Err(CoreError::InvalidParameter(format!(
                        "price must be positive, got {price}"
                    )));
                }
                Ok((qty * contract_size_usd) / price)
            }
        }
    }

    /// Realized/unrealized long PnL in settlement asset (`USDC/USDT` for `UsdM`, base coin for `CoinM`).
    pub fn long_pnl(
        self,
        qty: Decimal,
        entry_price: Decimal,
        exit_price: Decimal,
    ) -> CoreResult<Decimal> {
        self.validate()?;
        if qty < Decimal::ZERO {
            return Err(CoreError::InvalidParameter(format!(
                "qty must be non-negative, got {qty}"
            )));
        }
        if entry_price <= Decimal::ZERO || exit_price <= Decimal::ZERO {
            return Err(CoreError::InvalidParameter(format!(
                "entry_price and exit_price must be positive, got entry={entry_price} exit={exit_price}"
            )));
        }
        match self {
            Self::UsdM => Ok(qty * (exit_price - entry_price)),
            Self::CoinM { contract_size_usd } => {
                compute_coinm_long_pnl_coin(qty, contract_size_usd, entry_price, exit_price)
            }
        }
    }
}

/// Exact COIN-M inverse long PnL in base coin matching Python `backtest_lgb154.py`:
/// `pnl_coin = (qty * contract_size_usd / entry_price) - (qty * contract_size_usd / exit_price)`.
pub fn compute_coinm_long_pnl_coin(
    qty: Decimal,
    contract_size_usd: Decimal,
    entry_price: Decimal,
    exit_price: Decimal,
) -> CoreResult<Decimal> {
    if qty < Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "qty must be non-negative, got {qty}"
        )));
    }
    if contract_size_usd <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "contract_size_usd must be positive, got {contract_size_usd}"
        )));
    }
    if entry_price <= Decimal::ZERO || exit_price <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "entry_price and exit_price must be positive, got entry={entry_price} exit={exit_price}"
        )));
    }
    if qty.is_zero() {
        return Ok(Decimal::ZERO);
    }
    let notional = qty * contract_size_usd;
    let entry_basis = notional / entry_price;
    let exit_basis = notional / exit_price;
    Ok(entry_basis - exit_basis)
}

/// Exchange symbol filter metadata using exact fixed-point `Decimal` arithmetic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolFilters {
    pub symbol: String,
    pub tick_size: Decimal,
    pub step_size: Decimal,
    pub min_qty: Decimal,
    pub min_notional: Decimal,
    pub pct_up: Decimal,
    pub pct_down: Decimal,
    pub quote_asset: String,
    #[serde(default)]
    pub product_type: ProductType,
}

impl SymbolFilters {
    pub fn validate(&self) -> CoreResult<()> {
        if self.symbol.trim().is_empty() {
            return Err(CoreError::InvalidParameter(
                "symbol must be non-empty".into(),
            ));
        }
        if self.tick_size <= Decimal::ZERO || self.step_size <= Decimal::ZERO {
            return Err(CoreError::InvalidParameter(
                "tick_size and step_size must be positive".into(),
            ));
        }
        if self.min_qty <= Decimal::ZERO || self.min_notional < Decimal::ZERO {
            return Err(CoreError::InvalidParameter(
                "min_qty must be positive and min_notional non-negative".into(),
            ));
        }
        if self.pct_down <= Decimal::ZERO || self.pct_up <= self.pct_down {
            return Err(CoreError::InvalidParameter(
                "percent price filter requires 0 < pct_down < pct_up".into(),
            ));
        }
        self.product_type.validate()?;
        Ok(())
    }

    #[must_use]
    pub const fn is_coin_m(&self) -> bool {
        self.product_type.is_coin_m()
    }

    #[must_use]
    pub const fn contract_size_usd(&self) -> Option<Decimal> {
        self.product_type.contract_size_usd()
    }

    #[must_use]
    pub fn quote_notional(&self, qty: Decimal, price: Decimal) -> Decimal {
        self.product_type.quote_notional(qty, price)
    }

    pub fn round_price_down(&self, price: Decimal) -> CoreResult<Decimal> {
        round_down(price, self.tick_size)
    }

    pub fn round_price_up(&self, price: Decimal) -> CoreResult<Decimal> {
        round_up(price, self.tick_size)
    }

    pub fn round_qty_down(&self, qty: Decimal) -> CoreResult<Decimal> {
        round_trunc(qty, self.step_size)
    }

    pub fn round_qty_up(&self, qty: Decimal) -> CoreResult<Decimal> {
        round_up(qty, self.step_size)
    }

    /// Safe Binance percent-price collar around `mark_price` matching `engine.py::_percent_price_bounds`.
    pub fn percent_price_bounds(&self, mark_price: Decimal) -> CoreResult<(Decimal, Decimal)> {
        if mark_price <= Decimal::ZERO {
            return Err(CoreError::InvalidParameter(
                "mark_price must be positive".into(),
            ));
        }
        let safety_low = Decimal::new(1005, 3); // 1.005
        let safety_high = Decimal::new(995, 3); // 0.995
        let low = self.round_price_up(mark_price * self.pct_down * safety_low)?;
        let high = self.round_price_down(mark_price * self.pct_up * safety_high)?;
        Ok((low, high))
    }
}

/// Compute step-aligned order quantity matching `exchange_client.py::compute_safe_order_qty`.
///
/// For `ProductType::CoinM`, quantities are integer/step contract counts whose USD notional
/// is `qty * contract_size_usd` (never dividing USD notional by spot/contract price).
pub fn compute_safe_order_qty(
    price: Decimal,
    filters: &SymbolFilters,
    base_qty: Decimal,
    min_notional_usdc: Decimal,
    auto_min_notional: bool,
) -> CoreResult<Decimal> {
    filters.validate()?;
    if price <= Decimal::ZERO {
        return Err(CoreError::InvalidParameter(format!(
            "price must be positive, got {price}"
        )));
    }
    let raw = match filters.product_type {
        ProductType::UsdM => {
            if auto_min_notional {
                (min_notional_usdc / price).max(filters.min_qty)
            } else {
                base_qty.max(filters.min_qty)
            }
        }
        ProductType::CoinM { contract_size_usd } => {
            if auto_min_notional && min_notional_usdc > Decimal::ZERO {
                (min_notional_usdc / contract_size_usd).max(filters.min_qty)
            } else {
                base_qty.max(filters.min_qty)
            }
        }
    };
    let qty = filters.round_qty_up(raw)?;
    Ok(qty.max(filters.min_qty))
}
