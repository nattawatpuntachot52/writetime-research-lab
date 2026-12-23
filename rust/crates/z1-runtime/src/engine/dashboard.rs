//! Read-only projections. Never reserve a client ID, move a limit or authorize an order.
use super::*;
use rust_decimal::prelude::FromPrimitive;
use serde_json::{json, Value};

impl Z1RuntimeEngine {
    fn quote_age(&self, now: i64) -> Option<i64> {
        let ts = self.telemetry.last_tick_ms;
        let ex_now = self.exchange_now_ms(now);
        (ts > 0 && ts <= ex_now.saturating_add(FUTURE_QUOTE_SKEW_MS))
            .then(|| ex_now.saturating_sub(ts).max(0))
    }

    pub(crate) fn price_fresh(&self, now: i64) -> bool {
        self.telemetry.ws_connected
            && !self.telemetry.awaiting_quote
            && self
                .quote_age(now)
                .is_some_and(|age| age <= self.config.max_feed_stale_ms)
    }

    pub(crate) fn feed_status(&self, now: i64) -> Value {
        let t = &self.telemetry;
        json!({
            "as_of_ms":now, "last_event_ms":t.last_tick_ms, "age_ms":self.quote_age(now),
            "clock_offset_ms":self.clock_offset_ms.load(Ordering::Relaxed),
            "timeout_ms":self.config.max_feed_stale_ms, "fresh":self.price_fresh(now),
            "connected":t.ws_connected, "awaiting_quote":t.awaiting_quote,
            "disconnects":t.quote_disconnects, "recovery_ms":FEED_RECOVERY_MS,
            "recovering":self.feed_recovery.is_some()
        })
    }

    pub(crate) fn o12_dashboard(&self, now: i64, account_fresh: bool) -> Value {
        let cap = self.config.max_portfolio_loss_usd;
        let shared = self.config.is_eth_bot();
        let mut data = json!({
            "available":false,"mode":"buying_budget_1x","cap_usd":cap.to_f64(),"shared_eth":shared,
            "zone_low":self.config.zone_low.to_f64(),"unit":self.config.qty_unit(),
            "account_fresh":account_fresh,"projection":null
        });
        let Ok(active) = self.ledger.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ])) else {
            return data;
        };
        let mut own_qty = Decimal::ZERO;
        let mut pending = false;
        for lot in &active {
            let (entry, qty) = if lot.status == "OPEN_BUY" {
                pending = true;
                (lot.target_buy_price, lot.target_qty)
            } else {
                (
                    lot.avg_entry_price,
                    lot.filled_buy_qty - lot.filled_sell_qty,
                )
            };
            if !entry.is_finite()
                || entry <= 0.
                || !qty.is_finite()
                || qty <= 0.
                || lot.filled_sell_qty < 0.
            {
                return data;
            }
            let Some(q) = Decimal::from_f64(qty) else {
                return data;
            };
            own_qty += q.round_dp(6);
        }
        if cap <= Decimal::ZERO || self.config.zone_low <= Decimal::ZERO {
            return data;
        }
        let own = self.compute_portfolio_worst_case_loss_usd(&active, None);
        let peer = if shared {
            let Ok((_, risk)) = self.portfolio_book.other_eth_risk(&self.exposure_key) else {
                return data;
            };
            risk
        } else {
            Decimal::ZERO
        };
        let used = own + peer;
        let left = (cap - used).max(Decimal::ZERO);
        let sleeve_cap = self.config.sleeve_o12_loss_cap_usd;
        let sleeve_left = sleeve_cap.map(|sc| (sc - own).max(Decimal::ZERO));
        let sleeve_over = sleeve_cap.map(|sc| (own - sc).max(Decimal::ZERO));
        let effective_left = sleeve_left.map_or(left, |sl| left.min(sl));
        data["available"] = json!(true);
        data["used_usd"] = json!(used.to_f64());
        data["own_usd"] = json!(own.to_f64());
        data["others_usd"] = json!(peer.to_f64());
        data["remaining_usd"] = json!(left.to_f64());
        data["over_usd"] = json!((used - cap).max(Decimal::ZERO).to_f64());
        data["sleeve_cap_usd"] = json!(sleeve_cap.and_then(|d| d.to_f64()));
        data["sleeve_remaining_usd"] = json!(sleeve_left.and_then(|d| d.to_f64()));
        data["sleeve_over_usd"] = json!(sleeve_over.and_then(|d| d.to_f64()));
        data["effective_remaining_usd"] = json!(effective_left.to_f64());
        data["pending_buy"] = json!(pending);
        // Preview an additional order only. Replacement releases its own reservation
        // during dispatch, so a resting buy cannot be previewed as a second entry.
        if !self.price_fresh(now)
            || !account_fresh
            || pending
            || !self.telemetry.running
            || self.config.drain_only
        {
            return data;
        }
        let Some(px) = Decimal::from_f64(self.telemetry.next_target_buy_price) else {
            return data;
        };
        let Some(qty) = Decimal::from_f64(self.telemetry.next_order_qty) else {
            return data;
        };
        if px < self.config.zone_low || px > self.config.zone_high || qty <= Decimal::ZERO {
            return data;
        }
        let per_unit = self.compute_lot_worst_case_loss_usd(px, Decimal::ONE);
        if per_unit <= Decimal::ZERO {
            return data;
        }
        let room = (self.config.effective_max_open_qty() - own_qty).max(Decimal::ZERO);
        let Some(maximum) = effective_left.checked_div(per_unit) else {
            return data;
        };
        let Ok(mut capacity) = round_down(maximum.min(room), self.filters.step_size) else {
            return data;
        };
        let unit_notional = self.filters.product_type.contract_size_usd().unwrap_or(px);
        if capacity < self.filters.min_qty || capacity * unit_notional < self.filters.min_notional {
            capacity = Decimal::ZERO;
        }
        let next = self.compute_lot_worst_case_loss_usd(px, qty);
        data["projection"] = json!({
            "price":px.to_f64(),"qty":qty.to_f64(),"additional_qty":capacity.to_f64(),
            "next_risk_usd":next.to_f64(),"projected_usd":(used+next).to_f64(),
            "fits_o12":next<=effective_left
        });
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(dir: &tempfile::TempDir, sol: bool) -> Z1RuntimeEngine {
        let cfg = if sol {
            RuntimeConfig::sol_b428_coinm_default()
        } else {
            RuntimeConfig {
                max_open_qty: Decimal::ONE,
                ..Default::default()
            }
        };
        let store = LedgerStore::open_with_options(
            dir.path().join("test.db"),
            &cfg.client_prefix,
            sol.then_some(10.0),
            750.,
        )
        .unwrap();
        let step = if sol {
            Decimal::ONE
        } else {
            Decimal::new(1, 3)
        };
        let filters = SymbolFilters {
            symbol: cfg.symbol.clone(),
            tick_size: Decimal::new(1, 2),
            step_size: step,
            min_qty: step,
            min_notional: Decimal::from(if sol { 10 } else { 20 }),
            pct_up: Decimal::new(105, 2),
            pct_down: Decimal::new(95, 2),
            quote_asset: "USD".into(),
            product_type: cfg.product_type,
        };
        let mut eng = Z1RuntimeEngine::new(cfg, filters, Arc::new(store)).unwrap();
        eng.telemetry.running = true;
        eng.telemetry.ws_connected = true;
        eng.telemetry.last_tick_ms = 100_000;
        eng.telemetry.next_target_buy_price = if sol { 56. } else { 1378.34 };
        eng.telemetry.next_order_qty = if sol { 1. } else { 0.033 };
        eng
    }

    #[test]
    fn stale_even_when_socket_connected_and_delayed_quote_does_not_revive() {
        let dir = tempfile::tempdir().unwrap();
        let mut e = engine(&dir, false);
        assert_eq!(e.feed_status(105_000)["fresh"], true);
        assert_eq!(e.feed_status(105_001)["fresh"], false);
        assert!(e.o12_dashboard(105_001, true)["projection"].is_null());
        assert!(e.o12_dashboard(100_200, false)["projection"].is_null());
        for ts in [0, 99_900, 120_000] {
            e.on_book_ticker(
                &BookTicker {
                    symbol: "ETHUSDC".into(),
                    bid: Decimal::from(1400),
                    ask: Decimal::from(1401),
                    event_time_ms: ts,
                },
                106_000,
            );
            assert_eq!(e.telemetry.last_tick_ms, 100_000);
            assert_eq!(e.telemetry.kill_switch, KillSwitchState::SoftKillCarry);
        }
        e.telemetry.awaiting_quote = true;
        assert!(!e.price_fresh(100_100));
    }

    #[test]
    fn synced_clock_offset_keeps_quotes_fresh_under_5s_windows_skew() {
        let dir = tempfile::tempdir().unwrap();
        let mut e = engine(&dir, false);
        // Simulate Windows local clock 5 seconds BEHIND Binance server time (+5000ms offset).
        e.clock_offset_ms.store(5_000, Ordering::Relaxed);
        e.telemetry.last_tick_ms = 0;
        let local_now = 200_000;
        let binance_event_ms = 204_950; // 50ms old in Binance time, 4.95s "in future" vs raw local clock
        let _ = e.on_book_ticker(
            &BookTicker {
                symbol: "ETHUSDC".into(),
                bid: Decimal::from(1400),
                ask: Decimal::from(1401),
                event_time_ms: binance_event_ms,
            },
            local_now,
        );
        assert_eq!(e.telemetry.last_tick_ms, binance_event_ms);
        assert_eq!(e.telemetry.kill_switch, KillSwitchState::Normal);
        assert!(e.price_fresh(local_now));
        assert_eq!(e.feed_status(local_now)["age_ms"], json!(50));
        assert_eq!(e.feed_status(local_now)["clock_offset_ms"], json!(5_000));
        assert!(!e.check_watchdog(local_now + 4_900));
        // Real staleness (> 5000ms past exchange event) still trips SoftKillCarry cleanly.
        assert!(e.check_watchdog(local_now + 5_000));
        assert_eq!(e.telemetry.kill_switch, KillSwitchState::SoftKillCarry);
    }

    #[test]
    fn shared_budget_reserves_peer_orders_and_rounds_down_without_mutating_policy() {
        let dir = tempfile::tempdir().unwrap();
        let mut e = engine(&dir, false);
        e.config.max_portfolio_loss_usd = Decimal::from(750);
        let peer = Arc::new(LedgerStore::open(dir.path().join("peer.db"), "Z1E002").unwrap());
        e.portfolio_book
            .register_eth_ledger("eth_02", peer.clone(), Decimal::from(1000));
        // Peer pending BUY: 0.499 ETH @ $1,500 = $748.50 notional
        let id = peer
            .create_open_buy("Z1E002_B529_E1_BUY", "2", 1500., 0.499, "B529")
            .unwrap();
        // Own pending BUY: 0.001 ETH @ $1,425.15 = $1.42515 notional -> remaining $0.07485
        let l = e
            .ledger
            .create_open_buy("Z1B218_B206_E2_BUY", "3", 1425.15, 0.001, "B206")
            .unwrap();
        let pending = e.o12_dashboard(100_000, true);
        assert!(pending["projection"].is_null());
        assert_eq!(pending["mode"], json!("buying_budget_1x"));
        assert_eq!(pending["remaining_usd"], json!(0.07485));
        e.ledger.mark_buy_filled(l, 0.001, 1425.15, 0.).unwrap();
        let full = e.o12_dashboard(100_000, true);
        assert_eq!(full["others_usd"], json!(748.5));
        assert_eq!(full["projection"]["additional_qty"], json!(0.0));
        assert_eq!(full["projection"]["fits_o12"], false);
        // Used $749.92515 + next (0.033 * 1378.34 = $45.48522) = $795.41037
        assert_eq!(full["projection"]["projected_usd"], json!(795.41037));
        peer.mark_buy_canceled(id).unwrap();
        // Remaining $748.57485 / $1,378.34 = 0.543 ETH (floored to 0.001)
        assert_eq!(
            e.o12_dashboard(100_001, true)["projection"]["additional_qty"],
            json!(0.543)
        );
        e.portfolio_book
            .register_eth_ledger("eth_02", peer, Decimal::ZERO);
        assert_eq!(e.o12_dashboard(100_001, true)["available"], false);
        assert_eq!(e.config.max_portfolio_loss_usd, Decimal::from(750));
    }

    #[test]
    fn inverse_sol_budget_counts_contracts_and_clamps_overrun() {
        let dir = tempfile::tempdir().unwrap();
        let e = engine(&dir, true);
        assert_eq!(e.feed_status(120_000)["fresh"], true);
        assert_eq!(e.feed_status(120_001)["fresh"], false);
        // 5 CTS * $10/CT = $50 notional cost against $600 SOL buying budget
        let id = e
            .ledger
            .create_open_buy("Z1B428_B428_E1_BUY", "1", 56., 5., "B428")
            .unwrap();
        e.ledger.mark_buy_filled(id, 5., 56., 0.).unwrap();
        let b = e.o12_dashboard(100_000, true);
        assert_eq!(b["cap_usd"], json!(600.0));
        assert_eq!(b["used_usd"], json!(50.0));
        assert_eq!(b["remaining_usd"], json!(550.0));
        // Room by max_open_qty (30 - 5 = 25 CTS) < budget room (55 CTS) -> 25 CTS
        assert_eq!(b["projection"]["additional_qty"], json!(25.0));
        assert_eq!(b["projection"]["next_risk_usd"], json!(10.0));
        // Add 56 pending CTS -> total 61 CTS * $10 = $610 -> $10 overrun above $600 cap
        e.ledger
            .create_open_buy("Z1B428_B428_E2_BUY", "2", 56., 56., "B428")
            .unwrap();
        let b = e.o12_dashboard(100_000, true);
        assert_eq!(b["over_usd"], json!(10.0));
        assert_eq!(b["remaining_usd"], json!(0.0));
    }
}
