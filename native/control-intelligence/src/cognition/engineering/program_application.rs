//! Compile a closed, previously constructed native program into an Android
//! application using the program's own data evidence. No domain engine or
//! per-objective application generator is involved.
use super::{analysis,digest,resident_bytes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

pub(super) fn shape(values:&[&Value])->Result<Value,String>{
 let mut kinds=BTreeSet::new();
 for v in values { kinds.insert(match v {Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(n) if n.as_i64().is_some()=>"integer",Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"record"}); }
 if kinds.len()>1&&kinds.contains("null"){let nonnull=values.iter().copied().filter(|v|!v.is_null()).collect::<Vec<_>>();let mut result=shape(&nonnull)?;result["nullable"]=json!(true);return Ok(result);}
 if kinds.len()!=1{return Err(format!("E_TYPE: incomplete or incompatible prospective input shape {kinds:?}"));}
 let kind=*kinds.iter().next().unwrap();
 match kind{
  "array"=>{let items=values.iter().flat_map(|v|v.as_array().unwrap().iter()).collect::<Vec<_>>();
   let item=if items.is_empty(){json!({"kind":"unobserved"})}else{shape(&items)?};
   Ok(json!({"kind":kind,"item":item,"sourceObservedItems":items.len()}))},
  "record"=>{let keys=values.iter().flat_map(|v|v.as_object().unwrap().keys()).cloned().collect::<BTreeSet<_>>();
   let mut fields=BTreeMap::new();for key in keys{let observed=values.iter().filter_map(|v|v.get(&key)).collect::<Vec<_>>();let mut child=shape(&observed)?;child["optional"]=json!(observed.len()!=values.len());fields.insert(key,child);}
   Ok(json!({"kind":kind,"fields":fields}))},
  _=>Ok(json!({"kind":kind}))
 }
}
/// Abstract interpretation of source dataflow, rather than a lexical
/// list of input instructions. Preserve exact paths through aliases,
/// nested records, actual field selection and closed callable boundaries.
/// Unknown operators or recursive regions are conservative whole-origin
/// consumers; an uncertain access is never an excuse to hide an input.
#[derive(Clone)]
enum Origin{Input(String),Record(BTreeMap<String,Origin>),Unknown}
fn consume(v:Origin,reads:&mut BTreeSet<String>){match v{Origin::Input(p)=>{reads.insert(p);},Origin::Record(m)=>for child in m.into_values(){consume(child,reads)},Origin::Unknown=>{}}}
fn field(v:Origin,path:&str,reads:&mut BTreeSet<String>)->Origin{
 if path.is_empty(){return v;}
 if !path.starts_with('/'){consume(v,reads);return Origin::Unknown;}
 match v{
  Origin::Input(p)=>Origin::Input(format!("{p}{path}")),
  Origin::Record(mut m)=>{let mut segments=path.trim_start_matches('/').splitn(2,'/');let name=segments.next().unwrap_or("").replace("~1","/").replace("~0","~");
   if let Some(selected)=m.remove(&name){field(selected,&segments.next().map(|s|format!("/{s}")).unwrap_or_default(),reads)}else{consume(Origin::Record(m),reads);Origin::Unknown}},
  Origin::Unknown=>Origin::Unknown
 }
}
fn abstract_read(node:&Value,env:&BTreeMap<String,Origin>,functions:&Value,stack:&mut BTreeSet<String>,reads:&mut BTreeSet<String>,depth:usize)->Origin{
 if depth>256{reads.insert(String::new());return Origin::Unknown;}
 let d=depth+1;
 match node["op"].as_str(){
  Some("input")=>Origin::Input(node["path"].as_str().unwrap_or("").into()),
  Some("var")=>env.get(node["name"].as_str().unwrap_or("")).cloned().unwrap_or(Origin::Unknown),
  Some("const")=>Origin::Unknown,
  Some("get")=>{let base=abstract_read(&node["value"],env,functions,stack,reads,d);if let Some(path)=node["path"].as_str(){field(base,path,reads)}else{consume(base,reads);Origin::Unknown}},
  Some("record")=>Origin::Record(node["fields"].as_object().into_iter().flatten().map(|(key,value)|(key.clone(),abstract_read(value,env,functions,stack,reads,d))).collect()),
  Some("let")=>{let mut local=env.clone();for row in node["bindings"].as_array().into_iter().flatten(){let value=abstract_read(&row["value"],&local,functions,stack,reads,d);if let Some(name)=row["name"].as_str(){local.insert(name.into(),value);}}abstract_read(&node["body"],&local,functions,stack,reads,d)},
  Some("call")=>{
   let args=node["args"].as_array().into_iter().flatten().map(|v|abstract_read(v,env,functions,stack,reads,d)).collect::<Vec<_>>();
   let name=node["name"].as_str().unwrap_or("");let target=&functions[name];let Some(params)=target["parameters"].as_array()else{for a in args{consume(a,reads);}reads.insert(String::new());return Origin::Unknown;};
   if params.len()!=args.len()||!stack.insert(name.into()){for a in args{consume(a,reads);}input_paths(functions,reads);return Origin::Unknown;}
   let local=params.iter().zip(args).filter_map(|(name,v)|name.as_str().map(|name|(name.into(),v))).collect::<BTreeMap<_,_>>();
   let result=abstract_read(&target["body"],&local,functions,stack,reads,d);stack.remove(name);result
  },
  Some(_)=>{let mut inspect=|value:&Value|{let v=abstract_read(value,env,functions,stack,reads,d);consume(v,reads);};for(k,v)in node.as_object().into_iter().flatten(){if !matches!(k.as_str(),"op"|"name"|"path"|"valueType"|"pattern"){inspect(v);}}Origin::Unknown},
  None=>{match node{Value::Array(a)=>for v in a{let x=abstract_read(v,env,functions,stack,reads,d);consume(x,reads);},Value::Object(m)=>for v in m.values(){let x=abstract_read(v,env,functions,stack,reads,d);consume(x,reads);},_=>{}}Origin::Unknown}
 }
}
pub(super) fn source_read_projection(program:&Value)->BTreeSet<String>{let mut reads=BTreeSet::new();let result=abstract_read(&program["body"],&BTreeMap::new(),&program["functions"],&mut BTreeSet::new(),&mut reads,0);consume(result,&mut reads);reads}
fn unobserved(shape:&Value)->usize{match shape["kind"].as_str(){Some("unobserved")=>1,Some("array")=>unobserved(&shape["item"]),Some("record")=>shape["fields"].as_object().into_iter().flatten().map(|(_,v)|unobserved(v)).sum(),_=>0}}
pub(super) fn input_paths(node:&Value,paths:&mut BTreeSet<String>){match node{Value::Object(v)=>{if node["op"]=="input"{paths.insert(node["path"].as_str().unwrap_or("").into());}for child in v.values(){input_paths(child,paths);}},Value::Array(v)=>for child in v{input_paths(child,paths);},_=>{}}}
/// Derive cross-collection identity links from actual original examples.
/// No field names such as id, owner or member are required. A prospective
/// reference is exposed as a suggestion, not a new domain constraint.
fn reference_graph(root:&Value,examples:&[&Value])->Vec<Value>{
 let Some(fields)=root["fields"].as_object()else{return vec![];};let mut collections=BTreeMap::<String,Vec<String>>::new();
 for (section,shape) in fields{if shape["kind"]=="array"&&shape["item"]["kind"]=="record"{let keys=shape["item"]["fields"].as_object().into_iter().flatten().filter(|(_,v)|v["kind"]=="string").map(|(k,_)|k.clone()).collect::<Vec<_>>();if !keys.is_empty(){collections.insert(section.clone(),keys);}}}
 let mut possible=vec![];
 for (from,keys) in &collections{for field in keys{let mut choices=vec![];
  for (target,target_keys) in &collections{if target==from{continue;}for target_field in target_keys{
   let mut distinct=BTreeSet::<String>::new();let mut compared=0usize;let mut matched=0usize;let mut collisions=false;
   for sample in examples{
    let ids=sample[target].as_array().into_iter().flatten().filter_map(|row|row[target_field].as_str()).collect::<Vec<_>>();
    let set=ids.iter().copied().collect::<BTreeSet<_>>();if ids.len()!=set.len(){collisions=true;break;}
    for row in sample[from].as_array().into_iter().flatten(){if let Some(value)=row[field].as_str(){compared+=1;if set.contains(value){matched+=1;distinct.insert(value.to_owned());}}}
   }
   if !collisions&&distinct.len()>=2&&compared>=2&&matched*5>=compared*4{
    choices.push(json!({"fromSection":from,"fromField":field,"targetSection":target,"targetField":target_field,"matchingObservedValues":matched,"observedValues":compared,"distinctMatchedIdentities":distinct.len(),"suggestionOnly":true}));
   }
  }}
  // Use only a unique strongest relation; do not make a name-based guess.
  choices.sort_by_key(|v|std::cmp::Reverse(v["matchingObservedValues"].as_u64().unwrap_or(0)));
  if let Some(first)=choices.first(){if choices.get(1).is_none_or(|second|second["matchingObservedValues"]!=first["matchingObservedValues"]){possible.push(first.clone());}}
 }}
 // If reverse evidence has the same source and destination, neither
 // direction demonstrates ownership. Keep only links into independently
 // referenced identities with a greater observed incoming role count.
 let mut incoming=BTreeMap::<String,usize>::new();for row in &possible{*incoming.entry(row["targetSection"].as_str().unwrap_or("").into()).or_default()+=1;}
 possible.retain(|row|{let a=row["fromSection"].as_str().unwrap_or("");let b=row["targetSection"].as_str().unwrap_or("");incoming.get(b).copied().unwrap_or(0)>incoming.get(a).copied().unwrap_or(0)});
 possible
}
fn display_expression(v:&Value)->String{match v["kind"].as_str(){
 Some("field")=>v["name"].as_str().unwrap_or("").replace('_'," "),
 Some("arithmetic"|"comparison")=>format!("({} {} {})",display_expression(&v["left"]),match v["operator"].as_str(){Some("add")=>"+",Some("sub")=>"−",Some("mul")=>"×",Some("le")=>"≤",Some("ge")=>"≥",Some("eq")=>"=",Some("ne")=>"≠",Some("lt")=>"<",Some("gt")=>">",_=>"?"},display_expression(&v["right"])),
 Some("all"|"any")=>v["items"].as_array().into_iter().flatten().map(display_expression).collect::<Vec<_>>().join(if v["kind"]=="all"{" and "}else{" or "}),
 _=>v["value"].as_str().map(str::to_owned).unwrap_or_else(||v["value"].to_string())
}}
/// Keep only fields actually read by the closed source program when
/// access paths are explicit. If an ancestor is read as a whole, its shape
/// remains intact. Arrays are preserved because length/index semantics
/// cannot be inferred merely from a fixed observed index.
pub(super) fn project_read_shape(shape:&mut Value,base:&str,paths:&BTreeSet<String>,removed:&mut Vec<String>){
 if paths.iter().any(|path|path.is_empty()||path==base||base.starts_with(&(path.clone()+"/"))){return;}
 if shape["kind"]!="record"{return;}
 let Some(fields)=shape["fields"].as_object_mut()else{return;};
 fields.retain(|key,value|{let path=format!("{base}/{}",key.replace('~',"~0").replace('/',"~1"));
  if !paths.iter().any(|p|p==&path||p.starts_with(&(path.clone()+"/"))){removed.push(path);return false;}
  project_read_shape(value,&path,paths,removed);true
 });
}
fn java_string(value:&str)->String{serde_json::to_string(value).unwrap()}
fn add_file(files:&mut Vec<Value>,path:&str,source:String){files.push(json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source}));}
fn title(candidate:&Value)->String{
 if let Some(name)=candidate["contract"]["originalDomainLabel"].as_str().filter(|s|!s.trim().is_empty()){return name.split_whitespace().map(|w|{let mut chars=w.chars();chars.next().map(|c|c.to_uppercase().collect::<String>()+chars.as_str()).unwrap_or_default()}).collect::<Vec<_>>().join(" ");}
 candidate["originalObjective"].as_str().unwrap_or("Native program").split(['.','\n']).next().unwrap_or("Native program").split_whitespace().take(7).collect::<Vec<_>>().join(" ")
}
fn xml(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;")}
pub(super) fn plan(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native application source".into());}
 let prior=&q["candidate"];let program=&prior["program"];
 if prior["complete"]!=true||prior["externalEffectsAuthorized"]!=false||prior["publicationAuthorized"]!=false{return Err("E_EVIDENCE: exact complete source candidate required".into());}
 analysis::pure_closed(program)?;
 let actual=q["programDigest"].as_str().ok_or("E_EVIDENCE: original program digest")?;
 if actual!=digest("control.target-source-program",program)?{return Err("E_EVIDENCE: source program changed".into());}
 let rows=prior["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: original prospective input observations absent")?;
 let mut paths=BTreeSet::new();input_paths(program,&mut paths);
 let wrapped=paths.iter().filter(|p|!p.is_empty()).all(|p|p=="/problem"||p.starts_with("/problem/"))&&paths.iter().any(|p|!p.is_empty());
 let examples=rows.iter().filter_map(|row|row.get("input")).map(|v|if wrapped&&v.get("problem").is_none(){json!({"problem":v})}else{v.clone()}).collect::<Vec<_>>();
 if examples.is_empty(){return Err("E_EVIDENCE: no literal source inputs".into());}
 let refs=examples.iter().collect::<Vec<_>>();
 let sample_roots=examples.iter().map(|v|if wrapped{&v["problem"]}else{v}).collect::<Vec<_>>();
 let observed_outputs=rows.iter().filter(|r|r["matched"]==true).filter_map(|r|r.get("actual").or_else(||r.get("expected")).or_else(||r.get("fusedNativeExecution"))).collect::<Vec<_>>();
 let formal=super::integrated_product::source_port_contract::qualify(prior,&sample_roots,&observed_outputs)?;
 let mut root=if let Some((shape,_))=&formal{shape.clone()}else{let inferred=shape(&refs)?;if wrapped&&inferred["fields"]["problem"].is_object(){inferred["fields"]["problem"].clone()}else{inferred}};

 let projected_reads=source_read_projection(program);let mut removed=vec![];if !projected_reads.is_empty(){project_read_shape(&mut root,if wrapped{"/problem"}else{""},&projected_reads,&mut removed);}
 let title=title(prior);
 let references=reference_graph(&root,&sample_roots);
 for reference in &references{let from=reference["fromSection"].as_str().unwrap();let field=reference["fromField"].as_str().unwrap();root["fields"][from]["item"]["fields"][field]["referenceSuggestion"]=json!({"section":reference["targetSection"],"identityField":reference["targetField"]});}
 let mut sections=if root["kind"]=="record"{root["fields"].as_object().unwrap().iter().map(|(key,value)|{
  let original=prior["contract"]["predicates"].as_array().into_iter().flatten().find(|p|p["relationField"]==key.as_str());
  let mut display=key.replace('_'," ");let mut description=String::new();
  if let Some(p)=original{
   if p["originalSemanticExpression"].is_object(){display="Value conditions".into();description=display_expression(&p["originalSemanticExpression"]);}
   else if let Some(source)=p["sourceRelationClause"]["text"].as_str(){description=source.trim().into();}
  }
  if prior["contract"]["mapping"]["variables"]==key.as_str(){if let Some(domain)=prior["contract"]["originalDomainLabel"].as_str(){display=domain.into();}}
  json!({"field":key,"label":display,"description":description,"layout":match value["kind"].as_str(){Some("array") if value["item"]["kind"]=="record"=>"record-collection",Some("array")=>"ordered-value-editor",Some("record")=>"grouped-fields",_=>"scalar-field"},"valueShape":value})
 }).collect::<Vec<_>>()}else{vec![json!({"field":"input","label":"Input","layout":"typed-value","valueShape":root})]};
 sections.sort_by_key(|section|std::cmp::Reverse(references.iter().filter(|r|r["targetSection"]==section["field"]).count()));
 let identity=digest("control.program-application", &json!({"program":program,"shape":root,"title":title,"original":prior["sourceRoot"],"sections":sections}))?;
 let package=format!("com.asterion.constructed.p{}",&identity[..16]);
 let inactive=unobserved(&root);
 let ui=json!({"schema":"asterion.control.native-program-application-plan/1","sourceProgramDigest":actual,"sourceInputCount":examples.len(),"title":title,
  "inputShape":root,"formalSourcePortShapeUsed":formal.is_some(),"problemEnvelope":wrapped,"sections":sections,"inferredReferenceGraph":references,"unusedSourceFieldsOmitted":removed,"abstractSourceReadPaths":projected_reads,"navigation":if sections.len()>1{"section-navigation"}else{"single-editor"},
  "unknownEmptyCollectionItemTypes":inactive,"localPersistence":"exact-json-shared-preferences","execution":"isolated-background-executor-cancellable-at-native-loop-and-call-boundaries",
  "output":"typed-result-cards","originalUserFacingQualityEstablished":false});
 let mut files=vec![];let java_dir=format!("app/src/main/java/{}",package.replace('.',"/"));
 let java=super::mechanism_java::compile(program,"GeneratedProgram")?;
 add_file(&mut files,&format!("{java_dir}/GeneratedProgram.java"),format!("package {package};\n{java}"));
 let app=include_str!("program_application_activity.java").replace("@PACKAGE@",&package)
  .replace("@PLAN@",&java_string(&serde_json::to_string(&ui).map_err(|e|e.to_string())?))
  .replace("@TITLE@",&java_string(&title))
  .replace("@DEFAULT@",&java_string(&serde_json::to_string(if wrapped{&examples[0]["problem"]}else{&examples[0]}).map_err(|e|e.to_string())?));
 add_file(&mut files,&format!("{java_dir}/MainActivity.java"),app);
 add_file(&mut files,"app/src/main/AndroidManifest.xml",format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{package}"><uses-sdk android:minSdkVersion="26" android:targetSdkVersion="35"/><application android:label="{}" android:theme="@android:style/Theme.Material.Light.NoActionBar" android:allowBackup="false"><activity android:name=".MainActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity></application></manifest>"#,xml(&title)));
 add_file(&mut files,"app/build.gradle",format!("plugins {{ id 'com.android.application' }}\nandroid {{ namespace '{package}'\n compileSdk 35\n defaultConfig {{ applicationId '{package}'\n minSdk 26\n targetSdk 35\n versionCode 1\n versionName '1.0' }}\n compileOptions {{ sourceCompatibility JavaVersion.VERSION_17; targetCompatibility JavaVersion.VERSION_17 }} }}\n"));
 add_file(&mut files,"build.gradle","plugins { id 'com.android.application' version '8.7.3' apply false }\n".into());
 add_file(&mut files,"settings.gradle","pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS); repositories { google(); mavenCentral() } }\nrootProject.name = 'ConstructedNativeApplication'\ninclude ':app'\n".into());
 let source_digest=digest("control.program-application.source",&json!(files))?;
 let result=json!({"schema":"asterion.control.native-program-application/1","state":"native-program-android-source-proposed","complete":true,"objectiveComplete":false,
   "originalProgramSource":prior["sourceRoot"],"programDigest":actual,"applicationDigest":identity,"designDigest":identity,"sourceDigest":source_digest,"applicationId":package,"namespace":package,"interfacePlan":ui,"generatedFiles":files,
   "retainsExactSourceProgram":true,"sourceExamplesInferredShape":formal.is_none(),"formalSourcePortShapeUsed":formal.is_some(),"domainSpecificApplicationTemplateUsed":false,"originalSnapshotModified":false,"actualCompilationEstablished":false,"androidDeviceExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let need=resident_bytes(&result)?.saturating_mul(2);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if need>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}
