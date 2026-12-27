'use strict';
// Local goal preview only. Source event submission is a separate API.
const crypto=require('node:crypto'),fs=require('node:fs'),path=require('node:path');
const {DatabaseSync}=require('node:sqlite'),{parse,stringify,shape}=require('./interfaces');
const {EventJournal}=require('./event_journal.cjs'),{solve}=require('./state_goal_planner.cjs');
const bytes=fs.readFileSync(path.join(__dirname,'state_goal_planner_contract.json'));
if(crypto.createHash('sha256').update(bytes).digest('hex')!==EXPECTED_PLANNER_CONTRACT_SHA)throw Error('original source planner contract changed');
const CONTRACT=parse(bytes.toString('utf8'));
function sorted(v){if(Array.isArray(v))return v.map(sorted);if(v&&typeof v==='object')return Object.fromEntries(Object.keys(v).sort().map(k=>[k,sorted(v[k])]));return v;}
function wire(v){return stringify(sorted(v));}
function validate(request){
 if(!request||typeof request!=='object'||Array.isArray(request)||Object.keys(request).length!==2||!Array.isArray(request.goal)||!request.goal.length||!Array.isArray(request.events))throw Error('explicit original goal projection and action domain required');
 const fields=CONTRACT.actualExactDeclaredGoalProjectionRoles,seen=new Set(),predicates=new Map((CONTRACT.actualSourceBooleanGoalConditions||[]).map(r=>[r.actualGoalIdentity,r]));
 for(const r of request.goal){
  if(!r||typeof r!=='object'||Array.isArray(r))throw Error('original typed source goal required');let key;
  if(Object.keys(r).length===2&&typeof r.path==='string'&&Object.hasOwn(r,'equals')){
   if(!Object.hasOwn(fields,r.path)||!shape(fields[r.path],r.equals))throw Error('original typed target projection mismatch');key=wire(['projection',r.path]);
  }else if(Object.keys(r).length===3&&typeof r.predicate==='string'&&Object.hasOwn(r,'arguments')&&typeof r.equals==='boolean'){
   if(!predicates.has(r.predicate)||!shape(predicates.get(r.predicate).actualOriginalTypedArguments,r.arguments))throw Error('original typed Boolean source predicate mismatch');key=wire(['source-predicate',r.predicate,r.arguments]);
  }else throw Error('unrecognized source goal condition');
  if(seen.has(key))throw Error('duplicate original source goal condition');seen.add(key);
 }
 const ops=new Map(CONTRACT.actualOriginalCommandInterfaces.map(r=>[r.actualCommandIdentity,r.actualOriginalTypedArguments]));
 for(const r of request.events){if(!r||Object.keys(r).length!==2||!ops.has(r.operation)||!shape(ops.get(r.operation),r.arguments))throw Error('explicit original typed source event mismatch');}
}
function connect(file){const db=new DatabaseSync(file);db.exec('PRAGMA busy_timeout=30000; CREATE TABLE IF NOT EXISTS source_goal_preview(id TEXT PRIMARY KEY,contract TEXT NOT NULL,session TEXT NOT NULL,base_revision TEXT NOT NULL,initial TEXT NOT NULL,request TEXT NOT NULL,cursor TEXT,revision INTEGER NOT NULL DEFAULT 0,status TEXT NOT NULL)');return db;}
function snapshot(file,session){const j=new EventJournal(file);try{const query=j.db.prepare('SELECT version,state FROM sessions WHERE identity=?');query.setReadBigInts(true);const row=query.get(session);if(!row)throw Error('unknown original source session');const s={version:row.version,state:parse(row.state)};if(!shape(CONTRACT.actualSourceStateShape,s.state))throw Error('original source state contract mismatch');return s;}finally{j.close();}}
function start(file,session,request,expansions){validate(request);const s=snapshot(file,session),id=crypto.randomUUID(),db=connect(file);try{db.prepare("INSERT INTO source_goal_preview(id,contract,session,base_revision,initial,request,status) VALUES(?,?,?,?,?,?,'pending')").run(id,EXPECTED_PLANNER_CONTRACT_SHA,session,String(s.version),wire(s.state),wire(request));}finally{db.close();}return resume(file,id,expansions);}
function summary(id,version,status,state){return {preview:id,originalStateRevision:String(version),status,actions:state?state.solution:null,goalState:state?state.goalState:null,frontierCount:state?BigInt(state.frontier.length):0n,expanded:state?state.expanded:0n,eventSubmissionAuthorized:false,applicationStateModified:false};}
function resume(file,id,expansions,session){
 if(typeof expansions!=='bigint'||expansions<=0n||expansions>=(1n<<63n))throw Error('explicit positive search work quantum required');
 const db=connect(file);try{
 const saved=db.prepare('SELECT * FROM source_goal_preview WHERE id=? AND contract=?');saved.setReadBigInts(true);const row=saved.get(id,EXPECTED_PLANNER_CONTRACT_SHA);if(!row||session!==undefined&&row.session!==session)throw Error('unknown source goal preview in this session');
 let s=snapshot(file,row.session);if(String(s.version)!==String(row.base_revision)||wire(s.state)!==row.initial)throw Error('original application state changed; create a new preview');
 const request=parse(row.request),cursor=row.cursor?parse(row.cursor):null;validate(request);
 if(row.status!=='pending')return summary(id,row.base_revision,row.status,cursor);
 const goals=request.goal.map(r=>({kind:Object.hasOwn(r,"path")?"projection":"source-predicate",...r}));const result=solve({initial:s.state,goal:goals,events:request.events,cursor,maxExpansions:expansions});if(result.executionAuthorized!==false)throw Error('planner cannot authorize event execution');
 db.exec('BEGIN IMMEDIATE');try{
 const read=db.prepare('SELECT version,state FROM sessions WHERE identity=?');read.setReadBigInts(true);const live=read.get(row.session);if(!live||String(live.version)!==String(row.base_revision)||wire(parse(live.state))!==row.initial)throw Error('application state changed during planning; preview not published');
 const update=db.prepare('UPDATE source_goal_preview SET cursor=?,revision=revision+1,status=? WHERE id=? AND revision=?').run(wire(result.cursor),result.status==='resource-frontier-pending'?'pending':result.status,id,row.revision);if(BigInt(update.changes)!==1n)throw Error('preview cursor changed; reopen current preview');db.exec('COMMIT');
 }catch(e){db.exec('ROLLBACK');throw e;}
 return summary(id,row.base_revision,result.status,result.cursor);
 }finally{db.close();}
}
if(require.main===module){
 const a=process.argv.slice(2);if(a.length<5||a[0]!=='--db')throw Error('usage: node state_goal_preview.cjs --db PATH start SESSION REQUEST --expansions N | resume ID --expansions N');
 let result;if(a[2]==='start'&&a.length===7&&a[5]==='--expansions')result=start(a[1],a[3],parse(a[4]),BigInt(a[6]));else if(a[2]==='resume'&&a.length===6&&a[4]==='--expansions')result=resume(a[1],a[3],BigInt(a[5]));else throw Error('explicit goal preview command required');process.stdout.write(wire(result)+'\n');
}
module.exports={start,resume};
