// Pane layout trees for the Chat area: "p" is a pane, "h" places children side
// by side, "v" stacks them. Adding a layout is one line in LAYOUT_ROWS.
export type LayoutNode = "p" | { dir: "h" | "v"; kids: LayoutNode[] };

const P = "p" as const;
const H = (...kids: LayoutNode[]): LayoutNode => ({ dir: "h", kids });
const V = (...kids: LayoutNode[]): LayoutNode => ({ dir: "v", kids });

export interface LayoutOption {
  key: string;
  label: string;
  spec: LayoutNode;
}

export const LAYOUT_ROWS: LayoutOption[][] = [
  [{ key: "1", label: "Single", spec: P }],
  [
    { key: "2h", label: "Side by side", spec: H(P, P) },
    { key: "2v", label: "Stacked", spec: V(P, P) },
  ],
  [
    { key: "3h", label: "Three columns", spec: H(P, P, P) },
    { key: "3v", label: "Three rows", spec: V(P, P, P) },
    { key: "3l", label: "Large left, two right", spec: H(P, V(P, P)) },
    { key: "3r", label: "Two left, large right", spec: H(V(P, P), P) },
    { key: "3t", label: "Large top, two bottom", spec: V(P, H(P, P)) },
    { key: "3b", label: "Two top, large bottom", spec: V(H(P, P), P) },
  ],
  [
    { key: "4g", label: "2 × 2 grid", spec: H(V(P, P), V(P, P)) },
    { key: "4h", label: "Four columns", spec: H(P, P, P, P) },
    { key: "4v", label: "Four rows", spec: V(P, P, P, P) },
    { key: "4l", label: "Large left, three right", spec: H(P, V(P, P, P)) },
    { key: "4r", label: "Three left, large right", spec: H(V(P, P, P), P) },
    { key: "4t", label: "Large top, three bottom", spec: V(P, H(P, P, P)) },
    { key: "4b", label: "Three top, large bottom", spec: V(H(P, P, P), P) },
    { key: "4m", label: "Two columns, right column split", spec: H(P, P, V(P, P)) },
    { key: "4n", label: "Two on top, two wide rows", spec: V(H(P, P), P, P) },
  ],
  [{ key: "6all", label: "Six panes", spec: H(V(P, P), V(P, P), V(P, P)) }],
];

export const LAYOUTS: Record<string, LayoutOption> = Object.fromEntries(
  LAYOUT_ROWS.flat().map((option) => [option.key, option]),
);

export function countPanes(node: LayoutNode): number {
  return node === "p" ? 1 : node.kids.reduce((n, kid) => n + countPanes(kid), 0);
}

/** Index of the first pane under each child, so panes keep a stable order. */
export function paneOffsets(node: Exclude<LayoutNode, "p">, start: number): number[] {
  const offsets: number[] = [];
  let next = start;
  for (const kid of node.kids) {
    offsets.push(next);
    next += countPanes(kid);
  }
  return offsets;
}
