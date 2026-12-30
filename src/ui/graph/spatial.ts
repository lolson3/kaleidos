import type { SemanticGraph, Kind } from "./model";
import { overview } from "./overview";

// Bounded preview metadata, not a YAML parser. Keep scalar fields and inline
// structured objects in source order. Display hints name fields, never code.
export function previewFields(text: string, hidden: number, priorities: string[] = []) {
  const values = new Map<string, string>();
  let kind = "Note";
  let order = priorities;
  let statusField = "status";
  function add(path: string, value: unknown, depth = 0) {
    if (value && typeof value === "object" && !Array.isArray(value) && depth < 3) {
      for (const [key, child] of Object.entries(value)) add(path + "." + key, child, depth + 1);
    } else if (typeof value === "string" || typeof value === "number" || typeof value === "boolean") {
      if (String(value).trim()) values.set(path, String(value).slice(0, 100));
    }
  }
  let group = "";
  for (const line of text.split(/\r?\n/)) {
    const match = line.match(/^(\s*)([\p{L}\p{N}_.-]+)\s*[:=]\s*(.*)$/u);
    if (!match) continue;
    const [, indent, name, raw] = match;
    if (!indent) group = raw ? "" : name;
    if (!raw || raw.startsWith("#") || /^[|>]/.test(raw)) continue;
    const path = indent && group ? group + "." + name : name;
    let value: unknown;
    try { value = JSON.parse(raw); }
    catch {
      if (/^[{[]/.test(raw)) continue;
      value = raw.replace(/^'|'$/g,"");
    }
    if (path === "type" && typeof value === "string") kind = value;
    else if (path === "display.status" && typeof value === "string") statusField=value;
    else if (path === "display" || path === "display.properties") {
      const status = (value as {status?:unknown})?.status;
      if (typeof status === "string") statusField = status;
      const fields = path === "display" ? (value as {properties?:unknown})?.properties : value;
      if (!priorities.length && Array.isArray(fields)) order = fields.filter(v => typeof v === "string");
    } else if (!["id","title","uuid"].includes(path)) add(path, value);
  }
  const status = values.get(statusField);
  const fields = [...new Set([...order, statusField, ...values.keys()])].filter(k => values.has(k));
  const properties = fields.slice(0, hidden ? 1 : 2).map(k =>
    [k.split(".").at(-1)!.replaceAll("_"," ").slice(0,60), values.get(k)!]);
  if (hidden) properties.push(["Nested", String(hidden)]);
  return { kind, properties, status };
}

export const weights: Record<Kind,number> = {
  requires: 1.3, depends_on: 1.2, constrains: 1, contains: 2, references: 0.35
};

export function placementInputs(graph: SemanticGraph, frame: string | undefined, index: number,
                                strength = weights) {
  const all = overview(graph, true, true, frame, 0, true);
  const levels = new Map(all.blocks.map(b => [b.id, b.level - (frame ? 1 : 0)]));
  const layers = Array.from({length:all.count},(_,i)=>JSON.stringify([frame ?? null,i]));
  const affinities: [string,string,number][] = [];
  const guides: [string,string,string,number][] = [];
  for (const level of index < 0 ? layers.keys() : [index]) {
    for (const b of overview(graph,true,true,frame,level).links) {
      affinities.push([b.from,b.to,strength[b.kind] * Math.sqrt(b.members.length)]);
    }
  }
  for (const e of graph.edges) {
    const a = levels.get(e.from), b = levels.get(e.to);
    if (a === undefined || b === undefined || a === b) continue;
    const [child,parent] = a > b ? [e.from,e.to] : [e.to,e.from];
    if (index < 0 || levels.get(child) === index) {
      guides.push([child,parent,layers[Math.min(a,b)],strength[e.kind] / Math.abs(a-b)]);
    }
  }
  return { affinities, guides, layers: index < 0 ? layers : [] };
}

// Map hidden scope and selection members to a visible ancestor only.
// Retain the original IDs for inspection and agent context.
export function contextInputs(graph: SemanticGraph, frame: string | undefined,
                              index: number, scope: string[], focused: boolean) {
  const {blocks, representative} = overview(graph,true,true,frame,index,index < 0);
  const visible = new Set(blocks.map(b=>b.id));
  const proxies = [...representative].filter(([id,p]) => id !== p && visible.has(p));
  const seeds = new Set<string>();
  const keys = new Set(scope);
  for (const n of graph.nodes.values()) {
    if (keys.has(n.id) || keys.has(n.path)) seeds.add(n.id);
  }
  // In a focused branch, emphasize its interfaces to the rest of the graph.
  if (focused) for (const e of graph.edges) {
    if (e.kind === "contains") continue;
    const a = representative.get(e.from), b = representative.get(e.to);
    if (a && !b) seeds.add(a);
    if (b && !a) seeds.add(b);
  }
  return {proxies, seeds:[...seeds]};
}
