//! Shared value-free native experience kernel. Concepts, source observations,
//! typed executable mechanisms, requirement gaps and contradicted hypotheses
//! inhabit the same graph with exact witness identity. Its closure is an
//! executable *search over typed possibilities*, not invented source values,
//! semantic bindings, or authority. Actual completed/failed evaluations are
//! distinct from compatibility and from independent qualification.
#[path="goal_relational_application_contract.rs"] pub(in crate::cognition) mod relational_application_contract;
#[path="selective_competence.rs"]pub(in crate::cognition) mod selective_competence;
#[path="executable_case_identity.rs"]pub(in crate::cognition) mod executable_case_identity;
#[path="representation_case_identity.rs"]pub(in crate::cognition) mod representation_case_identity;
#[path="executable_scope_learning.rs"]pub(in crate::cognition) mod executable_scope_learning;
#[path="executable_experience.rs"]pub(in crate::cognition) mod executable_experience;
#[path="experience_role_transfer.rs"]pub(in crate::cognition) mod experience_role_transfer;
use super::{native_skill,goal_workflow_discovery};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
const SCHEMA:&str="asterion.control.unified-native-experience-graph/1";
const OUTCOME:&str="asterion.control.unified-native-experience-outcome/1";
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn seal(body:Value)->Value{json!({"body":body,"digest":hash(&body.to_string())})}
fn sealed(v:&Value)->bool{v["digest"].as_str()==Some(hash(&v["body"].to_string()).as_str())}
pub(in crate::cognition) fn source_experience_witness(family:&Value,artifact:&str,role:&Value,source:&BTreeSet<String>,content:&BTreeSet<String>,evidence:&Value,state:&str,actual_qualification:bool,kind:&str)->Option<Value>{
 if source.is_empty()||artifact.is_empty(){return None;}let digest_value=|v:&Value|hash(&v.to_string());let family_key=digest_value(family);let identity=digest_value(&json!([kind,artifact,evidence.get("actualComparisonDigest").or_else(||evidence.get("nativeOutcomeDigest")).unwrap_or(evidence)]));let mut row=json!({"experienceId":identity,"familyDigest":family_key,"typedFamily":family,"artifactIdentity":artifact,"typedRole":role,"sourceDependencies":source,"originalEvidenceContentPins":content,"originalEvidenceReceipt":evidence,"epistemicState":state,"independentQualificationEstablished":actual_qualification,"kind":kind,"historicalValuesRetained":false,"externalEffectsAuthorized":false});row["witnessDigest"]=json!(digest_value(&row));Some(row)
}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native experience graph".into())}else{Ok(())}}
fn hex(p:&str)->bool{p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn pins(r:&Value)->BTreeSet<String>{std::iter::once(r["sourceSha256"].as_str()).flatten().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)).filter(|p|hex(p)).map(str::to_owned).collect()}
fn canonical_shape(v:&Value,d:u8)->Option<Value>{if d>120{return None;}let kind=v["kind"].as_str().or_else(||v["type"].as_str())?;let mut shape=match kind{"record"|"object"=>{let fields=v["fields"].as_object().or_else(||v["properties"].as_object())?;let mut children=fields.values().filter(|x|x["kind"]!="supplied-by-upstream").map(|x|canonical_shape(x,d+1)).collect::<Option<Vec<_>>>()?;children.sort_by_key(Value::to_string);json!({"kind":"record","children":children})},"array"=>json!({"kind":"array","item":canonical_shape(v.get("item").or_else(||v.get("items"))?,d+1)?}),"union"=>{let mut variants=v.get("variants").or_else(||v.get("options"))?.as_array()?.iter().map(|x|canonical_shape(x,d+1)).collect::<Option<Vec<_>>>()?;variants.sort_by_key(Value::to_string);variants.dedup();if variants.is_empty(){return None;}json!({"kind":"union","variants":variants})},"number"|"integer"|"boolean"|"string"|"null"=>json!({"kind":kind}),"unsignedInteger"=>json!({"kind":"number"}),_=>return None};shape["optional"]=json!(v["optional"]==true);shape["nullable"]=json!(v["nullable"]==true);Some(shape)}
fn value_shape(v:&Value,d:u8)->Option<Value>{if d>120{return None;}let mut shape=match v{Value::Null=>json!({"kind":"null"}),Value::Bool(_)=>json!({"kind":"boolean"}),Value::Number(n)=>json!({"kind":if n.is_i64(){"integer"}else{"number"}}),Value::String(_)=>json!({"kind":"string"}),Value::Object(o)=>{let mut ch=o.values().map(|x|value_shape(x,d+1)).collect::<Option<Vec<_>>>()?;ch.sort_by_key(Value::to_string);json!({"kind":"record","children":ch})},Value::Array(a)=>{if a.is_empty(){return None;}let mut shapes=BTreeMap::<String,Value>::new();for item in a{let shape=value_shape(item,d+1)?;shapes.entry(shape.to_string()).or_insert(shape);}if shapes.len()==1{json!({"kind":"array","item":shapes.values().next()?})}else{let variants=shapes.into_values().collect::<Vec<_>>();json!({"kind":"array","item":{"kind":"union","variants":variants,"optional":false,"nullable":false}})}}};shape["optional"]=json!(false);shape["nullable"]=json!(false);Some(shape)}
/// Structural compatibility is deliberately only a prerequisite. Named role
/// identity and semantic obligations remain unknown until the live binder
/// proves them from the current source.
fn admits_null(shape:&Value)->bool{shape["nullable"]==true||shape["kind"]=="null"||shape["kind"]=="union"&&shape["variants"].as_array().is_some_and(|a|a.iter().any(admits_null))}
fn compatible(source:&Value,target:&Value,d:u8)->bool{
 if d>120||source["optional"]==true&&target["optional"]!=true||source["nullable"]==true&&!admits_null(target){return false;}compatible_type(source,target,d)
}
fn compatible_type(source:&Value,target:&Value,d:u8)->bool{
 if d>120{return false;}let(a,b)=(source["kind"].as_str(),target["kind"].as_str());
 if a==Some("null"){return admits_null(target);}
 if a==Some("union"){return source["variants"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|x|compatible(x,target,d+1)));}
 if b==Some("union"){return target["variants"].as_array().is_some_and(|v|v.iter().any(|x|compatible_type(source,x,d+1)));}
 match(a,b){(Some("integer"),Some("number"))=>true,(Some("array"),Some("array"))=>compatible(&source["item"],&target["item"],d+1),
 (Some("record"),Some("record"))=>{let Some(a)=source["children"].as_array()else{return false;};let Some(b)=target["children"].as_array()else{return false;};let mut owner=vec![None;a.len()];
 fn assign(i:usize,a:&[Value],b:&[Value],o:&mut[Option<usize>],seen:&mut[bool],d:u8)->bool{for(j,x)in a.iter().enumerate(){if seen[j]||!compatible(x,&b[i],d+1){continue;}seen[j]=true;if o[j].is_none()||assign(o[j].unwrap(),a,b,o,seen,d){o[j]=Some(i);return true;}}false}
 b.iter().enumerate().all(|(i,x)|x["optional"]==true||assign(i,a,b,&mut owner,&mut vec![false;a.len()],d))},(Some(a),Some(b))=>a==b,_=>false}
}

#[derive(Clone)]struct Port{path:String,shape:Value}
#[derive(Clone)]struct Mechanism{artifact:String,programs:BTreeSet<String>,interface:String,inputs:Vec<Port>,outputs:Vec<Port>,roots:BTreeSet<String>,pins:BTreeSet<String>,reviewed:bool,predecessor:Value}
#[derive(Clone)]struct Available{node:String,shape:Value,roots:BTreeSet<String>,path:Vec<String>,observed:bool,producer:Option<(String,String)>}
struct Graph{nodes:BTreeMap<String,Value>,edges:Vec<Value>,roots:BTreeSet<String>,incomplete:bool,budget:usize,used:usize,deferred:usize}
impl Graph{
 fn new(budget:usize)->Self{Self{nodes:BTreeMap::new(),edges:vec![],roots:BTreeSet::new(),incomplete:false,budget,used:0,deferred:0}}
 fn reserve(&mut self,v:&Value)->bool{let bytes=v.to_string().len().saturating_mul(2).saturating_add(128);if bytes>self.budget.saturating_sub(self.used){self.incomplete=true;self.deferred+=1;false}else{self.used+=bytes;true}}
 fn node(&mut self,kind:&str,key:&Value,body:Value)->String{let id=hash(&json!([kind,key]).to_string());if self.nodes.contains_key(&id){return id;}let row=json!({"id":id,"kind":kind,"body":body});if self.reserve(&row){self.nodes.insert(id.clone(),row);}id}
 fn edge(&mut self,a:&str,b:&str,relation:&str,body:Value){if !self.nodes.contains_key(a)||!self.nodes.contains_key(b){self.incomplete=true;self.deferred+=1;return;}let row=json!({"from":a,"to":b,"relation":relation,"body":body});if self.reserve(&row){self.edges.push(row);}}
}
fn source_field(g:&mut Graph,available:&mut Vec<Available>,src:&Value,v:&Value,p:&str){let id=src["sourceId"].as_str().unwrap_or("");let scope=src["sourceScopeDigest"].clone();let pin=src["sourceSha256"].clone();if let Some(shape)=value_shape(v,0){let root=BTreeSet::from([id.to_owned()]);let node=g.node("observed-typed-role",&json!([id,p,&pin,&scope]),json!({"sourceId":id,"currentOriginalRolePointer":p,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":src["originalIndependentWitnessSha256s"],"shape":shape,"epistemicState":if src["providerReportedOnly"]==true{"reported-source-observation"}else{"original-source-observation"},"historicalValueRetained":false}));if g.nodes.contains_key(&node){available.push(Available{node,shape,roots:root,path:vec![],observed:true,producer:None});}}}
fn sources(g:&mut Graph,q:&Value,c:&AtomicBool)->R<(Vec<Available>,BTreeSet<String>)>{
 let mut avail=Vec::new();let mut original=BTreeSet::new();let mut documents=Vec::new();let mut queue=VecDeque::new();let mut seen=BTreeSet::new();
 for row in q["sourceObservations"].as_array().into_iter().flatten(){stop(c)?;if row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||row["originalSourceOperatorOnly"]==true{continue;}let(Some(id),Some(raw),Some(pin),Some(scope))=(row["sourceId"].as_str(),row["sourceJson"].as_str(),row["sourceSha256"].as_str(),row["sourceScopeDigest"].as_str())else{continue;};if !hex(scope)||!hex(pin)||hash(raw)!=pin{return Err("E_INTEGRITY: unified experience original source changed".into());}let Ok(doc)=serde_json::from_str::<Value>(raw)else{continue;};g.roots.insert(id.into());original.extend(pins(row));let ix=documents.len();if let Some(paths)=row.get("selectedPointers"){for p in paths.as_array().into_iter().flatten().filter_map(Value::as_str){if doc.pointer(p).is_some(){queue.push_back((ix,p.to_owned()));}}}else{queue.push_back((ix,String::new()));}documents.push((row,doc));}
 // Breadth-first across exact original roots, rather than consuming the
 // first large document before later independent source roles are visible.
 while let Some((ix,path))=queue.pop_front(){stop(c)?;if !seen.insert((ix,path.clone())){continue;}if g.used>=g.budget||queue.len().saturating_mul(128)>g.budget{g.incomplete=true;g.deferred+=1+queue.len();break;}let(row,doc)=&documents[ix];let Some(v)=doc.pointer(&path)else{continue;};source_field(g,&mut avail,row,v,&path);if let Some(o)=v.as_object(){for k in o.keys(){queue.push_back((ix,format!("{path}/{}",esc(k))));}}else if let Some(a)=v.as_array(){for i in 0..a.len(){queue.push_back((ix,format!("{path}/{i}")));}}}
 Ok((avail,original))
}
fn mechanisms(g:&mut Graph,q:&Value,c:&AtomicBool)->R<Vec<Mechanism>>{let mut out=Vec::new();for(name,cap)in q["skills"].as_object().into_iter().flatten(){stop(c)?;native_skill::validate_capsule(cap)?;let c0=goal_workflow_discovery::capability(name,cap)?;let b=&cap["body"];let expected_inputs=c0.inputs.len();let id=c0.digest;let inputs=c0.inputs.into_iter().filter_map(|p|Some(Port{path:p.path,shape:canonical_shape(&p.shape,0)?})).collect::<Vec<_>>();let outputs=c0.outputs.into_iter().filter_map(|p|Some(Port{path:p.path,shape:canonical_shape(&p.shape,0)?})).collect::<Vec<_>>();if outputs.is_empty()||inputs.len()!=expected_inputs{continue;}
 let mut source_pins=b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|p|hex(p)).map(str::to_owned).collect::<BTreeSet<_>>();let mut roots=BTreeSet::new();if let Some(root)=b["creationSource"].as_str(){roots.insert(root.into());}for r in b["stages"].as_array().into_iter().flatten().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()){source_pins.extend(pins(r));if let Some(root)=r["sourceId"].as_str(){roots.insert(root.into());}}
 let project=&q["liveProjectCompetenceCatalog"];let reviewed=project["schema"]=="asterion.control.transient-qualified-project-competence-catalog/1"&&project["externalEffectsAuthorized"]==false&&project["capsules"].get(name)==Some(cap)&&project["capsulePins"].as_array().into_iter().flatten().any(|r|r["artifactDigest"]==id&&r["originResultPin"].as_str().is_some_and(hex));let identity=project["capsulePins"].as_array().into_iter().flatten().find(|r|r["artifactDigest"]==id);if let Some(i)=identity{roots.extend(i["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let predecessor=identity.map(|i|i["recoverablePredecessorRecord"].clone()).unwrap_or(Value::Null);let mut a=inputs.iter().map(|p|p.shape.clone()).collect::<Vec<_>>();let mut z=outputs.iter().map(|p|p.shape.clone()).collect::<Vec<_>>();a.sort_by_key(Value::to_string);z.sort_by_key(Value::to_string);let interface=hash(&json!([a,z]).to_string());let programs=b["stages"].as_array().into_iter().flatten().filter_map(|s|s["programDigest"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 g.roots.extend(roots.iter().cloned());let mid=g.node("executable-competence",&json!(id),json!({"artifactDigest":id,"anonymousTypedInterface":interface,"programDigests":programs,"sourceDependencies":roots,"originalSourceContentPins":source_pins,"actualHostQualifiedProjectCompetence":reviewed,"recoverablePredecessorRecord":predecessor,"historicalInputOrOutputValuesRetained":false,"activationAuthorized":false}));for p in &inputs{let n=g.node("required-typed-role",&json!([id,p.path,"input"]),json!({"shape":p.shape,"exactCapabilityRolePointer":p.path,"artifactDigest":id,"currentSemanticBindingEstablished":false}));g.edge(&n,&mid,"required-by",Value::Null);}for p in &outputs{let n=g.node("provided-typed-role",&json!([id,p.path,"output"]),json!({"shape":p.shape,"exactCapabilityRolePointer":p.path,"artifactDigest":id,"actualCurrentValueEstablished":false}));g.edge(&mid,&n,"potentially-provides",Value::Null);}
 out.push(Mechanism{artifact:id,programs,interface,inputs,outputs,roots,pins:source_pins,reviewed,predecessor});}Ok(out)}
fn evidence_graph(g:&mut Graph,q:&Value,current_pins:&BTreeSet<String>,c:&AtomicBool)->R<BTreeMap<String,(usize,usize)>>{let mut evidence=BTreeMap::<String,(BTreeSet<String>,usize,usize)>::new();
 // Independent concept observations: preserve both support and failure.
 for profile in q["currentPrincipleChecks"].as_array().into_iter().flatten(){stop(c)?;if !sealed(profile){continue;}let b=&profile["body"];let checks=&b["currentPrinciplePlanningChecks"];if !sealed(checks)||b["externalEffectsAuthorized"]!=false{continue;}for rule in checks["body"]["currentRoleChecks"].as_array().into_iter().flatten(){let Some(id)=rule["ruleDigest"].as_str().filter(|p|hex(p))else{continue;};let node=g.node("abstract-concept-relation",&json!(id),json!({"ruleDigest":id,"abstractRelationMechanism":rule["relation"],"retainedOriginalStudyProfileDigest":b["retainedOriginalStudyProfileDigest"],"historicalValuesRetained":false,"actualCurrentWorldTruthEstablished":false}));
 for a in rule["currentRelationAssessments"].as_array().into_iter().flatten(){let observed=&a["actualCurrentObservationRelationAssessment"];let state=a["state"].as_str().unwrap_or("");let w=pins(observed);if w.is_empty(){continue;}if let Some(root)=observed["sourceId"].as_str(){g.roots.insert(root.into());}let e=g.node("source-observed-concept-evaluation",&json!([id,observed["sourceSha256"],observed["sourceScopeDigest"]]),json!({"ruleDigest":id,"sourceId":observed["sourceId"],"sourceSha256":observed["sourceSha256"],"sourceScopeDigest":observed["sourceScopeDigest"],"originalIndependentWitnessSha256s":w,"state":state,"actualObservationAssessmentDigest":hash(&observed.to_string()),"historicalValuesRetained":false}));g.edge(&e,&node,if state=="supported-on-current-observations"{"observed-support"}else if state=="contradicted-on-current-observations"{"observed-counterexample"}else{"observation-incomplete"},Value::Null);}
 }}
 // Prior actual executions are distinct from independent correctness.
 for p in q["actualNativeStrategyWitnesses"].as_array().into_iter().flatten(){stop(c)?;if !sealed(p){continue;}let b=&p["body"];if b["schema"]!="asterion.control.actual-native-strategy-outcome-witness/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}let source=b["originalSourcePins"].as_array().into_iter().flatten().flat_map(pins).collect::<BTreeSet<_>>();if source.is_empty()||!source.is_disjoint(current_pins){continue;}g.roots.extend(b["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for stage in b["stageRoles"].as_array().into_iter().flatten(){let Some(id)=stage["observedMechanismDigest"].as_str()else{continue;};let fact=g.node("actual-mechanism-execution-witness",&json!([p["digest"],id,stage["role"]]),json!({"mechanismArtifactDigest":id,"actualOriginalExecutionState":stage["actualStageState"],"observedInterface":stage["mechanismSignature"],"actualOriginalWitnessDigest":p["digest"],"originalSourceContentPins":source,"independentObjectiveFulfillmentEstablished":false,"historicalValuesRetained":false}));let target=hash(&json!(["executable-competence",id]).to_string());if g.nodes.contains_key(&target){g.edge(&fact,&target,if stage["actualStageState"]=="completed"{"actual-execution-completed"}else{"actual-execution-blocked"},Value::Null);}let tally=evidence.entry(id.into()).or_default();if !tally.0.is_disjoint(&source){continue;}tally.0.extend(source.iter().cloned());if stage["actualStageState"]=="completed"{tally.1+=1;}else if stage["actualStageState"]=="blocked"{tally.2+=1;}}}
 // Exact prior independent acquisition outcomes, if available, are evidence
 // against a specific mechanism, never a global ban on its typed interface.
 for p in q["actualExperienceOutcomeLedger"].as_array().into_iter().flatten(){stop(c)?;if !sealed(p){continue;}let b=&p["body"];if b["schema"]!=OUTCOME||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}let source=b["originalIndependentSourcePins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if source.is_empty()||!source.is_disjoint(current_pins){continue;}g.roots.extend(b["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));let Some(id)=b["mechanismArtifactDigest"].as_str()else{continue;};let e=g.node("independent-mechanism-qualification-witness",&json!(p["digest"]),b.clone());let target=hash(&json!(["executable-competence",id]).to_string());if g.nodes.contains_key(&target){g.edge(&e,&target,if b["independentActualBehaviorPassed"]==true{"independently-qualified"}else if b["independentActualBehaviorFailed"]==true{"independent-counterexample"}else{"independent-assessment-unresolved"},Value::Null);}if b["actualEvaluationEstablished"]==true{let tally=evidence.entry(id.into()).or_default();if tally.0.is_disjoint(&source){tally.0.extend(source);if b["independentActualBehaviorPassed"]==true{tally.1+=1;}else if b["independentActualBehaviorFailed"]==true{tally.2+=1;}}}}
 Ok(evidence.into_iter().map(|(k,(_,a,b))|(k,(a,b))).collect())}
/// Reopen only relevant live typed mechanisms or current original semantic
/// roles from the durable consolidation index. This index cannot supply a
/// current semantic fact or executable value.
// A retained source mechanism whose predicate vocabulary differs can be
// recalled by its ordered role, type and identity topology. This only
// supplies a candidate for exact live source binding and qualification.
fn relational_topology(historical:&Value,current:&Value)->bool{
 let Some(old)=historical["argumentRoles"].as_array()else{return false;};let Some(now)=current["actualValueFreeRelationalRoleSignature"]["orderedAnonymousArgumentRoles"].as_array()else{return false;};
 if old.len()!=now.len()||old.is_empty()||historical["extentComplete"]==false||historical["negative"].is_boolean()&&historical["negative"]!=current["explicitNegation"]{return false;}
 let mut equality=BTreeMap::<u64,u64>::new();for(a,b)in old.iter().zip(now){let Some(h)=a["kind"].as_str()else{return false;};let Some(n)=b["structuralType"]["kind"].as_str()else{return false;};if !(h=="variable"||n=="unbound-source-variable"||h==n||h=="string"&&n=="entity-or-string"||h=="number"&&n=="integer"||h=="collection"&&n=="ordered-collection"){return false;}if let(Some(i),Some(j))=(a["equalityRole"].as_u64(),b["sameRoleIdentityClass"].as_u64()){if equality.insert(i,j).is_some_and(|known|known!=j){return false;}}}true
}
/// Reuse scope-learning computation only for the identical admitted
/// witness inventory; independent source withdrawal or a new genuine
/// comparison changes this identity automatically.
pub(super) fn structural_scope_inventory_pin(q:&Value)->String{
 hash(&json!([q["actualContinualExperienceMemory"]["digest"],q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().map(|w|&w["witnessDigest"]).collect::<Vec<_>>(),q["actualHostRevalidatedNativeOutcomeStudies"].as_array().into_iter().flatten().map(|r|json!([r["taskId"],r["resultDigest"],r["nativeOutcome"]["digest"],r["selectedArtifactIdentities"]])).collect::<Vec<_>>(),q["actualHostNativeCaseCoverageTransportComplete"]]).to_string())
}
fn memory_retrieval(g:&mut Graph,q:&Value,current:&BTreeSet<String>,history:&mut BTreeMap<String,(usize,usize)>,c:&AtomicBool)->R<Value>{
 let p=&q["actualContinualExperienceMemory"];let b=&p["body"];let valid=sealed(p)&&b["schema"]=="asterion.control.source-unified-continual-experience/1"&&b["historicalValuesRetained"]==false&&b["externalEffectsAuthorized"]==false;
 let mut witnesses=if valid{b["witnesses"].as_array().cloned().unwrap_or_default()}else{vec![]};let mut seen=witnesses.iter().filter_map(|r|r["experienceId"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 for row in q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten(){let mut body=row.clone();let Some(pin)=body.as_object_mut().and_then(|o|o.remove("witnessDigest"))else{continue;};if pin!=hash(&body.to_string())||row["familyDigest"]!=hash(&row["typedFamily"].to_string())||row["historicalValuesRetained"]!=false||row["externalEffectsAuthorized"]!=false||row["independentQualificationEstablished"]!=true||!matches!(row["kind"].as_str(),Some("native-executable-outcome"|"native-abstract-production-carrier-outcome"|"native-inductive-rule-outcome"|"native-attributed-explanation-mechanism"|"native-qualified-document-explanation"|"native-acquired-relational-concept-bridge"))||!row["sourceDependencies"].as_array().is_some_and(|a|a.len()==1&&a[0].as_str().is_some_and(|s|s.starts_with("reviewed-work:"))){continue;}if let Some(id)=row["experienceId"].as_str(){if seen.insert(id.into()){witnesses.push(row.clone());}}}
 for row in executable_experience::reopened_outcome_witnesses(q){if let Some(id)=row["experienceId"].as_str(){if seen.insert(id.into()){witnesses.push(row);}}}
 if witnesses.is_empty(){return Ok(Value::Null);}
 let ordinary_counter=witnesses.iter().filter(|w|w["kind"]=="native-ordinary-source-conditional-concept"&&w["epistemicState"]=="independently-observed-source-bound-dialogue-counterexample"&&w["independentQualificationEstablished"]==true).filter_map(|w|w["artifactIdentity"].as_str()).collect::<BTreeSet<_>>();
 let mut ledger=selective_competence::build(&witnesses);
 if q["actualHostNativeCaseCoverageTransportComplete"]==false{ledger["body"]["actualCoverageTransportIncomplete"]=json!(true);let cross=&mut ledger["body"]["actualCumulativeExactSourceMechanismCompetition"];cross["actualRecoverablePredecessorProposals"]=json!([]);if let Some(rows)=cross["actualPairedCrossContextComparisons"].as_array_mut(){for r in rows{r["actualObservedCrossContextBehavioralDominance"]=json!(false);r["actualFullPreviouslyValidatedSuccessCoveragePreserved"]=json!(false);r["actualCoverageTransportIncompleteRequiresSourceReopening"]=json!(true);}}ledger["digest"]=json!(hash(&ledger["body"].to_string()));}
 let live=q["skills"].as_object().into_iter().flatten().filter_map(|(_,a)|a["digest"].as_str()).collect::<BTreeSet<_>>();let(macro_ids,macro_content)=executable_experience::abstraction_source_neighbourhood(&q["skills"]);
 let current_meaning=&q["acceptedMeaningExperienceProjection"];let role_nodes=current_meaning["body"]["actualMeaningRoleNodes"].as_array().filter(|_|super::experience_acquisition::valid_projection(current_meaning,q["objective"].as_str().unwrap_or("")));
 let mut current_content=current.clone();
 if role_nodes.is_some(){for row in current_meaning["body"]["actualOriginalSourcePins"].as_array().into_iter().flatten(){if let Some(pin)=row["sourceSha256"].as_str().filter(|v|hex(v)){current_content.insert(pin.into());}}}

 let roles=role_nodes.into_iter().flatten().filter_map(|r|r["logicalRole"].as_str()).chain(q["goalDraft"]["body"]["missingEvidence"].as_array().into_iter().flatten().filter_map(|r|r["logicalRole"].as_str())).chain(q["goalDraft"]["body"]["actualUnifiedExperienceAcquisitionObligations"].as_array().into_iter().flatten().filter_map(|r|r["unfulfilledObjectiveRole"]["actualPredicateSymbol"].as_str())).collect::<BTreeSet<_>>();
 let current_roots=q["sourceObservations"].as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).chain(q["acceptedMeaningExperienceProjection"]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 let inactive_ordinary=b["actualInactiveOrdinarySourceMechanismWitnessIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut relevant=Vec::new();let mut independent=BTreeMap::<String,(BTreeSet<String>,BTreeSet<String>,usize,usize)>::new();
 for r in &witnesses{stop(c)?;if r["externalEffectsAuthorized"]!=false||r["historicalValuesRetained"]!=false||r["experienceId"].as_str().is_some_and(|id|inactive_ordinary.contains(id)){continue;}let Some(id)=r["artifactIdentity"].as_str()else{continue;};let f=&r["typedFamily"];let role=f["logicalRole"].as_str().or_else(||f["role"]["predicate"].as_str()).or_else(||f["conclusion"]["predicate"].as_str());let macro_relevant=r["kind"]=="native-abstract-production-carrier-outcome"&&(macro_ids.contains(id)||{let p=r["originalEvidenceReceipt"]["actualOriginalMacroSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();!p.is_empty()&&p.is_subset(&macro_content)});let topology_relevant=r["independentQualificationEstablished"]==true&&role_nodes.into_iter().flatten().any(|m|relational_topology(&f["conclusion"],m)||relational_topology(&f["role"],m));if !live.contains(id)&&!macro_relevant&&!topology_relevant&&!role.is_some_and(|x|roles.contains(x)){continue;}
 let roots=r["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let content=r["originalEvidenceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned).collect::<BTreeSet<_>>();
 if roots.is_empty()||roots.iter().any(|r|current_roots.contains(r.as_str()))||!content.is_disjoint(&current_content){continue;}
 g.roots.extend(roots.iter().cloned());let(dominated,contradicted)=selective_competence::priority(&ledger,id);let row=json!({"historicalMemoryWitnessId":r["experienceId"],"actualScopedPriorCompetenceCompetition":{"actualPreviouslyDominatedOnRecordedScope":dominated,"actualKnownCounterevidenceRequiresScopeRevision":contradicted||ordinary_counter.contains(id),"globalDisqualificationEstablished":false},"typedFamily":f,"actualAnonymousRoleTopologyRetrieval":topology_relevant,"artifactIdentity":id,"originalSourceDependencies":roots,"originalEvidenceContentPins":content,"actualHistoricalObservationState":r["epistemicState"],"historicalIndependentQualificationEstablished":r["independentQualificationEstablished"],"actualAbstractProductionCarrierAssociationOnly":r["kind"]=="native-abstract-production-carrier-outcome","actualStandaloneAbstractProductionQualificationEstablished":false,"actualSourceQualifiedConditionalMechanism":if r["independentQualificationEstablished"]==true&&(r["kind"]=="native-inductive-rule-outcome"&&r["epistemicState"]=="independently-qualified-conditional-relation-mechanism"||r["kind"]=="native-attributed-explanation-mechanism"&&r["epistemicState"]=="independently-supported-source-attributed-explanation-mechanism"||r["kind"]=="native-acquired-relational-concept-bridge"&&r["epistemicState"]=="independently-supported-source-acquired-relational-concept"||
    r["kind"]=="native-ordinary-source-conditional-concept"&&r["epistemicState"]=="independently-observed-source-bound-dialogue-rule"&&r["originalEvidenceReceipt"]["actualOrdinaryScopedHistoryOnly"]==true&&r["originalEvidenceReceipt"]["actualExactOriginalConditionalRuleReplayMatched"]==true){r["originalEvidenceReceipt"]["conditionalCandidateRule"].clone()}else{Value::Null},"actualSourceQualifiedConditionalFormula":if r["independentQualificationEstablished"]==true&&r["kind"]=="native-ordinary-source-conditional-concept"&&r["epistemicState"]=="independently-observed-source-bound-dialogue-rule"&&r["originalEvidenceReceipt"]["actualOrdinaryScopedHistoryOnly"]==true&&r["originalEvidenceReceipt"]["actualExactOriginalConditionalFormulaReplayMatched"]==true&&r["originalEvidenceReceipt"]["conditionalCandidateRule"].is_null(){r["originalEvidenceReceipt"]["conditionalCandidateFormula"].clone()}else{Value::Null},"actualCurrentSemanticBindingEstablished":false,"actualCurrentOutcomeEstablished":false});
 let node=g.node("retained-source-experience-witness",&r["experienceId"],row.clone());let target=hash(&json!(["executable-competence",id]).to_string());if g.nodes.contains_key(&target){g.edge(&node,&target,"retained-source-specific-experience",Value::Null);}if g.nodes.contains_key(&node){relevant.push(row);}
 if live.contains(id)&&r["kind"]=="native-executable-outcome"&&r["independentQualificationEstablished"]==true&&!content.is_empty(){let evidence=&r["originalEvidenceReceipt"];let fit=evidence["constructionContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned).collect::<BTreeSet<_>>();let held=evidence["independentHeldContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned).collect::<BTreeSet<_>>();let tally=independent.entry(id.into()).or_default();if !fit.is_empty()&&!held.is_empty()&&fit.is_disjoint(&held)&&tally.0.is_disjoint(&held)&&tally.1.is_disjoint(&held)&&tally.1.is_disjoint(&fit){tally.0.extend(fit);tally.1.extend(held);if r["epistemicState"]=="independent-native-success"{tally.2+=1;}else if r["epistemicState"]=="independent-native-counterexample"{tally.3+=1;}}}
 }
 // The current-experience ledger can carry the same actual receipts. Use
 // the maximum, not the sum, to avoid duplicate independent support.
 for(id,(_,_,yes,no))in independent{let old=history.entry(id).or_default();old.0=old.0.max(yes);old.1=old.1.max(no);}
 Ok(json!({"actualRetainedContinualMemoryDigest":p["digest"],"actualHostDurableExperienceWitnessDigests":q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().map(|r|r["witnessDigest"].clone()).collect::<Vec<_>>(),"reopenedRelevantHistoricalWitnesses":relevant,"actualAbstractProductionCarrierScopeAssociations":ledger["body"]["actualAbstractProductionCarrierScopeAssociations"],"actualExecutableStructuralScopeModels":ledger["body"]["actualExecutableStructuralScopeModels"],"actualStructuralScopeWitnessInventoryDigest":structural_scope_inventory_pin(q),"actualStructuralScopeCoverageIncomplete":ledger["body"]["actualCoverageTransportIncomplete"]==true||b["actualSelectiveMechanismCompetition"]["body"]["actualCoverageTransportIncomplete"]==true,"currentRoleBindingOrOutcomeEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false}))
}
/// Compute anonymous typed closure using only current source roles and
/// truly available native mechanism ports. Every inferred port retains its
/// prerequisite path; it is not populated with a value or marked executable.
fn closure(g:&mut Graph,m:&[Mechanism],mut available:Vec<Available>,current:&BTreeSet<String>,history:&BTreeMap<String,(usize,usize)>,c:&AtomicBool)->R<Vec<Value>>{
    // Discover the typed mechanism fixed point without serializing every
    // transient unsuccessful state. Previously each round permanently
    // reserved full discarded copies of every unsatisfied mechanism and its
    // alternatives; long dependency chains exhausted the budget before a
    // usable later-stage competence could enter the real planner.
    let mut enabled=BTreeMap::<String,usize>::new();
    let mut compatible_cache=BTreeMap::<(String,String),bool>::new();
    let mut cache_bytes=0usize;
    let cache_budget=g.budget/12;
    let mut matches=|source:&Value,target:&Value|{
        let key=(source.to_string(),target.to_string());
        if let Some(v)=compatible_cache.get(&key){return *v;}
        let result=compatible(source,target,0);
        let cost=key.0.len().saturating_add(key.1.len()).saturating_add(100);
        if cache_bytes.saturating_add(cost)<=cache_budget{cache_bytes+=cost;compatible_cache.insert(key,result);}
        result
    };
    for depth in 0..=m.len(){
        let mut round=Vec::new();
        for mechanism in m{
            stop(c)?;
            if enabled.contains_key(&mechanism.artifact){continue;}
            let mut witness=BTreeSet::new();
            let mut roots=mechanism.roots.clone();
            let mut admitted=true;
            for port in &mechanism.inputs{
                let mut preferred:Option<&Available>=None;
                for producer in &available{
                    stop(c)?;
                    if producer.path.contains(&mechanism.artifact)||!matches(&producer.shape,&port.shape){continue;}
                    if preferred.is_none_or(|old|(!producer.observed,producer.path.len(),&producer.node)<(!old.observed,old.path.len(),&old.node)){
                        preferred=Some(producer);
                    }
                }
                let Some(seed)=preferred else{admitted=false;break;};
                witness.extend(seed.path.iter().cloned());roots.extend(seed.roots.iter().cloned());
            }
            if !admitted{continue;}
            enabled.insert(mechanism.artifact.clone(),depth);
            let mut path=witness.into_iter().collect::<Vec<_>>();path.push(mechanism.artifact.clone());
            for p in &mechanism.outputs{
                // Stable producer-port identity is independent of the first
                // route that made this port potentially available; the final
                // alternative hypergraph supplies its other dependencies.
                let node=g.node("potential-transfer-role",&json!([mechanism.artifact,p.path]),json!({
                    "shape":p.shape,"exactCapabilityRolePointer":p.path,"producerArtifactDigest":mechanism.artifact,
                    "potentialMechanismPath":path,"currentValueEstablished":false}));
                if g.nodes.contains_key(&node){
                    round.push(Available{node,shape:p.shape.clone(),roots:roots.clone(),path:path.clone(),observed:false,producer:Some((mechanism.artifact.clone(),p.path.clone()))});
                }
            }
        }
        if round.is_empty(){break;}
        available.extend(round);
    }
    // Reserve the compact current structural result for every admissible
    // mechanism first; only then spend the remaining graph budget on all
    // compatible producer alternatives. Later acquired routes remain visible
    // even for mechanisms that were enabled before those routes appeared.
    let mut states=Vec::<(Value,&Mechanism)>::new();
    for mechanism in m{
        stop(c)?;
        let mut missing=Vec::new();let mut direct=0usize;let mut witness=BTreeSet::new();
        let mut bindings=Vec::new();
        for port in &mechanism.inputs{
            let mut count=0usize;let mut observed=false;let mut preferred:Option<&Available>=None;
            for producer in &available{
                stop(c)?;
                if producer.path.contains(&mechanism.artifact)||!matches(&producer.shape,&port.shape){continue;}
                count=count.saturating_add(1);observed|=producer.observed;
                if preferred.is_none_or(|old|(!producer.observed,producer.path.len(),&producer.node)<(!old.observed,old.path.len(),&old.node)){
                    preferred=Some(producer);
                }
            }
            if count==0{
                missing.push(json!({"requiredRolePointer":port.path,"requiredAnonymousShape":port.shape,
                    "unknownReason":if g.incomplete{"producer-inventory-deferred-within-native-extent"}else{"no-current-observed-or-typed-mechanism-producer"}}));
                continue;
            }
            if observed{direct+=1;}
            if let Some(seed)=preferred{witness.extend(seed.path.iter().cloned());}
            bindings.push(json!({"requiredRolePointer":port.path,"requiredAnonymousShape":port.shape,
                "actualCurrentCompatiblePotentialProducerCount":count,"candidateExtentTruncated":true,"compatiblePotentialProducers":[]}));
        }
        let observed=history.get(&mechanism.artifact).copied().unwrap_or((0,0));
        let state=json!({"artifactDigest":mechanism.artifact,"anonymousTypedInterface":mechanism.interface,
            "currentTypeClosureDepth":enabled.get(&mechanism.artifact).copied().unwrap_or(m.len().saturating_add(1)),
            "actualLiveReviewedProjectCompetence":mechanism.reviewed,"observedDisjointExecutionCompletions":observed.0,
            "observedDisjointExecutionBlockers":observed.1,"currentOriginalDirectRoleCount":direct,
            "currentUnknownRequiredRoleCount":missing.len(),"currentUnknownRequiredRoles":missing,
            "currentTypedRoleProducerAlternatives":bindings,"potentialMechanismDependencyPath":witness,
            "historicalConstructionSourcesDisjointFromCurrent":mechanism.pins.is_disjoint(current),
            "actualTypedProducerHypergraphNotSemanticBinding":true,"currentSemanticRoleBindingEstablished":false,
            "currentOutcomeEstablished":false,"externalEffectsAuthorized":false});
        if g.reserve(&state){states.push((state,mechanism));}
    }
    // Rank before allocating details so plausible complete proofs receive
    // their witnesses without starving less promising mechanisms of summary
    // state. Per-role renewable extent is derived from the remaining budget.
    let rank=|r:&Value|(r["currentUnknownRequiredRoleCount"].as_u64().unwrap_or(u64::MAX),
        !r["actualLiveReviewedProjectCompetence"].as_bool().unwrap_or(false),
        r["observedDisjointExecutionBlockers"].as_u64().unwrap_or(0),
        std::cmp::Reverse(r["currentOriginalDirectRoleCount"].as_u64().unwrap_or(0)),
        std::cmp::Reverse(r["observedDisjointExecutionCompletions"].as_u64().unwrap_or(0)),
        r["currentTypeClosureDepth"].as_u64().unwrap_or(u64::MAX));
    states.sort_by_key(|(r,_)|rank(r));
    let mut remaining_roles=states.iter().map(|(r,_)|r["currentTypedRoleProducerAlternatives"].as_array().map_or(0,Vec::len)).sum::<usize>();
    for (state,mechanism) in &mut states{
        stop(c)?;
        let Some(bindings)=state["currentTypedRoleProducerAlternatives"].as_array_mut()else{continue;};
        for binding in bindings{
            stop(c)?;
            let Some(port)=mechanism.inputs.iter().find(|p|binding["requiredRolePointer"]==p.path)else{continue;};
            let before=g.used;
            let share=g.budget.saturating_sub(before)/remaining_roles.max(1);
            remaining_roles=remaining_roles.saturating_sub(1);
            // Original observations, then shortest acyclic computed witness.
            // Every omitted candidate remains visible through the exact count.
            let mut possible=Vec::new();
            for producer in &available{
                stop(c)?;
                if !producer.path.contains(&mechanism.artifact)&&matches(&producer.shape,&port.shape){possible.push(producer);}
            }
            possible.sort_by(|a,b|(!a.observed,a.path.len(),&a.node).cmp(&(!b.observed,b.path.len(),&b.node)));
            let count=possible.len();let mut admitted=Vec::new();
            for producer in possible{
                stop(c)?;
                let row=json!({"typedProducerNode":producer.node,"sourceDependencies":producer.roots,
                    "possibleMechanismPath":producer.path,"actualOriginalObservation":producer.observed,
                    "actualPotentialProducerArtifact":producer.producer.as_ref().map(|p|&p.0),
                    "actualPotentialProducerOutputRole":producer.producer.as_ref().map(|p|&p.1),
                    "semanticBindingEstablished":false});
                let cost=row.to_string().len().saturating_mul(2).saturating_add(128);
                if g.used.saturating_sub(before).saturating_add(cost)>share{break;}
                if g.reserve(&row){admitted.push(row);}else{break;}
            }
            let deferred=count.saturating_sub(admitted.len());
            if deferred>0{g.incomplete=true;g.deferred=g.deferred.saturating_add(deferred);}
            binding["candidateExtentTruncated"]=json!(deferred>0);
            binding["actualDeferredCompatiblePotentialProducerCount"]=json!(deferred);
            binding["compatiblePotentialProducers"]=json!(admitted);
        }
    }
    Ok(states.into_iter().map(|(row,_)|row).collect())
}
pub(super) fn build(q:&Value,c:&AtomicBool)->R<Value>{let physical=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).min(usize::MAX as u64) as usize;let mut graph=Graph::new(physical/24);let(available,mut current)=sources(&mut graph,q,c)?;graph.budget=physical/8;let accepted=&q["acceptedMeaningExperienceProjection"];if super::experience_acquisition::valid_projection(accepted,q["objective"].as_str().unwrap_or("")){current.extend(accepted["body"]["actualOriginalSourcePins"].as_array().into_iter().flatten().filter_map(|r|r["sourceSha256"].as_str()).filter(|p|hex(p)).map(str::to_owned));}let mechanisms=mechanisms(&mut graph,q,c)?;let mut history=evidence_graph(&mut graph,q,&current,c)?;let memory=memory_retrieval(&mut graph,q,&current,&mut history,c)?;let ranked=closure(&mut graph,&mechanisms,available,&current,&history,c)?;let gap_proposals=add_gaps(&mut graph,q,&current);let mut unknowns=Vec::new();for r in &ranked{for m in r["currentUnknownRequiredRoles"].as_array().into_iter().flatten(){let id=graph.node("unresolved-required-role",&json!([r["artifactDigest"],m["requiredRolePointer"]]),json!({"consumerArtifactDigest":r["artifactDigest"],"requiredRole":m["requiredRolePointer"],"requiredShape":m["requiredAnonymousShape"],"state":"unknown-current-producer"}));if graph.nodes.contains_key(&id){unknowns.push(id);}}}
 let supplied=&q["acceptedMeaningExperienceProjection"];let meaning=if super::experience_acquisition::valid_projection(supplied,q["objective"].as_str().unwrap_or("")){supplied.clone()}else{Value::Null};
 graph.roots.extend(meaning["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for row in meaning["body"]["actualMeaningRoleNodes"].as_array().into_iter().flatten(){let id=graph.node("accepted-original-meaning-role",&json!([meaning["digest"],row]),row.clone());if graph.nodes.contains_key(&id){unknowns.push(id);}}
 let investigation=&q["actualSharedConceptualInvestigation"];
 if sealed(investigation)&&investigation["body"]["schema"]=="asterion.control.source-bound-native-conceptual-investigation/1"&&investigation["body"]["externalEffectsAuthorized"]==false{for row in investigation["body"]["actualFreshConditionalTransferAssessments"].as_array().into_iter().flatten(){if row["sourceContentDisjointFromHistoricalFitAndHeld"]!=true||row["exactOriginalInputRelationDisjointFromHistoricalFitAndHeld"]!=true||row["actualCurrentWorldTruthEstablished"]!=false{continue;}let id=graph.node("fresh-source-scientific-conditional-assessment",&json!([row["actualRetainedExperienceWitnessDigest"],row["actualFreshOriginalComparisons"]]),row.clone());let prior=hash(&json!(["retained-source-experience-witness",row["actualRetainedExperienceId"]]).to_string());if graph.nodes.contains_key(&prior){graph.edge(&id,&prior,"actual-fresh-conditional-mechanism-comparison",Value::Null);}graph.roots.extend(row["priorSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for current in row["actualFreshOriginalComparisons"].as_array().into_iter().flatten(){if let Some(source)=current["sourceId"].as_str(){graph.roots.insert(source.into());}}}}
 if sealed(investigation)&&investigation["body"]["schema"]=="asterion.control.source-bound-native-conceptual-investigation/1"&&investigation["body"]["externalEffectsAuthorized"]==false{for row in investigation["body"]["actualCrossDomainRoleTransferAssessments"].as_array().into_iter().flatten(){if row["sourceAndInputDisjointFromPriorAndDestinationConstruction"]!=true||row["outcomeUsedToConstructRoleMapping"]!=false||row["actualCurrentWorldTruthEstablished"]!=false{continue;}let mut summary=row.clone();if let Some(o)=summary.as_object_mut(){o.remove("pendingSearch");o.remove("pendingAssessment");if let Some(a)=o.get_mut("actualFrozenStructuralRoleAlternatives").and_then(Value::as_array_mut){for r in a{if let Some(m)=r.as_object_mut(){m.remove("actualFreshContextualRoleBindings");m.remove("actualFreshFieldRoleBindings");}}}}let id=graph.node("fresh-cross-domain-conditional-role-transfer",&json!([row["actualRetainedExperienceWitnessDigest"],row["actualFrozenCandidateMappingManifest"],row["actualIndependentDestinationAssessmentSourceRecords"]]),summary);let prior=hash(&json!(["retained-source-experience-witness",row["actualRetainedExperienceId"]]).to_string());if graph.nodes.contains_key(&prior){graph.edge(&id,&prior,"transferred-native-conditional-proof-role-map",Value::Null);}graph.roots.extend(row["priorSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for current in row["actualInputOnlyRoleCorrespondenceSourceRecords"].as_array().into_iter().flatten().chain(row["actualIndependentDestinationAssessmentSourceRecords"].as_array().into_iter().flatten()){if let Some(source)=current["sourceId"].as_str(){graph.roots.insert(source.into());}}}}

 let agenda=&q["actualUnifiedAcquisitionAgenda"];if sealed(agenda)&&agenda["body"]["schema"]=="asterion.control.unified-native-experience-acquisition-agenda/1"&&agenda["body"]["externalEffectsAuthorized"]==false{graph.roots.extend(agenda["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for row in agenda["body"]["selectedActualWorkLearningTransitions"].as_array().into_iter().flatten(){let e=graph.node("selected-actual-acquisition-transition",&json!([row["taskId"],row["resultPin"]]),row.clone());for id in row["mechanismArtifactDigests"].as_array().into_iter().flatten(){let target=hash(&json!(["executable-competence",id]).to_string());if graph.nodes.contains_key(&target){graph.edge(&e,&target,"observed-acquisition-lifecycle",Value::Null);}}}}
 let body=json!({"schema":SCHEMA,"actualContinualMemoryRetrieval":memory,"acceptedMeaningExperienceProjection":meaning,"currentOriginalSourceContentPins":current,"sourceDependencies":graph.roots,"nodes":graph.nodes.into_values().collect::<Vec<_>>(),"edges":graph.edges,"typedMechanismTransferAlternatives":ranked,"actualCausalGapAcquisitionObligations":gap_proposals,"unknownRoleNodes":unknowns,"searchCompleteWithinNativeExtent":!graph.incomplete,"actualResourceAdmittedGraphBytes":graph.used,"actualGraphReservationBytes":graph.budget,"actualDeferredGraphExtent":graph.deferred,"historicalValuesRetained":false,"currentSemanticBindingEstablished":false,"currentOutcomeEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false});Ok(seal(body))}
const GAP:&str="asterion.control.actual-native-unfulfilled-competence-observation/1";
fn atom_shape(a:&Value)->Value{let signature=experience_role_transfer::relation(a);let args=a["arguments"].as_array().into_iter().flatten().map(|v|value_shape(v,0).unwrap_or(json!({"kind":"unresolved"}))).collect::<Vec<_>>();json!({"actualPredicateSymbol":a["predicate"],"typedArgumentRoles":args,"explicitNegation":a["negative"]==true,"actualValueFreeRelationalRoleSignature":signature})}
pub(super) fn causal_gap_record(result:&Value,objective:&str,source_rows:&Value,source_roots:&Value)->Option<Value>{let gaps=&result["actualCausalCompetenceGaps"];if result["state"]!="unresolved"||result["hostAuthorityGranted"]!=false||gaps["stateIsHypotheticalSearchState"]!=true||gaps["authorityGranted"]!=false||gaps["additionalCompetenceOrObservationRequired"]!=true{return None;}let mut roots=source_roots.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let mut witness=BTreeSet::new();for r in source_rows.as_array().into_iter().flatten(){if let Some(id)=r["sourceId"].as_str(){roots.insert(id.into());}witness.extend(pins(r));}
 let mut unknowns=Vec::new();for r in gaps["actualUnfulfilledObjectiveGaps"].as_array().into_iter().flatten(){if r["negativeWorldClaim"]!=false||r["sourceBounded"]!=true{continue;}let target=atom_shape(&r["unfulfilledObjective"]);if target["actualPredicateSymbol"].as_str().is_none(){continue;}let producers=r["candidateProducers"].as_array().into_iter().flatten().map(|p|{roots.extend(p["originalSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));json!({"actualOriginalCandidateOperator":p["operator"],"originalSourceDependencies":p["originalSources"],"operatorIndependentlyQualified":p["operatorIndependentlyQualified"],"missingPrerequisiteRoles":p["remainingPrerequisites"].as_array().into_iter().flatten().map(|r|json!({"role":atom_shape(&r["atom"]),"hypotheticalSearchGapState":r["state"]})).collect::<Vec<_>>(),"authorityGranted":false})}).collect::<Vec<_>>();unknowns.push(json!({"unfulfilledObjectiveRole":target,"candidateProducers":producers,"missingAcquiredProducer":r["missingAcquiredProducer"],"requiredObservationOrCompetenceOutcomeShape":{"kind":"boolean"},"negativeWorldObservationEstablished":false}));}
 let mut backward=Vec::new();for a in result["actualBackwardAcquisitionAlternatives"].as_array().into_iter().flatten(){if a["evidenceRequired"]!=true||a["hypothesesAreFacts"]!=false{continue;}let required=a["requirements"].as_array().into_iter().flatten().map(|r|{let mut role=atom_shape(&r["atom"]);role["actualRequirementKind"]=r["kind"].clone();role}).filter(|r|r["actualPredicateSymbol"].is_string()).collect::<Vec<_>>();if required.is_empty(){continue;}
 let actions=a["originalActions"].as_array().into_iter().flatten().map(|p|{roots.extend(p["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));json!({"actualOriginalCandidateOperator":p["operator"],"originalSourceDependencies":p["sources"],"historicalActionBindingsRetained":false})}).collect::<Vec<_>>();backward.push(json!({"typedMissingRequirements":required,"candidateOriginalActions":actions,"evidenceRequired":true,"hypothesesAreFacts":false,"actualOutcomeEstablished":false,"externalEffectsAuthorized":false}));}
 if unknowns.is_empty(){return None;}Some(seal(json!({"schema":GAP,"actualBackwardAcquisitionAlternatives":backward,"originalObjectiveDigest":hash(objective),"actualNativeSearchGapDigest":hash(&gaps.to_string()),"sourceDependencies":roots,"originalIndependentSourcePins":witness,"actualUnfulfilledTypedRoles":unknowns,"stateWasHypotheticalSearchState":true,"historicalValuesRetained":false,"actualWorldOutcomeEstablished":false,"externalEffectsAuthorized":false})))}
fn add_gaps(g:&mut Graph,q:&Value,current:&BTreeSet<String>)->Vec<Value>{
 let objective=q["objective"].as_str().map(hash);let meaning=&q["acceptedMeaningExperienceProjection"];
 let accepted=super::experience_acquisition::valid_projection(meaning,q["objective"].as_str().unwrap_or(""));
 let roles=if accepted{meaning["body"]["actualMeaningRoleNodes"].as_array().map(Vec::as_slice).unwrap_or(&[])}else{&[]};
 let mut groups=BTreeMap::<String,Value>::new();
 for p in q["actualCausalGapLedger"].as_array().into_iter().flatten(){
  if !sealed(p){continue;}let b=&p["body"];if b["schema"]!=GAP||b["historicalValuesRetained"]!=false||b["actualWorldOutcomeEstablished"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
  let historical=b["originalIndependentSourcePins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let same_objective=objective.as_deref()==b["originalObjectiveDigest"].as_str();
  let disjoint=experience_role_transfer::independent_pins(&b["originalIndependentSourcePins"],current).is_some();
  for r in b["actualUnfulfilledTypedRoles"].as_array().into_iter().flatten(){
   let historical_role=&r["unfulfilledObjectiveRole"];let signature=&historical_role["actualValueFreeRelationalRoleSignature"];
   let matches=roles.iter().filter(|m|m["expressionKind"]=="desired-typed-native-relation"&&m["currentGoalDesiredRole"]==true&&m["actualCurrentWorldTruthEstablished"]==false&&experience_role_transfer::exact_correspondence(signature,&m["actualValueFreeRelationalRoleSignature"])).collect::<Vec<_>>();
   if !same_objective&&(!disjoint||matches.is_empty()){continue;}
   g.roots.extend(b["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
   let role=g.node("actual-unfulfilled-objective-requirement",&json!([p["digest"],historical_role]),json!({"unfulfilledTypedRole":historical_role,"actualSearchGapEvidenceDigest":p["digest"],"state":"unknown-observation-or-competence","negativeWorldClaim":false,"sourceDependencies":b["sourceDependencies"]}));
   for producer in r["candidateProducers"].as_array().into_iter().flatten(){let n=g.node("candidate-transition-mechanism",&producer["actualOriginalCandidateOperator"],producer.clone());g.edge(&n,&role,"possible-producer-requires-new-evidence",Value::Null);}
   // Multiple current expression roles are preserved separately and remain
   // partial obligations for independent acquisition, never whole-goal claims.
   let selected=if matches.is_empty(){vec![Value::Null]}else{matches.into_iter().cloned().collect()};
   for m in selected{
    let current_id=if m.is_null(){historical_role.clone()}else{json!([m["meaningExpressionId"],m["actualValueFreeRelationalRoleSignature"],m["actualConditionExpressionIds"],m["actualConstraintExpressionIds"]])};
    let identity=hash(&json!([objective,current_id]).to_string());
    let witness=json!({"historicalOriginalObjectiveDigest":b["originalObjectiveDigest"],"actualCausalGapWitnessDigest":p["digest"],"historicalUnfulfilledRole":historical_role,
       "originalIndependentSourcePins":historical,"actualHistoricalCandidateProducers":r["candidateProducers"],"actualHistoricalMissingProducer":r["missingAcquiredProducer"],
       "actualHistoricalSourceDependencies":b["sourceDependencies"],"exactOriginalObjectiveRepeated":same_objective,"sourceContentDisjoint":disjoint});
    let row=groups.entry(identity.clone()).or_insert_with(||json!({"actualUnfulfilledRoleNode":role,"actualCurrentRoleObligationIdentity":identity,"actualOriginalObjectiveDigest":objective,"actualCausalGapWitnessDigest":p["digest"],
       "unfulfilledObjectiveRole":historical_role,"requiredOutputShape":r["requiredObservationOrCompetenceOutcomeShape"],"missingAcquiredProducer":r["missingAcquiredProducer"],
       "candidateProducers":[],"actualBackwardAcquisitionAlternatives":[],"sourceDependencies":[],"originalIndependentSourcePins":[],
       "actualCurrentAcceptedMeaningRole":m,"actualCurrentMeaningProjectionDigest":meaning["digest"],"actualPriorFailureTransferIsConditional":!same_objective,"historicalFailureDoesNotEstablishCurrentFailure":true,
       "actualHistoricalSourceGapWitnesses":[],"currentSourceContentOverlap":false,"freshOriginalConstructionAndIndependentEvaluationRequired":true,
       "actualOutcomeEstablished":false,"externalEffectsAuthorized":false}));
    // If any source exposed an actual producer, the same general role is not
    // declared missing outright. Its observed prerequisites still guide work.
    row["missingAcquiredProducer"]=json!(row["missingAcquiredProducer"]==true&&r["missingAcquiredProducer"]==true);
    row["currentSourceContentOverlap"]=json!(row["currentSourceContentOverlap"]==true||!disjoint);
    row["actualPriorFailureTransferIsConditional"]=json!(row["actualPriorFailureTransferIsConditional"]==true&&!same_objective);
    for(key,source)in [("candidateProducers",&r["candidateProducers"]),("actualBackwardAcquisitionAlternatives",&b["actualBackwardAcquisitionAlternatives"]),("sourceDependencies",&b["sourceDependencies"]),("originalIndependentSourcePins",&b["originalIndependentSourcePins"])]{
      if let Some(out)=row[key].as_array_mut(){for v in source.as_array().into_iter().flatten(){if !out.contains(v){out.push(v.clone());}}}
    }
    if let Some(out)=row["actualHistoricalSourceGapWitnesses"].as_array_mut(){if !out.contains(&witness){out.push(witness);}}
   }
  }
 }
 groups.into_values().collect()
}
pub(super) fn priorities(graph:&Value)->BTreeMap<String,i64>{if !sealed(graph)||graph["body"]["schema"]!=SCHEMA||graph["body"]["externalEffectsAuthorized"]!=false||graph["body"]["currentOutcomeEstablished"]!=false{return BTreeMap::new();}let rows=graph["body"]["typedMechanismTransferAlternatives"].as_array().map(Vec::as_slice).unwrap_or(&[]);rows.iter().enumerate().filter_map(|(i,r)|Some((r["artifactDigest"].as_str()?.to_owned(),(rows.len().saturating_sub(i).min(96))as i64))).collect()}
/// Acquisition uses current fit interface structure only, not held outcome
/// values. Reuses all admitted original programs in a deterministic order
/// favoring compatible native roles; semantic/oracle selection is unchanged.
/// A current goal may only use historical outcome abstractions whose
/// original evidence is disjoint from its protected fresh assessment. The
/// host-reopened original Work case identities augment, not replace, the
/// existing independently reviewed conversational memory.
pub(super) fn structural_scope_prior_ledger(q:&Value,protected:&BTreeSet<String>)->Value{
 let memory=&q["actualContinualExperienceMemory"];let b=&memory["body"];
 let mut rows=Vec::new();let mut seen=BTreeSet::new();
 let prior=if sealed(memory)&&b["schema"]=="asterion.control.source-unified-continual-experience/1"&&b["externalEffectsAuthorized"]==false{b["witnesses"].as_array().cloned().unwrap_or_default()}else{vec![]};
 for row in prior.into_iter().chain(q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().cloned()).chain(executable_experience::reopened_outcome_witnesses(q)){
  let mut body=row.clone();let Some(pin)=body.as_object_mut().and_then(|o|o.remove("witnessDigest"))else{continue;};
  let content=row["originalEvidenceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|hex(x)).map(str::to_owned).collect::<BTreeSet<_>>();
  if pin!=hash(&body.to_string())||row["familyDigest"]!=hash(&row["typedFamily"].to_string())||row["historicalValuesRetained"]!=false||row["externalEffectsAuthorized"]!=false||content.is_empty()||!content.is_disjoint(protected){continue;}
  if let Some(id)=row["experienceId"].as_str(){if seen.insert(id.to_owned()){rows.push(row);}}
 }
 let mut ledger=selective_competence::build(&rows);
 if q["actualHostNativeCaseCoverageTransportComplete"]==false||b["actualSelectiveMechanismCompetition"]["body"]["actualCoverageTransportIncomplete"]==true{
  ledger["body"]["actualCoverageTransportIncomplete"]=json!(true);ledger["body"]["actualCumulativeExactSourceMechanismCompetition"]["actualRecoverablePredecessorProposals"]=json!([]);ledger["digest"]=json!(hash(&ledger["body"].to_string()));
 }ledger
}
fn current_scope_features(cap:&Value,mapping:&Value,fit:&[Value])->Option<Vec<BTreeSet<String>>>{
 // The original portable capsule wraps a single acquired program in
 // its native stage graph; case witnesses describe the program's actual
 // external argument, not the outer graph-stage envelope.
 let [stage]=cap["body"]["stages"].as_array()?.as_slice()else{return None;};let fields=stage["inputShape"]["fields"].as_object()?;if fields.is_empty()||fit.is_empty(){return None;}
 let roles=mapping["inputRoles"].as_array()?.iter().filter_map(|r|Some((r["role"].as_str()?.to_owned(),r["shape"].clone()))).collect::<BTreeMap<_,_>>();
 let mut alternatives=BTreeMap::<String,Vec<String>>::new();let mut relation_projection_unambiguous=true;
 for(name,target)in fields{
  let mut options=roles.iter().filter(|(_,source)|super::native_skill::compatible(source,target)).map(|(r,_)|r.clone()).collect::<Vec<_>>();
  if options.contains(name){options.retain(|r|r==name);}
  if options.is_empty(){if target["optional"]==true{continue;}return None;}
  // Anonymous topology is invariant under ambiguous correspondences only
  // when every alternative has the same structural observations in every
  // current original construction record. Otherwise scope reuse is unknown.
  let exemplar=options.first()?;if options.iter().skip(1).any(|role|fit.iter().any(|r|r["input"].get(role).map(executable_scope_learning::structural_features)!=r["input"].get(exemplar).map(executable_scope_learning::structural_features))){return None;}
  if options.iter().skip(1).any(|role|fit.iter().any(|r|r["input"].get(role)!=r["input"].get(exemplar))){relation_projection_unambiguous=false;}
  alternatives.insert(name.clone(),options);
 }
 fn augment(port:&str,options:&BTreeMap<String,Vec<String>>,assignment:&mut BTreeMap<String,String>,seen:&mut BTreeSet<String>)->bool{
  let Some(rows)=options.get(port)else{return false;};for role in rows{if !seen.insert(role.clone()){continue;}let prior=assignment.get(role).cloned();if prior.as_ref().is_none_or(|old|augment(old,options,assignment,seen)){assignment.insert(role.clone(),port.to_owned());return true;}}false
 }
 let mut assignment=BTreeMap::new();let mut ports=alternatives.keys().cloned().collect::<Vec<_>>();ports.sort_by_key(|r|(alternatives[r].len(),r.clone()));for port in ports{if !augment(&port,&alternatives,&mut assignment,&mut BTreeSet::new()){return None;}}
 let mut result=Vec::new();for row in fit{let mut input=BTreeMap::new();for(role,port)in &assignment{if let Some(value)=row["input"].get(role){input.insert(port.clone(),value.clone());}else if fields[port]["optional"]!=true{return None;}}
  result.push(if relation_projection_unambiguous{executable_scope_learning::features(&json!(input))}else{executable_scope_learning::structural_features(&json!(input))});
 }Some(result)
}
pub(super) fn rank_skill_references_with_structural_scope<'a>(skills:&'a Value,mapping:&Value,ledger:&Value,fit:&[Value])->Vec<(&'a str,&'a Value)>{rank_skill_references(skills,mapping,ledger,Some(fit))}
pub(super) fn rank_skills(skills:&Value,mapping:&Value)->Vec<(String,Value)>{rank_skills_with_evidence(skills,mapping,&Value::Null)}
pub(super) fn rank_skills_with_evidence(skills:&Value,mapping:&Value,ledger:&Value)->Vec<(String,Value)>{rank_skill_references_with_evidence(skills,mapping,ledger).into_iter().map(|(name,cap)|(name.to_owned(),cap.clone())).collect()}
pub(super) fn rank_skill_references_with_evidence<'a>(skills:&'a Value,mapping:&Value,ledger:&Value)->Vec<(&'a str,&'a Value)>{rank_skill_references(skills,mapping,ledger,None)}
fn rank_skill_references<'a>(skills:&'a Value,mapping:&Value,ledger:&Value,fit:Option<&[Value]>)->Vec<(&'a str,&'a Value)>{
 let input=mapping["inputRoles"].as_array().into_iter().flatten().filter_map(|r|canonical_shape(&r["shape"],0)).collect::<Vec<_>>();let expected=canonical_shape(&mapping["outputShape"],0);let models=&ledger["body"]["actualExecutableStructuralScopeModels"];
 let valid_scope=sealed(ledger)&&ledger["body"]["actualCoverageTransportIncomplete"]!=true;
 let mut rows=skills.as_object().into_iter().flatten().map(|(name,cap)|{let mut hit=0usize;let mut needed=0usize;let mut unknown=0usize;for s in cap["body"]["stages"].as_array().into_iter().flatten(){if let Some(shape)=canonical_shape(&s["outputShape"],0){if expected.as_ref().is_some_and(|x|compatible(&shape,x,0)){hit+=1;}if input.iter().any(|x|compatible(x,&shape,0)||compatible(&shape,x,0)){hit+=1;}}
 if let Some(fields)=s["inputShape"]["fields"].as_object(){for shape in fields.values().filter_map(|x|canonical_shape(x,0)){needed+=1;if !input.iter().any(|x|compatible(x,&shape,0)){unknown+=1;}}}}
 let id=cap["digest"].as_str();let disposition=id.map(|id|selective_competence::priority(ledger,id)).unwrap_or((false,false));
 let scope=if valid_scope{fit.and_then(|rows|id.filter(|id|models.as_array().is_some_and(|a|a.iter().any(|r|r["body"]["artifactIdentity"]==*id))).and_then(|id|current_scope_features(cap,mapping,rows).and_then(|features|executable_scope_learning::disposition(models,id,&features))))}else{None};
 let scope_rank=match scope{Some(true)=>0,Some(false)=>2,None=>1};let broad_counterexample=scope!=Some(true)&&disposition.1;
 // Type compatibility always precedes a conditional historical preference.
 // No original counterexample disqualifies a different structural scope.
 ((std::cmp::Reverse(hit),unknown,needed,disposition.0,scope_rank,broad_counterexample,name.as_str()),name.as_str(),cap)}).collect::<Vec<_>>();rows.sort_by_key(|r|r.0);rows.into_iter().map(|(_,n,c)|(n,c)).collect()
}
fn compact_incumbent_competition(c:&Value)->Value{if c["schema"]!="asterion.control.actual-fresh-executable-competence-competition/1"{return Value::Null;}json!({"schema":c["schema"],"actualOriginalCompetitionDigest":hash(&c.to_string()),"actualHistoricalRegressionReceipt":c["actualHistoricalRegressionReceipt"],"actualCumulativeHistoricalNonregressionBasis":c["actualCumulativeHistoricalNonregressionBasis"],"actualIndependentlyBoundHistoricalMechanismPreservationDigest":c["actualIndependentlyBoundHistoricalMechanismPreservation"]["digest"],"actualIndependentlyBoundHistoricalMechanismsPreserved":c["actualIndependentlyBoundHistoricalMechanismPreservation"]["body"]["actualCompleteHistoricallyQualifiedMechanismPreservation"],"candidateProgramDigest":c["candidateProgramDigest"],"candidateIndependentResultDigest":c["candidateIndependentResultDigest"],"freshIndependentEvidenceDigest":c["freshIndependentEvidenceDigest"],"candidatePassedAllFreshOriginalCases":c["candidatePassedAllFreshOriginalCases"],"newIndependentBehavioralOrMeasuredExecutionBenefitEstablished":c["newIndependentBehavioralOrMeasuredExecutionBenefitEstablished"],"exactImprovedIncumbentCapsuleDigest":c["exactImprovedIncumbentCapsuleDigest"],"activationAuthorized":c["activationAuthorized"],"externalEffectsAuthorized":c["externalEffectsAuthorized"],"actualSameFreshSourceCompetitorComparisons":c["actualSameFreshSourceCompetitorComparisons"].as_array().into_iter().flatten().map(|r|json!({"retainedCapsuleDigest":r["retainedCapsuleDigest"],"actualOriginalFitAllMatched":r["actualOriginalFitAllMatched"],"exactSameExternalRoleContract":r["exactSameExternalRoleContract"],"actualIndependentAssessmentPassed":r["actualIndependentAssessmentPassed"],"actualIndependentEvidenceDigest":r["actualIndependentEvidenceDigest"],"actualIndependentResultDigest":r["actualIndependentResultDigest"],"actualIndependentExecutableCaseStudy":r["actualIndependentExecutableCaseStudy"],"actualIncumbentComparisonConstructionContentPins":r["actualIncumbentComparisonConstructionContentPins"],"actualComparedProgramDigest":r["actualComparedProgramDigest"]})).collect::<Vec<_>>()})}
pub(super) fn acquired_outcome(artifact:&Value,candidate:&Value,assessment:&Value,mapping:&Value,source_rows:&[Value],inherited:&BTreeSet<String>,competition:&Value,observations:&Value,abstraction_study:&Value,already_assessed_cases:Option<&Value>)->R<Value>{let program=candidate["programDigest"].clone();let verified=assessment["state"]=="evaluated"&&assessment["programDigest"]==program;let passed=verified&&assessment["passed"]==true;let roots=source_rows.iter().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();let fit=source_rows.iter().filter(|r|r["supportKind"]=="construction"||r["supportKind"]=="source-operator").flat_map(pins).chain(inherited.iter().filter(|p|hex(p)).cloned()).collect::<BTreeSet<_>>();let held=source_rows.iter().filter(|r|r["supportKind"]=="independent-assessment").flat_map(pins).collect::<BTreeSet<_>>();let independent=passed&&!held.is_empty()&&held.is_disjoint(&fit);let exact_cases=if let Some(study)=already_assessed_cases{if study.is_object()&&(!sealed(study)||study["body"]["actualEvaluatedProgramDigest"]!=program||study["body"]["actualNativeAssessmentDigest"]!=assessment["resultDigest"]||study["body"]["actualOriginalFrozenAssessmentEvidenceDigest"]!=assessment["evidenceDigest"]){return Err("E_INTEGRITY: prequalified exact executable source cases changed".into());}study.clone()}else if verified&&!held.is_empty()&&held.is_disjoint(&fit){executable_case_identity::assessed_cases(assessment,observations,source_rows,mapping,&fit)?}else{Value::Null};let macro_outcome=super::goal_competence_acquisition::actual_selected_abstraction_carrier_outcome(abstraction_study,candidate,assessment,&fit,&held,&exact_cases)?;let inputs=mapping["inputRoles"].as_array().into_iter().flatten().filter_map(|r|canonical_shape(&r["shape"],0)).collect::<Vec<_>>();let output=canonical_shape(&mapping["outputShape"],0);let role_map=super::goal_workflow_discovery::acquired_role_transfer::record(candidate,assessment,mapping,&fit,&held);Ok(seal(json!({"schema":OUTCOME,"mechanismArtifactDigest":artifact["digest"],"nativeProgramDigest":program,"anonymousInputRoles":inputs,"anonymousOutputRole":output,"actualNativeAssessmentDigest":assessment["resultDigest"],"actualFrozenAssessmentEvidenceDigest":assessment["evidenceDigest"],"actualEvaluationEstablished":verified,"actualIndependentExecutableCaseStudy":exact_cases,"actualAbstractProductionOutcomeStudy":macro_outcome,"actualAcquiredSourceProcedureRoleMap":role_map,"independentActualBehaviorPassed":independent,"independentActualBehaviorFailed":verified&&assessment["passed"]==false&&!held.is_empty()&&held.is_disjoint(&fit),"originalIndependentSourcePins":held,"originalConstructionSourcePins":fit,"sourceDependencies":roots,"exactNativeIncumbentComparison":compact_incumbent_competition(competition),"actualIndependentIncumbentCompetitionDigest":if competition.is_object(){json!(hash(&competition.to_string()))}else{Value::Null},"recoverablePredecessorArtifactDigest":competition["exactImprovedIncumbentCapsuleDigest"],"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false})))}

pub(super) type PortLink=(String,String,String,String);
/// Read only sealed current structural producer proposals. They can order
/// exact live typed search but never replace named role matching or prove
/// successful execution. Missing/truncated links are not negative evidence.
fn typed_link_rows(body:&Value)->Vec<Value>{
    let mut out=BTreeMap::<PortLink,u64>::new();
    for consumer in body["typedMechanismTransferAlternatives"].as_array().into_iter().flatten(){
        let Some(target)=consumer["artifactDigest"].as_str()else{continue;};
        if consumer["currentSemanticRoleBindingEstablished"]!=false||consumer["currentOutcomeEstablished"]!=false{continue;}
        for role in consumer["currentTypedRoleProducerAlternatives"].as_array().into_iter().flatten(){
            let Some(input)=role["requiredRolePointer"].as_str()else{continue;};
            for producer in role["compatiblePotentialProducers"].as_array().into_iter().flatten(){
                let(Some(artifact),Some(output),Some(path))=(producer["actualPotentialProducerArtifact"].as_str(),producer["actualPotentialProducerOutputRole"].as_str(),producer["possibleMechanismPath"].as_array())else{continue;};
                if producer["semanticBindingEstablished"]!=false||producer["actualOriginalObservation"]!=false||
                    artifact==target||path.last().and_then(Value::as_str)!=Some(artifact)||path.iter().any(|id|id==target){continue;}
                let link=(artifact.into(),output.into(),target.into(),input.into());
                let cost=path.len() as u64;out.entry(link).and_modify(|v|*v=(*v).min(cost)).or_insert(cost);
            }
        }
    }
    out.into_iter().map(|((a,ap,b,bp),depth)|json!({"actualPotentialProducerArtifact":a,"actualPotentialProducerOutputRole":ap,
        "actualPotentialConsumerArtifact":b,"actualPotentialConsumerInputRole":bp,"actualAcyclicProducerWitnessDepth":depth,
        "currentSemanticBindingEstablished":false,"currentOutcomeEstablished":false})).collect()
}
pub(super) fn typed_link_priorities(graph:&Value)->BTreeMap<PortLink,u64>{
    let b=&graph["body"];
    if !sealed(graph)||b["schema"]!=SCHEMA||b["externalEffectsAuthorized"]!=false||b["currentOutcomeEstablished"]!=false{return BTreeMap::new();}
    let rows=b["actualCurrentTypedProducerLinks"].as_array().cloned().unwrap_or_else(||typed_link_rows(b));
    rows.iter().filter_map(|r|{
        if r["currentSemanticBindingEstablished"]!=false||r["currentOutcomeEstablished"]!=false{return None;}
        let a=r["actualPotentialProducerArtifact"].as_str()?;let ap=r["actualPotentialProducerOutputRole"].as_str()?;
        let b=r["actualPotentialConsumerArtifact"].as_str()?;let bp=r["actualPotentialConsumerInputRole"].as_str()?;
        let depth=r["actualAcyclicProducerWitnessDepth"].as_u64()?;
        if depth==0||a==b{return None;}
        Some(((a.into(),ap.into(),b.into(),bp.into()),64u64.saturating_sub(depth).max(1)))
    }).collect()
}
/// Retain a bounded planning view linked to the full live graph. Native
/// symbolic planner and exact goal binder use the selected alternatives;
/// the larger evidence graph is never copied into each search checkpoint.
pub(super) fn planning_view(graph:&Value)->Value{if !sealed(graph)||graph["body"]["schema"]!=SCHEMA{return Value::Null;}let b=&graph["body"];seal(json!({"schema":SCHEMA,"originalLiveExperienceGraphDigest":graph["digest"],"acceptedMeaningExperienceProjection":b["acceptedMeaningExperienceProjection"],"actualContinualMemoryRetrieval":b["actualContinualMemoryRetrieval"],"currentOriginalSourceContentPins":b["currentOriginalSourceContentPins"],"sourceDependencies":b["sourceDependencies"],"typedMechanismTransferAlternatives":b["typedMechanismTransferAlternatives"].as_array().into_iter().flatten().map(|r|json!({"artifactDigest":r["artifactDigest"],"currentUnknownRequiredRoleCount":r["currentUnknownRequiredRoleCount"],"currentTypeClosureDepth":r["currentTypeClosureDepth"],"currentOriginalDirectRoleCount":r["currentOriginalDirectRoleCount"],"actualLiveReviewedProjectCompetence":r["actualLiveReviewedProjectCompetence"],"currentSemanticRoleBindingEstablished":false,"currentOutcomeEstablished":false})).collect::<Vec<_>>(),"actualCurrentTypedProducerLinks":typed_link_rows(b),"actualCausalGapAcquisitionObligations":b["actualCausalGapAcquisitionObligations"],"actualGraphNodeCount":b["nodes"].as_array().map_or(0,Vec::len),"actualGraphEdgeCount":b["edges"].as_array().map_or(0,Vec::len),"searchCompleteWithinNativeExtent":b["searchCompleteWithinNativeExtent"],"historicalValuesRetained":false,"currentSemanticBindingEstablished":false,"currentOutcomeEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false}))}
pub(super) fn acquisition_gap_choices(draft:&Value)->Vec<Value>{
 let b=&draft["body"];if !sealed(draft)||b["status"]!="workflow-competence-unresolved"{return vec![];}
 let Some(objective)=b["originalObjective"].as_str()else{return vec![];};let digest=hash(objective);
 b["actualUnifiedExperienceAcquisitionObligations"].as_array().into_iter().flatten().filter(|r|r["actualOriginalObjectiveDigest"]==digest&&r["missingAcquiredProducer"]==true&&r["freshOriginalConstructionAndIndependentEvaluationRequired"]==true&&r["actualOutcomeEstablished"]==false&&r["externalEffectsAuthorized"]==false).cloned().collect()
}
pub(super) fn selected_gap_basis(draft:&Value)->Option<Value>{let mut choices=acquisition_gap_choices(draft);if choices.len()==1{choices.pop()}else{None}}
pub(super) fn selected_gap_target(draft:&Value)->Option<(String,Value)>{let row=selected_gap_basis(draft)?;Some((row["unfulfilledObjectiveRole"]["actualPredicateSymbol"].as_str()?.to_owned(),row["requiredOutputShape"].clone()))}
