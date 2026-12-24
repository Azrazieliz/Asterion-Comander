"use strict";
const C=GRAPH_CONTRACT, $=id=>document.getElementById(id), key="graph-workspace:"+C.digest;
const worker=new Worker("graph_workspace_worker.js");
let current={nodes:[],values:[],order:[],recomputed:[],depths:[]}, selected=null, pending=null, serial=0;
const cap=s=>s.charAt(0).toUpperCase()+s.slice(1).replaceAll("_"," ");
$("title").textContent=cap(C.entity)+" graph";document.title=$("title").textContent;
$("local-label").textContent=cap(C.localField);$("deps-label").textContent=cap(C.dependencyField);$("result-label").textContent=cap(C.resultField);
function busy(v){$("save").disabled=v;$("new").disabled=v;$("remove").disabled=v;}
function request(nodes, next, restore=null) {
  if(pending)return; $("error").textContent="";busy(true);
  pending={id:++serial,next,restore};worker.postMessage({id:serial,nodes,prior:restore?null:current,restore});
}
worker.onmessage=({data})=>{
  if(!pending||data.id!==pending.id)return;const p=pending;pending=null;busy(false);
  if(!data.ok){$("error").textContent=data.error;$("status").textContent="Change rejected";return;}
  try {localStorage.setItem(key,JSON.stringify({digest:C.digest,state:data.candidate}));}
  catch(e){$("error").textContent="Could not save your graph. Previous state retained.";$("status").textContent="Storage unavailable";return;}
  current=data.candidate;selected=p.next;$("status").textContent=p.restore?"Workspace restored":"Saved locally";render();
};
worker.onerror=()=>{pending=null;busy(false);$("error").textContent="Graph worker could not run.";$("status").textContent="Execution unavailable";};
function inspect(id) {
  selected=id;const n=current.nodes.find(n=>n.id===id);$("inspector-title").textContent=n?n.id:"Add a "+C.entity;
  $("name").value=n?.id||"";$("name").readOnly=!!n;$("local").value=n?.[C.localField]||"0";$("remove").hidden=!n;
  const values=new Map(current.values);$("value").textContent=values.get(id)??"—";$("error").textContent="";
  $("dependencies").replaceChildren();
  for(const other of current.nodes){if(other.id===id)continue;const label=document.createElement("label"),box=document.createElement("input"),txt=document.createElement("span");label.className="dependency";box.type="checkbox";box.value=other.id;box.checked=n?.[C.dependencyField].includes(other.id)||false;txt.textContent=other.id;label.append(box,txt);$("dependencies").append(label);}
  if(!$("dependencies").children.length){const p=document.createElement("p");p.textContent="No other nodes";p.style.color="var(--muted)";$("dependencies").append(p);}
  for(const b of $("nodes").children)b.classList.toggle("selected",b.dataset.id===id);
}
function render() {
  const values=new Map(current.values),depths=new Map(current.depths),positions=new Map(),ranks=new Map();
  $("nodes").replaceChildren();$("edges").replaceChildren();$("empty").hidden=current.nodes.length>0;
  let width=0,height=0;const changed=new Set(current.recomputed);
  for(const id of current.order){const depth=depths.get(id),rank=ranks.get(depth)||0;ranks.set(depth,rank+1);
    const x=24+depth*224,y=24+rank*112;positions.set(id,[x,y]);width=Math.max(width,x+190);height=Math.max(height,y+110);
    const b=document.createElement("button"),title=document.createElement("strong"),sub=document.createElement("span"),val=document.createElement("b");
    b.type="button";b.className="node"+(changed.has(id)?" changed":"");b.dataset.id=id;b.style.left=x+"px";b.style.top=y+"px";
    title.textContent=id;sub.textContent=cap(C.resultField);val.textContent=values.get(id);b.append(title,sub,val);b.onclick=()=>inspect(id);$("nodes").append(b);
  }
  $("nodes").style.width=Math.max(width,0)+"px";$("nodes").style.height=Math.max(height,0)+"px";
  const svg=$("edges"),ns="http://www.w3.org/2000/svg";svg.setAttribute("width",Math.max(width,1));svg.setAttribute("height",Math.max(height,1));
  for(const n of current.nodes){const [x,y]=positions.get(n.id);for(const d of n[C.dependencyField]){const [a,b]=positions.get(d),path=document.createElementNS(ns,"path");const xx=a+166,yy=b+42;path.setAttribute("d","M "+xx+" "+yy+" C "+(xx+36)+" "+yy+" "+(x-36)+" "+(y+42)+" "+x+" "+(y+42));path.setAttribute("stroke","#7b96b4");path.setAttribute("stroke-width","2");path.setAttribute("fill","none");svg.append(path);const dot=document.createElementNS(ns,"circle");dot.setAttribute("cx",x);dot.setAttribute("cy",y+42);dot.setAttribute("r",3);dot.setAttribute("fill","#79e0d1");svg.append(dot);}}
  const edgeCount=current.nodes.reduce((n,r)=>n+r[C.dependencyField].length,0);$("summary").textContent=current.nodes.length+" nodes · "+edgeCount+" connections";
  $("impact").textContent=current.recomputed.length+" recomputed of "+current.nodes.length+(current.recomputed.length?": "+current.recomputed.join(", "):"");
  inspect(selected);
}
$("new").onclick=()=>{inspect(null);$("name").focus();};
$("editor").onsubmit=e=>{e.preventDefault();const id=$("name").value.trim();const n={id,[C.localField]:$("local").value.trim(),[C.dependencyField]:[...$("dependencies").querySelectorAll("input:checked")].map(b=>b.value)};
  if(!selected&&current.nodes.some(row=>row.id===id)){$("error").textContent="A node with this name exists.";return;}
  request(selected?current.nodes.map(row=>row.id===selected?n:row):[...current.nodes,n],id);
};
$("remove").onclick=()=>{if(selected)request(current.nodes.filter(n=>n.id!==selected),null);};
render();
try {const saved=localStorage.getItem(key);if(saved){const envelope=JSON.parse(saved);if(envelope.digest!==C.digest)throw Error("identity mismatch");request(envelope.state.nodes,null,envelope.state);}else $("status").textContent="Ready · stored on this device";}
catch(e){$("status").textContent="Stored graph unavailable";$("error").textContent="Stored graph could not be opened; it was not overwritten.";}
