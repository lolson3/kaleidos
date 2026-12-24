import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { App } from "./App";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const command = vi.mocked(invoke);

afterEach(() => {
  cleanup();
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
  expect(screen.queryByRole("button")).toBeNull();
  expect(command).toHaveBeenCalledTimes(2);
  resolve("4.0.0");
  expect(await screen.findByText("Version 4.0.0")).toBeTruthy();
  expect(screen.queryByText(/Couldn’t load version/)).toBeNull();
});
