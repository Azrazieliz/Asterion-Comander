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

// Derive a reusable visual argument program from the independently closed
// native proof/claim graph. The original source claims remain unchanged; graph
// grouping is an explanatory design choice, not a causal or logical inference.
fn argument_visual_program(answer:&Value,c:&AtomicBool)->Option<Value>{
 let plan=&answer["argumentPlan"];
 if plan["schema"]!="asterion.control.native-semantic-argument-plan/1"||plan["sourceTruthNotAltered"]!=true{return None;}
 let claims=plan["claims"].as_array()?;
 let relations=plan["logicalAndRhetoricalEdges"].as_array()?;
 if claims.len()<3||claims.len()>36||relations.len()>180{return None;}
 let mut nodes=Vec::new();let mut edges=Vec::new();
 for(i,claim)in claims.iter().enumerate(){if c.load(Ordering::Acquire){return None;}let label=claim["text"].as_str().filter(|v|!v.trim().is_empty()&&v.chars().count()<=700)?;
  if !claim["atom"].is_object(){return None;}
  nodes.push(json!({"id":i,"exactOriginalClaimText":label,"originalClaimPointer":format!("/answers/argumentPlan/claims/{i}"),"originalAtom":claim["atom"],"actualProofPathSlots":claim["proofPath"].as_array().into_iter().flatten().filter_map(|v|v["slot"].as_u64()).collect::<Vec<_>>(),"actualOriginalEvidenceBeliefIds":claim["evidence"].as_array().into_iter().flatten().filter_map(|v|v["belief"].as_str()).collect::<Vec<_>>(),"nativeCausalTruthNotInferred":true}));
 }
 for(i,e)in relations.iter().enumerate(){if c.load(Ordering::Acquire){return None;}
  let(a,b)=(e["from"].as_u64()?as usize,e["to"].as_u64()?as usize); if a>=nodes.len()||b>=nodes.len()||a==b{return None;}
  let kind=e["kind"].as_str()?;
  let weight=match kind{"contradictory-source-polarity"=>4u64,"shared-verified-proof-dependency"=>3,"shared-proof-witness"=>2,"shared-topic-participant"=>1,_=>0};
  if weight==0{return None;}
  edges.push(json!({"id":i,"from":a,"to":b,"kind":kind,"originalRelationPointer":format!("/answers/argumentPlan/logicalAndRhetoricalEdges/{i}"),"actualOriginalRelation":e,"explanatoryGroupingWeight":weight,"causalDirectionNotInferred":true}));
 }
 if edges.len()<2{return None;}
 // Weighted undirected evidence affinity. Each cluster is a bounded visual
 // narrative group with exact source claim indices. Cross-cluster links are
 // consumed separately so no original relation silently disappears.
 let mut affinity=vec![vec![0u64;nodes.len()];nodes.len()];
 for e in &edges{let a=e["from"].as_u64()?as usize;let b=e["to"].as_u64()?as usize;let w=e["explanatoryGroupingWeight"].as_u64()?;affinity[a][b]+=w;affinity[b][a]+=w;}
 let mut remaining=(0..nodes.len()).collect::<BTreeSet<_>>();let mut groups=Vec::<Vec<usize>>::new();
 while !remaining.is_empty(){
  if c.load(Ordering::Acquire){return None;}
  let seed=*remaining.iter().max_by_key(|&&i|(remaining.iter().map(|&j|affinity[i][j]).sum::<u64>(),std::cmp::Reverse(i)))?;remaining.remove(&seed);
  let mut group=vec![seed];
  while group.len()<6&&!remaining.is_empty(){let Some(&next)=remaining.iter().max_by_key(|&&i|(group.iter().map(|&j|affinity[i][j]).sum::<u64>(),std::cmp::Reverse(i)))else{break;};
   let connected=group.iter().map(|&j|affinity[next][j]).sum::<u64>();
   if connected==0{break;}remaining.remove(&next);group.push(next);
  }
  groups.push(group);
 }
 // Disconnected isolated claims share a neutral continuation panel, not a
 // fabricated semantic connection.
 let mut compact=Vec::<Vec<usize>>::new();let mut isolated=Vec::new();for row in groups{if row.len()==1{isolated.extend(row);}else{compact.push(row);}}
 for chunk in isolated.chunks(6){compact.push(chunk.to_vec());}
 let mut group_of=vec![0usize;nodes.len()];for(i,group)in compact.iter().enumerate(){for &n in group{group_of[n]=i;}}
 let panels=compact.iter().enumerate().map(|(i,g)|json!({"id":i,"sourceClaimIds":g,"localRelationIds":edges.iter().filter(|e|group_of[e["from"].as_u64().unwrap()as usize]==i&&group_of[e["to"].as_u64().unwrap()as usize]==i).map(|e|e["id"].clone()).collect::<Vec<_>>(),"sourceGroupingIsVisualExplanationNotNewClaim":true})).collect::<Vec<_>>();
 let bridges=edges.iter().filter(|e|group_of[e["from"].as_u64().unwrap()as usize]!=group_of[e["to"].as_u64().unwrap()as usize]).map(|e|json!({"relationId":e["id"],"firstPanel":group_of[e["from"].as_u64().unwrap()as usize],"secondPanel":group_of[e["to"].as_u64().unwrap()as usize],"actualOriginalRelationPointer":e["originalRelationPointer"]})).collect::<Vec<_>>();
 Some(json!({"schema":"asterion.control.native-argument-visual-program/1","originalObjective":plan["originalObjective"],"nodes":nodes,"edges":edges,"narrativePanels":panels,"crossPanelRelationLinks":bridges,"allOriginalArgumentClaimsAndEdgesRepresented":true,"visualGroupingIsExplanatoryNotInferredMeaning":true,"causalRelationsInferred":false,"actualRenderingEstablished":false,"externalEffectsAuthorized":false}))
}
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
 let argument_visual=argument_visual_program(&s.answers,c);
 let original_answer_digest=crate::voice::scorer::sha256(serde_json::to_string(&original).ok()?.as_bytes());let lineage=json!({"schema":"asterion.control.semantic-publication-lineage/1","sourceRoot":s.source,"sourceRoots":roots,"originalObjective":s.text,"originalObjectiveSha256":crate::voice::scorer::sha256(s.text.as_bytes()),"originalAnswerSha256":original_answer_digest,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"sourceTrace":trace_rows,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"coordinatedArgumentVisualProgram":argument_visual,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"actualEvidenceClosureVerified":true,"worldTruthEstablished":false,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 let title=s.text.chars().take(150).collect::<String>();let held=super::super::engineering::resident_bytes(&encode(s).ok()?).ok()?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20).checked_sub(held)?;let mut child=grant.clone();child["memoryBytes"]=json!(memory);child["work"]=json!(budget);let request=json!({"objective":s.text,"originalRequest":s.text,"sourceRoot":s.source,"source":{"kind":"editorial-publication","title":title,"prose":copy},"grant":child});
 let features=["warm palette","cool palette","dark background","light background","compact design","spacious design","serif typography","sans-serif typography","angular forms","smooth forms","restrained forms","expressive forms"].iter().map(|v|v.to_string()).collect::<Vec<_>>();let mut author=super::dialogue::author_visual_nominal_orders(s,&features);author["actualSourceAppearanceBasis"]=super::semantic_scene_creation::appearance_basis(s);author["visualMechanismCompetence"]=super::visual_render_review::competence_hint(s,&copy,&s.text);let candidate=super::super::engineering::visual_document::compose_semantic_publication(&request,c,&lineage,&author).ok()?;let work=candidate["workspaceWorkCharged"].as_u64()?;
 if work>budget||candidate["actualDocumentSourceCreated"]!=true||candidate["sourceRoot"]!=s.source||candidate["actualVisualRenderedInThisRequest"]!=false||candidate["externalEffectsAuthorized"]!=false{return None;}
 Some((json!({"schema":"asterion.control.native-conversation-publication/1","sourceRoot":s.source,"originalObjectiveSha256":lineage["originalObjectiveSha256"],"sourceTrace":trace_rows,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"coordinatedArgumentVisualProgram":argument_visual,"candidate":candidate,"sourceAnswerPreserved":true,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}),work))
}
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,c:&AtomicBool){if let Some((v,work))=derive(s,grant,budget,c){if c.load(Ordering::Acquire)||super::super::engineering::resident_bytes(&v).map_or(true,|n|n>512<<10){return;}s.answers["nativePublication"]=v;experience(s,"visual.native-semantic-publication",work,Some(true),Value::Null);}}
