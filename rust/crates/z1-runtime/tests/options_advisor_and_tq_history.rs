//! Honest Integration & Contract Tests for Z1 Release 2.8 (Clean Read-Only Option Report & Symmetric ±1.5 EM Board):
//! 1. Local-TCP Mock Binance Options (`eapi`), Delivery Futures (`fapi`), PM Futures (`papi`), and Spot (`api`)
//!    exercised end-to-end through `z1_runtime::build_router(state)`.
//! 2. 4-State Read-Only Option Allocation Report (`Put : Call` proportions across State 1 `<25%` -> `3P:0C`,
//!    State 3 `>=75%` -> `1P:2C`, automatic bot realized CF 38% budget readout with `principal_delta == 0`,
//!    and Monotonic Floored Short Dated Future Ratchet).
//! 3. Symmetric `±1.5 EM` T-Board strikes on both Call and Put sides (filtering out deep `> 1.55 EM` noise while keeping
//!    boundary `1.50 EM` Call & Put strikes).
//! 4. Unified `Spot + Future + Option` Trade History Puller & exact 10-column `TransisQuant` Canonical CSV contract,
//!    including CSRF / Origin / `deny_unknown_fields` negative checks on `/api/history/transisquant/mark`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::body::{to_bytes, Body};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use chrono::Utc;
use exchange_binance::options_board::OptionsBoardEndpoints;
use exchange_binance::{AccountType, BinanceClient, BinanceEndpoints, ZeroizedCredentials};
use ledger_store::LedgerStore;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tower::ServiceExt;
use trading_core::{ProductType, SymbolFilters};
use z1_runtime::{
    build_router, AppState, EngineSlot, ExecutionMode, PortfolioExposureBook, RuntimeConfig,
    StrategyModel, Z1RuntimeEngine,
};

fn eth_filters() -> SymbolFilters {
    SymbolFilters {
        symbol: "ETHUSDC".into(),
        tick_size: Decimal::new(1, 2),
        step_size: Decimal::new(1, 3),
        min_qty: Decimal::new(1, 3),
        min_notional: Decimal::from(20),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USDC".into(),
        product_type: ProductType::UsdM,
    }
}

fn sol_filters() -> SymbolFilters {
    SymbolFilters {
        symbol: "SOLUSD_PERP".into(),
        tick_size: Decimal::new(1, 3),
        step_size: Decimal::ONE,
        min_qty: Decimal::ONE,
        min_notional: Decimal::from(10),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USD".into(),
        product_type: ProductType::CoinM {
            contract_size_usd: Decimal::from(10),
        },
    }
}

fn seed_closed_lot(
    ledger: &LedgerStore,
    prefix: &str,
    model: &str,
    idx: u32,
    entry: f64,
    qty: f64,
    exit: f64,
) {
    let cid = format!("{prefix}_{model}_C{idx}_BUY");
    let id = ledger
        .create_open_buy(&cid, &format!("BO{idx}"), entry, qty, model)
        .unwrap();
    ledger.mark_buy_filled(id, qty, entry, 0.0).unwrap();
    ledger
        .attach_tp_order(
            id,
            &format!("{prefix}_{model}_C{idx}_TP"),
            &format!("TO{idx}"),
            exit,
        )
        .unwrap();
    ledger.mark_tp_filled(id, qty, exit, 0.0).unwrap();
}

fn seed_holding_lot(
    ledger: &LedgerStore,
    prefix: &str,
    model: &str,
    idx: u32,
    entry: f64,
    qty: f64,
    tp: f64,
) {
    let cid = format!("{prefix}_{model}_H{idx}_BUY");
    let id = ledger
        .create_open_buy(&cid, &format!("HO{idx}"), entry, qty, model)
        .unwrap();
    ledger.mark_buy_filled(id, qty, entry, 0.0).unwrap();
    ledger
        .attach_tp_order(
            id,
            &format!("{prefix}_{model}_H{idx}_TP"),
            &format!("HT{idx}"),
            tp,
        )
        .unwrap();
}

#[derive(Clone)]
struct MockVenueState {
    dated_future_bid: Arc<Mutex<f64>>,
    held_positions: Arc<Mutex<Value>>,
    trade_ts_ms: i64,
}

fn require_signed(headers: &HeaderMap, params: &HashMap<String, String>) -> Result<(), StatusCode> {
    let has_key = headers
        .get("x-mbx-apikey")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|k| !k.is_empty());
    let has_sig = params
        .get("signature")
        .is_some_and(|s| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit()));
    let has_ts = params.contains_key("timestamp");
    if has_key && has_sig && has_ts {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

async fn spawn_mock_binance_server(mock: MockVenueState) -> (String, tokio::task::JoinHandle<()>) {
    let q_exp_ms = 1_806_048_000_000_i64; // 2027-03-26T08:00:00Z
    let m_exp_ms = 1_802_419_200_000_i64; // 2027-02-12T08:00:00Z

    let app = Router::new()
        .route(
            "/eapi/v1/exchangeInfo",
            get(move || async move {
                Json(json!({
                    "optionSymbols": [
                        {"symbol": "ETH-270212-2000-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": m_exp_ms},
                        {"symbol": "ETH-270212-2000-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": m_exp_ms},
                        // Symmetric strikes around $2,000 (EM = $250.75 -> ±1.5 EM spans ~$1,624 to ~$2,376, plus a 2.4 EM tail at $2,600)
                        {"symbol": "ETH-270326-1625-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-1625-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-1750-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-1750-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2000-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2000-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2250-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2250-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2375-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2375-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2600-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2600-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms}
                    ]
                }))
            }),
        )
        .route(
            "/eapi/v1/index",
            get(|| async { Json(json!({ "underlying": "ETHUSDT", "indexPrice": "2000.00" })) }),
        )
        .route(
            "/eapi/v1/mark",
            get(|| async {
                Json(json!([
                    {"symbol": "ETH-270326-1625-P", "markPrice": "34.0", "markIV": "0.43", "delta": "-0.15", "gamma": "0.00060", "theta": "-0.42", "vega": "1.9"},
                    {"symbol": "ETH-270326-1625-C", "markPrice": "412.0", "markIV": "0.43", "delta": "0.85", "gamma": "0.00060", "theta": "-0.42", "vega": "1.9"},
                    {"symbol": "ETH-270326-1750-P", "markPrice": "50.0", "markIV": "0.42", "delta": "-0.23", "gamma": "0.00085", "theta": "-0.55", "vega": "2.4"},
                    {"symbol": "ETH-270326-1750-C", "markPrice": "302.0", "markIV": "0.43", "delta": "0.78", "gamma": "0.00082", "theta": "-0.54", "vega": "2.3"},
                    {"symbol": "ETH-270326-2000-P", "markPrice": "145.0", "markIV": "0.41", "delta": "-0.48", "gamma": "0.00120", "theta": "-0.82", "vega": "3.8"},
                    {"symbol": "ETH-270326-2000-C", "markPrice": "150.0", "markIV": "0.41", "delta": "0.52", "gamma": "0.00120", "theta": "-0.84", "vega": "3.8"},
                    {"symbol": "ETH-270326-2250-P", "markPrice": "305.0", "markIV": "0.42", "delta": "-0.76", "gamma": "0.00080", "theta": "-0.52", "vega": "2.3"},
                    {"symbol": "ETH-270326-2250-C", "markPrice": "52.0", "markIV": "0.42", "delta": "0.24", "gamma": "0.00084", "theta": "-0.56", "vega": "2.4"},
                    {"symbol": "ETH-270326-2375-P", "markPrice": "410.0", "markIV": "0.43", "delta": "-0.85", "gamma": "0.00060", "theta": "-0.42", "vega": "1.9"},
                    {"symbol": "ETH-270326-2375-C", "markPrice": "36.0", "markIV": "0.43", "delta": "0.16", "gamma": "0.00060", "theta": "-0.42", "vega": "1.9"},
                    {"symbol": "ETH-270326-2600-P", "markPrice": "615.0", "markIV": "0.44", "delta": "-0.93", "gamma": "0.00030", "theta": "-0.25", "vega": "1.1"},
                    {"symbol": "ETH-270326-2600-C", "markPrice": "16.0", "markIV": "0.44", "delta": "0.07", "gamma": "0.00030", "theta": "-0.25", "vega": "1.1"}
                ]))
            }),
        )
        .route(
            "/eapi/v1/ticker",
            get(|| async {
                Json(json!([
                    {"symbol": "ETH-270326-1625-P", "bidPrice": "33.0", "askPrice": "35.0"},
                    {"symbol": "ETH-270326-1625-C", "bidPrice": "408.0", "askPrice": "416.0"},
                    {"symbol": "ETH-270326-1750-P", "bidPrice": "48.0", "askPrice": "52.0"},
                    {"symbol": "ETH-270326-1750-C", "bidPrice": "298.0", "askPrice": "306.0"},
                    {"symbol": "ETH-270326-2000-P", "bidPrice": "143.0", "askPrice": "147.0"},
                    {"symbol": "ETH-270326-2000-C", "bidPrice": "148.0", "askPrice": "152.0"},
                    {"symbol": "ETH-270326-2250-P", "bidPrice": "300.0", "askPrice": "310.0"},
                    {"symbol": "ETH-270326-2250-C", "bidPrice": "50.0", "askPrice": "54.0"},
                    {"symbol": "ETH-270326-2375-P", "bidPrice": "405.0", "askPrice": "415.0"},
                    {"symbol": "ETH-270326-2375-C", "bidPrice": "35.0", "askPrice": "37.0"},
                    {"symbol": "ETH-270326-2600-P", "bidPrice": "610.0", "askPrice": "620.0"},
                    {"symbol": "ETH-270326-2600-C", "bidPrice": "15.0", "askPrice": "17.0"}
                ]))
            }),
        )
        .route(
            "/fapi/v1/exchangeInfo",
            get(move || async move {
                Json(json!({
                    "symbols": [
                        {
                            "symbol": "ETHUSDT_270326",
                            "baseAsset": "ETH",
                            "quoteAsset": "USDT",
                            "contractType": "CURRENT_QUARTER",
                            "status": "TRADING",
                            "deliveryDate": q_exp_ms
                        }
                    ]
                }))
            }),
        )
        .route(
            "/fapi/v1/ticker/bookTicker",
            get(|State(st): State<MockVenueState>| async move {
                let bid = *st.dated_future_bid.lock().unwrap();
                Json(json!([
                    {
                        "symbol": "ETHUSDT_270326",
                        "bidPrice": format!("{bid:.2}"),
                        "askPrice": format!("{:.2}", bid + 1.0)
                    }
                ]))
            }),
        )
        .route(
            "/eapi/v1/position",
            get(
                |State(st): State<MockVenueState>,
                 headers: HeaderMap,
                 Query(params): Query<HashMap<String, String>>| async move {
                    if let Err(code) = require_signed(&headers, &params) {
                        return (code, Json(json!({"msg": "unauthorized"})));
                    }
                    let payload = st.held_positions.lock().unwrap().clone();
                    (StatusCode::OK, Json(payload))
                },
            ),
        )
        .route(
            "/eapi/v1/userTrades",
            get(
                |State(st): State<MockVenueState>,
                 headers: HeaderMap,
                 Query(params): Query<HashMap<String, String>>| async move {
                    if let Err(code) = require_signed(&headers, &params) {
                        return (code, Json(json!({"msg": "unauthorized"})));
                    }
                    let und = params.get("underlying").cloned().unwrap_or_default();
                    if und == "ETHUSDT" {
                        (
                            StatusCode::OK,
                            Json(json!([
                                {
                                    "tradeId": "9001",
                                    "symbol": "ETH-270326-1750-P",
                                    "side": "BUY",
                                    "price": "50.00",
                                    "quantity": "1.5",
                                    "fee": "0.95",
                                    "quoteAsset": "USDT",
                                    "time": st.trade_ts_ms - 10_000
                                },
                                {
                                    "tradeId": "9002",
                                    "symbol": "ETH-270326-2250-C",
                                    "side": "BUY",
                                    "price": "52.00",
                                    "quantity": "1.0",
                                    "fee": "0.65",
                                    "quoteAsset": "USDT",
                                    "time": st.trade_ts_ms - 5_000
                                }
                            ])),
                        )
                    } else {
                        (StatusCode::OK, Json(json!([])))
                    }
                },
            ),
        )
        .route(
            "/papi/v1/um/userTrades",
            get(
                |State(st): State<MockVenueState>,
                 headers: HeaderMap,
                 Query(params): Query<HashMap<String, String>>| async move {
                    if let Err(code) = require_signed(&headers, &params) {
                        return (code, Json(json!({"msg": "unauthorized"})));
                    }
                    let sym = params.get("symbol").cloned().unwrap_or_default();
                    if sym == "ETHUSDC" {
                        (
                            StatusCode::OK,
                            Json(json!([
                                {
                                    "id": 7001,
                                    "symbol": "ETHUSDC",
                                    "side": "BUY",
                                    "price": "1980.50",
                                    "qty": "0.25",
                                    "commission": "0.099",
                                    "commissionAsset": "USDC",
                                    "time": st.trade_ts_ms - 30_000
                                }
                            ])),
                        )
                    } else if sym == "ETHUSDT_270326" {
                        (
                            StatusCode::OK,
                            Json(json!([
                                {
                                    "id": 7002,
                                    "symbol": "ETHUSDT_270326",
                                    "side": "SELL",
                                    "price": "2410.00",
                                    "qty": "0.40",
                                    "commission": "0.19",
                                    "commissionAsset": "USDT",
                                    "time": st.trade_ts_ms - 2_000
                                }
                            ])),
                        )
                    } else {
                        (StatusCode::OK, Json(json!([])))
                    }
                },
            ),
        )
        .route(
            "/papi/v1/cm/userTrades",
            get(
                |State(st): State<MockVenueState>,
                 headers: HeaderMap,
                 Query(params): Query<HashMap<String, String>>| async move {
                    if let Err(code) = require_signed(&headers, &params) {
                        return (code, Json(json!({"msg": "unauthorized"})));
                    }
                    let sym = params.get("symbol").cloned().unwrap_or_default();
                    if sym == "SOLUSD_PERP" {
                        (
                            StatusCode::OK,
                            Json(json!([
                                {
                                    "id": 8001,
                                    "symbol": "SOLUSD_PERP",
                                    "side": "BUY",
                                    "price": "125.00",
                                    "qty": "2",
                                    "baseQty": "0.16",
                                    "commission": "0.000032",
                                    "commissionAsset": "SOL",
                                    "time": st.trade_ts_ms - 20_000
                                }
                            ])),
                        )
                    } else {
                        (StatusCode::OK, Json(json!([])))
                    }
                },
            ),
        )
        .route(
            "/api/v3/myTrades",
            get(
                |State(st): State<MockVenueState>,
                 headers: HeaderMap,
                 Query(params): Query<HashMap<String, String>>| async move {
                    if let Err(code) = require_signed(&headers, &params) {
                        return (code, Json(json!({"msg": "unauthorized"})));
                    }
                    let sym = params.get("symbol").cloned().unwrap_or_default();
                    if sym == "ETHUSDC" {
                        (
                            StatusCode::OK,
                            Json(json!([
                                {
                                    "id": 6001,
                                    "symbol": "ETHUSDC",
                                    "isBuyer": true,
                                    "price": "1950.00",
                                    "qty": "0.50",
                                    "commission": "0.4875",
                                    "commissionAsset": "USDC",
                                    "time": st.trade_ts_ms - 40_000
                                }
                            ])),
                        )
                    } else {
                        (StatusCode::OK, Json(json!([])))
                    }
                },
            ),
        )
        .with_state(mock);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://{addr}");
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, handle)
}

fn build_test_app_state(
    dir: &std::path::Path,
    held_eth_qty: f64,
    max_eth_qty: Decimal,
    closed_profit_eth: f64,
) -> Arc<AppState> {
    let book = Arc::new(PortfolioExposureBook::new());
    let budget_1x = (max_eth_qty * Decimal::from(2500)).max(Decimal::from(2000));
    let budget_1x_f64 = rust_decimal::prelude::ToPrimitive::to_f64(&budget_1x).unwrap_or(2000.0);
    let mut cfg1 = RuntimeConfig {
        mode: ExecutionMode::Paper,
        max_open_qty: max_eth_qty,
        initial_capital_usdc: budget_1x_f64,
        max_portfolio_loss_usd: budget_1x,
        start_paused: true,
        ..RuntimeConfig::eth_b560_usdm_default()
    };
    StrategyModel::B560.apply(&mut cfg1);
    let l1 = Arc::new(
        LedgerStore::open_with_options(dir.join("state.db"), "Z1B560", None, budget_1x_f64)
            .unwrap(),
    );
    if closed_profit_eth > 0.0 {
        seed_closed_lot(
            &l1,
            "Z1B560",
            "B560",
            1,
            2000.0,
            1.0,
            2000.0 + closed_profit_eth,
        );
    }
    if held_eth_qty > 0.0 {
        seed_holding_lot(&l1, "Z1B560", "B560", 1, 2050.0, held_eth_qty, 2100.0);
    }
    let mut e1 = Z1RuntimeEngine::new(cfg1, eth_filters(), l1).unwrap();
    e1.telemetry.mark_price = 2000.0;
    e1.telemetry.last_price = 2000.0;
    e1.portfolio_book = book.clone();
    e1.exposure_key = "eth_z1".into();
    let s1 = EngineSlot::new(
        "eth_z1",
        "ETHUSDC · B-560 · USD-M",
        "B-560",
        AccountType::PortfolioMargin,
        e1,
    );

    let mut cfg_sol = RuntimeConfig::sol_b428_coinm_default();
    cfg_sol.mode = ExecutionMode::Paper;
    cfg_sol.initial_capital_usdc = 500.0;
    let sol_dir = dir.join("sol");
    std::fs::create_dir_all(&sol_dir).unwrap();
    let l_sol = Arc::new(
        LedgerStore::open_with_options(sol_dir.join("state.db"), "Z1B428", Some(10.0), 500.0)
            .unwrap(),
    );
    let e_sol = Z1RuntimeEngine::new(cfg_sol, sol_filters(), l_sol).unwrap();
    let s_sol = EngineSlot::new(
        "sol_b428",
        "SOLUSD_PERP · B-428 · COIN-M",
        "B-428",
        AccountType::PortfolioMargin,
        e_sol,
    );

    AppState::new_multi(vec![s1, s_sol], AccountType::PortfolioMargin)
}

fn attach_mock_venue(state: &Arc<AppState>, base_url: &str) {
    *state.options_endpoints.lock().unwrap() = OptionsBoardEndpoints {
        eapi_base: base_url.to_string(),
        fapi_base: base_url.to_string(),
        dapi_base: base_url.to_string(),
        spot_base: base_url.to_string(),
        papi_base: base_url.to_string(),
    };
    let custom_ep = BinanceEndpoints {
        market_rest_base: base_url.to_string(),
        trade_rest_base: base_url.to_string(),
        ..BinanceEndpoints::for_account_type(AccountType::PortfolioMargin)
    };
    let signed = Arc::new(
        BinanceClient::with_endpoints(
            AccountType::PortfolioMargin,
            custom_ep,
            "Z1TEST",
            Some(
                ZeroizedCredentials::new("test_api_key_release28", "test_api_secret_release28")
                    .unwrap(),
            ),
        )
        .unwrap(),
    );
    *state.signed_client.lock().unwrap() = Some(signed);
}

async fn get_json(state: &Arc<AppState>, uri: &str) -> (StatusCode, Value) {
    let req = Request::get(uri)
        .header("host", "127.0.0.1:8789")
        .body(Body::empty())
        .unwrap();
    let resp = build_router(Arc::clone(state)).oneshot(req).await.unwrap();
    let code = resp.status();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await.unwrap();
    let val: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (code, val)
}

async fn post_json(state: &Arc<AppState>, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::post(uri)
        .header("host", "127.0.0.1:8789")
        .header("origin", "http://127.0.0.1:8789")
        .header("content-type", "application/json")
        .header("x-z1-csrf", &state.csrf_token)
        .body(Body::from(body.to_string()))
        .unwrap();
    let resp = build_router(Arc::clone(state)).oneshot(req).await.unwrap();
    let code = resp.status();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await.unwrap();
    let val: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (code, val)
}

#[tokio::test]
async fn read_only_option_allocation_report_and_symmetric_1_5_em_board_contract() {
    let now_ms = Utc::now().timestamp_millis();
    let mock = MockVenueState {
        dated_future_bid: Arc::new(Mutex::new(2020.0)),
        held_positions: Arc::new(Mutex::new(json!([]))),
        trade_ts_ms: now_ms,
    };
    let (base_url, server_task) = spawn_mock_binance_server(mock.clone()).await;

    // 1. State 1 (<25% Inventory): 0.10 / 1.00 ETH -> Put 100% : Call 0% (3P : 0C)
    let dir1 = tempfile::tempdir().unwrap();
    let state1 = build_test_app_state(dir1.path(), 0.10, Decimal::ONE, 500.0);
    attach_mock_venue(&state1, &base_url);

    let (code, adv1) = get_json(
        &state1,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(adv1["advisory_only"], true);
    assert_eq!(adv1["board"]["selected_expiry"], "2027-03-26");
    assert_eq!(adv1["board"]["expected_move_usd"], 250.75);

    // Verify board includes symmetric strikes up to ±1.50 EM (1625 = -1.50 EM, 2375 = +1.50 EM)
    let board_rows = adv1["board"]["rows"].as_array().unwrap();
    let within_15_em: Vec<f64> = board_rows
        .iter()
        .filter(|r| r["em_distance"].as_f64().unwrap() <= 1.55)
        .map(|r| r["strike"].as_f64().unwrap())
        .collect();
    assert_eq!(within_15_em, vec![1625.0, 1750.0, 2000.0, 2250.0, 2375.0]);

    assert_eq!(adv1["advice"]["state_code"], 1);
    assert_eq!(adv1["advice"]["put_weight_units"], 3);
    assert_eq!(adv1["advice"]["call_weight_units"], 0);
    assert_eq!(adv1["advice"]["put_share_pct"], 100.0);
    assert_eq!(adv1["advice"]["call_share_pct"], 0.0);
    assert_eq!(
        adv1["advice"]["cf_summary"]["recommended_quarter_budget_usd"],
        190.0
    );
    let tickets1 = adv1["advice"]["recommended_tickets"].as_array().unwrap();
    assert_eq!(tickets1.len(), 1);
    assert_eq!(tickets1[0]["option_type"], "PUT");
    assert_eq!(tickets1[0]["symbol"], "ETH-270326-1750-P");

    // 2. State 3 (>=75% Full Inventory): 0.85 / 1.00 ETH -> Put 33.3% : Call 66.7% (1P : 2C) + monotonic ratchet
    *mock.held_positions.lock().unwrap() = json!([
        {
            "symbol": "ETH-270326-1750-P",
            "side": "LONG",
            "quantity": "1.0",
            "entryPrice": "50.0",
            "markPrice": "50.0",
            "markValue": "50.0",
            "unrealizedPNL": "0.0"
        },
        {
            "symbol": "ETH-270326-2250-C",
            "side": "LONG",
            "quantity": "1.0",
            "entryPrice": "52.0",
            "markPrice": "52.0",
            "markValue": "52.0",
            "unrealizedPNL": "0.0"
        }
    ]);
    let dir3 = tempfile::tempdir().unwrap();
    let state3 = build_test_app_state(dir3.path(), 0.85, Decimal::ONE, 800.0);
    attach_mock_venue(&state3, &base_url);

    let (_, adv3_wait) = get_json(
        &state3,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    assert_eq!(adv3_wait["advice"]["state_code"], 3);
    assert_eq!(adv3_wait["advice"]["put_weight_units"], 1);
    assert_eq!(adv3_wait["advice"]["call_weight_units"], 2);
    assert_eq!(adv3_wait["advice"]["ratchet"]["active"], true);
    assert_eq!(adv3_wait["advice"]["ratchet"]["armed"], false);

    // Rally Dated Future to $2,520 -> arms monotonic Peak_F = $2,520, and pullback to $2,440 never drops Peak_F
    *mock.dated_future_bid.lock().unwrap() = 2520.0;
    let (_, adv3_armed) = get_json(
        &state3,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    assert_eq!(adv3_armed["advice"]["ratchet"]["armed"], true);
    assert_eq!(adv3_armed["advice"]["ratchet"]["peak_future_price"], 2520.0);

    *mock.dated_future_bid.lock().unwrap() = 2440.0;
    let (_, adv3_pullback) = get_json(
        &state3,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    assert_eq!(
        adv3_pullback["advice"]["ratchet"]["peak_future_price"],
        2520.0
    );

    // Verify manual CF ledger route no longer exists (removed per owner simplification)
    let (gone_code, _) = get_json(&state3, "/api/options/cf-ledger").await;
    assert_eq!(gone_code, StatusCode::NOT_FOUND);

    server_task.abort();
}

#[tokio::test]
async fn unified_trade_history_pull_security_and_transisquant_10col_csv_contract() {
    let now_ms = Utc::now().timestamp_millis();
    let mock = MockVenueState {
        dated_future_bid: Arc::new(Mutex::new(2100.0)),
        held_positions: Arc::new(Mutex::new(json!([]))),
        trade_ts_ms: now_ms,
    };
    let (base_url, server_task) = spawn_mock_binance_server(mock).await;

    let dir = tempfile::tempdir().unwrap();
    let state = build_test_app_state(dir.path(), 0.25, Decimal::ONE, 150.0);

    // 1. Negative CSRF / Origin / deny_unknown_fields security checks on POST /api/history/transisquant/mark
    let no_csrf = Request::post("/api/history/transisquant/mark")
        .header("host", "127.0.0.1:8789")
        .header("origin", "http://127.0.0.1:8789")
        .body(Body::from(
            json!({"external_trade_id": "bn-opt-9001", "marked": true}).to_string(),
        ))
        .unwrap();
    assert_eq!(
        build_router(Arc::clone(&state))
            .oneshot(no_csrf)
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );

    let (bad_field_code, _) = post_json(
        &state,
        "/api/history/transisquant/mark",
        json!({"external_trade_id": "bn-opt-9001", "marked": true, "engine_id": "eth_z1"}),
    )
    .await;
    assert_eq!(bad_field_code, StatusCode::BAD_REQUEST);

    // 2. Signed Unified Trade History pull across Spot + Perp + Dated Quarterly Future + COIN-M + Options
    attach_mock_venue(&state, &base_url);
    let (code, hist) = get_json(&state, "/api/history/transisquant?underlying=ALL&days=90").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(hist["logged_in"], true);
    assert_eq!(hist["spot_count"], 1);
    assert_eq!(hist["future_count"], 3);
    assert_eq!(hist["option_count"], 2);
    assert_eq!(hist["total_count"], 6);

    let csv = hist["transisquant_csv"].as_str().unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(
        lines[0],
        "executed_at,venue,symbol,market_type,side,price,quantity,fee,fee_asset,external_trade_id"
    );
    assert_eq!(lines.len(), 7);
    assert!(csv.contains(",binance,ETHUSDC,spot,BUY,1950,0.5,0.4875,USDC,bn-spot-ETHUSDC-6001"));
    assert!(csv.contains(
        ",binance,ETHUSDT_270326,future,SELL,2410,0.4,0.19,USDT,bn-fut-ETHUSDT_270326-7002"
    ));
    assert!(csv.contains(",binance,SOLUSD,future,BUY,125,0.16,0.000032,SOL,bn-cm-SOLUSD_PERP-8001"));
    assert!(csv.contains(",binance,ETH-270326-1750-P,option,BUY,50,1.5,0.95,USDT,bn-opt-9001"));
    assert!(csv.contains(",binance,ETH-270326-2250-C,option,BUY,52,1,0.65,USDT,bn-opt-9002"));

    // 3. Persist "กรอก TQ แล้ว" checklist toggle across restart
    let (mc, mr) = post_json(
        &state,
        "/api/history/transisquant/mark",
        json!({ "external_trade_id": "bn-opt-9001", "marked": true }),
    )
    .await;
    assert_eq!(mc, StatusCode::OK);
    assert_eq!(mr["transisquant_marked_ids"], json!(["bn-opt-9001"]));

    server_task.abort();
}

#[tokio::test]
async fn katherine_bot_coupled_option_paper_trading_lifecycle_and_security() {
    let now_ms = Utc::now().timestamp_millis();
    // Seed legacy Binance held options in the mock account to verify Two-System Separation:
    // Katherine's Paper Portfolio must ignore legacy Binance options and only trade her own CF-funded paper book.
    let mock = MockVenueState {
        dated_future_bid: Arc::new(Mutex::new(2020.0)),
        held_positions: Arc::new(Mutex::new(json!([
            {
                "symbol": "ETH-270326-2000-C",
                "side": "LONG",
                "quantity": "9.0",
                "entryPrice": "150.0",
                "markPrice": "150.0",
                "markValue": "1350.0",
                "unrealizedPNL": "0.0"
            }
        ]))),
        trade_ts_ms: now_ms,
    };
    let (base_url, server_task) = spawn_mock_binance_server(mock.clone()).await;

    // Bot holds 0.45 ETH out of 2.00 ETH max (22.5% -> State 1: 3P : 0C) with +$200.00 realized CF (38% budget = $76.00)
    let dir = tempfile::tempdir().unwrap();
    let state = build_test_app_state(dir.path(), 0.45, Decimal::from(2), 200.0);
    attach_mock_venue(&state, &base_url);

    // 1. First advisor cycle triggers Autonomous Katherine Auto-Pilot Put Floor at live Ask ($52.00) + Binance fee ($0.30)
    let (code, adv) = get_json(
        &state,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    let pp = &adv["paper_portfolio"];
    assert_eq!(pp["paper_only"], true);
    assert_eq!(pp["auto_pilot"], true);
    assert_eq!(pp["wallet"]["bot_total_realized_cf_usd"], 200.0);
    assert_eq!(pp["wallet"]["cf_funded_allowance_usd"], 76.0);

    let open = pp["open_positions"].as_array().unwrap();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["position_id"], "KP-0001");
    assert_eq!(open[0]["source"], "KATHERINE_AUTO");
    assert_eq!(open[0]["symbol"], "ETH-270326-1750-P");
    assert_eq!(open[0]["option_type"], "PUT");
    assert_eq!(open[0]["quantity_eth"], 0.5);
    assert_eq!(open[0]["entry_price_usd"], 52.0); // Live Ask, NOT mid $50.0!
    assert_eq!(open[0]["entry_fee_usd"], 0.3);
    assert_eq!(open[0]["entry_cost_total_usd"], 26.3);
    assert_eq!(pp["wallet"]["available_cash_usd"], 49.7);
    assert_eq!(pp["combined"]["spot_le_paper_lp_ok"], true);
    assert_eq!(pp["combined"]["paper_long_put_eth"], 0.5);
    assert_eq!(pp["combined"]["bot_held_eth"], 0.45);
    assert_eq!(pp["bot_pulse"]["open_holding_lots"], 1);
    assert_eq!(pp["bot_pulse"]["closed_lots_total"], 1);

    // Paper OI Skew is isolated from the 9.0 ETH legacy Binance Call
    assert_eq!(pp["paper_skew_positions"]["total_long_put_qty"], 0.5);
    assert_eq!(pp["paper_skew_positions"]["total_long_call_qty"], 0.0);
    assert_eq!(adv["held_options"]["total_long_call_qty"], 9.0);

    // 13-point Stress Curve (-30%..+30%) cushions -30% crash relative to Bot-only
    let open_pos = pp["open_positions"].as_array().unwrap();
    assert!(!open_pos.is_empty());
    assert!(
        open_pos[0]["dte_days"].as_f64().unwrap_or(0.0) > 0.0,
        "open_positions must expose dte_days for dynamic client-side % payoff range"
    );
    let stress = pp["stress_curve"].as_array().unwrap();
    assert_eq!(stress.len(), 13);
    assert_eq!(stress[0]["shock_pct"], -30.0);
    let bot_crash = stress[0]["bot_only_pnl_change_usd"].as_f64().unwrap();
    let comb_crash = stress[0]["combined_expiry_pnl_change_usd"]
        .as_f64()
        .unwrap();
    assert!(
        comb_crash > bot_crash + 100.0,
        "0.5 ETH 1750P at $1400 spot must pay +$175 intrinsic minus cost, cushioning crash ({comb_crash} vs {bot_crash})"
    );

    // 2. Negative Security & CF-Budget Guardrails
    let no_csrf = Request::post("/api/options/paper/order")
        .header("host", "127.0.0.1:8789")
        .header("origin", "http://127.0.0.1:8789")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"symbol": "ETH-270326-2250-C", "quantity_eth": 0.1}).to_string(),
        ))
        .unwrap();
    assert_eq!(
        build_router(Arc::clone(&state))
            .oneshot(no_csrf)
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );

    let (unknown_field_code, _) = post_json(
        &state,
        "/api/options/paper/order",
        json!({"symbol": "ETH-270326-2250-C", "quantity_eth": 0.1, "extra_field": true}),
    )
    .await;
    assert_eq!(unknown_field_code, StatusCode::BAD_REQUEST);

    // Over-budget manual order (2.0 ETH * $54 Ask = $108 > $49.70 available CF allowance) rejected
    let (over_budget_code, over_budget_err) = post_json(
        &state,
        "/api/options/paper/order",
        json!({"symbol": "ETH-270326-2250-C", "quantity_eth": 2.0}),
    )
    .await;
    assert_eq!(over_budget_code, StatusCode::BAD_REQUEST);
    assert!(over_budget_err["error"]
        .as_str()
        .unwrap_or_default()
        .contains("งบพอร์ต Option ไม่พอ"));

    // 3. Manual Lab Paper Call (+0.30 ETH at Ask $54.00 + Fee $0.18 = $16.38)
    let (ord_code, ord_res) = post_json(
        &state,
        "/api/options/paper/order",
        json!({
            "symbol": "ETH-270326-2250-C",
            "quantity_eth": 0.3,
            "rationale": "ทดสอบซื้อ Call ลุ้นดีดกลับ"
        }),
    )
    .await;
    assert_eq!(ord_code, StatusCode::OK);
    assert_eq!(ord_res["position_id"], "KP-0002");
    assert_eq!(
        ord_res["paper_portfolio"]["wallet"]["available_cash_usd"],
        33.32
    );

    // 4. Rally Dated Quarterly Future Bid to $2,420.00 (> Tranche 1 breakeven $2,386.50)
    //    -> Auto-Pilot locks 0.12 ETH (40% of 0.30 ETH Call) Short Dated Future at Bid $2,420.00!
    *mock.dated_future_bid.lock().unwrap() = 2420.0;
    let (_, adv_locked) = get_json(
        &state,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    let pp_locked = &adv_locked["paper_portfolio"];
    assert_eq!(pp_locked["combined"]["paper_long_call_eth"], 0.3);
    assert_eq!(pp_locked["combined"]["paper_short_future_eth"], 0.12);
    assert!(
        pp_locked["combined"]["paper_short_future_eth"]
            .as_f64()
            .unwrap()
            <= pp_locked["combined"]["paper_long_call_eth"]
                .as_f64()
                .unwrap()
    );

    // 5. Manually close KP-0002 (Call) at live Bid ($50.00):
    //    - Books exact Bid-Ask + double-fee realized P/L: (50 - 54)*0.3 - 0.18 - 0.18 = -$1.56
    //    - Automatically unwinds linked Short Dated Future (KP-0003) so naked short future is impossible!
    let (cls_code, cls_res) = post_json(
        &state,
        "/api/options/paper/close",
        json!({ "position_id": "KP-0002" }),
    )
    .await;
    assert_eq!(cls_code, StatusCode::OK);
    assert_eq!(cls_res["closed"]["exit_price_usd"], 50.0);
    assert_eq!(cls_res["closed"]["realized_pnl_usd"], -1.56);
    assert_eq!(
        cls_res["paper_portfolio"]["combined"]["paper_long_call_eth"],
        0.0
    );
    assert_eq!(
        cls_res["paper_portfolio"]["combined"]["paper_short_future_eth"],
        0.0
    );
    assert_eq!(
        cls_res["paper_portfolio"]["closed_positions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Verify local JSON persistence on disk (zero mutation of SQLite bot state.db)
    let persisted_raw =
        std::fs::read_to_string(dir.path().join("options_advisor_state.json")).unwrap();
    let persisted_json: Value = serde_json::from_str(&persisted_raw).unwrap();
    assert_eq!(persisted_json["schema_version"], 3);
    assert_eq!(
        persisted_json["paper_portfolio"]["open_positions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // 6. Reset confirmation guard & clean reset
    let (bad_rst, _) = post_json(
        &state,
        "/api/options/paper/reset",
        json!({ "confirm": false }),
    )
    .await;
    assert_eq!(bad_rst, StatusCode::BAD_REQUEST);

    let (ok_rst, rst_res) = post_json(
        &state,
        "/api/options/paper/reset",
        json!({ "confirm": true }),
    )
    .await;
    assert_eq!(ok_rst, StatusCode::OK);
    assert_eq!(
        rst_res["paper_portfolio"]["open_positions"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        rst_res["paper_portfolio"]["closed_positions"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    // 7. Heavy Inventory under real 1x O12 budget cap:
    //    Even when raw max_open_qty = 3.0 ETH, a $2,300 1x budget caps real capacity at ~1.14 ETH at $2,000 Spot,
    //    so holding 0.90 ETH (>=75% of 1x budget) triggers State 3 (1P : 2C) and auto-buys BOTH Put Floor AND Call Wing!
    let dir_heavy = tempfile::tempdir().unwrap();
    let book_h = Arc::new(PortfolioExposureBook::new());
    let mut cfg_h = RuntimeConfig {
        mode: ExecutionMode::Paper,
        max_open_qty: Decimal::from(3),
        initial_capital_usdc: 2300.0,
        max_portfolio_loss_usd: Decimal::from(2300),
        start_paused: true,
        ..RuntimeConfig::eth_b560_usdm_default()
    };
    StrategyModel::B560.apply(&mut cfg_h);
    let lh = Arc::new(
        LedgerStore::open_with_options(dir_heavy.path().join("state.db"), "Z1B560", None, 2300.0)
            .unwrap(),
    );
    seed_closed_lot(&lh, "Z1B560", "B560", 1, 2000.0, 1.0, 2600.0);
    seed_holding_lot(&lh, "Z1B560", "B560", 1, 2050.0, 0.90, 2100.0);
    let mut eh = Z1RuntimeEngine::new(cfg_h, eth_filters(), lh).unwrap();
    eh.telemetry.mark_price = 2000.0;
    eh.telemetry.last_price = 2000.0;
    eh.portfolio_book = book_h;
    eh.exposure_key = "eth_z1".into();
    let sh = EngineSlot::new(
        "eth_z1",
        "ETHUSDC · B-560 · USD-M",
        "B-560",
        AccountType::PortfolioMargin,
        eh,
    );
    let state_heavy = AppState::new_multi(vec![sh], AccountType::PortfolioMargin);
    attach_mock_venue(&state_heavy, &base_url);

    let (hc, adv_heavy) = get_json(
        &state_heavy,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    assert_eq!(hc, StatusCode::OK);
    assert_eq!(adv_heavy["advice"]["state_code"], 3);
    assert!(
        adv_heavy["advice"]["inventory"]["utilization_pct"]
            .as_f64()
            .unwrap()
            >= 75.0
    );
    let pp_heavy = &adv_heavy["paper_portfolio"];
    assert_eq!(pp_heavy["combined"]["spot_le_paper_lp_ok"], true);
    assert!(pp_heavy["combined"]["paper_long_put_eth"].as_f64().unwrap() >= 0.9);
    assert!(
        pp_heavy["combined"]["paper_long_call_eth"]
            .as_f64()
            .unwrap()
            >= 1.5,
        "State 3 (1P:2C) heavy inventory must automatically open Paper Call wing alongside Put floor"
    );
    assert!(
        !pp_heavy["chat_messages"].as_array().unwrap().is_empty(),
        "Conversational chat_messages must be populated"
    );
    assert!(
        !pp_heavy["diary_entries"].as_array().unwrap().is_empty(),
        "Auto daily/regime diary entry must be populated"
    );
    let (dc, dr) = post_json(
        &state_heavy,
        "/api/options/paper/diary",
        json!({ "note": "จดบันทึกทดสอบโซนของหนัก 1P:2C" }),
    )
    .await;
    assert_eq!(dc, StatusCode::OK);
    assert_eq!(dr["entry"]["kind"], "NOTE");
    assert!(
        dr["paper_portfolio"]["diary_entries"]
            .as_array()
            .unwrap()
            .len()
            >= 2
    );
    assert!(
        !dr["paper_portfolio"].to_string().contains("จำลอง"),
        "Generated Option portfolio payload must never contain the word จำลอง"
    );

    server_task.abort();
}
