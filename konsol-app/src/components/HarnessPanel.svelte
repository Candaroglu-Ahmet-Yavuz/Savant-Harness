<script lang="ts">
  import {
    activeThread,
    consoleState,
    estimateCostUsd,
    estimateTokens,
    formatUsd,
    hasPricing,
    openThread,
    pricingState,
    teamSelectionState,
  } from "../lib/store.svelte";
  import { effortLabel } from "../lib/catalog";
  import { activeSubs, effortFromApi } from "../lib/team-select";

  const LIMITS: Record<string, number> = { "1M": 1_048_576, "2M": 2_097_152, "3M": 3_145_728, "4M": 4_194_304 };
  const nf = new Intl.NumberFormat("en-US");
  const fmt = (n: number) => nf.format(n);
  const tm = (ts?: number) =>
    ts ? new Date(ts).toLocaleString("en-US", { day: "2-digit", month: "short", hour: "2-digit", minute: "2-digit", second: "2-digit" }) : "—";
  const dur = (ms: number) => (ms < 1000 ? `${ms} ms` : ms < 60000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.floor(ms / 60000)}m ${Math.round((ms % 60000) / 1000)}s`);

  let now = $state(Date.now());
  $effect(() => {
    const id = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(id);
  });

  const thread = $derived(activeThread());
  const area = $derived(consoleState.area);
  const selId = $derived(consoleState.selectedModelId[area]);
  const profile = $derived(consoleState.profiles[area].find((p) => p.id === selId) ?? consoleState.profiles[area][0] ?? null);
  const effortNow = $derived(consoleState.effortByArea[area]);
  const replies = $derived(thread.messages.filter((m) => m.sender !== "user"));
  const users = $derived(thread.messages.filter((m) => m.sender === "user"));
  const sum = (k: "tokIn" | "tokOut" | "tokReason" | "tokCacheRead" | "tokCacheWrite") =>
    replies.reduce((n, m) => n + (m[k] ?? 0), 0);
  const tIn = $derived(sum("tokIn"));
  const tOut = $derived(sum("tokOut"));
  const tReason = $derived(sum("tokReason"));
  const tCr = $derived(sum("tokCacheRead"));
  const tCw = $derived(sum("tokCacheWrite"));
  const ctxNow = $derived(thread.messages.reduce((n, m) => n + estimateTokens(m.text), 0));
  const limit = $derived(LIMITS[profile?.budget ?? "4M"] ?? 4_194_304);
  const usage = $derived(limit ? (ctxNow / limit) * 100 : 0);
  const priced = $derived(hasPricing(pricingState));
  const totalCost = $derived(estimateCostUsd(tIn, tCr, tOut, tReason));
  const totalMs = $derived(replies.reduce((n, m) => n + (m.ms ?? 0), 0));
  const totalTime = $derived(
    `${(totalMs / 1000).toFixed(1)} s · ${(totalMs / 60000).toFixed(2)} min`,
  );
  const lastMs = $derived(replies.at(-1)?.ms ?? 0);
  const avgMs = $derived(replies.length ? Math.round(replies.reduce((n, m) => n + (m.ms ?? 0), 0) / replies.length) : 0);
  const sessionAge = $derived(Math.max(0, now - thread.createdAt));
  // Kronometre (Timenizer)
  let swRunning = $state(false);
  let swStart = $state(0);
  let swAcc = $state(0);
  let swTick = $state(0);
  $effect(() => {
    if (!swRunning) return;
    let raf = 0;
    const loop = () => { swTick = performance.now(); raf = requestAnimationFrame(loop); };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  });
  const swMs = $derived(swAcc + (swRunning ? Math.max(0, swTick - swStart) : 0));
  const swText = $derived.by(() => {
    const t = Math.floor(swMs);
    const h = Math.floor(t / 3_600_000), m = Math.floor((t % 3_600_000) / 60_000), s = Math.floor((t % 60_000) / 1000), cs = Math.floor((t % 1000) / 10);
    const p = (n: number) => String(n).padStart(2, "0");
    return `${p(h)}:${p(m)}:${p(s)}.${p(cs)}`;
  });
  let laps: number[] = $state([]);
  function swToggle() {
    if (swRunning) { swAcc += performance.now() - swStart; swRunning = false; }
    else { swStart = performance.now(); swTick = swStart; swRunning = true; }
  }
  function swReset() { swRunning = false; swAcc = 0; laps = []; }
  function swLap() { if (swMs > 0) laps = [swMs, ...laps].slice(0, 10); }
  const draftTok = $derived(estimateTokens(consoleState.drafts[consoleState.area] ?? ""));
</script>

<aside class="trace ctx" aria-labelledby="ctx-title">
  <header class="trace-head">
    <h2 id="ctx-title">Context</h2>
    <button type="button" class="icon-btn" aria-label="Close panel" title="Close" onclick={() => (consoleState.traceOpen = false)}>✕</button>
  </header>

  <div class="trace-scroll">
    <section class="ctx-grid">
      <div class="kv wide"><span>Session</span><b>{thread.title}</b></div>
      <div class="kv"><span>Messages</span><b>{fmt(thread.messages.length)}</b></div>
      <div class="kv"><span>Area</span><b>{thread.area === "work" ? "Work" : "Chat"}</b></div>
      <div class="kv"><span>Provider</span><b>SubQ</b></div>
      <div class="kv wide"><span>Model</span><b>{selId ?? profile?.id ?? "not selected"}</b></div>
      <div class="kv"><span>Effort</span><b>{effortLabel(effortNow)}</b></div>
      <div class="kv"><span>Context limit</span><b>{fmt(limit)}</b></div>
    </section>

    <h3 class="ctx-h">Tokenizer</h3>
    <div class="meter" aria-label="Context usage"><i style="width:{Math.min(100, usage)}%"></i></div>
    <section class="ctx-grid">
      <div class="kv"><span>In context</span><b>{fmt(ctxNow)}</b></div>
      <div class="kv"><span>Usage</span><b>{usage.toFixed(usage < 1 ? 3 : 1)}%</b></div>
      <div class="kv"><span>Input</span><b>{fmt(tIn)}</b></div>
      <div class="kv"><span>Output</span><b>{fmt(tOut)}</b></div>
      <div class="kv"><span>Reasoning</span><b>{fmt(tReason)}</b></div>
      <div class="kv"><span>Cache (read/write)</span><b>{fmt(tCr)} / {fmt(tCw)}</b></div>
      <div class="kv"><span>Total tokens</span><b>{fmt(tIn + tOut + tReason)}</b></div>
      <div class="kv"><span>Draft</span><b>{fmt(draftTok)}</b></div>
      <div class="kv"><span>User messages</span><b>{fmt(users.length)}</b></div>
      <div class="kv"><span>Assistant messages</span><b>{fmt(replies.length)}</b></div>
      <div class="kv"><span>Total cost</span><b>{#if !consoleState.engineConnected}≈ {/if}{formatUsd(totalCost)}{#if !priced} · price not set{/if}</b></div>
      {#each replies as reply (reply.id)}
        {#if reply.teamRun}
          {#each reply.teamRun.steps as step, i (i)}
            <div class="kv team-step-row"><span>{step.agent} · {step.phase}</span><b>{step.status} · {(step.tokIn + step.tokOut + step.tokReason).toLocaleString("en-US")} tok · {dur(step.ms)}</b></div>
          {/each}
        {/if}
      {/each}
    </section>

    <h3 class="ctx-h">Team (Work)</h3>
    <section class="ctx-sec">
      {#if teamSelectionState.work.orchestrator}
        <div class="kv"><span>Orchestrator</span><b>{teamSelectionState.work.orchestrator} ({effortFromApi(teamSelectionState.work.orchEffortApi).label})</b></div>
        {#each activeSubs(teamSelectionState.work.team) as sub, i (sub.id)}
          <div class="kv"><span>Sub-agent {i + 1}</span><b>{sub.id} ({effortFromApi(sub.effortApi).label})</b></div>
        {/each}
        {#if activeSubs(teamSelectionState.work.team).length === 0}
          <div class="kv"><span>Sub-agents</span><b>All Off — single orchestrator call</b></div>
        {/if}
      {:else}
        <div class="kv"><span>Model</span><b>{teamSelectionState.work.singleModel} ({effortFromApi(teamSelectionState.work.singleEffortApi).label})</b></div>
        <div class="kv"><span>Orchestrator</span><b>Off</b></div>
      {/if}
    </section>

    <h3 class="ctx-h">Timenizer</h3>
    <div class="stopwatch">
      <span class="sw-time" aria-live="off">{swText}</span>
      <span class="sw-units"><span>hr</span><i></i><span>min</span><i></i><span>sec</span><i></i><span>1/100</span></span>
      <div class="sw-btns">
        <button type="button" onclick={swToggle}>{swRunning ? "Stop" : swMs ? "Resume" : "Start"}</button>
        <button type="button" onclick={swLap} disabled={!swMs}>Lap</button>
        <button type="button" onclick={swReset} disabled={!swMs}>Reset</button>
      </div>
      {#if laps.length}
        <ol class="sw-laps">
          {#each laps as l, i (i)}<li><span>Lap {laps.length - i}</span><b>{dur(Math.round(l))}</b></li>{/each}
        </ol>
      {/if}
    </div>
    <section class="ctx-grid">
      <div class="kv"><span>Total response time</span><b>{replies.length ? totalTime : "—"}</b></div>
      <div class="kv"><span>Last response</span><b>{replies.length ? dur(lastMs) : "—"}</b></div>
      <div class="kv"><span>Avg response</span><b>{replies.length ? dur(avgMs) : "—"}</b></div>
      <div class="kv"><span>Session duration</span><b>{dur(sessionAge)}</b></div>
      <div class="kv"><span>Created</span><b>{tm(thread.createdAt)}</b></div>
      <div class="kv wide"><span>Last activity</span><b>{tm(thread.updatedAt)}</b></div>
    </section>

    <h3 class="ctx-h">Logs</h3>
    {#if thread.messages.length === 0}
      <p class="ctx-empty">No prompts yet.</p>
    {:else}
      <ol class="ctx-log">
        {#each thread.messages as m (m.id)}
          <li>
            <span class="who">{m.sender === "user" ? "user" : "assistant"}</span>
            <span class="meta">{m.model} · {effortLabel(m.effort)}{#if m.sender !== "user"} · {fmt(m.tokIn ?? 0)} in / {fmt(m.tokOut ?? 0)} out · {dur(m.ms ?? 0)}{/if}</span>
            <span class="when">{tm(m.at)}</span>
            <span class="txt">{m.text.length > 90 ? m.text.slice(0, 90) + "…" : m.text}</span>
          </li>
        {/each}
      </ol>
    {/if}

    <h3 class="ctx-h">Sessions</h3>
    <ul class="ctx-sessions">
      {#each consoleState.threads as s (s.id)}
        <li>
          <button type="button" class:active={s.id === thread.id} onclick={() => openThread(s.id)}>
            <b>{s.title}</b>
            <span>{s.area === "work" ? "Work" : "Chat"} · {s.messages.length} {s.messages.length === 1 ? "message" : "messages"} · {tm(s.updatedAt)}</span>
          </button>
        </li>
      {/each}
    </ul>
    <p class="ctx-note">Token counts are estimates (~4 chars = 1 token); exact API counts will appear once the engine is connected.</p>
  </div>
</aside>
