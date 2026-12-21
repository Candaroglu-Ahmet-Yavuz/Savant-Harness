<script lang="ts">
  import { openFolder } from "../lib/backend";
  import { activeThread, currentFolder, setChatFolder } from "../lib/store.svelte";

  let open = $state(false);
  let typed = $state("");
  let error = $state("");
  const folder = $derived(currentFolder(activeThread()));
  const name = $derived(folder?.split(/[/\\]/).filter(Boolean).at(-1) ?? "Folder");

  async function use(event: Event) {
    event.preventDefault();
    error = "";
    try {
      const thread = activeThread();
      setChatFolder(thread, await openFolder(typed));
      open = false;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    }
  }

  async function usePlace(place: string) {
    error = "";
    try {
      const thread = activeThread();
      setChatFolder(thread, await openFolder(place));
      typed = "";
      open = false;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    }
  }

  function close() {
    setChatFolder(activeThread(), null);
    typed = "";
    open = false;
  }
</script>

<div class="folder-wrap">
  <button type="button" class="composer-chip folder-trigger" class:on={folder !== null} aria-expanded={open} aria-haspopup="dialog" title={folder ?? "Let the agent read a folder"} onclick={() => (open = !open)}>
    <svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="M1.5 4.5a1 1 0 0 1 1-1h3.2l1.5 1.8h6.3a1 1 0 0 1 1 1v6.2a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1z" stroke-linejoin="round"/></svg>
    <span>{name}</span>
  </button>
  {#if open}
    <form class="folder-pop" aria-label="Folder to read" onsubmit={use}>
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={typed} autofocus spellcheck="false" placeholder="~/Projects/my-app" aria-label="Folder path" onkeydown={(e) => e.key === "Escape" && (open = false)} />
      <div class="folder-row">
        <button type="button" onclick={() => usePlace("~/Desktop")}>Desktop</button>
        <button type="button" onclick={() => usePlace("~/Documents")}>Documents</button>
        <button type="button" onclick={() => usePlace("~/Downloads")}>Downloads</button>
      </div>
      <div class="folder-row">
        <button type="submit">Open</button>
        {#if folder}<button type="button" onclick={close}>Close folder</button>{/if}
      </div>
      {#if error}<p class="folder-error" role="alert">{error}</p>{/if}
      <p>Agents in Chat and Work can read this folder, not change it. Hidden files stay closed. What they read is sent to SubQ.</p>
    </form>
  {/if}
</div>
