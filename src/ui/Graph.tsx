import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";
import { NodeCard } from "./NodeCard";
import { snapshot, type Index, type Relationships, type SemanticGraph } from "./graph/model";
import { topology } from "./graph/topology";
import { Layers } from "./graph/Layers";

type Props = {
  session: number;
  current: string;
  backlinks: boolean;
  active?: boolean;
  contextKeys?: string[];
  busy: boolean;
  open: (path: string, nodeId?: string) => void;
  close: () => void;
};

type Point = { x: number; y: number };
let nextRequest = 0;

export function Graph({ session, current, backlinks, busy, open, close, active }: Props) {
  const [index, setIndex] = useState<Index>();
  const [error, setError] = useState("");
  const [revision, rebuild] = useState(0);

  useEffect(() => {
    let active = true;
    let pending = true;
    const request = String(++nextRequest);
    setIndex(undefined);
    setError("");
    invoke<Index>("link_index", { session, request }).then(data => {
      if (active) setIndex(data);
    }, reason => {
      if (active) setError(typeof reason === "string" ? reason : "Could not index this vault.");
    }).finally(() => { pending = false; });
    return () => {
      active = false;
      if (pending) void invoke("cancel_index", { request }).catch(() => {});
    };
  }, [session, revision]);

  const graph = useMemo(() => index && snapshot(index), [index]);
  const [mode, setMode] = useState<"layers" | "map">();
  const layered = mode ? mode === "layers" : graph?.edges.some(e => e.kind === "contains");
  const sources = index?.edges.filter(([, to]) => to === current).map(([from]) => from);
  return <div className="graph-panel">
    <div className="tools">
      <strong>{backlinks ? "Backlinks" : "Vault graph"}</strong>
      <div className="actions">
        {!backlinks && !!index?.nodes.length && <div role="group" aria-label="Graph view" className="graph-modes">
          <button aria-pressed={!!layered} onClick={() => setMode("layers")}>Layers</button>
          <button aria-pressed={!layered} onClick={() => setMode("map")}>Topology</button>
        </div>}
        <button className="quiet" disabled={busy || (!index && !error)}
          onClick={() => rebuild(revision + 1)}>Rebuild</button>
        <button disabled={busy} onClick={close}>{index || error ? "Done" : "Cancel"}</button>
      </div>
    </div>
    {error ? <p role="alert">{error}</p> : !index ? <p role="status">Reading local notes…</p> : <>
      <p className="graph-summary">Snapshot · {index.nodes.length} notes · {index.edges.length} links
        {index.identities && Object.keys(index.identities).length > 0 && ` · ${Object.keys(index.identities).length} with IDs`}
        {index.unresolved > 0 && ` · ${index.unresolved} unresolved`}
        {index.skipped > 0 && ` · ${index.skipped} skipped`}</p>
      {index.identity_error && <p role="alert">Node IDs unavailable. Check .kaleidos/identity.json.</p>}
      {index.relationship_error && <p role="alert">Relationships unavailable. Check .kaleidos/relationships.json before editing.</p>}
      {!!index.disconnected && <p role="alert">{index.disconnected} disconnected. Open the moved note and choose Node ID.</p>}
      {backlinks ? <div className="backlinks">
        <h2>Links to {current}</h2>
        {!index.nodes.includes(current) ? <p>This note is unavailable.</p>
          : !sources?.length ? <p>No other notes link here.</p>
          : sources.map(path => <button className="entry" key={path} disabled={busy}
              onClick={() => open(path, index.identities?.[path])}>↗ {path}</button>)}
      </div> : graph && index.nodes.length ? <>
        <div hidden={!layered}>
          <Layers graph={graph} session={session} active={!!layered && active !== false} open={open} busy={busy} />
        </div>
        <div hidden={!!layered}>
          <MapView graph={graph} index={index} session={session} active={!layered && active !== false} current={current} busy={busy} open={open}
            update={relationships => setIndex(previous => previous === index ? { ...index, relationships } : previous)} />
        </div>
      </> :
        <p>No readable Markdown notes in this vault.</p>}
    </>}
  </div>;
}

function arc(a: Point, b: Point, bend = 18) {
  if (a === b) return "M" + (a.x - 9) + " " + (a.y - 8) + " c-45 -49 63 -49 21 -3";
  const angle = Math.atan2(b.y - a.y, b.x - a.x);
  const x = Math.cos(angle), y = Math.sin(angle);
  return `M ${a.x} ${a.y} Q ${(a.x + b.x) / 2 - y * bend} ${(a.y + b.y) / 2 + x * bend}
    ${b.x - x * 19 - y * 4} ${b.y - y * 19 + x * 4}`;
}

const minZoom = .25, maxZoom = 64;
const fitted = { x: 0, y: 0, zoom: 1 };

function zoomBy(view: typeof fitted, factor: number, x = 0, y = 0) {
  const zoom = Math.min(maxZoom, Math.max(minZoom, view.zoom * factor));
  if (zoom === view.zoom) return view;
  // x and y are distances from the center in fitted graph units.
  const shift = 1 / view.zoom - 1 / zoom;
  return { x: view.x + x * shift, y: view.y + y * shift, zoom };
}

function MapView({ graph, index, session, current, open, busy, active, update }: Pick<Props, "session" | "active" | "current" | "open" | "busy"> & {
  graph: SemanticGraph; index: Index; update: (value: Relationships) => void;
}) {
  const [inspecting, setInspecting] = useState(false);
  const [inspected, inspect] = useState("");
  function select(path: string) {
    if (busy) return;
    if (inspecting) inspect(path);
    else open(path, index.identities?.[path]);
  }
  const [query, search] = useState("");
  const [scope, filter] = useState("all");
  const [offset, setView] = useState(fitted);
  const { zoom } = offset;
  const canvas = useRef<HTMLDivElement>(null);
  const drag = useRef<Point | null>(null);
  const { points, edges, radius, paths, typed, missing } = useMemo(() => topology(graph, current, scope, query),
    [graph, current, scope, query]);
  const fullWidth = Math.max(440, radius * 2 + 160);
  const fullHeight = Math.max(285, radius * 1.44 + 134);
  const width = fullWidth / zoom, height = fullHeight / zoom;
  function fit() { setView(fitted); }

  useEffect(() => {
    const surface = canvas.current;
    if (!surface) return;
    // Capture at the HTML boundary, including events targeting SVG labels and nodes.
    function wheel(event: WheelEvent) {
      const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
      if (!event.deltaY || !bounds.width || !bounds.height) return;
      event.preventDefault();
      const ratio = Math.max(fullWidth / bounds.width, fullHeight / bounds.height);
      const x = (event.clientX - bounds.left - bounds.width / 2) * ratio;
      const y = (event.clientY - bounds.top - bounds.height / 2) * ratio;
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? bounds.height : 1;
      const delta = Math.max(-240, Math.min(240, event.deltaY * unit));
      setView(view => zoomBy(view, Math.exp(-delta * .0025), x, y));
    }
    surface.addEventListener("wheel", wheel, { capture: true, passive: false });
    return () => surface.removeEventListener("wheel", wheel, true);
  }, [fullWidth, fullHeight, points.size, active]);

  if (active === false) return null;
  return <>
    <div className="graph-controls">
      <button className="inspect-toggle" disabled={busy} aria-pressed={inspecting}
        onClick={() => { setInspecting(!inspecting); inspect(""); }}>Inspect nodes</button>
      <input type="search" aria-label="Search notes" placeholder="Search paths…" value={query}
        onChange={e => { search(e.target.value); fit(); }} />
      {current && <select aria-label="Relationships" value={scope} onChange={e => { filter(e.target.value); fit(); }}>
        <option value="all">All notes</option>
        <option value="near">Neighborhood</option>
        <option value="in">Incoming</option>
        <option value="out">Outgoing</option>
      </select>}
      <div className="zoom-controls" role="group" aria-label="Graph zoom">
        <button className="quiet" aria-label="Zoom out" title="Zoom out" disabled={!points.size || zoom <= minZoom}
          onClick={() => setView(view => zoomBy(view, 1 / 1.25))}>−</button>
        <span>{Math.round(zoom * 100)}%</span>
        <button className="quiet" aria-label="Zoom in" title="Zoom in" disabled={!points.size || zoom >= maxZoom}
          onClick={() => setView(view => zoomBy(view, 1.25))}>+</button>
        <button className="quiet" title="Fit graph to view" disabled={!points.size} onClick={fit}>Fit</button>
      </div>
    </div>
    <div className={inspecting && inspected ? "graph-stage inspecting" : "graph-stage"}>
    {!points.size ? <p>No matching notes.</p> :
      <div className="graph-surface" ref={canvas}>
      <svg className="map" aria-label="Note relationships"
        viewBox={`${offset.x - width / 2} ${offset.y - height / 2} ${width} ${height}`}
        onPointerDown={e => {
          if (e.button !== 0 || (e.target as Element).closest("[role=button]")) return;
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = { x: e.clientX, y: e.clientY };
        }}
        onLostPointerCapture={() => { drag.current = null; }}
        onPointerMove={e => {
          if (!drag.current) return;
          const ratio = Math.max(width / e.currentTarget.clientWidth, height / e.currentTarget.clientHeight);
          const dx = (drag.current.x - e.clientX) * ratio, dy = (drag.current.y - e.clientY) * ratio;
          drag.current = { x: e.clientX, y: e.clientY };
          setView(p => ({ ...p, x: p.x + dx, y: p.y + dy }));
        }}>
        <defs><marker id="arrow" viewBox="0 0 8 8" markerWidth="6" markerHeight="6" refX="7" refY="4" orient="auto">
          <path d="M0 0 L8 4 L0 8 Z" fill="#537e75" />
        </marker>
        <marker id="semantic-arrow" viewBox="0 0 8 8" markerWidth="6" markerHeight="6" refX="7" refY="4" orient="auto">
          <path d="M0 0 L8 4 L0 8 Z" fill="#89501c" />
        </marker></defs>
        {edges.map(([a, b]) => <path key={a + "\0" + b} d={arc(points.get(a)!, points.get(b)!)}
          fill="none" stroke={a === current || b === current ? "#52897d" : "#a7c1b9"}
          strokeWidth="1.6" markerEnd="url(#arrow)" />)}
        {typed.map(({ from, to, labels }) => {
          const a = points.get(from)!, b = points.get(to)!;
          const angle = Math.atan2(b.y - a.y, b.x - a.x);
          const label = labels.join(" · ");
          return <g key={from + "\0" + to + "\0typed"} className="semantic-edge" role="img"
            aria-label={from + " " + label + " " + to}>
            <title>{from} → {to} · {label}</title>
            <path d={arc(a, b, 62)} fill="none" stroke="#89501c" strokeWidth="2"
              strokeDasharray="5 3" markerEnd="url(#semantic-arrow)" />
            {labels.map((item, i) => <text key={item} textAnchor="middle"
              x={(a.x + b.x) / 2 - 31 * Math.sin(angle)}
              y={(a.y + b.y) / 2 + 31 * Math.cos(angle) + 13 * (i - (labels.length - 1) / 2)}>{item}</text>)}
          </g>;
        })}
        {Array.from(points, ([path, point]) => {
          const label = path.split("/").pop()!.slice(0, -3);
          const selected = path === current;
          return <g key={index.identities?.[path] ?? path} role="button" aria-label={path} tabIndex={busy ? -1 : 0}
            aria-current={selected || undefined} transform={`translate(${point.x} ${point.y})`}
            aria-pressed={inspecting ? inspected === path : undefined}
            onClick={() => select(path)}
            onKeyDown={e => {
              if (!busy && (e.key === "Enter" || e.key === " ")) { e.preventDefault(); select(path); }
            }}>
            <title>{index.identities?.[path] ? path + " · " + index.identities[path] : path}</title>
            {inspecting && inspected === path && <circle className="inspection-ring" r="20" />}
            <circle r={selected ? 14 : 10} />
            <text textAnchor="middle" y="31">{label.length > 17 ? label.slice(0, 16) + "…" : label}</text>
          </g>;
        })}
      </svg>
      </div>}
    {inspecting && inspected && <NodeCard key={inspected} session={session}
      path={inspected} nodeId={index.identities?.[inspected]} edges={index.edges} busy={busy}
      model={index.relationships ? { snapshot: index.relationships, paths, update } : undefined}
      open={open} inspect={inspect} />}
    </div>
    {!!typed.length && <p className="graph-summary">Dashed arrows show authored relationships. Solid arrows show Markdown links.</p>}
    {!!missing && <p role="alert">{missing} relationships have unavailable endpoints. Check Node IDs and rebuild.</p>}
    <p className="graph-summary">Scroll to zoom · Drag to pan · {inspecting
      ? "Select a node to inspect its saved note" : "Select a note to open it"}</p>
  </>;
}
