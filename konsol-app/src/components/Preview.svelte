<script lang="ts">
  import { closePreview, preview } from "../lib/preview.svelte";

  function onKeydown(event: KeyboardEvent): void {
    if (preview.url && event.key === "Escape") closePreview();
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if preview.url}
  <button type="button" class="preview" aria-label="Close preview" title="Close (Esc)" onclick={closePreview}>
    <img src={preview.url} alt={preview.name} />
    <span>{preview.name}</span>
  </button>
{/if}
