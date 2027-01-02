//! Read-Only Binance Options 3M Quarterly Board, Open Option Positions, Dated Futures,
//! and Unified `Spot + Future + Option` Trade History Exporter for `TransisQuant`.
//!
//! Safety Contract:
//! - 100% Read-Only (`GET` requests exclusively via `public_get_external_base` and
//!   `signed_get_external_base`).
//! - Zero order-submission or order-cancellation code paths exist in this module.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use chrono::{DateTime, Datelike, SecondsFormat, TimeZone, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use trading_core::OptionKind;

use crate::client::{AccountType, BinanceClient};
use crate::error::{ExchangeError, ExchangeResult};
use crate::venue::{validate_options_chain_o3, OptionQuote, OptionsSurfaceReport};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionsBoardEndpoints {
    pub eapi_base: String,
    pub fapi_base: String,
    pub dapi_base: String,
    pub spot_base: String,
    pub papi_base: String,
}

impl Default for OptionsBoardEndpoints {
    fn default() -> Self {
        Self {
            eapi_base: "https://eapi.binance.com".into(),
            fapi_base: "https://fapi.binance.com".into(),
            dapi_base: "https://dapi.binance.com".into(),
            spot_base: "https://api.binance.com".into(),
            papi_base: "https://papi.binance.com".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedOptionSymbol {
    pub symbol: String,
    pub underlying: String,
    pub expiry_code: String,
    pub yymmdd: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub strike_text: String,
    pub is_call: bool,
}

/// Parse a Binance Vanilla Option symbol such as `ETH-270326-2500-C` or `BTC-270625-100000-P`.
#[must_use]
pub fn parse_binance_option_symbol(raw: &str) -> Option<ParsedOptionSymbol> {
    let clean = raw.trim().to_ascii_uppercase();
    let parts: Vec<&str> = clean.split('-').collect();
    if parts.len() != 4 {
        return None;
    }
    let underlying = parts[0].trim();
    let yymmdd = parts[1].trim();
    let strike_text = parts[2].trim();
    let cp = parts[3].trim();
    if underlying.is_empty()
        || !underlying.chars().all(|c| c.is_ascii_alphanumeric())
        || yymmdd.len() != 6
        || !yymmdd.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let yy: i32 = yymmdd[0..2].parse().ok()?;
    let mm: u32 = yymmdd[2..4].parse().ok()?;
    let dd: u32 = yymmdd[4..6].parse().ok()?;
    if !(1..=12).contains(&mm) || !(1..=31).contains(&dd) {
        return None;
    }
    let strike_val: f64 = strike_text.parse().ok()?;
    if !strike_val.is_finite() || strike_val <= 0.0 {
        return None;
    }
    let is_call = match cp {
        "C" => true,
        "P" => false,
        _ => return None,
    };
    let year = 2000 + yy;
    let expiry_code = format!("{year:04}-{mm:02}-{dd:02}");
    let underlying_owned = underlying.to_string();
    let yymmdd_owned = yymmdd.to_string();
    let strike_owned = strike_text.to_string();
    Some(ParsedOptionSymbol {
        symbol: clean,
        underlying: underlying_owned,
        expiry_code,
        yymmdd: yymmdd_owned,
        year,
        month: mm,
        day: dd,
        strike_text: strike_owned,
        is_call,
    })
}

#[must_use]
pub fn quarterly_month_tag(month: u32) -> Option<&'static str> {
    match month {
        3 => Some("MAR"),
        6 => Some("JUN"),
        9 => Some("SEP"),
        12 => Some("DEC"),
        _ => None,
    }
}

#[must_use]
pub fn is_quarterly_series_date(year: i32, month: u32, day: u32) -> bool {
    // Binance quarterly options & delivery futures settle on the last Friday of Mar/Jun/Sep/Dec (day >= 22).
    let _ = year;
    quarterly_month_tag(month).is_some() && day >= 22
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionExpiryMeta {
    pub expiry_code: String,
    pub yymmdd: String,
    pub expiry_ts_ms: i64,
    pub dte_days: f64,
    pub is_quarterly: bool,
    pub series_label: String,
    pub strike_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionLegCell {
    pub symbol: String,
    pub bid: f64,
    pub ask: f64,
    pub mid: f64,
    pub mark_price: f64,
    pub spread_pct: f64,
    pub mark_iv_pct: f64,
    pub delta: f64,
    pub gamma: f64,
    pub theta: f64,
    pub vega: f64,
    pub gamma_per_1k_usd: f64,
    pub move_25pct_payout_per_100usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionBoardStrikeRow {
    pub strike: f64,
    pub em_distance: f64,
    pub is_atm: bool,
    pub is_em_sweet_spot: bool,
    pub is_40_60_ticket_zone: bool,
    pub call: Option<OptionLegCell>,
    pub put: Option<OptionLegCell>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatedFutureQuote {
    pub symbol: String,
    pub contract_type: String,
    pub expiry_code: String,
    pub delivery_ts_ms: i64,
    pub bid: f64,
    pub ask: f64,
    pub mid: f64,
    pub basis_usd: f64,
    pub basis_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinanceOptionBoardSnapshot {
    pub venue: String,
    pub underlying: String,
    pub observed_utc: String,
    pub spot_index_price: f64,
    pub selected_expiry: String,
    pub selected_series_label: String,
    pub selected_dte_days: f64,
    pub selected_is_quarterly: bool,
    pub only_quarterly_filter: bool,
    pub atm_strike: f64,
    pub atm_call_mid: f64,
    pub atm_put_mid: f64,
    pub atm_straddle_usd: f64,
    pub expected_move_usd: f64,
    pub expected_move_pct: f64,
    pub daily_expected_move_usd: f64,
    pub dated_future: Option<DatedFutureQuote>,
    pub all_dated_futures: Vec<DatedFutureQuote>,
    pub o3_surface_sanity: OptionsSurfaceReport,
    pub expiries: Vec<OptionExpiryMeta>,
    pub rows: Vec<OptionBoardStrikeRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeldOptionPosition {
    pub symbol: String,
    pub underlying: String,
    pub expiry_code: String,
    pub is_quarterly: bool,
    pub strike: f64,
    pub option_type: String, // "CALL" | "PUT"
    pub side: String,        // "LONG" | "SHORT"
    pub quantity: f64,
    pub signed_qty: f64,
    pub entry_price: f64,
    pub mark_price: f64,
    pub mark_value_usd: f64,
    pub unrealized_pnl_usd: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HeldOptionsSummary {
    pub logged_in: bool,
    pub underlying: String,
    pub total_long_put_qty: f64,
    pub total_long_call_qty: f64,
    pub total_short_put_qty: f64,
    pub total_short_call_qty: f64,
    pub positions: Vec<HeldOptionPosition>,
    pub fetch_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanonicalTradeHistoryRow {
    pub executed_at: String,
    pub time_ms: i64,
    pub month_ym: String,
    pub venue: String,
    pub raw_symbol: String,
    pub tq_symbol: String,
    pub underlying: String,
    pub market_type: String, // "spot" | "future" | "option"
    pub side: String,        // "BUY" | "SELL"
    pub price: f64,
    pub quantity: f64,
    pub notional_usd: f64,
    pub fee: f64,
    pub fee_asset: String,
    pub external_trade_id: String,
    pub expiry_code: Option<String>,
    pub strike: Option<f64>,
    pub option_type: Option<String>, // "CALL" | "PUT"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedTradeHistoryQuery {
    pub underlying: String, // "ETH", "BTC", "SOL", or "ALL"
    pub start_ms: Option<i64>,
    pub end_ms: Option<i64>,
    pub include_spot: bool,
    pub include_future: bool,
    pub include_option: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedTradeHistoryReport {
    pub fetched_utc: String,
    pub underlying_filter: String,
    pub spot_count: usize,
    pub future_count: usize,
    pub option_count: usize,
    pub total_count: usize,
    pub rows: Vec<CanonicalTradeHistoryRow>,
    pub transisquant_csv: String,
    pub warnings: Vec<String>,
}

fn round_dp(v: f64, dp: i32) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    let f = 10_f64.powi(dp);
    (v * f).round() / f
}

fn val_f64(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn val_i64(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn val_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn ms_to_iso_utc(ms: i64) -> String {
    Utc.timestamp_millis_opt(ms)
        .single()
        .unwrap_or_else(Utc::now)
        .to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn ms_to_month_ym(ms: i64) -> String {
    let dt: DateTime<Utc> = Utc
        .timestamp_millis_opt(ms)
        .single()
        .unwrap_or_else(Utc::now);
    format!("{:04}-{:02}", dt.year(), dt.month())
}

fn dec_from_f64_2dp(v: f64) -> Decimal {
    if !v.is_finite() || v <= 0.0 {
        return Decimal::ZERO;
    }
    Decimal::from_str(&format!("{v:.2}")).unwrap_or(Decimal::ZERO)
}

/// Normalize a raw Binance symbol so it passes `TransisQuant`'s `parseBinanceInstrument` 100%:
/// - Options (`ETH-270326-2500-C`) -> unchanged
/// - Delivery Dated Futures (`ETHUSDT_270326`, `ETHUSD_270326`) -> unchanged
/// - COIN-M Perp (`SOLUSD_PERP`, `ETHUSD_PERP`) -> strip `_PERP` to `SOLUSD` / `ETHUSD`
/// - Spot / USD-M Perp (`ETHUSDC`, `ETHUSDT`) -> unchanged
#[must_use]
pub fn normalize_symbol_for_transisquant(raw_symbol: &str) -> (String, String) {
    let up = raw_symbol.trim().to_ascii_uppercase();
    if let Some(opt) = parse_binance_option_symbol(&up) {
        return (opt.symbol, opt.underlying);
    }
    if let Some(stripped) = up.strip_suffix("_PERP") {
        let base = stripped
            .strip_suffix("USDT")
            .or_else(|| stripped.strip_suffix("USDC"))
            .or_else(|| stripped.strip_suffix("USD"))
            .unwrap_or(stripped)
            .to_string();
        return (stripped.to_string(), base);
    }
    if let Some((pair_part, yymmdd)) = up.split_once('_') {
        if yymmdd.len() == 6 && yymmdd.chars().all(|c| c.is_ascii_digit()) {
            let base = pair_part
                .strip_suffix("USDT")
                .or_else(|| pair_part.strip_suffix("USDC"))
                .or_else(|| pair_part.strip_suffix("USD"))
                .unwrap_or(pair_part)
                .to_string();
            return (up, base);
        }
    }
    let base = up
        .strip_suffix("USDT")
        .or_else(|| up.strip_suffix("USDC"))
        .or_else(|| up.strip_suffix("FDUSD"))
        .or_else(|| up.strip_suffix("BUSD"))
        .or_else(|| up.strip_suffix("USD"))
        .unwrap_or(&up)
        .to_string();
    (up, base)
}

fn csv_escape(cell: &str) -> String {
    if cell.contains(',') || cell.contains('"') || cell.contains('\n') || cell.contains('\r') {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_string()
    }
}

/// Format normalized trade rows into `TransisQuant`'s exact 10-column `CANONICAL_CSV_TEMPLATE`.
#[must_use]
pub fn format_transisquant_canonical_csv(rows: &[CanonicalTradeHistoryRow]) -> String {
    let mut ordered = rows.to_vec();
    ordered.sort_by(|a, b| {
        a.time_ms
            .cmp(&b.time_ms)
            .then_with(|| a.external_trade_id.cmp(&b.external_trade_id))
    });
    let mut lines = Vec::with_capacity(ordered.len() + 1);
    lines.push(
        "executed_at,venue,symbol,market_type,side,price,quantity,fee,fee_asset,external_trade_id"
            .to_string(),
    );
    for r in ordered {
        let cols = [
            csv_escape(&r.executed_at),
            csv_escape(&r.venue),
            csv_escape(&r.tq_symbol),
            csv_escape(&r.market_type),
            csv_escape(&r.side),
            format!("{}", r.price),
            format!("{}", r.quantity),
            format!("{}", r.fee),
            csv_escape(&r.fee_asset),
            csv_escape(&r.external_trade_id),
        ];
        lines.push(cols.join(","));
    }
    lines.join("\n")
}

/// Fetch active Dated Quarterly Delivery Futures (`CURRENT_QUARTER` / `NEXT_QUARTER`) for `base_asset` (e.g. `"ETH"`).
pub async fn fetch_dated_quarterly_futures(
    client: &BinanceClient,
    endpoints: &OptionsBoardEndpoints,
    base_asset: &str,
    spot_ref: f64,
) -> Vec<DatedFutureQuote> {
    let base = base_asset.trim().to_ascii_uppercase();
    let match_all = base.is_empty() || base == "ALL";
    let mut out = Vec::new();

    let Ok(info) = client
        .public_get_external_base(&endpoints.fapi_base, "/fapi/v1/exchangeInfo", &[])
        .await
    else {
        return out;
    };
    let tickers = client
        .public_get_external_base(&endpoints.fapi_base, "/fapi/v1/ticker/bookTicker", &[])
        .await
        .ok();

    let mut book_map: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    if let Some(Value::Array(arr)) = tickers {
        for item in arr {
            let sym = val_str(item.get("symbol")).to_ascii_uppercase();
            if !sym.is_empty() {
                book_map.insert(
                    sym,
                    (val_f64(item.get("bidPrice")), val_f64(item.get("askPrice"))),
                );
            }
        }
    }

    if let Some(list) = info.get("symbols").and_then(Value::as_array) {
        let now_ms = Utc::now().timestamp_millis();
        for item in list {
            let status = val_str(item.get("status"));
            let item_base = val_str(item.get("baseAsset")).to_ascii_uppercase();
            let ctype = val_str(item.get("contractType")).to_ascii_uppercase();
            let sym = val_str(item.get("symbol")).to_ascii_uppercase();
            if status != "TRADING" || (!match_all && item_base != base) {
                continue;
            }
            let is_dated = matches!(ctype.as_str(), "CURRENT_QUARTER" | "NEXT_QUARTER")
                || sym
                    .split_once('_')
                    .is_some_and(|(_, d)| d.len() == 6 && d.chars().all(|c| c.is_ascii_digit()));
            if !is_dated {
                continue;
            }
            let delivery_ms = val_i64(item.get("deliveryDate"));
            if delivery_ms > 0 && delivery_ms <= now_ms {
                continue;
            }
            let expiry_code = if let Some((_, yymmdd)) = sym.split_once('_') {
                if yymmdd.len() == 6 && yymmdd.chars().all(|c| c.is_ascii_digit()) {
                    format!("20{}-{}-{}", &yymmdd[0..2], &yymmdd[2..4], &yymmdd[4..6])
                } else {
                    ms_to_iso_utc(delivery_ms).chars().take(10).collect()
                }
            } else {
                ms_to_iso_utc(delivery_ms).chars().take(10).collect()
            };
            let (bid, ask) = book_map.get(&sym).copied().unwrap_or((0.0, 0.0));
            let mid = if bid > 0.0 && ask > 0.0 {
                0.5 * (bid + ask)
            } else {
                bid.max(ask)
            };
            let basis_usd = if spot_ref > 0.0 && mid > 0.0 {
                round_dp(mid - spot_ref, 2)
            } else {
                0.0
            };
            let basis_pct = if spot_ref > 0.0 && mid > 0.0 {
                round_dp((mid / spot_ref - 1.0) * 100.0, 3)
            } else {
                0.0
            };
            out.push(DatedFutureQuote {
                symbol: sym,
                contract_type: ctype,
                expiry_code,
                delivery_ts_ms: delivery_ms,
                bid: round_dp(bid, 2),
                ask: round_dp(ask, 2),
                mid: round_dp(mid, 2),
                basis_usd,
                basis_pct,
            });
        }
    }
    out.sort_by_key(|d| d.delivery_ts_ms);
    out
}

/// Fetch live Read-Only Binance Option Board (`eapi`), auto-selecting 3M Quarterly (`MAR/JUN/SEP/DEC`),
/// computing `90d Expected Move (EM)` from the ATM Straddle, matching Dated Quarterly Future, and running `O3` surface checks.
pub async fn fetch_binance_option_board(
    client: &BinanceClient,
    endpoints: &OptionsBoardEndpoints,
    underlying_asset: &str,
    requested_expiry: Option<&str>,
    only_quarterly: bool,
    fallback_spot: f64,
) -> ExchangeResult<BinanceOptionBoardSnapshot> {
    let base = underlying_asset
        .trim()
        .to_ascii_uppercase()
        .trim_end_matches("USDT")
        .trim_end_matches("USDC")
        .to_string();
    if base.is_empty() {
        return Err(ExchangeError::InvalidConfig(
            "underlying asset must be non-empty".into(),
        ));
    }
    let underlying_pair = format!("{base}USDT");
    let now_ms = Utc::now().timestamp_millis();

    let idx_query = [("underlying", underlying_pair.clone())];
    let (info_res, mark_res, ticker_res, index_res) = tokio::join!(
        client.public_get_external_base(&endpoints.eapi_base, "/eapi/v1/exchangeInfo", &[]),
        client.public_get_external_base(&endpoints.eapi_base, "/eapi/v1/mark", &[]),
        client.public_get_external_base(&endpoints.eapi_base, "/eapi/v1/ticker", &[]),
        client.public_get_external_base(&endpoints.eapi_base, "/eapi/v1/index", &idx_query),
    );

    let info = info_res?;
    let marks = mark_res?;
    let tickers = ticker_res.unwrap_or(Value::Array(Vec::new()));
    let spot_index = index_res
        .ok()
        .map(|v| val_f64(v.get("indexPrice")))
        .filter(|p| *p > 0.0)
        .unwrap_or(fallback_spot);

    let dated_futures = fetch_dated_quarterly_futures(client, endpoints, &base, spot_index).await;

    let mut mark_map: BTreeMap<String, &Value> = BTreeMap::new();
    if let Some(arr) = marks.as_array() {
        for m in arr {
            let sym = val_str(m.get("symbol")).to_ascii_uppercase();
            if !sym.is_empty() {
                mark_map.insert(sym, m);
            }
        }
    }

    let mut ticker_map: BTreeMap<String, &Value> = BTreeMap::new();
    if let Some(arr) = tickers.as_array() {
        for t in arr {
            let sym = val_str(t.get("symbol")).to_ascii_uppercase();
            if !sym.is_empty() {
                ticker_map.insert(sym, t);
            }
        }
    }

    struct RawInstrument {
        parsed: ParsedOptionSymbol,
        expiry_ms: i64,
        strike: f64,
        is_quarterly: bool,
    }

    let mut raw_list: Vec<RawInstrument> = Vec::new();
    if let Some(symbols) = info.get("optionSymbols").and_then(Value::as_array) {
        for item in symbols {
            let item_und = val_str(item.get("underlying")).to_ascii_uppercase();
            let status = val_str(item.get("status")).to_ascii_uppercase();
            if item_und != underlying_pair || (!status.is_empty() && status != "TRADING") {
                continue;
            }
            let sym_name = val_str(item.get("symbol"));
            let Some(parsed) = parse_binance_option_symbol(&sym_name) else {
                continue;
            };
            let expiry_ms = val_i64(item.get("expiryDate"));
            if expiry_ms <= now_ms {
                continue;
            }
            let strike = parsed.strike_text.parse::<f64>().unwrap_or(0.0);
            if strike <= 0.0 {
                continue;
            }
            let is_q = is_quarterly_series_date(parsed.year, parsed.month, parsed.day);
            raw_list.push(RawInstrument {
                parsed,
                expiry_ms,
                strike,
                is_quarterly: is_q,
            });
        }
    }

    if raw_list.is_empty() {
        return Err(ExchangeError::InvalidConfig(format!(
            "No active Binance Options listed for {underlying_pair}"
        )));
    }

    // Build expiry catalog
    let mut exp_groups: BTreeMap<String, (String, i64, bool, BTreeSet<i64>)> = BTreeMap::new();
    for r in &raw_list {
        let entry = exp_groups.entry(r.parsed.expiry_code.clone()).or_insert((
            r.parsed.yymmdd.clone(),
            r.expiry_ms,
            r.is_quarterly,
            BTreeSet::new(),
        ));
        entry.3.insert((r.strike * 100.0).round() as i64);
    }

    let mut expiries: Vec<OptionExpiryMeta> = exp_groups
        .into_iter()
        .filter(|(_, (_, _, is_q, _))| !only_quarterly || *is_q)
        .map(|(code, (yymmdd, ts_ms, is_q, strikes))| {
            let dte = round_dp(((ts_ms - now_ms) as f64) / 86_400_000.0, 1).max(0.1);
            let month_num = code[5..7].parse::<u32>().unwrap_or(0);
            let label = if let Some(qtag) = quarterly_month_tag(month_num).filter(|_| is_q) {
                format!("{}-{qtag} ({code} · {dte:.0}d)", &code[0..4])
            } else {
                format!("{code} ({dte:.0}d)")
            };
            OptionExpiryMeta {
                expiry_code: code,
                yymmdd,
                expiry_ts_ms: ts_ms,
                dte_days: dte,
                is_quarterly: is_q,
                series_label: label,
                strike_count: strikes.len(),
            }
        })
        .collect();

    // Fallback if strict quarterly filter matched 0 contracts on exchange right now
    let mut effective_only_quarterly = only_quarterly;
    if expiries.is_empty() {
        effective_only_quarterly = false;
        let mut fallback_groups: BTreeMap<String, (String, i64, bool, usize)> = BTreeMap::new();
        for r in &raw_list {
            let e = fallback_groups
                .entry(r.parsed.expiry_code.clone())
                .or_insert((r.parsed.yymmdd.clone(), r.expiry_ms, r.is_quarterly, 0));
            e.3 += 1;
        }
        for (code, (yymmdd, ts_ms, is_q, cnt)) in fallback_groups {
            let dte = round_dp(((ts_ms - now_ms) as f64) / 86_400_000.0, 1).max(0.1);
            expiries.push(OptionExpiryMeta {
                series_label: format!("{code} ({dte:.0}d)"),
                expiry_code: code,
                yymmdd,
                expiry_ts_ms: ts_ms,
                dte_days: dte,
                is_quarterly: is_q,
                strike_count: cnt / 2,
            });
        }
    }
    expiries.sort_by_key(|e| e.expiry_ts_ms);

    // Choose target expiry: honor requested_expiry if present, else pick quarterly series closest to 90 DTE (preferring [45..135] DTE)
    let chosen_meta = requested_expiry
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|req| expiries.iter().find(|e| e.expiry_code == req).cloned())
        .or_else(|| {
            expiries
                .iter()
                .filter(|e| e.is_quarterly && (35.0..=140.0).contains(&e.dte_days))
                .min_by(|a, b| {
                    (a.dte_days - 90.0)
                        .abs()
                        .partial_cmp(&(b.dte_days - 90.0).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .cloned()
        })
        .or_else(|| {
            expiries
                .iter()
                .filter(|e| e.is_quarterly)
                .min_by(|a, b| {
                    (a.dte_days - 90.0)
                        .abs()
                        .partial_cmp(&(b.dte_days - 90.0).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .cloned()
        })
        .unwrap_or_else(|| expiries.last().expect("non-empty expiries").clone());

    let selected_expiry = chosen_meta.expiry_code.clone();

    // Group strikes for selected expiry
    let mut strike_legs: BTreeMap<i64, (f64, Option<OptionLegCell>, Option<OptionLegCell>)> =
        BTreeMap::new();
    let mut o3_quotes: Vec<OptionQuote> = Vec::new();

    for r in raw_list
        .into_iter()
        .filter(|x| x.parsed.expiry_code == selected_expiry)
    {
        let sym = &r.parsed.symbol;
        let mk = mark_map.get(sym).copied();
        let tk = ticker_map.get(sym).copied();

        let bid = tk.map_or(0.0, |t| val_f64(t.get("bidPrice")));
        let ask = tk.map_or(0.0, |t| val_f64(t.get("askPrice")));
        let mark_px = mk.map_or(0.0, |m| val_f64(m.get("markPrice")));
        let mid = if bid > 0.0 && ask > 0.0 {
            0.5 * (bid + ask)
        } else if mark_px > 0.0 {
            mark_px
        } else {
            bid.max(ask)
        };
        let spread_pct = if mid > 0.0 && bid > 0.0 && ask >= bid {
            round_dp(((ask - bid) / mid) * 100.0, 2)
        } else {
            0.0
        };
        let mark_iv_pct = mk.map_or(0.0, |m| round_dp(val_f64(m.get("markIV")) * 100.0, 2));
        let delta = mk.map_or(0.0, |m| round_dp(val_f64(m.get("delta")), 4));
        let gamma = mk.map_or(0.0, |m| val_f64(m.get("gamma")));
        let theta = mk.map_or(0.0, |m| round_dp(val_f64(m.get("theta")), 3));
        let vega = mk.map_or(0.0, |m| round_dp(val_f64(m.get("vega")), 3));

        let eff_cost = if ask > 0.0 { ask } else { mid };
        let gamma_per_1k = if eff_cost > 0.5 {
            round_dp((gamma / eff_cost) * 1000.0, 5)
        } else {
            0.0
        };
        let payout_25pct = if eff_cost > 0.5 && spot_index > 0.0 {
            let intrinsic_at_25 = if r.parsed.is_call {
                (1.25 * spot_index - r.strike).max(0.0)
            } else {
                (r.strike - 0.75 * spot_index).max(0.0)
            };
            round_dp((intrinsic_at_25 / eff_cost) * 100.0, 1)
        } else {
            0.0
        };

        if bid > 0.0 && ask >= bid {
            o3_quotes.push(OptionQuote {
                underlying: base.clone(),
                expiry_utc: selected_expiry.clone(),
                strike: dec_from_f64_2dp(r.strike),
                kind: if r.parsed.is_call {
                    OptionKind::Call
                } else {
                    OptionKind::Put
                },
                bid: dec_from_f64_2dp(bid),
                ask: dec_from_f64_2dp(ask),
            });
        }

        let cell = OptionLegCell {
            symbol: sym.clone(),
            bid: round_dp(bid, 2),
            ask: round_dp(ask, 2),
            mid: round_dp(mid, 2),
            mark_price: round_dp(mark_px, 2),
            spread_pct,
            mark_iv_pct,
            delta,
            gamma: round_dp(gamma, 6),
            theta,
            vega,
            gamma_per_1k_usd: gamma_per_1k,
            move_25pct_payout_per_100usd: payout_25pct,
        };

        let key = (r.strike * 100.0).round() as i64;
        let entry = strike_legs.entry(key).or_insert((r.strike, None, None));
        if r.parsed.is_call {
            entry.1 = Some(cell);
        } else {
            entry.2 = Some(cell);
        }
    }

    // Locate ATM strike & compute 90d Expected Move from ATM Straddle (O5/O7 non-predictive)
    let atm_strike = strike_legs
        .values()
        .map(|(k, _, _)| *k)
        .min_by(|a, b| {
            (*a - spot_index)
                .abs()
                .partial_cmp(&(*b - spot_index).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(spot_index);

    let atm_key = (atm_strike * 100.0).round() as i64;
    let (atm_call_mid, atm_put_mid, atm_iv_pct) =
        strike_legs
            .get(&atm_key)
            .map_or((0.0, 0.0, 42.0), |(_, c, p)| {
                let cm = c.as_ref().map_or(0.0, |x| x.mid);
                let pm = p.as_ref().map_or(0.0, |x| x.mid);
                let iv = c
                    .as_ref()
                    .map(|x| x.mark_iv_pct)
                    .filter(|v| *v > 0.0)
                    .or_else(|| p.as_ref().map(|x| x.mark_iv_pct).filter(|v| *v > 0.0))
                    .unwrap_or(42.0);
                (cm, pm, iv)
            });

    let straddle_usd = if atm_call_mid > 0.0 && atm_put_mid > 0.0 {
        round_dp(atm_call_mid + atm_put_mid, 2)
    } else if atm_call_mid > 0.0 || atm_put_mid > 0.0 {
        round_dp(2.0 * atm_call_mid.max(atm_put_mid), 2)
    } else {
        let t_yr = (chosen_meta.dte_days / 365.0).max(1.0 / 365.0);
        round_dp(0.7979 * spot_index * (atm_iv_pct / 100.0) * t_yr.sqrt(), 2)
    };

    // 1-SD Expected Move (~0.85 * ATM Straddle)
    let em_usd = round_dp((0.85 * straddle_usd).max(1.0), 2);
    let em_pct = if spot_index > 0.0 {
        round_dp((em_usd / spot_index) * 100.0, 2)
    } else {
        0.0
    };
    let daily_em = round_dp(em_usd / chosen_meta.dte_days.max(1.0).sqrt(), 2);

    let rows: Vec<OptionBoardStrikeRow> = strike_legs
        .into_values()
        .map(|(strike, call, put)| {
            let em_dist = if em_usd > 0.0 && spot_index > 0.0 {
                round_dp((strike - spot_index).abs() / em_usd, 2)
            } else {
                0.0
            };
            let is_atm = (strike - atm_strike).abs() < 1e-4;
            let is_em_sweet = (0.75..=1.20).contains(&em_dist);
            let ootm_ask = if strike >= spot_index {
                call.as_ref()
                    .map_or(0.0, |c| if c.ask > 0.0 { c.ask } else { c.mid })
            } else {
                put.as_ref()
                    .map_or(0.0, |p| if p.ask > 0.0 { p.ask } else { p.mid })
            };
            let is_40_60 = (35.0..=68.0).contains(&ootm_ask);
            OptionBoardStrikeRow {
                strike,
                em_distance: em_dist,
                is_atm,
                is_em_sweet_spot: is_em_sweet,
                is_40_60_ticket_zone: is_40_60,
                call,
                put,
            }
        })
        .collect();

    let o3_report = validate_options_chain_o3(
        dec_from_f64_2dp(spot_index),
        Decimal::ONE,
        Decimal::from(5),
        &o3_quotes,
    );

    let matched_dated_future = dated_futures
        .iter()
        .find(|d| d.expiry_code == selected_expiry)
        .cloned()
        .or_else(|| {
            dated_futures
                .iter()
                .min_by_key(|d| (d.delivery_ts_ms - chosen_meta.expiry_ts_ms).abs())
                .cloned()
        });

    Ok(BinanceOptionBoardSnapshot {
        venue: "binance".into(),
        underlying: base,
        observed_utc: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        spot_index_price: round_dp(spot_index, 2),
        selected_expiry,
        selected_series_label: chosen_meta.series_label,
        selected_dte_days: chosen_meta.dte_days,
        selected_is_quarterly: chosen_meta.is_quarterly,
        only_quarterly_filter: effective_only_quarterly,
        atm_strike,
        atm_call_mid: round_dp(atm_call_mid, 2),
        atm_put_mid: round_dp(atm_put_mid, 2),
        atm_straddle_usd: straddle_usd,
        expected_move_usd: em_usd,
        expected_move_pct: em_pct,
        daily_expected_move_usd: daily_em,
        dated_future: matched_dated_future,
        all_dated_futures: dated_futures,
        o3_surface_sanity: o3_report,
        expiries,
        rows,
    })
}

/// Fetch signed Read-Only open Binance Option positions (`/eapi/v1/position`).
pub async fn fetch_open_option_positions(
    client: &BinanceClient,
    endpoints: &OptionsBoardEndpoints,
    underlying_asset: &str,
) -> HeldOptionsSummary {
    let base = underlying_asset
        .trim()
        .to_ascii_uppercase()
        .trim_end_matches("USDT")
        .trim_end_matches("USDC")
        .to_string();
    if !client.has_credentials() {
        return HeldOptionsSummary {
            logged_in: false,
            underlying: base,
            ..HeldOptionsSummary::default()
        };
    }
    let underlying_pair = format!("{base}USDT");
    let res = client
        .signed_get_external_base(
            &endpoints.eapi_base,
            "/eapi/v1/position",
            vec![("underlying", underlying_pair)],
        )
        .await;

    let arr = match res {
        Ok(Value::Array(a)) => a,
        Ok(_) => Vec::new(),
        Err(err) => {
            return HeldOptionsSummary {
                logged_in: true,
                underlying: base,
                fetch_warning: Some(format!("อ่านสถานะ Option ไม่สำเร็จ: {err}")),
                ..HeldOptionsSummary::default()
            };
        }
    };

    let mut positions = Vec::new();
    let mut lp = 0.0;
    let mut lc = 0.0;
    let mut sp = 0.0;
    let mut sc = 0.0;

    for row in arr {
        let sym = val_str(row.get("symbol")).to_ascii_uppercase();
        let raw_qty = val_f64(row.get("quantity"));
        if raw_qty.abs() < 1e-8 {
            continue;
        }
        let side_raw = val_str(row.get("side")).to_ascii_uppercase();
        let is_short = side_raw == "SHORT" || raw_qty < 0.0;
        let qty = raw_qty.abs();
        let signed_qty = if is_short { -qty } else { qty };
        let parsed = parse_binance_option_symbol(&sym);
        let is_call = parsed.as_ref().map_or_else(
            || val_str(row.get("optionSide")).eq_ignore_ascii_case("CALL"),
            |p| p.is_call,
        );
        let strike = parsed
            .as_ref()
            .and_then(|p| p.strike_text.parse::<f64>().ok())
            .unwrap_or_else(|| val_f64(row.get("strikePrice")));
        let expiry_code = parsed
            .as_ref()
            .map_or_else(String::new, |p| p.expiry_code.clone());
        let is_quarterly = parsed
            .as_ref()
            .is_some_and(|p| is_quarterly_series_date(p.year, p.month, p.day));

        match (is_call, is_short) {
            (false, false) => lp += qty,
            (true, false) => lc += qty,
            (false, true) => sp += qty,
            (true, true) => sc += qty,
        }

        positions.push(HeldOptionPosition {
            symbol: sym,
            underlying: base.clone(),
            expiry_code,
            is_quarterly,
            strike,
            option_type: if is_call { "CALL".into() } else { "PUT".into() },
            side: if is_short {
                "SHORT".into()
            } else {
                "LONG".into()
            },
            quantity: round_dp(qty, 4),
            signed_qty: round_dp(signed_qty, 4),
            entry_price: round_dp(val_f64(row.get("entryPrice")), 2),
            mark_price: round_dp(val_f64(row.get("markPrice")), 2),
            mark_value_usd: round_dp(val_f64(row.get("markValue")), 2),
            unrealized_pnl_usd: round_dp(val_f64(row.get("unrealizedPNL")), 2),
        });
    }

    HeldOptionsSummary {
        logged_in: true,
        underlying: base,
        total_long_put_qty: round_dp(lp, 4),
        total_long_call_qty: round_dp(lc, 4),
        total_short_put_qty: round_dp(sp, 4),
        total_short_call_qty: round_dp(sc, 4),
        positions,
        fetch_warning: None,
    }
}

/// Fetch signed Read-Only Unified Trade History across Binance `Spot`, `Future` (UM/CM/PM + Dated Quarterly),
/// and `Option` (`eapi`), producing both structured rows and `TransisQuant` Canonical 10-Column CSV.
pub async fn fetch_unified_trade_history(
    client: &BinanceClient,
    endpoints: &OptionsBoardEndpoints,
    query: &UnifiedTradeHistoryQuery,
    extra_dated_future_symbols: &[String],
) -> ExchangeResult<UnifiedTradeHistoryReport> {
    if !client.has_credentials() {
        return Err(ExchangeError::InvalidConfig(
            "กรุณา Login บัญชี Binance ก่อนดึงประวัติการเทรดจริง".into(),
        ));
    }

    let und_filter = query.underlying.trim().to_ascii_uppercase();
    let bases: Vec<&str> = match und_filter.as_str() {
        "" | "ALL" => vec!["ETH", "BTC", "SOL"],
        "ETH" => vec!["ETH"],
        "BTC" => vec!["BTC"],
        "SOL" => vec!["SOL"],
        other => {
            return Err(ExchangeError::InvalidConfig(format!(
                "Unsupported underlying filter: {other}"
            )));
        }
    };

    let mut rows: Vec<CanonicalTradeHistoryRow> = Vec::new();
    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    let mut warnings: Vec<String> = Vec::new();

    let in_window = |ts_ms: i64| -> bool {
        if ts_ms <= 0 {
            return false;
        }
        if let Some(s) = query.start_ms {
            if ts_ms < s {
                return false;
            }
        }
        if let Some(e) = query.end_ms {
            if ts_ms > e {
                return false;
            }
        }
        true
    };

    // 1. Binance Options (`/eapi/v1/userTrades`)
    if query.include_option {
        for base in &bases {
            let pair = format!("{base}USDT");
            let params = vec![("underlying", pair.clone()), ("limit", "500".into())];
            match client
                .signed_get_external_base(&endpoints.eapi_base, "/eapi/v1/userTrades", params)
                .await
            {
                Ok(Value::Array(list)) => {
                    for item in list {
                        let ts = val_i64(item.get("time").or_else(|| item.get("createTime")));
                        if !in_window(ts) {
                            continue;
                        }
                        let raw_sym = val_str(item.get("symbol")).to_ascii_uppercase();
                        let qty = val_f64(item.get("quantity").or_else(|| item.get("qty"))).abs();
                        let price = val_f64(item.get("price"));
                        if qty <= 0.0 || price <= 0.0 {
                            continue;
                        }
                        let fee = val_f64(item.get("fee")).abs();
                        let fee_asset = {
                            let a = val_str(item.get("quoteAsset"));
                            if a.is_empty() {
                                "USDT".into()
                            } else {
                                a.to_ascii_uppercase()
                            }
                        };
                        let side_raw = val_str(item.get("side")).to_ascii_uppercase();
                        let side = if side_raw == "SELL" { "SELL" } else { "BUY" };
                        let raw_id = val_str(item.get("tradeId").or_else(|| item.get("id")));
                        let ext_id = if raw_id.is_empty() {
                            format!("bn-opt-{raw_sym}-{ts}")
                        } else {
                            format!("bn-opt-{raw_id}")
                        };
                        if !seen_ids.insert(ext_id.clone()) {
                            continue;
                        }
                        let parsed = parse_binance_option_symbol(&raw_sym);
                        let (tq_sym, und) = normalize_symbol_for_transisquant(&raw_sym);
                        rows.push(CanonicalTradeHistoryRow {
                            executed_at: ms_to_iso_utc(ts),
                            time_ms: ts,
                            month_ym: ms_to_month_ym(ts),
                            venue: "binance".into(),
                            raw_symbol: raw_sym,
                            tq_symbol: tq_sym,
                            underlying: und,
                            market_type: "option".into(),
                            side: side.into(),
                            price: round_dp(price, 4),
                            quantity: round_dp(qty, 4),
                            notional_usd: round_dp(price * qty, 2),
                            fee: round_dp(fee, 4),
                            fee_asset,
                            external_trade_id: ext_id,
                            expiry_code: parsed.as_ref().map(|p| p.expiry_code.clone()),
                            strike: parsed
                                .as_ref()
                                .and_then(|p| p.strike_text.parse::<f64>().ok()),
                            option_type: parsed.as_ref().map(|p| {
                                if p.is_call {
                                    "CALL".into()
                                } else {
                                    "PUT".into()
                                }
                            }),
                        });
                    }
                }
                Ok(_) => {}
                Err(err) => {
                    warnings.push(format!("Options ({pair}): {err}"));
                }
            }
        }
    }

    // 2. Binance Futures (USD-M Perp, Dated Quarterly Delivery, and COIN-M via PM or Standard)
    if query.include_future {
        let is_pm = matches!(
            client.account_type(),
            AccountType::PortfolioMargin | AccountType::PortfolioMarginCoinM
        );
        let (um_base, um_path) = if is_pm {
            (&endpoints.papi_base, "/papi/v1/um/userTrades")
        } else {
            (&endpoints.fapi_base, "/fapi/v1/userTrades")
        };
        let (cm_base, cm_path) = if is_pm {
            (&endpoints.papi_base, "/papi/v1/cm/userTrades")
        } else {
            (&endpoints.dapi_base, "/dapi/v1/userTrades")
        };

        let mut um_symbols: BTreeSet<String> = BTreeSet::new();
        let mut cm_symbols: BTreeSet<String> = BTreeSet::new();
        for base in &bases {
            um_symbols.insert(format!("{base}USDC"));
            um_symbols.insert(format!("{base}USDT"));
            cm_symbols.insert(format!("{base}USD_PERP"));
        }
        for dsym in extra_dated_future_symbols {
            let up = dsym.trim().to_ascii_uppercase();
            if bases.iter().any(|b| up.starts_with(b)) {
                um_symbols.insert(up);
            }
        }

        for sym in um_symbols {
            let params = vec![("symbol", sym.clone()), ("limit", "500".into())];
            if let Ok(Value::Array(list)) = client
                .signed_get_external_base(um_base, um_path, params)
                .await
            {
                for item in list {
                    let ts = val_i64(item.get("time"));
                    if !in_window(ts) {
                        continue;
                    }
                    let qty = val_f64(item.get("qty").or_else(|| item.get("quantity"))).abs();
                    let price = val_f64(item.get("price"));
                    if qty <= 0.0 || price <= 0.0 {
                        continue;
                    }
                    let fee = val_f64(item.get("commission")).abs();
                    let fee_asset = {
                        let a = val_str(item.get("commissionAsset"));
                        if a.is_empty() {
                            "USDT".into()
                        } else {
                            a.to_ascii_uppercase()
                        }
                    };
                    let side = if val_str(item.get("side")).eq_ignore_ascii_case("SELL") {
                        "SELL"
                    } else {
                        "BUY"
                    };
                    let raw_id = val_str(item.get("id").or_else(|| item.get("tradeId")));
                    let ext_id = if raw_id.is_empty() {
                        format!("bn-fut-{sym}-{ts}")
                    } else {
                        format!("bn-fut-{sym}-{raw_id}")
                    };
                    if !seen_ids.insert(ext_id.clone()) {
                        continue;
                    }
                    let (tq_sym, und) = normalize_symbol_for_transisquant(&sym);
                    let expiry_code = sym.split_once('_').and_then(|(_, d)| {
                        if d.len() == 6 && d.chars().all(|c| c.is_ascii_digit()) {
                            Some(format!("20{}-{}-{}", &d[0..2], &d[2..4], &d[4..6]))
                        } else {
                            None
                        }
                    });
                    rows.push(CanonicalTradeHistoryRow {
                        executed_at: ms_to_iso_utc(ts),
                        time_ms: ts,
                        month_ym: ms_to_month_ym(ts),
                        venue: "binance".into(),
                        raw_symbol: sym.clone(),
                        tq_symbol: tq_sym,
                        underlying: und,
                        market_type: "future".into(),
                        side: side.into(),
                        price: round_dp(price, 4),
                        quantity: round_dp(qty, 4),
                        notional_usd: round_dp(price * qty, 2),
                        fee: round_dp(fee, 5),
                        fee_asset,
                        external_trade_id: ext_id,
                        expiry_code,
                        strike: None,
                        option_type: None,
                    });
                }
            }
        }

        for sym in cm_symbols {
            let params = vec![("symbol", sym.clone()), ("limit", "500".into())];
            if let Ok(Value::Array(list)) = client
                .signed_get_external_base(cm_base, cm_path, params)
                .await
            {
                for item in list {
                    let ts = val_i64(item.get("time"));
                    if !in_window(ts) {
                        continue;
                    }
                    let base_qty = val_f64(item.get("baseQty")).abs();
                    let contracts = val_f64(item.get("qty")).abs();
                    let price = val_f64(item.get("price"));
                    let qty = if base_qty > 0.0 { base_qty } else { contracts };
                    if qty <= 0.0 || price <= 0.0 {
                        continue;
                    }
                    let fee = val_f64(item.get("commission")).abs();
                    let fee_asset = {
                        let a = val_str(item.get("commissionAsset"));
                        if a.is_empty() {
                            "USD".into()
                        } else {
                            a.to_ascii_uppercase()
                        }
                    };
                    let side = if val_str(item.get("side")).eq_ignore_ascii_case("SELL") {
                        "SELL"
                    } else {
                        "BUY"
                    };
                    let raw_id = val_str(item.get("id"));
                    let ext_id = if raw_id.is_empty() {
                        format!("bn-cm-{sym}-{ts}")
                    } else {
                        format!("bn-cm-{sym}-{raw_id}")
                    };
                    if !seen_ids.insert(ext_id.clone()) {
                        continue;
                    }
                    let (tq_sym, und) = normalize_symbol_for_transisquant(&sym);
                    rows.push(CanonicalTradeHistoryRow {
                        executed_at: ms_to_iso_utc(ts),
                        time_ms: ts,
                        month_ym: ms_to_month_ym(ts),
                        venue: "binance".into(),
                        raw_symbol: sym.clone(),
                        tq_symbol: tq_sym,
                        underlying: und,
                        market_type: "future".into(),
                        side: side.into(),
                        price: round_dp(price, 4),
                        quantity: round_dp(qty, 6),
                        notional_usd: round_dp(price * qty, 2),
                        fee: round_dp(fee, 6),
                        fee_asset,
                        external_trade_id: ext_id,
                        expiry_code: None,
                        strike: None,
                        option_type: None,
                    });
                }
            }
        }
    }

    // 3. Binance Spot (`/api/v3/myTrades`)
    if query.include_spot {
        for base in &bases {
            for quote in ["USDC", "USDT"] {
                let sym = format!("{base}{quote}");
                let params = vec![("symbol", sym.clone()), ("limit", "500".into())];
                match client
                    .signed_get_external_base(&endpoints.spot_base, "/api/v3/myTrades", params)
                    .await
                {
                    Ok(Value::Array(list)) => {
                        for item in list {
                            let ts = val_i64(item.get("time"));
                            if !in_window(ts) {
                                continue;
                            }
                            let qty = val_f64(item.get("qty")).abs();
                            let price = val_f64(item.get("price"));
                            if qty <= 0.0 || price <= 0.0 {
                                continue;
                            }
                            let fee = val_f64(item.get("commission")).abs();
                            let fee_asset = {
                                let a = val_str(item.get("commissionAsset"));
                                if a.is_empty() {
                                    quote.into()
                                } else {
                                    a.to_ascii_uppercase()
                                }
                            };
                            let is_buyer =
                                item.get("isBuyer").and_then(Value::as_bool).unwrap_or(true);
                            let side = if is_buyer { "BUY" } else { "SELL" };
                            let raw_id = val_str(item.get("id"));
                            let ext_id = if raw_id.is_empty() {
                                format!("bn-spot-{sym}-{ts}")
                            } else {
                                format!("bn-spot-{sym}-{raw_id}")
                            };
                            if !seen_ids.insert(ext_id.clone()) {
                                continue;
                            }
                            let (tq_sym, und) = normalize_symbol_for_transisquant(&sym);
                            rows.push(CanonicalTradeHistoryRow {
                                executed_at: ms_to_iso_utc(ts),
                                time_ms: ts,
                                month_ym: ms_to_month_ym(ts),
                                venue: "binance".into(),
                                raw_symbol: sym.clone(),
                                tq_symbol: tq_sym,
                                underlying: und,
                                market_type: "spot".into(),
                                side: side.into(),
                                price: round_dp(price, 4),
                                quantity: round_dp(qty, 6),
                                notional_usd: round_dp(price * qty, 2),
                                fee: round_dp(fee, 6),
                                fee_asset,
                                external_trade_id: ext_id,
                                expiry_code: None,
                                strike: None,
                                option_type: None,
                            });
                        }
                    }
                    Ok(_) => {}
                    Err(err) => {
                        if quote == "USDT" {
                            warnings.push(format!("Spot ({sym}): {err}"));
                        }
                    }
                }
            }
        }
    }

    let spot_count = rows.iter().filter(|r| r.market_type == "spot").count();
    let future_count = rows.iter().filter(|r| r.market_type == "future").count();
    let option_count = rows.iter().filter(|r| r.market_type == "option").count();
    let transisquant_csv = format_transisquant_canonical_csv(&rows);

    // UI view sorted newest-first
    rows.sort_by(|a, b| {
        b.time_ms
            .cmp(&a.time_ms)
            .then_with(|| a.external_trade_id.cmp(&b.external_trade_id))
    });

    Ok(UnifiedTradeHistoryReport {
        fetched_utc: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        underlying_filter: if und_filter.is_empty() {
            "ALL".into()
        } else {
            und_filter
        },
        spot_count,
        future_count,
        option_count,
        total_count: rows.len(),
        rows,
        transisquant_csv,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_binance_option_symbol_and_quarterly_dates() {
        let p = parse_binance_option_symbol("eth-270326-1850-p").expect("valid put");
        assert_eq!(p.symbol, "ETH-270326-1850-P");
        assert_eq!(p.underlying, "ETH");
        assert_eq!(p.expiry_code, "2027-03-26");
        assert_eq!(p.year, 2027);
        assert_eq!(p.month, 3);
        assert_eq!(p.day, 26);
        assert!(!p.is_call);
        assert!(is_quarterly_series_date(p.year, p.month, p.day));

        // Non-quarterly monthly expiry (Feb 12)
        let m = parse_binance_option_symbol("ETH-270212-2000-C").expect("valid call");
        assert!(m.is_call);
        assert!(!is_quarterly_series_date(m.year, m.month, m.day));

        // Reject malformed contracts
        assert!(parse_binance_option_symbol("ETHUSDC").is_none());
        assert!(parse_binance_option_symbol("ETH-271301-2000-C").is_none());
        assert!(parse_binance_option_symbol("ETH-270326-0-P").is_none());
        assert!(parse_binance_option_symbol("ETH-270326-2000-X").is_none());
    }

    #[test]
    fn normalize_symbol_for_transisquant_handles_spot_perp_dated_coinm_and_options() {
        assert_eq!(
            normalize_symbol_for_transisquant("ETHUSDC"),
            ("ETHUSDC".into(), "ETH".into())
        );
        assert_eq!(
            normalize_symbol_for_transisquant("SOLUSD_PERP"),
            ("SOLUSD".into(), "SOL".into())
        );
        assert_eq!(
            normalize_symbol_for_transisquant("ETHUSDT_270326"),
            ("ETHUSDT_270326".into(), "ETH".into())
        );
        assert_eq!(
            normalize_symbol_for_transisquant("ETH-270625-2400-C"),
            ("ETH-270625-2400-C".into(), "ETH".into())
        );
    }

    #[test]
    fn format_transisquant_canonical_csv_orders_chronologically_and_escapes_commas() {
        let rows = vec![
            CanonicalTradeHistoryRow {
                executed_at: "2027-01-02T10:00:00Z".into(),
                time_ms: 2_000,
                month_ym: "2027-01".into(),
                venue: "binance".into(),
                raw_symbol: "ETH-270326-1850-P".into(),
                tq_symbol: "ETH-270326-1850-P".into(),
                underlying: "ETH".into(),
                market_type: "option".into(),
                side: "BUY".into(),
                price: 48.5,
                quantity: 2.0,
                notional_usd: 97.0,
                fee: 0.9,
                fee_asset: "USDT".into(),
                external_trade_id: "id,2".into(),
                expiry_code: Some("2027-03-26".into()),
                strike: Some(1850.0),
                option_type: Some("PUT".into()),
            },
            CanonicalTradeHistoryRow {
                executed_at: "2027-01-01T10:00:00Z".into(),
                time_ms: 1_000,
                month_ym: "2027-01".into(),
                venue: "binance".into(),
                raw_symbol: "SOLUSD_PERP".into(),
                tq_symbol: "SOLUSD".into(),
                underlying: "SOL".into(),
                market_type: "future".into(),
                side: "SELL".into(),
                price: 130.0,
                quantity: 0.5,
                notional_usd: 65.0,
                fee: 0.0001,
                fee_asset: "SOL".into(),
                external_trade_id: "id-1".into(),
                expiry_code: None,
                strike: None,
                option_type: None,
            },
        ];
        let csv = format_transisquant_canonical_csv(&rows);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "executed_at,venue,symbol,market_type,side,price,quantity,fee,fee_asset,external_trade_id"
        );
        assert_eq!(
            lines[1],
            "2027-01-01T10:00:00Z,binance,SOLUSD,future,SELL,130,0.5,0.0001,SOL,id-1"
        );
        assert_eq!(
            lines[2],
            "2027-01-02T10:00:00Z,binance,ETH-270326-1850-P,option,BUY,48.5,2,0.9,USDT,\"id,2\""
        );
    }
}
