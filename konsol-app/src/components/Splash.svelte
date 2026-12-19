<script lang="ts">
  import { onMount } from "svelte";
  const COLORS = ["#111111", "#f2f2f2", "#8c8c8c", "#e04a0a", "#f2d21b", "#3a9a2e", "#1f4fc4"];
  const SIZE = 64;
  let cols = $state(0);
  let rows = $state(0);
  let cells: { c: string; d: number }[] = $state([]);
  let done = $state(false);

  onMount(() => {
    cols = Math.ceil(window.innerWidth / SIZE) + 1;
    rows = Math.ceil(window.innerHeight / SIZE) + 1;
    cells = Array.from({ length: cols * rows }, () => ({
      c: COLORS[Math.floor(Math.random() * COLORS.length)],
      d: 350 + Math.random() * 900,
    }));
    setTimeout(() => (done = true), 1500);
  });
</script>

{#if !done}
  <div class="splash" style="grid-template-columns: repeat({cols}, {SIZE}px)" aria-hidden="true">
    {#each cells as cell}
      <span style="background:{cell.c}; animation-delay:{cell.d}ms"></span>
    {/each}
  </div>
{/if}

<style>
  .splash {
    position: fixed;
    inset: 0;
    z-index: 9999;
    display: grid;
    grid-auto-rows: 64px;
    overflow: hidden;
    pointer-events: none;
  }
  .splash span {
    animation: vanish 140ms steps(1, end) forwards;
  }
  @keyframes vanish {
    to { opacity: 0; }
  }
</style>
