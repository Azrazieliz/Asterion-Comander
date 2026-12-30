//! Compose independently qualified native computations rather than expanding
//! the developer's fixed opcode vocabulary. Original qualification grants a
//! typed, pure grammar production, not qualification of its new consumer.
//! Each emitted relation retains only the *reachable* donor lineage.
use super::{engineering,native_skill,hash,strings,spec_valid};
use crate::cognition::goal_competence_acquisition;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
const SCHEMA:&str="asterion.control.independently-qualified-computation-operand/1";
fn pins(s:&Value)->BTreeSet<String>{strings(&s["actualOriginalQualificationContentPins"])}
fn roots(s:&Value)->BTreeSet<String>{strings(&s["actualOriginalQualificationRoots"])}
fn item(program:&Value,signature:BTreeMap<String,String>,result:&str,content:BTreeSet<String>,roots:BTreeSet<String>,proof:Value,kind:&str)->R<Option<Value>>{
 if signature.is_empty()||content.is_empty()||roots.is_empty()||!proof.is_object(){return Ok(None);}
 engineering::validate_owned_execution(program)?;
 let digest=engineering::digest("control.engineering.source",program)?;
 let anchor=hash(&json!([kind,digest,signature,result]).to_string());
 Ok(Some(json!({"schema":SCHEMA,"actualOperandIdentity":anchor,"actualOriginalIndependentlyQualifiedProgramDigest":digest,"program":program,"operandTypes":signature,"resultType":result,"actualOriginalQualificationContentPins":content,"actualOriginalQualificationRoots":roots,"actualOriginalQualificationProof":proof,"historicalValuesRetained":false,"externalEffectsAuthorized":false})))
}
pub(super) fn peer(q:&Value)->R<Option<Value>>{
 let spec=&q["actualInventedRepresentation"];if q["qualified"]!=true||q["actualComputedContextPeerRelation"]!=true||!spec_valid(spec){return Ok(None);}
 let mut signature=BTreeMap::new();for(i,role)in spec["actualAnonymousInputRoleDescriptors"].as_array().into_iter().flatten().enumerate(){let Some(kind)=role["actualAnonymousValueKind"].as_str()else{return Ok(None);};for side in ['l','r']{signature.insert(format!("{side}{i}"),kind.to_owned());}}
 item(&spec["actualOwnedPeerRelationProgram"],signature,"boolean",strings(&q["actualAllQualificationContentPins"]),strings(&q["sourceDependencies"]),json!({"actualOriginalCandidateDigest":q["candidateDigest"],"actualOriginalFrozenRepresentationDigest":q["actualFrozenRepresentationDigest"],"fitOutcomeWitnessDigests":q["fitOutcomeWitnessDigests"],"independentHeldOutcomeWitnessDigests":q["independentHeldOutcomeWitnessDigests"]}),"native-peer-relation")
}
/// Existing Work has independently qualified anonymous cross-family
/// operators as well. Admit their exact portable operator rather than the
/// application wrapper or its owner-named fields/defaults.
pub(super) fn behavioral(catalog:&Value)->R<Vec<Value>>{
 let mut out=Vec::new();for cap in catalog.as_object().into_iter().flatten().map(|(_,v)|v){
  if native_skill::validate_capsule(cap).is_err(){continue;}
  for stage in cap["body"]["stages"].as_array().into_iter().flatten(){
   let Some(m)=stage.get("actualQualifiedBehavioralOperatorManifest")else{continue;};if goal_competence_acquisition::validate_behavioral_operator_manifest(stage,m).is_err(){continue;}let b=&m["body"];
   let Some(role)=stage["actualIndependentObservedInterfaceExpansion"]["body"]["actualOutputRecordRole"].as_str()else{continue;};let result=match stage["outputShape"]["fields"][role]["kind"].as_str(){Some("record")=>"object",Some("integer")=>"integer",Some("number")=>"number",Some("string")=>"string",Some("boolean")=>"boolean",Some("array")=>"array",Some("null")=>"null",_=>continue};
   let mut signature=BTreeMap::new();for r in b["actualCanonicalRoleContract"].as_array().into_iter().flatten(){if let(Some(k),Some(t))=(r["role"].as_str(),r["type"].as_str()){signature.insert(k.to_owned(),t.to_owned());}}
   let mut content=strings(&cap["body"]["originalSourceContentPins"]);let mut deps=strings(&cap["body"]["derivedSkillSources"]);deps.extend(cap["body"]["creationSource"].as_str().map(str::to_owned));deps.extend(stage["sourceRoot"].as_str().map(str::to_owned));for r in stage["originalEvidenceSources"].as_array().into_iter().flatten(){content.extend(r["sourceSha256"].as_str().map(str::to_owned));content.extend(strings(&r["originalIndependentWitnessSha256s"]));deps.extend(r["sourceId"].as_str().map(str::to_owned));}
   let family=&b["actualOriginalSourceFamilyBasis"];for k in ["first","second"]{content.extend(strings(&family[k]["actualCompleteOriginalSourceContentPins"]));content.extend(strings(&family[k]["actualIndependentOutcomeContentPins"]));deps.extend(strings(&family[k]["actualCompleteOriginalSourceRoots"]));}
   if let Some(v)=item(&b["operatorProgram"],signature,result,content,deps,json!({"actualOriginalCapsuleDigest":cap["digest"],"actualIndependentlyQualifiedOperatorManifestDigest":m["digest"],"actualOriginalWholeOutcomeDigest":b["actualIndependentWholeOutcomeResultDigest"]}),"work-behavioral-operator")?{out.push(v);}
  }
 }Ok(out)
}
pub(super) fn admissible(v:&Value,source:&super::Source)->bool{
 v["schema"]==SCHEMA&&v["historicalValuesRetained"]==false&&v["externalEffectsAuthorized"]==false&&!pins(v).is_empty()&&pins(v).is_disjoint(&source.pins)&&!roots(v).is_empty()&&!roots(v).contains(&source.id)&&engineering::digest("control.engineering.source",&v["program"]).ok().as_deref()==v["actualOriginalIndependentlyQualifiedProgramDigest"].as_str()
}
/// Keep the current ordinary inference outside the resident search budget
/// of a potentially very large retained catalogue. A larger renewal can
/// admit additional operators; a deferred inventory is never exhaustion.
pub(super) fn select(source:&super::Source,base:&Value,donors:&[Value],memory:u64)->R<(Vec<Value>,bool)>{
 let mut types=base["productions"].as_array().into_iter().flatten().filter_map(|p|p["resultType"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut eligible=BTreeMap::new();for v in donors.iter().filter(|v|admissible(v,source)){eligible.entry(v["actualOperandIdentity"].as_str().unwrap_or("").to_owned()).or_insert(v);}
 let mut found=Vec::new();let mut extent=0u64;let mut blocked=false;loop{let before=eligible.len();let admitted=eligible.iter().filter(|(_,v)|v["operandTypes"].as_object().is_some_and(|o|o.values().all(|t|t.as_str().is_some_and(|k|types.contains(k))))).map(|(k,_)|k.clone()).collect::<Vec<_>>();
  for key in admitted{let v=eligible.remove(&key).unwrap();let cost=engineering::resident_bytes(v)?.saturating_mul(8);if extent.saturating_add(cost)>memory{blocked=true;continue;}extent+=cost;types.extend(v["resultType"].as_str().map(str::to_owned));found.push(v.clone());}
  if eligible.len()==before{break;}
 }Ok((found,blocked))
}
fn root_name(v:&Value)->R<(BTreeMap<String,Value>,String)>{engineering::link_pure_mechanism(&v["program"],&format!("cumulative-peer-grammar:{}",v["actualOperandIdentity"]))}
/// Type reachability is fixed-point, not direct signature matching. A new
/// relation may compose an acquired computation producing an intermediate
/// type with an entirely different learned computation consuming it.
pub(super) fn augment(base:&Value,donors:&[Value])->R<(Value,BTreeMap<String,Value>)>{
 let mut out=base.clone();let mut available=out["productions"].as_array().into_iter().flatten().filter_map(|p|p["resultType"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut pending=donors.iter().collect::<Vec<_>>();let mut linked=BTreeMap::new();loop{let before=pending.len();let mut deferred=Vec::new();
  for v in pending{let Some(args)=v["operandTypes"].as_object()else{continue;};if !args.values().all(|t|t.as_str().is_some_and(|s|available.contains(s))){deferred.push(v);continue;}let Some(result)=v["resultType"].as_str()else{continue;};let (functions,entry)=root_name(v)?;
   if linked.contains_key(&entry){continue;}let args=args.iter().map(|(k,t)|(k.clone(),json!({"$hole":k,"type":t,"bind":{}}))).collect::<BTreeMap<_,_>>();let template=json!({"op":"call","name":entry,"args":[{"op":"record","fields":args}]});let id=engineering::digest("control.engineering.production",&json!({"type":result,"template":template,"requires":{}}))?;
   let source=format!("independently-qualified-operand:{}",v["actualOperandIdentity"].as_str().unwrap_or(""));let pin=hash(&json!([v["actualOriginalQualificationProof"],v["actualOriginalQualificationContentPins"]]).to_string());out["sourceDigests"][source.as_str()]=json!(pin);
   out["productions"].as_array_mut().ok_or("E_INTEGRITY: native peer grammar productions")?.push(json!({"id":id,"resultType":result,"template":template,"requires":{},"sourceRoots":[source]}));
   for(k,f)in functions{let all=out["functions"].as_object_mut().ok_or("E_INTEGRITY: native peer grammar callable inventory")?;if all.get(&k).is_some_and(|old|old!=&f){return Err("E_INTEGRITY: independent native computation namespace collision".into());}all.insert(k,f);}
   linked.insert(entry,v.clone());available.insert(result.to_owned());
  }
  if deferred.len()==before{break;}pending=deferred;
 }Ok((out,linked))
}
/// Source search emits the whole grammar callable inventory. Restrict an
/// actual candidate to its transitive executable call graph before sealing;
/// unrelated qualified operators never become implied dependencies.
pub(super) fn reachable_program(original:&Value)->R<(Value,BTreeSet<String>)>{
 fn calls(v:&Value,out:&mut BTreeSet<String>)->R<()>{if v["op"]=="const"{return Ok(());}if v["op"]=="call"{out.insert(v["name"].as_str().ok_or("E_INTEGRITY: native learned call identity")?.to_owned());}match v{Value::Array(a)=>for x in a{calls(x,out)?;},Value::Object(o)=>for x in o.values(){calls(x,out)?;},_=>{}}Ok(())}
 let mut todo=BTreeSet::new();calls(&original["body"],&mut todo)?;let mut reachable=BTreeMap::new();while let Some(name)=todo.pop_first(){if reachable.contains_key(&name){continue;}let f=original["functions"].get(&name).ok_or("E_INTEGRITY: learned native call not in actual original source")?;calls(&f["body"],&mut todo)?;reachable.insert(name,f.clone());}
 let names=reachable.keys().cloned().collect();let mut program=original.clone();program["functions"]=json!(reachable);engineering::validate_owned_execution(&program)?;Ok((program,names))
}
pub(super) fn selected(program:&Value,linked:&BTreeMap<String,Value>,reachable:&BTreeSet<String>)->Value{
 json!(linked.iter().filter(|(k,_)|reachable.contains(*k)).map(|(entry,v)|json!({"actualLinkedCallable":entry,"actualLinkedCallableDigest":hash(&program["functions"][entry.as_str()].to_string()),"actualOperandIdentity":v["actualOperandIdentity"],"actualOriginalIndependentlyQualifiedProgramDigest":v["actualOriginalIndependentlyQualifiedProgramDigest"],"actualOriginalQualificationContentPins":v["actualOriginalQualificationContentPins"],"actualOriginalQualificationRoots":v["actualOriginalQualificationRoots"],"actualOriginalQualificationProof":v["actualOriginalQualificationProof"],"historicalValuesRetained":false,"externalEffectsAuthorized":false})).collect::<Vec<_>>())
}
pub(super) fn spec_pins(spec:&Value)->BTreeSet<String>{spec["actualComposedIndependentlyQualifiedOperands"].as_array().into_iter().flatten().flat_map(pins).collect()}
pub(super) fn spec_roots(spec:&Value)->BTreeSet<String>{spec["actualComposedIndependentlyQualifiedOperands"].as_array().into_iter().flatten().flat_map(roots).collect()}

pub(super) fn valid_selected(spec:&Value)->bool{
 let Some(rows)=spec.get("actualComposedIndependentlyQualifiedOperands")else{return true;};let Some(rows)=rows.as_array()else{return false;};let program=&spec["actualOwnedPeerRelationProgram"];let mut seen=BTreeSet::new();
 rows.iter().all(|v|{let Some(entry)=v["actualLinkedCallable"].as_str()else{return false;};seen.insert(entry)&&program["functions"][entry].is_object()&&v["actualLinkedCallableDigest"]==hash(&program["functions"][entry].to_string())&&v["actualOriginalQualificationProof"].is_object()&&!pins(v).is_empty()&&!roots(v).is_empty()&&v["historicalValuesRetained"]==false&&v["externalEffectsAuthorized"]==false})
}
