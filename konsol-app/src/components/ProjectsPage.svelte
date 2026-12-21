<script lang="ts">
  import { projectFilesList, projectFilesDir, projectFileAdd, projectFileDelete, type ProjectFile } from "../lib/backend";
  import Select from "./Select.svelte";
  import {
    activeProject,
    consoleState,
    createProject,
    deleteProject,
    openProject,
    openThread,
    readUsage,
    renameProject,
    startNewChat,
    type Project,
    type UsageRecord,
  } from "../lib/store.svelte";

  const nf = new Intl.NumberFormat("en-US");
  const fmt = (n: number) => nf.format(Math.round(n));
  const short = (n: number) =>
    n >= 1e6 ? `${(n / 1e6).toFixed(1)}M` : n >= 1e3 ? `${(n / 1e3).toFixed(1)}K` : fmt(n);
  const mins = (ms: number) =>
    ms < 60_000
      ? `${Math.round(ms / 1000)}s`
      : ms < 3_600_000
        ? `${fmt(ms / 60_000)}m`
        : `${(ms / 3_600_000).toFixed(1)}h`;
  const tok = (r: UsageRecord) => r.tokIn + r.tokOut + r.tokReason;
  const DAY = 86_400_000;
  const startOfDay = () => {
    const d = new Date();
    d.setHours(0, 0, 0, 0);
    return d.getTime();
  };
  const fmtDate = (ts: number) =>
    new Date(ts).toLocaleDateString("en-US", { month: "short", day: "numeric" });
  const fmtDateTime = (ts: number) =>
    new Date(ts).toLocaleString("en-US", {
      month: "short",
      day: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });

  // List controls
  let searchQuery = $state("");
  let sortMode: "recent" | "name" | "active" = $state("recent");

  // New project form
  let showCreateForm = $state(false);
  let newName = $state("");
  let newDesc = $state("");
  let newFolder = $state("");

  // Detail edit & delete confirm state
  let editing = $state(false);
  let editName = $state("");
  let editDesc = $state("");
  let editFolder = $state("");
  let confirmingDelete = $state(false);

  const selectedProject = $derived(activeProject());

  let files = $state<ProjectFile[]>([]);
  let filesDir = $state("");
  let filesError = $state("");
  let filesBusy = $state(false);
  let confirmFile = $state<string | null>(null);
  let fileInput = $state<HTMLInputElement>();
  let fileSession = 0;

  $effect(() => {
    const id = selectedProject?.id;
    const session = ++fileSession;
    files = [];
    filesDir = id ? `~/Savant-Harness-Projects/${id}/` : "";
    filesError = "";
    confirmFile = null;
    filesBusy = Boolean(id);
    if (id) void loadFiles(id, session);
  });

  async function loadFiles(id: string, session: number) {
    try {
      const [dir, list] = await Promise.all([projectFilesDir(id), projectFilesList(id)]);
      if (session !== fileSession) return;
      filesDir = dir;
      files = list;
    } catch (e) {
      if (session === fileSession) filesError = String(e);
    } finally {
      if (session === fileSession) filesBusy = false;
    }
  }

  async function uploadFiles(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const picked = Array.from(input.files ?? []);
    input.value = "";
    const id = selectedProject?.id;
    if (!id || filesBusy || !picked.length) return;
    const session = fileSession;
    filesBusy = true;
    filesError = "";
    confirmFile = null;
    const errors: string[] = [];
    for (const file of picked) {
      try { await projectFileAdd(id, file); }
      catch (e) { errors.push(`${file.name}: ${String(e)}`); }
    }
    if (session !== fileSession) return;
    filesError = errors.join("\n");
    await loadFiles(id, session);
  }

  async function deleteFile(name: string) {
    const id = selectedProject?.id;
    if (!id || filesBusy) return;
    if (confirmFile !== name) { confirmFile = name; return; }
    const session = fileSession;
    confirmFile = null;
    filesBusy = true;
    filesError = "";
    try { await projectFileDelete(id, name); }
    catch (e) { if (session === fileSession) filesError = String(e); }
    if (session === fileSession) await loadFiles(id, session);
  }

  // Reset inline edit/confirm states whenever the selected project changes
  $effect(() => {
    const p = selectedProject;
    editing = false;
    confirmingDelete = false;
    if (p) {
      editName = p.name;
      editDesc = p.description;
      editFolder = p.folder;
    }
  });

  const usageRecords = $derived.by((): UsageRecord[] => {
    void consoleState.usageVersion;
    return readUsage();
  });

  interface ProjectStats {
    chats: number;
    requests: number;
    tokens: number;
    activeMs: number;
    lastActivity: number;
    topModel: string;
  }

  function statsFor(project: Project): ProjectStats {
    const threads = consoleState.threads.filter((t) => t.projectId === project.id);
    const recs = usageRecords.filter((r) => r.project === project.name);
    let tokens = 0;
    let activeMs = 0;
    let lastUsage = 0;
    const modelCounts = new Map<string, number>();

    for (const r of recs) {
      tokens += tok(r);
      activeMs += r.activeMs;
      if (r.at > lastUsage) lastUsage = r.at;
      modelCounts.set(r.model, (modelCounts.get(r.model) ?? 0) + 1);
    }

    let lastThread = 0;
    for (const t of threads) {
      if (t.updatedAt > lastThread) lastThread = t.updatedAt;
    }

    let topModel = "—";
    let topCount = 0;
    for (const [m, count] of modelCounts) {
      if (count > topCount) {
        topCount = count;
        topModel = m;
      }
    }

    return {
      chats: threads.length,
      requests: recs.length,
      tokens,
      activeMs,
      lastActivity: Math.max(project.updatedAt, lastUsage, lastThread),
      topModel,
    };
  }

  const projectCards = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    const list = consoleState.projects
      .filter((p) => {
        if (!q) return true;
        return (
          p.name.toLowerCase().includes(q) ||
          p.description.toLowerCase().includes(q) ||
          p.folder.toLowerCase().includes(q)
        );
      })
      .map((project) => ({ project, stats: statsFor(project) }));

    list.sort((a, b) => {
      if (sortMode === "name") return a.project.name.localeCompare(b.project.name);
      if (sortMode === "active") {
        return (
          b.stats.activeMs - a.stats.activeMs ||
          b.stats.tokens - a.stats.tokens ||
          b.stats.lastActivity - a.stats.lastActivity
        );
      }
      return b.stats.lastActivity - a.stats.lastActivity;
    });
    return list;
  });

  const detailStats = $derived(selectedProject ? statsFor(selectedProject) : null);

  const detailThreads = $derived.by(() => {
    if (!selectedProject) return [];
    return consoleState.threads
      .filter((t) => t.projectId === selectedProject.id)
      .sort((a, b) => b.updatedAt - a.updatedAt);
  });

  const detailDays = $derived.by(() => {
    const out: { label: string; day: string; tokens: number; calls: number }[] = [];
    if (!selectedProject) return out;
    const recs = usageRecords.filter((r) => r.project === selectedProject.name);
    const s = startOfDay();
    for (let i = 13; i >= 0; i--) {
      const from = s - i * DAY;
      const to = from + DAY;
      const dayRecs = recs.filter((r) => r.at >= from && r.at < to);
      const tokens = dayRecs.reduce((n, r) => n + tok(r), 0);
      const d = new Date(from);
      out.push({
        label: d.toLocaleDateString("en-US", { month: "short", day: "numeric" }),
        day: String(d.getDate()),
        tokens,
        calls: dayRecs.length,
      });
    }
    return out;
  });

  const detailMaxDay = $derived(Math.max(1, ...detailDays.map((d) => d.tokens)));

  function handleCreate(e: SubmitEvent): void {
    e.preventDefault();
    if (!newName.trim()) return;
    const created = createProject({
      name: newName,
      description: newDesc,
      folder: newFolder,
    });
    newName = "";
    newDesc = "";
    newFolder = "";
    showCreateForm = false;
    openProject(created.id);
  }

  function startEdit(): void {
    if (!selectedProject) return;
    editName = selectedProject.name;
    editDesc = selectedProject.description;
    editFolder = selectedProject.folder;
    editing = true;
  }

  function saveEdit(e: SubmitEvent): void {
    e.preventDefault();
    if (!selectedProject || !editName.trim()) return;
    renameProject(selectedProject.id, {
      name: editName,
      description: editDesc,
      folder: editFolder,
    });
    editing = false;
  }

  function confirmDelete(): void {
    if (!selectedProject) return;
    deleteProject(selectedProject.id);
    confirmingDelete = false;
  }
</script>

<div class="pp">
  {#if selectedProject && detailStats}
    <div class="pp-wrap">
      <div class="detail-top">
        <button type="button" class="btn-ghost" onclick={() => openProject(null)}>
          ← All projects
        </button>
        <div class="detail-actions">
          <button
            type="button"
            class="btn-solid"
            onclick={() => startNewChat(selectedProject.id)}
          >
            + New chat in this project
          </button>
          {#if !confirmingDelete}
            <button
              type="button"
              class="btn-danger"
              onclick={() => (confirmingDelete = true)}
            >
              Delete project
            </button>
          {/if}
        </div>
      </div>

      {#if confirmingDelete}
        <div class="confirm-bar" role="alert">
          <span>Delete <strong>{selectedProject.name}</strong>? Existing chats will be kept.</span>
          <div class="confirm-btns">
            <button type="button" class="btn-ghost" onclick={() => (confirmingDelete = false)}>
              Cancel
            </button>
            <button type="button" class="btn-danger-fill" onclick={confirmDelete}>
              Confirm delete
            </button>
          </div>
        </div>
      {/if}

      <section class="card hero">
        {#if editing}
          <form class="form-grid" onsubmit={saveEdit}>
            <label class="field">
              <span>Project name</span>
              <input type="text" required bind:value={editName} placeholder="Project name" />
            </label>
            <label class="field">
              <span>Description</span>
              <textarea rows="2" bind:value={editDesc} placeholder="Short summary of this project…"></textarea>
            </label>
            <label class="field">
              <span>Local folder path</span>
              <input
                type="text"
                class="mono"
                bind:value={editFolder}
                placeholder="~/Desktop/my-project"
                spellcheck="false"
              />
            </label>
            <div class="form-actions">
              <button type="button" class="btn-ghost" onclick={() => (editing = false)}>Cancel</button>
              <button type="submit" class="btn-solid">Save changes</button>
            </div>
          </form>
        {:else}
          <div class="hero-head">
            <div class="hero-title-wrap">
              <div class="proj-ico lg" aria-hidden="true">
                <svg viewBox="0 0 16 16" width="16" height="16">
                  <path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h3l1.3 1.5h4.7A1.5 1.5 0 0 1 14 6v5.5a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 2 11.5v-7Z" fill="none" stroke="currentColor" stroke-width="1.2" />
                </svg>
              </div>
              <div>
                <h1>{selectedProject.name}</h1>
                <p class="hero-meta">
                  Created {fmtDate(selectedProject.createdAt)} · Last activity {fmtDate(detailStats.lastActivity)}
                </p>
              </div>
            </div>
            <button type="button" class="btn-ghost" onclick={startEdit}>Edit</button>
          </div>
          {#if selectedProject.description}
            <p class="hero-desc">{selectedProject.description}</p>
          {/if}
          {#if selectedProject.folder}
            <p class="hero-folder mono">{selectedProject.folder}</p>
          {/if}
        {/if}
      </section>

      <section class="kpis" aria-label="Project summary">
        <div class="kpi">
          <span>Chats</span>
          <b>{fmt(detailStats.chats)}</b>
        </div>
        <div class="kpi">
          <span>Requests</span>
          <b>{fmt(detailStats.requests)}</b>
        </div>
        <div class="kpi">
          <span>Tokens</span>
          <b>{short(detailStats.tokens)}</b>
        </div>
        <div class="kpi">
          <span>Work time</span>
          <b>{detailStats.activeMs ? mins(detailStats.activeMs) : "0s"}</b>
        </div>
        <div class="kpi">
          <span>Top model</span>
          <b class="sm">{detailStats.topModel}</b>
        </div>
      </section>

      <section class="card">
        <div class="card-h">
          <h2>Project files <small>{fmt(files.length)}</small></h2>
          <input type="file" multiple hidden bind:this={fileInput} onchange={uploadFiles} />
          <button type="button" class="btn-ghost" disabled={filesBusy} onclick={() => fileInput?.click()}>Upload files</button>
        </div>
        <p class="hero-folder mono">{filesDir}</p>
        <p class="muted-sm file-note">Chats in this project can read these files (read only). What the model reads is sent to SubQ.</p>
        {#if filesError}<p class="file-error" role="alert">{filesError}</p>{/if}
        {#if files.length}
          <ul class="chat-list">
            {#each files as file (file.name)}
              <li class="file-row">
                <div class="file-info">
                  <div class="chat-title" title={file.name}>{file.name}</div>
                  <div class="chat-meta">{fmt(file.size)} bytes</div>
                </div>
                {#if confirmFile === file.name}
                  <button type="button" class="btn-ghost" onclick={() => (confirmFile = null)}>Cancel</button>
                {/if}
                <button type="button" class="btn-danger" disabled={filesBusy} onclick={() => deleteFile(file.name)}>{confirmFile === file.name ? "Confirm delete" : "Delete"}</button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="muted-sm">{filesBusy ? "Loading files…" : "No files uploaded yet."}</p>
        {/if}
      </section>

      <div class="detail-grid">
        <section class="card">
          <div class="card-h">
            <h2>Project chats <small>{fmt(detailThreads.length)}</small></h2>
          </div>
          {#if detailThreads.length === 0}
            <div class="empty-box">
              <p>No chats in this project yet.</p>
              <button
                type="button"
                class="btn-ghost"
                onclick={() => startNewChat(selectedProject.id)}
              >
                + New chat in this project
              </button>
            </div>
          {:else}
            <ul class="chat-list">
              {#each detailThreads as thread (thread.id)}
                <li>
                  <button
                    type="button"
                    class="chat-row"
                    onclick={() => openThread(thread.id)}
                  >
                    <span class="chat-title">{thread.title}</span>
                    <span class="chat-meta">
                      <span>{thread.area === "work" ? "Work" : "Chat"}</span>
                      <span>·</span>
                      <span>{thread.messages.length} {thread.messages.length === 1 ? "message" : "messages"}</span>
                      <span>·</span>
                      <span>{fmtDateTime(thread.updatedAt)}</span>
                    </span>
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </section>

        <section class="card">
          <div class="card-h">
            <h2>Last 14 days</h2>
            <span class="muted-sm">Daily tokens</span>
          </div>
          <div class="mini-bars" aria-label="Last 14 days tokens">
            {#each detailDays as d (d.label)}
              <div class="bar-col" title="{d.label}: {fmt(d.tokens)} tokens · {d.calls} {d.calls === 1 ? 'request' : 'requests'}">
                <div class="bar-track">
                  <i style="height:{d.tokens ? Math.max(6, (d.tokens / detailMaxDay) * 100) : 0}%"></i>
                </div>
                <span>{d.day}</span>
              </div>
            {/each}
          </div>
        </section>
      </div>
    </div>
  {:else}
    <div class="pp-wrap">
      <header class="pp-head">
        <div>
          <h1>Projects</h1>
          <p class="pp-sub">
            {consoleState.projects.length === 0
              ? "Organize chats, local folder references, and usage by project."
              : `${fmt(consoleState.projects.length)} ${consoleState.projects.length === 1 ? "project" : "projects"}`}
          </p>
        </div>

        <div class="pp-tools">
          <label class="visually-hidden" for="projects-search">Search projects</label>
          <input
            id="projects-search"
            class="pp-search"
            type="search"
            placeholder="Search projects…"
            autocomplete="off"
            bind:value={searchQuery}
          />
          <Select bind:value={sortMode} label="Sort projects" options={[{ value: "recent", label: "Recent" }, { value: "name", label: "Name" }, { value: "active", label: "Most active" }]} />
          <button
            type="button"
            class="btn-solid"
            onclick={() => (showCreateForm = !showCreateForm)}
          >
            {showCreateForm ? "Close" : "+ New project"}
          </button>
        </div>
      </header>

      {#if showCreateForm}
        <section class="card create-card" aria-label="New project">
          <h2>New project</h2>
          <form class="form-grid" onsubmit={handleCreate}>
            <label class="field">
              <span>Name</span>
              <input
                type="text"
                required
                bind:value={newName}
                placeholder="e.g. Savant Harness"
              />
            </label>
            <label class="field">
              <span>Description</span>
              <textarea
                rows="2"
                bind:value={newDesc}
                placeholder="What are you working on in this project?"
              ></textarea>
            </label>
            <label class="field">
              <span>Local folder path (optional)</span>
              <input
                type="text"
                class="mono"
                bind:value={newFolder}
                placeholder="~/Desktop/my-project"
                spellcheck="false"
              />
            </label>
            <div class="form-actions">
              <button type="button" class="btn-ghost" onclick={() => (showCreateForm = false)}>
                Cancel
              </button>
              <button type="submit" class="btn-solid">Create project</button>
            </div>
          </form>
        </section>
      {/if}

      {#if projectCards.length === 0}
        <div class="empty-grid">
          {#if consoleState.projects.length === 0}
            <p>No projects yet.</p>
            <button type="button" class="btn-solid" onclick={() => (showCreateForm = true)}>
              + New project
            </button>
          {:else}
            <p>No matching projects.</p>
          {/if}
        </div>
      {:else}
        <div class="cards-grid">
          {#each projectCards as { project, stats } (project.id)}
            <button
              type="button"
              class="proj-card"
              onclick={() => openProject(project.id)}
            >
              <div class="proj-card-top">
                <div class="proj-ico" aria-hidden="true">
                  <svg viewBox="0 0 16 16" width="15" height="15">
                    <path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h3l1.3 1.5h4.7A1.5 1.5 0 0 1 14 6v5.5a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 2 11.5v-7Z" fill="none" stroke="currentColor" stroke-width="1.2" />
                  </svg>
                </div>
                <div class="proj-card-title">
                  <h3>{project.name}</h3>
                  <span class="proj-date">{fmtDate(stats.lastActivity)}</span>
                </div>
              </div>

              {#if project.description}
                <p class="proj-desc">{project.description}</p>
              {/if}

              {#if project.folder}
                <p class="proj-folder mono">{project.folder}</p>
              {/if}

              <div class="proj-stats">
                <span>{fmt(stats.chats)} {stats.chats === 1 ? "chat" : "chats"}</span>
                <span>·</span>
                <span>{stats.activeMs ? mins(stats.activeMs) : "0s"}</span>
                <span>·</span>
                <span>{short(stats.tokens)} tokens</span>
              </div>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .pp {
    min-height: 100%;
    background: var(--bg);
    color: var(--text);
    padding: 28px 32px 40px;
  }
  .pp-wrap {
    max-width: 980px;
    margin: 0 auto;
    display: grid;
    gap: 18px;
  }

  .pp-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    gap: 16px;
    flex-wrap: wrap;
  }
  .pp-head h1 {
    font-size: 24px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .pp-sub {
    font-size: 12.5px;
    color: var(--muted);
    margin-top: 3px;
  }
  .pp-tools {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .pp-search {
    width: 210px;
    height: 32px;
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 0 10px;
    font-size: 12.5px;
  }
  .pp-search:focus {
    outline: none;
    border-color: var(--border-strong);
  }

  .btn-solid,
  .btn-ghost,
  .btn-danger,
  .btn-danger-fill {
    height: 32px;
    padding: 0 13px;
    border-radius: 8px;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    white-space: nowrap;
  }
  .btn-solid {
    border: 1px solid var(--accent);
    background: var(--accent);
    color: var(--accent-fg);
  }
  .btn-solid:hover {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }
  .btn-ghost {
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
  }
  .btn-ghost:hover {
    background: var(--surface-hover);
    border-color: var(--border-strong);
  }
  .btn-danger {
    border: 1px solid var(--border);
    background: transparent;
    color: var(--err);
  }
  .btn-danger:hover {
    background: var(--err-soft);
    border-color: var(--err);
  }
  .btn-danger-fill {
    border: 1px solid var(--err);
    background: var(--err);
    color: var(--bg);
  }

  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 16px 18px;
    min-width: 0;
  }
  .card-h {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    margin-bottom: 12px;
  }
  .card-h h2 {
    font-size: 13.5px;
    font-weight: 700;
  }
  .card-h h2 small {
    font-weight: 500;
    color: var(--muted);
    margin-left: 6px;
  }
  .muted-sm {
    font-size: 11.5px;
    color: var(--muted);
  }

  .create-card h2 {
    font-size: 14px;
    font-weight: 700;
    margin-bottom: 12px;
  }
  .form-grid {
    display: grid;
    gap: 10px;
  }
  .field {
    display: grid;
    gap: 4px;
  }
  .field span {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted);
  }
  .field input,
  .field textarea {
    width: 100%;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--bg);
    color: var(--text);
    padding: 7px 10px;
    font-size: 13px;
  }
  .field input:focus,
  .field textarea:focus {
    outline: none;
    border-color: var(--border-strong);
  }
  .form-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }

  .cards-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 12px;
  }
  .proj-card {
    text-align: left;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    cursor: pointer;
    min-width: 0;
  }
  .proj-card:hover {
    background: var(--surface-hover);
    border-color: var(--border-strong);
  }
  .proj-card-top {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .proj-ico {
    width: 34px;
    height: 34px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--bg-subtle);
    color: var(--text-secondary);
    display: grid;
    place-items: center;
    flex: none;
  }
  .proj-ico.lg {
    width: 40px;
    height: 40px;
  }
  .proj-card-title {
    min-width: 0;
    flex: 1;
    display: grid;
    gap: 2px;
  }
  .proj-card-title h3 {
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .proj-date {
    font-size: 11.5px;
    color: var(--muted);
  }
  .proj-desc {
    font-size: 12.5px;
    color: var(--text-secondary);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .proj-folder {
    font-size: 11px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .proj-stats {
    margin-top: auto;
    padding-top: 6px;
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .empty-grid,
  .empty-box {
    border: 1px dashed var(--border);
    border-radius: 12px;
    padding: 36px 20px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    color: var(--muted);
    font-size: 13px;
    text-align: center;
  }
  .empty-box {
    padding: 24px 16px;
  }

  /* Detail view */
  .detail-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .detail-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .confirm-bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
    padding: 10px 14px;
    border: 1px solid var(--err);
    border-radius: 10px;
    background: var(--err-soft);
    font-size: 12.5px;
  }
  .confirm-btns {
    display: flex;
    gap: 8px;
  }
  .hero {
    display: grid;
    gap: 10px;
  }
  .hero-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
  }
  .hero-title-wrap {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .hero-title-wrap h1 {
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.015em;
  }
  .hero-meta {
    font-size: 12px;
    color: var(--muted);
    margin-top: 2px;
  }
  .hero-desc {
    font-size: 13px;
    color: var(--text-secondary);
    white-space: pre-wrap;
  }
  .hero-folder {
    font-size: 12px;
    color: var(--muted);
    padding: 6px 10px;
    border-radius: 7px;
    background: var(--bg-subtle);
    border: 1px solid var(--border);
    overflow-wrap: anywhere;
  }

  .kpis {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 10px;
  }
  .kpi {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 12px 14px;
    display: grid;
    gap: 4px;
    min-width: 0;
  }
  .kpi span {
    font-size: 11px;
    color: var(--muted);
  }
  .kpi b {
    font-size: 20px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  .kpi b.sm {
    font-size: 13px;
    overflow-wrap: anywhere;
  }

  .detail-grid {
    display: grid;
    grid-template-columns: 1.3fr 1fr;
    gap: 14px;
    align-items: start;
  }

  .chat-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
  }
  .chat-row {
    width: 100%;
    text-align: left;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: transparent;
    padding: 9px 11px;
    display: grid;
    gap: 3px;
    cursor: pointer;
  }
  .chat-row:hover {
    background: var(--surface-hover);
    border-color: var(--border-strong);
  }
  .chat-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chat-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    color: var(--muted);
    flex-wrap: wrap;
  }

  .file-row {
    display: flex;
    align-items: center;
    gap: 8px;
    border: 1px solid var(--border);
    border-radius: 9px;
    padding: 9px 11px;
  }
  .file-info { flex: 1; min-width: 0; }
  .file-note { margin: 10px 0; }
  .file-error { color: var(--text); white-space: pre-wrap; overflow-wrap: anywhere; margin: 10px 0; }

  .mini-bars {
    display: grid;
    grid-template-columns: repeat(14, minmax(0, 1fr));
    gap: 5px;
    height: 136px;
    align-items: end;
  }
  .bar-col {
    height: 100%;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    align-items: center;
    gap: 5px;
  }
  .bar-track {
    width: 100%;
    flex: 1;
    display: flex;
    align-items: flex-end;
  }
  .bar-track i {
    width: 100%;
    background: var(--text);
    border-radius: 3px 3px 0 0;
    opacity: 0.85;
  }
  .bar-col span {
    font-size: 10px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  @media (max-width: 960px) {
    .kpis {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .detail-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
