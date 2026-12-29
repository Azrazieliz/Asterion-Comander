//! Ordinary source-grounded transfer of native acquired process models.
//! A retained WP09 transition is an executable hypothesis on current
//! observations, not an action, historical default, or verified cause.
//! Original role mappings and complete current observed transition
//! comparisons precede any conditional missing-state prediction.
use super::*;
use crate::cognition::{continuation,native_skill};
const FIELD:&str="ordinary-native-source-process-transfer/1";
fn sha(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn raw_hash(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: current original process transfer".into())}else{Ok(())}}
fn ext(v:&impl serde::Serialize)->Result<u64,String>{super::serialized_extent(v)}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn leaf(p:&str)->String{p.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn words(s:&str)->BTreeSet<String>{super::principle_proof_plans::words(s)}
fn cell<'a>(v:&'a Value,p:&str)->Option<&'a Value>{v.pointer(p).filter(|x|!x.is_null())}
fn overlap(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|s|s.starts_with('/'))||b.strip_prefix(a).is_some_and(|s|s.starts_with('/'))}
fn accepted(v:&Value,shape:&Value)->bool{native_skill::validate_observed_value(v,shape,"ordinary-original-source-transition-role").is_ok()}
fn path_fields(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();let mut queue=vec![(String::new(),v)];while let Some((p,node))=queue.pop(){if !p.is_empty()&&!node.is_null(){out.insert(p.clone());}if let Some(row)=node.as_object(){for(k,v)in row{queue.push((format!("{p}/{}",esc(k)),v));}}}out}
fn shape_fields(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::from([String::new()]);let mut todo=vec![(String::new(),v)];while let Some((p,s))=todo.pop(){if let Some(fields)=s["fields"].as_object(){for(k,v)in fields{let next=format!("{p}/{}",esc(k));out.insert(next.clone());todo.push((next,v));}}}out}
fn role_requested(s:&Interaction,path:&str)->bool{let expected=words(&leaf(path));!expected.is_empty()&&(expected.is_subset(&words(&s.text))||s.meaning["act"]=="query"&&s.meaning["atoms"].as_array().into_iter().flatten().filter_map(|a|a["predicate"].as_str()).any(|p|words(p)==expected))}
fn mentioned(s:&Interaction,v:&Value)->bool{let mut queue=vec![v];while let Some(v)=queue.pop(){match v{Value::Object(o)=>queue.extend(o.values()),Value::Array(a)=>queue.extend(a),_=>{if super::principle_proof_plans::exact_value(&s.text,v)||s.meaning["act"]=="query"&&s.meaning["atoms"].as_array().into_iter().flatten().flat_map(|x|x["arguments"].as_array().into_iter().flatten()).any(|a|a==v){return true;}}}}false}
fn exact_question(s:&Interaction,objective:&str,root:&str,analysis:Option<&Value>)->bool{
 if root!=s.source||objective!=s.text||!s.objective_analysis_authorized||s.executive.is_none(){return false;}let Some(a)=analysis else{return false;};let contract=&a["sourceObligationContract"];if control_language_structure::discourse::requested_content_clauses(contract).len()!=1||a["constraintClauses"].as_array().is_some_and(|q|!q.is_empty())||contract["candidateObligations"].as_array().into_iter().flatten().any(|r|r["directiveMorphology"]==true||r["negativeDirectiveSignal"]==true){return false;}
 if s.meaning["act"]=="query"{return s.meaning["atoms"].as_array().is_some_and(|a|a.len()==1)&&s.meaning["excludedBinding"].is_null()&&s.meaning["sourceTypedAnswerConstraint"].is_null()&&s.meaning["sourceTypedAnswerConstraints"].is_null();}
 objective.trim_end().ends_with('?')||a["structure"]["tokens"].as_array().into_iter().flatten().any(|t|t["tag"].as_str().is_some_and(|s|s.contains("PronType=Int")||s.contains("Mood=Int")))
}
struct Donor<'a>{name:String,cap:&'a Value,proof:&'a Value,stage:&'a Value,source:&'a Value,roots:BTreeSet<String>,pins:BTreeSet<String>,old_inputs:BTreeSet<String>}
fn donors<'a>(s:&'a Interaction)->Result<Vec<Donor<'a>>,String>{
 let cat=&s.project_competence_catalog;let mut out=Vec::new();for(name,cap)in cat["capsules"].as_object().into_iter().flatten(){
  if !name.starts_with("project:"){continue;}let b=&cap["body"];let proof=&b["originalObservedTransitionInterface"];if proof["body"]["actualIndependentOriginalTransitionsPassed"]!=true||proof["body"]["freshDestinationSequenceOutcomeEstablished"]!=false||proof["body"]["externalEffectsAuthorized"]!=false{continue;}native_skill::validate_capsule(cap)?;
  let Some([stage])=b["stages"].as_array().map(Vec::as_slice)else{continue;};let Some(source)=cat["capsulePins"].as_array().into_iter().flatten().find(|r|r["artifactDigest"]==cap["digest"])else{continue;};
  let roots=strings(&source["sourceDependencies"]);let pins=strings(&b["originalSourceContentPins"]);if roots.is_empty()||pins.is_empty(){continue;}
  let mut old_inputs=native_skill::known_independent_graph_input_pins(cap)?;for row in stage["sourceExamples"].as_array().into_iter().flatten(){old_inputs.insert(native_skill::whole_input_witness_digest(&json!({"step1":row["input"]}))?);}
  out.push(Donor{name:name.clone(),cap,proof,stage,source,roots,pins,old_inputs});
 }Ok(out)
}
pub(super) fn applicable(s:&Interaction,objective:&str,root:&str,analysis:Option<&Value>,obs:&Value)->bool{
 exact_question(s,objective,root,analysis)&&obs.as_array().is_some_and(|rows|!rows.is_empty())&&s.project_competence_catalog["capsules"].as_object().is_some_and(|m|m.values().any(|c|c["body"]["originalObservedTransitionInterface"]["body"]["actualIndependentOriginalTransitionsPassed"]==true))
}
struct Table{origin:usize,path:String,rows:Vec<Value>,roots:BTreeSet<String>,pins:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]
struct Mapping{before:String,event:String,after:String,context:Option<String>,chain:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Job{source:usize,donor:usize,options:Vec<Vec<String>>,ordered_required:bool}
struct Inventory<'a>{donors:Vec<Donor<'a>>,tables:Vec<Table>,jobs:Vec<Job>,identity:String,extent:u64}
fn role_options(rows:&[Value],fields:&BTreeSet<String>,shape:&Value,min:usize)->Vec<String>{
 fields.iter().filter(|p|{let values=rows.iter().filter_map(|r|cell(r,p)).collect::<Vec<_>>();values.len()>=min&&values.iter().all(|v|accepted(v,shape))}).cloned().collect()
}
/// For an output role, partial record cells may be present. Only complete
/// observed outputs calibrate a model; partial components still constrain
/// the prediction independently, never supply invented missing values.
fn output_options(rows:&[Value],fields:&BTreeSet<String>,shape:&Value)->Vec<String>{
 fields.iter().filter(|p|rows.iter().filter_map(|r|cell(r,p)).filter(|v|accepted(v,shape)).take(2).count()==2&&rows.iter().filter_map(|r|cell(r,p)).all(|v|accepted(v,shape)||v.is_object()&&shape["kind"]=="record")).cloned().collect()
}
fn inventory<'a>(s:&'a Interaction,obs:&Value,memory:u64,c:&AtomicBool)->Result<Inventory<'a>,String>{
 let donors=donors(s)?;let mut tables=Vec::new();let mut jobs=Vec::new();let mut resident=0u64;for(origin,original)in obs.as_array().into_iter().flatten().enumerate(){stop(c)?;if original["originalSourceSelected"]!=true||original["providerReportedOnly"]==true||original["externalEffectsAuthorized"]!=false{continue;}
  let(Some(id),Some(raw),Some(pin),Some(_scope))=(original["sourceId"].as_str(),original["sourceJson"].as_str(),original["sourceSha256"].as_str(),original["sourceScopeDigest"].as_str())else{continue;};if raw_hash(raw)!=pin{continue;}let mut pins=strings(&original["originalIndependentWitnessSha256s"]);pins.insert(pin.into());let roots=BTreeSet::from([id.to_owned()]);
  let possible=donors.iter().enumerate().filter(|(_,d)|d.roots.is_disjoint(&roots)&&d.pins.is_disjoint(&pins)).collect::<Vec<_>>();if possible.is_empty(){continue;}
  let Ok(doc)=serde_json::from_str::<Value>(raw)else{continue;};let mut todo=vec![(String::new(),&doc)];
  while let Some((path,node))=todo.pop(){stop(c)?;if let Some(rows)=node.as_array(){
   let selected=original.get("selectedPointers").is_none_or(|v|v.as_array().is_some_and(|a|a.iter().filter_map(Value::as_str).any(|p|path==p||path.strip_prefix(p).is_some_and(|x|x.starts_with('/')))));
   if selected&&rows.len()>=3&&rows.iter().all(Value::is_object){
    let fields=rows.iter().flat_map(path_fields).collect::<BTreeSet<_>>();let source=tables.len();let start=jobs.len();
    for(donor_at,d)in &possible{
     let r=&d.proof["body"]["roles"];let before=role_options(rows,&fields,&r["stateInputShape"],2);let event=role_options(rows,&fields,&r["orderedElementInputShape"],2).into_iter().filter(|p|rows.iter().filter_map(|row|cell(row,p)).any(|v|mentioned(s,v))).collect::<Vec<_>>();let after=output_options(rows,&fields,&r["stateOutputShape"]).into_iter().filter(|p|shape_fields(&r["stateOutputShape"]).iter().any(|part|role_requested(s,&format!("{p}{part}")))).collect::<Vec<_>>();
     let context=if r["unchangedContextInputPath"].is_string(){role_options(rows,&fields,&d.stage["inputShape"]["fields"]["context"],2)}else{vec![String::new()]};
     let options=vec![before,event,after,context];if options.iter().any(Vec::is_empty){continue;}
     let job=Job{source,donor:*donor_at,options,ordered_required:r["sequenceIndexInputPath"].is_string()||r["precedingSequenceInputPath"].is_string()};resident=resident.saturating_add(ext(&job)?.saturating_mul(2));jobs.push(job);
    }
    if jobs.len()>start{resident=resident.saturating_add(ext(rows)?.saturating_mul(2));if resident>memory{return Err("E_RESOURCE: native current process role inventory".into());}tables.push(Table{origin,path:path.clone(),rows:rows.clone(),roots:roots.clone(),pins:pins.clone()});}
   }
   for(i,v)in rows.iter().enumerate().rev(){if v.is_array()||v.is_object(){todo.push((format!("{path}/{i}"),v));}}
  }else if let Some(fields)=node.as_object(){for(k,v)in fields{if v.is_array()||v.is_object(){todo.push((format!("{path}/{}",esc(k)),v));}}}
  }
 }
 let identity=sha(&json!([s.source,raw_hash(&s.text),s.meaning,donors.iter().map(|d|json!([d.name,d.cap["digest"],d.source])).collect::<Vec<_>>(),tables.iter().map(|t|json!([t.origin,t.path,t.pins])).collect::<Vec<_>>(),jobs]));
 Ok(Inventory{donors,tables,jobs,identity,extent:resident})
}
fn mapping(job:&Job,indices:&[usize],chain:bool)->Option<Mapping>{
 let p=job.options.iter().zip(indices).map(|(opts,i)|opts.get(*i).cloned()).collect::<Option<Vec<_>>>()?;let [before,event,after,context]=p.as_slice()else{return None;};
 let actual=p.iter().filter(|p|!p.is_empty()).collect::<Vec<_>>();if actual.iter().enumerate().any(|(i,a)|actual.iter().skip(i+1).any(|b|overlap(a,b))){return None;}if job.ordered_required&&!chain{return None;}
 Some(Mapping{before:before.clone(),event:event.clone(),after:after.clone(),context:(!context.is_empty()).then(||context.clone()),chain})
}
fn observed_adjacency(table:&Table,m:&Mapping)->Option<Vec<Value>>{
 let mut witnesses=Vec::new();let mut distinct=BTreeSet::new();for(i,pair)in table.rows.windows(2).enumerate(){if let(Some(a),Some(b))=(cell(&pair[0],&m.after),cell(&pair[1],&m.before)){if a!=b{return None;}distinct.insert(sha(a));witnesses.push(json!({"actualOriginalPriorRowOrdinal":i,"actualOriginalLaterRowOrdinal":i+1,"actualOriginalSharedStateDigest":sha(a)}));}}
 (witnesses.len()>=2&&distinct.len()>=2).then_some(witnesses)
}
fn shape_component<'a>(mut shape:&'a Value,path:&str)->Option<&'a Value>{if path.is_empty(){return Some(shape);}for step in path.strip_prefix('/')?.split('/'){let name=step.replace("~1","/").replace("~0","~");shape=shape["fields"].get(&name)?;}Some(shape)}
fn missing_target(row:&Value,output:&str,part:&str,shape:&Value)->bool{
 let path=format!("{output}{part}");match row.pointer(&path){None=>true,Some(v)if v.is_null()=>shape_component(shape,part).is_some_and(|s|!accepted(v,s)),_=>false}
}
fn local_targets(s:&Interaction,table:&Table,m:&Mapping,d:&Donor<'_>)->BTreeMap<usize,Vec<String>>{
 let paths=shape_fields(&d.proof["body"]["roles"]["stateOutputShape"]);let mut result=BTreeMap::new();for(i,row)in table.rows.iter().enumerate(){
  let Some(event)=cell(row,&m.event)else{continue;};if !mentioned(s,event){continue;}
  let mut components=paths.iter().filter(|p|role_requested(s,&format!("{}{}",m.after,p))&&missing_target(row,&m.after,p,&d.proof["body"]["roles"]["stateOutputShape"])).cloned().collect::<Vec<_>>();if components.iter().any(|p|!p.is_empty()){components.retain(|p|!p.is_empty());}
  if !components.is_empty(){result.insert(i,components);}
 }result
}
#[derive(Clone,Serialize,Deserialize)]
struct Trial{job:usize,mapping:Mapping,targets:BTreeMap<usize,Vec<String>>,adjacency:Vec<Value>,at:usize,previous:Option<Value>,vm:Value,comparisons:Vec<Value>,predictions:Vec<Value>,inputs:BTreeSet<String>,outcomes:BTreeSet<String>,context_value:Option<Value>,steps:Vec<Value>}
#[derive(Serialize,Deserialize)]
struct Cursor{scope:String,basis:String,job:usize,indices:Vec<usize>,chain:bool,trial:Option<Trial>,results:Vec<Value>,rejected:Vec<Value>,compared:usize,complete:bool}
fn next(s:&mut Cursor,inv:&Inventory<'_>)->Option<(usize,Option<Mapping>)>{
 if let Some(job)=inv.jobs.get(s.job){if s.indices.is_empty(){s.indices=vec![0;job.options.len()];s.chain=job.ordered_required;}
  let at=s.job;let result=mapping(job,&s.indices,s.chain);if !s.chain{ s.chain=true;}else{ s.chain=job.ordered_required;let mut carried=true;for i in (0..s.indices.len()).rev(){s.indices[i]+=1;if s.indices[i]<job.options[i].len(){carried=false;break;}s.indices[i]=0;}if carried{s.job+=1;s.indices.clear();}}
  return Some((at,result));
 }s.complete=true;None
}
fn partial_matches(observed:&Value,predicted:&Value)->bool{if observed.is_null(){return true;}if let Some(o)=observed.as_object(){return predicted.as_object().is_some_and(|p|o.iter().all(|(k,v)|v.is_null()||p.get(k).is_some_and(|x|partial_matches(v,x))));}observed==predicted}
enum Progress{Continue,Rejected(Value),Complete(Vec<Value>),Pending(Value)}
fn step(s:&Interaction,t:&mut Trial,inv:&Inventory<'_>,obs:&Value,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Progress,String>{
 stop(c)?;let job=inv.jobs.get(t.job).ok_or("E_INTEGRITY: current native process model trial job")?;let table=&inv.tables[job.source];if t.at>table.rows.len(){return Err("E_INTEGRITY: current native process row frontier".into());}let d=&inv.donors[job.donor];let original=&obs[table.origin];let roles=&d.proof["body"]["roles"];
 if t.at==table.rows.len(){
  if t.comparisons.len()<2||t.inputs.len()<2||t.outcomes.len()<2{return Ok(Progress::Rejected(json!({"reason":"insufficient-distinct-current-original-transition-observations"})));}
  let body=json!({"schema":"asterion.control.ordinary-current-native-process-transfer/1","actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":raw_hash(&s.text),"actualCurrentOriginalSourceId":original["sourceId"],"actualCurrentOriginalSourceSha256":original["sourceSha256"],"actualCurrentOriginalSourceScopeDigest":original["sourceScopeDigest"],"actualCurrentUpstreamOriginalSourcePins":table.pins,"actualCurrentCollectionPointer":table.path,"actualOriginalDonorCapsuleDigest":d.cap["digest"],"actualOriginalIndependentlyObservedTransitionInterface":d.proof,"actualExactHostRevalidatedOriginalProcessCapabilityPin":d.source,"actualCurrentTransitionRoleMapping":t.mapping,"actualCurrentOriginalOrderedStateContinuityWitnesses":t.adjacency,"actualCurrentObservedTransitionComparisons":t.comparisons,"actualActualNativeProcessSteps":t.steps,"actualDistinctCurrentCalibrationInputCount":t.inputs.len(),"actualDistinctCurrentObservedOutputCount":t.outcomes.len(),"actualOriginalSourceDependencies":d.roots.union(&table.roots).cloned().collect::<BTreeSet<_>>(),"actualOriginalDonorSourceContentPins":d.pins,"actualCurrentPredictionsUsingEarlierOrCurrentInputOnly":true,"actualCurrentSourceExcludedFromDonorAcquisition":true,"actualCurrentScopeConditionalApplicabilityEstablished":true,"actualNewIndependentQualificationEstablished":false,"actualWorldCausalEffectEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false});
  return Ok(Progress::Complete(t.predictions.iter().map(|prediction|{let mut b=body.clone();b["actualCurrentConditionalMissingOutcome"]=prediction.clone();json!({"body":b,"digest":sha(&b)})}).collect()));
 }
 if *work==0{return Ok(Progress::Pending(json!({"kind":"renewable-work-grant"})));}
 let row=&table.rows[t.at];let m=&t.mapping;let prior=cell(row,&m.before);let event=cell(row,&m.event);
 let state=if m.chain{if let(Some(previous),Some(current))=(&t.previous,prior){if previous!=current{return Ok(Progress::Rejected(json!({"reason":"current-observed-state-continuity-opposed","actualOriginalRowOrdinal":t.at})));}}prior.or(t.previous.as_ref())}else{prior};
 let(Some(state),Some(event))=(state,event)else{if m.chain{return Ok(Progress::Rejected(json!({"reason":"missing-original-ordered-process-input","actualOriginalRowOrdinal":t.at})));}t.at+=1;*work-=1;return Ok(Progress::Continue);};
 let mut input=json!({"state":state,"event":event});
 if let Some(path)=&m.context{let Some(context)=cell(row,path)else{return Ok(Progress::Rejected(json!({"reason":"missing-current-context"})));};if m.chain&&t.context_value.as_ref().is_some_and(|v|v!=context){return Ok(Progress::Rejected(json!({"reason":"original-unchanged-context-role-varies"})));}t.context_value=Some(context.clone());input["context"]=context.clone();}
 if roles["sequenceIndexInputPath"].is_string(){input["index"]=json!(t.at);}
 if roles["precedingSequenceInputPath"].is_string(){let Some(prefix)=table.rows[..t.at].iter().map(|r|cell(r,&m.event).cloned()).collect::<Option<Vec<_>>>()else{return Ok(Progress::Rejected(json!({"reason":"missing-actual-original-event-prefix"})));};input["prefix"]=json!(prefix);}
 if !accepted(&input,&d.stage["inputShape"]){return Ok(Progress::Rejected(json!({"reason":"typed-current-process-input-mismatch","actualOriginalRowOrdinal":t.at})));}
 let original_input=native_skill::whole_input_witness_digest(&json!({"step1":input}))?;if d.old_inputs.contains(&original_input){return Ok(Progress::Rejected(json!({"reason":"current-transition-input-was-already-in-original-donor-evidence","actualOriginalRowOrdinal":t.at})));}
 let input_digest=sha(&input);
 if t.vm.is_null(){t.vm=continuation::start(&d.stage["program"],&input)?;}else if t.vm["state"]["program"]!=d.stage["program"]||t.vm["state"]["input"]!=input{return Err("E_REVISION: retained current original process program or input changed".into());}
 let resident=inv.extent.saturating_add(ext(t)?.saturating_mul(2));if resident>=memory{return Ok(Progress::Pending(json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)})));}
 let run=continuation::resume(&t.vm,&json!({"steps":*work,"memoryBytes":memory-resident}),c)?;let used=run["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0);if used>*work{return Err("E_RESOURCE: original process transfer exceeded native reservation".into());}*work=work.saturating_sub(used.max(1));
 if run["state"]!="completed"{if run["state"]=="suspended"&&run["checkpoint"].is_object(){t.vm=run["checkpoint"].clone();return Ok(Progress::Pending(run["blocker"].clone()));}return Ok(Progress::Rejected(json!({"reason":"actual-native-process-candidate-execution-blocked","actualOriginalRowOrdinal":t.at,"actualNativeBlocker":run["blocker"]})));}
 let Some(result)=run["result"].get("state").filter(|v|accepted(v,&roles["stateOutputShape"]))else{return Ok(Progress::Rejected(json!({"reason":"native-process-output-role-mismatch"})));};
 let observed=cell(row,&m.after);if observed.is_some_and(|v|!partial_matches(v,result)){return Ok(Progress::Rejected(json!({"reason":"actual-current-observed-transition-counterevidence","actualOriginalRowOrdinal":t.at,"actualOriginalObservedStateDigest":observed.map(sha),"actualNativePredictedStateDigest":sha(result),"actualOriginalCandidateInputDigest":input_digest})));}
 if observed.is_some_and(|v|accepted(v,&roles["stateOutputShape"])){let actual=observed.unwrap();t.inputs.insert(input_digest.clone());t.outcomes.insert(sha(actual));t.comparisons.push(json!({"actualOriginalRowOrdinal":t.at,"actualOriginalInputDigest":input_digest,"actualOriginalObservedStateDigest":sha(actual),"actualNativePredictedStateDigest":sha(result),"actualOriginalObservedOutputMatched":actual==result}));}
 // A complete actual observed output is compared exactly, not merely
 // against a subset of source fields.
 if t.comparisons.last().is_some_and(|r|r["actualOriginalRowOrdinal"].as_u64()==Some(t.at as u64)&&r["actualOriginalObservedOutputMatched"]!=true){return Ok(Progress::Rejected(json!({"reason":"actual-full-current-transition-contrary-output"})));}
 let mut component_hashes=BTreeMap::new();if let Some(targets)=t.targets.get(&t.at){for component in targets{let value=if component.is_empty(){Some(result)}else{result.pointer(component)};if let Some(value)=value.filter(|v|!v.is_null()){let value_pin=sha(&json!({"value":value}));component_hashes.insert(component.clone(),value_pin.clone());t.predictions.push(json!({"actualTargetOriginalRowOrdinal":t.at,"actualOriginalMissingStateRolePointer":format!("{}{}",m.after,component),"conditionalInferredStateValue":value,"actualConditionalInferredStateValueSha256":value_pin,"actualCurrentBeforeStatePointer":if prior.is_some(){json!(format!("{}/{}{}",table.path,t.at,m.before))}else{Value::Null},"actualCurrentOriginalEventPointer":format!("{}/{}{}",table.path,t.at,m.event),"actualCurrentBeforeStateDerivedFromPreviousNativeTransition":prior.is_none(),"actualCurrentTargetComputationInputDigest":input_digest,"actualDirectRequestedStateObserved":false}));}}}
 t.steps.push(json!({"actualOriginalRowOrdinal":t.at,"actualCurrentStateInputDigest":sha(state),"actualCurrentOriginalEventDigest":sha(event),"actualCurrentProcessInputDigest":input_digest,"actualNativePredictedStateDigest":sha(result),"actualRequestedStateComponentHashes":component_hashes,"actualNativePureTransitionExecutionReceipt":run["receipt"],"actualCurrentBeforeStateObserved":prior.is_some(),"actualCurrentOutcomeStateObserved":observed.is_some()}));
 t.previous=Some(result.clone());t.vm=Value::Null;t.at+=1;Ok(Progress::Continue)
}
fn scope(s:&Interaction,obs:&Value)->String{sha(&json!([FIELD,s.source,raw_hash(&s.text),s.meaning,obs.as_array().into_iter().flatten().map(|o|json!([o["sourceId"],o["sourceSha256"],o["sourceScopeDigest"],o["selectedPointers"],o["originalIndependentWitnessSha256s"]])).collect::<Vec<_>>(),s.project_competence_catalog["capsulePins"],s.project_competence_catalog["capsules"].as_object().into_iter().flatten().map(|(n,c)|json!([n,c["digest"]])).collect::<Vec<_>>()]))}
fn sealed(cursor:&Cursor)->Value{let body=json!(cursor);json!({"digest":sha(&body),"body":body})}
pub(super) fn clear(s:&mut Interaction){super::objective_executive::retain_source_work(s,FIELD,None);}
fn pending(cursor:&Cursor,blocker:Value,memory:u64)->Result<(Value,Option<Value>),String>{
 let checkpoint=sealed(cursor);let resident=ext(&checkpoint)?.saturating_mul(2);let retained=resident<=memory;
 Ok((json!({"state":"pending","actualCurrentProcessSearchComplete":false,"actualCurrentSourceContinuationRetained":retained,"actualCurrentNativeProcessMappingHypothesesCompared":cursor.compared,"actualCurrentProcessResourceBlocker":if retained{blocker}else{json!({"kind":"memory","minimumMemoryBytes":resident})},"externalEffectsAuthorized":false}),retained.then_some(checkpoint)))
}
fn completed(cursor:&Cursor)->Value{
 let mut groups=BTreeMap::<String,BTreeMap<String,Value>>::new();for row in &cursor.results{let body=&row["body"];let p=&body["actualCurrentConditionalMissingOutcome"];
  let target=sha(&json!([body["actualCurrentOriginalSourceId"],body["actualCurrentOriginalSourceSha256"],body["actualCurrentCollectionPointer"],p["actualTargetOriginalRowOrdinal"],p["actualOriginalMissingStateRolePointer"]]));let value=sha(&p["conditionalInferredStateValue"]);groups.entry(target).or_default().insert(value,p["conditionalInferredStateValue"].clone());}
 json!({"state":if cursor.results.is_empty(){"no-supported-process-transfer"}else if groups.len()==1&&groups.values().all(|v|v.len()==1){"unique-conditional-outcome"}else{"competing-conditional-outcomes"},"actualCurrentProcessSearchComplete":true,"actualCurrentNativeProcessMappingHypothesesCompared":cursor.compared,"actualCurrentProcessOutcomeTargetCount":groups.len(),"actualCurrentProcessDistinctOutcomeCount":groups.values().map(BTreeMap::len).sum::<usize>(),"actualCurrentSourceProcessProofAlternatives":cursor.results,"actualRejectedCurrentProcessApplicabilityHypotheses":cursor.rejected,"actualNoCompetingCurrentTargetOrOutcomeDiscarded":true,"actualNewIndependentQualificationEstablished":false,"externalEffectsAuthorized":false})
}
pub(super) fn study(s:&mut Interaction,objective:&str,root:&str,analysis:Option<&Value>,obs:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if !applicable(s,objective,root,analysis,obs){return Ok(json!({"state":"not-applicable"}));}
 let scope=scope(s,obs);let prior=super::objective_executive::source_work(s,FIELD).filter(|v|v["body"]["scope"]==scope).cloned().unwrap_or(Value::Null);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let initial=grant["work"].as_u64().unwrap_or(0).min(grant["steps"].as_u64().unwrap_or(u64::MAX));let mut work=initial;
 let result=(||->Result<(Value,Option<Value>),String>{
  // Exact completed current choice can be reused without reconstructing
  // source tables or repeating observed process execution.
  if prior["digest"]==sha(&prior["body"])&&prior["body"]["complete"]==true{
   let cursor:Cursor=serde_json::from_value(prior["body"].clone()).map_err(|e|e.to_string())?;let result=completed(&cursor);let need=ext(&result)?.saturating_mul(2).saturating_add(ext(&prior)?.saturating_mul(2));if need>memory{return pending(&cursor,json!({"kind":"memory","minimumMemoryBytes":need}),memory);}return Ok((result,Some(prior.clone())));
  }
  let inv=match inventory(s,obs,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok((json!({"state":"pending","actualCurrentProcessSearchComplete":false,"actualCurrentProcessResourceBlocker":{"kind":"memory","actualMinimumHostMemoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_mul(2)},"externalEffectsAuthorized":false}),None)),Err(e)=>return Err(e)};
  let mut cursor=if prior.is_null(){Cursor{scope,basis:inv.identity.clone(),job:0,indices:vec![],chain:false,trial:None,results:vec![],rejected:vec![],compared:0,complete:false}}else{
   if prior["digest"]!=sha(&prior["body"]){return Err("E_INTEGRITY: current native process transfer checkpoint".into());}let state:Cursor=serde_json::from_value(prior["body"].clone()).map_err(|e|e.to_string())?;if state.basis!=inv.identity||state.job>inv.jobs.len()||!state.indices.is_empty()&&inv.jobs.get(state.job).is_none_or(|job|state.indices.len()!=job.options.len()||state.indices.iter().zip(&job.options).any(|(i,options)|*i>=options.len())){return Err("E_REVISION: exact original current process role inventory changed".into());}state
  };
  if inv.jobs.is_empty(){cursor.complete=true;}
  while !cursor.complete{
   stop(c)?;if work==0{return pending(&cursor,json!({"kind":"renewable-work-grant","minimumWork":1}),memory);}
   if inv.extent.saturating_add(ext(&cursor)?.saturating_mul(3))>memory{return pending(&cursor,json!({"kind":"memory","minimumMemoryBytes":inv.extent.saturating_add(ext(&cursor)?.saturating_mul(3))}),memory);}
   if let Some(mut t)=cursor.trial.take(){
    match step(s,&mut t,&inv,obs,&mut work,memory,c)?{
     Progress::Continue=>cursor.trial=Some(t),
     Progress::Pending(blocker)=>{cursor.trial=Some(t);return pending(&cursor,blocker,memory);},
     Progress::Rejected(reason)=>{let d=&inv.donors[inv.jobs[t.job].donor];let source=&inv.tables[inv.jobs[t.job].source];cursor.rejected.push(json!({"actualOriginalDonorCapsuleDigest":d.cap["digest"],"actualOriginalCurrentSourceObservationIndex":source.origin,"actualOriginalCurrentCollectionPointer":source.path,"actualAttemptedCurrentRoleMapping":t.mapping,"actualExplicitCurrentProcessRejection":reason,"independentQualificationChanged":false}));cursor.compared+=1;},
     Progress::Complete(rows)=>{cursor.results.extend(rows);cursor.compared+=1;}
    }continue;
   }
   work-=1;let Some((at,m))=next(&mut cursor,&inv)else{break;};let Some(mapping)=m else{continue;};let job=&inv.jobs[at];let table=&inv.tables[job.source];let donor=&inv.donors[job.donor];
   let targets=local_targets(s,table,&mapping,donor);if targets.is_empty(){continue;}
   let adjacency=if mapping.chain{let Some(a)=observed_adjacency(table,&mapping)else{continue;};a}else{vec![]};
   cursor.trial=Some(Trial{job:at,mapping,targets,adjacency,at:0,previous:None,vm:Value::Null,comparisons:vec![],predictions:vec![],inputs:BTreeSet::new(),outcomes:BTreeSet::new(),context_value:None,steps:vec![]});
  }
  let checkpoint=sealed(&cursor);let value=completed(&cursor);let need=ext(&value)?.saturating_mul(2).saturating_add(ext(&checkpoint)?.saturating_mul(2));if need>memory{return pending(&cursor,json!({"kind":"memory","minimumMemoryBytes":need}),memory);}Ok((value,Some(checkpoint)))
 })()?;
 s.total_work=s.total_work.saturating_add(initial.saturating_sub(work));super::objective_executive::retain_source_work(s,FIELD,result.1);Ok(result.0)
}
/// Contribute an exact original ordinary source inference only when all
/// current competing process bindings have finished. The common executive
/// owns remaining original goals; nothing here claims a real-world effect.
pub(super) fn present(s:&mut Interaction,study:&Value)->Result<bool,String>{
 if study["actualCurrentProcessSearchComplete"]!=true||!matches!(study["state"].as_str(),Some("unique-conditional-outcome"|"competing-conditional-outcomes")){return Ok(false);}
 let rows=study["actualCurrentSourceProcessProofAlternatives"].as_array().ok_or("E_INTEGRITY: exact native source process proof results")?;let mut outcomes=BTreeSet::new();let mut roots=BTreeSet::from([s.source.clone()]);let mut pins=BTreeMap::<String,Value>::new();
 for receipt in rows{
  let b=&receipt["body"];if receipt["digest"]!=sha(b)||b["schema"]!="asterion.control.ordinary-current-native-process-transfer/1"||b["actualOriginalObjectiveSource"]!=s.source||b["actualOriginalObjectiveSha256"]!=raw_hash(&s.text)||b["actualNewIndependentQualificationEstablished"]!=false||b["actualWorldCausalEffectEstablished"]!=false||b["externalEffectsAuthorized"]!=false{return Ok(false);}
  let p=&b["actualCurrentConditionalMissingOutcome"];if p["actualDirectRequestedStateObserved"]!=false{return Ok(false);}roots.extend(strings(&b["actualOriginalSourceDependencies"]));let pin=&b["actualExactHostRevalidatedOriginalProcessCapabilityPin"];pins.insert(b["actualOriginalDonorCapsuleDigest"].as_str().ok_or("E_INTEGRITY: process donor pin")?.into(),pin.clone());
  let value=p["conditionalInferredStateValue"].as_str().map(str::to_owned).unwrap_or_else(||p["conditionalInferredStateValue"].to_string());outcomes.insert(format!("{}: {}",leaf(p["actualOriginalMissingStateRolePointer"].as_str().unwrap_or("")),value));
 }
 if outcomes.is_empty(){return Ok(false);}let ambiguous=study["state"]=="competing-conditional-outcomes";
 let joined=outcomes.iter().take(6).cloned().collect::<Vec<_>>().join("; ");let more=if outcomes.len()>6{" …"}else{""};
 let text=match(s.language.as_str(),ambiguous){("fr",false)=>format!("Le mécanisme de transition acquis, confronté aux observations originales actuelles, soutient cette inférence conditionnelle : {joined}{more}. L'état demandé n'est pas directement observé."),("fr",true)=>format!("Les mécanismes compatibles avec les observations actuelles donnent des interprétations concurrentes : {joined}{more}. Je ne peux pas établir un résultat unique."),("de",false)=>format!("Das erworbene und mit den aktuellen Originalbeobachtungen verglichene Übergangsmodell stützt die bedingte Folgerung: {joined}{more}. Der gewünschte Zustand wurde nicht direkt beobachtet."),("de",true)=>format!("Die mit den aktuellen Beobachtungen vereinbaren Prozessmodelle liefern unterschiedliche Interpretationen: {joined}{more}. Ein eindeutiges Ergebnis ist nicht belegt."),("ja",false)=>format!("現在の元資料の観測と比較した学習済み遷移モデルは、条件付きの推論を支持します：{joined}{more}。要求された状態は直接観測されていません。"),("ja",true)=>format!("現在の観測と整合するプロセスモデルには複数の解釈があります：{joined}{more}。一意の結果は確認されていません。"),(_,false)=>format!("The acquired transition mechanism agrees with the current observed transitions and supports this conditional inference: {joined}{more}. The requested state is not directly observed. No real-world causal effect is established."),(_,true)=>format!("The acquired process mechanisms and role mappings that remain compatible with current observations give competing interpretations: {joined}{more}. I cannot establish a unique requested state.")};
 if text.len()>12000{return Ok(false);}let original_meaning=s.meaning.clone();let result=json!({"schema":"asterion.control.ordinary-source-process-inference-receipt/1","actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":raw_hash(&s.text),"actualOriginalNativeReadMeaning":original_meaning,"actualCurrentCompleteSourceProcessStudyDigest":sha(study),"actualConditionalProcessOutcomeUnique":!ambiguous,"actualOriginalSourceDependencies":roots,"actualSelectedOriginalProcessCapabilityPins":pins.values().collect::<Vec<_>>(),"actualDirectRequestedStateObserved":false,"actualIndependentDestinationQualificationEstablished":false,"actualWorldCausalEffectEstablished":false,"externalEffectsAuthorized":false});
 s.meaning=json!({"act":"native-source-relational-inference","composition":"qualified-transition-on-fresh-original-source/1","utteranceSource":s.source,"operandSources":roots,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-qualified-conditional-native-process-inference","actualCurrentSourceProcessTransferStudy":study,"actualConditionalSourceProcessInferenceReceipt":{"body":result,"digest":sha(&result)},"projectCompetenceBinding":{"selectedProjectCapsulePins":pins.values().collect::<Vec<_>>(),"selectedLocalNativeCapsulePins":[],"sourceDependencies":roots,"historicalValuesReused":false,"externalEffectsAuthorized":false},"actualObjectiveFulfillmentEstablished":false,"closureComplete":false,"worldTruthEstablished":false,"historicalValuesReused":false,"workflowInputAuthorized":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text,"basis":"exact-retained-native-transition-current-source-observation-comparison"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;clear(s);Ok(true)
}
