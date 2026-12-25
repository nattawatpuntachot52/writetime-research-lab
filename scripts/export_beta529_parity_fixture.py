#!/usr/bin/env python3
"""Export Beta-529 component parity fixture for the Rust trading-core.

Model `beta_529_tf5m_ema_13_55_inv_convex_0_3_3_2_4_5_0_3_2_0_net_decay`:

- signal  : tf5m:ema_13_55                       (EmaCrossSignal via TimeframeSignalAdapter)
- spacing : inv_convex_0.3_3.2_4.5_0.3_2.0       (InventoryConvexSpacing over LogReturnVolSpacing(60))
- tp      : net_decay_1.5_0.30_36                (DynamicTpPolicy time-decay)
- size    : size_prog_0.015_0.05                 (DepthProgressiveSize)

Writes per-bar expected outputs to `rust/fixtures/beta529_parity_v1.json`. Uses > 8192 bars so the
LogReturnVolSpacing periodic re-summation path (CPython compensated `sum`) is exercised.

Usage:
    python scripts/export_beta529_parity_fixture.py [--start 2026-11-01] [--days 9]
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
    create_signal_provider,
    create_size_provider,
    create_spacing_provider,
    create_tp_policy,
)

SIGNAL_SPEC = "tf5m:ema_13_55"
SPACING_SPEC = "inv_convex_0.3_3.2_4.5_0.3_2.0"
TP_SPEC = "net_decay_1.5_0.30_36"
SIZE_SPEC = "size_prog_0.015_0.05"
INV_RATIOS = (0.0, 0.5, 1.0)
HOLD_HOURS = (0.0, 0.5, 8.0, 36.0, 72.0, 168.0, 720.0)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--start", default="2026-11-01")
    ap.add_argument("--days", type=int, default=9)
    ap.add_argument("--cache-dir", type=Path, default=REPO_ROOT / "data" / "cache" / "binance_vision")
    ap.add_argument("--out", type=Path, default=REPO_ROOT / "rust" / "fixtures" / "beta529_parity_v1.json")
    args = ap.parse_args()

    start = date.fromisoformat(args.start)
    end = start + timedelta(days=args.days - 1)
    bars, _ = fetch_binance_vision_klines(
        symbol="ETHUSDT", interval="1m", market="um", start_date=start, end_date=end, cache_dir=args.cache_dir
    )
    sig = create_signal_provider(SIGNAL_SPEC)
    sp = create_spacing_provider(SPACING_SPEC)
    sz = create_size_provider(SIZE_SPEC)
    tp = create_tp_policy(TP_SPEC)
    for p in (sig, sp, sz):
        p.reset()

    rows = []
    for b in bars:
        s = sig.on_closed_bar(b)
        sp.on_closed_bar(b)
        sz.on_closed_bar(b)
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
                "spacing": [sp.current_spacing_pct(r) for r in INV_RATIOS],
                "size": [
                    sz.compute_order_qty(level_price=b.close, zone_high=5000.0, zone_low=500.0, inventory_ratio=0.0),
                    sz.compute_order_qty(
                        level_price=b.close * 0.8, zone_high=5000.0, zone_low=500.0, inventory_ratio=0.3
                    ),
                ],
            }
        )

    tp_cases = []
    for spacing_pct in (0.3, 0.7, 2.0):
        for inv in INV_RATIOS:
            for h in HOLD_HOURS:
                tp_cases.append([spacing_pct, inv, h, tp.target_net_pct(spacing_pct, inv, hold_hours=h)])

    fixture = {
        "schema_version": "1.0",
        "model_id": "beta_529_tf5m_ema_13_55_inv_convex_0_3_3_2_4_5_0_3_2_0_net_decay",
        "source": f"binance_vision um ETHUSDT 1m {start.isoformat()}..{end.isoformat()}",
        "signal_spec": SIGNAL_SPEC,
        "spacing_spec": SPACING_SPEC,
        "tp_spec": TP_SPEC,
        "size_spec": SIZE_SPEC,
        "inv_ratios": list(INV_RATIOS),
        "bars": rows,
        "tp_cases": tp_cases,
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(fixture, separators=(",", ":")), encoding="utf-8")
    n_sig = {k: sum(1 for r in rows if r["sig"] == k) for k in (-1, 0, 1)}
    print(f"wrote {args.out} bars={len(rows)} tp_cases={len(tp_cases)} sig_counts={n_sig}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
