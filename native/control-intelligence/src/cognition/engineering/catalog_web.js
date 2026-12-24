const PLAN=__PLAN__;
const $=s=>document.querySelector(s), form=$("#record-form"), dialog=$("#record-dialog");
document.documentElement.dataset.layout=PLAN.layout;document.documentElement.style.setProperty("--accent",PLAN.accent);
$("#title").textContent=PLAN.title;$("#eyebrow").textContent=PLAN.entity+" collection";$("#description").textContent="Search "+PLAN.search.join(", ")+" across your saved records.";$("#new-record").textContent="Add "+PLAN.entity;
const fields=PLAN.fields, label=x=>x.replaceAll("_"," ").replace(/^./,c=>c.toUpperCase());
let active=null,rows={};const ui={};
for(const field of fields){const wrap=document.createElement("label"),name=document.createElement("span"),input=document.createElement(field.many?"textarea":"input");name.textContent=label(field.id);input.name=field.id;input.required=!field.many;input.autocomplete="off";if(field.many)input.placeholder="Separate entries with commas";wrap.append(name,input);$("#field-list").append(wrap);ui[field.id]=input;}
async function request(path, options){const r=await fetch(path,options);const value=await r.json();if(!r.ok)throw Error(value.error||"Request failed");return value;}
function text(tag,value,className){const el=document.createElement(tag);el.textContent=value; if(className)el.className=className;return el;}
function describe(id,row){active=id;$("#dialog-error").textContent="";$("#dialog-title").textContent=id?"Edit "+PLAN.entity:"New "+PLAN.entity;$("#identity").value=id||"";$("#identity").readOnly=!!id;$("#remove-record").hidden=!id;for(const f of fields)ui[f.id].value=(row?.[f.id]||[]).join(f.many?", ":"");dialog.showModal();$("#identity").focus();}
function render(){
 const list=$("#records");list.replaceChildren();const entries=Object.entries(rows);$("#count").textContent=entries.length+" "+(entries.length===1?"record":"records");
 if(!entries.length){list.append(text("p","No matching records. Try another search or add a new record.","empty"));return;}
 for(const [id,row]of entries){
  const card=document.createElement("article");card.className="record";const body=document.createElement("div");body.className="record-body";
  if(PLAN.layout==="gallery"){const tile=text("div",(row[PLAN.primary]||[id])[0]?.slice(0,1).toUpperCase()||"•","tile");tile.setAttribute("aria-hidden","true");card.append(tile);}
  const heading=text("h2",(row[PLAN.primary]||[id]).join(" ")||id);body.append(heading,text("p",id,"identity"));
  for(const field of fields.filter(f=>f.id!==PLAN.primary)){const line=document.createElement("div");line.className="field";line.append(text("span",label(field.id),"field-label"),text("span",(row[field.id]||[]).join(", ")));body.append(line);}
  card.append(body);const btn=text("button","Details","detail");btn.setAttribute("aria-label","Details for "+id);btn.addEventListener("click",()=>describe(id,row));card.append(btn);list.append(card);
 }
}
let generation=0;async function refresh(){const current=++generation;try{const result=await request("/api/records?q="+encodeURIComponent($("#search").value));if(current!==generation)return;rows=result;render();$("#status").textContent="Saved collection is current.";}catch(e){if(current===generation)$("#status").textContent=e.message;}}
$("#search").addEventListener("input",refresh);$("#new-record").addEventListener("click",()=>describe(null,null));$("#cancel-record").addEventListener("click",()=>dialog.close());
form.addEventListener("submit",async e=>{e.preventDefault();const record={};for(const f of fields){const value=ui[f.id].value;record[f.id]=f.many?value.split(",").map(s=>s.trim()).filter(Boolean):[value];}try{await request("/api/records",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({id:$("#identity").value,fields:record})});dialog.close();await refresh();}catch(e){$("#dialog-error").textContent=e.message;}});
$("#remove-record").addEventListener("click",async()=>{if(!active)return;try{await request("/api/records?id="+encodeURIComponent(active),{method:"DELETE"});dialog.close();await refresh();}catch(e){$("#dialog-error").textContent=e.message;}});
refresh();
