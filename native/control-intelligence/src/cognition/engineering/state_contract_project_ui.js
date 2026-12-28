"use strict";
const el=(tag,text)=>{const n=document.createElement(tag);if(text!==undefined)n.textContent=text;return n};
const by=id=>document.getElementById(id);
let session,contract,revision=null,initialReader;
function field(spec,name,parent){
  if(spec.kind==="record"){
    const group=el("fieldset"),legend=el("legend",name);group.append(legend);parent.append(group);
    const readers=Object.entries(spec.fields).map(([k,t])=>[k,field(t,k,group)]);
    return ()=>"{"+readers.map(([k,read])=>JSON.stringify(k)+":"+read()).join(",")+"}";
  }
  const label=el("label",name);parent.append(label);
  if(spec.kind==="boolean"){const n=el("input");n.type="checkbox";label.append(n);return ()=>n.checked?"true":"false"}
  if(spec.kind==="null"){label.append(el("small"," null"));return ()=>"null"}
  const n=el(["array","union","any"].includes(spec.kind)?"textarea":"input");n.setAttribute("aria-label",name);parent.append(n);
  if(spec.kind==="integer"||spec.kind==="unsignedInteger"){n.inputMode="numeric";return ()=>{const s=n.value.trim();if(!/^-?(0|[1-9]\d*)$/.test(s)||spec.kind==="unsignedInteger"&&s.startsWith("-"))throw Error(name+": exact integer required");return s}}
  if(spec.kind==="number"){n.inputMode="decimal";return ()=>{const s=n.value.trim();if(!/^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$/.test(s))throw Error(name+": finite JSON number required");return s}}
  if(spec.kind==="string")return ()=>JSON.stringify(n.value);
  n.placeholder="Exact JSON value";return ()=>{const raw=n.value.trim();JSON.parse(raw);return raw};
}
async function rawFetch(path,opts){const response=await fetch(path,{cache:"no-store",...opts});const raw=await response.text();const data=JSON.parse(raw);if(!response.ok)throw Error(data.error||"Request rejected");return {raw,data}}
async function refresh(){const {raw,data}=await rawFetch("/state");revision=data.revisionText;by("state").textContent=raw;by("revision").textContent=revision===null?"Not initialized":revision;by("initialize").hidden=revision!==null;}
async function waitJob(id){for(;;){const {raw,data}=await rawFetch("/jobs/"+encodeURIComponent(id));by("outcome").textContent=raw;by("status").textContent=data.status;if(["complete","failed"].includes(data.status)){await refresh();return}await new Promise(r=>setTimeout(r,350))}}
async function runCommand(operation,read,id,button){button.disabled=true;by("status").textContent="Submitting original command";try{
  const args=read(),rev=revision===null?"0":revision;if(!/^(0|[1-9]\d*)$/.test(rev))throw Error("Exact revision unavailable");
  const command='{"id":'+JSON.stringify(id.value)+',"operation":'+JSON.stringify(operation)+',"expectedRevision":'+rev+',"arguments":'+args+'}';
  const raw='{"command":'+command+(revision===null?',"initialState":'+initialReader():"")+'}';
  const reply=await rawFetch("/command",{method:"POST",headers:{"Content-Type":"application/json","X-Asterion-Session":session},body:raw});
  if(reply.data.jobId){await waitJob(reply.data.jobId)}else{by("outcome").textContent=reply.raw;by("status").textContent=reply.data.status||"Original response";await refresh()}
}catch(error){by("status").textContent=error.message;}finally{button.disabled=false}}
async function start(){try{
  const {data}=await rawFetch("/schema");session=data.session;contract=data.schema;initialReader=field(contract.stateShape,"Initial state",by("state-form"));
  const names=Object.keys(contract.operations);by("workspace").textContent=names.map(n=>n.replaceAll("_"," ")).join(" · ")||"State workspace";
  for(const [operation,spec] of Object.entries(contract.operations)){const card=el("article"),title=el("h3",operation.replaceAll("_"," "));card.append(title);const read=field(spec,"Arguments",card);const label=el("label","Command identity (retain for exact replay)"),id=el("input");id.value=crypto.randomUUID();label.append(id);card.append(label);const renew=el("button","New command identity");renew.addEventListener("click",()=>id.value=crypto.randomUUID());card.append(renew);const button=el("button",operation.replaceAll("_"," "));button.addEventListener("click",()=>runCommand(operation,read,id,button));card.append(button);by("operations").append(card)}
  by("refresh").addEventListener("click",()=>refresh().catch(e=>by("status").textContent=e.message));await refresh();
}catch(error){by("status").textContent=error.message}}
start();
