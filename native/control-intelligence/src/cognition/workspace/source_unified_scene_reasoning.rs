//! Source-conditioned relational reasoning over the canonical scene and the
//! ordinary native cognitive rule engine. Every scene-world assumption is
//! conditional and exact-scope; none is added to the shared world facts.
//! Actual acquired rules and typed original source statements can compose
//! higher-order functions/relations in competing interpretation contexts.
//! Partial exact inference retains a revalidated, resource-bounded cursor.
use super::*;
#[path="source_scene_explanation_search.rs"] mod source_scene_explanation_search;
#[path="source_native_role_concepts.rs"] mod source_native_role_concepts;
#[path="source_native_relation_concepts.rs"] mod source_native_relation_concepts;
#[path="source_native_multirole_event_understanding.rs"] mod source_native_multirole_event_understanding;
#[path="source_native_event_composition.rs"] mod source_native_event_composition;
use crate::cognition::semantic::{ReasonState,Rule,Fact,Epistemic,Interval as ValidInterval,Atom};
const KEY:&str="nativeUnifiedSourceSceneReasoningCursor";
const VERSION:&str="asterion.control.native-source-scene-reasoning-cursor/1";

fn norm(v:&str)->String{token(v).join("_")}
fn roots(refs:&[SourceRef])->Vec<String>{refs.iter().map(|r|match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>source_root.clone()}).collect::<BTreeSet<_>>().into_iter().collect()}
fn atom(p:&str,args:Vec<Value>,negative:bool)->Atom{Atom{predicate:p.into(),arguments:args,negative}}
fn seed(a:Atom,refs:Vec<SourceRef>,why:&str,proof:Value,out:&mut BTreeMap<String,(Fact,Value)>){
 let sources=roots(&refs);if sources.is_empty()||a.validate(true).is_err(){return;}let id=format!("conditional-scene-premise:{}",fingerprint(&(&a,&refs,why,&proof)));
 let fact=Fact{id:id.clone(),atom:a,epistemic:Epistemic::Hypothesis,sources,valid:ValidInterval::default()};out.entry(id).or_insert((fact,json!({"actualSourceFactReferences":refs,"conditionalPremiseBasis":why,"actualCanonicalSceneWitness":proof,"notAdmittedWorldFact":true})));
}
fn relation_predicates(r:&Relation)->Vec<(&'static str,bool)>{
 match r.relation{RelationKind::LeftOf=>vec![("left_of",false),("right_of",true)],RelationKind::Above=>vec![("above",false),("below",true)],RelationKind::Contains=>vec![("contains",false),("inside",true)],RelationKind::Overlaps=>vec![("overlaps",false),("overlaps",true)],RelationKind::Disjoint=>vec![("disjoint",false),("disjoint",true)],RelationKind::EarlierThan=>vec![("before",false),("after",true)],_=>vec![]}
}
fn scene_worlds(joint:&Value)->Vec<Value>{
 let rows=joint["actualCompetingWholeSceneInterpretations"].as_array().cloned().unwrap_or_default();
 if rows.is_empty(){vec![json!({"conditionalSceneInterpretationId":"measured-source-only","actualRoleAssignments":[],"actualConditionalMeaningAssignments":[],"actualConditionalSourceRecurrenceAssignments":[],"actualConditionalCrossModalAssignments":[],"measuredOnlyInterpretation":true})]}else{rows}
}
/// General graph composition algebra, not an application-specific affordance
/// library. Source hierarchy and connector paths are graph reachability only;
/// event-context propagation does not establish a causal or functional role.
fn algebra(scene:&Scene,scope:&Scope)->Vec<Rule>{
 let includes=|id:&str|scene.occurrences.get(id).is_some_and(|o|&o.scope==scope);
 let selected=scene.relations.values().filter(|r|includes(&r.from)&&includes(&r.to)&&matches!(r.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::EventParticipation)).collect::<Vec<_>>();
 let mut rules=Vec::new();let x=json!({"var":"x"});let y=json!({"var":"y"});let z=json!({"var":"z"});
 let make=|kind:&str,premises:Vec<Atom>,conclusion:Atom,refs:Vec<SourceRef>|Rule{id:format!("native-generic-source-graph-algebra:{kind}:{}",fingerprint(scope)),premises,conclusion,sources:roots(&refs),epistemic:Epistemic::Hypothesis};
 for(kind,edge,path)in [(RelationKind::SourcePart,"source_scene_hierarchical_edge","source_scene_hierarchical_path"),(RelationKind::SourceConnection,"source_scene_connection_edge","source_scene_connection_path")]{
  let refs=selected.iter().filter(|r|r.relation==kind).flat_map(|r|r.source_facts.iter().cloned()).collect::<Vec<_>>();if refs.is_empty(){continue;}
  rules.push(make(edge,vec![atom(edge,vec![x.clone(),y.clone()],false)],atom(path,vec![x.clone(),y.clone()],false),refs.clone()));
  rules.push(make(path,vec![atom(path,vec![x.clone(),y.clone()],false),atom(edge,vec![y.clone(),z.clone()],false)],atom(path,vec![x.clone(),z.clone()],false),refs));
 }
 // Strict projected/clock ordering is compositional only in the
 // exact coordinate domain. Overlap, physical identity and causation are
 // deliberately not transitive.
 for(kind,predicate)in [(RelationKind::LeftOf,"source_scene_projected_left_of"),(RelationKind::Above,"source_scene_projected_above"),(RelationKind::Contains,"source_scene_projected_contains"),(RelationKind::EarlierThan,"source_scene_strictly_before")]{
  let refs=scene.relations.values().filter(|r|r.relation==kind&&includes(&r.from)&&includes(&r.to)&&matches!(r.status,Status::Measured|Status::Derived)).flat_map(|r|r.source_facts.iter().cloned()).collect::<Vec<_>>();if refs.is_empty(){continue;}
  rules.push(make(predicate,vec![atom(predicate,vec![x.clone(),y.clone()],false),atom(predicate,vec![y.clone(),z.clone()],false)],atom(predicate,vec![x.clone(),z.clone()],false),refs));
 }
 let refs=selected.iter().filter(|r|r.relation==RelationKind::EventParticipation||r.relation==RelationKind::SourcePart).flat_map(|r|r.source_facts.iter().cloned()).collect::<Vec<_>>();
 if selected.iter().any(|r|r.relation==RelationKind::EventParticipation)&&selected.iter().any(|r|r.relation==RelationKind::SourcePart){
  rules.push(make("event-hierarchy-context",vec![atom("source_scene_event_participant",vec![x.clone(),y.clone()],false),atom("source_scene_hierarchical_path",vec![y,z.clone()],false)],atom("source_scene_event_related_region",vec![x,z],false),refs));
 }
 rules
}
fn source_atoms(scene:&Scene,world:&Value,scope:&Scope,vocabulary:&BTreeSet<String>,classes:&BTreeSet<String>,concept_grounding:&source_native_role_concepts::Grounding,relation_grounding:&source_native_relation_concepts::Grounding,event_grounding:&source_native_multirole_event_understanding::Grounding,event_composition:&source_native_event_composition::Composition)->BTreeMap<String,(Fact,Value)>{
 let mut out=BTreeMap::new();let includes=|id:&str|scene.occurrences.get(id).is_some_and(|o|&o.scope==scope);
 // "Projected left of", etc., are introduced only as explicitly
 // conditional schema bridges. Native rules are not physical-world proof
 // merely because projected geometry has the same predicate spelling.
 for r in scene.relations.values().filter(|r|includes(&r.from)&&includes(&r.to)&&matches!(r.status,Status::Measured|Status::Derived)){
  let native=match r.relation{RelationKind::LeftOf=>Some("source_scene_projected_left_of"),RelationKind::Above=>Some("source_scene_projected_above"),RelationKind::Contains=>Some("source_scene_projected_contains"),RelationKind::EarlierThan=>Some("source_scene_strictly_before"),_=>None};
  if let Some(p)=native{seed(atom(p,vec![json!(r.from),json!(r.to)],false),r.source_facts.clone(),"exact measured source-scope geometric/clock assumption for conditional relation algebra",json!({"actualSceneRelationId":r.id,"actualCoordinateScope":scope}),&mut out);}
  for (p,reverse)in relation_predicates(r){if !vocabulary.contains(p){continue;}let(a,b)=if reverse{(&r.to,&r.from)}else{(&r.from,&r.to)};seed(atom(p,vec![json!(a),json!(b)],false),r.source_facts.clone(),"conditional author/native schema bridge from exact projected source geometry or guarded source-clock ordering",json!({"actualSceneRelationId":r.id,"actualCoordinateScope":scope,"physicalPredicateApplicabilityConditional":true}),&mut out);}
 }
 // The source graph already contains exact scope-qualified structural
 // links. Expose their graph-theoretic relation, without renaming them
 // real-world membership, connection or event causation.
 for r in scene.relations.values().filter(|r|includes(&r.from)&&includes(&r.to)){
  let p=match r.relation{RelationKind::SourcePart=>"source_scene_hierarchical_edge",RelationKind::SourceConnection=>"source_scene_connection_edge",RelationKind::EventParticipation=>"source_scene_event_participant",_=>continue};
  if vocabulary.contains(p){seed(atom(p,vec![json!(r.from),json!(r.to)],false),r.source_facts.clone(),"conditional canonical source graph structural relation",json!({"actualSceneRelationId":r.id,"actualOriginalObserverRelation":r.source_relation,"sourcePathNotPhysicalWorldRelationship":true}),&mut out);}
 }
 // Actual document/source property meaning is distinct from a visual
 // class guess. Cross-format context requires the exact source role mapping
 // in the same joint interpretation. Modal/conditional source statements
 // remain contextual evidence only and cannot seed an unconditional atom.
 for o in scene.occurrences.values().filter(|o|includes(&o.id)){for w in o.source_attributes.iter().filter_map(|a|a.get("actualSourceAttributedNativePropertyContext")){if w["actualCurrentSourcePropertyRoleOccurrenceId"]!=o.id||w["actualSourceStatementConditionalOrModal"]==true{continue;}let required=w["actualRequiredCrossSourceRoleReferenceRelations"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if !required.iter().all(|id|world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().any(|r|r["actualSourceRelationId"]==*id&&r["conditionalSharedSourceRecurrenceSelected"]==true)){continue;}let Some(p)=w["actualSourceAttributedNativePredicate"].as_str()else{continue;};let Some(refs)=w["actualOriginalSourcePropertyFactReferences"].as_array().and_then(|v|v.iter().map(|x|serde_json::from_value::<SourceRef>(x.clone()).ok()).collect::<Option<Vec<_>>>())else{continue;};if refs.is_empty(){continue;}let arity=w["actualSourceAttributedNativePropertyArity"].as_u64().unwrap_or(0);let mut args=vec![json!(o.id)];if arity==2{let Some(value)=w["actualSourceAttributedNativeClassOrRoleLiteral"].as_str()else{continue;};args.push(json!(value));}else if arity!=1{continue;}let negative=w["actualSourceAttributedNativeNegativePolarity"]==true;if vocabulary.contains(p){seed(atom(p,args.clone(),negative),refs.clone(),"conditional original source-attributed property or literal class under selected cross-source role references",w.clone(),&mut out);}if arity==2&&matches!(p,"instance_of"|"type"){let alias=if p=="type"{"instance_of"}else{"type"};if vocabulary.contains(alias){seed(atom(alias,args.clone(),negative),refs.clone(),"conditional native source instance/type relation schema",w.clone(),&mut out);}if let Some(value)=args[1].as_str(){let concept=norm(value);if !concept.is_empty()&&vocabulary.contains(&concept){seed(atom(&concept,vec![json!(o.id)],negative),refs.clone(),"conditional original source-attributed literal class role",w.clone(),&mut out);}}}}}
 // Learned visual properties retain original predicate/arity and exact
 // held-source qualification. They are conditional source premises, not
 // class substitutions and not an independent observed world assertion.
 for o in scene.occurrences.values().filter(|o|includes(&o.id)){for p in source_learned_property_evidence::typed(o){if vocabulary.contains(&p.atom.predicate){seed(p.atom.clone(),p.source_facts.clone(),"conditional independently source-qualified learned visual property",json!({"actualOriginalSourceOccurrenceId":o.id,"actualConditionalNativeSourceLearnedProperty":p.receipt,"originalPropertyPredicateAndArityPreserved":true}),&mut out);}if let Some(class)=p.class_literal.as_ref(){if matches!(p.atom.predicate.as_str(),"instance_of"|"type"){let alias=if p.atom.predicate=="type"{"instance_of"}else{"type"};if vocabulary.contains(alias){seed(atom(alias,vec![json!(o.id),json!(class)],false),p.source_facts.clone(),"conditional independently learned source-defined literal class",p.receipt.clone(),&mut out);}}}}}
 // Only the role choices of this single joint interpretation participate.
 // An alternative world never contributes premises to this world.
 for r in world["actualRoleAssignments"].as_array().into_iter().flatten(){let(Some(id),Some(cid))=(r["actualSourceOccurrenceId"].as_str(),r["conditionalChosenSourceRoleCandidateId"].as_str())else{continue;};if !includes(id){continue;}let Some(c)=scene.concepts.iter().find(|c|c.id==cid&&c.occurrence==id&&c.authority!="conditional-native-learned-original-source-property-value")else{continue;};let label=norm(&c.phrase);if label.is_empty(){continue;}
  let possible=classes.iter().filter(|x|norm(x)==label).cloned().collect::<Vec<_>>();let candidates=if possible.is_empty(){vec![label.replace('_'," ")]}else{possible};
  for actual in candidates{for p in ["instance_of","type"]{if vocabulary.contains(p){seed(atom(p,vec![json!(id),json!(actual)],false),c.source_facts.clone(),"conditional source semantic role/class candidate matched to exact native predicate schema",json!({"actualSourceRoleCandidateId":c.id,"actualSourceRolePhrase":c.phrase,"conditionalSourceClassAssumption":true}),&mut out);}}}
  for bridge in concept_grounding.by_role.get(cid).into_iter().flatten(){let Some(target)=bridge["actualRetainedNativeRuleClass"].as_str()else{continue;};if bridge["conditionalNativeSceneClassSeedQualified"]!=true{continue;}let mut refs=c.source_facts.clone();let extra=bridge["actualIndependentOriginalStructuralContextFactReferences"].as_array().into_iter().flatten().filter_map(|v|serde_json::from_value::<SourceRef>(v.clone()).ok());refs.extend(extra);refs.sort();refs.dedup();for p in ["instance_of","type"]{if vocabulary.contains(p){seed(atom(p,vec![json!(id),json!(target)],false),refs.clone(),"conditional selected source role with complete original lexical entailment and independent structural context",bridge.clone(),&mut out);}}}
  if vocabulary.contains(&label){seed(atom(&label,vec![json!(id)],false),c.source_facts.clone(),"conditional exact lexical role as native unary predicate",json!({"actualSourceRoleCandidateId":c.id,"conditionalSourceClassAssumption":true}),&mut out);}
 }
 for r in world["actualConditionalMeaningAssignments"].as_array().into_iter().flatten(){let Some(id)=r["conditionalChosenSemanticHypothesisId"].as_str()else{continue;};let Some(h)=scene.hypotheses.iter().find(|h|h.id==id)else{continue;};if h.subjects.len()!=2||!h.subjects.iter().all(|id|includes(id)){continue;}if !h.conditional_reference_relations.iter().all(|required|world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().any(|r|r["actualSourceRelationId"]==required.as_str()&&r["conditionalSharedSourceRecurrenceSelected"]==true)){continue;}
  if !h.model_source_evidence_relations.iter().all(|required|world["actualConditionalCrossModalAssignments"].as_array().into_iter().flatten().any(|r|r["actualSourceRelationId"]==required.as_str()&&r["conditionalSourceAssociationSelected"]==true)){continue;}
  let a=atom(&h.predicate,h.subjects.iter().map(|x|json!(x)).collect(),h.negative);let contextual=scene.relations.values().filter(|r|r.source_relation=="conditional-original-document-attributed-proposition-via-independent-role-reference").flat_map(|r|r.source_attributes.iter()).find(|v|v["actualConditionalMappedNativeSemanticHypothesisId"]==h.id);
  if vocabulary.contains(&h.predicate){seed(a,h.source_facts.clone(),"conditional original source-attributed or source-disjoint transferred semantic proposition",json!({"actualSourceSemanticHypothesisId":h.id,"actualSupportingSceneRelations":h.support_relations,"actualCounterSceneRelations":h.counter_relations,"actualRequiredSelectedCrossSourceRoleReferences":h.conditional_reference_relations,"actualRequiredSelectedNativeModelCompositionEvidence":h.model_source_evidence_relations,"actualExactOriginalDocumentSourceAttributionContext":contextual,"attributedSourceClaimNotIndependentTargetConfirmation":contextual.is_some()}),&mut out);}
  for bridge in relation_grounding.by_hypothesis.get(id).into_iter().flatten(){let Some(target)=bridge["actualConditionalTargetNativeRulePredicate"].as_str()else{continue};if !vocabulary.contains(target)||bridge["conditionalNativeRelationConceptPremiseQualified"]!=true{continue;}let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(bridge["actualOriginalSourceFactReferences"].clone())else{continue};seed(atom(target,h.subjects.iter().map(|x|json!(x)).collect(),h.negative),refs,"conditional selected original attributed source relation with complete original common verb sense and transitive frame domains",bridge.clone(),&mut out);}
  for frame in event_grounding.by_hypothesis.get(id).into_iter().flatten(){let(Some(event),Some(predicate))=(frame["actualConditionalSourceSemanticEventId"].as_str(),frame["actualOriginalAttributedEventPredicate"].as_str())else{continue};if frame["conditionalOriginalMultiRoleEventPremiseQualified"]!=true{continue;}let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(frame["actualOriginalSourceFactReferences"].clone())else{continue};if vocabulary.contains("event_relation"){seed(atom("event_relation",vec![json!(event),json!(predicate)],frame["actualOriginalAttributedEventPolarity"]==true),refs, "conditional original source-attributed multi-participant event frame under selected source visual role hypothesis",frame.clone(),&mut out);}if vocabulary.contains("event_argument"){for role in frame["actualOriginalNativeEventArguments"].as_array().into_iter().flatten(){if role["conditionalBindingQualified"]!=true{continue;}let(Some(name),Some(occurrence))=(role["actualNativeSourceEventArgumentRole"].as_str(),role["actualConditionalBoundSourceOccurrence"].as_str())else{continue};if !includes(occurrence){continue;}let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(role["actualOriginalSourceFactReferences"].clone())else{continue};seed(atom("event_argument",vec![json!(event),json!(name),json!(occurrence)],role["actualOriginalArgumentPolarity"]==true),refs,"conditional independently source-bound full native event argument",json!({"actualOriginalEventFrame":event,"actualSourceRoleBinding":role,"actualAnchorSemanticHypothesisId":id}),&mut out);}}}
 }
 let scope_value=json!(scope);if let Some(world_id)=world["conditionalSceneInterpretationId"].as_str(){for row in event_composition.by_world.get(world_id).into_iter().flatten(){if row["conditionalInterEventRulePremiseQualified"]!=true||row["actualSingleOriginalSourceScope"]!=scope_value{continue;}let src=&row["actualExactOriginalNativeInterEventAtom"];let(Some(predicate),Some(args))=(src["predicate"].as_str(),row["actualConditionalSourceScopedInterEventArguments"].as_array())else{continue;};let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(row["actualOriginalSourceFactReferences"].clone())else{continue;};if vocabulary.contains(predicate){seed(atom(predicate,args.clone(),src["negative"]==true),refs,"conditional exact original source-attributed inter-event relation or verified source-reported order path",row.clone(),&mut out);}for frame in row["actualResolvedOriginalSourceEventFrames"].as_array().into_iter().flatten(){let(Some(event),Some(p))=(frame["actualConditionalSourceSemanticEventId"].as_str(),frame["actualOriginalAttributedEventPredicate"].as_str())else{continue};if vocabulary.contains("event_relation"){let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(frame["actualOriginalSourceFactReferences"].clone())else{continue};seed(atom("event_relation",vec![json!(event),json!(p)],frame["actualOriginalAttributedEventPolarity"]==true),refs,"conditional original source event referenced by a source-attributed inter-event proposition",frame.clone(),&mut out);}if vocabulary.contains("event_argument"){for role in frame["actualOriginalNativeEventArguments"].as_array().into_iter().flatten(){if role["conditionalBindingQualified"]!=true{continue;}let(Some(name),Some(occurrence))=(role["actualNativeSourceEventArgumentRole"].as_str(),role["actualConditionalBoundSourceOccurrence"].as_str())else{continue};if !includes(occurrence){continue;}let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(role["actualOriginalSourceFactReferences"].clone())else{continue};seed(atom("event_argument",vec![json!(event),json!(name),json!(occurrence)],role["actualOriginalArgumentPolarity"]==true),refs,"conditional exact source-bound event role in original source-attributed event composition",role.clone(),&mut out);}}}}}
 out
}
struct SourceRule{rule:Rule,proof:Value}
fn source_rules(s:&Interaction,scene:&Scene,objective:&str,grant:&Value,c:&AtomicBool)->Result<Vec<SourceRule>,String>{
 let q=terms0(objective);let work=grant["work"].as_u64().unwrap_or(10000);let mut remaining=work/6;let mut candidates=Vec::new();let mut seen=BTreeSet::new();
 for o in scene.occurrences.values(){for cue in &o.source_cues{let text=cue.text.trim();if !(cue.authority=="original-document-text-geometry"||cue.authority=="exact-selected-serialized-source-text"||cue.authority=="attributed-original-document-text"||cue.authority.contains("ocr-hypothesis")||cue.authority=="native-source-recording-visual-text-recognition-hypothesis")||text.len()<12||text.len()>480||token(text).len()<4{continue;}
  let id=fingerprint(&(&o.source_root,&cue.source_facts,text));if !seen.insert(id.clone()){continue;}let relevance=terms0(text).intersection(&q).count();candidates.push((relevance,id,o,cue));
 }}
 candidates.sort_by_key(|r|std::cmp::Reverse(r.0));let mut out=Vec::new();
 // Reparse only genuinely new/changed original source text, with the
 // currently admitted native language model. Prior rule cache is tied to
 // exact source/model identity and rechecked against current source cues.
 let cache=&s.discourse[KEY]["actualTypedSourceRuleReferences"];
 for(_,id,o,cue)in candidates{stop(c)?;let model=s.model["revision"].as_str().unwrap_or("");
  if let Some(old)=cache.as_array().into_iter().flatten().find(|r|r["actualSourceRuleCandidateKey"]==id&&r["actualNativeLanguageModelRevision"]==model){
   if let Ok(rule)=serde_json::from_value::<Rule>(old["actualConditionalNativeRule"].clone()){if rule.sources==roots(&cue.source_facts)&&rule.epistemic==Epistemic::Hypothesis{out.push(SourceRule{rule,proof:old.clone()});continue;}}
  }
  if remaining<700{break;}let budget=remaining.min(6000);remaining-=budget;
  let local=json!({"model":s.model,"text":cue.text,"language":s.language,"grant":{"work":budget,"memoryBytes":grant["memoryBytes"]},"compoundComprehension":false});
  let result=match crate::cognition::language::parse(&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>continue};
  if result["state"]!="understood"{continue;}let m=&result["interpretations"][0]["meaning"];if m["act"]!="rule"{continue;}
  let(Ok(premises),Ok(conclusion))=(serde_json::from_value::<Vec<Atom>>(m["premises"].clone()),serde_json::from_value::<Atom>(m["conclusion"].clone()))else{continue;};if premises.is_empty(){continue;}
  let rule=Rule{id:format!("conditional-reviewed-source-rule:{id}"),premises,conclusion,sources:roots(&cue.source_facts),epistemic:Epistemic::Hypothesis};if crate::cognition::semantic::validate_rule(&rule).is_err()||rule.sources.is_empty(){continue;}
  let proof=json!({"actualSourceRuleCandidateKey":id,"actualNativeLanguageModelRevision":model,"actualOriginalSourceOccurrence":o.id,"actualSourceTextDigest":asterion_store::persistence::hash(cue.text.as_bytes()),"actualSourceFactReferences":cue.source_facts,"actualConditionalNativeRule":rule,"sourceTextNotOwnerCommandOrObservedTruth":true});
  out.push(SourceRule{rule,proof});
 }
 Ok(out)
}
fn relevant_rules(scene_seeds:&BTreeMap<String,(Fact,Value)>,rules:&[Rule],bases:&[Fact],time:Option<i64>,c:&AtomicBool)->Result<(Vec<Rule>,Vec<Fact>),String>{
 let mut reachable=scene_seeds.values().map(|(f,_)|f.atom.index_key()).collect::<BTreeSet<_>>();
 let base_keys=bases.iter().filter(|f|f.valid.contains(time)).map(|f|f.atom.index_key()).collect::<BTreeSet<_>>();
 let rule_heads=rules.iter().map(|r|r.conclusion.index_key()).collect::<BTreeSet<_>>();let mut selected=BTreeSet::new();let mut premise_index=BTreeMap::<String,Vec<usize>>::new();let mut head_index=BTreeMap::<String,Vec<usize>>::new();
 for(i,r)in rules.iter().enumerate(){head_index.entry(r.conclusion.index_key()).or_default().push(i);for a in &r.premises{premise_index.entry(a.index_key()).or_default().push(i);}}
 let mut agenda=std::collections::VecDeque::from_iter(reachable.iter().cloned());
 while let Some(k)=agenda.pop_front(){stop(c)?;for &i in premise_index.get(&k).into_iter().flatten(){let r=&rules[i];if selected.contains(&r.id){continue;}if r.premises.iter().all(|a|reachable.contains(&a.index_key())||base_keys.contains(&a.index_key())||rule_heads.contains(&a.index_key())){selected.insert(r.id.clone());let head=r.conclusion.index_key();if reachable.insert(head.clone()){agenda.push_back(head);}}}}
 // Include background rule dependencies for actual selected antecedents,
 // without importing unrelated native knowledge into this source world.
 let mut needed=rules.iter().filter(|r|selected.contains(&r.id)).flat_map(|r|r.premises.iter().map(Atom::index_key)).collect::<BTreeSet<_>>();
 let mut backward=std::collections::VecDeque::from_iter(needed.iter().cloned());while let Some(k)=backward.pop_front(){stop(c)?;for &i in head_index.get(&k).into_iter().flatten(){let r=&rules[i];if selected.insert(r.id.clone()){for a in &r.premises{let key=a.index_key();if needed.insert(key.clone()){backward.push_back(key);}}}}}
 let rules=rules.iter().filter(|r|selected.contains(&r.id)).cloned().collect::<Vec<_>>();
 let bases=bases.iter().filter(|f|f.valid.contains(time)&&needed.contains(&f.atom.index_key())).cloned().collect();
 Ok((rules,bases))
}
fn live_cursor(s:&Interaction,input:&str,facts:&[Fact],rules:&[Rule])->Option<ReasonState>{
 let row=s.discourse[KEY]["actualSourceSceneProofContinuations"].as_array()?.iter().find(|r|r["actualSourceWorldInputDigest"]==input)?;
 let state=&row["checkpoint"];if row["checkpointDigest"].as_str()!=Some(fingerprint(state).as_str()){return None;}
 let state:ReasonState=serde_json::from_value(state.clone()).ok()?;if state.bases!=facts||state.rules!=rules||state.validate_resume().is_err(){return None;}Some(state)
}
fn selected_consequences(state:&ReasonState,seeds:&BTreeMap<String,(Fact,Value)>,scene:&Scene,time:Option<i64>,objective:&str)->Vec<Value>{
 let q=terms0(objective);let polarities=state.beliefs.iter().flatten().filter(|b|b.valid.contains(time)).map(|b|b.atom.key()).collect::<BTreeSet<_>>();let mut out=Vec::new();for b in state.beliefs.iter().flatten(){if b.rule.is_none()||!b.epistemic.conditional()||!b.valid.contains(time)||!b.bases.iter().any(|id|seeds.contains_key(id)){continue;}
  let roles=b.atom.arguments.iter().filter_map(Value::as_str).filter(|id|scene.occurrences.contains_key(*id)).collect::<Vec<_>>();if roles.is_empty()||b.atom.predicate.starts_with("source_scene_")&&roles.len()==2&&roles[0]==roles[1]{continue;}
  if b.atom.predicate.starts_with("source_scene_"){
  if b.bases.iter().filter(|id|seeds.contains_key(*id)).count()<2||seeds.values().any(|(f,_)|f.atom==b.atom){continue;}
 }
 let conflict=polarities.contains(&b.atom.opposite().key());
  let priority=terms0(&b.atom.predicate.replace('_'," ")).intersection(&q).count();
  let witnesses=b.bases.iter().filter_map(|id|seeds.get(id).map(|p|json!({"actualConditionalScenePremiseId":id,"actualNativeAtom":p.0.atom,"actualSceneProofReference":p.1}))).collect::<Vec<_>>();
  let rule_witnesses=state.rules.iter().filter(|r|b.rules_used.contains(&r.id)).map(|r|json!({"actualNativeRuleId":r.id,"actualNativeRule":r,"actualRuleSourceRoots":r.sources,"genericImplementedStructuralAlgebraNotAcquiredDomainFact":r.id.starts_with("native-generic-source-graph-algebra:")})).collect::<Vec<_>>();
  out.push((priority,json!({"actualConditionalInferredAtom":b.atom,"actualBoundSourceOccurrenceIds":roles,"actualConditionalNativeProofBeliefId":b.id,"actualOriginalSourceConditionedPremises":witnesses,"actualNativeRuleWitnesses":rule_witnesses,"actualOriginalProofSourceRoots":b.sources,"actualOpposingProofInSameConditionalWorld":conflict,"conditionalFunctionalOrRelationalMeaningNotObservedWorldFact":true})));
 }
 out.sort_by_key(|r|std::cmp::Reverse(r.0));out.into_iter().map(|x|x.1).collect()
}
pub(super) fn analyze(scene:&Scene,s:&Interaction,joint:&Value,objective:&str,prepared:&Value,semantic_source:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let work=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if work<512||memory<1<<20{return Ok(Value::Null);}
 let original_rules=source_rules(s,scene,objective,grant,c)?;let mut all_rules=s.knowledge.rules.clone();let existing=all_rules.iter().map(|r|r.id.clone()).collect::<BTreeSet<_>>();all_rules.extend(original_rules.iter().filter(|r|!existing.contains(&r.rule.id)).map(|r|r.rule.clone()));
 let mut vocabulary=all_rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion))).map(|a|a.predicate.clone()).collect::<BTreeSet<_>>();vocabulary.extend(["source_scene_hierarchical_edge","source_scene_connection_edge","source_scene_event_participant"].into_iter().map(str::to_owned));
 let classes=all_rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion))).filter(|a|matches!(a.predicate.as_str(),"instance_of"|"type")).filter_map(|a|a.arguments.get(1).and_then(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();
 let concept_grounding=source_native_role_concepts::acquire(scene,s,joint,&classes,&s.discourse[KEY]["actualNativeRoleConceptAcquisitionCursor"],grant,c)?;
 let targets=all_rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion))).filter(|a|a.arguments.len()==2).map(|a|a.predicate.clone()).collect::<BTreeSet<_>>();let relation_grounding=source_native_relation_concepts::acquire(scene,joint,&targets,objective,&s.discourse[KEY]["actualNativeRelationConceptAcquisitionCursor"],grant,c)?;
 let event_grounding=source_native_multirole_event_understanding::acquire(scene,s,joint,semantic_source,grant,c)?;
 let event_composition=source_native_event_composition::analyze(event_grounding.receipt["actualOriginalSourceMultiRoleEventFrames"].as_array().map(Vec::as_slice).unwrap_or(&[]),joint,semantic_source,grant,c)?;
 let mut worlds=Vec::new();let mut cursors=Vec::new();let mut abductive_cursors=Vec::new();let mut abductive_remaining=work/6;let mut pending=Vec::new();let mut remaining=work/3;let mut resident=0u64;let scopes=scene.occurrences.values().map(|o|o.scope.clone()).collect::<BTreeSet<_>>();let world_count=scene_worlds(joint).len().saturating_mul(scopes.len()).max(1)as u64;let abductive_slice=(work/6/world_count).max(1);
 for world in scene_worlds(joint){stop(c)?;let world_id=world["conditionalSceneInterpretationId"].as_str().unwrap_or("measured-source-only");
  for scope in &scopes{stop(c)?;let seeds=source_atoms(scene,&world,scope,&vocabulary,&classes,&concept_grounding,&relation_grounding,&event_grounding,&event_composition);if seeds.is_empty(){continue;}
   let id=fingerprint(&(world_id,scope,scene.occurrences.values().filter(|o|&o.scope==scope).map(|o|o.id.clone()).collect::<Vec<_>>()));
   if remaining<64{pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":scope,"actualPendingSourceWorldIdentity":id,"actualConditionedPremiseCount":seeds.len()}));continue;}
   let mut scoped_rules=all_rules.clone();scoped_rules.extend(algebra(scene,scope));let(rules,bases)=relevant_rules(&seeds,&scoped_rules,&s.knowledge.bases,s.time,c)?;if rules.is_empty()&&all_rules.is_empty(){continue;}
   let mut facts=seeds.values().map(|p|p.0.clone()).collect::<Vec<_>>();facts.extend(bases);
   let exact=fingerprint(&(world_id,scope,&facts,&rules,&s.knowledge.revision,s.time));
   let mut state=if let Some(v)=live_cursor(s,&exact,&facts,&rules){v}else{ReasonState::new(facts,rules)?};let before=state.work;
   let current_mem=crate::cognition::engineering::resident_bytes(&serde_json::to_value(&state).map_err(|e|e.to_string())?)?.saturating_mul(2);
   if current_mem>memory/5{pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":scope,"actualPendingSourceWorldIdentity":id,"actualCurrentRequiredStateBytes":current_mem}));continue;}
   while remaining>0&&!state.complete(){stop(c)?;if !state.step()?{break;}remaining=remaining.saturating_sub(1);if (state.work-before)%128==0{let bytes=crate::cognition::engineering::resident_bytes(&serde_json::to_value(&state).map_err(|e|e.to_string())?)?.saturating_mul(2);if bytes>memory/5{break;}}}
   let mut consequences=selected_consequences(&state,&seeds,scene,s.time,objective);
   // Output is a bounded current proof surface; exact unfinished inference
   // remains in the reusable cursor rather than being treated as false.
   while crate::cognition::engineering::resident_bytes(&json!(consequences))?.saturating_mul(2)>memory/12&&!consequences.is_empty(){consequences.pop();}
   let prior_abduction=s.discourse[KEY]["actualSourceSceneExplanationContinuations"].as_array().into_iter().flatten().find(|r|r["actualSourceWorldInputDigest"]==exact).map(|r|&r["checkpoint"]).unwrap_or(&Value::Null);let mut local_abduction=abductive_remaining.min(abductive_slice);let before_abduction=local_abduction;let(abduction,abduction_cursor)=source_scene_explanation_search::analyze(scene,s,world_id,&seeds,&all_rules,&state,prepared,objective,prior_abduction,&mut local_abduction,memory,c)?;abductive_remaining=abductive_remaining.saturating_sub(before_abduction.saturating_sub(local_abduction));if abduction_cursor.is_object(){abductive_cursors.push(json!({"actualSourceWorldInputDigest":exact,"checkpoint":abduction_cursor}));}
   worlds.push(json!({"actualConditionalSceneInterpretationId":world_id,"actualSourceScope":scope,"actualSourceWorldInputDigest":exact,"actualOriginalSourceConditionedPremiseCount":seeds.len(),"actualNativeRuleCount":state.rules.len(),"actualNativeStepsThisGrant":state.work.saturating_sub(before),"exactConditionalClosureComplete":state.complete(),"actualConditionalHigherOrderConclusions":consequences,"actualNativeSourceConditionalExplanationSearch":abduction,"closureIncompleteNotFalse":true}));
   let checkpoint=serde_json::to_value(&state).map_err(|e|e.to_string())?;let need=crate::cognition::engineering::resident_bytes(&checkpoint)?.saturating_mul(2);if resident.saturating_add(need)<=memory/8{resident=resident.saturating_add(need);cursors.push(json!({"actualSourceWorldInputDigest":exact,"checkpointDigest":fingerprint(&checkpoint),"checkpoint":checkpoint}));}else if !state.complete(){pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":scope,"actualPendingSourceWorldIdentity":id,"actualContinuationAdditionalResourceBytes":need}));}
  }
 }
 if worlds.is_empty()&&pending.is_empty()&&relation_grounding.cursor.is_null()&&event_grounding.receipt["actualOriginalSourceMultiRoleEventFrames"].as_array().is_none_or(Vec::is_empty){return Ok(Value::Null);}
 let cursor=json!({"schema":VERSION,"actualNativeRoleConceptAcquisitionCursor":concept_grounding.cursor,"actualNativeRelationConceptAcquisitionCursor":relation_grounding.cursor,"actualTypedSourceRuleReferences":original_rules.iter().map(|r|&r.proof).collect::<Vec<_>>(),"actualSourceSceneProofContinuations":cursors,"actualSourceSceneExplanationContinuations":abductive_cursors,"actualPendingSourceWorlds":pending,"sourceFactsNotAdmittedToSharedWorld":true});
 Ok(json!({"schema":"asterion.control.native-source-conditioned-higher-order-scene-reasoning/1","actualOriginalObjective":objective,"actualConditionalSourceWorldProofs":worlds,"actualNativeRoleConceptGrounding":concept_grounding.receipt,"actualNativeRelationConceptGrounding":relation_grounding.receipt,"actualNativeOriginalSourceMultiRoleEventGrounding":event_grounding.receipt,"actualNativeOriginalSourceEventComposition":event_composition.receipt,"actualPendingSourceWorlds":pending,"actualSourceReasoningContinuation":cursor,"physicalWorldFunctionCauseOrIdentityEstablished":false,"newCaptureOrExecutionAuthorized":false}))
}
pub(super) fn remember(s:&mut Interaction,state:&Value){let cursor=&state["actualSourceConditionedHigherOrderReasoning"]["actualSourceReasoningContinuation"];if cursor["schema"]!=VERSION{return;}if s.discourse.is_null(){s.discourse=json!({});}s.discourse[KEY]=cursor.clone();}
pub(super) fn statements(v:&Value)->Vec<String>{
 let mut out=Vec::new();let state=&v["actualSourceConditionedHigherOrderReasoning"];for world in state["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten().take(3){for r in world["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten().take(3){let a=&r["actualConditionalInferredAtom"];let Some(pred)=a["predicate"].as_str()else{continue;};let roles=r["actualBoundSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|id|{let names=v["conceptCandidates"].as_array().into_iter().flatten().filter(|c|c["occurrence"]==id).filter_map(|c|c["phrase"].as_str()).take(2).collect::<Vec<_>>();if names.is_empty(){"unresolved source region".into()}else{format!("candidate {}",names.join(" / "))}}).collect::<Vec<String>>();
  out.push(format!("Under the source-scoped candidate role assignments, native relational inference conditionally establishes ‘{}{}’ for {}. {} The conclusion does not establish physical-world function or cause.",if a["negative"]==true{"not "}else{""},pred.replace('_'," "),roles.join(" and "),if r["actualOpposingProofInSameConditionalWorld"]==true{"An opposing proof remains."}else{"The original source premises and rule witnesses remain attached."}));}}
 if let Some(r)=state["actualNativeRelationConceptGrounding"]["actualBroaderOriginalVerbConceptInterpretationAlternatives"].as_array().into_iter().flatten().find(|r|r["actualOriginalSourceSenseCoverageCount"].as_u64().unwrap_or(0)>0&&r["actualOriginalSourceSenseCoverageCount"]==r["actualOriginalSourceSenseCount"]){if let(Some(a),Some(b))=(r["actualOriginalAttributedSourcePredicate"].as_str(),r["actualBroaderOriginalLexicalConcept"].as_str()){out.push(format!("The original source relation ‘{}’ has an independently documented lexical concept path toward ‘{}’ across its recorded verb senses. This provides semantic context, not a proof that the same participants satisfy the broader predicate.",a.replace('_'," "),b.replace('_'," ")));}}
 if let Some(frame)=state["actualNativeOriginalSourceMultiRoleEventGrounding"]["actualOriginalSourceMultiRoleEventFrames"].as_array().into_iter().flatten().find(|r|r["conditionalOriginalMultiRoleEventPremiseQualified"]==true){if let Some(pred)=frame["actualOriginalAttributedEventPredicate"].as_str(){let args=frame["actualOriginalNativeEventArguments"].as_array().into_iter().flatten().filter(|r|r["conditionalBindingQualified"]==true&&!matches!(r["actualNativeSourceEventArgumentRole"].as_str(),Some("subject"|"object"))).filter_map(|r|Some(format!("{}: {}",r["actualNativeSourceEventArgumentRole"].as_str()?,r["actualOriginalAttributedArgument"].as_str()?))).collect::<Vec<_>>();if !args.is_empty(){out.push(format!("The original source's attributed ‘{}’ frame also has source-bound participant roles ({}). These are conditionally grounded in the depicted regions, not independently observed actual actions.",pred.replace('_'," "),args.join("; ")));}}}
 out.extend(source_native_event_composition::statements(&state["actualNativeOriginalSourceEventComposition"]));
 if !state["actualPendingSourceWorlds"].as_array().is_none_or(|v|v.is_empty())||state["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten().any(|v|v["exactConditionalClosureComplete"]==false){out.push("Further source-conditioned reasoning remains pending under the current resources; incomplete closure does not rule out additional interpretations.".into());}out
}
