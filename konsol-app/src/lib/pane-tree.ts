// The arrangement of split panes: a leaf is a pane id, "h" places children side
// by side and "v" stacks them.
import type { LayoutNode } from "./layouts";

export type PaneNode = number | { dir: "h" | "v"; kids: PaneNode[] };
export type Side = "north" | "south" | "east" | "west";

export function leaves(node: PaneNode): number[] {
  return typeof node === "number" ? [node] : node.kids.flatMap(leaves);
}

/** A preset layout with its slots filled by `ids`, in reading order. */
export function fromLayout(spec: LayoutNode, ids: Iterator<number>): PaneNode {
  if (spec === "p") return ids.next().value as number;
  return { dir: spec.dir, kids: spec.kids.map((kid) => fromLayout(kid, ids)) };
}

/** Puts `added` on the given side of the pane `target`. */
export function splitAt(node: PaneNode, target: number, added: number, side: Side): PaneNode {
  const dir = side === "east" || side === "west" ? "h" : "v";
  const before = side === "west" || side === "north";
  if (typeof node === "number") {
    if (node !== target) return node;
    return { dir, kids: before ? [added, node] : [node, added] };
  }
  const at = node.kids.indexOf(target);
  if (node.dir === dir && at >= 0) {
    const kids = [...node.kids];
    kids.splice(before ? at : at + 1, 0, added);
    return { dir, kids };
  }
  return { dir: node.dir, kids: node.kids.map((kid) => splitAt(kid, target, added, side)) };
}

/** Takes a pane out; a split left with one child collapses into it. */
export function removeLeaf(node: PaneNode, target: number): PaneNode | null {
  if (typeof node === "number") return node === target ? null : node;
  const kids = node.kids
    .map((kid) => removeLeaf(kid, target))
    .filter((kid): kid is PaneNode => kid !== null);
  if (kids.length < 2) return kids[0] ?? null;
  return { dir: node.dir, kids };
}
