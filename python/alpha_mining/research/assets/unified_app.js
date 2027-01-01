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

  var TRACK_SHORT = {
    gsr: "GSR Pairs",
    grid: "ETH Grid",
    xau: "XAU",
    eth: "ETH",
    nas: "NASDAQ"
  };

  var LOOKBACK_OPTS = [
    { id: "30D", label: "30D", days: 30 },
    { id: "90D", label: "90D", days: 90 },
    { id: "180D", label: "180D", days: 180 },
    { id: "365D", label: "1Y", days: 365 },
    { id: "YTD", label: "YTD", days: -1 },
    { id: "ALL", label: "ALL", days: 0 }
  ];

  var TRACK_RANK_MODES = {
    gsr: [
      { id: "sharpe", label: "Sharpe สูงสุด", col: "sharpe", dir: -1 },
      { id: "pnl_dd", label: "PnL / DD สูงสุด", col: "pnl_to_dd", dir: -1 },
      { id: "net_pnl", label: "Net PnL ($) สูงสุด", col: "net_pnl_usd", dir: -1 },
      { id: "r2", label: "ความนิ่ง R² สูงสุด", col: "equity_r2", dir: -1 },
      { id: "low_dd", label: "Max DD ต่ำสุด", col: "max_drawdown_pct", dir: 1 }
    ],
    grid: [
      { id: "weekly_cf", label: "CF / Week สูงสุด", col: "avg_weekly_cf_usd", dir: -1 },
      { id: "realized_cf", label: "Realized CF ($) สูงสุด", col: "cashflow_net_usd", dir: -1 },
      { id: "cf_dd", label: "CF / DD Ratio สูงสุด", col: "cashflow_to_dd", dir: -1 },
      { id: "mtm", label: "MTM Net ($) สูงสุด", col: "mtm_pnl_usd", dir: -1 },
      { id: "r2", label: "ความนิ่ง R² สูงสุด", col: "equity_r2", dir: -1 },
      { id: "crash_safe", label: "Crash Stress DD ต่ำสุด", col: "crash_dd_pct", dir: 1 }
    ],
    xau: [
      { id: "sharpe", label: "Full Sharpe สูงสุด", col: "sharpe", dir: -1 },
      { id: "return", label: "Return % สูงสุด", col: "return_pct", dir: -1 },
      { id: "calmar", label: "Calmar สูงสุด", col: "calmar", dir: -1 },
      { id: "r2", label: "Equity R² สูงสุด", col: "equity_r2", dir: -1 },
      { id: "low_dd", label: "Max DD ต่ำสุด", col: "max_drawdown_pct", dir: 1 }
    ],
    eth: [
      { id: "sharpe", label: "Full Sharpe สูงสุด", col: "sharpe", dir: -1 },
      { id: "return", label: "Return % สูงสุด", col: "return_pct", dir: -1 },
      { id: "calmar", label: "Calmar สูงสุด", col: "calmar", dir: -1 },
      { id: "r2", label: "Equity R² สูงสุด", col: "equity_r2", dir: -1 },
      { id: "low_dd", label: "Max DD ต่ำสุด", col: "max_drawdown_pct", dir: 1 }
    ],
    nas: [
      { id: "sharpe", label: "Full Sharpe สูงสุด", col: "sharpe", dir: -1 },
      { id: "return", label: "Return % สูงสุด", col: "return_pct", dir: -1 },
      { id: "calmar", label: "Calmar สูงสุด", col: "calmar", dir: -1 },
      { id: "r2", label: "Equity R² สูงสุด", col: "equity_r2", dir: -1 },
      { id: "low_dd", label: "Max DD ต่ำสุด", col: "max_drawdown_pct", dir: 1 }
    ],
    all: [
      { id: "sharpe", label: "Sharpe สูงสุด", col: "sharpe", dir: -1 },
      { id: "return", label: "Return / MTM % สูงสุด", col: "return_pct", dir: -1 },
      { id: "r2", label: "ความนิ่ง R² สูงสุด", col: "equity_r2", dir: -1 },
      { id: "low_dd", label: "Max DD ต่ำสุด", col: "max_drawdown_pct", dir: 1 },
      { id: "recent", label: "Batch ล่าสุด", col: "batch_date", dir: -1 }
    ]
  };

  var FAIL_LABELS = {
    LIQUIDATED: "พอร์ตแตก (Liquidated)",
    TRADES_LT_30: "จำนวนไม้น้อยกว่า 30",
    MAX_DD_EXCEEDS_50PCT: "Max DD เกิน 50%",
    MAX_DD_EXCEEDS_40PCT: "Max DD เกิน 40%",
    MAX_DD_EXCEEDS_35PCT: "Max DD เกิน 35%",
    RETURN_NOT_PROFITABLE: "ผลตอบแทนติดลบ/ไม่กำไร",
    SHARPE_LE_0: "Sharpe <= 0",
    NON_POSITIVE_CASHFLOW: "Cashflow สุทธิ <= $0",
    ACTIVE_TRADING_BELOW_70PCT: "Active Trading < 70%"
  };

  var state = {
    overview: null,
    tracks: {},
    allLoaded: false,
    series: {},
    modelById: {},
    route: { view: "overview", track: "gsr", tab: "ranking", date: "", model: "" },
    compareIds: [],
    filters: {},
    libFilter: {
      track: "ALL", tf: "ALL", search: "", maxDd: 50, minR2: 0,
      includeFailed: false, sortCol: "sharpe", sortDir: -1, page: 1, pageSize: 40
    },
    colPresets: {},
    customCols: {},
    decks: {},
    previewOpen: true,
    previewSid: "",
    activeRowIds: [],
    drawerModelId: null,
    colPickerCtx: null,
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

  function isFin(v) { return v != null && v !== "" && isFinite(Number(v)); }

  function fmtNum(v, d) {
    if (!isFin(v)) return "—";
    var dec = d == null ? 2 : d;
    return Number(v).toLocaleString("en-US", { minimumFractionDigits: dec, maximumFractionDigits: dec });
  }

  function fmtPct(v, d, signed) {
    if (!isFin(v)) return "—";
    var n = Number(v);
    var p = signed && n > 0 ? "+" : "";
    return p + n.toFixed(d == null ? 1 : d) + "%";
  }

  function fmtUsd(v, d, signed) {
    if (!isFin(v)) return "—";
    var n = Number(v);
    var dec = d == null ? 0 : d;
    var sign = n < 0 ? "-" : (signed && n > 0 ? "+" : "");
    return sign + "$" + Math.abs(n).toLocaleString("en-US", {
      minimumFractionDigits: dec,
      maximumFractionDigits: dec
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

  function lsGet(k, fallback) {
    try {
      var raw = localStorage.getItem(k);
      return raw ? JSON.parse(raw) : fallback;
    } catch (_e) { return fallback; }
  }
  function lsSet(k, val) {
    try { localStorage.setItem(k, JSON.stringify(val)); } catch (_e) {}
  }

  /* =====================================================================
     COMPLETE LOSSLESS COLUMN DEFINITIONS & 1-CLICK COLUMN PRESETS
     ===================================================================== */
  var COL_DEFS = {
    track_badge: {
      label: "Track", num: false, asc: true,
      val: function (m) { return m.track || ""; },
      render: function (m) {
        var c = TRACK_COLORS[m.track] || "#38bdf8";
        return '<span class="tc-badge" style="background:' + c + "22;color:" + c + ";border:1px solid " + c + '55">' + esc((m.track || "").toUpperCase()) + "</span>";
      }
    },
    tf: {
      label: "TF", num: false, asc: true,
      val: function (m) { return m.tf || ""; },
      render: function (m) { return '<span class="chip mono">' + esc(m.tf || "—") + "</span>"; }
    },
    batch_date: {
      label: "Batch Date", num: true, asc: false,
      val: function (m) { return m.batch_date || ""; },
      render: function (m) { return '<span class="muted">' + esc(m.batch_date || "—") + "</span>"; }
    },
    sharpe: {
      label: "Sharpe", num: true, asc: false,
      val: function (m) { return Number(m.sharpe) || 0; },
      render: function (m) {
        var cls = Number(m.sharpe) > 0 ? "pos" : (Number(m.sharpe) < 0 ? "neg" : "");
        return '<b class="' + cls + '">' + fmtNum(m.sharpe, 2) + "</b>";
      }
    },
    dsr_pct: {
      label: "DSR %", title: "Per-Track Robust Deflated Sharpe Ratio (%)", num: true, asc: false,
      val: function (m) { return isFin(m.dsr_pct) ? Number(m.dsr_pct) : -1; },
      render: function (m) {
        if (!isFin(m.dsr_pct)) return "—";
        var cls = m.dsr_pct >= 50 ? "pos" : (m.dsr_pct >= 15 ? "warn" : "muted");
        return '<span class="' + cls + '">' + fmtNum(m.dsr_pct, 1) + "%</span>";
      }
    },
    psr_pct: {
      label: "PSR %", title: "Probabilistic Sharpe Ratio vs 0 (%)", num: true, asc: false,
      val: function (m) { return isFin(m.psr_pct) ? Number(m.psr_pct) : -1; },
      render: function (m) { return isFin(m.psr_pct) ? fmtNum(m.psr_pct, 1) + "%" : "—"; }
    },
    sortino: {
      label: "Sortino", num: true, asc: false,
      val: function (m) { return Number(m.sortino) || 0; },
      render: function (m) { return fmtNum(m.sortino, 2); }
    },
    calmar: {
      label: "Calmar", num: true, asc: false,
      val: function (m) { return Number(m.calmar) || 0; },
      render: function (m) { return fmtNum(m.calmar, 2); }
    },
    return_pct: {
      label: "Return %", num: true, asc: false,
      val: function (m) { return Number(m.return_pct) || 0; },
      render: function (m) {
        var cls = Number(m.return_pct) >= 0 ? "pos" : "neg";
        return '<span class="' + cls + '">' + fmtPct(m.return_pct, 1, true) + "</span>";
      }
    },
    cagr_pct: {
      label: "CAGR %", num: true, asc: false,
      val: function (m) { return Number(m.cagr_pct) || 0; },
      render: function (m) { return fmtPct(m.cagr_pct, 1, true); }
    },
    buy_hold_pct: {
      label: "Buy&Hold %", num: true, asc: false,
      val: function (m) { return isFin(m.buy_hold_pct) ? Number(m.buy_hold_pct) : -9999; },
      render: function (m) { return isFin(m.buy_hold_pct) ? fmtPct(m.buy_hold_pct, 1, true) : "—"; }
    },
    excess_pct: {
      label: "Excess %", title: "ผลตอบแทนส่วนเกินเทียบ Buy & Hold", num: true, asc: false,
      val: function (m) { return isFin(m.excess_pct) ? Number(m.excess_pct) : -9999; },
      render: function (m) {
        if (!isFin(m.excess_pct)) return "—";
        return '<span class="' + (m.excess_pct >= 0 ? "pos" : "neg") + '">' + fmtPct(m.excess_pct, 1, true) + "</span>";
      }
    },
    max_drawdown_pct: {
      label: "Max DD %", num: true, asc: true,
      val: function (m) { return Number(m.max_drawdown_pct) || 0; },
      render: function (m) { return '<span class="warn">-' + fmtNum(m.max_drawdown_pct, 2) + "%</span>"; }
    },
    equity_r2: {
      label: "Equity R²", title: "ความเรียบของเส้นพอร์ต (0..1 ยิ่งใกล้ 1 ยิ่งนิ่ง)", num: true, asc: false,
      val: function (m) { return Number(m.equity_r2) || 0; },
      render: function (m) {
        var r2 = Number(m.equity_r2) || 0;
        var cls = r2 >= 0.85 ? "pos" : (r2 >= 0.6 ? "" : "muted");
        return '<span class="' + cls + '">' + fmtNum(r2, 3) + "</span>";
      }
    },
    ann_vol_pct: {
      label: "Vol/Yr %", num: true, asc: true,
      val: function (m) { return Number(m.ann_vol_pct) || 0; },
      render: function (m) { return fmtNum(m.ann_vol_pct, 1) + "%"; }
    },
    ulcer_index_pct: {
      label: "Ulcer %", title: "Ulcer Index (ความลึก × ระยะเวลาจมน้ำ)", num: true, asc: true,
      val: function (m) { return Number(m.ulcer_index_pct) || 0; },
      render: function (m) { return fmtNum(m.ulcer_index_pct, 2) + "%"; }
    },
    trades: {
      label: "Trades", num: true, asc: false,
      val: function (m) { return Number(m.trades) || 0; },
      render: function (m) { return fmtNum(m.trades, 0); }
    },
    win_rate_pct: {
      label: "Win Rate", num: true, asc: false,
      val: function (m) { return Number(m.win_rate_pct) || 0; },
      render: function (m) { return fmtNum(m.win_rate_pct, 1) + "%"; }
    },
    profit_factor: {
      label: "PF", title: "Profit Factor (Gross Win / Gross Loss)", num: true, asc: false,
      val: function (m) { return Number(m.profit_factor) || 0; },
      render: function (m) { return fmtNum(m.profit_factor, 2); }
    },
    exposure_pct: {
      label: "Exposure %", num: true, asc: false,
      val: function (m) { return isFin(m.exposure_pct) ? Number(m.exposure_pct) : -1; },
      render: function (m) { return isFin(m.exposure_pct) ? fmtNum(m.exposure_pct, 1) + "%" : "—"; }
    },
    beta_corr: {
      label: "Beta / Corr", num: true, asc: true,
      val: function (m) { return Math.abs(Number(m.beta) || 0); },
      render: function (m) { return fmtNum(m.beta, 2) + " / " + fmtNum(m.corr, 2); }
    },
    long_short_trades: {
      label: "Long / Short", num: true, asc: false,
      val: function (m) { return Number(m.long_trades) || 0; },
      render: function (m) {
        if (!isFin(m.long_trades) && !isFin(m.short_trades)) return "—";
        return fmtNum(m.long_trades || 0, 0) + "L / " + fmtNum(m.short_trades || 0, 0) + "S";
      }
    },
    avg_trade_pct: {
      label: "Avg Trade %", num: true, asc: false,
      val: function (m) { return isFin(m.avg_trade_pct) ? Number(m.avg_trade_pct) : -999; },
      render: function (m) { return isFin(m.avg_trade_pct) ? fmtPct(m.avg_trade_pct, 3, true) : "—"; }
    },
    avg_hold: {
      label: "Avg Hold", num: true, asc: false,
      val: function (m) { return Number(m.avg_hold_hours || m.avg_hold_minutes || m.avg_hold_bars || 0); },
      render: function (m) {
        if (isFin(m.avg_hold_hours) && m.avg_hold_hours > 0) return fmtNum(m.avg_hold_hours, 1) + "h";
        if (isFin(m.avg_hold_minutes) && m.avg_hold_minutes > 0) return fmtNum(m.avg_hold_minutes, 0) + "m";
        if (isFin(m.avg_hold_bars) && m.avg_hold_bars > 0) return fmtNum(m.avg_hold_bars, 1) + "b";
        return "—";
      }
    },
    sl_tp: {
      label: "SL / TP / TStop", num: false, asc: true,
      val: function (m) { return Number(m.sl_pct) || 0; },
      render: function (m) {
        var parts = [];
        if (isFin(m.sl_pct) && m.sl_pct > 0) parts.push("SL " + fmtNum(m.sl_pct, 1) + "%");
        if (isFin(m.tp_pct) && m.tp_pct > 0) parts.push("TP " + fmtNum(m.tp_pct, 1) + "%");
        if (m.time_stop_bars) parts.push("T" + m.time_stop_bars);
        return parts.length ? parts.join(" · ") : "—";
      }
    },
    /* --- GSR Specific Columns --- */
    net_pnl_usd: {
      label: "Net PnL ($)", num: true, asc: false,
      val: function (m) { return isFin(m.net_pnl_usd) ? Number(m.net_pnl_usd) : (Number(m.return_pct) || 0); },
      render: function (m) {
        if (!isFin(m.net_pnl_usd)) return fmtPct(m.return_pct, 1, true);
        var cls = m.net_pnl_usd >= 0 ? "pos" : "neg";
        return '<span class="' + cls + '"><b>' + fmtUsd(m.net_pnl_usd, 0, true) + "</b></span>";
      }
    },
    max_dd_usd: {
      label: "Max DD ($)", num: true, asc: true,
      val: function (m) { return isFin(m.max_dd_usd) ? Math.abs(Number(m.max_dd_usd)) : (Number(m.max_drawdown_pct) || 0); },
      render: function (m) { return isFin(m.max_dd_usd) ? '<span class="warn">-' + fmtUsd(Math.abs(m.max_dd_usd), 0) + "</span>" : "—"; }
    },
    pnl_to_dd: {
      label: "PnL / DD", num: true, asc: false,
      val: function (m) { return isFin(m.pnl_to_dd) ? Number(m.pnl_to_dd) : -999; },
      render: function (m) { return isFin(m.pnl_to_dd) ? "<b>" + fmtNum(m.pnl_to_dd, 2) + "x</b>" : "—"; }
    },
    safe_cash_100x_usd: {
      label: "Safe Cash 100x", title: "เงินสดขั้นต่ำที่ปลอดภัยสำหรับ Leverage 100x", num: true, asc: true,
      val: function (m) { return isFin(m.safe_cash_100x_usd) ? Number(m.safe_cash_100x_usd) : 999999; },
      render: function (m) { return isFin(m.safe_cash_100x_usd) ? fmtUsd(m.safe_cash_100x_usd, 0) : "—"; }
    },
    peak_oz: {
      label: "Peak oz (Au/Ag)", num: true, asc: true,
      val: function (m) { return Number(m.peak_oz_xau) || 0; },
      render: function (m) {
        if (!isFin(m.peak_oz_xau)) return "—";
        return fmtNum(m.peak_oz_xau, 2) + " / " + fmtNum(m.peak_oz_xag, 0);
      }
    },
    peak_lev: {
      label: "Peak Lev / Notional", num: true, asc: true,
      val: function (m) { return Number(m.peak_entry_leverage) || 0; },
      render: function (m) {
        if (!isFin(m.peak_entry_leverage) && !isFin(m.peak_notional_usd)) return "—";
        return (isFin(m.peak_entry_leverage) ? fmtNum(m.peak_entry_leverage, 2) + "x" : "1x") +
          (isFin(m.peak_notional_usd) ? " · " + fmtUsd(m.peak_notional_usd, 0) : "");
      }
    },
    spread_swap_usd: {
      label: "Spread / Swap ($)", num: true, asc: false,
      val: function (m) { return Number(m.total_swap_usd) || 0; },
      render: function (m) {
        if (!isFin(m.total_spread_usd) && !isFin(m.total_swap_usd)) return "—";
        var sp = isFin(m.total_spread_usd) ? "-" + fmtUsd(Math.abs(m.total_spread_usd), 0) : "—";
        var sw = isFin(m.total_swap_usd) ? fmtUsd(m.total_swap_usd, 0, true) : "—";
        return sp + " / " + sw;
      }
    },
    worst_trade_usd: {
      label: "Worst Trade ($)", num: true, asc: false,
      val: function (m) { return isFin(m.worst_trade_usd) ? Number(m.worst_trade_usd) : -999999; },
      render: function (m) { return isFin(m.worst_trade_usd) ? '<span class="neg">' + fmtUsd(m.worst_trade_usd, 0, true) + "</span>" : "—"; }
    },
    gsr_neutrality: {
      label: "Corr (Au / Ag)", num: true, asc: true,
      val: function (m) { return Math.abs(Number(m.corr_xau) || 0) + Math.abs(Number(m.corr_xag) || 0); },
      render: function (m) {
        if (!isFin(m.corr_xau) && !isFin(m.corr_xag)) return "—";
        return fmtNum(m.corr_xau, 2) + " / " + fmtNum(m.corr_xag, 2);
      }
    },
    gsr_config: {
      label: "Split / Hedge / Size", num: false, asc: true,
      val: function (m) { return (m.split_mode || "") + " " + (m.hedge_mode || ""); },
      render: function (m) {
        var tags = [m.split_mode, m.hedge_mode, m.size_mode];
        if (isFin(m.corr_freeze_floor) && m.corr_freeze_floor > 0) tags.push("cf>=" + m.corr_freeze_floor);
        var clean = tags.filter(Boolean);
        return clean.length ? clean.map(function (t) { return '<span class="chip mono">' + esc(t) + "</span>"; }).join(" ") : "—";
      }
    },
    overnight_trades: {
      label: "Overnight", num: true, asc: true,
      val: function (m) { return Number(m.overnight_trades) || 0; },
      render: function (m) { return isFin(m.overnight_trades) ? fmtNum(m.overnight_trades, 0) : "—"; }
    },
    /* --- Beta ETH Grid Specific Columns --- */
    avg_weekly_cf_usd: {
      label: "CF / Week", num: true, asc: false,
      val: function (m) { return Number(m.avg_weekly_cf_usd) || 0; },
      render: function (m) {
        var v = Number(m.avg_weekly_cf_usd) || 0;
        return '<b class="' + (v >= 0 ? "pos" : "neg") + '">' + fmtUsd(v, 1, true) + "/wk</b>";
      }
    },
    cashflow_per_30d_usd: {
      label: "CF / 30D", num: true, asc: false,
      val: function (m) { return Number(m.cashflow_per_30d_usd) || 0; },
      render: function (m) {
        if (!isFin(m.cashflow_per_30d_usd)) return "—";
        return '<span class="' + (m.cashflow_per_30d_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.cashflow_per_30d_usd, 0, true) + "/mo</span>";
      }
    },
    cashflow_net_usd: {
      label: "Realized CF ($)", num: true, asc: false,
      val: function (m) { return Number(m.cashflow_net_usd) || 0; },
      render: function (m) {
        if (!isFin(m.cashflow_net_usd)) return "—";
        var cls = m.cashflow_net_usd >= 0 ? "pos" : "neg";
        return '<span class="' + cls + '">' + fmtUsd(m.cashflow_net_usd, 0, true) + " (" + fmtPct(m.cashflow_pct, 0, true) + ")</span>";
      }
    },
    unrealized_end_usd: {
      label: "Unrealized ($)", title: "กำไร/ขาดทุนลอยตัวของเหรียญค้างมือปลายงวด", num: true, asc: false,
      val: function (m) { return isFin(m.unrealized_end_usd) ? Number(m.unrealized_end_usd) : -999999; },
      render: function (m) {
        if (!isFin(m.unrealized_end_usd)) return "—";
        return '<span class="' + (m.unrealized_end_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.unrealized_end_usd, 0, true) + "</span>";
      }
    },
    worst_unrealized_usd: {
      label: "Worst Unreal ($)", num: true, asc: false,
      val: function (m) { return isFin(m.worst_unrealized_usd) ? Number(m.worst_unrealized_usd) : -999999; },
      render: function (m) {
        return isFin(m.worst_unrealized_usd) ? '<span class="neg">' + fmtUsd(m.worst_unrealized_usd, 0, true) + "</span>" : "—";
      }
    },
    mtm_pnl_usd: {
      label: "MTM Net ($)", title: "กำไรสุทธิรวมของค้างมือ (Realized + Unrealized)", num: true, asc: false,
      val: function (m) { return isFin(m.mtm_pnl_usd) ? Number(m.mtm_pnl_usd) : -999999; },
      render: function (m) {
        if (!isFin(m.mtm_pnl_usd)) return "—";
        return '<span class="' + (m.mtm_pnl_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.mtm_pnl_usd, 0, true) + "</span>";
      }
    },
    cashflow_to_dd: {
      label: "CF / DD", num: true, asc: false,
      val: function (m) { return Number(m.cashflow_to_dd) || 0; },
      render: function (m) { return isFin(m.cashflow_to_dd) ? fmtNum(m.cashflow_to_dd, 2) + "x" : "—"; }
    },
    crash_dd_pct: {
      label: "Crash DD %", num: true, asc: true,
      val: function (m) { return isFin(m.crash_dd_pct) ? Number(m.crash_dd_pct) : 999; },
      render: function (m) { return isFin(m.crash_dd_pct) ? "-" + fmtNum(m.crash_dd_pct, 1) + "%" : "—"; }
    },
    ending_open_qty: {
      label: "End ETH", title: "จำนวน ETH ค้างมือ ณ วันจบ Backtest", num: true, asc: true,
      val: function (m) { return isFin(m.ending_open_qty) ? Number(m.ending_open_qty) : 999; },
      render: function (m) { return isFin(m.ending_open_qty) ? fmtNum(m.ending_open_qty, 3) + " ETH" : "—"; }
    },
    max_open_qty: {
      label: "Max ETH", num: true, asc: true,
      val: function (m) { return isFin(m.max_open_qty) ? Number(m.max_open_qty) : 999; },
      render: function (m) { return isFin(m.max_open_qty) ? fmtNum(m.max_open_qty, 3) + " ETH" : "—"; }
    },
    max_utilization_pct: {
      label: "Max Util %", title: "สัดส่วนเงินทุนจมสูงสุดเทียบทุนเริ่มต้น", num: true, asc: true,
      val: function (m) { return isFin(m.max_utilization_pct) ? Number(m.max_utilization_pct) : 999; },
      render: function (m) { return isFin(m.max_utilization_pct) ? fmtNum(m.max_utilization_pct, 1) + "%" : "—"; }
    },
    active_trading_pct: {
      label: "Active %", num: true, asc: false,
      val: function (m) { return Number(m.active_trading_pct) || 0; },
      render: function (m) { return isFin(m.active_trading_pct) ? fmtNum(m.active_trading_pct, 1) + "%" : "—"; }
    },
    weekly_consistency: {
      label: "Wk Pos% / Med", title: "เปอร์เซ็นต์สัปดาห์ที่มี CF บวก และค่ากลาง $/สัปดาห์", num: true, asc: false,
      val: function (m) { return Number(m.weekly_positive_cf_pct) || 0; },
      render: function (m) {
        if (!isFin(m.weekly_positive_cf_pct)) return "—";
        return fmtNum(m.weekly_positive_cf_pct, 0) + "% · " + fmtUsd(m.weekly_median_cf_usd || 0, 1);
      }
    },
    fills_vol: {
      label: "Buy/Sell ETH", title: "ปริมาณซื้อ/ขายสะสม (ETH)", num: true, asc: false,
      val: function (m) { return Number(m.total_volume_eth) || 0; },
      render: function (m) {
        if (!isFin(m.buy_volume_eth) && !isFin(m.sell_volume_eth)) return "—";
        return fmtNum(m.buy_volume_eth || 0, 1) + " / " + fmtNum(m.sell_volume_eth || 0, 1);
      }
    },
    turnover_usd: {
      label: "Turnover ($)", num: true, asc: false,
      val: function (m) { return Number(m.turnover_usd) || 0; },
      render: function (m) { return isFin(m.turnover_usd) && m.turnover_usd > 0 ? fmtUsd(m.turnover_usd, 0) : "—"; }
    },
    fees_funding: {
      label: "Fees / Funding", num: true, asc: false,
      val: function (m) { return (Number(m.total_funding_pnl) || 0) - Math.abs(Number(m.total_fees_paid) || 0); },
      render: function (m) {
        if (!isFin(m.total_fees_paid) && !isFin(m.total_funding_pnl)) return "—";
        return "-" + fmtUsd(Math.abs(m.total_fees_paid || 0), 0) + " / " + fmtUsd(m.total_funding_pnl || 0, 0, true);
      }
    },
    grid_specs: {
      label: "Spacing / TP / Size", num: false, asc: true,
      val: function (m) { return (m.spacing_spec || "") + " " + (m.tp_mode_label || ""); },
      render: function (m) {
        var tags = [m.spacing_spec, m.tp_mode_label, m.size_spec].filter(Boolean);
        return tags.length ? tags.map(function (t) { return '<span class="chip mono">' + esc(t) + "</span>"; }).join(" ") : "—";
      }
    },
    primary_kpi: {
      label: "Primary Return / CF", num: true, asc: false,
      val: function (m) {
        if (m.track === "grid") return Number(m.avg_weekly_cf_usd) || 0;
        if (m.track === "gsr" && isFin(m.net_pnl_usd)) return Number(m.net_pnl_usd);
        return Number(m.return_pct) || 0;
      },
      render: function (m) {
        if (m.track === "grid") return '<b class="pos">' + fmtUsd(m.avg_weekly_cf_usd, 1) + "/wk</b> · " + fmtUsd(m.cashflow_net_usd, 0);
        if (m.track === "gsr" && isFin(m.net_pnl_usd)) return '<b class="' + (m.net_pnl_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.net_pnl_usd, 0, true) + "</b> (" + fmtPct(m.return_pct, 1, true) + ")";
        return '<b class="' + (m.return_pct >= 0 ? "pos" : "neg") + '">' + fmtPct(m.return_pct, 1, true) + "</b>";
      }
    }
  };

  var PRESET_LABELS = [
    { id: "essential", label: "★ ภาพรวม" },
    { id: "risk", label: "ความเสี่ยง & R²" },
    { id: "cashflow", label: "กระแสเงินสด & ของค้าง" },
    { id: "strategy", label: "โครงสร้าง & การเทรด" },
    { id: "all", label: "ทุกคอลัมน์" }
  ];

  var TRACK_COLUMN_PRESETS = {
    grid: {
      essential: ["avg_weekly_cf_usd", "cashflow_net_usd", "unrealized_end_usd", "mtm_pnl_usd", "max_drawdown_pct", "ending_open_qty", "max_utilization_pct", "equity_r2", "active_trading_pct"],
      risk: ["max_drawdown_pct", "crash_dd_pct", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "sharpe", "sortino", "calmar", "worst_unrealized_usd", "beta_corr"],
      cashflow: ["avg_weekly_cf_usd", "cashflow_per_30d_usd", "cashflow_net_usd", "unrealized_end_usd", "mtm_pnl_usd", "cashflow_to_dd", "weekly_consistency", "ending_open_qty", "max_open_qty", "max_utilization_pct", "turnover_usd", "fees_funding"],
      strategy: ["active_trading_pct", "trades", "fills_vol", "win_rate_pct", "profit_factor", "avg_hold", "grid_specs", "beta_corr", "batch_date"],
      all: ["avg_weekly_cf_usd", "cashflow_per_30d_usd", "cashflow_net_usd", "unrealized_end_usd", "mtm_pnl_usd", "return_pct", "max_drawdown_pct", "crash_dd_pct", "cashflow_to_dd", "ending_open_qty", "max_open_qty", "max_utilization_pct", "active_trading_pct", "weekly_consistency", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "sharpe", "sortino", "calmar", "trades", "fills_vol", "turnover_usd", "fees_funding", "beta_corr", "grid_specs", "batch_date"]
    },
    gsr: {
      essential: ["sharpe", "dsr_pct", "net_pnl_usd", "return_pct", "max_dd_usd", "max_drawdown_pct", "pnl_to_dd", "equity_r2", "peak_oz", "gsr_config", "trades"],
      risk: ["sharpe", "dsr_pct", "psr_pct", "sortino", "calmar", "max_dd_usd", "max_drawdown_pct", "pnl_to_dd", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "worst_trade_usd", "gsr_neutrality"],
      cashflow: ["net_pnl_usd", "return_pct", "cagr_pct", "max_dd_usd", "pnl_to_dd", "safe_cash_100x_usd", "peak_lev", "peak_oz", "spread_swap_usd", "worst_trade_usd"],
      strategy: ["trades", "long_short_trades", "overnight_trades", "win_rate_pct", "profit_factor", "exposure_pct", "avg_hold", "gsr_config", "gsr_neutrality", "batch_date"],
      all: ["sharpe", "dsr_pct", "net_pnl_usd", "return_pct", "cagr_pct", "max_dd_usd", "max_drawdown_pct", "pnl_to_dd", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "sortino", "calmar", "safe_cash_100x_usd", "peak_oz", "peak_lev", "spread_swap_usd", "worst_trade_usd", "trades", "long_short_trades", "overnight_trades", "win_rate_pct", "profit_factor", "exposure_pct", "avg_hold", "gsr_neutrality", "gsr_config", "batch_date"]
    },
    alpha: {
      essential: ["sharpe", "dsr_pct", "return_pct", "excess_pct", "cagr_pct", "max_drawdown_pct", "equity_r2", "ann_vol_pct", "trades", "win_rate_pct", "profit_factor"],
      risk: ["sharpe", "dsr_pct", "psr_pct", "sortino", "calmar", "max_drawdown_pct", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "beta_corr"],
      cashflow: ["return_pct", "buy_hold_pct", "excess_pct", "cagr_pct", "avg_trade_pct", "profit_factor", "win_rate_pct", "exposure_pct"],
      strategy: ["trades", "long_short_trades", "win_rate_pct", "profit_factor", "avg_trade_pct", "avg_hold", "exposure_pct", "sl_tp", "beta_corr", "batch_date"],
      all: ["sharpe", "dsr_pct", "psr_pct", "return_pct", "buy_hold_pct", "excess_pct", "cagr_pct", "max_drawdown_pct", "sortino", "calmar", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "trades", "long_short_trades", "win_rate_pct", "profit_factor", "avg_trade_pct", "avg_hold", "exposure_pct", "beta_corr", "sl_tp", "batch_date"]
    },
    all: {
      essential: ["track_badge", "tf", "sharpe", "primary_kpi", "return_pct", "max_drawdown_pct", "equity_r2", "ann_vol_pct", "trades", "win_rate_pct"],
      risk: ["track_badge", "tf", "sharpe", "dsr_pct", "sortino", "calmar", "max_drawdown_pct", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "beta_corr"],
      cashflow: ["track_badge", "primary_kpi", "return_pct", "cagr_pct", "avg_weekly_cf_usd", "cashflow_net_usd", "unrealized_end_usd", "ending_open_qty", "net_pnl_usd"],
      strategy: ["track_badge", "tf", "trades", "win_rate_pct", "profit_factor", "exposure_pct", "avg_hold", "beta_corr", "batch_date"],
      all: ["track_badge", "tf", "sharpe", "dsr_pct", "primary_kpi", "return_pct", "cagr_pct", "max_drawdown_pct", "equity_r2", "ulcer_index_pct", "ann_vol_pct", "sortino", "calmar", "trades", "win_rate_pct", "profit_factor", "ending_open_qty", "max_utilization_pct", "beta_corr", "batch_date"]
    }
  };

  function presetGroupFor(trackKey) {
    if (trackKey === "grid") return TRACK_COLUMN_PRESETS.grid;
    if (trackKey === "gsr") return TRACK_COLUMN_PRESETS.gsr;
    if (trackKey === "all" || trackKey === "mixed") return TRACK_COLUMN_PRESETS.all;
    return TRACK_COLUMN_PRESETS.alpha;
  }

  function getActiveColumns(ctxKey, trackKey) {
    var grp = presetGroupFor(trackKey);
    var preset = state.colPresets[ctxKey] || lsGet("wt_v25_preset_" + ctxKey, "essential");
    state.colPresets[ctxKey] = preset;
    if (preset === "custom") {
      var saved = state.customCols[ctxKey] || lsGet("wt_v25_cols_" + ctxKey, null);
      if (Array.isArray(saved) && saved.length) {
        state.customCols[ctxKey] = saved;
        return saved.filter(function (c) { return !!COL_DEFS[c]; });
      }
    }
    return (grp[preset] || grp.essential).filter(function (c) { return !!COL_DEFS[c]; });
  }

  function getTrackFilter(track) {
    if (!state.filters[track]) {
      var defCol = track === "grid" ? "avg_weekly_cf_usd" : "sharpe";
      state.filters[track] = {
        rankMode: track === "grid" ? "weekly_cf" : "sharpe",
        sortCol: defCol,
        sortDir: -1,
        topN: 30,
        family: "ALL",
        tf: "ALL",
        search: "",
        maxDd: track === "grid" ? 40 : 50,
        minR2: 0,
        minTrades: track === "grid" ? 0 : 30,
        minActive: track === "grid" ? 70 : 0,
        includeFailed: false,
        posMtmOnly: false,
        failReason: "ALL"
      };
    }
    return state.filters[track];
  }

  function getDeckState(deckKey) {
    if (!state.decks[deckKey]) {
      var savedMode = lsGet("wt_v25_deckmode_" + deckKey, "9panel");
      state.decks[deckKey] = {
        mode: savedMode, // "9panel" | "2chart" | "collapsed"
        lookback: lsGet("wt_v25_lb_" + deckKey, "ALL"),
        hidden: {},
        soloId: "",
        showBench: true,
        showPortfolio: true
      };
    }
    return state.decks[deckKey];
  }

  function saveCompareIds() { lsSet("wt_v2_compare_ids", state.compareIds); }
  function loadCompareIds() {
    var parsed = lsGet("wt_v2_compare_ids", null);
    if (!Array.isArray(parsed) || !parsed.length) {
      var legacyV1 = lsGet("wt_lab_compare_v1", []);
      if (Array.isArray(legacyV1) && legacyV1.length) parsed = legacyV1;
    }
    if (Array.isArray(parsed)) state.compareIds = parsed.slice(0, MAX_COMPARE);
  }
  function canonicalizeCompareIds() {
    if (!state.overview || !state.overview.search_index || !state.compareIds.length) return;
    var norm = [], changed = false;
    state.compareIds.forEach(function (raw) {
      var hit = resolveSearchEntry(raw);
      var cid = hit ? hit[0] : String(raw || "").trim();
      if (!cid) { changed = true; return; }
      if (cid !== raw) changed = true;
      if (norm.indexOf(cid) < 0 && norm.length < MAX_COMPARE) norm.push(cid);
      else changed = true;
    });
    if (changed) {
      state.compareIds = norm;
      saveCompareIds();
    }
  }

  /* =====================================================================
     DATA LOADING & GLOBAL ALIAS / ID RESOLUTION
     ===================================================================== */
  function fetchJson(relPath) {
    return fetch(relPath, { credentials: "same-origin" }).then(function (r) {
      if (!r.ok) throw new Error("HTTP " + r.status + " loading " + relPath);
      return r.json();
    });
  }

  function loadOverview() {
    if (state.overview) return Promise.resolve(state.overview);
    return fetchJson("./data/overview.json").then(function (ov) {
      state.overview = ov;
      return ov;
    });
  }

  function loadTrack(track) {
    if (state.tracks[track]) return Promise.resolve(state.tracks[track]);
    return fetchJson("./data/tracks/" + encodeURIComponent(track) + ".json").then(function (doc) {
      state.tracks[track] = doc;
      (doc.models || []).forEach(function (m) {
        state.modelById[m.id] = m;
        if (m.alias) state.modelById[m.alias.toUpperCase()] = m;
        if (m.legacy_id) state.modelById[m.legacy_id.toLowerCase()] = m;
      });
      return doc;
    });
  }

  function loadAllTracks() {
    return loadOverview().then(function (ov) {
      var names = (ov.tracks || []).map(function (t) { return t.track; });
      return Promise.all(names.map(loadTrack)).then(function (docs) {
        state.allLoaded = true;
        var all = [];
        docs.forEach(function (d) { all = all.concat(d.models || []); });
        return all;
      });
    });
  }

  function loadSeries(sid) {
    if (state.series[sid]) return Promise.resolve(state.series[sid]);
    return fetchJson("./data/series/" + encodeURIComponent(sid) + ".json").then(function (doc) {
      state.series[sid] = doc;
      return doc;
    });
  }

  function resolveSearchEntry(query) {
    if (!query || !state.overview || !state.overview.search_index) return null;
    var q = String(query).trim().toLowerCase();
    if (!q) return null;
    var idx = state.overview.search_index;
    var i;
    for (i = 0; i < idx.length; i++) {
      if (idx[i][0].toLowerCase() === q || idx[i][1].toLowerCase() === q) return idx[i];
    }
    var m = q.match(/^(alpha|beta)_(\d+)/);
    if (m) {
      var derived = (m[1] === "beta" ? "b-" : "a-") + String(Number(m[2])).padStart(3, "0");
      for (i = 0; i < idx.length; i++) {
        if (idx[i][1].toLowerCase() === derived) return idx[i];
      }
    }
    for (i = 0; i < idx.length; i++) {
      if (idx[i][0].toLowerCase().indexOf(q) >= 0 || idx[i][1].toLowerCase().indexOf(q) >= 0) return idx[i];
    }
    return null;
  }

  function ensureModel(idOrAlias) {
    var key = String(idOrAlias || "").trim();
    if (!key) return Promise.resolve(null);
    var cached = state.modelById[key] || state.modelById[key.toUpperCase()] || state.modelById[key.toLowerCase()];
    if (cached) return Promise.resolve(cached);
    return loadOverview().then(function () {
      var hit = resolveSearchEntry(key);
      if (!hit) return null;
      return loadTrack(hit[2]).then(function () {
        return state.modelById[hit[0]] || null;
      });
    });
  }

  function syncOpenCompareButtons() {
    document.querySelectorAll("[data-open-cmp-btn]").forEach(function (btn) {
      btn.textContent = "เปิด Compare 9-Panel (" + state.compareIds.length + ")";
    });
  }

  function toggleCompare(sid) {
    var idx = state.compareIds.indexOf(sid);
    if (idx >= 0) {
      state.compareIds.splice(idx, 1);
      saveCompareIds();
      renderNav();
      syncOpenCompareButtons();
      notifyHostState();
      return true;
    }
    if (state.compareIds.length >= MAX_COMPARE) {
      showToast("เลือกเปรียบเทียบได้สูงสุด " + MAX_COMPARE + " โมเดลค่ะ");
      return false;
    }
    state.compareIds.push(sid);
    saveCompareIds();
    renderNav();
    syncOpenCompareButtons();
    notifyHostState();
    return true;
  }

  /* =====================================================================
     HASH ROUTER & BI-DIRECTIONAL PARENT SYNC
     ===================================================================== */
  function ingestCompareParam(rawVal, replaceExisting) {
    if (!rawVal) return;
    var toks = String(rawVal).split(/[\s,;]+/).filter(Boolean);
    if (!toks.length) return;
    if (replaceExisting) state.compareIds = [];
    toks.forEach(function (tok) {
      var hit = resolveSearchEntry(tok);
      var cid = hit ? hit[0] : tok;
      if (state.compareIds.indexOf(cid) < 0 && state.compareIds.length < MAX_COMPARE) {
        state.compareIds.push(cid);
      }
    });
    saveCompareIds();
  }

  function parseHash() {
    var h = (location.hash || "").replace(/^#/, "").trim();
    if (!h) return { view: "overview", track: "gsr", tab: "ranking", date: "", model: "" };
    if (h === "compare" || h.indexOf("compare?") === 0) {
      var qIdx = h.indexOf("?");
      if (qIdx >= 0) {
        var qs = h.slice(qIdx + 1);
        qs.split("&").forEach(function (kv) {
          var p = kv.split("=");
          if (p[0] === "compare" && p[1]) ingestCompareParam(decodeURIComponent(p[1]), false);
        });
      }
      return { view: "compare", track: "gsr", tab: "ranking", date: "", model: "" };
    }
    if (h === "library") return { view: "library", track: "ALL", tab: "ranking", date: "", model: "" };

    var params = {};
    h.split("&").forEach(function (part) {
      var eq = part.indexOf("=");
      if (eq > 0) params[decodeURIComponent(part.slice(0, eq))] = decodeURIComponent(part.slice(eq + 1));
      else if (part) params[decodeURIComponent(part)] = "1";
    });
    if (params.compare && (!params.view || params.view === "compare")) {
      ingestCompareParam(params.compare, h.indexOf("compare=") === 0);
      return { view: "compare", track: "", tab: "", date: "", model: "" };
    }
    if (params.model) return { view: "model", track: "", tab: "", date: "", model: params.model };
    if (params.view === "compare") return { view: "compare", track: "", tab: "", date: "", model: "" };
    if (params.view === "library") return { view: "library", track: params.track || "ALL", tab: "", date: "", model: "" };
    if (params.track) {
      var tab = params.tab || "ranking";
      if (["ranking", "daily", "analytics", "failures"].indexOf(tab) < 0) tab = "ranking";
      return { view: "track", track: params.track.toLowerCase(), tab: tab, date: params.date || "", model: "" };
    }
    return { view: "overview", track: "gsr", tab: "ranking", date: "", model: "" };
  }

  function navigate(hashStr) {
    closeColPicker();
    hideChartTooltip();
    if (location.hash === hashStr) handleRoute();
    else location.hash = hashStr;
  }

  function notifyHostState() {
    if (window.parent && window.parent !== window) {
      try {
        window.parent.postMessage({
          type: "writetime-lab-state",
          view: state.route.view,
          track: state.route.track || "",
          tab: state.route.tab || "",
          hash: location.hash || "#view=overview",
          compareCount: state.compareIds.length,
          totalModels: state.overview && state.overview.totals ? state.overview.totals.models : 0
        }, "*");
      } catch (_e) {}
    }
  }

  function renderNav() {
    var nav = $("navPills");
    if (!nav || !state.overview) return;
    var r = state.route;
    var html = [];
    html.push(
      '<button type="button" class="nav-pill' + (r.view === "overview" ? " active" : "") + '" data-nav="#view=overview">' +
      'Overview</button>'
    );
    html.push(
      '<button type="button" class="nav-pill' + (r.view === "library" ? " active" : "") + '" data-nav="#view=library">' +
      'All Library <span class="pill-cnt">' + fmtNum(state.overview.totals.models, 0) + "</span></button>"
    );
    (state.overview.tracks || []).forEach(function (t) {
      var active = r.view === "track" && r.track === t.track;
      html.push(
        '<button type="button" class="nav-pill' + (active ? " active" : "") + '" data-nav="#track=' + esc(t.track) + '">' +
        '<span class="pill-dot" style="background:' + (TRACK_COLORS[t.track] || "#38bdf8") + '"></span>' +
        esc(TRACK_SHORT[t.track] || t.title) + ' <span class="pill-cnt">' + fmtNum(t.passed, 0) + "</span></button>"
      );
    });
    html.push(
      '<button type="button" class="nav-pill' + (r.view === "compare" ? " active" : "") + '" data-nav="#view=compare">' +
      'Compare 9-Panel <span class="pill-cnt">' + state.compareIds.length + "</span></button>"
    );
    nav.innerHTML = html.join("");

    var meta = $("brandMeta");
    if (meta && state.overview.totals) {
      meta.textContent = fmtNum(state.overview.totals.models, 0) + " Models · " +
        fmtNum(state.overview.totals.passed, 0) + " Pass · Latest " + (state.overview.totals.latest_date || "—");
    }
  }

  /* =====================================================================
     GLOBAL SEARCH AUTOCOMPLETE
     ===================================================================== */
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
          '<div class="search-item" data-full-sid="' + esc(r[0]) + '">' +
          '<div class="search-item-main">' +
          '<div class="search-item-id">' + esc(r[0]) + ' <span class="chip mono">' + esc(r[1]) + "</span></div>" +
          '<div class="search-item-meta">' + esc(r[2].toUpperCase()) + " · " + esc(r[3]) + " · " + esc(r[4]) + "</div>" +
          "</div>" +
          '<div style="display:flex;gap:5px;align-items:center;flex-shrink:0">' +
          '<span class="chip ' + (r[5] ? "pass" : "fail") + '">' + (r[5] ? "PASS" : "FAIL") + "</span>" +
          '<span class="chip mono">' + esc(mLbl) + "</span></div></div>"
        );
      }).join("");
      drop.classList.add("open");
    }

    inp.addEventListener("input", updateDrop);
    inp.addEventListener("focus", updateDrop);
    inp.addEventListener("keydown", function (ev) {
      if (ev.key === "Enter") {
        var hit = resolveSearchEntry(inp.value.trim());
        if (hit) {
          drop.classList.remove("open");
          navigate("#model=" + encodeURIComponent(hit[0]));
        }
      } else if (ev.key === "Escape") {
        drop.classList.remove("open");
      }
    });
    document.addEventListener("click", function (ev) {
      if (!ev.target.closest(".global-search-wrap")) drop.classList.remove("open");
    });
  }

  function sparkSvg(pts, good) {
    if (!pts || pts.length < 2) return '<span class="muted">—</span>';
    var mn = Infinity, mx = -Infinity, i;
    for (i = 0; i < pts.length; i++) {
      if (pts[i] < mn) mn = pts[i];
      if (pts[i] > mx) mx = pts[i];
    }
    var span = mx - mn || 1;
    var w = 76, h = 23, pad = 2, coords = [];
    for (i = 0; i < pts.length; i++) {
      var x = pad + (i / (pts.length - 1)) * (w - pad * 2);
      var y = h - pad - ((pts[i] - mn) / span) * (h - pad * 2);
      coords.push(x.toFixed(1) + "," + y.toFixed(1));
    }
    var stroke = good ? "#22c55e" : "#f43f5e";
    return '<svg class="spark-svg" viewBox="0 0 76 23" aria-hidden="true">' +
      '<polyline fill="none" stroke="' + stroke + '" stroke-width="1.6" points="' + coords.join(" ") + '"/></svg>';
  }

  /* =====================================================================
     SERIES UNPACKING, LOOKBACK WINDOW ZOOM & INTERACTIVE CANVAS CHARTS
     ===================================================================== */
  function themeColors() {
    var light = document.documentElement.classList.contains("light");
    return {
      text: light ? "#334155" : "#9fb2cc",
      grid: light ? "rgba(15,23,42,0.09)" : "rgba(142,161,190,0.13)",
      zero: light ? "rgba(15,23,42,0.32)" : "rgba(237,243,252,0.32)",
      bg: light ? "#ffffff" : "#0c1320",
      pos: light ? "#15803d" : "#22c55e",
      neg: light ? "#be123c" : "#f43f5e",
      accent: light ? "#0284c7" : "#38bdf8",
      gold: light ? "#b45309" : "#f5b942"
    };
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
      var dates = [], eqPct = [], benchPct = [], ddPct = [], dailyRet = [];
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
        source: "alpha",
        dates: dates,
        eqPct: eqPct,
        benchPct: benchPct,
        ddPct: ddPct,
        dailyRet: dailyRet,
        cfUsd: null,
        weekly: null,
        weeks: null,
        inventory: null,
        capital: null
      };
    }
    var bDates = seriesDoc.dates || [];
    var eqArr = (seriesDoc.equity || []).map(Number);
    var ddArr = (seriesDoc.dd || []).map(function (v) { return -Math.abs(Number(v)); });
    var ethArr = (seriesDoc.eth_return || []).map(Number);
    var cfUsd = (seriesDoc.cf || []).map(Number);
    var invArr = (seriesDoc.inventory || []).map(Number);
    var capArr = (seriesDoc.capital || []).map(Number);
    var rawRet = (seriesDoc.daily_returns || []).map(Number);
    var dRet = [];
    if (rawRet.length === bDates.length - 1) {
      dRet = [0].concat(rawRet);
    } else if (rawRet.length === bDates.length) {
      dRet = rawRet;
    } else if (eqArr.length > 1) {
      dRet = [0];
      for (var k = 1; k < eqArr.length; k++) {
        var prevV = 100 + eqArr[k - 1];
        dRet.push(prevV > 1 ? (eqArr[k] - eqArr[k - 1]) / prevV : 0);
      }
    }
    return {
      source: "beta",
      dates: bDates,
      eqPct: eqArr,
      benchPct: ethArr,
      ddPct: ddArr,
      dailyRet: dRet,
      cfUsd: cfUsd,
      weekly: (seriesDoc.weekly || []).map(Number),
      weeks: seriesDoc.weeks || [],
      inventory: invArr,
      capital: capArr
    };
  }

  function sliceUnpacked(u, lookbackId) {
    if (!u || !u.dates || u.dates.length < 2 || !lookbackId || lookbackId === "ALL") return u;
    var n = u.dates.length;
    var i0 = 0;
    if (lookbackId === "YTD") {
      var yr = String(u.dates[n - 1] || "").slice(0, 4);
      for (var i = 0; i < n; i++) {
        if (String(u.dates[i]).slice(0, 4) === yr) { i0 = Math.max(0, i - 1); break; }
      }
    } else {
      var opt = LOOKBACK_OPTS.filter(function (o) { return o.id === lookbackId; })[0];
      var days = opt && opt.days > 0 ? opt.days : 0;
      if (days > 0 && n > days) i0 = n - days;
    }
    if (i0 <= 0) return u;

    var baseEq = 100.0 + (u.eqPct[i0] || 0);
    var baseBench = u.benchPct && u.benchPct.length > i0 ? (100.0 + (u.benchPct[i0] || 0)) : 100.0;
    var baseCf = u.cfUsd && u.cfUsd.length > i0 ? (u.cfUsd[i0] || 0) : 0;

    var rebEq = u.eqPct.slice(i0).map(function (v) { return baseEq > 1e-6 ? (((100.0 + v) / baseEq) - 1.0) * 100.0 : 0; });
    var rebBench = u.benchPct && u.benchPct.length > i0
      ? u.benchPct.slice(i0).map(function (v) { return baseBench > 1e-6 ? (((100.0 + v) / baseBench) - 1.0) * 100.0 : 0; })
      : [];
    var rebCf = u.cfUsd && u.cfUsd.length > i0
      ? u.cfUsd.slice(i0).map(function (v) { return v - baseCf; })
      : null;

    var wkSlice = u.weekly, wksSlice = u.weeks;
    if (u.weekly && u.weekly.length) {
      var approxWks = Math.max(4, Math.ceil((n - i0) / 7));
      if (u.weekly.length > approxWks) {
        wkSlice = u.weekly.slice(u.weekly.length - approxWks);
        wksSlice = (u.weeks || []).slice(Math.max(0, (u.weeks || []).length - approxWks));
      }
    }

    return {
      source: u.source,
      dates: u.dates.slice(i0),
      eqPct: rebEq,
      benchPct: rebBench,
      ddPct: u.ddPct.slice(i0),
      dailyRet: u.dailyRet.slice(i0),
      cfUsd: rebCf,
      weekly: wkSlice,
      weeks: wksSlice,
      inventory: u.inventory ? u.inventory.slice(i0) : null,
      capital: u.capital ? u.capital.slice(i0) : null
    };
  }

  function hideChartTooltip() {
    var tip = $("chartTooltip");
    if (tip) tip.hidden = true;
  }

  function positionTooltip(clientX, clientY, htmlContent) {
    var tip = $("chartTooltip");
    if (!tip) return;
    tip.innerHTML = htmlContent;
    tip.hidden = false;
    var vw = window.innerWidth || 1200;
    var vh = window.innerHeight || 800;
    var rect = tip.getBoundingClientRect();
    var left = clientX + 14;
    var top = clientY - 12;
    if (left + rect.width > vw - 12) left = Math.max(8, clientX - rect.width - 14);
    if (top + rect.height > vh - 12) top = Math.max(8, vh - rect.height - 12);
    tip.style.left = left + "px";
    tip.style.top = top + "px";
  }

  function prepCanvas(canvas) {
    if (!canvas) return null;
    var rect = canvas.getBoundingClientRect();
    var w = Math.max(220, Math.floor(rect.width || 420));
    var h = Math.max(120, Math.floor(rect.height || 200));
    var dpr = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = Math.floor(w * dpr);
    canvas.height = Math.floor(h * dpr);
    var ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    return { ctx: ctx, w: w, h: h, dpr: dpr };
  }

  function formatAxisVal(v, opts) {
    opts = opts || {};
    var dec = opts.yDigits != null ? opts.yDigits : (Math.abs(v) >= 100 ? 0 : 1);
    if (opts.yPrefix === "$") return fmtUsd(v, dec);
    return v.toFixed(dec) + (opts.ySuffix != null ? opts.ySuffix : "%");
  }

  function drawMultiLineChart(canvas, seriesList, xLabels, opts) {
    opts = opts || {};
    var p = prepCanvas(canvas);
    if (!p) return;
    var ctx = p.ctx, w = p.w, h = p.h;
    var tc = themeColors();
    var pad = { l: 54, r: 16, t: 12, b: 24 };
    var pw = w - pad.l - pad.r;
    var ph = h - pad.t - pad.b;

    var mn = Infinity, mx = -Infinity, maxLen = 0;
    (seriesList || []).forEach(function (s) {
      var vals = s.values || [];
      if (vals.length > maxLen) maxLen = vals.length;
      for (var i = 0; i < vals.length; i++) {
        if (vals[i] != null && isFinite(vals[i])) {
          if (vals[i] < mn) mn = vals[i];
          if (vals[i] > mx) mx = vals[i];
        }
      }
    });
    if (opts.gateLine != null && isFinite(opts.gateLine)) {
      mn = Math.min(mn, opts.gateLine);
      mx = Math.max(mx, opts.gateLine);
    }
    if (!isFinite(mn) || maxLen < 2) {
      ctx.fillStyle = tc.text;
      ctx.font = "12px sans-serif";
      ctx.fillText(opts.emptyText || "ไม่มีข้อมูลซีรีส์ในช่วงนี้", pad.l, pad.t + 26);
      canvas._hoverCleanup && canvas._hoverCleanup();
      return;
    }
    if (opts.includeZero !== false) { mn = Math.min(mn, 0); mx = Math.max(mx, 0); }
    var span = mx - mn;
    if (span < 1e-6) { mn -= 1; mx += 1; span = 2; }
    else { mn -= span * 0.06; mx += span * 0.06; span = mx - mn; }

    var toY = function (v) { return pad.t + ph - ((v - mn) / span) * ph; };
    var toX = function (i, len) { return pad.l + (i / Math.max(1, len - 1)) * pw; };

    function renderBase(hoverIdx) {
      ctx.clearRect(0, 0, w, h);
      ctx.strokeStyle = tc.grid;
      ctx.lineWidth = 1;
      ctx.fillStyle = tc.text;
      ctx.font = "10.5px monospace";
      ctx.textAlign = "right";
      for (var g = 0; g <= 4; g++) {
        var yv = mn + (g / 4) * span;
        var yy = toY(yv);
        ctx.beginPath(); ctx.moveTo(pad.l, yy); ctx.lineTo(w - pad.r, yy); ctx.stroke();
        ctx.fillText(formatAxisVal(yv, opts), pad.l - 5, yy + 3.5);
      }

      if (mn <= 0 && mx >= 0) {
        var zy = toY(0);
        ctx.strokeStyle = tc.zero;
        ctx.setLineDash([4, 3]);
        ctx.beginPath(); ctx.moveTo(pad.l, zy); ctx.lineTo(w - pad.r, zy); ctx.stroke();
        ctx.setLineDash([]);
      }

      if (opts.gateLine != null && isFinite(opts.gateLine) && opts.gateLine >= mn && opts.gateLine <= mx) {
        var gy = toY(opts.gateLine);
        ctx.save();
        ctx.strokeStyle = tc.neg;
        ctx.lineWidth = 1.2;
        ctx.setLineDash([5, 4]);
        ctx.beginPath(); ctx.moveTo(pad.l, gy); ctx.lineTo(w - pad.r, gy); ctx.stroke();
        ctx.fillStyle = tc.neg;
        ctx.textAlign = "left";
        ctx.fillText(opts.gateLabel || ("Gate " + formatAxisVal(opts.gateLine, opts)), pad.l + 4, Math.max(pad.t + 10, gy - 4));
        ctx.restore();
      }

      if (xLabels && xLabels.length >= 2) {
        ctx.fillStyle = tc.text;
        var ticks = Math.min(w < 380 ? 3 : 5, xLabels.length);
        for (var t = 0; t < ticks; t++) {
          var idx = Math.round((t / Math.max(1, ticks - 1)) * (xLabels.length - 1));
          var xx = toX(idx, xLabels.length);
          ctx.textAlign = t === 0 ? "left" : (t === ticks - 1 ? "right" : "center");
          ctx.fillText(String(xLabels[idx] || "").slice(0, 10), xx, h - 6);
        }
      }

      seriesList.forEach(function (s) {
        var vals = s.values || [];
        if (vals.length < 2) return;
        ctx.save();
        ctx.strokeStyle = s.color || tc.accent;
        ctx.lineWidth = s.width || 1.8;
        if (s.dash) ctx.setLineDash(s.dash);
        ctx.beginPath();
        var started = false, firstI = 0, lastI = 0;
        for (var i = 0; i < vals.length; i++) {
          if (vals[i] == null || !isFinite(vals[i])) continue;
          var x = toX(i, vals.length);
          var y = toY(vals[i]);
          if (!started) { ctx.moveTo(x, y); started = true; firstI = i; }
          else ctx.lineTo(x, y);
          lastI = i;
        }
        ctx.stroke();
        if (s.fill && started) {
          ctx.setLineDash([]);
          ctx.lineTo(toX(lastI, vals.length), toY(0));
          ctx.lineTo(toX(firstI, vals.length), toY(0));
          ctx.closePath();
          ctx.fillStyle = s.fill;
          ctx.fill();
        }
        ctx.restore();
      });

      if (hoverIdx != null && hoverIdx >= 0 && hoverIdx < maxLen) {
        var hx = toX(hoverIdx, maxLen);
        ctx.save();
        ctx.strokeStyle = tc.accent;
        ctx.lineWidth = 1;
        ctx.setLineDash([3, 3]);
        ctx.beginPath(); ctx.moveTo(hx, pad.t); ctx.lineTo(hx, pad.t + ph); ctx.stroke();
        ctx.setLineDash([]);
        seriesList.forEach(function (s) {
          var vals = s.values || [];
          var si = vals.length === maxLen ? hoverIdx : Math.round((hoverIdx / Math.max(1, maxLen - 1)) * Math.max(0, vals.length - 1));
          var v = vals[si];
          if (v != null && isFinite(v)) {
            ctx.fillStyle = s.color || tc.accent;
            ctx.beginPath();
            ctx.arc(toX(si, vals.length), toY(v), 3.3, 0, Math.PI * 2);
            ctx.fill();
          }
        });
        ctx.restore();
      }
    }

    renderBase(null);

    if (canvas._hoverCleanup) canvas._hoverCleanup();
    var onMove = function (ev) {
      var r = canvas.getBoundingClientRect();
      var mxPx = ev.clientX - r.left;
      if (mxPx < pad.l - 4 || mxPx > w - pad.r + 4) {
        renderBase(null);
        hideChartTooltip();
        return;
      }
      var frac = Math.max(0, Math.min(1, (mxPx - pad.l) / Math.max(1, pw)));
      var idx = Math.round(frac * (maxLen - 1));
      renderBase(idx);

      var dateLbl = xLabels && xLabels.length
        ? xLabels[Math.min(xLabels.length - 1, Math.round(frac * (xLabels.length - 1)))]
        : ("Bar " + (idx + 1));
      var rows = [];
      seriesList.forEach(function (s) {
        var vals = s.values || [];
        if (!vals.length) return;
        var si = vals.length === maxLen ? idx : Math.round(frac * (vals.length - 1));
        var v = vals[si];
        if (v != null && isFinite(v)) rows.push({ label: s.label, color: s.color || tc.accent, v: v });
      });
      rows.sort(function (a, b) { return b.v - a.v; });
      var html = '<div class="ct-head">' + esc(dateLbl) + "</div>" +
        rows.slice(0, 12).map(function (rw) {
          var dec = opts.tooltipDigits != null ? opts.tooltipDigits : 2;
          var txt = opts.yPrefix === "$" ? fmtUsd(rw.v, dec, true) : (rw.v.toFixed(dec) + (opts.ySuffix != null ? opts.ySuffix : "%"));
          return '<div class="ct-row"><span><span class="leg-sw" style="display:inline-block;margin-right:5px;background:' + rw.color + '"></span>' + esc(rw.label) + "</span><b>" + esc(txt) + "</b></div>";
        }).join("");
      positionTooltip(ev.clientX, ev.clientY, html);
    };
    var onLeave = function () {
      renderBase(null);
      hideChartTooltip();
    };
    canvas.addEventListener("mousemove", onMove);
    canvas.addEventListener("mouseleave", onLeave);
    canvas._hoverCleanup = function () {
      canvas.removeEventListener("mousemove", onMove);
      canvas.removeEventListener("mouseleave", onLeave);
    };
  }

  /* Multi-Model Paired / Single Horizontal or Vertical Bar Comparison with Tooltip */
  function drawMetricBarsChart(canvas, labels, barGroups, opts) {
    opts = opts || {};
    var p = prepCanvas(canvas);
    if (!p) return;
    var ctx = p.ctx, w = p.w, h = p.h;
    var tc = themeColors();
    if (!labels || !labels.length || !barGroups || !barGroups.length) {
      ctx.fillStyle = tc.text;
      ctx.font = "12px sans-serif";
      ctx.fillText("ไม่มีข้อมูล", 36, 36);
      return;
    }

    if (opts.horizontal) {
      var pad = { l: opts.leftPad || 88, r: 48, t: 10, b: 20 };
      var pw = w - pad.l - pad.r;
      var ph = h - pad.t - pad.b;
      var mn = 0, mx = 0;
      barGroups.forEach(function (g) {
        (g.values || []).forEach(function (v) {
          if (isFin(v)) {
            if (v < mn) mn = Number(v);
            if (v > mx) mx = Number(v);
          }
        });
      });
      if (opts.stacked) {
        mx = 1;
        for (var sIdx = 0; sIdx < labels.length; sIdx++) {
          var sumV = 0;
          barGroups.forEach(function (g) { sumV += Number(g.values[sIdx] || 0); });
          if (sumV > mx) mx = sumV;
        }
        mn = 0;
      }
      var span = (mx - mn) || 1;
      var xZero = pad.l + ((0 - mn) / span) * pw;
      ctx.strokeStyle = tc.zero;
      ctx.beginPath(); ctx.moveTo(xZero, pad.t); ctx.lineTo(xZero, pad.t + ph); ctx.stroke();

      var rowH = ph / labels.length;
      ctx.font = "10.5px monospace";
      for (var i = 0; i < labels.length; i++) {
        var yTop = pad.t + i * rowH;
        ctx.fillStyle = tc.text;
        ctx.textAlign = "right";
        ctx.fillText(String(labels[i]).slice(0, 14), pad.l - 6, yTop + rowH * 0.62);

        if (opts.stacked) {
          var bh = Math.max(5, Math.min(16, rowH * 0.66));
          var by = yTop + (rowH - bh) / 2;
          var curX = pad.l, totS = 0;
          barGroups.forEach(function (g) {
            var val = Math.max(0, Number(g.values[i] || 0));
            totS += val;
            var bw = (val / span) * pw;
            ctx.fillStyle = g.color || tc.pos;
            ctx.fillRect(curX, by, bw, bh);
            curX += bw;
          });
          ctx.fillStyle = tc.text;
          ctx.textAlign = "left";
          ctx.fillText(fmtNum(barGroups[0].values[i] || 0, 0) + "/" + fmtNum(totS, 0), curX + 5, by + bh * 0.8);
        } else {
          var gCnt = barGroups.length;
          var bandH = Math.max(4, Math.min(15, (rowH * 0.76) / gCnt));
          var startY = yTop + (rowH - bandH * gCnt) / 2;
          for (var gIdx = 0; gIdx < gCnt; gIdx++) {
            var gObj = barGroups[gIdx];
            var v = Number(gObj.values[i] || 0);
            var vx = pad.l + ((v - mn) / span) * pw;
            var bx = Math.min(xZero, vx);
            var bw2 = Math.max(1.5, Math.abs(vx - xZero));
            ctx.fillStyle = gObj.colors ? gObj.colors[i] : (gObj.color || (v >= 0 ? tc.pos : tc.neg));
            ctx.fillRect(bx, startY + gIdx * bandH, bw2, Math.max(2, bandH - 1));
            if (gCnt === 1 || labels.length <= 7) {
              ctx.fillStyle = tc.text;
              ctx.textAlign = "left";
              var vTxt = opts.yPrefix === "$" ? fmtUsd(v, 0, true) : fmtNum(v, opts.digits != null ? opts.digits : 2) + (opts.ySuffix || "");
              ctx.fillText(vTxt, Math.max(xZero, vx) + 4, startY + gIdx * bandH + bandH * 0.85);
            }
          }
        }
      }
      return;
    }

    // Vertical grouped/single bars (e.g. Weekly CF, Monthly Returns)
    var padV = { l: 48, r: 14, t: 12, b: 24 };
    var pwV = w - padV.l - padV.r;
    var phV = h - padV.t - padV.b;
    var mnV = 0, mxV = 0;
    barGroups.forEach(function (g) {
      (g.values || []).forEach(function (v) {
        if (isFin(v)) {
          if (v < mnV) mnV = Number(v);
          if (v > mxV) mxV = Number(v);
        }
      });
    });
    if (opts.meanLine != null && isFin(opts.meanLine)) {
      mnV = Math.min(mnV, opts.meanLine);
      mxV = Math.max(mxV, opts.meanLine);
    }
    var spanV = (mxV - mnV) || 1;
    var toYV = function (v) { return padV.t + phV - ((v - mnV) / spanV) * phV; };

    ctx.strokeStyle = tc.grid;
    ctx.fillStyle = tc.text;
    ctx.font = "10.5px monospace";
    ctx.textAlign = "right";
    for (var yg = 0; yg <= 3; yg++) {
      var yVal = mnV + (yg / 3) * spanV;
      var yy = toYV(yVal);
      ctx.beginPath(); ctx.moveTo(padV.l, yy); ctx.lineTo(w - padV.r, yy); ctx.stroke();
      ctx.fillText(formatAxisVal(yVal, opts), padV.l - 5, yy + 3.5);
    }

    var zyV = toYV(0);
    ctx.strokeStyle = tc.zero;
    ctx.beginPath(); ctx.moveTo(padV.l, zyV); ctx.lineTo(w - padV.r, zyV); ctx.stroke();

    var nCols = labels.length;
    var colW = pwV / nCols;
    var gCount = barGroups.length;
    var groupW = colW * 0.78;
    var barW = Math.max(1.2, groupW / gCount);

    for (var c = 0; c < nCols; c++) {
      var gx0 = padV.l + c * colW + (colW - groupW) / 2;
      for (var gi = 0; gi < gCount; gi++) {
        var grp = barGroups[gi];
        var val2 = Number((grp.values || [])[c] || 0);
        var yPos = toYV(val2);
        ctx.fillStyle = grp.color || (val2 >= 0 ? tc.pos : tc.neg);
        ctx.fillRect(gx0 + gi * barW, Math.min(zyV, yPos), Math.max(1, barW - (gCount > 1 ? 0.6 : 0)), Math.max(1, Math.abs(yPos - zyV)));
      }
    }

    if (opts.meanLine != null && isFin(opts.meanLine)) {
      var my = toYV(opts.meanLine);
      ctx.save();
      ctx.strokeStyle = tc.gold;
      ctx.setLineDash([4, 3]);
      ctx.beginPath(); ctx.moveTo(padV.l, my); ctx.lineTo(w - padV.r, my); ctx.stroke();
      ctx.restore();
    }

    ctx.fillStyle = tc.text;
    ctx.textAlign = "center";
    var step = Math.max(1, Math.ceil(nCols / 6));
    for (var q = 0; q < nCols; q += step) {
      ctx.fillText(String(labels[q]).slice(0, 7), padV.l + q * colW + colW / 2, h - 6);
    }

    if (canvas._hoverCleanup) canvas._hoverCleanup();
    var onMoveV = function (ev) {
      var r = canvas.getBoundingClientRect();
      var mxPx = ev.clientX - r.left;
      if (mxPx < padV.l || mxPx > w - padV.r) { hideChartTooltip(); return; }
      var cIdx = Math.min(nCols - 1, Math.max(0, Math.floor(((mxPx - padV.l) / pwV) * nCols)));
      var rowsHtml = barGroups.map(function (grp) {
        var v = Number((grp.values || [])[cIdx] || 0);
        var txt = opts.yPrefix === "$" ? fmtUsd(v, 2, true) : (v.toFixed(2) + (opts.ySuffix != null ? opts.ySuffix : "%"));
        return '<div class="ct-row"><span><span class="leg-sw" style="display:inline-block;margin-right:5px;background:' + (grp.color || tc.pos) + '"></span>' + esc(grp.label || "Value") + "</span><b>" + esc(txt) + "</b></div>";
      }).join("");
      positionTooltip(ev.clientX, ev.clientY, '<div class="ct-head">' + esc(labels[cIdx]) + "</div>" + rowsHtml);
    };
    canvas.addEventListener("mousemove", onMoveV);
    canvas.addEventListener("mouseleave", hideChartTooltip);
    canvas._hoverCleanup = function () {
      canvas.removeEventListener("mousemove", onMoveV);
      canvas.removeEventListener("mouseleave", hideChartTooltip);
    };
  }

  function drawScatterChart(canvas, models, track, highlightMap) {
    var p = prepCanvas(canvas);
    if (!p) return;
    var ctx = p.ctx, w = p.w, h = p.h;
    var tc = themeColors();
    var pad = { l: 50, r: 16, t: 12, b: 26 };
    var pw = w - pad.l - pad.r;
    var ph = h - pad.t - pad.b;

    var pts = (models || []).map(function (m, idx) {
      var yVal = track === "grid"
        ? (Number(m.avg_weekly_cf_usd) || 0)
        : (highlightMap ? (Number(m.return_pct) || 0) : Math.max(-3, Math.min(6, Number(m.sharpe) || 0)));
      return {
        m: m,
        x: Math.min(100, Math.max(0, Number(m.max_drawdown_pct) || 0)),
        y: yVal,
        pass: m.gate_status === "PASS",
        color: highlightMap && highlightMap[m.id] ? highlightMap[m.id] : null,
        idx: idx
      };
    });
    if (!pts.length) return;

    var xMax = Math.max(15, pts.reduce(function (a, b) { return Math.max(a, b.x); }, 0) * 1.08);
    var yMin = pts.reduce(function (a, b) { return Math.min(a, b.y); }, 0);
    var yMax = pts.reduce(function (a, b) { return Math.max(a, b.y); }, 1);
    var ySpan = (yMax - yMin) || 1;
    yMin -= ySpan * 0.06; yMax += ySpan * 0.08; ySpan = yMax - yMin;

    ctx.strokeStyle = tc.grid;
    ctx.fillStyle = tc.text;
    ctx.font = "10.5px monospace";
    for (var g = 0; g <= 4; g++) {
      var yv = yMin + (g / 4) * ySpan;
      var yy = pad.t + ph - ((yv - yMin) / ySpan) * ph;
      ctx.beginPath(); ctx.moveTo(pad.l, yy); ctx.lineTo(w - pad.r, yy); ctx.stroke();
      ctx.textAlign = "right";
      ctx.fillText(track === "grid" ? ("$" + yv.toFixed(0)) : (highlightMap ? yv.toFixed(0) + "%" : yv.toFixed(1)), pad.l - 5, yy + 3);
    }
    ctx.textAlign = "center";
    for (var xg = 0; xg <= 4; xg++) {
      var xv = (xg / 4) * xMax;
      var xx = pad.l + (xv / xMax) * pw;
      ctx.fillText(xv.toFixed(0) + "%", xx, h - 6);
    }

    pts.forEach(function (pt) {
      var px = pad.l + (pt.x / xMax) * pw;
      var py = pad.t + ph - ((pt.y - yMin) / ySpan) * ph;
      pt.px = px; pt.py = py;
      ctx.fillStyle = pt.color || (pt.pass ? "rgba(34,197,94,0.82)" : "rgba(244,63,94,0.35)");
      ctx.beginPath();
      ctx.arc(px, py, pt.color ? 5.2 : (pt.pass ? 3.2 : 2.4), 0, Math.PI * 2);
      ctx.fill();
    });

    if (canvas._hoverCleanup) canvas._hoverCleanup();
    var onMoveS = function (ev) {
      var r = canvas.getBoundingClientRect();
      var mx = ev.clientX - r.left, my = ev.clientY - r.top;
      var best = null, bestD = 196;
      for (var i = 0; i < pts.length; i++) {
        var dx = pts[i].px - mx, dy = pts[i].py - my;
        var d2 = dx * dx + dy * dy;
        if (d2 < bestD) { bestD = d2; best = pts[i]; }
      }
      if (!best) { hideChartTooltip(); return; }
      var m = best.m;
      positionTooltip(ev.clientX, ev.clientY,
        '<div class="ct-head">' + esc(m.id) + " (" + esc(m.alias) + ")</div>" +
        '<div class="ct-row"><span>Max DD</span><b>-' + fmtNum(m.max_drawdown_pct, 2) + "%</b></div>" +
        '<div class="ct-row"><span>' + (track === "grid" ? "CF/Week" : "Return / SR") + "</span><b>" +
        (track === "grid" ? fmtUsd(m.avg_weekly_cf_usd, 1) + "/wk" : (fmtPct(m.return_pct, 1, true) + " · SR " + fmtNum(m.sharpe, 2))) + "</b></div>"
      );
    };
    canvas.addEventListener("mousemove", onMoveS);
    canvas.addEventListener("mouseleave", hideChartTooltip);
    canvas._hoverCleanup = function () {
      canvas.removeEventListener("mousemove", onMoveS);
      canvas.removeEventListener("mouseleave", hideChartTooltip);
    };
  }

  function pearsonCorr(a, b) {
    var n = Math.min(a.length, b.length);
    if (n < 5) return 0;
    var ma = 0, mb = 0, i;
    for (i = 0; i < n; i++) { ma += a[i]; mb += b[i]; }
    ma /= n; mb /= n;
    var num = 0, da = 0, db = 0;
    for (i = 0; i < n; i++) {
      var xa = a[i] - ma, xb = b[i] - mb;
      num += xa * xb; da += xa * xa; db += xb * xb;
    }
    var den = Math.sqrt(da * db);
    return den > 1e-12 ? (num / den) : 0;
  }

  /* =====================================================================
     FULL 9-PANEL INTERACTIVE DASHBOARD DECK (TRACKS, DAILY & COMPARE)
     ===================================================================== */
  function buildDeckShellHtml(deckKey, title, models, opts) {
    opts = opts || {};
    var dk = getDeckState(deckKey);
    var removable = !!opts.removable;
    var allowPortfolio = !!opts.allowPortfolio;

    var modeBtns = [
      { id: "9panel", label: "▦ 9-Panel เต็ม" },
      { id: "2chart", label: "◫ 2 กราฟหลัก" },
      { id: "collapsed", label: "▴ พับเก็บกราฟ" }
    ].map(function (m) {
      return '<button type="button" class="seg-pill' + (dk.mode === m.id ? " active" : "") + '" data-deck-mode="' + esc(deckKey) + ":" + m.id + '">' + m.label + "</button>";
    }).join("");

    var lbBtns = LOOKBACK_OPTS.map(function (o) {
      return '<button type="button" class="seg-pill' + (dk.lookback === o.id ? " active" : "") + '" data-deck-lb="' + esc(deckKey) + ":" + o.id + '">' + o.label + "</button>";
    }).join("");

    var visCnt = 0;
    var pillsHtml = models.map(function (m, idx) {
      var col = PALETTE[idx % PALETTE.length];
      var isOff = dk.soloId ? (dk.soloId !== m.id) : !!dk.hidden[m.id];
      if (!isOff) visCnt++;
      var soloCls = dk.soloId === m.id ? " solo-on" : "";
      return (
        '<span class="mpill-wrap' + (isOff ? " off" : "") + '">' +
        '<button type="button" class="mpill-main" data-deck-toggle="' + esc(deckKey) + ":" + esc(m.id) + '" title="คลิกเพื่อ ซ่อน / แสดง เส้น ' + esc(m.id) + '">' +
        '<span class="mpill-dot" style="background:' + col + '"></span>' +
        '<span class="mpill-lbl">' + esc(m.alias || m.id) + '</span> <span class="muted" style="font-weight:400">' + esc(m.id) + "</span></button>" +
        '<button type="button" class="mpill-sub' + soloCls + '" data-deck-solo="' + esc(deckKey) + ":" + esc(m.id) + '" title="ดูเฉพาะโมเดลนี้ตัวเดียว (Solo)">Solo</button>' +
        (removable
          ? ('<button type="button" class="mpill-sub rm" data-rm-cmp="' + esc(m.id) + '" title="นำออกจาก Compare">×</button>')
          : "") +
        "</span>"
      );
    }).join("");

    return (
      '<section class="deck-shell" id="deck_' + esc(deckKey) + '">' +
      '<div class="deck-toolbar">' +
      '<div class="deck-title-group">' +
      '<h2 class="deck-title">' + esc(title) + '</h2>' +
      '<span class="chip mono">แสดง ' + visCnt + " / " + models.length + " โมเดล</span>" +
      "</div>" +
      '<div class="deck-controls">' +
      (dk.mode !== "collapsed"
        ? ('<div class="seg-pills" title="ซูมช่วงเวลา">' + lbBtns + "</div>" +
           '<button type="button" class="btn xs' + (dk.showBench ? " active" : "") + '" data-deck-bench="' + esc(deckKey) + '">Benchmark</button>' +
           (allowPortfolio && models.length >= 2
             ? ('<button type="button" class="btn xs' + (dk.showPortfolio ? " active" : "") + '" data-deck-port="' + esc(deckKey) + '">พอร์ตรวม EW</button>')
             : ""))
        : "") +
      '<div class="seg-pills">' + modeBtns + "</div>" +
      "</div></div>" +
      (dk.mode !== "collapsed" && models.length
        ? ('<div class="model-pills-bar">' +
           '<span class="ctrl-lbl" style="margin-right:2px">คลิกเปิด-ปิดเส้น:</span>' +
           pillsHtml +
           '<div style="margin-left:auto;display:flex;gap:4px">' +
           '<button type="button" class="btn xs" data-deck-all="' + esc(deckKey) + ':show">แสดงทั้งหมด</button>' +
           (models.length > 3 ? ('<button type="button" class="btn xs" data-deck-all="' + esc(deckKey) + ':top3">เฉพาะ Top 3</button>') : "") +
           "</div></div>" +
           '<div id="deckBody_' + esc(deckKey) + '"><div class="panel-body muted">กำลังโหลดซีรีส์รายวัน...</div></div>')
        : "") +
      "</section>"
    );
  }

  function hydrateNinePanelDeck(deckKey, trackMode, models, opts) {
    opts = opts || {};
    var dk = getDeckState(deckKey);
    if (dk.mode === "collapsed" || !models.length) return;
    var host = $("deckBody_" + deckKey);
    if (!host) return;

    var colorById = {};
    models.forEach(function (m, i) { colorById[m.id] = PALETTE[i % PALETTE.length]; });

    var visibleModels = models.filter(function (m) {
      return dk.soloId ? (dk.soloId === m.id) : !dk.hidden[m.id];
    });
    if (!visibleModels.length) {
      host.innerHTML = '<div class="empty-state" style="margin:10px">ซ่อนเส้นโมเดลไว้ทั้งหมด — คลิกที่ปุ่มชื่อโมเดลด้านบนหรือกด "แสดงทั้งหมด" เพื่อเปิดกราฟค่ะ</div>';
      return;
    }

    var isGridDeck = trackMode === "grid" || visibleModels.every(function (m) { return m.track === "grid"; });

    Promise.all(visibleModels.map(function (m) {
      if (!m.has_series) return Promise.resolve({ m: m, u: null });
      return loadSeries(m.id)
        .then(function (sdoc) { return { m: m, u: sliceUnpacked(unpackSeries(sdoc, m), dk.lookback) }; })
        .catch(function () { return { m: m, u: null }; });
    })).then(function (loaded) {
      var curHost = $("deckBody_" + deckKey);
      if (!curHost) return;
      var withSer = loaded.filter(function (x) { return x.u && x.u.dates && x.u.dates.length > 1; });

      // Align daily dates across visible models
      var dateMap = {};
      var retMaps = withSer.map(function (it) {
        var mp = {};
        for (var i = 0; i < it.u.dates.length; i++) {
          dateMap[it.u.dates[i]] = 1;
          mp[it.u.dates[i]] = it.u.dailyRet[i] || 0;
        }
        return mp;
      });
      var allDates = Object.keys(dateMap).sort();

      // Build Equal-Weight Portfolio if Compare Lab
      var portEq = [], portDd = [], pRetTotal = 0, pMaxDd = 0, pSharpe = 0;
      if (opts.allowPortfolio && withSer.length >= 2 && allDates.length > 1) {
        var pEq = 1.0, pPk = 1.0, portRets = [];
        for (var d = 0; d < allDates.length; d++) {
          var avgR = 0;
          for (var j = 0; j < withSer.length; j++) avgR += (retMaps[j][allDates[d]] || 0);
          avgR /= withSer.length;
          portRets.push(avgR);
          pEq *= Math.max(1e-6, 1.0 + avgR);
          if (pEq > pPk) pPk = pEq;
          portEq.push((pEq - 1.0) * 100.0);
          portDd.push(((pEq / pPk) - 1.0) * 100.0);
        }
        pRetTotal = portEq[portEq.length - 1] || 0;
        pMaxDd = Math.abs(Math.min.apply(null, portDd));
        var pm = portRets.reduce(function (a, b) { return a + b; }, 0) / portRets.length;
        var pv = portRets.reduce(function (a, b) { return a + (b - pm) * (b - pm); }, 0) / Math.max(1, portRets.length - 1);
        pSharpe = pv > 1e-12 ? (pm / Math.sqrt(pv)) * Math.sqrt(252) : 0;
      }

      // Compute Correlation Matrix across visible models
      var alignedRets = withSer.map(function (_, idx) {
        return allDates.map(function (dt) { return retMaps[idx][dt] || 0; });
      });
      var corrSum = 0, corrCnt = 0;
      var corrTableHtml = '<div class="muted" style="padding:12px">เลือกแสดงอย่างน้อย 2 โมเดลที่มีซีรีส์รายวันเพื่อคำนวณ Correlation</div>';
      if (withSer.length >= 2) {
        var cRows = withSer.map(function (itA, i) {
          var tds = withSer.map(function (itB, j) {
            var c = i === j ? 1.0 : pearsonCorr(alignedRets[i], alignedRets[j]);
            if (i < j) { corrSum += c; corrCnt++; }
            var bg = i === j
              ? "var(--surface-2)"
              : (c >= 0 ? ("rgba(56,189,248," + (0.06 + Math.min(0.55, Math.abs(c) * 0.55)).toFixed(2) + ")")
                        : ("rgba(251,146,60," + (0.08 + Math.min(0.55, Math.abs(c) * 0.55)).toFixed(2) + ")"));
            return '<td style="background:' + bg + '" title="' + esc((itA.m.alias || itA.m.id) + " vs " + (itB.m.alias || itB.m.id)) + '">' + c.toFixed(2) + "</td>";
          }).join("");
          return "<tr><th>" + esc(itA.m.alias || itA.m.id) + "</th>" + tds + "</tr>";
        }).join("");
        corrTableHtml = '<div class="table-scroll"><table class="corr-table"><thead><tr><th>Model</th>' +
          withSer.map(function (it) { return "<th>" + esc(it.m.alias || it.m.id) + "</th>"; }).join("") +
          "</tr></thead><tbody>" + cRows + "</tbody></table></div>";
      }
      var avgCorr = corrCnt ? (corrSum / corrCnt) : 0;
      if (opts.onPortfolioStats) {
        opts.onPortfolioStats({ count: withSer.length, ret: pRetTotal, dd: pMaxDd, sharpe: pSharpe, avgCorr: avgCorr });
      }

      var pfx = "cv_" + deckKey + "_";
      if (dk.mode === "2chart") {
        curHost.innerHTML =
          '<div class="nine-grid two-col">' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">01</span>' + (isGridDeck ? "Equity Returns vs ETH (%)" : "Equity Return vs Benchmark (%)") + '</h3><span class="chart-sub">' + esc(dk.lookback) + "</span></div>" +
          '<div class="chart-canvas-wrap tall"><canvas id="' + pfx + 'eq"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">02</span>' + (isGridDeck ? "Accumulated Realized CF ($)" : "Underwater Drawdown (%)") + '</h3><span class="chart-sub">ชี้เมาส์เพื่อดูค่ารายวัน</span></div>' +
          '<div class="chart-canvas-wrap tall"><canvas id="' + pfx + 'sub"></canvas></div></div>' +
          "</div>";

        var eqLines2 = withSer.map(function (it) {
          return { label: it.m.alias || it.m.id, values: it.u.eqPct, color: colorById[it.m.id], width: 1.9 };
        });
        if (dk.showBench && withSer[0] && withSer[0].u.benchPct && withSer[0].u.benchPct.length) {
          eqLines2.push({ label: isGridDeck ? "ETH Buy&Hold" : "Benchmark", values: withSer[0].u.benchPct, color: "#94a3b8", width: 1.3, dash: [4, 4] });
        }
        if (opts.allowPortfolio && dk.showPortfolio && portEq.length) {
          eqLines2.push({ label: "EW Portfolio", values: portEq, color: "#ffffff", width: 2.5, dash: [6, 3] });
        }
        var refDates = withSer[0] ? withSer[0].u.dates : allDates;
        drawMultiLineChart($(pfx + "eq"), eqLines2, refDates, { ySuffix: "%" });
        if (isGridDeck) {
          var cfLines2 = withSer.filter(function (it) { return it.u.cfUsd && it.u.cfUsd.length; }).map(function (it) {
            return { label: it.m.alias || it.m.id, values: it.u.cfUsd, color: colorById[it.m.id], width: 1.9 };
          });
          drawMultiLineChart($(pfx + "sub"), cfLines2, refDates, { yPrefix: "$", yDigits: 0, tooltipDigits: 2 });
        } else {
          var ddLines2 = withSer.map(function (it) {
            return { label: it.m.alias || it.m.id, values: it.u.ddPct, color: colorById[it.m.id], width: 1.7 };
          });
          drawMultiLineChart($(pfx + "sub"), ddLines2, refDates, { ySuffix: "%", gateLine: trackMode === "gsr" ? -35 : -50 });
        }
        return;
      }

      // FULL 9-PANEL MODE
      if (isGridDeck) {
        curHost.innerHTML =
          '<div class="nine-grid">' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">01</span>Weekly Realized CF</h3><span class="chart-sub">USDT/สัปดาห์ · เส้นประค่าเฉลี่ย</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p1"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">02</span>Accumulated Realized CF</h3><span class="chart-sub">USDT · เฉพาะไม้ที่ปิดรับรู้แล้ว</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p2"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">03</span>Equity Returns vs ETH</h3><span class="chart-sub">% · รวมสถานะค้าง (MTM)</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p3"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">04</span>Max Drawdown %</h3><span class="chart-sub">Underwater DD · เกณฑ์ 40%</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p4"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">05</span>Remaining Inventory</h3><span class="chart-sub">ETH ค้างมือรายวัน</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p5"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">06</span>Capital Utilization</h3><span class="chart-sub">USDT · เงินจมเทียบทุน $10,000</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p6"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">07</span>Executed Trading Volume</h3><span class="chart-sub">Buy ETH (เขียว) vs Sell ETH (ฟ้า)</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p7"></canvas></div></div>' +
          '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">08</span>Beta &amp; Correlation vs ETH</h3><span class="chart-sub">Beta (ฟ้า) · Corr (ทอง)</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'p8"></canvas></div></div>' +
          '<div class="chart-box' + (withSer.length > 7 ? " span-full" : "") + '"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">09</span>Daily Return Correlation</h3><span class="chart-sub">Pearson · ฟ้า = บวก · ส้ม = สวนทาง</span></div>' + corrTableHtml + "</div>" +
          "</div>";

        var gDates = withSer[0] ? withSer[0].u.dates : allDates;
        // 01 Weekly Realized CF
        var wkSer = withSer.filter(function (it) { return it.u.weekly && it.u.weekly.length; });
        var wkLabels = wkSer[0] ? (wkSer[0].u.weeks || wkSer[0].u.weekly.map(function (_, i) { return "W" + (i + 1); })) : [];
        var wkSum = 0, wkN = 0;
        var wkGroups = wkSer.map(function (it) {
          it.u.weekly.forEach(function (v) { wkSum += v; wkN++; });
          return { label: it.m.alias || it.m.id, values: it.u.weekly, color: colorById[it.m.id] };
        });
        drawMetricBarsChart($(pfx + "p1"), wkLabels, wkGroups, { yPrefix: "$", meanLine: wkN ? (wkSum / wkN) : null });

        // 02 Accumulated Realized CF ($)
        drawMultiLineChart($(pfx + "p2"), withSer.filter(function (it) { return it.u.cfUsd && it.u.cfUsd.length; }).map(function (it) {
          return { label: it.m.alias || it.m.id, values: it.u.cfUsd, color: colorById[it.m.id], width: 1.9 };
        }), gDates, { yPrefix: "$", yDigits: 0, tooltipDigits: 2 });

        // 03 Equity vs ETH (%)
        var gEqLines = withSer.map(function (it) {
          return { label: it.m.alias || it.m.id, values: it.u.eqPct, color: colorById[it.m.id], width: 1.9 };
        });
        if (dk.showBench && withSer[0] && withSer[0].u.benchPct && withSer[0].u.benchPct.length) {
          gEqLines.push({ label: "ETH Buy&Hold", values: withSer[0].u.benchPct, color: "#94a3b8", width: 1.3, dash: [4, 4] });
        }
        drawMultiLineChart($(pfx + "p3"), gEqLines, gDates, { ySuffix: "%" });

        // 04 Underwater Drawdown % (+ -40% gate)
        drawMultiLineChart($(pfx + "p4"), withSer.map(function (it) {
          return { label: it.m.alias || it.m.id, values: it.u.ddPct, color: colorById[it.m.id], width: 1.7 };
        }), gDates, { ySuffix: "%", gateLine: -40, gateLabel: "Gate -40%" });

        // 05 Remaining Inventory (ETH)
        drawMultiLineChart($(pfx + "p5"), withSer.filter(function (it) { return it.u.inventory && it.u.inventory.length; }).map(function (it) {
          return { label: it.m.alias || it.m.id, values: it.u.inventory, color: colorById[it.m.id], width: 1.8 };
        }), gDates, { ySuffix: " ETH", yDigits: 2, tooltipDigits: 3 });

        // 06 Capital Utilization ($)
        drawMultiLineChart($(pfx + "p6"), withSer.filter(function (it) { return it.u.capital && it.u.capital.length; }).map(function (it) {
          return { label: it.m.alias || it.m.id, values: it.u.capital, color: colorById[it.m.id], width: 1.8 };
        }), gDates, { yPrefix: "$", yDigits: 0, tooltipDigits: 0, gateLine: 10000, gateLabel: "Cap $10k" });

        // 07 Executed Trading Volume (Buy vs Sell ETH)
        var mLabels = visibleModels.map(function (m) { return m.alias || m.id; });
        drawMetricBarsChart($(pfx + "p7"), mLabels, [
          { label: "Buy ETH", values: visibleModels.map(function (m) { return m.buy_volume_eth || 0; }), color: "#22c55e" },
          { label: "Sell ETH", values: visibleModels.map(function (m) { return m.sell_volume_eth || 0; }), color: "#38bdf8" }
        ], { horizontal: true, digits: 1, ySuffix: " ETH" });

        // 08 Beta & Correlation vs ETH
        drawMetricBarsChart($(pfx + "p8"), mLabels, [
          { label: "Beta", values: visibleModels.map(function (m) { return m.beta || 0; }), color: "#38bdf8" },
          { label: "Corr", values: visibleModels.map(function (m) { return m.corr || 0; }), color: "#f5b942" }
        ], { horizontal: true, digits: 2 });
        return;
      }

      // ALPHA / GSR / CROSS-TRACK 9-PANEL
      var ddGate = trackMode === "gsr" ? -35 : -50;
      curHost.innerHTML =
        '<div class="nine-grid">' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">01</span>Equity Return Overlay</h3><span class="chart-sub">% · Full Backtest (' + esc(dk.lookback) + ')</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a1"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">02</span>Underwater Drawdown %</h3><span class="chart-sub">Gate ' + ddGate + '%</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a2"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">03</span>' + (trackMode === "gsr" ? "Net PnL ($) & Return" : "Return vs Buy & Hold") + '</h3><span class="chart-sub">เปรียบเทียบผลตอบแทนสุทธิ</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a3"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">04</span>Sharpe &amp; Sortino</h3><span class="chart-sub">Sharpe (ฟ้า) · Sortino (เขียว)</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a4"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">05</span>Risk vs Return Scatter</h3><span class="chart-sub">X = Max DD % · Y = Return %</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a5"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">06</span>Equity R² &amp; Ulcer Index</h3><span class="chart-sub">R²×100 (เขียว) · Ulcer % (ชมพู)</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a6"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">07</span>Win Rate % &amp; Profit Factor</h3><span class="chart-sub">Win % (ฟ้า) · PF×20 (ทอง)</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a7"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">08</span>Beta &amp; Correlation</h3><span class="chart-sub">' + (trackMode === "gsr" ? "Corr XAU (ทอง) · Corr XAG (ฟ้า)" : "Beta (ฟ้า) · Corr (ทอง)") + '</span></div><div class="chart-canvas-wrap"><canvas id="' + pfx + 'a8"></canvas></div></div>' +
        '<div class="chart-box' + (withSer.length > 7 ? " span-full" : "") + '"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">09</span>Daily Return Correlation</h3><span class="chart-sub">Pearson · ส้ม = กระจายความเสี่ยง</span></div>' + corrTableHtml + "</div>" +
        "</div>";

      // Align equity curves onto allDates when cross-track, or native dates when single track
      var aEqLines = [], aDdLines = [];
      withSer.forEach(function (it, idx) {
        var eq = 1.0, pk = 1.0, eqArr = [], ddArr = [];
        for (var d2 = 0; d2 < allDates.length; d2++) {
          var r2 = retMaps[idx][allDates[d2]] || 0;
          eq *= Math.max(1e-6, 1.0 + r2);
          if (eq > pk) pk = eq;
          eqArr.push((eq - 1.0) * 100.0);
          ddArr.push(((eq / pk) - 1.0) * 100.0);
        }
        aEqLines.push({ label: it.m.id, values: eqArr, color: colorById[it.m.id], width: 1.9 });
        aDdLines.push({ label: it.m.id, values: ddArr, color: colorById[it.m.id], width: 1.6 });
      });
      if (dk.showBench && withSer.length === 1 && withSer[0].u.benchPct && withSer[0].u.benchPct.length) {
        aEqLines.push({ label: "Benchmark", values: withSer[0].u.benchPct, color: "#94a3b8", width: 1.3, dash: [4, 4] });
      }
      if (opts.allowPortfolio && dk.showPortfolio && portEq.length) {
        aEqLines.push({ label: "EW Portfolio", values: portEq, color: "#ffffff", width: 2.6, dash: [6, 3] });
        aDdLines.push({ label: "EW Portfolio", values: portDd, color: "#ffffff", width: 2.3, dash: [6, 3] });
      }
      drawMultiLineChart($(pfx + "a1"), aEqLines, allDates, { ySuffix: "%" });
      drawMultiLineChart($(pfx + "a2"), aDdLines, allDates, { ySuffix: "%", gateLine: ddGate, gateLabel: "Gate " + ddGate + "%" });

      var aLabels = visibleModels.map(function (m) { return m.id.length > 12 ? (m.alias || m.id) : m.id; });
      if (trackMode === "gsr") {
        drawMetricBarsChart($(pfx + "a3"), aLabels, [
          { label: "Net PnL ($)", values: visibleModels.map(function (m) { return m.net_pnl_usd != null ? m.net_pnl_usd : 0; }), colors: visibleModels.map(function (m) { return colorById[m.id]; }) }
        ], { horizontal: true, yPrefix: "$", digits: 0 });
      } else {
        drawMetricBarsChart($(pfx + "a3"), aLabels, [
          { label: "Return %", values: visibleModels.map(function (m) { return m.return_pct || 0; }), color: "#22c55e" },
          { label: "Buy&Hold %", values: visibleModels.map(function (m) { return m.buy_hold_pct || 0; }), color: "#94a3b8" }
        ], { horizontal: true, ySuffix: "%", digits: 1 });
      }

      drawMetricBarsChart($(pfx + "a4"), aLabels, [
        { label: "Sharpe", values: visibleModels.map(function (m) { return m.sharpe || 0; }), color: "#38bdf8" },
        { label: "Sortino", values: visibleModels.map(function (m) { return Math.min(8, m.sortino || 0); }), color: "#22c55e" }
      ], { horizontal: true, digits: 2 });

      drawScatterChart($(pfx + "a5"), visibleModels, trackMode === "grid" ? "grid" : "alpha", colorById);

      drawMetricBarsChart($(pfx + "a6"), aLabels, [
        { label: "R²×100", values: visibleModels.map(function (m) { return (m.equity_r2 || 0) * 100; }), color: "#22c55e" },
        { label: "Ulcer %", values: visibleModels.map(function (m) { return m.ulcer_index_pct || 0; }), color: "#f43f5e" }
      ], { horizontal: true, digits: 1 });

      drawMetricBarsChart($(pfx + "a7"), aLabels, [
        { label: "Win Rate %", values: visibleModels.map(function (m) { return m.win_rate_pct || 0; }), color: "#38bdf8" },
        { label: "PF×20", values: visibleModels.map(function (m) { return Math.min(100, (m.profit_factor || 0) * 20); }), color: "#f5b942" }
      ], { horizontal: true, digits: 1 });

      if (trackMode === "gsr") {
        drawMetricBarsChart($(pfx + "a8"), aLabels, [
          { label: "Corr XAU", values: visibleModels.map(function (m) { return m.corr_xau || 0; }), color: "#f5b942" },
          { label: "Corr XAG", values: visibleModels.map(function (m) { return m.corr_xag || 0; }), color: "#38bdf8" }
        ], { horizontal: true, digits: 2 });
      } else {
        drawMetricBarsChart($(pfx + "a8"), aLabels, [
          { label: "Beta", values: visibleModels.map(function (m) { return m.beta || 0; }), color: "#38bdf8" },
          { label: "Corr", values: visibleModels.map(function (m) { return m.corr || 0; }), color: "#f5b942" }
        ], { horizontal: true, digits: 2 });
      }
    });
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
            { l: "PnL / DD", v: ld.pnl_to_dd != null ? fmtNum(ld.pnl_to_dd, 2) + "x" : "-" + fmtNum(ld.max_drawdown_pct, 1) + "%", cls: "warn" }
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
          '<div class="leader-box" data-full-sid="' + esc(ld.id) + '" title="คลิกเพื่อเปิด Tearsheet เต็มจอ">' +
          '<div class="leader-top">' +
          '<div><span class="chip gold">#1</span> <span class="sid-main" style="margin-left:3px">' + esc(ld.id) + "</span></div>" +
          '<div style="display:flex;gap:4px"><span class="chip mono">' + esc(ld.alias) + '</span><span class="chip mono">' + esc(ld.tf) + "</span></div></div>" +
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
        '<span class="tc-badge" style="background:' + col + "22;color:" + col + ";border:1px solid " + col + '55">' + esc(t.prefix) + "</span>" +
        '<h3 class="tc-title">' + esc(t.title_th) + "</h3>" +
        '<div class="tc-sub">' + esc(t.subtitle) + "</div></div>" +
        '<div style="text-align:right;flex-shrink:0"><div class="chip mono">' + t.family_count + ' ตระกูล</div><div style="font-size:11px;color:var(--text-dim);margin-top:3px">' + esc(t.latest_date || "—") + "</div></div></div>" +
        '<div class="pass-bar-wrap"><div class="pass-bar-meta"><span class="pos">PASS ' + fmtNum(t.passed, 0) + " (" + pct.toFixed(1) + '%)</span><span class="neg">FAIL ' + fmtNum(t.failed, 0) + '</span></div><div class="pass-bar"><div class="pass-bar-fill" style="width:' + pct.toFixed(1) + '%"></div></div></div>' +
        leaderHtml +
        '<div class="tc-fams">' + famHtml + "</div>" +
        '<div class="tc-actions">' +
        '<button type="button" class="btn sm primary" data-nav="#track=' + esc(t.track) + '&tab=ranking">เปิด 9-Panel &amp; ตาราง</button>' +
        '<button type="button" class="btn sm" data-nav="#track=' + esc(t.track) + '&tab=daily">Daily (' + t.dates_count + ")</button>" +
        '<button type="button" class="btn sm" data-nav="#track=' + esc(t.track) + '&tab=failures">Audit (' + fmtNum(t.failed, 0) + ")</button>" +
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
        "<td>" + (ld.id ? ('<span class="sid-main" data-full-sid="' + esc(ld.id) + '">' + esc(ld.id) + '</span> <span class="chip mono">' + esc(ld.alias) + "</span>") : "—") + "</td>" +
        '<td class="num">' + esc(bestVal) + "</td>" +
        '<td class="num">' + esc(t.latest_date || "—") + "</td></tr>"
      );
    }).join("");

    root.innerHTML =
      '<div class="section-head">' +
      '<div><h1 class="section-title">WRITE TIME Research Lab — Hybrid Cockpit v2.5</h1>' +
      '<p class="section-sub">กราฟ 9-Panel แบบเปิด-ปิดเส้นได้ในคลิกเดียว + Metrics ครบ 100% + แผงพรีวิวข้างตารางกดลูกศร <code>↑ / ↓</code> เลื่อนสแกนได้ทันที</p></div>' +
      '<div style="display:flex;gap:7px;flex-wrap:wrap">' +
      '<button type="button" class="btn" data-nav="#view=library">เปิด All-Tracks Library (' + fmtNum(tot.models, 0) + ')</button>' +
      '<button type="button" class="btn primary" id="ovPresetChampions">เทียบแชมป์ #1 ข้าม 5 สายใน 9-Panel Compare</button>' +
      "</div></div>" +
      '<div class="kpi-strip">' +
      '<div class="kpi-card"><div class="kpi-lbl">โมเดลในคลังทั้งหมด</div><div class="kpi-val">' + fmtNum(tot.models, 0) + '</div><div class="kpi-note">ครบทุก Metrics + ซีรีส์รายวัน</div></div>' +
      '<div class="kpi-card"><div class="kpi-lbl">ผ่านเกณฑ์ (PASS)</div><div class="kpi-val pos">' + fmtNum(tot.passed, 0) + '</div><div class="kpi-note">Pass Rate ' + passRate.toFixed(1) + "%</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">ตกเกณฑ์ (Failures Audit)</div><div class="kpi-val neg">' + fmtNum(tot.failed, 0) + '</div><div class="kpi-note">พอร์ตแตก: ' + fmtNum(tot.liquidated, 0) + " ตัว</div></div>" +
      '<div class="kpi-card"><div class="kpi-lbl">สายกลยุทธ์</div><div class="kpi-val accent">' + tot.tracks + '</div><div class="kpi-note">GSR · GRID · XAU · ETH · NAS</div></div>' +
      '<div class="kpi-card"><div class="kpi-lbl">อัปเดตล่าสุด</div><div class="kpi-val" style="font-size:16px">' + esc(tot.latest_date || "—") + '</div><div class="kpi-note">Sharded Lazy JSON</div></div>' +
      "</div>" +
      '<section class="tracks-grid">' + cardsHtml + "</section>" +
      '<section class="panel"><div class="panel-head"><h2 class="panel-title">5-Track Performance Matrix</h2><span class="chip">คลิกชื่อสายเพื่อเปิด 9-Panel Dashboard</span></div>' +
      '<div class="table-scroll"><table class="qtable"><thead><tr>' +
      "<th>Track</th><th class='num'>Total</th><th class='num'>Pass</th><th class='num'>Fail</th><th class='num'>Pass %</th><th class='num'>Families</th><th>#1 Leader (ID / Alias)</th><th class='num'>Best KPI</th><th class='num'>Latest Batch</th>" +
      "</tr></thead><tbody>" + matrixRows + "</tbody></table></div></section>";

    var btnChamp = $("ovPresetChampions");
    if (btnChamp) {
      btnChamp.addEventListener("click", function () {
        state.compareIds = (ov.tracks || []).map(function (t) { return t.leader && t.leader.id; }).filter(Boolean);
        saveCompareIds();
        navigate("#view=compare");
      });
    }
  }

  /* =====================================================================
     SORTABLE DATA TABLE + COLUMN PRESETS + FLOATING PICKER + SPLIT PREVIEW
     ===================================================================== */
  function sortRowsByColumn(rows, sortCol, sortDir) {
    var def = COL_DEFS[sortCol];
    if (!def) return rows.slice();
    var arr = rows.slice();
    arr.sort(function (a, b) {
      var va = def.val(a), vb = def.val(b);
      if (typeof va === "string" || typeof vb === "string") {
        return String(va).localeCompare(String(vb)) * sortDir || String(a.id).localeCompare(String(b.id));
      }
      return ((Number(va) || 0) - (Number(vb) || 0)) * sortDir || String(a.id).localeCompare(String(b.id));
    });
    return arr;
  }

  function buildColPresetsBarHtml(ctxKey, trackKey, totalShown, totalMatched) {
    var curPreset = state.colPresets[ctxKey] || lsGet("wt_v25_preset_" + ctxKey, "essential");
    var pills = PRESET_LABELS.map(function (p) {
      return '<button type="button" class="seg-pill' + (curPreset === p.id ? " active" : "") + '" data-col-preset="' + esc(ctxKey) + ":" + esc(trackKey) + ":" + p.id + '">' + p.label + "</button>";
    }).join("");
    if (curPreset === "custom") {
      pills += '<button type="button" class="seg-pill active" data-col-preset="' + esc(ctxKey) + ":" + esc(trackKey) + ':custom">กำหนดเอง</button>';
    }
    return (
      '<div class="col-presets-bar">' +
      '<div class="ctrl-group">' +
      '<span class="ctrl-lbl">ชุดคอลัมน์ Metrics:</span>' +
      '<div class="seg-pills">' + pills + "</div>" +
      '<button type="button" class="btn xs" data-col-picker="' + esc(ctxKey) + ":" + esc(trackKey) + '" title="ติ๊กเลือกเปิด-ปิดคอลัมน์เอง">&#9881; เลือกคอลัมน์เอง</button>' +
      "</div>" +
      '<div class="ctrl-group">' +
      '<span class="chip mono">แสดง ' + totalShown + (totalMatched != null ? (" / " + fmtNum(totalMatched, 0)) : "") + " ตัว</span>" +
      '<button type="button" class="btn xs' + (state.previewOpen ? " active" : "") + '" data-toggle-preview="1" title="เปิด/ปิดแผงพรีวิวข้างตาราง (กด ↑/↓ เลื่อนดูทีละตัว)">' +
      (state.previewOpen ? "ซ่อนพรีวิวข้างตาราง &#9656;" : "&#9666; เปิดพรีวิวข้างตาราง (↑/↓)") + "</button>" +
      "</div></div>"
    );
  }

  function renderRichModelTable(ctxKey, trackKey, rows, sortCol, sortDir, opts) {
    opts = opts || {};
    state.activeRowIds = rows.map(function (m) { return m.id; });
    if (rows.length && (!state.previewSid || state.activeRowIds.indexOf(state.previewSid) < 0)) {
      state.previewSid = rows[0].id;
    }

    if (!rows.length) {
      return '<div class="empty-state">ไม่พบโมเดลที่ตรงกับตัวกรองปัจจุบัน — ลองปรับ Max DD / Min R² หรือติ๊ก "รวมตัวตกเกณฑ์" ค่ะ</div>';
    }

    var cols = getActiveColumns(ctxKey, trackKey);
    var ths = cols.map(function (ck) {
      var def = COL_DEFS[ck];
      var isSorted = sortCol === ck;
      var arrow = isSorted ? (sortDir > 0 ? " ▲" : " ▼") : "";
      var ttl = def.title ? (' title="' + esc(def.title) + '"') : "";
      return '<th class="' + (def.num ? "num" : "") + '"' + ttl + '>' +
        '<button type="button" class="th-sort-btn' + (isSorted ? " sorted" : "") + '" data-sort-col="' + esc(ctxKey) + ":" + esc(ck) + '">' +
        esc(def.label) + arrow + "</button></th>";
    }).join("");

    var body = rows.map(function (m, idx) {
      var checked = state.compareIds.indexOf(m.id) >= 0 ? " checked" : "";
      var isSel = state.previewOpen && state.previewSid === m.id;
      var statusPill = m.gate_status === "PASS"
        ? '<span class="chip pass">PASS</span>'
        : '<span class="chip fail">FAIL</span>';
      var negMtmPill = (m.track === "grid" && m.gate_status === "PASS" && Number(m.mtm_pnl_usd) < 0)
        ? ' <span class="chip warn mono" title="Realized CF บวก แต่ MTM สุทธิติดลบ">NEG_MTM</span>'
        : "";
      var reasonsHtml = opts.showReasons && m.disqualify_reasons && m.disqualify_reasons.length
        ? '<div class="sid-sub">' + m.disqualify_reasons.map(function (rs) {
            return '<span class="chip fail mono">' + esc(rs) + "</span>";
          }).join("") + "</div>"
        : "";

      var tds = cols.map(function (ck) {
        var def = COL_DEFS[ck];
        return '<td class="' + (def.num ? "num" : "") + '">' + def.render(m) + "</td>";
      }).join("");

      var goodSpark = m.track === "grid" ? (Number(m.cashflow_net_usd) > 0) : (Number(m.return_pct) > 0);
      var swatchHtml = opts.colorMap && opts.colorMap[m.id]
        ? '<span class="leg-sw" style="display:inline-block;margin-right:5px;background:' + opts.colorMap[m.id] + '"></span>'
        : "";

      return (
        '<tr class="' + (isSel ? "row-active" : "") + '" data-row-sid="' + esc(m.id) + '">' +
        '<td onclick="event.stopPropagation()"><input type="checkbox" class="cmp-chk" data-cmp-sid="' + esc(m.id) + '" aria-label="Compare ' + esc(m.id) + '"' + checked + "></td>" +
        '<td class="num muted">' + ((opts.indexOffset || 0) + idx + 1) + "</td>" +
        '<td class="sid-cell sticky-col">' +
        '<div class="sid-main">' + swatchHtml + esc(m.id) + " " + statusPill + negMtmPill + "</div>" +
        '<div class="sid-sub">' +
        '<span class="chip mono">' + esc(m.alias) + "</span>" +
        '<span class="chip">' + esc(m.family_label) + "</span>" +
        '<span class="chip mono">' + esc(m.tf) + "</span>" +
        "</div>" + reasonsHtml + "</td>" +
        tds +
        "<td>" + sparkSvg(m.spark, goodSpark) + "</td>" +
        '<td onclick="event.stopPropagation()"><button type="button" class="btn xs" data-full-sid="' + esc(m.id) + '" title="เปิดหน้า Tearsheet เต็มจอ">เต็มจอ</button></td>' +
        "</tr>"
      );
    }).join("");

    var tableHtml =
      '<div class="panel" style="margin-bottom:0">' +
      buildColPresetsBarHtml(ctxKey, trackKey, rows.length, opts.totalMatched) +
      '<div class="table-scroll"><table class="qtable"><thead><tr>' +
      '<th title="ติ๊กเข้า Compare Lab">Cmp</th><th class="num">#</th><th class="sticky-col">Strategy ID &amp; Alias (คลิกแถวเพื่อพรีวิว · ↑/↓)</th>' +
      ths + "<th>Curve</th><th>ดูลึก</th></tr></thead><tbody>" + body + "</tbody></table></div>" +
      (opts.footerHtml || "") +
      "</div>";

    var showSplit = state.previewOpen && rows.length > 0 && !opts.noSplit;
    return (
      '<div class="split-workspace' + (showSplit ? " has-preview" : "") + '">' +
      '<div class="split-main">' + tableHtml + "</div>" +
      (showSplit ? '<aside class="split-preview" id="splitPreviewBox" aria-label="แผงพรีวิวโมเดลข้างตาราง"></aside>' : "") +
      "</div>"
    );
  }

  /* =====================================================================
     SPLIT PREVIEW DOCK (SIDE-BY-SIDE NON-BLOCKING + ↑/↓ KEYBOARD SCAN)
     ===================================================================== */
  function renderSplitPreview() {
    var box = $("splitPreviewBox");
    if (!box || !state.previewOpen || !state.previewSid) return;
    var sid = state.previewSid;
    var idx = state.activeRowIds.indexOf(sid);
    var prevId = idx > 0 ? state.activeRowIds[idx - 1] : "";
    var nextId = idx >= 0 && idx < state.activeRowIds.length - 1 ? state.activeRowIds[idx + 1] : "";

    ensureModel(sid).then(function (m) {
      var curBox = $("splitPreviewBox");
      if (!curBox || state.previewSid !== sid) return;
      if (!m) {
        curBox.innerHTML = '<div class="muted">ไม่พบข้อมูลโมเดล ' + esc(sid) + "</div>";
        return;
      }
      var inCmp = state.compareIds.indexOf(m.id) >= 0;
      var kvs = [];
      if (m.track === "grid") {
        kvs = [
          ["CF / Week", fmtUsd(m.avg_weekly_cf_usd, 2) + "/wk", "pos"],
          ["CF / 30D", fmtUsd(m.cashflow_per_30d_usd, 0) + "/mo", "pos"],
          ["Realized CF", fmtUsd(m.cashflow_net_usd, 0) + " (" + fmtPct(m.cashflow_pct, 1, true) + ")", "pos"],
          ["Unrealized End", fmtUsd(m.unrealized_end_usd, 0, true), m.unrealized_end_usd >= 0 ? "pos" : "neg"],
          ["MTM Net PnL", fmtUsd(m.mtm_pnl_usd, 0, true), m.mtm_pnl_usd >= 0 ? "pos" : "neg"],
          ["Max DD / Crash DD", "-" + fmtNum(m.max_drawdown_pct, 2) + "% / " + (isFin(m.crash_dd_pct) ? "-" + fmtNum(m.crash_dd_pct, 1) + "%" : "—"), "warn"],
          ["End / Max ETH", fmtNum(m.ending_open_qty, 3) + " / " + fmtNum(m.max_open_qty, 2) + " ETH", ""],
          ["Max Util / CF÷DD", fmtNum(m.max_utilization_pct, 1) + "% · " + fmtNum(m.cashflow_to_dd, 2) + "x", ""],
          ["R² / Ulcer / SR", fmtNum(m.equity_r2, 3) + " · " + fmtNum(m.ulcer_index_pct, 1) + "% · " + fmtNum(m.sharpe, 2), ""],
          ["Active / Wk Pos%", fmtNum(m.active_trading_pct, 1) + "% · Wk+ " + fmtNum(m.weekly_positive_cf_pct, 0) + "%", ""],
          ["Buy/Sell ETH · Turn", fmtNum(m.buy_volume_eth, 1) + "/" + fmtNum(m.sell_volume_eth, 1) + " · " + fmtUsd(m.turnover_usd, 0), ""],
          ["Fees / Funding", "-" + fmtUsd(Math.abs(m.total_fees_paid || 0), 0) + " / " + fmtUsd(m.total_funding_pnl || 0, 0, true), ""]
        ];
      } else if (m.track === "gsr") {
        kvs = [
          ["Sharpe / DSR", fmtNum(m.sharpe, 3) + (isFin(m.dsr_pct) ? " · DSR " + fmtNum(m.dsr_pct, 1) + "%" : ""), "pos"],
          ["Net PnL ($ / %)", (isFin(m.net_pnl_usd) ? fmtUsd(m.net_pnl_usd, 0, true) + " · " : "") + fmtPct(m.return_pct, 1, true), m.return_pct >= 0 ? "pos" : "neg"],
          ["Max DD ($ / %)", (isFin(m.max_dd_usd) ? "-" + fmtUsd(Math.abs(m.max_dd_usd), 0) + " · " : "") + "-" + fmtNum(m.max_drawdown_pct, 2) + "%", "warn"],
          ["PnL/DD · R²", (isFin(m.pnl_to_dd) ? fmtNum(m.pnl_to_dd, 2) + "x" : "—") + " · R² " + fmtNum(m.equity_r2, 3), ""],
          ["Safe Cash 100x", isFin(m.safe_cash_100x_usd) ? fmtUsd(m.safe_cash_100x_usd, 0) : "—", ""],
          ["Peak oz (Au / Ag)", (isFin(m.peak_oz_xau) ? fmtNum(m.peak_oz_xau, 2) : "—") + " / " + (isFin(m.peak_oz_xag) ? fmtNum(m.peak_oz_xag, 1) : "—"), ""],
          ["Peak Notional / Lev", (isFin(m.peak_notional_usd) ? fmtUsd(m.peak_notional_usd, 0) : "—") + " (" + (isFin(m.peak_entry_leverage) ? fmtNum(m.peak_entry_leverage, 2) + "x" : "1x") + ")", ""],
          ["Spread / Swap ($)", (isFin(m.total_spread_usd) ? "-" + fmtUsd(Math.abs(m.total_spread_usd), 0) : "—") + " / " + (isFin(m.total_swap_usd) ? fmtUsd(m.total_swap_usd, 0, true) : "—"), ""],
          ["Trades (L/S/ON)", fmtNum(m.trades, 0) + " (" + (m.long_trades || 0) + "L/" + (m.short_trades || 0) + "S · ON " + (m.overnight_trades || 0) + ")", ""],
          ["Win Rate / PF", fmtNum(m.win_rate_pct, 1) + "% · PF " + fmtNum(m.profit_factor, 2), ""],
          ["Corr (Au / Ag)", fmtNum(m.corr_xau, 2) + " / " + fmtNum(m.corr_xag, 2), ""],
          ["Config", [m.split_mode, m.hedge_mode, m.size_mode].filter(Boolean).join(" · ") || "—", ""]
        ];
      } else {
        kvs = [
          ["Full Sharpe / DSR", fmtNum(m.sharpe, 3) + (isFin(m.dsr_pct) ? " · DSR " + fmtNum(m.dsr_pct, 1) + "%" : ""), m.sharpe >= 0 ? "pos" : "neg"],
          ["Return / CAGR", fmtPct(m.return_pct, 1, true) + " · " + fmtPct(m.cagr_pct, 1, true), m.return_pct >= 0 ? "pos" : "neg"],
          ["Buy&Hold / Excess", fmtPct(m.buy_hold_pct, 1, true) + " · Exc " + fmtPct(m.excess_pct, 1, true), (m.excess_pct || 0) >= 0 ? "pos" : "neg"],
          ["Max DD / Ulcer", "-" + fmtNum(m.max_drawdown_pct, 2) + "% · Ulc " + fmtNum(m.ulcer_index_pct, 2) + "%", "warn"],
          ["Sortino / Calmar", fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2), ""],
          ["Equity R² / Vol", fmtNum(m.equity_r2, 3) + " · Vol " + fmtNum(m.ann_vol_pct, 1) + "%", ""],
          ["Trades (L / S)", fmtNum(m.trades, 0) + " (" + (m.long_trades || 0) + "L / " + (m.short_trades || 0) + "S)", ""],
          ["Win Rate / PF", fmtNum(m.win_rate_pct, 1) + "% · PF " + fmtNum(m.profit_factor, 2), ""],
          ["Avg Trade / Hold", fmtPct(m.avg_trade_pct, 3, true) + " · " + fmtNum(m.avg_hold_bars, 1) + "b", ""],
          ["Exposure / Beta·r", fmtNum(m.exposure_pct, 1) + "% · " + fmtNum(m.beta, 2) + "/" + fmtNum(m.corr, 2), ""]
        ];
      }

      curBox.innerHTML =
        '<div class="sp-head">' +
        '<div class="sp-nav-row">' +
        '<div style="display:flex;gap:4px">' +
        '<button type="button" class="btn xs" data-step-preview="-1"' + (!prevId ? " disabled" : "") + ' title="โมเดลก่อนหน้า (ปุ่มลูกศร ↑)">&#9664; ↑</button>' +
        '<span class="chip mono">' + (idx >= 0 ? (idx + 1) + "/" + state.activeRowIds.length : "1/1") + "</span>" +
        '<button type="button" class="btn xs" data-step-preview="1"' + (!nextId ? " disabled" : "") + ' title="โมเดลถัดไป (ปุ่มลูกศร ↓)">↓ &#9654;</button>' +
        "</div>" +
        '<div style="display:flex;gap:4px">' +
        '<button type="button" class="btn xs ' + (inCmp ? "active" : "primary") + '" id="spCmpBtn">' + (inCmp ? "ใน Compare ✓" : "+ Compare") + "</button>" +
        '<button type="button" class="btn xs primary" data-full-sid="' + esc(m.id) + '">ขยายเต็มจอ</button>' +
        '<button type="button" class="btn xs" data-toggle-preview="1" title="พับเก็บแผงพรีวิว">&#10005;</button>' +
        "</div></div>" +
        '<div><div style="display:flex;align-items:center;gap:5px;flex-wrap:wrap">' +
        '<span class="mono" style="font-size:15px;font-weight:800;color:var(--accent)">' + esc(m.id) + "</span>" +
        '<span class="chip mono">' + esc(m.alias) + "</span>" +
        '<span class="chip ' + (m.gate_status === "PASS" ? "pass" : "fail") + '">' + esc(m.gate_status) + "</span>" +
        '<span class="chip mono">' + esc(m.tf) + "</span></div>" +
        '<div class="muted" style="font-size:11.5px;margin-top:2px">' + esc(m.title) + "</div></div></div>" +

        '<div class="sp-charts-grid">' +
        '<div class="chart-box" style="padding:6px"><div class="chart-head" style="margin-bottom:3px"><span class="chart-title" style="font-size:11px">Equity vs Bench (%)</span></div><div class="chart-canvas-wrap mini"><canvas id="spCv1"></canvas></div></div>' +
        '<div class="chart-box" style="padding:6px"><div class="chart-head" style="margin-bottom:3px"><span class="chart-title" style="font-size:11px">' + (m.track === "grid" ? "Realized CF ($)" : "Drawdown (%)") + '</span></div><div class="chart-canvas-wrap mini"><canvas id="spCv2"></canvas></div></div>' +
        '<div class="chart-box" style="padding:6px"><div class="chart-head" style="margin-bottom:3px"><span class="chart-title" style="font-size:11px">' + (m.track === "grid" ? "Drawdown (%)" : "Monthly Returns (%)") + '</span></div><div class="chart-canvas-wrap mini"><canvas id="spCv3"></canvas></div></div>' +
        '<div class="chart-box" style="padding:6px"><div class="chart-head" style="margin-bottom:3px"><span class="chart-title" style="font-size:11px">' + (m.track === "grid" ? "Open Inventory (ETH)" : "Annual Regime (%)") + '</span></div><div class="chart-canvas-wrap mini"><canvas id="spCv4"></canvas></div></div>' +
        "</div>" +

        '<div class="sp-kv-grid">' +
        kvs.map(function (kv) {
          return '<div class="sp-kv"><div class="k">' + esc(kv[0]) + '</div><div class="v ' + (kv[2] || "") + '">' + esc(kv[1]) + "</div></div>";
        }).join("") +
        "</div>" +

        '<div class="sp-rules" id="spRulesBox">' +
        '<div class="sp-rule-item"><div class="sp-rule-lbl">สัญญาณ &amp; เงื่อนไขกลยุทธ์</div><div class="muted">กำลังโหลดรายละเอียด...</div></div>' +
        "</div>";

      var cmpB = $("spCmpBtn");
      if (cmpB) {
        cmpB.addEventListener("click", function () {
          toggleCompare(m.id);
          renderSplitPreview();
          document.querySelectorAll('[data-cmp-sid="' + m.id + '"]').forEach(function (chk) {
            chk.checked = state.compareIds.indexOf(m.id) >= 0;
          });
        });
      }

      if (!m.has_series) return;
      loadSeries(m.id).then(function (sdoc) {
        if (state.previewSid !== m.id || !$("spCv1")) return;
        var u = unpackSeries(sdoc, m);
        var tc = themeColors();
        var eqL = [{ label: m.alias || m.id, values: u.eqPct, color: tc.accent, width: 1.9 }];
        if (u.benchPct && u.benchPct.length) eqL.push({ label: "Bench", values: u.benchPct, color: tc.text, width: 1.1, dash: [3, 3] });
        drawMultiLineChart($("spCv1"), eqL, u.dates, { ySuffix: "%" });

        if (m.track === "grid") {
          drawMultiLineChart($("spCv2"), [{ label: "Realized CF", values: u.cfUsd || [], color: tc.pos, fill: "rgba(34,197,94,0.15)", width: 1.8 }], u.dates, { yPrefix: "$", yDigits: 0 });
          drawMultiLineChart($("spCv3"), [{ label: "DD %", values: u.ddPct, color: tc.neg, fill: "rgba(244,63,94,0.16)", width: 1.6 }], u.dates, { ySuffix: "%", gateLine: -40 });
          drawMultiLineChart($("spCv4"), [{ label: "Open ETH", values: u.inventory || [], color: "#2dd4bf", fill: "rgba(45,212,191,0.15)", width: 1.7 }], u.dates, { ySuffix: " ETH", yDigits: 2 });
        } else {
          drawMultiLineChart($("spCv2"), [{ label: "DD %", values: u.ddPct, color: tc.neg, fill: "rgba(244,63,94,0.16)", width: 1.6 }], u.dates, { ySuffix: "%" });
          var mBuck = {}, yBuck = {};
          for (var i = 0; i < u.dates.length; i++) {
            var ym = String(u.dates[i]).slice(0, 7);
            var yr = String(u.dates[i]).slice(0, 4);
            mBuck[ym] = (mBuck[ym] || 1.0) * (1.0 + (u.dailyRet[i] || 0));
            yBuck[yr] = (yBuck[yr] || 1.0) * (1.0 + (u.dailyRet[i] || 0));
          }
          var ymK = Object.keys(mBuck).sort();
          var yrK = Object.keys(yBuck).sort();
          drawMetricBarsChart($("spCv3"), ymK, [{ label: "Month %", values: ymK.map(function (k) { return (mBuck[k] - 1) * 100; }) }], { ySuffix: "%" });
          drawMetricBarsChart($("spCv4"), yrK, [{ label: "Year %", values: yrK.map(function (k) { return (yBuck[k] - 1) * 100; }) }], { ySuffix: "%" });
        }

        var rBox = $("spRulesBox");
        if (rBox) {
          rBox.innerHTML =
            '<div class="sp-rule-item"><div class="sp-rule-lbl">เงื่อนไขเข้า / ออก</div><div>' + esc(sdoc.entry_rule || "—") + "<br>" + esc(sdoc.exit_rule || "") + "</div></div>" +
            '<div class="sp-rule-item"><div class="sp-rule-lbl">ขนาดไม้ &amp; สูตรสัญญาณ</div><div>' + esc(sdoc.size_rule || "—") + "<br><span class='muted'>" + esc(sdoc.signal_formula || "") + "</span></div></div>";
        }
      });
    });
  }

  function selectPreviewRow(sid, scrollIntoView) {
    state.previewSid = sid;
    document.querySelectorAll("tr[data-row-sid]").forEach(function (tr) {
      var match = tr.getAttribute("data-row-sid") === sid;
      tr.classList.toggle("row-active", match);
      if (match && scrollIntoView) {
        try { tr.scrollIntoView({ block: "nearest" }); } catch (_e) {}
      }
    });
    if (state.previewOpen) renderSplitPreview();
  }

  /* =====================================================================
     FLOATING COLUMN PICKER POPOVER
     ===================================================================== */
  function openColPicker(btnEl, ctxKey, trackKey) {
    var pop = $("colPickerPop");
    if (!pop) return;
    if (!pop.hidden && state.colPickerCtx === ctxKey) { closeColPicker(); return; }
    state.colPickerCtx = ctxKey;
    var grp = presetGroupFor(trackKey);
    var allAvailable = grp.all;
    var active = getActiveColumns(ctxKey, trackKey);

    pop.innerHTML =
      '<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;border-bottom:1px solid var(--border);padding-bottom:7px">' +
      '<b style="font-size:12.5px">เลือกคอลัมน์แสดงผล (' + esc(trackKey.toUpperCase()) + ')</b>' +
      '<div style="display:flex;gap:4px">' +
      '<button type="button" class="btn xs" id="cpResetBtn">ค่าเริ่มต้น</button>' +
      '<button type="button" class="btn xs" id="cpCloseBtn">&#10005;</button></div></div>' +
      '<div class="col-picker-grid">' +
      allAvailable.map(function (ck) {
        var def = COL_DEFS[ck];
        if (!def) return "";
        var chk = active.indexOf(ck) >= 0 ? " checked" : "";
        return '<label class="col-chk-lbl"><input type="checkbox" data-cp-col="' + esc(ck) + '"' + chk + "> " + esc(def.label) + "</label>";
      }).join("") +
      "</div>";

    pop.hidden = false;
    var r = btnEl.getBoundingClientRect();
    var vw = window.innerWidth || 1200;
    var left = Math.min(vw - 352, Math.max(8, r.left));
    var top = Math.min((window.innerHeight || 800) - 320, r.bottom + 6);
    pop.style.left = left + "px";
    pop.style.top = Math.max(8, top) + "px";

    $("cpCloseBtn").onclick = closeColPicker;
    $("cpResetBtn").onclick = function () {
      state.colPresets[ctxKey] = "essential";
      lsSet("wt_v25_preset_" + ctxKey, "essential");
      closeColPicker();
      handleRoute();
    };
    pop.querySelectorAll("[data-cp-col]").forEach(function (inp) {
      inp.addEventListener("change", function () {
        var picked = [];
        pop.querySelectorAll("[data-cp-col]:checked").forEach(function (c) { picked.push(c.getAttribute("data-cp-col")); });
        if (!picked.length) { inp.checked = true; return; }
        state.colPresets[ctxKey] = "custom";
        state.customCols[ctxKey] = picked;
        lsSet("wt_v25_preset_" + ctxKey, "custom");
        lsSet("wt_v25_cols_" + ctxKey, picked);
        handleRoute();
      });
    });
  }

  function closeColPicker() {
    var pop = $("colPickerPop");
    if (pop) pop.hidden = true;
    state.colPickerCtx = null;
  }

  /* =====================================================================
     VIEW 2: TRACK EXPLORER (RANKING + 9-PANEL, DAILY + 9-PANEL, ANALYTICS, FAILURES)
     ===================================================================== */
  function filterTrackRows(track, data, f) {
    var q = (f.search || "").trim().toLowerCase();
    var filtered = (data.models || []).filter(function (m) {
      if (!f.includeFailed && m.gate_status !== "PASS") return false;
      if (f.family !== "ALL" && m.family_code !== f.family) return false;
      if (f.tf !== "ALL" && m.tf !== f.tf) return false;
      if (m.max_drawdown_pct > f.maxDd) return false;
      if ((Number(m.equity_r2) || 0) < (f.minR2 || 0)) return false;
      if (track === "grid") {
        if (m.active_trading_pct < f.minActive) return false;
        if (f.posMtmOnly && Number(m.mtm_pnl_usd) <= 0) return false;
      } else {
        if (m.trades < f.minTrades) return false;
      }
      if (q) {
        var hay = (m.id + " " + m.alias + " " + m.legacy_id + " " + m.family + " " + m.family_label + " " + m.tf + " " + (m.hedge_mode || "") + " " + (m.split_mode || "") + " " + (m.spacing_spec || "")).toLowerCase();
        if (hay.indexOf(q) < 0) return false;
      }
      return true;
    });
    var sorted = sortRowsByColumn(filtered, f.sortCol, f.sortDir);
    var totalMatched = sorted.length;
    var slice = f.topN === "all" ? sorted.slice(0, 300) : sorted.slice(0, Number(f.topN) || 30);
    return { rows: slice, totalMatched: totalMatched };
  }

  function renderTrackExplorer(track, data) {
    var root = $("appRoot");
    var tab = state.route.tab || "ranking";
    var f = getTrackFilter(track);
    var col = TRACK_COLORS[track] || "#38bdf8";

    var headerHtml =
      '<div class="section-head">' +
      '<div><div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">' +
      '<span class="tc-badge" style="background:' + col + "22;color:" + col + ";border:1px solid " + col + '55">' + esc(data.prefix) + "</span>" +
      '<h1 class="section-title">' + esc(data.title_th) + "</h1></div>" +
      '<p class="section-sub">' + esc(data.subtitle) + "</p></div>" +
      '<div style="display:flex;gap:6px;flex-wrap:wrap">' +
      '<span class="chip pass">PASS ' + fmtNum(data.passed, 0) + "</span>" +
      '<span class="chip fail">FAIL ' + fmtNum(data.failed, 0) + "</span>" +
      (track === "grid" && data.neg_mtm_passed > 0 ? ('<span class="chip warn">NEG_MTM ' + fmtNum(data.neg_mtm_passed, 0) + "</span>") : "") +
      (track !== "grid" && data.dsr_hurdle_ann != null ? ('<span class="chip violet mono">DSR H0 ' + fmtNum(data.dsr_hurdle_ann, 2) + "</span>") : "") +
      '<span class="chip mono">' + data.families.length + " ตระกูล</span>" +
      '<span class="chip mono">' + data.dates.length + " วัน</span></div></div>" +
      '<div class="subtabs">' +
      '<button type="button" class="subtab' + (tab === "ranking" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=ranking">9-Panel &amp; Top Ranking (' + fmtNum(data.passed, 0) + ")</button>" +
      '<button type="button" class="subtab' + (tab === "daily" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=daily">Daily Batches &amp; 9-Panel (' + data.dates.length + " วัน)</button>" +
      '<button type="button" class="subtab' + (tab === "analytics" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=analytics">Population Analytics</button>' +
      '<button type="button" class="subtab' + (tab === "failures" ? " active" : "") + '" data-nav="#track=' + esc(track) + '&tab=failures">Failures / Audit (' + fmtNum(data.failed, 0) + ")</button>" +
      "</div>";

    if (tab === "ranking") {
      var res = filterTrackRows(track, data, f);
      var deckModels = res.rows.slice(0, 9);
      var deckKey = "trk_" + track;
      var modes = TRACK_RANK_MODES[track] || TRACK_RANK_MODES.xau;
      var famOpts = ['<option value="ALL">ทุกตระกูล (' + data.families.length + ")</option>"].concat(
        (data.families || []).map(function (fm) {
          return '<option value="' + esc(fm.code) + '"' + (f.family === fm.code ? " selected" : "") + ">" + esc(fm.code + " · " + fm.label + " (" + fm.passed + "/" + fm.total + ")") + "</option>";
        })
      ).join("");
      var tfOpts = ['<option value="ALL">ทุก TF</option>'].concat(
        (data.timeframes || []).map(function (tf) {
          return '<option value="' + esc(tf) + '"' + (f.tf === tf ? " selected" : "") + ">" + esc(tf) + "</option>";
        })
      ).join("");
      var topBtns = [9, 15, 30, 50, "all"].map(function (n) {
        return '<button type="button" class="seg-pill' + (String(f.topN) === String(n) ? " active" : "") + '" data-topn="' + n + '">' + (n === "all" ? "All" : "Top " + n) + "</button>";
      }).join("");
      var gateCtrl = track === "grid"
        ? ('<div class="ctrl-group"><span class="ctrl-lbl">Active &ge; <b id="lblMinGate">' + f.minActive + '%</b></span><input id="fMinGate" class="ctrl-range" type="range" min="0" max="100" step="5" value="' + f.minActive + '"></div>')
        : ('<div class="ctrl-group"><span class="ctrl-lbl">Trades &ge; <b id="lblMinGate">' + f.minTrades + '</b></span><input id="fMinGate" class="ctrl-range" type="range" min="0" max="200" step="10" value="' + f.minTrades + '"></div>');

      var controlsHtml =
        '<div class="controls-bar">' +
        '<div class="ctrl-group"><span class="ctrl-lbl">เรียงด่วน:</span><select id="fRankMode" class="ctrl-select">' +
        modes.map(function (m) { return '<option value="' + esc(m.id) + '"' + (f.rankMode === m.id ? " selected" : "") + ">" + esc(m.label) + "</option>"; }).join("") +
        "</select></div>" +
        '<div class="ctrl-group"><div class="seg-pills">' + topBtns + "</div></div>" +
        '<div class="ctrl-group"><select id="fFamily" class="ctrl-select">' + famOpts + "</select></div>" +
        '<div class="ctrl-group"><select id="fTf" class="ctrl-select">' + tfOpts + "</select></div>" +
        '<div class="ctrl-group"><span class="ctrl-lbl">DD &le; <b id="lblMaxDd">' + f.maxDd + '%</b></span><input id="fMaxDd" class="ctrl-range" type="range" min="5" max="100" step="5" value="' + f.maxDd + '"></div>' +
        '<div class="ctrl-group"><span class="ctrl-lbl">R² &ge; <b id="lblMinR2">' + f.minR2.toFixed(2) + '</b></span><input id="fMinR2" class="ctrl-range" type="range" min="0" max="0.95" step="0.05" value="' + f.minR2 + '"></div>' +
        gateCtrl +
        '<div class="ctrl-group"><input id="fSearch" class="ctrl-input" style="width:155px" type="search" value="' + esc(f.search) + '" placeholder="กรอง ID/Alias/Mode..."></div>' +
        (track === "grid" ? ('<label class="ctrl-group" style="cursor:pointer"><input id="fPosMtm" type="checkbox"' + (f.posMtmOnly ? " checked" : "") + '> <span class="ctrl-lbl">MTM &gt; $0</span></label>') : "") +
        '<label class="ctrl-group" style="cursor:pointer"><input id="fIncFail" type="checkbox"' + (f.includeFailed ? " checked" : "") + '> <span class="ctrl-lbl">รวม FAIL</span></label>' +
        '<button type="button" class="btn xs primary" id="btnSendTop9Cmp" style="margin-left:auto">ส่ง Top-9 เข้า Compare</button>' +
        "</div>";

      var colorMap = {};
      deckModels.forEach(function (m, i) { colorMap[m.id] = PALETTE[i % PALETTE.length]; });

      root.innerHTML =
        headerHtml +
        controlsHtml +
        buildDeckShellHtml(deckKey, data.prefix + " Top-9 Interactive 9-Panel Dashboard", deckModels, {}) +
        renderRichModelTable("rank_" + track, track, res.rows, f.sortCol, f.sortDir, {
          totalMatched: res.totalMatched,
          showReasons: f.includeFailed,
          colorMap: colorMap
        });

      hydrateNinePanelDeck(deckKey, track, deckModels, {});
      renderSplitPreview();
      bindRankingControls(track, data, deckModels);
      return;
    }

    if (tab === "daily") {
      var dates = data.dates || [];
      if (!dates.length) {
        root.innerHTML = headerHtml + '<div class="empty-state">ยังไม่มีข้อมูล Daily Batch ในสายนี้</div>';
        return;
      }
      var selDate = (state.route.date && dates.indexOf(state.route.date) >= 0) ? state.route.date : dates[0];
      state.route.date = selDate;
      var dIdx = dates.indexOf(selDate);
      var dayAll = (data.models || []).filter(function (m) { return m.batch_date === selDate; });
      var dayRows = sortRowsByColumn(dayAll, f.sortCol, f.sortDir);
      var pCnt = dayRows.filter(function (m) { return m.gate_status === "PASS"; }).length;
      var fCnt = dayRows.length - pCnt;
      var best = dayRows[0];
      var dayDeckModels = dayRows.filter(function (m) { return m.has_series; }).slice(0, 12);
      var dayDeckKey = "day_" + track;
      var dayColorMap = {};
      dayDeckModels.forEach(function (m, i) { dayColorMap[m.id] = PALETTE[i % PALETTE.length]; });

      var dateOpts = dates.map(function (d) {
        var cnt = (data.models || []).filter(function (m) { return m.batch_date === d; }).length;
        return '<option value="' + esc(d) + '"' + (d === selDate ? " selected" : "") + ">" + esc(d) + " (" + cnt + " โมเดล)</option>";
      }).join("");

      root.innerHTML =
        headerHtml +
        '<div class="controls-bar">' +
        '<div class="ctrl-group"><span class="ctrl-lbl">เลือกวันที่ Daily Batch:</span>' +
        '<button type="button" class="btn sm" id="dayPrev"' + (dIdx >= dates.length - 1 ? " disabled" : "") + ">&larr; วันก่อนหน้า</button>" +
        '<select id="daySelect" class="ctrl-select">' + dateOpts + "</select>" +
        '<button type="button" class="btn sm" id="dayNext"' + (dIdx <= 0 ? " disabled" : "") + ">วันถัดไป &rarr;</button></div>" +
        '<span class="chip pass">PASS ' + pCnt + '</span><span class="chip fail">FAIL ' + fCnt + "</span>" +
        (best ? ('<span class="chip gold">Best: ' + esc(best.id) + " (" + esc(best.alias) + ")</span>") : "") +
        "</div>" +
        buildDeckShellHtml(dayDeckKey, "Daily Batch " + selDate + " — 9-Panel Dashboard", dayDeckModels, {}) +
        renderRichModelTable("daily_" + track, track, dayRows, f.sortCol, f.sortDir, {
          totalMatched: dayRows.length,
          showReasons: true,
          colorMap: dayColorMap
        });

      hydrateNinePanelDeck(dayDeckKey, track, dayDeckModels, {});
      renderSplitPreview();
      if ($("daySelect")) $("daySelect").onchange = function () { navigate("#track=" + track + "&tab=daily&date=" + encodeURIComponent(this.value)); };
      if ($("dayPrev")) $("dayPrev").onclick = function () { if (dIdx < dates.length - 1) navigate("#track=" + track + "&tab=daily&date=" + dates[dIdx + 1]); };
      if ($("dayNext")) $("dayNext").onclick = function () { if (dIdx > 0) navigate("#track=" + track + "&tab=daily&date=" + dates[dIdx - 1]); };
      return;
    }

    if (tab === "analytics") {
      root.innerHTML =
        headerHtml +
        '<div class="charts-2col">' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Population Risk vs Return Scatter (PASS เขียว · FAIL แดง)</h3><span class="chip mono">' + fmtNum(data.total, 0) + ' ตัว</span></div><div class="chart-canvas-wrap tall"><canvas id="cvAnScatter"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Strategy Family Breakdown (PASS vs FAIL)</h3><span class="chip mono">' + data.families.length + ' ตระกูล</span></div><div class="chart-canvas-wrap tall"><canvas id="cvAnFam"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Timeframe Pass / Fail Count</h3></div><div class="chart-canvas-wrap"><canvas id="cvAnTf"></canvas></div></div>' +
        '<div class="chart-box"><div class="chart-head"><h3 class="chart-title">Family Pass Rate Ranking</h3></div><div class="table-scroll" style="max-height:210px"><table class="qtable"><thead><tr><th>Family</th><th class="num">Pass</th><th class="num">Total</th><th class="num">Best KPI</th></tr></thead><tbody>' +
        (data.families || []).map(function (fm) {
          return "<tr><td><b>" + esc(fm.code) + "</b> · " + esc(fm.label) + '</td><td class="num pos">' + fm.passed + '</td><td class="num">' + fm.total + '</td><td class="num">' + (fm.best_metric != null ? fmtNum(fm.best_metric, 2) : "—") + "</td></tr>";
        }).join("") +
        "</tbody></table></div></div></div>";

      drawScatterChart($("cvAnScatter"), data.models || [], track, null);
      var fams = (data.families || []).slice(0, 14);
      drawMetricBarsChart($("cvAnFam"), fams.map(function (x) { return x.code; }), [
        { label: "PASS", values: fams.map(function (x) { return x.passed; }), color: "#22c55e" },
        { label: "FAIL", values: fams.map(function (x) { return x.failed; }), color: "rgba(244,63,94,0.55)" }
      ], { horizontal: true, stacked: true });
      var tfMap = {};
      (data.models || []).forEach(function (m) {
        var k = m.tf || "—";
        if (!tfMap[k]) tfMap[k] = { pass: 0, fail: 0 };
        if (m.gate_status === "PASS") tfMap[k].pass++; else tfMap[k].fail++;
      });
      var tfKeys = Object.keys(tfMap).sort();
      drawMetricBarsChart($("cvAnTf"), tfKeys, [
        { label: "PASS", values: tfKeys.map(function (k) { return tfMap[k].pass; }), color: "#22c55e" },
        { label: "FAIL", values: tfKeys.map(function (k) { return tfMap[k].fail; }), color: "rgba(244,63,94,0.55)" }
      ], { horizontal: true, stacked: true });
      return;
    }

    // FAILURES / AUDIT TAB
    var failed = (data.models || []).filter(function (m) { return m.gate_status !== "PASS"; });
    var reasonsMap = data.fail_reason_counts || {};
    var reasonKeys = Object.keys(reasonsMap);
    var maxReason = reasonKeys.reduce(function (mx, k) { return Math.max(mx, reasonsMap[k] || 0); }, 1);
    var reasonBars = reasonKeys.map(function (k) {
      var cnt = reasonsMap[k] || 0;
      var pct = Math.min(100, cnt / maxReason * 100);
      var act = f.failReason === k ? ' style="outline:1px solid var(--accent);border-radius:6px;padding:2px 5px"' : "";
      return '<div class="fail-row" data-fail-reason="' + esc(k) + '"' + act + '><div class="fail-code" title="' + esc(FAIL_LABELS[k] || k) + '">' + esc(k) + '</div><div class="fail-track"><div class="fail-fill" style="width:' + pct.toFixed(1) + '%"></div></div><div class="fail-cnt">' + fmtNum(cnt, 0) + "</div></div>";
    }).join("") || '<div class="muted">ไม่มีโมเดลตกเกณฑ์ในสายนี้</div>';

    var filteredFail = failed.filter(function (m) {
      if (f.failReason !== "ALL" && (m.disqualify_reasons || []).indexOf(f.failReason) < 0) return false;
      if (f.family !== "ALL" && m.family_code !== f.family) return false;
      if (f.search) {
        var qf = f.search.trim().toLowerCase();
        var hayF = (m.id + " " + m.alias + " " + m.legacy_id + " " + m.family + " " + (m.disqualify_reasons || []).join(" ")).toLowerCase();
        if (hayF.indexOf(qf) < 0) return false;
      }
      return true;
    });
    var failSorted = sortRowsByColumn(filteredFail, f.sortCol || "max_drawdown_pct", f.sortDir || -1).slice(0, 80);

    root.innerHTML =
      headerHtml +
      '<div class="panel"><div class="panel-head"><h3 class="panel-title">สาเหตุการตกเกณฑ์ (คลิกแถบเพื่อกรอง)</h3><button type="button" class="btn xs" id="btnResetFailReason">ล้างตัวกรอง</button></div><div class="panel-body"><div class="fail-bars">' + reasonBars + "</div></div></div>" +
      renderRichModelTable("fail_" + track, track, failSorted, f.sortCol, f.sortDir, {
        totalMatched: filteredFail.length,
        showReasons: true
      });
    renderSplitPreview();
    if ($("btnResetFailReason")) $("btnResetFailReason").onclick = function () { f.failReason = "ALL"; f.family = "ALL"; f.search = ""; renderTrackExplorer(track, data); };
    document.querySelectorAll("[data-fail-reason]").forEach(function (el) {
      el.onclick = function () {
        var code = el.getAttribute("data-fail-reason");
        f.failReason = f.failReason === code ? "ALL" : code;
        renderTrackExplorer(track, data);
      };
    });
  }

  function bindRankingControls(track, data, deckModels) {
    var f = getTrackFilter(track);
    if ($("fRankMode")) {
      $("fRankMode").onchange = function () {
        f.rankMode = this.value;
        var modes = TRACK_RANK_MODES[track] || TRACK_RANK_MODES.xau;
        var m = modes.filter(function (x) { return x.id === f.rankMode; })[0];
        if (m) { f.sortCol = m.col; f.sortDir = m.dir; }
        renderTrackExplorer(track, data);
      };
    }
    if ($("fFamily")) $("fFamily").onchange = function () { f.family = this.value; renderTrackExplorer(track, data); };
    if ($("fTf")) $("fTf").onchange = function () { f.tf = this.value; renderTrackExplorer(track, data); };
    if ($("fMaxDd")) $("fMaxDd").onchange = function () { f.maxDd = Number(this.value); renderTrackExplorer(track, data); };
    if ($("fMaxDd")) $("fMaxDd").oninput = function () { if ($("lblMaxDd")) $("lblMaxDd").textContent = this.value + "%"; };
    if ($("fMinR2")) $("fMinR2").onchange = function () { f.minR2 = Number(this.value); renderTrackExplorer(track, data); };
    if ($("fMinR2")) $("fMinR2").oninput = function () { if ($("lblMinR2")) $("lblMinR2").textContent = Number(this.value).toFixed(2); };
    if ($("fMinGate")) $("fMinGate").onchange = function () {
      if (track === "grid") f.minActive = Number(this.value); else f.minTrades = Number(this.value);
      renderTrackExplorer(track, data);
    };
    if ($("fMinGate")) $("fMinGate").oninput = function () {
      if ($("lblMinGate")) $("lblMinGate").textContent = this.value + (track === "grid" ? "%" : "");
    };
    if ($("fPosMtm")) $("fPosMtm").onchange = function () { f.posMtmOnly = !!this.checked; renderTrackExplorer(track, data); };
    if ($("fIncFail")) $("fIncFail").onchange = function () { f.includeFailed = !!this.checked; renderTrackExplorer(track, data); };
    if ($("fSearch")) {
      $("fSearch").oninput = function () {
        f.search = this.value;
        var pos = this.selectionStart;
        renderTrackExplorer(track, data);
        var s2 = $("fSearch");
        if (s2) { s2.focus(); try { s2.setSelectionRange(pos, pos); } catch (_e) {} }
      };
    }
    document.querySelectorAll("[data-topn]").forEach(function (btn) {
      btn.onclick = function () {
        var v = btn.getAttribute("data-topn");
        f.topN = v === "all" ? "all" : Number(v);
        renderTrackExplorer(track, data);
      };
    });
    if ($("btnSendTop9Cmp")) {
      $("btnSendTop9Cmp").onclick = function () {
        state.compareIds = deckModels.map(function (m) { return m.id; });
        saveCompareIds();
        navigate("#view=compare");
      };
    }
  }

  /* =====================================================================
     VIEW 2B: ALL-TRACKS UNIFIED MODEL LIBRARY (#view=library)
     ===================================================================== */
  function renderAllLibraryView() {
    var root = $("appRoot");
    root.innerHTML = '<div class="empty-state">กำลังโหลดคลังโมเดลรวมทั้ง 5 สาย...</div>';
    loadAllTracks().then(function (allModels) {
      var lf = state.libFilter;
      var q = (lf.search || "").trim().toLowerCase();
      var tfsMap = {};
      allModels.forEach(function (m) { if (m.tf) tfsMap[m.tf] = 1; });
      var tfs = Object.keys(tfsMap).sort();

      var filtered = allModels.filter(function (m) {
        if (lf.track !== "ALL" && m.track !== lf.track) return false;
        if (lf.tf !== "ALL" && m.tf !== lf.tf) return false;
        if (!lf.includeFailed && m.gate_status !== "PASS") return false;
        if (m.max_drawdown_pct > lf.maxDd) return false;
        if ((Number(m.equity_r2) || 0) < lf.minR2) return false;
        if (q) {
          var hay = (m.id + " " + m.alias + " " + m.legacy_id + " " + m.track + " " + m.family + " " + m.family_label + " " + m.tf + " " + m.title).toLowerCase();
          if (hay.indexOf(q) < 0) return false;
        }
        return true;
      });

      var sorted = sortRowsByColumn(filtered, lf.sortCol, lf.sortDir);
      var totalPages = Math.max(1, Math.ceil(sorted.length / lf.pageSize));
      if (lf.page > totalPages) lf.page = totalPages;
      var startIdx = (lf.page - 1) * lf.pageSize;
      var pageRows = sorted.slice(startIdx, startIdx + lf.pageSize);
      var effTrackKey = lf.track === "ALL" ? "all" : lf.track;

      var trkPills = [{ id: "ALL", label: "ทุกสาย (" + fmtNum(allModels.length, 0) + ")" }].concat(
        (state.overview.tracks || []).map(function (t) {
          return { id: t.track, label: (TRACK_SHORT[t.track] || t.prefix) + " (" + fmtNum(t.passed, 0) + ")" };
        })
      ).map(function (p) {
        return '<button type="button" class="seg-pill' + (lf.track === p.id ? " active" : "") + '" data-lib-trk="' + esc(p.id) + '">' + esc(p.label) + "</button>";
      }).join("");

      var pagerHtml =
        '<div style="display:flex;align-items:center;justify-content:space-between;padding:8px 12px;border-top:1px solid var(--border);flex-wrap:wrap;gap:8px">' +
        '<span class="muted" style="font-size:12px">หน้า ' + lf.page + " / " + totalPages + " (รวม " + fmtNum(sorted.length, 0) + " โมเดล)</span>" +
        '<div style="display:flex;gap:5px">' +
        '<button type="button" class="btn xs" id="libPrevPg"' + (lf.page <= 1 ? " disabled" : "") + ">&larr; ก่อนหน้า</button>" +
        '<button type="button" class="btn xs" id="libNextPg"' + (lf.page >= totalPages ? " disabled" : "") + ">ถัดไป &rarr;</button>" +
        "</div></div>";

      root.innerHTML =
        '<div class="section-head">' +
        '<div><h1 class="section-title">All-Tracks Model Library — ห้องสมุดรวมทุกสาย</h1>' +
        '<p class="section-sub">ค้นหา กรอง และสแกนเทียบโมเดลข้ามทุกสายในตารางเดียว · คลิกแถวแล้วกดลูกศร <code>↑ / ↓</code> เพื่อไล่ดูกราฟและเงื่อนไขด้านขวาได้ทันที</p></div>' +
        '<div style="display:flex;gap:6px"><button type="button" class="btn sm" id="libResetBtn">รีเซ็ตตัวกรอง</button>' +
        '<button type="button" class="btn sm primary" data-open-cmp-btn="1" data-nav="#view=compare">เปิด Compare 9-Panel (' + state.compareIds.length + ")</button></div></div>" +
        '<div class="controls-bar">' +
        '<div class="ctrl-group"><div class="seg-pills">' + trkPills + "</div></div>" +
        '<div class="ctrl-group"><select id="libTf" class="ctrl-select"><option value="ALL">ทุก TF</option>' +
        tfs.map(function (tf) { return '<option value="' + esc(tf) + '"' + (lf.tf === tf ? " selected" : "") + ">" + esc(tf) + "</option>"; }).join("") +
        "</select></div>" +
        '<div class="ctrl-group"><span class="ctrl-lbl">DD &le; <b id="libDdLbl">' + lf.maxDd + '%</b></span><input id="libDd" class="ctrl-range" type="range" min="5" max="100" step="5" value="' + lf.maxDd + '"></div>' +
        '<div class="ctrl-group"><span class="ctrl-lbl">R² &ge; <b id="libR2Lbl">' + lf.minR2.toFixed(2) + '</b></span><input id="libR2" class="ctrl-range" type="range" min="0" max="0.95" step="0.05" value="' + lf.minR2 + '"></div>' +
        '<div class="ctrl-group"><input id="libSearch" class="ctrl-input" style="width:190px" type="search" value="' + esc(lf.search) + '" placeholder="ค้นหา ID / Alias / กลยุทธ์..."></div>' +
        '<label class="ctrl-group" style="cursor:pointer"><input id="libIncFail" type="checkbox"' + (lf.includeFailed ? " checked" : "") + '> <span class="ctrl-lbl">รวมตัวตกเกณฑ์ (FAIL)</span></label>' +
        "</div>" +
        renderRichModelTable("lib_" + effTrackKey, effTrackKey, pageRows, lf.sortCol, lf.sortDir, {
          totalMatched: sorted.length,
          indexOffset: startIdx,
          showReasons: lf.includeFailed,
          footerHtml: pagerHtml
        });

      renderSplitPreview();

      document.querySelectorAll("[data-lib-trk]").forEach(function (b) {
        b.onclick = function () {
          lf.track = b.getAttribute("data-lib-trk");
          lf.page = 1;
          if (lf.track === "grid" && lf.sortCol === "sharpe") lf.sortCol = "avg_weekly_cf_usd";
          else if (lf.track !== "grid" && lf.sortCol === "avg_weekly_cf_usd") lf.sortCol = "sharpe";
          renderAllLibraryView();
        };
      });
      if ($("libTf")) $("libTf").onchange = function () { lf.tf = this.value; lf.page = 1; renderAllLibraryView(); };
      if ($("libDd")) $("libDd").onchange = function () { lf.maxDd = Number(this.value); lf.page = 1; renderAllLibraryView(); };
      if ($("libDd")) $("libDd").oninput = function () { if ($("libDdLbl")) $("libDdLbl").textContent = this.value + "%"; };
      if ($("libR2")) $("libR2").onchange = function () { lf.minR2 = Number(this.value); lf.page = 1; renderAllLibraryView(); };
      if ($("libR2")) $("libR2").oninput = function () { if ($("libR2Lbl")) $("libR2Lbl").textContent = Number(this.value).toFixed(2); };
      if ($("libIncFail")) $("libIncFail").onchange = function () { lf.includeFailed = !!this.checked; lf.page = 1; renderAllLibraryView(); };
      if ($("libSearch")) {
        $("libSearch").oninput = function () {
          lf.search = this.value;
          lf.page = 1;
          var pos = this.selectionStart;
          renderAllLibraryView();
          var s2 = $("libSearch");
          if (s2) { s2.focus(); try { s2.setSelectionRange(pos, pos); } catch (_e) {} }
        };
      }
      if ($("libResetBtn")) $("libResetBtn").onclick = function () {
        state.libFilter = { track: "ALL", tf: "ALL", search: "", maxDd: 50, minR2: 0, includeFailed: false, sortCol: "sharpe", sortDir: -1, page: 1, pageSize: 40 };
        renderAllLibraryView();
      };
      if ($("libPrevPg")) $("libPrevPg").onclick = function () { if (lf.page > 1) { lf.page--; renderAllLibraryView(); } };
      if ($("libNextPg")) $("libNextPg").onclick = function () { if (lf.page < totalPages) { lf.page++; renderAllLibraryView(); } };
    });
  }

  /* =====================================================================
     VIEW 3: FULL-SCREEN DEEP-DIVE TEARSHEET (6 CHARTS + ANNUAL×MONTHLY REGIME HEATMAP)
     ===================================================================== */
  function buildRegimeHeatmapHtml(dates, dailyRet) {
    if (!dates || dates.length < 15) return "";
    var ymMap = {}, yrs = {};
    for (var i = 0; i < dates.length; i++) {
      var dStr = String(dates[i]);
      var yr = dStr.slice(0, 4), mo = Number(dStr.slice(5, 7));
      if (!yr || !mo) continue;
      yrs[yr] = (yrs[yr] || 1.0) * (1.0 + (dailyRet[i] || 0));
      var key = yr + "-" + mo;
      ymMap[key] = (ymMap[key] || 1.0) * (1.0 + (dailyRet[i] || 0));
    }
    var yrList = Object.keys(yrs).sort();
    if (!yrList.length) return "";
    var mNames = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    var rows = yrList.map(function (y) {
      var cells = [];
      for (var m = 1; m <= 12; m++) {
        var v = ymMap[y + "-" + m];
        if (v == null) { cells.push('<td class="muted">—</td>'); continue; }
        var pct = (v - 1.0) * 100.0;
        var alpha = Math.min(0.55, Math.abs(pct) / 14.0);
        var bg = pct >= 0 ? ("rgba(34,197,94," + alpha.toFixed(2) + ")") : ("rgba(244,63,94," + alpha.toFixed(2) + ")");
        cells.push('<td style="background:' + bg + '">' + (pct >= 0 ? "+" : "") + pct.toFixed(1) + "%</td>");
      }
      var yPct = (yrs[y] - 1.0) * 100.0;
      return "<tr><th>" + esc(y) + "</th>" + cells.join("") + '<th class="' + (yPct >= 0 ? "pos" : "neg") + '">' + (yPct >= 0 ? "+" : "") + yPct.toFixed(1) + "%</th></tr>";
    }).join("");

    return (
      '<div class="panel"><div class="panel-head"><h3 class="panel-title">Annual &times; Monthly Regime Return Matrix (%)</h3><span class="chip">ตรวจสอบความสม่ำเสมอรายปี (Full-Backtest Regime Stability)</span></div>' +
      '<div class="panel-body table-scroll"><table class="regime-table"><thead><tr><th>Year</th>' +
      mNames.map(function (mn) { return "<th>" + mn + "</th>"; }).join("") +
      "<th>Total</th></tr></thead><tbody>" + rows + "</tbody></table></div></div>"
    );
  }

  function buildFullTearsheetHtml(m) {
    var inCmp = state.compareIds.indexOf(m.id) >= 0;
    var idx = state.activeRowIds.indexOf(m.id);
    var prevId = idx > 0 ? state.activeRowIds[idx - 1] : "";
    var nextId = idx >= 0 && idx < state.activeRowIds.length - 1 ? state.activeRowIds[idx + 1] : "";

    var statusChip = m.gate_status === "PASS" ? '<span class="chip pass">PASS</span>' : '<span class="chip fail">FAIL</span>';
    if (m.track === "grid" && m.gate_status === "PASS" && Number(m.mtm_pnl_usd) < 0) statusChip += ' <span class="chip warn mono">NEG_MTM</span>';
    var failChips = (m.disqualify_reasons || []).map(function (rs) { return '<span class="chip fail mono">' + esc(FAIL_LABELS[rs] || rs) + "</span>"; }).join(" ");

    var col1 = [], col2 = [], col3 = [];
    if (m.track === "gsr") {
      col1 = [
        ["Net PnL ($)", isFin(m.net_pnl_usd) ? fmtUsd(m.net_pnl_usd, 2, true) : "—"],
        ["Total Return / CAGR", fmtPct(m.return_pct, 2, true) + " / " + fmtPct(m.cagr_pct, 2, true)],
        ["Max DD ($ / %)", (isFin(m.max_dd_usd) ? "-" + fmtUsd(Math.abs(m.max_dd_usd), 2) + " / " : "") + "-" + fmtNum(m.max_drawdown_pct, 2) + "%"],
        ["PnL / Max DD", isFin(m.pnl_to_dd) ? fmtNum(m.pnl_to_dd, 2) + "x" : "—"],
        ["Sharpe / DSR / PSR", fmtNum(m.sharpe, 3) + (isFin(m.dsr_pct) ? " · DSR " + fmtNum(m.dsr_pct, 1) + "%" : "") + (isFin(m.psr_pct) ? " · PSR " + fmtNum(m.psr_pct, 1) + "%" : "")],
        ["Sortino / Calmar", fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2)],
        ["Worst Trade ($)", isFin(m.worst_trade_usd) ? fmtUsd(m.worst_trade_usd, 2, true) : "—"]
      ];
      col2 = [
        ["Trades (Long / Short)", fmtNum(m.trades, 0) + " (" + (m.long_trades || 0) + "L / " + (m.short_trades || 0) + "S)"],
        ["Overnight Trades", fmtNum(m.overnight_trades || 0, 0)],
        ["Win Rate / Profit Factor", fmtNum(m.win_rate_pct, 1) + "% · PF " + fmtNum(m.profit_factor, 2)],
        ["Ann Vol / Ulcer Index", fmtNum(m.ann_vol_pct, 2) + "% · Ulcer " + fmtNum(m.ulcer_index_pct, 2) + "%"],
        ["Equity R²", fmtNum(m.equity_r2, 3)],
        ["Exposure / Avg Hold", fmtNum(m.exposure_pct, 1) + "% · " + (isFin(m.avg_hold_hours) ? fmtNum(m.avg_hold_hours, 1) + "h" : fmtNum(m.avg_hold_bars, 1) + "b")],
        ["Beta·Corr (Au / Ag)", "Au " + fmtNum(m.beta_xau, 2) + "/" + fmtNum(m.corr_xau, 2) + " · Ag " + fmtNum(m.beta_xag, 2) + "/" + fmtNum(m.corr_xag, 2)]
      ];
      col3 = [
        ["Collateral / Safe Cash 100x", (m.full_cash_1x ? "1x Full-Cash " : "") + fmtUsd(m.initial_capital, 0) + (isFin(m.safe_cash_100x_usd) ? " · Safe " + fmtUsd(m.safe_cash_100x_usd, 0) : "")],
        ["Peak oz (XAU / XAG)", (isFin(m.peak_oz_xau) ? fmtNum(m.peak_oz_xau, 2) : "—") + " / " + (isFin(m.peak_oz_xag) ? fmtNum(m.peak_oz_xag, 1) : "—")],
        ["Avg oz (XAU / XAG)", (isFin(m.avg_oz_xau) ? fmtNum(m.avg_oz_xau, 3) : "—") + " / " + (isFin(m.avg_oz_xag) ? fmtNum(m.avg_oz_xag, 1) : "—")],
        ["Peak Notional / Lev", (isFin(m.peak_notional_usd) ? fmtUsd(m.peak_notional_usd, 0) : "—") + " (" + (isFin(m.peak_entry_leverage) ? fmtNum(m.peak_entry_leverage, 2) + "x" : "1x") + ")"],
        ["Split / Hedge / Size", [m.split_mode, m.hedge_mode, m.size_mode].filter(Boolean).join(" · ") || "—"],
        ["Total Spread / Swap ($)", (isFin(m.total_spread_usd) ? "-" + fmtUsd(Math.abs(m.total_spread_usd), 0) : "—") + " / " + (isFin(m.total_swap_usd) ? fmtUsd(m.total_swap_usd, 0, true) : "—")],
        ["Window", (m.window_start || "—") + " → " + (m.window_end || "—") + " (" + fmtNum(m.days_covered, 0) + "d)"]
      ];
    } else if (m.track === "grid") {
      col1 = [
        ["CF / Week · CF / 30D", fmtUsd(m.avg_weekly_cf_usd, 2) + "/wk · " + fmtUsd(m.cashflow_per_30d_usd, 0) + "/mo"],
        ["Realized CF ($ / %)", fmtUsd(m.cashflow_net_usd, 2) + " (" + fmtPct(m.cashflow_pct, 2, true) + ")"],
        ["Unrealized End / Worst", fmtUsd(m.unrealized_end_usd, 2, true) + " / " + (isFin(m.worst_unrealized_usd) ? fmtUsd(m.worst_unrealized_usd, 0, true) : "—")],
        ["MTM Net PnL ($ / %)", fmtUsd(m.mtm_pnl_usd, 2, true) + " (" + fmtPct(m.return_pct, 2, true) + ")"],
        ["Max DD (% / $) · Crash DD", "-" + fmtNum(m.max_drawdown_pct, 2) + "% (-" + fmtUsd(Math.abs(m.max_drawdown_abs || 0), 0) + ") · Crash " + (isFin(m.crash_dd_pct) ? "-" + fmtNum(m.crash_dd_pct, 1) + "%" : "—")],
        ["CF / DD Ratio", fmtNum(m.cashflow_to_dd, 2) + "x"],
        ["Weekly Pos% / Median / CV", fmtNum(m.weekly_positive_cf_pct, 1) + "% · Med " + fmtUsd(m.weekly_median_cf_usd, 1) + (isFin(m.weekly_cv) ? " · CV " + fmtNum(m.weekly_cv, 2) : "")]
      ];
      col2 = [
        ["Active Trading %", fmtNum(m.active_trading_pct, 1) + "%"],
        ["Closed Trades · Win Rate", fmtNum(m.trades, 0) + " · WR " + fmtNum(m.win_rate_pct, 1) + "%"],
        ["Buy / Sell Fills", fmtNum(m.buy_fills, 0) + " Buy / " + fmtNum(m.sell_fills, 0) + " Sell"],
        ["Buy / Sell Volume (ETH)", fmtNum(m.buy_volume_eth, 2) + " / " + fmtNum(m.sell_volume_eth, 2) + " ETH"],
        ["Total Turnover ($)", fmtUsd(m.turnover_usd, 0)],
        ["Sharpe / Sortino / Calmar", fmtNum(m.sharpe, 2) + " / " + fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2)],
        ["Equity R² / Ulcer / Beta·r", fmtNum(m.equity_r2, 3) + " · Ulc " + fmtNum(m.ulcer_index_pct, 1) + "% · " + fmtNum(m.beta, 2) + "/" + fmtNum(m.corr, 2)]
      ];
      col3 = [
        ["Ending / Max Open ETH", fmtNum(m.ending_open_qty, 4) + " / " + fmtNum(m.max_open_qty, 3) + " ETH"],
        ["Max Util % / Max Notional", fmtNum(m.max_utilization_pct, 1) + "% · " + fmtUsd(m.max_open_notional, 0)],
        ["Zone High → Low", (isFin(m.zone_high) ? fmtNum(m.zone_high, 0) : "—") + " → " + (isFin(m.zone_low) ? fmtNum(m.zone_low, 0) : "—")],
        ["Spacing Spec", m.spacing_spec || "—"],
        ["TP Mode / Size Spec", (m.tp_mode_label || "—") + " · " + (m.size_spec || "—")],
        ["Fees / Funding ($)", "-" + fmtUsd(Math.abs(m.total_fees_paid || 0), 0) + " / " + fmtUsd(m.total_funding_pnl || 0, 0, true)],
        ["Window", (m.window_start || "—") + " → " + (m.window_end || "—") + " (" + fmtNum(m.days_covered, 0) + "d)"]
      ];
    } else {
      col1 = [
        ["Full Sharpe / DSR / PSR", fmtNum(m.sharpe, 3) + (isFin(m.dsr_pct) ? " · DSR " + fmtNum(m.dsr_pct, 1) + "%" : "") + (isFin(m.psr_pct) ? " · PSR " + fmtNum(m.psr_pct, 1) + "%" : "")],
        ["Total Return / CAGR", fmtPct(m.return_pct, 2, true) + " / " + fmtPct(m.cagr_pct, 2, true)],
        ["Buy & Hold / Excess", fmtPct(m.buy_hold_pct, 2, true) + " / " + fmtPct(m.excess_pct, 2, true)],
        ["Max Drawdown", "-" + fmtNum(m.max_drawdown_pct, 2) + "%"],
        ["Sortino / Calmar", fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2)],
        ["Ending Equity ($)", isFin(m.ending_equity_usd) ? fmtUsd(m.ending_equity_usd, 0) : "—"]
      ];
      col2 = [
        ["Trades (Long / Short)", fmtNum(m.trades, 0) + " (" + (m.long_trades || 0) + "L / " + (m.short_trades || 0) + "S)"],
        ["Win Rate / Profit Factor", fmtNum(m.win_rate_pct, 1) + "% · PF " + fmtNum(m.profit_factor, 2)],
        ["Avg Trade %", fmtPct(m.avg_trade_pct, 3, true)],
        ["Avg Hold Bars", fmtNum(m.avg_hold_bars, 1)],
        ["Exposure %", fmtNum(m.exposure_pct, 1) + "%"],
        ["SL / TP / TimeStop", [isFin(m.sl_pct) ? "SL " + m.sl_pct + "%" : "", isFin(m.tp_pct) ? "TP " + m.tp_pct + "%" : "", m.time_stop_bars ? "T" + m.time_stop_bars : ""].filter(Boolean).join(" · ") || "—"]
      ];
      col3 = [
        ["Ann Volatility", fmtNum(m.ann_vol_pct, 2) + "%"],
        ["Ulcer Index", fmtNum(m.ulcer_index_pct, 2) + "%"],
        ["Equity R²", fmtNum(m.equity_r2, 3)],
        ["Beta / Corr vs Underlying", fmtNum(m.beta, 2) + " / " + fmtNum(m.corr, 2)],
        ["Direction / Cost", (m.dir || "—") + (isFin(m.cost_bps) ? " · " + m.cost_bps + " bps" : "")],
        ["Window", (m.window_start || "—") + " → " + (m.window_end || "—") + " (" + fmtNum(m.days_covered, 0) + "d)"]
      ];
    }

    var mkBox = function (title, pairs) {
      return '<div class="mbox"><h4>' + esc(title) + "</h4>" +
        pairs.map(function (kv) {
          return '<div class="mrow"><span class="mk">' + esc(kv[0]) + '</span><span class="mv">' + esc(kv[1]) + "</span></div>";
        }).join("") + "</div>";
    };

    return (
      '<div class="section-head">' +
      '<div style="min-width:0"><div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap">' +
      '<span class="mono" style="font-size:20px;font-weight:800">' + esc(m.id) + "</span>" + statusChip +
      '<span class="chip accent mono">Alias: ' + esc(m.alias) + "</span>" +
      '<span class="chip">' + esc(m.family_label) + "</span>" +
      '<span class="chip mono">' + esc(m.tf) + "</span></div>" +
      '<div style="font-size:12px;color:var(--text-muted);margin-top:4px;overflow-wrap:anywhere">' + esc(m.title) + " · <code>" + esc(m.legacy_id) + "</code></div>" +
      (failChips ? '<div style="display:flex;flex-wrap:wrap;gap:5px;margin-top:6px">' + failChips + "</div>" : "") +
      "</div>" +
      '<div style="display:flex;gap:6px;flex-wrap:wrap;flex-shrink:0">' +
      (prevId ? ('<button type="button" class="btn sm" data-full-sid="' + esc(prevId) + '">&larr; ก่อนหน้า</button>') : "") +
      (nextId ? ('<button type="button" class="btn sm" data-full-sid="' + esc(nextId) + '">ถัดไป &rarr;</button>') : "") +
      '<button type="button" class="btn sm ' + (inCmp ? "active" : "primary") + '" id="tsFullCmpBtn">' + (inCmp ? "อยู่ใน Compare แล้ว ✓" : "+ Compare") + "</button>" +
      '<button type="button" class="btn sm" id="tsFullCopyCli">Copy CLI</button>' +
      '<button type="button" class="btn sm" data-nav="#track=' + esc(m.track) + '">&larr; กลับสาย ' + esc(m.track.toUpperCase()) + "</button>" +
      "</div></div>" +

      '<div class="nine-grid" style="padding:0;margin-bottom:14px">' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">01</span>Equity Curve vs Benchmark (%)</h3><span class="chip mono" id="tsFullSerTag">กำลังโหลด...</span></div><div class="chart-canvas-wrap"><canvas id="tsFullC1"></canvas></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">02</span>Underwater Drawdown (%)</h3><span class="chip warn">Max -' + fmtNum(m.max_drawdown_pct, 2) + '%</span></div><div class="chart-canvas-wrap"><canvas id="tsFullC2"></canvas></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">03</span>' + (m.track === "grid" ? "Accumulated Realized CF ($)" : "Monthly Return Bars (%)") + '</h3></div><div class="chart-canvas-wrap"><canvas id="tsFullC3"></canvas></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">04</span>' + (m.track === "grid" ? "Weekly Realized CF ($/wk)" : "Annual Regime Returns (%)") + '</h3></div><div class="chart-canvas-wrap"><canvas id="tsFullC4"></canvas></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">05</span>' + (m.track === "grid" ? "Open Inventory (ETH)" : "Rolling 90D Sharpe") + '</h3></div><div class="chart-canvas-wrap"><canvas id="tsFullC5"></canvas></div></div>' +
      '<div class="chart-box"><div class="chart-head"><h3 class="chart-title"><span class="chart-num">06</span>' + (m.track === "grid" ? "Capital Utilization ($)" : "Risk-Adjusted Profile") + '</h3></div><div class="chart-canvas-wrap"><canvas id="tsFullC6"></canvas></div></div>' +
      "</div>" +

      '<div id="tsFullRegimeBox"></div>' +

      '<div class="metrics-3col">' +
      mkBox("Return & Risk Metrics", col1) +
      mkBox("Stability & Trading Activity", col2) +
      mkBox("Execution, Inventory & Capital", col3) +
      "</div>" +

      '<div class="blueprint-grid">' +
      '<div class="bp-card"><div class="bp-lbl">เงื่อนไขเข้า (Entry Rule)</div><div class="bp-txt" id="tsFullBpEntry">กำลังโหลด...</div></div>' +
      '<div class="bp-card"><div class="bp-lbl">เงื่อนไขออก / Risk (Exit Rule)</div><div class="bp-txt" id="tsFullBpExit">กำลังโหลด...</div></div>' +
      '<div class="bp-card"><div class="bp-lbl">ขนาดไม้ &amp; การคุมเงิน (Sizing)</div><div class="bp-txt" id="tsFullBpSize">กำลังโหลด...</div></div>' +
      '<div class="bp-card"><div class="bp-lbl">สูตรสัญญาณ &amp; สมมติฐาน (Signal Formula)</div><div class="bp-txt" id="tsFullBpSig">กำลังโหลด...</div></div>' +
      "</div>" +

      '<details class="panel"><summary class="panel-head" style="cursor:pointer"><span class="panel-title">Raw Spec JSON &amp; CLI Command</span><span class="chip mono">' + esc(m.alias) + "</span></summary>" +
      '<div class="panel-body"><div style="font-size:12px;margin-bottom:6px">CLI: <code>' + esc(m.reuse_cmd) + '</code></div><pre class="code-box" id="tsFullSpecPre">กำลังโหลด Spec JSON...</pre></div></details>'
    );
  }

  function renderFullModelView(sid) {
    var root = $("appRoot");
    root.innerHTML = '<div class="empty-state">กำลังโหลด Tearsheet ของ ' + esc(sid) + "...</div>";
    ensureModel(sid).then(function (m) {
      if (!m) {
        root.innerHTML = '<div class="empty-state">ไม่พบโมเดลรหัส "' + esc(sid) + '" ค่ะ</div>';
        return;
      }
      root.innerHTML = buildFullTearsheetHtml(m);
      if ($("tsFullCmpBtn")) {
        $("tsFullCmpBtn").onclick = function () {
          toggleCompare(m.id);
          renderFullModelView(m.id);
        };
      }
      if ($("tsFullCopyCli")) {
        $("tsFullCopyCli").onclick = function () {
          if (navigator.clipboard) navigator.clipboard.writeText(m.reuse_cmd).catch(function () {});
          showToast("คัดลอกคำสั่ง CLI แล้ว");
        };
      }
      if (!m.has_series) return;
      loadSeries(m.id).then(function (sdoc) {
        if (!$("tsFullC1")) return;
        var u = unpackSeries(sdoc, m);
        var tc = themeColors();
        if ($("tsFullSerTag")) $("tsFullSerTag").textContent = u.dates.length + " วัน";
        if ($("tsFullSpecPre")) $("tsFullSpecPre").textContent = JSON.stringify(sdoc.spec || {}, null, 2);
        if ($("tsFullBpEntry")) $("tsFullBpEntry").textContent = sdoc.entry_rule || "—";
        if ($("tsFullBpExit")) $("tsFullBpExit").textContent = sdoc.exit_rule || "—";
        if ($("tsFullBpSize")) $("tsFullBpSize").textContent = sdoc.size_rule || "—";
        if ($("tsFullBpSig")) {
          $("tsFullBpSig").innerHTML = esc(sdoc.signal_formula || "—") +
            (sdoc.hypothesis ? ("<br><span class='muted'>สมมติฐาน: " + esc(sdoc.hypothesis) + "</span>") : "");
        }
        if ($("tsFullRegimeBox")) $("tsFullRegimeBox").innerHTML = buildRegimeHeatmapHtml(u.dates, u.dailyRet);

        var eqLines = [{ label: m.id, values: u.eqPct, color: tc.accent, width: 2.1 }];
        if (u.benchPct && u.benchPct.length) eqLines.push({ label: "Benchmark", values: u.benchPct, color: tc.text, width: 1.3, dash: [4, 4] });
        drawMultiLineChart($("tsFullC1"), eqLines, u.dates, { ySuffix: "%" });
        drawMultiLineChart($("tsFullC2"), [{ label: "Drawdown %", values: u.ddPct, color: tc.neg, fill: "rgba(244,63,94,0.18)", width: 1.8 }], u.dates, { ySuffix: "%", gateLine: m.track === "grid" ? -40 : (m.track === "gsr" ? -35 : -50) });

        if (m.track === "grid") {
          drawMultiLineChart($("tsFullC3"), [{ label: "Realized CF ($)", values: u.cfUsd || [], color: tc.pos, fill: "rgba(34,197,94,0.15)", width: 2.0 }], u.dates, { yPrefix: "$", yDigits: 0 });
          var wks = u.weeks || (u.weekly || []).map(function (_, i) { return "W" + (i + 1); });
          var wkMean = (u.weekly && u.weekly.length) ? (u.weekly.reduce(function (a, b) { return a + b; }, 0) / u.weekly.length) : null;
          drawMetricBarsChart($("tsFullC4"), wks, [{ label: "Weekly CF", values: u.weekly || [] }], { yPrefix: "$", meanLine: wkMean });
          drawMultiLineChart($("tsFullC5"), [{ label: "Open ETH", values: u.inventory || [], color: "#2dd4bf", fill: "rgba(45,212,191,0.15)", width: 1.8 }], u.dates, { ySuffix: " ETH", yDigits: 2 });
          drawMultiLineChart($("tsFullC6"), [{ label: "Capital ($)", values: u.capital || [], color: "#a78bfa", fill: "rgba(167,139,250,0.15)", width: 1.8 }], u.dates, { yPrefix: "$", yDigits: 0, gateLine: m.initial_capital || 10000 });
        } else {
          var mBuck = {}, yBuck = {};
          for (var i = 0; i < u.dates.length; i++) {
            var ym = String(u.dates[i]).slice(0, 7), yr = String(u.dates[i]).slice(0, 4);
            mBuck[ym] = (mBuck[ym] || 1.0) * (1.0 + (u.dailyRet[i] || 0));
            yBuck[yr] = (yBuck[yr] || 1.0) * (1.0 + (u.dailyRet[i] || 0));
          }
          var ymK = Object.keys(mBuck).sort(), yrK = Object.keys(yBuck).sort();
          drawMetricBarsChart($("tsFullC3"), ymK, [{ label: "Month %", values: ymK.map(function (k) { return (mBuck[k] - 1) * 100; }) }], { ySuffix: "%" });
          drawMetricBarsChart($("tsFullC4"), yrK, [{ label: "Year %", values: yrK.map(function (k) { return (yBuck[k] - 1) * 100; }) }], { ySuffix: "%" });

          // Rolling 90D annualized Sharpe
          var roll = [], win = 90;
          for (var r = 0; r < u.dailyRet.length; r++) {
            if (r < win) { roll.push(0); continue; }
            var sumR = 0, sumSq = 0;
            for (var j = r - win + 1; j <= r; j++) sumR += u.dailyRet[j];
            var mnR = sumR / win;
            for (var j2 = r - win + 1; j2 <= r; j2++) { var d = u.dailyRet[j2] - mnR; sumSq += d * d; }
            var sd = Math.sqrt(sumSq / (win - 1));
            roll.push(sd > 1e-9 ? Math.max(-5, Math.min(8, (mnR / sd) * Math.sqrt(252))) : 0);
          }
          drawMultiLineChart($("tsFullC5"), [{ label: "90D Sharpe", values: roll, color: "#f5b942", width: 1.7 }], u.dates, { ySuffix: "" });
          drawMetricBarsChart($("tsFullC6"), ["Sharpe", "Sortino", "Calmar", "PF", "R²"], [{
            label: m.alias,
            values: [m.sharpe || 0, Math.min(8, m.sortino || 0), Math.min(8, m.calmar || 0), Math.min(8, m.profit_factor || 0), m.equity_r2 || 0],
            color: "#38bdf8"
          }], { horizontal: true, digits: 2 });
        }
      });
    });
  }

  /* =====================================================================
     VIEW 4: FULL 9-PANEL COMPARE & PORTFOLIO LAB (DASHBOARD METRICS + H2H MATRIX + 9-PANEL)
     ===================================================================== */
  var cmpSortState = { col: "sharpe", dir: -1, viewMode: "auto" }; // viewMode: "auto" | "matrix" | "table"

  function buildCompareWinnerKpisHtml(visibleModels, effTrack, colorMap) {
    if (!visibleModels.length) return "";
    var single = visibleModels.length === 1;
    var pickBest = function (valFn, lowerBetter) {
      var bestM = null, bestV = lowerBetter ? Infinity : -Infinity;
      visibleModels.forEach(function (m) {
        var v = valFn(m);
        if (!isFin(v)) return;
        var n = Number(v);
        if ((lowerBetter && n < bestV) || (!lowerBetter && n > bestV)) {
          bestV = n;
          bestM = m;
        }
      });
      return bestM ? { m: bestM, v: bestV } : { m: visibleModels[0], v: null };
    };

    var card = function (lbl, valTxt, valCls, winModel, noteTxt) {
      var dot = winModel && colorMap[winModel.id]
        ? '<span class="leg-sw" style="display:inline-block;background:' + colorMap[winModel.id] + '"></span>'
        : "";
      var who = winModel
        ? ('<div class="cmp-win-sub">' + dot + "<span>" + esc(winModel.alias || winModel.id) + '</span> <span class="muted" style="font-weight:400">' + esc(winModel.id) + "</span></div>")
        : "";
      return (
        '<div class="kpi-card">' +
        '<div class="kpi-lbl">' + esc(lbl) + "</div>" +
        '<div class="kpi-val ' + (valCls || "") + '">' + esc(valTxt) + "</div>" +
        who +
        (noteTxt ? '<div class="kpi-note">' + esc(noteTxt) + "</div>" : "") +
        "</div>"
      );
    };

    var cards = [];
    if (effTrack === "grid") {
      var bWk = pickBest(function (m) { return m.avg_weekly_cf_usd; }, false);
      var bCf = pickBest(function (m) { return m.cashflow_net_usd; }, false);
      var bMtm = pickBest(function (m) { return m.mtm_pnl_usd; }, false);
      var bDd = pickBest(function (m) { return m.max_drawdown_pct; }, true);
      var bCfDd = pickBest(function (m) { return m.cashflow_to_dd; }, false);
      var bR2 = pickBest(function (m) { return m.equity_r2; }, false);
      cards.push(card(single ? "★ CF / Week" : "★ CF / Week สูงสุด", isFin(bWk.v) ? fmtUsd(bWk.v, 2) + "/wk" : "—", "pos", bWk.m, bWk.m && isFin(bWk.m.cashflow_per_30d_usd) ? ("~" + fmtUsd(bWk.m.cashflow_per_30d_usd, 0) + "/เดือน") : ""));
      cards.push(card(single ? "Realized CF ($)" : "Realized CF สูงสุด", isFin(bCf.v) ? fmtUsd(bCf.v, 0, true) : "—", (bCf.v || 0) >= 0 ? "pos" : "neg", bCf.m, bCf.m ? ("+" + fmtNum(bCf.m.cashflow_pct, 1) + "% ของทุน") : ""));
      cards.push(card(single ? "MTM Net PnL ($)" : "MTM Net สูงสุด", isFin(bMtm.v) ? fmtUsd(bMtm.v, 0, true) : "—", (bMtm.v || 0) >= 0 ? "pos" : "neg", bMtm.m, bMtm.m ? ("Unrealized " + fmtUsd(bMtm.m.unrealized_end_usd, 0, true)) : ""));
      cards.push(card(single ? "Max Drawdown" : "Max DD ต่ำสุด", isFin(bDd.v) ? ("-" + fmtNum(bDd.v, 2) + "%") : "—", "warn", bDd.m, bDd.m && isFin(bDd.m.crash_dd_pct) ? ("Crash DD -" + fmtNum(bDd.m.crash_dd_pct, 1) + "%") : ""));
      cards.push(card(single ? "CF / DD Ratio" : "CF / DD สูงสุด", isFin(bCfDd.v) ? (fmtNum(bCfDd.v, 2) + "x") : "—", "accent", bCfDd.m, bCfDd.m ? ("End " + fmtNum(bCfDd.m.ending_open_qty, 3) + " ETH · Util " + fmtNum(bCfDd.m.max_utilization_pct, 1) + "%") : ""));
      cards.push(card(single ? "ความนิ่ง Equity R²" : "Equity R² สูงสุด", isFin(bR2.v) ? fmtNum(bR2.v, 3) : "—", "pos", bR2.m, bR2.m ? ("Active " + fmtNum(bR2.m.active_trading_pct, 1) + "% · Vol " + fmtNum(bR2.m.ann_vol_pct, 1) + "%") : ""));
    } else if (effTrack === "gsr") {
      var gSr = pickBest(function (m) { return m.sharpe; }, false);
      var gPnl = pickBest(function (m) { return isFin(m.net_pnl_usd) ? m.net_pnl_usd : m.return_pct; }, false);
      var gPdd = pickBest(function (m) { return isFin(m.pnl_to_dd) ? m.pnl_to_dd : m.calmar; }, false);
      var gDd = pickBest(function (m) { return m.max_drawdown_pct; }, true);
      var gR2 = pickBest(function (m) { return m.equity_r2; }, false);
      var gCash = pickBest(function (m) { return m.safe_cash_100x_usd; }, true);
      cards.push(card(single ? "★ Full Sharpe" : "★ Full Sharpe สูงสุด", isFin(gSr.v) ? fmtNum(gSr.v, 2) : "—", "pos", gSr.m, gSr.m && isFin(gSr.m.dsr_pct) ? ("DSR " + fmtNum(gSr.m.dsr_pct, 1) + "%") : ""));
      cards.push(card(single ? "Net PnL ($)" : "Net PnL ($) สูงสุด", gPnl.m && isFin(gPnl.m.net_pnl_usd) ? fmtUsd(gPnl.m.net_pnl_usd, 0, true) : fmtPct(gPnl.v, 1, true), (gPnl.v || 0) >= 0 ? "pos" : "neg", gPnl.m, gPnl.m ? ("Return " + fmtPct(gPnl.m.return_pct, 1, true)) : ""));
      cards.push(card(single ? "PnL / Max DD" : "PnL / DD สูงสุด", isFin(gPdd.v) ? (fmtNum(gPdd.v, 2) + "x") : "—", "accent", gPdd.m, gPdd.m ? ("PF " + fmtNum(gPdd.m.profit_factor, 2) + " · WR " + fmtNum(gPdd.m.win_rate_pct, 1) + "%") : ""));
      cards.push(card(single ? "Max Drawdown" : "Max DD ต่ำสุด", isFin(gDd.v) ? ("-" + fmtNum(gDd.v, 2) + "%") : "—", "warn", gDd.m, gDd.m && isFin(gDd.m.max_dd_usd) ? ("-" + fmtUsd(Math.abs(gDd.m.max_dd_usd), 0)) : ""));
      cards.push(card(single ? "ความนิ่ง Equity R²" : "Equity R² สูงสุด", isFin(gR2.v) ? fmtNum(gR2.v, 3) : "—", "pos", gR2.m, gR2.m ? ("Corr Au " + fmtNum(gR2.m.corr_xau, 2) + " / Ag " + fmtNum(gR2.m.corr_xag, 2)) : ""));
      cards.push(card(single ? "Safe Cash 100x" : "Safe Cash 100x ต่ำสุด", isFin(gCash.v) ? fmtUsd(gCash.v, 0) : "—", "accent", gCash.m, gCash.m ? ([gCash.m.split_mode, gCash.m.hedge_mode].filter(Boolean).join(" · ")) : ""));
    } else {
      var aSr = pickBest(function (m) { return m.sharpe; }, false);
      var aRet = pickBest(function (m) { return m.return_pct; }, false);
      var aCagr = pickBest(function (m) { return m.cagr_pct; }, false);
      var aDd = pickBest(function (m) { return m.max_drawdown_pct; }, true);
      var aR2 = pickBest(function (m) { return m.equity_r2; }, false);
      var aCal = pickBest(function (m) { return m.calmar; }, false);
      cards.push(card(single ? "★ Full Sharpe" : "★ Full Sharpe สูงสุด", isFin(aSr.v) ? fmtNum(aSr.v, 2) : "—", "pos", aSr.m, aSr.m && isFin(aSr.m.dsr_pct) ? ("DSR " + fmtNum(aSr.m.dsr_pct, 1) + "%") : (aSr.m ? aSr.m.track.toUpperCase() : "")));
      cards.push(card(single ? "Total Return %" : "Total Return สูงสุด", isFin(aRet.v) ? fmtPct(aRet.v, 1, true) : "—", (aRet.v || 0) >= 0 ? "pos" : "neg", aRet.m, aRet.m && isFin(aRet.m.excess_pct) ? ("Excess " + fmtPct(aRet.m.excess_pct, 1, true)) : ""));
      cards.push(card(single ? "CAGR % / ปี" : "CAGR % สูงสุด", isFin(aCagr.v) ? fmtPct(aCagr.v, 1, true) : "—", (aCagr.v || 0) >= 0 ? "pos" : "neg", aCagr.m, aCagr.m ? (fmtNum(aCagr.m.trades, 0) + " ไม้ · WR " + fmtNum(aCagr.m.win_rate_pct, 1) + "%") : ""));
      cards.push(card(single ? "Max Drawdown" : "Max DD ต่ำสุด", isFin(aDd.v) ? ("-" + fmtNum(aDd.v, 2) + "%") : "—", "warn", aDd.m, aDd.m ? ("Ulcer " + fmtNum(aDd.m.ulcer_index_pct, 2) + "%") : ""));
      cards.push(card(single ? "ความนิ่ง Equity R²" : "Equity R² สูงสุด", isFin(aR2.v) ? fmtNum(aR2.v, 3) : "—", "pos", aR2.m, aR2.m ? ("Ann Vol " + fmtNum(aR2.m.ann_vol_pct, 1) + "%") : ""));
      cards.push(card(single ? "Calmar Ratio" : "Calmar สูงสุด", isFin(aCal.v) ? fmtNum(aCal.v, 2) : "—", "accent", aCal.m, aCal.m ? ("Sortino " + fmtNum(aCal.m.sortino, 2) + " · PF " + fmtNum(aCal.m.profit_factor, 2)) : ""));
    }
    return '<div class="kpi-strip">' + cards.join("") + "</div>";
  }

  function buildHeadToHeadMatrixHtml(visibleModels, effTrack, colorMap) {
    if (!visibleModels.length) {
      return '<div class="empty-state">ซ่อนโมเดลไว้ทั้งหมด — คลิกเปิดโมเดลด้านบนหรือกด "แสดงทั้งหมด" เพื่อดูตาราง Dashboard Metrics ค่ะ</div>';
    }

    var sections = [];
    if (effTrack === "grid") {
      sections = [
        {
          title: "1. กระแสเงินสด & กำไรสุทธิ (Cashflow & MTM Return)",
          rows: [
            { label: "★ CF / Week ($/สัปดาห์)", num: function (m) { return m.avg_weekly_cf_usd; }, low: false, fmt: function (m) { return '<b class="pos">' + fmtUsd(m.avg_weekly_cf_usd, 2) + "/wk</b>"; } },
            { label: "CF / 30D ($/เดือน)", num: function (m) { return m.cashflow_per_30d_usd; }, low: false, fmt: function (m) { return fmtUsd(m.cashflow_per_30d_usd, 0) + "/mo"; } },
            { label: "Realized CF สุทธิ ($ / %)", num: function (m) { return m.cashflow_net_usd; }, low: false, fmt: function (m) { return '<span class="' + (m.cashflow_net_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.cashflow_net_usd, 0, true) + " (" + fmtPct(m.cashflow_pct, 1, true) + ")</span>"; } },
            { label: "Unrealized ของค้างสิ้นงวด ($)", num: function (m) { return m.unrealized_end_usd; }, low: false, fmt: function (m) { return '<span class="' + (m.unrealized_end_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.unrealized_end_usd, 0, true) + "</span>"; } },
            { label: "Worst Unrealized ระหว่างทาง ($)", num: function (m) { return m.worst_unrealized_usd; }, low: false, fmt: function (m) { return isFin(m.worst_unrealized_usd) ? '<span class="neg">' + fmtUsd(m.worst_unrealized_usd, 0, true) + "</span>" : "—"; } },
            { label: "MTM Net PnL สุทธิ ($ / %)", num: function (m) { return m.mtm_pnl_usd; }, low: false, fmt: function (m) { return '<b class="' + (m.mtm_pnl_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.mtm_pnl_usd, 0, true) + " (" + fmtPct(m.return_pct, 1, true) + ")</b>"; } },
            { label: "Weekly Positive % / Median ($)", num: function (m) { return m.weekly_positive_cf_pct; }, low: false, fmt: function (m) { return fmtNum(m.weekly_positive_cf_pct, 1) + "% · Med " + fmtUsd(m.weekly_median_cf_usd, 1); } }
          ]
        },
        {
          title: "2. ความเสี่ยง & ความนิ่งของพอร์ต (Drawdown, Stability & Risk Ratios)",
          rows: [
            { label: "Max Drawdown (% / $)", num: function (m) { return m.max_drawdown_pct; }, low: true, fmt: function (m) { return '<span class="warn">-' + fmtNum(m.max_drawdown_pct, 2) + "% (-" + fmtUsd(Math.abs(m.max_drawdown_abs || 0), 0) + ")</span>"; } },
            { label: "Crash Stress DD (%)", num: function (m) { return m.crash_dd_pct; }, low: true, fmt: function (m) { return isFin(m.crash_dd_pct) ? '<span class="warn">-' + fmtNum(m.crash_dd_pct, 2) + "%</span>" : "—"; } },
            { label: "CF / DD Ratio", num: function (m) { return m.cashflow_to_dd; }, low: false, fmt: function (m) { return "<b>" + fmtNum(m.cashflow_to_dd, 2) + "x</b>"; } },
            { label: "ความนิ่งพอร์ต (Equity R²)", num: function (m) { return m.equity_r2; }, low: false, fmt: function (m) { return fmtNum(m.equity_r2, 3); } },
            { label: "Ulcer Index (%) / Ann Vol (%)", num: function (m) { return m.ulcer_index_pct; }, low: true, fmt: function (m) { return fmtNum(m.ulcer_index_pct, 2) + "% / " + fmtNum(m.ann_vol_pct, 1) + "%"; } },
            { label: "Sharpe / Sortino / Calmar", num: function (m) { return m.sharpe; }, low: false, fmt: function (m) { return fmtNum(m.sharpe, 2) + " / " + fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2); } },
            { label: "Beta / Correlation vs ETH", num: function (m) { return Math.abs(m.beta || 0); }, low: true, fmt: function (m) { return fmtNum(m.beta, 2) + " / " + fmtNum(m.corr, 2); } }
          ]
        },
        {
          title: "3. ของค้าง เงินจม & ปริมาณเทรดจริง (Inventory, Capital & Execution)",
          rows: [
            { label: "Ending Open Inventory (ETH)", num: function (m) { return m.ending_open_qty; }, low: true, fmt: function (m) { return fmtNum(m.ending_open_qty, 4) + " ETH"; } },
            { label: "Max Open Inventory (ETH)", num: function (m) { return m.max_open_qty; }, low: true, fmt: function (m) { return fmtNum(m.max_open_qty, 3) + " ETH"; } },
            { label: "Max Capital Util (%) / Notional", num: function (m) { return m.max_utilization_pct; }, low: true, fmt: function (m) { return fmtNum(m.max_utilization_pct, 1) + "% (" + fmtUsd(m.max_open_notional, 0) + ")"; } },
            { label: "Active Trading (%)", num: function (m) { return m.active_trading_pct; }, low: false, fmt: function (m) { return fmtNum(m.active_trading_pct, 1) + "%"; } },
            { label: "Closed Trades / Win Rate (%)", num: function (m) { return m.trades; }, low: false, fmt: function (m) { return fmtNum(m.trades, 0) + " · WR " + fmtNum(m.win_rate_pct, 1) + "%"; } },
            { label: "Buy / Sell Fills", num: function (m) { return (m.buy_fills || 0) + (m.sell_fills || 0); }, low: false, fmt: function (m) { return fmtNum(m.buy_fills, 0) + "B / " + fmtNum(m.sell_fills, 0) + "S"; } },
            { label: "Buy / Sell Volume (ETH)", num: function (m) { return m.total_volume_eth; }, low: false, fmt: function (m) { return fmtNum(m.buy_volume_eth, 2) + " / " + fmtNum(m.sell_volume_eth, 2) + " ETH"; } },
            { label: "Total Turnover ($)", num: function (m) { return m.turnover_usd; }, low: false, fmt: function (m) { return fmtUsd(m.turnover_usd, 0); } },
            { label: "Total Fees / Funding ($)", num: function (m) { return (m.total_funding_pnl || 0) - Math.abs(m.total_fees_paid || 0); }, low: false, fmt: function (m) { return "-" + fmtUsd(Math.abs(m.total_fees_paid || 0), 0) + " / " + fmtUsd(m.total_funding_pnl || 0, 0, true); } }
          ]
        },
        {
          title: "4. โครงสร้างกลยุทธ์ & ช่วงเวลาทดสอบ (Grid Specs & Window)",
          rows: [
            { label: "Timeframe / Family", num: null, fmt: function (m) { return esc(m.tf + " · " + m.family_label); } },
            { label: "Spacing / TP / Size", num: null, fmt: function (m) { return '<span style="white-space:normal;display:inline-block;max-width:230px">' + esc([m.spacing_spec, m.tp_mode_label, m.size_spec].filter(Boolean).join(" | ") || "—") + "</span>"; } },
            { label: "Zone High → Low", num: null, fmt: function (m) { return (isFin(m.zone_high) ? fmtNum(m.zone_high, 0) : "—") + " → " + (isFin(m.zone_low) ? fmtNum(m.zone_low, 0) : "—"); } },
            { label: "ช่วงทดสอบ (Days)", num: null, fmt: function (m) { return esc((m.window_start || "—") + " → " + (m.window_end || "—") + " (" + fmtNum(m.days_covered, 0) + "d)"); } }
          ]
        }
      ];
    } else if (effTrack === "gsr") {
      sections = [
        {
          title: "1. ผลตอบแทน & ประสิทธิภาพ (Return & Risk-Adjusted Performance)",
          rows: [
            { label: "★ Full Sharpe / DSR / PSR", num: function (m) { return m.sharpe; }, low: false, fmt: function (m) { return '<b class="pos">' + fmtNum(m.sharpe, 3) + "</b>" + (isFin(m.dsr_pct) ? " · DSR " + fmtNum(m.dsr_pct, 1) + "%" : "") + (isFin(m.psr_pct) ? " · PSR " + fmtNum(m.psr_pct, 0) + "%" : ""); } },
            { label: "Net PnL ($)", num: function (m) { return m.net_pnl_usd; }, low: false, fmt: function (m) { return isFin(m.net_pnl_usd) ? '<b class="' + (m.net_pnl_usd >= 0 ? "pos" : "neg") + '">' + fmtUsd(m.net_pnl_usd, 2, true) + "</b>" : "—"; } },
            { label: "Total Return / CAGR (%)", num: function (m) { return m.return_pct; }, low: false, fmt: function (m) { return '<span class="' + (m.return_pct >= 0 ? "pos" : "neg") + '">' + fmtPct(m.return_pct, 2, true) + "</span> / " + fmtPct(m.cagr_pct, 2, true); } },
            { label: "PnL / Max DD Ratio", num: function (m) { return m.pnl_to_dd; }, low: false, fmt: function (m) { return isFin(m.pnl_to_dd) ? "<b>" + fmtNum(m.pnl_to_dd, 2) + "x</b>" : "—"; } },
            { label: "Sortino / Calmar", num: function (m) { return m.sortino; }, low: false, fmt: function (m) { return fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2); } }
          ]
        },
        {
          title: "2. ความเสี่ยง ความนิ่ง & ความเป็นกลางต่อตลาด (Drawdown, Stability & Neutrality)",
          rows: [
            { label: "Max Drawdown ($ / %)", num: function (m) { return m.max_drawdown_pct; }, low: true, fmt: function (m) { return '<span class="warn">' + (isFin(m.max_dd_usd) ? "-" + fmtUsd(Math.abs(m.max_dd_usd), 0) + " / " : "") + "-" + fmtNum(m.max_drawdown_pct, 2) + "%</span>"; } },
            { label: "Worst Trade ($)", num: function (m) { return m.worst_trade_usd; }, low: false, fmt: function (m) { return isFin(m.worst_trade_usd) ? fmtUsd(m.worst_trade_usd, 2, true) : "—"; } },
            { label: "ความนิ่งพอร์ต (Equity R²)", num: function (m) { return m.equity_r2; }, low: false, fmt: function (m) { return fmtNum(m.equity_r2, 3); } },
            { label: "Ulcer Index / Ann Vol (%)", num: function (m) { return m.ulcer_index_pct; }, low: true, fmt: function (m) { return fmtNum(m.ulcer_index_pct, 2) + "% / " + fmtNum(m.ann_vol_pct, 2) + "%"; } },
            { label: "Beta · Corr (XAU / XAG)", num: function (m) { return Math.abs(m.corr_xau || 0) + Math.abs(m.corr_xag || 0); }, low: true, fmt: function (m) { return "Au " + fmtNum(m.beta_xau, 2) + "/" + fmtNum(m.corr_xau, 2) + " · Ag " + fmtNum(m.beta_xag, 2) + "/" + fmtNum(m.corr_xag, 2); } }
          ]
        },
        {
          title: "3. หลักประกัน ขนาดสัญญา & ต้นทุนจริง (Margin, Inventory & Execution)",
          rows: [
            { label: "Collateral / Safe Cash 100x ($)", num: function (m) { return m.safe_cash_100x_usd; }, low: true, fmt: function (m) { return fmtUsd(m.initial_capital, 0) + (isFin(m.safe_cash_100x_usd) ? " / Safe " + fmtUsd(m.safe_cash_100x_usd, 0) : ""); } },
            { label: "Peak oz (XAU / XAG)", num: function (m) { return m.peak_notional_usd; }, low: true, fmt: function (m) { return (isFin(m.peak_oz_xau) ? fmtNum(m.peak_oz_xau, 2) : "—") + " / " + (isFin(m.peak_oz_xag) ? fmtNum(m.peak_oz_xag, 1) : "—"); } },
            { label: "Peak Notional ($) / Leverage", num: function (m) { return m.peak_entry_leverage; }, low: true, fmt: function (m) { return (isFin(m.peak_notional_usd) ? fmtUsd(m.peak_notional_usd, 0) : "—") + " (" + (isFin(m.peak_entry_leverage) ? fmtNum(m.peak_entry_leverage, 2) + "x" : "1x") + ")"; } },
            { label: "Trades (Long / Short / ON)", num: function (m) { return m.trades; }, low: false, fmt: function (m) { return fmtNum(m.trades, 0) + " (" + (m.long_trades || 0) + "L/" + (m.short_trades || 0) + "S · ON " + (m.overnight_trades || 0) + ")"; } },
            { label: "Win Rate (%) / Profit Factor", num: function (m) { return m.profit_factor; }, low: false, fmt: function (m) { return fmtNum(m.win_rate_pct, 1) + "% · PF " + fmtNum(m.profit_factor, 2); } },
            { label: "Exposure (%) / Avg Hold", num: function (m) { return m.exposure_pct; }, low: false, fmt: function (m) { return fmtNum(m.exposure_pct, 1) + "% · " + (isFin(m.avg_hold_hours) ? fmtNum(m.avg_hold_hours, 1) + "h" : fmtNum(m.avg_hold_bars, 1) + "b"); } },
            { label: "Total Spread / Swap ($)", num: function (m) { return (m.total_swap_usd || 0) - Math.abs(m.total_spread_usd || 0); }, low: false, fmt: function (m) { return (isFin(m.total_spread_usd) ? "-" + fmtUsd(Math.abs(m.total_spread_usd), 0) : "—") + " / " + (isFin(m.total_swap_usd) ? fmtUsd(m.total_swap_usd, 0, true) : "—"); } },
            { label: "Split / Hedge / Size · TF", num: null, fmt: function (m) { return esc(m.tf + " · " + ([m.split_mode, m.hedge_mode, m.size_mode].filter(Boolean).join(" · ") || m.family_label)); } },
            { label: "ช่วงทดสอบ (Days)", num: null, fmt: function (m) { return esc((m.window_start || "—") + " → " + (m.window_end || "—") + " (" + fmtNum(m.days_covered, 0) + "d)"); } }
          ]
        }
      ];
    } else {
      sections = [
        {
          title: "1. ผลตอบแทน & ประสิทธิภาพหลัก (Return, Cashflow & Sharpe)",
          rows: [
            { label: "Track / Timeframe", num: null, fmt: function (m) { return '<span class="chip mono">' + esc(m.track.toUpperCase()) + "</span> <span class='chip mono'>" + esc(m.tf) + "</span>"; } },
            { label: "★ Full Sharpe / DSR / PSR", num: function (m) { return m.sharpe; }, low: false, fmt: function (m) { return '<b class="' + (m.sharpe >= 0 ? "pos" : "neg") + '">' + fmtNum(m.sharpe, 3) + "</b>" + (isFin(m.dsr_pct) ? " · DSR " + fmtNum(m.dsr_pct, 1) + "%" : ""); } },
            { label: "Primary KPI (Return / CF/wk / PnL)", num: function (m) { return m.track === "grid" ? m.cashflow_pct : m.return_pct; }, low: false, fmt: function (m) { return COL_DEFS.primary_kpi.render(m); } },
            { label: "Total Return / MTM (%)", num: function (m) { return m.return_pct; }, low: false, fmt: function (m) { return '<span class="' + (m.return_pct >= 0 ? "pos" : "neg") + '">' + fmtPct(m.return_pct, 2, true) + "</span>"; } },
            { label: "CAGR (% / ปี)", num: function (m) { return m.cagr_pct; }, low: false, fmt: function (m) { return isFin(m.cagr_pct) && m.track !== "grid" ? fmtPct(m.cagr_pct, 2, true) : "—"; } },
            { label: "Buy & Hold / Excess (%)", num: function (m) { return m.excess_pct; }, low: false, fmt: function (m) { return isFin(m.buy_hold_pct) ? (fmtPct(m.buy_hold_pct, 1, true) + " / Exc " + fmtPct(m.excess_pct, 1, true)) : "—"; } },
            { label: "Grid CF/wk · Realized / Unrealized", num: function (m) { return m.track === "grid" ? m.avg_weekly_cf_usd : null; }, low: false, fmt: function (m) { return m.track === "grid" ? (fmtUsd(m.avg_weekly_cf_usd, 1) + "/wk · " + fmtUsd(m.cashflow_net_usd, 0) + " / " + fmtUsd(m.unrealized_end_usd, 0, true)) : (isFin(m.net_pnl_usd) ? fmtUsd(m.net_pnl_usd, 0, true) : "—"); } }
          ]
        },
        {
          title: "2. ความเสี่ยง & ความนิ่งของพอร์ต (Drawdown & Stability)",
          rows: [
            { label: "Max Drawdown (%)", num: function (m) { return m.max_drawdown_pct; }, low: true, fmt: function (m) { return '<span class="warn">-' + fmtNum(m.max_drawdown_pct, 2) + "%</span>"; } },
            { label: "ความนิ่งพอร์ต (Equity R²)", num: function (m) { return m.equity_r2; }, low: false, fmt: function (m) { return fmtNum(m.equity_r2, 3); } },
            { label: "Ulcer Index (%) / Ann Vol (%)", num: function (m) { return m.ulcer_index_pct; }, low: true, fmt: function (m) { return fmtNum(m.ulcer_index_pct, 2) + "% / " + fmtNum(m.ann_vol_pct, 1) + "%"; } },
            { label: "Sortino / Calmar", num: function (m) { return m.calmar; }, low: false, fmt: function (m) { return fmtNum(m.sortino, 2) + " / " + fmtNum(m.calmar, 2); } },
            { label: "Beta / Correlation", num: function (m) { return Math.abs(m.beta || 0); }, low: true, fmt: function (m) { return m.track === "gsr" ? ("Au " + fmtNum(m.corr_xau, 2) + " / Ag " + fmtNum(m.corr_xag, 2)) : (fmtNum(m.beta, 2) + " / " + fmtNum(m.corr, 2)); } }
          ]
        },
        {
          title: "3. สถิติการเทรด & ช่วงเวลาทดสอบ (Trading Activity & Window)",
          rows: [
            { label: "Trades (Long / Short)", num: function (m) { return m.trades; }, low: false, fmt: function (m) { return fmtNum(m.trades, 0) + (m.long_trades || m.short_trades ? (" (" + (m.long_trades || 0) + "L/" + (m.short_trades || 0) + "S)") : ""); } },
            { label: "Win Rate (%) / Profit Factor", num: function (m) { return m.profit_factor; }, low: false, fmt: function (m) { return fmtNum(m.win_rate_pct, 1) + "% · PF " + fmtNum(m.profit_factor, 2); } },
            { label: "Exposure / Util (%) · End ETH", num: function (m) { return m.track === "grid" ? m.active_trading_pct : m.exposure_pct; }, low: false, fmt: function (m) { return m.track === "grid" ? ("Util " + fmtNum(m.max_utilization_pct, 1) + "% · End " + fmtNum(m.ending_open_qty, 3) + " ETH") : (fmtNum(m.exposure_pct, 1) + "% · Avg " + fmtPct(m.avg_trade_pct, 2, true)); } },
            { label: "Family / Strategy", num: null, fmt: function (m) { return esc(m.family_label); } },
            { label: "ช่วงทดสอบ (Days)", num: null, fmt: function (m) { return esc((m.window_start || "—") + " → " + (m.window_end || "—") + " (" + fmtNum(m.days_covered, 0) + "d)"); } }
          ]
        }
      ];
    }

    var colCount = visibleModels.length + 1;
    var theadCols = visibleModels.map(function (m) {
      var col = colorMap[m.id] || "#38bdf8";
      var st = m.gate_status === "PASS" ? '<span class="chip pass">PASS</span>' : '<span class="chip fail">FAIL</span>';
      return (
        "<th>" +
        '<div style="display:flex;align-items:center;justify-content:flex-end;gap:5px;flex-wrap:wrap">' +
        '<span class="leg-sw" style="display:inline-block;background:' + col + '"></span>' +
        '<span class="sid-main" data-full-sid="' + esc(m.id) + '">' + esc(m.id) + "</span> " + st +
        "</div>" +
        '<div style="display:flex;align-items:center;justify-content:flex-end;gap:4px;margin-top:4px;flex-wrap:wrap">' +
        '<span class="chip mono">' + esc(m.alias) + "</span>" +
        '<button type="button" class="btn xs" data-full-sid="' + esc(m.id) + '" title="เปิด Tearsheet Dashboard รายตัว">Dashboard &rarr;</button>' +
        "</div></th>"
      );
    }).join("");

    var tbodyHtml = sections.map(function (sec) {
      var secRow = '<tr class="h2h-sec-row"><th colspan="' + colCount + '">' + esc(sec.title) + "</th></tr>";
      var rHtml = sec.rows.map(function (rw) {
        var bestId = "";
        if (rw.num && visibleModels.length >= 2) {
          var bestVal = rw.low ? Infinity : -Infinity;
          visibleModels.forEach(function (m) {
            var v = rw.num(m);
            if (!isFin(v)) return;
            var n = Number(v);
            if ((rw.low && n < bestVal) || (!rw.low && n > bestVal)) {
              bestVal = n;
              bestId = m.id;
            }
          });
        }
        var tds = visibleModels.map(function (m) {
          var isWin = bestId && bestId === m.id;
          return '<td class="' + (isWin ? "h2h-best" : "") + '">' +
            (isWin ? '<span class="h2h-win-star" title="อันดับ 1 ในแถวนี้">&#9733;</span>' : "") +
            rw.fmt(m) + "</td>";
        }).join("");
        return '<tr><th class="h2h-metric-col">' + esc(rw.label) + "</th>" + tds + "</tr>";
      }).join("");
      return secRow + rHtml;
    }).join("");

    return (
      '<div class="table-scroll"><table class="h2h-table">' +
      '<thead><tr><th class="h2h-metric-col">Dashboard Metric (' + visibleModels.length + " โมเดลที่เปิดแสดง)</th>" + theadCols + "</tr></thead>" +
      "<tbody>" + tbodyHtml + "</tbody></table></div>"
    );
  }

  function renderCompareLab() {
    var root = $("appRoot");
    canonicalizeCompareIds();
    var ids = state.compareIds.slice(0, MAX_COMPARE);

    var topHead =
      '<div class="section-head">' +
      '<div><h1 class="section-title">Compare Dashboard Metrics &amp; 9-Panel Portfolio Lab</h1>' +
      '<p class="section-sub">เปรียบเทียบสูงสุด 30 โมเดลครบทุก Dashboard Metrics + กราฟ 9-Panel · <b>คลิกชื่อโมเดลเพื่อ ซ่อน/แสดง ชั่วคราว</b> หรือกด <b>Solo</b> (อัปเดตทั้งตาราง Metrics และกราฟพร้อมกัน)</p></div>' +
      '<div style="display:flex;gap:6px;flex-wrap:wrap">' +
      '<button type="button" class="btn sm" id="cmpPresetGsr">Top 5 GSR</button>' +
      '<button type="button" class="btn sm" id="cmpPresetGrid">Top 5 ETH Grid</button>' +
      '<button type="button" class="btn sm" id="cmpPresetZ1">B-560 · B-529 · B-206 · B-280 · B-528</button>' +
      '<button type="button" class="btn sm primary" id="cmpPresetCross">#1 ข้าม 5 สาย</button>' +
      '<button type="button" class="btn sm" id="cmpCopyLink">คัดลอกลิงก์</button>' +
      (ids.length ? '<button type="button" class="btn sm danger" id="cmpClear">ล้างทั้งหมด</button>' : "") +
      "</div></div>" +
      '<div class="controls-bar">' +
      '<div class="ctrl-group" style="flex:1 1 300px"><span class="ctrl-lbl">เพิ่มโมเดลเทียบ:</span>' +
      '<div class="cmp-search-wrap">' +
      '<input id="cmpAddInput" class="ctrl-input" style="width:100%" autocomplete="off" placeholder="คลิกเลือกหรือพิมพ์ ID / Alias (เช่น B-560, B-280, GSR-OU-057) แล้วกด Enter">' +
      '<div id="cmpSuggestDrop" class="cmp-suggest-drop" role="listbox"></div>' +
      "</div>" +
      '<button type="button" class="btn sm primary" id="cmpAddBtn">+ เพิ่ม</button></div></div>';

    if (!ids.length) {
      root.innerHTML =
        topHead +
        '<div class="empty-state" style="padding:36px 20px">' +
        '<h3 style="margin:0 0 6px;color:var(--text);font-size:16px">ยังไม่ได้เลือกโมเดลเข้า Compare Dashboard</h3>' +
        '<p style="margin:0 0 14px;font-size:12.5px">พิมพ์ค้นหาในช่องด้านบน ติ๊กเลือกจากตารางในแต่ละสาย หรือกดเลือกชุดตัวอย่างด้านล่างเพื่อเปิด Dashboard Metrics + กราฟ 9-Panel ทันทีค่ะ</p>' +
        '<div style="display:flex;gap:8px;justify-content:center;flex-wrap:wrap">' +
        '<button type="button" class="btn primary" id="cmpQuickGrid">เปิดเทียบ Top 5 ETH Grid ทันที</button>' +
        '<button type="button" class="btn primary" id="cmpQuickGsr">เปิดเทียบ Top 5 GSR Pairs ทันที</button>' +
        '<button type="button" class="btn" id="cmpQuickCross">เทียบแชมป์ #1 ข้าม 5 สาย</button>' +
        '<button type="button" class="btn" data-nav="#view=library">ไปเลือกจาก All Library &rarr;</button>' +
        "</div></div>";
      bindCompareActions();
      return;
    }

    root.innerHTML = topHead + '<div id="cmpBodyWrap"><div class="empty-state">กำลังเตรียม Dashboard Metrics ของ ' + ids.length + " โมเดล...</div></div>";
    bindCompareActions();

    Promise.all(ids.map(ensureModel)).then(function (models) {
      var validModels = models.filter(Boolean);
      var wrap = $("cmpBodyWrap");
      if (!wrap) return;
      if (!validModels.length) {
        wrap.innerHTML = '<div class="empty-state">ไม่พบข้อมูลโมเดลที่เลือกไว้</div>';
        return;
      }

      var dk = getDeckState("cmp_main");
      var colorMap = {};
      validModels.forEach(function (m, i) { colorMap[m.id] = PALETTE[i % PALETTE.length]; });

      var visibleModels = validModels.filter(function (m) {
        return dk.soloId ? (dk.soloId === m.id) : !dk.hidden[m.id];
      });
      var metricBasis = visibleModels.length ? visibleModels : validModels;

      var tracksSet = {};
      metricBasis.forEach(function (m) { tracksSet[m.track] = 1; });
      var uniqueTracks = Object.keys(tracksSet);
      var effTrack = uniqueTracks.length === 1 ? uniqueTracks[0] : "all";
      if (effTrack === "grid" && cmpSortState.col === "sharpe") cmpSortState.col = "avg_weekly_cf_usd";
      else if (effTrack !== "grid" && cmpSortState.col === "avg_weekly_cf_usd") cmpSortState.col = "sharpe";

      var effMode = cmpSortState.viewMode === "auto"
        ? (metricBasis.length <= 10 ? "matrix" : "table")
        : cmpSortState.viewMode;

      var sortedTableRows = sortRowsByColumn(metricBasis, cmpSortState.col, cmpSortState.dir);

      var topPillsHtml = validModels.map(function (m, idx) {
        var col = PALETTE[idx % PALETTE.length];
        var isOff = dk.soloId ? (dk.soloId !== m.id) : !!dk.hidden[m.id];
        var soloCls = dk.soloId === m.id ? " solo-on" : "";
        return (
          '<span class="mpill-wrap' + (isOff ? " off" : "") + '">' +
          '<button type="button" class="mpill-main" data-deck-toggle="cmp_main:' + esc(m.id) + '" title="คลิกเพื่อ ซ่อน / แสดง ' + esc(m.id) + '">' +
          '<span class="mpill-dot" style="background:' + col + '"></span>' +
          '<span class="mpill-lbl">' + esc(m.alias || m.id) + '</span> <span class="muted" style="font-weight:400">' + esc(m.id) + "</span></button>" +
          '<button type="button" class="mpill-sub' + soloCls + '" data-deck-solo="cmp_main:' + esc(m.id) + '" title="ดูเฉพาะตัวนี้ (Solo)">Solo</button>' +
          '<button type="button" class="mpill-sub rm" data-rm-cmp="' + esc(m.id) + '" title="นำออกจาก Compare">×</button>' +
          "</span>"
        );
      }).join("");

      var metricsSectionBody = effMode === "matrix"
        ? ('<div class="panel" style="margin-bottom:14px">' +
           '<div class="panel-head">' +
           '<div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">' +
           '<h2 class="panel-title">Dashboard Metrics Comparison (เทียบหมัดต่อหมัดครบทุกตัวเลข)</h2>' +
           '<span class="chip mono">แสดง ' + visibleModels.length + " / " + validModels.length + " โมเดล</span>" +
           '<span class="chip gold">&#9733; = ดีที่สุดในแต่ละแถว</span></div>' +
           '<div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center">' +
           '<div class="seg-pills">' +
           '<button type="button" class="seg-pill active" data-cmp-vmode="matrix">▤ เทียบหมัดต่อหมัด (ครบทุก Metrics)</button>' +
           '<button type="button" class="seg-pill" data-cmp-vmode="table">☰ ตารางจัดอันดับ + พรีวิว (↑/↓)</button>' +
           "</div>" +
           '<button type="button" class="btn xs" id="btnJumpCmpCharts">&darr; ดูกราฟ 9-Panel</button>' +
           "</div></div>" +
           buildHeadToHeadMatrixHtml(visibleModels, effTrack, colorMap) +
           "</div>")
        : ('<div style="margin-bottom:14px">' +
           '<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;margin-bottom:6px">' +
           '<div style="display:flex;align-items:center;gap:7px"><h2 class="panel-title" style="font-size:14px">ตารางจัดอันดับ &amp; Dashboard Metrics (เฉพาะโมเดลที่เปิดแสดง)</h2>' +
           '<span class="chip mono">' + visibleModels.length + " / " + validModels.length + " โมเดล</span></div>" +
           '<div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center">' +
           '<div class="seg-pills">' +
           '<button type="button" class="seg-pill" data-cmp-vmode="matrix">▤ เทียบหมัดต่อหมัด (ครบทุก Metrics)</button>' +
           '<button type="button" class="seg-pill active" data-cmp-vmode="table">☰ ตารางจัดอันดับ + พรีวิว (↑/↓)</button>' +
           "</div>" +
           '<button type="button" class="btn xs" id="btnJumpCmpCharts">&darr; ดูกราฟ 9-Panel</button>' +
           "</div></div>" +
           renderRichModelTable("cmp_" + effTrack, effTrack, sortedTableRows, cmpSortState.col, cmpSortState.dir, {
             totalMatched: sortedTableRows.length,
             colorMap: colorMap
           }) +
           "</div>");

      wrap.innerHTML =
        '<div class="panel" style="margin-bottom:12px"><div class="model-pills-bar" style="border-bottom:none">' +
        '<span class="ctrl-lbl" style="margin-right:2px">คลิกเปิด-ปิดโมเดล (' + visibleModels.length + "/" + validModels.length + "):</span>" +
        topPillsHtml +
        '<div style="margin-left:auto;display:flex;gap:4px">' +
        '<button type="button" class="btn xs" data-deck-all="cmp_main:show">แสดงทั้งหมด</button>' +
        (validModels.length > 3 ? '<button type="button" class="btn xs" data-deck-all="cmp_main:top3">เฉพาะ Top 3</button>' : "") +
        "</div></div></div>" +
        buildCompareWinnerKpisHtml(metricBasis, effTrack, colorMap) +
        '<div class="kpi-strip" id="cmpPortKpis"></div>' +
        metricsSectionBody +
        buildDeckShellHtml("cmp_main", "Compare 9-Panel Interactive Charts", validModels, {
          removable: true,
          allowPortfolio: true
        });

      document.querySelectorAll("[data-cmp-vmode]").forEach(function (b) {
        b.onclick = function () {
          cmpSortState.viewMode = b.getAttribute("data-cmp-vmode");
          renderCompareLab();
        };
      });
      if ($("btnJumpCmpCharts")) {
        $("btnJumpCmpCharts").onclick = function () {
          var dEl = $("deck_cmp_main");
          if (dEl && dEl.scrollIntoView) dEl.scrollIntoView({ behavior: "smooth", block: "start" });
        };
      }

      hydrateNinePanelDeck("cmp_main", effTrack === "all" ? "alpha" : effTrack, validModels, {
        allowPortfolio: true,
        onPortfolioStats: function (st) {
          var kp = $("cmpPortKpis");
          if (!kp || st.count < 2) { if (kp) kp.innerHTML = ""; return; }
          kp.innerHTML =
            '<div class="kpi-card"><div class="kpi-lbl">พอร์ตรวมเท่ากัน (EW Return)</div><div class="kpi-val ' + (st.ret >= 0 ? "pos" : "neg") + '">' + fmtPct(st.ret, 1, true) + '</div><div class="kpi-note">กระจายทุนเท่ากัน ' + st.count + " โมเดลที่เปิดแสดง</div></div>" +
            '<div class="kpi-card"><div class="kpi-lbl">EW Portfolio Max DD</div><div class="kpi-val warn">-' + fmtNum(st.dd, 2) + '%</div><div class="kpi-note">Drawdown หลังถัวความเสี่ยง</div></div>' +
            '<div class="kpi-card"><div class="kpi-lbl">EW Portfolio Sharpe</div><div class="kpi-val pos">' + fmtNum(st.sharpe, 2) + '</div><div class="kpi-note">Annualized 252d</div></div>' +
            '<div class="kpi-card"><div class="kpi-lbl">Avg Pairwise Corr</div><div class="kpi-val ' + (st.avgCorr < 0.3 ? "pos" : "warn") + '">' + fmtNum(st.avgCorr, 2) + '</div><div class="kpi-note">ยิ่งต่ำยิ่งกระจายความเสี่ยงดี</div></div>';
        }
      });
      if (effMode === "table") renderSplitPreview();
    });
  }

  function bindCompareActions() {
    var inp = $("cmpAddInput");
    var drop = $("cmpSuggestDrop");

    var updateCmpSuggest = function () {
      if (!inp || !drop || !state.overview || !state.overview.search_index) return;
      var q = inp.value.trim().toLowerCase();
      var idx = state.overview.search_index;
      var matches = [];
      for (var i = 0; i < idx.length; i++) {
        var r = idx[i];
        if (state.compareIds.indexOf(r[0]) >= 0) continue;
        if (!q) {
          if (r[5]) matches.push({ row: r, score: Number(r[6]) || 0 });
          continue;
        }
        var hay = (r[0] + " " + r[1] + " " + r[2] + " " + r[3] + " " + r[4]).toLowerCase();
        if (hay.indexOf(q) >= 0) {
          var ex = r[0].toLowerCase() === q || r[1].toLowerCase() === q;
          matches.push({ row: r, score: (ex ? 1000 : 0) + (r[5] ? 100 : 0) + (Number(r[6]) || 0) });
        }
      }
      matches.sort(function (a, b) { return b.score - a.score; });
      matches = matches.slice(0, 12);
      if (!matches.length) {
        drop.innerHTML = '<div class="search-item"><div class="search-item-meta">ไม่พบโมเดลเพิ่มเติมที่ตรงกับ "' + esc(inp.value.trim()) + '"</div></div>';
        drop.classList.add("open");
        return;
      }
      drop.innerHTML = matches.map(function (m) {
        var rw = m.row;
        var kpi = rw[2] === "grid" ? (fmtUsd(rw[6], 1) + "/wk") : ("SR " + fmtNum(rw[6], 2));
        return (
          '<div class="search-item" data-cmp-pick="' + esc(rw[0]) + '">' +
          '<div class="search-item-main">' +
          '<div class="search-item-id">+ ' + esc(rw[0]) + ' <span class="chip mono">' + esc(rw[1]) + "</span></div>" +
          '<div class="search-item-meta">' + esc(rw[2].toUpperCase()) + " · " + esc(rw[3]) + " · " + esc(rw[4]) + "</div>" +
          "</div>" +
          '<div style="display:flex;gap:5px;align-items:center;flex-shrink:0">' +
          '<span class="chip ' + (rw[5] ? "pass" : "fail") + '">' + (rw[5] ? "PASS" : "FAIL") + "</span>" +
          '<span class="chip mono">' + esc(kpi) + "</span></div></div>"
        );
      }).join("");
      drop.classList.add("open");
    };

    if (inp && drop) {
      inp.onfocus = updateCmpSuggest;
      inp.oninput = updateCmpSuggest;
      drop.onclick = function (ev) {
        var item = ev.target.closest("[data-cmp-pick]");
        if (!item) return;
        var sid = item.getAttribute("data-cmp-pick");
        if (state.compareIds.indexOf(sid) < 0 && state.compareIds.length < MAX_COMPARE) {
          state.compareIds.push(sid);
          saveCompareIds();
          getDeckState("cmp_main").hidden = {};
          getDeckState("cmp_main").soloId = "";
          renderNav();
          notifyHostState();
          renderCompareLab();
        }
      };
    }

    var addTokens = function () {
      if (!inp || !inp.value.trim()) return;
      var toks = inp.value.trim().split(/[\s,;]+/).filter(Boolean);
      var added = 0, missed = [];
      toks.forEach(function (t) {
        var hit = resolveSearchEntry(t);
        if (!hit) { missed.push(t); return; }
        if (state.compareIds.indexOf(hit[0]) < 0 && state.compareIds.length < MAX_COMPARE) {
          state.compareIds.push(hit[0]);
          added++;
        }
      });
      if (added) {
        saveCompareIds();
        getDeckState("cmp_main").hidden = {};
        getDeckState("cmp_main").soloId = "";
        renderNav();
        notifyHostState();
        renderCompareLab();
      } else if (missed.length) {
        showToast("ไม่พบโมเดล: " + missed.join(", "));
      }
    };
    if ($("cmpAddBtn")) $("cmpAddBtn").onclick = addTokens;
    if (inp) {
      inp.onkeydown = function (ev) {
        if (ev.key === "Enter") { ev.preventDefault(); addTokens(); }
        else if (ev.key === "Escape" && drop) drop.classList.remove("open");
      };
    }
    if ($("cmpClear")) $("cmpClear").onclick = function () {
      state.compareIds = [];
      saveCompareIds();
      renderNav();
      notifyHostState();
      renderCompareLab();
    };
    if ($("cmpCopyLink")) $("cmpCopyLink").onclick = function () {
      var h = "#view=compare" + (state.compareIds.length ? ("&compare=" + state.compareIds.join(",")) : "");
      var fullUrl = location.origin + location.pathname + h;
      if (navigator.clipboard) navigator.clipboard.writeText(fullUrl).catch(function () {});
      showToast("คัดลอกลิงก์ Compare แล้ว");
    };
    var loadPreset = function (ids) {
      state.compareIds = ids;
      getDeckState("cmp_main").hidden = {};
      getDeckState("cmp_main").soloId = "";
      saveCompareIds();
      renderNav();
      notifyHostState();
      renderCompareLab();
    };
    var runCross = function () {
      loadPreset((state.overview.tracks || []).map(function (t) { return t.leader && t.leader.id; }).filter(Boolean));
    };
    var runGsr = function () {
      loadTrack("gsr").then(function (d) {
        loadPreset((d.models || []).filter(function (m) { return m.gate_status === "PASS"; }).slice(0, 5).map(function (m) { return m.id; }));
      });
    };
    var runGrid = function () {
      loadTrack("grid").then(function (d) {
        loadPreset((d.models || []).filter(function (m) { return m.gate_status === "PASS"; }).slice(0, 5).map(function (m) { return m.id; }));
      });
    };
    if ($("cmpPresetCross")) $("cmpPresetCross").onclick = runCross;
    if ($("cmpQuickCross")) $("cmpQuickCross").onclick = runCross;
    if ($("cmpPresetGsr")) $("cmpPresetGsr").onclick = runGsr;
    if ($("cmpQuickGsr")) $("cmpQuickGsr").onclick = runGsr;
    if ($("cmpPresetGrid")) $("cmpPresetGrid").onclick = runGrid;
    if ($("cmpQuickGrid")) $("cmpQuickGrid").onclick = runGrid;
    if ($("cmpPresetZ1")) $("cmpPresetZ1").onclick = function () {
      var picks = ["B-560", "B-529", "B-206", "B-280", "B-528"].map(resolveSearchEntry).filter(Boolean).map(function (h) { return h[0]; });
      if (picks.length) loadPreset(picks);
    };
  }

  /* =====================================================================
     ROUTER, KEYBOARD NAVIGATION & GLOBAL EVENT DELEGATION
     ===================================================================== */
  function handleRoute() {
    var seq = ++state.renderSeq;
    hideChartTooltip();
    loadOverview().then(function () {
      if (seq !== state.renderSeq) return;
      canonicalizeCompareIds();
      state.route = parseHash();
      renderNav();
      notifyHostState();
      if (state.route.view === "overview") {
        renderOverview();
      } else if (state.route.view === "library") {
        renderAllLibraryView();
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

  function setupThemeAndHostBridge() {
    if (lsGet("wt_v2_theme", "dark") === "light") document.documentElement.classList.add("light");
    var tBtn = $("themeToggle");
    var syncLbl = function () { if (tBtn) tBtn.textContent = document.documentElement.classList.contains("light") ? "Dark" : "Light"; };
    syncLbl();
    if (tBtn) {
      tBtn.onclick = function () {
        document.documentElement.classList.toggle("light");
        lsSet("wt_v2_theme", document.documentElement.classList.contains("light") ? "light" : "dark");
        syncLbl();
        handleRoute();
      };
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
      window.addEventListener("load", function () { postH(true); notifyHostState(); });
      window.addEventListener("resize", function () { postH(false); });
      window.addEventListener("message", function (ev) {
        if (!ev || !ev.data) return;
        var d = ev.data;
        if (d.type === "writetime-lab-ping-height") {
          postH(true);
          notifyHostState();
        } else if (d.type === "writetime-lab-host-ready") {
          document.body.classList.add("host-nav-active");
          notifyHostState();
          postH(true);
        } else if (d.type === "writetime-lab-navigate" && d.hash) {
          document.body.classList.add("host-nav-active");
          navigate(d.hash);
        }
      });
      if (typeof ResizeObserver !== "undefined") new ResizeObserver(function () { postH(false); }).observe(document.body);
      if (typeof MutationObserver !== "undefined") {
        new MutationObserver(function () { requestAnimationFrame(function () { postH(false); }); })
          .observe(document.body, { childList: true, subtree: true });
      }
      try { window.parent.postMessage({ type: "writetime-lab-ready" }, "*"); } catch (_e) {}
      setTimeout(function () { postH(true); }, 150);
    }
  }

  function init() {
    loadCompareIds();
    state.previewOpen = lsGet("wt_v25_preview_open", true) !== false;
    setupThemeAndHostBridge();
    setupGlobalSearch();

    if ($("brandHome")) $("brandHome").onclick = function () { navigate("#view=overview"); };

    // Keyboard Up/Down row scanner + shortcuts
    document.addEventListener("keydown", function (ev) {
      if (ev.key === "Escape") {
        closeColPicker();
        hideChartTooltip();
        return;
      }
      var tag = ev.target && ev.target.tagName ? ev.target.tagName.toLowerCase() : "";
      if (tag === "input" || tag === "textarea" || tag === "select") return;
      if (!state.activeRowIds.length || state.route.view === "overview" || state.route.view === "model") return;

      if (ev.key === "ArrowDown" || ev.key === "j") {
        ev.preventDefault();
        var i1 = state.activeRowIds.indexOf(state.previewSid);
        var next = state.activeRowIds[Math.min(state.activeRowIds.length - 1, i1 < 0 ? 0 : i1 + 1)];
        if (next) { state.previewOpen = true; selectPreviewRow(next, true); }
      } else if (ev.key === "ArrowUp" || ev.key === "k") {
        ev.preventDefault();
        var i2 = state.activeRowIds.indexOf(state.previewSid);
        var prev = state.activeRowIds[Math.max(0, i2 <= 0 ? 0 : i2 - 1)];
        if (prev) { state.previewOpen = true; selectPreviewRow(prev, true); }
      } else if (ev.key === "Enter" && state.previewSid) {
        navigate("#model=" + encodeURIComponent(state.previewSid));
      } else if (ev.key === "c" && state.previewSid) {
        toggleCompare(state.previewSid);
        handleRoute();
      }
    });

    document.addEventListener("click", function (ev) {
      if ($("cmpSuggestDrop") && !ev.target.closest(".cmp-search-wrap")) {
        $("cmpSuggestDrop").classList.remove("open");
      }
      if ($("colPickerPop") && !$("colPickerPop").hidden && !ev.target.closest("#colPickerPop, [data-col-picker]")) {
        closeColPicker();
      }

      var navEl = ev.target.closest("[data-nav]");
      if (navEl) {
        ev.preventDefault();
        navigate(navEl.getAttribute("data-nav"));
        return;
      }

      var fullEl = ev.target.closest("[data-full-sid]");
      if (fullEl) {
        ev.preventDefault();
        if ($("globalSearchDrop")) $("globalSearchDrop").classList.remove("open");
        navigate("#model=" + encodeURIComponent(fullEl.getAttribute("data-full-sid")));
        return;
      }

      var deckModeEl = ev.target.closest("[data-deck-mode]");
      if (deckModeEl) {
        var dm = deckModeEl.getAttribute("data-deck-mode").split(":");
        getDeckState(dm[0]).mode = dm[1];
        lsSet("wt_v25_deckmode_" + dm[0], dm[1]);
        handleRoute();
        return;
      }

      var deckLbEl = ev.target.closest("[data-deck-lb]");
      if (deckLbEl) {
        var dl = deckLbEl.getAttribute("data-deck-lb").split(":");
        getDeckState(dl[0]).lookback = dl[1];
        lsSet("wt_v25_lb_" + dl[0], dl[1]);
        handleRoute();
        return;
      }

      var deckBenchEl = ev.target.closest("[data-deck-bench]");
      if (deckBenchEl) {
        var dkb = getDeckState(deckBenchEl.getAttribute("data-deck-bench"));
        dkb.showBench = !dkb.showBench;
        handleRoute();
        return;
      }

      var deckPortEl = ev.target.closest("[data-deck-port]");
      if (deckPortEl) {
        var dkp = getDeckState(deckPortEl.getAttribute("data-deck-port"));
        dkp.showPortfolio = !dkp.showPortfolio;
        handleRoute();
        return;
      }

      var deckTogEl = ev.target.closest("[data-deck-toggle]");
      if (deckTogEl) {
        var dt = deckTogEl.getAttribute("data-deck-toggle");
        var sep = dt.indexOf(":");
        var dKey = dt.slice(0, sep), mId = dt.slice(sep + 1);
        var dSt = getDeckState(dKey);
        if (dSt.soloId) dSt.soloId = "";
        dSt.hidden[mId] = !dSt.hidden[mId];
        handleRoute();
        return;
      }

      var deckSoloEl = ev.target.closest("[data-deck-solo]");
      if (deckSoloEl) {
        var ds = deckSoloEl.getAttribute("data-deck-solo");
        var sep2 = ds.indexOf(":");
        var dKey2 = ds.slice(0, sep2), mId2 = ds.slice(sep2 + 1);
        var dSt2 = getDeckState(dKey2);
        dSt2.soloId = dSt2.soloId === mId2 ? "" : mId2;
        dSt2.hidden = {};
        handleRoute();
        return;
      }

      var deckAllEl = ev.target.closest("[data-deck-all]");
      if (deckAllEl) {
        var da = deckAllEl.getAttribute("data-deck-all").split(":");
        var dSt3 = getDeckState(da[0]);
        dSt3.soloId = "";
        dSt3.hidden = {};
        if (da[1] === "top3") {
          var seenIds = [];
          document.querySelectorAll('[data-deck-toggle^="' + da[0] + ':"]').forEach(function (btn) {
            var idPart = btn.getAttribute("data-deck-toggle").slice(da[0].length + 1);
            if (seenIds.indexOf(idPart) < 0) seenIds.push(idPart);
          });
          seenIds.forEach(function (idPart, idx) {
            if (idx >= 3) dSt3.hidden[idPart] = true;
          });
        }
        handleRoute();
        return;
      }

      var rmEl = ev.target.closest("[data-rm-cmp]");
      if (rmEl) {
        var rSid = rmEl.getAttribute("data-rm-cmp");
        state.compareIds = state.compareIds.filter(function (x) { return x !== rSid; });
        saveCompareIds();
        renderNav();
        notifyHostState();
        renderCompareLab();
        return;
      }

      var presetEl = ev.target.closest("[data-col-preset]");
      if (presetEl) {
        var pp = presetEl.getAttribute("data-col-preset").split(":");
        state.colPresets[pp[0]] = pp[2];
        lsSet("wt_v25_preset_" + pp[0], pp[2]);
        handleRoute();
        return;
      }

      var pickerEl = ev.target.closest("[data-col-picker]");
      if (pickerEl) {
        var pk = pickerEl.getAttribute("data-col-picker").split(":");
        openColPicker(pickerEl, pk[0], pk[1]);
        return;
      }

      var sortEl = ev.target.closest("[data-sort-col]");
      if (sortEl) {
        var sp = sortEl.getAttribute("data-sort-col").split(":");
        var ctx = sp[0], colKey = sp[1];
        var defDir = COL_DEFS[colKey] && COL_DEFS[colKey].asc ? 1 : -1;
        if (ctx.indexOf("lib_") === 0) {
          if (state.libFilter.sortCol === colKey) state.libFilter.sortDir *= -1;
          else { state.libFilter.sortCol = colKey; state.libFilter.sortDir = defDir; }
          state.libFilter.page = 1;
        } else if (ctx.indexOf("cmp_") === 0) {
          if (cmpSortState.col === colKey) cmpSortState.dir *= -1;
          else { cmpSortState.col = colKey; cmpSortState.dir = defDir; }
        } else {
          var trkName = state.route.track || "gsr";
          var tfObj = getTrackFilter(trkName);
          if (tfObj.sortCol === colKey) tfObj.sortDir *= -1;
          else { tfObj.sortCol = colKey; tfObj.sortDir = defDir; }
        }
        handleRoute();
        return;
      }

      var togPrevEl = ev.target.closest("[data-toggle-preview]");
      if (togPrevEl) {
        state.previewOpen = !state.previewOpen;
        lsSet("wt_v25_preview_open", state.previewOpen);
        handleRoute();
        return;
      }

      var stepPrevEl = ev.target.closest("[data-step-preview]");
      if (stepPrevEl) {
        var delta = Number(stepPrevEl.getAttribute("data-step-preview")) || 1;
        var curI = state.activeRowIds.indexOf(state.previewSid);
        var nxtI = Math.max(0, Math.min(state.activeRowIds.length - 1, (curI < 0 ? 0 : curI) + delta));
        if (state.activeRowIds[nxtI]) selectPreviewRow(state.activeRowIds[nxtI], true);
        return;
      }

      var rowTr = ev.target.closest("tr[data-row-sid]");
      if (rowTr && !ev.target.closest("input, button, a")) {
        var clickedSid = rowTr.getAttribute("data-row-sid");
        if (!state.previewOpen) {
          state.previewOpen = true;
          lsSet("wt_v25_preview_open", true);
          state.previewSid = clickedSid;
          handleRoute();
        } else {
          selectPreviewRow(clickedSid, false);
        }
      }
    });

    document.addEventListener("change", function (ev) {
      if (ev.target && ev.target.matches("[data-cmp-sid]")) {
        var sid = ev.target.getAttribute("data-cmp-sid");
        var ok = toggleCompare(sid);
        if (!ok) ev.target.checked = false;
        else if (state.previewOpen && state.previewSid === sid) renderSplitPreview();
      }
    });

    window.addEventListener("hashchange", handleRoute);
    handleRoute();
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init);
  else init();
})();
