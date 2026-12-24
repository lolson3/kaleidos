import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { Editor, Preview, type Note } from "./Editor";
import { Graph } from "./Graph";

type Entry = { name: string; folder: boolean };
type Listing = { session: number; name: string; entries: Entry[] };
type Destination = Note & { folders: string[]; entries: Entry[] };

export function VaultBrowser({ logo }: { logo: ReactNode }) {
  const [vault, setVault] = useState<Listing | null>(null);
  const [folders, setFolders] = useState<string[]>([]);
  const [note, setNote] = useState<Note | null>(null);
  const [editing, setEditing] = useState<"new" | "edit" | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [warning, setWarning] = useState("");
  const [view, setView] = useState<"graph" | "backlinks" | null>(null);
  const [tabs, setTabs] = useState<string[]>([]);
  const [graphCenter, setGraphCenter] = useState<string | null>(null);
  const strip = useRef<HTMLDivElement>(null);
  const current = note ? [...folders, note.name].join("/") : "";
  const selected = view === "graph" ? "graph" : current;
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
          const text = await invoke<string>("read_note", { ...args, name: note.name });
          if (cancelled) return;
          if (text !== note.text) {
            if (editing) {
              setWarning("The note changed on disk. Save a copy to keep your draft.");
              return;
            }
            setNote({ ...note, text });
          }
        }
        setWarning("");
      } catch {
        if (!cancelled) setWarning(editing
          ? "Cannot verify the folder or note on disk. Keep your draft or save a copy."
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
    setTabs([]);
    setGraphCenter(null);
    setView(null);
    setVault(listing);
    setFolders([]);
    setNote(null);
  }

  function showNote(next: Note, path: string[]) {
    const key = [...path, next.name].join("/");
    setTabs(previous => previous.includes(key) ? previous : [...previous, key]);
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
    await invoke("save_note", { session, folders, ...saved, original });
    if (original === null) {
      setVault(previous => {
        if (!previous || previous.entries.some(item => item.name === saved.name)) return previous;
        const updated = [...previous.entries, { name: saved.name, folder: false }];
        updated.sort((a, b) => Number(b.folder) - Number(a.folder) || a.name.localeCompare(b.name));
        return { ...previous, entries: updated };
      });
    }
    showNote(saved, folders);
    setEditing(null);
  }
  const browse = (path: string[]) => run(async () => {
    const items = await invoke<Entry[]>("list_folder", { session, folders: path });
    setVault({ session, name, entries: items });
    setFolders(path);
    setNote(null);
    if (view !== "graph") setView(null);
  });
  const read = (file: string) => run(async () => {
    const text = await invoke<string>("read_note", { session, folders, name: file });
    showNote({ name: file, text }, folders);
  });
  const follow = (target: string, wiki: boolean) => run(async () => {
    const result = await invoke<Destination>("follow_link", { session, folders, target, wiki });
    setVault({ session, name, entries: result.entries });
    showNote({ name: result.name, text: result.text }, result.folders);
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
    else if (path === current) setView(null);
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
    setTabs(remaining);
    if (path !== current) return;
    setNote(null);
    if (graphCenter !== null) setView("graph");
    else {
      setView(null);
      const next = remaining[Math.min(tabs.indexOf(path), remaining.length - 1)];
      if (next) activate(next);
    }
  }

  const visibleTabs = graphCenter === null ? tabs : ["graph", ...tabs];
  return (
    <main className="workspace" aria-busy={busy}>
      <header>
        {logo}<strong title={name}>{name}</strong>
        <button className="quiet" aria-pressed={view === "graph"} disabled={locked}
          onClick={openGraph}>Graph</button>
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
            const label = path === "graph" ? "Graph" : path;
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
          <Graph session={session} current={graphCenter} busy={busy} backlinks={false}
            open={path => follow("/" + path, false)} close={() => closeTab("graph")} />
        </section>}
        {view !== "graph" && <section aria-label={view ?? (editing ? "Note editor" : "Note preview")}
          key={view ?? editing ?? current}>
        {view === "backlinks" ? (
          <Graph session={session} current={current}
            busy={busy} backlinks open={path => follow("/" + path, false)}
            close={() => { setError(""); setView(null); }} />
        ) : editing ? (
          <Editor note={editing === "edit" ? note : null} save={save} cancel={() => setEditing(null)} />
        ) : note ? (
          <>
            <div className="tools">
              <div className="location">{note.name}</div>
              <div className="actions">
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
