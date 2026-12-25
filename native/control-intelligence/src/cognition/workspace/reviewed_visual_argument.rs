// Project an already admitted reviewed image into a new source-linked argument.
// The prior image evidence remains inert; no raw pixels or new access are requested.
use super::*;
pub(super) fn source(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let lower=s.text.to_lowercase();let words=lower.split(|c:char|!c.is_alphabetic()).filter(|w|!w.is_empty()).collect::<Vec<_>>();
 if !words.first().is_some_and(|w|matches!(*w,"make"|"draw"|"create"|"compose"|"illustrate"|"visualize"|"visualise"|"design"))||
 !words.iter().any(|w|matches!(*w,"visual"|"diagram"|"figure"|"explanation"|"argument"))||
 !words.iter().any(|w|matches!(*w,"chart"|"bars"|"lines"|"traces"|"trajectories"))||
 !words.iter().any(|w|matches!(*w,"reviewed"|"image"|"observed"|"selected"|"original")){return Ok(None);}
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed visual argument".into());}
 let images=s.evidence.original_image_facts().collect::<Vec<_>>();if images.is_empty(){return Ok(None);}
 if images.len()!=1{return Err("E_INPUT: choose one original reviewed image for the source-linked visual argument".into());}
 let (root,facts)=images[0];if !root.starts_with("reviewed-image:"){return Ok(None);}
 let valid=facts.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root).collect::<Vec<_>>();
 let source_work=(valid.len() as u64).saturating_mul(8).saturating_add(32);if valid.len()>1024||source_work>grant["work"].as_u64().unwrap_or(10000){return Err("E_RESOURCE: reviewed-image witness scan exceeds admitted work".into());}
 let trace=words.iter().any(|w|matches!(*w,"lines"|"traces"|"trajectories"|"crossings"|"intersections"));
 let candidate=if trace{super::super::visual_line_series::projection(s,"compare the visible line series crossings",grant,cancel)?}
  else{super::super::visual_chart::projection(s,"which bar has the highest value in the chart",grant,cancel)?};
 let Some((_,projection,_))=candidate else{return Ok(None);};
 if projection["sourceRoot"]!=root||projection["worldTruthEstablished"]!=false||projection["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: reviewed-image projection source differs".into());}
 let witnesses=valid.iter().filter(|f|matches!(f.atom.predicate.as_str(),"image_layout_candidate_bounds"|"local_ocr_candidate_bounds"|"local_ocr_candidate_text"|"local_ocr_candidate_support"|"image_chart_series_candidate"|"image_chart_relative_pattern_hypothesis"|"image_chart_candidate_sample_geometry"))
  .map(|f|json!({"fact":f.id,"predicate":f.atom.predicate,"arguments":f.atom.arguments,"sourceRoot":root,"observed":f.epistemic==Epistemic::Observed})).collect::<Vec<_>>();
 if witnesses.is_empty(){return Ok(None);}
 Ok(Some((s.text.clone(),json!({"kind":"reviewed-visual-argument","title":"A visual argument from your original chart","originalImage":root,"projection":projection,"witnesses":witnesses,"sourceScanWork":source_work,"newImageRead":false,"pixelReconstructionAuthorized":false}))))
}
