//! Original-objective semantic discourse construction. The native engine
//! assembles a content/argument graph from actual proofs, scoped goals and
//! unresolved relations; independently proposes and verifies conditional
//! explanations, then renders a multi-paragraph document through acquired
//! language structure. Generated explanations are not observations.
use super::*;
mod revision_intent;
mod source_agenda;
mod report_surface;
mod report_verification;
mod optional_frontier;
use semantic::Belief;
use super::super::query::{self,Projection};
const SCHEMA:&str="asterion.control.semantic-long-form-synthesis/1";
const CATALOG:&str="sourceLongFormSyntheses";
#[derive(Clone,Serialize,Deserialize)]
struct Claim{atom:Atom,evidence:Vec<Value>,contrary:Vec<Value>,direct:bool,score:u32}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{
 identity:String,stage:String,position:usize,claims:BTreeMap<String,Claim>,neighbors:BTreeSet<String>,targets:Vec<Value>,
 target_index:usize,hypotheses:Vec<Value>,candidate_rows:Vec<Value>,candidate_index:usize,
 child:Option<Value>,rendered:Vec<Value>,omitted:usize,scanned:usize,work:u64,
 #[serde(default)] source_agenda:source_agenda::Agenda,
 #[serde(default)] source_agenda_complete:bool,
 #[serde(default)] render_order:Vec<String>,
 #[serde(default)] optional_remaining:Option<u64>,
 #[serde(default)] optional_restored:bool,
 #[serde(default)] optional_pending_target_index:Option<usize>,
 #[serde(default)] optional_target_checkpoint:Option<Value>,
 #[serde(default)] optional_abduction:Value,
 #[serde(default)] optional_gap:Value,
}
fn normalized(v:&str)->String{v.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" ")}
fn registered(v:&Value)->bool{v.as_str().is_some_and(registered_utterance)}
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();if let Some(o)=r.as_object_mut(){o.remove("digest");}digest("control.source-long-form-report",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&registered(&v["originalSource"])&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["originalObjective"].as_str().is_some_and(|x|!x.is_empty())&&v["meaning"]["topics"].is_array()&&v["externalEffectsAuthorized"]==false}
fn reports(s:&Interaction)->Vec<Value>{s.discourse[CATALOG].as_array().into_iter().flatten().filter(|v|valid(v)).cloned().collect()}
fn write(s:&mut Interaction,rows:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[CATALOG]=json!(rows);}
fn source_roots(v:&Value)->BTreeSet<String>{
 // Iterate the admitted source inventory without silently losing a deep
 // source or a late array member needed for later owner retraction.
 let mut out=BTreeSet::new();let mut pending=vec![v];while let Some(v)=pending.pop(){match v{
  Value::Object(m)=>for(key,value)in m{
   if matches!(key.as_str(),"sources"|"sourceRoots"|"supportSources"|"constraintSources"|"referenceSources"|"actualObservationRoots"|"fixedRoleMappingRoots"|"fitObservationRoots"|"heldoutObservationRoots"|"sourceRuleRoots"){out.extend(value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
   else if matches!(key.as_str(),"originalSource"|"goalSource"|"source"|"taskSource"|"originalQuestionSource"|"originalGoalSource"){if let Some(source)=value.as_str(){out.insert(source.into());}}
   else{pending.push(value);}
  },
  Value::Array(values)=>pending.extend(values),_=>{}
 }}out
}
fn entity_mentions(a:&Atom)->impl Iterator<Item=&str>{a.arguments.iter().enumerate().filter(move |(i,_)|!(*i==1&&a.predicate=="be")).filter_map(|(_,v)|v.as_str()).filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"))}
fn touches(a:&Atom,topics:&BTreeSet<String>)->bool{entity_mentions(a).any(|n|topics.contains(n))}
fn relation_shape(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn source_intent(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let raw=s.text.trim();if raw.is_empty(){return Ok(None);}
 // The shared source grammar and native interlingual lexical senses
 // establish the matrix speech intent. No English lead-word gate: an
 // independently parsed foreign-language matrix has the same semantics.
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<min||raw.len()as u64*64>memory/8{return Ok(None);}
 let language=if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{s.language.clone()};
 if !matches!(language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(None);}
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};
 let model=if let Some(p)=pack{&p.model}else if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{return Ok(None);};
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let anchors=[("argument-analysis",&["analyze","analyse","explain","discuss","compare","synthesize","summarize"][..]),("document-composition",&["write","compose","draft","develop","outline","create","make","prepare","produce","build"][..])];
 let mut verb_ids=BTreeMap::new();for(kind,words)in anchors{let mut ids=BTreeSet::new();for word in words{ids.extend(bank.original_candidates(word,"v",cancel)?.into_keys());}verb_ids.insert(kind,ids);}
 let mut genre_ids=BTreeSet::new();for word in ["analysis","essay","report","argument","explanation","discussion","summary","proposal","outline","document","presentation","deck","booklet","handbook","manual","guide","article","paper","brochure"]{genre_ids.extend(bank.original_candidates(word,"n",cancel)?.into_keys());}
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let known=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)).flat_map(|f|entity_mentions(&f.atom)).map(str::to_owned).collect::<BTreeSet<_>>();let max_known_tokens=known.iter().map(|name|name.split_whitespace().count()).max().unwrap_or(1).max(1);
 let mut candidates=BTreeMap::new();
 for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
  let Some(nodes)=g["tokens"].as_array()else{continue;};let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB")else{continue;};
  let Some(rid)=root["id"].as_u64()else{continue;};let surface=root["surface"].as_str().unwrap_or_default();
  let mut forms=BTreeSet::from([surface.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(surface));}
  let mut kinds=BTreeSet::new();let mut root_witnesses=vec![];
  for form in forms{let ids=revision_intent::concepts(&language,&form,"v",&mut bank,&mut inter,cancel)?;for(kind,anchor)in &verb_ids{let shared=ids.intersection(anchor).cloned().collect::<Vec<_>>();if !shared.is_empty(){kinds.insert(*kind);root_witnesses.push(json!({"sourceLemma":form,"intent":kind,"originalSharedSynsets":shared}));}}}
  if kinds.is_empty(){continue;}
  let mut genres=vec![];
  for node in nodes.iter().filter(|r|r["head"].as_u64()==Some(rid)&&matches!(r["relation"].as_str(),Some("obj"|"obl"))&&r["partOfSpeech"]=="NOUN"){
   let surface=node["surface"].as_str().unwrap_or_default();let mut forms=BTreeSet::from([surface.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(surface));}
   for form in forms{let ids=revision_intent::concepts(&language,&form,"n",&mut bank,&mut inter,cancel)?;let shared=ids.intersection(&genre_ids).cloned().collect::<Vec<_>>();if !shared.is_empty(){genres.push(json!({"sourceLemma":form,"sourceSpan":node["byteSpan"],"originalDiscourseGenreSynsets":shared}));}}
  }
  // "write code" or "develop a program" is not a prose request.
  if !kinds.contains("argument-analysis")&&genres.is_empty(){continue;}
  let mut topics=vec![];let mut seen=BTreeSet::new();
  // Longest exact original nominal spans. Canonical IDs come from actual
  // source mentions or overt proper names, not generated topic guesses.
  for i in 0..nodes.len(){for j in (i+1..=i.saturating_add(max_known_tokens).min(nodes.len())).rev(){
   let a=nodes[i]["byteSpan"][0].as_u64().unwrap_or(0)as usize;let b=nodes[j-1]["byteSpan"][1].as_u64().unwrap_or(0)as usize;
   let Some(raw)=s.text.get(a..b)else{continue;};let key=normalized(raw);
   if known.contains(&key)&&seen.insert(key.clone()){topics.push(json!({"entity":key,"originalSourceText":raw,"sourceSpan":[a,b],"existingSourceEntity":true}));break;}
  }}
  for node in nodes.iter().filter(|r|r["partOfSpeech"]=="PROPN"){
   let a=node["byteSpan"][0].as_u64().unwrap_or(0)as usize;let b=node["byteSpan"][1].as_u64().unwrap_or(0)as usize;let Some(raw)=s.text.get(a..b)else{continue;};let key=normalized(raw);
   if !key.is_empty()&&seen.insert(key.clone()){topics.push(json!({"entity":key,"originalSourceText":raw,"sourceSpan":[a,b],"existingSourceEntity":known.contains(&key)}));}
  }
  // Independently acquired lexical sense bindings may recover a
  // foreign nominal referring to a canonical known topic. Require the
  // complete nominal role (not just one head in a modified phrase),
  // one retained source lexical sense, and one exact canonical topic.
  if language!="en"&&known.len()as u64<=grant["work"].as_u64().unwrap_or(0){
   for node in nodes.iter().filter(|n|n["partOfSpeech"]=="NOUN"&&n["head"].as_u64().is_some()){
    let Some(node_id)=node["id"].as_u64()else{continue;};
    if nodes.iter().any(|child|child["head"].as_u64()==Some(node_id)&&!matches!(child["relation"].as_str(),Some("det"|"case"|"punct"))){continue;}
    let Some((a,b))=node["byteSpan"][0].as_u64().zip(node["byteSpan"][1].as_u64())else{continue;};
    if topics.iter().any(|r|r["sourceSpan"][0].as_u64().is_some_and(|x|x<=a)&&r["sourceSpan"][1].as_u64().is_some_and(|x|b<=x))||genres.iter().any(|r|r["sourceSpan"]==node["byteSpan"]){continue;}
    let Some(raw)=s.text.get(a as usize..b as usize)else{continue;};
    let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(sp)=&model.semantic{forms.extend(sp.lemmas(raw));}
    let mut source_senses=BTreeSet::new();for form in forms{source_senses.extend(revision_intent::concepts(&language,&form,"n",&mut bank,&mut inter,cancel)?);}
    if source_senses.len()!=1{continue;}let mut possible=vec![];
    for canonical in &known{
     if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native report exact source topic alignment".into());}
     let senses=bank.original_candidates(canonical,"n",cancel)?.into_keys().collect::<BTreeSet<_>>();
     if senses.intersection(&source_senses).count()==1{possible.push(canonical);}
    }
    if possible.len()==1&&seen.insert(possible[0].to_owned()){topics.push(json!({"entity":possible[0],"originalSourceText":raw,"sourceSpan":[a,b],"existingSourceEntity":true,"actualOriginalInterlingualNominalTopicAlignment":{"sourceLanguage":language,"actualSourceNominalToken":node,"actualSharedOriginalLexicalSenses":source_senses,"actualUniqueCurrentCanonicalTopic":true}}));}
   }
  }
  if topics.is_empty(){continue;}
  // Exact full proposition spans separately interpreted as content, not
  // as assertions. A finite uncertainty does not destroy topic scope.
  let mut targets=vec![];let mut unresolved_content=vec![];
  for head in nodes.iter().filter(|r|r["head"].as_u64()==Some(rid)&&matches!(r["relation"].as_str(),Some("ccomp"|"xcomp"|"advcl"))&&r["partOfSpeech"]=="VERB"){
   let Some(hid)=head["id"].as_u64()else{continue;};let mut ids=BTreeSet::from([hid]);let mut frontier=vec![hid];while let Some(parent)=frontier.pop(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native report exact source clause scope".into());}for id in nodes.iter().filter(|v|v["head"].as_u64()==Some(parent)).filter_map(|v|v["id"].as_u64()){if ids.insert(id){frontier.push(id);}}}
   let selected=nodes.iter().filter(|r|r["id"].as_u64().is_some_and(|v|ids.contains(&v))).collect::<Vec<_>>();let(Some(first),Some(last))=(selected.first(),selected.last())else{continue;};
   let a=first["byteSpan"][0].as_u64().unwrap_or(0)as usize;let b=last["byteSpan"][1].as_u64().unwrap_or(0)as usize;let Some(raw)=s.text.get(a..b)else{continue;};
   // A closed ordinary role reading is still actual original source
   // meaning. We transform only the *speech act* into inquiry, not words.
   let m=if language=="en"{compose(s,raw,0).ok()}else{foreign_roles::repair_reading(s,raw,&language,grant,cancel)?.filter(|r|r["sourceEvidence"]["completeSourceCoverage"]==true).map(|r|r["meaning"].clone())};let Some(m)=m.filter(|m|matches!(m["act"].as_str(),Some("assert"|"query"))&&m["supersedesFact"].is_null())else{unresolved_content.push(json!({"actualOriginalContentSpan":[a,b],"actualOriginalContentText":raw,"actualNativeContentScopeUnresolved":true}));continue;};
   let Ok(atoms)=decode::<Vec<Atom>>(&m["atoms"],"original synthesis proposition")else{unresolved_content.push(json!({"actualOriginalContentSpan":[a,b],"actualOriginalContentText":raw,"actualNativeContentScopeUnresolved":true}));continue;};
   if atoms.is_empty()||atoms.iter().any(|a|a.validate(false).is_err()){unresolved_content.push(json!({"actualOriginalContentSpan":[a,b],"actualOriginalContentText":raw,"actualNativeContentScopeUnresolved":true}));}
   for atom in atoms{if atom.validate(false).is_ok(){targets.push(json!({"atom":atom,"origin":"original-proposition-content","sourceSpan":[a,b],"sourceText":raw,"sourceMeaning":m,"worldFactsAsserted":false}));}}
  }
  let intent=if kinds.contains("document-composition")&&!genres.is_empty(){"document-composition"}else{"argument-analysis"};
  let key=json!([intent,topics.iter().map(|r|&r["entity"]).collect::<Vec<_>>(),targets.iter().map(|r|&r["atom"]).collect::<Vec<_>>(),unresolved_content]).to_string();
  let semantic=if s.objective_analysis["originalObjective"]==s.text&&s.objective_analysis["structure"]==*g{&s.objective_analysis["semanticGraph"]}else{&Value::Null};
  let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,semantic).unwrap_or(Value::Null);
  candidates.entry(key).or_insert(json!({"intent":intent,"actualOriginalSourceLanguage":language,"topics":topics,"explicitTargets":targets,"actualUnresolvedOriginalContentScopes":unresolved_content,"sourceIntentWitnesses":root_witnesses,"sourceGenreWitnesses":genres,"sourceStructureRank":rank,"originalStructureRevision":model.revision,"sourceObligationContract":contract,"originalObjectivePreserved":true}));
 }
 if candidates.len()==1{Ok(candidates.into_values().next())}else{Ok(None)}
}
fn revision(s:&Interaction)->Option<Value>{
 let rows=reports(s);if rows.is_empty(){return None;}let text=normalized(&s.text);
 let lead=["revise ","update ","expand ","refresh ","reconsider "].iter().find_map(|p|text.strip_prefix(p))?;
 let reference=lead.trim_start_matches("the ").trim_start_matches("my ");
 let candidates=rows.iter().filter(|r|normalized(r["originalObjective"].as_str().unwrap_or_default())==reference||
 r["meaning"]["topics"].as_array().into_iter().flatten().any(|t|reference==format!("analysis of {}",normalized(t["originalSourceText"].as_str().unwrap_or_default())))).collect::<Vec<_>>();
 if candidates.len()==1{return Some(candidates[0].clone());}
 if candidates.is_empty()&&rows.len()==1&&matches!(reference,"analysis"|"report"|"essay"|"explanation"|"summary"|"that analysis"){return rows.first().cloned();}
 None
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 let acquired_revision=revision_intent::acquire(s,grant,cancel)?;
 let revision_mode=if acquired_revision.as_ref().is_some_and(|(_,w)|w["operation"]=="expand")||normalized(&s.text).starts_with("expand "){"expanded-source-coverage"}else{"refresh-source-evidence"};
 let (intent,original,objective,parent)=if let Some((report,witness))=acquired_revision{let mut intent=report["meaning"]["acquiredIntent"].clone();intent["originalContextualRevisionWitness"]=witness;(intent,report["originalSource"].clone(),report["originalObjective"].clone(),report["digest"].clone())}
 else if matches!(s.language.as_str(),"en"|"auto")&&revision(s).is_some(){let report=revision(s).unwrap();(report["meaning"]["acquiredIntent"].clone(),report["originalSource"].clone(),report["originalObjective"].clone(),report["digest"].clone())}
 else{let Some(intent)=source_intent(s,grant,cancel)?else{return Ok(false);};(intent,json!(s.source),json!(s.text),Value::Null)};
 let language=intent["originalContextualRevisionWitness"]["sourceLanguage"].as_str().or_else(||intent["actualOriginalSourceLanguage"].as_str()).filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).map(str::to_owned).unwrap_or_else(||if s.language=="auto"{"en".into()}else{s.language.clone()});
 s.meaning=json!({"act":"semantic-long-form-synthesis","composition":SCHEMA,"topics":intent["topics"],"explicitTargets":intent["explicitTargets"],"acquiredIntent":intent,"originalSource":original,"originalObjective":objective,"revisesReportDigest":parent,"revisionMode":revision_mode,"actualOriginalReportLanguage":intent["actualOriginalSourceLanguage"].as_str().unwrap_or(&language),"actualCurrentRequestedResponseLanguage":language,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceScopedSynthesis":true}]);s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();s.language=language;experience(s,"language.source-long-form-intent",1,Some(true),Value::Null);Ok(true)
}
/// Accept a complete matrix/content reading from the shared conversational
/// source graph, rather than asking the owner to restate it as a report.
pub(super) fn begin_acquired_intent(s:&mut Interaction,intent:Value)->Result<bool,String>{
 if intent["ordinaryConversationalIntent"]!=true||intent["topics"].as_array().is_none_or(|v|v.is_empty()){return Ok(false);}
 let language=intent["actualOriginalSourceLanguage"].as_str().or_else(||intent["sourceLanguage"].as_str()).filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).map(str::to_owned).unwrap_or_else(||if s.language=="auto"{"en".into()}else{s.language.clone()});
 s.meaning=json!({"act":"semantic-long-form-synthesis","composition":SCHEMA,"topics":intent["topics"],"explicitTargets":intent["explicitTargets"],"acquiredIntent":intent,"originalSource":s.source,"originalObjective":s.text,"revisionMode":"ordinary-conversational-synthesis","actualOriginalReportLanguage":language,"actualCurrentRequestedResponseLanguage":language,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sharedConversationIntent":true}]);s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();s.language=language;experience(s,"language.source-conversation-synthesis",1,Some(true),Value::Null);Ok(true)
}
fn witness(b:&Belief,slot:usize)->Value{json!({"actualBeliefSlot":slot,"belief":b.id,"atom":b.atom,"sources":b.sources,"epistemic":b.epistemic,"rule":b.rule,"parentBeliefSlots":b.parents,"valid":b.valid})}
/// Retain actual relevant support and opposition in a physical-memory
/// bounded renewable frontier. Never evict a direct original topic claim
/// simply because an unrelated fixed inventory is full.
fn insert(c:&mut Cursor,b:&Belief,slot:usize,direct:bool,score:u32,memory:u64)->Result<Result<u64,u64>,String>{
 let key=b.atom.key();let w=witness(b,slot);
 if let Some(row)=c.claims.get_mut(&key){
  if row.evidence.contains(&w){return Ok(Ok(0));}
  let extent=crate::cognition::workspace::serialized_extent(&w)?.saturating_mul(4).saturating_add(32);if extent>memory{return Ok(Err(extent));}
  row.evidence.push(w);row.direct|=direct;row.score=row.score.max(score);return Ok(Ok(extent));
 }
 let row=Claim{atom:b.atom.clone(),evidence:vec![w],contrary:vec![],direct,score};let extent=crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4).saturating_add(key.len()as u64*4+128);
 if extent>memory{return Ok(Err(extent));}c.claims.insert(key,row);Ok(Ok(extent))
}
fn hypotheses(s:&Interaction,atom:&Atom,result:&Value)->Vec<Value>{
 let mut rows=vec![];let mut seen=BTreeSet::new();
 for r in result["explanations"].as_array().into_iter().flatten(){
  let Ok(mut a)=decode::<Vec<Atom>>(&r["assumptions"],"synthesis alternative assumptions")else{continue;};
  if a.is_empty()||a.iter().any(|v|v.validate(true).is_err()||v==atom){continue;}
  let rule_ids=r["rules"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if rule_ids.is_empty()||rule_ids.iter().any(|id|!s.knowledge.rules.iter().any(|r|r.id==*id&&!r.epistemic.conditional())){continue;}
  a.sort_by_key(Atom::key);a.dedup();let key=json!([a,rule_ids]).to_string();if !seen.insert(key){continue;}
  rows.push(json!({"target":atom,"assumptions":a,"originalAbductiveWitness":r,"sourceRules":rule_ids,"hypothesesAreFacts":false,"externalEffectsAuthorized":false}));
 }
 rows.sort_by_key(|r|(r["assumptions"].as_array().map(Vec::len).unwrap_or(usize::MAX),r["sourceRules"].as_array().map(Vec::len).unwrap_or(usize::MAX)));rows
}
fn proof_path(s:&Interaction,claim:&Claim,budget:u64,memory:u64,cancel:&AtomicBool)->Result<(Vec<Value>,bool,u64),String>{
 let wanted=claim.evidence.iter().filter_map(|v|v["belief"].as_str()).collect::<BTreeSet<_>>();
 let mut pending=Vec::new();let mut used=0u64;let mut extent=0u64;let mut observed=BTreeSet::new();
 for row in &claim.evidence{
  let Some((id,slot))=row["belief"].as_str().zip(row["actualBeliefSlot"].as_u64().and_then(|v|usize::try_from(v).ok()))else{continue;};
  if s.knowledge.beliefs.get(slot).and_then(Option::as_ref).is_some_and(|b|b.id==id&&b.atom==claim.atom&&json!(b.sources)==row["sources"]){observed.insert(id);pending.push(slot);}
 }
 // Newly admitted source witnesses already retain exact current slots.
 // Legacy compatible cursors with unpinned roots perform one measured
 // source pass, never repeatedly guess identity from a relation label.
 if observed.len()!=wanted.len(){for (slot,belief) in s.knowledge.beliefs.iter().enumerate(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native report proof source".into());}
  if used>=budget{return Ok((vec![],false,used));}used+=1;
  if let Some(b)=belief.as_ref().filter(|b|wanted.contains(b.id.as_str())&&b.atom==claim.atom){if observed.insert(b.id.as_str()){pending.push(slot);}}
  if observed.len()==wanted.len(){break;}
 }}
 if observed.len()!=wanted.len(){return Ok((vec![],false,used));}
 let mut visited=BTreeSet::new();let mut proof=vec![];let mut complete=true;
 while let Some(i)=pending.pop(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native report proof ancestry".into());}
  if !visited.insert(i){continue;}if used>=budget{complete=false;break;}used+=1;
  let Some(b)=s.knowledge.beliefs.get(i).and_then(Option::as_ref).filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time))else{complete=false;continue;};
  let receipt=json!({"slot":i,"belief":b.id,"atom":b.atom,"sourceRule":b.rule,"sources":b.sources,"parentSlots":b.parents,"epistemic":b.epistemic});
  let bytes=crate::cognition::workspace::serialized_extent(&receipt)?.saturating_mul(4).saturating_add(b.parents.len()as u64*24+64);
  if extent.saturating_add(bytes)>memory{complete=false;break;}extent=extent.saturating_add(bytes);
  pending.extend(b.parents.iter().copied());proof.push(receipt);
 }
 proof.sort_by_key(|r|r["slot"].as_u64());Ok((proof,complete&&pending.is_empty(),used))
}
fn argument_plan(s:&Interaction,c:&Cursor)->Value{
 let rows=&c.rendered;let mut edges=vec![];let mut groups=vec![];
 // Indexed source cohorts retain all memberships without constructing
 // a quadratic complete graph for every frequently shared participant.
 // Compatibility edges are exact adjacent source witnesses, not invented
 // causal or temporal direction. Full group membership remains available.
 let mut participants=BTreeMap::<String,Vec<usize>>::new();let mut proof_slots=BTreeMap::<u64,Vec<usize>>::new();let mut proof_ids=BTreeMap::<String,Vec<usize>>::new();let mut polarity=BTreeMap::<String,usize>::new();
 for(i,row)in rows.iter().enumerate(){
  let Ok(atom)=decode::<Atom>(&row["atom"],"source report exact claim")else{continue;};
  for name in entity_mentions(&atom).collect::<BTreeSet<_>>(){participants.entry(name.into()).or_default().push(i);}
  for slot in row["proofPath"].as_array().into_iter().flatten().filter_map(|v|v["slot"].as_u64()).collect::<BTreeSet<_>>(){proof_slots.entry(slot).or_default().push(i);}
  for id in row["evidence"].as_array().into_iter().flatten().filter_map(|v|v["belief"].as_str()).collect::<BTreeSet<_>>(){proof_ids.entry(id.into()).or_default().push(i);}
  if let Some(&j)=polarity.get(&atom.opposite().key()){edges.push(json!({"from":j,"to":i,"kind":"contradictory-source-polarity"}));}
  polarity.insert(atom.key(),i);
 }
 for(name,indices)in participants.into_iter().filter(|(_,indices)|indices.len()>1){
  for pair in indices.windows(2){edges.push(json!({"from":pair[0],"to":pair[1],"kind":"shared-topic-participant","entities":[name],"causalRelationInferred":false}));}
  groups.push(json!({"kind":"shared-topic-participant","actualOriginalParticipant":name,"actualOriginalClaimIndices":indices,"causalRelationInferred":false}));
 }
 for(slot,indices)in proof_slots.into_iter().filter(|(_,indices)|indices.len()>1){
  for pair in indices.windows(2){edges.push(json!({"from":pair[0],"to":pair[1],"kind":"shared-verified-proof-dependency","sharedProofSlots":[slot]}));}
  groups.push(json!({"kind":"shared-verified-proof-dependency","actualSharedProofSlot":slot,"actualOriginalClaimIndices":indices}));
 }
 for(id,indices)in proof_ids.into_iter().filter(|(_,indices)|indices.len()>1){
  for pair in indices.windows(2){edges.push(json!({"from":pair[0],"to":pair[1],"kind":"shared-proof-witness","actualSharedProofWitness":id}));}
  groups.push(json!({"kind":"shared-proof-witness","actualSharedProofWitness":id,"actualOriginalClaimIndices":indices}));
 }
 let topic_sources=s.meaning["topics"].clone();
 let mut trace=topic_sources.as_array().into_iter().flatten().map(|r|json!({"originalSpan":r["sourceSpan"],"originalText":r["originalSourceText"],"candidateRole":"original-topic"})).collect::<Vec<_>>();
 for target in s.meaning["explicitTargets"].as_array().into_iter().flatten(){trace.push(json!({"originalSpan":target["sourceSpan"],"originalText":target["sourceText"],"candidateRole":"original-proposition"}));}
 json!({"schema":"asterion.control.native-semantic-argument-plan/1","originalSourceObligationContract":s.meaning["acquiredIntent"]["sourceObligationContract"],"candidateOriginalSourceTrace":trace,"literalTraceNotIndependentFulfillment":true,"originalObjective":s.meaning["originalObjective"],"topics":topic_sources,"claims":rows,"logicalAndRhetoricalEdges":edges,"actualCompleteIndexedSourceCohorts":groups,"actualCompatibilityEdgesNotCompletePairwiseClique":true,"targetInquiries":c.targets,"actualUnresolvedOriginalInquiryRepresentations":c.source_agenda.unresolved(),"conditionalExplanations":c.hypotheses,"sourceTruthNotAltered":true,"causalIdentificationEstablished":false})
}
fn finish_report(s:&mut Interaction,c:&Cursor,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let resident=crate::cognition::workspace::serialized_extent(c)?.saturating_mul(4);
 let available=memory.saturating_sub(resident);let work=grant["work"].as_u64().unwrap_or(0);
 let original_units=c.rendered.len().saturating_add(c.targets.len()).saturating_add(c.hypotheses.iter().map(|r|r["assumptions"].as_array().map_or(1,Vec::len).saturating_add(1)).sum::<usize>());
 let necessary=(original_units as u64).max(1);
 if work<necessary{s.pending=Some(encode(c)?);s.blocker=json!({"kind":"renewable-work-grant","minimumWork":necessary,"actualOriginalReportProofsRetainedPresentationPending":true});return Ok(());}
 if available<resident/4{s.pending=Some(encode(c)?);s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(resident/4+1),"actualOriginalReportProofsRetainedPresentationPending":true});return Ok(());}
 let mut plan=argument_plan(s,c);let mut sections=vec![];let mut retained_surface_programs=vec![];let lang=s.language.clone();let mut remaining=work.saturating_sub(necessary);
 let topics=s.meaning["topics"].as_array().into_iter().flatten().filter_map(|r|r["entity"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let predicates=c.targets.iter().filter_map(|r|r["atom"]["predicate"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let learned=super::general_hypothesis::relevant(s,&topics,&predicates);plan["sourceLearnedMechanismHypotheses"]=json!(learned);
 let labels=s.meaning["topics"].as_array().into_iter().flatten().filter_map(|v|v["originalSourceText"].as_str()).collect::<Vec<_>>();
 // Actual proof-backed clauses already have their exact native receipt.
 // The common source-discourse planner can compose coherent whole
 // paragraphs without realizing the same source claims another time.
 if !c.rendered.is_empty(){
  let mut parts=vec![];let mut realization=Value::Null;let allowance=remaining/3;
  if allowance>0{let mut local=grant.clone();local["work"]=json!(allowance);local["memoryBytes"]=json!(available/2);
   let composed=match compositional_response::paragraphs(s,&c.rendered,None,&local,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};
   if let Some((paragraphs,receipt))=composed{let used=receipt["actualOptionalDiscourseWorkUsed"].as_u64().unwrap_or(allowance).min(allowance);remaining=remaining.saturating_sub(used);parts.extend(paragraphs.into_iter().map(|(_,text)|text));realization=receipt;}
  }
  if parts.is_empty(){parts.extend(c.rendered.iter().filter_map(|r|r["text"].as_str()).map(str::to_owned));}
  sections.push(json!({"kind":"established-source-findings","title":format!("{}: {}",report_surface::label(&lang,"findings"),labels.join(", ")),"paragraphs":parts,"sourceClauseCount":c.rendered.len(),"nativeRealization":realization,"actualOriginalContraryEvidencePreserved":true}));
 }
 let has_topic_events=s.knowledge.bases.iter().any(|f|!f.epistemic.conditional()&&!f.atom.negative&&f.valid.contains(s.time)&&f.atom.predicate=="event_argument"&&f.atom.arguments.get(2).and_then(Value::as_str).is_some_and(|v|topics.contains(v)));
 let mut event_scope_complete=!has_topic_events;let mut event_surface_complete=!has_topic_events;
 let event_allowance=remaining/6;
 if has_topic_events&&event_allowance>0{let mut local=grant.clone();local["work"]=json!(event_allowance);local["memoryBytes"]=json!(available/4);
  let narrative=event_reasoning::topic_narrative(s,&topics,&local,cancel)?;remaining=remaining.saturating_sub(event_allowance);if let Some(narrative)=narrative{
   let surface=report_surface::narrative(s,&narrative);
   event_scope_complete=narrative["selectedEventCount"].as_u64().unwrap_or(0)>=narrative["directEventCount"].as_u64().unwrap_or(0);
   event_surface_complete=surface["actualCompleteTargetLanguageEventSurface"]==true;
   plan["connectedSourceEventNarrative"]=narrative.clone();
   sections.push(json!({"kind":"connected-source-event-narrative","title":report_surface::label(&lang,"events"),"paragraphs":surface["paragraphs"],"actualSourceNarrative":narrative,"actualNativeSourceNarrativeRealization":surface,"causalIdentificationEstablished":false}));
  }
 }
 let planned=original_units.saturating_add(learned.iter().map(|h|h["premises"].as_array().map_or(1,Vec::len).saturating_add(1)).sum::<usize>()).max(1);
 let surface_allowance=remaining.saturating_mul(3)/4;let mut renderer=report_surface::Renderer::new(grant,surface_allowance,planned);
 let mut consequences=vec![];let mut gaps=vec![];let mut explicit_complete=true;let mut evidence_closure=s.knowledge.complete();let mut grammar_complete=event_surface_complete&&c.rendered.iter().all(|r|r["actualOriginalClaimRealization"]["actualCompleteTargetLanguageGrammar"]==true&&(r["actualContraryClaimRealization"].is_null()||r["actualContraryClaimRealization"]["actualCompleteTargetLanguageGrammar"]==true));
 for row in &c.targets{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native report source conclusion realization".into());}
  let Ok(atom)=decode::<Atom>(&row["atom"],"source report exact target")else{explicit_complete=false;continue;};let proof=&row["actualProof"];let status=proof["status"].as_str().unwrap_or("unknown");
  let explicit=optional_frontier::required_target(row);
  if explicit{evidence_closure&=proof["closureComplete"]==true;}
  if explicit&&!matches!(status,"supported"|"refuted"){explicit_complete=false;}
  let surface=renderer.atom(s,&atom,cancel)?;grammar_complete&=surface["actualCompleteTargetLanguageGrammar"]==true;
  let mut actual_rows=vec![surface.clone()];let deferred=!explicit&&(row["actualOptionalInquiryProofDeferred"]==true||proof.is_null());let mut text=report_surface::qualify(&lang,if deferred{"deferred-inquiry"}else{status},report_surface::text(&surface));
  // Variable-bearing inquiries retain each actual complete binding rather
  // than presenting the open relation as a single factual conclusion.
  if atom.validate(true).is_err(){for solution in proof["solutions"].as_array().into_iter().flatten(){
   let Ok(bindings)=decode::<Bindings>(&solution["bindings"],"native report query complete binding")else{continue;};let bound=semantic::substitute_atom(&atom,&bindings)?;if bound.validate(true).is_err(){continue;}
   if !solution["evidence"].as_array().is_some_and(|rows|rows.iter().any(|w|w["atom"]==json!(bound)&&w["supportsRequestedPolarity"]!=false)){continue;}
   let realization=renderer.atom(s,&bound,cancel)?;grammar_complete&=realization["actualCompleteTargetLanguageGrammar"]==true;text.push(' ');text.push_str(&report_surface::statement(&lang,report_surface::text(&realization)));actual_rows.push(realization);
  }}
  retained_surface_programs.push(json!({"actualOriginalTarget":row,"actualTargetProofStatus":status,"actualExactNativeTargetRealizations":actual_rows,"actualDeliveredTargetText":text,"worldFactsAsserted":false}));
  if matches!(status,"supported"|"refuted"){consequences.push(text);}else{gaps.push(text);}
 }
 if !consequences.is_empty(){sections.push(json!({"kind":"supported-objective-consequences","title":report_surface::label(&lang,"consequences"),"paragraphs":consequences}));}
 let verified=c.hypotheses.iter().filter(|r|r["independentlyVerifiedConditionalRoute"]==true).collect::<Vec<_>>();
 if !verified.is_empty(){
  let mut paragraphs=vec![];let mut frequencies=BTreeMap::<String,(Atom,usize)>::new();
  for row in &verified{
   let target=decode::<Atom>(&row["target"],"conditional synthesis objective")?;let assumptions=decode::<Vec<Atom>>(&row["assumptions"],"conditional synthesis conditions")?;
   let conclusion=renderer.atom(s,&target,cancel)?;grammar_complete&=conclusion["actualCompleteTargetLanguageGrammar"]==true;
   let mut surfaces=vec![];let mut parts=vec![];
   for atom in assumptions{frequencies.entry(atom.key()).or_insert((atom.clone(),0)).1+=1;let surface=renderer.atom(s,&atom,cancel)?;grammar_complete&=surface["actualCompleteTargetLanguageGrammar"]==true;parts.push(report_surface::statement(&lang,report_surface::text(&surface)));surfaces.push(surface);}
   let text=format!("{} {}",report_surface::qualify(&lang,"conditional",report_surface::text(&conclusion)),report_surface::qualify(&lang,"premises",&parts.join(if lang=="ja"{""}else{" "})));
   paragraphs.push(text.clone());retained_surface_programs.push(json!({"actualIndependentlyReplayedConditionalHypothesis":row,"actualConclusionRealization":conclusion,"actualJointPremiseRealizations":surfaces,"actualDeliveredConditionalText":text,"worldFactsAsserted":false}));
  }
  if verified.len()>1{if let Some((a,_))=frequencies.into_values().max_by_key(|(_,n)|*n).filter(|(_,n)|*n>1){let surface=renderer.atom(s,&a,cancel)?;grammar_complete&=surface["actualCompleteTargetLanguageGrammar"]==true;let text=report_surface::qualify(&lang,"common-inquiry",report_surface::text(&surface));paragraphs.push(text.clone());retained_surface_programs.push(json!({"actualCommonAlternativeInquiry":surface,"actualDeliveredText":text,"worldFactsAsserted":false}));}}
  sections.push(json!({"kind":"conditional-explanations-and-novel-inquiries","title":report_surface::label(&lang,"hypotheses"),"paragraphs":paragraphs,"worldFactsAsserted":false}));
 }
 if !learned.is_empty(){
  let mut paragraphs=vec![];for h in &learned{
   let Ok(conclusion)=decode::<Atom>(&h["conclusion"],"previously acquired candidate conclusion")else{continue;};let Ok(premises)=decode::<Vec<Atom>>(&h["premises"],"previously acquired candidate conditions")else{continue;};
   let head=renderer.atom(s,&conclusion,cancel)?;let mut parts=vec![];let mut proofs=vec![];
   for a in premises{let surface=renderer.atom(s,&a,cancel)?;grammar_complete&=surface["actualCompleteTargetLanguageGrammar"]==true;parts.push(report_surface::statement(&lang,report_surface::text(&surface)));proofs.push(surface);}
   grammar_complete&=head["actualCompleteTargetLanguageGrammar"]==true;
   let text=format!("{} {}",report_surface::qualify(&lang,"conditional",report_surface::text(&head)),report_surface::qualify(&lang,"premises",&parts.join(if lang=="ja"{""}else{" "})));
   paragraphs.push(text.clone());retained_surface_programs.push(json!({"actualPreviouslyAcquiredCandidateMechanism":h,"actualConclusionRealization":head,"actualJointPremiseRealizations":proofs,"actualDeliveredConditionalText":text,"worldFactsAsserted":false}));
  }
  if !paragraphs.is_empty(){sections.push(json!({"kind":"source-learned-mechanism-hypotheses","title":report_surface::label(&lang,"learned"),"paragraphs":paragraphs,"hypothesesNotUsedAsEstablishedFacts":true,"requiresIndependentTesting":true}));}
 }
 remaining=remaining.saturating_sub(renderer.used());
 let witness_ids=c.rendered.iter().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).filter_map(|r|r["belief"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 if !witness_ids.is_empty()&&remaining>=witness_ids.len()as u64&&c.rendered.iter().any(|r|r["proofPath"].as_array().is_some_and(|p|p.iter().any(|row|row["sourceRule"].is_string()))) {
  let mut local=grant.clone();local["work"]=json!(remaining);local["memoryBytes"]=json!(available/4);
  let argument=super::argument_discourse::compose_with_claims(s,&witness_ids,&c.rendered,&local,cancel)?;remaining=0;if let Some(argument)=argument{plan["compositionalArgumentProof"]=argument.clone();let paragraphs=argument["rhetoricalMoves"].as_array().into_iter().flatten().filter(|r|matches!(r["operator"].as_str(),Some("logical-entailment"|"conditional-entailment"|"explicit-contrast"|"distinct-proof-routes"))).filter_map(|r|r["text"].as_str()).map(str::to_owned).collect::<Vec<_>>();
   if !paragraphs.is_empty(){sections.push(json!({"kind":"compositional-source-argument","title":report_surface::label(&lang,"argument"),"paragraphs":paragraphs,"argumentProof":argument["actualProofGraph"],"causalIdentificationEstablished":false}));}
  }
 }
 if c.rendered.is_empty()&&plan["connectedSourceEventNarrative"].is_null(){gaps.push(report_surface::label(&lang,"none").into());}
 let unresolved_content=s.meaning["acquiredIntent"]["actualUnresolvedOriginalContentScopes"].as_array().is_some_and(|v|!v.is_empty());
 let actual_source_evidence=!c.rendered.is_empty()||plan["connectedSourceEventNarrative"].is_object()||c.targets.iter().any(|r|matches!(r["actualProof"]["status"].as_str(),Some("supported"|"refuted")));
 let complete_scope=actual_source_evidence&&c.source_agenda.required_complete()&&!c.source_agenda.required_unresolved()&&c.omitted==0&&explicit_complete&&!unresolved_content&&event_scope_complete;
 let optional_frontier=optional_frontier::make(s,c)?;let optional_deferred=optional_frontier.is_object();
 if !complete_scope||!evidence_closure{gaps.push(report_surface::label(&lang,"deferred").into());}
 if optional_deferred{gaps.push(report_surface::label(&lang,"optional-frontier").into());}
 if !gaps.is_empty(){sections.push(json!({"kind":"uncertainty-and-next-inquiry","title":report_surface::label(&lang,"limits"),"paragraphs":gaps}));}
 let text=sections.iter().map(|r|format!("{}
{}",r["title"].as_str().unwrap_or_default(),r["paragraphs"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("

"))).collect::<Vec<_>>().join("

");
 let presentation_extent=crate::cognition::workspace::serialized_extent(&plan)?.saturating_add(crate::cognition::workspace::serialized_extent(&sections)?).saturating_add(crate::cognition::workspace::serialized_extent(&retained_surface_programs)?).saturating_add(crate::cognition::workspace::serialized_extent(&optional_frontier)?).saturating_add(text.len()as u64).saturating_mul(4);
 if presentation_extent>available/2{s.pending=Some(encode(c)?);s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(presentation_extent.saturating_mul(2)),"actualOriginalReportProofsRetainedPresentationPending":true});experience(s,"language.native-long-form-synthesis-presentation",work.saturating_sub(remaining),None,Value::Null);return Ok(());}
 let mut roots=source_roots(&plan);roots.extend(source_roots(&optional_frontier));roots.retain(|v|!v.starts_with("synthesis-hypothesis:")&&!v.starts_with("hypothetical-assumption:"));if let Some(source)=s.meaning["originalSource"].as_str(){roots.insert(source.to_owned());}roots.insert(s.source.clone());
 let mut report=seal(json!({"schema":SCHEMA,"originalSource":s.meaning["originalSource"],"originalObjective":s.meaning["originalObjective"],"revisionSource":s.source,"priorReportDigest":s.meaning["revisesReportDigest"],"meaning":s.meaning,"sourceRoots":roots,"knowledgeRevision":s.knowledge.revision,"sections":sections,"claimDependencies":c.rendered.iter().map(|r|json!({"atom":r["atom"],"status":if r["contraryEvidence"].as_array().is_some_and(|v|!v.is_empty()){"inconsistent"}else{"supported"}})).collect::<Vec<_>>(),"targetDependencies":c.targets.iter().map(|r|json!({"atom":r["atom"],"status":r["actualProof"]["status"]})).collect::<Vec<_>>(),"actualCompleteOriginalSourceCoverage":complete_scope,"actualTargetLanguageNativeGrammarComplete":grammar_complete,"actualRenewableOptionalInquiryFrontier":optional_frontier,"externalEffectsAuthorized":false,"worldFactsAsserted":false,"originalObjectiveModified":false}))?;
 let mut retention=false;let retention_budget=(if s.meaning_memory_grant==0{memory}else{s.meaning_memory_grant}).min(memory)/16;
 let mut rows=reports(s);rows.retain(|r|r["originalSource"]!=report["originalSource"]);
 let old_extent=crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(4);
 if old_extent.saturating_add(crate::cognition::workspace::serialized_extent(&report)?.saturating_mul(4))>retention_budget{
  // Keep the exact original objective, source dependencies and revision
  // contract even when the complete generated prose is not resident.
  report["actualOriginalFullGeneratedReportDigest"]=report["digest"].clone();report["actualFullReportSectionSurfaceNotRetained"]=json!(true);report["sections"]=json!([]);report=seal(report)?;
 }
 if valid(&report)&&old_extent.saturating_add(crate::cognition::workspace::serialized_extent(&report)?.saturating_mul(4))<=retention_budget{rows.insert(0,report.clone());write(s,&rows);retention=true;}
 let delivery_contract=json!({"schema":"asterion.control.native-source-report-delivery/1","actualOriginalOwnerUtteranceSource":s.source,"actualOriginalOwnerUtteranceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalReportObjectiveSource":s.meaning["originalSource"],"actualOriginalReportMeaningDigest":digest("control.source-report-original-meaning",&s.meaning)?,"actualCurrentKnowledgeRevision":s.knowledge.revision,"actualOriginalArgumentPlanDigest":digest("control.source-report-argument-plan",&plan)?,"actualExactNativeSectionsDigest":digest("control.source-report-native-sections",&json!(sections))?,"actualExactNativeReportResponseSha256":asterion_store::persistence::hash(text.as_bytes()),"actualCompleteOriginalSourceCoverage":complete_scope,"actualTargetLanguageNativeGrammarComplete":grammar_complete,"externalEffectsAuthorized":false});
 s.answers=json!({"actualNativeReportDeliveryContract":delivery_contract,"status":if complete_scope&&evidence_closure{"source-grounded-long-form-synthesis"}else{"partial-source-grounded-long-form-synthesis"},"originalObjective":s.meaning["originalObjective"],"argumentPlan":plan,"sections":sections,"reportDigest":report["digest"],"actualRetainedReportAvailable":retention,"actualReportSourceAndRevisionRetentionDeferred":!retention,"actualEvidenceClosureVerified":evidence_closure,"actualCompleteOriginalSourceCoverage":complete_scope,"actualCompleteOriginalTargetQuestionProof":explicit_complete,"actualTargetLanguageNativeGrammarComplete":grammar_complete,"actualNativeReportSurfacePrograms":retained_surface_programs,"actualReportPresentationLanguage":lang,"actualOriginalSourceAgendaComplete":c.source_agenda.required_complete(),"actualOptionalSourceAgendaEnumerationComplete":c.source_agenda_complete,"actualOptionalSourceInquiryFrontierDeferred":optional_deferred,"actualOptionalSourceInquiryFrontierRetainedInReport":optional_deferred&&retention,"actualRenewableOptionalInquiryFrontier":optional_frontier,"actualUnresolvedOriginalInquiryRepresentations":c.source_agenda.unresolved(),"allHypothesesMarkedConditional":true,"causalIdentificationEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"nativeGeneralLanguageQualified":false});
 s.responses.push(json!({"text":text,"basis":"native-source-planned-long-form-synthesis"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"language.native-long-form-synthesis-presentation",work.saturating_sub(remaining),Some(complete_scope&&evidence_closure),Value::Null);Ok(())
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let topics=s.meaning["topics"].as_array().into_iter().flatten().filter_map(|r|r["entity"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let identity=digest("control.long-form-synthesis-input",&json!([s.knowledge.revision,s.meaning,s.time]))?;
 let mut c=if let Some(cp)=&s.pending{let c=decode::<Cursor>(cp,"native synthesis continuation")?;if c.identity!=identity{return Err("E_CONTINUATION: synthesis source identity".into());}c}
 else{Cursor{identity,stage:"direct".into(),position:0,claims:BTreeMap::new(),neighbors:BTreeSet::new(),targets:vec![],target_index:0,hypotheses:vec![],candidate_rows:vec![],candidate_index:0,child:None,rendered:vec![],omitted:0,scanned:0,work:0,source_agenda:source_agenda::Agenda::default(),source_agenda_complete:false,render_order:vec![],optional_remaining:None,optional_restored:false,optional_pending_target_index:None,optional_target_checkpoint:None,optional_abduction:Value::Null,optional_gap:Value::Null}};
 let limit=grant["work"].as_u64().unwrap_or(10000);let start=c.work;let mut resident=crate::cognition::workspace::serialized_extent(&c)?.saturating_mul(4);
  while c.work-start<limit&&c.stage!="complete"{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native semantic synthesis".into());}
  let remaining=limit-(c.work-start);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let available=memory.saturating_sub(resident);
  if available==0{s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident+1});break;}
  match c.stage.as_str(){
   "direct"|"related"|"contrary"=>{
    if c.position>=s.knowledge.beliefs.len(){
     if c.stage=="direct"{
      // Complete direct participants seed one coherent related-source
      // cohort. Expand membership by actual retained source roles rather
      // than an arbitrary count or speculative associative labels.
      let neighbors=c.claims.values().flat_map(|row|entity_mentions(&row.atom)).map(str::to_owned).collect::<BTreeSet<_>>();
      let extent=neighbors.iter().map(|name|name.len()as u64*4+64).fold(0u64,u64::saturating_add);
      if extent>available{s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(extent),"actualOriginalRelatedSourceAgendaRetained":true});break;}
      c.neighbors=neighbors;resident=resident.saturating_add(extent);c.stage="related".into();
     }
     else if c.stage=="related"{c.stage="contrary".into();}
     else{c.stage="targets".into();}c.position=0;continue;
    }
    let i=c.position;c.work+=1;c.scanned+=1;
    let Some(b)=s.knowledge.beliefs[i].as_ref().filter(|b|b.valid.contains(s.time)&&!b.epistemic.conditional())else{c.position+=1;continue;};
    if b.atom.predicate.starts_with("event_"){c.position+=1;continue;}
    let admission=if c.stage=="direct"&&touches(&b.atom,&topics){let score=24+entity_mentions(&b.atom).filter(|v|topics.contains(*v)).count() as u32*4;insert(&mut c,b,i,true,score,available/2)?}
    else if c.stage=="related"&&!touches(&b.atom,&topics)&&touches(&b.atom,&c.neighbors){insert(&mut c,b,i,false,8,available/2)?}
    else if c.stage=="contrary"{
      if let Some(row)=c.claims.get_mut(&b.atom.opposite().key()){
       let w=witness(b,i);if row.contrary.contains(&w){Ok(0)}else{let extent=crate::cognition::workspace::serialized_extent(&w)?.saturating_mul(4).saturating_add(32);
        if extent>available/2{Err(extent)}else{row.contrary.push(w);Ok(extent)}}
      }else{Ok(0)}
    }else{Ok(0)};
    match admission{Ok(extent)=>{resident=resident.saturating_add(extent);c.position+=1;},Err(extent)=>{s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(extent.saturating_mul(2)),"actualOriginalSourceClaimPositionRetained":i,"actualSourceEvidenceNotEvicted":true});break;}}
   },
   "targets"=>{
    if !c.optional_restored&&optional_frontier::restore(s,&mut c,available/2)?{resident=crate::cognition::workspace::serialized_extent(&c)?.saturating_mul(4);continue;}
    let optional=c.source_agenda.required_complete();
    if optional&&c.optional_remaining.is_none(){c.optional_remaining=Some(remaining/if s.meaning["revisionMode"]=="expanded-source-coverage"{2}else{4});}
    let admitted_work=if optional{remaining.min(c.optional_remaining.unwrap_or(0))}else{remaining};
    if optional&&admitted_work==0{c.optional_gap=json!({"kind":"adaptive-optional-work-allocation","actualOriginalRequiredInquiryEvaluationContinuesIndependently":true});c.stage="abduce".into();c.target_index=0;continue;}
    let agenda_extent=crate::cognition::workspace::serialized_extent(&c.source_agenda)?.saturating_add(crate::cognition::workspace::serialized_extent(&c.targets)?).saturating_mul(4);
    let admitted_memory=available/2+agenda_extent;
    let result=source_agenda::advance(s,&c.claims,&topics,&c.neighbors,&mut c.source_agenda,&mut c.targets,admitted_work,admitted_memory,cancel)?;
    c.work=c.work.saturating_add(result.work);if optional{c.optional_remaining=Some(c.optional_remaining.unwrap_or(0).saturating_sub(result.work));}resident=crate::cognition::workspace::serialized_extent(&c)?.saturating_mul(4);
    c.source_agenda_complete=result.complete;
    // Evaluate each actual original/optional inquiry before taking up
    // further speculative source combinations. All completed evidence
    // remains available while optional exploration has its own renewal.
    if c.target_index<c.targets.len()||result.complete{c.stage="target-proof".into();s.blocker=Value::Null;continue;}
    if result.blocker.is_null(){continue;}
    if optional{
     c.optional_gap=result.blocker;c.stage="abduce".into();c.target_index=0;s.blocker=Value::Null;continue;
    }
    s.blocker=result.blocker;
    if s.blocker["kind"]=="memory"{let required=s.blocker["minimumMemoryBytes"].as_u64().unwrap_or(0);s.blocker["minimumMemoryBytes"]=json!(resident.saturating_sub(agenda_extent).saturating_add(required.saturating_sub(agenda_extent).saturating_mul(2)).max(resident));}
    break;
   },
   "target-proof"=>{
    if c.target_index>=c.targets.len(){
     if c.source_agenda_complete{c.stage="abduce".into();c.target_index=0;}else{c.stage="targets".into();}continue;
    }
    let optional=!optional_frontier::required_target(&c.targets[c.target_index]);
    if optional&&c.optional_remaining.is_none(){c.optional_remaining=Some(remaining/if s.meaning["revisionMode"]=="expanded-source-coverage"{2}else{4});}
    let allowance=if optional{remaining.min(c.optional_remaining.unwrap_or(0))}else{remaining};
    if optional&&allowance==0{optional_frontier::defer_target(&mut c,json!({"kind":"adaptive-optional-work-allocation"}));continue;}
    let atom=decode::<Atom>(&c.targets[c.target_index]["atom"],"source synthesis actual query")?;
    let result=query::execute(&s.knowledge,&[atom],s.time,c.child.as_ref(),&json!({"work":allowance,"memoryBytes":available}),Projection::Bindings,None,cancel)?;
    let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);let charged=if result["complete"]==true{used.max(1)}else{used};c.work=c.work.saturating_add(charged);
    if optional{c.optional_remaining=Some(c.optional_remaining.unwrap_or(0).saturating_sub(charged));}
    if result["complete"]!=true{
     c.child=Some(result["checkpoint"].clone());
     if optional&&(c.optional_remaining==Some(0)||result["blocker"]["kind"]=="memory"||charged==0){optional_frontier::defer_target(&mut c,result["blocker"].clone());continue;}
     s.blocker=result["blocker"].clone();break;
    }
    c.targets[c.target_index]["actualProof"]=result["answer"].clone();c.targets[c.target_index]["actualOptionalInquiryProofDeferred"]=json!(false);c.child=None;c.target_index+=1;
   },
   "abduce"=>{
    if c.target_index>=c.targets.len(){c.stage="render".into();c.position=0;continue;}
    if c.optional_remaining.is_none(){c.optional_remaining=Some(remaining/if s.meaning["revisionMode"]=="expanded-source-coverage"{2}else{4});}
    if c.optional_remaining==Some(0){
     if c.optional_abduction.is_null()&&c.targets.iter().skip(c.target_index).any(|row|row["actualProof"]["status"]=="unknown"&&row["actualAbductionComplete"]!=true){optional_frontier::defer_abduction(&mut c,json!({"kind":"adaptive-optional-work-allocation"}));}
     else{c.stage="render".into();c.position=0;}continue;
    }
    if c.optional_abduction.is_object()&&optional_frontier::restore_abduction(&mut c)?{continue;}
    if c.targets[c.target_index]["actualProof"]["status"]!="unknown"||c.targets[c.target_index]["actualAbductionComplete"]==true{c.target_index+=1;c.work+=1;continue;}
    let atom=decode::<Atom>(&c.targets[c.target_index]["atom"],"synthesis inquiry target")?;
    if atom.validate(true).is_err(){c.targets[c.target_index]["actualGroundAbductiveFormUnavailable"]=json!(true);c.target_index+=1;c.work+=1;continue;}
    let allowance=remaining.min(c.optional_remaining.unwrap_or(0));
    let mut request=json!({"operation":"cognition.semantic.abduce","query":[atom],"facts":s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)).collect::<Vec<_>>(),"rules":s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()).collect::<Vec<_>>(),"time":s.time,"workGrant":allowance,"memoryBytes":available/2});
    if let Some(cp)=&c.child{request["checkpoint"]=cp.clone();}
    let result=semantic::execute_cancelable(&request,cancel)?;let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);let charged=if result["complete"]==true{used.max(1)}else{used};c.work=c.work.saturating_add(charged);c.optional_remaining=Some(c.optional_remaining.unwrap_or(0).saturating_sub(charged));
    if result["complete"]!=true{
     c.child=Some(result["checkpoint"].clone());if c.optional_remaining==Some(0)||result["state"]=="blocked"||charged==0{optional_frontier::defer_abduction(&mut c,result["reason"].clone());continue;}s.blocker=result["reason"].clone();break;
    }
    c.child=None;c.candidate_rows=hypotheses(s,&atom,&result);c.candidate_index=0;c.stage="qualify".into();
   },
   "qualify"=>{
    let Some(row)=c.candidate_rows.get(c.candidate_index).cloned()else{c.targets[c.target_index]["actualAbductionComplete"]=json!(true);c.target_index+=1;c.candidate_rows.clear();c.stage="abduce".into();continue;};
    let allowance=remaining.min(c.optional_remaining.unwrap_or(0));
    if allowance==0{optional_frontier::defer_abduction(&mut c,json!({"kind":"adaptive-optional-work-allocation"}));continue;}
    let mut request=json!({"operation":"cognition.semantic.hypothetical","knowledge":s.knowledge,"query":[row["target"]],"assumptions":row["assumptions"],"time":s.time,"sourceRoot":format!("synthesis-hypothesis:{}",digest("control.synthesis-hypothesis",&row)?),"grant":{"work":allowance,"memoryBytes":available}});
    if let Some(cp)=&c.child{request=json!({"operation":"cognition.semantic.hypothetical","checkpoint":cp,"grant":{"work":allowance,"memoryBytes":available}});}
    let result=semantic::execute_cancelable(&request,cancel)?;let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);let charged=if result["complete"]==true{used.max(1)}else{used};c.work=c.work.saturating_add(charged);c.optional_remaining=Some(c.optional_remaining.unwrap_or(0).saturating_sub(charged));
    if result["complete"]!=true{
     c.child=result.get("checkpoint").filter(|v|!v.is_null()).cloned();
     if c.optional_remaining==Some(0)||result["state"]=="blocked"||charged==0{optional_frontier::defer_abduction(&mut c,result["blocker"].clone());continue;}s.blocker=result["blocker"].clone();break;
    }
    let qualified=result["baseModified"]==false&&result["alternative"]["closureComplete"]==true&&result["alternative"]["conditionalSolutions"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|r["contraryEvidence"].as_array().is_none_or(Vec::is_empty)));
    let mut r=row;r["independentlyVerifiedConditionalRoute"]=json!(qualified);r["conditionalProof"]=result["alternative"].clone();r["actualProof"]=result["factual"].clone();c.hypotheses.push(r);c.child=None;c.candidate_index+=1;
   },
   "render"=>{
    if c.render_order.is_empty()&&!c.claims.is_empty(){
     // Build a renewable deterministic source rank once, not for each
     // generated clause. Ranking is presentation order, not proof truth.
     let cost=(c.claims.len()as u64).saturating_mul((usize::BITS-c.claims.len().max(1).leading_zeros())as u64).max(1);
     if cost>remaining{s.blocker=json!({"kind":"renewable-work-grant","minimumWork":cost,"actualSourceClaimOrderPending":true});break;}
     let mut keys=c.claims.keys().cloned().collect::<Vec<_>>();keys.sort_by(|a,b|c.claims[b].score.cmp(&c.claims[a].score).then(a.cmp(b)));
     let bytes=keys.iter().map(|k|k.len()as u64*4+32).fold(0u64,u64::saturating_add);
     if bytes>available/2{s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(bytes.saturating_mul(2)),"actualSourceClaimOrderPending":true});break;}
     c.render_order=keys;c.work=c.work.saturating_add(cost);resident=resident.saturating_add(bytes);continue;
    }
    let Some(key)=c.render_order.get(c.position)else{c.stage="complete".into();continue;};
    let row=c.claims.get(key).ok_or("E_CONTINUATION: original source claim rendering key")?;
    let fair=(remaining/(c.render_order.len().saturating_sub(c.position).max(1)as u64)).max(1);let mut local=grant.clone();local["work"]=json!(fair);local["memoryBytes"]=json!(available/2);
    let mut renderer=report_surface::Renderer::new(&local,fair.saturating_mul(3)/4,if row.contrary.is_empty(){1}else{2});
    let source=renderer.atom(s,&row.atom,cancel)?;let mut text=report_surface::statement(&s.language,report_surface::text(&source));let mut contrary=Value::Null;
    if !row.contrary.is_empty(){contrary=renderer.atom(s,&row.atom.opposite(),cancel)?;text=format!("{} {}",report_surface::qualify(&s.language,"inconsistent",&text),report_surface::qualify(&s.language,"contrary",report_surface::text(&contrary)));}
    let (path,complete,proof_work)=proof_path(s,row,fair.saturating_sub(renderer.used()),available/8,cancel)?;
    let display=if row.contrary.is_empty(){source["actualNativeScopeSurface"].clone()}else{Value::Null};
    let rendered=json!({"atom":row.atom,"text":text,"actualNativeScopeSurface":display,"actualOriginalClaimRealization":source,"actualContraryClaimRealization":contrary,"direct":row.direct,"evidence":row.evidence,"contraryEvidence":row.contrary,"proofPath":path,"actualFullProofAncestryPresented":complete});
    let bytes=crate::cognition::workspace::serialized_extent(&rendered)?.saturating_mul(4);c.work=c.work.saturating_add(renderer.used().saturating_add(proof_work).max(1));
    if bytes>available/2{s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(bytes.saturating_mul(2)),"actualOriginalClaimRenderingRetained":true});break;}
    c.rendered.push(rendered);c.position+=1;
   },_=>return Err("E_STATE: native semantic synthesis stage".into())
  }
  if !matches!(c.stage.as_str(),"direct"|"related"|"contrary"){resident=crate::cognition::workspace::serialized_extent(&c)?.saturating_mul(4);}
 }
 experience(s,"language.native-long-form-synthesis",c.work-start,None,Value::Null);
 if c.stage=="complete"{let mut local=grant.clone();local["work"]=json!(limit.saturating_sub(c.work-start));finish_report(s,&c,&local,cancel)}else{s.pending=Some(encode(&c)?);Ok(())}
}
pub(super) fn verified_delivery(s:&Interaction,answer:&str)->bool{report_verification::verified_delivery(s,answer)}
pub(super) fn verified_source_evidence(s:&Interaction,answer:&str)->bool{report_verification::verified_evidence(s,answer)}
/// Actual later source change can stale a previous section; retain the
/// original objective and identify only the propositions that changed.
pub(super) fn observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||!s.knowledge.complete()||!matches!(s.meaning["act"].as_str(),Some("assert"|"rule"))||!registered_utterance(&s.source){return Ok(());}
 let mut rows=reports(s);let scan=s.knowledge.beliefs.len().max(1)as u64;let mut remaining=budget;let mut updates=vec![];
 let mut changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|relation_shape(&f.atom)).collect::<BTreeSet<_>>();
 for rule in &s.knowledge.rules{if rule.sources.contains(&s.source){changed.insert(relation_shape(&rule.conclusion));}}
 for _ in 0..64{let next=changed.iter().cloned().chain(s.knowledge.rules.iter().filter(|r|r.premises.iter().any(|a|changed.contains(&relation_shape(a)))).map(|r|relation_shape(&r.conclusion))).collect::<BTreeSet<_>>();if next==changed||next.len()>256{break;}changed=next;}
 for r in &mut rows{
  let mut revisions=vec![];
  for row in r["claimDependencies"].as_array().into_iter().flatten().chain(r["targetDependencies"].as_array().into_iter().flatten()){
   if remaining<scan||cancel.load(Ordering::Acquire){break;}let Ok(atom)=decode::<Atom>(&row["atom"],"retained synthesis dependency")else{continue;};if !changed.contains(&relation_shape(&atom)){continue;}
   let result=s.knowledge.query(&atom,s.time)?;remaining-=scan;
   if result["status"]!=row["status"]{revisions.push(json!({"atom":atom,"previousStatus":row["status"],"currentStatus":result["status"],"currentProof":result}));}
  }
  if revisions.is_empty(){continue;}
  let update=json!({"originalReportSource":r["originalSource"],"originalObjective":r["originalObjective"],"newEvidenceSource":s.source,"changedClaimOrInquiryEvidence":revisions,"revisionRecommended":true,"originalDocumentPreserved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
  let mut next=r.clone();next["lastReassessment"]=update.clone();next=seal(next)?;if valid(&next){*r=next;updates.push(update);}
 }
 if !updates.is_empty(){write(s,&rows);s.answers["longFormSynthesisReassessment"]=json!(updates);s.responses.push(json!({"text":match s.language.as_str(){"fr"=>"Ce changement affecte aussi les éléments d’une analyse précédente. Son document d’origine est conservé et les conclusions concernées sont signalées pour révision.","de"=>"Diese Änderung betrifft auch die Belege einer früheren Analyse. Das Originaldokument bleibt erhalten; die betroffenen Aussagen sind zur Überarbeitung markiert.","ja"=>"この変更は以前の分析の根拠にも影響します。元の文書を保持し、影響を受けた結論を見直し対象として記録しました。",_=>"That source change also affects the evidence behind an earlier analysis. Its original document is preserved and the affected claims are marked for revision."},"basis":"actual-source-synthesis-reassessment"}));}
 if remaining<budget{experience(s,"language.reassess-source-analysis",budget-remaining,Some(true),Value::Null);}Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{reports(s).iter().flat_map(source_roots).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut out=vec![];for mut r in reports(s){if r["originalSource"].as_str().is_some_and(|v|removed.contains(v)){continue;}
  if !source_roots(&r).is_disjoint(removed){for key in ["sections","claimDependencies","targetDependencies","lastReassessment","sourceRoots","actualRenewableOptionalInquiryFrontier"]{r.as_object_mut().map(|m|m.remove(key));}r["requiresRevisionAfterSourceWithdrawal"]=json!(true);}
  if let Ok(r)=seal(r){if valid(&r){out.push(r);}}
 }json!(out)
}
