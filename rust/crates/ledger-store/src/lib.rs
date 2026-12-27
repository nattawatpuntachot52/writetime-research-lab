//! Crash-safe SQLite WAL Ledger & Append-Only Audit Store (`ledger-store`).
//!
//! 100% schema backward-compatible with the live Python Plan Z1 SQLite ledger
//! (`data/live_z1/state.db`), adding an immutable `audit_events` table for
//! deterministic RiskGate & Shadow/Canary execution traceability.

#![forbid(unsafe_code)]

pub mod analytics;
pub mod backup;
pub mod error;
pub mod models;
pub mod store;

pub use analytics::{
    compute_ledger_analytics, compute_ledger_analytics_with_contract, compute_price_zone_profile,
    compute_price_zone_profile_with_contract,
};
pub use error::{LedgerError, LedgerResult};
pub use models::{
    AccumulatedCfPoint, AuditEvent, BetaMetrics, CapitalAdjustment, CapitalEventRow,
    CapitalUtilization, EquityCurvePoint, EquitySnapshotRow, EventRow, ExecutedVolumeSummary,
    LedgerAnalytics, LedgerSummary, LotRecord, LotStatus, MatchedTradeRow, PriceZoneBin,
    PriceZoneOrderPoint, PriceZoneProfile, SeenTradeInput, WeeklyCashflowPoint,
};
pub use store::LedgerStore;
