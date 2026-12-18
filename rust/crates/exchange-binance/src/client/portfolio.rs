//! Read-only, unfiltered PAPI risk view. This does not change the managed-only
//! order ownership checks used by reconciliation and cancellation.
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use chrono::Utc;
use reqwest::Method;
use rust_decimal::Decimal;
use serde_json::Value;

use super::{
    parse_symbol_filters_from_exchange_info, AccountType, BinanceClient, BinanceEndpoints,
    ExchangeError, ExchangeResult, MarketKind, PortfolioRiskSnapshot,
};

// Binance Portfolio Margin changelog (2026-11-28) announced CM conditional -> algo
// migration for 2026-12-16, but production still returns HTTP 405 code -4084
// ("Method is not allowed currently. Upcoming soon.") on the new route as of 2026-12-18.
// Probe the new algo route, fall back ONLY on explicit route-not-enabled (404 / 405 -4084),
// cache that choice briefly to avoid extra PAPI IP weight, and immediately cut over once
// Binance disables the legacy route. Any other error fails closed.
const CM_CONDITIONAL_LEGACY_PATH: &str = "/papi/v1/cm/conditional/openOrders";
const CM_ALGO_OPEN_PATH: &str = "/papi/v1/cm/algo/openAlgoOrders";
const CM_LEGACY_FALLBACK_TTL_MS: i64 = 10 * 60 * 1_000;

fn is_route_not_enabled(err: &ExchangeError) -> bool {
    matches!(
        err,
        ExchangeError::Api { status: 404, .. }
            | ExchangeError::Api {
                status: 405,
                code: Some(-4084) | None,
                ..
            }
    )
}

impl BinanceClient {
    fn format_risk_get_error(path: &'static str, err: ExchangeError) -> ExchangeError {
        match err {
            // Do not put signed URLs or response bodies in runtime telemetry.
            ExchangeError::Api { status, code, .. } => {
                invalid(format!("{path} unavailable (HTTP {status}, code {code:?})"))
            }
            _ => invalid(format!("{path} unavailable")),
        }
    }

    async fn risk_get(&self, path: &'static str) -> ExchangeResult<Value> {
        self.signed_request(Method::GET, path, vec![])
            .await
            .map_err(|e| Self::format_risk_get_error(path, e))
    }

    async fn fetch_cm_conditional_open_orders(&self) -> ExchangeResult<Value> {
        let now_ms = Utc::now().timestamp_millis();
        let use_legacy_first = self.cm_conditional_legacy_until_ms.load(Ordering::Relaxed) > now_ms;
        let (primary, fallback) = if use_legacy_first {
            (CM_CONDITIONAL_LEGACY_PATH, CM_ALGO_OPEN_PATH)
        } else {
            (CM_ALGO_OPEN_PATH, CM_CONDITIONAL_LEGACY_PATH)
        };
        match self.signed_request(Method::GET, primary, vec![]).await {
            Ok(val) => Ok(val),
            Err(err) if is_route_not_enabled(&err) => {
                match self.signed_request(Method::GET, fallback, vec![]).await {
                    Ok(val) => {
                        let next_until = if fallback == CM_CONDITIONAL_LEGACY_PATH {
                            now_ms.saturating_add(CM_LEGACY_FALLBACK_TTL_MS)
                        } else {
                            0
                        };
                        self.cm_conditional_legacy_until_ms
                            .store(next_until, Ordering::Relaxed);
                        Ok(val)
                    }
                    Err(fb_err) => Err(Self::format_risk_get_error(fallback, fb_err)),
                }
            }
            Err(err) => Err(Self::format_risk_get_error(primary, err)),
        }
    }

    /// One refresh per account, not per symbol or decision tick. Each all-symbols
    /// open-order endpoint alone costs 40 PAPI IP weight.
    pub(super) async fn fetch_pm_risk_snapshot(&self) -> ExchangeResult<PortfolioRiskSnapshot> {
        if !self.account_type.is_portfolio_margin() {
            return Err(invalid(
                "unified account equity and uniMMR require Portfolio Margin",
            ));
        }
        // Read upstream orders before their possible downstream positions. If an
        // order fills during this interval the overlap overcounts conservatively.
        let (um_algo, cm_algo) = tokio::try_join!(
            self.risk_get("/papi/v1/um/algo/openAlgoOrders"),
            self.fetch_cm_conditional_open_orders(),
        )?;
        let (um_orders, cm_orders) = tokio::try_join!(
            self.risk_get("/papi/v1/um/openOrders"),
            self.risk_get("/papi/v1/cm/openOrders"),
        )?;
        let (um_positions, cm_positions, balance, account) = tokio::try_join!(
            self.risk_get("/papi/v1/um/positionRisk"),
            self.risk_get("/papi/v1/cm/positionRisk"),
            self.risk_get("/papi/v1/balance"),
            self.risk_get("/papi/v1/account"),
        )?;
        let mut snapshot = account_snapshot(&account, &balance)?;
        let um = MarketRows::new(&um_positions, &um_orders, &um_algo)?;
        um.accumulate(&mut snapshot, None)?;
        let cm = MarketRows::new(&cm_positions, &cm_orders, &cm_algo)?;
        let requires_sizes = !cm.orders.is_empty()
            || !cm.conditional.is_empty()
            || cm
                .positions
                .iter()
                .any(|p| !matches!(number(p, "positionAmt"), Ok(n) if n.is_zero()));
        if requires_sizes {
            // Use the public COIN-M exchangeInfo endpoint even from the primary
            // USDⓈ-M slot. Preserve any custom public host (e.g. a local fixture).
            let mut public = Self::new_public(AccountType::PortfolioMarginCoinM, "metadata")?;
            if self.endpoints.market_rest_base
                != BinanceEndpoints::for_account_type(self.account_type).market_rest_base
            {
                public
                    .endpoints
                    .market_rest_base
                    .clone_from(&self.endpoints.market_rest_base);
            }
            let info = public.get_public_json("/dapi/v1/exchangeInfo", &[]).await?;
            cm.accumulate(&mut snapshot, Some(&info))?;
        }
        if snapshot.gross_usd() == Decimal::MAX {
            return Err(invalid("gross notional overflow"));
        }
        Ok(snapshot)
    }
}

fn invalid(detail: impl std::fmt::Display) -> ExchangeError {
    ExchangeError::InvalidConfig(format!("portfolio risk: {detail}"))
}

fn rows(value: &Value) -> ExchangeResult<&[Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| invalid("expected an array"))
}

fn text<'a>(row: &'a Value, key: &str) -> ExchangeResult<&'a str> {
    row[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| invalid(format!("missing {key}")))
}

// The permissive dashboard parser defaults broken numbers to zero. This path
// must not confuse an unparseable exposure with a flat account.
fn number(row: &Value, key: &str) -> ExchangeResult<Decimal> {
    let raw = match &row[key] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return Err(invalid(format!("missing {key}"))),
    };
    Decimal::from_str_exact(&raw).map_err(|_| invalid(format!("invalid {key}")))
}

fn positive(row: &Value, key: &str) -> ExchangeResult<Decimal> {
    let n = number(row, key)?;
    if n <= Decimal::ZERO {
        return Err(invalid(format!("non-positive {key}")));
    }
    Ok(n)
}

fn account_snapshot(account: &Value, balance: &Value) -> ExchangeResult<PortfolioRiskSnapshot> {
    if text(account, "accountStatus")? != "NORMAL" {
        return Err(invalid("account status is not NORMAL"));
    }
    let balances = rows(balance)?;
    if balances.is_empty() {
        return Err(invalid("missing margin balances"));
    }
    for asset in balances {
        // A PM settlement asset may have a deficit even when unified equity is
        // positive. Binance already includes futures wallet balances in equity.
        // Validate the amount, but do not deduct it again or count it as a trade.
        // https://www.binance.com/en/support/faq/detail/4868b2f1aa6c4d08af973328462bb0bd
        number(asset, "negativeBalance")?;
        // Cross-margin loans and locked collateral remain outside our futures
        // gross exposure model, so fail closed if any asset has such exposure.
        for key in [
            "crossMarginBorrowed",
            "crossMarginInterest",
            "crossMarginLocked",
        ] {
            if number(asset, key)? != Decimal::ZERO {
                return Err(invalid(format!("unsupported margin exposure ({key})")));
            }
        }
    }
    Ok(PortfolioRiskSnapshot {
        equity_usd: positive(account, "accountEquity")?.min(positive(account, "actualEquity")?),
        uni_mmr: positive(account, "uniMMR")?,
        ..PortfolioRiskSnapshot::default()
    })
}

struct MarketRows<'a> {
    positions: &'a [Value],
    orders: &'a [Value],
    conditional: &'a [Value],
}

impl<'a> MarketRows<'a> {
    fn new(
        positions: &'a Value,
        orders: &'a Value,
        conditional: &'a Value,
    ) -> ExchangeResult<Self> {
        Ok(Self {
            positions: rows(positions)?,
            orders: rows(orders)?,
            conditional: rows(conditional)?,
        })
    }

    fn accumulate(
        &self,
        snapshot: &mut PortfolioRiskSnapshot,
        coin_info: Option<&Value>,
    ) -> ExchangeResult<()> {
        let mut marks = BTreeMap::<String, Decimal>::new();
        for p in self.positions {
            let qty = number(p, "positionAmt")?.abs();
            let symbol = text(p, "symbol")?.to_ascii_uppercase();
            if coin_info.is_none() {
                let mark = number(p, "markPrice")?;
                if mark > Decimal::ZERO {
                    let best = marks.entry(symbol.clone()).or_default();
                    *best = (*best).max(mark);
                }
            }
            if qty > Decimal::ZERO {
                let unit = match coin_info {
                    Some(info) => contract_size(info, &symbol)?,
                    None => {
                        require_usd_quote(&symbol)?;
                        positive(p, "markPrice")?
                    }
                };
                add(snapshot.positions_usd.entry(symbol).or_default(), qty, unit)?;
            }
        }
        for (orders, conditional) in [(self.orders, false), (self.conditional, true)] {
            for order in orders {
                let reduce = order["reduceOnly"]
                    .as_bool()
                    .ok_or_else(|| invalid("missing reduceOnly"))?;
                if reduce || order["closePosition"].as_bool() == Some(true) {
                    continue;
                }
                let symbol = text(order, "symbol")?.to_ascii_uppercase();
                let (id, qty) = if conditional {
                    if order.get("clientAlgoId").is_some() {
                        (text(order, "clientAlgoId")?, positive(order, "quantity")?)
                    } else {
                        (
                            text(order, "newClientStrategyId")?,
                            positive(order, "origQty")?,
                        )
                    }
                } else {
                    let orig = positive(order, "origQty")?;
                    let executed = number(order, "executedQty")?;
                    if executed < Decimal::ZERO || executed > orig {
                        return Err(invalid("invalid executedQty"));
                    }
                    (text(order, "clientOrderId")?, orig - executed)
                };
                if qty.is_zero() {
                    continue;
                }
                let unit = match coin_info {
                    Some(info) => contract_size(info, &symbol)?,
                    None => {
                        require_usd_quote(&symbol)?;
                        // No finite estimate for unpriced opening stops or market orders.
                        let limit = positive(order, "price")?;
                        let mark = marks
                            .get(&symbol)
                            .ok_or_else(|| invalid("no mark for pending order"))?;
                        limit.max(*mark)
                    }
                };
                let key = (symbol, id.to_string());
                add(snapshot.orders_usd.entry(key).or_default(), qty, unit)?;
            }
        }
        Ok(())
    }
}

fn require_usd_quote(symbol: &str) -> ExchangeResult<()> {
    let pair = symbol.split('_').next().unwrap_or_default();
    if !pair.ends_with("USDT") && !pair.ends_with("USDC") {
        return Err(invalid("unsupported USDⓈ-M quote asset"));
    }
    Ok(())
}

fn contract_size(info: &Value, symbol: &str) -> ExchangeResult<Decimal> {
    let filters = parse_symbol_filters_from_exchange_info(info, symbol, MarketKind::CoinM)?;
    if filters.quote_asset != "USD" {
        return Err(invalid("unsupported inverse quote asset"));
    }
    filters
        .product_type
        .contract_size_usd()
        .ok_or_else(|| invalid("missing contractSize"))
}

fn add(total: &mut Decimal, qty: Decimal, unit: Decimal) -> ExchangeResult<()> {
    *total = qty
        .checked_mul(unit)
        .filter(|v| *v > Decimal::ZERO)
        .and_then(|usd| total.checked_add(usd))
        .ok_or_else(|| invalid("invalid notional or overflow"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn settlement_deficit_is_already_in_unified_equity_and_is_not_a_position() {
        let mut account = json!({
            "accountStatus":"NORMAL", "accountEquity":"1252", "actualEquity":"1252.25", "uniMMR":"38.8"
        });
        let mut balances = json!([
            {"asset":"USDC", "crossMarginBorrowed":"0", "crossMarginInterest":"0",
             "crossMarginLocked":"0", "negativeBalance":"0"},
            {"asset":"SOL", "crossMarginBorrowed":"0", "crossMarginInterest":"0",
             "crossMarginLocked":"0", "negativeBalance":"-0.0123"}
        ]);
        for amount in [json!("-0.0123"), json!("0.0123"), json!(-0.0123)] {
            balances[1]["negativeBalance"] = amount;
            let risk = account_snapshot(&account, &balances).unwrap();
            assert_eq!(risk.equity_usd, Decimal::from(1252));
            assert_eq!(risk.uni_mmr, Decimal::new(388, 1));
            assert_eq!(risk.gross_usd(), Decimal::ZERO);
        }
        account["actualEquity"] = json!("1249");
        assert_eq!(
            account_snapshot(&account, &balances).unwrap().equity_usd,
            Decimal::from(1249)
        );
        // A valid deficit must never bypass checks on another balance row.
        balances[0]["crossMarginBorrowed"] = json!("0.00000001");
        assert!(account_snapshot(&account, &balances).is_err());
    }

    #[test]
    fn bad_account_read_cannot_become_available_capacity() {
        let account = json!({
            "accountStatus": "NORMAL", "accountEquity": "400", "actualEquity": "500", "uniMMR": "3.2"
        });
        let balances = json!([{
            "crossMarginBorrowed":"0", "crossMarginInterest":"0",
            "crossMarginLocked":"0", "negativeBalance":"0"
        }]);
        let valid = account_snapshot(&account, &balances).unwrap();
        assert_eq!(valid.equity_usd, Decimal::from(400));
        assert_eq!(valid.uni_mmr, Decimal::new(32, 1));
        for field in ["accountEquity", "actualEquity", "uniMMR"] {
            for bad in [json!("0"), json!("-1"), json!("NaN"), Value::Null] {
                let mut corrupt = account.clone();
                corrupt[field] = bad;
                assert!(account_snapshot(&corrupt, &balances).is_err());
            }
        }
        let mut restricted = account.clone();
        restricted["accountStatus"] = json!("REDUCE_ONLY");
        assert!(account_snapshot(&restricted, &balances).is_err());
        for field in [
            "crossMarginBorrowed",
            "crossMarginInterest",
            "crossMarginLocked",
        ] {
            let mut unsupported = balances.clone();
            unsupported[0][field] = json!("0.1");
            assert!(account_snapshot(&account, &unsupported).is_err());
        }
        for field in [
            "negativeBalance",
            "crossMarginBorrowed",
            "crossMarginInterest",
            "crossMarginLocked",
        ] {
            let mut corrupt = balances.clone();
            corrupt[0].as_object_mut().unwrap().remove(field);
            assert!(account_snapshot(&account, &corrupt).is_err());
            for bad in [json!("NaN"), json!(""), json!(true), Value::Null] {
                corrupt[0][field] = bad;
                assert!(account_snapshot(&account, &corrupt).is_err());
            }
        }
        assert!(account_snapshot(&account, &json!([])).is_err());
    }

    #[test]
    fn hedge_legs_and_same_id_orders_sum_instead_of_netting_or_overwriting() {
        let mut snapshot = PortfolioRiskSnapshot::default();
        let positions = json!([
            {"symbol":"ETHUSDC", "positionAmt":"0.4", "markPrice":"1500"},
            {"symbol":"ETHUSDC", "positionAmt":"-0.6", "markPrice":"1500"}
        ]);
        let orders = json!([
            {"symbol":"ETHUSDC", "clientOrderId":"A", "origQty":"0.1", "executedQty":"0.04", "price":"1400", "reduceOnly":false},
            {"symbol":"ETHUSDC", "clientOrderId":"A", "origQty":"0.1", "executedQty":"0", "price":"1600", "reduceOnly":false},
            {"reduceOnly":true}
        ]);
        MarketRows::new(&positions, &orders, &json!([]))
            .unwrap()
            .accumulate(&mut snapshot, None)
            .unwrap();
        assert_eq!(snapshot.positions_usd["ETHUSDC"], Decimal::from(1500));
        assert_eq!(
            snapshot.orders_usd[&("ETHUSDC".into(), "A".into())],
            Decimal::from(250)
        );
        assert_eq!(snapshot.gross_usd(), Decimal::from(1750));
    }

    #[test]
    fn missing_data_and_unpriced_exposure_stop_the_snapshot() {
        let blank = json!([]);
        assert!(MarketRows::new(&blank, &json!({}), &blank).is_err());
        let positions = json!([{"symbol":"ETHUSDC", "positionAmt":"0.1", "markPrice":"1400"}]);
        let orders = json!([{"symbol":"ETHUSDC", "clientOrderId":"A", "origQty":"0.1", "executedQty":"0.02", "price":"1500", "reduceOnly":false}]);
        for (field, bad) in [
            ("markPrice", json!("0")),
            ("positionAmt", json!("?")),
            ("symbol", json!("ETHBTC")),
        ] {
            let mut invalid = positions.clone();
            invalid[0][field] = bad;
            assert!(MarketRows::new(&invalid, &blank, &blank)
                .unwrap()
                .accumulate(&mut PortfolioRiskSnapshot::default(), None)
                .is_err());
        }
        for (field, bad) in [
            ("reduceOnly", json!("unknown")),
            ("price", json!("0")),
            ("executedQty", json!("0.2")),
        ] {
            let mut invalid = orders.clone();
            invalid[0][field] = bad;
            assert!(MarketRows::new(&positions, &invalid, &blank)
                .unwrap()
                .accumulate(&mut PortfolioRiskSnapshot::default(), None)
                .is_err());
        }
        assert!(MarketRows::new(&positions, &blank, &blank)
            .unwrap()
            .accumulate(
                &mut PortfolioRiskSnapshot::default(),
                Some(&json!({"symbols":[]}))
            )
            .is_err());
        let mut total = Decimal::ONE;
        assert!(add(&mut total, Decimal::MAX, Decimal::from(2)).is_err());
    }

    #[test]
    fn cm_conditional_migration_counts_contracts_using_exchange_metadata() {
        let info =
            json!({"symbols":[{"symbol":"BTCUSD_PERP","quoteAsset":"USD","contractSize":100}]});
        let mut snapshot = PortfolioRiskSnapshot::default();
        let blank = json!([]);
        let legacy = json!([{"symbol":"BTCUSD_PERP","newClientStrategyId":"legacy","origQty":"2","reduceOnly":false}]);
        let algo = json!([{"symbol":"BTCUSD_PERP","clientAlgoId":"new","quantity":"1","reduceOnly":false}]);
        for data in [&legacy, &algo] {
            MarketRows::new(&blank, &blank, data)
                .unwrap()
                .accumulate(&mut snapshot, Some(&info))
                .unwrap();
        }
        assert_eq!(snapshot.gross_usd(), Decimal::from(300));
        assert!(is_route_not_enabled(&ExchangeError::Api {
            status: 405,
            code: Some(-4084),
            msg: "Method is not allowed currently. Upcoming soon.".into(),
            path: CM_ALGO_OPEN_PATH.into(),
        }));
        assert!(is_route_not_enabled(&ExchangeError::Api {
            status: 404,
            code: None,
            msg: "Not Found".into(),
            path: CM_CONDITIONAL_LEGACY_PATH.into(),
        }));
        assert!(!is_route_not_enabled(&ExchangeError::Api {
            status: 401,
            code: Some(-2015),
            msg: "Invalid API-key".into(),
            path: CM_ALGO_OPEN_PATH.into(),
        }));
        assert!(!is_route_not_enabled(&ExchangeError::Api {
            status: 500,
            code: None,
            msg: "Internal error".into(),
            path: CM_ALGO_OPEN_PATH.into(),
        }));
    }

    #[tokio::test]
    async fn standard_accounts_have_no_portfolio_margin_snapshot() {
        for mode in [
            AccountType::Standard,
            AccountType::StandardCoinM,
            AccountType::Testnet,
        ] {
            let client = BinanceClient::new_public(mode, "fixture").unwrap();
            assert!(matches!(client.fetch_pm_risk_snapshot().await,
                Err(ExchangeError::InvalidConfig(msg)) if msg.contains("Portfolio Margin")));
        }
    }
}
