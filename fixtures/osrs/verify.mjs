import assert from "node:assert/strict";

// Fixed acceptance examples for this dataset. The formula descriptions are never executed.
export function check({ nodes, relations, references }, cases, { calculations }) {
  const entries = Object.entries(nodes);
  const ids = new Set();
  const names = new Map();
  const fields = {};
  for (const [key, n] of entries) {
    assert.ok(!ids.has(n.id), key);
    ids.add(n.id);
    const name = n.path.split("/").at(-1).slice(0, -3).toLowerCase();
    assert.ok(!names.has(name), name);
    names.set(name, key);
    assert.ok(n.markdown.split("---\n")[1].length < 512, n.path);
    assert.ok(!n.markdown.split("---\n")[1].includes("[["), "Nested arrays need whitespace to avoid a wikilink in " + n.path);
    assert.ok(n.summary.length <= 320, key);
    const ancestors = new Set();
    for (let p = key; p; p = nodes[p].parent) {
      assert.ok(nodes[p] && !ancestors.has(p), p);
      ancestors.add(p);
    }
    assert.ok(ancestors.has("account"));
    for (const [origin, group] of Object.entries(n.properties)) {
      if (typeof group !== "object") continue;
      for (const [field, value] of Object.entries(group)) {
        assert.ok(!Object.hasOwn(fields, key + "." + field), key + "." + field);
        if (origin === "unknown") assert.equal(value, null);
        fields[key + "." + field] = value;
      }
    }
  }
  assert.equal(new Set(entries.map(([, n]) => n.properties.type)).size, 12);
  const links = new Set();
  for (const [key, n] of entries) {
    for (const match of n.markdown.matchAll(/\[\[([^|\]]+)(?:\|[^\]]+)?\]\]/g)) {
      const dest = names.get(match[1].toLowerCase());
      assert.ok(dest, match[1]);
      links.add(key + "/" + dest);
    }
  }
  const all = [...relations, ...references];
  assert.equal(new Set(all.map(row => row.join("/"))).size, all.length);
  assert.equal(relations.filter(([, kind]) => kind === "contains").length, entries.length - 1);
  for (const [from, kind, to] of all) {
    assert.ok(nodes[from] && nodes[to] && from !== to && links.has(from + "/" + to), from + "/" + to);
    if (kind === "contains") assert.equal(nodes[to].parent, from);
  }
  assert.equal(cases.scopes.length, 7);
  assert.equal(cases.cases.length, 14);
  for (const { kind, focus, discover } of cases.scopes) {
    assert.ok([...focus, ...discover].every(k => nodes[k]));
    assert.ok(discover.every(k => !focus.includes(k)));
    if (kind !== "subgraph") continue;
    const seen = new Set([focus[0]]);
    for (const _ of focus) for (const [a, , b] of all) {
      if (focus.includes(a) && focus.includes(b) && (seen.has(a) || seen.has(b))) {
        seen.add(a); seen.add(b);
      }
    }
    assert.equal(seen.size, focus.length, focus.join(", "));
  }
  const outputs = new Map(calculations.map(rule => [rule.output, rule]));
  assert.equal(outputs.size, calculations.length);
  for (const { output, inputs, expected } of calculations) {
    for (const input of inputs) assert.ok(Object.hasOwn(fields, input) || outputs.has(input), input);
    if (Object.hasOwn(fields, output)) assert.deepEqual(fields[output], expected, output);
    else assert.ok(nodes[output.split(".")[0]]);
  }
  for (const test of cases.proposals) {
    assert.deepEqual(fields[test.field], test.before, test.field);
    assert.ok(cases.scopes.some(s => s.id === test.scope));
  }
  const v = key => fields[key];
  const gap = (target, stock) => Math.max(0, target - stock);
  const remaining = gap(v("mine.target_xp"), v("mine.current_xp"));
  assert.equal(remaining, 3564940);
  assert.equal(remaining - v("lead.hours") * v("lead.xp_per_hour"), v("lead.implied_prior_xp"));
  assert.equal(v("dust.opening") + v("stars.additional_dust"), v("dust.target"));
  assert.equal(gap(v("dust.target"), v("dust.balance")), v("dust.remaining"));
  assert.equal(v("prif.xp") + v("ardy.xp"), v("agility.remaining_xp"));
  assert.equal(v("batch.full_batches") * v("batch.batch") + v("batch.tail"), v("craft.staff_count"));
  assert.equal(v("craft.staff_count") / v("alchemy.items_per_hour"), v("alchemy.casting_hours"));
  assert.equal(v("black.marks_per_piece") * v("black.pieces_in_estimate"), v("black.full_marks"));
  for (const i of [0,1]) {
    const hours = v("prif.hours")[i] + v("ardy.hours")[i];
    assert.equal(hours, v("mixed.hours")[i]);
    assert.equal(hours + v("sail.hours")[i] + v("hunt.hours")[i] + v("mine.hours"), v("road.mixed_hours")[i]);
    assert.equal(gap(v("craft.staff_count"), hours * v("alchemy.items_per_hour")),
      v(i ? "overlap.long_window_tail" : "overlap.short_window_tail"));
  }
  const [route, xp, dust] = cases.proposals;
  for (const [key, expected] of [[route.after, route.expect], [route.alternative, route.alternativeExpect]]) {
    const yieldCount = v(key + ".shards");
    const projected = route.given["shards.balance"] + yieldCount + route.given["shards.other_gains"];
    assert.equal(projected, expected["shards.projected_balance"]);
    assert.equal(gap(v("shards.required"), projected), expected["shards.shortfall"]);
    assert.equal(gap(v("shards.required"), yieldCount),
      v(key === "mixed" ? "shards.mixed_gap_before_stock" : "shards.prif_gap_before_stock"));
  }
  assert.equal((v("mine.target_xp") - xp.after - xp.given["stars.future_xp"] - xp.given["iron.future_xp"])
    / v("lead.xp_per_hour"), xp.expect["lead.forecast_hours"]);
  assert.equal(gap(v("dust.target"), dust.after), dust.expect["dust.remaining"]);
  assert.equal(gap(v("dust.target"), dust.alternative), dust.alternativeExpect["dust.remaining"]);
  assert.equal(v("shards.balance"), null);
  assert.equal(v("choice.selection"), null);
}
