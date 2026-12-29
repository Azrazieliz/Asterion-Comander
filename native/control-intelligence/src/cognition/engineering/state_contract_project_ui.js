// Reusable exact-data rendering runtime for the separately generated
// application-specific route modules. No UI action generates a source
// operation or state transition not present in the frozen original graph.
"use strict";
const el=(tag,text)=>{const n=document.createElement(tag);if(text!==undefined)n.textContent=text;return n};
const by=id=>document.getElementById(id);
class ExactNumber{constructor(raw){this.raw=raw}toString(){return this.raw}valueOf(){return Number(this.raw)}}
function exactParse(text){
 let i=0;const blank=()=>{while(/\s/.test(text[i]||"")&&i<text.length)i++};
 function value(){blank();const c=text[i];
  if(c==='"'){const start=i++;while(i<text.length){if(text[i]==='\\'){i+=2;continue}if(text[i++]==='"')return JSON.parse(text.slice(start,i))}throw Error("Invalid original JSON string")}
  if(c==='{'){i++;const result=Object.create(null);blank();if(text[i]==='}'){i++;return result}for(;;){const k=value();if(typeof k!=="string"||Object.hasOwn(result,k))throw Error("Invalid original JSON field");blank();if(text[i++]!==':')throw Error("Invalid original JSON object");result[k]=value();blank();if(text[i]==='}'){i++;return result}if(text[i++]!==',')throw Error("Invalid original JSON object")}}
  if(c==='['){i++;const result=[];blank();if(text[i]===']'){i++;return result}for(;;){result.push(value());blank();if(text[i]===']'){i++;return result}if(text[i++]!==',')throw Error("Invalid original JSON list")}}
  for(const [word,result]of [["true",true],["false",false],["null",null]])if(text.startsWith(word,i)){i+=word.length;return result}
  const hit=/^-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?/.exec(text.slice(i));if(!hit)throw Error("Invalid original JSON value");i+=hit[0].length;return new ExactNumber(hit[0]);
 }
 const out=value();blank();if(i!==text.length)throw Error("Unexpected original JSON suffix");return out;
}
function exactString(value){
 if(value instanceof ExactNumber)return value.raw;
 if(value===null||typeof value==="string"||typeof value==="boolean"||typeof value==="number")return JSON.stringify(value);
 if(Array.isArray(value))return "["+value.map(exactString).join(",")+"]";
 if(value&&typeof value==="object")return "{"+Object.keys(value).map(k=>JSON.stringify(k)+":"+exactString(value[k])).join(",")+"}";
 throw Error("Missing original value");
}
function get(value,path){if(path==="")return value;if(!path?.startsWith("/"))return undefined;let at=value;for(const part of path.slice(1).split("/")){const key=part.replace(/~1/g,"/").replace(/~0/g,"~");if(at===null||at===undefined||typeof at!=="object"||!Object.hasOwn(at,key))return undefined;at=at[key]}return at}
function label(name){return String(name).replaceAll("_"," ").replace(/([a-z])([A-Z])/g,"$1 $2")}
function display(value){if(value===undefined)return "Not present";if(value instanceof ExactNumber)return value.raw;if(typeof value==="string")return value;if(value!==null&&typeof value==="object")return exactString(value);return String(value)}
function isObject(x){return x!==null&&typeof x==="object"&&!Array.isArray(x)&&!(x instanceof ExactNumber)}
let schema,plan,session,snapshot=null,revision=null,statePin=null,initialEditor,currentRoute,renderVersion=0;
const routes=new Map(),routeModules=new Map(),selections=new Map(),drafts=new Map(),outcomes=new Map();
let selectedPrefill=null;
function button(text,run,primary=false){const n=el("button",text);n.type="button";if(primary)n.className="primary";n.addEventListener("click",()=>Promise.resolve().then(run).catch(error=>by("status").textContent=error.message));return n}
function card(title,text){const n=el("article");n.className="card";n.append(el("h3",title));if(text!==undefined)n.append(el("p",text));return n}
function section(title){const n=el("section");n.append(el("h3",title));return n}
function rawValue(v){const n=el("pre",display(v));return n}
function valueBox(spec,value){if(value===undefined)return el("p","Not present in the current committed state.");
 if(spec?.kind==="record"&&isObject(value)){const list=el("dl");for(const [name,shape]of Object.entries(spec.fields||{})){const x=value[name];if(x!==undefined&&x!==null&&typeof x==="object"&&!(x instanceof ExactNumber)){continue}list.append(el("dt",label(name)),el("dd",display(x)))}return list}
 if(spec?.kind==="array"&&Array.isArray(value)){const n=el("p",String(value.length)+" items");n.className="metric";return n}
 if(["integer","unsignedInteger","number"].includes(spec?.kind)){const n=el("p",display(value));n.className="metric";return n}
 return rawValue(value);
}
function binding(b){if(!b)return undefined;if(b.scope==="state")return get(snapshot?.data,b.path);if(b.scope==="envelope")return get(snapshot,b.path);if(b.scope==="selected-record"){const s=selections.get(b.collectionRoute);if(!s||s.revision!==revision||s.statePin!==statePin)return undefined;return get(s.value,b.path)}}
function formField(spec,name,initial){
 const box=el("div"),title=el("label",label(name));box.append(title);
 if(spec.kind==="record"){
  const group=el("fieldset"),legend=el("legend",label(name));box.replaceChildren(group);group.append(legend);
  const optional=new Set(spec.optionalFields||[]),readers=[];
  for(const [k,t]of Object.entries(spec.fields||{})){const child=formField(t,k,isObject(initial)?initial[k]:undefined);let include=null;if(optional.has(k)){const flag=el("label","Include "+label(k));include=el("input");include.type="checkbox";include.checked=isObject(initial)&&Object.hasOwn(initial,k);flag.prepend(include);group.append(flag);child.node.hidden=!include.checked;include.onchange=()=>child.node.hidden=!include.checked;}group.append(child.node);readers.push([k,child,include]);}
  return {node:box,value:()=>{const result=Object.create(null);for(const[k,child,include]of readers)if(!include||include.checked)result[k]=child.value();return result}};
 }
 if(spec.kind==="array"&&spec.length!==undefined&&Number(spec.length)>128){const n=el("textarea");n.setAttribute("aria-label",label(name));if(initial!==undefined)n.value=exactString(initial);box.append(n,el("small","Enter the complete original fixed-length JSON array."));return{node:box,value:()=>{const value=exactParse(n.value);if(!Array.isArray(value)||BigInt(value.length)!==BigInt(spec.length))throw Error("Original fixed array length mismatch");return value}}}
 if(spec.kind==="array"){
  const group=el("fieldset"),legend=el("legend",label(name)),area=el("div");box.replaceChildren(group);group.append(legend,area);const rows=[];const fixed=spec.length!==undefined;
  const add=(start)=>{const child=formField(spec.items,name+" item",start),line=el("div"),entry={child,line};rows.push(entry);line.append(child.node);if(!fixed)line.append(button("Remove item",()=>{const index=rows.indexOf(entry);if(index>=0)rows.splice(index,1);line.remove()}));area.append(line)};
  const original=Array.isArray(initial)?initial:[];if(fixed){const n=Number(spec.length);for(let i=0;i<n;i++)add(original[i])}else{for(const x of original)add(x);group.append(button("Add item",()=>add(undefined)));}
  return {node:box,value:()=>rows.map(r=>r.child.value())};
 }
 if(spec.kind==="union"){const select=el("select"),area=el("div");title.append(select);box.append(area);let child;for(const [i,t]of spec.options.entries()){const o=el("option",label(t.kind)+" · "+(i+1));o.value=String(i);select.append(o)}const change=()=>{child=formField(spec.options[Number(select.value)],name,undefined);area.replaceChildren(child.node)};select.onchange=change;change();return {node:box,value:()=>child.value()}}
 if(spec.kind==="boolean"){const n=el("input");n.type="checkbox";n.checked=initial===true;title.prepend(n);return{node:box,value:()=>n.checked}}
 if(spec.kind==="null"){title.append(el("small"," null"));return{node:box,value:()=>null}}
 const n=el(spec.kind==="any"?"textarea":"input");n.setAttribute("aria-label",label(name));box.append(n);
 if(spec.kind==="integer"||spec.kind==="unsignedInteger"){n.inputMode="numeric";if(initial!==undefined)n.value=display(initial);return{node:box,value:()=>{const s=n.value.trim();if(!/^-?(0|[1-9]\d*)$/.test(s)||spec.kind==="unsignedInteger"&&s.startsWith("-"))throw Error(label(name)+": exact integer required");return new ExactNumber(s)}}}
 if(spec.kind==="number"){n.inputMode="decimal";if(initial!==undefined)n.value=display(initial);return{node:box,value:()=>{const s=n.value.trim();if(!/^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$/.test(s))throw Error(label(name)+": exact number required");return new ExactNumber(s)}}}
 if(spec.kind==="string"){n.value=typeof initial==="string"?initial:"";return{node:box,value:()=>n.value}}
 n.placeholder="Exact JSON value";if(initial!==undefined)n.value=exactString(initial);return{node:box,value:()=>exactParse(n.value)}
}
async function rawFetch(path,opts){const response=await fetch(path,{cache:"no-store",...opts});const raw=await response.text();const data=exactParse(raw);if(!response.ok)throw Error(data.error||"Request rejected");return {raw,data}}
async function refresh(renderAfter=true){
 const {data}=await rawFetch("/state"),next=data.revisionText;if(next!==revision||statePin!==data.statePin){selections.clear();if(!selectedPrefill?.replay)selectedPrefill=null;}statePin=data.statePin;
 snapshot=data.state;revision=next;by("revision").textContent=revision===null?"Not initialized":revision;by("initialize").hidden=revision!==null;if(renderAfter)await render();
}
function navigate(id){if(!routes.has(id))return;currentRoute=id;history.replaceState(null,"","#"+encodeURIComponent(id));return render(true)}
function linkRoute(id,text){const view=routes.get(id);if(!view)return el("span","Unresolved route");return button(text||view.title,()=>navigate(id))}
function links(ids,container){if(!ids?.length)return;const area=el("div");area.className="toolbar";for(const id of ids)area.append(linkRoute(id));container.append(area)}
function commandLinks(view,container){const ids=(view.relatedCommands||[]).map(r=>r.route);links([...new Set(ids)],container)}
function viewSummary(id){const view=routes.get(id);if(!view)return el("p","Original view unavailable");const item=card(view.title);item.append(valueBox(view.typedShape,binding(view.dataBinding)),linkRoute(id,"Open "+view.title));return item}
function overview(view,ctx){const content=ctx.content;if(view.primaryTaskWorkflowRoutes?.length){const tasks=section("Workflows");const grid=el("div");grid.className="grid";for(const id of view.primaryTaskWorkflowRoutes){const scene=card(routes.get(id)?.title||id);scene.append(el("p","Review the original dependent tasks and current committed receipts."),linkRoute(id,"Open workflow"));grid.append(scene);}tasks.append(grid);content.append(tasks);}const hero=section(view.title);hero.append(el("p","Explore the actual shared state and connected original operations. Select an operation to review its typed arguments and affected state."));links(view.children,hero);content.append(hero);const grid=el("div");grid.className="grid";for(const id of view.stateViews||[])grid.append(viewSummary(id));content.append(grid);
 if(view.actualWorkflowDependencyEdges?.length){const flow=section("Original source workflow");for(const edge of view.actualWorkflowDependencyEdges){const card=el("div");card.className="flow";card.append(linkRoute(edge.from),el("span","State: "+edge.actualSharedStateRoles.map(label).join(", ")),linkRoute(edge.to));flow.append(card)}flow.append(el("p","Connections reflect actual shared state dependencies. They do not automatically execute operations."));content.append(flow);}}
function workflowGroup(view,ctx){const content=ctx.content;const grid=el("div");grid.className="grid";for(const child of view.children||[]){const node=routes.get(child);if(node?.kind!=="command")grid.append(viewSummary(child))}content.append(grid);const ops=section("Operations in this workflow");links(view.commandRoutes,ops);content.append(ops)}
function recordDetail(view,ctx){const data=binding(view.dataBinding);if(data===undefined){ctx.content.append(el("p","Select the original record in its current committed collection before opening details."),linkRoute(view.parent,"Back to collection"));return}
 const properties=section("Current "+view.title);properties.append(valueBox(view.typedShape,data));links(view.children.filter(id=>routes.get(id)?.kind!=="command"),properties);ctx.content.append(properties);commandLinks(view,ctx.content);
 const parent=routes.get(view.parent);if(parent?.rowDetailRoute===view.id&&parent.prefillAffordances?.length){const actions=section("Selected record operations");actions.append(el("p","Review exact named source argument values before submitting any operation."));for(const aff of parent.prefillAffordances)actions.append(button("Review "+label(aff.originalCommand),()=>prefill(parent,aff)));ctx.content.append(actions)}}
function taskFlow(view,ctx){
 const content=ctx.content,receipts=Array.isArray(snapshot?.receipts)?snapshot.receipts:[],latest=receipts.at(-1),intro=section(view.title);intro.append(el("p","Follow source-dependent actions. Every operation requires explicit review and submission; existing receipts do not prove the full objective is complete."));content.append(intro);
 for(const [index,stage] of (view.actualOriginalOperationDependencyStages||[]).entries()){
  const panel=section("Step group "+(index+1));const grid=el("div");grid.className="grid";
  for(const group of stage.actualIndependentAlternativeGroups||[]){const tile=card(group.title);if(group.actualMutuallyDependentAlternativeStage)tile.append(el("p","Related operations may revisit one another. No mandatory order inferred."));
   for(const op of group.actualOperationSourceRoles||[]){const route=routes.get(op.route);if(!route)continue;const count=receipts.filter(r=>r.operation===op.originalCommand).length;const action=section(route.title);action.append(el("p",count?count+" committed receipt"+(count===1?"":"s"):"No committed receipt yet"),linkRoute(op.route,"Review "+route.title));
    if(latest&&display(latest.revision)===revision){for(const edge of view.actualOriginalSuggestedTransitions||[]){const from=routes.get(edge.from);if(edge.to!==op.route||!from||from.actualOriginalCommand!==latest.operation||!edge.actualResultToArgumentReviewBindings?.length)continue;
     const values=Object.create(null);let valid=true;for(const binding of edge.actualResultToArgumentReviewBindings){const value=get(latest.result,binding.sourceFieldPath);if(value===undefined){valid=false;break;}putPath(values,binding.targetArgumentPath,value);}
     if(valid){const pin=statePin,rev=revision;action.append(button("Review with latest "+from.title+" result",()=>{if(pin!==statePin||rev!==revision)throw Error("The original result revision changed. Select again.");selectedPrefill={route:op.route,values,revision,statePin,source:"committed "+from.title+" result",replay:false};drafts.delete(op.route);return navigate(op.route);}));}
    }}
    tile.append(action);
   }
   grid.append(tile);
  }
  panel.append(grid);content.append(panel);
 }
 content.append(linkRoute(view.parent,"Inspect related state"));
}
function roleWorkspace(view,ctx){const note=section(view.title);note.append(el("p","Original actor role inferred from the source requirement. This workspace is a navigation choice and does not change access permissions."));links(view.commandRoutes,note);ctx.content.append(note);const grid=el("div");grid.className="grid";for(const id of view.stateViews||[])grid.append(viewSummary(id));ctx.content.append(grid)}
function valueInspection(view,ctx){const s=section("Current "+view.title);s.append(valueBox(view.typedShape,binding(view.dataBinding)));commandLinks(view,s);ctx.content.append(s)}
function selectRecord(view,data,index){selections.set(view.id,{revision,statePin,index,value:data[index]});return navigate(view.rowDetailRoute)}
function putPath(root,path,value){const parts=path.slice(1).split("/").map(k=>k.replace(/~1/g,"/").replace(/~0/g,"~"));let at=root;for(const key of parts.slice(0,-1)){if(!Object.hasOwn(at,key))at[key]=Object.create(null);at=at[key];}at[parts[parts.length-1]]=value;}
function prefill(view,aff){const selection=selections.get(view.id);if(!selection||selection.revision!==revision||selection.statePin!==statePin)throw Error("Select the original record again at the current revision");const values=Object.create(null);for(const p of aff.actualSelectedRowArgumentProjections){const value=get(selection.value,p.sourceFieldPath);if(value===undefined)throw Error("Original selected record field is absent");putPath(values,p.targetArgumentPath,value);}selectedPrefill={route:aff.commandRoute,values,revision,statePin,source:view.title,replay:false};drafts.delete(aff.commandRoute);return navigate(aff.commandRoute)}
function collection(view,ctx,table){const data=binding(view.dataBinding);if(!Array.isArray(data)){ctx.content.append(el("p","The original collection is not present at this committed revision."));return}
 const panel=section(view.title),bar=el("div");bar.className="toolbar";const search=el("input");search.placeholder="Filter shown records";search.setAttribute("aria-label","Filter "+view.title);const pageText=el("small"),previous=button("Previous",()=>{if(page>0)page--;renderRows()}),next=button("Next",()=>{page++;renderRows()});const size=el("select");size.setAttribute("aria-label","Rows per page");for(const n of [25,50,100]){const opt=el("option",String(n));opt.value=String(n);size.append(opt)}bar.append(search,size,previous,next,pageText);panel.append(bar);const area=el("div");panel.append(area);let page=0;
 const columns=view.recordColumns||[];
 function renderRows(){const query=search.value.toLocaleLowerCase();const found=data.map((value,index)=>({value,index})).filter(row=>display(row.value).toLocaleLowerCase().includes(query));const count=Number(size.value);const pages=Math.max(1,Math.ceil(found.length/count));page=Math.min(page,pages-1);previous.disabled=page===0;next.disabled=page+1>=pages;pageText.textContent=found.length+" records · "+(page+1)+"/"+pages;const parts=found.slice(page*count,(page+1)*count);area.replaceChildren();
 if(!parts.length){area.append(el("p","No matching original records."));return;}
 if(table){const wrap=el("div");wrap.className="table-scroll";const grid=el("table"),head=el("thead"),tr=el("tr");for(const col of columns){const th=el("th",col.title);th.scope="col";tr.append(th)}const action=el("th","Details");action.scope="col";tr.append(action);head.append(tr);const body=el("tbody");
 for(const row of parts){const line=el("tr");for(const col of columns)line.append(el("td",display(get(row.value,col.path))));const cell=el("td");cell.append(button("Inspect record",()=>selectRecord(view,data,row.index)));line.append(cell);body.append(line)}grid.append(head,body);wrap.append(grid);area.append(wrap)}
 else{const list=el("ol");for(const row of parts){const item=el("li");item.append(el("span",display(row.value)),button("Inspect item",()=>selectRecord(view,data,row.index)));list.append(item)}area.append(list)}}
 search.oninput=()=>{page=0;renderRows()};size.onchange=()=>{page=0;renderRows()};renderRows();if(view.identityProofs?.length)panel.append(el("small","Original source invariant entails unique record key within an admitted state. Selection is still tied to the current revision."));ctx.content.append(panel);commandLinks(view,ctx.content)}
function command(view,ctx){const content=ctx.content;const scene=el("div");if(view.layout==="cross-resource-transaction-review")scene.className="transaction";const stateSide=section("Original state context");for(const source of view.stateContextBindings||[]){const data=get(snapshot?.data,source.sourceProjection);const detail=card(label(source.sourceStateSlot)+" · "+(source.read&&source.write?"read / write":source.write?"write":"read"));detail.append(valueBox(routes.get(source.viewRoute)?.typedShape,data));if(source.viewRoute)detail.append(linkRoute(source.viewRoute,"Inspect state"));stateSide.append(detail)}
 const operation=section(view.title);const pre=selectedPrefill?.route===view.id?selectedPrefill:null;if(pre){const note=el("p",pre.replay?"Review the exact original committed command for idempotent replay.":"Original values from "+pre.source+" were explicitly offered for review. Edit before submitting.");note.className="muted";operation.append(note)}
 let draft=drafts.get(view.id);if(draft?.revision!==revision&&!draft?.replay)draft=null;const editor=formField(view.argumentShape,"Original typed arguments",pre?.values||draft?.values);operation.append(editor.node);
 const id=el("input");id.value=pre?.commandId||draft?.id||crypto.randomUUID();const idLabel=el("label","Exact command identity");idLabel.append(id);operation.append(idLabel);const newId=button("New command identity",()=>{const fresh=crypto.randomUUID();if(pre?.replay){selectedPrefill=null;drafts.set(view.id,{values:editor.value(),id:fresh,revision,replay:false});return render()}id.value=fresh});operation.append(newId);
 if(pre&&!pre.replay)operation.append(button("Clear selected record prefill",()=>{selectedPrefill=null;drafts.delete(view.id);return render()}));
 const expected=pre?.replay?pre.expectedRevision:revision===null?"0":revision;operation.append(el("p","Expected revision: "+expected));const submit=button(pre?.replay?"Submit exact replay":view.title,()=>submitCommand(view,editor,id,submit,expected,pre),true);operation.append(submit);
 const actors=view.originalRoleEvidence?.originalActorRoleHypotheses||[];if(actors.length){const notes=el("details"),summary=el("summary","Original actor and requirement evidence");notes.append(summary);for(const a of actors)notes.append(el("p",display(a.originalActorText)+" — original source role hypothesis, not a permission"));operation.append(notes)}
 const result=outcomes.get(view.id);if(result){const outcome=section("Actual source outcome");outcome.append(rawValue(result));operation.append(outcome)}
 scene.append(operation,stateSide);content.append(scene);const next=section("Related original workflow");links(view.nextOperationRoutes,next);if(view.nextOperationRoutes?.length)next.append(el("small","Shared-state dependency links; no automatic execution."));content.append(next)
}
async function waitJob(id,view){for(;;){const {raw,data}=await rawFetch("/jobs/"+encodeURIComponent(id));by("outcome-panel").hidden=false;by("outcome").textContent=raw;by("status").textContent=data.status;if(["complete","failed"].includes(data.status)){outcomes.set(view.id,data);await refresh();return}await new Promise(r=>setTimeout(r,350))}}
async function submitCommand(view,editor,id,button,expected,prefill){button.disabled=true;by("status").textContent="Submitting "+view.title;try{
 const values=editor.value();if(prefill&&!prefill.replay&&(prefill.revision!==revision||prefill.statePin!==statePin))throw Error("The state revision changed. Select the original record again.");if(!prefill?.replay&&expected!==(revision===null?"0":revision))throw Error("The original state revision changed. Review the current state.");
 if(!/^(0|[1-9]\d*)$/.test(expected)||!id.value)throw Error("Exact original command identity and revision required");
 const body={command:{id:id.value,operation:view.actualOriginalCommand,expectedRevision:new ExactNumber(expected),arguments:values}};if(revision===null)body.initialState=initialEditor.value();if(prefill&&!prefill.replay&&prefill.statePin)body.selectedStatePin=prefill.statePin;
 drafts.set(view.id,{values,id:id.value,revision,replay:!!prefill?.replay});
 const response=await rawFetch("/command",{method:"POST",headers:{"Content-Type":"application/json","X-Asterion-Session":session},body:exactString(body)});by("outcome-panel").hidden=false;by("outcome").textContent=response.raw;
 if(response.data.jobId)await waitJob(response.data.jobId,view);else{by("status").textContent=response.data.status||"Original source outcome";outcomes.set(view.id,response.data.result);await refresh()}
}catch(error){by("status").textContent=error.message}finally{button.disabled=false}}
function historyView(view,ctx){const values=binding(view.dataBinding);const panel=section("Original committed command receipts");if(!Array.isArray(values)||!values.length){panel.append(el("p","No committed commands."));ctx.content.append(panel);return}
 for(const receipt of values.slice().reverse()){const row=card("Revision "+display(receipt.revision)+" · "+label(receipt.operation));row.append(el("small",receipt.id));const details=el("details");details.append(el("summary","Exact original arguments and result"),rawValue(receipt));row.append(details);
  const route=Array.from(routes.values()).find(r=>r.actualOriginalCommand===receipt.operation);if(route)row.append(button("Review exact replay",()=>{selectedPrefill={route:route.id,values:receipt.arguments,commandId:receipt.id,expectedRevision:display(receipt.expectedRevision),revision,replay:true,source:"actual committed receipt"};drafts.delete(route.id);return navigate(route.id)}));panel.append(row)}ctx.content.append(panel)}
const renderers={overview,workflowGroup,taskFlow,roleWorkspace,recordDetail,recordCollection:(v,c)=>collection(v,c,true),valueCollection:(v,c)=>collection(v,c,false),valueInspection,command,history:historyView};
function renderNavigation(){const nav=by("navigation");nav.replaceChildren();function node(id,depth){const view=routes.get(id);if(!view)return;let n=linkRoute(id);if(id===currentRoute)n.setAttribute("aria-current","page");const box=el("div");if(depth)box.className="indent";box.append(n);nav.append(box);
  // Nested navigation expands only along the current path, preserving
  // a compact relevant workspace rather than a global command catalogue.
  if(id===currentRoute||ancestors(currentRoute).includes(id)||depth===0){for(const k of view.children||[]){const child=routes.get(k);if(child?.dataBinding?.scope==="selected-record"&&!selections.has(child.dataBinding.collectionRoute))continue;node(k,depth+1)}}}
 node(plan.initialRoute,0);}
function ancestors(id){const path=[];let current=routes.get(id)?.parent;while(current&&routes.has(current)&&!path.includes(current)){path.push(current);current=routes.get(current).parent}return path;}
function breadcrumbs(){const parent=by("breadcrumbs");parent.replaceChildren();for(const id of ancestors(currentRoute).reverse()){parent.append(linkRoute(id),el("span","›"))}parent.append(el("span",routes.get(currentRoute)?.title||"Original route"))}
async function render(focus=false){const version=++renderVersion;renderNavigation();breadcrumbs();const content=by("content");content.replaceChildren();const view=routes.get(currentRoute);if(!view){content.append(el("p","Original route unavailable"));return}
 const manifest=routeModules.get(currentRoute);if(!manifest)throw Error("Exact original source component unavailable");const module=await import("/"+manifest.path);if(version!==renderVersion)return;
 if(module.view.id!==view.id||module.view.kind!==view.kind)throw Error("Original source route identity changed");content.append(el("h2",view.title));module.mount({renderers,content});if(focus)content.focus();}
async function start(){try{
 const response=await fetch("/schema",{cache:"no-store"});const data=await response.json();if(!response.ok||!data.interaction)throw Error("Original generated interaction plan unavailable");session=data.session;schema=data.schema;plan=data.interaction.body;
 if(data.interaction.digest!==schema.interactionPlanDigest)throw Error("Original interaction plan identity changed");
 document.documentElement.dataset.theme=plan.actualOriginalVisualStyleSignals.theme;document.documentElement.dataset.density=plan.actualOriginalVisualStyleSignals.density;
 by("workspace").textContent=plan.actualOriginalApplicationTitle;document.title=plan.actualOriginalApplicationTitle;
 for(const view of plan.actualSpecificNestedRoutes){if(routes.has(view.id))throw Error("Duplicate original route");routes.set(view.id,view)}
 for(const row of plan.actualSourceGeneratedComponentManifest){if(routeModules.has(row.routeId))throw Error("Duplicate generated component");routeModules.set(row.routeId,row)}
 initialEditor=formField(schema.stateShape,"Original initial state");by("state-form").append(initialEditor.node);
 by("refresh").addEventListener("click",()=>refresh().catch(error=>by("status").textContent=error.message));
 const requested=decodeURIComponent(location.hash.slice(1));currentRoute=routes.has(requested)?requested:plan.initialRoute;await refresh();
 }catch(error){by("status").textContent=error.message}}
start();
