//! Whole-project compiler/worker continuation. Freeze original objective,
//! independent acceptance, exact source inventory and a bounded generation
//! lineage before any externally authorized compilation. Compiler evidence
//! may propose source-only edits; actual original behavior remains a separate
//! assessment, never fabricated from the repaired candidate.
use super::{compiler_diagnostic_adapter as adapter,compiler_source_repair,digest,nonempty,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
#[path="compiler_failure_graph.rs"] mod failure_graph;
#[path="runtime_source_diagnostic_adapter.rs"] mod runtime_diagnostic;
#[path="runtime_static_source_repair.rs"] mod runtime_static_repair;
#[path="runtime_joint_source_repair.rs"] mod runtime_joint_repair;
#[path="source_ui_review.rs"] mod source_ui_review;
#[path="compiler_revision_experience.rs"] mod revision_experience;
#[path="compiler_revision_incumbent.rs"] mod revision_incumbent;
#[path="compiler_causal_objective_review.rs"] mod causal_review;
const PLAN:&str="asterion.control.reviewed-project-verification-plan/1";
fn source_rows(value:&Value)->bool{value.as_array().is_some_and(|rows|!rows.is_empty())}
fn source_transaction(a:&Value)->Option<&Value>{
 ["isolatedSourceTransaction","actualSourceTransaction","sourceProposal"].iter().find_map(|key|a.get(*key).filter(|v|source_rows(&v["sourceEdits"])))
}
fn candidate_source(a:&Value)->bool{
 source_rows(&a["candidateSnapshot"]["files"])||source_rows(&a["generatedFiles"])||source_rows(&a["candidateSourceFiles"])||source_transaction(a).is_some()
}
fn select_artifact(a:&Value,reviewed:&Value)->Result<Value,String>{
 if a["schema"]=="asterion.control.whole-project-original-goal/1"{let rows=a["nativeEngineeringRouteResults"].as_array().into_iter().flatten().filter_map(|r|r.get("result")).filter(|r|candidate_source(r)).collect::<Vec<_>>();
 if let Some(identity)=reviewed.as_str().filter(|v|!v.is_empty()){let mut matching=Vec::new();for row in &rows{if digest("control.original-engineering-candidate-review",row)?==identity&&!matching.contains(row){matching.push(*row);}}if matching.len()!=1{return Err("E_INTEGRITY: reviewed original source candidate absent or ambiguous".into());}return Ok(matching[0].clone());}if rows.len()!=1{return Err("E_SCOPE: original whole-project result requires explicit exact candidate review among competing source alternatives".into());}return Ok(rows[0].clone());}
 Ok(a.clone())
}
fn snapshot(q:&Value,a:&Value,b:&mut Budget,c:&AtomicBool)->Result<BTreeMap<String,String>,String>{
 if let Some(rows)=a["candidateSnapshot"].get("files").filter(|v|source_rows(v)){let f=adapter::sources_admitted(rows,b,c,true)?;if a.get("candidateSourceManifest").is_some()&&a["candidateSourceManifest"]!=json!(adapter::manifest(&f)){return Err("E_INTEGRITY: original candidate source manifest changed".into());}return Ok(f);}
 if let Some(rows)=a.get("generatedFiles").filter(|v|v.as_array().is_some_and(|x|!x.is_empty())){return adapter::sources_admitted(rows,b,c,false);}
 if let Some(rows)=a.get("candidateSourceFiles").filter(|v|v.as_array().is_some_and(|x|!x.is_empty())){let f=adapter::sources_admitted(rows,b,c,false)?;if a["candidateSourceManifest"]!=json!(adapter::manifest(&f)){return Err("E_INTEGRITY: exact isolated source candidate manifest changed".into());}return Ok(f);}
 let mut f=adapter::sources_admitted(&q["originalSourceFiles"],b,c,false)?;
 let tx=source_transaction(a).ok_or("E_SCOPE: concrete original source candidate transaction required")?;
 let edits=tx["sourceEdits"].as_array().filter(|x|!x.is_empty()).ok_or("E_SCOPE: exact source edit inventory")?;let mut seen=BTreeSet::new();
 for e in edits{if c.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: exact reviewed compiler source transaction".into());}let p=nonempty(e,"path")?;let after=e["afterSource"].as_str().or_else(||e["replacementSource"].as_str()).ok_or("E_SCOPE: exact candidate source bytes")?;b.spend(1,after.len()as u64/64+1)?;if !seen.insert(p.clone())||e["afterSha256"]!=adapter::sha(after)||f.get(&p).map(|s|adapter::sha(s))!=e["beforeSha256"].as_str().map(str::to_owned)||e["beforeSource"].as_str().is_some_and(|before|f.get(&p).map(String::as_str)!=Some(before)){return Err("E_INTEGRITY: original source transaction preimage changed".into());}f.insert(p,after.into());}
 adapter::verify_admitted_source_map(&f,b,c)?;Ok(f)
}
fn add(probes:&mut Vec<Value>,kind:&str,input:&Value,expected:&Value,entry:&Value,source:&Value)->Result<(),String>{let body=json!({"kind":kind,"input":input,"expected":expected,"entry":entry,"originalEvidence":source});
 let id=digest("control.original-project-independent-probe",&body)?;if probes.iter().any(|r|r["id"]==id){return Err("E_PROVENANCE: duplicate original source probe".into());}probes.push(json!({"id":id,"body":body}));Ok(())}
/// Independent labels may describe only semantically required observables of
/// a complete callable return. The actual unprojected return is retained;
/// unspecified telemetry, witnesses, etc. are not copied as expected labels.
fn validated_projection(paths:&Value,expected:&Value)->Result<Value,String>{
 let rows=paths.as_array().filter(|v|!v.is_empty()&&v.len()<=32).ok_or("E_SCOPE: bounded independently specified observable paths required")?;
 let labels=expected.as_object().ok_or("E_EVIDENCE: expected observable map required")?;let mut unique=BTreeSet::new();
 for row in rows{let path=row.as_str().filter(|s|s.starts_with('/')&&s.len()<=512).ok_or("E_SCOPE: exact return JSON pointer required")?;
   if path.split('/').skip(1).any(|p|{let mut chars=p.chars();while let Some(c)=chars.next(){if c=='~'&&!matches!(chars.next(),Some('0'|'1')){return true;}}false})||!unique.insert(path.to_owned())||!labels.contains_key(path){return Err("E_EVIDENCE: duplicate or invalid independent observable path".into());}
 }
 if labels.len()!=unique.len(){return Err("E_EVIDENCE: expected labels must describe exactly the projected observables".into());}
 Ok(paths.clone())
}
fn actual_matches(entry:&Value,expected:&Value,actual:&Value)->bool{
 if entry["returnMode"]=="complete-return-with-independent-projection"{
   let Ok(paths)=validated_projection(&entry["returnProjection"],expected)else{return false;};
   return paths.as_array().unwrap().iter().all(|p|{let path=p.as_str().unwrap();actual.pointer(path).is_some_and(|v|expected.get(path)==Some(v))});
 }
 expected==actual
}
fn acceptance(q:&Value,a:&Value,objective:&str)->Result<Vec<Value>,String>{let mut out=vec![];let doc=&q["independentEvaluationDocument"];let text=nonempty(doc,"text")?;let sha=adapter::sha(&text);if doc["sha256"]!=sha||sha==adapter::sha(objective)||doc["sourceRoot"]==a["sourceRoot"]||doc["sourceRoot"]==q["candidateArtifact"]["sourceRoot"]{return Err("E_PROVENANCE: independently authored original project behavior document required".into());}
 if let Ok(v)=serde_json::from_str::<Value>(&text){let schema=v["schema"].as_str().unwrap_or("");if !matches!(schema,"asterion.control.independent-source-project-acceptance/1"|"asterion.control.independent-repository-feature-workflows/1"){return Err("E_SCOPE: unadmitted original independent project assessment schema".into());}if v["originalObjective"]!=objective{return Err("E_EVIDENCE: original assessed objective changed".into());}
 for r in v["cases"].as_array().filter(|x|(2..=128).contains(&x.len())).ok_or("E_EVIDENCE: original independent source project cases required")?{let entry=if r.get("originalPublicPort").is_some(){json!({"originalPublicPort":r["originalPublicPort"]})}else{let mut entry=json!({"module":r["module"],"symbol":r["symbol"]});if let Some(mode)=r["argumentMode"].as_str().filter(|v|matches!(*v,"record"|"named-fields")){entry["argumentMode"]=json!(mode);}if r["returnMode"]=="complete-return"{entry["returnMode"]=json!("complete-return");}
 else if r["returnMode"]=="complete-return-with-independent-projection"{entry["returnMode"]=r["returnMode"].clone();entry["returnProjection"]=validated_projection(&r["returnProjection"],&r["expected"])?;}entry};if r.get("expected").is_none(){return Err("E_EVIDENCE: original independent case expected outcome absent".into());}add(&mut out,"original-independent-public-source-case",&r["input"],&r["expected"],&entry,&json!({"sourceRoot":doc["sourceRoot"],"sourceSha256":sha}))?;}}
 else{let fit=super::repository_system_invention::examples(objective).unwrap_or_default();for r in super::repository_system_invention::examples(&text)?{if fit.iter().any(|x|x.input==r.input){return Err("E_PROVENANCE: independent behavior case reuses original fitting input".into());}add(&mut out,"original-independent-public-source-case",&r.input,&r.output,&Value::Null,&json!({"sourceRoot":doc["sourceRoot"],"sourceSha256":sha,"originalSpan":[r.span.0,r.span.1]}))?;}}
 if out.len()<2{return Err("E_EVIDENCE: two distinct independently authored original behavior cases required".into());}Ok(out)
}
fn target_profile(a:&Value,f:&BTreeMap<String,String>)->Result<&'static str,String>{
 let target=a["targetLanguageSelection"]["selectedLanguage"].as_str().filter(|v|!v.is_empty()).or_else(||a["targetLanguage"].as_str().filter(|v|!v.is_empty())).unwrap_or("");
 if target=="polyglot-direct"{
    let modules=a["directTargetModuleLanguages"].as_object().ok_or("E_SCOPE: exact mixed source language ownership required")?;
    let languages=modules.values().filter_map(Value::as_str).collect::<BTreeSet<_>>();
    let jvm=BTreeSet::from(["java","kotlin"]);let cabi=BTreeSet::from(["c","cpp"]);let web=BTreeSet::from(["javascript","typescript"]);
    return if languages==jvm&&f.contains_key("pom.xml")&&f.keys().any(|p|p.ends_with(".java"))&&f.keys().any(|p|p.ends_with(".kt")){Ok("offline-direct-jvm-mixed")}
    else if languages==cabi&&f.contains_key("CMakeLists.txt")&&f.keys().any(|p|p.ends_with(".c"))&&f.keys().any(|p|p.ends_with(".cpp")){Ok("offline-direct-cabi-mixed")}
    else if languages==web&&f.contains_key("tsconfig.json")&&f.contains_key("package.json")&&f.keys().any(|p|p.ends_with(".ts"))&&f.keys().any(|p|p.ends_with(".js")){Ok("offline-direct-web-mixed")}
    else{Err("E_SCOPE: exact mixed source toolchain and source inventory unresolved".into())};
 }
 let profile=match target{"android-java"|"android-kotlin"=>"offline-gradle-android","rust"=>"offline-rust","python"=>"offline-python","javascript"=>"offline-node","typescript"=>"offline-typescript","java"=>"offline-java","kotlin"=>"offline-kotlin","c"=>"offline-c","cpp"=>"offline-cpp",_=>{
 if f.contains_key("settings.gradle")||f.contains_key("settings.gradle.kts"){"offline-gradle-android"}else if f.contains_key("Cargo.toml"){"offline-rust"}else if f.contains_key("tsconfig.json"){"offline-typescript"}else if f.contains_key("pyproject.toml"){"offline-python"}else if f.contains_key("pom.xml"){"offline-java"}else if f.contains_key("package.json"){"offline-node"}else if f.contains_key("CMakeLists.txt"){if f.keys().any(|p|p.ends_with(".cpp")||p.ends_with(".cc")){"offline-cpp"}else{"offline-c"}}else{return Err("E_SCOPE: actual source project verification toolchain unresolved".into());}}};Ok(profile)
}
/// Recognize actual named source languages, not a closed inventory of
/// application domains. Build-script extensions are handled by their
/// descriptors, not miscounted as application implementation languages.
fn source_languages(f:&BTreeMap<String,String>)->BTreeSet<&'static str>{f.keys().filter_map(|p|{
 let name=p.rsplit('/').next()?;if matches!(name,"settings.gradle.kts"|"build.gradle.kts"){return None;}
 match name.rsplit_once('.')?.1{"py"|"pyw"=>Some("python"),"rs"=>Some("rust"),"js"|"mjs"|"cjs"|"jsx"=>Some("javascript"),"ts"|"tsx"|"mts"|"cts"=>Some("typescript"),"java"=>Some("java"),"kt"|"kts"=>Some("kotlin"),"c"=>Some("c"),"cc"|"cpp"|"cxx"=>Some("cpp"),_=>None}
 }).collect()}
/// A source-backed mixed build profile is available to arbitrary native
/// generation or reviewed repositories, not just the predefined direct
/// mixed generator. This only identifies an existing *proposed* compiler
/// profile; it does not prove build configuration semantics or approve a
/// command. A separate exact trusted worker approval/receipt is mandatory.
fn declared_kotlin_maven_tool(pom:&str)->bool{
 // A declaration is only evidence that this existing trusted profile is
 // relevant, never proof that Maven actually configured or compiled it.
 let mut rest=pom;let mut text=String::new();while let Some(at)=rest.find("<!--"){text.push_str(&rest[..at]);let Some(end)=rest[at+4..].find("-->")else{return false;};rest=&rest[at+4+end+3..];}text.push_str(rest);
 let compact=text.chars().filter(|ch|!ch.is_whitespace()).collect::<String>();compact.contains("<artifactId>kotlin-maven-plugin</artifactId>")&&compact.contains("<groupId>org.jetbrains.kotlin</groupId>")
}
fn manifest_mixed_profile(f:&BTreeMap<String,String>,languages:&BTreeSet<&str>)->Result<Option<&'static str>,String>{
 let jvm=BTreeSet::from(["java","kotlin"]);let cabi=BTreeSet::from(["c","cpp"]);let web=BTreeSet::from(["javascript","typescript"]);
 let root_descriptors=f.keys().filter(|p|!p.contains('/')).filter_map(|p|match p.as_str(){"pom.xml"=>Some("jvm"),"CMakeLists.txt"=>Some("cabi"),"tsconfig.json"|"package.json"=>Some("web"),"settings.gradle"|"settings.gradle.kts"|"build.gradle"|"build.gradle.kts"=>Some("gradle"),"Cargo.toml"=>Some("rust"),"pyproject.toml"=>Some("python"),_=>None}).collect::<BTreeSet<_>>();
 let compatible=|kind|root_descriptors==BTreeSet::from([kind]);
 if root_descriptors.len()>1{return Err("E_SCOPE: competing original root build descriptors require explicit reviewed toolchain".into());}
 // Do not reinterpret unrelated auxiliary sources as a direct mixed ABI.
 // Existing single-root package admission remains available.
 if languages!=&jvm&&languages!=&cabi&&languages!=&web{return Ok(None);}
 if languages==&jvm&&compatible("jvm")&&f.get("pom.xml").is_some_and(|pom|declared_kotlin_maven_tool(pom))&&f.keys().any(|p|p.ends_with(".kt")){
  // Kotlin source must be present in addition to Java. Maven's actual
  // Kotlin integration/dependencies are established only by trusted build.
  return Ok(Some("offline-direct-jvm-mixed"));
 }
 if languages==&cabi&&compatible("cabi")&&f.contains_key("CMakeLists.txt"){return Ok(Some("offline-direct-cabi-mixed"));}
 if languages==&web&&compatible("web")&&f.contains_key("package.json")&&f.contains_key("tsconfig.json"){
  // tsc alone cannot establish JS participation when the actual selected
  // config does not admit it. No guessed inherited config or package script.
  if let(Ok(ts),Ok(package))=(serde_json::from_str::<Value>(&f["tsconfig.json"]),serde_json::from_str::<Value>(&f["package.json"])){if ts.is_object()&&package.is_object()&&(ts["compilerOptions"]["allowJs"]==true||ts["compilerOptions"]["checkJs"]==true&&ts["compilerOptions"]["allowJs"]!=false){return Ok(Some("offline-direct-web-mixed"));}}
 }
 // Gradle may legitimately contain Java and Kotlin application sources;
 // preserve the existing explicit Gradle/Android manifest profile rather
 // than misclassifying the project as direct Maven.
 if languages==&jvm&&compatible("gradle")&&(f.contains_key("settings.gradle")||f.contains_key("settings.gradle.kts")){return Ok(None);}
 Err("E_SCOPE: mixed source build profile unresolved; exact compatible root build descriptor required".into())
}
/// Reuse the same source language/manifest inference for actual diagnostic
/// and independent verification. An explicit reviewed target remains the
/// authority; never replace it with a guessed toolchain.
fn source_target_profile(a:&Value,f:&BTreeMap<String,String>)->Result<&'static str,String>{
 let explicit=a["targetLanguageSelection"]["selectedLanguage"].as_str().filter(|v|!v.is_empty()).or_else(||a["targetLanguage"].as_str().filter(|v|!v.is_empty()));
 let languages=source_languages(f);
 if let Some(target)=explicit{
  // Preserve explicit direct module ownership when supplied; an explicit
  // generic mixed target without such metadata may still be resolved by
  // the actual compatible project descriptor (not a guessed language).
  if target=="polyglot-direct"&&a["directTargetModuleLanguages"].is_null(){return manifest_mixed_profile(f,&languages)?.ok_or("E_SCOPE: original direct mixed target toolchain unresolved".into());}
  return target_profile(a,f);
 }
 if languages.len()>1{if let Some(profile)=manifest_mixed_profile(f,&languages)?{return Ok(profile);}}
 match target_profile(a,f){Ok(v)=>Ok(v),Err(e)=>{if languages.len()!=1{return Err(e);}target_profile(&json!({"targetLanguage":languages.first()}),f)}}
}
fn seal(body:&Value)->Result<Value,String>{let text=serde_json::to_string(body).map_err(|e|e.to_string())?;Ok(json!({"body":body,"planJson":text,"planSha256":adapter::sha(&text)}))}
fn open(plan:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Value,BTreeMap<String,String>),String>{b.memory(plan)?;let text=plan["planJson"].as_str().filter(|s|!s.is_empty()).ok_or("E_SCOPE: exact worker build plan bytes")?;let body:Value=serde_json::from_str(text).map_err(|_|"E_TYPE: exact worker build plan bytes")?;
 if plan["planSha256"]!=adapter::sha(&text)||plan["body"]!=body||body["schema"]!=PLAN||body["ownerApprovalRequired"]!=true||body["newBuildAuthorized"]!=false||body["externalEffectsAuthorized"]!=false||body["productionActivationAuthorized"]!=false||body["publicationAuthorized"]!=false{return Err("E_INTEGRITY: exact reviewed worker plan changed".into());}
 if body["actualPriorAssessmentPhase"].is_null()&&!body["previousWorkerCompilerProfileSha256"].is_null()&&body["previousWorkerProfileSha256"].is_null(){return Err("E_INTEGRITY: compiler-only profile requires reviewed fresh assessment".into());}
 let f=adapter::sources_admitted(&body["candidateSourceFiles"],b,c,false)?;let manifest=json!(adapter::manifest(&f));if body["candidateSourceManifest"]!=manifest||body["candidateSourceManifestSha256"]!=adapter::sha(&manifest.to_string()){return Err("E_INTEGRITY: candidate source inventory changed".into());}if !body["diagnosticMode"].is_null(){if body["diagnosticMode"]!=DIAGNOSTIC_MODE||body["independentBehaviorQualificationPermitted"]!=false||body["independentProbePlan"]!=json!([])||!body["candidateDerivedSelfAssessment"].is_null()||!body["originalDiagnosticSourceManifest"].is_object()||body["originalDiagnosticRepositoryIdentity"]["sourceManifest"]!=body["originalDiagnosticSourceManifest"]||body["generation"]==0&&body["candidateSourceManifest"]!=body["originalDiagnosticSourceManifest"]||(body["candidateArtifactDigest"]!=digest("control.original-repository-diagnostic-source-identity",&body["originalDiagnosticRepositoryIdentity"])?&&!(body["actualGeneratedCandidateDiagnosticOnly"]==true&&body["candidateArtifactDigest"].as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))&&body["candidateArtifactDigest"]==body["originalDiagnosticRepositoryIdentity"]["actualOriginalCandidateArtifactDigest"])){return Err("E_INTEGRITY: exact original compiler diagnostic-only plan changed".into());}}else if body["independentProbePlan"].as_array().is_none_or(|rows|rows.len()<2){return Err("E_EVIDENCE: original independently authored behavior plan required".into());}if !body["behaviorProbeRole"].is_null()&&(body["behaviorProbeRole"]!="development-regression"||body["freshIndependentOriginalBehaviorAssessmentRequired"]!=true||!body["diagnosticMode"].is_null()||body["generation"]==0&&body["actualInitialAssessmentReusesOriginalCaseMaterial"]!=true){return Err("E_INTEGRITY: reused behavior probe authority changed".into());}if !body["retainedOriginalSourceIncumbent"].is_null(){let history=body["priorCompilerAndBehaviorReceipts"].as_array().ok_or("E_SCOPE: original retained incumbent source lineage")?;revision_incumbent::reopen(&body,&f,history)?;}causal_review::validate(&body)?;validate_fresh_phase(&body)?;Ok((body,f))}
const DIAGNOSTIC_MODE:&str="original-source-compiler-diagnostics-only";
/// Original source can reach the authorized compiler before a new native
/// semantic mechanism or an independently authored behavioral oracle exists.
/// The result is a reviewable compile-only plan, never compiler execution or
/// evidence of intended behavior. Every later changed source generation still
/// needs exact existing owner/worker approval.
fn original_diagnostic_plan(snapshot:&Value,objective:&str,obligations:&Value,target:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 if objective.trim().is_empty(){return Err("E_SCOPE: original diagnostic objective required".into());}let f=adapter::sources_admitted(&snapshot["files"],b,c,true)?;let manifest=adapter::manifest(&f);
 let selected=target.as_str().filter(|s|!s.is_empty());let profile=source_target_profile(&json!({"targetLanguage":selected}),&f)?;
 let original_identity=json!({"repositoryId":snapshot["repositoryId"],"revision":snapshot["revision"],"sourceManifest":manifest});let source_digest=digest("control.original-repository-diagnostic-source-identity",&original_identity)?;let body=json!({"schema":PLAN,"originalObjective":objective,"originalObjectiveSha256":adapter::sha(objective),"originalObligationContract":obligations,"candidateArtifactDigest":source_digest,"originalDiagnosticRepositoryIdentity":original_identity,"originalDiagnosticSourceManifest":manifest,"diagnosticMode":DIAGNOSTIC_MODE,"independentBehaviorQualificationPermitted":false,"generation":0,"candidateSourceManifest":manifest,"candidateSourceManifestSha256":adapter::sha(&json!(manifest).to_string()),"candidateSourceFiles":adapter::pack(&f),"independentProbePlan":[],"requiredWorkerProfileKind":profile,"priorCompilerAndBehaviorReceipts":[],"previouslyMatchedOriginalProbeIds":[],"ownerApprovalRequired":true,"newBuildAuthorized":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});seal(&body)
}
/// A reviewed generated source candidate can enter exact compile-only
/// diagnosis even before independent acceptance exists. The original source
/// objective and source bytes are frozen; compiler observations cannot
/// masquerade as behavior or authorize deployment.
fn candidate_diagnostic_plan(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let a=select_artifact(&q["candidateArtifact"],&q["reviewedOriginalSourceCandidateDigest"])?;
 let objective=a["originalObjective"].as_str().or_else(||q["candidateArtifact"]["originalObjective"].as_str()).filter(|x|!x.is_empty()).ok_or("E_SCOPE: exact original candidate diagnostic objective required")?;
 if a["productionActivationAuthorized"]==true||a["externalEffectsAuthorized"]==true||a["publicationAuthorized"]==true{return Err("E_SCOPE: isolated original candidate required".into());}
 let f=snapshot(q,&a,b,c)?;let manifest=adapter::manifest(&f);
 let profile=source_target_profile(&a,&f)?;
 let identity=digest("control.worker.original-source-candidate",&a)?;
 let original_identity=json!({"actualOriginalCandidateArtifactDigest":identity,"actualReviewedCandidateSelector":q["reviewedOriginalSourceCandidateDigest"],"sourceManifest":manifest});
 let diagnostic_identity=digest("control.original-repository-diagnostic-source-identity",&original_identity)?;
 let mut body=json!({"schema":PLAN,"originalObjective":objective,"originalObjectiveSha256":adapter::sha(objective),"originalObligationContract":if a["originalObligationContract"].is_null(){q["candidateArtifact"]["originalObligationContract"].clone()}else{a["originalObligationContract"].clone()},"candidateArtifactDigest":diagnostic_identity,"originalDiagnosticRepositoryIdentity":original_identity,"originalDiagnosticSourceManifest":manifest,"diagnosticMode":DIAGNOSTIC_MODE,"actualGeneratedCandidateDiagnosticOnly":true,"independentBehaviorQualificationPermitted":false,"generation":0,"candidateSourceManifest":manifest,"candidateSourceManifestSha256":adapter::sha(&json!(manifest).to_string()),"candidateSourceFiles":adapter::pack(&f),"independentProbePlan":[],"requiredWorkerProfileKind":profile,"priorCompilerAndBehaviorReceipts":[],"previouslyMatchedOriginalProbeIds":[],"ownerApprovalRequired":true,"newBuildAuthorized":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 body["sourceCausalReviewBasis"]=causal_review::freeze(&a,objective,&f,b,c)?;seal(&body)
}
fn prepare(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{let a=select_artifact(&q["candidateArtifact"],&q["reviewedOriginalSourceCandidateDigest"])?;let objective=a["originalObjective"].as_str().or_else(||q["candidateArtifact"]["originalObjective"].as_str()).filter(|x|!x.is_empty()).ok_or("E_SCOPE: exact original candidate objective required")?;
 if a["productionActivationAuthorized"]==true||a["externalEffectsAuthorized"]==true||a["publicationAuthorized"]==true{return Err("E_SCOPE: isolated source candidate required".into());}
 let f=snapshot(q,&a,b,c)?;let probes=acceptance(q,&a,objective)?;let profile=source_target_profile(&a,&f)?;
 let mut body=json!({"schema":PLAN,"originalObjective":objective,"originalObjectiveSha256":adapter::sha(objective),"originalObligationContract":if a["originalObligationContract"].is_null(){q["candidateArtifact"]["originalObligationContract"].clone()}else{a["originalObligationContract"].clone()},"candidateArtifactDigest":digest("control.worker.original-source-candidate",&a)?,"generation":0,"candidateSourceManifest":adapter::manifest(&f),"candidateSourceManifestSha256":adapter::sha(&json!(adapter::manifest(&f)).to_string()),"candidateSourceFiles":adapter::pack(&f),"independentProbePlan":probes,"requiredWorkerProfileKind":profile,"priorCompilerAndBehaviorReceipts":[],"previouslyMatchedOriginalProbeIds":[],"ownerApprovalRequired":true,"newBuildAuthorized":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 if q["actualInitialAssessmentReusesOriginalCaseMaterial"]==true{body["behaviorProbeRole"]=json!("development-regression");body["freshIndependentOriginalBehaviorAssessmentRequired"]=json!(true);body["actualInitialAssessmentReusesOriginalCaseMaterial"]=json!(true);}
 body["sourceCausalReviewBasis"]=causal_review::freeze(&a,objective,&f,b,c)?;
 let ui=source_ui_review::plan(&f,objective,&body["originalObligationContract"],q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20));
 if !ui.is_null(){body["sourceBoundUiRuntimeReviewPlan"]=ui;}
 if a["sourceDerivedExecutableSelfAssessment"]["schema"]=="asterion.control.original-goal-derived-lifecycle-scenarios/1"&&a["candidateSelfAssessmentPublicModule"]=="control_app.self_assessment"{
  let scenario=f.get("control_app/derived_scenarios.json").ok_or("E_SCOPE: original goal-derived self-assessment scenario bytes")?;
  let parsed:Value=serde_json::from_str(scenario).map_err(|_|"E_SCOPE: original goal-derived self-assessment scenario")?;
  if parsed!=a["sourceDerivedExecutableSelfAssessment"]||parsed["originalObjectiveSha256"]!=adapter::sha(objective)||parsed["independentOriginalAcceptanceEvidence"]!=false||!f.contains_key("control_app/self_assessment.py"){return Err("E_INTEGRITY: original goal-derived candidate scenario manifest changed".into());}
  body["candidateDerivedSelfAssessment"]=json!({"publicModule":"control_app.self_assessment","scenarioPath":"control_app/derived_scenarios.json","scenarioSha256":adapter::sha(scenario),"runnerPath":"control_app/self_assessment.py","runnerSha256":adapter::sha(&f["control_app/self_assessment.py"]),"independentOriginalAcceptanceEvidence":false,"candidateCannotChooseVerificationCommand":true});
 }
 seal(&body)}
/// Reopen the compiler-only identity carried by the exact worker receipt.
/// Legacy receipts have no such identity; they still require the complete
/// previous full worker profile and cannot silently switch evaluators.
fn worker_compiler_profile_pin(r:&Value)->Result<Option<String>,String>{
 let profile=&r["workerCompilerProfile"];let declared=&r["workerCompilerProfileSha256"];let raw=&r["workerCompilerProfileJson"];
 if profile.is_null()&&declared.is_null()&&raw.is_null(){return Ok(None);}
 let pin=declared.as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_INTEGRITY: exact actual worker compiler toolchain identity")?;
 if !profile.is_object()||profile["schema"]!="asterion.control.immutable-compiler-toolchain/1"||profile["kind"]!=r["workerProfileKind"]||profile["image"]!=r["workerImageDigest"]||profile["compiler"]!=r["compiler"]||profile["runnerPolicy"]!="asterion.control.whole-project-isolated-container-v1"||!profile["timeoutSeconds"].as_u64().is_some_and(|v|(1..=900).contains(&v))||!profile["memoryMiB"].as_u64().is_some_and(|v|(128..=8192).contains(&v))||profile["compileSteps"].as_array().is_none_or(|steps|steps.is_empty()||steps.iter().any(|argv|argv.as_array().is_none_or(|args|args.is_empty()||args.iter().any(|arg|arg.as_str().is_none_or(str::is_empty)))))||raw.as_str().is_none_or(|text|adapter::sha(text)!=pin||serde_json::from_str::<Value>(text).ok().as_ref()!=Some(profile)){return Err("E_INTEGRITY: actual worker compiler toolchain bytes changed".into());}
 Ok(Some(pin.into()))
}
fn worker_phase_profile_matches(r:&Value,body:&Value)->Result<(),String>{
 let profile=nonempty(r,"workerProfileSha256")?;if profile.len()!=64||!profile.bytes().all(|b|b.is_ascii_hexdigit())||body.get("previousWorkerProfileSha256").is_some_and(|v|v!=&r["workerProfileSha256"]){return Err("E_INTEGRITY: actual worker verification profile changed between source generations".into());}
 let compiler=worker_compiler_profile_pin(r)?;
 if body.get("previousWorkerCompilerProfileSha256").is_some_and(|v|v.as_str()!=compiler.as_deref()){return Err("E_INTEGRITY: actual worker compiler toolchain changed between assessment phases".into());}
 Ok(())
}
fn receipt(q:&Value,plan:&Value,body:&Value)->Result<Value,String>{let supplied=&q["workerObservation"];let text=nonempty(supplied,"receiptJson")?;let r:Value=serde_json::from_str(&text).map_err(|_|"E_TYPE: exact retained worker receipt JSON")?;
 if supplied["receiptSha256"]!=adapter::sha(&text)||supplied["body"]!=r||r["schema"]!="asterion.control.isolated-project-verification-observation/1"||r["approvedPlanSha256"]!=plan["planSha256"]||r["sourceManifest"]!=body["candidateSourceManifest"]||r["workerProfileKind"]!=body["requiredWorkerProfileKind"]||r["runnerKind"]!="isolated_container"||r["newBuildAuthorized"]!=false||r["originalRepositoryModified"]!=false||r["publicationAuthorized"]!=false||r["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact previous isolated worker observation does not match candidate plan".into());}
 let diagnostic=body["diagnosticMode"]==DIAGNOSTIC_MODE;if diagnostic{if r["diagnosticOnly"]!=true||!r["independentAcceptanceExitCode"].is_null()||r["probeOutcomes"]!=json!([])||!r["candidateDerivedAssessmentObservation"].is_null(){return Err("E_INTEGRITY: compiler diagnostic-only receipt reported nonauthorized independent execution".into());}}else if r["diagnosticOnly"]==true{return Err("E_INTEGRITY: independent behavior plan returned a diagnostic-only receipt".into());}
 worker_phase_profile_matches(&r,body)?;
 if let Some(self_assessment)=r.get("candidateDerivedAssessmentObservation").filter(|v|!v.is_null()){
  let declared=&body["candidateDerivedSelfAssessment"];if declared.is_null()||self_assessment["originalScenarioSha256"]!=declared["scenarioSha256"]||self_assessment["originalRunnerSha256"]!=declared["runnerSha256"]||self_assessment["actualExitCode"].as_i64().is_none()||self_assessment["independentOriginalAcceptanceEstablished"]!=false||self_assessment["candidateOutputIsIndependentOracle"]!=false{return Err("E_INTEGRITY: actual candidate-derived scenario observation changed".into());}
 }
 if let Some(kind)=body["requiredWorkerProfileKind"].as_str().filter(|v|v.starts_with("offline-direct-")){
   let expected=if kind=="offline-direct-cabi-mixed"{2}else{1};let steps=r["actualCompilerStepObservations"].as_array().filter(|rows|!rows.is_empty()&&rows.len()<=expected).ok_or("E_SCOPE: actual mixed compiler step observations required")?;
   if steps.iter().any(|row|row["actualExitCode"].as_i64().is_none()||!row["actualOutputMetadata"].is_object())||steps.iter().take(steps.len()-1).any(|row|row["actualExitCode"]!=0)||steps.last().unwrap()["actualExitCode"]!=r["exitCode"]||r["exitCode"]==0&&steps.len()!=expected{return Err("E_INTEGRITY: incomplete original mixed source build step sequence".into());}
 }
 let raw=r["diagnosticText"].as_str().ok_or("E_SCOPE: exact retained compiler diagnostic bytes")?;if r["diagnosticSha256"]!=adapter::sha(raw)||r["exitCode"].as_i64().is_none(){return Err("E_INTEGRITY: compiler transcript or exit status changed".into());}
 Ok(r)}
/// Move an actual accepted diagnostic or restored regression into a new
/// independent phase without changing any source bytes. Previously observed
/// probes retain their development role; fresh source assessment needs its
/// own explicitly distinct author evidence and separate worker review.
fn fresh_phase(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let prior=&q["plan"];let(body,files)=open(prior,b,c)?;let observed=receipt(q,prior,&body)?;let diagnostic=body["diagnosticMode"]==DIAGNOSTIC_MODE;
 if observed["exitCode"]!=0||!diagnostic&&body["behaviorProbeRole"]!="development-regression"{return Err("E_SCOPE: actual accepted diagnostic or restored development-regression phase required".into());}
 if !diagnostic{let actual=observed["probeOutcomes"].as_array().ok_or("E_SCOPE: previous observed development outcomes")?;let expected=body["independentProbePlan"].as_array().ok_or("E_SCOPE: prior development probes")?;if actual.len()!=expected.len()||observed["independentAcceptanceExitCode"]!=0||expected.iter().any(|p|actual.iter().filter(|r|r["probeId"]==p["id"]).count()!=1||actual.iter().find(|r|r["probeId"]==p["id"]).is_none_or(|r|!actual_matches(&p["body"]["entry"],&p["body"]["expected"],&r["actual"]))){return Err("E_EVIDENCE: actual prior regression outcomes have not all been restored".into());}}
 let objective=nonempty(&body,"originalObjective")?;let new_doc=&q["independentEvaluationDocument"];let root=nonempty(new_doc,"sourceRoot")?;let pin=nonempty(new_doc,"sha256")?;let mut earlier=BTreeSet::<(String,String)>::new();for witness in body["actualPriorAssessmentPhase"]["body"]["actualPriorAssessmentSourceWitnesses"].as_array().into_iter().flatten(){let source=nonempty(witness,"sourceRoot")?;let digest=nonempty(witness,"sourceSha256")?;earlier.insert((source,digest));}for p in body["independentProbePlan"].as_array().into_iter().flatten(){let e=&p["body"]["originalEvidence"];earlier.insert((nonempty(e,"sourceRoot")?,nonempty(e,"sourceSha256")?));}
 if earlier.iter().any(|(source,digest)|source==&root||digest==&pin){return Err("E_PROVENANCE: previous observation or development document cannot be reused as fresh independent assessment".into());}
 let probes=acceptance(q,&body,&objective)?;let prior_phase=json!({"schema":"asterion.control.actual-prior-source-assessment-phase/1","actualOriginalObjectiveSha256":body["originalObjectiveSha256"],"actualPriorReviewedPlanSha256":prior["planSha256"],"actualPriorWorkerReceiptSha256":q["workerObservation"]["receiptSha256"],"actualPriorWorkerProfileSha256":observed["workerProfileSha256"],"actualPriorWorkerCompilerProfileSha256":worker_compiler_profile_pin(&observed)?,"actualPriorSourceManifest":body["candidateSourceManifest"],"actualPriorCompilerExitCode":observed["exitCode"],"actualPriorAcceptanceExitCode":observed["independentAcceptanceExitCode"],"actualPriorPhaseRole":if diagnostic{"compiler-diagnostic-only"}else{"development-regression"},"actualPriorGeneration":body["generation"],"actualPriorRecoverableIncumbentDigest":body["retainedOriginalSourceIncumbent"]["digest"],"actualPriorAssessmentSourceWitnesses":earlier.iter().map(|(root,sha)|json!({"sourceRoot":root,"sourceSha256":sha})).collect::<Vec<_>>(),"actualEarlierAssessmentPhaseDigest":body["actualPriorAssessmentPhase"]["digest"],"actualFreshIndependentSourceRoot":root,"actualFreshIndependentSourceSha256":pin,"actualPriorReceiptAuthenticatedByNative":false,"externalEffectsAuthorized":false});
 let mut next=body.clone();if let Some(row)=next.as_object_mut(){for key in ["diagnosticMode","actualGeneratedCandidateDiagnosticOnly","independentBehaviorQualificationPermitted","behaviorProbeRole","actualInitialAssessmentReusesOriginalCaseMaterial","freshIndependentOriginalBehaviorAssessmentRequired","pendingActualCompilerRevisionEdge","retainedOriginalSourceIncumbent","sourceRepairDigest","previousReviewedPlanSha256"]{row.remove(key);}}
 next["generation"]=json!(0);next["independentProbePlan"]=json!(probes);next["priorCompilerAndBehaviorReceipts"]=json!([]);next["previouslyMatchedOriginalProbeIds"]=json!([]);if let Some(row)=next.as_object_mut(){row.remove("previousWorkerProfileSha256");row.remove("previousWorkerCompilerProfileSha256");}
 if let Some(compiler)=worker_compiler_profile_pin(&observed)?{next["previousWorkerCompilerProfileSha256"]=json!(compiler);}else{next["previousWorkerProfileSha256"]=observed["workerProfileSha256"].clone();}
 next["actualPriorAssessmentPhase"]=json!({"body":prior_phase,"digest":digest("control.actual-prior-source-assessment-phase",&prior_phase)?});let ui=source_ui_review::plan(&files,&objective,&next["originalObligationContract"],b.memory_limit());if !ui.is_null(){next["sourceBoundUiRuntimeReviewPlan"]=ui;}validate_fresh_phase(&next)?;b.memory(&next)?;seal(&next)
}
fn validate_fresh_phase(body:&Value)->Result<(),String>{let p=&body["actualPriorAssessmentPhase"];if p.is_null(){return Ok(());}let row=&p["body"];if row["schema"]!="asterion.control.actual-prior-source-assessment-phase/1"||p["digest"]!=digest("control.actual-prior-source-assessment-phase",row)?||row["actualOriginalObjectiveSha256"]!=body["originalObjectiveSha256"]||row["actualPriorCompilerExitCode"]!=0||!matches!(row["actualPriorPhaseRole"].as_str(),Some("compiler-diagnostic-only"|"development-regression"))||row["externalEffectsAuthorized"]!=false||!body["diagnosticMode"].is_null()||body["generation"]==0&&row["actualPriorSourceManifest"]!=body["candidateSourceManifest"]||body["generation"]!=0&&body["priorCompilerAndBehaviorReceipts"][0]["sourceManifest"]!=row["actualPriorSourceManifest"]{return Err("E_INTEGRITY: exact prior source assessment phase changed".into());}
 let prior_compiler=&row["actualPriorWorkerCompilerProfileSha256"];
 if prior_compiler.is_null(){if body["generation"]==0&&body["previousWorkerProfileSha256"]!=row["actualPriorWorkerProfileSha256"]{return Err("E_INTEGRITY: legacy fresh source phase requires exact full previous worker profile".into());}}
 else if !prior_compiler.as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))||body["previousWorkerCompilerProfileSha256"]!=*prior_compiler||body["generation"]==0&&!body["previousWorkerProfileSha256"].is_null()||body["generation"]!=0&&body["previousWorkerProfileSha256"].is_null(){return Err("E_INTEGRITY: fresh source phase changed exact compiler identity or same-phase worker profile".into());}
 for p in body["independentProbePlan"].as_array().into_iter().flatten(){let e=&p["body"]["originalEvidence"];if e["sourceRoot"]!=row["actualFreshIndependentSourceRoot"]||e["sourceSha256"]!=row["actualFreshIndependentSourceSha256"]||row["actualPriorAssessmentSourceWitnesses"].as_array().into_iter().flatten().any(|prior|prior["sourceRoot"]==e["sourceRoot"]||prior["sourceSha256"]==e["sourceSha256"]){return Err("E_PROVENANCE: prior assessment reused in fresh source phase".into());}}Ok(())}
fn python_ident(s:&str)->bool{!s.is_empty()&&s.len()<=128&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||b==b'_')&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}
fn portable_procedure(plan:&Value,body:&Value,observation:&Value,r:&Value)->Result<Option<Value>,String>{
 if body["behaviorProbeRole"]=="development-regression"||body["requiredWorkerProfileKind"]!="offline-python"||r["exitCode"]!=0||r["independentAcceptanceExitCode"]!=0{return Ok(None);}
 let probes=body["independentProbePlan"].as_array().ok_or("E_SCOPE: original callable assessment plan required")?;let actual=r["probeOutcomes"].as_array().ok_or("E_SCOPE: actual original callable probe outcomes required")?;
 if probes.len()<2||probes.len()!=actual.len(){return Ok(None);}let entry=&probes[0]["body"]["entry"];if !matches!(entry["returnMode"].as_str(),Some("complete-return"|"complete-return-with-independent-projection")){return Ok(None);}let Some(module)=entry["module"].as_str().filter(|n|n.split('.').all(python_ident))else{return Ok(None);};let Some(symbol)=entry["symbol"].as_str().filter(|n|python_ident(n))else{return Ok(None);};let Some(mode)=entry["argumentMode"].as_str().filter(|m|matches!(*m,"record"|"named-fields"))else{return Ok(None);};
 let files=body["candidateSourceManifest"].as_object().ok_or("E_SCOPE: exact original source procedure manifest")?;let module_path=module.replace('.',"/");if !files.contains_key(&format!("{module_path}.py"))&&!files.contains_key(&format!("{module_path}/__init__.py")){return Ok(None);}
 let mut inputs=vec![];let mut outputs=vec![];let mut witnesses=BTreeMap::new();let mut seen=BTreeSet::new();let mut evidence=vec![];for p in probes{if p["body"]["entry"]!=*entry||!p["body"]["input"].is_object(){return Ok(None);}let Some(observed)=actual.iter().find(|row|row["probeId"]==p["id"])else{return Ok(None);};if !actual_matches(entry,&p["body"]["expected"],&observed["actual"])||!seen.insert(p["body"]["input"].to_string()){return Ok(None);}
 let source=nonempty(&p["body"]["originalEvidence"],"sourceRoot")?;let sha=nonempty(&p["body"]["originalEvidence"],"sourceSha256")?;if witnesses.insert(source.clone(),sha.clone()).is_some_and(|v|v!=sha){return Err("E_INTEGRITY: original procedure assessment witness revision changed".into());}
 inputs.push(p["body"]["input"].clone());outputs.push(observed["actual"].clone());evidence.push(json!({"originalProbeId":p["id"],"actualInput":p["body"]["input"],"actualOutput":observed["actual"],"independentExpectedOutput":p["body"]["expected"],"originalAssessmentSourceRoot":source,"originalAssessmentSha256":sha}));}
 let input=super::repository_system_invention::shape(&inputs);let output=super::repository_system_invention::shape(&outputs);if input["kind"]!="record"||output["kind"]=="any"{return Ok(None);}
 let mut content=json!({"schema":"asterion.control.source-carrying-executed-procedure/1","originalObjective":body["originalObjective"],"originalObjectiveSha256":body["originalObjectiveSha256"],"module":module,"symbol":symbol,"argumentMode":mode,"returnMode":"complete-return","observedInputInterface":input,"observedOutputInterface":output,"exactCandidateSourceManifest":body["candidateSourceManifest"],"exactCandidateSourceManifestSha256":body["candidateSourceManifestSha256"],"reviewedWorkerPlan":plan,"actualWorkerObservation":observation,"actualIndependentProcedureBehavior":evidence,"originalIndependentSourceWitnesses":witnesses,"nativeHostAuthenticationEstablished":false,"sourceProcedurePureClosedEstablished":false,"observedTypesAreUniversalContractProof":false,"subsequentDestinationIndependentAssessmentRequired":true,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});if entry["returnMode"]=="complete-return-with-independent-projection"{content["independentReturnAssessmentMode"]=entry["returnMode"].clone();content["independentReturnProjection"]=entry["returnProjection"].clone();content["completeReturnedValueIndependentlyConstrained"]=json!(false);}
 let pin=digest("control.executed-source-procedure",&content)?;Ok(Some(json!({"body":content,"digest":pin})))
}
/// Reopen prior source files and original independent worker observations.
/// Host admission separately revalidates the paired worker receipt and every
/// original independent source witness before this artifact is made available.
pub(super) fn reopen_executed_procedure(artifact:&Value)->Result<Value,String>{let prior=&artifact["body"];if prior["schema"]!="asterion.control.source-carrying-executed-procedure/1"||artifact["digest"]!=digest("control.executed-source-procedure",prior)?{return Err("E_INTEGRITY: retained executed source procedure changed".into());}let plan=&prior["reviewedWorkerPlan"];let mut budget=Budget::new(&Value::Null)?;let cancel=AtomicBool::new(false);budget.memory(artifact)?;let(body,_)=open(plan,&mut budget,&cancel)?;let observation=&prior["actualWorkerObservation"];let r=receipt(&json!({"workerObservation":observation}),plan,&body)?;let rebuilt=portable_procedure(plan,&body,observation,&r)?.ok_or("E_EVIDENCE: original independently assessed source procedure not reopened")?;if rebuilt!=*artifact{return Err("E_INTEGRITY: retained source procedure differs from actual prior source/receipt".into());}Ok(prior.clone())}
fn runtime_repair_review_artifact(candidate:&Value,current:&BTreeMap<String,String>,next:&BTreeMap<String,String>)->Result<Value,String>{
 let hunks=runtime_joint_repair::exact_candidate_hunks(candidate,current,next)?.ok_or("E_SCOPE: original runtime repair production source transaction missing")?;
 let mut transaction=vec![];
 for(path,before)in current{let after=&next[path];if before==after{continue;}
    transaction.push(json!({"path":path,"beforeSource":before,"beforeSha256":adapter::sha(before),"afterSource":after,"afterSha256":adapter::sha(after)}));
 }
 let mut proof=candidate.clone();if let Some(row)=proof.as_object_mut(){row.remove("candidateSourceFiles");row.insert("actualMechanismSpecificSourceTransaction".into(),row.get("actualOriginalSourceTransaction").cloned().unwrap_or(Value::Null));}
 proof["originalSourceManifest"]=json!(adapter::manifest(current));proof["actualSourceTransaction"]=json!(transaction);
 proof["exactSourceExpressionEdits"]=json!(runtime_joint_repair::rows(&hunks));
 proof["actualRepairEvidenceKind"]=json!(if candidate["schema"]=="asterion.control.reviewed-original-joint-runtime-source-repair/1"{"reviewed-runtime-atomic-original-source-transaction-composition-unqualified"}else if candidate["actualContainsInterpreterBasedDevelopmentCandidate"]==true{"observed-runtime-native-interpreter-development-source-proposal-unqualified"}else{"reviewed-runtime-source-diagnostics-or-documentary-countermodel"});Ok(proof)
}
/// Distinct original mechanisms may derive exactly the same source
/// transaction. Retain each cause/provenance receipt without repeatedly
/// carrying a separate full source snapshot for an identical candidate.
fn retain_runtime_candidate(candidates:&mut BTreeMap<String,Value>,mut candidate:Value,raw:&Value)->Result<(),String>{
 let key=candidate["candidateSourceManifest"].to_string();
 let receipt=json!({"actualOriginalCandidateDigest":candidate["frozenCandidateDigest"],"actualOriginalMechanismSchema":candidate["schema"],
    "actualRawOriginalSourceMechanismEvidenceDigest":digest("control.original-runtime-mechanism-raw-evidence",raw)?,
    "actualOriginalNativeInterpreterDevelopmentUsed":candidate["actualNativeInterpreterExecutionRequired"]==true});
 if let Some(prior)=candidates.get_mut(&key){
    let mut witnesses=prior["actualEquivalentOriginalSourceMechanismEvidence"].as_array().cloned().unwrap_or_default();
    if !witnesses.contains(&receipt){witnesses.push(receipt);}prior["actualEquivalentOriginalSourceMechanismEvidence"]=json!(witnesses);
 }else{
    candidate["actualEquivalentOriginalSourceMechanismEvidence"]=json!([receipt]);candidates.insert(key,candidate);
 }Ok(())
}
fn advance(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let plan=&q["plan"];let(body,current)=open(plan,b,c)?;let r=receipt(q,plan,&body)?;let generation=body["generation"].as_u64().ok_or("E_SCOPE: original repair generation")?;
 let mut history=body["priorCompilerAndBehaviorReceipts"].as_array().cloned().ok_or("E_SCOPE: original compiler receipt lineage")?;
 if u64::try_from(history.len()).ok()!=Some(generation)||history.iter().enumerate().any(|(i,r)|r["generation"].as_u64()!=u64::try_from(i).ok()){return Err("E_INTEGRITY: original source repair generation lineage changed".into());}
 let next_generation=generation.checked_add(1);let explicit_generation_grant=q["grant"]["maxCompilerRepairGenerations"].as_u64();let continuation_allowed=next_generation.is_some_and(|n|explicit_generation_grant.is_none_or(|limit|n<=limit));
 let prior_incumbent=revision_incumbent::reopen(&body,&current,&history)?;let had_incumbent=prior_incumbent.is_some();
 let mut previously=body["previouslyMatchedOriginalProbeIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let historical_matches=history.iter().flat_map(|r|r["matchedOriginalProbeIds"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if historical_matches!=previously{return Err("E_INTEGRITY: retained original previously matched probe lineage changed".into());}
 let mut observations=BTreeMap::new();for row in r["probeOutcomes"].as_array().into_iter().flatten(){let id=nonempty(row,"probeId")?;if observations.insert(id,row["actual"].clone()).is_some(){return Err("E_INTEGRITY: duplicate actual worker probe outcome".into());}}
 let mut checks=vec![];let mut experience_rows=vec![];let mut experience_witnesses=BTreeMap::<String,String>::new();let mut regressions=vec![];let mut missing=0;let mut failed=0;let mut matched=BTreeSet::new();
 for probe in body["independentProbePlan"].as_array().ok_or("E_SCOPE: original sealed independent probe plan")?{let id=nonempty(probe,"id")?;let expected=&probe["body"]["expected"];let current=observations.remove(&id);let pass=current.as_ref().is_some_and(|v|actual_matches(&probe["body"]["entry"],expected,v));
 if pass{matched.insert(id.clone());previously.insert(id.clone());}else if previously.contains(&id)&&current.is_some(){regressions.push(id.clone());}
 if let Some(actual)=current.as_ref(){let evidence=&probe["body"]["originalEvidence"];
    if let (Some(root),Some(pin))=(evidence["sourceRoot"].as_str(),evidence["sourceSha256"].as_str()){
      if experience_witnesses.insert(root.to_owned(),pin.to_owned()).is_some_and(|prior|prior!=pin){return Err("E_INTEGRITY: original independent experience source revision changed".into());}
      experience_rows.push(json!({"originalProbeIdentity":id,"actualOriginalInput":probe["body"]["input"],"actualObservedOutput":actual,"actualMatchedIndependentOriginalOutcome":pass,"actualObservedOriginalPublicRole":probe["body"]["entry"]}));
    }
 }
 if current.is_none(){missing+=1;}else if !pass{failed+=1;}checks.push(json!({"probeId":id,"originalExpected":expected,"actualWorkerObservationPresent":current.is_some(),"actualReportedWorkerOutcome":current,"matched":pass}));}
 if !observations.is_empty(){return Err("E_INTEGRITY: worker reported unknown original probe identity".into());}
 history.push(json!({"generation":generation,"approvedPlanSha256":plan["planSha256"],"workerReceiptSha256":q["workerObservation"]["receiptSha256"],"sourceManifest":body["candidateSourceManifest"],"compilerExitCode":r["exitCode"],"workerProfileSha256":r["workerProfileSha256"],"workerImageDigest":r["workerImageDigest"],"actualReportedProbeObservations":checks,"matchedOriginalProbeIds":matched,"actualCandidateDerivedAssessmentObservation":r["candidateDerivedAssessmentObservation"],"actualIndependentAcceptanceExitCode":r["independentAcceptanceExitCode"],"actualProbeEvidenceRole":if body["diagnosticMode"]==DIAGNOSTIC_MODE{"compiler-diagnostic-only"}else if body["behaviorProbeRole"]=="development-regression"{"development-regression"}else{"independent-original"},"actualWorkerReceiptAuthenticatedByNative":false}));
 let (incumbent,incumbent_comparison)=revision_incumbent::choose(&body,&current,&history,prior_incumbent)?;
 let experience=json!({"schema":"asterion.control.actual-source-execution-experience/1","originalObjectiveSha256":body["originalObjectiveSha256"],"actualWorkerReceiptSha256":q["workerObservation"]["receiptSha256"],"originalIndependentSourceWitnesses":experience_witnesses,"actualOriginalObservedRecords":experience_rows,"candidateExpectedOutputsCopied":false,"originalObservedOutcomesAreNotUniversalPrinciples":true,"externalEffectsAuthorized":false});
 let mut result=json!({"schema":"asterion.control.project-compiler-repair-continuation/1","originalObjective":body["originalObjective"],"actualSourceExecutionExperience":experience,"originalObligationContract":body["originalObligationContract"],"generation":generation,"actualRetainedWorkerReceiptHistory":history,"missingOriginalProbeCount":missing,"failedOriginalProbeCount":failed,"regressedPreviouslyMatchedProbeIds":regressions,"actualCandidateDerivedAssessmentObservation":r["candidateDerivedAssessmentObservation"],"candidateDerivedAssessmentUsedToQualifyIndependentOriginalOutcome":false,"actualHostExecutionAuthenticatedByNative":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 result["actualSourceCausalOutcomeReview"]=causal_review::observed(&body,&history);result["actualOriginalSourceIncumbentObservation"]=incumbent.observation().clone();result["actualOriginalSourceIncumbentComparison"]=incumbent_comparison;result["actualEarlierIncumbentBytesUnavailableInLegacyLineage"]=json!(generation>0&&!had_incumbent);result["actualOriginalRepairGenerationGrant"]=json!({"explicitCallerGenerationLimit":explicit_generation_grant,"nextGenerationWithinGrant":continuation_allowed,"actualEachNextWorkerExecutionStillRequiresSeparateExactReview":true});
 let recovery_journal=revision_incumbent::seal_for(&incumbent,&current,&body["originalObjectiveSha256"])?;result["actualRecoverableOriginalSourceIncumbent"]=recovery_journal;
 if incumbent.observation()["actualOriginalSourceManifest"]!=body["candidateSourceManifest"]{if let Some(recovery)=revision_incumbent::recovery(&incumbent,&current,&body)?{if b.memory(&recovery).is_ok(){result["actualIsolatedPriorSourceRecoveryCandidate"]=recovery;}else{result["actualPriorSourceRecoveryMaterializationRequiresRenewedMemory"]=json!(true);}}}
 let runtime=match runtime_diagnostic::normalize(&r,&current,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualRuntimeDiagnosticTranscriptNormalizationUnresolved":e,"diagnostics":[]})};result["actualWorkerRuntimeDiagnosticEvidence"]=runtime.clone();
 if !regressions.is_empty(){result["state"]=json!("native-project-candidate-regresses-original-assessed-behavior");result["actualPreviouslyObservedRegressionRequiresRepairOrIncumbentRecovery"]=json!(true);result["actualRegressedCurrentCandidateNotPromoted"]=json!(true);}
 result["actualPreviouslyMatchedButUnobservedProbeIds"]=json!(checks.iter().filter(|row|row["actualWorkerObservationPresent"]==false).filter_map(|row|row["probeId"].as_str()).filter(|id|previously.contains(*id)).collect::<Vec<_>>());
 let diagnostic=body["diagnosticMode"]==DIAGNOSTIC_MODE;result["actualOriginalCompilerDiagnosticOnly"]=json!(diagnostic);if diagnostic{result["actualOriginalBehaviorStillUnresolved"]=json!(true);result["originalDiagnosticSourceManifest"]=body["originalDiagnosticSourceManifest"].clone();result["actualOriginalBehaviorQualificationPermitted"]=json!(false);if r["exitCode"]==0{result["state"]=json!("reported-actual-compiler-accepted-source-diagnostic-only");result["actualReportedCompilerAcceptanceEstablished"]=json!(true);result["actualIndependentOriginalBehaviorEstablished"]=json!(false);result["actualOriginalSourceArchitectureStillRequiresIndependentBehaviorEvidence"]=json!(true);result["actualFreshSourceAssessmentPreparationAvailable"]=json!(true);result["receipt"]=b.receipt();return Ok(result);}}
 if r["exitCode"]==0{
 if missing==0&&failed==0&&r["independentAcceptanceExitCode"]==0&&body["behaviorProbeRole"]=="development-regression"{result["state"]=json!("reported-actual-runtime-regression-restored-needs-fresh-original-assessment");result["actualPreviouslyObservedOriginalBehaviorRegressionRestored"]=json!(true);result["actualIndependentOriginalBehaviorEstablished"]=json!(false);result["freshIndependentOriginalBehaviorAssessmentRequired"]=json!(true);result["actualFreshSourceAssessmentPreparationAvailable"]=json!(true);result["receipt"]=b.receipt();return Ok(result);}
 if missing==0&&failed==0&&r["independentAcceptanceExitCode"]==0{result["state"]=json!("reported-actual-candidate-compilation-and-original-behavior-qualified");result["compiledCandidateSourceManifest"]=body["candidateSourceManifest"].clone();if let Some(procedure)=portable_procedure(plan,&body,&q["workerObservation"],&r)?{result["retainedExecutedProcedureCandidate"]=procedure;}
 if let Some(experience)=revision_experience::qualified(plan,&body,&current,&history,&experience_witnesses,&matched,&r["independentAcceptanceExitCode"])?{result["actualQualifiedCompilerRevisionExperience"]=experience;}}else{if regressions.is_empty(){result["state"]=json!("reported-build-complete-original-behavior-unresolved");}
 let resume_joint=q["runtimeJointRepairSearchCheckpoint"].is_object();
 let static_repair=if !resume_joint&&runtime["diagnostics"].as_array().is_some_and(|rows|!rows.is_empty()){match b.investigation_slice(3){Ok(mut child)=>{let actual=runtime_static_repair::propose(&runtime,&current,&body["originalObjectiveSha256"],q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20),&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualRuntimeStaticSourceRepairUnresolved":e})}},Err(e)=>json!({"actualRuntimeStaticSourceRepairUnresolved":e})}}else{Value::Null};
 let diagnosis=if resume_joint{json!({"actualPriorExactReviewedRuntimeSourceDiagnosisRetainedInJointCursor":true,"actualOriginalRuntimeObservationRemainsSameReviewedReceipt":true})}else{failure_graph::diagnose(&body,&checks,&runtime,&current,b,c,true)?};let native_candidates=diagnosis.get("isolatedBehavioralSourceRepairAlternatives").or_else(||diagnosis.get("isolatedBehavioralRepairAlternatives")).and_then(Value::as_array).is_some_and(|x|!x.is_empty());
 if native_candidates{result["state"]=json!("native-worker-behavior-guided-source-repair-alternatives-proposed");result["freshIndependentAssessmentRequiredAfterBehavioralRepair"]=json!(true);}else{result["freshIndependentAssessmentRequiredBeforeBehavioralRepair"]=json!(true);}
 let mut static_candidates=BTreeMap::<String,Value>::new();for repair in static_repair["actualStaticSourceRepairAlternatives"].as_array().into_iter().flatten().chain(diagnosis["actualNativeInterpreterIndependentDocumentarySourceRepair"]["actualStaticDocumentarySourceRepairAlternatives"].as_array().into_iter().flatten()).chain(diagnosis["actualNativeInterpreterIndependentArchitectureSourceRepair"]["actualOriginalRuntimeArchitectureSourceRepairAlternatives"].as_array().into_iter().flatten()){if repair["candidateSourceManifest"].is_object()&&repair["candidateSourceFiles"].is_array(){retain_runtime_candidate(&mut static_candidates,repair.clone(),repair)?;}}
 let static_count=static_candidates.len();
 for source in diagnosis["isolatedBehavioralRepairAlternatives"].as_array().into_iter().flatten().chain(diagnosis["isolatedBehavioralSourceRepairAlternatives"].as_array().into_iter().flatten()){
    if !source["candidateSourceManifest"].is_object()||!source["candidateSourceFiles"].is_array()||source["freshIndependentAcceptanceRequired"]!=true{continue;}
    let mut candidate=source.clone();
    if candidate["frozenCandidateDigest"].as_str().is_none(){
       candidate["frozenCandidateDigest"]=json!(digest("control.reviewed-runtime-native-behavior-source-candidate",&json!([body["candidateSourceManifest"],candidate["candidateSourceManifest"],q["workerObservation"]["receiptSha256"],source["sourceMutationDerivation"]]))?);
    }
    if candidate["schema"].is_null(){candidate["schema"]=json!("asterion.control.reviewed-native-development-runtime-source-repair/1");}
    candidate["actualNativeInterpreterExecutionRequired"]=json!(true);candidate["actualContainsInterpreterBasedDevelopmentCandidate"]=json!(true);
    candidate["actualIndependentOriginalBehaviorEstablished"]=json!(false);candidate["freshIndependentOriginalBehaviorAssessmentRequired"]=json!(true);
    candidate["externalEffectsAuthorized"]=json!(false);candidate["productionActivationAuthorized"]=json!(false);candidate["publicationAuthorized"]=json!(false);
    retain_runtime_candidate(&mut static_candidates,candidate,source)?;
 }
 let binding=json!({"actualOriginalObjectiveSha256":body["originalObjectiveSha256"],"actualOriginalReviewedPlanSha256":plan["planSha256"],"actualOriginalWorkerReceiptSha256":q["workerObservation"]["receiptSha256"],"actualOriginalWorkerProfileSha256":r["workerProfileSha256"],"actualOriginalGeneration":generation});
 // Preserve every original atomic alternative. Additionally explore
 // compatible joint source transactions across real observation routes,
 // including changes in the very same file.
 let mut rejected_runtime_candidates=vec![];
 let mut admitted_candidates=BTreeMap::new();let mut validated_hunks=BTreeMap::new();
 for (key,mut candidate) in static_candidates{
    let exact=adapter::sources_admitted(&candidate["candidateSourceFiles"],b,c,false)?;
    match runtime_joint_repair::exact_candidate_hunks(&candidate,&current,&exact){
       Ok(Some(hunks))=>{candidate["actualExactOriginalSourceEdits"]=json!(runtime_joint_repair::rows(&hunks));validated_hunks.insert(key.clone(),hunks);admitted_candidates.insert(key,candidate);},
       Ok(None)=>rejected_runtime_candidates.push(json!({"actualOriginalCandidate":candidate["frozenCandidateDigest"],"actualOriginalProductionTransactionUnresolved":true})),
       Err(e)if e.starts_with("E_INTEGRITY")||e.starts_with("E_SCOPE")=>rejected_runtime_candidates.push(json!({"actualOriginalCandidate":candidate["frozenCandidateDigest"],"actualOriginalSourceTransactionIntegrityUnresolved":e})),
       Err(e)=>return Err(e)
    }
 }
 let mut static_candidates=admitted_candidates;
 let atomic_count=static_candidates.len();
 let joint_report=if continuation_allowed&&(resume_joint||atomic_count>=2){
    match b.investigation_slice(3){
       Ok(mut child)=>{let actual=if resume_joint{runtime_joint_repair::resume_frontier(&current,&binding,&q["runtimeJointRepairSearchCheckpoint"],&q["grant"],&mut child,c)}else{runtime_joint_repair::frontier(&current,&static_candidates,&validated_hunks,&diagnosis,&binding,&Value::Null,&q["grant"],&mut child,c)};
          b.settle_investigation(&child)?;
          match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"complete":false,"actualOriginalJointSourceCompositionUnresolved":e,"runtimeJointRepairSearchCheckpoint":q["runtimeJointRepairSearchCheckpoint"]})}
       },Err(e)=>json!({"complete":false,"actualOriginalJointSourceCompositionRenewalRequired":e,"runtimeJointRepairSearchCheckpoint":q["runtimeJointRepairSearchCheckpoint"]})
    }
 }else{json!({"complete":true,"actualDistinctJointCandidateAlternativesEmitted":0,"runtimeJointRepairSearchCheckpoint":Value::Null})};
 for candidate in joint_report["actualCurrentFrozenJointRuntimeSourceAlternatives"].as_array().into_iter().flatten(){
    static_candidates.entry(candidate["candidateSourceManifest"].to_string()).or_insert_with(||candidate.clone());
 }
 let joint_complete=joint_report["complete"]==true;
 result["actualIndependentOfNativeInterpreterRuntimeSourceRepair"]=static_repair;result["actualSourceFailureChainDiagnosis"]=diagnosis;
 result["actualDistinctInterpreterIndependentStaticSourceCandidateCount"]=json!(static_count);
 result["actualDistinctOriginalAtomicRuntimeSourceCandidateCount"]=json!(atomic_count);result["actualPriorOriginalAtomicRuntimeSourcePortfolioResumed"]=json!(resume_joint);result["actualOriginalAtomicRuntimeSourceGroupCountInJointPortfolio"]=json!(joint_report["actualOriginalJointRepairSourceGroups"].as_array().map_or(0,Vec::len));
 result["actualOriginalRuntimeSourceCandidateAdmissionUnresolved"]=json!(rejected_runtime_candidates);
 result["actualRenewableJointRuntimeSourceRepair"]=joint_report.clone();
 result["runtimeJointRepairSearchCheckpoint"]=joint_report["runtimeJointRepairSearchCheckpoint"].clone();
 result["actualCompilerRepairAlternativeSearchComplete"]=json!(joint_complete);
 // A unique source-semantic repair can be frozen for the same exact
 // owner-reviewed worker profile without requiring internal interpreter
 // execution. Prior observed cases become regression development evidence,
 // never a fresh independent qualification of the changed source.
 if continuation_allowed{
  let mut plans=Vec::new();
  for candidate in static_candidates.values(){
   if candidate["candidateSourceManifest"]==body["candidateSourceManifest"]||history.iter().any(|r|r["sourceManifest"]==candidate["candidateSourceManifest"]){continue;}
   let exact=adapter::sources_admitted(&candidate["candidateSourceFiles"],b,c,false)?;
   if candidate["candidateSourceManifest"]!=json!(adapter::manifest(&exact)){return Err("E_INTEGRITY: exact runtime repair candidate source manifest changed".into());}
   let mut next=body.clone();next["behaviorProbeRole"]=json!("development-regression");next["freshIndependentOriginalBehaviorAssessmentRequired"]=json!(true);next["pendingActualCompilerRevisionEdge"]=Value::Null;next["previousWorkerProfileSha256"]=r["workerProfileSha256"].clone();next["generation"]=json!(next_generation.ok_or("E_RESOURCE: original source repair generation extent")?);next["candidateSourceManifest"]=candidate["candidateSourceManifest"].clone();next["candidateSourceManifestSha256"]=json!(adapter::sha(&next["candidateSourceManifest"].to_string()));next["candidateSourceFiles"]=candidate["candidateSourceFiles"].clone();next["priorCompilerAndBehaviorReceipts"]=json!(history);next["previouslyMatchedOriginalProbeIds"]=json!(previously);next["previousReviewedPlanSha256"]=plan["planSha256"].clone();next["sourceRepairDigest"]=candidate["frozenCandidateDigest"].clone();next["retainedOriginalSourceIncumbent"]=revision_incumbent::seal_for(&incumbent,&exact,&body["originalObjectiveSha256"])?;
   if let Some(d)=next.get("candidateDerivedSelfAssessment"){if next["candidateSourceManifest"][d["scenarioPath"].as_str().unwrap_or("")]!=d["scenarioSha256"]||next["candidateSourceManifest"][d["runnerPath"].as_str().unwrap_or("")]!=d["runnerSha256"]{continue;}}
   let mut proof=runtime_repair_review_artifact(candidate,&current,&exact)?;
   let causal=causal_review::candidate_consequences(candidate,&proof["exactSourceExpressionEdits"],&result["actualSourceFailureChainDiagnosis"]);proof["actualSourceCausalConsequenceAssessment"]=causal.clone();next["sourceCausalReviewBasis"]=causal_review::successor(&body,&next,&proof,&causal)?;
   let sealed=seal(&next)?;
   plans.push(json!({"alternativeId":candidate["frozenCandidateDigest"],"actualExactOriginalCauseSourceRepair":proof,"reviewedWorkerPlan":sealed,"actualPriorWorkerObservationBoundToSourceCandidate":binding,"actualOriginalSourceCausalConsequenceAssessment":causal,"requiresSeparateExistingOwnerWorkerReview":true,"actualCompilerOrRuntimeExecuted":false,"actualOriginalBehaviorQualified":false}));
  }
  if !plans.is_empty(){
   plans.sort_by_key(|row|{let h=&row["actualOriginalSourceCausalConsequenceAssessment"];(std::cmp::Reverse(h["actualPriorFailedProbeIdsPotentiallyAffected"].as_array().map_or(0,Vec::len)),h["actualOriginalUnboundChangedSourceSpans"].as_array().map_or(0,Vec::len),h["actualPriorPassingProbeIdsPotentiallyAffected"].as_array().map_or(0,Vec::len),row["alternativeId"].to_string())});result["actualSourceRepairAlternativesRankedByObservedFailureConeAndPassingRisk"]=json!(true);
   result["freshIndependentOriginalBehaviorAssessmentRequired"]=json!(true);
   if joint_complete&&!resume_joint&&!native_candidates&&plans.len()==1&&static_candidates.len()==1&&joint_report["actualDistinctJointCandidateAlternativesEmitted"].as_u64().unwrap_or(0)==0{
    result["state"]=json!("native-next-isolated-static-runtime-source-repair-awaits-exact-owner-worker-review");
    result["nextReviewedWorkerPlan"]=plans[0]["reviewedWorkerPlan"].clone();result["isolatedSourceRepair"]=plans[0]["actualExactOriginalCauseSourceRepair"].clone();
   }else{
    result["state"]=json!("native-compiler-repair-alternative-plans-await-exact-owner-choice-and-review");
   }
   result["actualReviewedCompilerRepairAlternativePlans"]=json!(plans);
   result["actualCompilerRepairAlternativeSearchComplete"]=json!(joint_complete);
   result["actualMultiplePlausibleCompilerCausesNotSilentlySelected"]=json!(true);
  }else if !joint_complete{
   result["state"]=json!("native-runtime-source-repair-composition-suspended");result["freshIndependentOriginalBehaviorAssessmentRequired"]=json!(true);
  }else if resume_joint{
   result["state"]=json!("native-runtime-source-repair-composition-complete-no-new-source-alternative");result["actualEarlierOriginalSourceAlternativesRemainForOwnerReview"]=json!(true);
  }
 }else{result["actualOriginalSourceRepairGenerationGrantExhausted"]=json!(true);result["actualOriginalSourceRecoveryAndUnresolvedObjectiveRetained"]=json!(true);}
 result["receipt"]=b.receipt();}
 return Ok(result);}
 let normalized=adapter::normalize(&r,&current,b,c)?;let diagnosis=if !q["compilerRepairSearchCheckpoint"].is_null(){json!({"actualPriorExactCompilerSourceFailureChainInvestigationRetainedInPreviousSearchWork":true,"actualOriginalDiagnosticsRebound":normalized["normalizationDigest"]})}else{match b.investigation_slice(4){Ok(mut child)=>{let actual=failure_graph::diagnose(&body,&checks,&normalized,&current,&mut child,c,false);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalSourceFailureChainDiagnosisUnresolved":e})}},Err(e)=>json!({"actualOriginalSourceFailureChainDiagnosisUnresolved":e})}};result["actualSourceFailureChainDiagnosis"]=diagnosis;
 result["actualCompilerDiagnostics"]=normalized.clone();
 if !continuation_allowed{result["state"]=json!("native-compiler-repair-generation-grant-exhausted");result["actualOriginalSourceRecoveryAndUnresolvedObjectiveRetained"]=json!(true);return Ok(result);}
 let binding=json!({"actualOriginalObjectiveSha256":body["originalObjectiveSha256"],"actualOriginalReviewedPlanSha256":plan["planSha256"],"actualOriginalWorkerReceiptSha256":q["workerObservation"]["receiptSha256"],"actualOriginalWorkerProfileSha256":r["workerProfileSha256"],"actualOriginalGeneration":generation});
 let frontier=compiler_source_repair::propose_frontier(&normalized,&current,&binding,&q["compilerRepairSearchCheckpoint"],&q["grant"],b,c)?;
 let mut plans=vec![];let mut cycle_rejections=vec![];
 for repaired in frontier["actualFrozenCandidateAlternatives"].as_array().into_iter().flatten(){
  if repaired["candidateSourceManifest"]==body["candidateSourceManifest"]||repaired["actualSourceTransaction"].as_array().is_none_or(|x|x.is_empty()){continue;}
  if history.iter().any(|v|v["sourceManifest"]==repaired["candidateSourceManifest"]){cycle_rejections.push(repaired["frozenCandidateDigest"].clone());continue;}
  let mut next=body.clone();let pending=revision_experience::proposed(generation,&normalized,repaired,history.last().ok_or("E_INTEGRITY: current actual compiler receipt history")?)?;next["pendingActualCompilerRevisionEdge"]=pending.unwrap_or(Value::Null);next["previousWorkerProfileSha256"]=r["workerProfileSha256"].clone();next["generation"]=json!(next_generation.ok_or("E_RESOURCE: original source repair generation extent")?);next["candidateSourceManifest"]=repaired["candidateSourceManifest"].clone();next["candidateSourceManifestSha256"]=json!(adapter::sha(&next["candidateSourceManifest"].to_string()));next["candidateSourceFiles"]=repaired["candidateSourceFiles"].clone();next["priorCompilerAndBehaviorReceipts"]=json!(history);next["previouslyMatchedOriginalProbeIds"]=json!(previously);next["previousReviewedPlanSha256"]=plan["planSha256"].clone();next["sourceRepairDigest"]=repaired["frozenCandidateDigest"].clone();let exact=adapter::sources_admitted(&repaired["candidateSourceFiles"],b,c,false)?;if repaired["candidateSourceManifest"]!=json!(adapter::manifest(&exact)){return Err("E_INTEGRITY: exact compiler repair candidate source manifest changed".into());}next["retainedOriginalSourceIncumbent"]=revision_incumbent::seal_for(&incumbent,&exact,&body["originalObjectiveSha256"])?;
  if checks.iter().any(|r|r["actualWorkerObservationPresent"]==true)&&!diagnostic{next["behaviorProbeRole"]=json!("development-regression");next["freshIndependentOriginalBehaviorAssessmentRequired"]=json!(true);}
  if let Some(d)=next.get("candidateDerivedSelfAssessment"){if next["candidateSourceManifest"][d["scenarioPath"].as_str().unwrap_or("")]!=d["scenarioSha256"]||next["candidateSourceManifest"][d["runnerPath"].as_str().unwrap_or("")]!=d["runnerSha256"]{continue;}}
  let mut exact_repair=repaired.clone();if let Some(row)=exact_repair.as_object_mut(){row.remove("candidateSourceFiles");}let causal=causal_review::consequences(&exact_repair["exactSourceExpressionEdits"],&result["actualSourceFailureChainDiagnosis"]);exact_repair["actualSourceCausalConsequenceAssessment"]=causal.clone();next["sourceCausalReviewBasis"]=causal_review::successor(&body,&next,&exact_repair,&causal)?;let sealed=seal(&next)?;plans.push(json!({"alternativeId":repaired["frozenCandidateDigest"],"actualExactOriginalCauseSourceRepair":exact_repair,"reviewedWorkerPlan":sealed,"actualPriorWorkerObservationBoundToSourceCandidate":binding,"actualOriginalSourceCausalConsequenceAssessment":causal,"requiresSeparateExistingOwnerWorkerReview":true,"actualCompilerOrRuntimeExecuted":false,"actualOriginalBehaviorQualified":false}));
 }
 let complete=frontier["complete"]==true;let alternatives=frontier["actualDistinctCandidateAlternativesEmitted"].as_u64().unwrap_or(0);
 if complete&&alternatives==1&&plans.len()==1{
   result["state"]=json!("native-next-isolated-compiler-repair-candidate-awaits-exact-owner-worker-review");
   result["isolatedSourceRepair"]=frontier["actualFrozenCandidateAlternatives"].as_array().into_iter().flatten().find(|r|r["frozenCandidateDigest"]==plans[0]["alternativeId"]).cloned().ok_or("E_INTEGRITY: exact unique compiler source candidate missing")?;result["nextReviewedWorkerPlan"]=plans[0]["reviewedWorkerPlan"].clone();
 }else if plans.is_empty()&&complete&&alternatives==0{
   result["state"]=json!("native-compiler-diagnostic-source-repair-unresolved");
 }else if plans.is_empty()&&complete&&!cycle_rejections.is_empty(){
   result["state"]=json!("native-compiler-repair-cycle-detected");
 }else if complete{
   result["state"]=json!("native-compiler-repair-alternative-plans-await-exact-owner-choice-and-review");
 }else{
   result["state"]=json!("native-compiler-repair-alternative-search-suspended");
 }
 result["actualReviewedCompilerRepairAlternativePlans"]=json!(plans);result["actualCompilerRepairAlternativeSearchComplete"]=json!(complete);result["compilerRepairSearchCheckpoint"]=frontier["compilerRepairSearchCheckpoint"].clone();result["actualCompilerRepairCycleAlternativesRejected"]=json!(cycle_rejections);let mut report=frontier;report.as_object_mut().ok_or("E_INTEGRITY: original compiler alternative report")?.remove("actualFrozenCandidateAlternatives");result["actualCompilerRepairAlternativeSearch"]=report;result["actualMultiplePlausibleCompilerCausesNotSilentlySelected"]=json!(true);result["receipt"]=b.receipt();Ok(result)

}
fn recover_incumbent(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{let(body,current)=open(&q["plan"],b,c)?;let history=body["priorCompilerAndBehaviorReceipts"].as_array().ok_or("E_SCOPE: original source recovery history")?;let Some(incumbent)=revision_incumbent::reopen(&body,&current,history)?else{return Ok(json!({"state":"native-original-source-incumbent-recovery-unresolved","actualOriginalPriorSourceBytesUnavailable":true,"externalEffectsAuthorized":false}));};let result=revision_incumbent::recovery(&incumbent,&current,&body)?.unwrap_or_else(||json!({"state":"native-current-source-is-retained-observed-incumbent","actualOriginalSourceIncumbentObservation":incumbent.observation(),"actualNewCompilerOrBehaviorExecutionEstablished":false,"externalEffectsAuthorized":false}));b.memory(&result)?;Ok(result)}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{let mut b=Budget::new(q)?;b.memory(q)?;match q["stage"].as_str(){Some("recover-incumbent")=>recover_incumbent(q,&mut b,c),Some("prepare")=>prepare(q,&mut b,c),Some("prepare-fresh-assessment")=>fresh_phase(q,&mut b,c),Some("prepare-candidate-diagnostics")=>candidate_diagnostic_plan(q,&mut b,c),Some("prepare-original-diagnostics")=>original_diagnostic_plan(&q["snapshot"],&nonempty(q,"objective")?,&q["originalObligationContract"],&q["targetLanguage"],&mut b,c),Some("advance")=>advance(q,&mut b,c),_=>Err("E_SCOPE: original project compiler continuation stage required".into())}}


#[cfg(test)]
mod source_candidate_admission_tests{
 use super::*;
 #[test]
 fn exact_manifest_informs_existing_mixed_compiler_profile(){
  let files=|paths:&[(&str,&str)]|paths.iter().map(|(p,s)|(p.to_string(),s.to_string())).collect::<BTreeMap<_,_>>();
  let source=Value::Null;
  let cabi=files(&[("CMakeLists.txt","project(example LANGUAGES C CXX)"),("invoke.c",""),("peer.cc","")]);
  assert_eq!(source_target_profile(&source,&cabi).unwrap(),"offline-direct-cabi-mixed");
  assert_eq!(source_target_profile(&json!({"targetLanguage":"polyglot-direct"}),&cabi).unwrap(),"offline-direct-cabi-mixed");
  let mut conflict=cabi.clone();conflict.insert("Cargo.toml".into(),"".into());assert!(source_target_profile(&source,&conflict).is_err());
  assert_eq!(source_target_profile(&json!({"targetLanguage":"cpp"}),&conflict).unwrap(),"offline-cpp");
  let jvm=files(&[("pom.xml","<project><build><plugins><plugin><groupId>org.jetbrains.kotlin</groupId><artifactId>kotlin-maven-plugin</artifactId></plugin></plugins></build></project>"),("src/main/java/A.java",""),("src/main/kotlin/B.kt","")]);
  assert_eq!(source_target_profile(&source,&jvm).unwrap(),"offline-direct-jvm-mixed");
  let mut no_plugin=jvm.clone();no_plugin.insert("pom.xml".into(),"<!-- <groupId>org.jetbrains.kotlin</groupId><artifactId>kotlin-maven-plugin</artifactId> -->".into());assert!(source_target_profile(&source,&no_plugin).is_err());
  let mut web=files(&[("package.json","{}"),("tsconfig.json",r#"{"compilerOptions":{"allowJs":true}}"#),("lib.mjs",""),("main.ts","")]);
  assert_eq!(source_target_profile(&source,&web).unwrap(),"offline-direct-web-mixed");web.insert("tsconfig.json".into(),"{}".into());assert!(source_target_profile(&source,&web).is_err());
  let gradle=files(&[("settings.gradle.kts",""),("build.gradle.kts",""),("src/A.java",""),("src/B.kt","")]);assert_eq!(source_target_profile(&source,&gradle).unwrap(),"offline-gradle-android");
  let auxiliary=files(&[("Cargo.toml",""),("src/main.rs",""),("scripts/check.py","")]);assert_eq!(source_target_profile(&source,&auxiliary).unwrap(),"offline-rust");
  let singleton=files(&[("main.py", "")]);assert_eq!(source_target_profile(&source,&singleton).unwrap(),"offline-python");
 }
 #[test]
 fn exact_source_representations_remain_selectable(){
  let candidates=[json!({"candidateSourceFiles":[{"path":"src/main.rs"}]}),json!({"isolatedSourceTransaction":{"sourceEdits":[{"path":"lib.py"}]}}),json!({"isolatedSourceTransaction":null,"actualSourceTransaction":{"sourceEdits":[]},"sourceProposal":{"sourceEdits":[{"path":"b.py"}]}})];
  assert!(source_transaction(&candidates[2]).is_some());
  for candidate in &candidates{
   assert!(candidate_source(candidate));
   let pin=digest("control.original-engineering-candidate-review",candidate).unwrap();
   let portfolio=json!({"schema":"asterion.control.whole-project-original-goal/1","nativeEngineeringRouteResults":candidates.iter().map(|r|json!({"result":r})).collect::<Vec<_>>()});
   assert_eq!(&select_artifact(&portfolio,&json!(pin)).unwrap(),candidate);
   assert!(select_artifact(&portfolio,&Value::Null).is_err());
  }
  assert!(!candidate_source(&json!({"candidateSnapshot":{"files":[]},"isolatedSourceTransaction":null})));
 }
}
