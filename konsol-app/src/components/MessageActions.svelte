<script lang="ts">
  import { saveDownload } from "../lib/backend";

  let {
    text,
    role,
    canRegenerate = false,
    canEdit = false,
    onregenerate,
    onedit,
  }: {
    text: string;
    role: "user" | "assistant";
    canRegenerate?: boolean;
    canEdit?: boolean;
    onregenerate?: () => void;
    onedit?: () => void;
  } = $props();

  let copied = $state(false);
  let saveOpen = $state(false);
  let dir = $state("~/Downloads");
  let note = $state("");

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const area = document.createElement("textarea");
      area.value = text;
      document.body.appendChild(area);
      area.select();
      document.execCommand("copy");
      area.remove();
    }
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  const stamp = () => new Date().toISOString().replace(/[-:T]/g, "").slice(0, 14);

  async function save(where: string) {
    try {
      const path = await saveDownload(where, `savant-reply-${stamp()}.md`, text);
      note = `Saved: ${path}`;
      saveOpen = false;
    } catch (e) {
      note = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<div class="msg-actions" class:user={role === "user"}>
  <button type="button" onclick={copy} title="Copy">{copied ? "Copied" : "Copy"}</button>
  {#if role === "assistant"}
    <button type="button" onclick={() => (saveOpen = !saveOpen)} title="Download as a Markdown file">Download</button>
    {#if canRegenerate}<button type="button" onclick={onregenerate} title="Ask again">Regenerate</button>{/if}
  {:else if canEdit}
    <button type="button" onclick={onedit} title="Edit and send again">Edit</button>
  {/if}
  {#if note}<span class="note">{note}</span>{/if}
  {#if saveOpen}
    <span class="savebox">
      <span>Save to:</span>
      {#each ["~/Downloads", "~/Desktop", "~/Documents"] as place (place)}
        <button type="button" onclick={() => save(place)}>{place.slice(2)}</button>
      {/each}
      <input type="text" bind:value={dir} placeholder="~/folder" onkeydown={(e) => e.key === "Enter" && save(dir)} />
      <button type="button" onclick={() => save(dir)}>Save</button>
      <button type="button" onclick={() => (saveOpen = false)}>Cancel</button>
    </span>
  {/if}
</div>

<style>
  .msg-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin-top: 6px; opacity: .55; transition: opacity .15s; }
  .msg-actions:hover, .msg-actions:focus-within { opacity: 1; }
  .msg-actions.user { justify-content: flex-end; }
  button { height: 24px; padding: 0 8px; border: 1px solid var(--border); border-radius: 6px; background: transparent; color: var(--text); font-size: 11px; cursor: pointer; }
  button:hover { background: var(--surface); }
  .note { font-size: 11px; color: var(--text); opacity: .8; }
  .savebox { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px; font-size: 11px; }
  .savebox input { width: 150px; height: 24px; background: var(--surface); color: var(--text); border: 1px solid var(--border); border-radius: 6px; padding: 0 6px; font-size: 11px; }
</style>
