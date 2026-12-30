import { expect, it } from "vitest";
import { contextInputs, placementInputs, previewFields, weights } from "./spatial";
import { overview } from "./overview";
import type { Kind, SemanticGraph } from "./model";

function graph(edges: [string,Kind,string][]):SemanticGraph {
  const nodes = new Map(edges.flatMap(([a,,b])=>[a,b]).map(id=>[id,{id,path:id+".md"}]));
  return {nodes, edges:edges.map(([from,kind,to],i)=>({from,kind,to,id:String(i)})), missing:0};
}

it("ranks typed scalar fields with per-note and display overrides, without a schema dependency",()=>{
  const text='type: Experiment\nresult: {"count":0,"confirmed":false}\nphase: Trial\ndisplay: {"properties":["result.confirmed","phase"]}';
  expect(previewFields(text,0)).toEqual({kind:"Experiment",properties:[["confirmed","false"],["phase","Trial"]]});
  expect(previewFields(text.replace('"properties":','"status":"phase","properties":'),0).status).toBe("Trial");
  expect(previewFields(text,4,["result.count"]).properties).toEqual([["count","0"],["Nested","4"]]);
  expect(previewFields("id: obsolete\nempty: null\nbroken: {bad",0).properties).toEqual([]);
  expect(previewFields("cost:\n  budget: 32\n  unit: hours",0).properties).toEqual([["budget","32"],["unit","hours"]]);
});

it("preserves multi-parent anchors, cycles, uneven depths and canonical scope under filtering",()=>{
  const g=graph([["ui","contains","cache"],["api","contains","cache"],["api","contains","db"],
    ["cache","depends_on","db"],["db","requires","cache"],["db","contains","schema"],
    ["schema","requires","cache"],["telemetry","references","api"],["ops","contains","ops2"],["ops2","contains","ops"]]);
  const before=JSON.stringify(g.edges);
  const all=placementInputs(g,undefined,-1);
  expect(all.guides.filter(([c,p])=>c==="cache" && ["ui","api"].includes(p))).toHaveLength(2);
  const rollup=overview(g,true,false);
  expect(rollup.links.find(b=>b.from==="api" && b.to==="ui")?.members.map(e=>e.id)).toEqual(["4","6"]);
  expect(overview(g,false,false).links).toHaveLength(0);
  const scope=contextInputs(g,undefined,0,["schema.md","cache"],false);
  expect(scope.seeds.sort()).toEqual(["cache","schema"]);
  expect(new Map(scope.proxies).get("schema")).toBe("api");
  expect(contextInputs(g,"api",0,[],true).seeds).toContain("db");
  expect(placementInputs(g,undefined,-1)).toEqual(all);
  expect(placementInputs(g,undefined,1,{...weights,requires:3}).affinities).not.toEqual(placementInputs(g,undefined,1).affinities);
  expect(JSON.stringify(g.edges)).toEqual(before);
});
