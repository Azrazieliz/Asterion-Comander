//! Source-grounded document and visual authoring from actual integration
//! observations. Reuse Asterion Files' owned conventional document codec;
//! no second office engine, external model, or fabricated source.
use serde_json::{json,Value};use std::collections::BTreeSet;use std::sync::atomic::{AtomicBool,Ordering};
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn escape(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;")}
fn words(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>=3).map(str::to_lowercase).collect()}
fn heading(blocks:&mut Vec<Value>,level:u8,text:impl Into<String>){blocks.push(json!({"kind":"heading","level":level,"text":text.into()}));}
fn paragraph(blocks:&mut Vec<Value>,text:impl Into<String>){blocks.push(json!({"kind":"paragraph","text":text.into()}));}
fn quote(blocks:&mut Vec<Value>,text:impl Into<String>){blocks.push(json!({"kind":"quote","text":text.into()}));}
fn verified(receipt:&Value)->Result<Value,String>{
 let raw=receipt["payloadJson"].as_str().ok_or("E_EVIDENCE: exact service observation bytes")?;
 if receipt["schema"]!="asterion.control.integration-observation/1"||receipt["observedOnly"]!=true||receipt["externalEffectsAuthorized"]!=false||receipt["payloadSha256"]!=sha(raw){return Err("E_EVIDENCE: changed tool observation".into());}
 serde_json::from_str(raw).map_err(|e|e.to_string())
}
fn table(blocks:&mut Vec<Value>,headers:Vec<String>,rows:Vec<Vec<String>>){if !headers.is_empty()&&!rows.is_empty(){blocks.push(json!({"kind":"table","headers":headers,"rows":rows}));}}
fn field_table(blocks:&mut Vec<Value>,fields:Vec<(String,String)>){table(blocks,vec!["Original field".into(),"Observed value".into()],fields.into_iter().map(|(k,v)|vec![k,v]).collect());}
fn visible_fields(record:&Value)->Vec<(String,String)>{
 let mut out=vec![];let mut pending=vec![(String::new(),record)];
 while let Some((path,node))=pending.pop(){match node{
  Value::Object(row)=>for(k,v)in row.iter().rev(){
   if k.contains("token")||k.contains("secret")||k.contains("credential")||k=="definition"||k=="text"||k=="payloadJson"{continue;}
   let label=if path.is_empty(){k.replace('_'," ")}else{format!("{path}.{}",k.replace('_'," "))};
   pending.push((label,v));
  },Value::Array(rows)=>for(i,v)in rows.iter().enumerate().rev(){pending.push((format!("{path}[{}]",i+1),v));},
  Value::String(value)=>{if !path.is_empty(){out.push((path,value.clone()));}},
  Value::Bool(_)|Value::Number(_)=>{if !path.is_empty(){out.push((path,node.to_string()));}},_=>{}
 }}out
}
pub(super) fn block_extent(blocks:&[Value])->(u64,u64,u64){
 let mut text=0u64;let mut paragraphs=0u64;let mut xml=16384u64;
 let expand=|t:&str|t.chars().map(|ch|match ch{'&'=>5,'<'=>4,'>'=>4,'\r'=>5,'\t'=>44,'\n'=>43,_=>ch.len_utf8()as u64}).sum::<u64>();
 for block in blocks{if block["kind"]=="table"{
  let headers=block["headers"].as_array().map(Vec::as_slice).unwrap_or(&[]);let rows=block["rows"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  for cell in headers.iter().chain(rows.iter().flat_map(|r|r.as_array().into_iter().flatten())){let value=cell.as_str().unwrap_or("");text=text.saturating_add(value.len()as u64);xml=xml.saturating_add(expand(value)).saturating_add(256);paragraphs+=1;}
  paragraphs+=1;xml=xml.saturating_add(2048).saturating_add((rows.len()as u64+1).saturating_mul(64));
 }else{let value=block["text"].as_str().unwrap_or("");text=text.saturating_add(value.len()as u64);xml=xml.saturating_add(expand(value)).saturating_add(160);paragraphs+=1;}}
 (text,paragraphs,xml)
}
/// Retain whole, byte-exact selected passages and their original source
/// coordinates. A literal topic fallback is labeled as such, never as
/// independent semantic understanding or proof of the captured source.
fn passages(row:&Value,objective:&BTreeSet<String>)->(Vec<Value>,usize){
 let Some(text)=row["text"].as_str()else{return (vec![],0);};
 let mut candidates=vec![];let mut pos=0;
 for segment in text.split_inclusive(['.','!','?','\n']){
   let at=pos;pos+=segment.len();let raw=segment.trim();if raw.is_empty(){continue;}
   let a=at+segment.find(raw).unwrap_or(0);let b=a+raw.len();
   let terms=words(raw);let overlap=terms.intersection(objective).count();
   candidates.push((overlap,a,b));
 }
 let total=candidates.len();let any=candidates.iter().any(|(n,_,_)|*n>0);
 let selected=candidates.into_iter().enumerate().filter(|(i,(n,_,_))|if any{*n>0}else{*i==0}).map(|(_, (n,a,b))|json!({
   "actualOriginalSourceByteSpan":[a,b],"actualOriginalSourceText":&text[a..b],"actualSourceTextSha256":sha(&text[a..b]),
   "sourceTopicTermMatches":n,"actualSemanticRelevanceNotEstablished":true,"actualFallbackInitialPassage":!any
 })).collect();
 (selected,total)
}
fn report_pin(q:&Value,receipts:&[Value])->Result<String,String>{
 let mut source=Vec::new();for wrapper in receipts{
    let row=wrapper.get("observation").unwrap_or(wrapper);
    let raw=row["payloadJson"].as_str().ok_or("E_EVIDENCE: exact service observation bytes")?;
    if row["schema"]!="asterion.control.integration-observation/1"||row["observedOnly"]!=true||row["externalEffectsAuthorized"]!=false||row["payloadSha256"]!=sha(raw){return Err("E_EVIDENCE: changed tool observation".into());}
    source.push(json!([wrapper["sourceRoot"],row["payloadSha256"],row["requestId"],row["capability"],row["revision"]]));
 }
 asterion_store::operative::digest("control.source-evidence-document-inventory",&json!([q["objective"],q["sourceRoot"],source,q["researchAnalyses"]])).map_err(|e|e.to_string())
}
pub(crate) fn create(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut result=create_with_retained(q,None,cancel)?;
 if result["state"]=="suspended"{if let Some(row)=result.as_object_mut(){row.remove("nativeReportPlan");row.insert("actualOriginalReportCompositionRetained".into(),json!(false));}}
 Ok(result)
}
/// Ordinary source interaction can retain an already derived and source-bound
/// document plan across codec grants. The generic external primitive never
/// admits an arbitrary caller-supplied plan.
pub(super) fn create_with_retained(q:&Value,retained:Option<&Value>,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_TYPE: original document objective")?;
 let receipts=q["observations"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: observed source inputs required")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["primitiveWork"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000000);
 let original_pin=report_pin(q,receipts)?;
 let report_plan=if let Some(row)=retained{
    let b=&row["body"];if b["schema"]!="asterion.control.source-evidence-document-plan/1"||b["originalInputDigest"]!=original_pin||
       b["originalObjectiveSha256"]!=sha(objective)||b["externalEffectsAuthorized"]!=false||
       row["digest"]!=asterion_store::operative::digest("control.source-evidence-document-plan",b).map_err(|e|e.to_string())?{return Err("E_INTEGRITY: retained original evidence document plan changed".into());}
    row.clone()
 }else{
 let mut blocks=vec![];let mut nodes=vec![];let mut cited=0usize;let mut missing=0usize;let mut hashes=vec![];let mut passage_inventory=vec![];
 let terms=words(objective);blocks.push(json!({"kind":"title","text":"Evidence and findings"}));blocks.push(json!({"kind":"subtitle","text":format!("Original objective: {objective}")}));paragraph(&mut blocks,"This document distinguishes observed service records and source passages from established world facts. Missing observations remain explicit.");
 for (i,wrapper) in receipts.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: evidence document".into());}
  let receipt=wrapper.get("observation").unwrap_or(wrapper);let payload=verified(receipt)?;hashes.push(receipt["payloadSha256"].clone());
  let capability=receipt["capability"].as_str().unwrap_or("observed service");heading(&mut blocks,2,format!("{} · {}",i+1,capability.replace('.'," ")));
  paragraph(&mut blocks,format!("Observed request {} · service revision {} · payload SHA-256 {}",receipt["requestId"].as_str().unwrap_or(""),receipt["revision"].as_str().unwrap_or(""),receipt["payloadSha256"].as_str().unwrap_or("")));
  let mut count=0usize;
  let source_rows=if let Some(s)=payload["sources"].as_array(){s.clone()}else if payload["text"].is_string(){vec![payload.clone()]}else{vec![]};
  if !source_rows.is_empty(){
   for (j,row) in source_rows.iter().enumerate(){let citation=format!("S{}-{}",i+1,j+1);let url=row["source_url"].as_str().or_else(||row["original_url"].as_str()).unwrap_or("Source URL not recorded");
    heading(&mut blocks,3,format!("[{citation}] {}",row["title"].as_str().unwrap_or(url)));paragraph(&mut blocks,format!("Source: {url}"));
    if row["ok"]!=true{missing+=1;paragraph(&mut blocks,format!("Capture unavailable: {}",row["reason"].as_str().unwrap_or("No successful observation")));continue;}
    count+=1;paragraph(&mut blocks,format!("Original content SHA-256: {}",row["content_sha256"].as_str().unwrap_or("not recorded")));
    let (selected,total)=passages(row,&terms);cited+=selected.len();
    let fallback=selected.first().is_some_and(|p|p["actualFallbackInitialPassage"]==true);
    if fallback{paragraph(&mut blocks,"No literal objective-topic match was established for this capture; the initial original passage is an orientation excerpt, not a relevance conclusion.");}
    for passage in &selected{quote(&mut blocks,format!("[{citation}; bytes {}–{}] {}",passage["actualOriginalSourceByteSpan"][0],passage["actualOriginalSourceByteSpan"][1],passage["actualOriginalSourceText"].as_str().unwrap_or("")));}
    if total>selected.len(){paragraph(&mut blocks,format!("{} other original passages are retained in the source capture, not reproduced in this report.",total-selected.len()));}
    passage_inventory.push(json!({"citation":citation,"sourceReceiptSha256":receipt["payloadSha256"],"originalSourceUrl":url,"actualOriginalSourcePassageCount":total,"actualSelectedOriginalPassages":selected}));
   }
  }else if let Some(items)=payload["items"].as_array().or_else(||payload["candidates"].as_array()){
   paragraph(&mut blocks,format!("{} records returned.",items.len()));count=items.len();
   for row in items{let id=row["id"].as_str().or_else(||row["repo"].as_str()).unwrap_or("Observed record");heading(&mut blocks,3,id);
    field_table(&mut blocks,visible_fields(row));
    if let Some(probes)=row["probes"].as_array(){paragraph(&mut blocks,format!("{} recorded probes.",probes.len()));if probes.is_empty(){missing+=1;paragraph(&mut blocks,"No observed performance probe for this candidate.");}
     for probe in probes{field_table(&mut blocks,visible_fields(probe));}}
   }
  }else{let fields=visible_fields(&payload);count+=fields.len();field_table(&mut blocks,fields);}
  nodes.push(json!({"label":capability,"observedRecords":count,"sourceDigest":receipt["payloadSha256"]}));
 }
 for analysis in q["researchAnalyses"].as_array().into_iter().flatten(){
  let expected=analysis["sourceReceiptDigests"].as_array().ok_or("E_TYPE: original research analysis evidence")?;let mut subset=Vec::new();for digest in expected{let original=receipts.iter().find(|r|r.get("observation").unwrap_or(r)["payloadSha256"]==*digest).ok_or("E_EVIDENCE: research analysis not from report sources")?;subset.push(original.clone());}
  super::hybrid_workflow::hybrid_research::validate_result(analysis,&subset)?;
  heading(&mut blocks,2,"Attributed cross-source reasoning");paragraph(&mut blocks,"The following agreements and oppositions are meanings acquired by the native interpreter from original source spans, not independent proof of source truth.");
  for (kind,key) in [("Agreement","agreements"),("Opposition","oppositions")]{for finding in analysis[key].as_array().into_iter().flatten(){heading(&mut blocks,3,format!("{kind} across captured sources"));for group in ["witnesses","affirmedBy","deniedBy"]{for claim in finding[group].as_array().into_iter().flatten(){quote(&mut blocks,format!("{} — {}",claim["url"].as_str().unwrap_or("Unknown source"),claim["originalSpan"].as_str().unwrap_or("")));paragraph(&mut blocks,format!("Original source text SHA-256: {} · Receipt SHA-256: {}",claim["sourceTextSha256"].as_str().unwrap_or(""),claim["sourceReceiptSha256"].as_str().unwrap_or("")));}}}}
  if let Some(findings)=analysis["crossSourceSynthesis"]["findings"].as_array().filter(|v|!v.is_empty()){
   heading(&mut blocks,2,"What the sources jointly imply");paragraph(&mut blocks,"Each inference below was replayed against the cited source readings. A direct statement may disagree with a conclusion that follows under another source's rule. Neither path settles which source is true.");
   for finding in findings{
    let sig=&finding["signature"];let args=sig["arguments"].as_array().into_iter().flatten().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ");
    let status=match finding["status"].as_str(){Some("direct-source-opposes-conditional-derivation")=>"Direct report contradicts a conditional inference",Some("conditional-derivations-oppose-one-another")=>"Different conditional proofs disagree",Some("direct-source-and-derivation-agree-in-polarity")=>"Direct report and conditional inference agree",_=>"Conditional inference only"};
    heading(&mut blocks,3,format!("{status}: {} ({args})",sig["predicate"].as_str().unwrap_or("source relation")));
    for direct in finding["actualDirectStatements"].as_array().into_iter().flatten(){quote(&mut blocks,format!("Direct statement, {}: {}",direct["url"].as_str().unwrap_or("captured source"),direct["originalSpan"].as_str().unwrap_or("")));}
    for proof in finding["actualConditionalProofs"].as_array().into_iter().flatten(){let sign=if proof["negative"]==true{"denies"}else{"supports"};let basis=proof["originalSupports"].as_array().ok_or("E_EVIDENCE: original support for native derivation")?;
     paragraph(&mut blocks,format!("Conditional proof {sign} the relation using {} original statements.",basis.len()));
     for w in basis{quote(&mut blocks,format!("{} in {}: {}",if w["kind"]=="rule"{"Rule"}else{"Premise"},w["url"].as_str().unwrap_or("captured source"),w["originalSpan"].as_str().unwrap_or("")));}
    }
   }
  }
  for coverage in analysis["coverage"].as_array().into_iter().flatten(){paragraph(&mut blocks,format!("{}: {} admitted claims; {} unresolved source segments.",coverage["url"].as_str().unwrap_or(""),coverage["admittedClaims"],coverage["unresolved"]));}
 }
 heading(&mut blocks,2,"Evidence coverage and unresolved questions");
 paragraph(&mut blocks,format!("{} service observations; {} captured source passages with provenance; {} explicitly missing or failed observations.",receipts.len(),cited,missing));
 paragraph(&mut blocks,"The source objective and evidence are retained separately. The report does not authorize actions or certify an external claim.");
 let body=json!({"schema":"asterion.control.source-evidence-document-plan/1","originalInputDigest":original_pin,"originalObjectiveSha256":sha(objective),"actualSourceReceiptDigests":hashes,"actualSourceGraph":nodes,"actualOriginalPassageInventory":passage_inventory,"blocks":blocks,"externalEffectsAuthorized":false});
 let digest=asterion_store::operative::digest("control.source-evidence-document-plan",&body).map_err(|e|e.to_string())?;
 json!({"body":body,"digest":digest})
 };
 let body=&report_plan["body"];let blocks=body["blocks"].as_array().ok_or("E_INTEGRITY: actual original report blocks missing")?;
 let nodes=body["actualSourceGraph"].as_array().ok_or("E_INTEGRITY: original report source graph missing")?;let hashes=&body["actualSourceReceiptDigests"];
 let mut budget=asterion_store::owned_inference::Budget::new(memory,work);
 // Actual retained composition and its duplicate editable representation
 // must fit alongside the codec, not merely the compressed output bytes.
 let retained_extent=crate::cognition::workspace::json_wire_extent(&report_plan).saturating_mul(8);
 if retained_extent>memory{return Err(format!("E_RESOURCE: native original report plan needs {retained_extent} bytes"));}budget.reserve(retained_extent).map_err(|e|e.to_string())?;
 let (text_bytes,paragraph_count,xml_extent)=block_extent(blocks);
 let document=json!({"schema":"asterion.document/1","blocks":blocks});
 // The native codec accepts an exact measured document extent instead of
 // an old fixed maximum text/paragraph count independent of physical grant.
 let program=json!({"schema":"asterion.codec/1","format":"docx","input":"document","maximumTextBytes":text_bytes.max(1),"maximumParagraphs":paragraph_count.max(1),"maximumOutputBytes":xml_extent.max(1)});
 let office=super::integration_office::requested(objective);
 let prepared_office=if office{Some(super::integration_office::prepare(objective,receipts,memory.saturating_sub(budget.live_bytes),cancel)?)}else{None};let additional=prepared_office.as_ref().map_or(0,|p|p.required_work);if let Some(p)=&prepared_office{budget.reserve(p.retained_bytes).map_err(|e|e.to_string())?;}
 let required=2u64.saturating_mul(text_bytes).saturating_add(blocks.len()as u64).saturating_add(12u64.saturating_mul(xml_extent)).saturating_add(additional);
 if xml_extent.saturating_mul(12)>memory.saturating_sub(budget.live_bytes){
    if q["hybridRetainedCursor"]==true{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":budget.live_bytes.saturating_add(xml_extent.saturating_mul(12)),"basis":"exact retained source composition and conventional encoded document transport"},"nativeReportPlan":report_plan,"actualOriginalReportCompositionRetained":true,"externalEffectsAuthorized":false,"publicationAuthorized":false}));}
    return Err("E_RESOURCE: actual conventional document and transport exceed the available memory grant".into());
 }
 if work<required&&q["hybridRetainedCursor"]==true{return Ok(json!({"state":"suspended","blocker":{"kind":"primitive-grant","requestedPrimitiveWork":required,"requestedWorkspaceWork":required,"actualGrant":work,"basis":"source-derived conservative owned DOCX codec work extent"},"nativeReportPlan":report_plan,"actualOriginalReportCompositionRetained":true,"externalEffectsAuthorized":false,"publicationAuthorized":false}));}
 let encoded=asterion_store::owned_codec::encode(&program,&json!({"document":document}),&mut budget,cancel).map_err(|e|e.to_string())?;
 let mut md=String::new();let cell=|v:&Value|v.as_str().unwrap_or("").replace('|',"\\|").replace('\r',"").replace('\n',"<br>");
 for block in blocks{let text=block["text"].as_str().unwrap_or("");match block["kind"].as_str(){
  Some("title")=>{md.push_str("# ");md.push_str(text);},
  Some("subtitle")=>{md.push_str(text);},
  Some("heading")=>{md.push_str(&"#".repeat(block["level"].as_u64().unwrap_or(1)as usize));md.push(' ');md.push_str(text);},
  Some("quote")=>{md.push_str("> ");md.push_str(text);},
  Some("table")=>{if let Some(headers)=block["headers"].as_array(){md.push_str(&format!("| {} |\n| {} |\n",headers.iter().map(&cell).collect::<Vec<_>>().join(" | "),vec!["---";headers.len()].join(" | ")));for row in block["rows"].as_array().into_iter().flatten(){if let Some(cells)=row.as_array(){md.push_str(&format!("| {} |\n",cells.iter().map(&cell).collect::<Vec<_>>().join(" | ")));}}}},
  _=>md.push_str(text)
 }md.push_str("\n\n");}
 // The visual is derived from the observed source graph, not a fictional
 // picture. Each node represents one actual service receipt and digest.
 let h=180+nodes.len()*95;let mut svg=format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="{h}" viewBox="0 0 960 {h}"><rect width="960" height="{h}" fill="#f3f5fa"/><text x="40" y="46" font-family="sans-serif" font-size="26" fill="#192d4a">Source evidence map</text><rect x="40" y="80" rx="12" width="250" height="70" fill="#234a80"/><text x="60" y="110" font-family="sans-serif" font-size="18" fill="white">Original objective</text><text x="60" y="135" font-family="sans-serif" font-size="12" fill="white">Observed tool outputs</text>"##);
 for(i,node)in nodes.iter().enumerate(){let y=80+i*95;let label=escape(node["label"].as_str().unwrap_or("Source"));let digest=node["sourceDigest"].as_str().unwrap_or("");svg.push_str(&format!(r##"<path d="M290 115 H340 V{} H385" fill="none" stroke="#7186a4" stroke-width="2"/><rect x="385" y="{y}" rx="12" width="525" height="70" fill="white" stroke="#c6d1e0"/><text x="406" y="{}" font-family="sans-serif" font-size="17" fill="#192d4a">{label} · {} records</text><text x="406" y="{}" font-family="monospace" font-size="12" fill="#536782">SHA-256 {}</text>"##,y+35,y+27,node["observedRecords"],y+48,escape(digest)));}
 svg.push_str("</svg>");
 let mut artifacts=vec![json!({"filename":"evidence-report.docx","mime":encoded["mime"],"sha256":encoded["sha256"],"bytes":encoded["bytes"]["nativeBytes"]}),json!({"filename":"evidence-report.md","mime":"text/markdown","sha256":sha(&md),"source":md}),json!({"filename":"evidence-map.svg","mime":"image/svg+xml","sha256":sha(&svg),"source":svg})];
 if let Some(prepared)=prepared_office{budget.release(prepared.retained_bytes);artifacts.extend(super::integration_office::encode_prepared(prepared,&mut budget,cancel)?);}
 Ok(json!({"schema":"asterion.control.source-evidence-document/1","state":"native-document-created","originalObjective":objective,
  "sourceReceiptDigests":hashes,"document":document,"sourceGraph":nodes,"actualOriginalPassageSelectionInventory":body["actualOriginalPassageInventory"],"actualOriginalCompositionPlanDigest":report_plan["digest"],"generatedArtifacts":artifacts,"actualEditableOfficeArtifactsEncoded":office,
 "actualConventionalDocumentEncoded":true,"visualEvidenceDerived":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"independentProfessionalQualityEstablished":false}))
}

// The exact native main-body source remains first and byte-identical.
 // Materialize a second explicitly attributed structural view only from
 // declared header and exact original cell spans, so ordinary text-backed
 // document queries no longer lose table row/column semantics at the host.
fn docx_structural_text(projection:&str,coverage:&Value,memory:u64,c:&AtomicBool)->Result<(String,Value),String>{
 let mut out=projection.to_owned();let mut emitted=Vec::new();let mut unresolved=Vec::new();
 for table in coverage["documentCoverage"]["actualStructuredTableProjections"].as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original document table projection".into());}
  let ordinal=&table["tableOrdinal"];
  let Some(rows)=table["observedRows"].as_array().filter(|v|v.len()>=2)else{unresolved.push(ordinal.clone());continue;};
  if table["mergedOrComplexGridGeometryUnresolved"]!=false||rows[0]["declaredRepeatedHeader"]!=true{unresolved.push(ordinal.clone());continue;}
  let cells=|row:&Value|->Option<Vec<String>>{row["cells"].as_array()?.iter().map(|cell|{
    let range=&cell["projectedTextSpan"];let a=usize::try_from(range[0].as_u64()?).ok()?;let b=usize::try_from(range[1].as_u64()?).ok()?;
    // The projected leading paragraph separator is not cell content.
    let value=projection.get(a..b)?.trim_start_matches('\n');
    if value.contains(['\n','\r']){return None;}Some(value.replace('|',"\\|"))
  }).collect()};
  let Some(headers)=cells(&rows[0]).filter(|v|!v.is_empty()&&v.iter().all(|s|!s.trim().is_empty()))else{unresolved.push(ordinal.clone());continue;};
  let Some(body)=rows[1..].iter().map(cells).collect::<Option<Vec<_>>>()else{unresolved.push(ordinal.clone());continue;};
  if body.iter().any(|r|r.len()!=headers.len()){unresolved.push(ordinal.clone());continue;}
  let mut display=format!("\n\n[Native structural projection of original DOCX table {}. Header is explicitly declared in the original document.]\n| {} |\n| {} |\n",ordinal,headers.join(" | "),vec!["---";headers.len()].join(" | "));
  for row in body{display.push_str(&format!("| {} |\n",row.join(" | ")));}
  if (out.len()as u64).saturating_add(display.len()as u64).saturating_mul(4)>memory/2{unresolved.push(ordinal.clone());continue;}
  let start=out.len();out.push_str(&display);emitted.push(json!({"originalTableOrdinal":ordinal,"derivedProjectionByteSpan":[start,out.len()],"actualOriginalTableXmlSpan":table["sourceDocumentXmlByteSpan"],"actualOriginalRows":rows.len(),"actualOriginalColumnCount":headers.len()}));
 }
 Ok((out,json!({"actualOriginalLiteralMainBodySha256":sha(projection),"actualOriginalLiteralMainBodyByteExtent":projection.len(),"actualSourceTableProjectionSpans":emitted,"unresolvedOriginalTableOrdinals":unresolved,"derivedStructuralFormattingNotOriginalText":true})))
}
/// Decode an authorized original document with Asterion Files' installed
/// conventional source reader. The exact projection becomes a candidate
/// document source for the existing native document understanding engine.
pub(crate) fn read_document(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mime=q["mime"].as_str().ok_or("E_TYPE: original document MIME")?;
 if !matches!(mime,"application/vnd.openxmlformats-officedocument.wordprocessingml.document"|"text/plain"|"text/markdown"|"text/csv"){return Err("E_TYPE: use the original reviewed PDF or specialist document mechanism for this format".into());}
 let source=q["sourceRoot"].as_str().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original document source")?;
 let bytes=q["bytes"].as_array().ok_or("E_TYPE: original document bytes")?;
 let expected=q["sha256"].as_str().ok_or("E_EVIDENCE: original document digest")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["work"].as_u64().unwrap_or(10_000_000);
 if (bytes.len()as u64).saturating_mul(16)>memory{return Err("E_RESOURCE: original document extent".into());}
 let raw=bytes.iter().map(|b|b.as_u64().filter(|v|*v<=255).map(|v|v as u8).ok_or("E_TYPE: exact document byte")).collect::<Result<Vec<_>,_>>()?;
 if asterion_store::persistence::hash(&raw)!=expected{return Err("E_EVIDENCE: original document bytes changed".into());}
 let program=json!({"schema":"asterion.codec/1","format":"text-original","maximumDocumentXmlBytes":memory/16});
 let mut budget=asterion_store::owned_inference::Budget::new(memory,work);
 let observed=asterion_store::owned_codec::decode(&program,&json!({"bytes":{"nativeBytes":bytes},"sourceMime":mime}),&mut budget,cancel).map_err(|e|e.to_string())?;
 if observed["sourceSha256"]!=expected{return Err("E_EVIDENCE: decoded document identity changed".into());}
 let projection=observed["text"].as_str().ok_or("E_TYPE: original document projection")?;
 let mut coverage=observed["native"].clone();
 let (text,table_projection)=if mime=="application/vnd.openxmlformats-officedocument.wordprocessingml.document"{docx_structural_text(projection,&coverage,memory,cancel)?}else{(projection.to_owned(),Value::Null)};
 if !table_projection.is_null(){coverage["actualSourceDerivedStructuralProjection"]=table_projection;}
 Ok(json!({"schema":"asterion.control.native-document-projection/1","state":"observed","originalArtifactSha256":expected,"originalSource":source,
 "documentSource": {"sourceRoot":source,"sourceRevision":expected,"sourceSha256":sha(&text),"sourceText":text,"coverage":coverage,"kind":"original-document-projection"},
 "originalPackageFullyInterpreted":false,"externalEffectsAuthorized":false,"worldTruthEstablished":false}))
}
