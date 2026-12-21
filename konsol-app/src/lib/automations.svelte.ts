// Automations: a prompt that is sent by itself at a set time. They run while the app is open.
import { consoleState, selectProfile, setArea, startNewChat, submitMessage, busyThreads, activeThread } from "./store.svelte";
type Area = "chat" | "work";

export interface Automation {
  id: string;
  name: string;
  prompt: string;
  area: "chat" | "work";
  model: string;
  mode: "daily" | "every";
  /** HH:MM, for daily. */
  time: string;
  /** Minutes between runs, for every. */
  minutes: number;
  enabled: boolean;
  lastRun: number;
  createdAt: number;
}

const KEY = "savant-harness-automations";
function load(): Automation[] {
  try {
    const list = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(list) ? (list as Automation[]) : [];
  } catch {
    return [];
  }
}
export const automations = $state({ list: load(), note: "" });
export const saveAutomations = () => {
  try { localStorage.setItem(KEY, JSON.stringify(automations.list)); } catch { automations.note = "Could not save."; }
};

export function addAutomation(a: Omit<Automation, "id" | "lastRun" | "createdAt" | "enabled">): void {
  const now = Date.now();
  automations.list = [{ ...a, id: `auto-${now}`, enabled: true, lastRun: 0, createdAt: now }, ...automations.list];
  saveAutomations();
}
export function removeAutomation(id: string): void {
  automations.list = automations.list.filter((a) => a.id !== id);
  saveAutomations();
}

export const scheduleText = (a: Automation) => (a.mode === "daily" ? `Every day at ${a.time}` : `Every ${a.minutes} min`);

/** Open a new conversation with the model and send the prompt. */
export async function runAutomation(a: Automation): Promise<void> {
  a.lastRun = Date.now();
  saveAutomations();
  setArea(a.area as Area);
  selectProfile(a.model);
  startNewChat();
  const thread = activeThread();
  if (busyThreads[thread.id]) return;
  consoleState.drafts[a.area as Area] = a.prompt;
  await submitMessage();
}

function due(a: Automation, now: Date): boolean {
  if (!a.enabled) return false;
  if (a.mode === "every") return now.getTime() >= (a.lastRun || a.createdAt) + Math.max(1, a.minutes) * 60_000;
  const [h, m] = a.time.split(":").map(Number);
  const slot = new Date(now);
  slot.setHours(h || 0, m || 0, 0, 0);
  return now.getTime() >= slot.getTime() && a.lastRun < slot.getTime() && a.createdAt <= slot.getTime();
}

let started = false;
/** Check every half minute; at most one automation starts per check. */
export function startScheduler(): void {
  if (started) return;
  started = true;
  setInterval(() => {
    const next = automations.list.find((a) => due(a, new Date()));
    if (next) void runAutomation(next);
  }, 30_000);
}
