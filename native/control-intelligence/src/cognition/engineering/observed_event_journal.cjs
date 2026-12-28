/* Generic durable local event transport for the exact generated pure reducer. */
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const os = require('node:os');
const { DatabaseSync } = require('node:sqlite');
const { run } = require('./system');
const { parse, stringify, shape } = require('./interfaces');
const { Worker, isMainThread, workerData, parentPort } = require('node:worker_threads');
function canonical(value) {
  const sort = (v) => Array.isArray(v) ? v.map(sort) : v !== null && typeof v === 'object' ? Object.fromEntries(Object.keys(v).sort().map(k=>[k,sort(v[k])])) : v;
  return stringify(sort(value));
}
class EventJournal {
  constructor(file) {
    const bytes=fs.readFileSync(path.join(__dirname,'event_journal_contract.json'));
    if(crypto.createHash('sha256').update(bytes).digest('hex')!==EXPECTED_CONTRACT_SHA) throw Error('event journal contract identity changed');
    this.file=String(file);this.contract=parse(bytes.toString('utf8'));this.db=new DatabaseSync(this.file);
    this.db.exec('PRAGMA foreign_keys=ON; PRAGMA busy_timeout=30000; CREATE TABLE IF NOT EXISTS metadata(id INTEGER PRIMARY KEY CHECK(id=1),contract TEXT NOT NULL); CREATE TABLE IF NOT EXISTS sessions(identity TEXT PRIMARY KEY,version INTEGER NOT NULL,state TEXT NOT NULL,initial TEXT NOT NULL); CREATE TABLE IF NOT EXISTS events(sequence INTEGER PRIMARY KEY AUTOINCREMENT,session TEXT NOT NULL REFERENCES sessions(identity),identity TEXT NOT NULL,argument TEXT NOT NULL,phase TEXT NOT NULL CHECK(phase IN (\'queued\',\'completed\',\'rejected\')),result TEXT,error TEXT,UNIQUE(session,identity));');
    this.db.prepare('INSERT OR IGNORE INTO metadata VALUES(1,?)').run(EXPECTED_CONTRACT_SHA);
    if(this.db.prepare('SELECT contract FROM metadata WHERE id=1').get().contract!==EXPECTED_CONTRACT_SHA){this.close();throw Error('stored journal belongs to another transition contract');}
  }
  tx(f){this.db.exec('BEGIN IMMEDIATE');try{const v=f();this.db.exec('COMMIT');return v;}catch(e){this.db.exec('ROLLBACK');throw e;}}
  initialize(id,state){if(!shape(this.contract.stateShape,state))throw Error('initial state violates original typed interface');return this.tx(()=>{const body=canonical(state),existing=this.db.prepare('SELECT initial FROM sessions WHERE identity=?').get(id);if(existing){if(existing.initial!==body)throw Error('initial state conflict');return;}this.db.prepare('INSERT INTO sessions VALUES(?,0,?,?)').run(id,body,body);});}
  submit(session,id,event){return this.tx(()=>{const body=canonical(event),existing=this.db.prepare('SELECT sequence,argument FROM events WHERE session=? AND identity=?').get(session,id);if(existing){if(existing.argument!==body)throw Error('event identity reused with different body');return BigInt(existing.sequence);}return BigInt(this.db.prepare("INSERT INTO events(session,identity,argument,phase) VALUES(?,?,?,'queued')").run(session,id,body).lastInsertRowid);});}
  processOne(session){return this.tx(()=>{const old=this.db.prepare('SELECT version,state FROM sessions WHERE identity=?').get(session);if(!old)throw Error('unknown session');const row=this.db.prepare("SELECT sequence,identity,argument FROM events WHERE session=? AND phase='queued' ORDER BY sequence LIMIT 1").get(session);if(!row)return null;let result,body,outcome;try{result=run({state:parse(old.state),event:parse(row.argument)});body=canonical(result.state);outcome=canonical(result.result);}catch(error){this.db.prepare("UPDATE events SET phase='rejected',error=? WHERE sequence=? AND phase='queued'").run(error.name||'Error',row.sequence);return {identity:row.identity,phase:'rejected',error:error.name||'Error'};}let updated=this.db.prepare('UPDATE sessions SET version=version+1,state=? WHERE identity=? AND version=?').run(body,session,old.version);if(updated.changes!==1)throw Error('event journal revision conflict');this.db.prepare("UPDATE events SET phase='completed',result=? WHERE sequence=? AND phase='queued'").run(outcome,row.sequence);return {identity:row.identity,phase:'completed',result:result.result};});}
  // Explicit scheduling; order remains serialized by the durable database.
  async processOneAsync(session){return new Promise((resolve,reject)=>{const worker=new Worker(__filename,{workerData:{operation:'explicit-local-event-process',file:this.file,session}});worker.once('message',m=>{if(m.ok)resolve(m.value);else reject(Error(m.error));});worker.once('error',reject);worker.once('exit',code=>{if(code!==0)reject(Error('event worker exited '+code));});});}
  async processIndependent(session,workers){
    if(!Number.isSafeInteger(workers)||workers<2||workers>os.availableParallelism())throw Error('explicit worker width must fit available local processors');
    const plan=this.contract.actualOriginalParallelStateScheduling||{},commands=new Map(this.contract.actualOriginalCommandInterfaces.map(r=>[r.actualCommandIdentity,r]));
    const eligible=new Set((plan.actualOriginalParallelSourceOperationPairs||[]).filter(r=>r.actualSourceParallelExecutionEligible).map(r=>JSON.stringify([...r.operations].sort())));
    if(!eligible.size)return {phase:'original-parallel-source-admission-unresolved'};
    const prior=this.db.prepare('SELECT version,state FROM sessions WHERE identity=?').get(session);if(!prior)throw Error('unknown session');
    const queue=this.db.prepare("SELECT sequence,identity,argument FROM events WHERE session=? AND phase='queued' ORDER BY sequence LIMIT ?").all(session,workers),prefix=[],events=[];
    for(const row of queue){const event=parse(row.argument),op=event.operation;if(!commands.has(op)||events.some(e=>!eligible.has(JSON.stringify([op,e.operation].sort()))))break;prefix.push(row);events.push(event);}
    if(prefix.length<2)return {phase:'serial-processing-required',queuedPrefixExtent:prefix.length};
    const state=parse(prior.state);
    const outcomes=await Promise.all(events.map(event=>new Promise((resolve,reject)=>{
      const worker=new Worker(__filename,{workerData:{operation:'explicit-local-pure-source-transition',payload:stringify({state,event})}});
      worker.once('message',m=>{if(m.ok)resolve(parse(m.value));else reject(Error(m.error));});worker.once('error',reject);worker.once('exit',code=>{if(code!==0)reject(Error('source worker exited '+code));});
    })));
    const merged={...state},receipts=[];let committed=0;
    for(let i=0;i<outcomes.length;i++){const out=outcomes[i],row=prefix[i];if(out.error!==null){receipts.push({identity:row.identity,phase:'rejected',error:out.error});continue;}
      const next=out.result.state,writes=commands.get(events[i].operation).actualOriginalStateSlotWrites;
      if(Object.keys(next).length!==Object.keys(state).length||Object.keys(state).some(k=>!Object.hasOwn(next,k)||!Object.hasOwn(writes,k)&&canonical(next[k])!==canonical(state[k])))throw Error('actual source write footprint violated; batch uncommitted');
      for(const k of Object.keys(writes))merged[k]=next[k];committed++;receipts.push({identity:row.identity,phase:'completed',result:out.result.result});
    }
    if(!shape(this.contract.stateShape,merged))throw Error('merged state shape violated; batch uncommitted');
    return this.tx(()=>{
      const now=this.db.prepare('SELECT version,state FROM sessions WHERE identity=?').get(session),current=this.db.prepare("SELECT sequence,identity,argument FROM events WHERE session=? AND phase='queued' ORDER BY sequence LIMIT ?").all(session,prefix.length);
      if(!now||now.version!==prior.version||now.state!==prior.state||JSON.stringify(current)!==JSON.stringify(prefix))return {phase:'stale-snapshot-no-commit',requiresExplicitRetry:true};
      if(this.db.prepare('UPDATE sessions SET version=version+?,state=? WHERE identity=? AND version=?').run(committed,canonical(merged),session,prior.version).changes!==1)throw Error('parallel source revision conflict');
      for(let i=0;i<prefix.length;i++){const r=receipts[i],row=prefix[i],u=r.phase==='rejected'?this.db.prepare("UPDATE events SET phase='rejected',error=? WHERE sequence=? AND phase='queued'").run(r.error,row.sequence):this.db.prepare("UPDATE events SET phase='completed',result=? WHERE sequence=? AND phase='queued'").run(canonical(r.result),row.sequence);if(u.changes!==1)throw Error('parallel source queue revision conflict');}
      return {phase:'ordered-parallel-prefix-committed',originalSnapshotRevision:BigInt(prior.version),version:BigInt(prior.version+committed),receipts};
    });
  }
  snapshot(session,includeSourceOperation=false){const row=this.db.prepare('SELECT version,state FROM sessions WHERE identity=?').get(session);if(!row)throw Error('unknown session');return {version:BigInt(row.version),state:parse(row.state),history:this.db.prepare(includeSourceOperation?'SELECT identity,phase,result,error,argument FROM events WHERE session=? ORDER BY sequence':'SELECT identity,phase,result,error FROM events WHERE session=? ORDER BY sequence').all(session).map(r=>({identity:r.identity,phase:r.phase,result:r.result===null?null:parse(r.result),error:r.error,...(includeSourceOperation?{operation:parse(r.argument).operation}:{})}))};}
  close(){this.db.close();}
}
module.exports={EventJournal};
if(!isMainThread&&workerData&&workerData.operation==='explicit-local-event-process'){let journal;try{journal=new EventJournal(workerData.file);const value=journal.processOne(workerData.session);parentPort.postMessage({ok:true,value});}catch(error){parentPort.postMessage({ok:false,error:String(error.message||error)});}finally{if(journal)journal.close();}}

if(!isMainThread&&workerData&&workerData.operation==='explicit-local-pure-source-transition'){
 try{let outcome;try{outcome={result:run(parse(workerData.payload)),error:null};}catch(error){outcome={result:null,error:error.name||'Error'};}parentPort.postMessage({ok:true,value:stringify(outcome)});}catch(error){parentPort.postMessage({ok:false,error:String(error.message||error)});}
}
