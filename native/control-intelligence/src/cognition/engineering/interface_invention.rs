//! A source-bound interface composition planner for typed constructive
//! mechanisms. Layout primitives and interaction bindings are reusable
//! infrastructure; native choices follow actual information structure.
use super::{digest,resident_bytes};use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
fn escape(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;")}
fn title(s:&str)->String{let mut chars=s.chars();chars.next().map(|c|c.to_uppercase().collect::<String>()+chars.as_str()).unwrap_or("Workspace".into())}
fn luminance(rgb: [f64;3])->f64{let mut p=[0.;3];for(i,v)in rgb.iter().enumerate(){p[i]=if *v<=0.04045{*v/12.92}else{((*v+0.055)/1.055).powf(2.4)};}0.2126*p[0]+0.7152*p[1]+0.0722*p[2]}
fn hsl(hue:f64,s:f64,l:f64)->[f64;3]{let chroma=(1.-(2.*l-1.).abs())*s;let h=hue/60.;let x=chroma*(1.-(h%2.-1.).abs());let m=l-chroma/2.;let rgb=if h<1.{[chroma,x,0.]}else if h<2.{[x,chroma,0.]}else if h<3.{[0.,chroma,x]}else if h<4.{[0.,x,chroma]}else if h<5.{[x,0.,chroma]}else{[chroma,0.,x]};[rgb[0]+m,rgb[1]+m,rgb[2]+m]}
fn palette(fingerprint:&str,original:&str)->(u64,u64,u64,f64,&'static str){let source=original.to_lowercase();let seed=u64::from_str_radix(&fingerprint[..6],16).unwrap_or(0);
 let tone=if source.contains("calm")||source.contains("minimal"){"calm"}else if source.contains("creative")||source.contains("playful"){"expressive"}else{"focused"};
 let hue=match tone{"calm"=>140+seed%100,"expressive"=>seed%360,_=>170+seed%120};
 let saturation=if tone=="calm"{48}else if tone=="expressive"{72}else{63};let mut lightness=42;
 while lightness>12&&1.05/(luminance(hsl(hue as f64,saturation as f64/100.,lightness as f64/100.))+0.05)<4.8{lightness-=1;}
 let ratio=1.05/(luminance(hsl(hue as f64,saturation as f64/100.,lightness as f64/100.))+0.05);
 (hue,saturation,lightness,ratio,tone)
}
fn file(path:&str,source:String,kind:&str)->Value{let sha=asterion_store::persistence::hash(source.as_bytes());json!({"path":path,"source":source,"sha256":sha,"language":kind})}
const STYLE:&str=r#"
*{box-sizing:border-box} html{font-family:system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;background:var(--back);color:var(--ink)} body{margin:0;min-height:100vh}
button,input,select{font:inherit} button{cursor:pointer;min-height:44px;border:1px solid var(--line);border-radius:11px;padding:10px 15px;background:white;color:var(--ink);font-weight:550} button:hover{border-color:var(--accent);box-shadow:0 2px 6px #0000000a} button.primary{background:var(--accent);color:white;border-color:transparent}
button:focus-visible,input:focus-visible,select:focus-visible{outline:3px solid var(--focus);outline-offset:2px} input,select{min-height:44px;background:white;color:var(--ink);border:1px solid var(--line);border-radius:11px;padding:10px 12px;width:100%;min-width:0} label{display:block;color:var(--muted);font-size:13px;font-weight:600;margin:8px 0 5px}
.app{max-width:1360px;margin:auto;padding:28px 32px 48px}.top{display:flex;align-items:flex-start;justify-content:space-between;gap:16px;margin-bottom:26px}.eyebrow{font-size:12px;letter-spacing:.13em;text-transform:uppercase;font-weight:750;color:var(--accent);margin-bottom:7px}.top h1{font-size:clamp(29px,4vw,47px);font-weight:740;letter-spacing:-.045em;line-height:1.04;margin:0 0 9px}.top p{margin:0;color:var(--muted);max-width:60ch;line-height:1.45}
.tag{display:inline-flex;align-items:center;gap:7px;padding:8px 11px;background:var(--soft);border:1px solid var(--line);border-radius:100px;font-size:12px;font-weight:650;color:var(--ink);white-space:nowrap}.tag::before{content:"";width:7px;height:7px;border-radius:100%;background:var(--accent)}
.panel{background:var(--paper);border:1px solid var(--line);border-radius:19px;padding:20px;box-shadow:0 6px 24px #17255408;min-width:0}.panel h2{font-size:19px;margin:0 0 5px;letter-spacing:-.023em}.panel .desc{font-size:13px;color:var(--muted);line-height:1.42;margin:0 0 14px}.form-grid{display:grid;grid-template-columns:1fr auto;gap:8px;align-items:end}.form-grid.full{grid-template-columns:1fr}.button-row{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
.list{list-style:none;padding:0;margin:13px 0 0;display:grid;gap:7px}.row{display:flex;align-items:center;justify-content:space-between;gap:8px;padding:10px 12px;background:var(--soft);border:1px solid var(--line);border-radius:12px;min-width:0}.row span{overflow-wrap:anywhere;min-width:0}.row button{min-height:44px;border:0;background:transparent;padding:7px 12px;flex-shrink:0}.empty{color:var(--muted);font-size:14px;padding:18px;border:1px dashed var(--line);border-radius:11px;text-align:center;line-height:1.45}.chip{padding:5px 8px;border-radius:6px;background:var(--soft);border:1px solid var(--line);color:var(--muted);font-size:12px;overflow-wrap:anywhere}.chips{display:flex;gap:5px;flex-wrap:wrap;margin-top:8px}
.status{margin-top:14px;padding:12px 14px;min-height:44px;border-radius:10px;background:var(--soft);font-size:14px;line-height:1.45;color:var(--muted)}.status[data-state=success]{background:var(--good);color:var(--good-ink)}.status[data-state=error]{background:#fff1ef;color:#8f2922}
.workspace{display:grid;grid-template-columns:minmax(310px,.72fr) minmax(0,1.3fr);gap:18px;align-items:start}.editor-rail{display:grid;gap:16px}.sequence-surface{padding:27px 29px;min-height:520px;position:sticky;top:18px}.surface-heading{display:flex;align-items:flex-start;justify-content:space-between;gap:12px}.sequence-flow{margin-top:22px;display:grid;gap:12px}.step{display:grid;grid-template-columns:44px 1fr;gap:10px;align-items:center;min-height:64px}.step .ordinal{width:44px;height:44px;display:grid;place-items:center;background:var(--accent);color:white;border-radius:14px;font-weight:700;position:relative}.step:not(:last-child) .ordinal::after{content:"";position:absolute;top:50px;height:24px;width:2px;background:var(--line)}.step-text{padding:16px;background:var(--soft);border:1px solid var(--line);border-radius:12px;font-weight:650;overflow-wrap:anywhere}
.staged-nav{display:flex;gap:9px;overflow-x:auto;border-bottom:1px solid var(--line);padding-bottom:10px;margin-bottom:18px}.staged-nav button[aria-pressed=true]{background:var(--accent);color:white;border-color:transparent}.staged-canvas{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,.64fr);gap:18px;align-items:start}.stage-main{min-height:470px}.domain-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px;margin-top:18px}.domain-card{padding:14px;border:1px solid var(--line);border-radius:12px;background:var(--soft);min-width:0}.domain-card h3{margin:0;font-size:15px;overflow-wrap:anywhere}.domain-card .row{margin-top:12px;padding:0;background:transparent;border:0}.side-result .domain-grid{grid-template-columns:1fr}.assignment-card{padding:14px 15px;background:var(--soft);border:1px solid var(--line);border-radius:12px;display:grid;gap:5px;min-width:0}.assignment-card b{overflow-wrap:anywhere;font-size:14px}.assigned{font-size:21px;font-weight:720;color:var(--accent);overflow-wrap:anywhere}
[hidden]{display:none!important}.count-row{display:flex;flex-wrap:wrap;gap:9px;margin:15px 0}.count{background:var(--soft);padding:10px 13px;border-radius:11px;border:1px solid var(--line);font-size:13px;color:var(--muted)}.count strong{font-size:20px;color:var(--ink);margin-right:5px}.foot{margin:24px 0 0;color:var(--muted);font-size:12px;max-width:80ch;line-height:1.4}
@media(max-width:780px){.app{padding:18px 15px 32px}.top{margin-bottom:18px;flex-direction:column;gap:12px}.workspace,.staged-canvas{grid-template-columns:1fr}.sequence-surface{position:static;min-height:300px;padding:18px}.panel{padding:16px}.surface-heading{flex-direction:column}.surface-heading button{width:100%}.stage-main{min-height:0}.domain-grid{grid-template-columns:repeat(auto-fit,minmax(130px,1fr))}}
@media(max-width:370px){.form-grid{grid-template-columns:1fr}.form-grid button{width:100%}.domain-grid{grid-template-columns:1fr}}
"#;
const BINDINGS:&str=r#"
const $=id=>document.getElementById(id);
const mk=(tag,text,klass)=>{let e=document.createElement(tag);if(text!==undefined)e.textContent=text;if(klass)e.className=klass;return e};
const mode=PLAN.informationStructure;
const variableField=PLAN.variableField;
const relations=PLAN.relations;
const relationSpec=()=>relations.find(r=>r.field===($('relation-type')?.value));
function decodeValue(raw,kind){
 if(kind==='integer'||kind==='unsignedInteger'){
  if(!/^-?\d+$/.test(raw))throw Error('Enter a whole number.');
  const value=Number(raw);if(!Number.isSafeInteger(value)||(kind==='unsignedInteger'&&value<0))throw Error('Enter a number in the exact browser integer range.');return value;
 }
 if(kind==='number'){const value=Number(raw);if(!Number.isFinite(value))throw Error('Enter a finite number.');return value;}
 if(kind==='boolean'){if(raw==='true')return true;if(raw==='false')return false;throw Error('Choose true or false.');}
 if(!raw)throw Error('Enter the required value.');return raw;
}
function renderRelationFields(preserve=true){
 const fields=$('relation-fields'),rel=relationSpec();if(!fields||!rel)return;
 const prior={};if(preserve)for(const e of fields.querySelectorAll('input,select'))prior[e.id]=e.value;
 fields.replaceChildren();
 for(const spec of rel.arguments){
  const label=mk('label',spec.label);label.htmlFor=spec.field;let element;
  if(spec.kind==='member-id'||spec.valueKind==='boolean'){
   element=mk('select');const choices=spec.kind==='member-id'?ids():['true','false'];
   for(const name of choices){const option=mk('option',name);option.value=name;element.append(option);}
  }else{
   element=mk('input');element.type=['integer','unsignedInteger','number'].includes(spec.valueKind)?'number':'text';
   if(element.type==='number')element.step=spec.valueKind==='number'?'any':'1';element.autocomplete='off';
  }
  element.id=spec.field;if(prior[spec.field]!==undefined)element.value=prior[spec.field];fields.append(label,element);
 }
}
function relationText(rel,row){
 if(rel.arguments.length===2&&rel.arguments.every(a=>a.kind==='member-id'))return row.left+' '+rel.label+' '+row.right;
 return rel.label+' · '+rel.arguments.map(a=>a.label+': '+String(row[a.field])).join(' · ');
}
const STORAGE='asterion-invented-interface-'+PLAN.mechanismDigest;
function blank(){let p={[variableField]:[]};for(let rel of relations)p[rel.field]=[];return p;}
function valid(p){return p&&Array.isArray(p[variableField])&&relations.every(r=>Array.isArray(p[r.field]));}
let problem=blank();try{const p=JSON.parse(localStorage.getItem(STORAGE));if(valid(p))problem=p;}catch(e){}
function save(){try{localStorage.setItem(STORAGE,JSON.stringify(problem))}catch(e){} }
function ids(){return mode==='ordered-sequence'?problem[variableField]:problem[variableField].map(r=>r.id);}
function renderMembers(){
 const area=$('member-list');area.replaceChildren();
 const members=problem[variableField];
 if(!members.length){area.append(mk('div','Add the first '+PLAN.memberLabel+' to begin.','empty'));}
 for(let i=0;i<members.length;i++){
  const row=members[i],id=mode==='ordered-sequence'?row:row.id;
  const item=mk('div',undefined,mode==='ordered-sequence'?'row':'domain-card');
  if(mode==='ordered-sequence')item.append(mk('span',id));else{item.append(mk('h3',id));const chips=mk('div',undefined,'chips');for(let value of row.domain)chips.append(mk('span',String(value),'chip'));item.append(chips);}
  const remove=mk('button','Remove');remove.type='button';remove.setAttribute('aria-label','Remove '+id);
  remove.addEventListener('click',()=>{problem[variableField].splice(i,1);for(let r of relations)problem[r.field]=problem[r.field].filter(e=>!r.arguments.some(a=>a.kind==='member-id'&&e[a.field]===id));render();});
  if(mode==='ordered-sequence')item.append(remove);else{let actions=mk('div',undefined,'row');actions.append(remove);item.append(actions);}
  area.append(item);
 }
 $('member-count').textContent=String(ids().length);
 renderRelationFields();
}
function renderRelations(){
 const area=$('relation-list');area.replaceChildren();let count=0;if(!relations.length)return;
 for(let r of relations)for(let [i,e] of problem[r.field].entries()){
  count++;const row=mk('div',undefined,'row');row.append(mk('span',relationText(r,e)));
  const remove=mk('button','Remove');remove.setAttribute('aria-label','Remove relationship '+relationText(r,e));remove.addEventListener('click',()=>{problem[r.field].splice(i,1);render();});row.append(remove);area.append(row);
 }
 if(!count)area.append(mk('div','No relationships yet. Add the dependencies or constraints that matter.','empty'));$('relation-count').textContent=String(count);
}
function showStatus(text,state){const status=$('status');status.textContent=text;status.dataset.state=state;}
function render(){if(worker)stopWorker();renderMembers();renderRelations();save();showStatus('Ready to evaluate when your input is complete.','idle');$('solution').replaceChildren(mk('div','The result will appear here after solving your task.','empty'));}
$('add-member').addEventListener('click',()=>{
 const field=$('member-name'),name=field.value.trim();
 if(!name||ids().includes(name)){showStatus('Enter a distinct '+PLAN.memberLabel+' name.','error');return;}
 if(mode==='ordered-sequence')problem[variableField].push(name);else{
  let domain;try{domain=$('member-domain').value.split(',').map(s=>s.trim()).filter(Boolean).map(s=>decodeValue(s,PLAN.memberDomainKind));}catch(e){showStatus(e.message,'error');return;}if(!domain.length){showStatus('Enter at least one allowed value.','error');return;}
  problem[variableField].push({id:name,domain:[...new Set(domain)]});$('member-domain').value='';
 }field.value='';render();
});
if($('add-relation'))$('add-relation').addEventListener('click',()=>{
 const rel=relationSpec();if(!rel)return;const row={};
 try{for(const spec of rel.arguments){const value=$(spec.field).value.trim();
  if(spec.kind==='member-id'){if(!ids().includes(value))throw Error('Add the required member before creating a relationship.');row[spec.field]=value;}
  else row[spec.field]=decodeValue(value,spec.valueKind);
 }}catch(e){showStatus(e.message,'error');return;}
 if(problem[rel.field].some(r=>JSON.stringify(r)===JSON.stringify(row))){showStatus('That relationship is already present.','error');return;}
 problem[rel.field].push(row);render();
});
if($('relation-type'))$('relation-type').addEventListener('change',()=>renderRelationFields(false));
function showSolution(result){
 const container=$('solution');container.replaceChildren();
 if(!result.ok){container.append(mk('div',result.error?'Check input identities and relationships.':'No solution satisfies all current constraints.','empty'));showStatus(result.error?'The input contains an invalid identity or relation.':'No feasible solution found. Review the constraints or available values.','error');return;}
 if(mode==='ordered-sequence'){
  const flow=mk('div',undefined,'sequence-flow');result.order.forEach((value,i)=>{const step=mk('div',undefined,'step');step.append(mk('div',String(i+1),'ordinal'),mk('div',value,'step-text'));flow.append(step)});container.append(flow);
 }else{
  const grid=mk('div',undefined,'domain-grid');result.assignment.forEach(row=>{const card=mk('div',undefined,'assignment-card');card.append(mk('b',row.id),mk('div',String(row.value),'assigned'));grid.append(card)});container.append(grid);
 }
 showStatus('A solution satisfies the entered relationship constraints.','success');
}
let worker=null;
function stopWorker(){if(worker){worker.terminate();worker=null;}$('solve').disabled=false;$('cancel-solve').hidden=true;}
$('solve').addEventListener('click',()=>{
 if(worker)return;showStatus('Evaluating the entered constraints…','idle');$('solve').disabled=true;$('cancel-solve').hidden=false;
 try{worker=new Worker('./mechanism-worker.js',{type:'module'});
  worker.onmessage=e=>{const message=e.data;stopWorker();if(message.error){showStatus('The input could not be evaluated: '+message.error,'error');}else showSolution(message.result);};
  worker.onerror=e=>{stopWorker();showStatus('The local computation failed: '+e.message,'error');};
  worker.postMessage({problem:structuredClone(problem)});
 }catch(e){stopWorker();showStatus('The local computation could not start: '+e.message,'error');}
});
$('cancel-solve').addEventListener('click',()=>{stopWorker();showStatus('Computation cancelled. Your inputs are preserved.','idle');});
document.querySelectorAll('[data-nav]').forEach(button=>button.addEventListener('click',()=>{
 const target=button.dataset.nav;
 for(const other of document.querySelectorAll('[data-nav]'))other.setAttribute('aria-pressed',String(other===button));
 for(const section of document.querySelectorAll('[data-stage]'))section.hidden=section.dataset.stage!==target;
}));
render();
"#;
pub(super) fn plan(mechanism:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 if mechanism["schema"]=="asterion.control.lifecycle-invention/1"{return super::lifecycle_interface::plan(mechanism,memory,cancel);}
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: interface source composition".into());}
 if mechanism["schema"]!="asterion.control.mechanism-invention/1"||mechanism["state"]!="constraint-derived-mechanism-source-proposed"||mechanism["mechanismDigest"]!=digest("control.mechanism.invention",&json!({"contract":mechanism["contract"],"program":mechanism["program"]}))?{return Err("E_REVISION: exact original invented mechanism identity required".into());}
 let contract=&mechanism["contract"];let mode=contract["domainMode"].as_str().ok_or("E_UI: original information structure")?;
 let raw=contract["originalDomainLabel"].as_str().filter(|v|!v.is_empty()).unwrap_or("items");
 let label=if raw.ends_with('s')&&!raw.ends_with("ss"){&raw[..raw.len()-1]}else{raw};
 let kind=if mode=="positional"{"ordered-sequence"}else{"mapping-with-alternatives"};
 let variables=if mode=="positional"{"items"}else{"variables"};
 let title_text=if kind=="ordered-sequence"{format!("{} planning",title(raw))}else{format!("{} allocation",title(raw))};
 let action=if kind=="ordered-sequence"{"Find an order"}else{"Find an assignment"};
 let mut relations=vec![];let mut domain_kinds=std::collections::BTreeSet::new();
 for p in contract["predicates"].as_array().ok_or("E_UI: original relations")?{
  let Some(field)=p["relationField"].as_str()else{continue;};
  if p["quantifier"]=="owned-program-relation"{
   let mut args=vec![];
   for b in p["argumentBindings"].as_array().ok_or("E_UI: typed original relation bindings")?{
    let param=b["parameter"].as_str().ok_or("E_UI: named original relation parameter")?;
    let shape=&p["inputProjection"]["shape"]["fields"][param];let value_kind=shape["kind"].as_str().ok_or("E_UI: original typed relation parameter")?;
    if !matches!(value_kind,"integer"|"unsignedInteger"|"number"|"string"|"boolean"){return Ok(json!({"state":"native-interface-typed-form-unresolved","complete":true,"objectiveComplete":false,"reason":"original relation needs a non-scalar component editor","parameter":param,"shape":shape}));}
    let member=b["kind"]=="assigned-value";
    let key=if member{domain_kinds.insert(value_kind.to_owned());b["variableField"].as_str()}else{b["field"].as_str()}.ok_or("E_UI: original relation row field")?;
    let human=if member{format!("Select {label}")}else{title(&param.replace('_'," "))};
    args.push(json!({"field":key,"kind":if member{"member-id"}else{"value"},"valueKind":value_kind,"label":human,"parameter":param}));
   }
   let relation_label=if p.get("originalSemanticExpression").is_some(){"Original numeric constraint".to_owned()}else{title(&p["sourceIdentity"]["entry"]["symbol"].as_str().unwrap_or("original source relation").replace('_'," "))};
   relations.push(json!({"field":field,"label":relation_label,"arguments":args,"sourceRequirement":p["sourceRequirement"],"typedOriginalRelation":true}));
  }else{
   relations.push(json!({"field":field,"label":match p["operator"].as_str(){Some("lt")=>"before",Some("eq")=>"same as",_=>"different from"},"sourceRequirement":p["sourceRequirement"],"arguments":[{"field":"left","kind":"member-id","valueKind":"string","label":format!("First {label}")},{"field":"right","kind":"member-id","valueKind":"string","label":format!("Second {label}")}]}));
  }
 }
 if domain_kinds.len()>1{return Ok(json!({"state":"native-interface-typed-form-unresolved","complete":true,"objectiveComplete":false,"reason":"incompatible assigned value projections require distinct variable groups"}));}
 let member_domain_kind=domain_kinds.into_iter().next().unwrap_or_else(||"string".into());
 // Score actual information requirements against candidate viewport
 // allocations and workflow transitions; names/domains do not select a
 // screen template. Small-screen candidates collapse without losing actions.
 let viewport=1280f64-64.;let relation_count=relations.len()as f64;
 let editor_min=if kind=="ordered-sequence"{280.}else{530.}+relation_count*16.;
 let result_min=if kind=="ordered-sequence"{440.}else{290.};
 let continuity=if kind=="ordered-sequence"{3.4}else{1.0};
 let score=|editor_fraction:f64,result_fraction:f64,transitions:f64,persistent:bool|{
  let e=viewport*editor_fraction;let r=viewport*result_fraction;
  let fit=4.*(e/editor_min).min(1.)+4.*(r/result_min).min(1.);
  let cost=(editor_min-e).max(0.)/60.+(result_min-r).max(0.)/120.;
  fit-cost-transitions*0.55+if persistent{continuity}else{0.}
 };
 let split=score(0.36,0.62,0.,true);let staged=score(0.64,0.34,2.,false);
 let candidates=json!([
 {"layout":"persistent-split-workspace","editorAllocation":0.36,"resultAllocation":0.62,"navigationTransitions":0,"persistentPreview":true,"score":split},
 {"layout":"focused-stages-plus-result","editorAllocation":0.64,"resultAllocation":0.34,"navigationTransitions":2,"persistentPreview":false,"score":staged}
 ]);
 let layout=if split>=staged{"persistent-split-workspace"}else{"focused-stages-plus-result"};
 let fingerprint=mechanism["mechanismDigest"].as_str().unwrap();
 let(hue,saturation,lightness,contrast,tone)=palette(fingerprint,mechanism["originalObjective"].as_str().unwrap_or(""));
 let plan=json!({"schema":"asterion.control.constraint-mechanism-interface-plan/1","mechanismDigest":fingerprint,"originalObjective":mechanism["originalObjective"],"domainLabel":raw,"memberLabel":label,
 "informationStructure":kind,"variableField":variables,"memberDomainKind":member_domain_kind,"relations":relations,"title":title_text,"primaryAction":action,"layout":layout,"candidateCompositions":candidates,
 "interactionGraph":[{"id":"members","responsibility":"define original input members and their values"},{"id":"constraints","responsibility":"edit original relationship constraints","dependsOn":["members"]},{"id":"solution","responsibility":"execute generated mechanism and inspect witness","dependsOn":["members","constraints"]}],
 "resultRepresentation":if kind=="ordered-sequence"{"ordered-timeline"}else{"assignment-cards-and-allowed-value-matrix"},"visualIdentity":{"hue":hue,"saturation":saturation,"lightness":lightness,"accentWhiteContrast":contrast,"toneProposal":tone,"ownerStyleEstablished":false},"executionArchitecture":{"mode":"local asynchronous worker","basis":"generated recursive search may occupy the event loop; separate the user interface and allow cancellation","externalService":false},"deviceLayout":{"responsiveWidths":[390,1280],"minimumTouchTargetPx":44},"provenance":{"genericVisualGrammarAndBindingRuntimeManuallyImplemented":true,"layoutAndInteractionCompositionFromNativeInformationStructure":true,"applicationSpecificUserQualityEstablished":false}});
 let domain=escape(raw);let person=escape(label);let head=escape(&title_text);
 let primary=format!("<div class=\"button-row\"><button id=\"solve\" class=\"primary\">{}</button><button id=\"cancel-solve\" hidden>Cancel</button></div>",escape(action));
 let member_input=if kind=="ordered-sequence"{format!("<div class=\"form-grid\"><div><label for=\"member-name\">Name of {person}</label><input id=\"member-name\" placeholder=\"Enter a name\" autocomplete=\"off\"></div><button id=\"add-member\">Add</button></div><div id=\"member-list\" class=\"list\"></div>")}else{
 format!("<div class=\"form-grid full\"><div><label for=\"member-name\">Name of {person}</label><input id=\"member-name\" placeholder=\"Enter name\" autocomplete=\"off\"></div><div><label for=\"member-domain\">Allowed values</label><input id=\"member-domain\" placeholder=\"Value A, value B…\"></div><button id=\"add-member\" class=\"primary\">Add {person}</button></div><div id=\"member-list\" class=\"domain-grid\"></div>")};
 let members=format!("<section class=\"panel\" id=\"members\"><h2>{}</h2><p class=\"desc\">Define the original members{}.</p>{member_input}</section>",escape(&title(raw)),if kind=="ordered-sequence"{""}else{" and their available alternatives"});
 let relation_options=relations.iter().map(|r|format!("<option value=\"{}\">{}</option>",escape(r["field"].as_str().unwrap()),escape(r["label"].as_str().unwrap()))).collect::<Vec<_>>().join("");
 let rel_section=if relations.is_empty(){"<section class=\"panel\" id=\"constraints\"><h2>Constraints</h2><p>No separate relation rows are required.</p><div id=\"relation-list\"></div></section>".into()}else{
 format!("<section class=\"panel\" id=\"constraints\"><h2>Relationships</h2><p class=\"desc\">Link members using the original behavioral relationships.</p><label for=\"relation-type\">Relationship</label><select id=\"relation-type\">{relation_options}</select><div id=\"relation-fields\"></div><button id=\"add-relation\" style=\"width:100%;margin-top:12px\">Add relationship</button><div id=\"relation-list\" class=\"list\"></div></section>")};
 let result_title=if kind=="ordered-sequence"{"Proposed sequence"}else{"Assignment result"};
 let result=format!("<section id=\"result-panel\" class=\"panel {}\"><div class=\"surface-heading\"><div><h2>{result_title}</h2><p class=\"desc\">Calculated from the actual entered constraints.</p></div>{primary}</div><div class=\"count-row\"><div class=\"count\"><strong id=\"member-count\">0</strong> {domain}</div><div class=\"count\"><strong id=\"relation-count\">0</strong> relationships</div></div><div id=\"solution\"></div><div id=\"status\" class=\"status\" role=\"status\" aria-live=\"polite\"></div></section>",if kind=="ordered-sequence"{"sequence-surface"}else{"side-result"});
 let body=if layout=="persistent-split-workspace"{format!("<div class=\"workspace\"><aside class=\"editor-rail\">{members}{rel_section}</aside><main>{result}</main></div>")}else{
 format!("<nav class=\"staged-nav\" aria-label=\"Workspace sections\"><button data-nav=\"members\" aria-pressed=\"true\">Define {domain}</button><button data-nav=\"relations\" aria-pressed=\"false\">Relationships</button></nav><main class=\"staged-canvas\"><div class=\"stage-main\"><div data-stage=\"members\">{members}</div><div data-stage=\"relations\" hidden>{rel_section}</div></div>{result}</main>")};
 let html=format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{head}</title><link rel=\"stylesheet\" href=\"interface.css\"></head><body><div class=\"app\"><header class=\"top\"><div><div class=\"eyebrow\">{}{}</div><h1>{head}</h1><p>{}</p></div><span class=\"tag\">Local computational workspace</span></header>{body}<p class=\"foot\">This interface is a native-generated design candidate. The original source objective defines the constraints; no external service is contacted.</p></div><script type=\"module\" src=\"interface.js\"></script></body></html>",if kind=="ordered-sequence"{"Sequence"}else{"Assignment"}," workspace",escape(&format!("Work with {raw} and their relationships using your original objective.")));
 let css=format!(":root{{--accent:hsl({hue} {saturation}% {lightness}%);--focus:hsl({hue} 65% 58%);--ink:#172233;--muted:#526174;--back:hsl({hue} 20% 96%);--paper:#fff;--line:hsl({hue} 18% 87%);--soft:hsl({hue} 25% 97%);--good:#e7f5eb;--good-ink:#235a36}}\n{STYLE}");
 let script=format!("const PLAN={};\n{BINDINGS}",plan.to_string());
 let solver=super::mechanism_javascript::compile(&mechanism["program"])?;
 let worker="import {solve} from './mechanism.js';\nself.onmessage=e=>{try{self.postMessage({result:solve(e.data)});}catch(error){self.postMessage({error:String(error.message||error)});}};\n".to_owned();
 let files=vec![file("index.html",html,"html"),file("interface.css",css,"css"),file("interface.js",script,"javascript"),file("mechanism.js",solver,"javascript"),file("mechanism-worker.js",worker,"javascript")];
 let result=json!({"schema":"asterion.control.interface-invention/1","state":"native-interface-composition-source-proposed","complete":true,"objectiveComplete":false,"interfacePlan":plan,"generatedFiles":files,"originalMechanismDigest":fingerprint,"originalObjective":mechanism["originalObjective"],"publicationAuthorized":false,"originalSnapshotModified":false,"externalEffectsAuthorized":false,"renderingObserved":false,"userFacingQualityEstablished":false});
 let need=resident_bytes(&result)?.saturating_mul(2);if need>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}

pub(super) fn invent(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut mechanism_request=q.clone();mechanism_request["operation"]=json!("cognition.engineering.mechanism.invent");
 let mechanism=super::mechanism_invention::invent(&mechanism_request,cancel)?;
 if mechanism["state"]=="native-lifecycle-source-proposed"{return super::lifecycle_interface::plan(&mechanism,memory,cancel);}
 if mechanism["state"]!="constraint-derived-mechanism-source-proposed"{return Ok(mechanism);}
 let interface=plan(&mechanism,memory,cancel)?;
 if interface["state"]!="native-interface-composition-source-proposed"{return Ok(interface);}
 let mut files=mechanism["generatedFiles"].as_array().ok_or("E_UI: original mechanism source")?.clone();
 files.extend(interface["generatedFiles"].as_array().ok_or("E_UI: generated interface source")?.clone());
 let result=json!({"schema":"asterion.control.interface-invention/1","state":"native-interactive-source-proposed","complete":true,"objectiveComplete":false,
   "originalObjective":mechanism["originalObjective"],"originalMechanismDigest":mechanism["mechanismDigest"],"interfacePlan":interface["interfacePlan"],
   "generatedFiles":files,"mechanismContract":mechanism["contract"],"program":mechanism["program"],
   "provenance":{"reusableCompilerAndVisualGrammarManuallyImplemented":true,"nativeGeneratedMechanismAndInterfaceComposition":true,"predefinedApplicationFrameworkUsed":false,"actualRenderObserved":false,"userFacingQualityEstablished":false},
   "publicationAuthorized":false,"originalSnapshotModified":false,"externalEffectsAuthorized":false,"androidDeviceExecuted":false,"hostExecutionObserved":false,"generalEngineeringQualified":false});
 let need=resident_bytes(&result)?.saturating_mul(2);if need>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}
