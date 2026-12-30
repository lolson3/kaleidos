import assert from "node:assert/strict";
import { createHash, randomUUID } from "node:crypto";
import { mkdirSync, mkdtempSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { relations, titles } from "./project.mjs";

const check = process.argv[2] === "--check";
assert.equal(process.argv.length, check ? 3 : 2, "Expected no arguments or --check");
const ids = new Map([...titles.keys()].map(key => [key, randomUUID()]));
assert.equal(ids.size, 77);
assert.equal(new Set(titles.values()).size, ids.size);
for (const [a, , b] of relations) assert.ok(ids.has(a) && ids.has(b));
assert.equal(relations.filter(([, kind]) => kind === "contains").length, ids.size - 1);
if (check) {
  console.log("Exhibition graph verified. No files written.");
  process.exit(0);
}

const root = mkdtempSync(join(tmpdir(), "kaleidos-exhibition-"));
const vault = randomUUID();
const meta = join(root, ".kaleidos");
const objects = join(meta, "history", "objects");
mkdirSync(objects, { recursive: true });
mkdirSync(join(root, "Exhibition"));
const write = (file, data) => writeFileSync(file,
  typeof data === "string" ? data : JSON.stringify(data, null, 2), { flag: "wx" });
const hash = text => createHash("sha256").update(text).digest("hex");
const nodes = [];
for (const [key, title] of titles) {
  const path = "Exhibition/" + title + ".md";
  const file = join(root, path);
  const reference = key === "assembly" ? "Materials" : key === "project" ? "Components" : "Exhibition";
  const text = ["---", "type: Workstream", 'status: "Draft"', "---", "", "# " + title, "",
    "Review " + title.toLowerCase() + " for the exhibition opening.", "", "See [[" + reference + "]].", ""].join("\n");
  write(file, text);
  const { dev, ino } = statSync(file, { bigint: true });
  const id = ids.get(key);
  nodes.push({ id, path, evidence: [process.platform === "win32" ? "win" : "unix", dev, ino].join(":") });
  if (key === "project") {
    const previous = text.replace("opening", "preview");
    const timestamp = Date.UTC(2000, 0, 1);
    const change = (BigInt(timestamp) * 1000000n).toString(16).padStart(24, "0") + hash(text).slice(0, 16);
    write(join(objects, hash(previous)), previous);
    write(join(objects, hash(text)), text);
    write(join(meta, "history", change + ".json"), { id: change, node_id: id, path,
      timestamp, origin: "Human", operation: "Edit", before: hash(previous), after: hash(text), restored_from: null });
  }
}
const edges = relations.map(([from, predicate, to], i) => ({
  id: randomUUID(), from: ids.get(from), to: ids.get(to), predicate,
  changes: [{ id: randomUUID(), actor: "Human", timestamp: 1000 + i, active: true }],
}));
write(join(meta, "identity.json"), { version: 1, vault, revision: randomUUID(), nodes, retired_paths: [] });
write(join(meta, "relationships.json"), { version: 1, vault, edges });
console.log(root);
