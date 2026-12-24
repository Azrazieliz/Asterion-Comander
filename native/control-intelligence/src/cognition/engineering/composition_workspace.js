"use strict";
const C=COMPOSITION,root=document.getElementById("flow"),status=document.getElementById("status"),revision=document.getElementById("revision"),commit=document.getElementById("commit"),activity=document.getElementById("activity"),storage="composition:"+C.digest;
let current=null,serial=0,pending=null;
const el=(tag,cls,text)=>{let n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n};
const fields=new Map(),outputs=new Map(),cards=new Map();
const readable=s=>String(s||"").replace(/([a-z])([A-Z])/g,"$1 $2");
document.getElementById("title").textContent=C.title;
document.getElementById("subtitle").textContent=C.stages.length+" connected stages • "+C.edges.length+" inferred dependencies • local revisions";
document.getElementById("objective").textContent=C.originalObjective;
for(const stage of C.stages){
 for(const edge of C.edges.filter(e=>e.to===stage.id))root.append(el("div","edge",C.stages.find(s=>s.id===edge.from).label+" → "+readable(edge.sourceSemanticInputPort||edge.inputField)));
 const card=el("article","stage");card.dataset.stage=stage.id;cards.set(stage.id,card);
 card.append(el("h2","",stage.label),el("p","",stage.originalObjective));
 const grid=el("div","stage-grid"),ports=el("div","ports");grid.append(ports);
 for(const p of stage.ports){
  const area=el("div","port"),name=readable(p.sourceSemanticInputPort||p.field||"Input");
  if(p.binding){area.append(el("label","",name),el("div","binding","Linked from "+C.stages.find(s=>s.id===p.binding.from).label));}
  else{let input=el("textarea");input.rows=p.types?.some(t=>t.startsWith("array")||t.startsWith("record"))?3:1;input.id="port-"+fields.size;input.setAttribute("aria-label",stage.label+" "+name);input.dataset.path=p.externalInput;input.value=C.initialInputs[p.externalInput]??"null";const label=el("label","",name);label.htmlFor=input.id;area.append(label,input,el("span","hint",(p.types||[]).join(" / ")));fields.set(p.externalInput,input);input.addEventListener("input",()=>{status.textContent="Unsaved changes";status.className=""})}
  ports.append(area);
 }
 const result=el("section","result");result.append(el("h3","",stage.outputPorts.map(p=>readable(p.name)).join(" · ")||"Output"));const pre=el("pre","","Not computed");pre.dataset.output=stage.id;result.append(pre);outputs.set(stage.id,pre);grid.append(result);card.append(grid);root.append(card)
}
const worker=new Worker("composition_worker.js");function inputData(){return Object.fromEntries([...fields].map(([p,e])=>[p,e.value]));}
function run(inputs,restore=null){if(pending)return;pending={id:++serial,inputs,restore};commit.disabled=true;status.className="";status.textContent="Computing connected project";worker.postMessage({id:serial,inputs,restore:restore?.outputs||null});}
worker.onmessage=({data})=>{
 if(!pending||data.id!==pending.id)return;const request=pending;pending=null;commit.disabled=false;
 if(!data.ok){status.className="error";status.textContent=data.error;activity.textContent="Revision rejected. The last saved project is unchanged.";return}
 let proposed={digest:C.digest,revision:request.restore?.revision||((current?.revision||0)+1),inputs:request.inputs,outputs:data.outputs};
 try{if(!request.restore)localStorage.setItem(storage,JSON.stringify(proposed));}catch(e){status.className="error";status.textContent="Could not save revision";return}
 current=proposed;revision.textContent="Revision "+current.revision;status.className="";status.textContent=request.restore?"Restored and verified":"Saved";
 for(const [id,value] of Object.entries(data.outputs)){outputs.get(id).textContent=value;cards.get(id).dataset.state=data.recomputed.includes(id)?"changed":"reused"}
 activity.textContent=data.recomputed.length+" stages computed, "+data.reused.length+" reused.";
};
worker.onerror=()=>{pending=null;commit.disabled=false;status.className="error";status.textContent="Project execution unavailable"};
commit.addEventListener("click",()=>run(inputData()));
try{const saved=JSON.parse(localStorage.getItem(storage)||"null");if(saved&&saved.digest===C.digest&&saved.inputs&&saved.outputs&&Number.isSafeInteger(saved.revision)&&saved.revision>0){for(const [id,input]of fields)if(typeof saved.inputs[id]==="string")input.value=saved.inputs[id];run(inputData(),saved);}}catch(e){status.className="error";status.textContent="Saved project could not be read";}
