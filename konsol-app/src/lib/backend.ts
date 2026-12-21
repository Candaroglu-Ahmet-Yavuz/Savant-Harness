import { Channel, invoke } from "@tauri-apps/api/core";
import {
  DISCIPLINE_TITLES,
  ENGINE_ID,
} from "./catalog";
import type {
  AppInfoView as AppInfo,
  Area,
  Discipline as DisciplineVersion,
  Effort,
  MockReply,
  ProfileItemView as ProfileItem,
} from "../../shared/contract";

type RawRecord = Record<string, unknown>;

export function hasTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function asString(v: unknown, fallback = ""): string {
  return typeof v === "string" ? v : fallback;
}

function asDiscipline(raw: RawRecord): DisciplineVersion {
  const candidate = asString(raw.discipline ?? raw.group ?? raw.version, "");
  if (candidate.startsWith("6.4")) return "6.4";
  if (candidate.startsWith("6.3")) return "6.3";
  if (candidate.startsWith("6.2")) return "6.2";
  if (candidate.startsWith("6.1")) return "6.1";
  const id = asString(raw.id ?? raw.name, "");
  if (id.includes("6.4")) return "6.4";
  if (id.includes("6.3")) return "6.3";
  if (id.includes("6.2")) return "6.2";
  return "6.1";
}

function normalizeProfile(raw: RawRecord, area: Area): ProfileItem {
  const discipline = asDiscipline(raw);
  const id = asString(raw.id ?? raw.name ?? raw.model, "unknown");
  const budget = asString(
    raw.budget ?? raw.context ?? raw.contextBudget ?? raw.context_budget,
    discipline === "6.4" ? "4M" : discipline === "6.3" ? "3M" : discipline === "6.2" ? "2M" : "1M",
  );
  const groupTitle = asString(raw.groupTitle ?? raw.group_title ?? raw.groupLabel, DISCIPLINE_TITLES[discipline]);
  const subtitle = asString(
    raw.subtitle ?? raw.role ?? raw.systemRole ?? raw.system_role ?? raw.characterLabel ?? raw.character,
    "",
  );
  const isAdmiral = Boolean(raw.isAdmiral ?? raw.is_admiral ?? raw.admiral ?? raw.isFlagship ?? raw.flagship);

  return {
    id,
    area,
    discipline,
    groupTitle,
    budget,
    subtitle,
    isAdmiral,
  };
}

/** Save a text file into a folder the user chose (the web view cannot download blob links). Returns the path. */
export async function saveDownload(dir: string, name: string, content: string): Promise<string> {
  return await invoke<string>("save_download", { dir, name, content });
}

/** The user's answer to "may this program run?". */
export async function answerPermission(id: number, allow: boolean, note: string): Promise<boolean> {
  try {
    return await invoke<boolean>("answer_permission", { id, allow, note });
  } catch {
    return false;
  }
}

/** Embedded page in the side panel: show it in this rectangle, hide it, remove it, or go back/forward/reload. */
export async function browserShow(url: string, x: number, y: number, w: number, h: number): Promise<void> {
  await invoke("browser_show", { url, x, y, w, h });
}
export async function browserHide(): Promise<void> {
  await invoke("browser_hide");
}
export async function browserClose(): Promise<void> {
  await invoke("browser_close");
}
export async function browserNav(action: "back" | "forward" | "reload"): Promise<void> {
  await invoke("browser_nav", { action });
}

export interface ProjectFile {
  name: string;
  size: number;
}
/** The folder where a project's uploaded files live. */
export const projectFilesDir = (projectId: string) => invoke<string>("project_files_dir", { projectId });
export const projectFilesList = (projectId: string) => invoke<ProjectFile[]>("project_files_list", { projectId });
export const projectFileDelete = (projectId: string, name: string) => invoke<void>("project_file_delete", { projectId, name });
/** Copy a file the user picked into the project (read in the window, sent as base64). */
export async function projectFileAdd(projectId: string, file: File): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return await invoke<string>("project_file_add", { projectId, name: file.name, data: btoa(binary) });
}

export interface ViewResult {
  kind: "file" | "dir" | "image";
  path: string;
  text: string;
}

/** Open a file's text or a folder's list for the side panel. */
export async function viewPath(path: string): Promise<ViewResult> {
  return await invoke<ViewResult>("view_path", { path });
}

/** Open a web address in the system browser. */
export async function openUrl(url: string): Promise<void> {
  await invoke("open_url", { url });
}

export async function readHistoryFile(): Promise<string> {
  try {
    return await invoke<string>("read_history");
  } catch {
    return "";
  }
}

export async function fetchAppInfo(): Promise<AppInfo> {
  if (!hasTauriRuntime()) {
    return {
      name: "Savant-Harness",
      version: "0.1.0",
      engine: ENGINE_ID,
      status: "not connected",
    };
  }
  const raw = (await invoke<RawRecord>("app_info")) ?? {};
  return {
    name: asString(raw.name, "Savant-Harness"),
    version: asString(raw.version, "0.1.0"),
    engine: asString(raw.engine ?? raw.model ?? raw.engineId, ENGINE_ID),
    status: asString(raw.status, "not connected"),
  };
}

export async function fetchProfiles(area: Area): Promise<ProfileItem[]> {
  if (!hasTauriRuntime()) return [];
  const raw = await invoke<unknown>("list_profiles", { area });
  const list = Array.isArray(raw)
    ? raw
    : raw && typeof raw === "object" && Array.isArray((raw as RawRecord).profiles)
      ? ((raw as RawRecord).profiles as unknown[])
      : [];
  return list
    .filter((item): item is RawRecord => Boolean(item) && typeof item === "object")
    .map((item) => normalizeProfile(item, area));
}

export async function sendMockPrompt(
  area: Area,
  model: string,
  effort: Effort,
  text: string,
): Promise<MockReply> {
  const fallbackText = `Engine not connected (mock). Selection: ${model} · Effort: ${effort}`;
  if (!hasTauriRuntime()) {
    return { area, model, effort, text: fallbackText };
  }
  const raw = await invoke<unknown>("send_mock", { area, model, effort, text });
  if (typeof raw === "string") {
    return { area, model, effort, text: raw };
  }
  const rec = (raw && typeof raw === "object" ? raw : {}) as RawRecord;
  return {
    area,
    model: asString(rec.model, model),
    effort: (asString(rec.effort, effort) as Effort) || effort,
    text: asString(rec.text ?? rec.reply ?? rec.message, fallbackText),
  };
}

// --- Live engine (key in the OS keyring; engine.rs in src-tauri) -----------

export interface EngineStatus {
  connected: boolean;
  masked: string | null;
}

export interface ChatUsage {
  prompt: number;
  completion: number;
  cached: number;
  reasoning: number;
}

export interface ChatReply {
  text: string;
  usage: ChatUsage;
  ms: number;
  /** What was read from the opened folder. */
  files?: string[];
  /** Python programs run for this reply, with their output. */
  runs: string[];
}

export async function fetchPythonAvailable(): Promise<boolean> {
  if (!hasTauriRuntime()) return true;
  try {
    return Boolean(await invoke<boolean>("python_available"));
  } catch {
    return false;
  }
}

export async function fetchEngineStatus(): Promise<EngineStatus> {
  if (!hasTauriRuntime()) return { connected: false, masked: null };
  const raw = (await invoke<RawRecord>("engine_status")) ?? {};
  return {
    connected: Boolean(raw.connected),
    masked: typeof raw.masked === "string" ? raw.masked : null,
  };
}

export async function connectKey(key: string): Promise<EngineStatus> {
  const raw = (await invoke<RawRecord>("connect_key", { key })) ?? {};
  return {
    connected: Boolean(raw.connected),
    masked: typeof raw.masked === "string" ? raw.masked : null,
  };
}

export async function disconnectKey(): Promise<EngineStatus> {
  const raw = (await invoke<RawRecord>("disconnect_key")) ?? {};
  return {
    connected: Boolean(raw.connected),
    masked: typeof raw.masked === "string" ? raw.masked : null,
  };
}

export async function sendChat(
  area: Area,
  model: string,
  effort: Effort,
  system: string,
  messages: { role: string; content: string }[],
  maxTokens = 0,
  // Given: the answer arrives piece by piece.
  onDelta?: (piece: string) => void,
  // Work only: the opened folder the model may read.
  folder: string | null = null,
  // Work only: let the model run Python in the sandbox.
  python = false,
): Promise<ChatReply> {
  const request = { area, model, effort, system, messages, maxTokens, folder, python };
  let channel: Channel<string> | undefined;
  if (onDelta) {
    channel = new Channel<string>();
    channel.onmessage = onDelta;
  }
  const raw = (await invoke<RawRecord>(
    channel ? "send_chat_stream" : "send_chat",
    channel ? { ...request, onDelta: channel } : request,
  )) as RawRecord;
  const usage = (raw.usage ?? {}) as RawRecord;
  const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
  return {
    text: asString(raw.text),
    usage: {
      prompt: num(usage.prompt),
      completion: num(usage.completion),
      cached: num(usage.cached),
      reasoning: num(usage.reasoning),
    },
    ms: num(raw.ms),
    files: Array.isArray(raw.files) ? raw.files.map(String) : [],
    runs: Array.isArray(raw.runs) ? raw.runs.map(String) : [],
  };
}

/** A coding task answered through the run-and-check loop (Work only). */
export async function verifyTask(model: string, effort: Effort, system: string, task: string): Promise<ChatReply> {
  const raw = (await invoke<RawRecord>("verify_task", { model, effort, system, task })) as RawRecord;
  const usage = (raw.usage ?? {}) as RawRecord;
  const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
  return {
    text: asString(raw.text),
    usage: { prompt: num(usage.prompt), completion: num(usage.completion), cached: num(usage.cached), reasoning: num(usage.reasoning) },
    ms: num(raw.ms),
    files: [],
    runs: [],
  };
}

export interface Method {
  name: string;
  title: string;
  custom: boolean;
  text: string;
}

export async function listMethods(): Promise<Method[]> {
  return (await invoke<Method[]>("list_methods")) ?? [];
}

export async function saveMethod(name: string, text: string): Promise<void> {
  await invoke("save_method", { name, text });
}

export async function resetMethod(name: string): Promise<void> {
  await invoke("reset_method", { name });
}

/** Full path of a folder the user typed, or an error saying why it is refused. */
export async function openFolder(path: string): Promise<string> {
  return invoke<string>("open_folder", { path });
}

/** Raw Decisions API reply for a Zenith's Snap questions. */
export async function snapDecide(model: string, payload: string): Promise<string> {
  return invoke<string>("snap_decide", { model, payload });
}
