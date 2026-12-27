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
 pub(super) receipt:Value,
}
fn valid_source_ref(r:&SourceRef)->bool{match r{SourceRef::OriginalFact{source_root,source_fact_id,source_fact_digest}=>!source_root.is_empty()&&!source_fact_id.is_empty()&&valid_pin(source_fact_digest),SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span,source_selected_scope_digest}=>!source_root.is_empty()&&valid_pin(source_artifact_sha256)&&valid_pin(source_byte_span_digest)&&valid_pin(source_selected_scope_digest)&&source_byte_span[0]<source_byte_span[1]}}
fn ref_root(r:&SourceRef)->&str{match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>source_root}}
fn pins(v:&Value)->Option<BTreeSet<String>>{let rows=v.as_array()?;let mut out=BTreeSet::new();for r in rows{let id=r.as_str()?;if !valid_pin(id){return None;}out.insert(id.into());}(!out.is_empty()).then_some(out)}
fn current_crop(attrs:&[Value],bounds:Option<[f64;4]>,crop:&str)->bool{attrs.iter().any(|a|{let v=&a["actualNativeOriginalCropLearnedRepresentation"];v["schema"]=="asterion.control.native-original-crop-learned-representation/1"&&v["actualRepresentationReusesOriginalConvolution"]==true&&v["actualCurrentOriginalCropSha256"]==crop&&box4(&v["actualNormalizedSourceCropBox"])==bounds&&(a["actualOriginalSourceViewReceipt"]["actualCropRasterSha256"]==crop||a["actualOriginalPanelCropSha256"]==crop)})}
fn acquire(id:&str,root:&str,attrs:&[Value],bounds:Option<[f64;4]>,original_refs:&[SourceRef])->Vec<Property>{
 if original_refs.is_empty()||bounds.is_none(){return vec![];}let mut out=Vec::new();let mut seen=BTreeSet::new();for r in attrs.iter().filter_map(|a|a.get("actualConditionalNativeSourceLearnedProperty")){if r["actualCurrentSourceOccurrence"]!=id||r["actualSourcePropertyAttributionNotObservedPhysicalClass"]!=true{continue;}let(Some(predicate),Some(literal),Some(crop),Some(model),Some(arity))=(r["actualLearnedOriginalPropertyPredicate"].as_str(),r["conditionalSourceLearnedPropertyLiteral"].as_str(),r["actualCurrentDerivedNativeSourceCropSha256"].as_str(),r["actualSourceQualifiedPropertyModelId"].as_str(),r["actualLearnedOriginalPropertyArity"].as_u64())else{continue;};if !matches!(arity,1|2)||predicate.is_empty()||literal.is_empty()||!valid_pin(crop)||!valid_pin(model)||!current_crop(attrs,bounds,crop){continue;}let(Some(score),Some(threshold))=(r["actualNativePropertyDirectionScore"].as_f64(),r["actualFitOnlyPropertyAcceptanceThreshold"].as_f64())else{continue;};if !score.is_finite()||!threshold.is_finite()||score<threshold{continue;}
 let(Some(fit),Some(selection),Some(union))=(pins(&r["actualOriginalPropertyFitClaimProofDigests"]),pins(&r["actualOriginalPropertySelectionClaimProofDigests"]),pins(&r["actualFitAndSelectionOriginalPropertyClaimProofDigests"]))else{continue;};let q=&r["actualSourceQualifiedPropertySelectionQuality"];if !fit.is_disjoint(&selection)||fit.union(&selection).cloned().collect::<BTreeSet<_>>()!=union||q["positives"].as_u64().unwrap_or(0)==0||q["controls"].as_u64().unwrap_or(0)==0||q["acceptedPositive"].as_u64().unwrap_or(0)==0||q["acceptedControl"].as_u64()!=Some(0)||q["acceptedExplicitNegative"].as_u64()!=Some(0){continue;}
 let Some(mut refs)=r["actualOriginalSourceFactReferences"].as_array().and_then(|a|a.iter().map(|x|serde_json::from_value::<SourceRef>(x.clone()).ok()).collect::<Option<Vec<_>>>())else{continue;};if refs.is_empty()||!refs.iter().all(valid_source_ref)||!original_refs.iter().all(|x|refs.contains(x))||!refs.iter().any(|x|ref_root(x)!=root){continue;}refs.sort();refs.dedup();let mut args=vec![json!(id)];if arity==2{args.push(json!(literal));}let atom=Atom{predicate:predicate.into(),arguments:args,negative:false};if atom.validate(true).is_err(){continue;}let key=fingerprint(&(&atom,model,crop));if !seen.insert(key){continue;}
 let class_literal=if arity==2&&matches!(predicate,"instance_of"|"type"){Some(literal.to_owned())}else if arity==2&&predicate=="be"&&(literal.starts_with("a ")||literal.starts_with("an ")||literal.contains(":class:")){Some(literal.into())}else{None};
 let nominal_property_literal=if arity==1{Some(predicate.into())}else if predicate=="be"&&class_literal.is_none(){Some(literal.into())}else{None};
 out.push(Property{atom,class_literal,nominal_property_literal,source_facts:refs,receipt:r.clone()});}out
}
pub(super) fn typed(o:&Occurrence)->Vec<Property>{if !matches!(&o.scope,Scope::Raster{..}){return vec![];}acquire(&o.id,&o.source_root,&o.source_attributes,o.normalized_bounds,&o.source_facts)}
pub(super) fn json_rows(o:&Value)->Vec<Value>{if o["scope"]["kind"]!="raster"{return vec![];}let(Some(id),Some(root),Some(attrs),Some(refs))=(o["id"].as_str(),o["sourceRoot"].as_str(),o["sourceAttributes"].as_array(),o["sourceFacts"].as_array().and_then(|a|a.iter().map(|v|serde_json::from_value::<SourceRef>(v.clone()).ok()).collect::<Option<Vec<_>>>()))else{return vec![];};acquire(id,root,attrs,box4(&o["normalizedBounds"]),&refs).into_iter().map(|p|json!(p)).collect()}
