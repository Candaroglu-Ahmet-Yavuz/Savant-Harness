import {
  connectKey,
  disconnectKey,
  fetchAppInfo,
  fetchEngineStatus,
  fetchProfiles,
  sendChat,
  sendMockPrompt,
  type EngineStatus,
} from "./backend";
import { loadAgentCatalog } from "./agents-data";
import { DESKTOP_RUNTIME, TEAM_ENVIRONMENT } from "./team-env";
import {
  activeSubs,
  defaultSelection,
  effortFromApi,
  type TeamSelection,
} from "./team-select";
import {
  EFFORT_API_MAP,
  ENGINE_ID,
  type AppInfo,
  type Area,
  type Effort,
  type ProfileItem,
  type ReasoningEffort,
  type Theme,
} from "./catalog";

export interface AttachmentEntry {
  id: string;
  name: string;
  size: number;
  kind: "image" | "file";
  /** Object URL for in-chat preview only; never persisted, never uploaded. */
  url?: string;
}

export interface TeamStep {
  agent: string;
  phase: "planning" | "sub-agent" | "final";
  status: "working" | "done" | "failed";
  /** Effort label used for this step (Low | High | Max). */
  effort: string;
  ms: number;
  tokIn: number;
  tokOut: number;
  tokReason: number;
  tokCache: number;
  /** Handoff note (sub-agent text or error message); shown folded in the UI. */
  note?: string;
}

export interface MessageEntry {
  id: number;
  sender: "user" | "mock";
  /** Engine error card; excluded from live history. */
  error?: boolean;
  /** Completed team run attached to the final orchestrator reply. */
  teamRun?: { steps: TeamStep[] };
  attachments?: AttachmentEntry[];
  area: Area;
  model: string;
  effort: Effort;
  effortApi: ReasoningEffort;
  text: string;
  at?: number;
  ms?: number;
  tokIn?: number;
  tokOut?: number;
  tokReason?: number;
  tokCacheRead?: number;
  tokCacheWrite?: number;
}

export interface UsageRecord {
  at: number;
  model: string;
  effort?: string;
  area: Area;
  project: string;
  tokIn: number;
  tokOut: number;
  tokReason: number;
  tokCache: number;
  ms: number;
  activeMs: number;
}
const STORAGE_USAGE = "savant-harness-usage";
export function readUsage(): UsageRecord[] {
  try {
    const raw = localStorage.getItem(STORAGE_USAGE);
    const list = raw ? (JSON.parse(raw) as UsageRecord[]) : [];
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
}
function appendUsage(rec: UsageRecord): void {
  try {
    const list = readUsage();
    list.push(rec);
    localStorage.setItem(STORAGE_USAGE, JSON.stringify(list.slice(-20000)));
  } catch {
    // Storage unavailable.
  }
}

/** Yaklaşık token sayacı (motor bağlanana kadar): ~4 karakter = 1 token. */
export function estimateTokens(text: string): number {
  return text ? Math.max(1, Math.ceil(text.length / 4)) : 0;
}

// --- Pricing (USD per 1M tokens), local only -------------------------------
export interface Pricing {
  input: number | null;
  cache: number | null;
  output: number | null;
}

const STORAGE_PRICING = "savant-harness-pricing";
/** SubQ Savant 1.4 list price, USD per 1M tokens. Reasoning uses the output price. */
export const SUBQ_DEFAULT_PRICING = { input: 0.1, cache: 0.01, output: 0.5 } as const;

function parsePrice(value: unknown): number | null {
  const n = typeof value === "number" ? value : Number(value);
  return Number.isFinite(n) && n >= 0 ? n : null;
}

export function readPricing(): Pricing {
  try {
    const raw = localStorage.getItem(STORAGE_PRICING);
    if (!raw) return { ...SUBQ_DEFAULT_PRICING };
    const parsed = JSON.parse(raw) as Partial<Record<keyof Pricing, unknown>>;
    return {
      input: parsePrice(parsed.input),
      cache: parsePrice(parsed.cache),
      output: parsePrice(parsed.output),
    };
  } catch {
    return { input: null, cache: null, output: null };
  }
}

/** Reactive pricing shared by Settings, Workspace, and the Context panel. */
export const pricingState: Pricing = $state(readPricing());

export function writePricing(next: Pricing): void {
  pricingState.input = next.input;
  pricingState.cache = next.cache;
  pricingState.output = next.output;
  try {
    if (next.input === null && next.cache === null && next.output === null) {
      localStorage.removeItem(STORAGE_PRICING);
    } else {
      localStorage.setItem(STORAGE_PRICING, JSON.stringify(next));
    }
  } catch {
    // Storage unavailable; pricing stays in memory for this session.
  }
}

export function hasPricing(p: Pricing): boolean {
  return p.input !== null || p.cache !== null || p.output !== null;
}

/** Estimated USD cost; reasoning tokens are billed at the output rate. */
export function estimateCostUsd(
  tokIn: number,
  tokCacheRead: number,
  tokOut: number,
  tokReason: number,
  p: Pricing = pricingState,
): number {
  if (!hasPricing(p)) return 0;
  return (
    (tokIn / 1_000_000) * (p.input ?? 0) +
    (tokCacheRead / 1_000_000) * (p.cache ?? 0) +
    ((tokOut + tokReason) / 1_000_000) * (p.output ?? 0)
  );
}

export function formatUsd(n: number): string {
  return n > 0 && n < 0.0001 ? `$${n.toFixed(6)}` : `$${n.toFixed(4)}`;
}

export interface Project {
  id: string;
  name: string;
  description: string;
  folder: string;
  createdAt: number;
  updatedAt: number;
}

export interface ConversationThread {
  id: string;
  area: Area;
  title: string;
  projectId?: string;
  createdAt: number;
  updatedAt: number;
  messages: MessageEntry[];
}

const STORAGE_THEME = "savant-harness-theme";
const STORAGE_SELECTION = "savant-harness-selection";
const STORAGE_PROJECTS = "savant-harness-projects";

function readSavedProjects(): Project[] {
  if (typeof window === "undefined") return [];
  try {
    const raw = localStorage.getItem(STORAGE_PROJECTS);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter((item): item is Record<string, unknown> => Boolean(item) && typeof item === "object")
      .map((item) => ({
        id: typeof item.id === "string" ? item.id : `p-${Date.now()}`,
        name: typeof item.name === "string" ? item.name : "Untitled",
        description: typeof item.description === "string" ? item.description : "",
        folder: typeof item.folder === "string" ? item.folder : "",
        createdAt: typeof item.createdAt === "number" ? item.createdAt : Date.now(),
        updatedAt: typeof item.updatedAt === "number" ? item.updatedAt : Date.now(),
      }));
  } catch {
    return [];
  }
}

function persistProjects(): void {
  if (typeof window === "undefined") return;
  try {
    localStorage.setItem(STORAGE_PROJECTS, JSON.stringify(consoleState.projects));
  } catch {
    // Ignore restricted storage.
  }
}

interface SavedSelection {
  chatModel?: string;
  workModel?: string;
  chatEffort?: Effort;
  workEffort?: Effort;
}

function readSavedTheme(): Theme {
  if (typeof window === "undefined") return "night";
  try {
    const saved = localStorage.getItem(STORAGE_THEME);
    if (saved === "light" || saved === "night") return saved;
  } catch {
    // Storage unavailable.
  }
  return "night";
}

function readSavedSelection(): SavedSelection {
  if (typeof window === "undefined") return {};
  try {
    const raw = localStorage.getItem(STORAGE_SELECTION);
    if (!raw) return {};
    const parsed = JSON.parse(raw) as SavedSelection;
    return parsed && typeof parsed === "object" ? parsed : {};
  } catch {
    return {};
  }
}

function persistSelection(): void {
  if (typeof window === "undefined") return;
  const payload: SavedSelection = {
    chatModel: consoleState.selectedModelId.chat,
    workModel: consoleState.selectedModelId.work,
    chatEffort: consoleState.effortByArea.chat,
    workEffort: consoleState.effortByArea.work,
  };
  try {
    localStorage.setItem(STORAGE_SELECTION, JSON.stringify(payload));
  } catch {
    // Ignore restricted storage.
  }
}

const saved = readSavedSelection();
let messageSeq = 1;
let threadSeq = 1;

function createThread(area: Area, projectId?: string | null): ConversationThread {
  const now = Date.now();
  return {
    id: `t-${threadSeq++}`,
    area,
    title: "New chat",
    ...(projectId ? { projectId } : {}),
    createdAt: now,
    updatedAt: now,
    messages: [],
  };
}

const initialChatThread = createThread("chat");
const initialWorkThread = createThread("work");

export const consoleState = $state({
  appInfo: {
    name: "Savant-Harness",
    version: "0.1.0",
    engine: ENGINE_ID,
    status: "not connected",
  } as AppInfo,
  area: "chat" as Area,
  theme: readSavedTheme() as Theme,
  profiles: {
    chat: [] as ProfileItem[],
    work: [] as ProfileItem[],
  },
  profilesLoaded: false,
  profilesError: "",
  selectedModelId: {
    chat: saved.chatModel ?? "",
    work: saved.workModel ?? "",
  },
  effortByArea: {
    chat: (saved.chatEffort === "Medium" || !saved.chatEffort ? "High" : saved.chatEffort) as Effort,
    work: (saved.workEffort === "Medium" || !saved.workEffort ? "High" : saved.workEffort) as Effort,
  },
  modelSearchQuery: "",
  historySearchQuery: "",
  modelMenuOpen: false,
  sidebarOpen: true,
  sidebarWidth: Number(localStorage.getItem("savant-harness-sbw")) || 220,
  traceOpen: false,
  settingsOpen: false,
  engineConnected: false,
  engineMasked: null as string | null,
  sending: false,
  dashboardOpen: false,
  view: "console" as "console" | "dashboard" | "calendar" | "projects" | "automations" | "subagents",
  projects: readSavedProjects() as Project[],
  activeProjectId: null as string | null,
  usageVersion: 0,
  expandedLayerId: null as string | null,
  threads: [initialChatThread, initialWorkThread] as ConversationThread[],
  activeThreadId: {
    chat: initialChatThread.id,
    work: initialWorkThread.id,
  },
  drafts: {
    chat: "",
    work: "",
  },
});

export function applyTheme(theme: Theme = consoleState.theme): void {
  consoleState.theme = theme;
  if (typeof document !== "undefined") {
    document.documentElement.dataset.theme = theme;
  }
  try {
    localStorage.setItem(STORAGE_THEME, theme);
  } catch {
    // Ignore restricted storage.
  }
}

export function toggleTheme(): void {
  applyTheme(consoleState.theme === "light" ? "night" : "light");
}

export function setArea(area: Area): void {
  consoleState.view = "console";
  consoleState.area = area;
  consoleState.modelMenuOpen = false;
}

export function selectProfile(profileId: string): void {
  consoleState.selectedModelId[consoleState.area] = profileId;
  consoleState.modelMenuOpen = false;
  consoleState.modelSearchQuery = "";
  persistSelection();
}

export function setEffort(effort: Effort): void {
  consoleState.effortByArea[consoleState.area] = effort;
  persistSelection();
}

export function activeProfile(): ProfileItem | null {
  const list = consoleState.profiles[consoleState.area];
  if (list.length === 0) return null;
  const chosenId = consoleState.selectedModelId[consoleState.area];
  return list.find((p) => p.id === chosenId) ?? list[0];
}

export function activeEffort(): Effort {
  return consoleState.effortByArea[consoleState.area];
}

export function activeThread(): ConversationThread {
  const area = consoleState.area;
  const id = consoleState.activeThreadId[area];
  const found = consoleState.threads.find((t) => t.id === id);
  if (found) return found;
  const fallback = consoleState.threads.find((t) => t.area === area);
  if (fallback) {
    consoleState.activeThreadId[area] = fallback.id;
    return fallback;
  }
  const fresh = createThread(area);
  consoleState.threads.unshift(fresh);
  consoleState.activeThreadId[area] = fresh.id;
  return fresh;
}

export function activeProject(): Project | null {
  if (!consoleState.activeProjectId) return null;
  return consoleState.projects.find((p) => p.id === consoleState.activeProjectId) ?? null;
}

export function createProject(input: {
  name: string;
  description?: string;
  folder?: string;
}): Project {
  const now = Date.now();
  const project: Project = {
    id: `p-${now}-${Math.random().toString(36).slice(2, 6)}`,
    name: input.name.trim() || "Untitled project",
    description: (input.description ?? "").trim(),
    folder: (input.folder ?? "").trim(),
    createdAt: now,
    updatedAt: now,
  };
  consoleState.projects.unshift(project);
  persistProjects();
  return project;
}

export function renameProject(
  projectId: string,
  patch: { name?: string; description?: string; folder?: string },
): void {
  const target = consoleState.projects.find((p) => p.id === projectId);
  if (!target) return;
  if (patch.name !== undefined && patch.name.trim()) {
    target.name = patch.name.trim();
  }
  if (patch.description !== undefined) {
    target.description = patch.description.trim();
  }
  if (patch.folder !== undefined) {
    target.folder = patch.folder.trim();
  }
  target.updatedAt = Date.now();
  persistProjects();
}

export function deleteProject(projectId: string): void {
  consoleState.projects = consoleState.projects.filter((p) => p.id !== projectId);
  for (const thread of consoleState.threads) {
    if (thread.projectId === projectId) {
      delete thread.projectId;
    }
  }
  if (consoleState.activeProjectId === projectId) {
    consoleState.activeProjectId = null;
  }
  persistProjects();
}

export function openProject(projectId: string | null): void {
  consoleState.activeProjectId = projectId;
  consoleState.view = "projects";
}

export function startNewChat(projectId?: string | null): void {
  consoleState.view = "console";
  const area = consoleState.area;
  const targetProjectId = projectId !== undefined ? projectId : consoleState.activeProjectId;
  if (projectId !== undefined) {
    consoleState.activeProjectId = projectId;
  }
  const fresh = createThread(area, targetProjectId);
  consoleState.threads.unshift(fresh);
  consoleState.activeThreadId[area] = fresh.id;
  consoleState.drafts[area] = "";
  consoleState.view = "console";
  if (targetProjectId) {
    const proj = consoleState.projects.find((p) => p.id === targetProjectId);
    if (proj) {
      proj.updatedAt = Date.now();
      persistProjects();
    }
  }
}

export function openThread(threadId: string): void {
  const target = consoleState.threads.find((t) => t.id === threadId);
  if (!target) return;
  consoleState.view = "console";
  consoleState.area = target.area;
  consoleState.activeThreadId[target.area] = target.id;
  consoleState.modelMenuOpen = false;
  consoleState.view = "console";
}

export function activeWorkTeam(): ProfileItem[] {
  const current = activeProfile();
  if (!current) return [];
  return consoleState.profiles.work.filter((p) => p.discipline === current.discipline);
}

export async function initConsole(): Promise<void> {
  applyTheme(consoleState.theme);
  try {
    const [info, chatList, workList, engine] = await Promise.all([
      fetchAppInfo(),
      fetchProfiles("chat"),
      fetchProfiles("work"),
      fetchEngineStatus().catch(() => ({ connected: false, masked: null }) as EngineStatus),
    ]);
    consoleState.appInfo = info;
    applyEngineStatus(engine);
    consoleState.profiles.chat = chatList;
    consoleState.profiles.work = workList;

    if (!chatList.some((p) => p.id === consoleState.selectedModelId.chat) && chatList[0]) {
      consoleState.selectedModelId.chat = chatList[0].id;
    }
    if (!workList.some((p) => p.id === consoleState.selectedModelId.work) && workList[0]) {
      consoleState.selectedModelId.work = workList[0].id;
    }
    applyTeamSelection(teamSelectionState.work);
    persistSelection();
    consoleState.profilesError = "";
  } catch (err) {
    consoleState.profilesError = err instanceof Error ? err.message : "Failed to load profile list";
  } finally {
    consoleState.profilesLoaded = true;
  }
}

export function applyEngineStatus(status: EngineStatus): void {
  consoleState.engineConnected = status.connected;
  consoleState.engineMasked = status.masked;
}

export async function refreshEngineStatus(): Promise<void> {
  try {
    applyEngineStatus(await fetchEngineStatus());
  } catch {
    applyEngineStatus({ connected: false, masked: null });
  }
}

export async function connectEngine(key: string): Promise<void> {
  applyEngineStatus(await connectKey(key));
}

export async function disconnectEngine(): Promise<void> {
  applyEngineStatus(await disconnectKey());
}

function systemPromptFor(area: Area, modelId: string): string {
  let base: string;
  try {
    const record = loadAgentCatalog().find(
      (r) => r.displayName === modelId || r.id === modelId,
    );
    if (record?.systemPromptPreview?.trim()) base = record.systemPromptPreview;
    else if (record) {
      base = `You are ${record.displayName}, ${record.functionalResponsibility} on subq-savant-1.4 inside Savant-Harness.`;
    } else {
      base = `You are ${modelId}, a Savant-Harness ${area} profile on subq-savant-1.4.`;
    }
  } catch {
    base = `You are ${modelId}, a Savant-Harness ${area} profile on subq-savant-1.4.`;
  }
  return `${base}\n\n${TEAM_ENVIRONMENT}\n\n${DESKTOP_RUNTIME}`;
}

// The desktop chat has no tool loop. If the model still answers with a raw
// tool-call JSON object (e.g. {"tool": "hc", "args": {"command": "list"}}),
// ask it once more to answer in plain language instead of showing the JSON.
const TOOL_JSON_RETRY =
  "Your previous reply was a raw tool-call JSON. This desktop chat has no tools, so do not call or describe tools. Answer my previous message directly in plain natural language, in the same language.";
const TOOL_JSON_FALLBACK =
  "I can't check files or folders from this desktop chat, because it has no file or command tools. I can only answer from our conversation.";

export function isRawToolCallJson(text: string): boolean {
  let t = text.trim();
  const fence = t.match(/^```[a-zA-Z]*\s*([\s\S]*?)\s*```$/);
  if (fence) t = fence[1].trim();
  if (!t.startsWith("{") || !t.endsWith("}")) return false;
  try {
    const v = JSON.parse(t);
    if (!v || typeof v !== "object" || Array.isArray(v)) return false;
    const keys = Object.keys(v);
    if (typeof v.tool === "string" || typeof v.name === "string" && ("args" in v || "arguments" in v || "parameters" in v)) {
      return keys.every((k) => ["tool", "name", "args", "arguments", "parameters", "command", "id"].includes(k));
    }
    if (typeof v.function === "object" && v.function) return true;
    return false;
  } catch {
    return false;
  }
}

// --- Team run (Work + 6.4 orchestrator, live engine only) ------------------
// Ported from the CLI team flow: plan (600) -> up to 3 sub-agents in order
// (600 each) -> final synthesis (1200). Max 5 calls; a failed step is marked
// "failed" and the flow continues with the notes it has.

export const MAX_SUBAGENTS = 3;
export const PLAN_MAX_TOKENS = 600;
export const SUBAGENT_MAX_TOKENS = 600;
export const FINAL_MAX_TOKENS = 1200;

export const teamState = $state<{ running: boolean; steps: TeamStep[] }>({
  running: false,
  steps: [],
});

// --- Team selection (Work picker), persisted per area ----------------------
const STORAGE_TEAM = "savant-harness-team";

function readTeamSelection(): TeamSelection {
  const fallback = defaultSelection([]);
  try {
    const raw = localStorage.getItem(STORAGE_TEAM);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as { work?: TeamSelection };
    const w = parsed.work;
    if (!w || typeof w !== "object" || !Array.isArray(w.team?.slots)) return fallback;
    return {
      orchestrator: typeof w.orchestrator === "string" ? w.orchestrator : null,
      orchEffortApi: w.orchEffortApi ?? "high",
      team: w.team,
      singleModel: typeof w.singleModel === "string" ? w.singleModel : fallback.singleModel,
      singleEffortApi: w.singleEffortApi ?? "high",
    };
  } catch {
    return fallback;
  }
}

export const teamSelectionState = $state<{ work: TeamSelection }>({
  work: readTeamSelection(),
});

export function applyTeamSelection(next: TeamSelection): void {
  teamSelectionState.work = next;
  try {
    localStorage.setItem(STORAGE_TEAM, JSON.stringify({ work: next }));
  } catch {
    // Storage unavailable; selection stays in memory.
  }
  // Keep the classic selection in sync so the rest of the app (titles,
  // metrics) follows the effective model and orchestrator effort.
  const effective = next.orchestrator ?? next.singleModel;
  consoleState.selectedModelId.work = effective;
  const api = next.orchestrator ? next.orchEffortApi : next.singleEffortApi;
  consoleState.effortByArea.work =
    api === "low" ? "Light" : api === "max" ? "High" : "Medium";
}

const SUBTASK_HINTS: Record<string, string> = {
  "SUB-Q6.3-Vertex": "Synthesize system relationships, fit, conflicts, and uncertainties for",
  "SUB-Q6.3-Zenith": "Propose an applicable integration plan and limits for",
  "SUB-Q6.3-Savant": "Check first principles, alternative routes, and missing evidence for",
  "SUB-Q6.1-Savant": "Identify root causes, competing hypotheses, and evidence for",
  "SUB-Q6.1-Robust": "Challenge hidden assumptions and edge-case possibilities in",
  "SUB-Q6.1-Vertex": "Map technical structure, dependencies, and early failure points in",
  "SUB-Q6.2-Vertex": "Compare impacts, costs, and causal effects of options for",
  "SUB-Q6.2-Robust": "Probe post-decision uncertainties, sustainability, and failure risks for",
  "SUB-Q6.2-Zenith": "Form a justified solution decision from the evidence and risk review for",
};

function defaultSubtask(agentId: string, task: string): string {
  const hint = SUBTASK_HINTS[agentId] ?? "Analyze";
  return `${hint}: ${task.slice(0, 120)}`;
}

async function runTeamFlow(args: {
  thread: ConversationThread;
  modelId: string;
  effort: Effort;
  effortApi: ReasoningEffort;
  text: string;
  attachments?: AttachmentEntry[];
  history: { role: string; content: string }[];
  selection: TeamSelection;
}): Promise<void> {
  const { thread, modelId, effort, effortApi, text, attachments, history, selection } = args;
  const subs = activeSubs(selection.team);
  const team = subs.map((s) => s.id);
  const subEffortLabel = (id: string) =>
    effortFromApi(subs.find((s) => s.id === id)?.effortApi ?? "high").label;
  const orchEffortLabel = effortFromApi(selection.orchEffortApi).label;
  const toCatalogEffort = (label: string): Effort =>
    label === "Low" ? "Light" : label === "Max" ? "High" : "Medium";
  const steps: TeamStep[] = [];
  teamState.running = true;
  teamState.steps = steps;

  const begin = (agent: string, phase: TeamStep["phase"], effortLabel = "High"): TeamStep => {
    const step: TeamStep = {
      agent, phase, status: "working", effort: effortLabel, ms: 0, tokIn: 0, tokOut: 0, tokReason: 0, tokCache: 0,
    };
    steps.push(step);
    teamState.steps = [...steps];
    return step;
  };
  const finish = (step: TeamStep, reply: { usage: { prompt: number; completion: number; cached: number; reasoning: number }; ms: number }, note?: string) => {
    step.status = "done";
    step.ms = reply.ms;
    step.tokIn = reply.usage.prompt;
    step.tokOut = reply.usage.completion;
    step.tokCache = reply.usage.cached;
    step.tokReason = reply.usage.reasoning;
    if (note !== undefined) step.note = note;
    teamState.steps = [...steps];
  };
  const fail = (step: TeamStep, err: unknown, startedAt: number) => {
    step.status = "failed";
    step.ms = Math.round(performance.now() - startedAt);
    step.note = err instanceof Error ? err.message : String(err);
    teamState.steps = [...steps];
  };
  const call = (
    agentId: string,
    system: string,
    messages: { role: string; content: string }[],
    maxTokens: number,
    effortLabel: string,
  ) => sendChat("work", agentId, toCatalogEffort(effortLabel), system, messages, maxTokens);
  void effortApi;
  void effort;

  // 1) Orchestrator planning
  let planned: { agent: string; task: string }[] = [];
  {
    const step = begin(modelId, "planning", orchEffortLabel);
    const startedAt = performance.now();
    const system = `${systemPromptFor("work", modelId)}\n\nORCHESTRATOR PLANNING MODE: Divide the user's request into concise one-sentence subtasks for your sub-agent team in order (${team.join(" -> ")}). Respond with ONLY a JSON array of up to ${MAX_SUBAGENTS} objects: [{"agent":"SUB-Q6.x-Name","task":"one-sentence instruction"}]. No prose outside JSON.`;
    try {
      const reply = await call(modelId, system, [{ role: "user", content: text }], PLAN_MAX_TOKENS, orchEffortLabel);
      finish(step, reply);
      planned = parsePlan(reply.text, team);
    } catch (err) {
      fail(step, err, startedAt);
    }
    if (planned.length === 0) {
      planned = team.slice(0, MAX_SUBAGENTS).map((agent) => ({ agent, task: defaultSubtask(agent, text) }));
    }
  }

  // 2) Sub-agents, in order; failures are noted and the flow continues.
  const notes: string[] = [];
  let callsMade = 1;
  for (const item of planned.slice(0, MAX_SUBAGENTS)) {
    if (callsMade + 1 >= 5) break; // reserve one call for the final synthesis
    const step = begin(item.agent, "sub-agent", subEffortLabel(item.agent));
    const startedAt = performance.now();
    const system = `${systemPromptFor("work", item.agent)}\n\nSUB-AGENT HANDOFF CONTRACT: Keep your response concise (under 250 words) using these exact 7 headings:\nsource: ${item.agent}\ntarget: ${modelId}\nproblem: <1-2 lines>\nevidence: <facts/observations>\nalternatives: <options>\nuncertainties: <gaps/risks>\nrequested_action: <next step for orchestrator>`;
    const user = `User task:\n${text}\n\nAssigned subtask for ${item.agent}:\n${item.task}\n\nPrior sub-agent handoff notes:\n${notes.length ? notes.join("\n---\n") : "None yet."}`;
    callsMade++;
    try {
      const reply = await call(item.agent, system, [{ role: "user", content: user }], SUBAGENT_MAX_TOKENS, subEffortLabel(item.agent));
      finish(step, reply, reply.text.trim());
      notes.push(`[${item.agent}]\n${reply.text.trim()}`);
    } catch (err) {
      fail(step, err, startedAt);
      notes.push(`[${item.agent}] FAILED: ${step.note ?? "unknown error"}`);
    }
  }

  // 3) Final orchestrator synthesis
  const step = begin(modelId, "final", orchEffortLabel);
  const startedAt = performance.now();
  const system = `${systemPromptFor("work", modelId)}\n\nORCHESTRATOR FINAL SYNTHESIS: Combine the sub-agent handoff notes into a clear, actionable final answer to the user's request. If any sub-agent failed, acknowledge it transparently without fabricating missing evidence. End with a brief 'Evidence & Uncertainties' section.`;
  const notesText = notes.length ? notes.join("\n\n---\n\n") : "No sub-agent handoff notes were produced.";
  let finalText: string;
  try {
    const reply = await call(
      modelId,
      system,
      [...history, { role: "user", content: `User task:\n${text}\n\nSub-agent handoff notes:\n${notesText}` }],
      FINAL_MAX_TOKENS,
      orchEffortLabel,
    );
    finish(step, reply);
    finalText = isRawToolCallJson(reply.text) ? TOOL_JSON_FALLBACK : reply.text;
  } catch (err) {
    fail(step, err, startedAt);
    finalText = `Final orchestrator synthesis failed (${step.note ?? "unknown error"}). Available sub-agent handoff notes:\n\n${notesText}`;
  }

  const sum = (k: "tokIn" | "tokOut" | "tokReason" | "tokCache" | "ms") =>
    steps.reduce((n, s) => n + s[k], 0);
  thread.messages.push({
    id: messageSeq++,
    sender: "mock",
    area: "work",
    model: modelId,
    effort,
    effortApi,
    text:
      attachments && attachments.length > 0
        ? `${finalText}\n${attachments.length} attachment(s) received (not uploaded)`
        : finalText,
    teamRun: { steps: steps.map((s) => ({ ...s })) },
    at: Date.now(),
    ms: sum("ms"),
    tokIn: sum("tokIn"),
    tokOut: sum("tokOut"),
    tokReason: sum("tokReason"),
    tokCacheRead: sum("tokCache"),
    tokCacheWrite: 0,
  });
  teamState.running = false;
}

function parsePlan(raw: string, team: string[]): { agent: string; task: string }[] {
  const start = raw.indexOf("[");
  const end = raw.lastIndexOf("]");
  if (start < 0 || end <= start) return [];
  try {
    const parsed = JSON.parse(raw.slice(start, end + 1)) as unknown;
    if (!Array.isArray(parsed)) return [];
    const out: { agent: string; task: string }[] = [];
    for (const item of parsed) {
      if (out.length >= MAX_SUBAGENTS) break;
      const rec = item as { agent?: unknown; task?: unknown };
      if (typeof rec.agent !== "string" || typeof rec.task !== "string") continue;
      const canonical = team.find((t) => t.toLowerCase() === (rec.agent as string).trim().toLowerCase());
      const task = (rec.task as string).trim();
      if (canonical && task && !out.some((p) => p.agent === canonical)) {
        out.push({ agent: canonical, task });
      }
    }
    return out;
  } catch {
    return [];
  }
}

export async function submitMessage(attachments?: AttachmentEntry[]): Promise<void> {
  const area = consoleState.area;
  const text = consoleState.drafts[area].trim();
  if (!text && !(attachments && attachments.length > 0)) return;

  const thread = activeThread();
  const profile = activeProfile();
  const modelId = profile?.id ?? "not selected";
  const effort = consoleState.effortByArea[area];
  const effortApi = EFFORT_API_MAP[effort];

  if (thread.messages.length === 0) {
    const titleSource = text || attachments?.[0]?.name || "Attachment";
    thread.title = titleSource.length > 36 ? titleSource.slice(0, 36) + "…" : titleSource;
  }
  thread.updatedAt = Date.now();

  thread.messages.push({
    id: messageSeq++,
    sender: "user",
    area,
    model: modelId,
    effort,
    effortApi,
    text,
    ...(attachments && attachments.length > 0 ? { attachments } : {}),
    at: Date.now(),
  });
  consoleState.drafts[area] = "";

  const history = thread.messages.slice(0, -1).reduce((n, m) => n + estimateTokens(m.text), 0);

  if (consoleState.engineConnected) {
    consoleState.sending = true;
    const liveMessages = thread.messages
      .filter((m) => !m.error && m.text.trim().length > 0)
      .map((m) => ({
        role: m.sender === "user" ? "user" : "assistant",
        content: m.text,
      }));
    const selection = teamSelectionState.work;
    if (area === "work" && selection.orchestrator && activeSubs(selection.team).length > 0) {
      try {
        await runTeamFlow({
          thread,
          modelId,
          effort,
          effortApi,
          text,
          attachments,
          history: liveMessages.slice(0, -1),
          selection,
        });
      } finally {
        consoleState.sending = false;
        teamState.running = false;
      }
      consoleState.usageVersion++;
      thread.updatedAt = Date.now();
      return;
    }
    try {
      let live = await sendChat(area, modelId, effort, systemPromptFor(area, modelId), liveMessages);
      if (isRawToolCallJson(live.text)) {
        const retryMessages = [
          ...liveMessages,
          { role: "assistant", content: live.text },
          { role: "user", content: TOOL_JSON_RETRY },
        ];
        const first = live;
        const second = await sendChat(area, modelId, effort, systemPromptFor(area, modelId), retryMessages);
        live = {
          ...second,
          text: isRawToolCallJson(second.text) ? TOOL_JSON_FALLBACK : second.text,
          usage: {
            prompt: first.usage.prompt + second.usage.prompt,
            completion: first.usage.completion + second.usage.completion,
            cached: first.usage.cached + second.usage.cached,
            reasoning: first.usage.reasoning + second.usage.reasoning,
          },
          ms: first.ms + second.ms,
        };
      }
      const liveText =
        attachments && attachments.length > 0
          ? `${live.text}\n${attachments.length} attachment(s) received (not uploaded)`
          : live.text;
      thread.messages.push({
        id: messageSeq++,
        sender: "mock",
        area,
        model: modelId,
        effort,
        effortApi,
        text: liveText,
        at: Date.now(),
        ms: live.ms,
        tokIn: live.usage.prompt,
        tokOut: live.usage.completion,
        tokReason: live.usage.reasoning,
        tokCacheRead: live.usage.cached,
        tokCacheWrite: 0,
      });
    } catch (err) {
      // Keep the user's message; restore the draft so nothing is lost.
      if (consoleState.drafts[area] === "") consoleState.drafts[area] = text;
      const message = err instanceof Error ? err.message : String(err);
      thread.messages.push({
        id: messageSeq++,
        sender: "mock",
        error: true,
        area,
        model: modelId,
        effort,
        effortApi,
        text: `Something went wrong: ${message}`,
        at: Date.now(),
        ms: 0,
        tokIn: 0,
        tokOut: 0,
        tokReason: 0,
        tokCacheRead: 0,
        tokCacheWrite: 0,
      });
    } finally {
      consoleState.sending = false;
    }
    consoleState.usageVersion++;
    thread.updatedAt = Date.now();
    return;
  }

  const t0 = performance.now();
  const reply = await sendMockPrompt(area, modelId, effort, text);
  const ms = Math.round(performance.now() - t0);
  const replyText =
    attachments && attachments.length > 0
      ? `${reply.text}\n${attachments.length} attachment(s) received (not uploaded, engine not connected)`
      : reply.text;
  thread.messages.push({
    at: Date.now(),
    ms,
    tokIn: estimateTokens(text) + history,
    tokOut: estimateTokens(replyText),
    tokReason: 0,
    tokCacheRead: history,
    tokCacheWrite: estimateTokens(text),
    id: messageSeq++,
    sender: "mock",
    area,
    model: reply.model,
    effort: reply.effort,
    effortApi: EFFORT_API_MAP[reply.effort],
    text: replyText,
  });
  const last = thread.messages[thread.messages.length - 1];
  const prevAt = thread.messages.length >= 3 ? thread.messages[thread.messages.length - 3].at ?? 0 : 0;
  const gap = prevAt ? Math.min(Date.now() - prevAt, 5 * 60_000) : 60_000;
  const linkedProject = thread.projectId
    ? consoleState.projects.find((p) => p.id === thread.projectId) ?? null
    : activeProject();
  if (linkedProject) {
    linkedProject.updatedAt = Date.now();
    persistProjects();
  }
  appendUsage({
    at: Date.now(),
    model: last.model,
    effort: last.effort,
    area,
    project: linkedProject?.name ?? "No project",
    tokIn: last.tokIn ?? 0,
    tokOut: last.tokOut ?? 0,
    tokReason: last.tokReason ?? 0,
    tokCache: last.tokCacheRead ?? 0,
    ms: last.ms ?? 0,
    activeMs: gap,
  });
  consoleState.usageVersion++;
  thread.updatedAt = Date.now();
}


export function renameThread(threadId: string, title: string): void {
  const target = consoleState.threads.find((t) => t.id === threadId);
  const name = title.trim();
  if (!target || !name) return;
  target.title = name;
}

export function deleteThread(threadId: string): void {
  const target = consoleState.threads.find((t) => t.id === threadId);
  if (!target) return;
  const wasActive = consoleState.activeThreadId[target.area] === threadId;
  consoleState.threads = consoleState.threads.filter((t) => t.id !== threadId);
  if (wasActive) {
    const next = consoleState.threads.find((t) => t.area === target.area);
    if (next) consoleState.activeThreadId[target.area] = next.id;
    else {
      const prev = consoleState.area;
      consoleState.area = target.area;
      startNewChat();
      consoleState.area = prev;
    }
  }
}
