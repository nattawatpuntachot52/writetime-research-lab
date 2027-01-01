"""Tests for Unified Research Platform v2: Strategy ID Registry, Alias Lookup, Sharded Portal & PR Audit."""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
PYTHON_SRC = REPO_ROOT / "python"
if str(PYTHON_SRC) not in sys.path:
    sys.path.insert(0, str(PYTHON_SRC))

from alpha_mining.control_plane.pr_audit import audit_pull_requests, parse_pr_snapshots  # noqa: E402
from alpha_mining.research.alpha_store import (  # noqa: E402
    deflated_sharpe_approx,
    expected_max_sharpe,
)
from alpha_mining.research.strategy_registry import (  # noqa: E402
    TRACK_ORDER,
    build_aliases_payload,
    family_code_for,
    normalize_beta_family,
    resolve_strategy_alias,
    sync_strategy_registry,
    validate_strategy_id,
)
from alpha_mining.research.unified_portal import build_unified_portal  # noqa: E402

VALID_ACK_BODY = """Summary
```text
AGENT_ACK
mission_id: test-mission
task_id: test-task
assignment_id: test-branch
phase_id: test-phase
agent_id: test-agent
ovca_role: engineer
actual_provider_runtime: Local Test
actual_model_id_version: UNKNOWN (not exposed by runtime)
tools_environment:
  host: localhost
  secondary_nodes: UNKNOWN / NOT_CONNECTED
  python: Python 3.11.0
  rust: UNKNOWN / NOT_CONNECTED
  git: git version 2.40.0
  gh: gh version 2.40.0
mutation_boundary: test scope
verification_summary: unittest
```
"""


def _write_json(path: Path, payload: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, indent=2), encoding="utf-8")


class StrategyRegistryAndUnifiedPortalTests(unittest.TestCase):
    def test_family_code_mapping_and_beta_normalization(self) -> None:
        self.assertEqual(family_code_for("gsr", "gsr_nuclear_decay_cascade"), "NUC")
        self.assertEqual(family_code_for("gsr", "gsr_ou_halflife"), "OU")
        self.assertEqual(family_code_for("gsr", "gsr_modern_math_manifold"), "MATH")
        self.assertEqual(family_code_for("xau", "symbolic_gp"), "GP")
        self.assertEqual(normalize_beta_family("tf15m:supertrend_10_3"), "supertrend")
        self.assertEqual(normalize_beta_family("tf5m:rsi_trend_14_55_45@fixed_0.20"), "rsi_trend")
        self.assertEqual(normalize_beta_family("ha_1m"), "ha")
        self.assertEqual(family_code_for("grid", "tf5m:spring_hooke_20_1.5"), "HOOK")
        self.assertEqual(family_code_for("grid", "tf15m:rsi_trend_14_55_45"), "RSIT")
        self.assertEqual(validate_strategy_id("GSR-NUC-001"), "GSR-NUC-001")
        with self.assertRaises(ValueError):
            validate_strategy_id("../evil-001")

    def test_repo_registry_lossless_unique_and_aliases_present(self) -> None:
        reg_dir = REPO_ROOT / "registry"
        # Static registry/aliases.json must NOT be committed (derived dynamically from track shards
        # so isolated daily mining PRs never conflict or deadlock CI).
        self.assertFalse((reg_dir / "aliases.json").exists())
        alpha_cat = json.loads((REPO_ROOT / "alpha_mining" / "catalog.json").read_text(encoding="utf-8"))
        beta_cat = json.loads((REPO_ROOT / "beta_mining" / "catalog.json").read_text(encoding="utf-8"))
        expected_total = len(alpha_cat.get("models") or {}) + len(beta_cat.get("models") or {})

        seen_ids: set[str] = set()
        seen_legacy: set[str] = set()
        for track in TRACK_ORDER:
            tcat = json.loads((reg_dir / "tracks" / track / "catalog.json").read_text(encoding="utf-8"))
            tctr = json.loads((reg_dir / "tracks" / track / "counters.json").read_text(encoding="utf-8"))
            self.assertEqual(tcat["track"], track)
            self.assertEqual(tctr["track"], track)
            models = tcat["models"]
            self.assertEqual(tcat["total_models"], len(models))
            self.assertEqual(tcat["passed_models"] + tcat["failed_models"], len(models))
            for sid, row in models.items():
                self.assertEqual(sid, validate_strategy_id(sid))
                self.assertNotIn(sid, seen_ids)
                self.assertNotIn(row["legacy_id"], seen_legacy)
                seen_ids.add(sid)
                seen_legacy.add(row["legacy_id"])
                self.assertIn(row["gate_status"], ("PASS", "FAIL"))

        self.assertEqual(len(seen_ids), expected_total)
        aliases = build_aliases_payload(reg_dir)
        self.assertEqual(aliases["total_models"], expected_total)

        # Verify key live & flagship aliases resolve deterministically
        for short_alias, expected_track in (
            ("A-11502", "gsr"),
            ("A-11503", "gsr"),
            ("A-11519", "gsr"),
            ("B-560", "grid"),
            ("B-529", "grid"),
            ("B-206", "grid"),
            ("B-927", "grid"),
        ):
            resolved = resolve_strategy_alias(short_alias, reg_dir)
            self.assertIsNotNone(resolved, f"Missing alias {short_alias}")
            assert resolved is not None
            self.assertEqual(resolved["track"], expected_track)
            self.assertEqual(resolved["short_alias"], short_alias)
            # Round-trip by canonical ID
            rt = resolve_strategy_alias(resolved["strategy_id"], reg_dir)
            self.assertIsNotNone(rt)
            assert rt is not None
            self.assertEqual(rt["legacy_id"], resolved["legacy_id"])

    def test_synthetic_registry_sync_and_unified_portal_zero_cdn_and_js_syntax(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            alpha_dir = root / "alpha_mining"
            beta_dir = root / "beta_mining"
            reg_dir = root / "registry"
            site_dir = root / "pages_site"

            # 1) Passing GSR Nuclear model
            m1 = "alpha_101_gsr_1h_gsr_nuclear_decay_cascade"
            _write_json(
                alpha_dir / "models" / m1 / "spec.json",
                {
                    "model_id": m1,
                    "trial_number": 101,
                    "symbol": "GSR",
                    "timeframe": "1h",
                    "family": "gsr_nuclear_decay_cascade",
                    "direction": "long_short",
                    "params": {"hedge_mode": "ols_beta", "size_mode": "corr_vol_damp", "split_mode": "equal_3x"},
                    "hypothesis": "Nuclear criticality shock decay",
                },
            )
            _write_json(
                alpha_dir / "models" / m1 / "latest_metrics.json",
                {
                    "model_id": m1,
                    "trial_number": 101,
                    "symbol": "GSR",
                    "timeframe": "1h",
                    "family": "gsr_nuclear_decay_cascade",
                    "direction": "long_short",
                    "batch_date": "2026-12-28",
                    "sharpe_daily_ann": 1.15,
                    "total_return_pct": 38.4,
                    "max_drawdown_pct": 12.1,
                    "trades": 88,
                    "win_rate_pct": 61.5,
                    "profit_factor": 1.68,
                    "liquidated": False,
                    "accounting_mode": "inventory_cap_oz",
                    "full_cash_1x": True,
                    "initial_capital": 8000.0,
                    "net_pnl_usd": 3072.0,
                    "max_dd_usd": 968.0,
                    "pnl_to_dd_ratio": 3.17,
                    "peak_oz_xau": 0.92,
                    "peak_oz_xag": 88.0,
                    "peak_entry_leverage": 0.99,
                },
            )
            _write_json(
                alpha_dir / "models" / m1 / "latest_series.json",
                {
                    "start_date": "2024-01-01",
                    "strategy_bp": [15, -5, 22, 10, -8, 18, 12, 9, -4, 20],
                    "underlying_bp": [5, 2, -4, 3, 1, 6, -2, 4, 2, 5],
                },
            )

            # 2) Failing XAU model (liquidated & high DD)
            m2 = "alpha_102_xauusd_4h_symbolic_gp"
            _write_json(
                alpha_dir / "models" / m2 / "spec.json",
                {
                    "model_id": m2,
                    "trial_number": 102,
                    "symbol": "XAUUSD",
                    "timeframe": "4h",
                    "family": "symbolic_gp",
                    "direction": "long_only",
                    "params": {},
                },
            )
            _write_json(
                alpha_dir / "models" / m2 / "latest_metrics.json",
                {
                    "model_id": m2,
                    "trial_number": 102,
                    "symbol": "XAUUSD",
                    "timeframe": "4h",
                    "family": "symbolic_gp",
                    "direction": "long_only",
                    "batch_date": "2026-12-28",
                    "sharpe_daily_ann": -0.45,
                    "total_return_pct": -22.5,
                    "max_drawdown_pct": 62.0,
                    "trades": 14,
                    "liquidated": True,
                },
            )
            _write_json(
                alpha_dir / "models" / m2 / "latest_series.json",
                {
                    "start_date": "2024-01-01",
                    "strategy_bp": [-40, -60, 10, -80, -30, -50, 5, -20, -10, -15],
                    "underlying_bp": [5, 2, -4, 3, 1, 6, -2, 4, 2, 5],
                },
            )
            _write_json(alpha_dir / "catalog.json", {"models": {m1: {"symbol": "GSR"}, m2: {"symbol": "XAUUSD"}}})
            _write_json(alpha_dir / "daily" / "index.json", {"latest_date": "2026-12-28", "dates": ["2026-12-28"]})

            # 3) Passing Beta Grid model
            b1 = "beta_529_tf15m_ema_9_21"
            _write_json(
                beta_dir / "models" / b1 / "spec.json",
                {
                    "model_id": b1,
                    "trial_number": 529,
                    "signal_name": "tf15m:ema_9_21",
                    "signal_spec": "tf15m:ema_9_21@fixed_0.20@net_dyn@size_fixed_0.02",
                    "symbol": "ETHUSDT",
                },
            )
            _write_json(
                beta_dir / "models" / b1 / "latest_metrics.json",
                {
                    "model_id": b1,
                    "trial_number": 529,
                    "signal_name": "tf15m:ema_9_21",
                    "symbol": "ETHUSDT",
                    "batch_date": "2026-12-28",
                    "avg_weekly_cf_usd": 142.5,
                    "cashflow_net_usd": 8200.0,
                    "cashflow_pct": 82.0,
                    "cashflow_to_dd_ratio": 4.2,
                    "max_drawdown_pct": 19.5,
                    "mtm_pnl_usd": 6100.0,
                    "mtm_return_pct": 61.0,
                    "active_trading_pct": 88.0,
                    "weekly_count": 50,
                    "weekly_positive_cf_pct": 84.0,
                    "weekly_median_cf_usd": 135.0,
                    "closed_trades_count": 1200,
                    "buy_fills": 620,
                    "sell_fills": 580,
                    "buy_volume_eth": 42.5,
                    "sell_volume_eth": 40.5,
                    "total_volume_eth": 83.0,
                    "turnover_usd": 248000.0,
                    "unrealized_end_usd": -420.0,
                    "ending_open_qty": 2.0,
                    "max_open_qty": 2.5,
                    "max_utilization_pct": 65.9,
                    "would_liquidate": False,
                    "crash_stress": {"max_drawdown_pct": 11.2},
                },
            )
            _write_json(
                beta_dir / "models" / b1 / "latest_series.json",
                {
                    "dates": [f"2024-01-{d:02d}" for d in range(1, 11)],
                    "equity": [0.0, 1.2, 2.5, 2.0, 3.8, 5.1, 4.9, 6.2, 7.0, 8.4],
                    "eth_return": [0.0, 0.5, -1.0, 0.2, 1.4, 2.0, -0.5, 1.1, 0.8, 1.5],
                    "cf": [0.0, 0.8, 1.6, 2.4, 3.3, 4.1, 5.0, 5.9, 6.8, 7.7],
                    "dd": [0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.2, 0.0, 0.0, 0.0],
                    "weekly": [120.0, 165.0],
                    "weeks": ["2024-W01", "2024-W02"],
                    "daily_returns": [0.0, 0.012, 0.013, -0.005, 0.018, 0.012, -0.002, 0.012, 0.008, 0.013],
                },
            )
            _write_json(beta_dir / "catalog.json", {"models": {b1: {"symbol": "ETHUSDT", "signal_name": "tf15m:ema_9_21"}}})
            _write_json(beta_dir / "daily" / "index.json", {"latest_date": "2026-12-28", "dates": ["2026-12-28"]})

            # Sync twice and check determinism + idempotency
            s1 = sync_strategy_registry(alpha_dir=alpha_dir, beta_dir=beta_dir, registry_dir=reg_dir)
            self.assertEqual(s1["total_models"], 3)
            self.assertEqual(s1["newly_minted"], 3)
            s2 = sync_strategy_registry(alpha_dir=alpha_dir, beta_dir=beta_dir, registry_dir=reg_dir)
            self.assertEqual(s2["newly_minted"], 0)

            self.assertEqual(resolve_strategy_alias("A-101", reg_dir)["strategy_id"], "GSR-NUC-001")
            self.assertEqual(resolve_strategy_alias("A-102", reg_dir)["strategy_id"], "XAU-GP-001")
            self.assertEqual(resolve_strategy_alias("A-102", reg_dir)["gate_status"], "FAIL")
            self.assertIn("LIQUIDATED", resolve_strategy_alias("A-102", reg_dir)["disqualify_reasons"])
            self.assertEqual(resolve_strategy_alias("B-529", reg_dir)["strategy_id"], "GRID-EMA-001")

            # Build Unified Portal v2
            built = build_unified_portal(
                alpha_dir=alpha_dir,
                beta_dir=beta_dir,
                out_dir=site_dir,
                registry_dir=reg_dir,
            )
            self.assertEqual(built["total_models"], 3)
            self.assertEqual(built["passed_models"], 2)
            self.assertEqual(built["failed_models"], 1)
            self.assertEqual(built["series_exported"], 3)

            # Verify sharded files & redirect stubs exist
            for rel in (
                "index.html",
                "assets/unified_app.css",
                "assets/unified_app.js",
                "data/overview.json",
                "data/tracks/gsr.json",
                "data/tracks/grid.json",
                "data/tracks/xau.json",
                "data/series/GSR-NUC-001.json",
                "data/series/XAU-GP-001.json",
                "data/series/GRID-EMA-001.json",
                "library.html",
                "alpha/index.html",
                "beta/index.html",
                "alpha/daily/2026-12-28/dashboard.html",
                "beta/daily/2026-12-28/dashboard.html",
            ):
                p = site_dir / rel
                self.assertTrue(p.is_file(), f"Missing generated file: {rel}")

            # Verify lossless v2.5 metrics & smart library/compare redirect stub
            grid_doc = json.loads((site_dir / "data" / "tracks" / "grid.json").read_text(encoding="utf-8"))
            grid_m = grid_doc["models"][0]
            self.assertEqual(grid_m["ending_open_qty"], 2.0)
            self.assertEqual(grid_m["unrealized_end_usd"], -420.0)
            self.assertEqual(grid_m["max_utilization_pct"], 65.9)
            self.assertEqual(grid_m["buy_volume_eth"], 42.5)
            self.assertEqual(grid_m["sell_volume_eth"], 40.5)
            self.assertEqual(grid_m["turnover_usd"], 248000.0)

            lib_stub = (site_dir / "library.html").read_text(encoding="utf-8")
            self.assertIn("#view=library", lib_stub)
            self.assertIn("#view=compare", lib_stub)
            self.assertIn("&compare=", lib_stub)

            app_js = (site_dir / "assets" / "unified_app.js").read_text(encoding="utf-8")
            self.assertIn("buildCompareWinnerKpisHtml", app_js)
            self.assertIn("buildHeadToHeadMatrixHtml", app_js)
            self.assertIn("wt_lab_compare_v1", app_js)

            # Verify 100% Zero-CDN across ALL generated HTML, CSS, JS
            for ext in ("*.html", "*.css", "*.js"):
                for fp in site_dir.rglob(ext):
                    txt = fp.read_text(encoding="utf-8")
                    self.assertNotIn("https://", txt, f"External HTTPS link in {fp}")
                    self.assertNotIn("http://", txt, f"External HTTP link in {fp}")

            # Verify JS syntax with node --check
            node_bin = shutil.which("node")
            if node_bin:
                proc = subprocess.run(
                    [node_bin, "--check", str(site_dir / "assets" / "unified_app.js")],
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(proc.returncode, 0, proc.stderr or proc.stdout)

    def test_pr_audit_disjoint_factory_domains_include_sharded_registry_tracks(self) -> None:
        raw_prs = [
            {
                "number": 301,
                "title": "chore(alpha-mining): daily GSR batch & sharded registry",
                "author": {"login": "app/github-actions"},
                "baseRefName": "main",
                "headRefName": "bot/daily-alpha-mining-2026-12-28",
                "baseRefOid": "1d1eb3a",
                "headRefOid": "6b62f2c",
                "isDraft": False,
                "state": "OPEN",
                "mergeable": "MERGEABLE",
                "mergeStateStatus": "BLOCKED",
                "body": VALID_ACK_BODY,
                "comments": [],
                "files": [
                    {"path": "alpha_mining/daily/2026-12-28/batch.json"},
                    {"path": "registry/tracks/gsr/catalog.json"},
                    {"path": "registry/tracks/gsr/counters.json"},
                ],
                "statusCheckRollup": [{"name": "python", "conclusion": "SUCCESS"}],
                "reviews": [],
            },
            {
                "number": 302,
                "title": "chore(beta-mining): daily Grid batch & sharded registry",
                "author": {"login": "app/github-actions"},
                "baseRefName": "main",
                "headRefName": "bot/daily-beta-mining-2026-12-28",
                "baseRefOid": "1d1eb3a",
                "headRefOid": "c872959",
                "isDraft": False,
                "state": "OPEN",
                "mergeable": "MERGEABLE",
                "mergeStateStatus": "BLOCKED",
                "body": VALID_ACK_BODY,
                "comments": [],
                "files": [
                    {"path": "beta_mining/daily/2026-12-28/batch.json"},
                    {"path": "registry/tracks/grid/catalog.json"},
                    {"path": "registry/tracks/grid/counters.json"},
                ],
                "statusCheckRollup": [{"name": "python", "conclusion": "SUCCESS"}],
                "reviews": [],
            },
        ]
        results = {res.pr.number: res for res in audit_pull_requests(parse_pr_snapshots(raw_prs))}
        self.assertEqual(results[301].verdict, "READY_TO_MERGE")
        self.assertEqual(results[302].verdict, "READY_TO_MERGE")
        self.assertEqual([f.code for f in results[301].findings], ["PARALLEL_DISJOINT_FACTORY_DATA"])
        self.assertEqual([f.code for f in results[302].findings], ["PARALLEL_DISJOINT_FACTORY_DATA"])

    def test_isolated_single_track_sync_resolves_immediately_without_static_aliases(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            alpha_dir = root / "alpha_mining"
            beta_dir = root / "beta_mining"
            reg_dir = root / "registry"

            m1 = "alpha_501_gsr_1h_gsr_ou_halflife"
            _write_json(alpha_dir / "models" / m1 / "spec.json", {"model_id": m1, "trial_number": 501, "symbol": "GSR", "timeframe": "1h", "family": "gsr_ou_halflife"})
            _write_json(alpha_dir / "models" / m1 / "latest_metrics.json", {"model_id": m1, "trial_number": 501, "symbol": "GSR", "timeframe": "1h", "family": "gsr_ou_halflife", "sharpe_daily_ann": 1.1, "total_return_pct": 12.0, "max_drawdown_pct": 5.0, "trades": 80})
            _write_json(alpha_dir / "catalog.json", {"models": {m1: {"symbol": "GSR"}}})
            _write_json(beta_dir / "catalog.json", {"models": {}})

            s = sync_strategy_registry(alpha_dir=alpha_dir, beta_dir=beta_dir, registry_dir=reg_dir, tracks=["gsr"])
            self.assertEqual(s["newly_minted"], 1)
            self.assertFalse((reg_dir / "aliases.json").exists())
            resolved = resolve_strategy_alias("A-501", reg_dir)
            self.assertIsNotNone(resolved)
            assert resolved is not None
            self.assertEqual(resolved["strategy_id"], "GSR-OU-001")
            self.assertEqual(build_aliases_payload(reg_dir)["total_models"], 1)

    def test_per_track_robust_dsr_resists_extreme_left_tail_outliers(self) -> None:
        # Realistic track daily Sharpes (~0.00 +/- 0.03) plus pathological -4.5 fee-drag outliers
        realistic = [(-0.04 + (i % 9) * 0.01) for i in range(90)]
        polluted = realistic + [-4.5, -4.2, -3.8, -3.5, -3.0]
        sr0_robust = expected_max_sharpe(polluted, len(polluted), robust=True)
        sr0_naive = expected_max_sharpe(polluted, len(polluted), robust=False)
        # Naive unclipped pstdev explodes above 2.0/day; robust stays realistic (<0.15/day)
        self.assertGreater(sr0_naive, 1.5)
        self.assertLess(sr0_robust, 0.15)
        # Strong 4-year model (daily SR = 0.09 -> Ann SR ~ 1.72) gets non-zero DSR under robust benchmark
        self.assertGreater(deflated_sharpe_approx(0.09, sr0_robust, 1460.0), 0.30)
        self.assertLess(deflated_sharpe_approx(0.09, sr0_naive, 1460.0), 1e-6)


if __name__ == "__main__":
    unittest.main()
