export type Area = "chat" | "work";
export type Theme = "light" | "night";
export type DisciplineVersion = "6.4" | "6.3" | "6.2" | "6.1";
export type Effort = "Light" | "Medium" | "High";
export type ReasoningEffort = "low" | "high" | "max";

export interface AppInfo {
  name: string;
  version: string;
  engine: string;
  status: string;
}

export interface ProfileItem {
  id: string;
  area: Area;
  discipline: DisciplineVersion;
  groupTitle: string;
  budget: string;
  subtitle: string;
  isAdmiral: boolean;
}

export interface MockReply {
  area: Area;
  model: string;
  effort: Effort;
  text: string;
}

export interface HarnessLayerMeta {
  id: string;
  name: string;
  responsibility: string;
}

export const ENGINE_ID = "subq-savant-1.4" as const;
export const REAL_CONTEXT_WINDOW = "4M" as const;
export const OUTPUT_CAP = "128K" as const;

export const EFFORTS: readonly Effort[] = ["Light", "Medium", "High"];

export const EFFORT_API_MAP: Readonly<Record<Effort, ReasoningEffort>> = {
  Light: "low",
  Medium: "high",
  High: "max",
};

/** Display label for an internal Effort value (UI shows Low / High / Max only). */
export function effortLabel(e: Effort): "Low" | "High" | "Max" {
  return e === "Light" ? "Low" : e === "High" ? "Max" : "High";
}

export const DISCIPLINE_ORDER: readonly DisciplineVersion[] = ["6.4", "6.3", "6.2", "6.1"];

export const DISCIPLINE_TITLES: Readonly<Record<DisciplineVersion, string>> = {
  "6.4": "6.4 Reflectical · Chaotic System",
  "6.3": "6.3 Synthetical · Complex System",
  "6.2": "6.2 Dialectical · Complicated System",
  "6.1": "6.1 Analytical · Clear System",
};

export const HARNESS_LAYERS: readonly HarnessLayerMeta[] = [
  {
    id: "router",
    name: "Task Router",
    responsibility:
      "Classifies the incoming task and automatically selects the right discipline (6.1–6.4), and profile (Stark/Grand/Flash).",
  },
  {
    id: "state",
    name: "Shared State",
    responsibility:
      "Stores file findings, errors, decisions, KPI/OKR targets, and test results.",
  },
  {
    id: "executor",
    name: "Terminal Executor",
    responsibility:
      "Runs approved commands and code changes in an isolated environment (a controlled tool layer, not a separate AI model).",
  },
  {
    id: "verify",
    name: "Verification Engine",
    responsibility:
      "Verifies whether the solution succeeds using real terminal output and independent tests.",
  },
  {
    id: "optimize",
    name: "Optimization Engine",
    responsibility:
      "Improves routing rules through feedback from KPI, OKR, and benchmark results.",
  },
];

export const HANDOFF_FIELDS = [
  "source",
  "target",
  "problem",
  "evidence",
  "alternatives",
  "uncertainties",
  "requested_action",
] as const;

/**
 * Chat: each model family brings its own effort, which can still be changed by
 * hand afterwards. Internal "High" shows as Max, "Medium" as High.
 */
export function effortForModel(id: string): Effort | null {
  if (id.endsWith("Stark")) return "High";
  if (id.endsWith("Grand")) return "Medium";
  if (id.endsWith("Flash")) return "Light";
  return null;
}
