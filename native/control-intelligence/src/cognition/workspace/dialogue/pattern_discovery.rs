//! Learn candidate relational compositions from the native source graph,
//! without supplied rule syntax, paired examples or expected answers. Fit
//! candidates are frozen before source-disjoint held-out verification.
//! Missing observations are unknown, explicit contrary facts refute, and a
//! useful generalization remains a reviewable hypothesis, never a new fact.
use super::*;
const SCHEMA:&str="asterion.control.relational-pattern-discovery/1";
const MAX_FACTS:usize=1024;const MAX_PATHS:usize=8192;const MAX_CANDIDATES:usize=256;const EVAL_CANDIDATES:usize=32;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Role{predicate:String,reversed:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Edge{from:String,to:String,role:Role,key:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Path{start:String,middle:String,end:String,first:Role,second:Role,first_fact:String,second_fact:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Pattern{first:Role,second:Role,head:Role}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Candidate{pattern:Pattern,fit_roots:BTreeSet<String>,fit_sources:BTreeSet<String>,fit:Vec<Value>,validation_roots:BTreeSet<String>,validation_sources:BTreeSet<String>,validation:Vec<Value>,contrary:Vec<Value>,unknown:usize,unknown_examples:Vec<Atom>,overlapping_validation:usize}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{stage:String,pos:usize,sub:usize,eval:usize,facts:BTreeMap<String,Fact>,edges:Vec<Edge>,adj:BTreeMap<String,Vec<usize>>,heads:BTreeMap<String,Vec<usize>>,held:BTreeSet<String>,paths:Vec<Path>,candidates:BTreeMap<String,Candidate>,ordered:Vec<String>,omitted_facts:usize,omitted_paths:usize,omitted_candidates:usize,work:u64}
fn blank()->Cursor{Cursor{stage:"facts".into(),pos:0,sub:0,eval:0,facts:BTreeMap::new(),edges:vec![],adj:BTreeMap::new(),heads:BTreeMap::new(),held:BTreeSet::new(),paths:vec![],candidates:BTreeMap::new(),ordered:vec![],omitted_facts:0,omitted_paths:0,omitted_candidates:0,work:0}}
fn new_candidate(pattern:Pattern)->Candidate{Candidate{pattern,fit_roots:BTreeSet::new(),fit_sources:BTreeSet::new(),fit:vec![],validation_roots:BTreeSet::new(),validation_sources:BTreeSet::new(),validation:vec![],contrary:vec![],unknown:0,unknown_examples:vec![],overlapping_validation:0}}
fn pair(a:&str,b:&str)->String{json!([a,b]).to_string()}
fn role_atom(role:&Role,a:Value,b:Value)->Atom{Atom{predicate:role.predicate.clone(),arguments:if role.reversed{vec![b,a]}else{vec![a,b]},negative:false}}
fn pattern_key(p:&Pattern)->String{serde_json::to_string(p).expect("serializable relational pattern")}
fn candidate_rule(p:&Pattern)->Value{
 let x=json!({"var":"x"});let y=json!({"var":"y"});let z=json!({"var":"z"});
 json!({"premises":[role_atom(&p.first,x.clone(),y.clone()),role_atom(&p.second,y,z.clone())],"conclusion":role_atom(&p.head,x,z),"epistemic":"hypothesis"})
}
fn actual_head(path:&Path,role:&Role)->Atom{role_atom(role,json!(path.start),json!(path.end))}
fn case(cursor:&Cursor,path:&Path,head:Option<&Fact>)->Option<(Value,BTreeSet<String>)>{
 let a=cursor.facts.get(&path.first_fact)?;let b=cursor.facts.get(&path.second_fact)?;
 let mut sources=a.sources.iter().cloned().chain(b.sources.iter().cloned()).collect::<BTreeSet<_>>();
 let mut witnesses=vec![json!({"fact":a.id,"atom":a.atom,"sources":a.sources}),json!({"fact":b.id,"atom":b.atom,"sources":b.sources})];
 if let Some(head)=head{sources.extend(head.sources.iter().cloned());witnesses.push(json!({"fact":head.id,"atom":head.atom,"sources":head.sources}));}
 Some((json!({"binding":{"x":path.start,"y":path.middle,"z":path.end},"witnesses":witnesses,"sourceRoots":sources}),sources))
}
fn eligible(a:&Atom)->bool{
 a.arguments.len()==2&&a.arguments.iter().all(Value::is_string)&&a.arguments[0]!=a.arguments[1]&&!matches!(a.predicate.as_str(),"be"|"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement")
}
fn indexing(cursor:&mut Cursor){
 let mut entities=BTreeSet::new();
 for (key,fact) in &cursor.facts{
  let a=&fact.atom;if a.negative{continue;}
  let x=a.arguments[0].as_str().unwrap_or("");let y=a.arguments[1].as_str().unwrap_or("");
  for (from,to,reversed) in [(x,y,false),(y,x,true)]{
   let i=cursor.edges.len();cursor.edges.push(Edge{from:from.into(),to:to.into(),role:Role{predicate:a.predicate.clone(),reversed},key:key.clone()});
   cursor.adj.entry(from.into()).or_default().push(i);cursor.heads.entry(pair(from,to)).or_default().push(i);entities.insert(from.to_owned());
  }
 }
 // Partition independent of relation label or prediction. The exact entity
 // identity determines holdout membership before candidate discovery.
 for name in entities{let hash=name.bytes().fold(14695981039346656037u64,|h,b|(h^u64::from(b)).wrapping_mul(1099511628211));if hash%3==0{cursor.held.insert(name);}}
}
fn observation(cursor:&Cursor,path:&Path,pattern:&Pattern)->(Atom,Option<Fact>,Option<Fact>){
 let head=actual_head(path,&pattern.head);let yes=cursor.facts.get(&head.key()).cloned();let no=cursor.facts.get(&head.opposite().key()).cloned();(head,yes,no)
}
pub(super) fn begin(s:&mut Interaction)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 let text=s.text.trim().trim_end_matches(['?','.','!']).to_ascii_lowercase();
 if !matches!(text.as_str(),"what patterns do you notice"|"what patterns can you infer"|"what patterns can you find"|"discover patterns in what i told you"|"what patterns have you learned"|"find patterns in our conversation"){return Ok(false);}
 s.meaning=json!({"act":"pattern-discovery","composition":SCHEMA,"objective":"discover relational generalizations from retained source observations","externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"noSuppliedRuleOrExamplePairs":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.pattern-discovery-intent",1,Some(true),Value::Null);Ok(true)
}
fn phrase(role:&Role,x:&str,y:&str)->String{if role.reversed{format!("{}({y}, {x})",role.predicate)}else{format!("{}({x}, {y})",role.predicate)}}
fn natural(p:&Pattern)->String{format!("When {} and {} both hold, {} may follow.",phrase(&p.first,"X","Y"),phrase(&p.second,"Y","Z"),phrase(&p.head,"X","Z"))}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let mut c=match &s.pending{Some(v)=>decode::<Cursor>(v,"relational discovery continuation")?,None=>blank()};
 let work=grant["work"].as_u64().unwrap_or(1).max(1);let mut used=0;
 while used<work&&c.stage!="done"{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: relational pattern discovery".into());}
  match c.stage.as_str(){
   "facts"=>{
    if c.pos==s.knowledge.bases.len(){indexing(&mut c);c.stage="paths".into();c.pos=0;c.sub=0;continue;}
    let f=&s.knowledge.bases[c.pos];c.pos+=1;used+=1;
    if f.epistemic.conditional()||!f.valid.contains(s.time)||!eligible(&f.atom){continue;}
    let key=f.atom.key();if c.facts.contains_key(&key){continue;}if c.facts.len()>=MAX_FACTS{c.omitted_facts+=1;continue;}c.facts.insert(key,f.clone());
   },
   "paths"=>{
    if c.pos>=c.edges.len(){c.stage="mine".into();c.pos=0;c.sub=0;continue;}
    let first=&c.edges[c.pos];let next=c.adj.get(&first.to).map(Vec::as_slice).unwrap_or(&[]);
    if c.sub>=next.len(){c.pos+=1;c.sub=0;used+=1;continue;}
    let second=&c.edges[next[c.sub]];c.sub+=1;used+=1;
    if first.from==second.to||first.key==second.key{continue;}
    if c.paths.len()>=MAX_PATHS{c.omitted_paths+=1;continue;}
    c.paths.push(Path{start:first.from.clone(),middle:first.to.clone(),end:second.to.clone(),first:first.role.clone(),second:second.role.clone(),first_fact:first.key.clone(),second_fact:second.key.clone()});
   },
   "mine"=>{
    if c.pos>=c.paths.len(){
     let mut ordered=c.candidates.iter().filter(|(_,v)|v.fit_roots.len()>=2).map(|(k,v)|(k.clone(),v.fit_roots.len(),v.fit.len())).collect::<Vec<_>>();
     ordered.sort_by(|a,b|b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0)));
     c.omitted_candidates+=ordered.len().saturating_sub(EVAL_CANDIDATES);c.ordered=ordered.into_iter().take(EVAL_CANDIDATES).map(|(k,_,_)|k).collect();
     c.stage="evaluate".into();c.pos=0;c.sub=0;continue;
    }
    let path=&c.paths[c.pos];
    if c.held.contains(&path.start){c.pos+=1;c.sub=0;used+=1;continue;}
    let heads=c.heads.get(&pair(&path.start,&path.end)).map(Vec::as_slice).unwrap_or(&[]);
    if c.sub>=heads.len(){c.pos+=1;c.sub=0;used+=1;continue;}
    let head=&c.edges[heads[c.sub]];c.sub+=1;used+=1;
    let pattern=Pattern{first:path.first.clone(),second:path.second.clone(),head:head.role.clone()};let key=pattern_key(&pattern);
    if !c.candidates.contains_key(&key)&&c.candidates.len()>=MAX_CANDIDATES{c.omitted_candidates+=1;continue;}
    let Some(fact)=c.facts.get(&head.key)else{continue;};
    if c.facts.contains_key(&fact.atom.opposite().key()){continue;}
    let Some((proof,sources))=case(&c,path,Some(fact))else{continue;};let start=path.start.clone();
    let candidate=c.candidates.entry(key).or_insert_with(||new_candidate(pattern));
    if sources.is_disjoint(&candidate.fit_sources)&&candidate.fit_roots.insert(start){candidate.fit_sources.extend(sources);if candidate.fit.len()<16{candidate.fit.push(proof);}}
   },
   "evaluate"=>{
    if c.eval>=c.ordered.len(){c.stage="done".into();continue;}
    if c.pos>=c.paths.len(){c.eval+=1;c.pos=0;continue;}
    let path=&c.paths[c.pos];c.pos+=1;used+=1;let key=&c.ordered[c.eval];
    let pattern=&c.candidates[key].pattern;
    if path.first!=pattern.first||path.second!=pattern.second{continue;}
    let (head,yes,no)=observation(&c,path,pattern);let held=c.held.contains(&path.start);
    let positive=yes.as_ref().and_then(|f|case(&c,path,Some(f)));let negative=no.as_ref().and_then(|f|case(&c,path,Some(f)));
    let candidate=c.candidates.get_mut(key).ok_or("E_STATE: relational pattern candidate")?;
    if let Some((proof,_))=negative{if candidate.contrary.len()<16&&!candidate.contrary.contains(&proof){candidate.contrary.push(proof);}continue;}
    if let Some((proof,sources))=positive{
     if held{
      if sources.is_disjoint(&candidate.fit_sources)&&sources.is_disjoint(&candidate.validation_sources){if candidate.validation_roots.insert(path.start.clone()){candidate.validation_sources.extend(sources);if candidate.validation.len()<16{candidate.validation.push(proof);}}}
      else{candidate.overlapping_validation+=1;}
     }
    }else{candidate.unknown+=1;if candidate.unknown_examples.len()<8&&!candidate.unknown_examples.contains(&head){candidate.unknown_examples.push(head);}}
   },_=>return Err("E_STATE: relational pattern discovery stage".into()),
  }
 }
 c.work=c.work.saturating_add(used);
 if c.stage!="done"{s.pending=Some(encode(&c)?);s.blocker=json!({"kind":"primitive-grant","workCompleted":used});experience(s,"semantic.relational-pattern-discovery",used,None,Value::Null);return Ok(());}
 let mut rows=c.ordered.iter().filter_map(|k|c.candidates.get(k)).map(|a|{
  let status=if !a.contrary.is_empty(){"refuted"}else if !a.validation_roots.is_empty(){"source-disjoint-validated-hypothesis"}else{"hypothesis-awaiting-independent-evidence"};
  json!({"status":status,"rule":candidate_rule(&a.pattern),"naturalHypothesis":natural(&a.pattern),"fitExamples":a.fit,"fitDistinctRoots":a.fit_roots,"fitSources":a.fit_sources,"heldoutExamples":a.validation,"heldoutDistinctRoots":a.validation_roots,"heldoutSources":a.validation_sources,"explicitContraryEvidence":a.contrary,"unknownPredictions":a.unknown,"proposedObservationCases":a.unknown_examples,"overlappingValidationExcluded":a.overlapping_validation,"epistemic":"hypothesis","ruleActivated":false})
 }).collect::<Vec<_>>();
 rows.sort_by(|a,b|{
  let rank=|r:&Value|match r["status"].as_str(){Some("source-disjoint-validated-hypothesis")=>2,Some("refuted")=>0,_=>1};
  rank(b).cmp(&rank(a)).then(b["heldoutExamples"].as_array().map(Vec::len).cmp(&a["heldoutExamples"].as_array().map(Vec::len))).then(b["fitDistinctRoots"].as_array().map(Vec::len).cmp(&a["fitDistinctRoots"].as_array().map(Vec::len)))
 });
 let refinements=super::pattern_refinement::refine(s,&rows);
 let mut response=String::new();
 if rows.is_empty(){response.push_str("I couldn't find a repeating relational composition with distinct source examples yet.");}
 else{
  response.push_str("I found these candidate patterns in the retained statements. They are hypotheses, not established rules:");
  for row in rows.iter().take(5){let fit=row["fitDistinctRoots"].as_array().map(Vec::len).unwrap_or(0);let held=row["heldoutExamples"].as_array().map(Vec::len).unwrap_or(0);let contrary=row["explicitContraryEvidence"].as_array().map(Vec::len).unwrap_or(0);
   response.push_str(&format!("\n{} Fit: {fit} distinct roots; independent held-out matches: {held}; explicit contrary observations: {contrary}.",row["naturalHypothesis"].as_str().unwrap_or("Relational pattern")));
  }
 }
 for refinement in refinements.iter().take(3){
  let guard=&refinement["discoveredGuard"]["arguments"];let role=guard[0]["var"].as_str().unwrap_or("entity");let label=guard[1].as_str().unwrap_or("class");
  response.push_str(&format!("\nA possible revised hypothesis restricts {role} to {label}."));
  let held=refinement["heldoutGuardEvidence"].as_array().map(Vec::len).unwrap_or(0);let excluded=refinement["explicitlyExcludedCounterexamples"].as_array().map(Vec::len).unwrap_or(0);
  response.push_str(&format!(" Independent guarded matches: {held}; explicitly excluded counterexamples: {excluded}."));
  for goal in refinement["proposedObservationCases"].as_array().into_iter().flatten().take(3){if let (Some(entity),Some(class))=(goal["arguments"][0].as_str(),goal["arguments"][1].as_str()){response.push_str(&format!(" We would need to establish whether {entity} is {class}."));}}
 }
 if c.omitted_facts+c.omitted_paths+c.omitted_candidates>0{response.push_str("\nThe search was bounded; more patterns may exist.");}
 let retained=rows.iter().take(12).map(|row|json!({"rule":row["rule"],"status":row["status"],"fitSources":row["fitSources"],"heldoutSources":row["heldoutSources"],"explicitContraryEvidence":row["explicitContraryEvidence"],"proposedObservationCases":row["proposedObservationCases"],"epistemic":"hypothesis","ruleActivated":false})).collect::<Vec<_>>();
 s.discourse["lastDiscoveredPatterns"]=json!({"schema":SCHEMA,"source":s.source,"hypotheses":retained,"refinedHypotheses":refinements.iter().take(8).collect::<Vec<_>>(),"retainedPatternCount":retained.len(),"fullCandidateCount":rows.len(),"factualContextUnmodified":true});
 s.answers=json!({"status":"pattern-discovery-complete","closureComplete":true,"hypotheses":rows,"refinements":refinements,"coverage":{"eligibleFacts":c.facts.len(),"candidatePaths":c.paths.len(),"candidatePatterns":c.candidates.len(),"evaluatedPatterns":c.ordered.len(),"heldoutEntityRoots":c.held,"omittedFacts":c.omitted_facts,"omittedPaths":c.omitted_paths,"omittedCandidateRows":c.omitted_candidates,"work":c.work},"sourceDisjointValidation":true,"absenceIsFalse":false,"factualContextUnmodified":true,"ruleActivated":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":response}));s.pending=None;s.phase="done".into();s.blocker=Value::Null;experience(s,"semantic.relational-pattern-discovery",used,Some(true),Value::Null);Ok(())
}
