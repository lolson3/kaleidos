import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { Editor, Preview, type Note } from "./Editor";
import { Graph } from "./Graph";
import { NodeIdentity } from "./NodeIdentity";
import { History, type RestoreRequest } from "./History";
import { ContextInspector, type Scope } from "./ContextInspector";

const interrupted = "Note saved. Its history record or node binding is unconfirmed. Check Activity and Node ID before making more changes.";

type Entry = { name: string; folder: boolean };
type Listing = { session: number; name: string; entries: Entry[] };
type OpenNote = Note & { node_id?: string | null };
type Destination = OpenNote & { folders: string[]; entries: Entry[] };
type DocumentRead = string | { text: string; node_id: string };

function asNote(name: string, result: DocumentRead): OpenNote {
  return typeof result === "string" ? { name, text: result } : { name, ...result };
}

// A valid path ends in .md, so a UUID can be used directly as a distinct tab key.
function bindKey(keys: string[], path: string, id: string) {
  if (keys.includes(id)) return keys.filter(key => key !== path);
  return keys.map(key => key === path ? id : key);
}

export function VaultBrowser({ logo, graph: WorkspaceGraph = Graph }: { logo: ReactNode; graph?: typeof Graph }) {
  const [vault, setVault] = useState<Listing | null>(null);
  const [folders, setFolders] = useState<string[]>([]);
  const [note, setNote] = useState<OpenNote | null>(null);
  const [editing, setEditing] = useState<"new" | "edit" | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [warning, setWarning] = useState("");
  const [view, setView] = useState<"graph" | "backlinks" | "history" | "activity" | "context" | "identity" | null>(null);
  const [scope, setScope] = useState<Scope | null>(null);
  const [tabs, setTabs] = useState<string[]>([]);
  const [locations, setLocations] = useState<Record<string, string>>({});
  const [graphCenter, setGraphCenter] = useState<string | null>(null);
  const strip = useRef<HTMLDivElement>(null);
  const current = note ? [...folders, note.name].join("/") : "";
  const currentKey = note?.node_id ?? current;
  const selected = view === "graph" ? "graph" : currentKey;
  const active = vault?.session;

  useEffect(() => {
    strip.current?.querySelector('[aria-selected="true"]')?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  }, [selected]);

  useEffect(() => {
    setWarning("");
    if (active === undefined || busy) return;
    let cancelled = false;
    let timer: number;
    async function poll() {
      const args = { session: active, folders };
      try {
        const items = await invoke<Entry[]>("list_folder", args);
        if (cancelled) return;
        setVault(previous => {
          if (!previous || previous.session !== active) return previous;
          const unchanged = previous.entries.length === items.length && items.every((item, index) =>
            item.name === previous.entries[index].name && item.folder === previous.entries[index].folder);
          return unchanged ? previous : { ...previous, entries: items };
        });
        if (note && editing !== "new") {
          const result = await invoke<DocumentRead>("read_note", { ...args, name: note.name,
            ...(note.node_id && { nodeId: note.node_id }) });
          if (cancelled) return;
          const next = asNote(note.name, result);
          if (next.text !== note.text || (next.node_id ?? null) !== (note.node_id ?? null)) {
            if (editing) {
              setWarning("The note changed on disk. Save a copy to keep your draft.");
              return;
            }
            if (next.node_id) bind(current, next.node_id);
            setNote(next);
          }
        }
        setWarning("");
      } catch {
        if (!cancelled) setWarning(editing
          ? "Cannot verify the folder or note on disk. Keep your draft or save a copy."
          : note?.node_id ? "Cannot verify this node. Reopen its tab or reconnect the moved file in Node ID."
          : "Folder or note unavailable. Displayed content may be out of date.");
      } finally {
        if (!cancelled) timer = window.setTimeout(poll, 3000);
      }
    }
    timer = window.setTimeout(poll, 3000);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [active, busy, folders, note, editing]);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await action();
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "Couldn’t access this vault.");
    } finally {
      setBusy(false);
    }
  }

  function changeVault(listing: Listing | null) {
    setScope(null);
    setTabs([]);
    setLocations({});
    setGraphCenter(null);
    setView(null);
    setVault(listing);
    setFolders([]);
    setNote(null);
  }

  function bind(path: string, id: string) {
    setLocations(previous => ({ ...previous, [id]: path }));
    setTabs(previous => {
      const keys = bindKey(previous, path, id);
      return keys.includes(id) ? keys : [...keys, id];
    });
    setScope(previous => previous && { ...previous, selected: bindKey(previous.selected, path, id) });
  }

  function showNote(next: OpenNote, path: string[]) {
    const key = [...path, next.name].join("/");
    if (next.node_id) bind(key, next.node_id);
    else setTabs(previous => previous.includes(key) ? previous : [...previous, key]);
    setFolders(path);
    setNote(next);
    setView(null);
  }

  const open = () => run(async () => {
    const selected = await invoke<Listing | null>("open_vault");
    if (selected) changeVault(selected);
  });

  const alert = error && <p role="alert">{error}</p>;
  if (!vault) {
    return (
      <main className="welcome">
        {logo}
        <h1>Kaleidos</h1>
        <p>No vault open</p>
        <button disabled={busy} onClick={open}>Open vault</button>
        {alert}
      </main>
    );
  }

  const { session, name, entries } = vault;
  const locked = busy || !!editing;
  async function save(saved: Note, original: string | null) {
    const id = original !== null ? note?.node_id : null;
    const confirmed = await invoke<boolean>("save_note", { session, folders, ...saved, original,
      ...(id && { nodeId: id }) });
    if (confirmed === false) setError(interrupted);
    if (original === null) {
      setVault(previous => {
        if (!previous || previous.entries.some(item => item.name === saved.name)) return previous;
        const updated = [...previous.entries, { name: saved.name, folder: false }];
        updated.sort((a, b) => Number(b.folder) - Number(a.folder) || a.name.localeCompare(b.name));
        return { ...previous, entries: updated };
      });
    }
    showNote({ ...saved, node_id: id }, folders);
    setEditing(null);
  }
  async function restore(request: RestoreRequest, text: string) {
    setBusy(true);
    setError("");
    try {
      const confirmed = await invoke<boolean>("restore_revision", { session, request });
      if (!confirmed) setError(interrupted);
      if (request.path === current && note) setNote({ ...note, text });
    } finally {
      setBusy(false);
    }
  }
  const browse = (path: string[]) => run(async () => {
    const items = await invoke<Entry[]>("list_folder", { session, folders: path });
    setVault({ session, name, entries: items });
    setFolders(path);
    setNote(null);
    if (view !== "graph") setView(null);
  });
  const read = (file: string) => run(async () => {
    const result = await invoke<DocumentRead>("read_note", { session, folders, name: file });
    showNote(asNote(file, result), folders);
  });
  const follow = (target: string, wiki: boolean, nodeId?: string) => run(async () => {
    const result = await invoke<Destination>("follow_link", { session, folders, target, wiki,
      ...(nodeId && { nodeId }) });
    setVault({ session, name, entries: result.entries });
    showNote({ name: result.name, text: result.text, node_id: result.node_id }, result.folders);
  });
  const close = () => run(async () => {
    await invoke("close_vault");
    changeVault(null);
  });

  function openGraph() {
    setError("");
    setGraphCenter(previous => previous ?? current);
    setView("graph");
  }

  function activate(path: string) {
    setError("");
    if (path === "graph") openGraph();
    else if (locations[path]) void follow("/" + locations[path], false, path);
    else if (path === currentKey) setView(null);
    else void follow("/" + path, false);
  }

  function closeTab(path: string) {
    setError("");
    if (path === "graph") {
      setGraphCenter(null);
      if (view === "graph") setView(null);
      return;
    }
    const remaining = tabs.filter(tab => tab !== path);
    if (locations[path]) setLocations(previous => {
      const next = { ...previous };
      delete next[path];
      return next;
    });
    setScope(previous => previous && { ...previous, selected: previous.selected.filter(p => p !== path) });
    setTabs(remaining);
    if (path !== currentKey) return;
    setNote(null);
    if (graphCenter !== null) setView("graph");
    else {
      setView(null);
      const next = remaining[Math.min(tabs.indexOf(path), remaining.length - 1)];
      if (next) activate(next);
    }
  }

  const visibleTabs = graphCenter === null ? tabs : ["graph", ...tabs];
  const labels: Record<string, string> = {};
  const occupied = new Set<string>();
  const repeated = new Set<string>();
  for (const key of tabs) {
    const path = locations[key] ?? key;
    if (occupied.has(path)) repeated.add(path);
    occupied.add(path);
  }
  for (const key of tabs) {
    const path = locations[key] ?? key;
    labels[key] = repeated.has(path) ? path + " · " + (locations[key] ? key.slice(0, 8) : "file") : path;
  }
  return (
    <main className="workspace" aria-busy={busy}>
      <header>
        {logo}<strong title={name}>{name}</strong>
        <button className="quiet" aria-pressed={view === "graph"} disabled={locked}
          onClick={openGraph}>Graph</button>
        <button className="quiet" aria-pressed={view === "activity"} disabled={locked}
          onClick={() => { setError(""); setView("activity"); }}>Activity</button>
        <button disabled={locked} onClick={open}>Switch vault</button>
        <button className="quiet" disabled={locked} onClick={close}>Close vault</button>
      </header>
      <nav aria-label="Vault files">
        <div className="tools">
          <button className="quiet" disabled={locked || !folders.length}
            onClick={() => browse(folders.slice(0, -1))}>↑ Up</button>
          <button className="quiet" disabled={locked} onClick={() => browse(folders)}>Refresh</button>
        </div>
        <div className="location">{[name, ...folders].join(" / ")}</div>
        <button className="new-note" disabled={locked} onClick={() => {
          setView(null);
          setError("");
          setEditing("new");
        }}>New note</button>
        <button className="entry context-launch" disabled={locked} aria-pressed={view === "context"}
          onClick={() => {
            setError("");
            setScope(previous => previous ?? { selected: currentKey ? [currentKey] : [], excluded: [], budget: 16384 });
            setView("context");
          }}>Context inspector</button>
        {entries.length === 0 && <p>No folders or Markdown notes here.</p>}
        {entries.map(item => (
          <button key={item.name} className="entry" disabled={locked}
            aria-current={note?.name === item.name ? "page" : undefined}
            onClick={() => item.folder ? browse([...folders, item.name]) : read(item.name)}>
            <span aria-hidden="true">{item.folder ? "▸" : "#"}</span>{item.name}
          </button>
        ))}
      </nav>
      <div className="documents">
        {!!visibleTabs.length && <div className="tabs" ref={strip} role="tablist" aria-label="Open documents">
          {visibleTabs.map(path => {
            const label = path === "graph" ? "Graph" : labels[path];
            return <div className="tab" key={path}>
              <button role="tab" aria-selected={selected === path} className="quiet" title={label}
                disabled={locked} onClick={() => activate(path)}>{label}</button>
              <button className="quiet" aria-label={`Close ${label}`} disabled={locked}
                onClick={() => closeTab(path)}>×</button>
            </div>;
          })}
        </div>}
        {alert}
        {warning && <p role="alert">{warning}</p>}
        {busy && <p role="status">Loading…</p>}
        {graphCenter !== null && <section hidden={view !== "graph"} aria-label="graph">
          <WorkspaceGraph session={session} contextKeys={scope?.selected} current={graphCenter} busy={busy} backlinks={false} active={view === "graph"}
            open={(path, id) => follow("/" + path, false, id)} close={() => closeTab("graph")} />
        </section>}
        {view !== "graph" && <section aria-label={view ?? (editing ? "Note editor" : "Note preview")}
          key={view ?? editing ?? current}>
        {view === "identity" && note ? (
          <NodeIdentity session={session} path={current} original={note.text} busy={busy}
            adopted={id => {
              bind(current, id);
              setNote({ ...note, node_id: id });
            }}
            run={run} close={() => { setError(""); setView(null); }} />
        ) : view === "context" && scope ? (
          <ContextInspector session={session} tabs={tabs} labels={labels} locations={locations} scope={scope} update={setScope} close={() => setView(null)} />
        ) : view === "history" || view === "activity" ? (
          <History session={session} path={view === "history" ? current : null}
            busy={busy} restore={restore} close={() => setView(null)} />
        ) : view === "backlinks" ? (
          <Graph session={session} current={current}
            busy={busy} backlinks open={(path, id) => follow("/" + path, false, id)}
            close={() => { setError(""); setView(null); }} />
        ) : editing ? (
          <Editor note={editing === "edit" ? note : null} save={save} cancel={() => setEditing(null)} />
        ) : note ? (
          <>
            <div className="tools">
              <div className="location">{note.name}</div>
              <div className="actions">
                <button className="quiet" disabled={busy}
                  onClick={() => { setError(""); setView("identity"); }}>Node ID</button>
                <button className="quiet" disabled={busy}
                  onClick={() => { setError(""); setView("history"); }}>History</button>
                <button className="quiet" disabled={busy}
                  onClick={() => { setError(""); setView("backlinks"); }}>Backlinks</button>
                <button disabled={busy} onClick={() => { setError(""); setEditing("edit"); }}>Edit</button>
              </div>
            </div>
            <Preview text={note.text} follow={follow} busy={busy} />
          </>
        ) : !busy && !error && <p>Select a Markdown note to read it here.</p>}
        </section>}
      </div>
    </main>
  );
}
