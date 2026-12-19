<script lang="ts">
  import { connectEngine, consoleState } from "../lib/store.svelte";
  import CubeAnim from "./CubeAnim.svelte";

  // Connected at startup -> welcome is skipped. Otherwise shown every launch.
  let dismissed = $state(false);
  let tab: "account" | "key" = $state("account");
  let email = $state("");
  let password = $state("");
  let apiKey = $state("");
  let note = $state("");
  let busy = $state(false);

  const open = $derived(!dismissed && !consoleState.engineConnected);

  function close(): void {
    dismissed = true;
  }

  async function submit(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (tab === "account") {
      note = "Account sign-in is coming soon. Use an API key for now.";
      password = "";
      return;
    }
    const key = apiKey.trim();
    if (!key || busy) return;
    busy = true;
    note = "Checking the key…";
    try {
      await connectEngine(key);
      apiKey = "";
      note = "";
      dismissed = true;
    } catch (err) {
      note = err instanceof Error ? err.message : String(err);
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <div class="welcome" style="--wall:url(/bg/nebula-{consoleState.theme === 'light' ? 'light' : 'night'}-2.jpg)">
    <div class="welcome-drag" data-tauri-drag-region></div>
    <button type="button" class="welcome-x" aria-label="Close" onclick={close}>✕</button>
    <div class="welcome-inner">
      <CubeAnim mode="idle" size={170} />
      <p class="welcome-tag">Subquadratic · SubQ</p>
      <h1>Savant-Harness</h1>
      <p class="welcome-sub">Local console for SubQ Savant. Chat and Work, 4M context.</p>

      <div class="welcome-card">
        <div class="welcome-tabs" role="tablist">
          <button type="button" role="tab" aria-selected={tab === "account"} class:on={tab === "account"} onclick={() => { tab = "account"; note = ""; }}>Subquadratic account</button>
          <button type="button" role="tab" aria-selected={tab === "key"} class:on={tab === "key"} onclick={() => { tab = "key"; note = ""; }}>API key</button>
        </div>

        <form onsubmit={submit} autocomplete="off">
          {#if tab === "account"}
            <label>Email<input type="email" bind:value={email} placeholder="name@example.com" disabled /></label>
            <label>Password<input type="password" bind:value={password} placeholder="••••••••" disabled /></label>
            <button type="submit" class="welcome-primary" disabled>Sign in</button>
            <p class="welcome-note">Coming soon — account sign-in is not available yet. Use an API key.</p>
          {:else}
            <label>SubQ API key<input type="password" bind:value={apiKey} placeholder="sk-…" required spellcheck="false" disabled={busy} /></label>
            <button type="submit" class="welcome-primary" disabled={busy}>{busy ? "Checking…" : "Add key"}</button>
          {/if}
        </form>
        {#if note && tab === "key"}<p class="welcome-note" role="alert">{note}</p>{/if}
      </div>

      <button type="button" class="welcome-skip" onclick={close}>Continue without API key →</button>
    </div>
  </div>
{/if}
