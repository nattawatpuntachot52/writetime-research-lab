//! Account-level REST/WS fixtures deliberately contain another ETH bot's orders.
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use exchange_binance::{
    AccountSummary, BookTicker, ExchangeOrder, ExchangeResult, ExchangeVenue, OrderReceipt,
    OrderTradeUpdate, UserTrade, UserWsDemuxer, UserWsEvent,
};
use ledger_store::LedgerStore;
use risk_gate::ApprovedOrder;
use rust_decimal::Decimal;
use tempfile::tempdir;
use trading_core::{Bar, ProductType, SymbolFilters};
use z1_runtime::{
    cancel_all_owned_with_venue, handle_live_user_ws_event, reconcile_with_venue,
    reprice_decayed_tps_with_venue, sync_holding_tps_with_venue, ExecutionMode, RuntimeConfig,
    Z1RuntimeEngine,
};

const NOW: i64 = 1_796_205_000_000;
const A: &str = "Z1B218";
const B: &str = "Z1E002";
const SYMBOL: &str = "ETHUSDC";

fn bot(dir: &std::path::Path, prefix: &str) -> (Mutex<Z1RuntimeEngine>, Arc<LedgerStore>) {
    eth_slot(dir, prefix, true)
}

fn eth_slot(
    dir: &std::path::Path,
    prefix: &str,
    configured: bool,
) -> (Mutex<Z1RuntimeEngine>, Arc<LedgerStore>) {
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        client_prefix: prefix.into(),
        ..RuntimeConfig::eth_b280_usdm_default()
    };
    let filters = SymbolFilters {
        symbol: SYMBOL.into(),
        tick_size: Decimal::new(1, 2),
        step_size: Decimal::new(1, 3),
        min_qty: Decimal::new(1, 3),
        min_notional: Decimal::from(20),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USDC".into(),
        product_type: ProductType::UsdM,
    };
    let db = Arc::new(
        LedgerStore::open_with_options(
            dir.join(format!("{prefix}.db")),
            prefix,
            None,
            if prefix == A { 750.0 } else { 0.0 },
        )
        .unwrap(),
    );
    if prefix != A && configured {
        db.allocate_eth_bot("B280", "0.18", 150.0).unwrap();
    }
    let eng = Z1RuntimeEngine::new(cfg, filters, db.clone()).unwrap();
    assert_eq!(eng.is_configured(), configured);
    (Mutex::new(eng), db)
}

fn order(prefix: &str, id: &str, sell: bool) -> ExchangeOrder {
    ExchangeOrder {
        order_id: id.into(),
        client_order_id: if sell {
            format!("{prefix}_B280_X1524_TP1")
        } else {
            format!("{prefix}_B280_E1500_2_BUY")
        },
        symbol: SYMBOL.into(),
        side: if sell { "SELL" } else { "BUY" }.into(),
        status: "NEW".into(),
        price: Decimal::from(if sell { 1524 } else { 1500 }),
        orig_qty: Decimal::new(3, 2),
        executed_qty: Decimal::ZERO,
        avg_price: Decimal::ZERO,
        reduce_only: sell,
    }
}

#[derive(Default)]
struct SharedVenue {
    orders: Vec<ExchangeOrder>,
    status: Option<ExchangeOrder>,
    trades: Vec<UserTrade>,
    canceled: Mutex<Vec<String>>,
}

#[async_trait]
impl ExchangeVenue for SharedVenue {
    async fn fetch_symbol_filters(&self, _: &str) -> ExchangeResult<SymbolFilters> {
        unreachable!()
    }
    async fn fetch_klines_1m(&self, _: &str, _: usize) -> ExchangeResult<Vec<Bar>> {
        unreachable!()
    }
    async fn fetch_book_ticker(&self, _: &str) -> ExchangeResult<BookTicker> {
        unreachable!()
    }
    async fn fetch_mark_price(&self, _: &str) -> ExchangeResult<Decimal> {
        unreachable!()
    }
    async fn fetch_account_summary(&self, _: &str) -> ExchangeResult<AccountSummary> {
        Ok(AccountSummary {
            account_type: "PORTFOLIO_MARGIN".into(),
            equity_usd: 1000.into(),
            wallet_balance_usd: 1000.into(),
            available_balance_usd: 900.into(),
            uni_mmr: 5.into(),
            position_qty: Decimal::ONE,
            unrealized_pnl_usd: Decimal::ZERO,
        })
    }
    async fn fetch_owned_open_orders(&self, _: &str) -> ExchangeResult<Vec<ExchangeOrder>> {
        Ok(self.orders.clone())
    }
    async fn fetch_order_by_client_id(
        &self,
        _: &str,
        _: &str,
        _: Option<&str>,
    ) -> ExchangeResult<Option<ExchangeOrder>> {
        Ok(self.status.clone())
    }
    async fn fetch_user_trades(&self, _: &str, _: usize) -> ExchangeResult<Vec<UserTrade>> {
        Ok(self.trades.clone())
    }
    async fn submit_order(&self, _: ApprovedOrder) -> ExchangeResult<OrderReceipt> {
        panic!("no submissions expected on this path")
    }
    async fn cancel_owned_order(&self, symbol: &str, cid: &str) -> ExchangeResult<OrderReceipt> {
        let ord = self
            .orders
            .iter()
            .find(|o| o.symbol == symbol && o.client_order_id == cid)
            .unwrap();
        self.canceled.lock().unwrap().push(cid.into());
        Ok(OrderReceipt {
            order_id: ord.order_id.clone(),
            client_order_id: cid.into(),
            status: "CANCELED".into(),
            price: ord.price,
            orig_qty: ord.orig_qty,
            executed_qty: Decimal::ZERO,
        })
    }
}

#[tokio::test]
async fn same_lot_number_does_not_cross_adopt_cancel_or_duplicate_position() {
    let dir = tempdir().unwrap();
    let (a, first) = bot(dir.path(), A);
    let (b, second) = bot(dir.path(), B);
    let mut wrong_symbol = order(B, "99", false);
    wrong_symbol.symbol = "ETHUSDT".into();
    let venue = SharedVenue {
        orders: vec![
            order(A, "11", true),
            order(B, "21", true),
            order(A, "12", false),
            order(B, "22", false),
            order("Z1E0020", "31", false),
            order("manual", "41", false),
            wrong_symbol,
        ],
        ..Default::default()
    };
    for (engine, ledger, pfx, tp_id) in [(&a, &first, A, "11"), (&b, &second, B, "21")] {
        let id = ledger
            .create_open_buy(
                &format!("{pfx}_B280_E1500_1_BUY"),
                "1",
                1500.0,
                0.03,
                "B280",
            )
            .unwrap();
        assert_eq!(id, 1);
        ledger.mark_buy_filled(id, 0.03, 1500.0, 0.0).unwrap();
        let report = reconcile_with_venue(engine, &venue, NOW).await.unwrap();
        assert_eq!(report.adopted_orphans, 2);
        assert_eq!(report.owned_open_orders.len(), 2);
        assert_eq!(report.account.unwrap().position_qty, Decimal::ONE);
        assert_eq!(ledger.lot_count().unwrap(), 2);
        assert_eq!(ledger.get_lot(1).unwrap().unwrap().sell_order_id, tp_id);
        assert_eq!(
            ledger.get_lot(2).unwrap().unwrap().client_buy_id,
            order(pfx, "", false).client_order_id
        );
        assert!((ledger.summary(1500.0).unwrap().bot_open_qty - 0.03).abs() < 1e-9);
    }
    assert_eq!(cancel_all_owned_with_venue(&b, &venue).await.unwrap(), 2);
    assert_eq!(
        *venue.canceled.lock().unwrap(),
        [
            order(B, "", true).client_order_id,
            order(B, "", false).client_order_id
        ]
    );
    assert_eq!(first.get_lot(1).unwrap().unwrap().status, "OPEN_TP");
    assert_eq!(first.get_lot(2).unwrap().unwrap().status, "OPEN_BUY");
    assert_eq!(second.get_lot(1).unwrap().unwrap().status, "HOLDING");
    assert_eq!(second.get_lot(2).unwrap().unwrap().status, "CANCELED");
}

fn update(prefix: &str) -> UserWsEvent {
    UserWsEvent::OrderTradeUpdate(Box::new(OrderTradeUpdate {
        symbol: SYMBOL.into(),
        client_order_id: order(prefix, "", false).client_order_id,
        order_id: "22".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: Decimal::new(3, 2),
        cumulative_filled_qty: Decimal::new(3, 2),
        last_filled_price: 1500.into(),
        avg_price: 1500.into(),
        commission: Decimal::ZERO,
        realized_profit: Decimal::ZERO,
        trade_id: "11".into(),
        is_maker: true,
        event_time_ms: NOW,
    }))
}

#[tokio::test]
async fn same_symbol_ws_routes_only_to_exact_bot_and_rejects_misdelivery() {
    let demux = UserWsDemuxer::new();
    let mut a = demux.subscribe(SYMBOL, A, 4).unwrap();
    let mut b = demux.subscribe(SYMBOL, B, 4).unwrap();
    assert_eq!(demux.dispatch(update("Z1E0020")).await, 0);
    assert_eq!(demux.dispatch(update(B)).await, 1);
    assert_eq!(b.try_recv().unwrap(), update(B));
    assert!(a.try_recv().is_err());
    let dir = tempdir().unwrap();
    let (engine, db) = bot(dir.path(), A);
    handle_live_user_ws_event(&engine, &SharedVenue::default(), update(B), NOW)
        .await
        .unwrap();
    assert_eq!(db.lot_count().unwrap(), 0);
    assert!(db.list_matched_trades(10).unwrap().is_empty());
}

#[tokio::test]
async fn dormant_slot_reports_conflicts_without_adopting_trading_or_canceling() {
    let dir = tempdir().unwrap();
    let (engine, db) = eth_slot(dir.path(), B, false);
    let venue = SharedVenue {
        orders: vec![order(B, "22", false), order(A, "11", false)],
        ..Default::default()
    };
    let report = reconcile_with_venue(&engine, &venue, NOW).await.unwrap();
    assert_eq!(report.owned_open_orders, vec![order(B, "22", false)]);
    assert_eq!(report.adopted_orphans, 0);
    handle_live_user_ws_event(&engine, &venue, update(B), NOW)
        .await
        .unwrap();
    assert_eq!(db.lot_count().unwrap(), 0);
    assert!(db.list_matched_trades(10).unwrap().is_empty());
    assert!(cancel_all_owned_with_venue(&engine, &venue).await.is_err());
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, NOW)
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        reprice_decayed_tps_with_venue(&engine, &venue, NOW)
            .await
            .unwrap(),
        0
    );
    assert!(venue.canceled.lock().unwrap().is_empty());
    db.allocate_eth_bot("B280", "0.18", 150.0).unwrap();
}

#[tokio::test]
async fn signed_buy_history_requires_matching_owner_order_symbol_and_side() {
    let dir = tempdir().unwrap();
    let (engine, db) = bot(dir.path(), B);
    let buy = order(B, "22", false);
    let id = db
        .create_open_buy(&buy.client_order_id, "22", 1500.0, 0.03, "B280")
        .unwrap();
    let trade = |id: &str, symbol: &str, oid: &str, side: &str| UserTrade {
        trade_id: id.into(),
        order_id: oid.into(),
        symbol: symbol.into(),
        side: side.into(),
        qty: Decimal::new(3, 2),
        price: Decimal::from(1500),
        quote_qty: Decimal::from(45),
        base_qty: None,
        commission: Decimal::ZERO,
        realized_pnl: Decimal::ZERO,
        is_maker: true,
        time_ms: NOW,
    };
    let mut venue = SharedVenue {
        status: Some(order(A, "22", false)),
        trades: vec![
            trade("1", SYMBOL, "22", "BUY"),
            trade("2", SYMBOL, "12", "BUY"),
            trade("3", "ETHUSDT", "22", "BUY"),
            trade("4", SYMBOL, "22", "SELL"),
        ],
        ..Default::default()
    };
    assert!(reconcile_with_venue(&engine, &venue, NOW).await.is_err());
    assert!(db.list_matched_trades(10).unwrap().is_empty());
    assert_eq!(db.get_lot(id).unwrap().unwrap().status, "OPEN_BUY");
    venue.status = Some(ExchangeOrder {
        status: "FILLED".into(),
        executed_qty: buy.orig_qty,
        ..buy
    });
    let report = reconcile_with_venue(&engine, &venue, NOW).await.unwrap();
    assert_eq!(report.recovered_fills, 1);
    let trades = db.list_matched_trades(10).unwrap();
    assert_eq!(trades.len(), 1);
    assert_eq!(trades[0].trade_id, "1");
    assert!((db.get_lot(id).unwrap().unwrap().filled_buy_qty - 0.03).abs() < 1e-9);
}
