//! Original repository objective entry discovery, independent of user-supplied
//! function names. Exact source index and typed linkage produce role candidates;
//! an ambiguous role/condition cannot authorize a repair or establish intent.
use super::{analysis,digest,repository,repository_probe_objective,repository_objective_repair,required,resident_bytes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[path="effectful_temporal_repair.rs"] mod effectful_temporal_repair;
#[path="source_temporal_composition_repair.rs"] mod source_temporal_composition_repair;
#[path="repository_production_contract_invention.rs"] mod repository_production_contract_invention;
#[path="repository_state_transaction_repair.rs"] mod repository_state_transaction_repair;
fn actual_isolated_source_candidate(v:&Value)->bool{
 v["candidateSnapshot"]["files"].as_array().is_some_and(|rows|!rows.is_empty())&&
 (v["sourceProposal"].is_object()||v["actualSourceTransaction"]["sourceEdits"].as_array().is_some_and(|rows|!rows.is_empty()))&&
 v["externalEffectsAuthorized"]==false&&v["publicationAuthorized"]==false
}
fn exact_compiler_frontier(v:&Value)->bool{
 v["schema"]=="asterion.control.original-behavioral-compiler-frontier/1"&&v["state"]=="objective-compiler-behavioral-frontier-proposed"&&v["actualCompilerReexecutionRequired"]==true&&
 v["plan"]["candidateEdits"].as_array().is_some_and(|rows|!rows.is_empty())&&v["planDigest"].as_str()==digest("control.source.behavioral.compiler.plan",&v["plan"]).ok().as_deref()&&v["externalEffectsAuthorized"]==false&&v["publicationAuthorized"]==false
}
fn retain_investigation(rows:&mut Vec<Value>,value:Value,memory:u64,extent:&mut u64)->Result<(),String>{
 let actual=resident_bytes(&value)?.saturating_mul(2);
 if extent.saturating_add(actual)<=memory{*extent=extent.saturating_add(actual);rows.push(value);}else{rows.push(json!({"actualResourceDeferredInvestigationContribution":true,"originalContributionSchema":value["schema"],"originalContributionState":value["state"],"exactOriginalContributionDigest":digest("control.original-repository-investigation-contribution",&value)?,"actualOriginalCandidateNotSelected":true,"actualContributionMemoryRequirement":actual}));}Ok(())
}
pub(super) fn structural_temporal_candidate(q:&Value,evidence:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let composed=source_temporal_composition_repair::propose(q,evidence,c)?;
 if composed.as_ref().is_some_and(actual_isolated_source_candidate){return Ok(composed);}
 let mut existing=effectful_temporal_repair::propose(q,evidence,c)?;
 if let (Some(row),Some(other))=(&mut existing,composed.as_ref()){
  if row.is_object(){let mut contributions=Vec::new();let mut extent=0;retain_investigation(&mut contributions,other.clone(),q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/8,&mut extent)?;row["actualOriginalTemporalCompositionInvestigation"]=json!(contributions);}
 }
 Ok(existing.or(composed))
}
pub(super) fn words(source:&str)->BTreeSet<String>{
 let mut out=BTreeSet::new();let mut token=String::new();let chars=source.chars().collect::<Vec<_>>();
 for (i,&ch) in chars.iter().enumerate(){
  let break_case=ch.is_uppercase()&&i>0&&(chars[i-1].is_lowercase()||chars[i-1].is_uppercase()&&chars.get(i+1).is_some_and(|c|c.is_lowercase()));
  if !ch.is_alphanumeric()||break_case{if !token.is_empty(){out.insert(std::mem::take(&mut token));}}
  if ch.is_alphanumeric(){token.extend(ch.to_lowercase());}
 }
 if !token.is_empty(){out.insert(token);}out
}
pub(super) fn unit_candidates(unit:&Value)->(Vec<Value>,usize){
 let mut out=vec![];let mut unsupported=0usize;
  for symbol in unit["file"]["symbols"].as_array().into_iter().flatten(){
   if symbol["kind"]!="function"||symbol["has_body"]!=true{continue;}
   let (Some(path),Some(name),Some(lang))=(unit["path"].as_str(),symbol["name"].as_str(),unit["language"].as_str())else{unsupported+=1;continue};
   // Header filename language remains the source-manifest identity. A
   // successful original C++ declaration parse is a local callable binding,
   // not permission to rewrite that pin or guess from its basename.
   let lang=if lang=="c"&&path.ends_with(".h")&&unit["file"]["declaredSourceLanguage"]=="cpp"{"cpp"}else{lang};
   let mut role=words(path);role.extend(words(name));
   let kotlin_signature=if symbol["kotlinValueSignature"]["parameterTypes"].is_array(){&symbol["kotlinValueSignature"]}else{&symbol["kotlinCandidateValueSignature"]};
   let python_inferred=symbol["pythonValueSignature"].is_null()&&symbol["pythonSourceInferredValueSignature"]["schema"]=="asterion.control.python-source-inferred-value-signature/1";let python_signature=if python_inferred{&symbol["pythonSourceInferredValueSignature"]}else{&symbol["pythonValueSignature"]};
   let mut entry=match lang{
    "kotlin" if symbol["kotlinTopLevel"]==true&&kotlin_signature["topLevel"]==true&&kotlin_signature["parameterTypes"].is_array()=>json!({"language":lang,"path":path,"symbol":name,"parameterTypes":kotlin_signature["parameterTypes"]}),
    "java" if symbol["javaValueSignature"]["parameterTypes"].is_array()&&symbol["javaOwner"].is_string()=>{role.extend(words(symbol["javaOwner"].as_str().unwrap()));json!({"language":lang,"path":path,"type":symbol["javaOwner"],"symbol":name,"parameterTypes":symbol["javaValueSignature"]["parameterTypes"]})},
    "python" if super::source_projection::validate(&python_signature["inputProjection"]).is_ok()&&symbol["parent"].is_null()=>{
      let Some(module)=unit["module"].as_str().map(str::to_owned).or_else(||repository::implicit_python_module(path))else{unsupported+=1;continue;};
      role.extend(words(&module));json!({"language":lang,"path":path,"module":module,"symbol":name,"moduleIdentityEvidence":if unit["module"].is_string(){"explicit source manifest"}else{"canonical repository-relative Python path"}})
    },
    "go" if symbol["goValueSignature"]["exactTypedDeclaration"]==true&&symbol["parent"].is_null()=>json!({"language":lang,"path":path,"symbol":name}),
    "rust" if symbol["rustValueSignature"]["inputProjection"].is_object()&&symbol["parent"].is_null()=>json!({"language":lang,"path":path,"symbol":name}),
    "typescript" if symbol["typescriptValueSignature"]["exactTypedDeclaration"]==true&&symbol["parent"].is_null()=>json!({"language":lang,"path":path,"symbol":name}),
    "c"|"cpp" if symbol["cValueSignature"]["exactTypedDeclaration"]==true&&symbol["parent"].is_null()=>json!({"language":lang,"path":path,"symbol":name}),
    _=>{unsupported+=1;continue}
   };
   entry["discoveredSourceRoleTokens"]=json!(role);if lang=="python"&&python_inferred{entry["sourceInferredValueSignature"]=python_signature.clone();entry["sourceInferredSignatureOriginalSourceSha256"]=unit["sourceSha256"].clone();}
   let declaration=if lang=="java"{Some(&symbol["javaValueSignature"])}else if lang=="kotlin"{Some(kotlin_signature)}else if lang=="python"{Some(python_signature)}else if lang=="go"{Some(&symbol["goValueSignature"])}else if lang=="rust"{Some(&symbol["rustValueSignature"])}else if lang=="typescript"{Some(&symbol["typescriptValueSignature"])}else if matches!(lang,"c"|"cpp"){Some(&symbol["cValueSignature"])}else{None};
   out.push(json!({"entry":entry,"originalSourceSha256":unit["sourceSha256"],"sourceDeclaration":symbol["id"],"sourceSpan":[symbol["byte_start"],symbol["byte_end"]],"declarationTypeQualification":if lang=="kotlin"&&symbol["kotlinValueSignature"].is_null(){"requires-original-record-linkage"}else if lang=="python"&&python_inferred{"conditional-original-source-inferred-value-signature"}else{"native-value-signature"},"declaredValueSignature":declaration}));
  }
 (out,unsupported)
}
#[cfg(test)]fn candidates(index:&Value)->Result<(Vec<Value>,usize),String>{
 let mut out=vec![];let mut unsupported=0;for unit in index["units"].as_array().ok_or("E_SOURCE: native source index units")?{let (rows,n)=unit_candidates(unit);out.extend(rows);unsupported+=n;}Ok((out,unsupported))
}
fn retain_unit(s:&mut Value,unit:&Value,pin:&Value)->Result<(),String>{
 for k in ["path","language","module","sourceSha256"]{if unit[k]!=pin[k]{return Err("E_INTEGRITY: original compact source unit identity changed".into())}}
 if unit["status"]=="indexed"{
  let (rows,n)=unit_candidates(unit);s["candidates"].as_array_mut().ok_or("E_REVISION: compact source candidates")?.extend(rows);
  s["unsupported"]=json!(s["unsupported"].as_u64().unwrap_or(0).saturating_add(n as u64));
  s["indexedSourceUnits"]=json!(s["indexedSourceUnits"].as_u64().unwrap_or(0).saturating_add(1));
 }else{s["unresolvedSourceUnits"].as_array_mut().ok_or("E_REVISION: compact source unit status")?.push(json!({"path":unit["path"],"status":unit["status"],"detail":unit["detail"]}));}
 Ok(())
}
/// Retire an earlier full structural-index cursor into the compact exact
/// declaration catalog without reparsing any source units already completed.
fn compact_start(s:&mut Value,q:&Value,c:&AtomicBool)->Result<(),String>{
 let (_,manifest,index_digest)=repository::snapshot_index_identity(&q["snapshot"],c)?;
 let child=s["child"].take();
 s["indexDigest"]=json!(index_digest);s["sourceManifestEntries"]=json!(manifest.len());s["indexedSourceUnits"]=json!(0);s["unsupported"]=json!(0);s["unresolvedSourceUnits"]=json!([]);s["candidates"]=json!([]);
 let mut scanned=0;
 if let Some(index)=q.get("index").filter(|v|v.is_object()){
  repository::validate_completed_index(&q["snapshot"],index,c)?;
  let impact=super::repository_investigation::impact(index,q["probeObjective"].as_str().unwrap_or(""),c)?;
  let priorities=impact["rankedSourceSlice"].as_array().into_iter().flatten().filter_map(|r|Some((r["path"].as_str()?.to_owned(),r["priority"].as_u64()?))).collect::<BTreeMap<_,_>>();
  let indexed_units=index["units"].as_array().ok_or("E_REVISION: completed source units")?;
  if indexed_units.iter().any(|u|u["status"]=="indexed"&&(u["language"]=="python"&&u["file"]["pythonValueProfile"]!=4||u["language"]=="rust"&&u["file"]["rustValueProfile"]!=1||u["language"]=="typescript"&&u["file"]["typescriptValueProfile"]!=2||matches!(u["language"].as_str(),Some("c"|"cpp"))&&u["file"]["cValueProfile"]!=3)){
   // Earlier completed indexes predate declaration projections. Exact source
   // identity and call-impact ranking remain usable, but rescan original bytes
   // rather than claim Python declarations from an old structural profile.
   s["declarationProfileMigrationRequired"]=json!(true);
  }else{for (unit,pin) in indexed_units.iter().zip(&manifest){retain_unit(s,unit,pin)?;scanned+=1;}}
  s["sourceImpactInvestigation"]=json!({"snapshotDigest":impact["originalSnapshotDigest"],"rankedPriorities":priorities,"impactedSourceFiles":impact["impactedSourceFiles"],"ambiguousRelevantLinks":impact["ambiguousRelevantLinks"],"runtimeBindingEstablished":false});
 }else if !child.is_null(){
  let st=&child["state"];
  if child["digest"]!=digest("control.engineering.repository-index-checkpoint",st)?||st["snapshotDigest"]!=s["indexDigest"]||st["manifest"]!=json!(manifest){return Err("E_REVISION: original full index migration identity changed".into())}
  let units=st["units"].as_array().ok_or("E_REVISION: original indexed units")?;
  if units.len()>manifest.len()||st["cursor"].as_u64()!=Some(units.len() as u64){return Err("E_REVISION: original index migration position".into());}
  if units.iter().any(|u|u["status"]=="indexed"&&(u["language"]=="python"&&u["file"]["pythonValueProfile"]!=4||u["language"]=="rust"&&u["file"]["rustValueProfile"]!=1||u["language"]=="typescript"&&u["file"]["typescriptValueProfile"]!=2||matches!(u["language"].as_str(),Some("c"|"cpp"))&&u["file"]["cValueProfile"]!=3)){s["declarationProfileMigrationRequired"]=json!(true);}else{for (unit,pin) in units.iter().zip(&manifest){retain_unit(s,unit,pin)?;scanned+=1;}}
 }
 s["retiredDeepIndexUnits"]=json!(scanned);s["fileAt"]=json!(scanned);s["phase"]=json!("compact-index");Ok(())
}
fn pin(q:&Value)->Result<String,String>{
 let mut identity=json!({"snapshot":required(q,"snapshot")?,"probeObjective":required(q,"probeObjective")?});
 for key in ["diagnoseOnly","targetedObjectiveProbes","includeRepositoryAuthoredEvidence","observeSourceBehavior","sourceDerivedStructuralProbes","typedProbeCoverage","repairFromOriginalAuthoredEvidence","comparePlausibleRepairs","actualNativeFailureComponentWitnesses","actualUnifiedExperienceDeficiency"]{if let Some(value)=q.get(key){identity[key]=value.clone();}}
 if let Some(index)=q.get("index"){identity["indexDigest"]=json!(digest("control.source.autodiscovered-repair.reused-index",index)?);}
 digest("control.source.autodiscovered-repair.input",&identity)
}
fn suspended(s:&Value,b:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.source-autodiscovered-repair/1","state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":{"state":s,"digest":digest("control.source.autodiscovered-repair.cursor",s)?},"progress":{"phase":s["phase"],"sourceCandidatesScanned":s["at"],"sourceCandidateCount":s["candidateCount"],"originalSourceUnitsScanned":s["fileAt"],"originalSourceUnitsTotal":s["sourceManifestEntries"]},"blocker":b,"ownerSuppliedEntryPoints":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
fn pair(value:&Value)->(u64,u64){(value[0].as_u64().unwrap_or(0),value[1].as_u64().unwrap_or(0))}
/// A broad JSON declaration is not the same as its actual linked source
/// result. When otherwise indistinguishable lexical/typed role candidates
/// remain, prefer the one whose native original root result shape matches
/// the explicit expected output shape. Do not prune an only/better lexical
/// candidate merely because its current behavior may be the defect.
fn linked_return_evidence(rule:&Value,actual:&str)->u64{
 let body=&rule["contract"];let expected=if let Some(value)=body.get("expectedOutput"){super::analysis::scalar_type(value)}
 else if let Some(expression)=body.get("expectedOutputExpression"){match expression["shape"]["kind"].as_str(){Some("record")=>"object".into(),Some("unsignedInteger")=>"integer".into(),Some(v)=>v.into(),None=>"any".into()}}
 else{"any".into()};
 if expected=="any"||expected=="union"||actual=="any"||actual=="unknown"{1}
 else if super::analysis::compatible(&expected,actual){2}else{0}
}
fn best_contract_scores(s:&Value)->BTreeMap<String,(u64,u64)>{
 let mut best=BTreeMap::<String,(u64,u64)>::new();
 for record in s["evaluated"].as_array().into_iter().flatten(){for rule in record["contracts"].as_array().into_iter().flatten(){
  let body=&rule["contract"];let span=body["sourceSpan"].to_string();let score=repository_probe_objective::role_score(&body["inferredSourceRole"]);
  best.entry(span).and_modify(|v|*v=(*v).max(score)).or_insert(score);
 }}best
}
fn exact_name_mention(objective:&str,name:&str)->bool{
 if name.is_empty(){return false;}objective.match_indices(name).any(|(start,_)|{
  let ident=|c:char|c.is_alphanumeric()||c=='_';
  objective[..start].chars().next_back().is_none_or(|c|!ident(c))&&objective[start+name.len()..].chars().next().is_none_or(|c|!ident(c))
 })
}
fn explicit_observation_names(rows:&[Value],objective:&str)->BTreeSet<String>{
 let names=rows.iter().filter_map(|row|row["entry"]["symbol"].as_str()).filter(|name|exact_name_mention(objective,name)).map(str::to_owned).collect::<BTreeSet<_>>();
 // A normal descriptive word can also be a source symbol. Multiple exact
 // symbol mentions with an identifier-like spelling establish a distinct
 // multi-role request; otherwise preserve broad original role evaluation.
 if names.len()>1&&names.iter().any(|name|name.contains('_')||name.chars().any(|c|c.is_uppercase())){names}else{BTreeSet::new()}
}
fn observation_role(objective:&str,entry:&Value)->(u64,u64){
 let mut desired=words(objective);for n in ["investigate","observe","diagnose","behavior","source","original","nested","json","the","and","of","for","in","an","a","what","how"]{desired.remove(n);}
 let symbol=words(entry["symbol"].as_str().unwrap_or(""));let mut role=words(entry["path"].as_str().unwrap_or(""));role.extend(symbol.iter().cloned());
 let hits=desired.intersection(&symbol).count()as u64;
 if hits==0{return (0,0);} (hits,desired.intersection(&role).count()as u64)
}
fn prepare_bounds(s:&mut Value,objective:&str,diagnostic:bool,broad:bool)->Result<(),String>{
 let priorities=s["sourceImpactInvestigation"]["rankedPriorities"].clone();
 let witnessed=s["actualNativeFailureComponentWitnesses"].as_array().cloned().unwrap_or_default();
 // Invert the exact source identity once. All genuinely distinct
 // witnessed components can influence investigation order, without a
 // candidate-by-witness Cartesian scan or a fixed diagnosis count.
 let mut by_declaration=BTreeMap::<(&str,&str,&str),Vec<usize>>::new();
 for(i,w)in witnessed.iter().enumerate(){if let(Some(path),Some(pin),Some(symbol))=(w["originalFilePath"].as_str(),w["originalFileSha256"].as_str(),w["originalSymbol"].as_str().and_then(|v|v.rsplit("::").next())){by_declaration.entry((path,pin,symbol)).or_default().push(i);}}
 let explicit=if broad{explicit_observation_names(s["candidates"].as_array().ok_or("E_REVISION: original source role candidates")?,objective)}else{BTreeSet::new()};
 s["explicitObservationSymbolMentions"]=json!(explicit);
 let rows=s["candidates"].as_array_mut().ok_or("E_REVISION: original source role candidates")?;
 for (i,row)in rows.iter_mut().enumerate(){row["originalSourceOrder"]=json!(i);
    let actual=row["entry"]["symbol"].as_str().unwrap_or("");
    let matches=by_declaration.get(&(row["entry"]["path"].as_str().unwrap_or(""),row["originalSourceSha256"].as_str().unwrap_or(""),actual)).cloned().unwrap_or_default();
    let priority=matches.iter().filter_map(|i|witnessed[*i]["rank"].as_u64()).max().unwrap_or(0);
    if let [i]=matches.as_slice(){row["actualFailureComponentInvestigationWitness"]=witnessed[*i].clone();}
    if !matches.is_empty(){row["actualFailureComponentInvestigationWitnessOrdinals"]=json!(matches);row["actualFailureComponentInvestigationPriority"]=json!(priority);}
    if diagnostic{row["entry"]["diagnosticExceptionalContracts"]=json!(true);}row["roleUpperBounds"]=json!(repository_probe_objective::role_upper_bounds(objective,&row["entry"])?);if broad{let symbol=row["entry"]["symbol"].as_str().unwrap_or("");let score=if explicit.is_empty()||explicit.contains(symbol){observation_role(objective,&row["entry"])}else{(0,0)};row["sourceBehaviorRoleScore"]=json!(score);}}
 // Only search order is changed. All equal or potentially better lexical
 // bounds are still submitted for original typed linkage.
 rows.sort_by_key(|row|std::cmp::Reverse((if broad{pair(&row["sourceBehaviorRoleScore"])}else{row["roleUpperBounds"].as_array().into_iter().flatten().map(|b|pair(&b["score"])).max().unwrap_or((0,0))},
    row["actualFailureComponentInvestigationPriority"].as_u64().or_else(||row["actualFailureComponentInvestigationWitness"]["rank"].as_u64()).unwrap_or(0),priorities[row["entry"]["path"].as_str().unwrap_or("")].as_u64().unwrap_or(0))));
 Ok(())
}
fn discovery(s:&Value)->Value{json!({"sourceIndexDigest":s["indexDigest"],"indexedSourceUnits":s["indexedSourceUnits"],"sourceManifestEntries":s["sourceManifestEntries"],"unresolvedSourceUnits":s["unresolvedSourceUnits"],"retiredDeepIndexUnits":s["retiredDeepIndexUnits"],"compactDeclarationDiscovery":true,"globalCallGraphRetainedForDiscovery":s["sourceImpactInvestigation"].is_object(),"sourceImpactInvestigation":s["sourceImpactInvestigation"],"sourceBoundFailureDiagnosisWitnesses":s["actualNativeFailureComponentWitnesses"],"failureDiagnosisWitnessesAffectSearchOrderNotMeaningOrDefectProof":true,"strictRoleDominancePreservesAllEqualOrBetterCandidates":true,"admittedTypedEntries":s["candidateCount"],"unadmittedFunctionDeclarations":s["unsupported"],"evaluatedEntryCandidates":s["evaluated"],"selectedEntries":s["selected"],"ambiguousSourceSpans":s["ambiguity"],"linkedReturnShapeRoleTieBreaks":s["linkedReturnShapeRoleTieBreaks"],"explicitObservationSymbolMentions":s["explicitObservationSymbolMentions"],"ownerSuppliedEntryPoints":false,"independentSourceEvaluationEstablished":false})}
/// Reify the exact isolated joint source transaction produced by the native
/// object protocol. Original file preimages and every unchanged file are
/// verified again at the general repository objective boundary. Never drop
/// all but the first edit or mistake a proposed source repair for activation.
fn exact_object_transaction(original:&Value,transaction:&Value)->Result<Option<(Value,Option<Value>)>,String>{
 let h=|s:&str|asterion_store::persistence::hash(s.as_bytes());let Some(files)=original["files"].as_array()else{return Ok(None);};let mut originals=BTreeMap::<String,&Value>::new();for row in files{let Some(p)=row["path"].as_str()else{return Ok(None);};if originals.insert(p.into(),row).is_some(){return Err("E_INTEGRITY: duplicate exact original repair source path".into());}}
 if let Some(edits)=transaction["sourceEdits"].as_array().filter(|v|!v.is_empty()){
  let Some(revised)=transaction.get("candidateSnapshot").filter(|v|v["files"].is_array())else{return Err("E_INTEGRITY: complete joint source transaction candidate missing".into());};if revised["repositoryId"]!=original["repositoryId"]{return Err("E_INTEGRITY: joint repair repository identity changed".into());}let mut replacements=BTreeMap::<String,String>::new();
  for edit in edits{let(Some(path),Some(after))=(edit["path"].as_str(),edit["replacementSource"].as_str())else{return Err("E_INTEGRITY: incomplete exact joint source edit".into());};let Some(before)=originals.get(path).and_then(|row|row["source"].as_str())else{return Err("E_INTEGRITY: joint source repair targets a non-original file".into());};if edit["beforeSha256"]!=h(before)||edit["afterSha256"]!=h(after)||before==after||replacements.insert(path.into(),after.into()).is_some(){return Err("E_INTEGRITY: joint source edit preimage, candidate identity or uniqueness changed".into());}}
  let mut seen=BTreeSet::<String>::new();for row in revised["files"].as_array().unwrap(){let(Some(path),Some(source))=(row["path"].as_str(),row["source"].as_str())else{return Err("E_INTEGRITY: joint revised source identity".into());};let Some(before)=originals.get(path)else{return Err("E_INTEGRITY: joint repair introduced undeclared original source".into());};if !seen.insert(path.into())||row["module"]!=before["module"]||source!=replacements.get(path).map(String::as_str).or_else(||before["source"].as_str()).ok_or("E_INTEGRITY: original source text")?||row.get("sha256").is_some_and(|p|p!=&json!(h(source))){return Err("E_INTEGRITY: joint repair altered an unrelated original source or candidate identity".into());}}
  if seen.len()!=originals.len(){return Err("E_INTEGRITY: joint repair omitted original source files".into());}let mut candidate=transaction.clone();if edits.len()==1{candidate["sourcePath"]=edits[0]["path"].clone();candidate["replacementSource"]=edits[0]["replacementSource"].clone();candidate["beforeSha256"]=edits[0]["beforeSha256"].clone();candidate["afterSha256"]=edits[0]["afterSha256"].clone();}candidate["actualOriginalAndRevisedSourceInventoryRevalidated"]=json!(true);return Ok(Some((candidate,Some(revised.clone()))));
 }
 let(Some(path),Some(source))=(transaction["path"].as_str(),transaction["replacementSource"].as_str())else{return Ok(None);};let Some(before)=originals.get(path).and_then(|row|row["source"].as_str())else{return Err("E_INTEGRITY: source repair path outside original snapshot".into());};if transaction["beforeSha256"]!=h(before)||transaction.get("afterSha256").is_some_and(|v|v!=&json!(h(source)))||source==before{return Err("E_INTEGRITY: original source repair preimage changed".into());}let mut candidate=transaction.clone();candidate["sourcePath"]=json!(path);Ok(Some((candidate,None)))
}
/// Static mechanisms can produce a complete isolated repository transaction
/// without the interpreter-specific sourceProposal envelope. Promote its
/// actual bytes through the ordinary repair result only after reopening all
/// source preimages and the complete revised candidate identity.
fn exact_static_source_proposal(original:&Value,alternative:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let existing=alternative.get("sourceProposal").filter(|v|v.is_object());
 let transaction=&alternative["actualSourceTransaction"];let rows=transaction["sourceEdits"].as_array().filter(|v|!v.is_empty()).or_else(||existing.and_then(|v|v["sourceEdits"].as_array()).filter(|v|!v.is_empty()));
 let single=existing.filter(|v|v["sourcePath"].is_string()&&v["replacementSource"].is_string());let edits=if let Some(rows)=rows{rows.clone()}else if let Some(single)=single{let mut exact=single.clone();exact["path"]=single["sourcePath"].clone();vec![exact]}else{return Ok(existing.cloned());};
 let revised=&alternative["candidateSnapshot"];let(base,_,base_pin)=repository::snapshot_index_identity(original,c)?;let(next,_,candidate_pin)=repository::snapshot_index_identity(revised,c)?;
 if original["repositoryId"]!=revised["repositoryId"]||base.keys().ne(next.keys()){return Err("E_INTEGRITY: static source transaction changed original repository inventory identity".into());}
 let sha=|s:&str|asterion_store::persistence::hash(s.as_bytes());let mut normalized=vec![];let mut changed=BTreeSet::<String>::new();
 for row in &edits{if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact static source transaction promotion".into());}
  let path=row["path"].as_str().ok_or("E_INTEGRITY: static source transaction path missing")?;let before=base.get(path).and_then(|v|v["source"].as_str()).ok_or("E_INTEGRITY: static original source preimage absent")?;
  let Some(replacement)=row["afterSource"].as_str().or_else(||row["replacementSource"].as_str())else{return Err("E_INTEGRITY: static source transaction replacement bytes absent".into());};
  if row["beforeSha256"]!=sha(before)||row["afterSha256"]!=sha(replacement)||row["beforeSource"].as_str().is_some_and(|v|v!=before)||before==replacement||next.get(path).and_then(|v|v["source"].as_str())!=Some(replacement)||!changed.insert(path.to_owned()){return Err("E_INTEGRITY: original static source proposal pre/postimage or changed path identity differs".into());}
  let mut exact=row.clone();let object=exact.as_object_mut().ok_or("E_INTEGRITY: original static source edit")?;object.remove("beforeSource");object.remove("afterSource");exact["replacementSource"]=json!(replacement);normalized.push(exact);
 }
 for(path,row)in &base{let revised=next.get(path).ok_or("E_INTEGRITY: original static candidate source unit lost")?;if row["module"]!=revised["module"]||row["language"]!=revised["language"]||(row["source"]!=revised["source"])!=changed.contains(path){return Err("E_INTEGRITY: original static candidate changed unrelated source or module identity".into());}}
 let mut proposal=existing.cloned().unwrap_or_else(||json!({}));if proposal["written"]==true||alternative["publicationAuthorized"]==true||alternative["productionActivationAuthorized"]==true||alternative["externalEffectsAuthorized"]==true{return Err("E_INTEGRITY: isolated static source proposal acquired unexpected authority".into());}
 proposal["sourceEdits"]=json!(normalized);let frozen=alternative["frozenCandidateDigest"].as_str().or_else(||existing.and_then(|v|v["candidateDigest"].as_str())).unwrap_or(&candidate_pin);
 if existing.and_then(|v|v["candidateDigest"].as_str()).is_some_and(|pin|pin!=frozen){return Err("E_INTEGRITY: static source proposal frozen candidate identity changed".into());}
 proposal["candidateDigest"]=json!(frozen);proposal["actualOriginalSourceSnapshotDigest"]=json!(base_pin);proposal["actualCandidateSnapshotDigest"]=json!(candidate_pin);proposal["actualCandidateRevision"]=revised["revision"].clone();proposal["written"]=json!(false);proposal["actualIndependentOriginalBehaviorEstablished"]=json!(false);proposal["actualHostCompilationEstablished"]=json!(false);proposal["actualOriginalAndRevisedSourceInventoryRevalidated"]=json!(true);
 if !proposal["sourcePath"].is_string()&&normalized.len()==1{proposal["sourcePath"]=normalized[0]["path"].clone();proposal["replacementSource"]=normalized[0]["replacementSource"].clone();proposal["beforeSha256"]=normalized[0]["beforeSha256"].clone();proposal["afterSha256"]=normalized[0]["afterSha256"].clone();}
 proposal.as_object_mut().ok_or("E_INTEGRITY: verified static source proposal shape")?.remove("candidateSnapshot");Ok(Some(proposal))
}

fn finish(s:&Value,reason:&str)->Result<Value,String>{Ok(json!({"schema":"asterion.control.source-autodiscovered-repair/1","state":"source-entry-discovery-unresolved","complete":true,"objectiveComplete":false,"reason":reason,"entryDiscovery":discovery(s),"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
// Documentary inference is an independent source investigation, not an
// exclusive terminal route selected by the presence of a README. Preserve
// its exact diagnostic and allow the ordinary whole-source search to derive
// a missing mechanism when the documentary route cannot reach a candidate.
fn retain_documentary_diagnostic(out:&mut Value,diagnostic:&Value)->Result<(),String>{
 out["actualPriorDocumentaryInvestigation"]=diagnostic.clone();
 if out["state"]=="suspended"&&out["checkpoint"]["state"].is_object(){
  out["checkpoint"]["state"]["actualPriorDocumentaryInvestigation"]=diagnostic.clone();
  let pin=digest("control.source.autodiscovered-repair.cursor",&out["checkpoint"]["state"])?;
  out["checkpoint"]["digest"]=json!(pin);
 }Ok(())
}
pub(super) fn run_with_documentary(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut documentary=q.clone();
 let steps=q["grant"]["steps"].as_u64().unwrap_or(100000);let primitive=q["grant"]["primitiveWork"].as_u64().unwrap_or(10_000_000);
 if steps<2||primitive<2{return run(q,c);}
 let documentary_steps=steps/2;let documentary_work=primitive/2;
 documentary["grant"]["steps"]=json!(documentary_steps);
 documentary["grant"]["primitiveWork"]=json!(documentary_work);
 let (diagnostic,spent_steps,spent_work,partial)=match super::repository_semantic_search::documented::try_run(&documentary,c){
  Ok(Some(result))=>{
   if result["state"]=="native-documentary-repository-source-repair-proposed"&&result["independentOriginalAuthoredQualificationEstablished"]==true&&result["completeOriginalIntentMapped"]==true{return Ok(result);}
   if result["sourceProposal"].is_object()&&result["candidateSnapshot"].is_object()&&result["allOriginalMissingDeclarationsReopenedInSameCandidateSnapshot"]==true{return Ok(result);}
   let diagnostic=json!({"state":result["state"],"actualOriginalIntentMapped":result["completeOriginalIntentMapped"],"actualContractFittingInvocations":result["actualContractFittingInvocations"],"unresolvedContractIds":result["unexercisedOriginalContractIds"],"unknownDeclaredCallableCount":result["actualUnlinkedOriginalDeclarations"].as_array().map(Vec::len),"actualIndependentQualification":false,"actualPartialResultDigest":digest("control.source.documentary-investigation",&result)?,"diagnosticNotExecutionAuthority":true});
   let actual_steps=result["receipt"]["nativeSteps"].as_u64().unwrap_or(documentary_steps).min(documentary_steps);
   let actual_work=result["receipt"]["nativePrimitiveWork"].as_u64().unwrap_or(documentary_work).min(documentary_work);
   (diagnostic,actual_steps,actual_work,Some(result))
  },
  Ok(None)=>(json!({"state":"no-admitted-documentary-behavior-contract","diagnosticNotExecutionAuthority":true}),documentary_steps,documentary_work,None),
  Err(e) if e.starts_with("E_RESOURCE")=>(json!({"state":"documentary-investigation-deferred-under-subgrant","detail":e,"diagnosticNotExecutionAuthority":true}),documentary_steps,documentary_work,None),
  Err(e)=>return Err(e)
 };
 let mut remaining=q.clone();remaining["grant"]["steps"]=json!(steps.saturating_sub(spent_steps));remaining["grant"]["primitiveWork"]=json!(primitive.saturating_sub(spent_work));
 let mut out=run(&remaining,c)?;
 retain_documentary_diagnostic(&mut out,&diagnostic)?;
 if let Some(result)=partial{if result["editableCandidateArtifact"].is_object(){out["actualPriorUnqualifiedDocumentaryCandidate"]=result["editableCandidateArtifact"].clone();}}
 Ok(out)
}
fn begin_static_fallback(q:&Value,prior:Value)->Result<Value,String>{
 let state=json!({"schema":"asterion.control.source-autodiscovered-repair-cursor/1","inputDigest":pin(q)?,"phase":"static-index","staticPriorOutcome":prior,"child":null,"selected":[],"evaluated":[],"ambiguity":[]});
 suspended(&state,Value::Null)
}
/// The exact native importer is an optional investigative instrument, not
/// an eligibility condition for the original repository. Preserve its prior
/// outcome and independently continue through source structure, original
/// requirements and reviewed actual compiler diagnostic alternatives.
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let prior=q["checkpoint"]["state"]["actualPriorDocumentaryInvestigation"].clone();
 let already_static=q["checkpoint"]["state"]["phase"]=="static-index";
 let mut out=match run_inner(q,c){Ok(v)=>v,Err(e)if !already_static&&q["snapshot"]["files"].as_array().is_some_and(|v|!v.is_empty())&&q["probeObjective"].as_str().is_some_and(|v|!v.trim().is_empty())&&["E_UNSUPPORTED","E_EXECUTION","E_TYPE","E_SOURCE"].iter().any(|p|e.starts_with(p))=>begin_static_fallback(q,json!({"state":"native-original-source-runtime-investigation-unresolved","actualNativeImporterOrInterpreterBlocker":e,"objectiveComplete":false}))?,Err(e)=>return Err(e)};
 if !already_static&&out["complete"]==true&&out["objectiveComplete"]!=true&&out["candidateSnapshot"].is_null()&&out["candidate"].is_null()&&out["sourceProposal"].is_null()&&out["actualOriginalGoalStaticArchitecture"].is_null(){out=begin_static_fallback(q,out)?;}
 if prior.is_object(){retain_documentary_diagnostic(&mut out,&prior)?;}Ok(out)
}
fn run_inner(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let read_only_broad=q["observeSourceBehavior"]==true;let authored=q["repairFromOriginalAuthoredEvidence"]==true;if read_only_broad&&q["diagnoseOnly"]!=true||authored&&(read_only_broad||q["diagnoseOnly"]==true){return Err("E_SCOPE: read-only broad source observation and authored-source repair have distinct authority".into());}let broad=read_only_broad||authored;let id=pin(q)?;let objective=q["probeObjective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_SOURCE: original natural-language objective")?;
 if q.get("entries").is_some(){return Err("E_SCOPE: original source discovery expects no owner entry point descriptors".into());}
 let mut s=if let Some(cp)=q.get("checkpoint"){
  let st=&cp["state"];if cp["digest"]!=digest("control.source.autodiscovered-repair.cursor",st)?||st["inputDigest"]!=id||st["schema"]!="asterion.control.source-autodiscovered-repair-cursor/1"{return Err("E_REVISION: original source discovery cursor changed".into())}st.clone()
 }else{json!({"schema":"asterion.control.source-autodiscovered-repair-cursor/1","inputDigest":id,"phase":"index","child":null,"at":0,"evaluated":[],"selected":[],"ambiguity":[]})};
 if let Some(witnesses)=q.get("actualNativeFailureComponentWitnesses"){
  let rows=witnesses.as_array().ok_or("E_SCOPE: original actual failure component witnesses")?;
  if q["snapshot"]["repositoryId"]!="Control/actual-built-intelligence"{return Err("E_SCOPE: exact own built source failure component witnesses required".into());}
  let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
  let required=resident_bytes(witnesses)?.saturating_mul(4);
  if required>memory/4{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":required.saturating_mul(4),"actualCompleteOriginalFailureWitnessesRequired":true}));}
  if s["actualNativeFailureComponentWitnesses"]!=*witnesses{
   // The cursor input digest already binds the full original snapshot and
   // witness inventory. A verified unchanged checkpoint need not hash
   // the same large source file once per witness once per quantum.
   let files=q["snapshot"]["files"].as_array().ok_or("E_SCOPE: exact original built source files")?;
   let mut index=BTreeMap::<&str,&str>::new();let mut hashes=BTreeMap::<&str,String>::new();
   for row in files{if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}let path=row["path"].as_str().ok_or("E_SCOPE: original built source path")?;let source=row["source"].as_str().ok_or("E_SCOPE: original diagnostic source bytes")?;if index.insert(path,source).is_some(){return Err("E_INTEGRITY: duplicate original diagnostic source file".into());}}
   for w in rows{
    if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}
    let path=w["originalFilePath"].as_str().ok_or("E_SCOPE: actual original failure component path")?;
    let source=index.get(path).ok_or("E_INTEGRITY: original diagnostic source file absent")?;
    let pin=hashes.entry(path).or_insert_with(||asterion_store::persistence::hash(source.as_bytes()));
    if w["originalFileSha256"].as_str()!=Some(pin.as_str())||w["actualRuntimeDefectEstablished"]!=false||w["rank"].as_u64().is_none(){return Err("E_INTEGRITY: original diagnostic source witness changed".into());}
   }
   s["actualNativeFailureComponentWitnesses"]=witnesses.clone();
  }
 }
 if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}
 if s["phase"]=="index"{compact_start(&mut s,q,c)?;return suspended(&s,Value::Null);}

 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
 let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&s)?.saturating_mul(2));
 let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
 let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
 match s["phase"].as_str(){
  Some("static-index")=>{
   // Reuse a completed reviewed source index when supplied; otherwise
   // continue the exact independent structural index in renewable quanta.
   // Native importer failure is preserved verbatim in the final report.
   let index=if let Some(v)=q.get("index").filter(|v|v.is_object()){repository::validate_completed_index(&q["snapshot"],v,c)?;v.clone()}else{
    let mut request=json!({"snapshot":q["snapshot"],"grant":{"memoryBytes":available,"work":grant["work"].as_u64().unwrap_or(32)}});
    if s["child"].is_object(){request["checkpoint"]=s["child"].clone();}
    let result=repository::index(&request,c)?;
    if result["complete"]!=true{s["child"]=result["checkpoint"].clone();let mut blocker=result["blocker"].clone();super::include_parent_memory(&mut blocker,held);return suspended(&s,blocker);}
    result
   };
   let mut report=s["staticPriorOutcome"].clone();if !report.is_object(){return Err("E_INTEGRITY: original native investigation fallback outcome missing".into());}
   let prior_compiler=exact_compiler_frontier(&report);
   report["schema"]=json!("asterion.control.source-autodiscovered-repair/1");report["originalObjective"]=json!(objective);report["complete"]=json!(true);report["objectiveComplete"]=json!(false);report["actualOriginalStaticSourceIndexEstablished"]=json!(true);report["actualOriginalCompilerDiagnosticAlternativeAvailable"]=json!(true);report["actualNativeImporterRequiredForOriginalSourceInvestigation"]=json!(false);
   report["actualOriginalRepositoryImpact"]=super::repository_investigation::impact(&index,objective,c)?;
   let mut budget=super::transfer_learning::Budget::new(&json!({"grant":grant}))?;
   report["actualOriginalStaticSemanticArchitecture"]=match budget.investigation_slice(3){Ok(mut child)=>{let actual=super::repository_investigation::static_diagnosis_budget(&q["snapshot"],&index,objective,available,&mut child,c);budget.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalStaticSemanticAnalysisUnresolved":e})}},Err(e)=>json!({"actualOriginalStaticSemanticAnalysisUnresolved":e})};
   let goal=match super::repository_investigation::static_goal(&q["snapshot"],&index,objective,&grant,q["diagnoseOnly"]!=true,&mut budget,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalStaticGoalArchitectureUnresolved":e})};
   if let Some(alternative)=goal.get("actualOriginalStaticJointSourceConstructionAlternative").filter(|x|x["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){
     report["state"]=json!("native-original-static-joint-source-candidate-unverified");report["candidateSnapshot"]=alternative["candidateSnapshot"].clone();let proposal=exact_static_source_proposal(&q["snapshot"],alternative,c)?;report["actualOriginalSourcePreimagesVerified"]=json!(proposal.as_ref().is_some_and(|v|v["actualOriginalAndRevisedSourceInventoryRevalidated"]==true));report["sourceProposal"]=json!(proposal);report["actualStaticCandidateRequiresReviewedCompilerAndFreshIndependentBehavior"]=json!(true);
   }else if prior_compiler{
    // An unresolved static interpretation cannot erase an original
    // runnable compiler probe plan and its authority boundary. The host
    // can now review and execute that exact plan, rather than receiving
    // a generic incomplete source diagnosis with no action to take.
    report["schema"]=json!("asterion.control.original-behavioral-compiler-frontier/1");report["state"]=json!("objective-compiler-behavioral-frontier-proposed");
   }else{report["state"]=json!("native-original-static-repository-investigation-unresolved-runtime");}
   report["actualOriginalGoalStaticArchitecture"]=goal;report["actualIndependentOriginalMeaningEstablished"]=json!(false);report["productionActivationAuthorized"]=json!(false);report["publicationAuthorized"]=json!(false);report["externalEffectsAuthorized"]=json!(false);report["receipt"]=budget.receipt();return Ok(report)
  }
  Some("compact-index")=>{
   let (ordered,manifest,pin)=repository::snapshot_index_identity(&q["snapshot"],c)?;
   if s["indexDigest"]!=pin||s["sourceManifestEntries"]!=json!(manifest.len()){return Err("E_REVISION: original compact source manifest changed".into())}
   let mut at=s["fileAt"].as_u64().ok_or("E_REVISION: compact source scan position")? as usize;
   let work=grant["work"].as_u64().unwrap_or(32);
   let start=at;
   while at<manifest.len()&&((at-start)as u64)<work{
    if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}
    let row=&manifest[at];let path=row["path"].as_str().unwrap();let language=row["language"].as_str().unwrap();
    let source=ordered[path]["source"].as_str().unwrap();
    // Discovery only needs typed function declarations. Non-JVM source
    // remains in the exact original manifest for later linkage.
    if !matches!(language,"java"|"kotlin"|"python"|"rust"|"go"|"typescript"|"c"|"cpp"){
     s["unresolvedSourceUnits"].as_array_mut().unwrap().push(json!({"path":path,"status":"outside-native-declaration-discovery-profile"}));
    }else{
     let current=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&s)?.saturating_mul(2));
     let available=memory.saturating_sub(current);
     let needed=(source.len()as u64).saturating_mul(64);
     if needed>available{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":current.saturating_add(needed)}));}
     let inspected=if language=="go"{control_source_compiler::go_semantics::analyze(path,source,q["snapshot"]["revision"].as_str().unwrap_or(""),c)}else if language=="typescript"{super::typescript_repository::declarations(path,source,c).map(|file|json!({"files":[file]}))}else if matches!(language,"c"|"cpp"){crate::reasoning::source::c_values::declarations(path,source,language,c).map(|file|json!({"files":[file]}))}else{crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source","files":[{"path":path,"source":source,"language":language,"revision":q["snapshot"]["revision"]}],"memory_bytes":available}),c)};
     let unit=match inspected{
      Ok(r)=>{let file=&r["files"][0];if file["source_sha256"]!=row["sourceSha256"]||file["path"]!=row["path"]{return Err("E_INTEGRITY: original compact source analysis identity changed".into())}
       json!({"path":path,"module":row["module"],"language":language,"sourceSha256":row["sourceSha256"],"status":"indexed","file":file})}
      Err(e) if e.starts_with("E_RESOURCE")=>return suspended(&s,json!({"kind":"memory","requestedMemoryBytes":memory.saturating_mul(2),"detail":e})),
      Err(e) if e.starts_with("E_CANCELLED")=>return suspended(&s,json!({"kind":"interrupted"})),
      Err(e)=>json!({"path":path,"module":row["module"],"language":language,"sourceSha256":row["sourceSha256"],"status":"unresolved","detail":e})
     };
     retain_unit(&mut s,&unit,row)?;
    }
    at+=1;s["fileAt"]=json!(at);
   }
   if at==manifest.len(){prepare_bounds(&mut s,objective,q["diagnoseOnly"]==true,broad)?;s["candidateCount"]=json!(s["candidates"].as_array().unwrap().len());s["phase"]=json!("bind");}
   return suspended(&s,Value::Null);
  }
  Some("bind")=>{
   let start=s["at"].as_u64().unwrap_or(0);
   let work=grant["work"].as_u64().unwrap_or(32);
   if work==0{return Err("E_RESOURCE: positive renewable source role discovery grant required".into());}
   loop{
   if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}
   let at=s["at"].as_u64().unwrap_or(0) as usize;
   if (at as u64).saturating_sub(start)>=work{return suspended(&s,Value::Null);}
   let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&s)?.saturating_mul(2));
   let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
   grant["memoryBytes"]=json!(available);
   if let Some(record)=s["candidates"].get(at).cloned(){
    let entry=&record["entry"];
    let mut assessed=record.clone();let mut linked_this_quantum=false;
    let mut bounds=repository_probe_objective::role_upper_bounds(objective,entry)?;
    // Java's original named primitive/String parameter projection is
    // determined by the exact declaration. Reject impossible condition
    // bindings before parsing a potentially large linked repository.
    if !broad&&entry["language"]=="python"&&record["declarationTypeQualification"]=="native-value-signature"{
     let signature=&record["declaredValueSignature"];let witness=super::source_projection::python_witness_projection(signature);let projection=&witness;
     if super::source_projection::validate(projection).is_ok(){
      let mut contracts=repository_probe_objective::derive(objective,entry,projection)?;
      if let Some(shape)=signature["returnProjection"].get("shape"){contracts.retain(|rule|repository_probe_objective::expected_matches_shape(rule,shape));}
      let original_bound_count=bounds.len();bounds.retain(|bound|contracts.iter().any(|r|r["contract"]["sourceSpan"]==bound["sourceSpan"]));
      assessed["declarationTypedScopeRejected"]=json!(original_bound_count.saturating_sub(bounds.len()));
     }
    }else if !broad&&entry["language"]=="rust"{
     let signature=&record["declaredValueSignature"];let p=&signature["inputProjection"];
     if super::source_projection::validate(p).is_ok(){
      let mut contracts=repository_probe_objective::derive(objective,entry,p)?;
      if let Some(shape)=signature["returnProjection"].get("shape"){contracts.retain(|rule|repository_probe_objective::expected_matches_shape(rule,shape));}
      let original_bound_count=bounds.len();bounds.retain(|bound|contracts.iter().any(|r|r["contract"]["sourceSpan"]==bound["sourceSpan"]));
      assessed["declarationTypedScopeRejected"]=json!(original_bound_count.saturating_sub(bounds.len()));
     }
    }else if !broad&&entry["language"]=="java"{
     let signature=&record["declaredValueSignature"];
     if let Ok(p)=super::source_projection::java(signature){
      let mut contracts=repository_probe_objective::derive(objective,entry,&p)?;
      let result=signature["returnType"].as_str().unwrap_or("");
      let shape=match result{"boolean"=>json!({"kind":"boolean"}),"String"=>json!({"kind":"string"}),"int"=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),_=>Value::Null};
      if !shape.is_null(){contracts.retain(|rule|repository_probe_objective::expected_matches_shape(rule,&shape));}
      let original_bound_count=bounds.len();
      bounds.retain(|bound|contracts.iter().any(|r|r["contract"]["sourceSpan"]==bound["sourceSpan"]));
      assessed["declarationTypedScopeRejected"]=json!(original_bound_count.saturating_sub(bounds.len()));
     }
    }
    assessed["roleUpperBounds"]=json!(bounds);
    let known=best_contract_scores(&s);
    if broad&&pair(&assessed["sourceBehaviorRoleScore"])==(0,0){
     assessed["status"]=json!("no-original-symbol-role-overlap");
    }else if broad&&s["evaluated"].as_array().into_iter().flatten().any(|r|r["status"]=="source-behavior-role-candidate"&&(s["explicitObservationSymbolMentions"].as_array().is_none_or(Vec::is_empty)||r["entry"]["symbol"]==entry["symbol"])&&pair(&r["sourceBehaviorRoleScore"])>pair(&assessed["sourceBehaviorRoleScore"])){
     assessed["status"]=json!("strictly-dominated-by-linked-observation-role");
    }else if !broad&&bounds.is_empty(){
     assessed["status"]=json!(if assessed["declarationTypedScopeRejected"].as_u64().unwrap_or(0)>0{"no-typed-objective-at-exact-declaration"}else{"no-explicit-source-role-scope"});
    }else if !broad&&bounds.iter().all(|b|known.get(&b["sourceSpan"].to_string()).is_some_and(|best|*best>pair(&b["score"]))){
     assessed["status"]=json!("strictly-dominated-by-typed-role-evidence");
     assessed["dominanceWitnesses"]=json!(bounds.iter().map(|b|{let best=known[&b["sourceSpan"].to_string()];json!({"sourceSpan":b["sourceSpan"],"candidateUpperBound":b["score"],"establishedTypedRoleScore":[best.0,best.1]})}).collect::<Vec<_>>());
    }else{
     linked_this_quantum=true;
     let linked=repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":grant}),c);
     match linked{
      Err(e) if e.starts_with("E_RESOURCE")=>return suspended(&s,json!({"kind":"memory","requestedMemoryBytes":memory.saturating_mul(2),"detail":e})),
      Err(e) if e.starts_with("E_CANCELLED")=>return suspended(&s,json!({"kind":"interrupted"})),
      Err(e)=>{assessed["status"]=json!("original-linkage-unavailable");assessed["detail"]=json!(e);}
      Ok(linked)=>{
       if let Err(e)=analysis::pure_closed(&linked["program"]){assessed["status"]=json!("original-pure-execution-unavailable");assessed["detail"]=json!(e);}
       else{
        let projection=if entry["language"]=="java"{super::source_projection::java(&linked["originalEntryBinding"])}else if entry["language"]=="python"{super::source_projection::python_linked_witness_projection(&linked["originalEntryBinding"],entry)}else if entry["language"]=="rust"{super::rust_repository::validate_inputs(&q["snapshot"],entry,std::iter::empty::<&Value>()).and_then(|profile|super::source_projection::rust(&profile))}else{Ok(linked["originalEntryBinding"]["inputProjection"].clone())};
        match projection{
         Ok(p)if p["schema"]=="asterion.control.source-input-projection/1"=>{
          let mut contracts=repository_probe_objective::derive(objective,entry,&p)?;
          if let Some(shape)=linked["originalEntryBinding"]["returnProjection"].get("shape"){contracts.retain(|rule|repository_probe_objective::expected_matches_shape(rule,shape));}
          else if entry["language"]=="rust"{let declared=&linked["originalEntryBinding"]["originalDeclaredValueSignature"]["returnProjection"]["shape"];let shape=if declared.is_object(){declared.clone()}else if linked["originalEntryBinding"]["returnProjection"]=="boolean"{json!({"kind":"boolean"})}else{json!({"kind":"any"})};contracts.retain(|rule|repository_probe_objective::expected_matches_shape(rule,&shape));}
          else if entry["language"]=="java"{let ty=linked["originalEntryBinding"]["returnType"].as_str().unwrap_or("");let shape=match ty{"boolean"=>json!({"kind":"boolean"}),"String"=>json!({"kind":"string"}),"int"=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),_=>Value::Null};contracts.retain(|rule|!shape.is_null()&&repository_probe_objective::expected_matches_shape(rule,&shape));}

          assessed["status"]=json!(if broad{"source-behavior-role-candidate"}else if contracts.is_empty(){"no-explicit-typed-objective-binding"}else{"source-role-candidate"});
          assessed["contracts"]=json!(contracts);assessed["sourceClosureDigest"]=linked["closureDigest"].clone();
          assessed["nativeLinkedRootResultType"]=json!(linked["semantics"]["nodes"].as_array().into_iter().flatten().find(|node|node["path"]=="/body").and_then(|node|node["resultType"].as_str()).unwrap_or("any"));
         }
         _=>assessed["status"]=json!("original-typed-projection-unavailable")
        }
       }
      }
     }
    }
    s["evaluated"].as_array_mut().unwrap().push(assessed);s["at"]=json!(at+1);
    // Expensive original linkage is a separate renewable quantum. Exact
    // declaration failures and strict dominance need no linkage, so use
    // the remaining physical work grant before serializing the same
    // complete original repository and cursor again.
    if linked_this_quantum{return suspended(&s,Value::Null);}
    continue;
   }
   if broad{
    let explicit=s["explicitObservationSymbolMentions"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();
    let groups=if explicit.is_empty(){vec![None]}else{explicit.into_iter().map(Some).collect::<Vec<_>>()};
    let mut selected=vec![];let mut ambiguous=vec![];
    for group in groups{
     let rows=s["evaluated"].as_array().into_iter().flatten().filter(|r|group.is_none_or(|name|r["entry"]["symbol"]==name)).collect::<Vec<_>>();
     let best=rows.iter().filter(|r|r["status"]=="source-behavior-role-candidate").map(|r|pair(&r["sourceBehaviorRoleScore"])).max();
     let best_lexical=rows.iter().map(|r|pair(&r["sourceBehaviorRoleScore"])).max();
     if best_lexical.is_some_and(|lexical|best.is_none_or(|linked|lexical>linked)){return finish(&s,"The best original natural role could not be linked; a less relevant callable is not substituted.");}
     let entries=rows.iter().filter(|r|r["status"]=="source-behavior-role-candidate"&&Some(pair(&r["sourceBehaviorRoleScore"]))==best).map(|r|r["entry"].clone()).collect::<Vec<_>>();
     if entries.len()!=1{ambiguous.push(json!({"explicitSymbolMention":group,"candidateEntries":entries}));}else{selected.extend(entries);}
    }
    if !ambiguous.is_empty()||selected.is_empty(){s["ambiguity"]=json!(ambiguous);return finish(&s,"Natural source role selection could not uniquely bind every original source role.");}
    s["selected"]=json!(selected);s["candidates"]=Value::Null;s["phase"]=json!(if authored{"repair"}else{"diagnose"});return suspended(&s,Value::Null);
   }
   let mut spans=BTreeMap::<String,Vec<(usize,(u64,u64,u64))>>::new();
   for (i,row) in s["evaluated"].as_array().unwrap().iter().enumerate(){for rule in row["contracts"].as_array().into_iter().flatten(){
    let r=&rule["contract"];let span=r["sourceSpan"].to_string();
    let lexical=repository_probe_objective::role_score(&r["inferredSourceRole"]);
    let result_evidence=linked_return_evidence(rule,row["nativeLinkedRootResultType"].as_str().unwrap_or("any"));
    spans.entry(span).or_default().push((i,(lexical.0,lexical.1,result_evidence)));
   }}
   if spans.is_empty(){
    let evidence=discovery(&s);let mut contributions=Vec::new();let mut contribution_extent=0u64;let contribution_memory=available/6;
    let mut compiler_frontier=None;
    if q["diagnoseOnly"]!=true{
     match super::repository_behavioral_compiler::propose(q,&evidence,c){
      Ok(Some(mut plan))=>{plan["entryDiscovery"]=evidence.clone();if exact_compiler_frontier(&plan){compiler_frontier=Some(plan);}else{retain_investigation(&mut contributions,plan,contribution_memory,&mut contribution_extent)?;}},
      Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>retain_investigation(&mut contributions,json!({"actualOriginalCompilerSourceInvestigationDeferred":e}),contribution_memory,&mut contribution_extent)?
     }
     match structural_temporal_candidate(q,&evidence,c){
      Ok(Some(mut plan)) if actual_isolated_source_candidate(&plan)=>{plan["actualOtherOriginalInvestigationContributions"]=json!(contributions);if let Some(frontier)=compiler_frontier{plan["actualAlternativeCompilerBehavioralFrontier"]=frontier;}return Ok(plan);},
      Ok(Some(plan))=>retain_investigation(&mut contributions,plan,contribution_memory,&mut contribution_extent)?,Ok(None)=>{},
      Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>retain_investigation(&mut contributions,json!({"actualOriginalStructuralTemporalInvestigationDeferred":e}),contribution_memory,&mut contribution_extent)?
     }
    }
    match repository_production_contract_invention::propose(q,&evidence,c){
     Ok(Some(mut plan)) if actual_isolated_source_candidate(&plan)=>{plan["complete"]=json!(true);plan["objectiveComplete"]=json!(false);plan["actualOtherOriginalInvestigationContributions"]=json!(contributions);if let Some(frontier)=compiler_frontier{plan["actualAlternativeCompilerBehavioralFrontier"]=frontier;}return Ok(plan);},
     Ok(Some(plan))=>retain_investigation(&mut contributions,plan,contribution_memory,&mut contribution_extent)?,Ok(None)=>{},
     Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>retain_investigation(&mut contributions,json!({"actualOriginalProductionContractInvestigationDeferred":e}),contribution_memory,&mut contribution_extent)?
    }
    let mut unresolved=finish(&s,"No original source role and typed condition established a covered objective.")?;
    unresolved["actualOtherOriginalInvestigationContributions"]=json!(contributions);
    unresolved["actualOriginalSourceOwnedDocumentationInventory"]=super::repository_semantic_search::documented::original_prose_inventory(q,c)?;
    if q["snapshot"]["files"].as_array().is_some_and(|files|files.iter().any(|f|f["path"].as_str().is_some_and(|p|p.ends_with(".py")))){
      // An untyped class is an executable source protocol, not an absent
      // entry. Preserve source observation even if no exact repair is proved.
      match super::repository_investigation::object_protocol(q,objective,&evidence,c){
       Ok(Some(protocol))=>{
        let transaction=&protocol["actualNativeObjectSourceRepairCandidate"]["actualSourceTransaction"];
        if protocol["state"]=="native-frozen-original-owned-object-source-repair-candidate"{
         if let Some((candidate,snapshot))=exact_object_transaction(&q["snapshot"],transaction)?{
          let mut report=protocol.clone();report["schema"]="asterion.control.objective-source-repair/1".into();
          report["complete"]=json!(true);report["objectiveComplete"]=json!(false);report["candidate"]=candidate;if let Some(snapshot)=snapshot{report["candidateSnapshot"]=snapshot;}
          report["ownerSuppliedEntryPoints"]=json!(false);report["independentSourceEvaluationEstablished"]=json!(false);report["originalSnapshotModified"]=json!(false);report["actualOtherOriginalInvestigationContributions"]=unresolved["actualOtherOriginalInvestigationContributions"].clone();
          if let Some(frontier)=compiler_frontier{report["actualAlternativeCompilerBehavioralFrontier"]=frontier;}
          return Ok(report);
         }
        }
        unresolved["actualOriginalOwnedObjectProtocolInvestigation"]=protocol;
       }
       Ok(None)=>{},
       Err(e) if e.starts_with("E_CANCELLED")=>return suspended(&s,json!({"kind":"interrupted"})),
       Err(e) if e.starts_with("E_INTEGRITY")=>return Err(e),
       Err(e)=>unresolved["originalOwnedObjectProtocolUnresolved"]=json!(e)
      }
    }
    // Static source investigation is an alternative to unsupported typed
    // lowering in either admitted source language, not a Python-only route.
    // The Rust guard diagnostics may themselves discover missing structural
    // representation and generate independent local compiler probes.
    if q["snapshot"]["files"].as_array().is_some_and(|files|files.iter().any(|f|f["path"].as_str().is_some_and(|p|p.ends_with(".py")||p.ends_with(".rs")))){
      unresolved["actualOriginalUntypedSourceEffectControlFlow"]=super::repository_investigation::effect_graph(&q["snapshot"],objective,memory,c)?;
      unresolved["untypedSourceEffectsAndInvariantHypothesesRetained"]=json!(true);
      if q["diagnoseOnly"]!=true{match repository_state_transaction_repair::propose(q,&unresolved["actualOriginalGoalStaticArchitecture"],&unresolved["actualOriginalUntypedSourceEffectControlFlow"],c){
       Ok(Some(mut proposed))if actual_isolated_source_candidate(&proposed)=>{proposed["entryDiscovery"]=evidence.clone();proposed["actualOtherOriginalInvestigationContributions"]=unresolved["actualOtherOriginalInvestigationContributions"].clone();return Ok(proposed);},
       Ok(Some(proposed))=>unresolved["actualOriginalFailureStateTransactionAlternatives"]=proposed,Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>unresolved["actualOriginalFailureStateTransactionAcquisitionUnresolved"]=json!(e)
      }}
    }
    if let Some(mut frontier)=compiler_frontier{frontier["actualOtherOriginalSourceInvestigations"]=unresolved;return Ok(frontier);}
    return Ok(unresolved)
   }
   let mut chosen=BTreeSet::new();let mut ambiguity=vec![];let mut return_ties=vec![];
   for (span,mut matches) in spans{matches.sort_by_key(|r|std::cmp::Reverse(r.1));let best=matches[0].1;let tied=matches.iter().take_while(|r|r.1==best).map(|r|r.0).collect::<BTreeSet<_>>();
    if tied.len()==1{let index=*tied.iter().next().unwrap();chosen.insert(index);
     let lexical_ties=matches.iter().filter(|r|r.1.0==best.0&&r.1.1==best.1).map(|r|json!({"entry":s["evaluated"][r.0]["entry"],"nativeLinkedRootResultType":s["evaluated"][r.0]["nativeLinkedRootResultType"],"linkedReturnShapeEvidence":r.1.2})).collect::<Vec<_>>();
     if lexical_ties.len()>1{return_ties.push(json!({"sourceSpan":span,"selectedEntry":s["evaluated"][index]["entry"],"candidates":lexical_ties,"sourceResultShapeUsedOnlyForOriginalRoleTieBreak":true,"independentIntendedMeaningEstablished":false}));}
    }else{ambiguity.push(json!({"sourceSpan":span,"candidateEntries":tied.iter().map(|&i|s["evaluated"][i]["entry"].clone()).collect::<Vec<_>>(),"reason":"indistinguishable source-role, typed condition and linked return shape evidence"}));}
   }
   s["ambiguity"]=json!(ambiguity);s["linkedReturnShapeRoleTieBreaks"]=json!(return_ties);
   if !s["ambiguity"].as_array().unwrap().is_empty(){return finish(&s,"Multiple original source entries have equally supported objective role bindings.")}
   let entries=chosen.iter().map(|&i|s["evaluated"][i]["entry"].clone()).collect::<Vec<_>>();
   s["selected"]=json!(entries);s["candidates"]=Value::Null;s["phase"]=json!(if q["diagnoseOnly"]==true{"diagnose"}else{"repair"});return suspended(&s,Value::Null)
   }
  }
  Some("diagnose")=>{
   // An explicitly named multi-role or explicitly constrained read-only
   // exploration retains the representative typed domain, in addition to
   // source structure/requirement witnesses. Broad unspecified exploration
   // may use the more efficient source-directed seed only.
   let selected_contracts=s["evaluated"].as_array().into_iter().flatten().any(|r|s["selected"].as_array().into_iter().flatten().any(|e|*e==r["entry"])&&r["contracts"].as_array().is_some_and(|v|!v.is_empty()));
   let targeted=q["targetedObjectiveProbes"]==true&&!(broad&&(s["explicitObservationSymbolMentions"].as_array().is_some_and(|v|v.len()>1)||selected_contracts));
   let mut child=json!({"snapshot":q["snapshot"],"entries":s["selected"],"probeObjective":objective,"grant":grant,"targetedObjectiveProbes":targeted,"includeRepositoryAuthoredEvidence":q["includeRepositoryAuthoredEvidence"]==true,"sourceDerivedStructuralProbes":broad||q["sourceDerivedStructuralProbes"]==true});
   if let Some(policy)=q.get("typedProbeCoverage"){child["typedProbeCoverage"]=policy.clone();}
   if !s["child"].is_null(){child["checkpoint"]=s["child"].clone();}
   let mut result=super::repository_probes::run(&child,c)?;
   if result["complete"]==true{result["entryDiscovery"]=discovery(&s);result["ownerSuppliedEntryPoints"]=json!(false);result["diagnoseOnly"]=json!(true);result["broadOriginalSourceObservation"]=json!(broad);result["originalSnapshotModified"]=json!(false);return Ok(result);}
   s["child"]=result["checkpoint"].take();let mut blocker=result["blocker"].take();super::include_parent_memory(&mut blocker,held);return suspended(&s,blocker);
  }
  Some("repair")=>{
   // Batch pure retained candidate observations within this physical work
   // quantum. Keep expensive source linkage/frontier expansion separate.
   // Split actual VM step and primitive grants among the possible child
   // transitions; neither per-task lifetime nor total search is bounded.
   let steps=grant["steps"].as_u64().unwrap_or(4096);
   let primitive=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
   let transitions=grant["work"].as_u64().unwrap_or(32).min(steps).min(primitive);
   if transitions==0{return Err("E_RESOURCE: positive renewable original repair grants required".into());}
   // The child probe/replay VM now batches actual cases internally. Giving
   // it a tiny fraction of the parent budget would force serialization
   // during every original case. If the quantum begins in one of those
   // stages, delegate its entire physical grant once and return the result.
   // Other transitions retain their partitioned grant and never borrow
   // unused work already delegated in this quantum.
   let initial=&s["child"]["state"];
   let batched_child=matches!(initial["phase"].as_str(),Some("fit"|"selection"|"final"))&&!initial["candidateProgram"].is_null()
     || initial["phase"]=="probe"&&initial["child"]["state"]["phase"]=="execute";
   let count=if batched_child{1}else{transitions};
   let mut local_grant=grant.clone();local_grant["steps"]=json!(steps/count);local_grant["primitiveWork"]=json!(primitive/count);local_grant["work"]=json!(1);
   for _ in 0..count{
    if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}
    let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&s)?.saturating_mul(2));
    let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
    local_grant["memoryBytes"]=json!(available);
    let st=&s["child"]["state"];
    let expensive=s["child"].is_null()||matches!(st["phase"].as_str(),Some("rank-target"|"link"|"candidate"|"expand-frontier"))||
        st["phase"]=="probe"&&(st["child"].is_null()||st["child"]["state"]["phase"]=="link")||
        matches!(st["phase"].as_str(),Some("fit"|"selection"|"final"))&&st["candidateProgram"].is_null();
    let mut child=json!({"snapshot":q["snapshot"],"entries":s["selected"],"probeObjective":objective,"grant":local_grant});
    if authored{child["repairFromOriginalAuthoredEvidence"]=json!(true);if let Some(mode)=q.get("comparePlausibleRepairs"){child["comparePlausibleRepairs"]=mode.clone();}}
    if !s["child"].is_null(){child["checkpoint"]=s["child"].clone();}
    let mut result=repository_objective_repair::run(&child,c)?;
    if result["complete"]==true{
     result["entryDiscovery"]=discovery(&s);result["ownerSuppliedEntryPoints"]=json!(false);result["sourceRoleBindingIsHypothesis"]=json!(true);
     result["retainedRepairTransitionBatching"]=json!(true);return Ok(result)
    }
    let unchanged=result["checkpoint"]==s["child"];
    s["child"]=result["checkpoint"].clone();
    let mut b=result["blocker"].clone();super::include_parent_memory(&mut b,held);
    if expensive||unchanged||!b.is_null(){return suspended(&s,b);}
   }
   return suspended(&s,Value::Null)
  }

  _=>Err("E_REVISION: source autodiscovery phase".into())
 }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn migrate_original_deep_index_cursor_without_reparsing_units(){
  let c=AtomicBool::new(false);
  let snapshot=json!({"repositoryId":"owner/source-role-migration","revision":"source","files":[
    {"path":"A.java","source":"public class A {public static boolean first(boolean value){return value;}}"},
    {"path":"B.java","source":"public class B {public static boolean second(boolean value){return !value;}}" }]});
  let r=repository::index(&json!({"snapshot":snapshot,"grant":{"work":1,"memoryBytes":128<<20}}),&c).unwrap();
  assert_eq!(r["checkpoint"]["state"]["cursor"],1);
  let mut state=json!({"child":r["checkpoint"],"phase":"index"});
  compact_start(&mut state,&json!({"snapshot":snapshot}),&c).unwrap();
  assert_eq!(state["fileAt"],1);assert_eq!(state["retiredDeepIndexUnits"],1);assert_eq!(state["candidates"].as_array().unwrap().len(),1);assert!(state["child"].is_null());
 }
 #[test]fn dominance_upper_bounds_preserve_equal_source_roles(){
  let objective="When open is false, the reservation boundary must return false.";
  let exact=json!({"symbol":"canAdmit","discoveredSourceRoleTokens":["reservation","boundary"]});
  let alternate=json!({"symbol":"eligible","discoveredSourceRoleTokens":["reservation","boundary"]});
  let unrelated=json!({"symbol":"log","discoveredSourceRoleTokens":["reservation","archive"]});
  let a=repository_probe_objective::role_upper_bounds(objective,&exact).unwrap();let b=repository_probe_objective::role_upper_bounds(objective,&alternate).unwrap();let c=repository_probe_objective::role_upper_bounds(objective,&unrelated).unwrap();
  assert_eq!(pair(&a[0]["score"]),pair(&b[0]["score"]));assert!(pair(&a[0]["score"])>pair(&c[0]["score"]));assert_eq!(a[0]["sourceSpan"],c[0]["sourceSpan"]);
 }
 #[test]fn compact_kotlin_record_candidate_relinked_from_original_repository(){
  let c=AtomicBool::new(false);
  let snapshot=json!({"repositoryId":"owner/source-role-kotlin-record","revision":"source","files":[
    {"path":"model/Account.kt","source":"package model\ndata class Account(val active: Boolean)"},
    {"path":"app/Reserve.kt","source":"package app\nimport model.Account\nfun canReserve(account: Account): Boolean = account.active"}]});
  let q=json!({"operation":"reasoning.analyze_source","files":[{"path":"app/Reserve.kt","language":"kotlin","source":snapshot["files"][1]["source"],"revision":"source"}],"memory_bytes":64<<20});
  let a=crate::reasoning::execute_cancelable(&q,&c).unwrap();
  let (rows,_)=unit_candidates(&json!({"path":"app/Reserve.kt","language":"kotlin","sourceSha256":a["files"][0]["source_sha256"],"file":a["files"][0]}));
  assert_eq!(rows.len(),1);assert_eq!(rows[0]["declarationTypeQualification"],"requires-original-record-linkage");
  let linked=repository::import(&json!({"snapshot":snapshot,"entry":rows[0]["entry"],"grant":{"memoryBytes":128<<20}}),&c).unwrap();
  let rules=repository_probe_objective::derive("When account.active is true, the reserve must return true.",&rows[0]["entry"],&linked["originalEntryBinding"]["inputProjection"]).unwrap();
  assert_eq!(rules.len(),1);
 }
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
