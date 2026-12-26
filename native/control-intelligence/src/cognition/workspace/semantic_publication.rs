//! Turn an actual native, source-grounded narrative into a coordinated editable
//! publication without fabricating a source document or changing the answer.
use super::*;
use std::collections::BTreeSet;
fn qualified_request(text:&str)->bool{
 let words=text.to_lowercase().split(|c:char|!c.is_alphabetic()).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();
 let creation=words.iter().take(6).any(|w|matches!(w.as_str(),"write"|"compose"|"draft"|"create"|"make"|"prepare"|"produce"|"develop"|"design"|"generate"|"outline"));
 let document=words.iter().any(|w|matches!(w.as_str(),"document"|"publication"|"presentation"|"deck"|"slides"|"handbook"|"booklet"|"report"|"guide"|"manual"|"essay"|"proposal"));
 creation&&document&&!words.windows(2).any(|v|matches!(v,[a,b]if matches!(a.as_str(),"no"|"without"|"avoid"|"not")&&matches!(b.as_str(),"document"|"publication"|"file"|"slides"|"report")))
}
fn trace(root:&Value,p:&str)->Option<Value>{Some(json!({"pointer":p,"originalValue":root.pointer(p)?}))}
fn sanitized_line(text:&str)->String{text.split_whitespace().collect::<Vec<_>>().join(" ")}
fn derive(s:&Interaction,grant:&Value,budget:u64,c:&AtomicBool)->Option<(Value,u64)>{
 if s.phase!="done"||!qualified_request(&s.text)||s.answers["nativePublication"].is_object()||s.answers["candidate"]["actualDocumentSourceCreated"]==true||s.text.len()>4096||budget<256{return None;}
 if s.answers["status"]!="source-grounded-long-form-synthesis"||s.answers["actualEvidenceClosureVerified"]!=true||s.answers["allHypothesesMarkedConditional"]!=true{return None;}
 let sections=s.answers["sections"].as_array().filter(|v|!v.is_empty()&&v.len()<=24)?;
 let mut roots=BTreeSet::<String>::new();roots.insert(s.source.clone());let mut trace_rows=Vec::<Value>::new();let mut blocks=Vec::<Value>::new();let mut copy=String::new();
 let original=json!({"answers":s.answers,"meaning":s.meaning,"plan":s.plan,"capabilityPlans":s.capability_plans});
 let mut append=|pointer:String,display:String,kind:&str|->Option<()>{if display.trim().is_empty()||display.len()>8192||copy.len().saturating_add(display.len())>65_000{return None;}
  if !copy.is_empty(){copy.push('\n');}let start=copy.len();copy.push_str(&display);let end=copy.len();trace_rows.push(trace(&original,&pointer)?);blocks.push(json!({"kind":kind,"copyByteSpan":[start,end],"copyText":display,"answerPointer":pointer}));Some(())};
 for (i,section) in sections.iter().enumerate(){if c.load(Ordering::Acquire){return None;}let title=section["title"].as_str().filter(|v|!v.trim().is_empty())?;append(format!("/answers/sections/{i}/title"),format!("## {}",sanitized_line(title)),"derived-native-section-title")?;
  for(j,p)in section["paragraphs"].as_array()?.iter().enumerate(){let text=p.as_str()?;append(format!("/answers/sections/{i}/paragraphs/{j}"),sanitized_line(text),"native-argument-paragraph")?;}
 }
 drop(append);
 if copy.len()<40||blocks.len()>180||trace_rows.len()>180{return None;}
 // Recheck each authored paragraph against its exact original semantic result;
 // normalization is whitespace only, never interpretation of new claims.
 for b in &blocks{let span=b["copyByteSpan"].as_array()?;let(actual_start,actual_end)=(span.first()?.as_u64()?as usize,span.get(1)?.as_u64()?as usize);let actual=copy.get(actual_start..actual_end)?;let original_text=original.pointer(b["answerPointer"].as_str()?)?.as_str()?;let expected=if b["kind"]=="derived-native-section-title"{format!("## {}",sanitized_line(original_text))}else{sanitized_line(original_text)};if actual!=expected||b["copyText"]!=actual{return None;}}
 fn collect(v:&Value,roots:&mut BTreeSet<String>,d:u8){if d>8||roots.len()>64{return;}match v{Value::Object(o)=>for(k,v)in o{if matches!(k.as_str(),"sourceRoots"|"sources"|"supportSources"|"constraintSources"|"actualObservationRoots") {roots.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|x.len()<=512).map(str::to_owned));}else if matches!(k.as_str(),"source"|"originalSource"|"sourceRoot"){if let Some(x)=v.as_str().filter(|x|x.len()<=512){roots.insert(x.to_owned());}}else{collect(v,roots,d+1);}},Value::Array(a)=>for v in a.iter().take(128){collect(v,roots,d+1)},_=>{}}}
 collect(&s.answers["argumentPlan"],&mut roots,0);
 let visual=&s.answers["visualAugmentation"];let visual_valid=visual["actualAnswerTraceIndependentlyRechecked"]==true&&visual["sourceRoot"]==s.source&&visual["sourceWorldTruthInferred"]==false&&visual["sourceTrace"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|v|v["pointer"].as_str().and_then(|p|original.pointer(p)).is_some_and(|a|*a==v["originalValue"])));
 let representation=if visual_valid{json!({"representation":visual["selectedRepresentation"],"sourceTrace":visual["sourceTrace"],"actualSourceTraceVerified":true,"sourceWorldTruthInferred":false})}else{Value::Null};
 let original_answer_digest=crate::voice::scorer::sha256(serde_json::to_string(&original).ok()?.as_bytes());let lineage=json!({"schema":"asterion.control.semantic-publication-lineage/1","sourceRoot":s.source,"sourceRoots":roots,"originalObjective":s.text,"originalObjectiveSha256":crate::voice::scorer::sha256(s.text.as_bytes()),"originalAnswerSha256":original_answer_digest,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"sourceTrace":trace_rows,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"actualEvidenceClosureVerified":true,"worldTruthEstablished":false,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 let title=s.text.chars().take(150).collect::<String>();let held=super::super::engineering::resident_bytes(&encode(s).ok()?).ok()?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20).checked_sub(held)?;let mut child=grant.clone();child["memoryBytes"]=json!(memory);child["work"]=json!(budget);let request=json!({"objective":s.text,"originalRequest":s.text,"sourceRoot":s.source,"source":{"kind":"editorial-publication","title":title,"prose":copy},"grant":child});
 let features=["warm palette","cool palette","dark background","light background","compact design","spacious design","serif typography","sans-serif typography","angular forms","smooth forms","restrained forms","expressive forms"].iter().map(|v|v.to_string()).collect::<Vec<_>>();let mut author=super::dialogue::author_visual_nominal_orders(s,&features);author["actualSourceAppearanceBasis"]=super::semantic_scene_creation::appearance_basis(s);let candidate=super::super::engineering::visual_document::compose_semantic_publication(&request,c,&lineage,&author).ok()?;let work=candidate["workspaceWorkCharged"].as_u64()?;
 if work>budget||candidate["actualDocumentSourceCreated"]!=true||candidate["sourceRoot"]!=s.source||candidate["actualVisualRenderedInThisRequest"]!=false||candidate["externalEffectsAuthorized"]!=false{return None;}
 Some((json!({"schema":"asterion.control.native-conversation-publication/1","sourceRoot":s.source,"originalObjectiveSha256":lineage["originalObjectiveSha256"],"sourceTrace":trace_rows,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"candidate":candidate,"sourceAnswerPreserved":true,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}),work))
}
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,c:&AtomicBool){if let Some((v,work))=derive(s,grant,budget,c){if c.load(Ordering::Acquire)||super::super::engineering::resident_bytes(&v).map_or(true,|n|n>512<<10){return;}s.answers["nativePublication"]=v;experience(s,"visual.native-semantic-publication",work,Some(true),Value::Null);}}
