use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::Instant;

use exchange_binance::{
    owns_client_order_id, AccountSummary, BookTicker, ExchangeError, ExchangeOrder, ExchangeVenue,
    OrderReceipt, UserTrade, UserWsEvent,
};
use ledger_store::{LotStatus, SeenTradeInput};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::engine::{LiveBuyAction, Z1RuntimeEngine};

mod partial_buy;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReconcileReport {
    pub owned_open_orders: Vec<ExchangeOrder>,
    pub account: Option<AccountSummary>,
    pub adopted_orphans: usize,
    pub recovered_fills: usize,
    pub canceled_missing: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StopCancelReport {
    pub canceled_buys: usize,
    pub partial_filled_buys: usize,
    pub failed_buys: usize,
    pub error: Option<String>,
}

impl ReconcileReport {
    /// Only the watchdog may release its own pause, after a fresh signed account and order snapshot.
    pub fn recover_feed_pause(
        &self,
        eng: &mut Z1RuntimeEngine,
        started_ms: i64,
        now_ms: i64,
    ) -> bool {
        if !eng.config.mode.sends_live_orders()
            || !eng.feed_ready(started_ms, now_ms)
            || !eng.telemetry.ws_connected
            || !eng.telemetry.user_ws_connected
            || !eng.telemetry.ws_kline_connected
            || self.account.is_none()
        {
            return false;
        }
        let Ok(lots) = eng.ledger.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ])) else {
            return false;
        };
        // Every managed lot must be protected by its matching resting TP. Pending cancels,
        // unknown orders and partially reconciled fills get another reconciliation cycle.
        if crate::tp_guard::verify(
            &eng.config.symbol,
            &eng.config.client_prefix,
            &lots,
            &self.owned_open_orders,
        )
        .is_err()
        {
            return false;
        }
        eng.set_kill_switch(
            risk_gate::KillSwitchState::Normal,
            "WATCHDOG_RECOVERED: stable quotes and reconciled managed orders",
        );
        true
    }
}

/// The account can return orders for several bots on the very same instrument.
/// Apply the scope before using any lot number, which is local to one database.
fn scoped_order(order: &ExchangeOrder, symbol: &str, prefix: &str) -> bool {
    order.symbol.eq_ignore_ascii_case(symbol)
        && owns_client_order_id(prefix, &order.client_order_id)
}

fn parse_tp_lot_id(cid: &str) -> Option<i64> {
    let idx = cid.rfind("_TP")?;
    let suffix = &cid[idx + 3..];
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffix.parse::<i64>().ok()
}

/// Record order trades into `seen_trades` and return `(qty_sum, price_qty_sum, fee_sum)`.
/// Using `price_qty_sum / qty_sum` computes the exact execution VWAP for BOTH USD-M and COIN-M
/// (avoiding the COIN-M bug where `quote_qty / qty == contract_size_usd` instead of price!).
fn record_order_trades(
    eng: &Z1RuntimeEngine,
    trades: &[UserTrade],
    order_id: &str,
    client_order_id: &str,
    lot_id: i64,
    side: &str,
) -> (f64, f64, f64) {
    let mut qty_sum = 0.0;
    let mut price_qty_sum = 0.0;
    let mut fee_sum = 0.0;
    for t in trades {
        if order_id.is_empty()
            || t.order_id != order_id
            || !t.symbol.eq_ignore_ascii_case(&eng.config.symbol)
            || !t.side.eq_ignore_ascii_case(side)
        {
            continue;
        }
        let q = t.qty.to_f64().unwrap_or(0.0);
        let p = t.price.to_f64().unwrap_or(0.0);
        let qv = if t.quote_qty > Decimal::ZERO {
            t.quote_qty.to_f64().unwrap_or(0.0)
        } else {
            eng.filters
                .quote_notional(t.qty, t.price)
                .to_f64()
                .unwrap_or(q * p)
        };
        let f = t.commission.to_f64().unwrap_or(0.0);
        qty_sum += q;
        price_qty_sum += q * p;
        fee_sum += f;
        let _ = eng.ledger.record_seen_trade(&SeenTradeInput {
            trade_id: t.trade_id.clone(),
            order_id: t.order_id.clone(),
            client_order_id: client_order_id.to_string(),
            lot_id,
            side: t.side.clone(),
            qty: q,
            price: p,
            quote_qty: qv,
            commission: f,
            realized_pnl: t.realized_pnl.to_f64().unwrap_or(0.0),
            is_maker: t.is_maker,
            trade_time_ms: t.time_ms,
        });
    }
    (qty_sum, price_qty_sum, fee_sum)
}

/// Reconcile local SQLite WAL ledger against exchange open orders, fills, and account balance.
///
/// Strictly enforces `MANAGED_ONLY` prefix filtering, adopts exchange-side orphan bot orders
/// after a crash/timeout so duplicates are impossible, and recovers fills missed offline.
pub async fn reconcile_with_venue<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    now_ms: i64,
) -> Result<ReconcileReport, String> {
    let gate = engine
        .lock()
        .expect("engine mutex")
        .tp_dispatch_gate
        .clone();
    let _snapshot = gate.write().await;
    let (symbol, prefix, model_spec, configured) = {
        let eng = engine.lock().expect("engine mutex");
        (
            eng.config.symbol.clone(),
            eng.config.client_prefix.clone(),
            eng.config.signal_spec.clone(),
            eng.is_configured(),
        )
    };

    let mut owned_open = venue.fetch_owned_open_orders(&symbol).await.map_err(|e| {
        if configured {
            engine.lock().expect("engine mutex").last_account_ms = 0;
        }
        format!("fetch_owned_open_orders failed: {e}")
    })?;
    owned_open.retain(|order| scoped_order(order, &symbol, &prefix));
    let account = venue.fetch_account_summary(&symbol).await.ok();

    let mut report = ReconcileReport {
        owned_open_orders: owned_open.clone(),
        account: account.clone(),
        ..ReconcileReport::default()
    };
    // A spare slot may inspect its prefix for conflicts during login. Keep
    // that snapshot read-only even if allocation completes during the await.
    if !configured {
        return Ok(report);
    }

    let open_by_cid: HashMap<String, &ExchangeOrder> = owned_open
        .iter()
        .map(|o| (o.client_order_id.clone(), o))
        .collect();

    // 1. Update portfolio risk inputs, adopt exchange orphans, backfill orderIds, find missing local orders
    let (missing_buys, missing_tps) = {
        let mut eng = engine.lock().expect("engine mutex");
        if let Some(acct) = &account {
            eng.portfolio_cash_usd = acct.available_balance_usd;
            eng.portfolio_uni_mmr = acct.uni_mmr;
            eng.update_portfolio_equity(
                acct.equity_usd.to_f64().unwrap_or(0.0),
                acct.wallet_balance_usd.to_f64().unwrap_or(0.0),
                now_ms,
            );
        } else {
            eng.last_account_ms = 0;
            eng.portfolio_cash_usd = Decimal::ZERO;
            eng.portfolio_uni_mmr = Decimal::ZERO;
        }

        let open_buys = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .map_err(|e| e.to_string())?;
        let open_tps = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenTp, LotStatus::Holding]))
            .map_err(|e| e.to_string())?;
        if open_buys.iter().chain(&open_tps).any(|lot| {
            !owns_client_order_id(&prefix, &lot.client_buy_id)
                || (!lot.client_sell_id.is_empty()
                    && !owns_client_order_id(&prefix, &lot.client_sell_id))
        }) {
            eng.last_account_ms = 0;
            return Err("Active ledger orders belong to another bot".into());
        }

        for (cid, ord) in &open_by_cid {
            if ord.side.eq_ignore_ascii_case("BUY") {
                if eng
                    .ledger
                    .find_lot_by_client_buy_id(cid)
                    .ok()
                    .flatten()
                    .is_none()
                {
                    let px = ord.price.to_f64().unwrap_or(0.0);
                    let qty = ord.orig_qty.to_f64().unwrap_or(0.0);
                    let owner_spec = eng.entry_model_spec(cid, &model_spec);
                    if let Ok(Some(lot_id)) =
                        eng.ledger
                            .adopt_orphan_buy_lot(cid, &ord.order_id, px, qty, owner_spec)
                    {
                        report.adopted_orphans += 1;
                        let qty_unit = eng.config.qty_unit();
                        let _ = eng.ledger.log_event(
                            "WARN",
                            "ORPHAN_BUY_ADOPTED",
                            &format!(
                                "Adopted exchange BUY {cid} as lot #{lot_id} ({qty:.4} {qty_unit} @ {px:.3})"
                            ),
                        );
                    }
                }
            } else if ord.side.eq_ignore_ascii_case("SELL") {
                if let Some(target_id) = parse_tp_lot_id(cid) {
                    if let Ok(Some(lot)) = eng.ledger.get_lot(target_id) {
                        if lot.status == "HOLDING"
                            && (lot.client_sell_id.is_empty() || lot.client_sell_id == *cid)
                            && ord.symbol == symbol
                            && ord.reduce_only
                        {
                            let tp_px = ord.price.to_f64().unwrap_or(0.0);
                            if eng
                                .ledger
                                .attach_tp_order(target_id, cid, &ord.order_id, tp_px)
                                .is_ok()
                            {
                                report.adopted_orphans += 1;
                                let _ = eng.ledger.log_event(
                                    "WARN",
                                    "ORPHAN_TP_ADOPTED",
                                    &format!(
                                        "Re-attached exchange TP {cid} to lot #{target_id} @ {tp_px:.2}"
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }

        // Backfill order_ids for persisted intents still resting on exchange
        for lot in &open_buys {
            if let Some(ord) = open_by_cid.get(&lot.client_buy_id) {
                eng.unacked_buy_missing.remove(&lot.lot_id);
                if lot.buy_order_id.is_empty() && !ord.order_id.is_empty() {
                    let _ = eng.ledger.update_buy_order_id(lot.lot_id, &ord.order_id);
                }
            }
        }
        for lot in &open_tps {
            if lot.status == "OPEN_TP"
                && lot.sell_order_id.is_empty()
                && !lot.client_sell_id.is_empty()
            {
                if let Some(ord) = open_by_cid.get(&lot.client_sell_id) {
                    if !ord.order_id.is_empty() {
                        let tp_px = if lot.tp_price > 0.0 {
                            lot.tp_price
                        } else {
                            ord.price.to_f64().unwrap_or(0.0)
                        };
                        let _ = eng.ledger.attach_tp_order(
                            lot.lot_id,
                            &lot.client_sell_id,
                            &ord.order_id,
                            tp_px,
                        );
                    }
                }
            }
        }

        // Login, manual Sync and background reconciliation never submit or
        // cancel orders. Persist confirmed partials for the running slot.
        for order in &owned_open {
            if order.side.eq_ignore_ascii_case("BUY")
                && order.status == "PARTIALLY_FILLED"
                && !order.reduce_only
                && order.executed_qty < order.orig_qty
            {
                partial_buy::observe(
                    &mut eng,
                    &order.client_order_id,
                    &order.order_id,
                    order.executed_qty,
                )?;
            }
        }
        let refreshed_buys = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap_or_default();
        let refreshed_tps = eng
            .ledger
            .list_lots(Some(&[LotStatus::OpenTp, LotStatus::Holding]))
            .map_err(|err| err.to_string())?;
        eng.clear_resolved_tp_errors();
        let miss_b: Vec<_> = refreshed_buys
            .into_iter()
            .filter(|l| !open_by_cid.contains_key(&l.client_buy_id))
            .collect();
        let miss_t: Vec<_> = refreshed_tps
            .into_iter()
            .filter(|l| {
                !l.client_sell_id.is_empty() && !open_by_cid.contains_key(&l.client_sell_id)
            })
            .collect();
        (miss_b, miss_t)
    };

    if missing_buys.is_empty() && missing_tps.is_empty() {
        return Ok(report);
    }

    // 2. Fetch recent user trades & exact order status for any missing local orders (outside lock)
    let trades = venue
        .fetch_user_trades(&symbol, 200)
        .await
        .map_err(|e| format!("fetch_user_trades failed: {e}"))?;
    let mut buy_statuses = Vec::with_capacity(missing_buys.len());
    for lot in &missing_buys {
        let oid = (!lot.buy_order_id.is_empty()).then_some(lot.buy_order_id.as_str());
        let ord = venue
            .fetch_order_by_client_id(&symbol, &lot.client_buy_id, oid)
            .await
            .map_err(|e| format!("BUY status lookup failed: {e}"))?;
        buy_statuses.push((lot.clone(), ord));
    }
    let mut tp_statuses = Vec::with_capacity(missing_tps.len());
    for lot in &missing_tps {
        let oid = (!lot.sell_order_id.is_empty()).then_some(lot.sell_order_id.as_str());
        let ord = venue
            .fetch_order_by_client_id(&symbol, &lot.client_sell_id, oid)
            .await
            .map_err(|e| format!("TP status lookup failed: {e}"))?;
        tp_statuses.push((lot.clone(), ord));
    }

    // 3. Commit reconciled lot transitions into SQLite WAL
    let mut eng = engine.lock().expect("engine mutex");
    for (lot, ord_opt) in buy_statuses {
        if !matches!(eng.ledger.get_lot(lot.lot_id).map_err(|e| e.to_string())?,
            Some(current) if current.status == "OPEN_BUY"
                && current.client_buy_id == lot.client_buy_id
                && current.buy_order_id == lot.buy_order_id)
        {
            eng.unacked_buy_missing.remove(&lot.lot_id);
            continue;
        }
        if ord_opt.as_ref().is_some_and(|o| {
            !scoped_order(o, &symbol, &prefix)
                || !o.side.eq_ignore_ascii_case("BUY")
                || o.client_order_id != lot.client_buy_id
                || (!lot.buy_order_id.is_empty() && o.order_id != lot.buy_order_id)
        }) {
            return Err(format!("Mismatched BUY status for lot #{}", lot.lot_id));
        }
        if ord_opt.is_some() {
            eng.unacked_buy_missing.remove(&lot.lot_id);
        }
        if let Some(current) = eng.ledger.get_lot(lot.lot_id).map_err(|e| e.to_string())? {
            if current.filled_buy_qty > 0.0 {
                eng.unacked_buy_missing.remove(&lot.lot_id);
                if let Some(ord) = &ord_opt {
                    if partial_buy::confirm(&mut eng, &current, ord, &trades)? {
                        report.recovered_fills += 1;
                    }
                }
                continue;
            }
            if let Some(ord) = ord_opt
                .as_ref()
                .filter(|o| o.status == "PARTIALLY_FILLED" && !o.reduce_only)
            {
                partial_buy::observe(
                    &mut eng,
                    &ord.client_order_id,
                    &ord.order_id,
                    ord.executed_qty,
                )?;
                continue;
            }
        }
        let oid = ord_opt
            .as_ref()
            .map(|o| o.order_id.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(lot.buy_order_id.as_str());
        let (t_qty, t_px_qty, t_fee) =
            record_order_trades(&eng, &trades, oid, &lot.client_buy_id, lot.lot_id, "BUY");
        let total_fee = eng
            .ledger
            .sum_order_commission(oid, "BUY")
            .unwrap_or(t_fee)
            .max(t_fee);
        let exec_qty = ord_opt
            .as_ref()
            .map(|o| o.executed_qty.to_f64().unwrap_or(0.0))
            .unwrap_or(0.0)
            .max(t_qty);
        if exec_qty > 1e-9 {
            eng.unacked_buy_missing.remove(&lot.lot_id);
        }
        let fallback_buy_px = if t_qty > 1e-9 && t_px_qty > 0.0 {
            t_px_qty / t_qty
        } else {
            lot.target_buy_price
        };
        let avg_px = ord_opt
            .as_ref()
            .map(|o| o.avg_price.to_f64().unwrap_or(0.0))
            .filter(|p| *p > 0.0)
            .unwrap_or(fallback_buy_px);
        let status_u = ord_opt
            .as_ref()
            .map(|o| o.status.to_ascii_uppercase())
            .unwrap_or_default();

        if exec_qty > 1e-9
            && (status_u.is_empty()
                || matches!(status_u.as_str(), "FILLED" | "CANCELED" | "EXPIRED"))
        {
            if eng
                .ledger
                .mark_buy_filled(lot.lot_id, exec_qty, avg_px, total_fee)
                .is_ok()
            {
                report.recovered_fills += 1;
                eng.unacked_buy_missing.remove(&lot.lot_id);
                if eng
                    .buy_submit_error
                    .as_deref()
                    .is_some_and(|e| e.contains(&lot.client_buy_id))
                {
                    eng.buy_submit_error = None;
                }
                eng.refresh_dynamic_tp();
                let qty_unit = eng.config.qty_unit();
                let _ = eng.ledger.log_event(
                    "INFO",
                    "BUY_FILL_RECONCILED",
                    &format!(
                        "Reconciled BUY fill for lot #{} ({:.4} {} @ {:.3}, fee={:.6})",
                        lot.lot_id, exec_qty, qty_unit, avg_px, total_fee
                    ),
                );
            }
        } else if matches!(status_u.as_str(), "CANCELED" | "EXPIRED" | "REJECTED")
            && eng.ledger.mark_buy_canceled(lot.lot_id).is_ok()
        {
            eng.portfolio_book.release(&symbol, &lot.client_buy_id);
            eng.unacked_buy_missing.remove(&lot.lot_id);
            if eng
                .buy_submit_error
                .as_deref()
                .is_some_and(|e| e.contains(&lot.client_buy_id))
            {
                eng.buy_submit_error = None;
            }
            report.canceled_missing += 1;
            let _ = eng.ledger.log_event(
                "WARN",
                "BUY_CANCELED_RECONCILED",
                &format!(
                    "Marked missing BUY {} as CANCELED (exchange status={})",
                    lot.client_buy_id, status_u
                ),
            );
        } else if ord_opt.is_none()
            && lot.buy_order_id.is_empty()
            && lot.filled_buy_qty <= 0.0
            && exec_qty <= 1e-9
        {
            // Bounded fail-closed expiry ONLY for unacknowledged WAL intents that return
            // confirmed Ok(None) (-2013) across >= 3 consecutive reconciles spanning >= 60s.
            let entry = eng
                .unacked_buy_missing
                .entry(lot.lot_id)
                .or_insert((0, now_ms));
            entry.0 = entry.0.saturating_add(1);
            let (misses, first_ms) = *entry;
            if misses >= 3
                && now_ms.saturating_sub(first_ms) >= 60_000
                && eng.ledger.mark_buy_canceled(lot.lot_id).is_ok()
            {
                eng.portfolio_book.release(&symbol, &lot.client_buy_id);
                eng.unacked_buy_missing.remove(&lot.lot_id);
                if eng
                    .buy_submit_error
                    .as_deref()
                    .is_some_and(|e| e.contains(&lot.client_buy_id))
                {
                    eng.buy_submit_error = None;
                }
                report.canceled_missing += 1;
                let _ = eng.ledger.log_event(
                    "WARN",
                    "BUY_CANCELED_RECONCILED",
                    &format!(
                        "Marked missing BUY {} as CANCELED (exchange status=NOT_FOUND_EXPIRED)",
                        lot.client_buy_id
                    ),
                );
            }
        }
    }

    for (lot, ord_opt) in tp_statuses {
        // A WS fill or cancellation can arrive while the signed REST reads are in flight.
        if !matches!(eng.ledger.get_lot(lot.lot_id).map_err(|e| e.to_string())?,
            Some(current) if matches!(current.status.as_str(), "HOLDING" | "OPEN_TP")
                  && current.client_sell_id == lot.client_sell_id
                  && current.sell_order_id == lot.sell_order_id
                  && current.filled_sell_qty == lot.filled_sell_qty)
        {
            continue;
        }
        if ord_opt.as_ref().is_some_and(|o| {
            o.symbol != symbol
                || !o.side.eq_ignore_ascii_case("SELL")
                || o.client_order_id != lot.client_sell_id
                || (!lot.sell_order_id.is_empty() && o.order_id != lot.sell_order_id)
        }) {
            return Err(format!("Mismatched TP status for lot #{}", lot.lot_id));
        }
        if let Some(open) = ord_opt
            .as_ref()
            .filter(|order| matches!(order.status.as_str(), "NEW" | "PARTIALLY_FILLED"))
        {
            if open.client_order_id == lot.client_sell_id
                && open.symbol == symbol
                && open.side.eq_ignore_ascii_case("SELL")
                && !open.order_id.is_empty()
            {
                eng.ledger
                    .confirm_tp_submission(lot.lot_id, &lot.client_sell_id, &open.order_id)
                    .map_err(|e| e.to_string())?;
            }
            continue;
        }
        let oid = ord_opt
            .as_ref()
            .map(|o| o.order_id.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(lot.sell_order_id.as_str());
        let (t_qty, t_px_qty, t_fee) =
            record_order_trades(&eng, &trades, oid, &lot.client_sell_id, lot.lot_id, "SELL");
        // A missing status is sufficient to release a rejected, unacknowledged reservation.
        // For a previously confirmed TP, however, the venue may still be reporting the
        // final partial fill. Keep its IDs until we know the final quantity.
        let remaining = lot.filled_buy_qty - lot.filled_sell_qty;
        if ord_opt.is_none() && !lot.sell_order_id.is_empty() && t_qty + 1e-9 < remaining {
            warn!(lot_id = lot.lot_id, cid = %lot.client_sell_id, "Awaiting confirmed TP status before repricing");
            continue;
        }
        let exec_qty = ord_opt
            .as_ref()
            .map(|o| o.executed_qty.to_f64().unwrap_or(0.0))
            .unwrap_or(0.0)
            .max(t_qty);
        let fallback_exit_px = if t_qty > 1e-9 && t_px_qty > 0.0 {
            t_px_qty / t_qty
        } else {
            lot.tp_price
        };
        let avg_exit = ord_opt
            .as_ref()
            .map(|o| o.avg_price.to_f64().unwrap_or(0.0))
            .filter(|p| *p > 0.0)
            .unwrap_or(fallback_exit_px);
        let status_u = ord_opt
            .as_ref()
            .map(|o| o.status.to_ascii_uppercase())
            .unwrap_or_default();

        if exec_qty > 1e-9 {
            if lot.sell_order_id.is_empty() && !oid.is_empty() {
                eng.ledger
                    .confirm_tp_submission(lot.lot_id, &lot.client_sell_id, oid)
                    .map_err(|e| e.to_string())?;
            }
            if let Ok(realized) = eng
                .ledger
                .mark_tp_filled(lot.lot_id, exec_qty, avg_exit, t_fee)
            {
                report.recovered_fills += 1;
                eng.refresh_dynamic_tp();
                let qty_unit = eng.config.qty_unit();
                let _ = eng.ledger.log_event(
                    "INFO",
                    "TP_FILL_RECONCILED",
                    &format!(
                        "Reconciled TP fill for lot #{} ({:.4} {} @ {:.3} -> Net CF {:+.4} USD)",
                        lot.lot_id, exec_qty, qty_unit, avg_exit, realized
                    ),
                );
            }
        } else if (ord_opt.is_none()
            || matches!(status_u.as_str(), "CANCELED" | "EXPIRED" | "REJECTED"))
            && eng
                .ledger
                .clear_tp_if_current(lot.lot_id, &lot.client_sell_id, &lot.sell_order_id)
                .map_err(|e| e.to_string())?
        {
            report.canceled_missing += 1;
            let _ = eng.ledger.log_event(
                "WARN",
                "TP_CLEARED_RECONCILED",
                &format!(
                    "Cleared missing TP {} -> lot #{} returned to HOLDING for re-post",
                    lot.client_sell_id, lot.lot_id
                ),
            );
        }
    }

    eng.clear_resolved_tp_errors();
    eng.clear_resolved_buy_errors();
    if report.recovered_fills > 0 && eng.telemetry.mark_price > 0.0 {
        let _ = eng.ledger.record_equity_snapshot(
            now_ms,
            eng.telemetry.mark_price,
            eng.config.effective_max_open_qty().to_f64().unwrap_or(0.20),
            eng.config.zone_low.to_f64().unwrap_or(1000.0),
            eng.config.zone_high.to_f64().unwrap_or(2000.0),
            0,
            true,
        );
    }

    Ok(report)
}

/// Submit compile-time `RiskGate`-approved Maker TP sells for all `HOLDING` lots.
pub async fn sync_holding_tps_with_venue<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    now_ms: i64,
) -> Result<usize, String> {
    let gate = engine
        .lock()
        .expect("engine mutex")
        .tp_dispatch_gate
        .clone();
    let _submission = gate.read().await;
    let planned = {
        let mut eng = engine.lock().expect("engine mutex");
        // Configured but paused bots still need protective exits on late BUY fills.
        if !eng.is_configured() || !eng.config.mode.sends_live_orders() {
            return Ok(0);
        }
        eng.plan_holding_tp_orders(now_ms)
    };
    if planned.is_empty() {
        return Ok(0);
    }

    let mut placed = 0usize;
    for (lot_id, approved) in planned {
        let cid = approved.order().client_order_id.clone();
        let tp_px = approved.order().price.to_f64().unwrap_or(0.0);
        let qty = approved.order().qty.to_f64().unwrap_or(0.0);
        {
            let mut eng = engine.lock().expect("engine mutex");
            if !eng.is_configured()
                || !eng.config.mode.sends_live_orders()
                || approved.order().symbol != eng.config.symbol
            {
                return Err("TP scope changed before submission".into());
            }
            if eng
                .tp_retry_after_ms
                .get(&lot_id)
                .is_some_and(|when| now_ms < *when)
            {
                continue;
            }
            if !owns_client_order_id(&eng.config.client_prefix, &cid)
                || !eng
                    .ledger
                    .get_lot(lot_id)
                    .map_err(|e| e.to_string())?
                    .is_some_and(|lot| {
                        owns_client_order_id(&eng.config.client_prefix, &lot.client_buy_id)
                    })
            {
                return Err(format!("TP owner mismatch for lot #{lot_id}"));
            }
            if !eng
                .ledger
                .get_lot(lot_id)
                .map_err(|e| e.to_string())?
                .is_some_and(|lot| lot.status == "HOLDING" && lot.client_sell_id.is_empty())
            {
                continue;
            }
            match eng.ledger.reserve_tp_submission(lot_id, &cid, tp_px, qty) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(e) => {
                    let msg = format!("TP reservation failed for lot #{lot_id}: {e}");
                    eng.tp_submit_errors.insert(lot_id, msg.clone());
                    return Err(msg);
                }
            }
        }
        let t0 = Instant::now();
        match venue.submit_order(approved).await {
            Ok(receipt) => {
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                let mut eng = engine.lock().expect("engine mutex");
                eng.record_order_send_ms(ms);
                if receipt.client_order_id != cid || receipt.order_id.trim().is_empty() {
                    let msg = format!("TP response identity mismatch for lot #{lot_id}");
                    eng.tp_submit_errors.insert(lot_id, msg.clone());
                    return Err(msg);
                }
                if let Err(e) = eng
                    .ledger
                    .confirm_tp_submission(lot_id, &cid, &receipt.order_id)
                {
                    let msg = format!("TP {cid} accepted; ledger confirmation failed: {e}");
                    eng.tp_submit_errors.insert(lot_id, msg.clone());
                    return Err(msg);
                }
                eng.clear_resolved_tp_errors();
                let _ = eng.ledger.append_audit_event(
                    eng.config.mode.as_str(),
                    "LIVE_TP_PLACED",
                    &cid,
                    &eng.config.symbol,
                    "SUBMITTED",
                    &format!("orderId={} send_ms={ms:.1}", receipt.order_id),
                    &format!(r#"{{"lot_id":{lot_id},"price":{tp_px}}}"#),
                );
                let _ = eng.ledger.log_event(
                    "INFO",
                    "TP_PLACED",
                    &format!(
                        "Lot #{lot_id} TP placed {cid} @ {tp_px:.2} (orderId={}, {ms:.1}ms)",
                        receipt.order_id
                    ),
                );
                placed += 1;
            }
            Err(err) => {
                warn!(lot_id, %cid, "Live TP submit failed: {err}");
                let is_post_only_reject = matches!(
                    err,
                    ExchangeError::Api {
                        code: Some(-5022),
                        ..
                    }
                );
                let mut eng = engine.lock().expect("engine mutex");
                if is_post_only_reject {
                    // -5022 guarantees the order was never recorded on the book; release reservation
                    // immediately so the next tick reprices TP above the updated best_bid.
                    eng.ledger
                        .clear_tp_if_current(lot_id, &cid, "")
                        .map_err(|e| e.to_string())?;
                    let _ = eng.ledger.log_event(
                        "INFO",
                        "TP_POST_ONLY_RETRY",
                        &format!(
                            "Lot #{lot_id} TP {cid} @ {tp_px:.2} crossed bid (-5022); cleared for immediate reprice"
                        ),
                    );
                } else {
                    // Keep the reserved ID until an exact signed lookup or an
                    // existing order resolves it. Do not cancel competing exits.
                    let repeated_reject = eng.tp_submit_errors.contains_key(&lot_id);
                    let reason = match &err {
                        ExchangeError::Api {
                            code: Some(code @ (-4118 | -2022)),
                            ..
                        } => {
                            // First transient -4118 (e.g. post-cancel settlement) retries right
                            // after signed reconciliation; repeated rejections back off 15s.
                            if repeated_reject {
                                eng.tp_retry_after_ms
                                    .insert(lot_id, now_ms.saturating_add(15_000));
                            }
                            format!("ReduceOnly {code}, awaiting signed reconciliation of position and SELL orders")
                        }
                        ExchangeError::Http(_) => {
                            "transport failure, TP status unknown".to_string()
                        }
                        _ => err.to_string(),
                    };
                    eng.tp_submit_errors
                        .insert(lot_id, format!("TP submit failed ({cid}): {reason}"));
                    eng.clear_resolved_tp_errors();
                    let _ = eng.ledger.log_event(
                        "WARN",
                        "TP_SUBMIT_ERR",
                        &format!("Lot #{lot_id} TP {cid}: {reason}"),
                    );
                }
            }
        }
    }
    Ok(placed)
}

/// Time-decay TP maintenance (e.g. B-529 `net_decay_1.5_0.30_36`): once per 8h UTC bucket,
/// cancel resting bot TPs whose decayed NET target is now > 2 ticks lower. Each released lot
/// returns to `HOLDING` and the next `sync_holding_tps_with_venue` re-posts it at the decayed
/// price. Lots from non-decay models (e.g. inherited B-206) are never touched.
pub async fn reprice_decayed_tps_with_venue<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    now_ms: i64,
) -> Result<usize, String> {
    let gate = engine
        .lock()
        .expect("engine mutex")
        .tp_dispatch_gate
        .clone();
    let _snapshot = gate.write().await;
    let (symbol, planned) = {
        let mut eng = engine.lock().expect("engine mutex");
        if !eng.is_configured()
            || !eng.config.mode.sends_live_orders()
            || !eng.telemetry.running
            || !eng.decay_reprice_due(now_ms)
        {
            return Ok(0);
        }
        (
            eng.config.symbol.clone(),
            eng.plan_decay_tp_reprices(now_ms),
        )
    };
    let mut released = 0usize;
    for (lot_id, cid) in planned {
        {
            let eng = engine.lock().expect("engine mutex");
            if !eng.telemetry.running {
                break;
            }
            if !owns_client_order_id(&eng.config.client_prefix, &cid) {
                return Err(format!("TP reprice owner mismatch for lot #{lot_id}"));
            }
            let lot = eng.ledger.get_lot(lot_id).map_err(|e| e.to_string())?;
            if !lot.is_some_and(|l| l.status == "OPEN_TP" && l.client_sell_id == cid) {
                continue;
            }
        }
        let t0 = Instant::now();
        match venue.cancel_owned_order(&symbol, &cid).await {
            Ok(receipt) => {
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                let mut eng = engine.lock().expect("engine mutex");
                eng.record_order_cancel_ms(ms);
                if receipt.executed_qty > Decimal::ZERO {
                    // Partial TP fill before cancel: let reconcile recover the fill before re-posting.
                    let _ = eng.ledger.log_event(
                        "WARN",
                        "TP_DECAY_PARTIAL",
                        &format!(
                            "Lot #{lot_id} TP {cid} partially filled ({}) before decay cancel; reconcile will resync",
                            receipt.executed_qty
                        ),
                    );
                    continue;
                }
                if receipt.client_order_id != cid
                    || receipt.executed_qty != Decimal::ZERO
                    || !matches!(receipt.status.as_str(), "CANCELED" | "EXPIRED")
                    || !eng
                        .ledger
                        .clear_tp_if_current(lot_id, &cid, &receipt.order_id)
                        .map_err(|e| e.to_string())?
                {
                    continue;
                }
                let _ = eng.ledger.log_event(
                    "INFO",
                    "TP_DECAY_REPRICE",
                    &format!("Lot #{lot_id} TP {cid} canceled for time-decay reprice ({ms:.1}ms)"),
                );
                released += 1;
            }
            Err(err) => {
                warn!(lot_id, %cid, "Decay TP cancel failed: {err}");
                let eng = engine.lock().expect("engine mutex");
                let _ = eng.ledger.log_event(
                    "WARN",
                    "TP_DECAY_CANCEL_ERR",
                    &format!("Lot #{lot_id} TP {cid} decay cancel failed: {err}"),
                );
            }
        }
    }
    Ok(released)
}

struct CanceledBuyContext<'a> {
    symbol: &'a str,
    lot_id: i64,
    client_order_id: &'a str,
    receipt: &'a OrderReceipt,
    reason: &'a str,
    cancel_ms: f64,
    now_ms: i64,
}

/// Transition a canceled `OPEN_BUY` lot safely: if the order partially filled before cancellation,
/// promote the filled quantity to `HOLDING` so a protective TP is immediately attached instead of
/// orphaning unhedged inventory in `CANCELED`.
async fn finalize_canceled_buy_lot<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    ctx: CanceledBuyContext<'_>,
) -> bool {
    let CanceledBuyContext {
        symbol,
        lot_id,
        client_order_id,
        receipt,
        reason,
        cancel_ms,
        now_ms,
    } = ctx;
    let exec_from_receipt = receipt.executed_qty.to_f64().unwrap_or(0.0);
    {
        let eng = engine.lock().expect("engine mutex");
        let Ok(Some(lot)) = eng.ledger.get_lot(lot_id) else {
            return true;
        };
        // Do not place a replacement after an ambiguous cancel or a late
        // terminal fill. A marked partial requires exact signed reconciliation.
        if lot.status != "OPEN_BUY"
            || lot.client_buy_id != client_order_id
            || (!lot.buy_order_id.is_empty() && lot.buy_order_id != receipt.order_id)
            || lot.filled_buy_qty > 0.0
            || !matches!(receipt.status.as_str(), "CANCELED" | "EXPIRED" | "FILLED")
            || (receipt.status == "FILLED" && exec_from_receipt <= 0.0)
        {
            return true;
        }
    }
    if exec_from_receipt > 1e-9 {
        let trades = venue
            .fetch_user_trades(symbol, 50)
            .await
            .unwrap_or_default();
        {
            let mut eng = engine.lock().expect("engine mutex");
            eng.record_order_cancel_ms(cancel_ms);
            let lot_opt = eng.ledger.get_lot(lot_id).ok().flatten();
            let oid = if !receipt.order_id.is_empty() && receipt.order_id != "0" {
                receipt.order_id.as_str()
            } else {
                lot_opt.as_ref().map_or("", |l| l.buy_order_id.as_str())
            };
            let (t_qty, t_px_qty, t_fee) =
                record_order_trades(&eng, &trades, oid, client_order_id, lot_id, "BUY");
            let total_fee = eng
                .ledger
                .sum_order_commission(oid, "BUY")
                .unwrap_or(t_fee)
                .max(t_fee);
            let final_qty = exec_from_receipt.max(t_qty);
            let fallback_px = receipt
                .price
                .to_f64()
                .filter(|p| *p > 0.0)
                .or_else(|| lot_opt.map(|l| l.target_buy_price))
                .unwrap_or(0.0);
            let avg_px = if t_qty > 1e-9 && t_px_qty > 0.0 {
                t_px_qty / t_qty
            } else {
                fallback_px
            };
            if eng
                .ledger
                .mark_buy_filled(lot_id, final_qty, avg_px, total_fee)
                .is_ok()
            {
                eng.unacked_buy_missing.remove(&lot_id);
                eng.buy_cancel_errors.remove(&lot_id);
                if eng
                    .buy_submit_error
                    .as_deref()
                    .is_some_and(|e| e.contains(client_order_id))
                {
                    eng.buy_submit_error = None;
                }
                eng.refresh_dynamic_tp();
                let qty_unit = eng.config.qty_unit();
                let _ = eng.ledger.log_event(
                    "WARN",
                    "BUY_PARTIAL_FILL_ON_CANCEL",
                    &format!(
                        "Lot #{lot_id} BUY {client_order_id} partially filled {:.4} {qty_unit} @ {:.3} before cancel ({reason}, {cancel_ms:.1}ms) -> HOLDING",
                        final_qty, avg_px
                    ),
                );
            }
        }
        let _ = sync_holding_tps_with_venue(engine, venue, now_ms).await;
        return true;
    }

    let mut eng = engine.lock().expect("engine mutex");
    eng.record_order_cancel_ms(cancel_ms);
    if eng.ledger.mark_buy_canceled(lot_id).is_ok() {
        eng.portfolio_book.release(symbol, client_order_id);
        eng.unacked_buy_missing.remove(&lot_id);
        eng.buy_cancel_errors.remove(&lot_id);
        if eng
            .buy_submit_error
            .as_deref()
            .is_some_and(|e| e.contains(client_order_id))
        {
            eng.buy_submit_error = None;
        }
    } else {
        eng.portfolio_book.invalidate();
        return true;
    }
    let _ = eng.ledger.log_event(
        "INFO",
        "BUY_CANCELED",
        &format!("Canceled BUY {client_order_id} ({reason}, {cancel_ms:.1}ms)"),
    );
    false
}

enum Cancel2011Outcome {
    FilledOrHolding,
    Canceled,
    AlreadySettled,
}

struct Cancel2011Context<'a> {
    symbol: &'a str,
    prefix: &'a str,
    lot_id: i64,
    client_order_id: &'a str,
    reason: &'a str,
    action_label: &'a str,
    now_ms: i64,
}

/// Resolve Binance `-2011 Unknown order sent` on live BUY cancel/replace by inspecting
/// exact signed exchange status instead of leaving a permanent red error banner.
async fn resolve_buy_cancel_2011<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    ctx: Cancel2011Context<'_>,
) -> Result<Cancel2011Outcome, String> {
    let Cancel2011Context {
        symbol,
        prefix,
        lot_id,
        client_order_id,
        reason,
        action_label,
        now_ms,
    } = ctx;

    let buy_order_id = {
        let mut eng = engine.lock().expect("engine mutex");
        match eng.ledger.get_lot(lot_id).map_err(|e| e.to_string())? {
            Some(lot) if lot.status == "OPEN_BUY" && lot.client_buy_id == client_order_id => {
                (!lot.buy_order_id.is_empty()).then_some(lot.buy_order_id)
            }
            _ => {
                eng.buy_cancel_errors.remove(&lot_id);
                if eng
                    .buy_submit_error
                    .as_deref()
                    .is_some_and(|e| e.contains(client_order_id))
                {
                    eng.buy_submit_error = None;
                }
                let _ = eng.ledger.log_event(
                    "INFO",
                    "BUY_CANCEL_2011_SETTLED",
                    &format!(
                        "Lot #{lot_id} BUY {client_order_id} already settled before cancel (-2011)"
                    ),
                );
                return Ok(Cancel2011Outcome::AlreadySettled);
            }
        }
    };

    match venue
        .fetch_order_by_client_id(symbol, client_order_id, buy_order_id.as_deref())
        .await
    {
        Ok(Some(ord))
            if scoped_order(&ord, symbol, prefix)
                && ord.side.eq_ignore_ascii_case("BUY")
                && matches!(ord.status.as_str(), "CANCELED" | "EXPIRED" | "FILLED") =>
        {
            let synth_receipt = OrderReceipt {
                order_id: ord.order_id.clone(),
                client_order_id: ord.client_order_id.clone(),
                status: ord.status.clone(),
                price: if ord.avg_price > Decimal::ZERO {
                    ord.avg_price
                } else {
                    ord.price
                },
                orig_qty: ord.orig_qty,
                executed_qty: ord.executed_qty,
            };
            let _ = finalize_canceled_buy_lot(
                engine,
                venue,
                CanceledBuyContext {
                    symbol,
                    lot_id,
                    client_order_id,
                    receipt: &synth_receipt,
                    reason: &format!("{reason}_2011"),
                    cancel_ms: 0.0,
                    now_ms,
                },
            )
            .await;
            let mut eng = engine.lock().expect("engine mutex");
            eng.buy_cancel_errors.remove(&lot_id);
            eng.clear_resolved_buy_errors();
            let _ = eng.ledger.log_event(
                "INFO",
                "BUY_CANCEL_2011_RECONCILED",
                &format!(
                    "Lot #{lot_id} BUY {client_order_id} returned -2011 on cancel; signed lookup confirmed status={} exec={}",
                    ord.status, ord.executed_qty
                ),
            );
            if ord.executed_qty > Decimal::ZERO {
                Ok(Cancel2011Outcome::FilledOrHolding)
            } else {
                Ok(Cancel2011Outcome::Canceled)
            }
        }
        Ok(Some(ord)) => {
            let mut eng = engine.lock().expect("engine mutex");
            if !matches!(
                eng.ledger.get_lot(lot_id).ok().flatten(),
                Some(lot) if lot.status == "OPEN_BUY"
            ) {
                eng.buy_cancel_errors.remove(&lot_id);
                return Ok(Cancel2011Outcome::AlreadySettled);
            }
            let msg = format!(
                "{action_label} ({client_order_id}): -2011 lookup returned status {}; awaiting reconcile",
                ord.status
            );
            eng.buy_cancel_errors.insert(lot_id, msg.clone());
            let _ = eng.ledger.log_event("WARN", "BUY_CANCEL_ERR", &msg);
            Err(msg)
        }
        Ok(None) => {
            let mut eng = engine.lock().expect("engine mutex");
            if !matches!(
                eng.ledger.get_lot(lot_id).ok().flatten(),
                Some(lot) if lot.status == "OPEN_BUY"
            ) {
                eng.buy_cancel_errors.remove(&lot_id);
                return Ok(Cancel2011Outcome::AlreadySettled);
            }
            let msg = format!(
                "{action_label} ({client_order_id}): order unknown (-2011), awaiting signed reconcile"
            );
            eng.buy_cancel_errors.insert(lot_id, msg.clone());
            let _ = eng.ledger.log_event("WARN", "BUY_CANCEL_ERR", &msg);
            Err(msg)
        }
        Err(lookup_err) => {
            let mut eng = engine.lock().expect("engine mutex");
            let msg = format!(
                "{action_label} ({client_order_id}): -2011 status lookup failed: {lookup_err}"
            );
            eng.buy_cancel_errors.insert(lot_id, msg.clone());
            let _ = eng.ledger.log_event("WARN", "BUY_CANCEL_ERR", &msg);
            Err(msg)
        }
    }
}

/// Execute one live Canary/Live decision cycle (TP sync + BUY place/cancel/replace) via `ExchangeVenue`.
pub async fn execute_live_buy_tick<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    bt: &BookTicker,
    now_ms: i64,
) -> Result<String, String> {
    let tick_start = Instant::now();
    let mode_sends_live = {
        let eng = engine.lock().expect("engine mutex");
        if !eng.is_configured() {
            return Ok("NOT_CONFIGURED".into());
        }
        eng.config.mode.sends_live_orders()
    };
    if !mode_sends_live {
        return Ok("NOT_LIVE_MODE".into());
    }

    match partial_buy::service(engine, venue).await {
        Ok(false) => (),
        result => {
            // Failure to confirm one partial must not starve unrelated exits.
            sync_holding_tps_with_venue(engine, venue, now_ms).await?;
            result?;
            return Ok("PARTIAL_BUY_RECOVERY".into());
        }
    }

    // Time-decay TP maintenance (8h cadence) first, so released lots are re-posted right below.
    let repriced = reprice_decayed_tps_with_venue(engine, venue, now_ms).await;

    // Always prioritize posting TP sells for any HOLDING lots first
    let protected = sync_holding_tps_with_venue(engine, venue, now_ms).await;

    let book = engine.lock().expect("engine mutex").portfolio_book.clone();
    let _entry = book.entry_gate.lock().await;
    // Don't approve using the old time if an account refresh or another slot was in flight.
    let clock = || now_ms.saturating_add(tick_start.elapsed().as_millis() as i64);
    let mid = (bt.bid + bt.ask) / Decimal::from(2);
    let (symbol, prefix, model_spec, action) = {
        let mut eng = engine.lock().expect("engine mutex");
        let act = eng.plan_live_buy_action(bt, mid, clock());
        // Continue to allow risk-reducing cancellation even if a TP is outstanding.
        if matches!(
            &act,
            LiveBuyAction::PlaceOrder(_) | LiveBuyAction::ReplaceOrder { .. }
        ) {
            let waiting = match crate::tp_guard::active(&eng) {
                Err(reason) => Some(reason),
                _ if protected.is_err() || repriced.is_err() => Some("TP_MAINTENANCE_FAILED"),
                Ok(lots)
                    if lots.iter().any(|lot| {
                        lot.status == "HOLDING"
                            || (lot.status == "OPEN_TP" && lot.sell_order_id.is_empty())
                    }) =>
                {
                    Some("TP_AWAITING_PROTECTION")
                }
                _ if clock() < eng.tp_check_retry_ms => Some("TP_WAIT_RECHECK"),
                _ => None,
            };
            if let Some(reason) = waiting {
                eng.telemetry.entry_gate_reason = reason.to_owned();
                return Ok(reason.into());
            }
        }
        (
            eng.config.symbol.clone(),
            eng.config.client_prefix.clone(),
            eng.active_ledger_model_spec().to_string(),
            act,
        )
    };

    match action {
        LiveBuyAction::NoOp(reason) => {
            if reason.starts_with("RESTING_BUY") {
                let mut eng = engine.lock().expect("engine mutex");
                if !eng.buy_cancel_errors.is_empty()
                    && eng.telemetry.ws_connected
                    && eng.last_account_ms > 0
                {
                    eng.buy_cancel_errors.clear();
                }
            }
            Ok(reason)
        }
        LiveBuyAction::CancelOrder {
            lot_id,
            client_order_id,
            reason,
        } => {
            if !owns_client_order_id(&prefix, &client_order_id) {
                return Err(format!("BUY cancel owner mismatch for lot #{lot_id}"));
            }
            let t0 = Instant::now();
            match venue.cancel_owned_order(&symbol, &client_order_id).await {
                Ok(receipt) => {
                    if receipt.client_order_id != client_order_id {
                        return Err(format!(
                            "Cancel response identity mismatch for lot #{lot_id}"
                        ));
                    }
                    let ms = t0.elapsed().as_secs_f64() * 1000.0;
                    let partial = finalize_canceled_buy_lot(
                        engine,
                        venue,
                        CanceledBuyContext {
                            symbol: &symbol,
                            lot_id,
                            client_order_id: &client_order_id,
                            receipt: &receipt,
                            reason: &reason,
                            cancel_ms: ms,
                            now_ms,
                        },
                    )
                    .await;
                    if partial {
                        Ok(format!("PARTIAL_FILLED_ON_CANCEL:{client_order_id}"))
                    } else {
                        Ok(format!("CANCELED:{client_order_id}"))
                    }
                }
                Err(ExchangeError::Api {
                    code: Some(-2011), ..
                }) => match resolve_buy_cancel_2011(
                    engine,
                    venue,
                    Cancel2011Context {
                        symbol: &symbol,
                        prefix: &prefix,
                        lot_id,
                        client_order_id: &client_order_id,
                        reason: &reason,
                        action_label: "Cancel failed",
                        now_ms,
                    },
                )
                .await?
                {
                    Cancel2011Outcome::FilledOrHolding => {
                        Ok(format!("FILLED_ON_CANCEL_2011:{client_order_id}"))
                    }
                    Cancel2011Outcome::Canceled => Ok(format!("CANCELED_2011:{client_order_id}")),
                    Cancel2011Outcome::AlreadySettled => {
                        Ok(format!("ALREADY_SETTLED_2011:{client_order_id}"))
                    }
                },
                Err(err) => {
                    let msg = format!("Cancel failed ({client_order_id}): {err}");
                    let mut eng = engine.lock().expect("engine mutex");
                    eng.buy_cancel_errors.insert(lot_id, msg.clone());
                    let _ = eng.ledger.log_event("WARN", "BUY_CANCEL_ERR", &msg);
                    Err(err.to_string())
                }
            }
        }
        LiveBuyAction::ReplaceOrder {
            cancel_lot_id,
            cancel_client_order_id,
            approved,
        } => {
            if !owns_client_order_id(&prefix, &cancel_client_order_id) {
                return Err(format!(
                    "BUY replace owner mismatch for lot #{cancel_lot_id}"
                ));
            }
            let t_c = Instant::now();
            match venue
                .cancel_owned_order(&symbol, &cancel_client_order_id)
                .await
            {
                Ok(receipt) => {
                    if receipt.client_order_id != cancel_client_order_id {
                        return Err(format!(
                            "Replace response identity mismatch for lot #{cancel_lot_id}"
                        ));
                    }
                    let c_ms = t_c.elapsed().as_secs_f64() * 1000.0;
                    let partial = finalize_canceled_buy_lot(
                        engine,
                        venue,
                        CanceledBuyContext {
                            symbol: &symbol,
                            lot_id: cancel_lot_id,
                            client_order_id: &cancel_client_order_id,
                            receipt: &receipt,
                            reason: "REPLACE",
                            cancel_ms: c_ms,
                            now_ms,
                        },
                    )
                    .await;
                    if partial {
                        // Re-evaluate spacing & exposure on next tick now that partial inventory is held.
                        return Ok(format!(
                            "PARTIAL_FILLED_ON_REPLACE:{cancel_client_order_id}"
                        ));
                    }
                }
                Err(ExchangeError::Api {
                    code: Some(-2011), ..
                }) => match resolve_buy_cancel_2011(
                    engine,
                    venue,
                    Cancel2011Context {
                        symbol: &symbol,
                        prefix: &prefix,
                        lot_id: cancel_lot_id,
                        client_order_id: &cancel_client_order_id,
                        reason: "REPLACE",
                        action_label: "Replace cancel failed",
                        now_ms,
                    },
                )
                .await?
                {
                    Cancel2011Outcome::FilledOrHolding => {
                        return Ok(format!("FILLED_ON_REPLACE_2011:{cancel_client_order_id}"));
                    }
                    Cancel2011Outcome::AlreadySettled => {
                        return Ok(format!(
                            "ALREADY_SETTLED_ON_REPLACE_2011:{cancel_client_order_id}"
                        ));
                    }
                    Cancel2011Outcome::Canceled => {}
                },
                Err(err) => {
                    let msg = format!("Replace cancel failed ({cancel_client_order_id}): {err}");
                    let mut eng = engine.lock().expect("engine mutex");
                    eng.buy_cancel_errors.insert(cancel_lot_id, msg.clone());
                    let _ = eng.ledger.log_event("WARN", "BUY_REPLACE_CANCEL_ERR", &msg);
                    return Err(err.to_string());
                }
            }
            submit_new_buy_intent(engine, venue, *approved, &model_spec, bt, clock()).await
        }
        LiveBuyAction::PlaceOrder(approved) => {
            submit_new_buy_intent(engine, venue, *approved, &model_spec, bt, clock()).await
        }
    }
}

async fn submit_new_buy_intent<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    approved: risk_gate::ApprovedOrder,
    model_spec: &str,
    bt: &BookTicker,
    now_ms: i64,
) -> Result<String, String> {
    let cid = approved.order().client_order_id.clone();
    let px = approved.order().price.to_f64().unwrap_or(0.0);
    let qty = approved.order().qty.to_f64().unwrap_or(0.0);

    // Recheck after await (e.g. replace cancel). A concurrent stop/model
    // change cannot turn a stale approval into an entry for a different model.
    let gate = engine
        .lock()
        .expect("engine mutex")
        .tp_dispatch_gate
        .clone();
    let waiting = Instant::now();
    let _intent = gate.read().await;
    // Only a new BUY intent performs this signed read. Quotes, passive orders and
    // protective sells do not incur a per-tick request. Re-read the ledger after
    // the await, before the write-ahead reservation, while holding the engine.
    let symbol = engine.lock().expect("engine mutex").config.symbol.clone();
    let verified_orders = venue.fetch_owned_open_orders(&symbol).await;
    let now_ms = now_ms.saturating_add(waiting.elapsed().as_millis() as i64);
    let lot_id = {
        let mut eng = engine.lock().expect("engine mutex");
        if !eng.telemetry.running
            || eng.active_ledger_model_spec() != model_spec
            || !owns_client_order_id(&eng.config.client_prefix, &cid)
            || eng.telemetry.kill_switch != risk_gate::KillSwitchState::Normal
            || eng.telemetry.signal_value != 1
            || now_ms.saturating_sub(bt.event_time_ms) > eng.config.max_feed_stale_ms
        {
            return Ok("ENTRY_STATE_CHANGED".into());
        }
        let mark = ((bt.bid + bt.ask) / Decimal::from(2))
            .to_f64()
            .unwrap_or(0.0);
        let usd = eng.notional_usd(qty, px.max(mark).max(eng.telemetry.mark_price));
        if let Some(reason) = eng.entry_block(now_ms, None, usd) {
            return Ok(reason);
        }
        let coverage = verified_orders
            .as_ref()
            .map_err(|_| "TP_EXCHANGE_UNAVAILABLE")
            .and_then(|orders| {
                let lots = crate::tp_guard::active(&eng)?;
                crate::tp_guard::verify(
                    &eng.config.symbol,
                    &eng.config.client_prefix,
                    &lots,
                    orders,
                )
            });
        if let Err(reason) = coverage {
            eng.telemetry.entry_gate_reason = reason.to_owned();
            eng.tp_check_retry_ms = now_ms.saturating_add(2_000);
            return Ok(reason.to_owned());
        }
        let id = eng
            .ledger
            .create_open_buy(&cid, "", px, qty, model_spec)
            .map_err(|e| format!("write-ahead create_open_buy failed: {e}"))?;
        eng.portfolio_book.reserve(&eng.config.symbol, &cid, usd);
        id
    };

    let t0 = Instant::now();
    match venue.submit_order(approved).await {
        Ok(receipt) => {
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            let mut eng = engine.lock().expect("engine mutex");
            eng.record_order_send_ms(ms);
            if receipt.client_order_id != cid {
                let msg = format!("BUY response identity mismatch for lot #{lot_id}");
                eng.buy_submit_error = Some(msg.clone());
                return Err(msg);
            }
            let _ = eng.ledger.update_buy_order_id(lot_id, &receipt.order_id);
            if receipt.status == "PARTIALLY_FILLED" {
                partial_buy::observe(&mut eng, &cid, &receipt.order_id, receipt.executed_qty)?;
            }
            eng.buy_submit_error = None;
            eng.clear_resolved_buy_errors();
            let _ = eng.ledger.append_audit_event(
                eng.config.mode.as_str(),
                "LIVE_BUY_PLACED",
                &cid,
                &eng.config.symbol,
                "SUBMITTED",
                &format!("orderId={} send_ms={ms:.1}", receipt.order_id),
                &format!(r#"{{"lot_id":{lot_id},"price":{px},"qty":{qty}}}"#),
            );
            let qty_unit = eng.config.qty_unit();
            let _ = eng.ledger.log_event(
                "INFO",
                "BUY_PLACED",
                &format!(
                    "Lot #{lot_id} BUY placed {cid} ({qty:.4} {qty_unit} @ {px:.3}, orderId={}, {ms:.1}ms)",
                    receipt.order_id
                ),
            );
            info!(lot_id, %cid, order_id = %receipt.order_id, send_ms = ms, "Live BUY order placed");
            Ok(format!("PLACED:{cid}"))
        }
        Err(err) => {
            let mut eng = engine.lock().expect("engine mutex");
            // Network errors, 5xx, timeouts and unknown execution status
            // retain the WAL intent until a signed lookup or user stream resolves it.
            let definite = matches!(&err, ExchangeError::Api { status:400..=499, code:Some(code), .. }
                if !matches!(*code,-1000|-1001|-1006|-1007|-1008|-4111));
            if !definite {
                eng.buy_submit_error = Some(format!(
                    "BUY status unknown ({cid}), reconcile before retry"
                ));
                let _ = eng.ledger.append_audit_event(
                    eng.config.mode.as_str(),
                    "LIVE_BUY_UNKNOWN",
                    &cid,
                    &eng.config.symbol,
                    "UNKNOWN",
                    "await signed order status",
                    "{}",
                );
                return Err(format!("BUY status unknown ({cid})"));
            }
            let canceled = eng.ledger.mark_buy_canceled(lot_id);
            if canceled.is_ok() {
                eng.portfolio_book.release(&eng.config.symbol, &cid);
            }
            let _ = eng.ledger.append_audit_event(
                eng.config.mode.as_str(),
                "LIVE_BUY_REJECTED",
                &cid,
                &eng.config.symbol,
                "EXCHANGE_REJECTED",
                &err.to_string(),
                &format!(r#"{{"lot_id":{lot_id},"price":{px},"qty":{qty}}}"#),
            );
            if matches!(
                err,
                ExchangeError::Api {
                    code: Some(-5022),
                    ..
                }
            ) {
                // A maker-only entry was declined. The next strategy tick already reevaluates it.
                let recorded = canceled.and_then(|()| eng.ledger.log_event(
                    "INFO", "BUY_POST_ONLY_REJECTED",
                    &format!("Lot #{lot_id} BUY {cid} @ {px} would take liquidity (-5022); not filled"),
                ));
                if let Err(db_err) = recorded {
                    eng.telemetry.last_error =
                        format!("Failed to record post-only rejection ({cid}): {db_err}");
                    return Err(eng.telemetry.last_error.clone());
                }
                return Ok(format!("POST_ONLY_REJECTED:{cid}"));
            }
            eng.buy_submit_error = Some(format!("BUY submit failed ({cid}): {err}"));
            Err(err.to_string())
        }
    }
}

/// Process a real-time Binance User Data Stream event and immediately post Maker TP on BUY fills.
pub async fn handle_live_user_ws_event<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    ev: UserWsEvent,
    now_ms: i64,
) -> Result<(), String> {
    match ev {
        UserWsEvent::Connected => {
            let mut eng = engine.lock().expect("engine mutex");
            eng.telemetry.user_ws_connected = true;
            let _ = eng.ledger.log_event(
                "INFO",
                "USER_WS_CONNECTED",
                "Binance User Data Stream connected",
            );
            Ok(())
        }
        UserWsEvent::Disconnected { reason } => {
            let mut eng = engine.lock().expect("engine mutex");
            eng.telemetry.user_ws_connected = false;
            eng.reset_feed_window();
            let _ = eng.ledger.log_event(
                "WARN",
                "USER_WS_DISCONNECTED",
                &format!("User Data Stream disconnected: {reason}"),
            );
            Ok(())
        }
        UserWsEvent::ListenKeyExpired => {
            let mut eng = engine.lock().expect("engine mutex");
            eng.telemetry.user_ws_connected = false;
            eng.reset_feed_window();
            let _ = eng.ledger.log_event(
                "WARN",
                "LISTEN_KEY_EXPIRED",
                "User Data Stream listenKey expired; rotating",
            );
            Ok(())
        }
        UserWsEvent::OrderTradeUpdate(upd) => {
            if upd.side.eq_ignore_ascii_case("BUY") && upd.order_status == "PARTIALLY_FILLED" {
                let advanced = {
                    let mut eng = engine.lock().expect("engine mutex");
                    if !upd.symbol.eq_ignore_ascii_case(&eng.config.symbol) {
                        return Ok(());
                    }
                    let _ = eng.on_user_trade_update(&upd, now_ms);
                    partial_buy::observe(
                        &mut eng,
                        &upd.client_order_id,
                        &upd.order_id,
                        upd.cumulative_filled_qty,
                    )?
                };
                if advanced && partial_buy::service(engine, venue).await? {
                    sync_holding_tps_with_venue(engine, venue, now_ms).await?;
                }
                return Ok(());
            }
            let should_sync_tp = {
                let mut eng = engine.lock().expect("engine mutex");
                if !eng.is_configured()
                    || !upd.symbol.eq_ignore_ascii_case(&eng.config.symbol)
                    || !owns_client_order_id(&eng.config.client_prefix, &upd.client_order_id)
                {
                    return Ok(());
                }
                if upd.side.eq_ignore_ascii_case("BUY") {
                    if let Some(current) = eng
                        .ledger
                        .find_lot_by_client_buy_id(&upd.client_order_id)
                        .map_err(|e| e.to_string())?
                    {
                        if current.status == "OPEN_BUY"
                            && current.filled_buy_qty > 0.0
                            && (upd.order_id != current.buy_order_id
                                || upd.avg_price <= Decimal::ZERO
                                || !upd.cumulative_filled_qty.to_f64().is_some_and(|q| {
                                    q >= current.filled_buy_qty
                                        && q <= current.target_qty + 1e-9
                                        && (upd.order_status != "FILLED"
                                            || (q - current.target_qty).abs() < 1e-9)
                                }))
                        {
                            return Ok(());
                        }
                    }
                }
                let _ = eng.on_user_trade_update(&upd, now_ms);
                eng.clear_resolved_tp_errors();
                eng.clear_resolved_buy_errors();
                eng.config.mode.sends_live_orders()
                    && upd.side.eq_ignore_ascii_case("BUY")
                    && matches!(upd.order_status.as_str(), "FILLED" | "CANCELED" | "EXPIRED")
                    && upd.cumulative_filled_qty > Decimal::ZERO
            };
            if should_sync_tp {
                let _ = sync_holding_tps_with_venue(engine, venue, now_ms).await;
            }
            Ok(())
        }
    }
}

/// Cancel ONLY bot-owned resting `BUY` (`!reduce_only`) orders on manual stop (`MANAGED_ONLY`).
/// NEVER cancels any `SELL` / TP orders. Any partial BUY fill encountered on cancel is promoted to
/// `HOLDING` and immediately protected with a TP sell via `sync_holding_tps_with_venue`.
pub async fn cancel_open_buys_on_stop_with_venue<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
    now_ms: i64,
) -> StopCancelReport {
    let mut report = StopCancelReport::default();
    let append_err = |rep: &mut StopCancelReport, msg: String| match &mut rep.error {
        Some(existing) => {
            existing.push_str("; ");
            existing.push_str(&msg);
        }
        None => rep.error = Some(msg),
    };

    let (symbol, prefix, model_spec, book) = {
        let eng = engine.lock().expect("engine mutex");
        if !eng.is_configured() || !eng.config.mode.sends_live_orders() {
            return report;
        }
        (
            eng.config.symbol.clone(),
            eng.config.client_prefix.clone(),
            eng.config.signal_spec.clone(),
            eng.portfolio_book.clone(),
        )
    };

    // Serialize against any in-flight live BUY submit/replace cycle.
    let entry_guard = book.entry_gate.lock().await;
    if engine.lock().expect("engine mutex").telemetry.running {
        return report;
    }

    let mut venue_buys: BTreeMap<String, ExchangeOrder> = BTreeMap::new();
    match venue.fetch_owned_open_orders(&symbol).await {
        Ok(orders) => {
            for ord in orders {
                if scoped_order(&ord, &symbol, &prefix)
                    && ord.side.eq_ignore_ascii_case("BUY")
                    && !ord.reduce_only
                {
                    venue_buys.insert(ord.client_order_id.clone(), ord);
                }
            }
        }
        Err(err) => {
            warn!(%symbol, %prefix, "Stop BUY fetch_owned_open_orders failed: {err}");
            append_err(
                &mut report,
                format!("fetch_owned_open_orders failed: {err}"),
            );
        }
    }

    let local_buys = {
        let eng = engine.lock().expect("engine mutex");
        eng.ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap_or_default()
            .into_iter()
            .filter(|lot| owns_client_order_id(&prefix, &lot.client_buy_id))
            .collect::<Vec<_>>()
    };

    // Union of local OPEN_BUY lots and venue-resting owned BUY orders (BUY only, never SELL/TP).
    let mut targets: BTreeMap<String, (Option<ledger_store::LotRecord>, Option<ExchangeOrder>)> =
        BTreeMap::new();
    for lot in local_buys {
        targets.insert(lot.client_buy_id.clone(), (Some(lot), None));
    }
    for (cid, ord) in venue_buys {
        targets
            .entry(cid)
            .and_modify(|(_, ex)| *ex = Some(ord.clone()))
            .or_insert((None, Some(ord)));
    }

    let mut need_tp_sync = false;
    for (cid, (lot_opt, ex_opt)) in targets {
        if engine.lock().expect("engine mutex").telemetry.running {
            break;
        }
        if !owns_client_order_id(&prefix, &cid) {
            continue;
        }
        // If already marked as a partial BUY in local ledger, settle via exact signed confirmation.
        if let Some(ref lot) = lot_opt {
            if lot.filled_buy_qty > 0.0 {
                match partial_buy::settle_partial_on_stop(engine, venue, lot.lot_id).await {
                    Ok(true) => {
                        report.partial_filled_buys += 1;
                        need_tp_sync = true;
                    }
                    Ok(false) => {
                        report.failed_buys += 1;
                        append_err(
                            &mut report,
                            format!(
                                "Partial BUY {cid} awaiting terminal confirmation; check exchange"
                            ),
                        );
                    }
                    Err(err) => {
                        report.failed_buys += 1;
                        append_err(
                            &mut report,
                            format!("Partial BUY settle failed ({cid}): {err}"),
                        );
                    }
                }
                continue;
            }
        }

        let t0 = Instant::now();
        match venue.cancel_owned_order(&symbol, &cid).await {
            Ok(receipt) => {
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                if receipt.client_order_id != cid {
                    report.failed_buys += 1;
                    append_err(
                        &mut report,
                        format!("Cancel response identity mismatch for BUY {cid}"),
                    );
                    continue;
                }
                let mut resolved_lot_id = lot_opt.as_ref().map(|l| l.lot_id);
                if resolved_lot_id.is_none() && receipt.executed_qty > Decimal::ZERO {
                    let eng = engine.lock().expect("engine mutex");
                    let px = receipt
                        .price
                        .to_f64()
                        .filter(|p| *p > 0.0)
                        .or_else(|| ex_opt.as_ref().and_then(|o| o.price.to_f64()))
                        .unwrap_or(0.0);
                    let qty = receipt
                        .orig_qty
                        .to_f64()
                        .filter(|q| *q > 0.0)
                        .or_else(|| receipt.executed_qty.to_f64())
                        .unwrap_or(0.0);
                    let owner_spec = eng.entry_model_spec(&cid, &model_spec);
                    resolved_lot_id = eng
                        .ledger
                        .adopt_orphan_buy_lot(&cid, &receipt.order_id, px, qty, owner_spec)
                        .ok()
                        .flatten()
                        .or_else(|| {
                            eng.ledger
                                .find_lot_by_client_buy_id(&cid)
                                .ok()
                                .flatten()
                                .map(|l| l.lot_id)
                        });
                }
                if let Some(lot_id) = resolved_lot_id {
                    let partial = finalize_canceled_buy_lot(
                        engine,
                        venue,
                        CanceledBuyContext {
                            symbol: &symbol,
                            lot_id,
                            client_order_id: &cid,
                            receipt: &receipt,
                            reason: "MANUAL_STOP",
                            cancel_ms: ms,
                            now_ms,
                        },
                    )
                    .await;
                    if receipt.executed_qty > Decimal::ZERO {
                        report.partial_filled_buys += 1;
                        need_tp_sync = true;
                    } else if !partial {
                        report.canceled_buys += 1;
                    } else {
                        let status = engine
                            .lock()
                            .expect("engine mutex")
                            .ledger
                            .get_lot(lot_id)
                            .ok()
                            .flatten()
                            .map(|l| l.status)
                            .unwrap_or_default();
                        if matches!(status.as_str(), "HOLDING" | "OPEN_TP") {
                            report.partial_filled_buys += 1;
                            need_tp_sync = true;
                        } else if status == "CANCELED" {
                            report.canceled_buys += 1;
                        } else {
                            report.failed_buys += 1;
                            append_err(
                                &mut report,
                                format!("BUY {cid} cancel returned status {}", receipt.status),
                            );
                        }
                    }
                } else {
                    let mut eng = engine.lock().expect("engine mutex");
                    eng.record_order_cancel_ms(ms);
                    eng.portfolio_book.release(&symbol, &cid);
                    let _ = eng.ledger.log_event(
                        "INFO",
                        "BUY_CANCELED",
                        &format!("Canceled orphan BUY {cid} (MANUAL_STOP, {ms:.1}ms)"),
                    );
                    report.canceled_buys += 1;
                }
            }
            Err(ExchangeError::Api {
                code: Some(-2011), ..
            }) => {
                // -2011 Unknown order sent: already filled/canceled or never rested; inspect signed status.
                let oid_owned = lot_opt
                    .as_ref()
                    .map(|l| l.buy_order_id.as_str())
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        ex_opt
                            .as_ref()
                            .map(|o| o.order_id.as_str())
                            .filter(|s| !s.is_empty())
                    })
                    .map(ToString::to_string);
                match venue
                    .fetch_order_by_client_id(&symbol, &cid, oid_owned.as_deref())
                    .await
                {
                    Ok(Some(ord))
                        if scoped_order(&ord, &symbol, &prefix)
                            && ord.side.eq_ignore_ascii_case("BUY")
                            && matches!(ord.status.as_str(), "CANCELED" | "EXPIRED" | "FILLED") =>
                    {
                        let synth_receipt = OrderReceipt {
                            order_id: ord.order_id.clone(),
                            client_order_id: ord.client_order_id.clone(),
                            status: ord.status.clone(),
                            price: if ord.avg_price > Decimal::ZERO {
                                ord.avg_price
                            } else {
                                ord.price
                            },
                            orig_qty: ord.orig_qty,
                            executed_qty: ord.executed_qty,
                        };
                        if let Some(lot) = lot_opt {
                            let partial = finalize_canceled_buy_lot(
                                engine,
                                venue,
                                CanceledBuyContext {
                                    symbol: &symbol,
                                    lot_id: lot.lot_id,
                                    client_order_id: &cid,
                                    receipt: &synth_receipt,
                                    reason: "MANUAL_STOP",
                                    cancel_ms: 0.0,
                                    now_ms,
                                },
                            )
                            .await;
                            if ord.executed_qty > Decimal::ZERO {
                                report.partial_filled_buys += 1;
                                need_tp_sync = true;
                            } else if !partial {
                                report.canceled_buys += 1;
                            }
                        } else if ord.executed_qty == Decimal::ZERO {
                            report.canceled_buys += 1;
                        }
                    }
                    Ok(None) => {
                        report.failed_buys += 1;
                        append_err(
                            &mut report,
                            format!("BUY {cid} not found on exchange (-2011); awaiting reconcile"),
                        );
                    }
                    Ok(Some(ord)) => {
                        report.failed_buys += 1;
                        append_err(
                            &mut report,
                            format!("BUY {cid} unexpected status {} after -2011", ord.status),
                        );
                    }
                    Err(err) => {
                        report.failed_buys += 1;
                        append_err(
                            &mut report,
                            format!("BUY {cid} status lookup failed after -2011: {err}"),
                        );
                    }
                }
            }
            Err(err) => {
                warn!(%symbol, %cid, "Stop BUY cancel failed: {err}");
                report.failed_buys += 1;
                append_err(&mut report, format!("BUY cancel failed ({cid}): {err}"));
                let eng = engine.lock().expect("engine mutex");
                let _ = eng.ledger.log_event(
                    "WARN",
                    "BUY_STOP_CANCEL_ERR",
                    &format!("Stop cancel failed for BUY {cid}: {err}"),
                );
            }
        }
    }

    drop(entry_guard);

    if need_tp_sync {
        if let Err(err) = sync_holding_tps_with_venue(engine, venue, now_ms).await {
            append_err(
                &mut report,
                format!("TP sync after stop partial failed: {err}"),
            );
        }
    }

    if report.canceled_buys > 0 || report.partial_filled_buys > 0 || report.failed_buys > 0 {
        let eng = engine.lock().expect("engine mutex");
        let _ = eng.ledger.log_event(
            if report.failed_buys > 0 {
                "WARN"
            } else {
                "INFO"
            },
            "STOP_CANCEL_BUYS",
            &format!(
                "Manual stop BUY cleanup: canceled={} partial_filled={} failed={} (TPs untouched)",
                report.canceled_buys, report.partial_filled_buys, report.failed_buys
            ),
        );
    }

    report
}

/// Cancel ONLY bot-owned orders matching `client_prefix` one-by-one (NEVER bulk `cancelAll`).
pub async fn cancel_all_owned_with_venue<V: ExchangeVenue>(
    engine: &Mutex<Z1RuntimeEngine>,
    venue: &V,
) -> Result<usize, String> {
    let (symbol, prefix) = {
        let eng = engine.lock().expect("engine mutex");
        if !eng.is_configured() {
            return Err("Cannot cancel orders for an unconfigured bot".into());
        }
        (eng.config.symbol.clone(), eng.config.client_prefix.clone())
    };
    let owned = venue
        .fetch_owned_open_orders(&symbol)
        .await
        .map_err(|e| format!("fetch_owned_open_orders failed: {e}"))?;
    let mut canceled = 0usize;
    for ord in owned {
        if !scoped_order(&ord, &symbol, &prefix) {
            continue;
        }
        let t0 = Instant::now();
        if let Ok(receipt) = venue
            .cancel_owned_order(&symbol, &ord.client_order_id)
            .await
        {
            if receipt.client_order_id != ord.client_order_id || receipt.order_id != ord.order_id {
                return Err("Cancellation returned a different order identity".into());
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            if ord.side.eq_ignore_ascii_case("BUY") {
                let lot_id_opt = {
                    let eng = engine.lock().expect("engine mutex");
                    eng.ledger
                        .find_lot_by_client_buy_id(&ord.client_order_id)
                        .ok()
                        .flatten()
                        .map(|l| l.lot_id)
                };
                if let Some(lot_id) = lot_id_opt {
                    let now_ms = chrono::Utc::now().timestamp_millis();
                    let _ = finalize_canceled_buy_lot(
                        engine,
                        venue,
                        CanceledBuyContext {
                            symbol: &symbol,
                            lot_id,
                            client_order_id: &ord.client_order_id,
                            receipt: &receipt,
                            reason: "CANCEL_ALL_OWNED",
                            cancel_ms: ms,
                            now_ms,
                        },
                    )
                    .await;
                } else {
                    let mut eng = engine.lock().expect("engine mutex");
                    eng.record_order_cancel_ms(ms);
                }
            } else {
                let mut eng = engine.lock().expect("engine mutex");
                eng.record_order_cancel_ms(ms);
                // The next signed reconcile must see any partially executed TP by ID.
                if receipt.executed_qty == Decimal::ZERO
                    && ord.executed_qty == Decimal::ZERO
                    && matches!(receipt.status.as_str(), "CANCELED" | "EXPIRED")
                    && receipt.client_order_id == ord.client_order_id
                    && receipt.order_id == ord.order_id
                {
                    if let Ok(Some(lot)) =
                        eng.ledger.find_lot_by_client_sell_id(&ord.client_order_id)
                    {
                        eng.ledger
                            .clear_tp_if_current(lot.lot_id, &ord.client_order_id, &ord.order_id)
                            .map_err(|e| e.to_string())?;
                    }
                }
            }
            canceled += 1;
        }
    }
    let eng = engine.lock().expect("engine mutex");
    let _ = eng.ledger.log_event(
        "WARN",
        "CANCEL_ALL_OWNED",
        &format!("Canceled {canceled} bot-owned orders (prefix={prefix}, MANAGED_ONLY)"),
    );
    Ok(canceled)
}
