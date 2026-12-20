<script lang="ts" generics="T extends string">
  import { tick } from "svelte";
  let { value = $bindable(), options, label, onpick }: {
    value: T;
    options: readonly (T | { value: T; label: string })[];
    label: string;
    onpick?: (value: T) => void;
  } = $props();

  let open = $state(false);
  let root = $state<HTMLElement>();
  const items = $derived(options.map((o) => (typeof o === "string" ? { value: o, label: o } : o)));
  const shown = $derived(items.find((o) => o.value === value)?.label ?? value);

  async function toggle() {
    open = !open;
    if (!open) return;
    await tick();
    root?.querySelector<HTMLElement>('[aria-selected="true"]')?.focus();
  }

  function choose(next: T) {
    value = next;
    open = false;
    onpick?.(next);
    root?.querySelector<HTMLElement>(".sel-btn")?.focus();
  }

  function onkeydown(event: KeyboardEvent) {
    if (!open) return;
    if (event.key === "Escape") {
      event.stopPropagation();
      open = false;
      root?.querySelector<HTMLElement>(".sel-btn")?.focus();
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const rows = Array.from(root?.querySelectorAll<HTMLElement>(".sel-item") ?? []);
      const at = rows.indexOf(document.activeElement as HTMLElement);
      rows[(at + (event.key === "ArrowDown" ? 1 : -1) + rows.length) % rows.length]?.focus();
    }
  }
</script>

<svelte:window onpointerdown={(e) => open && !root?.contains(e.target as Node) && (open = false)} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="sel" bind:this={root} {onkeydown}>
  <button type="button" class="sel-btn" aria-haspopup="listbox" aria-expanded={open} aria-label={label} onclick={toggle}>
    <span>{shown}</span>
    <svg viewBox="0 0 12 12" width="10" height="10" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m3 4.5 3 3 3-3" stroke-linecap="round" stroke-linejoin="round"/></svg>
  </button>
  {#if open}
    <div class="sel-pop" role="listbox" aria-label={label}>
      {#each items as o (o.value)}
        <button type="button" class="sel-item" role="option" aria-selected={o.value === value} onclick={() => choose(o.value)}>{o.label}</button>
      {/each}
    </div>
  {/if}
</div>
