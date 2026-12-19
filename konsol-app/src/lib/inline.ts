// A picture placed inside a message is kept in the text as \uFFFC<id>\uFFFC, so
// it stays on the line where it was put. U+FFFC cannot be typed by accident.
import type { AttachmentEntry } from "./store.svelte";

const PICTURE = /\uFFFC([\w-]+)\uFFFC/g;

export const pictureToken = (id: string) => `\uFFFC${id}\uFFFC`;

/** Ids of the pictures placed in the text, in reading order. */
export function pictureIds(text: string): string[] {
  return Array.from(text.matchAll(PICTURE), (m) => m[1]);
}

/** Text and picture ids alternating: even items are text, odd items are ids. */
export function splitInline(text: string): string[] {
  return text.split(PICTURE);
}

/** The message without its pictures (titles, previews, token counts). */
export function stripInline(text: string): string {
  return text.replace(PICTURE, "");
}

/** What the engine is told: it gets text only, so each picture is named. */
export function describeInline(text: string, files: AttachmentEntry[] = []): string {
  return text.replace(PICTURE, (_, id: string) => {
    const name = files.find((f) => f.id === id)?.name ?? "picture";
    return `[Picture "${name}": you cannot see it]`;
  });
}
