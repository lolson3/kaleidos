import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { RelationshipPanel, type Model } from "./Relationships";

export type Card = {
  path: string;
  node_id: string | null;
  title: string;
  excerpt: string;
  frontmatter: string;
};

type Props = {
  model?: Model;
  session: number;
  path: string;
  nodeId?: string;
  edges: [string, string][];
  busy: boolean;
  open: (path: string, id?: string) => void;
  inspect: (path: string) => void;
};

export function NodeCard({ session, path, nodeId, edges, busy, open, inspect, model }: Props) {
  const [card, setCard] = useState<Card>();
  const [error, setError] = useState("");
  const [revision, refresh] = useState(0);
  useEffect(() => {
    let active = true;
    setCard(undefined);
    setError("");
    invoke<Card>("node_card", { session, path, nodeId: nodeId ?? null }).then(data => {
      if (active) setCard(data);
    }, reason => {
      if (active) setError(typeof reason === "string" ? reason : "Cannot read this note.");
    });
    return () => { active = false; };
  }, [session, path, nodeId, revision]);

  function connections(label: string, incoming: boolean) {
    const related = edges.filter(([a, b]) => (incoming ? b : a) === path)
      .map(([a, b]) => incoming ? a : b);
    return <details>
      <summary>{label} · {related.length}</summary>
      {!related.length && <p>No links in this direction.</p>}
      {related.map(other => <button className="entry" key={other} disabled={busy || other === path}
        onClick={() => inspect(other)}>{incoming ? "←" : "→"} {other}</button>)}
    </details>;
  }

  return <aside className="node-card" aria-label="Node card">
    <div className="tools">
      <small>{card?.node_id ? "TRACKED NOTE" : "MARKDOWN"}</small>
      <button className="quiet" onClick={() => inspect("")}>Dismiss</button>
    </div>
    {error ? <p role="alert">{error}</p> : !card ? <p role="status">Reading saved note…</p> : <>
      <h2>{card.title}</h2>
      <p className="card-path">{card.path}</p>
      {card.path !== path && <p>Moved since the snapshot. Rebuild to update links.</p>}
      <p className="excerpt">{card.excerpt || "No paragraph to preview."}</p>
      {card.frontmatter && <details>
        <summary>Frontmatter</summary>
        <pre>{card.frontmatter}</pre>
      </details>}
      {card.node_id && <details>
        <summary>Node ID</summary>
        <code>{card.node_id}</code>
      </details>}
      <div className="actions">
        <button disabled={busy} onClick={() => open(card.path, card.node_id ?? undefined)}>Open note</button>
        <button className="quiet" disabled={busy} onClick={() => refresh(value => value + 1)}>Refresh card</button>
      </div>
      {card.node_id && card.node_id === nodeId && card.path === path && model
        ? <RelationshipPanel session={session} model={model} node={card.node_id} inspect={inspect} busy={busy} />
        : <p className="card-path">{card.node_id ? "Rebuild to check relationships." : "Assign a Node ID and rebuild to add relationships."}</p>}
      <h3>Markdown links</h3>
      {connections("Incoming", true)}
      {connections("Outgoing", false)}
    </>}
    {error && <button className="quiet" disabled={busy} onClick={() => refresh(value => value + 1)}>Refresh card</button>}
  </aside>;
}
