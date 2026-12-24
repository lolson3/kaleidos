import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import Markdown from "react-markdown";
import type { Root, Element, ElementContent } from "hast";

export type Note = { name: string; text: string };

// Work on parsed text so code and existing links stay literal.
function wikiLinks() {
  function visit(node: Root | Element) {
    node.children = node.children.flatMap((child): ElementContent[] => {
      if (child.type === "doctype") return [];
      if (child.type === "element" && !["code", "pre", "a"].includes(child.tagName)) visit(child);
      if (child.type !== "text") return [child];
      const parts: ElementContent[] = [];
      let offset = 0;
      for (const match of child.value.matchAll(/(?<!!)\[\[([^\[\]\n|]+)(?:\|([^\[\]\n]+))?\]\]/g)) {
        const start = match.index!;
        const target = match[1].trim();
        parts.push({ type: "text", value: child.value.slice(offset, start) }, {
          type: "element", tagName: "a", properties: { href: target, dataWiki: "true" },
          children: [{ type: "text", value: match[2]?.trim() || target }],
        });
        offset = start + match[0].length;
      }
      parts.push({ type: "text", value: child.value.slice(offset) });
      return parts;
    });
  }
  return (tree: Root) => visit(tree);
}

function localTarget(href: string, wiki: boolean) {
  const path = href.split("#")[0];
  try {
    const target = wiki ? path : decodeURIComponent(path);
    return /[:\\?]|^\/\//.test(target) ? "" : target;
  } catch {
    return "";
  }
}

type PreviewProps = {
  text: string;
  follow?: (target: string, wiki: boolean) => void;
  busy?: boolean;
};

export function Preview({ text, follow, busy }: PreviewProps) {
  return (
    <article>
      {text ? (
        <Markdown skipHtml rehypePlugins={follow ? [wikiLinks] : []} components={{
          a: ({ children, href, node }) => {
            const wiki = !!node?.properties.dataWiki;
            const target = localTarget(href ?? "", wiki);
            return follow && target
              ? <button className="note-link" disabled={busy} title={target}
                  onClick={() => follow(target, wiki)}>{children}</button>
              : <span>{children}</span>;
          },
          img: ({ alt }) => <em>{alt || "Image"}</em>,
        }}>{text}</Markdown>
      ) : <p>Empty note</p>}
    </article>
  );
}

type Props = {
  note: Note | null;
  save: (note: Note, original: string | null) => Promise<void>;
  cancel: () => void;
};

export function Editor({ note, save, cancel }: Props) {
  const original = note?.text ?? "";
  const bom = original.startsWith("\uFEFF") ? "\uFEFF" : "";
  const source = original.slice(bom.length);
  const newline = source.match(/\r\n?|\n/)?.[0] ?? "\n";
  const initial = source.replace(/\r\n?/g, "\n");
  const [text, setText] = useState(initial);
  const [copy, setCopy] = useState(!note);
  const [name, setName] = useState("");
  const [preview, setPreview] = useState(false);
  const [saving, setSaving] = useState(false);
  const [discard, setDiscard] = useState(false);
  const [error, setError] = useState("");
  const dirty = text !== initial || name !== "";
  const ready = !saving && (copy ? !!name.trim() : text !== initial);

  useEffect(() => {
    const listener = getCurrentWindow().onCloseRequested(event => {
      event.preventDefault();
      setDiscard(true);
    });
    return () => { void listener.then(unlisten => unlisten()); };
  }, []);

  async function submit() {
    if (!ready) return;
    setSaving(true);
    setError("");
    setDiscard(false);
    const filename = copy ? name.trim() : note!.name;
    const content = text === initial ? original : bom + text.replaceAll("\n", newline);
    try {
      await save({
        name: /\.md$/i.test(filename) ? filename : filename + ".md",
        text: content,
      }, copy ? null : original);
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "Save failed. Your draft is still here.");
      setSaving(false);
    }
  }

  return (
    <form className="editor" onSubmit={event => { event.preventDefault(); void submit(); }}
      onKeyDown={event => {
        if (event.ctrlKey && event.key.toLowerCase() === "s") {
          event.preventDefault();
          void submit();
        }
      }}>
      <div className="tools">
        <strong>{copy ? (note ? "Save a copy" : "New note") : note?.name}</strong>
        <span>{saving ? "Saving…" : dirty ? "Unsaved" : "Editing"}</span>
      </div>
      {copy && <input autoFocus disabled={saving} aria-label="Note name" placeholder="Note name (.md)"
        value={name} onChange={e => setName(e.target.value)} />}
      <div className="actions">
        <button disabled={!ready}>Save</button>
        <button type="button" disabled={saving} className="quiet"
          onClick={() => setPreview(!preview)}>{preview ? "Source" : "Preview"}</button>
        {note && !copy && <button type="button" className="quiet" disabled={saving}
          onClick={() => { setCopy(true); setError(""); }}>Save a copy</button>}
        <button type="button" className="quiet" disabled={saving}
          onClick={() => dirty ? setDiscard(true) : cancel()}>Cancel</button>
      </div>
      {error && <p role="alert">{error}</p>}
      {discard && !saving && <div className="actions" role="alert">
        {dirty ? "Discard unsaved changes?" : "Finish editing before closing."}
        <button type="button" onClick={cancel}>{dirty ? "Discard" : "Finish"}</button>
        <button type="button" className="quiet" onClick={() => setDiscard(false)}>Keep editing</button>
      </div>}
      {preview ? <Preview text={text} /> :
        <textarea autoFocus={!copy} disabled={saving} spellCheck={false} aria-label="Markdown source"
          value={text} onChange={e => setText(e.target.value)} />}
    </form>
  );
}
