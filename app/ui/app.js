// Tallyho — "Meter". Plain JS, no framework, no chart library.
window.addEventListener("error", e => {
  if (/ResizeObserver loop/.test(e.message)) return; // benign browser notice
  const s = document.getElementById("status"); if (s) s.textContent = "error: " + e.message;
});

const T = window.__TAURI__;
const invoke = T ? T.core.invoke : async () => { throw new Error("open inside the Tallyho app"); };
const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];
const esc = s => String(s ?? "").replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));

const state = {
  page: "overview", range: "30d", bucket: "day", group: "provider", device: "", provider: "",
  odoShort: !!localStorage.getItem("odoShort"), data: null, snap: null, cfg: null,
  sess: { q: "", tool: "", sort: "recent", rows: [], sel: null },
  sort: {},
};

// ------------------------------------------------------------------ identity + formatting
const TOOLS = ["codex", "claude", "opencode", "copilot", "gemini"]; // validated adjacent order
const NAMES = { claude: "Claude", codex: "Codex", copilot: "Copilot", opencode: "opencode", gemini: "Gemini" };
const toolVar = p => TOOLS.includes(p) ? `var(--c-${p})` : "var(--c-other)";
const SLOT_VARS = TOOLS.map(t => `var(--c-${t})`);
const sq = color => `<i class="sq" style="background:${color}"></i>`;
const acctName = (p, a) => `${esc(NAMES[p] || p)}${a && a !== p ? ` <span class="who">${esc(a)}</span>` : ""}`;

function fmtTok(n) {
  n = n || 0;
  if (n >= 1e9) return (n / 1e9).toFixed(2) + "B";
  if (n >= 1e6) return (n / 1e6).toFixed(1) + "M";
  if (n >= 1e3) return (n / 1e3).toFixed(n >= 1e5 ? 0 : 1) + "K";
  return String(Math.round(n));
}
// Every amount is a .money span: clicking any of them blurs them all (handy when sharing your screen).
const fmtUsd = n => `<span class="money" title="Click to hide or show amounts">$${(n || 0).toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}</span>`;
document.body.classList.toggle("hide-money", !!localStorage.getItem("hideMoney"));
document.addEventListener("click", e => {
  if (!e.target.closest(".money")) return;
  const on = document.body.classList.toggle("hide-money");
  localStorage.setItem("hideMoney", on ? "1" : "");
});
const fmtInt = n => (n || 0).toLocaleString("en-US");
function fmtDur(ms) {
  const s = Math.max(0, Math.round(ms / 1000)), d = Math.floor(s / 86400), h = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60);
  return d ? `${d}d ${h}h` : h ? `${h}h ${String(m).padStart(2, "0")}m` : m ? `${m}m` : `${s}s`;
}
const fmtWhen = ms => new Date(ms).toLocaleString(undefined, { weekday: "short", hour: "2-digit", minute: "2-digit" });
const fmtDay = ms => new Date(ms).toLocaleString(undefined, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
const fmtTime = ms => new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
function ago(ms) {
  const d = Date.now() - ms;
  if (d < 60e3) return "just now";
  if (d < 3600e3) return Math.floor(d / 60e3) + "m ago";
  if (d < 86400e3) return Math.floor(d / 3600e3) + "h ago";
  return Math.floor(d / 86400e3) + "d ago";
}
function dayLabel(ms) {
  const d = new Date(ms); d.setHours(0, 0, 0, 0);
  const t = new Date(); t.setHours(0, 0, 0, 0);
  const diff = Math.round((d - t) / 864e5);
  if (diff === 0) return "Today";
  if (diff === -1) return "Yesterday";
  if (diff === 1) return "Tomorrow";
  return d.toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "short" });
}
// Prompts often start with markdown; show them as plain titles.
const cleanTitle = t => t ? t.replace(/^[#>*\-\s]+/, "").replace(/\*\*|__|`/g, "").trim() || null : null;
const deviceName = id => state.data?.devices?.find(d => d.id === id)?.name || id;

// ------------------------------------------------------------------ pixel icons (1 char = 1 px)
const ICONS = {
  overview: ["#####.#####", "#...#.#...#", "#...#.#...#", "#####.#####", "...........", "#####.#####", "#...#.#...#", "#...#.#...#", "#####.#####", "...........", "..........."],
  resets: ["...#####...", "..#.....#..", ".#...#...#.", "#....#....#", "#....#....#", "#....###..#", "#.........#", ".#.......#.", "..#.....#..", "...#####...", "..........."],
  sessions: ["##.########", "...........", "##.######..", "...........", "##.########", "...........", "##.#####...", "...........", "##.#######.", "...........", "..........."],
  projects: ["####.......", "#...#......", "#....######", "#.........#", "#.........#", "#.........#", "#.........#", "#.........#", "###########", "...........", "..........."],
  models: [".#.#.#.#.#.", "###########", "#.........#", "#.#######.#", "#.#.....#.#", "#.#.....#.#", "#.#######.#", "#.........#", "###########", ".#.#.#.#.#.", "..........."],
  activity: ["..........#", "......#...#", "......#...#", "..#...#.#.#", "..#.#.#.#.#", "#.#.#.#.#.#", "#.#.#.#.#.#", "#.#.#.#.#.#", "###########", "...........", "..........."],
  providers: ["....###....", "...#####...", "...#####...", "...#####...", "....###....", "...........", "..#######..", ".#########.", "###########", "###########", "..........."],
  settings: ["....###....", ".##.###.##.", ".#########.", "..##...##..", "###.....###", "###.....###", "###.....###", "..##...##..", ".#########.", ".##.###.##.", "....###...."],
  about: ["...#####...", "..#.....#..", ".#...#...#.", "#.........#", "#....#....#", "#....#....#", "#....#....#", ".#...#...#.", "..#.....#..", "...#####...", "..........."],
  refresh: ["....###....", "..##...##.#", ".#.......##", ".#......###", "#..........", "#..........", "#.........#", ".#.......#.", ".#.......#.", "..##...##..", "....###...."],
  search: ["..####.....", ".#....#....", "#......#...", "#......#...", "#......#...", "#......#...", ".#....#....", "..####.#...", ".......#...", "........#..", ".........#."],
};
function pix(rows, scale = 1) {
  const w = rows[0].length, h = rows.length;
  let d = "";
  rows.forEach((r, y) => [...r].forEach((c, x) => { if (c === "#") d += `M${x} ${y}h1v1h-1z`; }));
  return `<span class="ico"><svg width="${w * scale}" height="${h * scale}" viewBox="0 0 ${w} ${h}" aria-hidden="true"><path d="${d}"/></svg></span>`;
}
// The logo: a six-column pixel meter.
function logo(cell = 2, gap = 1) {
  const hts = [1, 2, 3, 2, 4, 5], n = 6, size = n * cell + (n - 1) * gap;
  let r = "";
  hts.forEach((h, c) => { for (let i = 0; i < h; i++) r += `<rect x="${c * (cell + gap)}" y="${size - cell - i * (cell + gap)}" width="${cell}" height="${cell}"/>`; });
  return `<svg width="${size}" height="${size}" viewBox="0 0 ${size} ${size}" aria-hidden="true">${r}</svg>`;
}
$("#brand-mark").innerHTML = logo(3, 1);
$("#refresh").innerHTML = pix(ICONS.refresh);
$("#search-icon").innerHTML = pix(ICONS.search);
$$("#nav button").forEach(b => { b.innerHTML = pix(ICONS[b.dataset.page]) + `<span>${b.textContent}</span>`; });

// ------------------------------------------------------------------ period
function rangeStart(r) {
  const d = new Date(); d.setHours(0, 0, 0, 0);
  if (r === "today") return d.getTime();
  if (r === "7d") return d.getTime() - 6 * 864e5;
  if (r === "30d") return d.getTime() - 29 * 864e5;
  if (r === "month") { d.setDate(1); return d.getTime(); }
  if (r === "year") { d.setMonth(0, 1); return d.getTime(); }
  return null;
}
const RANGE_TEXT = { today: "today", "7d": "in the last 7 days", "30d": "in the last 30 days", month: "this month", year: "this year", all: "all time" };
const DEFAULT_BUCKET = { today: "hour", "7d": "day", "30d": "day", month: "day", year: "week", all: "month" };
const filter = () => ({ device: state.device || null, provider: state.provider || null, account: null, project: null, from: rangeStart(state.range), to: null });

// ------------------------------------------------------------------ pages
const PAGES = {
  overview: { title: "Overview", filters: true },
  resets: { title: "Resets", filters: false },
  sessions: { title: "Sessions", filters: true },
  projects: { title: "Projects", filters: true },
  models: { title: "Models", filters: true },
  activity: { title: "Activity", filters: true },
  providers: { title: "Accounts", filters: false },
  settings: { title: "Settings", filters: false },
  about: { title: "About", filters: false },
};
function showPage(p) {
  state.page = p;
  $$("#nav button").forEach(b => b.classList.toggle("on", b.dataset.page === p));
  $$(".page").forEach(s => s.hidden = s.dataset.page !== p);
  $("#page-title").textContent = PAGES[p].title;
  $("#filters").style.visibility = PAGES[p].filters ? "visible" : "hidden";
  $("#main").scrollTop = 0;
  render();
}
$("#nav").addEventListener("click", ev => { const b = ev.target.closest("button[data-page]"); if (b) showPage(b.dataset.page); });
document.addEventListener("click", ev => { const g = ev.target.closest("[data-goto]"); if (g) showPage(g.dataset.goto); });

// ------------------------------------------------------------------ data
let loading = false;
async function load() {
  if (loading) return;
  loading = true;
  $("#status").textContent = "reading…";
  try {
    const [data, snap] = await Promise.all([
      invoke("dashboard", { filter: filter(), bucket: state.bucket, group: state.group }),
      invoke("snapshot"),
    ]);
    state.data = data; state.snap = snap;
    fillDevices(data.devices);
    await render();
    $("#status").textContent = "updated " + fmtTime(Date.now());
  } catch (e) {
    $("#status").textContent = "error: " + e;
  } finally { loading = false; }
}
async function render() {
  if (!state.data && !["providers", "settings", "about"].includes(state.page)) return;
  renderSideFoot();
  switch (state.page) {
    case "overview":
      renderReadout(state.data.totals); renderChart(state.data.series);
      renderResets($('.page[data-page="overview"] .resets-host'), state.snap, true);
      renderCalendar($('.page[data-page="overview"] .calendar'), state.data.heat_days); break;
    case "resets": renderResetsPage(); break;
    case "sessions": await loadSessions(); break;
    case "projects": drawGroupTable("#projects-table", state.data.projects, "projects"); break;
    case "models": drawGroupTable("#models-table", state.data.models, "models"); break;
    case "activity": renderActivity(); break;
    case "providers": await renderProviders(); break;
    case "settings": await renderSettings(); break;
    case "about": await renderAbout(); break;
  }
}
function fillDevices(devs) {
  const sel = $("#device"), cur = sel.value;
  sel.innerHTML = `<option value="">All devices</option>` + devs.map(d => `<option value="${esc(d.id)}">${esc(d.name)}</option>`).join("");
  sel.value = cur;
}
function renderSideFoot() {
  const s = state.snap; if (!s) return;
  const now = Date.now();
  const next = s.limits.filter(l => l.label !== "status" && l.used_percent > 0 && l.resets_at > now).sort((a, b) => a.resets_at - b.resets_at)[0];
  $("#side-foot").innerHTML = next
    ? `<span class="k">Next reset</span><span class="v">${fmtDur(next.resets_at - now)}</span><span>${sq(toolVar(next.provider))} ${acctName(next.provider, next.account)} · ${esc(next.label)}</span>`
    : `<span class="k">Today</span><span class="v">${fmtTok(s.today.tokens)}</span><span>${esc(s.device)}</span>`;
}

// ------------------------------------------------------------------ overview: readout
function renderReadout(t) {
  $("#odo").dataset.full = t.tokens;
  drawOdo();
  const since = state.range === "all" && state.data.first_event ? ` since ${new Date(state.data.first_event).toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" })}` : "";
  $("#odo-label").textContent = `tokens ${RANGE_TEXT[state.range]}${since}`;
  const inputSide = t.input + t.cache_read + t.cache_write;
  $("#figs").innerHTML = [
    ["API-rate value", fmtUsd(t.cost)],
    ["Output", fmtTok(t.output)],
    ["From cache", inputSide ? Math.round(t.cache_read / inputSide * 100) + "%" : "–"],
    ["Model calls", fmtInt(t.messages)],
    ["Sessions", fmtInt(t.sessions)],
  ].map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("");
}
function drawOdo() {
  const odo = $("#odo"), n = +odo.dataset.full || 0;
  odo.innerHTML = state.odoShort ? fmtTok(n) : fmtInt(n).split(",").map((g, i) => i === 0 ? g : `<span class="g">,</span>${g}`).join("");
  odo.title = state.odoShort ? fmtInt(n) + " tokens · click for the full number" : "Click for the short form";
}
function toggleOdo() { state.odoShort = !state.odoShort; localStorage.setItem("odoShort", state.odoShort ? "1" : ""); drawOdo(); }
$("#odo").addEventListener("click", toggleOdo);
$("#odo").addEventListener("keydown", e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggleOdo(); } });

// ------------------------------------------------------------------ overview: usage cells
function niceStep(v) {
  const p = Math.pow(10, Math.floor(Math.log10(Math.max(v, 1))));
  for (const m of [1, 2, 2.5, 5, 10]) if (m * p >= v) return m * p;
  return 10 * p;
}
function keyLabel(key) {
  if (state.group === "provider") return NAMES[key] || key;
  if (state.group === "account") { const [p, a] = key.split(":"); return `${NAMES[p] || p} ${a}`; }
  if (state.group === "device") return deviceName(key);
  return key;
}
function renderChart(series) {
  const el = $("#chart");
  if (!series.length) {
    el.innerHTML = `<div class="empty">No usage ${RANGE_TEXT[state.range]}.</div>`;
    $("#legend").innerHTML = ""; $("#chart-scale").textContent = ""; return;
  }
  const totals = {};
  series.forEach(p => totals[p.key] = (totals[p.key] || 0) + p.tokens);
  let keys = Object.keys(totals), colorOf;
  if (state.group === "provider") {
    const rank = k => TOOLS.includes(k) ? TOOLS.indexOf(k) : 99;
    keys.sort((a, b) => rank(a) - rank(b));
    colorOf = toolVar;
  } else {
    keys.sort((a, b) => totals[b] - totals[a]);
    const top = keys.slice(0, 5), map = Object.fromEntries(top.map((k, i) => [k, SLOT_VARS[i]]));
    if (keys.length > 5) {
      series = series.map(p => map[p.key] ? p : { ...p, key: "Other" });
      totals.Other = keys.slice(5).reduce((s, k) => s + totals[k], 0);
      top.push("Other");
    }
    keys = top;
    colorOf = k => map[k] || "var(--c-other)";
  }
  const buckets = [...new Set(series.map(p => p.bucket))].sort();
  const val = {}, cost = {};
  series.forEach(p => { const k = p.bucket + "|" + p.key; val[k] = (val[k] || 0) + p.tokens; cost[k] = (cost[k] || 0) + p.cost; });
  const colTotal = b => keys.reduce((s, k) => s + (val[b + "|" + k] || 0), 0);
  const max = Math.max(...buckets.map(colTotal), 1);

  const W = Math.floor(el.clientWidth), H = Math.floor(el.clientHeight);
  const L = 52, B = 20, TOP = 10, iw = W - L, ih = H - B;
  const unit = niceStep(max / Math.max(4, Math.floor(ih / 7)));
  const P = Math.max(7, Math.min(16, Math.floor((ih - TOP) / Math.ceil(max / unit)))), CS = P - 1;
  const bw = iw / buckets.length;
  const across = Math.max(1, Math.min(4, Math.floor((bw - 2) / P)));
  const cellW = bw < P ? Math.max(1, bw - 1) : CS;

  let svg = `<svg width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">`;
  const usedRows = Math.ceil(max / unit);
  for (const f of [0, 0.5, 1]) {
    const r = Math.round(usedRows * f), y = ih - r * P;
    svg += `<text class="axis" x="${L - 10}" y="${y + 4}" text-anchor="end">${fmtTok(r * unit)}</text>`;
  }
  const every = Math.ceil(buckets.length / Math.max(1, Math.floor(iw / 70)));
  buckets.forEach((b, i) => {
    const x0 = Math.round(L + i * bw + Math.max(0, (bw - (across * P - 1)) / 2));
    let g = `<g class="col" data-b="${esc(b)}"><rect class="hit" x="${L + i * bw}" y="0" width="${bw}" height="${ih}" style="fill:transparent"/>`;
    const present = keys.filter(k => val[b + "|" + k]);
    let cum = 0, prevRows = 0;
    present.forEach((k, ki) => {
      cum += val[b + "|" + k];
      let end = Math.round(cum / unit);
      if (ki === present.length - 1 && end === 0) end = 1;
      for (let r = prevRows; r < end; r++) {
        const y = ih - (r + 1) * P + 1;
        for (let c = 0; c < across; c++) g += `<rect x="${x0 + c * P}" y="${y}" width="${cellW}" height="${CS}" style="fill:${colorOf(k)}"/>`;
      }
      prevRows = Math.max(prevRows, end);
    });
    svg += g + "</g>";
    if (i % every === 0) svg += `<text class="axis" x="${L + i * bw + bw / 2}" y="${H - 4}" text-anchor="middle">${esc(shortBucket(b))}</text>`;
  });
  svg += `<line x1="${L}" x2="${W}" y1="${ih + 0.5}" y2="${ih + 0.5}" style="stroke:var(--rule)"/></svg>`;
  el.innerHTML = svg;
  $("#legend").innerHTML = keys.map(k => `<span>${sq(colorOf(k))}${esc(keyLabel(k))} <b>${fmtTok(totals[k])}</b></span>`).join("");
  $("#chart-scale").textContent = `1 row = ${fmtTok(unit)} tokens`;
  el.querySelectorAll(".col").forEach(g => {
    g.addEventListener("mousemove", ev => {
      const b = g.dataset.b;
      const rows = keys.filter(k => val[b + "|" + k]).reverse()
        .map(k => `<div class="r"><span>${sq(colorOf(k))}${esc(keyLabel(k))}</span><b>${fmtTok(val[b + "|" + k])}</b></div>`).join("");
      const c = keys.reduce((s, k) => s + (cost[b + "|" + k] || 0), 0);
      showTip(ev, `<div class="t">${esc(longBucket(b))}</div>${rows}<div class="r tot"><span>Total · ${fmtUsd(c)}</span><b>${fmtTok(colTotal(b))}</b></div>`);
    });
    g.addEventListener("mouseleave", hideTip);
  });
}
function shortBucket(b) {
  if (state.bucket === "hour") return b.slice(11, 16);
  if (state.bucket === "month") return new Date(b + "-01T00:00").toLocaleDateString(undefined, { month: "short" });
  return new Date(b + "T00:00").toLocaleDateString(undefined, { day: "numeric", month: "short" });
}
function longBucket(b) {
  if (state.bucket === "hour") return new Date(b.replace(" ", "T")).toLocaleString(undefined, { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
  if (state.bucket === "month") return new Date(b + "-01T00:00").toLocaleDateString(undefined, { month: "long", year: "numeric" });
  if (state.bucket === "week") return "Week of " + new Date(b + "T00:00").toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" });
  return new Date(b + "T00:00").toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "short" });
}

// ------------------------------------------------------------------ resets
const SOON_MS = 3600e3;
const TOOL_ORDER = ["claude", "codex", "gemini", "copilot", "opencode"];
const WIN_ORDER = { "5h": 0, daily: 1, weekly: 2, "weekly-opus": 3, "weekly-sonnet": 4, monthly: 5, premium: 6 };
function limitGroups(s) {
  const groups = new Map();
  for (const l of s.limits) {
    const k = l.provider + ":" + l.account;
    if (!groups.has(k)) groups.set(k, { provider: l.provider, account: l.account, rows: [], error: null, detail: null });
    const g = groups.get(k);
    if (l.label === "status") g.error = l.error;
    else { g.rows.push(l); g.detail ??= l.detail; }
  }
  const list = [...groups.values()].sort((a, b) =>
    (TOOL_ORDER.indexOf(a.provider) + 1 || 99) - (TOOL_ORDER.indexOf(b.provider) + 1 || 99) || a.account.localeCompare(b.account));
  list.forEach(g => g.rows.sort((a, b) => (WIN_ORDER[a.key] ?? 9) - (WIN_ORDER[b.key] ?? 9)));
  return list;
}
function renderResets(host, s, compact) {
  if (!host || !s) return;
  const now = Date.now();
  const live = l => l.resets_at && l.resets_at > now;
  const upcoming = s.limits.filter(l => l.label !== "status" && live(l) && l.used_percent > 0).sort((a, b) => a.resets_at - b.resets_at);
  const next = upcoming[0];
  const nextBox = next ? `<div class="next">
    <div class="next-k px">Next reset</div>
    <div class="next-v">${fmtDur(next.resets_at - now)}</div>
    <div class="next-who">${sq(toolVar(next.provider))} ${acctName(next.provider, next.account)} · ${esc(next.label)} · ${next.used_percent.toFixed(0)}% used · ${esc(fmtWhen(next.resets_at))}</div></div>` : "";
  const plan = g => (g.detail || "").replace(/ \(from logs\)$/, "");
  const groups = limitGroups(s);
  void compact;
  const items = groups.map(g => {
    const rows = g.rows.map(l => {
      const pct = Math.max(0, Math.min(100, l.used_percent));
      const filled = Math.round(pct / 4);
      const cells = Array.from({ length: 25 }, (_, i) => `<i${i < filled ? ` style="background:${toolVar(l.provider)}"` : ""}></i>`).join("");
      const soon = pct > 0 && live(l) && l.resets_at - now < SOON_MS;
      const tag = pct >= 100 ? `<span class="tag crit">full</span>` : pct >= 90 ? `<span class="tag warn">${pct.toFixed(0)}%</span>` : `${pct.toFixed(0)}%`;
      const foot = pct === 0 ? "unused · the window starts on first use"
        : live(l) ? `${soon ? `<span class="tag soon">soon</span> ` : ""}resets in <span class="count">${fmtDur(l.resets_at - now)}</span> · ${esc(fmtWhen(l.resets_at))}`
        : "reset time unknown";
      return `<div class="win${soon ? " is-soon" : ""}">
        <span class="win-name" title="${esc(l.label)}">${esc(l.label.replace(/ requests$/, ""))}</span>
        <div class="meter" role="meter" aria-label="${esc(l.label)} used" aria-valuenow="${pct}" aria-valuemin="0" aria-valuemax="100">${cells}</div>
        <span class="lim-pct">${tag}</span>
        <span class="win-foot">${foot}</span>
      </div>`;
    }).join("");
    const err = g.error ? `<div class="lim-err"><span class="px">${g.rows.length ? "Showing last known values." : "Couldn't load limits."}</span> ${esc(g.error)}</div>` : "";
    return `<li><div class="lim-top"><span class="lim-name">${sq(toolVar(g.provider))} ${acctName(g.provider, g.account)}</span><span class="note">${esc(plan(g))}</span></div>${rows}${err}</li>`;
  }).join("");
  host.innerHTML = nextBox + (groups.length ? `<ol class="limits">${items}</ol>`
    : `<p class="note">Limits appear after the first fetch (every 5 minutes, or press refresh).</p>`);
}
function renderResetsPage() {
  const s = state.snap; if (!s) return;
  renderResets($('.page[data-page="resets"] .resets-host'), s, false);
  const now = Date.now();
  const events = s.limits.filter(l => l.label !== "status" && l.resets_at > now && l.used_percent > 0)
    .map(l => ({ t: l.resets_at, html: `${sq(toolVar(l.provider))} ${acctName(l.provider, l.account)} · ${esc(l.label)} <span class="note">${l.used_percent.toFixed(0)}%</span>` }))
    .concat(s.renewals.map(r => ({ t: new Date(r.date + "T00:00").getTime(), html: `${sq(toolVar(r.provider))} ${esc(r.name)} renews` })))
    .sort((a, b) => a.t - b.t);
  let lastDay = "";
  $("#reset-timeline").innerHTML = events.length ? events.map(e => {
    const d = dayLabel(e.t), head = d !== lastDay ? `<li class="day">${esc(d)}</li>` : "";
    lastDay = d;
    return `${head}<li><span class="what">${e.html}</span><span class="when">${fmtTime(e.t)} · in ${fmtDur(e.t - now)}</span></li>`;
  }).join("") : `<li class="note">Nothing in use is waiting for a reset.</li>`;
  $("#renewals").innerHTML = s.renewals.length
    ? s.renewals.map(r => `<li><span class="what">${sq(toolVar(r.provider))} ${esc(r.name)}${r.price != null ? ` <span class="note">${esc(r.currency)} ${r.price}</span>` : ""}</span><span class="when">${r.days === 0 ? "today" : `in ${r.days}d`} · ${esc(new Date(r.date + "T00:00").toLocaleDateString(undefined, { day: "numeric", month: "short" }))}</span></li>`).join("")
    : `<li class="note">No subscriptions yet. Add them in Settings to see when they renew.</li>`;
  const n = state.cfg?.notifications;
  $("#notify-summary").textContent = !n ? "" : !n.enabled ? "Notifications are off." :
    `You get a notification when a limit reaches ${n.threshold}%, when it is full${n.resets ? ", and when a limit you used resets" : ""}.`;
}

// ------------------------------------------------------------------ grids (monochrome ink ramp)
const RAMP = ["var(--h0)", "var(--h1)", "var(--h2)", "var(--h3)", "var(--h4)"];
function quantiles(values) {
  const v = values.filter(x => x > 0).sort((a, b) => a - b);
  const q = [0.25, 0.5, 0.75].map(p => v[Math.floor(p * (v.length - 1))] || 0);
  return x => x <= 0 ? RAMP[0] : RAMP[1 + q.filter(t => x > t).length];
}
const heatKey = () => `<div class="heat-key">less<span></span>${RAMP.map(c => `<i style="background:${c}"></i>`).join("")}<span></span>more</div>`;
function renderCalendar(el, days) {
  if (!el) return;
  const map = Object.fromEntries(days.map(d => [d.date, d]));
  const color = quantiles(days.map(d => d.tokens));
  const end = new Date(); end.setHours(0, 0, 0, 0);
  const start = new Date(end); start.setDate(start.getDate() - 7 * 52 - ((end.getDay() + 6) % 7));
  const weeks = Math.ceil(((end - start) / 864e5 + 1) / 7);
  const L = 34, Tp = 18, P = Math.max(10, Math.min(30, Math.floor(((el.clientWidth || 800) - L) / weeks))), C = P - 2;
  const W = L + weeks * P, H = Tp + 7 * P;
  let svg = `<svg width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">`;
  [["Mon", 0], ["Wed", 2], ["Fri", 4]].forEach(([d, i]) => svg += `<text class="axis" x="0" y="${Tp + i * P + C - 1}">${d}</text>`);
  let lastMonth = -1, active = 0, streak = 0, best = 0;
  for (let d = new Date(start), i = 0; d <= end; d.setDate(d.getDate() + 1), i++) {
    const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    const w = Math.floor(i / 7), wd = (d.getDay() + 6) % 7, x = L + w * P, y = Tp + wd * P;
    if (wd === 0 && d.getMonth() !== lastMonth && d.getDate() <= 7 && w > 0) {
      lastMonth = d.getMonth();
      svg += `<text class="axis" x="${x}" y="10">${d.toLocaleDateString(undefined, { month: "short" })}</text>`;
    }
    const v = map[key];
    if (v?.tokens) { active++; streak++; best = Math.max(best, streak); } else if (d < end) streak = 0;
    svg += `<rect class="hc" x="${x}" y="${y}" width="${C}" height="${C}" style="fill:${color(v?.tokens || 0)}" data-k="${key}" data-t="${v?.tokens || 0}" data-m="${v?.messages || 0}"/>`;
  }
  el.innerHTML = svg + "</svg>" + heatKey();
  const note = el.closest(".block").querySelector(".heat-note");
  if (note) note.textContent = `${active} active days · streak ${streak} · best ${best}`;
  state.streak = { active, streak, best };
  el.querySelectorAll(".hc").forEach(r => {
    r.addEventListener("mousemove", ev => showTip(ev, `<div class="t">${new Date(r.dataset.k + "T00:00").toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short", year: "numeric" })}</div><div class="r"><span>Tokens</span><b>${fmtTok(+r.dataset.t)}</b></div><div class="r"><span>Model calls</span><b>${r.dataset.m}</b></div>`));
    r.addEventListener("mouseleave", hideTip);
  });
}
function renderHours(el, m) {
  const color = quantiles(m.flat());
  // Wide, short cells so the grid spans the page without getting tall.
  const L = 34, Tp = 18, P = Math.max(10, Math.floor(((el.clientWidth || 400) - L) / 24)), C = P - 2, PH = 18, CH = 16;
  const W = L + 24 * P, H = Tp + 7 * PH;
  const days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  let svg = `<svg width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">`;
  for (let h = 0; h < 24; h += 6) svg += `<text class="axis" x="${L + h * P}" y="10">${String(h).padStart(2, "0")}</text>`;
  m.forEach((row, d) => {
    svg += `<text class="axis" x="0" y="${Tp + d * PH + CH - 4}">${days[d]}</text>`;
    row.forEach((v, h) => svg += `<rect class="hc" x="${L + h * P}" y="${Tp + d * PH}" width="${C}" height="${CH}" style="fill:${color(v)}" data-d="${days[d]}" data-h="${h}" data-t="${v}"/>`);
  });
  el.innerHTML = svg + "</svg>" + heatKey();
  el.querySelectorAll(".hc").forEach(r => {
    r.addEventListener("mousemove", ev => showTip(ev, `<div class="t">${r.dataset.d} ${String(r.dataset.h).padStart(2, "0")}:00–${String(+r.dataset.h + 1).padStart(2, "0")}:00</div><div class="r"><span>Tokens</span><b>${fmtTok(+r.dataset.t)}</b></div>`));
    r.addEventListener("mouseleave", hideTip);
  });
}
function renderActivity() {
  const d = state.data;
  renderCalendar($('.page[data-page="activity"] .calendar'), d.heat_days);
  renderHours($("#hours"), d.heat_hours);
  const days = d.heat_days.filter(x => x.tokens > 0);
  const best = days.reduce((a, b) => (b.tokens > (a?.tokens || 0) ? b : a), null);
  const flat = d.heat_hours.flat(), peakIdx = flat.indexOf(Math.max(...flat));
  const dn = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  $("#activity-figs").innerHTML = [
    ["Active days (12 months)", String(state.streak?.active ?? days.length)],
    ["Current streak", `${state.streak?.streak ?? 0}d`],
    ["Best streak", `${state.streak?.best ?? 0}d`],
    ["Biggest day", best ? fmtTok(best.tokens) : "–"],
    ["Average active day", days.length ? fmtTok(days.reduce((s, x) => s + x.tokens, 0) / days.length) : "–"],
    ["Busiest hour", flat.some(x => x) ? `${dn[Math.floor(peakIdx / 24)]} ${String(peakIdx % 24).padStart(2, "0")}:00` : "–"],
  ].map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("");
  drawGroupTable("#accounts-table", d.accounts, "accounts");
  // Tools come from the per-account rows.
  const tools = {};
  d.accounts.forEach(a => { const p = a.key.split(":")[0]; tools[p] = (tools[p] || 0) + a.tokens; });
  const toolRows = Object.entries(tools).map(([k, v]) => ({ key: k, tokens: v, label: NAMES[k] || k, color: toolVar(k) }));
  // Accounts wear their tool's hue; a tool's 2nd/3rd account gets a lighter tint of it.
  const seen = {};
  const acctRows = [...d.accounts].sort((a, b) => b.tokens - a.tokens).map(a => {
    const [p, n] = a.key.split(":"), i = seen[p] = (seen[p] ?? -1) + 1;
    const color = i === 0 ? toolVar(p) : `color-mix(in srgb, ${toolVar(p)} ${i === 1 ? 55 : 32}%, var(--ground))`;
    return { key: a.key, tokens: a.tokens, color, label: n && n !== p ? `${NAMES[p] || p} ${n}` : NAMES[p] || p };
  });
  $("#waffles").innerHTML = [
    waffle("Tools", toolRows, true),
    waffle("Accounts", acctRows),
    waffle("Models", d.models.map(m => ({ key: m.key, tokens: m.tokens, label: m.key }))),
    waffle("Projects", d.projects.filter(p => !p.key.startsWith("(")).map(p => ({ key: p.key, tokens: p.tokens, label: p.key }))),
  ].join("");
}
// A 10x10 waffle: the pixel take on a pie chart. Top 5 + Other, largest-remainder rounding.
function waffle(title, rows, fixedColors) {
  rows = rows.filter(r => r.tokens > 0).sort((a, b) => b.tokens - a.tokens);
  const total = rows.reduce((s, r) => s + r.tokens, 0);
  if (!total) return `<div class="waffle"><h3>${esc(title)}</h3><p class="note">No usage in this period.</p></div>`;
  let top = rows.slice(0, 5);
  if (rows.length > 5) top.push({ key: "Other", label: `${rows.length - 5} more`, tokens: rows.slice(5).reduce((s, r) => s + r.tokens, 0), color: "var(--c-other)" });
  top = top.map((r, i) => ({ ...r, color: r.color || (fixedColors ? toolVar(r.key) : SLOT_VARS[i] || "var(--c-other)"), exact: r.tokens / total * 100 }));
  top.forEach(r => r.cells = Math.floor(r.exact));
  let left = 100 - top.reduce((s, r) => s + r.cells, 0);
  [...top].sort((a, b) => (b.exact % 1) - (a.exact % 1)).forEach(r => { if (left > 0) { r.cells++; left--; } });
  const cells = top.flatMap(r => Array(r.cells).fill(`<i style="background:${r.color}" title="${esc(r.label)}"></i>`)).join("");
  return `<div class="waffle"><h3>${esc(title)}</h3>
    <div class="waffle-grid" role="img" aria-label="${esc(title)} share">${cells}</div>
    <ul>${top.map(r => `<li>${sq(r.color)}<span title="${esc(r.label)}">${esc(r.label)}</span><b>${r.exact < 1 ? "<1" : Math.round(r.exact)}%</b></li>`).join("")}</ul>
  </div>`;
}

// ------------------------------------------------------------------ project / model / account tables
const cellsBar = (v, max) => `<span class="bar-cells">${"<i></i>".repeat(Math.max(1, Math.round(10 * v / (max || 1))))}</span>`;
function groupCols(kind) {
  const name = kind === "accounts"
    ? r => { const [p, a] = r.key.split(":"); return `${sq(toolVar(p))}${acctName(p, a)}`; }
    : r => esc(r.key);
  return [
    [kind === "projects" ? "Project" : kind === "models" ? "Model" : "Account", r => r.key, name],
    ["Tools", r => r.providers, r => r.providers.split(",").map(p => `<i class="sq" title="${esc(NAMES[p] || p)}" style="background:${toolVar(p)};margin-right:3px"></i>`).join("")],
    ["Sessions", r => r.sessions, r => fmtInt(r.sessions), "n"],
    ["Calls", r => r.messages, r => fmtInt(r.messages), "n"],
    ["Tokens", r => r.tokens, (r, max) => fmtTok(r.tokens) + cellsBar(r.tokens, max), "n"],
    ["Output", r => r.output, r => fmtTok(r.output), "n"],
    ["API value", r => r.cost, r => fmtUsd(r.cost), "n"],
    ["Last active", r => r.last, r => esc(ago(r.last)), "n"],
  ];
}
function drawGroupTable(sel, rows, kind) {
  const el = $(sel); if (!el) return;
  const cols = groupCols(kind), sort = state.sort[kind];
  rows = [...(rows || [])];
  const max = Math.max(...rows.map(r => r.tokens), 1);
  if (sort) { const [i, dir] = sort, f = cols[i][1]; rows.sort((a, b) => (f(a) > f(b) ? 1 : f(a) < f(b) ? -1 : 0) * dir); }
  el.innerHTML = `<thead><tr>${cols.map((c, i) => `<th class="${c[3] || ""}" data-i="${i}"${sort?.[0] === i ? ` aria-sort="${sort[1] > 0 ? "ascending" : "descending"}"` : ""}>${c[0]}${sort?.[0] === i ? (sort[1] > 0 ? " ↑" : " ↓") : ""}</th>`).join("")}</tr></thead>
    <tbody>${rows.length ? rows.map(r => `<tr class="${kind === "projects" ? "click" : ""}" data-key="${esc(r.key)}">${cols.map(c => `<td class="${c[3] || ""}">${c[2](r, max)}</td>`).join("")}</tr>`).join("")
      : `<tr><td colspan="${cols.length}" class="note">Nothing ${RANGE_TEXT[state.range]}.</td></tr>`}</tbody>`;
  el.querySelectorAll("th").forEach(th => th.onclick = () => {
    const i = +th.dataset.i; state.sort[kind] = sort?.[0] === i ? [i, -sort[1]] : [i, -1]; drawGroupTable(sel, rows, kind);
  });
  if (kind === "projects") el.querySelectorAll("tr.click").forEach(tr => tr.onclick = () => {
    state.sess.q = tr.dataset.key.startsWith("(") ? "" : tr.dataset.key; $("#search").value = state.sess.q; showPage("sessions");
  });
}

// ------------------------------------------------------------------ sessions
let sessTimer;
async function loadSessions() {
  const rows = await invoke("sessions", { filter: { ...filter(), search: state.sess.q || null }, limit: 600 });
  rows.forEach(r => r.title = cleanTitle(r.title));
  state.sess.rows = rows;
  drawSessionList();
}
function sessKey(r) { return `${r.provider}|${r.device}|${r.session_id}`; }
function drawSessionList() {
  const S = state.sess;
  const counts = {};
  S.rows.forEach(r => counts[r.provider] = (counts[r.provider] || 0) + 1);
  $("#sess-chips").innerHTML = `<button class="chip${S.tool ? "" : " on"}" data-tool="">All <b>${S.rows.length}</b></button>` +
    TOOL_ORDER.filter(p => counts[p]).map(p => `<button class="chip${S.tool === p ? " on" : ""}" data-tool="${p}">${sq(toolVar(p))}${NAMES[p]} <b>${counts[p]}</b></button>`).join("");
  let rows = S.rows.filter(r => !S.tool || r.provider === S.tool);
  const by = { tokens: r => r.tokens, cost: r => r.cost, speed: r => r.tok_per_s || 0, length: r => r.end - r.start };
  if (by[S.sort]) rows.sort((a, b) => by[S.sort](b) - by[S.sort](a));
  let lastDay = "";
  $("#sess-items").innerHTML = rows.length ? rows.map(r => {
    const d = dayLabel(r.end);
    const head = S.sort === "recent" && d !== lastDay ? `<div class="sess-day">${esc(d)}</div>` : "";
    lastDay = d;
    const meta = [r.project, r.branch && r.branch !== "HEAD" ? r.branch : null].filter(Boolean).map(esc).join(" · ");
    return `${head}<button class="sess-item${S.sel === sessKey(r) ? " on" : ""}" data-key="${esc(sessKey(r))}">
      <span class="t${r.title ? "" : " untitled"}">${esc(r.title || "Untitled session")}</span>
      <span class="r">${fmtTok(r.tokens)}</span>
      <span class="m">${sq(toolVar(r.provider))}${acctName(r.provider, r.account)}${meta ? ` · ${meta}` : ""}</span>
      <span class="r2">${S.sort === "recent" ? fmtTime(r.end) : ago(r.end)}</span>
    </button>`;
  }).join("") : `<div class="sd-empty">No sessions match${S.q ? ` “${esc(S.q)}”` : ""} ${RANGE_TEXT[state.range]}.</div>`;
  if (!rows.find(r => sessKey(r) === S.sel)) S.sel = rows[0] ? sessKey(rows[0]) : null;
  $$("#sess-items .sess-item").forEach(b => b.classList.toggle("on", b.dataset.key === S.sel));
  drawSessionDetail();
}
async function drawSessionDetail() {
  const el = $("#sess-detail"), S = state.sess;
  const r = S.rows.find(x => sessKey(x) === S.sel);
  if (!r) { el.innerHTML = `<div class="sd-empty">Pick a session to see its details.</div>`; return; }
  const calls = await invoke("session_calls", { provider: r.provider, device: r.device, sessionId: r.session_id });
  if (S.sel !== sessKey(r)) return; // selection changed while loading
  const inputSide = r.input + r.cache_read + r.cache_write;
  const models = {};
  calls.forEach(c => { const m = c.model || "unknown"; models[m] ??= { calls: 0, tokens: 0, output: 0, cost: 0 }; const x = models[m]; x.calls++; x.tokens += c.total; x.output += c.output; x.cost += c.cost || 0; });
  const parts = [["Output", r.output, toolVar(r.provider)], ["Fresh input", r.input, "var(--h4)"], ["Cache write", r.cache_write, "var(--h3)"], ["Cache read", r.cache_read, "var(--h2)"]];
  const tot = Math.max(1, parts.reduce((s, p) => s + p[1], 0));
  let cells = "", used = 0;
  parts.forEach(([, v, c], i) => { let n = i === parts.length - 1 ? 50 - used : Math.round(50 * v / tot); if (v > 0 && n === 0) n = 1; n = Math.max(0, Math.min(n, 50 - used)); used += n; cells += `<i style="background:${c}"></i>`.repeat(n); });
  el.innerHTML = `<div class="sd">
    <h2 class="sd-title">${esc(r.title || "Untitled session")}</h2>
    <div class="sd-meta">
      <span>${sq(toolVar(r.provider))}${acctName(r.provider, r.account)}</span>
      ${r.project ? `<span>${esc(r.project)}</span>` : ""}
      ${r.branch && r.branch !== "HEAD" ? `<span>branch ${esc(r.branch)}</span>` : ""}
      <span>${esc(deviceName(r.device))}</span>
      <span>${esc(fmtDay(r.start))} → ${esc(fmtTime(r.end))}</span>
      <span><code>${esc(r.session_id.slice(0, 13))}</code></span>
    </div>
    <dl class="figs">
      <div><dt>Tokens</dt><dd>${fmtTok(r.tokens)}</dd></div>
      <div><dt>API value</dt><dd>${fmtUsd(r.cost)}</dd></div>
      <div><dt>Length</dt><dd>${fmtDur(r.end - r.start)}</dd></div>
      <div><dt>Model calls</dt><dd>${fmtInt(r.messages)}</dd></div>
      <div><dt>Output tok/s</dt><dd>${r.tok_per_s ? r.tok_per_s.toFixed(0) : "–"}</dd></div>
      <div><dt>From cache</dt><dd>${inputSide ? Math.round(r.cache_read / inputSide * 100) + "%" : "–"}</dd></div>
    </dl>
    <h3>Token mix</h3>
    <div class="mix">${cells}</div>
    <div class="mix-key">${parts.map(([k, v, c]) => `<span>${sq(c)}${k} <b>${fmtTok(v)}</b></span>`).join("")}</div>
    <h3>Calls over time</h3>
    <div class="calls" id="calls-chart"></div>
    <h3>Models</h3>
    <div class="ledger"><table><thead><tr><th>Model</th><th class="n">Calls</th><th class="n">Tokens</th><th class="n">Output</th><th class="n">API value</th></tr></thead><tbody>
      ${Object.entries(models).sort((a, b) => b[1].tokens - a[1].tokens).map(([m, x]) => `<tr><td>${esc(m)}</td><td class="n">${fmtInt(x.calls)}</td><td class="n">${fmtTok(x.tokens)}</td><td class="n">${fmtTok(x.output)}</td><td class="n">${fmtUsd(x.cost)}</td></tr>`).join("")}
    </tbody></table></div>
    <h3>Every call</h3>
    <div class="ledger"><table><thead><tr><th>Time</th><th>Model</th><th class="n">Input</th><th class="n">Output</th><th class="n">Cache read</th><th class="n">Cache write</th><th class="n">Took</th><th class="n">Tok/s</th><th class="n">Value</th></tr></thead><tbody>
      ${calls.slice(-400).reverse().map(c => `<tr><td>${esc(fmtTime(c.ts))}</td><td>${esc(c.model || "–")}</td><td class="n">${fmtTok(c.input)}</td><td class="n">${fmtTok(c.output)}</td><td class="n">${fmtTok(c.cache_read)}</td><td class="n">${fmtTok(c.cache_write)}</td><td class="n">${c.duration_ms ? fmtDur(c.duration_ms) : "–"}</td><td class="n">${c.duration_ms > 500 ? (c.output / (c.duration_ms / 1000)).toFixed(0) : "–"}</td><td class="n">${c.cost != null ? fmtUsd(c.cost) : "–"}</td></tr>`).join("")}
    </tbody></table></div>
  </div>`;
  drawCalls($("#calls-chart"), calls, toolVar(r.provider));
}
function drawCalls(el, calls, color) {
  const W = Math.floor(el.clientWidth), H = Math.floor(el.clientHeight);
  if (!calls.length || !W) { el.innerHTML = ""; return; }
  const t0 = calls[0].ts, t1 = Math.max(calls.at(-1).ts, t0 + 1);
  const P = 5, rows = Math.floor((H - 16) / P), cols = Math.floor(W / P);
  const bins = new Array(cols).fill(0), binCalls = new Array(cols).fill(0);
  calls.forEach(c => { const i = Math.min(cols - 1, Math.floor((c.ts - t0) / (t1 - t0) * cols)); bins[i] += c.total; binCalls[i]++; });
  const bmax = Math.max(...bins, 1);
  let svg = `<svg width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">`;
  bins.forEach((v, i) => {
    const n = v ? Math.max(1, Math.round(v / bmax * rows)) : 0;
    for (let r = 0; r < n; r++) svg += `<rect x="${i * P}" y="${H - 16 - (r + 1) * P + 1}" width="${P - 1}" height="${P - 1}" style="fill:${color}"/>`;
    if (v) svg += `<rect class="cb" x="${i * P}" y="0" width="${P}" height="${H - 16}" style="fill:transparent" data-i="${i}"/>`;
  });
  svg += `<text class="axis" x="0" y="${H - 3}">${esc(fmtTime(t0))}</text><text class="axis" x="${W}" y="${H - 3}" text-anchor="end">${esc(fmtTime(t1))}</text></svg>`;
  el.innerHTML = svg;
  el.querySelectorAll(".cb").forEach(r => {
    const i = +r.dataset.i, from = t0 + (t1 - t0) * i / cols;
    r.addEventListener("mousemove", ev => showTip(ev, `<div class="t">${esc(fmtTime(from))}</div><div class="r"><span>Tokens</span><b>${fmtTok(bins[i])}</b></div><div class="r"><span>Calls</span><b>${binCalls[i]}</b></div>`));
    r.addEventListener("mouseleave", hideTip);
  });
}
$("#search").addEventListener("input", e => { state.sess.q = e.target.value; clearTimeout(sessTimer); sessTimer = setTimeout(loadSessions, 220); });
$("#sess-sort").addEventListener("change", e => { state.sess.sort = e.target.value; drawSessionList(); });
$("#sess-chips").addEventListener("click", e => { const b = e.target.closest(".chip"); if (!b) return; state.sess.tool = b.dataset.tool; drawSessionList(); });
$("#sess-items").addEventListener("click", e => {
  const b = e.target.closest(".sess-item"); if (!b) return;
  state.sess.sel = b.dataset.key;
  $$("#sess-items .sess-item").forEach(x => x.classList.toggle("on", x === b));
  drawSessionDetail();
});
$("#sess-items").addEventListener("keydown", e => {
  if (!["ArrowDown", "ArrowUp"].includes(e.key)) return;
  const items = $$("#sess-items .sess-item"), i = items.findIndex(x => x.classList.contains("on"));
  const n = items[Math.max(0, Math.min(items.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)))];
  if (n) { e.preventDefault(); n.focus(); n.click(); }
});

// ------------------------------------------------------------------ accounts / providers
const MULTI = { claude: "claude_accounts", codex: "codex_accounts" };
const PATH_FIELD = { copilot: "copilot_home", opencode: "opencode_db" };
const ADD_GUIDE = {
  claude: {
    title: "Claude Code account",
    blurb: "Each Claude account lives in its own config folder.",
    steps: [
      "Already use ccam or a second config folder? Press <b>Scan this computer</b> and it shows up.",
      "New account: open a terminal and run <code>CLAUDE_CONFIG_DIR=~/.claude-work claude</code> (PowerShell: <code>$env:CLAUDE_CONFIG_DIR=\"$HOME\\.claude-work\"; claude</code>), then sign in.",
      "Back here, press <b>Scan this computer</b>, or pick the folder yourself.",
    ],
  },
  codex: {
    title: "Codex account",
    blurb: "Each Codex account lives in its own CODEX_HOME folder.",
    steps: [
      "Open a terminal and run <code>CODEX_HOME=~/.codex-work codex login</code> (PowerShell: <code>$env:CODEX_HOME=\"$HOME\\.codex-work\"; codex login</code>).",
      "Back here, press <b>Scan this computer</b>, or pick the folder yourself.",
    ],
  },
  gemini: { title: "Gemini (Antigravity)", blurb: "Read from Antigravity's conversation folders.", steps: ["Install and use the Antigravity CLI or IDE once; its conversations appear automatically."] },
  copilot: { title: "GitHub Copilot", blurb: "Token counts come from the Copilot CLI.", steps: ["Install the Copilot CLI and use it once.", "For premium-request limits, sign in to the GitHub CLI: <code>gh auth login</code>.", "Copilot keeps its data somewhere else? Use <b>Change folder</b> on its row."] },
  opencode: { title: "opencode", blurb: "Every model provider you use in opencode shows up as an account.", steps: ["Use opencode once; providers appear automatically.", "Database somewhere else? Use <b>Change folder</b> on its row."] },
};
async function renderProviders() {
  const [list, cfg] = await Promise.all([invoke("providers"), invoke("get_config")]);
  state.cfg = cfg;
  const loginTag = a => ({ ok: `<span class="tag ok">signed in</span>`, missing: `<span class="tag warn">not signed in</span>`, "api-key": `<span class="tag dim">API key</span>`, unsupported: `<span class="tag dim">no limits</span>` }[a.login] || "");
  $("#providers-list").innerHTML = list.map(p => `
    <div class="prov${p.enabled ? "" : " off"}" data-id="${p.id}">
      <div class="prov-name">
        <strong>${sq(toolVar(p.id))}${esc(p.name)}</strong>
        <label class="switch"><input type="checkbox" data-toggle="${p.id}" ${p.enabled ? "checked" : ""}/> ${p.enabled ? "Tracking" : "Off"}</label>
        ${p.detected ? "" : `<span class="tag dim">not found on this computer</span>`}
        ${p.note ? `<span class="note">${esc(p.note)}</span>` : ""}
      </div>
      <div>${p.accounts.map(a => `
        <div class="acct">
          ${MULTI[p.id] ? `<input value="${esc(a.label)}" data-rename="${esc(a.label)}" data-provider="${p.id}" aria-label="Account name" title="Rename this account" />` : `<span>${esc(a.label)}</span>`}
          <span class="path" title="${esc(a.path)}">${esc(a.path)}</span>
          ${loginTag(a)}
          <span class="cnt">${a.events ? `${fmtInt(a.events)} calls · ${ago(a.last)}` : "no usage yet"}</span>
          ${a.removable && MULTI[p.id] ? `<button class="btn danger" data-remove="${esc(a.path)}" data-provider="${p.id}" title="Stop tracking this folder">Remove</button>` : "<span></span>"}
        </div>`).join("")}
        <div class="prov-add">
          ${MULTI[p.id] ? `<button class="btn" data-add="${p.id}">Add ${esc(NAMES[p.id])} account</button>` : ""}
          ${PATH_FIELD[p.id] ? `<button class="btn" data-change="${p.id}">Change folder</button>` : ""}
        </div>
      </div>
    </div>`).join("");
  const w = $("#welcome");
  if (!localStorage.getItem("onboarded")) {
    const found = list.filter(p => p.detected);
    w.innerHTML = `<h2>Welcome to Tallyho</h2>
      <p>These tools were found on this computer: ${found.map(p => `<b>${esc(p.name)}</b>${p.accounts.length > 1 ? ` (${p.accounts.length} accounts)` : ""}`).join(", ") || "none yet"}.
      Their full history is being imported now. Check the list below, rename accounts if you like, then head to the overview.</p>
      <button class="btn primary" id="welcome-ok">Looks good</button>`;
    w.hidden = false;
    $("#welcome-ok").onclick = () => { localStorage.setItem("onboarded", "1"); w.hidden = true; showPage("overview"); };
  } else w.hidden = true;
}
function openAdd(tool) {
  $("#add-panel").hidden = false;
  $("#add-tools").innerHTML = TOOL_ORDER.map(t => `<button class="add-tool${t === tool ? " on" : ""}" data-pick="${t}"><strong>${sq(toolVar(t))}${esc(ADD_GUIDE[t].title)}</strong><span>${esc(ADD_GUIDE[t].blurb)}</span></button>`).join("");
  const g = tool && ADD_GUIDE[tool];
  $("#add-body").innerHTML = g ? `<ol class="steps">${g.steps.map(x => `<li>${x}</li>`).join("")}</ol>
    <div class="add-actions">
      <button class="btn primary" data-scan="1">Scan this computer</button>
      ${MULTI[tool] ? `<button class="btn" data-add="${tool}">Pick the folder…</button>` : ""}
      ${PATH_FIELD[tool] ? `<button class="btn" data-change="${tool}">Pick the folder…</button>` : ""}
    </div><p class="note" id="add-result"></p>` : "";
  $("#add-panel").scrollIntoView({ block: "nearest" });
}
async function scanAccounts() {
  const added = await invoke("detect_accounts");
  const msg = added.length ? `Found ${added.join(", ")}.` : "No new accounts found. Make sure you signed in once, then try again.";
  $("#status").textContent = added.length ? `found ${added.join(", ")}` : "no new accounts";
  await renderProviders();
  const r = $("#add-result"); if (r) r.textContent = msg;
}
async function addFolder(tool) {
  if (!T?.dialog) return;
  const dir = await T.dialog.open({ directory: true, title: `Pick the ${NAMES[tool]} folder for this account` });
  if (!dir) return;
  const cfg = await invoke("get_config");
  const field = MULTI[tool];
  if (tool === "codex" && !cfg.codex_accounts.length) {
    const def = (await invoke("providers")).find(p => p.id === "codex")?.accounts?.[0];
    if (def) cfg.codex_accounts.push({ label: def.label, dir: def.path });
  }
  const strip = tool === "claude" ? /^\.claude[-_]?/ : /^\.codex[-_]?/;
  const base = String(dir).split(/[\\/]/).filter(Boolean).pop().replace(strip, "") || tool;
  let label = tool === "codex" && base !== "codex" ? `codex-${base}` : base, n = 2;
  while (cfg[field].some(a => a.label === label)) label = `${base}-${n++}`;
  cfg[field].push({ label, dir });
  cfg.ignored_claude_dirs = (cfg.ignored_claude_dirs || []).filter(d => d !== dir);
  await invoke("save_config", { cfg }); await renderProviders();
  const r = $("#add-result"); if (r) r.textContent = `Added ${label}. Its history is being imported.`;
}
async function changeFolder(tool) {
  if (!T?.dialog) return;
  const isDb = tool === "opencode";
  const picked = await T.dialog.open(isDb ? { title: "Pick opencode.db", filters: [{ name: "opencode database", extensions: ["db"] }] } : { directory: true, title: `Pick the ${NAMES[tool]} folder` });
  if (!picked) return;
  const cfg = await invoke("get_config");
  cfg[PATH_FIELD[tool]] = picked;
  await invoke("save_config", { cfg }); renderProviders();
}
$("#add-open").onclick = () => openAdd(null);
$("#add-close").onclick = () => { $("#add-panel").hidden = true; };
$("#detect").onclick = scanAccounts;
$("#page-providers-hook")?.remove();
document.addEventListener("click", async e => {
  const t = e.target.closest("[data-pick],[data-scan],[data-add],[data-change],[data-remove]");
  if (!t || !t.closest('.page[data-page="providers"]')) return;
  if (t.dataset.pick) return openAdd(t.dataset.pick);
  if (t.dataset.scan) return scanAccounts();
  if (t.dataset.add) return addFolder(t.dataset.add);
  if (t.dataset.change) return changeFolder(t.dataset.change);
  if (t.dataset.remove) {
    const cfg = await invoke("get_config"), dir = t.dataset.remove, tool = t.dataset.provider;
    if (tool === "codex" && !cfg.codex_accounts.length) {
      const all = (await invoke("providers")).find(p => p.id === "codex")?.accounts || [];
      cfg.codex_accounts = all.map(a => ({ label: a.label, dir: a.path }));
    }
    cfg[MULTI[tool]] = cfg[MULTI[tool]].filter(a => a.dir !== dir);
    cfg.ignored_claude_dirs = [...(cfg.ignored_claude_dirs || []), dir];
    await invoke("save_config", { cfg }); renderProviders();
  }
});
$("#providers-list").addEventListener("change", async e => {
  const t = e.target;
  if (t.dataset.toggle) {
    const cfg = await invoke("get_config"), id = t.dataset.toggle;
    cfg.disabled_providers = cfg.disabled_providers.filter(x => x !== id);
    if (!t.checked) cfg.disabled_providers.push(id);
    await invoke("save_config", { cfg }); renderProviders();
  } else if (t.dataset.rename !== undefined) {
    const nv = t.value.trim();
    if (!nv || nv === t.dataset.rename) { t.value = t.dataset.rename; return; }
    await invoke("rename_account", { provider: t.dataset.provider, old: t.dataset.rename, new: nv });
    t.dataset.rename = nv; $("#status").textContent = `renamed to ${nv}`;
  }
});

// ------------------------------------------------------------------ settings
// ------------------------------------------------------------------ devices: link over Wi-Fi
const DEVICE_ICON = ["...........", "###########", "#.........#", "#.........#", "#.........#", "#.........#", "###########", "....###....", "..#######..", "...........", "..........."];
let lanTimer = null;
async function renderLan() {
  let s;
  try { s = await invoke("lan_status"); } catch (e) { $("#lan").innerHTML = `<p class="note">${esc(e)}</p>`; return; }
  state.lan = s;
  renderLanBanner(s);
  const el = $("#lan"); if (!el) return;
  const linked = new Set(s.peers.map(p => p.id));
  const waiting = Object.fromEntries(s.outgoing.map(o => [o.id, o]));
  const row = (icon, name, sub, actions) => `<div class="dev">${pix(icon)}<div class="nm"><b>${name}</b><span>${sub}</span></div><div class="acts">${actions}</div></div>`;
  const rows = [row(DEVICE_ICON, esc(s.name) + ' <span class="note">(this device)</span>', `visible to your other devices on this network`, "")];
  for (const p of s.peers) {
    const seen = p.last_sync ? `synced ${ago(p.last_sync)}` : "not synced yet";
    rows.push(row(DEVICE_ICON, esc(p.name), `<i class="dot${p.online ? " on" : ""}"></i>${p.online ? "on this network" : "not on this network"} · ${seen}`,
      `<button type="button" class="btn danger" data-unlink="${esc(p.id)}">Unlink</button>`));
  }
  for (const n of s.nearby.filter(n => !linked.has(n.id))) {
    const w = waiting[n.id];
    rows.push(row(DEVICE_ICON, esc(n.name), w ? `Check that <b>${esc(n.name)}</b> shows the same code, then accept there` : "found on this network",
      w ? `<span class="code">${esc(w.code)}</span><button type="button" class="btn" data-cancel="${esc(n.id)}">Cancel</button>`
        : `<button type="button" class="btn primary" data-link="${esc(n.id)}">Link</button>`));
  }
  if (!s.nearby.filter(n => !linked.has(n.id)).length && !s.peers.length)
    rows.push(`<p class="note" style="padding:10px 0">No other devices found yet. Open Tallyho on your other computer, on the same Wi-Fi.</p>`);
  if (s.error) rows.push(`<p class="note">${esc(s.error)}</p>`);
  el.innerHTML = `<div class="devs">${rows.join("")}</div>`;
}
function renderLanBanner(s) {
  const b = $("#lan-banner"), r = s.incoming?.[0];
  if (!r) { b.hidden = true; return; }
  b.hidden = false;
  b.innerHTML = `<span><b>${esc(r.name)}</b> wants to link. Does it show this code?</span><span class="code">${esc(r.code)}</span><span class="grow"></span>
    <button class="btn" data-decline="${esc(r.id)}">No, ignore</button><button class="btn primary" data-accept="${esc(r.id)}">Yes, link</button>`;
}
document.addEventListener("click", async e => {
  const t = e.target.closest("[data-link],[data-cancel],[data-unlink],[data-accept],[data-decline]"); if (!t) return;
  e.preventDefault();
  try {
    if (t.dataset.link) { t.disabled = true; await invoke("lan_link", { id: t.dataset.link }); }
    else if (t.dataset.cancel) await invoke("lan_decline", { id: t.dataset.cancel });
    else if (t.dataset.unlink) await invoke("lan_unlink", { id: t.dataset.unlink });
    else if (t.dataset.accept) { t.disabled = true; await invoke("lan_accept", { id: t.dataset.accept }); $("#status").textContent = "linked"; }
    else if (t.dataset.decline) await invoke("lan_decline", { id: t.dataset.decline });
  } catch (err) { $("#status").textContent = String(err); }
  renderLan();
});
T?.event.listen("lan", ev => { renderLan(); if (ev.payload === "synced") load(); });
setInterval(() => { if (state.page === "settings" || !$("#lan-banner").hidden || state.lan?.outgoing?.length) renderLan(); }, 3000);
setTimeout(renderLan, 1500);

// ------------------------------------------------------------------ manual usage
async function renderManual() {
  const sel = $('#manual-form [data-m="provider"]');
  if (!sel.options.length) sel.innerHTML = TOOL_ORDER.map(p => `<option value="${p}">${NAMES[p]}</option>`).join("");
  const date = $('#manual-form [data-m="date"]');
  if (!date.value) date.value = new Date().toISOString().slice(0, 10);
  // Suggestions from what Tallyho already knows.
  const d = state.data;
  if (d) {
    $("#acct-list").innerHTML = [...new Set(d.accounts.map(a => a.key.split(":")[1]))].map(a => `<option value="${esc(a)}">`).join("");
    $("#model-list").innerHTML = d.models.filter(m => !m.key.startsWith("(")).map(m => `<option value="${esc(m.key)}">`).join("");
  }
  const rows = await invoke("manual_list");
  $("#manual-table").innerHTML = rows.length
    ? `<thead><tr><th>Day</th><th>Tool</th><th>Model</th><th>Note</th><th class="n">Tokens</th><th class="n">API value</th><th></th></tr></thead><tbody>${rows.map(r => `<tr>
        <td>${esc(new Date(r.ts).toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" }))}</td>
        <td>${sq(toolVar(r.provider))}${acctName(r.provider, r.account)}</td><td>${esc(r.model || "–")}</td><td>${esc(r.note || "")}</td>
        <td class="n">${fmtTok(r.tokens)}</td><td class="n">${r.cost != null ? fmtUsd(r.cost) : "–"}</td>
        <td class="n"><button type="button" class="btn danger" data-manual-del="${esc(r.id)}">Remove</button></td></tr>`).join("")}</tbody>`
    : "";
}
$("#manual-add").onclick = async () => {
  const v = k => $(`#manual-form [data-m="${k}"]`).value.trim();
  const num = k => Math.max(0, Math.round(+v(k) || 0));
  const entry = {
    date: v("date"), provider: v("provider"), account: v("account"), model: v("model") || null, project: null,
    input: num("input"), output: num("output"), cache_read: num("cache_read"), cache_write: num("cache_write"),
    total: num("total"), cost: v("cost") ? +v("cost") : null, note: v("note") || null,
  };
  try {
    await invoke("manual_add", { entry });
    $("#manual-note").textContent = "Added.";
    ["total", "cost", "note", "input", "output", "cache_read", "cache_write"].forEach(k => $(`#manual-form [data-m="${k}"]`).value = "");
    renderManual();
  } catch (e) { $("#manual-note").textContent = String(e); }
};
document.addEventListener("click", async e => {
  const b = e.target.closest("[data-manual-del]"); if (!b) return;
  await invoke("manual_delete", { id: b.dataset.manualDel });
  renderManual();
});

async function renderSettings() {
  renderLan();
  const cfg = state.cfg = await invoke("get_config");
  const f = $("#settings-form");
  f.device_name.value = cfg.device_name;
  f.sync_dir.value = cfg.sync_dir || "";
  f.total_period.value = cfg.menubar.total_period;
  f.fetch_limits.checked = cfg.fetch_limits;
  f.show_in_menubar.checked = !!cfg.show_in_menubar;
  f.show_in_dock.checked = cfg.show_in_dock !== false || !cfg.show_in_menubar;
  invoke("app_info").then(i => $$(".mac-only").forEach(x => x.hidden = i.os !== "macos")).catch(() => { });
  renderManual();
  f.notify_enabled.checked = cfg.notifications.enabled;
  f.notify_resets.checked = cfg.notifications.resets;
  f.notify_threshold.value = cfg.notifications.threshold;
  try { $("#autostart").checked = await invoke("plugin:autostart|is_enabled"); } catch { }
  const picks = (state.snap?.limits || []).filter(l => l.label !== "status");
  $("#limit-picks").innerHTML = picks.map(l => `<label><input type="checkbox" value="${esc(l.id)}" ${cfg.menubar.limits.includes(l.id) ? "checked" : ""}/>${sq(toolVar(l.provider))}${acctName(l.provider, l.account)} · ${esc(l.label)}</label>`).join("")
    || `<span class="note">No limits fetched yet.</span>`;
  $("#subs").innerHTML = "";
  cfg.subscriptions.forEach(addSubRow);
  $("#save-note").textContent = "";
}
function addSubRow(s = {}) {
  const row = document.createElement("div");
  row.className = "sub-row";
  row.innerHTML = `<input placeholder="Name, e.g. Claude Pro" aria-label="Name" data-f="name" value="${esc(s.name || "")}"/>
    <label class="pick"><select data-f="provider" aria-label="Tool">${TOOL_ORDER.map(p => `<option value="${p}" ${s.provider === p ? "selected" : ""}>${NAMES[p]}</option>`).join("")}</select></label>
    <input placeholder="Price" aria-label="Price" data-f="price" type="number" step="0.01" value="${s.price ?? ""}"/>
    <input placeholder="USD" aria-label="Currency" data-f="currency" value="${esc(s.currency || "USD")}"/>
    <input type="date" aria-label="Renewal date" data-f="renews_on" value="${esc(s.renews_on || new Date().toISOString().slice(0, 10))}"/>
    <label class="pick"><select data-f="period" aria-label="Period"><option value="monthly">Monthly</option><option value="yearly" ${s.period === "yearly" ? "selected" : ""}>Yearly</option></select></label>
    <button type="button" class="btn danger" aria-label="Remove subscription">Remove</button>`;
  row.querySelector("button").onclick = () => row.remove();
  $("#subs").appendChild(row);
}
$("#add-sub").onclick = () => addSubRow();
$("#pick-sync").onclick = async () => {
  if (!T?.dialog) return;
  const dir = await T.dialog.open({ directory: true, title: "Pick a folder that is synced between your devices" });
  if (dir) $("#settings-form").sync_dir.value = dir;
};
$("#settings-form").addEventListener("submit", async ev => {
  ev.preventDefault();
  const cfg = await invoke("get_config"), f = ev.target;
  cfg.device_name = f.device_name.value.trim() || cfg.device_name;
  cfg.sync_dir = f.sync_dir.value.trim() || null;
  cfg.menubar.total_period = f.total_period.value;
  cfg.menubar.limits = $$("#limit-picks input:checked").map(i => i.value);
  cfg.fetch_limits = f.fetch_limits.checked;
  cfg.show_in_menubar = f.show_in_menubar.checked;
  cfg.show_in_dock = f.show_in_dock.checked || !cfg.show_in_menubar; // never hide from both
  invoke("set_menubar", { show: cfg.show_in_menubar }).catch(() => { });
  invoke("set_dock", { show: cfg.show_in_dock }).catch(() => { });
  cfg.notifications = { ...cfg.notifications, enabled: f.notify_enabled.checked, resets: f.notify_resets.checked, threshold: Math.max(50, Math.min(100, +f.notify_threshold.value || 90)) };
  cfg.subscriptions = $$(".sub-row").map(r => {
    const g = k => r.querySelector(`[data-f="${k}"]`).value;
    return { name: g("name") || NAMES[g("provider")], provider: g("provider"), account: null, price: g("price") ? +g("price") : null, currency: g("currency") || "USD", renews_on: g("renews_on"), period: g("period") };
  });
  try { await invoke($("#autostart").checked ? "plugin:autostart|enable" : "plugin:autostart|disable"); } catch { }
  await invoke("save_config", { cfg });
  state.cfg = cfg;
  $("#save-note").textContent = "Saved.";
});

// ------------------------------------------------------------------ about
async function renderAbout() {
  const info = await invoke("app_info");
  const repo = `https://github.com/${info.repo}`;
  $("#about").innerHTML = `
    <div class="logo">${logo(10, 3)}</div>
    <h2>Tallyho</h2>
    <p class="tagline">Keeps a running tally of every token you spend across Claude, Codex, Gemini, Copilot and opencode, and tells you when your limits come back.</p>
    <div class="update quiet" id="update"><span class="note">Checking for updates…</span></div>
    <dl>
      <dt>Version</dt><dd><code>${esc(info.version)}</code></dd>
      <dt>Platform</dt><dd>${esc(info.os)} · ${esc(info.arch)}</dd>
      <dt>Data folder</dt><dd>${esc(info.data_dir)}</dd>
      <dt>License</dt><dd>MIT</dd>
      <dt>Source</dt><dd>${esc(repo.replace("https://", ""))}</dd>
    </dl>
    <div class="actions">
      <button class="star" data-url="${repo}" title="Star Tallyho on GitHub"><span>${pix(STAR)}Star on GitHub</span><b id="stars">…</b></button>
      <button class="btn" data-url="${repo}/releases">Releases and changelog</button>
      <button class="btn" data-url="${repo}/issues/new">Report a problem</button>
    </div>
    <p class="credits">Usage is read from each tool's own logs on this computer; nothing is uploaded. Limits come from the providers' usage endpoints using the logins the tools already saved.</p>
    <p class="credits">Built on ideas and formats from <a data-url="https://github.com/ryoppippi/ccusage">ccusage</a> and <a data-url="https://github.com/heyhuynhgiabuu/proxypal">proxypal</a>.
    Prices from <a data-url="https://github.com/BerriAI/litellm">LiteLLM</a>.
    Pixel type: <a data-url="https://github.com/rektdeckard/departure-mono">Departure Mono</a>.</p>
    <p class="made">Made by <a data-url="https://flodol.dev">flodol.dev</a></p>
    <div class="contrib" id="contrib"></div>`;
  invoke("repo_contributors").then(list => {
    const el = $("#contrib"); if (!el) return;
    el.innerHTML = `<span class="contrib-k px">Contributors</span><div class="contrib-row">` +
      list.map(c => `<button class="contrib-p" data-url="${esc(c.url)}" title="${esc(c.login)}"><img src="${esc(c.avatar)}&s=64" alt="${esc(c.login)}" width="32" height="32"><span>${esc(c.login)}</span></button>`).join("") +
      `<button class="contrib-p next" data-url="${repo}/blob/main/README.md#contributing" title="Contribute to Tallyho"><i>+</i><span>you next?</span></button></div>`;
  }).catch(() => { });
  invoke("repo_stars").then(n => { const s = $("#stars"); if (s) s.textContent = n == null ? "–" : fmtInt(n); }).catch(() => { });
  const box = $("#update");
  const upd = await findUpdate();
  if (!box) return;
  if (upd) {
    box.className = "update";
    box.innerHTML = `<span><b>Tallyho ${esc(upd.version)}</b> is ready. You have ${esc(info.version)}.</span><span class="grow"></span><button class="btn primary" id="about-install">Install and restart</button>`;
    $("#about-install").onclick = () => installUpdate(upd);
  } else {
    // The updater reads the release feed (no API limit); fall back to the API only without it.
    const u = T?.updater ? null : await invoke("check_update");
    box.innerHTML = `<span class="note">${u?.error ? esc(u.error) : `You're on the latest version (${esc(info.version)}).`}</span><span class="grow"></span><button class="btn" id="recheck">Check again</button>`;
    $("#recheck")?.addEventListener("click", renderAbout);
  }
}
const STAR = ["....#....", "....#....", "...###...", "#########", ".#######.", "..#####..", "..##.##..", ".##...##.", "#.......#"];

// ------------------------------------------------------------------ self-update (signed builds from GitHub releases)
let pendingUpdate = null;
async function findUpdate() {
  if (!T?.updater) return null;
  try { pendingUpdate = await T.updater.check(); } catch { pendingUpdate = null; }
  const pill = $("#update-pill");
  if (pendingUpdate) {
    pill.textContent = `Update to ${pendingUpdate.version}`;
    pill.title = "A new version of Tallyho is ready. Click to install it and restart.";
    pill.hidden = false;
  } else pill.hidden = true;
  return pendingUpdate;
}
async function installUpdate(upd = pendingUpdate) {
  if (!upd) return;
  const pill = $("#update-pill");
  let total = 0, got = 0;
  pill.disabled = true;
  try {
    await upd.downloadAndInstall(ev => {
      if (ev.event === "Started") total = ev.data.contentLength || 0;
      if (ev.event === "Progress") { got += ev.data.chunkLength; pill.textContent = total ? `Downloading ${Math.round(got / total * 100)}%` : "Downloading…"; }
      if (ev.event === "Finished") pill.textContent = "Restarting…";
    });
    await T.process.relaunch();
  } catch (e) {
    pill.disabled = false;
    pill.textContent = "Update failed, retry";
    $("#status").textContent = "update failed: " + e;
  }
}
$("#update-pill").onclick = () => installUpdate();
setTimeout(findUpdate, 8000);
setInterval(findUpdate, 6 * 3600e3);
document.addEventListener("click", e => {
  const b = e.target.closest("[data-url]"); if (!b) return;
  if (T?.opener) T.opener.openUrl(b.dataset.url); else window.open(b.dataset.url);
});

// ------------------------------------------------------------------ tooltip
function showTip(ev, html) {
  const tip = $("#tip"); tip.innerHTML = html; tip.hidden = false;
  const r = tip.getBoundingClientRect();
  let x = ev.clientX + 14, y = ev.clientY + 14;
  if (x + r.width > innerWidth - 8) x = ev.clientX - r.width - 14;
  if (y + r.height > innerHeight - 8) y = ev.clientY - r.height - 14;
  tip.style.left = x + "px"; tip.style.top = y + "px";
}
function hideTip() { $("#tip").hidden = true; }

// ------------------------------------------------------------------ wiring
function tabs(id, attr, onPick) {
  $(id).addEventListener("click", ev => {
    const b = ev.target.closest("button"); if (!b) return;
    setOn(id, attr, b.dataset[attr]); onPick(b.dataset[attr]);
  });
}
function setOn(id, attr, v) {
  $(id).querySelectorAll("button").forEach(x => { const on = x.dataset[attr] === v; x.classList.toggle("on", on); x.setAttribute("aria-pressed", on); });
}
tabs("#range", "r", v => { state.range = v; state.bucket = DEFAULT_BUCKET[v]; setOn("#bucket", "b", state.bucket); load(); });
tabs("#bucket", "b", v => { state.bucket = v; load(); });
$("#group").onchange = e => { state.group = e.target.value; load(); };
$("#device").onchange = e => { state.device = e.target.value; load(); };
$("#provider").onchange = e => { state.provider = e.target.value; load(); };
$("#refresh").onclick = () => {
  $("#status").textContent = "refreshing…";
  $("#refresh").classList.add("busy");
  setTimeout(() => $("#refresh").classList.remove("busy"), 1500);
  invoke("refresh");
};
if (T?.window) {
  const win = T.window.getCurrentWindow();
  // Frameless window: drag from any empty part of the top bar or the sidebar header.
  // Frameless window: one handler moves it from any empty part of the top bar
  // or the sidebar (everything that isn't a control). Double-click maximizes.
  const DRAG = ".top, .side";
  const INTERACTIVE = "button, select, input, a, label, .tabs, .winctl, [role=button], .money";
  const dragTarget = e => e.button === 0 && e.target.closest(DRAG) && !e.target.closest(INTERACTIVE);
  document.addEventListener("mousedown", e => {
    if (!dragTarget(e) || e.detail > 1) return;
    e.preventDefault();
    win.startDragging().catch(() => { });
  });
  document.addEventListener("dblclick", e => {
    if (!dragTarget(e)) return;
    e.preventDefault();
    win.toggleMaximize();
  });
  $("#winctl").hidden = false;
  $("#winctl").addEventListener("click", ev => {
    const w = ev.target.closest("button")?.dataset.w;
    if (w === "min") win.minimize(); else if (w === "max") win.toggleMaximize(); else if (w === "close") win.close();
  });
}
// Redraw size-dependent graphics whenever their box changes (window resize, layout settling).
const sizeWatch = new ResizeObserver(entries => {
  if (!state.data) return;
  for (const e of entries) {
    const el = e.target;
    if (!el.offsetParent) continue;
    const w = Math.round(e.contentRect.width), h = Math.round(e.contentRect.height);
    if (!w || !h || el.dataset.size === `${w}x${h}`) continue;
    el.dataset.size = `${w}x${h}`;
    if (el.id === "chart") renderChart(state.data.series);
    else if (el.id === "hours") renderHours(el, state.data.heat_hours);
    else if (el.classList.contains("calendar")) renderCalendar(el, state.data.heat_days);
  }
});
["#chart", "#hours", ...$$(".calendar")].forEach(x => sizeWatch.observe(typeof x === "string" ? $(x) : x));
let rz; addEventListener("resize", () => { clearTimeout(rz); rz = setTimeout(() => { if (state.data && ["overview", "activity"].includes(state.page)) render(); }, 150); });
T?.event.listen("updated", () => { if (!["settings", "providers"].includes(state.page)) load(); else invoke("snapshot").then(s => { state.snap = s; renderSideFoot(); }); });
setInterval(() => { if (!state.snap) return; renderSideFoot(); if (state.page === "overview") renderResets($('.page[data-page="overview"] .resets-host'), state.snap, true); if (state.page === "resets") renderResetsPage(); }, 30_000);
invoke("get_config").then(c => state.cfg = c).catch(() => { });
document.fonts.ready.then(() => { load(); if (!localStorage.getItem("onboarded")) showPage("providers"); });

// macOS: keep Tallyho reachable; turning the menu bar off forces the Dock icon on.
document.addEventListener("change", e => {
  const f = $("#settings-form");
  if (e.target === f.show_in_menubar && !f.show_in_menubar.checked) f.show_in_dock.checked = true;
  if (e.target === f.show_in_dock && !f.show_in_dock.checked && !f.show_in_menubar.checked) f.show_in_menubar.checked = true;
});
