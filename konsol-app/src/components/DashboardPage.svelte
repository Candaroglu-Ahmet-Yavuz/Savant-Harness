<script lang="ts">
  import { onMount } from "svelte";
  import { consoleState, readUsage, importUsage, type UsageRecord } from "../lib/store.svelte";
  import Select from "./Select.svelte";
  import { saveDownload } from "../lib/backend";
  import { effortLabel, type Effort } from "../lib/catalog";

  // ---------- Veri ----------
  let records: UsageRecord[] = $state(readUsage());
  const theme = $derived(consoleState.theme);

  onMount(() => {
    const onStorage = (e: StorageEvent) => {
      if (e.key === "savant-harness-usage") records = readUsage();
    };
    window.addEventListener("storage", onStorage);
    const id = setInterval(() => (records = readUsage()), 5000);
    return () => { window.removeEventListener("storage", onStorage); clearInterval(id); };
  });

  // ---------- Biçim ----------
  const nf = new Intl.NumberFormat("en-US");
  const fmt = (n: number) => nf.format(Math.round(n));
  const short = (n: number) => (n >= 1e6 ? `${(n / 1e6).toFixed(1)}M` : n >= 1e3 ? `${(n / 1e3).toFixed(1)}K` : fmt(n));
  const mins = (ms: number) => (ms < 60_000 ? `${Math.round(ms / 1000)}s` : ms < 3_600_000 ? `${fmt(ms / 60_000)}m` : `${(ms / 3_600_000).toFixed(1)}h`);
  const effortName = (e?: string) => (e ? effortLabel(e as Effort) : "—");
  const tok = (r: UsageRecord) => r.tokIn + r.tokOut + r.tokReason;
  const DAY = 86_400_000;
  const sod = (ts: number) => { const d = new Date(ts); d.setHours(0, 0, 0, 0); return d.getTime(); };
  const SHADES = ["var(--text)", "#9a9a9a", "#6e6e6e", "#c4c4c4", "#4a4a4a", "#b0b0b0", "#808080", "#d8d8d8", "#5c5c5c", "#a6a6a6", "#3a3a3a", "#cfcfcf"];

  // ---------- Filtre ----------
  let range: 7 | 30 | 90 | 0 = $state(30);
  let areaF = $state<"all" | "chat" | "work">("all");
  let modelF = $state("all");
  // Every profile, used or not, plus anything only the records know about.
  // The model list follows the Area filter: Chat shows only Chat models, Work only Work models.
  const models = $derived([...new Set([
    ...(areaF !== "work" ? consoleState.profiles.chat.map((p) => p.id) : []),
    ...(areaF !== "chat" ? consoleState.profiles.work.map((p) => p.id) : []),
    ...records.filter((r) => areaF === "all" || r.area === areaF).map((r) => r.model),
  ])].sort());
  // A model picked earlier that is not in the new list goes back to "All models".
  $effect(() => { if (modelF !== "all" && !models.includes(modelF)) modelF = "all"; });
  const view = $derived(records.filter((r) =>
    (range === 0 || r.at >= sod(Date.now()) - (range - 1) * DAY) &&
    (areaF === "all" || r.area === areaF) &&
    (modelF === "all" || r.model === modelF)));

  // ---------- KPI ----------
  const kTok = $derived(view.reduce((n, r) => n + tok(r), 0));
  const kIn = $derived(view.reduce((n, r) => n + r.tokIn, 0));
  const kOut = $derived(view.reduce((n, r) => n + r.tokOut, 0));
  const kCache = $derived(view.reduce((n, r) => n + r.tokCache, 0));
  const kActive = $derived(view.reduce((n, r) => n + r.activeMs, 0));
  const kAvg = $derived(view.length ? view.reduce((n, r) => n + r.ms, 0) / view.length : 0);
  const kDays = $derived(new Set(view.map((r) => sod(r.at))).size);

  function group(key: (r: UsageRecord) => string) {
    const m = new Map<string, { name: string; calls: number; tokens: number; tin: number; tout: number; active: number; ms: number; last: number }>();
    for (const r of view) {
      const name = key(r) || "—";
      const g = m.get(name) ?? { name, calls: 0, tokens: 0, tin: 0, tout: 0, active: 0, ms: 0, last: 0 };
      g.calls++; g.tokens += tok(r); g.tin += r.tokIn; g.tout += r.tokOut; g.active += r.activeMs; g.ms += r.ms; g.last = Math.max(g.last, r.at);
      m.set(name, g);
    }
    return [...m.values()].sort((a, b) => b.tokens - a.tokens);
  }
  const byModel = $derived(group((r) => r.model));
  // Project names are shown as neutral labels (Project A, B, ...) so no private name appears on screen or in the CSV.
  const KEEP = new Set(["No project", "imported", "demo", "—"]);
  const projectLabels = $derived(new Map(
    [...new Set(records.map((r) => r.project))].filter((n) => !KEEP.has(n)).sort().map((n, i) => [n, `Project ${String.fromCharCode(65 + (i % 26))}${i >= 26 ? Math.floor(i / 26) : ""}`] as [string, string]),
  ));
  const projLabel = (n: string) => projectLabels.get(n) ?? n;
  const byProject = $derived(group((r) => projLabel(r.project)));
  const byEffort = $derived(group((r) => effortName(r.effort)));
  const byArea = $derived(group((r) => (r.area === "work" ? "Work" : "Chat")));
  const topModel = $derived(byModel[0]?.name ?? "—");
  // The table lists the unused profiles too, under the used ones.
  const modelRows = $derived([
    ...byModel,
    ...models
      .filter((name) => (modelF === "all" || name === modelF) && !byModel.some((g) => g.name === name))
      .filter((name) => areaF === "all" || consoleState.profiles[areaF].some((p) => p.id === name))
      .map((name) => ({ name, calls: 0, tokens: 0, tin: 0, tout: 0, active: 0, ms: 0, last: 0 })),
  ]);

  // ---------- Günlük yığılmış çubuk ----------
  const days = $derived.by(() => {
    const n = range === 0 ? Math.max(14, Math.min(90, Math.ceil((Date.now() - (records[0]?.at ?? Date.now())) / DAY) + 1)) : range;
    const s = sod(Date.now());
    return Array.from({ length: n }, (_, i) => {
      const from = s - (n - 1 - i) * DAY, to = from + DAY;
      const rs = view.filter((r) => r.at >= from && r.at < to);
      return { from, tin: rs.reduce((a, r) => a + r.tokIn, 0), tout: rs.reduce((a, r) => a + r.tokOut, 0), treas: rs.reduce((a, r) => a + r.tokReason, 0), calls: rs.length };
    });
  });
  const maxDay = $derived(Math.max(1, ...days.map((d) => d.tin + d.tout + d.treas)));
  const W = 760, H = 220, PADL = 44, PADB = 22;

  // ---------- Halka (model payı) ----------
  const donut = $derived.by(() => {
    const total = byModel.reduce((n, g) => n + g.tokens, 0) || 1;
    let acc = 0;
    return byModel.slice(0, 12).map((g, i) => {
      const a0 = (acc / total) * Math.PI * 2; acc += g.tokens;
      const a1 = (acc / total) * Math.PI * 2;
      const large = a1 - a0 > Math.PI ? 1 : 0;
      const R = 80, r = 52, cx = 90, cy = 90;
      const p = (a: number, rad: number) => `${cx + rad * Math.sin(a)},${cy - rad * Math.cos(a)}`;
      const d = a1 - a0 >= Math.PI * 2 - 1e-6
        ? `M${cx},${cy - R} A${R},${R} 0 1 1 ${cx - 0.01},${cy - R} L${cx - 0.01},${cy - r} A${r},${r} 0 1 0 ${cx},${cy - r} Z`
        : `M${p(a0, R)} A${R},${R} 0 ${large} 1 ${p(a1, R)} L${p(a1, r)} A${r},${r} 0 ${large} 0 ${p(a0, r)} Z`;
      return { ...g, d, color: SHADES[i % SHADES.length], pct: (g.tokens / total) * 100 };
    });
  });

  // ---------- Isı haritası (gün × saat) ----------
  const WD = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  const heat = $derived.by(() => {
    const g = Array.from({ length: 7 }, () => Array(24).fill(0) as number[]);
    for (const r of view) { const d = new Date(r.at); g[(d.getDay() + 6) % 7][d.getHours()] += tok(r); }
    return g;
  });
  const heatMax = $derived(Math.max(1, ...heat.flat()));

  // ---------- Tablo ----------
  type Col = "at" | "model" | "effort" | "area" | "project" | "tokIn" | "tokOut" | "tokReason" | "tokCache" | "ms";
  let sortCol: Col = $state("at");
  let sortDir: 1 | -1 = $state(-1);
  let q = $state("");
  let page = $state(0);
  const PAGE = 50;
  const rows = $derived.by(() => {
    const s = q.trim().toLowerCase();
    const list = s ? view.filter((r) => `${r.model} ${effortName(r.effort)} ${projLabel(r.project)} ${r.area}`.toLowerCase().includes(s)) : [...view];
    list.sort((a, b) => {
      // Effort sorts by strength (Low, High, Max), not by its stored name.
      const value = (r: UsageRecord) => (sortCol === "effort" ? ["Light", "Medium", "High"].indexOf(r.effort ?? "") : (r as unknown as Record<string, unknown>)[sortCol] ?? "");
      const x = value(a), y = value(b);
      return (x > y ? 1 : x < y ? -1 : 0) * sortDir;
    });
    return list;
  });
  const pages = $derived(Math.max(1, Math.ceil(rows.length / PAGE)));
  $effect(() => { if (page >= pages) page = pages - 1; });
  function sortBy(c: Col) { if (sortCol === c) sortDir = sortDir === 1 ? -1 : 1; else { sortCol = c; sortDir = c === "at" ? -1 : 1; } }
  let importNote = $state("");
  async function importFile(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    try {
      const added = importUsage(JSON.parse(await file.text()));
      records = readUsage();
      importNote = `${fmt(added)} records added`;
    } catch {
      importNote = "Not a usage file";
    }
    input.value = "";
  }
  function exportCsv() {
    const head = ["time", "model", "effort", "area", "project", "input", "output", "reasoning", "cache", "duration_ms", "active_ms"];
    const lines = rows.map((r) => [new Date(r.at).toISOString(), r.model, r.effort ? effortName(r.effort) : "", r.area, projLabel(r.project), r.tokIn, r.tokOut, r.tokReason, r.tokCache, r.ms, r.activeMs].map((v) => `"${String(v).replace(/"/g, '""')}"`).join(","));
    pendingCsv = [head.join(","), ...lines].join("\n");
    saveDir = saveDir || "~/Downloads";
    saveOpen = true;
  }
  let pendingCsv = "";
  let saveOpen = $state(false);
  let saveDir = $state("~/Downloads");
  async function saveHere(dir: string) {
    try {
      const path = await saveDownload(dir, "savant-harness-usage.csv", pendingCsv);
      importNote = `Saved: ${path}`;
      saveOpen = false;
    } catch (e) {
      importNote = e instanceof Error ? e.message : String(e);
    }
  }
  const COLS: { c: Col; label: string; num?: boolean }[] = [
    { c: "at", label: "Time" }, { c: "model", label: "Model" }, { c: "effort", label: "Effort" }, { c: "area", label: "Area" },
    { c: "project", label: "Project" }, { c: "tokIn", label: "Input", num: true }, { c: "tokOut", label: "Output", num: true },
    { c: "tokReason", label: "Reasoning", num: true }, { c: "tokCache", label: "Cache", num: true }, { c: "ms", label: "Duration", num: true },
  ];
</script>

<div class="dp">
  <header class="dp-head">
    <div class="dp-title">
      <img src={theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"} alt="" />
      <div><h1>Dashboard</h1><p>Savant-Harness usage analytics</p></div>
    </div>
    <div class="dp-filters">
      <div class="seg">
        {#each [[7, "7d"], [30, "30d"], [90, "90d"], [0, "All"]] as [v, l] (v)}
          <button type="button" class:on={range === v} onclick={() => (range = v as 7 | 30 | 90 | 0)}>{l}</button>
        {/each}
      </div>
      <Select bind:value={areaF} label="Area" options={[{ value: "all", label: "All areas" }, { value: "chat", label: "Chat" }, { value: "work", label: "Work" }]} />
      <Select bind:value={modelF} label="Model" options={[{ value: "all", label: "All models" }, ...models.map((m) => ({ value: m, label: m }))]} />
    </div>
  </header>

  <section class="kpis">
    <div class="kpi"><span>Total tokens</span><b>{short(kTok)}</b><small>in {short(kIn)} · out {short(kOut)}</small></div>
    <div class="kpi"><span>Requests</span><b>{fmt(view.length)}</b><small>{kDays} active {kDays === 1 ? "day" : "days"}</small></div>
    <div class="kpi"><span>Active time</span><b>{mins(kActive)}</b><small>gap ≤ 5m between requests</small></div>
    <div class="kpi"><span>Avg response</span><b>{view.length ? mins(kAvg) : "—"}</b><small>per request</small></div>
    <div class="kpi"><span>Cache read</span><b>{short(kCache)}</b><small>tokens</small></div>
    <div class="kpi"><span>Top model</span><b class="sm">{topModel}</b><small>{byModel[0] ? `${fmt(byModel[0].calls)} ${byModel[0].calls === 1 ? "request" : "requests"}` : "—"}</small></div>
  </section>

  <section class="card wide">
    <div class="card-h"><h2>Daily tokens</h2><div class="legend"><i style="background:var(--text)"></i>Input <i style="background:#8a8a8a"></i>Output <i style="background:#4a4a4a"></i>Reasoning</div></div>
    <svg viewBox="0 -10 {W + 16} {H + 10}" class="chart" role="img" aria-label="Daily tokens chart">
      {#each [0, 0.25, 0.5, 0.75, 1] as g (g)}
        <line x1={PADL} x2={W} y1={(H - PADB) * (1 - g)} y2={(H - PADB) * (1 - g)} class="grid" />
        <text x={PADL - 6} y={(H - PADB) * (1 - g) + 4} class="axis" text-anchor="end">{short(maxDay * g)}</text>
      {/each}
      {#each days as d, i (d.from)}
        {@const bw = (W - PADL) / days.length}
        {@const x = PADL + i * bw + bw * 0.15}
        {@const w = bw * 0.7}
        {@const sc = (H - PADB) / maxDay}
        <g>
          <title>{new Date(d.from).toLocaleDateString("en-US")} · in {fmt(d.tin)} · out {fmt(d.tout)} · reasoning {fmt(d.treas)} · {d.calls} {d.calls === 1 ? "request" : "requests"}</title>
          <rect {x} width={w} y={H - PADB - d.tin * sc} height={d.tin * sc} fill="var(--text)" />
          <rect {x} width={w} y={H - PADB - (d.tin + d.tout) * sc} height={d.tout * sc} fill="#8a8a8a" />
          <rect {x} width={w} y={H - PADB - (d.tin + d.tout + d.treas) * sc} height={d.treas * sc} fill="#4a4a4a" />
          {#if (days.length - 1 - i) % Math.ceil(days.length / 10) === 0}
            <text x={x + w / 2} y={H - 6} class="axis" text-anchor="middle">{new Date(d.from).toLocaleDateString("en-US", { month: "2-digit", day: "2-digit" })}</text>
          {/if}
        </g>
      {/each}
    </svg>
  </section>

  <div class="row">
    <section class="card">
      <div class="card-h"><h2>Model share</h2></div>
      {#if donut.length === 0}<p class="empty">No usage yet.</p>{:else}
        <div class="donut-wrap">
          <svg viewBox="0 0 180 180" class="donut" role="img" aria-label="Model share">
            {#each donut as s (s.name)}<path d={s.d} fill={s.color}><title>{s.name}: {s.pct.toFixed(1)}%</title></path>{/each}
            <text x="90" y="86" text-anchor="middle" class="donut-n">{short(kTok)}</text>
            <text x="90" y="104" text-anchor="middle" class="axis">tokens</text>
          </svg>
          <ul class="dlegend">
            {#each donut as s (s.name)}<li><i style="background:{s.color}"></i><span>{s.name}</span><b>{s.pct.toFixed(1)}%</b></li>{/each}
          </ul>
        </div>
      {/if}
    </section>

    <section class="card">
      <div class="card-h"><h2>Effort & area</h2></div>
      {#if view.length === 0}<p class="empty">No usage yet.</p>{:else}
        {#each [{ title: "Effort", list: byEffort }, { title: "Area", list: byArea }] as sec (sec.title)}
          <h3 class="sub">{sec.title}</h3>
          {#each sec.list as g (g.name)}
            {@const max = Math.max(1, ...sec.list.map((x) => x.calls))}
            <div class="hbar"><span>{g.name}</span><div><i style="width:{(g.calls / max) * 100}%"></i></div><b>{fmt(g.calls)}</b></div>
          {/each}
        {/each}
      {/if}
    </section>

    <section class="card">
      <div class="card-h"><h2>Hour × day</h2></div>
      <div class="heat">
        <span></span>{#each Array(24) as _, h (h)}<span class="hh">{h % 3 === 0 ? h : ""}</span>{/each}
        {#each heat as row, d (d)}
          <span class="hd">{WD[d]}</span>
          {#each row as v, h (h)}<i style="opacity:{v ? 0.15 + (v / heatMax) * 0.85 : 0.06}" title="{WD[d]} {h}:00 · {fmt(v)} tokens"></i>{/each}
        {/each}
      </div>
    </section>
  </div>

  <div class="row two">
    <section class="card">
      <div class="card-h"><h2>Models</h2></div>
      <table class="tbl">
        <thead><tr><th>Model</th><th class="n">Requests</th><th class="n">Input</th><th class="n">Output</th><th class="n">Total</th><th class="n">Avg resp.</th><th class="n">Active</th></tr></thead>
        <tbody>
          {#each modelRows as g (g.name)}<tr><td>{g.name}</td><td class="n">{fmt(g.calls)}</td><td class="n">{fmt(g.tin)}</td><td class="n">{fmt(g.tout)}</td><td class="n">{fmt(g.tokens)}</td><td class="n">{g.calls ? mins(g.ms / g.calls) : "—"}</td><td class="n">{mins(g.active)}</td></tr>{/each}
          {#if modelRows.length === 0}<tr><td colspan="7" class="empty">No usage yet.</td></tr>{/if}
        </tbody>
      </table>
    </section>
    <section class="card">
      <div class="card-h"><h2>Projects</h2></div>
      <table class="tbl">
        <thead><tr><th>Project</th><th class="n">Active</th><th class="n">Requests</th><th class="n">Tokens</th><th class="n">Last</th></tr></thead>
        <tbody>
          {#each byProject as g (g.name)}<tr><td>{g.name}</td><td class="n">{mins(g.active)}</td><td class="n">{fmt(g.calls)}</td><td class="n">{fmt(g.tokens)}</td><td class="n">{new Date(g.last).toLocaleDateString("en-US")}</td></tr>{/each}
          {#if byProject.length === 0}<tr><td colspan="5" class="empty">No usage yet.</td></tr>{/if}
        </tbody>
      </table>
    </section>
  </div>

  <section class="card wide">
    <div class="card-h">
      <h2>Records <small>{fmt(rows.length)} {rows.length === 1 ? "row" : "rows"}</small></h2>
      <div class="tools">
        <input type="search" placeholder="Search model, effort, project…" bind:value={q} oninput={() => (page = 0)} />
        <label class="imp">Import<input type="file" accept="application/json,.json" onchange={importFile} hidden /></label>
        {#if importNote}<small>{importNote}</small>{/if}
        <button type="button" onclick={exportCsv} disabled={!rows.length}>Export CSV</button>
        {#if saveOpen}
          <div class="savebox">
            <span>Save to:</span>
            {#each ["~/Downloads", "~/Desktop", "~/Documents"] as place (place)}
              <button type="button" onclick={() => saveHere(place)}>{place.slice(2)}</button>
            {/each}
            <input type="text" bind:value={saveDir} placeholder="~/folder" onkeydown={(e) => e.key === "Enter" && saveHere(saveDir)} />
            <button type="button" onclick={() => saveHere(saveDir)}>Save</button>
            <button type="button" onclick={() => (saveOpen = false)}>Cancel</button>
          </div>
        {/if}
      </div>
    </div>
    <div class="tbl-scroll">
      <table class="tbl data">
        <thead><tr>{#each COLS as col (col.c)}<th class:n={col.num}><button type="button" onclick={() => sortBy(col.c)}>{col.label}{sortCol === col.c ? (sortDir === 1 ? " ▲" : " ▼") : ""}</button></th>{/each}</tr></thead>
        <tbody>
          {#each rows.slice(page * PAGE, page * PAGE + PAGE) as r, i (`${r.at}-${r.model}-${i}`)}
            <tr>
              <td>{new Date(r.at).toLocaleString("en-US", { month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit" })}</td>
              <td>{r.model}</td><td>{effortName(r.effort)}</td><td>{r.area === "work" ? "Work" : "Chat"}</td><td>{projLabel(r.project)}</td>
              <td class="n">{fmt(r.tokIn)}</td><td class="n">{fmt(r.tokOut)}</td><td class="n">{fmt(r.tokReason)}</td><td class="n">{fmt(r.tokCache)}</td><td class="n">{mins(r.ms)}</td>
            </tr>
          {/each}
          {#if rows.length === 0}<tr><td colspan="10" class="empty">No records yet. Rows will appear as you chat.</td></tr>{/if}
        </tbody>
      </table>
    </div>
    {#if pages > 1}
      <div class="pager"><button type="button" disabled={page === 0} onclick={() => page--}>‹</button><span>{page + 1} / {pages}</span><button type="button" disabled={page >= pages - 1} onclick={() => page++}>›</button></div>
    {/if}
  </section>

  <p class="foot">{consoleState.engineConnected ? "Token counts come from the engine; records made without it are estimates (~4 characters = 1 token)." : "Token counts are estimates (~4 characters = 1 token) until the engine is connected."} Data is stored locally and refreshes every 5 seconds.</p>
</div>

<style>
  .dp { min-height: 100%; background: var(--bg); color: var(--text); padding: 22px 26px 30px; display: grid; gap: 16px; align-content: start; }
  .dp-head { display: flex; justify-content: space-between; align-items: center; gap: 16px; flex-wrap: wrap; }
  .dp-title { display: flex; align-items: center; gap: 12px; }
  .dp-title img { width: 40px; height: 40px; }
  .dp-title h1 { font-size: 20px; font-weight: 700; }
  .dp-title p { font-size: 12px; color: var(--muted); }
  .dp-filters { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .seg { display: flex; background: var(--surface); border: 1px solid var(--border); border-radius: 9px; padding: 2px; }
  .seg button { border: 0; background: transparent; color: var(--muted); font-size: 12px; padding: 5px 10px; border-radius: 7px; cursor: pointer; }
  .seg button.on { background: var(--text); color: var(--bg); }
  .tools input { height: 30px; background: var(--surface); color: var(--text); border: 1px solid var(--border); border-radius: 8px; padding: 0 8px; font-size: 12px; }
  .kpis { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 10px; }
  .kpi { background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 12px 14px; display: grid; gap: 3px; min-width: 0; }
  .kpi span, .kpi small { font-size: 11px; color: var(--muted); }
  .kpi b { font-size: 22px; font-weight: 700; font-variant-numeric: tabular-nums; }
  .kpi b.sm { font-size: 14px; overflow-wrap: anywhere; }
  .card { background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 14px 16px; min-width: 0; }
  .card-h { display: flex; justify-content: space-between; align-items: center; gap: 10px; margin-bottom: 10px; flex-wrap: wrap; }
  .card-h h2 { font-size: 13px; font-weight: 700; }
  .card-h h2 small { font-weight: 400; color: var(--muted); margin-left: 6px; }
  .legend { font-size: 11px; color: var(--muted); display: flex; align-items: center; gap: 6px; }
  .legend i { display: inline-block; width: 10px; height: 10px; border-radius: 2px; margin-left: 6px; }
  .chart { width: 100%; height: auto; display: block; }
  .chart .grid { stroke: var(--border); stroke-width: 1; }
  .axis { fill: var(--muted); font-size: 10px; }
  .row { display: grid; grid-template-columns: 1.1fr 1fr 1.2fr; gap: 12px; }
  .row.two { grid-template-columns: 1fr 1fr; }
  .donut-wrap { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; justify-content: center; }
  .donut { width: 170px; flex: none; }
  .donut-n { fill: var(--text); font-size: 18px; font-weight: 700; }
  .dlegend { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; font-size: 11.5px; min-width: 150px; flex: 1; }
  .dlegend li { display: grid; grid-template-columns: 10px 1fr auto; gap: 6px; align-items: center; }
  .dlegend i { width: 10px; height: 10px; border-radius: 2px; }
  .dlegend span { white-space: nowrap; }
  .sub { font-size: 11px; color: var(--muted); font-weight: 700; margin: 6px 0 6px; text-transform: uppercase; letter-spacing: .05em; }
  .hbar { display: grid; grid-template-columns: 70px 1fr 40px; gap: 8px; align-items: center; font-size: 12px; margin-bottom: 5px; }
  .hbar div { height: 8px; background: var(--border); border-radius: 4px; overflow: hidden; }
  .hbar i { display: block; height: 100%; background: var(--text); }
  .hbar b { text-align: right; font-weight: 600; }
  .heat { display: grid; grid-template-columns: 28px repeat(24, 1fr); gap: 2px; font-size: 9.5px; color: var(--muted); }
  .heat i { aspect-ratio: 1; border-radius: 2px; background: var(--text); }
  .heat .hh { text-align: center; }
  .heat .hd { align-self: center; }
  .tbl { width: 100%; border-collapse: collapse; font-size: 12px; }
  .tbl th { text-align: left; font-size: 11px; color: var(--muted); font-weight: 600; padding: 6px 8px; border-bottom: 1px solid var(--border); white-space: nowrap; }
  .tbl th button { all: unset; cursor: pointer; }
  .tbl td { padding: 6px 8px; border-bottom: 1px solid var(--border); white-space: nowrap; }
  .tbl .n { text-align: right; font-variant-numeric: tabular-nums; }
  .tbl tbody tr:hover td { background: var(--bg); }
  .tbl-scroll { overflow: auto; max-height: 420px; }
  .data thead th { position: sticky; top: 0; background: var(--surface); }
  .tools { display: flex; gap: 6px; }
  .tools input { width: 220px; }
  .tools button, .pager button { height: 30px; padding: 0 10px; border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
  .tools label.imp { height: 30px; padding: 0 10px; border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
  .tools .savebox { display: inline-flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .tools .savebox input { width: 160px; }
  .tools label.imp { display: inline-flex; align-items: center; cursor: pointer; }
  .tools button:disabled, .pager button:disabled { opacity: .4; cursor: default; }
  .pager { display: flex; justify-content: flex-end; align-items: center; gap: 8px; margin-top: 8px; font-size: 12px; }
  .empty { color: var(--muted); font-size: 12px; text-align: center; padding: 14px; }
  .foot { font-size: 11px; color: var(--muted); }
  @media (max-width: 1100px) { .kpis { grid-template-columns: repeat(3, 1fr); } .row, .row.two { grid-template-columns: 1fr; } }
</style>
