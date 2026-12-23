//! Compile a reviewed typed system contract into interconnected original
//! Java/Android components. Domain operations and entity shapes are derived
//! from the exact contract; the generic transactional/persistence mechanisms
//! are reusable source vocabulary. No owner repository or device is mutated.
use super::{digest,nonempty,resident_bytes,system_contract};
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn number_after(source:&str,needle:&str)->Option<u64>{
 let at=source.find(needle)?+needle.len();source[at..].chars().skip_while(|c|!c.is_ascii_digit()).take_while(|c|c.is_ascii_digit()).collect::<String>().parse().ok()
}
fn quoted_version(root:&str)->Option<String>{
 let position=root.find("com.android.application")?;let tail=&root[position..];let at=tail.find("version")?+7;let value=tail[at..].trim_start();let quote=value.chars().next()?;
 if quote!='"'&&quote!='\''{return None;}let version=value[1..].split(quote).next()?;
 if version.is_empty()||!version.chars().all(|c|c.is_ascii_digit()||c=='.'){return None;}Some(version.into())
}
pub(super) fn platform(input:Option<&Value>)->Result<Value,String>{
 let Some(input)=input.filter(|v|v.is_object())else{return Ok(json!({"state":"reviewed-toolchain-source-required"}));};
 let root=&input["rootBuild"];let app=&input["appBuild"];let root_source=nonempty(root,"source")?;let app_source=nonempty(app,"source")?;
 let root_path=nonempty(root,"path")?;let app_path=nonempty(app,"path")?;
 let version=quoted_version(&root_source).ok_or("E_PRODUCT: original Android plugin version not resolved")?;
 let compile=number_after(&app_source,"compileSdk").ok_or("E_PRODUCT: original Android compileSdk not resolved")?;
 let min=number_after(&app_source,"minSdk").ok_or("E_PRODUCT: original Android minSdk not resolved")?;
 let target=number_after(&app_source,"targetSdk").ok_or("E_PRODUCT: original Android targetSdk not resolved")?;
 let minor=app_source.find("minorApiLevel").and_then(|_|number_after(&app_source,"minorApiLevel")).unwrap_or(0);
 if min<26||min>target||target>compile||compile>100||minor>20{return Err("E_PRODUCT: original Android platform profile outside supported source range".into());}
 Ok(json!({"state":"original-platform-source-derived","pluginVersion":version,"compileSdk":compile,"compileSdkMinor":minor,"minSdk":min,"targetSdk":target,
   "sourceRoot":nonempty(input,"sourceRoot")?,"originalFiles":[{"path":root_path,"sha256":hash(&root_source)},{"path":app_path,"sha256":hash(&app_source)}],"buildExecutionObserved":false}))
}
fn java_string(s:&str)->String{serde_json::to_string(s).expect("a string is JSON-serializable")}
fn type_name(kind:&str)->Result<&'static str,String>{match kind{"string"=>Ok("String"),"boolean"=>Ok("boolean"),"integer"=>Ok("int"),_=>Err("E_PRODUCT: unknown typed entity field".into())}}
fn getter(kind:&str)->Result<&'static str,String>{match kind{"string"=>Ok("getString"),"boolean"=>Ok("getBoolean"),"integer"=>Ok("getInt"),_=>Err("E_PRODUCT: unknown typed entity field".into())}}
fn type_label(name:&str)->String{let mut chars=name.chars();format!("Domain{}{}",chars.next().map(|c|c.to_ascii_uppercase()).unwrap_or('X'),chars.as_str())}
fn unit(path:&str,source:String,role:&str)->Value{json!({"path":path,"sha256":hash(&source),"source":source,"role":role})}
fn entity_source(package:&str,entity:&system_contract::Entity)->Result<String,String>{
 let name=type_label(&entity.name);let fields=entity.fields.values().collect::<Vec<_>>();
 let mut out=format!("package {package};\nimport org.json.JSONObject;\npublic final class {name} {{\n");
 for(i,f)in fields.iter().enumerate(){out.push_str(&format!("  private final {} f{i}; // {}\n",type_name(&f.kind)?,f.name));}
 let args=fields.iter().enumerate().map(|(i,f)|Ok(format!("{} f{i}",type_name(&f.kind)?))).collect::<Result<Vec<_>,String>>()?;
 out.push_str(&format!("  public {name}({}) {{\n",args.join(", ")));for i in 0..fields.len(){out.push_str(&format!("    this.f{i}=f{i};\n"));}
 out.push_str("  }\n");
 let reads=fields.iter().map(|f|Ok(format!("row.{}({})",getter(&f.kind)?,java_string(&f.name)))).collect::<Result<Vec<_>,String>>()?;
 out.push_str(&format!("  public static {name} from(JSONObject row)throws Exception{{return new {name}({});}}\n",reads.join(", ")));
 out.push_str("  public JSONObject toJson()throws Exception{JSONObject row=new JSONObject();\n");for(i,f)in fields.iter().enumerate(){out.push_str(&format!("    row.put({},f{i});\n",java_string(&f.name)));}
 out.push_str("    return row;}\n}\n");Ok(out)
}
fn java_scalar(v:&Value)->String{match v{Value::String(s)=>java_string(s),Value::Bool(b)=>b.to_string(),Value::Number(n)=>n.to_string(),_=>"null".into()}}
pub(super) fn construct(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let(spec,body)=match system_contract::read_reviewed(q,c)?{
  system_contract::Reviewed::Ready(spec,body)=>(spec,body),
  system_contract::Reviewed::NeedMemory(needed)=>return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":needed,"requestBasis":"exact original complete-system contract replay"},"publicationAuthorized":false,"externalEffectsAuthorized":false})),
 };
 if body["platform"]["state"]!="original-platform-source-derived"{return Ok(json!({"state":"system-contract-ready-platform-source-required","designDigest":q["design"]["designDigest"],"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 if let Some(snapshot)=q.get("snapshot").filter(|v|v.is_object()){
  let files=snapshot["files"].as_array().ok_or("E_PRODUCT: original platform source snapshot")?;
  for row in body["platform"]["originalFiles"].as_array().ok_or("E_PRODUCT: original platform pins")?{
   if !files.iter().any(|f|f["path"]==row["path"]&&f["source"].as_str().is_some_and(|s|row["sha256"]==hash(s))){return Err("E_REVISION: original build platform source changed".into());}
  }
 }
 let fingerprint=nonempty(&q["design"],"designDigest")?;let package=format!("com.asterion.generated.p{}",&fingerprint[..12]);let base=format!("app/src/main/java/{}",package.replace('.',"/"));
 let mut files=vec![];let mut schema=format!(r#"package {package};
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
public final class Schema {{
 public static final String FINGERPRINT={};
 public static final boolean PERSISTENT={};
 public static final class Field {{
  public final String name,kind; public final boolean unique,hasInitial;public final Object initial;
  Field(String n,String k,boolean u){{this(n,k,u,false,null);}}
  Field(String n,String k,boolean u,boolean hi,Object value){{name=n;kind=k;unique=u;hasInitial=hi;initial=value;}}
 }}
 public static final class Entity {{
  public final String name,key; public final Map<String,Field> fields;
  Entity(String n,String k,Field... f){{name=n;key=k;LinkedHashMap<String,Field> m=new LinkedHashMap<>();for(Field value:f)m.put(value.name,value);fields=Collections.unmodifiableMap(m);}}
 }}
 public static final class Relation {{
  public final String entity,field,target,targetKey;
  Relation(String e,String f,String t,String k){{entity=e;field=f;target=t;targetKey=k;}}
 }}
 public static final class Operation {{
  public final String kind,entity,field,aggregate;
  Operation(String k,String e,String f,String a){{kind=k;entity=e;field=f;aggregate=a;}}
 }}
 public static final class Binding {{
  public final String parameter,entity,key;
  Binding(String p,String e,String k){{parameter=p;entity=e;key=k;}}
 }}
 public static final class Guard {{
  public final String kind,left,field,right;
  Guard(String kind,String left,String field,String right){{this.kind=kind;this.left=left;this.field=field;this.right=right;}}
 }}
 public static final class Effect {{
  public final String kind,reference,field,operand;public final boolean hasConstant;public final Object constant;
  Effect(String kind,String reference,String field,String operand,boolean hc,Object value){{this.kind=kind;this.reference=reference;this.field=field;this.operand=operand;hasConstant=hc;constant=value;}}
 }}
 public static final class Workflow {{
  public final String name;public final Map<String,Field> inputs;public final Map<String,Binding> bindings;public final List<Guard> guards;public final List<Effect> effects;
  Workflow(String n,Field[] fields,Binding[] refs,Guard[] g,Effect[] e){{
   name=n;LinkedHashMap<String,Field> m=new LinkedHashMap<>();for(Field v:fields)m.put(v.name,v);inputs=Collections.unmodifiableMap(m);
   LinkedHashMap<String,Binding> b=new LinkedHashMap<>();for(Binding v:refs)b.put(v.parameter,v);bindings=Collections.unmodifiableMap(b);
   guards=Collections.unmodifiableList(java.util.Arrays.asList(g));effects=Collections.unmodifiableList(java.util.Arrays.asList(e));
  }}
 }}
 public static final Map<String,Workflow> WORKFLOWS;
 public static final Map<String,Entity> ENTITIES;
 public static final List<Relation> RELATIONS;
 public static final List<Operation> OPERATIONS;
 static {{
  LinkedHashMap<String,Entity> entities=new LinkedHashMap<>();
"#,java_string(&fingerprint),spec.persistent);
 for entity in spec.entities.values(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: compile original system component".into());}
  let fields=entity.fields.values().map(|f|format!("new Field({},{},{},{},{})",java_string(&f.name),java_string(&f.kind),f.unique,f.initial.is_some(),f.initial.as_ref().map(java_scalar).unwrap_or("null".into()))).collect::<Vec<_>>();
  schema.push_str(&format!("  entities.put({},new Entity({},{},{}));\n",java_string(&entity.name),java_string(&entity.name),java_string(&entity.key),fields.join(",")));
  files.push(unit(&format!("{base}/{}.java",type_label(&entity.name)),entity_source(&package,entity)?,"typed-domain-entity"));
 }
 schema.push_str("  ENTITIES=Collections.unmodifiableMap(entities);\n  ArrayList<Relation> relations=new ArrayList<>();\n");
 for r in &spec.relations{schema.push_str(&format!("  relations.add(new Relation({},{},{},{}));\n",java_string(&r.entity),java_string(&r.field),java_string(&r.target),java_string(&r.target_key)));}
 schema.push_str("  RELATIONS=Collections.unmodifiableList(relations);\n  ArrayList<Operation> operations=new ArrayList<>();\n");
 for op in &spec.operations{schema.push_str(&format!("  operations.add(new Operation({},{},{},{}));\n",java_string(&op.kind),java_string(&op.entity),op.field.as_ref().map(|v|java_string(v)).unwrap_or("null".into()),op.aggregate.as_ref().map(|v|java_string(v)).unwrap_or("null".into())));}
 schema.push_str("  OPERATIONS=Collections.unmodifiableList(operations);\n  LinkedHashMap<String,Workflow> workflows=new LinkedHashMap<>();\n");
 for f in spec.workflows.values(){
  let fields=f.inputs.values().map(|v|format!("new Field({},{},false)",java_string(&v.name),java_string(&v.kind))).collect::<Vec<_>>();
  let bindings=f.bindings.values().map(|b|format!("new Binding({},{},{})",java_string(&b.parameter),java_string(&b.entity),java_string(&b.key))).collect::<Vec<_>>();
  let guards=f.guards.iter().map(|g|format!("new Guard({},{},{},{})",java_string(&g.kind),java_string(&g.left),g.field.as_ref().map(|v|java_string(v)).unwrap_or("null".into()),g.right.as_ref().map(|v|java_string(v)).unwrap_or("null".into()))).collect::<Vec<_>>();
  let effects=f.effects.iter().map(|e|format!("new Effect({},{},{},{},{},{})",java_string(&e.kind),java_string(&e.reference),java_string(&e.field),java_string(&e.operand),e.constant.is_some(),e.constant.as_ref().map(java_scalar).unwrap_or("null".into()))).collect::<Vec<_>>();
  schema.push_str(&format!("  workflows.put({}, new Workflow({},new Field[]{{{}}},new Binding[]{{{}}},new Guard[]{{{}}},new Effect[]{{{}}}));\n",java_string(&f.name),java_string(&f.name),fields.join(","),bindings.join(","),guards.join(","),effects.join(",")));
 }
 schema.push_str("  WORKFLOWS=Collections.unmodifiableMap(workflows);\n }\n public static boolean permits(String kind,String entity,String field,String aggregate){for(Operation op:OPERATIONS)if(op.kind.equals(kind)&&op.entity.equals(entity)&&java.util.Objects.equals(op.field,field)&&java.util.Objects.equals(op.aggregate,aggregate))return true;return false;}\n public static JSONObject normalize(String entity,JSONObject row)throws Exception{switch(entity){\n");
 for name in spec.entities.keys(){schema.push_str(&format!("  case {}: return {}.from(row).toJson();\n",java_string(name),type_label(name)));}
 schema.push_str("  default: throw new IllegalArgumentException(\"unknown entity codec\");\n }}\n}\n");
 files.push(unit(&format!("{base}/Schema.java"),schema,"runtime-domain-contract"));
 let sources=[("DomainEngine.java",include_str!("system_runtime/DomainEngine.java"),"state-transition-engine"),
 ("Store.java",include_str!("system_runtime/Store.java"),"persistence-interface"),("MemoryStore.java",include_str!("system_runtime/MemoryStore.java"),"in-memory-store"),
 ("WorkflowEngine.java",include_str!("system_runtime/WorkflowEngine.java"),"source-derived-business-workflow-engine"),("SystemService.java",include_str!("system_runtime/SystemService.java"),"transaction-execution-service"),("MainActivity.java",include_str!("system_runtime/MainActivity.java"),"source-derived-android-interface")];
 for (name,src,role)in sources{files.push(unit(&format!("{base}/{name}"),src.replace("__PACKAGE__",&package),role));}
 // MainActivity uses the durable-store type in the common source shape. Its
 // activation is entirely driven by the reviewed persistence requirement.
 files.push(unit(&format!("{base}/FileStore.java"),include_str!("system_runtime/FileStore.java").replace("__PACKAGE__",&package),"atomic-durable-store"));
 let p=&body["platform"];let version=nonempty(p,"pluginVersion")?;let compile=p["compileSdk"].as_u64().unwrap();let minor=p["compileSdkMinor"].as_u64().unwrap();let min=p["minSdk"].as_u64().unwrap();let target=p["targetSdk"].as_u64().unwrap();
 let sdk=if minor==0{format!("compileSdk {compile}")}else{format!("compileSdk {{ version = release({compile}) {{ minorApiLevel = {minor} }} }}")};
 files.push(unit("settings.gradle","pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS); repositories { google(); mavenCentral() } }\nrootProject.name = 'GeneratedSystem'\ninclude ':app'\n".into(),"android-project-module-graph"));
 files.push(unit("build.gradle",format!("plugins {{ id 'com.android.application' version '{}' apply false }}\n",version),"original-toolchain-plugin"));
 files.push(unit("app/build.gradle",format!("plugins {{ id 'com.android.application' }}\nandroid {{\n  namespace '{package}'\n  {sdk}\n  defaultConfig {{ applicationId '{package}'; minSdk {min}; targetSdk {target}; versionCode 1; versionName '1.0' }}\n  compileOptions {{ sourceCompatibility JavaVersion.VERSION_17; targetCompatibility JavaVersion.VERSION_17 }}\n}}\n"),"android-build-module"));
 files.push(unit("app/src/main/AndroidManifest.xml",format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android"><application android:label="Domain workspace" android:allowBackup="false" android:theme="@android:style/Theme.Material.Light.NoActionBar"><activity android:name="{package}.MainActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity></application></manifest>"#),"android-launch-entry"));
 let assessment_plan=json!({"schema":"asterion.control.spec-derived-end-to-end-assessment-plan/1","designDigest":fingerprint,"scenarioSuite":body["scenarioSuite"],"oracleSource":"original reviewed executable state contract","generatedImplementationUsedAsOracle":false,"caseOrigin":"specification-derived, not independently authored original observations","requiredChecks":["compile-domain-source","compile-android-interface","execute-all-prospective-workflows","restart-durable-state","verify-transaction-failure-preserves-state","build-isolated-android-app","run-on-android"],"assessmentExecuted":false});
 let report=json!({"schema":"asterion.control.complete-system-source-draft/1","state":"isolated-interconnected-system-source-constructed","designDigest":fingerprint,"namespace":package,"architecture":body["architecture"],"files":files,"sourceDigest":digest("control.system.draft-files",&json!(files))?,"assessmentPlan":assessment_plan,
 "complete":true,"objectiveComplete":false,"originalSnapshotModified":false,"buildExecutionObserved":false,"androidDeviceExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false});
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let needed=resident_bytes(&report)?.saturating_mul(2);
 if needed>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":needed,"requestBasis":"measured isolated generated source and prospective scenario evidence"},"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 Ok(report)
}
