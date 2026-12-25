// All source reads and local calls are synchronous and pure. A tracked input
// object is the exact current revision. Never use a read log from a failed run.
let active=null;const originalGet=M.get;
M.get=function(v,p,...fallback){if(active&&v===active.source){if(active.roots.size>=512){active.roots.clear();active.roots.add('')}else if(!active.roots.has(''))active.roots.add(p);}return originalGet.call(M,v,p,...fallback);};
const own=(o,k)=>Object.prototype.hasOwnProperty.call(o,k);
function checkedTree(x,meter,depth=0){
 if(++meter.count>meter.limit||depth>128)throw Error('E_RESOURCE: revision input extent');
 if(x===null||typeof x==='boolean'||typeof x==='string'||typeof x==='bigint')return x;
 if(typeof x==='number'){if(!Number.isFinite(x))throw Error('E_INPUT: finite numeric required');return x;}
 if(typeof x!=='object')throw Error('E_INPUT: pure record required');
 let y;if(Array.isArray(x)){y=[];for(let i=0;i<x.length;i++){const d=Object.getOwnPropertyDescriptor(x,String(i));if(!d||!('value'in d))throw Error('E_INPUT: sparse or accessor input');y.push(checkedTree(d.value,meter,depth+1));}}
 else{const proto=Object.getPrototypeOf(x);if(proto!==null&&proto!==Object.prototype)throw Error('E_INPUT: record prototype');y=Object.create(null);for(const k of Object.keys(x)){const d=Object.getOwnPropertyDescriptor(x,k);if(!d||!('value'in d))throw Error('E_INPUT: accessor input');y[k]=checkedTree(d.value,meter,depth+1);}}
 return Object.freeze(y);
}
function pointer(p){if(typeof p!=='string'||p.length>8192||p!==''&&!p.startsWith('/')||/~(?![01])/.test(p))throw Error('E_INPUT: original JSON pointer required');return p===''?[]:p.slice(1).split('/').map(k=>k.replaceAll('~1','/').replaceAll('~0','~'));}
function overlaps(a,b){return a===b||a===''||b===''||a.startsWith(b+'/')||b.startsWith(a+'/');}
function cost(v,budget){if(budget<1)return 1;if(v===null||typeof v!=='object')return typeof v==='string'||typeof v==='bigint'?1+String(v).length:1;let n=1;for (const k of Object.keys(v)){n+=k.length+cost(v[k],budget-n);if(n>budget)break;}return n;}
function out(shape,values){if(own(shape,'unit'))return values[shape.unit];const o=Object.create(null);for(const[k,s]of shape.fields)o[k]=out(s,values);return Object.freeze(o);}
function rewrite(original,op,meter){
 const keys=pointer(op.path),action=op.op;if(!['replace','add','remove'].includes(action))throw Error('E_INPUT: unsupported revision edit');
 if(action!=='remove'&&!own(op,'value'))throw Error('E_INPUT: revision value absent');
 const value=action==='remove'?null:checkedTree(op.value,meter);
 if(!keys.length){if(action==='remove')throw Error('E_INPUT: root cannot be removed');return [value,''];}
 let affected=op.path;
 function edit(node,at){
  if(node===null||typeof node!=='object')throw Error('E_INPUT: parent is not an object');
  const arr=Array.isArray(node),k=keys[at],end=at+1===keys.length;let idx=null;
  if(arr){if(!/^(0|[1-9][0-9]*)$/.test(k))throw Error('E_INPUT: array index');idx=Number(k);if(!Number.isSafeInteger(idx)||idx>node.length||idx===node.length&&(!end||action!=='add'))throw Error('E_INPUT: array bounds');}
  const any=own(node,k);if(!any&&(!end||action!=='add'))throw Error('E_INPUT: path absent');
  const copy=arr?node.slice():Object.assign(Object.create(null),node);
  if(!end)copy[k]=edit(node[k],at+1);
  else if(arr&&action!=='replace'){copy.splice(idx,action==='remove'?1:0,...(action==='remove'?[]:[value]));affected=op.path.slice(0,op.path.lastIndexOf('/'));}
  else if(action==='remove')delete copy[k];else copy[k]=value;
  return Object.freeze(copy);
 }
 const next=edit(original,0);return [next,affected];
}
export function createRevisionWorkspace(original,options={}){
 const cap=options.maxInputNodes??100000;if(!Number.isSafeInteger(cap)||cap<1||cap>1000000)throw Error('E_RESOURCE: input-node allowance');
 const meter=()=>({count:0,limit:cap});const rowLimit=options.maxRetainedRowUnits??200000;if(!Number.isSafeInteger(rowLimit)||rowLimit<0||rowLimit>10000000)throw Error('E_RESOURCE: ordered state retention allowance');
 let source=checkedTree(original,meter()),values=[],edges=[],foldMemo=[],foldCost=[],revision=0,display;
 function calculate(next,changes,cold){
  const nextValues=values.slice(),nextEdges=edges.slice(),nextFoldMemo=foldMemo.slice(),nextFoldCost=foldCost.slice(),foldExecution=[],changed=new Set(),reevaluated=[],reused=[],cutoffs=[];
  let retainedAll=0;
  for(let n=0;n<UNITS.length;n++){
   const previous=edges[n];
   if(!cold&&previous&&!previous.roots.some(p=>changes.some(c=>overlaps(c,p)))&&!previous.slots.some(s=>changed.has(s))){reused.push(n);const cached=nextFoldCost[n]??0;if(cached>rowLimit-retainedAll){nextFoldCost[n]=0;nextFoldMemo[n]=[];}else retainedAll+=cached;continue;}
   const roots=new Set(),slots=new Set();const slot=(i)=>{if(!Number.isSafeInteger(i)||i<0||i>=n)throw Error('E_SOURCE: invalid derived dependency');active.slots.add(i);return nextValues[i];};
   const tracker={source:next,roots,slots};active=tracker;let v;try{const unit=UNITS[n];
    if(typeof unit==='function')v=unit(next,slot);
    else{
     const sequence=M.list(unit.sequence(next,slot)),initial=unit.initial(next,slot);let acc=initial;
     const previous=foldMemo[n]||[],rows=[];let retained=0,executed=0,reusedRows=0,canRetain=rowLimit>retainedAll;
     for(let i=0;i<sequence.length;i++){
      const before=acc,item=sequence[i],old=previous[i];let rr;
      if(old&&!old.roots.some(p=>changes.some(c=>overlaps(c,p)))&&!old.slots.some(s=>changed.has(s))&&M.equal(old.item,item)&&M.equal(old.before,before)){acc=old.value;rr=old;reusedRows++;}
      else{const rt={source:next,roots:new Set(),slots:new Set()};active=rt;try{acc=unit.reduce(next,slot,item,BigInt(i),before);}finally{active=tracker;}executed++;rr={item,before,value:acc,roots:[...rt.roots],slots:[...rt.slots]};}
      for(const path of rr.roots)roots.add(path);for(const index of rr.slots)slots.add(index);
      if(roots.size>512){roots.clear();roots.add('');}
      if(canRetain){const free=rowLimit-retainedAll-retained;retained+=cost(item,free)+cost(before,free)+cost(acc,free)+rr.roots.reduce((r,p)=>r+p.length+1,0)+rr.slots.length+6;if(retained>rowLimit-retainedAll){rows.length=0;canRetain=false;}else rows.push(rr);}
     }
     nextFoldMemo[n]=rows;nextFoldCost[n]=canRetain?retained:0;retainedAll+=nextFoldCost[n];foldExecution.push({unit:n,rows:sequence.length,originalReducerBodies:executed,originalRowsReused:reusedRows,retainedRows:rows.length});v=acc;
    }
   }finally{active=null;}
   nextEdges[n]={roots:[...roots],slots:[...slots]};reevaluated.push(n);
   if(cold||!M.equal(v,values[n])){nextValues[n]=v;changed.add(n);}else cutoffs.push(n);
  }
  const visible=checkedTree(out(SHAPE,nextValues),meter());return {nextValues,nextEdges,nextFoldMemo,nextFoldCost,visible,receipt:{retainedOrderedStateUnits:retainedAll,foldExecution,totalUnits:UNITS.length,reevaluated,reused,unchangedAfterEvaluation:cutoffs,updatedUnits:[...changed]}};
 }
 const first=calculate(source,[],true);values=first.nextValues;edges=first.nextEdges;foldMemo=first.nextFoldMemo;foldCost=first.nextFoldCost;display=first.visible;
 return Object.freeze({
  initialReceipt:first.receipt,
  read(){return {revision,value:display}},
  change(base,ops){
   if(base!==revision)throw Error('E_CONFLICT: revision changed');
   if(!Array.isArray(ops)||ops.length<1||ops.length>1024)throw Error('E_RESOURCE: revision edit batch extent');
   let next=source;const changes=[];const m=meter();for(const op of ops){const r=rewrite(next,op,m);next=r[0];changes.push(r[1]);}
   // Enforce retained input extent across successive batches, not only new values.
   // Change tracking avoids repeated source expressions; validation is separate.
   checkedTree(next,meter());
   const trial=calculate(next,changes,false);if(revision===Number.MAX_SAFE_INTEGER)throw Error('E_RESOURCE: revision counter');
   source=next;values=trial.nextValues;edges=trial.nextEdges;foldMemo=trial.nextFoldMemo;foldCost=trial.nextFoldCost;display=trial.visible;revision++;
   return {revision,value:display,receipt:trial.receipt};
  }
 });
}
export function originalCold(input){return solve(input);}
