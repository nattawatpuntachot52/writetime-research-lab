"""Checks for the production Model Library comparison code, with no external dependencies."""
from __future__ import annotations

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
from alpha_mining.research.model_library import collect_model_library_payload, render_model_library_html  # noqa: E402


class TestLibraryCompare(unittest.TestCase):
    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        for track, number, dd, score in [
            ("alpha", 2179, 10.7037, 3.1924), ("alpha", 1949, 2.2866, 3.1889),
            ("beta", 339, 9.4, 2.1537), ("beta", 149, 13.2, 2.1479),
        ]:
            mid = f"{track}_{number}"
            folder = self.root / track / "models" / mid
            folder.mkdir(parents=True)
            metrics = dict(model_id=mid, trial_number=number, max_drawdown_pct=dd)
            if track == "alpha":
                metrics.update(oos_sharpe_ann=score, total_return_pct=22.5)
            else:
                metrics.update(cashflow_to_dd_ratio=score, cashflow_net_usd=score * dd * 100, mtm_return_pct=4.5)
            (folder / "latest_metrics.json").write_text(json.dumps(metrics), encoding="utf8")
        self.data = collect_model_library_payload(alpha_dir=self.root / "alpha", beta_dir=self.root / "beta")

    def test_unrounded_metrics_and_navigation(self) -> None:
        rows = {m["trial_number"]: m for m in self.data["models"]}
        self.assertEqual(rows[2179]["oos_sharpe_ann"], 3.1924)
        self.assertEqual(rows[339]["cashflow_to_dd_ratio"], 2.1537)
        self.assertEqual(rows[1949]["max_drawdown_pct"], 2.2866)
        page = render_model_library_html(self.data)
        for element in ("catalog-view", "detail-view", "nav-compare", "compare-view", "cmp-table", "cmp-charts"):
            self.assertEqual(page.count(f'id="{element}"'), 1)
        self.assertNotIn("sizing-280-529", page)

    @unittest.skipUnless(shutil.which("node"), "Node needed to run the embedded browser functions")
    def test_ranks_only_picks_and_never_computes_mixed_currency_scores(self) -> None:
        assets = ROOT / "python" / "alpha_mining" / "research" / "assets"
        logic = (assets / "library_compare.js").read_text(encoding="utf8").split("const Compare =")[0]
        script = self.root / "test.cjs"
        script.write_text(logic + "\nconst models = " + json.dumps(self.data["models"]) + ";\n" + r"""
const assert = require("node:assert/strict");
const alpha = models.filter(m => m.track === "alpha");
const beta = models.filter(m => m.track === "beta");
const order = (picks, track, key, reverse = false) => {
  const metric = comparisonMetrics(track).find(c => c[0] === key);
  return rankSelection(picks, metric, reverse).map(compareCode);
};
assert.deepEqual(order(alpha,"alpha","oos_sharpe_ann"), ["A-2179","A-1949"]);
assert.deepEqual(order(beta,"beta","cashflow_to_dd_ratio"), ["B-339","B-149"]);
assert.deepEqual(order(beta,"beta","max_drawdown_pct",true), ["B-149","B-339"]);
assert.deepEqual(order(beta,"beta","cashflow_net_usd"), ["B-149","B-339"]);
assert.deepEqual(order([alpha[0], beta[0]], "mixed","total_return_pct"), ["A-1949","B-149"]);
assert(!comparisonMetrics("mixed").some(col => col[2] === "USDT"));
assert.equal(compareCode({track:"alpha",trial_number:1}),"A-001");
assert.deepEqual(beta.map(compareCode), ["B-149","B-339"]);
""", encoding="utf-8")
        subprocess.run([shutil.which("node"), str(script)], check=True, timeout=20)
