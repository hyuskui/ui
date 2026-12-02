// The chart gallery from registry/examples/charts, each in the state its demo shows. Marks are
// vectors, ellipse arcs and rects bound to chart/1..5, and market/up and market/down for the order
// book and portfolio. Geometry, scales and sample data follow registry/ui/chart.rs.

const CHARTS = (() => {
  const CARD_W = 400; // a gallery cell
  const WIDE_W = 1200; // an _interactive chart spans the gallery row
  const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
  const LONG_MONTHS = ["January", "February", "March", "April", "May", "June"];
  const DESKTOP = [186, 305, 237, 73, 209, 214];
  const MOBILE = [80, 200, 120, 190, 130, 140];
  const BROWSERS = ["Chrome", "Safari", "Firefox", "Edge", "Other"];
  const VISITORS = [275, 200, 187, 173, 90];
  const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
  const RUNNING = [450, 380, 520, 140, 600, 480];
  const SWIMMING = [300, 420, 120, 550, 350, 400];
  const chart = (i) => `chart/${(i % 5) + 1}`;
  const PALETTE = [0, 1, 2, 3, 4].map(chart);

  // ---- Numbers, as chart.rs formats them ----

  const groupDigits = (digits) => digits.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  const commas = (v) => groupDigits(Math.round(v).toFixed(0));
  function compactNumber(value, decimals) {
    const a = Math.abs(value);
    const [scaled, suffix] = a >= 1e12 ? [value / 1e12, "T"] : a >= 1e9 ? [value / 1e9, "B"] : a >= 1e6 ? [value / 1e6, "M"] : a >= 1e3 ? [value / 1e3, "K"] : [value, ""];
    let t = scaled.toFixed(decimals);
    if (t.includes(".")) t = t.replace(/0+$/, "").replace(/\.$/, "");
    return t + suffix;
  }
  const compactSize = (v) => compactNumber(v, v >= 100 ? 1 : 2);
  const moneyCompact = (v) => `${v < 0 ? "-" : ""}$${compactNumber(Math.abs(v), 2)}`;
  function money(v) {
    const [int, frac] = Math.abs(v).toFixed(Math.abs(v) >= 1 ? 2 : 4).split(".");
    return `${v < 0 ? "-" : ""}$${groupDigits(int)}.${frac}`;
  }
  const signedPct = (v) => `${v > 0 ? "+" : v < 0 ? "−" : ""}${Math.abs(v).toFixed(2)}%`;

  /** The two lines under every chart card. */
  const footer = () => col({ name: "Footer", gap: 8 }, [
    row({ gap: 8 }, [text("Trending up by 5.2% this month", { s: 14, wt: "Medium" }), icon("TRENDING_UP", 16)]),
    text("January - June 2024", { s: 14, c: "muted_foreground" }),
  ]);
  /** A new-york Card: 24px inset and gaps, a semibold title, the chart and the footer. */
  const card = (title, desc, body, o = {}) => surface({ name: "Card", w: o.w || CARD_W, p: [24, 0], gap: 24 }, [
    col({ name: "Header", w: "fill", gap: 8, p: [0, 24] }, [text(title, { s: 16, wt: "SemiBold" }), text(desc, { s: 14, c: "muted_foreground", w: "fill" })]),
    col({ name: "Content", w: "fill", p: [0, 24], align: o.center ? "center" : "start" }, [body]),
    o.footer === false ? null : col({ w: "fill", p: [0, 24] }, [footer()]),
  ].filter(Boolean));
  const selectBox = (value, w) => row({ name: "Select", w, h: 36, p: [0, 12], r: "radius-md", stroke: "input", fill: "background", justify: "between", effects: SHADOW_SM }, [
    text(value, { s: 14 }), icon("CHEVRON_DOWN", 16, "muted_foreground")]);

  // ---- PieChart ----

  /** o: slices [[label, value]], size, inner, active, labels, insideLabels, rings, caption, legend */
  function pie(o) {
    const size = o.size || 240, half = size / 2;
    const room = 6 + (o.labels ? 22 : 0);
    const outer = Math.min((half - 5) * 0.8, half - room);
    const rings = o.rings || [];
    const pieOuter = rings.length ? outer * 0.55 : outer, pieInner = pieOuter * (o.inner || 0);
    const f = box("N", { name: "Pie", w: size, h: size });
    // Angles in degrees counterclockwise from 3 o'clock, as Recharts measures them.
    const sector = (rIn, rOut, a0, a1, token, name) => chartAt(f, slice(rOut * 2, 90 - a1, 90 - a0, token, { inner: rIn / rOut, name }), half - rOut, half - rOut);
    const ends = (vals) => { const total = vals.reduce((a, v) => a + v, 0) || 1; let acc = 0; return vals.map((v) => (acc += (v / total) * 360)); };
    const values = o.slices.map((s) => s[1]);
    const pieEnds = ends(values);
    pieEnds.forEach((end, i) => {
      const start = i ? pieEnds[i - 1] : 0;
      const grow = o.active === i ? 6 : 0;
      sector(pieInner, pieOuter + grow, start, end, chart(i), o.slices[i][0]);
      const mid = ((90 - (start + end) / 2) * Math.PI) / 180;
      const pos = (r) => [half + r * Math.sin(mid), half - r * Math.cos(mid)];
      if (o.insideLabels) { const [x, y] = pos((pieInner + pieOuter) / 2); chartLabel(f, o.slices[i][0], x, y, "center", { c: "background", o: 0.95 }); }
      if (o.labels) { const [x, y] = pos(pieOuter + grow + 8); chartLabel(f, chartValue(values[i]), x, y, Math.sin(mid) >= 0 ? "right" : "left"); }
    });
    const band = rings.length ? (outer - pieOuter) / rings.length : 0;
    rings.forEach((ring, k) => {
      const rIn = pieOuter + band * k + 6, e = ends(ring.map((s) => s[1]));
      e.forEach((end, i) => sector(rIn, rIn + band - 6, i ? e[i - 1] : 0, end, chart(i), `Ring / ${ring[i][0]}`));
    });
    if (pieInner > 0) {
      const [value, caption] = o.active != null ? [values[o.active], o.slices[o.active][0]] : [values.reduce((a, v) => a + v, 0), o.caption || "Total"];
      chartAt(f, col({ name: "Center", w: size, align: "center" }, [text(chartValue(value), { s: 24, wt: "SemiBold", lh: 30 }), text(caption, { s: 12, c: "muted_foreground" })]), 0, half - 23);
    }
    if (o.legend === false) return f;
    return col({ name: "Pie Chart", align: "center", gap: 0 }, [f,
      chartLegend(o.slices.map(([l], i) => { const it = chartLegendItem(l, chart(i)); if (o.active != null && o.active !== i) it.opacity = 0.5; return it; }), size)]);
  }

  // ---- RadarChart ----

  /** o: categories, series [{ label, values }], grid ("polygon"|"circle"|"spokes"|"none"), gridFill, spokes, fill, dots, labels, legend */
  function radar(o) {
    const size = 250, c = size / 2, n = o.categories.length;
    const radius = ((size - 10) / 2) * 0.8;
    const grid = o.grid || "polygon";
    const series = o.series.map((s, i) => ({ token: chart(i), ...s }));
    const scale = rechartsScale(0, Math.max(...series.flatMap((s) => s.values)), 5);
    const pos = (r, ix) => { const a = (ix / n) * Math.PI * 2; return [c + r * Math.sin(a), c - r * Math.cos(a)]; };
    const ring = (r) => o.categories.map((_, ix) => pos(r, ix));
    const f = box("N", { name: "Radar", w: size, h: size });
    const ticks = scale.ticks.filter((t) => t > 0);
    for (let k = ticks.length - 1; k >= 0; k--) {
      const r = radius * (1 - scale.ratio(ticks[k]));
      if (o.gridFill && grid !== "none") {
        const tint = k % 2 === 0 ? "muted" : "background";
        if (grid === "circle") chartAt(f, dot(r * 2, tint, { name: "Ring fill" }), c - r, c - r);
        else f.appendChild(polygon(ring(r), { fill: tint, name: "Ring fill" }));
      }
      if (grid === "polygon") f.appendChild(polygon(ring(r), { stroke: "border", sw: 1, name: "Ring" }));
      if (grid === "circle") chartAt(f, dot(r * 2, null, { stroke: "border", name: "Ring" }), c - r, c - r);
    }
    if (grid !== "none" && (o.spokes !== false || grid === "spokes")) o.categories.forEach((_, ix) => f.appendChild(shape([["M", c, c], ["L", ...pos(radius, ix)]], { stroke: "border", sw: 1, name: "Spoke" })));
    series.forEach((s) => {
      const pts = s.values.map((v, ix) => pos(radius * (1 - scale.ratio(v)), ix));
      if (o.fill !== false) f.appendChild(polygon(pts, { fill: s.token, fillO: 0.6, name: `Area / ${s.label}` }));
      f.appendChild(polygon(pts, { stroke: s.token, sw: 2, name: `Line / ${s.label}` }));
      if (o.dots) pts.forEach(([x, y]) => chartAt(f, dot(8, s.token, { name: "Dot" }), x - 4, y - 4));
    });
    o.categories.forEach((cat, ix) => {
      const a = (ix / n) * Math.PI * 2;
      const [x, y] = pos(radius + 8, ix);
      const str = o.labels ? `${cat} ${series.map((s) => chartValue(s.values[ix])).join(" / ")}` : cat;
      if (Math.abs(Math.sin(a)) < 1e-3) chartLabel(f, str, x, (Math.cos(a) > 0 ? y - 12 : y - 3.5) + 20, "above", { c: "muted_foreground" });
      else chartLabel(f, str, x, y, Math.sin(a) > 0 ? "right" : "left", { c: "muted_foreground" });
    });
    if (o.legend === false) return f;
    return col({ name: "Radar Chart", align: "center", gap: 0 }, [f, chartLegend(series.map((s) => chartLegendItem(s.label, s.token)), size)]);
  }

  // ---- RadialChart ----

  /** o: bars [[label, value]], start, end (degrees, counterclockwise from 3 o'clock), inner, max, stacked, track, labels, center [value, caption] */
  function radial(o) {
    const size = 240, c = size / 2;
    const outer = c - 4, inner = outer * (o.inner ?? 0.3);
    const start = o.start ?? 0, sweep = (o.end ?? 360) - start;
    const values = o.bars.map((b) => b[1]);
    const max = o.max ?? (o.stacked ? values.reduce((a, v) => a + v, 0) : Math.max(...values));
    const f = box("N", { name: "Radial", w: size, h: size });
    const arcAt = (rIn, rOut, a, b, token, name) => {
      const [lo, hi] = a <= b ? [a, b] : [b, a];
      return chartAt(f, slice(rOut * 2, 90 - hi, 90 - lo, token, { inner: rIn / rOut, name }), c - rOut, c - rOut);
    };
    if (o.stacked) {
      if (o.track) arcAt(inner, outer, start, start + sweep, "muted", "Track");
      let from = start;
      o.bars.forEach(([l, v], i) => { const to = from + (sweep * v) / max; arcAt(inner, outer, from, to, chart(i), l); from = to; });
    } else {
      const band = (outer - inner) / o.bars.length;
      o.bars.forEach(([l, v], i) => {
        const rIn = inner + band * i + band * 0.125, rOut = rIn + band * 0.75;
        if (o.track) arcAt(rIn, rOut, start, start + sweep, "muted", `Track / ${l}`);
        arcAt(rIn, rOut, start, start + (sweep * v) / max, chart(i), l);
        if (o.labels) {
          const a = Math.PI / 2 - ((start * Math.PI) / 180 + 0.08 * Math.sign(sweep));
          const r = (rIn + rOut) / 2;
          chartLabel(f, l, c + r * Math.sin(a), c - r * Math.cos(a), "right", { c: "background", o: 0.95 });
        }
      });
    }
    if (o.center) chartAt(f, col({ name: "Center", w: size, align: "center" }, [text(o.center[0], { s: 28, wt: "Bold", lh: 34 }), text(o.center[1], { s: 12, c: "muted_foreground" })]), 0, c - 25);
    return f;
  }

  // ---- Market data: mulberry32, Book::sample and sample_portfolio ----

  function mulberry32(seed) {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = Math.imul(a ^ (a >>> 15), 1 | a) >>> 0;
      t = ((t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t) >>> 0;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  const round2 = (v) => Math.round(v * 100) / 100;
  function sampleBook(mid, seed, levels, tick, depth) {
    const rand = mulberry32(seed);
    const step = tick ?? Math.max(round2(mid * 0.0006), 0.01);
    const side = (dir) => {
      let total = 0;
      return Array.from({ length: levels }, (_, i) => {
        const base = depth * (0.18 + ((i + 1) / levels) * 0.9);
        const whale = rand() > 0.87 ? 2.4 : 1;
        const size = Math.round(base * (0.55 + rand() * 0.9) * whale);
        total += size;
        return { price: round2(mid + dir * step * (i + 1)), size, total };
      });
    };
    const asks = side(1);
    const bids = side(-1);
    return { mid, asks, bids };
  }

  /** chart.rs's OrderBook, at rest (a live book before its first update). */
  function orderBook(book, symbol, live) {
    const W = CARD_W, inner = W - 16, rowH = 22;
    const maxTotal = Math.max(book.bids[book.bids.length - 1].total, book.asks[book.asks.length - 1].total, 1);
    const mono = (s, o = {}) => text(s, { s: o.s || 11, mono: true, c: o.c || "foreground", o: o.o, wt: o.wt, lh: 16 });
    const level = (lv, up) => {
      const token = up ? "market/up" : "market/down";
      const r = box("N", { name: `Level / ${money(lv.price)}`, w: W, h: rowH });
      const dw = Math.max(lv.total / maxTotal, 0.02) * (W - 8);
      chartAt(r, rect(dw, rowH - 2, { fill: token, fillO: 0.13, r: 3, name: "Depth" }), W - 4 - dw, 1);
      chartAt(r, mono(money(lv.price), { c: token }), 8, 3);
      const size = mono(compactSize(lv.size), { o: 0.8 });
      chartAt(r, size, 8 + inner * 0.69 - size.width, 3);
      const total = mono(compactSize(lv.total), { c: "muted_foreground" });
      chartAt(r, total, W - 8 - total.width, 3);
      return r;
    };
    const spread = book.asks[0].price - book.bids[0].price;
    const digits = book.mid >= 100 ? 2 : book.mid >= 1 ? 3 : 5;
    const col3 = (l, share, end) => row({ w: Math.round(inner * share), justify: end ? "end" : "start" }, [mono(l, { s: 9.5, c: "muted_foreground" })]);
    return col({ name: "Order Book", w: W, r: 12, stroke: "border", fill: "card", clip: true }, [
      row({ name: "Header", w: "fill", p: [8, 10], justify: "between", stroke: "border", sides: "b" }, [
        row({ gap: 6 }, [mono(symbol, { wt: "Medium" }), mono("Order book", { c: "muted_foreground", wt: "Medium" })]),
        live ? row({ gap: 4 }, [dot(6, "market/up", { name: "Live" }), mono("LIVE", { s: 9, c: "muted_foreground" })]) : null,
      ].filter(Boolean)),
      row({ name: "Columns", w: "fill", p: [6, 8] }, [col3("PRICE", 0.38, false), col3("SIZE", 0.31, true), col3("TOTAL", 0.31, true)]),
      col({ name: "Asks", w: "fill" }, [...book.asks].reverse().map((lv) => level(lv, false))),
      col({ name: "Spread", w: "fill", p: [4, 0] }, [row({ w: "fill", p: [6, 8], justify: "between", stroke: "border", sides: "tb", fill: "foreground", fillO: 0.02 }, [
        mono(money(book.mid), { wt: "Medium" }),
        mono(`spread $${spread.toFixed(digits)} · ${((spread / book.mid) * 100).toFixed(3)}%`, { s: 10, c: "muted_foreground" })])]),
      col({ name: "Bids", w: "fill", p: [0, 0, 4, 0] }, book.bids.map((lv) => level(lv, true))),
    ].filter(Boolean));
  }

  const MONTH_NAMES = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  function civilFromDays(day) {
    const z = day + 719468, era = Math.floor(z / 146097), doe = z - era * 146097;
    const yoe = Math.floor((doe - Math.floor(doe / 1460) + Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365);
    const doy = doe - (365 * yoe + Math.floor(yoe / 4) - Math.floor(yoe / 100));
    const mp = Math.floor((5 * doy + 2) / 153);
    const d = doy - Math.floor((153 * mp + 2) / 5) + 1;
    const m = mp < 10 ? mp + 3 : mp - 9;
    return [yoe + era * 400 + (m <= 2 ? 1 : 0), m - 1, d];
  }
  function daysFromCivil(year, month, day) {
    const y = month <= 2 ? year - 1 : year, era = Math.floor(y / 400), yoe = y - era * 400;
    const doy = Math.floor((153 * (month > 2 ? month - 3 : month + 9) + 2) / 5) + day - 1;
    return era * 146097 + yoe * 365 + Math.floor(yoe / 4) - Math.floor(yoe / 100) + doy - 719468;
  }
  const dateShort = (day) => { const [, m, d] = civilFromDays(day); return `${MONTH_NAMES[m]} ${d}`; };
  const dateFull = (day) => { const [y, m, d] = civilFromDays(day); return `${MONTH_NAMES[m]} ${d}, ${y}`; };
  function samplePortfolio(seed, start) {
    const LEN = 420, end = daysFromCivil(2026, 8, 21), rand = mulberry32(seed);
    let value = start, basis = start;
    return Array.from({ length: LEN }, (_, i) => {
      if (i > 0 && i % 30 === 0) { const dep = Math.round(start * 0.045); basis += dep; value += dep; }
      value = Math.max(value * (1 + (rand() - 0.47) * 0.021), 1);
      return { day: end - (LEN - 1 - i), value: Math.round(value), basis: Math.round(basis) };
    });
  }
  function priceTicks(lo, hi, target) {
    const raw = (hi - lo) / target, mag = Math.pow(10, Math.floor(Math.log10(raw))), norm = raw / mag;
    const step = mag * (norm >= 7.5 ? 10 : norm >= 3.5 ? 5 : norm >= 2.25 ? 2.5 : norm >= 1.5 ? 2 : 1);
    const out = [];
    for (let v = Math.ceil(lo / step) * step; v <= hi + step * 0.001; v += step) out.push(Math.round(v / step) * step);
    return out;
  }

  /** chart.rs's PortfolioChart in its resting state: the range's last day read out, no hover. */
  function portfolio(o) {
    const all = samplePortfolio(31337, 42000);
    const ranges = [["1W", 7], ["1M", 30], ["3M", 90], ["6M", 180], ["1Y", 365], ["ALL", null]];
    const days = ranges.find((r) => r[0] === o.range)[1];
    const view = days && days < all.length ? all.slice(all.length - days) : all;
    const n = view.length;
    let peak = -Infinity;
    const dd = view.map((p) => { peak = Math.max(peak, p.value); return peak > 0 ? ((p.value - peak) / peak) * 100 : 0; });
    const maxDd = Math.min(0, ...dd);
    const last = view[n - 1], pnl = last.value - last.basis, pnlPct = (pnl / last.basis) * 100;
    const up = last.value < last.basis ? "market/down" : "market/up";
    const mono = (s, o2 = {}) => text(s, { s: o2.s || 12, mono: true, c: o2.c || "foreground", wt: o2.wt, lh: o2.lh, o: o2.o });
    const stat = (l, v, c) => row({ gap: 4 }, [mono(l, { s: 10.5, c: "muted_foreground", lh: 14 }), mono(v, { s: 10.5, c, lh: 14 })]);
    const header = row({ name: "Header", w: "fill", justify: "between", align: "start", gap: 16 }, [
      col({ gap: 0 }, [
        mono("Portfolio", { wt: "Medium", lh: 16 }),
        row({ gap: 10, align: "end", p: [4, 0, 0, 0] }, [mono(moneyCompact(last.value), { s: 26, wt: "Medium", lh: 32 }),
          col({ p: [0, 0, 4, 0] }, [mono(`${pnl >= 0 ? "+" : "−"}${moneyCompact(Math.abs(pnl))} (${signedPct(pnlPct)})`, { c: pnl >= 0 ? "market/up" : "market/down", lh: 16 })])]),
        row({ gap: 12, p: [6, 0, 0, 0] }, [mono(dateFull(last.day), { s: 10.5, c: "muted_foreground", lh: 14 }), stat("Basis", moneyCompact(last.basis), "foreground"),
          stat("Drawdown", `${dd[n - 1].toFixed(2)}%`, dd[n - 1] < -0.05 ? "market/down" : "foreground"), stat("Max DD", `${maxDd.toFixed(2)}%`, "foreground")]),
      ]),
      row({ name: "Ranges", p: 2, r: "radius-full", fill: "foreground", fillO: 0.045 }, ranges.map(([l]) => l === o.range
        ? row({ p: [4, 10], r: "radius-full", fill: "background", stroke: "foreground", strokeO: 0.06, effects: SHADOW_SM }, [mono(l, { s: 11 })])
        : row({ p: [4, 10] }, [mono(l, { s: 11, c: "muted_foreground" })]))),
    ]);

    const w = o.w, h = o.h, f = box("N", { name: "Plot", w, h });
    const x0 = 12, x1 = w - 66, plotW = x1 - x0, innerTop = 12, innerBottom = h - 22;
    const ddH = o.drawdown ? (innerBottom - innerTop) * 0.24 : 0;
    const valueBottom = innerBottom - (o.drawdown ? ddH + 14 : 0), ddTop = innerBottom - ddH;
    const step = plotW / n, cx = (i) => x0 + step * (i + 0.5);
    let lo = Infinity, hi = -Infinity;
    for (const p of view) { lo = Math.min(lo, p.value, p.basis); hi = Math.max(hi, p.value, p.basis); }
    const pad = (hi - lo) * 0.12 || Math.abs(hi) * 0.05 || 1;
    lo -= pad; hi += pad;
    const vy = (v) => valueBottom - ((v - lo) / (hi - lo)) * (valueBottom - innerTop);
    const ddY = (v) => ddTop + (Math.abs(v) / Math.max(Math.abs(maxDd), 1)) * ddH;
    for (const t of priceTicks(lo, hi, 4)) {
      const y = vy(t);
      if (y < innerTop - 1 || y > valueBottom + 1) continue;
      f.appendChild(shape([["M", x0, y], ["L", x1, y]], { stroke: "foreground", strokeO: 0.12, sw: 1, dash: [2, 4], name: "Grid" }));
      const l = mono(Math.abs(t) >= 10000 ? moneyCompact(t) : money(t), { s: 10.5, c: "muted_foreground", lh: 14 });
      chartAt(f, l, x1 + 8, y - 7);
    }
    const valuePts = view.map((p, i) => [cx(i), vy(p.value)]);
    f.appendChild(shape([...trace(valuePts), ["L", cx(n - 1), valueBottom], ["L", cx(0), valueBottom], ["Z"]], { fill: up, fillO: 0.1, name: "Value area" }));
    f.appendChild(shape(trace(view.map((p, i) => [cx(i), vy(p.basis)]), "linear"), { stroke: "foreground", strokeO: 0.4, sw: 1.4, dash: [5, 4], name: "Basis" }));
    f.appendChild(shape(trace(valuePts), { stroke: up, sw: 2, name: "Value" }));
    if (o.drawdown) {
      f.appendChild(shape([["M", x0, ddTop], ["L", x1, ddTop]], { stroke: "foreground", strokeO: 0.18, sw: 1, name: "Rule" }));
      const ddPts = dd.map((v, i) => [cx(i), ddY(v)]);
      f.appendChild(shape([...trace(ddPts), ["L", cx(n - 1), ddTop], ["L", cx(0), ddTop], ["Z"]], { fill: "market/down", fillO: 0.18, name: "Drawdown area" }));
      f.appendChild(shape(trace(ddPts), { stroke: "market/down", strokeO: 0.75, sw: 1.2, name: "Drawdown" }));
      chartAt(f, mono("DRAWDOWN", { s: 9.5, wt: "Medium", c: "muted_foreground", o: 0.9, lh: 13 }), x0 + 2, ddTop - 9 - 6.5);
      chartAt(f, mono(`${maxDd.toFixed(1)}%`, { s: 9.5, c: "muted_foreground", lh: 13 }), x1 + 8, ddTop + ddH - 6.5);
    }
    const want = Math.min(Math.max(Math.floor(plotW / 96), 2), 6);
    const gap = Math.max(Math.floor((n - 1) / (want - 1)), 1);
    const ticks = [];
    for (let i = 0; i < n; i += gap) ticks.push(i);
    if (ticks[ticks.length - 1] !== n - 1) {
      while (ticks.length && cx(n - 1) - cx(ticks[ticks.length - 1]) < 62) ticks.pop();
      ticks.push(n - 1);
    }
    for (const i of ticks) {
      const l = mono(dateShort(view[i].day), { s: 10.5, c: "muted_foreground", lh: 14 });
      chartAt(f, l, Math.min(Math.max(cx(i), x0 + 14), x1 - 14) - l.width / 2, innerBottom + 12 - 7);
    }
    return col({ name: "Portfolio Chart", w: w + 48, p: 24, gap: 12, fill: "card", stroke: "border", r: "radius-card" }, [header, f]);
  }

  // ---- The _interactive charts' ninety days of visits ----

  function visits(seed, desktop, mobile) {
    let s = seed >>> 0;
    const next = () => { s = (Math.imul(s, 1103515245) + 12345) >>> 0; return ((s >>> 16) & 0x7fff) / 32767; };
    const rows = [];
    for (const [month, days] of [["Apr", 30], ["May", 31], ["Jun", 30]]) for (let d = 1; d <= days; d++) {
      const t = rows.length;
      const dv = desktop(t, next), mv = mobile(t, next);
      rows.push([`${month} ${d}`, Math.round(dv), Math.round(mv)]);
    }
    return rows;
  }
  const splitVisits = (seed) => visits(seed, (t, r) => 230 + 110 * Math.sin(t / 6) + 150 * r(), (t, r) => 150 + 80 * Math.sin(t / 5 + 2) + 120 * r());
  const titleBlock = (title, desc) => col({ gap: 6 }, [text(title, { s: 16, wt: "SemiBold" }), text(desc, { s: 14, c: "muted_foreground" })]);
  /** Bar and Line - Interactive: a header with the two device totals as tabs, desktop selected. */
  function splitInteractive(title, kind, seed) {
    const rows = splitVisits(seed);
    const totals = [["Desktop", rows.reduce((a, r) => a + r[1], 0)], ["Mobile", rows.reduce((a, r) => a + r[2], 0)]];
    const tab = ([l, v], on) => col({ name: `Tab / ${l}`, h: "fill", p: [16, 24], gap: 4, justify: "center", stroke: "border", sides: "l", fill: on ? "muted" : null }, [
      text(l, { s: 12, c: "muted_foreground" }), text(commas(v), { s: 24, wt: "Bold", lh: 28 })]);
    return col({ name: "Card", w: WIDE_W, gap: 24, p: [0, 0, 24, 0], fill: "card", stroke: "border", r: "radius-card", clip: true }, [
      row({ name: "Header", w: "fill", align: "start", stroke: "border", sides: "b" }, [
        col({ grow: true, p: [20, 24], gap: 6 }, [text(title, { s: 16, wt: "SemiBold" }), text("Showing total visitors for the last 3 months", { s: 14, c: "muted_foreground" })]),
        tab(totals[0], true), tab(totals[1], false)]),
      col({ w: "fill", p: [0, 24] }, [plot({
        kind, w: WIDE_W - 48, h: 250, categories: rows.map((r) => r[0]), series: [{ label: "Desktop", values: rows.map((r) => r[1]), token: chart(0) }],
        yAxis: false, legend: false, barR: 2, curve: "monotone",
      })]),
    ]);
  }

  // ---- The gallery ----

  const months = (series, o = {}) => ({ categories: MONTHS, series, ...o });
  const desktop = (o = {}) => ({ label: "Desktop", values: DESKTOP, ...o });
  const mobile = (o = {}) => ({ label: "Mobile", values: MOBILE, ...o });
  const stacked2 = [mobile({ token: chart(1) }), desktop({ token: chart(0) })];
  const cart = (title, desc, o) => () => card(title, desc, plot({ w: CARD_W - 48, ...o }));
  const activity = (title, desc, o = {}) => cart(title, desc, {
    kind: "bar", categories: DAYS, series: [{ label: o.names?.[0] || "Running", values: RUNNING, icon: o.icons?.[0] }, { label: o.names?.[1] || "Swimming", values: SWIMMING, icon: o.icons?.[1] }],
    stacked: true, hover: 1, yAxis: false, legend: false, ...o.chart,
  });
  const kcal = (v) => `${Math.round(v)} kcal`;
  const pieCard = (title, o, desc = "January - June 2024") => () => card(title, desc, pie({ slices: BROWSERS.map((b, i) => [b, VISITORS[i]]), legend: false, ...o }), { center: true });
  const radarCard = (title, o) => () => card(title, "Showing total visitors for the last 6 months", radar({ categories: LONG_MONTHS, legend: false, ...o }), { center: true });
  const radialCard = (title, o) => () => card(title, "January - June 2024", radial({ bars: BROWSERS.map((b, i) => [b, VISITORS[i]]), ...o }), { center: true });
  const entry = (name, file, desc, build) => ({ name, file, desc, build });

  return [
    // Area
    entry("Area Chart - Interactive", "area_interactive", "Ninety days of visits with a range picker. Labels thin out on their own when there are too many days to fit.", () => {
      const rows = visits(7, (t, r) => 220 + 120 * Math.sin(t / 5) + 140 * r(), (t, r) => 140 + 90 * Math.sin(t / 4 + 1) + 110 * r());
      return col({ name: "Card", w: WIDE_W, gap: 24, p: [24, 0], fill: "card", stroke: "border", r: "radius-card" }, [
        row({ name: "Header", w: "fill", p: [0, 24, 20, 24], gap: 16, align: "start", justify: "between", stroke: "border", sides: "b" }, [
          titleBlock("Area Chart - Interactive", "Showing total visitors for the last 3 months"), selectBox("Last 3 months", 160)]),
        col({ w: "fill", p: [0, 24] }, [plot({
          kind: "area", w: WIDE_W - 48, h: 250, curve: "natural", categories: rows.map((r) => r[0]), stacked: true, yAxis: false,
          series: [{ label: "Mobile", values: rows.map((r) => r[2]), token: chart(1) }, { label: "Desktop", values: rows.map((r) => r[1]), token: chart(0) }],
        })]),
      ]);
    }),
    entry("Area Chart", "area_default", "One series as a smooth filled area, with no y-axis, like most charts on this page.",
      cart("Area Chart", "Showing total visitors for the last 6 months", months([desktop()], { kind: "area", curve: "natural", yAxis: false, legend: false }))),
    entry("Area Chart - Linear", "area_linear", "Curve::Linear joins the points with straight lines.",
      cart("Area Chart - Linear", "Showing total visitors for the last 6 months", months([desktop()], { kind: "area", curve: "linear", yAxis: false, legend: false }))),
    entry("Area Chart - Step", "area_step", "Curve::Step holds each value until halfway to the next, for values that change at a moment.",
      cart("Area Chart - Step", "Showing total visitors for the last 6 months", months([desktop()], { kind: "area", curve: "step", yAxis: false, legend: false }))),
    entry("Area Chart - Legend", "area_legend", "Two stacked series with a legend. Click a legend item to hide its series.",
      cart("Area Chart - Legend", "Showing total visitors for the last 6 months", months(stacked2, { kind: "area", curve: "natural", stacked: true, yAxis: false }))),
    entry("Area Chart - Stacked", "area_stacked", "stacked(true) puts mobile on top of desktop, so the top edge is the total.",
      cart("Area Chart - Stacked", "Showing total visitors for the last 6 months", months(stacked2, { kind: "area", curve: "natural", stacked: true, yAxis: false, legend: false }))),
    entry("Area Chart - Stacked Expanded", "area_stacked_expanded", "expanded(true) scales every month to 100%, so the chart shows each series' share.",
      cart("Area Chart - Stacked Expanded", "Showing each device's share of visitors for the last 6 months", months(
        [{ label: "Other", values: [45, 100, 150, 50, 100, 160], token: chart(2) }, ...stacked2], { kind: "area", curve: "natural", expanded: true, yAxis: false, legend: false }))),
    entry("Area Chart - Icons", "area_icons", "ChartSeries::icon shows an SVG in the legend instead of a color square.",
      cart("Area Chart - Icons", "Showing total visitors for the last 6 months", months(
        [mobile({ token: chart(1), icon: "TRENDING_UP" }), desktop({ token: chart(0), icon: "TRENDING_DOWN" })], { kind: "area", curve: "natural", stacked: true, yAxis: false }))),
    entry("Area Chart - Gradient", "area_gradient", "gradient(true) fades each fill toward the axis. Drawn as a flat 40% fill: gradient paints can't bind to variables.",
      cart("Area Chart - Gradient", "Showing total visitors for the last 6 months", months(stacked2, { kind: "area", curve: "natural", stacked: true, yAxis: false, legend: false }))),
    entry("Area Chart - Axes", "area_axes", "The y-axis is on by default. Turn it off with y_axis(false).",
      cart("Area Chart - Axes", "Showing total visitors for the last 6 months", months(stacked2, { kind: "area", curve: "natural", stacked: true, legend: false }))),

    // Bar
    entry("Bar Chart - Interactive", "bar_interactive", "Ninety days of visits. The header's two totals switch which device the bars show.", () => splitInteractive("Bar Chart - Interactive", "bar", 11)),
    entry("Bar Chart", "bar_default", "One series of bars with rounded tops and no y-axis.",
      cart("Bar Chart", "January - June 2024", months([desktop()], { kind: "bar", yAxis: false, legend: false }))),
    entry("Bar Chart - Horizontal", "bar_horizontal", "horizontal(true) lays bars on their side, with months down the left.",
      cart("Bar Chart - Horizontal", "January - June 2024", months([desktop()], { kind: "bar", horizontal: true, xAxis: false, legend: false, barR: 5 }))),
    entry("Bar Chart - Multiple", "bar_multiple", "Two series side by side in each month.",
      cart("Bar Chart - Multiple", "January - June 2024", months([desktop(), mobile()], { kind: "bar", yAxis: false, legend: false }))),
    entry("Bar Chart - Stacked + Legend", "bar_stacked", "stacked(true) puts mobile on top of desktop. Only the top of each stack is rounded.",
      cart("Bar Chart - Stacked + Legend", "January - June 2024", months([desktop(), mobile()], { kind: "bar", stacked: true, yAxis: false }))),
    entry("Bar Chart - Label", "bar_label", "labels(true) writes each value above its bar.",
      cart("Bar Chart - Label", "January - June 2024", months([desktop()], { kind: "bar", labels: true, yAxis: false, legend: false, marginTop: 20 }))),
    entry("Bar Chart - Custom Label", "bar_custom_label", "inside_labels(true) writes each month inside its bar, with the value at the end.",
      cart("Bar Chart - Custom Label", "January - June 2024", months([desktop()], { kind: "bar", horizontal: true, insideLabels: true, labels: true, xAxis: false, legend: false }))),
    entry("Bar Chart - Mixed", "bar_mixed", "ChartSeries::colors gives each bar its own color, one per browser.",
      cart("Bar Chart - Mixed", "January - June 2024", { kind: "bar", categories: BROWSERS, series: [{ label: "Visitors", values: VISITORS, colors: PALETTE }], horizontal: true, xAxis: false, legend: false })),
    entry("Bar Chart - Active", "bar_active", "active(2) outlines one bar, here Firefox, with a dashed border.",
      cart("Bar Chart - Active", "January - June 2024", { kind: "bar", categories: BROWSERS, series: [{ label: "Visitors", values: VISITORS, colors: PALETTE }], active: 2, yAxis: false, legend: false })),
    entry("Bar Chart - Negative", "bar_negative", "Bars below zero grow downward. Each bar takes a color by its sign.", (() => {
      const v = [186, 205, -207, 173, -209, 214];
      return cart("Bar Chart - Negative", "January - June 2024", months([{ label: "Visitors", values: v, colors: v.map((x) => (x < 0 ? chart(1) : chart(0))) }], { kind: "bar", labels: true, yAxis: false, legend: false }));
    })()),

    // Line
    entry("Line Chart - Interactive", "line_interactive", "Ninety days of visits. The header's two totals switch which device the line shows.", () => splitInteractive("Line Chart - Interactive", "line", 23)),
    entry("Line Chart", "line_default", "One smooth line with no y-axis.",
      cart("Line Chart", "January - June 2024", months([desktop()], { kind: "line", curve: "natural", yAxis: false, legend: false }))),
    entry("Line Chart - Linear", "line_linear", "Curve::Linear joins the points with straight lines.",
      cart("Line Chart - Linear", "January - June 2024", months([desktop()], { kind: "line", curve: "linear", yAxis: false, legend: false }))),
    entry("Line Chart - Step", "line_step", "Curve::Step holds each value until halfway to the next.",
      cart("Line Chart - Step", "January - June 2024", months([desktop()], { kind: "line", curve: "step", yAxis: false, legend: false }))),
    entry("Line Chart - Multiple", "line_multiple", "Two series on one plot.",
      cart("Line Chart - Multiple", "January - June 2024", months([desktop(), mobile()], { kind: "line", yAxis: false, legend: false }))),
    entry("Line Chart - Dots", "line_dots", "dots(true) marks every point.",
      cart("Line Chart - Dots", "January - June 2024", months([desktop()], { kind: "line", curve: "natural", dots: true, yAxis: false, legend: false }))),
    entry("Line Chart - Dots Colors", "line_dots_colors", "ChartSeries::colors gives each dot its own color while the line keeps the series color.",
      cart("Line Chart - Dots Colors", "January - June 2024", { kind: "line", curve: "natural", categories: BROWSERS, series: [{ label: "Visitors", values: VISITORS, token: chart(1), colors: PALETTE }],
        dots: true, dotSize: 11, marginTop: 24, inset: 24, xAxis: false, yAxis: false, legend: false })),
    entry("Line Chart - Dots Custom", "line_dots_custom", "dot_icon draws a git-commit icon at every point.",
      cart("Line Chart - Dots Custom", "January - June 2024", months([desktop()], { kind: "line", curve: "natural", dots: true, yAxis: false, legend: false }))),
    entry("Line Chart - Label", "line_label", "labels(true) writes each value above its point.",
      cart("Line Chart - Label", "January - June 2024", months([desktop()], { kind: "line", curve: "natural", labels: true, dots: true, yAxis: false, legend: false, h: 240 }))),
    entry("Line Chart - Custom Label", "line_custom_label", "category_labels(true) writes each point's category, here a browser, instead of its value.",
      cart("Line Chart - Custom Label", "January - June 2024", { kind: "line", curve: "natural", categories: BROWSERS, series: [{ label: "Visitors", values: VISITORS, colors: PALETTE }],
        dots: true, labels: true, categoryLabels: true, xAxis: false, yAxis: false, legend: false, marginTop: 20 })),

    // Pie
    entry("Pie Chart - Interactive", "pie_interactive", "Pick a month to pull its slice out and show its visitors in the middle.", () => {
      const data = [["January", 186], ["February", 305], ["March", 237], ["April", 173], ["May", 209]];
      return col({ name: "Card", w: CARD_W, gap: 24, p: [24, 0], fill: "card", stroke: "border", r: "radius-card" }, [
        row({ name: "Header", w: "fill", p: [0, 24], gap: 16, align: "start", justify: "between" }, [titleBlock("Pie Chart - Interactive", "January - May 2024"), selectBox("January", 140)]),
        row({ w: "fill", justify: "center" }, [pie({ slices: data, size: 260, inner: 0.62, caption: "Visitors", active: 0, legend: false })]),
      ]);
    }),
    entry("Pie Chart", "pie_default", "A pie of visitors by browser. Hover a slice to pull it out.", pieCard("Pie Chart", {})),
    entry("Pie Chart - Separator None", "pie_separator_none", "separator(false) closes the gaps between slices.", pieCard("Pie Chart - Separator None", {})),
    entry("Pie Chart - Label", "pie_label", "labels(true) writes each value just outside its slice.", pieCard("Pie Chart - Label", { labels: true })),
    entry("Pie Chart - Label List", "pie_label_list", "inside_labels(true) writes each browser inside its slice.", pieCard("Pie Chart - Label List", { insideLabels: true })),
    entry("Pie Chart - Custom Label", "pie_label_custom", "Each slice is labelled with its value just outside the pie.", pieCard("Pie Chart - Custom Label", { labels: true })),
    entry("Pie Chart - Legend", "pie_legend", "A legend under the pie names each slice.", pieCard("Pie Chart - Legend", { legend: true })),
    entry("Pie Chart - Donut", "pie_donut", "inner_radius cuts a hole in the middle. The total shows there.", pieCard("Pie Chart - Donut", { inner: 0.6 })),
    entry("Pie Chart - Donut Active", "pie_donut_active", "active(0) pulls one slice out and shows it in the middle.", pieCard("Pie Chart - Donut Active", { inner: 0.6, active: 0 })),
    entry("Pie Chart - Donut with Text", "pie_donut_text", "caption names the total in the middle of the donut.", pieCard("Pie Chart - Donut with Text", { inner: 0.62, caption: "Visitors" })),
    entry("Pie Chart - Stacked", "pie_stacked", "ring adds a second breakdown around the pie, here mobile around desktop.", pieCard("Pie Chart - Stacked", {
      rings: [[["Chrome", 186], ["Safari", 152], ["Firefox", 130], ["Edge", 120], ["Other", 70]]] }, "Desktop inside, mobile around it")),

    // Radar
    entry("Radar Chart", "radar_default", "One series around six spokes, filled.", radarCard("Radar Chart", { series: [{ label: "Desktop", values: [186, 305, 237, 273, 209, 214] }] })),
    entry("Radar Chart - Dots", "radar_dots", "dots(true) marks each value on its spoke.", radarCard("Radar Chart - Dots", { series: [{ label: "Desktop", values: [186, 305, 237, 273, 209, 214] }], dots: true })),
    entry("Radar Chart - Lines Only", "radar_lines_only", "fill(false) draws only each series' outline, and spokes(false) leaves only the rings.", radarCard("Radar Chart - Lines Only", {
      series: [{ label: "Desktop", values: [186, 185, 207, 173, 160, 174] }, { label: "Mobile", values: [160, 170, 180, 160, 190, 204] }], fill: false, spokes: false })),
    entry("Radar Chart - Custom Label", "radar_custom_label", "labels(true) writes the values next to each month.", radarCard("Radar Chart - Custom Label", { series: [desktop(), mobile()], labels: true })),
    entry("Radar Chart - Grid None", "radar_grid_none", "RadarGrid::None leaves only the data.", radarCard("Radar Chart - Grid None", { series: [{ label: "Desktop", values: [186, 305, 237, 273, 209, 214] }], grid: "none", dots: true })),
    entry("Radar Chart - Grid Circle", "radar_grid_circle", "RadarGrid::Circle draws round rings instead of polygons.", radarCard("Radar Chart - Grid Circle", { series: [{ label: "Desktop", values: [186, 305, 237, 273, 209, 214] }], grid: "circle", dots: true })),
    entry("Radar Chart - Grid Circle - No lines", "radar_grid_circle_no_lines", "Round rings without spokes.", radarCard("Radar Chart - Grid Circle - No lines", { series: [desktop()], grid: "circle", spokes: false, dots: true })),
    entry("Radar Chart - Grid Circle Filled", "radar_grid_circle_filled", "grid_fill(true) tints each round ring with the series colour at 20%.", radarCard("Radar Chart - Grid Circle Filled", {
      series: [{ label: "Desktop", values: [186, 285, 237, 203, 209, 264] }], grid: "circle", gridFill: true })),
    entry("Radar Chart - Grid Filled", "radar_grid_filled", "grid_fill(true) tints each polygon ring with the series colour at 20%.", radarCard("Radar Chart - Grid Filled", {
      series: [{ label: "Desktop", values: [186, 285, 237, 203, 209, 264] }], gridFill: true })),
    entry("Radar Chart - Grid Custom", "radar_grid_custom", "grid_radii sets custom ring radii.", radarCard("Radar Chart - Grid Custom", { series: [desktop()] })),
    entry("Radar Chart - Multiple", "radar_multiple", "Two series on the same spokes.", radarCard("Radar Chart - Multiple", { series: [desktop(), mobile()] })),
    entry("Radar Chart - Legend", "radar_legend", "Two series with a legend underneath.", radarCard("Radar Chart - Legend", { series: [desktop(), mobile()], legend: true })),

    // Radial
    entry("Radar Chart - Icons", "radar_icons", "The legend shows an icon beside each series.", radarCard("Radar Chart - Icons", { series: [desktop(), mobile()], legend: true })),
    entry("Radar Chart - Radius Axis", "radar_radius", "radius_axis(true) writes the scale along one spoke.", radarCard("Radar Chart - Radius Axis", { series: [desktop(), mobile()] })),
    entry("Radial Chart", "radial_default", "One ring per browser. The longest ring is the full circle.", radialCard("Radial Chart", { track: true })),
    entry("Radial Chart - Label", "radial_label", "labels(true) names each ring at its start.", radialCard("Radial Chart - Label", { start: -90, end: 380, inner: 0.1, track: true, labels: true })),
    entry("Radial Chart - Grid", "radial_grid", "track(true) shows each ring's full length behind its bar.", radialCard("Radial Chart - Grid", { track: true })),
    entry("Radial Chart - Text", "radial_text", "A single bar on a 250 degree arc, with its value in the middle.", radialCard("Radial Chart - Text", {
      bars: [["Safari", 200]], start: 0, end: 250, inner: 0.75, max: 200, track: true, center: ["200", "Visitors"] })),
    entry("Radial Chart - Shape", "radial_shape", "max sets what a full circle stands for, so one bar can show progress.", radialCard("Radial Chart - Shape", {
      bars: [["Safari", 1260]], start: 0, end: 100, inner: 0.75, track: true, center: ["1,260", "Visitors"] })),
    entry("Radial Chart - Stacked", "radial_stacked", "stacked(true) puts the bars end to end on one half circle.", radialCard("Radial Chart - Stacked", {
      bars: [["Desktop", 1260], ["Mobile", 570]], start: 0, end: 180, inner: 0.7, stacked: true, center: ["1,830", "Visitors"] })),

    // Tooltip: each opens on Tuesday, as open_tooltip(1) does.
    entry("Tooltip - Default", "tooltip_default", "The tooltip with its defaults: the category as a title and a dot per series.", activity("Tooltip - Default", "Default tooltip on a stacked bar chart.")),
    entry("Tooltip - Line Indicator", "tooltip_line_indicator", "indicator(Indicator::Line) marks each series with a bar.", activity("Tooltip - Line Indicator", "Tooltip with a line indicator.", { chart: { indicator: "line" } })),
    entry("Tooltip - No Indicator", "tooltip_no_indicator", "indicator(Indicator::None) leaves the color marks out.", activity("Tooltip - No Indicator", "Tooltip with no indicator.", { chart: { indicator: "none" } })),
    entry("Tooltip - Custom label", "tooltip_custom_label", "Series labels are what the tooltip prints, so name them for the reader.", activity("Tooltip - Custom label", "Tooltip with custom series labels.", {
      names: ["Running (kcal)", "Swimming (kcal)"], chart: { indicator: "line" } })),
    entry("Tooltip - Label Formatter", "tooltip_label_formatter", "tooltip_title rewrites the title, here adding the month and year to the day.", activity("Tooltip - Label Formatter", "Tooltip with a formatted title.", {
      chart: { tooltipTitle: (d) => `${d}, July 2024` } })),
    entry("Tooltip - No Label", "tooltip_no_label", "tooltip_label(false) drops the title.", activity("Tooltip - No Label", "Tooltip without a title.", { chart: { tooltipLabel: false } })),
    entry("Tooltip - Formatter", "tooltip_formatter", "format sets how values read, here with a unit.", activity("Tooltip - Formatter", "Tooltip with formatted values.", { chart: { format: kcal } })),
    entry("Tooltip - Icons", "tooltip_icons", "A series with an icon shows it in the tooltip instead of a color mark.", activity("Tooltip - Icons", "Tooltip with series icons.", { icons: ["FOOTPRINTS", "WAVES"] })),
    entry("Tooltip - Advanced", "tooltip_advanced", "tooltip_total(true) adds a row with the sum of every series.", activity("Tooltip - Advanced", "Tooltip with a total row.", { chart: { format: kcal, total: true } })),

    // Markets
    entry("Order Book", "orderbook_default", "A trading ladder with cumulative depth bars and a spread row. Hover a level to see the depth out to it.",
      () => orderBook(sampleBook(245.85, 90210, 9, null, 820), "SOL", false)),
    entry("Order Book - Live", "orderbook_live", "Sizes update every 1.4 seconds and the levels that changed flash. Drawn before its first update.",
      () => orderBook(sampleBook(245.85, 90210, 9, null, 820), "SOL", true)),
    entry("Order Book - Ethereum", "orderbook_ethereum", "An ETH book with a 40-cent tick.",
      () => orderBook(sampleBook(3842.6, 55318, 9, 0.4, 140), "ETH", false)),
    entry("Portfolio Chart", "portfolio_interactive", "Account value against cost basis, with the drawdown from the running peak shaded underneath. Pick a range, or hover to read out any day.",
      () => portfolio({ w: WIDE_W - 48, h: 340, range: "1Y", drawdown: true })),
    entry("Portfolio Chart - Flat", "portfolio_flat", "Value against basis alone, without the drawdown strip, over six months.",
      () => portfolio({ w: CARD_W - 48, h: 300, range: "6M", drawdown: false })),
  ];
})();
