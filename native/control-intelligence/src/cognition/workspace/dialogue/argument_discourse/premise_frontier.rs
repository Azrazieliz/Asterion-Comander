//! Explain missing support from actual retained implication rules. Backward
//! unification derives proof obligations rather than facts. Premise witnesses
//! are joined using one binding environment; explicit contrary evidence,
//! unbound obligations and absent observations remain different.
use super::*;
const MAX_NODES:usize=48;
const MAX_ROUTES:usize=24;
struct Search<'a>{s:&'a Interaction,cancel:&'a AtomicBool,work:u64,nodes:usize,omitted:usize}
impl Search<'_>{
 fn tick(&mut self)->bool{if self.work==0||self.cancel.load(Ordering::Acquire){self.omitted+=1;false}else{self.work-=1;true}}
 fn status(&mut self,a:&Atom)->Result<Value,String>{
  let mut supporting=vec![];let mut contrary=vec![];let mut conditional=vec![];
  let mut complete=true;
  let state=self.s;
  for b in state.knowledge.beliefs.iter().flatten(){
   if !self.tick(){complete=false;break;}
   if !b.valid.contains(state.time)||b.atom.predicate!=a.predicate||b.atom.arguments.len()!=a.arguments.len(){continue;}
   let mut bindings=Bindings::new();
   let requested=if b.atom.negative==a.negative{a.clone()}else{a.opposite()};
   if !semantic::unify_atom(&requested,&b.atom,&mut bindings)?{continue;}
   let receipt=json!({"belief":b.id,"atom":b.atom,"sources":b.sources,"epistemic":b.epistemic,"bindings":bindings});
   let out=if b.epistemic.conditional(){&mut conditional}else if b.atom.negative==a.negative{&mut supporting}else{&mut contrary};
   if out.len()<12{out.push(receipt);}else{complete=false;self.omitted+=1;}
  }
  let ground=a.validate(true).is_ok();
  let status=if !complete{"scan-incomplete"}else if !ground{"unbound"}else{match(!supporting.is_empty(),!contrary.is_empty(),!conditional.is_empty()){(true,true,_)=>"inconsistent",(true,false,_)=>"supported",(false,true,_)=>"refuted",(false,false,true)=>"conditional",_=>"unknown"}};
  Ok(json!({"atom":a,"status":status,"supporting":supporting,"contrary":contrary,"conditional":conditional,"allBindingsGrounded":ground,"scanComplete":complete,"absenceNotFalse":true}))
 }
 fn environments(&mut self,premises:&[Atom],seed:&Bindings)->Result<Vec<Bindings>,String>{
  // Expansion by actual positive matches only. An unknown premise may be
  // inspected after later bindings are acquired, never assumed satisfied.
  let mut agenda=vec![seed.clone()];
  for premise in premises{
   let mut next=BTreeMap::<String,Bindings>::new();
   for prior in &agenda{
    if !self.tick(){break;}
    let grounded=semantic::substitute_atom(premise,prior)?;
    next.entry(json!(prior).to_string()).or_insert_with(||prior.clone());
    if grounded.validate(true).is_ok(){continue;}
    let assessments=self.status(&grounded)?;
    for witness in assessments["supporting"].as_array().into_iter().flatten(){
     let Some(a)=decode::<Atom>(&witness["atom"],"actual antecedent witness").ok()else{continue;};
     let mut b=prior.clone();if semantic::unify_atom(premise,&a,&mut b)?{next.entry(json!(b).to_string()).or_insert(b);}
     if next.len()>16{self.omitted+=1;break;}
    }
    if next.len()>16{break;}
   }
   if next.is_empty(){break;}agenda=next.into_values().take(16).collect();
  }
  // Prefer complete actual joins for explanation, but retain an unbound
  // branch if no evidence supplied the corresponding variables.
  agenda.sort_by_key(|b|std::cmp::Reverse(b.len()));Ok(agenda)
 }
 fn expand(&mut self,target:&Atom,depth:usize,ancestors:&BTreeSet<String>)->Result<Value,String>{
  let key=target.key();
  if ancestors.contains(&key){return Ok(json!({"target":target,"cycle":true,"unprovedCircularity":true}));}
  if depth>4||self.nodes>=MAX_NODES||!self.tick(){return Ok(json!({"target":target,"truncated":true}));}
  self.nodes+=1;let current=self.status(target)?;
  if target.validate(true).is_err(){return Ok(json!({"target":target,"currentEvidence":current,"unboundProofObligation":true}));}
  let mut next=ancestors.clone();next.insert(key);
  let mut routes=vec![];
  let rules=self.s.knowledge.rules.iter().filter(|r|r.conclusion.predicate==target.predicate&&r.conclusion.negative==target.negative&&r.conclusion.arguments.len()==target.arguments.len()).take(48).cloned().collect::<Vec<_>>();
  for rule in rules{
   if !self.tick()||routes.len()>=MAX_ROUTES{self.omitted+=1;break;}
   let mut bindings=Bindings::new();if !semantic::unify_atom(&rule.conclusion,target,&mut bindings)?{continue;}
   for b in self.environments(&rule.premises,&bindings)?{
    if !self.tick()||routes.len()>=MAX_ROUTES{self.omitted+=1;break;}
    let mut obligations=vec![];let mut children=vec![];let mut statuses=BTreeSet::new();
    for p in &rule.premises{
     let a=semantic::substitute_atom(p,&b)?;let status=self.status(&a)?;
     let label=status["status"].as_str().unwrap_or("scan-incomplete").to_owned();statuses.insert(label.clone());
     if matches!(label.as_str(),"unknown"|"conditional")&&depth<4&&self.nodes<MAX_NODES&&a.validate(true).is_ok(){children.push(self.expand(&a,depth+1,&next)?);}
     obligations.push(status);
    }
    let complete=obligations.len()==rule.premises.len()&&statuses.iter().all(|v|v=="supported");
    let blocked=statuses.contains("refuted");let inconsistency=statuses.contains("inconsistent");
    let qualification=if blocked{"at-least-one-antecedent-explicitly-refuted"}else if inconsistency{"antecedent-conflict"}else if complete{"antecedents-supported"}else{"premises-not-established"};
    routes.push(json!({"actualRule":rule,"target":target,"bindings":b,"premiseAssessments":obligations,"subproofObligations":children,"allAntecedentsSupported":complete,"qualification":qualification,"conditionalRule":rule.epistemic.conditional(),"ruleDoesNotEstablishConverse":true,"failedRouteDoesNotRefuteTarget":true,"sharedBindingEnvironment":true}));
   }
  }
  Ok(json!({"target":target,"currentEvidence":current,"actualRuleRoutes":routes,"proofObligationsNotObservations":true}))
 }
}
fn surface(s:&Interaction,a:&Value,grant:&Value,cancel:&AtomicBool,budget:&mut usize)->Result<String,String>{
 let a=decode::<Atom>(a,"ground proof obligation surface")?;
 if *budget>0&&a.validate(true).is_ok(){*budget-=1;let result=if s.language=="en"{realize_scoped_leaf(s,&json!(a),grant,cancel)?}else{surface_graph::realize_multilingual(s,&a,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned))};if let Some(x)=result{return Ok(x.trim_end_matches(['.','。','?','!']).to_owned());}}
 Ok(symbol(&a))
}
fn render(s:&Interaction,row:&Value,grant:&Value,cancel:&AtomicBool,budget:&mut usize)->Result<Vec<String>,String>{
 let mut prose=vec![];
 let routes=row["actualRuleRoutes"].as_array().into_iter().flatten().take(6);
 for route in routes{
  let mut gaps=vec![];let mut opposite=vec![];let mut supported=vec![];
  for p in route["premiseAssessments"].as_array().into_iter().flatten(){
   let text=surface(s,&p["atom"],grant,cancel,budget)?;
   match p["status"].as_str(){Some("supported")=>supported.push(text),Some("refuted")=>opposite.push(text),Some("inconsistent")=>gaps.push(format!("{text} (conflicting evidence)")),_=>gaps.push(text)}
  }
  if opposite.is_empty()&&gaps.is_empty(){continue;}
  let mut details=vec![];
  if !supported.is_empty(){details.push(format!("already supported: {}",supported.join("; "))); }
  if !opposite.is_empty(){details.push(format!("explicit evidence against: {}",opposite.join("; "))); }
  if !gaps.is_empty(){details.push(format!("still to establish: {}",gaps.join("; "))); }
  prose.push(format!("A retained implication requires {}.",details.join("; ")));
  for sub in route["subproofObligations"].as_array().into_iter().flatten().take(2){
   if let Some(first)=sub["actualRuleRoutes"].as_array().and_then(|v|v.first()){
    let goal=surface(s,&sub["target"],grant,cancel,budget)?;
    let further=first["premiseAssessments"].as_array().into_iter().flatten().filter(|p|p["status"]!="supported").take(3).map(|p|surface(s,&p["atom"],grant,cancel,budget)).collect::<Result<Vec<_>,_>>()?;
    if !further.is_empty(){prose.push(format!("To establish {goal}, that source rule in turn requires {}.",further.join("; ")));}
   }
  }
 }
 Ok(prose)
}
pub(super) fn explain(s:&Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !s.knowledge.complete()||!matches!(s.answers["status"].as_str(),Some("unknown"|"refuted"|"inconsistent"|"conditional"))||budget<64{return Ok(None);}
 let m=if s.meaning["purposeExplanation"]["query"].is_array(){&s.meaning["purposeExplanation"]}else{&s.meaning};
 let query=if m["query"].is_array(){decode::<Vec<Atom>>(&m["query"],"original explanation query").unwrap_or_default()}else{atoms(m).unwrap_or_default()};
 if query.is_empty()||query.len()>4||query.iter().any(|a|a.validate(true).is_err()){return Ok(None);}
 let mut search=Search{s,cancel,work:budget.min(8192),nodes:0,omitted:0};let mut goals=vec![];
 for target in &query{let direct=search.expand(target,0,&BTreeSet::new())?;let contrary=search.expand(&target.opposite(),0,&BTreeSet::new())?;goals.push(json!({"originalGoal":target,"candidateProof":direct,"candidateContraryProof":contrary}));}
 if !goals.iter().any(|g|g["candidateProof"]["actualRuleRoutes"].as_array().is_some_and(|x|!x.is_empty())||g["candidateContraryProof"]["actualRuleRoutes"].as_array().is_some_and(|x|!x.is_empty())){return Ok(None);}
 let mut paragraphs=vec![];let mut surface_budget=8;
 if s.language=="en"||s.language=="auto"{for g in &goals{
  let target=surface(s,&g["originalGoal"],grant,cancel,&mut surface_budget)?;
  let lines=render(s,&g["candidateProof"],grant,cancel,&mut surface_budget)?;
  if !lines.is_empty(){paragraphs.push(format!("For the requested conclusion ({target}): {}",lines.join(" ")));}
 }}
 if !paragraphs.is_empty(){paragraphs.push("A missing or refuted premise blocks that proof route; it does not by itself prove the conclusion false. Other explanations may remain possible.".into());}
 Ok(Some(json!({"schema":"asterion.control.source-premise-obligation-frontier/1","originalQuery":query,"goalProofAndContraryRoutes":goals,"text":paragraphs.join("\n\n"),"originalAnswerStatusUnchanged":s.answers["status"],"actualRulesNotHypotheses":true,"causalIdentificationNotImpliedByLogicalRule":true,"noNewFactsAsserted":true,"boundedSearch":{"nodes":search.nodes,"workUsed":budget.min(8192)-search.work,"omitted":search.omitted},"externalEffectsAuthorized":false})))
}
