//! Shared identity of independently admitted readings of *the same*
//! original source. A flat native atom list is not the scope of meaning:
//! temporal/conditional operators, participant occurrences, reference
//! grounding and pragmatic qualifiers survive even when atoms coincide.
//! Only known acquisition bookkeeping is excluded. Unknown semantic
//! fields are retained by default; no fixed vocabulary of meanings.
use super::*;

fn acquisition_bookkeeping(key:&str)->bool{
 matches!(key,
  "structureRank"|"sourceFitSha256"|"nativeModelRevision"|"surfaceInventoryRevision"|
  "sourceCaseRoleProfileRevision"|"sourceCaseRoleFitSha256"|"sourceAttestedCount"|
  "sourceObservedOrderCount"|"sourceTransitiveRootObservations"|"actualIndependentTransitiveRoleObservations"|
  "sourceTokensCovered"|"sourceRootOrderEvidence"|"sourceLanguageIdentification"|
  "openSourceAdmission"|"openOriginalText"|"decisiveDirectSourceStructureFastPath"|
  "actualEquivalentOriginalSourceMeaningProofs")
}
fn set_field(key:&str)->bool{
 // These inventories describe an unordered set of exact original
 // participant occurrences or proof alternatives. Operator/argument
 // order, event chronology and source-obligation order are not sets.
 matches!(key,"sourceRoleParticipants"|"multilingualDiscourseReferences"|"sourcePragmaticRoleReferences"|
  "groundedDiscourseReferences"|"formProfiles"|"sourceFiniteMorphologyTransfer"|
  "actualOriginalSourceOccurrenceWitnesses"|"actualIndependentOriginalSourceRoleContinuationProofs")
}
fn project(value:&Value,parent:Option<&str>)->Value{
 if matches!(parent,Some("atoms"|"arguments"|"bindings"|"value"|"replacementAtom"|"priorAtom"|"actualOriginalAtom")){return value.clone();}
 match value{
  Value::Object(object)=>{
   let mut result=serde_json::Map::new();
   for(key,child)in object{
    if acquisition_bookkeeping(key){continue;}
    // A native parser may classify the same exact, already bound
    // participant occurrence as NOUN or PROPN. If the role, original byte
    // span, exact surface and actual entity value are identical, that POS
    // uncertainty is acquisition evidence, not a competing proposition.
    // Preserve all morphology beyond the coarse category and every
    // semantic/reference field. Raw alternative readings remain attached
    // by coalesce_readings; never generalize this across source utterances.
    if parent==Some("sourceRoleParticipants")&&key=="sourceHeadTag"&&
       object.get("grammaticalRoleNotWorldFact")==Some(&json!(true))&&
       object.get("entity").is_some_and(|v|!v.is_null())&&
       object.get("role").and_then(Value::as_str).is_some_and(|v|!v.is_empty())&&
       object.get("sourceHeadSurface").and_then(Value::as_str).is_some_and(|v|!v.is_empty())&&
       object.get("originalSourceSpan").and_then(Value::as_array).is_some_and(|a|a.len()==2&&a[0].as_u64().zip(a[1].as_u64()).is_some_and(|(x,z)|x<z)){
       if let Some(tag)=child.as_str(){let mut parts=tag.splitn(2,'|');if matches!(parts.next(),Some("NOUN"|"PROPN")){let features=parts.next().unwrap_or("");result.insert(key.clone(),json!(if features.is_empty(){"NOMINAL".to_owned()}else{format!("NOMINAL|{features}")}));continue;}}
    }
    // An observed count in an acquired morphological profile is support
    // for a grammatical reading, not the numerical meaning of a clause.
    // Never strip observation counts from arbitrary semantic operands.
    if matches!(parent,Some("formProfiles"|"sourceFiniteMorphologyTransfer"))&&matches!(key.as_str(),"observations"|"sourceObservations"|"frequency"|"actualSourceCount"){continue;}
    result.insert(key.clone(),project(child,Some(key)));
   }Value::Object(result)
  }
  Value::Array(values)=>{
   let mut rows=values.iter().map(|v|project(v,parent)).collect::<Vec<_>>();
   if parent.is_some_and(set_field){rows.sort_by_key(Value::to_string);rows.dedup();}
   Value::Array(rows)
  }
  _=>value.clone()
 }
}
/// Semantic operands retain literal values exactly, including nested
/// structured operands. They are data, not acquisition metadata.
fn native_atoms(meaning:&Value)->Option<Value>{
 let rows=meaning.get("atoms")?;if !rows.is_array(){return None;}Some(rows.clone())
}
pub(super) fn signature(meaning:&Value)->Value{
 let mut value=project(meaning,None);if let Some(atoms)=native_atoms(meaning){if let Some(m)=value.as_object_mut(){m.insert("atoms".into(),atoms);}}
 value
}
pub(super) fn key(meaning:&Value)->String{signature(meaning).to_string()}
/// Keep the strongest first (caller ordering), but retain exact
/// independently acquired corroborating proof rows. Different semantic
/// scopes or reference occurrences always remain separate alternatives.
/// This is within one original utterance, never global concept equality.
pub(super) fn coalesce_readings(rows:&mut Vec<Value>){
 let mut indices=BTreeMap::<String,usize>::new();let mut result=Vec::<Value>::new();
 for row in std::mem::take(rows){
  if !row["meaning"].is_object(){result.push(row);continue;}let k=key(&row["meaning"]);
  if let Some(&index)=indices.get(&k){if result[index]==row{continue;}
   let extent=asterion_store::persistence::hash(row.to_string().as_bytes());
   let proofs=result[index].as_object_mut().expect("native reading object").entry("actualEquivalentOriginalSourceMeaningProofs").or_insert_with(||json!([]));
   if let Some(items)=proofs.as_array_mut(){if !items.iter().any(|r|r["actualOriginalReadingSha256"]==extent){items.push(json!({"actualOriginalReadingSha256":extent,"actualExactEquivalentOriginalReading":row}));}}
  }else{indices.insert(k,result.len());result.push(row);}
 }
 *rows=result;
}
