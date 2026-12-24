//! Compile graph-derived, typed lifecycle view plans into an isolated Android
//! source candidate. Platform widgets and service glue are reusable lowering;
//! state groups, events, controls, topology and presentation are derived.
use super::{digest,resident_bytes};
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};

fn label(s:&str)->String{let mut chars=s.replace('_'," ").chars().collect::<Vec<_>>();if chars.is_empty(){return String::new();}let first=chars.remove(0);first.to_uppercase().collect::<String>()+&chars.into_iter().collect::<String>()}
fn file(path:String,source:String,kind:&str)->Value{let hash=asterion_store::persistence::hash(source.as_bytes());json!({"path":path,"source":source,"sha256":hash,"language":kind})}
fn text<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_UI: original graph member {k} missing"))}
pub(super) fn plan(mechanism:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: lifecycle interface composition".into());}
 let contract=&mechanism["contract"];
 let fingerprint=digest("control.lifecycle.generated-source",&json!({"contract":contract,"program":mechanism["program"]}))?;
 if mechanism["schema"]!="asterion.control.lifecycle-invention/1"||mechanism["state"]!="native-lifecycle-source-proposed"||mechanism["mechanismDigest"]!=fingerprint||contract["complete"]!=true{return Err("E_REVISION: original complete lifecycle mechanism identity required".into());}
 let effect=&contract["effectPipeline"];
 if !effect.is_object(){return Ok(json!({"state":"lifecycle-interface-unsupported-effects","complete":true,"objectiveComplete":false,"reason":"no independently derived concrete effect binding for Android resource service","publicationAuthorized":false}));}
 let entity=text(contract,"originalEntity")?;let active=text(effect,"originalActiveState")?;let initial=text(contract,"initialState")?;
 let edges=contract["transitions"].as_array().ok_or("E_UI: original graph transitions")?;
 let terminal=contract["terminalStatesInferredFromOriginalGraph"].as_array().ok_or("E_UI: original graph terminals")?;
 let mut controls=vec![];
 for field in effect["inputFields"].as_array().ok_or("E_UI: original resource fields")?{
  let id=text(field,"id")?;let(kind,hint)=match text(field,"type")?{
   "owner-supplied-http-address"=>("http-address","https://example.org/resource"),
   "owner-supplied-local-file"=>("local-filename","File name in app storage"),
   _=>return Err("E_UI: no concrete input control for original effect type".into())};
  controls.push(json!({"id":id,"kind":kind,"label":label(id),"hint":hint,"required":true,"ownerSupplied":true}));
 }
 let mut state_views=vec![];
 for state in contract["states"].as_array().ok_or("E_UI: original graph state list")?{
  let s=state.as_str().ok_or("E_UI: original state identity")?;
  let mut actions=vec![];
  for edge in edges.iter().filter(|e|e["from"]==s){
   let event=text(edge,"event")?;
   let binding=if effect["retryEvent"]==event{"retry"}else if effect["cancellationEvent"]==event{"cancel"}else{continue;};
   actions.push(json!({"label":label(event),"event":event,"binding":binding}));
  }
  let is_terminal=terminal.contains(state);
  let group=if s==active{"active"}else if s==initial{"pending"}else if actions.iter().any(|a|a["binding"]=="retry"){"attention"}else if is_terminal{"finished"}else{"other"};
  let rank=match group{"active"=>0,"pending"=>1,"attention"=>2,"other"=>3,_=>4};
  state_views.push((rank,s.to_owned(),json!({"state":s,"label":label(s),"group":group,"actions":actions,"terminal":is_terminal,"progress":if s==active{"observed-indeterminate"}else{"none"}})));
 }
 state_views.sort_by(|a,b|(&a.0,&a.1).cmp(&(&b.0,&b.1)));
 let state_views=state_views.into_iter().map(|(_,_,v)|v).collect::<Vec<_>>();
 let title=contract["productIntentTitle"].as_str().filter(|v|!v.is_empty()).map(label).unwrap_or_else(||format!("{} workspace",label(entity)));
 let accent=if mechanism["originalObjective"].as_str().unwrap_or("").to_lowercase().contains("calm"){"#176358"}else{"#25467A"};
 let create_event=text(contract,"createEvent")?;
 let plan=json!({"schema":"asterion.control.original-lifecycle-interface-plan/1","originalMechanismDigest":fingerprint,"title":title,"entity":entity,
 "informationStructure":"concurrent-resource-state-board","inputControls":controls,"createAction":{"label":format!("New {}",entity),"event":create_event,"binding":"enqueue"},
 "stateViews":state_views,"navigation":[{"id":"board","label":"Workspace"},{"id":"history","label":"Event history"}],
 "historyRequested":contract["executionArchitecture"]["historyRequested"],"background":{"mode":"foreground-data-sync-service","networkStartsOnlyAfterExplicitAction":true,"recoverExplicit":true},
 "visual":{"accent":accent,"contentHierarchy":["active work","pending work","attention","finished work"],"minimumTouchTargetDp":48,"progressUsesObservedStateOnly":true},
 "platformAssumptions":["App-private destination filename, no broad storage permission","Physical worker count from available processors","Finite transport idle timeout; no overall procedure lifetime cap","Network execution begins only after explicit user action","Android API 34 or later"],"userFacingQualityEstablished":false});
 let design_digest=digest("control.lifecycle.interface.design",&plan)?;
 let suffix=&fingerprint[..12];let namespace=format!("com.asterion.generated.lifecycle{suffix}");let prefix=format!("app/src/main/java/{}/",namespace.replace('.',"/"));
 let mut files=vec![];
 let generated=mechanism["generatedFiles"].as_array().ok_or("E_UI: exact generated source required")?;
 for f in generated.iter().filter(|f|matches!(f["language"].as_str(),Some("java"|"java-worker"|"java-effects"))){
  let path=text(f,"path")?;let src=text(f,"source")?;
  if path.contains('/')||!path.ends_with(".java")||f["sha256"]!=asterion_store::persistence::hash(src.as_bytes()){return Err("E_REVISION: generated original Java source changed".into());}
  // Android package projection is a qualified source transform, not a new
  // domain-specific implementation of the original mechanism.
  files.push(file(format!("{prefix}{path}"),format!("package {namespace};\n{src}"),"java"));
 }
 if files.len()!=3{return Err("E_UI: expected graph, journal and effect source".into());}
 let replacement=|src:&str|src.replace("__PACKAGE__",&namespace).replace("__PIPELINE__",&format!("ResourcePipeline{suffix}")).replace("__TITLE__",&serde_json::to_string(&title).unwrap()).replace("__PLAN__",&serde_json::to_string(&plan.to_string()).unwrap());
 files.push(file(format!("{prefix}MainActivity.java"),replacement(include_str!("lifecycle_android_activity.java")),"java"));
 files.push(file(format!("{prefix}ResourceService.java"),replacement(include_str!("lifecycle_android_service.java")),"java"));
 let manifest=format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{namespace}">
 <uses-permission android:name="android.permission.INTERNET"/>
 <uses-permission android:name="android.permission.FOREGROUND_SERVICE"/>
 <uses-permission android:name="android.permission.FOREGROUND_SERVICE_DATA_SYNC"/>
 <application android:label="{title}" android:theme="@android:style/Theme.Material.Light.NoActionBar" android:allowBackup="false" android:usesCleartextTraffic="true">
 <activity android:name=".MainActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity>
 <service android:name=".ResourceService" android:exported="false" android:foregroundServiceType="dataSync"/>
 </application></manifest>"#);
 files.push(file("app/src/main/AndroidManifest.xml".into(),manifest,"xml"));
 files.push(file("app/build.gradle".into(),format!("plugins {{ id 'com.android.application' }}\nandroid {{ namespace '{namespace}'\n compileSdk 35\n defaultConfig {{ applicationId '{namespace}'\n minSdk 34\n targetSdk 35\n versionCode 1\n versionName '1.0' }}\n compileOptions {{ sourceCompatibility JavaVersion.VERSION_17; targetCompatibility JavaVersion.VERSION_17 }} }}\n"),"gradle"));
 files.push(file("build.gradle".into(),"plugins { id 'com.android.application' version '8.7.3' apply false }\n".into(),"gradle"));
 files.push(file("settings.gradle".into(),"pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS); repositories { google(); mavenCentral() } }\nrootProject.name = 'GeneratedLifecycle'\ninclude ':app'\n".into(),"gradle"));
 let source_digest=digest("control.lifecycle.android.source",&json!(files))?;
 let result=json!({"schema":"asterion.control.lifecycle-interface-source/1","state":"native-lifecycle-interface-source-proposed","complete":true,"objectiveComplete":false,"namespace":namespace,
 "designDigest":design_digest,"sourceDigest":source_digest,"interfacePlan":plan,"generatedFiles":files,"originalMechanismDigest":fingerprint,"originalObjective":mechanism["originalObjective"],
 "provenance":{"reusableAndroidViewAndServiceLoweringManuallyImplemented":true,"originalGraphBoundStateViewsActionsAndTypedControlsGenerated":true,"lifecycleGraphInferredFromHighLevelGoal":contract["graphDerivation"]=="inferred-typed-effect-lifecycle","originalMechanismSourcePreservedWithPackageProjection":true,"predefinedCrudApplicationFrameworkUsed":false,"actualAndroidRenderingObserved":false},
 "publicationAuthorized":false,"externalEffectsAuthorized":false,"originalSnapshotModified":false,"androidDeviceExecuted":false,"hostExecutionObserved":false,"generalEngineeringQualified":false});
 let need=resident_bytes(&result)?.saturating_mul(2);if need>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}
