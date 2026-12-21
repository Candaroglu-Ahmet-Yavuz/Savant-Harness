<script lang="ts">
  import {
    connectEngine,
    consoleState,
    disconnectEngine,
    pricingState,
    toggleTheme,
    writePricing,
    type Pricing,
  } from "../lib/store.svelte";
  import {
    CAPTAIN_RULES,
    ENGINE_FACTS,
    PATH_ROWS,
    TEAM_ROWS,
    TERMINAL_ROWS,
  } from "../lib/team-env";

  let dialogEl: HTMLDialogElement | null = $state(null);
  let engineKey = $state("");
  let engineNote = $state("");
  let engineBusy = $state(false);

  const sections = [
    { id: "general", label: "General" },
    { id: "engine", label: "Engine" },
    { id: "pricing", label: "Pricing" },
    { id: "team", label: "Team & agents" },
    { id: "advanced", label: "Advanced" },
  ] as const;
  let activeSection = $state<(typeof sections)[number]["id"]>("general");
  const sectionTitle = $derived(sections.find((section) => section.id === activeSection)?.label ?? "General");

  async function onConnect(): Promise<void> {
    const key = engineKey.trim();
    if (!key || engineBusy) return;
    engineBusy = true;
    engineNote = "Checking the key…";
    try {
      await connectEngine(key);
      engineKey = "";
      engineNote = "";
    } catch (err) {
      engineNote = err instanceof Error ? err.message : String(err);
    } finally {
      engineBusy = false;
    }
  }

  async function onDisconnect(): Promise<void> {
    if (engineBusy) return;
    engineBusy = true;
    try {
      await disconnectEngine();
      engineNote = "";
    } catch (err) {
      engineNote = err instanceof Error ? err.message : String(err);
    } finally {
      engineBusy = false;
    }
  }

  function priceText(v: number | null): string {
    if (v === null) return "";
    const text = String(v);
    if (text.includes("e")) return text;
    const [whole, fraction = ""] = text.split(".");
    return `${whole}.${fraction.padEnd(2, "0")}`;
  }
  function setPrice(field: keyof Pricing, raw: string): void {
    const trimmed = raw.trim();
    const value = trimmed === "" ? null : Number(trimmed);
    writePricing({
      input: pricingState.input,
      cache: pricingState.cache,
      output: pricingState.output,
      [field]: value !== null && Number.isFinite(value) && value >= 0 ? value : null,
    });
  }

  $effect(() => {
    if (!dialogEl) return;
    if (consoleState.settingsOpen && !dialogEl.open) {
      dialogEl.showModal();
    } else if (!consoleState.settingsOpen && dialogEl.open) {
      dialogEl.close();
    }
  });

  function close(): void {
    consoleState.settingsOpen = false;
  }
</script>

<dialog class="settings-dialog" bind:this={dialogEl} aria-labelledby="settings-title" onclose={close}>
  <header class="settings-head">
    <div class="settings-heading">
      <img src={consoleState.theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"} alt="" width="28" height="28" />
      <h2 id="settings-title">Settings</h2>
    </div>
    <button type="button" class="icon-btn" aria-label="Close settings" onclick={close}>✕</button>
  </header>

  <div class="settings-layout">
    <nav class="settings-nav" aria-label="Settings sections">
      {#each sections as section (section.id)}
        <button type="button" class:active={activeSection === section.id}
          aria-current={activeSection === section.id ? "page" : undefined}
          onclick={() => (activeSection = section.id)}>{section.label}</button>
      {/each}
    </nav>

    {#key activeSection}
      <section class="settings-content" aria-labelledby="settings-section-title">
        <h3 id="settings-section-title">{sectionTitle}</h3>
        {#if activeSection === "general"}
          <section class="settings-card">
            <h4>Application</h4>
            <div class="settings-row"><span>Name</span><strong>{consoleState.appInfo.name}</strong></div>
            <div class="settings-row"><span>Version</span><code class="mono">v{consoleState.appInfo.version}</code></div>
            <div class="settings-row"><span>Engine</span><code class="mono">{consoleState.appInfo.engine}</code></div>
          </section>

          <section class="settings-card">
            <h4>Appearance</h4>
            <div class="settings-row">
              <span>Theme</span>
              <div class="theme-options" role="group" aria-label="Theme">
                <button type="button" class:active={consoleState.theme === "night"} aria-pressed={consoleState.theme === "night"} onclick={() => { if (consoleState.theme !== "night") toggleTheme(); }}>Night</button>
                <button type="button" class:active={consoleState.theme === "light"} aria-pressed={consoleState.theme === "light"} onclick={() => { if (consoleState.theme !== "light") toggleTheme(); }}>Light</button>
              </div>
            </div>
          </section>
        {:else if activeSection === "engine"}
          <section class="settings-card">
            <h4>Connection</h4>
            <div class="settings-row">
              <span>Status</span>
              <strong class="engine-status" class:connected={consoleState.engineConnected}>
                <i aria-hidden="true"></i>{consoleState.engineConnected ? "Engine connected" : "Engine not connected"}
              </strong>
            </div>
            {#if consoleState.engineConnected}
              <div class="settings-row"><span>API key</span><code class="mono">{consoleState.engineMasked ?? "—"}</code></div>
              <div class="settings-row">
                <span>Keyring</span>
                <button type="button" class="btn-sm" disabled={engineBusy} onclick={onDisconnect}>Disconnect</button>
              </div>
            {:else}
              <div class="settings-row">
                <label for="settings-api-key">API key</label>
                <input id="settings-api-key" class="settings-input mono" type="password" placeholder="sk-…" bind:value={engineKey} disabled={engineBusy} spellcheck="false" autocomplete="off" />
              </div>
              <div class="settings-row">
                <span>Keyring</span>
                <button type="button" class="btn-primary" disabled={engineBusy || !engineKey.trim()} onclick={onConnect}>{engineBusy ? "Checking…" : "Connect"}</button>
              </div>
            {/if}
            {#if engineNote}<p class="settings-note" role="alert">{engineNote}</p>{/if}
            <p class="settings-note">The key is stored only in the system keyring and is never shown in full.</p>
          </section>
          <section class="settings-card">
            <h4>Engine details</h4>
            {#each ENGINE_FACTS as row (row.label)}
              <div class="settings-row"><span>{row.label}</span><strong>{row.value}</strong></div>
            {/each}
          </section>
        {:else if activeSection === "pricing"}
          <section class="settings-card">
            <h4>USD per 1M tokens</h4>
            <div class="settings-row">
              <label for="settings-price-input">Input</label>
              <input id="settings-price-input" class="settings-input price-input mono" type="number" min="0" step="any" placeholder="Not set" value={priceText(pricingState.input)} onchange={(e) => setPrice("input", e.currentTarget.value)} />
            </div>
            <div class="settings-row">
              <label for="settings-price-cache">Cache</label>
              <input id="settings-price-cache" class="settings-input price-input mono" type="number" min="0" step="any" placeholder="Not set" value={priceText(pricingState.cache)} onchange={(e) => setPrice("cache", e.currentTarget.value)} />
            </div>
            <div class="settings-row">
              <label for="settings-price-output">Output</label>
              <input id="settings-price-output" class="settings-input price-input mono" type="number" min="0" step="any" placeholder="Not set" value={priceText(pricingState.output)} onchange={(e) => setPrice("output", e.currentTarget.value)} />
            </div>
            <p class="settings-note">Default: SubQ Savant 1.4 list price — input $0.10, cached $0.01, output $0.50 per 1M tokens. Reasoning tokens use the output price. Stored locally.</p>
          </section>
        {:else if activeSection === "team"}
          <section class="settings-card">
            <h4>Team</h4>
            {#each TEAM_ROWS as row (row.role)}
              <div class="team-detail">
                <strong>{row.role}</strong>
                <p>{row.agent}</p>
                <code class="mono">{row.model}</code>
                <p class="settings-note">{row.work}</p>
              </div>
            {/each}
          </section>
        {:else}
          <section class="settings-card">
            <h4>Terminals (herdr / hc)</h4>
            {#each TERMINAL_ROWS as row (row.goal)}
              <div class="reference-row"><span>{row.goal}</span><code class="mono">{row.command}</code></div>
            {/each}
            <p class="settings-note">Read-only reference. Terminal addresses change per session; read them live with hc ls.</p>
          </section>
          <section class="settings-card">
            <h4>Harness rules</h4>
            <ul class="settings-rules">
              {#each CAPTAIN_RULES as rule (rule)}<li>{rule}</li>{/each}
            </ul>
          </section>
          <section class="settings-card">
            <h4>Where things live</h4>
            {#each PATH_ROWS as row (row.path)}
              <div class="reference-row"><span>{row.what}</span><code class="mono">{row.path}</code></div>
            {/each}
          </section>
        {/if}
      </section>
    {/key}
  </div>

  <footer class="settings-footer">
    <button type="button" class="btn-primary" onclick={close}>Close</button>
  </footer>
</dialog>

<style>
  .settings-dialog {
    width: min(880px, calc(100vw - 32px));
    height: min(650px, calc(100vh - 32px));
    max-width: none;
    max-height: none;
    padding: 0;
    overflow: hidden;
  }
  .settings-dialog[open] { display: flex; flex-direction: column; }
  .settings-head, .settings-footer { display: flex; align-items: center; flex: none; padding: 14px 20px; }
  .settings-head { justify-content: space-between; border-bottom: 1px solid var(--border); }
  .settings-heading { display: flex; gap: 10px; align-items: center; }
  .settings-heading h2 { font-size: 17px; font-weight: 700; }
  .settings-footer { justify-content: flex-end; border-top: 1px solid var(--border); }
  .settings-layout { display: grid; grid-template-columns: 196px minmax(0, 1fr); min-height: 0; flex: 1; }
  .settings-nav { display: flex; flex-direction: column; align-items: stretch; gap: 4px; padding: 16px 10px; background: var(--bg-subtle); border-right: 1px solid var(--border); overflow-y: auto; }
  .settings-nav button { text-align: left; border: 1px solid transparent; border-radius: 8px; padding: 9px 12px; background: transparent; color: var(--muted); cursor: pointer; font-size: 13px; white-space: nowrap; }
  .settings-nav button:hover { background: var(--surface-hover); color: var(--text); }
  .settings-nav button.active { background: var(--surface-active); border-color: var(--border-strong); color: var(--text); font-weight: 600; }
  .settings-content { padding: 24px; overflow-y: auto; min-width: 0; min-height: 0; background: var(--bg); }
  .settings-content > h3 { font-size: 22px; font-weight: 700; letter-spacing: -0.02em; margin: 0 0 18px; }
  .settings-card { padding: 16px 18px; border: 1px solid var(--border); border-radius: 12px; background: var(--surface); margin-bottom: 14px; min-width: 0; }
  .settings-card:last-child { margin-bottom: 0; }
  .settings-card h4 { font-size: 14px; margin: 0 0 10px; font-weight: 650; }
  .settings-row { display: grid; grid-template-columns: minmax(100px, 34%) minmax(0, 1fr); align-items: center; gap: 12px; padding: 10px 0; border-top: 1px solid var(--border); }
  .settings-row > :first-child { color: var(--muted); }
  .settings-row > :last-child { justify-self: end; text-align: right; max-width: 100%; overflow-wrap: anywhere; }
  .settings-row strong { font-weight: 550; }
  .settings-input { width: min(100%, 250px); min-width: 0; padding: 7px 10px; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--bg-subtle); color: var(--text); }
  .settings-row > .price-input {
    width: min(100%, 140px);
    text-align: center;
    font-variant-numeric: tabular-nums;
    appearance: textfield;
    -moz-appearance: textfield;
  }
  .price-input::-webkit-inner-spin-button, .price-input::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
  .settings-note { color: var(--muted); font-size: 12px; line-height: 1.6; margin-top: 10px; }
  .engine-status { display: inline-flex; align-items: center; gap: 7px; color: var(--muted); }
  .engine-status i { width: 7px; height: 7px; background: currentColor; border-radius: 50%; flex: none; }
  .engine-status.connected { color: var(--ok); }
  .theme-options { display: inline-flex; gap: 3px; padding: 3px; background: var(--bg-subtle); border: 1px solid var(--border); border-radius: 8px; }
  .theme-options button { border: 1px solid transparent; background: transparent; border-radius: 6px; padding: 4px 12px; color: var(--muted); cursor: pointer; font-size: 12px; }
  .theme-options button:hover { color: var(--text); }
  .theme-options button.active { color: var(--text); background: var(--surface-active); border-color: var(--border-strong); font-weight: 600; }
  .team-detail { display: grid; gap: 6px; padding: 10px 0 0; border-top: 1px solid var(--border); }
  .team-detail code { color: var(--text-secondary); overflow-wrap: anywhere; }
  .team-detail .settings-note { margin: 0; }
  .reference-row { display: grid; gap: 7px; padding: 10px 0; border-top: 1px solid var(--border); }
  .reference-row span { color: var(--text-secondary); }
  .reference-row code { padding: 8px 10px; background: var(--bg-subtle); color: var(--text); border: 1px solid var(--border); border-radius: 6px; font-size: 12px; overflow-wrap: anywhere; }
  .settings-rules { margin: 0; padding: 0 0 0 20px; color: var(--text-secondary); }
  .settings-rules li { padding: 5px 0; }
  @media (max-width: 640px) {
    .settings-layout { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); }
    .settings-nav { flex-direction: row; overflow: auto; padding: 6px 10px; border-right: 0; border-bottom: 1px solid var(--border); }
    .settings-content { padding: 14px; }
    .settings-head, .settings-footer { padding: 10px 14px; }
    .settings-card { padding: 12px; }
    .settings-row { grid-template-columns: minmax(80px, 34%) minmax(0, 1fr); gap: 8px; }
  }
</style>
