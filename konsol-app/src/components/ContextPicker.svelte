<script lang="ts">
  import { openFolder } from "../lib/backend";
  import { activeThread, consoleState, setThreadProject, toggleThreadNote } from "../lib/store.svelte";
  import { notebook } from "../lib/notes.svelte";

  const thread = $derived(activeThread());
  let projectOpen = $state(false);
  let notesOpen = $state(false);
  let message = $state("");

  const project = $derived(consoleState.projects.find((p) => p.id === thread.projectId));
  const picked = $derived(thread.noteIds?.length ?? 0);

  async function chooseProject(id: string | undefined) {
    setThreadProject(thread.id, id);
    message = "";
    const folder = consoleState.projects.find((p) => p.id === id)?.folder?.trim();
    if (folder) {
      try {
        consoleState.workFolder = await openFolder(folder);
      } catch (e) {
        message = `The project folder could not be opened: ${e instanceof Error ? e.message : String(e)}`;
        return;
      }
    }
    projectOpen = false;
  }
</script>

<div class="folder-wrap">
  <button type="button" class="composer-chip folder-trigger" class:on={Boolean(project)} aria-expanded={projectOpen} aria-haspopup="dialog" title="Use a project in this chat" onclick={() => { projectOpen = !projectOpen; notesOpen = false; }}>
    <svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><rect x="2" y="3" width="12" height="10" rx="1.5"/><path d="M2 6.5h12"/></svg>
    <span>{project ? project.name : "Project"}</span>
  </button>
  {#if projectOpen}
    <div class="folder-pop" role="dialog" aria-label="Project for this chat">
      <div class="pick-list">
        <button type="button" class:on={!project} onclick={() => chooseProject(undefined)}>No project</button>
        {#each consoleState.projects as p (p.id)}
          <button type="button" class:on={p.id === thread.projectId} onclick={() => chooseProject(p.id)}>{p.name}</button>
        {/each}
      </div>
      {#if message}<p class="folder-error" role="alert">{message}</p>{/if}
      <p>The notes of this project go to the model in this chat. If the project has a folder, the model can read it (read only).</p>
    </div>
  {/if}
</div>

<div class="folder-wrap">
  <button type="button" class="composer-chip folder-trigger" class:on={picked > 0} aria-expanded={notesOpen} aria-haspopup="dialog" title="Choose notes for this chat" onclick={() => { notesOpen = !notesOpen; projectOpen = false; }}>
    <svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="M3 2.5h7l3 3v8H3z"/><path d="M6 8h4M6 10.5h4"/></svg>
    <span>{picked > 0 ? `Notes ${picked}` : "Notes"}</span>
  </button>
  {#if notesOpen}
    <div class="folder-pop" role="dialog" aria-label="Notes for this chat">
      <div class="pick-list">
        {#each notebook.notes as n (n.id)}
          <label class="pick-note">
            <input type="checkbox" checked={thread.noteIds?.includes(n.id) ?? false} onchange={() => toggleThreadNote(thread.id, n.id)} />
            <span>{n.title || "Untitled note"}</span>
          </label>
        {/each}
        {#if notebook.notes.length === 0}<p>No notes yet. Write one in the Notebook.</p>{/if}
      </div>
      <p>The notes you tick go to the model in this chat. What it reads is sent to SubQ.</p>
    </div>
  {/if}
</div>

<style>
  .pick-list { display: flex; flex-direction: column; gap: 4px; max-height: 220px; overflow-y: auto; }
  .pick-list button { text-align: left; height: 28px; padding: 0 10px; border: 1px solid var(--border); border-radius: 7px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
  .pick-list button:hover { background: var(--surface-hover); }
  .pick-list button.on { border-color: #8b5cf6; background: rgba(139, 92, 246, .2); }
  .pick-note { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--text); padding: 4px 2px; cursor: pointer; }
</style>
