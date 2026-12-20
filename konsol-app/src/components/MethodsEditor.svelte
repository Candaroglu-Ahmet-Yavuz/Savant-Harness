<script lang="ts">
  import { listMethods, saveMethod, resetMethod, type Method } from "../lib/backend";

  let methods = $state<Method[]>([]);
  let name = $state("");
  let text = $state("");
  let note = $state("");

  const template = "---\ntitle: My method\nstrong: keyword\nweak: \n---\n\n## Procedure\n1. \n";

  async function load(keep = name): Promise<void> {
    try {
      methods = await listMethods();
      pick(methods.some((m) => m.name === keep) ? keep : (methods[0]?.name ?? ""));
    } catch {
      note = "Methods are not available here.";
    }
  }

  function pick(next: string): void {
    name = next;
    text = methods.find((m) => m.name === next)?.text ?? template;
  }

  async function save(): Promise<void> {
    try {
      await saveMethod(name.trim(), text);
      note = "Saved.";
      await load(name.trim());
    } catch (error) {
      note = String(error);
    }
  }

  async function reset(): Promise<void> {
    try {
      await resetMethod(name);
      note = "Back to the built-in version.";
      await load();
    } catch (error) {
      note = String(error);
    }
  }
</script>

<details class="methods" ontoggle={(event) => (event.currentTarget as HTMLDetailsElement).open && load()}>
  <summary>Methods · SUB-Q6.4-Robust</summary>
  <select aria-label="Method" value={name} onchange={(event) => pick(event.currentTarget.value)}>
    {#each methods as method (method.name)}
      <option value={method.name}>{method.name}{method.custom ? " (yours)" : ""}</option>
    {/each}
  </select>
  <input aria-label="Method name" bind:value={name} placeholder="name-of-method" />
  <textarea aria-label="Method text" rows="12" bind:value={text}></textarea>
  <div class="methods-actions">
    <button type="button" onclick={save}>Save</button>
    <button type="button" onclick={reset}>Reset</button>
    <button type="button" onclick={() => { name = "my-method"; text = template; }}>New</button>
  </div>
  {#if note}<p class="methods-note">{note}</p>{/if}
</details>
