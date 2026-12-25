//! Pure-math, I/O-free trading strategy and non-predictive options core.
//!
//! All monetary prices, quantities, and filter rounding use fixed-point `Decimal`
//! for 1:1 deterministic parity with the live Python Plan Z1 engine and O1 pure-math
//! options foundations.

#![forbid(unsafe_code)]

pub mod bar;
pub mod error;
pub mod filters;
pub mod grid;
pub mod options;
pub mod signals;
pub mod sizing;
pub mod spacing;
pub mod tp;

pub use bar::{Bar, SignalValue};
pub use error::{CoreError, CoreResult};
pub use filters::{
    compute_coinm_long_pnl_coin, compute_safe_order_qty, round_down, round_up, ProductType,
    SymbolFilters,
};
pub use grid::{build_grid_levels, missing_qty, resolve_target_buy_price, within_spacing};
pub use options::{
    call_payoff, check_butterfly_convexity, check_call_bounds, check_put_bounds,
    check_strike_monotonicity, forward_payoff, put_call_parity_deviation, put_payoff,
    recommend_synthetic_long_call, recommend_synthetic_long_put, OptionContract, OptionKind,
    SyntheticChoice,
};
pub use signals::{
    create_signal_provider, ChoppinessGridSignal, EmaCrossSignal, PureGridSignal,
    ReynoldsLaminarSignal, RsiTrendSignal, SignalProvider, SpringHookeSignal,
    TimeframeSignalAdapter,
};
pub use sizing::{
    create_size_provider, ConstantUsdSize, DepthProgressiveSize, FixedOrderSize, SizeProvider,
};
pub use spacing::{
    create_spacing_provider, AsymmetricConvexSpacing, AsymmetricDownsideVolSpacing,
    AtrRangeSpacing, EwmaAsymmetricSpacing, FixedSpacing, InventoryConvexSpacing,
    LogReturnVolSpacing, SpacingEstimator, SpacingProvider,
};
pub use tp::{
    compute_coinm_tp_threshold, compute_tp_price, create_tp_policy, DynamicTpPolicy, TpMode,
};
