<script lang="ts">
  import { onMount } from "svelte";
  import { consoleState, readUsage, type UsageRecord } from "../lib/store.svelte";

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

  // ---------- Formatting ----------
  const LOC = "en-US";
  const nf = new Intl.NumberFormat(LOC);
  const fmt = (n: number) => nf.format(Math.round(n));
  const mins = (ms: number) => (ms < 60_000 ? `${Math.round(ms / 1000)} s` : ms < 3_600_000 ? `${fmt(ms / 60_000)} min` : `${(ms / 3_600_000).toFixed(1)} h`);
  const tok = (r: UsageRecord) => r.tokIn + r.tokOut + r.tokReason;
  const dkey = (d: Date) => `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`;
  const WD = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  const HOURS = Array.from({ length: 24 }, (_, h) => h);
  const hh = (h: number) => `${String(h).padStart(2, "0")}:00`;
  const hhmm = (ts: number) => new Date(ts).toLocaleTimeString(LOC, { hour: "2-digit", minute: "2-digit", hour12: false });
  const same = (a: Date, b: Date) => a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
  const startOfDay = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate());
  const startOfWeek = (d: Date) => { const s = startOfDay(d); s.setDate(s.getDate() - ((s.getDay() + 6) % 7)); return s; };
  const addDays = (d: Date, n: number) => { const x = new Date(d); x.setDate(x.getDate() + n); return x; };

  // ---------- State ----------
  type Mode = "day" | "week" | "month";
  let mode: Mode = $state("day");
  const today = startOfDay(new Date());
  let sel: Date = $state(today);

  // ---------- Indexes ----------
  const byDay = $derived.by(() => {
    const m = new Map<string, UsageRecord[]>();
    for (const r of records) { const k = dkey(new Date(r.at)); (m.get(k) ?? m.set(k, []).get(k)!).push(r); }
    return m;
  });
  type HourCell = { active: number; tokens: number; calls: number; projects: Map<string, number>; models: Set<string> };
  function hourCells(day: Date): HourCell[] {
    const out: HourCell[] = HOURS.map(() => ({ active: 0, tokens: 0, calls: 0, projects: new Map(), models: new Set() }));
    for (const r of byDay.get(dkey(day)) ?? []) {
      const c = out[new Date(r.at).getHours()];
      c.active += r.activeMs; c.tokens += tok(r); c.calls++;
      c.projects.set(r.project, (c.projects.get(r.project) ?? 0) + r.activeMs);
      c.models.add(r.model);
    }
    return out;
  }
  function summarize(rs: UsageRecord[]) {
    const m = new Map<string, { name: string; active: number; tokens: number; calls: number; models: Set<string>; first: number; last: number }>();
    for (const r of rs) {
      const g = m.get(r.project) ?? { name: r.project, active: 0, tokens: 0, calls: 0, models: new Set<string>(), first: r.at, last: r.at };
      g.active += r.activeMs; g.tokens += tok(r); g.calls++; g.models.add(r.model); g.first = Math.min(g.first, r.at); g.last = Math.max(g.last, r.at);
      m.set(r.project, g);
    }
    return [...m.values()].sort((a, b) => b.active - a.active);
  }

  // ---------- Range for current view ----------
  const range = $derived.by(() => {
    if (mode === "day") return { from: sel, to: addDays(sel, 1) };
    if (mode === "week") { const s = startOfWeek(sel); return { from: s, to: addDays(s, 7) }; }
    return { from: new Date(sel.getFullYear(), sel.getMonth(), 1), to: new Date(sel.getFullYear(), sel.getMonth() + 1, 1) };
  });
  const rangeRecs = $derived(records.filter((r) => r.at >= range.from.getTime() && r.at < range.to.getTime()));
  const totActive = $derived(rangeRecs.reduce((a, r) => a + r.activeMs, 0));
  const totTok = $derived(rangeRecs.reduce((a, r) => a + tok(r), 0));
  const activeDays = $derived(new Set(rangeRecs.map((r) => dkey(new Date(r.at)))).size);
  const projects = $derived(summarize(rangeRecs));

  const title = $derived.by(() => {
    if (mode === "day") return sel.toLocaleDateString(LOC, { weekday: "long", month: "long", day: "numeric", year: "numeric" });
    if (mode === "week") {
      const s = startOfWeek(sel), e = addDays(s, 6);
      return `${s.toLocaleDateString(LOC, { month: "short", day: "numeric" })} – ${e.toLocaleDateString(LOC, { month: "short", day: "numeric", year: "numeric" })}`;
    }
    return sel.toLocaleDateString(LOC, { month: "long", year: "numeric" });
  });

  function step(n: number) {
    if (mode === "day") sel = addDays(sel, n);
    else if (mode === "week") sel = addDays(sel, 7 * n);
    else sel = new Date(sel.getFullYear(), sel.getMonth() + n, 1);
  }

  // ---------- Day view ----------
  const dayHours = $derived(hourCells(sel));
  const dayMax = $derived(Math.max(1, ...dayHours.map((c) => c.active)));
  const nowHour = new Date().getHours();

  // ---------- Week view ----------
  const weekDays = $derived(Array.from({ length: 7 }, (_, i) => addDays(startOfWeek(sel), i)));
  const weekGrid = $derived(weekDays.map((d) => hourCells(d)));
  const weekMax = $derived(Math.max(1, ...weekGrid.flat().map((c) => c.active)));

  // ---------- Month view ----------
  const monthCells = $derived.by(() => {
    const first = new Date(sel.getFullYear(), sel.getMonth(), 1);
    const lead = (first.getDay() + 6) % 7;
    const n = new Date(sel.getFullYear(), sel.getMonth() + 1, 0).getDate();
    const out: { date: Date | null; active: number; projects: string[] }[] = [];
    for (let i = 0; i < lead; i++) out.push({ date: null, active: 0, projects: [] });
    for (let d = 1; d <= n; d++) {
      const date = new Date(sel.getFullYear(), sel.getMonth(), d);
      const rs = byDay.get(dkey(date)) ?? [];
      out.push({ date, active: rs.reduce((a, r) => a + r.activeMs, 0), projects: [...new Set(rs.map((r) => r.project))] });
    }
    while (out.length % 7) out.push({ date: null, active: 0, projects: [] });
    return out;
  });
  const monthMax = $derived(Math.max(1, ...monthCells.map((c) => c.active)));

  function openDay(d: Date) { sel = d; mode = "day"; }
</script>

<div class="cp">
  <header class="cp-head">
    <div class="cp-title">
      <img src={theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"} alt="" />
      <div><h1>Calendar</h1><p>When you worked, for how long, and on which project</p></div>
    </div>
    <div class="cp-nav">
      <div class="seg" role="tablist" aria-label="View">
        {#each [["day", "Day"], ["week", "Week"], ["month", "Month"]] as [v, l] (v)}
          <button type="button" role="tab" aria-selected={mode === v} class:on={mode === v} onclick={() => (mode = v as Mode)}>{l}</button>
        {/each}
      </div>
      <button type="button" onclick={() => step(-1)} aria-label="Previous">‹</button>
      <button type="button" onclick={() => step(1)} aria-label="Next">›</button>
      <button type="button" onclick={() => (sel = today)}>Today</button>
    </div>
  </header>

  <div class="cp-bar">
    <h2>{title}</h2>
    <div class="cp-sum">
      <span><b>{mins(totActive)}</b> worked</span>
      <span><b>{fmt(rangeRecs.length)}</b> requests</span>
      <span><b>{fmt(totTok)}</b> tokens</span>
      {#if mode !== "day"}<span><b>{activeDays}</b> active days</span>{/if}
    </div>
  </div>

  <div class="cp-body">
    <section class="view">
      {#if mode === "day"}
        <ol class="dayline">
          {#each HOURS as h (h)}
            {@const c = dayHours[h]}
            <li class:now={same(sel, today) && h === nowHour}>
              <span class="hl">{hh(h)}</span>
              <div class="slot">
                {#if c.active}
                  <div class="blk" style="width:{8 + (c.active / dayMax) * 92}%">
                    <b>{[...c.projects.keys()].join(", ")}</b>
                    <span>{mins(c.active)} · {fmt(c.calls)} req · {fmt(c.tokens)} tok · {[...c.models].join(", ")}</span>
                  </div>
                {/if}
              </div>
            </li>
          {/each}
        </ol>
      {:else if mode === "week"}
        <div class="week">
          <span></span>
          {#each weekDays as d, i (i)}
            <button type="button" class="wh" class:today={same(d, today)} onclick={() => openDay(d)}>{WD[i]} <b>{d.getDate()}</b></button>
          {/each}
          {#each HOURS as h (h)}
            <span class="hl">{hh(h)}</span>
            {#each weekGrid as col, i (i)}
              {@const c = col[h]}
              <button type="button" class="wc" onclick={() => openDay(weekDays[i])} title="{WD[i]} {hh(h)} · {c.active ? `${mins(c.active)} · ${[...c.projects.keys()].join(', ')}` : 'no activity'}">
                {#if c.active}<i style="opacity:{0.18 + (c.active / weekMax) * 0.8}"></i><span>{[...c.projects.keys()][0]}</span>{/if}
              </button>
            {/each}
          {/each}
        </div>
      {:else}
        <div class="month">
          {#each WD as w (w)}<div class="wd">{w}</div>{/each}
          {#each monthCells as c, i (i)}
            {#if c.date}
              {@const d = c.date}
              <button type="button" class="day" class:sel={same(d, sel)} class:today={same(d, today)} onclick={() => openDay(d)} title="{d.toLocaleDateString(LOC)} · {mins(c.active)}">
                <span class="dn">{d.getDate()}</span>
                {#if c.active}
                  <i class="fill" style="opacity:{0.12 + (c.active / monthMax) * 0.55}"></i>
                  <span class="dm">{mins(c.active)}</span>
                  <span class="dp">{c.projects.slice(0, 2).join(", ")}{c.projects.length > 2 ? ` +${c.projects.length - 2}` : ""}</span>
                {/if}
              </button>
            {:else}
              <div class="day blank"></div>
            {/if}
          {/each}
        </div>
      {/if}
    </section>

    <aside class="detail">
      <h3>Projects</h3>
      {#if projects.length === 0}
        <p class="empty">No activity in this period.</p>
      {:else}
        <ul class="projs">
          {#each projects as p (p.name)}
            <li>
              <div class="pr"><b>{p.name}</b><span>{mins(p.active)}</span></div>
              <div class="pbar"><i style="width:{(p.active / Math.max(1, projects[0].active)) * 100}%"></i></div>
              <small>{mode === "day" ? `${hhmm(p.first)}–${hhmm(p.last)} · ` : ""}{fmt(p.calls)} requests · {fmt(p.tokens)} tokens</small>
              <small>{[...p.models].join(", ")}</small>
            </li>
          {/each}
        </ul>
      {/if}
    </aside>
  </div>
  <p class="foot">Work time counts the gap between requests, capped at 5 minutes. Data stays on this computer and refreshes every 5 seconds.</p>
</div>

<style>
  .cp { min-height: 100%; background: var(--bg); color: var(--text); padding: 20px 24px 24px; display: grid; gap: 12px; align-content: start; }
  .cp-head { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }
  .cp-title { display: flex; align-items: center; gap: 12px; }
  .cp-title img { width: 40px; height: 40px; }
  .cp-title h1 { font-size: 20px; font-weight: 700; }
  .cp-title p { font-size: 12px; color: var(--muted); }
  .cp-nav { display: flex; align-items: center; gap: 6px; }
  .cp-nav > button { height: 30px; min-width: 30px; padding: 0 10px; border: 1px solid var(--border); border-radius: 8px; background: var(--surface); color: var(--text); cursor: pointer; font-size: 12.5px; }
  .seg { display: flex; background: var(--surface); border: 1px solid var(--border); border-radius: 9px; padding: 2px; margin-right: 6px; }
  .seg button { border: 0; background: transparent; color: var(--muted); font-size: 12.5px; padding: 5px 14px; border-radius: 7px; cursor: pointer; }
  .seg button.on { background: var(--text); color: var(--bg); font-weight: 600; }
  .cp-bar { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; flex-wrap: wrap; }
  .cp-bar h2 { font-size: 16px; font-weight: 700; }
  .cp-sum { display: flex; gap: 16px; font-size: 12px; color: var(--muted); }
  .cp-sum b { color: var(--text); font-size: 14px; }
  .cp-body { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; align-items: start; }
  .view { background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 10px 12px; max-height: calc(100vh - 260px); overflow: auto; }

  /* Day */
  .dayline { list-style: none; margin: 0; padding: 0; }
  .dayline li { display: grid; grid-template-columns: 54px 1fr; min-height: 44px; border-top: 1px solid var(--border); }
  .dayline li:first-child { border-top: 0; }
  .dayline li.now { box-shadow: inset 3px 0 0 var(--text); }
  .hl { font-size: 11px; color: var(--muted); padding-top: 4px; font-variant-numeric: tabular-nums; }
  .slot { padding: 4px 0; display: flex; align-items: stretch; }
  .blk { background: color-mix(in srgb, var(--text) 14%, transparent); border-left: 3px solid var(--text); border-radius: 6px; padding: 4px 8px; display: grid; gap: 1px; min-width: 0; }
  .blk b { font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .blk span { font-size: 11px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  /* Week */
  .week { display: grid; grid-template-columns: 54px repeat(7, minmax(0, 1fr)); gap: 2px; }
  .wh { position: sticky; top: -10px; background: var(--surface); border: 0; color: var(--muted); font-size: 11.5px; padding: 6px 0; cursor: pointer; z-index: 1; }
  .wh b { color: var(--text); font-size: 13px; }
  .wh.today b { background: var(--text); color: var(--bg); border-radius: 5px; padding: 0 5px; }
  .wc { position: relative; height: 26px; border: 1px solid var(--border); border-radius: 4px; background: transparent; cursor: pointer; overflow: hidden; padding: 0 4px; text-align: left; }
  .wc i { position: absolute; inset: 0; background: var(--text); }
  .wc span { position: relative; font-size: 10px; color: var(--bg); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; display: block; line-height: 24px; mix-blend-mode: difference; }
  .week .hl { padding-top: 6px; }

  /* Month */
  .month { display: grid; grid-template-columns: repeat(7, 1fr); gap: 6px; }
  .wd { font-size: 11px; color: var(--muted); text-align: center; padding-bottom: 4px; }
  .day { position: relative; min-height: 88px; border: 1px solid var(--border); border-radius: 9px; background: transparent; color: var(--text); text-align: left; padding: 6px 7px; cursor: pointer; overflow: hidden; display: flex; flex-direction: column; gap: 2px; }
  .day.blank { border: 0; cursor: default; }
  .day:hover { border-color: var(--muted); }
  .day.sel { box-shadow: inset 0 0 0 1px var(--text); border-color: var(--text); }
  .day.today .dn { background: var(--text); color: var(--bg); border-radius: 5px; padding: 0 5px; }
  .fill { position: absolute; inset: 0; background: var(--text); pointer-events: none; }
  .dn, .dm, .dp { position: relative; }
  .dn { font-size: 12px; font-weight: 700; align-self: flex-start; }
  .dm { font-size: 11.5px; font-weight: 600; }
  .dp { font-size: 10.5px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  /* Detail */
  .detail { background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 12px 14px; max-height: calc(100vh - 260px); overflow: auto; }
  .detail h3 { font-size: 11px; color: var(--muted); font-weight: 700; text-transform: uppercase; letter-spacing: .05em; margin-bottom: 8px; }
  .projs { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  .projs li { border: 1px solid var(--border); border-radius: 8px; padding: 8px 10px; display: grid; gap: 4px; }
  .pr { display: flex; justify-content: space-between; font-size: 12.5px; }
  .pbar { height: 5px; background: var(--border); border-radius: 3px; overflow: hidden; }
  .pbar i { display: block; height: 100%; background: var(--text); }
  .projs small { font-size: 11px; color: var(--muted); }
  .empty { color: var(--muted); font-size: 12px; }
  .foot { font-size: 11px; color: var(--muted); }
  @media (max-width: 1000px) { .cp-body { grid-template-columns: 1fr; } }
</style>
