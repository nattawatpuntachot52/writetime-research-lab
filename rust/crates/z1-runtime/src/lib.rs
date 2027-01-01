//! Standalone Rust Core Execution Runtime (`z1-engine`) for Plan Z1 & Gate H Options.
//!
//! Combines:
//! - Event-driven Tokio WebSocket market & fill engine (`exchange-binance`)
//! - Pure-math strategy core (`trading-core`)
//! - Fail-closed compile-time RiskGate Invariant Kernel (`risk-gate`)
//! - Crash-safe SQLite WAL + append-only audit store (`ledger-store`)
//! - Embedded War Room Web UI served directly via `axum` with zero Python runtime dependency.

#![forbid(unsafe_code)]
#![recursion_limit = "512"]

pub mod bootstrap;
pub mod config;
pub mod dispatcher;
pub mod engine;
pub mod master_portfolio;
pub mod options_advisor;
pub mod options_gate;
pub mod portfolio;
pub mod server;
mod tp_guard;

pub use bootstrap::{
    eth_bot_launch_preset, sol_b428_launch_preset, start_runtime_server, ExtraEngineLaunchConfig,
    RunningServer, RuntimeLaunchConfig, MAX_ETH_BOTS,
};
pub use config::{
    quantize_size_multiplier, valid_size_multiplier, ExecutionMode, RuntimeConfig, StrategyModel,
    MAX_SIZE_MULTIPLIER, MIN_SIZE_MULTIPLIER,
};
pub use dispatcher::{
    cancel_all_owned_with_venue, cancel_open_buys_on_stop_with_venue, execute_live_buy_tick,
    handle_live_user_ws_event, reconcile_with_venue, reprice_decayed_tps_with_venue,
    sync_holding_tps_with_venue, ReconcileReport, StopCancelReport,
};
pub use engine::{EngineDecision, LiveBuyAction, RuntimeTelemetry, Z1RuntimeEngine};
pub use master_portfolio::{
    CashflowEntry, CashflowKind, MasterPortfolioRecord, PortfolioManifest, PortfolioRegistry,
    SleeveRecord, SleeveStatus, TransferEndpoint, TransferResult,
};
pub use options_gate::{evaluate_gate_h_options_cycle, GateHOptionsDecision, GateHOptionsInput};
pub use portfolio::PortfolioExposureBook;
pub use server::{build_router, resolve_slot_account_type, AppState, EngineSlot};
