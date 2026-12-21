<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { hasTauriRuntime } from "../lib/backend";

  let { enabled = $bindable(false) }: { enabled?: boolean } = $props();
  const directions = ["North", "South", "East", "West", "NorthEast", "NorthWest", "SouthEast", "SouthWest"] as const;
  type Direction = (typeof directions)[number];

  onMount(() => {
    if (!hasTauriRuntime()) return;
    const win = getCurrentWindow();
    let disposed = false;
    let sequence = 0;
    let unlisten: (() => void) | undefined;

    async function refresh() {
      const request = ++sequence;
      try {
        const [maximized, fullscreen] = await Promise.all([win.isMaximized(), win.isFullscreen()]);
        if (!disposed && request === sequence) enabled = !maximized && !fullscreen;
      } catch {
        if (!disposed && request === sequence) enabled = false;
      }
    }

    void win.onResized(() => void refresh()).then((stop) => {
      if (disposed) stop();
      else { unlisten = stop; void refresh(); }
    }).catch(() => { if (!disposed) enabled = false; });
    return () => { disposed = true; unlisten?.(); };
  });

  function start(event: PointerEvent, direction: Direction) {
    if (!enabled || event.button !== 0 || !event.isPrimary) return;
    event.preventDefault();
    event.stopPropagation();
    void getCurrentWindow().startResizeDragging(direction).catch((error) => {
      console.warn("Window resize could not start", error);
    });
  }
</script>

{#if enabled}
  {#each directions as direction (direction)}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="resize-handle {direction}" aria-hidden="true" onpointerdown={(event) => start(event, direction)}></div>
  {/each}
{/if}

<style>
  .resize-handle { position: fixed; z-index: 10000; background: transparent; touch-action: none; }
  .North, .South { left: 10px; right: 10px; height: 6px; }
  .East, .West { top: 10px; bottom: 10px; width: 6px; }
  .North { top: 0; cursor: n-resize; }
  .South { bottom: 0; cursor: s-resize; }
  .East { right: 0; cursor: e-resize; }
  .West { left: 0; cursor: w-resize; }
  .NorthEast, .NorthWest, .SouthEast, .SouthWest { width: 10px; height: 10px; }
  .NorthEast { top: 0; right: 0; cursor: ne-resize; }
  .NorthWest { top: 0; left: 0; cursor: nw-resize; }
  .SouthEast { bottom: 0; right: 0; cursor: se-resize; }
  .SouthWest { bottom: 0; left: 0; cursor: sw-resize; }
</style>
