/** The picture shown large, if any. */
export const preview = $state<{ url: string; name: string }>({ url: "", name: "" });

export function openPreview(url: string, name: string): void {
  preview.url = url;
  preview.name = name;
}

export function closePreview(): void {
  preview.url = "";
}
