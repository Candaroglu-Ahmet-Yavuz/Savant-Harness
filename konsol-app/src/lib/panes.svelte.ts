// Split Chat panes. "Layout" shows independent chats side by side; "Broadcast"
// shows the same panes with one message box that goes to all of them. Right
// click splits a pane to any side. Work is not affected.

import { DISCIPLINE_ORDER, effortForModel, type Effort, type ProfileItem } from "./catalog";
import { LAYOUTS, countPanes } from "./layouts";
import { fromLayout, leaves, removeLeaf, splitAt, type PaneNode, type Side } from "./pane-tree";
import {
  activeProfile,
  busyThreads,
  consoleState,
  createPaneThread,
  submitMessage,
  type AttachmentEntry,
} from "./store.svelte";

export const MAX_PANES = 6;

export interface PaneState {
  id: number;
  threadId: string;
  modelId: string;
  effort: Effort;
  draft: string;
  files: AttachmentEntry[];
}

export const paneState = $state({
  /** null while Chat shows a single conversation. */
  tree: null as PaneNode | null,
  /** The preset in use, "" after a free split or close. */
  preset: "",
  broadcast: false,
  /** Shown panes first, then ones a smaller preset hid, so their chats return. */
  panes: [] as PaneState[],
  focused: 0,
  /** The pane filling the whole area (SubZoom), or 0. */
  zoomed: 0,
  broadcastDraft: "",
  broadcastFiles: [] as AttachmentEntry[],
});

let nextId = 1;

export const paneById = (id: number) => paneState.panes.find((p) => p.id === id);

export function visiblePanes(): PaneState[] {
  if (paneState.tree === null) return [];
  return leaves(paneState.tree)
    .map(paneById)
    .filter((p): p is PaneState => Boolean(p));
}

const hasThread = (id: string) => consoleState.threads.some((t) => t.id === id);

/** A new pane takes the next model of the current group, so panes differ. */
function modelFor(index: number): string {
  const list: ProfileItem[] = consoleState.profiles.chat;
  const current =
    list.find((p) => p.id === consoleState.selectedModelId.chat) ?? activeProfile() ?? list[0];
  if (!current) return "";
  const version = DISCIPLINE_ORDER.find((v) => v === current.discipline);
  const group = list.filter((p) => p.discipline === version);
  const start = group.findIndex((p) => p.id === current.id);
  return group.length ? group[(start + index) % group.length].id : current.id;
}

function newPane(): PaneState {
  const modelId = modelFor(paneState.panes.length);
  return {
    id: nextId++,
    threadId: createPaneThread(),
    modelId,
    effort: effortForModel(modelId) ?? consoleState.effortByArea.chat,
    draft: "",
    files: [],
  };
}

/** The pane you are leaving the single view with keeps what you were looking at. */
function adoptSingleView(): number {
  const threadId = consoleState.activeThreadId.chat;
  const first: PaneState = {
    id: paneState.panes[0]?.id ?? nextId++,
    threadId,
    modelId: modelFor(0),
    effort: consoleState.effortByArea.chat,
    draft: consoleState.drafts.chat,
    files: consoleState.draftFiles.chat,
  };
  paneState.panes = [
    first,
    ...paneState.panes
      .slice(1)
      .map((p) => (p.threadId === threadId ? { ...p, threadId: createPaneThread() } : p)),
  ];
  paneState.focused = first.id;
  consoleState.drafts.chat = "";
  consoleState.draftFiles.chat = [];
  return first.id;
}

/** Back to one conversation: the given pane becomes the Chat view. */
function leaveSplit(pane: PaneState): void {
  consoleState.activeThreadId.chat = pane.threadId;
  consoleState.selectedModelId.chat = pane.modelId;
  consoleState.effortByArea.chat = pane.effort;
  consoleState.drafts.chat = pane.draft;
  consoleState.draftFiles.chat = pane.files;
  pane.draft = "";
  pane.files = [];
  paneState.tree = null;
  paneState.preset = "";
  paneState.zoomed = 0;
  paneState.broadcast = false;
  // The pane you stayed on is the one a later split starts from.
  paneState.panes = [pane, ...paneState.panes.filter((p) => p.id !== pane.id)];
}

function showChat(): void {
  consoleState.area = "chat";
  consoleState.view = "console";
  consoleState.modelMenuOpen = false;
}

/** Puts the panes in the order they appear and keeps the focus on a shown one. */
function setTree(tree: PaneNode): void {
  paneState.tree = tree;
  const shown = leaves(tree);
  paneState.panes = [
    ...shown.map((id) => paneById(id)!),
    ...paneState.panes.filter((p) => !shown.includes(p.id)),
  ];
  if (!shown.includes(paneState.focused)) paneState.focused = shown[0];
  repairPanes();
  consoleState.activeThreadId.chat = paneById(paneState.focused)!.threadId;
}

export function applyPaneLayout(key: string, broadcast: boolean): void {
  const option = LAYOUTS[key];
  if (!option) return;
  showChat();
  const count = countPanes(option.spec);

  if (count === 1) {
    const focused = paneState.tree === null ? undefined : paneById(paneState.focused);
    if (focused) leaveSplit(focused);
    return;
  }
  if (paneState.tree === null) adoptSingleView();
  while (paneState.panes.length < count) paneState.panes.push(newPane());

  const ids = paneState.panes.slice(0, count).map((p) => p.id);
  paneState.zoomed = 0;
  paneState.preset = key;
  paneState.broadcast = broadcast;
  setTree(fromLayout(option.spec, ids[Symbol.iterator]()));
}

export function canSplit(): boolean {
  return paneState.tree === null || leaves(paneState.tree).length < MAX_PANES;
}

/** Splits a pane (or the single view, with `target` 0) towards one side. */
export function splitPane(target: number, side: Side): void {
  if (!canSplit()) return;
  showChat();
  const tree = paneState.tree ?? adoptSingleView();
  const from = target || paneState.focused;
  const added = newPane();
  paneState.panes.push(added);
  paneState.zoomed = 0;
  paneState.preset = "";
  paneState.focused = added.id;
  setTree(splitAt(tree, from, added.id, side));
}

/** Closes a pane; its conversation stays in RECENTS. */
export function closePane(id: number): void {
  if (paneState.tree === null) return;
  const tree = removeLeaf(paneState.tree, id);
  if (tree === null) return;
  paneState.panes = paneState.panes.filter((p) => p.id !== id);
  paneState.zoomed = 0;
  paneState.preset = "";
  if (typeof tree === "number") leaveSplit(paneById(tree)!);
  else setTree(tree);
}

export function toggleZoom(id: number): void {
  focusPane(id);
  paneState.zoomed = paneState.zoomed === id ? 0 : id;
}

/** A pane whose chat was deleted gets a fresh one. */
export function repairPanes(): void {
  for (const pane of visiblePanes()) {
    if (!hasThread(pane.threadId)) pane.threadId = createPaneThread();
  }
}

export function focusPane(id: number): void {
  const pane = paneById(id);
  if (!pane) return;
  paneState.focused = id;
  consoleState.activeThreadId.chat = pane.threadId;
}

/** Follows RECENTS and "New chat": the chosen chat opens in the focused pane. */
export function syncFocusedPane(activeId: string): void {
  const panes = visiblePanes();
  const focused = panes.find((p) => p.id === paneState.focused);
  if (!focused || focused.threadId === activeId) return;
  const shown = panes.find((p) => p.threadId === activeId);
  if (shown) {
    paneState.focused = shown.id;
    if (paneState.zoomed) paneState.zoomed = shown.id;
  } else if (hasThread(activeId)) focused.threadId = activeId;
}

function lastReplyFailed(threadId: string): boolean {
  const thread = consoleState.threads.find((t) => t.id === threadId);
  return Boolean(thread?.messages.at(-1)?.error);
}

export async function sendPane(pane: PaneState): Promise<void> {
  const text = pane.draft.trim();
  const files = pane.files.map((f) => ({ ...f }));
  if ((!text && files.length === 0) || busyThreads[pane.threadId]) return;
  const threadId = pane.threadId;
  pane.draft = "";
  pane.files = [];
  await submitMessage(files.length ? files : undefined, {
    threadId,
    modelId: pane.modelId,
    effort: pane.effort,
    text,
  });
  if (lastReplyFailed(threadId) && pane.draft === "" && pane.files.length === 0) {
    pane.draft = text;
    pane.files = files;
  }
}

export function anyPaneBusy(): boolean {
  return visiblePanes().some((p) => busyThreads[p.threadId]);
}

export async function sendBroadcast(): Promise<void> {
  const text = paneState.broadcastDraft.trim();
  const files = paneState.broadcastFiles.map((f) => ({ ...f }));
  if ((!text && files.length === 0) || anyPaneBusy()) return;
  paneState.broadcastDraft = "";
  paneState.broadcastFiles = [];
  const targets = visiblePanes().map((p) => ({
    threadId: p.threadId,
    modelId: p.modelId,
    effort: p.effort,
    text,
  }));
  await Promise.allSettled(
    targets.map((target) => submitMessage(files.length ? files : undefined, target)),
  );
  const untouched = paneState.broadcastDraft === "" && paneState.broadcastFiles.length === 0;
  if (targets.every((t) => lastReplyFailed(t.threadId)) && untouched) {
    paneState.broadcastDraft = text;
    paneState.broadcastFiles = files;
  }
}
