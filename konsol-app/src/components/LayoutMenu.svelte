<script lang="ts">
  import { LAYOUT_ROWS, type LayoutNode } from "../lib/layouts";

  interface Props {
    title: string;
    active: string | null;
    onpick: (key: string) => void;
  }

  let { title, active, onpick }: Props = $props();
</script>

{#snippet preview(item: LayoutNode)}
  {#if item === "p"}
    <span class="lp-pane"></span>
  {:else}
    <span class="lp-split" class:stack={item.dir === "v"}>
      {#each item.kids as kid, i (i)}
        {@render preview(kid)}
      {/each}
    </span>
  {/if}
{/snippet}

<div class="layout-menu" role="menu" aria-label={title}>
  <div class="layout-menu-title">{title}</div>
  {#each LAYOUT_ROWS as row, rowIndex (rowIndex)}
    <div class="layout-row">
      {#each row as option (option.key)}
        <button
          type="button"
          role="menuitem"
          class="layout-opt"
          class:active={active === option.key}
          title={option.label}
          aria-label={option.label}
          onclick={() => onpick(option.key)}
        >
          <span class="lp-frame">{@render preview(option.spec)}</span>
        </button>
      {/each}
    </div>
  {/each}
</div>
