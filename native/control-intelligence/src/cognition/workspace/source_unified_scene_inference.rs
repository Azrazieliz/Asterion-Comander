//! Joint source-conditioned scene hypothesis inference using Control's
//! existing exact finite factor elimination. Unknown remains a first-class
//! domain state. Role labels, source recurrence and semantic relationships
//! are jointly evaluated against actual source evidence, never assumed
//! physical identity. Scores express heuristic evidence ordering, not
//! probabilities, calibrated confidence or independently established truth.
use super::*;
use crate::cognition::factor_graph;
#[derive(Clone)]
enum Domain{Roles{occ:String,choices:Vec<String>},Recurrence{relation:String},CrossModal{relation:String},Meaning{group:String,choices:Vec<String>}}
#[derive(Clone)]
struct FactorRow{vars:Vec<usize>,scores:Vec<Option<f64>>,kind:String,relations:Vec<String>,facts:Vec<SourceRef>}
struct Problem{vars:Vec<Domain>,sizes:Vec<usize>,factors:Vec<FactorRow>}
impl Problem{
 fn new()->Self{Self{vars:vec![],sizes:vec![],factors:vec![]}}
 fn var(&mut self,v:Domain,n:usize)->usize{let i=self.vars.len();self.vars.push(v);self.sizes.push(n);i}
 fn factor(&mut self,mut vars:Vec<usize>,kind:&str,mut facts:Vec<SourceRef>,relations:Vec<String>,value:impl Fn(&BTreeMap<usize,usize>)->Option<f64>){
  vars.sort();vars.dedup();let Some(size)=vars.iter().try_fold(1usize,|x,&v|x.checked_mul(self.sizes[v]))else{return;};if size>4096||vars.is_empty(){return;}
  facts.sort();facts.dedup();let mut scores=Vec::with_capacity(size);
  for mut i in 0..size{let mut assignment=BTreeMap::new();for &v in vars.iter().rev(){assignment.insert(v,i%self.sizes[v]);i/=self.sizes[v];}scores.push(value(&assignment));}
  self.factors.push(FactorRow{vars,scores,kind:kind.into(),relations,facts});
 }

}
fn set(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn words0(s:&str)->BTreeSet<String>{token(s).into_iter().filter(|x|x.len()>1&&!matches!(x.as_str(),"the"|"and"|"with"|"from"|"source"|"region"|"actual"|"conditional")).collect()}
fn overlap_terms(a:&str,b:&str)->bool{let a=words0(a);let b=words0(b);!a.is_empty()&&!b.is_empty()&&!a.is_disjoint(&b)}
fn cue_weight(c:&ConceptCandidate)->f64{
 if c.qualified_prior_reference.is_some(){1.35}else if c.authority=="exact-same-lease-retained-native-class-hypothesis"{0.9}
 else if c.authority.contains("original-document-text-geometry")||c.authority=="exact-selected-serialized-source-text"{0.8}
 else if c.authority.contains("class-hypothesis")||c.authority.contains("crop-conditional-phrase"){0.42}else{0.25}
}
fn roles(scene:&Scene,o:&str)->Vec<String>{
 let mut rows=scene.concepts.iter().filter(|c|c.occurrence==o).collect::<Vec<_>>();rows.sort_by(|a,b|cue_weight(b).total_cmp(&cue_weight(a)).then(a.id.cmp(&b.id)));
 let mut seen=BTreeSet::new();rows.into_iter().filter(|c|seen.insert(token(&c.phrase).join(" "))).take(4).map(|c|c.id.clone()).collect()
}
fn recurrence_support(r:&Relation)->f64{
 if r.source_relation.contains("exact unchanged source region pixels"){return 1.6;}
 if r.source_attributes.iter().any(|a|a["conditionalSourceTextureRecurrenceSupported"]==true||a["conditionalSourceDistinctTextureRecurrenceSupported"]==true){return 1.4;}
 if r.source_attributes.iter().any(|a|a["conditionalSourceTextureRecurrenceSupported"]==false||a["conditionalSourceDistinctTextureRecurrenceSupported"]==false){return -0.75;}
 if r.source_relation.contains("unresolved")||r.source_relation.contains("competing"){return -0.5;}
 // An actual native correspondence observation is useful structural
 // context, but alone is not independent physical identity evidence.
 if r.status==Status::Measured{0.5}else{0.15}
}
fn subject_terms(scene:&Scene,goal:&Value,h:&SemanticHypothesis)->Option<(String,String)>{
 let a=scene.occurrences.get(h.subjects.first()?)?;let b=scene.occurrences.get(h.subjects.get(1)?)?;
 let ctx=&goal["actualPerceptualNativeSemanticPropositionContext"];
 for r in ctx["actualConditionalNativeSourcePropositionRoleBindings"].as_array().into_iter().flatten(){let p=&r["actualConditionallyBoundSourceParticipantRoleRelationWitness"];let st=&r["actualOriginalSourceNativeStatement"];
  if st["nativeSourcePredicate"]!=h.predicate||p["actualFirstSourceRoleNode"]!=a.source_node||p["actualSecondSourceRoleNode"]!=b.source_node||h.negative!=(st["nativeSourceNegativePolarity"]==true){continue;}
  if let Scope::Raster{pin,coordinates}=&a.scope{if p["actualSharedOriginalRasterSha256"]==*pin&&p["actualSharedSourceCoordinateScope"]==*coordinates{return Some((st["nativeSourceSubject"].as_str()?.into(),st["nativeSourceObject"].as_str()?.into()));}}
 }
 for r in ctx["conditionalPreviouslyQualifiedNativeSourceRelationTransfer"].as_array().into_iter().flatten(){if r["nativeSourcePredicate"]!=h.predicate||r["actualPriorSourceReferencesRevalidated"]!=true{continue;}if let Scope::Raster{pin,coordinates}=&a.scope{if r["actualCurrentOriginalSourceRasterSha256"]!=*pin||r["actualCurrentSourceCoordinateScope"]!=*coordinates{continue;}}else{continue;}
  for p in r["conditionalNativeSourcePropositionRoleBindings"].as_array().into_iter().flatten(){if p["conditionalSubjectSourceRoleNode"]==a.source_node&&p["conditionalObjectSourceRoleNode"]==b.source_node{let terms=|key:&str|p[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");return Some((terms("conditionalSubjectSourceCueTerms"),terms("conditionalObjectSourceCueTerms")));}}
 }
 None
}
fn active_occurrences(scene:&Scene,response:&Value,objective:&str)->Vec<String>{
 let q=terms0(objective);let selected=set(&response["selectedOccurrenceIds"]);let mut scores=BTreeMap::<String,usize>::new();
 for o in scene.occurrences.values(){let mut n=usize::from(selected.contains(&o.id))*6;
  n+=scene.concepts.iter().filter(|c|c.occurrence==o.id).map(|c|terms0(&c.phrase).intersection(&q).count()*4+usize::from(c.qualified_prior_reference.is_some())*2).max().unwrap_or(0);
  n+=scene.hypotheses.iter().filter(|h|h.subjects.contains(&o.id)).count().min(4)*2;
  if n>0{scores.insert(o.id.clone(),n);}
 }
 let mut out=scores.into_iter().collect::<Vec<_>>();out.sort_by_key(|(_,n)|std::cmp::Reverse(*n));let mut ids=out.into_iter().take(6).map(|r|r.0).collect::<BTreeSet<_>>();
 // Expand only actual interdependent source links, not arbitrary geometry
 // nearest-neighbour or matching labels. Keep their unresolved alternatives.
 let mut linked=Vec::new();for r in scene.relations.values().filter(|r|matches!(r.relation,RelationKind::RoleRecurrence|RelationKind::SemanticProposition|RelationKind::EventParticipation)){if ids.contains(&r.from)^ids.contains(&r.to){let id=if ids.contains(&r.from){&r.to}else{&r.from};let priority=usize::from(r.relation==RelationKind::RoleRecurrence)*2+usize::from(r.relation==RelationKind::SemanticProposition);linked.push((priority,id.clone()));}}
 for h in &scene.hypotheses{if h.subjects.iter().any(|id|ids.contains(id)){for id in &h.subjects{linked.push((4,id.clone()));}}}
 linked.sort_by_key(|r|std::cmp::Reverse(r.0));for(_,id)in linked{if ids.len()>=10{break;}if scene.occurrences.contains_key(&id){ids.insert(id);}}
 ids.into_iter().collect()
}
fn build(scene:&Scene,goal:&Value,response:&Value,objective:&str,c:&AtomicBool)->Result<Problem,String>{
 let mut p=Problem::new();let mut lookup=BTreeMap::<String,usize>::new();let active=active_occurrences(scene,response,objective);
 for occ in &active{stop(c)?;let choices=roles(scene,occ);let size=choices.len()+1;let i=p.var(Domain::Roles{occ:occ.clone(),choices:choices.clone()},size);lookup.insert(occ.clone(),i);
  let rows=choices.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let refs=rows.iter().flat_map(|x|x.source_facts.iter().cloned()).collect::<Vec<_>>();
  // Each source role alternative uses its strongest original cue; repeated
  // observations of the same pixels do not get stacked as separate votes.
  p.factor(vec![i],"competing-source-role-evidence",refs,vec![],|a|Some(if a[&i]==0{0.5}else{cue_weight(rows[a[&i]-1])}));
 }
 // Conditional recurrence links introduce a separate unknown/association
 // variable, not an automatic merge of the two source occurrences.
 let mut links=scene.relations.values().filter(|r|r.relation==RelationKind::RoleRecurrence&&lookup.contains_key(&r.from)&&lookup.contains_key(&r.to)).collect::<Vec<_>>();
 links.sort_by(|a,b|recurrence_support(b).abs().total_cmp(&recurrence_support(a).abs()));let mut used=BTreeSet::new();
 for r in links.into_iter().take(16){stop(c)?;let a=lookup[&r.from];let b=lookup[&r.to];if a==b||!used.insert((a.min(b),a.max(b))){continue;}let z=p.var(Domain::Recurrence{relation:r.id.clone()},2);let support=recurrence_support(r);
  p.factor(vec![z],"source-recurrence-structural-evidence",r.source_facts.clone(),vec![r.id.clone()],|v|Some(if v[&z]==0{0.5}else{support}));
  let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};
  let ca=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let cb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();
  // Semantic similarity alone never enables the recurrence state. If
  // independently supported structural recurrence exists, role meanings
  // may cohere or conflict; unknown role remains viable.
  p.factor(vec![a,b,z],"joint-recurrence-role-compatibility",r.source_facts.clone(),vec![r.id.clone()],|v|{
   if v[&z]==0||v[&a]==0||v[&b]==0{return Some(0.0);}let x=ca[v[&a]-1];let y=cb[v[&b]-1];let same=overlap_terms(&x.phrase,&y.phrase);
   Some(if support>0.5&&same{0.7}else if support>0.5&&!same{-0.45}else{0.0})
  });
 }
 // Temporal and cross-modal semantic associations are distinct from
 // source identity. The same candidate role assignments must explain
 // both, with exact comparable time bounds where available.
 let mut cross=scene.relations.values().filter(|r|matches!(r.relation,RelationKind::EventParticipation|RelationKind::SemanticProposition|RelationKind::SourceConnection)&&lookup.contains_key(&r.from)&&lookup.contains_key(&r.to)).collect::<Vec<_>>();
 cross.sort_by_key(|r|std::cmp::Reverse((usize::from(r.source_relation.contains("surviving native acoustic-prefix")||r.source_relation.contains("same-lease")),usize::from(r.relation==RelationKind::SemanticProposition),r.source_facts.len().min(4))));
 let mut used_cross=BTreeSet::new();for r in cross.into_iter().take(10){stop(c)?;let a=lookup[&r.from];let b=lookup[&r.to];if a==b||!used_cross.insert((a.min(b),a.max(b))){continue;}let x=&scene.occurrences[&r.from];let y=&scene.occurrences[&r.to];
  let lexical=r.relation==RelationKind::SemanticProposition&&(r.source_relation.contains("lexical")||r.source_relation.contains("attention"));
  let actual_overlap=if x.scope==y.scope{if let(Some(a),Some(b))=(&x.source_interval,&y.source_interval){let ga=i64::try_from(a.guard).unwrap_or(i64::MAX);let gb=i64::try_from(b.guard).unwrap_or(i64::MAX);if a.end.saturating_sub(ga)>b.start.saturating_add(gb)&&a.start.saturating_add(ga)<b.end.saturating_sub(gb){Some(true)}else if a.end.saturating_add(ga)<b.start.saturating_sub(gb)||b.end.saturating_add(gb)<a.start.saturating_sub(ga){Some(false)}else{None}}else{None}}else{None};
  let support=if r.source_relation.contains("overlap"){match actual_overlap{Some(true)=>1.15,Some(false)=>-1.6,None=>0.15}}else if lexical&&r.source_relation.contains("surviving native acoustic-prefix"){0.9}else if lexical{0.6}else if r.status==Status::Measured{0.7}else{0.2};
  let z=p.var(Domain::CrossModal{relation:r.id.clone()},2);p.factor(vec![z],"actual-source-scoped-cross-modal-relationship",r.source_facts.clone(),vec![r.id.clone()],|v|Some(if v[&z]==0{0.5}else{support}));
  if lexical{
   let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let aa=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let bb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let shared=r.source_attributes.iter().flat_map(|x|x["actualSurvivingPrefixAndFinalCueTerms"].as_array().into_iter().flatten().filter_map(Value::as_str)).flat_map(words0).collect::<BTreeSet<_>>();
   p.factor(vec![a,b,z],"native-cross-modal-candidate-reference-role-constraint",r.source_facts.clone(),vec![r.id.clone()],|v|{if v[&z]==0{return Some(0.0);}let mut score=0.;for(state,choices)in [(v[&a],&aa),(v[&b],&bb)]{if state>0&&!shared.is_empty(){score+=if words0(&choices[state-1].phrase).is_disjoint(&shared){-0.45}else{0.5};}}Some(score)});
  }
 }
 let mut groups=BTreeMap::<String,Vec<&SemanticHypothesis>>::new();for h in &scene.hypotheses{if h.subjects.len()==2&&h.subjects.iter().all(|id|lookup.contains_key(id)){let key=if let Some(prior)=&h.prior_transfer_id{fingerprint(&(&h.alternative_group,prior,h.negative))}else if let Some((a,b))=subject_terms(scene,goal,h){fingerprint(&(&h.alternative_group,token(&a),token(&b),h.negative))}else{h.id.clone()};groups.entry(key).or_default().push(h);}}
 let mut groups=groups.into_iter().collect::<Vec<_>>();groups.sort_by_key(|(_,r)|std::cmp::Reverse(r.iter().map(|h|h.support_relations.len()+h.counter_relations.len()).max().unwrap_or(0)));
 for(group,mut rows)in groups.into_iter().take(8){stop(c)?;rows.sort_by_key(|h|std::cmp::Reverse((h.support_relations.len(),usize::MAX-h.counter_relations.len())));rows.truncate(4);
  let z=p.var(Domain::Meaning{group,choices:rows.iter().map(|h|h.id.clone()).collect()},rows.len()+1);
  let refs=rows.iter().flat_map(|h|h.source_facts.iter().cloned()).collect::<Vec<_>>();let proofs=rows.iter().flat_map(|h|h.support_relations.iter().chain(&h.counter_relations).cloned()).collect::<Vec<_>>();
  p.factor(vec![z],"actual-source-semantic-proposition-and-counterevidence",refs,proofs,|v|{let i=v[&z];Some(if i==0{0.5}else{let h=rows[i-1];let support=usize::from(!h.support_relations.is_empty())as f64*1.5;let conflict=usize::from(!h.counter_relations.is_empty())as f64*2.;0.25+support-conflict+if h.prior_transfer_id.is_some(){0.35}else{0.}})});
  for(i,h)in rows.iter().enumerate(){let a=lookup[&h.subjects[0]];let b=lookup[&h.subjects[1]];if a==b{continue;}let Some((subject,object))=subject_terms(scene,goal,h)else{continue;};
   let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let aa=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let bb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();
   p.factor(vec![a,b,z],"native-source-statement-joint-participant-meaning",h.source_facts.clone(),h.support_relations.iter().chain(&h.counter_relations).cloned().collect(),|v|{
    if v[&z]!=i+1{return Some(0.0);}let mut score=0.;for (state,candidates,terms)in [(v[&a],&aa,&subject),(v[&b],&bb,&object)]{if state>0&&!terms.trim().is_empty(){score+=if overlap_terms(&candidates[state-1].phrase,terms){0.65}else{-0.6};}}Some(score)
   });
  }
 }
 Ok(p)
}
fn factor_values(p:&Problem)->Vec<Value>{p.factors.iter().map(|f|json!({"variables":f.vars,"logScores":f.scores})).collect()}
fn solve(p:&Problem,extra:Option<(usize,usize)>,memory:u64,work:u64,c:&AtomicBool)->Result<Value,String>{
 let mut factors=factor_values(p);if let Some((v,state))=extra{let scores=(0..p.sizes[v]).map(|i|if i==state{None}else{Some(0.0)}).collect::<Vec<_>>();factors.push(json!({"variables":[v],"logScores":scores}));}
 factor_graph::execute(&json!({"domainCardinalities":p.sizes,"factors":factors,"grant":{"steps":work,"memoryBytes":memory}}),c)
}
fn assignment(v:&Value)->Option<Vec<usize>>{if v["state"]!="maximum"||v["globalMaximumEstablishedForSuppliedFactors"]!=true{return None;}serde_json::from_value(v["assignment"].clone()).ok()}
fn describe(p:&Problem,scene:&Scene,states:&[usize],score:f64)->Value{
 let mut roles=Vec::new();let mut recurrence=Vec::new();let mut cross_modal=Vec::new();let mut meaning=Vec::new();
 for(i,v)in p.vars.iter().enumerate(){let state=states[i];match v{
  Domain::Roles{occ,choices}=>{let chosen=state.checked_sub(1).and_then(|i|choices.get(i));let row=chosen.and_then(|id|scene.concepts.iter().find(|c|c.id==*id));
   roles.push(json!({"actualSourceOccurrenceId":occ,"conditionalChosenSourceRoleCandidateId":chosen,"conditionalRolePhrase":row.map(|x|&x.phrase),"actualCompetingRoleCandidateIds":choices,"unresolvedRoleStateSelected":state==0}));},
  Domain::Recurrence{relation}=>recurrence.push(json!({"actualSourceRelationId":relation,"conditionalSharedSourceRecurrenceSelected":state==1,"physicalIdentityEstablished":false})),
  Domain::CrossModal{relation}=>cross_modal.push(json!({"actualSourceRelationId":relation,"conditionalSourceAssociationSelected":state==1,"physicalInteractionOrCausationEstablished":false})),
  Domain::Meaning{group,choices}=>meaning.push(json!({"actualCompetingSemanticHypothesisGroup":group,"conditionalChosenSemanticHypothesisId":state.checked_sub(1).and_then(|i|choices.get(i)),"actualCompetingSemanticHypothesisIds":choices,"unresolvedSemanticRelationStateSelected":state==0}))
 }}
 let mut proof=Vec::new();for(i,f)in p.factors.iter().enumerate(){let k=f.vars.iter().fold(0usize,|n,v|n*p.sizes[*v]+states[*v]);let contribution=f.scores[k];if contribution!=Some(0.){proof.push(json!({"actualFactorOrdinal":i,"factorKind":f.kind,"heuristicEvidenceContribution":contribution,"actualSourceFactReferences":f.facts,"actualSourceRelationOrProofIds":f.relations}));}}
 json!({"conditionalSceneInterpretationId":fingerprint(&states),"heuristicJointEvidenceScoreNotProbability":score,"actualRoleAssignments":roles,"actualConditionalSourceRecurrenceAssignments":recurrence,"actualConditionalCrossModalAssignments":cross_modal,"actualConditionalMeaningAssignments":meaning,"actualContributingFactors":proof,"noPhysicalIdentityOrCausalTruthEstablished":true})
}
pub(super) fn analyze(scene:&Scene,goal:&Value,response:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let available_work=grant["work"].as_u64().unwrap_or(10000);if available_work<384{return Ok(Value::Null);}let p=build(scene,goal,response,objective,c)?;if p.vars.len()<2||p.sizes.iter().all(|n|*n==1){return Ok(Value::Null);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/5;let mut remaining=(available_work/3).min(25000);
 let first=solve(&p,None,memory,remaining,c)?;if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint source scene inference".into());}
 let Some(best)=assignment(&first)else{return Ok(json!({"schema":"asterion.control.source-scene-joint-factor-interpretation/1","actualFactorCount":p.factors.len(),"actualFiniteHypothesisDomainSizes":p.sizes,"exactJointInferenceUnresolved":true,"actualOriginalSolverOutcome":first["state"],"actualSolverBlocker":first["blocker"],"sourceInterpretationNotReplacedByApproximation":true}));};
 let score=first["logScore"].as_f64().unwrap_or(0.);remaining=remaining.saturating_sub(first["candidateValuesTested"].as_u64().unwrap_or(remaining));
 let mut alternatives=vec![(score,best.clone())];let mut probed=Vec::new();let mut order=(0..p.vars.len()).collect::<Vec<_>>();order.sort_by_key(|&i|std::cmp::Reverse((usize::from(matches!(&p.vars[i],Domain::Meaning{..})),usize::from(best[i]!=0),p.sizes[i])));
 // A constrained exact optimum with one best state excluded yields a
 // competing whole interpretation, not a local second-ranked class. Limit
 // branches by the actual remaining work grant and disclose incomplete
 // alternative coverage; no claim of an exhaustive second-best if omitted.
 for i in order.into_iter().filter(|i|p.sizes[*i]>1).take(5){stop(c)?;if remaining<64{break;}let budget=remaining.min(6000);let r=solve(&p,Some((i,best[i])),memory,budget,c)?;let tested=r["candidateValuesTested"].as_u64().unwrap_or(budget);remaining=remaining.saturating_sub(tested);let exact=r["complete"]==true;
  probed.push(json!({"actualExcludedBestDomainIndex":i,"actualExcludedState":best[i],"actualConstrainedSolverOutcome":r["state"],"exactConstrainedOptimumOrInfeasibility":exact}));
  if let Some(a)=assignment(&r){if !alternatives.iter().any(|(_,v)|v==&a){alternatives.push((r["logScore"].as_f64().unwrap_or(0.),a));}}
 }
 alternatives.sort_by(|a,b|b.0.total_cmp(&a.0));let mut disputed=Vec::new();for i in 0..p.vars.len(){let states=alternatives.iter().map(|(_,a)|a[i]).collect::<BTreeSet<_>>();if states.len()>1{disputed.push(json!({"actualCompetingDomainIndex":i,"actualOriginalSourceOccurrenceOrRelation":match &p.vars[i]{Domain::Roles{occ,..}=>occ,Domain::Recurrence{relation}|Domain::CrossModal{relation}=>relation,Domain::Meaning{group,..}=>group},"actualAlternativeStates":states,"conditionalDiscriminatingEvidenceNeed":match &p.vars[i]{Domain::Roles{..}=>"distinct source-supported role meaning or separately qualified original reference",Domain::Recurrence{..}=>"independent source region or temporal correspondence evidence that distinguishes recurrence from unrelated observations",Domain::CrossModal{..}=>"independently reviewed compatible source timing or actual source-local reference evidence",Domain::Meaning{..}=>"direct same-scope measured relation or explicit attributed source statement that resolves the competing role/relationship assignments"}}));}}
 let rows=alternatives.iter().take(4).map(|(score,a)|describe(&p,scene,a,*score)).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.source-scene-joint-factor-interpretation/1","actualFiniteHypothesisDomainSizes":p.sizes,"actualDomainSourceIdentities":p.vars.iter().map(|v|match v{Domain::Roles{occ,..}=>json!({"kind":"role","actualSourceOccurrence":occ}),Domain::Recurrence{relation}=>json!({"kind":"recurrence","actualSourceRelation":relation}),Domain::CrossModal{relation}=>json!({"kind":"cross-modal","actualSourceRelation":relation}),Domain::Meaning{group,..}=>json!({"kind":"semantic-relation","actualAlternativeGroup":group})}).collect::<Vec<_>>(),"actualFactorCount":p.factors.len(),"actualVariableEliminationOrder":first["eliminationOrder"],"actualLargestInducedFactorEntries":first["largestFactorEntries"],"exactBestForAdmittedSourceFactors":true,"actualCompetingWholeSceneInterpretations":rows,"actualBestStateExclusionAssessments":probed,"allAlternativeDomainsIndependentlyExcludedAndSolved":probed.len()==p.sizes.iter().filter(|n|**n>1).count()&&probed.iter().all(|r|r["exactConstrainedOptimumOrInfeasibility"]==true),"actualCompetingInterpretationEvidenceNeeds":disputed,"scoresAreHeuristicOrderingNotConfidence":true,"selectedSourceScopeAndFiniteDomainsOnly":true,"unselectedSourceOccurrencesOrCompetingDomainsNotRuledOut":true,"physicalIdentityOrIndependentSceneTruthEstablished":false}))
}
pub(super) fn statements(v:&Value)->Vec<String>{
 let rows=v["actualCompetingWholeSceneInterpretations"].as_array();let Some(rows)=rows else{return vec![];};let Some(a)=rows.first()else{return vec![];};let mut phrases=Vec::new();for r in a["actualRoleAssignments"].as_array().into_iter().flatten(){if let Some(name)=r["conditionalRolePhrase"].as_str(){phrases.push(format!("‘{name}’"));}}
 let rec=a["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalSharedSourceRecurrenceSelected"]==true).count();let cross=a["actualConditionalCrossModalAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalSourceAssociationSelected"]==true).count();let sem=a["actualConditionalMeaningAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalChosenSemanticHypothesisId"].is_string()).count();let mut out=Vec::new();
 if !phrases.is_empty(){out.push(format!("The joint source-conditioned interpretation associates {} as candidate region meanings, together with {rec} conditional recurrence link(s), {cross} cross-modal association(s), and {sem} source semantic relation proposal(s). This ranks one coherent assignment of the admitted evidence, not established physical identities.",phrases.into_iter().take(5).collect::<Vec<_>>().join(", ")));}
 if rows.len()>1{let disputed=v["actualCompetingInterpretationEvidenceNeeds"].as_array().map_or(0,Vec::len);out.push(format!("There are competing whole-scene interpretations affecting {disputed} source-role or relation decisions. Distinguishing source evidence is still needed; omitted alternatives are not ruled out."));}out
}
