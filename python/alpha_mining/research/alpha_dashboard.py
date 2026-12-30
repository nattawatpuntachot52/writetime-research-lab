"""Alpha Mining Markdown summary, self-contained 9-panel HTML dashboard and archive hub.

100% offline (zero CDN, zero external requests). Panels (Daily Batch tab, all models of the day
across XAUUSD + ETHUSDT and every timeframe, Round 1 + Round 2 accumulated):
    01 Equity Return %            02 Drawdown %               03 Net Return vs Buy & Hold %
    04 In-Sample vs OOS Sharpe    05 Risk / Return scatter    06 Exposure % & Win Rate %
    07 Trades & Profit Factor     08 Beta & Corr vs Underlying 09 Daily-Return Correlation Matrix
plus symbol/round filters, clickable legend pills, a sortable performance table, the cumulative
Top-9 board (overall + per symbol, with Deflated-Sharpe haircut) and the full model catalog.
"""

from __future__ import annotations

import html
import json
import re
from typing import Any, Mapping, Sequence

from .portal_hub import humanize_alpha_model
from .stability import stability_from_alpha_series

_SAFE_DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
DEFAULT_CENTRAL_HUB_HREF = "../../../index.html"
DEFAULT_BETA_HUB_HREF = "../../../beta/index.html"  # GitHub Pages: /alpha/daily/<date>/ -> /beta/index.html


def _safe_inline_json(payload: Any) -> str:
    return json.dumps(payload, separators=(",", ":"), ensure_ascii=False).replace("<", "\\u003c").replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")


def _model_short(m: dict[str, Any]) -> str:
    return f"{m.get('symbol', '?')} {m.get('timeframe', '?')} {m.get('family', '?')}"


def render_daily_summary_markdown(
    *,
    batch_date: str,
    batch_metrics: Sequence[dict[str, Any]],
    ranking_board: dict[str, Any],
) -> str:
    rule = ranking_board.get("ranking_rule", {})
    gates = rule.get("hard_gates", {})
    mt = rule.get("multiple_testing", {})
    top_n = rule.get("top_n", 9)
    by_sym: dict[str, int] = {}
    for m in batch_metrics:
        by_sym[str(m.get("symbol"))] = by_sym.get(str(m.get("symbol")), 0) + 1
    rounds = sorted({int(m["round_no"]) for m in batch_metrics if m.get("round_no") is not None})
    lines = [
        f"# Alpha_mining — Alpha Mining Daily Summary ({batch_date})",
        "",
        f"- **Generated (UTC):** `{ranking_board.get('generated_at_utc', '')}`",
        f"- **Models Tested Today:** `{len(batch_metrics)}` ("
        + ", ".join(f"`{k}`: {v}" for k, v in sorted(by_sym.items()))
        + f") | **Rounds:** `{rounds or [1]}` | **Cumulative Trials (`N_trials`):** `{ranking_board.get('total_trials', 0)}`",
        f"- **Top-{top_n} Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, "
        f"`trades >= {gates.get('min_trades', 30)}`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= {gates.get('max_drawdown_pct_limit', 50):g}%`",
        f"- **Multiple-testing:** expected max daily Sharpe under H0 for `N={mt.get('n_trials', '?')}` trials = `{mt.get('expected_max_daily_sharpe_h0', '?')}`; `DSR≈` is the probability a model beats that haircut.",
        "- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).",
        "",
        f"## 1. โมเดลที่ Mine วันนี้ ({batch_date} — {len(batch_metrics)} โมเดล)",
        "",
        "| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |",
        "|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for m in batch_metrics:
        pnl_cell = (
            f"${float(m.get('net_pnl_usd', 0)):+,.0f}"
            if m.get("net_pnl_usd") is not None
            else f"${(float(m.get('ending_equity_usd', 0)) - float(m.get('initial_capital', 0))):+,.0f}"
        )
        lines.append(
            f"| `{m['model_id']}` | {m.get('symbol')} | {m.get('timeframe')} | {m.get('direction')} "
            f"| {float(m.get('total_return_pct', 0)):+.1f}% | {pnl_cell} | {float(m.get('cagr_pct', 0)):+.1f}% "
            f"| {float(m.get('max_drawdown_pct', 0)):.1f}% | {float(m.get('sharpe_daily_ann', 0)):.2f} "
            f"| {float(m.get('sortino_daily_ann', 0)):.2f} | {int(m.get('trades', 0)):,} "
            f"| {float(m.get('win_rate_pct', 0)):.1f}% | {float(m.get('profit_factor', 0)):.2f} "
            f"| {float(m.get('buy_hold_return_pct', 0)):+.1f}% |"
        )
    lines.extend(
        [
            "",
            f"## 2. Cumulative Top-{top_n} Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)",
            "",
            "| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |",
            "|---:|---|---|---|---:|---:|---:|---:|---:|---|",
        ]
    )
    top_rows = ranking_board.get("top_ranked", [])
    if not top_rows:
        lines.append("| - | ยังไม่มีโมเดลที่ผ่าน Hard Gate | - | - | - | - | - | - | - | - |")
    for r in top_rows:
        lines.append(
            f"| **#{r['rank']}** | `{r['model_id']}` | {r.get('symbol')} | {r.get('timeframe')} "
            f"| {float(r.get('sharpe_daily_ann', 0)):.2f} | {float(r.get('total_return_pct', 0)):+.1f}% "
            f"| {float(r.get('max_drawdown_pct', 0)):.1f}% | {int(r.get('trades', 0)):,} "
            f"| {float(r.get('dsr_approx', 0)):.2f} | `{r.get('batch_date', '')}` |"
        )
    disq_today = [d for d in ranking_board.get("disqualified", []) if d.get("model_id") in {m["model_id"] for m in batch_metrics}]
    if disq_today:
        lines.extend(["", "### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate", ""])
        for d in disq_today:
            lines.append(f"- `{d['model_id']}`: เหตุผล `{', '.join(d.get('disqualify_reasons', []))}`")
    lines.append("")
    return "\n".join(lines)


_DASHBOARD_TEMPLATE = r"""<!DOCTYPE html>
<html lang="th">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>__TITLE__</title>
<style>
:root{--bg:#0b1017;--card:#121923;--surf:#192331;--bd:#263244;--fg:#e6edf6;--mut:#8ea0b8;--pri:#3b82f6;--ok:#22c55e;--warn:#f59e0b;--err:#ef4444;--grid:rgba(148,163,184,.14);--axis:#94a3b8}
*{box-sizing:border-box}body{margin:0;padding:18px 20px 36px;background:var(--bg);color:var(--fg);font:13px/1.45 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;overflow-x:hidden}
.wrap{max-width:1460px;margin:0 auto;display:flex;flex-direction:column;gap:14px}
.wrap>*{min-width:0;max-width:100%}
@media(max-width:640px){body{padding:12px 10px 28px}input.srch{min-width:0;width:100%;max-width:100%}}
.header{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;padding-bottom:12px;border-bottom:1px solid var(--bd)}
h1{margin:0;font-size:19px}.sub{color:var(--mut);font-size:12px;margin-top:3px}
.row{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
button,a.nav{cursor:pointer;border:1px solid var(--bd);border-radius:8px;padding:7px 12px;min-height:32px;display:inline-flex;align-items:center;justify-content:center;font-size:12px;font-weight:600;background:var(--card);color:var(--fg);text-decoration:none}
button:hover,a.nav:hover{border-color:var(--pri)}button.active{background:var(--pri);border-color:var(--pri);color:#fff}
body.in-iframe .portal-bar{display:none!important}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:12px}
.card{background:var(--card);border:1px solid var(--bd);border-radius:12px;padding:12px 14px;min-width:0;overflow:hidden}
.kl{color:var(--mut);font-size:12px}.kv{font-size:20px;font-weight:700;font-family:ui-monospace,Menlo,monospace;margin-top:2px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.ks{color:var(--mut);font-size:11.5px;margin-top:2px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.bar{display:flex;flex-wrap:wrap;gap:8px;align-items:center;background:var(--card);border:1px solid var(--bd);border-radius:12px;padding:10px 14px}
.gate-bar{display:flex;flex-direction:column;gap:10px;background:var(--card);border:1px solid var(--bd);border-radius:12px;padding:12px 14px;margin-bottom:14px}
.gate-tier{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between}
.gate-tier+.gate-tier{padding-top:10px;border-top:1px solid var(--bd)}
.gate-grp{display:flex;flex-wrap:wrap;gap:10px;align-items:center}
.gate-lbl{display:inline-flex;align-items:center;gap:6px;font-size:12px;color:var(--fg);min-height:32px}
.gate-lbl input[type="number"]{width:64px;min-height:32px;padding:4px 6px;border-radius:6px;border:1px solid var(--bd);background:var(--surf);color:var(--fg);font:600 12px ui-monospace,Menlo,monospace}
.gate-lbl input[type="range"]{width:96px;accent-color:var(--pri)}
.gate-lbl select,input.srch{min-height:32px;padding:5px 9px;border-radius:7px;border:1px solid var(--bd);background:var(--surf);color:var(--fg);font:600 12px -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif}
input.srch{min-width:210px}
.seg-bar{display:inline-flex;flex-wrap:wrap;max-width:100%;gap:4px;background:var(--surf);border:1px solid var(--bd);border-radius:9px;padding:3px}
.seg-btn{cursor:pointer;border:0;border-radius:7px;padding:5px 10px;min-height:32px;background:transparent;color:var(--mut);font-size:12px;font-weight:700}
.seg-btn:hover{color:var(--fg);background:#202d3f}
.seg-btn.active{background:var(--pri);color:#fff}
select.dnav{cursor:pointer;border:1px solid var(--bd);border-radius:8px;padding:6px 10px;min-height:32px;font:600 12px ui-monospace,Menlo,monospace;background:var(--surf);color:var(--fg)}
select.dnav:hover{border-color:var(--pri)}
.pill{display:inline-flex;align-items:center;gap:7px;padding:5px 10px;min-height:32px;border-radius:999px;border:1px solid var(--bd);background:var(--surf);font:600 12px ui-monospace,Menlo,monospace;cursor:pointer;user-select:none}
.pill.off{opacity:.35}.dot{width:9px;height:9px;border-radius:50%}
.grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}.wide{grid-column:1/-1}
@media(max-width:980px){.grid{grid-template-columns:1fr}}
.panel{background:var(--card);border:1px solid var(--bd);border-radius:12px;padding:12px 14px 10px;min-width:0}
.ph{display:flex;justify-content:space-between;gap:6px;border-bottom:1px solid var(--bd);padding-bottom:7px;margin-bottom:6px;flex-wrap:wrap}
.pt{font-weight:700;font-size:13px}.ps{color:var(--mut);font:11px ui-monospace,Menlo,monospace}
.cv{position:relative;width:100%;height:300px}.cv canvas{width:100%;height:100%;display:block}
table{border-collapse:collapse;width:100%;table-layout:fixed;font-size:12px;font-variant-numeric:tabular-nums}
th,td{padding:8px 8px;border-bottom:1px solid var(--bd);text-align:right;vertical-align:middle}
th{cursor:pointer;color:var(--mut);background:var(--surf);font-size:11px;text-transform:uppercase;letter-spacing:.03em;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
th:first-child,td:first-child,td.l,th.l{text-align:left}
th.c,td.c{text-align:center}
tbody tr{cursor:pointer;transition:background .12s ease}
tbody tr:hover{background:var(--surf)}
.tw{width:100%;overflow-x:hidden}.pos{color:var(--ok);font-weight:700}.neg{color:var(--err);font-weight:700}.mut{color:var(--mut)}
@media(max-width:820px){.tw{overflow-x:auto}table{min-width:840px}}
.m-title{display:block;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:700}
.sub-line{display:block;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font:11px ui-monospace,Menlo,monospace;color:var(--mut);margin-top:2px}
.gsr-tags{display:inline-flex;flex-wrap:wrap;gap:4px;margin-top:3px}
.gsr-chip{display:inline-block;padding:1px 6px;border-radius:5px;background:rgba(20,184,166,.15);color:#2dd4bf;font:700 10.5px/1.35 ui-monospace,Menlo,monospace}
.pbar{width:100%;height:4px;border-radius:999px;background:#223044;overflow:hidden;margin-top:4px}
.pbar-fill{height:100%;border-radius:999px;background:var(--err)}
.open-mini{cursor:pointer;padding:5px 9px;min-height:32px;border-radius:7px;border:1px solid var(--bd);background:var(--surf);color:var(--fg);font-size:11px;font-weight:700}
.open-mini:hover{border-color:#22d3ee;color:#22d3ee}
.pager-bar{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;padding:10px 12px;background:var(--surf);border-top:1px solid var(--bd);font-size:12px}
.badge{display:inline-block;padding:2px 7px;border-radius:6px;font-size:11px;font-weight:700;background:var(--surf);border:1px solid var(--bd);white-space:nowrap}
.badge.xau{color:#fbbf24;border-color:#fbbf24}.badge.eth{color:#93c5fd;border-color:#93c5fd}.badge.nas{color:#c084fc;border-color:#c084fc}.badge.gsr{color:#2dd4bf;border-color:#2dd4bf}
#tip{position:fixed;pointer-events:none;background:rgba(11,16,23,.96);border:1px solid var(--bd);border-radius:8px;padding:6px 9px;font:11px ui-monospace,Menlo,monospace;z-index:9;display:none;max-width:420px;white-space:pre-line}
.hidden{display:none!important}.note{color:var(--mut);font-size:12px}
.portal-bar{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;background:#0f1722;border:1px solid var(--bd);border-radius:12px;padding:10px 14px}
.portal-pills{display:flex;flex-wrap:wrap;gap:7px;align-items:center}
.pp{display:inline-flex;align-items:center;padding:6px 12px;min-height:32px;border-radius:999px;font-size:12px;font-weight:700;text-decoration:none;border:1px solid var(--bd);background:var(--surf);color:var(--fg);cursor:pointer}
.pp:hover{border-color:var(--fg)}.pp.xau-on{background:#f59e0b;color:#0b1017;border-color:#f59e0b}.pp.eth-on{background:#06b6d4;color:#061318;border-color:#06b6d4}.pp.nas-on{background:#a855f7;color:#ffffff;border-color:#a855f7}.pp.gsr-on{background:#14b8a6;color:#041514;border-color:#14b8a6}.pp.all-on{background:var(--fg);color:var(--bg);border-color:var(--fg)}.pp.b-go{color:#60a5fa;border-color:rgba(59,130,246,.45);background:rgba(59,130,246,.12)}
.drawer-backdrop{position:fixed;inset:0;z-index:60;background:rgba(6,10,18,.64);backdrop-filter:blur(2px);display:none;justify-content:flex-end}
.drawer-backdrop.open{display:flex}
.alpha-drawer{width:min(490px,94vw);height:100%;overflow-y:auto;background:var(--card);border-left:1px solid #334663;padding:18px 20px 28px;display:flex;flex-direction:column;gap:12px;box-shadow:-14px 0 36px rgba(0,0,0,.48)}
.mgrid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px}
.mbox{background:var(--surf);border:1px solid var(--bd);border-radius:9px;padding:9px 10px}
.ml{color:var(--mut);font-size:11px;font-weight:600}.mv{font:700 13.5px ui-monospace,Menlo,monospace;margin-top:2px}
.spark-box{width:100%;height:150px;background:var(--surf);border:1px solid var(--bd);border-radius:10px;padding:6px}
.spark-box canvas{width:100%;height:100%;display:block}
</style>
</head>
<body>
<div class="wrap">
  <nav class="portal-bar" aria-label="Unified Research Portal Navigation">
    <div class="portal-pills" id="top-cats">
      <a class="pp" href="../../../index.html">หน้าหลัก</a>
      <a class="pp" href="../../../library.html">ห้องสมุดโมเดล</a>
      <a class="pp" data-sym="XAUUSD" href="#sym=XAUUSD">ALPHA · ทองคำ (XAUUSD)</a>
      <a class="pp" data-sym="ETHUSDT" href="#sym=ETHUSDT">ALPHA · ETH</a>
      <a class="pp" data-sym="NASDAQ" href="#sym=NASDAQ">ALPHA · NASDAQ</a>
      <a class="pp" data-sym="GSR" href="#sym=GSR">ALPHA · GSR (XAU/XAG)</a>
      <a class="pp" data-sym="ALL" href="#sym=ALL">ALPHA · ทั้งหมด</a>
      <a class="pp b-go" href="../../../beta/index.html">BETA · ETH Grid</a>
    </div>
    <div class="row" id="nav"></div>
  </nav>
  <div class="header">
    <div><h1 id="title"></h1><div class="sub" id="sub"></div></div>
    <div class="row" id="tabs">
      <button data-tab="daily" class="active">กราฟเปรียบเทียบวันนี้</button>
      <button data-tab="ranking">อันดับ Top 9</button>
      <button data-tab="all">ตารางโมเดลทั้งหมด</button>
    </div>
  </div>
  <div class="kpis" id="kpis"></div>
  <div id="tab-daily">
    <div class="bar" id="legend" style="margin-bottom:14px"></div>
    <div class="grid" id="panels"></div>
    <div class="card" style="margin-top:14px"><div class="pt" style="margin-bottom:8px">ตารางสรุปผลทุกโมเดลในหมวดนี้</div><div class="tw" id="tbl-daily"></div></div>
  </div>
  <div id="tab-ranking" class="hidden">
    <div class="gate-bar" id="alpha-gate-bar">
      <div class="gate-tier">
        <div class="gate-grp">
          <span class="note">โหมดจัดอันดับ:</span>
          <div class="seg-bar" id="g-mode-pills" role="group" aria-label="โหมดจัดอันดับ Alpha">
            <button type="button" class="seg-btn active" data-mode="sharpe">Sharpe → DD</button>
            <button type="button" class="seg-btn" data-mode="stable_sharpe">ความนิ่ง (Sharpe × R²)</button>
            <button type="button" class="seg-btn" data-mode="total_return">กำไรรวม % / $</button>
            <button type="button" class="seg-btn" data-mode="calmar">Calmar (CAGR/DD)</button>
          </div>
          <select id="g-mode" aria-label="จัดเรียง Alpha">
            <option value="sharpe" selected>Full Sharpe → Max DD (ค่าเริ่มต้น)</option>
            <option value="stable_sharpe">ความนิ่ง (Sharpe × R²)</option>
            <option value="total_return">กำไรรวม % สูงสุด</option>
            <option value="pnl_dd">PnL ÷ Max DD สูงสุด (GSR)</option>
            <option value="calmar">CAGR / Max DD สูงสุด</option>
          </select>
        </div>
        <div class="gate-grp">
          <div class="seg-bar" id="g-topn-pills" role="group" aria-label="จำนวนอันดับ Top N">
            <button type="button" class="seg-btn active" data-topn="9">Top 9</button>
            <button type="button" class="seg-btn" data-topn="15">Top 15</button>
            <button type="button" class="seg-btn" data-topn="30">Top 30</button>
          </div>
          <label class="gate-lbl"><span class="mut">กำหนดเอง</span>
            <input id="g-topn" type="number" min="3" max="30" step="1" value="9" style="width:58px" />
          </label>
          <input id="rank-search" class="srch" type="search" placeholder="ค้นหาโมเดล, hedge_mode, TF..." />
        </div>
      </div>
      <div class="gate-tier">
        <div class="gate-grp">
          <label class="gate-lbl"><span class="mut">Max DD ≤</span>
            <input id="g-dd" type="range" min="10" max="100" step="1" value="50" />
            <b id="g-dd-val" style="font-family:ui-monospace,Menlo,monospace;min-width:38px">50%</b>
          </label>
          <label class="gate-lbl"><span class="mut">Vol ≤</span>
            <input id="g-vol" type="range" min="5" max="100" step="1" value="60" />
            <b id="g-vol-val" style="font-family:ui-monospace,Menlo,monospace;min-width:38px">60%</b>
          </label>
          <label class="gate-lbl"><span class="mut">R² ≥</span>
            <input id="g-r2" type="range" min="0" max="0.95" step="0.05" value="0.25" />
            <b id="g-r2-val" style="font-family:ui-monospace,Menlo,monospace;min-width:34px">0.25</b>
          </label>
          <label class="gate-lbl"><span class="mut">เทรด ≥</span>
            <input id="g-trades" type="number" min="0" max="500" step="5" value="30" />
          </label>
          <label class="gate-lbl"><span class="mut">Sharpe ≥</span>
            <input id="g-sharpe" type="number" min="-5" max="10" step="0.1" value="0" />
          </label>
          <label class="gate-lbl">
            <input id="g-oos-pos" type="checkbox" checked />
            <span>กำไรรวม &gt; 0%</span>
          </label>
        </div>
        <div class="gate-grp">
          <span class="note" id="g-summary"></span>
          <button id="g-reset" type="button">รีเซ็ต Gate</button>
        </div>
      </div>
    </div>
    <div id="rank-tables"></div>
    <div class="card" style="margin-top:14px">
      <div class="ph" style="margin-bottom:10px">
        <span class="pt" id="rank-panels-title">กราฟ 9-Panel — อันดับ Top 9 สะสม</span>
        <span class="ps" id="rank-panels-sub">เปรียบเทียบโมเดลอันดับสูงสุดพร้อมกัน (คลิกชื่อเพื่อเปิด/ปิดเส้น)</span>
      </div>
      <div class="bar" id="rank-legend" style="margin-bottom:12px"></div>
      <div class="grid" id="rank-panels"></div>
    </div>
  </div>
  <div id="tab-all" class="hidden">
    <div class="card" style="padding:0">
      <div class="pager-bar" style="border-top:0;border-bottom:1px solid var(--bd)">
        <div class="row">
          <b style="font-size:13px">แค็ตตาล็อกโมเดล Alpha ทั้งหมด</b>
          <span class="note" id="all-count"></span>
        </div>
        <input id="all-search" class="srch" type="search" placeholder="ค้นหาชื่อโมเดล, hedge_mode, size_mode, TF..." />
      </div>
      <div class="tw" id="tbl-all"></div>
      <div class="pager-bar" id="all-pager"></div>
    </div>
  </div>
  <div class="note" id="foot"></div>
</div>
<div class="drawer-backdrop" id="alpha-drawer-backdrop" aria-hidden="true">
  <aside class="alpha-drawer" id="alpha-drawer" role="dialog" aria-label="รายละเอียดโมเดล Alpha"></aside>
</div>
<div id="tip"></div>
<script>
try{if(typeof window!=="undefined"&&window.parent&&window.parent!==window)document.body.classList.add("in-iframe");}catch(_e){}
const P = __PAYLOAD__;
const COLORS=["#3b82f6","#f59e0b","#22c55e","#ef4444","#a855f7","#14b8a6","#f472b6","#eab308","#60a5fa","#fb923c","#4ade80","#f87171","#c084fc","#2dd4bf","#f9a8d4","#facc15","#93c5fd","#fdba74","#86efac","#fca5a5"];
const DEFAULT_GATES={
  dd:Number((P.ranking&&P.ranking.ranking_rule&&P.ranking.ranking_rule.hard_gates&&P.ranking.ranking_rule.hard_gates.max_drawdown_pct_limit)||50),
  maxVol:60,
  minR2:0.25,
  trades:Number((P.ranking&&P.ranking.ranking_rule&&P.ranking.ranking_rule.hard_gates&&P.ranking.ranking_rule.hard_gates.min_trades)||30),
  minSharpe:0,
  requireRetPos:true,
  mode:"sharpe",
  topN:Number(P.top_n||9)
};
const S={tab:P.default_tab||"daily",sym:"ALL",round:"ALL",rankQ:"",allQ:"",allPage:1,allPageSize:50,off:new Set(),rankOff:new Set(),gates:Object.assign({},DEFAULT_GATES),sort:{daily:["sharpe_daily_ann",-1],all:["sharpe_daily_ann",-1]}};
const $=id=>document.getElementById(id);
const esc=s=>String(s==null?"":s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const num=(v,d=2)=>(v===null||v===undefined||Number.isNaN(Number(v)))?"–":Number(v).toFixed(d);
const sgn=(v,d=1,suf="%")=>{const n=Number(v);if(Number.isNaN(n))return "–";return `<span class="${n>=0?"pos":"neg"}">${n>=0?"+":""}${n.toFixed(d)}${suf}</span>`};
const pd=s=>{const[a,b,c]=s.split("-").map(Number);return Math.floor(Date.UTC(a,b-1,c)/864e5)};
const ds=n=>new Date(n*864e5).toISOString().slice(0,10);
const symBadge=s=>`<span class="badge ${s==="XAUUSD"?"xau":s==="NASDAQ"?"nas":s==="GSR"?"gsr":"eth"}">${esc(s)}</span>`;
const MODEL_BY_ID={};(P.models||[]).forEach(m=>{MODEL_BY_ID[m.model_id]=m});(P.batch_models||[]).forEach(m=>{if(!MODEL_BY_ID[m.model_id])MODEL_BY_ID[m.model_id]=m});
const colorOf={};P.batch_models.forEach((m,i)=>{colorOf[m.model_id]=COLORS[i%COLORS.length]});
const idxOf={};P.batch_models.forEach((m,i)=>{idxOf[m.model_id]=String(i+1).padStart(2,"0")});
const visible=m=>(S.sym==="ALL"||m.symbol===S.sym)&&(S.round==="ALL"||String(m.round_no||1)===S.round);
const shown=()=>P.batch_models.filter(m=>visible(m)&&!S.off.has(m.model_id));
function evalAlphaRanking(){
  const g=S.gates;
  const pool=(P.models&&P.models.length)?P.models:(P.batch_models||[]);
  const qual=[],disq=[];
  pool.forEach(m=>{
    const reasons=[];
    const dd=Number(m.max_drawdown_pct||0),tr=Number(m.trades||0),sh=Number(m.sharpe_daily_ann||0),ret=Number(m.total_return_pct||0);
    const vol=Number(m.ann_vol_pct||0),r2=Number(m.equity_r2||0);
    if(m.liquidated)reasons.push("LIQUIDATED");
    if(tr<g.trades)reasons.push(`TRADES<${g.trades}`);
    if(g.requireRetPos&&ret<=0)reasons.push("RET<=0%");
    if(g.minSharpe===0?(sh<=0):(sh<g.minSharpe))reasons.push(`SHARPE<${g.minSharpe}`);
    if(dd>g.dd)reasons.push(`MAX_DD>${g.dd}%`);
    if(g.maxVol<100&&vol>g.maxVol)reasons.push(`VOL>${g.maxVol}%`);
    if(g.minR2>0&&r2<g.minR2)reasons.push(`R2<${g.minR2.toFixed(2)}`);
    if(reasons.length)disq.push(Object.assign({},m,{disqualify_reasons:reasons}));
    else qual.push(Object.assign({},m));
  });
  const score=(m)=>{
    if(g.mode==="stable_sharpe")return Number(m.sharpe_daily_ann||0)*Math.max(0.05,Number(m.equity_r2||0));
    if(g.mode==="total_return")return Number(m.total_return_pct||0);
    if(g.mode==="pnl_dd")return m.pnl_to_dd_ratio!=null?Number(m.pnl_to_dd_ratio):(Number(m.total_return_pct||0)/Math.max(0.5,Number(m.max_drawdown_pct||0)));
    if(g.mode==="calmar"){const dd=Math.max(0.5,Number(m.max_drawdown_pct||0));return Number(m.cagr_pct||0)/dd}
    return Number(m.sharpe_daily_ann||0);
  };
  const cmp=(a,b)=>{
    const d=score(b)-score(a);
    if(Math.abs(d)>1e-9)return d;
    return Number(a.max_drawdown_pct||0)-Number(b.max_drawdown_pct||0);
  };
  qual.sort(cmp);
  disq.sort(cmp);
  const topN=Math.max(1,Number(g.topN||9));
  const topAll=qual.slice(0,topN).map((m,i)=>Object.assign({},m,{rank:i+1}));
  const bySym={};
  const syms=[...new Set(pool.map(m=>m.symbol).filter(Boolean))].sort();
  syms.forEach(sym=>{
    bySym[sym]=qual.filter(m=>m.symbol===sym).slice(0,topN).map((m,i)=>Object.assign({},m,{rank:i+1}));
  });
  return {qualified_count:qual.length,qualified_by_symbol:Object.fromEntries(syms.map(s=>[s,qual.filter(m=>m.symbol===s).length])),top_ranked:topAll,top_ranked_by_symbol:bySym,disqualified:disq};
}
function topRankModels(){
  const rr=evalAlphaRanking();
  const rows=S.sym==="ALL"?(rr.top_ranked||[]):((rr.top_ranked_by_symbol||{})[S.sym]||[]);
  return rows.map((r,i)=>{
    const full=MODEL_BY_ID[r.model_id]||{};
    return Object.assign({},full,r,{_rkTag:"#"+(r.rank||(i+1)),_rkColor:COLORS[i%COLORS.length]});
  });
}
const tip=$("tip");
function showTip(e,t){tip.style.display="block";tip.textContent=t;const x=Math.min(e.clientX+14,innerWidth-tip.offsetWidth-8);tip.style.left=x+"px";tip.style.top=(e.clientY+14)+"px"}
function hideTip(){tip.style.display="none"}
const curveCache={};
function curves(mid){
  if(curveCache[mid])return curveCache[mid];const s=P.series[mid];if(!s)return null;
  const x0=pd(s.start_date);let e=1,pk=1;const xs=[],eq=[],dd=[];
  s.strategy_bp.forEach((b,i)=>{e*=1+b/1e4;pk=Math.max(pk,e);xs.push(x0+i);eq.push((e-1)*100);dd.push(-(1-e/pk)*100)});
  const step=Math.max(1,Math.ceil(xs.length/700));const pick=a=>a.filter((_,i)=>i%step===0||i===a.length-1);
  return curveCache[mid]={xs:pick(xs),eq:pick(eq),dd:pick(dd)};
}
function setup(cv){const r=cv.getBoundingClientRect(),d=devicePixelRatio||1;cv.width=Math.max(10,r.width*d);cv.height=Math.max(10,r.height*d);const c=cv.getContext("2d");c.setTransform(d,0,0,d,0,0);return{c,w:r.width,h:r.height}}
const ML=58,MR=16,MT=8,MB=26;
function axes(c,w,h,x0,x1,y0,y1,xf,yf){
  c.font="10px ui-monospace,Menlo,monospace";c.fillStyle="#94a3b8";c.strokeStyle="rgba(148,163,184,.14)";c.lineWidth=1;
  for(let i=0;i<=5;i++){const v=y0+(y1-y0)*i/5,y=h-MB-(h-MB-MT)*i/5;c.beginPath();c.moveTo(ML,y);c.lineTo(w-MR,y);c.stroke();c.textAlign="right";c.fillText(yf(v),ML-5,y+3)}
  if(xf)for(let i=0;i<=5;i++){const v=x0+(x1-x0)*i/5,x=ML+(w-ML-MR)*i/5;c.textAlign=i===0?"left":(i===5?"right":"center");c.fillText(xf(v),x,h-8)}
}
function lineChart(cv,list,yf){
  const{c,w,h}=setup(cv);c.clearRect(0,0,w,h);
  if(!list.length){c.fillStyle="#8ea0b8";c.fillText("no data",ML,h/2);cv.onmousemove=null;return}
  let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;list.forEach(s=>{x0=Math.min(x0,s.xs[0]);x1=Math.max(x1,s.xs[s.xs.length-1]);s.ys.forEach(v=>{y0=Math.min(y0,v);y1=Math.max(y1,v)})});
  if(y0===y1){y0-=1;y1+=1}const pad=(y1-y0)*.05;y0-=pad;y1+=pad;if(x0===x1)x1=x0+1;
  axes(c,w,h,x0,x1,y0,y1,v=>ds(Math.round(v)).slice(0,7),yf);
  const X=v=>ML+(v-x0)/(x1-x0)*(w-ML-MR),Y=v=>h-MB-(v-y0)/(y1-y0)*(h-MB-MT);
  if(y0<0&&y1>0){c.strokeStyle="rgba(148,163,184,.45)";c.setLineDash([4,4]);c.beginPath();c.moveTo(ML,Y(0));c.lineTo(w-MR,Y(0));c.stroke();c.setLineDash([])}
  list.forEach(s=>{c.strokeStyle=s.color;c.lineWidth=1.6;c.beginPath();s.xs.forEach((x,i)=>{const px=X(x),py=Y(s.ys[i]);i?c.lineTo(px,py):c.moveTo(px,py)});c.stroke()});
  cv.onmousemove=e=>{const r=cv.getBoundingClientRect(),dx=x0+(e.clientX-r.left-ML)/(w-ML-MR)*(x1-x0);
    const rows=list.map(s=>{let lo=0,hi=s.xs.length-1;while(lo<hi){const m=(lo+hi)>>1;s.xs[m]<dx?lo=m+1:hi=m}return[s.name,s.ys[lo],s.xs[lo]]}).filter(r=>Math.abs(r[2]-dx)<40).sort((a,b)=>b[1]-a[1]);
    if(!rows.length){hideTip();return}showTip(e,ds(Math.round(dx))+"\n"+rows.map(r=>r[0]+": "+yf(r[1])).join("\n"))};
  cv.onmouseleave=hideTip;
}
function barChart(cv,labels,groups,yf,names){
  const{c,w,h}=setup(cv);c.clearRect(0,0,w,h);const hits=[];
  if(!labels.length){c.fillStyle="#8ea0b8";c.fillText("no data",ML,h/2);cv.onmousemove=null;return}
  let y0=0,y1=0;groups.forEach(g=>g.vals.forEach(v=>{if(v!=null){y0=Math.min(y0,v);y1=Math.max(y1,v)}}));if(y0===y1)y1=y0+1;const pad=(y1-y0)*.08;if(y0<0)y0-=pad;y1+=pad;
  axes(c,w,h,0,1,y0,y1,null,yf);const Y=v=>h-MB-(v-y0)/(y1-y0)*(h-MB-MT),slot=(w-ML-MR)/labels.length,bw=Math.max(2,slot*.8/groups.length);
  c.strokeStyle="rgba(148,163,184,.5)";c.beginPath();c.moveTo(ML,Y(0));c.lineTo(w-MR,Y(0));c.stroke();
  labels.forEach((lb,i)=>{const bx=ML+slot*i+slot*.1;groups.forEach((g,k)=>{const v=g.vals[i];if(v==null)return;const x=bx+k*bw,ya=Y(Math.max(v,0)),yb=Y(Math.min(v,0));c.fillStyle=g.color;c.fillRect(x,ya,bw-1,Math.max(1,yb-ya));hits.push([x,ya,bw,Math.max(1,yb-ya),`${names[i]}\n${g.name}: ${yf(v)}`])});
    c.fillStyle="#94a3b8";c.textAlign="center";c.font="10px ui-monospace,Menlo,monospace";if(slot>16||i%2===0)c.fillText(lb,ML+slot*i+slot/2,h-8)});
  groups.forEach((g,k)=>{c.fillStyle=g.color;c.fillRect(ML+k*110,2,8,8);c.fillStyle="#94a3b8";c.textAlign="left";c.fillText(g.name,ML+k*110+11,10)});
  cv.onmousemove=e=>{const r=cv.getBoundingClientRect(),mx=e.clientX-r.left,my=e.clientY-r.top;const hit=hits.find(q=>mx>=q[0]&&mx<=q[0]+q[2]&&my>=q[1]-4&&my<=q[1]+q[3]+4);hit?showTip(e,hit[4]):hideTip()};cv.onmouseleave=hideTip;
}
function ddBarChart(cv,labels,ms,colorFn,names,gatePct){
  const{c,w,h}=setup(cv);c.clearRect(0,0,w,h);const hits=[];
  if(!labels.length){c.fillStyle="#8ea0b8";c.fillText("no data",ML,h/2);cv.onmousemove=null;return}
  const vals=ms.map(m=>Math.max(0,Number(m.max_drawdown_pct||0)));
  const maxV=Math.max(gatePct*1.05,...vals,10);
  const y0=0,y1=maxV*1.12;
  axes(c,w,h,0,1,y0,y1,null,v=>v.toFixed(0)+"%");
  const Y=v=>h-MB-(v-y0)/(y1-y0)*(h-MB-MT),slot=(w-ML-MR)/labels.length,bw=Math.max(6,Math.min(48,slot*0.68));
  const yBase=Y(0);
  c.strokeStyle="rgba(148,163,184,.5)";c.beginPath();c.moveTo(ML,yBase);c.lineTo(w-MR,yBase);c.stroke();
  if(gatePct>0&&gatePct<=y1){
    const yg=Y(gatePct);
    c.save();c.strokeStyle="rgba(239,68,68,.75)";c.setLineDash([5,4]);c.lineWidth=1.4;c.beginPath();c.moveTo(ML,yg);c.lineTo(w-MR,yg);c.stroke();
    c.setLineDash([]);c.fillStyle="#f87171";c.font="10px ui-monospace,Menlo,monospace";c.textAlign="right";c.fillText("Gate ≤ "+gatePct+"%",w-MR-2,yg-4);c.restore();
  }
  labels.forEach((lb,i)=>{
    const v=vals[i],m=ms[i],x=ML+slot*i+(slot-bw)/2,yt=Y(v),bh=Math.max(1,yBase-yt);
    const over=gatePct>0&&v>gatePct;
    c.fillStyle=over?"#ef4444":colorFn(m);c.fillRect(x,yt,bw,bh);
    if(slot>=34){
      c.fillStyle=over?"#fca5a5":"#cbd5e1";c.font="10px ui-monospace,Menlo,monospace";c.textAlign="center";
      c.fillText(v.toFixed(1)+"%",x+bw/2,Math.max(MT+9,yt-4));
    }else if(slot>=20){
      c.fillStyle=over?"#fca5a5":"#cbd5e1";c.font="9px ui-monospace,Menlo,monospace";c.textAlign="center";
      const stagger=(i%2===1)?11:0;
      c.fillText(v.toFixed(0)+"%",x+bw/2,Math.max(MT+9+stagger,yt-3-stagger));
    }
    c.fillStyle="#94a3b8";c.textAlign="center";c.font="10px ui-monospace,Menlo,monospace";if(slot>16||i%2===0)c.fillText(lb,ML+slot*i+slot/2,h-8);
    const ddUsd=m.max_dd_usd!=null?`\nMax DD USD: -$${Number(m.max_dd_usd).toFixed(0)}`:"";
    hits.push([x-2,yt-4,bw+4,bh+8,`${names[i]}\nMax DD: ${v.toFixed(1)}%${ddUsd}\nGate (≤ ${gatePct}%): ${over?"เกินเกณฑ์":"ผ่าน"}`]);
  });
  cv.onmousemove=e=>{const r=cv.getBoundingClientRect(),mx=e.clientX-r.left,my=e.clientY-r.top;const hit=hits.find(q=>mx>=q[0]&&mx<=q[0]+q[2]&&my>=q[1]&&my<=q[1]+q[3]);hit?showTip(e,hit[4]):hideTip()};cv.onmouseleave=hideTip;
}
function scatter(cv,pts){
  const{c,w,h}=setup(cv);c.clearRect(0,0,w,h);
  if(!pts.length){c.fillStyle="#8ea0b8";c.fillText("no data",ML,h/2);cv.onmousemove=null;return}
  let x0=0,x1=Math.max(...pts.map(p=>p.x))*1.1||1,y0=Math.min(0,...pts.map(p=>p.y)),y1=Math.max(...pts.map(p=>p.y))*1.1||1;if(y0===y1)y1=y0+1;
  axes(c,w,h,x0,x1,y0,y1,v=>v.toFixed(0)+"%",v=>v.toFixed(0)+"%");const X=v=>ML+(v-x0)/(x1-x0)*(w-ML-MR),Y=v=>h-MB-(v-y0)/(y1-y0)*(h-MB-MT);
  c.font="10px ui-monospace,Menlo,monospace";pts.forEach(p=>{c.fillStyle=p.color;c.beginPath();c.arc(X(p.x),Y(p.y),5,0,6.3);c.fill();c.fillStyle="#cbd5e1";c.textAlign="left";c.fillText(p.tag,X(p.x)+7,Y(p.y)+3)});
  cv.onmousemove=e=>{const r=cv.getBoundingClientRect(),mx=e.clientX-r.left,my=e.clientY-r.top;const hit=pts.find(p=>Math.hypot(X(p.x)-mx,Y(p.y)-my)<9);hit?showTip(e,hit.text):hideTip()};cv.onmouseleave=hideTip;
}
function heat(cv,labels,mat,names){
  const{c,w,h}=setup(cv);c.clearRect(0,0,w,h);const n=labels.length;
  if(n<2){c.fillStyle="#8ea0b8";c.fillText("need >= 2 models",ML,h/2);cv.onmousemove=null;return}
  const L=34,T=18,cw=(w-L-6)/n,ch=(h-T-6)/n;
  mat.forEach((row,i)=>row.forEach((v,j)=>{const t=Math.max(-1,Math.min(1,v));const r=t>0?255:Math.round(255*(1+t)),b=t<0?255:Math.round(255*(1-t)),g=Math.round(255*(1-Math.abs(t)*.85));c.fillStyle=`rgb(${r},${g},${b})`;c.fillRect(L+j*cw,T+i*ch,cw-1,ch-1);if(n<=12){c.fillStyle="#0b1017";c.font="10px ui-monospace,Menlo,monospace";c.textAlign="center";c.fillText(v.toFixed(2),L+j*cw+cw/2,T+i*ch+ch/2+3)}}));
  c.fillStyle="#94a3b8";c.font="10px ui-monospace,Menlo,monospace";labels.forEach((lb,i)=>{c.textAlign="center";c.fillText(lb,L+i*cw+cw/2,12);c.textAlign="right";c.fillText(lb,L-4,T+i*ch+ch/2+3)});
  cv.onmousemove=e=>{const r=cv.getBoundingClientRect(),j=Math.floor((e.clientX-r.left-L)/cw),i=Math.floor((e.clientY-r.top-T)/ch);if(i>=0&&j>=0&&i<n&&j<n)showTip(e,`${names[i]}\n× ${names[j]}\nρ=${mat[i][j].toFixed(3)}`);else hideTip()};cv.onmouseleave=hideTip;
}
function corrMatrix(models){
  const maps=models.map(m=>{const s=P.series[m.model_id];const mp=new Map();if(s){const x0=pd(s.start_date);s.strategy_bp.forEach((b,i)=>mp.set(x0+i,b/1e4))}return mp});
  return maps.map(a=>maps.map(b=>{if(a===b)return 1;const xs=[],ys=[];a.forEach((v,k)=>{if(b.has(k)){xs.push(v);ys.push(b.get(k))}});const n=xs.length;if(n<10)return 0;const mx=xs.reduce((s,v)=>s+v,0)/n,my=ys.reduce((s,v)=>s+v,0)/n;let sxy=0,sxx=0,syy=0;for(let i=0;i<n;i++){sxy+=(xs[i]-mx)*(ys[i]-my);sxx+=(xs[i]-mx)**2;syy+=(ys[i]-my)**2}return sxx>0&&syy>0?sxy/Math.sqrt(sxx*syy):0}))
}
const PANELS=[
 ["01 / Equity Return","% · Full Backtest (No IS/OOS)","eq"],["02 / Max Drawdown %","% · Bar Chart (Hard Gate ≤ "+((P.ranking&&P.ranking.ranking_rule&&P.ranking.ranking_rule.hard_gates&&P.ranking.ranking_rule.hard_gates.max_drawdown_pct_limit)||50)+"%)","dd"],
 ["03 / Net Return vs Buy & Hold","% · full window","ret"],["04 / Sharpe & Sortino (Full)","annualised · Full Backtest","sh"],
 ["05 / Risk vs Return","x = Max DD %, y = CAGR %","rr"],["06 / Exposure & Win Rate","% of bars in market · % winning trades","ex"],
 ["07 / Trades & Profit Factor","count · gross win / gross loss","tr"],["08 / Beta & Correlation vs Underlying","daily returns","bc"],
 ["09 / Daily-Return Correlation Matrix","Pearson, overlapping days","cm","wide"]
];
function buildPanelsInto(hostId,prefix){const el=$(hostId);el.innerHTML=PANELS.map(p=>`<div class="panel ${p[3]||""}"><div class="ph"><span class="pt">${p[0]}</span><span class="ps">${p[1]}</span></div><div class="cv" style="${p[3]?"height:380px":""}"><canvas id="${prefix}${p[2]}"></canvas></div></div>`).join("")}
function buildPanels(){buildPanelsInto("panels","cv-");buildPanelsInto("rank-panels","rcv-")}
function drawPanelsInto(prefix,ms,tagFn,colorFn,ddGateOverride){
  const labels=ms.map(tagFn),names=ms.map(m=>m.model_id+" ["+m.symbol+" "+m.timeframe+"]");
  const L=(key)=>ms.map(m=>{const c=curves(m.model_id);return c?{name:tagFn(m)+" "+m.symbol+" "+m.timeframe+" "+m.family,color:colorFn(m),xs:c.xs,ys:c[key]}:null}).filter(Boolean);
  const ddGate=ddGateOverride!=null?Number(ddGateOverride):Number(S.gates.dd||50);
  const subEl=$(prefix+"dd")&&$(prefix+"dd").closest(".panel")&&$(prefix+"dd").closest(".panel").querySelector(".ps");
  if(subEl)subEl.textContent=`% · Bar Chart (Hard Gate ≤ ${ddGate}%)`;
  lineChart($(prefix+"eq"),L("eq"),v=>v.toFixed(0)+"%");ddBarChart($(prefix+"dd"),labels,ms,colorFn,names,ddGate);
  barChart($(prefix+"ret"),labels,[{name:"Strategy",color:"#3b82f6",vals:ms.map(m=>m.total_return_pct)},{name:"Buy&Hold",color:"#64748b",vals:ms.map(m=>m.buy_hold_return_pct)}],v=>v.toFixed(0)+"%",names);
  barChart($(prefix+"sh"),labels,[{name:"Sharpe",color:"#22c55e",vals:ms.map(m=>m.sharpe_daily_ann)},{name:"Sortino",color:"#3b82f6",vals:ms.map(m=>m.sortino_daily_ann!=null?m.sortino_daily_ann:m.sharpe_daily_ann)}],v=>v.toFixed(2),names);
  scatter($(prefix+"rr"),ms.map(m=>({x:m.max_drawdown_pct,y:m.cagr_pct,color:colorFn(m),tag:tagFn(m),text:m.model_id+"\nMaxDD "+num(m.max_drawdown_pct)+"%  CAGR "+num(m.cagr_pct)+"%\nSharpe "+num(m.sharpe_daily_ann)})));
  barChart($(prefix+"ex"),labels,[{name:"Exposure %",color:"#14b8a6",vals:ms.map(m=>m.exposure_pct)},{name:"Win rate %",color:"#a855f7",vals:ms.map(m=>m.win_rate_pct)}],v=>v.toFixed(0)+"%",names);
  barChart($(prefix+"tr"),labels,[{name:"Trades/10",color:"#eab308",vals:ms.map(m=>m.trades/10)},{name:"Profit factor",color:"#f472b6",vals:ms.map(m=>Math.min(m.profit_factor,10))}],v=>v.toFixed(1),names);
  barChart($(prefix+"bc"),labels,[{name:"Beta",color:"#60a5fa",vals:ms.map(m=>m.beta_to_underlying)},{name:"Corr",color:"#fb923c",vals:ms.map(m=>m.corr_to_underlying)}],v=>v.toFixed(2),names);
  heat($(prefix+"cm"),labels,corrMatrix(ms),names);
}
function drawPanels(){drawPanelsInto("cv-",shown(),m=>idxOf[m.model_id],m=>colorOf[m.model_id],S.gates.dd)}
function drawRankPanels(){
  const allTop=topRankModels();
  const catTxt=S.sym==="ALL"?"รวมทุกสินทรัพย์":S.sym;
  $("rank-panels-title").textContent=`กราฟ 9-Panel — อันดับ Top-${S.gates.topN} สะสม (${catTxt})`;
  const active=allTop.filter(m=>!S.rankOff.has(m.model_id));
  $("rank-legend").innerHTML=allTop.length
    ? allTop.map(m=>`<span class="pill ${S.rankOff.has(m.model_id)?"off":""}" data-rm="${esc(m.model_id)}" title="${esc(m.model_id+" — "+(m.hypothesis||""))}"><span class="dot" style="background:${m._rkColor}"></span>${esc(m._rkTag)} ${esc(m.label||m.family)}</span>`).join("")+`<button id="rank-allon">เปิดทั้งหมด</button><button id="rank-alloff">ซ่อนทั้งหมด</button>`
    : `<span class="note">ยังไม่มีโมเดลในหมวดนี้ที่ผ่าน Gate ปัจจุบัน — ลองปรับแถบ Gate ด้านบนเพื่อสำรวจเพิ่ม</span>`;
  $("rank-legend").querySelectorAll("[data-rm]").forEach(p=>p.onclick=()=>{const id=p.dataset.rm;S.rankOff.has(id)?S.rankOff.delete(id):S.rankOff.add(id);drawRankPanels()});
  const onBtn=$("rank-allon"),offBtn=$("rank-alloff");
  if(onBtn)onBtn.onclick=()=>{S.rankOff.clear();drawRankPanels()};
  if(offBtn)offBtn.onclick=()=>{allTop.forEach(m=>S.rankOff.add(m.model_id));drawRankPanels()};
  drawPanelsInto("rcv-",active,m=>m._rkTag,m=>m._rkColor,S.gates.dd);
}
const COLS=[["rank","#"],["label","โมเดล & กลยุทธ์","l"],["symbol","สินทรัพย์ · TF"],["sharpe_daily_ann","Sharpe (Full)"],["total_return_pct","กำไรรวม % / $"],["max_drawdown_pct","Max DD"],["equity_r2","R² · Vol/ปี"],["trades","เทรด · Win/PF"],["model_id","เจาะลึก"]];
let RK={};const DSR={};[...(P.ranking.top_ranked||[]),...(P.ranking.disqualified||[])].forEach(r=>DSR[r.model_id]=r.dsr_approx);
const SPLIT_LBL={single_1x:"1-Shot",equal_3x:"Equal 3x",pyramid_3x:"Pyramid 3x",z_prog_4x:"Z-Prog 4x",grid_4x_tp:"Grid 4x TP"};
function usdFmt(v,d=0){if(v==null||Number.isNaN(Number(v)))return "–";const n=Number(v);return `<span class="${n>=0?"pos":"neg"}">${n>=0?"+$":"-$"}${Math.abs(n).toFixed(d)}</span>`;}
function gsrChips(m){
  if(!m.hedge_mode&&!m.size_mode&&!m.split_mode)return `<span class="sub-line" title="${esc(m.model_id)}">${esc(m.model_id)}</span>`;
  const spTag=m.split_mode?`<span class="gsr-chip" style="background:rgba(245,158,11,.16);color:#fbbf24">${esc(SPLIT_LBL[m.split_mode]||m.split_mode)}</span>`:"";
  return `<div class="gsr-tags">${spTag}${m.hedge_mode?`<span class="gsr-chip">${esc(m.hedge_mode)}</span>`:""}${m.size_mode?`<span class="gsr-chip">${esc(m.size_mode)}</span>`:""}</div>`;
}
function dirShort(d){return d==="long_only"?"Long":d==="short_only"?"Short":"L/S";}
function colGroupHtml(){
  return `<colgroup><col style="width:4.5%"/><col style="width:25.5%"/><col style="width:11.5%"/><col style="width:10.5%"/><col style="width:12%"/><col style="width:9%"/><col style="width:9.5%"/><col style="width:10%"/><col style="width:7.5%"/></colgroup>`;
}
function rowCells(m,rkOverride){
  const rkVal=rkOverride!=null?rkOverride:RK[m.model_id];
  const ddVal=Math.max(0,Number(m.max_drawdown_pct||0));
  const ddPct=Math.min(100,Math.round((ddVal/Math.max(20,Number(S.gates.dd||50)))*100));
  const isGsrBox=m.symbol==="GSR"&&m.accounting_mode==="inventory_cap_oz"&&m.net_pnl_usd!=null;
  const shSub=isGsrBox&&m.pnl_to_dd_ratio!=null?`PnL/DD ${num(m.pnl_to_dd_ratio,2)}x`:`CAGR ${num(m.cagr_pct,1)}%`;
  const retCell=isGsrBox?`${usdFmt(m.net_pnl_usd,0)}<span class="sub-line">${Number(m.total_return_pct)>=0?"+":""}${num(m.total_return_pct,1)}%</span>`:`${sgn(m.total_return_pct)}<span class="sub-line">CAGR ${num(m.cagr_pct,1)}%</span>`;
  const ddSub=isGsrBox&&m.max_dd_usd!=null?`<span class="sub-line">-$${num(m.max_dd_usd,0)} · ${num(m.peak_oz_xau,2)}oz</span>`:`<div class="pbar"><div class="pbar-fill" style="width:${ddPct}%"></div></div>`;
  return `<td class="c mut" style="font-family:ui-monospace,Menlo,monospace">${rkVal?"#"+rkVal:"–"}</td>
    <td class="l" title="${esc(m.model_id+" — "+(m.hypothesis||""))}"><span class="m-title">${esc(m.label||m.model_id)}</span>${gsrChips(m)}</td>
    <td>${symBadge(m.symbol)}<span class="sub-line">${esc((m.timeframe||"").toUpperCase())} · ${esc(dirShort(m.direction))}</span></td>
    <td><b>${num(m.sharpe_daily_ann)}</b><span class="sub-line">${shSub}</span></td>
    <td>${retCell}</td>
    <td><span class="neg">-${num(ddVal,1)}%</span>${ddSub}</td>
    <td><b>${num(m.equity_r2,2)}</b><span class="sub-line">Vol ${num(m.ann_vol_pct,1)}%</span></td>
    <td><b>${m.trades||0}</b><span class="sub-line">W ${num(m.win_rate_pct,0)}% · PF ${num(m.profit_factor,2)}</span></td>
    <td><button type="button" class="open-mini" data-inspect="${esc(m.model_id)}">สเปก</button></td>`;
}
function openAlphaDrawer(mid){
  const m=MODEL_BY_ID[mid];
  if(!m)return;
  const bd=$("alpha-drawer-backdrop"),dr=$("alpha-drawer");
  if(!bd||!dr)return;
  bd.classList.add("open");bd.setAttribute("aria-hidden","false");
  const isGsrBox=m.symbol==="GSR"&&m.accounting_mode==="inventory_cap_oz";
  const gsrRows=(m.hedge_mode||m.size_mode||m.symbol==="GSR")?`
    <div class="mbox"><div class="ml">Split / Hedge</div><div class="mv" style="color:#fbbf24">${esc(SPLIT_LBL[m.split_mode||"single_1x"]||m.split_mode||"1-Shot")} · ${esc(m.hedge_mode||"-")}</div></div>
    <div class="mbox"><div class="ml">Risk Sizing</div><div class="mv" style="color:#2dd4bf">${esc(m.size_mode||"fixed_1x")} (${m.avg_gross_scale!=null?num(m.avg_gross_scale,2)+"x":"1.00x"})</div></div>
    <div class="mbox"><div class="ml">Box Peak (1oz/100oz)</div><div class="mv">${isGsrBox?`${num(m.peak_oz_xau,2)}oz / ${num(m.peak_oz_xag,0)}oz`:"1.0x Gross"}</div></div>
    ${isGsrBox?`
    <div class="mbox"><div class="ml">Net PnL / Max DD ($)</div><div class="mv">${usdFmt(m.net_pnl_usd,0)} / <span class="neg">-$${num(m.max_dd_usd,0)}</span></div></div>
    <div class="mbox"><div class="ml">PnL÷DD / Full-Cash 1x</div><div class="mv">${num(m.pnl_to_dd_ratio,2)}x · $${num(m.initial_capital||8000,0)} (${num(m.peak_entry_leverage||1,2)}x)</div></div>
    <div class="mbox"><div class="ml">Peak Notional / Swap</div><div class="mv">$${num(m.peak_notional_usd,0)} · Swap $${num(m.total_swap_usd,0)}</div></div>`:""}
  `:"";
  dr.innerHTML=`
    <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;border-bottom:1px solid var(--bd);padding-bottom:10px">
      <div>${symBadge(m.symbol)} <span class="badge">${esc((m.timeframe||"").toUpperCase())} · ${esc(dirShort(m.direction))}</span></div>
      <button type="button" id="alpha-drawer-close">✕ ปิด</button>
    </div>
    <div>
      <div style="font-size:16px;font-weight:800;line-height:1.3">${esc(m.label||m.model_id)}</div>
      <div class="sub-line">${esc(m.model_id)} · Batch ${esc(m.batch_date||"-")} · ${num(m.days_covered,0)}d Full Backtest</div>
    </div>
    <div class="spark-box"><canvas id="alpha-drawer-cv"></canvas></div>
    <div class="row">
      <a class="nav" style="flex:1;background:var(--pri);border-color:var(--pri);color:#fff" href="../../../library.html#model=${encodeURIComponent(m.model_id)}">เปิด Tearsheet เต็มจอในห้องสมุด →</a>
    </div>
    <div class="mgrid">
      <div class="mbox"><div class="ml">Full Sharpe</div><div class="mv">${num(m.sharpe_daily_ann,2)}</div></div>
      <div class="mbox"><div class="ml">กำไรรวม / CAGR</div><div class="mv ${Number(m.total_return_pct)>=0?"pos":"neg"}">${Number(m.total_return_pct)>=0?"+":""}${num(m.total_return_pct,1)}% / ${num(m.cagr_pct,1)}%</div></div>
      <div class="mbox"><div class="ml">Max DD</div><div class="mv neg">-${num(m.max_drawdown_pct,1)}%</div></div>
      <div class="mbox"><div class="ml">ความนิ่ง R² / Vol</div><div class="mv">${num(m.equity_r2,2)} / ${num(m.ann_vol_pct,1)}%</div></div>
      <div class="mbox"><div class="ml">เทรด / Win / PF</div><div class="mv">${m.trades||0} · ${num(m.win_rate_pct,0)}% · ${num(m.profit_factor,2)}</div></div>
      <div class="mbox"><div class="ml">DSR≈ / Exposure</div><div class="mv">${num(DSR[m.model_id],2)} · ${num(m.exposure_pct,0)}%</div></div>
      ${gsrRows}
    </div>
    ${m.hypothesis?`<div class="mbox"><div class="ml">สมมติฐานกลยุทธ์ (Hypothesis)</div><div style="font-size:12.5px;margin-top:4px;line-height:1.48">${esc(m.hypothesis)}</div></div>`:""}
  `;
  $("alpha-drawer-close").onclick=closeAlphaDrawer;
  requestAnimationFrame(()=>{
    const cv=$("alpha-drawer-cv"),c=curves(m.model_id);
    if(cv&&c)lineChart(cv,[{name:m.label||m.model_id,color:"#22c55e",xs:c.xs,ys:c.eq}],v=>v.toFixed(0)+"%");
    else if(cv){const box=setup(cv);box.c.fillStyle="#8ea0b8";box.c.font="12px sans-serif";box.c.fillText("ดูเส้นกราฟเต็มได้ในหน้า Tearsheet ห้องสมุดโมเดล",16,box.h/2);}
  });
}
function closeAlphaDrawer(){
  const bd=$("alpha-drawer-backdrop");
  if(bd){bd.classList.remove("open");bd.setAttribute("aria-hidden","true");}
}
function bindInspectRows(root){
  if(!root)return;
  root.querySelectorAll("tr[data-mid]").forEach(tr=>{
    tr.onclick=(ev)=>{if(ev.target.closest("button[data-inspect]"))return;openAlphaDrawer(tr.dataset.mid);};
  });
  root.querySelectorAll("button[data-inspect]").forEach(btn=>{
    btn.onclick=(ev)=>{ev.stopPropagation();openAlphaDrawer(btn.dataset.inspect);};
  });
}
function matchQuery(m,q){
  if(!q)return true;
  const hay=`${m.model_id||""} ${m.label||""} ${m.family||""} ${m.symbol||""} ${m.timeframe||""} ${m.hedge_mode||""} ${m.size_mode||""} ${m.split_mode||""} ${m.hypothesis||""}`.toLowerCase();
  return hay.includes(q);
}
function table(el,rows,key){
  const q=key==="all"?S.allQ.trim().toLowerCase():"";
  const filtered=q?rows.filter(m=>matchQuery(m,q)):rows;
  const[sk,sd]=S.sort[key];const val=m=>sk==="rank"?(RK[m.model_id]||1e9):sk==="dsr_approx"?(DSR[m.model_id]??-1):(m[sk]??"");
  const sorted=[...filtered].sort((a,b)=>{const x=val(a),y=val(b);return (typeof x==="string"?x.localeCompare(y):(x-y))*sd});
  let slice=sorted;
  if(key==="all"){
    const totalPages=Math.max(1,Math.ceil(sorted.length/S.allPageSize));
    if(S.allPage>totalPages)S.allPage=totalPages;
    if(S.allPage<1)S.allPage=1;
    const st=(S.allPage-1)*S.allPageSize;
    slice=sorted.slice(st,st+S.allPageSize);
    if($("all-count"))$("all-count").textContent=`แสดง ${sorted.length?st+1:0}–${st+slice.length} จาก ${sorted.length.toLocaleString()} โมเดล`;
    const pg=$("all-pager");
    if(pg){
      pg.innerHTML=`<span class="note">หน้า ${S.allPage} / ${totalPages} (50 โมเดลต่อหน้า · คลิกแถวเพื่อดูสเปก)</span><div class="row"><button type="button" id="all-prev" ${S.allPage<=1?"disabled":""}>◀ ก่อนหน้า</button><button type="button" id="all-next" ${S.allPage>=totalPages?"disabled":""}>ถัดไป ▶</button></div>`;
      const pb=$("all-prev"),nb=$("all-next");
      if(pb)pb.onclick=()=>{if(S.allPage>1){S.allPage--;render()}};
      if(nb)nb.onclick=()=>{if(S.allPage<totalPages){S.allPage++;render()}};
    }
  }
  el.innerHTML=`<table>${colGroupHtml()}<thead><tr>${COLS.map(c=>`<th class="${c[2]||""}" data-k="${c[0]}">${c[1]}${sk===c[0]?(sd>0?" ▲":" ▼"):""}</th>`).join("")}</tr></thead><tbody>${slice.map(m=>`<tr data-mid="${esc(m.model_id)}">${rowCells(m,null)}</tr>`).join("")||'<tr><td colspan="9" class="mut l">ไม่พบโมเดลที่ตรงกับตัวกรอง</td></tr>'}</tbody></table>`;
  el.querySelectorAll("th").forEach(th=>th.onclick=()=>{const k=th.dataset.k;if(k==="model_id")return;S.sort[key]=[k,S.sort[key][0]===k?-S.sort[key][1]:-1];render()});
  bindInspectRows(el);
}
function rankTable(rows){
  const q=S.rankQ.trim().toLowerCase();
  const list=q?rows.filter(r=>matchQuery(r,q)):rows;
  return `<table>${colGroupHtml()}<thead><tr><th class="c">#</th><th class="l">โมเดล &amp; กลยุทธ์</th><th>สินทรัพย์ · TF</th><th>Sharpe (Full)</th><th>กำไรรวม % / $</th><th>Max DD</th><th>R² · Vol/ปี</th><th>เทรด · Win/PF</th><th>เจาะลึก</th></tr></thead><tbody>${list.map(r=>`<tr data-mid="${esc(r.model_id)}">${rowCells(r,r.rank)}</tr>`).join("")||'<tr><td colspan="9" class="mut l">ยังไม่มีโมเดลในหมวดนี้ที่ผ่านเกณฑ์ทั้งหมด</td></tr>'}</tbody></table>`;
}
function syncGateUi(){
  const g=S.gates;
  if($("g-dd"))$("g-dd").value=String(g.dd);
  if($("g-dd-val"))$("g-dd-val").textContent=g.dd+"%";
  if($("g-vol"))$("g-vol").value=String(g.maxVol);
  if($("g-vol-val"))$("g-vol-val").textContent=g.maxVol>=100?"ไม่จำกัด":(g.maxVol+"%");
  if($("g-r2"))$("g-r2").value=String(g.minR2);
  if($("g-r2-val"))$("g-r2-val").textContent=Number(g.minR2).toFixed(2);
  if($("g-trades"))$("g-trades").value=String(g.trades);
  if($("g-sharpe"))$("g-sharpe").value=String(g.minSharpe);
  if($("g-oos-pos"))$("g-oos-pos").checked=Boolean(g.requireRetPos);
  if($("g-mode"))$("g-mode").value=g.mode;
  if($("g-topn"))$("g-topn").value=String(g.topN);
  document.querySelectorAll("#g-mode-pills .seg-btn").forEach(b=>b.classList.toggle("active",b.dataset.mode===g.mode));
  document.querySelectorAll("#g-topn-pills .seg-btn").forEach(b=>b.classList.toggle("active",Number(b.dataset.topn)===Number(g.topN)));
  const rankTabBtn=document.querySelector('#tabs button[data-tab="ranking"]');
  if(rankTabBtn)rankTabBtn.textContent=`อันดับ Top ${g.topN}`;
}
function renderRanking(){
  const rr=evalAlphaRanking();
  RK={};(rr.top_ranked||[]).forEach(r=>{RK[r.model_id]=r.rank});
  const g=S.gates;
  const qualSym=S.sym==="ALL"?rr.qualified_count:((rr.qualified_by_symbol||{})[S.sym]||0);
  const totSym=((P.models&&P.models.length)?P.models:P.batch_models).filter(m=>S.sym==="ALL"||m.symbol===S.sym).length;
  if($("g-summary"))$("g-summary").textContent=`ผ่านเกณฑ์ ${qualSym}/${totSym} โมเดล`;
  const volTxt=g.maxVol>=100?"ไม่จำกัด":`≤ ${g.maxVol}%`;
  const gateDesc=`เกณฑ์ Full Backtest: ${g.requireRetPos?"กำไรรวม > 0%, ":""}Sharpe ${g.minSharpe===0?"> 0":"≥ "+g.minSharpe}, เทรด ≥ ${g.trades}, Max DD ≤ ${g.dd}%, Vol ${volTxt}, R² ≥ ${Number(g.minR2).toFixed(2)}`;
  let h="";
  if(S.sym==="ALL"){
    h+=`<div class="card" style="padding:0"><div style="padding:12px 14px;border-bottom:1px solid var(--bd)"><div class="pt">อันดับ Top-${g.topN} สะสมรวมทุกสินทรัพย์</div><div class="note" style="margin-top:3px">${esc(gateDesc)} · คลิกแถวเพื่อเปิดลิ้นชักดูสเปกและสมมติฐาน</div></div><div class="tw">${rankTable(rr.top_ranked||[])}</div></div>`;
  }
  Object.entries(rr.top_ranked_by_symbol||{}).filter(([s])=>S.sym==="ALL"||S.sym===s).forEach(([s,rows])=>{h+=`<div class="card" style="margin-top:14px;padding:0"><div style="padding:12px 14px;border-bottom:1px solid var(--bd)"><div class="pt">${symBadge(s)} อันดับ Top-${g.topN} เฉพาะสินทรัพย์นี้</div><div class="note" style="margin-top:3px">${esc(gateDesc)}</div></div><div class="tw">${rankTable(rows)}</div></div>`});
  const dqAll=(rr.disqualified||[]).filter(d=>S.sym==="ALL"||d.symbol===S.sym);
  const dqShow=dqAll.slice(0,30);
  h+=`<details class="card" style="margin-top:14px"><summary style="cursor:pointer;font-weight:700;font-size:13px">โมเดลที่ยังไม่ผ่านเกณฑ์ (${dqAll.length.toLocaleString()} โมเดล — แสดงตัวอย่าง 30 อันดับแรก)</summary><div class="tw" style="margin-top:10px"><table><colgroup><col style="width:30%"/><col style="width:12%"/><col style="width:11%"/><col style="width:12%"/><col style="width:10%"/><col style="width:25%"/></colgroup><thead><tr><th class="l">โมเดล</th><th>สินทรัพย์ · TF</th><th>Sharpe</th><th>กำไรรวม</th><th>Max DD</th><th class="l">สาเหตุ</th></tr></thead><tbody>${dqShow.map(d=>`<tr data-mid="${esc(d.model_id)}"><td class="l" title="${esc(d.model_id)}"><span class="m-title">${esc(d.label||d.model_id)}</span>${gsrChips(d)}</td><td>${symBadge(d.symbol)}<span class="sub-line">${esc((d.timeframe||"").toUpperCase())}</span></td><td>${num(d.sharpe_daily_ann)}</td><td>${sgn(d.total_return_pct)}</td><td class="neg">-${num(d.max_drawdown_pct,1)}%</td><td class="l mut" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap" title="${esc((d.disqualify_reasons||[]).join(", "))}">${esc((d.disqualify_reasons||[]).join(", "))}</td></tr>`).join("")}</tbody></table></div></details>`;
  $("rank-tables").innerHTML=h;
  bindInspectRows($("rank-tables"));
}
function renderKpis(){
  const ms=P.batch_models.filter(visible),prof=ms.filter(m=>m.total_return_pct>0).length,best=ms.reduce((a,m)=>(!a||m.sharpe_daily_ann>a.sharpe_daily_ann)?m:a,null);
  const rr=evalAlphaRanking();
  const qualSym=S.sym==="ALL"?rr.qualified_count:((rr.qualified_by_symbol||{})[S.sym]||0);
  const k=[
    ["โมเดลในหน้านี้",ms.length+" โมเดล",""],
    ["กำไรรวมเป็นบวก",prof+" / "+ms.length,""],
    ["Sharpe สูงสุด (Full)",best?num(best.sharpe_daily_ann):"–",best?(best.label||best.family):""],
    ["ผ่านเกณฑ์ขึ้นบอร์ด",qualSym+" โมเดล",""]
  ];
  $("kpis").innerHTML=k.map(x=>`<div class="card"><div class="kl">${x[0]}</div><div class="kv" style="font-size:18px">${esc(x[1])}</div>${x[2]?`<div class="ks" title="${esc(x[2])}">${esc(x[2])}</div>`:""}</div>`).join("");
}
function syncHash(){
  const rawHash=location.hash||"";
  const m=rawHash.match(/sym=(XAUUSD|ETHUSDT|NASDAQ|GSR|ALL)/i);
  if(m)S.sym=m[1].toUpperCase();
  const tm=rawHash.match(/tab=(daily|ranking|all)/i);
  if(tm)S.tab=tm[1].toLowerCase();
  document.querySelectorAll("#top-cats [data-sym]").forEach(a=>{
    const s=a.dataset.sym;
    a.className="pp"+(S.sym===s?(s==="XAUUSD"?" xau-on":s==="ETHUSDT"?" eth-on":s==="NASDAQ"?" nas-on":s==="GSR"?" gsr-on":" all-on"):"");
  });
  const catLabel=S.sym==="XAUUSD"?"ALPHA · ทองคำ (XAUUSD)":S.sym==="ETHUSDT"?"ALPHA · คริปโต (ETHUSDT)":S.sym==="NASDAQ"?"ALPHA · ดัชนีหุ้น (NASDAQ)":S.sym==="GSR"?"ALPHA · Gold/Silver Ratio Pairs (GSR)":"ALPHA · ทั้งหมด (XAUUSD + ETHUSDT + NASDAQ + GSR)";
  $("title").textContent=catLabel+" — "+P.batch_date;
}
function renderLegend(){
  const ms=P.batch_models.filter(visible);
  const rounds=["ALL",...new Set(P.batch_models.map(m=>String(m.round_no||1)))];
  const rBtns=rounds.length>2?`<span class="note">รอบ:</span>`+rounds.map(r=>`<button data-r="${r}" class="${S.round===r?"active":""}">${r==="ALL"?"ทั้งหมด":"รอบ "+r}</button>`).join("")+`<span style="width:8px"></span>`:"";
  $("legend").innerHTML=rBtns+ms.map(m=>`<span class="pill ${S.off.has(m.model_id)?"off":""}" data-m="${esc(m.model_id)}" title="${esc(m.model_id+" — "+(m.hypothesis||""))}"><span class="dot" style="background:${colorOf[m.model_id]}"></span>${idxOf[m.model_id]} ${esc(m.label||m.family)}</span>`).join("")+`<button id="allon">เปิดทั้งหมด</button><button id="alloff">ซ่อนทั้งหมด</button>`;
  $("legend").querySelectorAll(".pill").forEach(p=>p.onclick=()=>{const id=p.dataset.m;S.off.has(id)?S.off.delete(id):S.off.add(id);render()});
  $("legend").querySelectorAll("[data-r]").forEach(b=>b.onclick=()=>{S.round=b.dataset.r;render()});
  $("allon").onclick=()=>{S.off.clear();render()};$("alloff").onclick=()=>{ms.forEach(m=>S.off.add(m.model_id));render()};
}
let LIVE_DATES=(P.available_dates||[]).slice();
function navHash(){
  const parts=[];
  if(S.sym!=="ALL")parts.push("sym="+S.sym);
  if(S.tab==="ranking")parts.push("tab=ranking");
  return parts.length?"#"+parts.join("&"):"";
}
function renderNav(){
  const h=navHash();
  const byDate=new Map();
  LIVE_DATES.forEach(d=>{if(d&&/^\d{4}-\d{2}-\d{2}$/.test(String(d.batch_date||"")))byDate.set(d.batch_date,d)});
  if(!byDate.has(P.batch_date))byDate.set(P.batch_date,{batch_date:P.batch_date,model_count:(P.batch_models||[]).length});
  const ds_=[...byDate.values()].sort((a,b)=>String(b.batch_date).localeCompare(String(a.batch_date)));
  const i=ds_.findIndex(d=>d.batch_date===P.batch_date),older=ds_[i+1],newer=ds_[i-1];
  const opts=ds_.map(d=>`<option value="${esc(d.batch_date)}" ${d.batch_date===P.batch_date?"selected":""}>${esc(d.batch_date)}${d.model_count?" ("+d.model_count+")":""}</option>`).join("");
  $("nav").innerHTML=(older?`<a class="nav" href="../${esc(older.batch_date)}/dashboard.html${h}">◀ ${esc(older.batch_date)}</a>`:"")+`<select id="date-sel" class="dnav" aria-label="เลือกวันที่">${opts}</select>`+(newer?`<a class="nav" href="../${esc(newer.batch_date)}/dashboard.html${h}">${esc(newer.batch_date)} ▶</a>`:"");
  const sel=$("date-sel");
  if(sel)sel.onchange=()=>{if(sel.value&&sel.value!==P.batch_date&&/^\d{4}-\d{2}-\d{2}$/.test(sel.value))location.href="../"+sel.value+"/dashboard.html"+navHash()};
}
if(typeof fetch==="function"&&location.protocol!=="file:"){
  fetch("../index.json",{cache:"no-store"}).then(r=>r.ok?r.json():null).then(idx=>{
    if(idx&&Array.isArray(idx.days)&&idx.days.length){LIVE_DATES=idx.days;renderNav()}
  }).catch(()=>{});
}
function render(){
  syncHash();
  document.querySelectorAll("#tabs button").forEach(b=>b.classList.toggle("active",b.dataset.tab===S.tab));
  ["daily","ranking","all"].forEach(t=>$("tab-"+t).classList.toggle("hidden",t!==S.tab));
  renderNav();renderKpis();renderRanking();
  if(S.tab==="daily"){renderLegend();drawPanels();table($("tbl-daily"),P.batch_models.filter(visible),"daily")}
  if(S.tab==="ranking"){drawRankPanels()}
  if(S.tab==="all")table($("tbl-all"),P.models.filter(m=>S.sym==="ALL"||m.symbol===S.sym),"all");
}
$("sub").textContent="คลิกชื่อโมเดลด้านล่างเพื่อเปิด/ปิดเส้นกราฟ · Full Backtest (ไม่แบ่ง IS/OOS) · GSR ใช้กรอบ 4 ปี เงินเต็มจำนวน 1x ($8,000 · Max 1 oz XAU / 100 oz XAG)";
$("foot").textContent="ข้อมูลวิจัยเชิงทดลองแบบ Causal (ตัดสินใจเมื่อปิดแท่ง → เข้าที่ราคาเปิดแท่งถัดไป หักค่าธรรมเนียม/Spread/Swap จริงแล้ว)";
function onGateChange(){
  S.gates.dd=Math.max(1,Math.min(100,Number($("g-dd").value||50)));
  S.gates.maxVol=Math.max(5,Math.min(100,Number($("g-vol").value||60)));
  S.gates.minR2=Math.max(0,Math.min(0.95,Number($("g-r2").value||0)));
  S.gates.trades=Math.max(0,Number($("g-trades").value||0));
  S.gates.minSharpe=Number($("g-sharpe").value||0);
  S.gates.requireRetPos=Boolean($("g-oos-pos").checked);
  S.gates.mode=$("g-mode").value||"sharpe";
  S.gates.topN=Math.max(1,Math.min(30,Number($("g-topn").value||9)));
  $("g-dd-val").textContent=S.gates.dd+"%";
  $("g-vol-val").textContent=S.gates.maxVol>=100?"ไม่จำกัด":(S.gates.maxVol+"%");
  $("g-r2-val").textContent=Number(S.gates.minR2).toFixed(2);
  syncGateUi();
  render();
}
["g-dd","g-vol","g-r2","g-trades","g-sharpe","g-oos-pos","g-mode","g-topn"].forEach(id=>{
  const el=$(id);
  if(el){el.addEventListener("input",onGateChange);el.addEventListener("change",onGateChange)}
});
document.querySelectorAll("#g-mode-pills .seg-btn").forEach(b=>b.onclick=()=>{if($("g-mode"))$("g-mode").value=b.dataset.mode;onGateChange()});
document.querySelectorAll("#g-topn-pills .seg-btn").forEach(b=>b.onclick=()=>{if($("g-topn"))$("g-topn").value=b.dataset.topn;onGateChange()});
if($("rank-search"))$("rank-search").addEventListener("input",e=>{S.rankQ=e.target.value;renderRanking()});
if($("all-search"))$("all-search").addEventListener("input",e=>{S.allQ=e.target.value;S.allPage=1;render()});
if($("alpha-drawer-backdrop"))$("alpha-drawer-backdrop").addEventListener("click",ev=>{if(ev.target===$("alpha-drawer-backdrop"))closeAlphaDrawer()});
addEventListener("keydown",ev=>{if(ev.key==="Escape")closeAlphaDrawer()});
if($("g-reset"))$("g-reset").onclick=()=>{S.gates=Object.assign({},DEFAULT_GATES);S.rankQ="";if($("rank-search"))$("rank-search").value="";S.rankOff.clear();syncGateUi();render()};
document.querySelectorAll("#tabs button").forEach(b=>b.onclick=()=>{S.tab=b.dataset.tab;if(location.hash.includes("tab=")){history.replaceState(null,"",location.hash.replace(/&?tab=(daily|ranking|all)/i,"")||"#");}render()});
addEventListener("hashchange",()=>render());
buildPanels();syncGateUi();render();
addEventListener("resize",()=>{if(S.tab==="daily")drawPanels();else if(S.tab==="ranking")drawRankPanels()});
(function(){
  if(!window.parent||window.parent===window)return;
  document.documentElement.style.minHeight="0";
  document.documentElement.style.height="auto";
  document.body.style.minHeight="0";
  document.body.style.height="auto";
  document.body.style.overflowY="hidden";
  let lastH=0;
  function measureH(){
    const main=document.querySelector(".wrap")||document.body;
    const rectBottom=main?Math.ceil(main.getBoundingClientRect().bottom+24):0;
    return Math.ceil(Math.max(document.body.offsetHeight||0,rectBottom));
  }
  function postH(force){
    const h=measureH();
    if(h>0&&(force||Math.abs(h-lastH)>4)){
      lastH=h;
      try{window.parent.postMessage({type:"writetime-lab-height",height:h},"*");}catch(_e){}
    }
  }
  window.addEventListener("load",()=>postH(true));
  window.addEventListener("resize",()=>postH(false));
  window.addEventListener("hashchange",()=>setTimeout(()=>postH(true),120));
  window.addEventListener("message",(ev)=>{if(ev&&ev.data&&ev.data.type==="writetime-lab-ping-height")postH(true);});
  if(typeof ResizeObserver!=="undefined"){
    const ro=new ResizeObserver(()=>postH(false));
    ro.observe(document.body);
    const main=document.querySelector(".wrap");
    if(main&&main!==document.body)ro.observe(main);
  }
  if(typeof MutationObserver!=="undefined"){
    new MutationObserver(()=>requestAnimationFrame(()=>postH(false))).observe(document.body,{childList:true,subtree:true,attributes:true,attributeFilter:["class","style"]});
  }
  setTimeout(()=>postH(true),120);
  setTimeout(()=>postH(true),500);
  setTimeout(()=>postH(true),1200);
})();
</script>
</body>
</html>
"""


def render_dashboard_html(
    *,
    batch_date: str,
    batch_metrics: Sequence[dict[str, Any]],
    all_models_metrics: Sequence[dict[str, Any]],
    ranking_board: dict[str, Any],
    batch_series: dict[str, dict[str, Any]],
    available_dates: Sequence[dict[str, Any]] = (),
    beta_hub_href: str = DEFAULT_BETA_HUB_HREF,
    default_tab: str = "daily",
    stability_map: Mapping[str, Mapping[str, float]] | None = None,
) -> str:
    rule = ranking_board.get("ranking_rule", {})
    ranking_slim = {
        "ranking_rule": rule,
        "qualified_count": int(ranking_board.get("qualified_count", 0)),
        "top_ranked": [_slim(r) for r in ranking_board.get("top_ranked", [])],
        "top_ranked_by_symbol": {
            s: [_slim(r) for r in rows] for s, rows in (ranking_board.get("top_ranked_by_symbol") or {}).items()
        },
        "disqualified": [_slim(r) for r in ranking_board.get("disqualified", [])],
    }
    dates = [
        {"batch_date": str(d["batch_date"]), "model_count": int(d.get("model_count", 0))}
        for d in available_dates
        if isinstance(d, dict) and _SAFE_DATE_RE.fullmatch(str(d.get("batch_date", "")))
    ]
    if _SAFE_DATE_RE.fullmatch(batch_date) and batch_date not in {d["batch_date"] for d in dates}:
        dates.append({"batch_date": batch_date, "model_count": len(batch_metrics)})
    dates.sort(key=lambda d: d["batch_date"], reverse=True)
    rounds = sorted({int(m["round_no"]) for m in batch_metrics if m.get("round_no") is not None}) or [1]
    batch_ids = [m["model_id"] for m in batch_metrics]
    top_ids = [r["model_id"] for r in ranking_board.get("top_ranked", []) if r.get("model_id")]
    for rows in (ranking_board.get("top_ranked_by_symbol") or {}).values():
        top_ids.extend(r["model_id"] for r in rows if r.get("model_id"))
    # Include top candidates per symbol across all_models_metrics so interactive Gate loosening still plots curves.
    by_sym_all: dict[str, list[dict[str, Any]]] = {}
    for m in all_models_metrics:
        by_sym_all.setdefault(str(m.get("symbol", "")), []).append(m)
    extra_ids: list[str] = []
    for sym_rows in by_sym_all.values():
        ranked_sym = sorted(
            sym_rows,
            key=lambda x: (-float(x.get("sharpe_daily_ann", -999.0)), float(x.get("max_drawdown_pct", 999.0))),
        )
        extra_ids.extend(str(m["model_id"]) for m in ranked_sym[:30] if m.get("model_id"))
    series_ids = list(dict.fromkeys([*batch_ids, *top_ids, *extra_ids]))
    stab_by_id: dict[str, dict[str, float]] = {}
    if stability_map:
        for mid, vals in stability_map.items():
            stab_by_id[str(mid)] = dict(vals)
    for mid, ser in batch_series.items():
        if mid not in stab_by_id:
            stab_by_id[mid] = stability_from_alpha_series(ser)

    def _with_stab(m: dict[str, Any]) -> dict[str, Any]:
        rec = _slim(m, keep_hyp=True)
        mid = str(rec.get("model_id", ""))
        if mid in stab_by_id:
            rec.update(stab_by_id[mid])
        else:
            rec.setdefault("ann_vol_pct", 0.0)
            rec.setdefault("ulcer_index_pct", 0.0)
            rec.setdefault("equity_r2", 0.0)
        return rec

    payload = {
        "batch_date": batch_date,
        "generated_at_utc": ranking_board.get("generated_at_utc", ""),
        "total_trials": int(ranking_board.get("total_trials", 0)),
        "top_n": int(rule.get("top_n", 9)),
        "oos_fraction": next((m.get("oos_fraction") for m in batch_metrics if m.get("oos_fraction") is not None), 0.0),
        "default_tab": default_tab if default_tab in {"daily", "ranking", "all"} else "daily",
        "rounds": rounds,
        "beta_hub_href": beta_hub_href,
        "batch_models": [_with_stab(m) for m in batch_metrics],
        "models": [_with_stab(m) for m in all_models_metrics],
        "series": {mid: batch_series[mid] for mid in series_ids if mid in batch_series},
        "ranking": ranking_slim,
        "available_dates": dates,
    }
    title = f"WriteTime Research Lab — Alpha 9-Panel Dashboard ({html.escape(batch_date)})"
    return _DASHBOARD_TEMPLATE.replace("__TITLE__", title).replace("__PAYLOAD__", _safe_inline_json(payload))


_SLIM_KEYS = (
    "model_id", "symbol", "timeframe", "direction", "family", "round_no", "batch_date", "trial_number",
    "total_return_pct", "cagr_pct", "max_drawdown_pct", "sharpe_daily_ann", "sortino_daily_ann", "is_sharpe_ann", "oos_sharpe_ann",
    "oos_return_pct", "oos_max_drawdown_pct", "trades", "win_rate_pct", "profit_factor", "exposure_pct",
    "buy_hold_return_pct", "beta_to_underlying", "corr_to_underlying", "dsr_approx", "oos_fraction", "liquidated",
    "disqualify_reasons", "rank", "days_covered", "data_is_proxy",
    "ann_vol_pct", "ulcer_index_pct", "equity_r2",
    "accounting_mode", "full_cash_1x", "split_mode", "max_oz_xau", "max_oz_xag", "initial_capital",
    "net_pnl_usd", "max_dd_usd", "pnl_to_dd_ratio", "peak_oz_xau", "peak_oz_xag", "peak_notional_usd",
    "peak_entry_leverage", "peak_gross_leverage", "cash_scaled_entries",
    "peak_margin_100x_usd", "safe_cash_100x_usd", "total_spread_usd", "total_swap_usd", "worst_trade_usd",
    "hedge_mode", "size_mode", "avg_gross_scale", "avg_w_xau", "avg_w_xag", "beta_to_xau", "beta_to_xag", "total_swap_pnl_pct",
)


def _slim(m: dict[str, Any], keep_hyp: bool = False) -> dict[str, Any]:
    out = {k: m[k] for k in _SLIM_KEYS if k in m}
    params = m.get("params") if isinstance(m.get("params"), dict) else {}
    for pk in ("hedge_mode", "size_mode", "split_mode"):
        if not out.get(pk) and params.get(pk):
            out[pk] = str(params[pk])
    out["label"] = humanize_alpha_model(m)
    if keep_hyp and m.get("hypothesis"):
        out["hypothesis"] = str(m["hypothesis"])[:300]
    return out


def render_portal_index_html(
    *,
    daily_days: Sequence[dict[str, Any]],
    ranking_board: dict[str, Any],
    latest_date: str | None = None,
    central_hub_href: str = "../index.html",
    beta_hub_href: str = "../beta/index.html",
) -> str:
    """Static zero-JS archive hub listing every Alpha day + cumulative Top-9, with a link to the Beta hub."""
    days = sorted(
        (d for d in daily_days if isinstance(d, dict) and _SAFE_DATE_RE.fullmatch(str(d.get("batch_date", "")))),
        key=lambda d: d["batch_date"],
        reverse=True,
    )
    rule = ranking_board.get("ranking_rule", {})
    top_n = int(rule.get("top_n", 9))
    latest = latest_date if latest_date and _SAFE_DATE_RE.fullmatch(latest_date) else (days[0]["batch_date"] if days else "")
    e = html.escape

    def _day_row(d: dict[str, Any]) -> str:
        sym = ", ".join(f"{e(k)}: {v}" for k, v in sorted((d.get("by_symbol") or {}).items()))
        link = (
            f'<a href="{e(d["dashboard_rel_path"])}">dashboard</a>' if d.get("has_dashboard", True) else "–"
        ) + (f' · <a href="{e(d["summary_rel_path"])}">summary</a>' if d.get("has_summary") else "")
        return (
            f"<tr><td>{e(d['batch_date'])}</td><td>{int(d.get('model_count', 0))}</td>"
            f"<td>{e(','.join(str(r) for r in d.get('rounds', [])) or '1')}</td><td>{sym}</td>"
            f"<td>{int(d.get('profitable_count', d.get('profitable_oos_count', 0)))}</td>"
            f"<td>{e(str(d.get('best_sharpe_model_id', d.get('best_oos_sharpe_model_id', ''))))} ({float(d.get('best_sharpe', d.get('best_oos_sharpe', 0))):.2f})</td><td>{link}</td></tr>"
        )

    top_rows = "".join(
        f"<tr><td>#{int(r['rank'])}</td><td title='{e(str(r['model_id']))}'><b>{e(humanize_alpha_model(r))}</b></td><td>{e(str(r.get('symbol')))}</td>"
        f"<td>{e(str(r.get('timeframe')))}</td><td>{float(r.get('sharpe_daily_ann', 0)):.2f}</td>"
        f"<td>{float(r.get('total_return_pct', 0)):+.1f}%</td><td>{float(r.get('max_drawdown_pct', 0)):.1f}%</td>"
        f"<td>{float(r.get('dsr_approx', 0)):.2f}</td></tr>"
        for r in ranking_board.get("top_ranked", [])
    ) or '<tr><td colspan="8">No model passes the hard gates yet.</td></tr>'
    latest_link = f'<a class="btn" href="daily/{e(latest)}/dashboard.html">Open latest ({e(latest)})</a>' if latest else ""
    return f"""<!DOCTYPE html>
<html lang="th"><head><meta charset="UTF-8" /><meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>WriteTime Research Lab — Alpha Research Hub</title>
<style>
body{{margin:0;padding:22px;background:#0b1017;color:#e6edf6;font:13px/1.5 -apple-system,Segoe UI,Roboto,sans-serif}}
body.in-iframe .pbar{{display:none!important}}
.w{{max-width:1200px;margin:0 auto}}h1{{font-size:20px;margin:0 0 4px}}.m{{color:#8ea0b8}}
.card{{background:#121923;border:1px solid #263244;border-radius:12px;padding:14px;margin-top:14px;overflow-x:hidden}}
table{{border-collapse:collapse;width:100%;table-layout:fixed}}th,td{{padding:7px 8px;border-bottom:1px solid #263244;text-align:left;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}}th{{color:#8ea0b8}}
@media(max-width:820px){{.card{{overflow-x:auto}}table{{min-width:760px}}}}
a{{color:#93c5fd}}a.btn{{display:inline-flex;align-items:center;min-height:32px;padding:7px 12px;border:1px solid #263244;border-radius:8px;background:#192331;text-decoration:none;margin-right:8px;font-weight:700}}
a.btn.alpha-cta{{background:#f59e0b;color:#0b1017;border-color:#f59e0b}}
.pbar{{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;background:#0f1722;border:1px solid #263244;border-left:4px solid #f59e0b;border-radius:12px;padding:10px 14px;margin-bottom:14px}}
.pp{{display:inline-flex;align-items:center;min-height:32px;padding:5px 11px;border-radius:999px;font-size:12px;font-weight:700;text-decoration:none;border:1px solid #263244;background:#192331;color:#e6edf6;margin-left:6px}}
.pp.a-on{{background:#f59e0b;color:#0b1017;border-color:#f59e0b}}.pp.b-go{{color:#60a5fa;border-color:rgba(59,130,246,.45);background:rgba(59,130,246,.12)}}
</style></head><body><div class="w">
<nav class="pbar"><a href="{e(central_hub_href)}" style="display:inline-flex;align-items:center;gap:10px;text-decoration:none;color:inherit;"><img src="../writetime_logo.png" alt="WRITE TIME" style="width:28px;height:28px;border-radius:7px;object-fit:cover;border:1px solid #2d384e;background:#000;" /><b style="font-size:14px">WriteTime Research Lab · Central Portal</b></a><div><a class="pp" href="{e(central_hub_href)}">หน้าหลัก (WriteTime Lab)</a><a class="pp a-on" href="index.html">ALPHA Track · XAU + ETH + NASDAQ + GSR</a><a class="pp b-go" href="{e(beta_hub_href)}">BETA Track · ETH Grid</a></div></nav>
<h1>WriteTime Research Lab — ALPHA TRACK Hub (XAUUSD + ETHUSDT + NASDAQ + GSR Pairs)</h1>
<div class="m">Generated {e(str(ranking_board.get('generated_at_utc', '')))} · {len(days)} day(s) · {int(ranking_board.get('total_models', 0))} models · N_trials={int(ranking_board.get('total_trials', 0))} · 5 rounds/day Core + 5 rounds/day GSR Pairs</div>
<div style="margin-top:12px">{latest_link.replace('class="btn"', 'class="btn alpha-cta"')}<a class="btn" href="{e(central_hub_href)}">กลับฐานกลาง (Central Hub)</a><a class="btn" href="{e(beta_hub_href)}">สลับไป BETA Hub</a></div>
<div class="card"><b>Cumulative Top-{top_n}</b> <span class="m">(Full Sharpe DESC, Max DD ASC; DSR≈ = multiple-testing haircut)</span>
<table><thead><tr><th>Rank</th><th>Model</th><th>Sym</th><th>TF</th><th>Sharpe</th><th>Return</th><th>Max DD</th><th>DSR≈</th></tr></thead><tbody>{top_rows}</tbody></table></div>
<div class="card"><b>Daily batches</b>
<table><thead><tr><th>Date</th><th>Models</th><th>Rounds</th><th>By symbol</th><th>Profitable</th><th>Best Sharpe</th><th>Links</th></tr></thead><tbody>{"".join(_day_row(d) for d in days)}</tbody></table></div>
<div class="m" style="margin-top:14px">Exploratory research only. XAUUSD uses Binance PAXGUSDT proxy; ETHUSDT uses Binance ETHUSDT; NASDAQ uses Binance QQQUSDT proxy; GSR uses real Valetax MT5 XAUUSD/XAGUSD 2-leg pairs (per-bar spread + swap).</div>
</div><script>(function(){{if(!window.parent||window.parent===window)return;document.body.classList.add("in-iframe");document.documentElement.style.minHeight="0";document.body.style.minHeight="0";document.body.style.overflowY="hidden";var l=0;function p(){{var h=Math.ceil(Math.max(document.body.offsetHeight||0,document.body.scrollHeight||0));if(h>0&&Math.abs(h-l)>4){{l=h;try{{window.parent.postMessage({{type:"writetime-lab-height",height:h}},"*");}}catch(e){{}}}}}}window.addEventListener("load",p);window.addEventListener("resize",p);if(typeof ResizeObserver!=="undefined")new ResizeObserver(p).observe(document.body);setTimeout(p,120);setTimeout(p,500);}})();</script></body></html>
"""
