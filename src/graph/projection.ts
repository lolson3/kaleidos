import type { Connection, Kind, SemanticGraph } from "./model";

export type Detail = "Compact" | "Summary" | "Detail";
export type View = {
  detail?: Detail;
  root?: string;
  // Optional view-local membership replaces domain containment for traversal only.
  hierarchy?: readonly (readonly [string, string])[];
  levels: number;
  expanded: ReadonlySet<string>;
  collapsed: ReadonlySet<string>;
  kinds: ReadonlySet<Kind>;
};
export type Occurrence = {
  id: string;
  parent?: string;
  level: number;
  expanded: boolean;
  children: number;
  hidden: number;
};
export type Bundle = {
  from: string;
  to: string;
  kind: Kind;
  members: Connection[];
};
export type Projection = {
  detail: Detail;
  visible: Map<string, Occurrence>;
  representative: Map<string, string>;
  parent: Map<string, string>;
  connections: Bundle[];
  internal: Bundle[];
  boundary: Bundle[];
};

export function project(graph: SemanticGraph, view: View): Projection {
  const children = new Map<string, string[]>();
  const incoming = new Set<string>();
  const membership = view.hierarchy ?? graph.edges.filter(e => e.kind === "contains").map(e => [e.from, e.to] as const);
  for (const [a, b] of membership) {
    if (a === b || !graph.nodes.has(a) || !graph.nodes.has(b)) continue;
    const list = children.get(a) ?? [];
    list.push(b);
    children.set(a, list);
    incoming.add(b);
  }
  // Breadth first gives the shortest path. Snapshot order breaks equal-depth ties.
  const parent = new Map<string, string>();
  const order: string[] = [];
  const seen = new Set<string>();
  const direct = new Map<string, number>();
  let cursor = 0;
  function visit(roots: string[]) {
    for (const id of roots) {
      if (graph.nodes.has(id) && !seen.has(id)) { seen.add(id); order.push(id); }
    }
    while (cursor < order.length) {
      const id = order[cursor++];
      for (const child of children.get(id) ?? []) {
        if (seen.has(child)) continue;
        seen.add(child);
        parent.set(child, id);
        direct.set(id, (direct.get(id) ?? 0) + 1);
        order.push(child);
      }
    }
  }
  if (view.root !== undefined) visit([view.root]);
  else {
    visit(Array.from(graph.nodes.keys()).filter(id => !incoming.has(id)));
    // A disconnected component may consist entirely of cycles.
    for (const id of graph.nodes.keys()) if (!seen.has(id)) visit([id]);
  }

  const visible = new Map<string, Occurrence>();
  const representative = new Map<string, string>();
  for (const id of order) {
    const p = parent.get(id);
    const ancestor = p === undefined ? undefined : visible.get(representative.get(p)!);
    if (ancestor && !ancestor.expanded) {
      representative.set(id, ancestor.id);
      ancestor.hidden++;
      continue;
    }
    const level = ancestor ? ancestor.level + 1 : 0;
    const count = direct.get(id) ?? 0;
    const expanded = count > 0 && !view.collapsed.has(id) && (view.expanded.has(id) || level < view.levels);
    visible.set(id, { id, level, parent: p, children: count, expanded, hidden: 0 });
    representative.set(id, id);
  }

  const groups = new Map<string, Bundle>();
  for (const edge of graph.edges) {
    if (!view.kinds.has(edge.kind)) continue;
    const a = representative.get(edge.from), b = representative.get(edge.to);
    if (a === undefined && b === undefined) continue;
    const from = a ?? edge.from, to = b ?? edge.to;
    const key = JSON.stringify([from, edge.kind, to]);
    const bundle = groups.get(key) ?? { from, to, kind: edge.kind, members: [] };
    bundle.members.push(edge);
    groups.set(key, bundle);
  }
  const connections: Bundle[] = [], internal: Bundle[] = [], boundary: Bundle[] = [];
  for (const bundle of groups.values()) {
    if (!visible.has(bundle.from) || !visible.has(bundle.to)) boundary.push(bundle);
    else if (bundle.from === bundle.to) internal.push(bundle);
    else connections.push(bundle);
  }
  return { detail: view.detail ?? "Summary", visible, parent, representative, connections, internal, boundary };
}
