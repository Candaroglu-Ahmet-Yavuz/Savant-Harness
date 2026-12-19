<!--
  Outlook-like message text: pictures sit inside the text, on the line where
  they were dropped or inserted. Small there; click for a large preview; drag
  to move. Other files are reported through `files` for the parent to list.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { addFiles } from "../lib/attachments";
  import { pictureIds, pictureToken, splitInline } from "../lib/inline";
  import { openPreview } from "../lib/preview.svelte";
  import type { AttachmentEntry } from "../lib/store.svelte";

  interface Props {
    value: string;
    files: AttachmentEntry[];
    placeholder: string;
    label: string;
    id?: string;
    onerror?: (message: string) => void;
  }

  let { value = $bindable(), files = $bindable(), placeholder, label, id, onerror }: Props = $props();

  let el: HTMLDivElement | null = $state(null);
  /** What the box currently shows, to tell typing from outside changes. */
  let shown: string | null = null;
  /** Last caret position inside the box: "Insert picture" puts it there. */
  let caret: Range | null = null;
  let dragged: HTMLElement | null = null;
  const known = new Map<string, AttachmentEntry>();

  $effect(() => {
    for (const file of files) known.set(file.id, file);
    const next = value;
    if (!el || next === shown) return;
    untrack(() => render(next));
  });

  // Grow with the text so the first line stays in view; scroll only past 60%.
  $effect(() => {
    void value;
    if (!el) return;
    const host = el.closest(".pane, .panes") as HTMLElement | null;
    el.style.maxHeight = `${Math.max(96, Math.round((host?.clientHeight ?? window.innerHeight) * 0.6))}px`;
  });

  function chip(item: AttachmentEntry): HTMLSpanElement {
    const span = document.createElement("span");
    span.className = "ichip";
    span.contentEditable = "false";
    span.draggable = true;
    span.dataset.id = item.id;
    span.title = `${item.name} — click to preview, drag to move`;
    const image = document.createElement("img");
    image.src = item.url ?? "";
    image.alt = item.name;
    image.draggable = false;
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "ichip-x";
    remove.textContent = "×";
    remove.setAttribute("aria-label", `Remove ${item.name}`);
    span.append(image, remove);
    return span;
  }

  function render(text: string): void {
    if (!el) return;
    const nodes: Node[] = [];
    splitInline(text).forEach((part, i) => {
      if (i % 2 === 0) {
        if (part) nodes.push(document.createTextNode(part));
      } else {
        const item = known.get(part);
        if (item) nodes.push(chip(item));
      }
    });
    el.replaceChildren(...nodes);
    shown = text;
    caret = null;
  }

  function serialize(node: Node): string {
    let out = "";
    node.childNodes.forEach((child) => {
      if (child.nodeType === Node.TEXT_NODE) {
        out += (child.textContent ?? "").replace(/\u00a0/g, " ");
      } else if (child instanceof HTMLElement) {
        if (child.dataset.id) out += pictureToken(child.dataset.id);
        else if (child.tagName === "BR") {
          // The last <br> of a block is only the browser's caret holder.
          if (child !== node.lastChild) out += "\n";
        } else {
          if ((child.tagName === "DIV" || child.tagName === "P") && out && !out.endsWith("\n")) out += "\n";
          out += serialize(child);
        }
      }
    });
    return out;
  }

  function sync(): void {
    if (!el) return;
    const next = serialize(el);
    const pictures = pictureIds(next)
      .map((key) => known.get(key))
      .filter((item): item is AttachmentEntry => Boolean(item));
    shown = next;
    files = [...files.filter((f) => f.kind !== "image"), ...pictures];
    value = next;
  }

  function endRange(): Range {
    const range = document.createRange();
    range.selectNodeContents(el!);
    range.collapse(false);
    return range;
  }

  function savedRange(): Range {
    return caret && el?.contains(caret.startContainer) ? caret.cloneRange() : endRange();
  }

  /** The text position under the mouse, never inside a picture. */
  function rangeAt(x: number, y: number): Range {
    const range = document.caretRangeFromPoint?.(x, y);
    if (!range || !el?.contains(range.startContainer)) return endRange();
    const holder =
      range.startContainer instanceof Element ? range.startContainer : range.startContainer.parentElement;
    const inside = holder?.closest(".ichip");
    if (inside) {
      range.setStartAfter(inside);
      range.collapse(true);
    }
    return range;
  }

  function place(range: Range): void {
    const selection = window.getSelection();
    selection?.removeAllRanges();
    selection?.addRange(range);
    caret = range.cloneRange();
  }

  export function focus(): void {
    el?.focus();
    place(savedRange());
  }

  /** Pictures go into the text at `at` (or the caret); other files are listed. */
  export function insertFiles(incoming: Iterable<File>, at?: Range): void {
    if (!el) return;
    const result = addFiles(files, incoming);
    onerror?.(result.error);
    const added = result.files.slice(files.length);
    if (added.length === 0) return;
    for (const item of added) known.set(item.id, item);
    const range = at ?? savedRange();
    range.deleteContents();
    for (const item of added) {
      if (item.kind !== "image") continue;
      const node = chip(item);
      range.insertNode(node);
      range.setStartAfter(node);
      range.collapse(true);
    }
    el.focus();
    place(range);
    files = [...files, ...added.filter((f) => f.kind !== "image")];
    sync();
  }

  function onSelectionChange(): void {
    const selection = window.getSelection();
    if (selection?.rangeCount && el?.contains(selection.anchorNode)) caret = selection.getRangeAt(0).cloneRange();
  }

  function onClick(event: MouseEvent): void {
    const target = event.target as HTMLElement;
    const picture = target.closest<HTMLElement>(".ichip");
    if (!picture) return;
    event.preventDefault();
    if (target.closest(".ichip-x")) {
      picture.remove();
      sync();
      return;
    }
    const item = known.get(picture.dataset.id ?? "");
    if (item?.url) openPreview(item.url, item.name);
  }

  function onDragStart(event: DragEvent): void {
    dragged = (event.target as HTMLElement).closest?.(".ichip") ?? null;
    if (dragged) event.dataTransfer?.setData("text/plain", "");
  }

  function onDrop(event: DragEvent): void {
    event.preventDefault();
    const at = rangeAt(event.clientX, event.clientY);
    const moving = dragged;
    dragged = null;
    if (moving) {
      event.stopPropagation();
      if (!moving.contains(at.startContainer)) {
        at.insertNode(moving);
        at.setStartAfter(moving);
        at.collapse(true);
        place(at);
        sync();
      }
      return;
    }
    // The surrounding box clears its drag highlight itself.
    if (event.dataTransfer?.files.length) {
      insertFiles(event.dataTransfer.files, at);
    } else {
      const text = event.dataTransfer?.getData("text/plain");
      if (text) {
        place(at);
        document.execCommand("insertText", false, text);
      }
    }
  }

  function onPaste(event: ClipboardEvent): void {
    const data = event.clipboardData;
    if (!data) return;
    event.preventDefault();
    const pasted = data.files.length
      ? Array.from(data.files)
      : Array.from(data.items)
          .filter((item) => item.kind === "file")
          .map((item) => item.getAsFile())
          .filter((file): file is File => file !== null);
    const text = data.getData("text/plain");
    if (pasted.length) insertFiles(pasted);
    else if (text) document.execCommand("insertText", false, text);
    // Some WebKit builds hand a screenshot only to the clipboard API.
    else void pasteImageFromClipboard();
  }

  async function pasteImageFromClipboard(): Promise<void> {
    try {
      const found: File[] = [];
      for (const item of await navigator.clipboard.read()) {
        const type = item.types.find((t) => t.startsWith("image/"));
        if (type) found.push(new File([await item.getType(type)], "pasted-image.png", { type }));
      }
      if (found.length > 0) insertFiles(found);
    } catch {
      // Clipboard not readable here; "Insert picture" and drag and drop still work.
    }
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || event.isComposing) return;
    event.preventDefault();
    if (event.shiftKey) document.execCommand("insertLineBreak");
    else el?.closest("form")?.requestSubmit();
  }
</script>

<svelte:document onselectionchange={onSelectionChange} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  bind:this={el}
  {id}
  class="ed"
  contenteditable="true"
  role="textbox"
  tabindex="0"
  aria-multiline="true"
  aria-label={label}
  data-placeholder={placeholder}
  data-empty={value === "" || value === "\n"}
  oninput={sync}
  onclick={onClick}
  onkeydown={onKeydown}
  onpaste={onPaste}
  ondragstart={onDragStart}
  ondragend={() => (dragged = null)}
  ondragover={(event) => event.preventDefault()}
  ondrop={onDrop}
></div>
