"""Unit, causality, and 2-round CLI integration tests for the Daily Alpha Mining Factory."""

from __future__ import annotations

import json
import contextlib
import importlib.util
import io
import math
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
PYTHON_SRC = REPO_ROOT / "python"
if str(PYTHON_SRC) not in sys.path:
    sys.path.insert(0, str(PYTHON_SRC))

from alpha_mining.research.alpha_backtest import AlphaBacktestOptions, run_alpha_backtest  # noqa: E402
from alpha_mining.research.alpha_data import resample_bars  # noqa: E402
from alpha_mining.research.alpha_signals import FAMILIES, Series, TIMEFRAME_MS, build_positions  # noqa: E402
from alpha_mining.research.alpha_spec import parse_spec  # noqa: E402
from alpha_mining.research.alpha_store import AlphaModelStore  # noqa: E402
from alpha_mining.strategy.lgb154 import Bar  # noqa: E402


def _make_series(n: int = 320, tf: str = "1h", seed_amp: float = 40.0) -> Series:
    tf_ms = TIMEFRAME_MS[tf]
    t0 = 1_704_067_200_000  # 2024-01-01T00:00:00Z
    ts, os_, hs, ls, cs = [], [], [], [], []
    prev = 2000.0
    for i in range(n):
        nxt = 2000.0 + seed_amp * math.sin(i / 7.0) + 18.0 * math.cos(i / 19.0) + 0.35 * i
        hi = max(prev, nxt) + 6.0 + 3.0 * abs(math.sin(i))
        lo = min(prev, nxt) - 6.0 - 3.0 * abs(math.cos(i))
        ts.append(t0 + i * tf_ms)
        os_.append(prev)
        hs.append(hi)
        ls.append(lo)
        cs.append(nxt)
        prev = nxt
    return Series(tuple(ts), tuple(os_), tuple(hs), tuple(ls), tuple(cs), tf_ms)


SAMPLE_PARAMS: dict[str, dict] = {
    "momentum_roc": {"lookback": 14},
    "ma_cross": {"ma": "ema", "fast": 5, "slow": 20},
    "heiken_ma_cross": {"ma": "sma", "fast": 8, "slow": 21, "block_entry_weekdays": [3]},
    "donchian_breakout": {"entry": 20, "exit": 10, "atr_period": 14, "squeeze_ratio": 1.1},
    "session_time": {"start_hour_utc": 20, "end_hour_utc": 4, "mode": "long_inside"},
    "impulse_efficiency": {"k": 3, "w": 20, "z_threshold": 1.2, "er_threshold": 0.6, "hold_bars": 8},
    "ibs_reversion": {"low_threshold": 0.25, "high_threshold": 0.75, "exit_long": 0.65, "trend_sma": 50, "max_hold": 6},
    "rsi_reversion": {"period": 14, "buy_below": 35, "sell_above": 65, "exit_long": 50, "exit_short": 50},
    "rsi_regime": {"period": 14, "upper": 55, "mid": 50, "lower": 45},
    "bollinger_reversion": {"period": 20, "k": 1.8, "exit_z": 0.0},
    "vol_expansion_breakout": {"atr_period": 14, "k_atr": 1.2, "hold_bars": 6},
    "asia_range_breakout": {"range_start_hour_utc": 0, "range_end_hour_utc": 7, "eod_hour_utc": 20},
    "calendar_turn": {"days_of_month": [[1, 10]], "side": "long"},
    "hurst_variance_regime": {"lag_q": 4, "window": 36, "vr_band": 0.12, "z_entry": 1.6},
    "vwap_volume_dislocation": {"window": 24, "z_vwap": 1.6, "vol_mult": 1.2, "mode": "absorption_reversion", "max_hold": 8},
    "liquidity_sweep_reversal": {"lookback": 20, "min_wick_ratio": 0.25, "hold_bars": 6},
    "kalman_efficiency_trend": {"er_period": 16, "slope_bars": 4, "slope_atr_thresh": 0.3, "fast": 3, "slow": 30},
    "asymmetric_semivariance": {"window": 36, "skew_thresh": 0.25, "mode": "momentum"},
    "compositional_signal": {
        "gate_family": "kalman_efficiency_trend",
        "gate_params": {"er_period": 16, "slope_bars": 4, "slope_atr_thresh": 0.25},
        "entry_family": "liquidity_sweep_reversal",
        "entry_params": {"lookback": 20, "min_wick_ratio": 0.25, "hold_bars": 6},
        "combine": "dip_in_regime",
    },
    "kinematic_jerk_momentum": {"vel_period": 8, "acc_period": 5, "atr_period": 14, "v_thresh": 0.12},
    "damped_oscillator_reversion": {"eq_period": 24, "atr_period": 14, "k": 1.0, "damping": 1.5, "z_entry": 1.5},
    "thermo_entropy_regime": {"window": 30, "entropy_max": 1.25, "drift_min": 0.15},
    "fluid_reynolds_breakout": {"fast": 8, "slow": 28, "visc_period": 20, "re_crit": 0.35},
    "symbolic_gp": {"dna": "add-wick_4-tanh-ret_8", "entry_th": 0.35, "exit_th": 0.10, "max_hold": 18},
    "intraday_orb": {
        "orb_start_hour_utc": 7,
        "orb_start_min_utc": 0,
        "orb_minutes": 60,
        "eod_hour_utc": 20,
        "buffer_frac": 0.0,
        "max_range_pct": 0.0,
        "mode": "breakout",
        "max_trades_per_day": 1,
    },
    "daily_anchored_vwap": {
        "anchor_hour_utc": 0,
        "session_start_hour_utc": 7,
        "eod_hour_utc": 21,
        "z_entry": 1.5,
        "z_exit": 0.2,
        "min_bars": 4,
        "max_hold": 12,
        "mode": "mean_reversion",
    },
    "session_gated_reversal": {
        "start_hour_utc": 7,
        "end_hour_utc": 20,
        "rsi_period": 8,
        "oversold": 30.0,
        "overbought": 70.0,
        "exit_mid": 50.0,
        "ibs_confirm": 0.35,
        "hold_bars": 10,
    },
    "prev_day_hl_intraday": {
        "session_start_hour_utc": 7,
        "eod_hour_utc": 21,
        "mode": "sweep_fade",
        "hold_bars": 12,
        "max_trades_per_day": 2,
    },
    "intraday_squeeze_breakout": {
        "session_start_hour_utc": 6,
        "eod_hour_utc": 21,
        "bb_period": 16,
        "bb_k": 1.8,
        "kc_mult": 1.5,
        "vol_mult": 1.1,
        "hold_bars": 12,
    },
    "intraday_cvd_imbalance": {
        "anchor_hour_utc": 0,
        "session_start_hour_utc": 7,
        "eod_hour_utc": 21,
        "lookback": 12,
        "z_thresh": 1.2,
        "hold_bars": 10,
        "mode": "trend",
    },
    "overnight_gap_intraday": {
        "ref_hour_utc": 20,
        "open_hour_utc": 7,
        "eod_hour_utc": 20,
        "min_drift_pct": 0.25,
        "max_drift_pct": 5.0,
        "max_hold": 12,
        "mode": "fade",
    },
    "gsr_zscore_reversion": {
        "window": 48,
        "z_entry": 1.8,
        "z_exit": 0.2,
        "z_stop": 3.5,
        "trend_window": 96,
        "hedge_mode": "vol_parity",
        "hedge_window": 48,
    },
    "gsr_ou_halflife": {
        "window": 60,
        "z_entry": 1.8,
        "z_exit": 0.2,
        "min_halflife": 2.0,
        "max_halflife": 45.0,
        "hedge_mode": "ols_beta",
        "hedge_window": 60,
    },
    "gsr_kalman_spread": {
        "q_noise": 0.0001,
        "r_noise": 0.01,
        "z_entry": 1.8,
        "z_exit": 0.2,
        "mode": "reversion",
        "hedge_mode": "dollar_neutral",
    },
    "gsr_ratio_trend": {
        "fast": 10,
        "slow": 36,
        "er_period": 16,
        "er_min": 0.2,
        "band_z": 0.1,
        "hedge_mode": "vol_parity",
    },
}


class TestAlphaCausalityAndBacktest(unittest.TestCase):
    def test_every_signal_family_is_strictly_causal(self) -> None:
        self.assertEqual(set(SAMPLE_PARAMS.keys()), set(FAMILIES.keys()))
        full = _make_series(260, tf="1h")
        cut = 170
        prefix = full.truncate(cut)
        for fam, params in SAMPLE_PARAMS.items():
            sig_full = build_positions(full, fam, params, "long_short")
            sig_pref = build_positions(prefix, fam, params, "long_short")
            self.assertEqual(
                sig_full[:cut],
                sig_pref,
                f"lookahead detected in family {fam!r}: truncating future bars altered past signals",
            )

    def test_backtest_sl_priority_no_immediate_reentry_and_cost_drag(self) -> None:
        # Construct 60 bars where bar 10 has both SL and TP hit intrabar after entering long at bar 10 open.
        tf_ms = TIMEFRAME_MS["1h"]
        t0 = 1_704_067_200_000
        ts, os_, hs, ls, cs = [], [], [], [], []
        for i in range(60):
            ts.append(t0 + i * tf_ms)
            if i == 10:
                os_.append(100.0)
                hs.append(105.0)  # +5% would hit 2% TP
                ls.append(95.0)   # -5% would hit 2% SL -> SL must win conservatively
                cs.append(102.0)
            else:
                os_.append(100.0)
                hs.append(100.5)
                ls.append(99.5)
                cs.append(100.0)
        ser = Series(tuple(ts), tuple(os_), tuple(hs), tuple(ls), tuple(cs), tf_ms)
        # Desired stays +1 from bar 9 through bar 20: after SL at bar 10, must NOT re-enter while desired stays +1.
        desired = [1 if 9 <= i <= 20 else 0 for i in range(60)]

        res_sl = run_alpha_backtest(
            ser,
            desired,
            AlphaBacktestOptions(cost_bps_per_side=0.0, sl_pct=2.0, tp_pct=2.0),
            symbol="XAUUSD",
            timeframe="1h",
            direction="long_only",
        )
        self.assertEqual(res_sl.metrics["trades"], 1, "must not re-enter on unchanged signal after SL")
        self.assertAlmostEqual(res_sl.metrics["total_return_pct"], -2.0, places=3)

        # Higher cost must strictly lower ending return when trades occur.
        ser_trend = _make_series(220, tf="1h")
        des_trend = build_positions(ser_trend, "momentum_roc", {"lookback": 10}, "long_short")
        r_low = run_alpha_backtest(ser_trend, des_trend, AlphaBacktestOptions(cost_bps_per_side=1.0))
        r_high = run_alpha_backtest(ser_trend, des_trend, AlphaBacktestOptions(cost_bps_per_side=20.0))
        self.assertGreater(r_low.metrics["total_return_pct"], r_high.metrics["total_return_pct"])
        # Default options run pure Full Backtest (no IS/OOS split)
        self.assertEqual(r_low.metrics["oos_fraction"], 0.0)
        self.assertEqual(r_low.metrics["oos_days"], 0)
        self.assertEqual(r_low.daily_series["oos_start_index"], 0)
        self.assertEqual(r_low.metrics["oos_sharpe_ann"], r_low.metrics["sharpe_daily_ann"])
        self.assertEqual(r_low.metrics["oos_return_pct"], r_low.metrics["total_return_pct"])

    def test_resample_bars_causal_aggregation(self) -> None:
        t0 = 1_704_067_200_000
        bars_1m = [
            Bar(open_time_ms=t0 + i * 60_000, open=100.0 + i, high=102.0 + i, low=99.0 + i, close=101.0 + i, volume=2.0)
            for i in range(30)
        ]
        bars_15m = resample_bars(bars_1m, TIMEFRAME_MS["15m"])
        self.assertEqual(len(bars_15m), 2)
        self.assertEqual(bars_15m[0].open_time_ms, t0)
        self.assertEqual(bars_15m[0].open, 100.0)
        self.assertEqual(bars_15m[0].high, 102.0 + 14)
        self.assertEqual(bars_15m[0].low, 99.0)
        self.assertEqual(bars_15m[0].close, 101.0 + 14)
        self.assertAlmostEqual(bars_15m[0].volume, 30.0)
        self.assertEqual(bars_15m[1].open_time_ms, t0 + 15 * 60_000)


class TestAlphaQueueAndTwoRoundCLI(unittest.TestCase):
    def test_daily_queue_config_has_140_unique_multi_tf_candidates(self) -> None:
        qpath = REPO_ROOT / "config" / "alpha_mining" / "daily_queue.json"
        self.assertTrue(qpath.is_file())
        q = json.loads(qpath.read_text(encoding="utf-8"))
        self.assertEqual(q["models_per_day"], 120)
        self.assertEqual(q["models_per_symbol_per_day"], 40)
        self.assertEqual(q["models_per_round"], 30)
        self.assertEqual(q["models_per_symbol_per_round"], 10)
        self.assertEqual(q["rounds_per_day"], 4)
        self.assertEqual(q["symbols"], ["XAUUSD", "ETHUSDT", "NASDAQ"])

        cands = q["candidates"]
        self.assertGreaterEqual(len(cands), 140)
        seen_keys: set[str] = set()
        by_sym: dict[str, int] = {}
        tfs: set[str] = set()
        for raw in cands:
            spec = parse_spec(raw)
            k = spec.key()
            self.assertNotIn(k, seen_keys, f"duplicate spec in alpha daily_queue.json: {raw}")
            seen_keys.add(k)
            by_sym[spec.symbol] = by_sym.get(spec.symbol, 0) + 1
            tfs.add(spec.timeframe)
        self.assertGreaterEqual(by_sym.get("XAUUSD", 0), 70)
        self.assertGreaterEqual(by_sym.get("ETHUSDT", 0), 70)
        self.assertTrue({"5m", "15m", "30m", "1h", "4h", "1d"}.issubset(tfs))

        # next-batch picks exactly 5 XAUUSD + 5 ETHUSDT on an empty store.
        with tempfile.TemporaryDirectory() as tmp:
            proc = subprocess.run(
                [
                    sys.executable,
                    str(REPO_ROOT / "scripts" / "alpha_mining.py"),
                    "--store-dir",
                    str(Path(tmp) / "alpha_store"),
                    "next-batch",
                    "--queue-file",
                    str(qpath),
                    "--per-symbol",
                    "5",
                    "--json",
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr)
            nb = json.loads(proc.stdout)
            self.assertEqual(nb["count"], 15)
            self.assertEqual(nb["by_symbol"], {"XAUUSD": 5, "ETHUSDT": 5, "NASDAQ": 5})

    def test_two_rounds_accumulate_on_same_date_and_render_offline_dashboard(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            local_dir = tmp_path / "data"
            local_dir.mkdir()
            t0 = 1_704_067_200_000
            # Write synthetic 1h and 15m CSVs for both XAUUSD and ETHUSDT (300 bars each)
            for sym, base in (("XAUUSD", 2300.0), ("ETHUSDT", 3000.0)):
                for tf in ("15m", "30m", "1h", "4h"):
                    tf_ms = TIMEFRAME_MS[tf]
                    lines = ["open_time_ms,open,high,low,close,volume"]
                    prev = base
                    for i in range(300):
                        nxt = base + 80.0 * math.sin(i / 9.0) + 0.6 * i
                        hi = max(prev, nxt) + 10.0
                        lo = min(prev, nxt) - 10.0
                        lines.append(f"{t0 + i * tf_ms},{prev:.4f},{hi:.4f},{lo:.4f},{nxt:.4f},100.0")
                        prev = nxt
                    (local_dir / f"{sym}_{tf}.csv").write_text("\n".join(lines) + "\n", encoding="utf-8")

            mini_queue = tmp_path / "mini_queue.json"
            mini_queue.write_text(
                json.dumps(
                    {
                        "models_per_symbol_per_round": 2,
                        "candidates": [
                            {"symbol": "XAUUSD", "timeframe": "1h", "family": "momentum_roc", "params": {"lookback": 14}, "direction": "long_only", "hypothesis": "x1"},
                            {"symbol": "XAUUSD", "timeframe": "15m", "family": "heiken_ma_cross", "params": {"ma": "sma", "fast": 12, "slow": 26}, "direction": "long_only", "hypothesis": "x2"},
                            {"symbol": "ETHUSDT", "timeframe": "1h", "family": "momentum_roc", "params": {"lookback": 14}, "direction": "long_only", "hypothesis": "e1"},
                            {"symbol": "ETHUSDT", "timeframe": "30m", "family": "donchian_breakout", "params": {"entry": 20, "exit": 10}, "direction": "long_short", "hypothesis": "e2"},
                            {"symbol": "XAUUSD", "timeframe": "4h", "family": "ma_cross", "params": {"ma": "ema", "fast": 5, "slow": 20}, "direction": "long_short", "hypothesis": "x3"},
                            {"symbol": "XAUUSD", "timeframe": "30m", "family": "rsi_regime", "params": {"period": 14, "upper": 55, "mid": 50, "lower": 45}, "direction": "long_only", "hypothesis": "x4"},
                            {"symbol": "ETHUSDT", "timeframe": "4h", "family": "ma_cross", "params": {"ma": "ema", "fast": 5, "slow": 20}, "direction": "long_short", "hypothesis": "e3"},
                            {"symbol": "ETHUSDT", "timeframe": "15m", "family": "ibs_reversion", "params": {"low_threshold": 0.2, "high_threshold": 0.8, "exit_long": 0.7, "max_hold": 5}, "direction": "long_only", "hypothesis": "e4"},
                        ],
                    }
                ),
                encoding="utf-8",
            )

            store_dir = tmp_path / "alpha_mining"
            cli = [
                sys.executable,
                str(REPO_ROOT / "scripts" / "alpha_mining.py"),
                "--store-dir",
                str(store_dir),
                "run-daily",
                "--date",
                "2026-11-24",
                "--queue-file",
                str(mini_queue),
                "--per-symbol",
                "2",
                "--symbols",
                "XAUUSD,ETHUSDT",
                "--local-dir",
                str(local_dir),
                "--min-trades",
                "1",
            ]
            r1 = subprocess.run(cli, capture_output=True, text=True, check=False)
            self.assertEqual(r1.returncode, 0, r1.stderr)
            b1 = json.loads((store_dir / "daily" / "2026-11-24" / "batch.json").read_text(encoding="utf-8"))
            self.assertEqual(b1["model_count"], 4)
            self.assertEqual(b1["rounds"], [1])

            r2 = subprocess.run(cli, capture_output=True, text=True, check=False)
            self.assertEqual(r2.returncode, 0, r2.stderr)
            b2 = json.loads((store_dir / "daily" / "2026-11-24" / "batch.json").read_text(encoding="utf-8"))
            self.assertEqual(b2["model_count"], 8, "Round 2 must accumulate into Round 1")
            self.assertEqual(b2["rounds"], [1, 2])
            syms = [m["symbol"] for m in b2["models"]]
            self.assertEqual(syms.count("XAUUSD"), 4)
            self.assertEqual(syms.count("ETHUSDT"), 4)

            # Offline zero-CDN verification
            dash_html = (store_dir / "daily" / "2026-11-24" / "dashboard.html").read_text(encoding="utf-8")
            hub_html = (store_dir / "index.html").read_text(encoding="utf-8")
            for text in (dash_html, hub_html):
                self.assertNotIn("https://", text)
                self.assertNotIn("http://", text)
            self.assertIn("alpha_001_xauusd", dash_html)
            self.assertIn("alpha_008_ethusdt", dash_html)
            self.assertIn("rank-panels", dash_html)
            self.assertIn("drawRankPanels", dash_html)

            # Ranking board records N_trials=8 and DSR
            store = AlphaModelStore(store_dir)
            ranking = json.loads(store.ranking_path.read_text(encoding="utf-8"))
            self.assertEqual(ranking["total_trials"], 8)
            self.assertIn("top_ranked_by_symbol", ranking)

            # Explicit --max-rounds 2 refuses a 3rd round; default (4 rounds/day) allows rounds 1-4 and skips round 5.
            r3_cap2 = subprocess.run(cli + ["--max-rounds", "2"], capture_output=True, text=True, check=False)
            self.assertEqual(r3_cap2.returncode, 0, r3_cap2.stderr)
            self.assertIn("nothing to mine", r3_cap2.stdout)

            store4 = tmp_path / "alpha_mining_4r"
            cli4 = [
                sys.executable,
                str(REPO_ROOT / "scripts" / "alpha_mining.py"),
                "--store-dir",
                str(store4),
                "run-daily",
                "--date",
                "2026-11-25",
                "--queue-file",
                str(mini_queue),
                "--per-symbol",
                "1",
                "--symbols",
                "XAUUSD,ETHUSDT",
                "--local-dir",
                str(local_dir),
                "--min-trades",
                "1",
            ]
            for expected_round in (1, 2, 3, 4):
                rx = subprocess.run(cli4, capture_output=True, text=True, check=False)
                self.assertEqual(rx.returncode, 0, rx.stderr)
                bx = json.loads((store4 / "daily" / "2026-11-25" / "batch.json").read_text(encoding="utf-8"))
                self.assertEqual(bx["rounds"], list(range(1, expected_round + 1)))
                self.assertEqual(bx["model_count"], expected_round * 2)

            r5 = subprocess.run(cli4, capture_output=True, text=True, check=False)
            self.assertEqual(r5.returncode, 0, r5.stderr)
            self.assertIn("nothing to mine", r5.stdout)

    def test_autonomous_signal_only_innovation_when_queue_exhausted(self) -> None:
        from alpha_mining.research.alpha_innovator import generate_novel_alpha_specs

        with tempfile.TemporaryDirectory() as tmp:
            store = AlphaModelStore(Path(tmp) / "store")
            batch1 = generate_novel_alpha_specs(store, "ETHUSDT", 12)
            self.assertEqual(len(batch1), 12)
            keys1 = {s.key() for s in batch1}
            self.assertEqual(len(keys1), 12)
            for s in batch1:
                self.assertEqual(s.sl_pct, 0.0, "Alpha innovation must vary Signal only (sl_pct=0)")
                self.assertEqual(s.tp_pct, 0.0, "Alpha innovation must vary Signal only (tp_pct=0)")
                self.assertEqual(s.time_stop_bars, 0, "Alpha innovation must vary Signal only (time_stop_bars=0)")
            batch2 = generate_novel_alpha_specs(store, "ETHUSDT", 12, exclude_keys=keys1)
            self.assertEqual(len(batch2), 12)
            self.assertTrue(keys1.isdisjoint({s.key() for s in batch2}))

    def test_nasdaq_binance_qqqusdt_loader_and_min_start_date(self) -> None:
        import io
        import zipfile
        from datetime import date, datetime, timedelta, timezone
        from alpha_mining.research.alpha_data import load_asset_series

        def _make_month_zip(year: int, month: int) -> bytes:
            buf = io.BytesIO()
            d = date(year, month, 1)
            lines = ["open_time,open,high,low,close,volume,close_time,quote_volume,count,taker_buy_volume,taker_buy_quote_volume,ignore"]
            idx = 0
            while d.month == month:
                ot_ms = int(datetime(d.year, d.month, d.day, tzinfo=timezone.utc).timestamp() * 1000)
                o = 600.0 + idx * 0.4
                lines.append(f"{ot_ms},{o:.2f},{o+5:.2f},{o-4:.2f},{o+1:.2f},1234.0,{ot_ms+86399999},0,0,0,0,0")
                d += timedelta(days=1)
                idx += 1
            with zipfile.ZipFile(buf, "w", compression=zipfile.ZIP_DEFLATED) as zf:
                zf.writestr(f"QQQUSDT-1d-{year:04d}-{month:02d}.csv", "\n".join(lines))
            return buf.getvalue()

        with tempfile.TemporaryDirectory() as tmp:
            cache_dir = Path(tmp) / "cache"
            calls: list[str] = []

            def fake_transport(url: str, _timeout: float = 30.0) -> tuple[int, bytes]:
                calls.append(url)
                if "futures/um/monthly/klines/QQQUSDT/1d/QQQUSDT-1d-" in url:
                    ym = url.rsplit("QQQUSDT-1d-", 1)[1].split(".zip")[0]
                    y, m = (int(x) for x in ym.split("-"))
                    return 200, _make_month_zip(y, m)
                if "futures/um/daily/klines/QQQUSDT/1d/QQQUSDT-1d-" in url:
                    ymd = url.rsplit("QQQUSDT-1d-", 1)[1].split(".zip")[0]
                    y, m, d = (int(x) for x in ymd.split("-"))
                    ot_ms = int(datetime(y, m, d, tzinfo=timezone.utc).timestamp() * 1000)
                    buf = io.BytesIO()
                    csv_txt = f"open_time,open,high,low,close,volume,close_time\n{ot_ms},650.0,655.0,645.0,652.0,999.0,{ot_ms+86399999}\n"
                    with zipfile.ZipFile(buf, "w", compression=zipfile.ZIP_DEFLATED) as zf:
                        zf.writestr(f"QQQUSDT-1d-{ymd}.csv", csv_txt)
                    return 200, buf.getvalue()
                raise RuntimeError(f"unexpected URL {url}")

            s1d, meta = load_asset_series(
                "NASDAQ",
                "1d",
                end_date=date(2026, 11, 30),
                cache_dir=cache_dir,
                transport=fake_transport,
                max_workers=1,
            )
            self.assertGreaterEqual(len(s1d), 200)
            self.assertEqual(meta["asset"], "NASDAQ")
            self.assertEqual(meta["source"], "binance_vision:um:QQQUSDT")
            self.assertEqual(meta["cost_bps_per_side"], 5.0)
            self.assertTrue(meta["is_proxy"])
            self.assertTrue(calls)
            self.assertTrue(all("QQQUSDT" in u and "futures/um" in u for u in calls))
            self.assertFalse(any("2026-03" in u or "2025-" in u for u in calls), f"min_start_date clamp failed: {calls}")

            prev_calls = len(calls)
            s1d_cached, meta2 = load_asset_series(
                "NASDAQ",
                "1d",
                end_date=date(2026, 11, 30),
                cache_dir=cache_dir,
                transport=fake_transport,
                max_workers=1,
            )
            self.assertEqual(len(calls), prev_calls)
            self.assertEqual(meta2.get("downloaded_files"), 0)
            self.assertGreaterEqual(meta2.get("cached_files", 0), 1)
            self.assertEqual(len(s1d_cached), len(s1d))


class TestAlphaPassQuotaCLI(unittest.TestCase):
    """Exercise the workflow's queue + --require-gate-pass path offline."""

    def _run_quota(self, *, all_rejected: bool) -> None:
        module_spec = importlib.util.spec_from_file_location(
            "alpha_factory_cli", REPO_ROOT / "scripts" / "alpha_mining.py"
        )
        cli = importlib.util.module_from_spec(module_spec)
        module_spec.loader.exec_module(cli)
        symbols = ("XAUUSD", "ETHUSDT", "NASDAQ")
        # Each symbol has spare candidates: reaching one symbol's quota must
        # skip its remaining candidates without skipping another symbol.
        pass_attempt = {"XAUUSD": 2, "ETHUSDT": 1, "NASDAQ": 3}
        attempts = dict.fromkeys(symbols, 0)
        series = _make_series(320)

        def backtest(ser, desired, opt, **kwargs):
            result = run_alpha_backtest(ser, desired, opt, **kwargs)
            symbol = kwargs["symbol"]
            attempts[symbol] += 1
            # Keep the real AlphaResult contract, with controlled Full-Backtest gate metrics.
            is_pass = (not all_rejected) and attempts[symbol] == pass_attempt[symbol]
            result.metrics.update(
                liquidated=False,
                trades=30,
                max_drawdown_pct=50.0,
                total_return_pct=1.0 if is_pass else 0.0,
                sharpe_daily_ann=1.0 if is_pass else 0.0,
                oos_return_pct=1.0 if is_pass else 0.0,
                oos_sharpe_ann=1.0 if is_pass else 0.0,
            )
            return result

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            store_dir = root / "store"
            queue = root / "queue.json"
            queue.write_text(json.dumps({"candidates": [
                {"symbol": symbol, "timeframe": "1h", "family": "momentum_roc",
                 "params": {"lookback": lookback}, "direction": "long_only"}
                for symbol in symbols for lookback in range(5, 10)
            ]}), encoding="utf-8")
            with patch.object(cli, "load_asset_series", return_value=(series, {"source": "synthetic-test"})) as loader, \
                 patch.object(cli, "run_alpha_backtest", side_effect=backtest), \
                 contextlib.redirect_stdout(io.StringIO()):
                code = cli.main([
                    "--store-dir", str(store_dir), "run-daily",
                    "--date", "2026-12-03", "--queue-file", str(queue),
                    "--symbols", ",".join(symbols), "--per-symbol", "1",
                    "--round", "1", "--max-rounds", "3", "--require-gate-pass",
                    "--max-attempts-per-symbol", "2" if all_rejected else "4",
                    "--min-trades", "30", "--max-dd-gate", "50",
                ])
            self.assertEqual(code, 0)
            self.assertEqual(loader.call_count, 3, "Load each symbol/timeframe only once")
            self.assertEqual(attempts, dict.fromkeys(symbols, 2) if all_rejected else pass_attempt)
            batch_dir = store_dir / "daily" / "2026-12-03"
            batch = json.loads((batch_dir / "batch.json").read_text(encoding="utf-8"))
            self.assertEqual(batch["rounds"], [1])
            self.assertEqual(batch["model_count"], 6)
            self.assertEqual(len({m["model_id"] for m in batch["models"]}), 6)
            self.assertEqual(AlphaModelStore(store_dir).load_catalog()["total_trials"], 6)
            for symbol in symbols:
                rows = [m for m in batch["models"] if m["symbol"] == symbol]
                self.assertEqual(len(rows), attempts[symbol])
                self.assertEqual(sum(m["total_return_pct"] > 0 for m in rows), 0 if all_rejected else 1)
            self.assertTrue((batch_dir / "dashboard.html").is_file())
            self.assertTrue((batch_dir / "daily_summary.md").is_file())

    def test_queue_pass_quota_stops_per_symbol_and_preserves_rejects(self) -> None:
        self._run_quota(all_rejected=False)

    def test_zero_passes_stop_at_attempt_cap_and_preserve_all_trials(self) -> None:
        self._run_quota(all_rejected=True)


class TestIntradayAlphaMining(unittest.TestCase):
    def _make_intraday_ohlcv(self, n: int = 720, tf: str = "15m") -> Series:
        tf_ms = TIMEFRAME_MS[tf]
        t0 = 1_704_067_200_000  # 2024-01-01T00:00:00Z
        ts, os_, hs, ls, cs, vs = [], [], [], [], [], []
        prev = 2500.0
        for i in range(n):
            nxt = 2500.0 + 45.0 * math.sin(i / 6.0) + 22.0 * math.cos(i / 17.0) + 12.0 * math.sin(i / 3.0)
            hi = max(prev, nxt) + 9.0 + 5.0 * abs(math.sin(i * 1.3))
            lo = min(prev, nxt) - 9.0 - 5.0 * abs(math.cos(i * 1.1))
            vol = 100.0 + 80.0 * abs(math.sin(i / 4.0))
            ts.append(t0 + i * tf_ms)
            os_.append(prev)
            hs.append(hi)
            ls.append(lo)
            cs.append(nxt)
            vs.append(vol)
            prev = nxt
        return Series(tuple(ts), tuple(os_), tuple(hs), tuple(ls), tuple(cs), tf_ms, tuple(vs))

    def test_all_intraday_families_and_modes_are_strictly_causal_on_15m(self) -> None:
        ser = self._make_intraday_ohlcv(600, tf="15m")
        cut = 410
        prefix = ser.truncate(cut)
        cases = [
            ("intraday_orb", {**SAMPLE_PARAMS["intraday_orb"], "mode": "breakout"}),
            ("intraday_orb", {**SAMPLE_PARAMS["intraday_orb"], "mode": "retest", "orb_start_hour_utc": 13, "orb_start_min_utc": 30, "orb_minutes": 30}),
            ("daily_anchored_vwap", {**SAMPLE_PARAMS["daily_anchored_vwap"], "mode": "mean_reversion"}),
            ("daily_anchored_vwap", {**SAMPLE_PARAMS["daily_anchored_vwap"], "mode": "trend_pullback", "anchor_hour_utc": 7}),
            ("session_gated_reversal", SAMPLE_PARAMS["session_gated_reversal"]),
            ("prev_day_hl_intraday", {**SAMPLE_PARAMS["prev_day_hl_intraday"], "mode": "sweep_fade"}),
            ("prev_day_hl_intraday", {**SAMPLE_PARAMS["prev_day_hl_intraday"], "mode": "breakout"}),
            ("intraday_squeeze_breakout", SAMPLE_PARAMS["intraday_squeeze_breakout"]),
            ("intraday_cvd_imbalance", {**SAMPLE_PARAMS["intraday_cvd_imbalance"], "mode": "trend"}),
            ("intraday_cvd_imbalance", {**SAMPLE_PARAMS["intraday_cvd_imbalance"], "mode": "divergence"}),
            ("overnight_gap_intraday", {**SAMPLE_PARAMS["overnight_gap_intraday"], "mode": "fade"}),
            ("overnight_gap_intraday", {**SAMPLE_PARAMS["overnight_gap_intraday"], "mode": "drive", "ref_hour_utc": 6, "open_hour_utc": 13}),
        ]
        for fam, params in cases:
            full_sig = build_positions(ser, fam, params, "long_short")
            pref_sig = build_positions(prefix, fam, params, "long_short")
            self.assertEqual(full_sig[:cut], pref_sig, f"lookahead in {fam} ({params})")
            # Verify backtest with eod_flat_hour_utc produces zero overnight trades.
            res = run_alpha_backtest(
                ser,
                full_sig,
                AlphaBacktestOptions(cost_bps_per_side=2.0, eod_flat_hour_utc=21),
                symbol="ETHUSDT",
                timeframe="15m",
                direction="long_short",
            )
            self.assertEqual(res.metrics["overnight_trades"], 0, f"overnight leak in {fam}")

    def test_eod_flat_hour_utc_enforces_zero_overnight_trades_and_backward_compat_key(self) -> None:
        base_dict = {
            "symbol": "ETHUSDT",
            "timeframe": "15m",
            "family": "momentum_roc",
            "params": {"lookback": 10},
            "direction": "long_only",
        }
        sp_legacy = parse_spec(base_dict)
        sp_none = parse_spec({**base_dict, "eod_flat_hour_utc": None})
        sp_eod20 = parse_spec({**base_dict, "eod_flat_hour_utc": 20})
        self.assertEqual(sp_legacy.key(), sp_none.key())
        self.assertNotIn("eod_flat_hour_utc", sp_legacy.key())
        self.assertNotEqual(sp_legacy.key(), sp_eod20.key())
        self.assertIn("eod20", sp_eod20.slug())

        # Validation rejects daily timeframe or invalid hours.
        for bad in (
            {**base_dict, "timeframe": "1d", "eod_flat_hour_utc": 20},
            {**base_dict, "eod_flat_hour_utc": 24},
            {**base_dict, "eod_flat_hour_utc": -1},
            {**base_dict, "eod_flat_hour_utc": True},
        ):
            with self.assertRaises(Exception):
                parse_spec(bad)

        ser = self._make_intraday_ohlcv(96 * 6, tf="15m")  # 6 full UTC days
        always_long = [1] * len(ser)
        res_swing = run_alpha_backtest(ser, always_long, AlphaBacktestOptions(cost_bps_per_side=0.0))
        self.assertGreater(res_swing.metrics["overnight_trades"], 0)

        res_eod20 = run_alpha_backtest(
            ser, always_long, AlphaBacktestOptions(cost_bps_per_side=0.0, eod_flat_hour_utc=20)
        )
        self.assertEqual(res_eod20.metrics["overnight_trades"], 0)
        self.assertGreaterEqual(res_eod20.metrics["trades"], 5)
        self.assertLessEqual(res_eod20.metrics["avg_hold_hours"], 20.0)

        res_eod0 = run_alpha_backtest(
            ser, always_long, AlphaBacktestOptions(cost_bps_per_side=0.0, eod_flat_hour_utc=0)
        )
        self.assertEqual(res_eod0.metrics["overnight_trades"], 0)
        self.assertGreaterEqual(res_eod0.metrics["trades"], 5)

    def test_innovator_enforces_intraday_5m_15m_30m_share_even_under_1d_bias(self) -> None:
        from alpha_mining.research.alpha_innovator import generate_novel_alpha_specs

        with tempfile.TemporaryDirectory() as tmp:
            store = AlphaModelStore(Path(tmp) / "store")
            store.ensure_initialized()
            ser_1d = _make_series(180, tf="1d")
            # Seed 20 high-Sharpe 1d models so the ML surrogate strongly prefers 1d over 5m/15m/30m.
            for idx in range(1, 21):
                spec = parse_spec(
                    {
                        "symbol": "ETHUSDT",
                        "timeframe": "1d",
                        "family": "momentum_roc",
                        "params": {"lookback": idx + 2},
                        "direction": "long_only",
                    }
                )
                res = run_alpha_backtest(ser_1d, [1] * len(ser_1d), AlphaBacktestOptions())
                res.metrics.update(oos_sharpe_ann=3.5, is_sharpe_ann=3.2, oos_return_pct=40.0, trades=50, max_drawdown_pct=12.0)
                store.record_model_run(
                    model_id=f"alpha_{idx:03d}_ethusdt_1d_mom_{idx}",
                    batch_date="2026-12-10",
                    spec=spec,
                    result=res,
                    round_no=1,
                )

            specs = generate_novel_alpha_specs(store, "ETHUSDT", 24, min_intraday_share=0.50)
            self.assertEqual(len(specs), 24)
            intra = [s for s in specs if s.timeframe in {"5m", "15m", "30m"}]
            eod_intra = [s for s in intra if s.eod_flat_hour_utc is not None]
            self.assertGreaterEqual(len(intra), 12)
            self.assertGreaterEqual(len(eod_intra), 12)
            self.assertEqual({s.timeframe for s in eod_intra}, {"5m", "15m", "30m"})
            for s in specs:
                self.assertEqual(s.sl_pct, 0.0)
                self.assertEqual(s.tp_pct, 0.0)
                self.assertEqual(s.time_stop_bars, 0)

    def test_cli_min_intraday_per_symbol_reserves_quota_against_swing_models(self) -> None:
        module_spec = importlib.util.spec_from_file_location(
            "alpha_factory_cli_intra", REPO_ROOT / "scripts" / "alpha_mining.py"
        )
        cli = importlib.util.module_from_spec(module_spec)
        module_spec.loader.exec_module(cli)
        series = self._make_intraday_ohlcv(360, tf="15m")

        def passing_bt(ser, desired, opt, **kwargs):
            res = run_alpha_backtest(ser, desired, opt, **kwargs)
            res.metrics.update(
                liquidated=False,
                trades=45,
                max_drawdown_pct=15.0,
                total_return_pct=8.0,
                sharpe_daily_ann=1.2,
                oos_return_pct=8.0,
                oos_sharpe_ann=1.2,
            )
            return res

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            store_dir = root / "store"
            queue = root / "queue.json"
            # Put 6 swing (1d) candidates FIRST, followed by 3 intraday (5m/15m/30m) candidates.
            cands = [
                {"symbol": "ETHUSDT", "timeframe": "1d", "family": "momentum_roc", "params": {"lookback": lb}, "direction": "long_only"}
                for lb in range(5, 11)
            ] + [
                {"symbol": "ETHUSDT", "timeframe": "5m", "family": "intraday_orb", "params": SAMPLE_PARAMS["intraday_orb"], "direction": "long_short", "eod_flat_hour_utc": 20},
                {"symbol": "ETHUSDT", "timeframe": "15m", "family": "daily_anchored_vwap", "params": SAMPLE_PARAMS["daily_anchored_vwap"], "direction": "long_short", "eod_flat_hour_utc": 21},
                {"symbol": "ETHUSDT", "timeframe": "30m", "family": "prev_day_hl_intraday", "params": SAMPLE_PARAMS["prev_day_hl_intraday"], "direction": "long_short", "eod_flat_hour_utc": 21},
            ]
            queue.write_text(json.dumps({"auto_innovate": False, "candidates": cands}), encoding="utf-8")

            with patch.object(cli, "load_asset_series", return_value=(series, {"source": "synthetic"})), \
                 patch.object(cli, "run_alpha_backtest", side_effect=passing_bt), \
                 contextlib.redirect_stdout(io.StringIO()):
                rc = cli.main([
                    "--store-dir", str(store_dir), "run-daily",
                    "--date", "2026-12-14", "--queue-file", str(queue),
                    "--symbols", "ETHUSDT", "--per-symbol", "4",
                    "--min-intraday-per-symbol", "2",
                    "--round", "1", "--max-rounds", "3", "--require-gate-pass",
                    "--max-attempts-per-symbol", "12", "--min-trades", "30", "--max-dd-gate", "50",
                ])
            self.assertEqual(rc, 0)
            batch = json.loads((store_dir / "daily" / "2026-12-14" / "batch.json").read_text(encoding="utf-8"))
            tfs = [m["timeframe"] for m in batch["models"]]
            self.assertEqual(len(tfs), 4)
            self.assertEqual(tfs.count("1d"), 2, "swing models must stop at general_pass_cap=2")
            self.assertEqual(sum(1 for t in tfs if t in {"5m", "15m", "30m"}), 2, "must reserve 2 intraday passes")


if __name__ == "__main__":
    unittest.main()
