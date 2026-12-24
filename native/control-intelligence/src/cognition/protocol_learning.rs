//! Infer a deterministic event/output protocol from original observed traces.
//! No domain event names, state identifiers, or transition tables are supplied
//! by the runtime. Inferred merges generalize behavior beyond observed prefixes;
//! unobserved events remain unresolved rather than becoming authorized effects.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
use super::engineering::{digest,encode,resident_bytes};

const SCHEMA:&str="asterion.control.owned-observed-protocol/1";
#[derive(Clone,Serialize,Deserialize)]
struct Edge{event:Value,output:Value,to:usize}
type Graph=Vec<BTreeMap<String,Edge>>;
#[derive(Serialize,Deserialize)]
struct Cursor{schema:String,input_digest:String,partition:Vec<usize>,red:BTreeSet<usize>,try_index:usize,attempts:u64,rejected:u64,merged:u64,promoted:u64}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: protocol inference".into())}else{Ok(())}}
fn key(v:&Value)->Result<String,String>{
 match v{
  Value::Object(o)=>{
   let ordered=o.iter().collect::<BTreeMap<_,_>>();
   let members=ordered.into_iter().map(|(k,v)|Ok(format!("{}:{}",serde_json::to_string(k).map_err(|e|e.to_string())?,key(v)?))).collect::<Result<Vec<_>,String>>()?;
   Ok(format!("{{{}}}",members.join(",")))
  },Value::Array(a)=>Ok(format!("[{}]",a.iter().map(key).collect::<Result<Vec<_>,_>>()?.join(","))),
  _=>serde_json::to_string(v).map_err(|e|e.to_string())
 }
}
fn shared_exact_json(v:&Value)->bool{
 // Numeric domain is the exact common representation of Python and
 // JavaScript, not a floating-point approximation of source evidence.
 match v{
  Value::Number(n)=>n.as_i64().is_some_and(|x|(-9_007_199_254_740_991..=9_007_199_254_740_991).contains(&x)),
  Value::Array(a)=>a.iter().all(shared_exact_json),Value::Object(o)=>o.values().all(shared_exact_json),_=>true
 }
}
fn traces(q:&Value,c:&AtomicBool)->Result<(Graph,usize),String>{
 let rows=q["traces"].as_array().filter(|a|!a.is_empty()).ok_or("E_EVIDENCE: nonempty original protocol traces")?;
 let mut graph:Graph=vec![BTreeMap::new()];let mut steps=0usize;
 let mut ids=BTreeSet::new();
 for row in rows{
  let id=row["id"].as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: original trace identity")?;
  if !ids.insert(id){return Err("E_EVIDENCE: duplicate original trace identity".into());}
  if row["partition"]!="fit"{return Err("E_EVIDENCE: only original fit traces may enter inference".into());}
  let events=row["steps"].as_array().ok_or("E_EVIDENCE: original trace events")?;let mut at=0;
  for event in events{
   check(c)?;steps=steps.checked_add(1).ok_or("E_RESOURCE: protocol extent")?;
   let trigger=event.get("event").ok_or("E_EVIDENCE: original protocol event")?;
   let output=event.get("output").ok_or("E_EVIDENCE: original protocol output")?;
   if !shared_exact_json(trigger)||!shared_exact_json(output){return Err("E_PROFILE: protocol source requires exact common JSON values (safe integers, not floats)".into());}
   let name=key(trigger)?;
   if let Some(edge)=graph[at].get(&name){
    if edge.output!=*output{return Err("E_EVIDENCE: conflicting outputs for identical observed event prefix".into());}
    at=edge.to;
   }else{
    let next=graph.len();graph.push(BTreeMap::new());
    graph[at].insert(name,Edge{event:trigger.clone(),output:output.clone(),to:next});at=next;
   }
  }
 }
 if steps==0{return Err("E_EVIDENCE: no observed protocol transitions".into());}Ok((graph,steps))
}
fn root(partition:&[usize],mut i:usize)->usize{while partition[i]!=i{i=partition[i];}i}
fn outgoing(graph:&Graph,p:&[usize],c:&AtomicBool)->Result<Option<BTreeMap<usize,BTreeMap<String,Edge>>>,String>{
 let mut out:BTreeMap<usize,BTreeMap<String,Edge>>=BTreeMap::new();
 for (i,edges) in graph.iter().enumerate(){check(c)?;let at=root(p,i);let dest=out.entry(at).or_default();
  for (k,e) in edges{
   let to=root(p,e.to);
   if let Some(prior)=dest.get(k){if prior.output!=e.output||prior.to!=to{return Ok(None);}}
   else{dest.insert(k.clone(),Edge{event:e.event.clone(),output:e.output.clone(),to});}
  }
 }Ok(Some(out))
}
// Congruence closure: equal states must produce equal outputs for a shared
// event, and their destinations must themselves become equivalent.
fn merge(graph:&Graph,prior:&[usize],a:usize,b:usize,queue_budget:u64,c:&AtomicBool)->Result<Option<Vec<usize>>,String>{
 let mut p=prior.to_vec();let mut queue=VecDeque::from([(a,b)]);let mut pending=BTreeSet::from([(a.min(b),a.max(b))]);
 while let Some((a,b))=queue.pop_front(){
  check(c)?;pending.remove(&(a.min(b),a.max(b)));let (a,b)=(root(&p,a),root(&p,b));if a==b{continue;}
  let (lo,hi)=(a.min(b),a.max(b));p[hi]=lo;
  let mut seen=BTreeMap::<String,(Value,usize)>::new();
  for (i,edges) in graph.iter().enumerate(){
   check(c)?;if root(&p,i)!=lo{continue;}
   for (k,e) in edges{
    if let Some((prior_output,prior_to))=seen.get(k){
     if prior_output!=&e.output{return Ok(None);}
     let (x,y)=(root(&p,*prior_to),root(&p,e.to));
     if x!=y&&pending.insert((x.min(y),x.max(y))){
      if (pending.len()as u64).saturating_mul(128)>queue_budget{return Err("E_RESOURCE: protocol merge congruence queue".into());}
      queue.push_back((x.min(y),x.max(y)));
     }
    }else{seen.insert(k.clone(),(e.output.clone(),e.to));}
   }
  }
 }
 for i in 0..p.len(){p[i]=root(&p,i);}
 if outgoing(graph,&p,c)?.is_none(){return Err("E_INVARIANT: incomplete protocol congruence".into());}Ok(Some(p))
}
fn seal(s:&Cursor)->Result<Value,String>{let v=encode(s)?;Ok(json!({"state":v,"digest":digest("control.protocol.cursor",&v)?}))}
fn emit(graph:&Graph,s:&Cursor,c:&AtomicBool)->Result<Value,String>{
 let out=outgoing(graph,&s.partition,c)?.ok_or("E_INVARIANT: inconsistent inferred protocol")?;
 let initial=root(&s.partition,0);let mut names=BTreeMap::from([(initial,0usize)]);let mut pending=VecDeque::from([initial]);let mut states=Vec::new();
 while let Some(at)=pending.pop_front(){check(c)?;let mut edges=Vec::new();
  for edge in out.get(&at).into_iter().flat_map(|x|x.values()){
   let next=if let Some(&n)=names.get(&edge.to){n}else{let n=names.len();names.insert(edge.to,n);pending.push_back(edge.to);n};
   edges.push(json!({"event":edge.event,"output":edge.output,"nextState":next}));
  }
  states.push(json!({"state":names[&at],"transitions":edges}));
 }
 let model=json!({"initialState":0,"states":states});
 let generated=source_backends(&model)?;
 Ok(json!({"model":model,"modelDigest":digest("control.protocol.model",&model)?,"inferredStates":states.len(),"generatedFiles":generated}))
}
fn source_backends(model:&Value)->Result<Vec<Value>,String>{
 let table=serde_json::to_string(&model).map_err(|e|e.to_string())?;
 // Python's JSON decoder and JS use exact source values for the same table.
 let quoted=serde_json::to_string(&table).map_err(|e|e.to_string())?;
 let python=format!("import json\nMODEL=json.loads({quoted})\ndef exact(v):\n    if v is None or type(v) in (str,bool): return True\n    if type(v) is int: return -9007199254740991<=v<=9007199254740991\n    if type(v) is list: return all(exact(x) for x in v)\n    if type(v) is dict: return all(type(k) is str and exact(x) for k,x in v.items())\n    return False\ndef step(state,event):\n    if type(state) is not int or state<0 or state>=len(MODEL['states']):\n        raise ValueError('unknown protocol state')\n    if not exact(event): return {{'state':state,'known':False}}\n    for t in MODEL['states'][state]['transitions']:\n        if json.dumps(t['event'],sort_keys=True,separators=(',',':'),ensure_ascii=False)==json.dumps(event,sort_keys=True,separators=(',',':'),ensure_ascii=False):\n            return {{'state':t['nextState'],'output':t['output'],'known':True}}\n    return {{'state':state,'known':False}}\n");
 let javascript=format!("const MODEL=JSON.parse({quoted});\nfunction exact(v){{if(v===null||typeof v==='string'||typeof v==='boolean')return true;if(typeof v==='number')return Number.isSafeInteger(v);if(Array.isArray(v))return v.every(exact);if(v!==null&&typeof v==='object'&&Object.getPrototypeOf(v)===Object.prototype)return Object.values(v).every(exact);return false;}}\nfunction canonical(v){{if(Array.isArray(v))return '['+v.map(canonical).join(',')+']';if(v!==null&&typeof v==='object')return '{{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+canonical(v[k])).join(',')+'}}';return JSON.stringify(v);}}\nexport function step(state,event){{if(!Number.isInteger(state)||state<0||state>=MODEL.states.length)throw Error('unknown protocol state');if(!exact(event))return {{state,known:false}};for(const t of MODEL.states[state].transitions)if(canonical(t.event)===canonical(event))return {{state:t.nextState,output:t.output,known:true}};return {{state,known:false}};}}\n");
 Ok(vec![json!({"path":"protocol.py","source":python}),json!({"path":"protocol.mjs","source":javascript})])
}

pub(super) fn infer(q:&Value,c:&AtomicBool)->Result<Value,String>{
 check(c)?;
 let mem=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let initial_need=resident_bytes(&q["traces"])?.saturating_mul(16).saturating_add(resident_bytes(&q["checkpoint"])?.saturating_mul(4)).saturating_add(1<<20);
 if initial_need>mem{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":initial_need}}));}
 let input_digest=digest("control.protocol.original-traces",&q["traces"])?;
 let (graph,observed_steps)=traces(q,c)?;
 let mut s=if let Some(cp)=q.get("checkpoint"){
  if cp["digest"]!=digest("control.protocol.cursor",&cp["state"])?{return Err("E_INTEGRITY: protocol continuation digest".into());}
  let s:Cursor=serde_json::from_value(cp["state"].clone()).map_err(|e|e.to_string())?;
  if s.schema!=SCHEMA||s.input_digest!=input_digest||s.partition.len()!=graph.len()||
   s.partition.iter().enumerate().any(|(i,&r)|r>i)||s.partition.iter().any(|&r|s.partition[r]!=r)||
   s.red.iter().any(|&r|r>=graph.len()||s.partition[r]!=r)||s.red.is_empty(){return Err("E_REVISION: original protocol continuation".into());}s
 }else{Cursor{schema:SCHEMA.into(),input_digest:input_digest.clone(),partition:(0..graph.len()).collect(),red:BTreeSet::from([0]),try_index:0,attempts:0,rejected:0,merged:0,promoted:0}};
 let grant=q["grant"]["steps"].as_u64().unwrap_or(4096);
 let mut used=0;
 loop{
  check(c)?;
  let out=outgoing(&graph,&s.partition,c)?.ok_or("E_INVARIANT: invalid original protocol partition")?;
  let blue=s.red.iter().flat_map(|r|out.get(r).into_iter().flat_map(|v|v.values())).map(|e|e.to).filter(|r|!s.red.contains(r)).min();
  let Some(blue)=blue else{
   let generated=emit(&graph,&s,c)?;
   let minimum=initial_need.saturating_add(resident_bytes(&generated)?.saturating_mul(3));
   if minimum>mem{return Ok(json!({"schema":SCHEMA,"state":"suspended","checkpoint":seal(&s)?,"blocker":{"kind":"memory","minimumMemoryBytes":minimum},"mergeAttempts":s.attempts}));}
   // Verify every original transition against the quotient, not just
   // the trials that happened to cause a merge.
   for (from,edges) in graph.iter().enumerate(){for (name,e) in edges{
    let fitted=&out[&root(&s.partition,from)][name];
    if fitted.output!=e.output||fitted.to!=root(&s.partition,e.to){return Err("E_INVARIANT: original trace not represented".into());}
   }}
   return Ok(json!({"schema":SCHEMA,"state":"candidate","complete":true,"objectiveComplete":false,"originalTraceDigest":input_digest,"observedSteps":observed_steps,"originalPrefixStates":graph.len(),
    "mergeAttempts":s.attempts,"rejectedConflicts":s.rejected,"acceptedMerges":s.merged,"promotedStates":s.promoted,"originalObservedTransitionsReplayed":true,
    "candidate":generated,"nativeInferredStatePartitions":true,"explicitDomainStateNamesProvided":false,"heldCasesUsed":false,"independentAssessmentEstablished":false,
    "minimumStateCountProven":false,"unknownEventCreatesNoEffect":true,"externalEffectsAuthorized":false,"generalIntelligenceQualified":false}));
  };
  if used>=grant{return Ok(json!({"schema":SCHEMA,"state":"suspended","checkpoint":seal(&s)?,"blocker":{"kind":"work","attemptsThisGrant":used},"mergeAttempts":s.attempts,"originalPrefixStates":graph.len()}));}
  let red=s.red.iter().copied().collect::<Vec<_>>();
  if s.try_index>red.len(){return Err("E_REVISION: protocol merge continuation".into());}
  if s.try_index==red.len(){s.red.insert(blue);s.try_index=0;s.promoted+=1;used+=1;continue;}
  let r=red[s.try_index];
  let trial=match merge(&graph,&s.partition,r,blue,mem.saturating_sub(initial_need),c){
   Ok(t)=>t,
   Err(e) if e.starts_with("E_RESOURCE:")=>return Ok(json!({"schema":SCHEMA,"state":"suspended","checkpoint":seal(&s)?,"blocker":{"kind":"memory","minimumMemoryBytes":mem.saturating_add(1<<20)},"mergeAttempts":s.attempts})),
   Err(e)=>return Err(e)
  };
  s.attempts+=1;used+=1;
  if let Some(p)=trial{
   s.partition=p;s.red=s.red.iter().map(|&r|root(&s.partition,r)).collect();s.try_index=0;s.merged+=1;
  }else{s.try_index+=1;s.rejected+=1;}
 }
}

const PROJECT_MACHINE:&str=include_str!("protocol_project_machine.java");
const PROJECT_ACTIVITY:&str=include_str!("protocol_project_activity.java");
const PROJECT_HTML:&str=include_str!("protocol_project.html");
const PROJECT_CSS:&str=include_str!("protocol_project.css");
const PROJECT_APP:&str=include_str!("protocol_project_app.mjs");
fn utf8_hex(s:&str)->String{s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
// Java constant-pool UTF-8 entries have a finite intrinsic extent. Generate
// a concatenation at runtime instead of a single folded literal, preserving
// arbitrarily larger admitted source models without a template size cutoff.
fn java_hex_expression(s:&str)->String{
 let hex=utf8_hex(s);
 let parts=hex.as_bytes().chunks(16_000).map(|chunk|format!("\"{}\"",std::str::from_utf8(chunk).expect("ASCII hex"))).collect::<Vec<_>>().join(",");
 format!("String.join(\"\",new String[]{{{parts}}})")
}

fn xml_text(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;")}
fn event_label(event:&Value)->String{
 let original=event.as_str().map(str::to_owned).unwrap_or_else(||event.to_string());
 let clean=original.replace(['-','_']," ");let mut chars=clean.chars();
 if let Some(first)=chars.next(){format!("{}{}",first.to_uppercase(),chars.as_str())}else{"Observed event".into()}
}
fn project_file(path:&str,source:String)->Value{json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source})}
/// Compile the inferred mechanism into actual standalone app source. The
/// generated Java/JS transition programs contain the model, not an externally
/// supplied implementation. The generic transactional workspace is reusable
/// infrastructure; only the state graph and structural UI choice are inferred.
pub(super) fn project(q:&Value,c:&AtomicBool)->Result<Value,String>{project_with_layout(q,c,false)}
fn project_with_layout(q:&Value,c:&AtomicBool,compact_actions:bool)->Result<Value,String>{
 check(c)?;
 let prior=q.get("candidate").ok_or("E_INPUT: inferred original protocol candidate required")?;
 let title=q["title"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_INPUT: original project title")?;
 let objective=q["originalObjective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_INPUT: original project objective")?;
 if prior["schema"]!=SCHEMA||prior["state"]!="candidate"||prior["originalObservedTransitionsReplayed"]!=true||
   prior["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: original inferred pure protocol required".into());}
 let prior_model=&prior["candidate"];let model=&prior_model["model"];let pin=prior_model["modelDigest"].as_str().ok_or("E_INPUT: inferred protocol digest")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let validation=apply(&json!({"model":model,"modelDigest":pin,"protocolState":0,"event":null,"grant":{"memoryBytes":memory}}),c)?;
 if validation["state"]=="suspended"{return Ok(validation);}
 let states=model["states"].as_array().ok_or("E_INVARIANT: inferred protocol states")?;
 let mut labels=vec![String::new();states.len()];labels[0]="Initial state".into();
 let mut parents=vec![None;states.len()];
 let mut visited=BTreeSet::from([0usize]);let mut queue=VecDeque::from([0usize]);let mut transitions=0usize;let mut cross_state=0usize;
 while let Some(at)=queue.pop_front(){check(c)?;
  for t in states[at]["transitions"].as_array().unwrap(){
   let next=t["nextState"].as_u64().unwrap()as usize;transitions+=1;if at!=next{cross_state+=1;}
   if visited.insert(next){let label=event_label(&t["event"]);labels[next]=format!("After {label}");parents[next]=Some((at,label));queue.push_back(next);}
  }
 }
 if visited.len()!=states.len(){return Err("E_INVARIANT: unreachable inferred project state".into());}
 // Prefer a state name only when it is actually returned by an unchanged
 // source observation. Otherwise use the native shortest access path label.
 for (i,row) in states.iter().enumerate(){
  let mut observed=BTreeSet::new();
  for t in row["transitions"].as_array().unwrap(){
   if t["nextState"]==i{if let Some(name)=t["output"]["status"].as_str().filter(|v|!v.trim().is_empty()){observed.insert(event_label(&json!(name)));}}
  }
  if observed.len()==1{labels[i]=observed.into_iter().next().unwrap();}
 }
 let mut names=BTreeSet::new();
 for (i,label) in labels.iter_mut().enumerate(){
  if names.insert(label.clone()){continue;}
  let mut path=Vec::new();let mut at=i;
  while at!=0{let (parent,step)=parents[at].as_ref().ok_or("E_INVARIANT: state label access path")?;path.push(step.clone());at=*parent;}
  path.reverse();*label=format!("After {}",path.join(" → "));
  if !names.insert(label.clone()){*label=format!("{label} · state {}",i+1);names.insert(label.clone());}
 }
 // Preserve every event. Explicit source rejection is only a UI grouping:
 // the actual learned transition is still reachable and replayable.
 let state_actions=states.iter().enumerate().map(|(i,row)|{
  row["transitions"].as_array().unwrap().iter().map(|t|{
   let rejected=t["output"]["action"].as_str().is_some_and(|s|s.eq_ignore_ascii_case("reject"))||t["output"]["accepted"]==false;
   let group=if rejected{"rejected"}else if t["nextState"]!=i{"primary"}else{"observation"};
   json!({"event":t["event"],"group":group,"nextState":t["nextState"],"observedRejection":rejected})
  }).collect::<Vec<_>>()
 }).collect::<Vec<_>>();
 let product_digest=digest("control.protocol.original-project",&json!({"modelDigest":pin,"title":title,"originalObjective":objective}))?;
 let palette=["#28527A","#305D54","#58456D","#394F78","#74503A","#37596B"];
 let accent=palette[usize::from_str_radix(product_digest.get(..2).ok_or("E_INTEGRITY: project digest")?,16).map_err(|_|"E_INTEGRITY: project digest")?%palette.len()];
 let style=if states.len()<=4{"state-map"}else{"timeline-dashboard"};
 let plan=json!({"schema":"asterion.control.inferred-protocol-interface-plan/1","title":title,"objective":objective,"modelDigest":pin,"stateLabels":labels,
  "stateCount":states.len(),"observedTransitions":transitions,"crossStateTransitions":cross_state,"layoutStyle":style,"accent":accent,"compactActions":compact_actions,"stateActions":state_actions,
  "stateSpecificDirectEventControls":true,"historyPageSize":12,"allHistoryPersisted":true,"localSimulationOnly":true});
 let model_text=serde_json::to_string(model).map_err(|e|e.to_string())?;
 let plan_text=serde_json::to_string(&plan).map_err(|e|e.to_string())?;
 let machine=PROJECT_MACHINE.replace("@@MODEL_DIGEST@@",pin).replace("@@MODEL_EXPR@@",&java_hex_expression(&model_text)).replace("@@PLAN_EXPR@@",&java_hex_expression(&plan_text));
 let application_id=format!("com.asterion.generated.protocol.p{}",product_digest.get(..12).ok_or("E_INTEGRITY: project digest extent")?);
 let label=title.replace('\\',"\\\\").replace('\'',"\\'").replace('"',"\\\"").replace('\n',"\\n");
 let strings=format!(r#"<?xml version="1.0" encoding="utf-8"?><resources><string name="app_name" formatted="false">{}</string></resources>"#,xml_text(&label));
 let manifest=format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{}" android:versionCode="1" android:versionName="1.0"><uses-sdk android:minSdkVersion="29" android:targetSdkVersion="37"/><application android:label="@string/app_name" android:allowBackup="false" android:theme="@android:style/Theme.Material.Light.NoActionBar"><activity android:name="com.asterion.generated.protocol.MainActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity></application></manifest>"#,application_id);
 let mut files=vec![
  project_file("android/src/com/asterion/generated/protocol/Protocol.java",machine),
  project_file("android/src/com/asterion/generated/protocol/MainActivity.java",PROJECT_ACTIVITY.into()),
  project_file("android/AndroidManifest.xml",manifest),project_file("android/res/values/strings.xml",strings),
  project_file("web/index.html",PROJECT_HTML.into()),project_file("web/style.css",PROJECT_CSS.into()),project_file("web/app.mjs",PROJECT_APP.into()),
  project_file("web/model.json",model_text),project_file("web/project.json",plan_text)];
 for f in source_backends(model)?{let path=f["path"].as_str().ok_or("E_INVARIANT: original source backend path")?;let source=f["source"].as_str().ok_or("E_INVARIANT: original source backend")?;
  files.push(project_file(&format!("web/{path}"),source.to_owned()));}
 let result=json!({"schema":"asterion.control.inferred-protocol-project-source/1","state":"native-project-source-proposed","complete":true,"objectiveComplete":false,
  "sourceModelDigest":pin,"originalTraceDigest":prior["originalTraceDigest"],"originalObjective":objective,"applicationId":application_id,"projectDigest":product_digest,
  "interfacePlan":plan,"generatedFiles":files,"independentlyInferredMechanismReused":true,"manualGenericInfrastructure":"pure state-machine code compiler; transactional SQLite journal; asynchronous local Android activity; browser workspace",
  "actualCompilationEstablished":false,"actualUserFacingQualityEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"androidDeviceExecuted":false,"generalEngineeringQualified":false});
 let need=resident_bytes(&result)?.saturating_mul(3).saturating_add(1<<20);
 if need>memory{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}
/// Recompose the same inferred source project from an actual rendered
/// layout measurement. Pin every prior generated file and original model;
/// the revision changes presentation, not any learned transition.
pub(super) fn project_revise(q:&Value,c:&AtomicBool)->Result<Value,String>{
 check(c)?;
 let prior=q.get("priorProject").ok_or("E_INPUT: prior inferred protocol project source")?;
 let evidence=q.get("renderEvidence").ok_or("E_INPUT: actual prior render evidence")?;
 let candidate=q.get("candidate").ok_or("E_INPUT: original protocol model candidate")?;
 if prior["schema"]!="asterion.control.inferred-protocol-project-source/1"||prior["projectDigest"]!=evidence["projectDigest"]||
  prior["sourceModelDigest"]!=candidate["candidate"]["modelDigest"]||evidence["actualChromiumRendered"]!=true{
  return Err("E_REVISION: original protocol project or rendered model changed".into());
 }
 let files=prior["generatedFiles"].as_array().ok_or("E_REVISION: original generated project files")?;
 let pins=evidence["sourcePins"].as_object().ok_or("E_REVISION: exact rendered source pins required")?;
 if pins.len()!=files.len(){return Err("E_REVISION: rendered source extent changed".into());}
 for file in files{check(c)?;let path=file["path"].as_str().ok_or("E_REVISION: rendered source path")?;let source=file["source"].as_str().ok_or("E_REVISION: rendered source bytes")?;
  if file["sha256"]!=asterion_store::persistence::hash(source.as_bytes())||pins.get(path)!=Some(&file["sha256"]){return Err("E_REVISION: rendered project file changed".into());}
 }
 let mobile=&evidence["mobile"];
 let height=mobile["viewportHeight"].as_f64().filter(|v|v.is_finite()&&*v>0.).ok_or("E_EVIDENCE: actual rendered viewport")?;
 let panel=mobile["actionPanelHeight"].as_f64().filter(|v|v.is_finite()&&*v>0.).ok_or("E_EVIDENCE: actual relevant action panel")?;
 let overview=mobile["overviewTop"].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_EVIDENCE: actual state overview position")?;
 let compact=panel>height*0.65||overview>height;
 let mut reasons=vec![];
 if panel>height*0.65{reasons.push(json!({"observedProblem":"action list consumes most of mobile viewport","actualHeight":panel,"viewportHeight":height,"derivedCorrection":"compact direct-event grid with observed rejection grouping"}));}
 if overview>height{reasons.push(json!({"observedProblem":"state overview below initial viewport","actualTop":overview,"viewportHeight":height,"derivedCorrection":"reduce action surface height without dropping events"}));}
 let plan=&prior["interfacePlan"];
 let req=json!({"candidate":candidate,"title":plan["title"],"originalObjective":prior["originalObjective"],"grant":q["grant"]});
 let mut revised=project_with_layout(&req,c,compact)?;
 if revised["state"]!="native-project-source-proposed"{return Ok(revised);}
 if revised["sourceModelDigest"]!=prior["sourceModelDigest"]||revised["projectDigest"]!=prior["projectDigest"]{return Err("E_REVISION: original inferred mechanism changed".into());}
 revised["renderRevision"]=json!({"actualPriorRenderObserved":true,"renderEvidenceDigest":digest("control.protocol.project-render-evidence",evidence)?,"derivedCorrections":reasons,"priorLayoutStyle":plan["layoutStyle"],"compactActionsDerived":compact,"originalLearnedTransitionsChanged":false,"actualRevisedRenderObserved":false,"professionalInterfaceQualified":false});
 Ok(revised)
}
/// Pure single-event native replay for an inferred model. A model digest
/// binds its bytes, not any execution authority. No device action is issued.
pub(super) fn apply(q:&Value,c:&AtomicBool)->Result<Value,String>{
 check(c)?;
 let model=q.get("model").ok_or("E_INPUT: protocol model required")?;
 let event=q.get("event").ok_or("E_INPUT: protocol event required")?;
 let mem=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let need=resident_bytes(model)?.saturating_mul(4).saturating_add(resident_bytes(event)?.saturating_mul(2)).saturating_add(1<<20);
 if need>mem{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":need}}));}
 if q["modelDigest"]!=digest("control.protocol.model",model)?{return Err("E_INTEGRITY: inferred protocol model digest".into());}
 let rows=model["states"].as_array().filter(|a|!a.is_empty()).ok_or("E_INPUT: protocol states required")?;
 if model["initialState"]!=0{return Err("E_INVARIANT: protocol initial state".into());}
 let at=q["protocolState"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|&n|n<rows.len()).ok_or("E_INPUT: unknown protocol state")?;
 let requested=if shared_exact_json(event){Some(key(event)?)}else{None};
 let mut matched=None;
 for (i,row) in rows.iter().enumerate(){
  check(c)?;
  if row["state"]!=i{return Err("E_INVARIANT: protocol state identity".into());}
  let mut seen=BTreeSet::new();
  for t in row["transitions"].as_array().ok_or("E_INVARIANT: protocol transitions")?{
   let trigger=t.get("event").ok_or("E_INVARIANT: protocol transition event")?;
   let output=t.get("output").ok_or("E_INVARIANT: protocol transition output")?;
   if !shared_exact_json(trigger)||!shared_exact_json(output){return Err("E_INVARIANT: protocol exact JSON domain".into());}
   let next=t["nextState"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|&n|n<rows.len()).ok_or("E_INVARIANT: protocol transition destination")?;
   let trigger=key(trigger)?;
   if !seen.insert(trigger.clone()){return Err("E_INVARIANT: nondeterministic protocol transition".into());}
   if i==at&&Some(&trigger)==requested.as_ref(){matched=Some((next,output));}
  }
 }
 Ok(match matched{
  Some((next,output))=>json!({"schema":"asterion.control.owned-protocol-transition/1","state":"observed-transition","complete":true,"objectiveComplete":true,"protocolState":next,"output":output,"known":true,"externalEffectsAuthorized":false}),
  None=>json!({"schema":"asterion.control.owned-protocol-transition/1","state":"unresolved-event","complete":true,"objectiveComplete":false,"blockKind":"unobserved-event","protocolState":at,"known":false,"externalEffectsAuthorized":false})
 })
}
/// Form original behavioral questions from the current inferred state
/// graph. Expected outputs are intentionally absent: an independently
/// observed source must answer before any generated question becomes fit.
pub(super) fn probe(q:&Value,c:&AtomicBool)->Result<Value,String>{
 check(c)?;
 let model=q.get("model").ok_or("E_INPUT: protocol model required")?;
 let model_digest=q["modelDigest"].as_str().ok_or("E_INPUT: protocol model digest")?;
 let depth=q["eventSequenceDepth"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|&n|n>0).ok_or("E_INPUT: positive protocol probe sequence depth")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let initial_need=resident_bytes(model)?.saturating_mul(6).saturating_add((depth as u64).saturating_mul(64)).saturating_add(1<<20);
 if memory<initial_need{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":initial_need},"probes":[]}));}
 let validation=apply(&json!({"model":model,"modelDigest":model_digest,"protocolState":0,"event":null,"grant":{"memoryBytes":memory}}),c)?;
 if validation["state"]=="suspended"{return Ok(validation);}
 let rows=model["states"].as_array().ok_or("E_INVARIANT: protocol probe states")?;
 let mut alphabet=BTreeMap::new();
 for row in rows{for t in row["transitions"].as_array().unwrap(){alphabet.insert(key(&t["event"])?,t["event"].clone());}}
 if alphabet.is_empty(){return Err("E_EVIDENCE: original protocol event vocabulary is empty".into());}
 let alphabet=alphabet.into_values().collect::<Vec<_>>();
 // Shortest admitted event path to each inferred state.
 let mut parents=vec![None;rows.len()];let mut visited=BTreeSet::from([0usize]);let mut order=Vec::new();let mut queue=VecDeque::from([0usize]);
 while let Some(at)=queue.pop_front(){check(c)?;order.push(at);
  for t in rows[at]["transitions"].as_array().unwrap(){
   let next=t["nextState"].as_u64().unwrap()as usize;
   if visited.insert(next){parents[next]=Some((at,t["event"].clone()));queue.push_back(next);}
  }
 }
 if order.len()!=rows.len(){return Err("E_INVARIANT: inaccessible learned state".into());}
 let binding=digest("control.protocol.probe-input",&json!({"modelDigest":model_digest,"eventSequenceDepth":depth}))?;
 let (mut at,mut digits)=if let Some(cp)=q.get("checkpoint"){
  if cp["digest"]!=digest("control.protocol.probe-cursor",&cp["state"])?||cp["state"]["binding"]!=binding{return Err("E_REVISION: original protocol probe cursor".into());}
  let at=cp["state"]["at"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|&n|n<=order.len()).ok_or("E_REVISION: protocol probe state cursor")?;
  let digits:Vec<usize>=serde_json::from_value(cp["state"]["digits"].clone()).map_err(|e|e.to_string())?;
  if digits.len()!=depth||digits.iter().any(|&i|i>=alphabet.len()){return Err("E_REVISION: protocol probe event cursor".into());}(at,digits)
 }else{(0,vec![0;depth])};
 let grant=q["grant"]["steps"].as_u64().unwrap_or(4096);
 let mut generated=Vec::new();let mut used_memory=initial_need;
 let mut blocker=None;
 while at<order.len()&&(generated.len()as u64)<grant{
  check(c)?;
  let state=order[at];let mut events=Vec::new();let mut current=state;
  while current!=0{let (parent,event)=parents[current].as_ref().ok_or("E_INVARIANT: protocol probe path")?;events.push(event.clone());current=*parent;}
  events.reverse();
  events.extend(digits.iter().map(|&i|alphabet[i].clone()));
  let id=digest("control.protocol.behavior-probe",&json!(events))?;
  let proposed=json!({"id":id,"events":events,"inferredAccessState":state,"originalObservationRequired":true,"independentEvaluationEstablished":false});
  let need=resident_bytes(&proposed)?.saturating_mul(3);
  if used_memory.saturating_add(need)>memory{blocker=Some(json!({"kind":"memory","minimumMemoryBytes":used_memory.saturating_add(need)}));break;}
  used_memory=used_memory.saturating_add(need);generated.push(proposed);
  let mut carry=true;for digit in digits.iter_mut().rev(){*digit+=1;if *digit<alphabet.len(){carry=false;break;}*digit=0;}
  if carry{at+=1;}
 }
 let complete=at==order.len();
 let cursor=json!({"binding":binding,"at":at,"digits":digits});
 Ok(json!({"schema":"asterion.control.owned-protocol-behavior-probes/1","state":if complete{"generated"}else{"suspended"},"complete":complete,"objectiveComplete":complete,
  "probes":generated,"allEnrolledEvents":alphabet.len(),"inferredReachableStates":order.len(),"eventSequenceDepth":depth,
  "candidateModelDigest":model_digest,"candidateOutputsSupplied":false,"originalObservationRequired":true,"independentEvaluationEstablished":false,
  "checkpoint":if complete{Value::Null}else{json!({"state":cursor,"digest":digest("control.protocol.probe-cursor",&cursor)?})},
  "blocker":if complete{Value::Null}else{blocker.unwrap_or(json!({"kind":"work"}))},"externalEffectsAuthorized":false}))
}
/// Learn from a new original observation without treating a self-authored
/// expected output as independent evidence. The prior source and candidate
/// must both be pinned; replay the prior fit before changing the hypothesis.
pub(super) fn refine(q:&Value,c:&AtomicBool)->Result<Value,String>{
 check(c)?;
 let prior=q.get("prior").ok_or("E_INPUT: prior inferred protocol candidate")?;
 let old=q["priorTraces"].as_array().filter(|x|!x.is_empty()).ok_or("E_EVIDENCE: prior original protocol traces")?;
 let new=q["newTraces"].as_array().filter(|x|!x.is_empty()).ok_or("E_EVIDENCE: new original protocol traces")?;
 let mem=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let need=resident_bytes(&q["priorTraces"])?.saturating_add(resident_bytes(&q["newTraces"])?).saturating_mul(4).saturating_add(resident_bytes(prior)?.saturating_mul(3)).saturating_add(1<<20);
 if need>mem{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":need}}));}
 if prior["schema"]!=SCHEMA||prior["state"]!="candidate"||prior["originalTraceDigest"]!=digest("control.protocol.original-traces",&q["priorTraces"])?||
  prior["candidate"]["modelDigest"]!=digest("control.protocol.model",&prior["candidate"]["model"])?{return Err("E_REVISION: prior original protocol evidence changed".into());}
 let mut mismatches=Vec::new();let mut seen=BTreeSet::new();
 for (is_new,rows) in [(false,old),(true,new)]{
  for row in rows{
   let id=row["id"].as_str().filter(|x|!x.is_empty()).ok_or("E_EVIDENCE: original protocol trace identity")?;
   if row["partition"]!="fit"||!seen.insert(id.to_owned()){return Err("E_EVIDENCE: duplicate or non-fit protocol refinement trace".into());}
   let mut state=json!(0);
   for (index,step) in row["steps"].as_array().ok_or("E_EVIDENCE: protocol refinement trace events")?.iter().enumerate(){
    check(c)?;
    let result=apply(&json!({"model":prior["candidate"]["model"],"modelDigest":prior["candidate"]["modelDigest"],"protocolState":state,"event":step["event"],"grant":{"memoryBytes":mem}}),c)?;
    if result["state"]=="suspended"{return Ok(result);}
    let agrees=result["known"]==true&&result["output"]==step["output"];
    if !agrees{
     if !is_new{return Err("E_EVIDENCE: retained prior protocol failed its own original source".into());}
     mismatches.push(json!({"traceId":id,"stepIndex":index,"priorEventKnown":result["known"],"originalObservedOutput":step["output"],"priorOutput":result["output"]}));
     // Once prior behavior diverges, subsequent prior states may have
     // no original meaning. Keep only the first counterexample per trace.
     break;
    }
    state=result["protocolState"].clone();
   }
  }
 }
 let mut combined=old.clone();combined.extend(new.iter().cloned());
 let mut request=json!({"traces":combined,"grant":q["grant"]});
 if let Some(cp)=q.get("checkpoint"){request["checkpoint"]=cp.clone();}
 let mut result=infer(&request,c)?;
 if result["state"]=="candidate"{
  result["refinement"]=json!({"priorModelDigest":prior["candidate"]["modelDigest"],"priorTraceDigest":prior["originalTraceDigest"],"newTraceDigest":digest("control.protocol.original-refinement-traces",&q["newTraces"])?,
   "retainedOriginalTraces":old.len(),"newOriginalTraces":new.len(),"observedPriorCounterexamples":mismatches,"priorSourceReplayed":true,"modelChanged":result["candidate"]["modelDigest"]!=prior["candidate"]["modelDigest"],"independentAssessmentEstablished":false});
 }
 Ok(result)
}
#[cfg(test)]
mod tests{
 use super::*;
 fn trace(id:&str,steps:&[(&str,&str)])->Value{json!({"id":id,"partition":"fit","steps":steps.iter().map(|(e,o)|json!({"event":e,"output":o})).collect::<Vec<_>>()})}
 #[test]fn new_original_counterexample_splits_prior_inferred_state(){
  let c=AtomicBool::new(false);
  let old=json!([trace("one",&[("start","run"),("stop","idle")]),trace("two",&[("stop","idle"),("start","run")])]);
  let prior=infer(&json!({"traces":old}),&c).unwrap();
  assert_eq!(prior["candidate"]["inferredStates"],1);
  let mut request=json!({"model":prior["candidate"]["model"],"modelDigest":prior["candidate"]["modelDigest"],"eventSequenceDepth":2,"grant":{"steps":2}});
  let mut count=0;loop{let generated=probe(&request,&c).unwrap();
   count+=generated["probes"].as_array().unwrap().len();assert_eq!(generated["candidateOutputsSupplied"],false);
   if generated["state"]=="generated"{break;}request["checkpoint"]=generated["checkpoint"].clone();}
  assert_eq!(count,4);
  let new=json!([trace("three",&[("start","run"),("start","busy"),("stop","idle"),("start","run")])]);
  let refined=refine(&json!({"prior":prior,"priorTraces":old,"newTraces":new}),&c).unwrap();
  assert_eq!(refined["candidate"]["inferredStates"],2);assert_eq!(refined["refinement"]["modelChanged"],true);
  assert_eq!(refined["refinement"]["observedPriorCounterexamples"][0]["stepIndex"],1);
  assert_eq!(refined["refinement"]["priorSourceReplayed"],true);
 }
 #[test]fn learns_repeated_event_protocol_and_reports_conflict(){
  let c=AtomicBool::new(false);
  let rows=json!([trace("one",&[("start","run"),("start","busy"),("stop","idle"),("start","run")]),trace("two",&[("stop","idle"),("start","run"),("stop","idle")])]);
  let mut q=json!({"traces":rows,"grant":{"steps":1,"memoryBytes":64<<20}});
  let mut r=infer(&q,&c).unwrap();
  assert_eq!(r["state"],"suspended");
  while r["state"]=="suspended"{q["checkpoint"]=r["checkpoint"].clone();r=infer(&q,&c).unwrap();}
  assert_eq!(r["state"],"candidate");assert_eq!(r["candidate"]["inferredStates"],2);assert_eq!(r["originalObservedTransitionsReplayed"],true);
  let compiled=project(&json!({"candidate":r,"title":"Observed status app","originalObjective":"A local stateful workflow."}),&c).unwrap();
  assert_eq!(compiled["state"],"native-project-source-proposed");assert_eq!(compiled["interfacePlan"]["stateCount"],2);
  assert_eq!(compiled["interfacePlan"]["stateSpecificDirectEventControls"],true);assert_eq!(compiled["externalEffectsAuthorized"],false);
  let files=compiled["generatedFiles"].as_array().unwrap();assert_eq!(files.len(),11);
  let java=files.iter().find(|f|f["path"]=="android/src/com/asterion/generated/protocol/Protocol.java").unwrap()["source"].as_str().unwrap();
  assert!(!java.contains("@@MODEL_EXPR@@")&&!java.contains("@@PLAN_EXPR@@"));
  let pins=files.iter().map(|f|(f["path"].as_str().unwrap().to_owned(),f["sha256"].clone())).collect::<BTreeMap<_,_>>();
  let revised=project_revise(&json!({"priorProject":compiled,"candidate":r,"renderEvidence":{"projectDigest":compiled["projectDigest"],"actualChromiumRendered":true,"sourcePins":pins,"mobile":{"viewportHeight":800,"actionPanelHeight":700,"overviewTop":950}}}),&c).unwrap();
  assert_eq!(revised["interfacePlan"]["compactActions"],true);
  assert_eq!(revised["renderRevision"]["originalLearnedTransitionsChanged"],false);
  assert_eq!(revised["sourceModelDigest"],compiled["sourceModelDigest"]);
  assert_eq!(revised["renderRevision"]["actualRevisedRenderObserved"],false);
  let large=java_hex_expression(&"x".repeat(20_000));assert!(large.matches("\",\"").count()>=2);
  let mut step=json!({"model":r["candidate"]["model"],"modelDigest":r["candidate"]["modelDigest"],"protocolState":0,"event":"start"});
  let next=apply(&step,&c).unwrap();assert_eq!(next["output"],"run");
  step["protocolState"]=next["protocolState"].clone();step["event"]=json!("start");
  assert_eq!(apply(&step,&c).unwrap()["output"],"busy");
  step["event"]=json!("unknown");let unresolved=apply(&step,&c).unwrap();
  assert_eq!(unresolved["known"],false);assert_eq!(unresolved["protocolState"],next["protocolState"]);
  step["modelDigest"]=json!("arbitrary");assert!(apply(&step,&c).is_err());
  q=json!({"traces":[trace("one",&[("start","run")]),trace("bad",&[("start","other")])]});
  assert!(infer(&q,&c).unwrap_err().contains("conflicting outputs"));
  let bad=json!({"traces":[{"id":"unsafe","partition":"fit","steps":[{"event":9007199254740992u64,"output":true}]}]});
  assert!(infer(&bad,&c).unwrap_err().contains("exact common JSON"));
 }
}
