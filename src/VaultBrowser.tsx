import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type ReactNode } from "react";
import { Editor, Preview, type Note } from "./Editor";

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
  const active = vault?.session;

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

  function show(listing: Listing | null, path: string[] = []) {
    setVault(listing);
    setFolders(path);
    setNote(null);
  }

  const open = () => run(async () => {
    const selected = await invoke<Listing | null>("open_vault");
    if (selected) show(selected);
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
    setNote(saved);
    setEditing(null);
  }
  const browse = (path: string[]) => run(async () => {
    const items = await invoke<Entry[]>("list_folder", { session, folders: path });
    show({ session, name, entries: items }, path);
  });
  const read = (file: string) => run(async () => {
    setNote(null);
    const text = await invoke<string>("read_note", { session, folders, name: file });
    setNote({ name: file, text });
  });
  const follow = (target: string, wiki: boolean) => run(async () => {
    const result = await invoke<Destination>("follow_link", { session, folders, target, wiki });
    setFolders(result.folders);
    setVault({ session, name, entries: result.entries });
    setNote({ name: result.name, text: result.text });
  });
  const close = () => run(async () => {
    await invoke("close_vault");
    show(null);
  });

  return (
    <main className="workspace" aria-busy={busy}>
      <header>
        {logo}<strong title={name}>{name}</strong>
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
      <section aria-label={editing ? "Note editor" : "Note preview"} key={editing ?? note?.name}>
        {alert}
        {warning && <p role="alert">{warning}</p>}
        {busy && <p role="status">Loading…</p>}
        {editing ? (
          <Editor note={editing === "edit" ? note : null} save={save} cancel={() => setEditing(null)} />
        ) : note ? (
          <>
            <div className="tools">
              <div className="location">{note.name}</div>
              <button disabled={busy} onClick={() => { setError(""); setEditing("edit"); }}>Edit</button>
            </div>
            <Preview text={note.text} follow={follow} busy={busy} />
          </>
        ) : !busy && !error && <p>Select a Markdown note to read it here.</p>}
      </section>
    </main>
  );
}
