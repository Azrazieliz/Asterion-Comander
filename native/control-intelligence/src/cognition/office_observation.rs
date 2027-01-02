//! Owner-pinned conventional Office analysis and isolated source-native
//! revision. No execution of formulas, macros, links or external objects.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::io::{Cursor,Read,Write};use std::sync::atomic::{AtomicBool,Ordering};
#[path="office_observation/xml.rs"]mod xml;
#[path="office_observation/revision_objective.rs"]mod revision_objective;
#[path="office_observation/analysis.rs"]mod analysis;
#[path="office_observation/table_regions.rs"]mod table_regions;
#[path="office_observation/report.rs"]mod report;
#[path="office_observation/formula_graph.rs"]mod formula_graph;
#[path="office_observation/slide_composition.rs"]mod slide_composition;
#[path="office_observation/docx_rasters.rs"]mod docx_rasters;
#[path="office_observation/docx_edit.rs"]mod docx_edit;
#[path="office_observation/structured_revision.rs"]mod structured_revision;
use xml::{Tree,local};
const SHEET:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const PRESENTATION:&str="http://schemas.openxmlformats.org/presentationml/2006/main";
const REL_NS:&str="http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE_REL:&str="http://schemas.openxmlformats.org/officeDocument/2006/relationships";
fn fail(s:&str)->String{format!("E_EVIDENCE: {s}")}
fn hash(bytes:&[u8])->String{asterion_store::persistence::hash(bytes)}
fn stop(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED: conventional Office observation".into())}else{Ok(())}}
fn required<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||fail(k))}
type Package=BTreeMap<String,Vec<u8>>;
fn path_name(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&path.trim_end_matches('/').split('/').all(|p|!p.is_empty()&&!matches!(p,"."|"..")&&!p.contains(':')&&!p.chars().any(char::is_control))}
fn resolve(base:&str,target:&str)->Result<String,String>{
 if target.contains('\\')||target.contains(':')||target.contains('%')||target.contains('#')||target.contains('?'){return Err(fail("unsupported package relationship target"));}
 let mut parts:Vec<&str>=if target.starts_with('/'){vec![]}else{base.rsplit_once('/').map(|(p,_)|p.split('/').collect()).unwrap_or_default()};
 for p in target.trim_start_matches('/').split('/'){match p{""|"."=>return Err(fail("noncanonical package relationship")),".."=>{if parts.pop().is_none(){return Err(fail("package relationship escaped root"));}},_=>parts.push(p)}}
 let route=parts.join("/");if !path_name(&route){return Err(fail("invalid package part identity"));}Ok(route)
}
fn unpack(q:&Value,budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Package,String>{
 let rows=q["bytes"].as_array().filter(|v|!v.is_empty()).ok_or_else(||fail("exact original Office bytes"))?;
 budget.reserve((rows.len()as u64).saturating_mul(2)).map_err(|e|e.to_string())?;
 if rows.len()>64<<20{return Err("E_RESOURCE: conventional Office archive extent".into());}
 let raw=rows.iter().map(|b|b.as_u64().filter(|v|*v<=255).map(|v|v as u8).ok_or_else(||fail("invalid original byte"))).collect::<Result<Vec<_>,_>>()?;
 if hash(&raw)!=required(q,"sha256")?{return Err(fail("original Office archive digest changed"));}
 let mut archive=zip::ZipArchive::new(Cursor::new(raw)).map_err(|e|e.to_string())?;if archive.len()>2048{return Err("E_RESOURCE: conventional Office package part count".into());}
 let mut parts=Package::new();let mut total=0u64;for i in 0..archive.len(){stop(cancel)?;let mut item=archive.by_index(i).map_err(|e|e.to_string())?;let name=item.name().to_owned();
 if !path_name(&name)||parts.contains_key(&name)||item.enclosed_name().is_none(){return Err(fail("noncanonical or duplicate Office package part"));}
 let size=item.size();total=total.checked_add(size).ok_or("E_RESOURCE: decompression extent")?;if size>32<<20||total>64<<20{return Err("E_RESOURCE: actual decompressed Office package extent".into());}
 budget.reserve(size.saturating_mul(3)+128).map_err(|e|e.to_string())?;budget.charge(size.saturating_mul(4)+1,cancel).map_err(|e|e.to_string())?;
 let mut body=Vec::with_capacity(size as usize);let mut buffer=[0u8;65536];loop{stop(cancel)?;let n=item.read(&mut buffer).map_err(|e|e.to_string())?;if n==0{break;}if body.len()+n>size as usize{return Err(fail("actual decompressed part exceeded declared extent"));}body.extend_from_slice(&buffer[..n]);}
 if body.len()as u64!=size{return Err(fail("truncated Office package part"));}parts.insert(name,body);
 }Ok(parts)
}
fn source<'a>(p:&'a Package,path:&str)->Result<&'a str,String>{let data=p.get(path).ok_or_else(||fail("relationship target part missing"))?;std::str::from_utf8(data).map_err(|_|fail("non-UTF8 Office XML part"))}
fn part_tree(p:&Package,path:&str,namespace:&str,root:&str)->Result<Tree,String>{
 let tree=Tree::parse(source(p,path)?)?;
 if local(&tree.nodes[tree.root].name)!=root||tree.namespace(tree.root)!=Some(namespace){return Err(fail("unexpected Office XML root or namespace"));}Ok(tree)
}
fn rel_path(part:&str)->String{if let Some((dir,name))=part.rsplit_once('/'){format!("{dir}/_rels/{name}.rels")}else if part.is_empty(){"_rels/.rels".into()}else{format!("_rels/{part}.rels")}}
#[derive(Clone)]struct Relation{kind:String,path:Option<String>}
fn relations(p:&Package,part:&str)->Result<BTreeMap<String,Relation>,String>{
 let tree=part_tree(p,&rel_path(part),REL_NS,"Relationships")?;let mut out=BTreeMap::new();
 for n in tree.desc(tree.root,"Relationship"){if tree.namespace(n)!=Some(REL_NS){return Err(fail("relationship namespace changed"));}
 let id=tree.attr(n,"Id").ok_or_else(||fail("relationship identity missing"))?;let kind=tree.attr(n,"Type").ok_or_else(||fail("relationship type missing"))?.to_owned();let target=tree.attr(n,"Target").ok_or_else(||fail("relationship target missing"))?;
 let path=if tree.attr(n,"TargetMode")==Some("External"){None}else{Some(resolve(part,target)?)};
 if out.insert(id.to_owned(),Relation{kind,path}).is_some(){return Err(fail("duplicate relationship id"));}}
 Ok(out)
}
fn relation_kind(rels:&BTreeMap<String,Relation>,kind:&str)->Result<String,String>{let wanted=format!("{OFFICE_REL}/{kind}");let found=rels.values().filter(|v|v.kind==wanted).filter_map(|v|v.path.clone()).collect::<Vec<_>>();if found.len()!=1{return Err(fail("unique internal Office relationship required"));}Ok(found[0].clone())}
fn by_id(rels:&BTreeMap<String,Relation>,id:&str,kind:&str)->Result<String,String>{let row=rels.get(id).filter(|r|r.kind==format!("{OFFICE_REL}/{kind}")).ok_or_else(||fail("relationship identity or type changed"))?;row.path.clone().ok_or_else(||fail("external Office relationship is not retrieved"))}
fn rel_id<'a>(tree:&'a Tree,index:usize)->Result<&'a str,String>{
 for(name,value)in &tree.nodes[index].attrs{if let Some((prefix,local))=name.split_once(':'){if local!="id"{continue;}let k=format!("xmlns:{prefix}");let mut at=Some(index);while let Some(n)=at{if let Some(ns)=tree.attr(n,&k){if ns==OFFICE_REL{return Ok(value);}break;}at=tree.nodes[n].parent;}}}Err(fail("missing Office relationship id"))
}
fn string_runs(tree:&Tree,index:usize)->String{
 // Main string text only: phonetic reading ruby is a separate original
 // presentation layer, not literal cell content.
 let mut text=String::new();for i in &tree.nodes[index].children{match local(&tree.nodes[*i].name){"t"=>text.push_str(&tree.nodes[*i].text),"r"=>{if let Some(n)=tree.child(*i,"t"){text.push_str(&tree.nodes[n].text);}},_=>{}}}text
}
fn cell_value(tree:&Tree,index:usize,shared:&[String])->Result<Value,String>{
 let t=tree.attr(index,"t").unwrap_or("n");let raw=tree.child(index,"v").map(|i|tree.nodes[i].text.clone());let formula_node=tree.child(index,"f");let formula=formula_node.map(|i|tree.nodes[i].text.clone());let formula_type=formula_node.and_then(|i|tree.attr(i,"t"));let(kind,value)=match t{
 "inlineStr"=>("text",json!(tree.child(index,"is").map(|i|string_runs(tree,i)).unwrap_or_default())),
 "s"=>{let index=raw.as_ref().and_then(|s|s.parse::<usize>().ok()).ok_or_else(||fail("shared string index"))?;("text",json!(shared.get(index).ok_or_else(||fail("shared string outside table"))?))},
 "b"=>{let b=match raw.as_deref(){Some("0")=>false,Some("1")=>true,_=>return Err(fail("invalid boolean cell"))};("boolean",json!(b))},
 "n"=>if let Some(ref r)=raw{("number",serde_json::from_str::<Value>(r).ok().filter(Value::is_number).unwrap_or_else(||json!(r)))}else{("blank",Value::Null)},
 "str"=>("text",json!(raw.as_deref().unwrap_or(""))),"d"=>("iso-date-text",json!(raw.as_deref().unwrap_or(""))),"e"=>("error-text",json!(raw.as_deref().unwrap_or(""))),_=>("unsupported-type",json!(raw))};
 Ok(json!({"kind":kind,"value":value,"rawCachedValue":raw,"formula":formula,"formulaType":formula_type,"formulaEvaluated":false,"style":tree.attr(index,"s")}))
}
fn simple_spreadsheet_string(tree:&Tree,index:usize)->bool{
 let children=&tree.nodes[index].children;
 children.len()==1&&local(&tree.nodes[children[0]].name)=="t"&&tree.namespace(children[0])==Some(SHEET)&&tree.nodes[children[0]].children.is_empty()
}
fn scalar_cell_editable(tree:&Tree,index:usize,value:&Value,shared_simple:&[bool])->bool{
 if !value["formula"].is_null()||!matches!(value["kind"].as_str(),Some("number"|"text"|"iso-date-text"|"boolean"|"blank")){return false;}
 if tree.nodes[index].children.iter().any(|i|tree.namespace(*i)!=Some(SHEET)||!matches!(local(&tree.nodes[*i].name),"v"|"is")){return false;}
 match tree.attr(index,"t").unwrap_or("n"){
  "inlineStr"=>tree.child(index,"is").is_some_and(|i|simple_spreadsheet_string(tree,i)),
  "s"=>value["rawCachedValue"].as_str().and_then(|v|v.parse::<usize>().ok()).and_then(|i|shared_simple.get(i)).copied().unwrap_or(false),
  "n"|"b"|"str"|"d"=>tree.child(index,"is").is_none()&&tree.child(index,"v").is_none_or(|i|tree.nodes[i].children.is_empty()),_=>false
 }
}
fn spreadsheet(p:&Package,main:&str,deep:bool)->Result<Value,String>{
 let book=part_tree(p,main,SHEET,"workbook")?;let rell=relations(p,main)?;
 let(shared,shared_simple)=if let Ok(path)=relation_kind(&rell,"sharedStrings"){let t=part_tree(p,&path,SHEET,"sst")?;let rows=t.desc(t.root,"si");(rows.iter().map(|i|string_runs(&t,*i)).collect::<Vec<_>>(),rows.iter().map(|i|simple_spreadsheet_string(&t,*i)).collect::<Vec<_>>())}else{(vec![],vec![])};
 let mut sheets=vec![];let mut names=BTreeSet::new();let mut total=0usize;
 for index in book.desc(book.root,"sheet"){if book.namespace(index)!=Some(SHEET){continue;}let name=book.attr(index,"name").ok_or_else(||fail("worksheet identity missing"))?;if !names.insert(name){return Err(fail("duplicate worksheet name"));}let path=by_id(&rell,rel_id(&book,index)?,"worksheet")?;let t=part_tree(p,&path,SHEET,"worksheet")?;let mut cells=vec![];let mut refs=BTreeSet::new();
 for i in t.desc(t.root,"c"){if t.namespace(i)!=Some(SHEET){continue;}let address=t.attr(i,"r").ok_or_else(||fail("exact worksheet cell address required"))?;if !refs.insert(address){return Err(fail("duplicate worksheet cell"));}total+=1;if total>200_000{return Err("E_RESOURCE: actual worksheet cell extent".into());}
 let mut v=cell_value(&t,i,&shared)?;v["address"]=json!(address);let editable=scalar_cell_editable(&t,i,&v,&shared_simple);v["isolatedScalarCellEditable"]=json!(editable);if deep{v["xmlStart"]=json!(t.nodes[i].start);v["xmlEnd"]=json!(t.nodes[i].end);v["xmlNode"]=json!(i);}cells.push(v);}
 sheets.push(json!({"name":name,"part":path,"partSha256":hash(p.get(&path).ok_or_else(||fail("worksheet missing"))?),"cells":cells}));}
 Ok(json!({"kind":"spreadsheet","worksheets":sheets,"actualCellCount":total,"formulaExecutionEstablished":false,"styleNumberDateInterpretationEstablished":false}))
}
fn presentation(p:&Package,main:&str,deep:bool)->Result<Value,String>{
 let book=part_tree(p,main,PRESENTATION,"presentation")?;let rels=relations(p,main)?;let mut slides=vec![];
 for index in book.desc(book.root,"sldId"){if book.namespace(index)!=Some(PRESENTATION){continue;}let id=book.attr(index,"id").ok_or_else(||fail("slide identity required"))?;let path=by_id(&rels,rel_id(&book,index)?,"slide")?;let t=part_tree(p,&path,PRESENTATION,"sld")?;let mut shapes=vec![];let mut ids=BTreeSet::new();
 for i in t.desc(t.root,"sp"){if t.namespace(i)!=Some(PRESENTATION){continue;}let meta=t.first(i,"cNvPr").ok_or_else(||fail("slide shape identity required"))?;let sid=t.attr(meta,"id").ok_or_else(||fail("slide shape id"))?;if !ids.insert(sid){return Err(fail("duplicate shape id on slide"));}
 let runs=t.desc(i,"t");let paragraphs=t.desc(i,"p").into_iter().map(|p|{let mut text=String::new();for child in &t.nodes[p].children{match local(&t.nodes[*child].name){"r"|"fld"=>{if let Some(n)=t.child(*child,"t"){text.push_str(&t.nodes[n].text);}},"br"=>text.push('\n'),_=>{}}}text}).collect::<Vec<_>>();let text=if paragraphs.is_empty(){runs.iter().map(|n|t.nodes[*n].text.as_str()).collect::<String>()}else{paragraphs.join("\n")};let geometry=t.first(i,"xfrm").map(|n|{let a=t.child(n,"off");let b=t.child(n,"ext");json!({"x":a.and_then(|n|t.attr(n,"x")),"y":a.and_then(|n|t.attr(n,"y")),"width":b.and_then(|n|t.attr(n,"cx")),"height":b.and_then(|n|t.attr(n,"cy"))})});
 let editable=if let [n]=runs.as_slice(){let node=&t.nodes[*n];!node.self_closing&&node.children.is_empty()&&node.text==text&&t.namespace(*n)==Some("http://schemas.openxmlformats.org/drawingml/2006/main")&&node.parent.is_some_and(|p|local(&t.nodes[p].name)=="r"&&t.namespace(p)==Some("http://schemas.openxmlformats.org/drawingml/2006/main"))}else{false};
 let mut v=json!({"shapeId":sid,"name":t.attr(meta,"name"),"text":text,"paragraphs":paragraphs,"textRuns":runs.len(),"geometryEmu":geometry,"isolatedSingleTextRunEditable":editable});if deep{v["xmlTextNodes"]=json!(runs);}shapes.push(v);}
 slides.push(json!({"slideId":id,"part":path,"partSha256":hash(p.get(&path).ok_or_else(||fail("slide missing"))?),"shapes":shapes}));}
 Ok(json!({"kind":"presentation","slides":slides,"renderedAppearanceEstablished":false,"animationOrMediaExecuted":false}))
}
/// Exact embedded raster relationships in owner-selected PPTX. This
/// reuses the already pinned package, slide identities and XML namespace
/// reader. Repeated placements are retained independently from image bytes.
fn embedded_presentation_rasters(p:&Package,model:&Value,budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Value,String>{
 const DRAWING:&str="http://schemas.openxmlformats.org/drawingml/2006/main";
 let mut images=BTreeMap::<String,(String,Vec<Value>)>::new();let mut unresolved=vec![];
 for (ordinal,slide) in model["slides"].as_array().into_iter().flatten().enumerate(){stop(cancel)?;
  let path=required(slide,"part")?;let slide_sha=required(slide,"partSha256")?;let tree=part_tree(p,path,PRESENTATION,"sld")?;
  let pics=tree.desc(tree.root,"pic");if pics.is_empty(){continue;}
  let rels=match relations(p,path){Ok(v)=>v,Err(e)=>{unresolved.push(json!({"slideOrdinal":ordinal+1,"reason":e}));continue}};
  let mut counts=BTreeMap::<String,usize>::new();for &i in &pics{if tree.namespace(i)==Some(PRESENTATION){if let Some(id)=tree.first(i,"cNvPr").and_then(|n|tree.attr(n,"id")){*counts.entry(id.to_owned()).or_default()+=1;}}}for i in pics{stop(cancel)?;if tree.namespace(i)!=Some(PRESENTATION){continue;}
   let Some(meta)=tree.first(i,"cNvPr").filter(|n|tree.namespace(*n)==Some(PRESENTATION))else{unresolved.push(json!({"slideOrdinal":ordinal+1,"reason":"original picture metadata missing"}));continue;};
   let Some(id)=tree.attr(meta,"id").filter(|s|s.parse::<u32>().is_ok_and(|id|id>0))else{unresolved.push(json!({"slideOrdinal":ordinal+1,"reason":"original picture identity absent"}));continue;};
   if counts.get(id)!=Some(&1)||slide["shapes"].as_array().into_iter().flatten().any(|v|v["shapeId"]==id){unresolved.push(json!({"slideOrdinal":ordinal+1,"shapeId":id,"reason":"ambiguous original slide picture identity"}));continue;}
   let candidates=tree.desc(i,"blip").into_iter().filter(|n|tree.namespace(*n)==Some(DRAWING)).filter_map(|n|{
    tree.nodes[n].attrs.iter().find_map(|(key,value)|{let(prefix,local)=key.split_once(':')?;if local!="embed"{return None;}let ns=format!("xmlns:{prefix}");let mut at=Some(n);while let Some(k)=at{if let Some(v)=tree.attr(k,&ns){return (v==OFFICE_REL).then_some(value.as_str());}at=tree.nodes[k].parent;}None})}).collect::<Vec<_>>();
   let [rid]=candidates.as_slice()else{unresolved.push(json!({"slideOrdinal":ordinal+1,"shapeId":id,"reason":"no unique internal embedded raster relationship"}));continue;};
   let media=match by_id(&rels,rid,"image"){Ok(v)=>v,Err(e)=>{unresolved.push(json!({"slideOrdinal":ordinal+1,"shapeId":id,"reason":e}));continue;}};
   let Some(raw)=p.get(&media)else{unresolved.push(json!({"slideOrdinal":ordinal+1,"shapeId":id,"reason":"embedded image part missing"}));continue;};
   let format=if raw.starts_with(b"\x89PNG\r\n\x1a\n"){"png"}else if raw.starts_with(b"\xff\xd8\xff"){"jpeg"}else if raw.starts_with(b"RIFF")&&raw.get(8..12)==Some(b"WEBP".as_slice()){"webp"}else{unresolved.push(json!({"slideOrdinal":ordinal+1,"shapeId":id,"reason":"embedded source is not an admitted still PNG, JPEG or WebP raster"}));continue;};
   let placement=json!({"slideOrdinal":ordinal+1,"slideId":slide["slideId"],"slidePart":path,"slidePartSha256":slide_sha,"pictureShapeId":id,"pictureName":tree.attr(meta,"name"),"pictureDescription":tree.attr(meta,"descr"),"imageRelationshipId":rid,
      "originalLocalPictureGeometryEmu":tree.first(i,"xfrm").filter(|n|tree.namespace(*n)==Some(DRAWING)).map(|n|{let a=tree.child(n,"off");let b=tree.child(n,"ext");json!({"x":a.and_then(|m|tree.attr(m,"x")),"y":a.and_then(|m|tree.attr(m,"y")),"width":b.and_then(|m|tree.attr(m,"cx")),"height":b.and_then(|m|tree.attr(m,"cy"))})}),
      "renderedSlidePlacementEstablished":false});
   budget.reserve(super::engineering::resident_bytes(&placement)?).map_err(|e|e.to_string())?;images.entry(media).or_insert_with(||(format.into(),vec![])).1.push(placement);
  }
 }
 let mut admitted=vec![];let mut pending=0usize;let mut available=budget.max_bytes.saturating_sub(budget.live_bytes)/2;
 for (part,(format,placements)) in images{stop(cancel)?;let raw=p.get(&part).ok_or_else(||fail("exact embedded media part"))?;
  // Native JSON byte arrays consume substantially more than the archive.
  // Keep the entire placement inventory even when no byte carrier fits.
  let required=(raw.len() as u64).saturating_mul(32);let allowed=required<=available&&budget.max_work.saturating_sub(budget.work)>=raw.len() as u64;
  let row=if allowed{budget.reserve(required).map_err(|e|e.to_string())?;budget.charge(raw.len()as u64,cancel).map_err(|e|e.to_string())?;available=available.saturating_sub(required);json!({"part":part,"format":format,"originalMediaSha256":hash(raw),"byteLength":raw.len(),"placements":placements,"bytes":raw,"actualOriginalMediaBytesAdmitted":true})}else{pending+=1;json!({"part":part,"format":format,"originalMediaSha256":hash(raw),"byteLength":raw.len(),"placements":placements,"actualOriginalMediaBytesAdmitted":false})};admitted.push(row);
 }
 Ok(json!({"schema":"asterion.control.original-presentation-embedded-raster-sources/1","actualSourceMedia":admitted,"actualUnresolvedPictureReferences":unresolved,"actualResourceDeferredMediaCount":pending,"fullSlideRendered":false,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false}))
}
fn model(p:&Package,mime:&str,deep:bool)->Result<Value,String>{let roots=relations(p,"")?;let main=relation_kind(&roots,"officeDocument")?;
 match mime{"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"=>spreadsheet(p,&main,deep),"application/vnd.openxmlformats-officedocument.presentationml.presentation"=>presentation(p,&main,deep),_=>Err(fail("supported ordinary XLSX or PPTX MIME required"))}
}
pub(crate) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["work"].as_u64().unwrap_or(10000000);let mut budget=asterion_store::owned_inference::Budget::new(memory,work);let mut package=unpack(q,&mut budget,cancel)?;
 let mime=required(q,"mime")?;let sha=required(q,"sha256")?;let original_source=required(q,"sourceRoot")?;
 if mime=="application/vnd.openxmlformats-officedocument.wordprocessingml.document"&&q["operation"]=="cognition.integration.office.observe"&&q["includeEmbeddedRasterSources"]==true{
  let embedded=docx_rasters::observe(&package,&mut budget,cancel)?;
  return Ok(json!({"schema":"asterion.control.conventional-office-observation/1","state":"observed","originalSource":original_source,"originalSha256":sha,"mime":mime,"actualPartCount":package.len(),"model":{"kind":"document","actualOriginalEmbeddedRasterSources":embedded},"externalRetrievalPerformed":false,"externalEffectsAuthorized":false,"fullPackageInterpretationEstablished":false}));}
 if mime=="application/vnd.openxmlformats-officedocument.wordprocessingml.document"{return docx_edit::execute(q,&mut package,&mut budget,cancel);}
 let mut before=model(&package,mime,false)?;
 let formula_requested=matches!(q["operation"].as_str(),Some("cognition.integration.office.observe"|"cognition.integration.office.analyze"|"cognition.integration.office.report"))&&!(q["operation"]=="cognition.integration.office.observe"&&q["includeFormulaDerivation"]==false);
 let has_formulas=before["worksheets"].as_array().into_iter().flatten().flat_map(|sheet|sheet["cells"].as_array().into_iter().flatten()).any(|cell|cell["formula"].is_string());
 if formula_requested&&has_formulas{
   let mut local=asterion_store::owned_inference::Budget::new(budget.max_bytes.saturating_sub(budget.live_bytes),budget.max_work.saturating_sub(budget.work));
   let result=formula_graph::derive(&mut before,&mut local,cancel);
   budget.charge(local.work,cancel).map_err(|e|e.to_string())?;
   let result=result.and_then(|_|budget.reserve(before["nativePureFormulaGraph"].to_string().len()as u64*4+128).map_err(|e|e.to_string()));
   if let Err(reason)=result{stop(cancel)?;before["nativePureFormulaGraph"]=json!({"state":"resource-or-interpretation-unresolved","unresolvedReason":reason,"originalCachedValuesUnchanged":true,"externalRetrievalPerformed":false});}
 }
 if q["operation"]=="cognition.integration.office.observe"{if q["includeEmbeddedRasterSources"]==true&&before["kind"]=="presentation"{let embedded=embedded_presentation_rasters(&package,&before,&mut budget,cancel)?;before["actualOriginalEmbeddedRasterSources"]=embedded;if q["includeSlideCompositions"]==true{before["actualOriginalSlideCompositions"]=match slide_composition::observe(&package,&before,&mut budget,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"schema":"asterion.control.original-presentation-slide-compositions/1","state":"original-composition-unresolved","reason":e,"actualRenderedAppearanceEstablished":false,"externalEffectsAuthorized":false,"externalRetrievalPerformed":false})};}}return Ok(json!({"schema":"asterion.control.conventional-office-observation/1","state":"observed","originalSource":original_source,"originalSha256":sha,"mime":mime,"actualPartCount":package.len(),"model":before,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false,"fullPackageInterpretationEstablished":false}));}
 if q.get("explicitStructuredEdits").is_some()&&matches!(q["operation"].as_str(),Some("cognition.integration.office.plan"|"cognition.integration.office.revise")){
  unsigned_structured(&package,mime)?;
 }
 if q["operation"]=="cognition.integration.office.plan"{return revision_objective::plan(q,&before);}
 if q["operation"]=="cognition.integration.office.analyze"{return analysis::answer(q,&before,memory,cancel);}
 if q["operation"]=="cognition.integration.office.report"{return report::build(q,&before,memory,&mut budget,cancel);}
 if q["operation"]!="cognition.integration.office.revise"{return Err(fail("unknown Office operation"));}
 if q.get("explicitStructuredEdits").is_some()&&q["reviewedPlan"].is_null(){return Err(fail("exact owner reviewed structured revision plan required"));}
 if !q["reviewedPlan"].is_null(){let actual=revision_objective::plan(q,&before)?;if actual["state"]!="review-required"||actual!=q["reviewedPlan"]||actual["body"]["edits"]!=q["edits"]{return Err(fail("exact original owner-reviewed revision plan changed"));}}
 revise(q,cancel,&mut budget,&mut package,before,mime)
}
fn unsigned_structured(p:&Package,mime:&str)->Result<(),String>{
 if p.keys().any(|k|k.to_ascii_lowercase().contains("_xmlsignatures/")||k.to_ascii_lowercase().ends_with("vbaproject.bin")){return Err(fail("signed or macro-enabled source cannot enter explicit structured revision"));}
 let ct=part_tree(p,"[Content_Types].xml","http://schemas.openxmlformats.org/package/2006/content-types","Types")?;
 let rels=relations(p,"")?;let main=relation_kind(&rels,"officeDocument")?;let main_type=format!("{mime}.main+xml");let mut ordinary=false;
 for tag in ["Default","Override"]{for i in ct.desc(ct.root,tag){let value=ct.attr(i,"ContentType").unwrap_or("").to_ascii_lowercase();if value.contains("macroenabled")||value.contains("vbaproject")||value.contains("digital-signature"){return Err(fail("signed or macro-enabled structured source"));}if tag=="Override"&&ct.attr(i,"PartName")==Some(format!("/{main}").as_str())&&value==main_type{ordinary=true;}}}
 if !ordinary||rels.values().any(|r|r.kind.to_ascii_lowercase().contains("digital-signature")){return Err(fail("ordinary unsigned structured Office package required"));}
 Ok(())
}
fn revise(q:&Value,cancel:&AtomicBool,budget:&mut asterion_store::owned_inference::Budget,p:&mut Package,before:Value,mime:&str)->Result<Value,String>{
 let edits=q["edits"].as_array().filter(|e|!e.is_empty()&&e.len()<=256).ok_or_else(||fail("exact explicitly reviewed Office revisions required"))?;
 let deep=model(p,mime,true)?;let mut replacements:BTreeMap<String,Vec<(usize,usize,String)>>=BTreeMap::new();let mut used=BTreeSet::new();
 for edit in edits{stop(cancel)?;match deep["kind"].as_str(){
 Some("spreadsheet")=>{let sheet=required(edit,"sheet")?;let address=required(edit,"cell")?;let s=deep["worksheets"].as_array().unwrap().iter().find(|row|row["name"]==sheet).ok_or_else(||fail("exact worksheet absent"))?;let row=s["cells"].as_array().unwrap().iter().find(|row|row["address"]==address).ok_or_else(||fail("exact cell absent"))?;
 if !used.insert(format!("{sheet}:{address}"))||row["value"]!=edit["expectedValue"]||row["kind"]!=edit["expectedKind"]||!row["formula"].is_null(){return Err(fail("cell source/expected value changed or formula revision not admitted"));}
 let path=required(s,"part")?;let tree=Tree::parse(source(p,path)?)?;let index=row["xmlNode"].as_u64().unwrap()as usize;let original=&tree.nodes[index];
 if original.children.iter().any(|i|!matches!(local(&tree.nodes[*i].name),"v"|"is"))||tree.child(index,"is").is_some_and(|n|tree.nodes[n].children.len()!=1||tree.child(n,"t").is_none()){return Err(fail("complex cell revision not admitted"));}
 let replacement=edit.get("replacement").ok_or_else(||fail("replacement value"))?;
 let markup=structured_revision::cell_markup(&original.name,&original.attrs,replacement)?;
 replacements.entry(path.into()).or_default().push((original.start,original.end,markup));},
 Some("presentation")=>{let slide=required(edit,"slideId")?;let shape=required(edit,"shapeId")?;let s=deep["slides"].as_array().unwrap().iter().find(|row|row["slideId"]==slide).ok_or_else(||fail("exact slide absent"))?;let row=s["shapes"].as_array().unwrap().iter().find(|row|row["shapeId"]==shape).ok_or_else(||fail("exact shape absent"))?;
 if !used.insert(format!("{slide}:{shape}"))||row["text"]!=edit["expectedText"]||row["textRuns"]!=1{return Err(fail("text shape changed or complex text revision not admitted"));}
 let path=required(s,"part")?;let tree=Tree::parse(source(p,path)?)?;let index=row["xmlTextNodes"][0].as_u64().unwrap()as usize;let node=&tree.nodes[index];if node.self_closing||!node.children.is_empty(){return Err(fail("complex text run not admitted"));}
 replacements.entry(path.into()).or_default().push((node.open_end,node.close_start,xml::escape(required(edit,"replacementText")?)?));},
 _=>return Err(fail("unknown Office model"))}}
 let mut changed=vec![];let mut untouched=vec![];
 for(path,body)in p.iter_mut(){if let Some(updates)=replacements.remove(path){let before=hash(body);let original=std::str::from_utf8(body).map_err(|_|fail("original XML encoding"))?;*body=structured_revision::rewrite(original,updates,cancel)?.into_bytes();changed.push(json!({"part":path,"beforeSha256":before,"afterSha256":hash(body)}));}else{untouched.push(json!({"part":path,"sha256":hash(body)}));}}
 if !replacements.is_empty(){return Err(fail("changed package part absent"));}
 let after=model(p,mime,false)?;if before==after{return Err(fail("no independently reopened model change"));}
 let verified=structured_revision::verify(&before,&after,edits,cancel)?;
 let bytes=docx_edit::pack_verified(p,budget,cancel)?;let sha=hash(&bytes);
 Ok(json!({"schema":"asterion.control.conventional-office-revision/1","state":"isolated-revision-created","originalSource":q["sourceRoot"],"originalSha256":q["sha256"],"candidateSha256":sha,"mime":mime,"candidateBytes":bytes,"changedParts":changed,"unchangedParts":untouched,"actualReopenedCandidateModel":after,"allCandidatePackageMembersReopenedExact":true,"actualVerifiedStructuredEdits":verified["actualVerifiedStructuredEdits"],"allUnselectedStructuredMembersPreserved":verified["allUnselectedStructuredMembersPreserved"],"actualOriginalFormulaCellCount":verified["actualOriginalFormulaCellCount"],"formulaCachesRecomputed":false,"originalModified":false,"formulaExecuted":false,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}

#[cfg(test)]
mod embedded_picture_tests{
 use super::*;
 #[test]fn exact_source_picture_relationships_preserve_distinct_placements_and_ignore_external(){
  let mut package=Package::new();let path="ppt/slides/slide4.xml";
  let slide=format!(r#"<p:sld xmlns:p="{PRESENTATION}" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="{OFFICE_REL}"><p:cSld><p:spTree><p:pic><p:nvPicPr><p:cNvPr id="2" name="Left"/></p:nvPicPr><p:blipFill><a:blip r:embed="rId1"/></p:blipFill></p:pic><p:pic><p:nvPicPr><p:cNvPr id="3" name="Right"/></p:nvPicPr><p:blipFill><a:blip r:embed="rId1"/></p:blipFill></p:pic><p:pic><p:nvPicPr><p:cNvPr id="4"/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill></p:pic></p:spTree></p:cSld></p:sld>"#);
  package.insert(path.into(),slide.as_bytes().to_vec());package.insert(rel_path(path),format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="rId1" Type="{OFFICE_REL}/image" Target="../media/image3.png"/><Relationship Id="rId2" Type="{OFFICE_REL}/image" Target="https://example.invalid/never-fetch" TargetMode="External"/></Relationships>"#).into_bytes());
  // Original compressed image carrier bytes, not a decoded raster or a semantic result.
  let png=b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x02\0\0\0\x90wS\xde\0\0\0\x0cIDAT\x08\xd7c\xf8\xcf\xc0\0\0\x03\x01\x01\0\x18\xdd\x8d\xb0\0\0\0\0IEND\xaeB`\x82";package.insert("ppt/media/image3.png".into(),png.to_vec());
  let model=json!({"kind":"presentation","slides":[{"slideId":"260","part":path,"partSha256":hash(slide.as_bytes()),"shapes":[]} ]});let cancel=AtomicBool::new(false);let mut budget=asterion_store::owned_inference::Budget::new(1<<20,10000000);
  let result=embedded_presentation_rasters(&package,&model,&mut budget,&cancel).unwrap();let media=result["actualSourceMedia"].as_array().unwrap();assert_eq!(media.len(),1);assert_eq!(media[0]["originalMediaSha256"],hash(png));assert_eq!(media[0]["bytes"],json!(png.as_slice()));assert_eq!(media[0]["placements"][0]["pictureShapeId"],"2");assert_eq!(media[0]["placements"][1]["pictureShapeId"],"3");assert_eq!(result["actualUnresolvedPictureReferences"].as_array().unwrap().len(),1);assert_eq!(result["fullSlideRendered"],false);assert_eq!(result["externalRetrievalPerformed"],false);
 }
}
