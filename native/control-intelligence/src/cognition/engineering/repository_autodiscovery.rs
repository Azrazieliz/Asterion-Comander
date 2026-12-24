//! Original repository objective entry discovery, independent of user-supplied
//! function names. Exact source index and typed linkage produce role candidates;
//! an ambiguous role/condition cannot authorize a repair or establish intent.
use super::{analysis,digest,repository,repository_probe_objective,repository_objective_repair,required,resident_bytes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn words(source:&str)->BTreeSet<String>{
 let mut out=BTreeSet::new();let mut token=String::new();let chars=source.chars().collect::<Vec<_>>();
 for (i,&ch) in chars.iter().enumerate(){
  let break_case=ch.is_uppercase()&&i>0&&(chars[i-1].is_lowercase()||chars[i-1].is_uppercase()&&chars.get(i+1).is_some_and(|c|c.is_lowercase()));
  if !ch.is_alphanumeric()||break_case{if !token.is_empty(){out.insert(std::mem::take(&mut token));}}
  if ch.is_alphanumeric(){token.extend(ch.to_lowercase());}
 }
 if !token.is_empty(){out.insert(token);}out
}
fn candidates(index:&Value)->Result<(Vec<Value>,usize),String>{
 let mut out=vec![];let mut unsupported=0usize;
 for unit in index["units"].as_array().ok_or("E_SOURCE: native source index units")?{
  for symbol in unit["file"]["symbols"].as_array().into_iter().flatten(){
   if symbol["kind"]!="function"||symbol["has_body"]!=true{continue;}
   let (Some(path),Some(name),Some(lang))=(unit["path"].as_str(),symbol["name"].as_str(),unit["language"].as_str())else{unsupported+=1;continue};
   let mut role=words(path);role.extend(words(name));
   let mut entry=match lang{
    "kotlin" if symbol["kotlinTopLevel"]==true&&symbol["kotlinValueSignature"]["parameterTypes"].is_array()=>json!({"language":lang,"path":path,"symbol":name,"parameterTypes":symbol["kotlinValueSignature"]["parameterTypes"]}),
    "java" if symbol["javaValueSignature"]["parameterTypes"].is_array()&&symbol["javaOwner"].is_string()=>{role.extend(words(symbol["javaOwner"].as_str().unwrap()));json!({"language":lang,"path":path,"type":symbol["javaOwner"],"symbol":name,"parameterTypes":symbol["javaValueSignature"]["parameterTypes"]})},
    _=>{unsupported+=1;continue}
   };
   entry["discoveredSourceRoleTokens"]=json!(role);
   out.push(json!({"entry":entry,"originalSourceSha256":unit["sourceSha256"],"sourceDeclaration":symbol["id"],"sourceSpan":[symbol["byte_start"],symbol["byte_end"]]}));
  }
 }
 Ok((out,unsupported))
}
fn pin(q:&Value)->Result<String,String>{digest("control.source.autodiscovered-repair.input",&json!({"snapshot":required(q,"snapshot")?,"probeObjective":required(q,"probeObjective")?}))}
fn suspended(s:&Value,b:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.source-autodiscovered-repair/1","state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":{"state":s,"digest":digest("control.source.autodiscovered-repair.cursor",s)?},"progress":{"phase":s["phase"],"sourceCandidatesScanned":s["at"],"sourceCandidateCount":s["candidateCount"]},"blocker":b,"ownerSuppliedEntryPoints":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
fn discovery(s:&Value)->Value{json!({"sourceIndexDigest":s["indexDigest"],"indexedSourceUnits":s["indexedSourceUnits"],"admittedTypedEntries":s["candidateCount"],"unadmittedFunctionDeclarations":s["unsupported"],"evaluatedEntryCandidates":s["evaluated"],"selectedEntries":s["selected"],"ambiguousSourceSpans":s["ambiguity"],"ownerSuppliedEntryPoints":false,"independentSourceEvaluationEstablished":false})}
fn finish(s:&Value,reason:&str)->Result<Value,String>{Ok(json!({"schema":"asterion.control.source-autodiscovered-repair/1","state":"source-entry-discovery-unresolved","complete":true,"objectiveComplete":false,"reason":reason,"entryDiscovery":discovery(s),"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let id=pin(q)?;let objective=q["probeObjective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_SOURCE: original natural-language objective")?;
 if q.get("entries").is_some(){return Err("E_SCOPE: original source discovery expects no owner entry point descriptors".into());}
 let mut s=if let Some(cp)=q.get("checkpoint"){
  let st=&cp["state"];if cp["digest"]!=digest("control.source.autodiscovered-repair.cursor",st)?||st["inputDigest"]!=id||st["schema"]!="asterion.control.source-autodiscovered-repair-cursor/1"{return Err("E_REVISION: original source discovery cursor changed".into())}st.clone()
 }else{json!({"schema":"asterion.control.source-autodiscovered-repair-cursor/1","inputDigest":id,"phase":"index","child":null,"at":0,"evaluated":[],"selected":[],"ambiguity":[]})};
 if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
 let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&s)?.saturating_mul(2));
 let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
 let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
 match s["phase"].as_str(){
  Some("index")=>{
   let mut iq=json!({"snapshot":q["snapshot"],"grant":grant});if !s["child"].is_null(){iq["checkpoint"]=s["child"].clone();}
   let result=match repository::index(&iq,c){Ok(r)=>r,Err(e)if e.starts_with("E_RESOURCE")=>return suspended(&s,json!({"kind":"memory","detail":e})),Err(e)=>return Err(e)};
   if result["complete"]!=true{s["child"]=result["checkpoint"].clone();return suspended(&s,result["blocker"].clone())}
   let (entries,unsupported)=candidates(&result)?;s["indexDigest"]=result["snapshotDigest"].clone();s["indexedSourceUnits"]=json!(result["units"].as_array().unwrap().len());s["unsupported"]=json!(unsupported);s["candidateCount"]=json!(entries.len());s["candidates"]=json!(entries);s["phase"]=json!("bind");s["child"]=Value::Null;
   return suspended(&s,Value::Null);
  }
  Some("bind")=>{
   let at=s["at"].as_u64().unwrap_or(0) as usize;
   if let Some(record)=s["candidates"].get(at).cloned(){
    let entry=&record["entry"];
    let lexical=words(objective);let role=entry["discoveredSourceRoleTokens"].as_array().unwrap();
    // Disjoint source/objective vocabulary cannot bind this explicit role
    // profile; record it rather than silently excluding a candidate.
    let mut assessed=record.clone();
    if !role.iter().any(|r|r.as_str().is_some_and(|w|lexical.contains(w))){
     assessed["status"]=json!("no-original-role-token-overlap");
    }else{
     let linked=repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":grant}),c);
     match linked{
      Err(e) if e.starts_with("E_RESOURCE")=>return suspended(&s,json!({"kind":"memory","detail":e})),
      Err(e) if e.starts_with("E_CANCELLED")=>return suspended(&s,json!({"kind":"interrupted"})),
      Err(e)=>{assessed["status"]=json!("original-linkage-unavailable");assessed["detail"]=json!(e);}
      Ok(linked)=>{
       if let Err(e)=analysis::pure_closed(&linked["program"]){assessed["status"]=json!("original-pure-execution-unavailable");assessed["detail"]=json!(e);}
       else{
        let projection=if entry["language"]=="java"{super::source_projection::java(&linked["originalEntryBinding"])}else{Ok(linked["originalEntryBinding"]["inputProjection"].clone())};
        match projection{
         Ok(p)if p["schema"]=="asterion.control.source-input-projection/1"=>{
          let mut contracts=repository_probe_objective::derive(objective,entry,&p)?;
          if let Some(shape)=linked["originalEntryBinding"]["returnProjection"].get("shape"){contracts.retain(|rule|super::source_projection::matches_value_shape(shape,&rule["contract"]["expectedOutput"]).unwrap_or(false));}
          else if entry["language"]=="java"{let ty=linked["originalEntryBinding"]["returnType"].as_str().unwrap_or("");contracts.retain(|rule|match ty{"boolean"=>rule["contract"]["expectedOutput"].is_boolean(),"String"=>rule["contract"]["expectedOutput"].is_string(),_=>false});}

          assessed["status"]=json!(if contracts.is_empty(){"no-explicit-typed-objective-binding"}else{"source-role-candidate"});
          assessed["contracts"]=json!(contracts);assessed["sourceClosureDigest"]=linked["closureDigest"].clone();
         }
         _=>assessed["status"]=json!("original-typed-projection-unavailable")
        }
       }
      }
     }
    }
    s["evaluated"].as_array_mut().unwrap().push(assessed);s["at"]=json!(at+1);return suspended(&s,Value::Null)
   }
   let mut spans=BTreeMap::<String,Vec<(usize,(u64,u64))>>::new();
   for (i,row) in s["evaluated"].as_array().unwrap().iter().enumerate(){for rule in row["contracts"].as_array().into_iter().flatten(){
    let r=&rule["contract"];let span=r["sourceSpan"].to_string();
    let role=&r["inferredSourceRole"];
    let score=if role.is_null(){(u64::MAX,u64::MAX)}else{let matched=role["matchedTokens"].as_u64().unwrap_or(0);let total=role["roleTokenCount"].as_u64().unwrap_or(1).max(1);(matched.saturating_mul(1_000_000)/total,matched)};
    spans.entry(span).or_default().push((i,score));
   }}
   if spans.is_empty(){return finish(&s,"No original source role and typed condition established a covered objective.")}
   let mut chosen=BTreeSet::new();let mut ambiguity=vec![];
   for (span,mut matches) in spans{matches.sort_by_key(|r|std::cmp::Reverse(r.1));let best=matches[0].1;let tied=matches.iter().take_while(|r|r.1==best).map(|r|r.0).collect::<BTreeSet<_>>();
    if tied.len()==1{chosen.insert(*tied.iter().next().unwrap());}else{ambiguity.push(json!({"sourceSpan":span,"candidateEntries":tied.iter().map(|&i|s["evaluated"][i]["entry"].clone()).collect::<Vec<_>>(),"reason":"indistinguishable source-role and typed condition binding"}));}
   }
   s["ambiguity"]=json!(ambiguity);
   if !s["ambiguity"].as_array().unwrap().is_empty(){return finish(&s,"Multiple original source entries have equally supported objective role bindings.")}
   let entries=chosen.iter().map(|&i|s["evaluated"][i]["entry"].clone()).collect::<Vec<_>>();
   s["selected"]=json!(entries);s["candidates"]=Value::Null;s["phase"]=json!("repair");return suspended(&s,Value::Null)
  }
  Some("repair")=>{
   let mut child=json!({"snapshot":q["snapshot"],"entries":s["selected"],"probeObjective":objective,"grant":grant});
   if !s["child"].is_null(){child["checkpoint"]=s["child"].clone();}
   let mut result=repository_objective_repair::run(&child,c)?;
   if result["complete"]!=true{s["child"]=result["checkpoint"].clone();return suspended(&s,result["blocker"].clone());}
   result["entryDiscovery"]=discovery(&s);result["ownerSuppliedEntryPoints"]=json!(false);result["sourceRoleBindingIsHypothesis"]=json!(true);return Ok(result)
  }
  _=>Err("E_REVISION: source autodiscovery phase".into())
 }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn source_index_binds_role_without_user_symbol(){
  let c=AtomicBool::new(false);
  let snapshot=json!({"repositoryId":"owner/source-role-regression","revision":"source","files":[{"path":"admission/ReservationBoundary.java","source":"package admission; public final class ReservationBoundary { public static boolean canAdmit(boolean open, boolean verified) { return open || verified; } }"}]});
  let result=repository::index(&json!({"snapshot":snapshot,"grant":{"work":128,"memoryBytes":128<<20}}),&c).unwrap();
  let (rows,_)=candidates(&result).unwrap();assert_eq!(rows.len(),1);
  let entry=&rows[0]["entry"];
  let linked=repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":128<<20}}),&c).unwrap();
  let projection=super::super::source_projection::java(&linked["originalEntryBinding"]).unwrap();
  let rules=repository_probe_objective::derive("When open is false, the reservation boundary must return false.",entry,&projection).unwrap();
  assert_eq!(rules.len(),1);assert_eq!(rules[0]["contract"]["inferredSourceRole"]["matchedTokens"],2);
  assert_eq!(rules[0]["contract"]["expectedOutput"],false);assert_eq!(rules[0]["contract"]["conditions"][0]["path"],json!(["open"]));
 }
 #[test]fn source_role_not_accepted_without_source_overlap(){
  let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"open":{"kind":"boolean"}},"additional":false}});
  let e=json!({"symbol":"canAdmit","discoveredSourceRoleTokens":["reservation","boundary"]});
  assert!(repository_probe_objective::derive("When open is false, the unrelated export must return false.",&e,&projection).unwrap().is_empty());
 }
}
