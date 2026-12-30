import type { SemanticGraph, Kind } from "./model";
import { project } from "./projection";

// A single scene frame is inspectable but doesn't occupy a block on its own plane.
export function overview(graph: SemanticGraph, aggregate = true, references = false, focus?: string, depth = 0, showAll = false) {
  const kinds = new Set<Kind>(["requires", "depends_on", "constrains"]);
  if (references) kinds.add("references");
  const options = { levels: 0, expanded: new Set<string>(), collapsed: new Set<string>(), kinds };
  const roots = project(graph, options);
  const first = roots.visible.values().next().value;
  const frame = focus ?? (roots.visible.size === 1 && first?.children ? first.id : undefined);
  // Parent entries are in breadth-first order. Only seed the focused subtree.
  const depths = new Map<string, number>();
  if (frame) depths.set(frame, -1);
  else for (const id of roots.visible.keys()) depths.set(id, 0);
  let count = !frame && roots.visible.size ? 1 : 0;
  for (const [child, parent] of roots.parent) {
    const level = depths.get(parent);
    if (level === undefined) continue;
    depths.set(child, level + 1);
    count = Math.max(count, level + 2);
  }
  const all = showAll && count > 1;
  if (all) kinds.add("contains");
  const index = all ? -1 : Math.max(0, Math.min(depth, count - 1));
  const level = (all ? count - 1 : index) + (frame ? 1 : 0);
  // Keep the original parent choices even in cycles and shared subtrees.
  const plane = level ? project(graph, {
    ...options, levels: level, root: frame,
    hierarchy: Array.from(roots.parent, ([child, parent]) => [parent, child] as const),
  }) : roots;
  const blocks = [...plane.visible.values()].filter(v => all ? v.id !== frame : v.level === level);
  if (all) blocks.sort((a,b) => a.level - b.level);
  const links = plane.connections.filter(b => all ? b.from !== frame && b.to !== frame : depths.get(b.from) === index && depths.get(b.to) === index)
    .map(b => aggregate ? b : { ...b, members: b.members.filter(e => e.from === b.from && e.to === b.to) })
    .filter(b => b.members.length);
  return { frame, blocks, links, index, count, representative: plane.representative };
}
