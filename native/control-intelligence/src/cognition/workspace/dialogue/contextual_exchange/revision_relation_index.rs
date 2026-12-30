//! Learn productive conversational role relevance from actual independently
//! source-qualified owner revisions. A learned pattern predicts which
//! existing source roles may belong to a related conversation scope only;
//! it does not infer a replacement, factual equivalence or causal effect.
use super::*;

#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct Frame{prior:(String,usize),current:(String,usize)}
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct RolePair{prior:usize,current:usize,prior_kind:String,current_kind:String}
#[derive(Clone)]
struct Example{frame:Frame,roles:Vec<RolePair>,stable_values:Vec<Value>,roots:BTreeSet<String>,witness:Value}
#[derive(Clone)]
struct Pattern{frame:Option<Frame>,prior_arity:usize,current_arity:usize,roles:Vec<RolePair>,examples:Vec<Example>,alternative_topologies:usize}
#[derive(Default)]
pub(super) struct RevisionRelations{patterns:Vec<Pattern>,pub incomplete:bool}
fn role_kind(row:&Value)->Option<String>{
 let role=row["actualOriginalRoleFeatureWitness"]["role"].as_str()?;
 if role.is_empty()||row["actualSourceLiteralOccurrenceRoleNotIndependentlyLocalized"]==true{return None;}
 let source_tag=row["actualOriginalRoleFeatureWitness"]["sourceHeadTag"].as_str()?;
 source_tag.split('|').next().filter(|tag|matches!(*tag,"NOUN"|"PROPN"))?;
 let role=match role{"subject"|"nsubj"=>"nominal-subject","object"|"obj"=>"nominal-object","indirect-object"|"iobj"=>"nominal-indirect-object",_=>role};
 Some(format!("{role}:nominal"))
}
fn exact_role<'a>(rows:&'a [Value],atom:&Atom,slot:usize,span:Option<[u64;2]>)->Option<(&'a Value,String)>{
 let value=atom.arguments.get(slot)?.as_str()?;
 let actual=rows.iter().filter(|r|r["entity"]==value&&r["slot"].as_u64()==Some(slot as u64)&&span.is_none_or(|[a,b]|r["originalSourceSpan"][0].as_u64().is_some_and(|x|a<=x)&&r["originalSourceSpan"][1].as_u64().is_some_and(|x|x<=b))).filter_map(|r|role_kind(r).map(|k|(r,k))).collect::<Vec<_>>();
 // Distinct exact source occurrences are kept apart; the source correction
 // must independently identify the relevant role, not just a same name.
 let first=actual.first()?;if actual.iter().any(|(r,k)|r["originalSourceSpan"]!=first.0["originalSourceSpan"]||k!=&first.1){return None;}Some((first.0,first.1.clone()))
}
fn stable_roles(old:&Atom,new:&Atom,old_rows:&[Value],new_rows:&[Value],old_span:Option<[u64;2]>)->Option<(Vec<RolePair>,Vec<Value>,Vec<Value>)>{
 let mut roles=vec![];let mut values=vec![];let mut evidence=vec![];
 for(i,value)in old.arguments.iter().enumerate(){
  let Some(name)=value.as_str().filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"))else{continue;};
  let peers=new.arguments.iter().enumerate().filter(|(_,r)|*r==value).map(|(i,_)|i).collect::<Vec<_>>();
  let [j]=peers.as_slice()else{continue;};
  if old.arguments.iter().filter(|r|*r==value).count()!=1{continue;}
  let Some((prior,prior_kind))=exact_role(old_rows,old,i,old_span)else{continue;};let Some((current,current_kind))=exact_role(new_rows,new,*j,None)else{continue;};
  roles.push(RolePair{prior:i,current:*j,prior_kind,current_kind});values.push(json!(name));evidence.push(json!({"actualPriorSourceRoleOccurrence":prior,"actualCurrentSourceRoleOccurrence":current,"actualSameOriginalNamedParticipant":name}));
 }
 (!roles.is_empty()).then_some((roles,values,evidence))
}
fn reopened_turn<'a>(s:&Interaction,rows:&BTreeMap<&'a str,Vec<&'a Value>>,source:&str,sha:&Value,atom:&Atom)->Option<&'a Value>{
 rows.get(source)?.iter().copied().find(|row|row["originalSource"]==source&&row["actualOriginalTextSha256"]==*sha&&row["actualOriginalProjectIdentity"]==json!(super::super::super::meaning_context::project_identity(s))&&
  row["originalText"].as_str().is_some_and(|text|sha==&json!(asterion_store::persistence::hash(text.as_bytes())))&&row["semanticAtoms"].as_array().is_some_and(|v|v.contains(&json!(atom)))&&
  row["actualAdmittedAct"]=="assert"&&super::super::turn_synthesis::live_expression_source(s,source))
}
fn reopened_roles(row:&Value,budget:&mut u64,c:&AtomicBool)->Option<Vec<Value>>{
 let text=row["originalText"].as_str()?;let origin=row["originalUtteranceByteSpan"][0].as_u64()?;let end=row["originalUtteranceByteSpan"][1].as_u64()?;
 let mut out=vec![];for role in row["actualOriginalSourceRoleOccurrences"].as_array()?{
  if *budget==0||c.load(Ordering::Acquire){return None;}*budget-=1;
  let Some((a,b))=role["originalSourceSpan"][0].as_u64().zip(role["originalSourceSpan"][1].as_u64()).filter(|(a,b)|origin<=*a&&*a<*b&&*b<=end)else{continue;};
  let Some((x,y))=a.checked_sub(origin).zip(b.checked_sub(origin))else{continue;};if text.get(x as usize..y as usize)!=role["actualOriginalRoleText"].as_str(){continue;}out.push(role.clone());
 }Some(out)
}
fn sample(s:&Interaction,record:&Value,change:&Value,rows:&BTreeMap<&str,Vec<&Value>>,budget:&mut u64,c:&AtomicBool)->Option<Example>{
 if change["historicalConditionalStatementPreserved"]==true||change["eventRoleRevision"]==true||change["actualOriginalUtteranceCorrection"]==true{return None;}
 let old=decode::<Atom>(&change["priorAtom"],"actual original prior correction relation").ok()?;
 let [replacement]=change["replacementAtoms"].as_array()?.as_slice()else{return None;};let new=decode::<Atom>(replacement,"actual original owner replacement relation").ok()?;
 if old.validate(true).is_err()||new.validate(true).is_err()||old==new||old.predicate.starts_with("event_")||new.predicate.starts_with("event_"){return None;}
 let revision=record["revisionSource"].as_str().filter(|v|registered_utterance(v))?;
 // A committed correction retains exact earlier and later original
 // meaning. We learn only from actually witnessed distinct source turns,
 // not from an assistant-generated hypothetical or selected answer label.
 let current=reopened_turn(s,rows,revision,&record["actualOriginalCorrectionSourceSha256"],&new)?;
 let prior_pins=record["originalPriorSourceTexts"].as_array()?.iter().filter(|r|r["actualOriginalSemanticAtoms"].as_array().is_some_and(|v|v.contains(&json!(old)))&&r["actualOriginalHistoricalSourceNotPresentFact"]!=true).collect::<Vec<_>>();
 let mut candidates=vec![];for pin in prior_pins{
  if *budget==0||c.load(Ordering::Acquire){return None;}*budget-=1;
  let Some(source)=pin["source"].as_str().filter(|v|registered_utterance(v)&&*v!=revision)else{continue;};let Some(text)=pin["originalText"].as_str()else{continue;};
  if pin["actualOriginalTextSha256"]!=asterion_store::persistence::hash(text.as_bytes())||!change["priorSources"].as_array().is_some_and(|v|v.iter().any(|r|r==source)){continue;}
  let Some(prior)=reopened_turn(s,rows,source,&pin["actualOriginalTextSha256"],&old)else{continue;};
  if (pin["actualOriginalSourceTurnReceiptDigest"]!=prior["digest"]&&pin["actualOriginalSourceTurnReceiptDigest"]!=prior["fullSourceTurnReceiptDigest"])||pin["actualOriginalSourceSpan"]!=prior["originalUtteranceByteSpan"]{continue;}
  candidates.push((source,prior));
 }
 let [(source,prior)]=candidates.as_slice()else{return None;};
 let prior_roles=reopened_roles(prior,budget,c)?;let current_roles=reopened_roles(current,budget,c)?;let (roles,stable_values,role_evidence)=stable_roles(&old,&new,&prior_roles,&current_roles,None)?;
 // Only stable named roles are used as retrieval anchors. Changed values
 // and polarity remain separate original propositions, never learned equality.
 let mut roots=BTreeSet::from([source.to_string(),revision.to_owned()]);
 for root in record["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str){if registered_utterance(root){roots.insert(root.to_owned());}}
 if roots.iter().any(|r|!rows.contains_key(r.as_str())||!super::super::turn_synthesis::live_expression_source(s,r)){return None;}
 let frame=Frame{prior:(old.predicate.clone(),old.arguments.len()),current:(new.predicate.clone(),new.arguments.len())};
 let witness=json!({"actualRevisionRecordDigest":record["digest"],"actualPriorOwnerSource":source,"actualCurrentCorrectionOwnerSource":revision,"actualOriginalPriorTextSha256":prior["actualOriginalTextSha256"],"actualCurrentCorrectionTextSha256":current["actualOriginalTextSha256"],"actualPriorSourceTurnDigest":prior["digest"],"actualCurrentSourceTurnDigest":current["digest"],"actualOriginalPriorProposition":old,"actualOriginalReplacementProposition":new,"actualStableSourceRoleOccurrences":role_evidence,"sourceRoots":roots,"actualOwnerRevisionNotUniversalEquivalence":true});
 Some(Example{frame,roles,stable_values,roots,witness})
}
fn independent_pair(examples:&[Example],abstract_role:bool,budget:&mut u64,c:&AtomicBool)->Option<(Example,Example)>{
 for(i,a)in examples.iter().enumerate(){for b in examples.iter().skip(i+1){
  if *budget==0||c.load(Ordering::Acquire){return None;}*budget-=1;
  if a.roots.is_disjoint(&b.roots)&&a.stable_values!=b.stable_values&&a.roles==b.roles&&(!abstract_role||a.frame!=b.frame){return Some((a.clone(),b.clone()));}
 }}None
}
impl RevisionRelations{
 pub(super) fn acquire(s:&Interaction,current:&[Atom],turns:&[Value],grant:&Value,budget:&mut u64,c:&AtomicBool)->Result<Self,String>{
  let mut out=Self::default();if *budget==0{return Ok(out);}let pairing_reserve=*budget/4;*budget=budget.saturating_sub(pairing_reserve);
  let current_arities=current.iter().map(|a|a.arguments.len()).collect::<BTreeSet<_>>();
  let mut turn_index=BTreeMap::<&str,Vec<&Value>>::new();for row in turns{if c.load(Ordering::Acquire)||*budget==0{out.incomplete=true;break;}*budget-=1;if let Some(source)=row["originalSource"].as_str(){turn_index.entry(source).or_default().push(row);}}
  let mut exact=BTreeMap::<Frame,Vec<Example>>::new();let mut abstracted=BTreeMap::<(usize,usize),Vec<Example>>::new();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bytes=0u64;
  let records=source_revision_discourse::pragmatic_revision_records(s);
  for record in &records{
   if c.load(Ordering::Acquire)||*budget==0{out.incomplete=true;break;}*budget-=1;
   for change in record["changes"].as_array().into_iter().flatten(){
    if c.load(Ordering::Acquire)||*budget==0{out.incomplete=true;break;}*budget-=1;
    let Some(example)=sample(s,record,change,&turn_index,budget,c)else{if *budget==0||c.load(Ordering::Acquire){out.incomplete=true;break;}continue;};if !current_arities.contains(&example.frame.current.1){continue;}
    let extent=crate::cognition::workspace::serialized_extent(&example.witness)?.saturating_mul(8);if bytes.saturating_add(extent)>memory/8{out.incomplete=true;break;}bytes=bytes.saturating_add(extent);
    abstracted.entry((example.frame.prior.1,example.frame.current.1)).or_default().push(example.clone());exact.entry(example.frame.clone()).or_default().push(example);
   }
  }
  // Resource-deferred samples cannot establish the complete candidate
  // universe. A fully reopened independent pair can still contribute a
  // relevance proposal, never a global resolution of its alternatives.
  *budget=budget.saturating_add(pairing_reserve);
  for(frame,examples)in exact{
   let mut alternatives=BTreeMap::<Vec<RolePair>,Vec<Example>>::new();for example in examples{alternatives.entry(example.roles.clone()).or_default().push(example);}let alternative_topologies=alternatives.len();
   for(roles,examples)in alternatives{
    if *budget==0||c.load(Ordering::Acquire){out.incomplete=true;break;}
    if let Some((a,b))=independent_pair(&examples,false,budget,c){out.patterns.push(Pattern{prior_arity:frame.prior.1,current_arity:frame.current.1,frame:Some(frame.clone()),roles,examples:vec![a,b],alternative_topologies});}
   }
  }
  for((prior_arity,current_arity),examples)in abstracted{
   // Source role topology is an independently replayed structural
   // hypothesis, not a global preference. Distinct supported topologies
   // remain separate; a new occurrence must match the complete stable
   // source-role pattern itself before acquiring relevance.
   let mut alternatives=BTreeMap::<Vec<RolePair>,Vec<Example>>::new();for example in examples{alternatives.entry(example.roles.clone()).or_default().push(example);}let alternative_topologies=alternatives.len();
   for(roles,examples)in alternatives{
    if *budget==0||c.load(Ordering::Acquire){out.incomplete=true;break;}
    if let Some((a,b))=independent_pair(&examples,true,budget,c){out.patterns.push(Pattern{frame:None,prior_arity,current_arity,roles,examples:vec![a,b],alternative_topologies});}
   }
  }
  Ok(out)
 }
 pub(super) fn relevant(&self,a:&Atom,current:&[Atom])->bool{
  self.patterns.iter().any(|pattern|pattern.prior_arity==a.arguments.len()&&current.iter().any(|now|pattern.current_arity==now.arguments.len()&&pattern.frame.as_ref().is_none_or(|frame|frame.prior.0==a.predicate&&frame.current.0==now.predicate)&&pattern.roles.iter().all(|role|a.arguments.get(role.prior)==now.arguments.get(role.current))))
 }
 pub(super) fn relations(&self,old:&Atom,prior_rows:&[Value],span:[u64;2],current:&[Atom],current_rows:&[Value],budget:&mut u64,c:&AtomicBool)->Vec<Value>{
  let mut out=vec![];for pattern in &self.patterns{for now in current{
   if *budget==0||c.load(Ordering::Acquire){return out;}*budget-=1;
   if old==now||old.opposite()==*now||pattern.prior_arity!=old.arguments.len()||pattern.current_arity!=now.arguments.len()||pattern.frame.as_ref().is_some_and(|frame|frame.prior.0!=old.predicate||frame.current.0!=now.predicate){continue;}
   let Some((roles,values,evidence))=stable_roles(old,now,prior_rows,current_rows,Some(span))else{continue;};
   if roles!=pattern.roles||pattern.examples.iter().any(|e|e.stable_values==values){continue;}
   out.push(json!({"actualCurrentOriginalProposition":now,"actualPriorProposition":old,"actualLearnedPragmaticRelationScope":if pattern.frame.is_some(){"source-revision-relation-family"}else{"source-disjoint-cross-family-role-topology"},"actualIndependentSourceRevisionExamples":pattern.examples.iter().map(|e|&e.witness).collect::<Vec<_>>(),"actualNewSourceRoleOccurrences":evidence,"actualPriorAndCurrentRoleTopologyReopened":true,"actualDifferentParticipantBindingThanExamples":true,"actualRetainedCompetingRoleTopologyCount":pattern.alternative_topologies,"actualCompleteRevisionPatternInventory":!self.incomplete,"retrievalRelevanceOnly":true,"noAutomaticCorrectionInferred":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}));
  }}
  out
 }
}
