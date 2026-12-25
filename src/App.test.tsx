import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { App } from "./App";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const command = vi.mocked(invoke);

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  command.mockReset();
});

it("displays the version supplied by Rust", async () => {
  command.mockResolvedValueOnce("3.2.1");
  render(<App />);
  expect(await screen.findByText("Version 3.2.1")).toBeTruthy();
  expect(command).toHaveBeenCalledWith("app_version");
  expect(command).toHaveBeenCalledTimes(1);
});

it.each(["rejection", "malformed response"])("recovers from %s", async (failure) => {
  if (failure === "rejection") command.mockRejectedValueOnce(new Error());
  else command.mockResolvedValueOnce("invalid");
  let resolve!: (version: string) => void;
  const pending = new Promise<string>((done) => { resolve = done; });
  command.mockReturnValueOnce(pending);
  render(<App />);
  const retry = await screen.findByRole("button", { name: "Retry" });
  expect(screen.getByText("No vault open")).toBeTruthy();
  fireEvent.click(retry);
  expect(screen.queryByRole("button", { name: "Retry" })).toBeNull();
  expect(command).toHaveBeenCalledTimes(2);
  resolve("4.0.0");
  expect(await screen.findByText("Version 4.0.0")).toBeTruthy();
  expect(screen.queryByText(/Couldn’t load version/)).toBeNull();
});

const click = async (name: string) => {
  fireEvent.click(await screen.findByRole("button", { name }));
};

const listing = {
  session: 1, name: "First",
  entries: [{ name: "Notes", folder: true }, { name: "Welcome.md", folder: false }],
};

it("assigns a node ID only on request and keeps the source untouched", async () => {
  const status = { vault: null, revision: null, current: null, unresolved: [], evidence: "key" };
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing).mockResolvedValueOnce("Welcome")
    .mockResolvedValueOnce(status).mockResolvedValueOnce({ ...status, vault: "project", current: "stable" });
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Node ID");
  await screen.findByRole("button", { name: "Assign new ID" });
  const args = { session: 1, path: "Welcome.md", original: "Welcome" };
  expect(command).toHaveBeenLastCalledWith("node_identity", { ...args, assignment: null });
  await click("Assign new ID");
  await screen.findByText("stable");
  expect(command).toHaveBeenLastCalledWith("node_identity", { ...args,
    assignment: { revision: null, evidence: "key", reconnect: null } });
  await click("Done");
  await screen.findByText("Welcome");
});

it("requires confirmation before reconnecting an earlier ID", async () => {
  const status = { vault: "project", revision: "v1", current: null, evidence: "key",
    unresolved: [{ path: "Old.md", id: "stable", evidence: "key" }] };
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing).mockResolvedValueOnce("Welcome")
    .mockResolvedValueOnce(status).mockResolvedValueOnce({ ...status, current: "stable", unresolved: [] });
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Node ID");
  fireEvent.click(await screen.findByRole("button", { name: /Reconnect Old.md/ }));
  expect(screen.queryByText("Assign new ID")).toBeNull();
  expect(command).toHaveBeenCalledTimes(4);
  await click("Confirm reconnection");
  await screen.findByText(/Future saves/);
  expect(command).toHaveBeenLastCalledWith("node_identity", { session: 1, path: "Welcome.md",
    original: "Welcome", assignment: { revision: "v1", evidence: "key", reconnect: "stable" } });
});

it("keeps a selected tab through assignment, a move and explicit reconnection", async () => {
  const before = { current: null, vault: null, revision: null, evidence: "file", unresolved: [] };
  const assigned = { ...before, current: "node1", vault: "project", revision: "rev" };
  const moved = { ...assigned, current: null,
    unresolved: [{ path: "Welcome.md", id: "node1", evidence: "file" }] };
  const empty = { sources: [], payload: "[]", bytes: 2, budget: 16384 };
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing).mockResolvedValueOnce("Welcome")
    .mockResolvedValueOnce(empty).mockResolvedValueOnce(before).mockResolvedValueOnce(assigned)
    .mockResolvedValueOnce([{ name: "Moved.md", folder: false }]).mockResolvedValueOnce("Welcome")
    .mockResolvedValueOnce(moved).mockResolvedValueOnce(assigned).mockResolvedValueOnce(empty);
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Context inspector");
  await screen.findByText(/No entry files/);
  await click("Done");
  await click("Node ID");
  await click("Assign new ID");
  await screen.findByText(/Future saves/);
  await click("Done");
  await click("Notes");
  await click("Moved.md");
  await click("Node ID");
  expect(screen.getAllByRole("tab")).toHaveLength(2);
  fireEvent.click(await screen.findByRole("button", { name: /Reconnect Welcome.md/ }));
  await click("Confirm reconnection");
  await screen.findByText(/Future saves/);
  expect(screen.getAllByRole("tab")).toHaveLength(1);
  expect(screen.getByRole("tab", { name: "Notes/Moved.md", selected: true })).toBeTruthy();
  await click("Context inspector");
  await screen.findByText(/No entry files/);
  expect((screen.getByRole("checkbox", { name: "Notes/Moved.md" }) as HTMLInputElement).checked).toBe(true);
  expect(command).toHaveBeenLastCalledWith("preview_context", {
    session: 1, selected: [{ node_id: "node1" }], excluded: [], budget: 16384,
  });
  command.mockResolvedValueOnce({ folders: ["Notes"], entries: [], name: "Final.md", node_id: "node1", text: "Final" });
  selectTab("Notes/Moved.md");
  await screen.findByText("Final");
  expect(command).toHaveBeenLastCalledWith("follow_link", {
    session: 1, folders: ["Notes"], target: "/Notes/Moved.md", wiki: false, nodeId: "node1",
  });
  expect(screen.getByRole("tab", { name: "Notes/Final.md", selected: true })).toBeTruthy();
  await click("Close Notes/Final.md");
  command.mockResolvedValueOnce(empty);
  await click("Context inspector");
  await screen.findByText(/No entry files/);
  expect(command).toHaveBeenLastCalledWith("preview_context", {
    session: 1, selected: [], excluded: [], budget: 16384,
  });
});

it("guards a tracked draft during polling and sends no existing ID for Save a copy", async () => {
  vi.useFakeTimers();
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce({ text: "Original", node_id: "tracked" });
  await act(async () => { render(<App />); });
  await press("Open vault");
  await press("Welcome.md");
  await press("Edit");
  typeInto("Markdown source", "Draft");
  command.mockResolvedValueOnce(listing.entries).mockRejectedValueOnce("Disconnected");
  await poll();
  expect(command).toHaveBeenLastCalledWith("read_note", {
    session: 1, folders: [], name: "Welcome.md", nodeId: "tracked",
  });
  command.mockRejectedValueOnce("Disconnected");
  await press("Save");
  expect(command).toHaveBeenLastCalledWith("save_note", {
    session: 1, folders: [], name: "Welcome.md", nodeId: "tracked", text: "Draft", original: "Original",
  });
  expect(screen.getByDisplayValue("Draft")).toBeTruthy();
  await press("Save a copy");
  typeInto("Note name", "Copy");
  command.mockResolvedValueOnce(true);
  await press("Save");
  expect(command).toHaveBeenLastCalledWith("save_note", {
    session: 1, folders: [], name: "Copy.md", text: "Draft", original: null,
  });
});

it("keeps a replacement separate from the disconnected tab and selection", async () => {
  const empty = { sources: [], payload: "[]", bytes: 2, budget: 16384 };
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce({ text: "First", node_id: "old-node" })
    .mockResolvedValueOnce(empty).mockResolvedValueOnce("Replacement")
    .mockRejectedValueOnce("Node disconnected. Reconnect it.").mockRejectedValueOnce("Node disconnected.");
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Context inspector");
  await screen.findByText(/No entry files/);
  await click("Done");
  await click("Welcome.md");
  await screen.findByText("Replacement");
  selectTab("Welcome.md · old-node");
  await screen.findByText(/Node disconnected/);
  expect(screen.getByRole("tab", { name: "Welcome.md · file", selected: true })).toBeTruthy();
  await click("Context inspector");
  await screen.findByText("Node disconnected.");
  expect(command).toHaveBeenLastCalledWith("preview_context", {
    session: 1, selected: [{ node_id: "old-node" }], excluded: [], budget: 16384,
  });
  expect((screen.getByRole("checkbox", { name: "Welcome.md · file" }) as HTMLInputElement).checked).toBe(false);
});

function contextPreview(text: string, excluded = false) {
  const excerpt = { path: "Welcome.md", text, truncated: true };
  const entry = { path: "AGENTS.md", text: "Entry point", truncated: false };
  const payload = JSON.stringify(excluded ? [excerpt] : [entry, excerpt]);
  return { bytes: payload.length, budget: 16384, payload, sources: [
    { path: entry.path, reason: "Vault entry", omitted: excluded ? "Excluded" : null, excerpt: excluded ? null : entry },
    { path: excerpt.path, reason: "Selected note", omitted: null, excerpt },
  ] };
}

it("previews literal excerpts, excludes suggested files and reloads selected context", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing).mockResolvedValueOnce("Welcome")
    .mockResolvedValueOnce(contextPreview("<b>literal</b>"))
    .mockResolvedValueOnce(contextPreview("Filtered", true))
    .mockResolvedValueOnce(contextPreview("Refreshed", true))
    .mockResolvedValueOnce({ ...contextPreview("Smaller", true), budget: 1024 });
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Context inspector");
  await screen.findByText("<b>literal</b>");
  expect(screen.getByText(/Truncated/)).toBeTruthy();
  expect(command).toHaveBeenLastCalledWith("preview_context", {
    session: 1, selected: ["Welcome.md"], excluded: [], budget: 16384,
  });
  await click("Exclude");
  await screen.findByText("Filtered");
  expect(screen.queryByText("Entry point")).toBeNull();
  await click("Refresh preview");
  await screen.findByText("Refreshed");
  fireEvent.click(screen.getByText("Exact context JSON"));
  expect(screen.getByText(contextPreview("Refreshed",true).payload)).toBeTruthy();
  fireEvent.change(screen.getByRole("combobox"), { target: { value: "1024" } });
  await screen.findByText("Smaller");
  expect(command).toHaveBeenLastCalledWith("preview_context", {
    session: 1, selected: ["Welcome.md"], excluded: ["AGENTS.md"], budget: 1024,
  });
  await click("Done");
  await click("Edit");
  expect(screen.getByRole("button", { name: "Context inspector" }).hasAttribute("disabled")).toBe(true);
});

it("drops an old preview after switching vaults and resets the selected notes", async () => {
  let finish!: (value: unknown) => void;
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing).mockResolvedValueOnce("Welcome")
    .mockReturnValueOnce(new Promise(resolve => { finish = resolve; }))
    .mockResolvedValueOnce({ session: 2, name: "Second", entries: [] })
    .mockResolvedValueOnce({ sources: [], bytes: 2, budget: 16384, payload: "[]" });
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Context inspector");
  await screen.findByText(/Reading selected/);
  await click("Switch vault");
  await screen.findByText(/No folders/);
  await click("Context inspector");
  await act(async () => { finish(contextPreview("Old private excerpt")); });
  expect(screen.queryByText("Old private excerpt")).toBeNull();
  expect(command).toHaveBeenLastCalledWith("preview_context", {
    session: 2, selected: [], excluded: [], budget: 16384,
  });
});

it("keeps a suggested entry file's checkbox consistent with its exclusion", async () => {
  const root = { ...listing, entries: [{ name: "AGENTS.md", folder: false }] };
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(root).mockResolvedValueOnce("Entry point")
    .mockResolvedValueOnce(contextPreview("Context"))
    .mockResolvedValueOnce(contextPreview("Context", true))
    .mockResolvedValueOnce(contextPreview("Context"));
  render(<App />);
  await click("Open vault");
  await click("AGENTS.md");
  await click("Context inspector");
  await click("Exclude");
  await screen.findByRole("button", { name: "Include" });
  const entry = screen.getByRole("checkbox", { name: "AGENTS.md" }) as HTMLInputElement;
  expect(entry.checked).toBe(false);
  fireEvent.click(entry);
  await screen.findByText("Entry point");
  expect(entry.checked).toBe(true);
  expect(command).toHaveBeenLastCalledWith("preview_context", {
    session: 1, selected: [], excluded: [], budget: 16384,
  });
});

const edit = {
  operation: "Edit", origin: "Human",
  path: "Welcome.md", id: "change1", before: "old", after: "new", timestamp: 1760000000000,
  gap: false, pending: false, restored_from: null,
};
const versions = {
  before: "Original note", after: "Current note", current: "new",
  diff: "@@ -1 +1 @@\n-Original note\n+Current note\n",
};

async function reviewNote() {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce("Current note")
    .mockResolvedValueOnce({ records: [edit], damaged: 0 })
    .mockResolvedValueOnce(versions);
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("History");
  fireEvent.click(await screen.findByText("Edit · Welcome.md"));
  await screen.findByLabelText("Line differences");
}

it("reviews a note diff and requires confirmation to append a restore", async () => {
  await reviewNote();
  expect(command).toHaveBeenCalledWith("list_history", { session: 1, path: "Welcome.md" });
  expect(screen.getByText("-Original note").className).toBe("removed");
  expect(screen.getByText("+Current note").className).toBe("added");
  await click("After");
  expect(screen.getByText("This version is on disk.")).toBeTruthy();
  await click("Before");
  expect(screen.getByText("Original note")).toBeTruthy();
  await click("Restore this version");
  await click("Cancel");
  expect(command.mock.calls.some(([name]) => name === "restore_revision")).toBe(false);
  command.mockResolvedValueOnce(true).mockResolvedValueOnce({
    records: [{ ...edit, id: "change2", operation: "Restore", restored_from: edit.id }, edit], damaged: 0,
  });
  await click("Restore this version");
  await click("Confirm restore");
  expect(command).toHaveBeenCalledWith("restore_revision", {
    session: 1, request: { id: "change1", path: "Welcome.md", pending: false, snapshot: "old", expected: "new" },
  });
  await screen.findByText("Restore · Welcome.md");
  await click("Done");
  expect(screen.getByText("Original note")).toBeTruthy();
});

it("keeps the note intact when the restore becomes stale", async () => {
  await reviewNote();
  command.mockRejectedValueOnce("File changed since review");
  await click("Before");
  await click("Restore this version");
  await click("Confirm restore");
  await screen.findByText("File changed since review");
  expect(screen.getByRole("button", { name: "Restore this version" }).hasAttribute("disabled")).toBe(true);
  await click("Done");
  expect(screen.getByText("Current note")).toBeTruthy();
});

it("shows vault activity, interrupted saves and missing files without auto-restoring", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce({ records: [{ ...edit, pending: true }, { ...edit, id: "older", path: "Notes/A.md", gap: true }], damaged: 1 })
    .mockResolvedValueOnce({ ...versions, current: null });
  render(<App />);
  await click("Open vault");
  await click("Activity");
  await screen.findByText(/Publication unconfirmed/);
  expect(command).toHaveBeenLastCalledWith("list_history", { session: 1, path: null });
  expect(screen.getByText(/External or unknown/)).toBeTruthy();
  expect(screen.getByText(/Unreadable history/)).toBeTruthy();
  fireEvent.click(screen.getByText("Edit · Welcome.md"));
  await screen.findByText(/may never have reached disk/);
  await screen.findByText(/recreate it/);
  expect(command).toHaveBeenLastCalledWith("read_revision", { session: 1, id: edit.id, pending: true });
});

const snapshot = {
  nodes: ["Welcome.md", "Notes/Plan.md", "Next.md", "Isolated.md"],
  edges: [["Notes/Plan.md", "Welcome.md"], ["Welcome.md", "Next.md"]],
  skipped: 0, unresolved: 1,
};

const card = {
  path: "Welcome.md", node_id: null, title: "Harbor Radio", excerpt: "A harbor wakes.", frontmatter: "status: rough cut",
};

it("inspects saved notes and follows directed links while preserving graph zoom and tabs", async () => {
  await openConnections("Graph");
  await click("Zoom in");
  const map = screen.getByLabelText("Note relationships");
  const view = map.getAttribute("viewBox");
  await click("Inspect nodes");
  command.mockResolvedValueOnce(card);
  fireEvent.keyDown(map.querySelector('[aria-label="Welcome.md"]')!, { key: "Enter" });
  await screen.findByText("A harbor wakes.");
  expect(command).toHaveBeenLastCalledWith("node_card", { session: 1, path: "Welcome.md", nodeId: null });
  expect(screen.getByText("Incoming · 1")).toBeTruthy();
  expect(screen.getByText("Outgoing · 1")).toBeTruthy();
  fireEvent.click(screen.getByText("Frontmatter"));
  expect(screen.getByText("status: rough cut")).toBeTruthy();
  fireEvent.click(screen.getByText("Outgoing · 1"));
  command.mockResolvedValueOnce({ ...card, path: "Next.md", title: "Next", excerpt: "" });
  await click("→ Next.md");
  await screen.findByText("No paragraph to preview.");
  expect(screen.getAllByRole("tab")).toHaveLength(2);
  command.mockResolvedValueOnce({ name: "Next.md", folders: [], entries: [], text: "Full note" });
  await click("Open note");
  await screen.findByText("Full note");
  command.mockResolvedValueOnce({ ...card, path: "Next.md", excerpt: "Updated on disk" });
  selectTab("Graph");
  await screen.findByText("Updated on disk");
  expect(map.getAttribute("viewBox")).toBe(view);
  await click("Dismiss");
  expect(screen.queryByLabelText("Node card")).toBeNull();
  expect(screen.getAllByRole("tab")).toHaveLength(3);
});

it("discards late card results and refreshes a reconnected node by ID", async () => {
  let finish!: (data: unknown) => void;
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce({ ...snapshot, identities: { "Next.md": "tracked" } })
    .mockReturnValueOnce(new Promise(resolve => { finish = resolve; }))
    .mockRejectedValueOnce("Disconnected");
  render(<App />);
  await click("Open vault");
  await click("Graph");
  await click("Inspect nodes");
  await click("Isolated.md");
  await click("Next.md");
  await screen.findByText("Disconnected");
  await act(async () => finish(card));
  expect(screen.queryByText(card.excerpt)).toBeNull();
  command.mockResolvedValueOnce({ ...card, node_id: "tracked", path: "Moved.md" });
  await click("Refresh card");
  await screen.findByText(/Moved since/);
  expect(command).toHaveBeenLastCalledWith("node_card", { session: 1, path: "Next.md", nodeId: "tracked" });
  command.mockResolvedValueOnce({ name: "Moved.md", node_id: "tracked", folders: [], entries: [], text: "Latest" });
  await click("Open note");
  await screen.findByText("Latest");
  expect(command).toHaveBeenLastCalledWith("follow_link", {
    session: 1, folders: [], target: "/Moved.md", wiki: false, nodeId: "tracked",
  });
});

it("reviews a directed relationship and reverses it from the other card", async () => {
  const ids = { "Welcome.md": "a", "Isolated.md": "b" };
  const edge = { id: "edge", from: "a", predicate: "constrains", to: "b" };
  const state = (count: number) => ({ vault: "v", revision: String(count),
    edges: [{ ...edge, changes: Array.from({ length: count }, (_, i) =>
      ({ id: String(i), actor: "Human", timestamp: 100 + i, active: i % 2 === 0 })) }] });
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce({ text: "Welcome", node_id: "a" })
    .mockResolvedValueOnce({ ...snapshot, identities: ids, relationships: { vault: "v", edges: [] } })
    .mockResolvedValueOnce({ ...card, node_id: "a" });
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Graph");
  await click("Inspect nodes");
  fireEvent.click(screen.getByLabelText("Note relationships").querySelector('[aria-label="Welcome.md"]')!);
  await click("+ Add relationship");
  fireEvent.change(screen.getByLabelText("Relationship"), { target: { value: "constrains" } });
  fireEvent.change(screen.getByLabelText("Target note"), { target: { value: "b" } });
  await click("Review");
  expect(command.mock.calls.some(([name]) => name === "change_relationship")).toBe(false);
  await click("Cancel");
  await click("Review");
  command.mockResolvedValueOnce(state(1));
  await click("Confirm add");
  const change = { ...edge, from_path: "Welcome.md", to_path: "Isolated.md", vault: "v" };
  expect(command).toHaveBeenLastCalledWith("change_relationship", {
    session: 1, change: { ...change, revision: null, id: null, active: true },
  });
  const label = "Welcome.md constrains Isolated.md";
  await screen.findByRole("img", { name: label });
  expect(screen.getByText("Outgoing · 1")).toBeTruthy();
  fireEvent.change(screen.getByLabelText("Relationships"), { target: { value: "out" } });
  expect(screen.getByRole("button", { name: "Isolated.md" })).toBeTruthy();
  command.mockResolvedValueOnce({ ...card, node_id: "b", path: "Isolated.md", title: "Target" });
  await click("constrains Isolated.md");
  await screen.findByRole("button", { name: "constrained by Welcome.md" });
  await click("Remove");
  command.mockResolvedValueOnce(state(2));
  await click("Confirm remove");
  await screen.findByText("History · 2");
  expect(command).toHaveBeenLastCalledWith("change_relationship", {
    session: 1, change: { ...change, revision: "1", active: false },
  });
  expect(screen.queryByRole("img", { name: label })).toBeNull();
  await click("Restore");
  command.mockRejectedValueOnce("Graph changed. Rebuild.");
  await click("Confirm restore");
  await screen.findByText("Graph changed. Rebuild.");
  expect(screen.queryByRole("img", { name: label })).toBeNull();
  await click("Cancel");
  await click("Restore");
  command.mockResolvedValueOnce(state(3));
  await click("Confirm restore");
  await screen.findByRole("img", { name: label });
  expect(command).toHaveBeenLastCalledWith("change_relationship", {
    session: 1, change: { ...change, revision: "2", active: true },
  });
});

async function openConnections(view: string) {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce("Welcome text").mockResolvedValueOnce(snapshot);
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click(view);
  await screen.findByText(/4 notes · 2 links/);
  expect(command).toHaveBeenLastCalledWith("link_index", { session: 1, request: expect.any(String) });
}

it("keeps the pointer anchored while scrolling the Notes graph and clamps both zoom limits", async () => {
  const nodes = Object.keys(import.meta.glob("../fixtures/Notes/**/*.{md,MD}"))
    .map(path => path.replace("../fixtures/Notes/", ""));
  expect(nodes).toContain("First Light.md");
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce({ ...snapshot, nodes, edges: [] });
  render(<App />);
  await click("Open vault");
  await click("Graph");
  const map = await screen.findByLabelText("Note relationships");
  Object.defineProperties(map.parentElement!, {
    getBoundingClientRect: { value: () => ({ left: 100, top: 50, width: 800, height: 400 }) },
  });
  const initial = map.getAttribute("viewBox");
  function point() {
    const [x, y, w, h] = map.getAttribute("viewBox")!.split(" ").map(Number);
    const ratio = Math.max(w / 800, h / 400);
    return [x + w / 2 + 120 * ratio, y + h / 2 - 75 * ratio];
  }
  const wheel = (deltaY: number, deltaMode = 0) => fireEvent.wheel(map.querySelector("circle")!, {
    clientX: 620, clientY: 175, deltaY, deltaMode, cancelable: true,
  });
  const anchor = point();
  expect(wheel(-100)).toBe(false);
  expect(screen.getByText("128%")).toBeTruthy();
  point().forEach((value, i) => expect(value).toBeCloseTo(anchor[i]));
  wheel(100);
  expect(screen.getByText("100%")).toBeTruthy();
  for (let i = 0; i < 4; i++) wheel(1, 2);
  expect(screen.getByRole("button", { name: "Zoom out" }).hasAttribute("disabled")).toBe(true);
  for (let i = 0; i < 12; i++) wheel(-15, 1);
  expect(screen.getByRole("button", { name: "Zoom in" }).hasAttribute("disabled")).toBe(true);
  point().forEach((value, i) => expect(value).toBeCloseTo(anchor[i]));
  await click("Fit");
  expect(map.getAttribute("viewBox")).toBe(initial);
  await click("Zoom out");
  expect(screen.getByText("80%")).toBeTruthy();
  await click("Zoom in");
  expect(screen.getByText("100%")).toBeTruthy();
});

it("filters the graph, zooms, pans and opens a nested note", async () => {
  await openConnections("Graph");
  const map = screen.getByLabelText("Note relationships");
  expect(map.querySelector('[aria-current="true"]')?.getAttribute("aria-label")).toBe("Welcome.md");
  const initial = map.getAttribute("viewBox");
  await click("Zoom in");
  expect(map.getAttribute("viewBox")).not.toBe(initial);
  await click("Fit");
  expect(map.getAttribute("viewBox")).toBe(initial);
  Object.defineProperties(map, {
    clientWidth: { value: 640 }, clientHeight: { value: 400 }, setPointerCapture: { value: vi.fn() },
  });
  fireEvent(map, new MouseEvent("pointerdown", { bubbles: true, clientX: 10 }));
  fireEvent(map, new MouseEvent("pointermove", { bubbles: true, clientX: 42 }));
  expect(map.getAttribute("viewBox")).not.toBe(initial);
  expect(map.getAttribute("viewBox")).not.toContain("NaN");
  typeInto("Relationships", "near");
  expect(screen.queryByRole("button", { name: "Isolated.md" })).toBeNull();
  typeInto("Relationships", "out");
  expect(screen.queryByRole("button", { name: "Notes/Plan.md" })).toBeNull();
  typeInto("Relationships", "in");
  expect(screen.queryByRole("button", { name: "Next.md" })).toBeNull();
  typeInto("Search notes", "absent");
  expect(screen.getByText("No matching notes.")).toBeTruthy();
  typeInto("Search notes", "plan");
  command.mockResolvedValueOnce({ name: "Plan.md", folders: ["Notes"], entries: [], text: "Plan text" });
  await click("Notes/Plan.md");
  await screen.findByText("Plan text");
  expect(command).toHaveBeenLastCalledWith("follow_link", {
    session: 1, folders: [], target: "/Notes/Plan.md", wiki: false,
  });
  await click("Edit");
  expect(screen.getByRole("button", { name: "Graph" }).hasAttribute("disabled")).toBe(true);
});

it("rebuilds backlinks and follows the updated source", async () => {
  await openConnections("Backlinks");
  expect(screen.getByText(/Notes\/Plan.md/)).toBeTruthy();
  expect(screen.queryByText(/Next.md/)).toBeNull();
  command.mockResolvedValueOnce({ ...snapshot, edges: [["Next.md", "Welcome.md"]] })
    .mockResolvedValueOnce({ name: "Next.md", folders: [], entries: [], text: "New source" });
  await click("Rebuild");
  await click("↗ Next.md");
  await screen.findByText("New source");
  expect(screen.getAllByRole("tab")).toHaveLength(2);
  expect(screen.getByRole("tab", { name: "Next.md", selected: true })).toBeTruthy();
});

function selectTab(name: string) {
  fireEvent.click(screen.getByRole("tab", { name }));
}

it("keeps graph position, search, center and filters while opening nodes and files", async () => {
  await openConnections("Graph");
  typeInto("Relationships", "near");
  typeInto("Search notes", "md");
  await click("Zoom in");
  const map = screen.getByLabelText("Note relationships");
  const frame = map.getAttribute("viewBox");
  command.mockResolvedValueOnce({ name: "Plan.md", folders: ["Notes"],
    entries: [{ name: "Plan.md", folder: false }], text: "Plan content" });
  await click("Notes/Plan.md");
  await screen.findByText("Plan content");
  expect(screen.getAllByRole("tab")).toHaveLength(3);
  expect(screen.getByRole("tab", { name: "Notes/Plan.md", selected: true })).toBeTruthy();
  selectTab("Graph");
  expect(screen.getByLabelText("Note relationships").getAttribute("viewBox")).toBe(frame);
  expect(screen.getByDisplayValue("Neighborhood")).toBeTruthy();
  expect(screen.getByDisplayValue("md")).toBeTruthy();
  expect(map.querySelector('[aria-current="true"]')?.getAttribute("aria-label")).toBe("Welcome.md");
  command.mockResolvedValueOnce("Updated plan");
  await click("Plan.md");
  await screen.findByText("Updated plan");
  expect(screen.getAllByRole("tab")).toHaveLength(3);
  await click("Close Notes/Plan.md");
  expect(screen.getByRole("tab", { name: "Graph", selected: true })).toBeTruthy();
  expect(command.mock.calls.filter(([name]) => name === "link_index")).toHaveLength(1);
  command.mockResolvedValueOnce({ name: "Welcome.md", folders: [], entries: listing.entries, text: "Back home" });
  selectTab("Welcome.md");
  await screen.findByText("Back home");
  await click("Close Graph");
  expect(screen.getAllByRole("tab")).toHaveLength(1);
  expect(screen.getByText("Back home")).toBeTruthy();
});

it("distinguishes duplicate leaf names, keeps the current note on failure and clears tabs on switch", async () => {
  const log = { name: "Log.md", folder: false };
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce("Original").mockResolvedValueOnce([log])
    .mockResolvedValueOnce("[Other](../Studio/Log.md)")
    .mockResolvedValueOnce({ folders: ["Studio"], name: "Log.md", entries: [log], text: "Studio text" })
    .mockRejectedValueOnce("Missing note").mockResolvedValueOnce(null)
    .mockResolvedValueOnce({ session: 2, name: "Other", entries: [] });
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Notes");
  await click("Log.md");
  await click("Other");
  await screen.findByText("Studio text");
  expect(screen.getByRole("tab", { name: "Studio/Log.md", selected: true })).toBeTruthy();
  selectTab("Notes/Log.md");
  await screen.findByText("Missing note");
  expect(screen.getByText("Studio text")).toBeTruthy();
  await click("Edit");
  expect(screen.getByRole("tab", { name: "Welcome.md" }).hasAttribute("disabled")).toBe(true);
  expect(screen.getByRole("button", { name: "Close Studio/Log.md" }).hasAttribute("disabled")).toBe(true);
  await click("Cancel");
  await click("Switch vault");
  await screen.findByRole("main", { busy: false });
  expect(screen.getAllByRole("tab")).toHaveLength(3);
  await click("Switch vault");
  await screen.findByText(/No folders/);
  expect(screen.queryByRole("tab")).toBeNull();
});

it("cancels an unfinished graph and ignores its result after a switch", async () => {
  let finish!: (data: typeof snapshot) => void;
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockReturnValueOnce(new Promise<typeof snapshot>(resolve => { finish = resolve; }))
    .mockResolvedValueOnce({ session: 2, name: "Second", entries: [] })
    .mockResolvedValueOnce(undefined);
  render(<App />);
  await click("Open vault");
  await click("Graph");
  await screen.findByText(/Reading local/);
  await click("Switch vault");
  await screen.findByText(/No folders/);
  expect(command).toHaveBeenCalledWith("cancel_index", { request: expect.any(String) });
  await act(async () => { finish(snapshot); });
  expect(screen.queryByLabelText("Note relationships")).toBeNull();
});

it("keeps the source on a broken link and follows local links in the reading preview", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce("[Missing](My%20note.md#part) [[Notes/Idea|Next]] `[[Code]]` [Site](//host/a.md)")
    .mockRejectedValueOnce("Linked note not found.")
    .mockResolvedValueOnce({ folders: ["Notes"], entries: [{ name: "Idea.md", folder: false }],
      name: "Idea.md", text: "Linked text" });
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Missing");
  await screen.findByText("Linked note not found.");
  expect(command).toHaveBeenLastCalledWith("follow_link", {
    session: 1, folders: [], target: "My note.md", wiki: false,
  });
  expect(document.querySelectorAll("article button")).toHaveLength(2);
  await click("Next");
  await screen.findByText("Linked text");
  expect(command).toHaveBeenLastCalledWith("follow_link", {
    session: 1, folders: [], target: "Notes/Idea", wiki: true,
  });
  expect(screen.getByText("First / Notes")).toBeTruthy();
});

async function openWithClock() {
  vi.useFakeTimers();
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing).mockResolvedValueOnce("Before");
  await act(async () => { render(<App />); });
  await press("Open vault");
  await press("Welcome.md");
}

const press = (name: string) => act(async () => {
  fireEvent.click(screen.getByRole("button", { name }));
});
const poll = () => act(async () => { await vi.advanceTimersByTimeAsync(3000); });

it("refreshes the preview and sidebar, preserving drafts through changes and deletion", async () => {
  await openWithClock();
  command.mockResolvedValueOnce([...listing.entries, { name: "Extra.md", folder: false }])
    .mockResolvedValueOnce("After");
  await poll();
  expect(screen.getByText("After")).toBeTruthy();
  expect(screen.getByText("Extra.md")).toBeTruthy();
  await press("Edit");
  typeInto("Markdown source", "Draft");
  command.mockResolvedValueOnce(listing.entries).mockResolvedValueOnce("Replaced");
  await poll();
  expect(screen.getByText(/changed on disk/)).toBeTruthy();
  expect(screen.queryByText("Extra.md")).toBeNull();
  command.mockResolvedValueOnce([]).mockRejectedValueOnce("Gone");
  await poll();
  expect(screen.getByText(/Cannot verify/)).toBeTruthy();
  expect(screen.getByDisplayValue("Draft")).toBeTruthy();
  command.mockRejectedValueOnce("Conflict");
  await press("Save");
  expect(command).toHaveBeenLastCalledWith("save_note", {
    session: 1, folders: [], name: "Welcome.md", original: "After", text: "Draft",
  });
});

it("ignores a late background read after switching vaults", async () => {
  await openWithClock();
  let finish!: (value: string) => void;
  command.mockResolvedValueOnce(listing.entries)
    .mockReturnValueOnce(new Promise<string>(resolve => { finish = resolve; }))
    .mockResolvedValueOnce({ session: 2, name: "Second", entries: [] });
  await poll();
  await press("Switch vault");
  await act(async () => { finish("Old vault"); });
  expect(screen.queryByText("Old vault")).toBeNull();
  expect(screen.getByText(/No folders/)).toBeTruthy();
});

it("browses nested notes and renders offline Markdown without active content", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce([{ name: "Overview.MD", folder: false }])
    .mockResolvedValueOnce("# Overview\n\n[Site](https://example.org) ![photo](https://example.org/a.jpg)\n\n<script>alert(1)</script>")
    .mockResolvedValueOnce(listing.entries);
  render(<App />);
  await click("Open vault");
  await click("Notes");
  await click("Overview.MD");
  expect(await screen.findByRole("heading", { name: "Overview" })).toBeTruthy();
  expect(command).toHaveBeenLastCalledWith("read_note", {
    session: 1, folders: ["Notes"], name: "Overview.MD",
  });
  expect(document.querySelector("article :is(a,img,script)")).toBeNull();
  await click("↑ Up");
  expect(await screen.findByText("Welcome.md")).toBeTruthy();
  expect(screen.queryByText("Overview")).toBeNull();
});

it("preserves a note on cancellation and clears it on switch and close", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce("First note").mockResolvedValueOnce(null)
    .mockResolvedValueOnce({ session: 2, name: "Second", entries: [] })
    .mockResolvedValueOnce(undefined);
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await screen.findByText("First note");
  await click("Switch vault");
  await screen.findByRole("main", { busy: false });
  expect(screen.getByText("First note")).toBeTruthy();
  await click("Switch vault");
  expect(await screen.findByText(/No folders/)).toBeTruthy();
  expect(screen.queryByText("First note")).toBeNull();
  await click("Close vault");
  expect(await screen.findByText("No vault open")).toBeTruthy();
});

it("can retry after a note disappears", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockRejectedValueOnce("Entry unavailable.").mockResolvedValueOnce("Restored");
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await screen.findByRole("alert");
  await click("Welcome.md");
  expect(await screen.findByText("Restored")).toBeTruthy();
  expect(screen.queryByRole("alert")).toBeNull();
});

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ onCloseRequested: async () => () => {} }),
}));

function typeInto(label: string, value: string) {
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
}

it("previews a new note before saving it in the current folder", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce([]).mockResolvedValueOnce(undefined);
  render(<App />);
  await click("Open vault");
  await click("Notes");
  await screen.findByText(/No folders/);
  await click("New note");
  typeInto("Note name", "Project");
  typeInto("Markdown source", "# Ideas");
  await click("Preview");
  expect(screen.getByRole("heading", { name: "Ideas" })).toBeTruthy();
  expect(command).toHaveBeenCalledTimes(3);
  await click("Save");
  await screen.findByRole("button", { name: "Project.md" });
  expect(command).toHaveBeenLastCalledWith("save_note", {
    session: 1, folders: ["Notes"], name: "Project.md", original: null, text: "# Ideas",
  });
});

it("keeps the original snapshot and line endings when saving with Ctrl+S", async () => {
  const original = "\uFEFF---\r\na: b\r\n---\r\n[[A]]";
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce(original).mockResolvedValueOnce(undefined);
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Edit");
  const source = screen.getByLabelText("Markdown source") as HTMLTextAreaElement;
  typeInto("Markdown source", source.value + "\nMore");
  fireEvent.keyDown(source, { ctrlKey: true, key: "s" });
  await screen.findByRole("button", { name: "Edit" });
  expect(command).toHaveBeenLastCalledWith("save_note", {
    session: 1, folders: [], name: "Welcome.md", original, text: original + "\r\nMore",
  });
});

it("protects a draft and saves a separate copy after a conflict", async () => {
  command.mockResolvedValueOnce("1.0.0").mockResolvedValueOnce(listing)
    .mockResolvedValueOnce("Before").mockRejectedValueOnce("Changed externally")
    .mockResolvedValueOnce(undefined);
  render(<App />);
  await click("Open vault");
  await click("Welcome.md");
  await click("Edit");
  typeInto("Markdown source", "Draft");
  await click("Close vault");
  await click("Cancel");
  await click("Keep editing");
  await click("Save");
  await screen.findByText("Changed externally");
  expect(screen.getByDisplayValue("Draft")).toBeTruthy();
  await click("Save a copy");
  typeInto("Note name", "Copy.md");
  await click("Save");
  await screen.findByRole("button", { name: "Copy.md" });
  expect(command).toHaveBeenLastCalledWith("save_note", {
    session: 1, folders: [], name: "Copy.md", original: null, text: "Draft",
  });
});
