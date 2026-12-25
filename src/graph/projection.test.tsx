import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import model from "../../fixtures/osrs/model.json";
import { Graph } from "../Graph";
import { snapshot, type Index, type Predicate } from "./model";
import { project, type Projection, type View } from "./projection";
import { bands } from "./layout";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
afterEach(() => { cleanup(); vi.mocked(invoke).mockReset(); });

const paths = Object.fromEntries(Object.keys(model.nodes).map(id => [id, "Example " + id + ".md"]));
Object.assign(paths, { gear: "Components.md", crystal: "Assembly.md", shards: "Materials.md" });
const identities = Object.fromEntries(Object.entries(paths).map(([id, path]) => [path, id]));
const index: Index = {
  nodes: Object.keys(identities), identities, skipped: 0, unresolved: 0,
  edges: [[paths.crystal, paths.shards]],
  relationships: {
    vault: "fixture",
    edges: model.relations.map(([from, predicate, to], i) => ({
      from, to, id: String(i), predicate: predicate as Predicate,
      changes: [{ id: String(i), timestamp: 1, actor: "Human", active: true }],
    })),
  },
};
const graph = snapshot(index);
const view: View = {
  levels: 1, expanded: new Set(), collapsed: new Set(),
  kinds: new Set(["contains", "requires", "depends_on", "constrains", "references"]),
};
const ids = (p: Projection) => [...p.connections, ...p.internal, ...p.boundary]
  .flatMap(b => b.members.map(e => e.id)).sort();

it("rolls up the OSRS equipment dependencies without losing or multiplying contributors", () => {
  const overview = project(graph, view);
  const open = project(graph, { ...view, expanded: new Set(["gear"]) });
  const full = project(graph, { ...view, levels: Infinity });
  for (const p of [overview, open, full]) expect(ids(p)).toEqual(graph.edges.map(e => e.id).sort());
  expect(overview.connections.find(b => b.from === "gear" && b.to === "resources" && b.kind === "requires")?.members).toHaveLength(5);
  expect(overview.connections.find(b => b.from === "gear" && b.kind === "references")?.members).toHaveLength(1);
  const three = open.connections.find(b => b.from === "crystal" && b.to === "resources" && b.kind === "requires")!;
  expect(three.members.map(e => e.from).sort()).toEqual(["armour", "corrupt", "crystal"]);
  expect(full.connections.filter(b => b.kind === "requires" && b.to === "shards")).toHaveLength(3);
  expect(overview.internal.some(b => b.from === "gear" && b.kind === "requires")).toBe(true);
  expect(overview.visible.has("crystal")).toBe(false);
  expect(full.visible.size).toBe(77);
  expect(full.visible.get("lead")?.level).toBe(3);
  const filtered = project(graph, { ...view, root: "crystal", levels: 0, kinds: new Set(["requires"]) });
  expect(filtered.boundary).toMatchObject([{ from: "crystal", to: "shards" }]);
  expect(filtered.boundary[0].members).toEqual(three.members);
  expect(filtered.internal[0].members).toHaveLength(3);
  expect(ids(filtered)).toHaveLength(6);
});

it("supports alternate memberships, cycles, orphans and independent relative depth", () => {
  const hierarchy = graph.edges.filter(e => e.kind === "contains").map(e => [e.from, e.to] as const);
  hierarchy.push(["crystal", "shards"], ["shards", "crystal"]);
  const alternate = project(graph, { ...view, root: "crystal", hierarchy });
  expect(alternate.visible.get("shards")).toMatchObject({ level: 1, parent: "crystal" });
  const regular = project(graph, { ...view, levels: 9, hierarchy });
  expect(regular.visible.get("shards")).toMatchObject({ level: 2, parent: "resources" });
  expect(ids(regular)).toEqual(ids(project(graph, view)));
  const cyclic = project(graph, { ...view, hierarchy: [["gear", "resources"], ["resources", "gear"]] });
  expect(cyclic.visible.size).toBe(77);
  expect(cyclic.visible.get("lead")?.level).toBe(0);
  const closed = project(graph, { ...view, levels: 9, collapsed: new Set(["skills"]) });
  expect(closed.representative.get("lead")).toBe("skills");
  expect(closed.visible.has("lead")).toBe(false);
});

it("keeps alternate semantic parents and opposing directions as distinct evidence", () => {
  const shared = { ...graph, edges: [...graph.edges,
    { id: "alternate", from: "crystal", to: "shards", kind: "contains" as const },
    { id: "reverse", from: "shards", to: "crystal", kind: "requires" as const },
  ] };
  const p = project(shared, view);
  expect(p.connections.find(b => b.from === "resources" && b.to === "gear" && b.kind === "requires")?.members)
    .toMatchObject([{ id: "reverse" }]);
  expect(p.connections.find(b => b.from === "gear" && b.to === "resources" && b.kind === "contains")?.members)
    .toMatchObject([{ id: "alternate" }]);
  expect(project(shared, { ...view, root: "crystal" }).visible.get("shards")?.level).toBe(1);
  expect(ids(p)).toEqual(shared.edges.map(e => e.id).sort());
});

it("lays out every card independently of the atlas with no overlap", () => {
  const p = project(graph, { ...view, levels: Infinity });
  const size = { width: 236, height: 186 };
  const layout = bands(p, "main", size);
  expect(bands(p, "main", size)).toEqual(layout);
  expect(layout.placements.size).toBe(77);
  for (const a of layout.placements.values()) {
    expect(a.z).toBeUndefined();
    expect(a.x + a.width).toBeLessThanOrEqual(layout.width);
    expect(a.y + a.height).toBeLessThanOrEqual(layout.height);
    for (const b of layout.placements.values()) {
      if (a !== b && a.x === b.x) expect(Math.abs(a.y - b.y)).toBeGreaterThanOrEqual(a.height);
    }
  }
});

it("keeps IDs through moves and excludes retired or disconnected records", () => {
  const edge = index.relationships!.edges[0];
  const moved = snapshot({ ...index, nodes: ["new.md", "target.md", "plain.md"], edges: [],
    identities: { "new.md": edge.from, "target.md": edge.to },
    relationships: { vault: "fixture", edges: [edge, { ...edge, id: "old", changes: [] },
      { ...edge, id: "lost", to: "unknown" }] },
  });
  expect(moved.nodes.get(edge.from)?.path).toBe("new.md");
  expect(moved.nodes.get("file:plain.md")?.nodeId).toBeUndefined();
  expect(moved.edges.map(e => e.id)).toEqual([edge.id]);
  expect(moved.missing).toBe(1);
});

it("opens Layers, expands equipment, inspects originals and remembers each focus", async () => {
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "link_index") return index;
    if (command !== "node_card") throw Error(command);
    const { path, nodeId } = args as { path: string; nodeId: string };
    expect(identities[path]).toBe(nodeId);
    return { title: "", excerpt: "Saved " + nodeId, frontmatter: "type: Example" };
  });
  const open = vi.fn();
  render(<Graph session={2} current={paths.account} backlinks={false} busy={false} open={open} close={vi.fn()} />);
  const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));
  await screen.findByText("Saved gear");
  click("Expand Components");
  await screen.findByText("Saved crystal");
  click("Detail");
  expect(screen.getAllByText("type: Example").length).toBeGreaterThan(0);
  const canvas = screen.getByLabelText("Layered graph");
  canvas.scrollTop = 350;
  fireEvent.scroll(canvas);
  click("Focus Assembly");
  expect(canvas.scrollTop).toBe(0);
  fireEvent.change(screen.getByLabelText("Visible levels"), { target: { value: "0" } });
  const summary = screen.getByText("Assembly → requires ×3 → Materials");
  fireEvent.click(summary);
  expect(summary.parentElement?.querySelectorAll("code")).toHaveLength(3);
  fireEvent.click(summary.parentElement!.querySelector("button")!);
  expect(open).toHaveBeenCalledWith(paths.crystal, "crystal");
  click("Overview");
  expect(canvas.scrollTop).toBe(350);
  await screen.findByText("Saved crystal");
  expect(screen.getByRole("button", { name: "Detail" }).getAttribute("aria-pressed")).toBe("true");
  click("Topology");
  click("Layers");
  click("Focus Assembly");
  expect((screen.getByLabelText("Visible levels") as HTMLSelectElement).value).toBe("0");
  await screen.findByText("Saved crystal");
});
