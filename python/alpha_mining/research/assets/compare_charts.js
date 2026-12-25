// Compare the selected records only. Each point retains its source date.
function drawComparison(host, rows) {
  host.replaceChildren();
  if (!rows.length) return;
  const isBeta = rows.every(r => r.track === "beta");
  const isAlpha = rows.every(r => r.track === "alpha");
  const finite = Number.isFinite;
  const day = date => Date.parse(date) / 86400000;
  const week = label => {
    const match = /^(\d{4})-W(\d\d)$/.exec(label);
    if (!match) return NaN;
    const jan4 = day(match[1] + "-01-04");
    return jan4 - (jan4 + 3) % 7 + (Number(match[2]) - 1) * 7;
  };
  const data = array => Array.isArray(array) ? array : [];
  const fmt = (n, digits = 2) => finite(n)
    ? n.toLocaleString("en-US", {minimumFractionDigits: digits, maximumFractionDigits: digits})
    : "—";
  const ink = color => /^#[0-9a-f]{6}$/i.test(color) ? color : "var(--mut)";
  const dot = color => `<i class="cc-dot" style="--ink:${ink(color)}"></i>`;
  const label = row => dot(row.color) + esc(row.code);
  const models = rows.map(row => {
    const s = row.series || {};
    if (row.track === "beta") return {...row, s, days: data(s.dates).map(day)};
    const start = day(s.start_date);
    const bp = data(s.strategy_bp);
    let nav = 1;
    const equity = bp.map(b => {
      if (!finite(b)) nav = NaN;
      else nav *= Math.max(1e-6, 1 + b / 1e4);
      return (nav - 1) * 100;
    });
    return {...row, days: bp.map((_, i) => start + i), s: {equity, daily_returns: bp}};
  });

  let count = 0;
  function panel(title, subtitle) {
    const box = document.createElement("section");
    box.className = "cmp-panel";
    const index = String(++count).padStart(2, "0");
    box.innerHTML = `<header><h3><span class="cc-num">${index}</span>${esc(title)}</h3>
      <div class="cc-sub">${subtitle}</div></header><div class="cc-plot"></div>`;
    host.append(box);
    return box;
  }

  // Share one axis across comparable values, but never scale trade counts as ratios.
  function bars(title, fields, note = "", gate = null, separate = false) {
    const keys = fields.map(([name, , color]) => `<span>${color ? dot(color) : ""}${esc(name)}</span>`);
    const box = panel(title, `<span class="cc-keys">${keys.join("")}</span>${note ? " · " + esc(note) : ""}`);
    const bands = box.querySelector(".cc-plot");
    bands.className = "cc-bars";
    const axes = fields.map(field => {
      const group = separate ? [field] : fields;
      const values = models.flatMap(m => group.map(([, key]) => m[key])).filter(finite);
      const lo = Math.min(0, ...values);
      const hi = Math.max(0, ...values, gate || 0);
      return n => (n - lo) * 100 / (hi - lo || 1);
    });
    bands.innerHTML = models.map(m => {
      const desc = [m.code, ...fields.map(([name, key, , precision]) => name + " " + fmt(m[key], precision))].join(" · ");
      return `<div class="cc-row" aria-label="${esc(desc)}" title="${esc(desc)}">
        <span class="cc-code" style="grid-row:span ${fields.length}">${label(m)}</span>` +
        fields.map(([, key, color, precision], i) => {
          const pos = axes[i];
          const v = m[key];
          const bar = !finite(v) ? "" : `<i style="--ink:${ink(color || m.color)};left:${pos(Math.min(0, v))}%;width:${Math.abs(pos(v) - pos(0))}%"></i>`;
          const limit = gate ? `<b style="left:${pos(gate)}%"></b>` : "";
          return `<span class="cc-band">${bar}${limit}</span><span class="cc-val">${fmt(v, precision)}</span>`;
        }).join("") + "</div>";
    }).join("");
  }

  // Return a date-keyed map. The Beta return vectors begin one day after initial NAV.
  function points(dates, values, offset = 0) {
    const result = new Map();
    data(values).forEach((v, i) => {
      if (finite(v) && finite(dates[i + offset])) result.set(dates[i + offset], v);
    });
    return result;
  }

  function scale(values) {
    let low = 0, high = 0;
    for (const v of values) {
      low = Math.min(low, v);
      high = Math.max(high, v);
    }
    const range = high - low || 1;
    return [low < 0 ? low - range * .05 : 0, high > 0 ? high + range * .05 : low < 0 ? 0 : 1];
  }

  function plot(box, title, lo, hi) {
    const root = box.querySelector(".cc-plot");
    const width = Math.max(270, root.clientWidth || 570);
    const left = 54, right = width - 14, top = 13, bottom = 200;
    const y = v => bottom - (v - lo) / (hi - lo) * (bottom - top);
    const axis = n => n.toLocaleString("en-US", {notation: "compact", maximumSignificantDigits: 3});
    const line = (v, stroke, dash = "") =>
      `<path d="M${left} ${y(v)}H${right}" stroke="${stroke}" stroke-dasharray="${dash || "none"}"/>`;
    const parts = [];
    for (let i = 0; i <= 4; i++) {
      const tick = lo + (hi - lo) * i / 4;
      parts.push(line(tick, "var(--bd)"),
        `<text x="${left - 7}" y="${y(tick) + 4}" text-anchor="end">${axis(tick)}</text>`);
    }
    if (lo < 0 && hi > 0) parts.push(line(0, "var(--mut)"));
    function finish() {
      root.innerHTML = `<svg viewBox="0 0 ${width} 232" role="img" aria-label="${esc(title)}">${parts.join("")}</svg>
        <div class="cc-pop" hidden></div>`;
    }
    return {root, width, left, right, top, bottom, y, line, parts, finish};
  }

  function timeline(title, field, unit, {weekly = false, benchmark = false, ref = null, precision = 2} = {}) {
    const series = models.map(m => ({
      ...m, pts: points(weekly ? data(m.s.weeks).map(week) : m.days, m.s[field])
    }));
    const eth = benchmark && models.map(m => points(m.days, m.s.eth_return)).find(pts => pts.size);
    const missing = series.filter(s => !s.pts.size).map(m => m.code);
    const box = panel(title, esc(unit) +
      (weekly ? " · เส้นประแสดงค่าเฉลี่ย" : "") +
      (finite(ref) ? " · ทุนเริ่มต้น " + fmt(ref, 0) : "") +
      (eth ? ' · <label><input type="checkbox" checked> ETH Buy &amp; Hold</label>' : "") +
      (missing.length ? " · ไม่มีข้อมูล " + esc(missing.join(", ")) : ""));
    const check = box.querySelector("input");
    function draw() {
      const shown = series.filter(s => s.pts.size);
      if (!shown.length) {
        box.querySelector(".cc-plot").innerHTML = '<div class="cc-none">ไม่มีข้อมูลในช่วงนี้</div>';
        return;
      }
      if (check && check.checked) {
        shown.push({code:"ETH", color:"#eb9d31", benchmark:true, pts:eth});
      }
      const days = [...new Set(shown.flatMap(s => [...s.pts.keys()]))].sort((a,b) => a - b);
      const values = shown.flatMap(s => [...s.pts.values()]);
      if (finite(ref)) values.push(ref);
      const [lo, hi] = scale(values);
      const {root, width, left, right, top, bottom, y, line, parts, finish} = plot(box, title, lo, hi);
      const first = days[0], last = days[days.length-1];
      const step = weekly ? 7 : 1;
      const span = (last - first) / step;
      const dx = (right - left) / (span + (weekly ? 1 : 0) || 1);
      const x = d => span === 0 ? (left + right) / 2 : left + dx * ((d - first) / step + (weekly ? .5 : 0));
      const stamp = d => new Date(d * 86400000).toISOString().slice(0,10);
      const n = Math.min(days.length, width < 460 ? 3 : 5);
      for (let t = 0; t < n; t++) {
        const d = Math.round(first + (last - first) * t / Math.max(n - 1, 1));
        const date = stamp(d);
        const anchor = n === 1 ? "middle" : t === 0 ? "start" : t === n-1 ? "end" : "middle";
        const dateLabel = last - first > 150 ? date.slice(0, 7) : date.slice(5);
        parts.push(`<text x="${x(d)}" y="221" text-anchor="${anchor}">${dateLabel}</text>`);
      }
      if (finite(ref)) parts.push(line(ref, "#eb9d31", "5 4"));
      shown.forEach((m, j) => {
        const color = ink(m.color);
        if (weekly) {
          const w = dx * .9 / shown.length;
          let sum = 0;
          for (const [d,v] of m.pts) {
            parts.push(`<rect x="${(x(d) + (j - shown.length/2)*w).toFixed(2)}" y="${y(Math.max(v, 0)).toFixed(2)}" width="${w.toFixed(2)}" height="${Math.abs(y(0)-y(v)).toFixed(2)}" fill="${color}"/>`);
            sum += v;
          }
          parts.push(line(sum / m.pts.size, color, "3 5"));
        } else {
          let path = "", prev = null;
          for (const [d, v] of m.pts) {
            path += (d === prev + 1 && prev !== null ? "L" : "M") + x(d).toFixed(2) + " " + y(v).toFixed(2);
            prev = d;
          }
          parts.push(`<path d="${path}" fill="none" stroke="${color}" stroke-width="1.75" stroke-linejoin="round" ${m.benchmark ? 'stroke-dasharray="5 4"' : ""}/>`);
          parts.push(`<circle cx="${x(prev)}" cy="${y(m.pts.get(prev))}" r="2.6" fill="${color}"/>`);
        }
      });
      parts.push(`<path class="cc-marker" d="M0 ${top}V${bottom}" stroke="var(--fg-2)" stroke-dasharray="3 3" visibility="hidden"/>`);
      finish();
      const svg = root.querySelector("svg"), tip = root.querySelector(".cc-pop"), marker = root.querySelector(".cc-marker");
      svg.setAttribute("tabindex","0");
      let cursor = days.length - 1;
      function show(i) {
        cursor = Math.max(0, Math.min(days.length - 1, i));
        const d = days[cursor];
        marker.setAttribute("transform", "translate(" + x(d) + " 0)");
        marker.setAttribute("visibility", "visible");
        tip.hidden = false;
        tip.style.left = x(d) > width / 2 ? "0" : "auto";
        tip.style.right = x(d) > width / 2 ? "auto" : "0";
        tip.innerHTML = "<strong>" + (weekly ? "สัปดาห์ " : "") + stamp(d) + "</strong>" +
          shown.map(m => `<div><span>${label(m)}</span><b>${fmt(m.pts.get(d),precision)}</b></div>`).join("");
      }
      function hide() {
        marker.setAttribute("visibility", "hidden");
        tip.hidden = true;
      }
      function hover(ev) {
        const rect = svg.getBoundingClientRect();
        const px = (ev.clientX - rect.left) * width / rect.width;
        let a = 0, b = days.length - 1;
        while (a < b) {
          const mid = (a + b) >> 1;
          if ((x(days[mid]) + x(days[mid + 1])) / 2 < px) a = mid + 1;
          else b = mid;
        }
        show(a);
      }
      svg.onpointermove = svg.onpointerdown = hover;
      svg.onpointerleave = e => { if (e.pointerType !== "touch") hide(); };
      svg.onfocus = () => show(cursor);
      svg.onblur = hide;
      svg.onkeydown = e => {
        if (e.key === "Escape") hide();
        if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
          e.preventDefault();
          show(cursor + (e.key === "ArrowRight" ? 1 : -1));
        }
      };
    }
    if (check) {
      check.checked = host.dataset.ethHidden !== "1";
      check.onchange = () => {
        host.dataset.ethHidden = check.checked ? "0" : "1";
        draw();
      };
    }
    draw();
  }

  function scatter() {
    const yKey = isAlpha ? "cagr_pct" : "total_return_pct";
    const yName = isAlpha ? "CAGR" : "ผลตอบแทนรวม";
    const box = panel("Risk vs Return", "X · Max DD (%)　Y · " + yName + " (%)");
    const shown = models.filter(m => finite(m.max_drawdown_pct) && finite(m[yKey]));
    if (!shown.length) {
      box.querySelector(".cc-plot").innerHTML = '<div class="cc-none">ไม่มีข้อมูลในช่วงนี้</div>';
      return;
    }
    const {left, right, y, parts, finish} = plot(box, "Risk vs Return", ...scale(shown.map(m => m[yKey])));
    const maxX = Math.max(...shown.map(m => m.max_drawdown_pct)) * 1.1 || 1;
    for (let i = 0; i < 5; i++) {
      const x = left + (right - left) * i / 4;
      parts.push(`<text x="${x}" y="221" text-anchor="${i === 4 ? "end" : "middle"}">${fmt(i*maxX/4, 1)}</text>`);
    }
    for (const m of shown) {
      const x = left + (right-left) * m.max_drawdown_pct / maxX;
      const detail = `${m.code} · DD ${fmt(m.max_drawdown_pct)}% · ${yName} ${fmt(m[yKey])}%`;
      parts.push(`<circle stroke="var(--card)" stroke-width="1.5" fill="${ink(m.color)}" cx="${x}" cy="${y(m[yKey])}" r="6">
        <title>${esc(detail)}</title></circle>`);
    }
    finish();
  }

  function returnsMap(m, name = "daily_returns") {
    const values = data(m.s[name]);
    const offset = m.days.length - values.length;
    if (offset !== 0 && offset !== 1) return new Map();
    return points(m.days, values, offset);
  }

  function pearson(a, b) {
    let n = 0, mx = 0, my = 0, xx = 0, yy = 0, xy = 0;
    for (const [d, x] of a) {
      if (!b.has(d)) continue;
      const y = b.get(d);
      const dx = x - mx, dy = y - my;
      n++;
      mx += dx / n;
      my += dy / n;
      xx += dx * (x - mx);
      yy += dy * (y - my);
      xy += dx * (y - my);
    }
    const value = n > 1 && xx > 0 && yy > 0 ? Math.max(-1, Math.min(1, xy / Math.sqrt(xx * yy))) : null;
    return {value, n};
  }

  function matrix() {
    const box = panel("Daily Return Correlation", "Pearson · เฉพาะวันที่มีข้อมูลตรงกัน · สีฟ้าคือบวก สีส้มคือลบ · — ข้อมูลไม่พอหรือไม่มีความแปรปรวน");
    box.classList.add("cc-matrix");
    const entries = models.map(m => ({...m, values:returnsMap(m)}));
    if (isBeta) {
      const eth = new Map();
      for (const m of models) {
        for (const [d,v] of returnsMap(m,"eth_daily_returns")) eth.set(d,v);
      }
      if (eth.size) entries.push({code:"ETH", color:"#eb9d31", values:eth});
    }
    const cols = entries.map(m => `<th scope="col">${esc(m.code)}</th>`).join("");
    const body = entries.map(a => {
      const cells = entries.map(b => {
        const {value,n} = pearson(a.values,b.values);
        const rgb = value >= 0 ? "14, 165, 233" : "249, 115, 22";
        const tint = finite(value) ? `background:rgba(${rgb},${.05 + Math.abs(value)*.47})` : "";
        const tip = `${a.code} × ${b.code} · ${fmt(value, 4)} · ${n} วัน`;
        return `<td style="${tint}" title="${esc(tip)}">${fmt(value)}</td>`;
      }).join("");
      return `<tr><th scope="row">${label(a)}</th>${cells}</tr>`;
    }).join("");
    box.querySelector(".cc-plot").innerHTML = `<div class="cc-matrix-scroll"><table class="cc-heat" style="min-width:${(entries.length + 1)*74}px">
      <thead><tr><th>โมเดล</th>${cols}</tr></thead><tbody>${body}</tbody></table></div>`;
  }

  const blue = "#4593ef", amber = "#e59b36", green = "#1ab782", violet = "#a78bfa";
  const dd = () => {
    const gate = isBeta ? 40 : isAlpha ? 50 : null;
    bars("Max Drawdown", [["%", "max_drawdown_pct"]], gate ? "เส้นประแสดงเกณฑ์ " + gate + "%" : "", gate);
  };
  if (isBeta) {
    const capital = models[0].initial_capital;
    timeline("Weekly Realized CF", "weekly", "USDT", {weekly:true});
    timeline("Accumulated Realized CF", "cf", "USDT · เฉพาะไม้ที่ปิดแล้ว");
    timeline("Equity Returns vs ETH", "equity", "% · รวมสถานะค้าง", {benchmark:true});
    dd();
    timeline("Remaining Inventory", "inventory", "ETH", {precision:3});
    timeline("Capital Utilization", "capital", "USDT", {ref:models.every(m => m.initial_capital === capital) ? capital : null});
    bars("Executed Trading Volume", [["Buy ETH","buy_volume_eth",green],["Sell ETH","sell_volume_eth",blue]]);
  } else if (isAlpha) {
    timeline("Equity Return", "equity", "% · ทบต้นรายวัน");
    dd();
    bars("Net Return vs Buy & Hold", [["Strategy %","total_return_pct",blue],["Buy & Hold %","buy_hold_return_pct","#94a3b8"]]);
    bars("In-Sample vs OOS Sharpe", [["IS","is_sharpe_ann",amber],["OOS","oos_sharpe_ann",green]]);
    scatter();
    bars("Exposure & Win Rate", [["Exposure %","exposure_pct",green],["Win rate %","win_rate_pct",violet]]);
    bars("Trades & Profit Factor", [["Trades","trades",amber,0],["Profit factor","profit_factor",violet]],
      "แต่ละสีใช้สเกลแยกกัน", null, true);
  } else {
    timeline("Equity Return", "equity", "% · ผลตอบแทนสะสมของแต่ละโมเดล");
    dd();
    bars("Total Return", [["%","total_return_pct"]], "Alpha เต็มช่วง · Beta รวมสถานะค้าง");
    scatter();
    bars("Annualized Sharpe", [["Sharpe","sharpe_daily_ann"]]);
    bars("Annualized Volatility", [["%","ann_vol_pct"]]);
    bars("Equity R²", [["R²","equity_r2",null,3]]);
  }
  bars(isBeta ? "Beta & Correlation vs ETH" : "Beta & Correlation vs Benchmark",
    [["Beta","beta",amber],["Corr","corr",violet]], isBeta ? "" : "เทียบสินทรัพย์อ้างอิงของแต่ละโมเดล");
  matrix();
}
