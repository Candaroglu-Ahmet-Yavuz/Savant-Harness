// Joins and climbs folder paths as the backend returns them: "/" on Linux and macOS, "\" on Windows.

function isWindows(path: string): boolean {
  return /^[A-Za-z]:/.test(path) || path.startsWith("\\\\");
}

/** The path of an entry inside a folder. A trailing slash on the entry name marks a folder and is dropped. */
export function childPath(folder: string, name: string): string {
  const entry = name.replace(/[\\/]$/, "");
  if (isWindows(folder)) return `${folder.replace(/[\\/]+$/, "")}\\${entry}`;
  return `${folder.replace(/\/$/, "")}/${name.replace(/\/$/, "")}`;
}

/** The folder above a path. A root ("/", "C:\", "\\server\share") is its own parent. */
export function parentPath(path: string): string {
  if (!isWindows(path)) {
    const p = path.replace(/\/$/, "");
    return p.slice(0, p.lastIndexOf("/")) || "/";
  }
  const root = /^(?:\\\\\?\\)?[A-Za-z]:[\\/]?|^\\\\(?:\?\\UNC\\)?[^\\/]+[\\/][^\\/]+[\\/]?/.exec(path)?.[0] ?? "";
  const rest = path.slice(root.length).replace(/[\\/]+$/, "");
  const cut = Math.max(rest.lastIndexOf("\\"), rest.lastIndexOf("/"));
  return cut > 0 ? root + rest.slice(0, cut) : root;
}
