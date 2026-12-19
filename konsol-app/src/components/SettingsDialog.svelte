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

  const priceText = (v: number | null) => (v === null ? "" : String(v));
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

<dialog bind:this={dialogEl} aria-labelledby="settings-title" onclose={close}>
  <div class="dialog-head">
    <h2 id="settings-title">Settings</h2>
    <button type="button" class="icon-btn" aria-label="Close" onclick={close}>✕</button>
  </div>

  <div class="dialog-section">
    <h3>Application</h3>
    <p class="dialog-row">
      <span>Name</span>
      <strong class="mono">{consoleState.appInfo.name} v{consoleState.appInfo.version}</strong>
    </p>
    <p class="dialog-row">
      <span>Engine</span>
      <code class="mono">{consoleState.appInfo.engine}</code>
    </p>
  </div>

  <div class="dialog-section">
    <h3>Engine</h3>
    <p class="dialog-row">
      <span>Status</span>
      <strong>{consoleState.engineConnected ? "Engine connected" : "Engine not connected"}</strong>
    </p>
    {#if consoleState.engineConnected}
      <p class="dialog-row">
        <span>API key</span>
        <code class="mono">{consoleState.engineMasked ?? "—"}</code>
      </p>
      <p class="dialog-row">
        <span>Keyring</span>
        <button type="button" class="btn-sm" disabled={engineBusy} onclick={onDisconnect}>Disconnect</button>
      </p>
    {:else}
      <p class="dialog-row">
        <span>API key</span>
        <input
          class="price-input mono"
          type="password"
          placeholder="sk-…"
          aria-label="SubQ API key"
          bind:value={engineKey}
          disabled={engineBusy}
          spellcheck="false"
        />
      </p>
      <p class="dialog-row">
        <span>Keyring</span>
        <button type="button" class="btn-sm" disabled={engineBusy || !engineKey.trim()} onclick={onConnect}>
          {engineBusy ? "Checking…" : "Connect"}
        </button>
      </p>
    {/if}
    {#if engineNote}<p class="dialog-note" role="alert">{engineNote}</p>{/if}
    <p class="dialog-note">The key is stored only in the system keyring and is never shown in full.</p>
  </div>

  <div class="dialog-section">
    <h3>Appearance</h3>
    <p class="dialog-row">
      <span>Theme</span>
      <button type="button" class="btn-sm" onclick={toggleTheme}>
        {consoleState.theme === "light" ? "Light" : "Night"}
      </button>
    </p>
  </div>

  <div class="dialog-section">
    <h3>Pricing (USD per 1M tokens)</h3>
    <p class="dialog-row">
      <span>Input</span>
      <input
        class="price-input mono"
        type="number"
        min="0"
        step="any"
        placeholder="Not set"
        aria-label="Input price, USD per 1M tokens"
        value={priceText(pricingState.input)}
        onchange={(e) => setPrice("input", e.currentTarget.value)}
      />
    </p>
    <p class="dialog-row">
      <span>Cache</span>
      <input
        class="price-input mono"
        type="number"
        min="0"
        step="any"
        placeholder="Not set"
        aria-label="Cache price, USD per 1M tokens"
        value={priceText(pricingState.cache)}
        onchange={(e) => setPrice("cache", e.currentTarget.value)}
      />
    </p>
    <p class="dialog-row">
      <span>Output</span>
      <input
        class="price-input mono"
        type="number"
        min="0"
        step="any"
        placeholder="Not set"
        aria-label="Output price, USD per 1M tokens"
        value={priceText(pricingState.output)}
        onchange={(e) => setPrice("output", e.currentTarget.value)}
      />
    </p>
    <p class="dialog-note">Default: SubQ Savant 1.4 list price — input $0.10, cached $0.01, output $0.50 per 1M tokens. Reasoning tokens use the output price. Stored locally.</p>
  </div>

  <div class="dialog-section">
    <h3>Team & terminals</h3>
    {#each ENGINE_FACTS as row}
      <p class="dialog-row"><span>{row.label}</span><strong>{row.value}</strong></p>
    {/each}
    <h4 class="dialog-subhead">Team</h4>
    {#each TEAM_ROWS as row}
      <p class="dialog-row"><span>{row.role} — {row.agent}</span><strong>{row.model} · {row.work}</strong></p>
    {/each}
    <h4 class="dialog-subhead">Terminals (herdr / hc)</h4>
    {#each TERMINAL_ROWS as row}
      <p class="dialog-row"><span>{row.goal}</span><code class="mono">{row.command}</code></p>
    {/each}
    <h4 class="dialog-subhead">Harness rules</h4>
    {#each CAPTAIN_RULES as rule}
      <p class="dialog-note">{rule}</p>
    {/each}
    <h4 class="dialog-subhead">Where things live</h4>
    {#each PATH_ROWS as row}
      <p class="dialog-row"><span class="mono">{row.path}</span><strong>{row.what}</strong></p>
    {/each}
    <p class="dialog-note">Read-only reference. Terminal addresses change per session; read them live with hc ls.</p>
  </div>

  <div class="dialog-actions">
    <button type="button" class="btn-primary" onclick={close}>Close</button>
  </div>
</dialog>
