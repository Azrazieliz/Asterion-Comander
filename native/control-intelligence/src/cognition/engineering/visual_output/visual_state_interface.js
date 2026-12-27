// State/task-specific application interface synthesis from the native original
// objective transition contract. This is a local executable prototype, not
// generated production app runtime or external authority.
const CVStateInterface=(()=>{
 const clone=v=>JSON.parse(JSON.stringify(v)),name=s=>String(s).replace(/_/g,' ').replace(/^./u,x=>x.toUpperCase()),ident=s=>typeof s==='string'&&/^[a-zA-Z][a-zA-Z0-9_]{0,63}$/.test(s);
 function span(bytes,range){if(!Array.isArray(range)||range.length!==2||!range.every(Number.isSafeInteger)||range[0]<0||range[1]<=range[0]||range[1]>bytes.length)return null;try{return new TextDecoder('utf-8',{fatal:true}).decode(bytes.slice(range[0],range[1]));}catch(_){return null;}}
 const typed=(v,t)=>t==='boolean'?typeof v==='boolean':t==='integer'&&Number.isSafeInteger(v);
 function compile(q){
  const p=q.source.nativeStateInterfaceProjection,original=q.originalRequest||q.source.prose;
  if(p?.schema!=='asterion.control.original-state-interaction-projection/1'||p.originalObjective!==original||p.externalEffectsAuthorized!==false||p.actualOriginalSemanticComprehensionEstablished!==false||p.actualGeneratedApplicationExecuted!==false||p.publicationAuthorized!==false)throw Error('An intact native original workflow projection is required.');
  const bytes=new TextEncoder().encode(original),fields=new Map(),edges=[],states=new Map();
  if(!Array.isArray(p.inferredStateFields)||!Array.isArray(p.inferredTransitionSourceContract)||p.inferredTransitionSourceContract.length<2||p.inferredTransitionSourceContract.length>(q.source.actualNativeInteractionResourceGrant?.actualSourceStageOrTransitionCapacity??64))throw Error('Native workflow contract is incomplete.');
  for(const f of p.inferredStateFields){const source=span(bytes,f.sourceSpan);if(!ident(f.name)||fields.has(f.name)||!typed(f.initial,f.type)||!source)throw Error('Invalid original workflow field.');fields.set(f.name,{...f,originalSourceText:source,label:name(f.name)});}
  const initial=p.inferredInitialState;if(!ident(initial?.state)||initial.revision!==0||Object.keys(initial.fields||{}).length!==fields.size||[...fields].some(([k,f])=>initial.fields[k]!==f.initial))throw Error('Inconsistent initial native workflow state.');
  const keys=new Set(),getState=id=>{if(!states.has(id))states.set(id,{id,label:name(id),outgoing:[],incoming:[],fieldRoles:[]});return states.get(id);};getState(initial.state);
  for(const [i,t] of p.inferredTransitionSourceContract.entries()){
   const source=span(bytes,t.sourceSpan),key=t.fromState+'::'+t.event;
   if(!source||![t.fromState,t.toState,t.event].every(ident)||keys.has(key)||!Array.isArray(t.guards)||!Array.isArray(t.effects))throw Error('Ambiguous native workflow transition.');
   for(const g of t.guards){const f=fields.get(g.field);if(!f||!typed(g.value,f.type)||!['==','!=','<','<=','>','>='].includes(g.operator)||f.type==='boolean'&&!['==','!='].includes(g.operator))throw Error('Original guard cannot be interpreted as a typed comparison.');}
   for(const e of t.effects){const f=fields.get(e.field);if(!f||!['set','add','reset'].includes(e.operation)||e.operation==='set'&&!typed(e.value,f.type)||e.operation==='add'&&(!Number.isSafeInteger(e.value)||f.type!=='integer'))throw Error('Original effect cannot be interpreted as a typed local operation.');}
   keys.add(key);const e={...t,id:'transition-'+i,label:name(t.event),originalSourceText:source};edges.push(e);getState(e.fromState).outgoing.push(e);getState(e.toState).incoming.push(e);
  }
  // Strongly connected components and shortest graph distances derive
  // navigation topology and purpose-specific layouts from arbitrary states.
  const sorted=[...states.keys()],reach=new Map();
  for(const id of sorted){const d=new Map([[id,0]]),queue=[id];while(queue.length){const a=queue.shift();for(const e of states.get(a).outgoing)if(!d.has(e.toState)){d.set(e.toState,d.get(a)+1);queue.push(e.toState);}}reach.set(id,d);}
  const initialReach=reach.get(initial.state),groups=[],unassigned=new Set(sorted);
  while(unassigned.size){const seed=unassigned.values().next().value,group=sorted.filter(v=>reach.get(seed).has(v)&&reach.get(v).has(seed));groups.push(group);for(const v of group)unassigned.delete(v);}
  for(const st of states.values()){
   const looping=groups.some(g=>g.includes(st.id)&&(g.length>1||st.outgoing.some(e=>e.toState===st.id))),guarded=st.outgoing.filter(e=>e.guards.length),effects=st.outgoing.flatMap(e=>e.effects),fieldRoles=[];
   for(const f of fields.values()){const useGuards=st.outgoing.filter(e=>e.guards.some(g=>g.field===f.name)),useEffects=st.outgoing.filter(e=>e.effects.some(g=>g.field===f.name));if(useGuards.length||useEffects.length)fieldRoles.push({field:f.name,role:useGuards.length&&useEffects.length?'decision-and-outcome':useGuards.length?'decision-condition':'event-outcome',guardTransitions:useGuards.map(e=>e.id),effectTransitions:useEffects.map(e=>e.id),importance:useGuards.length*3+useEffects.length*2});}
   fieldRoles.sort((a,b)=>b.importance-a.importance);
   let layout=st.outgoing.length===0?'terminal-receipt':guarded.length>=2||st.outgoing.length>=3?'conditional-decision':looping&&effects.length?'live-state-monitor':st.outgoing.length===1?'focused-progression':'branch-navigation';
   st.fieldRoles=fieldRoles;st.layout=layout;st.graphReachable=initialReach.has(st.id);st.depth=initialReach.get(st.id)??null;st.looping=looping;st.stateSources=[...new Set([...st.incoming,...st.outgoing].map(e=>e.originalSourceText))];
  }
  return{source:p,original,initial:clone(initial),fields,states,edges,groups,title:q.source.title||'Original workflow',unresolved:p.unresolvedOriginalClauses||[],graphReachableCount:initialReach.size,actualSourceContractQualified:true};
 }
 function compare(g,current){const x=current.fields[g.field],y=g.value;switch(g.operator){case'==':return x===y;case'!=':return x!==y;case'<':return x<y;case'<=':return x<=y;case'>':return x>y;case'>=':return x>=y;default:return false;}}
 function stateKey(s){return JSON.stringify([s.state,s.fields]);}
 function create(model){
  let current=clone(model.initial),history=[],observed=[];
  const eventFor=(state,event)=>model.states.get(state)?.outgoing.find(t=>t.event===event);
  function next(before,event){const t=eventFor(before.state,event);if(!t)return{ok:false,reason:'That action is not available in the current workflow state.'};const conditions=t.guards.map(g=>({field:g.field,operator:g.operator,expected:g.value,actual:before.fields[g.field],met:compare(g,before)}));if(conditions.some(g=>!g.met))return{ok:false,reason:'The original transition condition is not met.',conditions,transition:t.id};
   const after=clone(before),effects=[];for(const e of t.effects){const f=model.fields.get(e.field),old=after.fields[e.field],v=e.operation==='set'?e.value:e.operation==='reset'?f.initial:old+e.value;if(!typed(v,f.type))return{ok:false,reason:'The resulting local field exceeds the exact supported numeric range.',transition:t.id};after.fields[e.field]=v;effects.push({field:e.field,operation:e.operation,before:old,after:v});}
   after.state=t.toState;after.revision++;return{ok:true,after,receipt:{transition:t.id,event,fromState:before.state,toState:after.state,conditions,effects,originalSourceText:t.originalSourceText,externalEffectsExecuted:false}};
  }
  function dispatch(event){const before=clone(current),r=next(before,event);if(r.ok){history.push(before);if(history.length>80)history.shift();current=r.after;}observed.push({event,before,after:clone(current),accepted:r.ok,receipt:r.receipt||null,reason:r.reason||null});if(observed.length>80)observed.shift();return r;}
  function reset(){current=clone(model.initial);history=[];observed=[];return clone(current);}
  return{dispatch,preview:event=>next(current,event),next,reset,get current(){return clone(current);},get observed(){return clone(observed);}};
 }
 // Independent source-contract interpreter for replaying actual UI event
 // receipts and exploratory bounded traces. This does not evaluate unseen
 // original-language requirements or production code.
 function expected(model,before,event){
  const row=model.source.inferredTransitionSourceContract.find(t=>t.fromState===before.state&&t.event===event);if(!row)return{accepted:false,after:clone(before)};
  const conditions=row.guards.every(g=>{const x=before.fields[g.field],y=g.value;return g.operator==='=='?x===y:g.operator==='!='?x!==y:g.operator==='<'?x<y:g.operator==='<='?x<=y:g.operator==='>'?x>y:g.operator==='>='&&x>=y;});
  if(!conditions)return{accepted:false,after:clone(before)};
  const after=clone(before);for(const e of row.effects){const f=model.source.inferredStateFields.find(v=>v.name===e.field);const value=e.operation==='reset'?f.initial:e.operation==='set'?e.value:after.fields[e.field]+e.value;if(!typed(value,f.type))return{accepted:false,after:clone(before)};after.fields[e.field]=value;}
  after.state=row.toState;after.revision+=1;return{accepted:true,after};
 }
 function replay(model,observed){return observed.map(r=>{const x=expected(model,r.before,r.event),passed=x.accepted===r.accepted&&stateKey(x.after)===stateKey(r.after)&&x.after.revision===r.after.revision;return{actualUiEvent:r.event,actualBefore:r.before,actualAfter:r.after,independentExpectedAfter:x.after,independentExpectedAccepted:x.accepted,actualSourceContractReplayMatches:passed,actualUiEventObserved:true};});}
 function evaluate(model,runtime,limit=96){
  const queue=[{state:model.initial,events:[]}],seen=new Set(),transitions=new Map(),guardBlocked=[],mismatches=[];let examined=0;
  while(queue.length&&examined<limit){const {state,events}=queue.shift(),key=stateKey(state);if(seen.has(key)||events.length>12)continue;seen.add(key);examined++;
   for(const edge of model.states.get(state.state).outgoing){const actual=runtime.next(state,edge.event),wanted=expected(model,state,edge.event),after=actual.ok?actual.after:state,pass=actual.ok===wanted.accepted&&stateKey(after)===stateKey(wanted.after)&&after.revision===wanted.after.revision;
    if(!pass)mismatches.push({sourceTransition:edge.id,events:[...events,edge.event],actual,independentExpected:wanted});
    if(actual.ok){if(!transitions.has(edge.id))transitions.set(edge.id,{sourceTransition:edge.id,actualNativeContractTrace:[...events,edge.event],observedLocalBefore:state,observedLocalAfter:after});if(!seen.has(stateKey(after)))queue.push({state:after,events:[...events,edge.event]});}
    else if(edge.guards.length&&!guardBlocked.some(v=>v.sourceTransition===edge.id))guardBlocked.push({sourceTransition:edge.id,localState:state,actualRejectedGuard:true,originalConditions:edge.guards});
   }
  }
  return{sourceContractTransitionCount:model.edges.length,actualExploratoryLocalStates:examined,executedLocalTransitionWitnesses:[...transitions.values()],actualBlockedGuardWitnesses:guardBlocked,unreachedOriginalSourceTransitions:model.edges.filter(e=>!transitions.has(e.id)).map(e=>e.id),independentContractReplayMismatches:mismatches,boundedExplorationIncomplete:queue.length>0,actualUserFacingRuntimeExplorationNotProductionExecution:true,originalObjectiveFulfillmentEstablished:false};
 }
 return{compile,create,evaluate,replay,name,expected};
})();
