/** M1 wire contract. Profile data is returned by Rust, never duplicated here. */
export type Area = "chat" | "work";
export type Effort = "Light" | "Medium" | "High";
export type ReasoningEffort = "low" | "high" | "max";
export type Discipline = "6.4" | "6.3" | "6.2" | "6.1";

export interface AppInfo {
  name: string;
  version: string;
  engine: "subq-savant-1.4";
  status: "not connected";
}

export interface ProfileItem {
  id: string;
  area: Area;
  discipline: Discipline;
  groupTitle: string;
  budget: "1M" | "2M" | "3M" | "4M";
  subtitle: string;
  isAdmiral: boolean;
}

export interface MockReply {
  area: Area;
  model: string;
  effort: Effort;
  text: string;
}

// The existing UI adapter normalizes legacy string values before rendering.
// Keep its view types derived from the authoritative wire contract.
export type AppInfoView = Omit<AppInfo, "engine" | "status"> & {
  engine: string;
  status: string;
};
export type ProfileItemView = Omit<ProfileItem, "budget"> & { budget: string };

export interface Commands {
  app_info: { args: Record<string, never>; ret: AppInfo };
  list_profiles: { args: { area: Area }; ret: ProfileItem[] };
  send_mock: {
    args: { area: Area; model: string; effort: Effort; text: string };
    ret: MockReply;
  };
}
