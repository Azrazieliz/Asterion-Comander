// Derive edit scenarios from *distinct, observed inputs to this original
// program*. The caller supplies no edit script, expected edit answer or
// implementation hint. This is a local executable study, never activation.
function observedChanges(left,right,max){
 const groups=new Map();let visited=0;const literal=k=>k.replaceAll('~','~0').replaceAll('/','~1');
 function put(op){let group=op.op+':'+op.path.split('/').slice(0,4).join('/');if(!groups.has(group))groups.set(group,[]);const rows=groups.get(group);if(rows.length<4)rows.push(op);}
 function walk(a,b,p,depth){if(++visited>20000||depth>32)return;
  if(Object.is(a,b))return;
  if(Array.isArray(a)&&Array.isArray(b)){
   if(b.length>a.length)put({op:'add',path:p+'/'+a.length,value:b[a.length]});
   if(b.length<a.length&&a.length)put({op:'remove',path:p+'/'+(a.length-1)});
   // Sample from both ends of a long observed sequence, not one repeated prefix.
   const n=Math.min(a.length,b.length),ix=n<=12?Array.from({length:n},(_,i)=>i):[0,1,2,Math.floor(n/2),n-2,n-1];
   for(const i of ix)walk(a[i],b[i],p+'/'+i,depth+1);
  }else if(a!==null&&b!==null&&typeof a==='object'&&typeof b==='object'&&!Array.isArray(a)&&!Array.isArray(b)){
   const keys=[...new Set([...Object.keys(a),...Object.keys(b)])].sort(M.unicodeKeyCompare);
   for(const k of keys){if(visited>20000)break;const sub=p+'/'+literal(k);if(!own(a,k))put({op:'add',path:sub,value:b[k]});else if(!own(b,k))put({op:'remove',path:sub});else walk(a[k],b[k],sub,depth+1);}
  }else if(!M.equal(a,b))put({op:'replace',path:p,value:b});
 }
 walk(left,right,'',0);const result=[];for(let n=0;n<4;n++)for(const g of groups.values())if(n<g.length&&result.length<max)result.push(g[n]);return result;
}
function directRevisionWorkspace(original,options){
 const cap=options.maxInputNodes??100000;if(!Number.isSafeInteger(cap)||cap<1||cap>1000000)throw Error('E_RESOURCE: direct source input extent');const m=()=>({count:0,limit:cap});
 let current=checkedTree(original,m()),view=checkedTree(solve(current),m()),rev=0;
 return Object.freeze({initialReceipt:{strategy:'direct-original'},read(){return {revision:rev,value:view}},
 change(base,batch){if(base!==rev)throw Error('E_CONFLICT: revision changed');if(!Array.isArray(batch)||!batch.length||batch.length>1024)throw Error('E_RESOURCE: revision edit batch extent');let next=current;const meter=m();for(const edit of batch)[next]=rewrite(next,edit,meter);checkedTree(next,m());const candidate=checkedTree(solve(next),m());if(rev===Number.MAX_SAFE_INTEGER)throw Error('E_RESOURCE: revision counter');current=next;view=candidate;rev++;return {revision:rev,value:view,receipt:{strategy:'direct-original'}};}});
}
export function studyObservedRevisions(observations,options={}){
 const max=options.maxScenarios??12,cap=options.maxInputNodes??100000,examples=options.maxExamples??4;
 if(!Number.isSafeInteger(max)||max<1||max>32||!Number.isSafeInteger(cap)||cap<1||cap>500000||!Number.isSafeInteger(examples)||examples<2||examples>8)throw Error('E_RESOURCE: bounded source study');
 if(!Array.isArray(observations)||observations.length<2||observations.length>64)throw Error('E_EVIDENCE: original observed inputs and outputs required');
 const retained=[],valid=[],rejected=[],unseen=new Set(),reportLimit=options.maxReportUnits??750000;if(!Number.isSafeInteger(reportLimit)||reportLimit<1||reportLimit>2000000)throw Error('E_RESOURCE: source study report extent');let verificationCalls=0,editCalls=0,reportUsed=0,reportTruncated=false;
 for(const row of observations){
  if(retained.length>=examples)break;if(!row||!own(row,'input')||!own(row,'actual'))throw Error('E_EVIDENCE: original observation shape');
  const input=checkedTree(row.input,{count:0,limit:cap}),expected=checkedTree(row.actual,{count:0,limit:cap});
  const duplicate=retained.find(x=>M.equal(x.input,input));if(duplicate){if(!M.equal(duplicate.output,expected))throw Error('E_EVIDENCE: inconsistent original observations');continue;}const output=checkedTree(solve(input),{count:0,limit:cap});verificationCalls++;if(!M.equal(output,expected))throw Error('E_EVIDENCE: original cold execution disagrees with supplied observation');retained.push({input,output});
 }
 if(retained.length<2)throw Error('E_EVIDENCE: two distinct observed inputs required');
 const groups=[];
 for(let i=0;i<retained.length;i++){const j=(i+1)%retained.length;groups.push(observedChanges(retained[i].input,retained[j].input,max).map(edit=>({i,j,edit})));}
 // Round robin across observed source pairs, with every projected patch surfaced.
 studyLoop:for(let round=0;round<max&&valid.length+rejected.length<max;round++)for(const group of groups){
  if(valid.length+rejected.length>=max)break;const q=group[round];if(!q)continue;const {i,j,edit}=q;const key=i+':'+edit.op+':'+edit.path;
  if(unseen.has(key))continue;unseen.add(key);
  let patched,original,originalError=null;try{[patched]=rewrite(retained[i].input,edit,{count:0,limit:cap});editCalls++;original=checkedTree(solve(patched),{count:0,limit:cap});}catch(e){originalError=String(e.message);}
  const session=createRevisionWorkspace(retained[i].input,options);if(!M.equal(session.read().value,retained[i].output))throw Error('E_EVIDENCE: cold partition result disagreement');
  let candidate,candidateError=null;try{candidate=session.change(0,[edit]);}catch(e){candidateError=String(e.message);}
  const base={fromObservation:i,toObservation:j,edit};if(originalError!==null||candidateError!==null){
   if(originalError!==candidateError)throw Error('E_EVIDENCE: independently formed edit has differing original and candidate success/error');
   const n=cost(edit,reportLimit-reportUsed)+originalError.length+20;if(reportUsed+n>reportLimit){reportTruncated=true;break studyLoop;}reportUsed+=n;rejected.push({...base,matchingError:originalError});continue;
  }
  if(!M.equal(original,candidate.value))throw Error('E_EVIDENCE: independently formed edit differs from complete original result');
  const size=cost(edit,reportLimit-reportUsed)+cost(original,reportLimit-reportUsed)+32;if(reportUsed+size>reportLimit){reportTruncated=true;break studyLoop;}reportUsed+=size;
  const r=candidate.receipt;valid.push({...base,actual:original,changedOutput:!M.equal(original,retained[i].output),reusedSourceUnits:r.reused.length,reusedReducerBodies:r.foldExecution.reduce((s,v)=>s+v.originalRowsReused,0),executedSourceUnits:r.reevaluated.length,executedReducerBodies:r.foldExecution.reduce((s,v)=>s+v.originalReducerBodies,0)});
 }
 const coverage=new Set(valid.map(x=>x.edit.path)).size;const changed=valid.filter(r=>r.changedOutput);const reduced=changed.filter(r=>r.reusedSourceUnits>0||r.reusedReducerBodies>0);
 const selected=valid.length>=3&&coverage>=2&&reduced.length>=2?'source-incremental':'direct-original';
 return {reportTruncated,approximateReportUnits:reportUsed,originalObservationsReplayed:verificationCalls,originalColdEditEvaluations:editCalls,scenariosDerivedWithoutRequestedEdits:true,valid,rejected,distinctEditedPaths:coverage,outputChangingScenarios:changed.length,structurallyReducedOutputChangingScenarios:reduced.length,selected,decisionBasis:'original unit/reducer reuse on measured source-derived edits, not wall-clock speed or workload frequency',externalEffects:false};
}
export function openObservedRevisionWorkspace(input,observations,options={}){
 const study=studyObservedRevisions(observations,options);const workspace=study.selected==='source-incremental'?createRevisionWorkspace(input,options):directRevisionWorkspace(input,options);return {study,workspace};
}
