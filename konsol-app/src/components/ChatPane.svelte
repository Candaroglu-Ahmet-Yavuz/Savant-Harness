<script lang="ts">
  import { tick } from "svelte";
  import { EFFORTS, effortForModel, effortLabel } from "../lib/catalog";
  import { closePane, focusPane, paneById, paneState, sendPane, toggleZoom, visiblePanes } from "../lib/panes.svelte";
  import { openContextMenu } from "../lib/context-menu.svelte";
  import Composer from "./Composer.svelte";
  import MessageBody from "./MessageBody.svelte";
  import MessageActions from "./MessageActions.svelte";
  import ModelMenu from "./ModelMenu.svelte";
  import { busyThreads, consoleState, estimateCostUsd, formatUsd, regenerateLast } from "../lib/store.svelte";

  let { id }: { id: number } = $props();

  const pane = $derived(paneById(id));
  const index = $derived(visiblePanes().findIndex((p) => p.id === id));
  const thread = $derived(consoleState.threads.find((t) => t.id === pane?.threadId));
  const messages = $derived(thread?.messages ?? []);
  const busy = $derived(Boolean(pane && busyThreads[pane.threadId]));
  let logEl: HTMLDivElement | null = $state(null);

  // The list is fixed to the window, so a small pane cannot clip it.
  let menuAt: string | null = $state(null);

  function toggleModels(event: MouseEvent): void {
    if (menuAt) {
      menuAt = null;
      return;
    }
    const r = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const width = 460;
    const left = Math.max(8, Math.min(window.innerWidth - width - 8, r.left + (r.width - width) / 2));
    const below = window.innerHeight - r.bottom - 60;
    const up = below < 320 && r.top > below;
    const height = Math.min(640, up ? r.top - 12 : below);
    menuAt = `left:${left}px;width:${width}px;max-height:${height}px;${up ? `bottom:${window.innerHeight - r.top + 4}px` : `top:${r.bottom + 4}px`}`;
  }

  function pickModel(id: string): void {
    if (pane) {
      pane.modelId = id;
      pane.effort = effortForModel(id) ?? pane.effort;
    }
    menuAt = null;
  }

  // Our own list: the system's drop-down ignores the app's theme.
  let effortAt: string | null = $state(null);

  function toggleEfforts(event: MouseEvent): void {
    if (effortAt) {
      effortAt = null;
      return;
    }
    const r = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const up = window.innerHeight - r.bottom < 180;
    effortAt = `left:${r.left}px;width:${r.width}px;${up ? `bottom:${window.innerHeight - r.top + 4}px` : `top:${r.bottom + 4}px`}`;
  }

  function pickEffort(level: (typeof EFFORTS)[number]): void {
    if (pane) pane.effort = level;
    effortAt = null;
  }

  function closeModels(event: Event): void {
    if (event instanceof KeyboardEvent && event.key !== "Escape") return;
    const target = event.target as HTMLElement | null;
    // A click on one list or its button leaves that one open and closes the other.
    const keep = event.type === "click" ? target : null;
    if (!keep?.closest(".pane-models, .pane-model")) menuAt = null;
    if (!keep?.closest(".pane-efforts, .pane-effort")) effortAt = null;
  }

  $effect(() => {
    void messages.length;
    void messages.at(-1)?.text;
    void busy;
    void tick().then(() => {
      if (logEl) logEl.scrollTop = logEl.scrollHeight;
    });
  });
</script>

<svelte:window onclick={closeModels} onkeydown={closeModels} />

{#if pane}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <article
    class="pane"
    class:focused={paneState.focused === id}
    aria-label={`Pane ${index + 1}`}
    onpointerdown={() => focusPane(id)}
    onfocusin={() => focusPane(id)}
    oncontextmenu={(event) => openContextMenu(event, id)}
  >
    <header class="pane-head">
      <span class="pane-num">{index + 1}</span>
      <button type="button" class="pane-select pane-model" aria-label={`Model for pane ${index + 1}`} aria-haspopup="listbox" aria-expanded={menuAt !== null} onclick={toggleModels}>{pane.modelId}</button>
      {#if menuAt}
        <div class="pane-models" style={menuAt}>
          <ModelMenu selected={pane.modelId} onpick={pickModel} />
        </div>
      {/if}
      <button type="button" class="pane-select pane-effort" aria-label={`Effort for pane ${index + 1}`} aria-haspopup="listbox" aria-expanded={effortAt !== null} title="This router has a fixed effort" disabled onclick={toggleEfforts}>{effortLabel(effortForModel(pane.modelId) ?? pane.effort)}</button>
      {#if effortAt}
        <div class="pane-efforts" role="listbox" aria-label="Effort" style={effortAt}>
          {#each EFFORTS as level (level)}
            <button type="button" class="effort-item" role="option" aria-selected={pane.effort === level} onclick={() => pickEffort(level)}>{effortLabel(level)}</button>
          {/each}
        </div>
      {/if}
      <button type="button" class="pane-tool" class:on={paneState.zoomed === id} aria-label="SubZoom" title={paneState.zoomed === id ? "Exit SubZoom (Esc)" : "SubZoom"} onclick={() => toggleZoom(id)}>
        <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><path d="M9.5 2.5h4v4M13.5 2.5 9 7M6.5 13.5h-4v-4M2.5 13.5 7 9"/></svg>
      </button>
      <button type="button" class="pane-tool pane-close" aria-label="Close pane" title="Close pane" onclick={() => closePane(id)}>
        <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"><path d="m4 4 8 8M12 4l-8 8"/></svg>
      </button>
    </header>

    <div class="pane-log" bind:this={logEl} role="log" aria-live="polite">
      {#if messages.length === 0}
        <p class="pane-empty">{thread?.title ?? "New Chat"}</p>
      {/if}
      {#each messages as msg (msg.id)}
        <div class="message" class:user={msg.sender === "user"} class:error-card={msg.error}>
          <div class="message-head">
            <strong>{msg.sender === "user" ? "You" : msg.model}</strong>
            <span class="mono">{effortLabel(msg.effort)}</span>
          </div>
          <MessageBody text={msg.text} attachments={msg.attachments} />
          {#if msg.sender === "user"}
            <MessageActions role="user" text={msg.text} />
          {/if}
          {#if msg.sender !== "user" && !msg.error && !msg.streaming}
            {#if msg.runs?.length}
              <details class="message-runs">
                <summary>Python ran {msg.runs.length} time{msg.runs.length > 1 ? "s" : ""}</summary>
                {#each msg.runs as run}<pre>{run}</pre>{/each}
              </details>
            {/if}
            <MessageActions role="assistant" text={msg.text} canRegenerate={!busy && !thread?.id.startsWith("old-") && msg.id === messages.at(-1)?.id} onregenerate={() => thread && void regenerateLast(thread.id)} />
            <div class="message-metrics">
              {(msg.tokIn ?? 0) + (msg.tokOut ?? 0) + (msg.tokReason ?? 0)} tok · {((msg.ms ?? 0) / 1000).toFixed(2)} s · {formatUsd(estimateCostUsd(msg.tokIn ?? 0, msg.tokCacheRead ?? 0, msg.tokOut ?? 0, msg.tokReason ?? 0))}
            </div>
          {/if}
        </div>
      {/each}
      {#if busy && !messages.at(-1)?.streaming}
        <p class="thinking-row" role="status">Thinking…</p>
      {/if}
    </div>

    {#if !paneState.broadcast}
      <div class="pane-composer">
        <Composer
          bind:value={pane.draft}
          bind:files={pane.files}
          {busy}
          placeholder="Write a message…"
          label={`Message for pane ${index + 1}`}
          onsend={() => void sendPane(pane)}
        />
      </div>
    {/if}
  </article>
{/if}
