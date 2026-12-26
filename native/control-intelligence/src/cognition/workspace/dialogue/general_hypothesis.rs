//! General connected mechanism induction. Search arbitrary source relation
//! motifs (chains, forks, guarded joins, negative premises) rather than one
//! predefined two-edge pattern. Freeze independently sourced fit motifs,
//! replay the generalized variable bindings against unseen actual evidence,
//! and retain discriminating observations without asserting candidate laws.
use super::*;
const FIELD:&str="sourceGeneralHypotheses";
const SCHEMA:&str="asterion.control.general-source-hypothesis/1";
const MAX_FACTS:usize=768;const MAX_HEADS:usize=384;const MAX_MOTIFS:usize=96;const MAX_RULES:usize=256;const MAX_VALIDATE:usize=32;const MAX_JOIN:usize=512;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Observation{identity:String,atom:Atom,roots:BTreeSet<String>,structural_roots:BTreeSet<String>,original_atom:Atom}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Pattern{premises:Vec<Atom>,conclusion:Atom,distinct_roles:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Candidate{pattern:Pattern,fit:Vec<Value>,fit_ids:BTreeSet<String>,fit_roots:BTreeSet<String>,heldout:Vec<Value>,heldout_ids:BTreeSet<String>,heldout_roots:BTreeSet<String>,contrary:Vec<Value>,predictions:Vec<Value>,unknown:usize,overlap:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct MatchRow{bindings:Bindings,facts:Vec<usize>}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{
 revision:String,stage:String,position:usize,obs:Vec<Observation>,adj:BTreeMap<String,Vec<usize>>,by_relation:BTreeMap<String,Vec<usize>>,by_key:BTreeMap<String,Vec<usize>>,held:BTreeSet<String>,
 heads:Vec<usize>,head_index:usize,motifs:Vec<Vec<usize>>,motif_pos:usize,motif_seen:BTreeSet<String>,
 candidates:BTreeMap<String,Candidate>,ordered:Vec<String>,eval:usize,premise:usize,row:usize,fact:usize,matches:Vec<MatchRow>,next:Vec<MatchRow>,result_pos:usize,
 omitted:usize,work:u64,
}
fn blank(revision:String)->Cursor{Cursor{revision,stage:"scan".into(),position:0,obs:vec![],adj:BTreeMap::new(),by_relation:BTreeMap::new(),by_key:BTreeMap::new(),held:BTreeSet::new(),heads:vec![],head_index:0,motifs:vec![],motif_pos:0,motif_seen:BTreeSet::new(),candidates:BTreeMap::new(),ordered:vec![],eval:0,premise:0,row:0,fact:0,matches:vec![],next:vec![],result_pos:0,omitted:0,work:0}}
fn entities(a:&Atom)->impl Iterator<Item=&str>{a.arguments.iter().enumerate().filter(move |(i,_)|!(a.predicate=="be"&&*i==1)).filter_map(|(_,v)|v.as_str()).filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"))}
fn eligible(a:&Atom)->bool{!a.arguments.is_empty()&&a.arguments.len()<=4&&a.arguments.iter().all(|v|v.is_string()||v.is_number()||v.is_boolean())&&!a.predicate.starts_with("event_")&&entities(a).next().is_some()}
fn anchor(a:&Atom)->Option<&str>{entities(a).next()}
fn held(name:&str)->bool{name.bytes().fold(14695981039346656037u64,|h,b|(h^u64::from(b)).wrapping_mul(1099511628211))%3==0}
fn rel(a:&Atom)->String{json!([a.predicate,a.arguments.len(),a.negative]).to_string()}
fn observation(s:&Interaction,f:&Fact)->Option<Observation>{
 if f.epistemic.conditional()||!f.valid.contains(s.time)||!eligible(&f.atom){return None;}
 let projected=s.discourse["sourceRoleProjectionState"]["receipts"].as_array().into_iter().flatten().find(|r|r["originalFactId"]==f.id&&r["ruleId"].as_str().is_some_and(|id|s.knowledge.rules.iter().any(|rule|rule.id==id)&&s.knowledge.beliefs.iter().flatten().any(|b|b.rule.as_deref()==Some(id)&&json!(b.atom)==r["canonicalAtom"])));
 let (atom,structural_roots)=if let Some(r)=projected{
  let a=decode::<Atom>(&r["canonicalAtom"],"actual projected source observation").ok()?;
  let roots=r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|!f.sources.iter().any(|id|id==*v)).map(str::to_owned).collect();(a,roots)
 }else{(f.atom.clone(),BTreeSet::new())};
 Some(Observation{identity:f.id.clone(),atom,roots:f.sources.iter().cloned().collect(),structural_roots,original_atom:f.atom.clone()})
}
fn evidence(o:&Observation)->Value{json!({"actualFactId":o.identity,"atom":o.atom,"actualObservationRoots":o.roots,"fixedRoleMappingRoots":o.structural_roots,"originalAtom":o.original_atom})}
fn index(c:&mut Cursor){
 for(i,o)in c.obs.iter().enumerate(){
  c.by_key.entry(o.atom.key()).or_default().push(i);c.by_relation.entry(rel(&o.atom)).or_default().push(i);
  for x in entities(&o.atom){c.adj.entry(x.to_owned()).or_default().push(i);if held(x){c.held.insert(x.into());}}
  if o.atom.predicate!="be"&&!anchor(&o.atom).is_some_and(held)&&c.heads.len()<MAX_HEADS{c.heads.push(i);}
 }
}
fn rename(a:&Atom,map:&BTreeMap<String,String>)->Atom{let mut b=a.clone();for(i,v)in b.arguments.iter_mut().enumerate(){if b.predicate=="be"&&i==1{continue;}if let Some(key)=v.as_str().and_then(|v|map.get(v)){*v=json!({"var":key});}}b}
fn variables(a:&Atom)->BTreeSet<String>{a.arguments.iter().flat_map(semantic::variables).collect()}
fn connected(premises:&[Atom],head:&Atom)->bool{
 let wanted=variables(head);let Some(first)=wanted.first()else{return false;};let mut reachable=BTreeSet::from([first.clone()]);
 for _ in 0..12{let before=reachable.clone();for a in premises{let vars=variables(a);if !vars.is_disjoint(&before){reachable.extend(vars);}}if reachable==before{break;}}
 wanted.is_subset(&reachable)&&premises.iter().all(|a|!variables(a).is_disjoint(&reachable))
}
fn permutations(v:&[String],prefix:&mut Vec<String>,out:&mut Vec<Vec<String>>){if prefix.len()==v.len(){out.push(prefix.clone());return;}for value in v{if !prefix.contains(value){prefix.push(value.clone());permutations(v,prefix,out);prefix.pop();}}}
/// Alpha-normalize arbitrary connected motifs. Class labels remain literal
/// type constraints, explicit negative premises retain their polarity, and
/// every head variable must be bound in the original premise graph.
fn generalize(c:&Cursor,head:usize,body:&[usize])->Option<Pattern>{
 let h=&c.obs.get(head)?.atom;let mut fixed=BTreeMap::new();for name in entities(h){let next=fixed.len();fixed.entry(name.to_owned()).or_insert_with(||format!("h{next}"));}
 let mut extras=BTreeSet::new();for &i in body{for x in entities(&c.obs.get(i)?.atom){if !fixed.contains_key(x){extras.insert(x.to_owned());}}}
 if extras.len()>3{return None;}
 let mut permutations_out=vec![];permutations(&extras.into_iter().collect::<Vec<_>>(),&mut vec![],&mut permutations_out);
 let mut best=BTreeMap::new();
 for order in permutations_out{let mut map=fixed.clone();for(i,x)in order.into_iter().enumerate(){map.insert(x,format!("m{i}"));}
  let conclusion=rename(h,&map);let mut premises=body.iter().map(|&i|rename(&c.obs[i].atom,&map)).collect::<Vec<_>>();premises.sort_by_key(Atom::key);premises.dedup();
  if premises.len()!=body.len()||premises.contains(&conclusion)||premises.contains(&conclusion.opposite())||premises.iter().any(|a|premises.contains(&a.opposite()))||!connected(&premises,&conclusion){continue;}
  let bound=premises.iter().flat_map(variables).collect::<BTreeSet<_>>();if !variables(&conclusion).is_subset(&bound){continue;}
  let key=json!([premises,conclusion]).to_string();best.entry(key).or_insert(Pattern{premises,conclusion,distinct_roles:bound});
 }best.into_values().next()
}
fn fit(c:&mut Cursor,head:usize,body:&[usize]){
 let Some(pattern)=generalize(c,head,body)else{return;};let key=json!([pattern.premises,pattern.conclusion]).to_string();
 if !c.candidates.contains_key(&key){
  let same=c.candidates.values().filter(|v|v.pattern.premises.len()==pattern.premises.len()).count();
  let budget=if pattern.premises.len()==1{64}else{96};
  if c.candidates.len()>=MAX_RULES||same>=budget{c.omitted+=1;return;}
 }
 let h=&c.obs[head];if c.by_key.contains_key(&h.atom.opposite().key()){return;}
 let mut roots=h.roots.clone();let mut witnesses=vec![evidence(h)];for&i in body{roots.extend(c.obs[i].roots.iter().cloned());witnesses.push(evidence(&c.obs[i]));}
 let head_key=h.atom.key();let candidate=c.candidates.entry(key).or_insert(Candidate{pattern,fit:vec![],fit_ids:BTreeSet::new(),fit_roots:BTreeSet::new(),heldout:vec![],heldout_ids:BTreeSet::new(),heldout_roots:BTreeSet::new(),contrary:vec![],predictions:vec![],unknown:0,overlap:0});
 if candidate.fit.len()<8&&roots.is_disjoint(&candidate.fit_roots)&&candidate.fit_ids.insert(head_key){candidate.fit_roots.extend(roots.iter().cloned());candidate.fit.push(json!({"head":h.atom,"actualObservationRoots":roots,"witnesses":witnesses}));}
}
fn fit_neighbors(c:&Cursor,head:usize,body:&[usize])->Vec<usize>{
 let mut participants=entities(&c.obs[head].atom).map(str::to_owned).collect::<BTreeSet<_>>();for&i in body{participants.extend(entities(&c.obs[i].atom).map(str::to_owned));}
 let mut choices=participants.iter().flat_map(|x|c.adj.get(x).into_iter().flatten().copied()).filter(|&i|i!=head&&!body.contains(&i)&&!anchor(&c.obs[i].atom).is_some_and(held)&&c.obs[i].atom!=c.obs[head].atom.opposite()&&!c.by_key.contains_key(&c.obs[i].atom.opposite().key())).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 // Structural rather than topic-specific priority; guards and connected
 // relational edges are both candidates, never supplied expected outputs.
 choices.sort_by_key(|&i|(c.obs[i].atom.predicate=="be",c.obs[i].atom.key()));choices.truncate(24);choices
}
fn validate_row(c:&mut Cursor,key:&str,row:&MatchRow)->Result<(),String>{
 let pattern=c.candidates.get(key).ok_or("E_HYPOTHESIS: missing candidate")?.pattern.clone();
 let mut role_values=BTreeSet::new();
 for name in &pattern.distinct_roles{let Some(value)=row.bindings.get(name)else{return Ok(());};if !role_values.insert(value.to_string()){return Ok(());}}
 let head=semantic::substitute_atom(&pattern.conclusion,&row.bindings)?;if head.validate(true).is_err(){return Ok(());}
 let positive=c.by_key.get(&head.key()).cloned().unwrap_or_default();let negative=c.by_key.get(&head.opposite().key()).cloned().unwrap_or_default();
 let mut roots=BTreeSet::new();let mut witnesses=vec![];for&i in &row.facts{roots.extend(c.obs[i].roots.iter().cloned());witnesses.push(evidence(&c.obs[i]));}
 if !negative.is_empty(){
  let candidate=c.candidates.get_mut(key).unwrap();for i in negative.into_iter().take(2){if candidate.contrary.len()<8{let mut proof=witnesses.clone();proof.push(evidence(&c.obs[i]));let item=json!({"head":head,"binding":row.bindings,"witnesses":proof,"explicitOppositeObserved":true,"conflictingPositiveAlsoObserved":!positive.is_empty()});if !candidate.contrary.contains(&item){candidate.contrary.push(item);}}}return Ok(());
 }
 if positive.is_empty(){let candidate=c.candidates.get_mut(key).unwrap();candidate.unknown+=1;if candidate.predictions.len()<8&&!candidate.predictions.iter().any(|v|v["atom"]==json!(head)){candidate.predictions.push(json!({"atom":head,"bindings":row.bindings,"actualPremiseWitnesses":witnesses,"actualObservationRoots":roots,"predictionNotFact":true}));}return Ok(());}
 if !anchor(&head).is_some_and(held){return Ok(());}
 for i in positive{let mut all=roots.clone();all.extend(c.obs[i].roots.iter().cloned());let candidate=c.candidates.get_mut(key).unwrap();
  if candidate.heldout.len()<8&&all.is_disjoint(&candidate.fit_roots)&&all.is_disjoint(&candidate.heldout_roots)&&candidate.heldout_ids.insert(head.key()){
   candidate.heldout_roots.extend(all.iter().cloned());let mut proof=witnesses.clone();proof.push(evidence(&c.obs[i]));candidate.heldout.push(json!({"head":head,"binding":row.bindings,"actualObservationRoots":all,"witnesses":proof}));break;
  }else{candidate.overlap+=1;}
 }Ok(())
}
fn reset_match(c:&mut Cursor){c.premise=0;c.row=0;c.fact=0;c.result_pos=0;c.matches=vec![MatchRow{bindings:Bindings::new(),facts:vec![]}];c.next.clear();}
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();if let Some(o)=r.as_object_mut(){o.remove("digest");}digest("control.source-general-hypothesis",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["ruleActivated"]==false&&v["externalEffectsAuthorized"]==false&&v["originalSource"].as_str().is_some_and(registered_utterance)&&serde_json::to_vec(v).is_ok_and(|v|v.len()<=96<<10)}
fn retained(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).take(24).cloned().collect()}
fn retain(s:&mut Interaction,mut new:Vec<Value>){let mut old=retained(s);old.retain(|v|!new.iter().any(|r|r["hypothesisIdentity"]==v["hypothesisIdentity"]));new.extend(old);new.truncate(24);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(new);}
fn status(c:&Candidate)->&'static str{if !c.contrary.is_empty(){"refuted"}else if !c.heldout.is_empty(){"source-disjoint-validated-hypothesis"}else{"hypothesis-awaiting-independent-evidence"}}
fn suggestion_text(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<String,String>{
 if matches!(s.language.as_str(),"fr"|"de"){
  let prefix=format!("{}:",s.language);if a.predicate.starts_with(prefix.as_str()){if let Some(r)=foreign_roles::render_original_atom(s,a,grant,cancel)?{if let Some(text)=r["text"].as_str(){return Ok(text.into());}}}
  let mappings=role_equivalence_learning::correction_candidates(s,a,cancel).into_iter().filter(|v|v["atom"]["predicate"].as_str().is_some_and(|p|p.starts_with(prefix.as_str()))).collect::<Vec<_>>();
  if mappings.len()==1{let target=decode::<Atom>(&mappings[0]["atom"],"source-qualified native output mapping")?;if let Some(r)=foreign_roles::render_original_atom(s,&target,grant,cancel)?{if let Some(text)=r["text"].as_str(){return Ok(text.into());}}}
 }
 if let Some(text)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(text);}
 Ok(format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ")))
}
/// Native speech-act qualification, independent of domain examples. A
/// source-trained lexical hypothesis/discovery cue initiates actual learning.
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"|"fr"|"de")||s.text.len()>1024{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/2<min{return Ok(false);}
 let words=s.text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphabetic()).to_lowercase()).filter(|w|!w.is_empty()).collect::<Vec<_>>();
 if matches!(s.language.as_str(),"en"|"auto")&&!words.iter().any(|w|w.starts_with("hypoth")||w.starts_with("generali")||w.starts_with("regular")||w.starts_with("régular")||w.starts_with("conject")){return Ok(false);}
 let mut language=s.language.clone();if matches!(language.as_str(),"auto"|"en"){let selection=automatic_language::candidates(s,grant)?;if selection.languages.len()==1&&matches!(selection.languages[0].as_str(),"fr"|"de"){language=selection.languages[0].clone();}else{language="en".into();}}
 let mut witnesses=vec![];let mut contract=Value::Null;
 if language=="en"{
  if !words.iter().any(|w|w.starts_with("hypoth")||w.starts_with("generali")||w.starts_with("regular")||w.starts_with("conject")){return Ok(false);}
  let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
  let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);
  let mut concepts=BTreeSet::new();for(a,p)in [("hypothesis","n"),("regularity","n"),("generalization","n"),("hypothesize","v"),("generalize","v")]{concepts.extend(bank.original_candidates(a,p,cancel)?.into_keys());}
  let g=control_language_structure::analyze(model,&s.text,memory,cancel)?;contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,&g,&Value::Null).unwrap_or(Value::Null);
  for n in g["tokens"].as_array().into_iter().flatten(){let w=n["surface"].as_str().unwrap_or_default();let part=match n["partOfSpeech"].as_str(){Some("VERB")=>"v",Some("NOUN")=>"n",_=>continue};let mut forms=BTreeSet::from([w.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(w));}
   for form in forms{let ids=bank.original_candidates(&form,part,cancel)?.into_keys().collect::<BTreeSet<_>>();let shared=ids.intersection(&concepts).cloned().collect::<Vec<_>>();if !shared.is_empty(){witnesses.push(json!({"originalToken":w,"sourceSpan":n["byteSpan"],"sharedOriginalConcepts":shared,"nativeStructureRole":n["relation"]}));}}
  }
 }else{
  let pack=match control_language_structure::multilingual_pack::get(&language,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
  let g=control_language_structure::analyze(&pack.model,&s.text,memory,cancel)?;contract=control_language_structure::objective::source_contract_from_graph(&pack.model,&s.text,&g,&Value::Null).unwrap_or(Value::Null);let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
  for n in g["tokens"].as_array().into_iter().flatten().filter(|n|matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"VERB"))){
   let w=n["surface"].as_str().unwrap_or_default();let mut forms=BTreeSet::from([w.to_lowercase()]);if let Some(space)=&pack.model.semantic{forms.extend(space.lemmas(w));}
   for form in forms{for sense in bank.english_senses(&language,&form,None,cancel)?{if sense["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|w|matches!(w.to_lowercase().as_str(),"hypothesis"|"hypothesize"|"regularity"|"generalization"|"generalize")){witnesses.push(json!({"originalToken":w,"sourceSpan":n["byteSpan"],"interlingualOriginalSense":sense,"nativeStructureRole":n["relation"]}));}}}
  }
 }
 if witnesses.is_empty(){return Ok(false);}
 // Require a genuine request for hypotheses rather than a topic mention or
 // owner assertion about an existing hypothesis.
 if !s.text.trim_end().ends_with('?')&&!words.first().is_some_and(|v|matches!(v.as_str(),"discover"|"form"|"infer"|"generate"|"propose"|"hypothesize"|"generalize")){return Ok(false);}
 s.language=language;s.meaning=json!({"act":"general-hypothesis-formation","composition":SCHEMA,"originalObjective":s.text,"sourceIntentWitnesses":witnesses,"sourceObligationContract":contract,"sourceGraphInduction":true,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;Ok(true)
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let mut c=if let Some(cp)=&s.pending{let c=decode::<Cursor>(cp,"general hypothesis continuation")?;if c.revision!=s.knowledge.revision{return Err("E_CONTINUATION: hypothesis source revision".into());}c}else{blank(s.knowledge.revision.clone())};
 let limit=grant["work"].as_u64().unwrap_or(10000);let start=c.work;
 while c.work-start<limit&&c.stage!="complete"{
  if c.work%128==0{
   let bytes=serde_json::to_vec(&c).map_err(|e|e.to_string())?.len()as u64*2;
   if bytes>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.pending=Some(encode(&c)?);s.blocker=json!({"kind":"memory","minimumMemoryBytes":bytes});return Ok(());}
  }
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source mechanism induction".into());}
  match c.stage.as_str(){
   "scan"=>{if c.position>=s.knowledge.bases.len(){index(&mut c);c.stage="mine".into();continue;}
    let f=&s.knowledge.bases[c.position];c.position+=1;c.work+=1;if let Some(o)=observation(s,f){if c.obs.len()<MAX_FACTS{c.obs.push(o);}else{c.omitted+=1;}}
   },
   "mine"=>{
    let Some(&head)=c.heads.get(c.head_index)else{let mut ranked=c.candidates.iter().filter(|(_,r)|r.fit_ids.len()>=2).map(|(k,r)|(k.clone(),r.fit_ids.len(),r.pattern.premises.len())).collect::<Vec<_>>();
     ranked.sort_by(|a,b|b.1.cmp(&a.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
     let mut chosen=BTreeSet::new();for(depth,quota)in [(1,8),(2,12),(3,12)]{for row in ranked.iter().filter(|r|r.2==depth).take(quota){chosen.insert(row.0.clone());}}
     for row in &ranked{if chosen.len()>=MAX_VALIDATE{break;}chosen.insert(row.0.clone());}
     c.omitted+=ranked.len().saturating_sub(chosen.len());c.ordered=ranked.into_iter().filter(|r|chosen.contains(&r.0)).map(|r|r.0).collect();c.stage="join".into();reset_match(&mut c);continue;};
    if c.motifs.is_empty(){c.motifs.push(vec![]);}
    if c.motif_pos>=c.motifs.len(){c.head_index+=1;c.motif_pos=0;c.motifs.clear();c.motif_seen.clear();continue;}
    let body=c.motifs[c.motif_pos].clone();c.motif_pos+=1;c.work+=1;if !body.is_empty(){fit(&mut c,head,&body);}
    if body.len()<3{for i in fit_neighbors(&c,head,&body){let mut next=body.clone();next.push(i);next.sort();let key=json!(next).to_string();if c.motif_seen.insert(key){let at_depth=c.motifs.iter().filter(|m|m.len()==next.len()).count();let depth_limit=if next.len()==1{24}else{35};if c.motifs.len()<MAX_MOTIFS&&at_depth<depth_limit{c.motifs.push(next);}else{c.omitted+=1;}}}}
   },
   "join"=>{
    let Some(key)=c.ordered.get(c.eval).cloned()else{c.stage="complete".into();continue;};let pattern=c.candidates[&key].pattern.clone();
    if c.premise>=pattern.premises.len(){c.stage="evaluate".into();c.result_pos=0;continue;}
    let q=&pattern.premises[c.premise];let candidates=c.by_relation.get(&rel(q)).map(Vec::as_slice).unwrap_or(&[]);
    if c.row>=c.matches.len(){c.matches=std::mem::take(&mut c.next);c.premise+=1;c.row=0;c.fact=0;continue;}
    if c.fact>=candidates.len(){c.row+=1;c.fact=0;c.work+=1;continue;}
    let i=candidates[c.fact];c.fact+=1;c.work+=1;let original=&c.matches[c.row];let fact=&c.obs[i];
    if c.by_key.contains_key(&fact.atom.opposite().key()){continue;}
    let mut binding=original.bindings.clone();if semantic::unify_atom(q,&fact.atom,&mut binding)?{let mut facts=original.facts.clone();facts.push(i);if c.next.len()<MAX_JOIN{c.next.push(MatchRow{bindings:binding,facts});}else{c.omitted+=1;}}
   },
   "evaluate"=>{
    let key=c.ordered[c.eval].clone();if c.result_pos>=c.matches.len(){c.eval+=1;c.stage="join".into();reset_match(&mut c);continue;}
    let row=c.matches[c.result_pos].clone();c.result_pos+=1;c.work+=1;validate_row(&mut c,&key,&row)?;
   },_=>return Err("E_STATE: general hypothesis stage".into())
  }
 }
 experience(s,"semantic.general-source-mechanism-induction",c.work-start,(c.stage=="complete").then_some(true),Value::Null);
 if c.stage!="complete"{s.pending=Some(encode(&c)?);s.blocker=json!({"kind":"primitive-grant","workCompleted":c.work-start});return Ok(());}
 let mut records=vec![];
 for key in &c.ordered{let r=&c.candidates[key];let id=digest("control.general-hypothesis-pattern",&json!(r.pattern))?;
  let record=seal(json!({"schema":SCHEMA,"hypothesisIdentity":id,"originalSource":s.source,"status":status(r),"premises":r.pattern.premises,"conclusion":r.pattern.conclusion,"sourceDistinctRoleVariables":r.pattern.distinct_roles,"fitExamples":r.fit,"fitObservationRoots":r.fit_roots,"heldoutExamples":r.heldout,"heldoutObservationRoots":r.heldout_roots,"explicitContraryEvidence":r.contrary,"proposedObservationCases":r.predictions,"unknownPredictions":r.unknown,"overlappingValidationExcluded":r.overlap,"ruleActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
  if valid(&record){records.push(record);}
 }
 records.sort_by(|a,b|{let rank=|r:&Value|match r["status"].as_str(){Some("source-disjoint-validated-hypothesis")=>2,Some("refuted")=>0,_=>1};rank(b).cmp(&rank(a)).then(b["heldoutExamples"].as_array().map(Vec::len).cmp(&a["heldoutExamples"].as_array().map(Vec::len)))});
 let mut inquiries=BTreeMap::<String,Value>::new();
 for r in records.iter().filter(|r|r["status"]!="refuted"){for p in r["proposedObservationCases"].as_array().into_iter().flatten(){
  let Ok(a)=decode::<Atom>(&p["atom"],"new observation proposal")else{continue;};let key=a.opposite().key();
  if let Some(other)=inquiries.get(&key).cloned(){inquiries.insert(a.key(),json!({"atom":a,"kind":"discriminating-opposite-predictions","hypothesisIdentities":[r["hypothesisIdentity"],other["hypothesisIdentity"]],"originalPremiseWitnesses":p["actualPremiseWitnesses"],"actualObservationRequired":true}));}
  else{inquiries.entry(a.key()).or_insert(json!({"atom":a,"kind":"unknown-source-qualified-prediction","hypothesisIdentity":r["hypothesisIdentity"],"originalPremiseWitnesses":p["actualPremiseWitnesses"],"actualObservationRequired":true}));}
 }}
 let mut suggestions=inquiries.into_values().collect::<Vec<_>>();suggestions.sort_by_key(|r|(r["kind"]!="discriminating-opposite-predictions",r["atom"].to_string()));suggestions.truncate(12);
 let validated=records.iter().filter(|r|r["status"]=="source-disjoint-validated-hypothesis").count();
 let mut text=if s.language=="fr"{format!("J’ai formulé {} hypothèses à partir des relations observées. {} disposent d’exemples indépendants; aucune n’est une loi établie.",records.len(),validated)}else if s.language=="de"{format!("Ich habe {} Hypothesen aus beobachteten Beziehungen abgeleitet. {} besitzen unabhängige Beispiele; keine ist ein gesichertes Gesetz.",records.len(),validated)}else{format!("I formed {} connected relationship hypotheses from actual observations; {} have independent held-out support. None has been installed as an established rule.",records.len(),validated)};
 for r in records.iter().take(4){let predicates=r["premises"].as_array().into_iter().flatten().map(|a|format!("{}{}",if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or("?"))).collect::<Vec<_>>();text.push_str(&format!("\n{} ⇒ {} ({}).",predicates.join(" + "),r["conclusion"]["predicate"].as_str().unwrap_or("?"),r["status"].as_str().unwrap_or("hypothesis")));}
 for p in suggestions.iter().take(3){let atom=decode::<Atom>(&p["atom"],"proposed source observation")?;text.push_str(&format!("\n{} {}",if s.language=="fr"{"Une observation à vérifier :"}else if s.language=="de"{"Eine zu prüfende Beobachtung:"}else{"A useful independent observation to investigate:"},suggestion_text(s,&atom,grant,cancel)?));}
 retain(s,records.clone());s.answers=json!({"status":"source-general-hypotheses-formed","originalSourceObligationContract":s.meaning["sourceObligationContract"],"sourceCoverageNotIndependentFulfillment":true,"hypotheses":records,"proposedObservationCases":suggestions,"distinctConnectedMechanismsSearched":c.candidates.len(),"originalObservationsExamined":c.obs.len(),"boundedSearchOmissions":c.omitted,"heldoutNotUsedForCandidateFormation":true,"unknownIsNotFalse":true,"hypothesesAreFacts":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.pending=None;s.phase="done".into();s.blocker=Value::Null;Ok(())
}
/// New actual owner evidence tests frozen predictions rather than refitting
/// them around the result. Preserve their original source proofs and scope.
pub(super) fn observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||!s.knowledge.complete()||s.meaning["act"]!="assert"||!registered_utterance(&s.source){return Ok(());}
 let mut records=retained(s);let new=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)&&!f.epistemic.conditional()).filter_map(|f|observation(s,f)).collect::<Vec<_>>();
 let mut updates=vec![];let mut remaining=budget;let scan=s.knowledge.beliefs.len().max(1)as u64;
 let mut superseded=s.revision_receipt["supersededFacts"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();superseded.extend(s.revision_receipt["supersededFact"].as_str().map(str::to_owned));
 for r in &mut records{if cancel.load(Ordering::Acquire)||remaining<scan{break;}
  for id in &superseded{
   let old_fit=r["fitExamples"].as_array().map(Vec::len).unwrap_or(0);let old_held=r["heldoutExamples"].as_array().map(Vec::len).unwrap_or(0);
   for key in ["fitExamples","heldoutExamples","explicitContraryEvidence"]{if let Some(rows)=r[key].as_array_mut(){rows.retain(|v|!v["witnesses"].as_array().into_iter().flatten().any(|w|w["actualFactId"]==*id));}}
   if let Some(rows)=r["proposedObservationCases"].as_array_mut(){rows.retain(|v|!v["actualPremiseWitnesses"].as_array().into_iter().flatten().any(|w|w["actualFactId"]==*id));}
   let fit_count=r["fitExamples"].as_array().map(Vec::len).unwrap_or(0);let held_count=r["heldoutExamples"].as_array().map(Vec::len).unwrap_or(0);
   if fit_count!=old_fit||held_count!=old_held{
    r["status"]=json!(if fit_count<2{"hypothesis-requires-refit"}else{"hypothesis-awaiting-independent-evidence"});r["invalidatedOriginalObservation"]=json!(id);
    r["fitObservationRoots"]=json!(actual_roots_in(&r["fitExamples"]));r["heldoutObservationRoots"]=json!(actual_roots_in(&r["heldoutExamples"]));
    if let Ok(updated)=seal(r.clone()){*r=updated;updates.push(json!({"hypothesisIdentity":r["hypothesisIdentity"],"status":r["status"],"invalidatedOriginalObservation":id,"ruleActivated":false}));}
   }
  }
  if r["status"]=="hypothesis-requires-refit"{continue;}

  let mut fit=actual_roots_in(&r["newIndependentObservationEvaluation"]);fit.extend(r["fitObservationRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));fit.extend(r["heldoutObservationRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  let mut observations=vec![];
  for p in r["proposedObservationCases"].as_array().into_iter().flatten(){
   let Ok(atom)=decode::<Atom>(&p["atom"],"frozen prediction")else{continue;};
   for actual in new.iter().filter(|a|a.atom==atom||a.atom==atom.opposite()){
    if actual.roots.iter().any(|v|fit.contains(v)){continue;}
    let premises=p["actualPremiseWitnesses"].as_array().cloned().unwrap_or_default();let mut verified=true;
    for premise in premises{if remaining<scan{verified=false;break;}let Ok(a)=decode::<Atom>(&premise["atom"],"frozen predicted premise")else{verified=false;break;};let proof=s.knowledge.query(&a,s.time)?;remaining-=scan;if proof["status"]!="supported"{verified=false;break;}}
    if !verified{continue;}observations.push(json!({"prediction":atom,"actualObservation":evidence(actual),"supportsPrediction":actual.atom==atom,"frozenPremisesReverified":true,"newSource":s.source}));
   }
  }
  if observations.is_empty(){continue;}
  if observations.iter().any(|v|v["supportsPrediction"]==false){r["status"]=json!("refuted");}
  else if r["status"]!="refuted"{r["status"]=json!("new-independent-prediction-supported");}
  let mut history=r["newIndependentObservationEvaluation"].as_array().cloned().unwrap_or_default();history.extend(observations.clone());if history.len()>24{history.drain(0..history.len()-24);}r["newIndependentObservationEvaluation"]=json!(history);if let Ok(updated)=seal(r.clone()){*r=updated;updates.push(json!({"hypothesisIdentity":r["hypothesisIdentity"],"status":r["status"],"actualObservationEvaluation":observations,"ruleActivated":false}));}
 }
 if !updates.is_empty(){retain(s,records);s.answers["generalHypothesisObservationUpdates"]=json!(updates);s.responses.push(json!({"text":"That also tests an earlier independently formed hypothesis. I retained the observed result without turning the hypothesis into a world fact.","basis":"frozen-source-hypothesis-evaluation"}));}
 if remaining<budget{experience(s,"semantic.revalidate-source-hypothesis",budget-remaining,Some(true),Value::Null);}Ok(())
}
fn actual_roots_in(v:&Value)->BTreeSet<String>{
 fn walk(v:&Value,o:&mut BTreeSet<String>){match v{Value::Object(m)=>for(k,v)in m{if k=="actualObservationRoots"{o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else if k!="fixedRoleMappingRoots"{walk(v,o)}},Value::Array(a)=>for v in a{walk(v,o)},_=>{}}}
 let mut o=BTreeSet::new();walk(v,&mut o);o
}
fn roots_in(v:&Value)->BTreeSet<String>{fn walk(v:&Value,o:&mut BTreeSet<String>){match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"actualObservationRoots"|"fixedRoleMappingRoots"|"fitObservationRoots"|"heldoutObservationRoots"){o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else if matches!(k.as_str(),"originalSource"|"newSource"){if let Some(id)=v.as_str(){o.insert(id.into());}}else{walk(v,o)}},Value::Array(a)=>for v in a{walk(v,o)},_=>{}}}let mut o=BTreeSet::new();walk(v,&mut o);o}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{retained(s).iter().flat_map(roots_in).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut out=vec![];
 for mut r in retained(s){
  if r["originalSource"].as_str().is_some_and(|id|removed.contains(id)){continue;}
  if !roots_in(&r).is_disjoint(removed){
   let old_fit=r["fitExamples"].as_array().map(Vec::len).unwrap_or(0);let old_held=r["heldoutExamples"].as_array().map(Vec::len).unwrap_or(0);
   for key in ["fitExamples","heldoutExamples","explicitContraryEvidence","proposedObservationCases","newIndependentObservationEvaluation"]{if let Some(rows)=r[key].as_array_mut(){rows.retain(|v|roots_in(v).is_disjoint(removed));}}
   let fits=r["fitExamples"].as_array().map(Vec::len).unwrap_or(0);let held=r["heldoutExamples"].as_array().map(Vec::len).unwrap_or(0);
   r["fitObservationRoots"]=json!(actual_roots_in(&r["fitExamples"]));r["heldoutObservationRoots"]=json!(actual_roots_in(&r["heldoutExamples"]));
   if fits<2{r["status"]=json!("hypothesis-requires-refit");}
   else if fits!=old_fit||held!=old_held||r["status"]=="refuted"&&r["explicitContraryEvidence"].as_array().is_none_or(Vec::is_empty){r["status"]=json!("hypothesis-awaiting-independent-evidence");}
   r["sourceWithdrawalRequiresFreshEvaluation"]=json!(true);
  }
  if let Ok(r)=seal(r){if valid(&r){out.push(r);}}
 }json!(out)
}
/// Relevant learned hypotheses for the long-form planner. They are never
/// installed as source facts or taken as proof of the requested conclusion.
pub(super) fn relevant(s:&Interaction,topics:&BTreeSet<String>,predicates:&BTreeSet<String>)->Vec<Value>{
 retained(s).into_iter().filter(|r|matches!(r["status"].as_str(),Some("source-disjoint-validated-hypothesis"|"hypothesis-awaiting-independent-evidence"|"new-independent-prediction-supported"))&&(r["conclusion"]["predicate"].as_str().is_some_and(|v|predicates.contains(v))||r["proposedObservationCases"].as_array().into_iter().flatten().filter_map(|p|decode::<Atom>(&p["atom"],"retained prediction").ok()).any(|a|entities(&a).any(|x|topics.contains(x))))).take(4).collect()
}

/// Propose a relevant independent observation to a task or unresolved goal
/// only when its original structured condition matches a frozen prediction
/// and every predicted premise remains actually supported now.
pub(super) fn task_suggestions(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"awaiting-action")||!s.knowledge.complete()||budget==0{return Ok(());}
 let mut targets=BTreeSet::new();
 if matches!(s.meaning["act"].as_str(),Some("query"|"goal"|"goal-deliberation")){for a in atoms(&s.meaning).unwrap_or_default(){if a.validate(true).is_ok(){targets.insert(a.key());}}}
 if let Some(task)=s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten().find(|r|r["taskSource"]==s.source){for c in task["conditions"].as_array().into_iter().flatten(){
  if let Ok(a)=decode::<Atom>(c.get("qualifiedCanonicalReading").and_then(|v|v.get("atom")).filter(|v|!v.is_null()).unwrap_or(&c["atom"]),"actual task condition"){if a.validate(true).is_ok(){targets.insert(a.key());}}
 }}
 if targets.is_empty(){return Ok(());}
 let scan=s.knowledge.beliefs.len().max(1)as u64;let mut remaining=budget;let mut suggestions=vec![];
 for r in retained(s).into_iter().filter(|r|matches!(r["status"].as_str(),Some("source-disjoint-validated-hypothesis"|"new-independent-prediction-supported"|"hypothesis-awaiting-independent-evidence"))){
  for p in r["proposedObservationCases"].as_array().into_iter().flatten(){
   if remaining<scan||suggestions.len()>=4||cancel.load(Ordering::Acquire){break;}
   let Ok(atom)=decode::<Atom>(&p["atom"],"actual task prediction target")else{continue;};if !targets.contains(&atom.key()){continue;}
   let proof=s.knowledge.query(&atom,s.time)?;remaining-=scan;if proof["status"]!="unknown"{continue;}
   let mut conditions=vec![];let mut valid=true;
   for v in p["actualPremiseWitnesses"].as_array().into_iter().flatten(){if remaining<scan{valid=false;break;}let Ok(a)=decode::<Atom>(&v["atom"],"predicted original premise")else{valid=false;break;};let proof=s.knowledge.query(&a,s.time)?;remaining-=scan;if proof["status"]!="supported"{valid=false;break;}conditions.push(proof);}
   if valid&&!conditions.is_empty(){suggestions.push(json!({"hypothesisIdentity":r["hypothesisIdentity"],"hypothesisQualification":r["status"],"actualTaskCondition":atom,"independentCurrentPremiseProofs":conditions,"suggestedObservationNotExecution":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}));}
  }
 }
 if !suggestions.is_empty(){s.answers["sourceQualifiedHypothesisSuggestions"]=json!(suggestions);}
 if remaining<budget{experience(s,"semantic.source-hypothesis-task-transfer",budget-remaining,Some(true),Value::Null);}Ok(())
}
