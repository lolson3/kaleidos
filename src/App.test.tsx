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
