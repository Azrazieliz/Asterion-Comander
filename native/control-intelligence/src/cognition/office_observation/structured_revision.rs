//! Exact owner-addressed ordinary cell/shape revisions and reopened model
//! verification shared by the actual OOXML writer. No formula evaluation,
//! implicit target matching or replacement of rich/field-based content.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::AtomicBool;
use super::{fail,hash,stop,xml};
fn key(cell:bool,group:&Value,item:&Value)->Result<(String,String),String>{
 let (a,b)=if cell{("name","address")}else{("slideId","shapeId")};
 Ok((group[a].as_str().ok_or_else(||fail("original group identity"))?.to_owned(),item[b].as_str().ok_or_else(||fail("original member identity"))?.to_owned()))
}
fn edit_key(cell:bool,item:&Value)->Result<(String,String),String>{
 let (a,b)=if cell{("sheet","cell")}else{("slideId","shapeId")};
 Ok((item[a].as_str().ok_or_else(||fail("exact selected original group"))?.to_owned(),item[b].as_str().ok_or_else(||fail("exact selected member"))?.to_owned()))
}
fn scalar_kind(value:&Value)->Option<&'static str>{if value.is_null(){Some("blank")}else if value.is_boolean(){Some("boolean")}else if value.is_number(){Some("number")}else if value.is_string(){Some("text")}else{None}}
fn admitted_scalar(value:&Value)->bool{match scalar_kind(value){
 Some("number")=>value.to_string().chars().filter(|c|c.is_ascii_digit()).count()<=15,
 Some("text")=>value.as_str().is_some_and(|s|xml::escape(s).is_ok()),
 Some(_)=>true,None=>false}}
pub(super) fn explicit_plan(q:&Value,model:&Value,edits:&[Value])->Result<Value,String>{
 let cell=model["kind"]=="spreadsheet";if !cell&&model["kind"]!="presentation"{return Err(fail("ordinary structured Office model required"));}
 let objective=q["objective"].as_str().filter(|v|!v.trim().is_empty()).ok_or_else(||fail("original owner edit objective"))?;
 if edits.is_empty()||edits.len()>256{return Err(fail("exact reviewed structured edit extent"));}
 let mut exact=vec![];let mut witnesses=vec![];let mut seen=BTreeSet::new();
 for edit in edits{
  let id=edit_key(cell,edit)?;if !seen.insert(id.clone()){return Err(fail("duplicate selected structured target"));}
  let group=model[if cell{"worksheets"}else{"slides"}].as_array().into_iter().flatten().find(|row|row[if cell{"name"}else{"slideId"}]==id.0).ok_or_else(||fail("exact original group absent"))?;
  if group["partSha256"]!=edit["originalPartSha256"]{return Err(fail("exact original editable XML part changed"));}
  let row=group[if cell{"cells"}else{"shapes"}].as_array().into_iter().flatten().find(|row|row[if cell{"address"}else{"shapeId"}]==id.1).ok_or_else(||fail("exact original target absent"))?;
  if cell{
   let replacement=edit.get("replacement").ok_or_else(||fail("typed replacement required"))?;
   if edit.as_object().is_none_or(|m|m.len()!=6)||row["isolatedScalarCellEditable"]!=true||!row["formula"].is_null()||row["value"]!=edit["expectedValue"]||row["kind"]!=edit["expectedKind"]||row["value"]==*replacement&&scalar_kind(replacement)==row["kind"].as_str()||!admitted_scalar(replacement){return Err(fail("exact editable scalar/value/kind or replacement changed"));}
  }else{
   let replacement=edit["replacementText"].as_str().filter(|v|!v.is_empty()).ok_or_else(||fail("replacement text required"))?;
   if edit.as_object().is_none_or(|m|m.len()!=5)||row["isolatedSingleTextRunEditable"]!=true||row["text"]!=edit["expectedText"]||row["text"]==replacement||replacement.chars().any(|c|matches!(c,'\n'|'\r'|'\t'))||xml::escape(replacement).is_err(){return Err(fail("exact editable shape/value or replacement changed"));}
  }
  exact.push(edit.clone());witnesses.push(json!({"actualOriginalPart":group["part"],"actualOriginalPartSha256":group["partSha256"],"actualOriginalMember":row,"sourceRoleInference":"explicit-owner-selected-original-address"}));
 }
 let body=json!({"sourceRoot":q["sourceRoot"],"originalSha256":q["sha256"],"mime":q["mime"],"originalObjective":objective,"edits":exact,"selectionEvidence":witnesses,"unresolvedObjectives":[]});
 let digest=hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?);
 Ok(json!({"schema":"asterion.control.office-owner-review-plan/1","state":"review-required","body":body,"planSha256":digest,"ownerReviewRequired":true,"originalSourceModified":false,"candidateProduced":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
/// Preserve every affixed cell attribute except its intrinsic scalar type.
pub(super) fn cell_markup(tag:&str,attrs:&BTreeMap<String,String>,replacement:&Value)->Result<String,String>{
 if !admitted_scalar(replacement){return Err(fail("typed scalar cell replacement required"));}
 let mut attributes=String::new();for(k,v)in attrs{if k=="t"{continue;}attributes.push_str(&format!(" {k}=\"{}\"",xml::escape(v)?));}
 let prefix=tag.split_once(':').map(|(p,_)|format!("{p}:")).unwrap_or_default();
 let markup=if replacement.is_null(){format!("<{tag}{attributes}/>")}else if let Some(b)=replacement.as_bool(){format!("<{tag}{attributes} t=\"b\"><{prefix}v>{}</{prefix}v></{tag}>",u8::from(b))}
 else if let Some(n)=replacement.as_number(){format!("<{tag}{attributes} t=\"n\"><{prefix}v>{n}</{prefix}v></{tag}>")}else if let Some(text)=replacement.as_str(){format!("<{tag}{attributes} t=\"inlineStr\"><{prefix}is><{prefix}t xml:space=\"preserve\">{}</{prefix}t></{prefix}is></{tag}>",xml::escape(text)?.replace('\r',"&#13;"))}else{return Err(fail("typed scalar cell replacement required"));};Ok(markup)
}
pub(super) fn rewrite(original:&str,mut replacements:Vec<(usize,usize,String)>,cancel:&AtomicBool)->Result<String,String>{
 replacements.sort_by_key(|r|r.0);let mut output=String::new();let mut at=0;
 for(start,end,replacement)in replacements{stop(cancel)?;if start<at||end<start||end>original.len()||!original.is_char_boundary(start)||!original.is_char_boundary(end){return Err(fail("overlapping or invalid exact XML revision"));}output.push_str(&original[at..start]);output.push_str(&replacement);at=end;}output.push_str(&original[at..]);Ok(output)
}
/// The exact bytes of untouched package members are separately reopened by
/// the shared package writer. Here verify every independently parsed member
/// identity/value (including every formula untouched) and selected changes.
pub(super) fn verify(before:&Value,after:&Value,edits:&[Value],cancel:&AtomicBool)->Result<Value,String>{
 let cell=before["kind"]=="spreadsheet";if before["kind"]!=after["kind"]{return Err(fail("candidate Office model kind changed"));}
 let groups=if cell{"worksheets"}else{"slides"};let members=if cell{"cells"}else{"shapes"};
 let old=before[groups].as_array().ok_or_else(||fail("original member groups"))?;let new=after[groups].as_array().ok_or_else(||fail("candidate member groups"))?;
 if old.len()!=new.len(){return Err(fail("candidate group count changed"));}
 let chosen=edits.iter().map(|edit|Ok((edit_key(cell,edit)?,edit))).collect::<Result<BTreeMap<_,_>,String>>()?;
 if chosen.len()!=edits.len(){return Err(fail("duplicate candidate target"));}
 let mut verified=vec![];let mut formulas=0usize;
 for (a,b) in old.iter().zip(new){stop(cancel)?;if a["part"]!=b["part"]||a[if cell{"name"}else{"slideId"}]!=b[if cell{"name"}else{"slideId"}]{return Err(fail("candidate original group identity changed"));}
  let x=a[members].as_array().ok_or_else(||fail("original member inventory"))?;let y=b[members].as_array().ok_or_else(||fail("candidate member inventory"))?;
  if x.len()!=y.len(){return Err(fail("candidate original member count changed"));}
  for (p,q) in x.iter().zip(y){stop(cancel)?;let id=key(cell,a,p)?;if key(cell,b,q)?!=id{return Err(fail("candidate member identity changed"));}
   if cell&&!p["formula"].is_null(){formulas+=1;}
   if let Some(edit)=chosen.get(&id){
    if cell{
     let wanted=&edit["replacement"];if !p["formula"].is_null()||!q["formula"].is_null()||q["style"]!=p["style"]||q["value"]!=*wanted||q["kind"].as_str()!=scalar_kind(wanted){return Err(fail("candidate selected scalar replacement was not reopened exactly"));}
     verified.push(json!({"sheet":id.0,"cell":id.1,"beforeValue":p["value"],"beforeKind":p["kind"],"afterValue":q["value"],"afterKind":q["kind"],"originalStylePreserved":true}));
    }else{
     if q["text"]!=edit["replacementText"]||q["name"]!=p["name"]||q["geometryEmu"]!=p["geometryEmu"]||q["textRuns"]!=p["textRuns"]{return Err(fail("candidate selected shape replacement was not reopened exactly"));}
     verified.push(json!({"slideId":id.0,"shapeId":id.1,"beforeText":p["text"],"afterText":q["text"],"originalShapeGeometryPreserved":true}));
    }
   }else if p!=q{return Err(fail("unselected original cell or shape model changed"));}
  }
 }
 if verified.len()!=edits.len(){return Err(fail("not every selected original candidate member was reopened"));}
 Ok(json!({"actualVerifiedStructuredEdits":verified,"actualOriginalFormulaCellCount":formulas,"allUnselectedStructuredMembersPreserved":true,"formulaCachesRecomputed":false}))
}
