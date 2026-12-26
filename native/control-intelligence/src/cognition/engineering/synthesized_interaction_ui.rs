//! Derive application actions, typed editor interfaces, state dependencies and
//! navigation from a freshly synthesized transition program and its original
//! observations. Generated controls call their actual source procedures;
//! no domain screen catalog or application source template is selected.
use super::*;
#[derive(Clone)]
struct Action{tag:Value,rows:Vec<usize>,args:Value,program_digest:String,writes:BTreeSet<String>,reads:BTreeSet<String>,specialized:usize,label:String}
fn words(v:&str)->BTreeSet<String>{super::super::repository_autodiscovery::words(v)}
pub(super) fn requested(objective:&str)->bool{let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();let q=words(&prose);q.iter().any(|w|matches!(w.as_str(),"interface"|"ui"|"screen"|"navigation"|"dashboard"|"android"|"desktop"|"browser"))||prose.contains("web app")}
fn label(s:&str)->String{let mut result=String::new();let mut prior=false;for ch in s.chars(){if !ch.is_alphanumeric(){if !result.ends_with(' '){result.push(' ');}prior=false;}else{if ch.is_uppercase()&&prior{result.push(' ');}result.push(ch);prior=ch.is_lowercase();}}let mut chars=result.trim().chars();match chars.next(){Some(first)=>first.to_uppercase().collect::<String>()+chars.as_str(),None=>"Action".into()}}
fn display(v:&Value)->String{label(&v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string()))}
fn html(v:&str)->String{v.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;")}
fn changes(a:&Value,b:&Value,path:&str,out:&mut BTreeSet<String>){
 if a==b{return;}match(a.as_object(),b.as_object()){(Some(x),Some(z))=>{for k in x.keys().chain(z.keys()).collect::<BTreeSet<_>>(){let p=format!("{path}/{}",escape(k));match(x.get(k),z.get(k)){(Some(a),Some(b))=>changes(a,b,&p,out),_=>{out.insert(p);}}}},_=>{out.insert(path.into());}}
}
fn action_input(state_name:&str,event_name:&str,tag_name:&str,tag:&Value,args:&Value)->Result<Value,String>{
 let mut fields=args["fields"].as_object().ok_or("E_TYPE: actual action argument fields")?.keys().map(|k|(k.clone(),json!({"op":"input","path":format!("/arguments/{}",escape(k))}))).collect::<BTreeMap<_,_>>();
 fields.insert(tag_name.into(),json!({"op":"const","value":tag}));
 Ok(json!({"op":"record","fields":{(state_name):{"op":"input","path":"/state"},(event_name):{"op":"record","fields":fields}}}))
}
fn action_program(p:&Value,state_name:&str,event_name:&str,tag_name:&str,tag:&Value,args:&Value)->Result<Value,String>{
 let(link,entry)=mechanism_linker::link(p,&format!("synthesized-ui-action:{event_name}:{tag_name}:{}",tag))?;
 let input=action_input(state_name,event_name,tag_name,tag,args)?;
 let p=program(json!({"op":"call","name":entry,"args":[input]}),&link);analysis::pure_closed(&p)?;Ok(p)
}
fn input_projection(v:&Value)->Option<String>{
 match v["op"].as_str()?{"input"=>Some(v["path"].as_str().unwrap_or("").into()),"get" if v.get("default").is_none()=>Some(format!("{}{}",input_projection(&v["value"])?,v["path"].as_str()?)),_=>None}
}
fn specialize_tag(v:&Value,path:&str,tag:&Value,count:&mut usize)->Value{
 if input_projection(v).as_deref()==Some(path){*count+=1;return json!({"op":"const","value":tag});}
 if v["op"]=="const"{return v.clone();}
 let rewritten=match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),specialize_tag(x,path,tag,count))).collect()),Value::Array(a)=>Value::Array(a.iter().map(|x|specialize_tag(x,path,tag,count)).collect()),_=>v.clone()};
 if rewritten["op"]=="compare"&&matches!(rewritten["operator"].as_str(),Some("eq"|"ne")){
  if let Some(args)=rewritten["args"].as_array().filter(|a|a.len()==2&&a.iter().all(|x|x["op"]=="const")){let eq=args[0]["value"]==args[1]["value"];*count+=1;return json!({"op":"const","value":if rewritten["operator"]=="eq"{eq}else{!eq}});}
 }
 if rewritten["op"]=="if"&&rewritten["condition"]["op"]=="const"{if let Some(b)=rewritten["condition"]["value"].as_bool(){*count+=1;return rewritten[if b{"then"}else{"else"}].clone();}}
 rewritten
}
fn action_reads(p:&Value,state_name:&str,event_name:&str,tag_name:&str,tag:&Value)->Result<(BTreeSet<String>,usize),String>{
 let mut count=0;let tag_path=format!("/{}/{}",escape(event_name),escape(tag_name));let specialized=specialize_tag(p,&tag_path,tag,&mut count);
 analysis::pure_closed(&specialized)?;let (nodes,_)=analysis::inspect_nodes(&specialized,None)?;let state_path=format!("/{}",escape(state_name));let mut reads=BTreeSet::new();
 for n in nodes{if let Some(path)=specialized.pointer(&n.path).and_then(input_projection){if path==state_path{reads.insert(String::new());}else if let Some(tail)=path.strip_prefix(&state_path).filter(|x|x.starts_with('/')){reads.insert(tail.into());}}}
 // A root read is merely an intermediate projection when narrower explicit
 // reads exist. Keep that fact conservative rather than guessing exclusivity.
 Ok((reads,count))
}

fn ports(fit:&[Example],objective:&str)->Option<(String,String,String,String,Value)>{
 if fit.len()<3||fit.iter().any(|e|e.input.as_object().is_none_or(|o|o.len()!=2)){return None;}
 let fields=fit[0].input.as_object()?;let mut candidates=vec![];
 for (state_name,state) in fields{if !state.is_object(){continue;}let out_path=format!("/{}",escape(state_name));
  let before=fit.iter().map(|e|e.input.get(state_name).cloned()).collect::<Option<Vec<_>>>()?;
  let after=fit.iter().map(|e|e.output.pointer(&out_path).cloned()).collect::<Option<Vec<_>>>();
  // Direct state return is admitted only if the entire observed output has
  // exactly the same stable record shape as the candidate input state.
  let paths=after.map(|v|vec![(out_path.clone(),v)]).unwrap_or_else(||vec![(String::new(),fit.iter().map(|e|e.output.clone()).collect())]);
  for (out_path,after) in paths{let ty=shape(&before);if ty["kind"]!="record"||shape(&after)!=ty||before.iter().zip(&after).all(|(x,y)|x==y){continue;}
   for event_name in fields.keys().filter(|k|*k!=state_name){let Some(events)=fit.iter().map(|e|e.input.get(event_name)?.as_object()).collect::<Option<Vec<_>>>()else{continue;};
    for tag in events[0].keys(){let Some(values)=events.iter().map(|e|e.get(tag).filter(|v|v.is_string()||v.is_boolean()||v.as_i64().is_some()).cloned()).collect::<Option<Vec<_>>>()else{continue;};
     let kinds=values.iter().map(Value::to_string).collect::<BTreeSet<_>>();if !(2..=12).contains(&kinds.len())||kinds.len()==events.len(){continue;}
     let mut valid=true;for kind in &kinds{let variants=events.iter().zip(&values).filter(|(_,v)|v.to_string()==*kind).map(|(e,_)|e.keys().filter(|k|*k!=tag).cloned().collect::<BTreeSet<_>>()).collect::<Vec<_>>();valid&=variants.windows(2).all(|r|r[0]==r[1]);}if !valid{continue;}
     let terms=words(objective.split('{').next().unwrap_or(objective));let score=words(state_name).intersection(&terms).count()*4+words(event_name).intersection(&terms).count()*2+words(tag).intersection(&terms).count();
     candidates.push((score,state_name.clone(),event_name.clone(),out_path.clone(),tag.clone(),ty.clone()));
    }
   }
  }
 }
 candidates.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.clone(),r.2.clone(),r.3.clone(),r.4.clone()));if candidates.len()!=1&&candidates.first().zip(candidates.get(1)).is_none_or(|(a,b)|a.0==b.0){return None;}let (_,a,b,c,d,e)=candidates.into_iter().next()?;Some((a,b,c,d,e))
}
fn route_groups(actions:&[Action])->Vec<Vec<usize>>{
 let mut groups=Vec::<Vec<usize>>::new();
 // Group by exact observed state mutation identity, not operation label.
 // Multi-resource actions remain their own route instead of joining every
 // screen that happens to share a generic state flag.
 let mut single=BTreeMap::<String,Vec<usize>>::new();
 for(i,a)in actions.iter().enumerate(){let roots=a.writes.iter().filter_map(|p|p.strip_prefix('/').and_then(|p|p.split('/').next())).collect::<BTreeSet<_>>();if roots.len()==1{single.entry(roots.first().unwrap().to_string()).or_default().push(i);}else{groups.push(vec![i]);}}
 groups.extend(single.into_values());groups.sort_by_key(|g|g[0]);groups
}
fn action_args(event:&Value,tag:&str)->Option<Value>{let mut o=event.as_object()?.clone();o.remove(tag)?;Some(Value::Object(o))}
fn source_file(path:&str,p:&Value)->Result<Value,String>{let mut code=super::super::mechanism_javascript::compile_exact_i64_script(p)?;code.push_str("\nexport { solve };\n");Ok(file(path,code))}
fn control_markup(action:usize,fields:&Value)->String{
 let mut out=String::new();for(i,(key,shape))in fields["fields"].as_object().into_iter().flatten().enumerate(){let id=format!("a{action}-f{i}");let kind=shape["kind"].as_str().unwrap_or("any");let title=html(&label(key));let k=html(key);
  out.push_str(&format!("<label for=\"{id}\">{title}</label>"));
  match kind{
   "boolean"=>out.push_str(&format!("<select id=\"{id}\" data-key=\"{k}\" data-kind=\"boolean\" required><option value=\"\">Choose</option><option value=\"true\">True</option><option value=\"false\">False</option></select>")),
   "integer"=>out.push_str(&format!("<input id=\"{id}\" data-key=\"{k}\" data-kind=\"integer\" inputmode=\"numeric\" required>")),
   "string"=>out.push_str(&format!("<input id=\"{id}\" data-key=\"{k}\" data-kind=\"string\" autocomplete=\"off\">")),
   _=>out.push_str(&format!("<textarea id=\"{id}\" data-key=\"{k}\" data-kind=\"json\" rows=\"3\" required></textarea>"))
  }
 }out
}
const EXACT_JSON:&str=r#"
function parseExact(text){
 if(text.length>1048576)throw Error('Value exceeds local input extent');
 let i=0;const ws=()=>{while(i<text.length&&/\s/.test(text[i]))i++;};
 function value(depth=0){if(depth>128)throw Error('Value nesting exceeds interface bound');ws();const ch=text[i];
  if(ch==='"'){const a=i++;let escaped=false;while(i<text.length){const q=text[i++];if(escaped){escaped=false;continue;}if(q==='\\'){escaped=true;continue;}if(q==='"')return JSON.parse(text.slice(a,i));}throw Error('Invalid string');}
  if(ch==='['){i++;const a=[];ws();if(text[i]===']'){i++;return a;}for(;;){a.push(value(depth+1));ws();if(text[i]===']'){i++;return a;}if(text[i++]!==',')throw Error('Invalid list');}}
  if(ch==='{'){i++;const o=Object.create(null);ws();if(text[i]==='}'){i++;return o;}for(;;){const k=value(depth+1);if(typeof k!=='string'||Object.hasOwn(o,k))throw Error('Invalid or duplicate field');ws();if(text[i++]!==':')throw Error('Invalid record');o[k]=value(depth+1);ws();if(text[i]==='}'){i++;return o;}if(text[i++]!==',')throw Error('Invalid record');}}
  for(const [w,v] of [['true',true],['false',false],['null',null]])if(text.startsWith(w,i)){i+=w.length;return v;}
  const token=/^-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/.exec(text.slice(i));if(!token)throw Error('Invalid value');
  i+=token[0].length;if(!/[.eE]/.test(token[0]))return BigInt(token[0]);const n=Number(token[0]);if(!Number.isFinite(n))throw Error('Nonfinite number');return n;
 }
 const result=value();ws();if(i!==text.length)throw Error('Unexpected data');return result;
}
function parseInteger(raw){if(!/^-?(?:0|[1-9][0-9]*)$/.test(raw))throw Error('Enter a signed decimal whole number');return BigInt(raw);}
function exactText(v){if(typeof v==='bigint')return v.toString();if(v===null||typeof v==='string'||typeof v==='boolean'||typeof v==='number')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(exactText).join(', ')+']';if(v&&typeof v==='object')return '{'+Object.keys(v).map(k=>JSON.stringify(k)+': '+exactText(v[k])).join(', ')+'}';throw Error('Unsupported result');}
function shape(s,v){
 switch(s.kind){case'any':return true;case'null':return v===null;case'string':return typeof v==='string';case'boolean':return typeof v==='boolean';
 case'integer':return typeof v==='bigint'&&v>=-(1n<<63n)&&v<(1n<<63n)&&(s.minimum===undefined||v>=BigInt(s.minimum))&&(s.maximum===undefined||v<=BigInt(s.maximum));
 case'number':return typeof v==='number'&&Number.isFinite(v);case'array':return Array.isArray(v)&&v.every(x=>shape(s.items,x));
 case'record':return v!==null&&typeof v==='object'&&!Array.isArray(v)&&Object.keys(v).length===Object.keys(s.fields).length&&Object.entries(s.fields).every(([k,t])=>Object.hasOwn(v,k)&&shape(t,v[k]));default:return false;}
}
function project(v,path){if(path==='')return v;for(const k of path.slice(1).split('/')){if(!v||!Object.hasOwn(v,k.replaceAll('~1','/').replaceAll('~0','~')))throw Error('Missing source output field');v=v[k.replaceAll('~1','/').replaceAll('~0','~')];}return v;}
"#;
fn web_source(p:&Value,actions:&[Action],routes:&[Value],state_shape:&Value,out_path:&str,title:&str,initial:Option<&Value>,goal:Option<&Value>,state_name:&str,event_name:&str,tag:&str,arcs:&BTreeSet<(usize,usize,usize,usize)>)->Result<Vec<Value>,String>{
 let mut files=vec![];let mut markup=String::new();let mut nav=String::new();
 for route in routes{let id=route["id"].as_u64().unwrap();let title=html(route["title"].as_str().unwrap_or("Actions"));
  nav.push_str(&format!("<button type=\"button\" data-route=\"r{id}\">{title}</button>"));
  markup.push_str(&format!("<section class=\"route\" id=\"r{id}\"{}><h2>{title}</h2><div class=\"actions\">",if id==0{""}else{" hidden"}));
  for n in route["actions"].as_array().unwrap().iter().filter_map(Value::as_u64){let a=&actions[n as usize];let label=html(&a.label);
   markup.push_str(&format!("<form class=\"action\" data-action=\"{n}\"><h3>{label}</h3>{}<button class=\"primary\" type=\"submit\">{label}</button></form>",control_markup(n as usize,&a.args)));
  }markup.push_str("</div></section>");
 }
 let title=html(title);let state_editor=control_markup(usize::MAX,state_shape);
 let page=format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{title}</title><link rel=\"stylesheet\" href=\"ui.css\"></head><body><main><header><h1>{title}</h1><p>Local state and source-derived actions</p></header><aside><form id=\"state-form\"><h2>Initial or revised state</h2>{state_editor}<button type=\"submit\">Use state</button></form><section aria-live=\"polite\"><h2>Current state</h2><pre id=\"current-state\">No state selected</pre></section></aside><nav aria-label=\"Actions\">{nav}</nav>{markup}<section aria-live=\"polite\"><h2>Source result</h2><pre id=\"result\"></pre><p id=\"status\" role=\"status\"></p><div id=\"next-actions\" aria-label=\"Observed related actions\"></div></section></main><script type=\"module\" src=\"ui.js\"></script></body></html>");
 files.push(file("interaction_ui/index.html",page));
 let columns=if actions.len()>=4{2}else{1};let css=format!(":root{{font-family:system-ui,sans-serif;color:#14263a;background:#edf2f7}}*{{box-sizing:border-box}}main{{max-width:1100px;margin:auto;padding:24px;display:grid;gap:18px}}header h1{{font-size:clamp(28px,5vw,44px);margin:0}}header p{{color:#43586d;margin:6px 0}}aside{{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px}}section,form.action,#state-form{{background:#fff;border:1px solid #d6e0ea;border-radius:14px;padding:18px;min-width:0}}.route{{background:transparent;border:0;padding:0}}.actions{{display:grid;grid-template-columns:repeat({columns},minmax(0,1fr));gap:12px}}nav{{display:flex;flex-wrap:wrap;gap:8px}}label{{display:block;font-weight:650;margin:10px 0 4px}}input,textarea,select,button{{font:inherit;min-height:44px;border-radius:8px;border:1px solid #aebdcb;padding:9px}}input,textarea,select{{width:100%;margin-bottom:8px}}button{{background:#fff;color:#123555;cursor:pointer}}button.primary,button[aria-current=page]{{background:#194e83;color:#fff;border-color:#194e83}}button.primary{{width:100%;margin-top:8px}}input:focus-visible,textarea:focus-visible,select:focus-visible,button:focus-visible{{outline:3px solid #1f79c7;outline-offset:2px}}pre{{white-space:pre-wrap;overflow-wrap:anywhere;line-height:1.55}}[hidden]{{display:none!important}}@media(max-width:640px){{main{{padding:14px}}.actions{{grid-template-columns:1fr}}}}");
 files.push(file("interaction_ui/ui.css",css));
 let mut js=String::new();let mut handlers=vec![];
 // One exact synthesized source core; small independently derived action
 // adapters call its static port rather than duplicate the algorithm.
 files.push(source_file("interaction_ui/interaction_core.js",p)?);
 for (i,a) in actions.iter().enumerate(){
  let input=action_input(state_name,event_name,tag,&a.tag,&a.args)?;
  let stub=BTreeMap::from([("source_core".into(),json!({"parameters":["argument"],"body":{"op":"var","name":"argument"}}))]);
  let adapter=program(json!({"op":"call","name":"source_core","args":[input]}),&stub);
  let ports=BTreeMap::from([("source_core".into(),"interaction_core".into())]);let source=super::super::mechanism_javascript::compile_ports(&adapter,false,&ports)?;
  files.push(file(&format!("interaction_ui/action_{i}.js"),source));js.push_str(&format!("import {{solve as action{i}}} from './action_{i}.js';\n"));handlers.push(format!("action{i}"));
 }
 if let Some(goal)=goal{files.push(source_file("interaction_ui/goal.js",goal)?);js.push_str("import {solve as goal} from './goal.js';\n");}
 let spec=json!({"stateShape":state_shape,"explicitInitialStateText":initial.map(Value::to_string),"outputStatePath":out_path,"actions":actions.iter().map(|a|json!({"label":a.label,"arguments":a.args})).collect::<Vec<_>>(),"routes":routes,"observedNavigationEdges":arcs.iter().map(|(a,z,r,s)|json!({"fromAction":a,"toAction":z,"fromRoute":r,"toRoute":s})).collect::<Vec<_>>()});
 js.push_str(&format!("const SPEC = JSON.parse({});\nconst ACTIONS=[{}];\n",json!(spec.to_string()),handlers.join(",")));
 js.push_str(EXACT_JSON);
 js.push_str("let state=null;const by=id=>document.getElementById(id);const status=s=>{by('status').textContent=s};\n");
 js.push_str("function fillState(value){for(const field of by('state-form').querySelectorAll('[data-key]')){const v=value[field.dataset.key];field.value=field.dataset.kind==='string'?v:field.dataset.kind==='boolean'?String(v):exactText(v);}}\n");
 js.push_str("function showState(){by('current-state').textContent=exactText(state);fillState(state);}\n");
 js.push_str("function readFields(form){const result=Object.create(null);for(const field of form.querySelectorAll('[data-key]')){const raw=field.value;result[field.dataset.key]=field.dataset.kind==='string'?raw:field.dataset.kind==='integer'?parseInteger(raw):field.dataset.kind==='boolean'?raw==='true':parseExact(raw);}return result;}\n");
 js.push_str("if(SPEC.explicitInitialStateText!==null){try{fillState(parseExact(SPEC.explicitInitialStateText));}catch(e){status(e.message);}}\n");
 js.push_str("function route(id){for(const x of document.querySelectorAll('.route'))x.hidden=x.id!==id;for(const x of document.querySelectorAll('[data-route]')){if(x.dataset.route===id)x.setAttribute('aria-current','page');else x.removeAttribute('aria-current');}}\n");
 js.push_str("for(const x of document.querySelectorAll('[data-route]'))x.addEventListener('click',()=>route(x.dataset.route));route('r0');\n");js.push_str("function related(i){const area=by('next-actions');area.replaceChildren();const candidates=SPEC.observedNavigationEdges.filter(e=>e.fromAction===i);const seen=new Set();for(const e of candidates){if(seen.has(e.toAction))continue;seen.add(e.toAction);const b=document.createElement('button');b.type='button';b.textContent='Related observed action: '+SPEC.actions[e.toAction].label;b.addEventListener('click',()=>{route('r'+e.toRoute);const form=Array.from(document.querySelectorAll('[data-action]')).find(f=>f.dataset.action===String(e.toAction));if(form)form.querySelector('input,select,textarea,button')?.focus();});area.append(b);}}\n");
 js.push_str("by('state-form').addEventListener('submit',e=>{e.preventDefault();try{const next=readFields(e.currentTarget);if(!shape(SPEC.stateShape,next))throw Error('State does not satisfy original source interface');state=next;showState();status('State selected. Choose an action.');}catch(x){status(x.message);}});\n");
 js.push_str("for(const form of document.querySelectorAll('[data-action]'))form.addEventListener('submit',e=>{e.preventDefault();try{if(state===null)throw Error('Select initial state first');const i=Number(form.dataset.action),args=readFields(form);if(!shape(SPEC.actions[i].arguments,args))throw Error('Action arguments do not satisfy original source interface');const result=ACTIONS[i]({state,arguments:args});const next=project(result,SPEC.outputStatePath);if(!shape(SPEC.stateShape,next))throw Error('Original source returned incompatible state');state=next;showState();by('result').textContent=exactText(result);status('Action applied.');related(i);");
 if goal.is_some(){js.push_str("if(goal({state})===true)status('Original completion condition reached.');");}
 js.push_str("}catch(x){status(String(x.message||x));}});\n");
 files.push(file("interaction_ui/ui.js",js));files.push(file("interaction_ui/package.json",json!({"private":true,"type":"module"}).to_string()));
 Ok(files)
}
pub(super) fn derive(q:&Value,p:&Value,fit:&[Example],objective:&str,derived:bool,b:&mut Budget,cancel:&AtomicBool)->Result<Option<(Vec<Value>,Value)>,String>{
 if !requested(objective){return Ok(None);}let Some((state_name,event_name,out_path,tag,state_shape))=ports(fit,objective)else{return Ok(None);};
 let mut groups=BTreeMap::<String,Vec<usize>>::new();for(i,e)in fit.iter().enumerate(){groups.entry(e.input[&event_name][&tag].to_string()).or_default().push(i);}
 let mut actions=vec![];let mut replays=vec![];let mut action_ids=BTreeMap::new();
 for (_,indices) in groups{let event=&fit[indices[0]].input[&event_name];let value=event[&tag].clone();let args=indices.iter().map(|&i|action_args(&fit[i].input[&event_name],&tag)).collect::<Option<Vec<_>>>().ok_or("E_INTEGRITY: original action record")?;let argument_shape=shape(&args);if argument_shape["kind"]!="record"{return Ok(None);}
  let program=action_program(p,&state_name,&event_name,&tag,&value,&argument_shape)?;let mut writes=BTreeSet::new();
  for (&i,args) in indices.iter().zip(&args){let before=&fit[i].input[&state_name];let expected=&fit[i].output;let actual=b.run(&program,&json!({"state":before,"arguments":args}),cancel)?;if actual["output"]!=*expected{return Err("E_INTEGRITY: synthesized source action adapter changed original transition".into());}
   changes(before,expected.pointer(&out_path).ok_or("E_INTEGRITY: observed state return path")?,"",&mut writes);replays.push(json!({"originalSourceSpan":[fit[i].span.0,fit[i].span.1],"actualAdapterOutput":actual["output"],"matchedFrozenOriginalFit":true,"independentOriginalEvidence":false,"actualExecutionReceipt":actual["receipt"]}));
  }
  let (reads,specialized)=action_reads(p,&state_name,&event_name,&tag,&value)?;
  action_ids.insert(value.to_string(),actions.len());actions.push(Action{tag:value.clone(),rows:indices,args:argument_shape,program_digest:digest("control.synthesized-ui-action",&program)?,writes,reads,specialized,label:display(&value)});
 }
 let route_groups=route_groups(&actions);let mut action_route=BTreeMap::new();let mut routes=vec![];
 for (i,group) in route_groups.iter().enumerate(){for n in group{action_route.insert(*n,i);}let mut roles=BTreeSet::new();for &n in group{roles.extend(actions[n].writes.iter().filter_map(|p|p.strip_prefix('/').and_then(|p|p.split('/').next())).map(str::to_owned));}
  let title=if group.len()>1&&roles.len()==1{label(roles.first().unwrap())}else{actions[group[0]].label.clone()};
  routes.push(json!({"id":i,"title":title,"actions":group,"actualObservedMutationRoles":roles,"actualNavigationRuntimeEstablished":false}));
 }
 let mut arcs=BTreeSet::new();for (i,e) in fit.iter().enumerate(){let next=e.output.pointer(&out_path).unwrap();for (j,f) in fit.iter().enumerate(){if i==j||next!=&f.input[&state_name]{continue;}
  let a=action_ids[&e.input[&event_name][&tag].to_string()];let z=action_ids[&f.input[&event_name][&tag].to_string()];arcs.insert((a,z,action_route[&a],action_route[&z]));}}
 let initial=q.get("initialState").filter(|v|source_projection::matches_value_shape(&state_shape,v).unwrap_or(false));
 let states=fit.iter().flat_map(|e|[&e.input[&state_name],e.output.pointer(&out_path).unwrap()]).collect::<Vec<_>>();
 let prose=objective.split('{').next().unwrap_or(objective).trim();let goal=super::super::reachable_interface_source::bind_original_goal(prose,&states).ok().map(|(body,evidence)|(program(body,&BTreeMap::new()),evidence));
 let title=prose.split(['.','\n']).next().unwrap_or(prose).chars().take(80).collect::<String>();let terms=words(prose);let web=terms.contains("browser")||terms.contains("web")||q["targetLanguage"].as_str().and_then(super::super::source_backends::canonical).is_some_and(|x|matches!(x,"javascript"|"typescript"));
 let (files,lowering_blocker)=if web{match web_source(p,&actions,&routes,&state_shape,&out_path,&title,initial,goal.as_ref().map(|(p,_)|p),&state_name,&event_name,&tag,&arcs){Ok(v)=>(v,Value::Null),Err(e)=>(vec![],json!(e))}}else{(vec![],Value::Null)};
 let action_specs=actions.iter().map(|a|json!({"actionValue":a.tag,"label":a.label,"actualOriginalFitCount":a.rows.len(),"typedArgumentInterface":a.args,"actualObservedStateWrites":a.writes,"actualSpecializedSourceStateReadProjections":a.reads,"sourceConstantTagSpecializationCount":a.specialized,"nativeActionProgramDigest":a.program_digest,"actualOriginalAvailabilityPredicateEstablished":false})).collect::<Vec<_>>();
 let mut dependency_edges=vec![];for (a,x) in actions.iter().enumerate(){for(z,y)in actions.iter().enumerate(){if a==z{continue;}let possible=x.writes.iter().filter(|w|y.reads.iter().any(|r|!r.is_empty()&&(r==*w||r.strip_prefix(w.as_str()).is_some_and(|x|x.starts_with('/'))||w.strip_prefix(r.as_str()).is_some_and(|x|x.starts_with('/'))))).cloned().collect::<Vec<_>>();if !possible.is_empty(){dependency_edges.push(json!({"producerAction":a,"consumerAction":z,"actualObservedWriteAndSourceReadIntersection":possible,"semanticOrderingEstablished":false}));}}}
 let result=json!({"schema":"asterion.control.synthesized-interaction-navigation/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"originalSynthesizedProgramDigest":digest("control.target-source-program",p)?,"sharedNativeCoreProgram":p,"derivedStateInputField":state_name,"derivedEventInputField":event_name,"derivedOutputStatePath":out_path,"derivedActionDiscriminator":tag,"typedStateInterface":state_shape,"actualSourceActions":action_specs,"derivedNavigationRoutes":routes,"candidateSourceDataflowActionDependencies":dependency_edges,"observedStateTransitionNavigationEdges":arcs.iter().map(|(a,z,r,s)|json!({"fromAction":a,"toAction":z,"fromRoute":r,"toRoute":s,"actualOriginalStateContinuityObserved":true,"allFutureRouteTransitionsEstablished":false})).collect::<Vec<_>>(),"actualOriginalActionAdapterFitReplays":replays,"fitWasSourceDerivedConstraintModel":derived,"explicitInitialStateProvided":initial.is_some(),"explicitInitialStateRejected":q.get("initialState").is_some()&&initial.is_none(),"initialStateRequiresApplicationUserSelection":true,"originalCompletionGoal":goal.as_ref().map(|(p,e)|json!({"program":p,"originalGoalEvidence":e})),"generatedTarget":if web&&!files.is_empty(){"local-browser"}else{"native-action-interfaces-only"},"actualTargetLoweringBlocker":lowering_blocker,"sharedSourceCoreLinkedByStaticActionAdapters":web&&!files.is_empty(),"allOriginalUserFacingRequirementsEstablished":false,"actualVisualQualityEstablished":false,"actualGraphicalRuntimeEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 Ok(Some((files,result)))
}
pub(super) fn independent_replay(plan:&Value,input:&Value,expected:&Value,b:&mut Budget,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if plan["schema"]!="asterion.control.synthesized-interaction-navigation/1"{return Ok(None);}
 let state=nonempty(plan,"derivedStateInputField")?;let event=nonempty(plan,"derivedEventInputField")?;let tag=nonempty(plan,"derivedActionDiscriminator")?;
 let Some(action)=plan["actualSourceActions"].as_array().into_iter().flatten().find(|a|a["actionValue"]==input[&event][&tag])else{return Ok(Some(json!({"matched":false,"actualOriginalActionNotPreviouslyInvented":true})));};
 let Some(args)=action_args(&input[&event],&tag)else{return Ok(Some(json!({"matched":false,"actualIndependentEventShapeUnresolved":true})));};
 if !source_projection::matches_value_shape(&plan["typedStateInterface"],&input[&state])?||!source_projection::matches_value_shape(&action["typedArgumentInterface"],&args)?{return Ok(Some(json!({"matched":false,"actualIndependentActionInterfaceMismatch":true})));}
 let core=&plan["sharedNativeCoreProgram"];if plan["originalSynthesizedProgramDigest"]!=digest("control.target-source-program",core)?{return Err("E_INTEGRITY: synthesized UI shared source core changed".into());}
 let program=action_program(core,&state,&event,&tag,&action["actionValue"],&action["typedArgumentInterface"])?;
 if action["nativeActionProgramDigest"]!=digest("control.synthesized-ui-action",&program)?{return Err("E_INTEGRITY: synthesized UI action adapter changed".into());}
 match b.run(&program,&json!({"state":input[&state],"arguments":args}),cancel){Ok(r)=>Ok(Some(json!({"matched":r["output"]==*expected,"actual":r["output"],"receipt":r["receipt"],"actualGraphicalRuntimeEstablished":false}))),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>Ok(Some(json!({"matched":false,"actualNativeFailure":e}))),Err(e)=>Err(e)}
}
