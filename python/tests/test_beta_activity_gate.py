from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import unittest
from html.parser import HTMLParser
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
PYTHON_SRC = REPO_ROOT / "python"
if str(PYTHON_SRC) not in sys.path:
    sys.path.insert(0, str(PYTHON_SRC))

from alpha_mining.research.beta_dashboard import render_dashboard_html  # noqa: E402
from alpha_mining.research.beta_store import BetaModelStore  # noqa: E402


class _DashboardElements(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.elements: dict[str, dict[str, Any]] = {}

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        values = dict(attrs)
        if "id" in values:
            self.elements[str(values["id"])] = {
                "tag": tag,
                "type": values.get("type", ""),
                "attrs": values,
                "value": values.get("value", ""),
                "checked": "checked" in values,
            }


def _model(model_id: str, **overrides: Any) -> dict[str, Any]:
    row = {
        "model_id": model_id,
        "signal_name": "ha_1m",
        "batch_date": "2026-12-03",
        "cashflow_net_usd": 1000.0,
        "max_drawdown_pct": 10.0,
        "ann_vol_pct": 10.0,
        "equity_r2": 0.5,
        "active_trading_pct": 80.0,
        "weekly_positive_cf_pct": 55.0,
        "weekly_count": 100,
        "closed_trades_count": 100,
        "would_liquidate": False,
        "cashflow_to_dd_ratio": 100.0,
        "mtm_return_pct": 10.0,
    }
    row.update(overrides)
    return row


# Run the emitted gate functions and event listeners, with only unrelated chart
# dependencies stubbed. The real ranking renderer exercises the failure badges.
_NODE_HARNESS = r"""
const fs = require('fs');
const vm = require('vm');
const input = JSON.parse(fs.readFileSync(0, 'utf8'));
const script = input.script;
new vm.Script(script); // Syntax-check the entire generated dashboard, too.
function between(start, end) {
  const first = script.indexOf(start);
  const last = script.indexOf(end, first);
  if (first < 0 || last < 0) throw new Error(`Missing dashboard section: ${start}`);
  return script.slice(first, last);
}
const nodes = new Map();
function element(initial = {}) {
  const listeners = new Map();
  return Object.assign({
    value: '', checked: false, textContent: '', children: [], className: '',
    classList: {toggle() {}},
    addEventListener(type, callback) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(callback);
    },
    dispatch(type) {
      const callbacks = listeners.get(type) || [];
      if (!callbacks.length) throw new Error(`No ${type} listener on ${this.id}`);
      callbacks.forEach(callback => callback({target: this}));
    },
    appendChild(child) { this.children.push(child); },
    set innerHTML(value) { this.markup = value; this.children = []; },
    get innerHTML() { return this.markup || ''; }
  }, initial);
}
for (const [id, initial] of Object.entries(input.elements)) {
  nodes.set(id, element(Object.assign({id}, initial)));
}
const document = {
  getElementById(id) { return nodes.get(id) || null; },
  createElement() { return element(); }
};
const dependencies = `
const assert = require('assert/strict');
let activePanelScope = 'daily';
let currentTab = 'ranking';
let selectedId = null;
let cachedWindowData = null;
let cachedWindowKey = '';
const visibleIds = new Set();
const renderInspector = () => {};
const updateLookbackUi = () => {};
const renderDailyPillsAndTables = () => {};
const drawAllDailyCharts = () => {};
const getPoolModels = () => computeBetaRankedPool().top;
const fmtUsd = value => '$' + Number(value || 0).toFixed(2);
const fmtPct = value => Number(value || 0).toFixed(2) + '%';
const escHtml = value => String(value ?? '').replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
const node = id => document.getElementById(id);
const rowHtml = id => node('rank-body').children.find(row => row.innerHTML.includes(id)).innerHTML;
`;
const program = dependencies
  + between('const PAYLOAD = ', 'let activePanelScope = ')
  + between('function syncBetaGateUi()', 'function renderAllModelsTable()')
  + between('["rank-mode",', '\n    [\n      ["t9-scope-all"')
  + '\nsyncBetaGateUi();\n'
  + input.assertions;
vm.runInNewContext(program, {require, document}, {timeout: 10000});
"""


class TestBetaActivityGate(unittest.TestCase):
    def _run_js(
        self,
        assertions: str,
        *,
        models: list[dict[str, Any]] | None = None,
        threshold: float | None = None,
    ) -> None:
        node_bin = shutil.which("node")
        if not node_bin:
            self.skipTest("node not installed")
        rows = models if models is not None else [_model("beta_activity")]
        hard_gates: dict[str, Any] = {"max_drawdown_pct_limit": 40.0}
        if threshold is not None:
            hard_gates["min_active_trading_pct"] = threshold
        html = render_dashboard_html(
            batch_date="2026-12-03",
            batch_metrics=rows,
            all_models_metrics=rows,
            ranking_board={"ranking_rule": {"hard_gates": hard_gates, "top_n": 9}},
        )
        match = re.search(r"<script>([\s\S]*?)</script>", html)
        self.assertIsNotNone(match)
        parser = _DashboardElements()
        parser.feed(html)
        proc = subprocess.run(
            [node_bin, "-e", _NODE_HARNESS],
            input=json.dumps({
                "script": match.group(1),  # type: ignore[union-attr]
                "elements": parser.elements,
                "assertions": assertions,
            }),
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stderr or proc.stdout)

    def test_activity_boundary_uses_unrounded_metric_and_truthful_badge(self) -> None:
        rows = [
            _model("beta_below", active_trading_pct=69.99),
            _model("beta_equal", active_trading_pct=70.0),
            _model("beta_above", active_trading_pct=70.01),
        ]
        self._run_js(r"""
const pool = computeBetaRankedPool();
assert.deepEqual(pool.qual.map(m => m.model_id), ['beta_equal', 'beta_above']);
assert.deepEqual(pool.top.map(m => m.model_id), ['beta_equal', 'beta_above']);
for (const m of pool.rows) {
  assert.equal(m.passGate, betaPassesGate(m));
  assert.equal(m.passGate, m.gateReasons.length === 0);
}
const below = pool.rows.find(m => m.model_id === 'beta_below');
assert.equal(below.gateReasons.length, 1);
assert.match(below.gateReasons[0], /Activity/);
assert.doesNotMatch(below.gateReasons[0], /CF/);
renderRanking();
assert.match(rowHtml('beta_below'), /Activity/);
assert.match(rowHtml('beta_below'), /69\.99%/);
assert.doesNotMatch(rowHtml('beta_below'), /CF&lt;|CF <|CF&lt;\$/);
assert.match(rowHtml('beta_equal'), /badge-pass/);
assert.match(rowHtml('beta_equal'), /70\.00%/);
assert.match(rowHtml('beta_above'), /badge-pass/);
assert.match(rowHtml('beta_above'), /70\.01%/);
assert.match(node('kpi-gate').textContent, /Activity.*70/);
""", models=rows)

    def test_all_failed_gates_are_reported_by_ranking_and_negative_cf_is_not_gated(self) -> None:
        self._run_js(r"""
assert.equal(node('min-cf-input'), null);
assert.equal(node('t9-min-cf'), null);
assert.equal('minCf' in DEFAULT_BETA_GATES, false);
assert.equal('minCf' in BETA_GATES, false);

const m = PAYLOAD.models[0];
const reasons = betaGateReasons(m);
assert.equal(reasons.length, 5);
for (const expected of ['LIQ', 'DD', 'VOL', 'R', 'Activity']) {
  assert.ok(reasons.some(reason => reason.includes(expected)), expected);
}
assert.ok(reasons.every(reason => !reason.includes('CF')));
assert.equal(betaPassesGate(m), false);

const negCfPass = PAYLOAD.models[1];
assert.deepEqual(betaGateReasons(negCfPass), []);
assert.equal(betaPassesGate(negCfPass), true);
BETA_GATES.mode = 'mtm';
const pool = computeBetaRankedPool();
assert.deepEqual(pool.qual.map(x => x.model_id), ['beta_neg_cf_high_mtm']);
assert.deepEqual(pool.top.map(x => x.model_id), ['beta_neg_cf_high_mtm']);

renderRanking();
const failHtml = rowHtml(m.model_id);
for (const reason of reasons) assert.ok(failHtml.includes(escHtml(reason)), reason);
const passHtml = rowHtml(negCfPass.model_id);
assert.match(passHtml, /badge-pass/);
assert.match(passHtml, /#1/);
assert.match(passHtml, /class="num neg"[^>]*>\$-250\.00|<td class="num neg"[^>]*>-\$250\.00/);
""", models=[
            _model(
                "beta_multi_failure", would_liquidate=True, max_drawdown_pct=41.0,
                ann_vol_pct=23.0, equity_r2=0.01, cashflow_net_usd=-1.0,
                active_trading_pct=65.0,
            ),
            _model(
                "beta_neg_cf_high_mtm", cashflow_net_usd=-250.0, avg_weekly_cf_usd=-2.5,
                cashflow_pct=-2.5, mtm_return_pct=28.0, equity_r2=0.82,
            ),
        ])

    def test_invalid_metrics_fail_closed_with_truthful_reasons_and_existing_bypasses(self) -> None:
        self._run_js(r"""
const valid = PAYLOAD.models[0];
const invalid = [
  ['max_drawdown_pct', 'DD'],
  ['ann_vol_pct', 'VOL'],
  ['equity_r2', 'R²'],
  ['active_trading_pct', 'Activity'],
].map(([field, label], index) => ({
  ...valid, model_id: 'beta_invalid_' + index, [field]: 'bad-metric', expectedLabel: label
}));
const proxy = {...valid, model_id: 'beta_invalid_proxy', weekly_positive_cf_pct: 'bad-metric'};
delete proxy.active_trading_pct;
invalid.push({...proxy, expectedLabel: 'Activity'});
const combined = {
  ...valid, model_id: 'beta_invalid_combined', max_drawdown_pct: 'bad-metric',
  ann_vol_pct: 'bad-metric', equity_r2: 'bad-metric', active_trading_pct: 'bad-metric'
};
PAYLOAD.models.splice(0, PAYLOAD.models.length, ...invalid, combined);
const pool = computeBetaRankedPool();
assert.equal(pool.qual.length, 0);
for (const m of invalid) {
  const reasons = betaGateReasons(m);
  assert.equal(reasons.length, 1, m.model_id);
  assert.match(reasons[0], /ข้อมูลไม่ถูกต้อง/, m.model_id);
  assert.ok(reasons[0].startsWith(m.expectedLabel + ':'), m.model_id);
  assert.equal(betaPassesGate(m), false, m.model_id);
}
assert.match(betaGateReasons(proxy)[0], /Wk\+ proxy/);
assert.match(betaActivityText(proxy), /ข้อมูลไม่ถูกต้อง.*Wk\+ proxy/);
assert.doesNotMatch(betaActivityText(proxy), /NaN/);
assert.equal(betaGateReasons(combined).length, 4);
renderRanking();
for (const m of pool.rows) {
  assert.equal(m.passGate, m.gateReasons.length === 0, m.model_id);
  assert.equal(m.passGate, betaPassesGate(m), m.model_id);
  const html = rowHtml(m.model_id);
  assert.match(html, /badge-fail/, m.model_id);
  for (const reason of m.gateReasons) assert.ok(html.includes(escHtml(reason)), reason);
}
const optionalOnly = {...valid, ann_vol_pct: 'bad-metric', equity_r2: 'bad-metric', active_trading_pct: 'bad-metric'};
BETA_GATES.maxVol = 60;
BETA_GATES.minR2 = 0;
BETA_GATES.minActivePct = 0;
assert.equal(betaPassesGate(optionalOnly), true, 'Disabled optional gates retain their bypasses');
Object.assign(BETA_GATES, DEFAULT_BETA_GATES);
const legacy = {...valid, active_trading_pct: 'bad-metric', weekly_count: 0, closed_trades_count: 1};
assert.equal(betaPassesGate(legacy), true, 'Existing legacy Activity exemption remains');
assert.equal(betaPassesGate({...legacy, closed_trades_count: 0}), false, 'No trades means no legacy exemption');
""")

    def test_legacy_activity_exception_matches_backend_and_proxy_is_labeled(self) -> None:
        rows = [
            _model("beta_zero_no_trades", active_trading_pct=0.0, weekly_count=0, closed_trades_count=0),
            _model("beta_zero_with_trades", active_trading_pct=0.0, weekly_count=0, closed_trades_count=1),
            _model("beta_known_weeks_no_activity", active_trading_pct=0.0, weekly_count=1),
            _model("beta_actual_beats_proxy", active_trading_pct=0.0, weekly_positive_cf_pct=100.0),
        ]
        for model_id, proxy, weeks, trades in [
            ("beta_proxy_below", 69.99, 100, 10),
            ("beta_proxy_equal", 70.0, 100, 10),
            ("beta_proxy_no_weeks", 0.0, 0, 1),
            ("beta_proxy_no_trades", 0.0, 0, 0),
        ]:
            row = _model(model_id, weekly_positive_cf_pct=proxy, weekly_count=weeks, closed_trades_count=trades)
            del row["active_trading_pct"]
            rows.append(row)
        missing = _model("beta_missing_activity", weekly_count=0, closed_trades_count=0)
        del missing["active_trading_pct"]
        del missing["weekly_positive_cf_pct"]
        rows.append(missing)
        expected = {m["model_id"]: not BetaModelStore.evaluate_hard_gates(m) for m in rows}
        self._run_js("const expected = " + json.dumps(expected) + r""";
for (const m of PAYLOAD.models) {
  assert.equal(betaPassesGate(m), expected[m.model_id], m.model_id);
}
const actual = betaActivityInfo(PAYLOAD.models.find(m => m.model_id === 'beta_actual_beats_proxy'));
assert.equal(actual.value, 0);
assert.equal(actual.isProxy, false);
const proxyModel = PAYLOAD.models.find(m => m.model_id === 'beta_proxy_below');
const proxy = betaActivityInfo(proxyModel);
assert.equal(proxy.value, 69.99);
assert.equal(proxy.isProxy, true);
assert.match(betaGateReasons(proxyModel).join(' '), /Wk\+ proxy/);
renderRanking();
assert.match(rowHtml('beta_proxy_equal'), /Wk\+ proxy/);
assert.doesNotMatch(rowHtml('beta_actual_beats_proxy'), /Wk\+ proxy/);
assert.match(rowHtml('beta_missing_activity'), /ไม่มีข้อมูล/);
assert.equal(betaActivityInfo(PAYLOAD.models.find(m => m.model_id === 'beta_missing_activity')).missing, true);
""", models=rows)

    def test_activity_controls_sync_input_change_and_both_reset_buttons(self) -> None:
        self._run_js(r"""
const originalPayload = JSON.stringify(PAYLOAD);
const ids = ['activity-slider', 'activity-input', 't9-activity-slider', 't9-activity-input'];
const expectThreshold = value => {
  assert.equal(BETA_GATES.minActivePct, value);
  for (const id of ids) assert.equal(Number(node(id).value), value, id);
  for (const id of ['activity-label', 't9-activity-label']) {
    assert.ok(node(id).textContent.includes(String(value)), id);
  }
};
for (const id of ids) {
  assert.equal(node(id).attrs.min, '0');
  assert.equal(node(id).attrs.max, '100');
}
for (const [id, event, value] of [
  ['activity-slider', 'input', 69.99],
  ['t9-activity-slider', 'change', 70.01],
  ['activity-input', 'change', 0],
  ['t9-activity-input', 'input', 100],
  ['activity-slider', 'change', 60],
  ['t9-activity-slider', 'input', 80],
  ['activity-input', 'input', 75.5],
  ['t9-activity-input', 'change', 65.25],
]) {
  node(id).value = String(value);
  node(id).dispatch(event);
  expectThreshold(value);
}
node('activity-input').value = '-5';
node('activity-input').dispatch('change');
expectThreshold(0);
node('t9-activity-input').value = '105';
node('t9-activity-input').dispatch('input');
expectThreshold(100);
for (const invalid of ['', 'invalid', 'Infinity']) {
  node('activity-input').value = invalid;
  node('activity-input').dispatch('change');
  expectThreshold(100);
}
document.activeElement = node('activity-input');
node('activity-input').value = '70.00';
node('activity-input').dispatch('input');
expectThreshold(70);
assert.equal(node('activity-input').value, '70.00', 'Preserve the focused decimal editing state');
assert.equal(node('t9-activity-input').value, '70');
document.activeElement = null;
syncBetaGateUi();
assert.equal(node('activity-input').value, '70');
for (const resetId of ['btn-gate-reset', 't9-gate-reset']) {
  node('activity-slider').value = '22';
  node('activity-slider').dispatch('input');
  node(resetId).dispatch('click');
  expectThreshold(70);
}
node('dd-slider').value = '20';
node('dd-slider').dispatch('input');
activePanelScope = 'top9';
node('t9-activity-slider').value = '90';
node('t9-activity-slider').dispatch('change');
expectThreshold(90);
assert.equal(BETA_GATES.ddCap, 20);
assert.equal(BETA_GATES.maxVol, 22);
assert.equal(BETA_GATES.minR2, 0.05);
assert.equal('minCf' in BETA_GATES, false);
assert.equal(BETA_GATES.noLiq, true);
assert.equal(computeBetaRankedPool().top.length, 0);
assert.equal(visibleIds.size, 0);
assert.equal(JSON.stringify(PAYLOAD), originalPayload, 'UI filtering must not mutate source metrics or policy');
""")

    def test_activity_defaults_and_reset_follow_ranking_policy_including_zero(self) -> None:
        for threshold in [None, 82.5, 0.0]:
            with self.subTest(threshold=threshold):
                expected = 70.0 if threshold is None else threshold
                self._run_js("const expected = " + json.dumps(expected) + r""";
assert.equal(DEFAULT_BETA_GATES.minActivePct, expected);
assert.equal(BETA_GATES.minActivePct, expected);
for (const id of ['activity-slider', 'activity-input', 't9-activity-slider', 't9-activity-input']) {
  assert.equal(Number(node(id).value), expected, id);
}
node('t9-activity-input').value = '17';
node('t9-activity-input').dispatch('change');
node('t9-gate-reset').dispatch('click');
assert.equal(BETA_GATES.minActivePct, expected);
assert.equal(betaPassesGate(PAYLOAD.models[0]), expected <= 0);
""", models=[_model("beta_zero_activity", active_trading_pct=0.0)], threshold=threshold)

    def test_weekly_cf_ranking_mode_and_top30_selector(self) -> None:
        rows = [
            _model(
                f"beta_m_{idx:02d}",
                trial_number=idx,
                cashflow_net_usd=float(4000 - idx * 50),
                avg_weekly_cf_usd=float(idx * 3.5),
                max_drawdown_pct=12.0 + (idx % 5),
            )
            for idx in range(1, 35)
        ]
        # Tie on avg_weekly_cf_usd with highest weekly CF (119.0) to verify cashflow_net_usd -> max_dd tie-break,
        # plus one model with missing/invalid avg_weekly_cf_usd that must sink cleanly to the bottom.
        rows.append(
            _model(
                "beta_tie_higher_cf",
                trial_number=90,
                cashflow_net_usd=9000.0,
                avg_weekly_cf_usd=119.0,
                max_drawdown_pct=18.0,
            )
        )
        rows.append(
            _model(
                "beta_missing_weekly_cf",
                trial_number=91,
                cashflow_net_usd=99999.0,
                avg_weekly_cf_usd=None,
                max_drawdown_pct=5.0,
            )
        )

        html = render_dashboard_html(
            batch_date="2026-12-27",
            batch_metrics=rows[:5],
            all_models_metrics=rows,
            ranking_board={"ranking_rule": {"hard_gates": {"max_drawdown_pct_limit": 40.0}, "top_n": 9}},
        )
        self.assertIn('<option value="weekly_cf">CF / Week สูงสุด → ต่ำสุด</option>', html)
        self.assertIn('<option value="weekly_cf">CF / Week สูงสุด → ต่ำสุด (Avg Weekly CF)</option>', html)
        self.assertIn('id="t9-topn" type="number" min="3" max="30"', html)
        self.assertIn('id="rank-topn" type="number" min="3" max="30"', html)

        self._run_js(r"""
assert.equal(node('rank-topn').attrs.max, '30');
assert.equal(node('t9-topn').attrs.max, '30');

node('rank-mode').value = 'weekly_cf';
node('rank-mode').dispatch('change');
assert.equal(BETA_GATES.mode, 'weekly_cf');
assert.equal(node('t9-rank-mode').value, 'weekly_cf');

node('rank-topn').value = '30';
node('rank-topn').dispatch('input');
assert.equal(BETA_GATES.topN, 30);
assert.equal(node('t9-topn').value, '30');
assert.match(node('rank-board-title').textContent, /Top-30.*CF \/ Week/);
assert.match(node('btn-open-top9-panels').textContent, /Top-30/);

const pool = computeBetaRankedPool();
assert.equal(pool.top.length, 30);
assert.equal(pool.top[0].model_id, 'beta_tie_higher_cf');
assert.equal(pool.top[1].model_id, 'beta_m_34');
assert.equal(pool.top[2].model_id, 'beta_m_33');
assert.equal(pool.qual[pool.qual.length - 1].model_id, 'beta_missing_weekly_cf');

// Verify strictly descending avg_weekly_cf_usd across Top-30
for (let i = 1; i < pool.top.length; i++) {
  assert.ok(
    Number(pool.top[i - 1].avg_weekly_cf_usd) >= Number(pool.top[i].avg_weekly_cf_usd),
    `weekly_cf not descending at index ${i}`
  );
}
assert.equal(node('rank-body').children.length, 30);
assert.match(node('kpi-top1-sub').textContent, /Avg Wk \$119\.00\/wk/);

// Sync from t9 controls and clamp > 30 to 30
node('t9-topn').value = '45';
node('t9-topn').dispatch('change');
assert.equal(BETA_GATES.topN, 30);
assert.equal(node('rank-topn').value, '30');
assert.equal(node('t9-topn').value, '30');

// Reset restores defaults
node('btn-gate-reset').dispatch('click');
assert.equal(BETA_GATES.mode, 'cashflow_dd');
assert.equal(BETA_GATES.topN, 9);
""", models=rows)

    def test_select_dashboard_series_ids_includes_top30_weekly_cf_and_portal_options(self) -> None:
        import importlib.util

        spec = importlib.util.spec_from_file_location("beta_mining_cli", REPO_ROOT / "scripts" / "beta_mining.py")
        assert spec is not None and spec.loader is not None
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)

        # 35 long-window models with higher cumulative CF but modest weekly CF,
        # plus 30 high weekly-CF models with lower cumulative CF.
        long_models = [
            _model(f"beta_long_{i:02d}", cashflow_net_usd=10000.0 - i, avg_weekly_cf_usd=10.0)
            for i in range(35)
        ]
        weekly_leaders = [
            _model(f"beta_wk_{i:02d}", cashflow_net_usd=500.0 + i, avg_weekly_cf_usd=200.0 - i)
            for i in range(30)
        ]
        all_models = long_models + weekly_leaders
        selected = set(mod._select_dashboard_series_ids([], all_models, {"top_ranked": []}, {}))
        for i in range(30):
            self.assertIn(f"beta_wk_{i:02d}", selected)
            self.assertIn(f"beta_long_{i:02d}", selected)

        from alpha_mining.research.alpha_dashboard import render_dashboard_html as render_alpha_html
        from alpha_mining.research.model_library import render_model_library_html

        alpha_html = render_alpha_html(
            batch_date="2026-12-27",
            batch_metrics=[],
            all_models_metrics=[],
            ranking_board={"top_ranked": [], "disqualified": [], "ranking_rule": {}},
            batch_series={},
        )
        self.assertIn('id="g-topn" type="number" min="3" max="30"', alpha_html)
        self.assertIn("Math.min(30,Number(", alpha_html)

        lib_html = render_model_library_html({"models": [], "generated_at_utc": "2026-12-27T00:00:00Z"})
        self.assertIn('<option value="weekly_cf">', lib_html)
        node_bin = shutil.which("node")
        if node_bin:
            scripts = re.findall(r"<script[^>]*>([\s\S]*?)</script>", lib_html)
            self.assertTrue(scripts)
            for code in scripts:
                res = subprocess.run([node_bin, "-e", "new (require('vm').Script)(require('fs').readFileSync(0,'utf8'))"], input=code, capture_output=True, text=True, encoding="utf-8", check=False)
                self.assertEqual(res.returncode, 0, res.stderr)


if __name__ == "__main__":
    unittest.main()
