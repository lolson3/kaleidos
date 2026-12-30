import { predicates, type SemanticGraph } from "./model";

type Point = { x: number; y: number };

export function topology(graph: SemanticGraph, current: string, scope: string, query: string) {
  const paths = new Map(Array.from(graph.nodes, ([id, entity]) => [id, entity.path]));
  const authored = new Map<string, { from: string; to: string; labels: string[] }>();
  const links: [string, string][] = [];
  for (const edge of graph.edges) {
    const from = paths.get(edge.from)!, to = paths.get(edge.to)!;
    if (edge.kind === "references") { links.push([from, to]); continue; }
    const key = JSON.stringify([edge.from, edge.to]);
    const group = authored.get(key) ?? { from, to, labels: [] };
    group.labels.push(predicates[edge.kind][0]);
    authored.set(key, group);
  }
  const semantic = Array.from(authored.values());
  const neighbors = new Set([current]);
  const degree = new Map<string, number>();
  function connect(from: string, to: string) {
    if (to === current && scope !== "out") neighbors.add(from);
    if (from === current && scope !== "in") neighbors.add(to);
  }
  // Keep the existing ring order stable when authoring a relationship.
  for (const { from, to } of semantic) connect(from, to);
  for (const [from, to] of links) {
    connect(from, to);
    for (const path of [from, to]) degree.set(path, (degree.get(path) ?? 0) + 1);
  }
  const match = query.trim().toLowerCase();
  const nodes = Array.from(paths.values()).filter(path => (scope === "all" || neighbors.has(path))
    && path.toLowerCase().includes(match));
  const score = (path: string) => path === current ? Infinity : degree.get(path) ?? 0;
  nodes.sort((a, b) => score(b) - score(a));

  const { points, radius } = rings(nodes);
  const visible = (a: string, b: string) => points.has(a) && points.has(b)
    && (scope !== "in" || b === current) && (scope !== "out" || a === current);
  const edges = links.filter(([a, b]) => visible(a, b));
  return { points, edges, radius,
    paths: new Map([...paths].filter(([id]) => graph.nodes.get(id)?.nodeId)),
    missing: graph.missing, typed: semantic.filter(e => visible(e.from, e.to)) };
}

function rings(nodes: string[]) {
  // Fill concentric rings with the most connected notes nearest the focus.
  const points = new Map<string, Point>();
  if (nodes.length) points.set(nodes[0], { x: 0, y: 0 });
  let radius = 0;
  for (let i = 1, ring = 1; i < nodes.length; ring++) {
    radius = ring * 158;
    const count = Math.min(6 * ring, nodes.length - i);
    for (let j = 0; j < count; j++) {
      const angle = 2 * Math.PI * j / count + (ring % 2 === 0 ? Math.PI / count : 0);
      points.set(nodes[i++], { x: radius * Math.cos(angle), y: .72 * radius * Math.sin(angle) });
    }
  }
  return { points, radius };
}
