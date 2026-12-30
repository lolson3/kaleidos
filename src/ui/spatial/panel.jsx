import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import "./style.css";
import { waitForRecovery } from "./recovery";

const command = action => invoke("probe", { action });
const pause = ms => new Promise(resolve => setTimeout(resolve, ms));

function Panel() {
  const [status, report] = useState("Opening native surface…");
  const [hidden, hide] = useState(false);
  const [working, lock] = useState(false);
  async function run(action) {
    lock(true);
    try {
      const result = await command(action);
      report(result);
      if (action === "reset") await waitForRecovery(command);
      if (action === "hide" || action === "show") hide(action === "hide");
    } catch (e) { report(String(e)); }
    finally { lock(false); }
  }
  useEffect(() => {
    let alive = true;
    let timer;
    async function start() {
      if (await invoke("smoke")) {
        try {
          for (const action of ["init","capture","sample","pick","tab","focus","narrow","sample","hide","suspended","show","minimize","restore","reset","sample","pick","wide","check"]) {
            await command(action);
            if (action === "reset") await waitForRecovery(command);
            await pause(250);
          }
          await command("pass");
        } catch (e) { report(String(e)); await command("fail"); }
        return;
      }
      await run("init");
      timer = setInterval(async () => {
        const status = await command("status").catch(String);
        if (alive) report(status);
      }, 800);
    }
    start().catch(e => report(String(e)));
    return () => { alive = false; clearInterval(timer); };
  }, []);
  return <>
    <small>KALEIDOS / G0</small>
    <h1>Spatial host</h1>
    <p>Exhibition · Sample data</p>
    <p>Pick either block or the line between them. Press Tab to return here.</p>
    <button disabled={working} onClick={() => run(hidden ? "show" : "hide")}>{hidden ? "Show graph" : "Hide graph"}</button>
    <button disabled={working || hidden} onClick={() => run("sample")}>Measure 24 frames</button>
    <button disabled={working || hidden} onClick={() => run("reset")}>Recreate device</button>
    <button disabled={working} onClick={() => run("dialog")}>Test dialog</button>
    <input aria-label="Keyboard focus test" placeholder="Test typing here" />
    <pre>{status}</pre>
  </>;
}
createRoot(document.getElementById("root")).render(<Panel />);
