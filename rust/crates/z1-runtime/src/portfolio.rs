//! One shared signed account snapshot and reservation book for all engine slots.
//! A venue position and its local lots overlap. Merge by symbol and match pending
//! orders by (symbol, client id), including unacknowledged write-ahead intents.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use exchange_binance::{ExchangeError, PortfolioRiskSnapshot};
use ledger_store::{LedgerStore, LotStatus};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;

pub const SNAPSHOT_TTL_MS: i64 = 12_000;
type OrderKey = (String, String);

#[derive(Clone)]
struct EthLedger {
    ledger: Arc<LedgerStore>,
    zone_low: Decimal,
}

impl std::fmt::Debug for EthLedger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EthLedger")
            .field("prefix", &self.ledger.bot_prefix())
            .field("zone_low", &self.zone_low)
            .finish()
    }
}

#[derive(Debug, Default)]
struct LocalExposure {
    symbol: String,
    held: f64,
    orders: BTreeMap<String, f64>,
}

#[derive(Debug, Default)]
struct BookInner {
    snapshot: Option<PortfolioRiskSnapshot>,
    snapshot_error: Option<&'static str>,
    observed_ms: i64,
    slots: BTreeMap<String, LocalExposure>,
    // Keep a BUY counted even if a fill races the next account snapshot and
    // manual inventory already exceeds this bot's local position.
    reserved: BTreeMap<OrderKey, f64>,
}

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct RiskView {
    pub gross: f64,
    pub equity: f64,
    pub mmr: Decimal,
    pub fresh: bool,
    pub snapshot_error: Option<&'static str>,
}

#[derive(Debug, Default)]
pub struct PortfolioExposureBook {
    inner: Mutex<BookInner>,
    eth_ledgers: Mutex<BTreeMap<String, EthLedger>>,
    /// Serializes signed snapshots and all live BUY plan -> cancel -> reserve -> submit paths.
    /// Protective SELLs never wait for this lock.
    pub(crate) entry_gate: tokio::sync::Mutex<()>,
}

impl PortfolioExposureBook {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The stable slot id also makes a zone change an update, never a second allocation.
    pub(crate) fn register_eth_ledger(
        &self,
        slot: &str,
        ledger: Arc<LedgerStore>,
        zone_low: Decimal,
    ) {
        self.eth_ledgers
            .lock()
            .expect("ETH ledger registry")
            .insert(slot.to_owned(), EthLedger { ledger, zone_low });
    }

    /// Called under the account entry gate. Read durable commitments, including a BUY
    /// just submitted by a peer that has not yet received another market tick. Do not
    /// lock any other engine or hold the registry lock while performing SQLite reads.
    /// The caller handles its own pending replacement. Venue gross is checked separately.
    pub(crate) fn other_eth_risk(&self, slot: &str) -> Result<(Decimal, Decimal), String> {
        let peers: Vec<_> = {
            let entries = self
                .eth_ledgers
                .lock()
                .map_err(|_| "ETH registry unavailable")?;
            let mut owners = std::collections::BTreeSet::new();
            let mut peers = Vec::with_capacity(entries.len().saturating_sub(1));
            for (id, entry) in entries.iter() {
                if entry.ledger.is_coinm() || !owners.insert(entry.ledger.bot_prefix()) {
                    return Err("Invalid or duplicate ETH ledger owner".into());
                }
                if id != slot {
                    peers.push(entry.clone());
                }
            }
            peers
        };
        let mut committed = Decimal::ZERO;
        let mut loss = Decimal::ZERO;
        for EthLedger { ledger, zone_low } in peers {
            if zone_low <= Decimal::ZERO {
                return Err("Invalid ETH risk zone".into());
            }
            let lots = ledger
                .list_lots(Some(&[
                    LotStatus::OpenBuy,
                    LotStatus::OpenTp,
                    LotStatus::Holding,
                ]))
                .map_err(|_| "ETH ledger unavailable")?;
            for lot in lots {
                let (price, bought, sold) = match lot.status.as_str() {
                    // The whole order is committed even if the exchange reports a partial fill.
                    "OPEN_BUY" => (lot.target_buy_price, lot.target_qty, 0.0),
                    "HOLDING" | "OPEN_TP" if lot.filled_sell_qty >= 0.0 => {
                        (lot.avg_entry_price, lot.filled_buy_qty, lot.filled_sell_qty)
                    }
                    _ => return Err("Invalid ETH lot state".into()),
                };
                let positive = |v| Decimal::from_f64(v).filter(|d| *d > Decimal::ZERO);
                let price = positive(price).ok_or("Invalid ETH lot price")?;
                // Subtract after conversion to avoid floating-point dust at the exact cap.
                let qty = positive(bought).ok_or("Invalid ETH lot quantity")?
                    - Decimal::from_f64(sold).ok_or("Invalid ETH exit quantity")?;
                if qty <= Decimal::ZERO {
                    return Err("Invalid remaining ETH quantity".into());
                }
                committed = committed.checked_add(qty).ok_or("ETH quantity overflow")?;
                loss = price
                    .checked_mul(qty)
                    .and_then(|value| loss.checked_add(value))
                    .ok_or("ETH buying budget overflow")?;
            }
        }
        Ok((committed, loss))
    }

    pub fn record_snapshot(&self, risk: PortfolioRiskSnapshot, now_ms: i64) {
        let mut b = self.inner.lock().expect("portfolio book");
        b.snapshot_error = None;
        if risk.equity_usd <= Decimal::ZERO
            || risk.uni_mmr <= Decimal::ZERO
            || risk
                .positions_usd
                .values()
                .chain(risk.orders_usd.values())
                .any(|v| *v < Decimal::ZERO)
            || now_ms <= 0
        {
            b.snapshot = None;
            b.snapshot_error = Some("Invalid equity, uniMMR or exposure");
            return;
        }
        b.observed_ms = now_ms;
        b.snapshot = Some(risk);
        b.reserved.clear();
    }

    pub(crate) fn invalidate(&self) {
        self.clear_snapshot(None);
    }

    pub(crate) fn record_fetch_failure(&self, error: Option<&ExchangeError>) {
        // Only static labels reach the dashboard. Never forward a signed URL,
        // raw response, exchange credentials or other untrusted error text.
        let label = match error {
            None => "Portfolio Margin request timed out",
            Some(ExchangeError::InvalidConfig(msg)) => match msg.as_str() {
                "portfolio risk: unsupported margin exposure (crossMarginBorrowed)" => {
                    "Cross Margin loan"
                }
                "portfolio risk: unsupported margin exposure (crossMarginInterest)" => {
                    "Cross Margin interest"
                }
                "portfolio risk: unsupported margin exposure (crossMarginLocked)" => {
                    "Cross Margin locked funds"
                }
                "portfolio risk: account status is not NORMAL" => {
                    "Portfolio Margin account restricted"
                }
                "portfolio risk: missing negativeBalance"
                | "portfolio risk: invalid negativeBalance" => "Missing or invalid negativeBalance",
                other
                    if other.contains(" unavailable (HTTP ") || other.ends_with(" unavailable") =>
                {
                    "Portfolio Margin endpoint unavailable"
                }
                _ => "Incomplete Portfolio Margin data",
            },
            _ => "Portfolio Margin request failed",
        };
        self.clear_snapshot(Some(label));
    }

    fn clear_snapshot(&self, reason: Option<&'static str>) {
        let mut b = self.inner.lock().expect("portfolio book");
        b.snapshot = None;
        b.snapshot_error = reason;
    }

    pub(crate) fn publish(
        &self,
        slot: &str,
        symbol: &str,
        held: f64,
        orders: BTreeMap<String, f64>,
    ) {
        let mut b = self.inner.lock().expect("portfolio book");
        if !held.is_finite() || held < 0.0 || orders.values().any(|v| !v.is_finite() || *v <= 0.0) {
            b.snapshot = None;
            return;
        }
        b.slots.insert(
            slot.to_string(),
            LocalExposure {
                symbol: symbol.into(),
                held,
                orders,
            },
        );
    }

    pub(crate) fn reserve(&self, symbol: &str, cid: &str, usd: f64) {
        let mut b = self.inner.lock().expect("portfolio book");
        b.reserved.insert((symbol.into(), cid.into()), usd);
    }

    /// Only on confirmed zero-fill cancellation or definite rejection.
    pub(crate) fn release(&self, symbol: &str, cid: &str) {
        let mut b = self.inner.lock().expect("portfolio book");
        let key = (symbol.into(), cid.into());
        b.reserved.remove(&key);
        if let Some(risk) = b.snapshot.as_mut() {
            risk.orders_usd.remove(&key);
        }
        for slot in b.slots.values_mut().filter(|s| s.symbol == symbol) {
            slot.orders.remove(cid);
        }
    }

    /// Exclude a replaced order only from a hypothetical calculation. Never publish
    /// the freed capacity before the exchange actually confirms cancellation.
    pub(crate) fn view(&self, now_ms: i64, replacing: Option<(&str, &str)>) -> RiskView {
        let b = self.inner.lock().expect("portfolio book");
        let mut held = BTreeMap::new();
        let mut pending = b.reserved.clone();
        for slot in b.slots.values() {
            *held.entry(slot.symbol.as_str()).or_insert(0.0_f64) += slot.held;
            for (cid, usd) in &slot.orders {
                let entry = pending
                    .entry((slot.symbol.clone(), cid.clone()))
                    .or_default();
                *entry = entry.max(*usd);
            }
        }
        let mut v = RiskView {
            snapshot_error: b.snapshot_error,
            ..RiskView::default()
        };
        if let Some(risk) = &b.snapshot {
            v.fresh = (0..=SNAPSHOT_TTL_MS).contains(&now_ms.saturating_sub(b.observed_ms));
            v.equity = risk.equity_usd.to_f64().unwrap_or(0.0);
            v.mmr = risk.uni_mmr;
            for (sym, qty) in &risk.positions_usd {
                let entry = held.entry(sym.as_str()).or_default();
                *entry = entry.max(qty.to_f64().unwrap_or(f64::INFINITY));
            }
            for (key, qty) in &risk.orders_usd {
                let entry = pending.entry(key.clone()).or_default();
                *entry = entry.max(qty.to_f64().unwrap_or(f64::INFINITY));
            }
        }
        v.gross = held.values().sum::<f64>()
            + pending
                .iter()
                .filter(|((sym, cid), _)| Some((sym.as_str(), cid.as_str())) != replacing)
                .map(|(_, usd)| *usd)
                .sum::<f64>();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eth_peers_count_net_inventory_and_pending_buys_once_at_each_bots_zone() {
        let dir = tempfile::tempdir().unwrap();
        let book = PortfolioExposureBook::new();
        let primary = Arc::new(LedgerStore::open(dir.path().join("one.db"), "Z1B218").unwrap());
        let peer = Arc::new(LedgerStore::open(dir.path().join("two.db"), "Z1E002").unwrap());
        book.register_eth_ledger("eth_z1", primary.clone(), Decimal::from(1000));
        book.register_eth_ledger("eth_02", peer.clone(), Decimal::from(1200));
        primary
            .create_open_buy("Z1B218_B280_E1_BUY", "1", 1400.0, 0.01, "B280")
            .unwrap();
        let lot = peer
            .create_open_buy("Z1E002_B280_E1_BUY", "2", 1500.0, 0.05, "B280")
            .unwrap();
        peer.mark_buy_filled(lot, 0.05, 1500.0, 0.0).unwrap();
        peer.attach_tp_order(lot, "Z1E002_B280_X1600_TP1", "3", 1600.0)
            .unwrap();
        let pending = peer
            .create_open_buy("Z1E002_B280_E2_BUY", "4", 1400.0, 0.02, "B280")
            .unwrap();
        // 1x Buying Budget (Notional Cost):
        // peer holds 0.05 @ 1500 ($75) + pending 0.02 @ 1400 ($28) = $103
        // primary holds pending 0.01 @ 1400 = $14
        assert_eq!(
            book.other_eth_risk("eth_z1").unwrap(),
            (Decimal::new(7, 2), Decimal::from(103))
        );
        assert_eq!(
            book.other_eth_risk("eth_02").unwrap(),
            (Decimal::new(1, 2), Decimal::from(14))
        );
        peer.mark_tp_filled(lot, 0.02, 1600.0, 0.0).unwrap();
        peer.mark_buy_canceled(pending).unwrap();
        book.register_eth_ledger("eth_02", peer.clone(), Decimal::from(1300));
        // Remaining 0.03 @ 1500 = $45 (independent of zone_low!)
        assert_eq!(
            book.other_eth_risk("eth_z1").unwrap(),
            (Decimal::new(3, 2), Decimal::from(45))
        );
        book.register_eth_ledger("eth_02", peer, Decimal::ZERO);
        assert!(book.other_eth_risk("eth_z1").is_err());
    }

    #[test]
    fn failed_refresh_blocks_entries_and_only_exposes_a_safe_reason_until_recovery() {
        let book = PortfolioExposureBook::new();
        let snapshot = PortfolioRiskSnapshot {
            equity_usd: Decimal::from(1252),
            uni_mmr: Decimal::from(4),
            ..Default::default()
        };
        book.record_snapshot(snapshot.clone(), 1);
        book.record_fetch_failure(Some(&ExchangeError::InvalidConfig(
            "portfolio risk: unsupported margin exposure (crossMarginBorrowed)".into(),
        )));
        let view = book.view(2, None);
        assert!(!view.fresh);
        assert_eq!(view.snapshot_error, Some("Cross Margin loan"));
        book.record_fetch_failure(Some(&ExchangeError::InvalidConfig("private data".into())));
        assert_eq!(
            book.view(3, None).snapshot_error,
            Some("Incomplete Portfolio Margin data")
        );
        book.record_fetch_failure(Some(&ExchangeError::InvalidConfig(
            "portfolio risk: /papi/v1/cm/algo/openAlgoOrders unavailable (HTTP 405, code Some(-4084))"
                .into(),
        )));
        assert_eq!(
            book.view(3, None).snapshot_error,
            Some("Portfolio Margin endpoint unavailable")
        );
        book.record_fetch_failure(None);
        assert!(!book.view(4, None).fresh);
        book.record_snapshot(snapshot, 5);
        let view = book.view(5, None);
        assert!(view.fresh);
        assert_eq!(view.snapshot_error, None);
    }

    #[test]
    fn account_and_ledger_overlap_without_omitting_other_symbols_or_manual_orders() {
        let book = PortfolioExposureBook::new();
        book.record_snapshot(
            PortfolioRiskSnapshot {
                equity_usd: Decimal::from(100),
                uni_mmr: Decimal::from(4),
                positions_usd: [
                    (String::from("ETHUSDC"), Decimal::from(300)),
                    ("SOLUSD_PERP".into(), Decimal::from(40)),
                ]
                .into(),
                orders_usd: [
                    (("ETHUSDC".into(), "owned".into()), Decimal::from(30)),
                    (("ETHUSDC".into(), "manual".into()), Decimal::from(100)),
                ]
                .into(),
            },
            100,
        );
        book.publish("eth", "ETHUSDC", 100.0, [("owned".into(), 30.0)].into());
        assert_eq!(book.view(100, None).gross, 470.0);
        assert_eq!(book.view(100, Some(("ETHUSDC", "owned"))).gross, 440.0);
        assert_eq!(book.view(100, None).gross, 470.0);
        book.release("ETHUSDC", "owned");
        book.reserve("ETHUSDC", "new", 50.0);
        book.publish("eth", "ETHUSDC", 150.0, BTreeMap::new());
        assert_eq!(book.view(101, None).gross, 490.0);
        assert!(!book.view(99, None).fresh);
        assert!(!book.view(101 + SNAPSHOT_TTL_MS, None).fresh);
        book.invalidate();
        assert!(!book.view(103, None).fresh);
    }
}
