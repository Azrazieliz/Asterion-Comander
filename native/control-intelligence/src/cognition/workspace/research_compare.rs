//! The native document reader turns real crawler observations into an
//! attributed claim graph. Cross-source agreement/opposition is calculated
//! over independently admitted meanings, not keyword counts or invented facts.
use super::*;
fn retained(s:&Interaction)->Vec<Value>{
 if s.discourse["lastEvidenceObservationKind"]=="skill"{s.discourse["lastIntegrationSkillRun"]["run"]["observations"].as_array().cloned().unwrap_or_default()}else{s.discourse["lastIntegrationObservation"].get("receipt").cloned().map(|r|vec![r]).unwrap_or_default()}
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let lower=s.text.to_lowercase();let words=lower.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();
 if !["sources","citations","articles","pages","research"].iter().any(|v|words.contains(v))||!["compare","claims","agree","agreement","disagree","disagreement","contradictions","conflict","conflicts"].iter().any(|v|words.contains(v)){return Ok(false);}
 let mut sources=BTreeMap::<String,Value>::new();let mut failures=vec![];
 for item in retained(s){let receipt=item.get("observation").unwrap_or(&item);
  if receipt["schema"]!="asterion.control.integration-observation/1"||receipt["observedOnly"]!=true||receipt["externalEffectsAuthorized"]!=false||!matches!(receipt["capability"].as_str(),Some("crawler.research"|"crawler.capture")){continue;}
  let Some(raw)=receipt["payloadJson"].as_str().filter(|v|v.len()<=180000)else{continue;};if receipt["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){continue;}
  let Ok(payload)=serde_json::from_str::<Value>(raw)else{continue;};let captures=if receipt["capability"]=="crawler.capture"{vec![payload]}else{payload["sources"].as_array().cloned().unwrap_or_default()};
  for capture in captures{if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: native source comparison".into());}
   if capture["ok"]!=true{failures.push(json!({"url":capture["original_url"],"sourceReceipt":receipt["payloadSha256"],"reason":capture["reason"]}));continue;}
   let(Some(url),Some(content),Some(text))=(capture["source_url"].as_str().or_else(||capture["original_url"].as_str()),capture["content_sha256"].as_str(),capture["text"].as_str())else{continue;};
   if !url.starts_with("https://")||content.len()!=64||!content.bytes().all(|c|c.is_ascii_hexdigit())||text.trim().is_empty(){continue;}
   let sha=asterion_store::persistence::hash(text.as_bytes());let source=format!("crawler-source:{}",digest("control.original-captured-source",&json!({"url":url,"content":content,"text":sha}))?);
   sources.entry(url.into()).or_insert_with(||json!({"url":url,"sourceRoot":source,"sourceRevision":content,"sourceSha256":sha,"sourceText":text,"receiptSha256":receipt["payloadSha256"],"citation":capture["citation_id"]}));
  }
 }
 if sources.len()<2||sources.len()>16{return Ok(false);}
 let source_rows=sources.into_values().collect::<Vec<_>>();if crate::cognition::engineering::resident_bytes(&json!(source_rows))?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){return Ok(false);}
 s.meaning=json!({"act":"native-research-claim-comparison","composition":"original-crawler-document-comparison/1","utteranceSource":s.source,"operandSources":source_rows.iter().filter_map(|v|v["sourceRoot"].as_str()).collect::<Vec<_>>()});
 s.answers=json!({"status":"research-claim-comparison-running","schema":"asterion.control.research-claim-comparison/1","sourceRows":source_rows,"failures":failures,"nextSource":0,"claims":[],"coverage":[],"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
 s.pending=None;s.blocker=Value::Null;s.phase="research-claim-comparison".into();Ok(true)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
 let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
 let index=s.answers["nextSource"].as_u64().ok_or("E_SCOPE: original captured source cursor")?as usize;let count=s.answers["sourceRows"].as_array().ok_or("E_SCOPE: original source rows")?.len();
 if index>=count{return finish(s,cancel);}
 let source=&s.answers["sourceRows"][index];let budget=json!({"memoryBytes":available,"work":grant["work"].as_u64().unwrap_or(10000)});
 let q=if let Some(cp)=&s.pending{json!({"operation":"cognition.language.document.acquire","checkpoint":cp,"grant":budget})}else{json!({"operation":"cognition.language.document.acquire","sourceRoot":source["sourceRoot"],"sourceRevision":source["sourceRevision"],"sourceSha256":source["sourceSha256"],"sourceText":source["sourceText"],"language":s.language,"model":s.model,"grant":budget})};
 let out=language::execute_cancelable(&q,cancel)?;let used=out["progress"]["workThisGrant"].as_u64().ok_or("E_EVIDENCE: research document receipt missing")?;
 if used>grant["work"].as_u64().unwrap_or(10000){return Err("E_RESOURCE: research acquisition exceeded grant".into());}
 if out["complete"]!=true{s.pending=Some(out["checkpoint"].clone());s.blocker=out["blocker"].clone();crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);experience(s,"research.source-structural-acquisition",used,None,Value::Null);return Ok(());}
 let original=source["sourceText"].as_str().ok_or("E_EVIDENCE: exact source text")?;let mut claims=vec![];
 for fact in out["facts"].as_array().into_iter().flatten(){let Ok(f)=serde_json::from_value::<Fact>(fact.clone())else{continue;};if f.epistemic!=Epistemic::Hypothesis||!f.sources.iter().any(|root|source["sourceRoot"]==root.as_str()){continue;}
  let Some(record)=out["records"].as_array().into_iter().flatten().find(|r|r["factIds"].as_array().is_some_and(|ids|ids.iter().any(|id|id==f.id.as_str())))else{continue;};
  let (Some(a),Some(b))=(record["byteStart"].as_u64(),record["byteEnd"].as_u64())else{continue;};let Some(span)=original.get(a as usize..b as usize)else{continue;};
  claims.push(json!({"atom":f.atom,"factId":f.id,"sourceRoot":source["sourceRoot"],"url":source["url"],"citation":source["citation"],"sourceTextSha256":source["sourceSha256"],"sourceSpan":[a,b],"originalSpan":span,"sourceReceiptSha256":source["receiptSha256"]}));
 }
 let coverage=json!({"sourceRoot":source["sourceRoot"],"url":source["url"],"segments":out["progress"]["segmentsTotal"],"unresolved":out["progress"]["unresolvedSegments"],"admittedClaims":claims.len()});
 s.answers["claims"].as_array_mut().ok_or("E_TYPE: source claims")?.extend(claims);s.answers["coverage"].as_array_mut().ok_or("E_TYPE: source coverage")?.push(coverage);s.answers["nextSource"]=json!(index+1);s.pending=None;s.blocker=Value::Null;experience(s,"research.source-structural-acquisition",used,Some(true),Value::Null);if index+1==count{finish(s,cancel)?;}Ok(())
}
fn finish(s:&mut Interaction,cancel:&AtomicBool)->Result<(),String>{
 let claims=s.answers["claims"].as_array().ok_or("E_TYPE: acquired claims")?;let mut pairs=BTreeMap::<String,Vec<Value>>::new();
 for claim in claims{if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: research claim comparison".into());}let atom=&claim["atom"];let key=digest("control.research.claim-identity",&json!({"predicate":atom["predicate"],"arguments":atom["arguments"]}))?;pairs.entry(key).or_default().push(claim.clone());}
 let mut agreements=vec![];let mut conflicts=vec![];
 for rows in pairs.into_values(){let positive=rows.iter().filter(|r|r["atom"]["negative"]==false).cloned().collect::<Vec<_>>();let negative=rows.iter().filter(|r|r["atom"]["negative"]==true).cloned().collect::<Vec<_>>();
  for group in [&positive,&negative]{if group.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>().len()>=2{agreements.push(json!({"atom":group[0]["atom"],"witnesses":group}));}}
  if positive.iter().any(|a|negative.iter().any(|b|a["sourceRoot"]!=b["sourceRoot"])){conflicts.push(json!({"atom":positive[0]["atom"],"affirmedBy":positive,"deniedBy":negative}));}
 }
 let label=|atom:&Value|format!("{}{} ({})",if atom["negative"]==true{"not "}else{""},atom["predicate"].as_str().unwrap_or("relation"),atom["arguments"].as_array().into_iter().flatten().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", "));
 let mut reply=format!("I interpreted {} attributed claims from {} captured sources.\n",claims.len(),s.answers["coverage"].as_array().map(Vec::len).unwrap_or(0));
 if agreements.is_empty(){reply.push_str("No exact shared claim was established.\n");}else{reply.push_str("Shared claims:\n");for row in agreements.iter().take(12){reply.push_str(&format!("• {} — {}\n",label(&row["atom"]),row["witnesses"].as_array().unwrap().iter().filter_map(|r|r["url"].as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ")));}}
 if conflicts.is_empty(){reply.push_str("No exact opposing claim was established in the interpreted passages.\n");}else{reply.push_str("Opposing claims:\n");for row in conflicts.iter().take(12){reply.push_str(&format!("• {} — affirmed by {}; denied by {}.\n",label(&row["atom"]),row["affirmedBy"].as_array().unwrap().iter().filter_map(|r|r["url"].as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", "),row["deniedBy"].as_array().unwrap().iter().filter_map(|r|r["url"].as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ")));}}
 let unresolved=s.answers["coverage"].as_array().into_iter().flatten().filter_map(|r|r["unresolved"].as_u64()).sum::<u64>();let failures=s.answers["failures"].as_array().map(Vec::len).unwrap_or(0);reply.push_str(&format!("{} source passages remain unresolved; {} requested sources failed to capture. The comparison is conditional on captured sources, not proof of truth.",unresolved,failures));
 s.answers["status"]=json!("research-claim-comparison-completed");s.answers["agreements"]=json!(agreements);s.answers["oppositions"]=json!(conflicts);if let Some(rows)=s.answers["sourceRows"].as_array_mut(){for row in rows{row.as_object_mut().map(|r|r.remove("sourceText"));}}
 s.responses.push(json!({"text":reply}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"research.cross-source-claim-comparison",1,Some(true),Value::Null);Ok(())
}
