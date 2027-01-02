use std::str::FromStr;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use risk_gate::{ApprovedOrder, OrderSide, TimeInForce};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use trading_core::{Bar, ProductType, SymbolFilters};

use crate::error::{ExchangeError, ExchangeResult};
use crate::signing::ZeroizedCredentials;
use crate::venue::{
    AccountSummary, BookTicker, ExchangeOrder, ExchangeVenue, OrderBookLevel, OrderBookSnapshot,
    OrderReceipt, PortfolioRiskSnapshot, PositionRisk, UserTrade,
};

mod portfolio;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MarketKind {
    #[default]
    UsdM,
    CoinM,
}

impl MarketKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UsdM => "USD_M",
            Self::CoinM => "COIN_M",
        }
    }

    #[must_use]
    pub const fn is_coin_m(self) -> bool {
        matches!(self, Self::CoinM)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountType {
    PortfolioMargin,
    PortfolioMarginCoinM,
    Standard,
    StandardCoinM,
    Testnet,
}

impl AccountType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PortfolioMargin => "PORTFOLIO_MARGIN",
            Self::PortfolioMarginCoinM => "PORTFOLIO_MARGIN_COIN_M",
            Self::Standard => "STANDARD",
            Self::StandardCoinM => "STANDARD_COIN_M",
            Self::Testnet => "TESTNET",
        }
    }

    #[must_use]
    pub const fn market_kind(self) -> MarketKind {
        match self {
            Self::PortfolioMarginCoinM | Self::StandardCoinM => MarketKind::CoinM,
            Self::PortfolioMargin | Self::Standard | Self::Testnet => MarketKind::UsdM,
        }
    }

    #[must_use]
    pub const fn is_coin_m(self) -> bool {
        self.market_kind().is_coin_m()
    }

    #[must_use]
    pub const fn is_portfolio_margin(self) -> bool {
        matches!(self, Self::PortfolioMargin | Self::PortfolioMarginCoinM)
    }

    #[must_use]
    pub const fn supports_market_kind(self, kind: MarketKind) -> bool {
        !(matches!(self, Self::Testnet) && matches!(kind, MarketKind::CoinM))
    }

    #[must_use]
    pub const fn with_market_kind(self, kind: MarketKind) -> Self {
        match (self, kind) {
            (Self::PortfolioMargin | Self::PortfolioMarginCoinM, MarketKind::UsdM) => {
                Self::PortfolioMargin
            }
            (Self::PortfolioMargin | Self::PortfolioMarginCoinM, MarketKind::CoinM) => {
                Self::PortfolioMarginCoinM
            }
            (Self::Standard | Self::StandardCoinM, MarketKind::UsdM) => Self::Standard,
            (Self::Standard | Self::StandardCoinM, MarketKind::CoinM) => Self::StandardCoinM,
            (Self::Testnet, _) => Self::Testnet,
        }
    }

    pub fn parse(raw: &str) -> ExchangeResult<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "PORTFOLIO_MARGIN" | "PM" | "PM_UM" | "PORTFOLIO_MARGIN_UM" => {
                Ok(Self::PortfolioMargin)
            }
            "PORTFOLIO_MARGIN_COIN_M"
            | "PORTFOLIO_MARGIN_CM"
            | "PM_CM"
            | "PM_COIN_M"
            | "PAPI_CM" => Ok(Self::PortfolioMarginCoinM),
            "STANDARD" | "UM" | "FAPI" => Ok(Self::Standard),
            "STANDARD_COIN_M" | "STANDARD_CM" | "CM" | "COIN_M" | "DAPI" => Ok(Self::StandardCoinM),
            "TESTNET" => Ok(Self::Testnet),
            other => Err(ExchangeError::InvalidConfig(format!(
                "unsupported account_type {other:?}; expected PORTFOLIO_MARGIN, PORTFOLIO_MARGIN_COIN_M, STANDARD, STANDARD_COIN_M, or TESTNET"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinanceEndpoints {
    pub market_rest_base: String,
    pub trade_rest_base: String,
    /// Binance Futures public orderbook stream base (`@bookTicker`, `@depth20`).
    pub public_ws_base: String,
    /// Binance Futures market stream base (`@kline_1m`, trades, markPrice).
    pub market_ws_base: String,
    pub user_ws_base: String,
    pub order_prefix_path: String,
    /// Public market REST API prefix (`"/fapi/v1"` for USD-M, `"/dapi/v1"` for COIN-M).
    pub market_api_prefix: String,
    pub market_kind: MarketKind,
}

impl BinanceEndpoints {
    #[must_use]
    pub fn for_account_type(account_type: AccountType) -> Self {
        match account_type {
            AccountType::PortfolioMargin => Self {
                market_rest_base: "https://fapi.binance.com".into(),
                trade_rest_base: "https://papi.binance.com".into(),
                public_ws_base: "wss://fstream.binance.com/public".into(),
                market_ws_base: "wss://fstream.binance.com/market".into(),
                user_ws_base: "wss://fstream.binance.com/pm/ws".into(),
                order_prefix_path: "/papi/v1/um".into(),
                market_api_prefix: "/fapi/v1".into(),
                market_kind: MarketKind::UsdM,
            },
            AccountType::PortfolioMarginCoinM => Self {
                market_rest_base: "https://dapi.binance.com".into(),
                trade_rest_base: "https://papi.binance.com".into(),
                public_ws_base: "wss://dstream.binance.com".into(),
                market_ws_base: "wss://dstream.binance.com".into(),
                user_ws_base: "wss://fstream.binance.com/pm/ws".into(),
                order_prefix_path: "/papi/v1/cm".into(),
                market_api_prefix: "/dapi/v1".into(),
                market_kind: MarketKind::CoinM,
            },
            AccountType::Standard => Self {
                market_rest_base: "https://fapi.binance.com".into(),
                trade_rest_base: "https://fapi.binance.com".into(),
                public_ws_base: "wss://fstream.binance.com/public".into(),
                market_ws_base: "wss://fstream.binance.com/market".into(),
                user_ws_base: "wss://fstream.binance.com/ws".into(),
                order_prefix_path: "/fapi/v1".into(),
                market_api_prefix: "/fapi/v1".into(),
                market_kind: MarketKind::UsdM,
            },
            AccountType::StandardCoinM => Self {
                market_rest_base: "https://dapi.binance.com".into(),
                trade_rest_base: "https://dapi.binance.com".into(),
                public_ws_base: "wss://dstream.binance.com".into(),
                market_ws_base: "wss://dstream.binance.com".into(),
                user_ws_base: "wss://dstream.binance.com/ws".into(),
                order_prefix_path: "/dapi/v1".into(),
                market_api_prefix: "/dapi/v1".into(),
                market_kind: MarketKind::CoinM,
            },
            AccountType::Testnet => Self {
                market_rest_base: "https://testnet.binancefuture.com".into(),
                trade_rest_base: "https://testnet.binancefuture.com".into(),
                public_ws_base: "wss://stream.binancefuture.com".into(),
                market_ws_base: "wss://stream.binancefuture.com".into(),
                user_ws_base: "wss://stream.binancefuture.com/ws".into(),
                order_prefix_path: "/fapi/v1".into(),
                market_api_prefix: "/fapi/v1".into(),
                market_kind: MarketKind::UsdM,
            },
        }
    }

    #[must_use]
    pub fn for_account_and_market(account_type: AccountType, market_kind: MarketKind) -> Self {
        Self::for_account_type(account_type.with_market_kind(market_kind))
    }
}

fn parse_dec(v: Option<&Value>, default: &str) -> Decimal {
    let raw = match v {
        Some(Value::String(s)) if !s.trim().is_empty() => s.trim(),
        Some(Value::Number(n)) => {
            return Decimal::from_str(&n.to_string()).unwrap_or(Decimal::ZERO)
        }
        _ => default,
    };
    Decimal::from_str(raw).unwrap_or_else(|_| Decimal::from_str(default).unwrap_or(Decimal::ZERO))
}

fn parse_f64(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

/// Async Binance HTTP/2 REST client supporting Public Read-Only and RAM-only Signed sessions.
///
/// Notice: bulk `cancelAllOpenOrders` is intentionally NOT implemented.
#[derive(Clone)]
pub struct BinanceClient {
    http: Client,
    account_type: AccountType,
    endpoints: BinanceEndpoints,
    client_prefix: String,
    recv_window_ms: u64,
    time_offset_ms: Arc<AtomicI64>,
    /// Unbiased `exchange_server_ms - local_utc_ms` used for market WS freshness validation.
    clock_offset_ms: Arc<AtomicI64>,
    /// Epoch ms until which CM conditional open orders should hit `/papi/v1/cm/conditional/openOrders`
    /// first because `/papi/v1/cm/algo/openAlgoOrders` returned HTTP 405 (-4084) / 404.
    cm_conditional_legacy_until_ms: Arc<AtomicI64>,
    credentials: Option<ZeroizedCredentials>,
}

impl BinanceClient {
    pub fn new_public(
        account_type: AccountType,
        client_prefix: impl Into<String>,
    ) -> ExchangeResult<Self> {
        let prefix = client_prefix.into().trim().to_string();
        if prefix.is_empty() {
            return Err(ExchangeError::InvalidConfig(
                "client_prefix must be non-empty".into(),
            ));
        }
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(12))
            .pool_idle_timeout(Duration::from_secs(10))
            .tcp_keepalive(Duration::from_secs(15))
            .tcp_nodelay(true)
            .build()?;
        Ok(Self {
            http,
            account_type,
            endpoints: BinanceEndpoints::for_account_type(account_type),
            client_prefix: prefix,
            recv_window_ms: 15_000,
            time_offset_ms: Arc::new(AtomicI64::new(0)),
            clock_offset_ms: Arc::new(AtomicI64::new(0)),
            cm_conditional_legacy_until_ms: Arc::new(AtomicI64::new(0)),
            credentials: None,
        })
    }

    pub fn new_signed(
        account_type: AccountType,
        client_prefix: impl Into<String>,
        credentials: ZeroizedCredentials,
    ) -> ExchangeResult<Self> {
        let mut client = Self::new_public(account_type, client_prefix)?;
        client.credentials = Some(credentials);
        Ok(client)
    }

    /// Construct a `BinanceClient` with explicit custom endpoints (e.g., for local HTTP contract tests).
    pub fn with_endpoints(
        account_type: AccountType,
        endpoints: BinanceEndpoints,
        client_prefix: impl Into<String>,
        credentials: Option<ZeroizedCredentials>,
    ) -> ExchangeResult<Self> {
        let mut client = Self::new_public(account_type, client_prefix)?;
        client.endpoints = endpoints;
        client.credentials = credentials;
        Ok(client)
    }

    #[must_use]
    pub fn endpoints(&self) -> &BinanceEndpoints {
        &self.endpoints
    }

    #[must_use]
    pub const fn account_type(&self) -> AccountType {
        self.account_type
    }

    #[must_use]
    pub const fn market_kind(&self) -> MarketKind {
        self.endpoints.market_kind
    }

    #[must_use]
    pub fn client_prefix(&self) -> &str {
        &self.client_prefix
    }

    #[must_use]
    pub const fn has_credentials(&self) -> bool {
        self.credentials.is_some()
    }

    /// Execute a strictly READ-ONLY (`GET`) public JSON request against an explicit Binance base URL
    /// (e.g., `https://eapi.binance.com` for Binance Options or `https://fapi.binance.com` for Dated Futures).
    pub async fn public_get_external_base(
        &self,
        base_url: &str,
        path: &str,
        query: &[(&str, String)],
    ) -> ExchangeResult<Value> {
        let base = base_url.trim_end_matches('/');
        let url = format!("{base}{path}");
        let mut transport_retries = 0u8;
        let (status, text) = loop {
            let resp = match self.http.get(&url).query(query).send().await {
                Ok(r) => r,
                Err(err) => {
                    if Self::is_retryable_transport_error(&err) && transport_retries < 1 {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            };
            let status = resp.status().as_u16();
            match resp.text().await {
                Ok(text) => break (status, text),
                Err(err) => {
                    if Self::is_retryable_transport_error(&err) && transport_retries < 1 {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            }
        };
        if status >= 400 {
            let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            return Err(ExchangeError::Api {
                status,
                code: parsed.get("code").and_then(Value::as_i64),
                msg: parsed
                    .get("msg")
                    .and_then(Value::as_str)
                    .unwrap_or(&text)
                    .to_string(),
                path: path.to_string(),
            });
        }
        Ok(serde_json::from_str(&text)?)
    }

    /// Execute a strictly READ-ONLY (`GET`) signed request against an explicit Binance base URL
    /// (`eapi`, `api`, `fapi`, `dapi`, or `papi`). Physically hardcoded to `Method::GET` so
    /// advisory/history modules can NEVER place, modify, or cancel exchange orders.
    pub async fn signed_get_external_base(
        &self,
        base_url: &str,
        path: &str,
        params: Vec<(&str, String)>,
    ) -> ExchangeResult<Value> {
        let creds = self.credentials.as_ref().ok_or_else(|| {
            ExchangeError::InvalidConfig("signed read requires RAM credentials".into())
        })?;
        let base = base_url.trim_end_matches('/');
        let mut time_sync_attempts = 0u8;
        let mut transport_retries = 0u8;
        loop {
            let mut req_params = params.clone();
            let offset = self.time_offset_ms.load(Ordering::Relaxed);
            let ts = Utc::now().timestamp_millis().saturating_add(offset);
            req_params.push(("recvWindow", self.recv_window_ms.to_string()));
            req_params.push(("timestamp", ts.to_string()));

            let query = req_params
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("&");
            let sig = creds.sign(&query);
            let url = format!("{base}{path}?{query}&signature={sig}");

            let resp = match self
                .http
                .get(&url)
                .header("X-MBX-APIKEY", creds.api_key())
                .send()
                .await
            {
                Ok(r) => r,
                Err(err) => {
                    if Self::is_retryable_transport_error(&err) && transport_retries < 1 {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            };
            let status = resp.status().as_u16();
            let text = match resp.text().await {
                Ok(t) => t,
                Err(err) => {
                    if Self::is_retryable_transport_error(&err) && transport_retries < 1 {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            };
            let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let err_code = parsed.get("code").and_then(Value::as_i64);
            if status >= 400 || err_code.is_some_and(|c| c < 0) {
                if err_code == Some(-1021) && time_sync_attempts < 2 {
                    time_sync_attempts += 1;
                    let _ = self
                        .sync_server_time(500 * i64::from(time_sync_attempts))
                        .await;
                    continue;
                }
                return Err(ExchangeError::Api {
                    status,
                    code: err_code,
                    msg: parsed
                        .get("msg")
                        .and_then(Value::as_str)
                        .unwrap_or(&text)
                        .to_string(),
                    path: path.to_string(),
                });
            }
            return Ok(parsed);
        }
    }

    /// Shared unbiased `exchange_ms - local_ms` clock offset handle for WS freshness checks.
    #[must_use]
    pub fn clock_offset_handle(&self) -> Arc<AtomicI64> {
        Arc::clone(&self.clock_offset_ms)
    }

    /// Synchronize unbiased `exchange_server_ms - local_utc_ms` from `/fapi/v1/time` or `/dapi/v1/time`.
    /// Ignores samples with RTT > 5000ms so a stalled network call cannot poison WS freshness.
    pub async fn sync_clock_offset(&self) -> ExchangeResult<i64> {
        let time_path = format!("{}/time", self.endpoints.market_api_prefix);
        let t0 = Utc::now().timestamp_millis();
        let data = self.get_public_json(&time_path, &[]).await?;
        let t1 = Utc::now().timestamp_millis();
        let rtt = t1.saturating_sub(t0);
        if !(0..=5_000).contains(&rtt) {
            return Err(ExchangeError::InvalidConfig(format!(
                "clock sync RTT {rtt}ms out of bounds for {time_path}"
            )));
        }
        let srv = data
            .get("serverTime")
            .and_then(Value::as_i64)
            .ok_or_else(|| {
                ExchangeError::InvalidConfig(format!("missing serverTime in {time_path}"))
            })?;
        let local_mid = t0.saturating_add(rtt / 2);
        let raw_offset = srv.saturating_sub(local_mid);
        self.clock_offset_ms.store(raw_offset, Ordering::Relaxed);
        Ok(raw_offset)
    }

    /// Fetch up to `total` most recent 1m klines by paging backwards with `endTime`
    /// (1500 bars per request). Returned bars are ascending and de-duplicated by open time.
    ///
    /// Used for long-memory warmup (e.g. 30-day rolling-high sizing, slow HTF RSI).
    pub async fn fetch_klines_1m_history(
        &self,
        symbol: &str,
        total: usize,
    ) -> ExchangeResult<Vec<Bar>> {
        let sym = symbol.trim().to_ascii_uppercase();
        let path = format!("{}/klines", self.endpoints.market_api_prefix);
        let mut pages: Vec<Vec<Bar>> = Vec::new();
        let mut collected = 0usize;
        let mut end_time: Option<i64> = None;
        while collected < total {
            let want = (total - collected).clamp(1, 1500);
            let mut query = vec![
                ("symbol", sym.clone()),
                ("interval", "1m".to_string()),
                ("limit", want.to_string()),
            ];
            if let Some(et) = end_time {
                query.push(("endTime", et.to_string()));
            }
            let data = self.get_public_json(&path, &query).await?;
            let page = parse_klines_1m(&data)?;
            let Some(first) = page.first() else { break };
            let first_open = first.open_time_ms;
            collected += page.len();
            let short_page = page.len() < want;
            pages.push(page);
            if short_page {
                break;
            }
            end_time = Some(first_open - 1);
        }
        let mut out: Vec<Bar> = pages.into_iter().rev().flatten().collect();
        out.sort_by_key(|b| b.open_time_ms);
        out.dedup_by_key(|b| b.open_time_ms);
        if out.len() > total {
            out.drain(..out.len() - total);
        }
        Ok(out)
    }

    fn is_retryable_transport_error(err: &reqwest::Error) -> bool {
        err.is_connect() || err.is_request() || err.is_timeout() || err.is_body()
    }

    async fn get_public_json(&self, path: &str, query: &[(&str, String)]) -> ExchangeResult<Value> {
        let url = format!("{}{path}", self.endpoints.market_rest_base);
        let mut transport_retries = 0u8;
        let (status, text) = loop {
            let resp = match self.http.get(&url).query(query).send().await {
                Ok(r) => r,
                Err(err) => {
                    if Self::is_retryable_transport_error(&err) && transport_retries < 1 {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            };
            let status = resp.status().as_u16();
            match resp.text().await {
                Ok(text) => break (status, text),
                Err(err) => {
                    if Self::is_retryable_transport_error(&err) && transport_retries < 1 {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            }
        };
        if status >= 400 {
            let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            return Err(ExchangeError::Api {
                status,
                code: parsed.get("code").and_then(Value::as_i64),
                msg: parsed
                    .get("msg")
                    .and_then(Value::as_str)
                    .unwrap_or(&text)
                    .to_string(),
                path: path.to_string(),
            });
        }
        Ok(serde_json::from_str(&text)?)
    }

    /// Synchronize local clock offset against Binance `/fapi/v1/time` or `/dapi/v1/time`
    /// with `-250ms` safety bias so signed requests never exceed Binance's `+1000ms` future
    /// timestamp ceiling (`-1021`).
    pub async fn sync_server_time(&self, extra_lag_ms: i64) -> ExchangeResult<i64> {
        let time_path = format!("{}/time", self.endpoints.market_api_prefix);
        let t0 = Utc::now().timestamp_millis();
        let data = self.get_public_json(&time_path, &[]).await?;
        let t1 = Utc::now().timestamp_millis();
        let srv = data
            .get("serverTime")
            .and_then(Value::as_i64)
            .ok_or_else(|| {
                ExchangeError::InvalidConfig(format!("missing serverTime in {time_path}"))
            })?;
        let rtt = t1.saturating_sub(t0);
        let local_mid = t0.saturating_add(rtt / 2);
        let raw_offset = srv.saturating_sub(local_mid);
        if (0..=5_000).contains(&rtt) {
            self.clock_offset_ms.store(raw_offset, Ordering::Relaxed);
        }
        let offset = raw_offset - 250 - extra_lag_ms;
        self.time_offset_ms.store(offset, Ordering::Relaxed);
        Ok(offset)
    }

    async fn signed_request(
        &self,
        method: reqwest::Method,
        path: &str,
        params: Vec<(&str, String)>,
    ) -> ExchangeResult<Value> {
        let creds = self.credentials.as_ref().ok_or_else(|| {
            ExchangeError::InvalidConfig("signed endpoint requires RAM credentials".into())
        })?;
        // Only idempotent signed requests (GET / DELETE) may retry once on transient
        // transport/stale-socket resets. POST order submission NEVER retries here.
        let idempotent = matches!(method, reqwest::Method::GET | reqwest::Method::DELETE);
        let mut time_sync_attempts = 0u8;
        let mut transport_retries = 0u8;
        loop {
            let mut req_params = params.clone();
            let offset = self.time_offset_ms.load(Ordering::Relaxed);
            let ts = Utc::now().timestamp_millis().saturating_add(offset);
            req_params.push(("recvWindow", self.recv_window_ms.to_string()));
            req_params.push(("timestamp", ts.to_string()));

            let query = req_params
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("&");
            let sig = creds.sign(&query);
            let url = format!(
                "{}{path}?{query}&signature={sig}",
                self.endpoints.trade_rest_base
            );

            let resp = match self
                .http
                .request(method.clone(), &url)
                .header("X-MBX-APIKEY", creds.api_key())
                .send()
                .await
            {
                Ok(r) => r,
                Err(err) => {
                    if idempotent
                        && Self::is_retryable_transport_error(&err)
                        && transport_retries < 1
                    {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            };
            let status = resp.status().as_u16();
            let text = match resp.text().await {
                Ok(t) => t,
                Err(err) => {
                    if idempotent
                        && Self::is_retryable_transport_error(&err)
                        && transport_retries < 1
                    {
                        transport_retries += 1;
                        tokio::time::sleep(Duration::from_millis(150)).await;
                        continue;
                    }
                    return Err(err.into());
                }
            };
            let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let err_code = parsed.get("code").and_then(Value::as_i64);
            if status >= 400 || err_code.is_some_and(|c| c < 0) {
                if err_code == Some(-1021) && time_sync_attempts < 2 {
                    time_sync_attempts += 1;
                    let _ = self
                        .sync_server_time(500 * i64::from(time_sync_attempts))
                        .await;
                    continue;
                }
                return Err(ExchangeError::Api {
                    status,
                    code: err_code,
                    msg: parsed
                        .get("msg")
                        .and_then(Value::as_str)
                        .unwrap_or(&text)
                        .to_string(),
                    path: path.to_string(),
                });
            }
            return Ok(parsed);
        }
    }

    fn listen_key_path(&self) -> &'static str {
        match self.account_type {
            AccountType::PortfolioMargin | AccountType::PortfolioMarginCoinM => {
                "/papi/v1/listenKey"
            }
            AccountType::Standard | AccountType::Testnet => "/fapi/v1/listenKey",
            AccountType::StandardCoinM => "/dapi/v1/listenKey",
        }
    }

    /// Create a User Data Stream `listenKey` for real-time fill push events.
    pub async fn create_listen_key(&self) -> ExchangeResult<String> {
        let creds = self.credentials.as_ref().ok_or_else(|| {
            ExchangeError::InvalidConfig("listenKey requires RAM credentials".into())
        })?;
        let path = self.listen_key_path();
        let url = format!("{}{path}", self.endpoints.trade_rest_base);
        let resp = self
            .http
            .post(&url)
            .header("X-MBX-APIKEY", creds.api_key())
            .send()
            .await?;
        let status = resp.status().as_u16();
        let text = resp.text().await?;
        if status >= 400 {
            return Err(ExchangeError::Api {
                status,
                code: None,
                msg: text,
                path: path.to_string(),
            });
        }
        let parsed: Value = serde_json::from_str(&text)?;
        parsed
            .get("listenKey")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .ok_or_else(|| ExchangeError::WebSocket("missing listenKey in response".into()))
    }

    /// Keepalive an active User Data Stream `listenKey` (Binance recommends every ~30 minutes).
    pub async fn keepalive_listen_key(&self) -> ExchangeResult<()> {
        let creds = self.credentials.as_ref().ok_or_else(|| {
            ExchangeError::InvalidConfig("listenKey keepalive requires RAM credentials".into())
        })?;
        let path = self.listen_key_path();
        let url = format!("{}{path}", self.endpoints.trade_rest_base);
        let resp = self
            .http
            .put(&url)
            .header("X-MBX-APIKEY", creds.api_key())
            .send()
            .await?;
        let status = resp.status().as_u16();
        if status >= 400 {
            let text = resp.text().await.unwrap_or_default();
            return Err(ExchangeError::Api {
                status,
                code: None,
                msg: text,
                path: path.to_string(),
            });
        }
        Ok(())
    }

    /// Fetch public L2 order book depth snapshot (`GET /fapi/v1/depth` or `GET /dapi/v1/depth`)
    /// together with its `lastUpdateId` sequence cursor.
    pub async fn fetch_order_book_depth_with_id(
        &self,
        symbol: &str,
        limit: usize,
    ) -> ExchangeResult<(OrderBookSnapshot, i64)> {
        let sym = symbol.trim().to_ascii_uppercase();
        let valid_limit = match limit {
            0..=5 => 5,
            6..=10 => 10,
            11..=20 => 20,
            21..=50 => 50,
            51..=100 => 100,
            101..=500 => 500,
            _ => 1000,
        };
        let depth_path = format!("{}/depth", self.endpoints.market_api_prefix);
        let data = self
            .get_public_json(
                &depth_path,
                &[("symbol", sym.clone()), ("limit", valid_limit.to_string())],
            )
            .await?;
        let last_update_id = data
            .get("lastUpdateId")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let parse_levels = |key: &str| -> Vec<OrderBookLevel> {
            data.get(key)
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(|row| {
                            let arr = row.as_array()?;
                            let price = arr.first()?.as_str()?.parse::<f64>().ok()?;
                            let qty = arr.get(1)?.as_str()?.parse::<f64>().ok()?;
                            if price > 0.0 && qty > 0.0 {
                                Some(OrderBookLevel { price, qty })
                            } else {
                                None
                            }
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut bids = parse_levels("bids");
        let mut asks = parse_levels("asks");
        bids.sort_by(|x, y| y.price.total_cmp(&x.price));
        asks.sort_by(|x, y| x.price.total_cmp(&y.price));
        Ok((
            OrderBookSnapshot {
                symbol: sym,
                event_time_ms: data
                    .get("E")
                    .or_else(|| data.get("T"))
                    .and_then(Value::as_i64)
                    .unwrap_or_else(|| Utc::now().timestamp_millis()),
                bids,
                asks,
            },
            last_update_id,
        ))
    }

    /// Fetch public L2 order book depth snapshot (`GET /fapi/v1/depth` or `GET /dapi/v1/depth`).
    pub async fn fetch_order_book_depth(
        &self,
        symbol: &str,
        limit: usize,
    ) -> ExchangeResult<OrderBookSnapshot> {
        self.fetch_order_book_depth_with_id(symbol, limit)
            .await
            .map(|(snap, _)| snap)
    }

    /// Query signed position risk for `symbol`.
    ///
    /// Note: COIN-M `/papi/v1/cm/positionRisk` and `/dapi/v1/positionRisk` filter by `pair`
    /// (e.g., `SOLUSD`), not `symbol`, and then select the matching `SOLUSD_PERP` entry.
    pub async fn fetch_position_risk(&self, symbol: &str) -> ExchangeResult<Option<PositionRisk>> {
        let sym = symbol.trim().to_ascii_uppercase();
        let (path, params) = match self.account_type {
            AccountType::PortfolioMargin => (
                "/papi/v1/um/positionRisk".to_string(),
                vec![("symbol", sym.clone())],
            ),
            AccountType::PortfolioMarginCoinM => (
                "/papi/v1/cm/positionRisk".to_string(),
                vec![("pair", coinm_pair_from_symbol(&sym))],
            ),
            AccountType::Standard | AccountType::Testnet => (
                "/fapi/v2/positionRisk".to_string(),
                vec![("symbol", sym.clone())],
            ),
            AccountType::StandardCoinM => (
                "/dapi/v1/positionRisk".to_string(),
                vec![("pair", coinm_pair_from_symbol(&sym))],
            ),
        };
        let data = self
            .signed_request(reqwest::Method::GET, &path, params)
            .await?;
        Ok(parse_position_risk(&data, &sym))
    }

    /// Close an active User Data Stream `listenKey` on graceful shutdown / logout.
    pub async fn close_listen_key(&self) -> ExchangeResult<()> {
        let creds = self.credentials.as_ref().ok_or_else(|| {
            ExchangeError::InvalidConfig("listenKey close requires RAM credentials".into())
        })?;
        let path = self.listen_key_path();
        let url = format!("{}{path}", self.endpoints.trade_rest_base);
        let _ = self
            .http
            .delete(&url)
            .header("X-MBX-APIKEY", creds.api_key())
            .send()
            .await;
        Ok(())
    }
}

#[async_trait]
impl ExchangeVenue for BinanceClient {
    async fn fetch_symbol_filters(&self, symbol: &str) -> ExchangeResult<SymbolFilters> {
        let sym = symbol.trim().to_ascii_uppercase();
        let path = format!("{}/exchangeInfo", self.endpoints.market_api_prefix);
        let data = self.get_public_json(&path, &[]).await?;
        parse_symbol_filters_from_exchange_info(&data, &sym, self.endpoints.market_kind)
    }

    async fn fetch_klines_1m(&self, symbol: &str, limit: usize) -> ExchangeResult<Vec<Bar>> {
        let sym = symbol.trim().to_ascii_uppercase();
        let clamped = limit.clamp(1, 1500);
        let path = format!("{}/klines", self.endpoints.market_api_prefix);
        let data = self
            .get_public_json(
                &path,
                &[
                    ("symbol", sym),
                    ("interval", "1m".into()),
                    ("limit", clamped.to_string()),
                ],
            )
            .await?;
        parse_klines_1m(&data)
    }

    async fn fetch_book_ticker(&self, symbol: &str) -> ExchangeResult<BookTicker> {
        let sym = symbol.trim().to_ascii_uppercase();
        let path = format!("{}/ticker/bookTicker", self.endpoints.market_api_prefix);
        let data = self
            .get_public_json(&path, &[("symbol", sym.clone())])
            .await?;
        parse_book_ticker(&data, &sym)
    }

    async fn fetch_mark_price(&self, symbol: &str) -> ExchangeResult<Decimal> {
        let sym = symbol.trim().to_ascii_uppercase();
        let path = format!("{}/premiumIndex", self.endpoints.market_api_prefix);
        let data = self
            .get_public_json(&path, &[("symbol", sym.clone())])
            .await?;
        parse_mark_price(&data, &sym)
    }

    async fn fetch_account_summary(&self, symbol: &str) -> ExchangeResult<AccountSummary> {
        let sym = symbol.trim().to_ascii_uppercase();
        match self.account_type {
            AccountType::PortfolioMargin => {
                let acct = self
                    .signed_request(reqwest::Method::GET, "/papi/v1/account", vec![])
                    .await?;
                let um = self
                    .signed_request(reqwest::Method::GET, "/papi/v1/um/account", vec![])
                    .await?;
                let (pos_qty, unr_pnl) = extract_symbol_position(&um, &sym);
                Ok(AccountSummary {
                    account_type: self.account_type.as_str().into(),
                    equity_usd: parse_dec(acct.get("accountEquity"), "0"),
                    wallet_balance_usd: parse_dec(acct.get("actualEquity"), "0"),
                    available_balance_usd: parse_dec(acct.get("virtualMaxWithdrawAmount"), "0"),
                    uni_mmr: parse_dec(acct.get("uniMMR"), "0"),
                    position_qty: pos_qty,
                    unrealized_pnl_usd: unr_pnl,
                })
            }
            AccountType::PortfolioMarginCoinM => {
                let acct = self
                    .signed_request(reqwest::Method::GET, "/papi/v1/account", vec![])
                    .await?;
                let risk = self.fetch_position_risk(&sym).await?;
                let (pos_qty, unr_pnl_usd) = match risk {
                    Some(pos) => {
                        let usd_pnl = if pos.unrealized_profit == Decimal::ZERO {
                            Decimal::ZERO
                        } else if pos.mark_price > Decimal::ZERO {
                            pos.unrealized_profit * pos.mark_price
                        } else {
                            let live_mark = self.fetch_mark_price(&sym).await?;
                            if live_mark <= Decimal::ZERO {
                                return Err(ExchangeError::InvalidConfig(format!(
                                    "COIN-M mark price unavailable (<= 0) for {sym}; refusing to treat coin PnL as USD"
                                )));
                            }
                            pos.unrealized_profit * live_mark
                        };
                        (pos.position_amt, usd_pnl)
                    }
                    None => (Decimal::ZERO, Decimal::ZERO),
                };
                Ok(AccountSummary {
                    account_type: self.account_type.as_str().into(),
                    equity_usd: parse_dec(acct.get("accountEquity"), "0"),
                    wallet_balance_usd: parse_dec(acct.get("actualEquity"), "0"),
                    available_balance_usd: parse_dec(acct.get("virtualMaxWithdrawAmount"), "0"),
                    uni_mmr: parse_dec(acct.get("uniMMR"), "0"),
                    position_qty: pos_qty,
                    unrealized_pnl_usd: unr_pnl_usd,
                })
            }
            AccountType::Standard | AccountType::Testnet => {
                let acct = self
                    .signed_request(reqwest::Method::GET, "/fapi/v2/account", vec![])
                    .await?;
                let (pos_qty, unr_pnl) = extract_symbol_position(&acct, &sym);
                Ok(AccountSummary {
                    account_type: self.account_type.as_str().into(),
                    equity_usd: parse_dec(acct.get("totalMarginBalance"), "0"),
                    wallet_balance_usd: parse_dec(acct.get("totalWalletBalance"), "0"),
                    available_balance_usd: parse_dec(acct.get("availableBalance"), "0"),
                    uni_mmr: Decimal::ZERO,
                    position_qty: pos_qty,
                    unrealized_pnl_usd: unr_pnl,
                })
            }
            AccountType::StandardCoinM => {
                let acct = self
                    .signed_request(reqwest::Method::GET, "/dapi/v1/account", vec![])
                    .await?;
                let risk = self.fetch_position_risk(&sym).await?;
                let base_asset = coinm_margin_asset_from_symbol(&sym);
                let (margin_coin, wallet_coin, avail_coin) =
                    extract_coinm_asset_balances(&acct, &base_asset);
                let (pos_qty, mark_px, unr_coin) = match risk {
                    Some(pos) => (pos.position_amt, pos.mark_price, pos.unrealized_profit),
                    None => {
                        let (q, u) = extract_symbol_position(&acct, &sym);
                        (q, Decimal::ZERO, u)
                    }
                };
                let scale = if mark_px > Decimal::ZERO {
                    mark_px
                } else {
                    let live_mark = self.fetch_mark_price(&sym).await?;
                    if live_mark <= Decimal::ZERO {
                        return Err(ExchangeError::InvalidConfig(format!(
                            "StandardCoinM mark price unavailable (<= 0) for {sym}; refusing to report base coin as USD"
                        )));
                    }
                    live_mark
                };
                Ok(AccountSummary {
                    account_type: self.account_type.as_str().into(),
                    equity_usd: margin_coin * scale,
                    wallet_balance_usd: wallet_coin * scale,
                    available_balance_usd: avail_coin * scale,
                    uni_mmr: Decimal::ZERO,
                    position_qty: pos_qty,
                    unrealized_pnl_usd: unr_coin * scale,
                })
            }
        }
    }

    async fn fetch_portfolio_risk(&self) -> ExchangeResult<PortfolioRiskSnapshot> {
        self.fetch_pm_risk_snapshot().await
    }

    async fn fetch_owned_open_orders(&self, symbol: &str) -> ExchangeResult<Vec<ExchangeOrder>> {
        let sym = symbol.trim().to_ascii_uppercase();
        let path = format!("{}/openOrders", self.endpoints.order_prefix_path);
        let data = self
            .signed_request(reqwest::Method::GET, &path, vec![("symbol", sym)])
            .await?;
        let arr = data.as_array().ok_or_else(|| {
            ExchangeError::InvalidConfig("openOrders did not return an order list".into())
        })?;
        let mut owned = Vec::new();
        for o in arr {
            let order = parse_exchange_order(o, None);
            if order.symbol.trim().is_empty() || order.client_order_id.trim().is_empty() {
                return Err(ExchangeError::InvalidConfig(
                    "openOrders missing order identity".into(),
                ));
            }
            if !order.symbol.eq_ignore_ascii_case(symbol.trim())
                || !crate::owns_client_order_id(&self.client_prefix, &order.client_order_id)
            {
                continue;
            }
            owned.push(order);
        }
        Ok(owned)
    }

    async fn fetch_order_by_client_id(
        &self,
        symbol: &str,
        client_order_id: &str,
        order_id: Option<&str>,
    ) -> ExchangeResult<Option<ExchangeOrder>> {
        if !crate::owns_client_order_id(&self.client_prefix, client_order_id) {
            return Err(ExchangeError::PrefixOwnershipViolation {
                cid: client_order_id.to_string(),
                prefix: self.client_prefix.clone(),
            });
        }
        let sym = symbol.trim().to_ascii_uppercase();
        let path = format!("{}/order", self.endpoints.order_prefix_path);
        let resp = match self
            .signed_request(
                reqwest::Method::GET,
                &path,
                vec![
                    ("symbol", sym.clone()),
                    ("origClientOrderId", client_order_id.to_string()),
                ],
            )
            .await
        {
            Ok(v) => v,
            Err(ExchangeError::Api {
                code: Some(-2013 | -2011),
                ..
            }) => {
                let Some(oid) = order_id.map(str::trim).filter(|s| !s.is_empty()) else {
                    return Ok(None);
                };
                match self
                    .signed_request(
                        reqwest::Method::GET,
                        &path,
                        vec![("symbol", sym), ("orderId", oid.to_string())],
                    )
                    .await
                {
                    Ok(v) => v,
                    Err(ExchangeError::Api {
                        code: Some(-2013 | -2011),
                        ..
                    }) => return Ok(None),
                    Err(e) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        };
        // A numeric-id fallback must also prove the client ID. Never synthesize
        // ownership from the requested ID when the response omits it.
        let order = parse_exchange_order(&resp, None);
        if !order.symbol.eq_ignore_ascii_case(symbol.trim())
            || order.client_order_id != client_order_id
            || order_id.is_some_and(|id| !id.is_empty() && id != order.order_id)
        {
            return Err(ExchangeError::InvalidConfig(
                "Order lookup returned a different symbol or order identity".into(),
            ));
        }
        Ok(Some(order))
    }

    async fn fetch_user_trades(
        &self,
        symbol: &str,
        limit: usize,
    ) -> ExchangeResult<Vec<UserTrade>> {
        let sym = symbol.trim().to_ascii_uppercase();
        let clamped = limit.clamp(1, 1000);
        let path = format!("{}/userTrades", self.endpoints.order_prefix_path);
        let data = self
            .signed_request(
                reqwest::Method::GET,
                &path,
                vec![("symbol", sym), ("limit", clamped.to_string())],
            )
            .await?;
        Ok(parse_user_trades(&data, self.endpoints.market_kind))
    }

    /// Submit an order that has ALREADY passed `risk_gate::RiskGate` (compile-time sealed `ApprovedOrder`).
    async fn submit_order(&self, approved: ApprovedOrder) -> ExchangeResult<OrderReceipt> {
        let ord = approved.order();
        if !crate::owns_client_order_id(&self.client_prefix, &ord.client_order_id) {
            return Err(ExchangeError::PrefixOwnershipViolation {
                cid: ord.client_order_id.clone(),
                prefix: self.client_prefix.clone(),
            });
        }
        let path = format!("{}/order", self.endpoints.order_prefix_path);
        let side = match ord.side {
            OrderSide::Buy => "BUY",
            OrderSide::Sell => "SELL",
        };
        let tif = match ord.time_in_force {
            TimeInForce::Gtx => "GTX",
            TimeInForce::Gtc => "GTC",
            TimeInForce::Ioc => "IOC",
        };
        let mut params = vec![
            ("symbol", ord.symbol.clone()),
            ("side", side.into()),
            ("type", "LIMIT".into()),
            ("timeInForce", tif.into()),
            ("quantity", ord.qty.normalize().to_string()),
            ("price", ord.price.normalize().to_string()),
            ("newClientOrderId", ord.client_order_id.clone()),
            ("newOrderRespType", "RESULT".into()),
        ];
        if ord.reduce_only {
            params.push(("reduceOnly", "true".into()));
        }
        let resp = self
            .signed_request(reqwest::Method::POST, &path, params)
            .await?;
        Ok(OrderReceipt {
            order_id: value_id_string(resp.get("orderId")),
            client_order_id: resp
                .get("clientOrderId")
                .and_then(Value::as_str)
                .unwrap_or(&ord.client_order_id)
                .to_string(),
            status: resp
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("NEW")
                .to_string(),
            price: parse_dec(resp.get("price"), "0"),
            orig_qty: parse_dec(resp.get("origQty"), "0"),
            executed_qty: parse_dec(resp.get("executedQty"), "0"),
        })
    }

    /// Single-order cancellation strictly verifying `MANAGED_ONLY` prefix ownership.
    async fn cancel_owned_order(
        &self,
        symbol: &str,
        client_order_id: &str,
    ) -> ExchangeResult<OrderReceipt> {
        if !crate::owns_client_order_id(&self.client_prefix, client_order_id) {
            return Err(ExchangeError::PrefixOwnershipViolation {
                cid: client_order_id.to_string(),
                prefix: self.client_prefix.clone(),
            });
        }
        let path = format!("{}/order", self.endpoints.order_prefix_path);
        let resp = self
            .signed_request(
                reqwest::Method::DELETE,
                &path,
                vec![
                    ("symbol", symbol.trim().to_ascii_uppercase()),
                    ("origClientOrderId", client_order_id.to_string()),
                ],
            )
            .await?;
        Ok(OrderReceipt {
            order_id: value_id_string(resp.get("orderId")),
            client_order_id: resp
                .get("clientOrderId")
                .and_then(Value::as_str)
                .unwrap_or(client_order_id)
                .to_string(),
            status: resp
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("CANCELED")
                .to_string(),
            price: parse_dec(resp.get("price"), "0"),
            orig_qty: parse_dec(resp.get("origQty"), "0"),
            executed_qty: parse_dec(resp.get("executedQty"), "0"),
        })
    }
}

/// Derive COIN-M `pair` (e.g., `"SOLUSD"`) from a contract symbol (e.g., `"SOLUSD_PERP"`).
#[must_use]
pub fn coinm_pair_from_symbol(symbol: &str) -> String {
    let upper = symbol.trim().to_ascii_uppercase();
    upper.split('_').next().unwrap_or(&upper).to_string()
}

fn coinm_margin_asset_from_symbol(symbol: &str) -> String {
    let pair = coinm_pair_from_symbol(symbol);
    pair.strip_suffix("USD").unwrap_or(&pair).to_string()
}

/// Parse `SymbolFilters` from a Binance `/fapi/v1/exchangeInfo` or `/dapi/v1/exchangeInfo` JSON payload.
///
/// For COIN-M (`MarketKind::CoinM`), reads `contractSize` (e.g. `10` for `SOLUSD_PERP`) and handles
/// absence of `MIN_NOTIONAL` filter cleanly by setting `min_notional = min_qty * contract_size`.
pub fn parse_symbol_filters_from_exchange_info(
    data: &Value,
    symbol: &str,
    market_kind: MarketKind,
) -> ExchangeResult<SymbolFilters> {
    let sym = symbol.trim().to_ascii_uppercase();
    let symbols = data
        .get("symbols")
        .and_then(Value::as_array)
        .ok_or_else(|| ExchangeError::InvalidConfig("exchangeInfo missing symbols".into()))?;
    let info = symbols
        .iter()
        .find(|s| s.get("symbol").and_then(Value::as_str) == Some(sym.as_str()))
        .ok_or_else(|| ExchangeError::InvalidConfig(format!("symbol {sym} not found")))?;

    let is_coinm = market_kind.is_coin_m();
    let mut tick_size = Decimal::new(1, 2);
    let mut step_size = if is_coinm {
        Decimal::ONE
    } else {
        Decimal::new(1, 3)
    };
    let mut min_qty = if is_coinm {
        Decimal::ONE
    } else {
        Decimal::new(1, 3)
    };
    let mut min_notional: Option<Decimal> = None;
    let mut pct_up = Decimal::new(105, 2);
    let mut pct_down = Decimal::new(95, 2);

    if let Some(filters) = info.get("filters").and_then(Value::as_array) {
        for f in filters {
            match f.get("filterType").and_then(Value::as_str) {
                Some("PRICE_FILTER") => tick_size = parse_dec(f.get("tickSize"), "0.01"),
                Some("LOT_SIZE") => {
                    let fallback = if is_coinm { "1" } else { "0.001" };
                    step_size = parse_dec(f.get("stepSize"), fallback);
                    min_qty = parse_dec(f.get("minQty"), fallback);
                }
                Some("MIN_NOTIONAL") => {
                    min_notional = Some(parse_dec(f.get("notional"), "5"));
                }
                Some("PERCENT_PRICE") => {
                    pct_up = parse_dec(f.get("multiplierUp"), "1.05");
                    pct_down = parse_dec(f.get("multiplierDown"), "0.95");
                }
                _ => {}
            }
        }
    }

    let (product_type, resolved_min_notional, default_quote) = if is_coinm {
        let contract_size = info
            .get("contractSize")
            .map(|v| parse_dec(Some(v), "0"))
            .unwrap_or(Decimal::ZERO);
        if contract_size <= Decimal::ZERO {
            return Err(ExchangeError::InvalidConfig(format!(
                "COIN-M exchangeInfo for {sym} missing positive contractSize"
            )));
        }
        let mn = min_notional.unwrap_or(min_qty * contract_size);
        (
            ProductType::CoinM {
                contract_size_usd: contract_size,
            },
            mn,
            "USD",
        )
    } else {
        (
            ProductType::UsdM,
            min_notional.unwrap_or(Decimal::from(5)),
            "USDC",
        )
    };

    let quote_asset = info
        .get("quoteAsset")
        .and_then(Value::as_str)
        .unwrap_or(default_quote)
        .to_string();

    let filters = SymbolFilters {
        symbol: sym,
        tick_size,
        step_size,
        min_qty,
        min_notional: resolved_min_notional,
        pct_up,
        pct_down,
        quote_asset,
        product_type,
    };
    filters
        .validate()
        .map_err(|e| ExchangeError::InvalidConfig(format!("invalid symbol filters: {e}")))?;
    Ok(filters)
}

/// Parse 1m klines array from `/fapi/v1/klines` or `/dapi/v1/klines`.
pub fn parse_klines_1m(data: &Value) -> ExchangeResult<Vec<Bar>> {
    let arr = data
        .as_array()
        .ok_or_else(|| ExchangeError::InvalidConfig("klines response not an array".into()))?;
    let mut bars = Vec::with_capacity(arr.len());
    for row in arr {
        if let Some(cols) = row.as_array() {
            if cols.len() >= 7 {
                bars.push(Bar {
                    open_time_ms: cols[0].as_i64().unwrap_or(0),
                    open: parse_f64(cols.get(1)),
                    high: parse_f64(cols.get(2)),
                    low: parse_f64(cols.get(3)),
                    close: parse_f64(cols.get(4)),
                    volume: parse_f64(cols.get(5)),
                    close_time_ms: cols[6].as_i64().unwrap_or(0),
                });
            }
        }
    }
    Ok(bars)
}

fn select_symbol_entry<'a>(data: &'a Value, symbol: &str) -> Option<&'a Value> {
    if let Some(arr) = data.as_array() {
        arr.iter()
            .find(|item| {
                item.get("symbol")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.eq_ignore_ascii_case(symbol))
            })
            .or_else(|| if arr.len() == 1 { arr.first() } else { None })
    } else if data.is_object() {
        Some(data)
    } else {
        None
    }
}

/// Parse bookTicker JSON from `/fapi/v1/ticker/bookTicker` (object) or `/dapi/v1/ticker/bookTicker` (array).
pub fn parse_book_ticker(data: &Value, symbol: &str) -> ExchangeResult<BookTicker> {
    let sym = symbol.trim().to_ascii_uppercase();
    let entry = select_symbol_entry(data, &sym).ok_or_else(|| {
        ExchangeError::InvalidConfig(format!("bookTicker payload missing entry for {sym}"))
    })?;
    Ok(BookTicker {
        symbol: entry
            .get("symbol")
            .and_then(Value::as_str)
            .unwrap_or(&sym)
            .to_ascii_uppercase(),
        bid: parse_dec(entry.get("bidPrice"), "0"),
        ask: parse_dec(entry.get("askPrice"), "0"),
        event_time_ms: entry
            .get("time")
            .and_then(Value::as_i64)
            .unwrap_or_else(|| Utc::now().timestamp_millis()),
    })
}

/// Parse markPrice from `/fapi/v1/premiumIndex` (object) or `/dapi/v1/premiumIndex` (array).
pub fn parse_mark_price(data: &Value, symbol: &str) -> ExchangeResult<Decimal> {
    let sym = symbol.trim().to_ascii_uppercase();
    let entry = select_symbol_entry(data, &sym).ok_or_else(|| {
        ExchangeError::InvalidConfig(format!("premiumIndex payload missing entry for {sym}"))
    })?;
    Ok(parse_dec(entry.get("markPrice"), "0"))
}

/// Parse position risk from either a JSON array (`/papi/v1/cm/positionRisk`, `/dapi/v1/positionRisk`)
/// or an account object with `"positions": [...]`. Handles both `unRealizedProfit` and `unrealizedProfit`.
#[must_use]
pub fn parse_position_risk(data: &Value, symbol: &str) -> Option<PositionRisk> {
    let sym = symbol.trim().to_ascii_uppercase();
    let list = data
        .as_array()
        .or_else(|| data.get("positions").and_then(Value::as_array))?;
    let mut first_match: Option<&Value> = None;
    let mut best_match: Option<&Value> = None;
    for pos in list {
        let Some(pos_sym) = pos.get("symbol").and_then(Value::as_str) else {
            continue;
        };
        if !pos_sym.eq_ignore_ascii_case(&sym) {
            continue;
        }
        if first_match.is_none() {
            first_match = Some(pos);
        }
        let side = pos
            .get("positionSide")
            .and_then(Value::as_str)
            .unwrap_or("BOTH");
        let amt = parse_dec(pos.get("positionAmt"), "0");
        if side.eq_ignore_ascii_case("BOTH") || !amt.is_zero() {
            best_match = Some(pos);
            if !amt.is_zero() {
                break;
            }
        }
    }
    let pos = best_match.or(first_match)?;
    let unr = pos
        .get("unRealizedProfit")
        .or_else(|| pos.get("unrealizedProfit"));
    Some(PositionRisk {
        symbol: pos
            .get("symbol")
            .and_then(Value::as_str)
            .unwrap_or(&sym)
            .to_ascii_uppercase(),
        pair: pos
            .get("pair")
            .and_then(Value::as_str)
            .map(str::to_ascii_uppercase)
            .unwrap_or_else(|| coinm_pair_from_symbol(&sym)),
        position_amt: parse_dec(pos.get("positionAmt"), "0"),
        entry_price: parse_dec(pos.get("entryPrice"), "0"),
        mark_price: parse_dec(pos.get("markPrice"), "0"),
        unrealized_profit: parse_dec(unr, "0"),
        leverage: parse_dec(pos.get("leverage"), "0"),
        position_side: pos
            .get("positionSide")
            .and_then(Value::as_str)
            .unwrap_or("BOTH")
            .to_string(),
    })
}

/// Parse an order JSON object returned by `/papi/v1/um/order`, `/papi/v1/cm/order`,
/// `/papi/v1/cm/openOrders`, `/fapi/v1/order`, or `/dapi/v1/order`.
#[must_use]
pub fn parse_exchange_order(v: &Value, fallback_cid: Option<&str>) -> ExchangeOrder {
    ExchangeOrder {
        order_id: value_id_string(v.get("orderId")),
        client_order_id: v
            .get("clientOrderId")
            .and_then(Value::as_str)
            .or(fallback_cid)
            .unwrap_or("")
            .to_string(),
        symbol: v
            .get("symbol")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        side: v
            .get("side")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        status: v
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        price: parse_dec(v.get("price"), "0"),
        orig_qty: parse_dec(v.get("origQty"), "0"),
        executed_qty: parse_dec(v.get("executedQty"), "0"),
        avg_price: parse_dec(v.get("avgPrice"), "0"),
        reduce_only: v
            .get("reduceOnly")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

/// Parse user trades from USD-M (`quoteQty`) or COIN-M (`baseQty`, deriving USD quote turnover
/// as `baseQty * price` without multiplying contract count by spot price).
#[must_use]
pub fn parse_user_trades(data: &Value, market_kind: MarketKind) -> Vec<UserTrade> {
    let arr = data.as_array().cloned().unwrap_or_default();
    let mut trades = Vec::with_capacity(arr.len());
    for t in arr {
        let qty = parse_dec(t.get("qty"), "0");
        let price = parse_dec(t.get("price"), "0");
        let quote = parse_dec(t.get("quoteQty"), "0");
        let base_qty = t.get("baseQty").map(|v| parse_dec(Some(v), "0"));
        let quote_qty = if quote > Decimal::ZERO {
            quote
        } else if let Some(base) = base_qty {
            if base > Decimal::ZERO && price > Decimal::ZERO {
                base * price
            } else {
                Decimal::ZERO
            }
        } else if !market_kind.is_coin_m() {
            qty * price
        } else {
            Decimal::ZERO
        };
        trades.push(UserTrade {
            trade_id: value_id_string(t.get("id")),
            order_id: value_id_string(t.get("orderId")),
            symbol: t
                .get("symbol")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            side: t
                .get("side")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            qty,
            price,
            quote_qty,
            base_qty,
            commission: parse_dec(t.get("commission"), "0"),
            realized_pnl: parse_dec(t.get("realizedPnl"), "0"),
            is_maker: t.get("maker").and_then(Value::as_bool).unwrap_or(true),
            time_ms: t.get("time").and_then(Value::as_i64).unwrap_or(0),
        });
    }
    trades
}

fn value_id_string(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn extract_symbol_position(acct: &Value, symbol: &str) -> (Decimal, Decimal) {
    if let Some(pos) = parse_position_risk(acct, symbol) {
        return (pos.position_amt, pos.unrealized_profit);
    }
    (Decimal::ZERO, Decimal::ZERO)
}

fn extract_coinm_asset_balances(acct: &Value, asset: &str) -> (Decimal, Decimal, Decimal) {
    if let Some(assets) = acct.get("assets").and_then(Value::as_array) {
        for a in assets {
            if a.get("asset")
                .and_then(Value::as_str)
                .is_some_and(|s| s.eq_ignore_ascii_case(asset))
            {
                return (
                    parse_dec(a.get("marginBalance"), "0"),
                    parse_dec(a.get("walletBalance"), "0"),
                    parse_dec(a.get("availableBalance"), "0"),
                );
            }
        }
    }
    (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO)
}
