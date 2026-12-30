//! Separate an original text occurrence, a reference/label, and a
//! conditional model class role. Original document prose is statement or
//! attribution evidence, never a visual object class merely because it was
//! admitted into the same multimodal scene.
use super::*;
fn name_extent(text:&str)->bool{let t=text.trim();!t.is_empty()&&t.chars().count()<=160&&!t.contains(['\n','\r'])&&!t.split_whitespace().collect::<Vec<_>>().windows(3).any(|w|w[0].ends_with(['.','!','?'])&&w[1].chars().next().is_some_and(char::is_uppercase))}
fn structured_label(kind:&str,attrs:&[Value])->bool{
 kind.contains("role-mention")||kind.contains("label-region")||kind.contains("label-anchor")||kind.contains("table-header")||kind.contains("table-cell-text")||kind.contains("axis-tick")||kind.contains("legend")||kind.contains("vector-text")||kind.contains("svg-text")||kind.contains("heading")||attrs.iter().any(|a|matches!(a["actualSourceTextHierarchyRole"].as_str(),Some("heading"))||a["actualNormalizedTextAnchor"].is_array())
}
fn prose(kind:&str,attrs:&[Value])->bool{kind.contains("prose-span")||kind.contains("prose-property-value")||kind.contains("document-text-block")||attrs.iter().any(|a|a["actualSelectedProseSourceNotVisualGeometry"]==true)&&!kind.contains("role-mention")}
fn model_role(authority:&str)->bool{authority.contains("class-hypothesis")||authority.contains("crop-conditional-phrase")||authority.contains("conditional-phrase-hypothesis")||authority.contains("enrolled-class")||authority.contains("owner-attributed")||authority.contains("qualified-structural-association")||authority.contains("learned-original-source-role")}
/// A label printed inside an observed closed document frame is an exact
/// source role name, not a document-prose proposition or physical identity.
fn document_frame_label(attrs:&[Value],text:&str)->bool{
 attrs.iter().any(|a|{
  let n=&a["actualOriginalFramedNodeWitness"];let Some(frame)=n["originalPixelBounds"].as_array().filter(|v|v.len()==4)else{return false;};let bounds=frame.iter().filter_map(Value::as_f64).collect::<Vec<_>>();if bounds.len()!=4||bounds.iter().any(|v|!v.is_finite())||bounds[0]>=bounds[2]||bounds[1]>=bounds[3]||n["nodeId"].as_u64().is_none(){return false;}
  let Some(labels)=n["sourceTextLayerLabels"].as_array().filter(|v|!v.is_empty())else{return false;};let mut forms=Vec::new();
  for l in labels{let Some(label)=l["exactText"].as_str()else{return false;};let Some(b)=l["originalPixelBounds"].as_array().filter(|v|v.len()==4)else{return false;};let v=b.iter().filter_map(Value::as_f64).collect::<Vec<_>>();
   if v.len()!=4||v.iter().any(|x|!x.is_finite())||v[0]<bounds[0]||v[1]<bounds[1]||v[2]>bounds[2]||v[3]>bounds[3]||v[0]>=v[2]||v[1]>=v[3]||l["originalTextLineIndex"].as_u64().is_none(){return false;}forms.push(label);
  }forms.join(" ")==text
 })
}
fn can_name(kind:&str,attrs:&[Value],text:&str,authority:&str)->bool{
 if !name_extent(text)||authority.contains("user")||authority.contains("objective")||authority.contains("prior-memory"){return false;}if prose(kind,attrs)&&!structured_label(kind,attrs){return false;}if kind.contains("prose-property-value"){return false;}
 if kind=="actual-original-document-framed-region-and-text"&&authority=="attributed-original-document-text"{return document_frame_label(attrs,text);}
 if authority=="conditional-native-independent-structural-glyph-role-reference"{return attrs.iter().any(|a|a["actualConditionalSourceRoleReferenceNotPhysicalClass"]==true&&a["actualNativeIndependentStructuralGlyphRoleEvidence"]["actualConditionalOriginalPixelRoleText"]==text);}
 if model_role(authority){return !prose(kind,attrs);}
 if authority.contains("serialized-source-text")||authority.contains("document-text")||authority.contains("ocr-hypothesis")||authority.contains("glyph"){let actual_structured=structured_label(kind,attrs);if actual_structured{return true;}if kind.contains("pixel-diagram-label")||kind.contains("original-pixel-glyph-region"){return true;}return false;}
 // Nonsemantic scene bookkeeping cues must never become object labels.
 false
}
pub(super) fn cue_can_name(o:&Occurrence,c:&Cue)->bool{can_name(&o.observation_kind,&o.source_attributes,&c.text,&c.authority)&&!c.source_facts.is_empty()}
pub(super) fn cue_can_create_class_role(o:&Occurrence,c:&Cue)->bool{cue_can_name(o,c)&&model_role(&c.authority)&&!o.observation_kind.contains("prose-role-mention")&&!prose(&o.observation_kind,&o.source_attributes)}
pub(super) fn json_cue_can_name(o:&Value,c:&Value)->bool{let Some(text)=c["text"].as_str()else{return false;};let Some(a)=c["authority"].as_str()else{return false;};let attrs=o["sourceAttributes"].as_array().map(Vec::as_slice).unwrap_or(&[]);c["sourceFacts"].as_array().is_some_and(|x|!x.is_empty())&&can_name(o["observationKind"].as_str().unwrap_or(""),attrs,text,a)}
pub(super) fn json_source_prose_content(o:&Value)->bool{prose(o["observationKind"].as_str().unwrap_or(""),o["sourceAttributes"].as_array().map(Vec::as_slice).unwrap_or(&[]))}

pub(super) fn original_prose_content(o:&Occurrence)->bool{prose(&o.observation_kind,&o.source_attributes)}
