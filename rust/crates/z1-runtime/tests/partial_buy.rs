//! Deterministic partial executions. No credentials, sockets, or real ledgers.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use exchange_binance::{
    AccountSummary, BookTicker, ExchangeError, ExchangeOrder, ExchangeResult, ExchangeVenue,
    OrderReceipt, OrderTradeUpdate, UserTrade, UserWsEvent,
};
use ledger_store::LedgerStore;
use risk_gate::{ApprovedOrder, OrderSide};
use rust_decimal::Decimal;
use tempfile::tempdir;
use trading_core::{Bar, ProductType, SymbolFilters};
use z1_runtime::{
    execute_live_buy_tick, handle_live_user_ws_event, reconcile_with_venue, ExecutionMode,
    RuntimeConfig, Z1RuntimeEngine,
};

const NOW: i64 = 1_796_205_000_000;
const SYMBOL: &str = "ETHUSDC";
const CID: &str = "Z1B218_B280_E1500_1_BUY";
const OID: &str = "77";
fn q(n: i64) -> Decimal {
    Decimal::new(n, 3)
}

fn bot(path: &std::path::Path, running: bool) -> (Mutex<Z1RuntimeEngine>, Arc<LedgerStore>) {
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::eth_b280_usdm_default()
    };
    let filters = SymbolFilters {
        symbol: SYMBOL.into(),
        tick_size: Decimal::new(1, 2),
        step_size: q(1),
        min_qty: q(1),
        min_notional: 20.into(),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USDC".into(),
        product_type: ProductType::UsdM,
    };
    let db = Arc::new(
        LedgerStore::open_with_options(path.join("test.db"), "Z1B218", None, 750.0).unwrap(),
    );
    if db.lot_count().unwrap() == 0 {
        db.create_open_buy(CID, OID, 1500.0, 0.03, "B280").unwrap();
    }
    let mut eng = Z1RuntimeEngine::new(cfg, filters, db.clone()).unwrap();
    eng.telemetry.running = running;
    (Mutex::new(eng), db)
}

fn buy(status: &str, qty: Decimal) -> ExchangeOrder {
    ExchangeOrder {
        symbol: SYMBOL.into(),
        client_order_id: CID.into(),
        order_id: OID.into(),
        side: "BUY".into(),
        status: status.into(),
        price: 1500.into(),
        orig_qty: q(30),
        executed_qty: qty,
        avg_price: 1499.into(),
        reduce_only: false,
    }
}
fn event(ord: ExchangeOrder) -> UserWsEvent {
    UserWsEvent::OrderTradeUpdate(Box::new(OrderTradeUpdate {
        symbol: ord.symbol,
        client_order_id: ord.client_order_id,
        order_id: ord.order_id,
        side: ord.side,
        execution_type: "TRADE".into(),
        order_status: ord.status,
        last_filled_qty: ord.executed_qty,
        cumulative_filled_qty: ord.executed_qty,
        last_filled_price: ord.avg_price,
        avg_price: ord.avg_price,
        commission: Decimal::ZERO,
        realized_profit: Decimal::ZERO,
        trade_id: "111".into(),
        is_maker: true,
        event_time_ms: NOW,
    }))
}
fn ticker() -> BookTicker {
    BookTicker {
        symbol: SYMBOL.into(),
        bid: 1499.into(),
        ask: 1500.into(),
        event_time_ms: NOW,
    }
}

struct Venue {
    open: ExchangeOrder,
    terminal: Mutex<Option<ExchangeOrder>>,
    ambiguous: bool,
    cancels: AtomicUsize,
    sells: Mutex<Vec<Decimal>>,
}
impl Venue {
    fn new(final_status: Option<ExchangeOrder>, ambiguous: bool) -> Self {
        Self {
            open: buy("PARTIALLY_FILLED", q(10)),
            terminal: Mutex::new(final_status),
            ambiguous,
            cancels: AtomicUsize::new(0),
            sells: Mutex::default(),
        }
    }
    fn assert_activity(&self, n: usize, expected: &[Decimal]) {
        assert_eq!(self.cancels.load(Ordering::SeqCst), n);
        assert_eq!(self.sells.lock().unwrap().as_slice(), expected);
    }
}

#[async_trait]
impl ExchangeVenue for Venue {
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
            position_qty: q(10),
            unrealized_pnl_usd: Decimal::ZERO,
        })
    }
    async fn fetch_owned_open_orders(&self, _: &str) -> ExchangeResult<Vec<ExchangeOrder>> {
        Ok(if self.cancels.load(Ordering::SeqCst) == 0 {
            vec![self.open.clone()]
        } else {
            vec![]
        })
    }
    async fn fetch_order_by_client_id(
        &self,
        sym: &str,
        cid: &str,
        oid: Option<&str>,
    ) -> ExchangeResult<Option<ExchangeOrder>> {
        assert_eq!((sym, cid, oid), (SYMBOL, CID, Some(OID)));
        Ok(if self.cancels.load(Ordering::SeqCst) == 0 {
            Some(self.open.clone())
        } else {
            self.terminal.lock().unwrap().clone()
        })
    }
    async fn fetch_user_trades(&self, _: &str, _: usize) -> ExchangeResult<Vec<UserTrade>> {
        Ok(vec![])
    }
    async fn submit_order(&self, approved: ApprovedOrder) -> ExchangeResult<OrderReceipt> {
        let o = approved.order();
        assert!(o.reduce_only);
        assert_eq!(o.side, OrderSide::Sell);
        assert_eq!(o.symbol, SYMBOL);
        assert!(o.client_order_id.starts_with("Z1B218_"));
        self.sells.lock().unwrap().push(o.qty);
        Ok(OrderReceipt {
            order_id: "222".into(),
            client_order_id: o.client_order_id.clone(),
            status: "NEW".into(),
            price: o.price,
            orig_qty: o.qty,
            executed_qty: Decimal::ZERO,
        })
    }
    async fn cancel_owned_order(&self, sym: &str, cid: &str) -> ExchangeResult<OrderReceipt> {
        assert_eq!((sym, cid), (SYMBOL, CID));
        self.cancels.fetch_add(1, Ordering::SeqCst);
        if self.ambiguous {
            return Err(ExchangeError::InvalidConfig("simulated timeout".into()));
        }
        Ok(OrderReceipt {
            order_id: OID.into(),
            client_order_id: CID.into(),
            status: "CANCELED".into(),
            price: 1500.into(),
            orig_qty: q(30),
            executed_qty: self.open.executed_qty,
        })
    }
}

#[tokio::test]
async fn duplicate_partial_events_cancel_once_and_protect_only_confirmed_fill() {
    let dir = tempdir().unwrap();
    let (eng, db) = bot(dir.path(), true);
    let venue = Venue::new(Some(buy("CANCELED", q(17))), false);
    let send = || handle_live_user_ws_event(&eng, &venue, event(venue.open.clone()), NOW);
    let (a, b) = tokio::join!(send(), send());
    a.unwrap();
    b.unwrap();
    send().await.unwrap();
    venue.assert_activity(1, &[q(17)]);
    let lot = db.get_lot(1).unwrap().unwrap();
    assert_eq!(lot.status, "OPEN_TP");
    assert_eq!((lot.filled_buy_qty, lot.avg_entry_price), (0.017, 1499.0));
    assert!(db.mark_buy_canceled(1).is_err());
    assert!(db.mark_buy_filled(1, 0.010, 1499.0, 0.0).is_err());
}

#[tokio::test]
async fn partial_from_sync_waits_while_paused_then_survives_restart_and_cancel_race() {
    let dir = tempdir().unwrap();
    let venue = Venue::new(Some(buy("FILLED", q(30))), true);
    {
        let (eng, db) = bot(dir.path(), false);
        reconcile_with_venue(&eng, &venue, NOW).await.unwrap();
        handle_live_user_ws_event(&eng, &venue, event(buy("PARTIALLY_FILLED", q(12))), NOW)
            .await
            .unwrap();
        assert_eq!(db.get_lot(1).unwrap().unwrap().filled_buy_qty, 0.012);
        execute_live_buy_tick(&eng, &venue, &ticker(), NOW)
            .await
            .unwrap();
        venue.assert_activity(0, &[]);
    }
    let (eng, db) = bot(dir.path(), true);
    assert_eq!(db.get_lot(1).unwrap().unwrap().filled_buy_qty, 0.012);
    // Fresh signed status agrees with the last observed partial.
    let mut venue = venue;
    venue.open.executed_qty = q(12);
    execute_live_buy_tick(&eng, &venue, &ticker(), NOW)
        .await
        .unwrap();
    venue.assert_activity(1, &[q(30)]);
}

#[tokio::test]
async fn unknown_cancel_and_stale_zero_fill_retain_the_original_reservation() {
    let dir = tempdir().unwrap();
    let (eng, db) = bot(dir.path(), true);
    let venue = Venue::new(None, true);
    handle_live_user_ws_event(&eng, &venue, event(venue.open.clone()), NOW)
        .await
        .unwrap();
    for ord in [
        buy("CANCELED", q(0)),
        buy("EXPIRED", q(9)),
        ExchangeOrder {
            order_id: "999".into(),
            ..buy("FILLED", q(30))
        },
    ] {
        handle_live_user_ws_event(&eng, &venue, event(ord), NOW)
            .await
            .unwrap();
    }
    reconcile_with_venue(&eng, &venue, NOW).await.unwrap();
    execute_live_buy_tick(&eng, &venue, &ticker(), NOW)
        .await
        .unwrap();
    venue.assert_activity(1, &[]);
    let lot = db.get_lot(1).unwrap().unwrap();
    assert_eq!(lot.status, "OPEN_BUY");
    assert_eq!(lot.filled_buy_qty, 0.010);
    assert_eq!(db.summary(1499.0).unwrap().bot_pending_buy_qty, 0.030);
    *venue.terminal.lock().unwrap() = Some(buy("CANCELED", q(15)));
    reconcile_with_venue(&eng, &venue, NOW).await.unwrap();
    venue.assert_activity(1, &[]);
    execute_live_buy_tick(&eng, &venue, &ticker(), NOW)
        .await
        .unwrap();
    venue.assert_activity(1, &[q(15)]);
}

#[tokio::test]
async fn wrong_symbol_owner_order_or_side_never_cancels_a_buy() {
    let dir = tempdir().unwrap();
    let (eng, db) = bot(dir.path(), true);
    let venue = Venue::new(None, false);
    for ord in [
        ExchangeOrder {
            symbol: "ETHUSDT".into(),
            ..venue.open.clone()
        },
        ExchangeOrder {
            client_order_id: "Z1E002_B280_E1500_1_BUY".into(),
            ..venue.open.clone()
        },
        ExchangeOrder {
            order_id: "888".into(),
            ..venue.open.clone()
        },
        ExchangeOrder {
            side: "SELL".into(),
            ..venue.open.clone()
        },
    ] {
        handle_live_user_ws_event(&eng, &venue, event(ord), NOW)
            .await
            .unwrap();
    }
    venue.assert_activity(0, &[]);
    assert_eq!(db.get_lot(1).unwrap().unwrap().filled_buy_qty, 0.0);
}

#[tokio::test]
async fn dust_fill_is_not_rounded_up_or_discarded() {
    let dir = tempdir().unwrap();
    let (eng, db) = bot(dir.path(), true);
    let dust = Decimal::new(5, 4);
    let mut venue = Venue::new(Some(buy("CANCELED", dust)), false);
    venue.open.executed_qty = dust;
    handle_live_user_ws_event(&eng, &venue, event(venue.open.clone()), NOW)
        .await
        .unwrap();
    venue.assert_activity(1, &[]);
    let lot = db.get_lot(1).unwrap().unwrap();
    assert_eq!(lot.status, "HOLDING");
    assert_eq!(lot.filled_buy_qty, 0.0005);
}

#[tokio::test]
async fn stale_signed_quantity_cannot_cancel_or_shrink_the_known_fill() {
    let dir = tempdir().unwrap();
    let (eng, db) = bot(dir.path(), true);
    let venue = Venue::new(None, false);
    handle_live_user_ws_event(&eng, &venue, event(buy("PARTIALLY_FILLED", q(12))), NOW)
        .await
        .unwrap();
    reconcile_with_venue(&eng, &venue, NOW).await.unwrap();
    venue.assert_activity(0, &[]);
    let lot = db.get_lot(1).unwrap().unwrap();
    assert_eq!(lot.status, "OPEN_BUY");
    assert_eq!(lot.filled_buy_qty, 0.012);
}
