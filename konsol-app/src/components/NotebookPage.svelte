<script lang="ts">
  import { tick } from "svelte";
  import { consoleState } from "../lib/store.svelte";
  import { THEMES, deleteNote, newNote, notebook, saveNotes, themeCss, type Note } from "../lib/notes.svelte";

  const current = $derived(notebook.notes.find((n) => n.id === notebook.selected));
  let confirmDel = $state("");
  let timer: ReturnType<typeof setTimeout> | undefined;

  // Save a moment after the last keystroke.
  function touch(note: Note) {
    note.updatedAt = Date.now();
    clearTimeout(timer);
    timer = setTimeout(() => saveNotes(), 350);
  }

  const sharing = (n: Note) => {
    const parts: string[] = [];
    if (n.projectId) parts.push(`chats in ${projectName(n.projectId) || "this project"}`);
    if (n.modelId === "*") parts.push("every model");
    else if (n.modelId) parts.push(n.modelId);
    return parts.length ? `The model sees this note in: ${parts.join(" and ")}.` : "Private: no model sees this note.";
  };
  const projectName = (id?: string) => consoleState.projects.find((p) => p.id === id)?.name ?? "";
  const when = (ts: number) => new Date(ts).toLocaleDateString(undefined, { month: "short", day: "numeric" });
  const banner = (n: Note) =>
    n.banner.kind === "image" ? `background-image: url("${n.banner.value}")` : `background: ${themeCss(n.banner.value)}`;

  // A banner picture is shrunk first so many notes fit in local storage.
  async function pickPicture(event: Event, note: Note) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file || !file.type.startsWith("image/")) return;
    try {
      const bitmap = await createImageBitmap(file);
      const scale = Math.min(1, 1400 / bitmap.width);
      const canvas = document.createElement("canvas");
      canvas.width = Math.round(bitmap.width * scale);
      canvas.height = Math.round(bitmap.height * scale);
      canvas.getContext("2d")?.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
      note.banner = { kind: "image", value: canvas.toDataURL("image/jpeg", 0.82) };
      touch(note);
    } catch {
      notebook.error = "That picture could not be read.";
    }
  }
  // ---------- The writing box: a toolbar that adds Markdown, and small pictures ----------
  let box = $state<HTMLTextAreaElement | undefined>();
  async function put(note: Note, text: string, from: number, to: number) {
    note.body = text;
    touch(note);
    await tick();
    box?.focus();
    box?.setSelectionRange(from, to);
  }
  function wrap(note: Note, before: string, after: string, placeholder: string) {
    if (!box) return;
    const s = box.selectionStart, e = box.selectionEnd;
    const picked = note.body.slice(s, e) || placeholder;
    void put(note, note.body.slice(0, s) + before + picked + after + note.body.slice(e), s + before.length, s + before.length + picked.length);
  }
  function prefixLines(note: Note, prefix: string) {
    if (!box) return;
    const s = box.selectionStart, e = box.selectionEnd;
    const start = note.body.lastIndexOf("\n", s - 1) + 1;
    const block = note.body.slice(start, e).split("\n").map((l) => prefix + l).join("\n");
    void put(note, note.body.slice(0, start) + block + note.body.slice(e), start, start + block.length);
  }
  async function addPictures(event: Event, note: Note) {
    const input = event.currentTarget as HTMLInputElement;
    const files = [...(input.files ?? [])];
    input.value = "";
    for (const file of files) {
      if ((note.images?.length ?? 0) >= 6) { notebook.error = "A note holds up to 6 pictures."; break; }
      if (!file.type.startsWith("image/")) continue;
      try {
        const bitmap = await createImageBitmap(file);
        const scale = Math.min(1, 1000 / bitmap.width);
        const canvas = document.createElement("canvas");
        canvas.width = Math.round(bitmap.width * scale);
        canvas.height = Math.round(bitmap.height * scale);
        canvas.getContext("2d")?.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
        note.images = [...(note.images ?? []), canvas.toDataURL("image/jpeg", 0.8)];
        touch(note);
      } catch {
        notebook.error = "That picture could not be read.";
      }
    }
  }
  function dropPicture(note: Note, index: number) {
    note.images = (note.images ?? []).filter((_, i) => i !== index);
    touch(note);
  }
  function askDelete(id: string) {
    if (confirmDel === id) { deleteNote(id); confirmDel = ""; } else { confirmDel = id; setTimeout(() => (confirmDel = ""), 3000); }
  }
</script>

<div class="nb">
  <aside class="nb-list">
    <div class="nb-head">
      <h1>Notebook</h1>
      <button type="button" class="primary" onclick={() => newNote()}>+ New note</button>
    </div>
    {#each notebook.notes as n (n.id)}
      <button type="button" class="nb-item" class:on={n.id === notebook.selected} onclick={() => (notebook.selected = n.id)}>
        <span class="nb-chip" style={banner(n)}></span>
        <span class="nb-text">
          <b>{n.title || "Untitled note"}</b>
          <small>{when(n.updatedAt)}{#if projectName(n.projectId)} · {projectName(n.projectId)}{/if}</small>
        </span>
      </button>
    {/each}
    {#if notebook.notes.length === 0}<p class="nb-empty">No notes yet. Start with a new note.</p>{/if}
  </aside>

  <section class="nb-edit">
    {#if current}
      <div class="nb-banner" style={banner(current)}>
        <div class="nb-banner-tools">
          {#each THEMES as t (t.id)}
            <button type="button" class="sw" class:on={current.banner.kind === "theme" && current.banner.value === t.id} style="background: {t.css}" title={t.label} aria-label={`${t.label} banner`}
              onclick={() => { current.banner = { kind: "theme", value: t.id }; touch(current); }}></button>
          {/each}
          <label class="pic">Picture<input type="file" accept="image/*" hidden onchange={(e) => pickPicture(e, current)} /></label>
        </div>
      </div>
      <div class="nb-body">
        <input class="nb-title" placeholder="Untitled note" bind:value={current.title} oninput={() => touch(current)} />
        <div class="nb-meta">
          <label>Project
            <select bind:value={current.projectId} onchange={() => touch(current)}>
              <option value={undefined}>None</option>
              {#each consoleState.projects as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
            </select>
          </label>
          <label>AI model
            <select bind:value={current.modelId} onchange={() => touch(current)}>
              <option value={undefined}>None</option>
              <option value="*">All models</option>
              <optgroup label="Chat models">{#each consoleState.profiles.chat as p (p.id)}<option value={p.id}>{p.id}</option>{/each}</optgroup>
              <optgroup label="Work models">{#each consoleState.profiles.work as p (p.id)}<option value={p.id}>{p.id}</option>{/each}</optgroup>
            </select>
          </label>
          <span class="hint">{sharing(current)}</span>
          <span class="grow"></span>
          <button type="button" class="danger" onclick={() => askDelete(current.id)}>{confirmDel === current.id ? "Click again to delete" : "Delete"}</button>
        </div>
        <div class="nb-box">
          <div class="nb-tools" role="toolbar" aria-label="Formatting">
            <button type="button" title="Bold" onclick={() => wrap(current, "**", "**", "bold")}><b>B</b></button>
            <button type="button" title="Italic" onclick={() => wrap(current, "*", "*", "italic")}><i>I</i></button>
            <button type="button" title="Heading" onclick={() => prefixLines(current, "# ")}>H</button>
            <button type="button" title="Bulleted list" onclick={() => prefixLines(current, "- ")}>• List</button>
            <button type="button" title="Checklist" onclick={() => prefixLines(current, "- [ ] ")}>☑ Tasks</button>
            <button type="button" title="Quote" onclick={() => prefixLines(current, "> ")}>❝</button>
            <button type="button" title="Code" onclick={() => wrap(current, "`", "`", "code")}>&lt;/&gt;</button>
            <button type="button" title="Link" onclick={() => wrap(current, "[", "](https://)", "text")}>Link</button>
            <span class="grow"></span>
            <label class="img-btn">Add picture<input type="file" accept="image/*" multiple hidden onchange={(e) => addPictures(e, current)} /></label>
          </div>
          <textarea class="nb-text-area" bind:this={box} placeholder="Write here…" bind:value={current.body} oninput={() => touch(current)}></textarea>
          {#if current.images?.length}
            <div class="nb-pics">
              {#each current.images as src, i (i)}
                <div class="pic-wrap"><img {src} alt={`Picture ${i + 1}`} /><button type="button" aria-label="Remove picture" onclick={() => dropPicture(current, i)}>✕</button></div>
              {/each}
            </div>
          {/if}
        </div>
        {#if notebook.error}<p class="err">{notebook.error}</p>{/if}
      </div>
    {:else}
      <p class="nb-empty big">Pick a note on the left or create a new one.</p>
    {/if}
  </section>
</div>

<style>
  .nb { display: grid; grid-template-columns: 260px minmax(0, 1fr); height: 100%; min-height: 0; color: var(--text); }
  .nb-list { border-right: 1px solid var(--border); overflow-y: auto; padding: 12px; display: flex; flex-direction: column; gap: 6px; }
  .nb-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 6px; }
  .nb-head h1 { font-size: 16px; margin: 0; }
  button { cursor: pointer; font-size: 12px; color: var(--text); }
  .primary { height: 28px; padding: 0 10px; border-radius: 7px; border: 1px solid #8b5cf6; background: rgba(139, 92, 246, .25); }
  .nb-item { display: flex; gap: 10px; align-items: center; text-align: left; padding: 8px; border: 1px solid transparent; border-radius: 8px; background: transparent; }
  .nb-item:hover { background: var(--surface-hover); }
  .nb-item.on { background: var(--surface); border-color: #8b5cf6; }
  .nb-chip { width: 34px; height: 34px; border-radius: 6px; flex: none; background-size: cover; background-position: center; }
  .nb-text { display: flex; flex-direction: column; min-width: 0; }
  .nb-text b { font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .nb-text small { font-size: 11px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .nb-empty { font-size: 12px; color: var(--muted); padding: 8px; }
  .nb-empty.big { padding: 40px; font-size: 14px; }
  .nb-edit { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow-y: auto; }
  .nb-banner { height: 150px; flex: none; background-size: cover; background-position: center; position: relative; }
  .nb-banner-tools { position: absolute; right: 12px; bottom: 10px; display: flex; gap: 6px; align-items: center; padding: 5px 8px; border-radius: 8px; background: rgba(0, 0, 0, .45); }
  .sw { width: 18px; height: 18px; border-radius: 50%; border: 2px solid transparent; padding: 0; }
  .sw.on { border-color: #fff; }
  .pic { font-size: 11px; color: #fff; padding: 2px 8px; border: 1px solid rgba(255, 255, 255, .6); border-radius: 6px; cursor: pointer; }
  .nb-body { padding: 18px 32px 28px; display: flex; flex-direction: column; gap: 10px; flex: 1; min-height: 0; width: 100%; box-sizing: border-box; }
  .nb-title { font-size: 28px; font-weight: 700; border: 0; outline: none; background: transparent; color: var(--text); width: 100%; }
  .nb-meta { display: flex; align-items: center; gap: 10px; font-size: 12px; color: var(--muted); flex-wrap: wrap; }
  .nb-meta select { height: 26px; background: var(--surface); color: var(--text); border: 1px solid var(--border); border-radius: 6px; margin-left: 6px; }
  .grow { flex: 1; }
  .danger { height: 26px; padding: 0 10px; border-radius: 6px; border: 1px solid #b42318; background: transparent; }
  .nb-box { display: flex; flex-direction: column; flex: 1; min-height: 360px; border: 1px solid var(--border); border-radius: 12px; background: var(--surface); overflow: hidden; }
  .nb-tools { display: flex; align-items: center; gap: 4px; padding: 6px 8px; border-bottom: 1px solid var(--border); flex-wrap: wrap; }
  .nb-tools button, .img-btn { height: 26px; padding: 0 9px; border: 1px solid var(--border); border-radius: 6px; background: transparent; color: var(--text); font-size: 12px; display: inline-flex; align-items: center; cursor: pointer; }
  .nb-tools button:hover, .img-btn:hover { background: var(--surface-hover); }
  .nb-text-area { flex: 1; min-height: 260px; resize: none; border: 0; outline: none; background: transparent; color: var(--text); font-size: 14.5px; line-height: 1.6; font-family: inherit; padding: 12px 14px; }
  .nb-pics { display: flex; gap: 8px; flex-wrap: wrap; padding: 8px 10px 10px; border-top: 1px solid var(--border); }
  .pic-wrap { position: relative; }
  .pic-wrap img { height: 84px; border-radius: 8px; display: block; }
  .pic-wrap button { position: absolute; top: 3px; right: 3px; width: 20px; height: 20px; padding: 0; border: 0; border-radius: 50%; background: rgba(0, 0, 0, .6); color: #fff; font-size: 10px; cursor: pointer; }
  .err { color: #f87171; font-size: 12px; margin: 0; }
</style>
