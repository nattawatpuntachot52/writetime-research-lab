//! Real-time Binance Futures WebSocket Market & User Data Stream parsers and auto-reconnect task.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{info, warn};
use trading_core::Bar;

use crate::client::{BinanceClient, BinanceEndpoints, MarketKind};
use crate::error::{ExchangeError, ExchangeResult};
use crate::venue::{BookTicker, OrderBookLevel, OrderBookSnapshot};

#[derive(Debug, Clone, PartialEq)]
pub enum MarketWsEvent {
    BookTicker(BookTicker),
    ClosedKline1m(Bar),
    DepthSnapshot(OrderBookSnapshot),
    Connected { url: String },
    Disconnected { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderTradeUpdate {
    pub symbol: String,
    pub client_order_id: String,
    pub order_id: String,
    pub side: String,
    pub execution_type: String,
    pub order_status: String,
    pub last_filled_qty: Decimal,
    pub cumulative_filled_qty: Decimal,
    pub last_filled_price: Decimal,
    pub avg_price: Decimal,
    pub commission: Decimal,
    pub realized_profit: Decimal,
    pub trade_id: String,
    pub is_maker: bool,
    pub event_time_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserWsEvent {
    OrderTradeUpdate(Box<OrderTradeUpdate>),
    ListenKeyExpired,
    Connected,
    Disconnected { reason: String },
}

fn dec(v: Option<&Value>) -> Decimal {
    match v {
        Some(Value::String(s)) => Decimal::from_str(s.trim()).unwrap_or(Decimal::ZERO),
        Some(Value::Number(n)) => Decimal::from_str(&n.to_string()).unwrap_or(Decimal::ZERO),
        _ => Decimal::ZERO,
    }
}

fn num_f64(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

/// Parse a Binance combined stream (`<sym>@bookTicker` / `<sym>@kline_1m`) JSON text frame.
#[must_use]
pub fn parse_market_ws_frame(raw: &str) -> Option<MarketWsEvent> {
    let root: Value = serde_json::from_str(raw).ok()?;
    let data = root.get("data").unwrap_or(&root);
    let event_type = data.get("e").and_then(Value::as_str).unwrap_or("");

    if event_type == "bookTicker"
        || (event_type != "depthUpdate"
            && data.get("b").and_then(Value::as_str).is_some()
            && data.get("a").and_then(Value::as_str).is_some()
            && data.get("k").is_none())
    {
        let symbol = data.get("s").and_then(Value::as_str)?.to_string();
        let bid = dec(data.get("b"));
        let ask = dec(data.get("a"));
        let ts = data
            .get("E")
            .or_else(|| data.get("T"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        if bid > Decimal::ZERO && ask > Decimal::ZERO {
            return Some(MarketWsEvent::BookTicker(BookTicker {
                symbol,
                bid,
                ask,
                event_time_ms: ts,
            }));
        }
    }

    if event_type == "kline" {
        let k = data.get("k")?;
        let is_closed = k.get("x").and_then(Value::as_bool).unwrap_or(false);
        if is_closed {
            return Some(MarketWsEvent::ClosedKline1m(Bar {
                open_time_ms: k.get("t").and_then(Value::as_i64).unwrap_or(0),
                open: num_f64(k.get("o")),
                high: num_f64(k.get("h")),
                low: num_f64(k.get("l")),
                close: num_f64(k.get("c")),
                volume: num_f64(k.get("v")),
                close_time_ms: k.get("T").and_then(Value::as_i64).unwrap_or(0),
            }));
        }
    }

    if event_type == "depthUpdate"
        || (data.get("b").and_then(Value::as_array).is_some()
            && data.get("a").and_then(Value::as_array).is_some())
        || (data.get("bids").and_then(Value::as_array).is_some()
            && data.get("asks").and_then(Value::as_array).is_some())
    {
        let parse_side = |key_a: &str, key_b: &str| -> Vec<OrderBookLevel> {
            let arr = data
                .get(key_a)
                .or_else(|| data.get(key_b))
                .and_then(Value::as_array);
            let Some(rows) = arr else {
                return Vec::new();
            };
            rows.iter()
                .filter_map(|row| {
                    let pair = row.as_array()?;
                    if pair.len() < 2 {
                        return None;
                    }
                    let price = num_f64(pair.first());
                    let qty = num_f64(pair.get(1));
                    if price > 0.0 && qty > 0.0 {
                        Some(OrderBookLevel { price, qty })
                    } else {
                        None
                    }
                })
                .take(25)
                .collect()
        };
        let mut bids = parse_side("b", "bids");
        let mut asks = parse_side("a", "asks");
        if !bids.is_empty() || !asks.is_empty() {
            bids.sort_by(|x, y| y.price.total_cmp(&x.price));
            asks.sort_by(|x, y| x.price.total_cmp(&y.price));
            let symbol = data
                .get("s")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .or_else(|| {
                    root.get("stream")
                        .and_then(Value::as_str)
                        .and_then(|s| s.split('@').next())
                        .filter(|s| !s.is_empty())
                        .map(str::to_ascii_uppercase)
                })
                .unwrap_or_default();
            let event_time_ms = data
                .get("E")
                .or_else(|| data.get("T"))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            return Some(MarketWsEvent::DepthSnapshot(OrderBookSnapshot {
                symbol,
                event_time_ms,
                bids,
                asks,
            }));
        }
    }

    None
}

/// Parse a Binance Futures / Portfolio Margin User Data Stream frame (`ORDER_TRADE_UPDATE`).
#[must_use]
pub fn parse_user_ws_frame(raw: &str) -> Option<UserWsEvent> {
    let root: Value = serde_json::from_str(raw).ok()?;
    let event_type = root.get("e").and_then(Value::as_str)?;
    if event_type == "listenKeyExpired" {
        return Some(UserWsEvent::ListenKeyExpired);
    }
    if event_type == "ORDER_TRADE_UPDATE" {
        let o = root.get("o")?;
        let order_id = match o.get("i") {
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::String(s)) => s.clone(),
            _ => String::new(),
        };
        let trade_id = match o.get("t") {
            Some(Value::Number(n)) => {
                let s = n.to_string();
                if s == "0" {
                    String::new()
                } else {
                    s
                }
            }
            Some(Value::String(s)) => {
                let trimmed = s.trim();
                if trimmed.is_empty() || trimmed == "0" {
                    String::new()
                } else {
                    trimmed.to_string()
                }
            }
            _ => String::new(),
        };
        return Some(UserWsEvent::OrderTradeUpdate(Box::new(OrderTradeUpdate {
            symbol: o.get("s").and_then(Value::as_str).unwrap_or("").to_string(),
            client_order_id: o.get("c").and_then(Value::as_str).unwrap_or("").to_string(),
            order_id,
            side: o.get("S").and_then(Value::as_str).unwrap_or("").to_string(),
            execution_type: o.get("x").and_then(Value::as_str).unwrap_or("").to_string(),
            order_status: o.get("X").and_then(Value::as_str).unwrap_or("").to_string(),
            last_filled_qty: dec(o.get("l")),
            cumulative_filled_qty: dec(o.get("z")),
            last_filled_price: dec(o.get("L")),
            avg_price: dec(o.get("ap")),
            commission: dec(o.get("n")),
            realized_profit: dec(o.get("rp")),
            trade_id,
            is_maker: o.get("m").and_then(Value::as_bool).unwrap_or(false),
            event_time_ms: root.get("E").and_then(Value::as_i64).unwrap_or(0),
        })));
    }
    None
}

async fn run_market_ws_loop(ws_url: String, tx: mpsc::Sender<MarketWsEvent>) {
    let mut backoff_ms = 500u64;
    loop {
        match connect_async(&ws_url).await {
            Ok((mut ws_stream, _)) => {
                backoff_ms = 500;
                info!(url = %ws_url, "Binance market WebSocket connected");
                if tx
                    .send(MarketWsEvent::Connected {
                        url: ws_url.clone(),
                    })
                    .await
                    .is_err()
                {
                    break;
                }
                while let Some(msg_res) = ws_stream.next().await {
                    match msg_res {
                        Ok(Message::Text(txt)) => {
                            if let Some(ev) = parse_market_ws_frame(&txt) {
                                match ev {
                                    MarketWsEvent::BookTicker(_)
                                    | MarketWsEvent::DepthSnapshot(_) => {
                                        if let Err(mpsc::error::TrySendError::Closed(_)) =
                                            tx.try_send(ev)
                                        {
                                            return;
                                        }
                                    }
                                    _ => {
                                        if tx.send(ev).await.is_err() {
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        Ok(Message::Ping(payload)) => {
                            if let Err(err) = ws_stream.send(Message::Pong(payload)).await {
                                let reason = format!("{ws_url}: pong error: {err}");
                                warn!("{reason}");
                                let _ = tx.send(MarketWsEvent::Disconnected { reason }).await;
                                break;
                            }
                        }
                        Ok(Message::Close(frame)) => {
                            let reason = format!("{ws_url}: server closed: {frame:?}");
                            warn!("{reason}");
                            let _ = tx.send(MarketWsEvent::Disconnected { reason }).await;
                            break;
                        }
                        Ok(_) => {}
                        Err(err) => {
                            let reason = format!("{ws_url}: ws read error: {err}");
                            warn!("{reason}");
                            let _ = tx.send(MarketWsEvent::Disconnected { reason }).await;
                            break;
                        }
                    }
                }
            }
            Err(err) => {
                let reason = format!("{ws_url}: ws connect error: {err}");
                warn!("{reason}");
                if tx
                    .send(MarketWsEvent::Disconnected { reason })
                    .await
                    .is_err()
                {
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
        backoff_ms = (backoff_ms * 2).min(15_000);
    }
}

/// Resolved Binance WebSocket URLs for a symbol across USD-M (`fstream`) and COIN-M (`dstream`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketStreamUrls {
    pub book_url: String,
    pub kline_url: String,
    pub depth_url: String,
}

/// Build the combined-stream WebSocket URLs for `symbol` using `endpoints`.
///
/// - USD-M (`fstream.binance.com`): uses split `/public` (`@bookTicker`, `@depth20@500ms`) and
///   `/market` (`@kline_1m`) bases.
/// - COIN-M (`dstream.binance.com`): uses unified base `wss://dstream.binance.com/stream?streams=...`
///   for `<sym>@bookTicker`, `<sym>@kline_1m`, and `<sym>@depth20@100ms`.
#[must_use]
pub fn build_market_stream_urls(endpoints: &BinanceEndpoints, symbol: &str) -> MarketStreamUrls {
    let sym_lower = symbol.trim().to_ascii_lowercase();
    let depth_speed = match endpoints.market_kind {
        MarketKind::CoinM => "100ms",
        MarketKind::UsdM => "500ms",
    };
    MarketStreamUrls {
        book_url: format!(
            "{}/stream?streams={sym_lower}@bookTicker",
            endpoints.public_ws_base
        ),
        kline_url: format!(
            "{}/stream?streams={sym_lower}@kline_1m",
            endpoints.market_ws_base
        ),
        depth_url: format!(
            "{}/stream?streams={sym_lower}@depth20@{depth_speed}",
            endpoints.public_ws_base
        ),
    }
}

/// Spawn resilient auto-reconnecting Tokio WebSocket streams for `<sym>@bookTicker`,
/// `<sym>@kline_1m`, and `<sym>@depth20`.
pub fn spawn_public_market_stream(
    endpoints: &BinanceEndpoints,
    symbol: &str,
    tx: mpsc::Sender<MarketWsEvent>,
) -> tokio::task::JoinHandle<()> {
    let urls = build_market_stream_urls(endpoints, symbol);

    tokio::spawn(async move {
        let book_task = tokio::spawn(run_market_ws_loop(urls.book_url, tx.clone()));
        let kline_task = tokio::spawn(run_market_ws_loop(urls.kline_url, tx.clone()));
        let depth_task = tokio::spawn(run_market_ws_loop(urls.depth_url, tx));
        let _ = tokio::join!(book_task, kline_task, depth_task);
    })
}

/// Latest-quote coalesced market stream receivers preventing TCP receive-buffer queue buildup.
pub struct CoalescedMarketStreams {
    pub book_rx: watch::Receiver<Option<BookTicker>>,
    pub depth_rx: watch::Receiver<Option<OrderBookSnapshot>>,
    pub control_rx: mpsc::Receiver<MarketWsEvent>,
    pub raw_book_frames: Arc<AtomicU64>,
    pub handle: tokio::task::JoinHandle<()>,
}

async fn run_coalesced_ws_loop(
    ws_url: String,
    book_tx: Option<watch::Sender<Option<BookTicker>>>,
    depth_tx: Option<watch::Sender<Option<OrderBookSnapshot>>>,
    control_tx: mpsc::Sender<MarketWsEvent>,
    raw_book_frames: Arc<AtomicU64>,
) {
    let mut backoff_ms = 500u64;
    loop {
        match connect_async(&ws_url).await {
            Ok((mut ws_stream, _)) => {
                backoff_ms = 500;
                info!(url = %ws_url, "Binance market WebSocket connected");
                if control_tx
                    .send(MarketWsEvent::Connected {
                        url: ws_url.clone(),
                    })
                    .await
                    .is_err()
                {
                    break;
                }
                while let Some(msg_res) = ws_stream.next().await {
                    match msg_res {
                        Ok(Message::Text(txt)) => {
                            if let Some(ev) = parse_market_ws_frame(&txt) {
                                match ev {
                                    MarketWsEvent::BookTicker(bt) => {
                                        raw_book_frames.fetch_add(1, Ordering::Relaxed);
                                        if let Some(ref tx) = book_tx {
                                            if tx.send(Some(bt)).is_err() {
                                                return;
                                            }
                                        }
                                    }
                                    MarketWsEvent::DepthSnapshot(ob) => {
                                        if let Some(ref tx) = depth_tx {
                                            if tx.send(Some(ob)).is_err() {
                                                return;
                                            }
                                        }
                                    }
                                    other => {
                                        if control_tx.send(other).await.is_err() {
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        Ok(Message::Ping(payload)) => {
                            if let Err(err) = ws_stream.send(Message::Pong(payload)).await {
                                let reason = format!("{ws_url}: pong error: {err}");
                                warn!("{reason}");
                                let _ = control_tx
                                    .send(MarketWsEvent::Disconnected { reason })
                                    .await;
                                break;
                            }
                        }
                        Ok(Message::Close(frame)) => {
                            let reason = format!("{ws_url}: server closed: {frame:?}");
                            warn!("{reason}");
                            let _ = control_tx
                                .send(MarketWsEvent::Disconnected { reason })
                                .await;
                            break;
                        }
                        Ok(_) => {}
                        Err(err) => {
                            let reason = format!("{ws_url}: ws read error: {err}");
                            warn!("{reason}");
                            let _ = control_tx
                                .send(MarketWsEvent::Disconnected { reason })
                                .await;
                            break;
                        }
                    }
                }
            }
            Err(err) => {
                let reason = format!("{ws_url}: ws connect error: {err}");
                warn!("{reason}");
                if control_tx
                    .send(MarketWsEvent::Disconnected { reason })
                    .await
                    .is_err()
                {
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
        backoff_ms = (backoff_ms * 2).min(15_000);
    }
}

/// Spawn latest-value coalesced WebSocket streams (`watch` for `@bookTicker` and `@depth20`,
/// reliable `mpsc` for `@kline_1m` closed bars and connection lifecycle events).
#[must_use]
pub fn spawn_coalesced_market_stream(
    endpoints: &BinanceEndpoints,
    symbol: &str,
) -> CoalescedMarketStreams {
    let urls = build_market_stream_urls(endpoints, symbol);

    let (book_tx, book_rx) = watch::channel(None);
    let (depth_tx, depth_rx) = watch::channel(None);
    let (control_tx, control_rx) = mpsc::channel(256);
    let raw_book_frames = Arc::new(AtomicU64::new(0));

    let raw_clone = Arc::clone(&raw_book_frames);
    let ctrl_book = control_tx.clone();
    let ctrl_kline = control_tx.clone();
    let ctrl_depth = control_tx;
    let raw_kline = Arc::clone(&raw_book_frames);
    let raw_depth = Arc::clone(&raw_book_frames);

    let handle = tokio::spawn(async move {
        let book_task = tokio::spawn(run_coalesced_ws_loop(
            urls.book_url,
            Some(book_tx),
            None,
            ctrl_book,
            raw_clone,
        ));
        let kline_task = tokio::spawn(run_coalesced_ws_loop(
            urls.kline_url,
            None,
            None,
            ctrl_kline,
            raw_kline,
        ));
        let depth_task = tokio::spawn(run_coalesced_ws_loop(
            urls.depth_url,
            None,
            Some(depth_tx),
            ctrl_depth,
            raw_depth,
        ));
        let _ = tokio::join!(book_task, kline_task, depth_task);
    });

    CoalescedMarketStreams {
        book_rx,
        depth_rx,
        control_rx,
        raw_book_frames,
        handle,
    }
}

async fn run_user_data_stream_loop(client: Arc<BinanceClient>, tx: mpsc::Sender<UserWsEvent>) {
    let mut backoff_ms = 1_000u64;
    loop {
        let listen_key = match client.create_listen_key().await {
            Ok(k) => k,
            Err(err) => {
                let reason = format!("listenKey creation failed: {err}");
                warn!("{reason}");
                if tx.send(UserWsEvent::Disconnected { reason }).await.is_err() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                backoff_ms = (backoff_ms * 2).min(30_000);
                continue;
            }
        };
        let ws_url = format!("{}/{listen_key}", client.endpoints().user_ws_base);
        match connect_async(&ws_url).await {
            Ok((mut ws_stream, _)) => {
                backoff_ms = 1_000;
                info!(
                    account_type = client.account_type().as_str(),
                    "Binance User Data Stream connected"
                );
                if tx.send(UserWsEvent::Connected).await.is_err() {
                    let _ = client.close_listen_key().await;
                    break;
                }
                let mut keepalive = tokio::time::interval(Duration::from_secs(30 * 60));
                keepalive.tick().await; // consume immediate initial tick
                loop {
                    tokio::select! {
                        _ = keepalive.tick() => {
                            if let Err(err) = client.keepalive_listen_key().await {
                                warn!("listenKey keepalive failed: {err}; reconnecting user WS");
                                break;
                            }
                        }
                        msg_opt = ws_stream.next() => {
                            match msg_opt {
                                Some(Ok(Message::Text(txt))) => {
                                    if let Some(ev) = parse_user_ws_frame(&txt) {
                                        let expired = matches!(ev, UserWsEvent::ListenKeyExpired);
                                        if tx.send(ev).await.is_err() {
                                            let _ = client.close_listen_key().await;
                                            return;
                                        }
                                        if expired {
                                            warn!("listenKey expired; rotating user WS");
                                            break;
                                        }
                                    }
                                }
                                Some(Ok(Message::Ping(p))) => {
                                    if ws_stream.send(Message::Pong(p)).await.is_err() {
                                        break;
                                    }
                                }
                                Some(Ok(Message::Close(frame))) => {
                                    let reason = format!("user WS closed: {frame:?}");
                                    warn!("{reason}");
                                    let _ = tx.send(UserWsEvent::Disconnected { reason }).await;
                                    break;
                                }
                                Some(Ok(_)) => {}
                                Some(Err(err)) => {
                                    let reason = format!("user WS read error: {err}");
                                    warn!("{reason}");
                                    let _ = tx.send(UserWsEvent::Disconnected { reason }).await;
                                    break;
                                }
                                None => {
                                    let _ = tx.send(UserWsEvent::Disconnected {
                                        reason: "user WS stream ended".into(),
                                    }).await;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            Err(err) => {
                let reason = format!("user WS connect failed: {err}");
                warn!("{reason}");
                if tx.send(UserWsEvent::Disconnected { reason }).await.is_err() {
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
        backoff_ms = (backoff_ms * 2).min(30_000);
    }
}

/// Spawn a resilient auto-reconnecting Binance User Data Stream (`ORDER_TRADE_UPDATE`)
/// with automatic `listenKey` creation, 30-minute keepalive, and explicit Pong replies.
pub fn spawn_user_data_stream(
    client: Arc<BinanceClient>,
    tx: mpsc::Sender<UserWsEvent>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(run_user_data_stream_loop(client, tx))
}

/// Strict `(symbol_upper, client_order_id_prefix)` ownership key for multi-engine PAPI demuxing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserWsRouteKey {
    pub symbol_upper: String,
    pub client_prefix: String,
}

impl UserWsRouteKey {
    pub fn new(
        symbol: impl Into<String>,
        client_prefix: impl Into<String>,
    ) -> ExchangeResult<Self> {
        let symbol_upper = symbol.into().trim().to_ascii_uppercase();
        let client_prefix = client_prefix.into().trim().to_string();
        if symbol_upper.is_empty() || client_prefix.is_empty() {
            return Err(ExchangeError::InvalidConfig(
                "UserWsRouteKey requires non-empty symbol and client_prefix".into(),
            ));
        }
        Ok(Self {
            symbol_upper,
            client_prefix,
        })
    }

    #[must_use]
    pub fn matches(&self, upd: &OrderTradeUpdate) -> bool {
        upd.symbol.eq_ignore_ascii_case(&self.symbol_upper)
            && crate::owns_client_order_id(&self.client_prefix, &upd.client_order_id)
    }

    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.symbol_upper == other.symbol_upper
            && (self.client_prefix.starts_with(&other.client_prefix)
                || other.client_prefix.starts_with(&self.client_prefix))
    }
}

struct UserWsSubscriber {
    key: UserWsRouteKey,
    tx: mpsc::Sender<UserWsEvent>,
}

/// Multi-engine demultiplexer sharing a single Binance Portfolio Margin `listenKey` User Data Stream.
///
/// Routing invariants:
/// - `UserWsEvent::OrderTradeUpdate` is delivered ONLY to the unique subscriber matching BOTH
///   `symbol_upper` (case-insensitive) AND the exact, case-sensitive slot prefix before `_`.
/// - Manual orders or foreign bot prefixes are strictly ignored (never misrouted).
/// - `Connected`, `Disconnected`, and `ListenKeyExpired` lifecycle events are broadcast to every
///   active subscriber.
/// - Conflicting/overlapping `(symbol_upper, client_prefix)` registrations are rejected fail-closed.
/// - Read lock is never held across `.await` points.
#[derive(Clone, Default)]
pub struct UserWsDemuxer {
    subscribers: Arc<RwLock<Vec<UserWsSubscriber>>>,
    routed_events: Arc<AtomicU64>,
    ignored_events: Arc<AtomicU64>,
    dropped_events: Arc<AtomicU64>,
}

impl UserWsDemuxer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new engine subscriber and return its isolated `mpsc::Receiver<UserWsEvent>`.
    pub fn subscribe(
        &self,
        symbol: impl Into<String>,
        client_prefix: impl Into<String>,
        channel_capacity: usize,
    ) -> ExchangeResult<mpsc::Receiver<UserWsEvent>> {
        let key = UserWsRouteKey::new(symbol, client_prefix)?;
        let cap = channel_capacity.max(1);
        let (tx, rx) = mpsc::channel(cap);
        self.subscribe_sender(key, tx)?;
        Ok(rx)
    }

    /// Register a caller-owned `mpsc::Sender<UserWsEvent>` under a validated route key.
    pub fn subscribe_sender(
        &self,
        key: UserWsRouteKey,
        tx: mpsc::Sender<UserWsEvent>,
    ) -> ExchangeResult<()> {
        let mut guard = self.subscribers.write().unwrap_or_else(|e| e.into_inner());
        guard.retain(|s| !s.tx.is_closed());
        if let Some(conflict) = guard.iter().find(|s| s.key.overlaps(&key)) {
            return Err(ExchangeError::InvalidConfig(format!(
                "overlapping UserWsDemuxer route ({}, {}) conflicts with existing ({}, {})",
                key.symbol_upper,
                key.client_prefix,
                conflict.key.symbol_upper,
                conflict.key.client_prefix
            )));
        }
        guard.push(UserWsSubscriber { key, tx });
        Ok(())
    }

    /// Remove a subscriber matching `key`. Returns `true` if a matching route was removed.
    #[must_use]
    pub fn unsubscribe(&self, key: &UserWsRouteKey) -> bool {
        let mut guard = self.subscribers.write().unwrap_or_else(|e| e.into_inner());
        let before = guard.len();
        guard.retain(|s| &s.key != key);
        guard.len() < before
    }

    #[must_use]
    pub fn subscriber_count(&self) -> usize {
        let guard = self.subscribers.read().unwrap_or_else(|e| e.into_inner());
        guard.iter().filter(|s| !s.tx.is_closed()).count()
    }

    #[must_use]
    pub fn routed_events(&self) -> u64 {
        self.routed_events.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn ignored_events(&self) -> u64 {
        self.ignored_events.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn dropped_events(&self) -> u64 {
        self.dropped_events.load(Ordering::Relaxed)
    }

    /// Route a single `UserWsEvent` to matching subscriber(s) without holding locks across `.await`.
    /// Returns the number of subscribers that successfully accepted the event.
    pub async fn dispatch(&self, event: UserWsEvent) -> usize {
        match event {
            UserWsEvent::OrderTradeUpdate(upd) => {
                let target = {
                    let guard = self.subscribers.read().unwrap_or_else(|e| e.into_inner());
                    guard
                        .iter()
                        .find(|s| !s.tx.is_closed() && s.key.matches(&upd))
                        .map(|s| s.tx.clone())
                };
                let Some(tx) = target else {
                    self.ignored_events.fetch_add(1, Ordering::Relaxed);
                    return 0;
                };
                let send_res = tokio::time::timeout(
                    Duration::from_secs(5),
                    tx.send(UserWsEvent::OrderTradeUpdate(upd)),
                )
                .await;
                match send_res {
                    Ok(Ok(())) => {
                        self.routed_events.fetch_add(1, Ordering::Relaxed);
                        1
                    }
                    Ok(Err(_)) => {
                        self.dropped_events.fetch_add(1, Ordering::Relaxed);
                        0
                    }
                    Err(_) => {
                        warn!("UserWsDemuxer timed out delivering OrderTradeUpdate to slow subscriber");
                        self.dropped_events.fetch_add(1, Ordering::Relaxed);
                        0
                    }
                }
            }
            lifecycle @ (UserWsEvent::Connected
            | UserWsEvent::Disconnected { .. }
            | UserWsEvent::ListenKeyExpired) => {
                let targets: Vec<mpsc::Sender<UserWsEvent>> = {
                    let guard = self.subscribers.read().unwrap_or_else(|e| e.into_inner());
                    guard
                        .iter()
                        .filter(|s| !s.tx.is_closed())
                        .map(|s| s.tx.clone())
                        .collect()
                };
                let mut delivered = 0usize;
                for tx in targets {
                    let send_res = tokio::time::timeout(
                        Duration::from_millis(500),
                        tx.send(lifecycle.clone()),
                    )
                    .await;
                    match send_res {
                        Ok(Ok(())) => delivered += 1,
                        Ok(Err(_)) | Err(_) => {
                            self.dropped_events.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
                if delivered > 0 {
                    self.routed_events.fetch_add(1, Ordering::Relaxed);
                }
                delivered
            }
        }
    }

    /// Spawn a background task pumping all events from `upstream_rx` into this demuxer.
    #[must_use]
    pub fn spawn_pump(
        self,
        mut upstream_rx: mpsc::Receiver<UserWsEvent>,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            while let Some(ev) = upstream_rx.recv().await {
                let _ = self.dispatch(ev).await;
            }
        })
    }
}

/// Spawn ONE shared Binance Portfolio Margin User Data Stream (`listenKey` + keepalive)
/// feeding a multi-engine `UserWsDemuxer`. Aborting the returned handle stops both the
/// WebSocket connection and the demux pump cleanly.
#[must_use]
pub fn spawn_shared_user_data_stream(
    client: Arc<BinanceClient>,
    demuxer: UserWsDemuxer,
) -> tokio::task::JoinHandle<()> {
    let (upstream_tx, mut upstream_rx) = mpsc::channel(512);
    tokio::spawn(async move {
        let pump_fut = async move {
            while let Some(ev) = upstream_rx.recv().await {
                let _ = demuxer.dispatch(ev).await;
            }
        };
        let stream_fut = run_user_data_stream_loop(client, upstream_tx);
        tokio::join!(stream_fut, pump_fut);
    })
}

const DEPTH_PRICE_SCALE: f64 = 100_000.0;
const MAX_ACCUMULATED_SIDE_LEVELS: usize = 12_000;

fn price_to_key(px: f64) -> i64 {
    (px * DEPTH_PRICE_SCALE).round() as i64
}

fn key_to_price(k: i64) -> f64 {
    (k as f64) / DEPTH_PRICE_SCALE
}

/// Parsed Binance `<symbol>@depth@500ms` / `<symbol>@depth@100ms` incremental diff-depth frame,
/// preserving `qty == 0.0` level deletions and sequence IDs (`U`, `u`, `pu`).
#[derive(Debug, Clone, PartialEq)]
pub struct DiffDepthFrame {
    pub first_update_id: i64,
    pub final_update_id: i64,
    pub prev_final_update_id: i64,
    pub event_time_ms: i64,
    pub bids: Vec<(f64, f64)>,
    pub asks: Vec<(f64, f64)>,
}

/// Parse a Binance Futures incremental `depthUpdate` WebSocket JSON message.
#[must_use]
pub fn parse_diff_depth_frame(raw: &str) -> Option<DiffDepthFrame> {
    let root: Value = serde_json::from_str(raw).ok()?;
    let data = root.get("data").unwrap_or(&root);
    if data.get("e").and_then(Value::as_str) != Some("depthUpdate") {
        return None;
    }
    let parse_side = |key: &str| -> Vec<(f64, f64)> {
        let Some(rows) = data.get(key).and_then(Value::as_array) else {
            return Vec::new();
        };
        rows.iter()
            .filter_map(|row| {
                let pair = row.as_array()?;
                if pair.len() < 2 {
                    return None;
                }
                let px = num_f64(pair.first());
                let qty = num_f64(pair.get(1));
                if px.is_finite() && qty.is_finite() && px > 0.0 && qty >= 0.0 {
                    Some((px, qty))
                } else {
                    None
                }
            })
            .collect()
    };
    Some(DiffDepthFrame {
        first_update_id: data.get("U").and_then(Value::as_i64).unwrap_or(0),
        final_update_id: data.get("u").and_then(Value::as_i64).unwrap_or(0),
        prev_final_update_id: data.get("pu").and_then(Value::as_i64).unwrap_or(0),
        event_time_ms: data
            .get("E")
            .or_else(|| data.get("T"))
            .and_then(Value::as_i64)
            .unwrap_or(0),
        bids: parse_side("b"),
        asks: parse_side("a"),
    })
}

/// Sequence-checked local L2 order book accumulator combining 1,000-level REST snapshots with
/// full-range `<symbol>@depth` incremental diff updates so coarse `$5` / `$10` / `$20` / `$50`
/// DOM tick ladders accumulate authentic outer Binance liquidity beyond the 1,000-tick REST cap.
#[derive(Debug, Clone, Default)]
pub struct LocalOrderBookAccumulator {
    bids: BTreeMap<i64, f64>,
    asks: BTreeMap<i64, f64>,
    last_update_id: i64,
    prev_u: i64,
    event_time_ms: i64,
}

impl LocalOrderBookAccumulator {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed_full(&mut self, snap: &OrderBookSnapshot, last_update_id: i64) {
        self.bids.clear();
        self.asks.clear();
        for lv in &snap.bids {
            if lv.price.is_finite() && lv.qty.is_finite() && lv.price > 0.0 && lv.qty > 0.0 {
                self.bids.insert(price_to_key(lv.price), lv.qty);
            }
        }
        for lv in &snap.asks {
            if lv.price.is_finite() && lv.qty.is_finite() && lv.price > 0.0 && lv.qty > 0.0 {
                self.asks.insert(price_to_key(lv.price), lv.qty);
            }
        }
        self.last_update_id = last_update_id;
        self.prev_u = 0;
        self.event_time_ms = snap.event_time_ms;
    }

    /// Refresh the inner 1,000-level band from a fresh REST snapshot while preserving valid
    /// accumulated outer levels (`< min_snap_bid` and `> max_snap_ask`).
    pub fn refresh_inner_band(&mut self, snap: &OrderBookSnapshot, last_update_id: i64) {
        if snap.bids.is_empty() && snap.asks.is_empty() {
            return;
        }
        if let Some(min_bid) = snap
            .bids
            .iter()
            .map(|l| l.price)
            .reduce(f64::min)
            .map(price_to_key)
        {
            self.bids.retain(|&k, _| k < min_bid);
            for lv in &snap.bids {
                if lv.price > 0.0 && lv.qty > 0.0 {
                    self.bids.insert(price_to_key(lv.price), lv.qty);
                }
            }
        }
        if let Some(max_ask) = snap
            .asks
            .iter()
            .map(|l| l.price)
            .reduce(f64::max)
            .map(price_to_key)
        {
            self.asks.retain(|&k, _| k > max_ask);
            for lv in &snap.asks {
                if lv.price > 0.0 && lv.qty > 0.0 {
                    self.asks.insert(price_to_key(lv.price), lv.qty);
                }
            }
        }
        if let (Some(&best_bid_k), Some(&best_ask_k)) =
            (self.bids.keys().next_back(), self.asks.keys().next())
        {
            if best_bid_k >= best_ask_k {
                self.asks.retain(|&ak, _| ak > best_bid_k);
            }
        }
        self.last_update_id = self.last_update_id.max(last_update_id);
        self.event_time_ms = self.event_time_ms.max(snap.event_time_ms);
    }

    /// Apply one incremental `DiffDepthFrame`. Returns `false` if a sequence gap (`pu != prev_u`)
    /// was detected and the caller should re-seed from REST.
    pub fn apply_diff(&mut self, frame: &DiffDepthFrame) -> bool {
        if self.last_update_id > 0
            && frame.final_update_id > 0
            && frame.final_update_id < self.last_update_id
        {
            return true;
        }
        if self.prev_u > 0
            && frame.prev_final_update_id > 0
            && frame.prev_final_update_id != self.prev_u
        {
            return false;
        }
        for &(px, qty) in &frame.bids {
            let k = price_to_key(px);
            if qty <= 0.0 {
                self.bids.remove(&k);
            } else {
                self.bids.insert(k, qty);
                if let Some(&best_ask_k) = self.asks.keys().next() {
                    if best_ask_k <= k {
                        self.asks.retain(|&ak, _| ak > k);
                    }
                }
            }
        }
        for &(px, qty) in &frame.asks {
            let k = price_to_key(px);
            if qty <= 0.0 {
                self.asks.remove(&k);
            } else {
                self.asks.insert(k, qty);
                if let Some(&best_bid_k) = self.bids.keys().next_back() {
                    if best_bid_k >= k {
                        self.bids.retain(|&bk, _| bk < k);
                    }
                }
            }
        }
        while self.bids.len() > MAX_ACCUMULATED_SIDE_LEVELS {
            let _ = self.bids.pop_first();
        }
        while self.asks.len() > MAX_ACCUMULATED_SIDE_LEVELS {
            let _ = self.asks.pop_last();
        }
        if frame.final_update_id > 0 {
            self.prev_u = frame.final_update_id;
            self.last_update_id = self.last_update_id.max(frame.final_update_id);
        }
        if frame.event_time_ms > 0 {
            self.event_time_ms = frame.event_time_ms;
        }
        true
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bids.is_empty() && self.asks.is_empty()
    }

    #[must_use]
    pub fn snapshot(&self, symbol: &str) -> OrderBookSnapshot {
        let bids = self
            .bids
            .iter()
            .rev()
            .map(|(&k, &qty)| OrderBookLevel {
                price: key_to_price(k),
                qty,
            })
            .collect();
        let asks = self
            .asks
            .iter()
            .map(|(&k, &qty)| OrderBookLevel {
                price: key_to_price(k),
                qty,
            })
            .collect();
        OrderBookSnapshot {
            symbol: symbol.to_string(),
            event_time_ms: self.event_time_ms,
            bids,
            asks,
        }
    }
}

/// Spawn a resilient background task maintaining a wide local L2 order book by combining
/// `GET /fapi/v1/depth?limit=1000` (or `/dapi/v1/depth?limit=1000`) with `<symbol>@depth@500ms`.
#[must_use]
pub fn spawn_diff_depth_accumulator(
    client: Arc<BinanceClient>,
    symbol: String,
    store: Arc<Mutex<(Instant, OrderBookSnapshot)>>,
) -> tokio::task::JoinHandle<()> {
    let sym_upper = symbol.trim().to_ascii_uppercase();
    let sym_lower = sym_upper.to_ascii_lowercase();
    let speed = match client.market_kind() {
        MarketKind::CoinM => "100ms",
        MarketKind::UsdM => "500ms",
    };
    let ws_url = format!(
        "{}/stream?streams={sym_lower}@depth@{speed}",
        client.endpoints().public_ws_base
    );

    tokio::spawn(async move {
        let mut book = LocalOrderBookAccumulator::new();
        let mut backoff_ms = 500u64;

        loop {
            if let Ok(Ok((snap, uid))) = tokio::time::timeout(
                Duration::from_secs(3),
                client.fetch_order_book_depth_with_id(&sym_upper, 1000),
            )
            .await
            {
                if !snap.bids.is_empty() || !snap.asks.is_empty() {
                    if book.is_empty() {
                        book.seed_full(&snap, uid);
                    } else {
                        book.refresh_inner_band(&snap, uid);
                    }
                    if let Ok(mut guard) = store.lock() {
                        *guard = (Instant::now(), book.snapshot(&sym_upper));
                    }
                }
            }

            match connect_async(&ws_url).await {
                Ok((mut ws_stream, _)) => {
                    backoff_ms = 500;
                    if let Ok(Ok((snap, uid))) = tokio::time::timeout(
                        Duration::from_secs(3),
                        client.fetch_order_book_depth_with_id(&sym_upper, 1000),
                    )
                    .await
                    {
                        if !snap.bids.is_empty() || !snap.asks.is_empty() {
                            if book.is_empty() {
                                book.seed_full(&snap, uid);
                            } else {
                                book.refresh_inner_band(&snap, uid);
                            }
                            if let Ok(mut guard) = store.lock() {
                                *guard = (Instant::now(), book.snapshot(&sym_upper));
                            }
                        }
                    }

                    let mut last_inner_refresh = Instant::now();
                    while let Some(msg_res) = ws_stream.next().await {
                        match msg_res {
                            Ok(Message::Text(txt)) => {
                                let Some(frame) = parse_diff_depth_frame(&txt) else {
                                    continue;
                                };
                                if !book.apply_diff(&frame) {
                                    if let Ok(Ok((snap, uid))) = tokio::time::timeout(
                                        Duration::from_secs(3),
                                        client.fetch_order_book_depth_with_id(&sym_upper, 1000),
                                    )
                                    .await
                                    {
                                        book.seed_full(&snap, uid);
                                        last_inner_refresh = Instant::now();
                                    }
                                } else if last_inner_refresh.elapsed() >= Duration::from_secs(20) {
                                    last_inner_refresh = Instant::now();
                                    if let Ok(Ok((snap, uid))) = tokio::time::timeout(
                                        Duration::from_secs(3),
                                        client.fetch_order_book_depth_with_id(&sym_upper, 1000),
                                    )
                                    .await
                                    {
                                        book.refresh_inner_band(&snap, uid);
                                    }
                                }
                                if !book.is_empty() {
                                    if let Ok(mut guard) = store.lock() {
                                        *guard = (Instant::now(), book.snapshot(&sym_upper));
                                    }
                                }
                            }
                            Ok(Message::Ping(payload)) => {
                                let _ = ws_stream.send(Message::Pong(payload)).await;
                            }
                            Ok(Message::Close(_)) | Err(_) => break,
                            _ => {}
                        }
                    }
                }
                Err(err) => {
                    warn!(url = %ws_url, error = %err, "diff-depth WebSocket connect failed; retrying");
                }
            }

            tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
            backoff_ms = (backoff_ms * 2).min(15_000);
        }
    })
}
