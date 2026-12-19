<!-- Right click in Chat: split to a side, SubZoom or close the pane. -->
<script lang="ts">
  import { closeContextMenu, contextMenu } from "../lib/context-menu.svelte";
  import { canSplit, closePane, paneState, splitPane, toggleZoom } from "../lib/panes.svelte";
  import type { Side } from "../lib/pane-tree";

  const SIDES: { side: Side; label: string; icon: string }[] = [
    { side: "east", label: "Split east", icon: "M8 2.5h5.5v11H8z" },
    { side: "west", label: "Split west", icon: "M2.5 2.5H8v11H2.5z" },
    { side: "north", label: "Split north", icon: "M2.5 2.5h11V8h-11z" },
    { side: "south", label: "Split south", icon: "M2.5 8h11v5.5h-11z" },
  ];

  const room = $derived(contextMenu.open && canSplit());

  function run(action: () => void): void {
    action();
    closeContextMenu();
  }

  function onPointerDown(event: PointerEvent): void {
    if (contextMenu.open && !(event.target as HTMLElement | null)?.closest(".ctxm")) closeContextMenu();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (contextMenu.open && event.key === "Escape") {
      event.preventDefault();
      closeContextMenu();
    }
  }
</script>

<svelte:window onpointerdown={onPointerDown} onkeydowncapture={onKeydown} onblur={closeContextMenu} />

{#if contextMenu.open}
  <div class="ctxm" role="menu" style={`left:${contextMenu.x}px;top:${contextMenu.y}px`}>
    {#each SIDES as item (item.side)}
      <button type="button" role="menuitem" disabled={!room} onclick={() => run(() => splitPane(contextMenu.paneId, item.side))}>
        <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><rect x="2.5" y="2.5" width="11" height="11" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.2"/><path d={item.icon} fill="currentColor" opacity=".55"/></svg>
        <span>{item.label}</span>
      </button>
    {/each}
    {#if contextMenu.paneId}
      <hr />
      <button type="button" role="menuitem" onclick={() => run(() => toggleZoom(contextMenu.paneId))}>
        <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><path d="M9.5 2.5h4v4M13.5 2.5 9 7M6.5 13.5h-4v-4M2.5 13.5 7 9"/></svg>
        <span>{paneState.zoomed === contextMenu.paneId ? "Exit SubZoom" : "SubZoom"}</span>
      </button>
      <button type="button" role="menuitem" onclick={() => run(() => closePane(contextMenu.paneId))}>
        <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"><path d="m4 4 8 8M12 4l-8 8"/></svg>
        <span>Close pane</span>
      </button>
    {/if}
  </div>
{/if}
