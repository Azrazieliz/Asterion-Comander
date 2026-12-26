//! Original-objective semantic discourse construction. The native engine
//! assembles a content/argument graph from actual proofs, scoped goals and
//! unresolved relations; independently proposes and verifies conditional
//! explanations, then renders a multi-paragraph document through acquired
//! language structure. Generated explanations are not observations.
use super::*;
mod revision_intent;
use semantic::Belief;
use super::super::query::{self,Projection};
const SCHEMA:&str="asterion.control.semantic-long-form-synthesis/1";
const CATALOG:&str="sourceLongFormSyntheses";
const MAX_REPORTS:usize=6;
const MAX_CLAIMS:usize=32;
#[derive(Clone,Serialize,Deserialize)]
struct Claim{atom:Atom,evidence:Vec<Value>,contrary:Vec<Value>,direct:bool,score:u32}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{
 identity:String,stage:String,position:usize,claims:BTreeMap<String,Claim>,neighbors:BTreeSet<String>,targets:Vec<Value>,
 target_index:usize,hypotheses:Vec<Value>,candidate_rows:Vec<Value>,candidate_index:usize,
 child:Option<Value>,rendered:Vec<Value>,omitted:usize,scanned:usize,work:u64,
}
fn normalized(v:&str)->String{v.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" ")}
fn registered(v:&Value)->bool{v.as_str().is_some_and(registered_utterance)}
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();if let Some(o)=r.as_object_mut(){o.remove("digest");}digest("control.source-long-form-report",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&registered(&v["originalSource"])&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["originalObjective"].as_str().is_some_and(|x|!x.is_empty()&&x.len()<=8192)&&v["meaning"]["topics"].is_array()&&v["externalEffectsAuthorized"]==false&&serde_json::to_vec(v).is_ok_and(|v|v.len()<=256<<10)}
fn reports(s:&Interaction)->Vec<Value>{s.discourse[CATALOG].as_array().into_iter().flatten().filter(|v|valid(v)).take(MAX_REPORTS).cloned().collect()}
fn write(s:&mut Interaction,rows:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[CATALOG]=json!(rows);}
fn source_roots(v:&Value)->BTreeSet<String>{
 fn walk(v:&Value,o:&mut BTreeSet<String>,d:usize){if d>20||o.len()>256{return;}match v{
  Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"sources"|"sourceRoots"|"supportSources"|"constraintSources"|"referenceSources"|"actualObservationRoots"|"fixedRoleMappingRoots"|"fitObservationRoots"|"heldoutObservationRoots"){o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|s.len()<=256).map(str::to_owned));}
   else if matches!(k.as_str(),"originalSource"|"goalSource"|"source"|"taskSource"){if let Some(s)=v.as_str().filter(|v|v.len()<=256){o.insert(s.to_owned());}}else{walk(v,o,d+1);}},
  Value::Array(a)=>for v in a.iter().take(128){walk(v,o,d+1)},_=>{}
 }}let mut o=BTreeSet::new();walk(v,&mut o,0);o
}
fn entity_mentions(a:&Atom)->impl Iterator<Item=&str>{a.arguments.iter().enumerate().filter(move |(i,_)|!(*i==1&&a.predicate=="be")).filter_map(|(_,v)|v.as_str()).filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"))}
fn touches(a:&Atom,topics:&BTreeSet<String>)->bool{entity_mentions(a).any(|n|topics.contains(n))}
fn relation_shape(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn source_intent(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let raw=s.text.trim();if raw.is_empty()||raw.len()>8192{return Ok(None);}
 // Speech-act eligibility uses actual source morphology and lexical
 // membership. These are discourse operators, not topic-specific answers.
 let lead=raw.split_whitespace().take(4).map(|w|w.trim_matches(|c:char|!c.is_alphabetic()).to_lowercase()).collect::<Vec<_>>();
 if !lead.iter().any(|w|matches!(w.as_str(),"write"|"compose"|"draft"|"create"|"make"|"prepare"|"produce"|"build"|"analyze"|"analyse"|"explain"|"discuss"|"compare"|"synthesize"|"summarize"|"develop"|"outline")){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/2<min{return Ok(None);}
 let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);
 let anchors=[("argument-analysis",&["analyze","analyse","explain","discuss","compare","synthesize","summarize"][..]),("document-composition",&["write","compose","draft","develop","outline","create","make","prepare","produce","build"][..])];
 let mut verb_ids=BTreeMap::new();for(kind,words)in anchors{let mut ids=BTreeSet::new();for word in words{ids.extend(bank.original_candidates(word,"v",cancel)?.into_keys());}verb_ids.insert(kind,ids);}
 let mut genre_ids=BTreeSet::new();for word in ["analysis","essay","report","argument","explanation","discussion","summary","proposal","outline","document","presentation","deck","booklet","handbook","manual","guide","article","paper","brochure"]{genre_ids.extend(bank.original_candidates(word,"n",cancel)?.into_keys());}
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let known=s.knowledge.bases.iter().flat_map(|f|entity_mentions(&f.atom)).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut candidates=BTreeMap::new();
 for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
  let Some(nodes)=g["tokens"].as_array()else{continue;};let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB")else{continue;};
  let Some(rid)=root["id"].as_u64()else{continue;};let surface=root["surface"].as_str().unwrap_or_default();
  let mut forms=BTreeSet::from([surface.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(surface));}
  let mut kinds=BTreeSet::new();let mut root_witnesses=vec![];
  for form in forms{let ids=bank.original_candidates(&form,"v",cancel)?.into_keys().collect::<BTreeSet<_>>();for(kind,anchor)in &verb_ids{let shared=ids.intersection(anchor).cloned().collect::<Vec<_>>();if !shared.is_empty(){kinds.insert(*kind);root_witnesses.push(json!({"sourceLemma":form,"intent":kind,"originalSharedSynsets":shared}));}}}
  if kinds.is_empty(){continue;}
  let mut genres=vec![];
  for node in nodes.iter().filter(|r|r["head"].as_u64()==Some(rid)&&matches!(r["relation"].as_str(),Some("obj"|"obl"))&&r["partOfSpeech"]=="NOUN"){
   let surface=node["surface"].as_str().unwrap_or_default();let mut forms=BTreeSet::from([surface.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(surface));}
   for form in forms{let ids=bank.original_candidates(&form,"n",cancel)?.into_keys().collect::<BTreeSet<_>>();let shared=ids.intersection(&genre_ids).cloned().collect::<Vec<_>>();if !shared.is_empty(){genres.push(json!({"sourceLemma":form,"sourceSpan":node["byteSpan"],"originalDiscourseGenreSynsets":shared}));}}
  }
  // "write code" or "develop a program" is not a prose request.
  if !kinds.contains("argument-analysis")&&genres.is_empty(){continue;}
  let mut topics=vec![];let mut seen=BTreeSet::new();
  // Longest exact original nominal spans. Canonical IDs come from actual
  // source mentions or overt proper names, not generated topic guesses.
  for i in 0..nodes.len(){for j in (i+1..=(i+4).min(nodes.len())).rev(){
   let a=nodes[i]["byteSpan"][0].as_u64().unwrap_or(0)as usize;let b=nodes[j-1]["byteSpan"][1].as_u64().unwrap_or(0)as usize;
   let Some(raw)=s.text.get(a..b)else{continue;};let key=normalized(raw);
   if known.contains(&key)&&seen.insert(key.clone()){topics.push(json!({"entity":key,"originalSourceText":raw,"sourceSpan":[a,b],"existingSourceEntity":true}));break;}
  }}
  for node in nodes.iter().filter(|r|r["partOfSpeech"]=="PROPN"){
   let a=node["byteSpan"][0].as_u64().unwrap_or(0)as usize;let b=node["byteSpan"][1].as_u64().unwrap_or(0)as usize;let Some(raw)=s.text.get(a..b)else{continue;};let key=normalized(raw);
   if !key.is_empty()&&seen.insert(key.clone()){topics.push(json!({"entity":key,"originalSourceText":raw,"sourceSpan":[a,b],"existingSourceEntity":known.contains(&key)}));}
  }
  topics.truncate(8);if topics.is_empty(){continue;}
  // Exact full proposition spans separately interpreted as content, not
  // as assertions. A finite uncertainty does not destroy topic scope.
  let mut targets=vec![];let mut target_keys=BTreeSet::new();
  for head in nodes.iter().filter(|r|r["head"].as_u64()==Some(rid)&&matches!(r["relation"].as_str(),Some("ccomp"|"xcomp"|"advcl"))&&r["partOfSpeech"]=="VERB"){
   let Some(hid)=head["id"].as_u64()else{continue;};let mut ids=BTreeSet::from([hid]);for _ in 0..12{let before=ids.clone();ids.extend(nodes.iter().filter(|v|v["head"].as_u64().is_some_and(|z|before.contains(&z))).filter_map(|v|v["id"].as_u64()));if before==ids{break;}}
   let selected=nodes.iter().filter(|r|r["id"].as_u64().is_some_and(|v|ids.contains(&v))).collect::<Vec<_>>();let(Some(first),Some(last))=(selected.first(),selected.last())else{continue;};
   let a=first["byteSpan"][0].as_u64().unwrap_or(0)as usize;let b=last["byteSpan"][1].as_u64().unwrap_or(0)as usize;let Some(raw)=s.text.get(a..b)else{continue;};
   // A closed ordinary role reading is still actual original source
   // meaning. We transform only the *speech act* into inquiry, not words.
   let Some(m)=compose(s,raw,0).ok().filter(|m|matches!(m["act"].as_str(),Some("assert"|"query"))&&m["supersedesFact"].is_null())else{continue;};
   let Ok(atoms)=decode::<Vec<Atom>>(&m["atoms"],"original synthesis proposition")else{continue;};
   for atom in atoms{if atom.validate(true).is_ok()&&target_keys.insert(atom.key()){targets.push(json!({"atom":atom,"origin":"original-proposition-content","sourceSpan":[a,b],"sourceText":raw,"sourceMeaning":m,"worldFactsAsserted":false}));}}
  }
  let intent=if kinds.contains("document-composition")&&!genres.is_empty(){"document-composition"}else{"argument-analysis"};
  let key=json!([intent,topics.iter().map(|r|&r["entity"]).collect::<Vec<_>>(),targets.iter().map(|r|&r["atom"]).collect::<Vec<_>>()]).to_string();
  let semantic=if s.objective_analysis["originalObjective"]==s.text&&s.objective_analysis["structure"]==*g{&s.objective_analysis["semanticGraph"]}else{&Value::Null};
  let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,semantic).unwrap_or(Value::Null);
  candidates.entry(key).or_insert(json!({"intent":intent,"topics":topics,"explicitTargets":targets,"sourceIntentWitnesses":root_witnesses,"sourceGenreWitnesses":genres,"sourceStructureRank":rank,"originalStructureRevision":model.revision,"sourceObligationContract":contract,"originalObjectivePreserved":true}));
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
 else if !matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 else if let Some(report)=revision(s){(report["meaning"]["acquiredIntent"].clone(),report["originalSource"].clone(),report["originalObjective"].clone(),report["digest"].clone())}
 else{let Some(intent)=source_intent(s,grant,cancel)?else{return Ok(false);};(intent,json!(s.source),json!(s.text),Value::Null)};
 s.meaning=json!({"act":"semantic-long-form-synthesis","composition":SCHEMA,"topics":intent["topics"],"explicitTargets":intent["explicitTargets"],"acquiredIntent":intent,"originalSource":original,"originalObjective":objective,"revisesReportDigest":parent,"revisionMode":revision_mode,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceScopedSynthesis":true}]);s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();s.language="en".into();experience(s,"language.source-long-form-intent",1,Some(true),Value::Null);Ok(true)
}
/// Accept a complete matrix/content reading from the shared conversational
/// source graph, rather than asking the owner to restate it as a report.
pub(super) fn begin_acquired_intent(s:&mut Interaction,intent:Value)->Result<bool,String>{
 if intent["ordinaryConversationalIntent"]!=true||intent["topics"].as_array().is_none_or(|v|v.is_empty()){return Ok(false);}
 s.meaning=json!({"act":"semantic-long-form-synthesis","composition":SCHEMA,"topics":intent["topics"],"explicitTargets":intent["explicitTargets"],"acquiredIntent":intent,"originalSource":s.source,"originalObjective":s.text,"revisionMode":"ordinary-conversational-synthesis","worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sharedConversationIntent":true}]);s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();s.language="en".into();experience(s,"language.source-conversation-synthesis",1,Some(true),Value::Null);Ok(true)
}
fn witness(b:&Belief)->Value{json!({"belief":b.id,"atom":b.atom,"sources":b.sources,"epistemic":b.epistemic,"rule":b.rule,"parentBeliefSlots":b.parents,"valid":b.valid})}
fn insert(c:&mut Cursor,b:&Belief,direct:bool,score:u32,max_claims:usize){
 let key=b.atom.key();
 if let Some(row)=c.claims.get_mut(&key){if row.evidence.len()<4{let w=witness(b);if !row.evidence.contains(&w){row.evidence.push(w);}}return;}
 if c.claims.len()>=max_claims{
  let worst=c.claims.iter().min_by(|(ka,a),(kb,b)|a.score.cmp(&b.score).then(ka.cmp(kb))).map(|(k,r)|(k.clone(),r.score));
  if let Some((old,best))=worst{if best>=score{c.omitted+=1;return;}c.claims.remove(&old);c.omitted+=1;}
 }
 c.claims.insert(key,Claim{atom:b.atom.clone(),evidence:vec![witness(b)],contrary:vec![],direct,score});
}
fn target(_s:&Interaction,row:Value,targets:&mut Vec<Value>,seen:&mut BTreeSet<String>)->Result<(),String>{
 let Ok(atom)=decode::<Atom>(&row["atom"],"source synthesis target")else{return Ok(());};if atom.validate(true).is_err()||!seen.insert(atom.key())||targets.len()>=6{return Ok(());}
 targets.push(row);Ok(())
}
/// Enumerate *source-qualified* new questions from actual rule conclusions.
/// Arbitrary role permutations are not admitted: independent class premises
/// of the original rule must identify each bound topic participant.
fn derive_targets(s:&Interaction,claims:&BTreeMap<String,Claim>,topics:&BTreeSet<String>,targets:&mut Vec<Value>,seen:&mut BTreeSet<String>,budget:u64,cancel:&AtomicBool)->Result<u64,String>{
 if topics.len()<2||topics.len()>6{return Ok(0);}
 let mut used=0;
 for rule in s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()).take(128){
  if cancel.load(Ordering::Acquire)||targets.len()>=6{break;}
  let vars=rule.conclusion.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();if vars.len()!=2{continue;}
  let names=vars.into_iter().collect::<Vec<_>>();
  for a in topics{for b in topics{if a==b{continue;}if used>=budget{return Ok(used);}used+=1;
   let bindings=Bindings::from([(names[0].clone(),json!(a)),(names[1].clone(),json!(b))]);
   let mut typed=BTreeSet::new();let mut witnesses=vec![];let mut ok=true;
   for p in &rule.premises{if p.predicate!="be"||p.negative{continue;}
    let v=p.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();if v.len()!=1||!v.iter().all(|v|bindings.contains_key(v)){continue;}
    let atom=semantic::substitute_atom(p,&bindings)?;if atom.validate(true).is_err(){continue;}
    let Some(proof)=claims.get(&atom.key()).filter(|r|r.contrary.is_empty()&&!r.evidence.is_empty())else{ok=false;break;};
    typed.extend(v);witnesses.push(json!({"atom":atom,"actualSourceWitnesses":proof.evidence,"contraryEvidence":proof.contrary}));
   }
   if !ok||typed.len()!=2{continue;}
   let atom=semantic::substitute_atom(&rule.conclusion,&bindings)?;if atom.validate(true).is_err()||!touches(&atom,topics){continue;}
   if claims.contains_key(&atom.key()){continue;}
   target(s,json!({"atom":atom,"origin":"independently-derived-source-rule-inquiry","sourceRule":rule.id,"sourceRuleRoots":rule.sources,"originalRoleClassWitnesses":witnesses,"newQuestionNotNewFact":true}),targets,seen)?;
   if targets.len()>=6{break;}
  }}
 }Ok(used)
}
fn targets(s:&Interaction,claims:&BTreeMap<String,Claim>,topics:&BTreeSet<String>,budget:u64,cancel:&AtomicBool)->Result<(Vec<Value>,u64),String>{
 let mut out=vec![];let mut seen=BTreeSet::new();
 for row in s.meaning["explicitTargets"].as_array().into_iter().flatten(){target(s,row.clone(),&mut out,&mut seen)?;}
 for record in s.discourse["sourceGoalAgenda"].as_array().into_iter().flatten(){
  for row in record["goals"].as_array().into_iter().flatten(){let Ok(atom)=decode::<Atom>(row,"retained goal")else{continue;};if touches(&atom,topics){target(s,json!({"atom":atom,"origin":"retained-owner-goal","originalGoalSource":record["goalSource"],"originalGoalComponents":record["goalComponents"]}),&mut out,&mut seen)?;}}
 }
 for record in s.discourse["sourceDialoguePurposes"].as_array().into_iter().flatten(){
  if record["query"]["act"]!="query"{continue;}let Some(atoms)=record["query"]["atoms"].as_array().filter(|v|v.len()==1)else{continue;};let Ok(atom)=decode::<Atom>(&atoms[0],"retained question")else{continue;};if touches(&atom,topics)&&atom.validate(true).is_ok(){target(s,json!({"atom":atom,"origin":"retained-original-question","originalQuestionSource":record["originalSource"],"originalQuestionText":record["originalText"]}),&mut out,&mut seen)?;}
 }
 let used=derive_targets(s,claims,topics,&mut out,&mut seen,budget,cancel)?;Ok((out,used))
}
fn render(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<String,String>{
 let realized=match realize_scoped_leaf(s,&json!(a),grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};
 Ok(realized.unwrap_or_else(||format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", "))))
}
fn hypotheses(s:&Interaction,atom:&Atom,result:&Value)->Vec<Value>{
 let mut rows=vec![];let mut seen=BTreeSet::new();
 for r in result["explanations"].as_array().into_iter().flatten(){
  let Ok(mut a)=decode::<Vec<Atom>>(&r["assumptions"],"synthesis alternative assumptions")else{continue;};
  if a.is_empty()||a.len()>8||a.iter().any(|v|v.validate(true).is_err()||v==atom){continue;}
  let rule_ids=r["rules"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if rule_ids.is_empty()||rule_ids.iter().any(|id|!s.knowledge.rules.iter().any(|r|r.id==*id&&!r.epistemic.conditional())){continue;}
  a.sort_by_key(Atom::key);a.dedup();let key=json!([a,rule_ids]).to_string();if !seen.insert(key){continue;}
  rows.push(json!({"target":atom,"assumptions":a,"originalAbductiveWitness":r,"sourceRules":rule_ids,"hypothesesAreFacts":false,"externalEffectsAuthorized":false}));
 }
 rows.sort_by_key(|r|(r["assumptions"].as_array().map(Vec::len).unwrap_or(usize::MAX),r["sourceRules"].as_array().map(Vec::len).unwrap_or(usize::MAX)));rows.truncate(3);rows
}
fn proof_path(s:&Interaction,claim:&Claim)->Vec<Value>{
 let mut pending=claim.evidence.iter().filter_map(|v|v["belief"].as_str()).filter_map(|id|s.knowledge.beliefs.iter().position(|b|b.as_ref().is_some_and(|b|b.id==id))).take(2).collect::<Vec<_>>();
 let mut visited=BTreeSet::new();let mut proof=vec![];
 while let Some(i)=pending.pop(){if visited.len()>=24||!visited.insert(i){continue;}let Some(b)=s.knowledge.beliefs.get(i).and_then(Option::as_ref)else{continue;};pending.extend(b.parents.iter().copied());proof.push(json!({"slot":i,"atom":b.atom,"sourceRule":b.rule,"sources":b.sources,"parentSlots":b.parents,"epistemic":b.epistemic}));}
 proof.sort_by_key(|r|r["slot"].as_u64());proof
}
fn argument_plan(s:&Interaction,c:&Cursor)->Value{
 let rows=&c.rendered;let mut edges=vec![];
 for i in 0..rows.len(){for j in i+1..rows.len(){
  let a=&rows[i];let b=&rows[j];
  let(Some(aa),Some(bb))=(decode::<Atom>(&a["atom"],"claim").ok(),decode::<Atom>(&b["atom"],"claim").ok())else{continue;};
  let shared=entity_mentions(&aa).collect::<BTreeSet<_>>().intersection(&entity_mentions(&bb).collect()).map(|v|v.to_string()).collect::<Vec<_>>();
  let a_id=a["evidence"].as_array().into_iter().flatten().filter_map(|r|r["belief"].as_str()).collect::<BTreeSet<_>>();let b_id=b["evidence"].as_array().into_iter().flatten().filter_map(|r|r["belief"].as_str()).collect::<BTreeSet<_>>();
  let a_nodes=a["proofPath"].as_array().into_iter().flatten().filter_map(|v|v["slot"].as_u64()).collect::<BTreeSet<_>>();let b_nodes=b["proofPath"].as_array().into_iter().flatten().filter_map(|v|v["slot"].as_u64()).collect::<BTreeSet<_>>();
  let links=a_nodes.intersection(&b_nodes).copied().collect::<Vec<_>>();
  if !links.is_empty(){edges.push(json!({"from":i,"to":j,"kind":"shared-verified-proof-dependency","sharedProofSlots":links}));}
  if !shared.is_empty(){edges.push(json!({"from":i,"to":j,"kind":"shared-topic-participant","entities":shared,"causalRelationInferred":false}));}
  if aa.opposite()==bb{edges.push(json!({"from":i,"to":j,"kind":"contradictory-source-polarity"}));}
  if !a_id.is_disjoint(&b_id){edges.push(json!({"from":i,"to":j,"kind":"shared-proof-witness"}));}
 }}
 let topic_sources=s.meaning["topics"].clone();
 let mut trace=topic_sources.as_array().into_iter().flatten().map(|r|json!({"originalSpan":r["sourceSpan"],"originalText":r["originalSourceText"],"candidateRole":"original-topic"})).collect::<Vec<_>>();
 for target in s.meaning["explicitTargets"].as_array().into_iter().flatten(){trace.push(json!({"originalSpan":target["sourceSpan"],"originalText":target["sourceText"],"candidateRole":"original-proposition"}));}
 json!({"schema":"asterion.control.native-semantic-argument-plan/1","originalSourceObligationContract":s.meaning["acquiredIntent"]["sourceObligationContract"],"candidateOriginalSourceTrace":trace,"literalTraceNotIndependentFulfillment":true,"originalObjective":s.meaning["originalObjective"],"topics":topic_sources,"claims":rows,"logicalAndRhetoricalEdges":edges,"targetInquiries":c.targets,"conditionalExplanations":c.hypotheses,"sourceTruthNotAltered":true,"causalIdentificationEstablished":false})
}
fn finish_report(s:&mut Interaction,c:&Cursor,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let mut plan=argument_plan(s,c);let mut sections=vec![];
 let topics=s.meaning["topics"].as_array().into_iter().flatten().filter_map(|r|r["entity"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let predicates=c.targets.iter().filter_map(|r|r["atom"]["predicate"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let learned=super::general_hypothesis::relevant(s,&topics,&predicates);plan["sourceLearnedMechanismHypotheses"]=json!(learned);let labels=s.meaning["topics"].as_array().into_iter().flatten().filter_map(|v|v["originalSourceText"].as_str()).collect::<Vec<_>>();
 if !c.rendered.is_empty(){
  let mut parts=vec![];let mut realization=vec![];
  for chunk in c.rendered.chunks(24){
   let composed=match compositional_response::paragraphs(s,chunk,None,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};
   if let Some((p,r))=composed{parts.extend(p.into_iter().map(|(_,t)|t));realization.push(r);}
   else{parts.extend(chunk.iter().filter_map(|r|r["text"].as_str()).map(str::to_owned));}
  }
  sections.push(json!({"kind":"established-source-findings","title":format!("What is established about {}",labels.join(" and ")),"paragraphs":parts,"sourceClauseCount":c.rendered.len(),"nativeRealization":realization}));
 }
 if let Some(narrative)=event_reasoning::topic_narrative(s,&topics,grant,cancel)?{
  plan["connectedSourceEventNarrative"]=narrative.clone();
  sections.push(json!({"kind":"connected-source-event-narrative","title":"Recorded events and their relationships","paragraphs":narrative["paragraphs"],"actualSourceNarrative":narrative,"causalIdentificationEstablished":false}));
 }
 let supported=c.targets.iter().filter(|r|r["actualProof"]["status"]=="supported").collect::<Vec<_>>();
 if !supported.is_empty(){let mut paragraphs=vec![];for row in supported{if let Ok(atom)=decode::<Atom>(&row["atom"],"supported synthesis inquiry"){paragraphs.push(format!("The current proof establishes {}. This follows under the original source conditions; it does not establish an unrelated causal effect.",render(s,&atom,grant,cancel)?));}}
  if !paragraphs.is_empty(){sections.push(json!({"kind":"supported-objective-consequences","title":"Consequences for the stated objective","paragraphs":paragraphs}));}
 }
 let verified=c.hypotheses.iter().filter(|r|r["independentlyVerifiedConditionalRoute"]==true).collect::<Vec<_>>();
 if !verified.is_empty(){
  let mut paragraphs=vec![];for row in verified.iter().take(8){
   let target=decode::<Atom>(&row["target"],"conditional synthesis objective")?;let assumptions=decode::<Vec<Atom>>(&row["assumptions"],"conditional synthesis conditions")?;
   let mut stated=vec![];for a in assumptions{stated.push(render(s,&a,grant,cancel)?);}
   paragraphs.push(format!("One source-rule explanation for {} is conditional on: {}. These are independently replayed prerequisites, not established observations.",render(s,&target,grant,cancel)?,stated.join(" ")));
  }
  // Shared assumptions across alternatives can produce a new, discriminating
  // inquiry without inventing a domain fact or a physical experiment.
  let mut frequencies=BTreeMap::<String,(Atom,usize)>::new();for r in &verified{for a in decode::<Vec<Atom>>(&r["assumptions"],"hypothesis shared conditions").unwrap_or_default(){frequencies.entry(a.key()).or_insert((a,0)).1+=1;}}
  if verified.len()>1{if let Some((a,n))=frequencies.into_values().max_by_key(|(_,n)|*n).filter(|(_,n)|*n>1){paragraphs.push(format!("A useful common inquiry is {}. It occurs in {n} independently replayed alternatives, so resolving it would clarify more than one possibility.",render(s,&a,grant,cancel)?));}}
  sections.push(json!({"kind":"conditional-explanations-and-novel-inquiries","title":"Possible explanations and what would distinguish them","paragraphs":paragraphs,"worldFactsAsserted":false}));
 }
 if !learned.is_empty(){
  let mut paragraphs=vec![];
  for h in &learned{
   let count=h["heldoutExamples"].as_array().map(Vec::len).unwrap_or(0);
   let body=h["premises"].as_array().into_iter().flatten().map(|a|format!("{}{}",if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or("?"))).collect::<Vec<_>>();
   paragraphs.push(format!("A separately learned candidate mechanism connects {} to {}. It has {count} independent held-out matches in the retained source record; this is a hypothesis, not a universal or observed fact.",body.join(", "),h["conclusion"]["predicate"].as_str().unwrap_or("the outcome")));
  }
  sections.push(json!({"kind":"source-learned-mechanism-hypotheses","title":"Previously learned candidate mechanisms","paragraphs":paragraphs,"hypothesesNotUsedAsEstablishedFacts":true,"requiresIndependentTesting":true}));
 }
 let witness_ids=c.rendered.iter().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).filter_map(|r|r["belief"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>().into_iter().take(24).collect::<Vec<_>>();
 if let Some(argument)=super::argument_discourse::compose_with_claims(s,&witness_ids,&c.rendered,grant,cancel)?{plan["compositionalArgumentProof"]=argument.clone();let paragraphs=argument["rhetoricalMoves"].as_array().into_iter().flatten().filter(|r|matches!(r["operator"].as_str(),Some("logical-entailment"|"conditional-entailment"|"explicit-contrast"|"distinct-proof-routes"))).filter_map(|r|r["text"].as_str()).map(str::to_owned).collect::<Vec<_>>();if !paragraphs.is_empty(){sections.push(json!({"kind":"compositional-source-argument","title":"How the evidence supports these conclusions","paragraphs":paragraphs,"argumentProof":argument["actualProofGraph"],"causalIdentificationEstablished":false}));}}
 let mut gaps=vec![];
 for row in &c.targets{if row["actualProof"]["status"]!="supported"{if let Ok(atom)=decode::<Atom>(&row["atom"],"unresolved synthesis inquiry"){gaps.push(format!("The current evidence does not establish {}. The distinction between missing evidence and explicit contrary evidence remains important.",render(s,&atom,grant,cancel)?));}}}
 if c.rendered.is_empty()&&plan["connectedSourceEventNarrative"].is_null(){gaps.push("The retained source record does not yet contain independently supported propositions about the requested topic.".into());}
 if c.omitted>0{gaps.push(format!("The synthesis reached its current coverage bound, leaving {} lower-ranked candidate relationships outside this document.",c.omitted));}
 if !gaps.is_empty(){sections.push(json!({"kind":"uncertainty-and-next-inquiry","title":"Limits of the present evidence","paragraphs":gaps}));}
 let text=sections.iter().map(|r|format!("{}\n{}",r["title"].as_str().unwrap_or_default(),r["paragraphs"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("\n\n"))).collect::<Vec<_>>().join("\n\n");
 let mut roots=source_roots(&plan);roots.retain(|v|!v.starts_with("synthesis-hypothesis:")&&!v.starts_with("hypothetical-assumption:"));if let Some(source)=s.meaning["originalSource"].as_str(){roots.insert(source.to_owned());}roots.insert(s.source.clone());
 let report=seal(json!({"schema":SCHEMA,"originalSource":s.meaning["originalSource"],"originalObjective":s.meaning["originalObjective"],"revisionSource":s.source,"priorReportDigest":s.meaning["revisesReportDigest"],"meaning":s.meaning,"sourceRoots":roots,"knowledgeRevision":s.knowledge.revision,"sections":sections,"claimDependencies":c.rendered.iter().map(|r|json!({"atom":r["atom"],"status":if r["contraryEvidence"].as_array().is_some_and(|v|!v.is_empty()){"inconsistent"}else{"supported"}})).collect::<Vec<_>>(),"targetDependencies":c.targets.iter().map(|r|json!({"atom":r["atom"],"status":r["actualProof"]["status"]})).collect::<Vec<_>>(),"externalEffectsAuthorized":false,"worldFactsAsserted":false,"originalObjectiveModified":false}))?;
 if valid(&report){let mut rows=reports(s);rows.retain(|r|r["originalSource"]!=report["originalSource"]);rows.insert(0,report.clone());rows.truncate(MAX_REPORTS);write(s,&rows);}
 s.answers=json!({"status":"source-grounded-long-form-synthesis","originalObjective":s.meaning["originalObjective"],"argumentPlan":plan,"sections":sections,"reportDigest":report["digest"],"actualEvidenceClosureVerified":true,"allHypothesesMarkedConditional":true,"causalIdentificationEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"nativeGeneralLanguageQualified":false});
 s.responses.push(json!({"text":text,"basis":"native-source-planned-long-form-synthesis"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(())
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let topics=s.meaning["topics"].as_array().into_iter().flatten().filter_map(|r|r["entity"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let identity=digest("control.long-form-synthesis-input",&json!([s.knowledge.revision,s.meaning,s.time]))?;
 let mut c=if let Some(cp)=&s.pending{let c=decode::<Cursor>(cp,"native synthesis continuation")?;if c.identity!=identity{return Err("E_CONTINUATION: synthesis source identity".into());}c}
 else{Cursor{identity,stage:"direct".into(),position:0,claims:BTreeMap::new(),neighbors:BTreeSet::new(),targets:vec![],target_index:0,hypotheses:vec![],candidate_rows:vec![],candidate_index:0,child:None,rendered:vec![],omitted:0,scanned:0,work:0}};
 let limit=grant["work"].as_u64().unwrap_or(10000);let start=c.work;
 let max_claims=if s.meaning["revisionMode"]=="expanded-source-coverage"&&s.meaning["revisesReportDigest"].is_string(){48}else{MAX_CLAIMS};
 while c.work-start<limit&&c.stage!="complete"{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native semantic synthesis".into());}
  let remaining=limit-(c.work-start);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let resident=serde_json::to_vec(&c).map_err(|e|e.to_string())?.len()as u64*2;let available=memory.saturating_sub(resident);
  if available==0{s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident+1});break;}
  match c.stage.as_str(){
   "direct"|"related"|"contrary"=>{
    if c.position>=s.knowledge.beliefs.len(){
     if c.stage=="direct"{for row in c.claims.values(){for name in entity_mentions(&row.atom){if c.neighbors.len()<48{c.neighbors.insert(name.into());}}}c.stage="related".into();}
     else if c.stage=="related"{c.stage="contrary".into();}
     else{c.stage="targets".into();}c.position=0;continue;
    }
    let i=c.position;c.position+=1;c.work+=1;c.scanned+=1;
    let Some(b)=s.knowledge.beliefs[i].as_ref().filter(|b|b.valid.contains(s.time)&&!b.epistemic.conditional())else{continue;};
    if b.atom.predicate.starts_with("event_"){continue;}
    if c.stage=="direct"&&touches(&b.atom,&topics){let score=24+entity_mentions(&b.atom).filter(|v|topics.contains(*v)).count() as u32*4;insert(&mut c,b,true,score,max_claims);}
    else if c.stage=="related"&&!touches(&b.atom,&topics)&&touches(&b.atom,&c.neighbors){insert(&mut c,b,false,8,max_claims);}
    else if c.stage=="contrary"{if let Some(r)=c.claims.get_mut(&b.atom.opposite().key()){if r.contrary.len()<4{r.contrary.push(witness(b));}}}
   },
    "targets"=>{let(rows,used)=targets(s,&c.claims,&topics,remaining.min(512),cancel)?;c.targets=rows;c.stage="target-proof".into();c.work+=used.max(1);},
   "target-proof"=>{
    if c.target_index>=c.targets.len(){c.stage="abduce".into();c.target_index=0;continue;}
    let atom=decode::<Atom>(&c.targets[c.target_index]["atom"],"source synthesis actual query")?;
    let result=query::execute(&s.knowledge,&[atom],s.time,c.child.as_ref(),&json!({"work":remaining,"memoryBytes":available}),Projection::Bindings,None,cancel)?;
    let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);c.work+=if result["complete"]==true{used.max(1)}else{used};
    if result["complete"]!=true{c.child=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();break;}
    c.targets[c.target_index]["actualProof"]=result["answer"].clone();c.child=None;c.target_index+=1;
   },
   "abduce"=>{
    if c.target_index>=c.targets.len(){c.stage="render".into();c.position=0;continue;}
    if c.targets[c.target_index]["actualProof"]["status"]!="unknown"{c.target_index+=1;c.work+=1;continue;}
    let atom=decode::<Atom>(&c.targets[c.target_index]["atom"],"synthesis inquiry target")?;
    let mut request=json!({"operation":"cognition.semantic.abduce","query":[atom],"facts":s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)).collect::<Vec<_>>(),"rules":s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()).collect::<Vec<_>>(),"time":s.time,"workGrant":remaining,"memoryBytes":available/2});
    if let Some(cp)=&c.child{request["checkpoint"]=cp.clone();}
    let result=semantic::execute_cancelable(&request,cancel)?;let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);c.work+=if result["complete"]==true{used.max(1)}else{used};
    if result["complete"]!=true{c.child=Some(result["checkpoint"].clone());s.blocker=result["reason"].clone();break;}
    c.child=None;c.candidate_rows=hypotheses(s,&atom,&result);c.candidate_index=0;c.stage="qualify".into();
   },
   "qualify"=>{
    let Some(row)=c.candidate_rows.get(c.candidate_index).cloned()else{c.target_index+=1;c.candidate_rows.clear();c.stage="abduce".into();continue;};
    let mut request=json!({"operation":"cognition.semantic.hypothetical","knowledge":s.knowledge,"query":[row["target"]],"assumptions":row["assumptions"],"time":s.time,"sourceRoot":format!("synthesis-hypothesis:{}",digest("control.synthesis-hypothesis",&row)?),"grant":{"work":remaining,"memoryBytes":available}});
    if let Some(cp)=&c.child{request=json!({"operation":"cognition.semantic.hypothetical","checkpoint":cp,"grant":{"work":remaining,"memoryBytes":available}});}
    let result=semantic::execute_cancelable(&request,cancel)?;let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);c.work+=if result["complete"]==true{used.max(1)}else{used};
    if result["complete"]!=true{if result["state"]=="blocked"{c.child=None;c.candidate_index+=1;continue;}c.child=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();break;}
    let qualified=result["baseModified"]==false&&result["alternative"]["closureComplete"]==true&&result["alternative"]["conditionalSolutions"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|r["contraryEvidence"].as_array().is_none_or(Vec::is_empty)));
    let mut r=row;r["independentlyVerifiedConditionalRoute"]=json!(qualified);r["conditionalProof"]=result["alternative"].clone();r["actualProof"]=result["factual"].clone();c.hypotheses.push(r);c.child=None;c.candidate_index+=1;
   },
   "render"=>{
    let mut ordered=c.claims.values().collect::<Vec<_>>();ordered.sort_by(|a,b|b.score.cmp(&a.score).then(a.atom.key().cmp(&b.atom.key())));
    let Some(row)=ordered.get(c.position)else{c.stage="complete".into();continue;};
    let mut text=render(s,&row.atom,grant,cancel)?;if !row.contrary.is_empty(){text=format!("Conflicting source evidence concerns: {text}");}
    c.rendered.push(json!({"atom":row.atom,"text":text,"direct":row.direct,"evidence":row.evidence,"contraryEvidence":row.contrary,"proofPath":proof_path(s,row)}));c.position+=1;c.work+=1;
   },_=>return Err("E_STATE: native semantic synthesis stage".into())
  }
 }
 experience(s,"language.native-long-form-synthesis",c.work-start,(c.stage=="complete").then_some(true),Value::Null);
 if c.stage=="complete"{finish_report(s,&c,grant,cancel)}else{s.pending=Some(encode(&c)?);Ok(())}
}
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
 if !updates.is_empty(){write(s,&rows);s.answers["longFormSynthesisReassessment"]=json!(updates);s.responses.push(json!({"text":"That source change also affects the evidence behind one of your earlier analyses. I preserved the original document and marked its affected claims for revision.","basis":"actual-source-synthesis-reassessment"}));}
 if remaining<budget{experience(s,"language.reassess-source-analysis",budget-remaining,Some(true),Value::Null);}Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{reports(s).iter().flat_map(source_roots).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut out=vec![];for mut r in reports(s){if r["originalSource"].as_str().is_some_and(|v|removed.contains(v)){continue;}
  if !source_roots(&r).is_disjoint(removed){for key in ["sections","claimDependencies","targetDependencies","lastReassessment","sourceRoots"]{r.as_object_mut().map(|m|m.remove(key));}r["requiresRevisionAfterSourceWithdrawal"]=json!(true);}
  if let Ok(r)=seal(r){if valid(&r){out.push(r);}}
 }json!(out)
}
