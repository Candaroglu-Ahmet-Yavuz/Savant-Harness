<script lang="ts">
  import { consoleState } from "../lib/store.svelte";
  import Select from "./Select.svelte";
  import { addAutomation, automations, removeAutomation, runAutomation, saveAutomations, scheduleText } from "../lib/automations.svelte";

  let name = $state("");
  let prompt = $state("");
  let area = $state<"chat" | "work">("chat");
  let model = $state("");
  let mode = $state<"daily" | "every">("daily");
  let hour = $state("09");
  let minute = $state("00");
  const hours = Array.from({ length: 24 }, (_, i) => String(i).padStart(2, "0"));
  const minuteOptions = Array.from({ length: 60 }, (_, i) => String(i).padStart(2, "0"));
  const time = $derived(`${hour}:${minute}`);
  let minutes = $state(60);

  const models = $derived(consoleState.profiles[area]);
  $effect(() => { if (!models.some((m) => m.id === model)) model = models[0]?.id ?? ""; });

  const ready = $derived(name.trim() && prompt.trim() && model);
  function add() {
    if (!ready) return;
    addAutomation({ name: name.trim(), prompt: prompt.trim(), area, model, mode, time, minutes: Math.max(1, Number(minutes) || 60) });
    name = ""; prompt = "";
  }
  const when = (ts: number) => (ts ? new Date(ts).toLocaleString() : "never");
</script>

<div class="ap">
  <header class="ap-head">
    <img src={consoleState.theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"} alt="" />
    <div><h1>Automations</h1><p>A prompt sent by itself at a set time. They run while the app is open.</p></div>
  </header>

  <section class="card">
    <h2>New automation</h2>
    <div class="row">
      <input class="grow" placeholder="Name (for example: Morning summary)" bind:value={name} />
    </div>
    <textarea placeholder="What should be sent to the model?" bind:value={prompt}></textarea>
    <div class="row">
      <span>Area</span>
      <Select bind:value={area} label="Area" options={[{ value: "chat", label: "Chat" }, { value: "work", label: "Work" }]} />
      <span>Model</span>
      <Select bind:value={model} label="Model" options={models.map((m) => m.id)} />
      <span>Runs</span>
      <Select bind:value={mode} label="Runs" options={[{ value: "daily", label: "Every day at" }, { value: "every", label: "Every N minutes" }]} />
      {#if mode === "daily"}
        <div class="time-picker">
          <Select bind:value={hour} label="Hour" options={hours} />
          <span aria-hidden="true">:</span>
          <Select bind:value={minute} label="Minute" options={minuteOptions} />
        </div>
      {:else}
        <input type="number" min="1" class="num" bind:value={minutes} /> <span class="hint">minutes</span>
      {/if}
      <span class="grow"></span>
      <button type="button" class="primary" disabled={!ready} onclick={add}>Add</button>
    </div>
  </section>

  <section class="card">
    <h2>Your automations</h2>
    {#each automations.list as a (a.id)}
      <div class="item">
        <label class="sw" title={a.enabled ? "On" : "Off"}>
          <input type="checkbox" bind:checked={a.enabled} onchange={saveAutomations} />
        </label>
        <div class="info">
          <b>{a.name}</b>
          <small>{scheduleText(a)} · {a.area === "work" ? "Work" : "Chat"} · {a.model} · last run: {when(a.lastRun)}</small>
          <small class="pr">{a.prompt.length > 110 ? a.prompt.slice(0, 110) + "…" : a.prompt}</small>
        </div>
        <button type="button" onclick={() => runAutomation(a)}>Run now</button>
        <button type="button" class="danger" onclick={() => removeAutomation(a.id)}>Delete</button>
      </div>
    {/each}
    {#if automations.list.length === 0}<p class="hint">No automations yet. Add one above.</p>{/if}
    {#if !consoleState.engineConnected}<p class="hint">The engine is not connected, so a run will end with an error until it is.</p>{/if}
  </section>
</div>

<style>
  .ap { min-height: 100%; background: var(--bg); color: var(--text); padding: 20px 24px; display: grid; gap: 16px; align-content: start; max-width: 980px; }
  .ap-head { display: flex; align-items: center; gap: 12px; }
  .ap-head img { width: 40px; height: 40px; }
  .ap-head h1 { font-size: 20px; font-weight: 700; margin: 0; }
  .ap-head p { font-size: 12px; color: var(--muted); margin: 2px 0 0; }
  .card { border: 1px solid var(--border); border-radius: 12px; background: var(--surface); padding: 14px 16px; display: grid; gap: 10px; }
  .card h2 { font-size: 14px; margin: 0; }
  .row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; font-size: 12px; color: var(--muted); }
  .grow { flex: 1; }
  input, textarea { background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: 8px; padding: 6px 10px; font-size: 13px; font-family: inherit; }
  textarea { min-height: 80px; resize: vertical; }
  .num { width: 70px; }
  .time-picker { display: inline-flex; align-items: center; gap: 4px; }
  button { height: 28px; padding: 0 12px; border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
  button:disabled { opacity: .4; cursor: default; }
  .primary { border-color: #8b5cf6; background: rgba(139, 92, 246, .25); }
  .danger { border-color: #b42318; }
  .item { display: flex; align-items: center; gap: 10px; padding: 8px 0; border-top: 1px solid var(--border); }
  .item:first-of-type { border-top: 0; }
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .info small { color: var(--muted); font-size: 11px; }
  .info .pr { font-style: italic; }
  .hint { font-size: 12px; color: var(--muted); margin: 0; }
</style>
