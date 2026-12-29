//! Role-based pragmatic reference without equating a speaker and an
//! institution. Only live native source participants, compatible morphology
//! and explicitly possessed subject scope license the proposed reference.
use super::*;
const FIELD:&str="sourceRoleDiscourse";
fn source_row(s:&Interaction,p:&Value,source:&str,atoms:&[Atom])->Option<Value>{
 let entity=p["entity"].as_str()?;if entity.is_empty(){return None;}
 let role=p["role"].as_str()?;let slot:Option<usize>=match role{"subject"=>Some(0),"object"=>Some(1),"indirect-object"|"location"=>None,r if r.starts_with("oblique:")||r.starts_with("location:")=>None,_=>return None};
 let witnesses=s.knowledge.bases.iter().filter(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()&&f.sources.iter().any(|v|v==source)&&atoms.contains(&f.atom)&&if f.atom.predicate=="source_scoped_predication"{f.atom.arguments.get(1).and_then(|frame|frame["roles"].as_array()).is_some_and(|rows|rows.iter().any(|r|r["role"]==role&&r["operand"]["term"]==entity&&matches!(r["operand"]["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"exact-entity"))&&r["operand"]==p["actualSourceScopedOperand"]["actualCanonicalOperand"]))}else if f.atom.predicate=="event_argument"{f.atom.arguments.get(1).and_then(Value::as_str)==Some(role)&&f.atom.arguments.get(2).and_then(Value::as_str)==Some(entity)}else if f.atom.predicate.starts_with("event_"){false}else{slot.and_then(|i|f.atom.arguments.get(i)).and_then(Value::as_str)==Some(entity)}).map(|f|json!({"factId":f.id,"atom":f.atom,"sources":f.sources})).collect::<Vec<_>>();
 if witnesses.is_empty(){return None;}
 let mut participant=p.clone();if p["literalSourceRoleFromIndependentGrammarRoute"]!=true&&p["actualOriginalRoleSpanAbsolute"]!=true{if let Some((a,b))=p["originalSourceSpan"][0].as_u64().zip(p["originalSourceSpan"][1].as_u64()){if s.text.get(a as usize..b as usize).is_some(){participant["originalSourceSpan"]=json!([s.source_text_origin_offset.saturating_add(a),s.source_text_origin_offset.saturating_add(b)]);participant["actualOriginalRoleSpanAbsolute"]=json!(true);}}}Some(json!({"ownerSource":source,"originalSourceLanguage":s.language,"participant":participant,"actualSourceRoleWitnesses":witnesses}))
}
fn valid(s:&Interaction,r:&Value)->bool{
 let Some(src)=r["ownerSource"].as_str().filter(|v|registered_utterance(v))else{return false;};
 r["actualSourceRoleWitnesses"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|w|s.knowledge.bases.iter().any(|f|w["factId"]==f.id&&w["atom"]==json!(f.atom)&&f.sources.iter().any(|v|v==src)&&!f.epistemic.conditional()&&f.valid.contains(s.time))))
}
pub(super) fn live_roles(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)).cloned().collect()}
fn english_profile(word:&str,slot:usize,span:Value,morphology:Value)->Option<referent_context::Profile>{if slot>1||slot==0&&matches!(word,"them"|"him"|"her")||slot==1&&matches!(word,"they"|"he"|"she"){return None;}let numbers=match word{"it"|"he"|"him"|"she"|"her"|"this"|"that"=>BTreeSet::from(["Sing".into()]),"these"|"those"=>BTreeSet::from(["Plur".into()]),"they"|"them"=>BTreeSet::from(["Sing".into(),"Plur".into()]),_=>return None};let gender=match word{"he"|"him"=>Some("Masc".into()),"she"|"her"=>Some("Fem".into()),_=>None};Some(referent_context::Profile{language:"en".into(),form:word.into(),numbers,gender,slot,span,source_morphology:morphology})}
pub(super) fn resolve_original_occurrence(s:&Interaction,n:&Value,slot:usize)->Option<Result<Value,Value>>{resolve_original_occurrence_scoped(s,n,slot,&Value::Null)}
pub(super) fn resolve_original_occurrence_scoped(s:&Interaction,n:&Value,slot:usize,anchors:&Value)->Option<Result<Value,Value>>{resolve_original_occurrence_scoped_cancelable(s,n,slot,anchors,None)}
pub(super) fn resolve_original_occurrence_scoped_cancelable(s:&Interaction,n:&Value,slot:usize,anchors:&Value,cancel:Option<&AtomicBool>)->Option<Result<Value,Value>>{if n["partOfSpeech"]!="PRON"{return None;}let word=n["surface"].as_str()?.to_lowercase();let span=n["byteSpan"].clone();let(a,b)=span[0].as_u64().zip(span[1].as_u64())?;if s.text.get(a as usize..b as usize)!=n["surface"].as_str(){return None;}let p=english_profile(&word,slot,span,json!({"actualOriginalPronounToken":n,"sourceGrammaticalRole":n["relation"],"actualCurrentExplicitRoleOccurrences":anchors}))?;Some(referent_context::resolve_with_cancel(s,&p,cancel))}
fn unique_pronoun_span(s:&Interaction,word:&str)->Option<Value>{let lower=s.text.to_lowercase();if lower.len()!=s.text.len(){return None;}let spans=lower.match_indices(word).filter_map(|(a,_)|{let b=a+word.len();if s.text.get(..a)?.chars().next_back().is_some_and(char::is_alphanumeric)||s.text.get(b..)?.chars().next().is_some_and(char::is_alphanumeric){return None;}Some((a,b))}).collect::<Vec<_>>();let [(a,b)]=spans.as_slice()else{return None;};Some(json!([a,b]))}
fn literal_original_role_span(s:&Interaction,entity:&str)->Option<Value>{if entity.is_empty(){return None;}let original=&s.text;let lower=original.to_lowercase();let needle=entity.to_lowercase();if lower.len()!=original.len(){return None;}let spans=lower.match_indices(&needle).filter_map(|(a,_)|{let b=a+needle.len();let source=original.get(a..b)?;if source.to_lowercase()!=needle||original.get(..a)?.chars().next_back().is_some_and(char::is_alphanumeric)||original.get(b..)?.chars().next().is_some_and(char::is_alphanumeric){return None;}Some((a,b))}).collect::<Vec<_>>();let [(a,b)]=spans.as_slice()else{return None;};Some(json!([s.source_text_origin_offset+*a as u64,s.source_text_origin_offset+*b as u64]))}
/// A different native grammar route may admit an exact binary proposition
/// without emitting open-parser participant annotations. Preserve the actual
/// established source role and exact original literal span without inventing
/// a POS tag, head, gender or type classification.
fn admitted_literal_roles(s:&Interaction,atoms:&[Atom])->Vec<Value>{let mut out=vec![];for atom in atoms.iter().filter(|a|a.arguments.len()==2&&!a.predicate.starts_with("event_")&&a.validate(true).is_ok()){for(slot,role)in ["subject","object"].into_iter().enumerate(){if atom.predicate=="be"&&slot==1{continue;}let Some(entity)=atom.arguments[slot].as_str()else{continue;};let Some(span)=literal_original_role_span(s,entity)else{continue;};let participant=json!({"role":role,"entity":entity,"originalSourceSpan":span,"sourceHeadTag":Value::Null,"sourceHeadSurface":Value::Null,"sourcePossessiveMarkers":[],"actualAdmittedSemanticArgumentPosition":slot,"literalSourceRoleFromIndependentGrammarRoute":true,"grammaticalRoleNotWorldFact":true});if let Some(row)=source_row(s,&participant,&s.source,std::slice::from_ref(atom)){out.push(row);}}}out}
pub(super) fn retain(s:&Interaction,discourse:&mut Value){
 let mut prior=s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)).cloned().collect::<Vec<_>>();
 if s.meaning["act"]=="assert"&&s.phase=="done"&&registered_utterance(&s.source){
  let atoms=atoms(&s.meaning).unwrap_or_default();let mut new=s.meaning["sourceRoleParticipants"].as_array().into_iter().flatten().filter_map(|p|source_row(s,p,&s.source,&atoms)).collect::<Vec<_>>();for row in admitted_literal_roles(s,&atoms){if !new.iter().any(|r|r["participant"]["role"]==row["participant"]["role"]&&r["participant"]["entity"]==row["participant"]["entity"]&&r["actualSourceRoleWitnesses"]==row["actualSourceRoleWitnesses"]){new.push(row);}}
  // Multiple sentences share an utterance source; retain distinct facts
  // rather than erasing the first clause when the next clause is admitted.
  new.retain(|r|!prior.contains(r));new.append(&mut prior);prior=new;
 }
 if !prior.is_empty(){discourse[FIELD]=json!(prior);}else{discourse.as_object_mut().map(|m|m.remove(FIELD));}
}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)&&r["ownerSource"].as_str().is_some_and(|v|!removed.contains(v))).cloned().collect::<Vec<_>>())}
fn number(p:&Value)->Option<&str>{let tag=p["sourceHeadTag"].as_str()?;if tag.contains("Number=Sing"){Some("singular")}else if tag.contains("Number=Plur"){Some("plural")}else{None}}
/// Resolve an anaphoric expression over independently retained source roles.
/// Number and source grammatical gender can eliminate alternatives; role
/// shifts are possible without equating unrelated individuals. Ambiguity
/// is explicit rather than silently selecting the most recent noun.
pub(super) fn pronoun_resolution(s:&Interaction,word:&str,slot:usize,ask:bool)->Option<Result<Value,Value>>{
 if slot>1{return None;}
 let collective=slot==0&&ask&&word=="we";if !collective{if let Some(span)=unique_pronoun_span(s,word){if let Some(p)=english_profile(word,slot,span,json!({"sourcePronounForm":word,"originalOccurrenceVerified":true})){return Some(referent_context::resolve(s,&p));}}else if english_profile(word,slot,Value::Null,Value::Null).is_some(){return Some(Err(json!({"kind":"reference-resolution","slot":slot,"surface":word,"originalOccurrenceUnresolved":true,"options":[]})));}}

 if !collective&&!matches!(word,"it"|"they"|"them"|"this"|"that"|"these"|"those"|"he"|"him"|"she"|"her"){return None;}
 let role=if slot==0{"subject"}else{"object"};
 if slot==0&&matches!(word,"them"|"him"|"her")||slot==1&&matches!(word,"they"|"he"|"she"){return None;}
 let latest=s.discourse["source"].as_str();
 let live=s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)).collect::<Vec<_>>();
 let mut candidates=BTreeMap::<String,Value>::new();
 for r in &live{
  let p=&r["participant"];let name=p["entity"].as_str()?;if matches!(name,"i"|"me"|"you"|"we"|"us"|"they"|"it"|"he"|"she"|"him"|"her"|"them"){continue;}
  let same_role=p["role"].as_str()==Some(role);let same_source=latest.is_some_and(|v|r["ownerSource"]==v);
  if collective&&(!same_role||!p["sourcePossessiveMarkers"].as_array().into_iter().flatten().any(|m|m["tag"].as_str().is_some_and(|t|t.contains("Person=1")&&t.contains("Number=Plur"))||m["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("our")))){continue;}
  let current_focus=if !collective&&same_role&&s.discourse["independentFocus"]==true{s.discourse["focus"].as_array().into_iter().flatten().filter_map(|v|decode::<Atom>(v,"current grounded pronoun focus").ok()).filter(|a|a.arguments.get(slot).and_then(Value::as_str)==Some(name)&&a.validate(true).is_ok()&&s.knowledge.query(a,s.time).ok().is_some_and(|q|q["status"]=="supported")).collect::<Vec<_>>()}else{vec![]};
  // A query utterance does not own its answer's source assertion. Permit
  // the exact revalidated role witness from that older assertion only when
  // it is the live grounded answer focus, not merely an old mention.
  if !collective&&!same_source&&current_focus.is_empty(){continue;}
  // Reuse independently admitted grammatical features from any currently
  // live receipt referring to precisely this same canonical participant.
  let feature_rows=live.iter().filter(|q|q["participant"]["entity"]==p["entity"]).copied().collect::<Vec<_>>();let features=feature_rows.iter().map(|q|&q["participant"]).collect::<Vec<_>>();
  let numbers=features.iter().filter_map(|q|number(q)).collect::<BTreeSet<_>>();
  if numbers.len()>1{continue;}
  let n=numbers.first().copied();
  let expected=match word{"it"|"he"|"him"|"she"|"her"|"this"|"that"=>Some("singular"),"they"|"them"|"these"|"those"=>Some("plural"),_=>None};
  if expected.is_some()&&n.is_some()&&expected!=n{continue;}
  let explicit_gender=match word{"he"|"him"=>Some(("Masc",["he","him"])),"she"|"her"=>Some(("Fem",["she","her"])),_=>None};
  if let Some((gender,forms))=explicit_gender{
   // Do not infer gender from names or a guessed class.
   if !features.iter().any(|q|q["sourceHeadTag"].as_str().is_some_and(|t|t.contains(&format!("Gender={gender}")))||q["sourceHeadSurface"].as_str().is_some_and(|v|forms.iter().any(|x|v.eq_ignore_ascii_case(x)))){continue;}
  }
  let exact_number=expected.is_some()&&expected==n;
  // Same-role continuity licenses an underspecified grammatical feature.
  // A role-shifting reading requires a positive source agreement witness.
  if !collective&&!same_role&&!exact_number{continue;}
  // Multiple compatible entities in the current grounded focus remain ambiguous.
  let quality=if collective{3}else if !current_focus.is_empty(){4}else if exact_number{2}else{1};
  let row=json!({"entity":name,"sourceRoleReference":r,"independentlyGroundedCurrentRoleFocus":current_focus,"referenceExpression":word,"ownerCollectiveScopeProjection":collective,"speakerEntityNotEquatedWithParticipant":collective,"pragmaticReadingNotFactualIdentity":true,"sameEarlierRole":same_role,"sourceNumberAgreement":n,"sourceFeatureWitnesses":feature_rows,"grammaticalQuality":quality});
  if candidates.get(name).is_none_or(|old|old["grammaticalQuality"].as_u64().unwrap_or(0)<quality){candidates.insert(name.into(),row);}
 }
 if candidates.is_empty(){return None;}
 let best=candidates.values().filter_map(|r|r["grammaticalQuality"].as_u64()).max().unwrap_or(0);
 let best_role_shift=best==2&&candidates.values().filter(|r|r["grammaticalQuality"].as_u64()==Some(best)).all(|r|r["sameEarlierRole"]==false);
 let qualified=candidates.into_iter().filter(|(_,r)|r["grammaticalQuality"].as_u64()==Some(best)||best_role_shift&&r["sameEarlierRole"]==true).collect::<BTreeMap<_,_>>();
 if qualified.len()==1{return Some(Ok(qualified.into_values().next().unwrap()));}
 Some(Err(json!({"kind":"reference-resolution","mention":format!("source-role-pronoun:{slot}"),"slot":slot,"surface":word,"options":qualified.keys().collect::<Vec<_>>(),"sourceWitnesses":qualified,"grammaticalAgreementNotIdentity":true})))
}
pub(super) fn resolve(s:&Interaction,word:&str,slot:usize,ask:bool)->Option<Value>{pronoun_resolution(s,word,slot,ask)?.ok()}
/// A definite description may omit older source-attested modifiers while
/// retaining the actual nominal head. The selected identity is a contextual
/// reading, never a new assertion that all things in that category coincide.
pub(super) fn nominal_resolution(s:&Interaction,phrase:&str,slot:usize,ask:bool)->Option<Result<Value,Value>>{
 let words=phrase.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();let (lead,rest)=words.split_first()?;
 if !matches!(lead.as_str(),"the"|"this"|"that"|"these"|"those")||rest.is_empty(){return None;}
 let role=if slot==0{"subject"}else{"object"};let head=rest.last()?;let latest=s.discourse["source"].as_str();let mut candidates=BTreeMap::new();
 for r in s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)&&r["participant"]["role"]==role){
  let p=&r["participant"];let Some(name)=p["entity"].as_str()else{continue;};let Some(actual_head)=p["sourceHeadSurface"].as_str()else{continue;};
  if !actual_head.eq_ignore_ascii_case(head){continue;}let names=name.split_whitespace().map(str::to_lowercase).collect::<BTreeSet<_>>();
  if !rest.iter().all(|w|names.contains(w)){continue;}
  let exact=rest.join(" ")==name||words.join(" ")==name;let recent=latest.is_some_and(|v|r["ownerSource"]==v);
  if !ask&&!exact&&!recent{continue;}
  candidates.entry(name.to_owned()).or_insert_with(||json!({"entity":name,"sourceRoleReference":r,"referenceExpression":phrase,"originalNominalHead":actual_head,"exactSourceModifierSubset":true,"recentSourceRole":recent,"pragmaticReadingNotFactualIdentity":true}));
 }
 let alias=unique_pronoun_span(s,&phrase.to_lowercase()).and_then(|span|super::semantic_context::scoped_nominal_alias_resolution(s,phrase,"en",slot,&span));let mut used_alias=false;
 if let Some(alias)=alias{let rows=match alias{Ok(row)=>row["entity"].as_str().map(|name|BTreeMap::from([(name.to_owned(),row.clone())])).unwrap_or_default(),Err(row)=>row["sourceWitnesses"].as_object().into_iter().flat_map(|m|m.iter().map(|(k,v)|(k.clone(),v.clone()))).collect::<BTreeMap<_,_>>()};for(name,proof)in rows{used_alias=true;if let Some(current)=candidates.get_mut(&name){let mut roots=current["sourceRoots"].as_array().cloned().unwrap_or_default();for root in proof["sourceRoots"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}current["sourceRoots"]=json!(roots);current["actualIndependentUnchangedScopedRoleAlias"]=proof;}else{candidates.insert(name,proof);}}}
 if candidates.is_empty(){return None;}
 if candidates.len()==1{return Some(Ok(candidates.into_values().next().unwrap()));}
 let recent=candidates.values().filter(|r|r["recentSourceRole"]==true).cloned().collect::<Vec<_>>();if !used_alias{if let [r]=recent.as_slice(){return Some(Ok(r.clone()));}}
 Some(Err(json!({"kind":"reference-resolution","mention":format!("source-role-description:{slot}"),"slot":slot,"surface":phrase,"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates})))
}
pub(super) fn annotate(s:&Interaction,meaning:&mut Value){
 if !matches!(meaning["act"].as_str(),Some("assert"|"query"|"count-query"|"alternative-query")){return;}let ask=meaning["act"]!="assert";let words=s.text.split(|c:char|!c.is_alphabetic()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 let mut references=meaning["sourcePragmaticRoleReferences"].as_array().cloned().unwrap_or_default();for word in words{for slot in 0..2{if let Some(r)=resolve(s,&word,slot,ask){if atoms(meaning).unwrap_or_default().iter().any(|a|a.arguments.get(slot)==Some(&r["entity"]))&&!references.contains(&r){references.push(r);}}}}
 let text=s.text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).collect::<Vec<_>>();
 for (i,w) in text.iter().enumerate(){if !matches!(w.as_str(),"the"|"this"|"that"|"these"|"those"){continue;}for end in i+2..=(i+5).min(text.len()){let phrase=text[i..end].join(" ");for slot in 0..2{if let Some(Ok(r))=nominal_resolution(s,&phrase,slot,ask){if atoms(meaning).unwrap_or_default().iter().any(|a|a.arguments.get(slot)==Some(&r["entity"]))&&!references.contains(&r){references.push(r);}}}}}
 if !references.is_empty(){meaning["sourcePragmaticRoleReferences"]=json!(references);}
}
pub(super) fn roots(meaning:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for r in meaning["sourcePragmaticRoleReferences"].as_array().into_iter().flatten(){if let Some(src)=r["utteranceSource"].as_str().filter(|v|registered_utterance(v)){out.insert(src.into());}out.extend(r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for w in r["mentionWitnesses"].as_array().into_iter().flatten(){out.extend(w["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}out.extend(std::iter::once(&r["sourceRoleReference"]).chain(r["sourceFeatureWitnesses"].as_array().into_iter().flatten()).filter_map(|w|w["ownerSource"].as_str().filter(|v|registered_utterance(v)).map(str::to_owned)));}out}
pub(super) fn source_pronoun_profile_candidate(word:&str)->bool{english_profile(word,0,Value::Null,Value::Null).is_some()||english_profile(word,1,Value::Null,Value::Null).is_some()}
