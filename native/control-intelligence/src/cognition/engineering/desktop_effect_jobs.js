'use strict';
// Requires an authorized local Node runtime exposing node:sqlite DatabaseSync.
// No substitute persistence or external dependency is silently installed.
const {DatabaseSync}=require('node:sqlite'),crypto=require('node:crypto');
const {parse,stringify}=require('./interfaces');
const {run,stateField}=require('./system');
const {PLAN,EffectError,buildRequest,resolve,nextState}=require('./desktop_effect_runtime');
function ordered(v){if(v===null||typeof v!=='object')return v;if(Array.isArray(v))return v.map(ordered);const out=Object.create(null);for(const k of Object.keys(v).sort())out[k]=ordered(v[k]);return out;}
const canon=v=>stringify(ordered(v)),pin=v=>crypto.createHash('sha256').update(canon(v)).digest('hex');
class Journal{
 constructor(file){this.db=new DatabaseSync(file);this.db.exec('PRAGMA busy_timeout=10000; PRAGMA synchronous=FULL;');this.tx(()=>{this.db.exec('CREATE TABLE IF NOT EXISTS meta(singleton INTEGER PRIMARY KEY CHECK(singleton=1),revision INTEGER NOT NULL,state TEXT);INSERT OR IGNORE INTO meta VALUES(1,0,NULL);CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY,input TEXT NOT NULL,request TEXT NOT NULL,approval TEXT NOT NULL,plan TEXT NOT NULL,revision INTEGER NOT NULL,state TEXT NOT NULL,attempts INTEGER NOT NULL DEFAULT 0,available REAL NOT NULL,lease TEXT,expires REAL,result TEXT,error TEXT);');});}
 close(){this.db.close();}
 tx(f){this.db.exec('BEGIN IMMEDIATE');try{const v=f();this.db.exec('COMMIT');return v;}catch(e){this.db.exec('ROLLBACK');throw e;}}
 meta(){return this.db.prepare('SELECT revision,state FROM meta WHERE singleton=1').get();}
 prepare(input){return this.tx(()=>{const meta=this.meta(),data=parse(stringify(input));if(stateField!==null){if(meta.state!==null)data[stateField]=parse(meta.state);else if(!Object.hasOwn(data,stateField))throw new EffectError('explicit initial state required');}
 const body={input:data,request:buildRequest(data),revision:BigInt(meta.revision),plan:PLAN.frozenEffectArchitectureDigest};return {...body,approvalDigest:pin(body)};});}
 enqueue(prepared,digest){const body={input:prepared.input,request:prepared.request,revision:prepared.revision,plan:prepared.plan};if(digest!==prepared.approvalDigest||digest!==pin(body)||body.plan!==PLAN.frozenEffectArchitectureDigest||canon(body.request)!==canon(buildRequest(body.input)))throw new EffectError('exact approved original request changed');
 return this.tx(()=>{if(BigInt(this.meta().revision)!==body.revision)throw new EffectError('state revision changed before approved enqueue');const id=crypto.randomUUID();this.db.prepare('INSERT INTO jobs(id,input,request,approval,plan,revision,state,available) VALUES(?,?,?,?,?,?,?,?)').run(id,canon(body.input),canon(body.request),digest,body.plan,Number(body.revision),nextState('idle','enqueue'),Date.now()/1000);return id;});}
 snapshot(id){return this.tx(()=>{const row=this.db.prepare('SELECT id,state,attempts,result,error,revision FROM jobs WHERE id=?').get(id);if(!row)throw new Error('unknown job');return {...row,result:row.result===null?null:parse(row.result)};});}
 retry(row,event,message){let state=nextState(row.state,event);const limit=Number(PLAN.lifecycle.retryLimit);if(state==='retry-wait'&&row.attempts>limit)state=nextState(state,'retry-limit');if(state==='retry-wait')this.db.prepare('UPDATE jobs SET state=?,available=?,lease=NULL,expires=NULL,error=? WHERE id=?').run(state,Date.now()/1000+Math.min(60,2**Math.min(row.attempts,5)),message,row.id);else this.db.prepare("UPDATE jobs SET state='failed',lease=NULL,expires=NULL,error=? WHERE id=?").run(message,row.id);}
 claim(){return this.tx(()=>{const now=Date.now()/1000;for(const row of this.db.prepare("SELECT * FROM jobs WHERE state='running' AND expires<=?").all(now))this.retry(row,'interrupted','approved worker interrupted');this.db.prepare("UPDATE jobs SET state='pending' WHERE state='retry-wait' AND available<=?").run(now);
 const row=this.db.prepare("SELECT * FROM jobs WHERE state='pending' AND available<=? ORDER BY available,id LIMIT 1").get(now);if(!row)return null;
 const fail=message=>{this.db.prepare("UPDATE jobs SET state='failed',error=? WHERE id=?").run(message,row.id);return null;};
 if(row.plan!==PLAN.frozenEffectArchitectureDigest)return fail('effect plan changed');if(stateField!==null&&this.meta().revision!==row.revision)return fail('revision conflict before network');
 const input=parse(row.input),request=parse(row.request),body={input,request,revision:BigInt(row.revision),plan:row.plan};
 if(pin(body)!==row.approval||canon(request)!==canon(buildRequest(input)))return fail('approved request identity changed');
 const lease=crypto.randomUUID();this.db.prepare('UPDATE jobs SET state=?,attempts=attempts+1,lease=?,expires=? WHERE id=?').run(nextState('pending','start'),lease,now+90,row.id);return {id:row.id,lease,input,request};});}
 cancel(id){return this.tx(()=>{const row=this.db.prepare('SELECT state FROM jobs WHERE id=?').get(id);if(!row)throw new Error('unknown job');const state=nextState(row.state,'cancel');if(state==='cancelled')this.db.prepare('UPDATE jobs SET state=?,lease=NULL,expires=NULL WHERE id=?').run(state,id);return state;});}
 finish(job,result){return this.tx(()=>{const row=this.db.prepare('SELECT * FROM jobs WHERE id=?').get(job.id);if(!row||row.state!=='running'||row.lease!==job.lease)return false;
 if(stateField!==null&&this.meta().revision!==row.revision){this.db.prepare("UPDATE jobs SET state='failed',lease=NULL,expires=NULL,error=? WHERE id=?").run('revision conflict before commit',job.id);return false;}
 const ready=nextState('running','response'),complete=nextState(ready,'commit');if(ready!=='ready'||complete!=='completed')throw new EffectError('source lifecycle commit not admitted');
 if(stateField!==null){if(!Object.hasOwn(result,stateField))throw new EffectError('inferred state result missing');this.db.prepare('UPDATE meta SET state=?,revision=revision+1 WHERE singleton=1').run(canon(result[stateField]));}
 this.db.prepare('UPDATE jobs SET state=?,result=?,lease=NULL,expires=NULL,error=NULL WHERE id=?').run(complete,canon(result),row.id);return true;});}
 fail(job,error){this.tx(()=>{const row=this.db.prepare('SELECT * FROM jobs WHERE id=?').get(job.id);if(!row||row.state!=='running'||row.lease!==job.lease)return;this.retry(row,error instanceof EffectError&&error.transient?'transient-error':'permanent-error',String(error).slice(0,512));});}
 async executeOne(transport){const job=this.claim();if(!job)return null;try{const response=await transport(job.request),result=run(resolve(job.input,response));this.finish(job,result);}catch(e){this.fail(job,e);}return this.snapshot(job.id);}
}
module.exports={Journal};
