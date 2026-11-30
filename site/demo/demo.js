// Tallyho website demo: stands in for the desktop backend so the real app UI
// (copied unchanged from app/ui) runs in the page with made-up data.
// Every number, account, project and session here is invented.
(() => {
  localStorage.setItem("onboarded", "1");

  // ---------------------------------------------------------------- deterministic randomness
  let seed = 20261130;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const DAY = 864e5, HOUR = 36e5, now = Date.now();
  const pad = n => String(n).padStart(2, "0");
  const ymd = d => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
  const startOfDay = t => { const d = new Date(t); d.setHours(0, 0, 0, 0); return d.getTime(); };

  // ---------------------------------------------------------------- who and what
  const STREAMS = [
    { provider: "claude", account: "main", model: "claude-opus-5-5", device: "pc", share: 0.46, cache: 0.93, rate: 0.62 },
    { provider: "claude", account: "second", model: "claude-sonnet-5-5", device: "mac", share: 0.22, cache: 0.91, rate: 0.31 },
    { provider: "codex", account: "codex", model: "gpt-5-codex", device: "pc", share: 0.2, cache: 0.86, rate: 0.24 },
    { provider: "opencode", account: "opencode", model: "kimi-k2", device: "mac", share: 0.06, cache: 0.7, rate: 0.18 },
    { provider: "gemini", account: "gemini", model: "gemini-3-pro", device: "mac", share: 0.04, cache: 0.6, rate: 0.4 },
    { provider: "copilot", account: "copilot", model: "gpt-5-mini", device: "pc", share: 0.02, cache: 0.5, rate: 0.12 },
  ];
  const PROJECTS = [["acme/web", 0.42], ["acme/api", 0.27], ["you/dotfiles", 0.12], ["you/blog", 0.1], ["you/tallyho-fork", 0.09]];
  const HOURS = [0, 0, 0, 0, 0, 0, 0, .2, .6, 1, 1.2, 1.1, .5, .8, 1.2, 1.3, 1.1, .8, .4, .5, .7, .6, .3, .1];
  const HSUM = HOURS.reduce((a, b) => a + b, 0);

  // One row per day × stream × project: the "events" the queries run over.
  const rows = [];
  const first = startOfDay(now) - 364 * DAY;
  for (let i = 0; i < 365; i++) {
    const day = first + i * DAY, dow = new Date(day).getDay();
    const ramp = Math.min(1, 0.15 + i / 260);
    const weekend = dow === 0 || dow === 6 ? 0.25 : 1;
    if (rnd() < 0.12 * (1.4 - ramp)) continue; // days off
    const today = i === 364;
    const dayTotal = (60e6 + rnd() * 340e6) * ramp * weekend * (rnd() < 0.06 ? 2.2 : 1) * (today ? 0.45 : 1);
    for (const s of STREAMS) {
      if (s.provider === "codex" && i < 120) continue;
      for (const [project, ps] of PROJECTS) {
        const tokens = Math.round(dayTotal * s.share * ps * (0.6 + rnd() * 0.8));
        if (tokens < 2e5) continue;
        const read = Math.round(tokens * s.cache), out = Math.round(tokens * 0.004), write = Math.round(tokens * 0.03);
        rows.push({ day, ...s, project, tokens, cache_read: read, output: out, cache_write: write,
          input: Math.max(0, tokens - read - out - write), cost: tokens / 1e6 * s.rate, messages: Math.max(1, Math.round(tokens / 95e3)) });
      }
    }
  }

  const match = (r, f) =>
    (!f.from || r.day + DAY > f.from) && (!f.to || r.day < f.to) &&
    (!f.provider || r.provider === f.provider) && (!f.device || r.device === f.device) &&
    (!f.project || r.project === f.project);
  const keyOf = (r, g) => g === "account" ? `${r.provider}:${r.account}` : g === "device" ? r.device : g === "model" ? r.model : g === "project" ? r.project : r.provider;
  const weekStart = d => { const x = new Date(d); x.setDate(x.getDate() - ((x.getDay() + 6) % 7)); return ymd(x); };

  function series(f, bucket, group) {
    const out = new Map();
    const add = (b, k, t, c) => { const id = b + "|" + k, p = out.get(id) || { bucket: b, key: k, tokens: 0, cost: 0 }; p.tokens += t; p.cost += c; out.set(id, p); };
    for (const r of rows) {
      if (!match(r, f)) continue;
      const d = new Date(r.day), k = keyOf(r, group);
      if (bucket === "hour") {
        HOURS.forEach((w, h) => {
          if (!w || r.day + h * HOUR > now) return;
          add(`${ymd(d)} ${pad(h)}:00`, k, Math.round(r.tokens * w / HSUM), r.cost * w / HSUM);
        });
      } else add(bucket === "week" ? weekStart(d) : bucket === "month" ? ymd(d).slice(0, 7) : ymd(d), k, r.tokens, r.cost);
    }
    return [...out.values()];
  }
  function totals(f) {
    const t = { tokens: 0, input: 0, output: 0, cache_read: 0, cache_write: 0, cost: 0, messages: 0, sessions: 0 };
    for (const r of rows) if (match(r, f)) for (const k of ["tokens", "input", "output", "cache_read", "cache_write", "cost", "messages"]) t[k] += r[k];
    t.sessions = Math.max(1, Math.round(t.messages / 48));
    return t;
  }
  function breakdown(f, by) {
    const m = new Map();
    for (const r of rows) {
      if (!match(r, f)) continue;
      const k = by === "account" ? `${r.provider}:${r.account}` : r[by];
      const g = m.get(k) || { key: k, tokens: 0, output: 0, cost: 0, messages: 0, sessions: 0, last: 0, providers: new Set() };
      g.tokens += r.tokens; g.output += r.output; g.cost += r.cost; g.messages += r.messages; g.last = Math.max(g.last, r.day + 17 * HOUR);
      g.providers.add(r.provider); m.set(k, g);
    }
    return [...m.values()].map(g => ({ ...g, last: Math.min(g.last, now), sessions: Math.max(1, Math.round(g.messages / 48)), providers: [...g.providers].join(",") }))
      .sort((a, b) => b.tokens - a.tokens);
  }
  function heatDays() {
    const m = new Map();
    for (const r of rows) { const k = ymd(new Date(r.day)), v = m.get(k) || { date: k, tokens: 0, messages: 0 }; v.tokens += r.tokens; v.messages += r.messages; m.set(k, v); }
    return [...m.values()];
  }
  function heatHours(f) {
    const g = Array.from({ length: 7 }, () => Array(24).fill(0));
    for (const r of rows) if (match(r, f)) { const d = (new Date(r.day).getDay() + 6) % 7; HOURS.forEach((w, h) => g[d][h] += Math.round(r.tokens * w / HSUM)); }
    return g;
  }

  // ---------------------------------------------------------------- limits, relative to now
  const at = ms => now + ms;
  const LIMITS = [
    ["claude", "main", "5h", "5-hour", 92, at(23 * 60e3), "pro plan"],
    ["claude", "main", "weekly", "Weekly", 64, at(2 * DAY + 5 * HOUR), "pro plan"],
    ["claude", "second", "5h", "5-hour", 41, at(3 * HOUR + 6 * 60e3), "pro plan"],
    ["claude", "second", "weekly", "Weekly", 38, at(4 * DAY + 9 * HOUR), "pro plan"],
    ["codex", "codex", "5h", "5-hour", 12, at(4 * HOUR + 40 * 60e3), "plus plan"],
    ["codex", "codex", "weekly", "Weekly", 100, at(1 * HOUR + 15 * 60e3), "plus plan"],
    ["copilot", "copilot", "premium", "Premium", 18, at(11 * DAY), "84 / 300 used · individual"],
    ["opencode", "opencode", "5h", "5-hour", 57, at(2 * HOUR + 50 * 60e3), "go plan"],
  ].map(([provider, account, key, label, used, resets_at, detail]) => ({
    id: `${provider}:${account}:${key}`, provider, account, key, label, used_percent: used, resets_at,
    resets_in: null, detail, visible: true, error: null,
  }));

  function snapshot() {
    const sum = f => { const t = totals(f); return { tokens: t.tokens, cost: t.cost }; };
    const today = startOfDay(now);
    const byP = {};
    rows.filter(r => r.day >= today).forEach(r => byP[r.provider] = (byP[r.provider] || 0) + r.tokens);
    return {
      generated_at: now, device: "Desktop", today: sum({ from: today }), week: sum({ from: today - 6 * DAY }),
      month: sum({ from: today - 29 * DAY }), all_time: sum({}), headline_period: "today", headline: sum({ from: today }),
      today_by_provider: Object.entries(byP).map(([provider, tokens]) => ({ provider, tokens })),
      spark14: Array.from({ length: 14 }, (_, i) => totals({ from: today - (13 - i) * DAY, to: today - (12 - i) * DAY }).tokens),
      limits: LIMITS, renewals: [], menubar_text: "",
    };
  }

  // ---------------------------------------------------------------- sessions
  const TITLES = [
    "Fix the flaky login test on CI", "Add dark mode to the settings page", "Refactor the payment webhook handler",
    "Why is the production build three times slower?", "Write a migration for user preferences", "Move the charts to canvas",
    "Address the review comments on the upload PR", "Explain this regex and make it readable", "Set up the release workflow",
    "Speed up image uploads", "Add retries to the email queue", "Clean up unused feature flags", "Draft the changelog for 2.4",
    "Paginate the admin user list", "Track down the memory leak in the worker",
  ];
  const BRANCHES = ["main", "fix/login-flake", "feat/dark-mode", "refactor/webhooks", "perf/build", "feat/uploads", "chore/flags"];
  const SESSIONS = TITLES.map((title, i) => {
    const s = STREAMS[[0, 0, 2, 1, 0, 2, 1, 3, 0, 2, 4, 1, 5, 0, 2][i]];
    const end = now - (i * 5.3 + rnd() * 3) * HOUR, len = (12 + rnd() * 70) * 60e3, tokens = Math.round((4e6 + rnd() * 60e6) * (i === 0 ? 1.6 : 1));
    const read = Math.round(tokens * s.cache), out = Math.round(tokens * 0.005), write = Math.round(tokens * 0.03);
    return {
      title, branch: BRANCHES[i % BRANCHES.length], models: s.model, provider: s.provider, account: s.account, device: s.device,
      session_id: `demo-${i}`, project: PROJECTS[i % PROJECTS.length][0], model: s.model, start: end - len, end,
      messages: Math.round(tokens / 9e5), input: tokens - read - out - write, output: out, cache_read: read, cache_write: write,
      tokens, cost: tokens / 1e6 * s.rate, gen_ms: Math.round(len * 0.35), tok_per_s: 40 + rnd() * 90, tok_per_min: null,
    };
  });
  function calls(id) {
    const s = SESSIONS.find(x => x.session_id === id); if (!s) return [];
    const n = Math.max(6, Math.min(80, s.messages));
    return Array.from({ length: n }, (_, i) => {
      const total = Math.round(s.tokens / n * (0.4 + rnd() * 1.2)), output = Math.round(total * 0.006);
      return { ts: s.start + (s.end - s.start) * i / n, model: s.model, input: Math.round(total * 0.05), output,
        cache_read: Math.round(total * 0.9), cache_write: Math.round(total * 0.04), total, cost: total / 1e6 * 0.5,
        duration_ms: Math.round(1500 + rnd() * 9000) };
    });
  }

  // ---------------------------------------------------------------- the backend stand-in
  const CONFIG = {
    device_id: "demo", device_name: "Desktop", sync_dir: null,
    claude_accounts: [{ label: "main", dir: "~/.claude" }, { label: "second", dir: "~/.claude-second" }], codex_accounts: [],
    codex_home: null, copilot_home: null, opencode_db: null, copilot_token_command: null,
    menubar: { total_period: "today", limits: true }, subscriptions: [], pricing_overrides: {}, fetch_limits: true,
    notifications: { enabled: true, threshold: 90, resets: true, reset_min_used: 20 },
    disabled_providers: [], ignored_claude_dirs: [], show_in_dock: true, show_in_menubar: false,
  };
  const delay = v => new Promise(r => setTimeout(() => r(v), 60));
  async function invoke(cmd, a = {}) {
    const f = a.filter || {};
    switch (cmd) {
      case "dashboard": return delay({
        totals: totals(f), series: series(f, a.bucket, a.group), heat_days: heatDays(), heat_hours: heatHours(f),
        projects: breakdown(f, "project"), models: breakdown(f, "model"), accounts: breakdown(f, "account"),
        devices: [{ id: "pc", name: "Desktop", synced_at: now }, { id: "mac", name: "MacBook", synced_at: now - 4 * 60e3 }],
        first_event: rows[0]?.day ?? now,
      });
      case "snapshot": return delay(snapshot());
      case "sessions": {
        const q = (f.search || "").toLowerCase();
        return delay(SESSIONS.filter(s => (!f.provider || s.provider === f.provider) && (!q || s.title.toLowerCase().includes(q))));
      }
      case "session_calls": return delay(calls(a.sessionId || a.session_id));
      case "get_config": return delay(CONFIG);
      case "app_info": return delay({ version: "demo", data_dir: "", db_size: 0 });
      case "lan_status": return delay({ name: "Desktop", nearby: [], peers: [], incoming: [], outgoing: [] });
      case "repo_stars": return delay(null);
      case "manual_list": case "providers": case "detect_accounts": case "repo_contributors": return delay([]);
      case "check_update": return delay({ error: null });
      default: return delay(null);
    }
  }
  const noop = async () => {};
  const win = { startDragging: noop, minimize: noop, toggleMaximize: noop, close: noop, hide: noop };
  window.__TAURI__ = {
    core: { invoke },
    event: { listen: async () => () => {} },
    window: { getCurrentWindow: () => win },
    opener: { openUrl: async u => window.open(u, "_blank", "noopener") },
  };

  // The page around the app can switch pages and periods.
  window.addEventListener("message", e => {
    if (e.origin !== location.origin || !e.data || typeof e.data !== "object") return;
    const { page, range } = e.data;
    if (page) document.querySelector(`#nav button[data-page="${page}"]`)?.click();
    if (range) document.querySelector(`#range button[data-r="${range}"]`)?.click();
  });
  // Pages that only make sense on your own machine stay out of the demo.
  document.addEventListener("DOMContentLoaded", () => {
    const start = location.hash.slice(1);
    if (start) document.querySelector(`#nav button[data-page="${start}"]`)?.click();
    for (const p of ["providers", "settings", "about"]) {
      const b = document.querySelector(`#nav button[data-page="${p}"]`);
      if (b) { b.disabled = true; b.title = "Not in the demo"; }
    }
  });
})();
