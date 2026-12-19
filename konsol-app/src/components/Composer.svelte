<!-- Outlook-style message box: grows upward as you type and holds pictures and files. -->
<script lang="ts">
  import { formatBytes } from "../lib/attachments";
  import { stripInline } from "../lib/inline";
  import { consoleState, type AttachmentEntry } from "../lib/store.svelte";
  import InlineEditor from "./InlineEditor.svelte";

  interface Props {
    value: string;
    files: AttachmentEntry[];
    busy: boolean;
    placeholder: string;
    label: string;
    sendLabel?: string;
    onsend: () => void;
  }

  let {
    value = $bindable(),
    files = $bindable(),
    busy,
    placeholder,
    label,
    sendLabel = "Send",
    onsend,
  }: Props = $props();

  let editor: ReturnType<typeof InlineEditor> | null = $state(null);
  let filePicker: HTMLInputElement | null = $state(null);
  let picturePicker: HTMLInputElement | null = $state(null);
  let dragOver = $state(false);
  let error = $state("");
  const others = $derived(files.filter((f) => f.kind !== "image"));
  const empty = $derived(!stripInline(value).trim() && files.length === 0);

  function remove(id: string): void {
    files = files.filter((f) => f.id !== id);
    error = "";
  }

  function onPick(event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    if (input.files) editor?.insertFiles(Array.from(input.files));
    input.value = "";
  }

  // A drop on the box but outside the text goes to the caret.
  function onDrop(event: DragEvent): void {
    dragOver = false;
    if (event.defaultPrevented) return;
    event.preventDefault();
    if (event.dataTransfer?.files.length) editor?.insertFiles(event.dataTransfer.files);
  }

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (busy || empty) return;
    error = "";
    onsend();
  }
</script>

<form
  class="mbox"
  class:drag={dragOver}
  onsubmit={submit}
  ondragover={(event) => {
    event.preventDefault();
    dragOver = true;
  }}
  ondragleave={(event) => {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) dragOver = false;
  }}
  ondrop={onDrop}
>
  <div class="mbox-card">
  <InlineEditor bind:this={editor} bind:value bind:files {placeholder} {label} onerror={(message) => (error = message)} />

  {#if others.length > 0}
    <div class="mbox-files" aria-label="Attachments">
      {#each others as item (item.id)}
        <figure class="mbox-file">
          <button type="button" class="mbox-remove" aria-label={`Remove ${item.name}`} title="Remove" onclick={() => remove(item.id)}>×</button>
          <figcaption>
            <span class="mbox-name" title={item.name}>{item.name}</span>
            <span class="mbox-size">{formatBytes(item.size)}</span>
          </figcaption>
        </figure>
      {/each}
    </div>
  {/if}
  {#if error}
    <p class="mbox-error" role="alert">{error}</p>
  {/if}

  <div class="mbox-bar">
    <button type="button" class="mbox-tool" aria-label="Attach file" title="Attach file" onclick={() => filePicker?.click()}>
      <svg viewBox="0 0 20 20" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m14.5 9-5.2 5.2a3 3 0 0 1-4.2-4.2l6-6a2 2 0 0 1 2.8 2.8l-6 6a1 1 0 0 1-1.4-1.4L11.8 6"/></svg>
    </button>
    <button type="button" class="mbox-tool" aria-label="Insert picture" title="Insert picture" onclick={() => picturePicker?.click()}>
      <svg viewBox="0 0 20 20" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="14" height="12" rx="2"/><circle cx="7.5" cy="8.5" r="1.3"/><path d="m3.5 15 4.5-4 3 2.5 2.5-2 3 3"/></svg>
    </button>
    <span class="mbox-hint">{files.length > 0 ? "Kept in the chat · not sent to the model" : ""}</span>
  </div>

  </div>
  <button type="submit" class="send-cube mbox-send" aria-label={sendLabel} title={sendLabel} disabled={busy || empty}>
    <img src={consoleState.theme === "light" ? "/logo/logo-night.png" : "/logo/logo-light.png"} alt="" />
  </button>

  <input bind:this={filePicker} class="visually-hidden" type="file" multiple tabindex="-1" onchange={onPick} />
  <input bind:this={picturePicker} class="visually-hidden" type="file" accept="image/*" multiple tabindex="-1" onchange={onPick} />
</form>
