// Write only new temporary vaults. No installed vault is modified.
import { randomUUID } from "node:crypto";
import { mkdirSync, mkdtempSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";

function fixture(name, titles, relations) {
  const root = mkdtempSync(join(tmpdir(),"kaleidos-"+name+"-"));
  const vault = randomUUID();
  const nodes = titles.map(([title, type, summary, properties])=>{
    const path = title+".md";
    const file = join(root,path);
    const display = {status:"data.status",properties:Object.keys(properties).map(k=>"data."+k).reverse()};
    writeFileSync(file, ["---","type: "+type,"data: "+JSON.stringify(properties),
      "display: "+JSON.stringify(display),"---","","# "+title,"",summary].join("\n"),{flag:"wx"});
    const {dev,ino}=statSync(file,{bigint:true});
    return {path,id:randomUUID(),evidence:[process.platform==="win32"?"win":"unix",dev,ino].join(":")};
  });
  const edges=relations.map(([a,predicate,b],i)=>({
    id:randomUUID(),from:nodes[a].id,to:nodes[b].id,predicate,
    changes:[{id:randomUUID(),actor:"Human",timestamp:1000+i,active:true}]
  }));
  mkdirSync(join(root,".kaleidos"));
  for(const [key,fields] of [["identity",{nodes,revision:randomUUID(),retired_paths:[]}],["relationships",{edges}]]) {
    writeFileSync(join(root,".kaleidos",key+".json"),JSON.stringify({version:1,vault,...fields}),{flag:"wx"});
  }
  return root;
}
const general = fixture("general",[
  ["Field research","Workstream","Map access to the riverside site.",{lead:"Sam",phase:"Survey"}],
  ["Open exhibition","Event","Present the study and source recordings.",{rooms:3,opening:"June"}],
  ["Funding","Resource","Keep a reserve for accessibility.",{currency:"EUR",balance:3250}],
  ["Interviews","Evidence","Record consent before archiving.",{count:18,verified:false}],
  ["Wetland sound atlas","Artifact","Layer morning recordings with hand-drawn habitat maps.",{edition:2}],
  ["Permissions","Review","Resolve outstanding reuse rights.",{open:4}],
  ["Release forms","Task","",{}],
  ["Archive transfer","Milestone","",{}],
  ["Audio checks","Review","Verify each track against its field log.",{samples:7}],
  ["Artist residencies","Program","",{}],
  ["Translations","Task","",{}],
  ["Field notes","Evidence","",{}],
],[[0,"contains",3],[0,"contains",11],[1,"contains",4],[1,"contains",5],[0,"contains",5],
   [5,"contains",6],[5,"contains",7],[4,"contains",8],[9,"contains",10],[2,"constrains",1],
   [3,"requires",5],[4,"depends_on",3],[8,"requires",6],[6,"depends_on",7],[7,"depends_on",6]]);
const modules=["Gateway","Scheduler","Storage","Search","Billing","Identity","Analytics","Ingestion"];
const components=modules.map((m,i)=>[m,"Subsystem","Coordinate "+m.toLowerCase()+" clients and background work.",{team:i+1,tier:i%3}]);
const links=[];
for (let i=0;i<8;i++){
  links.push([i,"depends_on",(i+1)%8]);
  for (let j=0;j<12;j++){
    const id=components.length;
    components.push([modules[i]+" "+["adapter","worker","cache","monitor"][j%4]+" "+(1+Math.floor(j/4)),
      "Component","Isolate retries and export request traces for downstream consumers.",{protocol:"HTTP",replicas:1+j%5,status:j%4?"Ready":"Review"}]);
    links.push([i,"contains",id],[id,"depends_on",8+12*i+(j+1)%12],[id,"requires",8+12*((i+1)%8)+j]);
    if(j===0) links.push([(i+1)%8,"contains",id]);
  }
}
console.log(JSON.stringify({general,software:fixture("software",components,links)}));
