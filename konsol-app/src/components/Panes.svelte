<script lang="ts">
  import { untrack } from "svelte";
  import ChatPane from "./ChatPane.svelte";
  import Composer from "./Composer.svelte";
  import type { PaneNode } from "../lib/pane-tree";
  import {
    anyPaneBusy,
    paneState,
    repairPanes,
    sendBroadcast,
    syncFocusedPane,
    visiblePanes,
  } from "../lib/panes.svelte";
  import { consoleState } from "../lib/store.svelte";

  const busy = $derived(anyPaneBusy());

  // Deleted chats are replaced first; then RECENTS / "New chat" are followed.
  $effect(() => {
    void consoleState.threads.length;
    const activeId = consoleState.activeThreadId.chat;
    untrack(() => {
      repairPanes();
      syncFocusedPane(activeId);
    });
  });

  // The single-view model menu is not on screen here (Ctrl+K).
  $effect(() => {
    if (consoleState.modelMenuOpen) consoleState.modelMenuOpen = false;
  });

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape" && !event.defaultPrevented) paneState.zoomed = 0;
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#snippet node(item: PaneNode)}
  {#if typeof item === "number"}
    <ChatPane id={item} />
  {:else}
    <div class="pane-split" class:stack={item.dir === "v"}>
      {#each item.kids as kid, i (typeof kid === "number" ? `p${kid}` : `s${i}`)}
        {@render node(kid)}
      {/each}
    </div>
  {/if}
{/snippet}

<section class="panes" aria-label={paneState.broadcast ? "Broadcast chat panes" : "Chat panes"}>
  <div class="panes-grid">
    {#if paneState.zoomed}
      {#key paneState.zoomed}
        <ChatPane id={paneState.zoomed} />
      {/key}
    {:else if paneState.tree !== null}
      {@render node(paneState.tree)}
    {/if}
  </div>

  {#if paneState.broadcast}
    <div class="broadcast-bar">
      <Composer
        bind:value={paneState.broadcastDraft}
        bind:files={paneState.broadcastFiles}
        {busy}
        placeholder={`Message all ${visiblePanes().length} panes…`}
        label="Broadcast message"
        sendLabel="Send to all"
        onsend={() => void sendBroadcast()}
      />
    </div>
  {/if}
</section>
