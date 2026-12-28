'use strict';
// Exact finite owner-supplied source inversion; local proposal only.
const fs=require('node:fs'),path=require('node:path'),readline=require('node:readline'),{parse,shape,stringify}=require('./interfaces'),{solve}=require('./source_inverse_kernel.cjs');
const PLAN=parse(fs.readFileSync(path.join(__dirname,'source_inverse_architecture.json'),'utf8')),INPUT=PLAN.actualOriginalInputShape,COMPONENTS=new Map(PLAN.actualSourceConstraintComponents.map(r=>[r.id,r]));
function sorted(v){if(Array.isArray(v))return v.map(sorted);if(v&&typeof v==='object')return Object.fromEntries(Object.keys(v).sort().map(k=>[k,sorted(v[k])]));return v;}
function wire(v){return stringify(sorted(v));}
function clone(v){return parse(stringify(v));}
function grants(work,pending){if(typeof work!=='bigint'||typeof pending!=='bigint'||work<=0n||pending<=0n||work>=(1n<<63n)||pending>=(1n<<63n))throw Error('explicit positive inverse work and pending frontier extents required');}
function record(v){return v&&typeof v==='object'&&!Array.isArray(v);}
function request(base,goals,domains){
 if(!record(base)||!Array.isArray(goals)||!goals.length||!record(domains))throw Error('explicit original typed draft, source goals and finite domains required');
 const fields=INPUT.fields;for(const[k,v]of Object.entries(base)){if(!Object.hasOwn(fields,k)&&INPUT.additional!==true||Object.hasOwn(fields,k)&&!shape(fields[k],v))throw Error('original base input role mismatch');}
 const seen=new Set();for(const g of goals){if(!record(g)||Object.keys(g).length!==2||!Object.hasOwn(g,'equals')||!COMPONENTS.has(g.role)||seen.has(g.role)||!shape(COMPONENTS.get(g.role).actualOriginalOutputShape,g.equals))throw Error('original desired source output role mismatch');seen.add(g.role);}
 const normalized=Object.create(null);for(const[role,values]of Object.entries(domains)){if(!Object.hasOwn(fields,role)||!Array.isArray(values)||!values.length||values.some(v=>!shape(fields[role],v)))throw Error('original finite editable source domain mismatch');const choices=Object.hasOwn(base,role)?[base[role],...values]:values;const unique=new Map();for(const item of choices)if(!unique.has(wire(item)))unique.set(wire(item),clone(item));normalized[role]=[...unique.values()];}
 if(Object.keys(fields).some(k=>!Object.hasOwn(base,k)&&!Object.hasOwn(normalized,k)&&!(INPUT.optionalFields||[]).includes(k)))throw Error('missing original required input role without explicit finite domain');
 return {base:clone(base),roles:Object.keys(normalized).sort(),domains:normalized,goals:clone(goals)};
}
class InversePreview{
 #request=null;#cursor=null;#result=null;
 start(base,goals,domains,maxExpansions,maxPending){grants(maxExpansions,maxPending);const frozen=request(base,goals,domains),result=solve({...frozen,cursor:null,maxExpansions,maxPending});this.#request=frozen;this.#cursor=result.cursor;this.#result=result;return this.summary();}
 resume(maxExpansions,maxPending){grants(maxExpansions,maxPending);if(!this.#request)throw Error('start an explicit original inverse preview');if(this.#result.status!=='resource-frontier-pending')return this.summary();if(BigInt(this.#cursor.frontier.length)>maxPending)throw Error('renew pending frontier extent to retain exact unfinished source work');const result=solve({...this.#request,cursor:this.#cursor,maxExpansions,maxPending});this.#cursor=result.cursor;this.#result=result;return this.summary();}
 summary(){const r=this.#result;if(r.executionAuthorized!==false||r.draftModified!==false)throw Error('source inverse cannot authorize draft changes');let patch=null;if(r.proposal!==null){const v=r.proposal.input;if(!shape(INPUT,v))throw Error('exact inverse proposal input shape mismatch');patch=Object.fromEntries(this.#request.roles.filter(k=>!Object.hasOwn(this.#request.base,k)||wire(v[k])!==wire(this.#request.base[k])).map(k=>[k,v[k]]));if(BigInt(Object.keys(patch).length)!==r.proposal.cost)throw Error('exact inverse proposal change count mismatch');}
 return clone({status:r.status,proposedPatch:patch,proposedOutput:r.proposal?.output??null,minimumChangedRolesWithinSuppliedDomain:r.proposal?.cost??null,pendingFrontier:BigInt(this.#cursor.frontier.length),expanded:this.#cursor.expanded,workThisGrant:r.workThisGrant,draftModified:false,externalEffectsAuthorized:false});}
}
if(require.main===module){const preview=new InversePreview(),lines=readline.createInterface({input:process.stdin,crlfDelay:Infinity});lines.on('line',line=>{try{const r=parse(line);let result;if(r.operation==='start')result=preview.start(r.base,r.goals,r.domains,r.maxExpansions,r.maxPending);else if(r.operation==='resume')result=preview.resume(r.maxExpansions,r.maxPending);else throw Error('explicit inverse preview operation required');process.stdout.write(wire(result)+'\n');}catch(e){process.stdout.write(wire({error:String(e.message||e),draftModified:false})+'\n');}});}
module.exports={InversePreview};
