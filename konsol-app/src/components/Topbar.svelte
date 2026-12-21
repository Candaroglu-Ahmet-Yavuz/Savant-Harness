<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { hasTauriRuntime } from "../lib/backend";
  import { consoleState, setArea, startNewChat } from "../lib/store.svelte";
  import { applyPaneLayout, paneState } from "../lib/panes.svelte";
  import LayoutMenu from "./LayoutMenu.svelte";
  import TabBar from "./TabBar.svelte";

  let { reserveWindowEdges = false }: { reserveWindowEdges?: boolean } = $props();
  let menu: "broadcast" | "layout" | null = $state(null);

  function toggleMenu(which: "broadcast" | "layout") {
    menu = menu === which ? null : which;
  }
  function pick(key: string) {
    applyPaneLayout(key, menu === "broadcast");
    menu = null;
  }
  function closeMenuOutside(event: MouseEvent) {
    if (menu && !(event.target as HTMLElement | null)?.closest(".view-controls")) menu = null;
  }
  function onKeydown(event: KeyboardEvent) {
    if (event.key === "F11") {
      event.preventDefault();
      void winFullscreen();
    } else if (event.key === "Escape") {
      menu = null;
    }
  }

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

<header class="topbar" class:resize-inset={reserveWindowEdges} data-tauri-drag-region>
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
    <button type="button" class="tb-btn tb-newtab" title="New tab" aria-label="New tab" onclick={() => startNewChat()}>
      <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><path d="M8 3v10M3 8h10" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>
    </button>
    <TabBar />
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
    <div class="view-controls" aria-label="View controls">
      {#if consoleState.area === "chat"}
        <button type="button" class="view-btn" class:on={paneState.tree !== null && paneState.broadcast} aria-haspopup="menu" aria-expanded={menu === "broadcast"} aria-label="Broadcast" title="Broadcast" onclick={() => toggleMenu("broadcast")}>
          <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.3"><circle cx="4" cy="8" r="1.8"/><circle cx="12" cy="3.5" r="1.8"/><circle cx="12" cy="12.5" r="1.8"/><path d="M5.6 7.1 10.4 4.4M5.6 8.9l4.8 2.7"/></svg>
        </button>
        <button type="button" class="view-btn" class:on={paneState.tree !== null && !paneState.broadcast} aria-haspopup="menu" aria-expanded={menu === "layout"} aria-label="Layout" title="Layout" onclick={() => toggleMenu("layout")}>
          <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.3"><rect x="1.5" y="1.5" width="5" height="5" rx="1"/><rect x="9.5" y="1.5" width="5" height="5" rx="1"/><rect x="1.5" y="9.5" width="5" height="5" rx="1"/><rect x="9.5" y="9.5" width="5" height="5" rx="1"/></svg>
        </button>
      {/if}
      <button type="button" class="win-btn" aria-label="Full screen" title="Full screen (F11)" onclick={winFullscreen}>
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M1 3.5V1h2.5M6.5 1H9v2.5M9 6.5V9H6.5M3.5 9H1V6.5" fill="none" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      {#if menu && consoleState.area === "chat"}
        <LayoutMenu
          title={menu === "broadcast" ? "Broadcast" : "Layout"}
          active={paneState.tree === null ? "1" : paneState.broadcast === (menu === "broadcast") ? paneState.preset : null}
          onpick={pick}
        />
      {/if}
    </div>
    <div class="win-controls" aria-label="Window controls">
      <button type="button" class="win-btn" aria-label="Minimize" title="Minimize" onclick={winMinimize}>
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M1 5h8" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      <button type="button" class="win-btn" aria-label="Maximize" title="Maximize" onclick={winMaximize}>
        <svg viewBox="0 0 10 10" width="10" height="10"><rect x="1.5" y="1.5" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      <button type="button" class="win-btn win-close" aria-label="Close" title="Close" onclick={winClose}>
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M2 2l6 6M8 2L2 8" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
    </div>
  </div>
</header>

<svelte:window onkeydown={onKeydown} onclick={closeMenuOutside} />

<style>
  .resize-inset { padding-top: 6px; }
</style>
