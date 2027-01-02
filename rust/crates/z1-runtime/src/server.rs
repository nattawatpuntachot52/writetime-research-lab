use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{SecondsFormat, Utc};
use exchange_binance::options_board::{
    fetch_binance_option_board, fetch_dated_quarterly_futures, fetch_open_option_positions,
    fetch_unified_trade_history, format_transisquant_canonical_csv,
    normalize_symbol_for_transisquant, BinanceOptionBoardSnapshot, CanonicalTradeHistoryRow,
    HeldOptionsSummary, OptionsBoardEndpoints, UnifiedTradeHistoryQuery,
};
use exchange_binance::{
    spawn_diff_depth_accumulator, spawn_shared_user_data_stream, AccountSummary, AccountType,
    BinanceClient, BinanceEndpoints, ExchangeOrder, ExchangeVenue, MarketKind, OrderBookLevel,
    OrderBookSnapshot, UserWsDemuxer, UserWsEvent, ZeroizedCredentials,
};
use ledger_store::{LedgerStore, LotStatus};
use rand::RngCore;
use risk_gate::KillSwitchState;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use subtle::ConstantTimeEq;
use tokio::sync::mpsc;
use tracing::warn;
use trading_core::{ProductType, TpMode};

use crate::config::{
    quantize_size_multiplier, valid_size_multiplier, ExecutionMode, StrategyModel,
};
use crate::dispatcher::{
    cancel_all_owned_with_venue, cancel_open_buys_on_stop_with_venue, handle_live_user_ws_event,
    reconcile_with_venue, StopCancelReport,
};
use crate::engine::{validate_o12_loss_cap, Z1RuntimeEngine};
use crate::master_portfolio::{BinancePmHealth, CashflowKind, PortfolioRegistry, TransferEndpoint};
use crate::options_advisor::{
    aggregate_eth_bot_inventory, evaluate_inventory_option_advice, ClosePaperPositionInput,
    ManualPaperOrderInput, OptionsAdvisorStore, PaperConfigUpdateInput, ResetPaperPortfolioInput,
    WritePaperDiaryInput,
};

const WARROOM_HTML_TEMPLATE: &str = include_str!("../assets/warroom_ui.html");
const CSRF_PLACEHOLDER: &str = "__Z1_CSRF_TOKEN__";
const MAX_BODY_BYTES: usize = 64 * 1024;

struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

fn product_type_label(pt: ProductType) -> &'static str {
    match pt {
        ProductType::UsdM => "USD_M",
        ProductType::CoinM { .. } => "COIN_M",
    }
}

fn product_display_label(pt: ProductType) -> &'static str {
    match pt {
        ProductType::UsdM => "USD-M",
        ProductType::CoinM { .. } => "COIN-M",
    }
}

fn market_kind_label(mk: MarketKind) -> &'static str {
    match mk {
        MarketKind::UsdM => "USD_M",
        MarketKind::CoinM => "COIN_M",
    }
}

fn default_model_label(signal_spec: &str) -> String {
    let tag = LedgerStore::model_tag(signal_spec);
    if tag == "B428" {
        "B-428".into()
    } else {
        StrategyModel::parse(&tag).map_or(tag, |m| m.label().to_string())
    }
}

/// Live model label (switchable engines report the currently active model).
fn live_model_label(static_label: &str, eng: &Z1RuntimeEngine) -> String {
    eng.active_model()
        .map_or_else(|| static_label.to_string(), |m| m.label().to_string())
}

/// Live slot label (switchable engines embed the currently active model).
fn live_slot_label(static_label: &str, eng: &Z1RuntimeEngine) -> String {
    if let Some(n) = eng.config.eth_bot_number().filter(|n| *n > 1) {
        let label = if eng.is_configured() {
            live_model_label(static_label, eng)
        } else {
            "ว่าง".into()
        };
        return format!("ETH {n:02} · {label} · USD-M");
    }
    eng.active_model().map_or_else(
        || static_label.to_string(),
        |m| format!("{} \u{b7} {} \u{b7} USD-M", eng.config.symbol, m.label()),
    )
}

fn model_options_json(eng: &Z1RuntimeEngine) -> Value {
    Value::Array(
        eng.available_models()
            .into_iter()
            .map(|m| json!({"id": m.tag(), "label": m.label(), "signal_spec": m.signal_spec()}))
            .collect(),
    )
}

fn default_engine_id(symbol: &str, pt: ProductType) -> String {
    if symbol.eq_ignore_ascii_case("ETHUSDC") && !pt.is_coin_m() {
        "eth_z1".into()
    } else if symbol.eq_ignore_ascii_case("SOLUSD_PERP") && pt.is_coin_m() {
        "sol_b428".into()
    } else {
        symbol.to_ascii_lowercase()
    }
}

struct DeepBookCache {
    fetched_at: Instant,
    snapshot: OrderBookSnapshot,
}

const DEEP_BOOK_CACHE_TTL: Duration = Duration::from_millis(2500);

/// Isolated runtime slot for one strategy engine inside the multi-engine War Room server.
///
/// Each slot maintains its own `Z1RuntimeEngine`, SQLite WAL `LedgerStore`, signed UM/CM
/// `BinanceClient`, and cached account/order snapshots while optionally sharing ONE unified
/// Binance Portfolio Margin `listenKey` User Data Stream via `UserWsDemuxer`.
pub struct EngineSlot {
    pub engine_id: String,
    pub label: String,
    pub model_label: String,
    pub market_kind: MarketKind,
    pub account_type: Mutex<AccountType>,
    pub engine: Arc<Mutex<Z1RuntimeEngine>>,
    pub signed_client: Mutex<Option<Arc<BinanceClient>>>,
    pub cached_account: Mutex<Option<AccountSummary>>,
    pub cached_open_orders: Mutex<Vec<ExchangeOrder>>,
    custom_endpoints: Mutex<Option<BinanceEndpoints>>,
    public_depth_client: Mutex<Option<Arc<BinanceClient>>>,
    deep_book_cache: tokio::sync::Mutex<Option<DeepBookCache>>,
    accumulated_book: Arc<Mutex<(Instant, OrderBookSnapshot)>>,
    diff_depth_task: Mutex<Option<AbortOnDrop>>,
}

impl EngineSlot {
    #[must_use]
    pub fn new(
        engine_id: impl Into<String>,
        label: impl Into<String>,
        model_label: impl Into<String>,
        account_type: AccountType,
        engine: Z1RuntimeEngine,
    ) -> Arc<Self> {
        let market_kind = if engine.config.product_type.is_coin_m() {
            MarketKind::CoinM
        } else {
            MarketKind::UsdM
        };
        let resolved_acct = resolve_slot_account_type(market_kind, account_type);
        Arc::new(Self {
            engine_id: engine_id.into(),
            label: label.into(),
            model_label: model_label.into(),
            market_kind,
            account_type: Mutex::new(resolved_acct),
            engine: Arc::new(Mutex::new(engine)),
            signed_client: Mutex::new(None),
            cached_account: Mutex::new(None),
            cached_open_orders: Mutex::new(Vec::new()),
            custom_endpoints: Mutex::new(None),
            public_depth_client: Mutex::new(None),
            deep_book_cache: tokio::sync::Mutex::new(None),
            accumulated_book: Arc::new(Mutex::new((Instant::now(), OrderBookSnapshot::default()))),
            diff_depth_task: Mutex::new(None),
        })
    }

    fn ensure_diff_depth_accumulator(&self, symbol: &str, client_prefix: &str) {
        if self
            .custom_endpoints
            .lock()
            .expect("custom endpoints mutex")
            .is_some()
        {
            return;
        }
        let mut task_guard = self.diff_depth_task.lock().expect("diff_depth_task mutex");
        if task_guard.is_some() {
            return;
        }
        let Some(client) = self.get_or_build_public_depth_client(client_prefix) else {
            return;
        };
        let handle = spawn_diff_depth_accumulator(
            client,
            symbol.to_string(),
            Arc::clone(&self.accumulated_book),
        );
        *task_guard = Some(AbortOnDrop(handle));
    }

    fn get_or_build_public_depth_client(&self, client_prefix: &str) -> Option<Arc<BinanceClient>> {
        let mut guard = self
            .public_depth_client
            .lock()
            .expect("public depth client mutex");
        if let Some(existing) = guard.as_ref() {
            return Some(Arc::clone(existing));
        }
        let acct = *self.account_type.lock().expect("account_type mutex");
        let custom_ep = self
            .custom_endpoints
            .lock()
            .expect("custom endpoints mutex")
            .clone();
        let built = match custom_ep {
            Some(ep) => BinanceClient::with_endpoints(acct, ep, client_prefix, None),
            None => BinanceClient::new_public(acct, client_prefix),
        }
        .ok()
        .map(Arc::new);
        if let Some(ref c) = built {
            *guard = Some(Arc::clone(c));
        }
        built
    }

    async fn fetch_cached_deep_book(
        &self,
        symbol: &str,
        client_prefix: &str,
    ) -> Option<OrderBookSnapshot> {
        self.ensure_diff_depth_accumulator(symbol, client_prefix);
        if let Ok(guard) = self.accumulated_book.lock() {
            let (ts, ref snap) = *guard;
            if (!snap.bids.is_empty() || !snap.asks.is_empty())
                && ts.elapsed() < Duration::from_secs(12)
            {
                return Some(snap.clone());
            }
        }
        let mut cache = self.deep_book_cache.lock().await;
        if let Some(entry) = cache.as_ref() {
            if entry.fetched_at.elapsed() < DEEP_BOOK_CACHE_TTL {
                return Some(entry.snapshot.clone());
            }
        }
        let client = self.get_or_build_public_depth_client(client_prefix)?;
        let fetched = tokio::time::timeout(
            Duration::from_secs(3),
            client.fetch_order_book_depth(symbol, 1000),
        )
        .await;
        match fetched {
            Ok(Ok(snap)) if !snap.bids.is_empty() || !snap.asks.is_empty() => {
                *cache = Some(DeepBookCache {
                    fetched_at: Instant::now(),
                    snapshot: snap.clone(),
                });
                Some(snap)
            }
            _ => cache.as_ref().map(|e| e.snapshot.clone()),
        }
    }

    /// Programmatic endpoint override for deterministic local-TCP integration tests (always `None` in production).
    pub fn set_custom_endpoints(&self, endpoints: Option<BinanceEndpoints>) {
        *self
            .custom_endpoints
            .lock()
            .expect("custom endpoints mutex") = endpoints;
    }

    #[must_use]
    pub fn from_engine(engine: Z1RuntimeEngine, account_type: AccountType) -> Arc<Self> {
        let engine_id = default_engine_id(&engine.config.symbol, engine.config.product_type);
        let model_label = default_model_label(&engine.config.signal_spec);
        let label = format!(
            "{} · {} · {}",
            engine.config.symbol,
            model_label,
            product_display_label(engine.config.product_type)
        );
        Self::new(engine_id, label, model_label, account_type, engine)
    }

    #[must_use]
    pub const fn effective_account_type(&self, base_account_type: AccountType) -> AccountType {
        resolve_slot_account_type(self.market_kind, base_account_type)
    }

    pub fn update_exchange_cache(
        &self,
        account: Option<AccountSummary>,
        open_orders: Vec<ExchangeOrder>,
    ) {
        if let Some(acct) = account {
            *self.cached_account.lock().expect("acct cache mutex") = Some(acct);
        }
        *self.cached_open_orders.lock().expect("orders cache mutex") = open_orders;
    }

    #[must_use]
    pub fn summary_json(&self) -> Value {
        let eng = self.engine.lock().expect("engine mutex");
        let logged_in = self.signed_client.lock().expect("client mutex").is_some();
        let acct_type = *self.account_type.lock().expect("acct mutex");
        let ledger = eng.ledger.summary(eng.telemetry.mark_price).ok();
        let open_qty = ledger.as_ref().map_or(0.0, |s| s.bot_open_qty);
        let max_open_qty = eng.config.effective_max_open_qty().to_f64().unwrap_or(0.0);
        let contract_size_usd = eng
            .filters
            .product_type
            .contract_size_usd()
            .and_then(|c| c.to_f64());

        json!({
            "engine_id": self.engine_id,
            "configured": eng.is_configured(),
            "settings_saved": eng.settings_saved,
            "manual_kill_saved": eng.manual_kill_saved,
            "eth_number": eng.config.eth_bot_number(),
            "bot_ledger": ledger,
            "feed":eng.feed_status(Utc::now().timestamp_millis()),
            "model_history_ready": eng.model_history_ready(Utc::now().timestamp_millis()),
            "label": live_slot_label(&self.label, &eng),
            "symbol": eng.config.symbol,
            "product_type": product_type_label(eng.filters.product_type),
            "contract_size_usd": contract_size_usd,
            "qty_unit": eng.config.qty_unit(),
            "settlement_unit": eng.config.settlement_unit(),
            "model_label": live_model_label(&self.model_label, &eng),
            "active_model": eng.active_model().map(|m| m.tag()),
            "model_options": model_options_json(&eng),
            "market_kind": market_kind_label(self.market_kind),
            "account_type": acct_type.as_str(),
            "mode": eng.config.mode.as_str(),
            "running": eng.telemetry.running,
            "drain_only": eng.config.drain_only,
            "open_qty": open_qty,
            "max_open_qty": max_open_qty,
            "size_multiplier": eng.config.size_multiplier,
            "last_price": if eng.telemetry.mark_price > 0.0 {
                eng.telemetry.mark_price
            } else {
                eng.telemetry.last_price
            },
            "ws_connected": eng.telemetry.ws_connected,
            "user_ws_connected": eng.telemetry.user_ws_connected,
            "kill_switch": eng.telemetry.kill_switch,
            "client_prefix": eng.config.client_prefix,
            "logged_in": logged_in,
        })
    }
}

#[must_use]
pub const fn resolve_slot_account_type(
    market_kind: MarketKind,
    base_account_type: AccountType,
) -> AccountType {
    match market_kind {
        MarketKind::CoinM => match base_account_type {
            AccountType::PortfolioMargin | AccountType::PortfolioMarginCoinM => {
                AccountType::PortfolioMarginCoinM
            }
            AccountType::Standard | AccountType::StandardCoinM => AccountType::StandardCoinM,
            // Fail-closed: NEVER route Binance Testnet onto production dapi.binance.com / dstream.binance.com!
            AccountType::Testnet => AccountType::Testnet,
        },
        MarketKind::UsdM => match base_account_type {
            AccountType::PortfolioMarginCoinM => AccountType::PortfolioMargin,
            AccountType::StandardCoinM => AccountType::Standard,
            other => other,
        },
    }
}

struct CachedOptionBoardEntry {
    key: String,
    fetched_at: Instant,
    snapshot: BinanceOptionBoardSnapshot,
}

const OPTION_BOARD_CACHE_TTL: Duration = Duration::from_secs(12);

pub struct AppState {
    /// Primary engine mutex alias preserved for backward compatibility with single-engine callers/tests.
    pub engine: Arc<Mutex<Z1RuntimeEngine>>,
    pub primary_engine_id: String,
    pub engines: Vec<Arc<EngineSlot>>,
    pub portfolio: Arc<PortfolioRegistry>,
    pub options_advisor: Arc<OptionsAdvisorStore>,
    pub options_endpoints: Mutex<OptionsBoardEndpoints>,
    options_public_client: Arc<BinanceClient>,
    options_board_cache: tokio::sync::Mutex<Option<CachedOptionBoardEntry>>,
    pub csrf_token: String,
    pub account_type: Mutex<AccountType>,
    pub signed_client: Mutex<Option<Arc<BinanceClient>>>,
    pub session_started_utc: Mutex<String>,
    pub cached_account: Mutex<Option<AccountSummary>>,
    pub cached_open_orders: Mutex<Vec<ExchangeOrder>>,
    /// Serializes login/logout and changes to the config cloned during login preflight.
    session_lock: tokio::sync::Mutex<()>,
    user_ws_handle: Mutex<Option<tokio::task::JoinHandle<()>>>,
    user_ws_clients: Mutex<Vec<Arc<BinanceClient>>>,
}

impl Drop for AppState {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.user_ws_handle.lock() {
            if let Some(h) = guard.take() {
                h.abort();
            }
        }
    }
}

impl AppState {
    #[must_use]
    pub fn new(engine: Z1RuntimeEngine) -> Arc<Self> {
        Self::new_with_account_type(engine, AccountType::PortfolioMargin)
    }

    #[must_use]
    pub fn new_with_account_type(engine: Z1RuntimeEngine, account_type: AccountType) -> Arc<Self> {
        let slot = EngineSlot::from_engine(engine, account_type);
        Self::new_multi(vec![slot], account_type)
    }

    #[must_use]
    pub fn new_multi(slots: Vec<Arc<EngineSlot>>, account_type: AccountType) -> Arc<Self> {
        assert!(
            !slots.is_empty(),
            "AppState requires at least one EngineSlot"
        );
        let mut bytes = [0u8; 24];
        rand::rngs::OsRng.fill_bytes(&mut bytes);
        let csrf_token = hex::encode(bytes);
        let primary_engine_id = slots[0].engine_id.clone();
        let primary_engine = Arc::clone(&slots[0].engine);
        let portfolio = PortfolioRegistry::load_or_bootstrap(&slots);
        let options_advisor = OptionsAdvisorStore::load_for_slots(&slots);
        let options_public_client = Arc::new(
            BinanceClient::new_public(AccountType::Standard, "Z1OPT_READONLY")
                .expect("public read-only Binance client"),
        );
        Arc::new(Self {
            engine: primary_engine,
            primary_engine_id,
            engines: slots,
            portfolio,
            options_advisor,
            options_endpoints: Mutex::new(OptionsBoardEndpoints::default()),
            options_public_client,
            options_board_cache: tokio::sync::Mutex::new(None),
            csrf_token,
            account_type: Mutex::new(account_type),
            signed_client: Mutex::new(None),
            session_started_utc: Mutex::new(String::new()),
            cached_account: Mutex::new(None),
            cached_open_orders: Mutex::new(Vec::new()),
            session_lock: tokio::sync::Mutex::new(()),
            user_ws_handle: Mutex::new(None),
            user_ws_clients: Mutex::new(Vec::new()),
        })
    }

    #[must_use]
    pub fn primary_slot(&self) -> Arc<EngineSlot> {
        Arc::clone(&self.engines[0])
    }

    #[must_use]
    pub fn binance_pm_health(&self) -> BinancePmHealth {
        let primary = self.primary_slot();
        let logged_in = primary
            .signed_client
            .lock()
            .expect("client mutex")
            .is_some();
        let eng = primary.engine.lock().expect("engine mutex");
        let now_ms = Utc::now().timestamp_millis();
        let risk = eng.portfolio_view(now_ms, None);
        let gross_lev = if risk.equity > 0.0 && risk.gross.is_finite() {
            (risk.gross / risk.equity * 100.0).round() / 100.0
        } else {
            0.0
        };
        BinancePmHealth {
            logged_in,
            fresh: risk.fresh,
            equity_usd: if risk.equity.is_finite() {
                (risk.equity * 100.0).round() / 100.0
            } else {
                0.0
            },
            uni_mmr: risk.mmr.to_f64().unwrap_or(0.0),
            gross_exposure_usd: if risk.gross.is_finite() {
                (risk.gross * 100.0).round() / 100.0
            } else {
                0.0
            },
            gross_leverage: gross_lev,
            max_gross_leverage: eng.config.max_portfolio_gross_leverage,
            snapshot_error: risk.snapshot_error.map(str::to_string),
        }
    }

    #[must_use]
    pub fn slot(&self, engine_id: &str) -> Option<Arc<EngineSlot>> {
        let needle = engine_id.trim();
        if needle.is_empty() {
            return Some(self.primary_slot());
        }
        self.engines
            .iter()
            .find(|s| s.engine_id.eq_ignore_ascii_case(needle))
            .cloned()
    }

    /// Resolve target engine slot by optional query/body `engine_id`.
    /// Omitted/empty defaults to primary engine; unknown ID fails closed with HTTP 404.
    pub fn resolve_slot(
        &self,
        query_engine: Option<&str>,
        body_engine: Option<&str>,
    ) -> Result<Arc<EngineSlot>, (StatusCode, Json<Value>)> {
        let q = query_engine.map(str::trim).filter(|s| !s.is_empty());
        let b = body_engine.map(str::trim).filter(|s| !s.is_empty());
        if let (Some(qv), Some(bv)) = (q, b) {
            if !qv.eq_ignore_ascii_case(bv) {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": format!("Conflicting engine selectors: query={qv:?} vs body={bv:?}")
                    })),
                ));
            }
        }
        let target = q.or(b);
        match target {
            None => Ok(self.primary_slot()),
            Some(id) => self.slot(id).ok_or_else(|| {
                (
                    StatusCode::NOT_FOUND,
                    Json(json!({
                        "error": format!("Unknown engine_id: {id}"),
                        "available_engines": self.engines.iter().map(|s| s.engine_id.as_str()).collect::<Vec<_>>(),
                    })),
                )
            }),
        }
    }

    fn configured_slot(
        &self,
        query: Option<&str>,
        body: Option<&str>,
    ) -> Result<Arc<EngineSlot>, (StatusCode, Json<Value>)> {
        let slot = self.resolve_slot(query, body)?;
        if !slot.engine.lock().expect("engine mutex").is_configured() {
            return Err((
                StatusCode::CONFLICT,
                Json(json!({"error":"กรุณาตั้งค่าบอท ETH ก่อน"})),
            ));
        }
        Ok(slot)
    }

    pub fn update_exchange_cache(
        &self,
        account: Option<AccountSummary>,
        open_orders: Vec<ExchangeOrder>,
    ) {
        self.primary_slot()
            .update_exchange_cache(account.clone(), open_orders.clone());
        if let Some(acct) = account {
            *self.cached_account.lock().expect("acct cache mutex") = Some(acct);
        }
        *self.cached_open_orders.lock().expect("orders cache mutex") = open_orders;
    }

    #[must_use]
    pub fn engines_summary_json(&self) -> Vec<Value> {
        self.engines.iter().map(|s| s.summary_json()).collect()
    }

    fn verify_post_security(&self, headers: &HeaderMap) -> Result<(), (StatusCode, Json<Value>)> {
        let host = headers
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
            let origin_host = origin
                .trim()
                .strip_prefix("http://")
                .or_else(|| origin.trim().strip_prefix("https://"))
                .unwrap_or("")
                .split('/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if host.is_empty() || origin_host != host {
                return Err((
                    StatusCode::FORBIDDEN,
                    Json(json!({"error": "Cross-origin POST request rejected"})),
                ));
            }
        }
        let provided = headers
            .get("X-Z1-CSRF")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .trim();
        let valid = provided.len() == self.csrf_token.len()
            && bool::from(provided.as_bytes().ct_eq(self.csrf_token.as_bytes()));
        if !valid {
            return Err((
                StatusCode::FORBIDDEN,
                Json(json!({"error": "Invalid or missing X-Z1-CSRF token"})),
            ));
        }
        Ok(())
    }

    fn snapshot_json_for(&self, slot: &EngineSlot) -> Value {
        let engines_summary = self.engines_summary_json();
        let sleeve_meta = self.portfolio.sleeve_for_slot(&slot.engine_id);
        let eng = slot.engine.lock().expect("engine mutex");
        let logged_in = slot.signed_client.lock().expect("client mutex").is_some();
        let now_ms = Utc::now().timestamp_millis();
        let risk = eng.portfolio_view(now_ms, None);
        let acct_type = *slot.account_type.lock().expect("acct mutex");
        let session_started = self.session_started_utc.lock().expect("sess mutex").clone();
        let cached_acct = slot
            .cached_account
            .lock()
            .expect("acct cache mutex")
            .clone();
        let cached_orders = slot
            .cached_open_orders
            .lock()
            .expect("orders cache mutex")
            .clone();

        let ref_px = eng.telemetry.mark_price;
        let max_open_f = eng.config.effective_max_open_qty().to_f64().unwrap_or(0.20);
        let zone_low_f = eng.config.zone_low.to_f64().unwrap_or(1000.0);
        let zone_high_f = eng.config.zone_high.to_f64().unwrap_or(2000.0);
        let bin_size = if (zone_high_f - zone_low_f).abs() <= 200.0 {
            5.0
        } else {
            20.0
        };

        let summary = eng.ledger.summary(ref_px).ok();
        let bot_realized_cf_coin = summary.as_ref().map_or(0.0, |s| s.bot_realized_cf_coin);
        let bot_unrealized_pnl_coin = summary.as_ref().map_or(0.0, |s| s.bot_unrealized_pnl_coin);
        let analytics = eng
            .ledger
            .analytics(ref_px, max_open_f, zone_low_f, zone_high_f, bin_size)
            .ok();
        let lots = eng.ledger.list_snapshot_lots(250).unwrap_or_default();
        let matched_trades = eng.ledger.list_matched_trades(120).unwrap_or_default();
        let events = eng.ledger.recent_events(60).unwrap_or_default();
        let audits = eng.ledger.recent_audit_events(40).unwrap_or_default();
        let shadow_readonly = !eng.config.mode.sends_live_orders();
        let qty_unit = eng.config.qty_unit();
        let settlement_unit = eng.config.settlement_unit();
        let contract_size_usd = eng
            .filters
            .product_type
            .contract_size_usd()
            .and_then(|c| c.to_f64());

        let mut merged_events: Vec<Value> = events
            .iter()
            .filter_map(|ev| serde_json::to_value(ev).ok())
            .collect();
        if shadow_readonly {
            for a in audits.iter().take(25) {
                merged_events.push(json!({
                    "ts_utc": a.ts_utc,
                    "level": if a.decision.contains("REJECT") || a.event_type.contains("KILL") { "WARN" } else { "INFO" },
                    "code": a.event_type,
                    "message": format!("{} · {} ({})", a.client_order_id, a.decision, a.payload_json),
                }));
            }
            merged_events.sort_by(|a, b| {
                let ta = a.get("ts_utc").and_then(Value::as_str).unwrap_or("");
                let tb = b.get("ts_utc").and_then(Value::as_str).unwrap_or("");
                tb.cmp(ta)
            });
            merged_events.truncate(60);
        }

        let account_asset_unit = if eng.filters.product_type.is_coin_m() {
            format!("{settlement_unit} / USD")
        } else if acct_type == AccountType::PortfolioMargin {
            "USD / USDC".to_string()
        } else {
            settlement_unit.clone()
        };

        let account_json = match cached_acct {
            Some(a) => json!({
                "account_type": a.account_type,
                "status": "NORMAL",
                "equity": a.equity_usd.to_f64().unwrap_or(0.0),
                "wallet_balance": a.wallet_balance_usd.to_f64().unwrap_or(0.0),
                "available_balance": a.available_balance_usd.to_f64().unwrap_or(0.0),
                "uni_mmr": a.uni_mmr.to_f64().unwrap_or(0.0),
                "exchange_pos_qty": a.position_qty.to_f64().unwrap_or(0.0),
                "exchange_unrealized_pnl": a.unrealized_pnl_usd.to_f64().unwrap_or(0.0),
                "asset_unit": account_asset_unit,
            }),
            None => json!({}),
        };

        let open_orders_json: Vec<Value> = cached_orders
            .iter()
            .map(|o| {
                json!({
                    "orderId": o.order_id,
                    "clientOrderId": o.client_order_id,
                    "symbol": o.symbol,
                    "side": o.side,
                    "status": o.status,
                    "price": o.price.to_f64().unwrap_or(0.0),
                    "origQty": o.orig_qty.to_f64().unwrap_or(0.0),
                    "executedQty": o.executed_qty.to_f64().unwrap_or(0.0),
                    "reduceOnly": o.reduce_only,
                })
            })
            .collect();

        let model_history_ready = eng.model_history_ready(now_ms);
        json!({
            "engine_id": slot.engine_id,
            "eth_number": eng.config.eth_bot_number(),
            "configured": eng.is_configured(),
            "settings_saved": eng.settings_saved,
            "manual_kill_saved": eng.manual_kill_saved,
            "label": live_slot_label(&slot.label, &eng),
            "sleeve": sleeve_meta,
            "model_label": live_model_label(&slot.model_label, &eng),
            "active_model": eng.active_model().map(|m| m.tag()),
            "model_options": model_options_json(&eng),
            "feed": eng.feed_status(now_ms),
            "risk_budget":eng.o12_dashboard(now_ms, logged_in && risk.fresh),
            "portfolio_guard": {
                "equity_usd": risk.equity,
                "gross_exposure_usd": risk.gross,
                "gross_leverage": if risk.equity > 0.0 {risk.gross/risk.equity} else {0.0},
                "max_gross_leverage": eng.config.max_portfolio_gross_leverage,
                "uni_mmr": risk.mmr.to_f64().unwrap_or(0.0),
                "fresh": logged_in && risk.fresh,
                "snapshot_error": if logged_in {risk.snapshot_error} else {None},
                "min_uni_mmr": eng.build_risk_policy().min_unimmr.to_f64().unwrap_or(0.0),
                "scope":"Portfolio Margin · USDⓈ-M + COIN-M",
            },
            "product_type": product_type_label(eng.filters.product_type),
            "contract_size_usd": contract_size_usd,
            "qty_unit": qty_unit,
            "settlement_unit": settlement_unit,
            "bot_realized_cf_coin": bot_realized_cf_coin,
            "bot_unrealized_pnl_coin": bot_unrealized_pnl_coin,
            "engines": engines_summary,
            "logged_in": logged_in,
            "account_type": acct_type.as_str(),
            "session_started_utc": session_started,
            "runtime_engine": "rust-z1-runtime",
            "model_history_ready": model_history_ready,
            "b529_history_ready": model_history_ready,
            "config": {
                "size_spec": eng.config.size_spec,
                "size_multiplier": eng.config.size_multiplier,
                "symbol": eng.config.symbol,
                "product_type": product_type_label(eng.filters.product_type),
                "contract_size_usd": contract_size_usd,
                "qty_unit": qty_unit,
                "settlement_unit": settlement_unit,
                "zone_high": eng.config.zone_high,
                "zone_low": eng.config.zone_low,
                "max_open_qty": eng.config.effective_max_open_qty(),
                "max_portfolio_loss_usd": eng.config.max_portfolio_loss_usd,
                "sleeve_o12_loss_cap_usd": eng.config.sleeve_o12_loss_cap_usd,
                "drain_only": eng.config.drain_only,
                "base_order_qty": eng.config.base_order_qty,
                "auto_min_notional": eng.config.auto_min_notional,
                "min_notional_usdc": eng.config.min_notional_usdc,
                "signal_spec": eng.config.signal_spec,
                "spacing_spec": eng.config.spacing_spec,
                "tp_spec": eng.config.tp_spec,
                "tp_mode": match eng.config.tp_mode { TpMode::NetDyn => "net_dyn", TpMode::Fixed => "fixed" },
                "tp_net_pct": eng.config.tp_net_pct,
                "tp_fee_buffer_pct": eng.config.tp_fee_buffer_pct,
                "time_in_force": eng.config.time_in_force,
                "client_prefix": eng.config.client_prefix,
                "poll_interval_sec": eng.config.poll_interval_sec,
                "account_refresh_sec": eng.config.account_refresh_sec,
            },
            "telemetry": {
                "running": eng.telemetry.running,
                "drain_only": eng.config.drain_only,
                "warmed_up": eng.telemetry.warmed_up,
                "position_mode": "ONE_WAY",
                "last_tick_utc": eng.telemetry.last_tick_utc,
                "last_bar_open_ms": eng.telemetry.last_bar_open_ms,
                "last_bar_open_utc": eng.telemetry.last_bar_open_utc,
                "last_price": eng.telemetry.last_price,
                "mark_price": eng.telemetry.mark_price,
                "best_bid": eng.telemetry.best_bid,
                "best_ask": eng.telemetry.best_ask,
                "signal_value": eng.telemetry.signal_value,
                "signal_label": eng.telemetry.signal_label,
                "spacing_pct": eng.telemetry.spacing_pct,
                "effective_tp_pct": eng.telemetry.effective_tp_pct,
                "next_order_qty": eng.telemetry.next_order_qty,
                "next_target_buy_price": eng.telemetry.next_target_buy_price,
                "entry_gate_reason": eng.entry_gate_label(Utc::now().timestamp_millis()),
                "deferred_tp_count": 0,
                "fast_poll_ms": eng.telemetry.fast_poll_ms,
                "last_loop_ms": eng.telemetry.last_loop_ms,
                "last_order_send_ms": eng.telemetry.last_order_send_ms,
                "avg_order_send_ms": eng.telemetry.avg_order_send_ms,
                "last_order_cancel_ms": eng.telemetry.last_order_cancel_ms,
                "avg_order_cancel_ms": eng.telemetry.avg_order_cancel_ms,
                "last_error": eng.active_error(),
            },
            "rust_runtime": {
                "engine_id": slot.engine_id,
                "mode": eng.config.mode.as_str(),
                "shadow_readonly": shadow_readonly,
                "ws_connected": eng.telemetry.ws_connected,
                "ws_kline_connected": eng.telemetry.ws_kline_connected,
                "ws_depth_connected": eng.telemetry.ws_depth_connected,
                "user_ws_connected": eng.telemetry.user_ws_connected,
                "seed_source_db": eng.telemetry.seed_source_db,
                "last_db_sync_utc": eng.telemetry.last_db_sync_utc,
                "ws_events_total": eng.telemetry.ws_events_total,
                "closed_bars_ws": eng.telemetry.closed_bars_ws,
                "last_bar_open_utc": eng.telemetry.last_bar_open_utc,
                "kill_switch": eng.telemetry.kill_switch,
                "shadow_would_buy_count": eng.telemetry.shadow_would_buy_count,
                "shadow_would_tp_count": eng.telemetry.shadow_would_tp_count,
                "risk_rejections_count": eng.telemetry.risk_rejections_count,
                "audit_events": audits,
            },
            "account": account_json,
            "bot_ledger": summary,
            "analytics": analytics,
            "owned_open_orders": open_orders_json,
            "early_exit_lots": [],
            "lots": lots,
            "matched_trades": matched_trades,
            "events": merged_events,
        })
    }
}

fn with_security_headers(mut resp: Response, is_html: bool) -> Response {
    let h = resp.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    if is_html {
        h.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'",
            ),
        );
    }
    resp
}

#[derive(Deserialize, Default)]
struct EngineQuery {
    engine: Option<String>,
}

#[derive(Deserialize, Default)]
struct OptionalEngineBody {
    engine_id: Option<String>,
}

fn parse_optional_engine_body(bytes: &Bytes) -> Result<Option<String>, (StatusCode, Json<Value>)> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let parsed: OptionalEngineBody = parse_body(bytes)?;
    Ok(parsed.engine_id)
}

async fn get_index(State(state): State<Arc<AppState>>) -> Response {
    let html = WARROOM_HTML_TEMPLATE.replace(CSRF_PLACEHOLDER, &state.csrf_token);
    let mut resp = (StatusCode::OK, html).into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    with_security_headers(resp, true)
}

async fn get_engines(State(state): State<Arc<AppState>>) -> Response {
    let payload = json!({
        "primary_engine_id": state.primary_engine_id,
        "engines": state.engines_summary_json(),
    });
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

async fn get_health(State(state): State<Arc<AppState>>, Query(q): Query<EngineQuery>) -> Response {
    let slot = match state.resolve_slot(q.engine.as_deref(), None) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let eng = slot.engine.lock().expect("engine mutex");
    let audit_count = eng
        .ledger
        .recent_audit_events(1000)
        .map(|v| v.len())
        .unwrap_or(0);
    let payload = json!({
        "ok": true,
        "engine": "rust-z1-runtime",
        "engine_id": slot.engine_id,
        "engines_count": state.engines.len(),
        "watchdog_recovery_ms": crate::engine::FEED_RECOVERY_MS,
        "feed":eng.feed_status(Utc::now().timestamp_millis()),
        "mode": eng.config.mode.as_str(),
        "symbol": eng.config.symbol,
        "product_type": product_type_label(eng.filters.product_type),
        "running": eng.telemetry.running,
        "ws_connected": eng.telemetry.ws_connected,
        "ws_kline_connected": eng.telemetry.ws_kline_connected,
        "user_ws_connected": eng.telemetry.user_ws_connected,
        "ws_events_total": eng.telemetry.ws_events_total,
        "closed_bars_ws": eng.telemetry.closed_bars_ws,
        "best_bid": eng.telemetry.best_bid,
        "best_ask": eng.telemetry.best_ask,
        "signal_value": eng.telemetry.signal_value,
        "spacing_pct": eng.telemetry.spacing_pct,
        "kill_switch": eng.telemetry.kill_switch,
        "audit_count": audit_count,
    });
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

async fn get_state(State(state): State<Arc<AppState>>, Query(q): Query<EngineQuery>) -> Response {
    let slot = match state.resolve_slot(q.engine.as_deref(), None) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let snap = state.snapshot_json_for(&slot);
    with_security_headers((StatusCode::OK, Json(snap)).into_response(), false)
}

#[derive(Deserialize)]
struct CandlesQuery {
    tf: Option<String>,
    limit: Option<usize>,
    engine: Option<String>,
}

async fn get_candles(
    State(state): State<Arc<AppState>>,
    Query(q): Query<CandlesQuery>,
) -> Response {
    let slot = match state.resolve_slot(q.engine.as_deref(), None) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let tf_str = q.tf.as_deref().unwrap_or("5m").trim().to_ascii_lowercase();
    let tf_min = match tf_str.as_str() {
        "1m" | "1" => 1,
        "15m" | "15" => 15,
        "30m" | "30" => 30,
        _ => 5,
    };
    let limit = q.limit.unwrap_or(180).clamp(20, 400);
    let payload = {
        let eng = slot.engine.lock().expect("engine mutex");
        let bars = eng.aggregated_candles(tf_min, limit);
        let candles: Vec<Value> = bars
            .iter()
            .map(|b| {
                json!({
                    "t": b.open_time_ms,
                    "o": b.open,
                    "h": b.high,
                    "l": b.low,
                    "c": b.close,
                    "v": b.volume,
                })
            })
            .collect();
        let active_lots = eng
            .ledger
            .list_lots(Some(&[
                LotStatus::OpenBuy,
                LotStatus::Holding,
                LotStatus::OpenTp,
            ]))
            .unwrap_or_default();
        let pending_buys: Vec<Value> = active_lots
            .iter()
            .filter(|l| l.status == "OPEN_BUY")
            .map(|l| {
                json!({
                    "lot_id": l.lot_id,
                    "cid": l.client_buy_id,
                    "price": l.target_buy_price,
                    "qty": l.target_qty,
                })
            })
            .collect();
        let open_tps: Vec<Value> = active_lots
            .iter()
            .filter(|l| l.status == "OPEN_TP")
            .map(|l| {
                json!({
                    "lot_id": l.lot_id,
                    "cid": l.client_sell_id,
                    "entry_price": l.avg_entry_price,
                    "tp_price": l.tp_price,
                    "qty": (l.filled_buy_qty - l.filled_sell_qty).max(0.0),
                })
            })
            .collect();
        let holdings: Vec<Value> = active_lots
            .iter()
            .filter(|l| l.status == "HOLDING" || l.status == "OPEN_TP")
            .map(|l| {
                json!({
                    "lot_id": l.lot_id,
                    "entry_price": l.avg_entry_price,
                    "tp_price": l.tp_price,
                    "qty": (l.filled_buy_qty - l.filled_sell_qty).max(0.0),
                    "status": l.status,
                })
            })
            .collect();

        json!({
            "engine_id": slot.engine_id,
            "symbol": eng.config.symbol,
            "product_type": product_type_label(eng.filters.product_type),
            "qty_unit": eng.config.qty_unit(),
            "settlement_unit": eng.config.settlement_unit(),
            "tf": format!("{tf_min}m"),
            "candles": candles,
            "live_price": eng.telemetry.mark_price,
            "best_bid": eng.telemetry.best_bid,
            "best_ask": eng.telemetry.best_ask,
            "next_target_buy_price": eng.telemetry.next_target_buy_price,
            "next_order_qty": eng.telemetry.next_order_qty,
            "zone_low": eng.config.zone_low,
            "zone_high": eng.config.zone_high,
            "signal_value": eng.telemetry.signal_value,
            "signal_label": eng.telemetry.signal_label,
            "spacing_pct": eng.telemetry.spacing_pct,
            "effective_tp_pct": eng.telemetry.effective_tp_pct,
            "pending_buys": pending_buys,
            "open_tps": open_tps,
            "holdings": holdings,
        })
    };
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

#[derive(Deserialize, Default)]
struct OrderbookQuery {
    engine: Option<String>,
    tick: Option<f64>,
    mode: Option<String>,
}

fn group_levels_by_tick(
    levels: &[OrderBookLevel],
    tick: f64,
    is_ask: bool,
    max_buckets: usize,
) -> Vec<OrderBookLevel> {
    let step = tick.max(0.0001);
    let mut buckets: BTreeMap<i64, f64> = BTreeMap::new();
    for lv in levels {
        if !(lv.price.is_finite() && lv.qty.is_finite() && lv.price > 0.0 && lv.qty > 0.0) {
            continue;
        }
        let ratio = lv.price / step;
        let idx = if is_ask {
            (ratio - 1e-9).ceil() as i64
        } else {
            (ratio + 1e-9).floor() as i64
        };
        *buckets.entry(idx).or_insert(0.0) += lv.qty;
    }
    let scale = 1e8_f64;
    let to_level = |(idx, qty): (i64, f64)| -> OrderBookLevel {
        let px = ((idx as f64 * step) * scale).round() / scale;
        OrderBookLevel { price: px, qty }
    };
    if is_ask {
        buckets
            .into_iter()
            .take(max_buckets)
            .map(to_level)
            .collect()
    } else {
        buckets
            .into_iter()
            .rev()
            .take(max_buckets)
            .map(to_level)
            .collect()
    }
}

fn merge_and_group_depth(
    ws_book: &OrderBookSnapshot,
    deep_opt: Option<&OrderBookSnapshot>,
    tick: f64,
    max_buckets: usize,
) -> (
    Vec<OrderBookLevel>,
    Vec<OrderBookLevel>,
    &'static str,
    usize,
) {
    let (merged_bids, merged_asks, source, raw_levels) = match deep_opt {
        Some(deep) if !deep.bids.is_empty() || !deep.asks.is_empty() => {
            let mut asks = Vec::with_capacity(deep.asks.len().max(ws_book.asks.len()));
            if !ws_book.asks.is_empty() {
                let ws_max_ask = ws_book.asks.iter().map(|l| l.price).fold(0.0_f64, f64::max);
                asks.extend_from_slice(&ws_book.asks);
                for lv in &deep.asks {
                    if lv.price > ws_max_ask + 1e-9 {
                        asks.push(*lv);
                    }
                }
            } else {
                asks.extend_from_slice(&deep.asks);
            }

            let mut bids = Vec::with_capacity(deep.bids.len().max(ws_book.bids.len()));
            if !ws_book.bids.is_empty() {
                let ws_min_bid = ws_book
                    .bids
                    .iter()
                    .map(|l| l.price)
                    .fold(f64::INFINITY, f64::min);
                bids.extend_from_slice(&ws_book.bids);
                for lv in &deep.bids {
                    if lv.price < ws_min_bid - 1e-9 {
                        bids.push(*lv);
                    }
                }
            } else {
                bids.extend_from_slice(&deep.bids);
            }
            let raw = bids.len().max(asks.len());
            (bids, asks, "l2_deep_1000", raw)
        }
        _ => {
            let raw = ws_book.bids.len().max(ws_book.asks.len());
            (
                ws_book.bids.clone(),
                ws_book.asks.clone(),
                "ws_depth20",
                raw,
            )
        }
    };
    let grouped_bids = group_levels_by_tick(&merged_bids, tick, false, max_buckets);
    let grouped_asks = group_levels_by_tick(&merged_asks, tick, true, max_buckets);
    (grouped_bids, grouped_asks, source, raw_levels)
}

async fn get_orderbook(
    State(state): State<Arc<AppState>>,
    Query(q): Query<OrderbookQuery>,
) -> Response {
    let slot = match state.resolve_slot(q.engine.as_deref(), None) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let (slot_sym, slot_prefix, extra_eth) = {
        let eng = slot.engine.lock().expect("engine mutex");
        (
            eng.config.symbol.clone(),
            eng.config.client_prefix.clone(),
            eng.config.is_extra_eth(),
        )
    };
    // Public depth belongs to the market. Orders and lots below belong to the selected bot only.
    let public_slot = if extra_eth {
        state.primary_slot()
    } else {
        Arc::clone(&slot)
    };
    let depth_prefix = if extra_eth { "Z1B218" } else { &slot_prefix };
    public_slot.ensure_diff_depth_accumulator(&slot_sym, depth_prefix);
    let req_tick = q.tick.filter(|t| t.is_finite() && *t > 0.0);
    let want_deep = q
        .mode
        .as_deref()
        .is_some_and(|m| m.eq_ignore_ascii_case("live"))
        && req_tick.is_some_and(|t| t >= 0.05);
    let deep_snapshot = if want_deep {
        public_slot
            .fetch_cached_deep_book(&slot_sym, depth_prefix)
            .await
    } else {
        None
    };
    let cached_orders = slot
        .cached_open_orders
        .lock()
        .expect("orders cache mutex")
        .clone();
    let payload = {
        let eng = slot.engine.lock().expect("engine mutex");
        let coinm_cs = eng
            .filters
            .product_type
            .contract_size_usd()
            .and_then(|c| c.to_f64());
        let notional_usd = |price: f64, qty: f64| -> f64 {
            match coinm_cs {
                Some(cs) => cs * qty,
                None => price * qty,
            }
        };

        let live_px = if eng.telemetry.mark_price > 0.0 {
            eng.telemetry.mark_price
        } else {
            eng.telemetry.last_price
        };
        let best_bid = if eng.telemetry.best_bid > 0.0 {
            eng.telemetry.best_bid
        } else {
            eng.order_book
                .bids
                .first()
                .map(|l| l.price)
                .unwrap_or(live_px)
        };
        let best_ask = if eng.telemetry.best_ask > 0.0 {
            eng.telemetry.best_ask
        } else {
            eng.order_book
                .asks
                .first()
                .map(|l| l.price)
                .unwrap_or(live_px)
        };
        let spread_usd = if best_bid > 0.0 && best_ask >= best_bid {
            best_ask - best_bid
        } else {
            0.0
        };
        let spread_bps = if best_bid > 0.0 {
            (spread_usd / best_bid) * 10_000.0
        } else {
            0.0
        };

        let active_lots = eng
            .ledger
            .list_lots(Some(&[
                LotStatus::OpenBuy,
                LotStatus::Holding,
                LotStatus::OpenTp,
            ]))
            .unwrap_or_default();

        let mut seen_sell_cids = std::collections::HashSet::<String>::new();
        let mut seen_buy_cids = std::collections::HashSet::<String>::new();

        let mut my_sell_orders: Vec<(f64, Value)> = Vec::new();
        let mut my_buy_orders: Vec<(f64, Value)> = Vec::new();
        let mut my_holdings: Vec<Value> = Vec::new();

        for l in &active_lots {
            let rem_qty = (l.filled_buy_qty - l.filled_sell_qty).max(0.0);
            if l.status == "OPEN_TP" && l.tp_price > 0.0 {
                if !l.client_sell_id.is_empty() {
                    seen_sell_cids.insert(l.client_sell_id.clone());
                }
                let q = if rem_qty > 0.0 { rem_qty } else { l.target_qty };
                let dist_pct = if live_px > 0.0 {
                    ((l.tp_price - live_px) / live_px) * 100.0
                } else {
                    0.0
                };
                my_sell_orders.push((
                    l.tp_price,
                    json!({
                        "lot_id": l.lot_id,
                        "cid": l.client_sell_id,
                        "price": l.tp_price,
                        "entry_price": l.avg_entry_price,
                        "qty": q,
                        "notional_usd": notional_usd(l.tp_price, q),
                        "dist_pct": dist_pct,
                        "status": l.status,
                        "source": "ledger",
                    }),
                ));
            } else if l.status == "OPEN_BUY" && l.target_buy_price > 0.0 {
                if !l.client_buy_id.is_empty() {
                    seen_buy_cids.insert(l.client_buy_id.clone());
                }
                let dist_pct = if live_px > 0.0 {
                    ((l.target_buy_price - live_px) / live_px) * 100.0
                } else {
                    0.0
                };
                my_buy_orders.push((
                    l.target_buy_price,
                    json!({
                        "lot_id": l.lot_id,
                        "cid": l.client_buy_id,
                        "price": l.target_buy_price,
                        "qty": l.target_qty,
                        "notional_usd": notional_usd(l.target_buy_price, l.target_qty),
                        "dist_pct": dist_pct,
                        "status": l.status,
                        "source": "ledger",
                    }),
                ));
            }
            if l.status == "HOLDING" || l.status == "OPEN_TP" {
                my_holdings.push(json!({
                    "lot_id": l.lot_id,
                    "entry_price": l.avg_entry_price,
                    "tp_price": l.tp_price,
                    "qty": rem_qty,
                    "status": l.status,
                }));
            }
        }

        for o in &cached_orders {
            let px = o.price.to_f64().unwrap_or(0.0);
            let qty = (o.orig_qty - o.executed_qty).to_f64().unwrap_or(0.0);
            if px <= 0.0 || qty <= 0.0 {
                continue;
            }
            let dist_pct = if live_px > 0.0 {
                ((px - live_px) / live_px) * 100.0
            } else {
                0.0
            };
            if o.side.eq_ignore_ascii_case("SELL") {
                if seen_sell_cids.insert(o.client_order_id.clone()) {
                    my_sell_orders.push((
                        px,
                        json!({
                            "lot_id": 0,
                            "cid": o.client_order_id,
                            "price": px,
                            "entry_price": 0.0,
                            "qty": qty,
                            "notional_usd": notional_usd(px, qty),
                            "dist_pct": dist_pct,
                            "status": o.status,
                            "source": "exchange",
                        }),
                    ));
                }
            } else if seen_buy_cids.insert(o.client_order_id.clone()) {
                my_buy_orders.push((
                    px,
                    json!({
                        "lot_id": 0,
                        "cid": o.client_order_id,
                        "price": px,
                        "qty": qty,
                        "notional_usd": notional_usd(px, qty),
                        "dist_pct": dist_pct,
                        "status": o.status,
                        "source": "exchange",
                    }),
                ));
            }
        }

        my_sell_orders.sort_by(|a, b| b.0.total_cmp(&a.0));
        my_buy_orders.sort_by(|a, b| b.0.total_cmp(&a.0));

        let proj_px = eng.telemetry.next_target_buy_price;
        let proj_qty = eng.telemetry.next_order_qty;
        let proj_dist = if live_px > 0.0 && proj_px > 0.0 {
            ((proj_px - live_px) / live_px) * 100.0
        } else {
            0.0
        };

        let raw_min_bid = deep_snapshot
            .as_ref()
            .and_then(|d| d.bids.iter().map(|l| l.price).reduce(f64::min))
            .or_else(|| eng.order_book.bids.iter().map(|l| l.price).reduce(f64::min))
            .unwrap_or(0.0);
        let raw_max_ask = deep_snapshot
            .as_ref()
            .and_then(|d| d.asks.iter().map(|l| l.price).reduce(f64::max))
            .or_else(|| eng.order_book.asks.iter().map(|l| l.price).reduce(f64::max))
            .unwrap_or(0.0);

        let (out_bids, out_asks, depth_source, depth_levels) = match req_tick {
            Some(tick) => merge_and_group_depth(&eng.order_book, deep_snapshot.as_ref(), tick, 64),
            None => {
                let raw = eng.order_book.bids.len().max(eng.order_book.asks.len());
                (
                    eng.order_book.bids.clone(),
                    eng.order_book.asks.clone(),
                    "ws_depth20",
                    raw,
                )
            }
        };

        json!({
            "engine_id": slot.engine_id,
            "symbol": eng.config.symbol,
            "product_type": product_type_label(eng.filters.product_type),
            "contract_size_usd": coinm_cs,
            "qty_unit": eng.config.qty_unit(),
            "settlement_unit": eng.config.settlement_unit(),
            "event_time_ms": eng.order_book.event_time_ms,
            "ws_depth_connected": eng.telemetry.ws_depth_connected,
            "depth_source": depth_source,
            "depth_levels": depth_levels,
            "min_raw_bid": raw_min_bid,
            "max_raw_ask": raw_max_ask,
            "live_price": live_px,
            "best_bid": best_bid,
            "best_ask": best_ask,
            "spread_usd": spread_usd,
            "spread_bps": spread_bps,
            "bids": out_bids,
            "asks": out_asks,
            "my_sell_orders": my_sell_orders.into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
            "my_buy_orders": my_buy_orders.into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
            "my_holdings": my_holdings,
            "projected_buy": {
                "price": proj_px,
                "qty": proj_qty,
                "notional_usd": notional_usd(proj_px, proj_qty),
                "dist_pct": proj_dist,
                "signal_value": eng.telemetry.signal_value,
                "signal_label": eng.telemetry.signal_label,
            },
            "seed_source_db": eng.telemetry.seed_source_db,
            "last_db_sync_utc": eng.telemetry.last_db_sync_utc,
        })
    };
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

fn parse_body<T: for<'de> Deserialize<'de>>(bytes: &Bytes) -> Result<T, (StatusCode, Json<Value>)> {
    if bytes.len() > MAX_BODY_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({"error": "Request body exceeds 64KB limit"})),
        ));
    }
    serde_json::from_slice(bytes).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": e.to_string()})),
        )
    })
}

#[derive(Deserialize)]
struct LoginReq {
    api_key: String,
    api_secret: String,
    account_type: Option<String>,
    engine_id: Option<String>,
    symbol: Option<String>,
    zone_low: Option<f64>,
    zone_high: Option<f64>,
    max_open_qty: Option<f64>,
    size_multiplier: Option<f64>,
    base_order_qty: Option<f64>,
    auto_min_notional: Option<bool>,
    min_notional_usdc: Option<f64>,
    tp_mode: Option<String>,
    tp_net_pct: Option<f64>,
    tp_fee_buffer_pct: Option<f64>,
    poll_interval_sec: Option<f64>,
    initial_capital_usdc: Option<f64>,
}

/// Reject stale overrides for model-managed sizing and TP before changing the shared
/// portfolio or starting login preflight.
fn validate_model_controls(
    eng: &Z1RuntimeEngine,
    base: Option<f64>,
    auto_min: Option<bool>,
    min_notional: Option<f64>,
    tp_mode: Option<&str>,
    tp_net: Option<f64>,
) -> Result<(), (StatusCode, Json<Value>)> {
    if eng
        .active_model()
        .is_some_and(StrategyModel::uses_model_sizing)
        && (base.is_some()
            || auto_min.is_some()
            || min_notional.is_some()
            || tp_net.is_some()
            || tp_mode.is_some_and(|m| !m.eq_ignore_ascii_case("net_dyn")))
    {
        let label = live_model_label("", eng);
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"error": format!("{label} controls sizing and TP. Omit manual size, min-notional and TP overrides.")}),
            ),
        ));
    }
    Ok(())
}

/// Validate optional `size_multiplier` and return `(next_size_multiplier, next_max_order_qty)`.
fn validate_size_multiplier_for_engine(
    eng: &Z1RuntimeEngine,
    requested: Option<f64>,
    next_max_open: Decimal,
) -> Result<(f64, Option<Decimal>), (StatusCode, Json<Value>)> {
    let sized_model = eng.active_model().filter(|m| m.uses_model_sizing());
    let mult_dec = match requested {
        Some(v) => {
            let Some(d) = quantize_size_multiplier(v) else {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": "size_multiplier must be finite, in 0.5..=3.0, with step 0.1"
                    })),
                ));
            };
            if sized_model.is_none() && d != Decimal::ONE {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": "size_multiplier is only supported on model-sized strategies (B-560)"
                    })),
                ));
            }
            d
        }
        None => {
            if sized_model.is_some() {
                quantize_size_multiplier(eng.config.size_multiplier).unwrap_or(Decimal::ONE)
            } else {
                Decimal::ONE
            }
        }
    };
    let mult_f = mult_dec.to_f64().unwrap_or(1.0);
    if !valid_size_multiplier(mult_f) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Invalid size_multiplier"})),
        ));
    }
    if let Some(model) = sized_model {
        if let Some(range) = model.scaled_model_order_range(mult_dec, eng.filters.step_size) {
            if *range.start() > next_max_open {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": format!(
                            "scaled min order qty ({}) at {mult_f:.1}x exceeds max_open_qty ({next_max_open})",
                            range.start()
                        )
                    })),
                ));
            }
            return Ok((mult_f, Some(*range.end())));
        }
    }
    Ok((1.0, eng.config.max_order_qty))
}

enum SlotPreflightOutcome {
    Ready {
        account_type: AccountType,
        client: Arc<BinanceClient>,
        sends_live: bool,
        report: Option<crate::dispatcher::ReconcileReport>,
    },
    Failed {
        account_type: AccountType,
        error: String,
    },
}

struct PreparedLoginSlot {
    slot: Arc<EngineSlot>,
    outcome: SlotPreflightOutcome,
}

type WsGroupMember = (Arc<EngineSlot>, Arc<BinanceClient>);
type WsRouteEntry = (
    Arc<EngineSlot>,
    Arc<BinanceClient>,
    mpsc::Receiver<UserWsEvent>,
);

struct ValidatedWsGroup {
    ws_client: Arc<BinanceClient>,
    demux: UserWsDemuxer,
    routes: Vec<WsRouteEntry>,
}

async fn post_login(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: LoginReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let target_slot = match state.configured_slot(q.engine.as_deref(), req.engine_id.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };

    // Serialize login & logout so concurrent requests cannot interleave or resurrect zeroized credentials.
    let _session_guard = state.session_lock.lock().await;
    let default_acct = *state.account_type.lock().expect("acct mutex");
    let acct_type = match req.account_type.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match AccountType::parse(raw) {
            Ok(a) => a,
            Err(e) => {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": e.to_string()})),
                    )
                        .into_response(),
                    false,
                )
            }
        },
        _ => default_acct,
    };
    if !acct_type.supports_market_kind(target_slot.market_kind) {
        return with_security_headers(
            (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": format!(
                        "Engine {} ({}) is unsupported on {} (fail-closed; never routed to mainnet dapi)",
                        target_slot.engine_id,
                        market_kind_label(target_slot.market_kind),
                        acct_type.as_str()
                    )
                })),
            )
                .into_response(),
            false,
        );
    }
    let creds = match ZeroizedCredentials::new(req.api_key, req.api_secret) {
        Ok(c) => c,
        Err(e) => {
            return with_security_headers(
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({"error": e.to_string()})),
                )
                    .into_response(),
                false,
            )
        }
    };

    // Validate ALL optional tuning overrides on a CLONE before touching live engine config or SQLite capital!
    let candidate_cfg = {
        let eng = target_slot.engine.lock().expect("engine mutex");
        if let Err(err) = validate_model_controls(
            &eng,
            req.base_order_qty,
            req.auto_min_notional,
            req.min_notional_usdc,
            req.tp_mode.as_deref(),
            req.tp_net_pct,
        ) {
            return with_security_headers(err.into_response(), false);
        }
        let mut cfg = eng.config.clone();
        if let Some(sym) = req
            .symbol
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let requested = sym.to_ascii_uppercase();
            if requested != cfg.symbol {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "error": format!(
                                "Market streams & filters for {} are bound to symbol {}; switch engine or restart with --symbol {requested}",
                                target_slot.engine_id, cfg.symbol
                            )
                        })),
                    )
                        .into_response(),
                    false,
                );
            }
        }
        if let Some(v) = req.zone_low {
            if !v.is_finite() || v <= 0.0 {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "zone_low must be finite and positive"})),
                    )
                        .into_response(),
                    false,
                );
            }
            if let Ok(d) = Decimal::from_str(&format!("{v:.2}")) {
                cfg.zone_low = d;
            }
        }
        if let Some(v) = req.zone_high {
            if !v.is_finite() || v <= 0.0 {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "zone_high must be finite and positive"})),
                    )
                        .into_response(),
                    false,
                );
            }
            if let Ok(d) = Decimal::from_str(&format!("{v:.2}")) {
                cfg.zone_high = d;
            }
        }
        if cfg.zone_low >= cfg.zone_high {
            return with_security_headers(
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": format!(
                            "Invalid zone bounds: zone_low ({}) must be strictly less than zone_high ({})",
                            cfg.zone_low, cfg.zone_high
                        )
                    })),
                )
                    .into_response(),
                false,
            );
        }
        if let Some(v) = req.max_open_qty.filter(|v| v.is_finite() && *v > 0.0) {
            if let Ok(d) = Decimal::from_str(&format!("{v:.6}")) {
                cfg.max_open_qty = d;
            }
        }
        let (next_mult, next_max_ord) = match validate_size_multiplier_for_engine(
            &eng,
            req.size_multiplier,
            cfg.max_open_qty,
        ) {
            Ok(pair) => pair,
            Err(err) => return with_security_headers(err.into_response(), false),
        };
        cfg.size_multiplier = next_mult;
        cfg.max_order_qty = next_max_ord;
        if let Some(v) = req.base_order_qty.filter(|v| v.is_finite() && *v > 0.0) {
            if let Ok(d) = Decimal::from_str(&format!("{v:.6}")) {
                cfg.base_order_qty = d;
            }
        }
        if let Some(max_ord) = cfg.max_order_qty.filter(|_| cfg.size_spec.is_none()) {
            if cfg.base_order_qty > max_ord {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "error": format!(
                                "base_order_qty ({}) exceeds max_order_qty cap ({max_ord})",
                                cfg.base_order_qty
                            )
                        })),
                    )
                        .into_response(),
                    false,
                );
            }
        }
        if let Some(v) = req.auto_min_notional {
            cfg.auto_min_notional = v;
        }
        if let Some(v) = req.min_notional_usdc.filter(|v| v.is_finite() && *v > 0.0) {
            if let Ok(d) = Decimal::from_str(&format!("{v:.2}")) {
                cfg.min_notional_usdc = d;
            }
        }
        if let Some(ref m) = req.tp_mode {
            cfg.tp_mode = if m.eq_ignore_ascii_case("fixed") {
                TpMode::Fixed
            } else {
                TpMode::NetDyn
            };
        }
        if let Some(v) = req.tp_net_pct.filter(|v| v.is_finite() && *v > 0.0) {
            if let Ok(d) = Decimal::from_str(&format!("{v:.4}")) {
                cfg.tp_net_pct = d;
            }
        }
        if let Some(v) = req.tp_fee_buffer_pct.filter(|v| v.is_finite() && *v >= 0.0) {
            if let Ok(d) = Decimal::from_str(&format!("{v:.4}")) {
                cfg.tp_fee_buffer_pct = d;
            }
        }
        if let Some(v) = req
            .poll_interval_sec
            .filter(|v| v.is_finite() && *v >= 0.15)
        {
            cfg.poll_interval_sec = v.min(10.0);
        }
        cfg
    };

    if state.engines.iter().any(|slot| {
        let eng = slot.engine.lock().expect("engine mutex");
        eng.config.mode.sends_live_orders() && eng.telemetry.running
    }) {
        return control_error(
            StatusCode::CONFLICT,
            "บัญชีใช้ร่วมกันทุกบอท หยุดบอทที่กำลังรันก่อนเปลี่ยนบัญชี",
        );
    }

    // Per-slot isolated preflight BEFORE mutating config, ledger capital, or aborting any active User WS!
    // Preflight `target_slot` FIRST: if it fails -> fail closed with 400 and ZERO state mutation or
    // secondary venue calls. Only after `target_slot` succeeds do we preflight secondary slots,
    // isolating any secondary CM failure (or Testnet unsupported market) strictly to that slot!
    let mut ordered_indices: Vec<usize> = Vec::with_capacity(state.engines.len());
    if let Some(target_idx) = state
        .engines
        .iter()
        .position(|s| s.engine_id == target_slot.engine_id)
    {
        ordered_indices.push(target_idx);
        for idx in 0..state.engines.len() {
            if idx != target_idx {
                ordered_indices.push(idx);
            }
        }
    } else {
        ordered_indices.extend(0..state.engines.len());
    }

    let mut prepared_by_idx: Vec<Option<PreparedLoginSlot>> =
        (0..state.engines.len()).map(|_| None).collect();

    for idx in ordered_indices {
        let slot = &state.engines[idx];
        let is_target = slot.engine_id == target_slot.engine_id;
        let slot_acct = slot.effective_account_type(acct_type);

        if !acct_type.supports_market_kind(slot.market_kind) {
            let reason = format!(
                "Market {} unsupported on {} (fail-closed; never routed to mainnet dapi)",
                market_kind_label(slot.market_kind),
                acct_type.as_str()
            );
            warn!(engine_id = %slot.engine_id, "{reason}");
            prepared_by_idx[idx] = Some(PreparedLoginSlot {
                slot: Arc::clone(slot),
                outcome: SlotPreflightOutcome::Failed {
                    account_type: slot_acct,
                    error: reason,
                },
            });
            continue;
        }

        let (prefix, sends_live) = {
            let eng = slot.engine.lock().expect("engine mutex");
            (
                eng.config.client_prefix.clone(),
                eng.config.mode.sends_live_orders(),
            )
        };
        let custom_ep = slot
            .custom_endpoints
            .lock()
            .expect("custom endpoints mutex")
            .clone();
        let client_res = match custom_ep {
            Some(ep) => BinanceClient::with_endpoints(slot_acct, ep, prefix, Some(creds.clone())),
            None => BinanceClient::new_signed(slot_acct, prefix, creds.clone()),
        };
        let client = match client_res {
            Ok(c) => Arc::new(c),
            Err(e) => {
                if is_target {
                    return with_security_headers(
                        (
                            StatusCode::BAD_REQUEST,
                            Json(json!({"error": e.to_string()})),
                        )
                            .into_response(),
                        false,
                    );
                }
                prepared_by_idx[idx] = Some(PreparedLoginSlot {
                    slot: Arc::clone(slot),
                    outcome: SlotPreflightOutcome::Failed {
                        account_type: slot_acct,
                        error: e.to_string(),
                    },
                });
                continue;
            }
        };

        if sends_live {
            if let Err(err) = client.sync_server_time(0).await {
                warn!(engine_id = %slot.engine_id, "sync_server_time warning on login: {err}");
            }
            let now_ms = Utc::now().timestamp_millis();
            match reconcile_with_venue(&slot.engine, client.as_ref(), now_ms).await {
                Ok(report) => {
                    prepared_by_idx[idx] = Some(PreparedLoginSlot {
                        slot: Arc::clone(slot),
                        outcome: SlotPreflightOutcome::Ready {
                            account_type: slot_acct,
                            client,
                            sends_live,
                            report: Some(report),
                        },
                    });
                }
                Err(err) => {
                    warn!(engine_id = %slot.engine_id, is_target, "Initial login reconcile failed: {err}");
                    if is_target {
                        return with_security_headers(
                            (
                                StatusCode::BAD_REQUEST,
                                Json(json!({"error": format!("{}: {err}", slot.engine_id)})),
                            )
                                .into_response(),
                            false,
                        );
                    }
                    prepared_by_idx[idx] = Some(PreparedLoginSlot {
                        slot: Arc::clone(slot),
                        outcome: SlotPreflightOutcome::Failed {
                            account_type: slot_acct,
                            error: err,
                        },
                    });
                }
            }
        } else {
            prepared_by_idx[idx] = Some(PreparedLoginSlot {
                slot: Arc::clone(slot),
                outcome: SlotPreflightOutcome::Ready {
                    account_type: slot_acct,
                    client,
                    sends_live,
                    report: None,
                },
            });
        }
    }
    let prepared: Vec<PreparedLoginSlot> = prepared_by_idx.into_iter().flatten().collect();

    // Group healthy live slots by `user_ws_base` and validate ALL `UserWsDemuxer` route
    // registrations BEFORE aborting any existing User WS or spawning any background task!
    let mut ws_groups: BTreeMap<String, Vec<WsGroupMember>> = BTreeMap::new();
    for item in &prepared {
        if let SlotPreflightOutcome::Ready {
            client,
            sends_live: true,
            ..
        } = &item.outcome
        {
            ws_groups
                .entry(client.endpoints().user_ws_base.clone())
                .or_default()
                .push((Arc::clone(&item.slot), Arc::clone(client)));
        }
    }

    let mut validated_groups: Vec<ValidatedWsGroup> = Vec::with_capacity(ws_groups.len());
    for (_ws_base, members) in ws_groups {
        let ws_client = Arc::clone(&members[0].1);
        let demux = UserWsDemuxer::new();
        let mut routes: Vec<WsRouteEntry> = Vec::with_capacity(members.len());
        for (slot, cli) in members {
            let (sym, pfx) = {
                let eng = slot.engine.lock().expect("engine mutex");
                (eng.config.symbol.clone(), eng.config.client_prefix.clone())
            };
            let rx = match demux.subscribe(&sym, &pfx, 128) {
                Ok(rx) => rx,
                Err(e) => {
                    return with_security_headers(
                        (
                            StatusCode::BAD_REQUEST,
                            Json(json!({"error": e.to_string()})),
                        )
                            .into_response(),
                        false,
                    );
                }
            };
            routes.push((slot, cli, rx));
        }
        validated_groups.push(ValidatedWsGroup {
            ws_client,
            demux,
            routes,
        });
    }

    // === COMMIT PHASE (all validations & preflight succeeded) ===
    // 1. Commit validated config overrides & optional capital adjustment on target_slot.
    {
        let mut eng = target_slot.engine.lock().expect("engine mutex");
        if let Err(error) = eng.save_settings(&candidate_cfg) {
            return control_error(StatusCode::CONFLICT, &error);
        }
        eng.portfolio_book.invalidate();
        eng.config = candidate_cfg;
        if eng.config.is_eth_bot() {
            eng.portfolio_book.register_eth_ledger(
                &eng.exposure_key,
                Arc::clone(&eng.ledger),
                eng.config.zone_low,
            );
        }
        if let Some(cap) = req
            .initial_capital_usdc
            .filter(|v| v.is_finite() && *v >= 1.0)
        {
            let cur = eng
                .ledger
                .get_capital_base_usdc()
                .unwrap_or(eng.config.initial_capital_usdc);
            if (cap - cur).abs() >= 0.01 {
                let _ = eng.ledger.adjust_capital(cap, "set", "login_config", None);
            }
        }
        eng.refresh_dynamic_tp();
    }

    // 2. Replace previous User Data Stream with validated shared PAPI demuxer stream(s).
    if let Some(prev) = state.user_ws_handle.lock().expect("user_ws mutex").take() {
        prev.abort();
    }

    let mut ws_close_clients: Vec<Arc<BinanceClient>> = Vec::with_capacity(validated_groups.len());
    if !validated_groups.is_empty() {
        let mut group_guards: Vec<AbortOnDrop> = Vec::with_capacity(validated_groups.len());
        for group in validated_groups {
            ws_close_clients.push(Arc::clone(&group.ws_client));
            let ws_task = AbortOnDrop(spawn_shared_user_data_stream(group.ws_client, group.demux));
            let routes = group.routes;
            let group_coordinator = tokio::spawn(async move {
                let _ws_guard = ws_task;
                let mut child_guards: Vec<AbortOnDrop> = Vec::with_capacity(routes.len());
                for (slot, disp_client, mut rx) in routes {
                    let handle = tokio::spawn(async move {
                        while let Some(ev) = rx.recv().await {
                            let now_ms = Utc::now().timestamp_millis();
                            if let Err(err) = handle_live_user_ws_event(
                                &slot.engine,
                                disp_client.as_ref(),
                                ev,
                                now_ms,
                            )
                            .await
                            {
                                warn!(engine_id = %slot.engine_id, "User WS event handling error: {err}");
                            }
                        }
                    });
                    child_guards.push(AbortOnDrop(handle));
                }
                std::future::pending::<()>().await;
                drop(child_guards);
            });
            group_guards.push(AbortOnDrop(group_coordinator));
        }

        let master = tokio::spawn(async move {
            let _guards = group_guards;
            std::future::pending::<()>().await;
        });
        *state.user_ws_handle.lock().expect("user_ws mutex") = Some(master);
    }

    // 3. Commit per-slot clients, caches, isolated secondary errors, and audit events.
    let session_utc = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    *state.account_type.lock().expect("acct mutex") = acct_type;
    *state.session_started_utc.lock().expect("sess mutex") = session_utc;
    *state.user_ws_clients.lock().expect("user_ws_clients mutex") = ws_close_clients;

    let mut login_results: Vec<Value> = Vec::with_capacity(prepared.len());
    for (idx, item) in prepared.into_iter().enumerate() {
        let slot = item.slot;
        match item.outcome {
            SlotPreflightOutcome::Ready {
                account_type: slot_acct,
                client,
                report: rep_opt,
                ..
            } => {
                *slot.account_type.lock().expect("acct mutex") = slot_acct;
                *slot.signed_client.lock().expect("client mutex") = Some(Arc::clone(&client));
                if let Some(rep) = rep_opt {
                    slot.update_exchange_cache(rep.account.clone(), rep.owned_open_orders.clone());
                    if idx == 0 {
                        state.update_exchange_cache(rep.account, rep.owned_open_orders);
                    }
                }
                if idx == 0 {
                    *state.signed_client.lock().expect("client mutex") = Some(client);
                }
                {
                    let mut eng = slot.engine.lock().expect("engine mutex");
                    eng.telemetry.last_error.clear();
                    eng.buy_cancel_errors.clear();
                    let _ = eng.ledger.log_event(
                        "INFO",
                        "LOGIN_OK",
                        &format!("Rust RAM-only zeroized login ({})", slot_acct.as_str()),
                    );
                }
                login_results.push(json!({
                    "engine_id": slot.engine_id,
                    "status": "OK",
                    "account_type": slot_acct.as_str(),
                }));
            }
            SlotPreflightOutcome::Failed {
                account_type: slot_acct,
                error,
            } => {
                *slot.account_type.lock().expect("acct mutex") = slot_acct;
                let _ = slot.signed_client.lock().expect("client mutex").take();
                *slot.cached_account.lock().expect("acct cache mutex") = None;
                slot.cached_open_orders
                    .lock()
                    .expect("orders cache mutex")
                    .clear();
                if idx == 0 {
                    let _ = state.signed_client.lock().expect("client mutex").take();
                }
                {
                    let mut eng = slot.engine.lock().expect("engine mutex");
                    eng.stop();
                    eng.telemetry.user_ws_connected = false;
                    eng.telemetry.last_error = format!("Secondary login skipped/failed: {error}");
                    let _ = eng.ledger.log_event(
                        "WARN",
                        "LOGIN_SECONDARY_FAILED",
                        &format!("Secondary engine login failed/skipped: {error}"),
                    );
                }
                login_results.push(json!({
                    "engine_id": slot.engine_id,
                    "status": "ERROR",
                    "account_type": slot_acct.as_str(),
                    "error": error,
                }));
            }
        }
    }

    let mut snap = state.snapshot_json_for(&target_slot);
    if let Some(obj) = snap.as_object_mut() {
        obj.insert("login_results".into(), Value::Array(login_results));
    }
    with_security_headers((StatusCode::OK, Json(snap)).into_response(), false)
}

async fn post_logout(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let body_engine = match parse_optional_engine_body(&body) {
        Ok(id) => id,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let target_slot = match state.resolve_slot(q.engine.as_deref(), body_engine.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };

    // Serialize login & logout so no concurrent login can resurrect credentials during logout.
    let _session_guard = state.session_lock.lock().await;

    // STEP 1 (Synchronous — ZERO awaits before completion!):
    // Immediately stop EVERY engine and revoke EVERY signed_client so background execution loops
    // can submit ZERO orders while listenKey cleanup runs over the network.
    let mut dropped_clients: Vec<Arc<BinanceClient>> = Vec::with_capacity(state.engines.len());
    for slot in &state.engines {
        {
            let mut eng = slot.engine.lock().expect("engine mutex");
            eng.stop();
            eng.portfolio_book.invalidate();
            eng.last_account_ms = 0;
            eng.telemetry.user_ws_connected = false;
            let _ = eng
                .ledger
                .log_event("INFO", "LOGOUT", "Zeroized RAM API credentials cleared");
        }
        if let Some(cli) = slot.signed_client.lock().expect("client mutex").take() {
            dropped_clients.push(cli);
        }
        *slot.cached_account.lock().expect("acct cache mutex") = None;
        slot.cached_open_orders
            .lock()
            .expect("orders cache mutex")
            .clear();
    }
    let primary_old = state.signed_client.lock().expect("client mutex").take();
    *state.cached_account.lock().expect("acct cache mutex") = None;
    state
        .cached_open_orders
        .lock()
        .expect("orders cache mutex")
        .clear();
    *state.session_started_utc.lock().expect("sess mutex") = String::new();

    // STEP 2: Abort shared User Data Stream immediately.
    if let Some(h) = state.user_ws_handle.lock().expect("user_ws mutex").take() {
        h.abort();
    }

    // STEP 3: Best-effort bounded listenKey closure before dropping & zeroizing credentials.
    let ws_clients =
        std::mem::take(&mut *state.user_ws_clients.lock().expect("user_ws_clients mutex"));
    if ws_clients.is_empty() {
        if let Some(cli) = primary_old {
            let _ = tokio::time::timeout(Duration::from_secs(3), cli.close_listen_key()).await;
            drop(cli);
        }
    } else {
        for cli in ws_clients {
            let _ = tokio::time::timeout(Duration::from_secs(3), cli.close_listen_key()).await;
            drop(cli);
        }
        drop(primary_old);
    }
    drop(dropped_clients);

    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&target_slot))).into_response(),
        false,
    )
}

fn control_error(status: StatusCode, message: &str) -> Response {
    with_security_headers(
        (status, Json(json!({"error":message}))).into_response(),
        false,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewEthBot {
    engine_id: String,
    model: String,
    max_open_qty: f64,
    initial_capital_usdc: f64,
}

/// Allocate an existing warm slot, leaving all signed sessions and running flags untouched.
async fn post_eth_bot(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: NewEthBot = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    if req.engine_id.trim().is_empty() {
        return control_error(StatusCode::BAD_REQUEST, "ระบุบอท ETH ที่ต้องการเพิ่ม");
    }
    let slot = match state.resolve_slot(q.engine.as_deref(), Some(&req.engine_id)) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let Some(model) = StrategyModel::parse(&req.model) else {
        return control_error(StatusCode::BAD_REQUEST, "เลือกโมเดล ETH ที่รองรับ");
    };
    let Ok(cap) = Decimal::from_str(&req.max_open_qty.to_string()) else {
        return control_error(StatusCode::BAD_REQUEST, "เพดาน ETH ไม่ถูกต้อง");
    };
    let capital = req.initial_capital_usdc;
    if cap <= Decimal::ZERO
        || !capital.is_finite()
        || capital < 1.0
        || Decimal::from_str(&capital.to_string()).map_or(true, |d| d.normalize().scale() > 2)
    {
        return control_error(
            StatusCode::BAD_REQUEST,
            "กรอกเพดาน ETH และทุนอ้างอิงอย่างน้อย 1 USDC",
        );
    }
    let _session_guard = state.session_lock.lock().await;
    let live = {
        let eng = slot.engine.lock().expect("engine mutex");
        if eng.is_configured() || !eng.config.is_extra_eth() {
            return control_error(StatusCode::CONFLICT, "ช่องนี้มีบอทอยู่แล้ว กรุณาเลือกช่องว่าง");
        }
        let step = eng.filters.step_size;
        if step <= Decimal::ZERO
            || cap % step != Decimal::ZERO
            || cap < eng.filters.min_qty
            || model.model_order_range().is_some_and(|r| cap < *r.start())
        {
            return control_error(
                StatusCode::BAD_REQUEST,
                "เพดานไม่ตรงขั้นขนาดสัญญา หรือต่ำกว่าขนาดไม้ขั้นต่ำของโมเดล",
            );
        }
        eng.config.mode.sends_live_orders()
    };
    let client = slot.signed_client.lock().expect("client mutex").clone();
    if let Some(cli) = client.filter(|_| live) {
        match cli.fetch_owned_open_orders("ETHUSDC").await {
            Ok(orders) if orders.is_empty() => (),
            Ok(_) => return control_error(StatusCode::CONFLICT, "พบคำสั่งเดิมในช่องนี้ กรุณาตรวจสอบก่อน"),
            Err(_) => return control_error(StatusCode::BAD_GATEWAY, "ตรวจสอบคำสั่งของบอทใหม่ไม่ได้"),
        }
    }
    let primary_eth_o12 = {
        let primary = state.primary_slot();
        let eng = primary.engine.lock().expect("engine mutex");
        eng.config
            .is_eth_bot()
            .then_some(eng.config.max_portfolio_loss_usd)
    };
    {
        let mut eng = slot.engine.lock().expect("engine mutex");
        if let Err(e) = eng.configure_eth_bot(model, cap, capital) {
            return control_error(StatusCode::CONFLICT, &e);
        }
        if let Some(o12) = primary_eth_o12 {
            eng.config.max_portfolio_loss_usd = o12;
        }
    }
    state.portfolio.register_legacy_slot_allocation(&slot);
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RetireEthBotReq {
    engine_id: String,
}

/// Safely archive and recycle a configured secondary ETH slot (`eth_02..eth_08`) back into an
/// unused spare slot. Fail-closed: forbids primary/SOL slots, running bots, active local lots,
/// and (in Live/Canary) unauthenticated sessions or resting Binance open orders.
async fn post_retire_eth_bot(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: RetireEthBotReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    if req.engine_id.trim().is_empty() {
        return control_error(StatusCode::BAD_REQUEST, "ระบุบอท ETH ที่ต้องการปลดระวาง");
    }
    let slot = match state.resolve_slot(q.engine.as_deref(), Some(&req.engine_id)) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    let book = {
        let eng = slot.engine.lock().expect("engine mutex");
        Arc::clone(&eng.portfolio_book)
    };
    let _entry_guard = book.entry_gate.lock().await;

    let (sends_live, symbol) = {
        let eng = slot.engine.lock().expect("engine mutex");
        if !eng.config.is_extra_eth() {
            return control_error(
                StatusCode::BAD_REQUEST,
                "ไม่สามารถปลดระวางบอทหลักได้ (ปลดระวางได้เฉพาะบอท ETH สำรอง)",
            );
        }
        if !eng.is_configured() {
            return control_error(
                StatusCode::CONFLICT,
                "บอท ETH ช่องนี้ยังไม่ได้ตั้งค่า หรือถูกปลดระวางไปแล้ว",
            );
        }
        if eng.telemetry.running {
            return control_error(StatusCode::CONFLICT, "กรุณาหยุดบอทก่อนปลดระวาง");
        }
        match eng.ledger.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ])) {
            Ok(lots) if lots.is_empty() => (),
            Ok(lots) => {
                return control_error(
                    StatusCode::CONFLICT,
                    &format!(
                        "ยังมีออเดอร์หรือโพซิชันค้างอยู่ {} รายการ กรุณาปิดหรือยกเลิกให้หมดก่อนปลดระวาง",
                        lots.len()
                    ),
                );
            }
            Err(_) => {
                return control_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ไม่สามารถตรวจสอบรายการค้างในฐานข้อมูลของบอทได้",
                );
            }
        }
        (
            eng.config.mode.sends_live_orders(),
            eng.config.symbol.clone(),
        )
    };

    if sends_live {
        let client_opt = slot.signed_client.lock().expect("client mutex").clone();
        let Some(cli) = client_opt else {
            return control_error(
                StatusCode::UNAUTHORIZED,
                "กรุณาเชื่อมต่อ API Key ก่อนปลดระวางบอท เพื่อยืนยันว่าไม่มีออเดอร์ค้างบน Binance",
            );
        };
        match cli.fetch_owned_open_orders(&symbol).await {
            Ok(orders) if orders.is_empty() => (),
            Ok(orders) => {
                return control_error(
                    StatusCode::CONFLICT,
                    &format!(
                        "พบออเดอร์ของบอทนี้ค้างอยู่บน Binance {} รายการ กรุณายกเลิกก่อนปลดระวาง",
                        orders.len()
                    ),
                );
            }
            Err(_) => {
                return control_error(
                    StatusCode::BAD_GATEWAY,
                    "ตรวจสอบออเดอร์บน Binance ไม่สำเร็จ จึงยังไม่ปลดระวางเพื่อความปลอดภัย",
                );
            }
        }
    }

    let backup_path = {
        let mut eng = slot.engine.lock().expect("engine mutex");
        match eng.retire_eth_bot(&slot.engine_id) {
            Ok(path) => path,
            Err(err) => return control_error(StatusCode::CONFLICT, &err),
        }
    };
    let _ = state
        .portfolio
        .record_archived_slot(&slot.engine_id, &backup_path);
    slot.cached_open_orders
        .lock()
        .expect("orders cache mutex")
        .clear();

    let backup_file = backup_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string();
    let primary_slot = state.primary_slot();
    let payload = json!({
        "retired_engine_id": slot.engine_id,
        "backup_file": backup_file,
        "backup_path": backup_path.display().to_string(),
        "state": state.snapshot_json_for(&primary_slot),
    });
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

async fn post_start(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let body_engine = match parse_optional_engine_body(&body) {
        Ok(id) => id,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), body_engine.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    // Do not queue a stale Start across a login or strategy change. Stop stays immediate.
    let Ok(_session_guard) = state.session_lock.try_lock() else {
        return with_security_headers(
            (
                StatusCode::CONFLICT,
                Json(
                    json!({"error": "Session or settings are changing. Refresh before starting."}),
                ),
            )
                .into_response(),
            false,
        );
    };
    {
        let mut eng = slot.engine.lock().expect("engine mutex");
        if eng.config.mode.sends_live_orders()
            && slot.signed_client.lock().expect("client mutex").is_none()
        {
            return with_security_headers(
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error": "API login required before starting live/canary mode"})),
                )
                    .into_response(),
                false,
            );
        }
        eng.telemetry.running = true;
        eng.clear_resolved_tp_errors();
        eng.clear_resolved_buy_errors();
        if eng.telemetry.last_error.starts_with("Failed to cancel ")
            || eng.telemetry.last_error.starts_with("BUY cancel failed")
            || eng
                .telemetry
                .last_error
                .starts_with("fetch_owned_open_orders failed")
            || eng.telemetry.last_error.starts_with("Partial BUY ")
        {
            eng.telemetry.last_error.clear();
        }
    }
    let drain_now = slot.engine.lock().expect("engine mutex").config.drain_only;
    state
        .portfolio
        .sync_slot_run_state(&slot.engine_id, true, drain_now);
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

async fn post_stop(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let body_engine = match parse_optional_engine_body(&body) {
        Ok(id) => id,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), body_engine.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };

    // STEP 1 (Synchronous BEFORE any .await!): set running=false immediately regardless of network.
    let (mode, drain_now) = {
        let mut eng = slot.engine.lock().expect("engine mutex");
        eng.stop();
        (eng.config.mode, eng.config.drain_only)
    };
    state
        .portfolio
        .sync_slot_run_state(&slot.engine_id, false, drain_now);

    // STEP 2: Cancel resting owned BUY limit orders (MANAGED_ONLY, BUY only — NEVER touch TP SELLs).
    let stop_cancel = if mode.sends_live_orders() {
        let client_opt = slot.signed_client.lock().expect("client mutex").clone();
        if let Some(cli) = client_opt {
            let now_ms = Utc::now().timestamp_millis();
            let report =
                cancel_open_buys_on_stop_with_venue(&slot.engine, cli.as_ref(), now_ms).await;
            let same_session = slot
                .signed_client
                .lock()
                .expect("client mutex")
                .as_ref()
                .is_some_and(|cur| Arc::ptr_eq(cur, &cli));
            if same_session {
                let now_after = Utc::now().timestamp_millis();
                if let Ok(rep) = reconcile_with_venue(&slot.engine, cli.as_ref(), now_after).await {
                    let still_same = slot
                        .signed_client
                        .lock()
                        .expect("client mutex")
                        .as_ref()
                        .is_some_and(|cur| Arc::ptr_eq(cur, &cli));
                    if still_same {
                        slot.update_exchange_cache(
                            rep.account.clone(),
                            rep.owned_open_orders.clone(),
                        );
                        if slot.engine_id == state.primary_engine_id {
                            state.update_exchange_cache(rep.account, rep.owned_open_orders);
                        }
                    }
                }
            }
            if report.failed_buys > 0 || report.error.is_some() {
                let msg = report.error.clone().unwrap_or_else(|| {
                    format!(
                        "Failed to cancel {} BUY order(s) on manual stop",
                        report.failed_buys
                    )
                });
                let mut eng = slot.engine.lock().expect("engine mutex");
                eng.telemetry.last_error = msg;
            } else {
                let mut eng = slot.engine.lock().expect("engine mutex");
                eng.clear_resolved_buy_errors();
                if eng.telemetry.last_error.starts_with("Failed to cancel ")
                    || eng.telemetry.last_error.starts_with("BUY cancel failed")
                    || eng
                        .telemetry
                        .last_error
                        .starts_with("fetch_owned_open_orders failed")
                    || eng.telemetry.last_error.starts_with("Partial BUY ")
                {
                    eng.telemetry.last_error.clear();
                }
            }
            report
        } else {
            StopCancelReport::default()
        }
    } else if mode == ExecutionMode::Paper {
        let eng = slot.engine.lock().expect("engine mutex");
        let open_buys = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap_or_default();
        let mut canceled_buys = 0usize;
        for lot in open_buys {
            if eng.ledger.mark_buy_canceled(lot.lot_id).is_ok() {
                canceled_buys += 1;
                let _ = eng.ledger.log_event(
                    "INFO",
                    "PAPER_BUY_CANCELED",
                    &format!("Canceled paper BUY {} (MANUAL_STOP)", lot.client_buy_id),
                );
            }
        }
        StopCancelReport {
            canceled_buys,
            partial_filled_buys: 0,
            failed_buys: 0,
            error: None,
        }
    } else {
        // ExecutionMode::Shadow — strictly read-only, zero ledger mutation.
        StopCancelReport::default()
    };

    let mut snap = state.snapshot_json_for(&slot);
    if let Some(obj) = snap.as_object_mut() {
        obj.insert(
            "stop_cancel".into(),
            serde_json::to_value(&stop_cancel).unwrap_or_else(|_| json!({})),
        );
    }
    with_security_headers((StatusCode::OK, Json(snap)).into_response(), false)
}

#[derive(Deserialize)]
struct ModelReq {
    engine_id: Option<String>,
    model: String,
}

/// Switch the strategy model of a (stopped) switchable engine on the SAME portfolio.
async fn post_model(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: ModelReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), req.engine_id.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let Some(model) = StrategyModel::parse(&req.model) else {
        let choices = StrategyModel::ALL.map(StrategyModel::label).join(", ");
        return with_security_headers(
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": format!("unknown model {:?}; choose {choices}", req.model)})),
            )
                .into_response(),
            false,
        );
    };
    let _session_guard = state.session_lock.lock().await;
    let res = slot
        .engine
        .lock()
        .expect("engine mutex")
        .switch_model(model);
    if let Err(e) = res {
        return with_security_headers(
            (StatusCode::CONFLICT, Json(json!({"error": e}))).into_response(),
            false,
        );
    }
    state.portfolio.sync_slot_model(&slot.engine_id, model);
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

#[derive(Deserialize)]
struct SpeedReq {
    engine_id: Option<String>,
    poll_interval_sec: Option<f64>,
}

async fn post_speed(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: SpeedReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), req.engine_id.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    let sec = req.poll_interval_sec.unwrap_or(0.5).clamp(0.15, 10.0);
    {
        let mut eng = slot.engine.lock().expect("engine mutex");
        let mut next = eng.config.clone();
        next.poll_interval_sec = sec;
        if let Err(error) = eng.save_settings(&next) {
            return control_error(StatusCode::CONFLICT, &error);
        }
        eng.config = next;
        let _ = eng.ledger.log_event(
            "INFO",
            "SPEED_UPDATED",
            &format!("Execution cadence updated to {sec:.2}s"),
        );
    }
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

#[derive(Deserialize)]
struct SizingReq {
    engine_id: Option<String>,
    auto_min_notional: Option<bool>,
    base_order_qty: Option<f64>,
    min_notional_usdc: Option<f64>,
    tp_mode: Option<String>,
    tp_net_pct: Option<f64>,
    max_open_qty: Option<f64>,
    size_multiplier: Option<f64>,
    zone_low: Option<f64>,
    zone_high: Option<f64>,
    poll_interval_sec: Option<f64>,
}

async fn post_sizing(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: SizingReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), req.engine_id.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    {
        let mut eng = slot.engine.lock().expect("engine mutex");
        if let Err(err) = validate_model_controls(
            &eng,
            req.base_order_qty,
            req.auto_min_notional,
            req.min_notional_usdc,
            req.tp_mode.as_deref(),
            req.tp_net_pct,
        ) {
            return with_security_headers(err.into_response(), false);
        }
        let next_auto_min = req
            .auto_min_notional
            .unwrap_or(eng.config.auto_min_notional);
        let next_base_qty = match req.base_order_qty {
            Some(q_val) if !q_val.is_finite() || q_val <= 0.0 => {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "base_order_qty must be finite and positive"})),
                    )
                        .into_response(),
                    false,
                );
            }
            Some(q_val) => {
                Decimal::from_str(&format!("{q_val:.6}")).unwrap_or(eng.config.base_order_qty)
            }
            None => eng.config.base_order_qty,
        };
        let next_max_open = match req.max_open_qty {
            Some(c_val) if !c_val.is_finite() || c_val <= 0.0 => {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "max_open_qty must be finite and positive"})),
                    )
                        .into_response(),
                    false,
                );
            }
            Some(c_val) => {
                Decimal::from_str(&format!("{c_val:.6}")).unwrap_or(eng.config.max_open_qty)
            }
            None => eng.config.max_open_qty,
        };
        let next_zone_low = match req.zone_low {
            Some(v) if !v.is_finite() || v <= 0.0 => {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "zone_low must be finite and positive"})),
                    )
                        .into_response(),
                    false,
                );
            }
            Some(v) => match Decimal::from_str(&format!("{v:.2}")) {
                Ok(d) if d > Decimal::ZERO => d.normalize(),
                _ => {
                    return with_security_headers(
                        (
                            StatusCode::BAD_REQUEST,
                            Json(json!({"error": "zone_low must be finite and positive"})),
                        )
                            .into_response(),
                        false,
                    );
                }
            },
            None => eng.config.zone_low,
        };
        let next_zone_high = match req.zone_high {
            Some(v) if !v.is_finite() || v <= 0.0 => {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "zone_high must be finite and positive"})),
                    )
                        .into_response(),
                    false,
                );
            }
            Some(v) => match Decimal::from_str(&format!("{v:.2}")) {
                Ok(d) if d > Decimal::ZERO => d.normalize(),
                _ => {
                    return with_security_headers(
                        (
                            StatusCode::BAD_REQUEST,
                            Json(json!({"error": "zone_high must be finite and positive"})),
                        )
                            .into_response(),
                        false,
                    );
                }
            },
            None => eng.config.zone_high,
        };
        if next_zone_low >= next_zone_high {
            return with_security_headers(
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": format!(
                            "Invalid zone bounds: zone_low ({next_zone_low}) must be strictly less than zone_high ({next_zone_high})"
                        )
                    })),
                )
                    .into_response(),
                false,
            );
        }
        let next_poll_sec = match req.poll_interval_sec {
            Some(v) if !v.is_finite() || !(0.15..=10.0).contains(&v) => {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "poll_interval_sec must be between 0.15 and 10.0"})),
                    )
                        .into_response(),
                    false,
                );
            }
            Some(v) => v,
            None => eng.config.poll_interval_sec,
        };
        let (next_size_mult, next_max_order_qty) =
            match validate_size_multiplier_for_engine(&eng, req.size_multiplier, next_max_open) {
                Ok(pair) => pair,
                Err(err) => return with_security_headers(err.into_response(), false),
            };
        if let Some(max_ord) = eng
            .config
            .max_order_qty
            .filter(|_| eng.config.size_spec.is_none())
        {
            if next_base_qty > max_ord {
                return with_security_headers(
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "error": format!(
                                "base_order_qty ({next_base_qty}) exceeds single-order policy cap ({max_ord})"
                            )
                        })),
                    )
                        .into_response(),
                    false,
                );
            }
        }
        if eng.config.size_spec.is_none() && !next_auto_min && next_base_qty > next_max_open {
            return with_security_headers(
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": format!(
                            "base_order_qty ({next_base_qty}) exceeds max_open_qty ({next_max_open})"
                        )
                    })),
                )
                    .into_response(),
                false,
            );
        }

        let mut next = eng.config.clone();
        next.auto_min_notional = next_auto_min;
        next.base_order_qty = next_base_qty;
        next.max_open_qty = next_max_open;
        next.size_multiplier = next_size_mult;
        next.max_order_qty = next_max_order_qty;
        next.zone_low = next_zone_low;
        next.zone_high = next_zone_high;
        next.poll_interval_sec = next_poll_sec;
        if let Some(n) = req.min_notional_usdc.filter(|v| v.is_finite() && *v > 0.0) {
            if let Ok(d) = Decimal::from_str(&format!("{n:.2}")) {
                next.min_notional_usdc = d;
            }
        }
        if let Some(ref m) = req.tp_mode {
            next.tp_mode = if m.eq_ignore_ascii_case("fixed") {
                TpMode::Fixed
            } else {
                TpMode::NetDyn
            };
        }
        if let Some(t) = req.tp_net_pct.filter(|v| v.is_finite() && *v > 0.0) {
            if let Ok(d) = Decimal::from_str(&format!("{t:.4}")) {
                next.tp_net_pct = d;
            }
        }
        if let Err(error) = eng.save_settings(&next) {
            return control_error(StatusCode::CONFLICT, &error);
        }
        let zone_low_changed = next.zone_low != eng.config.zone_low;
        eng.config = next;
        if zone_low_changed && eng.config.is_eth_bot() {
            eng.portfolio_book.register_eth_ledger(
                &eng.exposure_key,
                Arc::clone(&eng.ledger),
                eng.config.zone_low,
            );
            eng.portfolio_book.invalidate();
        }
        eng.refresh_dynamic_tp();
        let _ = eng.ledger.log_event(
            "INFO",
            "SIZING_UPDATED",
            &format!(
                "Sizing/Zone/Speed updated: auto_min={} notional={} base={} cap={} mult={:.1}x zone=[{}..{}] poll={:.2}s tp={:?}",
                eng.config.auto_min_notional,
                eng.config.min_notional_usdc,
                eng.config.base_order_qty,
                eng.config.effective_max_open_qty(),
                eng.config.size_multiplier,
                eng.config.zone_low,
                eng.config.zone_high,
                eng.config.poll_interval_sec,
                eng.config.tp_mode
            ),
        );
    }
    let (sz_max_qty, sz_mult, sz_zlow, sz_zhigh) = {
        let eng = slot.engine.lock().expect("engine mutex");
        (
            eng.config.max_open_qty.to_f64().unwrap_or(0.0),
            eng.config.size_multiplier,
            eng.config.zone_low.to_f64().unwrap_or(0.0),
            eng.config.zone_high.to_f64().unwrap_or(0.0),
        )
    };
    state
        .portfolio
        .sync_legacy_sizing(&slot.engine_id, sz_max_qty, sz_mult, sz_zlow, sz_zhigh);
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

async fn post_cancel_owned(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let body_engine = match parse_optional_engine_body(&body) {
        Ok(id) => id,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), body_engine.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    let sends_live = slot
        .engine
        .lock()
        .expect("engine mutex")
        .config
        .mode
        .sends_live_orders();
    let canceled = if sends_live {
        let client_opt = slot.signed_client.lock().expect("client mutex").clone();
        let Some(cli) = client_opt else {
            return with_security_headers(
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error": "API login required to cancel live/canary orders"})),
                )
                    .into_response(),
                false,
            );
        };
        match cancel_all_owned_with_venue(&slot.engine, cli.as_ref()).await {
            Ok(n) => {
                let now_ms = Utc::now().timestamp_millis();
                if let Ok(rep) = reconcile_with_venue(&slot.engine, cli.as_ref(), now_ms).await {
                    slot.update_exchange_cache(rep.account.clone(), rep.owned_open_orders.clone());
                    if slot.engine_id == state.primary_engine_id {
                        state.update_exchange_cache(rep.account, rep.owned_open_orders);
                    }
                }
                n
            }
            Err(err) => {
                return with_security_headers(
                    (StatusCode::BAD_REQUEST, Json(json!({"error": err}))).into_response(),
                    false,
                )
            }
        }
    } else {
        // Paper / Shadow safe local cancel (zero exchange mutation)
        let eng = slot.engine.lock().expect("engine mutex");
        let open_buys = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap_or_default();
        let mut cnt = 0usize;
        for lot in open_buys {
            if eng.ledger.mark_buy_canceled(lot.lot_id).is_ok() {
                cnt += 1;
            }
        }
        cnt
    };

    let payload = json!({
        "cancel_result": { "canceled_count": canceled },
        "state": state.snapshot_json_for(&slot),
    });
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

async fn post_refresh(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let body_engine = match parse_optional_engine_body(&body) {
        Ok(id) => id,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), body_engine.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    let client_opt = slot.signed_client.lock().expect("client mutex").clone();
    if let Some(cli) = client_opt {
        let now_ms = Utc::now().timestamp_millis();
        match reconcile_with_venue(&slot.engine, cli.as_ref(), now_ms).await {
            Ok(rep) if rep.account.is_some() => {
                slot.update_exchange_cache(rep.account.clone(), rep.owned_open_orders.clone());
                if slot.engine_id == state.primary_engine_id {
                    state.update_exchange_cache(rep.account, rep.owned_open_orders);
                }
            }
            _ => {
                return with_security_headers(
                    (
                        StatusCode::BAD_GATEWAY,
                        Json(json!({"error":"Signed account or order refresh failed"})),
                    )
                        .into_response(),
                    false,
                )
            }
        }
    }
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

#[derive(Deserialize)]
struct CapitalReq {
    engine_id: Option<String>,
    amount_usdc: Option<f64>,
    mode: Option<String>,
    note: Option<String>,
    max_open_qty: Option<f64>,
}

async fn post_capital(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: CapitalReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), req.engine_id.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    let mut cap_res = json!({});
    {
        let mut eng = slot.engine.lock().expect("engine mutex");
        let validated_cap = match req.max_open_qty {
            Some(cap) => {
                if !cap.is_finite() || cap <= 0.0 {
                    return control_error(
                        StatusCode::BAD_REQUEST,
                        "max_open_qty must be finite and positive",
                    );
                }
                let Ok(d) = Decimal::from_str(&format!("{cap:.6}")) else {
                    return control_error(
                        StatusCode::BAD_REQUEST,
                        "max_open_qty must be finite and positive",
                    );
                };
                if d <= Decimal::ZERO {
                    return control_error(
                        StatusCode::BAD_REQUEST,
                        "max_open_qty must be finite and positive",
                    );
                }
                if let Err(err) = validate_size_multiplier_for_engine(&eng, None, d) {
                    return with_security_headers(err.into_response(), false);
                }
                if eng.config.size_spec.is_none()
                    && !eng.config.auto_min_notional
                    && eng.config.base_order_qty > d
                {
                    return control_error(
                        StatusCode::BAD_REQUEST,
                        &format!(
                            "base_order_qty ({}) exceeds max_open_qty ({d})",
                            eng.config.base_order_qty
                        ),
                    );
                }
                Some(d)
            }
            None => None,
        };
        if let Some(amt) = req.amount_usdc {
            match eng.ledger.adjust_capital(
                amt,
                req.mode.as_deref().unwrap_or("add"),
                req.note.as_deref().unwrap_or(""),
                None,
            ) {
                Ok(adj) => cap_res = serde_json::to_value(adj).unwrap_or(json!({})),
                Err(e) => {
                    return with_security_headers(
                        (
                            StatusCode::BAD_REQUEST,
                            Json(json!({"error": e.to_string()})),
                        )
                            .into_response(),
                        false,
                    )
                }
            }
        }
        if let Some(d) = validated_cap {
            let mut next = eng.config.clone();
            next.max_open_qty = d;
            if let Err(error) = eng.save_settings(&next) {
                return control_error(StatusCode::CONFLICT, &error);
            }
            eng.config = next;
            eng.refresh_dynamic_tp();
        }
    }
    let (cap_now_opt, c_max_qty, c_mult, c_zlow, c_zhigh) = {
        let eng = slot.engine.lock().expect("engine mutex");
        (
            eng.ledger.get_capital_base_usdc().ok(),
            eng.config.max_open_qty.to_f64().unwrap_or(0.0),
            eng.config.size_multiplier,
            eng.config.zone_low.to_f64().unwrap_or(0.0),
            eng.config.zone_high.to_f64().unwrap_or(0.0),
        )
    };
    if let Some(cap_now) = cap_now_opt {
        state
            .portfolio
            .sync_legacy_capital(&slot.engine_id, cap_now);
    }
    state
        .portfolio
        .sync_legacy_sizing(&slot.engine_id, c_max_qty, c_mult, c_zlow, c_zhigh);
    let payload = json!({ "capital_result": cap_res, "state": state.snapshot_json_for(&slot) });
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct O12CapReq {
    engine_id: Option<String>,
    max_portfolio_loss_usd: f64,
}

/// Update the O12 worst-case loss budget (`max_portfolio_loss_usd`).
///
/// For ETH bots (`shared_eth`), persists on the primary ETH ledger as the single source of truth
/// and synchronizes every ETH slot atomically under `session_lock`. For standalone markets (SOL),
/// persists and updates only that slot.
async fn post_o12(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: O12CapReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), req.engine_id.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    if !req.max_portfolio_loss_usd.is_finite() {
        return control_error(
            StatusCode::BAD_REQUEST,
            "max_portfolio_loss_usd must be finite and positive",
        );
    }
    let parsed = match Decimal::from_str(&req.max_portfolio_loss_usd.to_string())
        .map_err(|_| "max_portfolio_loss_usd must be finite and positive".to_string())
        .and_then(validate_o12_loss_cap)
    {
        Ok(d) => d,
        Err(msg) => return control_error(StatusCode::BAD_REQUEST, &msg),
    };
    let _session_guard = state.session_lock.lock().await;
    let is_eth = {
        let eng = slot.engine.lock().expect("engine mutex");
        eng.config.is_eth_bot()
    };
    if is_eth {
        let Some(primary_eth) = state.engines.iter().find(|s| {
            let e = s.engine.lock().expect("engine mutex");
            e.config.is_eth_bot() && !e.config.is_extra_eth()
        }) else {
            return control_error(StatusCode::CONFLICT, "Primary ETH ledger not found");
        };
        let (prev_cap, saved_cap) = {
            let mut eng = primary_eth.engine.lock().expect("engine mutex");
            let prev = eng.config.max_portfolio_loss_usd;
            let saved = match eng.save_o12_loss_cap(parsed) {
                Ok(v) => v,
                Err(error) => return control_error(StatusCode::CONFLICT, &error),
            };
            let _ = eng.ledger.log_event(
                "INFO",
                "O12_CAP_UPDATED",
                &format!(
                    "Shared ETH O12 loss cap updated: ${prev} -> ${saved} (triggered from {})",
                    slot.engine_id
                ),
            );
            (prev, saved)
        };
        for other in &state.engines {
            if other.engine_id == primary_eth.engine_id {
                continue;
            }
            let mut eng = other.engine.lock().expect("engine mutex");
            if eng.config.is_eth_bot() {
                eng.config.max_portfolio_loss_usd = saved_cap;
                if other.engine_id == slot.engine_id {
                    let _ = eng.ledger.log_event(
                        "INFO",
                        "O12_CAP_UPDATED",
                        &format!("Shared ETH O12 loss cap updated: ${prev_cap} -> ${saved_cap}"),
                    );
                }
            }
        }
    } else {
        let mut eng = slot.engine.lock().expect("engine mutex");
        let prev = eng.config.max_portfolio_loss_usd;
        let saved = match eng.save_o12_loss_cap(parsed) {
            Ok(v) => v,
            Err(error) => return control_error(StatusCode::CONFLICT, &error),
        };
        let _ = eng.ledger.log_event(
            "INFO",
            "O12_CAP_UPDATED",
            &format!(
                "O12 loss cap updated ({}): ${prev} -> ${saved}",
                eng.config.symbol
            ),
        );
    }
    if let Some(saved_f) = parsed.to_f64() {
        state
            .portfolio
            .sync_legacy_o12(&state.engines, &slot.engine_id, saved_f);
    }
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

#[derive(Deserialize)]
struct KillSwitchReq {
    engine_id: Option<String>,
    state: KillSwitchState,
    reason: Option<String>,
}

async fn post_kill_switch(
    State(state): State<Arc<AppState>>,
    Query(q): Query<EngineQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: KillSwitchReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let slot = match state.configured_slot(q.engine.as_deref(), req.engine_id.as_deref()) {
        Ok(s) => s,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    if let Err(error) = slot
        .engine
        .lock()
        .expect("engine mutex")
        .set_manual_kill_switch(req.state, req.reason.as_deref().unwrap_or("manual_api"))
    {
        return control_error(StatusCode::CONFLICT, &error);
    }
    with_security_headers(
        (StatusCode::OK, Json(state.snapshot_json_for(&slot))).into_response(),
        false,
    )
}

/// 3-Tier Portfolio API: Grand Total -> Master Portfolios -> Sub-Account Sleeves.
async fn get_portfolio_overview(State(state): State<Arc<AppState>>) -> Response {
    let pm = state.binance_pm_health();
    let payload = state.portfolio.build_overview(&state.engines, pm);
    with_security_headers((StatusCode::OK, Json(payload)).into_response(), false)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateMasterReq {
    master_id: String,
    label: Option<String>,
    capital_usd: Option<f64>,
    o12_cap_usd: Option<f64>,
}

async fn post_portfolio_master(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: UpdateMasterReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    match state.portfolio.update_master(
        &state.engines,
        &req.master_id,
        req.label.as_deref(),
        req.capital_usd,
        req.o12_cap_usd,
    ) {
        Ok(master) => {
            let overview = state
                .portfolio
                .build_overview(&state.engines, state.binance_pm_health());
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({ "master": master, "overview": overview })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::CONFLICT, &msg),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateSleeveReq {
    master_id: String,
    model: String,
    label: Option<String>,
    allocated_capital_usd: f64,
    max_open_qty: f64,
    o12_cap_usd: Option<f64>,
    #[serde(default)]
    history_mode: Option<String>,
    resume_sleeve_id: Option<String>,
}

async fn post_portfolio_sleeve(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: CreateSleeveReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let Some(model) = StrategyModel::parse(&req.model) else {
        return control_error(StatusCode::BAD_REQUEST, "เลือกโมเดลที่รองรับ (B-206 / B-560)");
    };
    let Ok(cap_qty) = Decimal::from_str(&req.max_open_qty.to_string()) else {
        return control_error(
            StatusCode::BAD_REQUEST,
            "เพดานจำนวนเหรียญ (max_open_qty) ไม่ถูกต้อง",
        );
    };
    if cap_qty <= Decimal::ZERO {
        return control_error(StatusCode::BAD_REQUEST, "เพดานจำนวนเหรียญต้องมากกว่า 0");
    }

    let _session_guard = state.session_lock.lock().await;
    let (valid_capital, valid_o12) = match state.portfolio.validate_allocation(
        &req.master_id,
        None,
        req.allocated_capital_usd,
        req.o12_cap_usd,
    ) {
        Ok(pair) => pair,
        Err(msg) => return control_error(StatusCode::CONFLICT, &msg),
    };

    let wants_resume = req
        .history_mode
        .as_deref()
        .is_some_and(|m| m.eq_ignore_ascii_case("resume"))
        || req.resume_sleeve_id.is_some();

    let resume_record = if wants_resume {
        let Some(ref resume_id) = req.resume_sleeve_id else {
            return control_error(
                StatusCode::BAD_REQUEST,
                "ระบุ resume_sleeve_id ที่ต้องการใช้ประวัติเก่า",
            );
        };
        let Some(rec) = state
            .portfolio
            .find_archived_sleeve(&req.master_id, resume_id)
        else {
            return control_error(StatusCode::NOT_FOUND, "ไม่พบ Sub-Account Archived ที่เลือก");
        };
        if !rec.model_id.eq_ignore_ascii_case(model.tag()) {
            return control_error(
                StatusCode::CONFLICT,
                "ประวัติ Archived ที่เลือกเป็นคนละโมเดลกับโมเดลที่ต้องการสร้าง",
            );
        }
        let Some(ref archive_path) = rec.archive_db_path else {
            return control_error(StatusCode::CONFLICT, "ไม่พบไฟล์ฐานข้อมูลสำรองของ Sub-Account นี้");
        };
        if !std::path::Path::new(archive_path).is_file() {
            return control_error(StatusCode::CONFLICT, "ไฟล์ประวัติสำรองของ Sub-Account นี้หายไป");
        }
        Some(rec)
    } else {
        None
    };

    // Pick an unconfigured warm slot matching this Master (preferring the archived sleeve's original slot).
    let preferred_slot = resume_record
        .as_ref()
        .and_then(|r| r.preferred_slot_id.as_deref());
    let chosen_slot = preferred_slot
        .and_then(|pid| {
            state.engines.iter().find(|s| {
                s.engine_id == pid && {
                    let e = s.engine.lock().expect("engine mutex");
                    !e.is_configured() && e.config.is_extra_eth()
                }
            })
        })
        .or_else(|| {
            state.engines.iter().find(|s| {
                let e = s.engine.lock().expect("engine mutex");
                !e.is_configured() && e.config.is_extra_eth()
            })
        })
        .cloned();

    let Some(slot) = chosen_slot else {
        return control_error(
            StatusCode::CONFLICT,
            "ไม่มีช่อง Engine ว่างเหลือแล้ว (กรุณา Archive Sub-Account ที่เลิกใช้ หรือเปิดโปรแกรมด้วย --eth-bots เพิ่ม)",
        );
    };

    let sends_live = {
        let eng = slot.engine.lock().expect("engine mutex");
        let step = eng.filters.step_size;
        if step <= Decimal::ZERO
            || cap_qty % step != Decimal::ZERO
            || cap_qty < eng.filters.min_qty
            || model
                .model_order_range()
                .is_some_and(|r| cap_qty < *r.start())
        {
            return control_error(
                StatusCode::BAD_REQUEST,
                "เพดานจำนวนเหรียญไม่ตรงขั้นสัญญา หรือต่ำกว่าขนาดไม้ขั้นต่ำของโมเดล",
            );
        }
        eng.config.mode.sends_live_orders()
    };

    if sends_live {
        let client = slot.signed_client.lock().expect("client mutex").clone();
        if let Some(cli) = client {
            match cli.fetch_owned_open_orders("ETHUSDC").await {
                Ok(orders) if orders.is_empty() => (),
                Ok(_) => {
                    return control_error(
                        StatusCode::CONFLICT,
                        "พบคำสั่งเดิมค้างในช่องนี้บน Binance กรุณาตรวจสอบก่อน",
                    );
                }
                Err(_) => {
                    return control_error(
                        StatusCode::BAD_GATEWAY,
                        "ตรวจสอบคำสั่งของช่องว่างบน Binance ไม่สำเร็จ",
                    );
                }
            }
        }
    }

    {
        let mut eng = slot.engine.lock().expect("engine mutex");
        let setup_res = if let Some(ref rec) = resume_record {
            let path = std::path::Path::new(rec.archive_db_path.as_deref().unwrap_or(""));
            eng.resume_eth_bot_from_archive(path, model, cap_qty, valid_capital)
        } else {
            eng.configure_eth_bot(model, cap_qty, valid_capital)
        };
        if let Err(err) = setup_res {
            return control_error(StatusCode::CONFLICT, &err);
        }
    }

    let sleeve = match state.portfolio.commit_sleeve_activation(
        &req.master_id,
        &slot,
        model,
        req.label.as_deref(),
        valid_capital,
        cap_qty.to_f64().unwrap_or(0.0),
        valid_o12,
        resume_record.as_ref().map(|r| r.sleeve_id.as_str()),
    ) {
        Ok(s) => s,
        Err(msg) => return control_error(StatusCode::INTERNAL_SERVER_ERROR, &msg),
    };
    let overview = state
        .portfolio
        .build_overview(&state.engines, state.binance_pm_health());
    with_security_headers(
        (
            StatusCode::OK,
            Json(json!({ "sleeve": sleeve, "overview": overview })),
        )
            .into_response(),
        false,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateSleeveBudgetReq {
    sleeve_id: String,
    allocated_capital_usd: Option<f64>,
    max_open_qty: Option<f64>,
    o12_cap_usd: Option<f64>,
    label: Option<String>,
}

async fn post_portfolio_sleeve_budget(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: UpdateSleeveBudgetReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    match state.portfolio.update_sleeve_budget(
        &state.engines,
        &req.sleeve_id,
        req.allocated_capital_usd,
        req.max_open_qty,
        req.o12_cap_usd,
        req.label.as_deref(),
    ) {
        Ok(sleeve) => {
            let overview = state
                .portfolio
                .build_overview(&state.engines, state.binance_pm_health());
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({ "sleeve": sleeve, "overview": overview })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::CONFLICT, &msg),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DrainSleeveReq {
    sleeve_id: String,
    drain_only: bool,
}

async fn post_portfolio_sleeve_drain(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: DrainSleeveReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let Some(sleeve) = state.portfolio.find_sleeve(&req.sleeve_id) else {
        return control_error(StatusCode::NOT_FOUND, "ไม่พบ Sub-Account");
    };
    if sleeve.status.is_archived() {
        return control_error(StatusCode::CONFLICT, "Sub-Account นี้ถูก Archive แล้ว");
    }
    let Some(slot_id) = sleeve.slot_id.as_deref() else {
        return control_error(StatusCode::CONFLICT, "Sub-Account ไม่ได้ผูกกับ Engine Slot");
    };
    let Some(slot) = state.slot(slot_id) else {
        return control_error(StatusCode::NOT_FOUND, "ไม่พบ Engine Slot");
    };

    let (mode, is_running) = {
        let mut eng = slot.engine.lock().expect("engine mutex");
        eng.set_drain_only(req.drain_only);
        (eng.config.mode, eng.telemetry.running)
    };
    state
        .portfolio
        .sync_slot_run_state(&slot.engine_id, is_running, req.drain_only);

    // Immediately cancel resting BUY limit orders when entering Drain-Only (never touch TP SELLs).
    let drain_cancel = if req.drain_only && mode.sends_live_orders() {
        let client_opt = slot.signed_client.lock().expect("client mutex").clone();
        if let Some(cli) = client_opt {
            cancel_open_buys_on_stop_with_venue(
                &slot.engine,
                cli.as_ref(),
                Utc::now().timestamp_millis(),
            )
            .await
        } else {
            StopCancelReport::default()
        }
    } else if req.drain_only && mode == ExecutionMode::Paper {
        let eng = slot.engine.lock().expect("engine mutex");
        let open_buys = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap_or_default();
        let mut canceled_buys = 0usize;
        for lot in open_buys {
            if eng.ledger.mark_buy_canceled(lot.lot_id).is_ok() {
                canceled_buys += 1;
            }
        }
        StopCancelReport {
            canceled_buys,
            partial_filled_buys: 0,
            failed_buys: 0,
            error: None,
        }
    } else {
        StopCancelReport::default()
    };

    let overview = state
        .portfolio
        .build_overview(&state.engines, state.binance_pm_health());
    with_security_headers(
        (
            StatusCode::OK,
            Json(json!({
                "sleeve_id": sleeve.sleeve_id,
                "drain_only": req.drain_only,
                "drain_cancel": drain_cancel,
                "overview": overview,
            })),
        )
            .into_response(),
        false,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArchiveSleeveReq {
    sleeve_id: String,
}

async fn post_portfolio_sleeve_archive(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: ArchiveSleeveReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let Some(sleeve) = state.portfolio.find_sleeve(&req.sleeve_id) else {
        return control_error(StatusCode::NOT_FOUND, "ไม่พบ Sub-Account");
    };
    if sleeve.status.is_archived() {
        return control_error(StatusCode::CONFLICT, "Sub-Account นี้ถูก Archive ไปแล้ว");
    }
    let Some(slot_id) = sleeve.slot_id.as_deref() else {
        return control_error(StatusCode::CONFLICT, "Sub-Account ไม่ได้ผูกกับ Engine Slot");
    };
    let Some(slot) = state.slot(slot_id) else {
        return control_error(StatusCode::NOT_FOUND, "ไม่พบ Engine Slot");
    };

    let _session_guard = state.session_lock.lock().await;
    let book = {
        let eng = slot.engine.lock().expect("engine mutex");
        Arc::clone(&eng.portfolio_book)
    };
    let _entry_guard = book.entry_gate.lock().await;

    let (sends_live, symbol, is_extra_eth) = {
        let eng = slot.engine.lock().expect("engine mutex");
        if eng.telemetry.running {
            return control_error(StatusCode::CONFLICT, "กรุณาหยุด Sub-Account ก่อน Archive");
        }
        match eng.ledger.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ])) {
            Ok(lots) if lots.is_empty() => (),
            Ok(lots) => {
                return control_error(
                    StatusCode::CONFLICT,
                    &format!(
                        "ยังมีออเดอร์หรือโพซิชันค้างอยู่ {} รายการ กรุณาเปิด Drain-Only จนขายจบก่อน Archive",
                        lots.len()
                    ),
                );
            }
            Err(_) => {
                return control_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ตรวจสอบออเดอร์ค้างในฐานข้อมูลไม่สำเร็จ",
                );
            }
        }
        (
            eng.config.mode.sends_live_orders(),
            eng.config.symbol.clone(),
            eng.config.is_extra_eth(),
        )
    };

    if sends_live {
        let client_opt = slot.signed_client.lock().expect("client mutex").clone();
        let Some(cli) = client_opt else {
            return control_error(
                StatusCode::UNAUTHORIZED,
                "กรุณาเชื่อมต่อ API Key ก่อน Archive เพื่อยืนยันว่าไม่มีออเดอร์ค้างบน Binance",
            );
        };
        match cli.fetch_owned_open_orders(&symbol).await {
            Ok(orders) if orders.is_empty() => (),
            Ok(orders) => {
                return control_error(
                    StatusCode::CONFLICT,
                    &format!(
                        "พบออเดอร์ของ Sub-Account นี้ค้างบน Binance {} รายการ กรุณายกเลิกก่อน Archive",
                        orders.len()
                    ),
                );
            }
            Err(_) => {
                return control_error(
                    StatusCode::BAD_GATEWAY,
                    "ตรวจสอบออเดอร์บน Binance ไม่สำเร็จ จึงยังไม่ Archive เพื่อความปลอดภัย",
                );
            }
        }
    }

    let backup_path = {
        let mut eng = slot.engine.lock().expect("engine mutex");
        if is_extra_eth {
            match eng.retire_eth_bot(&sleeve.sleeve_id) {
                Ok(p) => p,
                Err(err) => return control_error(StatusCode::CONFLICT, &err),
            }
        } else {
            match eng.ledger.archive_snapshot_only(&sleeve.sleeve_id) {
                Ok(p) => p,
                Err(err) => return control_error(StatusCode::CONFLICT, &err.to_string()),
            }
        }
    };
    slot.cached_open_orders
        .lock()
        .expect("orders cache mutex")
        .clear();

    let archived = match state
        .portfolio
        .record_archived_slot(&slot.engine_id, &backup_path)
    {
        Ok(Some(rec)) => rec,
        Ok(None) => return control_error(StatusCode::NOT_FOUND, "ไม่พบ Sub-Account ใน manifest"),
        Err(msg) => return control_error(StatusCode::INTERNAL_SERVER_ERROR, &msg),
    };
    let overview = state
        .portfolio
        .build_overview(&state.engines, state.binance_pm_health());
    with_security_headers(
        (
            StatusCode::OK,
            Json(json!({
                "archived_sleeve": archived,
                "backup_path": backup_path.display().to_string(),
                "overview": overview,
            })),
        )
            .into_response(),
        false,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordCashflowReq {
    master_id: String,
    kind: String,
    amount_usd: f64,
    effective_utc: Option<String>,
    note: Option<String>,
}

async fn post_portfolio_cashflow(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: RecordCashflowReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let Some(kind) = CashflowKind::parse_user_kind(&req.kind) else {
        return control_error(
            StatusCode::BAD_REQUEST,
            "ประเภทรายการต้องเป็น DEPOSIT, WITHDRAW_PRINCIPAL หรือ WITHDRAW_PROFIT",
        );
    };
    let _session_guard = state.session_lock.lock().await;
    match state.portfolio.record_cashflow(
        &state.engines,
        &req.master_id,
        kind,
        req.amount_usd,
        req.effective_utc.as_deref(),
        req.note.as_deref(),
    ) {
        Ok(entry) => {
            let overview = state
                .portfolio
                .build_overview(&state.engines, state.binance_pm_health());
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({ "entry": entry, "overview": overview })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::CONFLICT, &msg),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UnifiedTransferReq {
    from_kind: String,
    from_id: String,
    to_kind: String,
    to_id: String,
    amount_usd: f64,
    #[serde(default)]
    allow_below_inventory: bool,
    effective_utc: Option<String>,
    note: Option<String>,
}

async fn post_portfolio_transfer(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: UnifiedTransferReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let from = match TransferEndpoint::parse(&req.from_kind, &req.from_id) {
        Ok(ep) => ep,
        Err(msg) => return control_error(StatusCode::BAD_REQUEST, &msg),
    };
    let to = match TransferEndpoint::parse(&req.to_kind, &req.to_id) {
        Ok(ep) => ep,
        Err(msg) => return control_error(StatusCode::BAD_REQUEST, &msg),
    };
    let _session_guard = state.session_lock.lock().await;
    match state.portfolio.transfer_allocation(
        &state.engines,
        from,
        to,
        req.amount_usd,
        req.allow_below_inventory,
        req.effective_utc.as_deref(),
        req.note.as_deref(),
    ) {
        Ok(transfer) => {
            let overview = state
                .portfolio
                .build_overview(&state.engines, state.binance_pm_health());
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({
                        "transfer": transfer,
                        "overview": overview,
                    })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::CONFLICT, &msg),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordTransferReq {
    from_master_id: String,
    to_master_id: String,
    amount_usd: f64,
    effective_utc: Option<String>,
    note: Option<String>,
}

async fn post_portfolio_cashflow_transfer(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: RecordTransferReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    match state.portfolio.record_transfer(
        &state.engines,
        &req.from_master_id,
        &req.to_master_id,
        req.amount_usd,
        req.effective_utc.as_deref(),
        req.note.as_deref(),
    ) {
        Ok((transfer_group_id, entries)) => {
            let overview = state
                .portfolio
                .build_overview(&state.engines, state.binance_pm_health());
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({
                        "transfer_group_id": transfer_group_id,
                        "entries": entries,
                        "overview": overview,
                    })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::CONFLICT, &msg),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VoidCashflowReq {
    entry_id: String,
    reason: Option<String>,
}

async fn post_portfolio_cashflow_void(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: VoidCashflowReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    match state
        .portfolio
        .void_cashflow(&state.engines, &req.entry_id, req.reason.as_deref())
    {
        Ok(voided_entry_ids) => {
            let overview = state
                .portfolio
                .build_overview(&state.engines, state.binance_pm_health());
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({
                        "voided_entry_ids": voided_entry_ids,
                        "overview": overview,
                    })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::CONFLICT, &msg),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateOpeningBalanceReq {
    master_id: String,
    amount_usd: f64,
    effective_utc: Option<String>,
    note: Option<String>,
}

async fn post_portfolio_cashflow_opening(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: UpdateOpeningBalanceReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let _session_guard = state.session_lock.lock().await;
    match state.portfolio.update_opening_balance(
        &state.engines,
        &req.master_id,
        req.amount_usd,
        req.effective_utc.as_deref(),
        req.note.as_deref(),
    ) {
        Ok(entry) => {
            let overview = state
                .portfolio
                .build_overview(&state.engines, state.binance_pm_health());
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({ "entry": entry, "overview": overview })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::CONFLICT, &msg),
    }
}

/// Build the complete Axum router with embedded War Room UI and CSRF-protected control routes.
#[derive(Deserialize)]
struct OptionsAdvisorQuery {
    underlying: Option<String>,
    expiry: Option<String>,
    only_quarterly: Option<bool>,
    refresh: Option<bool>,
}

async fn get_options_advisor(
    State(state): State<Arc<AppState>>,
    Query(q): Query<OptionsAdvisorQuery>,
) -> Response {
    let underlying = q
        .underlying
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("ETH")
        .to_ascii_uppercase();
    let only_q = q.only_quarterly.unwrap_or(true);
    let force_refresh = q.refresh.unwrap_or(false);
    let req_exp = q
        .expiry
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let fallback_spot = {
        let primary = state.primary_slot();
        let eng = primary.engine.lock().expect("engine mutex");
        if eng.telemetry.mark_price > 0.0 {
            eng.telemetry.mark_price
        } else if eng.telemetry.last_price > 0.0 {
            eng.telemetry.last_price
        } else {
            2200.0
        }
    };

    let endpoints = state
        .options_endpoints
        .lock()
        .expect("options_endpoints mutex")
        .clone();
    let cache_key = format!(
        "{underlying}|{}|{only_q}",
        req_exp.as_deref().unwrap_or("AUTO")
    );

    let (board_opt, board_warning) = {
        let mut cache_guard = state.options_board_cache.lock().await;
        if !force_refresh {
            if let Some(ref entry) = *cache_guard {
                if entry.key == cache_key && entry.fetched_at.elapsed() < OPTION_BOARD_CACHE_TTL {
                    (Some(entry.snapshot.clone()), None)
                } else {
                    match fetch_binance_option_board(
                        &state.options_public_client,
                        &endpoints,
                        &underlying,
                        req_exp.as_deref(),
                        only_q,
                        fallback_spot,
                    )
                    .await
                    {
                        Ok(snap) => {
                            *cache_guard = Some(CachedOptionBoardEntry {
                                key: cache_key,
                                fetched_at: Instant::now(),
                                snapshot: snap.clone(),
                            });
                            (Some(snap), None)
                        }
                        Err(err) => (
                            None,
                            Some(format!("ดึงกระดาน Binance Options ไม่สำเร็จ: {err}")),
                        ),
                    }
                }
            } else {
                match fetch_binance_option_board(
                    &state.options_public_client,
                    &endpoints,
                    &underlying,
                    req_exp.as_deref(),
                    only_q,
                    fallback_spot,
                )
                .await
                {
                    Ok(snap) => {
                        *cache_guard = Some(CachedOptionBoardEntry {
                            key: cache_key,
                            fetched_at: Instant::now(),
                            snapshot: snap.clone(),
                        });
                        (Some(snap), None)
                    }
                    Err(err) => (
                        None,
                        Some(format!("ดึงกระดาน Binance Options ไม่สำเร็จ: {err}")),
                    ),
                }
            }
        } else {
            match fetch_binance_option_board(
                &state.options_public_client,
                &endpoints,
                &underlying,
                req_exp.as_deref(),
                only_q,
                fallback_spot,
            )
            .await
            {
                Ok(snap) => {
                    *cache_guard = Some(CachedOptionBoardEntry {
                        key: cache_key,
                        fetched_at: Instant::now(),
                        snapshot: snap.clone(),
                    });
                    (Some(snap), None)
                }
                Err(err) => (
                    None,
                    Some(format!("ดึงกระดาน Binance Options ไม่สำเร็จ: {err}")),
                ),
            }
        }
    };

    let signed_opt = state
        .primary_slot()
        .signed_client
        .lock()
        .expect("slot client mutex")
        .clone()
        .or_else(|| {
            state
                .signed_client
                .lock()
                .expect("app client mutex")
                .clone()
        });

    let held_options = if let Some(ref sc) = signed_opt {
        fetch_open_option_positions(sc, &endpoints, &underlying).await
    } else {
        HeldOptionsSummary {
            logged_in: false,
            underlying: underlying.clone(),
            ..HeldOptionsSummary::default()
        }
    };

    let eth_ref_spot = if underlying == "ETH" {
        board_opt
            .as_ref()
            .map(|b| b.spot_index_price)
            .filter(|p| *p > 0.0)
            .unwrap_or(fallback_spot)
    } else {
        fallback_spot
    };
    let inv = aggregate_eth_bot_inventory(&state.engines, &state.portfolio, eth_ref_spot);
    let paper_portfolio = state.options_advisor.evaluate_paper_portfolio_cycle(
        &state.engines,
        &state.portfolio,
        &inv,
        board_opt.as_ref(),
        underlying == "ETH",
    );
    let advice = evaluate_inventory_option_advice(
        &state.options_advisor,
        &state.engines,
        &state.portfolio,
        inv,
        &held_options,
        board_opt.as_ref(),
    );

    with_security_headers(
        (
            StatusCode::OK,
            Json(json!({
                "advisory_only": true,
                "board": board_opt,
                "board_warning": board_warning,
                "held_options": held_options,
                "advice": advice,
                "paper_portfolio": paper_portfolio,
            })),
        )
            .into_response(),
        false,
    )
}

async fn resolve_board_and_eth_inv_for_paper(
    state: &Arc<AppState>,
    underlying_hint: &str,
    expiry_hint: Option<&str>,
) -> (
    Option<BinanceOptionBoardSnapshot>,
    crate::options_advisor::BotInventoryAggregate,
) {
    let fallback_spot = {
        let primary = state.primary_slot();
        let eng = primary.engine.lock().expect("engine mutex");
        if eng.telemetry.mark_price > 0.0 {
            eng.telemetry.mark_price
        } else if eng.telemetry.last_price > 0.0 {
            eng.telemetry.last_price
        } else {
            2200.0
        }
    };
    let endpoints = state
        .options_endpoints
        .lock()
        .expect("options_endpoints mutex")
        .clone();
    let cached = {
        let guard = state.options_board_cache.lock().await;
        guard
            .as_ref()
            .filter(|e| {
                e.fetched_at.elapsed() < OPTION_BOARD_CACHE_TTL
                    && e.snapshot.underlying.eq_ignore_ascii_case(underlying_hint)
                    && expiry_hint.is_none_or(|ex| e.snapshot.selected_expiry == ex)
            })
            .map(|e| e.snapshot.clone())
    };
    let board_opt = match cached {
        Some(b) => Some(b),
        None => fetch_binance_option_board(
            &state.options_public_client,
            &endpoints,
            underlying_hint,
            expiry_hint,
            expiry_hint.is_none(),
            fallback_spot,
        )
        .await
        .ok(),
    };
    let eth_ref_spot = if underlying_hint.eq_ignore_ascii_case("ETH") {
        board_opt
            .as_ref()
            .map(|b| b.spot_index_price)
            .filter(|p| *p > 0.0)
            .unwrap_or(fallback_spot)
    } else {
        fallback_spot
    };
    let inv = aggregate_eth_bot_inventory(&state.engines, &state.portfolio, eth_ref_spot);
    (board_opt, inv)
}

async fn post_options_paper_config(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: PaperConfigUpdateInput = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    if let Err(msg) = state.options_advisor.update_paper_config(&req) {
        return control_error(StatusCode::BAD_REQUEST, &msg);
    }
    let (board_opt, inv) = resolve_board_and_eth_inv_for_paper(&state, "ETH", None).await;
    let paper = state.options_advisor.evaluate_paper_portfolio_cycle(
        &state.engines,
        &state.portfolio,
        &inv,
        board_opt.as_ref(),
        true,
    );
    with_security_headers(
        (
            StatusCode::OK,
            Json(json!({ "ok": true, "paper_portfolio": paper })),
        )
            .into_response(),
        false,
    )
}

async fn post_options_paper_order(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: ManualPaperOrderInput = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let Some(parsed) =
        exchange_binance::options_board::parse_binance_option_symbol(req.symbol.trim())
    else {
        return control_error(StatusCode::BAD_REQUEST, "รูปแบบชื่อสัญญา Option ไม่ถูกต้อง");
    };
    let (board_opt, inv) = resolve_board_and_eth_inv_for_paper(
        &state,
        &parsed.underlying,
        Some(parsed.expiry_code.as_str()),
    )
    .await;
    let Some(board) = board_opt else {
        return control_error(
            StatusCode::BAD_GATEWAY,
            "ไม่สามารถดึงราคา Ask สดจากกระดาน Binance Options ได้ในขณะนี้",
        );
    };
    match state.options_advisor.place_manual_paper_option_order(
        &state.engines,
        &state.portfolio,
        &inv,
        &board,
        &req,
    ) {
        Ok(pid) => {
            let paper = state.options_advisor.evaluate_paper_portfolio_cycle(
                &state.engines,
                &state.portfolio,
                &inv,
                Some(&board),
                false,
            );
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({ "ok": true, "position_id": pid, "paper_portfolio": paper })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::BAD_REQUEST, &msg),
    }
}

async fn post_options_paper_close(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: ClosePaperPositionInput = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let (board_opt, inv) = resolve_board_and_eth_inv_for_paper(&state, "ETH", None).await;
    match state.options_advisor.close_paper_position(
        &state.engines,
        &state.portfolio,
        &inv,
        board_opt.as_ref(),
        &req.position_id,
    ) {
        Ok(closed) => {
            let paper = state.options_advisor.evaluate_paper_portfolio_cycle(
                &state.engines,
                &state.portfolio,
                &inv,
                board_opt.as_ref(),
                false,
            );
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({ "ok": true, "closed": closed, "paper_portfolio": paper })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::BAD_REQUEST, &msg),
    }
}

async fn post_options_paper_reset(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: ResetPaperPortfolioInput = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    if let Err(msg) = state.options_advisor.reset_paper_portfolio(req.confirm) {
        return control_error(StatusCode::BAD_REQUEST, &msg);
    }
    let (board_opt, inv) = resolve_board_and_eth_inv_for_paper(&state, "ETH", None).await;
    let paper = state.options_advisor.evaluate_paper_portfolio_cycle(
        &state.engines,
        &state.portfolio,
        &inv,
        board_opt.as_ref(),
        false,
    );
    with_security_headers(
        (
            StatusCode::OK,
            Json(json!({ "ok": true, "paper_portfolio": paper })),
        )
            .into_response(),
        false,
    )
}

async fn post_options_paper_diary(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: WritePaperDiaryInput = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    let (board_opt, inv) = resolve_board_and_eth_inv_for_paper(&state, "ETH", None).await;
    match state.options_advisor.write_paper_diary_entry(
        &state.engines,
        &state.portfolio,
        &inv,
        board_opt.as_ref(),
        &req,
    ) {
        Ok(entry) => {
            let paper = state.options_advisor.evaluate_paper_portfolio_cycle(
                &state.engines,
                &state.portfolio,
                &inv,
                board_opt.as_ref(),
                false,
            );
            with_security_headers(
                (
                    StatusCode::OK,
                    Json(json!({ "ok": true, "entry": entry, "paper_portfolio": paper })),
                )
                    .into_response(),
                false,
            )
        }
        Err(msg) => control_error(StatusCode::BAD_REQUEST, &msg),
    }
}

#[derive(Deserialize)]
struct HistoryTransisQuantQuery {
    underlying: Option<String>,
    days: Option<i64>,
    start_ms: Option<i64>,
    end_ms: Option<i64>,
    spot: Option<bool>,
    future: Option<bool>,
    option: Option<bool>,
    include_local_z1: Option<bool>,
}

async fn get_history_transisquant(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HistoryTransisQuantQuery>,
) -> Response {
    let underlying = q
        .underlying
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("ETH")
        .to_ascii_uppercase();
    let now_ms = Utc::now().timestamp_millis();
    let start_ms = q.start_ms.or_else(|| {
        let days = q.days.unwrap_or(90).clamp(1, 3650);
        Some(now_ms - days * 86_400_000)
    });
    let end_ms = q.end_ms;
    let inc_spot = q.spot.unwrap_or(true);
    let inc_fut = q.future.unwrap_or(true);
    let inc_opt = q.option.unwrap_or(true);
    let inc_local = q.include_local_z1.unwrap_or(true);

    let endpoints = state
        .options_endpoints
        .lock()
        .expect("options_endpoints mutex")
        .clone();

    let signed_opt = state
        .primary_slot()
        .signed_client
        .lock()
        .expect("slot client mutex")
        .clone()
        .or_else(|| {
            state
                .signed_client
                .lock()
                .expect("app client mutex")
                .clone()
        });

    let mut rows: Vec<CanonicalTradeHistoryRow> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut seen_order_keys: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    if let Some(ref sc) = signed_opt {
        let dated_syms: Vec<String> = fetch_dated_quarterly_futures(
            &state.options_public_client,
            &endpoints,
            &underlying,
            0.0,
        )
        .await
        .into_iter()
        .map(|d| d.symbol)
        .collect();

        let hq = UnifiedTradeHistoryQuery {
            underlying: underlying.clone(),
            start_ms,
            end_ms,
            include_spot: inc_spot,
            include_future: inc_fut,
            include_option: inc_opt,
        };
        match fetch_unified_trade_history(sc, &endpoints, &hq, &dated_syms).await {
            Ok(rep) => {
                for r in rep.rows {
                    seen_order_keys.insert(r.external_trade_id.clone());
                    rows.push(r);
                }
                warnings.extend(rep.warnings);
            }
            Err(err) => warnings.push(format!("Binance History: {err}")),
        }
    } else {
        warnings.push(
            "ยังไม่ได้ Login API Key ของ Binance — แสดงเฉพาะประวัติออเดอร์ที่บันทึกในฐานข้อมูลบอท Z1 ในเครื่องค่ะ"
                .into(),
        );
    }

    // Supplement with local Z1 SQLite Ledger lots when offline or when local Z1 bot fills are requested
    if inc_local && inc_fut && signed_opt.is_none() {
        for slot in &state.engines {
            let (sym, lots) = {
                let eng = slot.engine.lock().expect("engine mutex");
                if !eng.is_configured() {
                    continue;
                }
                let s = eng.config.symbol.clone();
                let l = eng
                    .ledger
                    .list_lots(Some(&[
                        LotStatus::Holding,
                        LotStatus::OpenTp,
                        LotStatus::Closed,
                    ]))
                    .unwrap_or_default();
                (s, l)
            };
            let (tq_sym, und) = normalize_symbol_for_transisquant(&sym);
            if underlying != "ALL" && und != underlying {
                continue;
            }
            for lot in lots {
                if lot.filled_buy_qty > 0.0 && lot.avg_entry_price > 0.0 {
                    let ts_ms = chrono::DateTime::parse_from_rfc3339(&lot.created_utc)
                        .map(|d| d.timestamp_millis())
                        .unwrap_or(now_ms);
                    let in_win =
                        start_ms.is_none_or(|s| ts_ms >= s) && end_ms.is_none_or(|e| ts_ms <= e);
                    let ext_buy = format!("z1-buy-{}-{}", slot.engine_id, lot.lot_id);
                    if in_win && seen_order_keys.insert(ext_buy.clone()) {
                        rows.push(CanonicalTradeHistoryRow {
                            executed_at: lot.created_utc.clone(),
                            time_ms: ts_ms,
                            month_ym: lot.created_utc.chars().take(7).collect(),
                            venue: "binance".into(),
                            raw_symbol: sym.clone(),
                            tq_symbol: tq_sym.clone(),
                            underlying: und.clone(),
                            market_type: "future".into(),
                            side: "BUY".into(),
                            price: lot.avg_entry_price,
                            quantity: lot.filled_buy_qty,
                            notional_usd: (lot.avg_entry_price * lot.filled_buy_qty * 100.0)
                                .round()
                                / 100.0,
                            fee: lot.buy_fee_usd.abs(),
                            fee_asset: "USDC".into(),
                            external_trade_id: ext_buy,
                            expiry_code: None,
                            strike: None,
                            option_type: None,
                        });
                    }
                }
                if LotStatus::parse(&lot.status) == LotStatus::Closed
                    && lot.filled_sell_qty > 0.0
                    && lot.avg_exit_price > 0.0
                {
                    let ts_ms = chrono::DateTime::parse_from_rfc3339(&lot.updated_utc)
                        .map(|d| d.timestamp_millis())
                        .unwrap_or(now_ms);
                    let in_win =
                        start_ms.is_none_or(|s| ts_ms >= s) && end_ms.is_none_or(|e| ts_ms <= e);
                    let ext_sell = format!("z1-sell-{}-{}", slot.engine_id, lot.lot_id);
                    if in_win && seen_order_keys.insert(ext_sell.clone()) {
                        rows.push(CanonicalTradeHistoryRow {
                            executed_at: lot.updated_utc.clone(),
                            time_ms: ts_ms,
                            month_ym: lot.updated_utc.chars().take(7).collect(),
                            venue: "binance".into(),
                            raw_symbol: sym.clone(),
                            tq_symbol: tq_sym.clone(),
                            underlying: und.clone(),
                            market_type: "future".into(),
                            side: "SELL".into(),
                            price: lot.avg_exit_price,
                            quantity: lot.filled_sell_qty,
                            notional_usd: (lot.avg_exit_price * lot.filled_sell_qty * 100.0)
                                .round()
                                / 100.0,
                            fee: lot.sell_fee_usd.abs(),
                            fee_asset: "USDC".into(),
                            external_trade_id: ext_sell,
                            expiry_code: None,
                            strike: None,
                            option_type: None,
                        });
                    }
                }
            }
        }
    }

    rows.sort_by(|a, b| {
        b.time_ms
            .cmp(&a.time_ms)
            .then_with(|| a.external_trade_id.cmp(&b.external_trade_id))
    });

    let spot_count = rows.iter().filter(|r| r.market_type == "spot").count();
    let future_count = rows.iter().filter(|r| r.market_type == "future").count();
    let option_count = rows.iter().filter(|r| r.market_type == "option").count();
    let csv = format_transisquant_canonical_csv(&rows);
    let marked_ids = state.options_advisor.transisquant_marked_list();

    with_security_headers(
        (
            StatusCode::OK,
            Json(json!({
                "logged_in": signed_opt.is_some(),
                "fetched_utc": Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
                "underlying_filter": underlying,
                "spot_count": spot_count,
                "future_count": future_count,
                "option_count": option_count,
                "total_count": rows.len(),
                "rows": rows,
                "transisquant_csv": csv,
                "warnings": warnings,
                "transisquant_marked_ids": marked_ids,
            })),
        )
            .into_response(),
        false,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MarkTransisQuantReq {
    external_trade_id: String,
    marked: bool,
}

async fn post_history_transisquant_mark(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = state.verify_post_security(&headers) {
        return with_security_headers(err.into_response(), false);
    }
    let req: MarkTransisQuantReq = match parse_body(&body) {
        Ok(r) => r,
        Err(err) => return with_security_headers(err.into_response(), false),
    };
    match state
        .options_advisor
        .set_transisquant_marked(&req.external_trade_id, req.marked)
    {
        Ok(marked_ids) => with_security_headers(
            (
                StatusCode::OK,
                Json(json!({ "ok": true, "transisquant_marked_ids": marked_ids })),
            )
                .into_response(),
            false,
        ),
        Err(msg) => control_error(StatusCode::BAD_REQUEST, &msg),
    }
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(get_index))
        .route("/index.html", get(get_index))
        .route("/api/health", get(get_health))
        .route("/api/engines", get(get_engines))
        .route("/api/state", get(get_state))
        .route("/api/candles", get(get_candles))
        .route("/api/orderbook", get(get_orderbook))
        .route("/api/portfolio/overview", get(get_portfolio_overview))
        .route("/api/portfolio/masters", post(post_portfolio_master))
        .route("/api/portfolio/cashflow", post(post_portfolio_cashflow))
        .route("/api/portfolio/transfer", post(post_portfolio_transfer))
        .route(
            "/api/portfolio/cashflow/transfer",
            post(post_portfolio_cashflow_transfer),
        )
        .route(
            "/api/portfolio/cashflow/void",
            post(post_portfolio_cashflow_void),
        )
        .route(
            "/api/portfolio/cashflow/opening",
            post(post_portfolio_cashflow_opening),
        )
        .route("/api/portfolio/sleeves", post(post_portfolio_sleeve))
        .route(
            "/api/portfolio/sleeves/budget",
            post(post_portfolio_sleeve_budget),
        )
        .route(
            "/api/portfolio/sleeves/drain",
            post(post_portfolio_sleeve_drain),
        )
        .route(
            "/api/portfolio/sleeves/archive",
            post(post_portfolio_sleeve_archive),
        )
        .route("/api/login", post(post_login))
        .route("/api/logout", post(post_logout))
        .route("/api/start", post(post_start))
        .route("/api/stop", post(post_stop))
        .route("/api/model", post(post_model))
        .route("/api/eth-bots", post(post_eth_bot))
        .route("/api/eth-bots/retire", post(post_retire_eth_bot))
        .route("/api/speed", post(post_speed))
        .route("/api/sizing", post(post_sizing))
        .route("/api/cancel-owned", post(post_cancel_owned))
        .route("/api/refresh", post(post_refresh))
        .route("/api/capital", post(post_capital))
        .route("/api/o12", post(post_o12))
        .route("/api/kill-switch", post(post_kill_switch))
        .route("/api/options/advisor", get(get_options_advisor))
        .route("/api/options/paper/config", post(post_options_paper_config))
        .route("/api/options/paper/order", post(post_options_paper_order))
        .route("/api/options/paper/close", post(post_options_paper_close))
        .route("/api/options/paper/reset", post(post_options_paper_reset))
        .route("/api/options/paper/diary", post(post_options_paper_diary))
        .route("/api/history/transisquant", get(get_history_transisquant))
        .route(
            "/api/history/transisquant/mark",
            post(post_history_transisquant_mark),
        )
        .with_state(state)
}

#[cfg(test)]
mod restart_profile_tests {
    use super::*;
    use crate::config::{ExecutionMode, RuntimeConfig};
    use axum::body::Body;
    use axum::http::Request;
    use std::path::Path;
    use tower::ServiceExt;
    use trading_core::SymbolFilters;

    // In-process router with an isolated SQLite ledger. No listener, login or exchange tasks.
    fn open(dir: &Path, cfg: RuntimeConfig) -> Arc<AppState> {
        let ledger = LedgerStore::open(dir.join("state.db"), &cfg.client_prefix).unwrap();
        let filters = SymbolFilters {
            symbol: cfg.symbol.clone(),
            tick_size: Decimal::new(1, 2),
            step_size: Decimal::new(1, 3),
            min_qty: Decimal::new(1, 3),
            min_notional: Decimal::from(20),
            pct_up: Decimal::new(105, 2),
            pct_down: Decimal::new(95, 2),
            quote_asset: cfg.settlement_unit(),
            product_type: cfg.product_type,
        };
        AppState::new(Z1RuntimeEngine::new(cfg, filters, Arc::new(ledger)).unwrap())
    }

    async fn post_ok(state: &Arc<AppState>, uri: &str, body: Value) {
        let request = Request::post(uri)
            .header("host", "127.0.0.1:8789")
            .header("origin", "http://127.0.0.1:8789")
            .header("x-z1-csrf", &state.csrf_token)
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = build_router(Arc::clone(state))
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
    }

    #[tokio::test]
    async fn fresh_primary_keeps_defaults_and_restores_only_saved_controls() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            ..RuntimeConfig::eth_b560_usdm_default()
        };
        let state = open(dir.path(), cfg.clone());
        let row = state.engines[0].summary_json();
        assert_eq!(row["settings_saved"], false);
        assert_eq!(row["max_open_qty"], 0.2);
        post_ok(&state, "/api/sizing", json!({"max_open_qty":1})).await;
        assert_eq!(state.engines[0].summary_json()["settings_saved"], true);
        drop(state);

        let state = open(dir.path(), cfg.clone());
        assert_eq!(state.engines[0].summary_json()["max_open_qty"], 1.0);
        {
            let mut eng = state.engine.lock().unwrap();
            let mut next = eng.config.clone();
            next.zone_low = Decimal::from(1200);
            next.zone_high = Decimal::from(2150);
            eng.save_settings(&next).unwrap();
            eng.config = next;
        }
        post_ok(&state, "/api/speed", json!({"poll_interval_sec":0.5})).await;
        post_ok(&state, "/api/capital", json!({"max_open_qty":0.81})).await;
        {
            let mut eng = state.engine.lock().unwrap();
            eng.telemetry.running = true;
            eng.telemetry.last_tick_ms = 1;
            assert!(eng.check_watchdog(8_000));
            assert_eq!(eng.telemetry.kill_switch, KillSwitchState::SoftKillCarry);
            let mut invalid = eng.config.clone();
            invalid.zone_low = invalid.zone_high;
            assert!(eng.save_settings(&invalid).is_err());
        }
        drop(state);

        let state = open(dir.path(), cfg.clone());
        let row = state.engines[0].summary_json();
        assert_eq!(row["manual_kill_saved"], false);
        assert_eq!(row["kill_switch"], "Normal");
        assert_eq!(row["running"], false);
        assert_eq!(row["logged_in"], false);
        assert_eq!(row["settings_saved"], true);
        assert_eq!(row["max_open_qty"], 0.81);
        {
            let eng = state.engine.lock().unwrap();
            assert_eq!(eng.config.zone_low, Decimal::from(1200));
            assert_eq!(eng.config.zone_high, Decimal::from(2150));
            assert_eq!(eng.config.poll_interval_sec, 0.5);
        }
        drop(state);
        let paper = open(
            dir.path(),
            RuntimeConfig {
                mode: ExecutionMode::Paper,
                ..cfg
            },
        );
        assert_eq!(paper.engines[0].summary_json()["settings_saved"], false);
    }

    #[tokio::test]
    async fn manual_sol_pause_and_explicit_reset_survive_restarts_independently() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            ..RuntimeConfig::sol_b428_coinm_default()
        };
        for choice in ["SoftKillCarry", "HardKillAll", "Normal"] {
            let state = open(dir.path(), cfg.clone());
            post_ok(&state, "/api/kill-switch", json!({"state":choice})).await;
            drop(state);
            let state = open(dir.path(), cfg.clone());
            let row = state.engines[0].summary_json();
            assert_eq!(row["manual_kill_saved"], true);
            assert_eq!(row["settings_saved"], false);
            assert_eq!(row["kill_switch"], choice);
            assert_eq!(row["running"], false);
            assert_eq!(row["logged_in"], false);
        }
    }

    #[tokio::test]
    async fn secondary_eth_keeps_legacy_cap_and_model_with_saved_polling() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            client_prefix: "Z1E002".into(),
            ..RuntimeConfig::eth_b560_usdm_default()
        };
        let ledger = LedgerStore::open(dir.path().join("state.db"), &cfg.client_prefix).unwrap();
        ledger.allocate_eth_bot("B560", "0.50", 300.0).unwrap();
        drop(ledger);
        let state = open(dir.path(), cfg.clone());
        assert_eq!(state.engines[0].summary_json()["max_open_qty"], 0.50);
        post_ok(&state, "/api/speed", json!({"poll_interval_sec":1})).await;
        post_ok(&state, "/api/sizing", json!({"max_open_qty":0.47})).await;
        drop(state);
        let state = open(dir.path(), cfg);
        let eng = state.engine.lock().unwrap();
        assert_eq!(eng.active_model(), Some(StrategyModel::B560));
        assert_eq!(eng.config.poll_interval_sec, 1.0);
        assert_eq!(eng.config.max_open_qty, Decimal::new(47, 2));
        assert_eq!(eng.ledger.get_capital_base_usdc().unwrap(), 300.0);
        assert!(!eng.telemetry.running);
    }

    async fn post_status(state: &Arc<AppState>, uri: &str, body: Value) -> StatusCode {
        let request = Request::post(uri)
            .header("host", "127.0.0.1:8789")
            .header("origin", "http://127.0.0.1:8789")
            .header("x-z1-csrf", &state.csrf_token)
            .body(Body::from(body.to_string()))
            .unwrap();
        build_router(Arc::clone(state))
            .oneshot(request)
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn o12_cap_updates_shared_eth_and_standalone_sol_persist_and_validate() {
        let dir = tempfile::tempdir().unwrap();
        let make_slot = |id: &str, sub: &str, cfg: RuntimeConfig| -> Arc<EngineSlot> {
            let path = dir.path().join(sub);
            std::fs::create_dir_all(&path).unwrap();
            let ledger = LedgerStore::open(path.join("state.db"), &cfg.client_prefix).unwrap();
            let filters = SymbolFilters {
                symbol: cfg.symbol.clone(),
                tick_size: Decimal::new(1, 2),
                step_size: if cfg.product_type.is_coin_m() {
                    Decimal::ONE
                } else {
                    Decimal::new(1, 3)
                },
                min_qty: if cfg.product_type.is_coin_m() {
                    Decimal::ONE
                } else {
                    Decimal::new(1, 3)
                },
                min_notional: Decimal::from(20),
                pct_up: Decimal::new(105, 2),
                pct_down: Decimal::new(95, 2),
                quote_asset: cfg.settlement_unit(),
                product_type: cfg.product_type,
            };
            let eng = Z1RuntimeEngine::new(cfg, filters, Arc::new(ledger)).unwrap();
            EngineSlot::new(id, id, "B-206", AccountType::PortfolioMargin, eng)
        };

        let eth1_cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            ..RuntimeConfig::default()
        };
        let eth2_cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            client_prefix: "Z1E002".into(),
            ..RuntimeConfig::eth_b560_usdm_default()
        };
        let eth3_cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            client_prefix: "Z1E003".into(),
            ..RuntimeConfig::eth_b560_usdm_default()
        };
        let sol_cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            ..RuntimeConfig::sol_b428_coinm_default()
        };

        // Pre-allocate eth_02 so it is configured; leave eth_03 as a spare slot.
        {
            let p2 = dir.path().join("eth2");
            std::fs::create_dir_all(&p2).unwrap();
            let l2 = LedgerStore::open(p2.join("state.db"), "Z1E002").unwrap();
            l2.allocate_eth_bot("B560", "0.50", 300.0).unwrap();
        }

        let state = AppState::new_multi(
            vec![
                make_slot("eth_z1", "eth1", eth1_cfg.clone()),
                make_slot("eth_02", "eth2", eth2_cfg.clone()),
                make_slot("eth_03", "eth3", eth3_cfg.clone()),
                make_slot("sol_b428", "sol", sol_cfg.clone()),
            ],
            AccountType::PortfolioMargin,
        );

        // Invalid values rejected without mutating defaults ($400 ETH / $240 SOL).
        for bad in [
            json!({"engine_id": "eth_z1", "max_portfolio_loss_usd": 0}),
            json!({"engine_id": "eth_z1", "max_portfolio_loss_usd": -100}),
            json!({"engine_id": "eth_z1", "max_portfolio_loss_usd": 0.5}),
            json!({"engine_id": "eth_z1", "max_portfolio_loss_usd": 1000001}),
            json!({"engine_id": "eth_z1", "max_portfolio_loss_usd": 450.123}),
            json!({"engine_id": "eth_z1", "max_portfolio_loss_usd": 500, "extra": true}),
        ] {
            assert_eq!(
                post_status(&state, "/api/o12", bad).await,
                StatusCode::BAD_REQUEST
            );
        }
        // Unconfigured spare slot rejected.
        assert_eq!(
            post_status(
                &state,
                "/api/o12",
                json!({"engine_id": "eth_03", "max_portfolio_loss_usd": 550})
            )
            .await,
            StatusCode::CONFLICT
        );

        // Updating O12 from eth_02 updates ALL ETH slots (primary + configured + spare) and NOT SOL.
        post_ok(
            &state,
            "/api/o12",
            json!({"engine_id": "eth_02", "max_portfolio_loss_usd": 650.5}),
        )
        .await;
        for id in ["eth_z1", "eth_02", "eth_03"] {
            let slot = state.engines.iter().find(|s| s.engine_id == id).unwrap();
            let eng = slot.engine.lock().unwrap();
            assert_eq!(
                eng.config.max_portfolio_loss_usd,
                Decimal::new(6505, 1),
                "{id}"
            );
        }
        {
            let sol = state
                .engines
                .iter()
                .find(|s| s.engine_id == "sol_b428")
                .unwrap();
            assert_eq!(
                sol.engine.lock().unwrap().config.max_portfolio_loss_usd,
                Decimal::from(600)
            );
        }

        // Allocating spare eth_03 inherits the updated shared ETH O12 cap ($650.5).
        post_ok(
            &state,
            "/api/eth-bots",
            json!({"engine_id": "eth_03", "model": "B560", "max_open_qty": 0.2, "initial_capital_usdc": 200}),
        )
        .await;
        {
            let eth3 = state
                .engines
                .iter()
                .find(|s| s.engine_id == "eth_03")
                .unwrap();
            assert_eq!(
                eth3.engine.lock().unwrap().config.max_portfolio_loss_usd,
                Decimal::new(6505, 1)
            );
        }

        // Updating SOL O12 updates ONLY SOL, leaving ETH at $650.5.
        post_ok(
            &state,
            "/api/o12",
            json!({"engine_id": "sol_b428", "max_portfolio_loss_usd": 360}),
        )
        .await;
        {
            let sol = state
                .engines
                .iter()
                .find(|s| s.engine_id == "sol_b428")
                .unwrap();
            assert_eq!(
                sol.engine.lock().unwrap().config.max_portfolio_loss_usd,
                Decimal::from(360)
            );
            let eth1 = state
                .engines
                .iter()
                .find(|s| s.engine_id == "eth_z1")
                .unwrap();
            assert_eq!(
                eth1.engine.lock().unwrap().config.max_portfolio_loss_usd,
                Decimal::new(6505, 1)
            );
        }
        drop(state);

        // Restart check: primary ETH restores $650.5, SOL restores $360, PAPER mode stays 1x default $750.
        let reloaded_eth1 = make_slot("eth_z1", "eth1", eth1_cfg.clone());
        assert_eq!(
            reloaded_eth1
                .engine
                .lock()
                .unwrap()
                .config
                .max_portfolio_loss_usd,
            Decimal::new(6505, 1)
        );
        let reloaded_sol = make_slot("sol_b428", "sol", sol_cfg);
        assert_eq!(
            reloaded_sol
                .engine
                .lock()
                .unwrap()
                .config
                .max_portfolio_loss_usd,
            Decimal::from(360)
        );
        let paper_eth1 = make_slot(
            "eth_z1",
            "eth1",
            RuntimeConfig {
                mode: ExecutionMode::Paper,
                ..eth1_cfg
            },
        );
        assert_eq!(
            paper_eth1
                .engine
                .lock()
                .unwrap()
                .config
                .max_portfolio_loss_usd,
            Decimal::from(750)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_and_group_depth_combines_ws_inner_with_deep_outer_and_respects_ticks() {
        let ws = OrderBookSnapshot {
            symbol: "ETHUSDC".into(),
            event_time_ms: 1000,
            bids: vec![
                OrderBookLevel {
                    price: 1476.00,
                    qty: 2.0,
                },
                OrderBookLevel {
                    price: 1475.90,
                    qty: 3.0,
                },
            ],
            asks: vec![
                OrderBookLevel {
                    price: 1476.01,
                    qty: 1.5,
                },
                OrderBookLevel {
                    price: 1476.30,
                    qty: 2.5,
                },
            ],
        };
        let deep = OrderBookSnapshot {
            symbol: "ETHUSDC".into(),
            event_time_ms: 900,
            bids: vec![
                OrderBookLevel {
                    price: 1476.00,
                    qty: 99.0,
                }, // overridden by WS inner band
                OrderBookLevel {
                    price: 1475.00,
                    qty: 4.0,
                },
                OrderBookLevel {
                    price: 1470.00,
                    qty: 6.0,
                },
                OrderBookLevel {
                    price: 1464.50,
                    qty: 8.0,
                },
            ],
            asks: vec![
                OrderBookLevel {
                    price: 1476.10,
                    qty: 99.0,
                }, // overridden by WS inner band
                OrderBookLevel {
                    price: 1477.20,
                    qty: 5.0,
                },
                OrderBookLevel {
                    price: 1481.00,
                    qty: 7.0,
                },
                OrderBookLevel {
                    price: 1486.00,
                    qty: 9.0,
                },
            ],
        };

        // Tick $0.10: exact multiple 1476.30 must stay at 1476.30 (no IEEE-754 ceil drift)
        let (_bids_01, asks_01, src, _raw) = merge_and_group_depth(&ws, Some(&deep), 0.10, 24);
        assert_eq!(src, "l2_deep_1000");
        assert_eq!(asks_01[0].price, 1476.10);
        assert!((asks_01[0].qty - 1.5).abs() < 1e-9); // WS inner overrides deep 99.0
        assert_eq!(asks_01[1].price, 1476.30);
        assert!((asks_01[1].qty - 2.5).abs() < 1e-9);

        // Tick $5.00: must span multiple buckets instead of collapsing into 1 row
        let (bids_5, asks_5, _, _) = merge_and_group_depth(&ws, Some(&deep), 5.0, 24);
        assert_eq!(asks_5.len(), 3); // 1480, 1485, 1490
        assert_eq!(asks_5[0].price, 1480.0);
        assert_eq!(asks_5[1].price, 1485.0);
        assert_eq!(asks_5[2].price, 1490.0);
        assert_eq!(bids_5.len(), 3); // 1475, 1470, 1460
        assert_eq!(bids_5[0].price, 1475.0);
        assert_eq!(bids_5[1].price, 1470.0);
        assert_eq!(bids_5[2].price, 1460.0);
    }

    #[test]
    fn diff_depth_accumulator_extends_outer_10_and_20_tick_buckets_and_preserves_on_inner_refresh()
    {
        use exchange_binance::{parse_diff_depth_frame, LocalOrderBookAccumulator};

        let mut acc = LocalOrderBookAccumulator::new();
        let seed = OrderBookSnapshot {
            symbol: "ETHUSDC".into(),
            event_time_ms: 1000,
            bids: vec![
                OrderBookLevel {
                    price: 1488.40,
                    qty: 4.0,
                },
                OrderBookLevel {
                    price: 1475.00,
                    qty: 6.0,
                },
            ],
            asks: vec![
                OrderBookLevel {
                    price: 1488.50,
                    qty: 3.0,
                },
                OrderBookLevel {
                    price: 1502.00,
                    qty: 5.0,
                },
            ],
        };
        acc.seed_full(&seed, 500);

        let raw_diff = r#"{"stream":"ethusdc@depth@500ms","data":{"e":"depthUpdate","E":1500,"U":501,"u":505,"pu":500,"b":[["1455.00","12.0"],["1432.00","18.0"],["1410.00","25.0"]],"a":[["1524.00","9.0"],["1548.00","14.0"],["1582.00","22.0"]]}}"#;
        let frame = parse_diff_depth_frame(raw_diff).expect("valid diff frame");
        assert!(acc.apply_diff(&frame));

        // Refreshing inner 1,000-level band must keep outer $10/$20 levels (< 1475 and > 1502) intact
        let inner_refresh = OrderBookSnapshot {
            symbol: "ETHUSDC".into(),
            event_time_ms: 2000,
            bids: vec![
                OrderBookLevel {
                    price: 1488.45,
                    qty: 4.5,
                },
                OrderBookLevel {
                    price: 1475.00,
                    qty: 7.0,
                },
            ],
            asks: vec![
                OrderBookLevel {
                    price: 1488.55,
                    qty: 3.5,
                },
                OrderBookLevel {
                    price: 1502.00,
                    qty: 5.5,
                },
            ],
        };
        acc.refresh_inner_band(&inner_refresh, 510);

        let wide = acc.snapshot("ETHUSDC");
        let (bids_20, asks_20, _, _) = merge_and_group_depth(&inner_refresh, Some(&wide), 20.0, 64);
        let ask_prices: Vec<f64> = asks_20.iter().map(|l| l.price).collect();
        let bid_prices: Vec<f64> = bids_20.iter().map(|l| l.price).collect();
        assert_eq!(ask_prices, vec![1500.0, 1520.0, 1540.0, 1560.0, 1600.0]);
        assert_eq!(bid_prices, vec![1480.0, 1460.0, 1440.0, 1420.0, 1400.0]);
    }
}
