<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { browserClose, browserHide, browserNav, browserShow, openUrl, viewPath, type ViewResult } from "../lib/backend";
  import { tools } from "../lib/tools.svelte";
  import { consoleState } from "../lib/store.svelte";

  let { reserveWindowEdges = false }: { reserveWindowEdges?: boolean } = $props();

  // ---------- Width: drag the left edge ----------
  const KEY = "savant-harness-toolsw";
  const clamp = (w: number) => Math.min(Math.max(w, 320), window.innerWidth);
  let width = $state(clamp(Number(localStorage.getItem(KEY)) || 560));
  let dragging = $state(false);
  function startDrag(e: PointerEvent) {
    dragging = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
  }
  function moveDrag(e: PointerEvent) {
    if (dragging) width = clamp(window.innerWidth - e.clientX);
  }
  function endDrag() {
    if (!dragging) return;
    dragging = false;
    try { localStorage.setItem(KEY, String(width)); } catch { /* not saved */ }
  }
  function resizeKey(e: KeyboardEvent) {
    if (e.key === "ArrowLeft") width = clamp(width + 24);
    else if (e.key === "ArrowRight") width = clamp(width - 24);
    else return;
    e.preventDefault();
    try { localStorage.setItem(KEY, String(width)); } catch { /* not saved */ }
  }

  // ---------- Open file ----------
  let pathText = $state("~/Documents");
  let view = $state<ViewResult | null>(null);
  let error = $state("");

  async function open(path: string) {
    error = "";
    try {
      view = await viewPath(path);
      pathText = view.path;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }
  const entries = $derived(view?.kind === "dir" ? view.text.split("\n").filter(Boolean) : []);
  const lines = $derived(view?.kind === "file" ? view.text.split("\n") : []);
  function child(name: string) {
    return `${view?.path.replace(/\/$/, "")}/${name.replace(/\/$/, "")}`;
  }
  function parent() {
    const p = (view?.path ?? pathText).replace(/\/$/, "");
    void open(p.slice(0, p.lastIndexOf("/")) || "/");
  }
  // A file is shown inside its folder; "Up" goes to that folder.

  // Double-click puts the path into the message box; a single click opens it (after a short wait).
  function usePath(path: string) {
    const quoted = /\s/.test(path) ? `"${path}"` : path;
    const area = consoleState.area;
    const now = consoleState.drafts[area];
    consoleState.drafts[area] = now && !now.endsWith(" ") ? `${now} ${quoted} ` : `${now}${quoted} `;
    note = "Path added to the message box";
  }
  let note = $state("");
  let clickTimer: ReturnType<typeof setTimeout> | undefined;
  function rowClick(path: string) {
    clearTimeout(clickTimer);
    clickTimer = setTimeout(() => void open(path), 260);
  }
  function rowDouble(path: string) {
    clearTimeout(clickTimer);
    usePath(path);
  }

  // ---------- Web: the page is shown inside this panel ----------
  let addr = $state("");
  // Web tabs: each keeps an address; one page view is shared, so a tab you switch to reloads.
  let wtabs = $state<{ id: number; url: string }[]>([{ id: 1, url: "" }]);
  let wactive = $state(1);
  let nextTab = 2;
  const src = $derived(wtabs.find((t) => t.id === wactive)?.url ?? "");
  function setUrl(url: string) {
    const tab = wtabs.find((t) => t.id === wactive);
    if (tab) tab.url = url;
  }
  const tabName = (url: string) => {
    if (!url) return "New tab";
    try { return new URL(url).hostname.replace(/^www\./, ""); } catch { return url; }
  };
  function newWebTab() {
    wtabs = [...wtabs, { id: nextTab, url: "" }];
    wactive = nextTab++;
    addr = "";
  }
  function closeWebTab(id: number) {
    const i = wtabs.findIndex((t) => t.id === id);
    wtabs = wtabs.filter((t) => t.id !== id);
    if (wtabs.length === 0) { wtabs = [{ id: nextTab, url: "" }]; wactive = nextTab++; addr = ""; return; }
    if (wactive === id) { wactive = wtabs[Math.min(i, wtabs.length - 1)].id; addr = src; }
  }
  function pickWebTab(id: number) {
    wactive = id;
    addr = wtabs.find((t) => t.id === id)?.url ?? "";
  }
  let slot = $state<HTMLDivElement | undefined>();
  const QUICK: { label: string; url: string }[] = [
    { label: "SubQ", url: "https://subq.ai" },
    { label: "Contest", url: "https://subq.ai/contextmax" },
    { label: "This project", url: "https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness" },
  ];

  function normalise(text: string): string {
    const t = text.trim();
    if (!t) return "";
    if (/^https?:\/\//i.test(t)) return t;
    if (/^[\w-]+(\.[\w-]+)+(\/.*)?$/.test(t)) return "https://" + t;
    return "https://duckduckgo.com/?q=" + encodeURIComponent(t);
  }
  function go(text: string) {
    const url = normalise(text);
    if (!url) return;
    addr = url;
    setUrl(url);
  }

  // The page is a separate view placed over the empty area below the address bar.
  $effect(() => {
    if (!tools.open || tools.tab !== "browser" || !src || !slot || dragging) {
      void browserHide().catch(() => {});
      return;
    }
    const el = slot;
    const place = () => {
      const r = el.getBoundingClientRect();
      // A native child webview sits above the DOM. Leave the outer resize grips uncovered.
      const inset = reserveWindowEdges ? 10 : 0;
      const x = Math.max(inset, r.left);
      const y = Math.max(inset, r.top);
      const w = Math.min(window.innerWidth - inset, r.right) - x;
      const h = Math.min(window.innerHeight - inset, r.bottom) - y;
      if (w <= 0 || h <= 0) { void browserHide().catch(() => {}); return; }
      void browserShow(src, x, y, w, h).catch((e) => (webNote = String(e)));
    };
    place();
    const ro = new ResizeObserver(place);
    ro.observe(el);
    window.addEventListener("resize", place);
    return () => { ro.disconnect(); window.removeEventListener("resize", place); };
  });
  // Closing the panel removes the page, so its memory is freed.
  $effect(() => { if (!tools.open) void browserClose().catch(() => {}); });
  let webNote = $state("");

  onMount(() => {
    let stop: (() => void) | undefined;
    void listen<string>("browser-url", (event) => { addr = event.payload; setUrl(event.payload); }).then((un) => (stop = un));
    return () => stop?.();
  });
</script>

{#if tools.open}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex -->
  <aside class="tools" aria-label="Tools panel" style="width: {width}px">
    <div
      class="grip" class:on={dragging} role="separator" aria-orientation="vertical" aria-label="Resize panel" aria-valuenow={width} aria-valuemin={320} aria-valuemax={1600} tabindex="0"
      onpointerdown={startDrag} onpointermove={moveDrag} onpointerup={endDrag} onpointercancel={endDrag} onkeydown={resizeKey}
    ></div>
    <div class="tabs">
      <button type="button" class:on={tools.tab === "files"} onclick={() => (tools.tab = "files")}>Open file</button>
      <button type="button" class:on={tools.tab === "browser"} onclick={() => (tools.tab = "browser")}>Web</button>
      <span class="grow"></span>
      <button type="button" class="x" aria-label="Close panel" onclick={() => (tools.open = false)}>✕</button>
    </div>

    {#if tools.tab === "files"}
      <div class="bar">
        <input type="text" bind:value={pathText} placeholder="~/Documents/notes.md" onkeydown={(e) => e.key === "Enter" && open(pathText)} />
        <button type="button" onclick={() => open(pathText)}>Open</button>
        <button type="button" onclick={parent} disabled={!view} title="Go to the folder above">Up</button>
      </div>
      <div class="places">
        {#each ["~/Desktop", "~/Documents", "~/Downloads"] as place (place)}
          <button type="button" onclick={() => open(place)}>{place.slice(2)}</button>
        {/each}
      </div>
      {#if error}<p class="err">{error}</p>{/if}
      {#if note}<p class="hint">{note}</p>{/if}
      <div class="body">
        {#if !view}
          <p class="hint">Pick a folder or type a path. Files open read-only. Hidden files and anything that looks like a key or a secret stay closed.</p>
        {:else if view.kind === "dir"}
          <p class="path" ondblclick={() => usePath(view!.path)} title="Double-click to add the folder path to the message box">{view.path}</p>
          <ul class="list">
            {#each entries as name (name)}
              <li><button type="button" title="Click to open, double-click to add the path to the message box" onclick={() => rowClick(child(name))} ondblclick={() => rowDouble(child(name))}>{name}</button></li>
            {/each}
            {#if entries.length === 0}<li class="hint">Empty folder</li>{/if}
          </ul>
        {:else if view.kind === "image"}
          <p class="path" ondblclick={() => usePath(view!.path)} title="Double-click to add the path to the message box">{view.path}</p>
          <img class="pic" src={view.text} alt={view.path} ondblclick={() => usePath(view!.path)} />
        {:else}
          <p class="path" ondblclick={() => usePath(view!.path)} title="Double-click to add the path to the message box">{view.path}</p>
          <div class="code">
            {#each lines as line, i (i)}<div class="ln"><span>{i + 1}</span><code>{line}</code></div>{/each}
          </div>
        {/if}
      </div>
    {:else}
      <div class="wtabs">
        {#each wtabs as t (t.id)}
          <div class="wtab" class:on={t.id === wactive}>
            <button type="button" class="wtab-main" onclick={() => pickWebTab(t.id)} title={t.url || "New tab"}>{tabName(t.url)}</button>
            <button type="button" class="wtab-x" aria-label="Close tab" onclick={() => closeWebTab(t.id)}>✕</button>
          </div>
        {/each}
        <button type="button" class="wtab-new" aria-label="New tab" title="New tab" onclick={newWebTab}>+</button>
      </div>
      <div class="bar">
        <button type="button" onclick={() => browserNav("back")} disabled={!src} aria-label="Back">←</button>
        <button type="button" onclick={() => browserNav("forward")} disabled={!src} aria-label="Forward">→</button>
        <button type="button" onclick={() => browserNav("reload")} disabled={!src} aria-label="Reload">⟳</button>
        <input type="text" bind:value={addr} placeholder="Search or enter a web address" onkeydown={(e) => e.key === "Enter" && go(addr)} />
        <button type="button" onclick={() => src && openUrl(src)} disabled={!src} title="Open this page in your system browser">System browser</button>
      </div>
      {#if !src}
        <div class="places">
          {#each QUICK as q (q.url)}
            <button type="button" onclick={() => go(q.url)}>{q.label}</button>
          {/each}
        </div>
        <p class="hint">Type an address or a search above. The page opens here, inside the app.</p>
      {/if}
      {#if webNote}<p class="err">{webNote}</p>{/if}
      <div class="slot" bind:this={slot}></div>
    {/if}
  </aside>
{/if}

<style>
  .tools {
    position: fixed; top: 40px; right: 0; bottom: 0; max-width: 100vw; z-index: 40;
    display: flex; flex-direction: column; background: var(--surface); color: var(--text);
    border-left: 1px solid var(--border); box-shadow: var(--shadow);
  }
  .grip { position: absolute; left: -4px; top: 0; bottom: 0; width: 9px; cursor: col-resize; z-index: 2; touch-action: none; }
  .grip::after { content: ""; position: absolute; left: 4px; top: 0; bottom: 0; width: 2px; background: transparent; }
  .grip:hover::after, .grip.on::after, .grip:focus-visible::after { background: #8b5cf6; }
  .slot { flex: 1; min-height: 0; }
  .wtabs { display: flex; align-items: stretch; height: 30px; padding: 0 8px; overflow-x: auto; scrollbar-width: none; border-bottom: 1px solid var(--border); }
  .wtab { display: flex; align-items: stretch; min-width: 0; max-width: 160px; flex: none; border-right: 1px solid var(--border); }
  .wtab.on { background: var(--surface); box-shadow: inset 0 -2px 0 #8b5cf6; }
  .wtab button { border: 0; border-radius: 0; background: transparent; height: 100%; }
  .wtab-main { padding: 0 6px 0 10px; font-size: 12px; max-width: 130px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .wtab-x { width: 20px; padding: 0; opacity: .55; }
  .wtab-new { border: 0; border-radius: 0; height: 100%; width: 28px; padding: 0; font-size: 15px; }
  .tabs { display: flex; align-items: center; gap: 4px; padding: 8px; border-bottom: 1px solid var(--border); }
  .grow { flex: 1; }
  .bar, .places { display: flex; gap: 6px; padding: 8px; align-items: center; }
  .places { padding-top: 0; }
  button { height: 28px; padding: 0 10px; border: 1px solid var(--border); border-radius: 7px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
  button:hover:not(:disabled) { background: rgba(255, 255, 255, .08); }
  button:disabled { opacity: .4; cursor: default; }
  .tabs button.on { background: rgba(139, 92, 246, .25); border-color: #8b5cf6; }
  .x { border: none; }
  input { flex: 1; min-width: 0; height: 28px; padding: 0 10px; border: 1px solid var(--border); border-radius: 7px; background: rgba(0, 0, 0, .3); color: var(--text); font-size: 12px; }
  .body { flex: 1; min-height: 0; overflow: auto; padding: 8px; }
  .hint { opacity: .7; font-size: 12px; padding: 8px; margin: 0; }
  .err { color: #f87171; font-size: 12px; padding: 0 8px; margin: 0 0 4px; }
  .path { font-size: 11px; opacity: .7; margin: 0 0 6px; word-break: break-all; }
  .list { list-style: none; margin: 0; padding: 0; }
  .list button { width: 100%; text-align: left; border: none; height: 26px; }
  .pic { max-width: 100%; border-radius: 6px; }
  .path { cursor: copy; }
  .code { font-family: ui-monospace, monospace; font-size: 12px; }
  .ln { display: flex; gap: 10px; }
  .ln span { width: 42px; text-align: right; opacity: .45; flex: none; user-select: none; }
  .ln code { white-space: pre-wrap; word-break: break-word; }
</style>
