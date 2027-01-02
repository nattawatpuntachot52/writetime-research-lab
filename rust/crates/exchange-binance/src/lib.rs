//! Async Binance Futures / Portfolio Margin Venue Adapter & Real-Time WebSocket Streams.
//!
//! Safety guarantees:
//! - RAM-only credentials zeroized on drop (`ZeroizedCredentials`) with redacted `Debug`.
//! - Order placement accepts ONLY `risk_gate::ApprovedOrder` (compile-time unbypassable).
//! - Single-order cancellation enforces `MANAGED_ONLY` prefix ownership; bulk `cancelAll` is absent.
//! - Exposes venue-agnostic `ExchangeVenue` and Gate H `OptionsVenue` traits for Phase 5 Deribit expansion.

#![forbid(unsafe_code)]

pub mod client;
pub mod error;
pub mod options_board;
pub mod signing;
pub mod venue;
pub mod ws;

/// A managed client ID is `<slot prefix>_<order details>`. A longer prefix
/// beginning with the same bytes is not owned by this slot.
#[must_use]
pub fn owns_client_order_id(prefix: &str, cid: &str) -> bool {
    !prefix.is_empty()
        && cid
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_prefix('_'))
            .is_some_and(|details| !details.is_empty())
}

pub use client::{
    coinm_pair_from_symbol, parse_book_ticker, parse_exchange_order, parse_klines_1m,
    parse_mark_price, parse_position_risk, parse_symbol_filters_from_exchange_info,
    parse_user_trades, AccountType, BinanceClient, BinanceEndpoints, MarketKind,
};
pub use error::{ExchangeError, ExchangeResult};
pub use signing::{sign_query, ZeroizedCredentials};
pub use venue::{
    validate_options_chain_o3, AccountSummary, BookTicker, ExchangeOrder, ExchangeVenue,
    OptionQuote, OptionsSurfaceReport, OptionsVenue, OrderBookLevel, OrderBookSnapshot,
    OrderReceipt, PortfolioRiskSnapshot, PositionRisk, UserTrade,
};
pub use ws::{
    build_market_stream_urls, parse_diff_depth_frame, parse_market_ws_frame, parse_user_ws_frame,
    spawn_coalesced_market_stream, spawn_diff_depth_accumulator, spawn_public_market_stream,
    spawn_shared_user_data_stream, spawn_user_data_stream, CoalescedMarketStreams, DiffDepthFrame,
    LocalOrderBookAccumulator, MarketStreamUrls, MarketWsEvent, OrderTradeUpdate, UserWsDemuxer,
    UserWsEvent, UserWsRouteKey,
};
