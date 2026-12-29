//! Signed proof contradiction analysis inside one actual conditional
//! source world. A source may contradict itself, or separately acquired
//! measurements and reported claims may conflict even without another
//! world assignment. Keep every independently witnessed proof route and
//! identify which original premises must be reinspected, not which source
//! to arbitrarily discard.
use super::*;

const VERSION:&str="asterion.control.native-original-source-proof-conflict/1";
#[derive(Clone,Serialize)]
struct Anchor{
 id:String,kind:String,roots:BTreeSet<String>,refs:Vec<SourceRef>,witness:Value
}
#[derive(Clone,Serialize)]
struct Route{
 id:String,belief:String,goal:Value,roles:BTreeSet<String>,roots:BTreeSet<String>,anchors:BTreeSet<String>,complete:bool
}
#[derive(Default)]
struct Group{positive:Vec<Route>,negative:Vec<Route>,atom:Option<Atom>,bindings:Value}
fn ref_root(r:&SourceRef)->&str{match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>source_root}}
fn shape(r:&SourceRef)->bool{match r{
 SourceRef::OriginalFact{source_root,source_fact_id,source_fact_digest}=>!source_root.is_empty()&&!source_fact_id.is_empty()&&valid_pin(source_fact_digest),
 SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span,source_selected_scope_digest}=>!source_root.is_empty()&&valid_pin(source_artifact_sha256)&&valid_pin(source_byte_span_digest)&&valid_pin(source_selected_scope_digest)&&source_byte_span[0]<source_byte_span[1]
}}
fn read_refs(v:&Value)->Option<Vec<SourceRef>>{let r=serde_json::from_value::<Vec<SourceRef>>(v.clone()).ok()?;(!r.is_empty()&&r.iter().all(shape)).then(||proof_refs(r))}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn charge(work:&mut u64)->bool{if *work==0{false}else{*work-=1;true}}
fn reserve(v:&Value,resident:&mut u64,memory:u64)->Result<bool,String>{
 let n=crate::cognition::engineering::resident_bytes(v)?.saturating_mul(2);if resident.saturating_add(n)>memory{return Ok(false);}*resident+=n;Ok(true)
}
fn premise_kind(scene:&Scene,v:&Value)->&'static str{
 let c=&v["actualCanonicalSceneWitness"];
 // Different source channels have different epistemic force. In
 // particular a measured image relation is not proof of a physical claim.
 if c["actualOriginalSourceMeasuredPropertyPremise"]==true||c["actualOriginalMeasuredSourceRelation"].is_string()||c["actualOriginalObserverRelationWitnessDigest"].is_string()||c["actualExactOriginalSourceStructuralEvidenceChannel"].is_object(){return "independently-revalidated-original-projected-measurement";}
 if c["actualSourceSemanticHypothesisId"].as_str().is_some_and(|id|scene.hypotheses.iter().any(|h|h.id==id&&h.status==Status::Attributed))||c["actualExactOriginalDocumentSourceAttributionContext"].is_object()||c["actualOriginalAttributedEventPredicate"].is_string()||c["actualNativeCrossModalOriginalEventMeaningGrounding"].is_object(){return "original-source-attributed-semantic-claim";}
 if c["actualOriginalSourceRelationId"].as_str().is_some_and(|id|scene.relations.get(id).is_some_and(|r|r.status==Status::Measured)){return "independently-revalidated-original-projected-measurement";}
 "conditional-source-grounded-interpretation"
}
fn anchor(kind:&str,roots:BTreeSet<String>,refs:Vec<SourceRef>,witness:Value)->Anchor{
 let id=fingerprint(&(kind,&roots,&refs,&witness));Anchor{id,kind:kind.into(),roots,refs,witness}
}
fn source_anchor(scene:&Scene,atom:&Value,w:&Value,proof_roots:&BTreeSet<String>)->Option<Anchor>{
 if w["notAdmittedWorldFact"]!=true{return None;}
 let refs=read_refs(&w["actualSourceFactReferences"])?;let roots=refs.iter().map(|r|ref_root(r).to_owned()).collect::<BTreeSet<_>>();
 if !roots.is_subset(proof_roots){return None;}
 Some(anchor(premise_kind(scene,w),roots,refs,json!({"actualOriginalNativePremiseAtom":atom,"actualOriginalSourcePremiseProofDigest":fingerprint(w),"actualCanonicalSourcePremiseWitness":w["actualCanonicalSceneWitness"],"actualOriginalConditionalSourcePremiseBasis":w["conditionalPremiseBasis"]})))
}
fn rule_anchor(w:&Value,proof_roots:&BTreeSet<String>)->Option<Anchor>{
 let id=w["actualNativeRuleId"].as_str()?;let roots=strings(&w["actualRuleSourceRoots"]);
 if id.is_empty()||!roots.is_subset(proof_roots)||!w["actualNativeRule"].is_object(){return None;}
 let kind=if w["genericImplementedStructuralAlgebraNotAcquiredDomainFact"]==true{"implemented-source-structural-rule"}else{"acquired-original-knowledge-rule"};
 Some(anchor(kind,roots,vec![],json!({"actualNativeRuleId":id,"actualExactNativeRule":w["actualNativeRule"],"actualOriginalNativeRuleDigest":fingerprint(&w["actualNativeRule"])})))
}
fn background_anchor(w:&Value,proof_roots:&BTreeSet<String>)->Option<Anchor>{
 let id=w["actualAcquiredBackgroundFactId"].as_str()?;let roots=strings(&w["actualAcquiredOriginalKnowledgeSourceRoots"]);
 if id.is_empty()||roots.is_empty()||!roots.is_subset(proof_roots)||!w["actualExactAcquiredBackgroundFact"].is_object(){return None;}
 let fact=serde_json::from_value::<Fact>(w["actualExactAcquiredBackgroundFact"].clone()).ok()?;let digest=fingerprint(&fact);if w["actualBackgroundFactDigest"]!=digest{return None;}
 Some(anchor("acquired-original-knowledge-fact",roots,vec![],json!({"actualAcquiredBackgroundFactId":id,"actualExactAcquiredBackgroundFact":w["actualExactAcquiredBackgroundFact"],"actualBackgroundFactDigest":digest})))
}
fn route(scene:&Scene,p:&Value,matcher:&Value,work:&mut u64,c:&AtomicBool)->Result<Option<(Route,Vec<Anchor>)>,String>{
 let Some(belief)=p["actualConditionalNativeProofBeliefId"].as_str().filter(|v|!v.is_empty())else{return Ok(None);};
 let proof_roots=strings(&p["actualOriginalProofSourceRoots"]);if proof_roots.is_empty(){return Ok(None);}
 let roles=strings(&p["actualBoundSourceOccurrenceIds"]);if roles.is_empty()||roles.iter().any(|id|scene.occurrences.get(id).is_none_or(|o|o.source_facts.is_empty())){return Ok(None);}
 let mut anchors=BTreeMap::<String,Anchor>::new();let mut complete=true;
 let mut insert=|a:Option<Anchor>|if let Some(a)=a{anchors.entry(a.id.clone()).or_insert(a);}else{complete=false;};
 if p["actualOriginalCurrentGoalNativePremise"]==true&&p["actualGoalConditionedPremiseNotNativeRuleConclusionOrWorldFact"]==true{
  insert(source_anchor(scene,&p["actualConditionalInferredAtom"],&p["actualOriginalSourceConditionedPremiseWitness"],&proof_roots));
 }else{
  let Some(rows)=p["actualOriginalSourceConditionedPremises"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
  for r in rows{stop(c)?;if !charge(work){return Ok(None);}insert(source_anchor(scene,&r["actualNativeAtom"],&r["actualSceneProofReference"],&proof_roots));}
  for w in p["actualNativeRuleWitnesses"].as_array().into_iter().flatten(){stop(c)?;if !charge(work){return Ok(None);}insert(rule_anchor(w,&proof_roots));}
  for w in p["actualRelevantAcquiredBackgroundKnowledgeWitnesses"].as_array().into_iter().flatten(){stop(c)?;if !charge(work){return Ok(None);}insert(background_anchor(w,&proof_roots));}
 }
 if anchors.is_empty(){return Ok(None);}
 let represented=anchors.values().flat_map(|a|a.roots.iter().cloned()).collect::<BTreeSet<_>>();complete&=proof_roots.is_subset(&represented);
 let keys=anchors.keys().cloned().collect::<BTreeSet<_>>();let id=fingerprint(&(belief,&keys,&proof_roots,&roles,matcher));
 Ok(Some((Route{id,belief:belief.into(),goal:matcher.clone(),roles,roots:proof_roots,anchors:keys,complete},anchors.into_values().collect())))
}
fn inspect(routes:&[Route],opposite:&BTreeSet<String>,anchors:&BTreeMap<String,Anchor>,work:&mut u64,c:&AtomicBool)->Result<Value,String>{
 let mut exclusive=true;let mut sets=vec![];let mut complete=routes.iter().all(|r|r.complete);
 let keys=routes.iter().flat_map(|r|r.anchors.iter().cloned()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 let index=keys.iter().enumerate().map(|(i,id)|(id.as_str(),i)).collect::<BTreeMap<_,_>>();
 for r in routes{
  let unique=r.anchors.difference(opposite).collect::<Vec<_>>();let refs=if unique.is_empty(){exclusive=false;r.anchors.iter().collect::<Vec<_>>()}else{unique};
  let s=refs.into_iter().filter_map(|id|index.get(id.as_str()).copied()).collect::<BTreeSet<_>>();
  if s.is_empty(){complete=false;continue;}sets.push(s);
 }
 let (planned,optimal)=super::plan_sets(&sets,work,c)?;
 let rows=planned.into_iter().filter_map(|i|keys.get(i)).filter_map(|id|anchors.get(id)).map(|a|{
  json!({"actualExactOriginalProofInspectionAnchor":a,"actualProofRouteIdsRelyingOnThisAnchor":routes.iter().filter(|r|r.anchors.contains(&a.id)).map(|r|&r.id).collect::<Vec<_>>(),"actualAnchorAlsoSupportsAnOpposingProof":opposite.contains(&a.id),"actualEvidenceInspectionNotSourceDeletionOrTruthReversal":true})
 }).collect::<Vec<_>>();
 let covered=rows.iter().flat_map(|r|r["actualProofRouteIdsRelyingOnThisAnchor"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 Ok(json!({"actualSelectedOriginalPremiseReinspectionPlan":rows,"actualAllRetainedSupportingProofRoutesHaveInspectionAnchor":covered.len()==routes.len(),"actualInspectionPlanOnlyExclusiveToThisPolarity":exclusive,"actualMinimumInspectionPlanForAdmittedProofRoutesEstablished":optimal&&complete&&covered.len()==routes.len(),"actualReinspectionNotProofInvalidationOrNewCaptureAuthorization":true}))
}
fn goal_key(world:&str,atom:&Atom,m:&Value)->Option<(String,String,String,String)>{
 if m["actualCurrentGoalProofPriority"].as_u64().unwrap_or(0)<1000||m["actualUnresolvedSourceGoalReferentCount"]!=0||m["actualIncompatibleNativeArgumentCount"]!=0{return None;}
 let goal=&m["actualOriginalNativeGoalClauseWitness"];let clause=goal["actualOriginalNativeGoalClauseDigest"].as_str()?;let q=serde_json::from_value::<Atom>(goal["actualOriginalNativeGoalClauseAtom"].clone()).ok()?;
 if q.predicate!=atom.predicate||q.arguments.len()!=atom.arguments.len()||!m["actualNativeGoalVariableBindings"].is_object(){return None;}
 let mut base=atom.clone();base.negative=false;
 Some((world.into(),fingerprint(&(clause,q)),fingerprint(&base),fingerprint(&m["actualNativeGoalVariableBindings"])))
}
pub(super) fn analyze(scene:&Scene,proofs:&[Value],work:&mut u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let mut groups=BTreeMap::<(String,String,String,String),Group>::new();let mut anchors=BTreeMap::<String,Anchor>::new();let mut seen=BTreeSet::new();let mut deferred=0usize;let mut resident=0u64;let mut incomplete_worlds=BTreeSet::new();
 // Index actual opposite signed matches first. Most ordinary goals have
 // no opposing proof; avoid cloning all their source dependency graphs.
 let mut signs=BTreeMap::<(String,String,String,String),u8>::new();
 let mut scan_complete=true;
 'scan:for w in proofs{
  let Some(world)=w["actualConditionalSceneInterpretationId"].as_str()else{continue;};
  for p in w["actualCurrentGoalConditionedNativePremiseProofs"].as_array().into_iter().flatten().chain(w["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten()){
   stop(c)?;if !charge(work){scan_complete=false;break 'scan;}
   let Ok(atom)=serde_json::from_value::<Atom>(p["actualConditionalInferredAtom"].clone())else{continue;};if atom.validate(true).is_err(){continue;}
   for m in p["actualExactOriginalGoalProofActivation"]["actualConditionalGoalArgumentMatches"].as_array().into_iter().flatten(){if !charge(work){scan_complete=false;break 'scan;}if let Some(key)=goal_key(world,&atom,m){*signs.entry(key).or_default()|=if atom.negative{2}else{1};}}
  }
 }
 signs.retain(|_,v|*v==3);
 if signs.is_empty(){return Ok(json!({"schema":VERSION,"actualOriginalSameWorldSignedGoalProofConflicts":[],"actualOriginalSignedGoalOppositionIndexComplete":scan_complete,"actualDeferredOriginalConflictProofInventory":usize::from(!scan_complete),"actualNoProofAutomaticallyNeglectedOrDeclaredFalse":true}));}
 for w in proofs{
  let Some(world)=w["actualConditionalSceneInterpretationId"].as_str()else{continue;};
  if w["exactConditionalClosureComplete"]!=true{incomplete_worlds.insert(world.to_owned());}
  for p in w["actualCurrentGoalConditionedNativePremiseProofs"].as_array().into_iter().flatten().chain(w["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten()){
   stop(c)?;if !charge(work){deferred+=1;incomplete_worlds.insert(world.into());break;}
   let Ok(atom)=serde_json::from_value::<Atom>(p["actualConditionalInferredAtom"].clone())else{continue;};if atom.validate(true).is_err(){continue;}
   for m in p["actualExactOriginalGoalProofActivation"]["actualConditionalGoalArgumentMatches"].as_array().into_iter().flatten(){
    if !charge(work){deferred+=1;incomplete_worlds.insert(world.into());break;}
    let Some(key)=goal_key(world,&atom,m)else{continue;};if !signs.contains_key(&key){continue;}
    let Some((r,as_))=route(scene,p,m,work,c)?else{deferred+=1;incomplete_worlds.insert(world.into());continue;};let mut base=atom.clone();base.negative=false;
    if !seen.insert((key.clone(),r.id.clone())){continue;}
    let mut trial=resident;if !reserve(&json!(r),&mut trial,memory/2)?{deferred+=1;incomplete_worlds.insert(world.into());continue;}
    let mut ok=true;for a in &as_{if !anchors.contains_key(&a.id)&&!reserve(&json!(a),&mut trial,memory/2)?{ok=false;break;}}
    if !ok{deferred+=1;incomplete_worlds.insert(world.into());continue;}resident=trial;for a in as_{anchors.entry(a.id.clone()).or_insert(a);}
    let g=groups.entry(key).or_default();g.atom=Some(base);g.bindings=m["actualNativeGoalVariableBindings"].clone();
    if atom.negative{g.negative.push(r);}else{g.positive.push(r);}
   }
  }
 }
 let mut rows=vec![];let mut output_bytes=0u64;
 for((world,goal,_,_),g)in groups{
  stop(c)?;if !charge(work){deferred+=1;break;}if g.positive.is_empty()||g.negative.is_empty(){continue;}
  let Some(atom)=g.atom else{continue;};
  let pos=g.positive.iter().flat_map(|r|r.anchors.iter().cloned()).collect::<BTreeSet<_>>();let neg=g.negative.iter().flat_map(|r|r.anchors.iter().cloned()).collect::<BTreeSet<_>>();
  let roots_pos=g.positive.iter().flat_map(|r|r.roots.iter().cloned()).collect::<BTreeSet<_>>();let roots_neg=g.negative.iter().flat_map(|r|r.roots.iter().cloned()).collect::<BTreeSet<_>>();
  let sources=proof_refs(pos.union(&neg).filter_map(|id|anchors.get(id)).flat_map(|a|a.refs.iter().cloned()).collect());
  let exact=pos.union(&neg).filter_map(|id|anchors.get(id)).collect::<Vec<_>>();
  let roles=g.positive.iter().chain(&g.negative).flat_map(|r|r.roles.iter().cloned()).collect::<BTreeSet<_>>();
  let positive=inspect(&g.positive,&neg,&anchors,work,c)?;let negative=inspect(&g.negative,&pos,&anchors,work,c)?;
  let kind=|ids:&BTreeSet<String>|ids.iter().filter_map(|id|anchors.get(id).map(|a|a.kind.clone())).collect::<BTreeSet<_>>();
  let row=json!({"schema":VERSION,"actualConditionalSourceInterpretationId":world,"actualOriginalNativeGoalClauseAndAtomDigest":goal,"actualOriginalGroundedSignedGoalProposition":atom,"actualOriginalGoalVariableBindings":g.bindings,"actualOriginalPositiveProofRoutes":g.positive,"actualOriginalNegativeProofRoutes":g.negative,
   "actualOriginalPositiveProofEvidenceKinds":kind(&pos),"actualOriginalNegativeProofEvidenceKinds":kind(&neg),"actualOriginalSourcePositiveAndNegativeSharedProofAnchorIds":pos.intersection(&neg).collect::<Vec<_>>(),"actualOriginalSourcePositiveAndNegativeSharedProvenanceRoots":roots_pos.intersection(&roots_neg).collect::<Vec<_>>(),
   "actualOriginalIndependentOpposedProofSourceRoutes":g.positive.iter().any(|a|g.negative.iter().any(|b|a.roots.is_disjoint(&b.roots))),"actualOriginalProofAnchorInventory":exact,"actualOriginalSourceFactReferences":sources,"actualOriginalGoalConflictRoleOccurrences":regions(scene,&roles),
   "actualPositiveProofReinspectionPlan":positive,"actualNegativeProofReinspectionPlan":negative,"actualOtherSourceProofRoutesMayRemain":!scan_complete||incomplete_worlds.contains(&world)||deferred>0,"actualOpposingSupportNotAbsenceOrPhysicalTruth":true,"actualOriginalSourceConflictDoesNotAuthorizeCaptureOrExternalAction":true});
  if !reserve(&row,&mut output_bytes,memory/2)?{deferred+=1;continue;}rows.push(row);
 }
 Ok(json!({"schema":VERSION,"actualOriginalSameWorldSignedGoalProofConflicts":rows,"actualDeferredOriginalConflictProofInventory":deferred,"actualOriginalSignedGoalOppositionIndexComplete":scan_complete,"actualNoProofAutomaticallyNeglectedOrDeclaredFalse":true}))
}
