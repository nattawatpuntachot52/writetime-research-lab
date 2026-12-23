#!/usr/bin/env python3
"""Export real Valetax MT5 XAUUSD & XAGUSD multi-timeframe OHLCV+spread data for GSR Pairs Alpha Mining.

Outputs a deterministic, dependency-free staging directory suitable for packing with
``scripts/vault_sync.py pack --category dataset`` (pure-Python stdlib CSV + ``broker_specs.json``):
    <out_dir>/broker_specs.json
    <out_dir>/XAUUSD_{1m,5m,15m,30m,1h,4h,1d}.csv
    <out_dir>/XAGUSD_{1m,5m,15m,30m,1h,4h,1d}.csv

Each CSV stores strictly ascending UTC timestamps with exact broker per-bar spread points:
    open_time_ms,open,high,low,close,volume,spread
"""

from __future__ import annotations

import argparse
import csv
import json
import statistics
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUT_DIR = REPO_ROOT / ".vault_staging" / "mt5_gsr_valetax_v1"

# MT5 copy_rates_range caps at ~99,999 bars per single call; chunk windows safely below that.
TF_FETCH_SPECS: tuple[tuple[str, str, int, int], ...] = (
    # (canonical_tf, mt5_attr, target_days, chunk_days)
    ("1m", "TIMEFRAME_M1", 730, 30),
    ("5m", "TIMEFRAME_M5", 730, 120),
    ("15m", "TIMEFRAME_M15", 1095, 365),
    ("30m", "TIMEFRAME_M30", 1460, 730),
    ("1h", "TIMEFRAME_H1", 2190, 1095),
    ("4h", "TIMEFRAME_H4", 2920, 2920),
    ("1d", "TIMEFRAME_D1", 2920, 2920),
)


def _fetch_mt5_rates_paginated(mt5: Any, symbol: str, tf_const: int, start_utc: datetime, end_utc: datetime, chunk_days: int) -> list[tuple[int, float, float, float, float, float, int]]:
    """Fetch rates in safe chunks (<= 90k bars/call), dedupe by open_time_ms, sort ascending."""
    by_ts: dict[int, tuple[int, float, float, float, float, float, int]] = {}
    cur = start_utc
    step = timedelta(days=max(1, chunk_days))

    while cur < end_utc:
        nxt = min(end_utc, cur + step)
        rates = mt5.copy_rates_range(symbol, tf_const, cur, nxt)
        if rates is not None and len(rates) > 0:
            for r in rates:
                ts_ms = int(r["time"]) * 1000
                o = float(r["open"])
                h = float(r["high"])
                l = float(r["low"])
                c = float(r["close"])
                v = float(r["tick_volume"])
                sp = int(r["spread"])
                if o > 0 and h > 0 and l > 0 and c > 0 and h >= l:
                    by_ts[ts_ms] = (ts_ms, o, h, l, c, v, sp)
        cur = nxt

    # Fallback: if range pagination returned nothing (e.g. M1/M5 terminal cap), pull latest 99,999 bars.
    if not by_ts:
        rates = mt5.copy_rates_from_pos(symbol, tf_const, 0, 99_999)
        if rates is not None and len(rates) > 0:
            for r in rates:
                ts_ms = int(r["time"]) * 1000
                o = float(r["open"])
                h = float(r["high"])
                l = float(r["low"])
                c = float(r["close"])
                v = float(r["tick_volume"])
                sp = int(r["spread"])
                if o > 0 and h > 0 and l > 0 and c > 0 and h >= l:
                    by_ts[ts_ms] = (ts_ms, o, h, l, c, v, sp)

    return [by_ts[k] for k in sorted(by_ts)]


def _write_csv(path: Path, rows: list[tuple[int, float, float, float, float, float, int]], digits: int) -> None:
    fmt = f"{{:.{digits}f}}"
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(["open_time_ms", "open", "high", "low", "close", "volume", "spread"])
        for ts_ms, o, h, l, c, v, sp in rows:
            w.writerow([ts_ms, fmt.format(o), fmt.format(h), fmt.format(l), fmt.format(c), f"{v:.0f}", sp])


def export_mt5_gsr(
    *,
    gold_symbol: str,
    silver_symbol: str,
    out_dir: Path,
    min_days_override: int = 0,
) -> dict[str, Any]:
    try:
        import MetaTrader5 as mt5
    except ImportError as exc:
        raise SystemExit("MetaTrader5 Python package is required on the local MT5 host") from exc

    if not mt5.initialize():
        raise SystemExit(f"MetaTrader5 initialize() failed: {mt5.last_error()}")

    try:
        term = mt5.terminal_info()
        acct = mt5.account_info()
        now_utc = datetime.now(timezone.utc)
        out_dir.mkdir(parents=True, exist_ok=True)

        legs_meta: dict[str, dict[str, Any]] = {}
        rows_by_leg_tf: dict[tuple[str, str], list[tuple[int, float, float, float, float, float, int]]] = {}

        for canonical_leg, broker_sym in (("XAUUSD", gold_symbol), ("XAGUSD", silver_symbol)):
            if not mt5.symbol_select(broker_sym, True):
                raise SystemExit(f"Failed to select MT5 symbol {broker_sym!r}: {mt5.last_error()}")
            si = mt5.symbol_info(broker_sym)
            if si is None:
                raise SystemExit(f"mt5.symbol_info({broker_sym!r}) returned None")

            point = float(si.point)
            digits = int(si.digits)
            mid_px = 0.5 * (float(si.bid) + float(si.ask)) if (si.bid > 0 and si.ask > 0) else 0.0
            legs_meta[canonical_leg] = {
                "broker_symbol": broker_sym,
                "digits": digits,
                "point": point,
                "contract_size": float(si.trade_contract_size),
                "swap_mode": int(si.swap_mode),
                "swap_long": float(si.swap_long),
                "swap_short": float(si.swap_short),
                "swap_rollover3days": int(si.swap_rollover3days),
                "snapshot_bid": float(si.bid),
                "snapshot_ask": float(si.ask),
                "snapshot_spread_pts": int(si.spread),
                "snapshot_spread_bps_rt": round((int(si.spread) * point / mid_px) * 10_000.0, 3) if mid_px > 0 else 0.0,
                "timeframes": {},
            }

            for tf_name, tf_attr, default_days, chunk_days in TF_FETCH_SPECS:
                tf_const = getattr(mt5, tf_attr)
                target_days = max(default_days, int(min_days_override)) if min_days_override > 0 else default_days
                start_utc = now_utc - timedelta(days=target_days)
                rows = _fetch_mt5_rates_paginated(mt5, broker_sym, tf_const, start_utc, now_utc, chunk_days)
                if not rows:
                    print(f"[WARN] {broker_sym} {tf_name}: 0 bars returned", file=sys.stderr)
                    continue
                rows_by_leg_tf[(canonical_leg, tf_name)] = rows
                csv_path = out_dir / f"{canonical_leg}_{tf_name}.csv"
                _write_csv(csv_path, rows, digits)

                spreads = [r[6] for r in rows]
                med_sp = float(statistics.median(spreads))
                med_close = float(statistics.median([r[4] for r in rows]))
                legs_meta[canonical_leg]["timeframes"][tf_name] = {
                    "file": csv_path.name,
                    "bars": len(rows),
                    "first_utc": datetime.fromtimestamp(rows[0][0] / 1000, tz=timezone.utc).isoformat().replace("+00:00", "Z"),
                    "last_utc": datetime.fromtimestamp(rows[-1][0] / 1000, tz=timezone.utc).isoformat().replace("+00:00", "Z"),
                    "median_spread_pts": med_sp,
                    "median_spread_bps_rt": round((med_sp * point / med_close) * 10_000.0, 3) if med_close > 0 else 0.0,
                }
                print(
                    f"Exported {canonical_leg} ({broker_sym}) {tf_name:>3}: {len(rows):>7,} bars | "
                    f"{legs_meta[canonical_leg]['timeframes'][tf_name]['first_utc'][:10]} -> "
                    f"{legs_meta[canonical_leg]['timeframes'][tf_name]['last_utc'][:10]} | "
                    f"med_spread={med_sp:.1f} pts ({legs_meta[canonical_leg]['timeframes'][tf_name]['median_spread_bps_rt']:.2f} bps RT)"
                )

        overlap_summary: dict[str, dict[str, Any]] = {}
        for tf_name, _a, _d, _c in TF_FETCH_SPECS:
            xau_rows = rows_by_leg_tf.get(("XAUUSD", tf_name), [])
            xag_rows = rows_by_leg_tf.get(("XAGUSD", tf_name), [])
            if not xau_rows or not xag_rows:
                continue
            t_xau = {r[0] for r in xau_rows}
            t_xag = {r[0] for r in xag_rows}
            common = sorted(t_xau & t_xag)
            if common:
                span_days = round((common[-1] - common[0]) / 86_400_000.0, 1)
                overlap_summary[tf_name] = {
                    "common_bars": len(common),
                    "xau_bars": len(xau_rows),
                    "xag_bars": len(xag_rows),
                    "overlap_pct": round(len(common) / max(1, min(len(xau_rows), len(xag_rows))) * 100.0, 2),
                    "first_common_utc": datetime.fromtimestamp(common[0] / 1000, tz=timezone.utc).isoformat().replace("+00:00", "Z"),
                    "last_common_utc": datetime.fromtimestamp(common[-1] / 1000, tz=timezone.utc).isoformat().replace("+00:00", "Z"),
                    "span_days": span_days,
                }

        specs_doc: dict[str, Any] = {
            "schema_version": "1.0",
            "dataset_id": "mt5_gsr_valetax_v1",
            "exported_at_utc": now_utc.replace(microsecond=0).isoformat().replace("+00:00", "Z"),
            "source_broker": {
                "server": str(getattr(acct, "server", "UNKNOWN")),
                "company": str(getattr(acct, "company", getattr(term, "company", "UNKNOWN"))),
                "currency": str(getattr(acct, "currency", "USD")),
                "terminal_maxbars": int(getattr(term, "maxbars", 0)),
            },
            "pair_symbol": "GSR",
            "leg_a": "XAUUSD",
            "leg_b": "XAGUSD",
            "legs": legs_meta,
            "overlap_by_timeframe": overlap_summary,
            "notes": (
                "Real Valetax MT5 broker OHLCV + per-bar spread points + swap rates. "
                "Inner-join timestamps only (never forward-fill a missing leg). "
                "To extend M1/M5 beyond terminal_maxbars, set MT5 Tools->Options->Charts->Max bars in chart=Unlimited and re-run."
            ),
        }
        specs_path = out_dir / "broker_specs.json"
        specs_path.write_text(json.dumps(specs_doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
        print(f"Wrote broker metadata: {specs_path}")
        return specs_doc
    finally:
        mt5.shutdown()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Export Valetax MT5 XAUUSD + XAGUSD dataset for GSR Pairs Alpha Mining.")
    parser.add_argument("--gold-symbol", default="XAUUSD.vxc")
    parser.add_argument("--silver-symbol", default="XAGUSD.vxc")
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR)
    parser.add_argument("--min-days", type=int, default=0, help="Optional floor on requested lookback days.")
    args = parser.parse_args(argv)
    export_mt5_gsr(
        gold_symbol=args.gold_symbol,
        silver_symbol=args.silver_symbol,
        out_dir=args.out_dir,
        min_days_override=args.min_days,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
