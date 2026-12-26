//! Multilingual explicit repair authority on actual native semantic atoms.
//! Source-trained foreign grammatical roles and independently learned role
//! mappings can change an earlier owner-attributed statement without
//! requiring it to be the immediate conversation topic. Lexical-only
//! correspondences are proposals, never silent fact replacements.
use super::*;
const FIELD:&str="pendingCrossContextCorrection";
const SCHEMA:&str="asterion.control.cross-context-source-correction/1";
fn marker_members(sense:&Value)->Vec<String>{sense["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|w|w.to_lowercase().replace('_'," ")).collect()}
fn marker(sense:&Value)->bool{marker_members(sense).iter().any(|w|matches!(w.as_str(),"correction"|"rectification"|"revision"|"actually"|"rather"|"no"|"in fact"))}
fn owner_target(f:&Fact,s:&Interaction)->bool{
 !f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.first().is_some_and(|id|registered_utterance(id)&&owner_statement_id(id,&f.atom).is_ok_and(|hash|hash==f.id))
}
/// Disambiguate by actual atom identity, not recent conversational salience.
/// A negative correction must match the original arguments exactly; a
/// positive object correction may replace an old object only if unique.
fn targets(s:&Interaction,atom:&Atom)->Vec<Value>{
 if atom.arguments.len()!=2{return vec![];}
 let mut rows=s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate==atom.predicate&&f.atom.arguments.len()==2&&f.atom.arguments[0]==atom.arguments[0]).collect::<Vec<_>>();
 if atom.negative||rows.iter().any(|f|f.atom.arguments==atom.arguments){
  rows.retain(|f|f.atom.arguments==atom.arguments&&f.atom.negative!=atom.negative);
 }else{rows.retain(|f|!f.atom.negative);}
 rows.into_iter().map(|f|json!({"priorFactId":f.id,"priorAtom":f.atom,"priorSources":f.sources,"replacementAtom":atom})).collect()
}
fn mapping_roots(v:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();for row in v.as_array().into_iter().flatten(){for key in ["fitSources","heldoutSources"]{out.extend(row[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|registered_utterance(id)).map(str::to_owned));}}
 out
}
fn label(v:&Value)->String{let render=|a:&Value|format!("{}{}({})",if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or("?"),a["arguments"].as_array().into_iter().flatten().map(|v|v.as_str().unwrap_or("?")).collect::<Vec<_>>().join(", "));format!("{} → {}",render(&v["priorAtom"]),render(&v["replacementAtom"]))}
fn still_valid(s:&Interaction,row:&Value)->bool{
 let Ok(atom)=decode::<Atom>(&row["replacementAtom"],"cross-context repair replacement")else{return false;};
 targets(s,&atom).iter().any(|r|r["priorFactId"]==row["priorFactId"]&&r["priorAtom"]==row["priorAtom"]&&r["priorSources"]==row["priorSources"])
}
fn choose(s:&mut Interaction,record:&Value,row:&Value,confirmed:bool)->Result<bool,String>{
 if !still_valid(s,row){reject(s,"correction-target-changed",json!({"earlierFactPreserved":true}));return Ok(true);}
 let original=record["originalSource"].as_str().ok_or("E_CORRECTION: missing source")?;
 if !registered_utterance(original){return Err("E_CORRECTION: not an attributed repair".into());}
 let mut roots=mapping_roots(&row["mappingPath"]);roots.insert(original.to_owned());
 let mut meaning=record["foreignMeaning"].clone();meaning["atoms"]=json!([row["replacementAtom"]]);meaning["supersedesFact"]=row["priorFactId"].clone();
 meaning["crossContextCorrection"]=json!({"schema":SCHEMA,"originalText":record["originalText"],"originalSource":original,"language":record["language"],"originalMeaning":record["foreignMeaning"],"originalMarkerEvidence":record["markerEvidence"],"originalClauseSpan":record["clauseSpan"],"target":row,"ownerConfirmedReading":confirmed,"targetRevalidated":true,"referenceSources":roots,"priorWorldFactReplacedOnly":true,"externalEffectsAuthorized":false});
 meaning["clarifiedBy"]=json!({"kind":"cross-context-owner-repair","source":original,"referenceSources":roots});
 s.discourse.as_object_mut().map(|d|d.remove(FIELD));s.language=record["language"].as_str().unwrap_or("en").to_owned();
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":original,"acceptedRepairSource":s.source}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
 experience(s,"language.cross-context-owner-correction",1,Some(true),Value::Null);Ok(true)
}
fn offer(s:&mut Interaction,mut record:Value,rows:Vec<Value>)->Result<bool,String>{
 if !s.discourse.is_object(){s.discourse=json!({});}
 let labels=rows.iter().map(label).collect::<Vec<_>>();
 record["choices"]=json!(rows);s.discourse[FIELD]=record;
 s.responses.push(json!({"text":format!("Which earlier statement are you correcting?\n{}",labels.iter().enumerate().map(|(i,l)|format!("{}. {l}",i+1)).collect::<Vec<_>>().join("\n")),"state":"clarification"}));
 reject(s,"cross-context-correction-selection",json!({"options":labels,"earlierFactsPreserved":true}));Ok(true)
}
fn read_marker(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let raw=s.text.trim();let Some(delimiter)=raw.find([',',':','、','：'])else{return Ok(None);};
 let prefix=raw[..delimiter].trim();let delimiter_len=raw[delimiter..].chars().next().map(char::len_utf8).unwrap_or(1);let clause=raw[delimiter+delimiter_len..].trim();
 if prefix.is_empty()||prefix.chars().count()>40||prefix.split_whitespace().count()>4||clause.is_empty()||clause.ends_with(['?','？']){return Ok(None);}
 let selection=automatic_language::candidates(s,grant)?;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<min{return Ok(None);}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut candidates=vec![];
 for language in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de"|"ja")){
  let senses=bank.english_senses(language,&prefix.to_lowercase(),None,cancel)?;
  let witnesses=senses.into_iter().filter(marker).collect::<Vec<_>>();if witnesses.is_empty(){continue;}
  let reading=if language=="ja"{japanese_roles::read(s,clause,grant,cancel)?}else{foreign_roles::read(s,clause,language,grant,cancel)?};
  let Some(row)=reading else{continue;};if row["meaning"]["act"]!="assert"||row["sourceEvidence"]["completeSourceCoverage"]!=true{continue;}
  let lemma=row["sourceEvidence"]["sourceLemma"].as_str().unwrap_or_default();
  let Some(language_evidence)=automatic_language::lexical_witness(&selection,language,lemma,"VERB",grant,cancel)?else{continue;};
  let start=s.text.find(raw).unwrap_or(0)+raw[delimiter+delimiter_len..].find(clause).unwrap_or(0)+delimiter+delimiter_len;
  candidates.push(json!({"schema":SCHEMA,"originalSource":s.source,"originalText":s.text,"language":language,"foreignMeaning":row["meaning"],"markerEvidence":{"originalMarkerText":prefix,"originalSourceLexicalSenses":witnesses,"delimitedRepairMarker":true,"languageEvidence":language_evidence,"sourceSenseIsNotRoleEquivalence":true},"clauseSpan":[start,start+clause.len()]}));
 }
 if candidates.len()==1{Ok(candidates.pop())}else{Ok(None)}
}
// Cross-lingual nominal identity is a source-backed *proposal*: lexical
// class overlap is not equality between real individuals. Restrict candidates
// to the actual roles of a prior owner statement, including exact polarity.
fn nominal_equivalence(language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if foreign.eq_ignore_ascii_case(canonical){return Ok(Some(json!({"exactSourceLabel":true,"foreign":foreign,"canonical":canonical})));}
 let mut forms=foreign.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();if forms.len()>1{forms.push(forms.join(" "));}
 let mut names=canonical.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();if names.len()>1{names.push(names.join(" "));}
 let mut evidence=vec![];
 for f in &forms{let mut sf=BTreeSet::from([f.clone()]);if f.ends_with('s')&&f.len()>2{sf.insert(f[..f.len()-1].to_owned());}
  for form in sf{let original=inter.english_senses(language,&form,Some("NOUN"),cancel)?;
   for n in &names{let mut nf=BTreeSet::from([n.clone()]);if n.ends_with('s')&&n.len()>2{nf.insert(n[..n.len()-1].to_owned());}
    for nm in nf{let synsets=english.original_candidates(&nm,"n",cancel)?.into_keys().collect::<BTreeSet<_>>();
     for row in original.iter().filter(|r|r["englishSourceSynset"].as_str().is_some_and(|v|synsets.contains(v))){evidence.push(json!({"foreignSourceWord":form,"canonicalSourceWord":nm,"originalSharedIli":row,"roleLexicalEquivalenceNotReferentIdentity":true}));}
    }
   }
  }
 }
 if evidence.is_empty(){Ok(None)}else{Ok(Some(json!({"foreign":foreign,"canonical":canonical,"actualOriginalLexicalOverlap":evidence,"ownerConfirmationRequired":true})))}
}
fn cross_nominal_proposals(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};let [a,b]=original.arguments.as_slice()else{return Ok(vec![]);};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{return Ok(vec![]);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(vec![]);}
 let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let senses=inter.english_senses(language,lemma,Some("VERB"),cancel)?;
 let mut out=vec![];
 for fact in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.negative!=original.negative&&f.atom.arguments.len()==2).take(128){
  let [x,y]=fact.atom.arguments.as_slice()else{continue;};let(Some(x),Some(y))=(x.as_str(),y.as_str())else{continue;};
  let mut predicates=vec![];for sense in &senses{if let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&fact.atom.predicate,sense["englishSourceSynset"].as_str().unwrap_or(""),cancel)?{predicates.push(json!({"originalForeignSense":sense,"canonicalRoleWitness":role}));}}
  if predicates.is_empty(){continue;}
  let Some(subject)=nominal_equivalence(language,a,x,&mut inter,&mut english,cancel)?else{continue;};let Some(object)=nominal_equivalence(language,b,y,&mut inter,&mut english,cancel)?else{continue;};
  let replacement=fact.atom.opposite();out.push(json!({"priorFactId":fact.id,"priorAtom":fact.atom,"priorSources":fact.sources,"replacementAtom":replacement,"sourceLexicalMapping":{"originalForeignAtom":original,"predicateWitnesses":predicates,"nominalRoleWitnesses":[subject,object],"independentRoleMappingEstablished":false,"requiresOwnerConfirmation":true},"sourceDisjointValidated":false}));
 }
 Ok(out)
}
fn lexical_proposals(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<min{return Ok(vec![]);}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let senses=bank.english_senses(language,lemma,Some("VERB"),cancel)?;let mut candidates=BTreeMap::new();
 for sense in senses.iter().take(24){
  let synset=sense["englishSourceSynset"].as_str().unwrap_or_default();
  for member in marker_members(sense){
   let atom=Atom{predicate:member,arguments:original.arguments.clone(),negative:original.negative};
   let rows=targets(s,&atom);if rows.is_empty(){continue;}
   let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&atom.predicate,synset,cancel)?else{continue;};
   for mut row in rows{
    row["sourceLexicalMapping"]=json!({"originalForeignAtom":original,"originalSense":sense,"targetNativeRoleWitness":role,"independentRoleMappingEstablished":false,"requiresOwnerConfirmation":true});
    row["sourceDisjointValidated"]=json!(false);candidates.entry(json!([row["priorFactId"],row["replacementAtom"]]).to_string()).or_insert(row);
   }
  }
 }
 Ok(candidates.into_values().take(12).collect())
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 if let Some(record)=s.discourse.get(FIELD).filter(|v|v["schema"]==SCHEMA).cloned(){
  let rows=record["choices"].as_array().cloned().unwrap_or_default();
  let labels=rows.iter().map(|r|json!(label(r))).collect::<Vec<_>>();
  let yes=rows.len()==1&&matches!(s.text.trim().trim_end_matches(['.','!']).to_lowercase().as_str(),"yes"|"oui"|"ja"|"はい");if let Some(i)=if yes{Some(0)}else{select_option(&s.text,&labels)}{if let Some(row)=rows.get(i){return choose(s,&record,row,true);}}
 }
 let Some(record)=read_marker(s,grant,cancel)?else{return Ok(false);};
 let atoms=decode::<Vec<Atom>>(&record["foreignMeaning"]["atoms"],"multilingual correction source")?;
 let [original]=atoms.as_slice()else{return Ok(false);};
 let direct=targets(s,original);
 if direct.len()==1{return choose(s,&record,&direct[0],false);}
 let mut rows=direct;
 for candidate in role_equivalence_learning::correction_candidates(s,original,cancel){
  let Ok(atom)=decode::<Atom>(&candidate["atom"],"validated correction mapping")else{continue;};
  for mut row in targets(s,&atom){
   row["mappingPath"]=candidate["mappingPath"].clone();row["sourceDisjointValidated"]=json!(true);rows.push(row);
  }
 }
 let mut seen=BTreeSet::new();rows.retain(|v|seen.insert(json!([v["priorFactId"],v["replacementAtom"]]).to_string()));
 if rows.len()==1{return choose(s,&record,&rows[0],false);}
 if rows.len()>1{return offer(s,record,rows.into_iter().take(12).collect());}
 let mut proposals=lexical_proposals(s,original,grant,cancel)?;proposals.extend(cross_nominal_proposals(s,original,grant,cancel)?);let mut seen=BTreeSet::new();proposals.retain(|v|seen.insert(json!([v["priorFactId"],v["replacementAtom"]]).to_string()));
 if !proposals.is_empty(){return offer(s,record,proposals);}
 // Do not let a recognized explicit repair become an unrelated new fact.
 s.responses.push(json!({"text":"I understood that you intended a correction, but could not uniquely connect it to an earlier attributed statement. I have kept the earlier information unchanged."}));
 reject(s,"cross-context-correction-target",json!({"originalSourceReading":record,"earlierFactsPreserved":true}));Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let r=&s.discourse[FIELD];let mut roots=BTreeSet::new();
 if let Some(id)=r["originalSource"].as_str().filter(|v|registered_utterance(v)){roots.insert(id.to_owned());}
 for row in r["choices"].as_array().into_iter().flatten(){
  roots.extend(mapping_roots(&row["mappingPath"]));roots.extend(row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }roots
}
