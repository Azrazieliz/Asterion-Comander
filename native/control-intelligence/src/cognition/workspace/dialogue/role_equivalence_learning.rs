//! Acquire generalized semantic role transformations from explicit paired
//! owner utterances, with original corpus lexical/context evidence and a
//! frozen source-disjoint held-out replay. A validated transform transfers
//! the learned wording over new participants and arbitrary shared query
//! variables; it does not install a phrase lookup or rewrite stored facts.
use super::*;
const SCHEMA:&str="asterion.control.native-role-equivalence-learning/1";
const FIELD:&str="roleEquivalenceLearning";
fn clause(s:&Interaction,text:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<(Atom,Value)>,String>{
 let q=json!({"text":text,"sourceId":s.source,"language":"en","model":s.model,"knowledge":s.knowledge,"discourse":s.discourse,"nativeLearning":s.learning,"objectiveAnalysisAuthorized":false});
 let mut child=open(&q,cancel)?;
 let likely_foreign=text.chars().any(|c|matches!(c,'é'|'è'|'ê'|'ë'|'à'|'â'|'î'|'ï'|'ô'|'ù'|'û'|'ç'|'É'|'À'));
 let mut candidates=control_language_structure::multilingual_pack::lexical_language_candidates(text);if likely_foreign&&!candidates.contains(&"fr"){candidates.push("fr");}
 let mut foreign=vec![];for language in candidates{if let Some(row)=super::foreign_roles::read(s,text,language,grant,cancel)?{foreign.push(row);}}
 if foreign.len()==1{let row=foreign.pop().unwrap();child.meaning=row["meaning"].clone();child.interpretations=json!([row]);}else if foreign.len()>1{return Ok(None);}
 if child.meaning.is_null()&&!open_dialogue::structural_priority(&mut child,grant,cancel)?{
  if let Ok(meaning)=compose(&child,text,0){child.meaning=meaning;}
  else{
   let known=json!(s.knowledge);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
   if let Some(row)=document_open_reading(text,&s.source,&s.model,Some(&known),false,memory,cancel)?{child.meaning=row["meaning"].clone();child.interpretations=row["sourceRoleEvidence"].clone();}
  }
 }
 
 if child.meaning["act"]!="assert"||child.meaning.get("supersedesFact").is_some(){return Ok(None);}
 let Ok(rows)=atoms(&child.meaning)else{return Ok(None);};let [atom]=rows.as_slice()else{return Ok(None);};
 if atom.validate(true).is_err()||atom.arguments.len()<2||atom.arguments.len()>4||atom.arguments.iter().any(|v|!v.is_string()){return Ok(None);}
 Ok(Some((atom.clone(),json!({"nativeMeaning":child.meaning,"originalInterpretations":child.interpretations,"actualSource":s.source,"noFactAsserted":true}))))
}
fn lexical_lemma(atom:&Atom)->&str{if let Some(rest)=atom.predicate.strip_prefix("preposition:"){rest.split(':').next().unwrap_or(&atom.predicate)}else{&atom.predicate}}
fn contextual(atom:&Atom,text:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 if atom.predicate.starts_with("fr:")||atom.predicate.starts_with("de:"){return super::foreign_roles::lexical_context(atom,text,memory,cancel);}
 let lemma=lexical_lemma(atom);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let baseline=control_language_structure::analyze(model,text,memory,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,text,6,8,memory/4,cancel)?;
 let mut contexts=BTreeMap::<String,(Vec<String>,usize,Value)>::new();
 for graph in std::iter::once(&baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){
  let Some(nodes)=graph["tokens"].as_array()else{continue;};
  let Some(target)=nodes.iter().position(|n|n["head"]==0&&n["partOfSpeech"]=="VERB"&&n["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(lemma)||model.semantic.as_ref().is_some_and(|sp|sp.lemmas(v).iter().any(|l|l==lemma))))else{continue;};
  let words=nodes.iter().filter_map(|r|r["surface"].as_str().map(str::to_owned)).collect::<Vec<_>>();
  if target>=words.len(){continue;}
  let span=nodes[target]["byteSpan"].clone();contexts.entry(span.to_string()).or_insert((words,target,span));
 }
 if contexts.len()!=1{return Ok(Value::Null);}
 let (_, (words,target,source_span))=contexts.into_iter().next().unwrap();
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);
 let senses=match bank.original_candidates(lemma,"v",cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let ranked=match control_language_structure::contextual_sense::rank(lemma,"v",&words,target,memory/2,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
 Ok(json!({"lemma":lemma,"sourcePredicateSpan":source_span,"originalSenseInventory":senses,"actualContextRanking":ranked,"corpusContextIsEvidenceNotEquivalenceProof":true}))
}
fn permutation(a:&Atom,b:&Atom)->Option<Vec<usize>>{
 if a.arguments.len()!=b.arguments.len(){return None;}
 let mut unique=BTreeSet::new();for term in &a.arguments{if !unique.insert(term.as_str()?){return None;}}
 let result=b.arguments.iter().map(|term|a.arguments.iter().position(|v|v==term)).collect::<Option<Vec<_>>>()?;
 if result.iter().collect::<BTreeSet<_>>().len()!=result.len(){return None;}Some(result)
}
fn key(atom:&Atom)->String{json!([atom.predicate,atom.arguments.len()]).to_string()}
fn mapping(a:&Atom,b:&Atom,permutation:&[usize])->Value{json!({"sourcePredicate":a.predicate,"targetPredicate":b.predicate,"arity":a.arguments.len(),"targetRoleFromSource":permutation,"polarityFlip":a.negative!=b.negative})}
fn transformed(atom:&Atom,map:&Value)->Option<Atom>{
 let positions=map["targetRoleFromSource"].as_array()?;
 if map["arity"].as_u64()!=Some(atom.arguments.len()as u64)||map["sourcePredicate"]!=atom.predicate||positions.len()!=atom.arguments.len(){return None;}
 let role_indices=positions.iter().map(|v|v.as_u64().and_then(|n|usize::try_from(n).ok())).collect::<Option<Vec<_>>>()?;
 if role_indices.iter().copied().collect::<BTreeSet<_>>().len()!=role_indices.len(){return None;}
 let arguments=role_indices.into_iter().map(|i|atom.arguments.get(i).cloned()).collect::<Option<Vec<_>>>()?;
 let result=Atom{predicate:map["targetPredicate"].as_str()?.into(),arguments,negative:atom.negative^map["polarityFlip"].as_bool()?};result.validate(false).ok()?;Some(result)
}
fn inverse_mapping(map:&Value)->Option<Value>{
 let roles=map["targetRoleFromSource"].as_array()?;let mut inverse=vec![0usize;roles.len()];
 for (target,source) in roles.iter().enumerate(){let source=source.as_u64()?as usize;if source>=inverse.len(){return None;}inverse[source]=target;}
 Some(json!({"sourcePredicate":map["targetPredicate"],"targetPredicate":map["sourcePredicate"],"arity":roles.len(),"targetRoleFromSource":inverse,"polarityFlip":map["polarityFlip"]}))
}
fn reversed_pair(mut pair:Value)->Value{
 if let Some(obj)=pair.as_object_mut(){
  for (a,b) in [("sourceAtom","targetAtom"),("sourceSpan","targetSpan"),("nativeSourceEvidence","nativeTargetEvidence"),("sourceCorpusSenseEvidence","targetCorpusSenseEvidence")]{
   let left=obj.remove(a).unwrap_or(Value::Null);let right=obj.remove(b).unwrap_or(Value::Null);obj.insert(a.into(),right);obj.insert(b.into(),left);
  }
 }pair
}
fn install_inverse(catalog:&mut Value,entry_key:&str,variant_key:&str,entry:&Value){
 if entry["status"]!="source-disjoint-validated-role-equivalence"||entry["mapping"]["sourcePredicate"]==entry["mapping"]["targetPredicate"]{return;}
 let Some(map)=inverse_mapping(&entry["mapping"])else{return;};
 let inverse_key=json!([map["sourcePredicate"],map["arity"]]).to_string();let variant=map.to_string();
 let mut family=catalog["entries"][&inverse_key].clone();if !family.is_object(){family=json!({"sourcePredicate":map["sourcePredicate"],"arity":map["arity"],"variants":{}});}
 if family["variants"][&variant]["status"]=="source-disjoint-validated-role-equivalence"{return;}
 let fit=entry["fit"].as_array().into_iter().flatten().cloned().map(reversed_pair).collect::<Vec<_>>();
 let heldout=entry["heldout"].as_array().into_iter().flatten().cloned().map(reversed_pair).collect::<Vec<_>>();
 family["variants"][&variant]=json!({"mapping":map,"fit":fit,"heldout":heldout,"contrary":[],"status":"source-disjoint-validated-role-equivalence","inverseOf":{"family":entry_key,"variant":variant_key},"explicitBidirectionalRoleReplay":true});
 catalog["entries"][&inverse_key]=family;
}
pub(super) fn teach(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 let source=s.text.trim();let lower=source.to_ascii_lowercase();let prefix="when i say ";
 if !lower.starts_with(prefix){return Ok(false);}
 let Some(at)=lower[prefix.len()..].find(", i mean ").map(|i|i+prefix.len())else{return Ok(false);};
 let left=source[prefix.len()..at].trim().trim_matches('"').trim();
 let right=source[at+9..].trim().trim_end_matches(['.','!']).trim_matches('"').trim();
 if left.is_empty()||right.is_empty(){return Ok(false);}
 let Some((a,ae))=clause(s,left,grant,cancel)?else{return Ok(false);};
 let Some((b,be))=clause(s,right,grant,cancel)?else{return Ok(false);};
 let Some(roles)=permutation(&a,&b)else{reject(s,"role-equivalence-alignment",json!({"detail":"The two original clauses did not independently establish a bijective participant-role correspondence."}));return Ok(true);};
 let map=mapping(&a,&b,&roles);let entry_key=key(&a);
 let mut catalog=s.discourse[FIELD].clone();
 if catalog["schema"]!=SCHEMA{catalog=json!({"schema":SCHEMA,"entries":{},"retained":true});}
 let mut family=catalog["entries"][&entry_key].clone();
 if !family.is_object(){family=json!({"sourcePredicate":a.predicate,"arity":a.arguments.len(),"variants":{}});}
 let variant_key=map.to_string();let mut entry=family["variants"][&variant_key].clone();
 if !entry.is_object(){entry=json!({"mapping":map,"fit":[],"heldout":[],"contrary":[],"status":"fitting-owner-equivalence"});}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let ac=contextual(&a,left,memory,cancel)?;let bc=contextual(&b,right,memory,cancel)?;
 let pair=json!({"source":s.source,"sourceAtom":a,"targetAtom":b,"sourceSpan":[s.text.find(left).unwrap_or(0),s.text.find(left).unwrap_or(0)+left.len()],"targetSpan":[s.text.rfind(right).unwrap_or(0),s.text.rfind(right).unwrap_or(0)+right.len()],"nativeSourceEvidence":ae,"nativeTargetEvidence":be,"sourceCorpusSenseEvidence":ac,"targetCorpusSenseEvidence":bc,"ownerExplicitEquivalence":true});
 let mut fit=entry["fit"].as_array().cloned().unwrap_or_default();let mut heldout=entry["heldout"].as_array().cloned().unwrap_or_default();let mut contrary=entry["contrary"].as_array().cloned().unwrap_or_default();
 let distinct=!fit.iter().chain(&heldout).chain(&contrary).any(|p|p["source"]==s.source||p["sourceAtom"]["arguments"]==json!(a.arguments));
 if entry["mapping"]!=map{
  if !contrary.iter().any(|p|p["source"]==s.source){if contrary.len()>=8{contrary.remove(0);}contrary.push(pair.clone());}entry["status"]=json!("refuted-by-explicit-owner-equivalence");
 }else if distinct&&entry["status"]!="refuted-by-explicit-owner-equivalence"{
  if fit.len()<2{fit.push(pair.clone());entry["status"]=json!(if fit.len()==2{"frozen-awaiting-heldout-equivalence"}else{"fitting-owner-equivalence"});}
  else{
   // The existing frozen mapping alone predicts the withheld target.
   // No target-derived permutation is installed during evaluation.
   let expected=transformed(&a,&entry["mapping"]);
   if expected.as_ref()==Some(&b){if heldout.len()<8{heldout.push(pair.clone());}entry["status"]=json!("source-disjoint-validated-role-equivalence");}
   else{contrary.push(pair.clone());entry["status"]=json!("refuted-by-explicit-owner-equivalence");}
  }
 }
 entry["fit"]=json!(fit);entry["heldout"]=json!(heldout);entry["contrary"]=json!(contrary);
 // Competing target vocabularies may both be legitimate; only an explicit
 // contradictory role permutation for the same target relation refutes a
 // previously generalized transform. Keep the new candidate independently.
 if let Some(variants)=family["variants"].as_object_mut(){
  for (candidate,other) in variants.iter_mut(){
   if candidate==&variant_key||other["mapping"]["targetPredicate"]!=map["targetPredicate"]{continue;}
   if transformed(&a,&other["mapping"]).as_ref().is_some_and(|prediction|prediction!=&b){
    let mut negative=other["contrary"].as_array().cloned().unwrap_or_default();
    if !negative.iter().any(|r|r["source"]==s.source){if negative.len()>=8{negative.remove(0);}negative.push(pair.clone());}
    other["contrary"]=json!(negative);other["status"]=json!("refuted-by-explicit-owner-equivalence");
   }
  }
 }
 family["variants"][&variant_key]=entry.clone();catalog["entries"][&entry_key]=family;install_inverse(&mut catalog,&entry_key,&variant_key,&entry);s.discourse[FIELD]=catalog;
 // A changed mapping catalog cannot leave canonical derived knowledge from
 // its previous qualification active while a different task is running.
 let stale=s.knowledge.rules.iter().filter(|r|r.id.starts_with(PROJECTION_PREFIX)).map(|r|r.id.clone()).collect::<BTreeSet<_>>();
 if !stale.is_empty(){s.knowledge.revise(&BTreeSet::new(),&stale,vec![],vec![])?;}
 s.discourse.as_object_mut().map(|m|m.remove(PROJECTION_STATE));
 s.meaning=json!({"act":"role-equivalence-teaching","composition":SCHEMA,"mapping":map,"explicitOwnerEquivalence":true,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"sourcePair":pair}]);s.answers=json!({"status":"role-equivalence-learning","learningStatus":entry["status"],"fitCount":fit.len(),"heldoutCount":heldout.len(),"candidateMapping":entry["mapping"],"sourceDisjointValidation":true,"readOnlyTransfer":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 let reply=match entry["status"].as_str(){
  Some("source-disjoint-validated-role-equivalence")=>"I independently replayed your additional example with the frozen role mapping. I can now apply this learned wording to new read-only questions.",
  Some("refuted-by-explicit-owner-equivalence")=>"That equivalence conflicts with the earlier role mapping, so I have withdrawn that learned reading.",
  Some("frozen-awaiting-heldout-equivalence")=>"I have a stable candidate role mapping from two independent examples. One separate new example will let me validate its transfer.",
  _=>"I retained the original semantic-role correspondence as a learning example.",
 };
 s.responses.push(json!({"text":reply}));s.pending=None;s.phase="done".into();s.blocker=Value::Null;experience(s,"language.learned-role-equivalence",1,Some(true),Value::Null);Ok(true)
}
fn contextual_top(evidence:&Value)->Option<&str>{
 let row=evidence["actualContextRanking"]["rankings"].as_array()?.first()?;
 if row["matchedContextFeatures"].as_u64().unwrap_or(0)==0{return None;}
 row["synset"].as_str()
}
fn witnessed_target(s:&Interaction,atom:&Atom)->bool{
 let matches=|observed:&Atom|{if observed.predicate!=atom.predicate||observed.arguments.len()!=atom.arguments.len(){return false;}let mut probe=atom.clone();probe.negative=observed.negative;semantic::unify_atom(&probe,observed,&mut Bindings::new()).unwrap_or(false)};
 s.knowledge.bases.iter().any(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()&&matches(&f.atom))||s.knowledge.beliefs.iter().flatten().any(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()&&!projected_belief(f)&&matches(&f.atom))
}
fn validated_entry(catalog:&Value,entry:&Value)->bool{
 if entry["status"]!="source-disjoint-validated-role-equivalence"{return false;}
 if let Some(parent)=entry["inverseOf"].as_object(){let Some(f)=parent.get("family").and_then(Value::as_str)else{return false;};let Some(v)=parent.get("variant").and_then(Value::as_str)else{return false;};if catalog["entries"][f]["variants"][v]["status"]!="source-disjoint-validated-role-equivalence"{return false;}}
 let Some(fit)=entry["fit"].as_array().filter(|v|v.len()>=2)else{return false;};let Some(held)=entry["heldout"].as_array().filter(|v|!v.is_empty())else{return false;};let roots=fit.iter().chain(held).filter_map(|r|r["source"].as_str().filter(|v|registered_utterance(v))).collect::<BTreeSet<_>>();roots.len()==fit.len()+held.len()
}
/// Compose independently validated semantic-role mappings as a bounded graph.
/// Each edge must retain its own original fit/heldout proof; only actual
/// matching source facts justify the resulting read-only query projection.
fn independent_transfer_path(s:&Interaction,catalog:&Value,original:&Atom,cancel:&AtomicBool)->Option<(Atom,Vec<Value>)>{
 let mut agenda=std::collections::VecDeque::from([(original.clone(),Vec::<Value>::new(),BTreeSet::<String>::from([original.key()]))]);let mut target_depth=None;let mut targets=BTreeMap::<String,(Atom,Vec<Value>)>::new();let mut expanded=0;
 while let Some((atom,path,visited))=agenda.pop_front(){if cancel.load(Ordering::Acquire)||expanded>=64{return None;}expanded+=1;if target_depth.is_some_and(|d|path.len()>=d)||path.len()>=4{continue;}
  let variants=catalog["entries"][key(&atom)]["variants"].as_object().into_iter().flat_map(|m|m.values());
  for entry in variants{if !validated_entry(catalog,entry){continue;}let Some(target)=transformed(&atom,&entry["mapping"])else{continue;};let k=target.key();if visited.contains(&k){continue;}
   let mut route=path.clone();route.push(json!({"inputAtom":atom,"outputAtom":target,"mapping":entry["mapping"],"fitSources":entry["fit"].as_array().into_iter().flatten().map(|r|r["source"].clone()).collect::<Vec<_>>(),"heldoutSources":entry["heldout"].as_array().into_iter().flatten().map(|r|r["source"].clone()).collect::<Vec<_>>(),"sourceDisjointValidated":true}));
   if witnessed_target(s,&target){if target_depth.is_none_or(|d|route.len()<=d){target_depth=Some(route.len());targets.entry(k).or_insert((target,route));}continue;}
   let mut next=visited.clone();next.insert(k);agenda.push_back((target,route,next));
  }
 }
 if targets.len()==1{targets.into_values().next()}else{None}
}
pub(super) fn apply(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.meaning["act"]!="query"||s.meaning.get("roleEquivalenceTransfer").is_some(){return Ok(false);}
 let catalog=&s.discourse[FIELD];if catalog["schema"]!=SCHEMA{return Ok(false);}
 let mut atoms=match atoms(&s.meaning){Ok(v)=>v,Err(_)=>return Ok(false)};let mut receipts=vec![];
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 for atom in &mut atoms{
  // Existing direct or contrary evidence for original wording wins.
  let original_matches=|observed:&Atom|{if observed.predicate!=atom.predicate{return false;}let mut matched=atom.clone();matched.negative=observed.negative;semantic::unify_atom(&matched,observed,&mut Bindings::new()).unwrap_or(false)};
  if s.knowledge.bases.iter().any(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()&&original_matches(&f.atom))||s.knowledge.beliefs.iter().flatten().any(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()&&!projected_belief(f)&&original_matches(&f.atom)){continue;}
  let family=&catalog["entries"][key(atom)];let variants=family["variants"].as_object().into_iter().flat_map(|m|m.values());
  let mut candidates=vec![];
  for entry in variants{
   if entry["status"]!="source-disjoint-validated-role-equivalence"{continue;}
   if let Some(parent)=entry["inverseOf"].as_object(){let Some(f)=parent.get("family").and_then(Value::as_str)else{continue;};let Some(v)=parent.get("variant").and_then(Value::as_str)else{continue;};if catalog["entries"][f]["variants"][v]["status"]!="source-disjoint-validated-role-equivalence"{continue;}}
   let fit=entry["fit"].as_array().filter(|v|v.len()>=2);let held=entry["heldout"].as_array().filter(|v|!v.is_empty());
   let (Some(fit),Some(held))=(fit,held)else{continue;};
   let roots=fit.iter().chain(held).filter_map(|r|r["source"].as_str().filter(|v|registered_utterance(v))).collect::<BTreeSet<_>>();
   if roots.len()!=fit.len()+held.len(){continue;}
   let Some(target)=transformed(atom,&entry["mapping"])else{continue;};
   if !witnessed_target(s,&target){continue;}
   let senses=fit.iter().chain(held).filter_map(|pair|contextual_top(&pair["sourceCorpusSenseEvidence"])).map(str::to_owned).collect::<BTreeSet<_>>();
   candidates.push((target,entry,fit,held,senses));
  }
  if candidates.is_empty(){
   if let Some((target,path))=independent_transfer_path(s,catalog,atom,cancel){if path.len()>=2{
    let query_context=contextual(atom,&s.text,memory,cancel)?;receipts.push(json!({"originalAtom":atom,"transformedAtom":target,"mappingPath":path,"mappingPathLength":path.len(),"queryCorpusContext":query_context,"explicitOwnerEquivalence":true,"sourceDisjointValidated":true,"worldFactsAsserted":false,"originalSourceWitnessRequired":true}));*atom=target;
   }}continue;
  }
  let query_context=contextual(atom,&s.text,memory,cancel)?;
  let current=contextual_top(&query_context);
  // Corpus contextual rankings can distinguish competing independently
  // validated role mappings. A single explicit owner-confirmed mapping
  // does not become an all-senses lexical claim; the contextual comparison
  // is retained as evidence, and existing direct facts still take priority.
  if candidates.len()>1{
   if let Some(sense)=current{if candidates.iter().any(|(_,_,_,_,senses)|senses.contains(sense)){candidates.retain(|(_,_,_,_,senses)|senses.contains(sense));}}
  }
  let mut unique=BTreeSet::new();candidates.retain(|(target,_,_,_,_)|unique.insert(target.key()));
  let [(target,entry,fit,held,senses)]=candidates.as_slice()else{continue;};
  receipts.push(json!({"originalAtom":atom,"transformedAtom":target,"mapping":entry["mapping"],"fitSources":fit.iter().map(|r|r["source"].clone()).collect::<Vec<_>>(),"heldoutSources":held.iter().map(|r|r["source"].clone()).collect::<Vec<_>>(),"queryCorpusContext":query_context,"learnedSourceSenseContext":senses,"contextualSenseContinuityEstablished":current.is_some_and(|v|senses.contains(v)),"explicitOwnerEquivalence":true,"sourceDisjointValidated":true,"worldFactsAsserted":false}));*atom=target.clone();
 }
 if receipts.is_empty(){return Ok(false);}
 s.meaning["atoms"]=json!(atoms);s.meaning["roleEquivalenceTransfer"]=json!(receipts);
 s.interpretations=json!([{"meaning":s.meaning,"learnedRoleTransformation":true,"externalEffectsAuthorized":false}]);experience(s,"language.learned-role-application",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let mut roots=BTreeSet::new();if let Some(entries)=s.discourse[FIELD]["entries"].as_object(){
  for family in entries.values(){for entry in family["variants"].as_object().into_iter().flat_map(|m|m.values()){for pair in ["fit","heldout","contrary"].into_iter().flat_map(|key|entry[key].as_array().into_iter().flatten()){
   if let Some(v)=pair["source"].as_str().filter(|v|registered_utterance(v)){roots.insert(v.to_owned());}
  }}}
 }
 roots
}

pub(super) fn reply(s:&Interaction)->Option<String>{
 if matches!(s.language.as_str(),"fr"|"de")||s.meaning["act"]!="query"||!s.meaning["roleEquivalenceTransfer"].is_array()||s.answers["closureComplete"]!=true{return None;}
 match s.answers["status"].as_str()?{
  "unknown"=>Some("I couldn't establish that relationship using the learned equivalent wording.".into()),
  "refuted"=>Some("The evidence contradicts that relationship under the learned equivalent wording.".into()),
  "supported"=>{let mut names=BTreeSet::new();for row in s.answers["solutions"].as_array().into_iter().flatten(){for v in row["bindings"].as_object().into_iter().flat_map(|m|m.values()){if let Some(name)=v.as_str(){names.insert(scoped_subject_label(s,name));}}}Some(if names.is_empty(){"Yes, using the validated equivalent wording.".into()}else{format!("{}.",names.into_iter().collect::<Vec<_>>().join(", "))})},_=>None
 }
}

/// Correction proposals require the same independently validated mappings as
/// queries, but a corrected target need not already be true: the affected
/// owner fact and replacement are separate objects. This search does not
/// mutate either object or assume a proposed target is supported.
pub(super) fn correction_candidates(s:&Interaction,original:&Atom,cancel:&AtomicBool)->Vec<Value>{
 let catalog=&s.discourse[FIELD];if catalog["schema"]!=SCHEMA{return vec![];}
 let mut agenda=std::collections::VecDeque::from([(original.clone(),Vec::<Value>::new(),BTreeSet::<String>::from([original.key()]))]);
 let mut targets=BTreeMap::<String,Value>::new();let mut expanded=0;
 while let Some((atom,path,visited))=agenda.pop_front(){
  if cancel.load(Ordering::Acquire)||expanded>=64{return vec![];}expanded+=1;if path.len()>=4{continue;}
  for entry in catalog["entries"][key(&atom)]["variants"].as_object().into_iter().flat_map(|m|m.values()){
   if !validated_entry(catalog,entry){continue;}
   let Some(target)=transformed(&atom,&entry["mapping"])else{continue;};let k=target.key();if visited.contains(&k){continue;}
   let mut route=path.clone();route.push(json!({"inputAtom":atom,"outputAtom":target,"mapping":entry["mapping"],"fitSources":entry["fit"].as_array().into_iter().flatten().map(|r|r["source"].clone()).collect::<Vec<_>>(),"heldoutSources":entry["heldout"].as_array().into_iter().flatten().map(|r|r["source"].clone()).collect::<Vec<_>>(),"sourceDisjointValidated":true}));
   targets.entry(k.clone()).or_insert_with(||json!({"atom":target,"mappingPath":route,"sourceDisjointValidated":true,"worldFactsAsserted":false}));
   let mut next=visited.clone();next.insert(k);agenda.push_back((target,route,next));
  }
 }
 targets.into_values().collect()
}

const PROJECTION_PREFIX:&str="source-role-projection:";
const PROJECTION_STATE:&str="sourceRoleProjectionState";
fn projected_belief(b:&semantic::Belief)->bool{b.rules_used.iter().any(|id|id.starts_with(PROJECTION_PREFIX))}
fn validated_rows(catalog:&Value)->Vec<Value>{
 let mut rows=vec![];
 for family in catalog["entries"].as_object().into_iter().flat_map(|m|m.values()){
  for entry in family["variants"].as_object().into_iter().flat_map(|m|m.values()){
   if !validated_entry(catalog,entry){continue;}
   rows.push(json!({"mapping":entry["mapping"],"fitSources":entry["fit"].as_array().into_iter().flatten().map(|r|&r["source"]).collect::<Vec<_>>(),"heldoutSources":entry["heldout"].as_array().into_iter().flatten().map(|r|&r["source"]).collect::<Vec<_>>() }));
  }
 }
 rows.sort_by_key(Value::to_string);rows
}
fn path_roots(path:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for row in path.as_array().into_iter().flatten(){for key in ["fitSources","heldoutSources"]{out.extend(row[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|registered_utterance(v)).map(str::to_owned));}}out}
/// Make original, independently attributed foreign propositions available to
/// the shared native closure via grounded proof rules. This preserves the
/// original assertion and all mapping witnesses, never fabricates a base
/// fact, and transfers the proposition into ordinary rules, planning and
/// task conditions without requiring every caller to translate it again.
/// Only a unique independently validated canonical reading is admitted.
pub(super) fn synchronize_projections(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let catalog=&s.discourse[FIELD];let mappings=validated_rows(catalog);
 let original_facts=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.atom.predicate.split_once(':').is_some_and(|(l,_)|matches!(l,"fr"|"de"|"ja"))&&f.sources.first().is_some_and(|id|registered_utterance(id)&&owner_statement_id(id,&f.atom).is_ok_and(|hash|hash==f.id))).collect::<Vec<_>>();
 let identity=digest("control.semantic-role-projection-input", &json!({"mappings":mappings,"facts":original_facts.iter().map(|f|&f.id).collect::<Vec<_>>() }))?;
 let old=s.knowledge.rules.iter().filter(|r|r.id.starts_with(PROJECTION_PREFIX)).map(|r|r.id.clone()).collect::<BTreeSet<_>>();
 if mappings.is_empty()&&old.is_empty()&&s.discourse[PROJECTION_STATE].is_null(){return Ok(());}
 let previous=&s.discourse[PROJECTION_STATE];
 if previous["identity"]==identity&&previous["ruleIds"]==json!(old){return Ok(());}
 let limit=(grant["memoryBytes"].as_u64().unwrap_or(64<<20)/(64<<10)).clamp(16,2048)as usize;
 let mut generated=BTreeMap::<String,Rule>::new();let mut receipts=vec![];let mut ambiguous=0usize;let mut overflow=0usize;
 if !mappings.is_empty(){for f in original_facts{
  if cancel.load(Ordering::Acquire){return Ok(());}
  let candidates=correction_candidates(s,&f.atom,cancel).into_iter().filter(|r|r["atom"]["predicate"].as_str().is_some_and(|p|!p.contains(':'))).collect::<Vec<_>>();
  let unique=candidates.iter().filter_map(|r|r["atom"].as_object().map(|_|r["atom"].to_string())).collect::<BTreeSet<_>>();
  if unique.len()>1{ambiguous+=1;continue;}
  let Some(candidate)=candidates.first()else{continue;};
  if generated.len()>=limit{overflow+=1;continue;}
  let atom=decode::<Atom>(&candidate["atom"],"role projection canonical atom")?;atom.validate(true)?;
  let mut sources=path_roots(&candidate["mappingPath"]);if sources.len()<3{continue;}
  sources.extend(f.sources.iter().cloned());
  let id=format!("{PROJECTION_PREFIX}{}",digest("control.source-role-projection-rule",&json!({"originalFact":f.id,"replacementMeaning":atom,"validatedMappingPath":candidate["mappingPath"],"sources":sources}))?);
  let rule=Rule{id:id.clone(),premises:vec![f.atom.clone()],conclusion:atom.clone(),sources:sources.iter().cloned().collect(),epistemic:Epistemic::Acquired};
  receipts.push(json!({"ruleId":id,"originalFactId":f.id,"originalAtom":f.atom,"canonicalAtom":atom,"sourceRoots":sources,"mappingPath":candidate["mappingPath"],"worldFactsAsserted":false,"actualSourceAssertionRequired":true}));
  generated.insert(id,rule);
 }}
 let wanted=generated.keys().cloned().collect::<BTreeSet<_>>();let removed=old.difference(&wanted).cloned().collect::<BTreeSet<_>>();
 let added=generated.into_iter().filter_map(|(id,r)|(!old.contains(&id)).then_some(r)).collect::<Vec<_>>();
 if !removed.is_empty()||!added.is_empty(){s.knowledge.revise(&BTreeSet::new(),&removed,vec![],added)?;}
 if !s.discourse.is_object(){s.discourse=json!({});}
 s.discourse[PROJECTION_STATE]=json!({"schema":"asterion.control.source-role-projection/1","identity":identity,"ruleIds":wanted,"receipts":receipts,"removedRules":removed,"ambiguousOriginalReadings":ambiguous,"deferredByResourceLimit":overflow,"canonicalCoverageComplete":overflow==0,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 Ok(())
}
/// Source withdrawal affects just the mapping evidence that depended on it.
/// Unrelated equivalences and original objectives retain their identities.
pub(super) fn retained_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut catalog=s.discourse[FIELD].clone();
 if catalog["schema"]!=SCHEMA{return Value::Null;}
 if let Some(families)=catalog["entries"].as_object_mut(){for family in families.values_mut(){
  if let Some(variants)=family["variants"].as_object_mut(){for entry in variants.values_mut(){
   for name in ["fit","heldout","contrary"]{if let Some(rows)=entry[name].as_array_mut(){rows.retain(|r|r["source"].as_str().is_some_and(|id|!removed.contains(id)));}}
   let fits=entry["fit"].as_array().map(Vec::len).unwrap_or(0);let held=entry["heldout"].as_array().map(Vec::len).unwrap_or(0);let contrary=entry["contrary"].as_array().map(Vec::len).unwrap_or(0);
   if contrary>0{entry["status"]=json!("refuted-by-explicit-owner-equivalence");}
   else if fits<2{entry["status"]=json!("fitting-owner-equivalence");}
   else if held==0{entry["status"]=json!("frozen-awaiting-heldout-equivalence");}
   // Do not automatically restore a previously refuted mapping solely
   // because its contrary example is no longer available.
   else if entry["status"]!="source-disjoint-validated-role-equivalence"{entry["status"]=json!("source-withdrawal-requires-revalidation");}
  }}
 }}
 catalog
}
