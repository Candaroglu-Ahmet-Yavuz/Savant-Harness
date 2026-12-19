export const contextMenu = $state({ open: false, x: 0, y: 0, paneId: 0 });

const WIDTH = 200;
const HEIGHT = 250;

/**
 * Opens our menu for a right click (`paneId` 0: the single Chat view). Text
 * boxes and selected text keep the system menu, so copy and paste still work.
 */
export function openContextMenu(event: MouseEvent, paneId: number): void {
  const target = event.target as HTMLElement | null;
  if (target?.closest("input, textarea, [contenteditable='true']")) return;
  if (window.getSelection()?.toString()) return;
  event.preventDefault();
  contextMenu.x = Math.max(4, Math.min(event.clientX, window.innerWidth - WIDTH - 4));
  contextMenu.y = Math.max(4, Math.min(event.clientY, window.innerHeight - HEIGHT - 4));
  contextMenu.paneId = paneId;
  contextMenu.open = true;
}

export function closeContextMenu(): void {
  contextMenu.open = false;
}
