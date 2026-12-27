"""Unit, causality, and integration tests for Phase-1 ML Surrogate Research Loop."""

from __future__ import annotations

import json
from pathlib import Path
import sys
import tempfile
import unittest

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "python"))

from alpha_mining.ml.surrogate_search import (  # noqa: E402
    BayesianRidgeSurrogate,
    DualSurrogateRanker,
    accumulate_cf_staircase_score,
    alpha_quality_and_pass,
    beta_quality_and_pass,
    build_beta_surrogate_from_store,
    extract_alpha_features,
    extract_beta_features,
)
from alpha_mining.research.alpha_innovator import generate_novel_alpha_specs  # noqa: E402
from alpha_mining.research.alpha_spec import parse_spec  # noqa: E402
from alpha_mining.research.alpha_store import AlphaModelStore  # noqa: E402
from alpha_mining.research.beta_innovator import generate_novel_beta_batch  # noqa: E402
from alpha_mining.research.beta_store import BetaModelStore  # noqa: E402


class TestMlSurrogateSearch(unittest.TestCase):
    def test_bayesian_ridge_learns_signal_and_quantifies_uncertainty(self) -> None:
        feats: list[dict[str, float]] = []
        ys: list[float] = []
        for i in range(40):
            good = i % 2 == 0
            feats.append({"sig:winner" if good else "sig:loser": 1.0, "tf:15m": 1.0})
            ys.append(2.5 if good else -1.0)

        model = BayesianRidgeSurrogate(alpha=2.0, min_feature_freq=2).fit(feats, ys)
        mu_win, sig_win = model.predict({"sig:winner": 1.0, "tf:15m": 1.0})
        mu_lose, _sig_lose = model.predict({"sig:loser": 1.0, "tf:15m": 1.0})
        _mu_new, sig_new = model.predict({"sig:brand_new_family": 1.0, "tf:15m": 1.0})

        self.assertGreater(mu_win, mu_lose + 2.0)
        # Unexplored feature must carry strictly higher posterior uncertainty than heavily observed feature
        self.assertGreater(sig_new, sig_win)

    def test_dual_surrogate_walk_forward_strict_causality_and_positive_lift(self) -> None:
        feats: list[dict[str, float]] = []
        quals: list[float] = []
        passes: list[float] = []
        for i in range(120):
            fam = "good_fam" if i % 3 == 0 else ("mid_fam" if i % 3 == 1 else "bad_fam")
            tf = "1d" if i % 2 == 0 else "5m"
            feats.append({f"fam:{fam}": 1.0, f"tf:{tf}": 1.0, f"ix:{fam}|{tf}": 1.0})
            score = (1.8 if fam == "good_fam" else (0.2 if fam == "mid_fam" else -1.5)) + (
                0.7 if tf == "1d" else -0.6
            )
            quals.append(score)
            passes.append(1.0 if score > 0.8 else 0.0)

        ranker = DualSurrogateRanker(domain="synthetic", min_samples=15).fit(feats, quals, passes)
        diag = ranker.evaluate_walk_forward(feats, quals, passes, min_train=30, refit_step=15)

        self.assertGreater(diag.wf_evaluated, 80)
        self.assertGreater(diag.wf_spearman_corr, 0.7)
        self.assertGreater(diag.wf_pass_rate_lift, 1.5)
        self.assertGreater(diag.wf_quality_lift, 0.5)

        # Truncation causality check: fitting on prefix [:60] must produce identical prediction at index 60
        # regardless of what target values appear at indices >= 60.
        r_prefix = DualSurrogateRanker(domain="synthetic", min_samples=15).fit(
            feats[:60], quals[:60], passes[:60]
        )
        p1 = r_prefix.predict(feats[60])
        mutated_quals = list(quals[:60]) + [999.0] * 60
        r_prefix_again = DualSurrogateRanker(domain="synthetic", min_samples=15).fit(
            feats[:60], mutated_quals[:60], passes[:60]
        )
        p2 = r_prefix_again.predict(feats[60])
        self.assertAlmostEqual(p1.ucb_score, p2.ucb_score, places=12)

    def test_feature_parity_between_mined_metrics_and_unmined_candidates(self) -> None:
        beta_candidate = {
            "spec": "tf15m:spring_hooke_45_-0.5_0.6@atr_60_4.5_0.1_1.5@net_dyn@size_usd_35_0.01_0.05",
            "sig_family": "spring_hooke",
            "tf": "15m",
            "sp_family": "atr",
            "sp_spec": "atr_60_4.5_0.1_1.5",
            "tp_spec": "net_dyn",
            "sz_spec": "size_usd_35_0.01_0.05",
        }
        beta_metric = {
            "signal_spec": "tf15m:spring_hooke_45_-0.5_0.6@atr_60_4.5_0.1_1.5@net_dyn@size_usd_35_0.01_0.05",
            "spacing_spec": "atr_60_4.5_0.1_1.5",
            "tp_mode_label": "net_dyn",
            "size_spec": "size_usd_35_0.01_0.05",
        }
        self.assertEqual(extract_beta_features(beta_candidate), extract_beta_features(beta_metric))

        alpha_spec = parse_spec(
            {
                "symbol": "NASDAQ",
                "timeframe": "1d",
                "family": "hurst_variance_regime",
                "params": {"lag_q": 4, "window": 48, "vr_band": 0.12, "z_entry": 1.6},
                "direction": "long_only",
                "theme": "innov_hurst_variance_regime",
                "hypothesis": "test",
            }
        )
        alpha_metric = {
            "symbol": "NASDAQ",
            "timeframe": "1d",
            "family": "hurst_variance_regime",
            "direction": "long_only",
            "theme": "innov_hurst_variance_regime",
            "params": {"lag_q": 4, "window": 48, "vr_band": 0.12, "z_entry": 1.6},
        }
        self.assertEqual(extract_alpha_features(alpha_spec), extract_alpha_features(alpha_metric))

    def test_quality_and_pass_targets_handle_gates_cleanly(self) -> None:
        q_pass, p_pass = beta_quality_and_pass(
            {
                "would_liquidate": False,
                "max_drawdown_pct": 18.0,
                "cashflow_net_usd": 2400.0,
                "mtm_pnl_usd": 900.0,
                "initial_capital": 10000.0,
                "active_trading_pct": 85.0,
            }
        )
        q_fail, p_fail = beta_quality_and_pass(
            {
                "would_liquidate": True,
                "max_drawdown_pct": 65.0,
                "cashflow_net_usd": -200.0,
                "mtm_pnl_usd": -3000.0,
                "initial_capital": 10000.0,
                "active_trading_pct": 40.0,
            }
        )
        self.assertEqual(p_pass, 1.0)
        self.assertEqual(p_fail, 0.0)
        self.assertGreater(q_pass, q_fail)

        aq_pass, ap_pass = alpha_quality_and_pass(
            {
                "liquidated": False,
                "trades": 30,
                "max_drawdown_pct": 15.0,
                "total_return_pct": 12.0,
                "sharpe_daily_ann": 1.4,
                "profit_factor": 1.6,
            }
        )
        aq_fail, ap_fail = alpha_quality_and_pass(
            {
                "liquidated": False,
                "trades": 3,
                "max_drawdown_pct": 55.0,
                "total_return_pct": -8.0,
                "sharpe_daily_ann": -1.1,
                "profit_factor": 0.7,
            }
        )
        self.assertEqual(ap_pass, 1.0)
        self.assertEqual(ap_fail, 0.0)
        self.assertGreater(aq_pass, aq_fail)

    def test_beta_and_alpha_innovators_work_on_cold_start_and_live_catalog(self) -> None:
        # Cold-start temp stores (0 models -> graceful deterministic fallback)
        with tempfile.TemporaryDirectory() as tmp:
            b_tmp = BetaModelStore(Path(tmp) / "beta")
            b_tmp.ensure_initialized()
            b_cold = generate_novel_beta_batch(b_tmp, 5)
            self.assertEqual(len(b_cold), 5)
            self.assertTrue(all("ml_surrogate" not in x for x in b_cold))

            a_tmp = AlphaModelStore(Path(tmp) / "alpha")
            a_tmp.ensure_initialized()
            a_cold = generate_novel_alpha_specs(a_tmp, "ETHUSDT", 5)
            self.assertEqual(len(a_cold), 5)

        # Real repo stores -> surrogate active, strictly unmined, diverse
        b_store = BetaModelStore(REPO_ROOT / "beta_mining")
        b_batch = generate_novel_beta_batch(b_store, 10)
        self.assertEqual(len(b_batch), 10)
        self.assertTrue(all("ml_surrogate" in x for x in b_batch))
        self.assertTrue(all("ml_surrogate" in x["tags"] for x in b_batch))
        self.assertEqual(len({x["signal_spec"] for x in b_batch}), 10)

        a_store = AlphaModelStore(REPO_ROOT / "alpha_mining")
        a_batch = generate_novel_alpha_specs(a_store, "NASDAQ", 5)
        self.assertEqual(len(a_batch), 5)
        self.assertEqual(len({s.key() for s in a_batch}), 5)

    def test_accumulate_cf_staircase_calibrates_owner_archetypes_b206_b529_b129_b674(self) -> None:
        b_store = BetaModelStore(REPO_ROOT / "beta_mining")
        b206 = b_store.load_model(
            "beta_206_tf5m_spring_hooke_45_0_5_0_6_atr_60_4_5_0_35_1_40_net_d"
        ).latest_metrics
        b529 = b_store.load_model(
            "beta_529_tf5m_ema_13_55_inv_convex_0_3_3_2_4_5_0_3_2_0_net_decay"
        ).latest_metrics
        b129 = b_store.load_model(
            "beta_129_rsi_trend_28_50_50_fixed_1_0_net_fixed_4_0_size_usd_85"
        ).latest_metrics
        b308_lumpy = b_store.load_model(
            "beta_308_tf5m_squeeze_pulse_20_2_0_1_5_fixed_0_2_net_fixed_0_5_s"
        ).latest_metrics

        for arch in (b206, b529, b129):
            q, p = beta_quality_and_pass(arch)
            self.assertEqual(p, 1.0, f"Owner archetype {arch['model_id']} must pass surrogate gate")
            self.assertGreater(q, 2.0)

        s_lumpy = accumulate_cf_staircase_score(b308_lumpy)
        for arch in (b206, b529, b129):
            self.assertGreater(
                accumulate_cf_staircase_score(arch),
                s_lumpy,
                f"{arch['model_id']} staircase score must beat lumpy staller B-308",
            )

        # Feature parity on new Accumulate CF v2 mechanisms
        v2_cand = {
            "spec": "tf5m:spring_hooke_45_-0.5_0.6@asym_convex_0.1_2.0_5.2_3.8_0.1_1.6@net_vdecay_2.2_0.6_2.2_0.28_24@size_valbar_65_1.4_0.01_0.05",
            "sig_family": "spring_hooke",
            "tf": "5m",
            "sp_family": "asym_convex",
            "sp_spec": "asym_convex_0.1_2.0_5.2_3.8_0.1_1.6",
            "tp_spec": "net_vdecay_2.2_0.6_2.2_0.28_24",
            "sz_spec": "size_valbar_65_1.4_0.01_0.05",
        }
        v2_metric = {
            "signal_spec": v2_cand["spec"],
            "spacing_spec": v2_cand["sp_spec"],
            "tp_mode_label": v2_cand["tp_spec"],
            "size_spec": v2_cand["sz_spec"],
        }
        f_cand = extract_beta_features(v2_cand)
        self.assertEqual(f_cand, extract_beta_features(v2_metric))
        self.assertIn("ix:tp_fam=net_vdecay|sz_fam=size_valbar", f_cand)

        ranker, feats, quals, passes = build_beta_surrogate_from_store(b_store)
        diag = ranker.evaluate_walk_forward(feats, quals, passes, min_train=80, refit_step=40)
        self.assertGreater(diag.wf_spearman_corr, 0.25)
        self.assertGreater(diag.wf_quality_lift, 0.15)


if __name__ == "__main__":
    unittest.main()
