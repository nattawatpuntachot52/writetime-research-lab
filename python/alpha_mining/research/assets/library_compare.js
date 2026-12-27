// The URL carries short public trial codes. Persistence uses full IDs so a stale
// selection cannot silently turn into a different record.
function compareCode(m) {
  return (m.track === "beta" ? "B-" : "A-") + String(m.trial_number).padStart(3, "0");
}

function comparisonMetrics(track) {
  // [key, label, unit, direction (1 = lower is better), decimals]
  const shared = [
    ["max_drawdown_pct", "Max DD", "%", 1], ["ann_vol_pct", "Vol/ปี", "%", 1],
    ["equity_r2", "R²", "", -1, 3], ["trades", "Trades", "", -1, 0]
  ];
  if (track === "beta") return [
    ["cashflow_net_usd", "Cashflow", "USDT"], ["mtm_pnl_usd", "MTM", "USDT"],
    ["total_return_pct", "MTM", "%"], shared[0], ["cashflow_to_dd_ratio", "CF/DD", "×", -1, 4],
    ["avg_weekly_cf_usd", "CF/สัปดาห์", "USDT"], ["active_trading_pct", "Activity", "%", -1, 1],
    ...shared.slice(1), ["stable_cf", "CF/Vol", ""]
  ];
  if (track === "alpha") return [
    ["sharpe_daily_ann", "Sharpe", "", -1, 4], ["total_return_pct", "Return", "%"],
    ["cagr_pct", "CAGR", "%"], ...shared,
    ["oos_sharpe_ann", "OOS Sharpe", "", -1, 4], ["stable_sharpe", "Sharpe × R²", ""]
  ];
  return [["total_return_pct", "Return", "%"], ...shared, ["sharpe_daily_ann", "Sharpe", ""], ["ulcer_index_pct", "Ulcer", "%", 1]];
}

function rankSelection(rows, metric, reverse = false) {
  const [key, , , direction = -1] = metric;
  return [...rows].sort((a, b) => {
    if (!Number.isFinite(a[key])) return Number.isFinite(b[key]) ? 1 : 0;
    if (!Number.isFinite(b[key])) return -1;
    const delta = (a[key] - b[key]) * direction * (reverse ? -1 : 1);
    if (delta) return delta;
    if (key === "stable_cf") return b.equity_r2 - a.equity_r2;
    if (key === "cashflow_to_dd_ratio") return b.cashflow_net_usd - a.cashflow_net_usd;
    return a.max_drawdown_pct - b.max_drawdown_pct || a.trial_number - b.trial_number;
  });
}

// Visibility belongs to the current comparison URL, not the saved selection.
function comparisonVisibility() {
  const hidden = new Set();
  const visible = rows => rows.filter(m => !hidden.has(m.model_id));
  const hiddenCodes = rows => rows.filter(m => hidden.has(m.model_id)).map(m => m.code);
  function restore(rows, raw) {
    const codes = new Set((raw || "").toUpperCase().split(","));
    hidden.clear();
    for (const m of rows) if (codes.has(m.code)) hidden.add(m.model_id);
    if (hidden.size === rows.length) hidden.clear();
  }
  function toggle(id) {
    if (!hidden.delete(id)) hidden.add(id);
  }
  return {visible, hiddenCodes, toggle, restore, showAll:() => hidden.clear()};
}

const Compare = (() => {
  const limit = 30;
  const storageKey = "wt_lab_compare_v1";
  const byId = new Map(MODELS.map(m => [m.model_id, m]));
  const byCode = new Map(MODELS.map(m => [compareCode(m), m]));
  const selected = new Set();
  const visibility = comparisonVisibility();
  const series = new Map();
  const pending = new Map();
  const panel = $("compare-view");
  const query = $("cmp-query"), results = $("cmp-results");
  const active = () => !panel.classList.contains("hidden");
  const codes = () => [...selected].map(id => compareCode(byId.get(id)));
  const palette = () => document.body.classList.contains("light")
    ? [
        "#1563d7","#047a67","#ad5408","#7731c0","#c42763","#087e97","#697610","#c03524","#505aa9","#0f766e",
        "#b45309","#9333ea","#be123c","#0369a1","#15803d","#a16207","#4338ca","#be185d","#0e7490","#4d7c0f",
        "#c2410c","#6d28d9","#9f1239","#1d4ed8","#047857","#92400e","#7e22ce","#881337","#1e40af","#166534"
      ]
    : [
        "#60a5fa","#34d399","#fbbf24","#c4a1ff","#fb8bbc","#22d3ee","#b5e55a","#ff816a","#9faeff","#2dd4bf",
        "#f59e0b","#a855f7","#fb7185","#38bdf8","#4ade80","#facc15","#818cf8","#f472b6","#06b6d4","#a3e635",
        "#fb923c","#e879f9","#f87171","#93c5fd","#6ee7b7","#fcd34d","#d8b4fe","#fda4af","#67e8f9","#bef264"
      ];
  const dot = '<span class="cmp-dot" aria-hidden="true"></span>';
  let sortKey = "", reverse = false, focusId = "", renderVersion = 0, timer, resizeTimer;
  let chartRows = [];
  try {
    const saved = JSON.parse(localStorage.getItem(storageKey));
    if (Array.isArray(saved)) saved.filter(id => byId.has(id)).slice(0, limit).forEach(id => selected.add(id));
  } catch (_) { /* Browsing without storage still supports a comparison URL. */ }

  function notify(text) {
    clearTimeout(timer);
    $("cmp-status").textContent = text;
    $("cmp-status").hidden = false;
    timer = setTimeout(() => { $("cmp-status").hidden = true; }, 3200);
  }
  function save() {
    try { localStorage.setItem(storageKey, JSON.stringify([...selected])); } catch (_) {}
  }
  function compareHash() {
    const hidden = visibility.hiddenCodes(selectedRows());
    return "#compare=" + codes().join(",") + (hidden.length ? "&hide=" + hidden.join(",") : "") +
      (sortKey ? "&sort=" + sortKey : "") + (reverse ? "&reverse=1" : "");
  }
  function updateHash() {
    if (active()) history.replaceState(null, "", compareHash());
  }
  function codeFor(token) {
    const match = /^([ab])-?(\d+)$/i.exec(token.trim());
    return match ? match[1].toUpperCase() + "-" + String(Number(match[2])).padStart(3,"0") : "";
  }
  function selectedRows() {
    const pal = palette();
    return [...selected].map((id, idx) => {
      const m = byId.get(id);
      return {...m, code:compareCode(m), color:pal[idx % pal.length], series:series.get(id) || null,
        stable_cf:m.cashflow_net_usd / Math.max(1, m.ann_vol_pct || 20),
        stable_sharpe:(m.sharpe_daily_ann || m.oos_sharpe_ann || 0) * Math.max(0.05, m.equity_r2 || 0)};
    });
  }
  function checkbox(m) {
    const code = compareCode(m);
    return `<label><input type="checkbox" data-cmp-id="${esc(m.model_id)}" aria-label="เลือก ${esc(code)} เพื่อเปรียบเทียบ" ${selected.has(m.model_id) ? "checked" : ""}></label>`;
  }
  function buttonLabel(on) {
    return on ? "✓ เลือกเทียบแล้ว" : "＋ เพิ่มใน Compare";
  }
  function pickButton(m) {
    const on = selected.has(m.model_id);
    return `<button class="btn cmp-toggle" type="button" data-cmp-id="${esc(m.model_id)}" aria-pressed="${on}">${buttonLabel(on)}</button>`;
  }
  function visibilityButton(m, on) {
    const action = (on ? "ซ่อน " : "แสดง ") + m.code;
    const eye = `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor"
      stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/>
      ${on ? "" : '<path d="M3 3l18 18" stroke-width="2.5"/>'}</svg>`;
    return `<button type="button" class="cmp-visibility" style="--series:${m.color}" data-visibility="${esc(m.model_id)}"
      aria-label="${esc(action)}" data-visible="${on}" title="${esc(action)} · ${esc(m.title)}">
      ${eye}<span>${esc(m.code)}</span></button>`;
  }
  function syncPicks() {
    const rows = selectedRows();
    const off = visibility.hiddenCodes(rows);
    const controls = rows.map(m => visibilityButton(m, !off.includes(m.code)));
    const chips = rows.map((m,i) => `<span class="cmp-choice">${controls[i]}
      <button type="button" data-unpick="${esc(m.model_id)}" title="นำออกจากชุด" aria-label="นำ ${esc(m.code)} ออก">×</button></span>`).join("");
    $("cmp-picks").innerHTML = chips || '<span class="mut">ติ๊กเลือกโมเดลจากตารางได้เลย</span>';
    $("cmp-legend").innerHTML = chips;
    $("cmp-colors").innerHTML = controls.join("");
    $("cmp-count").textContent = rows.length + " / " + limit;
    $("cmp-tally").textContent = off.length ? `แสดง ${rows.length - off.length} จาก ${rows.length}` : $("cmp-count").textContent;
    document.querySelectorAll("[data-show-all]").forEach(btn => {
      btn.hidden = !off.length && !btn.closest("#cmp-graphs");
      btn.disabled = !off.length;
    });
    document.querySelector(".cmp-number").textContent = String(rows.length);
    document.querySelectorAll("[data-clear]").forEach(btn => { btn.hidden = !rows.length; });
    if (!active()) {
      document.querySelectorAll("input[data-cmp-id]").forEach(input => { input.checked = selected.has(input.dataset.cmpId); });
    }
    document.querySelectorAll("button.cmp-toggle").forEach(btn => {
      const on = selected.has(btn.dataset.cmpId);
      btn.textContent = buttonLabel(on);
      btn.setAttribute("aria-pressed", String(on));
    });
    $("cmp-open").href = $("nav-compare").href = compareHash();
  }
  function refreshSelection() {
    // Purge removed IDs and recover if the only visible model was removed.
    const rows = selectedRows();
    visibility.restore(rows, visibility.hiddenCodes(rows).join(","));
    save();
    if (active()) renderBoard();
    else syncPicks();
  }
  function toggle(id) {
    if (!byId.has(id)) return;
    if (!selected.delete(id)) {
      if (selected.size >= limit) {
        notify(`เลือกได้สูงสุด ${limit} โมเดล กรุณานำตัวเดิมออกก่อน`);
        syncPicks();
        return;
      }
      selected.add(id);
    }
    refreshSelection();
  }
  function searchMatches() {
    const text = query.value.trim().toLowerCase();
    const exact = byCode.get(codeFor(text));
    const hits = MODELS.filter(m => !selected.has(m.model_id) && (
      !text || exact === m || compareCode(m).toLowerCase().includes(text) ||
      [m.model_id, m.title, m.symbol, m.timeframe, m.family, m.spec?.signal_spec].some(s => String(s || "").toLowerCase().includes(text))
    ));
    hits.sort((a,b) => Number(b === exact) - Number(a === exact) ||
      String(b.batch_date).localeCompare(String(a.batch_date)) || b.trial_number - a.trial_number);
    return hits.slice(0, 12);
  }
  function suggest() {
    if (!active()) return;
    results.hidden = false;
    if (selected.size === limit) {
      results.innerHTML = `<div class="mut">เลือกครบ ${limit} โมเดลแล้ว นำโมเดลออกเพื่อเลือกตัวอื่น</div>`;
      return;
    }
    const hits = searchMatches();
    results.innerHTML = hits.map(m => `<button type="button" data-suggest="${esc(m.model_id)}"><span class="cmp-check">＋</span>${esc(m.title)}</button>`).join("")
      || '<div class="mut">ไม่พบโมเดลเพิ่ม ลองค้นหาด้วยเลขโมเดล</div>';
  }
  function acceptSuggestion(id) {
    if (!selected.has(id)) toggle(id);
    query.value = "";
    query.focus();
    results.hidden = true;
  }
  function addCodes() {
    const tokens = query.value.trim().split(/[\s,;]+/).filter(Boolean);
    if (!tokens.length || !tokens.every(codeFor)) return false;
    const models = tokens.map(t => byCode.get(codeFor(t)));
    if (models.some(m => !m)) {
      notify("ตรวจรหัสอีกครั้ง เช่น B-280, B-529");
      return true;
    }
    const next = new Set([...selected, ...models.map(m => m.model_id)]);
    if (next.size > limit) { notify(`เลือกได้สูงสุด ${limit} โมเดล`); return true; }
    if (next.size === selected.size) notify("โมเดลนี้อยู่ในชุดเปรียบเทียบแล้ว");
    next.forEach(id => selected.add(id));
    query.value = "";
    refreshSelection();
    results.hidden = true;
    return true;
  }
  function metricText(m, metric) {
    const [key, , unit, , digits=2] = metric;
    if (!Number.isFinite(m[key])) return "—";
    const n = m[key].toLocaleString("en-US", {minimumFractionDigits:digits,maximumFractionDigits:digits});
    return n + (unit === "USDT" ? "" : unit);
  }
  function renderKpis(rows, track, metrics) {
    const best = key => {
      const metric = metrics.find(col => col[0] === key);
      const m = rankSelection(rows, metric)[0];
      return `<div class="card"><div class="kl">${esc(metric[1])}${metric[3] === 1 ? " ต่ำสุด" : " สูงสุด"}${metric[2] === "USDT" ? " (USDT)" : ""}</div>
        <div class="kv" style="--series:${m.color}">${dot}${metricText(m, metric)}</div><div class="ks">${Number.isFinite(m[key]) ? esc(m.code) : "ไม่มีข้อมูล"}</div></div>`;
    };
    const keys = track === "beta" ? ["cashflow_net_usd", "mtm_pnl_usd"] :
      track === "alpha" ? ["sharpe_daily_ann", "total_return_pct"] : ["total_return_pct", "sharpe_daily_ann"];
    $("cmp-kpis").innerHTML = [...keys,"max_drawdown_pct","equity_r2"].map(best).join("");
  }
  function inspect(m) {
    focusId = m.model_id;
    const stats = m.track === "beta" ? [
      ["ถือสิ้นช่วง", num(m.ending_open_qty,3)+" ETH"], ["สถานะค้าง",num(m.unrealized_end_usd)+" USDT"],
      ["ค่าธรรมเนียม",num(m.fees_paid)+" USDT"], ["Funding",num(m.funding_pnl)+" USDT"]
    ] : [["สินทรัพย์",m.symbol], ["Win rate", num(m.win_rate_pct,1)+"%"], ["Exposure",num(m.exposure_pct,1)+"%"], ["ช่วงทดสอบ",num(m.days_covered,0)+" วัน"]];
    $("cmp-focus").innerHTML = `<div class="cmp-desc"><strong>${esc(m.title)}</strong>
      <div class="mut">${esc(m.window_start)} → ${esc(m.window_end)} · ${num(m.days_covered,0)} วัน${m.would_liquidate ? ' · <b class="neg">Liquidated</b>' : ""}</div></div>
      <div class="cmp-stats">${stats.map(([k,v]) => `<div><span class="mut">${esc(k)}</span><b>${esc(v)}</b></div>`).join("")}</div>
      <a class="btn" href="#model=${encodeURIComponent(m.model_id)}">Dashboard ${esc(m.code)} →</a>`;
    $("cmp-table").querySelectorAll("tr[data-focus]").forEach(tr => {
      tr.classList.toggle("sel", tr.dataset.focus === focusId);
      tr.querySelector("button").setAttribute("aria-pressed", String(tr.dataset.focus === focusId));
    });
  }
  function renderTable(rows, metrics, metric) {
    const list = rankSelection(rows, metric, reverse);
    const ascending = (metric[3] === 1) !== reverse;
    const heading = col => {
      const sorted = col[0] === sortKey;
      const state = sorted ? `aria-sort="${ascending ? "ascending" : "descending"}"` : "";
      const title = col[1] === "MTM" ? `MTM (${col[2]})` : col[1];
      return `<th scope="col" ${state}><button type="button" data-sort="${col[0]}">${esc(title)}${sorted ? (ascending ? " ↑" : " ↓") : ""}</button></th>`;
    };
    $("cmp-table").innerHTML = `<thead><tr><th scope="col">#</th><th scope="col">โมเดล / กลยุทธ์</th>${metrics.map(heading).join("")}</tr></thead>
      <tbody>${list.map((m, i) => `<tr data-focus="${esc(m.model_id)}" style="--series:${m.color}">
        <td class="mut">${i+1}</td><td><button class="cmp-title" type="button" title="${esc(m.title)}">${dot}<b>${esc(m.code)}</b>
        <span>${esc(m.title.replace(/^[AB]-\d+\s*·\s*/,""))}</span></button></td>
        ${metrics.map(col => `<td class="${col[0]===sortKey ? "cmp-sort-value" : ""}${m[col[0]] < 0 ? " neg" : ""}">${metricText(m,col)}</td>`).join("")}
      </tr>`).join("")}</tbody>`;
    inspect(list.find(m => m.model_id === focusId) || list[0]);
  }
  async function fetchSeries(m) {
    const response = await fetch(m.compare_src, {mode:"same-origin", credentials:"same-origin", redirect:"error"});
    if (!response.ok) throw new Error("Series unavailable");
    const raw = await response.json();
    if (raw.model_id !== m.model_id || raw.track !== m.track) throw new Error("Unexpected series");
    const values = m.track === "beta" ? raw.equity : raw.strategy_bp;
    if (!Array.isArray(values) || !values.length) throw new Error("Missing history");
    if (selected.has(m.model_id)) series.set(m.model_id,raw);
  }
  function loadSeries(m) {
    const id = m.model_id;
    if (series.has(id) || !/^compare\/[a-f0-9]{64}\.json$/.test(m.compare_src || "")) return;
    if (!pending.has(id)) pending.set(id, fetchSeries(m).finally(() => pending.delete(id)));
    return pending.get(id);
  }
  async function renderGraphs(rows, version) {
    const host = $("cmp-charts");
    const missing = rows.filter(m => !m.series);
    if (missing.length) {
      // A shared link may reveal a series for the first time far down the page.
      if (host.childElementCount) host.style.minHeight = host.offsetHeight + "px";
      $("cmp-loading").replaceChildren();
      host.innerHTML = '<div class="mut" role="status">กำลังโหลดข้อมูลรายวันของโมเดลที่แสดง…</div>';
      await Promise.allSettled(missing.map(loadSeries));
    }
    if (version !== renderVersion || !active()) return;
    chartRows = visibility.visible(selectedRows());
    const failed = chartRows.filter(m => !m.series);
    $("cmp-loading").textContent = failed.length ? "ไม่มีข้อมูลกราฟรายวันของ " + failed.map(m=>m.code).join(", ") + " " : "";
    if (failed.some(m => m.compare_src)) {
      const retry = document.createElement("button");
      retry.type = "button";
      retry.className = "pill";
      retry.textContent = "ลองอีกครั้ง";
      retry.onclick = renderBoard;
      $("cmp-loading").append(retry);
    }
    drawComparison(host,chartRows);
    host.style.minHeight = "";
  }
  function renderBoard() {
    const version = ++renderVersion;
    chartRows = [];
    const rows = visibility.visible(selectedRows());
    for (const id of series.keys()) if (!selected.has(id)) series.delete(id);
    $("cmp-board").hidden = selected.size < 2;
    $("cmp-empty").hidden = selected.size >= 2;
    const track = rows.every(m=>m.track===rows[0].track) ? rows[0]?.track : "mixed";
    $("cmp-context").textContent = track === "beta" ? "Beta · ETH Grid" : track === "alpha" ? "Alpha" : track ? "Alpha + Beta" : "";
    if (selected.size >= 2) {
      const metrics = comparisonMetrics(track);
      const metric = metrics.find(col => col[0] === sortKey) || metrics[0];
      if (sortKey !== metric[0]) reverse = false;
      sortKey = metric[0];
      $("cmp-sort").innerHTML = metrics.map(col => `<option value="${col[0]}">${esc(col[1])}${col[2] ? " ("+col[2]+")" : ""}</option>`).join("");
      $("cmp-sort").value = sortKey;
      const periods = new Set(rows.map(m => [m.window_start,m.window_end].join(" → ")));
      const dateNote = periods.size === 1 ? [...periods][0] : "ช่วงทดสอบต่างกัน · ตัวเลขเต็มช่วงของแต่ละโมเดล";
      $("cmp-window").textContent = dateNote + (track === "beta" ? " · จำนวนเงินเป็น USDT" : track === "mixed" ? " · Return ใช้ผลเต็มช่วงและรวมสถานะค้างของ Beta" : "");
      $("cmp-window").classList.toggle("cmp-caution", periods.size > 1);
      $("cmp-note").hidden = track === "beta";
      renderKpis(rows,track,metrics);
      renderTable(rows,metrics,metric);
      renderGraphs(rows,version);
    } else {
      $("cmp-charts").replaceChildren();
      $("cmp-charts").style.minHeight = "";
      $("cmp-empty").querySelector("h2").textContent = rows.length ? "เลือกเพิ่มอีก 1 โมเดลเพื่อเปรียบเทียบ" : "เลือกโมเดลที่อยากเทียบ";
      sortKey = "";
      reverse = false;
    }
    syncPicks();
    updateHash();
  }
  function enter(params) {
    const tokens = (params.get("compare") || "").split(",").filter(Boolean);
    if (tokens.length || location.hash.startsWith("#compare=")) {
      const group = new Set(tokens.map(t => byCode.get(codeFor(t))?.model_id).filter(Boolean));
      selected.clear();
      [...group].slice(0,limit).forEach(id => selected.add(id));
      if (group.size > limit || group.size !== tokens.length) notify(`โหลดเฉพาะรหัสที่พบและไม่ซ้ำได้สูงสุด ${limit} โมเดล`);
      save();
    }
    visibility.restore(selectedRows(), params.get("hide"));
    sortKey = params.get("sort") || "";
    reverse = params.get("reverse") === "1";
    $("catalog-view").classList.add("hidden");
    $("detail-view").classList.add("hidden");
    panel.classList.remove("hidden");
    $("nav-lib").classList.remove("active");
    $("nav-compare").classList.add("active");
    renderBoard();
    window.scrollTo(0,0);
  }
  function leave() {
    ++renderVersion;
    results.hidden = true;
    panel.classList.add("hidden");
    $("nav-lib").classList.add("active");
    $("nav-compare").classList.remove("active");
    syncPicks();
  }
  function resize() {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      if (active() && chartRows.length) drawComparison($("cmp-charts"),chartRows);
    },120);
  }
  function refreshTheme() {
    if (active()) renderBoard();
    else syncPicks();
  }
  function navHeight() {
    const topEl = document.querySelector(".topnav");
    document.documentElement.style.setProperty("--cmp-nav-height", (topEl ? topEl.offsetHeight : 0) + "px");
  }
  navHeight();
  window.addEventListener("resize", navHeight);
  $("cmp-add").onclick = () => { query.focus(); suggest(); };
  query.addEventListener("focus",suggest);
  query.addEventListener("input",suggest);
  query.addEventListener("keydown", e => {
    if (e.key === "Enter") {
      e.preventDefault();
      if (!query.value.trim()) return;
      if (addCodes()) return;
      if (results.hidden) suggest();
      results.querySelector("button")?.click();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (results.hidden) suggest();
      results.querySelector("button")?.focus();
    } else if (e.key === "Escape") results.hidden = true;
  });
  results.onkeydown = e => {
    if (e.key === "Escape") { query.focus(); results.hidden = true; }
    if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      e.preventDefault();
      const next = e.key === "ArrowUp" ? e.target.previousElementSibling || query : e.target.nextElementSibling;
      next?.focus();
    }
  };
  results.onclick = e => {
    const button = e.target.closest("button[data-suggest]");
    if (button) acceptSuggestion(button.dataset.suggest);
  };
  document.addEventListener("focusin",e => { if (!e.target.closest(".cmp-search, #cmp-add")) results.hidden = true; });
  document.addEventListener("click",e => {
    if (!e.target.closest(".cmp-search, #cmp-add")) results.hidden = true;
    const control = e.target.closest("button[data-visibility], button[data-show-all]");
    if (control) {
      const id = control.dataset.visibility;
      const group = control.closest("#cmp-legend, #cmp-picks, #cmp-colors");
      const graphs = control.closest("#cmp-graphs");
      const top = graphs?.getBoundingClientRect().top;
      if (id) {
        const shown = visibility.visible(selectedRows());
        if (shown.length === 1 && shown[0].model_id === id) {
          notify("ต้องแสดงอย่างน้อย 1 โมเดล");
          return;
        }
        visibility.toggle(id);
      } else visibility.showAll();
      if (active()) renderBoard();
      else syncPicks();
      if (group) {
        const next = [...group.querySelectorAll("[data-visibility]")].find(b => b.dataset.visibility === id);
        next?.focus({preventScroll:true});
      }
      // Keep the same graph in view as the ranking above it gains or loses rows.
      if (graphs) {
        const shift = graphs.getBoundingClientRect().top - top;
        if (shift) window.scrollBy({top:shift, behavior:"instant"});
      }
      return;
    }
    const button = e.target.closest("button[data-cmp-id], button[data-unpick], button[data-clear]");
    if (!button) return;
    if (button.hasAttribute("data-clear")) { selected.clear(); refreshSelection(); }
    else toggle(button.dataset.cmpId || button.dataset.unpick);
  });
  $("lib-body").addEventListener("change",e => {
    if (e.target.matches("input[data-cmp-id]")) toggle(e.target.dataset.cmpId);
  });
  $("cmp-table").addEventListener("click",e => {
    const button = e.target.closest("button[data-sort]");
    if (button) {
      reverse = button.dataset.sort === sortKey && !reverse;
      sortKey = button.dataset.sort;
      renderBoard();
      return;
    }
    const row = e.target.closest("tr[data-focus]");
    if (row) inspect(selectedRows().find(m => m.model_id === row.dataset.focus));
  });
  $("cmp-sort").onchange = () => { sortKey = $("cmp-sort").value; reverse = false; renderBoard(); };
  $("cmp-jump").onclick = () => $("cmp-graphs").scrollIntoView({block:"start"});
  $("cmp-share").onclick = async () => {
    const link = location.href;
    try {
      await navigator.clipboard.writeText(link);
      notify("คัดลอกลิงก์แล้ว");
    } catch (_) { window.prompt("คัดลอกลิงก์ชุดเปรียบเทียบ", link); }
  };
  return {active, checkbox, pickButton, enter, leave, refreshTheme, resize};
})();
