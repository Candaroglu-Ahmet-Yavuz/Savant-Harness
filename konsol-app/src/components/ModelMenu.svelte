<!-- Model list. Chat: each name with its helpers. Work: name, character and thinking system. -->
<script lang="ts">
  import { DISCIPLINE_ORDER, DISCIPLINE_TITLES, type Area, type DisciplineVersion, type ProfileItem } from "../lib/catalog";
  import { consoleState } from "../lib/store.svelte";
  import { SNAP_FOR } from "../lib/snap";

  interface Props {
    area?: Area;
    selected: string;
    query?: string;
    onpick: (id: string) => void;
  }

  let { area = "chat", selected, query = "", onpick }: Props = $props();

  /** Chat: shown beside each name; a label only, it does not change the request. */
  const HELPERS: Record<DisciplineVersion, string[]> = {
    "6.4": ["Robust", "Zenith", "Savant"],
    "6.3": ["Vertex", "Zenith", "Savant"],
    "6.2": ["Zenith", "Robust", "Vertex"],
    "6.1": ["Savant", "Robust", "Vertex"],
  };
  const FAMILIES = ["Stark", "Grand", "Flash"];
  /** Work: the four characters, in this order. */
  const CHARACTERS = [
    { name: "Robust", trait: "Resilient skeptic · stress-tests every optimistic assumption" },
    { name: "Zenith", trait: "Decisive commander · ranks options and commits to a path" },
    { name: "Vertex", trait: "Structural architect · maps dependencies and trade-offs" },
    { name: "Savant", trait: "Evidence-obsessed researcher · audits resources and risk" },
  ];

  /** Work: the order of the characters inside each generation. */
  const WORK_ORDER: Record<DisciplineVersion, string[]> = {
    "6.4": ["Robust", "Zenith", "Savant"],
    "6.3": ["Vertex", "Zenith", "Savant"],
    "6.2": ["Zenith", "Robust", "Vertex"],
    "6.1": ["Savant", "Robust", "Vertex"],
  };
  const groupOf = (item: ProfileItem) => {
    const names = area === "work" ? WORK_ORDER[item.discipline] : FAMILIES;
    const i = names.findIndex((name) => item.id.endsWith(name));
    return i < 0 ? names.length : i;
  };
  const generation = (item: ProfileItem) => DISCIPLINE_ORDER.indexOf(item.discipline);
  const trait = (item: ProfileItem) => CHARACTERS.find((c) => item.id.endsWith(c.name))?.trait ?? "";
  // Chat lists by family (Stark, Grand, Flash); Work by generation (6.4 down to 6.1).
  const models = $derived(
    consoleState.profiles[area]
      .filter((item) => item.id.toLowerCase().includes(query.trim().toLowerCase()))
      .slice()
      .sort((a, b) =>
        area === "work"
          ? generation(a) - generation(b) || groupOf(a) - groupOf(b)
          : groupOf(a) - groupOf(b) || generation(a) - generation(b),
      ),
  );

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    const items = Array.from((event.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>(".mm-item"));
    const at = items.indexOf(document.activeElement as HTMLButtonElement);
    const next = event.key === "ArrowDown" ? at + 1 : at - 1;
    event.preventDefault();
    items[(next + items.length) % items.length]?.focus();
  }
</script>

<div class="mm" role="listbox" tabindex="-1" aria-label="Models" onkeydown={onKeydown}>
  {#each models as item, i (item.id)}
    {#if area === "work" && i > 0 && models[i - 1].discipline !== item.discipline}
      <hr class="mm-sep" />
    {/if}
    <button type="button" class="mm-item" role="option" aria-selected={selected === item.id} onclick={() => onpick(item.id)}>
      <span class="mm-name">{item.id}</span>
      {#if area === "work"}
        <span class="mm-trait">
          {trait(item)}
          {#if SNAP_FOR[item.id]}
            <span class="mm-snap" title={`Asks ${SNAP_FOR[item.id]} for yes/no, choice and score decisions`}>{SNAP_FOR[item.id].replace("subq-snap-", "Snap-")}</span>
          {/if}
        </span>
        <span class="mm-system">{DISCIPLINE_TITLES[item.discipline].slice(4)}</span>
      {:else}
        <span class="mm-helpers">
          {#each HELPERS[item.discipline] as name (name)}
            <span class="mm-chip">Q{item.discipline}-{name}</span>
          {/each}
        </span>
      {/if}
    </button>
  {:else}
    <p class="mm-empty">No matching models.</p>
  {/each}
</div>
