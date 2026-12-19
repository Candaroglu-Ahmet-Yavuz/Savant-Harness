<script lang="ts">
  import { consoleState } from "../lib/store.svelte";
</script>

<div class="ap">
  <header class="ap-head">
    <img src={consoleState.theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"} alt="" />
    <div><h1>Automations</h1><p>Scheduled and triggered runs</p></div>
  </header>
  <section class="ap-empty">
    <svg viewBox="0 0 24 24" width="40" height="40" aria-hidden="true"><circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M12 7v5l3 2" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>
    <h2>No automations yet</h2>
    <p>This page is a placeholder. Automations will be available once the engine is connected.</p>
  </section>
</div>

<style>
  .ap { min-height: 100%; background: var(--bg); color: var(--text); padding: 20px 24px; display: grid; gap: 16px; align-content: start; }
  .ap-head { display: flex; align-items: center; gap: 12px; }
  .ap-head img { width: 40px; height: 40px; }
  .ap-head h1 { font-size: 20px; font-weight: 700; }
  .ap-head p { font-size: 12px; color: var(--muted); }
  .ap-empty { border: 1px dashed var(--border); border-radius: 14px; padding: 60px 20px; display: grid; justify-items: center; gap: 8px; text-align: center; color: var(--muted); }
  .ap-empty h2 { font-size: 15px; color: var(--text); font-weight: 600; }
  .ap-empty p { font-size: 12.5px; max-width: 420px; }
</style>
