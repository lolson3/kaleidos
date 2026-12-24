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

const snapshot = {
  nodes: ["Welcome.md", "Notes/Plan.md", "Next.md", "Isolated.md"],
  edges: [["Notes/Plan.md", "Welcome.md"], ["Welcome.md", "Next.md"]],
  skipped: 0, unresolved: 1,
};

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
