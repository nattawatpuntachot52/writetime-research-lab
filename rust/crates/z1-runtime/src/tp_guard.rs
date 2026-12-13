//! Last check before committing a Live BUY. A local OPEN_TP row may only
//! be a reservation, or may refer to a TP already canceled on the exchange.
use std::collections::{HashMap, HashSet};

use exchange_binance::{owns_client_order_id, ExchangeOrder};
use ledger_store::{LotRecord, LotStatus};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::engine::Z1RuntimeEngine;

pub(crate) fn active(eng: &Z1RuntimeEngine) -> Result<Vec<LotRecord>, &'static str> {
    eng.ledger
        .list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ]))
        .map_err(|_| "TP_LEDGER_UNAVAILABLE")
}

pub(crate) fn verify(
    symbol: &str,
    prefix: &str,
    lots: &[LotRecord],
    orders: &[ExchangeOrder],
) -> Result<(), &'static str> {
    let mut sells = HashMap::new();
    let mut exchange_ids = HashSet::new();
    for order in orders {
        if !order.symbol.eq_ignore_ascii_case(symbol)
            || !owns_client_order_id(prefix, &order.client_order_id)
        {
            continue;
        }
        if order.side.eq_ignore_ascii_case("BUY") {
            return Err("ENTRY_ALREADY_PENDING");
        }
        if !order.side.eq_ignore_ascii_case("SELL")
            || !order.reduce_only
            || order.order_id.is_empty()
            || !matches!(order.status.as_str(), "NEW" | "PARTIALLY_FILLED")
            || order.price <= Decimal::ZERO
            || order.executed_qty < Decimal::ZERO
            || order.executed_qty >= order.orig_qty
            || !exchange_ids.insert(order.order_id.as_str())
            || sells
                .insert(order.client_order_id.as_str(), order)
                .is_some()
        {
            return Err("TP_ORDER_UNCONFIRMED");
        }
    }
    for lot in lots {
        if lot.status == "OPEN_BUY" {
            return Err("ENTRY_ALREADY_PENDING");
        }
        if lot.status != "OPEN_TP"
            || lot.sell_order_id.is_empty()
            || !owns_client_order_id(prefix, &lot.client_buy_id)
            || !owns_client_order_id(prefix, &lot.client_sell_id)
            || !lot.filled_buy_qty.is_finite()
            || !lot.filled_sell_qty.is_finite()
            || lot.filled_sell_qty < 0.0
            || lot.filled_buy_qty <= lot.filled_sell_qty
        {
            return Err("TP_AWAITING_PROTECTION");
        }
        let o = sells
            .remove(lot.client_sell_id.as_str())
            .ok_or("TP_MISSING_ON_EXCHANGE")?;
        if o.order_id != lot.sell_order_id
            || !o
                .price
                .to_f64()
                .is_some_and(|v| (v - lot.tp_price).abs() < 1e-9)
            || !(o.orig_qty - o.executed_qty)
                .to_f64()
                .is_some_and(|v| (v - (lot.filled_buy_qty - lot.filled_sell_qty)).abs() < 1e-9)
        {
            return Err("TP_ID_PRICE_OR_QTY_MISMATCH");
        }
    }
    if !sells.is_empty() {
        return Err("TP_UNMATCHED_ON_EXCHANGE");
    }
    Ok(())
}
