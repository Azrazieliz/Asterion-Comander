//! Reopen the original components of a retained objective independently.
//! Synthetic discussion labels and repeated byte offsets in different turns
//! must never replace original source text, language, or source identity.
use super::*;
#[path="source_components/goal_purpose.rs"] mod goal_purpose;
pub(super) fn goal_purpose_coverage(s:&Interaction,row:&Value,record:&Value,history:&History<'_>)->Result<Value,String>{goal_purpose::coverage(s,row,record,history)}
fn span(v:&Value)->Option<(u64,u64)>{let a=v[0].as_u64()?;let b=v[1].as_u64()?;(a<b).then_some((a,b))}
fn local(text:&str,a:u64,b:u64)->Option<&str>{text.get(usize::try_from(a).ok()?..usize::try_from(b).ok()?)}
fn lang(v:&Value)->Option<&str>{v.as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))}
fn owner(s:&Interaction,source:&str)->bool{super::super::super::meaning_context::contextual_owner_source(s,source)}
fn project(s:&Interaction,row:&Value)->bool{let actual=json!(super::super::super::meaning_context::project_identity(s));row.get("actualOriginalProjectIdentity").is_none_or(|v|v==&actual)}
fn exact_offset(raw:&str,origin:u64,text:&str,span:Option<(u64,u64)>)->Option<(u64,u64)>{
 if let Some((a,b))=span{let local_a=a.checked_sub(origin)?;let local_b=b.checked_sub(origin)?;return (local(raw,local_a,local_b)==Some(text)).then_some((a,b));}
 let mut hits=raw.match_indices(text);let (a,_)=hits.next()?;if hits.next().is_some(){return None;}Some((origin.checked_add(a as u64)?,origin.checked_add((a+text.len())as u64)?))
}
/// Reuse original conversation validation and indexing within a single
/// immutable cognitive projection. No cloned history or persisted cache:
/// a new turn, lease, or correction creates a new index.
pub(super) struct History<'a>{rows:BTreeMap<&'a str,Vec<&'a Value>>,chronology:BTreeMap<&'a str,usize>}
impl<'a> History<'a>{
 pub(super) fn new(s:&'a Interaction)->Self{
  let mut rows=BTreeMap::<&str,Vec<&Value>>::new();let mut chronology=BTreeMap::new();
  for r in conversation_graph::validated_entries(s){if let Some(source)=r["originalSource"].as_str(){let pos=chronology.len();chronology.entry(source).or_insert(pos);rows.entry(source).or_default().push(r);}}
  Self{rows,chronology}
 }
 pub(super) fn language(&self,s:&Interaction,source:&str)->Option<String>{
  let current=conversation_graph::utterance_language(s);
  if s.source==source&&current!="auto"{return Some(current.to_owned());}
  self.rows.get(source)?.first().and_then(|r|lang(&r["originalLanguage"]).map(str::to_owned))
 }
 pub(super) fn chronology(&self,source:&str)->usize{self.chronology.get(source).copied().unwrap_or(usize::MAX)}
}
pub(super) fn goal_contract(s:&Interaction,r:&Value)->Value{let history=History::new(s);goal_contract_indexed(s,r,&history)}
pub(super) fn goal_contract_indexed(s:&Interaction,r:&Value,history:&History<'_>)->Value{
 let mut contracts=vec![];
 for v in r["goalComponents"].as_array().into_iter().flatten(){
  let evidence=&v["originalStructuralEvidence"];let mut contract=evidence["sourceObligationContract"].clone();if !contract.is_object(){continue;}
  contract["actualComponentOriginalSource"]=v["source"].clone();
  contract["actualComponentOriginalLanguage"]=lang(&evidence["actualOriginalSourceLanguage"]).map(str::to_owned).or_else(||v["source"].as_str().and_then(|source|history.language(s,source))).map(Value::String).unwrap_or_default();
  contract["actualComponentOriginalText"]=v["text"].clone();contract["actualComponentOriginalByteSpan"]=v["originalSourceByteSpan"].clone();
  // Prefer the actual component's complete source span. Its grammar contract
  // may refer to a smaller exact clause or include its original wrapper.
  let active=v["atoms"].as_array().cloned().unwrap_or_default();let active_spans=evidence["roles"].as_array().into_iter().flatten().filter(|w|active.contains(&w["goal"])).map(|w|w["predicateSourceSpan"].clone()).collect::<Vec<_>>();
  contract["actualActiveOriginalGoalAtoms"]=json!(active);contract["actualActiveGoalPredicateSpans"]=json!(active_spans);contract["actualSourceGoalComponentWasPartiallyRevised"]=json!(evidence["actualRetiredGoalRoleAtoms"].as_array().is_some_and(|v|!v.is_empty()));
  contracts.push(contract);
 }
 json!({"sourceComponentContracts":contracts,"actualExpectedOriginalGoalComponentCount":r["goalComponents"].as_array().map(Vec::len).unwrap_or(0),"coverageNotFulfillment":true})
}
/// Return source scope, absolute interval, and original language. A compound
/// component is source-qualified only against its own admitted source,
/// not the joined heading used for presentation. Distinct repeated text in
/// different source intervals is intentionally not coalesced.
pub(super) fn scope(s:&Interaction,row:&Value,contract:&Value)->Option<Value>{let history=History::new(s);scope_indexed(s,row,contract,&history)}
pub(super) fn scope_indexed(s:&Interaction,row:&Value,contract:&Value,history:&History<'_>)->Option<Value>{
 let text=contract["originalObjective"].as_str().filter(|v|!v.is_empty())?;if contract["originalSha256"]!=asterion_store::persistence::hash(text.as_bytes())||!project(s,row){return None;}
 let source=contract["actualComponentOriginalSource"].as_str().or_else(||row["originalSource"].as_str())?;
 if !owner(s,source)||row["sourceRoots"].as_array().is_none_or(|roots|!roots.iter().any(|r|r==source)){return None;}
 let language=lang(&contract["actualComponentOriginalLanguage"]).map(str::to_owned).or_else(||history.language(s,source)).or_else(||(row["originalSource"]==source).then(||lang(&row["originalSourceLanguage"]).map(str::to_owned)).flatten())?;
 let declared=span(&contract["actualComponentOriginalByteSpan"]);
 let component=contract["actualComponentOriginalText"].as_str();
 let mut occurrences=BTreeSet::new();
 let offer=|occurrences:&mut BTreeSet<(u64,u64)>,raw:&str,origin:u64|{
  if let Some(component)=component{if let Some((a,b))=exact_offset(raw,origin,component,declared){if let Some(p)=exact_offset(component,a,text,None).filter(|p|p.1<=b){occurrences.insert(p);}else if text!=component{if let Some(p)=exact_offset(raw,origin,text,None).filter(|p|p.0<=a&&p.1>=b){occurrences.insert(p);}}}}
  else if let Some(p)=exact_offset(raw,origin,text,None){occurrences.insert(p);}
 };
 if s.source==source{offer(&mut occurrences,&s.text,s.source_text_origin_offset);}
 for retained in history.rows.get(source).into_iter().flatten().copied(){if !project(s,retained)||!registered_utterance(source)&&!conversation_graph::live_row_current(s,retained){continue;}
  if let Some((raw,origin))=retained["originalText"].as_str().zip(retained["originalUtteranceByteSpan"][0].as_u64()){if retained["actualOriginalTextSha256"]==asterion_store::persistence::hash(raw.as_bytes()){offer(&mut occurrences,raw,origin);}}
 }
 // A goal component is independently retained in the validated active
 // agenda. This is still original source evidence when its general
 // conversation turn has been paged out (live records require exact lease
 // and their original transient turn, through guarded_goal_record).
 if occurrences.is_empty()&&contract["actualComponentOriginalSource"].is_string()&&row["kind"]=="goal"{
  if let Some(record)=row["originalSource"].as_str().and_then(|root|goal_deliberation::guarded_goal_record(s,root,&row["identity"])){
   for part in record["goalComponents"].as_array().into_iter().flatten(){let structural=&part["originalStructuralEvidence"]["sourceObligationContract"];if part["source"]!=source||structural["originalSha256"]!=contract["originalSha256"]||structural["originalObjective"]!=text||part["originalSourceByteSpan"]!=contract["actualComponentOriginalByteSpan"]||part["text"]!=contract["actualComponentOriginalText"]{continue;}
    if let Some((raw,(a,b)))=part["text"].as_str().zip(span(&part["originalSourceByteSpan"])){if b-a==raw.len()as u64{if let Some(p)=exact_offset(raw,a,text,None){occurrences.insert(p);}}}
   }
  }
 }
 // The independently sealed original single inquiry, modal, or task can
 // remain after its larger conversation row was paged out. Preserve its
 // exact local span without inventing an absolute occurrence. A component
 // cannot use this fallback on a synthetic combined goal label.
 if occurrences.is_empty()&&contract["actualComponentOriginalSource"].is_null()&&row["originalSource"]==source&&row["originalText"].as_str().is_some_and(|raw|raw.match_indices(text).count()==1&&row["originalTextSha256"]==asterion_store::persistence::hash(raw.as_bytes())){
  return Some(json!({"actualOriginalSource":source,"actualOriginalScopeTextSha256":contract["originalSha256"],"actualOriginalScopeLanguage":language,"actualOriginalScopeAbsoluteSpan":Value::Null,"actualExactRetainedLocalScopeOnly":true,"actualOriginalScopeLocalOffset":row["originalText"].as_str().and_then(|raw|raw.find(text)).map(|v|v as u64)}));
 }
 if occurrences.len()!=1{return None;}let (a,b)=occurrences.into_iter().next()?;
 Some(json!({"actualOriginalSource":source,"actualOriginalScopeTextSha256":contract["originalSha256"],"actualOriginalScopeLanguage":language,"actualOriginalScopeAbsoluteSpan":[a,b],"actualExactRetainedLocalScopeOnly":false}))
}
fn admitted_component_obligation(contract:&Value,obligation:&Value)->bool{
 if contract["actualSourceGoalComponentWasPartiallyRevised"]!=true{return true;}
 contract["actualActiveGoalPredicateSpans"].as_array().is_some_and(|active|active.contains(&obligation["predicateSpan"]))
}
pub(super) fn nominals_indexed(s:&Interaction,row:&Value,history:&History<'_>)->Vec<Value>{
 let original=&row["originalSourceObligationContract"];let mut out=vec![];let mut seen=BTreeSet::new();
 for contract in std::iter::once(original).chain(original["sourceComponentContracts"].as_array().into_iter().flatten()){
  let Some(pin)=scope_indexed(s,row,contract,history)else{continue;};let Some(text)=contract["originalObjective"].as_str()else{continue;};
  for obligation in contract["candidateObligations"].as_array().into_iter().flatten().filter(|o|admitted_component_obligation(contract,o)){
   for role in obligation["originalArgumentRoles"].as_array().into_iter().flatten(){
    let Some((a,b))=span(&role["originalSpan"])else{continue;};let Some(raw)=local(text,a,b).filter(|v|!v.is_empty()&&role["originalText"]==*v)else{continue;};
    let mut content=vec![];
    for token in contract["sourceTokens"].as_array().into_iter().flatten(){
     let Some((x,y))=span(&token["originalSpan"])else{continue;};if x<a||y>b||local(text,x,y)!=token["originalText"].as_str(){continue;}
     let tag=token["observedStructuralTag"].as_str().unwrap_or("");let omitted=matches!(token["partOfSpeech"].as_str(),Some("DET"|"PUNCT"))&&!tag.contains("PronType=Tot")&&!tag.contains("PronType=Neg")&&!tag.contains("Poss=Yes")||token["dependentRole"]=="case";
     if !omitted{if let Some(v)=token["originalText"].as_str(){content.push((x,v));}}
    }
    content.sort_by_key(|r|r.0);let label=normalize(&content.iter().map(|r|r.1).collect::<Vec<_>>().join(" "));if label.is_empty(){continue;}
    let absolute=pin["actualOriginalScopeAbsoluteSpan"][0].as_u64().and_then(|origin|origin.checked_add(a).zip(origin.checked_add(b))).map(|(a,b)|json!([a,b])).unwrap_or_default();
    let identity=json!([pin["actualOriginalSource"],pin["actualOriginalScopeTextSha256"],absolute,[a,b],obligation["clauseId"],role["role"]]);if !seen.insert(identity.to_string()){continue;}
    out.push(json!({"exactOriginalText":raw,"exactOriginalSpan":[a,b],"actualAbsoluteOriginalSpan":absolute,"actualOriginalComponentScope":pin,"actualOriginalNominalSourceLanguage":pin["actualOriginalScopeLanguage"],"actualOriginalSource":pin["actualOriginalSource"],"originalRole":role["role"],"normalizedContentLabel":label,"originalSourceTextVerified":true,"roleIdentityNotEstablished":true,"actualOriginalNominalOccurrenceIdentity":identity}));
   }
  }
 }
 out
}
