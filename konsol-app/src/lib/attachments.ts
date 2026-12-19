// Files held in a message box. They stay on this computer: the engine is sent
// text only, so nothing here is uploaded.
import type { AttachmentEntry } from "./store.svelte";

export const MAX_ATTACHMENTS = 10;
export const MAX_FILE_BYTES = 20 * 1024 * 1024;

let seq = 0;

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function addFiles(
  current: AttachmentEntry[],
  incoming: Iterable<File>,
): { files: AttachmentEntry[]; error: string } {
  const files = [...current];
  let error = "";
  for (const file of incoming) {
    if (files.length >= MAX_ATTACHMENTS) {
      error = `Too many files (max ${MAX_ATTACHMENTS}).`;
      break;
    }
    if (file.size > MAX_FILE_BYTES) {
      error = `"${file.name}" is too large (max 20 MB).`;
      continue;
    }
    const image = file.type.startsWith("image/");
    files.push({
      id: `box-${++seq}`,
      name: file.name || "pasted-image.png",
      size: file.size,
      kind: image ? "image" : "file",
      url: image ? URL.createObjectURL(file) : undefined,
    });
  }
  return { files, error };
}
