'use strict';
// Local browser transport for the exact generated state command ABI.
// No application domain operation is implemented here.
const http=require('node:http'), fs=require('node:fs'), path=require('node:path'), crypto=require('node:crypto');
const {parse,shape,stringify}=require('./interfaces');
const {EventJournal}=require('./event_journal.cjs');
const PLAN=parse(fs.readFileSync(path.join(__dirname,'application_ui_plan.json'),'utf8'));
const CONTRACT=parse(fs.readFileSync(path.join(__dirname,'event_journal_contract.json'),'utf8'));
if(PLAN.runtimeMode!=='state'||stringify(PLAN.stateContract)!==stringify(CONTRACT))throw Error('exact state UI contract identity mismatch');
function exact(text){
 if(typeof text!=='string')throw Error('exact JSON text required');
 const v=parse(text);
 function bounded(x){if(typeof x==='bigint'&&(x<-(1n<<63n)||x>=(1n<<64n)))throw Error('original JSON integer extent');if(Array.isArray(x))x.forEach(bounded);else if(x&&typeof x==='object')Object.values(x).forEach(bounded);}
 bounded(v);return v;
}
function typed(spec,value){
 switch(spec.kind){
 case'integer':case'unsignedInteger':if(typeof value!=='string'||! /^-?[0-9]+$/.test(value))throw Error('exact decimal integer required');return BigInt(value);
 case'number':{const v=exact(value);if(typeof v!=='number'&&typeof v!=='bigint')throw Error('exact JSON number required');return v;}
 case'any':return exact(value);
 case'union':if(!value||!Number.isInteger(value.branch)||value.branch<0||value.branch>=spec.options.length)throw Error('explicit original representation alternative required');return typed(spec.options[value.branch],value.value);
 case'array':if(!Array.isArray(value))throw Error('array required');return value.map(v=>typed(spec.items,v));
 case'record':{
   if(!value||!value.fields||typeof value.fields!=='object'||Array.isArray(value.fields))throw Error('named record required');
   const fields=value.fields,result=Object.create(null);for(const [k,v] of Object.entries(fields)){if(!Object.hasOwn(spec.fields,k))throw Error('unknown named record field');result[k]=typed(spec.fields[k],v);}
   if(spec.additional){const extra=exact(value.additional||'{}');if(!extra||typeof extra!=='object'||Array.isArray(extra))throw Error('additional JSON object required');for(const[k,v]of Object.entries(extra)){if(Object.hasOwn(spec.fields,k))throw Error('additional field conflicts with declared field');result[k]=v;}}
   return result;}
 default:return value;
 }
}
function display(v){if(typeof v==='bigint')return v.toString();if(Array.isArray(v))return v.map(display);if(v&&typeof v==='object')return Object.fromEntries(Object.entries(v).map(([k,x])=>[k,display(x)]));return v;}
async function dispatch(db,action,body){
 const session=body.session;if(typeof session!=='string'||!session.trim())throw Error('explicit session identity required');
 const journal=new EventJournal(db);
 try{
  if(action==='initialize'){journal.initialize(session,typed(CONTRACT.stateShape,body.state));return {session,...journal.snapshot(session,true)};}
  if(action==='inspect')return {session,...journal.snapshot(session,true)};
  if(action==='goal-preview-start'||action==='goal-preview-resume'){
   const planner=CONTRACT.actualOriginalGoalPreviewSourcePlan;
   if(planner?.actualGeneratedSourcePlanningTransport!=='javascript')throw Error('original source goal planner unavailable');
   const {start,resume}=require('./state_goal_preview.cjs');if(typeof body.expansions!=='string'||!/^\d+$/.test(body.expansions))throw Error('explicit positive search work quantum required');
   const quantum=BigInt(body.expansions),manifest=planner.actualSourcePlannerManifest;let preview;
   if(action==='goal-preview-start'){const paths=manifest.actualExactDeclaredGoalProjectionRoles,ops=new Map(manifest.actualOriginalCommandInterfaces.map(r=>[r.actualCommandIdentity,r.actualOriginalTypedArguments]));const predicates=new Map((manifest.actualSourceBooleanGoalConditions||[]).map(r=>[r.actualGoalIdentity,r]));const request={goal:body.goal.map(r=>Object.hasOwn(r,"path")?({path:r.path,equals:typed(paths[r.path],r.equals)}):({predicate:r.predicate,arguments:typed(predicates.get(r.predicate).actualOriginalTypedArguments,r.arguments),equals:r.equals})),events:body.events.map(r=>({operation:r.operation,arguments:typed(ops.get(r.operation),r.arguments)}))};preview=start(db,session,request,quantum);}
   else preview=resume(db,body.preview,quantum,session);
   return {session,...journal.snapshot(session,true),goalPreview:preview};
  }
  if(action==='submit-event'||action==='preview-event'){
   const op=CONTRACT.actualOriginalCommandInterfaces.find(r=>r.actualCommandIdentity===body.operation);if(!op)throw Error('unknown original source operation');
   const args=typed(op.actualOriginalTypedArguments,body.arguments);if(!shape(op.actualOriginalTypedArguments,args))throw Error('original command argument mismatch');
   const snapshot=journal.snapshot(session,true),event={operation:body.operation,arguments:args};
   if(action==='preview-event'){const result=require('./system').run({state:snapshot.state,event});return {session,...snapshot,preview:{revision:snapshot.version,proposedState:result.state,result:result.result,persisted:false}};}
   const id=body.eventIdentity;if(typeof id!=='string'||!id.trim())throw Error('explicit event identity required');
   journal.submit(session,id,event);return {session,...journal.snapshot(session,true)};
  }
  if(action==='process-independent'){const lastOperation=await journal.processIndependent(session,body.workers);return {session,lastOperation,...journal.snapshot(session,true)};}
  if(action==='process'||action==='process-background'){const lastOperation=action==='process'?journal.processOne(session):await journal.processOneAsync(session);return {session,lastOperation,...journal.snapshot(session,true)};}
  throw Error('unknown original state lifecycle operation');
 }finally{journal.close();}
}
const options=Object.create(null);for(let i=2;i<process.argv.length;i+=2){const flag=process.argv[i];if(!['--db','--port'].includes(flag)||typeof process.argv[i+1]!=='string'||Object.hasOwn(options,flag))throw Error('usage: node application_state_ui.cjs --db PATH [--port PORT]');options[flag]=process.argv[i+1];}
const db=options['--db'],port=Number(options['--port']||8765);if(!db||!Number.isInteger(port)||port<1||port>65535)throw Error('explicit local database and valid port required');
const token=crypto.randomBytes(32).toString('base64url');
function send(res,code,body,kind='application/json; charset=utf-8'){const bytes=Buffer.isBuffer(body)?body:Buffer.from(JSON.stringify(display(body)));res.writeHead(code,{'Content-Type':kind,'Content-Length':bytes.length,'Cache-Control':'no-store','X-Content-Type-Options':'nosniff','Content-Security-Policy':"default-src 'self'; frame-ancestors 'none'; base-uri 'none'"});res.end(bytes);}
const assets={'/':['index.html','text/html'],'/ui.js':['ui.js','application/javascript'],'/style.css':['style.css','text/css']};
http.createServer(async(req,res)=>{
 try{
  if(!['127.0.0.1:'+port,'localhost:'+port].includes(req.headers.host))return send(res,403,{error:'local host required'});
  if(req.method==='GET'){
   if(req.url==='/plan')return send(res,200,{plan:PLAN,token});
   if(!Object.hasOwn(assets,req.url))return send(res,404,{error:'unknown route'});
   const [file,kind]=assets[req.url];return send(res,200,fs.readFileSync(path.join(__dirname,'application_ui',file)),kind+'; charset=utf-8');
  }
  const supplied=req.headers['x-local-application-token'];if(req.method!=='POST'||typeof supplied!=='string'||Buffer.byteLength(supplied)!==Buffer.byteLength(token)||!crypto.timingSafeEqual(Buffer.from(supplied),Buffer.from(token)))return send(res,403,{error:'local application request not admitted'});
  if(!req.url.startsWith('/operation/'))return send(res,404,{error:'unknown operation'});
  const length=Number(req.headers['content-length']);if(!Number.isSafeInteger(length)||length<=0||length>2*1024*1024)return send(res,400,{error:'request extent'});
  let chunks=[],size=0;for await(const chunk of req){size+=chunk.length;if(size>length)throw Error('request extent');chunks.push(chunk);}if(size!==length)throw Error('request extent');
  const body=JSON.parse(Buffer.concat(chunks).toString('utf8'));return send(res,200,await dispatch(db,req.url.slice('/operation/'.length),body));
 }catch(e){if(!res.headersSent)send(res,400,{error:String(e.message||e)});else res.end();}
}).listen(port,'127.0.0.1');
