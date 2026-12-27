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
        for element in ("catalog-view", "detail-view", "nav-compare", "compare-view", "cmp-table",
                        "cmp-colors", "cmp-show-all", "cmp-charts"):
            self.assertEqual(page.count(f'id="{element}"'), 1, element)
        self.assertNotIn("sizing-280-529", page)
        self.assertIn('credentials:"same-origin"', page)
        self.assertNotIn('credentials:"omit"', page)

    def _run_comparison_logic(self, checks: str) -> None:
        node = shutil.which("node")
        if not node:
            self.skipTest("Node needed to run the embedded browser functions")
        assets = ROOT / "python" / "alpha_mining" / "research" / "assets"
        logic = (assets / "library_compare.js").read_text(encoding="utf8").split("const Compare =")[0]
        script = self.root / "test.cjs"
        script.write_text(logic + '\nconst assert = require("node:assert/strict");\nconst models = '
                          + json.dumps(self.data["models"]) + ";\n" + checks, encoding="utf-8")
        subprocess.run([node, str(script)], check=True, timeout=20)

    def test_ranks_only_picks_and_never_computes_mixed_currency_scores(self) -> None:
        self._run_comparison_logic(r"""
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
""")

    def test_visibility_keeps_picks_and_colors_across_sort_and_share(self) -> None:
        self._run_comparison_logic(r"""
const rows = Object.freeze(models.map((m, i) =>
  Object.freeze({...m, code:compareCode(m), color:["red","blue","green","orange"][i]})));
const view = comparisonVisibility();
const beta = rows.find(m => m.code === "B-339");
const alpha = rows.find(m => m.code === "A-1949");
const visible = rows.filter(m => m !== beta && m !== alpha);
view.toggle(beta.model_id);
view.toggle(alpha.model_id);
assert.deepEqual(view.visible(rows), visible);
const metric = comparisonMetrics("mixed").find(c => c[0] === "max_drawdown_pct");
const ranked = rankSelection(rows, metric, true);
assert.deepEqual(view.visible(ranked).map(compareCode), ["B-149","A-2179"]);
const codes = view.hiddenCodes(rows);
assert.deepEqual([...codes].sort(), ["A-1949","B-339"]);
const restored = comparisonVisibility();
restored.restore(rows, codes.join(","));
assert.deepEqual(restored.visible(rows), visible);
restored.toggle(beta.model_id);
assert.deepEqual(restored.visible(rows), rows.filter(m => m !== alpha));
restored.showAll();
assert.deepEqual(restored.hiddenCodes(rows), []);
assert.deepEqual(restored.visible(rows), rows);
assert.deepEqual(view.visible(rows), visible);
""")

    def test_visibility_restores_only_selected_codes_and_recovers_from_all_hidden(self) -> None:
        self._run_comparison_logic(r"""
const rows = models.filter(m => m.track === "beta").map(m => ({...m, code:compareCode(m)}));
const view = comparisonVisibility();
view.restore(rows, "B-149,B-149,bad,A-1949,B-99999");
assert.deepEqual(view.hiddenCodes(rows), ["B-149"]);
assert.deepEqual(view.visible(rows).map(compareCode), ["B-339"]);
// Removing the only visible pick must not leave the remaining choice hidden.
const remaining = rows.filter(m => m.code === "B-149");
view.restore(remaining, view.hiddenCodes(remaining).join(","));
assert.deepEqual(view.visible(remaining), remaining);
for (const value of [null, "", "unknown", "B-149,B-339"]) {
  view.restore(rows, "B-339");
  view.restore(rows, value);
  assert.deepEqual(view.visible(rows), rows);
  assert.deepEqual(view.hiddenCodes(rows), []);
}
""")
