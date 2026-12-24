"use strict";
// Reusable graph execution substrate; the original field roles, reducer and
// arithmetic are supplied by the independently derived native contract.
importScripts("graph_contract.js");
const C = GRAPH_CONTRACT, lo = -(1n << 63n), hi = (1n << 63n) - 1n;
function exact(v) {
  if (typeof v !== "string" || !/^-?(0|[1-9][0-9]*)$/.test(v)) throw Error("Enter an exact signed integer.");
  return check(BigInt(v));
}
function check(v) { if(v < lo || v > hi) throw Error("Signed integer overflow."); return v; }
function combine(local, values) {
  let a = exact(C.emptyAggregate);
  if(values.length) {
    if(C.aggregate === "sum") a = values.reduce((x,y)=>check(x+y),0n);
    else a = values.reduce((x,y)=>C.aggregate === "maximum" ? (x>y?x:y) : (x<y?x:y));
  }
  return check(C.arithmetic === "add" ? local+a : C.arithmetic === "sub" ? local-a : local*a);
}
function evaluate(nodes, prior) {
  if(!Array.isArray(nodes)) throw Error("Invalid graph.");
  const rows=new Map(), outgoing=new Map(), degree=new Map(), depths=new Map();
  for(const n of nodes) {
    if(typeof n.id !== "string" || !n.id.trim() || rows.has(n.id)) throw Error("Each node needs a distinct name.");
    const d=n[C.dependencyField]; if(!Array.isArray(d)||new Set(d).size!==d.length||d.some(v=>typeof v!=="string")) throw Error("Distinct dependencies required.");
    rows.set(n.id,{id:n.id,[C.localField]:exact(n[C.localField]).toString(),[C.dependencyField]:[...d]});
    outgoing.set(n.id,[]);degree.set(n.id,d.length);depths.set(n.id,0);
  }
  for(const [id,n] of rows) for(const d of n[C.dependencyField]) {
    if(!rows.has(d)) throw Error("Unknown dependency: "+d);
    outgoing.get(d).push(id);
  }
  const old=new Map((prior?.nodes||[]).map(n=>[n.id,JSON.stringify(n)])), oldValues=new Map(prior?.values||[]);
  const dirty=new Set([...rows].filter(([id,n])=>old.get(id)!==JSON.stringify(n)||!oldValues.has(id)).map(([id])=>id));
  const affected=[...dirty];for(let i=0;i<affected.length;i++)for(const child of outgoing.get(affected[i]))if(!dirty.has(child)){dirty.add(child);affected.push(child);}
  const ready=[...rows.keys()].filter(id=>degree.get(id)===0), values=new Map(), order=[], recomputed=[];
  for(let i=0;i<ready.length;i++) {
    const id=ready[i],n=rows.get(id),ds=n[C.dependencyField];order.push(id);
    if(dirty.has(id)){values.set(id,combine(exact(n[C.localField]),ds.map(d=>exact(values.get(d)))).toString());recomputed.push(id);}
    else values.set(id,oldValues.get(id));
    for(const child of outgoing.get(id)){depths.set(child,Math.max(depths.get(child),depths.get(id)+1));degree.set(child,degree.get(child)-1);if(degree.get(child)===0)ready.push(child);}
  }
  if(order.length!==rows.size)throw Error("Cyclic dependencies are not allowed.");
  return {nodes:[...rows.values()],values:[...values],order,recomputed,depths:[...depths]};
}
onmessage=({data})=>{
  try {
    let candidate=evaluate(data.nodes,data.prior||null);
    if(data.restore) {
      if(JSON.stringify(candidate.values)!==JSON.stringify(data.restore.values))throw Error("Stored results could not be verified.");
      const changed=data.restore.recomputed, ids=new Set(candidate.order);
      if(!Array.isArray(changed)||new Set(changed).size!==changed.length||changed.some(id=>!ids.has(id)))throw Error("Stored change history could not be verified.");
      candidate.recomputed=[...changed];
    }
    postMessage({id:data.id,ok:true,candidate});
  }catch(e){postMessage({id:data.id,ok:false,error:String(e.message||e)});}
};
