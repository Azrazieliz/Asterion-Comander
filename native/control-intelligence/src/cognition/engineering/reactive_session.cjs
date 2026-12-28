'use strict';
// Exact generated source-defined reactive draft. No application state or
// external effect can be committed through this partial computation API.
const crypto=require('node:crypto'),fs=require('node:fs'),path=require('node:path'),readline=require('node:readline');
const {shape,parse,stringify}=require('./interfaces'),{solve}=require('./reactive_kernel.cjs'),{run}=require('./system');
const bytes=fs.readFileSync(path.join(__dirname,'reactive_source_architecture.json')),PLAN=parse(bytes.toString('utf8')),PIN=crypto.createHash('sha256').update(bytes).digest('hex');
const INPUT=PLAN.actualOriginalInputShape,OUTPUT=PLAN.actualOriginalOutputShape,COMPONENTS=PLAN.actualSourceResultComponents;
function sorted(v){if(Array.isArray(v))return v.map(sorted);if(v&&typeof v==='object')return Object.fromEntries(Object.keys(v).sort().map(k=>[k,sorted(v[k])]));return v;}
function wire(v){return stringify(sorted(v));}
function clone(v){return parse(stringify(v));}
function requiredMissing(draft){const optional=new Set(INPUT.optionalFields||[]);return Object.keys(INPUT.fields).filter(k=>!optional.has(k)&&!Object.hasOwn(draft,k));}
function validatePatch(draft,changes,remove){
 if(!changes||typeof changes!=='object'||Array.isArray(changes)||!Array.isArray(remove)||remove.some(k=>typeof k!=='string')||new Set(remove).size!==remove.length||remove.some(k=>Object.hasOwn(changes,k)))throw Error('explicit nonoverlapping typed draft updates required');
 const candidate=clone(draft);for(const[k,v]of Object.entries(changes)){if(!Object.hasOwn(INPUT.fields,k)&&INPUT.additional!==true)throw Error('unknown original input role: '+k);if(Object.hasOwn(INPUT.fields,k)&&!shape(INPUT.fields[k],v))throw Error('original typed input role mismatch: '+k);candidate[k]=clone(v);}
 for(const k of remove){if(!Object.hasOwn(INPUT.fields,k)&&!Object.hasOwn(candidate,k))throw Error('unknown original draft removal role');delete candidate[k];}
 const changed=new Set([...Object.keys(candidate),...Object.keys(draft)].filter(k=>!Object.hasOwn(candidate,k)||!Object.hasOwn(draft,k)||wire(candidate[k])!==wire(draft[k])));return [candidate,changed];
}
function evaluate(draft,previous=null,changed=null){
 const completeInput=shape(INPUT,draft),preview=Object.create(null),executed=[];
 for(const spec of COMPONENTS){const id=spec.id,roles=spec.actualSourceDependencyInputRoles,full=spec.actualRequiresCompleteInput,missing=full?requiredMissing(draft):roles.filter(r=>!Object.hasOwn(draft,r));
  if(full&&!completeInput||missing.length){preview[id]={status:'missing-original-input',missingRoles:missing};continue;}
  if(previous&&Object.hasOwn(previous,id)&&changed&&(full?!changed.size:roles.every(r=>!changed.has(r)))){preview[id]=previous[id];continue;}
  const componentInput=full?draft:Object.fromEntries(roles.map(r=>[r,draft[r]]));executed.push(id);
  try{const result=solve({component:id,input:componentInput});if(!shape(spec.actualOriginalResultShape,result))throw Error('original source component result type mismatch');preview[id]={status:'available-preview',value:result};}
  catch(e){preview[id]={status:'source-preview-unresolved',error:String(e.message||e)};}
 }
 let final=null,fullError=null;
 if(completeInput){try{final=run(draft);}catch(e){fullError=String(e.message||e);}
  if(final!==null){if(!shape(OUTPUT,final))throw Error('original whole source result shape mismatch');
   for(const spec of COMPONENTS){const id=spec.id,field=spec.actualOriginalResultField,current=preview[id];if(!Object.hasOwn(final,field))throw Error('original guaranteed result role missing');
    if(current.status==='available-preview'&&wire(current.value)!==wire(final[field]))throw Error('independent source preview contradicted original complete output');
    if(current.status==='source-preview-unresolved')throw Error('source preview failed while exact original whole source succeeded');
    preview[id]={status:current.status==='available-preview'?'original-whole-source-confirmed':'whole-source-only',value:final[field]};
   }
  }
 }
 return {components:preview,computedComponentsThisRevision:executed,sourceInputComplete:completeInput,originalWholeComputationComplete:final!==null,originalCompleteOutput:final,originalWholeSourceError:fullError,applicationStateCommitted:false,externalEffectsAuthorized:false};
}
class ReactiveSession{
 #db=null;#identity;#revision=0n;#draft=parse('{}');#view=null;
 constructor(db=null,identity=null){if(db!==null){if(typeof identity!=='string'||!identity.trim())throw Error('explicit original draft identity required for persistence');const{DatabaseSync}=require('node:sqlite');this.#db=new DatabaseSync(db);this.#db.exec('PRAGMA busy_timeout=30000; CREATE TABLE IF NOT EXISTS reactive_source_drafts(plan TEXT NOT NULL,identity TEXT NOT NULL,revision INTEGER NOT NULL,draft TEXT NOT NULL,PRIMARY KEY(plan,identity))');this.#identity=identity;this.#db.prepare('INSERT OR IGNORE INTO reactive_source_drafts VALUES(?,?,0,?)').run(PIN,identity,'{}');}}
 #read(){if(!this.#db)return [this.#revision,this.#draft];const query=this.#db.prepare('SELECT revision,draft FROM reactive_source_drafts WHERE plan=? AND identity=?');query.setReadBigInts(true);const row=query.get(PIN,this.#identity);if(!row)throw Error('unknown exact original source draft');return [row.revision,parse(row.draft)];}
 #snapshot(){return clone({revision:this.#revision,draft:this.#draft,...this.#view,draftPersisted:this.#db!==null});}
 inspect(){const[revision,draft]=this.#read();if(this.#view===null||revision!==this.#revision||wire(draft)!==wire(this.#draft)){this.#view=evaluate(draft);this.#revision=revision;this.#draft=clone(draft);}return this.#snapshot();}
 patch(request){
  let transaction=false;if(this.#db){this.#db.exec('BEGIN IMMEDIATE');transaction=true;}
  try{const[base,before]=this.#read();if(!request||Object.keys(request).length!==3||!Object.hasOwn(request,'set')||!Object.hasOwn(request,'remove')||typeof request.expectedRevision!=='bigint'||request.expectedRevision!==base)throw Error('original draft revision changed; reopen before editing');
   const[draft,changed]=validatePatch(before,request.set,request.remove);let revision=base;if(changed.size){if(base>=(1n<<63n)-1n)throw Error('start new original source draft revision');revision=base+1n;}
   let previous=null;if(this.#view!==null&&this.#revision===base&&wire(this.#draft)===wire(before)){previous=Object.fromEntries(Object.entries(this.#view.components).filter(([_,v])=>v.status!=='whole-source-only').map(([k,v])=>[k,v.status==='original-whole-source-confirmed'?{status:'available-preview',value:v.value}:v]));}
   const view=!changed.size&&this.#view!==null&&this.#revision===base&&wire(this.#draft)===wire(before)?{...this.#view,computedComponentsThisRevision:[]}:evaluate(draft,previous,changed);
   if(this.#db){if(revision!==base&&BigInt(this.#db.prepare('UPDATE reactive_source_drafts SET revision=?,draft=? WHERE plan=? AND identity=? AND revision=?').run(revision,wire(draft),PIN,this.#identity,base).changes)!==1n)throw Error('original draft changed concurrently');this.#db.exec('COMMIT');transaction=false;}
   this.#revision=revision;this.#draft=clone(draft);this.#view=view;return this.#snapshot();
  }catch(e){if(transaction)this.#db.exec('ROLLBACK');throw e;}
 }
 close(){if(this.#db)this.#db.close();}
}
if(require.main===module){
 const a=process.argv.slice(2);let db=null,identity=null;if(a.length===4&&a[0]==='--db'&&a[2]==='--session'){db=a[1];identity=a[3];}else if(a.length)throw Error('usage: node reactive_session.cjs [--db PATH --session ID]');
 const session=new ReactiveSession(db,identity),lines=readline.createInterface({input:process.stdin,crlfDelay:Infinity});
 lines.on('line',line=>{try{const r=parse(line);process.stdout.write(wire(Object.keys(r).length===1&&r.operation==='inspect'?session.inspect():session.patch(r))+'\n');}catch(e){process.stdout.write(wire({error:String(e.message||e),draftUpdateCommitted:false})+'\n');}});lines.on('close',()=>session.close());
}
module.exports={ReactiveSession};
