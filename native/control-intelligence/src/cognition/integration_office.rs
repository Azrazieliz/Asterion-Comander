//! Structured office authoring over verified native observed integration
//! receipts. The portable table model is shared across editable workbook,
//! slide composition and visual summaries; no domain-specific sheet schema.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
#[path="integration_office/ooxml.rs"] mod ooxml;
#[derive(Clone,Debug)]
pub(super) struct Table{pub title:String,pub columns:Vec<String>,pub rows:Vec<Vec<Value>>,pub provenance:String}
fn hash(data:&[u8])->String{asterion_store::persistence::hash(data)}
// Original JSON is a relational source graph, not a flat spreadsheet.
// Derive stable source-linked rows from arbitrary nested collections. Every
// admitted scalar or empty container has an original JSON pointer. No model
// guesses a domain schema or joins two unrelated service observations.
fn escape_key(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn excluded(k:&str)->bool{let k=k.to_ascii_lowercase();k.contains("credential")||k.contains("token")||k.contains("secret")||matches!(k.as_str(),"definition"|"payloadjson")}
fn row_id(receipt:&str,pointer:&str)->String{hash(json!([receipt,pointer]).to_string().as_bytes())}
const META:[&str;7]=["sourceReceiptSha256","sourceRowIdentity","sourceJsonPointer","parentSourceRowIdentity","parentSourceJsonPointer","sourceArrayOrdinal","sourceValueKind"];
struct Rows{title:String,receipt:String,rows:Vec<BTreeMap<String,Value>>,columns:BTreeSet<String>}
struct Extent{bytes:u64,cap:u64,work:u64}
impl Extent{fn add(&mut self,bytes:u64,c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native office source graph".into());}self.bytes=self.bytes.saturating_add(bytes);self.work=self.work.saturating_add(1);if self.bytes>self.cap{return Err(format!("E_RESOURCE: native office relational source graph needs {} bytes",self.bytes));}Ok(())}}
fn kind(v:&Value)->&'static str{match v{Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(_)=>"number",Value::String(_)=>"text",Value::Array(_)=>"array",Value::Object(_)=>"object"}}
struct Job<'a>{schema:String,pointer:String,parent:Option<String>,ordinal:Option<usize>,value:&'a Value}
fn cell_value(value:&Value,field:&str,absolute:&str,row:&str,receipt:&str,long:&mut Vec<Vec<Value>>,extent:&mut Extent,c:&AtomicBool)->Result<Value,String>{
 if let Some(text)=value.as_str(){if text.encode_utf16().count()>32767{
  // Excel's actual cell-size constraint is a transport property, not an
  // intelligence ceiling. Long exact source values are partitioned into
  // ordered linked cells, rather than silently truncated.
  let pin=hash(text.as_bytes());let mut chunks=Vec::new();let mut start=0usize;let mut units=0usize;for(i,ch)in text.char_indices(){let n=ch.len_utf16();if units+n>32767{chunks.push(&text[start..i]);start=i;units=0;}units+=n;}chunks.push(&text[start..]);let count=chunks.len();for(i,chunk)in chunks.into_iter().enumerate(){extent.add((chunk.len()+field.len()+absolute.len()+row.len()+receipt.len()+512)as u64,c)?;long.push(vec![json!(receipt),json!(row),json!(absolute),json!(field),json!(pin),json!(i),json!(count),json!(chunk)]);}return Ok(json!(format!("Exact long source text: {pin} ({count} linked cells)")));
 }}extent.add(super::engineering::resident_bytes(value)?.saturating_add(field.len()as u64+128),c)?;Ok(value.clone())
}
fn source_tables(label:&str,payload:&Value,receipt:&str,extent:&mut Extent,c:&AtomicBool)->Result<Vec<Table>,String>{
 let mut groups=BTreeMap::<String,Rows>::new();let mut long=Vec::new();let mut pending=vec![Job{schema:String::new(),pointer:String::new(),parent:None,ordinal:None,value:payload}];
 while let Some(job)=pending.pop(){extent.add((job.schema.len()+job.pointer.len()+320)as u64,c)?;let id=row_id(receipt,&job.pointer);let mut row=BTreeMap::new();row.insert(META[0].into(),json!(receipt));row.insert(META[1].into(),json!(id));row.insert(META[2].into(),json!(job.pointer));row.insert(META[3].into(),job.parent.as_ref().map(|p|json!(row_id(receipt,p))).unwrap_or(Value::Null));row.insert(META[4].into(),json!(job.parent));row.insert(META[5].into(),json!(job.ordinal));row.insert(META[6].into(),json!(kind(job.value)));
  let mut fields=vec![(String::new(),job.value)];while let Some((relative,v))=fields.pop(){extent.add(relative.len()as u64+64,c)?;let absolute=format!("{}{}",job.pointer,relative);match v{
   Value::Object(object)=>{if object.is_empty(){row.insert(format!("@container:{relative}"),json!("empty-object"));}for (name,value) in object.iter().rev(){if !excluded(name){fields.push((format!("{relative}/{}",escape_key(name)),value));}}},
   Value::Array(values)=>{row.insert(format!("@container:{relative}"),json!(format!("array: {} original entries",values.len())));let schema=format!("{}{}/*",job.schema,relative);for(i,value)in values.iter().enumerate().rev(){let pointer=format!("{absolute}/{i}");extent.add((schema.len()+pointer.len()+job.pointer.len()+128)as u64,c)?;pending.push(Job{schema:schema.clone(),pointer,parent:Some(job.pointer.clone()),ordinal:Some(i),value});}},
   scalar=>{let key=if relative.is_empty(){"/value".into()}else{relative};row.insert(key.clone(),cell_value(scalar,&key,&absolute,&id,receipt,&mut long,extent,c)?);}
  }}
  // A true JSON null is a present field. Its original pointer remains
  // explicit, even when workbook rendering presents a blank cell.
  let nulls=row.iter().filter(|(k,v)|k.starts_with('/')&&v.is_null()).map(|(k,_)|k.clone()).collect::<Vec<_>>();if !nulls.is_empty(){row.insert("sourceExplicitNullPointers".into(),cell_value(&Value::String(json!(nulls).to_string()),"sourceExplicitNullPointers",&job.pointer,&id,receipt,&mut long,extent,c)?);}
  let group=groups.entry(job.schema.clone()).or_insert_with(||Rows{title:if job.schema.is_empty(){format!("{label} · overview")}else{format!("{label} · {}",job.schema)},receipt:receipt.into(),rows:vec![],columns:BTreeSet::new()});group.columns.extend(row.keys().filter(|k|!META.contains(&k.as_str())).cloned());group.rows.push(row);
 }
 let mut out=Vec::new();for (_,group)in groups{
  let fields=group.columns.into_iter().collect::<Vec<_>>();let part_cols=16384-META.len();let horizontal=(fields.len()+part_cols-1)/part_cols;let horizontal=horizontal.max(1);let vertical=(group.rows.len()+1048574)/1048575;
  for v in 0..vertical{let a=v*1048575;let z=(a+1048575).min(group.rows.len());for h in 0..horizontal{let start=h*part_cols;let end=(start+part_cols).min(fields.len());let mut columns=META.iter().map(|s|s.to_string()).collect::<Vec<_>>();columns.extend(fields[start..end].iter().cloned());let matrix=(z-a)as u64*(columns.len()as u64)*64;extent.add(matrix,c)?;let rows=group.rows[a..z].iter().map(|r|columns.iter().map(|k|r.get(k).cloned().unwrap_or(Value::Null)).collect()).collect();let title=if horizontal>1||vertical>1{format!("{} · rows {}–{} / field part {}",group.title,a+1,z,h+1)}else{group.title.clone()};out.push(Table{title,columns,rows,provenance:group.receipt.clone()});}}
 }
 if !long.is_empty(){out.push(Table{title:format!("{label} · exact long source values"),columns:["sourceReceiptSha256","sourceRowIdentity","sourceJsonPointer","sourceFieldPointer","originalTextSha256","partOrdinal","partCount","exactOriginalTextPart"].into_iter().map(str::to_owned).collect(),rows:long,provenance:receipt.into()});}Ok(out)
}
fn table_model(receipts:&[Value],memory:u64,cancel:&AtomicBool)->Result<Vec<Table>,String>{
 let mut tables=Vec::new();let mut index=Vec::new();let mut extent=Extent{bytes:0,cap:memory,work:0};
 for wrapper in receipts{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native office authoring".into());}let receipt=wrapper.get("observation").unwrap_or(wrapper);let raw=receipt["payloadJson"].as_str().ok_or("E_EVIDENCE: exact service body")?;let digest=hash(raw.as_bytes());if receipt["payloadSha256"]!=digest||receipt["schema"]!="asterion.control.integration-observation/1"||receipt["observedOnly"]!=true||receipt["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: changed exact office source".into());}
  extent.add((raw.len()as u64).saturating_mul(2),cancel)?;let payload:Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;let label=receipt["capability"].as_str().ok_or("E_TYPE: actual service identity")?;index.push(vec![json!(label),receipt["requestId"].clone(),receipt["revision"].clone(),json!(digest)]);tables.extend(source_tables(label,&payload,&digest,&mut extent,cancel)?);
 }
 tables.insert(0,Table{title:"Source receipts".into(),columns:vec!["capability".into(),"requestId".into(),"revision".into(),"payloadSha256".into()],rows:index,provenance:"source-index".into()});Ok(tables)
}
pub(super) fn requested(objective:&str)->bool{
 let lower=objective.to_ascii_lowercase();["spreadsheet","workbook","xlsx","slide deck","powerpoint","presentation","pptx"].iter().any(|term|lower.contains(term))
}
pub(super) struct PreparedOffice{packages:Vec<(&'static str,&'static str,Vec<(String,String)>)>,pub required_work:u64,pub retained_bytes:u64}
pub(super) fn prepare(objective:&str,receipts:&[Value],memory:u64,cancel:&AtomicBool)->Result<PreparedOffice,String>{
 let tables=table_model(receipts,memory,cancel)?;let mut packages=Vec::new();let mut retained=0u64;for (filename,mime,package) in [("evidence-workbook.xlsx","application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",ooxml::workbook(&tables)?),("evidence-brief.pptx","application/vnd.openxmlformats-officedocument.presentationml.presentation",ooxml::presentation(objective,&tables)?)]{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native office package construction".into());}let extent=package.iter().map(|(p,b)|p.len()+b.len()+256).sum::<usize>() as u64;retained=retained.saturating_add(extent);if retained.saturating_mul(2)>memory{return Err(format!("E_RESOURCE: native office prepared packages need {} bytes",retained.saturating_mul(2)));}packages.push((filename,mime,package));}Ok(PreparedOffice{packages,required_work:retained.saturating_mul(6),retained_bytes:retained})
}
/// Reuse the native editable office compiler for directly authored
/// original document plans, rather than requiring an API observation or
/// inventing a domain-specific spreadsheet/presentation generator.
pub(super) fn prepare_document(plan:&Value,formats:&BTreeSet<String>,memory:u64,cancel:&AtomicBool)->Result<(PreparedOffice,Value),String>{
 let b=&plan["body"];let plan_pin=plan["digest"].as_str().ok_or("E_INTEGRITY: original document plan digest")?;let blocks=b["document"]["blocks"].as_array().ok_or("E_TYPE: original document blocks")?;
 let mut packages=Vec::new();let mut retained=0u64;let mut projection=Value::Null;
 if formats.contains("xlsx"){
  let payload=json!({"authoredBlocks":blocks,"selectedOriginalPassages":b["actualSelectedOriginalPassages"].as_array().into_iter().flatten().map(|r|json!({"citation":r["actualCitation"],"sourceRoot":r["actualOriginalSourceRoot"],"sourceSha256":r["actualOriginalSourceSha256"],"sourceScopeDigest":r["actualOriginalSourceScopeDigest"],"originalByteSpan":r["actualOriginalByteSpan"],"originalTextSha256":r["actualOriginalTextSha256"],"documentBlockIndex":r["actualDocumentBlockIndex"]})).collect::<Vec<_>>(),"originalSourceInventory":b["actualOriginalSourceInventory"],"unresolvedContentRoles":b["actualUnresolvedRequestedContentRoles"].as_array().into_iter().flatten().map(|r|json!({"originalTopicText":r["actualOriginalTopicText"],"originalSpan":r["actualOriginalSpan"],"originalRole":r["actualOriginalRole"]})).collect::<Vec<_>>()});
  let mut extent=Extent{bytes:0,cap:memory/2,work:0};let tables=source_tables("Original document",&payload,plan_pin,&mut extent,cancel)?;let parts=ooxml::workbook(&tables)?;
  projection["xlsx"]=json!({"actualOriginalDocumentPlanSha256":plan_pin,"actualCanonicalSourceProjectionSha256":hash(payload.to_string().as_bytes()),"actualRelationalSourceTableCount":tables.len(),"actualExactOriginalDocumentBlockCount":blocks.len(),"sourceTruthIndependentlyEstablished":false});
  packages.push(("source-workbook.xlsx","application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",parts));
 }
 if formats.contains("pptx"){let(parts,layout)=ooxml::document_presentation(blocks,memory/2,cancel)?;projection["pptx"]=layout;packages.push(("source-presentation.pptx","application/vnd.openxmlformats-officedocument.presentationml.presentation",parts));}
 for(_,_,package)in &packages{retained=retained.saturating_add(package.iter().map(|(p,b)|(p.len()+b.len()+256)as u64).fold(0,u64::saturating_add));}if retained.saturating_mul(3)>memory{return Err(format!("E_RESOURCE: native source office package preparation needs {} bytes",retained.saturating_mul(3)));}
 Ok((PreparedOffice{packages,required_work:retained.saturating_mul(6),retained_bytes:retained},projection))
}
pub(super) fn encode_prepared(office:PreparedOffice,budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{let mut results=Vec::new();for(filename,mime,package)in office.packages{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native office encoding".into());}let bytes=ooxml::archive(package,budget,cancel)?;results.push(json!({"filename":filename,"mime":mime,"sha256":hash(&bytes),"bytes":bytes}));}Ok(results)}
pub(super) fn private_workbook(tables:&[Table],cancel:&AtomicBool)->Result<Vec<u8>,String>{let parts=ooxml::workbook(tables)?;let bytes=parts.iter().map(|(k,z)|k.len()+z.len()).sum::<usize>();if bytes>4<<20{return Err("E_RESOURCE: selected workbook package".into());}let mut budget=asterion_store::owned_inference::Budget::new(64<<20,50_000_000);ooxml::archive(parts,&mut budget,cancel)}
pub(super) fn encode_tables(objective:&str,tables:&[Table],budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut results=vec![];
 for (filename,mime,package) in [
  ("evidence-workbook.xlsx","application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",ooxml::workbook(tables)?),
  ("evidence-brief.pptx","application/vnd.openxmlformats-officedocument.presentationml.presentation",ooxml::presentation(objective,tables)?)]{
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native office encoding".into());}
   let bytes=ooxml::archive(package,budget,cancel)?;results.push(json!({"filename":filename,"mime":mime,"sha256":hash(&bytes),"bytes":bytes}));
 }
 Ok(results)
}
