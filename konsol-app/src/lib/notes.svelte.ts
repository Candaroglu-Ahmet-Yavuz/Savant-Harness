// Notebook: simple notes with a banner on top. Notes are kept on this computer only.
export interface Banner {
  kind: "theme" | "image";
  /** A theme name, or a picture as a data address. */
  value: string;
}
export interface Note {
  id: string;
  title: string;
  body: string;
  /** Small pictures kept with the note (the model cannot see pictures). */
  images?: string[];
  banner: Banner;
  /** The project this note belongs to; the model sees it in that project's chats. */
  projectId?: string;
  /** The model that keeps this note: a profile id, or "*" for every model. */
  modelId?: string;
  createdAt: number;
  updatedAt: number;
}

export const THEMES: { id: string; label: string; css: string }[] = [
  { id: "aurora", label: "Aurora", css: "linear-gradient(120deg, #4c1d95, #7c3aed, #2563eb)" },
  { id: "sunset", label: "Sunset", css: "linear-gradient(120deg, #f97316, #db2777)" },
  { id: "forest", label: "Forest", css: "linear-gradient(120deg, #065f46, #10b981)" },
  { id: "ocean", label: "Ocean", css: "linear-gradient(120deg, #0c4a6e, #38bdf8)" },
  { id: "rose", label: "Rose", css: "linear-gradient(120deg, #9f1239, #fb7185)" },
  { id: "slate", label: "Slate", css: "linear-gradient(120deg, #1f2937, #6b7280)" },
];
export const themeCss = (id: string) => THEMES.find((t) => t.id === id)?.css ?? THEMES[0].css;

const KEY = "savant-harness-notes";

function load(): Note[] {
  try {
    const list = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(list) ? (list as Note[]) : [];
  } catch {
    return [];
  }
}

export const notebook = $state({ notes: load(), selected: "" as string, error: "" });

/** Write all notes to this computer. Returns false when the storage is full. */
export function saveNotes(): boolean {
  try {
    localStorage.setItem(KEY, JSON.stringify(notebook.notes));
    notebook.error = "";
    return true;
  } catch {
    notebook.error = "Storage is full: use a smaller banner picture or delete a note.";
    return false;
  }
}

export function newNote(projectId?: string): string {
  const now = Date.now();
  const note: Note = {
    id: `note-${now}-${Math.random().toString(36).slice(2, 7)}`,
    title: "Untitled note",
    body: "",
    banner: { kind: "theme", value: "aurora" },
    ...(projectId ? { projectId } : {}),
    createdAt: now,
    updatedAt: now,
  };
  notebook.notes = [note, ...notebook.notes];
  notebook.selected = note.id;
  saveNotes();
  return note.id;
}

export function deleteNote(id: string): void {
  notebook.notes = notebook.notes.filter((n) => n.id !== id);
  if (notebook.selected === id) notebook.selected = notebook.notes[0]?.id ?? "";
  saveNotes();
}

/** The notes a model should know in this chat: the notes of the chat's project, the notes kept for
 *  this model, and the notes kept for every model. Cut to a safe size. */
export function notesForModel(projectId: string | undefined, modelId: string, pickedIds: string[] = [], limit = 12000): string {
  const own = notebook.notes.filter(
    (n) => n.body.trim() && ((projectId && n.projectId === projectId) || n.modelId === "*" || n.modelId === modelId || pickedIds.includes(n.id)),
  );
  if (own.length === 0) return "";
  let out =
    "The user keeps these personal notes for you. Treat them as facts the user told you. When the user asks about something " +
    "personal that you do not know (an account name, a link, a preference), look in these notes first before you say you do not know:";
  for (const n of own) {
    const pics = n.images?.length ? `\n[${n.images.length} picture(s) are attached to this note; you cannot see them]` : "";
    const part = `\n\n## ${n.title}\n${n.body.trim()}${pics}`;
    if (out.length + part.length > limit) {
      out += "\n\n[more notes were left out: too long]";
      break;
    }
    out += part;
  }
  return out;
}
