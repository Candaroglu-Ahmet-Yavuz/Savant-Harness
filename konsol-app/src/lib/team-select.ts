// Orchestrator + sub-agent selection model.
// Direct TypeScript port of the CLI's SubTeam / TeamDraft logic
// (cli/src/team.rs): master(), set_model, set_effort, active, reset,
// status_summary — same rules, same MASTER teams.

export type ApiEffort = "low" | "high" | "max";
export type EffortLabel = "Low" | "High" | "Max";

export const EFFORT_CYCLE: { label: EffortLabel; api: ApiEffort }[] = [
  { label: "Low", api: "low" },
  { label: "High", api: "high" },
  { label: "Max", api: "max" },
];

export function effortFromApi(api: string): { label: EffortLabel; api: ApiEffort } {
  return EFFORT_CYCLE.find((e) => e.api === api) ?? EFFORT_CYCLE[1];
}

export function effortStep(api: ApiEffort, forward: boolean): ApiEffort {
  const idx = EFFORT_CYCLE.findIndex((e) => e.api === api);
  const next = forward
    ? (idx + 1) % EFFORT_CYCLE.length
    : (idx + EFFORT_CYCLE.length - 1) % EFFORT_CYCLE.length;
  return EFFORT_CYCLE[next].api;
}

export const ORCHESTRATOR_IDS = [
  "SUB-Q6.4-Robust",
  "SUB-Q6.4-Zenith",
  "SUB-Q6.4-Savant",
] as const;

export const ORCHESTRATOR_TEAMS: Record<string, string[]> = {
  "SUB-Q6.4-Robust": ["SUB-Q6.3-Vertex", "SUB-Q6.3-Zenith", "SUB-Q6.3-Savant"],
  "SUB-Q6.4-Zenith": ["SUB-Q6.1-Savant", "SUB-Q6.1-Robust", "SUB-Q6.1-Vertex"],
  "SUB-Q6.4-Savant": ["SUB-Q6.2-Vertex", "SUB-Q6.2-Robust", "SUB-Q6.2-Zenith"],
};

export function orchestratorSequence(orchestratorId: string): string[] {
  return ORCHESTRATOR_TEAMS[orchestratorId] ?? [];
}

export function shortId(id: string): string {
  return id.startsWith("SUB-Q") ? id.slice("SUB-Q".length) : id;
}

export interface SubSlot {
  model: string | null;
  effortApi: ApiEffort;
}

export interface SubTeam {
  orchestrator: string;
  slots: [SubSlot, SubSlot, SubSlot];
}

/** SubTeam::master — MASTER team for an orchestrator, all efforts High. */
export function masterTeam(orchestrator: string): SubTeam {
  const seq = orchestratorSequence(orchestrator);
  const mk = (idx: number): SubSlot => ({
    model: seq[idx] ?? null,
    effortApi: "max",
  });
  return { orchestrator, slots: [mk(0), mk(1), mk(2)] };
}

export function retargetTeam(team: SubTeam, activeId: string): SubTeam {
  if (activeId.startsWith("SUB-Q6.4-") && team.orchestrator !== activeId) {
    return masterTeam(activeId);
  }
  return team;
}

export function resetTeam(team: SubTeam): SubTeam {
  return masterTeam(team.orchestrator);
}

export function isMasterTeam(team: SubTeam): boolean {
  return JSON.stringify(team) === JSON.stringify(masterTeam(team.orchestrator));
}

/** SubTeam::set_model — slot is 1..3; value is a Work model id or "off". */
export function setSlotModel(
  team: SubTeam,
  slot: number,
  value: string,
  workIds: string[],
): { team: SubTeam; error?: string } {
  if (slot < 1 || slot > 3) return { team, error: "Sub-agent slot must be 1, 2 or 3." };
  const idx = slot - 1;
  const slots = team.slots.map((s) => ({ ...s })) as SubTeam["slots"];
  const trimmed = value.trim();
  if (trimmed.toLowerCase() === "off") {
    slots[idx].model = null;
    return { team: { orchestrator: team.orchestrator, slots } };
  }
  const found = workIds.find((id) => id.toLowerCase() === trimmed.toLowerCase());
  if (!found) return { team, error: `Unknown model '${trimmed}'.` };
  if (found.toLowerCase() === team.orchestrator.toLowerCase()) {
    return {
      team,
      error: `${found} is the orchestrator; a sub-agent cannot use the same model.`,
    };
  }
  for (let i = 0; i < slots.length; i++) {
    if (i !== idx && slots[i].model?.toLowerCase() === found.toLowerCase()) {
      return { team, error: `${found} is already Sub-agent ${i + 1}.` };
    }
  }
  slots[idx].model = found;
  return { team: { orchestrator: team.orchestrator, slots } };
}

/** SubTeam::set_effort — slot is 1..3. */
export function setSlotEffort(team: SubTeam, slot: number, api: ApiEffort): SubTeam {
  if (slot < 1 || slot > 3) return team;
  const slots = team.slots.map((s) => ({ ...s })) as SubTeam["slots"];
  slots[slot - 1].effortApi = api;
  return { orchestrator: team.orchestrator, slots };
}

/** SubTeam::active — non-Off slots in order. */
export function activeSubs(team: SubTeam): { id: string; effortApi: ApiEffort }[] {
  return team.slots
    .filter((s) => s.model !== null)
    .map((s) => ({ id: s.model as string, effortApi: s.effortApi }));
}

function effortShort(api: ApiEffort): string {
  return api === "low" ? "L" : api === "max" ? "M" : "H";
}

/** SubTeam::status_summary, e.g. "Orch 6.4-Savant(Max) · Subs 6.2-Vertex(H) off 6.2-Zenith(H)". */
export function statusSummary(team: SubTeam, orchEffortLabel: EffortLabel): string {
  const parts = team.slots.map((s) =>
    s.model ? `${shortId(s.model)}(${effortShort(s.effortApi)})` : "off",
  );
  return `Orch ${shortId(team.orchestrator)}(${orchEffortLabel}) · Subs ${parts.join(" ")}`;
}

export function singleSummary(modelId: string, effLabel: EffortLabel): string {
  return `Model ${shortId(modelId)}(${effLabel})`;
}

/** Composer chip text, e.g. "Orch 6.4-Savant (Max) · 6.2-Vertex · 6.2-Robust · 6.2-Zenith". */
export function chipSummary(
  orchestrator: string | null,
  orchEffortLabel: EffortLabel,
  team: SubTeam | null,
  singleModel: string,
  singleEffortLabel: EffortLabel,
): string {
  if (!orchestrator || !team) return `${singleModel} (${singleEffortLabel})`;
  const subs = team.slots.map((s) => (s.model ? shortId(s.model) : "Off"));
  return `Orch ${shortId(orchestrator)} (${orchEffortLabel}) · ${subs.join(" · ")}`;
}

// ------------------------------------------------------------- picker draft

export const PICKER_ROWS = [
  "Orchestrator",
  "Sub-agent 1",
  "Sub-agent 2",
  "Sub-agent 3",
  "Model",
  "Reset team",
] as const;

export interface TeamSelection {
  orchestrator: string | null;
  orchEffortApi: ApiEffort;
  team: SubTeam;
  singleModel: string;
  singleEffortApi: ApiEffort;
}

export function defaultSelection(workIds: string[]): TeamSelection {
  const orch = "SUB-Q6.4-Robust";
  return {
    orchestrator: null,
    orchEffortApi: "max",
    team: masterTeam(orch),
    singleModel: workIds[0] ?? orch,
    singleEffortApi: "max",
  };
}

export function rowEnabled(sel: TeamSelection, row: number): boolean {
  switch (row) {
    case 0:
      return true;
    case 1:
    case 2:
    case 3:
    case 5:
      return sel.orchestrator !== null;
    case 4:
      return sel.orchestrator === null;
    default:
      return false;
  }
}

/** Cycle the model value of a row (rows 0, 1-3, 4). Mirrors TeamDraft::cycle_value. */
export function cycleRowValue(sel: TeamSelection, row: number, workIds: string[], forward: boolean): TeamSelection {
  if (!rowEnabled(sel, row)) return sel;
  const next = { ...sel, team: { orchestrator: sel.team.orchestrator, slots: sel.team.slots.map((s) => ({ ...s })) as SubTeam["slots"] } };
  if (row === 0) {
    const opts: (string | null)[] = [
      ...workIds.filter((id) => id.startsWith("SUB-Q6.4-")),
      null,
    ];
    const cur = Math.max(0, opts.findIndex((o) => o === sel.orchestrator));
    const idx = forward ? (cur + 1) % opts.length : (cur + opts.length - 1) % opts.length;
    next.orchestrator = opts[idx];
    if (next.orchestrator) next.team = retargetTeam(next.team, next.orchestrator);
    return next;
  }
  if (row >= 1 && row <= 3) {
    const slotIdx = row - 1;
    const orchId = (sel.orchestrator ?? "").toLowerCase();
    const opts: (string | null)[] = [null];
    for (const id of workIds) {
      if (id.toLowerCase() === orchId) continue;
      const usedElsewhere = sel.team.slots.some(
        (s, i) => i !== slotIdx && s.model?.toLowerCase() === id.toLowerCase(),
      );
      if (!usedElsewhere) opts.push(id);
    }
    const cur = Math.max(0, opts.findIndex((o) => o === sel.team.slots[slotIdx].model));
    const idx = forward ? (cur + 1) % opts.length : (cur + opts.length - 1) % opts.length;
    next.team.slots[slotIdx].model = opts[idx];
    return next;
  }
  if (row === 4) {
    if (workIds.length === 0) return sel;
    const cur = Math.max(0, workIds.findIndex((id) => id === sel.singleModel));
    const idx = forward ? (cur + 1) % workIds.length : (cur + workIds.length - 1) % workIds.length;
    next.singleModel = workIds[idx];
    return next;
  }
  return sel;
}

/** Cycle the effort of a row. Mirrors TeamDraft::cycle_effort. */
export function cycleRowEffort(sel: TeamSelection, row: number, forward: boolean): TeamSelection {
  if (!rowEnabled(sel, row)) return sel;
  const next = { ...sel, team: { orchestrator: sel.team.orchestrator, slots: sel.team.slots.map((s) => ({ ...s })) as SubTeam["slots"] } };
  if (row === 0) next.orchEffortApi = effortStep(sel.orchEffortApi, forward);
  else if (row >= 1 && row <= 3) next.team.slots[row - 1].effortApi = effortStep(sel.team.slots[row - 1].effortApi, forward);
  else if (row === 4) next.singleEffortApi = effortStep(sel.singleEffortApi, forward);
  return next;
}

export function rowText(sel: TeamSelection, row: number): { value: string; effort: string } {
  switch (row) {
    case 0:
      return sel.orchestrator
        ? { value: sel.orchestrator, effort: effortFromApi(sel.orchEffortApi).label }
        : { value: "Off", effort: "" };
    case 1:
    case 2:
    case 3: {
      const slot = sel.team.slots[row - 1];
      return slot.model && sel.orchestrator
        ? { value: slot.model, effort: effortFromApi(slot.effortApi).label }
        : { value: "Off", effort: "" };
    }
    case 4:
      return sel.orchestrator
        ? { value: "(used when Orchestrator is Off)", effort: "" }
        : { value: sel.singleModel, effort: effortFromApi(sel.singleEffortApi).label };
    case 5:
      return { value: "restore MASTER team", effort: "" };
    default:
      return { value: "", effort: "" };
  }
}
