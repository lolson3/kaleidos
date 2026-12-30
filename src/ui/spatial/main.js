import { invoke } from "@tauri-apps/api/core";

if (await invoke("workspace")) {
  await import("./workspace.jsx");
} else {
  await import("./panel.jsx");
}
