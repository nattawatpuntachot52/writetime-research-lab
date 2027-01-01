//! Honest Integration & Contract Tests for Z1 Release 2.8:
//! 1. Local-TCP Mock Binance Options (`eapi`), Delivery Futures (`fapi`), PM Futures (`papi`), and Spot (`api`)
//!    exercised end-to-end through `z1_runtime::build_router(state)`.
//! 2. 4-State `O1–O15` Inventory × 3M Quarterly Options Advisor (`State 1 Pure Put`, `State 3 1:1 LP + 2C:1P Strap`,
//!    `Spot <= LP`, `Short Future <= LC`, `O3` surface validation, and Monotonic Floored 2-Tranche Dated Future Ratchet).
//! 3. Monthly CF-to-Option Allocation Ledger (`YYYY-MM` rollup, `external_trade_id` deduplication, voiding, disk reload,
//!    strict `principal_delta == 0.0` isolation from bot 1x capital, and negative CSRF / Origin / `deny_unknown_fields` checks).
//! 4. Unified `Spot + Future + Option` Trade History Puller & exact 10-column `TransisQuant` Canonical CSV contract.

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
    // Future 3M quarterly date: 2027-03-26 (~84 DTE from 2027-01-01) and a non-quarterly date 2027-02-12
    let q_exp_ms = 1_806_048_000_000_i64; // 2027-03-26T08:00:00Z
    let m_exp_ms = 1_802_419_200_000_i64; // 2027-02-12T08:00:00Z

    let app = Router::new()
        .route(
            "/eapi/v1/exchangeInfo",
            get(move || async move {
                Json(json!({
                    "optionSymbols": [
                        // Non-quarterly monthly option (must be filtered out when only_quarterly=true)
                        {"symbol": "ETH-270212-2000-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": m_exp_ms},
                        {"symbol": "ETH-270212-2000-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": m_exp_ms},
                        // 3M Quarterly Series: 2027-03-26 (270326, March day 26 >= 22)
                        {"symbol": "ETH-270326-1750-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-1750-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2000-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2000-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2250-P", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms},
                        {"symbol": "ETH-270326-2250-C", "underlying": "ETHUSDT", "status": "TRADING", "expiryDate": q_exp_ms}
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
                    {"symbol": "ETH-270326-1750-P", "markPrice": "50.0", "markIV": "0.42", "delta": "-0.23", "gamma": "0.00085", "theta": "-0.55", "vega": "2.4"},
                    {"symbol": "ETH-270326-1750-C", "markPrice": "302.0", "markIV": "0.43", "delta": "0.78", "gamma": "0.00082", "theta": "-0.54", "vega": "2.3"},
                    {"symbol": "ETH-270326-2000-P", "markPrice": "145.0", "markIV": "0.41", "delta": "-0.48", "gamma": "0.00120", "theta": "-0.82", "vega": "3.8"},
                    {"symbol": "ETH-270326-2000-C", "markPrice": "150.0", "markIV": "0.41", "delta": "0.52", "gamma": "0.00120", "theta": "-0.84", "vega": "3.8"},
                    {"symbol": "ETH-270326-2250-P", "markPrice": "305.0", "markIV": "0.42", "delta": "-0.76", "gamma": "0.00080", "theta": "-0.52", "vega": "2.3"},
                    {"symbol": "ETH-270326-2250-C", "markPrice": "52.0", "markIV": "0.42", "delta": "0.24", "gamma": "0.00084", "theta": "-0.56", "vega": "2.4"}
                ]))
            }),
        )
        .route(
            "/eapi/v1/ticker",
            get(|| async {
                Json(json!([
                    {"symbol": "ETH-270326-1750-P", "bidPrice": "48.0", "askPrice": "52.0"},
                    {"symbol": "ETH-270326-1750-C", "bidPrice": "298.0", "askPrice": "306.0"},
                    {"symbol": "ETH-270326-2000-P", "bidPrice": "143.0", "askPrice": "147.0"},
                    {"symbol": "ETH-270326-2000-C", "bidPrice": "148.0", "askPrice": "152.0"},
                    {"symbol": "ETH-270326-2250-P", "bidPrice": "300.0", "askPrice": "310.0"},
                    {"symbol": "ETH-270326-2250-C", "bidPrice": "50.0", "askPrice": "54.0"}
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
    let mut cfg1 = RuntimeConfig {
        mode: ExecutionMode::Paper,
        max_open_qty: max_eth_qty,
        initial_capital_usdc: 2000.0,
        max_portfolio_loss_usd: Decimal::from(2000),
        start_paused: true,
        ..RuntimeConfig::eth_b560_usdm_default()
    };
    StrategyModel::B560.apply(&mut cfg1);
    let l1 = Arc::new(
        LedgerStore::open_with_options(dir.join("state.db"), "Z1B560", None, 2000.0).unwrap(),
    );
    if closed_profit_eth > 0.0 {
        // 1.0 ETH bought at 2000, sold at 2000 + closed_profit_eth -> exact realized CF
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
async fn local_tcp_mock_binance_option_board_and_4state_advisor_contract() {
    let now_ms = Utc::now().timestamp_millis();
    let mock = MockVenueState {
        dated_future_bid: Arc::new(Mutex::new(2020.0)),
        held_positions: Arc::new(Mutex::new(json!([]))),
        trade_ts_ms: now_ms,
    };
    let (base_url, server_task) = spawn_mock_binance_server(mock.clone()).await;

    // 1. State 1 (Light Inventory < 25%): 0.10 / 1.00 ETH (10%), Realized CF = +$500 -> Budget 38% = $190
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
    // Non-quarterly 2027-02-12 filtered out; 3M Quarterly 2027-03-26 selected!
    assert_eq!(adv1["board"]["selected_expiry"], "2027-03-26");
    assert_eq!(adv1["board"]["selected_is_quarterly"], true);
    assert_eq!(adv1["board"]["atm_strike"], 2000.0);
    // ATM straddle = 150 + 145 = 295 -> 1.0x EM = 0.85 * 295 = 250.75
    assert_eq!(adv1["board"]["atm_straddle_usd"], 295.0);
    assert_eq!(adv1["board"]["expected_move_usd"], 250.75);
    assert_eq!(adv1["board"]["dated_future"]["symbol"], "ETHUSDT_270326");
    assert_eq!(
        adv1["board"]["o3_surface_sanity"]["surface_sanity_ok"],
        true
    );

    // State 1 must recommend Pure Put (3P : 0C) near 1.0x EM ($1,750 Put)
    assert_eq!(adv1["advice"]["state_code"], 1);
    assert_eq!(adv1["advice"]["budget_cap_usd"], 190.0);
    let tickets1 = adv1["advice"]["recommended_tickets"].as_array().unwrap();
    assert_eq!(tickets1.len(), 1);
    assert_eq!(tickets1[0]["option_type"], "PUT");
    assert_eq!(tickets1[0]["symbol"], "ETH-270326-1750-P");
    assert!(adv1["advice"]["post_advice_lp_total_eth"].as_f64().unwrap() >= 0.10);
    assert_eq!(adv1["advice"]["post_advice_lc_total_eth"], 0.0);

    // 2. State 3 (Full Inventory >= 75%): 0.85 / 1.00 ETH (85%), Realized CF = +$800 -> Budget 38% = $304
    // Also simulate held 1.0 ETH Long Put + 1.0 ETH Long Call on Binance (/eapi/v1/position)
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

    // Record $102 monthly option spend so ratchet uses exact ticket cost $102
    let (p_code, _) = post_json(
        &state3,
        "/api/options/cf-ledger",
        json!({
            "kind": "OPTION_SPEND",
            "amount_usd": 102.0,
            "symbol": "ETH-270326-2250-C",
            "quantity": 1.0,
            "unit_price": 52.0,
            "note": "Suite LP+LC Q1"
        }),
    )
    .await;
    assert_eq!(p_code, StatusCode::OK);

    // At Dated Future = $2,020 (below F_arm = 2250 + 1.15 * (102 / 0.85) = $2,388): unarmed!
    let (_, adv3_wait) = get_json(
        &state3,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true&short_future_eth=0.0",
    )
    .await;
    assert_eq!(adv3_wait["advice"]["state_code"], 3);
    assert_eq!(adv3_wait["advice"]["invariants"]["spot_le_lp_ok"], true);
    assert_eq!(
        adv3_wait["advice"]["invariants"]["short_future_le_lc_ok"],
        true
    );
    assert_eq!(adv3_wait["advice"]["ratchet"]["active"], true);
    assert_eq!(adv3_wait["advice"]["ratchet"]["armed"], false);
    assert_eq!(adv3_wait["advice"]["ratchet"]["tranche1_qty_40pct"], 0.4);
    assert_eq!(adv3_wait["advice"]["ratchet"]["tranche2_qty_45pct"], 0.45);
    assert_eq!(adv3_wait["advice"]["ratchet"]["runner_qty_15pct"], 0.15);

    // Now rally Dated Future to $2,520 (>= F_arm $2,388) -> arms ratchet and records Peak_F = $2,520!
    *mock.dated_future_bid.lock().unwrap() = 2520.0;
    let (_, adv3_armed) = get_json(
        &state3,
        "/api/options/advisor?underlying=ETH&only_quarterly=true&refresh=true",
    )
    .await;
    assert_eq!(adv3_armed["advice"]["ratchet"]["armed"], true);
    assert_eq!(adv3_armed["advice"]["ratchet"]["peak_future_price"], 2520.0);
    let trig_high = adv3_armed["advice"]["ratchet"]["dynamic_stop_sell_trigger"]
        .as_f64()
        .unwrap();
    let be_floor = adv3_armed["advice"]["ratchet"]["breakeven_floor_future_price"]
        .as_f64()
        .unwrap();
    // trail_dist = 0.40 * 250.75 = 100.30 -> 2520 - 100.30 = 2419.70 > breakeven floor 2370.00
    assert!((trig_high - 2419.70).abs() < 0.05);
    assert!(trig_high > be_floor);

    // Pull back Dated Future to $2,440 -> Peak_F MUST remain monotonic at $2,520 (never drops!)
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
    assert_eq!(
        adv3_pullback["advice"]["ratchet"]["dynamic_stop_sell_trigger"]
            .as_f64()
            .unwrap(),
        trig_high
    );

    // Reset Peak_F cleanly for next quarter
    let (rst_code, _) = post_json(
        &state3,
        "/api/options/ratchet/reset",
        json!({ "series_key": "ALL" }),
    )
    .await;
    assert_eq!(rst_code, StatusCode::OK);

    server_task.abort();
}

#[tokio::test]
async fn monthly_cf_to_option_ledger_preserves_sacred_principal_and_enforces_csrf() {
    let dir = tempfile::tempdir().unwrap();
    // Bot earned +$320 realized CF on $2,000 sacred 1x principal
    let state = build_test_app_state(dir.path(), 0.25, Decimal::ONE, 320.0);

    // Snapshot Master ETH sacred 1x capital & O12 cap BEFORE any option CF deductions
    let (ov_code1, ov_before) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(ov_code1, StatusCode::OK);
    let eth_before = ov_before["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["symbol"] == "ETHUSDC")
        .unwrap()
        .clone();

    // 1. Negative Security Checks: missing CSRF, cross-origin, and unknown fields MUST fail closed!
    let no_csrf = Request::post("/api/options/cf-ledger")
        .header("host", "127.0.0.1:8789")
        .header("origin", "http://127.0.0.1:8789")
        .body(Body::from(
            json!({"kind": "OPTION_SPEND", "amount_usd": 50.0}).to_string(),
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

    let evil_origin = Request::post("/api/options/cf-ledger")
        .header("host", "127.0.0.1:8789")
        .header("origin", "https://evil.example")
        .header("x-z1-csrf", &state.csrf_token)
        .body(Body::from(
            json!({"kind": "OPTION_SPEND", "amount_usd": 50.0}).to_string(),
        ))
        .unwrap();
    assert_eq!(
        build_router(Arc::clone(&state))
            .oneshot(evil_origin)
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );

    // `deny_unknown_fields` must reject injected `engine_id` or extra keys with 400 Bad Request
    let (bad_field_code, _) = post_json(
        &state,
        "/api/options/cf-ledger",
        json!({"kind": "OPTION_SPEND", "amount_usd": 50.0, "engine_id": "eth_z1"}),
    )
    .await;
    assert_eq!(bad_field_code, StatusCode::BAD_REQUEST);

    // 2. Record monthly option purchase ($95) with external_trade_id
    let (c1, r1) = post_json(
        &state,
        "/api/options/cf-ledger",
        json!({
            "kind": "OPTION_SPEND",
            "month_ym": "2027-01",
            "symbol": "ETH-270326-1750-P",
            "quantity": 1.9,
            "unit_price": 50.0,
            "amount_usd": 95.0,
            "external_trade_id": "bn-opt-9001",
            "note": "Q1 Put Wing"
        }),
    )
    .await;
    assert_eq!(c1, StatusCode::OK);
    let entry_id = r1["entry"]["entry_id"].as_str().unwrap().to_string();
    assert_eq!(r1["cf_ledger"]["total_earned_bot_cf_usd"], 320.0);
    assert_eq!(r1["cf_ledger"]["total_option_spend_usd"], 95.0);
    assert_eq!(r1["cf_ledger"]["net_available_cf_reserve_usd"], 225.0);

    // Duplicate external_trade_id must be rejected with 409 Conflict (prevents double deduction!)
    let (dup_code, _) = post_json(
        &state,
        "/api/options/cf-ledger",
        json!({
            "kind": "OPTION_SPEND",
            "month_ym": "2027-01",
            "amount_usd": 95.0,
            "external_trade_id": "bn-opt-9001"
        }),
    )
    .await;
    assert_eq!(dup_code, StatusCode::CONFLICT);

    // 3. Record Option Payout (+$180)
    let (c2, r2) = post_json(
        &state,
        "/api/options/cf-ledger",
        json!({
            "kind": "OPTION_PAYOUT",
            "month_ym": "2027-01",
            "symbol": "ETH-270326-1750-P",
            "amount_usd": 180.0,
            "note": "Closed Put ITM"
        }),
    )
    .await;
    assert_eq!(c2, StatusCode::OK);
    assert_eq!(r2["cf_ledger"]["net_available_cf_reserve_usd"], 405.0);

    // 4. Verify Sacred Principal Isolation (`principal_delta == 0.0` across Master & Sleeve!)
    let (_, ov_after) = get_json(&state, "/api/portfolio/overview").await;
    let eth_after = ov_after["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["symbol"] == "ETHUSDC")
        .unwrap();
    assert_eq!(eth_before["capital_usd"], eth_after["capital_usd"]);
    assert_eq!(
        eth_before["allocated_capital_usd"],
        eth_after["allocated_capital_usd"]
    );
    assert_eq!(eth_before["o12_cap_usd"], eth_after["o12_cap_usd"]);
    assert_eq!(
        eth_before["total_max_open_qty"],
        eth_after["total_max_open_qty"]
    );

    // 5. Void the $95 spend entry -> reserve increases to 320 + 180 = $500, and survives restart!
    let (vc, vr) = post_json(
        &state,
        "/api/options/cf-ledger/void",
        json!({ "entry_id": entry_id }),
    )
    .await;
    assert_eq!(vc, StatusCode::OK);
    assert_eq!(vr["cf_ledger"]["total_option_spend_usd"], 0.0);
    assert_eq!(vr["cf_ledger"]["net_available_cf_reserve_usd"], 500.0);

    drop(state);
    let reloaded = build_test_app_state(dir.path(), 0.0, Decimal::ONE, 0.0);
    let (rc, rl) = get_json(&reloaded, "/api/options/cf-ledger").await;
    assert_eq!(rc, StatusCode::OK);
    assert_eq!(rl["total_option_payout_usd"], 180.0);
    assert_eq!(rl["total_option_spend_usd"], 0.0);
}

#[tokio::test]
async fn unified_trade_history_pull_and_transisquant_10col_csv_contract() {
    let now_ms = Utc::now().timestamp_millis();
    let mock = MockVenueState {
        dated_future_bid: Arc::new(Mutex::new(2100.0)),
        held_positions: Arc::new(Mutex::new(json!([]))),
        trade_ts_ms: now_ms,
    };
    let (base_url, server_task) = spawn_mock_binance_server(mock).await;

    let dir = tempfile::tempdir().unwrap();
    let state = build_test_app_state(dir.path(), 0.25, Decimal::ONE, 150.0);

    // 1. Before API Login: falls back cleanly to local Z1 SQLite ledger fills without error
    let (off_code, off_hist) =
        get_json(&state, "/api/history/transisquant?underlying=ETH&days=30").await;
    assert_eq!(off_code, StatusCode::OK);
    assert_eq!(off_hist["logged_in"], false);
    assert!(off_hist["future_count"].as_u64().unwrap() >= 2);

    // 2. After attaching Signed Binance Client: pulls Spot + Perp Future + Dated Quarterly Future + COIN-M + Options!
    attach_mock_venue(&state, &base_url);
    let (code, hist) = get_json(&state, "/api/history/transisquant?underlying=ALL&days=90").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(hist["logged_in"], true);
    assert_eq!(hist["spot_count"], 1);
    assert_eq!(hist["future_count"], 3); // ETHUSDC perp + ETHUSDT_270326 dated + SOLUSD_PERP->SOLUSD coin-m
    assert_eq!(hist["option_count"], 2); // ETH-270326-1750-P + ETH-270326-2250-C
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
    // COIN-M SOLUSD_PERP stripped to SOLUSD so TransisQuant BINANCE_PAIR_PATTERN accepts it cleanly
    assert!(csv.contains(",binance,SOLUSD,future,BUY,125,0.16,0.000032,SOL,bn-cm-SOLUSD_PERP-8001"));
    assert!(csv.contains(",binance,ETH-270326-1750-P,option,BUY,50,1.5,0.95,USDT,bn-opt-9001"));
    assert!(csv.contains(",binance,ETH-270326-2250-C,option,BUY,52,1,0.65,USDT,bn-opt-9002"));

    // 3. Persist "กรอก TQ แล้ว" checklist toggle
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
