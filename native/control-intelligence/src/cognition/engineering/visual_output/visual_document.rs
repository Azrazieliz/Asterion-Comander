//! Produce a closed local document from an explicitly supplied visual brief
//! and original records; evaluation of its visual result only happens on a
//! real, local rendering surface. No path, network or host effects are granted.
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{digest,resident_bytes};
const PIXEL_EDIT:&str=concat!(include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_pixel_relation_graph.js"),"\n",include_str!("visual_source_mask_scene.js"),"\n",include_str!("visual_source_intent_transform.js"),"\n",include_str!("visual_pixel_edit.js"),"\n",include_str!("visual_pixel_edit_page.js"));
const SEMANTIC_SCENE:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_group_geometry.js"),"\n",include_str!("visual_constraint_graph.js"),"\n",include_str!("visual_composite_geometry.js"),"\n",include_str!("visual_scene_hierarchy.js"),"\n",include_str!("visual_assembly.js"),"\n",include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_selected.js"),"\n",include_str!("visual_learned_geometry.js"),"\n",include_str!("visual_source_chromatic_field.js"),"\n",include_str!("visual_expressive_composition.js"),"\n",include_str!("visual_representation.js"),"\n",include_str!("visual_rhetoric.js"),"\n",include_str!("visual_composition_critique.js"),"\n",include_str!("visual_composition_field.js"),"\n",include_str!("visual_semantic_revision.js"),"\n",include_str!("visual_scene_revision.js"),"\n",include_str!("visual_source_part_composition.js"),"\n",include_str!("visual_conceptual.js"),"\n",include_str!("visual_semantic_scene.js"),"\n",include_str!("visual_spatial_renderer.js"),"\n",include_str!("visual_render_review_package.js"),"\n",include_str!("visual_semantic_scene_page.js"));
const STORYBOARD:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_group_geometry.js"),"\n",include_str!("visual_constraint_graph.js"),"\n",include_str!("visual_composite_geometry.js"),"\n",include_str!("visual_scene_hierarchy.js"),"\n",include_str!("visual_assembly.js"),"\n",include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_selected.js"),"\n",include_str!("visual_learned_geometry.js"),"\n",include_str!("visual_source_chromatic_field.js"),"\n",include_str!("visual_expressive_composition.js"),"\n",include_str!("visual_representation.js"),"\n",include_str!("visual_rhetoric.js"),"\n",include_str!("visual_composition_critique.js"),"\n",include_str!("visual_composition_field.js"),"\n",include_str!("visual_semantic_revision.js"),"\n",include_str!("visual_scene_revision.js"),"\n",include_str!("visual_source_part_composition.js"),"\n",include_str!("visual_conceptual.js"),"\n",include_str!("visual_storyboard.js"),"\n",include_str!("visual_spatial_renderer.js"),"\n",include_str!("visual_spatial_sequence.js"),"\n",include_str!("visual_render_review_package.js"),"\n",include_str!("visual_storyboard_page.js"));
const ARTIFACT:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_group_geometry.js"),"\n",include_str!("visual_constraint_graph.js"),"\n",include_str!("visual_composite_geometry.js"),"\n",include_str!("visual_scene_hierarchy.js"),"\n",include_str!("visual_assembly.js"),"\n",include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_selected.js"),"\n",include_str!("visual_learned_geometry.js"),"\n",include_str!("visual_source_chromatic_field.js"),"\n",include_str!("visual_expressive_composition.js"),"\n",include_str!("visual_representation.js"),"\n",include_str!("visual_rhetoric.js"),"\n",include_str!("visual_composition_critique.js"),"\n",include_str!("visual_composition_field.js"),"\n",include_str!("visual_semantic_revision.js"),"\n",include_str!("visual_scene_revision.js"),"\n",include_str!("visual_source_part_composition.js"),"\n",include_str!("visual_conceptual.js"),"\n",include_str!("visual_artifact.js"),"\n",include_str!("visual_artifact_page.js"));
const CONCEPTUAL:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_group_geometry.js"),"\n",include_str!("visual_constraint_graph.js"),"\n",include_str!("visual_composite_geometry.js"),"\n",include_str!("visual_scene_hierarchy.js"),"\n",include_str!("visual_assembly.js"),"\n",include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_selected.js"),"\n",include_str!("visual_learned_geometry.js"),"\n",include_str!("visual_source_chromatic_field.js"),"\n",include_str!("visual_expressive_composition.js"),"\n",include_str!("visual_representation.js"),"\n",include_str!("visual_rhetoric.js"),"\n",include_str!("visual_composition_critique.js"),"\n",include_str!("visual_composition_field.js"),"\n",include_str!("visual_semantic_revision.js"),"\n",include_str!("visual_scene_revision.js"),"\n",include_str!("visual_source_part_composition.js"),"\n",include_str!("visual_conceptual.js"),"\n",include_str!("visual_conceptual_page.js"));
const INTERFACE:&str=concat!(include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_representation.js"),"\n",include_str!("visual_source_chromatic_field.js"),"\n",include_str!("visual_design_identity.js"),"\n",include_str!("visual_semantic_presentation.js"),"\n",include_str!("visual_layout_evidence.js"),"\n",include_str!("visual_interface_spatial_field.js"),"\n",include_str!("visual_adaptive_layout.js"),"\n",include_str!("visual_interaction_plan.js"),"\n",include_str!("visual_interface_goal.js"),"\n",include_str!("visual_interface_runtime.js"),"\n",include_str!("visual_render_review_package.js"),"\n",include_str!("visual_state_interface.js"),"\n",include_str!("visual_interaction_workbench.js"),"\n",include_str!("visual_state_interface_page.js"),"\n",include_str!("visual_dataflow_interface.js"),"\n",include_str!("visual_data_explorer.js"),"\n",include_str!("visual_dataflow_interface_page.js"),"\n",include_str!("visual_interface_page.js"));
const REVIEWED_DESIGN:&str=concat!(include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_reviewed_design.js"),"\n",include_str!("visual_reviewed_design_page.js"));
const PUBLICATION:&str=concat!(include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_representation.js"),"\n",include_str!("visual_source_chromatic_field.js"),"\n",include_str!("visual_design_identity.js"),"\n",include_str!("visual_semantic_presentation.js"),"\n",include_str!("visual_layout_evidence.js"),"\n",include_str!("visual_dense_graph.js"),"\n",include_str!("visual_publication_relational_atlas.js"),"\n",include_str!("visual_argument_atlas.js"),"\n",include_str!("visual_publication_paint.js"),"\n",include_str!("visual_quantitative_evidence.js"),"\n",include_str!("visual_briefing_deck.js"),"\n",include_str!("visual_document_continuity.js"),"\n",include_str!("visual_semantic_revision.js"),"\n",include_str!("visual_publication_revision.js"),"\n",include_str!("visual_publication.js"),"\n",include_str!("visual_evidence_explorer.js"),"\n",include_str!("visual_render_review_package.js"),"\n",include_str!("visual_publication_page.js"));
const EDITORIAL:&str=concat!(include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_editorial.js"),"\n",include_str!("visual_editorial_page.js"));
const CONSTRUCT:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_group_geometry.js"),"\n",include_str!("visual_constraint_graph.js"),"\n",include_str!("visual_composite_geometry.js"),"\n",include_str!("visual_scene_hierarchy.js"),"\n",include_str!("visual_assembly.js"),"\n",include_str!("visual_objective_constraints.js"),"\n",include_str!("visual_constructive.js"),"\n",include_str!("visual_edit.js"),"\n",include_str!("visual_page.js"));
const RECOMPOSE:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_selected.js"),"\n",include_str!("visual_induction.js"),"\n",include_str!("visual_recomposition.js"),"\n",include_str!("visual_recomposition_page.js"));
const LEARN:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_selected.js"),"\n",include_str!("visual_induction.js"),"\n",include_str!("visual_induction_page.js"));
#[path="visual_narrative.rs"]mod narrative;
#[path="unified_visual_program.rs"]mod unified_visual_program;
#[path="visual_communication.rs"]pub mod visual_communication;
const STORY:&str=concat!(include_str!("visual_narrative.js"),"\n",include_str!("visual_page.js"));
const PAGE:&str=include_str!("visual_page.html");
const DATA:&str=concat!(include_str!("visual_representation.js"),"\n",include_str!("visual_dense_graph.js"),"\n",include_str!("visual_meaning.js"),"\n",include_str!("visual_scene.js"),"\n",include_str!("visual_relations.js"),"\n",include_str!("visual_feedback.js"),"\n",include_str!("visual_page.js"));
const ART:&str=concat!(include_str!("visual_art.js"),"\n",include_str!("visual_page.js"));
const FIGURE:&str=concat!(include_str!("visual_vocabulary.js"),"\n",include_str!("visual_group_geometry.js"),"\n",include_str!("visual_constraint_graph.js"),"\n",include_str!("visual_composite_geometry.js"),"\n",include_str!("visual_scene_hierarchy.js"),"\n",include_str!("visual_assembly.js"),"\n",include_str!("visual_selected.js"),"\n",include_str!("visual_edit.js"),"\n",include_str!("visual_page.js"));
const ARGUMENT:&str=concat!(include_str!("visual_argument.js"),"\n",include_str!("visual_page.js"));
fn executable(kind:&str)->&'static str{match kind{"semantic-scene"=>SEMANTIC_SCENE,"storyboard"|"reviewed-storyboard"=>STORYBOARD,"editorial-publication"=>PUBLICATION,"local-image-edit"|"reviewed-image-edit"=>PIXEL_EDIT,"visual-artifact"|"reviewed-visual-artifact"|"learned-visual-artifact"|"reviewed-learned-visual-artifact"=>ARTIFACT,"conceptual-illustration"|"reviewed-conceptual-illustration"|"learned-conceptual-illustration"|"reviewed-learned-conceptual-illustration"=>CONCEPTUAL,"interaction-design"|"reviewed-interaction-design"=>INTERFACE,"reviewed-visual-design"=>REVIEWED_DESIGN,"editorial-design"=>EDITORIAL,"constructive-illustration"=>CONSTRUCT,"notation-scene"=>RECOMPOSE,"narrative-figure"=>STORY,"learned-mark-sheet"|"apply-mark-sheet"=>LEARN,"reviewed-visual-argument"=>ARGUMENT,"abstract"=>ART,"source-illustration"|"selected-illustration"=>FIGURE,_=>DATA}}
fn renderer_csp_hash(script:&str)->String{
 use sha2::{Digest,Sha256};let digest=Sha256::digest(script.as_bytes());let v=digest.as_slice();let a=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";let mut out=String::new();for row in v.chunks(3){let x=(row[0]as u32)<<16|(row.get(1).copied().unwrap_or(0)as u32)<<8|row.get(2).copied().unwrap_or(0)as u32;out.push(a[((x>>18)&63)as usize]as char);out.push(a[((x>>12)&63)as usize]as char);out.push(if row.len()>1{a[((x>>6)&63)as usize]as char}else{'='});out.push(if row.len()>2{a[(x&63)as usize]as char}else{'='});}out}
/// Admission of an existing native-produced visual document for explicit
/// local preview only. Reconstruct the compiled PAGE framing and exact
/// renderer bytes; a supplied CSP hash cannot authorize arbitrary scripts.
/// Source JSON is inert, and this result establishes no rendered behavior.
pub fn verify_preview(q:&Value,cancel:&AtomicBool)->Result<Value,String>{

 let v=&q["candidate"];let invalid=||"E_EVIDENCE: exact current native visual renderer or source carrier differs".to_owned();
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: visual preview admission".into());}
 if v["schema"]!="asterion.control.local-visual-document/1"||v["state"]!="native-visual-document-source-created"||v["actualDocumentSourceCreated"]!=true||v["actualVisualRenderedInThisRequest"]!=false||v["renderOnExplicitLocalOpen"]!=true||v["publicationAuthorized"]!=false||v["externalEffectsAuthorized"]!=false||v["originalSnapshotModified"]!=false{return Err(invalid());}
 let root=v["sourceRoot"].as_str().filter(|s|!s.is_empty()).ok_or_else(invalid)?;let kind=v["sourceKind"].as_str().filter(|s|!s.is_empty()).ok_or_else(invalid)?;let objective=v["originalObjective"].as_str().ok_or_else(invalid)?;
 let input_pin=v["originalInputDigest"].as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or_else(invalid)?;
 let [file]=v["generatedFiles"].as_array().map(Vec::as_slice).ok_or_else(invalid)? else{return Err(invalid());};let html=file["source"].as_str().ok_or_else(invalid)?;
 let sha=asterion_store::persistence::hash(html.as_bytes());if file["path"]!="visual.html"||file["mime"]!="text/html"||file["sha256"]!=sha||q["expectedSourceSha256"]!=sha{return Err(invalid());}
 let script=executable(kind);let static_hash=renderer_csp_hash(script);if v["includedLocalProgramBytes"]!=json!(script.len())||v["includedLocalProgramCspHash"]!=static_hash{return Err(invalid());}
 let (head,rest)=PAGE.split_once("@@DATA@@").ok_or_else(invalid)?;let(mid,tail)=rest.split_once("@@SCRIPT@@").ok_or_else(invalid)?;
 let prefix=head.replace("@@HASH@@",&static_hash);let data=html.strip_prefix(prefix.as_str()).and_then(|s|s.strip_suffix(tail)).and_then(|s|s.strip_suffix(script)).and_then(|s|s.strip_suffix(mid)).ok_or_else(invalid)?;
 if data.chars().any(|ch|matches!(ch,'<'|'>'|'&')){return Err(invalid());}let source:Value=serde_json::from_str(data).map_err(|_|invalid())?;if source["brief"]!=objective||!source["source"].is_object(){return Err(invalid());}
 let rechecked=kind!="narrative-figure";if rechecked{if source["originalSourceRoot"]!=root||digest("control.visual.original-brief-and-source",&source)?!=input_pin{return Err(invalid());}}else if !source["originalSourceRoot"].is_null(){return Err(invalid());}
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: visual preview admission".into());}
 Ok(json!({"schema":"asterion.control.native-visual-preview-admission/1","state":"exact-compiled-local-renderer-verified","sourceRoot":root,"sourceKind":kind,"actualOriginalInputDigest":input_pin,"actualOriginalInputDigestRechecked":rechecked,"originalSourceSha256":sha,"actualCompiledLocalProgramCspHash":static_hash,"actualFixedRendererAndPageFramingVerified":true,"actualInertSourceJsonBoundaryVerified":true,"actualRenderedAppearanceEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn bounded_text(v:&Value,max:usize)->bool{v.as_str().is_some_and(|s|s.len()<=max&&!s.contains('\0'))}
fn safe_number(v:&Value)->bool{v.as_f64().is_some_and(|x|x.is_finite()&&x.abs()<=9_007_199_254_740_991.0)}
fn err(s:&str)->String{format!("E_INPUT: visual document: {s}")}
fn validate(s:&Value)->Result<(&'static str,usize),String>{
 let obj=s.as_object().ok_or_else(||err("expected original records, relationships or an abstract art brief"))?;
 if s["kind"]=="relationship-prose"{
  if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&s["title"],180){return Err(err("bounded original relationship prose is required"));}
  return Ok(("relationships",s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="local-image-edit"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&s["title"],180){return Err(err("bounded original image editing objective required"));}
   return Ok(("local-image-edit",s["prose"].as_str().unwrap().len()/8+1));
 }
 if matches!(s["kind"].as_str(),Some("conceptual-illustration"|"learned-conceptual-illustration"|"visual-artifact"|"learned-visual-artifact")){
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&s["title"],180){return Err(err("bounded original conceptual illustration objective required"));}
   return Ok((match s["kind"].as_str(){Some("learned-conceptual-illustration")=>"learned-conceptual-illustration",Some("visual-artifact")=>"visual-artifact",Some("learned-visual-artifact")=>"learned-visual-artifact",_=>"conceptual-illustration"},s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="semantic-scene"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&s["title"],180){return Err(err("bounded original semantic visual scene required"));}
   return Ok(("semantic-scene",s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="storyboard"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&s["title"],180){return Err(err("bounded original temporal visual objective required"));}
   return Ok(("storyboard",s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="interaction-design"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&s["title"],180){return Err(err("bounded original interaction objectives and title required"));}
   return Ok(("interaction-design",s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="editorial-publication"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],65_536)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&s["title"],180){return Err(err("bounded original publication copy is required"));}
   return Ok(("editorial-publication",s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="editorial-design"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||obj.contains_key("title")&&!bounded_text(&s["title"],180){return Err(err("bounded original editorial copy is required"));}
   return Ok(("editorial-design",s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="constructive-illustration"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"|"nativeConstruction"))||!bounded_text(&s["prose"],8_192)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||obj.contains_key("title")&&!bounded_text(&s["title"],180){return Err(err("provide one bounded original structural visual description"));}
   if let Some(plan)=s.get("nativeConstruction"){let original=s["prose"].as_str().unwrap();let valid_span=|span:&Value,raw:&Value|{let a=span[0].as_u64().and_then(|v|usize::try_from(v).ok());let b=span[1].as_u64().and_then(|v|usize::try_from(v).ok());a.zip(b).and_then(|(a,b)|original.get(a..b)).is_some_and(|text|raw==text)};
    if plan["schema"]!="asterion.control.native-original-constructive-geometry/1"||plan["originalObjective"]!=original||plan["originalObjectiveSha256"]!=asterion_store::persistence::hash(original.as_bytes())||plan["externalEffectsAuthorized"]!=false||plan["actualOriginalObjectiveFulfillmentEstablished"]!=false||plan["forms"].as_array().is_none_or(Vec::is_empty){return Err(err("native geometry intent source changed"));}
    for f in plan["forms"].as_array().into_iter().flatten(){if !valid_span(&f["sourceSpan"],&f["source"])||!matches!(f["base"].as_str(),Some("disk"|"ellipse"|"rectangle"|"triangle"|"diamond"|"polygon"|"star"|"ring"|"crescent"|"capsule"|"teardrop"|"rounded rectangle")){return Err(err("native geometry base role source changed"));}
      for r in f["requirements"].as_array().into_iter().flatten(){let a=r["source"]["start"].clone();let b=r["source"]["end"].clone();if !valid_span(&json!([a,b]),&r["source"]["text"])||!matches!(r["selector"]["operation"].as_str(),Some("subtract"|"subtract-open"|"union"))||r["quantity"]["min"].as_u64().zip(r["quantity"]["max"].as_u64()).is_none_or(|(a,b)|a>b){return Err(err("native geometry original feature scope changed"));}}
    }
   }
   return Ok(("constructive-illustration",s["prose"].as_str().unwrap().len()/8+1))
 }
 if s["kind"]=="notation-scene"{
   let rows=s["rows"].as_array().filter(|a|(4..=12).contains(&a.len())&&a.len()%2==0).ok_or_else(||err("2–6 paired scene roles required"))?;
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"rows"|"title"|"expectedDigest"))||obj.contains_key("title")&&!bounded_text(&s["title"],180)||obj.contains_key("expectedDigest")&&!s["expectedDigest"].as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|c|c.is_ascii_hexdigit())){return Err(err("bounded original scene records and optional exact notation digest required"));}
   let first=rows[0].as_object().filter(|r|(3..=11).contains(&r.len())&&r.contains_key("role")&&r.contains_key("version")).ok_or_else(||err("role, version, original record fields required"))?;
   let mut seen=std::collections::BTreeMap::<String,u8>::new();
   for row in rows{let r=row.as_object().filter(|r|r.len()==first.len()).ok_or_else(||err("inconsistent scene record"))?;
    if r.iter().any(|(k,v)|!first.contains_key(k)||k.is_empty()||k.len()>60||matches!(k.as_str(),"reference"|"__proto__"|"constructor"|"prototype")||!(safe_number(v)||bounded_text(v,160)&&v.as_str().is_some_and(|s|!s.trim().is_empty()))){return Err(err("bounded original scalar fields required"));}
    let role=r["role"].as_str().filter(|x|!x.is_empty()&&x.len()<=64&&x.trim()==*x&&!x.chars().any(|c|c.is_control())).ok_or_else(||err("bounded role name required"))?;
    let bit=if r["version"]=="source"{1}else if r["version"]=="target"{2}else{return Err(err("version must be source or target"));};
    let slot=seen.entry(role.to_owned()).or_default();if (*slot&bit)!=0{return Err(err("duplicate scene role version"));}*slot|=bit;
   }
   if seen.len()*2!=rows.len()||seen.values().any(|v|*v!=3)||seen.keys().map(|s|s.to_lowercase()).collect::<std::collections::BTreeSet<_>>().len()!=seen.len(){return Err(err("distinct scene roles need matching source and target records"));}
   return Ok(("notation-scene",rows.len()*first.len()))
 }
 if s["kind"]=="narrative-figure"{
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))||!bounded_text(&s["prose"],16_384)||s["prose"].as_str().is_none_or(|t|t.trim().is_empty())||obj.contains_key("title")&&!bounded_text(&s["title"],180){return Err(err("bounded original prose only; supplied event bindings cannot be trusted"));}
   return Ok(("narrative-figure",s["prose"].as_str().unwrap().len()/8+1));
 }
 if s["kind"]=="apply-mark-sheet"||s["kind"]=="learned-mark-sheet"{
   let replay=s["kind"]=="apply-mark-sheet";let rows=s["rows"].as_array().filter(|a|if replay{(1..=16).contains(&a.len())}else{(5..=28).contains(&a.len())}).ok_or_else(||err("bounded original and new records required"))?;
   if obj.keys().any(|k|!matches!(k.as_str(),"kind"|"rows"|"title")&&!(replay&&k=="expectedDigest"))||obj.contains_key("title")&&!bounded_text(&s["title"],180)||obj.contains_key("expectedDigest")&&!s["expectedDigest"].as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|c|c.is_ascii_hexdigit())){return Err(err("typed records and optional exact digest only"));}
   let first=rows[0].as_object().filter(|o|if replay{(1..=9).contains(&o.len())&&!o.contains_key("reference")}else{(2..=10).contains(&o.len())&&o.contains_key("reference")}).ok_or_else(||err("original data fields required"))?;
   let mut names=std::collections::BTreeSet::new();let mut later=0;
   for row in rows{let r=row.as_object().filter(|o|o.len()==first.len()).ok_or_else(||err("consistent input fields required"))?;
    for(k,v)in r{if !first.contains_key(k)||k.is_empty()||k.len()>60||matches!(k.as_str(),"__proto__"|"constructor"|"prototype")||!(safe_number(v)||bounded_text(v,160)&&v.as_str().is_some_and(|s|!s.trim().is_empty())){return Err(err("bounded, consistently populated numeric or named fields are required"));}}
    if !replay{let id=r["reference"].as_str().filter(|s|!s.is_empty()&&s.len()<=64&&s.trim()==*s&&!s.chars().any(|c|c.is_control())).ok_or_else(||err("distinct named PNG slot or ? for a new record required"))?;
     if id=="?"{later+=1;}else if !names.insert(id.to_lowercase()){return Err(err("duplicate original image slot"));}}}
   if !replay&&(!(4..=12).contains(&names.len())||!(1..=16).contains(&later)){return Err(err("4–12 named examples and 1–16 new records required"));}
   return Ok((if replay{"apply-mark-sheet"}else{"learned-mark-sheet"},rows.len()*first.len()))
 }
 if matches!(s["kind"].as_str(),Some("source-illustration"|"selected-illustration")){
  let selected=s["kind"]=="selected-illustration";let key=if selected{"subjects"}else{"assets"};
  if obj.keys().any(|k|!matches!(k.as_str(),"title"|"caption"|"kind")&&k!=key){return Err(err("visual vocabulary sources cannot include other inputs"));}
  let rows=s[key].as_array().filter(|a|(1..=6).contains(&a.len())).ok_or_else(||err("1–6 explicitly named original images required"))?;
  let mut names=std::collections::BTreeSet::new();for row in rows{
   let name=if selected{row.as_str()}else{row["name"].as_str()}.filter(|s|!s.trim().is_empty()&&s.len()<=64&&s.trim()==*s&&!s.chars().any(|c|c.is_control())).ok_or_else(||err("each original image needs a distinct bounded name"))?;
   if !names.insert(name.to_lowercase()){return Err(err("repeated image name"));}
   if !selected{let encoded=row["png"].as_str().filter(|s|s.len()>=44&&s.len()<=180000&&s.len()%4==0&&s.starts_with("iVBORw0KGgo")&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'+'|b'/'|b'='))).ok_or_else(||err("only bounded, explicitly supplied embedded original PNGs are admitted"))?;if row.as_object().map_or(0,|x|x.len())!=2||encoded.is_empty(){return Err(err("no external source locator or authored geometry accepted"));}}
  }return Ok((if selected{"selected-illustration"}else{"source-illustration"},rows.len()))
 }
 for (k,v) in obj{match k.as_str(){
 "title"|"caption"=>if !bounded_text(v,360){return Err(err("bounded title and caption required"));},
 "unit"=>if !bounded_text(v,80){return Err(err("bounded original measurement unit required"));},
 "kind"|"rows"|"edges"|"nodes"=>{},_=>return Err(err("unrecognized source field; executable author content is not admitted"))
 }}
 if s["kind"]=="abstract-illustration"{
  if obj.contains_key("rows")||obj.contains_key("nodes")||obj.contains_key("edges"){return Err(err("art and quantitative source must be requested separately"));}
  return Ok(("abstract",1))
 }
 if !s["kind"].is_null(){return Err(err("unknown visual source type"));}
 if let Some(rows)=s["rows"].as_array(){
  if rows.is_empty()||rows.len()>600||obj.contains_key("nodes")||obj.contains_key("edges"){return Err(err("provide one bounded original record set"));}
  let first=rows[0].as_object().filter(|o|!o.is_empty()&&o.len()<=24).ok_or_else(||err("1–24 fields required"))?;
  if first.keys().any(|k|k.is_empty()||k.len()>100){return Err(err("bounded nonempty field names required"));}
  for row in rows{let r=row.as_object().filter(|o|o.len()==first.len()).ok_or_else(||err("consistent original record fields required"))?;for(k,v)in r{
   if !first.contains_key(k)||!(bounded_text(v,360)||safe_number(v)||v.is_boolean()||v.is_null()){return Err(err("every record needs the same scalar fields with safely representable numbers"));}}}
  Ok(("records",rows.len()*first.len()))
 }else{
  let nodes=s["nodes"].as_array().filter(|n|!n.is_empty()&&n.len()<=36).ok_or_else(||err("expected 1–36 source nodes"))?;
  let edges=s["edges"].as_array().filter(|n|n.len()<=100).ok_or_else(||err("expected bounded original directed edges"))?;
  let mut ids=std::collections::BTreeSet::new();for n in nodes{
   let id=n["id"].as_str().filter(|id|!id.is_empty()&&id.len()<=120).ok_or_else(||err("source node ID absent"))?;
   if !bounded_text(&n["label"],160)||n["label"]==""||!ids.insert(id){return Err(err("source nodes need unique IDs and readable labels"));}
  }let mut seen=std::collections::BTreeSet::new();for e in edges{
   let a=e["from"].as_str().ok_or_else(||err("source edge needs origin"))?;let b=e["to"].as_str().ok_or_else(||err("source edge needs destination"))?;
   if !ids.contains(a)||!ids.contains(b)||!seen.insert((a,b)){return Err(err("unresolved or duplicated source relationship"));}
  }Ok(("relationships",nodes.len()*2+edges.len()*2))
 }
}
fn script_data(s:&str)->String{let mut o=String::with_capacity(s.len());for ch in s.chars(){match ch{'<'=>o.push_str("\\u003c"),'>'=>o.push_str("\\u003e"),'&'=>o.push_str("\\u0026"),'\u{2028}'=>o.push_str("\\u2028"),'\u{2029}'=>o.push_str("\\u2029"),_=>o.push(ch)}}o}
pub fn compose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{package(q,cancel,false,None,None,None)}
pub fn compose_reviewed(q:&Value,cancel:&AtomicBool)->Result<Value,String>{package(q,cancel,true,None,None,None)}
/// Only the native dialogue route supplies authenticated, scope-qualified owner decisions.
pub fn compose_author(q:&Value,cancel:&AtomicBool,reviewed:bool,author:&Value)->Result<Value,String>{package(q,cancel,reviewed,Some(author),None,None)}
/// Only the authenticated native dialogue route supplies the independent
/// original-objective obligation inventory; public direct input cannot forge it.
pub fn compose_pixel_edit(q:&Value,cancel:&AtomicBool,reviewed:bool,contract:Option<&Value>)->Result<Value,String>{package(q,cancel,reviewed,None,contract,None)}
pub fn compose_native_workflow_interface(q:&Value,cancel:&AtomicBool,reviewed:bool,projection:&Value,author:&Value)->Result<Value,String>{package(q,cancel,reviewed,Some(author),None,Some(projection))}
pub fn compose_semantic_scene(q:&Value,cancel:&AtomicBool,plan:&Value,author:&Value)->Result<Value,String>{package(q,cancel,false,Some(author),None,Some(plan))}
pub fn compose_semantic_publication(q:&Value,cancel:&AtomicBool,lineage:&Value,author:&Value)->Result<Value,String>{package(q,cancel,false,Some(author),None,Some(lineage))}
// A resource estimate for simultaneous native actor masks, contour programs
// and pairwise geometry. Capacity is derived from the current grant and can
// grow; it is not a permanent source-content or intelligence limit.
pub fn semantic_actor_capacity(memory:u64)->usize{let budget=(memory/4)as f64;let linear=1_572_864.;let pair=65_536.;(((linear*linear+4.*pair*budget).sqrt()-linear)/(2.*pair)).floor().max(0.)as usize}
fn package(q:&Value,cancel:&AtomicBool,reviewed:bool,author:Option<&Value>,contract:Option<&Value>,lineage:Option<&Value>)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: visual document".into());}
 let objective_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let objective_capacity=if q["source"]["kind"]=="editorial-publication"&&lineage.is_some_and(|l|l["schema"]=="asterion.control.semantic-publication-lineage/1"){objective_memory/1024}else{4096};let brief=q["objective"].as_str().filter(|s|!s.trim().is_empty()&&(s.len()as u64)<=objective_capacity).ok_or_else(||err("original visual objective exceeds current source grant"))?;
 let root=q["sourceRoot"].as_str().filter(|s|!s.is_empty()&&s.len()<=512).ok_or_else(||err("original source root absent"))?;
 let source=&q["source"];let (kind,cells,source_work)=if reviewed&&source["kind"]=="reviewed-image-edit"{
  let reference=&source["reference"];let pin=&reference["rasterPin"];
  if !bounded_text(&source["prose"],16_384)||source["prose"].as_str().is_none_or(|v|v.trim().is_empty())||!bounded_text(&source["title"],180)||
    reference["schema"]!="asterion.control.reviewed-image-edit-source/1"||reference["newImageRead"]!=false||reference["originalSourceModified"]!=false||
    reference["externalEffectsAuthorized"]!=false||reference["targetIdentityEstablished"]!=false||!pin["sha256"].as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))||
    !matches!(pin["algorithm"].as_str(),Some("sha256-big-endian-width-height-then-rgb"|"sha256-rgb")){return Err("E_EVIDENCE: reviewed image edit source pin or authority changed".into());}
  let edit_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if reference["actualSourceRegionGraphResourceContinuationRequired"]==true{return Err("E_RESOURCE: original source region graph retained for continuation under larger edit resource grant".into());}let evidence=reference["candidateRegions"].as_array().filter(|v|v.len()as u64<=edit_memory/2048).ok_or("E_RESOURCE: original edit target candidate region grant")?;
  let root=reference["sourceRoot"].as_str().ok_or("E_EVIDENCE: original image edit source root")?;
  for r in evidence{if r["sourceRoot"]!=root||!r["id"].as_str().is_some_and(|v|v.strip_prefix(root).is_some_and(|s|s.starts_with(':')))||r["objectIdentityEstablished"]!=false||r["sourceFactIds"].as_array().is_none_or(|v|v.is_empty()){return Err("E_EVIDENCE: reviewed edit target lineage".into());}}
  ("reviewed-image-edit",evidence.len()+source["prose"].as_str().unwrap().len()/8+1,reference["sourceScanWork"].as_u64().ok_or("E_RESOURCE: original visual edit source work")?)
 }else if reviewed{
  let interaction=source["kind"]=="reviewed-interaction-design";let artifact=source["kind"]=="reviewed-visual-artifact"||source["kind"]=="reviewed-learned-visual-artifact";let storyboard=source["kind"]=="reviewed-storyboard";let conceptual=storyboard||artifact||source["kind"]=="reviewed-conceptual-illustration"||source["kind"]=="reviewed-learned-conceptual-illustration";let learned=source["kind"]=="reviewed-learned-conceptual-illustration"||source["kind"]=="reviewed-learned-visual-artifact";
  let reference=if interaction||conceptual{&source["reference"]}else{source};
  if reference["kind"]=="reviewed-visual-design"{
   if (interaction||conceptual)&&(!bounded_text(&source["prose"],16_384)||source["prose"].as_str().is_none_or(|t|t.trim().is_empty())||!bounded_text(&source["title"],180)){return Err("E_EVIDENCE: reviewed interface objective".into());}
   if (interaction||conceptual)&&!source["sharedVisualGoalEvidence"].is_null()&&(source["sharedVisualGoalEvidence"]["sourceTruthOrObjectiveFulfillmentEstablished"]!=false||source["sharedVisualGoalEvidence"]["externalActionOrExtraCaptureAuthorized"]!=false){return Err("E_EVIDENCE: visual goal evidence authority changed".into());}
   let source=reference;
   if source["newImageRead"]!=false||source["pixelReconstructionAuthorized"]!=false||source["worldTruthEstablished"]!=false||source["originalEvidenceModified"]!=false||source["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: reviewed design lacks grounded provenance".into());}
   let roots=source["sourceRoots"].as_array().filter(|v|!v.is_empty()&&v.len()<=3).ok_or("E_EVIDENCE: reviewed design roots")?;
   let nodes=source["sourceNodes"].as_array().filter(|v|!v.is_empty()&&v.len()<=48).ok_or("E_EVIDENCE: reviewed design components")?;
   let edges=source["sourceRelations"].as_array().filter(|v|v.len()<=120).ok_or("E_EVIDENCE: reviewed design relations")?;
   let groups=source["sourceGroups"].as_array().filter(|v|!v.is_empty()&&v.len()<=12).ok_or("E_EVIDENCE: reviewed design groups")?;
   let mut ids=std::collections::BTreeSet::new();
   for n in nodes{let source_root=n["sourceRoot"].as_str().ok_or("E_EVIDENCE: component source root")?;
    let id=n["id"].as_str().filter(|v|v.strip_prefix(source_root).is_some_and(|s|s.starts_with(':'))&&ids.insert(*v)).ok_or("E_EVIDENCE: unique source component identity")?;
    if id.is_empty()||!roots.iter().any(|r|r==source_root)||n["realWorldEntityEstablished"]!=false||n["sourceFactIds"].as_array().is_none_or(|v|v.is_empty())||
     !groups.iter().any(|g|g["id"]==n["sourceGroup"]&&g["sourceRoot"]==source_root){return Err("E_EVIDENCE: component source lineage".into());}
   }
   for e in edges{if e["semanticDependencyEstablished"]!=false||e["from"].as_str().is_none_or(|v|!ids.contains(v))||e["to"].as_str().is_none_or(|v|!ids.contains(v))||e["sourceFactIds"].as_array().is_none_or(|v|v.is_empty()){return Err("E_EVIDENCE: source relation lineage".into());}}
   (if interaction{"reviewed-interaction-design"}else if storyboard{"reviewed-storyboard"}else if artifact&&learned{"reviewed-learned-visual-artifact"}else if artifact{"reviewed-visual-artifact"}else if learned{"reviewed-learned-conceptual-illustration"}else if conceptual{"reviewed-conceptual-illustration"}else{"reviewed-visual-design"},nodes.len()+edges.len(),source["sourceScanWork"].as_u64().ok_or("E_RESOURCE: original source scan work")?)
  }else{
   if source["kind"]!="reviewed-visual-argument"||source["newImageRead"]!=false||source["pixelReconstructionAuthorized"]!=false||source["projection"]["worldTruthEstablished"]!=false||source["projection"]["sourceRoot"]!=source["originalImage"]{return Err("E_EVIDENCE: reviewed source argument lacks grounded provenance".into());}
   let evidence=source["witnesses"].as_array().filter(|w|!w.is_empty()&&w.len()<=1024).ok_or("E_EVIDENCE: bounded original measurement witnesses required")?;("reviewed-visual-argument",evidence.len(),source["sourceScanWork"].as_u64().ok_or("E_RESOURCE: original source scan work")?)
  }
 }else if source["kind"]=="editorial-publication"&&lineage.is_some_and(|l|l["schema"]=="asterion.control.semantic-publication-lineage/1"){let available=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let copy=source["prose"].as_str().filter(|v|!v.trim().is_empty()&&(v.len()as u64)<=available/256).ok_or("E_RESOURCE: native publication copy exceeds current resource grant")?;if !bounded_text(&source["title"],180)||source.as_object().is_none_or(|v|v.keys().any(|k|!matches!(k.as_str(),"kind"|"title"|"prose"))){return Err("E_EVIDENCE: original semantic publication source shape changed".into());}("editorial-publication",copy.len()/8+1,0)}else{let(k,c)=validate(source)?;(k,c,0)};let script=executable(kind);let static_hash=renderer_csp_hash(script);let source_mem=resident_bytes(source)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 if kind!="editorial-publication"&&source_mem>6<<20||source_mem.saturating_mul(8).saturating_add(((script.len()+PAGE.len())*10)as u64)>memory{
  return Err("E_RESOURCE: visual source and closed document do not fit memory grant".into());}
 if kind=="abstract"&&!brief.to_ascii_lowercase().split(|c:char|!c.is_alphabetic()).any(|w|matches!(w,"abstract"|"nonfigurative"|"nonrepresentational")){return Err(err("only explicitly abstract original illustration is currently established"));}
 let mut projected_source=source.clone();if matches!(kind,"local-image-edit"|"reviewed-image-edit"){projected_source["actualNativePixelEditResourceGrant"]=json!({"actualGrantedMemoryBytes":memory,"actualRasterPixelCapacity":memory/48,"actualSourceRegionCapacity":memory/2048,"actualLocalOriginalFileByteCapacity":memory/3,"intrinsicPermanentSourceImageCeiling":false});}if let Some(author)=author.filter(|_|matches!(kind,"editorial-publication"|"editorial-design"|"interaction-design"|"reviewed-interaction-design"|"reviewed-visual-design"|"semantic-scene"|"storyboard"|"reviewed-storyboard"|"conceptual-illustration"|"reviewed-conceptual-illustration"|"learned-conceptual-illustration"|"reviewed-learned-conceptual-illustration"|"visual-artifact"|"reviewed-visual-artifact"|"learned-visual-artifact"|"reviewed-learned-visual-artifact")){
  if resident_bytes(author)?>128<<10{return Err("E_RESOURCE: owner visual decision projection exceeds admitted bounds".into());}
  projected_source["authorVisualPreferenceEvidence"]=author.clone();
  if !author["actualSourceAppearanceBasis"].is_null(){projected_source["sourceActualAppearanceBasis"]=author["actualSourceAppearanceBasis"].clone();}
  if kind=="editorial-publication"&&author["visualMechanismCompetence"]["schema"]=="asterion.control.qualified-visual-search-priority/1"&&author["visualMechanismCompetence"]["historicalContentReused"]==false&&author["visualMechanismCompetence"]["newSourceMustBeIndependentlyMeasured"]==true{projected_source["visualMechanismCompetence"]=author["visualMechanismCompetence"].clone();}
 }
 if let Some(contract)=contract.filter(|_|matches!(kind,"local-image-edit"|"reviewed-image-edit")){
  if contract["schema"]!="asterion.control.original-objective-obligation-graph/1"||contract["originalObjective"]!=source["prose"]||
   contract["generatedCandidateConsulted"]!=false||contract["actualObjectiveFulfillmentEstablished"]!=false||contract["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: edited original objective obligation inventory changed".into());}
  if resident_bytes(contract)?>256<<10{return Err("E_RESOURCE: original objective evidence contract exceeds the visual edit document bound".into());}
  projected_source["sourceObligationContract"]=contract.clone();
 }
 if let Some(plan)=lineage.filter(|_|matches!(kind,"interaction-design"|"reviewed-interaction-design")){
  let interaction_capacity=(memory/262_144).max(1);let is_state=plan["schema"]=="asterion.control.original-state-interaction-projection/1";
  let is_dataflow=plan["schema"]=="asterion.control.original-dataflow-interaction-projection/1";
  let state_valid=is_state&&plan["actualOriginalSemanticComprehensionEstablished"]==false&&plan["inferredTransitionSourceContract"].as_array().is_some_and(|v|v.len()>=2&&v.len()as u64<=interaction_capacity);
  let dataflow_valid=is_dataflow&&plan["actualOriginalSourceFilesRead"]==false&&plan["actualOriginalOutputFilesWritten"]==false&&plan["inferredTypedMultiModuleArchitecture"]["stages"].as_array().is_some_and(|v|v.len()>=2&&v.len()as u64<=interaction_capacity);
  if (!state_valid&&!dataflow_valid)||plan["originalObjective"]!=q["originalRequest"]||plan["actualGeneratedApplicationExecuted"]!=false||plan["externalEffectsAuthorized"]!=false||plan["publicationAuthorized"]!=false{return Err("E_EVIDENCE: original workflow interaction projection changed".into());}
  if resident_bytes(plan)?>memory/64{return Err("E_RESOURCE: native original interaction projection exceeds current visual document resource grant".into());}
  projected_source[if is_state{"nativeStateInterfaceProjection"}else{"nativeDataflowInterfaceProjection"}]=plan.clone();projected_source["actualNativeInteractionResourceGrant"]=json!({"actualGrantedMemoryBytes":memory,"actualLocalSearchMemoryBytes":memory/16,"actualSourceStageOrTransitionCapacity":interaction_capacity,"intrinsicPermanentWorkflowSearchCeiling":false});
 }
 if let Some(plan)=lineage.filter(|_|kind=="semantic-scene"){
  if plan["schema"]!="asterion.control.original-semantic-scene-objective/1"||plan["originalObjective"]!=source["prose"]||plan["originalSource"]!=root||plan["originalObjectiveFulfillmentEstablished"]!=false||plan["externalEffectsAuthorized"]!=false||plan["actors"].as_array().is_none_or(|v|v.is_empty()){return Err("E_EVIDENCE: original semantic scene plan changed".into());}
  if plan["actors"].as_array().is_some_and(|v|v.len()>semantic_actor_capacity(memory)){return Err("E_RESOURCE: native semantic scene exceeds current concurrent actor resource grant; original source plan retained for continuation".into());}if resident_bytes(plan)?>memory/8{return Err("E_RESOURCE: native semantic scene source plan exceeds admitted bounds".into());}projected_source["semanticScenePlan"]=plan.clone();projected_source["actualNativeSemanticActorResourceCapacity"]=json!(semantic_actor_capacity(memory));
 }
 if let Some(lineage)=lineage.filter(|_|kind=="editorial-publication"){
  if lineage["schema"]!="asterion.control.semantic-publication-lineage/1"||lineage["originalObjective"]!=brief||lineage["sourceRoot"]!=root||lineage["sourceCopy"]!=source["prose"]||lineage["actualSourceTraceVerified"]!=true||lineage["worldTruthEstablished"]!=false||lineage["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: original semantic publication lineage changed".into());}
  if resident_bytes(lineage)?>memory/64{return Err("E_RESOURCE: semantic publication lineage exceeds current document resource grant".into());}
  projected_source["semanticPublicationLineage"]=lineage.clone();projected_source["actualNativePublicationResourceGrant"]=json!({"actualGrantedMemoryBytes":memory,"actualSourceBlockCapacity":memory/16_384,"actualLocalPaintReviewBudgetBytes":memory/64,"intrinsicPermanentPageCountCeiling":false});
 }
 if matches!(kind,"semantic-scene"|"editorial-publication"|"editorial-design"|"interaction-design"|"reviewed-interaction-design"|"relationships"|"records"){if let Some(program)=unified_visual_program::compile(brief,root,source,lineage,cancel)?{let projected_bytes=serde_json::to_vec(&projected_source).map_err(|e|e.to_string())?.len();let program_bytes=serde_json::to_vec(&program).map_err(|e|e.to_string())?.len();if program_bytes<=80<<10&&projected_bytes.saturating_add(program_bytes)<175<<10{projected_source["nativeUnifiedVisualProgram"]=program;}}}
 let input=json!({"brief":brief,"source":projected_source,"originalRequest":q["originalRequest"],"originalSourceRoot":root});
 let parser_primitives=if kind=="narrative-figure"{(source["prose"].as_str().unwrap().len() as u64).saturating_mul(384)}else{0};
 if parser_primitives>q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000){return Ok(json!({"state":"suspended","blocker":{"kind":"primitive-grant","requestedPrimitiveWork":parser_primitives+((script.len()+PAGE.len()) as u64)*12},"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 let projected=if kind=="narrative-figure"{Some(json!({"brief":brief,"source":narrative::project(source,cancel)?}))}else{None};
 let serialized=serde_json::to_string(projected.as_ref().unwrap_or(&input)).map_err(|e|e.to_string())?;
 let inline_source_budget=if matches!(kind,"interaction-design"|"reviewed-interaction-design"|"semantic-scene"|"editorial-publication"|"reviewed-image-edit"|"local-image-edit"){(memory/64).min(usize::MAX as u64)as usize}else{196_608};if serialized.len()>inline_source_budget{return Err("E_RESOURCE: inline visual source exceeds current document resource budget".into());}
 let escaped=script_data(&serialized);let bytes=(PAGE.len()+script.len()+escaped.len()+128)as u64;
 let work=(128+bytes.div_ceil(32)+(cells as u64)*4).saturating_add(source_work);let primitive=bytes.saturating_mul(12).saturating_add(parser_primitives);
 if work>q["grant"]["work"].as_u64().unwrap_or(20000)||primitive>q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000){
  return Ok(json!({"state":"suspended","blocker":{"kind":"primitive-grant","requestedWorkspaceWork":work,"requestedPrimitiveWork":primitive},"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 // Split trusted framing before appending untrusted data; recursively replacing
 // token literals after inserting source data would allow a placeholder collision.
 let (head,rest)=PAGE.split_once("@@DATA@@").ok_or("E_FORMAT: original source slot")?;let (mid,tail)=rest.split_once("@@SCRIPT@@").ok_or("E_FORMAT: local static script slot")?;
 let mut html=String::with_capacity(bytes as usize);html.push_str(&head.replace("@@HASH@@",&static_hash));html.push_str(&escaped);html.push_str(mid);html.push_str(script);html.push_str(tail);
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: visual document".into());}
 let sha=asterion_store::persistence::hash(html.as_bytes());let origin=digest("control.visual.original-brief-and-source",&input)?;
 let reference=&projected_source["reference"];let manifest=json!({"schema":"asterion.control.authored-visual-source-manifest/1","sourceRoot":root,"sourceKind":kind,"originalObjective":brief,"originalInputDigest":origin,"title":source["title"],"originalProse":source["prose"],"originalRows":source["rows"],"originalSubjects":source["subjects"],"reviewedSourceRoots":reference["sourceRoots"],"reviewedSourceNodes":reference["sourceNodes"],"reviewedSourceRelations":reference["sourceRelations"],"actualDocumentSourceCreated":true,"actualVisualRenderedInThisRequest":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false});let manifest=if resident_bytes(&manifest)?<=128<<10{manifest}else{Value::Null};
 Ok(json!({"schema":"asterion.control.local-visual-document/1","state":"native-visual-document-source-created","sourceRoot":root,"originalObjective":brief,"originalInputDigest":origin,"sourceKind":kind,"sourceCells":cells,"complete":true,
 "authoredVisualSourceManifest":manifest,"generatedFiles":[{"path":"visual.html","mime":"text/html","source":html,"sha256":sha}],"workspaceWorkCharged":work,"primitiveWorkAdmission":primitive,
 "actualDocumentSourceCreated":true,"originalImageSelectionRequired":matches!(kind,"selected-illustration"|"learned-mark-sheet"|"local-image-edit"|"reviewed-image-edit"),"learnedVisualModelOrReferencesRequired":matches!(kind,"learned-conceptual-illustration"|"reviewed-learned-conceptual-illustration"|"learned-visual-artifact"|"reviewed-learned-visual-artifact"),"multiViewArtifactRequested":matches!(kind,"visual-artifact"|"reviewed-visual-artifact"|"learned-visual-artifact"|"reviewed-learned-visual-artifact"),"originalNotationSelectionRequired":matches!(kind,"apply-mark-sheet"|"notation-scene"),"originalSceneSelectionRequired":kind=="notation-scene","includedLocalProgramBytes":script.len(),"includedLocalProgramCspHash":static_hash,"renderOnExplicitLocalOpen":true,"actualVisualRenderedInThisRequest":false,"userFacingProfessionalQualityEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"originalSnapshotModified":false}))
}
fn visual_words(text:&str)->Vec<String>{text.to_ascii_lowercase().split(|c:char|!c.is_alphabetic()).filter(|s|!s.is_empty()).map(str::to_owned).collect()}
fn cell(text:&str)->Value{
 // Leading zero identifiers are not measured quantities; dates, booleans,
 // null and missing observations are not guessed to be measurements.
 let t=text.trim();if !t.is_empty(){if let Ok(n)=serde_json::from_str::<Value>(t){if n.is_number()&&safe_number(&n){return n}}}Value::String(t.to_owned())
}
fn table(text:&str)->Result<Option<Value>,String>{let lines=text.lines().map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>();if lines.len()<2{return Ok(None);}
 let sep=if lines[0].contains('|'){'|'}else if lines[0].contains('\t'){'\t'}else if lines[0].contains(','){','}else{return Ok(None);};
 fn split(line:&str,sep:char)->Result<Vec<String>,String>{let line=if sep=='|'{line.trim_matches('|')}else{line};let mut a=vec![];let mut s=String::new();let mut quoted=false;let mut closed=false;let mut it=line.chars().peekable();
  while let Some(c)=it.next(){if quoted{if c=='"'{if it.peek()==Some(&'"'){s.push('"');it.next();}else{quoted=false;closed=true;}}else{s.push(c);}continue;}
   if c==sep{a.push(s.trim().to_owned());s.clear();closed=false;}else if c=='"'&&s.trim().is_empty()&&!closed{quoted=true;s.clear();}else if (closed&&!c.is_whitespace())||c=='"'{return Err(err("ambiguous quoted table cell"));}else{s.push(c);}}
  if quoted{return Err(err("a quoted table field must end on the same line"));}a.push(s.trim().to_owned());Ok(a)}
 let cols=split(lines[0],sep)?;if cols.len()<2||cols.len()>24||cols.iter().any(|c|c.is_empty())||cols.iter().collect::<std::collections::BTreeSet<_>>().len()!=cols.len(){return Err(err("distinct nonempty table header cells required"));}
 let mut records=vec![];for (i,line)in lines.iter().skip(1).enumerate(){let v=split(line,sep)?;if i==0&&sep=='|'&&v.len()==cols.len()&&v.iter().all(|c|{let s=c.trim_matches(':');s.len()>=3&&s.bytes().all(|b|b==b'-')}){continue;}
  if v.len()!=cols.len(){return Err(err("mismatched columns in original table"));}records.push(Value::Object(cols.iter().zip(v.iter()).map(|(k,v)|(k.clone(),cell(v))).collect()));}
 Ok(Some(json!({"rows":records})))
}
/// A local pixel edit needs an explicit image-edit act and a selected original
/// raster. Native packaging does not read or overwrite the user's image.
pub fn pixel_edit_from_utterance(text:&str,reviewed_available:bool)->Result<Option<(String,Value)>,String>{
 let stripped=text.trim();if stripped.is_empty()||stripped.len()>16_384{return Ok(None);}
 let words=visual_words(stripped);let source_appearance_intent=words.iter().any(|w|matches!(w.as_str(),"prominent"|"salient"|"brightness"|"lightness"|"pigment"|"appearance"|"contrast"|"saturation"|"brighter"|"darker"|"emphasize"|"emphasise"|"highlight"|"deemphasize"|"deemphasise"))&&words.iter().take(3).any(|w|matches!(w.as_str(),"make"|"match"|"increase"|"decrease"|"reduce"|"raise"|"lower"|"emphasize"|"emphasise"|"highlight"|"deemphasize"|"deemphasise"));let act=source_appearance_intent||words.iter().take(3).any(|w|matches!(w.as_str(),"edit"|"retouch"|"recolor"|"recolour"|"remove"|"erase"|"move"|"duplicate"|"rotate"|"resize"|"crop"|"blur"|"replace"|"transform"));
 let image=words.iter().any(|w|matches!(w.as_str(),"image"|"photo"|"photograph"|"picture"|"screenshot"|"raster"|"pixels"));
 if !act||!image&&!reviewed_available{return Ok(None);}
 // Do not turn a software feature implementation into a local image edit.
 if words.iter().take(5).any(|w|matches!(w.as_str(),"implement"|"build"|"develop"|"application"|"repository")){return Ok(None);}
 let lead=stripped.split_once([':', '\n']).map(|(a,_)|a).unwrap_or(stripped);
 let brief=if lead.len()<=4096{lead}else{"Original local image edit"};
 let v=json!({"kind":"local-image-edit","title":"Original local image edit","prose":text});validate(&v)?;Ok(Some((brief.to_owned(),v)))
}
/// A genuine temporal visual authoring objective is kept separate from a
/// static multi-view projection, and preserves every original scene clause.
pub fn storyboard_from_utterance(text:&str)->Result<Option<(String,Value)>,String>{
 let stripped=text.trim();if stripped.is_empty()||stripped.len()>16_384{return Ok(None);}
 let Some((lead,body))=stripped.split_once([':', '\n'])else{return Ok(None)};let lead=lead.trim();let body=body.trim();let words=visual_words(lead);let low=lead.to_lowercase();
 let requested=words.iter().take(5).any(|w|matches!(w.as_str(),"design"|"invent"|"create"|"compose"|"draw"|"illustrate"|"make"|"visualize"|"visualise"));
 let temporal=words.iter().any(|w|matches!(w.as_str(),"storyboard"|"storyboards"))||low.contains("visual narrative")||low.contains("visual sequence")||low.contains("illustrated sequence");
 if !requested||!temporal||lead.len()>4096||body.is_empty(){return Ok(None);}
 let title=lead.split('"').nth(1).filter(|v|!v.trim().is_empty()&&v.len()<=180).unwrap_or("Original visual storyboard");let v=json!({"kind":"storyboard","title":title,"prose":body});validate(&v)?;Ok(Some((lead.to_owned(),v)))
}
/// A novel symbolic illustration can invent geometry from an original
/// concept and relational objective instead of requiring named primitives.
pub fn conceptual_from_utterance(text:&str)->Result<Option<(String,Value)>,String>{
 let stripped=text.trim();if stripped.is_empty()||stripped.len()>16_384{return Ok(None);}
 let (lead,body)=stripped.split_once([':', '\n']).map(|(a,b)|(a.trim(),b.trim())).unwrap_or((stripped,stripped));
 let words=visual_words(lead);let requests=words.iter().take(3).any(|w|matches!(w.as_str(),"design"|"invent"|"create"|"compose"|"draw"|"illustrate"|"make"|"visualize"|"visualise"));
 let learned=words.iter().any(|w|matches!(w.as_str(),"learned"|"learn"|"induced"|"vocabulary"))&&words.iter().any(|w|matches!(w.as_str(),"style"|"reference"|"references"|"glyphs"|"vocabulary"|"operators"|"forms"));
 let low=lead.to_lowercase();let artifact=low.contains("multi-view")||low.contains("multi view")||low.contains("multi-page")||low.contains("multiple views")||low.contains("visual artifact")||low.contains("visual atlas")||low.contains("illustration set");
 let kind=(artifact||learned||words.iter().any(|w|matches!(w.as_str(),"conceptual"|"symbolic"|"metaphor"|"diagrammatic")))&&words.iter().any(|w|matches!(w.as_str(),"illustration"|"composition"|"artwork"|"visual"|"art"|"metaphor"|"artifact"|"atlas"));
 if !requests||!kind||lead.len()>4096||body.is_empty(){return Ok(None);}
 let title=lead.split('"').nth(1).filter(|v|!v.trim().is_empty()&&v.len()<=180).unwrap_or("Original conceptual composition");
 let value=json!({"kind":if artifact&&learned{"learned-visual-artifact"}else if artifact{"visual-artifact"}else if learned{"learned-conceptual-illustration"}else{"conceptual-illustration"},"title":title,"prose":body});validate(&value)?;Ok(Some((lead.to_owned(),value)))
}
/// Recognize a visual/interaction design objective, not a request for a
/// deployed native application. The local prototype cannot create external effects.
pub fn interface_from_utterance(text:&str)->Result<Option<(String,Value)>,String>{
 let stripped=text.trim();if stripped.is_empty()||stripped.len()>16_384{return Ok(None);}
 let (lead,body)=stripped.split_once([':', '\n']).map(|(a,b)|(a.trim(),b.trim())).unwrap_or((stripped,stripped));
 let words=visual_words(lead);let requests=words.iter().take(3).any(|w|matches!(w.as_str(),"design"|"redesign"|"create"|"make"|"compose"|"prototype"|"plan"));
 let interface=words.iter().any(|w|matches!(w.as_str(),"interface"|"prototype"|"ux"|"screen"|"screens"))
  &&words.iter().any(|w|matches!(w.as_str(),"interactive"|"interface"|"prototype"|"ux"|"design"|"redesign"|"navigation"));
 if !requests||!interface||lead.len()>4096||body.is_empty(){return Ok(None);}
 let title=lead.split('"').nth(1).filter(|v|!v.trim().is_empty()&&v.len()<=180).unwrap_or("Local interaction design");
 let v=json!({"kind":"interaction-design","title":title,"prose":body});validate(&v)?;Ok(Some((lead.to_owned(),v)))
}
/// Explicit owner imperative plus actual inline data, or an explicitly
/// abstract brief. Does not read arbitrary attachments, paths, or websites.
pub fn from_utterance(text:&str)->Result<Option<(String,Value)>,String>{
 if text.len()>220_000{return Ok(None);}
 let stripped=text.trim();
 if let Some((brief,data))=stripped.split_once('\n'){
  let low=brief.to_ascii_lowercase();let words=visual_words(brief);
  if brief.len()<=1024&&(low.contains("visual notation")||low.contains("visual encoding"))&&words.iter().any(|w|matches!(w.as_str(),"scene"|"composition"))&&matches!(words.first().map(String::as_str),Some("recompose"|"recreate"|"adapt"|"compose")){
   let t=table(data)?.ok_or_else(||err("include original source and target records for each named role"))?;let title=brief.split('"').nth(1).filter(|s|!s.trim().is_empty()&&s.len()<=180).unwrap_or("A recomposed visual scene");
   let mut src=json!({"kind":"notation-scene","title":title,"rows":t["rows"]});
   if let Some((_,tail))=low.split_once("sha256 "){let hex=tail.trim_start().split(|c:char|!c.is_ascii_hexdigit()).next().unwrap_or("");src["expectedDigest"]=json!(hex);}
   validate(&src)?;return Ok(Some((brief.to_owned(),src)));
  }
  if brief.len()<=1024&&(low.contains("visual notation")||low.contains("visual encoding"))&&matches!(words.first().map(String::as_str),Some("apply"|"reuse"|"use"))&&words.iter().any(|w|matches!(w.as_str(),"saved"|"exported"|"learned"))&&words.iter().any(|w|matches!(w.as_str(),"records"|"rows"|"data")){
   let t=table(data)?.ok_or_else(||err("include an original table of new data rows"))?;let mut src=json!({"kind":"apply-mark-sheet","title":"Applying a learned notation","rows":t["rows"]});
   if let Some((_,tail))=low.split_once("sha256 "){let hex=tail.trim_start().split(|c:char|!c.is_ascii_hexdigit()).next().unwrap_or("");src["expectedDigest"]=json!(hex);}
   validate(&src)?;return Ok(Some((brief.to_owned(),src)));
  }
  if brief.len()<=1024&&(low.contains("visual notation")||low.contains("visual encoding"))&&matches!(words.first().map(String::as_str),Some("learn"|"infer"|"derive"))&&words.iter().any(|w|matches!(w.as_str(),"reference"|"references"|"examples"|"glyphs"))&&words.iter().any(|w|matches!(w.as_str(),"draw"|"render"|"construct"|"generate")){
   let t=table(data)?.ok_or_else(||err("please include an original table with a reference column; ? marks a new record"))?;
   let title=brief.split('"').nth(1).filter(|s|!s.trim().is_empty()&&s.len()<=180).unwrap_or("A notation from examples");
   let s=json!({"kind":"learned-mark-sheet","title":title,"rows":t["rows"]});validate(&s)?;return Ok(Some((brief.to_owned(),s)));
  }
 }
 if let Some((lead,body))=stripped.split_once([':', '\n']){
  let words=visual_words(lead);let low=lead.to_ascii_lowercase();
  let requests=matches!(words.first().map(String::as_str),Some("create"|"draw"|"design"|"compose"|"make"|"construct"|"lay"|"format"));
  let publication=words.iter().any(|w|matches!(w.as_str(),"booklet"|"publication"|"handbook"|"manual"|"presentation"|"deck"|"report"|"document"|"guide"))&&(words.iter().any(|w|matches!(w.as_str(),"layout"|"editorial"|"pages"|"page"|"print"|"presentation"|"deck"|"booklet"|"publication"|"handbook"))||low.contains("multi-page"));
  if requests&&publication&&lead.len()<=1024&&!body.trim().is_empty()&&!body.trim().starts_with(['[','{']){
    let title=lead.split('"').nth(1).filter(|s|!s.trim().is_empty()&&s.len()<=180).unwrap_or("");
    let src=json!({"kind":"editorial-publication","title":title,"prose":body.trim()});validate(&src)?;return Ok(Some((lead.to_owned(),src)));
  }
  let editorial=words.iter().any(|w|matches!(w.as_str(),"poster"|"brochure"|"flyer"|"infographic"|"editorial"|"typographic"|"leaflet"|"handout"))
   &&(words.iter().any(|w|matches!(w.as_str(),"copy"|"typography"|"hierarchy"|"text"|"readability"|"layout"))||low.contains("editorial")||low.contains("typographic"));
  if requests&&editorial&&lead.len()<=1024&&!body.trim().is_empty()&&!body.trim().starts_with(['[','{']){
    let title=lead.split('"').nth(1).filter(|s|!s.trim().is_empty()&&s.len()<=180).unwrap_or("");
    let src=json!({"kind":"editorial-design","title":title,"prose":body.trim()});validate(&src)?;return Ok(Some((lead.to_owned(),src)));
  }
 }
 if let Some((lead,body))=stripped.split_once([':', '\n']){
  let words=visual_words(lead);let low=lead.to_ascii_lowercase();
  if lead.len()<=1024&&(low.contains("geometric illustration")||low.contains("constructive illustration")||low.contains("geometric composition"))&&matches!(words.first().map(String::as_str),Some("create"|"draw"|"design"|"compose"|"make"|"construct"))&&!body.trim().is_empty(){
   let title=lead.split('"').nth(1).filter(|s|!s.trim().is_empty()&&s.len()<=180).unwrap_or("Original constructed geometry");let src=json!({"kind":"constructive-illustration","title":title,"prose":body.trim()});validate(&src)?;return Ok(Some((lead.to_owned(),src)));
  }
 }
 if let Some((lead,body))=stripped.split_once([':', '\n']){
  let words=visual_words(lead);let b=body.trim();let mut it=words.iter().map(String::as_str);
  let mut first=it.next();if first==Some("please"){first=it.next();}if matches!(first,Some("can"|"could"))&&it.next()==Some("you"){first=it.next();}
  if lead.len()<=1024&&matches!(first,Some("create"|"draw"|"make"|"design"|"visualize"|"visualise"|"diagram"|"illustrate"))&&words.iter().any(|w|matches!(w.as_str(),"sequence"|"handoff"|"process"|"interaction"|"workflow"|"swimlane"))&&words.iter().any(|w|matches!(w.as_str(),"diagram"|"map"|"figure"|"chart"))&&!b.is_empty()&&!b.starts_with(['[','{']){
    let title=lead.split('"').nth(1).filter(|s|!s.trim().is_empty()&&s.len()<=180).unwrap_or("Handoffs & decisions");let source=json!({"kind":"narrative-figure","title":title,"prose":b});validate(&source)?;return Ok(Some((lead.to_owned(),source)));
  }
 }
 if let Some((lead,body))=stripped.split_once([':', '\n']){let words=visual_words(lead);let body=body.trim();let relation_intent=words.iter().any(|v|matches!(v.as_str(),"relationship"|"relationships"|"dependency"|"dependencies"|"network"|"connection"|"connections"|"relational"));let visual=words.iter().any(|v|matches!(v.as_str(),"diagram"|"map"|"graph"|"visualize"|"visualise"));let act=words.iter().take(5).any(|v|matches!(v.as_str(),"create"|"draw"|"make"|"design"|"visualize"|"visualise"|"compose"));if act&&relation_intent&&visual&&lead.len()<=1024&&!body.is_empty()&&!body.starts_with(['[','{']){let source=json!({"kind":"relationship-prose","title":"Original relationship map","prose":body});validate(&source)?;return Ok(Some((lead.to_owned(),source)));}}
 let at=stripped.char_indices().find(|(_,c)|matches!(c,'['|'{'|'\n')).map(|(i,_)|i).unwrap_or(stripped.len());let brief=stripped[..at].trim().trim_end_matches(':').trim();
 if brief.is_empty()||brief.len()>4096{return Ok(None);}let words=visual_words(brief);let mut iter=words.iter().map(String::as_str).peekable();if iter.peek()==Some(&"please"){iter.next();}if iter.peek()==Some(&"can")||iter.peek()==Some(&"could"){iter.next();if iter.next()!=Some("you"){return Ok(None);}}if iter.peek()==Some(&"please"){iter.next();}
 if !iter.next().is_some_and(|v|matches!(v,"make"|"draw"|"compose"|"illustrate"|"visualize"|"visualise"|"render"|"design"|"plot"|"create"|"chart")){return Ok(None);}
 let has=|ws:&[&str]|words.iter().any(|w|ws.contains(&w.as_str()));if !has(&["chart","graph","diagram","figure","illustration","poster","visual","art","artwork","cover","visualize","visualise","plot"]){return Ok(None);}
 let source=stripped[at..].trim();if source.is_empty(){
  let lower=brief.to_ascii_lowercase();let marker=["using my original images ","using the selected images ","using my selected images ","using original images named ","using my images named "].iter().filter_map(|m|lower.find(m).map(|p|p+m.len())).min();
  if let Some(start)=marker{let names_part=brief[start..].split(['.',';','\n']).next().unwrap_or("");let chunks=names_part.split('"').collect::<Vec<_>>();if chunks.len()<3||chunks.len()%2==0{return Err(err("list each image you will select in double quotes"));}
   let names=chunks.iter().skip(1).step_by(2).map(|n|n.trim()).collect::<Vec<_>>();let source=json!({"kind":"selected-illustration","subjects":names});validate(&source)?;return Ok(Some((brief.to_owned(),source)));}
 }if source.is_empty()&&has(&["abstract","nonfigurative","nonrepresentational"]){let mut source=json!({"kind":"abstract-illustration"});
  if let Some(i)=brief.to_ascii_lowercase().find("titled \"").or_else(||brief.to_ascii_lowercase().find("called \"")){if let Some((_,tail))=brief[i..].split_once('"'){if let Some((t,_))=tail.split_once('"'){if !t.is_empty(){source["title"]=json!(t);}}}}
  return Ok(Some((brief.to_owned(),source)));}
 let data=if source.starts_with('{')||source.starts_with('['){let v:Value=serde_json::from_str(source).map_err(|_|err("the inline source JSON was incomplete"))?;Some(if v.is_array(){json!({"rows":v})}else{v})}else{table(source)?};
 Ok(data.map(|source|(brief.to_owned(),source)))
}

#[cfg(test)]mod preview_admission_tests{
 use super::*;
 #[test]fn current_renderer_hash_and_inert_data_are_bound_to_actual_native_document(){
  let c=AtomicBool::new(false);let root="utterance:".to_owned()+&"a".repeat(64);let q=json!({"objective":"Create an abstract illustration","sourceRoot":root,"originalRequest":"Create an abstract illustration","source":{"kind":"abstract-illustration","title":"Original </script><script> data, not executable"},"grant":{"memoryBytes":134217728,"work":10000000,"primitiveWork":100000000}});let candidate=compose(&q,&c).unwrap();let f=&candidate["generatedFiles"][0];let source=f["source"].as_str().unwrap();let expected=f["sha256"].clone();let receipt=verify_preview(&json!({"candidate":candidate,"expectedSourceSha256":expected}),&c).unwrap();assert_eq!(receipt["actualFixedRendererAndPageFramingVerified"],true);assert_eq!(receipt["actualOriginalInputDigestRechecked"],true);assert_eq!(receipt["actualRenderedAppearanceEstablished"],false);assert!(source.contains("\\u003c/script\\u003e"));
  let mut changed=candidate.clone();let bad=source.replace("</script></body>",";alert(1)</script></body>");let sha=asterion_store::persistence::hash(bad.as_bytes());changed["generatedFiles"][0]["source"]=json!(bad);changed["generatedFiles"][0]["sha256"]=json!(sha);assert!(verify_preview(&json!({"candidate":changed,"expectedSourceSha256":sha}),&c).is_err());
 }
}
