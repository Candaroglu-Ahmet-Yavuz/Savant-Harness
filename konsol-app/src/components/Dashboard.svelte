<script lang="ts">
  import { consoleState, readUsage, type UsageRecord } from "../lib/store.svelte";

  const nf = new Intl.NumberFormat("en-US");
  const fmt = (n: number) => nf.format(Math.round(n));
  const mins = (ms: number) => (ms < 60_000 ? `${Math.round(ms / 1000)}s` : `${fmt(ms / 60_000)}m`);

  const records = $derived.by((): UsageRecord[] => {
    void consoleState.usageVersion;
    void consoleState.dashboardOpen;
    return readUsage();
  });

  const DAY = 86_400_000;
  const startOfDay = () => { const d = new Date(); d.setHours(0, 0, 0, 0); return d.getTime(); };
  const tok = (r: UsageRecord) => r.tokIn + r.tokOut + r.tokReason;

  const periods = $derived.by(() => {
    const now = Date.now();
    const defs = [
      { key: "Today", from: startOfDay() },
      { key: "Last 7 days", from: now - 7 * DAY },
      { key: "Last 30 days", from: now - 30 * DAY },
      { key: "All time", from: 0 },
    ];
    return defs.map((p) => {
      const rs = records.filter((r) => r.at >= p.from);
      return {
        key: p.key,
        tokens: rs.reduce((n, r) => n + tok(r), 0),
        tin: rs.reduce((n, r) => n + r.tokIn, 0),
        tout: rs.reduce((n, r) => n + r.tokOut, 0),
        calls: rs.length,
        active: rs.reduce((n, r) => n + r.activeMs, 0),
      };
    });
  });

  function groupBy(key: "model" | "project") {
    const map = new Map<string, { name: string; calls: number; tokens: number; active: number; last: number }>();
    for (const r of records) {
      const name = r[key] || "—";
      const g = map.get(name) ?? { name, calls: 0, tokens: 0, active: 0, last: 0 };
      g.calls++; g.tokens += tok(r); g.active += r.activeMs; g.last = Math.max(g.last, r.at);
      map.set(name, g);
    }
    return [...map.values()].sort((a, b) => b.tokens - a.tokens);
  }
  const byModel = $derived(groupBy("model"));
  const byProject = $derived(groupBy("project"));

  const days = $derived.by(() => {
    const out: { label: string; tokens: number }[] = [];
    const s = startOfDay();
    for (let i = 13; i >= 0; i--) {
      const from = s - i * DAY, to = from + DAY;
      const tokens = records.filter((r) => r.at >= from && r.at < to).reduce((n, r) => n + tok(r), 0);
      out.push({ label: new Date(from).toLocaleDateString("en-US", { month: "2-digit", day: "2-digit" }), tokens });
    }
    return out;
  });
  const maxDay = $derived(Math.max(1, ...days.map((d) => d.tokens)));
</script>

{#if consoleState.dashboardOpen}
  <div class="dash-backdrop" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) consoleState.dashboardOpen = false; }}>
    <div class="dash" role="dialog" aria-modal="true" aria-labelledby="dash-title">
      <header class="dash-head">
        <h2 id="dash-title">Dashboard</h2>
        <button type="button" class="icon-btn" aria-label="Close" onclick={() => (consoleState.dashboardOpen = false)}>✕</button>
      </header>

      <section class="dash-cards">
        {#each periods as p (p.key)}
          <div class="dash-card">
            <span>{p.key}</span>
            <b>{fmt(p.tokens)}</b>
            <small>tokens · {fmt(p.calls)} {p.calls === 1 ? "request" : "requests"} · {mins(p.active)}</small>
            <small>in {fmt(p.tin)} / out {fmt(p.tout)}</small>
          </div>
        {/each}
      </section>

      <h3 class="ctx-h">Last 14 days</h3>
      <div class="dash-bars" aria-label="Daily tokens">
        {#each days as d (d.label)}
          <div class="bar" title="{d.label}: {fmt(d.tokens)} tokens">
            <i style="height:{(d.tokens / maxDay) * 100}%"></i>
            <span>{d.label.slice(-2)}</span>
          </div>
        {/each}
      </div>

      <div class="dash-cols">
        <section>
          <h3 class="ctx-h">Models</h3>
          {#if byModel.length === 0}<p class="ctx-empty">No usage yet.</p>{/if}
          <table class="dash-table">
            {#if byModel.length}<thead><tr><th>Model</th><th>Requests</th><th>Tokens</th><th>Time</th></tr></thead>{/if}
            <tbody>
              {#each byModel as m (m.name)}
                <tr><td>{m.name}</td><td>{fmt(m.calls)}</td><td>{fmt(m.tokens)}</td><td>{mins(m.active)}</td></tr>
              {/each}
            </tbody>
          </table>
        </section>
        <section>
          <h3 class="ctx-h">Projects</h3>
          {#if byProject.length === 0}<p class="ctx-empty">No usage yet.</p>{/if}
          <table class="dash-table">
            {#if byProject.length}<thead><tr><th>Project</th><th>Active</th><th>Tokens</th><th>Last</th></tr></thead>{/if}
            <tbody>
              {#each byProject as p (p.name)}
                <tr><td>{p.name}</td><td>{mins(p.active)}</td><td>{fmt(p.tokens)}</td><td>{new Date(p.last).toLocaleDateString("en-US")}</td></tr>
              {/each}
            </tbody>
          </table>
        </section>
      </div>
      <p class="ctx-note">{consoleState.engineConnected ? "Token counts come from the engine." : "Token counts are estimates (~4 chars = 1 token)."} Active time counts gaps up to 5 minutes between requests. Records are stored locally on this machine.</p>
    </div>
  </div>
{/if}
