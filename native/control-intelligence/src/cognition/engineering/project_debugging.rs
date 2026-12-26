//! Staged project diagnosis: source-bound observation plans, exact preimage
//! repairs, and later independent outcome comparison. Never executes host tools
//! or silently substitutes an observation from the native abstract interpreter.
use super::{digest,nonempty,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn files(rows:&Value)->Result<BTreeMap<String,String>,String>{
 let arr=rows.as_array().filter(|a|!a.is_empty()&&a.len()<=128).ok_or("E_SCOPE: exact source package inventory required")?;
 let mut out=BTreeMap::new();
 for f in arr{let p=nonempty(f,"path")?;let s=f["source"].as_str().ok_or("E_SCOPE: exact source bytes required")?;
 if p.starts_with('/')||p.contains('\\')||p.split('/').any(|x|x.is_empty()||x==".."||x==".")||f["sha256"]!=hash(s)||out.insert(p,s.into()).is_some(){return Err("E_INTEGRITY: source path or bytes changed".into());}}
 Ok(out)
}
fn manifest(f:&BTreeMap<String,String>)->BTreeMap<String,String>{f.iter().map(|(p,s)|(p.clone(),hash(s))).collect()}
fn pack(f:&BTreeMap<String,String>)->Value{json!(f.iter().map(|(p,s)|json!({"path":p,"source":s,"sha256":hash(s)})).collect::<Vec<_>>())}
fn seal(domain:&str,body:&Value)->Result<Value,String>{Ok(json!({"body":body,"digest":digest(domain,body)?}))}
fn open<'a>(domain:&str,v:&'a Value)->Result<&'a Value,String>{let b=&v["body"];if !b.is_object()||v["digest"]!=digest(domain,b)?{return Err("E_INTEGRITY: debugging stage digest".into());}Ok(b)}
const PLAN:&str="control.project-debugging.plan";
const REVISION:&str="control.project-debugging.revision";
fn add(probes:&mut Vec<Value>,kind:&str,input:&Value,expected:&Value,authority:&str)->Result<(),String>{
 let body=json!({"kind":kind,"input":input,"expected":expected,"authority":authority});
 let id=digest("control.project-debugging.probe",&body)?;
 if !probes.iter().any(|v|v["id"]==id){probes.push(json!({"id":id,"body":body}));}Ok(())
}
fn invalid_variations(shape:&Value,input:&Value)->Vec<Value>{
 let mut out=vec![];if let (Some(fields),Some(obj))=(shape["fields"].as_object(),input.as_object()){
 for (k,s) in fields.iter().take(12){if !super::source_projection::record_field_optional(shape,k){let mut x=obj.clone();x.remove(k);out.push(Value::Object(x));}
 for v in [Value::Null,json!(""),json!([]),json!(false),json!({}),json!(0)]{if !source_projection::matches_value_shape(s,&v).unwrap_or(true){let mut x=obj.clone();x.insert(k.clone(),v);out.push(Value::Object(x));break;}}}
 }out
}
fn unordered_relation_sets(value:&Value)->Option<BTreeMap<String,BTreeSet<String>>>{let mut out=BTreeMap::new();for(k,v)in value.as_object()?{let rows=v.as_array()?;let set=rows.iter().map(Value::to_string).collect::<BTreeSet<_>>();if set.len()!=rows.len(){return None;}out.insert(k.clone(),set);}Some(out)}
fn equivalent(kind:&str,a:&Value,b:&Value)->bool{if kind=="unordered-public-relation-sets"{unordered_relation_sets(a).zip(unordered_relation_sets(b)).is_some_and(|(a,b)|a==b)}else{a==b}}
fn prepare(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let a=&q["sourceSystem"];let objective=nonempty(a,"originalObjective")?;
 if !matches!(a["schema"].as_str(),Some("asterion.control.invented-source-system/1"|"asterion.control.independent-sequence-algorithm/1"|"asterion.control.independent-relational-algorithm/1"))||a["completeTargetSourcePackage"]!=true||a["productionActivationAuthorized"]!=false||a["frozenProgramDigest"]!=digest("control.target-source-program",&a["program"])?{return Err("E_SCOPE: frozen isolated generated package required".into());}
 let source=files(&a["generatedFiles"])?;let target=files(&q["actualSourceFiles"])?;
 let mut probes=vec![];let mut earlier=BTreeSet::new();let kind=if a["schema"]=="asterion.control.independent-relational-algorithm/1"{"unordered-public-relation-sets"}else{"public-complete-output"};
 let originals=super::repository_system_invention::examples(&objective)?;
 for r in a["objectiveExamples"].as_array().into_iter().flatten(){let x=&r["input"];let y=&r["output"];let span=&r["sourceSpan"];let (start,end)=span[0].as_u64().zip(span[1].as_u64()).ok_or("E_EVIDENCE: objective example span missing")?;
 let s=objective.get(start as usize..end as usize).ok_or("E_EVIDENCE: objective span invalid")?;
 if !s.contains('{')||!originals.iter().any(|e|e.span==(start as usize,end as usize)&&e.input==*x&&e.output==*y)||!equivalent(kind,&b.run(&a["program"],x,c)?["output"],y){return Err("E_EVIDENCE: original source example differs from admitted semantics".into());}
 earlier.insert(x.to_string());add(&mut probes,kind,x,y,"retained-original-objective-example")?;}
 let doc=&q["independentAcceptance"];
 if !doc.is_null(){let raw=nonempty(doc,"text")?;if doc["sha256"]!=hash(&raw)||doc["sha256"]==hash(&objective){return Err("E_PROVENANCE: frozen independent original acceptance document required".into());}
 let retained=super::repository_system_invention::examples(&raw)?;
 for row in a["independentFrozenObjectiveEvaluation"].as_array().into_iter().flatten(){let span=&row["sourceSpan"];let (x,y)=span[0].as_u64().zip(span[1].as_u64()).ok_or("E_EVIDENCE: independent source span absent")?;
 let text=raw.get(x as usize..y as usize).ok_or("E_EVIDENCE: independent source span invalid")?;
 if row["sourceSha256"]!=doc["sha256"]||!text.contains('{')||!retained.iter().any(|e|e.span==(x as usize,y as usize)&&e.input==row["input"]&&e.output==row["expected"])||earlier.contains(&row["input"].to_string()){return Err("E_PROVENANCE: independent acceptance overlap".into());}
 add(&mut probes,kind,&row["input"],&row["expected"],"separately-authored-acceptance-retained-before-debugging")?;}
 }
 if let Some(first)=a["objectiveExamples"].as_array().and_then(|v|v.first()){
 for x in invalid_variations(&a["derivedPublicInputInterface"],&first["input"]){if !source_projection::matches_value_shape(&a["derivedPublicInputInterface"],&x)?{add(&mut probes,"invalid-input-rejection",&x,&json!({"rejected":true,"persistedStateUnchanged":true}),"native-derived-public-interface-contract")?;}}
 add(&mut probes,"repeat-determinism",&first["input"],&json!({"twoResultsIdentical":true}),"native-derived-pure-frozen-program-law")?;
 }
 let effects=&a["effectArchitecture"];
 if effects["complete"]==true{
 let doc=&q["independentEffectWorkflow"];let raw=nonempty(doc,"text")?;
 if doc["sha256"]!=hash(&raw)||doc["sha256"]!=effects["independentEffectWorkflowSourceSha256"]{return Err("E_PROVENANCE: exact original effect workflow document required".into());}
 let w:Value=serde_json::from_str(&raw).map_err(|_|"E_EVIDENCE: original effect workflow document")?;
 if w["schema"]!="asterion.control.independent-effect-workflows/1"||w["originalObjective"]!=objective{return Err("E_EVIDENCE: original effect workflow objective changed".into());}
 for row in w["cases"].as_array().into_iter().flatten(){add(&mut probes,"isolated-fake-service-complete-workflow",&json!({"requestInput":row["requestInput"],"responseFixture":row["serviceResponse"]}),&json!({"request":row["expectedRequest"],"output":row["expectedOutput"]}),"separately-authored-acceptance-retained-before-debugging")?;}
 for row in w["lifecycleScenarios"].as_array().into_iter().flatten(){add(&mut probes,"isolated-job-lifecycle-event-history",&row["events"],&row["expectedStates"],"separately-authored-acceptance-retained-before-debugging")?;}
 }
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};
 let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;
 let obligations=language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?;
 let mut missing=vec![];for (p,s) in &source{if target.get(p)!=Some(s){missing.push(json!({"path":p,"expectedSourceSha256":hash(s),"observedSourceSha256":target.get(p).map(|s|hash(s))}));}}
 let body=json!({"schema":"asterion.control.project-debugging-plan/1","originalObjective":objective,"originalObjectiveSha256":hash(&objective),"originalObligationContract":obligations,"originalGeneratedFiles":pack(&source),"originalGeneratedManifest":manifest(&source),"actualBaselineManifest":manifest(&target),"generatedDrift":missing,"frozenProgramDigest":a["frozenProgramDigest"],"targetLanguage":a["targetLanguageSelection"]["selectedLanguage"],"observationPlan":probes,"requiresActualHostObservations":true,"externalEffectsAuthorized":false});
 seal(PLAN,&body)
}
fn safe_ident(x:&str)->bool{!x.is_empty()&&x.len()<=128&&x.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&x.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn declared_java(s:&str,symbol:&str)->Option<String>{
 let mut package=None;for line in s.lines(){let t=line.trim();if let Some(p)=t.strip_prefix("package ").and_then(|x|x.strip_suffix(';')){if p.split('.').all(safe_ident){package=Some(p.to_owned());}}}
 let tokens=s.split(|c:char|!c.is_ascii_alphanumeric()&&c!='_').filter(|x|!x.is_empty()).collect::<Vec<_>>();
 if tokens.windows(2).any(|x|matches!(x[0],"class"|"interface"|"enum"|"record")&&x[1]==symbol){package.map(|p|format!("{p}.{symbol}"))}else{None}
}
fn import_alternative(f:&BTreeMap<String,String>,p:&str,symbol:&str)->Option<(String,String)>{
 if !safe_ident(symbol){return None;}let src=f.get(p)?;
 if p.ends_with(".java"){let found=f.iter().filter(|(k,_)|*k!=p&&k.ends_with(".java")).filter_map(|(_,s)|declared_java(s,symbol)).collect::<BTreeSet<_>>();
 if found.len()!=1{return None;}let name=found.into_iter().next()?;let line=format!("import {name};");if src.contains(&line){return None;}
 let i=src.find("package ")?;let start=i+src[i..].find(';')?+1;let new=format!("{}\n{}\n{}",&src[..start],line,&src[start..]);return Some((new,name));}
 if p.ends_with(".py"){let parent=p.rsplit_once('/').map(|x|x.0).unwrap_or("");let mut options=BTreeSet::new();
 for (k,s) in f{let dir=k.rsplit_once('/').map(|x|x.0).unwrap_or("");if k==p||dir!=parent||!k.ends_with(".py"){continue;}let module=k.rsplit('/').next()?.strip_suffix(".py")?;if !safe_ident(module){continue;}if s.lines().any(|l|l.starts_with(&format!("def {symbol}("))||l.starts_with(&format!("class {symbol}("))){options.insert(module.to_owned());}}
 if options.len()!=1{return None;}let module=options.into_iter().next()?;let line=format!("from {module} import {symbol}");if src.contains(&line)||src.contains("from __future__")||src.starts_with("#!")||src.starts_with("\"\"\"")||src.starts_with("'''"){return None;}return Some((format!("{line}\n{src}"),module));}
 None
}
fn report<'a>(v:&'a Value,pin:&Value,manifest:&Value)->Result<&'a Value,String>{
 let b=&v["body"];if v["digest"]!=digest("control.project-debugging.host-observation",b)?||b["planDigest"]!=*pin||b["sourceManifest"]!=*manifest||b["schema"]!="asterion.control.project-debugging-host-observation/1"{return Err("E_INTEGRITY: host observation not bound to exact source and plan".into());}Ok(b)
}
fn propose(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let p=open(PLAN,&q["plan"])?;let mut src=files(&q["actualSourceFiles"])?;if json!(manifest(&src))!=p["actualBaselineManifest"]{return Err("E_INTEGRITY: baseline package changed".into());}
 let r=report(&q["baselineObservation"],&q["plan"]["digest"],&p["actualBaselineManifest"])?;
 let prior=files(&p["originalGeneratedFiles"])?;let diagnostics=r["diagnostics"].as_array().ok_or("E_SCOPE: actual host diagnostics required")?;
 let mut repairs=vec![];let mut unresolved=vec![];let mut grouped=BTreeMap::<String,Vec<&Value>>::new();
 for d in diagnostics{if c.load(Ordering::Acquire){return Err("E_CANCELLED: debugging".into());}b.spend(1,1)?;let path=nonempty(d,"path")?;if d["kind"]=="missing-source-file"&&!src.contains_key(&path)&&prior.contains_key(&path){grouped.entry(path).or_default().push(d);continue;}
 let Some(s)=src.get(&path)else{unresolved.push(d.clone());continue;};let Some((a,z))=d["startByte"].as_u64().zip(d["endByte"].as_u64())else{unresolved.push(d.clone());continue;};
 if d["sourceSha256"]!=hash(s)||s.get(a as usize..z as usize)!=d["exactToken"].as_str(){return Err("E_INTEGRITY: diagnostic source span changed".into());}grouped.entry(path).or_default().push(d);}
 for(path,ds)in grouped{let before=src.get(&path).cloned();let proposal=if let Some(original)=prior.get(&path).filter(|s|Some(*s)!=before.as_ref()){Some((original.clone(),"restore-exact-frozen-generated-component".to_owned()))}else if ds.iter().all(|d|d["kind"]=="unresolved-symbol"&&d["exactToken"]==ds[0]["exactToken"]){ds[0]["exactToken"].as_str().and_then(|symbol|import_alternative(&src,&path,symbol)).map(|(s,why)|(s,format!("unique-local-declaration-import:{why}")))}else{None};
 if let Some((new,why))=proposal{repairs.push(json!({"path":path,"beforeSha256":before.as_ref().map(|s|hash(s)),"afterSha256":hash(&new),"sourceBefore":before,"sourceAfter":new,"inferredRepair":why,"observedDiagnosticCount":ds.len()}));src.insert(path,new);}else{unresolved.extend(ds.into_iter().cloned());}}
 let body=json!({"schema":"asterion.control.project-debugging-revision/1","planDigest":q["plan"]["digest"],"baselineObservationDigest":q["baselineObservation"]["digest"],"baselineSourceManifest":p["actualBaselineManifest"],"candidateSourceManifest":manifest(&src),"candidateSourceFiles":pack(&src),"sourceTransactions":repairs,"unresolvedDiagnostics":unresolved,"nativeHostExecutionEstablished":false,"actualRepairQualificationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false});
 seal(REVISION,&body)
}
fn observations(rows:&Value,plan:&Value)->Result<BTreeMap<String,Value>,String>{
 let mut out=BTreeMap::new();for row in rows.as_array().ok_or("E_SCOPE: actual probe outcomes")?{let id=nonempty(row,"probeId")?;if !plan["observationPlan"].as_array().into_iter().flatten().any(|x|x["id"]==id)||out.insert(id,row["actual"].clone()).is_some(){return Err("E_INTEGRITY: unknown or duplicate probe observation".into());}}Ok(out)
}
fn qualify(q:&Value)->Result<Value,String>{
 let p=open(PLAN,&q["plan"])?;let rev=open(REVISION,&q["revision"])?;if rev["planDigest"]!=q["plan"]["digest"]||rev["baselineObservationDigest"]!=q["baselineObservation"]["digest"]||json!(manifest(&files(&rev["candidateSourceFiles"])?))!=rev["candidateSourceManifest"]{return Err("E_INTEGRITY: candidate source or debugging lineage changed".into());}
 let prior=report(&q["baselineObservation"],&q["plan"]["digest"],&p["actualBaselineManifest"])?;let next=report(&q["candidateObservation"],&q["plan"]["digest"],&rev["candidateSourceManifest"])?;
 let old=observations(&prior["probeOutcomes"],p)?;let new=observations(&next["probeOutcomes"],p)?;let mut outcomes=vec![];let mut improved=0;let mut regressions=0;let mut missing=0;let mut failed=0;let mut independent=0;
 for probe in p["observationPlan"].as_array().into_iter().flatten(){let id=probe["id"].as_str().ok_or("E_INTEGRITY: probe id")?;let expected=&probe["body"]["expected"];let x=old.get(id);let y=new.get(id);let kind=probe["body"]["kind"].as_str().unwrap_or("");let pass=y.is_some_and(|actual|equivalent(kind,actual,expected));let before=x.is_some_and(|actual|equivalent(kind,actual,expected));if before&&!pass{regressions+=1;}if x.is_some()&&!before&&pass{improved+=1;}if y.is_none(){missing+=1;}else if !pass{failed+=1;}if pass&&probe["body"]["authority"]=="separately-authored-acceptance-retained-before-debugging"{independent+=1;}
 outcomes.push(json!({"probeId":id,"expected":expected,"baselineReportedActual":x,"candidateReportedActual":y,"matched":pass}));}
 let build_recovered=prior["buildSucceeded"]==false&&next["buildSucceeded"]==true;
 let bounded=next["buildSucceeded"]==true&&regressions==0&&missing==0&&failed==0&&independent>=2&&(improved>0||build_recovered)&&rev["sourceTransactions"].as_array().is_some_and(|x|!x.is_empty());
 Ok(json!({"schema":"asterion.control.project-debugging-assessment/1","state":if bounded{"reported-host-observations-support-bounded-candidate-improvement"}else{"candidate-improvement-unresolved"},"originalObjective":p["originalObjective"],"originalObligationContract":p["originalObligationContract"],"allNonExampleObligationsStillRequireIndependentOutcomeEvidence":true,"reportedBuildRecovered":build_recovered,"reportedImprovementCount":improved,"reportedRegressionCount":regressions,"missingProbeCount":missing,"reportedFailedProbeCount":failed,"independentAcceptanceMatched":independent,"outcomes":outcomes,"reportedEvidenceSourceAuthenticatedByNative":false,"actualHostExecutionEstablishedByNative":false,"actualObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false}))
}
/// Seal a separately retained host observation without claiming the caller's
/// build or execution was authenticated by the native kernel. This is a
/// transport adapter, not execution authority; exact raw diagnostic log bytes
/// and source manifests remain available for independent review.
fn retain(q:&Value)->Result<Value,String>{
 let p=open(PLAN,&q["plan"])?;let manifest=if q["revision"].is_null(){p["actualBaselineManifest"].clone()}else{let r=open(REVISION,&q["revision"])?;if r["planDigest"]!=q["plan"]["digest"]{return Err("E_INTEGRITY: observation candidate lineage".into());}r["candidateSourceManifest"].clone()};
 let raw=&q["reportedHostObservation"];let artifact=nonempty(raw,"rawDiagnosticLog")?;
 if raw["sourceManifest"]!=manifest||raw["rawDiagnosticLogSha256"]!=hash(&artifact)||!raw["buildSucceeded"].is_boolean()||!raw["diagnostics"].is_array(){return Err("E_INTEGRITY: complete source-bound host observation required".into());}
 observations(&raw["probeOutcomes"],p)?;
 let body=json!({"schema":"asterion.control.project-debugging-host-observation/1","planDigest":q["plan"]["digest"],"sourceManifest":manifest,"rawDiagnosticLog":artifact,"rawDiagnosticLogSha256":raw["rawDiagnosticLogSha256"],"buildSucceeded":raw["buildSucceeded"],"diagnostics":raw["diagnostics"],"probeOutcomes":raw["probeOutcomes"],"hostOrigin":raw["hostOrigin"],"nativeHostExecutionAuthenticated":false,"externalEffectsAuthorized":false});
 seal("control.project-debugging.host-observation",&body)
}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{let mut b=Budget::new(q)?;b.memory(q)?;match q["stage"].as_str(){Some("prepare")=>prepare(q,&mut b,c),Some("retain-observation")=>retain(q),Some("propose")=>propose(q,&mut b,c),Some("qualify")=>qualify(q),_=>Err("E_SCOPE: debugging stage required".into())}}
