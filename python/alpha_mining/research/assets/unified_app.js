(function () {
  "use strict";

  var MAX_COMPARE = 30;
  var PALETTE = [
    "#38bdf8", "#f5b942", "#22c55e", "#a78bfa", "#fb7185",
    "#2dd4bf", "#fb923c", "#60a5fa", "#facc15", "#e879f9",
    "#34d399", "#f43f5e", "#818cf8", "#4ade80", "#f97316"
  ];

  var TRACK_COLORS = {
    gsr: "#f5b942",
    grid: "#38bdf8",
    xau: "#fbbf24",
    eth: "#a78bfa",
    nas: "#22c55e"
  };

  var TRACK_RANK_MODES = {
    gsr: [
      { id: "sharpe", label: "Sharpe สูงสุด" },
      { id: "pnl_dd", label: "PnL / DD สูงสุด" },
      { id: "net_pnl", label: "Net PnL ($) สูงสุด" },
      { id: "low_dd", label: "Max DD ต่ำสุด" }
    ],
    grid: [
      { id: "weekly_cf", label: "CF / Week สูงสุด → ต่ำสุด" },
      { id: "realized_cf", label: "Realized CF ($) สูงสุด" },
      { id: "cf_dd", label: "CF / DD Ratio สูงสุด" },
      { id: "crash_safe", label: "Crash Stress DD ต่ำสุด" }
    ],
    xau: [
      { id: "sharpe", label: "Full Sharpe สูงสุด" },
      { id: "return", label: "Return % สูงสุด" },
      { id: "calmar", label: "Calmar / R² สูงสุด" },
      { id: "low_dd", label: "Max DD ต่ำสุด" }
    ],
    eth: [
      { id: "sharpe", label: "Full Sharpe สูงสุด" },
      { id: "return", label: "Return % สูงสุด" },
      { id: "calmar", label: "Calmar / R² สูงสุด" },
      { id: "low_dd", label: "Max DD ต่ำสุด" }
    ],
    nas: [
      { id: "sharpe", label: "Full Sharpe สูงสุด" },
      { id: "return", label: "Return % สูงสุด" },
      { id: "calmar", label: "Calmar / R² สูงสุด" },
      { id: "low_dd", label: "Max DD ต่ำสุด" }
    ]
  };

  var FAIL_LABELS = {
    LIQUIDATED: "พอร์ตแตก (Liquidated)",
    TRADES_LT_30: "จำนวนไม้น้อยกว่า 30",
    MAX_DD_EXCEEDS_50PCT: "Max DD เกิน 50%",
    MAX_DD_EXCEEDS_40PCT: "Max DD เกิน 40%",
    RETURN_NOT_PROFITABLE: "ผลตอบแทนติดลบ/ไม่กำไร",
    SHARPE_LE_0: "Sharpe ≤ 0",
    NON_POSITIVE_CASHFLOW: "Cashflow สุทธิ ≤ $0",
    ACTIVE_TRADING_BELOW_70PCT: "Active Trading < 70%"
  };

  var state = {
    overview: null,
    tracks: {},
    series: {},
    modelById: {},
    route: { view: "overview", track: "gsr", tab: "ranking", date: "", model: "" },
    compareIds: [],
    filters: {},
    drawerModelId: null,
    renderSeq: 0
  };

  function $(id) { return document.getElementById(id); }

  function esc(val) {
    return String(val == null ? "" : val)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function fmtNum(v, d) {
    if (v == null || !isFinite(Number(v))) return "—";
    return Number(v).toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });
  }

  function fmtPct(v, d, signed) {
    if (v == null || !isFinite(Number(v))) return "—";
    var n = Number(v);
    var p = signed && n > 0 ? "+" : "";
    return p + n.toFixed(d == null ? 1 : d) + "%";
  }

  function fmtUsd(v, d, signed) {
    if (v == null || !isFinite(Number(v))) return "—";
    var n = Number(v);
    var sign = n < 0 ? "-" : (signed && n > 0 ? "+" : "");
    return sign + "$" + Math.abs(n).toLocaleString("en-US", {
      minimumFractionDigits: d == null ? 0 : d,
      maximumFractionDigits: d == null ? 0 : d
    });
  }

  function showToast(msg) {
    var box = $("toastBox");
    if (!box) return;
    box.textContent = msg;
    box.classList.add("show");
    clearTimeout(showToast._t);
    showToast._t = setTimeout(function () { box.classList.remove("show"); }, 2400);
  }

  function getTrackFilter(track) {
    if (!state.filters[track]) {
      var defRank = track === "grid" ? "weekly_cf" : "sharpe";
      state.filters[track] = {
        rankMode: defRank,
        topN: 30,
        family: "ALL",
        tf: "ALL",
        search: "",
        maxDd: track === "grid" ? 40 : 50,
        minTrades: track === "grid" ? 0 : 30,
        minActive: track === "grid" ? 70 : 0,
        includeFailed: false,
        posMtmOnly: false,
        failReason: "ALL"
      };
    }
    return state.filters[track];
  }

  function saveCompareIds() {
    try { localStorage.setItem("wt_v2_compare_ids", JSON.stringify(state.compareIds)); } catch (_e) {}
  }

  function loadCompareIds() {
    try {
      var raw = localStorage.getItem("wt_v2_compare_ids");
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) state.compareIds = parsed.filter(Boolean).slice(0, MAX_COMPARE);
      }
    } catch (_e) {}
  }

  function toggleCompare(sid) {
    var idx = state.compareIds.indexOf(sid);
    if (idx >= 0) {
      state.compareIds.splice(idx, 1);
      showToast("นำ " + sid + " ออกจาก Compare Lab แล้ว");
    } else {
      if (state.compareIds.length >= MAX_COMPARE) {
        showToast("Compare Lab เลือกได้สูงสุด " + MAX_COMPARE + " โมเดลค่ะ");
        return false;
      }
      state.compareIds.push(sid);
      showToast("เพิ่ม " + sid + " เข้า Compare Lab (" + state.compareIds.length + "/" + MAX_COMPARE + ")");
    }
    saveCompareIds();
    renderNav();
    return true;
  }

  function fetchJson(url) {
    return fetch(url, { credentials: "same-origin" }).then(function (res) {
      if (!res.ok) throw new Error("HTTP " + res.status + " loading " + url);
      return res.json();
    });
  }

  function loadOverview() {
    if (state.overview) return Promise.resolve(state.overview);
    return fetchJson("./data/overview.json").then(function (data) {
      state.overview = data;
      return data;
    });
  }

  function loadTrack(track) {
    if (state.tracks[track]) return Promise.resolve(state.tracks[track]);
    return fetchJson("./data/tracks/" + encodeURIComponent(track) + ".json").then(function (data) {
      state.tracks[track] = data;
      (data.models || []).forEach(function (m) { state.modelById[m.id] = m; });
      return data;
    });
  }

  function loadSeries(sid) {
    if (state.series[sid]) return Promise.resolve(state.series[sid]);
    return fetchJson("./data/series/" + encodeURIComponent(sid) + ".json").then(function (data) {
      state.series[sid] = data;
      return data;
    });
  }

  function resolveSearchEntry(query) {
    if (!state.overview || !state.overview.search_index) return null;
    var raw = String(query || "").trim();
    if (!raw) return null;
    var q = raw.toUpperCase();
    var mLeg = raw.match(/^(alpha|beta)_(\d+)/i);
    var derivedAlias = mLeg ? ((mLeg[1].toLowerCase() === "beta" ? "B-" : "A-") + String(Number(mLeg[2])).padStart(3, "0")) : "";
    var mShort = q.match(/^([AB])-?(\d+)$/);
    if (!derivedAlias && mShort) derivedAlias = mShort[1] + "-" + String(Number(mShort[2])).padStart(3, "0");
    var rows = state.overview.search_index;
    for (var i = 0; i < rows.length; i++) {
      var r = rows[i];
      if (r[0].toUpperCase() === q || r[1].toUpperCase() === q || (derivedAlias && r[1].toUpperCase() === derivedAlias)) {
        return r;
      }
    }
    return null;
  }

  function findModelTrack(sid) {
    if (state.modelById[sid]) return state.modelById[sid].track;
    var hit = resolveSearchEntry(sid);
    return hit ? hit[2] : "";
  }

  function ensureModel(sid) {
    if (state.modelById[sid]) return Promise.resolve(state.modelById[sid]);
    return loadOverview().then(function () {
      var hit = resolveSearchEntry(sid);
      if (!hit) return null;
      return loadTrack(hit[2]).then(function () { return state.modelById[hit[0]] || null; });
    });
  }

  /* Hash Routing */
  function parseHash() {
    var raw = (location.hash || "").replace(/^#/, "");
    var params = {};
    if (raw) {
      raw.split("&").forEach(function (kv) {
        var idx = kv.indexOf("=");
        if (idx > 0) params[decodeURIComponent(kv.slice(0, idx))] = decodeURIComponent(kv.slice(idx + 1));
      });
    }
    if (params.ids) {
      var list = params.ids.split(",").map(function (s) { return s.trim().toUpperCase(); }).filter(Boolean);
      if (list.length) {
        state.compareIds = list.slice(0, MAX_COMPARE);
        saveCompareIds();
      }
    }
    if (params.model) {
      return { view: "model", track: params.track || "", tab: "ranking", date: "", model: params.model.trim() };
    }
    if (params.view === "compare") {
      return { view: "compare", track: state.route.track || "gsr", tab: "ranking", date: "", model: "" };
    }
    if (params.track && TRACK_COLORS[params.track.toLowerCase()]) {
      var tab = params.tab || "ranking";
      if (["ranking", "daily", "analytics", "failures"].indexOf(tab) < 0) tab = "ranking";
      return { view: "track", track: params.track.toLowerCase(), tab: tab, date: params.date || "", model: "" };
    }
    return { view: "overview", track: "gsr", tab: "ranking", date: "", model: "" };
  }

  function navigate(hashStr) {
    if (location.hash === hashStr) {
      handleRoute();
    } else {
      location.hash = hashStr;
    }
  }

  /* Navigation Shell */
  function renderNav() {
    var nav = $("navPills");
    if (!nav || !state.overview) return;
    var r = state.route;
    var html = [];
    html.push(
      '<button type="button" class="nav-pill' + (r.view === "overview" ? " active" : "") + '" data-nav="#view=overview">' +
      'Overview <span class="pill-cnt">' + fmtNum(state.overview.totals.models, 0) + "</span></button>"
    );
    var shortNav = { gsr: "GSR Pairs", grid: "ETH Grid", xau: "XAU", eth: "ETH", nas: "NASDAQ" };
    (state.overview.tracks || []).forEach(function (t) {
      var active = r.view === "track" && r.track === t.track;
      html.push(
        '<button type="button" class="nav-pill' + (active ? " active" : "") + '" data-nav="#track=' + esc(t.track) + '">' +
        '<span class="pill-dot" style="background:' + (TRACK_COLORS[t.track] || "#38bdf8") + '"></span>' +
        esc(shortNav[t.track] || t.title) + ' <span class="pill-cnt">' + fmtNum(t.passed, 0) + "</span></button>"
      );
    });
    html.push(
      '<button type="button" class="nav-pill' + (r.view === "compare" ? " active" : "") + '" data-nav="#view=compare">' +
      'Compare Lab <span class="pill-cnt">' + state.compareIds.length + "</span></button>"
    );
    nav.innerHTML = html.join("");

    var meta = $("brandMeta");
    if (meta && state.overview.totals) {
      meta.textContent = fmtNum(state.overview.totals.models, 0) + " Models · " +
        fmtNum(state.overview.totals.passed, 0) + " Pass · Latest " + (state.overview.totals.latest_date || "—");
    }
  }

  /* Global Search Autocomplete */
  function setupGlobalSearch() {
    var inp = $("globalSearch");
    var drop = $("globalSearchDrop");
    if (!inp || !drop) return;

    function updateDrop() {
      var q = inp.value.trim().toLowerCase();
      if (!q || !state.overview || !state.overview.search_index) {
        drop.classList.remove("open");
        drop.innerHTML = "";
        return;
      }
      var idx = state.overview.search_index;
      var mLeg = q.match(/^(alpha|beta)_(\d+)/);
      var derivedQ = mLeg ? ((mLeg[1] === "beta" ? "b-" : "a-") + String(Number(mLeg[2])).padStart(3, "0")) : "";
      var matches = [];
      for (var i = 0; i < idx.length; i++) {
        var row = idx[i];
        var hay = (row[0] + " " + row[1] + " " + row[2] + " " + row[3] + " " + row[4]).toLowerCase();
        if (hay.indexOf(q) >= 0 || (derivedQ && row[1].toLowerCase() === derivedQ)) {
          var exact = row[0].toLowerCase() === q || row[1].toLowerCase() === q || (derivedQ && row[1].toLowerCase() === derivedQ);
          matches.push({ row: row, score: (exact ? 1000 : 0) + (row[5] ? 100 : 0) + (Number(row[6]) || 0) });
        }
      }
      matches.sort(function (a, b) { return b.score - a.score; });
      matches = matches.slice(0, 14);
      if (!matches.length) {
        drop.innerHTML = '<div class="search-item"><div class="search-item-meta">ไม่พบโมเดลที่ตรงกับ "' + esc(inp.value.trim()) + '"</div></div>';
        drop.classList.add("open");
        return;
      }
      drop.innerHTML = matches.map(function (m) {
        var r = m.row;
        var mLbl = r[2] === "grid" ? (fmtUsd(r[6], 1) + "/wk") : ("SR " + fmtNum(r[6], 2));
        return (
          '<div class="search-item" data-open-sid="' + esc(r[0]) + '">' +
          '<div class="search-item-main">' +
          '<div class="search-item-id">' + esc(r[0]) + ' <span class="chip mono">' + esc(r[1]) + "</span></div>" +
          '<div class="search-item-meta">' + esc(r[2].toUpperCase()) + " · " + esc(r[3]) + " · " + esc(r[4]) + "</div>" +
          "</div>" +
          '<div style="display:flex;gap:5px;align-items:center;flex-shrink:0">' +
          '<span class="chip mono">' + esc(mLbl) + "</span>" +
          '<span class="chip ' + (r[5] ? "pass" : "fail") + '">' + (r[5] ? "PASS" : "FAIL") + "</span>" +
          "</div></div>"
        );
      }).join("");
      drop.classList.add("open");
    }

    inp.addEventListener("input", updateDrop);
    inp.addEventListener("focus", updateDrop);
    inp.addEventListener("keydown", function (ev) {
      if (ev.key === "Enter") {
        var first = drop.querySelector("[data-open-sid]");
        if (first) {
          ev.preventDefault();
          var sid = first.getAttribute("data-open-sid");
          drop.classList.remove("open");
          openDrawerTearsheet(sid);
        }
      } else if (ev.key === "Escape") {
        drop.classList.remove("open");
      }
    });
    document.addEventListener("click", function (ev) {
      if (!drop.contains(ev.target) && ev.target !== inp) drop.classList.remove("open");
    });
  }

  /* Inline Sparkline SVG */
  function sparkSvg(pts, good) {
    if (!pts || pts.length < 2) return '<span class="muted">—</span>';
    var mn = Infinity, mx = -Infinity;
    for (var i = 0; i < pts.length; i++) {
      if (pts[i] < mn) mn = pts[i];
      if (pts[i] > mx) mx = pts[i];
    }
    var span = mx - mn || 1;
    var w = 78, h = 24, pad = 2;
    var coords = [];
    for (var j = 0; j < pts.length; j++) {
      var x = pad + (j / (pts.length - 1)) * (w - pad * 2);
      var y = h - pad - ((pts[j] - mn) / span) * (h - pad * 2);
      coords.push(x.toFixed(1) + "," + y.toFixed(1));
    }
    var stroke = good ? "#22c55e" : "#f43f5e";
    return '<svg class="spark-svg" viewBox="0 0 78 24" aria-hidden="true">' +
      '<polyline fill="none" stroke="' + stroke + '" stroke-width="1.6" points="' + coords.join(" ") + '"/></svg>';
  }

  /* =====================================================================
     VIEW 1: OVERVIEW HUB
     ===================================================================== */
  function renderOverview() {
    var root = $("appRoot");
    var ov = state.overview;
    if (!ov) return;
    var tot = ov.totals;
    var passRate = tot.models ? (tot.passed / tot.models * 100) : 0;

    var cardsHtml = (ov.tracks || []).map(function (t) {
      var pct = t.total ? (t.passed / t.total * 100) : 0;
      var col = TRACK_COLORS[t.track] || "#38bdf8";
      var ld = t.leader;
      var leaderHtml = '<div class="muted" style="font-size:12px">ยังไม่มีโมเดลในสายนี้</div>';
      if (ld) {
        var kpis = [];
        if (t.track === "gsr") {
          kpis = [
            { l: "Sharpe", v: fmtNum(ld.sharpe, 2), cls: "pos" },
            { l: "Net PnL", v: ld.net_pnl_usd != null ? fmtUsd(ld.net_pnl_usd, 0, true) : fmtPct(ld.return_pct, 1, true), cls: "pos" },
            { l: "PnL / DD", v: ld.pnl_to_dd != null ? fmtNum(ld.pnl_to_dd, 2) + "x" : fmtPct(-Math.abs(ld.max_drawdown_pct), 1), cls: "warn" }
          ];
        } else if (t.track === "grid") {
          kpis = [
            { l: "CF / Week", v: fmtUsd(ld.avg_weekly_cf_usd, 1) + "/wk", cls: "pos" },
            { l: "Realized CF", v: fmtUsd(ld.cashflow_net_usd, 0), cls: "pos" },
            { l: "Max DD", v: "-" + fmtNum(ld.max_drawdown_pct, 1) + "%", cls: "warn" }
          ];
        } else {
          kpis = [
            { l: "Full Sharpe", v: fmtNum(ld.sharpe, 2), cls: "pos" },
            { l: "Return", v: fmtPct(ld.return_pct, 1, true), cls: "pos" },
            { l: "Max DD", v: "-" + fmtNum(ld.max_drawdown_pct, 1) + "%", cls: "warn" }
          ];
        }
        leaderHtml =
          '<div class="leader-box" data-open-sid="' + esc(ld.id) + '">' +
          '<div class="leader-top">' +
          '<div><span class="chip gold">#1 Leader</span> <span class="sid-main" style="margin-left:4px">' + esc(ld.id) + "</span></div>" +
          '<div style="display:flex;gap:4px">' +
          '<span class="chip mono">' + esc(ld.alias) + "</span>" +
          '<span class="chip mono">' + esc(ld.tf) + "</span>" +
          "</div></div>" +
          '<div class="leader-kpis">' +
          kpis.map(function (k) {
            return '<div class="lk-item"><div class="lk-lbl">' + esc(k.l) + '</div><div class="lk-val ' + k.cls + '">' + esc(k.v) + "</div></div>";
          }).join("") +
          "</div></div>";
      }

      var famHtml = (t.top_families || []).map(function (f) {
        return '<span class="chip mono">' + esc(f.code) + " " + f.passed + "/" + f.total + "</span>";
      }).join("");

      return (
        '<article class="track-card">' +
        '<div class="tc-head"><div>' +
        '<span class="tc-badge" style="background:' + col + '22;color:' + col + ';border:1px solid ' + col + '55">' + esc(t.prefix) + "</span>" +
        '<h3 class="tc-title">' + esc(t.title_th) + "</h3>" +
        '<div class="tc-sub">' + esc(t.subtitle) + "</div>" +
        "</div>" +
        '<div style="text-align:right;flex-shrink:0">' +
        '<div class="chip mono">' + t.family_count + " ตระกูล</div>" +
        '<div style="font-size:11px;color:var(--text-dim);margin-top:4px">' + esc(t.latest_date || "—") + "</div>" +
        "</div></div>" +
        '<div class="pass-bar-wrap">' +
        '<div class="pass-bar-meta">' +
        '<span class="pos">PASS ' + fmtNum(t.passed, 0) + " (" + pct.toFixed(1) + "%)</span>" +
        '<span class="neg">FAIL ' + fmtNum(t.failed, 0) + " / " + fmtNum(t.total, 0) + "</span>" +
        "</div>" +
        '<div class="pass-bar"><div class="pass-bar-fill" style="width:' + Math.min(100, pct).toFixed(1) + '%"></div></div>' +
        "</div>" +
        leaderHtml +
        '<div class="fam-chips">' + famHtml + "</div>" +
        '<div class="tc-actions">' +
        '<button type="button" class="btn primary" data-nav="#track=' + esc(t.track) + '">เปิด Ranking &amp; กราฟ</button>' +
        '<button type="button" class="btn" data-nav="#track=' + esc(t.track) + '&tab=daily">ดูรายวัน (' + t.dates_count + " วัน)</button>" +
        '<button type="button" class="btn danger" data-nav="#track=' + esc(t.track) + '&tab=failures">Failures (' + fmtNum(t.failed, 0) + ")</button>" +
        "</div></article>"
      );
    }).join("");

    var matrixRows = (ov.tracks || []).map(function (t) {
      var ld = t.leader || {};
      var bestVal = t.track === "grid"
        ? (fmtUsd(ld.avg_weekly_cf_usd, 1) + "/wk · CF " + fmtUsd(ld.cashflow_net_usd, 0))
        : (t.track === "gsr"
            ? ("SR " + fmtNum(ld.sharpe, 2) + " · " + (ld.net_pnl_usd != null ? fmtUsd(ld.net_pnl_usd, 0, true) : fmtPct(ld.return_pct, 1, true)))
            : ("SR " + fmtNum(ld.sharpe, 2) + " · " + fmtPct(ld.return_pct, 1, true)));
      return (
        "<tr>" +
        '<td><span class="sid-main" data-nav="#track=' + esc(t.track) + '">' + esc(t.prefix) + " · " + esc(t.title) + "</span></td>" +
        '<td class="num">' + fmtNum(t.total, 0) + "</td>" +
        '<td class="num pos">' + fmtNum(t.passed, 0) + "</td>" +
        '<td class="num neg">' + fmtNum(t.failed, 0) + "</td>" +
        '<td class="num">' + (t.total ? (t.passed / t.total * 100).toFixed(1) + "%" : "—") + "</td>" +
        '<td class="num">' + t.family_count + "</td>" +
        '<td>' + (ld.id ? ('<span class="sid-main" data-open-sid="' + esc(ld.id) + '">' + esc(ld.id) + '</span> <span class="chip mono">' + esc(ld.alias) + "</span>") : "—") + "</td>" +
        '<td class="num">' + esc(bestVal) + "</td>" +
        '<td class="num">' + esc(t.latest_date || "—") + "</td>" +
        "</tr>"
      );
    }).join("");

    root.innerHTML =
      '<div class="section-head">' +
      '<div><h1 class="section-title">Unified Research Platform v2 — Overview Hub</h1>' +
      '<p class="section-sub">รวมทุกสายกลยุทธ์ไว้ในหน้าเดียวด้วยรหัสมาตรฐาน <code>&lt;TRACK&gt;-&lt;FAM&gt;-&lt;SEQ&gt;</code> + Alias เดิมครบ 100% (เก็บทั้งตัวผ่านและตัวตกเกณฑ์เพื่อศึกษาข้อผิดพลาด)</p></div>' +
      '<div style="display:flex;gap:8px;flex-wrap:wrap">' +
      '<button type="button" class="btn primary" id="ovPresetChampions">เปรียบเทียบแชมป์ #1 ข้าม 5 สายใน Compare Lab</button>' +
      "</div></div>" +
      '<div class="kpi-strip">' +
      '<div class="kpi-card"><div class="kpi-lbl">โมเดลทั้งหมด (Lossless)</div><div class="kpi-val">' + fmtNum(tot.models, 0) + '</div><div class="kpi-note">มี Canonical ID + Alias ครบ 100%</div></div>' +
      '<div class="kpi-card"><div class="kpi-lbl">ผ่านเกณฑ์ (PASS)</div><div class="kpi-val pos">' + fmtNum(tot.passed, 0) + '</div><div class="kpi-note">Pass Rate ' + passRate.toFixed(1) + "%</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">ตกเกณฑ์ (Failures Audit)</div><div class="kpi-val neg">' + fmtNum(tot.failed, 0) + '</div><div class="kpi-note">Liquidated: ' + fmtNum(tot.liquidated, 0) + " โมเดล</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">Research Tracks</div><div class="kpi-val accent">' + tot.tracks + '</div><div class="kpi-note">GSR · GRID · XAU · ETH · NAS</div></div>' +
      '<div class="kpi-card"><div class="kpi-lbl">อัปเดตล่าสุด</div><div class="kpi-val" style="font-size:17px">' + esc(tot.latest_date || "—") + '</div><div class="kpi-note">Zero-CDN · Sharded Lazy JSON</div></div>' +
      "</div>" +
      '<section class="tracks-grid">' + cardsHtml + "</section>" +
      '<section class="panel"><div class="panel-head"><h2 class="panel-title">5-Track Performance Matrix</h2><span class="chip">คลิกชื่อ Track หรือรหัสโมเดลเพื่อเปิดดูทันที</span></div>' +
      '<div class="table-scroll"><table class="qtable"><thead><tr>' +
      "<th>Track</th><th class='num'>Total</th><th class='num'>Pass</th><th class='num'>Fail</th><th class='num'>Pass %</th><th class='num'>Families</th><th>#1 Leader (ID / Alias)</th><th class='num'>Best KPI</th><th class='num'>Latest Batch</th>" +
      "</tr></thead><tbody>" + matrixRows + "</tbody></table></div></section>";

    var btnChamp = $("ovPresetChampions");
    if (btnChamp) {
      btnChamp.addEventListener("click", function () {
        var ids = (ov.tracks || []).map(function (t) { return t.leader && t.leader.id; }).filter(Boolean);
        state.compareIds = ids.slice(0, MAX_COMPARE);
        saveCompareIds();
        navigate("#view=compare");
      });
    }
  }

  /* =====================================================================
     VIEW 2: TRACK EXPLORER & RANKING (4 SUB-TABS)
     ===================================================================== */
  function sortTrackModels(track, rows, mode) {
    var arr = rows.slice();
    arr.sort(function (a, b) {
      if (track === "grid") {
        if (mode === "realized_cf") return (b.cashflow_net_usd - a.cashflow_net_usd) || (a.max_drawdown_pct - b.max_drawdown_pct);
        if (mode === "cf_dd") return (b.cashflow_to_dd - a.cashflow_to_dd) || (b.avg_weekly_cf_usd - a.avg_weekly_cf_usd);
        if (mode === "crash_safe") {
          var ac = a.crash_dd_pct == null ? 999 : a.crash_dd_pct;
          var bc = b.crash_dd_pct == null ? 999 : b.crash_dd_pct;
          return (ac - bc) || (b.avg_weekly_cf_usd - a.avg_weekly_cf_usd);
        }
        return (b.avg_weekly_cf_usd - a.avg_weekly_cf_usd) || (b.cashflow_net_usd - a.cashflow_net_usd) || (a.max_drawdown_pct - b.max_drawdown_pct);
      }
      if (track === "gsr") {
        if (mode === "pnl_dd") return ((b.pnl_to_dd || -999) - (a.pnl_to_dd || -999)) || (b.sharpe - a.sharpe);
        if (mode === "net_pnl") return ((b.net_pnl_usd != null ? b.net_pnl_usd : b.return_pct) - (a.net_pnl_usd != null ? a.net_pnl_usd : a.return_pct));
        if (mode === "low_dd") return (a.max_drawdown_pct - b.max_drawdown_pct) || (b.sharpe - a.sharpe);
        return (b.sharpe - a.sharpe) || ((b.pnl_to_dd || 0) - (a.pnl_to_dd || 0)) || (a.max_drawdown_pct - b.max_drawdown_pct);
      }
      if (mode === "return") return (b.return_pct - a.return_pct) || (b.sharpe - a.sharpe);
      if (mode === "calmar") return (b.calmar - a.calmar) || (b.equity_r2 - a.equity_r2);
      if (mode === "low_dd") return (a.max_drawdown_pct - b.max_drawdown_pct) || (b.sharpe - a.sharpe);
      return (b.sharpe - a.sharpe) || (a.max_drawdown_pct - b.max_drawdown_pct);
    });
    return arr;
  }

  function renderModelTable(track, rows, opts) {
    opts = opts || {};
    var showReasons = !!opts.showReasons;
    if (!rows.length) {
      return '<div class="empty-state">ไม่พบโมเดลที่ตรงกับเงื่อนไขฟิลเตอร์ปัจจุบัน — ลองปรับ Max DD / ตระกูล หรือเปิด "รวมตัวตกเกณฑ์"</div>';
    }

    var headCols = "";
    if (track === "gsr") {
      headCols =
        "<th class='num'>Sharpe</th><th class='num'>Net PnL ($ / %)</th><th class='num'>Max DD ($ / %)</th>" +
        "<th class='num'>PnL/DD</th><th class='num'>Peak oz / Lev</th><th>Config (Split / Hedge / Size)</th>" +
        "<th class='num'>Trades / WR</th>";
    } else if (track === "grid") {
      headCols =
        "<th class='num'>CF / Week</th><th class='num'>Realized CF</th><th class='num'>Max DD %</th>" +
        "<th class='num'>CF/DD</th><th class='num'>Crash DD</th><th class='num'>MTM ($)</th><th class='num'>Active %</th>";
    } else {
      headCols =
        "<th class='num'>Full Sharpe</th><th class='num'>Return %</th><th class='num'>CAGR %</th>" +
        "<th class='num'>Max DD %</th><th class='num'>R² / Vol</th><th class='num'>Trades / WR</th><th class='num'>PF</th>";
    }

    var body = rows.map(function (m, idx) {
      var checked = state.compareIds.indexOf(m.id) >= 0 ? " checked" : "";
      var statusPill = m.gate_status === "PASS"
        ? '<span class="chip pass">PASS</span>'
        : '<span class="chip fail">FAIL</span>';
      var negMtmPill = (track === "grid" && m.gate_status === "PASS" && Number(m.mtm_pnl_usd) < 0)
        ? ' <span class="chip warn mono" title="Realized Cashflow เป็นบวกแต่ Unrealized Inventory ทำให้ MTM สุทธิติดลบ">NEG_MTM</span>'
        : "";
      var reasonsHtml = showReasons && m.disqualify_reasons && m.disqualify_reasons.length
        ? '<div class="sid-sub">' + m.disqualify_reasons.map(function (rs) {
            return '<span class="chip fail mono">' + esc(rs) + "</span>";
          }).join("") + "</div>"
        : "";

      var kpiCells = "";
      if (track === "gsr") {
        var pnlStr = m.net_pnl_usd != null
          ? (fmtUsd(m.net_pnl_usd, 0, true) + '<div class="muted" style="font-size:11px">' + fmtPct(m.return_pct, 1, true) + "</div>")
          : fmtPct(m.return_pct, 1, true);
        var ddStr = m.max_dd_usd != null
          ? ("-" + fmtUsd(Math.abs(m.max_dd_usd), 0) + '<div class="muted" style="font-size:11px">-' + fmtNum(m.max_drawdown_pct, 1) + "%</div>")
          : ("-" + fmtNum(m.max_drawdown_pct, 1) + "%");
        var ozStr = m.peak_oz_xau != null
          ? (fmtNum(m.peak_oz_xau, 2) + " / " + fmtNum(m.peak_oz_xag, 0) + '<div class="muted" style="font-size:11px">' +
             (m.peak_entry_leverage != null ? fmtNum(m.peak_entry_leverage, 2) + "x" : "1x") + "</div>")
          : "—";
        var cfgChips = [m.split_mode, m.hedge_mode, m.size_mode].filter(Boolean).map(function (c) {
          return '<span class="chip mono">' + esc(c) + "</span>";
        }).join(" ");
        kpiCells =
          '<td class="num ' + (m.sharpe > 0 ? "pos" : "neg") + '"><b>' + fmtNum(m.sharpe, 2) + "</b></td>" +
          '<td class="num ' + (m.return_pct >= 0 ? "pos" : "neg") + '">' + pnlStr + "</td>" +
          '<td class="num warn">' + ddStr + "</td>" +
          '<td class="num">' + (m.pnl_to_dd != null ? fmtNum(m.pnl_to_dd, 2) + "x" : "—") + "</td>" +
          '<td class="num">' + ozStr + "</td>" +
          '<td><div style="display:flex;flex-wrap:wrap;gap:3px;max-width:220px">' + (cfgChips || '<span class="muted">—</span>') + "</div></td>" +
          '<td class="num">' + fmtNum(m.trades, 0) + '<div class="muted" style="font-size:11px">' + fmtNum(m.win_rate_pct, 1) + "%</div></td>";
      } else if (track === "grid") {
        kpiCells =
          '<td class="num pos"><b>' + fmtUsd(m.avg_weekly_cf_usd, 1) + "/wk</b></td>" +
          '<td class="num pos">' + fmtUsd(m.cashflow_net_usd, 0) + '<div class="muted" style="font-size:11px">' + fmtPct(m.cashflow_pct, 1, true) + "</div></td>" +
          '<td class="num warn">-' + fmtNum(m.max_drawdown_pct, 1) + "%</td>" +
          '<td class="num">' + fmtNum(m.cashflow_to_dd, 2) + "x</td>" +
          '<td class="num">' + (m.crash_dd_pct != null ? ("-" + fmtNum(m.crash_dd_pct, 1) + "%") : "—") + "</td>" +
          '<td class="num ' + (m.mtm_pnl_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.mtm_pnl_usd, 0, true) + "</td>" +
          '<td class="num">' + fmtNum(m.active_trading_pct, 1) + "%</td>";
      } else {
        kpiCells =
          '<td class="num ' + (m.sharpe > 0 ? "pos" : "neg") + '"><b>' + fmtNum(m.sharpe, 2) + "</b></td>" +
          '<td class="num ' + (m.return_pct >= 0 ? "pos" : "neg") + '">' + fmtPct(m.return_pct, 1, true) + "</td>" +
          '<td class="num">' + fmtPct(m.cagr_pct, 1, true) + "</td>" +
          '<td class="num warn">-' + fmtNum(m.max_drawdown_pct, 1) + "%</td>" +
          '<td class="num">' + fmtNum(m.equity_r2, 2) + '<div class="muted" style="font-size:11px">Vol ' + fmtNum(m.ann_vol_pct, 1) + "%</div></td>" +
          '<td class="num">' + fmtNum(m.trades, 0) + '<div class="muted" style="font-size:11px">' + fmtNum(m.win_rate_pct, 1) + "%</div></td>" +
          '<td class="num">' + fmtNum(m.profit_factor, 2) + "</td>";
      }

      var goodSpark = track === "grid" ? (m.cashflow_net_usd > 0) : (m.return_pct > 0);
      return (
        "<tr>" +
        '<td><input type="checkbox" class="cmp-chk" data-cmp-sid="' + esc(m.id) + '" aria-label="Compare ' + esc(m.id) + '"' + checked + "></td>" +
        '<td class="num muted">' + (idx + 1) + "</td>" +
        '<td class="sid-cell">' +
        '<div class="sid-main" data-open-sid="' + esc(m.id) + '">' + esc(m.id) + " " + statusPill + negMtmPill + "</div>" +
        '<div class="sid-sub">' +
        '<span class="chip mono">' + esc(m.alias) + "</span>" +
        '<span class="chip">' + esc(m.family_label) + "</span>" +
        '<span class="chip mono">' + esc(m.tf) + "</span>" +
        (m.batch_date ? '<span class="muted" style="font-size:11px">' + esc(m.batch_date) + "</span>" : "") +
        "</div>" + reasonsHtml + "</td>" +
        kpiCells +
        "<td>" + sparkSvg(m.spark, goodSpark) + "</td>" +
        '<td><button type="button" class="btn sm" data-open-sid="' + esc(m.id) + '">Tearsheet</button></td>' +
        "</tr>"
      );
    }).join("");

    return (
      '<div class="panel"><div class="table-scroll"><table class="qtable"><thead><tr>' +
      '<th title="เลือกเข้า Compare Lab">Cmp</th><th class="num">#</th><th>Strategy ID &amp; Alias</th>' +
      headCols + "<th>Curve</th><th>Action</th></tr></thead><tbody>" + body + "</tbody></table></div></div>"
    );
  }

  function renderTrackExplorer(track, data) {
    var root = $("appRoot");
    var tab = state.route.tab || "ranking";
    var f = getTrackFilter(track);
    var col = TRACK_COLORS[track] || "#38bdf8";

    var headerHtml =
      '<div class="section-head">' +
      '<div><div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">' +
      '<span class="tc-badge" style="background:' + col + '22;color:' + col + ';border:1px solid ' + col + '55">' + esc(data.prefix) + "</span>" +
      '<h1 class="section-title">' + esc(data.title_th) + "</h1>" +
      '</div><p class="section-sub">' + esc(data.subtitle) + "</p></div>" +
      '<div style="display:flex;gap:8px;flex-wrap:wrap">' +
      '<span class="chip pass">PASS ' + fmtNum(data.passed, 0) + "</span>" +
      '<span class="chip fail">FAIL ' + fmtNum(data.failed, 0) + "</span>" +
      (track === "grid" && data.neg_mtm_passed > 0
        ? ('<span class="chip warn" title="โมเดล PASS ที่ Realized CF บวกแต่ MTM สุทธิติดลบ">NEG_MTM ' + fmtNum(data.neg_mtm_passed, 0) + "</span>")
        : "") +
      (track !== "grid" && data.dsr_hurdle_ann != null
        ? ('<span class="chip violet mono" title="Per-Track Robust Multiple-Testing Hurdle (Annualized Sharpe)">DSR H0 ' + fmtNum(data.dsr_hurdle_ann, 2) + "</span>")
        : "") +
      '<span class="chip mono">' + data.families.length + " ตระกูล</span>" +
      '<span class="chip mono">' + data.dates.length + " วัน</span>" +
      "</div></div>" +
      '<div class="subtabs">' +
      '<button type="button" class="subtab' + (tab === "ranking" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=ranking">Top Ranking (' + fmtNum(data.passed, 0) + ")</button>" +
      '<button type="button" class="subtab' + (tab === "daily" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=daily">Daily Batches (' + data.dates.length + " วัน)</button>" +
      '<button type="button" class="subtab' + (tab === "analytics" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=analytics">Analytics Panels</button>' +
      '<button type="button" class="subtab' + (tab === "failures" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=failures">Failures / Audit (' + fmtNum(data.failed, 0) + ")</button>" +
      "</div>";

    var bodyHtml = "";
    if (tab === "ranking") {
      bodyHtml = buildRankingTabHtml(track, data, f);
    } else if (tab === "daily") {
      bodyHtml = buildDailyTabHtml(track, data);
    } else if (tab === "analytics") {
      bodyHtml = buildAnalyticsTabHtml(track, data);
    } else {
      bodyHtml = buildFailuresTabHtml(track, data, f);
    }

    root.innerHTML = headerHtml + '<div id="trackTabBody">' + bodyHtml + "</div>";
    bindTrackTabEvents(track, data, tab);
  }

  function filterRankingRows(track, data, f) {
    var q = (f.search || "").trim().toLowerCase();
    var filtered = (data.models || []).filter(function (m) {
      if (!f.includeFailed && m.gate_status !== "PASS") return false;
      if (f.family !== "ALL" && m.family_code !== f.family) return false;
      if (f.tf !== "ALL" && m.tf !== f.tf) return false;
      if (m.max_drawdown_pct > f.maxDd) return false;
      if (track === "grid") {
        if (m.active_trading_pct < f.minActive) return false;
        if (f.posMtmOnly && Number(m.mtm_pnl_usd) <= 0) return false;
      } else {
        if (m.trades < f.minTrades) return false;
      }
      if (q) {
        var hay = (m.id + " " + m.alias + " " + m.legacy_id + " " + m.family + " " + m.family_label + " " + m.tf + " " + (m.hedge_mode || "") + " " + (m.split_mode || "")).toLowerCase();
        if (hay.indexOf(q) < 0) return false;
      }
      return true;
    });
    var sorted = sortTrackModels(track, filtered, f.rankMode);
    var totalMatched = sorted.length;
    var slice = f.topN === "all" ? sorted.slice(0, 250) : sorted.slice(0, Number(f.topN) || 30);
    return { rows: slice, totalMatched: totalMatched };
  }

  function buildRankingTabHtml(track, data, f) {
    var modes = TRACK_RANK_MODES[track] || TRACK_RANK_MODES.xau;
    var res = filterRankingRows(track, data, f);
    var famOpts = ['<option value="ALL">ทุกตระกูล (' + data.families.length + ")</option>"].concat(
      (data.families || []).map(function (fm) {
        return '<option value="' + esc(fm.code) + '"' + (f.family === fm.code ? " selected" : "") + ">" +
          esc(fm.code + " · " + fm.label + " (" + fm.passed + "/" + fm.total + ")") + "</option>";
      })
    ).join("");
    var tfOpts = ['<option value="ALL">ทุก TF</option>'].concat(
      (data.timeframes || []).map(function (tf) {
        return '<option value="' + esc(tf) + '"' + (f.tf === tf ? " selected" : "") + ">" + esc(tf) + "</option>";
      })
    ).join("");

    var topBtns = [9, 15, 30, 50, "all"].map(function (n) {
      var lbl = n === "all" ? "All" : ("Top " + n);
      var act = String(f.topN) === String(n) ? " active" : "";
      return '<button type="button" class="seg-pill' + act + '" data-topn="' + n + '">' + lbl + "</button>";
    }).join("");

    var gateCtrl = track === "grid"
      ? ('<div class="ctrl-group"><span class="ctrl-lbl">Active ≥ <b id="lblMinGate">' + f.minActive + '%</b></span>' +
         '<input id="fMinGate" class="ctrl-range" type="range" min="0" max="100" step="5" value="' + f.minActive + '"></div>')
      : ('<div class="ctrl-group"><span class="ctrl-lbl">Trades ≥ <b id="lblMinGate">' + f.minTrades + '</b></span>' +
         '<input id="fMinGate" class="ctrl-range" type="range" min="0" max="200" step="10" value="' + f.minTrades + '"></div>');

    return (
      '<div class="controls-bar">' +
      '<div class="ctrl-group"><span class="ctrl-lbl">จัดอันดับ:</span><select id="fRankMode" class="ctrl-select">' +
      modes.map(function (m) {
        return '<option value="' + esc(m.id) + '"' + (f.rankMode === m.id ? " selected" : "") + ">" + esc(m.label) + "</option>";
      }).join("") + "</select></div>" +
      '<div class="ctrl-group"><span class="ctrl-lbl">แสดง:</span><div class="seg-pills">' + topBtns + "</div></div>" +
      '<div class="ctrl-group"><select id="fFamily" class="ctrl-select" aria-label="Filter Family">' + famOpts + "</select></div>" +
      '<div class="ctrl-group"><select id="fTf" class="ctrl-select" aria-label="Filter TF">' + tfOpts + "</select></div>" +
      '<div class="ctrl-group"><span class="ctrl-lbl">Max DD ≤ <b id="lblMaxDd">' + f.maxDd + '%</b></span>' +
      '<input id="fMaxDd" class="ctrl-range" type="range" min="5" max="100" step="5" value="' + f.maxDd + '"></div>' +
      gateCtrl +
      '<div class="ctrl-group"><input id="fSearch" class="ctrl-input" style="width:165px" type="search" value="' + esc(f.search) + '" placeholder="กรอง ID/Alias/Mode..."></div>' +
      (track === "grid"
        ? ('<label class="ctrl-group" style="cursor:pointer"><input id="fPosMtm" type="checkbox"' + (f.posMtmOnly ? " checked" : "") + '> <span class="ctrl-lbl">เฉพาะ MTM &gt; $0</span></label>')
        : "") +
      '<label class="ctrl-group" style="cursor:pointer"><input id="fIncFail" type="checkbox"' + (f.includeFailed ? " checked" : "") + '> <span class="ctrl-lbl">รวมตัวตกเกณฑ์</span></label>' +
      '<span class="chip mono" style="margin-left:auto">แสดง ' + res.rows.length + " / " + fmtNum(res.totalMatched, 0) + " ตัว</span>" +
      "</div>" +
      renderModelTable(track, res.rows, { showReasons: f.includeFailed })
    );
  }

  function buildDailyTabHtml(track, data) {
    var dates = data.dates || [];
    if (!dates.length) return '<div class="empty-state">ยังไม่มีข้อมูล Daily Batch ในสายนี้</div>';
    var selDate = (state.route.date && dates.indexOf(state.route.date) >= 0) ? state.route.date : dates[0];
    state.route.date = selDate;
    var dIdx = dates.indexOf(selDate);
    var dayRows = sortTrackModels(
      track,
      (data.models || []).filter(function (m) { return m.batch_date === selDate; }),
      track === "grid" ? "weekly_cf" : "sharpe"
    );
    var pCnt = dayRows.filter(function (m) { return m.gate_status === "PASS"; }).length;
    var fCnt = dayRows.length - pCnt;
    var best = dayRows[0];

    var dateOpts = dates.map(function (d) {
      var cnt = (data.models || []).filter(function (m) { return m.batch_date === d; }).length;
      return '<option value="' + esc(d) + '"' + (d === selDate ? " selected" : "") + ">" + esc(d) + " (" + cnt + " โมเดล)</option>";
    }).join("");

    return (
      '<div class="controls-bar">' +
      '<div class="ctrl-group"><span class="ctrl-lbl">เลือกวันที่ Daily Batch:</span>' +
      '<button type="button" class="btn sm" id="dayPrev"' + (dIdx >= dates.length - 1 ? " disabled" : "") + ">&larr; วันก่อนหน้า</button>" +
      '<select id="daySelect" class="ctrl-select">' + dateOpts + "</select>" +
      '<button type="button" class="btn sm" id="dayNext"' + (dIdx <= 0 ? " disabled" : "") + ">วันถัดไป &rarr;</button>" +
      "</div>" +
      '<span class="chip">ไม่ต้องเปิดไฟล์ HTML แยกรายวัน — โหลดจาก Sharded JSON เดียวทันที</span>' +
      "</div>" +
      '<div class="kpi-strip">' +
      '<div class="kpi-card"><div class="kpi-lbl">Batch Date</div><div class="kpi-val" style="font-size:18px">' + esc(selDate) + "</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">โมเดลรอบวันนี้</div><div class="kpi-val">' + fmtNum(dayRows.length, 0) + "</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">PASS / FAIL</div><div class="kpi-val"><span class="pos">' + pCnt + '</span> / <span class="neg">' + fCnt + "</span></div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">Best of Day</div><div class="kpi-val" style="font-size:15px">' +
      (best ? ('<span class="sid-main" data-open-sid="' + esc(best.id) + '">' + esc(best.id) + "</span>") : "—") +
      '</div><div class="kpi-note">' + (best ? esc(best.alias + " · " + best.family_label) : "") + "</div></div>" +
      "</div>" +
      renderModelTable(track, dayRows, { showReasons: true })
    );
  }

  function buildAnalyticsTabHtml(track, data) {
    var topPassed = sortTrackModels(
      track,
      (data.models || []).filter(function (m) { return m.gate_status === "PASS"; }),
      track === "grid" ? "weekly_cf" : "sharpe"
    ).slice(0, 9);

    return (
      '<div class="charts-2col">' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Top-9 Equity Curve Overlay (Normalized %)</h3><span class="chip mono" id="anTopStatus">กำลังโหลดซีรีส์...</span></div>' +
      '<div class="chart-canvas-wrap"><canvas id="cvAnEquity"></canvas></div>' +
      '<div class="chart-legend" id="legAnEquity"></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Risk vs Return Scatter (Max DD % vs ' + (track === "grid" ? "CF/Week $" : "Sharpe") + ')</h3><span class="chip">PASS เขียว · FAIL แดง</span></div>' +
      '<div class="chart-canvas-wrap"><canvas id="cvAnScatter"></canvas></div>' +
      '<div class="chart-legend"><span>แสดง ' + fmtNum((data.models || []).length, 0) + " โมเดล (รวมตัวตกเกณฑ์เพื่อดูโซนความเสี่ยง)</span></div></div>" +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Strategy Family Breakdown (PASS vs FAIL)</h3><span class="chip mono">' + data.families.length + ' ตระกูล</span></div>' +
      '<div class="chart-canvas-wrap tall"><canvas id="cvAnFam"></canvas></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Timeframe Performance &amp; Pass Count</h3><span class="chip mono">' + data.timeframes.length + ' TFs</span></div>' +
      '<div class="chart-canvas-wrap tall"><canvas id="cvAnTf"></canvas></div></div>' +
      "</div>" +
      '<div class="panel"><div class="panel-head"><h3 class="panel-title">Top-9 Champions in ' + esc(data.title) + '</h3>' +
      '<button type="button" class="btn sm primary" id="btnCompareTop9">ส่ง Top-9 เข้า Compare Lab</button></div>' +
      '<div class="panel-body" style="padding:0">' + renderModelTable(track, topPassed, { showReasons: false }) + "</div></div>"
    );
  }

  function buildFailuresTabHtml(track, data, f) {
    var failed = (data.models || []).filter(function (m) { return m.gate_status !== "PASS"; });
    var reasonsMap = data.fail_reason_counts || {};
    var reasonKeys = Object.keys(reasonsMap);
    var maxReason = reasonKeys.reduce(function (mx, k) { return Math.max(mx, reasonsMap[k] || 0); }, 1);

    var reasonBars = reasonKeys.map(function (k) {
      var cnt = reasonsMap[k] || 0;
      var pct = Math.min(100, cnt / maxReason * 100);
      var act = f.failReason === k ? ' style="outline:1px solid var(--accent);border-radius:6px;padding:3px 6px"' : "";
      return (
        '<div class="fail-row" data-fail-reason="' + esc(k) + '"' + act + ">" +
        '<div class="fail-code" title="' + esc(FAIL_LABELS[k] || k) + '">' + esc(k) + "</div>" +
        '<div class="fail-track"><div class="fail-fill" style="width:' + pct.toFixed(1) + '%"></div></div>' +
        '<div class="fail-cnt">' + fmtNum(cnt, 0) + "</div></div>"
      );
    }).join("") || '<div class="muted">ไม่มีโมเดลตกเกณฑ์ในสายนี้</div>';

    var filteredFail = failed.filter(function (m) {
      if (f.failReason !== "ALL" && (m.disqualify_reasons || []).indexOf(f.failReason) < 0) return false;
      if (f.family !== "ALL" && m.family_code !== f.family) return false;
      if (f.tf !== "ALL" && m.tf !== f.tf) return false;
      if (f.search) {
        var q = f.search.trim().toLowerCase();
        var hay = (m.id + " " + m.alias + " " + m.legacy_id + " " + m.family + " " + (m.disqualify_reasons || []).join(" ")).toLowerCase();
        if (hay.indexOf(q) < 0) return false;
      }
      return true;
    });
    filteredFail.sort(function (a, b) {
      return (b.liquidated ? 1 : 0) - (a.liquidated ? 1 : 0) || (b.max_drawdown_pct - a.max_drawdown_pct);
    });
    var shown = filteredFail.slice(0, 60);

    var worstFams = (data.families || []).slice().sort(function (a, b) { return b.failed - a.failed; }).slice(0, 8);
    var worstFamRows = worstFams.map(function (fm) {
      var fr = fm.total ? (fm.failed / fm.total * 100) : 0;
      return (
        "<tr><td><b>" + esc(fm.code) + "</b> · " + esc(fm.label) + "</td>" +
        '<td class="num neg">' + fmtNum(fm.failed, 0) + "</td>" +
        '<td class="num pos">' + fmtNum(fm.passed, 0) + "</td>" +
        '<td class="num">' + fr.toFixed(1) + "%</td></tr>"
      );
    }).join("");

    var famOpts = ['<option value="ALL">ทุกตระกูล</option>'].concat(
      (data.families || []).map(function (fm) {
        return '<option value="' + esc(fm.code) + '"' + (f.family === fm.code ? " selected" : "") + ">" +
          esc(fm.code + " · " + fm.label + " (Fail " + fm.failed + ")") + "</option>";
      })
    ).join("");
    var reasonOpts = ['<option value="ALL">ทุกสาเหตุการตกเกณฑ์</option>'].concat(
      reasonKeys.map(function (k) {
        return '<option value="' + esc(k) + '"' + (f.failReason === k ? " selected" : "") + ">" +
          esc((FAIL_LABELS[k] || k) + " (" + reasonsMap[k] + ")") + "</option>";
      })
    ).join("");

    return (
      '<div class="kpi-strip">' +
      '<div class="kpi-card"><div class="kpi-lbl">โมเดลตกเกณฑ์ทั้งหมด</div><div class="kpi-val neg">' + fmtNum(failed.length, 0) + '</div><div class="kpi-note">จาก ' + fmtNum(data.total, 0) + " ตัวในสาย " + esc(data.prefix) + "</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">พอร์ตแตก (Liquidated)</div><div class="kpi-val neg">' + fmtNum(data.liquidated, 0) + '</div><div class="kpi-note">ตรวจสอบจุดแตกใน Tearsheet ได้ทุกตัว</div></div>' +
      '<div class="kpi-card"><div class="kpi-lbl">สาเหตุหลักอันดับ 1</div><div class="kpi-val warn" style="font-size:15px">' + esc(reasonKeys[0] || "—") + '</div><div class="kpi-note">' + (reasonKeys[0] ? fmtNum(reasonsMap[reasonKeys[0]], 0) + " โมเดล" : "ไม่มี") + "</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">อัตราตกเกณฑ์</div><div class="kpi-val">' + (data.total ? (failed.length / data.total * 100).toFixed(1) + "%" : "0%") + '</div><div class="kpi-note">No Survivorship Bias</div></div>' +
      "</div>" +
      '<div class="charts-2col">' +
      '<div class="panel" style="margin-bottom:0"><div class="panel-head"><h3 class="panel-title">Failure Reason Breakdown (คลิกเพื่อกรอง)</h3><button type="button" class="btn sm" id="btnResetFailReason">ล้างฟิลเตอร์</button></div><div class="panel-body"><div class="fail-bars">' + reasonBars + "</div></div></div>" +
      '<div class="panel" style="margin-bottom:0"><div class="panel-head"><h3 class="panel-title">ตระกูลที่ตกเกณฑ์มากที่สุด (Top 8)</h3></div><div class="table-scroll"><table class="qtable"><thead><tr><th>Family</th><th class="num">Fail</th><th class="num">Pass</th><th class="num">Fail %</th></tr></thead><tbody>' + worstFamRows + "</tbody></table></div></div>" +
      "</div>" +
      '<div class="controls-bar" style="margin-top:14px">' +
      '<div class="ctrl-group"><span class="ctrl-lbl">สาเหตุ:</span><select id="failReasonSel" class="ctrl-select">' + reasonOpts + "</select></div>" +
      '<div class="ctrl-group"><span class="ctrl-lbl">ตระกูล:</span><select id="failFamSel" class="ctrl-select">' + famOpts + "</select></div>" +
      '<div class="ctrl-group"><input id="failSearch" class="ctrl-input" style="width:180px" type="search" value="' + esc(f.search) + '" placeholder="ค้นหา ID/Alias/Reason..."></div>' +
      '<span class="chip mono" style="margin-left:auto">แสดง ' + shown.length + " / " + fmtNum(filteredFail.length, 0) + " ตัว (เรียงตาม DD สูงสุด)</span>" +
      "</div>" +
      renderModelTable(track, shown, { showReasons: true })
    );
  }

  function bindTrackTabEvents(track, data, tab) {
    var f = getTrackFilter(track);
    if (tab === "ranking") {
      var bindSel = function (id, key, isNum) {
        var el = $(id);
        if (!el) return;
        el.addEventListener("change", function () {
          f[key] = isNum ? Number(el.value) : el.value;
          renderTrackExplorer(track, data);
        });
      };
      bindSel("fRankMode", "rankMode", false);
      bindSel("fFamily", "family", false);
      bindSel("fTf", "tf", false);

      var ddEl = $("fMaxDd");
      if (ddEl) ddEl.addEventListener("input", function () {
        f.maxDd = Number(ddEl.value);
        if ($("lblMaxDd")) $("lblMaxDd").textContent = f.maxDd + "%";
        renderTrackExplorer(track, data);
      });
      var minEl = $("fMinGate");
      if (minEl) minEl.addEventListener("input", function () {
        if (track === "grid") f.minActive = Number(minEl.value);
        else f.minTrades = Number(minEl.value);
        renderTrackExplorer(track, data);
      });
      var incEl = $("fIncFail");
      if (incEl) incEl.addEventListener("change", function () {
        f.includeFailed = !!incEl.checked;
        renderTrackExplorer(track, data);
      });
      var posMtmEl = $("fPosMtm");
      if (posMtmEl) posMtmEl.addEventListener("change", function () {
        f.posMtmOnly = !!posMtmEl.checked;
        renderTrackExplorer(track, data);
      });
      var sEl = $("fSearch");
      if (sEl) sEl.addEventListener("input", function () {
        f.search = sEl.value;
        var pos = sEl.selectionStart;
        renderTrackExplorer(track, data);
        var s2 = $("fSearch");
        if (s2) { s2.focus(); try { s2.setSelectionRange(pos, pos); } catch (_e) {} }
      });
      document.querySelectorAll("[data-topn]").forEach(function (btn) {
        btn.addEventListener("click", function () {
          var v = btn.getAttribute("data-topn");
          f.topN = v === "all" ? "all" : Number(v);
          renderTrackExplorer(track, data);
        });
      });
    } else if (tab === "daily") {
      var dSel = $("daySelect");
      var dates = data.dates || [];
      if (dSel) dSel.addEventListener("change", function () {
        navigate("#track=" + track + "&tab=daily&date=" + encodeURIComponent(dSel.value));
      });
      var prev = $("dayPrev");
      if (prev) prev.addEventListener("click", function () {
        var idx = dates.indexOf(state.route.date);
        if (idx >= 0 && idx < dates.length - 1) navigate("#track=" + track + "&tab=daily&date=" + dates[idx + 1]);
      });
      var next = $("dayNext");
      if (next) next.addEventListener("click", function () {
        var idx = dates.indexOf(state.route.date);
        if (idx > 0) navigate("#track=" + track + "&tab=daily&date=" + dates[idx - 1]);
      });
    } else if (tab === "analytics") {
      drawAnalyticsCharts(track, data);
      var btnT9 = $("btnCompareTop9");
      if (btnT9) {
        btnT9.addEventListener("click", function () {
          var top9 = sortTrackModels(
            track,
            (data.models || []).filter(function (m) { return m.gate_status === "PASS"; }),
            track === "grid" ? "weekly_cf" : "sharpe"
          ).slice(0, 9).map(function (m) { return m.id; });
          state.compareIds = top9;
          saveCompareIds();
          navigate("#view=compare");
        });
      }
    } else if (tab === "failures") {
      var rSel = $("failReasonSel");
      if (rSel) rSel.addEventListener("change", function () { f.failReason = rSel.value; renderTrackExplorer(track, data); });
      var fmSel = $("failFamSel");
      if (fmSel) fmSel.addEventListener("change", function () { f.family = fmSel.value; renderTrackExplorer(track, data); });
      var fsEl = $("failSearch");
      if (fsEl) fsEl.addEventListener("input", function () {
        f.search = fsEl.value;
        var pos = fsEl.selectionStart;
        renderTrackExplorer(track, data);
        var s2 = $("failSearch");
        if (s2) { s2.focus(); try { s2.setSelectionRange(pos, pos); } catch (_e) {} }
      });
      var rst = $("btnResetFailReason");
      if (rst) rst.addEventListener("click", function () { f.failReason = "ALL"; f.family = "ALL"; f.search = ""; renderTrackExplorer(track, data); });
      document.querySelectorAll("[data-fail-reason]").forEach(function (row) {
        row.addEventListener("click", function () {
          var code = row.getAttribute("data-fail-reason");
          f.failReason = f.failReason === code ? "ALL" : code;
          renderTrackExplorer(track, data);
        });
      });
    }
  }

  /* =====================================================================
     SERIES CONVERSION & CANVAS CHART ENGINE (HiDPI, ZERO-CDN)
     ===================================================================== */
  function themeColors() {
    var light = document.documentElement.classList.contains("light");
    return {
      text: light ? "#334155" : "#9fb2cc",
      grid: light ? "rgba(15,23,42,0.09)" : "rgba(142,161,190,0.13)",
      zero: light ? "rgba(15,23,42,0.28)" : "rgba(237,243,252,0.28)",
      bg: light ? "#ffffff" : "#111a2b",
      pos: light ? "#15803d" : "#22c55e",
      neg: light ? "#be123c" : "#f43f5e",
      accent: light ? "#0284c7" : "#38bdf8",
      gold: light ? "#b45309" : "#f5b942"
    };
  }

  function prepCanvas(canvas) {
    if (!canvas) return null;
    var rect = canvas.getBoundingClientRect();
    var w = Math.max(260, Math.floor(rect.width || 520));
    var h = Math.max(160, Math.floor(rect.height || 260));
    var dpr = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = Math.floor(w * dpr);
    canvas.height = Math.floor(h * dpr);
    var ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    return { ctx: ctx, w: w, h: h };
  }

  function addDaysIso(startIso, offset) {
    var parts = String(startIso || "2024-01-01").slice(0, 10).split("-");
    var dt = new Date(Date.UTC(Number(parts[0]) || 2024, (Number(parts[1]) || 1) - 1, Number(parts[2]) || 1));
    dt.setUTCDate(dt.getUTCDate() + offset);
    return dt.toISOString().slice(0, 10);
  }

  function unpackSeries(seriesDoc, model) {
    if (!seriesDoc) return null;
    if (seriesDoc.source === "alpha" || seriesDoc.strategy_bp) {
      var bps = seriesDoc.strategy_bp || [];
      var ubps = seriesDoc.underlying_bp || [];
      var start = seriesDoc.start_date || "2024-01-01";
      var dates = [];
      var eqPct = [];
      var benchPct = [];
      var ddPct = [];
      var dailyRet = [];
      var eq = 1.0, peak = 1.0, beq = 1.0;
      for (var i = 0; i < bps.length; i++) {
        var r = Number(bps[i]) / 1e4;
        dailyRet.push(r);
        eq *= Math.max(1e-6, 1.0 + r);
        if (eq > peak) peak = eq;
        dates.push(addDaysIso(start, i));
        eqPct.push((eq - 1.0) * 100.0);
        ddPct.push(((eq / peak) - 1.0) * 100.0);
        if (ubps.length > i) {
          beq *= Math.max(1e-6, 1.0 + Number(ubps[i]) / 1e4);
          benchPct.push((beq - 1.0) * 100.0);
        }
      }
      return {
        dates: dates,
        eqPct: eqPct,
        benchPct: benchPct,
        ddPct: ddPct,
        dailyRet: dailyRet,
        cfPct: null,
        weekly: null,
        weeks: null,
        inventory: null
      };
    }
    var bDates = seriesDoc.dates || [];
    var eqArr = (seriesDoc.equity || []).map(Number);
    var ddArr = (seriesDoc.dd || []).map(function (v) { return -Math.abs(Number(v)); });
    var ethArr = (seriesDoc.eth_return || []).map(Number);
    var initCap = (model && Number(model.initial_capital) > 0) ? Number(model.initial_capital) : 10000.0;
    var cfArr = (seriesDoc.cf || []).map(function (v) { return (Number(v) / initCap) * 100.0; });
    var dRet = (seriesDoc.daily_returns || []).map(Number);
    if (!dRet.length && eqArr.length > 1) {
      dRet = [0];
      for (var k = 1; k < eqArr.length; k++) {
        var prevV = 100 + eqArr[k - 1];
        dRet.push(prevV > 1 ? (eqArr[k] - eqArr[k - 1]) / prevV : 0);
      }
    }
    return {
      dates: bDates,
      eqPct: eqArr,
      benchPct: ethArr,
      ddPct: ddArr,
      dailyRet: dRet,
      cfPct: cfArr,
      weekly: (seriesDoc.weekly || []).map(Number),
      weeks: seriesDoc.weeks || [],
      inventory: (seriesDoc.inventory || []).map(Number)
    };
  }

  function drawMultiLineChart(canvas, seriesList, xLabels, opts) {
    opts = opts || {};
    var p = prepCanvas(canvas);
    if (!p) return;
    var ctx = p.ctx, w = p.w, h = p.h;
    var tc = themeColors();
    var pad = { l: 54, r: 22, t: 14, b: 26 };
    var pw = w - pad.l - pad.r;
    var ph = h - pad.t - pad.b;

    var mn = Infinity, mx = -Infinity, maxLen = 0;
    seriesList.forEach(function (s) {
      var vals = s.values || [];
      if (vals.length > maxLen) maxLen = vals.length;
      for (var i = 0; i < vals.length; i++) {
        if (vals[i] != null && isFinite(vals[i])) {
          if (vals[i] < mn) mn = vals[i];
          if (vals[i] > mx) mx = vals[i];
        }
      }
    });
    if (!isFinite(mn) || maxLen < 2) {
      ctx.fillStyle = tc.text;
      ctx.font = "12px sans-serif";
      ctx.fillText("ไม่มีข้อมูลกราฟ", pad.l, pad.t + 24);
      return;
    }
    if (opts.includeZero) { mn = Math.min(mn, 0); mx = Math.max(mx, 0); }
    var span = mx - mn;
    if (span < 1e-6) { mn -= 1; mx += 1; span = 2; }
    else { mn -= span * 0.06; mx += span * 0.06; span = mx - mn; }

    var toY = function (v) { return pad.t + ph - ((v - mn) / span) * ph; };
    var toX = function (i, len) { return pad.l + (i / Math.max(1, len - 1)) * pw; };

    // Y Grid
    ctx.strokeStyle = tc.grid;
    ctx.lineWidth = 1;
    ctx.fillStyle = tc.text;
    ctx.font = "11px monospace";
    ctx.textAlign = "right";
    for (var g = 0; g <= 4; g++) {
      var yv = mn + (g / 4) * span;
      var yy = toY(yv);
      ctx.beginPath(); ctx.moveTo(pad.l, yy); ctx.lineTo(w - pad.r, yy); ctx.stroke();
      var lbl = opts.yPrefix ? (opts.yPrefix + fmtNum(yv, 0)) : (yv.toFixed(1) + (opts.ySuffix || "%"));
      ctx.fillText(lbl, pad.l - 6, yy + 3.5);
    }

    // Zero reference line
    if (mn <= 0 && mx >= 0) {
      var zy = toY(0);
      ctx.strokeStyle = tc.zero;
      ctx.setLineDash([4, 4]);
      ctx.beginPath(); ctx.moveTo(pad.l, zy); ctx.lineTo(w - pad.r, zy); ctx.stroke();
      ctx.setLineDash([]);
    }

    // X Labels
    if (xLabels && xLabels.length >= 2) {
      ctx.fillStyle = tc.text;
      var ticks = Math.min(w < 440 ? 3 : 5, xLabels.length);
      for (var t = 0; t < ticks; t++) {
        var idx = Math.round((t / Math.max(1, ticks - 1)) * (xLabels.length - 1));
        var xx = toX(idx, xLabels.length);
        ctx.textAlign = t === 0 ? "left" : (t === ticks - 1 ? "right" : "center");
        ctx.fillText(String(xLabels[idx] || "").slice(0, 10), xx, h - 7);
      }
    }

    // Lines & optional fill
    seriesList.forEach(function (s) {
      var vals = s.values || [];
      if (vals.length < 2) return;
      ctx.save();
      ctx.strokeStyle = s.color || tc.accent;
      ctx.lineWidth = s.width || 1.9;
      if (s.dash) ctx.setLineDash(s.dash);
      ctx.beginPath();
      var started = false;
      for (var i = 0; i < vals.length; i++) {
        if (vals[i] == null || !isFinite(vals[i])) continue;
        var x = toX(i, vals.length);
        var y = toY(vals[i]);
        if (!started) { ctx.moveTo(x, y); started = true; }
        else ctx.lineTo(x, y);
      }
      ctx.stroke();
      if (s.fill && started) {
        ctx.lineTo(toX(vals.length - 1, vals.length), toY(0));
        ctx.lineTo(toX(0, vals.length), toY(0));
        ctx.closePath();
        ctx.fillStyle = s.fill;
        ctx.fill();
      }
      ctx.restore();
    });
  }

  function drawBarChart(canvas, labels, seriesA, seriesB, opts) {
    opts = opts || {};
    var p = prepCanvas(canvas);
    if (!p) return;
    var ctx = p.ctx, w = p.w, h = p.h;
    var tc = themeColors();
    var pad = { l: opts.horizontal ? 72 : 44, r: opts.horizontal ? 56 : 18, t: 12, b: 26 };
    var pw = w - pad.l - pad.r;
    var ph = h - pad.t - pad.b;

    if (!labels.length) return;
    if (opts.horizontal) {
      var maxV = 1;
      for (var i = 0; i < labels.length; i++) {
        var tot = (seriesA[i] || 0) + (seriesB ? (seriesB[i] || 0) : 0);
        if (tot > maxV) maxV = tot;
      }
      var rowH = ph / labels.length;
      var barH = Math.max(6, Math.min(18, rowH * 0.68));
      ctx.font = "11px monospace";
      for (var j = 0; j < labels.length; j++) {
        var y = pad.t + j * rowH + (rowH - barH) / 2;
        var aW = ((seriesA[j] || 0) / maxV) * pw;
        var bW = seriesB ? ((seriesB[j] || 0) / maxV) * pw : 0;
        ctx.fillStyle = tc.text;
        ctx.textAlign = "right";
        ctx.fillText(String(labels[j]).slice(0, 13), pad.l - 8, y + barH * 0.78);
        ctx.fillStyle = tc.pos;
        ctx.fillRect(pad.l, y, aW, barH);
        if (bW > 0) {
          ctx.fillStyle = "rgba(244,63,94,0.55)";
          ctx.fillRect(pad.l + aW, y, bW, barH);
        }
        ctx.fillStyle = tc.text;
        ctx.textAlign = "left";
        ctx.fillText(String(seriesA[j] || 0) + (seriesB ? "/" + ((seriesA[j] || 0) + (seriesB[j] || 0)) : ""), pad.l + aW + bW + 5, y + barH * 0.78);
      }
      return;
    }

    // Vertical bars (supports positive & negative)
    var mn = 0, mx = 0;
    for (var k = 0; k < seriesA.length; k++) {
      if (seriesA[k] < mn) mn = seriesA[k];
      if (seriesA[k] > mx) mx = seriesA[k];
    }
    var span = mx - mn || 1;
    var zy = pad.t + ph - ((0 - mn) / span) * ph;
    ctx.strokeStyle = tc.zero;
    ctx.beginPath(); ctx.moveTo(pad.l, zy); ctx.lineTo(w - pad.r, zy); ctx.stroke();

    var colW = pw / labels.length;
    var bw = Math.max(2, colW * 0.72);
    for (var m = 0; m < labels.length; m++) {
      var v = seriesA[m] || 0;
      var x = pad.l + m * colW + (colW - bw) / 2;
      var yv = pad.t + ph - ((v - mn) / span) * ph;
      ctx.fillStyle = v >= 0 ? tc.pos : tc.neg;
      ctx.fillRect(x, Math.min(zy, yv), bw, Math.max(1, Math.abs(yv - zy)));
    }
    ctx.fillStyle = tc.text;
    ctx.font = "10.5px monospace";
    ctx.textAlign = "center";
    var step = Math.max(1, Math.ceil(labels.length / 8));
    for (var q = 0; q < labels.length; q += step) {
      ctx.fillText(String(labels[q]).slice(0, 7), pad.l + q * colW + colW / 2, h - 8);
    }
  }

  function drawScatterChart(canvas, models, track) {
    var p = prepCanvas(canvas);
    if (!p) return;
    var ctx = p.ctx, w = p.w, h = p.h;
    var tc = themeColors();
    var pad = { l: 50, r: 16, t: 14, b: 28 };
    var pw = w - pad.l - pad.r;
    var ph = h - pad.t - pad.b;

    var pts = models.map(function (m) {
      return {
        x: Math.min(100, Math.max(0, Number(m.max_drawdown_pct) || 0)),
        y: track === "grid" ? (Number(m.avg_weekly_cf_usd) || 0) : Math.max(-3, Math.min(6, Number(m.sharpe) || 0)),
        pass: m.gate_status === "PASS"
      };
    });
    if (!pts.length) return;
    var xMax = Math.max(20, pts.reduce(function (a, b) { return Math.max(a, b.x); }, 0));
    var yMin = pts.reduce(function (a, b) { return Math.min(a, b.y); }, 0);
    var yMax = pts.reduce(function (a, b) { return Math.max(a, b.y); }, 1);
    var ySpan = (yMax - yMin) || 1;

    ctx.strokeStyle = tc.grid;
    ctx.fillStyle = tc.text;
    ctx.font = "10.5px monospace";
    for (var g = 0; g <= 4; g++) {
      var yv = yMin + (g / 4) * ySpan;
      var yy = pad.t + ph - ((yv - yMin) / ySpan) * ph;
      ctx.beginPath(); ctx.moveTo(pad.l, yy); ctx.lineTo(w - pad.r, yy); ctx.stroke();
      ctx.textAlign = "right";
      ctx.fillText(track === "grid" ? ("$" + yv.toFixed(0)) : yv.toFixed(1), pad.l - 6, yy + 3);
    }
    ctx.textAlign = "center";
    for (var xg = 0; xg <= 4; xg++) {
      var xv = (xg / 4) * xMax;
      var xx = pad.l + (xv / xMax) * pw;
      ctx.fillText(xv.toFixed(0) + "%", xx, h - 8);
    }

    // Draw FAIL first, PASS on top
    pts.forEach(function (pt) {
      if (pt.pass) return;
      ctx.fillStyle = "rgba(244,63,94,0.35)";
      ctx.beginPath();
      ctx.arc(pad.l + (pt.x / xMax) * pw, pad.t + ph - ((pt.y - yMin) / ySpan) * ph, 2.5, 0, Math.PI * 2);
      ctx.fill();
    });
    pts.forEach(function (pt) {
      if (!pt.pass) return;
      ctx.fillStyle = "rgba(34,197,94,0.82)";
      ctx.beginPath();
      ctx.arc(pad.l + (pt.x / xMax) * pw, pad.t + ph - ((pt.y - yMin) / ySpan) * ph, 3.2, 0, Math.PI * 2);
      ctx.fill();
    });
  }

  function drawAnalyticsCharts(track, data) {
    // 1. Scatter
    drawScatterChart($("cvAnScatter"), data.models || [], track);

    // 2. Family Horizontal Bars (top 14 families)
    var fams = (data.families || []).slice(0, 14);
    drawBarChart(
      $("cvAnFam"),
      fams.map(function (x) { return x.code; }),
      fams.map(function (x) { return x.passed; }),
      fams.map(function (x) { return x.failed; }),
      { horizontal: true }
    );

    // 3. Timeframe Breakdown
    var tfMap = {};
    (data.models || []).forEach(function (m) {
      var k = m.tf || "—";
      if (!tfMap[k]) tfMap[k] = { pass: 0, fail: 0 };
      if (m.gate_status === "PASS") tfMap[k].pass++;
      else tfMap[k].fail++;
    });
    var tfKeys = Object.keys(tfMap).sort();
    drawBarChart(
      $("cvAnTf"),
      tfKeys,
      tfKeys.map(function (k) { return tfMap[k].pass; }),
      tfKeys.map(function (k) { return tfMap[k].fail; }),
      { horizontal: true }
    );

    // 4. Top-9 Lazy Equity Overlay
    var top9 = sortTrackModels(
      track,
      (data.models || []).filter(function (m) { return m.gate_status === "PASS" && m.has_series; }),
      track === "grid" ? "weekly_cf" : "sharpe"
    ).slice(0, 9);
    var stEl = $("anTopStatus");
    if (!top9.length) {
      if (stEl) stEl.textContent = "ไม่มีซีรีส์";
      return;
    }
    Promise.all(top9.map(function (m) { return loadSeries(m.id).then(function (s) { return { m: m, u: unpackSeries(s, m) }; }).catch(function () { return null; }); }))
      .then(function (items) {
        var valid = items.filter(function (x) { return x && x.u && x.u.eqPct.length > 1; });
        if (stEl) stEl.textContent = valid.length + " โมเดล (Lazy Loaded)";
        var longest = valid.reduce(function (best, cur) { return cur.u.dates.length > best.length ? cur.u.dates : best; }, []);
        var lines = valid.map(function (it, i) {
          return { label: it.m.id, values: it.u.eqPct, color: PALETTE[i % PALETTE.length], width: i === 0 ? 2.4 : 1.6 };
        });
        drawMultiLineChart($("cvAnEquity"), lines, longest, { includeZero: true, ySuffix: "%" });
        var leg = $("legAnEquity");
        if (leg) {
          leg.innerHTML = valid.map(function (it, i) {
            return '<span class="leg-item" style="cursor:pointer" data-open-sid="' + esc(it.m.id) + '">' +
              '<span class="leg-sw" style="background:' + PALETTE[i % PALETTE.length] + '"></span>' +
              esc(it.m.id) + "</span>";
          }).join("");
        }
      });
  }

  /* =====================================================================
     VIEW 3: DEEP-DIVE TEARSHEET (SLIDE-OVER DRAWER & FULL-SCREEN)
     ===================================================================== */
  function buildTearsheetHtml(m, isFullPage) {
    var inCmp = state.compareIds.indexOf(m.id) >= 0;
    var statusChip = m.gate_status === "PASS"
      ? '<span class="chip pass">PASS</span>'
      : '<span class="chip fail">FAIL</span>';
    if (m.track === "grid" && m.gate_status === "PASS" && Number(m.mtm_pnl_usd) < 0) {
      statusChip += ' <span class="chip warn mono">NEG_MTM</span>';
    }
    var failChips = (m.disqualify_reasons || []).map(function (rs) {
      return '<span class="chip fail mono">' + esc(FAIL_LABELS[rs] || rs) + "</span>";
    }).join(" ");

    var col1 = [], col2 = [], col3 = [];
    if (m.track === "gsr") {
      col1 = [
        ["Net PnL ($)", m.net_pnl_usd != null ? fmtUsd(m.net_pnl_usd, 2, true) : "—"],
        ["Total Return", fmtPct(m.return_pct, 2, true)],
        ["Max DD ($)", m.max_dd_usd != null ? "-" + fmtUsd(Math.abs(m.max_dd_usd), 2) : "—"],
        ["Max DD (%)", "-" + fmtNum(m.max_drawdown_pct, 2) + "%"],
        ["PnL / Max DD", m.pnl_to_dd != null ? fmtNum(m.pnl_to_dd, 2) + "x" : "—"],
        ["Sharpe / Track DSR", fmtNum(m.sharpe, 3) + (m.dsr_pct != null ? (" · DSR " + fmtNum(m.dsr_pct, 1) + "%") : "")]
      ];
      col2 = [
        ["Trades", fmtNum(m.trades, 0)],
        ["Win Rate", fmtNum(m.win_rate_pct, 1) + "%"],
        ["Profit Factor", fmtNum(m.profit_factor, 2)],
        ["Ann Volatility", fmtNum(m.ann_vol_pct, 2) + "%"],
        ["Equity R²", fmtNum(m.equity_r2, 3)],
        ["Exposure", fmtNum(m.exposure_pct, 1) + "%"]
      ];
      col3 = [
        ["Collateral Mode", m.full_cash_1x ? ("1x Full-Cash " + fmtUsd(m.initial_capital, 0)) : fmtUsd(m.initial_capital, 0)],
        ["Peak oz (XAU / XAG)", (m.peak_oz_xau != null ? fmtNum(m.peak_oz_xau, 2) : "—") + " / " + (m.peak_oz_xag != null ? fmtNum(m.peak_oz_xag, 1) : "—")],
        ["Peak Notional / Lev", (m.peak_notional_usd != null ? fmtUsd(m.peak_notional_usd, 0) : "—") + " (" + (m.peak_entry_leverage != null ? fmtNum(m.peak_entry_leverage, 2) + "x" : "—") + ")"],
        ["Split / Hedge / Size", [m.split_mode, m.hedge_mode, m.size_mode].filter(Boolean).join(" · ") || "—"],
        ["Total Spread / Swap", (m.total_spread_usd != null ? "-" + fmtUsd(Math.abs(m.total_spread_usd), 0) : "—") + " / " + (m.total_swap_usd != null ? fmtUsd(m.total_swap_usd, 0, true) : "—")],
        ["Window", (m.window_start || "—") + " → " + (m.window_end || "—")]
      ];
    } else if (m.track === "grid") {
      col1 = [
        ["CF / Week", fmtUsd(m.avg_weekly_cf_usd, 2) + "/wk"],
        ["Realized CF ($)", fmtUsd(m.cashflow_net_usd, 2)],
        ["Realized CF (%)", fmtPct(m.cashflow_pct, 2, true)],
        ["MTM Net PnL ($)", fmtUsd(m.mtm_pnl_usd, 2, true)],
        ["Max DD (%)", "-" + fmtNum(m.max_drawdown_pct, 2) + "%"],
        ["CF / DD Ratio", fmtNum(m.cashflow_to_dd, 2) + "x"]
      ];
      col2 = [
        ["Active Trading %", fmtNum(m.active_trading_pct, 1) + "%"],
        ["Crash Stress DD", m.crash_dd_pct != null ? "-" + fmtNum(m.crash_dd_pct, 2) + "%" : "—"],
        ["Closed Trades", fmtNum(m.trades, 0)],
        ["Win Rate", fmtNum(m.win_rate_pct, 1) + "%"],
        ["Sharpe / R²", fmtNum(m.sharpe, 2) + " / " + fmtNum(m.equity_r2, 3)],
        ["Beta / Corr ETH", fmtNum(m.beta, 2) + " / " + fmtNum(m.corr, 2)]
      ];
      col3 = [
        ["Spacing Spec", m.spacing_spec || "—"],
        ["TP Mode", m.tp_mode_label || "—"],
        ["Size Spec", m.size_spec || "—"],
        ["Max Open ETH", fmtNum(m.max_open_qty, 3) + " ETH"],
        ["Fees / Funding", "-" + fmtUsd(Math.abs(m.total_fees_paid), 0) + " / " + fmtUsd(m.total_funding_pnl, 0, true)],
        ["Window", (m.window_start || "—") + " → " + (m.window_end || "—")]
      ];
    } else {
      col1 = [
        ["Full Sharpe / DSR", fmtNum(m.sharpe, 3) + (m.dsr_pct != null ? (" · DSR " + fmtNum(m.dsr_pct, 1) + "%") : "")],
        ["Total Return", fmtPct(m.return_pct, 2, true)],
        ["CAGR", fmtPct(m.cagr_pct, 2, true)],
        ["Max Drawdown", "-" + fmtNum(m.max_drawdown_pct, 2) + "%"],
        ["Sortino / Calmar", fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2)],
        ["Buy & Hold", fmtPct(m.buy_hold_pct, 1, true)]
      ];
      col2 = [
        ["Trades", fmtNum(m.trades, 0)],
        ["Win Rate", fmtNum(m.win_rate_pct, 1) + "%"],
        ["Profit Factor", fmtNum(m.profit_factor, 2)],
        ["Avg Trade", fmtPct(m.avg_trade_pct, 3, true)],
        ["Avg Hold Bars", fmtNum(m.avg_hold_bars, 1)],
        ["Exposure", fmtNum(m.exposure_pct, 1) + "%"]
      ];
      col3 = [
        ["Ann Volatility", fmtNum(m.ann_vol_pct, 2) + "%"],
        ["Ulcer Index", fmtNum(m.ulcer_index_pct, 2) + "%"],
        ["Equity R²", fmtNum(m.equity_r2, 3)],
        ["Beta / Corr", fmtNum(m.beta, 2) + " / " + fmtNum(m.corr, 2)],
        ["Direction", m.dir || "—"],
        ["Window", (m.window_start || "—") + " → " + (m.window_end || "—")]
      ];
    }

    var mkBox = function (title, pairs) {
      return '<div class="mbox"><h4>' + esc(title) + "</h4>" +
        pairs.map(function (kv) {
          return '<div class="mrow"><span class="mk">' + esc(kv[0]) + '</span><span class="mv">' + esc(kv[1]) + "</span></div>";
        }).join("") + "</div>";
    };

    var pfx = isFullPage ? "tsFull" : "tsDrw";
    var navButtons = isFullPage
      ? '<button type="button" class="btn sm" data-nav="#track=' + esc(m.track) + '">&larr; กลับสาย ' + esc(m.track.toUpperCase()) + "</button>"
      : '<button type="button" class="btn sm" id="' + pfx + 'FullBtn">เปิดเต็มจอ</button><button type="button" class="btn sm" id="' + pfx + 'CloseBtn">ปิด ✕</button>';

    return (
      '<div class="' + (isFullPage ? "section-head" : "drawer-head") + '">' +
      '<div style="min-width:0">' +
      '<div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap">' +
      '<span style="font-family:var(--font-mono);font-size:20px;font-weight:800">' + esc(m.id) + "</span>" +
      statusChip +
      '<span class="chip accent mono">Alias: ' + esc(m.alias) + "</span>" +
      '<span class="chip">' + esc(m.family_label) + "</span>" +
      '<span class="chip mono">' + esc(m.tf) + "</span>" +
      "</div>" +
      '<div style="font-size:12px;color:var(--text-muted);margin-top:4px;overflow-wrap:anywhere">' +
      esc(m.title) + " · <code>" + esc(m.legacy_id) + "</code>" +
      "</div>" +
      (failChips ? '<div style="display:flex;flex-wrap:wrap;gap:5px;margin-top:6px">' + failChips + "</div>" : "") +
      "</div>" +
      '<div style="display:flex;gap:6px;flex-wrap:wrap;flex-shrink:0">' +
      '<button type="button" class="btn sm ' + (inCmp ? "active" : "primary") + '" id="' + pfx + 'CmpBtn">' + (inCmp ? "อยู่ใน Compare แล้ว ✓" : "+ Compare") + "</button>" +
      '<button type="button" class="btn sm" id="' + pfx + 'CopyCli">Copy CLI</button>' +
      navButtons + "</div></div>" +

      '<div class="charts-2col" style="margin-top:10px">' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Equity Curve vs Benchmark</h3><span class="chip mono" id="' + pfx + 'SerTag">กำลังโหลด ~4 KB...</span></div>' +
      '<div class="chart-canvas-wrap"><canvas id="' + pfx + 'Eq"></canvas></div>' +
      '<div class="chart-legend" id="' + pfx + 'EqLeg"></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Underwater Drawdown (%)</h3><span class="chip warn">Max -' + fmtNum(m.max_drawdown_pct, 2) + '%</span></div>' +
      '<div class="chart-canvas-wrap"><canvas id="' + pfx + 'Dd"></canvas></div></div>' +
      "</div>" +

      '<div class="chart-box" style="margin-bottom:14px"><div class="chart-head"><h3 class="chart-title">' +
      (m.track === "grid" ? "Weekly Realized Cashflow ($/Week)" : "Periodic / Monthly Return Distribution (%)") +
      '</h3></div><div class="chart-canvas-wrap short"><canvas id="' + pfx + 'Sub"></canvas></div></div>' +

      '<div class="metrics-3col">' +
      mkBox("Return & Risk", col1) +
      mkBox("Stability & Trades", col2) +
      mkBox("Execution & Capital", col3) +
      "</div>" +

      '<div class="blueprint-grid">' +
      '<div class="bp-card"><div class="bp-lbl">เงื่อนไขเข้า (Entry Rule)</div><div class="bp-txt" id="' + pfx + 'BpEntry">กำลังโหลด...</div></div>' +
      '<div class="bp-card"><div class="bp-lbl">เงื่อนไขออก / Risk (Exit Rule)</div><div class="bp-txt" id="' + pfx + 'BpExit">กำลังโหลด...</div></div>' +
      '<div class="bp-card"><div class="bp-lbl">ขนาดไม้ &amp; การคุมเงิน (Sizing)</div><div class="bp-txt" id="' + pfx + 'BpSize">กำลังโหลด...</div></div>' +
      '<div class="bp-card"><div class="bp-lbl">สูตรสัญญาณ &amp; สมมติฐาน (Signal Formula)</div><div class="bp-txt" id="' + pfx + 'BpSig">กำลังโหลด...</div></div>' +
      "</div>" +

      '<details class="panel"><summary class="panel-head" style="cursor:pointer"><span class="panel-title">Raw Spec JSON &amp; CLI Command</span><span class="chip mono">' + esc(m.alias) + "</span></summary>" +
      '<div class="panel-body"><div style="font-size:12px;margin-bottom:6px">CLI: <code>' + esc(m.reuse_cmd) + "</code></div>" +
      '<pre class="code-box" id="' + pfx + 'SpecPre">กำลังโหลด Spec JSON...</pre></div></details>'
    );
  }

  function hydrateTearsheet(m, isFullPage) {
    var pfx = isFullPage ? "tsFull" : "tsDrw";
    var cmpBtn = $(pfx + "CmpBtn");
    if (cmpBtn) {
      cmpBtn.addEventListener("click", function () {
        toggleCompare(m.id);
        var nowIn = state.compareIds.indexOf(m.id) >= 0;
        cmpBtn.textContent = nowIn ? "อยู่ใน Compare แล้ว ✓" : "+ Compare";
        cmpBtn.classList.toggle("active", nowIn);
        cmpBtn.classList.toggle("primary", !nowIn);
      });
    }
    var cliBtn = $(pfx + "CopyCli");
    if (cliBtn) {
      cliBtn.addEventListener("click", function () {
        if (navigator.clipboard) navigator.clipboard.writeText(m.reuse_cmd).catch(function () {});
        showToast("คัดลอกคำสั่ง CLI แล้ว: " + m.reuse_cmd);
      });
    }
    var fullBtn = $(pfx + "FullBtn");
    if (fullBtn) fullBtn.addEventListener("click", function () { closeDrawer(); navigate("#model=" + encodeURIComponent(m.id)); });
    var closeBtn = $(pfx + "CloseBtn");
    if (closeBtn) closeBtn.addEventListener("click", closeDrawer);

    if (!m.has_series) {
      if ($(pfx + "SerTag")) $(pfx + "SerTag").textContent = "ไม่มีไฟล์ซีรีส์";
      if ($(pfx + "SpecPre")) $(pfx + "SpecPre").textContent = JSON.stringify({ id: m.id, alias: m.alias, legacy_id: m.legacy_id }, null, 2);
      return;
    }

    loadSeries(m.id).then(function (sdoc) {
      var u = unpackSeries(sdoc, m);
      if ($(pfx + "SerTag")) $(pfx + "SerTag").textContent = u.dates.length + " วัน (Lazy Loaded)";
      if ($(pfx + "SpecPre")) $(pfx + "SpecPre").textContent = JSON.stringify(sdoc.spec || {}, null, 2);
      if ($(pfx + "BpEntry")) $(pfx + "BpEntry").textContent = sdoc.entry_rule || m.entry_rule || "—";
      if ($(pfx + "BpExit")) $(pfx + "BpExit").textContent = sdoc.exit_rule || m.exit_rule || "—";
      if ($(pfx + "BpSize")) $(pfx + "BpSize").textContent = sdoc.size_rule || m.size_rule || "—";
      if ($(pfx + "BpSig")) {
        $(pfx + "BpSig").innerHTML = esc(sdoc.signal_formula || m.signal_formula || "—") +
          (sdoc.hypothesis ? ("<br><span class='muted'>สมมติฐาน: " + esc(sdoc.hypothesis) + "</span>") : "");
      }

      var tc = themeColors();
      var eqLines = [{ label: m.id, values: u.eqPct, color: tc.accent, width: 2.2 }];
      if (m.track === "grid" && u.cfPct && u.cfPct.length) {
        eqLines.push({ label: "Realized CF %", values: u.cfPct, color: tc.pos, width: 1.8 });
      }
      if (u.benchPct && u.benchPct.length) {
        eqLines.push({ label: "Benchmark", values: u.benchPct, color: tc.text, width: 1.3, dash: [4, 4] });
      }
      drawMultiLineChart($(pfx + "Eq"), eqLines, u.dates, { includeZero: true, ySuffix: "%" });
      var legEl = $(pfx + "EqLeg");
      if (legEl) {
        legEl.innerHTML = eqLines.map(function (ln) {
          return '<span class="leg-item"><span class="leg-sw" style="background:' + ln.color + '"></span>' + esc(ln.label) + "</span>";
        }).join("");
      }

      drawMultiLineChart(
        $(pfx + "Dd"),
        [{ label: "Drawdown %", values: u.ddPct, color: tc.neg, fill: "rgba(244,63,94,0.18)", width: 1.8 }],
        u.dates,
        { includeZero: true, ySuffix: "%" }
      );

      // Sub chart: Weekly CF for Grid OR Monthly Return bars for Alpha/GSR
      if (m.track === "grid" && u.weekly && u.weekly.length) {
        drawBarChart($(pfx + "Sub"), u.weeks || u.weekly.map(function (_, i) { return "W" + (i + 1); }), u.weekly, null, {});
      } else {
        var mBuckets = {};
        for (var i = 0; i < u.dates.length; i++) {
          var ym = String(u.dates[i]).slice(0, 7);
          if (!mBuckets[ym]) mBuckets[ym] = 1.0;
          mBuckets[ym] *= (1.0 + (u.dailyRet[i] || 0));
        }
        var ymKeys = Object.keys(mBuckets).sort();
        drawBarChart($(pfx + "Sub"), ymKeys, ymKeys.map(function (k) { return (mBuckets[k] - 1.0) * 100.0; }), null, {});
      }
    }).catch(function (err) {
      if ($(pfx + "SerTag")) $(pfx + "SerTag").textContent = "โหลดซีรีส์ไม่สำเร็จ";
      if ($(pfx + "SpecPre")) $(pfx + "SpecPre").textContent = String(err);
    });
  }

  function openDrawerTearsheet(sid) {
    var bd = $("drawerBackdrop");
    var panel = $("drawerPanel");
    if (!bd || !panel) return;
    bd.classList.add("open");
    bd.setAttribute("aria-hidden", "false");
    panel.innerHTML = '<div class="empty-state">กำลังโหลดข้อมูล ' + esc(sid) + "...</div>";
    ensureModel(sid).then(function (m) {
      if (!m) {
        panel.innerHTML = '<div class="empty-state">ไม่พบโมเดล ' + esc(sid) + '</div><div style="text-align:center;margin-top:12px"><button type="button" class="btn" id="tsDrwCloseBtn">ปิด</button></div>';
        if ($("tsDrwCloseBtn")) $("tsDrwCloseBtn").addEventListener("click", closeDrawer);
        return;
      }
      state.drawerModelId = m.id;
      panel.innerHTML = buildTearsheetHtml(m, false);
      hydrateTearsheet(m, false);
    });
  }

  function closeDrawer() {
    var bd = $("drawerBackdrop");
    if (!bd) return;
    bd.classList.remove("open");
    bd.setAttribute("aria-hidden", "true");
    state.drawerModelId = null;
  }

  function renderFullModelView(sid) {
    var root = $("appRoot");
    root.innerHTML = '<div class="empty-state">กำลังโหลด Tearsheet ของ ' + esc(sid) + "...</div>";
    ensureModel(sid).then(function (m) {
      if (!m) {
        root.innerHTML = '<div class="empty-state">ไม่พบโมเดลรหัส "' + esc(sid) + '" — ลองค้นหาด้วย Canonical ID หรือ Alias ในช่องค้นหาด้านบนค่ะ</div>';
        return;
      }
      root.innerHTML = buildTearsheetHtml(m, true);
      hydrateTearsheet(m, true);
    });
  }

  /* =====================================================================
     VIEW 4: CROSS-TRACK COMPARE & PORTFOLIO LAB (UP TO 30 MODELS)
     ===================================================================== */
  function pearsonCorr(a, b) {
    var n = Math.min(a.length, b.length);
    if (n < 5) return 0;
    var ma = 0, mb = 0;
    for (var i = 0; i < n; i++) { ma += a[i]; mb += b[i]; }
    ma /= n; mb /= n;
    var num = 0, da = 0, db = 0;
    for (var j = 0; j < n; j++) {
      var xa = a[j] - ma, xb = b[j] - mb;
      num += xa * xb; da += xa * xa; db += xb * xb;
    }
    var den = Math.sqrt(da * db);
    return den > 1e-12 ? (num / den) : 0;
  }

  function renderCompareLab() {
    var root = $("appRoot");
    var ids = state.compareIds.slice(0, MAX_COMPARE);

    var header =
      '<div class="section-head">' +
      '<div><h1 class="section-title">Cross-Track Compare &amp; Portfolio Lab</h1>' +
      '<p class="section-sub">เปรียบเทียบได้สูงสุด 30 โมเดล <b>ข้าม Track / ข้าม Timeframe</b> พร้อมกราฟซ้อน Normalized, Equal-Weight Portfolio และตาราง Pairwise Correlation Matrix</p></div>' +
      '<div style="display:flex;gap:6px;flex-wrap:wrap">' +
      '<button type="button" class="btn sm" id="cmpPresetGsr">Top 5 GSR</button>' +
      '<button type="button" class="btn sm" id="cmpPresetGrid">Top 5 ETH Grid</button>' +
      '<button type="button" class="btn sm primary" id="cmpPresetCross">#1 ข้าม 5 สาย</button>' +
      '<button type="button" class="btn sm danger" id="cmpClear">ล้างทั้งหมด</button>' +
      "</div></div>" +
      '<div class="controls-bar">' +
      '<div class="ctrl-group" style="flex:1 1 260px"><span class="ctrl-lbl">เพิ่มโมเดลเข้า Compare:</span>' +
      '<input id="cmpAddInput" class="ctrl-input" style="flex:1;min-width:180px" placeholder="พิมพ์ ID หรือ Alias เช่น GSR-OU-036, A-11503, B-529 แล้วกด Enter">' +
      '<button type="button" class="btn sm primary" id="cmpAddBtn">+ เพิ่ม</button></div>' +
      '<div style="display:flex;flex-wrap:wrap;gap:5px;width:100%" id="cmpChips">' +
      ids.map(function (sid, i) {
        return '<span class="chip mono" style="border-color:' + PALETTE[i % PALETTE.length] + '">' +
          '<span class="leg-sw" style="background:' + PALETTE[i % PALETTE.length] + '"></span>' +
          esc(sid) + ' <button type="button" data-rm-cmp="' + esc(sid) + '" style="border:none;background:none;color:var(--rose);cursor:pointer;font-weight:800;padding:0 2px">×</button></span>';
      }).join("") +
      "</div></div>";

    if (!ids.length) {
      root.innerHTML = header +
        '<div class="empty-state">ยังไม่ได้เลือกโมเดลเข้า Compare Lab — กดปุ่ม Preset ด้านบน หรือติ๊กเลือกโมเดลจากหน้า Track Explorer ได้สูงสุด 30 ตัวค่ะ</div>';
      bindCompareActions();
      return;
    }

    root.innerHTML = header + '<div id="cmpContent"><div class="empty-state">กำลังโหลดซีรีส์ของ ' + ids.length + " โมเดลแบบขนาน...</div></div>";
    bindCompareActions();

    Promise.all(ids.map(function (sid) {
      return ensureModel(sid).then(function (m) {
        if (!m) return null;
        return loadSeries(m.id).then(function (sdoc) { return { m: m, u: unpackSeries(sdoc, m) }; }).catch(function () { return { m: m, u: null }; });
      });
    })).then(function (loaded) {
      var items = loaded.filter(function (x) { return x && x.m; });
      var withSer = items.filter(function (x) { return x.u && x.u.dates.length > 1; });
      var box = $("cmpContent");
      if (!box) return;

      // Align dates across all selected models (union sorted, zero-return fill when one track is flat/closed on weekend)
      var dateSet = {};
      var retMaps = withSer.map(function (it) {
        var mp = {};
        for (var i = 0; i < it.u.dates.length; i++) {
          dateSet[it.u.dates[i]] = 1;
          mp[it.u.dates[i]] = it.u.dailyRet[i] || 0;
        }
        return mp;
      });
      var allDates = Object.keys(dateSet).sort();

      // Build aligned equity & drawdown curves + Equal-Weight Combined Portfolio
      var eqSeries = [];
      var ddSeries = [];
      var alignedRets = withSer.map(function () { return []; });
      var portRets = [];
      var portEq = [];
      var portDd = [];
      var pEq = 1.0, pPeak = 1.0;

      withSer.forEach(function (it, idx) {
        var eq = 1.0, pk = 1.0;
        var eqArr = [], ddArr = [];
        for (var d = 0; d < allDates.length; d++) {
          var r = retMaps[idx][allDates[d]] || 0;
          alignedRets[idx].push(r);
          eq *= Math.max(1e-6, 1.0 + r);
          if (eq > pk) pk = eq;
          eqArr.push((eq - 1.0) * 100.0);
          ddArr.push(((eq / pk) - 1.0) * 100.0);
        }
        eqSeries.push({ label: it.m.id, values: eqArr, color: PALETTE[idx % PALETTE.length], width: 1.7 });
        ddSeries.push({ label: it.m.id, values: ddArr, color: PALETTE[idx % PALETTE.length], width: 1.4 });
      });

      if (withSer.length >= 2 && allDates.length > 1) {
        for (var d2 = 0; d2 < allDates.length; d2++) {
          var avgR = 0;
          for (var j = 0; j < withSer.length; j++) avgR += alignedRets[j][d2];
          avgR /= withSer.length;
          portRets.push(avgR);
          pEq *= Math.max(1e-6, 1.0 + avgR);
          if (pEq > pPeak) pPeak = pEq;
          portEq.push((pEq - 1.0) * 100.0);
          portDd.push(((pEq / pPeak) - 1.0) * 100.0);
        }
        eqSeries.push({ label: "Equal-Weight Portfolio", values: portEq, color: "#ffffff", width: 2.8, dash: [6, 3] });
        ddSeries.push({ label: "Equal-Weight Portfolio", values: portDd, color: "#ffffff", width: 2.5, dash: [6, 3] });
      }

      // Compute Equal-Weight Portfolio KPIs & Pairwise Correlation Matrix
      var pRetTotal = portEq.length ? portEq[portEq.length - 1] : 0;
      var pMaxDd = portDd.length ? Math.abs(Math.min.apply(null, portDd)) : 0;
      var pMean = portRets.length ? portRets.reduce(function (a, b) { return a + b; }, 0) / portRets.length : 0;
      var pVar = portRets.length > 1 ? portRets.reduce(function (a, b) { return a + (b - pMean) * (b - pMean); }, 0) / (portRets.length - 1) : 0;
      var pSharpe = pVar > 1e-12 ? (pMean / Math.sqrt(pVar)) * Math.sqrt(252) : 0;

      var corrSum = 0, corrCnt = 0;
      var corrRows = withSer.map(function (itA, i) {
        var cells = withSer.map(function (itB, j) {
          var c = i === j ? 1.0 : pearsonCorr(alignedRets[i], alignedRets[j]);
          if (i < j) { corrSum += c; corrCnt++; }
          var bg = i === j
            ? "var(--surface-2)"
            : (c >= 0 ? ("rgba(244,63,94," + (Math.min(0.65, Math.abs(c) * 0.65)).toFixed(2) + ")")
                      : ("rgba(34,197,94," + (Math.min(0.65, Math.abs(c) * 0.65)).toFixed(2) + ")"));
          return '<td style="background:' + bg + '" title="' + esc(itA.m.id + " vs " + itB.m.id) + '">' + c.toFixed(2) + "</td>";
        }).join("");
        return "<tr><th>" + esc(itA.m.id) + "</th>" + cells + "</tr>";
      }).join("");
      var avgCorr = corrCnt ? (corrSum / corrCnt) : 0;

      var sideRows = items.map(function (it, i) {
        var m = it.m;
        var primaryStr = m.track === "grid"
          ? (fmtUsd(m.avg_weekly_cf_usd, 1) + "/wk · CF " + fmtUsd(m.cashflow_net_usd, 0))
          : (m.track === "gsr" && m.net_pnl_usd != null
              ? (fmtUsd(m.net_pnl_usd, 0, true) + " (" + fmtPct(m.return_pct, 1, true) + ")")
              : fmtPct(m.return_pct, 1, true));
        return (
          "<tr>" +
          '<td><span class="leg-sw" style="display:inline-block;margin-right:6px;background:' + PALETTE[i % PALETTE.length] + '"></span>' +
          '<span class="sid-main" data-open-sid="' + esc(m.id) + '">' + esc(m.id) + "</span> " +
          '<span class="chip mono">' + esc(m.alias) + "</span></td>" +
          '<td><span class="chip mono">' + esc(m.track.toUpperCase()) + "</span> " + esc(m.family_label) + " · " + esc(m.tf) + "</td>" +
          '<td class="num">' + fmtNum(m.sharpe, 2) + "</td>" +
          '<td class="num">' + primaryStr + "</td>" +
          '<td class="num warn">-' + fmtNum(m.max_drawdown_pct, 2) + "%</td>" +
          '<td class="num">' + fmtNum(m.ann_vol_pct, 1) + "%</td>" +
          '<td class="num">' + fmtNum(m.trades, 0) + "</td>" +
          "</tr>"
        );
      }).join("");

      box.innerHTML =
        (withSer.length >= 2
          ? ('<div class="kpi-strip">' +
             '<div class="kpi-card"><div class="kpi-lbl">Equal-Weight Portfolio Return</div><div class="kpi-val ' + (pRetTotal >= 0 ? "pos" : "neg") + '">' + fmtPct(pRetTotal, 1, true) + '</div><div class="kpi-note">' + withSer.length + " โมเดลรวมน้ำหนักเท่ากัน</div></div>" +
             '<div class="kpi-card"><div class="kpi-lbl">Equal-Weight Max DD</div><div class="kpi-val warn">-' + fmtNum(pMaxDd, 2) + '%</div><div class="kpi-note">ลดความผันผวนจากการกระจายสาย</div></div>' +
             '<div class="kpi-card"><div class="kpi-lbl">Equal-Weight Sharpe</div><div class="kpi-val pos">' + fmtNum(pSharpe, 2) + '</div><div class="kpi-note">Annualized 252d</div></div>' +
             '<div class="kpi-card"><div class="kpi-lbl">Avg Pairwise Corr</div><div class="kpi-val ' + (avgCorr < 0.3 ? "pos" : "warn") + '">' + fmtNum(avgCorr, 2) + '</div><div class="kpi-note">ยิ่งใกล้ 0 ยิ่งกระจายความเสี่ยงดี</div></div>' +
             "</div>")
          : "") +
        '<div class="charts-2col">' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Normalized Equity Overlay + Combined Portfolio</h3><span class="chip mono">' + allDates.length + ' วัน</span></div>' +
        '<div class="chart-canvas-wrap tall"><canvas id="cvCmpEq"></canvas></div>' +
        '<div class="chart-legend">' + eqSeries.map(function (s) {
          return '<span class="leg-item"><span class="leg-sw" style="background:' + s.color + '"></span>' + esc(s.label) + "</span>";
        }).join("") + "</div></div>" +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Underwater Drawdown Overlay</h3><span class="chip">เส้นประขาว = พอร์ตรวม</span></div>' +
        '<div class="chart-canvas-wrap tall"><canvas id="cvCmpDd"></canvas></div></div>' +
        "</div>" +
        '<div class="panel"><div class="panel-head"><h3 class="panel-title">Pairwise Daily-Return Correlation Matrix</h3><span class="chip">เขียว = สวนทาง/กระจายเสี่ยง · แดง = วิ่งทางเดียวกัน</span></div>' +
        '<div class="panel-body table-scroll"><table class="corr-table"><thead><tr><th>Model</th>' +
        withSer.map(function (it) { return "<th>" + esc(it.m.id) + "</th>"; }).join("") +
        "</tr></thead><tbody>" + corrRows + "</tbody></table></div></div>" +
        '<div class="panel"><div class="panel-head"><h3 class="panel-title">Side-by-Side Metrics Comparison</h3></div>' +
        '<div class="table-scroll"><table class="qtable"><thead><tr>' +
        "<th>Strategy ID &amp; Alias</th><th>Track / Family / TF</th><th class='num'>Sharpe</th><th class='num'>Primary Return / CF</th><th class='num'>Max DD</th><th class='num'>Vol/Yr</th><th class='num'>Trades</th>" +
        "</tr></thead><tbody>" + sideRows + "</tbody></table></div></div>";

      drawMultiLineChart($("cvCmpEq"), eqSeries, allDates, { includeZero: true, ySuffix: "%" });
      drawMultiLineChart($("cvCmpDd"), ddSeries, allDates, { includeZero: true, ySuffix: "%" });
    });
  }

  function bindCompareActions() {
    var addOne = function () {
      var inp = $("cmpAddInput");
      if (!inp) return;
      var hit = resolveSearchEntry(inp.value.trim());
      if (!hit) {
        showToast("ไม่พบโมเดล '" + inp.value.trim() + "' — ลองพิมพ์ GSR-OU-036 หรือ B-529 ค่ะ");
        return;
      }
      if (state.compareIds.indexOf(hit[0]) < 0) {
        if (state.compareIds.length >= MAX_COMPARE) {
          showToast("เลือกได้สูงสุด " + MAX_COMPARE + " โมเดลค่ะ");
          return;
        }
        state.compareIds.push(hit[0]);
        saveCompareIds();
      }
      renderNav();
      renderCompareLab();
    };
    if ($("cmpAddBtn")) $("cmpAddBtn").addEventListener("click", addOne);
    if ($("cmpAddInput")) $("cmpAddInput").addEventListener("keydown", function (ev) { if (ev.key === "Enter") addOne(); });
    if ($("cmpClear")) $("cmpClear").addEventListener("click", function () {
      state.compareIds = [];
      saveCompareIds();
      renderNav();
      renderCompareLab();
    });
    if ($("cmpPresetCross")) $("cmpPresetCross").addEventListener("click", function () {
      state.compareIds = (state.overview.tracks || []).map(function (t) { return t.leader && t.leader.id; }).filter(Boolean);
      saveCompareIds();
      renderNav();
      renderCompareLab();
    });
    if ($("cmpPresetGsr")) $("cmpPresetGsr").addEventListener("click", function () {
      loadTrack("gsr").then(function (d) {
        state.compareIds = (d.models || []).filter(function (m) { return m.gate_status === "PASS"; }).slice(0, 5).map(function (m) { return m.id; });
        saveCompareIds(); renderNav(); renderCompareLab();
      });
    });
    if ($("cmpPresetGrid")) $("cmpPresetGrid").addEventListener("click", function () {
      loadTrack("grid").then(function (d) {
        state.compareIds = (d.models || []).filter(function (m) { return m.gate_status === "PASS"; }).slice(0, 5).map(function (m) { return m.id; });
        saveCompareIds(); renderNav(); renderCompareLab();
      });
    });
  }

  /* =====================================================================
     ROUTER & GLOBAL EVENT DELEGATION
     ===================================================================== */
  function handleRoute() {
    var seq = ++state.renderSeq;
    state.route = parseHash();
    loadOverview().then(function () {
      if (seq !== state.renderSeq) return;
      renderNav();
      if (state.route.view === "overview") {
        renderOverview();
      } else if (state.route.view === "compare") {
        renderCompareLab();
      } else if (state.route.view === "model") {
        renderFullModelView(state.route.model);
      } else {
        var trk = state.route.track;
        $("appRoot").innerHTML = '<div class="empty-state">กำลังโหลดข้อมูลสาย ' + esc(trk.toUpperCase()) + "...</div>";
        loadTrack(trk).then(function (data) {
          if (seq !== state.renderSeq) return;
          renderTrackExplorer(trk, data);
        }).catch(function (err) {
          $("appRoot").innerHTML = '<div class="empty-state">ไม่สามารถโหลดข้อมูลสาย ' + esc(trk) + ": " + esc(err.message) + "</div>";
        });
      }
    }).catch(function (err) {
      $("appRoot").innerHTML = '<div class="empty-state">ไม่สามารถโหลด overview.json: ' + esc(err.message) + "</div>";
    });
  }

  function setupThemeAndIframe() {
    try {
      if (localStorage.getItem("wt_v2_theme") === "light") document.documentElement.classList.add("light");
    } catch (_e) {}
    var tBtn = $("themeToggle");
    var syncLbl = function () {
      if (tBtn) tBtn.textContent = document.documentElement.classList.contains("light") ? "Dark" : "Light";
    };
    syncLbl();
    if (tBtn) {
      tBtn.addEventListener("click", function () {
        document.documentElement.classList.toggle("light");
        try { localStorage.setItem("wt_v2_theme", document.documentElement.classList.contains("light") ? "light" : "dark"); } catch (_e) {}
        syncLbl();
        handleRoute();
      });
    }

    if (window.parent && window.parent !== window) {
      document.body.classList.add("in-iframe");
      var lastH = 0;
      var postH = function (force) {
        var h = Math.ceil(Math.max(document.body.offsetHeight || 0, document.documentElement.scrollHeight || 0));
        if (h > 0 && (force || Math.abs(h - lastH) > 4)) {
          lastH = h;
          try { window.parent.postMessage({ type: "writetime-lab-height", height: h }, "*"); } catch (_e) {}
        }
      };
      window.addEventListener("load", function () { postH(true); });
      window.addEventListener("resize", function () { postH(false); });
      window.addEventListener("message", function (ev) {
        if (ev && ev.data && ev.data.type === "writetime-lab-ping-height") postH(true);
      });
      if (typeof ResizeObserver !== "undefined") new ResizeObserver(function () { postH(false); }).observe(document.body);
      if (typeof MutationObserver !== "undefined") {
        new MutationObserver(function () { requestAnimationFrame(function () { postH(false); }); })
          .observe(document.body, { childList: true, subtree: true });
      }
      setTimeout(function () { postH(true); }, 150);
    }
  }

  function init() {
    loadCompareIds();
    setupThemeAndIframe();
    setupGlobalSearch();

    if ($("brandHome")) $("brandHome").addEventListener("click", function () { navigate("#view=overview"); });
    if ($("drawerBackdrop")) $("drawerBackdrop").addEventListener("click", function (ev) {
      if (ev.target === $("drawerBackdrop")) closeDrawer();
    });
    document.addEventListener("keydown", function (ev) { if (ev.key === "Escape") closeDrawer(); });

    document.addEventListener("click", function (ev) {
      var navEl = ev.target.closest("[data-nav]");
      if (navEl) {
        ev.preventDefault();
        navigate(navEl.getAttribute("data-nav"));
        return;
      }
      var openEl = ev.target.closest("[data-open-sid]");
      if (openEl) {
        ev.preventDefault();
        if ($("globalSearchDrop")) $("globalSearchDrop").classList.remove("open");
        openDrawerTearsheet(openEl.getAttribute("data-open-sid"));
        return;
      }
      var rmEl = ev.target.closest("[data-rm-cmp]");
      if (rmEl) {
        var sid = rmEl.getAttribute("data-rm-cmp");
        state.compareIds = state.compareIds.filter(function (x) { return x !== sid; });
        saveCompareIds();
        renderNav();
        renderCompareLab();
      }
    });

    document.addEventListener("change", function (ev) {
      if (ev.target && ev.target.matches("[data-cmp-sid]")) {
        var sid = ev.target.getAttribute("data-cmp-sid");
        var ok = toggleCompare(sid);
        if (!ok) ev.target.checked = false;
      }
    });

    window.addEventListener("hashchange", handleRoute);
    handleRoute();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
