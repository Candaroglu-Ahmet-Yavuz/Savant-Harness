<script lang="ts">
  const openDashboardWindow = () => (consoleState.view = consoleState.view === "dashboard" ? "console" : "dashboard");
  const openCalendarWindow = () => (consoleState.view = consoleState.view === "calendar" ? "console" : "calendar");
  let dragging = $state(false);
  function startResize(e: PointerEvent) {
    if (!consoleState.sidebarOpen) return;
    e.preventDefault();
    dragging = true;
    const move = (ev: PointerEvent) => {
      consoleState.sidebarWidth = Math.max(180, Math.min(480, Math.round(ev.clientX)));
    };
    const up = () => {
      dragging = false;
      localStorage.setItem("savant-harness-sbw", String(consoleState.sidebarWidth));
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  }
  import { activeThread, consoleState, deleteProject, deleteThread, openProject, openThread, renameProject, renameThread, startNewChat, toggleTheme } from "../lib/store.svelte";

  type Kind = "project" | "thread";
  let menu: { kind: Kind; id: string } | null = $state(null);
  let editing: { kind: Kind; id: string; value: string } | null = $state(null);
  let confirmDel: { kind: Kind; id: string } | null = $state(null);
  const go = (v: "automations" | "subagents") => (consoleState.view = consoleState.view === v ? "console" : v);

  function toggleMenu(e: MouseEvent, kind: Kind, id: string) {
    e.stopPropagation();
    confirmDel = null;
    menu = menu && menu.kind === kind && menu.id === id ? null : { kind, id };
  }
  function startRename(kind: Kind, id: string, current: string) {
    menu = null;
    editing = { kind, id, value: current };
  }
  function commitRename() {
    if (!editing) return;
    if (editing.kind === "project") renameProject(editing.id, { name: editing.value });
    else renameThread(editing.id, editing.value);
    editing = null;
  }
  function onEditKey(e: KeyboardEvent) {
    if (e.key === "Enter") { e.preventDefault(); commitRename(); }
    else if (e.key === "Escape") { e.preventDefault(); editing = null; }
  }
  function doDelete(kind: Kind, id: string) {
    if (!confirmDel || confirmDel.id !== id) { confirmDel = { kind, id }; return; }
    if (kind === "project") deleteProject(id); else deleteThread(id);
    confirmDel = null; menu = null;
  }
  function focusOnMount(node: HTMLInputElement) { node.focus(); node.select(); }

  const currentThread = $derived(activeThread());

  const recentProjects = $derived.by(() =>
    [...consoleState.projects].sort((a, b) => b.updatedAt - a.updatedAt).slice(0, 6),
  );

  const filteredThreads = $derived.by(() => {
    const q = consoleState.historySearchQuery.trim().toLowerCase();
    return [...consoleState.threads]
      .sort((a, b) => b.updatedAt - a.updatedAt)
      .filter((t) => {
        if (!q) return true;
        return t.title.toLowerCase().includes(q) || t.area.includes(q);
      });
  });

  function projectName(t: { projectId?: string }): string {
    return consoleState.projects.find((p) => p.id === t.projectId)?.name ?? "No project";
  }
  function threadTokens(t: { messages: { text: string; tokIn?: number; tokOut?: number; tokReason?: number }[] }): number {
    return t.messages.reduce((n, m) => n + (m.tokIn !== undefined ? (m.tokIn ?? 0) + (m.tokOut ?? 0) + (m.tokReason ?? 0) : 0), 0);
  }
  function compactTok(n: number): string {
    const f = (v: number, s: string) => `${Number.isInteger(v) ? v : v.toFixed(1)}${s}`;
    if (n >= 1e9) return f(Math.round(n / 1e8) / 10, "B");
    if (n >= 1e6) return f(Math.round(n / 1e5) / 10, "M");
    if (n >= 1e3) return f(Math.round(n / 1e2) / 10, "K");
    return String(n);
  }

  function formatDateGroup(ts: number): string {
    const now = new Date();
    const d = new Date(ts);
    const sameDay =
      now.getFullYear() === d.getFullYear() &&
      now.getMonth() === d.getMonth() &&
      now.getDate() === d.getDate();
    if (sameDay) return "Today";
    return d.toLocaleDateString("en-US", { day: "2-digit", month: "short" });
  }

  function formatTime(ts: number): string {
    return new Date(ts).toLocaleTimeString("en-US", { hour: "2-digit", minute: "2-digit" });
  }
</script>

<svelte:window onclick={() => { menu = null; confirmDel = null; }} />
<aside class="sidebar" class:rail={!consoleState.sidebarOpen} aria-label="Chat history and projects">
  <button type="button" class="side-link newq" onclick={() => startNewChat()} title="New chat">
    <span class="ico" aria-hidden="true">＋</span><span class="lbl">New chat</span>
  </button>

  <section class="sidebar-section side-full" aria-label="Projects">
    <button
      type="button"
      class="sidebar-heading projects-heading-btn"
      class:on={consoleState.view === "projects" && consoleState.activeProjectId === null}
      onclick={() => openProject(null)}
      title="Open Projects"
    >
      PROJECTS
    </button>
    {#if recentProjects.length === 0}
      <p class="sidebar-empty">No projects</p>
    {:else}
      <div class="sidebar-project-list">
        {#each recentProjects as project (project.id)}
          <div class="row-wrap">
            {#if editing && editing.kind === "project" && editing.id === project.id}
              <input class="row-edit" bind:value={editing.value} onkeydown={onEditKey} onblur={commitRename} use:focusOnMount aria-label="Project name" />
            {:else}
              <button
                type="button"
                class="side-link proj-link"
                class:on={consoleState.activeProjectId === project.id}
                onclick={() => openProject(project.id)}
                ondblclick={() => startRename("project", project.id, project.name)}
                title={project.name}
              >
                <span class="ico" aria-hidden="true">▸</span><span class="lbl proj-lbl">{project.name}</span>
              </button>
              <button type="button" class="row-more" aria-label="Project options" onclick={(e) => toggleMenu(e, "project", project.id)}>⋯</button>
            {/if}
            {#if menu && menu.kind === "project" && menu.id === project.id}
              <div class="row-menu" role="menu">
                <button type="button" role="menuitem" onclick={() => startRename("project", project.id, project.name)}>Rename</button>
                <button type="button" role="menuitem" class="danger" onclick={() => doDelete("project", project.id)}>{confirmDel?.id === project.id ? "Click again to delete" : "Delete"}</button>
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
    <button type="button" class="side-link dash-link" class:on={consoleState.view === "dashboard"} onclick={openDashboardWindow} title="Dashboard">
      <span class="ico" aria-hidden="true">▦</span><span class="lbl">Dashboard</span>
    </button>
    <button type="button" class="side-link" class:on={consoleState.view === "calendar"} onclick={openCalendarWindow} title="Calendar">
      <span class="ico" aria-hidden="true">▤</span><span class="lbl">Calendar</span>
    </button>
    <button type="button" class="side-link" class:on={consoleState.view === "automations"} onclick={() => go("automations")} title="Automations">
      <span class="ico" aria-hidden="true">◷</span><span class="lbl">Automations</span>
    </button>
    <button type="button" class="side-link" class:on={consoleState.view === "subagents"} onclick={() => go("subagents")} title="Subagents">
      <span class="ico" aria-hidden="true">◎</span><span class="lbl">Subagents</span>
    </button>
  </section>

  <section class="sidebar-section sidebar-threads side-full" aria-label="Recents">
    <h2 class="sidebar-heading">RECENTS</h2>
    <div class="thread-list">
      {#if filteredThreads.length === 0}
        <p class="sidebar-empty">No matching chats</p>
      {:else}
        {#each filteredThreads as thread (thread.id)}
          {@const isActive = currentThread.id === thread.id}
          <div class="row-wrap">
          {#if editing && editing.kind === "thread" && editing.id === thread.id}
            <input class="row-edit" bind:value={editing.value} onkeydown={onEditKey} onblur={commitRename} use:focusOnMount aria-label="Chat name" />
          {:else}
          <button type="button" class="row-more thread-more" aria-label="Chat options" onclick={(e) => toggleMenu(e, "thread", thread.id)}>⋯</button>
          <button
            type="button"
            class="thread-item"
            aria-current={isActive ? "true" : undefined}
            onclick={() => openThread(thread.id)}
            ondblclick={() => startRename("thread", thread.id, thread.title)}
          >
            <span class="thread-title">{thread.title}</span>
            <span class="thread-meta">
              <span class="thread-proj">{projectName(thread)} · {compactTok(threadTokens(thread))} tok</span>
              <span class="thread-area">{thread.area === "work" ? "Work" : "Chat"}</span>
            </span>
          </button>
          {/if}
          {#if menu && menu.kind === "thread" && menu.id === thread.id}
            <div class="row-menu" role="menu">
              <button type="button" role="menuitem" onclick={() => startRename("thread", thread.id, thread.title)}>Rename</button>
              <button type="button" role="menuitem" class="danger" onclick={() => doDelete("thread", thread.id)}>{confirmDel?.id === thread.id ? "Click again to delete" : "Delete"}</button>
            </div>
          {/if}
          </div>
        {/each}
      {/if}
    </div>
  </section>

  <div class="side-bottom">
    <button type="button" class="side-link" class:on={consoleState.traceOpen} onclick={() => (consoleState.traceOpen = !consoleState.traceOpen)} title="Context panel">
      <span class="ico" aria-hidden="true">◫</span><span class="lbl">Context</span>
    </button>
    <button type="button" class="side-link" onclick={() => (consoleState.settingsOpen = true)} title="Settings">
      <span class="ico" aria-hidden="true">⚙</span><span class="lbl">Settings</span>
    </button>
    <button type="button" class="side-link" onclick={toggleTheme} title="Theme (Ctrl+Shift+L)">
      <span class="ico" aria-hidden="true">{consoleState.theme === "light" ? "☾" : "☀"}</span><span class="lbl">{consoleState.theme === "light" ? "Night" : "Light"}</span>
    </button>
    <div class="side-env"><span class="env-dot" class:on={consoleState.engineConnected} aria-hidden="true"></span><span class="lbl">{consoleState.engineConnected ? "Engine connected" : "Engine not connected"}</span></div>
  </div>
  {#if consoleState.sidebarOpen}
    <div class="sb-resize" class:drag={dragging} role="separator" aria-orientation="vertical" aria-label="Sidebar width" onpointerdown={startResize} ondblclick={() => { consoleState.sidebarWidth = 220; localStorage.setItem("savant-harness-sbw", "220"); }}></div>
  {/if}
</aside>

<style>
  .projects-heading-btn {
    border: 0;
    background: transparent;
    text-align: left;
    cursor: pointer;
    width: 100%;
    border-radius: 6px;
    padding: 4px 6px;
  }
  .projects-heading-btn:hover,
  .projects-heading-btn.on {
    color: var(--text);
    background: var(--accent-soft);
  }
  .sidebar-project-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .proj-link {
    padding: 5px 10px;
    font-size: 12.5px;
  }
  .proj-lbl {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row-wrap { position: relative; }
  .row-more { position: absolute; right: 4px; top: 50%; transform: translateY(-50%); width: 24px; height: 22px; border: 0; border-radius: 6px; background: var(--surface); color: var(--muted); cursor: pointer; opacity: 0; z-index: 2; font-size: 14px; line-height: 1; }
  .thread-more { top: 10px; transform: none; }
  .row-wrap:hover .row-more, .row-more:focus-visible { opacity: 1; }
  .row-more:hover { color: var(--text); }
  .row-menu { position: absolute; right: 4px; top: calc(100% - 4px); z-index: 20; background: var(--surface); border: 1px solid var(--border); border-radius: 9px; padding: 4px; display: grid; min-width: 150px; box-shadow: 0 8px 24px rgba(0,0,0,.35); }
  .row-menu button { border: 0; background: transparent; color: var(--text); text-align: left; font-size: 12.5px; padding: 6px 8px; border-radius: 6px; cursor: pointer; }
  .row-menu button:hover { background: var(--bg); }
  .row-menu .danger { color: #e0574f; }
  .row-edit { width: 100%; height: 30px; border: 1px solid var(--text); border-radius: 7px; background: var(--bg); color: var(--text); padding: 0 8px; font-size: 12.5px; outline: none; }
  .thread-proj { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  :global(.sidebar .thread-item) { padding-top: 5px !important; padding-bottom: 5px !important; gap: 1px !important; }
  :global(.sidebar .thread-list) { gap: 1px !important; }
</style>
