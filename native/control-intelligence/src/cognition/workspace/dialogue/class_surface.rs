//! Source-native copular/property generation. Original source grammar provides
//! abstract role placement, auxiliary inflection, agreement, articles and
//! lexical form observations. Generated sentences are independently parsed
//! to the exact spoken semantic atom; lexical source counts are not facts.
use super::*;
use control_language_structure::{multilingual_pack::Pack,source_morphosyntax as morph};

fn lexical_class(a:&Atom,language:&str)->Option<(String,String)>{
 if a.predicate!="be"||a.arguments.len()!=2||a.validate(true).is_err(){return None;}
 let (l,kind,lemma)={let mut parts=a.arguments[1].as_str()?.splitn(3,':');(parts.next()?,parts.next()?,parts.next()?)};
 if l!=language||!matches!(kind,"class"|"property")||lemma.is_empty(){return None;}Some((kind.into(),lemma.into()))
}
#[derive(Clone)]struct Subject{surface:String,person:String,number:String,gender:Option<String>,weight:u64,witness:Value}
fn subject_forms(s:&Interaction,atom:&Atom,grammar:&Value)->Vec<Subject>{
 let Some(entity)=atom.arguments.first().and_then(Value::as_str)else{return vec![];};let inventory=&grammar["actualOriginalCopularConstructionInventory"];
 // Output participant perspective is semantic before selecting any surface.
 let deictic=match entity{"i"=>Some(("2","Sing")),"you"=>Some(("1","Sing")),"we"|"us"=>return vec![],_=>None};
 if let Some((person,number))=deictic{return inventory["subjectPronounForms"].as_array().into_iter().flatten().filter(|r|r["person"]==person&&r["number"]==number).filter_map(|r|Some(Subject{surface:r["surface"].as_str()?.into(),person:person.into(),number:number.into(),gender:r["gender"].as_str().filter(|v|matches!(*v,"Masc"|"Fem"|"Neut"|"Com")).map(str::to_owned),weight:r["observations"].as_u64()?,witness:r.clone()})).collect();}
 let roles=role_discourse::live_roles(s);let mut numbers=BTreeSet::<String>::new();let mut genders=BTreeSet::<String>::new();let mut support=vec![];
 for r in roles.iter().filter(|r|r["participant"]["entity"]==entity&&r["originalSourceLanguage"]==s.language){if let Some(p)=multilingual_references::retained_role_morphology(s,&r["participant"],&s.language){if let Some(v)=morph::unique_feature(&p,"Number"){numbers.insert(v);}if let Some(v)=morph::unique_feature(&p,"Gender"){genders.insert(v);}support.push(r.clone());}}
 for b in s.knowledge.live_relation_beliefs("grammatical_number",2,s.time){if !b.atom.negative&&!b.epistemic.conditional()&&b.atom.arguments.first().and_then(Value::as_str)==Some(entity)&&!s.knowledge.live_relation_beliefs("grammatical_number",2,s.time).any(|p|p.atom==b.atom.opposite()){match b.atom.arguments.get(1).and_then(Value::as_str){Some("singular")=>{numbers.insert("Sing".into());},Some("plural")=>{numbers.insert("Plur".into());},_=>{}}}}
 if numbers.len()>1||genders.len()>1{return vec![];}let actual_number=!numbers.is_empty();let number=numbers.into_iter().next().unwrap_or_else(||"Sing".into());let gender=genders.into_iter().next();
 let surface=scoped_subject_label(s,entity);if surface.trim().is_empty(){return vec![];}vec![Subject{surface,person:"3".into(),number,gender,weight:1,witness:json!({"actualRetainedSubjectRoleMorphology":support,"sourceNumberIndependentlyEstablished":actual_number,"singularSurfaceProposalNotWorldCardinality":!actual_number})}]
}
fn feature<'a>(v:&'a Value,key:&str)->Option<&'a str>{v["features"][key].as_str()}
fn word_matches(v:&Value,key:&str,requested:&str)->bool{feature(v,key).is_some_and(|x|x.split(',').any(|p|p==requested))}
fn append_word(text:&mut String,word:&str){if word.is_empty(){return;}if !text.is_empty()&&!text.ends_with(['\'','’']){text.push(' ');}text.push_str(word);}
fn candidate_text(order:&[Value],subject:&str,copula:&str,complement:&str,determiner:&str)->Option<String>{
 let mut text=String::new();for role in order{let r=role.as_str()?;let word=match r{"subject"=>subject,"copula"=>copula,"complement"=>complement,"determiner"=>determiner,_=>r.strip_prefix("negative:")?};append_word(&mut text,word);}if text.is_empty(){return None;}let mut chars=text.chars();let first=chars.next()?;let mut result=first.to_uppercase().collect::<String>();result.push_str(chars.as_str());result.push('.');Some(result)
}
pub(super) fn replay_graph(s:&Interaction,pack:&Pack,text:&str,graph:&Value,expected:&Atom,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let rows=interlingual_class::derive_text(s,text,&pack.model.language,pack,graph,&mut bank,c)?;
 if rows.is_empty()||rows.iter().any(|r|r["meaning"]["atoms"]!=json!([expected])){return Ok(None);}
 Ok(Some(json!({"actualIndependentCopularSourceReadings":rows,"actualReplayedSurfaceAtom":expected,"actualCompleteCopularRoleCoverage":true,"actualOriginalSemanticScopePreserved":true})))
}
const CURSOR_SCHEMA:&str="asterion.control.native-morphological-surface-search/1";
const FIELD:&str="nativeSourceMorphologicalRealization";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Proposal{text:String,source_observation_priority:u64,witness:Value}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Search{schema:String,identity:String,atom:Atom,spoken:Atom,grammar_qualification:Value,morphology_qualification:Value,candidates:Vec<Proposal>,next:usize,attempts:u64}
pub(super) enum SearchResult{Unsupported,Pending(u64),Blocked(String,u64),Exhausted(u64),Realized(Value,u64)}
fn identity(s:&Interaction,atom:&Atom)->Result<String,String>{digest("control.source-morphological-surface-identity",&json!([s.source,s.language,s.knowledge.revision,s.time,super::super::meaning_context::project_identity(s),atom]))}
fn saved(search:&Search)->Result<Value,String>{let body=json!(search);Ok(json!({"body":body,"digest":digest("control.source-morphological-surface-search",&body)?}))}
fn prepare(s:&Interaction,atom:&Atom,grant:&Value)->Result<Option<Search>,String>{

 let Some((kind,lemma))=lexical_class(atom,&s.language)else{return Ok(None);};let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get(&s.language,memory)?else{return Ok(None);};
 let Some(grammar)=morph::grammar(pack,memory/4)?else{return Ok(None);};let Some(forms)=morph::lemma_forms(pack,&kind,&lemma,memory/4)?else{return Ok(None);};
 let inventory=&grammar["actualOriginalCopularConstructionInventory"];let subjects=subject_forms(s,atom,&grammar);let Some(complement_forms)=forms["actualOriginalSourceLemmaForms"].as_array()else{return Ok(None);};let mut proposals=BTreeMap::<String,(u64,Value)>::new();
 for subject in subjects{
  let mut neutral_property_surfaces=BTreeMap::<String,BTreeSet<String>>::new();if kind=="property"&&subject.gender.is_none(){for f in complement_forms.iter().filter(|f|word_matches(f,"Number",&subject.number)){if let(Some(form),Some(gender))=(f["surface"].as_str(),feature(f,"Gender")){neutral_property_surfaces.entry(form.into()).or_default().extend(gender.split(',').map(str::to_owned));}}}
  for form in complement_forms.iter().filter(|f|word_matches(f,"Number",&subject.number)){
   let Some(complement)=form["surface"].as_str()else{continue;};
   if kind=="property"{if let Some(gender)=&subject.gender{if !word_matches(form,"Gender",gender){continue;}}else if !neutral_property_surfaces.get(complement).is_some_and(|g|g.contains("Masc")&&g.contains("Fem")){continue;}}
   let determiners=if kind=="class"{inventory["indefiniteDeterminers"].as_array().into_iter().flatten().filter(|d|word_matches(d,"Number",&subject.number)&&feature(form,"Gender").is_some_and(|g|g.split(',').any(|gender|word_matches(d,"Gender",gender)))).cloned().collect::<Vec<_>>()}else{vec![Value::Null]};
   for cop in inventory["copulaForms"].as_array().into_iter().flatten().filter(|v|v["person"]==subject.person&&v["number"]==subject.number){let Some(copula)=cop["surface"].as_str()else{continue;};
    for frame in inventory["copularRoleFrames"].as_array().into_iter().flatten().filter(|v|v["kind"]==kind&&v["copulaLemma"]==cop["lemma"]){
     let Some(order)=frame["roleOrder"].as_array()else{continue;};let negative=order.iter().any(|r|r.as_str().is_some_and(|v|v.starts_with("negative:")));if negative!=atom.negative{continue;}
     for det in &determiners{let d=det["surface"].as_str().unwrap_or("");let Some(text)=candidate_text(order,&subject.surface,copula,complement,d)else{continue;};
      let score=subject.weight.max(1).saturating_mul(form["observations"].as_u64().unwrap_or(0).max(1)).saturating_mul(cop["observations"].as_u64().unwrap_or(0).max(1)).saturating_mul(frame["observations"].as_u64().unwrap_or(0).max(1)).saturating_mul(det["observations"].as_u64().unwrap_or(1).max(1));
      let witness=json!({"actualOriginalSubjectProfile":subject.witness,"actualOriginalCopulaProfile":cop,"actualOriginalComplementProfile":form,"actualOriginalDeterminerProfile":det,"actualOriginalAbstractRoleOrder":frame,"actualCrossSourceRoleComposition":true});
      proposals.entry(text).and_modify(|v|{if score>v.0{*v=(score,witness.clone());}}).or_insert((score,witness));
     }
    }
   }
  }
 }
 if proposals.is_empty(){return Ok(None);}let extent=crate::cognition::workspace::serialized_extent(&proposals)?.saturating_mul(4);if extent>memory/4{return Err(format!("E_RESOURCE: native copular realization alternatives require {extent} bytes"));}
 let mut ranked=proposals.into_iter().map(|(text,(source_observation_priority,witness))|Proposal{text,source_observation_priority,witness}).collect::<Vec<_>>();ranked.sort_by(|a,b|b.source_observation_priority.cmp(&a.source_observation_priority).then(a.text.cmp(&b.text)));
 let mut spoken=atom.clone();spoken.arguments[0]=match atom.arguments[0].as_str(){Some("i")=>json!("you"),Some("you")=>json!("i"),_=>atom.arguments[0].clone()};
 Ok(Some(Search{schema:CURSOR_SCHEMA.into(),identity:identity(s,atom)?,atom:atom.clone(),spoken,grammar_qualification:grammar["qualification"].clone(),morphology_qualification:forms["qualification"].clone(),candidates:ranked,next:0,attempts:0}))
}
fn replay_candidate(s:&Interaction,pack:&Pack,search:&Search,proposal:&Proposal,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let text=&proposal.text;let spoken=&search.spoken;let graph=control_language_structure::analyze(&pack.model,text,memory/2,c)?;let Some(replay)=replay_graph(s,pack,text,&graph,spoken,memory/2,c)?else{return Ok(None);};
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,memory/4,c)?;
 let mut compatible=vec![];for row in lattice["hypotheses"].as_array().into_iter().flatten(){let g=&row["graph"];let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/4);let mut other=interlingual_class::derive_text(s,text,&pack.model.language,pack,g,&mut bank,c)?;other.extend(foreign_roles::derive_force(s,text,&pack.model.language,pack,g,0,false));if other.iter().any(|r|r["meaning"]["atoms"]!=json!([spoken])){return Ok(None);}if !other.is_empty(){compatible.push(json!({"graph":g,"actualCompleteSourceReadings":other}));}}
 Ok(Some(json!({"text":text,"meaning":{"act":"assert","atoms":[search.atom]},"actualOriginalCanonicalReplyAtom":search.atom,"actualReplayedSurfaceAtom":spoken,"actualNativeOutputPerspectiveReplay":true,"exactSemanticReplay":true,"actualSourceMorphosyntaxConstructionWitness":proposal.witness,"actualSourceMorphosyntaxQualification":search.grammar_qualification,"actualOriginalLexicalMorphologyQualification":search.morphology_qualification,"actualIndependentNativeStructuralReplay":graph,"actualNativeClassSemanticReplay":replay,"actualCompetingCompatibleNativeReplays":compatible,"actualGenerationCandidatesExamined":search.attempts.saturating_add(1),"worldFactsAsserted":false,"generalLanguageQualified":false})))
}
/// A complete finite source-derived candidate space. Work grants advance
/// the exact cursor rather than repeating failed grammatical candidates.
pub(super) fn search(s:&Interaction,atom:&Atom,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<SearchResult,String>{
 let mut search=if cursor.is_null(){let Some(p)=prepare(s,atom,grant)?else{return Ok(SearchResult::Unsupported);};p}else{let body=&cursor["body"];if cursor["digest"]!=digest("control.source-morphological-surface-search",body)?{return Err("E_INTEGRITY: native morphological search checkpoint".into());}decode::<Search>(body,"native morphological search checkpoint")?};
 if search.schema!=CURSOR_SCHEMA||search.identity!=identity(s,atom)?||search.atom!=*atom||search.next>search.candidates.len(){return Err("E_INTEGRITY: native morphological source/semantic identity changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get(&s.language,memory)?else{return Err("E_LANGUAGE: original morphology pack withdrawn".into());};let Some(grammar)=morph::grammar(pack,memory/4)?else{return Err("E_LANGUAGE: original morphology source withdrawn".into());};if grammar["qualification"]!=search.grammar_qualification{return Err("E_INTEGRITY: source morphological grammar revision changed".into());}let Some((kind,lemma))=lexical_class(atom,&s.language)else{return Err("E_INTEGRITY: source morphological class identity changed".into());};let Some(forms)=morph::lemma_forms(pack,&kind,&lemma,memory/4)?else{return Err("E_INTEGRITY: source morphological lexical profile withdrawn".into());};if forms["qualification"]!=search.morphology_qualification{return Err("E_INTEGRITY: source lexical morphology revision changed".into());}
 let extent=crate::cognition::workspace::serialized_extent(&search)?.saturating_mul(4);if extent>memory/4{*cursor=saved(&search)?;return Err(format!("E_RESOURCE: native morphological continuation requires {extent} bytes"));}
 let work=grant["work"].as_u64().unwrap_or(0);let mut used=0u64;while search.next<search.candidates.len()&&used.saturating_add(64)<=work{
  if c.load(Ordering::Acquire){*cursor=saved(&search)?;return Ok(SearchResult::Blocked("E_CANCELLED: native morphological surface replay".into(),used));}
  let output=match replay_candidate(s,pack,&search,&search.candidates[search.next],memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{*cursor=saved(&search)?;return Ok(SearchResult::Blocked(e,used));},Err(e)=>return Err(e)};search.next+=1;search.attempts=search.attempts.saturating_add(1);used=used.saturating_add(64);
  if let Some(v)=output{*cursor=Value::Null;return Ok(SearchResult::Realized(v,used));}
 }
 if search.next>=search.candidates.len(){*cursor=Value::Null;Ok(SearchResult::Exhausted(used))}else{*cursor=saved(&search)?;Ok(SearchResult::Pending(used))}
}
pub(super) fn realize(s:&Interaction,atom:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{let mut cursor=Value::Null;match search(s,atom,&mut cursor,grant,c)?{SearchResult::Realized(v,_)=>Ok(Some(v)),_=>Ok(None)}}
/// The current explicit correction may have revised an older canonical
/// class label after independently establishing exact shared source concept
/// identity (or the owner selected the local correspondence). Surface the
/// actual foreign source proposition, never generalize the local mapping.
pub(super) fn qualified_local_projection(s:&Interaction,canonical:&Atom)->Option<(Atom,Value)>{
 if canonical.predicate!="be"{return None;}let mut proposals=BTreeMap::<String,(Atom,Vec<Value>)>::new();let revision=control_language_structure::interlingual_bank::status().ok()?["revision"].clone();
 let mut collect=|mapping:&Value,replacement:&Value,owner_confirmed:bool|{
  if replacement!=&json!(canonical)||mapping["actualOriginalConceptIdentityEvidence"]["interlingualSourcePackRevision"]!=revision||!(mapping["actualCompleteExactSourceConceptIdentity"]==true||owner_confirmed){return;}
  let Ok(target)=decode::<Atom>(&mapping["actualOriginalForeignAtom"],"actual corrected source class")else{return;};if lexical_class(&target,&s.language).is_none()||target.negative!=canonical.negative||target.arguments.first()!=canonical.arguments.first(){return;}
  let row=proposals.entry(target.key()).or_insert_with(||(target.clone(),vec![]));row.1.push(mapping.clone());
 };
 let correction=&s.meaning["crossContextCorrection"];let target=&correction["target"];for row in target["batchTargets"].as_array().into_iter().flatten().chain(std::iter::once(target)){if row["actualSourceClassConceptMapping"]==true{collect(&row["sourceLexicalMapping"],&row["replacementAtom"],correction["ownerConfirmedReading"]==true);}}
 for row in s.meaning["historicalOwnerCorrection"]["historicalCorrectionTargets"].as_array().into_iter().flatten(){for witness in row["historicalCandidateWitnesses"].as_array().into_iter().flatten(){collect(&witness["actualSourceClassConceptMapping"],&row["replacementAtom"],false);}}
 drop(collect);if proposals.len()!=1{return None;}let (target,witnesses)=proposals.into_values().next()?;let receipt=json!({"actualOriginalCanonicalClass":canonical,"actualOwnerCorrectionSourceClass":target,"actualExactSourceConceptWitnesses":witnesses,"onlyCurrentOwnerCorrectionScope":true,"noGeneralConceptIdentityPromoted":true});Some((target,receipt))
}
/// Direct class assertions/queries use the same verified semantic surface
/// as multi-clause proof discourse. No world proposition is established by
/// the generator; an owner assertion remains attributed to the owner.
fn finish_direct(s:&mut Interaction,original:&Atom,proof:&Value,surface:Value)->Result<(),String>{
 let clause=surface["text"].as_str().ok_or("E_STATE: source morphology realized text")?;
 let text=if s.meaning["act"]=="assert"{match s.language.as_str(){"fr"=>format!("C’est noté : {clause}"),"de"=>format!("Festgehalten: {clause}"),_=>clause.to_owned()}}else{clause.to_owned()};
 s.answers["actualNativeClassCommunication"]=json!({"exactOriginalClassQuery":original,"actualNativeClassProof":proof,"actualNativeClassSurface":surface,"sourceAttributionPreserved":true,"worldTruthIndependentOfSourceNotClaimed":true});s.responses.push(json!({"text":text,"basis":"exact-source-native-copular-semantic-realization"}));s.phase="done".into();s.blocker=Value::Null;clear(s);Ok(())
}
fn direct_store(s:&mut Interaction,original:&Atom,actual:&Atom,proof:&Value,cursor:&Value)->Result<(),String>{let body=json!({"source":s.source,"meaningDigest":digest("control.native-class-source-meaning",&s.meaning)?,"original":original,"actual":actual,"proof":proof,"actualNativeSearchCursor":cursor});s.discourse[FIELD]=json!({"body":body,"digest":digest("control.native-class-direct-realization",&body)?});s.phase="native-source-morphological-realize".into();s.blocker=json!({"kind":"primitive-grant","minimumWork":64,"actualNativeMorphologicalSearchRetained":true});Ok(())}
pub(super) fn clear(s:&mut Interaction){s.discourse.as_object_mut().map(|o|o.remove(FIELD));}
pub(super) fn communicate(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.meaning["composition"]!="asterion.control.native-interlingual-class-frame/1"||s.answers["closureComplete"]!=true||!matches!(s.meaning["act"].as_str(),Some("assert"|"query"))||s.meaning["explain"]==true{return Ok(false);}
 let atoms=atoms(&s.meaning)?;let [original]=atoms.as_slice()else{return Ok(false);};let proof=s.knowledge.query(original,s.time)?;if proof["closureComplete"]!=true{return Ok(false);}
 let actual=match proof["status"].as_str(){Some("supported")=>original.clone(),Some("refuted") if s.meaning["act"]=="query"=>original.opposite(),_=>return Ok(false)};
 let mut cursor=Value::Null;match search(s,&actual,&mut cursor,grant,c){Ok(SearchResult::Realized(surface,work))=>{s.total_work=s.total_work.saturating_add(work);finish_direct(s,original,&proof,surface)?;Ok(true)},Ok(SearchResult::Pending(work))=>{s.total_work=s.total_work.saturating_add(work);direct_store(s,original,&actual,&proof,&cursor)?;Ok(true)},Ok(SearchResult::Blocked(detail,work))=>{s.total_work=s.total_work.saturating_add(work);direct_store(s,original,&actual,&proof,&cursor)?;s.blocker["detail"]=json!(detail);Ok(true)},Ok(SearchResult::Exhausted(work))=>{s.total_work=s.total_work.saturating_add(work);s.answers["actualNativeClassSurfaceSearchExhausted"]=json!(true);Ok(false)},Ok(SearchResult::Unsupported)=>Ok(false),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{if cursor.is_null(){return Ok(false);}direct_store(s,original,&actual,&proof,&cursor)?;s.blocker["detail"]=json!(e);Ok(true)},Err(e)=>Err(e)}
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let row=s.discourse[FIELD].clone();let body=&row["body"];if row["digest"]!=digest("control.native-class-direct-realization",body)?||body["source"]!=s.source||body["meaningDigest"]!=digest("control.native-class-source-meaning",&s.meaning)?{return Err("E_INTEGRITY: native morphology original meaning checkpoint changed".into());}
 let original=decode::<Atom>(&body["original"],"native original class proposition")?;let actual=decode::<Atom>(&body["actual"],"native actual supported class proposition")?;let proof=s.knowledge.query(&original,s.time)?;if proof!=body["proof"]||proof["closureComplete"]!=true{return Err("E_INTEGRITY: native morphology exact proof changed".into());}
 let mut cursor=body["actualNativeSearchCursor"].clone();match search(s,&actual,&mut cursor,grant,c){
  Ok(SearchResult::Realized(surface,work))=>{s.total_work=s.total_work.saturating_add(work);finish_direct(s,&original,&proof,surface)},
  Ok(SearchResult::Pending(work))=>{s.total_work=s.total_work.saturating_add(work);direct_store(s,&original,&actual,&proof,&cursor)},
  Ok(SearchResult::Blocked(detail,work))=>{s.total_work=s.total_work.saturating_add(work);direct_store(s,&original,&actual,&proof,&cursor)?;s.blocker["detail"]=json!(detail);Ok(())},
  Ok(SearchResult::Exhausted(work))=>{s.total_work=s.total_work.saturating_add(work);s.answers["actualNativeClassSurfaceSearchExhausted"]=json!(true);s.answers["actualNativeClassSourceProofPreserved"]=proof;s.responses.push(json!({"text":interlingual_class::reply(s).unwrap_or_else(||"The proposition was checked, but its source-language reformulation could not be verified.".into()),"basis":"verified-class-proof-language-realization-unresolved"}));s.phase="done".into();s.blocker=Value::Null;clear(s);Ok(())},
  Ok(SearchResult::Unsupported)=>Err("E_INTEGRITY: native morphology continuation lost original grammar".into()),
  Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{direct_store(s,&original,&actual,&proof,&cursor)?;s.blocker["detail"]=json!(e);Ok(())},Err(e)=>Err(e)
 }
}
