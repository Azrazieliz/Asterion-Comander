//! Source-grounded, range-restricted conditional induction. Separate native
//! structural analyses of original clause spans let long conjunctions compose
//! without requiring a single dependency tree to get every attachment right.
use super::*;
const RULE_SCHEMA:&str="asterion.control.open-conditional-rule/1";
#[derive(Clone)]
struct Clause{subject:String,object:String,verb:String,negative:bool,spans:[Value;3],rank:usize,past:bool}
fn parse_clause(graph:&Value,part:&str,offset:usize,rank:usize)->Option<Clause>{
 let nodes=graph["tokens"].as_array()?;
 let root=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB")?;
 let rid=root["id"].as_u64()?;
 let mut covered=BTreeSet::from([rid]);let mut left=None;let mut right=None;let mut negative=false;let mut past=root["tag"].as_str().is_some_and(|tag|tag.contains("Tense=Past"));
 for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(rid)){
  let id=child["id"].as_u64()?;
  match child["relation"].as_str()?{
   "nsubj" if left.is_none()=>left=Some(id),"obj" if right.is_none()=>right=Some(id),
   "punct"=>{covered.insert(id);},
   "aux" if matches!(child["surface"].as_str()?.to_lowercase().as_str(), "do"|"does"|"did")=>{past|=child["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("did"));covered.insert(id);},
   "neg"|"advmod" if !negative&&matches!(child["surface"].as_str()?, "not"|"n't")=>{negative=true;covered.insert(id);},
   _=>return None,
  }
 }
 let (subject,a,aspan)=phrase(nodes,left?,part)?;
 let (object,b,bspan)=phrase(nodes,right?,part)?;
 covered.extend(a);covered.extend(b);
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id))){return None;}
 let abs=|v:&Value|->Option<Value>{Some(json!([v[0].as_u64()?+offset as u64,v[1].as_u64()?+offset as u64]))};
 Some(Clause{subject,object,verb:root["surface"].as_str()?.into(),negative,spans:[abs(&aspan)?,abs(&root["byteSpan"])?,abs(&bspan)?],rank,past})
}
fn spans(text:&str)->Option<Vec<(usize,&str)>>{
 // Explicit source boundary markers. Do not repair or synthesize missing
 // clauses; every retained span is exact and every separator is consumed.
 let lower=text.to_ascii_lowercase();let first=lower.find(|c:char|!c.is_whitespace())?;
 let start=if lower[first..].starts_with("if "){first+3}else if lower[first..].starts_with("whenever "){first+9}else{return None;};
 let (end,sep)=if let Some(i)=lower[start..].find(","){(start+i,1)}else if let Some(i)=lower[start..].find(" then "){(start+i,6)}else{return None;};
 let mut parts=vec![]; let mut pos=start;
 for (i,p) in lower[start..end].split(" and ").enumerate(){
  if i>0{pos+=5;} let raw=text.get(pos..pos+p.len())?;let part=raw.trim();let trim=raw.len()-raw.trim_start().len();if part.is_empty(){return None;}parts.push((pos+trim,part));pos+=p.len();
 }
 let mut pos=end+sep;let raw=text.get(pos..)?;pos+=raw.len()-raw.trim_start().len();
 if lower[pos..].starts_with("then "){pos+=5;}
 let raw=text.get(pos..)?;let part=raw.trim().trim_end_matches('.');pos+=raw.len()-raw.trim_start().len();
 if part.is_empty()||parts.len()>4||part.contains(','){return None;}parts.push((pos,part));Some(parts)
}
#[derive(Clone,Default)]
struct RuleDraft{binders:BTreeMap<String,Vec<Value>>,premises:Vec<Atom>,evidence:Vec<Value>,conclusion:Option<Atom>}
impl RuleDraft{
 fn term(&mut self,s:&Interaction,phrase:&str,span:&Value,consequent:bool,slot:usize)->Option<Value>{
  let lower=phrase.to_lowercase();let lead=lower.split_whitespace().next()?;
  if matches!(lead,"a"|"an"|"the"){
   let class=class_surface(phrase); if class.is_empty(){return None;}
   if matches!(lead,"a"|"an"){
    if consequent{return None;}
    let v=json!({"var":format!("rule_{}",span[0].as_u64()?)});
    let class_atom=Atom{predicate:"be".into(),arguments:vec![v.clone(),json!(lower)],negative:false};
    class_atom.validate(false).ok()?;self.premises.push(class_atom);
    self.binders.entry(class.clone()).or_default().push(v.clone());
    self.evidence.push(json!({"binder":v,"class":class,"span":span,"introduced":true}));return Some(v);
   }
   let [v]=self.binders.get(&class)?.as_slice()else{return None;};
   self.evidence.push(json!({"binder":v,"class":class,"span":span,"introduced":false}));return Some(v.clone());
  }
  dialogue::open_frame_term(s,phrase,slot,false).ok().filter(Value::is_string)
 }
 fn add(&mut self,s:&Interaction,c:&Clause,lemma:&Value,consequent:bool)->Option<()>{
  let a=self.term(s,&c.subject,&c.spans[0],consequent,0)?;let b=self.term(s,&c.object,&c.spans[2],consequent,1)?;
  let atom=Atom{predicate:lemma["lemma"].as_str()?.into(),arguments:vec![a,b],negative:c.negative};atom.validate(false).ok()?;
  self.evidence.push(json!({"atom":atom,"sourceSpans":c.spans,"lexicalEvidence":lemma,"structureRank":c.rank,"originalFiniteTense":if c.past{"past"}else{"unspecified-present"},"consequent":consequent}));
  if consequent{self.conclusion=Some(atom);}else{self.premises.push(atom);}Some(())
 }
}
fn acquire(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Vec<(Value,Vec<Value>)>,String>{
 let Some(parts)=spans(&s.text)else{return Ok(vec![]);};if !parts.iter().any(|(_,p)|p.to_ascii_lowercase().split_whitespace().any(|w|matches!(w,"a"|"an"))){return Ok(vec![]);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);use control_language_structure::embedded;
 let newly_loaded=if embedded::loaded(){0}else{embedded::RESIDENT_BYTES};
 let model=match embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(vec![]),Err(e)=>return Err(e)};
 let available=memory.saturating_sub(newly_loaded);let mut lex=LexicalRecovery::new(available);let mut drafts=vec![RuleDraft::default()];
 for (index,(offset,part)) in parts.iter().enumerate(){
  let baseline=control_language_structure::analyze(model,part,available,cancel)?;
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,part,6,8,available/4,cancel)?;
  let mut clauses=parse_clause(&baseline,part,*offset,0).into_iter().collect::<Vec<_>>();
  for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){if let Some(c)=parse_clause(&row["graph"],part,*offset,i+1){clauses.push(c);}}
  let mut seen=BTreeSet::new();clauses.retain(|c|seen.insert((c.subject.clone(),c.object.clone(),c.verb.clone(),c.negative,c.past)));
  let mut candidates=vec![];
  for clause in clauses{
   let lexical=lex.verbs(model,&clause.verb,available,cancel)?;
   for lemma in lexical{for draft in &drafts{let mut draft=draft.clone();if draft.add(s,&clause,&lemma,index+1==parts.len()).is_some(){candidates.push(draft);if candidates.len()>64{return Ok(vec![]);}}}}
  }
  drafts=candidates;if drafts.is_empty(){return Ok(vec![]);}
 }
 let mut candidates=BTreeMap::new();
 for d in drafts{if d.binders.is_empty(){continue;}let Some(head)=d.conclusion else{continue;};
  let meaning=json!({"act":"rule","premises":d.premises,"conclusion":head,"composition":RULE_SCHEMA,"openSourceAdmission":{"originalUtteranceSource":s.source,"sourceClauseCount":parts.len(),"completeSourceCoverage":true,"rangeRestricted":true,"externalEffectsAuthorized":false}});
  let tense=d.evidence.iter().filter_map(|v|v["originalFiniteTense"].as_str()).collect::<Vec<_>>();let key=json!([meaning,tense]).to_string();candidates.entry(key).or_insert((meaning,d.evidence));
 }

 Ok(candidates.into_values().collect())
}
pub(super) fn query_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||!s.text.trim_end().ends_with('?'){return Ok(false);}
 let candidates=acquire(s,grant,cancel)?;
 if candidates.is_empty(){return Ok(false);}
 if candidates.len()>4{reject(s,"conditional-query-source-ambiguity",json!({"candidateCount":candidates.len(),"originalUtterancePreserved":true}));return Ok(true);}
 let mut readings=vec![];
 for (meaning,evidence) in candidates{
  let premises=decode::<Vec<Atom>>(&meaning["premises"],"conditional query restrictions")?;
  let variables=premises.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
  let Some(binder)=variables.first()else{continue;};
  let head=decode::<Atom>(&meaning["conclusion"],"conditional query conclusion")?;
  if head.arguments.iter().flat_map(semantic::variables).any(|v|!variables.contains(&v)){continue;}
  // Actual source temporal morphology is preserved rather than treating a
  // past-tense question as a timeless universal law.
  let past=evidence.iter().any(|r|r["originalFiniteTense"]=="past");
  readings.push(json!({"quantifier":"conditional-universal","premises":premises,"conclusion":head,"quantifierScope":{"boundVariable":{"var":binder},"boundVariables":variables,"quantifierOperatorNegated":false},"originalConditionalSourceEvidence":evidence,"completeSourceCoverage":true,"rangeRestricted":true,"temporalScope":{"past":past,"evaluationTime":s.time,"timeEstablished":!past||s.time.is_some()},"causalIdentificationEstablished":false,"converseInferred":false}));
 }
 if readings.is_empty(){return Ok(false);}
 s.meaning=json!({"act":"scoped-quantified-query","composition":"asterion.control.scoped-quantified-query/1","readings":readings,"originalUtteranceSource":s.source,"allOriginalScopeReadingsRetained":true,"conditionalLogicalImplication":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.interpretations=json!(readings.iter().map(|row|json!({"sourceConditionalEvidence":row,"originalUtteranceSource":s.source})).collect::<Vec<_>>());
 s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();s.language="en".into();experience(s,"language.scoped-conditional-question-acquisition",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||s.text.trim_end().ends_with('?'){return Ok(false);}
 let mut candidates=acquire(s,grant,cancel)?;
 if candidates.is_empty(){return Ok(false);}
 if candidates.len()!=1{reject(s,"linguistic-ambiguity",json!({"kind":"conditional-rule","candidateCount":candidates.len(),"originalUtterancePreserved":true}));return Ok(true);}
 let (meaning,evidence)=candidates.pop().unwrap();
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"sourceRuleEvidence":evidence,"ownerClarificationRequired":false,"externalEffectsAuthorized":false}]);
 s.responses.push(json!({"text":"I retained that conditional as a rule attributed to your statement. It applies only when its required relationships are established."}));
 s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();s.language="en".into();experience(s,"language.open-conditional-learning",1,Some(true),Value::Null);
 Ok(true)
}
