import type { Projection } from "./projection";

export type Size = { width: number; height: number; depth?: number };
export type Placement = Size & { viewId: string; occurrenceId: string; entityId: string; x: number; y: number; z?: number };
export type Layout = Size & { placements: Map<string, Placement> };

export function bands(projection: Projection, viewId: string, size: Size): Layout {
  const placements = new Map<string, Placement>();
  const children = new Map<string | undefined, string[]>();
  for (const item of projection.visible.values()) {
    const siblings = children.get(item.parent) ?? [];
    siblings.push(item.id);
    children.set(item.parent, siblings);
  }

  // Align each parent with the first row in its subtree. Keep an unobstructed
  // gutter between columns for link routing. Use an iterative walk for deep trees.
  const stack = [...(children.get(undefined) ?? [])].reverse();
  let width = 0, y = 40;
  while (stack.length) {
    const id = stack.pop()!;
    const item = projection.visible.get(id)!;
    const x = 24 + item.level * (size.width + 80);
    placements.set(id, { ...size, viewId, occurrenceId: id, entityId: id, x, y });
    width = Math.max(width, x + size.width + 24);
    const nested = children.get(id);
    if (nested?.length) {
      for (let i = nested.length - 1; i >= 0; i--) stack.push(nested[i]);
    } else y += size.height + 18;
  }
  return { width, height: y + 12, placements };
}
