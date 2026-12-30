import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";

if (isTauri() && getCurrentWebview().label === "panel") {
  await import("./spatial/main.js");
} else {
  await import("./desktop");
}
