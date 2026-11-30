/* A hue family per top-level region: the colour rule proposed by the review of 2026-12
   (docs/research/review-2026-12/REPORT.md § 10, item 5; docs/spec/egmap.md § 11). Preview code, not product code.
   Each top-level region gets its own hue, evenly spaced on the OKLCH circle; regions that touch get hues far apart.
   A deeper region keeps its top region's hue, shifted a little per sibling, and moves towards the canvas with depth,
   with less chroma. Every colour keeps 3 : 1 against the canvas. Only regions.parent is needed: no format change. */
(function () {
  'use strict';
  const toLin = c => c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  const toS = c => c <= 0.0031308 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055;
  function oklchLin(L, C, hDeg) {
    const h = hDeg * Math.PI / 180, a = C * Math.cos(h), b = C * Math.sin(h);
    const l = Math.pow(L + 0.3963377774 * a + 0.2158037573 * b, 3), m = Math.pow(L - 0.1055613458 * a - 0.0638541728 * b, 3), s = Math.pow(L - 0.0894841775 * a - 1.2914855480 * b, 3);
    return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s];
  }
  function oklchHex(L, C, h) {                       // the largest chroma up to C that is inside sRGB
    let c = C, v = oklchLin(L, c, h);
    while (c > 0.002 && v.some(x => x < -1e-4 || x > 1 + 1e-4)) { c *= 0.94; v = oklchLin(L, c, h); }
    return '#' + v.map(x => Math.round(toS(Math.min(1, Math.max(0, x))) * 255).toString(16).padStart(2, '0')).join('');
  }
  const lum = hex => { const v = [1, 3, 5].map(i => toLin(parseInt(hex.slice(i, i + 2), 16) / 255)); return 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]; };
  const contrast = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };

  const MACHADO = [[[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]]];
  function oklab(v) {
    const l = Math.cbrt(0.4122214708 * v[0] + 0.5363325363 * v[1] + 0.0514459929 * v[2]), m = Math.cbrt(0.2119034982 * v[0] + 0.6806995451 * v[1] + 0.1073969566 * v[2]), s = Math.cbrt(0.0883024619 * v[0] + 0.2817188376 * v[1] + 0.6299787005 * v[2]);
    return [0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s, 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s];
  }
  const linOf = hex => [1, 3, 5].map(i => toLin(parseInt(hex.slice(i, i + 2), 16) / 255));
  /* the smallest OKLab distance (× 100) of two colours with normal vision, protanopia and deuteranopia (Machado 2009, severity 1) */
  function sep(h1, h2) {
    const a = linOf(h1), b = linOf(h2), d = (x, y) => { const p = oklab(x), q = oklab(y); return 100 * Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]); };
    const sim = (v, M) => M.map(r => Math.min(1, Math.max(0, r[0] * v[0] + r[1] * v[1] + r[2] * v[2])));
    return Math.min(d(a, b), d(sim(a, MACHADO[0]), sim(b, MACHADO[0])), d(sim(a, MACHADO[1]), sim(b, MACHADO[1])));
  }
  const BASE = { dark: [0.80, 0.12, -0.05], light: [0.50, 0.13, 0.05] };   // lightness at the top, chroma, lightness step per level
  const dL = s => [0.07, 0, -0.07][s % 3];                              // neighbouring hues also differ in lightness
  const topHex = (theme, s, k) => oklchHex(BASE[theme][0] + dL(s) * (theme === 'dark' ? 1 : -1), BASE[theme][1], 28 + s * 360 / k);

  /* tops: the top-level regions; adj[i]: indices of the tops that touch top i. Each top gets one of k evenly spaced
     hues, each with one of three lightness steps. The assignment keeps touching regions as far apart as it can, also
     for colour-blind readers: largest first to the free hue furthest from its neighbours, then swaps of two regions
     while the closest touching pair gets further apart. Sets top.famSlot, top.famHue, top.famSpan. */
  function assignHues(tops, adj) {
    const k = tops.length, D = [];
    for (let s = 0; s < k; s++) { D.push([]); for (let r = 0; r < k; r++) D[s].push(s === r ? 0 : Math.min(sep(topHex('dark', s, k), topHex('dark', r, k)), sep(topHex('light', s, k), topHex('light', r, k)))); }
    const edges = []; adj.forEach((a, i) => a.forEach(j => { if (j > i) edges.push([i, j]); }));
    const slot = new Array(k).fill(-1), free = new Set(tops.map((t, i) => i));
    for (const i of tops.map((t, i) => i).sort((a, b) => tops[b].n - tops[a].n)) {
      let best = -1, bs = -1;
      for (const s of free) { let near = 1e9; for (const j of adj[i]) if (slot[j] >= 0) near = Math.min(near, D[s][slot[j]]); if (near > bs) { best = s; bs = near; } }
      slot[i] = best; free.delete(best);
    }
    const score = () => edges.map(([i, j]) => D[slot[i]][slot[j]]).sort((x, y) => x - y);
    const better = (x, y) => { for (let q = 0; q < x.length; q++) if (Math.abs(x[q] - y[q]) > 1e-9) return x[q] > y[q]; return false; };
    for (let cur = score(), moved = true; moved;) {
      moved = false;
      for (let a = 0; a < k; a++) for (let b = a + 1; b < k; b++) {
        [slot[a], slot[b]] = [slot[b], slot[a]]; const sc = score();
        if (better(sc, cur)) { cur = sc; moved = true; } else [slot[a], slot[b]] = [slot[b], slot[a]];
      }
    }
    tops.forEach((t, i) => { t.famSlot = slot[i]; t.famHue = 28 + slot[i] * 360 / k; t.famSpan = 0.55 * 360 / k; });
    return slot;
  }

  /* n: a region (depth >= 1) whose top has famHue; bg: the canvas colour. */
  function colour(n, bg) {
    const theme = lum(bg) < 0.2 ? 'dark' : 'light', B = BASE[theme], t = n.top;
    let h = t.famHue, span = t.famSpan;
    const chain = []; for (let m = n; m && m !== t; m = m.parent) chain.push(m);
    for (let q = chain.length - 1; q >= 0; q--) { const m = chain[q], sib = m.parent.kids ? m.parent.kids.length : 1; h += ((m.idx + 0.5) / sib - 0.5) * span; span /= Math.max(2, sib); }
    const d = n.depth - 1;
    let L = B[0] + dL(t.famSlot) * (theme === 'dark' ? 1 : -1) + B[2] * d;
    const C = B[1] * Math.pow(0.84, d);
    let hex = oklchHex(L, C, h);
    for (let i = 0; i < 40 && contrast(hex, bg) < 3; i++) { L += theme === 'dark' ? 0.01 : -0.01; hex = oklchHex(L, C, h); }
    return hex;
  }

  window.RegionFamily = { assignHues, colour, contrast };
})();
