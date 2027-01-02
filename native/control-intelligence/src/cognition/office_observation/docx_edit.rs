//! Exact owner-selected DOCX text-run editing over original OOXML parts.
//! This is an editable document operation, not an inferred natural-language
//! revision or a reconstructed document. Untouched members retain exact bytes.
use super::*;
const W:&str="http://schemas.openxmlformats.org/wordprocessingml/2006/main";
fn named(t:&Tree,i:usize,n:&str)->bool{local(&t.nodes[i].name)==n&&t.namespace(i)==Some(W)}
fn unsigned(p:&Package)->Result<(),String>{
 if p.keys().any(|k|k.to_ascii_lowercase().contains("_xmlsignatures/")||k.to_ascii_lowercase().ends_with("vbaproject.bin")){return Err(fail("signed or macro-enabled source cannot be revised by this text-run mechanism"));}
 let ct=part_tree(p,"[Content_Types].xml","http://schemas.openxmlformats.org/package/2006/content-types","Types")?;
 let main=main_part(p)?;let mut main_confirmed=false;
 for tag in ["Default","Override"]{for i in ct.desc(ct.root,tag){let value=ct.attr(i,"ContentType").unwrap_or("").to_ascii_lowercase();if value.contains("macroenabled")||value.contains("vbaproject")||value.contains("digital-signature"){return Err(fail("signed or macro-enabled source cannot be revised by this text-run mechanism"));}if tag=="Override"&&ct.attr(i,"PartName")==Some(format!("/{main}").as_str())&&value=="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"{main_confirmed=true;}}}
 if !main_confirmed||relations(p,"")?.values().any(|r|r.kind.to_ascii_lowercase().contains("digital-signature")){return Err(fail("exact unsigned ordinary Word package required"));}
 Ok(())
}
fn main_part(p:&Package)->Result<String,String>{relation_kind(&relations(p,"")?,"officeDocument")}
fn catalog(p:&Package,b:&mut asterion_store::owned_inference::Budget,c:&AtomicBool)->Result<(String,Tree,Value),String>{
 let main=main_part(p)?;let t=part_tree(p,&main,W,"document")?;let root=t.nodes[t.root].children.iter().copied().find(|i|named(&t,*i,"body")).ok_or_else(||fail("original DOCX main body missing"))?;
 let all=t.desc(root,"p").into_iter().filter(|i|named(&t,*i,"p")).collect::<Vec<_>>();let mut runs=Vec::new();let mut skipped=0;
 for (ord,i) in all.iter().copied().enumerate(){stop(c)?;b.charge(1,c).map_err(|e|e.to_string())?;
  // Direct body paragraphs or table-cell paragraphs only. Do not edit
  // revision markup, field instructions, headers, hyperlinks or content controls.
  let mut at=t.nodes[i].parent;let mut admitted=false;while let Some(n)=at{if n==root{admitted=true;break;}if !["tc","tr","tbl"].iter().any(|x|named(&t,n,x)){break;}at=t.nodes[n].parent;}
  if !admitted||t.nodes[i].children.iter().any(|n|!named(&t,*n,"pPr")&&!named(&t,*n,"r")){skipped+=1;continue;}
  let original_runs=t.nodes[i].children.iter().copied().filter(|n|named(&t,*n,"r")).collect::<Vec<_>>();
  if original_runs.iter().any(|r|t.nodes[*r].children.iter().any(|n|!named(&t,*n,"rPr")&&!named(&t,*n,"t"))||t.nodes[*r].children.iter().filter(|n|named(&t,**n,"t")).count()!=1){skipped+=1;continue;}
  let paragraph_text=original_runs.iter().filter_map(|r|t.nodes[*r].children.iter().find(|n|named(&t,**n,"t"))).map(|n|t.nodes[*n].text.as_str()).collect::<String>();
  for (ri,r) in original_runs.into_iter().enumerate(){let n=*t.nodes[r].children.iter().find(|n|named(&t,**n,"t")).unwrap();let node=&t.nodes[n];let xml=source(p,&main)?;
   if node.self_closing||!node.children.is_empty()||xml.get(node.open_end..node.close_start).is_none_or(|x|x.contains('<')){continue;}
   let row=json!({"paragraphOrdinal":ord+1,"runOrdinal":ri+1,"originalText":node.text,"originalTextSha256":hash(node.text.as_bytes()),"originalParagraphText":paragraph_text,"xmlSpacePreserved":t.attr(n,"xml:space")==Some("preserve"),"xmlTextNode":n});
   b.charge(node.text.len() as u64+1,c).map_err(|e|e.to_string())?;b.reserve(row.to_string().len() as u64*4+128).map_err(|e|e.to_string())?;runs.push(row);
  }
 }
 let result=json!({"kind":"document","originalMainPart":main,"originalMainPartSha256":hash(p.get(&main).ok_or_else(||fail("main part absent"))?),"originalXmlParagraphCount":all.len(),"actualEditableTextRuns":runs,"unsupportedParagraphCount":skipped,"fullDocumentEditingEstablished":false,"actualRenderedLayoutEstablished":false});
 Ok((main,t,result))
}
fn edit_plan(q:&Value,model:&Value,edit:&Value)->Result<Value,String>{
 let objective=required(q,"objective")?;let row=model["actualEditableTextRuns"].as_array().into_iter().flatten().find(|r|r["paragraphOrdinal"]==edit["paragraphOrdinal"]&&r["runOrdinal"]==edit["runOrdinal"]).ok_or_else(||fail("exact original DOCX run not admitted"))?;
 let replacement=edit["replacementText"].as_str().ok_or_else(||fail("exact replacement text required"))?;
 if edit["originalMainPartSha256"]!=model["originalMainPartSha256"]||edit["expectedText"]!=row["originalText"]||edit["expectedTextSha256"]!=row["originalTextSha256"]||replacement==row["originalText"].as_str().unwrap_or("")||replacement.is_empty()||replacement.chars().any(|x|matches!(x,'\t'|'\n'|'\r'))||row["xmlSpacePreserved"]!=true&&replacement.trim()!=replacement{return Err(fail("exact original text run, replacement or whitespace scope changed"));}
 xml::escape(replacement)?;
 let exact=json!({"paragraphOrdinal":row["paragraphOrdinal"],"runOrdinal":row["runOrdinal"],"originalMainPartSha256":model["originalMainPartSha256"],"expectedText":row["originalText"],"expectedTextSha256":row["originalTextSha256"],"replacementText":replacement});
 if &exact!=edit{return Err(fail("unexpected DOCX edit authority fields"));}
 let body=json!({"sourceRoot":q["sourceRoot"],"originalSha256":q["sha256"],"mime":q["mime"],"originalObjective":objective,"edits":[exact],"selectionEvidence":[row],"unresolvedObjectives":[]});
 let digest=hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?);
 Ok(json!({"schema":"asterion.control.office-owner-review-plan/1","state":"review-required","body":body,"planSha256":digest,"ownerReviewRequired":true,"originalSourceModified":false,"candidateProduced":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
fn pack_verified(p:&Package,b:&mut asterion_store::owned_inference::Budget,c:&AtomicBool)->Result<Vec<u8>,String>{
 let mut writer=zip::ZipWriter::new(Cursor::new(Vec::new()));let options=zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
 for(path,bytes)in p{stop(c)?;b.charge(bytes.len() as u64*6+1,c).map_err(|e|e.to_string())?;if path.ends_with('/'){writer.add_directory(path,options).map_err(|e|e.to_string())?;}else{writer.start_file(path,options).map_err(|e|e.to_string())?;writer.write_all(bytes).map_err(|e|e.to_string())?;}}
 let bytes=writer.finish().map_err(|e|e.to_string())?.into_inner();b.reserve(bytes.len() as u64*12+128).map_err(|e|e.to_string())?;
 let mut archive=zip::ZipArchive::new(Cursor::new(&bytes)).map_err(|e|e.to_string())?;if archive.len()!=p.len(){return Err(fail("candidate package member count changed"));}
 let mut seen=BTreeSet::new();let mut buffer=[0u8;65536];for i in 0..archive.len(){stop(c)?;let mut item=archive.by_index(i).map_err(|e|e.to_string())?;let name=item.name().to_owned();if !seen.insert(name.clone()){return Err(fail("duplicate candidate member"));}let expected=p.get(&name).ok_or_else(||fail("candidate gained unknown member"))?;let mut at=0;loop{stop(c)?;let n=item.read(&mut buffer).map_err(|e|e.to_string())?;if n==0{break;}b.charge(n as u64+1,c).map_err(|e|e.to_string())?;if expected.get(at..at+n)!=Some(&buffer[..n]){return Err(fail("candidate package exact reopened member bytes changed"));}at+=n;}if at!=expected.len(){return Err(fail("candidate package member truncated"));}}
 drop(archive);Ok(bytes)
}
pub(super) fn execute(q:&Value,p:&mut Package,b:&mut asterion_store::owned_inference::Budget,c:&AtomicBool)->Result<Value,String>{
 unsigned(p)?;let(main,t,before)=catalog(p,b,c)?;
 if q["operation"]=="cognition.integration.office.observe" {return Ok(json!({"schema":"asterion.control.conventional-office-observation/1","state":"observed","originalSource":q["sourceRoot"],"originalSha256":q["sha256"],"mime":q["mime"],"model":before,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false,"fullPackageInterpretationEstablished":false}));}
 if q["operation"]=="cognition.integration.office.plan"{return edit_plan(q,&before,&q["explicitTextRunEdit"]);}
 if q["operation"]!="cognition.integration.office.revise"{return Err(fail("unsupported DOCX text-run operation"));}
 let edits=q["edits"].as_array().filter(|v|v.len()==1).ok_or_else(||fail("one exact reviewed DOCX run edit required"))?;let edit=&edits[0];let plan=edit_plan(q,&before,edit)?;if plan!=q["reviewedPlan"]{return Err(fail("reviewed original DOCX text run plan changed"));}
 let row=&plan["body"]["selectionEvidence"][0];let node=&t.nodes[row["xmlTextNode"].as_u64().unwrap() as usize];let original=source(p,&main)?;let replacement=xml::escape(edit["replacementText"].as_str().unwrap())?;let original_pin=hash(original.as_bytes());
 let mut changed=String::new();changed.push_str(&original[..node.open_end]);changed.push_str(&replacement);changed.push_str(&original[node.close_start..]);let changed_pin=hash(changed.as_bytes());
 p.insert(main.clone(),changed.into_bytes());drop(t);let(_,_,after)=catalog(p,b,c)?;
 let revised=after["actualEditableTextRuns"].as_array().into_iter().flatten().find(|r|r["paragraphOrdinal"]==edit["paragraphOrdinal"]&&r["runOrdinal"]==edit["runOrdinal"]).ok_or_else(||fail("reopened candidate run absent"))?;
 if revised["originalText"]!=edit["replacementText"]{return Err(fail("candidate original run replacement not established"));}
 let unchanged=p.iter().filter(|(k,_)|*k!=&main).map(|(k,v)|json!({"part":k,"sha256":hash(v)})).collect::<Vec<_>>();let bytes=pack_verified(p,b,c)?;let sha=hash(&bytes);
 Ok(json!({"schema":"asterion.control.conventional-office-revision/1","state":"isolated-revision-created","originalSource":q["sourceRoot"],"originalSha256":q["sha256"],"candidateSha256":sha,"mime":q["mime"],"candidateBytes":bytes,"changedParts":[{"part":main,"beforeSha256":original_pin,"afterSha256":changed_pin}],"unchangedParts":unchanged,"actualReopenedCandidateModel":after,"allCandidatePackageMembersReopenedExact":true,"originalModified":false,"formulaExecuted":false,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn selected_equal_text_run_revises_exact_occurrence_and_preserves_every_other_member(){
  let mut p=Package::new();let rel=format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="main" Type="{OFFICE_REL}/officeDocument" Target="word/document.xml"/></Relationships>"#);
  let types=r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
  let original=format!(r#"<w:document xmlns:w="{W}"><w:body><w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Equal</w:t></w:r><w:r><w:t>Equal</w:t></w:r></w:p><w:p><w:r><w:instrText>uneditable</w:instrText></w:r></w:p></w:body></w:document>"#);
  p.insert("_rels/.rels".into(),rel.into_bytes());p.insert("[Content_Types].xml".into(),types.as_bytes().to_vec());p.insert("word/document.xml".into(),original.as_bytes().to_vec());p.insert("word/styles.xml".into(),b"untouched style member".to_vec());
  let c=AtomicBool::new(false);let mut b=asterion_store::owned_inference::Budget::new(8<<20,10_000_000);
  let mut q=json!({"operation":"cognition.integration.office.observe","sourceRoot":"original","mime":"application/vnd.openxmlformats-officedocument.wordprocessingml.document","sha256":"original-archive-fixture","objective":"Replace selected second identical run"});
  let observed=execute(&q,&mut p,&mut b,&c).unwrap();let m=&observed["model"];assert_eq!(m["actualEditableTextRuns"].as_array().unwrap().len(),2);assert_eq!(m["unsupportedParagraphCount"],1);
  let row=&m["actualEditableTextRuns"][1];let edit=json!({"paragraphOrdinal":1,"runOrdinal":2,"originalMainPartSha256":m["originalMainPartSha256"],"expectedText":row["originalText"],"expectedTextSha256":row["originalTextSha256"],"replacementText":"New & exact"});
  q["operation"]=json!("cognition.integration.office.plan");q["explicitTextRunEdit"]=edit.clone();let plan=execute(&q,&mut p,&mut b,&c).unwrap();
  q["operation"]=json!("cognition.integration.office.revise");q["reviewedPlan"]=plan;q["edits"]=json!([edit]);let candidate=execute(&q,&mut p,&mut b,&c).unwrap();
  assert_eq!(candidate["allCandidatePackageMembersReopenedExact"],true);assert_eq!(candidate["changedParts"].as_array().unwrap().len(),1);assert_eq!(candidate["unchangedParts"].as_array().unwrap().len(),3);assert_eq!(p["word/styles.xml"],b"untouched style member");
  let revised=std::str::from_utf8(&p["word/document.xml"]).unwrap();assert_eq!(revised,original.replacen("</w:r><w:r><w:t>Equal","</w:r><w:r><w:t>New &amp; exact",1));assert_eq!(candidate["actualReopenedCandidateModel"]["actualEditableTextRuns"][0]["originalText"],"Equal");assert_eq!(candidate["actualReopenedCandidateModel"]["actualEditableTextRuns"][1]["originalText"],"New & exact");
 }
}
