<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { hasTauriRuntime } from "../lib/backend";
  import { consoleState, setArea } from "../lib/store.svelte";

  function winMinimize() {
    if (hasTauriRuntime()) void getCurrentWindow().minimize();
  }
  function winMaximize() {
    if (hasTauriRuntime()) void getCurrentWindow().toggleMaximize();
  }
  function winClose() {
    if (hasTauriRuntime()) void getCurrentWindow().close();
  }
  async function winFullscreen() {
    if (!hasTauriRuntime()) return;
    const w = getCurrentWindow();
    await w.setFullscreen(!(await w.isFullscreen()));
  }
</script>

<header class="topbar" data-tauri-drag-region>
  <div class="topbar-left" data-tauri-drag-region>
    <img
      class="tb-logo"
      src={consoleState.theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"}
      alt="Savant-Harness"
      width="22"
      height="22"
    />
    <button
      type="button"
      class="tb-btn"
      title={consoleState.sidebarOpen ? "Collapse sidebar" : "Expand sidebar"}
      aria-label={consoleState.sidebarOpen ? "Collapse sidebar" : "Expand sidebar"}
      aria-pressed={consoleState.sidebarOpen}
      onclick={() => (consoleState.sidebarOpen = !consoleState.sidebarOpen)}
    >
      <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><rect x="1.5" y="2.5" width="13" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M6 2.5v11" stroke="currentColor" stroke-width="1.3"/></svg>
    </button>
    <label class="tb-search" class:filled={consoleState.historySearchQuery.length > 0}>
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.4"/></svg>
      <input type="search" placeholder="Search chats" autocomplete="off" aria-label="Search chats" bind:value={consoleState.historySearchQuery} />
    </label>
  </div>

  <div class="topbar-center" data-tauri-drag-region>
    <div class="mode-switch top-mode-switch" role="tablist" aria-label="Workspace">
      <button
        type="button"
        role="tab"
        aria-selected={consoleState.area === "chat"}
        title="Chat area (Ctrl+1)"
        onclick={() => setArea("chat")}
      >
        Chat
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={consoleState.area === "work"}
        title="Work area (Ctrl+2)"
        onclick={() => setArea("work")}
      >
        Work
      </button>
    </div>
  </div>

  <div class="topbar-right" data-tauri-drag-region>
    <div class="win-controls" aria-label="Window controls">
      <button type="button" class="win-btn" aria-label="Minimize" title="Minimize" onclick={winMinimize}>
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M1 5h8" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      <button type="button" class="win-btn" aria-label="Maximize" title="Maximize" onclick={winMaximize}>
        <svg viewBox="0 0 10 10" width="10" height="10"><rect x="1.5" y="1.5" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      <button type="button" class="win-btn" aria-label="Fullscreen" title="Fullscreen (F11)" onclick={winFullscreen}>
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M1 3.5V1h2.5M6.5 1H9v2.5M9 6.5V9H6.5M3.5 9H1V6.5" fill="none" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      <button type="button" class="win-btn win-close" aria-label="Close" title="Close" onclick={winClose}>
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M2 2l6 6M8 2L2 8" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
    </div>
  </div>
</header>

<svelte:window onkeydown={(e) => { if (e.key === "F11") { e.preventDefault(); void winFullscreen(); } }} />
