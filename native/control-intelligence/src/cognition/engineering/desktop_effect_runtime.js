'use strict';
const fs=require('node:fs'),path=require('node:path');
const {parse,stringify,shape}=require('./interfaces');
const PLAN=parse(fs.readFileSync(path.join(__dirname,'effect-plan.json'),'utf8'));
const NETWORK=PLAN.network;
class EffectError extends Error{constructor(message,transient=false){super(message);this.transient=transient;}}
const own=(o,k)=>Object.prototype.hasOwnProperty.call(o,k);
function pointer(value,p){if(p==='')return value;if(!p.startsWith('/'))throw new EffectError('invalid original value path');for(const raw of p.slice(1).split('/')){const k=raw.replace(/~1/g,'/').replace(/~0/g,'~');if(value!==null&&typeof value==='object'&&own(value,k))value=value[k];else throw new EffectError('original source value missing');}return value;}
function matches(spec,x){if(spec.kind==='record'){return x!==null&&typeof x==='object'&&!Array.isArray(x)&&(spec.additional===true||Object.keys(x).length===Object.keys(spec.fields).length)&&Object.entries(spec.fields).every(([k,s])=>own(x,k)&&matches(s,x[k]));}
 if(spec.kind==='array')return Array.isArray(x)&&x.length<=4096&&x.every(v=>matches(spec.items,v));
 if(!shape(spec,x))return false;
 if(spec.kind==='integer'||spec.kind==='number')return(!own(spec,'minimum')||x>=spec.minimum)&&(!own(spec,'maximum')||x<=spec.maximum);return true;}
function project(value,spec){if(spec.kind==='number'&&typeof value==='bigint'){const n=Number(value);if(!Number.isSafeInteger(n)||BigInt(n)!==value)throw new EffectError('source number exceeds exact target representation');value=n;}if(spec.kind==='record'){if(value===null||typeof value!=='object'||Array.isArray(value))throw new EffectError('source response record expected');const out=Object.create(null);for(const[k,s]of Object.entries(spec.fields)){if(!own(value,k))throw new EffectError('source response member missing');out[k]=project(value[k],s);}value=out;}
 else if(spec.kind==='array'){if(!Array.isArray(value)||value.length>4096)throw new EffectError('source response extent');value=value.map(x=>project(x,spec.items));}
 if(!matches(spec,value))throw new EffectError('source response projection type mismatch');return value;}
function bind(input,p,value){if(!p.startsWith('/'))throw new EffectError('source response input path');const out=parse(stringify(input));let at=out;const parts=p.slice(1).split('/').map(k=>k.replace(/~1/g,'/').replace(/~0/g,'~'));for(const k of parts.slice(0,-1)){if(!own(at,k))at[k]=Object.create(null);if(at[k]===null||typeof at[k]!=='object'||Array.isArray(at[k]))throw new EffectError('source response parent is not a record');at=at[k];}const last=parts[parts.length-1];if(own(at,last))throw new EffectError('source response field cannot be overridden');at[last]=value;return out;}
function encode(x){if(typeof x!=='string'&&typeof x!=='boolean'&&typeof x!=='bigint')throw new EffectError('original request scalar type');return encodeURIComponent(String(x)).replace(/[!'()*]/g,c=>'%'+c.charCodeAt(0).toString(16).toUpperCase());}
function buildRequest(input){if(PLAN.complete!==true||PLAN.networkExecutionAuthorized!==false||NETWORK.method!=='GET'||NETWORK.readOnlyContractMethod!==true)throw new EffectError('unqualified original effect plan');
 const base=NETWORK.originalServiceBaseUrl, origin=new URL(base);if(origin.protocol!=='https:'||origin.host!==NETWORK.approvedOrigin||origin.username||origin.password||origin.search||origin.hash)throw new EffectError('reviewed HTTPS origin changed');
 let pathname=NETWORK.originalPathTemplate;const query=[];
 for(const p of NETWORK.requestParameterBindings){const v=pointer(input,p.originalInputField);if(!matches(p.schema,v))throw new EffectError('reviewed source parameter type mismatch');const encoded=encode(v);if(p.location==='path')pathname=pathname.split('{'+p.name+'}').join(encoded);else if(p.location==='query')query.push(encode(p.name)+'='+encoded);else throw new EffectError('unadmitted source parameter location');}
 if(!pathname.startsWith('/')||/\.\.|[{}]/.test(pathname))throw new EffectError('source request path unresolved');
 const url=base.replace(/\/+$/,'')+pathname+(query.length?'?'+query.join('&'):'');const dest=new URL(url);if(dest.protocol!=='https:'||dest.host!==origin.host||dest.username||dest.password||dest.hash)throw new EffectError('request leaves exact reviewed origin');return {method:'GET',url};}
async function fetchReviewed(request){if(request.method!=='GET')throw new EffectError('source approved GET required');const dest=new URL(request.url);if(dest.protocol!=='https:'||dest.host!==NETWORK.approvedOrigin||dest.username||dest.password||dest.hash)throw new EffectError('unreviewed HTTPS destination');
 const controller=new AbortController();const timeout=setTimeout(()=>controller.abort(),20000);
 try{const response=await fetch(request.url,{method:'GET',redirect:'manual',credentials:'omit',cache:'no-store',headers:{Accept:'application/json'},signal:controller.signal});
 if(response.status!==200)throw new EffectError('reviewed service HTTP '+response.status,[408,429].includes(response.status)||response.status>=500&&response.status<600);
 if(!(response.headers.get('content-type')||'').toLowerCase().startsWith('application/json'))throw new EffectError('reviewed service response is not JSON');
 if(!response.body)throw new EffectError('reviewed service has no body');const reader=response.body.getReader(),chunks=[];let total=0;try{for(;;){const {done,value}=await reader.read();if(done)break;total+=value.byteLength;if(total>2*1024*1024){await reader.cancel();throw new EffectError('reviewed service response too large');}chunks.push(value);}}finally{reader.releaseLock();}
 try{return parse(new TextDecoder('utf-8',{fatal:true}).decode(Buffer.concat(chunks)));}catch(e){throw new EffectError('invalid original service JSON response');}}
 catch(e){if(e instanceof EffectError)throw e;throw new EffectError('reviewed network unavailable',true);}finally{clearTimeout(timeout);}}
function resolve(input,response){return bind(input,NETWORK.targetOriginalInputField,project(pointer(response,NETWORK.responseValuePath),NETWORK.targetInputProjection));}
function nextState(state,event){return PLAN.lifecycle.transitionGraph.find(r=>r.state===state&&r.event===event)?.nextState||state;}
module.exports={PLAN,EffectError,buildRequest,fetchReviewed,resolve,nextState};
