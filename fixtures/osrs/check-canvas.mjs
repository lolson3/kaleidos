import { JSDOM, VirtualConsole } from "jsdom";
import assert from "node:assert/strict";

export function checkCanvas(html) {
  const errors = [];
  let result;
  const log = new VirtualConsole();
  log.on("jsdomError", err => errors.push(err.message));
  // Run only the repository-owned template, with an inert download sink.
  const { window } = new JSDOM(html, {
    runScripts: "dangerously", virtualConsole: log,
    beforeParse(w) {
      w.scrollTo = () => {};
      w.URL.createObjectURL = () => "blob:fixture";
      w.URL.revokeObjectURL = () => {};
      w.HTMLAnchorElement.prototype.click = () => {};
      w.Blob = class { constructor(parts) { result = JSON.parse(parts.join("")); } };
    },
  });
  const { document } = window;
  const el = id => document.getElementById(id);
  try {
    assert.deepEqual(errors, []);
    assert.ok(el("relations").querySelector("details"));
    el("full").click();
    const full = result;
    for (const change of full.history) {
      assert.match(change.id, /^[0-9a-f]{40}$/);
      assert.equal(BigInt("0x" + change.id.slice(0, 24)) / 1_000_000n, BigInt(change.timestamp));
    }
    assert.equal(Object.keys(full.nodes).length, full.layout.placements.length);
    for (const key of ["skills","mine","lead"]) {
      const card = [...el("grid").children].find(c => c.querySelector("b").textContent === full.nodes[key].title);
      assert.ok(card, key);
      card.click();
      assert.equal(el("focus").querySelector("h2").textContent, full.nodes[key].title);
    }
    for (const scope of full.cases.scopes) {
      window.location.hash = "scope-" + scope.id;
      window.onhashchange();
      el("part").click();
      assert.deepEqual(Object.keys(result.nodes), scope.focus);
      assert.equal(result.scope.id, scope.id);
      for (const [a, , b] of result.connections) {
        for (const k of [a,b]) assert.equal((result.nodes[k] ?? result.boundary[k]).id, full.nodes[k].id);
      }
    }
    el("search").value = "Stardust";
    el("search").oninput();
    el("part").click();
    assert.deepEqual(Object.keys(result.nodes), ["dust"]);
    assert.deepEqual(errors, []);
    console.log("Canvas navigation, aggregation, search, full and seven scoped exports passed.");
  } finally { window.close(); }
}
