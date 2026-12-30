import { overview } from "./overview";
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { titles, relations } from "../../../vaults/project.mjs";
import { Graph } from "../Graph";
import { snapshot, type Index, type Predicate } from "./model";
import { project, type Projection, type View } from "./projection";
import { bands } from "./layout";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
afterEach(() => { cleanup(); vi.mocked(invoke).mockReset(); });

const paths = Object.fromEntries([...titles].map(([id, title]) => [id, title + ".md"]));
const identities = Object.fromEntries(Object.entries(paths).map(([id, path]) => [path, id]));
const index: Index = {
  nodes: Object.keys(identities), identities, skipped: 0, unresolved: 0,
  edges: [[paths.assembly, paths.materials]],
  relationships: {
    vault: "fixture",
    edges: relations.map(([from, predicate, to], i) => ({
      from, to, id: String(i), predicate: predicate as Predicate,
      changes: [{ id: String(i), timestamp: 1, actor: "Human", active: true }],
    })),
  },
};
const graph = snapshot(index);

it("steps through canonical peer planes and keeps only same-plane evidence", () => {
  const planes = [0, 1, 2].map(i => overview(graph, true, true, undefined, i));
  const stack=overview(graph,true,true,undefined,0,true);
  expect(stack.blocks.map(b=>b.id)).toEqual(planes.flatMap(p=>p.blocks.map(b=>b.id)));
  expect(stack.links.some(b=>b.kind==="contains")).toBe(true);
  expect(stack.links.every(b=>b.members.every(e=>e.from===b.from && e.to===b.to))).toBe(true);
  expect(planes.map(p => p.blocks.length)).toEqual([8, 29, 39]);
  expect(new Set(planes.flatMap(p => p.blocks.map(b => b.id))).size).toBe(76);
  for (const p of planes) {
    expect(p.count).toBe(3);
    const visible = new Set(p.blocks.map(b => b.id));
    const members = p.links.flatMap(link => {
      expect(visible.has(link.from) && visible.has(link.to)).toBe(true);
      return link.members.map(m => m.id);
    });
    expect(new Set(members).size).toBe(members.length);
  }
  const components = overview(graph, false, false, "components", 99);
  expect([components.index, components.count]).toEqual([1, 2]);
  expect(components.links.find(b => b.from === "panel" && b.to === "frame")?.members).toHaveLength(1);
  expect(components.blocks.every(b => b.id !== "materials")).toBe(true);
  expect(overview(graph, true, false, undefined, -1).index).toBe(0);
});

it("steps below multiple roots without treating one as a frame", () => {
  const forest = { ...graph, edges: graph.edges.filter(e => e.from !== "project") };
  const second = overview(forest, true, false, undefined, 1);
  expect(second.frame).toBeUndefined();
  expect(second.blocks).toHaveLength(29);
  expect(second.blocks.every(b => b.level === 1)).toBe(true);
});

it("frames only the canonical children at each focus, even with a containment cycle", () => {
  const components = overview(graph, true, false, "components");
  expect(components.blocks.find(b => b.id === "assembly")?.children).toBe(3);
  expect(components.blocks.every(b => b.parent === "components")).toBe(true);
  const assembly = overview(graph, true, false, "assembly");
  expect(assembly.blocks.map(b => b.id).sort()).toEqual(["base", "frame", "panel"]);
  expect(assembly.blocks.every(b => !b.children)).toBe(true);
  expect(assembly.links.some(b => b.from === "panel" && b.to === "frame")).toBe(true);
  const cyclic = { ...graph, edges: [...graph.edges,
    { id: "loop", from: "assembly", to: "components", kind: "contains" as const }] };
  expect(overview(cyclic, true, false, "assembly").blocks).toEqual(assembly.blocks);
});
const view: View = {
  levels: 1, expanded: new Set(), collapsed: new Set(),
  kinds: new Set(["contains", "requires", "depends_on", "constrains", "references"]),
};
const ids = (p: Projection) => [...p.connections, ...p.internal, ...p.boundary]
  .flatMap(b => b.members.map(e => e.id)).sort();

it("rolls up component dependencies without losing or multiplying contributors", () => {
  const overview = project(graph, view);
  const open = project(graph, { ...view, expanded: new Set(["components"]) });
  const full = project(graph, { ...view, levels: Infinity });
  for (const p of [overview, open, full]) expect(ids(p)).toEqual(graph.edges.map(e => e.id).sort());
  expect(overview.connections.find(b => b.from === "components" && b.to === "resources" && b.kind === "requires")?.members).toHaveLength(5);
  expect(overview.connections.find(b => b.from === "components" && b.kind === "references")?.members).toHaveLength(1);
  const three = open.connections.find(b => b.from === "assembly" && b.to === "resources" && b.kind === "requires")!;
  expect(three.members.map(e => e.from).sort()).toEqual(["assembly", "base", "panel"]);
  expect(full.connections.filter(b => b.kind === "requires" && b.to === "materials")).toHaveLength(3);
  expect(overview.internal.some(b => b.from === "components" && b.kind === "requires")).toBe(true);
  expect(overview.visible.has("assembly")).toBe(false);
  expect(full.visible.size).toBe(77);
  expect(full.visible.get("interviewsPlan")?.level).toBe(3);
  const filtered = project(graph, { ...view, root: "assembly", levels: 0, kinds: new Set(["requires"]) });
  expect(filtered.boundary).toMatchObject([{ from: "assembly", to: "materials" }]);
  expect(filtered.boundary[0].members).toEqual(three.members);
  expect(filtered.internal[0].members).toHaveLength(3);
  expect(ids(filtered)).toHaveLength(6);
});

it("supports alternate memberships, cycles, orphans and independent relative depth", () => {
  const hierarchy = graph.edges.filter(e => e.kind === "contains").map(e => [e.from, e.to] as const);
  hierarchy.push(["assembly", "materials"], ["materials", "assembly"]);
  const alternate = project(graph, { ...view, root: "assembly", hierarchy });
  expect(alternate.visible.get("materials")).toMatchObject({ level: 1, parent: "assembly" });
  const regular = project(graph, { ...view, levels: 9, hierarchy });
  expect(regular.visible.get("materials")).toMatchObject({ level: 2, parent: "resources" });
  expect(ids(regular)).toEqual(ids(project(graph, view)));
  const cyclic = project(graph, { ...view, hierarchy: [["components", "resources"], ["resources", "components"]] });
  expect(cyclic.visible.size).toBe(77);
  expect(cyclic.visible.get("interviewsPlan")?.level).toBe(0);
  const closed = project(graph, { ...view, levels: 9, collapsed: new Set(["research"]) });
  expect(closed.representative.get("interviewsPlan")).toBe("research");
  expect(closed.visible.has("interviewsPlan")).toBe(false);
});

it("keeps alternate semantic parents and opposing directions as distinct evidence", () => {
  const shared = { ...graph, edges: [...graph.edges,
    { id: "alternate", from: "assembly", to: "materials", kind: "contains" as const },
    { id: "reverse", from: "materials", to: "assembly", kind: "requires" as const },
  ] };
  const p = project(shared, view);
  expect(p.connections.find(b => b.from === "resources" && b.to === "components" && b.kind === "requires")?.members)
    .toMatchObject([{ id: "reverse" }]);
  expect(p.connections.find(b => b.from === "components" && b.to === "resources" && b.kind === "contains")?.members)
    .toMatchObject([{ id: "alternate" }]);
  expect(project(shared, { ...view, root: "assembly" }).visible.get("materials")?.level).toBe(1);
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

it("opens Layers, expands components, inspects originals and remembers each focus", async () => {
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "link_index") return index;
    if (command !== "node_card") throw Error(command);
    const { path, nodeId } = args as { path: string; nodeId: string };
    expect(identities[path]).toBe(nodeId);
    return { title: "", excerpt: "Saved " + nodeId, frontmatter: "type: Example" };
  });
  const open = vi.fn();
  render(<Graph session={2} current={paths.project} backlinks={false} busy={false} open={open} close={vi.fn()} />);
  const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));
  await screen.findByText("Saved components");
  click("Expand Components");
  await screen.findByText("Saved assembly");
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
  expect(open).toHaveBeenCalledWith(paths.assembly, "assembly");
  click("Overview");
  expect(canvas.scrollTop).toBe(350);
  await screen.findByText("Saved assembly");
  expect(screen.getByRole("button", { name: "Detail" }).getAttribute("aria-pressed")).toBe("true");
  click("Topology");
  click("Layers");
  click("Focus Assembly");
  expect((screen.getByLabelText("Visible levels") as HTMLSelectElement).value).toBe("0");
  await screen.findByText("Saved assembly");
});

it("frames a sole container and retains direct evidence when rollups are off", () => {
  const top = overview(graph);
  expect(top.blocks).toHaveLength(8);
  expect(top.blocks.some(v => v.id === top.frame)).toBe(false);
  const group = top.links.find(b => b.from === "components" && b.to === "resources" && b.kind === "requires")!;
  expect(new Set(group.members.map(e => e.id)).size).toBe(5);
  expect(overview(graph, false).links.some(b => b.from === "components" && b.to === "resources")).toBe(false);
  const flat = { ...graph, edges: graph.edges.filter(e => e.kind !== "contains") };
  expect(overview(flat, false, true).blocks).toHaveLength(77);
  expect(overview(flat, false, true).links.flatMap(b => b.members)).toHaveLength(flat.edges.length);
  expect(overview({ nodes: new Map(), edges: [], missing: 0 }).blocks).toHaveLength(0);
});
