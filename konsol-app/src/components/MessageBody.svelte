<!-- A message's text with its pictures where they were put, and its files below. -->
<script lang="ts">
  import { pictureIds, splitInline } from "../lib/inline";
  import { openPreview } from "../lib/preview.svelte";
  import type { AttachmentEntry } from "../lib/store.svelte";

  let { text, attachments = [] }: { text: string; attachments?: AttachmentEntry[] } = $props();

  const parts = $derived(splitInline(text));
  const placed = $derived(new Set(pictureIds(text)));
  const rest = $derived(attachments.filter((a) => !placed.has(a.id)));
  const find = (id: string) => attachments.find((a) => a.id === id);
</script>

{#snippet thumb(item: AttachmentEntry)}
  <button type="button" class="ichip" title={`${item.name} — click to preview`} onclick={() => item.url && openPreview(item.url, item.name)}>
    <img src={item.url} alt={item.name} />
  </button>
{/snippet}

<p>{#each parts as part, i (i)}{#if i % 2 === 0}{part}{:else}{@const item = find(part)}{#if item}{@render thumb(item)}{/if}{/if}{/each}</p>

{#if rest.length > 0}
  <div class="message-attachments">
    {#each rest as att (att.id)}
      {#if att.kind === "image" && att.url}
        {@render thumb(att)}
      {:else}
        <span class="message-attachment file">{att.name}</span>
      {/if}
    {/each}
  </div>
{/if}
