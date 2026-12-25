// This program operates only on the disposable primary test vault. No game rules live in the app.
import assert from "node:assert/strict";
import { createHash, randomUUID } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { check } from "./verify.mjs";

const source = dirname(fileURLToPath(import.meta.url));
const read = name => readFileSync(join(source, name), "utf8").replaceAll("\r\n", "\n");
const json = name => JSON.parse(read(name + ".json"));
const paths = json("notes/paths");
const model = json("model");
const cases = json("scenarios");
const calculations = json("calculations");
const hash = text => createHash("sha256").update(text).digest("hex");
function uuid(key) {
  const bytes = createHash("sha1").update(Buffer.from("6ba7b8119dad11d180b400c04fd430c8", "hex"))
    .update("urn:kaleidos:fixture:osrs:v1:" + key).digest().subarray(0, 16);
  bytes[6] = (bytes[6] & 15) | 80;
  bytes[8] = (bytes[8] & 63) | 128;
  return bytes.toString("hex").replace(/^(.{8})(.{4})(.{4})(.{4})(.*)$/, "$1-$2-$3-$4-$5");
}
const vault = uuid("vault");
const entries = Object.entries(model.nodes);
for (const [key, node] of entries) {
  node.path = paths[key];
  assert.match(node.path, /^(?!.*(?:^|\/)\.)(?!.*[:\\]).+\.md$/);
  const markdown = read("notes/" + node.path);
  const [, header, title, summary] = markdown.match(/^---\n([\s\S]+?)\n---\n\n# ([^\n]+)\n\n([^\n]+)/) ?? [];
  assert.ok(summary, node.path);
  const properties = Object.fromEntries(header.split("\n").map(line => {
    const i = line.indexOf(": ");
    const field = line.slice(0, i);
    const value = line.slice(i + 2);
    return [field, field === "type" ? value : JSON.parse(value)];
  }));
  Object.assign(node, { id: uuid("node:" + key), title, summary, properties, markdown });
}
const { nodes } = model;
check(model, cases, calculations);
const stamp = Date.UTC(2000, 0, 1); // Reserved synthetic baseline, never an account observation.
const edges = model.relations.map(([a, predicate, b], i) => {
  const id = uuid([a, predicate, b].join(":"));
  return { id, from: nodes[a].id, predicate, to: nodes[b].id,
    changes: [{ id: uuid("revision:" + id), actor: "Human", timestamp: stamp + i, active: true }] };
});
const layout = {
  levels: model.levels, start: "account", expanded: ["account"], columns: 3,
  placements: entries.map(([key, n], index) => ({ nodeId: n.id, key, group: n.parent, level: n.level, order: index })),
};
const fixture = { format: 1, vault, synthetic: "Test seed only. All changes dated 2000-01-01 UTC are synthetic initialization or comparison fixtures. Human is the native manual actor.", source: model.source };
const review = nodes.road;
const previous = review.markdown.replace("## Reorder freely",
  "## Synthetic test alternative\n\nPreview Mining before Sailing to test a lower-attention week. This is a disposable comparison, never an accepted account decision.\n\n## Reorder freely");
assert.notEqual(previous, review.markdown);
// Native history sorts the 24-digit nanosecond prefix before its 16-digit tie breaker.
const changeId = (BigInt(stamp + 1000) * 1_000_000n).toString(16).padStart(24, "0")
  + hash("osrs-roadmap-review").slice(0, 16);
const history = { id: changeId, node_id: review.id,
  path: review.path, timestamp: stamp + 1000, origin: "Human", operation: "Edit",
  before: hash(previous), after: hash(review.markdown), restored_from: null };
const packet = { ...fixture, name: model.name, nodes, edges, references: model.references, layout,
  calculations, cases, history: [{ ...history, beforeMarkdown: previous }] };
const mode = process.argv[2];
assert.ok(process.argv.length <= 3 && [undefined, "--check", "--reset"].includes(mode), "Use --check or --reset");
console.log(entries.length, "entities,", edges.length, "typed edges,", model.references.length,
  "associations,", calculations.calculations.length, "calculation fixtures,", cases.scopes.length, "scopes");
const canvas = read("canvas.html").replace("/*SEED*/", () => JSON.stringify(packet).replaceAll("<", "\\u003c"));
if (mode === "--check") {
  const { checkCanvas } = await import("./check-canvas.mjs");
  checkCanvas(canvas);
  process.exit(0);
}

const local = resolve(source, "../../.local");
function folder(dir) {
  if (!existsSync(dir)) mkdirSync(dir);
  const s = lstatSync(dir);
  assert.ok(s.isDirectory() && !s.isSymbolicLink(), "Refusing linked or invalid directory " + dir);
  return dir;
}
const parent = folder(join(folder(local), "vault-smoke"));
const target = join(parent, "OSRS Account Progression");
const marker = ".kaleidos/testing/fixture.json";
if (existsSync(target)) {
  folder(target);
  assert.equal(mode, "--reset", "Already installed. Use npm run vault:reset to archive and recreate.");
  folder(join(target, ".kaleidos"));
  folder(join(target, ".kaleidos/testing"));
  assert.equal(JSON.parse(readFileSync(join(target, marker), "utf8")).vault, vault,
    "Refusing to replace an unmarked vault.");
}
const stage = join(local, ".seed-" + randomUUID());
mkdirSync(stage);
function write(name, content) {
  const path = resolve(stage, name);
  assert.ok(path.startsWith(stage + sep));
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, typeof content === "string" ? content : JSON.stringify(content, null, 2) + "\n", { flag: "wx" });
  return path;
}
const bindings = entries.map(([, { path, id, markdown }]) => {
  const { dev, ino, nlink } = statSync(write(path, markdown), { bigint: true });
  assert.ok(ino && nlink === 1n);
  return { path, id, evidence: [process.platform === "win32" ? "win" : "unix", dev, ino].join(":") };
});
write(".kaleidos/identity.json", { version: 1, vault, revision: randomUUID(), nodes: bindings, retired_paths: [] });
write(".kaleidos/relationships.json", { version: 1, vault, edges });
write(".kaleidos/history/" + history.id + ".json", history);
write(".kaleidos/history/objects/" + history.before, previous);
write(".kaleidos/history/objects/" + history.after, review.markdown);
write(marker, fixture);
for (const [name, data] of Object.entries({ layout, calculations, scenarios: cases, "seed-export": packet })) {
  write(".kaleidos/testing/" + name + ".json", data);
}
write("Canvas.html", canvas);
let archive;
if (existsSync(target)) {
  archive = join(folder(join(local, "vault-archive")), basename(target) + "-" + randomUUID());
  try { renameSync(target, archive); }
  catch (cause) {
    throw new Error("Close the vault in Kaleidos before resetting. Previous folder unchanged. Staged copy: " + stage, { cause });
  }
  console.log("Previous working vault kept at", archive);
}
try { renameSync(stage, target); }
catch (error) {
  if (archive && !existsSync(target)) renameSync(archive, target);
  throw error;
}
console.log("Open vault:", target);
console.log("Browse the seed snapshot:", join(target, "Canvas.html"));
