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
  import { activeThread, consoleState, deleteProject, deleteThread, openProject, openThread, renameProject, renameThread, togglePinThread, startNewChat, toggleTheme } from "../lib/store.svelte";

  type Kind = "project" | "thread";
  let menu: { kind: Kind; id: string } | null = $state(null);
  let editing: { kind: Kind; id: string; value: string } | null = $state(null);
  let confirmDel: { kind: Kind; id: string } | null = $state(null);
  const projectChats = (id: string) => consoleState.threads.filter((t) => t.projectId === id && (t.messages.length > 0 || !t.paneOnly)).length;
  const go = (v: "automations" | "subagents" | "notebook") => (consoleState.view = consoleState.view === v ? "console" : v);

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
      // RECENTS follows the Chat / Work switch at the top.
      .filter((t) => t.area === consoleState.area && (!t.paneOnly || t.messages.length > 0))
      .sort((a, b) => Number(!!b.pinned) - Number(!!a.pinned) || b.updatedAt - a.updatedAt)
      .filter((t) => {
        if (!q) return true;
        return t.title.toLowerCase().includes(q) || t.area.includes(q);
      });
  });

  function projectName(t: { projectId?: string }): string {
    return consoleState.projects.find((p) => p.id === t.projectId)?.name ?? "";
  }

  // Folded lists stay folded after a restart.
  const FOLD_KEY = "savant-harness-fold-";
  const opened = $state({
    projects: localStorage.getItem(`${FOLD_KEY}projects`) !== "1",
    recents: localStorage.getItem(`${FOLD_KEY}recents`) !== "1",
  });
  function toggleList(key: "projects" | "recents") {
    opened[key] = !opened[key];
    localStorage.setItem(`${FOLD_KEY}${key}`, opened[key] ? "0" : "1");
  }

  // The order of the sidebar blocks, changed by dragging and remembered.
  const BLOCKS = ["projects", "dashboard", "notebook", "calendar", "automations", "subagents", "recents"] as const;
  type Block = (typeof BLOCKS)[number];
  const ORDER_KEY = "savant-harness-side-order";

  function readOrder(): Block[] {
    try {
      const saved = JSON.parse(localStorage.getItem(ORDER_KEY) ?? "[]") as Block[];
      const known = saved.filter((b) => BLOCKS.includes(b));
      const missing = BLOCKS.filter((b) => !known.includes(b));
      // A new block is placed where the list above puts it (Notebook goes right under Dashboard).
      for (const b of missing) {
        const after = BLOCKS[BLOCKS.indexOf(b) - 1];
        const at = known.indexOf(after);
        if (at >= 0) known.splice(at + 1, 0, b); else known.push(b);
      }
      return known;
    } catch {
      return [...BLOCKS];
    }
  }

  let order = $state(readOrder());
  let moving: Block | null = $state(null);

  const block = (key: Block) => ({
    "data-block": key,
    "data-moving": moving === key ? "true" : undefined,
    style: `order: ${order.indexOf(key)}`,
    onpointerdown: (event: PointerEvent) => startMove(event, key),
  });

  function startMove(event: PointerEvent, key: Block) {
    const target = event.target as HTMLElement;
    if (event.button !== 0 || !target.closest("[data-drag]") || target.closest(".side-fold")) return;
    const startY = event.clientY;
    const list = (event.currentTarget as HTMLElement).parentElement!;

    const move = (e: PointerEvent) => {
      // A few pixels of travel tell a drag from a click.
      if (!moving && Math.abs(e.clientY - startY) < 6) return;
      moving = key;
      const others = order.filter((b) => b !== key);
      const at = others.findIndex((b) => {
        const r = list.querySelector(`[data-block="${b}"]`)!.getBoundingClientRect();
        return e.clientY < r.top + r.height / 2;
      });
      others.splice(at < 0 ? others.length : at, 0, key);
      order = others;
    };
    const end = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
      if (!moving) return;
      moving = null;
      localStorage.setItem(ORDER_KEY, JSON.stringify(order));
      // The click that ends a drag must not also open the item.
      const swallow = (e: Event) => {
        e.stopPropagation();
        e.preventDefault();
      };
      window.addEventListener("click", swallow, { capture: true, once: true });
      setTimeout(() => window.removeEventListener("click", swallow, { capture: true }), 0);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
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

<!-- Clicks inside the menu must not close it, or "Click again to delete" never shows. -->
<svelte:window onclick={(e) => { if ((e.target as HTMLElement | null)?.closest(".row-menu")) return; menu = null; confirmDel = null; }} />
<aside class="sidebar" class:rail={!consoleState.sidebarOpen} aria-label="Chat history and projects">
  <div class="side-brand" title="SubQuadratic">
    <img src={consoleState.theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"} alt="" width="26" height="26" />
    <span class="side-name sq" aria-label="SUBQUADRATIC"><span>SUB</span><span>QUA</span><span>DRA</span><span>TIC</span></span>
  </div>
  <button type="button" class="side-link newq" onclick={() => startNewChat()} title={consoleState.area === "work" ? "New Work" : "New Chat"}>
    <span class="ico" aria-hidden="true">＋</span><span class="lbl">{consoleState.area === "work" ? "New Work" : "New Chat"}</span>
  </button>

  {#snippet fold(key: "projects" | "recents", name: string)}
    <button type="button" class="side-fold" aria-expanded={opened[key]} aria-label={`${opened[key] ? "Hide" : "Show"} ${name}`} title={opened[key] ? "Hide" : "Show"} onclick={() => toggleList(key)}>
      <svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m3 4.5 3 3 3-3"/></svg>
    </button>
  {/snippet}

  <!-- Hold a title and drag it up or down to reorder these blocks. -->
  <div class="side-order side-full" class:moving={moving !== null}>
  <section class="sidebar-section" aria-label="Projects" {...block("projects")}>
    <div class="side-head" data-drag>
      <button
        type="button"
        class="sidebar-heading projects-heading-btn"
        class:on={consoleState.view === "projects" && consoleState.activeProjectId === null}
        onclick={() => openProject(null)}
        title="Open Projects"
      >
        PROJECTS
      </button>
      {@render fold("projects", "projects")}
    </div>
    {#if !opened.projects}
      <!-- folded -->
    {:else if recentProjects.length === 0}
      <p class="sidebar-empty">No projects</p>
    {:else}
      <div class="sidebar-project-list">
        {#each recentProjects as project (project.id)}
          <div class="row-wrap">
            {#if editing && editing.kind === "project" && editing.id === project.id}
              <input class="row-edit" bind:value={() => editing?.value ?? "", (v) => { if (editing) editing.value = v; }} onkeydown={onEditKey} onblur={commitRename} use:focusOnMount aria-label="Project name" />
            {:else}
              <button
                type="button"
                class="side-link proj-link"
                class:on={consoleState.activeProjectId === project.id}
                onclick={() => openProject(project.id)}
                ondblclick={() => startRename("project", project.id, project.name)}
                title={project.name}
              >
                <span class="ico" aria-hidden="true"><svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"><path d="M1.5 4.5a1 1 0 0 1 1-1h3.2l1.3 1.5h6.5a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1z"/></svg></span><span class="lbl proj-lbl">{project.name}</span>
                {#if projectChats(project.id) > 0}<span class="proj-count" title="Chats in this project">{projectChats(project.id)}</span>{/if}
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
  </section>

  <button type="button" class="side-link dash-link" class:on={consoleState.view === "dashboard"} onclick={openDashboardWindow} title="Dashboard" data-drag {...block("dashboard")}>
    <span class="ico" aria-hidden="true">▦</span><span class="lbl">Dashboard</span>
  </button>
  <button type="button" class="side-link" class:on={consoleState.view === "notebook"} onclick={() => go("notebook")} title="Notebook" data-drag {...block("notebook")}>
    <span class="ico" aria-hidden="true">✎</span><span class="lbl">Notebook</span>
  </button>
  <button type="button" class="side-link" class:on={consoleState.view === "calendar"} onclick={openCalendarWindow} title="Calendar" data-drag {...block("calendar")}>
    <span class="ico" aria-hidden="true">▤</span><span class="lbl">Calendar</span>
  </button>
  <button type="button" class="side-link" class:on={consoleState.view === "automations"} onclick={() => go("automations")} title="Automations" data-drag {...block("automations")}>
    <span class="ico" aria-hidden="true">◷</span><span class="lbl">Automations</span>
  </button>
  <button type="button" class="side-link" class:on={consoleState.view === "subagents"} onclick={() => go("subagents")} title="Subagents" data-drag {...block("subagents")}>
    <span class="ico" aria-hidden="true">◎</span><span class="lbl">Subagents</span>
  </button>

  <section class="sidebar-section sidebar-threads" aria-label="Recents" {...block("recents")}>
    <div class="side-head" data-drag>
      <h2 class="sidebar-heading">RECENTS</h2>
      {@render fold("recents", "recent chats")}
    </div>
    <div class="thread-list">
      {#if !opened.recents && !consoleState.historySearchQuery.trim()}
        <!-- folded; a search still shows its matches -->
      {:else if filteredThreads.length === 0}
        <p class="sidebar-empty">No matching chats</p>
      {:else}
        {#each filteredThreads as thread (thread.id)}
          {@const isActive = currentThread.id === thread.id}
          <div class="row-wrap">
          {#if editing && editing.kind === "thread" && editing.id === thread.id}
            <input class="row-edit" bind:value={() => editing?.value ?? "", (v) => { if (editing) editing.value = v; }} onkeydown={onEditKey} onblur={commitRename} use:focusOnMount aria-label="Chat name" />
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
              {#if projectName(thread)}<span class="thread-proj">{projectName(thread)} ·&nbsp;</span>{/if}
              {#if thread.pinned}<span class="thread-proj">Pinned ·&nbsp;</span>{/if}<span class="thread-area">{thread.area === "work" ? "Work" : "Chat"}</span>
            </span>
          </button>
          {/if}
          {#if menu && menu.kind === "thread" && menu.id === thread.id}
            <div class="row-menu" role="menu">
              <button type="button" role="menuitem" onclick={() => { togglePinThread(thread.id); menu = null; }}>{thread.pinned ? "Unpin" : "Pin"}</button>
              <button type="button" role="menuitem" onclick={() => startRename("thread", thread.id, thread.title)}>Rename</button>
              <button type="button" role="menuitem" class="danger" onclick={() => doDelete("thread", thread.id)}>{confirmDel?.id === thread.id ? "Click again to delete" : "Delete"}</button>
            </div>
          {/if}
          </div>
        {/each}
      {/if}
    </div>
  </section>
  </div>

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

  .row-wrap:hover .row-more, .row-more:focus-visible { opacity: 1; }
  .row-more:hover { color: var(--text); }
  .row-menu { position: absolute; right: 4px; top: calc(100% - 4px); z-index: 20; background: var(--surface); border: 1px solid var(--border); border-radius: 9px; padding: 4px; display: grid; min-width: 150px; box-shadow: 0 8px 24px rgba(0,0,0,.35); }
  .row-menu button { border: 0; background: transparent; color: var(--text); text-align: left; font-size: 12.5px; padding: 6px 8px; border-radius: 6px; cursor: pointer; }
  .row-menu button:hover { background: var(--bg); }
  .row-menu .danger { color: #e0574f; }
  .row-edit { width: 100%; height: 30px; border: 1px solid var(--text); border-radius: 7px; background: var(--bg); color: var(--text); padding: 0 8px; font-size: 12.5px; outline: none; }
  .thread-proj { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  /* One thin row per chat: title on the left, Chat / Work on the right. */
  :global(.sidebar .thread-item) { flex-direction: row !important; align-items: center; gap: 8px !important; padding-top: 3px !important; padding-bottom: 3px !important; }
  :global(.sidebar .thread-item .thread-title) { flex: 1; min-width: 0; }
  :global(.sidebar .thread-item .thread-meta) { flex: none; max-width: 55%; }
  .thread-more { top: 50%; }
  :global(.sidebar .thread-list) { gap: 1px !important; }
</style>
