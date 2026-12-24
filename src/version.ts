import { invoke } from "@tauri-apps/api/core";

export async function readVersion(): Promise<string> {
  const version = await invoke<unknown>("app_version");
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+([-+][\w.+-]+)?$/.test(version)) {
    throw new Error("Invalid application version");
  }
  return version;
}
