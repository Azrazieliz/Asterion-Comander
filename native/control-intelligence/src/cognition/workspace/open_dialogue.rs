//! Open lexical predicates grounded in original structural and lexical
//! evidence rather than the fixed conversational relation vocabulary. The
//! general fallback deals only with complete source-covered propositions;
//! uncertain alternatives receive owner review. It shares the existing
//! fact, proof, discourse and correction runtime and grants no host effects.
use super::*;
const PENDING:&str="pendingOpenDialogueFrame";
const SCHEMA:&str="asterion.control.open-dialogue-frame/1";
pub(super) fn correction_requested(s:&Interaction)->bool{
    s.discourse["meaning"]["composition"]==SCHEMA&&s.text.trim_start().split_whitespace().next().is_some_and(|word|matches!(word.trim_end_matches([',',':','!']).to_ascii_lowercase().as_str(),"actually"|"rather"|"correction"|"no"))
}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[PENDING]["body"]["source"].as_str().into_iter()}
fn accepted_subtree(nodes:&[Value],root:u64,words:&mut BTreeSet<u64>)->bool{
 if !words.insert(root){return false;}
 for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(root)){
  let relation=child["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("");
  if !matches!(relation,"compound"|"flat"|"fixed"|"det"|"amod"|"nummod"|"punct"){return false;}
  let Some(id)=child["id"].as_u64()else{return false;};if !accepted_subtree(nodes,id,words){return false;}
 }true
}
fn phrase(nodes:&[Value],root:u64,original:&str)->Option<(String,BTreeSet<u64>,Value)>{
 let mut ids=BTreeSet::new();if !accepted_subtree(nodes,root,&mut ids){return None;}
 let selected=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|ids.contains(&id))).filter(|n|n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();
 let first=selected.first()?;let last=selected.last()?;let start=first["byteSpan"][0].as_u64()?as usize;let end=last["byteSpan"][1].as_u64()?as usize;
 if nodes.iter().any(|n|n["byteSpan"][0].as_u64().unwrap_or(0)as usize>=start&&(n["byteSpan"][1].as_u64().unwrap_or(0)as usize)<=end&&n["id"].as_u64().is_some_and(|id|!ids.contains(&id))){return None;}
 Some((original.get(start..end)?.to_owned(),ids,json!([start,end])))
}
fn lexical_verbs(model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut terms=BTreeMap::<String,Value>::new();let word=surface.to_lowercase();terms.insert(word.clone(),json!({"basis":"original surface"}));
 if let Some(space)=&model.semantic{
  for lemma in space.lemmas(surface){terms.insert(lemma,json!({"basis":"original source-attested inflection","semanticRevision":space.revision}));}
  // Use the actually acquired corpus vocabulary and learned suffix edits.
  // This is a general inflection mechanism, not a verb dictionary authored
  // for the current conversation.
  if control_language_structure::morphology::required_bytes(space)<=memory{
   let morph=control_language_structure::morphology::owned(space,cancel)?;
   for (lemma,forms,count) in morph.infer_with_membership(surface,|_|true,cancel)?{
    // A learned morphological edit can transfer to a lemma absent from the
    // training corpus. Admission still requires actual independent source
    // lexical verb senses below; a generated spelling is not evidence.
    let corpus_member=space.lexemes.contains_key(&lemma);
    terms.entry(lemma).or_insert(json!({"basis":"source-learned morphology candidate checked against original lexical source","inOriginalMorphologyCorpusVocabulary":corpus_member,"distinctOriginalLemmas":forms,"originalObservations":count,"semanticRevision":space.revision}));
   }
  }
 }
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut found=vec![];
 for (lemma,evidence) in terms{if !lemma.chars().all(char::is_alphabetic){continue;}
  let senses=match bank.original_candidates(&lemma,"v",cancel){Ok(s)=>s,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  if !senses.is_empty(){found.push(json!({"lemma":lemma,"sourceAttestedVerb":true,"morphology":evidence,"originalSenseIds":senses.keys().collect::<Vec<_>>() }));}
 }
 Ok(found)
}
fn derive(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{derive_with_mode(s,model,graph,rank,memory,s.text.trim_end().ends_with('?'),cancel)}
fn derive_with_mode(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,ask:bool,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=graph["root"].as_u64().or_else(||nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64()))else{return Ok(vec![]);};
 let Some(verb)=nodes.iter().find(|n|n["id"].as_u64()==Some(root)&&n["partOfSpeech"]=="VERB"&&n["head"]==0)else{return Ok(vec![]);};
 let tag=verb["tag"].as_str().unwrap_or("");if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part"){return Ok(vec![]);}
 let mut subj=None;let mut obj=None;let mut negative=false;let mut correction=false;let mut covered=BTreeSet::from([root]);
 for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(root)){
  let Some(id)=child["id"].as_u64()else{return Ok(vec![]);};let relation=child["relation"].as_str().unwrap_or("");let word=child["surface"].as_str().unwrap_or("").to_lowercase();
  match relation{
   "nsubj" if subj.is_none()=>subj=Some(id),"obj" if obj.is_none()=>obj=Some(id),
   "punct"=>{covered.insert(id);},
   "aux" if matches!(word.as_str(),"do"|"does"|"did")=>{covered.insert(id);},
   "advmod"|"neg" if matches!(word.as_str(),"not"|"n't")&&!negative=>{negative=true;covered.insert(id);},
   "advmod"|"discourse" if !ask&&!correction&&matches!(word.as_str(),"actually"|"rather"|"no"|"correction")&&child["byteSpan"][0].as_u64().and_then(|v|s.text.get(..v as usize)).is_some_and(|v|v.trim().is_empty())=>{
    correction=true;covered.insert(id);for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){if n["relation"]!="punct"{return Ok(vec![]);}if let Some(token)=n["id"].as_u64(){covered.insert(token);}}
   },
   _=>return Ok(vec![]),
  }
 }
 let (Some(left),Some(right))=(subj,obj)else{return Ok(vec![]);};let (Some((a,aa,ap)),Some((b,bb,bp)))=(phrase(nodes,left,&s.text),phrase(nodes,right,&s.text))else{return Ok(vec![]);};
 covered.extend(aa);covered.extend(bb);if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id))){return Ok(vec![]);}
 let role=|id:u64,text:&str,slot:usize|->Option<Value>{
  let node=nodes.iter().find(|n|n["id"].as_u64()==Some(id))?;
  if ask&&node["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))&&text.split_whitespace().count()==1{return Some(json!({"var":"answer"}));}
  dialogue::open_frame_term(s,text,slot,ask).ok()
 };
 let (Some(a_term),Some(b_term))=(role(left,&a,0),role(right,&b,1))else{return Ok(vec![]);};
 if a_term==b_term&&a_term.is_object(){return Ok(vec![]);}
 let surface=verb["surface"].as_str().ok_or("E_LANGUAGE: original predicate surface")?;
 let lexical=lexical_verbs(model,surface,memory,cancel)?;let mut out=vec![];
 for evidence in lexical{let predicate=evidence["lemma"].as_str().unwrap_or("");
  let atom=Atom{predicate:predicate.into(),arguments:vec![a_term.clone(),b_term.clone()],negative};if atom.validate(!ask).is_err(){continue;}
  let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA});
  if correction{
   // Explicit correction must target one actual prior focused owner fact.
   // It cannot silently replace multiple statements sharing a predicate.
   let focused=s.discourse["focus"].as_array().into_iter().flatten().filter_map(|row|decode::<Atom>(row,"prior correction focus").ok()).collect::<Vec<_>>();
   let matches=s.knowledge.bases.iter().filter(|fact|fact.atom.predicate==predicate&&fact.atom.arguments.first()==atom.arguments.first()&&fact.atom!=atom&&fact.valid.contains(s.time)&&focused.contains(&fact.atom)).collect::<Vec<_>>();
   let [prior]=matches.as_slice()else{continue;};meaning["supersedesFact"]=json!(prior.id);meaning["openCorrectionPrior"]=json!(prior.atom);
  }
  let known=s.knowledge.bases.iter().any(|fact|fact.atom.predicate==predicate&&fact.atom.arguments.len()==2&&fact.valid.contains(s.time));
  out.push(json!({"meaning":meaning,"sourceRoles":{"subjectSpan":ap,"predicateSpan":verb["byteSpan"],"objectSpan":bp,"originalPredicate":surface,"negative":negative,"explicitCorrection":correction},"lexicalEvidence":evidence,"structureRank":rank,"sourceTokensCovered":covered,"knownPredicateInConversation":known,"completeSourceCoverage":true}));
 }Ok(out)
}
/// Reconsider a source-attested verbal reading even when all retained
/// syntactic candidates assigned the middle token a nominal role. Search
/// original lexical verbs at every covered role boundary; both surrounding
/// phrases must independently satisfy nominal source tags. This cannot
/// introduce a clause that was not actually present in the input.
fn lexical_role_search(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,ask:bool,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if ask||correction_requested(s){return Ok(vec![]);}
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};
 let significant=nodes.iter().filter(|n|n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();if significant.len()<3{return Ok(vec![]);}
 let nominal=|v:&Value|matches!(v["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"PRON"|"DET"|"ADJ"|"NUM"));
 let phrase=|rows:&[&Value]|->Option<(String,Value)>{
  if rows.is_empty()||!rows.iter().all(|n|nominal(n))||!rows.iter().any(|n|matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"PRON"))){return None;}
  let lo=rows.first()?["byteSpan"][0].as_u64()?as usize;let hi=rows.last()?["byteSpan"][1].as_u64()?as usize;
  let text=s.text.get(lo..hi)?;if nodes.iter().any(|n|n["partOfSpeech"]=="PUNCT"&&n["byteSpan"][0].as_u64().unwrap_or(0)>=lo as u64&&n["byteSpan"][1].as_u64().unwrap_or(0)<=hi as u64){return None;}
  Some((text.into(),json!([lo,hi])))
 };
 let mut proposals=vec![];
 for i in 1..significant.len()-1{
  if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: original open lexical role search".into());}
  let(Some((a,sa)),Some((b,sb)))=(phrase(&significant[..i]),phrase(&significant[i+1..]))else{continue;};
  let verb=significant[i];let Some(surface)=verb["surface"].as_str()else{continue;};
  let Some(lo)=sa[0].as_u64()else{continue;};let Some(hi)=sb[1].as_u64()else{continue;};
  // Punctuation within or between roles is not silently discarded.
  if nodes.iter().any(|n|n["partOfSpeech"]=="PUNCT"&&n["byteSpan"][0].as_u64().unwrap_or(0)>=lo&&n["byteSpan"][1].as_u64().unwrap_or(0)<=hi){continue;}
  let (Ok(left),Ok(right))=(dialogue::open_frame_term(s,&a,0,false),dialogue::open_frame_term(s,&b,1,false))else{continue;};
  for evidence in lexical_verbs(model,surface,memory,cancel)?{
   let predicate=evidence["lemma"].as_str().unwrap_or("");let atom=Atom{predicate:predicate.into(),arguments:vec![left.clone(),right.clone()],negative:false};if atom.validate(true).is_err(){continue;}
   let known=s.knowledge.bases.iter().any(|fact|fact.atom.predicate==predicate&&fact.atom.arguments.len()==2&&fact.valid.contains(s.time));
   proposals.push(json!({"meaning":{"act":"assert","atoms":[atom],"composition":SCHEMA},"sourceRoles":{"subjectSpan":sa,"predicateSpan":verb["byteSpan"],"objectSpan":sb,"originalPredicate":surface},"lexicalEvidence":evidence,"structureRank":9,"basis":"source lexical verb alternatives over wholly covered nominal source phrases","knownPredicateInConversation":known,"completeSourceCoverage":true}));
  }
 }
 Ok(proposals)
}
/// Conjoin independently grounded verbal clauses from one original dependency
/// graph. Source tokens are partitioned by verbal roots rather than by a
/// hard-coded domain predicate. A shared grammatical subject is inherited
/// only across an explicitly attested coordinating conjunction. No unknown
/// clause is silently dropped.
fn coordinated(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if correction_requested(s){return Ok(vec![]);}
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};
 let Some(root)=graph["root"].as_u64().or_else(||nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64()))else{return Ok(vec![]);};
 let mut roots=vec![root];let mut parents=BTreeMap::new();let mut connectors=BTreeSet::new();
 for i in 0..nodes.len(){if i>=roots.len(){break;}let head=roots[i];
  for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(head)&&n["relation"]=="conj"){
   let Some(id)=child["id"].as_u64()else{return Ok(vec![]);};
   if child["partOfSpeech"]!="VERB"||roots.contains(&id){return Ok(vec![]);}
   let cc=nodes.iter().filter(|n|n["head"].as_u64()==Some(id)&&n["relation"]=="cc"&&n["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("and"))).collect::<Vec<_>>();
   let [word]=cc.as_slice()else{return Ok(vec![]);};let Some(cid)=word["id"].as_u64()else{return Ok(vec![]);};
   connectors.insert(cid);parents.insert(id,head);roots.push(id);
  }
 }
 if roots.len()<2||roots.len()>8{return Ok(vec![]);}
 let root_set=roots.iter().copied().collect::<BTreeSet<_>>();
 let mut covered=connectors.clone();let mut subjects=BTreeMap::<u64,u64>::new();let mut combinations=vec![(vec![],vec![],true)];
 fn descend(nodes:&[Value],root:u64,skip:&BTreeSet<u64>,ids:&mut BTreeSet<u64>)->bool{
  if !ids.insert(root){return false;}
  for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(root)){
   let Some(id)=n["id"].as_u64()else{return false;};if skip.contains(&id){continue;}
   if !descend(nodes,id,skip,ids){return false;}
  }true
 }
 for clause in roots{
  if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: source-coordinated dialogue".into());}
  let skip=root_set.iter().copied().filter(|v|*v!=clause).chain(connectors.iter().copied()).collect::<BTreeSet<_>>();
  let mut ids=BTreeSet::new();if !descend(nodes,clause,&skip,&mut ids){return Ok(vec![]);}
  if ids.iter().any(|id|!covered.insert(*id)){return Ok(vec![]);}
  let direct=nodes.iter().filter(|n|n["head"].as_u64()==Some(clause)&&n["relation"]=="nsubj").filter_map(|n|n["id"].as_u64()).collect::<Vec<_>>();
  let subject=match direct.as_slice(){[id]=>*id,[]=>{let Some(parent)=parents.get(&clause).and_then(|r|subjects.get(r))else{return Ok(vec![]);};let mut inherited=BTreeSet::new();if !descend(nodes,*parent,&skip,&mut inherited){return Ok(vec![]);}ids.extend(inherited);*parent},_=>return Ok(vec![])};
  subjects.insert(clause,subject);
  let selected=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|v|ids.contains(&v))).map(|n|{let mut n=n.clone();if n["id"]==clause{n["head"]=json!(0);n["relation"]=json!("root");}else if n["id"]==subject{n["head"]=json!(clause);}n}).collect::<Vec<_>>();
  let local=json!({"root":clause,"tokens":selected});let candidates=derive(s,model,&local,rank,memory,cancel)?;
  if candidates.is_empty(){return Ok(vec![]);}
  let mut joined=vec![];
  for (atoms,provenance,known) in combinations{for candidate in &candidates{
   let mut a=atoms.clone();a.extend(candidate["meaning"]["atoms"].as_array().into_iter().flatten().cloned());
   let mut p=provenance.clone();p.push(candidate.clone());
   joined.push((a,p,known&&candidate["knownPredicateInConversation"]==true));if joined.len()>64{return Ok(vec![]);}
  }}
  combinations=joined;
 }
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id))){return Ok(vec![]);}
 let ask=s.text.trim_end().ends_with('?');
 let result=combinations.into_iter().map(|(atoms,provenance,known)|json!({"meaning":{"act":if ask{"query"}else{"assert"},"atoms":atoms,"composition":SCHEMA,"coordination":"conjunction"},"sourceClauseEvidence":provenance,"connectorTokens":connectors,"sourceTokensCovered":covered,"structureRank":rank,"knownPredicateInConversation":known,"completeSourceCoverage":true})).collect::<Vec<_>>();
 if crate::cognition::engineering::resident_bytes(&json!(result))?.saturating_mul(2)>memory{return Ok(vec![]);}
 Ok(result)
}
/// When a whole-sentence dependency parse misses an overt coordination,
/// independently parse every exact original segment. Admission requires
/// complete verbal source frames on *all* segments; a noun-list separator
/// cannot be promoted into a clause conjunction merely from its spelling.
fn segment_coordination(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if correction_requested(s){return Ok(vec![]);}
 let Some(nodes)=baseline["tokens"].as_array()else{return Ok(vec![]);};
 let mut boundaries=vec![];for n in nodes{
  if n["partOfSpeech"]=="CCONJ"&&n["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("and")){
   let (Some(a),Some(b))=(n["byteSpan"][0].as_u64(),n["byteSpan"][1].as_u64())else{return Ok(vec![]);};
   boundaries.push((a as usize,b as usize));
  }
 }
 if boundaries.is_empty()||boundaries.len()>7{return Ok(vec![]);}
 let ask=s.text.trim_end().ends_with('?');let mut start=0;let mut result=vec![(vec![],vec![],true,0usize)];let mut diagnostics=vec![];
 let mut spans=vec![];for (a,b) in boundaries.iter().copied().chain(std::iter::once((s.text.len(),s.text.len()))){
  if a<start||b<a||!s.text.is_char_boundary(a)||!s.text.is_char_boundary(b){return Ok(vec![]);}
  let raw=&s.text[start..a];let text=raw.trim();let lo=start+raw.len()-raw.trim_start().len();let hi=lo+text.len();start=b;
  if text.is_empty(){return Ok(vec![]);}spans.push(json!([lo,hi]));
  let mut child=s.clone();child.text=text.into();
  let greedy=control_language_structure::analyze(model,text,memory,cancel)?;
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,text,6,8,memory/4,cancel)?;
  let mut proposals=derive_with_mode(&child,model,&greedy,0,memory,ask,cancel)?;
  for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){proposals.extend(derive_with_mode(&child,model,&row["graph"],i+1,memory,ask,cancel)?);}
  if proposals.is_empty(){proposals.extend(lexical_role_search(&child,model,&greedy,ask,memory,cancel)?);}
  if proposals.is_empty(){
   // Whole-utterance source POS evidence is independent of the standalone
   // clause's greedy tag sequence; retain both rather than dropping a clause.
   let original_nodes=nodes.iter().filter(|n|n["byteSpan"][0].as_u64().unwrap_or(u64::MAX)>=lo as u64&&n["byteSpan"][1].as_u64().unwrap_or(0)<=hi as u64).map(|n|{let mut n=n.clone();n["byteSpan"]=json!([n["byteSpan"][0].as_u64().unwrap()-lo as u64,n["byteSpan"][1].as_u64().unwrap()-lo as u64]);n}).collect::<Vec<_>>();
   proposals.extend(lexical_role_search(&child,model,&json!({"tokens":original_nodes}),ask,memory,cancel)?);
  }
  diagnostics.push(json!({"sourceSpan":[lo,hi],"standaloneSourceTags":greedy["tokens"].as_array().into_iter().flatten().map(|n|json!({"surface":n["surface"],"tag":n["partOfSpeech"]})).collect::<Vec<_>>(),"sourceFrameCandidates":proposals.len()}));
  s.objective_analysis["openCoordinationSourcePartition"]=json!(diagnostics);
  proposals.sort_by_key(|r|r["structureRank"].as_u64().unwrap_or(u64::MAX));let mut seen=BTreeSet::new();proposals.retain(|p|seen.insert(p["meaning"].to_string()));
  if proposals.is_empty(){return Ok(vec![]);}
  let mut joined=vec![];for (atoms,provenance,known,rank) in result{for candidate in &proposals{
   let mut a=atoms.clone();a.extend(candidate["meaning"]["atoms"].as_array().into_iter().flatten().cloned());
   let mut p=provenance.clone();p.push(json!({"originalSourceSpan":[lo,hi],"originalText":text,"originalSourceFrame":candidate}));
   joined.push((a,p,known&&candidate["knownPredicateInConversation"]==true,rank.max(candidate["structureRank"].as_u64().unwrap_or(u64::MAX)as usize)));if joined.len()>64{return Ok(vec![]);}
  }}result=joined;
 }
 let output=result.into_iter().map(|(atoms,provenance,known,rank)|json!({"meaning":{"act":if ask{"query"}else{"assert"},"atoms":atoms,"composition":SCHEMA,"coordination":"conjunction"},"sourceClauseEvidence":provenance,"connectorSourceSpans":boundaries,"originalClauseSpans":spans,"sourceSegmentation":"exact original coordinating tokens; all segments independently source-covered","structureRank":rank,"knownPredicateInConversation":known,"completeSourceCoverage":true})).collect::<Vec<_>>();
 if crate::cognition::engineering::resident_bytes(&json!(output))?.saturating_mul(2)>memory{return Ok(vec![]);}Ok(output)
}
/// Reuse the exact relation and interrogative role of an independently
/// grounded prior question. The new mention must be a known conversation
/// entity; a new arbitrary topic is not silently treated as a referent.
/// Works for either subject or object replacement, not a list of predicates.
pub(super) fn elliptical_query(s:&mut Interaction)->Result<bool,String>{
    if !registered_utterance(&s.source)||!s.meaning.is_null()||!s.discourse["independentFocus"].as_bool().unwrap_or(false){return Ok(false);}
    let prior=&s.discourse["meaning"];
    if prior["act"]!="query"||prior["composition"]!=SCHEMA{return Ok(false);}
    let Some([atom])=prior["atoms"].as_array().map(Vec::as_slice)else{return Ok(false);};
    let Some(args)=atom["arguments"].as_array().filter(|v|v.len()==2)else{return Ok(false);};
    let fixed=match(args[0].is_string(),args[1].is_string()){
        (true,false)if args[1]["var"]=="answer"=>0,
        (false,true)if args[0]["var"]=="answer"=>1,
        _=>return Ok(false),
    };
    let original=s.text.trim();
    let Some(question)=original.strip_suffix('?')else{return Ok(false);};
    let lower=question.to_lowercase();let prefix=if lower.starts_with("and "){"and "}else if lower.starts_with("what about "){"what about "}else{return Ok(false);};
    let mention=question[prefix.len()..].trim();if mention.is_empty()||!mention.chars().all(|c|c.is_alphabetic()||c.is_whitespace()||matches!(c,'-'|'\''|'’')){return Ok(false);}
    let Ok(entity)=dialogue::open_frame_term(s,mention,fixed,true)else{return Ok(false);};let Some(entity_name)=entity.as_str()else{return Ok(false);};
    let context_known=s.knowledge.bases.iter().any(|f|f.valid.contains(s.time)&&f.atom.arguments.iter().any(|v|v.as_str()==Some(entity_name)));
    if !context_known{return Ok(false);}
    let Some(root)=s.discourse["source"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};
    let mut meaning=prior.clone();meaning["atoms"][0]["arguments"][fixed]=entity.clone();
    meaning["openEllipsis"]=json!({"priorQuestionSource":root,"newMentionSource":s.source,"newMentionSpan":[prefix.len(),prefix.len()+mention.len()],"replacedFixedArgument":fixed,"priorQuestionMeaning":prior});
    s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"sourceCoverage":"explicit connective, exact current mention, prior independently grounded query roles","externalEffectsAuthorized":false}]);
    s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
    experience(s,"language.open-question-ellipsis",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn recover(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,memory:u64,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||s.meaning.is_object(){return Ok(false);}
 let mut proposals=derive(s,model,baseline,0,memory,cancel)?;proposals.extend(coordinated(s,model,baseline,0,memory,cancel)?);
 for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: open predicate recovery".into());}proposals.extend(derive(s,model,&row["graph"],i+1,memory,cancel)?);proposals.extend(coordinated(s,model,&row["graph"],i+1,memory,cancel)?);}
 if proposals.is_empty(){proposals.extend(segment_coordination(s,model,baseline,memory,cancel)?);}
 if proposals.is_empty(){proposals.extend(lexical_role_search(s,model,baseline,s.text.trim_end().ends_with('?'),memory,cancel)?);}
 // An original source question-role token must not become a literal
 // entity merely because the greedy tagger preferred a nominal reading.
 // Use the independently retained structural alternatives to constrain
 // the same exact byte span; do not memorize interrogative words.
 let mut question_spans=BTreeSet::<(u64,u64)>::new();
 if s.text.trim_end().ends_with('?'){
  let graphs=std::iter::once(baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"]));
  for graph in graphs{for token in graph["tokens"].as_array().into_iter().flatten(){
   if token["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int"))&&matches!(token["relation"].as_str(),Some("nsubj"|"obj")){
    if let(Some(a),Some(b))=(token["byteSpan"][0].as_u64(),token["byteSpan"][1].as_u64()){question_spans.insert((a,b));}
   }
  }}
  proposals.retain_mut(|p|{
   if p["meaning"]["act"]!="query"||p["meaning"]["atoms"].as_array().is_none_or(|a|a.len()!=1){return true;}
   let mut verified=false;for (slot,field) in [(0,"subjectSpan"),(1,"objectSpan")]{
    let span=&p["sourceRoles"][field];let original=(span[0].as_u64(),span[1].as_u64());
    if let(Some(a),Some(b))=original{if question_spans.contains(&(a,b)){
       if p["meaning"]["atoms"][0]["arguments"][slot]["var"]!="answer"{return false;}verified=true;
    }}
   }if verified{p["sourceQuestionRoleVerified"]=json!(true);}true
  });
 }
 // The same complete proposition may be reached by several structural
 // alternatives; retain its strongest (earliest) source interpretation.
 if correction_requested(s){proposals.retain(|p|p["meaning"]["supersedesFact"].is_string());}
 proposals.sort_by_key(|r|r["structureRank"].as_u64().unwrap_or(u64::MAX));let mut seen=BTreeSet::new();proposals.retain(|p|seen.insert(p["meaning"].to_string()));
 if proposals.is_empty(){return Ok(false);}
 // Read-only conjunctions assembled from uniquely covered source clauses
 // need not ask a redundant confirmation once all predicates are already
 // present in the conversation. Distinct interpretations remain reviewable.
 let unique_coordinated=proposals.len()==1&&proposals[0]["meaning"]["coordination"]=="conjunction"&&proposals[0]["completeSourceCoverage"]==true;
 let known=proposals.iter().filter(|p|p["knownPredicateInConversation"]==true&&(p["structureRank"]==0||unique_coordinated||p["sourceQuestionRoleVerified"]==true)).cloned().collect::<Vec<_>>();
 if known.len()==1&&proposals.iter().filter(|p|p["knownPredicateInConversation"]==true).count()==1&&known[0]["meaning"]["act"]=="query"{
  s.meaning=known[0]["meaning"].clone();s.interpretations=json!([{"meaning":s.meaning,"sourceOpenFrame":known[0],"ownerReviewedPriorPredicate":true,"externalEffectsAuthorized":false}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;return Ok(true);
 }
 let rows=proposals.iter().map(|p|{let a=&p["meaning"]["atoms"][0];let arg=|v:&Value|if v.is_object(){"?".to_owned()}else{v.as_str().unwrap_or("").to_owned()};let show=|a:&Value|format!("{} — {}{} — {}",arg(&a["arguments"][0]),if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or(""),arg(&a["arguments"][1]));let label=if p["meaning"]["openCorrectionPrior"].is_object(){format!("Replace {} with {}",show(&p["meaning"]["openCorrectionPrior"]),show(a))}else{p["meaning"]["atoms"].as_array().into_iter().flatten().map(show).collect::<Vec<_>>().join(" AND ")};json!({"label":label,"candidate":p})}).collect::<Vec<_>>();
 let body=json!({"schema":SCHEMA,"source":s.source,"text":s.text,"textSha256":asterion_store::persistence::hash(s.text.as_bytes()),"modelRevision":model.revision,"choices":rows});let pin=digest("control.open-dialogue-pending",&body)?;
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[PENDING]=json!({"body":body,"digest":pin});
 let mut response=String::from("Did I understand the relationship correctly?");for (i,row) in rows.iter().enumerate(){response.push_str(&format!("\n{}. {}",i+1,row["label"].as_str().unwrap_or("")));}
 s.responses.clear();s.response_meanings.clear();s.response_index=0;s.answers=json!({"status":"open-dialogue-clarification","options":rows.iter().map(|r|r["label"].clone()).collect::<Vec<_>>(),"meaningEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":response}));reject(s,"open-dialogue-clarification",json!({"originalMeaningPreserved":true,"externalEffectsAuthorized":false}));Ok(true)
}
pub(super) fn choose(s:&mut Interaction)->Result<bool,String>{
 let Some(record)=s.discourse.get(PENDING).cloned()else{return Ok(false);};let body=&record["body"];
 let rows=body["choices"].as_array().ok_or("E_EVIDENCE: original open dialogue alternatives")?;let labels=rows.iter().map(|p|p["label"].clone()).collect::<Vec<_>>();
 let yes=rows.len()==1&&s.text.trim().trim_end_matches(['.','!']).eq_ignore_ascii_case("yes");let Some(i)=(if yes{Some(0)}else{dialogue::select_option(&s.text,&labels)})else{clear(s);return Ok(false);};
 if record["digest"]!=digest("control.open-dialogue-pending",body)?||body["schema"]!=SCHEMA||body["modelRevision"]!=control_language_structure::embedded::MODEL_REVISION||body["textSha256"]!=asterion_store::persistence::hash(body["text"].as_str().unwrap_or("").as_bytes())||!body["source"].as_str().is_some_and(registered_utterance){return Err("E_EVIDENCE: open dialogue source changed".into());}
 let row=&rows[i]["candidate"];
 if let Some(prior)=row["meaning"]["supersedesFact"].as_str(){if !s.knowledge.bases.iter().any(|f|f.id==prior&&json!(f.atom)==row["meaning"]["openCorrectionPrior"]){clear(s);reject(s,"open-correction-source-changed",json!({"originalKept":true}));return Ok(true);}}
 s.meaning=row["meaning"].clone();s.meaning["openOriginalText"]=body["text"].clone();s.meaning["clarifiedBy"]=json!({"source":body["source"],"referenceSources":[body["source"],s.source],"originalTextSha256":body["textSha256"],"schema":SCHEMA});
 s.interpretations=json!([{"meaning":s.meaning,"sourceOpenFrame":row,"ownerConfirmed":true}]);s.pending=None;s.phase="interpret".into();s.answers=Value::Null;s.blocker=Value::Null;clear(s);Ok(true)
}
pub(super) fn reply(s:&Interaction)->Option<String>{
 if s.meaning["composition"]!=SCHEMA||s.answers["closureComplete"]!=true||!s.answers["conflicts"].as_array().is_some_and(Vec::is_empty){return None;}
 let status=s.answers["status"].as_str()?;
 if s.meaning["act"]=="assert"&&status=="supported"{return s.meaning["openOriginalText"].as_str().map(|text|format!("Understood. {text}"));}
 if s.meaning["act"]!="query"{return None;}
 if status=="refuted"{return Some("No, that conflicts with the information I have.".into());}
 if status!="supported"{return None;}
 let mut values=BTreeSet::new();for row in s.answers["solutions"].as_array()?{if let Some(v)=row["bindings"]["answer"].as_str(){values.insert(v.to_owned());}}
 if values.is_empty(){return Some("Yes, based on the information you gave me.".into());}
 let text=values.into_iter().collect::<Vec<_>>().join(", ");let mut letters=text.chars();Some(format!("{}{}.",letters.next()?.to_uppercase(),letters.as_str()))
}
