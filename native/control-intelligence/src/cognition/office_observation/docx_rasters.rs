//! Exact main-body DOCX embedded raster relationship observation. Uses the
//! ordinary bounded OOXML package/XML reader, never a renderer or a network
//! loader. Paragraph ordinals refer to original XML, not layout/page numbers.
use super::*;
const WORD:&str="http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const WP:&str="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const PIC:&str="http://schemas.openxmlformats.org/drawingml/2006/picture";
const DRAWING:&str="http://schemas.openxmlformats.org/drawingml/2006/main";
fn ns_children(tree:&Tree,n:usize,namespace:&str,tag:&str)->Vec<usize>{tree.nodes[n].children.iter().copied().filter(|i|local(&tree.nodes[*i].name)==tag&&tree.namespace(*i)==Some(namespace)).collect()}
fn ns_desc(tree:&Tree,n:usize,namespace:&str,tag:&str)->Vec<usize>{tree.desc(n,tag).into_iter().filter(|i|tree.namespace(*i)==Some(namespace)).collect()}
fn rel_attr<'a>(tree:&'a Tree,index:usize,wanted:&str)->Option<&'a str>{
 for (name,value) in &tree.nodes[index].attrs{let Some((prefix,local))=name.split_once(':')else{continue};if local!=wanted{continue;}let k=format!("xmlns:{prefix}");let mut at=Some(index);while let Some(n)=at{if let Some(ns)=tree.attr(n,&k){if ns==OFFICE_REL{return Some(value)}break;}at=tree.nodes[n].parent;}}
 None
}
fn ancestor(tree:&Tree,mut n:usize,wanted:impl Fn(usize)->bool)->Option<usize>{while let Some(parent)=tree.nodes[n].parent{if wanted(parent){return Some(parent)}n=parent;}None}
pub(super) fn observe(package:&Package,budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Value,String>{
 let main=relation_kind(&relations(package,"")?,"officeDocument")?;let main_sha=hash(package.get(&main).ok_or_else(||fail("exact DOCX main part"))?);let tree=part_tree(package,&main,WORD,"document")?;
 let bodies=ns_children(&tree,tree.root,WORD,"body");let [body]=bodies.as_slice()else{return Err(fail("unique original DOCX main body"))};
 let paragraphs=ns_desc(&tree,*body,WORD,"p");let paragraph_ids=paragraphs.iter().enumerate().map(|(i,&n)|(n,i+1)).collect::<BTreeMap<_,_>>();
 let drawings=ns_desc(&tree,*body,WORD,"drawing");let mut unresolved=vec![];let mut images=BTreeMap::<String,(String,Vec<Value>)>::new();
 let rels=if drawings.is_empty(){BTreeMap::new()}else{relations(package,&main).unwrap_or_default()};
 for tag in ["pict","object"]{for n in ns_desc(&tree,*body,WORD,tag){stop(cancel)?;unresolved.push(json!({"originalPart":main,"originalXmlNodeOrdinal":n+1,"reason":format!("unsupported original {tag} representation; no object or media executed")}));}}
 for (ordinal,&drawing) in drawings.iter().enumerate(){stop(cancel)?;
  let result=(||->Result<(String,String,Value),String>{
   // Multiple nested/alternate drawing contents are not collapsed to a
   // single image. A selected picture must have an exact internal ref.
   let p=ancestor(&tree,drawing,|n|paragraph_ids.contains_key(&n)).ok_or_else(||fail("original picture paragraph relationship"))?;
   if ancestor(&tree,p,|n|tree.namespace(n)==Some(WORD)&&local(&tree.nodes[n].name)=="txbxContent").is_some(){return Err(fail("nested textbox drawing layout not interpreted"));}
   let mut placements=ns_children(&tree,drawing,WP,"inline");placements.extend(ns_children(&tree,drawing,WP,"anchor"));let [placement]=placements.as_slice()else{return Err(fail("single original inline or anchored drawing required"));};
   let properties=ns_children(&tree,*placement,WP,"docPr");let [meta]=properties.as_slice()else{return Err(fail("original picture metadata missing"));};
   let id=tree.attr(*meta,"id").filter(|v|v.parse::<u32>().is_ok()).ok_or_else(||fail("original drawing property identity missing"))?;
   let pics=ns_desc(&tree,*placement,PIC,"pic");let [pic]=pics.as_slice()else{return Err(fail("single original DrawingML picture required (chart/group/other unavailable)"));};
   let blips=ns_desc(&tree,*pic,DRAWING,"blip");let [blip]=blips.as_slice()else{return Err(fail("unique original picture source required"));};
   if rel_attr(&tree,*blip,"link").is_some(){return Err(fail("external linked image never retrieved"));}
   let rid=rel_attr(&tree,*blip,"embed").ok_or_else(||fail("internal embedded image relationship missing"))?;let media=by_id(&rels,rid,"image")?;let raw=package.get(&media).ok_or_else(||fail("exact internal image part absent"))?;
   let format=if raw.starts_with(b"\x89PNG\r\n\x1a\n"){"png"}else if raw.starts_with(b"\xff\xd8\xff"){"jpeg"}else if raw.starts_with(b"RIFF")&&raw.get(8..12)==Some(b"WEBP".as_slice()){"webp"}else{return Err(fail("unsupported original image encoding"));};
   let ext=ns_children(&tree,*placement,WP,"extent");let geometry=ext.first().map(|n|json!({"cx":tree.attr(*n,"cx"),"cy":tree.attr(*n,"cy")}));
   // Exact original w:t runs in the containing paragraph, not a guessed
   // caption, page position or rendered text. Nested drawing/textbox
   // paragraphs do not borrow their enclosing body's identity.
   let text_budget=(budget.max_bytes.saturating_sub(budget.live_bytes)/16).min(256<<10);let mut text_bytes=0u64;let mut text_runs=vec![];let mut complete=true;
   for n in ns_desc(&tree,p,WORD,"t"){if ancestor(&tree,n,|k|paragraph_ids.contains_key(&k))!=Some(p){continue;}let text=&tree.nodes[n].text;let extent=text.len()as u64+64; if text_bytes.saturating_add(extent)>text_budget{complete=false;break;}text_bytes+=extent;text_runs.push(text);}
   let witness=json!({"originalMainPart":main,"originalMainPartSha256":main_sha,"originalXmlParagraphOrdinal":paragraph_ids[&p],"originalDrawingOrdinal":ordinal+1,"drawingPropertyId":id,"pictureName":tree.attr(*meta,"name"),"pictureDescription":tree.attr(*meta,"descr"),"imageRelationshipId":rid,"placementKind":local(&tree.nodes[*placement].name),"originalDeclaredExtentEmu":geometry,"actualContainingParagraphWordTextRuns":text_runs,"containingParagraphTextRunsComplete":complete,"originalPageOrRenderedPlacementEstablished":false});
   Ok((media,format.into(),witness))
  })();match result{Ok((media,format,witness))=>{budget.reserve(super::super::engineering::resident_bytes(&witness)?).map_err(|e|e.to_string())?;images.entry(media).or_insert_with(||(format,vec![])).1.push(witness)},Err(reason)=>unresolved.push(json!({"originalMainPart":main,"originalDrawingOrdinal":ordinal+1,"reason":reason}))}
 }
 let mut admitted=vec![];let mut deferred=0usize;let mut available=budget.max_bytes.saturating_sub(budget.live_bytes)/2;
 for (part,(format,placements)) in images{stop(cancel)?;let raw=package.get(&part).ok_or_else(||fail("exact embedded media part"))?;let required=(raw.len() as u64).saturating_mul(32);
  let allowed=required<=available&&budget.max_work.saturating_sub(budget.work)>=raw.len()as u64;
  let row=if allowed{budget.reserve(required).map_err(|e|e.to_string())?;budget.charge(raw.len()as u64,cancel).map_err(|e|e.to_string())?;available=available.saturating_sub(required);json!({"part":part,"format":format,"originalMediaSha256":hash(raw),"byteLength":raw.len(),"placements":placements,"bytes":raw,"actualOriginalMediaBytesAdmitted":true})}else{deferred+=1;json!({"part":part,"format":format,"originalMediaSha256":hash(raw),"byteLength":raw.len(),"placements":placements,"actualOriginalMediaBytesAdmitted":false})};admitted.push(row);
 }
 Ok(json!({"schema":"asterion.control.original-docx-embedded-raster-sources/1","originalMainPart":main,"originalMainPartSha256":main_sha,"originalXmlParagraphCount":paragraphs.len(),"actualEmbeddedMediaInventoryEstablished":true,"actualSourceMedia":admitted,"actualUnresolvedPictureReferences":unresolved,"actualResourceDeferredMediaCount":deferred,"mainBodyOnly":true,"headerFooterFootnoteMediaInterpreted":false,"fullDocumentRendered":false,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false}))
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn exact_repeated_internal_body_pictures_and_unresolved_link(){
  let main=r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body><w:p><w:r><w:t>Original caption</w:t><w:drawing><wp:inline><wp:extent cx="50" cy="60"/><wp:docPr id="1" name="First"/><pic:pic><a:blip r:embed="rIdImage"/></pic:pic></wp:inline></w:drawing></w:r></w:p><w:p><w:r><w:drawing><wp:anchor><wp:docPr id="2" name="Second"/><pic:pic><a:blip r:embed="rIdImage"/></pic:pic></wp:anchor></w:drawing></w:r></w:p><w:p><w:r><w:drawing><wp:inline><wp:docPr id="3"/><pic:pic><a:blip r:link="rIdExternal"/></pic:pic></wp:inline></w:drawing></w:r></w:p></w:body></w:document>"#;
  let roots=r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rIdDoc" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
  let relationships=r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rIdImage" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/picture.png"/><Relationship Id="rIdExternal" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" TargetMode="External" Target="https://example.invalid/picture.png"/></Relationships>"#;
  // Minimal fixture for relationship/byte-carrier inspection only; native
  // raster decoding and visual interpretation are not exercised by this test.
  let raster=b"\x89PNG\r\n\x1a\noriginal-media-fixture";
  let package=Package::from([("_rels/.rels".into(),roots.as_bytes().to_vec()),("word/document.xml".into(),main.as_bytes().to_vec()),("word/_rels/document.xml.rels".into(),relationships.as_bytes().to_vec()),("word/media/picture.png".into(),raster.to_vec())]);
  let mut budget=asterion_store::owned_inference::Budget::new(8<<20,1_000_000);let result=observe(&package,&mut budget,&AtomicBool::new(false)).unwrap();
  let row=&result["actualSourceMedia"][0];assert_eq!(result["actualSourceMedia"].as_array().unwrap().len(),1);assert_eq!(row["originalMediaSha256"],hash(raster));assert_eq!(row["bytes"],json!(raster));
  assert_eq!(row["placements"][0]["originalXmlParagraphOrdinal"],1);assert_eq!(row["placements"][0]["actualContainingParagraphWordTextRuns"],json!(["Original caption"]));assert_eq!(row["placements"][1]["originalDrawingOrdinal"],2);assert_eq!(row["placements"][1]["placementKind"],"anchor");assert_eq!(result["actualUnresolvedPictureReferences"].as_array().unwrap().len(),1);assert_eq!(result["fullDocumentRendered"],false);assert_eq!(result["externalRetrievalPerformed"],false);
 }
}
