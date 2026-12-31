//! Open lexical predicates grounded in original structural and lexical
//! evidence rather than the fixed conversational relation vocabulary. The
//! general fallback deals only with complete source-covered propositions;
//! uncertain alternatives receive owner review. It shares the existing
//! fact, proof, discourse and correction runtime and grants no host effects.
use super::*;
#[path="open_dialogue/source_induction.rs"] pub(super) mod source_induction;
const PENDING:&str="pendingOpenDialogueFrame";
const SCHEMA:&str="asterion.control.open-dialogue-frame/1";
pub(super) fn correction_requested(s:&Interaction)->bool{
    s.discourse["meaning"]["composition"]==SCHEMA&&s.text.trim_start().split_whitespace().next().is_some_and(|word|matches!(word.trim_end_matches([',',':','!']).to_ascii_lowercase().as_str(),"actually"|"rather"|"correction"|"no"))
}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);row.remove(factorized_answer::FIELD);}joint_reference::clear(s);mixed_stream::clear(s);mixed_execution::clear(s);}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[PENDING]["body"]["source"].as_str().into_iter().chain(joint_reference::roots(s))}
fn accepted_subtree(nodes:&[Value],root:u64,words:&mut BTreeSet<u64>)->bool{
 if !words.insert(root){return false;}
 for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(root)){
  let original_relation=child["relation"].as_str().unwrap_or("");let relation=original_relation.split(':').next().unwrap_or("");
  let possessive=original_relation=="nmod:poss"||relation=="nmod"&&child["tag"].as_str().is_some_and(|t|t.contains("Poss=Yes"));
  if !possessive&&!matches!(relation,"compound"|"flat"|"fixed"|"det"|"amod"|"nummod"|"punct"){return false;}
  let Some(id)=child["id"].as_u64()else{return false;};if !accepted_subtree(nodes,id,words){return false;}
 }true
}
fn phrase(nodes:&[Value],root:u64,original:&str)->Option<(String,BTreeSet<u64>,Value)>{
 let mut ids=BTreeSet::new();if !accepted_subtree(nodes,root,&mut ids){return None;}
 let selected=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|ids.contains(&id))).filter(|n|n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();
 let first=selected.first()?;let last=selected.last()?;let start=first["byteSpan"][0].as_u64()?as usize;let mut end=last["byteSpan"][1].as_u64()?as usize;
 if nodes.iter().any(|n|n["byteSpan"][0].as_u64().unwrap_or(0)as usize>=start&&(n["byteSpan"][1].as_u64().unwrap_or(0)as usize)<=end&&n["id"].as_u64().is_some_and(|id|!ids.contains(&id))){return None;}
 // Equivalent tokenizer hypotheses may combine sentence punctuation with
 // an otherwise identical final nominal. Preserve its covered source ID,
 // but do not make a terminal sentence mark part of an entity's identity.
 if original.get(end..)?.trim().is_empty(){let raw=original.get(start..end)?;let clean=raw.trim_end_matches(['.','?','!']);if !clean.is_empty(){end=start+clean.len();}}
 Some((original.get(start..end)?.to_owned(),ids,json!([start,end])))
}
fn lexical_verbs(model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool,bank:&mut control_language_structure::lexical_knowledge::Bank)->Result<Vec<Value>,String>{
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
 let mut found=vec![];
 for (lemma,evidence) in terms{if !lemma.chars().all(char::is_alphabetic){continue;}
  let senses=match bank.original_candidates(&lemma,"v",cancel){Ok(s)=>s,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  if !senses.is_empty(){found.push(json!({"lemma":lemma,"sourceAttestedVerb":true,"morphology":evidence,"originalSenseIds":senses.keys().collect::<Vec<_>>() }));}
 }
 Ok(found)
}
/// A syntax lattice often describes the same original lexical span in
/// many different grammatical hypotheses. Keep a single source bank and
/// a bounded per-interaction memo; repeating the source acquisition is
/// neither new knowledge nor an independent structural witness.
struct LexicalRecovery{
 bank:control_language_structure::lexical_knowledge::Bank,
 memo:BTreeMap<String,Vec<Value>>,
 memo_bytes:u64,
 memo_budget:u64,
 source_searches:u64,
 reused_searches:u64,
}
impl LexicalRecovery{
 fn new(memory:u64)->Self{Self{bank:control_language_structure::lexical_knowledge::Bank::new(memory/2),memo:BTreeMap::new(),memo_bytes:0,memo_budget:memory/8,source_searches:0,reused_searches:0}}
 fn verbs(&mut self,model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
  if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: lexical source evidence".into());}
  if let Some(result)=self.memo.get(surface){self.reused_searches+=1;return Ok(result.clone());}
  let evidence=lexical_verbs(model,surface,memory,cancel,&mut self.bank)?;self.source_searches+=1;
  let bytes=(surface.len()as u64).saturating_add(serde_json::to_vec(&evidence).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).saturating_add(256);
  if self.memo_bytes.saturating_add(bytes)<=self.memo_budget{self.memo_bytes+=bytes;self.memo.insert(surface.into(),evidence.clone());}
  Ok(evidence)
 }
}
/// A lexical multiword predicate is admitted only when the complete phrase
/// has an original transitive role witness. The head's morphological
/// candidates alone never establish the meaning of its particle combination.
fn particle_verb_candidates(lex:&mut LexicalRecovery,model:&control_language_structure::StructureModel,head:&str,particles:&[String],memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if particles.is_empty()||particles.len()>2{return Ok(vec![]);}let key=format!("{head}\u{1f}{}",particles.join(" "));if let Some(row)=lex.memo.get(&key){lex.reused_searches+=1;return Ok(row.clone());}
 let mut terms=BTreeMap::from([(head.to_lowercase(),json!({"basis":"original head surface"}))]);
 if let Some(space)=&model.semantic{for lemma in space.lemmas(head){terms.insert(lemma,json!({"basis":"original source-attested inflection","semanticRevision":space.revision}));}if control_language_structure::morphology::required_bytes(space)<=memory{let morph=control_language_structure::morphology::owned(space,cancel)?;for (lemma,forms,count) in morph.infer_with_membership(head,|_|true,cancel)?{terms.entry(lemma).or_insert(json!({"basis":"learned head morphology checked against complete lexical phrase","distinctOriginalLemmas":forms,"originalObservations":count,"semanticRevision":space.revision}));}}}
 let mut rows=vec![];for (lemma,head_evidence) in terms{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: complete multiword lexical predicate".into());}if !lemma.chars().all(char::is_alphabetic){continue;}let phrase=format!("{lemma} {}",particles.join(" "));let ids=match lex.bank.original_candidates(&phrase,"v",cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};let mut frames=vec![];for id in ids.keys(){if let Some(w)=lex.bank.original_verb_role_witness(&phrase,id,2,cancel)?{frames.push(w);}}
  if !frames.is_empty(){rows.push(json!({"lemma":phrase,"sourceAttestedVerb":true,"morphology":head_evidence,"originalSenseIds":frames.iter().filter_map(|r|r["lexicalSense"]["synset"].as_str()).collect::<Vec<_>>(),"originalCompleteMultiwordPredicateRoleWitnesses":frames,"completeLexicalPhraseNotComponentEntailment":true}));}
 }
 lex.source_searches+=1;let bytes=(key.len()as u64).saturating_add(crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(4)).saturating_add(256);if lex.memo_bytes.saturating_add(bytes)<=lex.memo_budget{lex.memo_bytes+=bytes;lex.memo.insert(key,rows.clone());}Ok(rows)
}
/// Relative and interrogative pronouns share lexical forms. Their role in
/// a complete independent interrogative clause, rather than a single POS
/// prediction, determines whether they denote the requested answer.
fn interrogative_role(node:&Value,phrase:&str,ask:bool)->bool{
 if !ask||phrase.split_whitespace().count()!=1{return false;}
 let tag=node["tag"].as_str().unwrap_or("");
 tag.contains("PronType=Int")||tag.contains("PronType=Rel")&&matches!(node["partOfSpeech"].as_str(),Some("PRON"|"ADV"))&&matches!(phrase.to_ascii_lowercase().as_str(),"who"|"whom"|"what"|"which"|"where"|"when"|"whose")
}
fn participant_witness(nodes:&[Value],head:u64,span:&Value,value:&Value,role:&str)->Value{
 let node=nodes.iter().find(|n|n["id"].as_u64()==Some(head));let mut descendants=BTreeSet::from([head]);for _ in 0..16{let before=descendants.clone();descendants.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|before.contains(&h))).filter_map(|n|n["id"].as_u64()));if before==descendants{break;}}
 let possessives=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|descendants.contains(&id))&&(n["relation"]=="nmod:poss"||n["tag"].as_str().is_some_and(|t|t.contains("Poss=Yes")))).map(|n|json!({"surface":n["surface"],"sourceSpan":n["byteSpan"],"tag":n["tag"],"sourceRole":n["relation"]})).collect::<Vec<_>>();
 json!({"role":role,"entity":value,"originalSourceSpan":span,"sourceHeadTag":node.map(|n|n["tag"].clone()),"sourceHeadSurface":node.map(|n|n["surface"].clone()),"sourcePossessiveMarkers":possessives,"grammaticalRoleNotWorldFact":true})
}
fn original_other_role_anchor(s:&Interaction,nodes:&[Value],head:u64,text:&str,span:&Value,slot:usize)->Value{
 let Some(n)=nodes.iter().find(|r|r["id"].as_u64()==Some(head))else{return Value::Null;};if matches!(n["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV")){return Value::Null;}
 let Ok(entity)=dialogue::open_frame_term(s,text,slot,false)else{return Value::Null;};if !entity.is_string(){return Value::Null;}json!([{"entity":entity,"originalSourceSpan":span,"actualOriginalRoleHead":n,"actualCurrentRolePosition":slot,"sourceRoleIdentityNotWorldFact":true}])
}
fn preserved_pronoun_gap(resolved:&Option<Result<Value,Value>>,node:&Value,label:&str,slot:usize,preserve:bool)->Option<(Value,Value,Value)>{
 if !preserve{return None;}let mut gap=match resolved.as_ref()?{
  Ok(r)=>{let entity=r["entity"].as_str()?;json!({"kind":"reference-resolution","mention":r["actualOccurrenceIdentity"],"slot":slot,"options":[entity],"sourceWitnesses":{(entity):r},"sourceMorphology":r["sourceMorphology"],"actualRequestedSourceNumbers":r["actualRequestedSourceNumbers"],"actualRequestedSourceGender":r["actualRequestedSourceGender"]})},
  Err(r)if r["kind"]=="reference-resolution"&&r["slot"]==slot&&r["sourceWitnesses"].is_object()=>r.clone(),_=>return None};
 if !gap["sourceMorphology"].is_object(){return None;}gap["originalMentionSpan"]=node["byteSpan"].clone();gap["originalMention"]=json!(label);gap["actualSourceLocalAntecedentSearchRequired"]=json!(true);
 Some((json!({"var":format!("unresolved_reference_{slot}")}),gap,Value::Null))
}
fn derive(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{derive_with_mode(s,model,graph,rank,memory,s.text.trim_end().ends_with('?'),cancel,lex)}
fn derive_with_mode(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,ask:bool,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{derive_scoped(s,model,graph,rank,memory,ask,false,cancel,lex)}
fn attach_independently_acquired_role_proposal(mut rows:Vec<Value>,graph:&Value)->Vec<Value>{if graph["actualQualifiedRoleSearchEvidence"].is_object(){for row in &mut rows{if row["meaning"].is_object(){row["meaning"]["actualNativeRoleConditionedGrammarProposal"]=graph["actualQualifiedRoleSearchEvidence"].clone();}}}rows}
fn derive_scoped(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,ask:bool,preserve_reference:bool,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{Ok(attach_independently_acquired_role_proposal(derive_scoped_mode(s,model,graph,rank,memory,ask,preserve_reference,false,cancel,lex)?,graph))}
fn passive_reading(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,ask:bool,preserve_reference:bool,typed_mode:bool,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Option<Vec<Value>>,String>{
 let Some(shape)=control_language_structure::role_normalization::present_passive(model,graph,&s.text)else{return Ok(None);};let nodes=graph["tokens"].as_array().ok_or("E_SOURCE: passive original token graph")?;let Some(root)=nodes.iter().find(|n|n["id"].as_u64()==Some(shape.head))else{return Ok(Some(vec![]));};let filtered=nodes.iter().filter(|n|n["id"].as_u64()!=Some(shape.case)).cloned().collect::<Vec<_>>();
 let (Some((a,aa,ap)),Some((b,bb,bp)))=(phrase(&filtered,shape.agent,&s.text),phrase(&filtered,shape.patient,&s.text))else{return Ok(Some(vec![]));};let mut covered=shape.operators.clone();covered.extend(&aa);covered.extend(&bb);if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|i|!covered.contains(&i))||control_language_structure::role_normalization::explicitly_quantified(n)){return Ok(Some(vec![]));}
 let lt=if ask{typed_role_query::descriptor(&filtered,shape.agent,&s.text,0)}else{None};let rt=if ask{typed_role_query::descriptor(&filtered,shape.patient,&s.text,1)}else{None};if typed_mode&&(lt.is_some()==rt.is_some())||!typed_mode&&(lt.is_some()||rt.is_some()){return Ok(Some(vec![]));}
 let term=|id:u64,label:&str,slot:usize,typed:bool|->Option<(Value,Value,Value)>{let node=nodes.iter().find(|n|n["id"].as_u64()==Some(id))?;if typed||interrogative_role(node,label,ask){return Some((json!({"var":"answer"}),Value::Null,Value::Null));}let anchors=if slot==0{original_other_role_anchor(s,&filtered,shape.patient,&b,&bp,1)}else{original_other_role_anchor(s,&filtered,shape.agent,&a,&ap,0)};let anchors=if node["partOfSpeech"]=="PRON"{dialogue::qualify_original_pronoun_clause_anchors(s,model,nodes,id,&s.text,&anchors,memory,cancel)}else{anchors};let resolved=dialogue::resolve_original_pronoun_scoped_cancelable(s,node,slot,&anchors,cancel);if let Some(gap)=preserved_pronoun_gap(&resolved,node,label,slot,preserve_reference){return Some(gap);}if let Some(Ok(r))=resolved.as_ref(){return Some((r["entity"].clone(),Value::Null,r.clone()));}let original=resolved.map(|r|r.map(|v|v["entity"].clone())).unwrap_or_else(||dialogue::open_frame_term(s,label,slot,ask));match original{Ok(v)=>Some((v,Value::Null,Value::Null)),Err(mut v)if preserve_reference&&v["kind"]=="reference-resolution"&&v["slot"]==slot&&v["options"].as_array().is_some_and(|x|!x.is_empty())=>{v["originalMentionSpan"]=node["byteSpan"].clone();v["originalMention"]=json!(label);Some((json!({"var":format!("unresolved_reference_{slot}")}),v,Value::Null))},_=>None}};
 let (Some((agent,ag,ar)),Some((patient,pg,pr)))=(term(shape.agent,&a,0,lt.is_some()),term(shape.patient,&b,1,rt.is_some()))else{return Ok(Some(vec![]));};if !preserve_reference&&(agent.is_object()&&patient.is_object()||!ag.is_null()&&!pg.is_null()){return Ok(Some(vec![]));}
 let surface=root["surface"].as_str().ok_or("E_SOURCE: exact passive predicate")?;let mut result=vec![];for mut evidence in lex.verbs(model,surface,memory,cancel)?{let Some(lemma)=evidence["lemma"].as_str().map(str::to_owned)else{continue;};let mut witnesses=vec![];for synset in evidence["originalSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(row)=lex.bank.original_verb_role_witness(&lemma,synset,2,cancel)?{witnesses.push(row);}}if witnesses.is_empty(){continue;}evidence["actualOriginalTransitiveVerbRoleWitnesses"]=json!(witnesses);let atom=Atom{predicate:lemma.clone(),arguments:vec![agent.clone(),patient.clone()],negative:shape.negative};if atom.validate(!ask&&ag.is_null()&&pg.is_null()).is_err(){continue;}
  let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"sourceRoleParticipants":[participant_witness(nodes,shape.agent,&ap,&agent,"subject"),participant_witness(nodes,shape.patient,&bp,&patient,"object")],"sourceCanonicalRoleAlternation":shape.evidence});let references=[ar.clone(),pr.clone()].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>();if !references.is_empty(){meaning["sourcePragmaticRoleReferences"]=json!(references);}if typed_mode{meaning["sourceTypedAnswerConstraint"]=lt.clone().or_else(||rt.clone()).unwrap_or_default();}let mut candidate=json!({"meaning":meaning,"sourceRoles":{"subjectSpan":ap,"objectSpan":bp,"predicateSpan":root["byteSpan"],"originalPredicate":surface,"negative":shape.negative,"canonicalRolesNotSurfaceOrder":true},"lexicalEvidence":evidence,"structureRank":rank,"sourceTokensCovered":covered,"knownPredicateInConversation":s.knowledge.bases.iter().any(|f|f.atom.predicate==lemma&&f.atom.arguments.len()==2&&f.valid.contains(s.time)),"completeSourceCoverage":true});let gaps=[ag.clone(),pg.clone()].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>();if let [gap]=gaps.as_slice(){candidate["unresolvedReference"]=gap.clone();}if !gaps.is_empty(){candidate["unresolvedReferences"]=json!(gaps);}result.push(candidate);
 }Ok(Some(result))
}
fn derive_scoped_mode(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,ask:bool,preserve_reference:bool,typed_mode:bool,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 if let Some(rows)=passive_reading(s,model,graph,rank,memory,ask,preserve_reference,typed_mode,cancel,lex)?{return Ok(rows);}
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=graph["root"].as_u64().or_else(||nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64()))else{return Ok(vec![]);};
 let Some(verb)=nodes.iter().find(|n|n["id"].as_u64()==Some(root)&&n["partOfSpeech"]=="VERB"&&n["head"]==0)else{return Ok(vec![]);};
 let tag=verb["tag"].as_str().unwrap_or("");if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part"){return Ok(vec![]);}
 let mut subj=None;let mut obj=None;let mut particles=Vec::<(u64,String,Value)>::new();let mut negative=false;let mut correction=false;let mut additive=vec![];let mut current_time_scope=vec![];let mut covered=BTreeSet::from([root]);
 for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(root)){
  let Some(id)=child["id"].as_u64()else{return Ok(vec![]);};let relation=child["relation"].as_str().unwrap_or("");let word=child["surface"].as_str().unwrap_or("").to_lowercase();
  match relation{
   "nsubj" if subj.is_none()=>subj=Some(id),"obj" if obj.is_none()=>obj=Some(id),
   "compound:prt" if particles.len()<2&&matches!(child["partOfSpeech"].as_str(),Some("PART"|"ADP"|"ADV"))&&word.chars().all(char::is_alphabetic)&&!nodes.iter().any(|n|n["head"]==id)=>{let position=child["byteSpan"][0].as_u64().unwrap_or(0);if position<=verb["byteSpan"][0].as_u64().unwrap_or(u64::MAX){return Ok(vec![]);}covered.insert(id);particles.push((position,word,child.clone()));},
   "punct"=>{covered.insert(id);},
   "aux" if matches!(word.as_str(),"do"|"does"|"did")=>{covered.insert(id);},
   "advmod"|"neg" if matches!(word.as_str(),"not"|"n't")&&!negative=>{negative=true;covered.insert(id);},
   "advmod"|"discourse" if !ask&&!correction&&matches!(word.as_str(),"actually"|"rather"|"no"|"correction")&&child["byteSpan"][0].as_u64().and_then(|v|s.text.get(..v as usize)).is_some_and(|v|v.trim().is_empty())=>{
    correction=true;covered.insert(id);for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){if n["relation"]!="punct"{return Ok(vec![]);}if let Some(token)=n["id"].as_u64(){covered.insert(token);}}
   },
   "advmod" if ask=>{
    let mut anchors=BTreeSet::new();for a in ["now","currently","presently","at present"]{anchors.extend(lex.bank.original_candidates(a,"r",cancel)?.into_keys());}
    let original=lex.bank.original_candidates(&word,"r",cancel)?.into_keys().filter(|v|anchors.contains(v)).collect::<Vec<_>>();
    if original.is_empty()||nodes.iter().any(|n|n["head"]==id){return Ok(vec![]);}covered.insert(id);current_time_scope.push(json!({"sourceSpan":child["byteSpan"],"surface":word,"originalContemporaryReferenceSynsets":original,"actualTimeIfSupplied":s.time,"noAbsoluteTimeInvented":true}));
   },
   "advmod" if !ask=>{
    let mut anchors=BTreeSet::new();for a in ["also","too","as well"]{anchors.extend(lex.bank.original_candidates(a,"r",cancel)?.into_keys());}
    let original=lex.bank.original_candidates(&word,"r",cancel)?.into_keys().filter(|v|anchors.contains(v)).collect::<Vec<_>>();
    if original.is_empty()||nodes.iter().any(|n|n["head"]==id){return Ok(vec![]);}covered.insert(id);additive.push(json!({"sourceSpan":child["byteSpan"],"surface":word,"originalAdditiveSynsets":original,"presupposedAlternativesNotAsserted":true}));
   },
   _=>return Ok(vec![]),
  }
 }
 let (Some(left),Some(right))=(subj,obj)else{return Ok(vec![]);};let (Some((a,aa,ap)),Some((b,bb,bp)))=(phrase(nodes,left,&s.text),phrase(nodes,right,&s.text))else{return Ok(vec![]);};
 covered.extend(aa);covered.extend(bb);if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id))){return Ok(vec![]);}
 let left_type=if ask{typed_role_query::descriptor(nodes,left,&s.text,0)}else{None};let right_type=if ask{typed_role_query::descriptor(nodes,right,&s.text,1)}else{None};if typed_mode&&(left_type.is_some()==right_type.is_some())||!typed_mode&&(left_type.is_some()||right_type.is_some()){return Ok(vec![]);}
 let role=|id:u64,text:&str,slot:usize|->Option<(Value,Value,Value)>{
  if typed_mode&&(id==left&&left_type.is_some()||id==right&&right_type.is_some()){return Some((json!({"var":"answer"}),Value::Null,Value::Null));}
  let node=nodes.iter().find(|n|n["id"].as_u64()==Some(id))?;
  if interrogative_role(node,text,ask){return Some((json!({"var":"answer"}),Value::Null,Value::Null));}
  let anchors=if slot==0{original_other_role_anchor(s,nodes,right,&b,&bp,1)}else{original_other_role_anchor(s,nodes,left,&a,&ap,0)};let anchors=if node["partOfSpeech"]=="PRON"{dialogue::qualify_original_pronoun_clause_anchors(s,model,nodes,id,&s.text,&anchors,memory,cancel)}else{anchors};let resolved=dialogue::resolve_original_pronoun_scoped_cancelable(s,node,slot,&anchors,cancel);if let Some(gap)=preserved_pronoun_gap(&resolved,node,text,slot,preserve_reference){return Some(gap);}if let Some(Ok(r))=resolved.as_ref(){return Some((r["entity"].clone(),Value::Null,r.clone()));}let original=resolved.map(|r|r.map(|v|v["entity"].clone())).unwrap_or_else(||dialogue::open_frame_term(s,text,slot,ask));match original{
   Ok(t)=>Some((t,Value::Null,Value::Null)),
   Err(mut d) if preserve_reference&&d["kind"]=="reference-resolution"&&d["slot"]==slot&&d["options"].as_array().is_some_and(|v|!v.is_empty())=>{
    d["originalMentionSpan"]=node["byteSpan"].clone();d["originalMention"]=json!(text);
    Some((json!({"var":format!("unresolved_reference_{slot}")}),d,Value::Null))
   }, _=>None,
  }
 };
 let (Some((a_term,left_gap,left_reference)),Some((b_term,right_gap,right_reference)))=(role(left,&a,0),role(right,&b,1))else{return Ok(vec![]);};
 if !preserve_reference&&!left_gap.is_null()&&!right_gap.is_null(){return Ok(vec![]);}
 let gaps=[left_gap,right_gap].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>();
 if a_term==b_term&&a_term.is_object()&&!preserve_reference{return Ok(vec![]);}
 let surface=verb["surface"].as_str().ok_or("E_LANGUAGE: original predicate surface")?;
 particles.sort_by_key(|r|r.0);let mut lexical=if particles.is_empty(){let mut rows=lex.verbs(model,surface,memory,cancel)?;rows.extend(dialogue::owner_verb_candidates(s,model,surface,memory,cancel)?);rows}else{particle_verb_candidates(lex,model,surface,&particles.iter().map(|r|r.1.clone()).collect::<Vec<_>>(),memory,cancel)?};
 if particles.is_empty()&&lexical.is_empty()&&!ask&&!correction{if let Some(row)=dialogue::opaque_verb_candidate(s,model,surface,verb,2,memory,cancel)?{lexical.push(row);}}
 let mut out=vec![];
 for evidence in lexical{let predicate=evidence["lemma"].as_str().unwrap_or("");
  let atom=Atom{predicate:predicate.into(),arguments:vec![a_term.clone(),b_term.clone()],negative};if atom.validate(!ask&&gaps.is_empty()).is_err(){continue;}
  let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"sourceRoleParticipants":[participant_witness(nodes,left,&ap,&a_term,"subject"),participant_witness(nodes,right,&bp,&b_term,"object")]});if typed_mode{meaning["sourceTypedAnswerConstraint"]=left_type.clone().or_else(||right_type.clone()).unwrap_or(Value::Null);}
  let pronoun_receipts=[left_reference.clone(),right_reference.clone()].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>();if !pronoun_receipts.is_empty(){meaning["sourcePragmaticRoleReferences"]=json!(pronoun_receipts);}
  if evidence["ownerLexicalSource"].is_object(){meaning["sourceOwnerLexicalEvidence"]=evidence["ownerLexicalSource"].clone();}if !particles.is_empty(){meaning["sourceMultiwordPredicateWitness"]=json!({"originalHeadByteSpan":verb["byteSpan"],"originalParticleTokens":particles.iter().map(|r|&r.2).collect::<Vec<_>>(),"actualCompletePhraseRoleWitnesses":evidence["originalCompleteMultiwordPredicateRoleWitnesses"],"componentMeaningsNotSubstituted":true});}
  if !current_time_scope.is_empty(){meaning["sourceCurrentTemporalScope"]=json!({"actualOriginalMarkers":current_time_scope,"currentRetainedContextOnly":true,"exactTimeIfSupplied":s.time});}
  if !additive.is_empty(){meaning["sourceAdditiveScope"]=json!({"actualSourceMarkers":additive,"assertedPropositionPreserved":true,"otherAlternativesNotInferred":true});}
  if correction{
   // Explicit correction must target one actual prior focused owner fact.
   // It cannot silently replace multiple statements sharing a predicate.
   let focused=s.discourse["focus"].as_array().into_iter().flatten().filter_map(|row|decode::<Atom>(row,"prior correction focus").ok()).collect::<Vec<_>>();
   let matches=s.knowledge.bases.iter().filter(|fact|fact.atom.predicate==predicate&&fact.atom.arguments.first()==atom.arguments.first()&&fact.atom!=atom&&fact.valid.contains(s.time)&&focused.contains(&fact.atom)).collect::<Vec<_>>();
   if preserve_reference{meaning["actualSourceCorrectionIntent"]=json!({"explicitOriginalRevisionOperator":true,"originalSourcePredicateSpan":verb["byteSpan"],"sourceCorrectionTargetNotSelected":true});}else{let [prior]=matches.as_slice()else{continue;};meaning["supersedesFact"]=json!(prior.id);meaning["openCorrectionPrior"]=json!(prior.atom);}
  }
  let known=s.knowledge.bases.iter().any(|fact|fact.atom.predicate==predicate&&fact.atom.arguments.len()==2&&fact.valid.contains(s.time));
  let mut candidate=json!({"meaning":meaning,"sourceRoles":{"subjectSpan":ap,"predicateSpan":verb["byteSpan"],"objectSpan":bp,"originalPredicate":surface,"negative":negative,"explicitCorrection":correction},"lexicalEvidence":evidence,"structureRank":rank,"sourceTokensCovered":covered,"knownPredicateInConversation":known,"completeSourceCoverage":true});
  if let [gap]=gaps.as_slice(){candidate["unresolvedReference"]=gap.clone();}if !gaps.is_empty(){candidate["unresolvedReferences"]=json!(gaps);}out.push(candidate);
 }Ok(out)
}
/// Identify one explicitly focused event for revision. A shared
/// subject, object, predicate and at least one further retained role
/// distinguish changing an attribute from inventing a separate event.
fn prior_event_revision(s:&Interaction,lemma:&str,roles:&[Value])->Option<Value>{
 let ids=s.discourse["focus"].as_array()?.iter().filter(|a|a["predicate"]=="event_relation"&&a["arguments"][1]==lemma).filter_map(|a|a["arguments"][0].as_str()).collect::<BTreeSet<_>>();
 let mut candidates=vec![];
 for id in ids{
  let event=s.knowledge.bases.iter().filter(|f|f.valid.contains(s.time)&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&matches!(f.atom.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement")).collect::<Vec<_>>();
  let relation=event.iter().find(|f|f.atom.predicate=="event_relation")?;
  let previous=event.iter().filter(|f|f.atom.predicate=="event_argument").filter_map(|f|Some((f.atom.arguments.get(1)?.as_str()?,f.atom.arguments.get(2)?.clone()))).collect::<BTreeMap<_,_>>();
  if event.len()<4||!event.iter().all(|f|f.sources==relation.sources){continue;}
  let terms=roles.iter().filter_map(|r|Some((r["role"].as_str()?,r["value"].clone()))).collect::<BTreeMap<_,_>>();
  if previous.get("subject")!=terms.get("subject")||previous.get("object")!=terms.get("object")||terms.iter().any(|(r,_)|!previous.contains_key(r)){continue;}
  let shared=terms.iter().filter(|(k,v)|previous.get(*k)==Some(*v)).count();
  if shared<3||shared>=terms.len(){continue;}
  let projection=Atom{predicate:lemma.into(),arguments:vec![previous.get("subject")?.clone(),previous.get("object")?.clone()],negative:false};
  let mut old=event.iter().map(|f|json!({"id":f.id,"atom":f.atom,"sources":f.sources})).collect::<Vec<_>>();
  for f in &s.knowledge.bases{if (f.atom==projection||f.atom.predicate=="source_scoped_predication"&&f.atom.arguments.get(1).is_some_and(|v|v["actualSourceEventIdentity"]==id))&&f.sources==relation.sources&&f.valid.contains(s.time){old.push(json!({"id":f.id,"atom":f.atom,"sources":f.sources}));}}
  candidates.push(json!({"event":id,"originalSources":relation.sources,"priorFacts":old,"sharedRoles":shared}));
 }
 if let [revision]=candidates.as_slice(){Some(revision.clone())}else{None}
}
/// Preserve an event's independently stated roles instead of flattening
/// multi-argument language into unrelated binary facts. Each event identity
/// comes from the original utterance and predicate span, not a domain schema.
fn event_frame(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{event_frame_mode(s,model,graph,rank,memory,cancel,lex,s.text.trim_end().ends_with('?'),false)}
/// The lexical participle is the predicate of an explicitly sourced passive.
/// The finite auxiliary supplies grammar; an unstated agent is not invented.
fn passive_event_witness(model:&control_language_structure::StructureModel,nodes:&[Value],root:u64,text:&str)->Option<Value>{
 let verb=nodes.iter().find(|n|n["id"].as_u64()==Some(root)&&n["head"]==0&&n["partOfSpeech"]=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Part")))?;
 let literal=|n:&Value|->Option<String>{let(a,z)=n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64())?;let v=text.get(a as usize..z as usize)?;(n["surface"].as_str()==Some(v)).then(||v.to_lowercase())};
 let children=nodes.iter().filter(|n|n["head"].as_u64()==Some(root)).collect::<Vec<_>>();
 let patients=children.iter().copied().filter(|n|n["relation"]=="nsubj:pass").collect::<Vec<_>>();
 let auxiliaries=children.iter().copied().filter(|n|n["relation"]=="aux:pass"&&n["partOfSpeech"]=="AUX"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin"))).collect::<Vec<_>>();
 let ([patient],[aux])=(patients.as_slice(),auxiliaries.as_slice())else{return None;};
 let agents=children.iter().copied().filter(|n|n["relation"]=="obl:agent").collect::<Vec<_>>();if agents.len()>1{return None;}
 let aux_surface=literal(aux)?;literal(patient)?;literal(verb)?;
 let aux_lemma=match model.language.as_str(){"en"=>"be","fr"=>"être","de"=>"werden",_=>return None};
 if aux_surface!=aux_lemma&&!model.semantic.as_ref()?.lemmas(&aux_surface).iter().any(|v|v==aux_lemma){return None;}
 let tag=aux["tag"].as_str()?;
 let tense=if tag.contains("Tense=Past"){Some("past")}else if tag.contains("Tense=Pres"){Some("present")}else if model.language=="en"{match aux_surface.as_str(){"was"|"were"=>Some("past"),"am"|"is"|"are"=>Some("present"),_=>None}}else{None};
 Some(json!({"actualOriginalPassivePredicate":verb,"actualOriginalFinitePassiveAuxiliary":aux,"actualOriginalPatient":patient,"actualOriginalExpressedAgent":agents.first(),"actualOriginalAuxiliaryLemma":aux_lemma,"actualOriginalFiniteTense":tense,"actualUnexpressedAgentNotInvented":agents.is_empty(),"actualOriginalPassiveRoleConstruction":true,"actualOriginalSourceOccurrenceNotIndependentWorldProof":true}))
}
/// Reject only categorical inversions of the exact source occurrences.
fn remove_passive_category_inversions(proposals:&mut Vec<Value>){
 let witnesses=proposals.iter().filter_map(|p|{let proof=&p["meaning"]["openEventFrame"]["actualOriginalPassiveEventWitness"];if proof["actualOriginalPassiveRoleConstruction"]!=true||p["completeSourceCoverage"]!=true||p["lexicalEvidence"]["sourceAttestedVerb"]!=true{return None;}Some(proof.clone())}).collect::<Vec<_>>();
 if witnesses.is_empty(){return;}
 let mut inversions=Vec::new();
 proposals.retain(|p|{
  let frame=&p["meaning"]["openEventFrame"];if frame["actualOriginalPassiveEventWitness"].is_object(){return true;}
  let inverted=witnesses.iter().any(|w|p["sourceRoles"]["predicateSpan"]==w["actualOriginalFinitePassiveAuxiliary"]["byteSpan"]&&p["sourceRoles"]["objectSpan"]==w["actualOriginalPassivePredicate"]["byteSpan"]&&frame["predicate"]==w["actualOriginalAuxiliaryLemma"]&&frame["roles"].as_array().is_some_and(|rows|rows.iter().any(|r|r["role"]=="subject"&&r["sourceParticipantWitness"]["sourceHeadSurface"]==w["actualOriginalPatient"]["surface"])));
  if inverted{inversions.push(p.clone());}!inverted
 });
 if !inversions.is_empty(){for p in proposals.iter_mut().filter(|p|p["meaning"]["openEventFrame"]["actualOriginalPassiveEventWitness"].is_object()){p["actualOriginalRejectedAuxiliaryCategoryInversions"]=json!(inversions);}}
}

fn event_frame_mode(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery,ask:bool,force_description:bool)->Result<Vec<Value>,String>{
 let correction=!force_description&&correction_requested(s);if correction&&ask{return Ok(vec![]);}
 let mut correction_marker=false;
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};
 let Some(root)=graph["root"].as_u64().or_else(||nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64()))else{return Ok(vec![]);};
 let Some(verb)=nodes.iter().find(|n|n["id"].as_u64()==Some(root)&&n["head"]==0&&n["partOfSpeech"]=="VERB")else{return Ok(vec![]);};
 let tag=verb["tag"].as_str().unwrap_or("");
 let passive=passive_event_witness(model,nodes,root,&s.text);
 if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part")&&passive.is_none(){return Ok(vec![]);}
 let mut covered=BTreeSet::from([root]);let mut roles=Vec::<Value>::new();let mut variable_count=0;let mut unique=BTreeSet::new();
 let mut tense=if tag.contains("Tense=Past"){Some("past")}else if tag.contains("Tense=Pres"){Some("present")}else{None};
 if let Some(p)=&passive{tense=p["actualOriginalFiniteTense"].as_str();}
 for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(root)){
  let Some(id)=child["id"].as_u64()else{return Ok(vec![]);};let rel=child["relation"].as_str().unwrap_or("");
  let surface=child["surface"].as_str().unwrap_or("").to_lowercase();
  let primary=rel.split(':').next().unwrap_or("");
  if correction&&!correction_marker&&matches!(primary,"advmod"|"discourse")&&matches!(surface.as_str(),"actually"|"rather"|"no"|"correction")&&child["byteSpan"][0].as_u64().and_then(|v|s.text.get(..v as usize)).is_some_and(|v|v.trim().is_empty()){
   correction_marker=true;covered.insert(id);for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){if n["relation"]!="punct"{return Ok(vec![]);}if let Some(token)=n["id"].as_u64(){covered.insert(token);}}continue;
  }
  if primary=="punct"||primary=="aux"&&matches!(surface.as_str(),"do"|"does"|"did"){if surface=="did"{tense=Some("past");}else if matches!(surface.as_str(),"do"|"does"){tense=Some("present");}covered.insert(id);continue;}
  // Negated events, modifiers with unknown scope and passive-role
  // alternatives are not silently reduced to an affirmative event.
  if primary=="neg"||surface=="not"{return Ok(vec![]);}
  if rel=="aux:pass"&&passive.as_ref().is_some_and(|p|p["actualOriginalFinitePassiveAuxiliary"]["id"]==json!(id)){covered.insert(id);continue;}
  if rel=="nsubj:pass"&&passive.is_none(){return Ok(vec![]);}
  let mut case_ids=BTreeSet::new();let role=match primary{
   "nsubj" if rel=="nsubj:pass"=>"object".to_owned(),"nsubj"=>"subject".to_owned(),"obj"=>"object".to_owned(),"iobj"=>"indirect-object".to_owned(),
   "obl"=>{
    let cases=nodes.iter().filter(|n|n["head"].as_u64()==Some(id)&&n["relation"]=="case").collect::<Vec<_>>();
    if cases.len()==1{
     let case=cases[0];let Some(cid)=case["id"].as_u64()else{return Ok(vec![]);};
     if nodes.iter().any(|n|n["head"].as_u64()==Some(cid)){return Ok(vec![]);}
     case_ids.insert(cid);if rel=="obl:agent"&&passive.is_some(){"subject".to_owned()}else{format!("oblique:{}",case["surface"].as_str().unwrap_or("").to_lowercase())}
    }else if cases.is_empty()&&rel=="obl:tmod"{"temporal".into()}else{return Ok(vec![]);}
   },
   // Source interrogative adverbs are scoped to a locative or temporal
   // slot, not fabricated proper names. Preserve incomplete alternatives.
   "advmod" if ask&&child["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))=>{
    if surface=="where"{"location".into()}else if surface=="when"{"temporal".into()}else{return Ok(vec![]);}
   },
   _=>return Ok(vec![])
  };
  if role=="oblique:"||!unique.insert(role.clone()){return Ok(vec![]);}
  let filtered=nodes.iter().filter(|n|n["id"].as_u64().is_none_or(|v|!case_ids.contains(&v))).cloned().collect::<Vec<_>>();
  let Some((original,ids,span))=phrase(&filtered,id,&s.text)else{return Ok(vec![]);};
  covered.extend(ids);covered.extend(case_ids.clone());
  let interrogative=interrogative_role(child,&original,ask);
  let value=if interrogative{variable_count+=1;json!({"var":"answer"})}else{
   let normalized=original.trim();let mut words=normalized.split_whitespace();
   let first=words.next().unwrap_or("");let value=if matches!(first.to_lowercase().as_str(),"the"|"a"|"an")&&words.clone().next().is_some(){words.collect::<Vec<_>>().join(" ")}else{normalized.into()};
   let Ok(value)=dialogue::open_frame_term(s,&value,if role=="subject"{0}else{1},ask)else{return Ok(vec![]);};value
  };
  // Do not collapse indirect objects and prepositional roles without
  // a separately acquired semantic equivalence.
  roles.push(json!({"role":role,"value":value,"originalSourceText":original,"sourceSpan":span,
     "grammaticalRelation":rel,"sourceCaseTokens":case_ids,"sourceParticipantWitness":participant_witness(nodes,id,&span,&value,&role)}));
 }
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|v|!covered.contains(&v))){return Ok(vec![]);}
 let has=|role:&str|roles.iter().any(|r|r["role"]==role);
 // Use this richer representation for truly multi-role utterances, or
 // questions targeting a previously structured event. Binary predicates
 // remain ordinary open-dialogue facts and queries.
 if (!has("subject")&&passive.is_none()||passive.is_some()&&!has("object"))||ask&&variable_count!=1||!ask&&variable_count!=0||correction&&!correction_marker{return Ok(vec![]);}
 let Some(surface)=verb["surface"].as_str()else{return Ok(vec![]);};let mut out=vec![];
 let mut lexical_rows=lex.verbs(model,surface,memory,cancel)?;lexical_rows.extend(dialogue::owner_verb_candidates(s,model,surface,memory,cancel)?);
 for lexical in lexical_rows{
  let lemma=lexical["lemma"].as_str().unwrap_or("");
  // A finite regular English inflection independently attested by the
  // lexical source supplies tense when the dependency model omits it.
  let surface_lower=surface.to_lowercase();
  let tense=tense.or_else(||(tag.contains("VerbForm=Fin")&&surface_lower!=lemma&&surface_lower.ends_with("ed")&&lexical["morphology"]["basis"]!="original surface").then_some("past"));
  // An abstract event question requests a reported occurrence rather
  // than the literal lexical predicate 'happen' or generic action 'do'.
  let abstract_role=if ask&&lemma=="happen"{Some("subject")}else if ask&&lemma=="do"{Some("object")}else{None};
  let narrative=abstract_role.is_some_and(|role|roles.iter().any(|r|r["role"]==role&&r["value"]["var"]=="answer"))&&roles.iter().any(|r|r["value"].is_string());
  if !narrative&&!force_description&&passive.is_none()&&(!has("object")||roles.len()<3){continue;}
  let known=s.knowledge.bases.iter().any(|f|f.atom.predicate=="event_relation"&&(narrative||f.atom.arguments.get(1).and_then(Value::as_str)==Some(lemma))&&f.valid.contains(s.time));
  let event=if ask{json!({"var":"event"})}else{json!(format!("event:{}",digest("control.source-described-event",&json!({"source":s.source,"predicateSpan":[s.source_text_origin_offset.saturating_add(verb["byteSpan"][0].as_u64().unwrap_or(0)),s.source_text_origin_offset.saturating_add(verb["byteSpan"][1].as_u64().unwrap_or(0))],"lemma":lemma}))?))};
  let mut atoms=vec![Atom{predicate:"event_relation".into(),arguments:vec![event.clone(),if narrative{json!({"var":"reportedPredicate"})}else{json!(lemma)}],negative:false}];
  if narrative{atoms.push(Atom{predicate:"event_source_statement".into(),arguments:vec![event.clone(),json!({"var":"answer"})],negative:false});}
  if let Some(tense)=tense{atoms.push(Atom{predicate:"event_grammatical_tense".into(),arguments:vec![event.clone(),json!(tense)],negative:false});}
  for row in &roles{
   let role=row["role"].as_str().unwrap();if narrative&&abstract_role==Some(role){continue;}atoms.push(Atom{predicate:"event_argument".into(),arguments:vec![event.clone(),json!(role),row["value"].clone()],negative:false});
   // The original locative construction supports a generic where-query
   // witness without asserting external geography or temporal facts.
   if !ask&&row["grammaticalRelation"]=="obl:loc"{
    atoms.push(Atom{predicate:"event_argument".into(),arguments:vec![event.clone(),json!("location"),row["value"].clone()],negative:false});
   }
  }
  if !ask{
   // Preserve the actual attributed utterance, not reconstructed external
   // knowledge. A later question can retrieve a complete reported event.
   atoms.push(Atom{predicate:"event_source_statement".into(),arguments:vec![event.clone(),json!(s.text)],negative:false});
   if !force_description{match dialogue::scoped_existing_event_projection(s,model,graph,lemma,&lexical,&event,memory,cancel){Ok(Some(scoped))=>atoms.push(scoped),Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)} }
   // The actual event and its complete roles remain the source facts.
   // A past or otherwise role-qualified event is not an unqualified
   // timeless binary relationship.
  }
  if atoms.iter().any(|a|a.validate(!ask).is_err()){continue;}
  let spans=|role:&str|roles.iter().find(|r|r["role"]==role).map(|r|r["sourceSpan"].clone()).unwrap_or(Value::Null);
  let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":atoms,"composition":SCHEMA,"sourceRoleParticipants":roles.iter().map(|r|&r["sourceParticipantWitness"]).collect::<Vec<_>>(),"openEventFrame":{"predicate":lemma,"roles":roles,"event":event,"grammaticalTense":tense,"retrieveAttributedEvent":narrative}});
  if let Some(w)=&passive{meaning["openEventFrame"]["actualOriginalPassiveEventWitness"]=w.clone();}
  if lexical["ownerLexicalSource"].is_object(){meaning["sourceOwnerLexicalEvidence"]=lexical["ownerLexicalSource"].clone();}
  if correction{let Some(revision)=prior_event_revision(s,lemma,&roles)else{continue;};meaning["eventCorrection"]=revision;}
  out.push(json!({"meaning":meaning,
     "completeSourceCoverage":true,"sourceTokensCovered":covered,"sourceRoles":{"subjectSpan":spans("subject"),"objectSpan":spans("object"),"predicateSpan":verb["byteSpan"]},
     "lexicalEvidence":lexical,"structureRank":rank,"knownPredicateInConversation":known,"originalEventRoleCount":roles.len()}));
 }
 Ok(out)
}
/// Resolve an otherwise ambiguous attachment in a question using the
/// actual attributed event history. Only accept a lifted nominal adjunct
/// when every literal constraint co-refers to the same prior event.
fn contextual_event_attachment(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 if !s.text.trim_end().ends_with('?'){return Ok(vec![]);}
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};
 let Some(root)=graph["root"].as_u64().or_else(||nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64()))else{return Ok(vec![]);};
 let mut alternatives=vec![];
 for node in nodes.iter().filter(|n|n["relation"]=="nmod"){
  let Some(id)=node["id"].as_u64()else{continue;};
  let Some(head)=node["head"].as_u64()else{continue;};
  if !nodes.iter().any(|n|n["id"].as_u64()==Some(head)&&n["head"].as_u64()==Some(root)&&matches!(n["relation"].as_str(),Some("nsubj"|"obj"|"iobj"|"obl"))){continue;}
  if !nodes.iter().any(|n|n["head"].as_u64()==Some(id)&&n["relation"]=="case"){continue;}
  let mut lifted=graph.clone();let Some(token)=lifted["tokens"].as_array_mut().and_then(|a|a.iter_mut().find(|n|n["id"].as_u64()==Some(id)))else{continue;};
  token["head"]=json!(root);token["relation"]=json!("obl");
  for mut proposal in event_frame(s,model,&lifted,rank,memory,cancel,lex)?{
   let Some(atoms)=proposal["meaning"]["atoms"].as_array()else{continue;};
   let mut events=BTreeSet::<String>::new();
   for fact in &s.knowledge.bases{
    if fact.atom.predicate!="event_relation"||!fact.valid.contains(s.time){continue;}
    let Some(event)=fact.atom.arguments.first().and_then(Value::as_str)else{continue;};
    let matching=atoms.iter().all(|atom|{
     let Some(args)=atom["arguments"].as_array()else{return false;};
     s.knowledge.bases.iter().any(|prior|prior.valid.contains(s.time)&&!prior.atom.negative&&prior.atom.predicate==atom["predicate"].as_str().unwrap_or("")&&prior.atom.arguments.len()==args.len()&&args.iter().enumerate().all(|(i,a)|if i==0{prior.atom.arguments[i].as_str()==Some(event)}else if a["var"]=="answer"{true}else{prior.atom.arguments[i]==*a}))
    });
    if matching{events.insert(event.into());}
   }
   if !events.is_empty(){proposal["contextualAttachmentEvidence"]=json!({"nominalSourceToken":id,"originalHead":head,"proposedEventHead":root,"matchingPriorEvents":events});alternatives.push(proposal);}
  }
 }
 Ok(alternatives)
}
/// Reconsider a source-attested verbal reading even when all retained
/// syntactic candidates assigned the middle token a nominal role. Search
/// original lexical verbs at every covered role boundary; both surrounding
/// phrases must independently satisfy nominal source tags. This cannot
/// introduce a clause that was not actually present in the input.
fn lexical_role_search(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,ask:bool,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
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
  for evidence in lex.verbs(model,surface,memory,cancel)?{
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
fn coordinated(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{coordinated_scoped(s,model,graph,rank,memory,cancel,lex,false)}
fn coordinated_scoped(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery,typed_mode:bool)->Result<Vec<Value>,String>{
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
 let mut covered=connectors.clone();let mut subjects=BTreeMap::<u64,u64>::new();let mut combinations:Vec<(Vec<Value>,Vec<Value>,bool)>=vec![(vec![],vec![],true)];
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
  let local=json!({"root":clause,"tokens":selected});let candidates=if typed_mode{derive_scoped_mode(s,model,&local,rank,memory,true,false,true,cancel,lex)?}else{derive(s,model,&local,rank,memory,cancel,lex)?};
  if candidates.is_empty(){return Ok(vec![]);}
  let mut joined=vec![];
  for (atoms,provenance,known) in combinations{for candidate in &candidates{
   if typed_mode&&!provenance.is_empty(){let old=&provenance[0]["meaning"]["sourceTypedAnswerConstraint"];let new=&candidate["meaning"]["sourceTypedAnswerConstraint"];if old["originalTypedNominalSpan"]!=new["originalTypedNominalSpan"]||old["classDescriptorSourceSpan"]!=new["classDescriptorSourceSpan"]||old["answerRolePosition"]!=new["answerRolePosition"]{continue;}}
   let mut a=atoms.clone();a.extend(candidate["meaning"]["atoms"].as_array().into_iter().flatten().cloned());
   let mut p=provenance.clone();p.push(candidate.clone());
   joined.push((a,p,known&&candidate["knownPredicateInConversation"]==true));if joined.len()>64{return Ok(vec![]);}
  }}
  combinations=joined;
 }
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id))){return Ok(vec![]);}
 let ask=s.text.trim_end().ends_with('?');
 let result=combinations.into_iter().map(|(atoms,provenance,known)|{let mut meaning=json!({"act":if ask||typed_mode{"query"}else{"assert"},"atoms":atoms,"composition":SCHEMA,"coordination":"conjunction"});if typed_mode{meaning["sourceTypedAnswerConstraint"]=provenance[0]["meaning"]["sourceTypedAnswerConstraint"].clone();meaning["actualSharedTypedVariableAcrossOriginalCoordination"]=json!(true);}json!({"meaning":meaning,"sourceClauseEvidence":provenance,"connectorTokens":connectors,"sourceTokensCovered":covered,"structureRank":rank,"knownPredicateInConversation":known,"completeSourceCoverage":true})}).collect::<Vec<_>>();
 if crate::cognition::engineering::resident_bytes(&json!(result))?.saturating_mul(2)>memory{return Ok(vec![]);}
 Ok(result)
}
/// When a whole-sentence dependency parse misses an overt coordination,
/// independently parse every exact original segment. Admission requires
/// complete verbal source frames on *all* segments; a noun-list separator
/// cannot be promoted into a clause conjunction merely from its spelling.
fn segment_coordination(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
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
  let mut proposals=derive_with_mode(&child,model,&greedy,0,memory,ask,cancel,lex)?;
  for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){proposals.extend(derive_with_mode(&child,model,&row["graph"],i+1,memory,ask,cancel,lex)?);}
  if proposals.is_empty(){proposals.extend(lexical_role_search(&child,model,&greedy,ask,memory,cancel,lex)?);}
  if proposals.is_empty(){
   // Whole-utterance source POS evidence is independent of the standalone
   // clause's greedy tag sequence; retain both rather than dropping a clause.
   let original_nodes=nodes.iter().filter(|n|n["byteSpan"][0].as_u64().unwrap_or(u64::MAX)>=lo as u64&&n["byteSpan"][1].as_u64().unwrap_or(0)<=hi as u64).map(|n|{let mut n=n.clone();n["byteSpan"]=json!([n["byteSpan"][0].as_u64().unwrap()-lo as u64,n["byteSpan"][1].as_u64().unwrap()-lo as u64]);n}).collect::<Vec<_>>();
   proposals.extend(lexical_role_search(&child,model,&json!({"tokens":original_nodes}),ask,memory,cancel,lex)?);
  }
  diagnostics.push(json!({"sourceSpan":[lo,hi],"standaloneSourceTags":greedy["tokens"].as_array().into_iter().flatten().map(|n|json!({"surface":n["surface"],"tag":n["partOfSpeech"]})).collect::<Vec<_>>(),"sourceFrameCandidates":proposals.len()}));
  s.objective_analysis["openCoordinationSourcePartition"]=json!(diagnostics);
  proposals.sort_by_key(|r|r["structureRank"].as_u64().unwrap_or(u64::MAX));dialogue::coalesce_original_semantic_readings(&mut proposals);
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
/// A restrictive relative clause is an additional relation over the same
/// entity as its nominal antecedent. Preserve this identity as a logical
/// variable across clauses, rather than flattening the descriptor into a
/// literal name, or guessing an answer from whichever predicate matches.
/// The query engine then joins the full conjunction using actual evidence.
#[derive(Clone)]
struct RelativeTerm{value:Value,span:Value,tokens:BTreeSet<u64>}
#[derive(Clone)]
struct RelativeClause{subject:RelativeTerm,object:RelativeTerm,predicate_span:Value,predicate_surface:String,negative:bool,tokens:BTreeSet<u64>}
struct RelativeComposer<'a>{s:&'a Interaction,nodes:&'a [Value],covered:BTreeSet<u64>,active:BTreeSet<u64>,clauses:Vec<RelativeClause>,classes:Vec<Atom>,class_evidence:Vec<Value>,links:Vec<Value>,answer_count:usize,definite_descriptors:Vec<Value>}
fn class_surface(phrase:&str)->String{
 let lower=phrase.to_lowercase();let mut words=lower.split_whitespace().collect::<Vec<_>>();
 if words.first().is_some_and(|w|matches!(*w,"a"|"an"|"the"|"some"|"which")){words.remove(0);}words.join(" ")
}
impl<'a> RelativeComposer<'a>{
 fn node(&self,id:u64)->Option<Value>{self.nodes.iter().find(|n|n["id"].as_u64()==Some(id)).cloned()}
 fn children(&self,id:u64)->Vec<Value>{self.nodes.iter().filter(|n|n["head"].as_u64()==Some(id)).cloned().collect()}
 fn span(&self,node:&Value)->Option<Value>{let a=node["byteSpan"][0].as_u64()?;let b=node["byteSpan"][1].as_u64()?;let exact=self.s.text.get(a as usize..b as usize)?;if a>=b||!exact.eq_ignore_ascii_case(node["surface"].as_str()?) {return None;}Some(json!([a,b]))}
 fn admit(&mut self,ids:&BTreeSet<u64>)->bool{ids.iter().all(|id|self.covered.insert(*id))}
 fn is_relative_marker(&self,node:&Value)->bool{
  node["partOfSpeech"]=="PRON"&&node["surface"].as_str().is_some_and(|v|matches!(v.to_ascii_lowercase().as_str(),"who"|"whom"|"which"|"that"))
 }
 fn class_constraint(&mut self,value:&Value,original:&str,span:&Value)->Option<()> {
  let normalized=class_surface(original);if normalized.is_empty(){return None;}
  // The lexical spelling of the class label may vary by article in the
  // retained propositions. Match only exact nominal text after removal of
  // an overt grammatical determiner; no synonym, type, or world fact is
  // invented. Multiple retained spellings remain ambiguous rather than
  // silently merging distinct ontology labels.
  let labels=self.s.knowledge.bases.iter().filter(|f|f.atom.predicate=="be"&&f.atom.arguments.len()==2&&f.valid.contains(self.s.time)).filter_map(|f|f.atom.arguments[1].as_str()).filter(|v|class_surface(v)==normalized).map(str::to_owned).collect::<BTreeSet<_>>();
  if labels.len()>1{return None;}
  let label=labels.into_iter().next().unwrap_or(normalized);
  let atom=Atom{predicate:"be".into(),arguments:vec![value.clone(),json!(label)],negative:false};if atom.validate(false).is_err(){return None;}
  if !self.classes.contains(&atom){self.class_evidence.push(json!({"atom":atom,"nominalSourceSpan":span,"originalNominal":original,"sourceClassConstraintPreserved":true}));self.classes.push(atom);}
  Some(())
 }
 fn nominal(&mut self,id:u64,slot:usize,d:usize,main:bool)->Option<RelativeTerm>{
  if d>8{return None;}let node=self.node(id)?;let children=self.children(id);
  let relative=children.iter().filter(|c|c["relation"]=="acl:relcl").filter_map(|c|c["id"].as_u64()).collect::<BTreeSet<_>>();
  let filtered=self.nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|v|!relative.contains(&v))).cloned().collect::<Vec<_>>();
  let (original,ids,span)=phrase(&filtered,id,&self.s.text)?;
  if !self.admit(&ids){return None;}
  let wh=main&&(interrogative_role(&node,&original,true)||children.iter().any(|c|c["relation"]=="det"&&c["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("which"))&&c["tag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("PronType=Rel"))));
  if !main&&interrogative_role(&node,&original,true){return None;}
  let nominal_class=node["partOfSpeech"]=="NOUN"&&(wh||!relative.is_empty());
  if !relative.is_empty()&&!matches!(node["partOfSpeech"].as_str(),Some("NOUN"|"PROPN")){return None;}
  // Do not reinterpret a proper name or arbitrary pronoun as a type.
  // Restrictive common nouns create a variable with a separate class
  // proposition; proper names keep their independently matched identity.
  let value=if wh{self.answer_count+=1;json!({"var":"answer"})}else if nominal_class{json!({"var":format!("relative_{}",span[0].as_u64()?)})}else{dialogue::open_frame_term(self.s,&original,slot,true).ok()?};
  if nominal_class{self.class_constraint(&value,&original,&span)?;if original.split_whitespace().next().is_some_and(|w|w.eq_ignore_ascii_case("the")){self.definite_descriptors.push(json!({"value":value,"sourceSpan":span,"originalNominal":original}));}}
  let term=RelativeTerm{value,span,tokens:ids};
  for child in relative{self.clause(child,Some(&term),d+1)?;}
  Some(term)
 }
 fn clause(&mut self,id:u64,antecedent:Option<&RelativeTerm>,d:usize)->Option<()>{
  if d>8||!self.active.insert(id)||self.clauses.len()>=8{return None;}
  let verb=self.node(id)?;if verb["partOfSpeech"]!="VERB"||antecedent.is_some()&&verb["relation"]!="acl:relcl"{return None;}
  let tag=verb["tag"].as_str().unwrap_or("");if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part"){return None;}
  let mut own=BTreeSet::from([id]);let mut left=None;let mut right=None;let mut negative=false;
  for child in self.children(id){let cid=child["id"].as_u64()?;let word=child["surface"].as_str()?.to_lowercase();match child["relation"].as_str()?{
   "nsubj" if left.is_none()=>left=Some(cid),"obj" if right.is_none()=>right=Some(cid),
   "aux" if matches!(word.as_str(),"do"|"does"|"did")=>{own.insert(cid);},
   "advmod"|"neg" if matches!(word.as_str(),"not"|"n't")&&!negative=>{negative=true;own.insert(cid);},
   "punct" if matches!(word.as_str(),"?"|"."|"!")=>{own.insert(cid);},
   _=>return None,
  }}
  if !self.admit(&own){return None;}
  let mut gaps=0usize;
  let mut resolve=|this:&mut Self,role:Option<u64>,slot:usize|->Option<RelativeTerm>{
   if let Some(cid)=role{let token=this.node(cid)?;if antecedent.is_some()&&this.is_relative_marker(&token){
    if !this.children(cid).is_empty(){return None;}let ids=BTreeSet::from([cid]);if !this.admit(&ids){return None;}
    let gap_span=this.span(&token)?;let anchor=antecedent?;gaps+=1;this.links.push(json!({"antecedentSourceSpan":anchor.span,"gapSourceSpan":gap_span,"relativePredicateSourceSpan":verb["byteSpan"],"gapGrammaticalRole":if slot==0{"subject"}else{"object"},"sharedTerm":anchor.value,"gapBasis":"overt grammatical relative pronoun"}));
    return Some(RelativeTerm{value:anchor.value.clone(),span:gap_span,tokens:ids});
   }return this.nominal(cid,slot,d+1,antecedent.is_none());}
   // A zero relative can omit its object pronoun, but only when the
   // dependency graph independently establishes a restrictive relative
   // clause and an overt subject. Missing subjects are never supplied.
   if slot==1&&left.is_some()&&antecedent.is_some(){let anchor=antecedent?;gaps+=1;this.links.push(json!({"antecedentSourceSpan":anchor.span,"relativePredicateSourceSpan":verb["byteSpan"],"gapGrammaticalRole":"object","sharedTerm":anchor.value,"gapBasis":"independently parsed object-gap restrictive clause"}));return Some(RelativeTerm{value:anchor.value.clone(),span:anchor.span.clone(),tokens:BTreeSet::new()});}None
  };
  let subject=resolve(self,left,0)?;let object=resolve(self,right,1)?;
  if antecedent.is_some()&&gaps!=1||antecedent.is_none()&&gaps!=0{return None;}
  own.extend(subject.tokens.iter());own.extend(object.tokens.iter());
  self.clauses.push(RelativeClause{subject,object,predicate_span:self.span(&verb)?,predicate_surface:verb["surface"].as_str()?.into(),negative,tokens:own});self.active.remove(&id);Some(())
 }
}
fn relative_conjunction(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 if correction_requested(s)||!s.text.trim_end().ends_with('?'){return Ok(vec![]);}
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};
 if !nodes.iter().any(|n|n["relation"]=="acl:relcl"){return Ok(vec![]);}
 let Some(root)=graph["root"].as_u64().or_else(||nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64()))else{return Ok(vec![]);};
 let mut composer=RelativeComposer{s,nodes,covered:BTreeSet::new(),active:BTreeSet::new(),clauses:vec![],classes:vec![],class_evidence:vec![],links:vec![],answer_count:0,definite_descriptors:vec![]};
 if composer.clause(root,None,0).is_none()||composer.clauses.len()<2||composer.links.is_empty()||composer.answer_count>1||nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!composer.covered.contains(&id))){return Ok(vec![]);}
 // The recursive construction appends child relations before their outer
 // clause. Conjunctive evaluation can use those selective constraints
 // first and propagate exact shared-variable bindings to the main query.
 let mut alternatives=vec![(composer.classes.clone(),vec![])];
 for clause in &composer.clauses{if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: restrictive relative clause composition".into());}
  let lexical=lex.verbs(model,&clause.predicate_surface,memory,cancel)?;if lexical.is_empty(){return Ok(vec![]);}let mut next=vec![];
  for (atoms,provenance) in alternatives{for witness in &lexical{
   let Some(lemma)=witness["lemma"].as_str()else{continue;};let atom=Atom{predicate:lemma.into(),arguments:vec![clause.subject.value.clone(),clause.object.value.clone()],negative:clause.negative};if atom.validate(false).is_err(){continue;}
   let mut a=atoms.clone();a.push(atom);let mut p=provenance.clone();p.push(json!({"completeSourceCoverage":true,"sourceTokensCovered":clause.tokens,"sourceRoles":{"subjectSpan":clause.subject.span,"objectSpan":clause.object.span,"predicateSpan":clause.predicate_span},"lexicalEvidence":witness}));next.push((a,p));if next.len()>64{return Ok(vec![]);}
  }}alternatives=next;
 }
 let result=alternatives.into_iter().map(|(atoms,provenance)|{let known=atoms.iter().all(|a|s.knowledge.bases.iter().any(|f|f.atom.predicate==a.predicate&&f.atom.arguments.len()==a.arguments.len()&&f.valid.contains(s.time)));json!({"meaning":{"act":"query","atoms":atoms,"composition":SCHEMA,"relativeConjunction":true,"questionProjection":if composer.answer_count==1{"answer"}else{"existential"},"definiteDescriptors":composer.definite_descriptors},"grammaticalRelativeBindings":composer.links,"nominalClassEvidence":composer.class_evidence,"sourceClauseEvidence":provenance,"sourceTokensCovered":composer.covered,"structureRank":rank,"knownPredicateInConversation":known,"completeSourceCoverage":true})}).collect::<Vec<_>>();
 if crate::cognition::engineering::resident_bytes(&json!(result))?.saturating_mul(2)>memory{return Ok(vec![]);}Ok(result)
}

/// Admit a source-covered restrictive reading before the legacy flat
/// nominal grammar can turn an embedded clause into an invented literal
/// entity label. Marker tokens merely trigger grammatical analysis; they
/// never authorize a reading or supply a predicate. Ordinary demonstrative
/// noun phrases still follow their original path when no relative exists.
pub(super) fn relative_query_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||!s.text.trim_end().ends_with('?'){return Ok(false);}
 let potential=s.text.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).skip(1).any(|w|matches!(w.to_ascii_lowercase().as_str(),"that"|"who"|"whom"|"which"));
 if !potential{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);use control_language_structure::embedded;
 let newly_loaded=if embedded::loaded(){0}else{embedded::RESIDENT_BYTES};
 let model=match embedded::model(memory){Ok(model)=>model,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let available=memory.saturating_sub(newly_loaded);let baseline=control_language_structure::analyze(model,&s.text,available,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,available/4,cancel)?;
 let mut lex=LexicalRecovery::new(available);let proposals=relative_candidates(s,model,&baseline,&lattice,available,cancel,&mut lex)?;
 relative_admission(s,model,&baseline,&lattice,available,cancel,proposals)
}
fn relative_candidates(s:&Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 let mut proposals=relative_conjunction(s,model,baseline,0,memory,cancel,lex)?;
 for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){proposals.extend(relative_conjunction(s,model,&row["graph"],i+1,memory,cancel,lex)?);}
 Ok(proposals)
}
fn relative_admission(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,available:u64,cancel:&AtomicBool,mut proposals:Vec<Value>)->Result<bool,String>{
 if proposals.is_empty(){return Ok(false);}
 proposals.sort_by_key(|r|r["structureRank"].as_u64().unwrap_or(u64::MAX));dialogue::coalesce_original_semantic_readings(&mut proposals);
 if let [candidate]=proposals.as_slice(){if structurally_admitted(candidate){
  s.meaning=candidate["meaning"].clone();s.meaning["openSourceAdmission"]=json!({"originalUtteranceSource":s.source,"completeSourceCoverage":true,"independentStructuralWitness":true,"uniqueInterpretableProposition":true,"relativeClausePrecedence":true,"externalEffectsAuthorized":false});
  s.interpretations=json!([{"meaning":s.meaning,"sourceOpenFrame":candidate,"ownerClarificationRequired":false,"externalEffectsAuthorized":false}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.restrictive-clause-composition",1,Some(true),Value::Null);return Ok(true);
 }}
 // The ordinary recovery and clarification path already preserves all
 // distinct compatible source interpretations. Reuse it for ambiguity.
 recover(s,model,baseline,lattice,available,cancel)
}

/// Reuse the exact relation and interrogative role of an independently
/// grounded prior question. The new mention must be a known conversation
/// entity; a new arbitrary topic is not silently treated as a referent.
/// Works for either subject or object replacement, not a list of predicates.
pub(super) fn elliptical_query(s:&mut Interaction)->Result<bool,String>{
    if conjunctive_ellipsis::begin(s)?{return Ok(true);}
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
fn structurally_admitted(p:&Value)->bool{
 if p["completeSourceCoverage"]!=true{return false;}
 // A coordinated interpretation is admissible only when every original
 // segment has a complete independent structural source frame.
 if let Some(clauses)=p["sourceClauseEvidence"].as_array(){
  return !clauses.is_empty()&&clauses.iter().all(|row|structurally_admitted(row.get("originalSourceFrame").unwrap_or(row)));
 }
 // Lexical role search alone can provide hypotheses, but an original
 // dependency graph with complete source-token coverage is a stronger
 // independent witness. No arbitrary rank cutoff or task vocabulary.
 let spans=&p["sourceRoles"];
 let exact_span=|span:&Value|span.as_array().is_some_and(|v|v.len()==2&&v[0].is_u64()&&v[1].is_u64());
 let passive=&p["meaning"]["openEventFrame"]["actualOriginalPassiveEventWitness"];
 let roles=if passive["actualOriginalPassiveRoleConstruction"]==true{
  exact_span(&spans["predicateSpan"])&&spans["predicateSpan"]==passive["actualOriginalPassivePredicate"]["byteSpan"]&&exact_span(&spans["objectSpan"])&&p["meaning"]["openEventFrame"]["roles"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|exact_span(&r["sourceSpan"]))&&rows.iter().any(|r|r["role"]=="object")&&(passive["actualUnexpressedAgentNotInvented"]!=true||rows.iter().all(|r|r["role"]!="subject")))
 }else if p["meaning"]["openEventFrame"]["retrieveAttributedEvent"]==true{
  exact_span(&spans["predicateSpan"])&&p["meaning"]["openEventFrame"]["roles"].as_array().is_some_and(|rows|rows.len()>=2&&rows.iter().all(|r|exact_span(&r["sourceSpan"])))
 }else{["subjectSpan","predicateSpan","objectSpan"].iter().all(|k|exact_span(&spans[*k]))};
 p["sourceTokensCovered"].as_array().is_some_and(|v|!v.is_empty())&&(p["lexicalEvidence"]["sourceAttestedVerb"]==true||p["lexicalEvidence"]["actualSourceAttestedCopularClass"]==true&&p["meaning"]["originalForeignClassEvidence"]["completeSourceCoverage"]==true&&p["lexicalEvidence"]["actualOriginalClassSemanticEvidence"]==p["meaning"]["originalForeignClassEvidence"])&&roles
}
/// Recover original whole-word lexical clauses independently of a
/// failed dependency lattice. The corpus-derived finite grammar supplies
/// exact source span roles, not a fictional repaired input string.
fn orthographic_recovery(s:&Interaction,model:&control_language_structure::StructureModel,baseline:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery,ask:bool)->Result<Vec<Value>,String>{
 let hypotheses=control_language_structure::orthographic_clause::decode(model,&s.text,baseline,memory,ask,cancel)?;let mut out=vec![];
 for proof in hypotheses{let graph=&proof["nativeRoleGraph"];let lexical=proof["semanticLemma"].as_str().unwrap_or("");let oblique=proof["obliqueLexicalStructures"].as_array().is_some_and(|a|!a.is_empty());
  let mut rows=if oblique{event_frame_mode(s,model,graph,20,memory,cancel,lex,ask,false)?}else{derive_with_mode(s,model,graph,20,memory,ask,cancel,lex)?};
  rows.retain(|r|r["lexicalEvidence"]["lemma"]==lexical);
  for mut r in rows{r["independentOrthographicSourceGrammar"]=proof.clone();r["sourceReadingNotDependentOnFailedDependencyLattice"]=json!(true);out.push(r);}
 }
 Ok(out)
}
pub(super) fn recover(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,memory:u64,cancel:&AtomicBool)->Result<bool,String>{recover_with_grant(s,model,baseline,lattice,memory,None,cancel)}
pub(super) fn recover_with_grant(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,memory:u64,grant:Option<&Value>,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||s.meaning.is_object()||!dialogue::original_grammar_permitted(s,&model.language){return Ok(false);}
 if !correction_requested(s){if let Some(grant)=grant{let meanings=dialogue::relative_source_meanings(s,model,baseline,lattice,grant,cancel)?;if !meanings.is_empty()&&typed_role_query::evaluate_readings(s,&meanings,&model.language,grant,cancel)?{return Ok(true);}}}
 if joint_reference::begin(s,model,baseline,lattice,memory,cancel)?{return Ok(true);}
 // The ordinary source interpreter must preserve every independently
 // observed passive argument; a binary proposal cannot consume it first.
 let multirole_passive=std::iter::once(baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).any(dialogue::native_multirole_passive_graph);
 if multirole_passive{let fallback=json!({"work":(baseline["tokens"].as_array().map(Vec::len).unwrap_or(0)as u64).saturating_mul(64),"memoryBytes":memory});let local=grant.unwrap_or(&fallback);if dialogue::scoped_predication_from_native_graphs(s,model,baseline,lattice,local,cancel)?{return Ok(true);}}
 let mut lex=LexicalRecovery::new(memory);let mut proposals=derive(s,model,baseline,0,memory,cancel,&mut lex)?;proposals.extend(event_frame(s,model,baseline,0,memory,cancel,&mut lex)?);proposals.extend(coordinated(s,model,baseline,0,memory,cancel,&mut lex)?);
 let mut relatives=relative_conjunction(s,model,baseline,0,memory,cancel,&mut lex)?;
 for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: open predicate recovery".into());}proposals.extend(derive(s,model,&row["graph"],i+1,memory,cancel,&mut lex)?);proposals.extend(event_frame(s,model,&row["graph"],i+1,memory,cancel,&mut lex)?);proposals.extend(coordinated(s,model,&row["graph"],i+1,memory,cancel,&mut lex)?);relatives.extend(relative_conjunction(s,model,&row["graph"],i+1,memory,cancel,&mut lex)?);}
 if !relatives.is_empty(){proposals=relatives;}
 if proposals.is_empty(){proposals.extend(contextual_event_attachment(s,model,baseline,0,memory,cancel,&mut lex)?);}
 if proposals.is_empty(){proposals.extend(recurrent_coordination::read(s,model,baseline,memory,cancel,&mut lex)?);}
 if proposals.is_empty(){proposals.extend(segment_coordination(s,model,baseline,memory,cancel,&mut lex)?);}
 let scoped_coordination=proposals.is_empty()&&std::iter::once(baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).any(dialogue::native_nominal_coordination_graph);
 if scoped_coordination{let fallback=json!({"work":(baseline["tokens"].as_array().map(Vec::len).unwrap_or(0)as u64).saturating_mul(64),"memoryBytes":memory});let local=grant.unwrap_or(&fallback);if dialogue::scoped_predication_from_native_graphs(s,model,baseline,lattice,local,cancel)?{return Ok(true);}}
 if proposals.is_empty(){proposals.extend(orthographic_recovery(s,model,baseline,memory,cancel,&mut lex,s.text.trim_end().ends_with('?'))?);}
 if proposals.is_empty()&&!scoped_coordination{let fallback=json!({"work":(baseline["tokens"].as_array().map(Vec::len).unwrap_or(0)as u64).saturating_mul(64),"memoryBytes":memory});let local=grant.unwrap_or(&fallback);if dialogue::scoped_predication_from_native_graphs(s,model,baseline,lattice,local,cancel)?{return Ok(true);}}
 if proposals.is_empty(){for g in std::iter::once(baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().filter(|r|r["actualCurrentIndependentlyQualifiedRoleSearch"]!=true).take(3).map(|r|&r["graph"])).chain(lattice["hypotheses"].as_array().into_iter().flatten().filter(|r|r["actualCurrentIndependentlyQualifiedRoleSearch"]==true).map(|r|&r["graph"])){proposals.extend(attach_independently_acquired_role_proposal(linear_role_recovery::candidates(s,model,g,memory,cancel,&mut lex,s.text.trim_end().ends_with('?'))?,g));}}
 if proposals.is_empty(){proposals.extend(lexical_role_search(s,model,baseline,s.text.trim_end().ends_with('?'),memory,cancel,&mut lex)?);}
 if proposals.is_empty()&&s.text.trim_end().ends_with('?')&&reference_suspension::offer(s,model,baseline,lattice,memory,cancel,&mut lex,None)?{return Ok(true);}
 // Independent structural alternatives share the same source identity,
 // so report reuse separately from the semantic proposition.
 for row in &mut proposals{row["lexicalRecoveryWork"]=json!({"sourceSearches":lex.source_searches,"reusedSearches":lex.reused_searches,"boundedMemoEstimatedBytes":lex.memo_bytes});}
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
 remove_passive_category_inversions(&mut proposals);
 // The same complete proposition may be reached by several structural
 // alternatives; retain its strongest (earliest) source interpretation.
 if correction_requested(s){proposals.retain(|p|p["meaning"]["supersedesFact"].is_string()||p["meaning"]["eventCorrection"].is_object());}
 proposals.sort_by_key(|r|r["structureRank"].as_u64().unwrap_or(u64::MAX));dialogue::coalesce_original_semantic_readings(&mut proposals);
 if proposals.is_empty(){
  // Earlier flat alternatives may all have been rejected by exact source
  // scope/correction validation only AFTER the initial scoped fallback.
  // Do not discard the complete original meaning at that boundary.
  if !scoped_coordination&&!multirole_passive{let fallback=json!({"work":(baseline["tokens"].as_array().map(Vec::len).unwrap_or(0)as u64).saturating_mul(64),"memoryBytes":memory});let local=grant.unwrap_or(&fallback);if dialogue::scoped_predication_from_native_graphs(s,model,baseline,lattice,local,cancel)?{return Ok(true);}}
  if s.text.trim_end().ends_with('?')&&typed_role_query::interpret(s,model,baseline,lattice,memory,grant,cancel,&mut lex)?{return Ok(true);}return Ok(false);
 }
 // A complete, unique source-covered utterance is an ordinary attributed
 // owner statement or read-only question. Do not turn every understood
 // new predicate into an intrusive confirmation. Genuine ambiguity,
 // corrections and weak lexical-only role candidates remain reviewable.
 if let [candidate]=proposals.as_slice(){
  let act=candidate["meaning"]["act"].as_str().unwrap_or("");
  if structurally_admitted(candidate)&&matches!(act,"assert"|"query")&&(!correction_requested(s)||candidate["meaning"]["eventCorrection"].is_object())&&
     candidate["meaning"]["supersedesFact"].is_null(){
    s.meaning=candidate["meaning"].clone();
    if act=="assert"{s.meaning["openOriginalText"]=json!(s.text);}
    s.meaning["openSourceAdmission"]=json!({"originalUtteranceSource":s.source,"completeSourceCoverage":true,
       "independentStructuralWitness":true,"uniqueInterpretableProposition":true,"ownerStatementAttributed":act=="assert","externalEffectsAuthorized":false});
    s.interpretations=json!([{"meaning":s.meaning,"sourceOpenFrame":candidate,"ownerClarificationRequired":false,"externalEffectsAuthorized":false}]);
    s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();
    experience(s,"language.open-source-structural-admission",1,Some(true),Value::Null);return Ok(true);
  }
 }
 // Read-only conjunctions assembled from uniquely covered source clauses
 // need not ask a redundant confirmation once all predicates are already
 // present in the conversation. Distinct interpretations remain reviewable.
 let mut conditional_meaning_cases=Value::Null;
 let complete_competing_readings=proposals.len()>1&&proposals.iter().all(|p|structurally_admitted(p)&&p["meaning"]["act"]=="query"&&p["unresolvedReference"].is_null());
 if complete_competing_readings{
  if let Some(grant)=grant{let mut local=grant.clone();local["memoryBytes"]=json!(grant["memoryBytes"].as_u64().unwrap_or(memory).min(memory));if let Some(mut assessment)=semantic_choice::assess_open_structural(s,&proposals,&local,cancel)?{if assessment["invariantAnswerDelivered"]==true{return Ok(true);}conditional_meaning_cases=std::mem::take(&mut assessment);}}
 }
 let unique_coordinated=proposals.len()==1&&(proposals[0]["meaning"]["coordination"]=="conjunction"||proposals[0]["meaning"]["relativeConjunction"]==true)&&proposals[0]["completeSourceCoverage"]==true;
 let known=proposals.iter().filter(|p|p["knownPredicateInConversation"]==true&&(p["structureRank"]==0||unique_coordinated||p["sourceQuestionRoleVerified"]==true)).cloned().collect::<Vec<_>>();
 if !(complete_competing_readings&&grant.is_some())&&known.len()==1&&proposals.iter().filter(|p|p["knownPredicateInConversation"]==true).count()==1&&known[0]["meaning"]["act"]=="query"{
  s.meaning=known[0]["meaning"].clone();s.interpretations=json!([{"meaning":s.meaning,"sourceOpenFrame":known[0],"ownerReviewedPriorPredicate":true,"externalEffectsAuthorized":false}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;return Ok(true);
 }
 let rows=proposals.iter().map(|p|{let a=&p["meaning"]["atoms"][0];let arg=|v:&Value|if v.is_object(){"?".to_owned()}else{v.as_str().unwrap_or("").to_owned()};let show=|a:&Value|format!("{} — {}{} — {}",arg(&a["arguments"][0]),if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or(""),arg(&a["arguments"][1]));let label=if let Some(roles)=p["meaning"]["openEventFrame"]["roles"].as_array(){let frame=&p["meaning"]["openEventFrame"];format!("{}: {}",frame["predicate"].as_str().unwrap_or("event"),roles.iter().map(|r|format!("{} = {}",r["role"].as_str().unwrap_or(""),arg(&r["value"]))).collect::<Vec<_>>().join("; "))}else if p["meaning"]["openCorrectionPrior"].is_object(){format!("Replace {} with {}",show(&p["meaning"]["openCorrectionPrior"]),show(a))}else{p["meaning"]["atoms"].as_array().into_iter().flatten().map(show).collect::<Vec<_>>().join(" AND ")};json!({"label":label,"candidate":p})}).collect::<Vec<_>>();
 let body=json!({"schema":SCHEMA,"source":s.source,"text":s.text,"textSha256":asterion_store::persistence::hash(s.text.as_bytes()),"modelRevision":model.revision,"actualOwnerLanguageModelRevision":s.model["revision"],"actualWholeOriginalForGraphInduction":s.source_text_origin_offset==0&&s.objective_analysis_authorized,"choices":rows});let pin=digest("control.open-dialogue-pending",&body)?;
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[PENDING]=json!({"body":body,"digest":pin});
 let mut response=String::from("Did I understand the relationship correctly?");for (i,row) in rows.iter().enumerate(){response.push_str(&format!("\n{}. {}",i+1,row["label"].as_str().unwrap_or("")));}
 s.responses.clear();s.response_meanings.clear();s.response_index=0;s.answers=json!({"status":"open-dialogue-clarification","options":rows.iter().map(|r|r["label"].clone()).collect::<Vec<_>>(),"meaningEstablished":false,"externalEffectsAuthorized":false});if conditional_meaning_cases.is_object(){let mut cases=Vec::new();for c in conditional_meaning_cases["conditionalCases"].as_array().into_iter().flatten(){if let Some(row)=rows.iter().find(|r|digest("control.acquired-choice-meaning",&r["candidate"]["meaning"]).ok().as_deref()==c["meaningDigest"].as_str()){if let(Some(label),Some(content))=(row["label"].as_str(),c["content"].as_str()){cases.push(format!("{label} — {content}"));}}}if !cases.is_empty(){response=format!("The evidence gives different possible results:\n{}\n\n{response}",cases.join("\n"));s.answers["actualConditionalMeaningProofs"]=conditional_meaning_cases;}}s.responses.push(json!({"text":response}));reject(s,"open-dialogue-clarification",json!({"originalMeaningPreserved":true,"externalEffectsAuthorized":false}));Ok(true)
}
/// Native candidate portfolio from this exact disposable original parse.
/// Lexical selection is not allowed to choose one of several different
/// role readings unless all remaining independently compatible readings
/// actually agree. Preserve the complete portfolio or return no scope.
pub(super) fn frontier_complete_original_readings(s:&Interaction)->Result<Option<Vec<Value>>,String>{
 let pending=&s.discourse[PENDING];let body=&pending["body"];if body["schema"]!=SCHEMA||body["source"]!=s.source||body["text"]!=s.text||body["textSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||body["modelRevision"]!=control_language_structure::embedded::MODEL_REVISION||pending["digest"]!=digest("control.open-dialogue-pending",body)?{return Ok(None);}
 let Some(rows)=body["choices"].as_array()else{return Ok(None);};if rows.is_empty(){return Ok(None);}let mut candidates=Vec::new();for row in rows{let r=&row["candidate"];if !structurally_admitted(r)||r["meaning"]["act"]!="query"||!super::compound::is_read_only(&r["meaning"])||r["unresolvedReference"].is_object()||r["unresolvedReferences"].as_array().is_some_and(|v|!v.is_empty())||!r["meaning"]["supersedesFact"].is_null()||!r["meaning"]["supersedesFacts"].is_null(){return Ok(None);}candidates.push(json!({"meaning":r["meaning"],"sourceOpenFrame":r,"actualCompleteIndependentOriginalSourceReading":true,"externalEffectsAuthorized":false}));}Ok(Some(candidates))
}

pub(super) fn choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let Some(record)=s.discourse.get(PENDING).cloned()else{return Ok(false);};let body=&record["body"];
 let rows=body["choices"].as_array().ok_or("E_EVIDENCE: original open dialogue alternatives")?;let labels=rows.iter().map(|p|p["label"].clone()).collect::<Vec<_>>();
 let yes=rows.len()==1&&s.text.trim().trim_end_matches(['.','!']).eq_ignore_ascii_case("yes");let Some(i)=(if yes{Some(0)}else{dialogue::select_option(&s.text,&labels)})else{clear(s);return Ok(false);};
 if record["digest"]!=digest("control.open-dialogue-pending",body)?||body["schema"]!=SCHEMA||body["modelRevision"]!=control_language_structure::embedded::MODEL_REVISION||body["textSha256"]!=asterion_store::persistence::hash(body["text"].as_str().unwrap_or("").as_bytes())||!body["source"].as_str().is_some_and(registered_utterance){return Err("E_EVIDENCE: open dialogue source changed".into());}
 let row=&rows[i]["candidate"];
 if let Some(event)=row["meaning"]["eventCorrection"]["event"].as_str(){
  let current=prior_event_revision(s,row["meaning"]["openEventFrame"]["predicate"].as_str().unwrap_or(""),row["meaning"]["openEventFrame"]["roles"].as_array().ok_or("E_EVIDENCE: restored event roles")?);
  if current.as_ref()!=Some(&row["meaning"]["eventCorrection"])||event.is_empty(){clear(s);reject(s,"open-correction-source-changed",json!({"originalKept":true}));return Ok(true);}
 }
 if let Some(prior)=row["meaning"]["supersedesFact"].as_str(){if !s.knowledge.bases.iter().any(|f|f.id==prior&&json!(f.atom)==row["meaning"]["openCorrectionPrior"]){clear(s);reject(s,"open-correction-source-changed",json!({"originalKept":true}));return Ok(true);}}
 s.meaning=row["meaning"].clone();s.meaning["openOriginalText"]=body["text"].clone();s.meaning["clarifiedBy"]=json!({"source":body["source"],"referenceSources":[body["source"],s.source],"originalTextSha256":body["textSha256"],"schema":SCHEMA});
 s.interpretations=json!([{"meaning":s.meaning,"sourceOpenFrame":row,"ownerConfirmed":true}]);s.pending=None;s.phase="interpret".into();s.answers=Value::Null;s.blocker=Value::Null;
 // Owner selection remains usable even if the transferable graph cannot
 // yet be independently reopened within this grant. Retain its exact
 // original acquisition source for deferred work instead of making a
 // canonical vocabulary rule or replacing the current answer.
 if let Some(source)=source_induction::selected_source(s,body,&rows[i])?{joint_meaning::remember_open_graph(s,source,grant,c)?;}
 clear(s);Ok(true)
}
pub(super) fn reply(s:&Interaction)->Option<String>{
 if s.meaning["actualFactorizedJointDiscourse"].is_object()&&s.meaning["actualFactorizedJointDiscourse"]["actualDistinctQueryOccurrenceVariables"].as_array().is_some_and(|v|v.len()>1){return None;}
 if s.meaning["groundedDiscourseReferences"].is_array()&&s.answers["closureComplete"]==true&&s.answers["status"]=="unknown"{return Some("I know which earlier reference you mean, but I cannot establish the requested relationship.".into());}
 if s.meaning["composition"]!=SCHEMA||s.answers["closureComplete"]!=true||!s.answers["conflicts"].as_array().is_some_and(Vec::is_empty){return None;}
 let status=s.answers["status"].as_str()?;
 if s.meaning["act"]=="assert"&&status=="supported"{return s.meaning["openOriginalText"].as_str().map(|text|format!("Understood. {text}"));}
 if s.meaning["act"]!="query"{return None;}
 if s.meaning["relativeConjunction"]==true{
  if status=="unknown"{return Some("I could not establish a matching chain of relationships from the information available.".into());}
  if status!="supported"{return None;}
  let mut values=BTreeSet::new();for row in s.answers["solutions"].as_array()?{if let Some(v)=row["bindings"]["answer"].as_str(){values.insert(v.to_owned());}}
  let definite=s.meaning["definiteDescriptors"].as_array().is_some_and(|v|!v.is_empty());
  let qualifier=if definite{" These are supported matches; the definite reference has not been independently proven unique."}else{" This follows from the reported relationships."};
  return if s.meaning["questionProjection"]=="answer"{if values.is_empty(){None}else{let text=values.into_iter().collect::<Vec<_>>().join(", ");let mut letters=text.chars();Some(format!("{}{}.{}",letters.next()?.to_uppercase(),letters.as_str(),qualifier))}}else{Some(format!("The reported relationships support a matching chain.{qualifier}"))};
 }
 if status=="refuted"{return Some("No, that conflicts with the information I have.".into());}
 if s.meaning["openEventFrame"]["retrieveAttributedEvent"]==true{
  if status=="unknown"{return Some("I don't have a matching reported event in our conversation.".into());}
  if status!="supported"{return None;}
  let mut statements=BTreeSet::new();for row in s.answers["solutions"].as_array()?{if let Some(source)=row["bindings"]["answer"].as_str(){statements.insert(source.to_owned());}}
  if statements.is_empty(){return None;}
  return Some(format!("You told me: {}",statements.into_iter().collect::<Vec<_>>().join(" ")));
 }
 if status=="unknown"{return Some("I could not establish that relationship from the information available.".into());}
 if status!="supported"{return None;}
 let mut values=BTreeSet::new();for row in s.answers["solutions"].as_array()?{if let Some(v)=row["bindings"]["answer"].as_str(){values.insert(v.to_owned());}}
 if values.is_empty(){return Some("Yes, based on the information you gave me.".into());}
 let text=values.into_iter().collect::<Vec<_>>().join(", ");let mut letters=text.chars();Some(format!("{}{}.",letters.next()?.to_uppercase(),letters.as_str()))
}

#[path="open_dialogue/conditional_learning.rs"] mod conditional_learning;
#[path="open_dialogue/quantified_learning.rs"] mod quantified_learning;
pub(super) fn quantified_query_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{quantified_learning::query_finish(s,grant,cancel)}
pub(super) fn evaluate_quantified_scopes(knowledge:&ReasonState,readings:&Value,time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{quantified_learning::evaluate_scopes(knowledge,readings,time,checkpoint,grant,cancel)}
pub(super) fn normalized_quantified_source_scope(row:&Value)->Result<Value,String>{quantified_learning::normalized_source_scope(row)}
pub(super) fn quantified_support_status(operator:&str,outer_negative:bool,arbitrary_binder_proof:bool,has_affirmative:bool,has_contrary:bool,conflict:bool)->Option<&'static str>{quantified_learning::quantified_support_status(operator,outer_negative,arbitrary_binder_proof,has_affirmative,has_contrary,conflict)}
/// Parse independent question scopes from exact original spans. A native
/// quantified question never suppresses a separate ordinary question or
/// shares its bound variables with the adjacent sentence.
pub(super) fn scoped_query_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let text=s.text.as_str();let mut spans=vec![];let mut pos=0usize;
 for(i,c)in text.char_indices(){if c!='?'{continue;}let end=i+1;if text.get(end..).and_then(|v|v.chars().next()).is_some_and(|v|!v.is_whitespace()){continue;}
  let raw=text.get(pos..end).unwrap_or_default();let start=pos+raw.len()-raw.trim_start().len();spans.push((start,end));pos=end;if spans.len()>8{return Ok(false);}
 }
 if spans.len()>1&&text.get(pos..).is_some_and(|v|v.trim().is_empty()){
  let mut clauses=vec![];let mut scoped=0usize;
  for(start,end)in &spans{
   let raw=s.text.get(*start..*end).unwrap_or_default();let mut child=s.clone();child.text=raw.into();child.meaning=Value::Null;child.responses.clear();child.interpretations=Value::Null;
   if quantified_learning::query_first(&mut child,grant,cancel)?||conditional_learning::query_first(&mut child,grant,cancel)?{
    if child.phase!="interpret"||child.meaning["act"]!="scoped-quantified-query"{return Ok(false);}
    scoped+=1;
   }else if let Some(atoms)=dialogue::plain_query_atoms(&child){
    child.meaning=json!({"act":"query","atoms":atoms,"composition":"relational-discourse/1"});
   }else{return Ok(false);}
   clauses.push(json!({"startByte":start,"endByte":end,"text":raw,"state":"understood","verifiedSingleMeaning":true,"interpretations":[{"meaning":child.meaning,"originalScopeAcquisition":child.interpretations,"originalUtteranceSource":s.source}]}));
  }
  if scoped==0{return Ok(false);}
  let boundaries=spans.windows(2).map(|p|json!({"startByte":p[0].1,"endByte":p[1].0,"text":text.get(p[0].1..p[1].0).unwrap_or_default()})).collect::<Vec<_>>();
  let receipt=json!({"schema":"asterion.control.compound-language/1","originalSurfacePreserved":true,"complete":true,"fullyUnderstood":true,"clauses":clauses,"boundaries":boundaries,"independentClauseScopes":true,"crossClauseVariableBindingAssumed":false});
  compound::begin(s,&json!({"compoundInterpretation":receipt}))?;return Ok(true);
 }
 if quantified_learning::query_first(s,grant,cancel)?{return Ok(true);}
 conditional_learning::query_first(s,grant,cancel)
}
pub(super) fn rule_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if quantified_learning::begin(s,grant,cancel)?{return Ok(true);}
 conditional_learning::begin(s,grant,cancel)
}

#[path="open_dialogue/conjunctive_ellipsis.rs"] mod conjunctive_ellipsis;

#[path="open_dialogue/propositional_scope.rs"] mod propositional_scope;
pub(super) fn scope_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{propositional_scope::begin(s,grant,cancel)}
pub(super) fn scope_reply(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{propositional_scope::reply(s,grant,cancel)}

pub(super) fn render_scoped_atom(s:&Interaction,atom:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{propositional_scope::render_content(s,atom,grant,cancel,0)}

/// Competing structural scope readings share the same immutable original
/// dependency lattice and lexical recovery bank. A relative clause and a
/// finite attributed proposition may use the same connective; independently
/// valid conflicting readings are surfaced rather than winning by route order.
/// Force a question arm only from the actual original interrogative
/// coordination witness (each arm independently carries a WH slot).
/// Shared surface punctuation does not turn two answer sets into one
/// contradictory conjunction or a common variable binding.
/// The parent source has already independently established that this
/// exact source span is interrogative. A child parser can lose that force
/// when it sees a fragment without the original terminal punctuation.
/// Transfer only the original marker's grammatical category and force at
/// the identical byte occurrence; do not invent a participant or role.
pub(super) fn inherited_question_force(s:&Interaction)->bool{
 let proof=&s.discourse["actualInheritedSourceInterrogativeForce"];
 proof["actualIndependentQuestionForceFromExactParent"]==true&&proof["actualOriginalParentSource"]==s.source&&proof["actualOriginalAbsoluteChildOffset"]==s.source_text_origin_offset&&proof["actualExactOriginalChildSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&proof["externalEffectsAuthorized"]==false
}
pub(super) fn inherited_question_marker_projection(s:&Interaction,g:&Value)->Option<Value>{
 if !inherited_question_force(s){return None;}let proof=&s.discourse["actualInheritedSourceInterrogativeForce"];
 let original=&proof["actualOriginalArmInterrogativeToken"];let span=&proof["actualOriginalLocalMarkerSpan"];
 let a=usize::try_from(span[0].as_u64()?).ok()?;let z=usize::try_from(span[1].as_u64()?).ok()?;
 if s.text.get(a..z)?!=original["originalText"].as_str()?||original["partOfSpeech"]!="PRON"{return None;}
 let raw_tag=original["observedStructuralTag"].as_str()?;
 if !raw_tag.contains("PronType=Int")&&!raw_tag.contains("PronType=Rel"){return None;}
 let mut projected=g.clone();let tokens=projected["tokens"].as_array_mut()?;
 let matches=tokens.iter().enumerate().filter(|(_,r)|r["byteSpan"]==*span&&r["surface"]==original["originalText"]&&r["relation"]==original["dependentRole"]).map(|(i,_)|i).collect::<Vec<_>>();
 let [i]=matches.as_slice()else{return None;};let prior=tokens[*i].clone();tokens[*i]["partOfSpeech"]=json!("PRON");
 tokens[*i]["tag"]=json!(raw_tag.replace("PronType=Rel","PronType=Int"));
 projected["actualOriginalInheritedQuestionMarkerProjection"]=json!({"actualExactOriginalParentMarker":original,"actualOriginalChildStructuralAlternative":prior,"actualExactChildMarkerSpan":span,"actualOriginalSyntacticRoleNotChanged":true,"actualNoSourceBytesOrWorldFactsAdded":true});
 Some(projected)
}
pub(super) fn independent_question_arm(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !dialogue::original_grammar_permitted(s,"en"){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut lex=LexicalRecovery::new(memory);let mut rows=vec![];
 for (rank,g) in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
  if let Some(projected)=inherited_question_marker_projection(s,g){let mut acquired=derive_with_mode(s,model,&projected,rank,memory,true,cancel,&mut lex)?;for row in &mut acquired{row["actualOriginalInheritedQuestionMarkerProjection"]=projected["actualOriginalInheritedQuestionMarkerProjection"].clone();}rows.extend(acquired);}
  rows.extend(derive_with_mode(s,model,g,rank,memory,true,cancel,&mut lex)?);
 }
 if rows.is_empty(){rows.extend(orthographic_recovery(s,model,&graph,memory,cancel,&mut lex,true)?);}
 if rows.is_empty(){for g in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().filter(|r|r["actualCurrentIndependentlyQualifiedRoleSearch"]!=true).take(3).map(|r|&r["graph"])).chain(lattice["hypotheses"].as_array().into_iter().flatten().filter(|r|r["actualCurrentIndependentlyQualifiedRoleSearch"]==true).map(|r|&r["graph"])){rows.extend(attach_independently_acquired_role_proposal(linear_role_recovery::candidates(s,model,g,memory,cancel,&mut lex,true)?,g));}}
 rows.retain(|r|structurally_admitted(r)&&r["meaning"]["atoms"].as_array().is_some_and(|v|v.len()==1&&v[0]["arguments"].as_array().is_some_and(|args|args.iter().filter(|a|a["var"]=="answer").count()==1)));dialogue::coalesce_original_semantic_readings(&mut rows);
 if rows.len()>1{let known=rows.iter().filter(|r|r["knownPredicateInConversation"]==true).cloned().collect::<Vec<_>>();if known.len()==1{rows=known;}}
 if rows.is_empty(){if typed_role_query::interpret(s,model,&graph,&lattice,memory,Some(grant),cancel,&mut lex)?{s.meaning["independentCoordinatedQuestionArm"]=json!(true);return Ok(true);}}let [r]=rows.as_slice()else{return Ok(false);};s.meaning=r["meaning"].clone();s.meaning["independentCoordinatedQuestionArm"]=json!(true);s.meaning["openSourceAdmission"]=json!({"originalUtteranceSource":s.source,"completeSourceCoverage":true,"independentStructuralWitness":true,"uniqueInterpretableProposition":true,"separateAnswerVariableScope":true,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"sourceOpenFrame":r,"questionForceInheritedFromOriginalCoordination":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();Ok(true)
}
pub(super) fn structural_priority(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 let scoped=s.text.split_whitespace().any(|w|w.eq_ignore_ascii_case("that"));
 let relative=s.text.trim_end().ends_with('?')&&s.text.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).skip(1).any(|w|matches!(w.to_ascii_lowercase().as_str(),"that"|"who"|"whom"|"which"));
 let shaped=role_shapes::plausible(&s.text);
 if !scoped&&!relative&&!shaped{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);use control_language_structure::embedded;
 let newly_loaded=if embedded::loaded(){0}else{embedded::RESIDENT_BYTES};
 let model=match embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let available=memory.saturating_sub(newly_loaded);
 let baseline=control_language_structure::analyze(model,&s.text,available,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,available/4,cancel)?;
 let mut lex=LexicalRecovery::new(available);
 let scopes=if scoped{propositional_scope::candidates(s,model,&baseline,&lattice,available,cancel,&mut lex)?}else{vec![]};
 let relatives=if relative{relative_candidates(s,model,&baseline,&lattice,available,cancel,&mut lex)?}else{vec![]};
 let shapes=if shaped{role_shapes::candidates(s,model,&baseline,&lattice,available,cancel,&mut lex)?}else{vec![]};
 let readings=usize::from(!scopes.is_empty())+usize::from(!relatives.is_empty())+usize::from(!shapes.is_empty());
 if readings>1{
  reject(s,"structural-scope-ambiguity",json!({"propositionalReadings":scopes.len(),"relativeReadings":relatives.len(),"roleShapeReadings":shapes.len(),"originalUtterancePreserved":true}));return Ok(true);
 }
 if !scopes.is_empty(){return propositional_scope::admit(s,scopes);}
 if !shapes.is_empty(){return role_shapes::admit(s,shapes);}
 relative_admission(s,model,&baseline,&lattice,available,cancel,relatives)
}

#[path="open_dialogue/role_shapes.rs"] mod role_shapes;
#[path="open_dialogue/linear_role_recovery.rs"] mod linear_role_recovery;
#[path="open_dialogue/typed_role_query.rs"] mod typed_role_query;
pub(super) fn advance_typed_source_query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{typed_role_query::advance(s,grant,cancel)}
pub(super) fn reassess_typed_source_query(s:&mut Interaction,record:&Value,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{typed_role_query::reassess(s,record,checkpoint,grant,c)}
pub(super) fn resume_typed_source_query(s:&mut Interaction,record:&Value,language:&str,explain:bool,witness:&Value)->Result<bool,String>{typed_role_query::resume(s,record,language,explain,witness)}
pub(super) fn typed_source_readings(s:&mut Interaction,meanings:&[Value],language:&str,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{typed_role_query::evaluate_readings(s,meanings,language,grant,cancel)}

#[path="open_dialogue/reference_suspension.rs"] mod reference_suspension;
pub(super) use reference_suspension::revalidate as revalidate_source_reference;

pub(super) use reference_suspension::finish_answer_invariance as finish_ambiguous_source_reference;

pub(super) use reference_suspension::from_symbolic as preserve_symbolic_question_readings;

pub(crate) use reference_suspension::narrow_after_observation as narrow_source_inquiry;

#[path="open_dialogue/recurrent_coordination.rs"] mod recurrent_coordination;

/// Shared open relation decoding for an interrogative complement. The graph
/// keeps original utterance byte spans; the matrix speech-act operator, not
/// a synthetic question mark or rewritten sentence, supplies the question.
/// Parse correction content with current live discourse but without
/// installing a fact. The caller owns correction force and target revision.
pub(super) fn repair_reading(s:&Interaction,text:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let Some(offset)=dialogue::exact_source_slice_offset(s,text)else{return Ok(None);};let mut temp=s.clone();temp.source_text_origin_offset=s.source_text_origin_offset.checked_add(offset).ok_or("E_INTEGRITY: original native repair source offset")?;temp.text=text.into();temp.meaning=Value::Null;temp.language="en".into();temp.pending=None;let g=control_language_structure::analyze(model,text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,text,6,8,memory/4,cancel)?;
 let mut lex=LexicalRecovery::new(memory);let mut rows=vec![];for(rank,g)in std::iter::once(&g).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){rows.extend(derive_with_mode(&temp,model,g,rank,memory,false,cancel,&mut lex)?);rows.extend(coordinated(&temp,model,g,rank,memory,cancel,&mut lex)?);}
 if rows.is_empty(){rows.extend(orthographic_recovery(&temp,model,&g,memory,cancel,&mut lex,false)?);}
 if rows.is_empty(){for g in std::iter::once(&g).chain(lattice["hypotheses"].as_array().into_iter().flatten().filter(|r|r["actualCurrentIndependentlyQualifiedRoleSearch"]!=true).take(3).map(|r|&r["graph"])).chain(lattice["hypotheses"].as_array().into_iter().flatten().filter(|r|r["actualCurrentIndependentlyQualifiedRoleSearch"]==true).map(|r|&r["graph"])){rows.extend(attach_independently_acquired_role_proposal(linear_role_recovery::candidates(&temp,model,g,memory,cancel,&mut lex,false)?,g));}}
 rows.retain(|r|structurally_admitted(r)&&r["meaning"]["act"]=="assert"&&r["meaning"]["supersedesFact"].is_null());dialogue::coalesce_original_semantic_readings(&mut rows);
 if let [r]=rows.as_slice(){let mut meaning=r["meaning"].clone();rebase_repair_roles(s,text,offset,&mut meaning)?;return Ok(Some(json!({"meaning":meaning,"sourceEvidence":r,"completeCorrectionContentCoverage":true})));}
 if rows.is_empty(){if let Ok(mut m)=dialogue::compose(&temp,text,0){if m["act"]=="assert"&&m["supersedesFact"].is_null(){rebase_repair_roles(s,text,offset,&mut m)?;return Ok(Some(json!({"meaning":m,"sourceEvidence":{"nativeGrammarSourceReplay":true,"completeSourceCoverage":true},"completeCorrectionContentCoverage":true})));}}}
 Ok(None)
}
/// Child structural readings preserve immutable original absolute
/// reference receipt identities. Only the displayed local role spans
/// are projected into their exact borrowed parent source coordinates.
fn rebase_repair_roles(s:&Interaction,text:&str,offset:u64,meaning:&mut Value)->Result<(),String>{
 let rebase=|span:&mut Value|->Result<(),String>{if span.is_null(){return Ok(());}let(a,b)=span[0].as_u64().zip(span[1].as_u64()).ok_or("E_INTEGRITY: native original child role span")?;let literal=text.get(a as usize..b as usize).ok_or("E_INTEGRITY: native original child role text")?;let(x,y)=offset.checked_add(a).zip(offset.checked_add(b)).ok_or("E_INTEGRITY: native original parent role span")?;if s.text.get(x as usize..y as usize)!=Some(literal){return Err("E_INTEGRITY: native original parent role text changed".into());}*span=json!([x,y]);Ok(())};
 for row in meaning["sourceRoleParticipants"].as_array_mut().into_iter().flatten(){if row["actualOriginalRoleSpanAbsolute"]!=true{rebase(&mut row["originalSourceSpan"])?;for marker in row["sourcePossessiveMarkers"].as_array_mut().into_iter().flatten(){rebase(&mut marker["sourceSpan"])?;}}}
 for row in meaning["sourcePragmaticRoleReferences"].as_array_mut().into_iter().flatten(){row["actualOriginalChildLocalMentionSpan"]=row["originalMentionSpan"].clone();rebase(&mut row["originalMentionSpan"])?;}
 Ok(())
}
/// Independent lexical/role reading of the proposition embedded under an
/// actual grammatical modal. The modal token and external assertion force
/// are accounted by the caller, never silently dropped as an ordinary fact.
pub(super) fn modal_content_candidates(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,ask:bool,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut lex=LexicalRecovery::new(memory);let mut rows=derive_with_mode(s,model,graph,rank,memory,ask,cancel,&mut lex)?;
 if rows.is_empty(){rows.extend(event_frame_mode(s,model,graph,rank,memory,cancel,&mut lex,ask,false)?);}
 rows.retain(structurally_admitted);dialogue::coalesce_original_semantic_readings(&mut rows);Ok(rows)
}
pub(super) fn embedded_question_candidates(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut lexical=LexicalRecovery::new(memory);
 let mut rows=derive_with_mode(s,model,graph,rank,memory,true,cancel,&mut lexical)?;
 rows.retain(|p|structurally_admitted(p)&&p["meaning"]["act"]=="query"&&p["meaning"]["supersedesFact"].is_null());
 dialogue::coalesce_original_semantic_readings(&mut rows);Ok(rows)
}

/// Read an exact projected event-description clause without asserting its
/// occurrence or flattening its temporal role. The caller supplies source
/// relation scope; ordinary event syntax and original lexical evidence are
/// shared with the existing open native role decoder.
pub(super) fn event_description_candidates(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut lexical=LexicalRecovery::new(memory);let mut rows=event_frame_mode(s,model,graph,rank,memory,cancel,&mut lexical,false,true)?;
 rows.retain(|r|r["completeSourceCoverage"]==true&&r["lexicalEvidence"]["sourceAttestedVerb"]==true&&r["meaning"]["openEventFrame"]["roles"].as_array().is_some_and(|v|!v.is_empty()));
 Ok(rows)
}

pub(super) fn composed_quantifier_readings(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{quantified_learning::composed_readings(s,model,graph,rank,memory,cancel)}

#[path="open_dialogue/joint_reference.rs"] mod joint_reference;
pub(super) fn advance_joint_reference(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{joint_reference::advance(s,grant,c)}
pub(super) fn choose_joint_reference(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{joint_reference::choose(s,grant,c)}
pub(super) fn begin_foreign_joint_reference(s:&mut Interaction,languages:&[String],explicit:bool,evidence:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{joint_reference::begin_foreign(s,languages,explicit,evidence,grant,c)}
#[path="open_dialogue/factorized_answer.rs"] mod factorized_answer;
pub(super) fn factorized_answer(s:&mut Interaction,grant:&Value,time:Option<i64>,cancel:&AtomicBool)->Result<bool,String>{factorized_answer::answer(s,grant,time,cancel)}
#[path="open_dialogue/mixed_stream.rs"] mod mixed_stream;
pub(super) fn mixed_source_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{mixed_stream::begin(s,grant,c)}
pub(super) fn advance_mixed_source(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{mixed_stream::advance(s,grant,c)}
#[path="open_dialogue/mixed_execution.rs"] mod mixed_execution;
pub(super) fn mixed_execution_valid(s:&Interaction)->bool{mixed_execution::valid(s)}
pub(super) fn advance_mixed_execution(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{mixed_execution::advance(s,grant,c)}
