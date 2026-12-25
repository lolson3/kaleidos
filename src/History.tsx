import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Revision = {
  node_id?: string | null;
  id: string;
  timestamp: number;
  operation: "Create" | "Edit" | "Restore";
  origin: string;
  path: string;
  before: string | null;
  after: string;
  restored_from: string | null;
  pending: boolean;
  gap: boolean;
};
type Timeline = { records: Revision[]; damaged: number };
type Detail = { target?: string | null; before: string | null; after: string | null; current: string | null; diff: string | null };
export type RestoreRequest = Pick<Revision, "id" | "path" | "pending"> & {
  expected: string | null;
  snapshot: string;
};
type Props = {
  session: number;
  path: string | null;
  busy: boolean;
  close: () => void;
  restore: (request: RestoreRequest, text: string) => Promise<void>;
};

function message(error: unknown) {
  return typeof error === "string" ? error : "Could not read history.";
}

export function History({ session, path, busy, close, restore }: Props) {
  const [timeline, setTimeline] = useState<Timeline>();
  const [selected, select] = useState<Revision>();
  const [error, setError] = useState("");
  const [refresh, reload] = useState(0);

  useEffect(() => {
    let active = true;
    setError("");
    setTimeline(undefined);
    invoke<Timeline>("list_history", { session, path }).then(data => {
      if (active) setTimeline(data);
    }, cause => { if (active) setError(message(cause)); });
    return () => { active = false; };
  }, [session, path, refresh]);

  return <div className="history">
    <div className="tools">
      <h2>{path ? "Note history" : "Vault activity"}</h2>
      <div className="actions">
        {selected && <button disabled={busy} className="quiet" onClick={() => select(undefined)}>All changes</button>}
        <button disabled={busy} className="quiet" onClick={() => {
          select(undefined);
          reload(refresh + 1);
        }}>Refresh history</button>
        <button disabled={busy} onClick={close}>Done</button>
      </div>
    </div>
    {error ? <p role="alert">{error}</p> : !timeline ? <p role="status">Reading history…</p> : <>
      {timeline.damaged > 0 && <p role="alert">Unreadable history records skipped · {timeline.damaged}</p>}
      {selected ? <RevisionView key={selected.id} row={selected} session={session} busy={busy}
        latest={timeline.records.find(r => !r.pending && (selected.node_id
          ? r.node_id === selected.node_id : !r.node_id && r.path === selected.path))?.after}
        restore={async (request, text) => {
          await restore(request, text);
          select(undefined);
          reload(refresh + 1);
        }} /> : <>
        <p>{path ?? "All notes"} · Newest first</p>
        {!timeline.records.length && <p>No recorded changes yet. Save a note to start its history.</p>}
        {timeline.records.map(row => <button key={row.id} className="revision" disabled={busy}
          onClick={() => select(row)}>
          <span><strong>{row.operation} · {row.path}</strong>
            <small>{row.origin} · {new Date(row.timestamp).toLocaleString()}</small>
            {row.gap && <small>External or unknown change before this save</small>}
            {row.pending && <small className="unconfirmed">Interrupted · Publication unconfirmed</small>}
          </span>
          <span aria-hidden="true">›</span>
        </button>)}
      </>}
    </>}
  </div>;
}

type RevisionProps = Pick<Props, "session" | "busy" | "restore"> & { row: Revision; latest?: string };

function RevisionView({ session, busy, row, latest, restore }: RevisionProps) {
  const [detail, setDetail] = useState<Detail>();
  const [error, setError] = useState("");
  const [mode, setMode] = useState<"diff" | "before" | "after">("diff");
  const [confirm, setConfirm] = useState(false);

  useEffect(() => {
    let active = true;
    invoke<Detail>("read_revision", { session, id: row.id, pending: row.pending }).then(data => {
      if (active) setDetail(data);
    }, cause => { if (active) setError(message(cause)); });
    return () => { active = false; };
  }, [session, row]);

  const key = mode === "before" ? row.before : row.after;
  const target = detail?.target ?? row.path;
  const text = mode === "before" ? detail?.before : detail?.after;
  const incomplete = detail && (detail.after === null || (row.before && detail.before === null));
  return <>
    <div>
      <strong>{row.operation} · {row.path}</strong>
      <p>{row.origin} · {new Date(row.timestamp).toLocaleString()}</p>
      {row.restored_from && <small>From change {row.restored_from}</small>}
      {row.pending && <p role="alert">Interrupted save. The after version may never have reached disk.</p>}
      {row.gap && <p>External or unknown change before this save.</p>}
    </div>
    {error && <p role="alert">{error}</p>}
    {!detail && !error && <p role="status">Reading versions…</p>}
    {detail && <>
      {target !== row.path && <p>Current location · {target}</p>}
      {detail.target === null ? <p role="alert">No verified restore destination. Check Node ID or copy the snapshot manually.</p>
        : detail.current === null ? <p role="alert">The note is missing. Restoring will recreate it.</p>
        : latest && latest !== detail.current && <p role="alert">The disk version differs from the last recorded save. The source of the change is unknown.</p>}
      <div className="actions">
        {(["diff", "before", "after"] as const).map(value =>
          <button key={value} disabled={busy || (value !== "diff" && detail[value] === null)}
            className={mode === value ? "" : "quiet"} aria-pressed={mode === value}
            onClick={() => { setMode(value); setConfirm(false); }}>
            {{ diff: "Changes", before: "Before", after: "After" }[value]}
          </button>)}
      </div>
      {mode === "diff" ? incomplete ? <p role="alert">One snapshot is unavailable or damaged. You can still open the intact version.</p> : <Diff text={detail.diff} /> :
        <pre className="snapshot">{text === "" ? <em>Empty note</em> : text}</pre>}
      {detail.target === null ? null : mode === "diff" ? <p>Select a version to review it for restoration.</p> :
        key === detail.current ? <p>This version is on disk.</p> :
        confirm ? <div className="restore">
          <p>Restore the displayed version of <strong>{target}</strong>? This adds a new revision and keeps the existing history.</p>
          <div className="actions">
            <button disabled={busy} onClick={async () => {
              if (!key || text == null) return;
              try {
                await restore({ id: row.id, path: target, pending: row.pending, snapshot: key, expected: detail.current }, text);
              } catch (cause) {
                setError(message(cause));
                setConfirm(false);
              }
            }}>Confirm restore</button>
            <button disabled={busy} className="quiet" onClick={() => setConfirm(false)}>Cancel</button>
          </div>
        </div> : <div><button disabled={busy || !!error} onClick={() => setConfirm(true)}>Restore this version</button></div>}
    </>}
  </>;
}

function Diff({ text }: { text: string | null }) {
  if (text === null) return <p>Too large for an inline diff. Open the individual versions to inspect them.</p>;
  if (!text) return <p>No text differences.</p>;
  return <pre className="snapshot" aria-label="Line differences">{text.split("\n").map((line, i) =>
    <span key={i} className={line.startsWith("+") ? "added" : line.startsWith("-") ? "removed" : ""}>
      {line + "\n"}
    </span>)}</pre>;
}
