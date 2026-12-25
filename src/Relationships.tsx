import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";

import { isActive, predicates, type Edge, type Predicate, type Relationships } from "./graph/model";

type Triple = Pick<Edge, "from" | "predicate" | "to">;
export type Model = {
  snapshot: Relationships;
  paths: Map<string, string>;
  update: (value: Relationships) => void;
};
type Props = {
  model: Model;
  session: number;
  node: string;
  inspect: (path: string) => void;
  busy: boolean;
};

export function RelationshipPanel({ model, session, node, inspect, busy }: Props) {
  const { snapshot, paths } = model;
  const [predicate, choose] = useState<Predicate>("requires");
  const [target, select] = useState("");
  const [editing, edit] = useState(false);
  const [review, setReview] = useState<(Triple & { id: string | null; active: boolean })>();
  const [saving, save] = useState(false);
  const [error, fail] = useState("");
  const related = snapshot.edges.filter(edge => edge.from === node || edge.to === node);
  const match = related.find(edge => edge.from === node && edge.predicate === predicate && edge.to === target);
  const locked = busy || saving;
  const action = review?.active ? review.id ? "Restore" : "Add" : "Remove";

  function propose(edge: Edge) {
    const { from, predicate, to, id } = edge;
    setReview({ from, predicate, to, id, active: !isActive(edge) });
    fail("");
  }

  async function apply() {
    if (!review || locked) return;
    save(true);
    fail("");
    try {
      const change = { ...review, vault: snapshot.vault, revision: snapshot.revision ?? null,
        from_path: paths.get(review.from), to_path: paths.get(review.to) };
      const updated = await invoke<Relationships>("change_relationship", { session, change });
      model.update(updated);
      edit(false);
      select("");
      setReview(undefined);
    } catch (cause) {
      fail(typeof cause === "string" ? cause : "Cannot change this relationship. Rebuild and try again.");
    } finally {
      save(false);
    }
  }

  return <div className="relations">
    <h3>Relationships</h3>
    {review ? <div className="edge-review">
      <b>{action} relationship?</b>
      <p>{paths.get(review.from)} <b>{predicates[review.predicate][0]}</b> {paths.get(review.to)}</p>
      <div className="actions">
        <button disabled={locked} onClick={apply}>Confirm {action.toLowerCase()}</button>
        <button disabled={locked} className="quiet" onClick={() => { setReview(undefined); fail(""); }}>Cancel</button>
      </div>
    </div> : <>
      {related.map(edge => {
        const outgoing = edge.from === node;
        const path = paths.get(outgoing ? edge.to : edge.from);
        const active = isActive(edge);
        const label = (active ? "" : "Removed · ") + predicates[edge.predicate][outgoing ? 0 : 1];
        return <div className="relation" key={edge.id}>
          <button className="entry" disabled={!path || locked} aria-label={label + " " + (path ?? "Disconnected node")}
            onClick={() => path && inspect(path)}>
            <span>{outgoing ? "→" : "←"} {label}</span>
            {path ?? "Disconnected node"}
          </button>
          <details>
            <summary>History · {edge.changes.length}</summary>
            {edge.changes.slice().reverse().map((r, i) => <p key={r.id}>
              {r.active ? i === edge.changes.length - 1 ? "Added" : "Restored" : "Removed"}
              {" · "}{r.actor} · {new Date(r.timestamp).toLocaleString()}
            </p>)}
          </details>
          <button className="quiet" disabled={!path || locked} onClick={() => propose(edge)}>
            {active ? "Remove" : "Restore"}
          </button>
        </div>;
      })}
      {paths.size < 2 ? <p>Assign Node IDs to two notes and rebuild the graph to connect them.</p> :
        !editing ? <button disabled={locked} className="quiet" onClick={() => edit(true)}>+ Add relationship</button> :
        <form onSubmit={event => {
          event.preventDefault();
          if (!target || match || locked) return;
          setReview({ from: node, predicate, to: target, active: true, id: null });
        }}>
          <label>Relationship
            <select value={predicate} onChange={e => choose(e.target.value as Predicate)}>
              {Object.entries(predicates).map(([key, names]) => <option key={key} value={key}>{names[0]}</option>)}
            </select>
          </label>
          <label>Target note
            <select value={target} onChange={e => select(e.target.value)}>
              <option value="">Choose a tracked note</option>
              {Array.from(paths, ([id, path]) => id !== node && <option key={id} value={id}>{path}</option>)}
            </select>
          </label>
          {match && <p>{isActive(match) ? "Already connected." : "Restore the removed relationship above."}</p>}
          <div className="actions">
            <button disabled={locked || !target || !!match}>Review</button>
            <button type="button" className="quiet" onClick={() => edit(false)}>Cancel</button>
          </div>
        </form>}
    </>}
    {error && <p role="alert">{error}</p>}
  </div>;
}
