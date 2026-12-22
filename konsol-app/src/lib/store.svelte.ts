import {
  openFolder, projectFilesDir, projectFilesList,
  connectKey,
  disconnectKey,
  fetchAppInfo,
  fetchEngineStatus,
  fetchProfiles,
  fetchPythonAvailable,
  sendChat, verifyTask,
  sendMockPrompt,
  snapDecide,
  type EngineStatus,
} from "./backend";
import { loadAgentCatalog } from "./agents-data";
import { TEAM_ENVIRONMENT, desktopRuntime, switchNote } from "./team-env";
import WORK_DISCIPLINE from "../../shared/work-discipline.md?raw";
import { describeInline, stripInline } from "./inline";
import { notesForModel } from "./notes.svelte";
import { SNAP_FOR, answerWithSnap, snapGuide } from "./snap";
import {
  EFFORT_API_MAP,
  ENGINE_ID,
  effortForModel,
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

export interface MessageEntry {
  id: number;
  sender: "user" | "mock";
  /** Engine error card; excluded from live history. */
  error?: boolean;
  attachments?: AttachmentEntry[];
  area: Area;
  model: string;
  effort: Effort;
  effortApi: ReasoningEffort;
  text: string;
  /** The reply is still arriving. */
  streaming?: boolean;
  /** What was read from the opened folder for this reply. */
  files?: string[];
  /** Python run for this reply, with its output. */
  runs?: string[];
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
/** Add old conversations (from the local history file) to RECENTS, once. */
export function addHistoryThreads(raw: string): number {
  if (!raw) return 0;
  let list: { area?: string; title?: string; createdAt?: number; updatedAt?: number; messages?: { sender?: string; text?: string; at?: number }[] }[];
  try {
    list = JSON.parse(raw).threads;
  } catch {
    return 0;
  }
  if (!Array.isArray(list)) return 0;
  let added = 0;
  const pinnedIds = readPinned();
  list.forEach((t, i) => {
    const id = `old-${i}`;
    if (consoleState.threads.some((x) => x.id === id) || !Array.isArray(t.messages)) return;
    const area: Area = t.area === "chat" ? "chat" : "work";
    const messages: MessageEntry[] = t.messages.map((m, n) => ({
      id: -(i * 10000 + n + 1),
      sender: m.sender === "user" ? "user" : "mock",
      area,
      model: "subq-savant-1.4",
      effort: "High",
      effortApi: "max",
      text: String(m.text ?? ""),
      at: m.at || undefined,
    }));
    consoleState.threads.push({
      id, area, title: String(t.title ?? "Old conversation"),
      createdAt: t.createdAt ?? 0, updatedAt: t.updatedAt ?? 0, messages,
      ...(pinnedIds.includes(id) ? { pinned: true } : {}),
    });
    added++;
  });
  return added;
}

/** Merge usage records from a JSON file (for example measured elsewhere). Returns how many were added; duplicates are skipped. */
export function importUsage(list: unknown): number {
  if (!Array.isArray(list)) return 0;
  const num = (v: unknown) => (typeof v === "number" && isFinite(v) && v >= 0 ? v : 0);
  const have = readUsage();
  const key = (r: UsageRecord) => `${r.at}|${r.model}|${r.tokIn}|${r.tokOut}`;
  const seen = new Set(have.map(key));
  let added = 0;
  for (const x of list as Record<string, unknown>[]) {
    if (!x || typeof x.model !== "string" || !num(x.at)) continue;
    const rec: UsageRecord = {
      at: num(x.at), model: x.model, effort: typeof x.effort === "string" ? x.effort : undefined,
      area: x.area === "chat" ? "chat" : "work", project: typeof x.project === "string" ? x.project : "imported",
      tokIn: num(x.tokIn), tokOut: num(x.tokOut), tokReason: num(x.tokReason), tokCache: num(x.tokCache),
      ms: num(x.ms), activeMs: num(x.activeMs),
    };
    if (seen.has(key(rec))) continue;
    seen.add(key(rec)); have.push(rec); added++;
  }
  try {
    have.sort((a, b) => a.at - b.at);
    localStorage.setItem(STORAGE_USAGE, JSON.stringify(have.slice(-20000)));
  } catch {
    return 0;
  }
  return added;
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
  // `tokIn` includes what came from the cache, which has its own lower price.
  return (
    (Math.max(0, tokIn - tokCacheRead) / 1_000_000) * (p.input ?? 0) +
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
  projectFolder?: string | null;
  folderOverride?: string | null;
  createdAt: number;
  updatedAt: number;
  messages: MessageEntry[];
  /** Created for a split pane; kept out of RECENTS until it has a message. */
  paneOnly?: boolean;
  /** Pinned conversations stay at the top of RECENTS. */
  pinned?: boolean;
  /** Notes the user ticked for this conversation; the model gets them. */
  noteIds?: string[];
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
    title: area === "work" ? "New Work" : "New Chat",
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
  // Kept for this run only: the folder Work agents may read.
  workFolder: null as string | null,
  /** Work: the model may run Python in the sandbox. Off until switched on. */
  workPython: false,
  /** True only on Linux, where bubblewrap and seccomp isolate Python. */
  pythonAvailable: true,
  // Work: answer through the run-and-check loop.
  workCheck: false,
  sidebarWidth: Number(localStorage.getItem("savant-harness-sbw")) || 220,
  traceWidth: Number(localStorage.getItem("savant-harness-tbw")) || 220,
  traceOpen: false,
  settingsOpen: false,
  engineConnected: false,
  engineMasked: null as string | null,
  sending: false,
  dashboardOpen: false,
  view: "console" as "console" | "dashboard" | "calendar" | "projects" | "automations" | "subagents" | "notebook",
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
  /** Pictures and files waiting in the single Chat box. */
  draftFiles: { chat: [] as AttachmentEntry[], work: [] as AttachmentEntry[] },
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
  if (consoleState.area === "chat") {
    consoleState.effortByArea.chat = effortForModel(profileId) ?? consoleState.effortByArea.chat;
  }
  consoleState.modelMenuOpen = false;
  consoleState.modelSearchQuery = "";
  persistSelection();
}

export function setEffort(effort: Effort): void {
  // Chat holds routers only; each one has its own fixed effort.
  if (consoleState.area === "chat") return;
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
  const routed = consoleState.area === "chat" ? effortForModel(activeProfile()?.id ?? "") : null;
  return routed ?? consoleState.effortByArea[consoleState.area];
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

/** Adds an empty Chat thread for a split pane without changing the active one. */
export function createPaneThread(): string {
  const fresh = createThread("chat", consoleState.activeProjectId);
  fresh.paneOnly = true;
  consoleState.threads.push(fresh);
  return fresh.id;
}

/** Resolve the current project folder without exposing it to unrelated chats. */
export async function openProjectFolder(thread: ConversationThread): Promise<string | null> {
  const id = thread.projectId;
  const project = consoleState.projects.find((p) => p.id === id);
  if (!project) return null;
  const path = project.folder.trim() || ((await projectFilesList(project.id)).length ? await projectFilesDir(project.id) : "");
  const folder = path ? await openFolder(path) : null;
  if (thread.projectId === id) thread.projectFolder = folder;
  return folder;
}

function refreshProjectFolder(thread: ConversationThread): void {
  if (thread.projectId) void openProjectFolder(thread).catch(() => { /* The next send reports the error. */ });
}

export function currentFolder(thread: ConversationThread): string | null {
  return thread.projectId ? (thread.folderOverride !== undefined ? thread.folderOverride : thread.projectFolder ?? null) : consoleState.workFolder;
}

export function setChatFolder(thread: ConversationThread, folder: string | null): void {
  if (thread.projectId) thread.folderOverride = folder;
  else consoleState.workFolder = folder;
}

export function startNewChat(projectId?: string | null): void {
  consoleState.view = "console";
  const area = consoleState.area;
  // A new chat starts clean: it is in a project only when one is passed (from a project's own page).
  const targetProjectId = projectId !== undefined ? projectId : null;
  if (projectId !== undefined) {
    consoleState.activeProjectId = projectId;
  }
  const fresh = createThread(area, targetProjectId);
  consoleState.threads.unshift(fresh);
  consoleState.activeThreadId[area] = fresh.id;
  refreshProjectFolder(consoleState.threads[0]);
  consoleState.drafts[area] = "";
  consoleState.draftFiles[area] = [];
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
  refreshProjectFolder(target);
  consoleState.modelMenuOpen = false;
  consoleState.view = "console";
}

export async function initConsole(): Promise<void> {
  applyTheme(consoleState.theme);
  try {
    const [info, chatList, workList, engine, pyAvailable] = await Promise.all([
      fetchAppInfo(),
      fetchProfiles("chat"),
      fetchProfiles("work"),
      fetchEngineStatus().catch(() => ({ connected: false, masked: null }) as EngineStatus),
      fetchPythonAvailable().catch(() => false),
    ]);
    consoleState.appInfo = info;
    consoleState.pythonAvailable = pyAvailable;
    if (!pyAvailable) {
      consoleState.workPython = false;
      consoleState.workCheck = false;
    }
    applyEngineStatus(engine);
    consoleState.profiles.chat = chatList;
    consoleState.profiles.work = workList;

    if (!chatList.some((p) => p.id === consoleState.selectedModelId.chat) && chatList[0]) {
      consoleState.selectedModelId.chat = chatList[0].id;
    }
    if (!workList.some((p) => p.id === consoleState.selectedModelId.work) && workList[0]) {
      consoleState.selectedModelId.work = workList[0].id;
    }
    consoleState.effortByArea.chat =
      effortForModel(consoleState.selectedModelId.chat) ?? consoleState.effortByArea.chat;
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

function systemPromptFor(area: Area, modelId: string, folder: string | null): string {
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
  const python = area === "work" && consoleState.pythonAvailable && consoleState.workPython;
  return `${base}\n\n${WORK_DISCIPLINE}\n${TEAM_ENVIRONMENT}\n\n${desktopRuntime(area, folder, python)}`;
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

/** Threads with a request in flight; split panes answer independently. */
export const busyThreads = $state<Record<string, boolean>>({});

/** A split Chat pane: its own thread, model, effort and message text. */
export interface PaneTarget {
  threadId: string;
  modelId: string;
  effort: Effort;
  text: string;
}

export async function submitMessage(
  attachments?: AttachmentEntry[],
  pane?: PaneTarget,
): Promise<void> {
  const area = pane ? "chat" : consoleState.area;
  const text = (pane ? pane.text : consoleState.drafts[area]).trim();
  if (!text && !(attachments && attachments.length > 0)) return;

  const thread = pane
    ? consoleState.threads.find((t) => t.id === pane.threadId)
    : activeThread();
  if (!thread || busyThreads[thread.id]) return;
  const modelId = pane?.modelId ?? activeProfile()?.id ?? "not selected";
  const effort = (area === "chat" ? effortForModel(pane?.modelId ?? consoleState.selectedModelId.chat ?? "") : null) ?? pane?.effort ?? consoleState.effortByArea[area];

  busyThreads[thread.id] = true;
  try {
    await deliver({ area, thread, modelId, effort, text, attachments, fromPane: Boolean(pane) });
  } finally {
    busyThreads[thread.id] = false;
  }
}

/** Put this conversation in a project (or take it out). */
export function setThreadProject(threadId: string, projectId: string | undefined): void {
  const target = consoleState.threads.find((t) => t.id === threadId);
  if (target) {
    target.projectId = projectId;
    target.projectFolder = null;
    target.folderOverride = undefined;
  }
}

/** Tick or untick a note for this conversation. */
export function toggleThreadNote(threadId: string, noteId: string): void {
  const target = consoleState.threads.find((t) => t.id === threadId);
  if (!target) return;
  const now = target.noteIds ?? [];
  target.noteIds = now.includes(noteId) ? now.filter((id) => id !== noteId) : [...now, noteId];
}

/** Ask the last question again: the last reply is dropped and its question is sent once more. */
export async function regenerateLast(threadId: string): Promise<void> {
  const thread = consoleState.threads.find((t) => t.id === threadId);
  if (!thread || busyThreads[thread.id] || thread.id.startsWith("old-")) return;
  const msgs = thread.messages;
  let reply = msgs.length - 1;
  while (reply >= 0 && msgs[reply].sender === "user") reply--;
  if (reply < 0) return;
  let ask = reply - 1;
  while (ask >= 0 && msgs[ask].sender !== "user") ask--;
  if (ask < 0) return;
  const { text, attachments } = msgs[ask];
  const { area, model, effort } = msgs[reply];
  msgs.splice(ask);
  busyThreads[thread.id] = true;
  try {
    await deliver({ area, thread, modelId: model, effort, text, attachments, fromPane: Boolean(thread.paneOnly) });
  } finally {
    busyThreads[thread.id] = false;
  }
}

/** Put the last question back in the message box to edit it; that question and its reply are removed. */
export function editLastUser(threadId: string): void {
  const thread = consoleState.threads.find((t) => t.id === threadId);
  if (!thread || busyThreads[thread.id] || thread.id.startsWith("old-")) return;
  let i = thread.messages.length - 1;
  while (i >= 0 && thread.messages[i].sender !== "user") i--;
  if (i < 0) return;
  consoleState.drafts[thread.area] = thread.messages[i].text;
  thread.messages.splice(i);
}

/** One Dashboard / Calendar / Projects record for the reply just added to `thread`. */
function recordUsage(thread: ConversationThread, area: Area, last: MessageEntry): void {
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
}

async function deliver(input: {
  area: Area;
  thread: ConversationThread;
  modelId: string;
  effort: Effort;
  text: string;
  attachments?: AttachmentEntry[];
  fromPane: boolean;
}): Promise<void> {
  const { area, thread, modelId, effort, text, attachments, fromPane } = input;
  const effortApi = EFFORT_API_MAP[effort];

  if (thread.messages.length === 0) {
    const titleSource = stripInline(text).trim() || attachments?.[0]?.name || "Attachment";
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
  if (!fromPane) consoleState.drafts[area] = "";

  const history = thread.messages.slice(0, -1).reduce((n, m) => n + estimateTokens(m.text), 0);

  if (consoleState.engineConnected) {
    if (!fromPane) consoleState.sending = true;
    const liveMessages = thread.messages
      .filter((m) => !m.error && (m.text.trim().length > 0 || (m.attachments?.length ?? 0) > 0))
      .map((m) => ({
        role: m.sender === "user" ? "user" : "assistant",
        // A message with files only still counts as a turn.
        content: stripInline(m.text).trim()
          ? describeInline(m.text, m.attachments)
          : `[Attached: ${m.attachments?.map((a) => a.name).join(", ")}. You cannot see the contents.]`,
      }));
    // Another agent answered earlier in this conversation: say who answers now.
    const others = thread.messages
      .filter((m) => m.sender !== "user" && !m.error && m.model !== modelId)
      .map((m) => m.model);
    const note = switchNote(modelId, [...new Set(others)]);
    if (note) liveMessages.splice(-1, 0, { role: "system", content: note });
    // The reply appears as it is written; anything that opens like JSON or a
    // code block is held back until it is whole (a tool or Snap request).
    let writing: MessageEntry | null = null;
    const show = (prefix: string) => {
      let buffer = "";
      return (piece: string) => {
        buffer += piece;
        if (!writing) {
          if (!buffer.trim() || /^\s*(\{|`)/.test(buffer)) return;
          thread.messages.push({
            id: messageSeq++, sender: "mock", area, model: modelId, effort, effortApi,
            text: "", streaming: true, at: Date.now(),
          });
          writing = thread.messages[thread.messages.length - 1];
        }
        writing.text = prefix + buffer;
      };
    };
    let folder = currentFolder(thread);
    const reads: string[] = [];
    const runs: string[] = [];
    const python = area === "work" && consoleState.pythonAvailable && consoleState.workPython;
    const ask = async (system: string, messages: { role: string; content: string }[], onDelta?: (piece: string) => void) => {
      // Python needs the tool loop, which only the streaming call has.
      const reply = await sendChat(area, modelId, effort, system, messages, 0, onDelta ?? (python ? () => {} : undefined), folder, python);
      reads.push(...(reply.files ?? []));
      runs.push(...(reply.runs ?? []));
      return reply;
    };
    try {
      if (thread.projectId && thread.folderOverride === undefined) folder = await openProjectFolder(thread);
      // A Work Zenith may consult its Snap decision model.
      const snap = area === "work" ? SNAP_FOR[modelId] : undefined;
      const projectNotes = notesForModel(thread.projectId, modelId, thread.noteIds);
      const base = projectNotes ? `${systemPromptFor(area, modelId, folder)}\n\n${projectNotes}` : systemPromptFor(area, modelId, folder);
      const system = snap ? `${base}\n\n${snapGuide(snap)}` : base;
      const check = area === "work" && consoleState.pythonAvailable && consoleState.workCheck;
      let live = check
        ? await verifyTask(modelId, effort, system, liveMessages[liveMessages.length - 1].content)
        : await ask(system, liveMessages, show(""));
      if (snap && !check) {
        live = await answerWithSnap({
          snap,
          first: live,
          history: liveMessages,
          ask: (messages, prefix) => ask(system, messages, show(prefix)),
          decide: (payload) => snapDecide(snap, payload),
        });
      }
      // With an open folder the model has real tools, so there is nothing to talk it out of.
      if (!folder && !python && isRawToolCallJson(live.text)) {
        const retryMessages = [
          ...liveMessages,
          { role: "assistant", content: live.text },
          { role: "user", content: TOOL_JSON_RETRY },
        ];
        const first = live;
        const second = await ask(systemPromptFor(area, modelId, folder), retryMessages);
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
      const done = {
        id: writing ? (writing as MessageEntry).id : messageSeq++,
        sender: "mock" as const,
        area,
        model: modelId,
        effort,
        effortApi,
        text: liveText,
        at: Date.now(),
        ms: live.ms,
        tokIn: live.usage.prompt,
        // The engine's completion count already holds the reasoning.
        tokOut: Math.max(0, live.usage.completion - live.usage.reasoning),
        tokReason: live.usage.reasoning,
        tokCacheRead: live.usage.cached,
        tokCacheWrite: 0,
        ...(reads.length > 0 ? { files: reads } : {}),
        ...(runs.length > 0 ? { runs } : {}),
      };
      if (writing) Object.assign(writing, done, { streaming: false });
      else thread.messages.push(done);
      recordUsage(thread, area, writing ?? done);
    } catch (err) {
      // Keep the user's message; restore the draft so nothing is lost.
      if (!fromPane && consoleState.drafts[area] === "") consoleState.drafts[area] = text;
      const message = err instanceof Error ? err.message : String(err);
      // A half-written reply is replaced by the error.
      if (writing) thread.messages.pop();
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
      if (!fromPane) consoleState.sending = false;
    }
    consoleState.usageVersion++;
    thread.updatedAt = Date.now();
    return;
  }

  const t0 = performance.now();
  const reply = await sendMockPrompt(area, modelId, effort, describeInline(text, attachments));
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
  recordUsage(thread, area, thread.messages[thread.messages.length - 1]);
  consoleState.usageVersion++;
  thread.updatedAt = Date.now();
}


const STORAGE_PINNED = "savant-harness-pinned";
function readPinned(): string[] {
  try {
    const list = JSON.parse(localStorage.getItem(STORAGE_PINNED) ?? "[]");
    return Array.isArray(list) ? list.filter((x): x is string => typeof x === "string") : [];
  } catch {
    return [];
  }
}

/** Pin or unpin a conversation in RECENTS; the choice is remembered on this computer. */
export function togglePinThread(threadId: string): void {
  const target = consoleState.threads.find((t) => t.id === threadId);
  if (!target) return;
  target.pinned = !target.pinned;
  const rest = readPinned().filter((id) => id !== threadId);
  try {
    localStorage.setItem(STORAGE_PINNED, JSON.stringify(target.pinned ? [...rest, threadId] : rest));
  } catch {
    // Storage unavailable: the pin lasts until the app closes.
  }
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
    const next = consoleState.threads.find(
      (t) => t.area === target.area && (!t.paneOnly || t.messages.length > 0),
    );
    if (next) consoleState.activeThreadId[target.area] = next.id;
    else {
      const prev = consoleState.area;
      consoleState.area = target.area;
      startNewChat();
      consoleState.area = prev;
    }
  }
}
