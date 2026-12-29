//! Typed projection of independently source-qualified learned visual properties.
//! A learned property is not a class-role candidate merely because its source
//! literal is a word. The original property predicate and arity, current crop
//! identity, held source qualification and independent original fact pins
//! remain part of every conditional query or reasoning premise.
use super::*;
use crate::cognition::semantic::Atom;
#[derive(Clone,Serialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Property{
 pub(super) atom:Atom,
 pub(super) class_literal:Option<String>,
 pub(super) nominal_property_literal:Option<String>,
 pub(super) source_facts:Vec<SourceRef>,
 pub(super) owner_sources:BTreeSet<String>,
 pub(super) receipt:Value,
}
fn valid_source_ref(r:&SourceRef)->bool{match r{SourceRef::OriginalFact{source_root,source_fact_id,source_fact_digest}=>!source_root.is_empty()&&!source_fact_id.is_empty()&&valid_pin(source_fact_digest),SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span,source_selected_scope_digest}=>!source_root.is_empty()&&valid_pin(source_artifact_sha256)&&valid_pin(source_byte_span_digest)&&valid_pin(source_selected_scope_digest)&&source_byte_span[0]<source_byte_span[1]}}
fn ref_root(r:&SourceRef)->&str{match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>source_root}}
fn pins(v:&Value)->Option<BTreeSet<String>>{let rows=v.as_array()?;let mut out=BTreeSet::new();for r in rows{let id=r.as_str()?;if !valid_pin(id){return None;}out.insert(id.into());}(!out.is_empty()).then_some(out)}
fn current_crop(attrs:&[Value],bounds:Option<[f64;4]>,crop:&str)->bool{attrs.iter().any(|a|{let v=&a["actualNativeOriginalCropLearnedRepresentation"];v["schema"]=="asterion.control.native-original-crop-learned-representation/1"&&v["actualRepresentationReusesOriginalConvolution"]==true&&v["actualCurrentOriginalCropSha256"]==crop&&box4(&v["actualNormalizedSourceCropBox"])==bounds&&(a["actualOriginalSourceViewReceipt"]["actualCropRasterSha256"]==crop||a["actualOriginalPanelCropSha256"]==crop)})}
fn acquire(id:&str,root:&str,scope:&Value,attrs:&[Value],bounds:Option<[f64;4]>,original_refs:&[SourceRef])->Vec<Property>{
 if original_refs.is_empty()||bounds.is_none(){return vec![];}let mut out=Vec::new();let mut seen=BTreeSet::new();for r in attrs.iter().filter_map(|a|a.get("actualConditionalNativeSourceLearnedProperty")){if r["actualCurrentSourceOccurrence"]!=id||r["actualSourcePropertyAttributionNotObservedPhysicalClass"]!=true{continue;}let(Some(predicate),Some(literal),Some(crop),Some(model),Some(arity))=(r["actualLearnedOriginalPropertyPredicate"].as_str(),r["conditionalSourceLearnedPropertyLiteral"].as_str(),r["actualCurrentDerivedNativeSourceCropSha256"].as_str(),r["actualSourceQualifiedPropertyModelId"].as_str(),r["actualLearnedOriginalPropertyArity"].as_u64())else{continue;};if !matches!(arity,1|2)||predicate.is_empty()||literal.is_empty()||!valid_pin(crop)||!valid_pin(model)||!current_crop(attrs,bounds,crop){continue;}let(Some(score),Some(threshold))=(r["actualNativePropertyDirectionScore"].as_f64(),r["actualFitOnlyPropertyAcceptanceThreshold"].as_f64())else{continue;};if !score.is_finite()||!threshold.is_finite()||score<threshold{continue;}
 let(Some(fit),Some(selection),Some(union))=(pins(&r["actualOriginalPropertyFitClaimProofDigests"]),pins(&r["actualOriginalPropertySelectionClaimProofDigests"]),pins(&r["actualFitAndSelectionOriginalPropertyClaimProofDigests"]))else{continue;};let q=&r["actualSourceQualifiedPropertySelectionQuality"];if !fit.is_disjoint(&selection)||fit.union(&selection).cloned().collect::<BTreeSet<_>>()!=union||q["positives"].as_u64().unwrap_or(0)==0||q["controls"].as_u64().unwrap_or(0)==0||q["acceptedPositive"].as_u64().unwrap_or(0)==0||q["acceptedControl"].as_u64()!=Some(0)||q["acceptedExplicitNegative"].as_u64()!=Some(0){continue;}
 let Some(mut refs)=r["actualOriginalSourceFactReferences"].as_array().and_then(|a|a.iter().map(|x|serde_json::from_value::<SourceRef>(x.clone()).ok()).collect::<Option<Vec<_>>>())else{continue;};if refs.is_empty()||!refs.iter().all(valid_source_ref)||!original_refs.iter().all(|x|refs.contains(x))||!refs.iter().any(|x|ref_root(x)!=root){continue;}refs.sort();refs.dedup();let mut args=vec![json!(id)];if arity==2{args.push(json!(literal));}let atom=Atom{predicate:predicate.into(),arguments:args,negative:false};if atom.validate(true).is_err(){continue;}let key=fingerprint(&(&atom,model,crop));if !seen.insert(key){continue;}
 let class_literal=if arity==2&&matches!(predicate,"instance_of"|"type"){Some(literal.to_owned())}else if arity==2&&predicate=="be"&&(literal.starts_with("a ")||literal.starts_with("an ")||literal.contains(":class:")){Some(literal.into())}else{None};
 let nominal_property_literal=if arity==1{Some(predicate.into())}else if predicate=="be"&&class_literal.is_none(){Some(literal.into())}else{None};
 out.push(Property{atom,class_literal,nominal_property_literal,source_facts:refs,owner_sources:BTreeSet::new(),receipt:r.clone()});}
 // The existing native signed learner has separately held explicit
 // positive *and negative* source claims. A score in its uncertainty
 // interval, missing property evidence, or explicit contrary current
 // source evidence is not a negative property and does not become an atom.
 for r in attrs.iter().filter_map(|a|a.get("actualConditionalNativeSourceSignedPropertyEvidence")){
  if r["actualCurrentSourceRoleOccurrences"]!=json!([id])||r["actualCurrentSourceScope"]!=*scope||r["actualSignedAuthorSourceAssociationNotPhysicalClassOrCausalFact"]!=true||r["actualMissingFeatureOrUncertaintyIsNotNegativeEvidence"]!=true||r["actualExplicitCurrentOpposingOriginalSourceAttribution"]!=false||r["actualIndependentMeasuredProjectedRelationOpposesModel"]!=false||r["actualIndependentMeasuredDominantColorOpposesModel"]!=false{continue;}
  let(Some(predicate),Some(literal),Some(model),Some(arity),Some(sign),Some(pin),Some(features))=(r["actualSourceSignedPredicate"].as_str(),r["actualSourceSignedLiteral"].as_str(),r["actualNativeSignedSourceEvidenceModelId"].as_str(),r["actualSourceSignedArity"].as_u64(),r["conditionalSourceSignedPolarity"].as_str(),r["actualCurrentOriginalSourceRasterOrArtifactPin"].as_str(),r["actualCurrentSourceVisualFeatureDigest"].as_str())else{continue;};
  if !matches!(sign,"positive"|"negative")||!matches!(arity,1|2)||predicate.is_empty()||arity==2&&literal.is_empty()||!valid_pin(model)||!valid_pin(pin)||!valid_pin(features)||!matches!(scope["kind"].as_str(),Some("raster"|"artifact"))||scope["pin"]!=pin{continue;}let group=r["actualCurrentOriginalSourceGroup"].as_str();if group.is_none_or(|x|x.is_empty()){continue;}
  let q=&r["actualSourceExplicitPositiveNegativeIndependentSelection"];if q["acceptedPositive"].as_u64().unwrap_or(0)==0||q["acceptedNegative"].as_u64().unwrap_or(0)==0||q["incorrectPositive"].as_u64()!=Some(0)||q["incorrectNegative"].as_u64()!=Some(0){continue;}
  let(Some(score),Some(pos),Some(neg))=(r["actualCurrentSignedSourceFeatureScore"].as_f64(),r["actualSourcePositiveAndNegativeAcceptanceThresholds"][0].as_f64(),r["actualSourcePositiveAndNegativeAcceptanceThresholds"][1].as_f64())else{continue;};if !(score.is_finite()&&pos.is_finite()&&neg.is_finite())||neg>=pos||sign=="positive"&&score<pos||sign=="negative"&&score>neg{continue;}
  let Some(mut refs)=r["actualOriginalSourceFactReferences"].as_array().and_then(|a|a.iter().map(|x|serde_json::from_value::<SourceRef>(x.clone()).ok()).collect::<Option<Vec<_>>>())else{continue;};if refs.is_empty()||!refs.iter().all(valid_source_ref)||!original_refs.iter().all(|x|refs.contains(x))||!refs.iter().any(|x|ref_root(x)!=root){continue;}refs.sort();refs.dedup();let mut args=vec![json!(id)];if arity==2{args.push(json!(literal));}let atom=Atom{predicate:predicate.into(),arguments:args,negative:sign=="negative"};if atom.validate(true).is_err(){continue;}let key=fingerprint(&(&atom,model,pin,features));if !seen.insert(key){continue;}
  let class_literal=if arity==2&&matches!(predicate,"instance_of"|"type"){Some(literal.into())}else if arity==2&&predicate=="be"&&(literal.starts_with("a ")||literal.starts_with("an ")||literal.contains(":class:")){Some(literal.into())}else{None};let nominal_property_literal=if arity==1{Some(predicate.into())}else if predicate=="be"&&class_literal.is_none(){Some(literal.into())}else{None};let mut owner_sources=BTreeSet::new();let mut owner_ok=true;for x in r["actualOriginalOwnerUtteranceSourceDependencies"].as_array().into_iter().flatten(){let Some(v)=x.as_str().filter(|v|registered_utterance(v))else{owner_ok=false;break;};owner_sources.insert(v.into());}if !owner_ok{continue;}out.push(Property{atom,class_literal,nominal_property_literal,source_facts:refs,owner_sources,receipt:r.clone()});
 }
 // Rooted relational concept induction is a different representation
 // from numerical feature scoring. Every graph variable and arc has an
 // exact current original source witness, and held explicit contrast
 // assessment remains independent of the pattern search.
 for r in attrs.iter().filter_map(|a|a.get("actualConditionalNativeSourceRelationalConceptEvidence")){
  if r["actualCurrentSourceOccurrenceId"]!=id||r["actualCurrentSourceRoleScope"]!=*scope||r["actualIndependentOriginalGraphFitHeldAndCurrentSourceDisjoint"]!=true||r["actualSourceExplicitCurrentOpposingOriginalAttribution"]!=false||r["actualIndependentMeasuredOriginalSourceOpposesStructuralConcept"]!=false||r["actualCurrentExactSourceVariableGraphMatchNotPhysicalObjectClassOrCause"]!=true||r["actualMissingGraphPatternNeverNegativeByItself"]!=true{continue;}
  let target=&r["actualOriginalSourceRelationalConceptTarget"];
  let(Some(model),Some(predicate),Some(literal),Some(arity),Some(negative),Some(pin))=(r["actualNativeOriginalRootedRelationalConceptModelId"].as_str(),target["predicate"].as_str(),target["literal"].as_str(),target["arity"].as_u64(),r["conditionalSourceRelationalConceptNegative"].as_bool(),r["actualCurrentOriginalSourceRasterOrArtifactPin"].as_str())else{continue;};
  if target["kind"]!="property"||!valid_pin(model)||!valid_pin(pin)||scope["pin"]!=pin||!matches!(arity,1|2)||predicate.is_empty()||literal.is_empty(){continue;}
  let(Some(fit),Some(held))=(pins(&r["actualIndependentOriginalGraphFitClaimIds"]),pins(&r["actualIndependentOriginalGraphHeldClaimIds"]))else{continue;};
  let q=&r["actualOriginalSourceRelationalGraphHeldQuality"];let accepted=if negative{q["acceptedNegative"].as_u64().unwrap_or(0)>0&&r["actualHeldPositiveContrastRejections"].as_u64().unwrap_or(0)>0}else{q["acceptedPositive"].as_u64().unwrap_or(0)>0&&r["actualHeldNegativeContrastRejections"].as_u64().unwrap_or(0)>0};
  if !fit.is_disjoint(&held)||!accepted||q["actualPositive"].as_u64().unwrap_or(0)==0||q["actualNegative"].as_u64().unwrap_or(0)==0||q["incorrectPositive"].as_u64()!=Some(0)||q["incorrectNegative"].as_u64()!=Some(0){continue;}
  let pattern=&r["actualOriginalLearnedRootedSourceGraphPattern"];let variables=pattern["variables"].as_u64().and_then(|n|usize::try_from(n).ok()).unwrap_or(0);
  let Some(bound)=r["actualCurrentRootedSourceGraphVariableBindings"].as_array().and_then(|a|a.iter().map(Value::as_str).collect::<Option<Vec<_>>>())else{continue;};
  if variables<2||bound.len()!=variables||bound.first().copied()!=Some(id)||bound.iter().copied().collect::<BTreeSet<_>>().len()!=variables{continue;}
  let Some(arcs)=pattern["arcs"].as_array().filter(|a|!a.is_empty())else{continue;};let Some(witnesses)=r["actualCurrentRootedSourceGraphOriginalRelationWitnesses"].as_array().filter(|a|a.len()==arcs.len())else{continue;};
  let Ok(mut refs)=serde_json::from_value::<Vec<SourceRef>>(r["actualOriginalSourceFactReferences"].clone())else{continue;};
  if refs.is_empty()||!refs.iter().all(valid_source_ref)||!original_refs.iter().all(|x|refs.contains(x))||!refs.iter().any(|x|ref_root(x)!=root){continue;}
  let complete=arcs.iter().all(|arc|{
    let(Some(a),Some(b))=(arc["from"].as_u64().and_then(|n|usize::try_from(n).ok()),arc["to"].as_u64().and_then(|n|usize::try_from(n).ok()))else{return false;};if a==b||a>=bound.len()||b>=bound.len()||arc["predicate"].as_str().is_none_or(str::is_empty){return false;}
    witnesses.iter().any(|w|w["actualOriginalLearnedVariableArc"]==*arc&&w["actualSourceOccurrenceIds"]==json!([bound[a],bound[b]])&&w["actualOriginalSourceRelationId"].as_str().is_some_and(|s|!s.is_empty())&&w["actualOriginalSourceStructuralAuthority"].is_object()&&serde_json::from_value::<Vec<SourceRef>>(w["actualOriginalSourceFactReferences"].clone()).ok().is_some_and(|p|!p.is_empty()&&p.iter().all(|r|refs.contains(r))))
  });
  let Ok(current_scope)=serde_json::from_value::<Scope>(scope.clone())else{continue;};
  if !complete||r["actualExactRootedSourceGraphMatchDigest"]!=fingerprint(&json!([model,pattern,bound,witnesses,current_scope,pin])){continue;}
  refs.sort();refs.dedup();let mut args=vec![json!(id)];if arity==2{args.push(json!(literal));}let atom=Atom{predicate:predicate.into(),arguments:args,negative};if atom.validate(true).is_err(){continue;}let key=fingerprint(&(&atom,model,pin));if !seen.insert(key){continue;}
  let class_literal=if arity==2&&matches!(predicate,"instance_of"|"type"){Some(literal.into())}else if arity==2&&predicate=="be"&&(literal.starts_with("a ")||literal.starts_with("an ")||literal.contains(":class:")){Some(literal.into())}else{None};
  let nominal_property_literal=if arity==1{Some(predicate.into())}else if predicate=="be"&&class_literal.is_none(){Some(literal.into())}else{None};
  let mut owner_sources=BTreeSet::new();let mut owner_ok=true;for x in r["actualOriginalOwnerUtteranceSourceDependencies"].as_array().into_iter().flatten(){let Some(v)=x.as_str().filter(|v|registered_utterance(v))else{owner_ok=false;break;};owner_sources.insert(v.into());}if !owner_ok{continue;}
  out.push(Property{atom,class_literal,nominal_property_literal,source_facts:refs,owner_sources,receipt:r.clone()});
 }
 // Whole-composition properties previously remained an annotation used by
 // one concept-graph specialist. Admit the same independently held native
 // source property to ordinary typed query/rule reasoning without
 // collapsing a multi-region source role into a physical class.
 for r in attrs.iter().filter_map(|a|a.get("actualConditionalNativeSourceLearnedCompositionProperty")){
  if r["actualCurrentSourceOccurrence"]!=id||r["actualCurrentSourceCompositionProfileScope"]!=*scope||r["actualCurrentSourceCompositionProfileRoot"]!=root||r["actualSourceLearnedCompositionPropertyNotPhysicalTruthOrUniversalTaste"]!=true||r["actualIndependentCompositionPropertyFitAndHeldDisjointFromCurrentSource"]!=true||box4(&r["actualCurrentSourceCompositionProfileBounds"])!=bounds{continue;}
  let(Some(predicate),Some(literal),Some(model),Some(arity),Some(pin),Some(feature_digest))=(r["actualSourceLearnedCompositionPredicate"].as_str(),r["conditionalSourceLearnedCompositionLiteral"].as_str(),r["actualNativeOriginalCompositionPropertyModelId"].as_str(),r["actualSourceLearnedCompositionArity"].as_u64(),r["actualCurrentSourceCompositionProfilePin"].as_str(),r["actualCurrentMeasuredSourceCompositionFeatureDigest"].as_str())else{continue;};
  if !matches!(arity,1|2)||predicate.is_empty()||literal.is_empty()||!valid_pin(model)||!valid_pin(pin)||!valid_pin(feature_digest)||scope["pin"]!=pin{continue;}
  let(Some(b),Ok(children))=(bounds,serde_json::from_value::<Vec<String>>(r["actualCurrentMeasuredSourceCompositionChildOccurrences"].clone()))else{continue;};
  let Ok(current_scope)=serde_json::from_value::<Scope>(scope.clone())else{continue;};if r["actualCurrentSourceCompositionProfileIdentity"]!=fingerprint(&(id,&current_scope,root,pin,b,&children,feature_digest)){continue;}
  let(Some(fit),Some(held))=(pins(&r["actualIndependentCompositionPropertyFitExampleIds"]),pins(&r["actualIndependentCompositionPropertyHeldExampleIds"]))else{continue;};let q=&r["actualIndependentCompositionPropertyHeldSelectionQuality"];if !fit.is_disjoint(&held)||q["positiveCount"].as_u64().unwrap_or(0)==0||q["controlCount"].as_u64().unwrap_or(0)==0||q["acceptedPositive"].as_u64().unwrap_or(0)==0||q["acceptedControl"].as_u64()!=Some(0){continue;}
  if !r["actualNativeCurrentMeasuredCompositionScore"].as_f64().zip(r["actualIndependentSourceCompositionThreshold"].as_f64()).is_some_and(|(score,threshold)|score.is_finite()&&threshold.is_finite()&&score>=threshold){continue;}
  let Ok(mut refs)=serde_json::from_value::<Vec<SourceRef>>(r["actualOriginalSourceFactReferences"].clone())else{continue;};if refs.is_empty()||!refs.iter().all(valid_source_ref)||!original_refs.iter().all(|x|refs.contains(x))||!refs.iter().any(|x|ref_root(x)!=root){continue;}refs.sort();refs.dedup();
  let mut args=vec![json!(id)];if arity==2{args.push(json!(literal));}let atom=Atom{predicate:predicate.into(),arguments:args,negative:false};if atom.validate(true).is_err(){continue;}let key=fingerprint(&(&atom,model,pin,feature_digest));if !seen.insert(key){continue;}
  let class_literal=if arity==2&&matches!(predicate,"instance_of"|"type"){Some(literal.into())}else if arity==2&&predicate=="be"&&(literal.starts_with("a ")||literal.starts_with("an ")||literal.contains(":class:")){Some(literal.into())}else{None};let nominal_property_literal=if arity==1{Some(predicate.into())}else if predicate=="be"&&class_literal.is_none(){Some(literal.into())}else{None};
  out.push(Property{atom,class_literal,nominal_property_literal,source_facts:refs,owner_sources:BTreeSet::new(),receipt:r.clone()});
 }out
}
pub(super) fn typed(o:&Occurrence)->Vec<Property>{if !matches!(&o.scope,Scope::Raster{..}|Scope::Artifact{..}){return vec![];}acquire(&o.id,&o.source_root,&json!(o.scope),&o.source_attributes,o.normalized_bounds,&o.source_facts)}
pub(super) fn json_rows(o:&Value)->Vec<Value>{if !matches!(o["scope"]["kind"].as_str(),Some("raster"|"artifact")){return vec![];}let(Some(id),Some(root),Some(attrs),Some(refs))=(o["id"].as_str(),o["sourceRoot"].as_str(),o["sourceAttributes"].as_array(),o["sourceFacts"].as_array().and_then(|a|a.iter().map(|v|serde_json::from_value::<SourceRef>(v.clone()).ok()).collect::<Option<Vec<_>>>()))else{return vec![];};acquire(id,root,&o["scope"],attrs,box4(&o["normalizedBounds"]),&refs).into_iter().map(|p|json!(p)).collect()}

/// Exact identity of a conditional positive learned native class premise,
/// separate from a printed role-reference or a competing object-name guess.
pub(super) fn typed_class_candidate_id(o:&Occurrence,p:&Property)->Option<String>{if p.atom.negative||!matches!(p.atom.predicate.as_str(),"instance_of"|"type")||p.class_literal.as_ref().is_none_or(String::is_empty){return None;}Some(fingerprint(&(&o.id,&p.atom,&p.receipt,&p.source_facts,&p.owner_sources)))}
/// Revalidate the typed-class lexical bridge against the exact currently
/// admitted property receipt before exposing it to ordinary query/nominal
/// binding. A synthetic class premise is not a selected name-role guess.
pub(super) fn json_typed_class_bridge(o:&Value,bridge:&Value)->Option<Value>{
 let (id,cid,target)=(o["id"].as_str()?,bridge["actualSourceRoleCandidateId"].as_str()?,bridge["actualRetainedNativeRuleClass"].as_str()?);
 let typed=&bridge["actualNativeTypedLearnedRoleClassPremise"];let lexical=&bridge["actualOriginalLexicalClassEntailment"];
 if bridge["conditionalNativeSceneClassSeedQualified"]!=true||bridge["actualOriginalSourceOccurrenceId"]!=id||bridge["actualCurrentSourceRoleAuthority"]!="conditional-source-qualified-typed-learned-class-premise-not-observed-identity"||typed["actualTypedClassAlreadyIndependentlySourceQualified"]!=true||lexical["actualOriginalSourceSenseCoverageComplete"]!=true||lexical["actualNativeRetainedRuleClass"]!=target{return None;}
 let original=typed.get("actualConditionalTypedClassSourcePremise")?;
 for p in json_rows(o){let Ok(a)=serde_json::from_value::<Atom>(p["atom"].clone())else{continue;};let Some(class)=p["classLiteral"].as_str()else{continue;};if a.negative||!matches!(a.predicate.as_str(),"instance_of"|"type")||p["receipt"]!=*original||p["sourceFacts"]!=bridge["actualOriginalSourceRoleFactReferences"]||p["ownerSources"]!=typed["actualOriginalOwnerUtteranceSourceDependencies"]||lexical["actualOriginalSourceConceptPhrase"]!=class.split('_').filter(|x|!x.is_empty()).collect::<Vec<_>>().join(" ").to_lowercase(){continue;}
  let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(p["sourceFacts"].clone())else{continue;};let Ok(deps)=serde_json::from_value::<BTreeSet<String>>(p["ownerSources"].clone())else{continue;};if fingerprint(&(&id,&a,original,&refs,&deps))!=cid{continue;}
  return Some(json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalSourceFactReferences":refs,"actualOriginalOwnerUtteranceSourceDependencies":deps,"actualExactUnderlyingTypedLearnedSourceProperty":p,"actualConditionalIndependentOriginalLexicalRoleConceptEntailment":bridge,"actualTypedClassPremiseNotPrintedRoleOrPhysicalIdentity":true}));
 }None
}
