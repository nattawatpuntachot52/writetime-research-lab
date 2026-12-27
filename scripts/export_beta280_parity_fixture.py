#!/usr/bin/env python3
"""Export Beta-280 component parity fixture for the Rust trading-core.

Feeds real Binance Vision ETHUSDT 1m bars through the Python reference providers of
model `beta_280_tf30m_rsi_trend_28_50_50_ewma_logret_30_3_5_1_6_0_1_1_4`:

- signal  : tf30m:rsi_trend_28_50_50          (RsiRegimeSignal via TimeframeSignalAdapter)
- spacing : ewma_logret_30_3.5_1.6_0.1_1.4    (EwmaAsymmetricSpacing)
- size    : size_prog_0.01_0.05               (DepthProgressiveSize; plus a short-lookback
                                               variant so rolling-high eviction is exercised)

and records per-bar expected outputs to `rust/fixtures/beta280_parity_v1.json`.

Usage:
    python scripts/export_beta280_parity_fixture.py [--start 2026-11-01] [--days 4]
"""

from __future__ import annotations

import argparse
import json
import sys
from datetime import date, timedelta
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO_ROOT / "python"))

from alpha_mining.research.kline_loader import fetch_binance_vision_klines  # noqa: E402
from alpha_mining.strategy.lgb154 import (  # noqa: E402
    DepthProgressiveSize,
    create_signal_provider,
    create_size_provider,
    create_spacing_provider,
)

SIGNAL_SPEC = "tf30m:rsi_trend_28_50_50"
SPACING_SPEC = "ewma_logret_30_3.5_1.6_0.1_1.4"
SIZE_SPEC = "size_prog_0.01_0.05"
SHORT_LOOKBACK = 1440
LEVEL_FACTORS = (1.0, 0.85, 0.60)
INV_RATIOS = (0.0, 0.35)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--start", default="2026-11-01")
    ap.add_argument("--days", type=int, default=4)
    ap.add_argument("--cache-dir", type=Path, default=REPO_ROOT / "data" / "cache" / "binance_vision")
    ap.add_argument("--out", type=Path, default=REPO_ROOT / "rust" / "fixtures" / "beta280_parity_v1.json")
    args = ap.parse_args()

    start = date.fromisoformat(args.start)
    end = start + timedelta(days=args.days - 1)
    bars, _ = fetch_binance_vision_klines(
        symbol="ETHUSDT", interval="1m", market="um", start_date=start, end_date=end, cache_dir=args.cache_dir
    )

    sig = create_signal_provider(SIGNAL_SPEC)
    sp = create_spacing_provider(SPACING_SPEC)
    sz = create_size_provider(SIZE_SPEC)
    sz_short = DepthProgressiveSize(0.01, 0.05, 1.15, lookback_bars=SHORT_LOOKBACK)
    for p in (sig, sp, sz, sz_short):
        p.reset()

    rows = []
    for b in bars:
        s = sig.on_closed_bar(b)
        sp.on_closed_bar(b)
        sz.on_closed_bar(b)
        sz_short.on_closed_bar(b)
        size_cases = []
        for f in LEVEL_FACTORS:
            lvl = b.close * f
            for inv in INV_RATIOS:
                size_cases.append(
                    [
                        lvl,
                        inv,
                        sz.compute_order_qty(level_price=lvl, zone_high=5000.0, zone_low=500.0, inventory_ratio=inv),
                        sz_short.compute_order_qty(
                            level_price=lvl, zone_high=5000.0, zone_low=500.0, inventory_ratio=inv
                        ),
                    ]
                )
        rows.append(
            {
                "t": b.open_time_ms,
                "o": b.open,
                "h": b.high,
                "l": b.low,
                "c": b.close,
                "v": b.volume,
                "ct": b.close_time_ms,
                "sig": int(s),
                "spacing": sp.current_spacing_pct(0.0),
                "size": size_cases,
            }
        )

    fixture = {
        "schema_version": "1.0",
        "model_id": "beta_280_tf30m_rsi_trend_28_50_50_ewma_logret_30_3_5_1_6_0_1_1_4",
        "source": f"binance_vision um ETHUSDT 1m {start.isoformat()}..{end.isoformat()}",
        "signal_spec": SIGNAL_SPEC,
        "spacing_spec": SPACING_SPEC,
        "size_spec": SIZE_SPEC,
        "short_lookback_bars": SHORT_LOOKBACK,
        "bars": rows,
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(fixture, separators=(",", ":")), encoding="utf-8")
    n_sig = {k: sum(1 for r in rows if r["sig"] == k) for k in (-1, 0, 1)}
    print(f"wrote {args.out} bars={len(rows)} sig_counts={n_sig}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
