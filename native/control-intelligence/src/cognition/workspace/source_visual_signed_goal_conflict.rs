//! Reopen the common exact signed proof conflict for the original native
//! clause. This is supplementary unresolved-source discourse, not an
//! arbitrary choice between opposing propositions.
use super::*;

pub(super) fn answer(s:&Interaction,scene:&Value,cl:&Clause)->Option<(Value,String)>{
 if cl.negative||s.text.get(cl.start..cl.end)!=Some(cl.text.as_str()){return None;}
 let state=&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeGoalDiscriminatingSourceObservations"]["actualNativeSameWorldProofConflictAnalysis"];
 if state["schema"]!="asterion.control.native-original-source-proof-conflict/1"{return None;}
 let rows=state["actualOriginalSameWorldSignedGoalProofConflicts"].as_array()?;if rows.is_empty(){return None;}
 let atoms=cl.native["atoms"].as_array()?;let span=json!([cl.start,cl.end]);
 let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();
 let mut facts=BTreeMap::<(&str,&str),&crate::cognition::semantic::Fact>::new();
 for(root,rows)in s.evidence.original_perceptual_facts(){for f in rows{if f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root{facts.insert((root,f.id.as_str()),f);}}}
 let docs=s.evidence.selected_document_witnesses().ok()?;let mut checked=BTreeMap::<String,bool>::new();
 let mut valid_ref=|r:&Value|->bool{
  let key=asterion_store::persistence::hash(r.to_string().as_bytes());if let Some(v)=checked.get(&key){return *v;}
  let valid=if let Some(root)=r["sourceRoot"].as_str().filter(|v|live.contains(*v)){
    if let(Some(id),Some(d))=(r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str()){
     facts.get(&(root,id)).is_some_and(|f|asterion_store::persistence::hash(&serde_json::to_vec(f).unwrap_or_default())==d)
    }else if let(Some(pin),Some(scope),Some(a),Some(b),Some(d))=(r["sourceArtifactSha256"].as_str(),r["sourceSelectedScopeDigest"].as_str(),r["sourceByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpanDigest"].as_str()){
     a<b&&docs.iter().any(|(x,p,k,t)|*x==root&&*p==pin&&k==scope&&t.get(a..b).is_some_and(|text|asterion_store::persistence::hash(text.as_bytes())==d))
    }else{false}
  }else{false};checked.insert(key,valid);valid
 };
 let mut accepted=vec![];let mut roles=BTreeSet::<String>::new();let mut relation_ids=BTreeSet::<String>::new();let mut sentences=vec![];
 for row in rows{
  let Some(world)=row["actualConditionalSourceInterpretationId"].as_str()else{continue;};
  let Some(proofs)=scene["actualSourceConditionedHigherOrderReasoning"]["actualConditionalSourceWorldProofs"].as_array()else{continue;};
  let mut by_belief=BTreeMap::<&str,Vec<&Value>>::new();
  for w in proofs.iter().filter(|w|w["actualConditionalSceneInterpretationId"]==world){
   for p in w["actualCurrentGoalConditionedNativePremiseProofs"].as_array().into_iter().flatten().chain(w["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten()){
    if let Some(id)=p["actualConditionalNativeProofBeliefId"].as_str(){by_belief.entry(id).or_default().push(p);}
   }
  }
  let matches=|r:&Value,negative:bool|{
   let goal=&r["goal"]["actualOriginalNativeGoalClauseWitness"];
   if goal["actualOriginalNativeGoalClauseSpan"]!=span||!atoms.iter().any(|a|a==&goal["actualOriginalNativeGoalClauseAtom"]){return false;}
   let Some(id)=r["belief"].as_str()else{return false;};
   by_belief.get(id).into_iter().flatten().any(|p|{
    let a=&p["actualConditionalInferredAtom"];let base=&row["actualOriginalGroundedSignedGoalProposition"];
    a["predicate"]==base["predicate"]&&a["arguments"]==base["arguments"]&&(a["negative"]==true)==negative&&p["actualExactOriginalGoalProofActivation"]["actualConditionalGoalArgumentMatches"].as_array().into_iter().flatten().any(|m|m==&r["goal"])
   })
  };
  let positive=row["actualOriginalPositiveProofRoutes"].as_array()?;
  let negative=row["actualOriginalNegativeProofRoutes"].as_array()?;
  if positive.is_empty()||negative.is_empty()||!positive.iter().all(|r|matches(r,false))||!negative.iter().all(|r|matches(r,true)){continue;}
  let refs=row["actualOriginalSourceFactReferences"].as_array()?;if refs.is_empty()||!refs.iter().all(&mut valid_ref){continue;}
  if positive.iter().chain(negative).any(|r|!strings(&r["roots"]).is_subset(&live)){continue;}
  let ids=row["actualOriginalGoalConflictRoleOccurrences"].as_array().into_iter().flatten().filter_map(|r|r["actualOriginalSourceOccurrenceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  if ids.is_empty()||ids.iter().any(|id|!exact(&scene["occurrences"][id],&live)){continue;}
  let names=ids.iter().map(|id|source_visual_explanatory_context::name(scene,id)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ");
  let pred=row["actualOriginalGroundedSignedGoalProposition"]["predicate"].as_str()?.replace('_'," ");
  let kinds=|v:&Value|->String{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(|p|match p{"independently-revalidated-original-projected-measurement"=>"original projected measurements","original-source-attributed-semantic-claim"=>"source-reported statements","acquired-original-knowledge-rule"=>"acquired native rules","acquired-original-knowledge-fact"=>"retained source knowledge","implemented-source-structural-rule"=>"source structural reasoning",_=>"conditional source interpretations"}).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ")};
  let mut line=format!("For {names}, the same conditional source interpretation both supports and opposes ‘{pred}’. The positive proof routes use {}; the negative proof routes use {}.",kinds(&row["actualOriginalPositiveProofEvidenceKinds"]),kinds(&row["actualOriginalNegativeProofEvidenceKinds"]));
  if row["actualOriginalIndependentOpposedProofSourceRoutes"]==true{line.push_str(" At least one opposing pair comes from separate source provenance.");}else{line.push_str(" The original proof provenance is shared or not independently separated.");}
  let descriptions=[&row["actualPositiveProofReinspectionPlan"],&row["actualNegativeProofReinspectionPlan"]].into_iter().flat_map(|p|p["actualSelectedOriginalPremiseReinspectionPlan"].as_array().into_iter().flatten()).filter_map(|r|{
   let a=&r["actualExactOriginalProofInspectionAnchor"];let pred=a["witness"]["actualOriginalNativePremiseAtom"]["predicate"].as_str().or_else(||a["witness"]["actualExactNativeRule"]["conclusion"]["predicate"].as_str())?;
   Some(pred.replace('_'," "))
  }).collect::<BTreeSet<_>>();
  if !descriptions.is_empty(){line.push_str(&format!(" The identified original premises to re-examine concern {}.",descriptions.into_iter().collect::<Vec<_>>().join(", ")));}
  if row["actualOtherSourceProofRoutesMayRemain"]==true{line.push_str(" Other proof routes may remain unresolved.");}
  line.push_str(" This is contrary source evidence, not proof that either physical claim is true.");
  for a in row["actualOriginalProofAnchorInventory"].as_array().into_iter().flatten(){let mut stack=vec![&a["witness"]];while let Some(v)=stack.pop(){
   if let Value::Object(o)=v{for (key,value) in o{if key.contains("RelationId"){if let Some(id)=value.as_str().filter(|id|scene["relations"][*id].is_object()){relation_ids.insert(id.into());}}stack.push(value);}}
   else if let Value::Array(a)=v{stack.extend(a);}
  }}
  roles.extend(ids);accepted.push(row.clone());sentences.push(line);
 }
 if accepted.is_empty(){return None;}
 Some((json!({"schema":"asterion.control.native-clause-source-meaning-disambiguation/1","actualOriginalObjectiveSpan":span,"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualAcquiredObligationKind":"native-source-meaning-clarification","actualIntentAdmissionQualification":"actual-native-semantic-clause-reading","actualEvidenceQualification":"opposing-native-proof-routes-in-one-conditional-original-source-world","actualSourceObligationState":"unresolved-source-meaning-alternatives","actualSelectedSourceOccurrenceIds":roles,"actualSelectedSourceRelationIds":relation_ids,"actualOriginalSourceWitnesses":accepted,"actualOriginalSameWorldSignedGoalProofConflicts":accepted,"physicalWorldTruthEstablished":false,"newCaptureOrExecutionAuthorized":false}),sentences.join(" ")))
}
