// The wire snapshot is owned by the vault. No renderer types cross this boundary.
export const predicates = {
  requires: ["requires", "required by"],
  depends_on: ["depends on", "dependency of"],
  constrains: ["constrains", "constrained by"],
  contains: ["contains", "contained in"],
} as const;
export type Predicate = keyof typeof predicates;
export type Edge = {
  id: string;
  from: string;
  predicate: Predicate;
  to: string;
  changes: { id: string; timestamp: number; actor: string; active: boolean }[];
};
export type Relationships = { vault: string; revision?: string; edges: Edge[] };
export type Index = {
  relationships?: Relationships;
  relationship_error?: boolean;
  identities?: Record<string, string>;
  disconnected?: number;
  identity_error?: boolean;
  nodes: string[];
  edges: [string, string][];
  skipped: number;
  unresolved: number;
};
export function isActive(edge: Edge) {
  return edge.changes.at(-1)?.active === true;
}

export type Kind = Predicate | "references";
export type Entity = Readonly<{ id: string; path: string; nodeId?: string }>;
export type Connection = Readonly<{ id: string; from: string; to: string; kind: Kind }>;
export type SemanticGraph = {
  readonly nodes: ReadonlyMap<string, Entity>;
  readonly edges: readonly Connection[];
  readonly missing: number;
};

export function snapshot(index: Index): SemanticGraph {
  const nodes = new Map<string, Entity>();
  const ids = new Map<string, string>();
  for (const path of index.nodes) {
    const nodeId = index.identities?.[path];
    const id = nodeId ?? "file:" + path;
    nodes.set(id, { id, nodeId, path });
    ids.set(path, id);
  }
  const edges: Connection[] = [];
  let missing = 0;
  for (const edge of index.relationships?.edges ?? []) {
    if (!isActive(edge)) continue;
    const { id, from, to, predicate } = edge;
    if (nodes.has(from) && nodes.has(to)) edges.push({ id, from, to, kind: predicate });
    else missing++;
  }
  for (const [a, b] of index.edges) {
    const from = ids.get(a), to = ids.get(b);
    if (from && to) edges.push({ id: "ref:" + JSON.stringify([from, to]), from, to, kind: "references" });
    else missing++;
  }
  return { nodes, edges, missing };
}
