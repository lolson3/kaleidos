// Runs exclusively in the experimental window with --workspace --smoke.
import { panKey } from "./pan";
import { waitForRecovery } from "./recovery";
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const button = text => [...document.querySelectorAll("button")].find(el =>
  el.textContent.trim() === text && el.getClientRects().length && !el.disabled);
async function waitFor(check, name) {
  for (let i = 0; i < 100; i++) {
    const result = check();
    if (result) return result;
    await sleep(50);
  }
  throw Error("Timeout: " + name + " " + (document.querySelector('[role="alert"]')?.textContent ?? ""));
}
async function click(text) {
  (await waitFor(() => button(text), text)).click();
  await sleep(150);
}

export async function run(probe) {
  const ready = async () => {
    await waitFor(() => document.querySelector(".gpu-slot[data-state=ready]")?.clientHeight, "viewport");
    await sleep(200);
    await waitForRecovery(probe);
    await probe("check");
  };
  await click("Open vault");
  await click("Graph");
  await ready();
  const list = document.querySelector('[aria-label="Inspect graph"]');
  const selection = (total, hidden) => waitFor(() =>
    document.querySelector(".selection summary")?.textContent === total + " selected · " + hidden + " hidden",
    "selection " + total + "/" + hidden);
  const selector = () => document.querySelector('[aria-label="Visible layer"]');
  const planeLabel = () => selector()?.selectedOptions[0]?.textContent;
  const settings = async show => {
    if (button("Settings").getAttribute("aria-expanded") !== String(show)) await click("Settings");
  };
  async function step(layer, count) {
    selector().value=String(layer-1);
    selector().dispatchEvent(new Event("change",{bubbles:true}));
    await waitFor(() => planeLabel() === "Layer "+layer+" of "+count, "layer " + layer);
    await ready();
  }
  const graph = document.querySelector(".gpu-trial");
  if (graph.querySelector(".gpu-slot").clientHeight < 0.85*graph.clientHeight || list.getClientRects().length) throw Error("Persistent controls");
  if (await probe("fixture") === "spatial") {
    if (selector().disabled || list.options.length < 5) throw Error("Missing fixture hierarchy");
    await probe("capture");
    await probe("orbit");
    await probe("capture");
    await probe("stack-side");
    await probe("capture");
    await probe("fit");
    await probe("layer-up");
    await waitFor(()=>planeLabel()==="All layers","fixture stack");
    await ready();
    await probe("capture");
    await probe("bench");
    await probe("stack-top");
    await probe("capture");
    await probe("stack-side");
    await probe("capture");
    await probe("fit");
    await probe("select 0");
    await ready();
    await probe("capture");
    await probe("read");
    await probe("capture");
    await probe("check");
    await settings(true);
    const previous = JSON.parse(await probe("inspect"))[2];
    graph.querySelector(".layout-settings summary").click();
    graph.querySelector('input[name="gap"]').value="78";
    graph.querySelector('input[name="references"]').value="0.5";
    await click("Apply layout settings");
    await ready();
    const updated=JSON.parse(await probe("inspect"))[2];
    if (updated===previous || JSON.parse(updated).at(-1).gap!==78) throw Error("Layout settings ignored");
    await settings(false);
    return;
  }
  if (await probe("fixture") === "flat") {
    if (planeLabel() !== "Layer 1 of 1" || !selector().disabled) throw Error("Flat plane controls");
    if (list.options.length !== 4 || !list.options[3].text.includes("references")) throw Error("Expected two notes with a direct reference");
    await probe("marquee");
    await selection(2, 0);
    await probe("pick");
    await ready();
    await probe("capture");
    const position=()=>document.querySelector(".placement output")?.textContent;
    const original=position();
    const camera=await probe("camera");
    await probe("cancel-card");
    if (position()!==original) throw Error("Escape moved card");
    await probe("drag-card");
    await waitFor(()=>position()!==original,"free movement");
    const moved=position();
    await selection(2,0);
    if(camera!==await probe("camera")) throw Error("Camera moved");
    await click("Pin");
    await waitFor(()=>button("Unpin"),"pinned");
    await probe("capture");
    await settings(true);
    const refs=document.querySelectorAll(".gpu-trial .actions input[type=checkbox]")[1];
    refs.click();await ready();
    if(list.options.length!==3 || position()!==moved || !button("Unpin")) throw Error("Filter changed placement");
    refs.click();await ready();
    await click("Reflow unpinned");
    if(position()!==moved) throw Error("Lost pin");
    await settings(false);
    await click("Unpin");
    document.querySelector('[aria-label="Move left"]').click();
    await waitFor(()=>position()!==moved,"keyboard adjustment");
    document.querySelector(".selection summary").click();
    await click("Clear selection");
    await waitFor(()=>!document.querySelector(".selection"), "selection cleared");
    await probe("pick");
    await waitFor(() => document.querySelector(".inspection")?.textContent.includes("Flat preview"), "flat card");
    await click("Alpha");
    await probe("suspended");
    await click("Graph");
    await ready();
    await click("Close vault");
    await probe("suspended");
    return;
  }
  if (!document.querySelector(".gpu-trial .actions").textContent.includes("8 blocks")) throw Error("Missing overview");
  const requirement = () => [...list.options].find(o => o.text.includes("Equipment and Unlocks → requires ×5 → Resources"));
  if (!requirement()) throw Error("Missing five requirements: "+list.innerText);
  await settings(true);
  const rollup = document.querySelector(".gpu-trial input[type=checkbox]");
  const predicate = document.querySelectorAll(".gpu-trial input[type=checkbox]")[2];
  const originalScene=JSON.parse(await probe("inspect"))[2];
  await probe("delay-layout");
  predicate.click();
  await waitFor(() => !requirement(), "hidden requirements");
  await sleep(100);
  if (await probe("recovery") !== "Arranging") throw Error("Window did not respond during layout");
  await probe("suspended");
  predicate.click();
  await waitFor(requirement, "requirements visible");
  await ready();
  if (JSON.parse(await probe("inspect"))[2] !== originalScene) throw Error("Stale geometry after filter change");
  rollup.click();
  await waitFor(() => !requirement(), "direct relationships");
  rollup.click();
  await waitFor(requirement, "restored relationships");
  await settings(false);
  await ready();
  await probe("capture");
  await probe("orbit");
  await probe("capture");
  await probe("fit");
  await probe("layer-up");
  await waitFor(()=>planeLabel()==="All layers","Shift-wheel stack");
  await ready();
  if(!document.querySelector(".gpu-trial .actions").textContent.includes("76 blocks")) throw Error("Incomplete stack");
  await probe("capture");
  await probe("bench");
  await probe("stack-top");
  await probe("capture");
  await probe("stack-side");
  await probe("capture");
  await probe("fit");
  await probe("select 0");
  await ready();
  await probe("capture");
  await probe("select -1");
  await probe("layer-down");
  await waitFor(()=>planeLabel()==="Layer 1 of 3","Shift-wheel overview");
  await ready();
  await probe("layer-down");
  await waitFor(()=>planeLabel()==="Layer 2 of 3","Shift-wheel next");
  await ready();
  await step(3,3);
  await probe("capture");
  await step(2,3);
  await probe("capture");
  await selectNote("Mining");
  await click("Zoom to note");
  await probe("capture");
  await probe("orbit");
  await probe("capture");
  await probe("fit");
  await click("Dismiss");
  await step(1,3);
  await probe("pick-route");
  await waitFor(()=>document.querySelector(".inspection code")?.textContent, "inspected relationship member");
  await probe("fit");
  const initial = await probe("inspect");
  await probe("gestures");
  await probe("tab");
  await probe("focus");
  const press = { key: "d", target: document.body };
  if (panKey(press) !== "D" || panKey({...press, ctrlKey:true}) ||
      panKey({...press, isComposing:true}) || panKey({...press, repeat:true}) ||
      ["input","textarea","select"].some(tag => panKey({...press, target:document.createElement(tag)}))) {
    throw Error("Incorrect WASD routing");
  }
  const framesBefore = Number(await probe("frames"));
  const startPan=await probe("camera");
  await probe("pan-start");
  await sleep(160);
  const midPan=await probe("camera");
  await sleep(160);
  await probe("pan-end");
  if (Number(await probe("frames")) - framesBefore < 5) throw Error("Pan failed to present continuous frames");
  if(startPan===midPan || midPan===await probe("camera")) throw Error("WASD did not sustain movement");
  await sleep(550);
  const settled=await probe("camera");
  await sleep(100);
  if(settled!==await probe("camera")) throw Error("Pan did not stop");
  await probe("pan-start");
  await sleep(60);
  await probe("pan-leave");
  await probe("focus");
  const afterLeave = await probe("camera");
  await sleep(100);
  if (afterLeave !== await probe("camera")) throw Error("Hover pan continued outside graph");
  await probe("fit");
  await probe("in");
  if (initial === await probe("inspect")) throw Error("Zoom failed");
  await probe("fit");
  await probe("pick");
  await settings(true);
  await click("Keyboard");
  await probe("pan-leave");
  for (const [key, expected] of [["up",0],["down",1],["down",2],["up",1]]) {
    if (!(await probe(key)).includes("Some(" + expected + ")")) throw Error("Keyboard selection failed");
  }
  await probe("tab");
  await sleep(150);
  await probe("focus");
  await click("Diagnostics");
  await waitFor(() => document.activeElement?.getAttribute("aria-label") === "Focus test", "dialog focus");
  await probe("suspended");
  const input = document.activeElement;
  for (const [type, expected] of [["compositionstart","Composing"],["compositionend","Composition ended"]]) {
    input.dispatchEvent(new CompositionEvent(type, { bubbles: true }));
    await waitFor(() => document.querySelector("dialog output")?.textContent === expected, type);
    if (document.activeElement !== input) throw Error("Lost composition focus");
  }
  await click("Return to graph");
  await settings(false);
  await ready();
  await probe("modal-check");
  await ready();
  const initialRatio = devicePixelRatio;
  for (const percent of [100,125,150,200]) {
    await probe("scale-" + percent);
    await waitFor(() => Math.abs(devicePixelRatio - percent / 100) < 0.01, "pixel ratio " + percent);
    await ready();
    await probe("pick");
  }
  await probe("zoom-reset");
  await waitFor(() => devicePixelRatio === initialRatio, "WebView zoom reset");
  await ready();
  await probe("minimum");
  await sleep(400);
  await ready();
  const trial = document.querySelector(".gpu-trial");
  if (trial.scrollHeight > trial.clientHeight + 1 || trial.scrollWidth > trial.clientWidth + 1) throw Error("Minimum size overflow");
  await probe("narrow");
  await sleep(400);
  await ready();
  const targetScale = await probe("monitor");
  if (targetScale !== "skip") {
    await waitFor(() => Math.abs(devicePixelRatio - parseFloat(targetScale)) < 0.01, "monitor change");
    await ready();
    if (await probe("location") !== targetScale) throw Error("Monitor transfer failed");
    await probe("pick");
  }
  async function interruptibleReset() {
    await probe("reset");
    if (await probe("recovery") !== "Preparing") throw Error("Window did not respond during recovery");
  }
  const expected = "Some(" + requirement().value + ")";
  await probe("select " + requirement().value);
  await waitFor(() => document.querySelectorAll(".inspection code").length === 5, "contributors");
  await ready();
  await interruptibleReset();
  await probe("wide");
  await ready();
  if (!(await probe("status")).includes(expected)) throw Error("Recovery lost selection");
  async function cancelDuringRecovery(label) {
    await interruptibleReset();
    await click(label);
    await probe("suspended");
    const frames = await probe("frames");
    await waitForRecovery(probe);
    if (await probe("frames") !== frames) throw Error("Stale worker rendered after " + label);
    await probe("suspended");
  }
  await cancelDuringRecovery("Crystal Equipment");
  await click("Edit");
  const editor = await waitFor(() => document.querySelector("textarea"), "editor");
  const draft = editor.value + "\nG0 draft";
  Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value").set.call(editor, draft);
  editor.dispatchEvent(new Event("input", { bubbles: true }));
  await waitFor(() => document.querySelector(".editor span")?.textContent === "Unsaved", "draft");
  if (button("Graph")) throw Error("Navigation unlocked while editing");
  await probe("narrow");
  await sleep(400);
  await probe("suspended");
  await probe("close-request");
  await click("Keep editing");
  if (editor.value !== draft || !editor.isConnected) throw Error("Draft lost");
  await click("Cancel");
  await click("Discard");
  await click("Graph");
  await ready();
  if (!(await probe("status")).includes(expected)) throw Error("Lost selection");
  await interruptibleReset();
  await click("Crystal Shards");
  await probe("suspended");
  await click("Graph");
  await ready();
  if (!(await probe("status")).includes(expected)) throw Error("Lost selection after rapid re-entry");
  const path = () => document.querySelector('[aria-label="Group path"]').textContent;
  async function selectNote(name) {
    const inspector = await waitFor(() => document.querySelector('[aria-label="Inspect graph"]:enabled'), "current scene inspector");
    const option = [...inspector.options].find(o => o.text.endsWith("/" + name + ".md"));
    if (!option) throw Error("Missing " + name);
    inspector.value = option.value;
    inspector.dispatchEvent(new Event("change", { bubbles:true }));
    await waitFor(() => document.querySelector(".inspection")?.textContent.includes(name), name);
    await ready();
  }
  const state = async () => [path(), await probe("inspect"), await probe("camera")].join("|");
  await step(3,3); await step(1,3);
  const rootPath = path();
  await step(2,3);
  await selectNote("Mining");
  await probe("ctrl-pick");
  await selection(1, 0);
  await selectNote("Sailing");
  await settings(true);
  await click("Keyboard");
  await probe("space");
  await probe("tab");
  await settings(false);
  await selection(2, 0);
  await click("Deselect");
  await selection(1, 0);
  await click("Select");
  await selection(2, 0);
  await selectNote("Crystal Equipment");
  const oldPosition = document.querySelector(".placement output").textContent;
  document.querySelector('[aria-label="Move left"]').click();
  await waitFor(() => document.querySelector(".placement output").textContent !== oldPosition, "moved crystal group");
  await probe("in");
  const middle = await state();
  await step(3,3);
  await selection(2, 2);
  if (path() !== rootPath) throw Error("Wrong plane boundary or focus");
  await selectNote("Bowfa Corruption");
  await step(2,3);
  await selection(2, 0);
  await waitFor(() => button("Enter group"), "previous selection");
  if (middle !== await state()) throw Error("Previous lost plane state");
  await click("Enter group");
  await ready();
  if (planeLabel() !== "Layer 1 of 1") throw Error("Group depth was not rebased");
  await selection(2, 2);
  await click("Back");
  await ready();
  await waitFor(() => button("Enter group"), "middle selection");
  if (middle !== await state()) throw Error("Back lost middle plane");
  await step(1,3);
  const parents = [];
  for (const group of ["Equipment and Unlocks", "Crystal Equipment"]) {
    await selectNote(group);
    await probe("in");
    parents.push(await state());
    await click("Enter group");
    await ready();
    if (!path().endsWith(group)) throw Error("Missing breadcrumb " + group);
  }
  await selectNote("Bowfa Corruption");
  if (button("Enter group")) throw Error("Leaf offered navigation");
  await click("Bowfa Corruption");
  await probe("suspended");
  await click("Graph");
  await ready();
  if (!path().endsWith("Crystal Equipment")) throw Error("Lost focus after tab switch");
  await selection(2, 2);
  for (const parent of parents.reverse()) {
    await click("Back");
    await ready();
    await waitFor(() => button("Enter group"), "restored selection");
    if (parent !== await state()) throw Error("Lost parent state " + parent + " vs " + await state());
  }
  await click("Enter group");
  await ready();
  await step(2,2);
  await click("Back");
  await ready();
  await waitFor(() => button("Enter group"), "parent after stepping");
  if (parents.at(-1) !== await state()) throw Error("Back did not skip local steps");
  await step(2,3);
  await settings(true);await click("Reindex");await settings(false);
  await waitFor(() => document.querySelector(".gpu-trial .actions")?.textContent.includes("8 blocks"), "refreshed overview");
  await ready();
  if (button("Back") || !document.querySelector(".gpu-trial .actions")?.textContent.includes("8 blocks")) throw Error("Refresh retained focus");
  await selection(2, 2);
  document.querySelector(".selection summary").click();
  const review = document.querySelector(".selection");
  for (const name of ["Mining", "Sailing"]) {
    if (!review.textContent.includes("/" + name + ".md")) throw Error("Missing selection " + name);
  }
  review.querySelector('[aria-label$=".md"]').click();
  await selection(1, 1);
  await selectNote("Equipment and Unlocks");
  await click("Pin");
  await waitFor(() => button("Unpin"), "tracked pin");
  const pinned = JSON.parse(await probe("inspect"))[4];
  await ready();
  await cancelDuringRecovery("Close vault");
  if (JSON.parse(await probe("inspect"))[3].length) throw Error("Selection leaked on close");
  if (!(await probe("status")).includes("Pick None")) throw Error("Stale vault selection");
  await waitFor(() => button("Open vault"), "close");
  await probe("suspended");
  await click("Open vault");
  await click("Graph");
  await ready();
  await selectNote("Equipment and Unlocks");
  const reopened=JSON.parse(await probe("inspect"));
  if (!reopened[4].pinned || JSON.stringify(pinned)!==JSON.stringify(reopened[4]) || reopened[3].length)
    throw Error("Tracked placement or session isolation failed after reopening");
  await click("Close vault");
  await probe("suspended");
}
