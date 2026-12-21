<script lang="ts">
  import { activeThread, consoleState, openThread, startNewChat } from "../lib/store.svelte";
  import { tabs } from "../lib/tabs.svelte";

  const current = $derived(activeThread());

  // The conversation you are in always has a tab.
  $effect(() => {
    const id = current.id;
    if (consoleState.view === "console" && !tabs.ids.includes(id)) tabs.ids = [...tabs.ids, id];
  });

  // A tab whose conversation was deleted goes away.
  $effect(() => {
    const live = new Set(consoleState.threads.map((t) => t.id));
    if (tabs.ids.some((id) => !live.has(id))) tabs.ids = tabs.ids.filter((id) => live.has(id));
  });

  const items = $derived(
    tabs.ids
      .map((id) => consoleState.threads.find((t) => t.id === id))
      .filter((t): t is NonNullable<typeof t> => Boolean(t)),
  );

  // A new, empty tab is just "Chat" or "Work"; once it has a conversation it shows the title.
  const label = (t: { area: string; title: string; messages: unknown[] }) =>
    t.messages.length === 0 ? (t.area === "work" ? "Work" : "Chat") : t.title;

  function close(id: string, event: Event) {
    event.stopPropagation();
    const index = tabs.ids.indexOf(id);
    tabs.ids = tabs.ids.filter((x) => x !== id);
    if (current.id !== id) return;
    const next = tabs.ids[Math.min(index, tabs.ids.length - 1)];
    if (next) openThread(next);
    else startNewChat();
  }
</script>

<div class="tabbar" role="tablist" aria-label="Open conversations">
  {#each items as t (t.id)}
    <div class="tab" class:on={consoleState.view === "console" && t.id === current.id} role="presentation">
      <button type="button" class="tab-main" role="tab" aria-selected={t.id === current.id} title={t.title} onclick={() => openThread(t.id)}>
        <span class="name">{label(t)}</span>
      </button>
      <button type="button" class="tab-x" aria-label="Close tab" onclick={(e) => close(t.id, e)}>✕</button>
    </div>
  {/each}
</div>

<style>
  /* Square tabs that fill the height of the bar; the active one is a flat block with a purple underline. */
  .tabbar { display: flex; align-items: stretch; gap: 0; height: 100%; flex: 1; min-width: 0; padding: 0 4px; overflow-x: auto; scrollbar-width: none; }
  .tabbar::-webkit-scrollbar { display: none; }
  .tab { display: flex; align-items: stretch; min-width: 0; max-width: 170px; flex: none; border: 0; border-right: 1px solid var(--border); border-radius: 0; background: transparent; color: var(--text); }
  .tab:hover { background: rgba(255, 255, 255, .06); }
  .tab.on { background: var(--surface); box-shadow: inset 0 -2px 0 #8b5cf6; }
  .tab-main { display: flex; align-items: center; flex: 1; min-width: 0; padding: 0 2px 0 10px; border: 0; background: transparent; color: inherit; font-size: 13px; font-weight: 500; cursor: pointer; text-align: left; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tab-x { width: 20px; border: 0; background: transparent; color: inherit; opacity: .55; cursor: pointer; font-size: 11px; }
  .tab-x:hover { opacity: 1; }
</style>
