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
fn short(s:&str,n:usize)->String{s.chars().take(n).collect()}
fn verified(receipt:&Value)->Result<Value,String>{
 let raw=receipt["payloadJson"].as_str().ok_or("E_EVIDENCE: exact service observation bytes")?;
 if receipt["schema"]!="asterion.control.integration-observation/1"||receipt["observedOnly"]!=true||receipt["externalEffectsAuthorized"]!=false||receipt["payloadSha256"]!=sha(raw){return Err("E_EVIDENCE: changed tool observation".into());}
 serde_json::from_str(raw).map_err(|e|e.to_string())
}
fn visible_fields(record:&Value)->Vec<(String,String)>{
 fn visit(record:&Value,path:&str,depth:usize,out:&mut Vec<(String,String)>){
  if depth>5||out.len()>=128{return;}if let Some(row)=record.as_object(){for(k,v)in row{
   if out.len()>=128{break;}if k.contains("token")||k.contains("secret")||k.contains("credential")||k=="definition"||k=="text"||k=="payloadJson"{continue;}
   let label=if path.is_empty(){k.replace('_'," ")}else{format!("{path}.{}",k.replace('_'," "))};
   if let Some(s)=v.as_str(){if s.len()<=250{out.push((label,s.into()));}}else if v.is_number()||v.is_boolean(){out.push((label,v.to_string()));}
   else if v.is_object(){visit(v,&label,depth+1,out);}
  }}
 }
 let mut out=vec![];visit(record,"",0,&mut out);out
}
fn passages(row:&Value,objective:&BTreeSet<String>)->Vec<String>{
 let Some(text)=row["text"].as_str()else{return vec![];};
 let mut candidates=vec![];
 for segment in text.split_inclusive(['.','!','?','\n']){let s=segment.trim();if s.is_empty(){continue;}
  let terms=words(s);let overlap=terms.intersection(objective).count();candidates.push((overlap,s.to_owned()));}
 candidates.sort_by(|a,b|b.0.cmp(&a.0));
 candidates.into_iter().take(3).map(|(_,s)|short(&s,700)).collect()
}
pub(crate) fn create(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_TYPE: original document objective")?;
 let receipts=q["observations"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: observed source inputs required")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["primitiveWork"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000000);
 let mut budget=asterion_store::owned_inference::Budget::new(memory,work);
 let mut blocks=vec![];let mut nodes=vec![];let mut cited=0usize;let mut missing=0usize;let mut hashes=vec![];
 let terms=words(objective);heading(&mut blocks,1,"Evidence and findings");paragraph(&mut blocks,format!("Original objective: {objective}"));paragraph(&mut blocks,"This document distinguishes observed service records and source passages from established world facts. Missing observations remain explicit.");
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
    cited+=1;count+=1;paragraph(&mut blocks,format!("Original content SHA-256: {}",row["content_sha256"].as_str().unwrap_or("not recorded")));
    for passage in passages(row,&terms){quote(&mut blocks,format!("[{citation}] {passage}"));}
   }
  }else if let Some(items)=payload["items"].as_array().or_else(||payload["candidates"].as_array()){
   paragraph(&mut blocks,format!("{} records returned.",items.len()));count=items.len();
   for row in items{let id=row["id"].as_str().or_else(||row["repo"].as_str()).unwrap_or("Observed record");heading(&mut blocks,3,short(id,180));
    for(k,v)in visible_fields(row){paragraph(&mut blocks,format!("{k}: {v}"));}
    if let Some(probes)=row["probes"].as_array(){paragraph(&mut blocks,format!("{} recorded probes.",probes.len()));if probes.is_empty(){missing+=1;paragraph(&mut blocks,"No observed performance probe for this candidate.");}
     for probe in probes{let facts=visible_fields(probe).into_iter().map(|(k,v)|format!("{k}: {v}")).collect::<Vec<_>>();if !facts.is_empty(){paragraph(&mut blocks,facts.join(" · "));}}}
   }
  }else{for(k,v)in visible_fields(&payload){paragraph(&mut blocks,format!("{k}: {v}"));count+=1;}}
  nodes.push(json!({"label":capability,"observedRecords":count,"sourceDigest":receipt["payloadSha256"]}));
 }
 for analysis in q["researchAnalyses"].as_array().into_iter().flatten(){
  let expected=analysis["sourceReceiptDigests"].as_array().ok_or("E_TYPE: original research analysis evidence")?;let mut subset=Vec::new();for digest in expected{let original=receipts.iter().find(|r|r.get("observation").unwrap_or(r)["payloadSha256"]==*digest).ok_or("E_EVIDENCE: research analysis not from report sources")?;subset.push(original.clone());}
  super::hybrid_workflow::hybrid_research::validate_result(analysis,&subset)?;
  heading(&mut blocks,2,"Attributed cross-source reasoning");paragraph(&mut blocks,"The following agreements and oppositions are meanings acquired by the native interpreter from original source spans, not independent proof of source truth.");
  for (kind,key) in [("Agreement","agreements"),("Opposition","oppositions")]{for finding in analysis[key].as_array().into_iter().flatten(){heading(&mut blocks,3,format!("{kind} across captured sources"));for group in ["witnesses","affirmedBy","deniedBy"]{for claim in finding[group].as_array().into_iter().flatten(){quote(&mut blocks,format!("{} — {}",claim["url"].as_str().unwrap_or("Unknown source"),claim["originalSpan"].as_str().unwrap_or("")));paragraph(&mut blocks,format!("Original source text SHA-256: {} · Receipt SHA-256: {}",claim["sourceTextSha256"].as_str().unwrap_or(""),claim["sourceReceiptSha256"].as_str().unwrap_or("")));}}}}
  if let Some(findings)=analysis["crossSourceSynthesis"]["findings"].as_array().filter(|v|!v.is_empty()){
   heading(&mut blocks,2,"What the sources jointly imply");paragraph(&mut blocks,"Each inference below was replayed against the cited source readings. A direct statement may disagree with a conclusion that follows under another source's rule. Neither path settles which source is true.");
   for finding in findings.iter().take(12){
    let sig=&finding["signature"];let args=sig["arguments"].as_array().into_iter().flatten().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ");
    let status=match finding["status"].as_str(){Some("direct-source-opposes-conditional-derivation")=>"Direct report contradicts a conditional inference",Some("conditional-derivations-oppose-one-another")=>"Different conditional proofs disagree",Some("direct-source-and-derivation-agree-in-polarity")=>"Direct report and conditional inference agree",_=>"Conditional inference only"};
    heading(&mut blocks,3,format!("{status}: {} ({args})",sig["predicate"].as_str().unwrap_or("source relation")));
    for direct in finding["actualDirectStatements"].as_array().into_iter().flatten().take(4){quote(&mut blocks,format!("Direct statement, {}: {}",direct["url"].as_str().unwrap_or("captured source"),short(direct["originalSpan"].as_str().unwrap_or(""),500)));}
    for proof in finding["actualConditionalProofs"].as_array().into_iter().flatten().take(3){let sign=if proof["negative"]==true{"denies"}else{"supports"};let basis=proof["originalSupports"].as_array().ok_or("E_EVIDENCE: original support for native derivation")?;
     paragraph(&mut blocks,format!("Conditional proof {sign} the relation using {} original statements.",basis.len()));
     for w in basis.iter().take(8){quote(&mut blocks,format!("{} in {}: {}",if w["kind"]=="rule"{"Rule"}else{"Premise"},w["url"].as_str().unwrap_or("captured source"),short(w["originalSpan"].as_str().unwrap_or(""),500)));}
     if basis.len()>8{paragraph(&mut blocks,format!("{} additional supports remain in the full native proof.",basis.len()-8));}
    }
   }
   if findings.len()>12{paragraph(&mut blocks,format!("{} other reconciled relations remain in the full source analysis.",findings.len()-12));}
  }
  for coverage in analysis["coverage"].as_array().into_iter().flatten(){paragraph(&mut blocks,format!("{}: {} admitted claims; {} unresolved source segments.",coverage["url"].as_str().unwrap_or(""),coverage["admittedClaims"],coverage["unresolved"]));}
 }
 heading(&mut blocks,2,"Evidence coverage and unresolved questions");
 paragraph(&mut blocks,format!("{} service observations; {} captured source passages with provenance; {} explicitly missing or failed observations.",receipts.len(),cited,missing));
 paragraph(&mut blocks,"The source objective and evidence are retained separately. The report does not authorize actions or certify an external claim.");
 let document=json!({"schema":"asterion.document/1","blocks":blocks});
 let program=json!({"schema":"asterion.codec/1","format":"docx","input":"document","maximumTextBytes":1<<20,"maximumParagraphs":8192,"maximumOutputBytes":4<<20});
 let text_bytes=blocks.iter().map(|b|b["text"].as_str().unwrap_or("").len()as u64).sum::<u64>();
 let xml_extent=blocks.iter().map(|b|160u64+b["text"].as_str().unwrap_or("").chars().map(|ch|match ch{'&'=>5,'<'|'>'=>4,'\r'=>5,'\t'=>44,'\n'=>43,_=>ch.len_utf8()as u64}).sum::<u64>()).sum::<u64>().saturating_add(16384);
 let office=super::integration_office::requested(objective);
 let prepared_office=if office{Some(super::integration_office::prepare(objective,receipts,memory.saturating_sub(budget.live_bytes),cancel)?)}else{None};let additional=prepared_office.as_ref().map_or(0,|p|p.required_work);if let Some(p)=&prepared_office{budget.reserve(p.retained_bytes).map_err(|e|e.to_string())?;}
 let required=2u64.saturating_mul(text_bytes).saturating_add(blocks.len()as u64).saturating_add(12u64.saturating_mul(xml_extent)).saturating_add(additional);
 if xml_extent>4<<20{return Err("E_RESOURCE: document exceeds existing owned output profile".into());}
 if work<required&&q["hybridRetainedCursor"]==true{return Ok(json!({"state":"suspended","blocker":{"kind":"primitive-grant","requestedPrimitiveWork":required,"requestedWorkspaceWork":required,"actualGrant":work,"basis":"source-derived conservative owned DOCX codec work extent"},"externalEffectsAuthorized":false,"publicationAuthorized":false}));}
 let encoded=asterion_store::owned_codec::encode(&program,&json!({"document":document}),&mut budget,cancel).map_err(|e|e.to_string())?;
 let mut md=String::new();for block in &blocks{let text=block["text"].as_str().unwrap_or("");match block["kind"].as_str(){Some("heading")=>{md.push_str(&"#".repeat(block["level"].as_u64().unwrap_or(1)as usize));md.push(' ');},Some("quote")=>md.push_str("> "),_=>{}}md.push_str(text);md.push_str("\n\n");}
 // The visual is derived from the observed source graph, not a fictional
 // picture. Each node represents one actual service receipt and digest.
 let h=180+nodes.len()*95;let mut svg=format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="{h}" viewBox="0 0 960 {h}"><rect width="960" height="{h}" fill="#f3f5fa"/><text x="40" y="46" font-family="sans-serif" font-size="26" fill="#192d4a">Source evidence map</text><rect x="40" y="80" rx="12" width="250" height="70" fill="#234a80"/><text x="60" y="110" font-family="sans-serif" font-size="18" fill="white">Original objective</text><text x="60" y="135" font-family="sans-serif" font-size="12" fill="white">Observed tool outputs</text>"##);
 for(i,node)in nodes.iter().enumerate(){let y=80+i*95;let label=escape(node["label"].as_str().unwrap_or("Source"));let digest=node["sourceDigest"].as_str().unwrap_or("");svg.push_str(&format!(r##"<path d="M290 115 H340 V{} H385" fill="none" stroke="#7186a4" stroke-width="2"/><rect x="385" y="{y}" rx="12" width="525" height="70" fill="white" stroke="#c6d1e0"/><text x="406" y="{}" font-family="sans-serif" font-size="17" fill="#192d4a">{label} · {} records</text><text x="406" y="{}" font-family="monospace" font-size="12" fill="#536782">SHA-256 {}</text>"##,y+35,y+27,node["observedRecords"],y+48,escape(digest)));}
 svg.push_str("</svg>");
 let mut artifacts=vec![json!({"filename":"evidence-report.docx","mime":encoded["mime"],"sha256":encoded["sha256"],"bytes":encoded["bytes"]["nativeBytes"]}),json!({"filename":"evidence-report.md","mime":"text/markdown","sha256":sha(&md),"source":md}),json!({"filename":"evidence-map.svg","mime":"image/svg+xml","sha256":sha(&svg),"source":svg})];
 if let Some(prepared)=prepared_office{budget.release(prepared.retained_bytes);artifacts.extend(super::integration_office::encode_prepared(prepared,&mut budget,cancel)?);}
 Ok(json!({"schema":"asterion.control.source-evidence-document/1","state":"native-document-created","originalObjective":objective,
  "sourceReceiptDigests":hashes,"document":document,"sourceGraph":nodes,"generatedArtifacts":artifacts,"actualEditableOfficeArtifactsEncoded":office,
 "actualConventionalDocumentEncoded":true,"visualEvidenceDerived":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"independentProfessionalQualityEstablished":false}))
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
 Ok(json!({"schema":"asterion.control.native-document-projection/1","state":"observed","originalArtifactSha256":expected,"originalSource":source,
 "documentSource": {"sourceRoot":source,"sourceRevision":expected,"sourceSha256":sha(projection),"sourceText":projection,"coverage":observed["native"],"kind":"original-document-projection"},
 "originalPackageFullyInterpreted":false,"externalEffectsAuthorized":false,"worldTruthEstablished":false}))
}
