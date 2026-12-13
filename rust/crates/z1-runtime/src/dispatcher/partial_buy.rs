//! Keep partially executed entries reserved until a terminal, matching
//! execution is confirmed. Only the running slot can cancel its remainder.
use std::sync::Mutex;
use std::time::{Duration, Instant};

use exchange_binance::{owns_client_order_id, ExchangeOrder, ExchangeVenue, UserTrade};
use ledger_store::{LotRecord, LotStatus};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use super::{record_order_trades, scoped_order, Z1RuntimeEngine};

pub(super) fn observe(
    eng: &mut Z1RuntimeEngine,
    client_id: &str,
    order_id: &str,
    qty: Decimal,
) -> Result<bool, String> {
    if !eng.is_configured()
        || !eng.config.mode.sends_live_orders()
        || !owns_client_order_id(&eng.config.client_prefix, client_id)
        || order_id.is_empty()
        || order_id == "0"
        || qty <= Decimal::ZERO
    {
        return Ok(false);
    }
    let Some(lot) = eng
        .ledger
        .find_lot_by_client_buy_id(client_id)
        .map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    let q = qty.to_f64().ok_or("Invalid partial BUY quantity")?;
    if lot.status != "OPEN_BUY" || lot.buy_order_id != order_id || q > lot.target_qty {
        return Ok(false);
    }
    let advanced = eng
        .ledger
        .observe_partial_buy(lot.lot_id, client_id, order_id, q)
        .map_err(|e| e.to_string())?;
    if advanced {
        let _ = eng.ledger.log_event(
            "WARN",
            "BUY_PARTIAL_PENDING",
            &format!(
                "Lot #{} has {qty} executed; awaiting terminal BUY confirmation",
                lot.lot_id
            ),
        );
    }
    eng.telemetry.entry_gate_reason = "PARTIAL_BUY_PENDING".into();
    Ok(advanced)
}

fn matches_order(eng: &Z1RuntimeEngine, lot: &LotRecord, order: &ExchangeOrder) -> bool {
    scoped_order(order, &eng.config.symbol, &eng.config.client_prefix)
        && order.side.eq_ignore_ascii_case("BUY")
        && !order.reduce_only
        && order.client_order_id == lot.client_buy_id
        && !order.order_id.is_empty()
        && order.order_id == lot.buy_order_id
        && order
            .orig_qty
            .to_f64()
            .is_some_and(|q| (q - lot.target_qty).abs() < 1e-9)
        && order.executed_qty > Decimal::ZERO
        && order.executed_qty <= order.orig_qty
        && order
            .executed_qty
            .to_f64()
            .is_some_and(|q| q >= lot.filled_buy_qty)
}

/// Called with a freshly re-read lot under the engine mutex. Never infer a
/// terminal quantity from a recent-trades window or a missing order.
pub(super) fn confirm(
    eng: &mut Z1RuntimeEngine,
    lot: &LotRecord,
    order: &ExchangeOrder,
    trades: &[UserTrade],
) -> Result<bool, String> {
    if lot.status != "OPEN_BUY"
        || !matches_order(eng, lot, order)
        || !matches!(order.status.as_str(), "FILLED" | "CANCELED" | "EXPIRED")
        || (order.status == "FILLED" && order.executed_qty != order.orig_qty)
    {
        return Ok(false);
    }
    let qty = order.executed_qty.to_f64().ok_or("Invalid BUY execution")?;
    let (sum, value, fees) = record_order_trades(
        eng,
        trades,
        &lot.buy_order_id,
        &lot.client_buy_id,
        lot.lot_id,
        "BUY",
    );
    let avg = match order.avg_price.to_f64() {
        Some(p) if p > 0.0 => p,
        _ if sum > 0.0 && (sum - qty).abs() < 1e-9 && value > 0.0 => value / sum,
        _ => return Ok(false),
    };
    let total_fees = eng
        .ledger
        .sum_order_commission(&lot.buy_order_id, "BUY")
        .unwrap_or(fees)
        .max(fees);
    eng.ledger
        .mark_buy_filled(lot.lot_id, qty, avg, total_fees)
        .map_err(|e| e.to_string())?;
    eng.unacked_buy_missing.remove(&lot.lot_id);
    eng.refresh_dynamic_tp();
    eng.partial_cancel_attempt = None;
    let _ = eng.ledger.log_event(
        "INFO",
        "BUY_PARTIAL_CONFIRMED",
        &format!("Lot #{} terminal quantity {qty} @ {avg}", lot.lot_id),
    );
    Ok(true)
}

/// Returns true if this cycle was dedicated to a partial BUY. A replacement
/// or fresh entry must never follow a partial-fill cancellation in that cycle.
pub(super) async fn service<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
) -> Result<bool, String> {
    let (id, book, gate) = {
        let eng = engine.lock().expect("engine mutex");
        if !eng.telemetry.running || !eng.is_configured() || !eng.config.mode.sends_live_orders() {
            return Ok(false);
        }
        let Some(lot) = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|l| l.filled_buy_qty > 0.0)
        else {
            return Ok(false);
        };
        (
            lot.lot_id,
            eng.portfolio_book.clone(),
            eng.tp_dispatch_gate.clone(),
        )
    };
    // Lock order matches the normal BUY path. Drop both before TP dispatch.
    let entry = book.entry_gate.lock().await;
    let gate_guard = gate.write().await;
    let (lot, symbol) = {
        let mut eng = engine.lock().expect("engine mutex");
        let Some(lot) = eng.ledger.get_lot(id).map_err(|e| e.to_string())? else {
            return Err("Partial BUY lot disappeared".into());
        };
        if !eng.telemetry.running
            || lot.status != "OPEN_BUY"
            || lot.filled_buy_qty <= 0.0
            || lot.buy_order_id.is_empty()
            || lot.buy_order_id == "0"
            || !owns_client_order_id(&eng.config.client_prefix, &lot.client_buy_id)
        {
            return Ok(true);
        }
        if eng
            .partial_cancel_attempt
            .is_some_and(|(prev, at)| prev == id && at.elapsed() < Duration::from_secs(4))
        {
            return Ok(true);
        }
        eng.partial_cancel_attempt = Some((id, Instant::now()));
        eng.telemetry.entry_gate_reason = "PARTIAL_BUY_PENDING".into();
        (lot, eng.config.symbol.clone())
    };
    let lookup =
        || venue.fetch_order_by_client_id(&symbol, &lot.client_buy_id, Some(&lot.buy_order_id));
    let Some(mut order) = lookup().await.map_err(|e| e.to_string())? else {
        return Ok(true);
    };
    let mut floor = order.executed_qty;
    {
        let mut eng = engine.lock().expect("engine mutex");
        let Some(current) = eng.ledger.get_lot(id).map_err(|e| e.to_string())? else {
            return Ok(true);
        };
        if !eng.telemetry.running
            || current.status != "OPEN_BUY"
            || !matches_order(&eng, &current, &order)
        {
            return Ok(true);
        }
        if order.status == "PARTIALLY_FILLED" {
            if order.executed_qty >= order.orig_qty {
                return Ok(true);
            }
            observe(
                &mut eng,
                &order.client_order_id,
                &order.order_id,
                order.executed_qty,
            )?;
        }
    }
    if order.status == "PARTIALLY_FILLED" {
        // A timeout can mean the remainder was canceled, or filled before the
        // cancellation arrived. Resolve both using the exact signed order.
        let receipt = venue.cancel_owned_order(&symbol, &lot.client_buy_id).await;
        if let Ok(r) = receipt {
            if r.order_id != lot.buy_order_id || r.client_order_id != lot.client_buy_id {
                return Err(format!(
                    "Partial BUY cancel identity mismatch for lot #{id}"
                ));
            }
            floor = floor.max(r.executed_qty);
            if floor <= order.orig_qty {
                let mut eng = engine.lock().expect("engine mutex");
                observe(&mut eng, &lot.client_buy_id, &lot.buy_order_id, floor)?;
            }
        }
        let Some(fresh) = lookup().await.map_err(|e| e.to_string())? else {
            return Ok(true);
        };
        order = fresh;
    }
    if order.executed_qty < floor
        || !matches!(order.status.as_str(), "FILLED" | "CANCELED" | "EXPIRED")
    {
        return Ok(true);
    }
    let trades = venue
        .fetch_user_trades(&symbol, 200)
        .await
        .unwrap_or_default();
    {
        let mut eng = engine.lock().expect("engine mutex");
        let Some(current) = eng.ledger.get_lot(id).map_err(|e| e.to_string())? else {
            return Ok(true);
        };
        confirm(&mut eng, &current, &order, &trades)?;
    }
    drop(gate_guard);
    drop(entry);
    Ok(true)
}

/// Settle an already-marked partial `OPEN_BUY` during `POST /api/stop` while caller holds
/// `portfolio_book.entry_gate`. Runs even after `running` is set to `false` so any partial fill
/// is canceled on its remainder, promoted to `HOLDING`, and immediately protected with a TP.
pub(super) async fn settle_partial_on_stop<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    id: i64,
) -> Result<bool, String> {
    let gate = engine
        .lock()
        .expect("engine mutex")
        .tp_dispatch_gate
        .clone();
    let _gate_guard = gate.write().await;
    let (lot, symbol) = {
        let eng = engine.lock().expect("engine mutex");
        let Some(lot) = eng.ledger.get_lot(id).map_err(|e| e.to_string())? else {
            return Ok(false);
        };
        if matches!(lot.status.as_str(), "HOLDING" | "OPEN_TP") {
            return Ok(true);
        }
        if lot.status != "OPEN_BUY"
            || lot.filled_buy_qty <= 0.0
            || lot.buy_order_id.is_empty()
            || lot.buy_order_id == "0"
            || !owns_client_order_id(&eng.config.client_prefix, &lot.client_buy_id)
        {
            return Ok(false);
        }
        (lot, eng.config.symbol.clone())
    };
    let lookup =
        || venue.fetch_order_by_client_id(&symbol, &lot.client_buy_id, Some(&lot.buy_order_id));
    let Some(mut order) = lookup().await.map_err(|e| e.to_string())? else {
        return Ok(false);
    };
    let mut floor = order.executed_qty;
    {
        let mut eng = engine.lock().expect("engine mutex");
        let Some(current) = eng.ledger.get_lot(id).map_err(|e| e.to_string())? else {
            return Ok(false);
        };
        if matches!(current.status.as_str(), "HOLDING" | "OPEN_TP") {
            return Ok(true);
        }
        if current.status != "OPEN_BUY" || !matches_order(&eng, &current, &order) {
            return Ok(false);
        }
        if order.status == "PARTIALLY_FILLED" && order.executed_qty < order.orig_qty {
            observe(
                &mut eng,
                &order.client_order_id,
                &order.order_id,
                order.executed_qty,
            )?;
        }
    }
    if order.status == "PARTIALLY_FILLED" {
        let receipt = venue.cancel_owned_order(&symbol, &lot.client_buy_id).await;
        if let Ok(r) = receipt {
            if r.order_id != lot.buy_order_id || r.client_order_id != lot.client_buy_id {
                return Err(format!(
                    "Partial BUY cancel identity mismatch for lot #{id}"
                ));
            }
            floor = floor.max(r.executed_qty);
            if floor <= order.orig_qty {
                let mut eng = engine.lock().expect("engine mutex");
                observe(&mut eng, &lot.client_buy_id, &lot.buy_order_id, floor)?;
            }
        }
        let Some(fresh) = lookup().await.map_err(|e| e.to_string())? else {
            return Ok(false);
        };
        order = fresh;
    }
    if order.executed_qty < floor
        || !matches!(order.status.as_str(), "FILLED" | "CANCELED" | "EXPIRED")
    {
        return Ok(false);
    }
    let trades = venue
        .fetch_user_trades(&symbol, 200)
        .await
        .unwrap_or_default();
    let mut eng = engine.lock().expect("engine mutex");
    let Some(current) = eng.ledger.get_lot(id).map_err(|e| e.to_string())? else {
        return Ok(false);
    };
    if matches!(current.status.as_str(), "HOLDING" | "OPEN_TP") {
        return Ok(true);
    }
    confirm(&mut eng, &current, &order, &trades)
}
