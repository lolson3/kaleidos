import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

export type Scope = { selected: string[]; excluded: string[]; budget: number };
type Source = {
  path: string;
  reason: string;
  omitted: string | null;
  excerpt: { path: string; text: string; truncated: boolean } | null;
};
type Preview = { sources: Source[]; bytes: number; budget: number; payload: string };
type Props = {
  session: number;
  tabs: string[];
  locations: Record<string, string>;
  labels: Record<string, string>;
  scope: Scope;
  update: (scope: Scope) => void;
  close: () => void;
};

export function ContextInspector({ session, tabs, labels, locations, scope, update, close }: Props) {
  const [revision, refresh] = useState(0);
  const [result, setResult] = useState<Preview>();
  const [error, setError] = useState("");
  useEffect(() => {
    let active = true;
    setResult(undefined);
    setError("");
    const selected = scope.selected.map(key => locations[key] ? { node_id: key } : key);
    invoke<Preview>("preview_context", { session, ...scope, selected }).then(data => {
      if (active) setResult(data);
    }, cause => {
      if (active) setError(typeof cause === "string" ? cause : "Unable to preview these notes.");
    });
    return () => { active = false; };
  }, [session, scope, revision, locations]);

  const included = result?.sources.filter(source => source.excerpt).length ?? 0;
  const suggested = new Set(result?.sources.filter(source => source.reason !== "Selected note")
    .map(source => source.path.toLowerCase()));
  return <div className="context-panel">
    <div className="tools">
      <h2>Context inspector</h2>
      <div className="actions">
        <button className="quiet" onClick={() => refresh(revision + 1)}>Refresh preview</button>
        <button onClick={close}>Done</button>
      </div>
    </div>
    <p className="local-only">Local preview · No data sent</p>
    <div className="tools">
      <strong>Open notes</strong>
      <label>Budget <select value={scope.budget}
        onChange={event => update({ ...scope, budget: Number(event.target.value) })}>
        {[1, 4, 8, 16, 32, 64].map(size => <option key={size} value={size * 1024}>{size} KiB</option>)}
      </select></label>
    </div>
    <p>Choose saved notes to include. Entry files and folder instructions appear below when available.</p>
    <div className="context-choices">
      {tabs.length ? tabs.map(key => {
        const path = locations[key] ?? key;
        const automatic = suggested.has(path.toLowerCase());
        const other = (p: string) => p.toLowerCase() !== path.toLowerCase();
        const checked = automatic ? scope.excluded.every(other) : scope.selected.includes(key);
        return <label key={key}>
        <input type="checkbox" checked={checked}
          disabled={!automatic && !checked && scope.selected.length >= 16}
          onChange={event => {
            const selected = scope.selected.filter(item => item !== key);
            const excluded = scope.excluded.filter(other);
            if (event.target.checked && !automatic) selected.push(key);
            if (!event.target.checked && automatic) excluded.push(path);
            update({ ...scope, selected, excluded });
          }} />
        {labels[key]}
      </label>;
      }) : <p>Open a note from the sidebar to add it here.</p>}
    </div>
    {error ? <p role="alert">{error}</p> : !result ? <p role="status">Reading selected files…</p> : <>
      <div className="tools">
        <strong>{included} included · {result.sources.length - included} omitted</strong>
        <small>{result.bytes.toLocaleString()} / {result.budget.toLocaleString()} bytes</small>
      </div>
      <progress aria-label="Context budget used" max={result.budget} value={result.bytes} />
      {!result.sources.length && <p>No entry files or selected notes in this scope.</p>}
      {result.sources.map(source => <div className="context-source" key={source.path}>
        <div className="tools">
          <div>
            <strong>{source.path}</strong>
            <p>{source.reason}{source.omitted && " · " + source.omitted}
              {source.excerpt?.truncated && <strong className="truncated"> · Truncated</strong>}</p>
          </div>
          {source.reason !== "Selected note" && <button className="quiet"
            onClick={() => {
              const other = (p: string) => p.toLowerCase() !== source.path.toLowerCase();
              const excluded = scope.excluded.filter(other);
              if (!source.omitted) excluded.push(source.path);
              update({ ...scope, selected: scope.selected.filter(key => other(locations[key] ?? key)), excluded });
            }} disabled={!!source.omitted && source.omitted !== "Excluded"}>
            {source.omitted === "Excluded" ? "Include" : "Exclude"}
          </button>}
        </div>
        {source.excerpt && <pre>{source.excerpt.text || <em>Empty note</em>}</pre>}
      </div>)}
      <details>
        <summary>Exact context JSON</summary>
        <pre>{result.payload}</pre>
      </details>
    </>}
  </div>;
}
