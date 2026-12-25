import model from './model.mjs';
function fail(reason){throw new Error(reason)}
const MAX=9007199254740991n;
function roundable(i){return i>=-MAX&&i<=MAX}
function unpack(t,d=0){
  if(d>64||!Array.isArray(t)||t.length!==2)fail('Invalid state encoding');
  const [kind,p]=t;
  if(kind==='i'&&typeof p==='string'&&/^-?(0|[1-9][0-9]{0,15})$/.test(p)&&roundable(BigInt(p)))return BigInt(p);
  if(kind==='v'&&(p===null||typeof p==='boolean'||typeof p==='string'&&p.length<=4096))return p;
  if(kind==='a'&&Array.isArray(p)&&p.length<=1024)return p.map(x=>unpack(x,d+1));
  if(kind==='o'&&Array.isArray(p)&&p.length<=128){
    const o=Object.create(null);for(const row of p){if(!Array.isArray(row)||row.length!==2||typeof row[0]!=='string'||row[0].length>256||Object.hasOwn(o,row[0]))fail('Invalid state property');o[row[0]]=unpack(row[1],d+1)}return o;
  }fail('Unqualified state value')
}
function pack(x,d=0){
  if(d>64)fail('State depth exceeded');
  if(typeof x==='bigint'&&roundable(x))return ['i',String(x)];
  if(x===null||typeof x==='boolean'||typeof x==='string'&&x.length<=4096)return ['v',x];
  if(Array.isArray(x)&&x.length<=1024)return ['a',x.map(v=>pack(v,d+1))];
  if(typeof x==='object'&&x!==null&&!Array.isArray(x)&&Object.keys(x).length<=128)
    return ['o',Object.keys(x).sort().map(k=>{if(k.length>256)fail('State key too long');return [k,pack(x[k],d+1)]})];
  fail('Transition did not return qualified state data')
}
const key=t=>JSON.stringify(pack(unpack(t)));
const known=new Map(model.witnessStates.map(([t,index])=>[key(t),index]));
function obj(x){return x!==null&&typeof x==='object'&&!Array.isArray(x)}
function flag(f,state){const value=f({state});if(typeof value!=='boolean')fail('Original predicate must return a boolean');return value}
function params(index,input){
  const fields=model.actions[index].fields;if(!obj(input)||Object.keys(input).length!==Object.keys(fields).length)fail('Original arguments required');
  const out=Object.create(null);
  for(const [k,type] of Object.entries(fields)){
    if(!Object.hasOwn(input,k))fail('Missing '+k);const v=input[k];
    if(type==='text'&&typeof v==='string'&&v.length<=4096||type==='checkbox'&&typeof v==='boolean'){out[k]=v;continue}
    if(type==='integer'&&(typeof v==='string'&&/^-?(0|[1-9][0-9]{0,15})$/.test(v)||typeof v==='number'&&Number.isSafeInteger(v))&&roundable(BigInt(v))){out[k]=BigInt(v);continue}
    fail('Invalid '+k)
  }return out
}
export function inspect(t){
  const s=unpack(t);if(!obj(s))fail('Original object state required');const canonical=key(t);
  if(canonical.length>524288)fail('State exceeds working limit');
  const isGoal=flag(goal,s),enabled=actions.map(([g])=>flag(g,s));
  const exact=known.get(canonical);
  if(exact!==undefined){
    const p=model.phases[exact];
    if(isGoal!==p.goal||enabled.some((v,i)=>v!==p.enabled[i]))fail('Live original predicates disagree with recorded state');
    return {state:t,goal:isGoal,phase:exact,matched:'exact',order:p.actions.map(a=>a.action),enabled};
  }
  const matches=model.phases.filter(p=>isGoal===p.goal&&enabled.every((v,i)=>v===p.enabled[i]));
  const p=matches.length===1?matches[0]:null;
  return {state:t,goal:isGoal,phase:p?.id??null,matched:p?'availability-only':'unseen',order:p?p.actions.map(a=>a.action):enabled.flatMap((v,i)=>v?[i]:[]),enabled};
}
export function apply(t,index,input){
  if(!Number.isInteger(index)||index<0||index>=actions.length)fail('Unknown action');
  const s=unpack(t);if(!obj(s)||!flag(actions[index][0],s))fail('This action is unavailable in the current state');
  const next=actions[index][1]({state:s,arguments:params(index,input)});if(!obj(next))fail('Transition did not return object state');
  return inspect(pack(next));
}
// Recompute the exact original effect before committing a novel gesture.
export function applyCell(t,index,row,col,input){
 const b=model.spatial.bindings.find(b=>b.action===index);
 if(!b||!Number.isInteger(row)||!Number.isInteger(col)||row<0||col<0||row>=b.rows||col>=b.columns)fail('Unqualified cell');
 const args=Object.assign(Object.create(null),input);args[b.rowArgument]=String(b.rowOffset+b.rowSign*row);args[b.columnArgument]=String(b.columnOffset+b.columnSign*col);
 const old=unpack(t),next=apply(t,index,args),now=unpack(next.state),before=old[b.stateField],after=now[b.stateField];
 if(!Array.isArray(before)||!Array.isArray(after)||before.length!==b.rows||after.length!==b.rows)fail('Surface changed; use the original action');
 let hits=0;
 for(let r=0;r<b.rows;r++){
  if(!Array.isArray(before[r])||!Array.isArray(after[r])||before[r].length!==b.columns||after[r].length!==b.columns)fail('Surface shape changed; use the original action');
  for(let c=0;c<b.columns;c++)if(JSON.stringify(pack(before[r][c]))!==JSON.stringify(pack(after[r][c]))){if(r!==row||c!==col)fail('Original source would change a different cell; no change applied');hits++}
 }
 if(hits!==1&&key(t)!==key(next.state))fail('Original source did not establish the requested cell edit; no change applied');return next
}
