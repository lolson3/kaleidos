import { listen } from "@tauri-apps/api/event";
﻿import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { App } from "../../../src/App";
import { overview } from "../../../src/graph/overview";
import { contextInputs, placementInputs, previewFields, weights } from "../../../src/graph/spatial";
import { snapshot } from "../../../src/graph/model";
import "../../../src/style.css";
import "./workspace.css";
import { panKey } from "./pan";
import { waitForRecovery } from "./recovery";

const probe = action => invoke("probe", { action });
const prepared = invoke("prepare_gpu").then(() => null, String);
let seq = 0;
async function place(bounds, clear = false, plane = null) {
  const order = ++seq;
  if (bounds) {
    const error = await prepared;
    if (error) throw Error(error);
  }
  if (order === seq) await invoke("viewport", { seq: order, bounds, clear, plane });
}

function Viewport({ active, plane }) {
  const slot = useRef(null);
  const [state, status] = useState("Preparing GPU…");
  useLayoutEffect(() => {
    if (!active) return;
    status("Preparing graph…");
    const el = slot.current;
    let frame, live = true;
    async function measure() {
      const { left, top, width, height } = el.getBoundingClientRect();
      const bounds = [left, top, width, height].map(v => Math.round(v * devicePixelRatio));
      try {
        await place(width && height ? bounds : null, false, plane);
        if (live && width && height) await waitForRecovery(probe);
        if (live) status("ready");
      } catch (e) {
        if (live) status(String(e));
      }
    }
    function queue() {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(measure);
    }
    function pan(event) {
      const key = panKey(event);
      if (key) void probe("pan-" + key).catch(console.error);
    }
    window.addEventListener("keydown", pan);
    const resize = new ResizeObserver(queue);
    resize.observe(el);
    window.addEventListener("resize", queue);
    window.addEventListener("scroll", queue, true);
    return () => {
      live = false;
      cancelAnimationFrame(frame);
      resize.disconnect();
      window.removeEventListener("keydown", pan);
      window.removeEventListener("resize", queue);
      window.removeEventListener("scroll", queue, true);
      void place(null);
    };
  }, [active, plane]);
  return <div ref={slot} className="gpu-slot" data-state={state}>{state === "ready" ? "" : state}</div>;
}

const title = node => node.path.split("/").pop().replace(/\.md$/i, "");
async function preview(session, node, hidden) {
  const args = { session, path: node.path, nodeId: node.nodeId ?? null };
  try {
    const card = await invoke("node_card", args);
    const { kind:type, properties, status } = previewFields(card.frontmatter, hidden);
    const property = properties.filter(([key])=>key !== "Nested").map(p=>p.join(" ")).join(" · ");
    return { id: node.id, title: card.title || title(node), summary: card.excerpt, kind: type, properties, status,
      detail: [type, hidden && hidden + " nested", property].filter(Boolean).join(" · ") };
  } catch {
    return { id: node.id, title: title(node), summary: "Preview unavailable", kind: "Note", properties: [], detail: node.path };
  }
}

function Placement({ cell, scene, id }) {
  const move = (dx,dy) => probe("move " + JSON.stringify([scene,id,dx,dy]));
  return <div className="placement" role="group" aria-label="Move block">
    <button aria-pressed={cell.pinned} onClick={() => move(0,0)}>{cell.pinned ? "Unpin" : "Pin"}</button>
    <output aria-live="polite">{cell.center.map(Math.round).join(", ")}</output>
    {[[-16,0,"left","←"],[16,0,"right","→"],[0,-16,"up","↑"],[0,16,"down","↓"]].map(([a,b,name,arrow]) =>
      <button key={name} aria-label={"Move " + name} disabled={cell.pinned}
        onClick={() => move(a,b)}>{arrow}</button>)}
  </div>;
}

function WorkspaceGraph({ active, session, busy, open, contextKeys }) {
  const [layout, configure] = useState({gap:46, weights});
  const [contextual, setContextual] = useState(true);
  const [data, setData] = useState();
  const [source, setSource] = useState();
  const [trail, navigate] = useState([{ depth: 0 }]);
  function step(depth) {
    navigate([...trail.slice(0, -1), { ...trail.at(-1), depth }]);
  }
  useEffect(() => {
    if (!active || !source) return;
    let live = true;
    const listening = listen("graph-layer-step", ({payload: [scope, delta]}) => {
      if (!live || scope !== source.request) return;
      navigate(old => {
        const current=old.at(-1);
        const {count}=overview(source.graph,true,false,current.id);
        if (count < 2) return old;
        const depth=Math.max(-1,Math.min(count-1,current.depth+delta));
        return current.depth===depth ? old : [...old.slice(0,-1),{...current,depth}];
      });
    });
    return () => { live=false; void listening.then(stop=>stop()); };
  },[active,source]);
  const [error, fail] = useState("");
  const [modal, setModal] = useState(false);
  const [aggregate, rollup] = useState(true);
  const [excluded, exclude] = useState([]);
  const [refs, references] = useState();
  const [picked, pick] = useState(-1);
  const [displayed, setDisplayed] = useState("");
  const [cell, position] = useState(null);
  const [selection, setSelection] = useState([]);
  useLayoutEffect(() => setSelection([]), [session]);
  const [menu, settings] = useState(false);
  const settingsButton = useRef(null);
  const [notice, notify] = useState("");
  const [revision, refresh] = useState(0);
  const dialog = useRef(null);
  const breadcrumb = useRef(null);
  useLayoutEffect(() => {
    breadcrumb.current.scrollLeft = breadcrumb.current.scrollWidth;
  }, [data]);
  const [composition, noteComposition] = useState("Ready");
  const [hint, setHint] = useState("");
  useEffect(() => {
    let live = true;
    const request = "workspace-" + crypto.randomUUID();
    fail("");
    setSource(undefined);
    navigate([{ depth: 0 }]);
    invoke("link_index", { session, request }).then(index => {
      const graph = snapshot(index);
      if (live) setSource({ graph, request, vault: index.relationships?.vault, root: overview(graph).frame,
        warning: index.relationship_error || index.identity_error || graph.missing });
    }).catch(e => { if (live) fail(String(e)); });
    return () => {
      live = false;
      void invoke("cancel_index", { request });
    };
  }, [session, revision]);
  useLayoutEffect(() => {
    setData(undefined);
    pick(-1);
    if (!source) return;
    let live = true;
    async function load() {
      const { graph } = source;
      const { id, depth } = trail.at(-1);
      const { blocks, frame, count, index } = overview(graph, true, false, id, depth, depth===-1);
      const cards = [];
      for (let i=0; live && i<blocks.length; i+=8) {
        cards.push(...await Promise.all(blocks.slice(i,i+8).map(b => preview(session, graph.nodes.get(b.id), index===-1 ? b.children : b.hidden))));
      }
      if (live) setData({ ...source, cards, blocks, frame, trail, count, index });
    }
    load().catch(e => { if (live) fail(String(e)); });
    return () => { live = false; };
  }, [session, source, trail]);
  useLayoutEffect(() => () => { void place(null, true); }, [session]);
  const showRefs = refs ?? true;
  const placement = useMemo(() => data && placementInputs(data.graph, data.frame, data.index, layout.weights), [data, layout]);
  const view = useMemo(() => {
    if (!data) return;
    const { graph, cards, request } = data;
    const links = overview(graph, aggregate, showRefs, data.frame, data.index,data.index===-1).links.filter(b => !excluded.includes(b.kind));
    const {layers, affinities, guides} = placement;
    const context = contextInputs(graph, data.frame, data.index, contextKeys ?? [], data.trail.length > 1);
    const rolled = links.map(b => b.members.some(e=>e.from!==b.from || e.to!==b.to));
    const path = data.trail.flatMap(({ id, depth }) => [
      id === undefined ? request : "group:" + id, ...(depth===-1 ? ["all"] : Array(depth).fill("next"))
    ]);
    const plane = {
      session, path, layers, affinities, vault: data.vault,
      hints: { ...context, guides, rolled, contextual, gap:layout.gap },
      view: JSON.stringify([data.frame ?? null, data.index]),
      key: JSON.stringify([path, aggregate, showRefs, excluded, contextual, contextKeys, layout]),
      blocks: cards.map((c,i) => ({...c, parent:data.blocks[i].parent,
        layer: layers.length ? data.blocks[i].level - (data.frame ? 1 : 0) : 0})),
      links: links.map(b => ({from:b.from, to:b.to, kind:b.kind,
        label:b.kind.replaceAll("_"," ") + " ×" + b.members.length})),
    };
    return { links, plane };
  }, [data, aggregate, showRefs, excluded, session, contextual, contextKeys, layout, placement]);
  useLayoutEffect(() => {
    // Keep the review list synchronized even if refresh removed the last block.
    if (active && view && !view.plane.blocks.length) {
      void place(null, false, view.plane).catch(e => fail(String(e)));
    }
  }, [active, view]);
  useEffect(() => {
    if (!active || !view) return;
    let live = true, timer;
    async function sync() {
      try {
        const [id, , key, ids, location, message] = JSON.parse(await probe("inspect"));
        if (live && key === view.plane.key) {
          setDisplayed(key);
          pick(id ?? -1);
          position(old => old && location && old.pinned === location.pinned && old.center.every((v,i) => v === location.center[i]) ? old : location);
          notify(message);
          setSelection(old => old.length === ids.length && ids.every((v,i) => old[i] === v) ? old : ids);
        }
      } catch (e) { if (live) fail(String(e)); }
      if (live) timer = setTimeout(sync, 100);
    }
    sync();
    return () => { live = false; clearTimeout(timer); };
  }, [active, view]);
  async function recreate() {
    setHint("Recovering device...");
    try {
      await probe("reset");
      await waitForRecovery(probe);
      setHint("");
    } catch (e) { setHint(String(e)); }
  }
  async function showModal() {
    noteComposition("Ready");
    setModal(true);
    await place(null);
    dialog.current?.showModal();
  }
  const node = id => data.graph.nodes.get(id);
  const note = id => <button className="quiet" disabled={busy} title={node(id).path}
    onClick={() => open(node(id).path, node(id).nodeId)}>{title(node(id))}</button>;
  const card = data?.cards[picked];
  const edge = view?.links[picked - data?.cards.length];
  const visible = new Set(data?.cards.map(c => c.id));
  const chosen = new Set(selection);
  const hidden = selection.filter(id => !visible.has(id)).length;
  return <div className="gpu-trial">
    <div className="tools">
      {data?.trail.length > 1 && <button onClick={() => navigate(trail.slice(0,-1))}>Back</button>}
      <nav ref={breadcrumb} aria-label="Group path">
        {data?.root ? note(data.root) : <b>Project graph</b>}
        {data?.trail.slice(1).map(({ id }) => <React.Fragment key={id}> › {note(id)}</React.Fragment>)}
      </nav>
      {data?.count > 0 && <select aria-label="Visible layer" value={data.index} disabled={data.count===1}
        onChange={e => step(Number(e.target.value))}>
        {data.count>1 && <option value="-1">All layers</option>}
        {Array.from({length:data.count},(_,i) => <option key={i} value={i}>Layer {i+1} of {data.count}</option>)}
      </select>}
      <button ref={settingsButton} aria-expanded={menu} aria-label="Graph settings" onClick={() => settings(!menu)}>Settings</button>
    </div>
    {error ? <p role="alert">{error} <button onClick={() => refresh(v => v+1)}>Retry</button></p> : !view ? <p>Reading overview...</p> : !data.cards.length ? <p>No Markdown notes in this vault. <button onClick={() => refresh(v => v+1)}>Reindex</button></p> : <>
      <div hidden={!menu} className="actions" onKeyDown={e => {
        if (e.key === "Escape") { settings(false); settingsButton.current.focus(); }
      }}>
        <span>{data.cards.length} blocks · {view.links.length} links</span>
        <button onClick={() => probe("fit")}>Fit</button>
        <button onClick={() => probe("out")}>Zoom out</button>
        <button onClick={() => probe("in")}>Zoom in</button>
        <button onClick={() => probe("reset-layout")}>Reflow unpinned</button>
        <button onClick={() => refresh(v => v+1)}>Reindex</button>
        <label><input type="checkbox" checked={aggregate} onChange={e => rollup(e.target.checked)}/>Roll up</label>
        <label><input type="checkbox" checked={showRefs} onChange={e => references(e.target.checked)}/>References</label>
        {["requires","depends_on","constrains",...(data.index===-1?["contains"]:[])].map(kind => <label key={kind}>
          <input type="checkbox" checked={!excluded.includes(kind)}
            onChange={e => exclude(old => e.target.checked ? old.filter(k => k!==kind) : [...old,kind])}/>
          {kind.replaceAll("_"," ")}
        </label>)}
        <label title="Highlight selected and scoped notes, their direct neighbors and second-hop links. Violet lines roll up hidden connections."><input type="checkbox" checked={contextual} onChange={e=>setContextual(e.target.checked)}/>Context emphasis</label>
        <details className="layout-settings">
          <summary>Layout</summary>
          <form onSubmit={e=>{
            e.preventDefault();
            const fields = new FormData(e.currentTarget);
            configure({gap:Number(fields.get("gap")), weights:Object.fromEntries(
              Object.keys(weights).map(k=>[k,Number(fields.get(k))]))});
          }}>
            <label>Minimum gap <input type="number" name="gap" min="32" max="180" required defaultValue={layout.gap}/></label>
            {Object.entries(layout.weights).map(([kind,value])=><label key={kind}>
              {kind.replaceAll("_"," ")} weight <input type="number" name={kind} min="0" max="5" step="0.05" required defaultValue={value}/>
            </label>)}
            <button>Apply layout settings</button>
            <small>Session settings. Increasing the gap can move overlapping notes. Use Reflow unpinned to apply new weights to existing positions.</small>
          </form>
        </details>
        <button className="quiet" title="Up and Down inspect. Space toggles a block. Tab returns to the workspace." onClick={() => probe("keyboard").then(
          () => setHint(""), e => setHint(String(e))
        )}>Keyboard</button>
        <button className="quiet" onClick={showModal}>Diagnostics</button>
        <small>Right-drag to orbit · Fit frames the current view · Shift + wheel to change layers · Wheel to zoom · Drag space to pan · Drag notes to move · Esc cancels a move. Hover to pan with WASD. Click the graph to keep keyboard focus when the pointer leaves. Keyboard mode uses 1/2/3 for top, angle or side, ↑ ↓ to inspect, Space to select, + − to zoom, F to fit and Tab to return.</small>
      <select aria-label="Inspect graph" disabled={displayed !== view.plane.key} value={picked}
        onChange={e => probe("inspect-item " + JSON.stringify([view.plane.key, Number(e.target.value)]))}>
        <option value="-1">Inspect a block or connection</option>
        {data.cards.map((c,i) => <option key={c.id} value={i}>{chosen.has(c.id) ? "Selected · " : ""}{node(c.id).path}</option>)}
        {view.links.map((b,i) => <option key={i} value={data.cards.length+i}>
          {title(node(b.from))} → {view.plane.links[i].label} → {title(node(b.to))}{view.plane.hints.rolled[i] ? " · Rolled up" : ""}
        </option>)}
      </select>
      </div>
      {(hint || notice || !!data.warning) && <small role="status">{hint || notice || "Some bindings or relationships are unavailable"}</small>}
      <Viewport active={active && !modal} plane={view.plane}/>
      {card && <div className="inspection">
        <button onClick={() => probe("select -1")}>Dismiss</button>
        <button onClick={() => probe("read")}>Zoom to note</button>
        <button aria-pressed={chosen.has(card.id)} onClick={() => probe("toggle-id " + card.id)}>
          {chosen.has(card.id) ? "Deselect" : "Select"}
        </button>
        {data.blocks[picked].children > 0 && <button onClick={() => navigate([...trail, { id: card.id, depth: 0 }])}>Enter group</button>}
        {cell && <Placement cell={cell} scene={view.plane.key} id={card.id}/>}
        {note(card.id)} · {card.detail} · {card.summary}
      </div>}
      {edge && <div className="inspection"><button onClick={() => probe("select -1")}>Dismiss</button><strong>{view.plane.hints.rolled[picked-data.cards.length] ? "Rolled up" : "Direct"} · {edge.members.length}</strong>{edge.members.map(e => <div key={e.id}>
        {note(e.from)} {e.kind.replaceAll("_"," ")} {note(e.to)} <code>{e.id}</code>
      </div>)}</div>}
    </>}
    {view && !!selection.length && <details className="selection">
        <summary><span aria-live="polite">{selection.length} selected · {hidden} hidden</span></summary>
        <p>Ctrl-click or Space toggles a block. Ctrl-drag from empty space to add blocks.</p>
        {!!selection.length && <button onClick={() => probe("clear-selection")}>Clear selection</button>}
        {selection.map(id => <div key={id}>
          <button className="quiet" aria-label={"Remove " + (node(id)?.path ?? id)} onClick={() => probe("remove-id " + id)}>Remove</button>
          {node(id) ? (visible.has(id) ? "Visible" : "Hidden") : "Unavailable"} · {node(id)?.path ?? id}
        </div>)}
    </details>}
    <dialog ref={dialog} onClose={() => {
        dialog.current.querySelector("input").value = "";
        setModal(false);
      }}>
        <p>Type here to check keyboard focus.</p>
        <input aria-label="Focus test" autoFocus autoComplete="off"
          onCompositionStart={() => noteComposition("Composing")}
          onCompositionEnd={() => noteComposition("Composition ended")} />
        <output>{composition}</output>
        <button onClick={() => dialog.current.close()}>Return to graph</button>

        <button onClick={() => probe("dialog")}>Native dialog</button>
        <button onClick={() => { dialog.current.close(); void recreate(); }}>Recreate device</button>
    </dialog>
  </div>;
}

createRoot(document.getElementById("root")).render(<App graph={WorkspaceGraph} />);
if (await invoke("smoke")) {
  const { run } = await import("./workspace-smoke");
  try {
    await run(probe);
    await probe("pass");
  } catch (e) {
    console.error(e);
    await probe("failure " + String(e));
    await probe("fail");
  }
}
