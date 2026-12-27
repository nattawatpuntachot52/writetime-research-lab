use std::str::FromStr;
use std::sync::{Arc, Mutex};

use exchange_binance::{
    build_market_stream_urls, coinm_pair_from_symbol, parse_book_ticker, parse_exchange_order,
    parse_klines_1m, parse_mark_price, parse_market_ws_frame, parse_position_risk,
    parse_symbol_filters_from_exchange_info, parse_user_trades, parse_user_ws_frame, AccountType,
    BinanceClient, BinanceEndpoints, ExchangeError, ExchangeVenue, MarketKind, MarketWsEvent,
    OrderTradeUpdate, UserWsDemuxer, UserWsEvent, UserWsRouteKey, ZeroizedCredentials,
};
use rust_decimal::Decimal;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use trading_core::ProductType;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal")
}

#[test]
fn endpoints_and_account_types_cover_um_coinm_papi_and_standard() {
    // Existing USD-M Portfolio Margin unchanged
    let pm_um = BinanceEndpoints::for_account_type(AccountType::PortfolioMargin);
    assert_eq!(pm_um.market_rest_base, "https://fapi.binance.com");
    assert_eq!(pm_um.trade_rest_base, "https://papi.binance.com");
    assert_eq!(pm_um.order_prefix_path, "/papi/v1/um");
    assert_eq!(pm_um.market_api_prefix, "/fapi/v1");
    assert_eq!(pm_um.public_ws_base, "wss://fstream.binance.com/public");
    assert_eq!(pm_um.market_ws_base, "wss://fstream.binance.com/market");
    assert_eq!(pm_um.user_ws_base, "wss://fstream.binance.com/pm/ws");
    assert_eq!(pm_um.market_kind, MarketKind::UsdM);

    let um_urls = build_market_stream_urls(&pm_um, "ETHUSDC");
    assert_eq!(
        um_urls.book_url,
        "wss://fstream.binance.com/public/stream?streams=ethusdc@bookTicker"
    );
    assert_eq!(
        um_urls.kline_url,
        "wss://fstream.binance.com/market/stream?streams=ethusdc@kline_1m"
    );
    assert_eq!(
        um_urls.depth_url,
        "wss://fstream.binance.com/public/stream?streams=ethusdc@depth20@500ms"
    );

    // Portfolio Margin COIN-M (SOLUSD_PERP on same PAPI account)
    let pm_cm = BinanceEndpoints::for_account_type(AccountType::PortfolioMarginCoinM);
    assert_eq!(pm_cm.market_rest_base, "https://dapi.binance.com");
    assert_eq!(pm_cm.trade_rest_base, "https://papi.binance.com");
    assert_eq!(pm_cm.order_prefix_path, "/papi/v1/cm");
    assert_eq!(pm_cm.market_api_prefix, "/dapi/v1");
    assert_eq!(pm_cm.public_ws_base, "wss://dstream.binance.com");
    assert_eq!(pm_cm.market_ws_base, "wss://dstream.binance.com");
    assert_eq!(pm_cm.user_ws_base, "wss://fstream.binance.com/pm/ws");
    assert_eq!(pm_cm.market_kind, MarketKind::CoinM);
    assert_eq!(
        BinanceEndpoints::for_account_and_market(AccountType::PortfolioMargin, MarketKind::CoinM),
        pm_cm
    );

    let cm_urls = build_market_stream_urls(&pm_cm, "SOLUSD_PERP");
    assert_eq!(
        cm_urls.book_url,
        "wss://dstream.binance.com/stream?streams=solusd_perp@bookTicker"
    );
    assert_eq!(
        cm_urls.kline_url,
        "wss://dstream.binance.com/stream?streams=solusd_perp@kline_1m"
    );
    assert_eq!(
        cm_urls.depth_url,
        "wss://dstream.binance.com/stream?streams=solusd_perp@depth20@100ms"
    );

    // Standard COIN-M
    let std_cm = BinanceEndpoints::for_account_type(AccountType::StandardCoinM);
    assert_eq!(std_cm.market_rest_base, "https://dapi.binance.com");
    assert_eq!(std_cm.trade_rest_base, "https://dapi.binance.com");
    assert_eq!(std_cm.order_prefix_path, "/dapi/v1");
    assert_eq!(std_cm.market_api_prefix, "/dapi/v1");
    assert_eq!(std_cm.public_ws_base, "wss://dstream.binance.com");
    assert_eq!(std_cm.user_ws_base, "wss://dstream.binance.com/ws");
    assert_eq!(std_cm.market_kind, MarketKind::CoinM);

    // AccountType parsing aliases
    assert_eq!(
        AccountType::parse("PORTFOLIO_MARGIN_COIN_M").unwrap(),
        AccountType::PortfolioMarginCoinM
    );
    assert_eq!(
        AccountType::parse("PM_CM").unwrap(),
        AccountType::PortfolioMarginCoinM
    );
    assert_eq!(
        AccountType::parse("STANDARD_COIN_M").unwrap(),
        AccountType::StandardCoinM
    );
    assert_eq!(
        AccountType::parse("DAPI").unwrap(),
        AccountType::StandardCoinM
    );
    assert_eq!(coinm_pair_from_symbol("SOLUSD_PERP"), "SOLUSD");
    assert_eq!(coinm_pair_from_symbol("btcusd_260925"), "BTCUSD");
}

#[test]
fn parses_coinm_dapi_and_papi_cm_json_payloads_including_solusd_perp_without_min_notional() {
    // Real Binance /dapi/v1/exchangeInfo shape for SOLUSD_PERP (note: NO MIN_NOTIONAL filter)
    let exchange_info = json!({
        "symbols": [
            {
                "symbol": "SOLUSD_PERP",
                "pair": "SOLUSD",
                "contractType": "PERPETUAL",
                "contractSize": 10,
                "baseAsset": "SOL",
                "quoteAsset": "USD",
                "marginAsset": "SOL",
                "filters": [
                    { "filterType": "PRICE_FILTER", "minPrice": "0.01", "maxPrice": "100000", "tickSize": "0.001" },
                    { "filterType": "LOT_SIZE", "minQty": "1", "maxQty": "100000", "stepSize": "1" },
                    { "filterType": "MARKET_LOT_SIZE", "minQty": "1", "maxQty": "10000", "stepSize": "1" },
                    { "filterType": "MAX_NUM_ORDERS", "limit": 200 },
                    { "filterType": "PERCENT_PRICE", "multiplierUp": "1.0500", "multiplierDown": "0.9500" }
                ]
            },
            {
                "symbol": "BTCUSD_PERP",
                "pair": "BTCUSD",
                "contractType": "PERPETUAL",
                "contractSize": 100,
                "baseAsset": "BTC",
                "quoteAsset": "USD",
                "filters": [
                    { "filterType": "PRICE_FILTER", "tickSize": "0.1" },
                    { "filterType": "LOT_SIZE", "minQty": "1", "stepSize": "1" },
                    { "filterType": "PERCENT_PRICE", "multiplierUp": "1.05", "multiplierDown": "0.95" }
                ]
            },
            {
                "symbol": "BROKEN_PERP",
                "quoteAsset": "USD",
                "filters": []
            }
        ]
    });

    let sol =
        parse_symbol_filters_from_exchange_info(&exchange_info, "SOLUSD_PERP", MarketKind::CoinM)
            .expect("SOLUSD_PERP filters");
    assert_eq!(sol.symbol, "SOLUSD_PERP");
    assert_eq!(sol.tick_size, dec("0.001"));
    assert_eq!(sol.step_size, dec("1"));
    assert_eq!(sol.min_qty, dec("1"));
    assert_eq!(sol.min_notional, dec("10")); // 1 contract * $10 when MIN_NOTIONAL absent
    assert_eq!(sol.quote_asset, "USD");
    assert_eq!(
        sol.product_type,
        ProductType::CoinM {
            contract_size_usd: dec("10")
        }
    );

    let btc =
        parse_symbol_filters_from_exchange_info(&exchange_info, "BTCUSD_PERP", MarketKind::CoinM)
            .expect("BTCUSD_PERP filters");
    assert_eq!(btc.contract_size_usd(), Some(dec("100")));
    assert_eq!(btc.min_notional, dec("100"));

    // Fail closed if COIN-M symbol lacks positive contractSize
    assert!(parse_symbol_filters_from_exchange_info(
        &exchange_info,
        "BROKEN_PERP",
        MarketKind::CoinM
    )
    .is_err());

    // /dapi/v1/ticker/bookTicker returns a JSON ARRAY
    let book_arr = json!([
        {
            "symbol": "SOLUSD_PERP",
            "pair": "SOLUSD",
            "bidPrice": "135.490",
            "bidQty": "120",
            "askPrice": "135.500",
            "askQty": "85",
            "time": 1796200500123_i64
        }
    ]);
    let bt = parse_book_ticker(&book_arr, "SOLUSD_PERP").expect("dapi bookTicker");
    assert_eq!(bt.symbol, "SOLUSD_PERP");
    assert_eq!(bt.bid, dec("135.490"));
    assert_eq!(bt.ask, dec("135.500"));
    assert_eq!(bt.event_time_ms, 1_796_200_500_123);

    // /dapi/v1/premiumIndex returns a JSON ARRAY
    let prem_arr = json!([
        {
            "symbol": "SOLUSD_PERP",
            "pair": "SOLUSD",
            "markPrice": "135.51230000",
            "indexPrice": "135.50000000",
            "time": 1796200500200_i64
        }
    ]);
    assert_eq!(
        parse_mark_price(&prem_arr, "SOLUSD_PERP").unwrap(),
        dec("135.51230000")
    );

    // /dapi/v1/klines
    let klines_json = json!([[
        1796200200000_i64,
        "135.10",
        "136.00",
        "134.80",
        "135.50",
        "1240",
        1796200259999_i64
    ]]);
    let bars = parse_klines_1m(&klines_json).expect("dapi klines");
    assert_eq!(bars.len(), 1);
    assert!((bars[0].close - 135.50).abs() < 1e-9);
    assert!((bars[0].volume - 1240.0).abs() < 1e-9);

    // /papi/v1/cm/positionRisk (array with capital-R `unRealizedProfit`)
    let pos_risk_arr = json!([
        {
            "symbol": "SOLUSD_260925",
            "pair": "SOLUSD",
            "positionAmt": "0",
            "entryPrice": "0.0",
            "markPrice": "138.00",
            "unRealizedProfit": "0",
            "leverage": "5",
            "positionSide": "BOTH"
        },
        {
            "symbol": "SOLUSD_PERP",
            "pair": "SOLUSD",
            "positionAmt": "3",
            "entryPrice": "132.50",
            "markPrice": "135.50",
            "unRealizedProfit": "0.00501234",
            "leverage": "5",
            "positionSide": "BOTH"
        }
    ]);
    let risk = parse_position_risk(&pos_risk_arr, "SOLUSD_PERP").expect("positionRisk");
    assert_eq!(risk.symbol, "SOLUSD_PERP");
    assert_eq!(risk.pair, "SOLUSD");
    assert_eq!(risk.position_amt, dec("3"));
    assert_eq!(risk.entry_price, dec("132.50"));
    assert_eq!(risk.mark_price, dec("135.50"));
    assert_eq!(risk.unrealized_profit, dec("0.00501234"));

    // /papi/v1/cm/account (object with `positions` and lowercase `unrealizedProfit`)
    let cm_acct = json!({
        "positions": [
            {
                "symbol": "SOLUSD_PERP",
                "positionAmt": "2",
                "entryPrice": "131.00",
                "unrealizedProfit": "0.00310000",
                "leverage": "5",
                "positionSide": "BOTH"
            }
        ]
    });
    let risk_acct = parse_position_risk(&cm_acct, "SOLUSD_PERP").expect("cm account position");
    assert_eq!(risk_acct.position_amt, dec("2"));
    assert_eq!(risk_acct.unrealized_profit, dec("0.00310000"));

    // /papi/v1/cm/order
    let order_json = json!({
        "orderId": 88442211,
        "symbol": "SOLUSD_PERP",
        "clientOrderId": "Z1B428_B428_E135p50_1_BUY",
        "side": "BUY",
        "status": "FILLED",
        "price": "135.50",
        "origQty": "1",
        "executedQty": "1",
        "avgPrice": "135.50",
        "reduceOnly": false
    });
    let ord = parse_exchange_order(&order_json, None);
    assert_eq!(ord.order_id, "88442211");
    assert_eq!(ord.client_order_id, "Z1B428_B428_E135p50_1_BUY");
    assert_eq!(ord.executed_qty, dec("1"));
    assert_eq!(ord.avg_price, dec("135.50"));

    // /papi/v1/cm/userTrades (uses `baseQty` instead of `quoteQty`)
    let trades_json = json!([
        {
            "symbol": "SOLUSD_PERP",
            "id": 771122,
            "orderId": 88442211,
            "pair": "SOLUSD",
            "side": "BUY",
            "price": "135.50",
            "qty": "1",
            "baseQty": "0.07380074",
            "commission": "0.00001476",
            "commissionAsset": "SOL",
            "realizedPnl": "0",
            "maker": true,
            "time": 1796200501000_i64
        }
    ]);
    let trades = parse_user_trades(&trades_json, MarketKind::CoinM);
    assert_eq!(trades.len(), 1);
    assert_eq!(trades[0].qty, dec("1"));
    assert_eq!(trades[0].base_qty, Some(dec("0.07380074")));
    // quote_qty = baseQty * price (~$10.00), NEVER contract qty * price ($135.50)!
    assert!((trades[0].quote_qty - dec("10")).abs() < dec("0.001"));
    assert_eq!(trades[0].commission, dec("0.00001476"));
}

#[test]
fn parses_coinm_dstream_market_ws_and_papi_cm_user_ws_frames() {
    let bt_raw = r#"{"stream":"solusd_perp@bookTicker","data":{"e":"bookTicker","u":1001,"s":"SOLUSD_PERP","ps":"SOLUSD","b":"135.48","B":"64","a":"135.49","A":"22","T":1796200500120,"E":1796200500123}}"#;
    match parse_market_ws_frame(bt_raw) {
        Some(MarketWsEvent::BookTicker(bt)) => {
            assert_eq!(bt.symbol, "SOLUSD_PERP");
            assert_eq!(bt.bid, dec("135.48"));
            assert_eq!(bt.ask, dec("135.49"));
            assert_eq!(bt.event_time_ms, 1_796_200_500_123);
        }
        other => panic!("expected SOLUSD_PERP BookTicker, got {other:?}"),
    }

    let kline_open = r#"{"stream":"solusd_perp@kline_1m","data":{"e":"kline","E":1796200550000,"s":"SOLUSD_PERP","k":{"t":1796200500000,"T":1796200559999,"o":"135.10","h":"135.90","l":"135.00","c":"135.60","v":"320","x":false}}}"#;
    assert!(parse_market_ws_frame(kline_open).is_none());

    let kline_closed = r#"{"stream":"solusd_perp@kline_1m","data":{"e":"kline","E":1796200560000,"s":"SOLUSD_PERP","k":{"t":1796200500000,"T":1796200559999,"o":"135.10","h":"135.90","l":"135.00","c":"135.60","v":"320","x":true}}}"#;
    match parse_market_ws_frame(kline_closed) {
        Some(MarketWsEvent::ClosedKline1m(bar)) => {
            assert_eq!(bar.open_time_ms, 1_796_200_500_000);
            assert!((bar.close - 135.60).abs() < 1e-9);
            assert!((bar.volume - 320.0).abs() < 1e-9);
        }
        other => panic!("expected ClosedKline1m, got {other:?}"),
    }

    // COIN-M partial depth stream where `data.s` is omitted -> falls back to `stream` prefix
    let depth_no_s = r#"{"stream":"solusd_perp@depth20@100ms","data":{"lastUpdateId":998877,"E":1796200501000,"T":1796200500998,"b":[["135.40","10"],["135.45","25"]],"a":[["135.55","18"],["135.50","12"]],"st":2}}"#;
    match parse_market_ws_frame(depth_no_s) {
        Some(MarketWsEvent::DepthSnapshot(ob)) => {
            assert_eq!(ob.symbol, "SOLUSD_PERP");
            assert!((ob.bids[0].price - 135.45).abs() < 1e-9);
            assert!((ob.asks[0].price - 135.50).abs() < 1e-9);
        }
        other => panic!("expected DepthSnapshot, got {other:?}"),
    }

    // PAPI CM ORDER_TRADE_UPDATE with `fs: "CM"`
    let papi_cm_upd = r#"{"e":"ORDER_TRADE_UPDATE","fs":"CM","E":1796200501000,"T":1796200500999,"o":{"s":"SOLUSD_PERP","c":"Z1B428_B428_E135p50_1_BUY","S":"BUY","x":"TRADE","X":"FILLED","i":88442211,"l":"1","z":"1","L":"135.50","ap":"135.50","n":"0.00001476","rp":"0","t":771122,"m":true}}"#;
    match parse_user_ws_frame(papi_cm_upd) {
        Some(UserWsEvent::OrderTradeUpdate(upd)) => {
            assert_eq!(upd.symbol, "SOLUSD_PERP");
            assert_eq!(upd.client_order_id, "Z1B428_B428_E135p50_1_BUY");
            assert_eq!(upd.cumulative_filled_qty, dec("1"));
            assert_eq!(upd.avg_price, dec("135.50"));
            assert_eq!(upd.commission, dec("0.00001476"));
            assert!(upd.is_maker);
        }
        other => panic!("expected CM OrderTradeUpdate, got {other:?}"),
    }
}

/// Real local HTTP server contract test verifying exact COIN-M DAPI & PAPI CM request paths,
/// query params (`pair=SOLUSD` on positionRisk), HMAC headers, JSON decoding, and prefix isolation.
#[tokio::test]
async fn coinm_client_local_http_contract_verifies_routes_parsing_and_prefix_guard() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("local addr");
    let recorded_requests: Arc<Mutex<Vec<(String, String, bool)>>> =
        Arc::new(Mutex::new(Vec::new()));
    let rec_clone = Arc::clone(&recorded_requests);

    let server = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let rec = Arc::clone(&rec_clone);
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let Ok(n) = sock.read(&mut buf).await else {
                    return;
                };
                if n == 0 {
                    return;
                }
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let mut parts = first_line.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let target = parts.next().unwrap_or("").to_string();
                let has_api_key = req
                    .lines()
                    .any(|l| l.to_ascii_lowercase().starts_with("x-mbx-apikey:"));
                rec.lock()
                    .unwrap()
                    .push((method.clone(), target.clone(), has_api_key));

                let path_only = target.split('?').next().unwrap_or("");
                let body = match (method.as_str(), path_only) {
                    ("GET", "/dapi/v1/time") => r#"{"serverTime":1796200500000}"#,
                    ("GET", "/dapi/v1/exchangeInfo") => {
                        r#"{"symbols":[{"symbol":"SOLUSD_PERP","pair":"SOLUSD","contractSize":10,"quoteAsset":"USD","filters":[{"filterType":"PRICE_FILTER","tickSize":"0.01"},{"filterType":"LOT_SIZE","minQty":"1","stepSize":"1"},{"filterType":"PERCENT_PRICE","multiplierUp":"1.05","multiplierDown":"0.95"}]}]}"#
                    }
                    ("GET", "/dapi/v1/ticker/bookTicker") => {
                        r#"[{"symbol":"SOLUSD_PERP","pair":"SOLUSD","bidPrice":"135.40","askPrice":"135.42","time":1796200500100}]"#
                    }
                    ("GET", "/dapi/v1/premiumIndex") => {
                        r#"[{"symbol":"SOLUSD_PERP","pair":"SOLUSD","markPrice":"135.45"}]"#
                    }
                    ("GET", "/dapi/v1/klines") => {
                        r#"[[1796200200000,"135.0","135.8","134.9","135.4","500",1796200259999]]"#
                    }
                    ("GET", "/papi/v1/account") => {
                        r#"{"accountStatus":"NORMAL","accountEquity":"5000.00","actualEquity":"4980.00","virtualMaxWithdrawAmount":"2400.00","uniMMR":"12.5"}"#
                    }
                    ("GET", "/papi/v1/balance") => {
                        // A deficit in a settlement asset is reflected in unified equity.
                        // It must not prevent reading the other markets or reduce equity twice.
                        r#"[{"asset":"USDC","crossMarginBorrowed":"0","crossMarginInterest":"0","crossMarginLocked":"0","negativeBalance":"0"},
                            {"asset":"SOL","crossMarginBorrowed":"0","crossMarginInterest":"0","crossMarginLocked":"0","negativeBalance":"-0.0123"}]"#
                    }
                    ("GET", "/papi/v1/um/positionRisk") => {
                        r#"[{"symbol":"ETHUSDC","positionAmt":"-0.5","markPrice":"1500.00"}]"#
                    }
                    ("GET", "/papi/v1/um/openOrders") => {
                        r#"[{"symbol":"ETHUSDC","clientOrderId":"manual","side":"SELL","price":"1550","origQty":"0.3","executedQty":"0.1","reduceOnly":false}]"#
                    }
                    ("GET", "/papi/v1/um/algo/openAlgoOrders") => {
                        r#"[{"symbol":"ETHUSDC","clientAlgoId":"manualAlgo","side":"BUY","price":"1480","quantity":"0.1","reduceOnly":false}]"#
                    }
                    (
                        "GET",
                        "/papi/v1/cm/algo/openAlgoOrders" | "/papi/v1/cm/conditional/openOrders",
                    ) => "[]",
                    ("GET", "/papi/v1/cm/positionRisk") => {
                        r#"[{"symbol":"SOLUSD_PERP","pair":"SOLUSD","positionAmt":"4","entryPrice":"130.00","markPrice":"135.00","unRealizedProfit":"0.01139601","leverage":"5","positionSide":"BOTH"}]"#
                    }
                    ("GET", "/papi/v1/cm/openOrders") => {
                        r#"[{"orderId":101,"symbol":"SOLUSD_PERP","clientOrderId":"Z1B428_OWNED_1","side":"BUY","status":"NEW","price":"133.00","origQty":"1","executedQty":"0","avgPrice":"0","reduceOnly":false},{"orderId":102,"symbol":"SOLUSD_PERP","clientOrderId":"Z1B218_OTHER_BOT","side":"BUY","status":"NEW","price":"132.00","origQty":"1","executedQty":"0","avgPrice":"0","reduceOnly":false},{"orderId":103,"symbol":"SOLUSD_PERP","clientOrderId":"web_manual_9","side":"SELL","status":"NEW","price":"150.00","origQty":"5","executedQty":"0","avgPrice":"0","reduceOnly":true}]"#
                    }
                    ("GET", "/papi/v1/cm/userTrades") => {
                        r#"[{"id":5001,"orderId":101,"symbol":"SOLUSD_PERP","side":"BUY","price":"135.00","qty":"2","baseQty":"0.14814815","commission":"0.00002963","realizedPnl":"0","maker":true,"time":1796200501000}]"#
                    }
                    ("DELETE", "/papi/v1/cm/order") => {
                        r#"{"orderId":101,"clientOrderId":"Z1B428_OWNED_1","status":"CANCELED","price":"133.00","origQty":"1","executedQty":"0"}"#
                    }
                    ("POST", "/papi/v1/listenKey") => r#"{"listenKey":"papi_shared_key_xyz"}"#,
                    _ => r#"{"code":-1100,"msg":"unexpected path"}"#,
                };

                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });

    let base = format!("http://{addr}");
    let mut ep = BinanceEndpoints::for_account_type(AccountType::PortfolioMarginCoinM);
    ep.market_rest_base = base.clone();
    ep.trade_rest_base = base;

    let creds = ZeroizedCredentials::new("test_key_sol", "test_secret_sol").unwrap();
    let client =
        BinanceClient::with_endpoints(AccountType::PortfolioMarginCoinM, ep, "Z1B428", Some(creds))
            .unwrap();

    let _ = client.sync_server_time(0).await.expect("sync time");
    let filters = client
        .fetch_symbol_filters("SOLUSD_PERP")
        .await
        .expect("filters");
    assert_eq!(filters.contract_size_usd(), Some(dec("10")));
    assert_eq!(filters.min_notional, dec("10"));

    let bt = client
        .fetch_book_ticker("SOLUSD_PERP")
        .await
        .expect("bookTicker");
    assert_eq!(bt.bid, dec("135.40"));
    assert_eq!(bt.ask, dec("135.42"));

    let mark = client
        .fetch_mark_price("SOLUSD_PERP")
        .await
        .expect("markPrice");
    assert_eq!(mark, dec("135.45"));

    let klines = client
        .fetch_klines_1m("SOLUSD_PERP", 5)
        .await
        .expect("klines");
    assert_eq!(klines.len(), 1);

    let summary = client
        .fetch_account_summary("SOLUSD_PERP")
        .await
        .expect("summary");
    assert_eq!(summary.account_type, "PORTFOLIO_MARGIN_COIN_M");
    assert_eq!(summary.equity_usd, dec("5000.00"));
    assert_eq!(summary.uni_mmr, dec("12.5"));
    assert_eq!(summary.position_qty, dec("4"));
    // 0.01139601 SOL * $135.00 = $1.53846135
    assert_eq!(summary.unrealized_pnl_usd, dec("1.53846135"));

    let open = client
        .fetch_owned_open_orders("SOLUSD_PERP")
        .await
        .expect("owned open orders");
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].client_order_id, "Z1B428_OWNED_1");

    // Account-wide reading must include other bots and manual trades while
    // leaving the prefix-restricted API above untouched. No position netting.
    let risk = client
        .fetch_portfolio_risk()
        .await
        .expect("PM risk snapshot");
    assert_eq!(risk.equity_usd, dec("4980"));
    assert_eq!(risk.uni_mmr, dec("12.5"));
    assert_eq!(risk.positions_usd["ETHUSDC"], dec("750"));
    assert_eq!(risk.positions_usd["SOLUSD_PERP"], dec("40"));
    assert_eq!(risk.orders_usd.len(), 4);
    assert_eq!(
        risk.orders_usd[&("ETHUSDC".into(), "manual".into())],
        dec("310")
    );
    assert_eq!(risk.gross_usd(), dec("1270")); // 750 + 40 + 310 + 150 + 2 × 10

    let trades = client
        .fetch_user_trades("SOLUSD_PERP", 10)
        .await
        .expect("cm userTrades");
    assert_eq!(trades.len(), 1);
    assert_eq!(trades[0].base_qty, Some(dec("0.14814815")));
    assert!((trades[0].quote_qty - dec("20")).abs() < dec("0.001"));

    // MANAGED_ONLY guard MUST reject foreign prefix BEFORE hitting network
    let bad_cancel = client
        .cancel_owned_order("SOLUSD_PERP", "Z1B218_OTHER_BOT")
        .await;
    assert!(matches!(
        bad_cancel,
        Err(ExchangeError::PrefixOwnershipViolation { .. })
    ));

    let ok_cancel = client
        .cancel_owned_order("SOLUSD_PERP", "Z1B428_OWNED_1")
        .await
        .expect("owned cancel");
    assert_eq!(ok_cancel.status, "CANCELED");

    let lk = client.create_listen_key().await.expect("listenKey");
    assert_eq!(lk, "papi_shared_key_xyz");

    server.abort();

    let reqs = recorded_requests.lock().unwrap();
    // Verify positionRisk used `pair=SOLUSD` (NOT `symbol=SOLUSD_PERP`)
    let pos_req = reqs
        .iter()
        .find(|(m, t, _)| m == "GET" && t.starts_with("/papi/v1/cm/positionRisk?"))
        .expect("recorded positionRisk call");
    assert!(pos_req.1.contains("pair=SOLUSD"), "got {}", pos_req.1);
    assert!(
        !pos_req.1.contains("symbol="),
        "COIN-M positionRisk must NOT send symbol param: {}",
        pos_req.1
    );
    assert!(pos_req.1.contains("signature="));
    assert!(pos_req.2, "missing X-MBX-APIKEY header");
    for path in [
        "/papi/v1/um/openOrders?",
        "/papi/v1/cm/openOrders?",
        "/papi/v1/um/positionRisk?",
        "/papi/v1/cm/positionRisk?",
    ] {
        assert!(reqs.iter().any(|(m, t, signed)| {
            m == "GET"
                && t.starts_with(path)
                && *signed
                && t.contains("signature=")
                && !t.contains("symbol=")
                && !t.contains("pair=")
        }));
    }

    // Verify no bulk cancelAllOpenOrders was ever called and only Z1B428_OWNED_1 was canceled
    let delete_reqs: Vec<_> = reqs.iter().filter(|(m, _, _)| m == "DELETE").collect();
    assert_eq!(delete_reqs.len(), 1);
    assert!(delete_reqs[0].1.starts_with("/papi/v1/cm/order?"));
    assert!(delete_reqs[0]
        .1
        .contains("origClientOrderId=Z1B428_OWNED_1"));
}

#[tokio::test]
async fn user_ws_demuxer_strictly_isolates_um_and_cm_engines_and_broadcasts_lifecycle() {
    let demux = UserWsDemuxer::new();
    let mut eth_rx = demux.subscribe("ETHUSDC", "Z1B218", 32).expect("eth sub");
    let mut sol_rx = demux
        .subscribe("SOLUSD_PERP", "Z1B428", 32)
        .expect("sol sub");
    assert_eq!(demux.subscriber_count(), 2);

    // Reject overlapping prefixes on the same symbol fail-closed
    assert!(demux.subscribe("ETHUSDC", "Z1B", 8).is_err());
    assert!(demux.subscribe("ETHUSDC", "Z1B218_SUB", 8).is_err());
    assert!(demux.subscribe("SOLUSD_PERP", "Z1B428", 8).is_err());
    // Distinct prefix on same symbol IS allowed if needed
    let other_key = UserWsRouteKey::new("ETHUSDC", "Z2ALT").unwrap();
    let (tmp_tx, _tmp_rx) = mpsc::channel(4);
    demux.subscribe_sender(other_key.clone(), tmp_tx).unwrap();
    assert!(demux.unsubscribe(&other_key));
    assert_eq!(demux.subscriber_count(), 2);

    let make_upd = |sym: &str, cid: &str, oid: &str| {
        UserWsEvent::OrderTradeUpdate(Box::new(OrderTradeUpdate {
            symbol: sym.into(),
            client_order_id: cid.into(),
            order_id: oid.into(),
            side: "BUY".into(),
            execution_type: "TRADE".into(),
            order_status: "FILLED".into(),
            last_filled_qty: dec("1"),
            cumulative_filled_qty: dec("1"),
            last_filled_price: dec("135.50"),
            avg_price: dec("135.50"),
            commission: dec("0.0001"),
            realized_profit: dec("0"),
            trade_id: "999".into(),
            is_maker: true,
            event_time_ms: 1_796_200_501_000,
        }))
    };

    // 1. ETHUSDC / Z1B218 -> delivered ONLY to ETH subscriber
    assert_eq!(
        demux
            .dispatch(make_upd("ETHUSDC", "Z1B218_B206_E1400_1_BUY", "11"))
            .await,
        1
    );
    match eth_rx.try_recv() {
        Ok(UserWsEvent::OrderTradeUpdate(u)) => {
            assert_eq!(u.symbol, "ETHUSDC");
            assert_eq!(u.client_order_id, "Z1B218_B206_E1400_1_BUY");
        }
        other => panic!("expected ETH fill on eth_rx, got {other:?}"),
    }
    assert!(sol_rx.try_recv().is_err(), "ETH fill leaked into SOL!");

    // 2. SOLUSD_PERP / Z1B428 -> delivered ONLY to SOL subscriber
    assert_eq!(
        demux
            .dispatch(make_upd("SOLUSD_PERP", "Z1B428_B428_E135p50_1_BUY", "22"))
            .await,
        1
    );
    match sol_rx.try_recv() {
        Ok(UserWsEvent::OrderTradeUpdate(u)) => {
            assert_eq!(u.symbol, "SOLUSD_PERP");
            assert_eq!(u.client_order_id, "Z1B428_B428_E135p50_1_BUY");
        }
        other => panic!("expected SOL fill on sol_rx, got {other:?}"),
    }
    assert!(eth_rx.try_recv().is_err(), "SOL fill leaked into ETH!");

    // 3. Manual orders & cross-mismatched (symbol, prefix) -> strictly ignored
    for (sym, cid) in [
        ("ETHUSDC", "web_manual_order_1"),
        ("SOLUSD_PERP", "ios_manual_order_2"),
        ("ETHUSDC", "Z1B428_WRONG_SYMBOL"),
        ("SOLUSD_PERP", "Z1B218_WRONG_SYMBOL"),
        ("BTCUSDT", "Z1B218_FOREIGN_SYM"),
        ("SOLUSD_PERP", ""),
    ] {
        assert_eq!(
            demux.dispatch(make_upd(sym, cid, "99")).await,
            0,
            "manual/mismatched ({sym}, {cid}) must NOT be routed"
        );
    }
    assert!(eth_rx.try_recv().is_err());
    assert!(sol_rx.try_recv().is_err());
    assert_eq!(demux.ignored_events(), 6);

    // 4. Lifecycle events broadcast to ALL active subscribers
    assert_eq!(demux.dispatch(UserWsEvent::Connected).await, 2);
    assert_eq!(eth_rx.try_recv().unwrap(), UserWsEvent::Connected);
    assert_eq!(sol_rx.try_recv().unwrap(), UserWsEvent::Connected);

    let disc = UserWsEvent::Disconnected {
        reason: "socket reset".into(),
    };
    assert_eq!(demux.dispatch(disc.clone()).await, 2);
    assert_eq!(eth_rx.try_recv().unwrap(), disc);
    assert_eq!(sol_rx.try_recv().unwrap(), disc);

    assert_eq!(demux.dispatch(UserWsEvent::ListenKeyExpired).await, 2);
    assert_eq!(eth_rx.try_recv().unwrap(), UserWsEvent::ListenKeyExpired);
    assert_eq!(sol_rx.try_recv().unwrap(), UserWsEvent::ListenKeyExpired);

    // 5. End-to-end async pump with real parsed PAPI UM + CM + manual + ListenKeyExpired JSON frames
    let (up_tx, up_rx) = mpsc::channel(16);
    let pump = demux.clone().spawn_pump(up_rx);

    let frames = [
        r#"{"e":"ORDER_TRADE_UPDATE","fs":"UM","E":1796200501001,"o":{"s":"ETHUSDC","c":"Z1B218_B206_TP_1","S":"SELL","x":"TRADE","X":"FILLED","i":301,"l":"0.031","z":"0.031","L":"1425.00","ap":"1425.00","n":"0.008","rp":"0.55","t":401,"m":true}}"#,
        r#"{"e":"ORDER_TRADE_UPDATE","fs":"CM","E":1796200501002,"o":{"s":"SOLUSD_PERP","c":"manual_click_55","S":"BUY","x":"NEW","X":"NEW","i":302,"l":"0","z":"0","L":"0","ap":"0","n":"0","rp":"0","t":0,"m":false}}"#,
        r#"{"e":"ORDER_TRADE_UPDATE","fs":"CM","E":1796200501003,"o":{"s":"SOLUSD_PERP","c":"Z1B428_B428_TP_1","S":"SELL","x":"TRADE","X":"FILLED","i":303,"l":"1","z":"1","L":"137.70","ap":"137.70","n":"0.0000145","rp":"0.00118","t":403,"m":true}}"#,
        r#"{"e":"listenKeyExpired","E":1796200600000}"#,
    ];
    for raw in frames {
        let ev = parse_user_ws_frame(raw).expect("valid user ws frame");
        up_tx.send(ev).await.unwrap();
    }
    drop(up_tx);
    pump.await.expect("pump completed cleanly");

    let eth_ev1 = eth_rx.recv().await.unwrap();
    let eth_ev2 = eth_rx.recv().await.unwrap();
    assert!(matches!(eth_ev1, UserWsEvent::OrderTradeUpdate(u) if u.order_id == "301"));
    assert_eq!(eth_ev2, UserWsEvent::ListenKeyExpired);
    assert!(eth_rx.try_recv().is_err());

    let sol_ev1 = sol_rx.recv().await.unwrap();
    let sol_ev2 = sol_rx.recv().await.unwrap();
    assert!(matches!(sol_ev1, UserWsEvent::OrderTradeUpdate(u) if u.order_id == "303"));
    assert_eq!(sol_ev2, UserWsEvent::ListenKeyExpired);
    assert!(sol_rx.try_recv().is_err());
}

#[tokio::test]
async fn standard_coinm_account_summary_fetches_live_mark_and_fails_closed_when_zero() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let mark_available = Arc::new(AtomicBool::new(true));
    let mark_flag = Arc::clone(&mark_available);

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("local addr");
    let server = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let flag = Arc::clone(&mark_flag);
            tokio::spawn(async move {
                let mut buf = vec![0u8; 4096];
                let Ok(n) = sock.read(&mut buf).await else {
                    return;
                };
                if n == 0 {
                    return;
                }
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let target = first_line.split_whitespace().nth(1).unwrap_or("");
                let path_only = target.split('?').next().unwrap_or("");

                let (status, body) = match path_only {
                    "/dapi/v1/account" => (
                        "200 OK",
                        r#"{"assets":[{"asset":"SOL","marginBalance":"10.0","walletBalance":"10.0","availableBalance":"8.0"}],"positions":[]}"#,
                    ),
                    // positionRisk returns markPrice = "0" -> client MUST NOT fall back to Decimal::ONE!
                    "/dapi/v1/positionRisk" => (
                        "200 OK",
                        r#"[{"symbol":"SOLUSD_PERP","positionAmt":"5","entryPrice":"80.0","markPrice":"0","unRealizedProfit":"0.25"}]"#,
                    ),
                    "/dapi/v1/premiumIndex" => {
                        if flag.load(Ordering::SeqCst) {
                            (
                                "200 OK",
                                r#"[{"symbol":"SOLUSD_PERP","pair":"SOLUSD","markPrice":"85.00"}]"#,
                            )
                        } else {
                            (
                                "200 OK",
                                r#"[{"symbol":"SOLUSD_PERP","pair":"SOLUSD","markPrice":"0"}]"#,
                            )
                        }
                    }
                    _ => ("404 Not Found", r#"{"code":-1000,"msg":"not found"}"#),
                };
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });

    let base = format!("http://{addr}");
    let ep = BinanceEndpoints {
        market_rest_base: base.clone(),
        trade_rest_base: base,
        public_ws_base: "wss://dstream.binance.com".into(),
        market_ws_base: "wss://dstream.binance.com".into(),
        user_ws_base: "wss://dstream.binance.com/ws".into(),
        order_prefix_path: "/dapi/v1".into(),
        market_api_prefix: "/dapi/v1".into(),
        market_kind: MarketKind::CoinM,
    };
    let creds = ZeroizedCredentials::new("test_key", "test_secret").unwrap();
    let client =
        BinanceClient::with_endpoints(AccountType::StandardCoinM, ep, "Z1B428", Some(creds))
            .unwrap();

    // 1. positionRisk markPrice == 0 -> fetches live /dapi/v1/premiumIndex ($85) and scales SOL -> USD accurately
    let summary = client.fetch_account_summary("SOLUSD_PERP").await.unwrap();
    assert_eq!(summary.equity_usd, dec("850.00"));
    assert_eq!(summary.available_balance_usd, dec("680.00"));
    assert_eq!(summary.unrealized_pnl_usd, dec("21.2500"));

    // 2. When live mark price is ALSO 0 -> MUST fail closed with Err (never silently treat 10 SOL as $10 USD!)
    mark_available.store(false, Ordering::SeqCst);
    let err = client.fetch_account_summary("SOLUSD_PERP").await;
    assert!(
        err.is_err(),
        "StandardCoinM::fetch_account_summary must fail closed when mark price <= 0, got {err:?}"
    );

    server.abort();
}

#[tokio::test]
async fn testnet_never_resolves_coinm_to_mainnet_and_submit_order_enforces_prefix_guard() {
    // B1: AccountType::Testnet must report COIN-M unsupported and NEVER resolve to production dapi.binance.com!
    assert!(!AccountType::Testnet.supports_market_kind(MarketKind::CoinM));
    assert!(AccountType::Testnet.supports_market_kind(MarketKind::UsdM));
    assert_eq!(
        AccountType::Testnet.with_market_kind(MarketKind::CoinM),
        AccountType::Testnet
    );
    let ep = BinanceEndpoints::for_account_and_market(AccountType::Testnet, MarketKind::CoinM);
    assert!(!ep.market_rest_base.contains("dapi.binance.com"));
    assert!(!ep.trade_rest_base.contains("dapi.binance.com"));
    assert!(!ep.public_ws_base.contains("dstream.binance.com"));
    assert!(ep.trade_rest_base.contains("testnet.binancefuture.com"));

    // Defense-in-depth: submit_order must reject an ApprovedOrder whose prefix doesn't match client's prefix
    let creds = ZeroizedCredentials::new("k", "s").unwrap();
    let sol_client = BinanceClient::new_signed(AccountType::PortfolioMarginCoinM, "Z1B428", creds)
        .expect("sol client");
    let eth_gate = risk_gate::RiskGate::new(risk_gate::RiskPolicy {
        symbol: "ETHUSDC".into(),
        client_prefix: "Z1B218".into(),
        zone_low: dec("1000"),
        zone_high: dec("2000"),
        max_open_qty: dec("1"),
        max_order_qty: dec("1"),
        max_portfolio_loss_usd: dec("400"),
        max_carry_wing_loss_usd: dec("100"),
        min_unimmr: dec("2.5"),
        min_available_usd: dec("50"),
        max_feed_stale_ms: 5_000,
        max_spread_bps: dec("25"),
        enforce_long_put_markup: false,
        require_armed_signal_for_buy: false,
    })
    .unwrap();
    let approved_eth = eth_gate
        .evaluate_order(
            risk_gate::CandidateOrder {
                client_order_id: "Z1B218_WRONG_ENGINE_BUY".into(),
                symbol: "ETHUSDC".into(),
                instrument: risk_gate::OrderInstrument::FuturesLinear,
                side: risk_gate::OrderSide::Buy,
                price: dec("1400"),
                qty: dec("0.02"),
                time_in_force: risk_gate::TimeInForce::Gtx,
                reduce_only: false,
                incremental_worst_case_loss_usd: dec("8"),
            },
            &risk_gate::PortfolioState {
                bot_open_qty: dec("0"),
                bot_pending_buy_qty: dec("0"),
                held_spot_inventory_qty: dec("0"),
                available_cash_usd: dec("1000"),
                segregated_profit_reserve_usd: dec("0"),
                uni_mmr: dec("10"),
                current_worst_case_loss_usd: dec("0"),
                long_put_coverage_qty: dec("0"),
                long_put_markup_strike: None,
                kill_switch: risk_gate::KillSwitchState::Normal,
            },
            &risk_gate::MarketHealth {
                now_ms: 1_796_200_000_000,
                last_tick_ms: 1_796_200_000_000,
                bid: dec("1400"),
                ask: dec("1400.01"),
                mark_price: dec("1400"),
                lower_collar_price: dec("1330"),
                upper_collar_price: dec("1470"),
                signal: trading_core::SignalValue::Armed,
                surface_sanity_ok: true,
            },
        )
        .unwrap();
    let err = sol_client.submit_order(approved_eth).await;
    assert!(matches!(
        err,
        Err(ExchangeError::PrefixOwnershipViolation { .. })
    ));
}

#[tokio::test]
async fn cm_algo_405_falls_back_to_legacy_conditional_caches_and_cuts_over_safely() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    // Phase 0: algo returns 405 -4084 ("Upcoming soon."), legacy returns 200 (2 contracts).
    // Phase 1: legacy removed (404), algo live (200, 3 contracts) -> immediate cutover.
    // Phase 2: algo returns 500 -> fail closed (must NOT fall back).
    // Phase 3: both algo (405 -4084) and legacy (404) unavailable -> fail closed.
    let phase = Arc::new(AtomicUsize::new(0));
    let algo_hits = Arc::new(AtomicUsize::new(0));
    let legacy_hits = Arc::new(AtomicUsize::new(0));

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let p_srv = Arc::clone(&phase);
    let a_srv = Arc::clone(&algo_hits);
    let l_srv = Arc::clone(&legacy_hits);
    let server = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let p_srv = Arc::clone(&p_srv);
            let a_srv = Arc::clone(&a_srv);
            let l_srv = Arc::clone(&l_srv);
            tokio::spawn(async move {
                let mut buf = vec![0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first = req.lines().next().unwrap_or("");
                let raw_path = first.split_whitespace().nth(1).unwrap_or("/");
                let path = raw_path.split('?').next().unwrap_or("/");
                let cur = p_srv.load(Ordering::SeqCst);

                let (status, body) = match path {
                    "/papi/v1/account" => (
                        "200 OK",
                        r#"{"accountStatus":"NORMAL","accountEquity":"1000","actualEquity":"1000","uniMMR":"15"}"#,
                    ),
                    "/papi/v1/balance" => (
                        "200 OK",
                        r#"[{"asset":"USDC","crossMarginBorrowed":"0","crossMarginInterest":"0","crossMarginLocked":"0","negativeBalance":"0"}]"#,
                    ),
                    "/papi/v1/um/positionRisk"
                    | "/papi/v1/um/openOrders"
                    | "/papi/v1/um/algo/openAlgoOrders"
                    | "/papi/v1/cm/positionRisk"
                    | "/papi/v1/cm/openOrders" => ("200 OK", "[]"),
                    "/dapi/v1/exchangeInfo" => (
                        "200 OK",
                        r#"{"symbols":[{"symbol":"SOLUSD_PERP","quoteAsset":"USD","contractSize":10,"filters":[{"filterType":"PRICE_FILTER","tickSize":"0.001"},{"filterType":"LOT_SIZE","stepSize":"1","minQty":"1"}]}]}"#,
                    ),
                    "/papi/v1/cm/algo/openAlgoOrders" => {
                        a_srv.fetch_add(1, Ordering::SeqCst);
                        match cur {
                            0 | 3 => (
                                "405 Method Not Allowed",
                                r#"{"code":-4084,"msg":"Method is not allowed currently. Upcoming soon."}"#,
                            ),
                            1 => (
                                "200 OK",
                                r#"[{"symbol":"SOLUSD_PERP","clientAlgoId":"A3","quantity":"3","reduceOnly":false}]"#,
                            ),
                            _ => (
                                "500 Internal Server Error",
                                r#"{"code":-1000,"msg":"server err"}"#,
                            ),
                        }
                    }
                    "/papi/v1/cm/conditional/openOrders" => {
                        l_srv.fetch_add(1, Ordering::SeqCst);
                        match cur {
                            0 | 2 => (
                                "200 OK",
                                r#"[{"symbol":"SOLUSD_PERP","newClientStrategyId":"L2","origQty":"2","reduceOnly":false}]"#,
                            ),
                            _ => ("404 Not Found", r#"{"code":-1100,"msg":"not found"}"#),
                        }
                    }
                    _ => ("404 Not Found", r#"{"code":-1100,"msg":"unexpected"}"#),
                };

                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });

    let base = format!("http://{addr}");
    let mut ep = BinanceEndpoints::for_account_type(AccountType::PortfolioMargin);
    ep.market_rest_base = base.clone();
    ep.trade_rest_base = base;
    let creds = ZeroizedCredentials::new("k", "s").unwrap();
    let client =
        BinanceClient::with_endpoints(AccountType::PortfolioMargin, ep, "Z1B218", Some(creds))
            .unwrap();

    // 1. Phase 0: algo 405/-4084 -> falls back to legacy (2 contracts * $10 = $20).
    let snap1 = client
        .fetch_portfolio_risk()
        .await
        .expect("fallback succeeds");
    assert_eq!(snap1.gross_usd(), dec("20"));
    assert_eq!(algo_hits.load(Ordering::SeqCst), 1);
    assert_eq!(legacy_hits.load(Ordering::SeqCst), 1);

    // 2. Second call in Phase 0 uses cached legacy route directly (no extra 405 hit).
    let snap2 = client
        .fetch_portfolio_risk()
        .await
        .expect("cached legacy succeeds");
    assert_eq!(snap2.gross_usd(), dec("20"));
    assert_eq!(algo_hits.load(Ordering::SeqCst), 1);
    assert_eq!(legacy_hits.load(Ordering::SeqCst), 2);

    // 3. Phase 1: Binance removes legacy (404) and enables algo (200, 3 contracts = $30) -> immediate cutover.
    phase.store(1, Ordering::SeqCst);
    let snap3 = client
        .fetch_portfolio_risk()
        .await
        .expect("cutover to algo succeeds");
    assert_eq!(snap3.gross_usd(), dec("30"));
    assert_eq!(algo_hits.load(Ordering::SeqCst), 2);
    assert_eq!(legacy_hits.load(Ordering::SeqCst), 3);

    // 4. Subsequent call in Phase 1 hits algo directly (cache cleared).
    let snap4 = client
        .fetch_portfolio_risk()
        .await
        .expect("direct algo succeeds");
    assert_eq!(snap4.gross_usd(), dec("30"));
    assert_eq!(algo_hits.load(Ordering::SeqCst), 3);
    assert_eq!(legacy_hits.load(Ordering::SeqCst), 3);

    // 5. Phase 2: algo returns 500 -> fails closed WITHOUT falling back to legacy.
    phase.store(2, Ordering::SeqCst);
    assert!(client.fetch_portfolio_risk().await.is_err());
    assert_eq!(algo_hits.load(Ordering::SeqCst), 4);
    assert_eq!(legacy_hits.load(Ordering::SeqCst), 3);

    // 6. Phase 3: both routes unavailable (405/-4084 + 404) -> fails closed.
    phase.store(3, Ordering::SeqCst);
    assert!(client.fetch_portfolio_risk().await.is_err());

    server.abort();
}
