//! Reopen original source representations in response to an observed scope
//! boundary. These are reviewable acquisition alternatives, not interpretations
//! of the target values, execution permissions or new capability evidence.
use super::{hash,hex,pins,sealed,seal};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

fn spelling(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn charge(work:&mut u64,c:&AtomicBool)->Result<bool,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original capability boundary acquisition".into());}
 if *work==0{return Ok(false);}*work-=1;Ok(true)
}
fn representation(kind:&str)->Option<&'static str>{
 match kind{
  "reviewed-original-document"=>Some("document"),
  "reviewed-original-visual-observation"=>Some("visual"),
  "reviewed-connector-observation"|"reviewed-partner-outcome-observation"=>Some("observed"),
  k if k==crate::cognition::source_acoustic_workflow_fields::KIND=>Some("livePerception"),
  _=>None,
 }
}
fn scope_for<'a>(q:&'a Value,row:&Value)->Option<&'a Value>{
 let mut matching=q["sourceScopes"].as_array()?.iter().filter(|s|s["sourceId"]==row["sourceId"]&&s["scopeDigest"]==row["sourceScopeDigest"]&&s["sourceKind"]==row["sourceKind"]&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false);
 let found=matching.next()?;if matching.next().is_some(){None}else{Some(found)}
}
fn source(q:&Value,row:&Value)->Option<Value>{
 let id=row["sourceId"].as_str().filter(|v|!v.is_empty())?;
 let digest=row["sourceSha256"].as_str().filter(|v|hex(v))?;
 let scope=row["sourceScopeDigest"].as_str().filter(|v|hex(v))?;
 let raw=row["sourceJson"].as_str()?;
 if raw.len()>512*1024||hash(raw)!=digest||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||row["originalSourceOperatorOnly"]==true||row["sourceKind"]=="reviewed-actual-compiler-revision-experience"||scope_for(q,row).is_none(){return None;}
 let lineage=row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|hex(p))).collect::<Option<BTreeSet<_>>>()?;
 Some(json!({"sourceId":id,"sourceKind":row["sourceKind"],"sourceScopeDigest":scope,"sourceSha256":digest,"originalIndependentWitnessSha256s":lineage,"selectedPointers":row["selectedPointers"],"actualProviderReportedOnly":row["providerReportedOnly"]==true||row["sourceKind"]=="reviewed-partner-outcome-observation"}))
}
fn kind(v:&Value)->&'static str{match v{Value::Null=>"unknown",Value::Bool(_)=>"boolean",Value::Number(n) if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"collection",Value::Object(_)=>"record"}}
fn compatible_kind(required:&Value,observed:&str)->bool{
 if observed=="unknown"{return false;}
 match required["kind"].as_str().or_else(||required["type"].as_str()){
  Some("number")=>matches!(observed,"integer"|"number"),
  Some("array"|"list"|"collection")=>observed=="collection",
  Some("object"|"record")=>observed=="record",
  Some(k @ ("integer"|"boolean"|"string"))=>k==observed,
  _=>true,
 }
}
#[derive(Default)]
struct Schema{direct:BTreeSet<String>,interfaces:Vec<Value>,complete:bool}
/// Full pointers retain original record identity. Only field identities and
/// structural kinds enter this inventory. In particular an independent
/// Boolean outcome's true/false value is never inspected or exposed here.
fn walk(doc:&Value,path:&str,target:&str,required:&Value,result:&mut Schema,work:&mut u64,c:&AtomicBool,memory:u64)->Result<(),String>{
 if !charge(work,c)?{result.complete=false;return Ok(());}
 if (result.direct.len() as u64).saturating_mul(512).saturating_add((result.interfaces.len() as u64).saturating_mul(2048)).saturating_add(path.len() as u64*4)>memory{result.complete=false;return Ok(());}
 if let Some(o)=doc.as_object(){
  for(k,v)in o{
   let next=format!("{path}/{}",escape(k));
   if spelling(k)==target{if compatible_kind(required,kind(v)){result.direct.insert(next.clone());}continue;}
   walk(v,&next,target,required,result,work,c,memory)?;
   if !result.complete{return Ok(());}
  }
 }else if let Some(rows)=doc.as_array(){
  // Common interface identity across all original rows, not generated
  // examples and not target values. Keep nullable and differing kinds out
  // of this conservative estimate; the actual learner has richer types.
  let mut common:Option<BTreeMap<String,&'static str>>=None;
  if rows.len()>=2{
   for row in rows{
    if !charge(work,c)?{result.complete=false;return Ok(());}
    let Some(o)=row.as_object()else{common=None;break;};
    let fields=o.iter().filter_map(|(k,v)|(kind(v)!="unknown").then_some((k.clone(),kind(v)))).collect::<BTreeMap<_,_>>();
    common=Some(match common{
     None=>fields,
     Some(mut old)=>{old.retain(|k,v|fields.get(k)==Some(&*v));old}
    });
   }
  }
  if let Some(fields)=common{
   let outputs=fields.iter().filter(|(k,v)|spelling(k)==target&&compatible_kind(required,v)).collect::<Vec<_>>();
   if let [(output,output_kind)]=outputs.as_slice(){let mut input=BTreeMap::<String,&str>::new();let mut unique=true;
    for(k,v)in &fields{if k==*output{continue;}let k=spelling(k);if k.is_empty()||input.insert(k,*v).is_some(){unique=false;break;}}
    if unique&&!input.is_empty(){result.interfaces.push(json!({"actualOriginalCollectionPointer":path,"actualOriginalOutputField":output,"actualRequiredOutputKind":output_kind,"actualCommonInputRoleKinds":input,"actualOriginalRowCount":rows.len(),"actualSchemaInventoryNotMeaningOrOutcomeProof":true}));}
   }
  }
  // Existing competence acquisition admits original table arrays directly.
  // Descend their elements for direct observations but not a second
  // invented table from each record.
  for(i,row)in rows.iter().enumerate(){walk(row,&format!("{path}/{i}"),target,required,result,work,c,memory)?;if !result.complete{return Ok(());}}
 }
 Ok(())
}
fn inspect(row:&Value,parsed:&Value,target:&str,required:&Value,work:&mut u64,c:&AtomicBool,memory:u64)->Result<Option<Schema>,String>{
 let mut result=Schema{complete:true,..Default::default()};
 if let Some(paths)=row.get("selectedPointers"){
  let Some(paths)=paths.as_array().filter(|p|!p.is_empty())else{return Ok(None);};
  for p in paths{let Some(p)=p.as_str()else{return Ok(None);};let Some(v)=parsed.pointer(p)else{return Ok(None);};walk(v,p,target,required,&mut result,work,c,memory/4)?;if !result.complete{break;}}
 }else{walk(parsed,"",target,required,&mut result,work,c,memory/4)?;}
 Ok(Some(result))
}
fn historical(q:&Value,work:&[Value],boundary:&Value)->BTreeSet<String>{
 let mut old=BTreeSet::new();
 for r in work{old.extend(r["originalWorkSourcePins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned));}
 // Exclude previously measured inputs as well as held outcomes from these
 // *fresh* candidate partitions. Earlier incumbents remain available via
 // their existing paths; this proposal never moves old held into fitting.
 for(_,cap)in q["skills"].as_object().into_iter().flatten(){
  if crate::cognition::native_skill::validate_capsule(cap).is_err(){continue;}
  let b=&cap["body"];old.extend(b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned));
  old.extend(b["creationSource"].as_str().map(str::to_owned));old.extend(b["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }
 for row in crate::cognition::experience_kernel::executable_experience::reopened_outcome_witnesses(q){
  for field in ["constructionContentPins","independentHeldContentPins"]{old.extend(row["originalEvidenceReceipt"][field].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned));}
 }
 for row in q["actualHostRevalidatedNativeOutcomeStudies"].as_array().into_iter().flatten(){
  if row["hostSelectedOriginalSourcesRevalidated"]!=true||row["externalEffectsAuthorized"]!=false{continue;}
  let v=&row["nativeOutcome"];if !sealed(v){continue;}
  for field in ["originalConstructionSourcePins","originalIndependentSourcePins"]{old.extend(v["body"][field].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned));}
 }
 for r in boundary["body"]["actualObservedCapabilityContrastModels"].as_array().into_iter().flatten(){
  for field in ["actualFitMatchedSourceContrasts","actualHeldIndependentNewMeaningProfileContrasts","actualCompetingOppositeContrasts"]{
   for pair in r[field].as_array().into_iter().flatten(){for side in ["actualOriginalObservedProofCase","actualOriginalObservedNonestablishmentCase"]{
    let b=&pair[side];old.extend(b["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    if let Some(x)=b["actualOriginalObjectiveSha256"].as_str().filter(|s|hex(s)){old.insert(x.into());}old.extend(b["actualOriginalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned));
   }}
  }
 }
 old
}
fn identity(meta:&Value)->BTreeSet<String>{let mut id=pins(meta);id.extend(meta["sourceId"].as_str().map(str::to_owned));id.extend(meta["sourceScopeDigest"].as_str().map(str::to_owned));id}
/// Alias-connected exact source groups are frozen before examining the
/// available field schema for the requested role. A group can never be split
/// through duplicate capture data, different project pointers or upstream
/// witness aliases.
fn groups(sources:&[(&Value,Value)],old:&BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<Option<Vec<(BTreeSet<String>,Vec<Value>,bool)>>,String>{
 let mut rows:Vec<(BTreeSet<String>,Vec<Value>,bool)>=vec![];
 for (_,meta) in sources{
  if !charge(work,c)?{return Ok(None);}
  let id=identity(meta);let provider=meta["actualProviderReportedOnly"]==true;
  let mut cluster=(id,vec![meta.clone()],provider);let mut i=0;
  while i<rows.len(){if !charge(work,c)?{return Ok(None);}if !rows[i].0.is_disjoint(&cluster.0){let prior=rows.remove(i);cluster.0.extend(prior.0);cluster.1.extend(prior.1);cluster.2|=prior.2;i=0;}else{i+=1;}}
  rows.push(cluster);
 }
 rows.retain(|r|r.0.is_disjoint(old));rows.sort_by_key(|r|hash(&json!(r.0).to_string()));
 Ok(Some(rows))
}
fn ref_id(meta:&Value)->String{hash(&meta.to_string())}
#[derive(Default)]
struct RoleInventory{fitting:Vec<Value>,evaluation:Vec<Value>,direct:Vec<Value>}
fn refs(q:&Value,roles:&[Value],history:&BTreeSet<String>,work:&mut u64,c:&AtomicBool,memory:u64)->Result<Option<Value>,String>{
 let mut sources=vec![];let mut source_extent=0u64;
 for row in q["sourceObservations"].as_array().into_iter().flatten(){
  if !charge(work,c)?{return Ok(None);}
  let Some(meta)=source(q,row)else{continue;};let bytes=(meta.to_string().len()as u64).saturating_mul(8);if source_extent.saturating_add(bytes)>memory/4{return Ok(None);}source_extent+=bytes;sources.push((row,meta));
 }
 let Some(groups)=groups(&sources,history,work,c)?else{return Ok(None);};
 let mut fit=BTreeSet::<String>::new();let mut held=BTreeSet::<String>::new();
 // No observed label or target schema chooses the partition. Provider
 // reports cannot qualify a newly learned mechanism, even indirectly.
 let mut independent=0usize;for(_,rows,provider)in &groups{
  let target=if *provider{&mut fit}else{let next=if independent%2==0{&mut held}else{&mut fit};independent+=1;next};
  target.extend(rows.iter().map(ref_id));
 }
 let partition_available=!fit.is_empty()&&!held.is_empty();
 let mut by_role=roles.iter().map(|_|RoleInventory::default()).collect::<Vec<_>>();let mut extent=0u64;let mut all_complete=true;
 // Parse a selected source once. All roles consult that same immutable
 // representation; no duplicate acquisition, parsing or source copying.
 for(row,meta)in sources{
  if !charge(work,c)?{all_complete=false;break;}
  let raw=row["sourceJson"].as_str().unwrap_or("");let parse_cost=(raw.len()as u64/256).saturating_add(1);
  if parse_cost>*work||(raw.len()as u64).saturating_mul(8)>memory/2{all_complete=false;continue;}*work-=parse_cost;
  let Ok(parsed)=serde_json::from_str::<Value>(raw)else{continue;};let key=ref_id(&meta);
  for(need,out)in roles.iter().zip(by_role.iter_mut()){
   let target=spelling(need["logicalRole"].as_str().unwrap_or(""));if target.is_empty(){continue;}
   let Some(schema)=inspect(row,&parsed,&target,&need["requiredShape"],work,c,memory/4)?else{continue;};
   if !schema.complete{all_complete=false;continue;}
   if !schema.direct.is_empty()&&meta["actualProviderReportedOnly"]!=true{
    // Review an already admitted exact pointer before requesting the
    // same information again; matching names do not prove interpretation.
    let d=json!({"actualOriginalSource":meta,"actualCandidateOriginalRolePointers":schema.direct,"actualRoleMeaningBindingRequiresReview":true});let n=(d.to_string().len() as u64).saturating_mul(3);if extent.saturating_add(n)>memory/4{all_complete=false;}else{extent+=n;out.direct.push(d);}
   }
   for interface in schema.interfaces{let entry=json!({"actualOriginalSource":meta,"actualObservedInterface":interface});
    let n=(entry.to_string().len()as u64).saturating_mul(3);if extent.saturating_add(n)>memory/4{all_complete=false;continue;}if fit.contains(&key){extent+=n;out.fitting.push(entry);}else if held.contains(&key){extent+=n;out.evaluation.push(entry);}
   }
  }
 }
 let mut choices=vec![];let mut output_extent=0u64;
 for(need,inventory)in roles.iter().zip(by_role.into_iter()){
  let mut pairs=vec![];
  for f in &inventory.fitting{for e in &inventory.evaluation{
   if !charge(work,c)?{all_complete=false;break;}
   let a=&f["actualObservedInterface"];let b=&e["actualObservedInterface"];
   if a["actualCommonInputRoleKinds"]!=b["actualCommonInputRoleKinds"]||a["actualRequiredOutputKind"]!=b["actualRequiredOutputKind"]{continue;}
   let candidate=json!({"actualConstruction":f,"actualIndependentAssessment":e,"actualIndependentSourcePartitionFrozenBeforeRoleSchemaInspection":true,"observedInterfaceOnly":true,"independentOutcomeLabelsUsed":false});
   let n=(candidate.to_string().len() as u64).saturating_mul(3);if output_extent.saturating_add(n)>memory/4{all_complete=false;break;}output_extent+=n;pairs.push(candidate);
  }}
  let row=json!({"actualNeedDigest":need["needDigest"],"actualOriginalRole":need["logicalRole"],"actualOriginalRolePointerAlternatives":inventory.direct,"actualIndependentObservedInterfacePairs":pairs});
  let n=(row.to_string().len()as u64).saturating_mul(3);if output_extent.saturating_add(n)>memory/2{all_complete=false;break;}output_extent+=n;choices.push(row);
 }
 Ok(Some(json!({"actualFrozenConstructionSourceReferenceIds":fit,"actualFrozenIndependentSourceReferenceIds":held,"actualRoleSourceCandidates":choices,"actualIndependentSourcePartitionComplete":all_complete&&partition_available,"actualOriginalInterfaceInventoryComplete":all_complete,"actualIndependentOutcomeLabelsUsed":false,"actualOnlyCurrentlyReopenedHistoricalSourceFencesClaimed":true})))
}

pub(super) fn derive(q:&Value,goal:&Value,needs:&[Value],work:&[Value],boundary:&Value,c:&AtomicBool)->Result<Value,String>{
 let affected=needs.iter().filter(|n|n["exactOriginalBasis"]["actualCurrentNativeCapabilityBoundaryDigest"]==boundary["digest"]&&boundary["digest"].is_string()).collect::<Vec<_>>();
 if affected.is_empty(){return Ok(Value::Null);}
 let maximum=q["grant"]["work"].as_u64().unwrap_or(0)/8;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
 let mut remaining=maximum;let mut roles=vec![];let mut scope_choices=vec![];let mut scope_extent=0u64;
 for n in affected{
  if !charge(&mut remaining,c)?{break;}
  let role=n["logicalRole"].as_str().unwrap_or("");let b=&n["exactOriginalBasis"]["actualCurrentOriginalCapabilityScope"];
  let gaps=goal["body"]["missingEvidence"].as_array().into_iter().flatten().filter(|g|g["logicalRole"]==role&&g["reason"]=="no established producer or original observation").collect::<Vec<_>>();
  let mut typed=(*n).clone();if let [gap]=gaps.as_slice(){typed["requiredShape"]=gap["requiredShape"].clone();typed["actualExactExistingTypedGoalGap"]=(**gap).clone();}roles.push(typed);
  let representations=b["actualPotentialMissingRepresentationPrerequisites"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  for source in q["sourceScopes"].as_array().into_iter().flatten(){
   if !charge(&mut remaining,c)?{break;}
   let Some(kind)=source["sourceKind"].as_str()else{continue;};let Some(r)=representation(kind)else{continue;};
   if !representations.contains(r)||source["ownerSelected"]!=true||source["externalEffectsAuthorized"]!=false||!source["sourceId"].is_string()||!source["scopeDigest"].as_str().is_some_and(hex){continue;}
   let choice=json!({"actualNeedDigest":n["needDigest"],"sourceId":source["sourceId"],"sourceKind":kind,"scopeDigest":source["scopeDigest"],"actualOriginalSourceRepresentation":r,"actualOriginalStructuredSourceAlreadyAvailable":q["sourceObservations"].as_array().into_iter().flatten().any(|o|o["sourceId"]==source["sourceId"]&&o["sourceScopeDigest"]==source["scopeDigest"]&&self::source(q,o).is_some()),"actualHistoricalContextAssociationNotCurrentProof":true,"actualRoleMeaningStillRequiresReview":true});let bytes=(choice.to_string().len()as u64).saturating_mul(3);if scope_extent.saturating_add(bytes)>memory/4{break;}scope_extent+=bytes;scope_choices.push(choice);
  }
 }
 let inventory=refs(q,&roles,&historical(q,work,boundary),&mut remaining,c,memory)?.unwrap_or(Value::Null);
 let body=json!({"schema":"asterion.control.boundary-source-acquisition-alternatives/1","originalObjectiveDigest":hash(q["objective"].as_str().unwrap_or("")),"originalGoalDraftDigest":goal["digest"],"actualOwnCapabilityBoundaryDigest":boundary["digest"],"actualPriorSourceRepresentationChoices":scope_choices,"actualSourceCandidateInventory":inventory,"actualReviewedTypedNeedCandidates":roles,"actualConsumedBoundedAcquisitionWork":maximum-remaining,"actualSourceInventoryComplete":remaining>0&&inventory["actualIndependentSourcePartitionComplete"]==true,"actualOriginalIndependentEvaluationStillRequired":true,"actualExistingQualifiedIncumbentChanged":false,"actualObjectiveComplete":false,"externalEffectsAuthorized":false});
 Ok(seal(body))
}

/// Only the exact source identities proposed by the admitted current
/// supervisor may enter this continuation. It does not choose a program,
/// a mapping, or an assessment; the existing acquisition contract requires
/// those reviews and its independently measured outcomes.
pub(super) fn review_pair(q:&Value,scope:&Value,agenda:&Value)->Result<(),String>{
 let alt=&agenda["body"]["actualBoundarySourceAcquisitionAlternatives"];let b=&alt["body"];
 if !sealed(agenda)||!sealed(alt)||b["schema"]!="asterion.control.boundary-source-acquisition-alternatives/1"||b["originalObjectiveDigest"]!=hash(q["objective"].as_str().unwrap_or(""))||b["originalGoalDraftDigest"]!=q["goalDraft"]["digest"]||scope["actualBoundarySourceAcquisitionDigest"]!=alt["digest"]||b["actualObjectiveComplete"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact source capability boundary acquisition review required".into());}
 let need=&scope["actualTypedAcquisitionNeed"];let pair=&scope["actualBoundaryIndependentInterfacePair"];
 if pair["actualIndependentSourcePartitionFrozenBeforeRoleSchemaInspection"]!=true||pair["observedInterfaceOnly"]!=true||pair["independentOutcomeLabelsUsed"]!=false||!b["actualReviewedTypedNeedCandidates"].as_array().into_iter().flatten().any(|r|r["needDigest"]==need["needDigest"]&&r["actualExactExistingTypedGoalGap"]==scope["gap"]){return Err("E_SCOPE: exact original typed goal gap for alternative acquisition".into());}
 let inventory=&b["actualSourceCandidateInventory"];
 if !inventory["actualRoleSourceCandidates"].as_array().into_iter().flatten().any(|r|r["actualNeedDigest"]==need["needDigest"]&&r["actualIndependentObservedInterfacePairs"].as_array().into_iter().flatten().any(|v|v==pair)){return Err("E_SCOPE: original observed alternative interface pair changed".into());}
 let fit=&pair["actualConstruction"]["actualOriginalSource"];let eval=&pair["actualIndependentAssessment"]["actualOriginalSource"];
 if !inventory["actualFrozenConstructionSourceReferenceIds"].as_array().into_iter().flatten().any(|r|r.as_str()==Some(ref_id(fit).as_str()))||!inventory["actualFrozenIndependentSourceReferenceIds"].as_array().into_iter().flatten().any(|r|r.as_str()==Some(ref_id(eval).as_str()))||eval["actualProviderReportedOnly"]!=false||!identity(fit).is_disjoint(&identity(eval)){return Err("E_SCOPE: alternative construction and independent witness overlap".into());}
 for meta in [fit,eval]{
  let matches=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"]==meta["sourceId"]&&source(q,r).as_ref()==Some(meta)).count();
  if matches!=1{return Err("E_SCOPE: original alternative acquisition source no longer selected".into());}
 }
 for(field,meta)in [("fitSourceIds",fit),("evaluationSourceIds",eval)]{
  if let Some(selected)=q[field].as_array().filter(|a|!a.is_empty()){if selected.len()!=1||selected[0]!=meta["sourceId"]{return Err("E_SCOPE: independently reviewed alternative acquisition partition changed".into());}}
 }
 Ok(())
}
