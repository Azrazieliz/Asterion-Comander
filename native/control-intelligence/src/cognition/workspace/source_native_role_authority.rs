//! A semantic role candidate need not be a class candidate. Original source
//! text readings and independently corroborated represented-role references
//! have their own predicate kinds. A lexical concept hierarchy or graph
//! attachment cannot convert an observed glyph into an object instance.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum ReferenceKind{PrintedText,ProjectedRole}
pub(super) fn reference_kind(authority:&str)->Option<ReferenceKind>{
 if authority=="conditional-native-original-source-lexical-glyph-reading"||authority.contains("ocr-hypothesis")||authority.contains("visual-text-recognition-hypothesis")||authority.contains("serialized-source-text")||authority.contains("document-text-geometry")||authority=="attributed-original-document-text"{return Some(ReferenceKind::PrintedText);}
 if matches!(authority,"conditional-native-independent-structural-glyph-role-reference"|"conditional-source-symbol-attachment-role"|"conditional-original-text-and-structural-region-association"|"conditionally-source-disjoint-validated-structural-role"){return Some(ReferenceKind::ProjectedRole);}None
}
pub(super) fn reference_predicate(authority:&str)->Option<&'static str>{match reference_kind(authority)?{ReferenceKind::PrintedText=>Some("source_text_reading"),ReferenceKind::ProjectedRole=>Some("source_role_label")}}
