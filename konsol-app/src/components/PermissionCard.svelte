<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { answerPermission } from "../lib/backend";

  type Request = { id: number; code: string };
  let queue: Request[] = $state([]);
  let note = $state("");
  // "Allow for this session": later programs run without asking until the app closes.
  let allowSession = false;

  const current = $derived(queue[0]);

  async function answer(allow: boolean, text = "") {
    const req = queue[0];
    if (!req) return;
    queue = queue.slice(1);
    note = "";
    await answerPermission(req.id, allow, text);
  }

  onMount(() => {
    let stop: (() => void) | undefined;
    void listen<Request>("permission-request", (event) => {
      if (allowSession) void answerPermission(event.payload.id, true, "");
      else queue = [...queue, event.payload];
    }).then((un) => (stop = un));
    return () => stop?.();
  });

  function allowForSession() {
    allowSession = true;
    void answer(true);
  }
</script>

{#if current}
  <div class="perm" role="alertdialog" aria-label="Permission request">
    <div class="perm-head">
      <strong>SubQ wants to run a Python program</strong>
      {#if queue.length > 1}<span class="count">1 of {queue.length}</span>{/if}
    </div>
    <p class="perm-sub">It runs in a sandbox: no network, no home folder, a time limit. Read the code, then choose.</p>
    <pre class="perm-code">{current.code}</pre>
    <div class="perm-actions">
      <button type="button" class="allow" onclick={() => answer(true)}>Allow</button>
      <button type="button" onclick={allowForSession}>Allow for this session</button>
      <button type="button" class="deny" onclick={() => answer(false, note)}>Deny</button>
    </div>
    <div class="perm-note">
      <input type="text" bind:value={note} placeholder="Tell SubQ what to do instead…" onkeydown={(e) => e.key === "Enter" && answer(false, note)} />
      <button type="button" onclick={() => answer(false, note)} disabled={!note.trim()}>Send</button>
    </div>
  </div>
{/if}

<style>
  .perm {
    position: fixed; left: 50%; bottom: 96px; transform: translateX(-50%); z-index: 60;
    width: min(720px, 92vw); padding: 14px 16px; border-radius: 12px;
    background: rgba(18, 14, 30, 0.97); color: var(--text);
    border: 2px solid #8b5cf6; box-shadow: 0 0 0 1px rgba(139, 92, 246, .35), 0 10px 40px rgba(139, 92, 246, .35);
  }
  .perm-head { display: flex; align-items: center; justify-content: space-between; font-size: 14px; }
  .count { font-size: 11px; opacity: .7; }
  .perm-sub { margin: 4px 0 8px; font-size: 12px; opacity: .75; }
  .perm-code { max-height: 220px; overflow: auto; margin: 0 0 10px; padding: 10px; border-radius: 8px; background: rgba(0, 0, 0, .45); border: 1px solid rgba(139, 92, 246, .3); font-size: 12px; white-space: pre-wrap; }
  .perm-actions { display: flex; flex-wrap: wrap; gap: 8px; }
  button { height: 30px; padding: 0 12px; border-radius: 8px; border: 1px solid rgba(139, 92, 246, .6); background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
  button:hover:not(:disabled) { background: rgba(139, 92, 246, .22); }
  button:disabled { opacity: .4; cursor: default; }
  .allow { background: #8b5cf6; border-color: #8b5cf6; color: #fff; }
  .allow:hover:not(:disabled) { background: #7c3aed; }
  .perm-note { display: flex; gap: 8px; margin-top: 10px; }
  .perm-note input { flex: 1; height: 30px; padding: 0 10px; border-radius: 8px; border: 1px solid rgba(139, 92, 246, .45); background: rgba(0, 0, 0, .35); color: var(--text); font-size: 12px; }
</style>
