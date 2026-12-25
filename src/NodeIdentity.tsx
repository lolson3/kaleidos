import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

type Binding = { id: string; path: string; evidence: string };
type Status = {
  vault: string | null;
  current: string | null;
  revision: string | null;
  evidence: string;
  unresolved: Binding[];
};

type Props = {
  session: number;
  path: string;
  original: string;
  busy: boolean;
  close: () => void;
  run: (action: () => Promise<void>) => Promise<void>;
  adopted: (id: string) => void;
};

export function NodeIdentity({ session, path, original, busy, close, run, adopted }: Props) {
  const [status, setStatus] = useState<Status>();
  const [error, setError] = useState("");
  const [chosen, choose] = useState<Binding>();
  useEffect(() => {
    let active = true;
    setStatus(undefined);
    setError("");
    choose(undefined);
    invoke<Status>("node_identity", { session, path, original, assignment: null }).then(
      data => { if (active) setStatus(data); },
      reason => { if (active) setError(typeof reason === "string" ? reason : "Cannot read node IDs."); }
    );
    return () => { active = false; };
  }, [session, path, original]);

  function assign(reconnect: string | null) {
    if (!status) return;
    const { revision, evidence } = status;
    void run(async () => {
      const next = await invoke<Status>("node_identity", {
        session, path, original, assignment: { revision, evidence, reconnect },
      });
      setStatus(next);
      if (next.current) adopted(next.current);
      choose(undefined);
    });
  }

  return <div className="history">
    <div className="tools">
      <h2>Node ID</h2>
      <button disabled={busy} onClick={close}>Done</button>
    </div>
    <strong>{path}</strong>
    {error ? <p role="alert">{error}</p> : !status ? <p role="status">Checking bindings…</p> : <>
      {status.vault && <p>Vault · <code>{status.vault}</code></p>}
      {status.current ? <>
        <p>Node · <code>{status.current}</code></p>
        <p>Future saves follow this ID. Earlier path-based versions remain in Activity.</p>
      </> : <>
        <p>IDs are stored in .kaleidos/identity.json. Your Markdown stays unchanged.</p>
        {chosen ? <>
          <p>Reconnect <strong>{chosen.path}</strong> to <strong>{path}</strong>? This moves the ID and its recorded history to this note.</p>
          <code>{chosen.id}</code>
          <div className="actions">
            <button disabled={busy} onClick={() => assign(chosen.id)}>Confirm reconnection</button>
            <button className="quiet" disabled={busy} onClick={() => choose(undefined)}>Cancel</button>
          </div>
        </> : <>
          {status.unresolved.length > 0 && <>
            <p>Moved or replaced a note? Choose its previous binding to keep its ID.</p>
            {status.unresolved.map(item => <button key={item.id} className="revision" disabled={busy}
              onClick={() => choose(item)}><span>Reconnect {item.path}<small>{item.id}</small></span></button>)}
          </>}
          {!status.unresolved.some(item => item.path.toLowerCase() === path.toLowerCase() || item.evidence === status.evidence)
            ? <div><button disabled={busy} onClick={() => assign(null)}>Assign new ID</button></div>
            : <p>If this is a replacement, reconnect the original note at its new location first.</p>}
        </>}
      </>}
    </>}
  </div>;
}
