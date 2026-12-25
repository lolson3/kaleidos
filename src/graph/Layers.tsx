import { invoke } from "@tauri-apps/api/core";
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { Card } from "../NodeCard";
import { bands, type Placement } from "./layout";
import { predicates, type Entity, type Kind, type SemanticGraph } from "./model";
import { project, type Bundle, type Detail } from "./projection";
import "./layers.css";

type Props = {
  graph: SemanticGraph;
  session: number;
  active: boolean;
  busy: boolean;
  open: (path: string, nodeId?: string) => void;
};
const sizes = {
  Compact: { width: 210, height: 106 },
  Summary: { width: 236, height: 190 },
  Detail: { width: 312, height: 280 },
};
type Settings = {
  levels: number;
  detail: Detail;
  filter: string;
  expanded: Set<string>;
  collapsed: Set<string>;
};
const initial: Settings = {
  levels: 1, detail: "Summary", filter: "Authored", expanded: new Set(), collapsed: new Set(),
};
const authored = Object.keys(predicates) as Kind[];
const all: Kind[] = [...authored, "references"];
const label = (kind: Kind) => kind === "references" ? "references" : predicates[kind][0];
const name = (node: Entity) => node.path.split("/").pop()!.replace(/\.md$/i, "");

function Content({ node, detail, session, busy, open }: Pick<Props, "session" | "busy" | "open"> &
  { node: Entity; detail: Detail }) {
  const ref = useRef<HTMLDivElement>(null);
  const [card, setCard] = useState<Card>();
  const [failed, setFailed] = useState(false);
  const compact = detail === "Compact";
  useEffect(() => {
    if (compact || card || failed) return;
    let live = true;
    function read() {
      invoke<Card>("node_card", { session, path: node.path, nodeId: node.nodeId ?? null })
        .then(value => { if (live) setCard(value); }, () => { if (live) setFailed(true); });
    }
    let observer: IntersectionObserver | undefined;
    if (typeof IntersectionObserver === "undefined") read();
    else {
      observer = new IntersectionObserver(entries => {
        if (live && entries.some(entry => entry.isIntersecting)) {
          observer?.disconnect();
          read();
        }
      });
      observer.observe(ref.current!);
    }
    return () => { live = false; observer?.disconnect(); };
  }, [node, session, compact, card, failed]);

  return <div ref={ref} className="layer-copy">
    {!compact && <small>{card?.frontmatter.match(/^type:\s*(.+)$/m)?.[1] || "Note"}</small>}
    <button className="layer-title" title={node.path} disabled={busy}
      onClick={() => open(node.path, node.nodeId)}>{card?.title || name(node)}</button>
    {!compact && <p>{failed ? "Preview unavailable" : card?.excerpt}</p>}
    {detail === "Detail" && card?.frontmatter && <pre tabIndex={0}>{card.frontmatter}</pre>}
  </div>;
}

// Structural branches share a trunk. Route lateral links through the gutter,
// and links spanning several columns through the gap above the source row.
function route(a: Placement, b: Placement, branch: boolean) {
  const y = a.y + a.height / 2, end = b.y + b.height / 2;
  const right = a.x + a.width;
  if (branch) return `M${right} ${y} h38 V${end} H${b.x}`;
  if (a.x === b.x) return `M${right} ${y + 12} h17 V${end - 12} H${right}`;
  const dir = a.x < b.x ? 1 : -1;
  const start = dir === 1 ? right : a.x;
  const stop = dir === 1 ? b.x : b.x + b.width;
  return `M${start} ${y + 12} h${dir * 24} V${a.y - 9} H${stop - dir * 24} V${end - 12} H${stop}`;
}

export function Layers({ graph, session, active, busy, open }: Props) {
  const [root, focus] = useState("");
  const [views, save] = useState(new Map<string, Settings>());
  const [selected, select] = useState("");
  const viewport = useRef<HTMLDivElement>(null);
  const marker = useId();
  const groups = useMemo(() => new Set(graph.edges.filter(e => e.kind === "contains").map(e => e.from)), [graph]);
  const key = groups.has(root) ? root : "";
  const offsets = useRef(new Map<string, [number, number]>());
  useLayoutEffect(() => {
    const el = viewport.current;
    if (!active || !el) return;
    const [left, top] = offsets.current.get(key) ?? [0, 0];
    el.scrollLeft = left;
    el.scrollTop = top;
  }, [active, key]);
  const settings = views.get(key) ?? initial;
  const { levels, detail, filter, expanded, collapsed } = settings;
  function change(patch: Partial<Settings>) {
    save(new Map(views).set(key, { ...settings, ...patch }));
    select("");
  }
  function toggle(id: string, wasOpen: boolean) {
    const on = new Set(expanded), off = new Set(collapsed);
    (wasOpen ? on : off).delete(id);
    (wasOpen ? off : on).add(id);
    change({ expanded: on, collapsed: off });
  }
  function navigate(id: string) {
    focus(id);
    select("");
  }
  const projection = useMemo(() => active && project(graph, {
    root: key || undefined, detail, levels, expanded, collapsed,
    kinds: new Set(filter === "Authored" ? authored : filter === "All" ? all : [filter as Kind]),
  }), [active, graph, key, detail, levels, expanded, collapsed, filter]);
  const layout = useMemo(() => projection && bands(projection, key || "overview", sizes[projection.detail]), [projection, key]);
  if (!projection || !layout) return null;
  const { visible, connections, internal, boundary } = projection;
  const { placements, width, height } = layout;
  const headings = new Map<number, number>();
  for (const p of placements.values()) headings.set(p.x, visible.get(p.entityId)!.level);
  const totals = new Map<string, number>();
  for (const b of [...connections, ...internal, ...boundary]) {
    for (const id of new Set([b.from, b.to])) totals.set(id, (totals.get(id) ?? 0) + b.members.length);
  }
  const title = (id: string) => name(graph.nodes.get(id)!);
  const describe = (b: Bundle) => `${title(b.from)} → ${label(b.kind)} ×${b.members.length} → ${title(b.to)}`;
  function evidence(section: string, bundles: Bundle[]) {
    const subset = bundles.filter(b => !selected || b.from === selected || b.to === selected);
    if (!subset.length) return null;
    return <section><h4>{section} · {subset.length}</h4>
      {subset.map(b => <details key={b.members[0].id}>
        <summary>{describe(b)}</summary>
        {b.members.map(edge => <div key={edge.id}>
          {[edge.from, edge.to].map((id, i) => {
            const node = graph.nodes.get(id)!;
            return <span key={i}>{i === 1 && " " + label(edge.kind) + " "}
              <button disabled={busy} title={node.path} onClick={() => open(node.path, node.nodeId)}>{title(id)}</button>
            </span>;
          })}
          <code>{edge.id}</code>
        </div>)}
      </details>)}
    </section>;
  }
  return <div className="layers">
    <div className="graph-controls">
      <select aria-label="Layer focus" value={key} onChange={e => navigate(e.target.value)}>
        <option value="">Overview</option>
        {Array.from(groups, id => <option key={id} value={id}>{title(id)}</option>)}
      </select>
      {key && <button className="quiet" onClick={() => navigate("")}>Overview</button>}
      <select aria-label="Visible levels" value={levels} onChange={e => change({
        levels: Number(e.target.value), expanded: new Set(), collapsed: new Set(),
      })}>
        {[0, 1, 2, 3, Infinity].map(n => <option key={n} value={n}>{isFinite(n) ? "Through L" + n : "All levels"}</option>)}
      </select>
      <select aria-label="Layer relationships" value={filter} onChange={e => change({ filter: e.target.value })}>
        <option>Authored</option><option value="All">All links</option>
        {all.map(k => <option key={k} value={k}>{label(k)}</option>)}
      </select>
      <div className="graph-modes" role="group" aria-label="Semantic zoom">
        {Object.keys(sizes).map(d => <button key={d} aria-pressed={d === detail}
          onClick={() => change({ detail: d as Detail })}>{d}</button>)}
      </div>
    </div>
    <p className="graph-summary">{visible.size} cards · {connections.length} connections · {boundary.length} outside focus
      {graph.missing > 0 && ` · ${graph.missing} unavailable links`}</p>
    <div className="layer-viewport" ref={viewport} tabIndex={0}
      onScroll={({ currentTarget: el }) => offsets.current.set(key, [el.scrollLeft, el.scrollTop])} aria-label="Layered graph">
      <div style={{ position: "relative", width, height }}>
        <svg width={width} height={height} aria-hidden="true">
          <defs><marker id={marker} viewBox="0 0 8 8" refX="8" refY="4" markerWidth="5" markerHeight="5" orient="auto">
            <path d="M0 0 L8 4 L0 8Z" fill="#467d73" /></marker></defs>
          {connections.map(b => {
            const branch = b.kind === "contains" && visible.get(b.to)?.parent === b.from;
            const highlight = selected === b.from || selected === b.to;
            return <path key={b.members[0].id} d={route(placements.get(b.from)!, placements.get(b.to)!, branch)}
              fill="none" stroke={branch ? "#679187" : "#b46430"} strokeDasharray={branch ? undefined : "5 3"}
              opacity={selected && !highlight ? .14 : .88} strokeWidth={highlight ? 3 : b.members.length > 1 ? 2.5 : 1.5}
              markerEnd={`url(#${marker})`}><title>{describe(b)}</title></path>;
          })}
        </svg>
        {Array.from(headings, ([x, level]) => <b key={x} className="layer-heading" style={{ left: x }}>L{level}</b>)}
        {Array.from(placements, ([id, p]) => {
          const item = visible.get(id)!;
          return <div key={id}>
            <div className="layer-card" data-selected={selected === id}
              style={{ left: p.x, top: p.y, width: p.width, height: p.height }}>
              <Content node={graph.nodes.get(id)!} detail={detail} session={session} busy={busy} open={open} />
              <div className="layer-actions">
                {!!item.children && <button aria-expanded={item.expanded} aria-label={(item.expanded ? "Collapse " : "Expand ") + title(id)}
                  onClick={() => toggle(id, item.expanded)}>{item.expanded ? "−" : "+ " + item.hidden}</button>}
                {groups.has(id) && id !== key && <button aria-label={"Focus " + title(id)} onClick={() => navigate(id)}>Focus</button>}
                <button aria-label={"Links for " + title(id)} aria-pressed={selected === id}
                  onClick={() => select(selected === id ? "" : id)}>Links {totals.get(id) ?? 0}</button>
              </div>
            </div>
          </div>;
        })}
      </div>
    </div>
    <div className="layer-evidence">
      {selected && <button onClick={() => select("")}>Clear focus on {title(selected)}</button>}
      {evidence("Between cards", connections)}
      {evidence("Within cards", internal)}
      {evidence("Outside focus", boundary)}
      {![...connections, ...internal, ...boundary].some(b => !selected || b.from === selected || b.to === selected)
        && <p>No matching connections.</p>}
    </div>
  </div>;
}
