//! Offline exchange stub for TP cancellation, reconciliation, and model ownership.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use exchange_binance::{
    AccountSummary, BookTicker, ExchangeError, ExchangeOrder, ExchangeResult, ExchangeVenue,
    OrderReceipt, OrderTradeUpdate, UserTrade,
};
use ledger_store::LedgerStore;
use risk_gate::ApprovedOrder;
use rust_decimal::Decimal;
use tempfile::tempdir;
use trading_core::{Bar, ProductType, SymbolFilters, TpMode};
use z1_runtime::{
    reconcile_with_venue, reprice_decayed_tps_with_venue, sync_holding_tps_with_venue,
    EngineDecision, ExecutionMode, RuntimeConfig, StrategyModel, Z1RuntimeEngine,
};

const CID: &str = "Z1B218_B529_X1524_TP1";
const BUY: &str = "Z1B218_B529_E1500_1_BUY";

fn engine(ledger: &Arc<LedgerStore>) -> Z1RuntimeEngine {
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        tp_mode: TpMode::Fixed,
        tp_net_pct: Decimal::from(3),
        ..RuntimeConfig::default()
    };
    let filters = SymbolFilters {
        symbol: "ETHUSDC".into(),
        tick_size: Decimal::new(1, 2),
        step_size: Decimal::new(1, 3),
        min_qty: Decimal::new(1, 3),
        min_notional: Decimal::from(20),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USDC".into(),
        product_type: ProductType::UsdM,
    };
    let mut engine = Z1RuntimeEngine::new(cfg, filters, Arc::clone(ledger)).unwrap();
    engine.telemetry.running = true;
    engine
}

fn resting_lot(ledger: &LedgerStore) -> i64 {
    let id = ledger
        .create_open_buy(BUY, "1", 1500.0, 0.05, "B529")
        .unwrap();
    ledger.mark_buy_filled(id, 0.05, 1500.0, 0.0).unwrap();
    ledger.attach_tp_order(id, CID, "2", 1524.0).unwrap();
    id
}

struct Stub {
    executed: Decimal,
    cancels: AtomicUsize,
    status_available: bool,
    open: Vec<ExchangeOrder>,
    submissions: Mutex<Vec<OrderReceipt>>,
}

impl Stub {
    fn new(executed: Decimal) -> Self {
        Self {
            executed,
            cancels: AtomicUsize::new(0),
            status_available: true,
            open: vec![],
            submissions: Mutex::default(),
        }
    }
}

#[async_trait]
impl ExchangeVenue for Stub {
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
        Err(ExchangeError::InvalidConfig("offline test".into()))
    }
    async fn fetch_owned_open_orders(&self, _: &str) -> ExchangeResult<Vec<ExchangeOrder>> {
        Ok(self.open.clone())
    }
    async fn fetch_order_by_client_id(
        &self,
        symbol: &str,
        cid: &str,
        oid: Option<&str>,
    ) -> ExchangeResult<Option<ExchangeOrder>> {
        assert_eq!((cid, oid), (CID, Some("2")));
        Ok(self.status_available.then(|| ExchangeOrder {
            order_id: "2".into(),
            client_order_id: cid.into(),
            symbol: symbol.into(),
            side: "SELL".into(),
            status: "CANCELED".into(),
            price: Decimal::from(1524),
            orig_qty: Decimal::new(5, 2),
            executed_qty: self.executed,
            avg_price: Decimal::from(1524),
            reduce_only: true,
        }))
    }
    async fn fetch_user_trades(&self, _: &str, _: usize) -> ExchangeResult<Vec<UserTrade>> {
        Ok(vec![])
    }
    async fn submit_order(&self, approved: ApprovedOrder) -> ExchangeResult<OrderReceipt> {
        let order = approved.order();
        assert!(order.reduce_only);
        let ack = OrderReceipt {
            order_id: "3".into(),
            client_order_id: order.client_order_id.clone(),
            status: "NEW".into(),
            price: order.price,
            orig_qty: order.qty,
            executed_qty: Decimal::ZERO,
        };
        self.submissions.lock().unwrap().push(ack.clone());
        Ok(ack)
    }
    async fn cancel_owned_order(&self, _: &str, cid: &str) -> ExchangeResult<OrderReceipt> {
        assert_eq!(cid, CID);
        self.cancels.fetch_add(1, Ordering::Relaxed);
        Ok(OrderReceipt {
            order_id: "2".into(),
            client_order_id: cid.into(),
            status: "CANCELED".into(),
            price: Decimal::from(1524),
            orig_qty: Decimal::new(5, 2),
            executed_qty: self.executed,
        })
    }
}

#[tokio::test]
async fn partial_tp_cancel_keeps_ids_until_signed_reconciliation_and_only_resells_remainder() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let lot_id = resting_lot(&ledger);
    let engine = Mutex::new(engine(&ledger));
    let mut venue = Stub::new(Decimal::new(2, 2));
    // A B-529 lot held for 72 h still decays while active B-206 is in Fixed TP mode.
    let now = chrono::Utc::now().timestamp_millis() + 72 * 3_600_000;
    assert_eq!(
        reprice_decayed_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
    assert_eq!(venue.cancels.load(Ordering::Relaxed), 1);
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().client_sell_id, CID);
    let cancel = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: CID.into(),
        order_id: "2".into(),
        side: "SELL".into(),
        execution_type: "CANCELED".into(),
        order_status: "CANCELED".into(),
        last_filled_qty: Decimal::ZERO,
        cumulative_filled_qty: venue.executed,
        last_filled_price: Decimal::ZERO,
        avg_price: Decimal::from(1524),
        commission: Decimal::ZERO,
        realized_profit: Decimal::ZERO,
        trade_id: "0".into(),
        is_maker: true,
        event_time_ms: now,
    };
    let _ = engine.lock().unwrap().on_user_trade_update(&cancel, now);
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().client_sell_id, CID);
    venue.status_available = false;
    reconcile_with_venue(&engine, &venue, now).await.unwrap();
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
    venue.status_available = true;
    let report = reconcile_with_venue(&engine, &venue, now).await.unwrap();
    assert_eq!(report.recovered_fills, 1);
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
    let sent = venue.submissions.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].orig_qty, Decimal::new(3, 2));
    assert!(sent[0].client_order_id.starts_with("Z1B218_B529_X"));
    assert!(sent[0].price > Decimal::from(1509) && sent[0].price < Decimal::from(1510));
    assert!(!ledger.clear_tp_if_current(lot_id, CID, "2").unwrap());
    let _ = engine.lock().unwrap().on_user_trade_update(&cancel, now);
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().sell_order_id, "3");
}

#[tokio::test]
async fn zero_fill_release_requires_matching_order_and_never_reopens_a_closed_lot() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let id = resting_lot(&ledger);
    assert!(!ledger.clear_tp_if_current(id, CID, "old").unwrap());
    let engine = Mutex::new(engine(&ledger));
    let venue = Stub::new(Decimal::ZERO);
    let now = chrono::Utc::now().timestamp_millis() + 72 * 3_600_000;
    assert_eq!(
        reprice_decayed_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        1
    );
    assert_eq!(ledger.get_lot(id).unwrap().unwrap().status, "HOLDING");
    ledger.attach_tp_order(id, CID, "3", 1524.0).unwrap();
    assert!(!ledger.clear_tp_if_current(id, CID, "2").unwrap());
    ledger.mark_tp_filled(id, 0.05, 1524.0, 0.0).unwrap();
    assert!(!ledger.clear_tp_if_current(id, CID, "3").unwrap());
    assert_eq!(ledger.get_lot(id).unwrap().unwrap().status, "CLOSED");
}

#[tokio::test]
async fn recovered_buy_retains_its_entry_model_in_rest_and_ws_paths() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let engine = Mutex::new(engine(&ledger));
    let mut venue = Stub::new(Decimal::ZERO);
    venue.open.push(ExchangeOrder {
        order_id: "1".into(),
        client_order_id: BUY.into(),
        symbol: "ETHUSDC".into(),
        side: "BUY".into(),
        status: "NEW".into(),
        price: Decimal::from(1500),
        orig_qty: Decimal::new(5, 2),
        executed_qty: Decimal::ZERO,
        avg_price: Decimal::ZERO,
        reduce_only: false,
    });
    let now = chrono::Utc::now().timestamp_millis();
    let report = reconcile_with_venue(&engine, &venue, now).await.unwrap();
    assert_eq!(report.adopted_orphans, 1);
    assert_eq!(
        ledger
            .find_lot_by_client_buy_id(BUY)
            .unwrap()
            .unwrap()
            .model_spec,
        StrategyModel::B529.signal_spec()
    );
    let upd = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: "Z1B218_B529_E1500_2_BUY".into(),
        order_id: "2".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: Decimal::new(5, 2),
        cumulative_filled_qty: Decimal::new(5, 2),
        last_filled_price: Decimal::from(1500),
        avg_price: Decimal::from(1500),
        commission: Decimal::ZERO,
        realized_profit: Decimal::ZERO,
        trade_id: "trade-2".into(),
        is_maker: true,
        event_time_ms: now - 72 * 3_600_000,
    };
    let decision = engine.lock().unwrap().on_user_trade_update(&upd, now);
    let Some(EngineDecision::SubmitApprovedOrder(order)) = decision else {
        panic!("expected a protective exit")
    };
    assert!(order.order().client_order_id.starts_with("Z1B218_B529_X"));
    assert!(order.order().price > Decimal::from(1509) && order.order().price < Decimal::from(1510));
    let adopted = ledger
        .find_lot_by_client_buy_id(&upd.client_order_id)
        .unwrap()
        .unwrap();
    assert_eq!(adopted.model_spec, StrategyModel::B529.signal_spec());
    assert_eq!(
        ledger.first_buy_trade_ms(adopted.lot_id).unwrap(),
        Some(upd.event_time_ms)
    );
}
