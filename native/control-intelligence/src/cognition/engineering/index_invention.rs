//! Original searchable record structure construction. The native engine
//! derives field schema, query semantics, persistence and information
//! structure from the original objective, compares executable scan and
//! inverted-index strategies, and emits connected source. Backends and
//! primitive strategy implementations are generic reusable infrastructure.
use super::{digest,resident_bytes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original record indexing objective".into())}else{Ok(())}}
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn tokens(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn clauses(text:&str,root:&str)->Result<Vec<Value>,String>{let mut out=vec![];let mut start=0;
 for(end,ch)in text.char_indices().chain(std::iter::once((text.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){
  if start<end&&!text[start..end].trim().is_empty(){let evidence=json!({"sourceRoot":root,"span":[start,end],"text":&text[start..end]});out.push(json!({"id":digest("control.record-index.original-clause",&evidence)?,"source":evidence}));}start=end.saturating_add(ch.len_utf8());
 }}Ok(out)}
fn fields_list(s:&str)->Vec<&str>{s.split(',').flat_map(|x|x.split(" and ")).map(str::trim).filter(|x|!x.is_empty()).collect()}
fn field_id(w:&[String])->Option<String>{if w.is_empty()||w.iter().any(|x|!x.bytes().all(|c|c.is_ascii_alphabetic()||c==b'_')){return None;}Some(w.join("_"))}
fn label(s:&str)->String{s.split_whitespace().map(|w|{let mut c=w.chars();c.next().map(|v|v.to_uppercase().collect::<String>()+c.as_str()).unwrap_or_default()}).collect::<Vec<_>>().join(" ")}
fn derive(original:&str,root:&str)->Result<Option<Value>,String>{
 let source=clauses(original,root)?;let mut consumed=BTreeSet::new();let mut title=None;let mut entity=None;let mut fields=None;let mut searchable=None;let mut persist=false;let mut mutations=false;let mut layout=None;
 for (i,row)in source.iter().enumerate(){let raw=row["source"]["text"].as_str().unwrap_or("").trim();let lower=raw.to_lowercase();let w=words(raw);let slice=w.iter().map(String::as_str).collect::<Vec<_>>();
  if matches!(slice.first().copied(),Some("build"|"create"|"construct"|"design"))&&w.iter().any(|v|matches!(v.as_str(),"library"|"catalog"|"collection"|"archive"|"inventory"|"workspace")){
   let names=w.iter().skip(1).skip_while(|v|matches!(v.as_str(),"a"|"an"|"the"|"persistent")).cloned().collect::<Vec<_>>();
   if title.replace(label(&names.join(" "))).is_some(){return Ok(None);}consumed.insert(i);continue;
  }
  if let Some(after)=lower.strip_prefix("each "){
   let Some((decl,body))=after.split_once(" has ")else{continue;};let entity_words=words(decl);
   let Some(name)=entity_words.last().filter(|v|v.as_str()=="record").and_then(|_|field_id(&entity_words[..entity_words.len()-1]))else{continue;};
   let mut schema=vec![];let mut unique=BTreeSet::new();
   for part in fields_list(body){
    let ws=words(part);let kind=ws.iter().position(|v|v=="as");
    let (name,many)=if let Some(at)=kind{let suffix=ws[at+1..].iter().map(String::as_str).collect::<Vec<_>>();if !matches!(suffix.as_slice(),["multiple","text","values"]|["text","list"]){return Ok(None);}(field_id(&ws[..at]),true)}else{(field_id(&ws),false)};
    let Some(name)=name else{return Ok(None);};if !unique.insert(name.clone()){return Ok(None);}schema.push(json!({"id":name,"many":many,"sourceRequirement":row["id"]}));
   }
   if schema.is_empty()||entity.replace(name).is_some()||fields.replace(schema).is_some(){return Ok(None);}consumed.insert(i);continue;
  }
  if let Some(rest)=lower.strip_prefix("search "){
   let rest=rest.strip_prefix("across ").unwrap_or(rest);let Some(body)=rest.strip_suffix(" by words")else{continue;};
   let mut f=vec![];for part in fields_list(body){let Some(name)=field_id(&words(part))else{return Ok(None);};if f.contains(&name){return Ok(None);}f.push(name);}
   if searchable.replace(f).is_some(){return Ok(None);}consumed.insert(i);continue;
  }
  if slice==["add","update","and","remove","records"]||slice==["add","update","remove","records"]{mutations=true;consumed.insert(i);continue;}
  if matches!(slice.as_slice(),["retain"|"preserve"|"persist","records","across","restarts"|"sessions"]){persist=true;consumed.insert(i);continue;}
  if matches!(slice.as_slice(),["show","a","gallery","with","record","details"]|["show","a","compact","list","with","record","details"]){
   let kind=if w.iter().any(|v|v=="gallery"){"gallery"}else{"list"};if layout.replace(kind).is_some(){return Ok(None);}consumed.insert(i);continue;
  }
 }
 let(Some(title),Some(entity),Some(fields),Some(searchable))=(title,entity,fields,searchable)else{return Ok(None);};
 if !persist||!mutations||searchable.is_empty()||searchable.iter().any(|f|!fields.iter().any(|row|row["id"]==*f)){return Ok(None);}
 let unresolved=source.iter().enumerate().filter(|(i,_)|!consumed.contains(i)).map(|(_,r)|r.clone()).collect::<Vec<_>>();
 if !unresolved.is_empty(){return Ok(None);}
 let primary=fields[0]["id"].clone();let selected_layout=layout.unwrap_or(if fields.len()>4{"list"}else{"gallery"});
 let accent=if selected_layout=="gallery"{"#6B3977"}else{"#235D72"};
 let plan=json!({"title":title,"entity":entity.replace('_'," "),"fields":fields,"search":searchable,"primary":primary,"layout":selected_layout,"accent":accent,"layoutExplicitlyRequested":layout.is_some(),"layoutDerivation":"source information organization, card gallery or compact detail list; search-first editing workflow","minimumTouchTargetDp":48,"actualRenderedQualityEstablished":false});
 Ok(Some(json!({"schema":"asterion.control.original-record-index-contract/1","complete":true,"originalSourceClauses":source,"recordFields":fields,"searchableFields":searchable,"queryInterpretation":"conjunction of case-normalized word tokens anywhere in original searchable text fields","operations":["put","remove","search"],"durable":true,"storagePolicy":"atomic same-directory replacement and typed schema validation; UTF-8 length framing","interfacePlan":plan,"scopeAssumptions":["String record identities and text or lists of text; no media decoding, external file access or translation inferred","empty search lists all records; exact tokens rather than substring or semantic retrieval","original metadata is supplied by the user; no external effects during generation"],"fullOriginalObjectiveInterpreted":false})))
}
pub(super) fn conversational_contract(original:&str,root:&str)->Result<Option<Value>,String>{derive(original,root)}
pub(super) fn recognizes(q:&Value)->Result<bool,String>{Ok(derive(q["objective"].as_str().unwrap_or(""),q["sourceRoot"].as_str().unwrap_or(""))?.is_some())}
type Row=BTreeMap<String,Vec<String>>;
fn row_terms(row:&Row,search:&[String])->BTreeSet<String>{search.iter().flat_map(|f|row[f].iter().flat_map(|v|tokens(v))).collect()}
struct State{rows:BTreeMap<String,Row>,postings:BTreeMap<String,BTreeSet<String>>,indexed:bool,work:u64}
impl State{
 fn new(indexed:bool)->Self{Self{rows:BTreeMap::new(),postings:BTreeMap::new(),indexed,work:0}}
 fn remove(&mut self,key:&str,search:&[String]){if let Some(old)=self.rows.remove(key){if self.indexed{for t in row_terms(&old,search){self.work+=1;if let Some(ids)=self.postings.get_mut(&t){ids.remove(key);if ids.is_empty(){self.postings.remove(&t);}}}}}}
 fn put(&mut self,key:String,row:Row,search:&[String]){self.remove(&key,search);if self.indexed{for term in row_terms(&row,search){self.work+=1;self.postings.entry(term).or_default().insert(key.clone());}}self.rows.insert(key,row);}
 fn search(&mut self,query:&str,search:&[String])->Vec<String>{
  let want=tokens(query);if want.is_empty(){return self.rows.keys().cloned().collect();}
  if !self.indexed{let mut out=vec![];for(k,r)in &self.rows{let terms=row_terms(r,search);self.work+=terms.len()as u64+want.len()as u64;if want.is_subset(&terms){out.push(k.clone());}}return out;}
  let mut sets=vec![];for term in want{self.work+=1;let Some(ids)=self.postings.get(&term)else{return vec![];};sets.push(ids);}
  sets.sort_by_key(|s|s.len());let mut out=vec![];for id in sets[0]{self.work+=1;let mut valid=true;for ids in sets.iter().skip(1){self.work+=1;if !ids.contains(id){valid=false;break;}}if valid{out.push(id.clone());}}out
 }
}
fn test_strategy(contract:&Value,size:usize,indexed:bool,c:&AtomicBool)->Result<Value,String>{
 let fields=contract["recordFields"].as_array().ok_or("E_SOURCE: original record fields")?;
 let search=contract["searchableFields"].as_array().unwrap().iter().map(|v|v.as_str().unwrap().to_owned()).collect::<Vec<_>>();
 let mut engine=State::new(indexed);let mut original=BTreeMap::<String,Row>::new();let mut results=vec![];
 let record=|i:usize,changed:bool|fields.iter().enumerate().map(|(f,field)|{
  let id=field["id"].as_str().unwrap().to_owned();let first=format!("{} w{} shared",id,if changed{(i+19+f)%37}else{(i+f)%37});
  (id,if field["many"]==true{vec![first,format!("tag{}",i%13)]}else{vec![first]})
 }).collect::<Row>();
 for i in 0..size{check(c)?;let key=format!("item-{i:06}");let row=record(i,false);original.insert(key.clone(),row.clone());engine.put(key,row,&search);}
 for i in (0..size).step_by(7){check(c)?;let key=format!("item-{i:06}");let row=record(i,true);original.insert(key.clone(),row.clone());engine.put(key,row,&search);}
 for i in (0..size).step_by(11){let key=format!("item-{i:06}");original.remove(&key);engine.remove(&key,&search);}
 for i in 0..53usize{check(c)?;let query=if i==0{"".to_owned()}else if i==1{"missing-term".to_owned()}else if i%2==0{format!("w{} shared",i%37)}else{format!("w{}",i%37)};
  // Independently expressed reference over original row semantics. The
  // scan engine and posting engine are compared against identical source
  // data after replacement and removals, not only after insertion.
  let wanted=tokens(&query);let reference=original.iter().filter(|(_,r)|wanted.iter().all(|t|search.iter().any(|f|r[f].iter().any(|v|tokens(v).contains(t))))).map(|(id,_)|id.clone()).collect::<Vec<_>>();
  let observed=engine.search(&query,&search);if observed!=reference{return Err("E_INVARIANT: generated record search strategy differs from original field oracle".into());}
  results.push(json!({"query":query,"resultCount":observed.len(),"resultDigest":digest("control.index.result",&json!(observed))?}));
 }
 Ok(json!({"recordCount":size,"observedUpdates":(0..size).step_by(7).count(),"observedRemovals":(0..size).step_by(11).count(),"liveRecords":original.len(),"queryChecks":results.len(),"allMatched":true,"queryResultsDigest":digest("control.index.prospective.results",&json!(results))?,"primitiveWork":engine.work,"independentlyAuthored":false}))
}
fn file(path:String,source:String,language:&str)->Value{let sha=asterion_store::persistence::hash(source.as_bytes());json!({"path":path,"source":source,"sha256":sha,"language":language})}
fn java_string(s:&str)->String{serde_json::to_string(s).unwrap()}
fn java_strings(xs:&[String])->String{format!("new String[]{{{}}}",xs.iter().map(|v|java_string(v)).collect::<Vec<_>>().join(","))}
fn py_list(xs:&[String])->String{serde_json::to_string(xs).unwrap()}
fn emit(contract:&Value,fingerprint:&str,indexed:bool)->Result<(Vec<Value>,Value),String>{
 let plan=&contract["interfacePlan"];let fields=contract["recordFields"].as_array().unwrap();let ids=fields.iter().map(|f|f["id"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
 let search=contract["searchableFields"].as_array().unwrap().iter().map(|f|f.as_str().unwrap().to_owned()).collect::<Vec<_>>();
 let class=format!("RecordIndex{}",&fingerprint[..12]);let many=fields.iter().map(|f|if f["many"]==true{"true"}else{"false"}).collect::<Vec<_>>();
 let java=include_str!("catalog_java.rsdata").replace("__CLASS__",&class).replace("__FIELDS__",&java_strings(&ids)).replace("__MANY__",&format!("new boolean[]{{{}}}",many.join(","))).replace("__SEARCH__",&java_strings(&search)).replace("__INDEXED__",if indexed{"true"}else{"false"});
 let python=include_str!("catalog_python.rsdata").replace("__FIELDS__",&py_list(&ids)).replace("__MANY__",&format!("[{}]",many.iter().map(|v|if *v=="true"{"True"}else{"False"}).collect::<Vec<_>>().join(","))).replace("__SEARCH__",&py_list(&search)).replace("__INDEXED__",if indexed{"True"}else{"False"});
 let title=plan["title"].as_str().unwrap();let escape=|v:&str|v.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;");
 let web_js=include_str!("catalog_web.js").replace("__PLAN__",&plan.to_string());let html=include_str!("catalog_web.html").replace("__TITLE__",&escape(title));
 let mut files=vec![file(format!("{class}.java"),java.clone(),"java"),file("catalog.py".into(),python,"python"),file("server.py".into(),include_str!("catalog_server.rsdata").into(),"python"),file("web/index.html".into(),html,"html"),file("web/app.js".into(),web_js,"javascript"),file("web/style.css".into(),include_str!("catalog_web.css").into(),"css")];
 let namespace=format!("com.asterion.generated.index{}", &fingerprint[..12]);let path=format!("app/src/main/java/{}/",namespace.replace('.',"/"));
 let activity=include_str!("catalog_android_activity.java").replace("__PACKAGE__",&namespace).replace("__CLASS__",&class).replace("__TITLE__",&java_string(title)).replace("__ENTITY__",&java_string(plan["entity"].as_str().unwrap())).replace("__PRIMARY__",&java_string(plan["primary"].as_str().unwrap())).replace("__ACCENT__",&java_string(plan["accent"].as_str().unwrap())).replace("__GALLERY__",if plan["layout"]=="gallery"{"true"}else{"false"});
 let manifest=format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{namespace}"><application android:label="{}" android:theme="@android:style/Theme.Material.Light.NoActionBar" android:allowBackup="false"><activity android:name=".MainActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity></application></manifest>"#,escape(title));
 let android=vec![file(format!("{path}{class}.java"),format!("package {namespace};\n{java}"),"java"),file(format!("{path}MainActivity.java"),activity,"java"),file("app/src/main/AndroidManifest.xml".into(),manifest,"xml"),file("app/build.gradle".into(),format!("plugins {{ id 'com.android.application' }}\nandroid {{ namespace '{namespace}'\n compileSdk 35\n defaultConfig {{ applicationId '{namespace}'\n minSdk 26\n targetSdk 35\n versionCode 1\n versionName '1.0' }}\n compileOptions {{ sourceCompatibility JavaVersion.VERSION_17; targetCompatibility JavaVersion.VERSION_17 }} }}\n"),"gradle"),file("build.gradle".into(),"plugins { id 'com.android.application' version '8.7.3' apply false }\n".into(),"gradle"),file("settings.gradle".into(),"pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS); repositories { google(); mavenCentral() } }\nrootProject.name = 'GeneratedRecordIndex'\ninclude ':app'\n".into(),"gradle")];
 let android=json!({"schema":"asterion.control.generated-record-index-android/1","namespace":namespace,"generatedFiles":android,"actualCompilationObserved":false,"actualDeviceExecutionObserved":false,"publicationAuthorized":false});
 files.shrink_to_fit();Ok((files,android))
}
pub(super) fn invent(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().ok_or("E_SOURCE: original index objective")?;let root=q["sourceRoot"].as_str().ok_or("E_SOURCE: original index source root")?;
 let Some(contract)=derive(objective,root)?else{return Ok(json!({"state":"record-index-objective-unresolved","complete":false,"generalEngineeringQualified":false}));};
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let estimate=resident_bytes(&contract)?.saturating_mul(4).saturating_add((contract["recordFields"].as_array().unwrap().len()as u64).saturating_mul(1024).saturating_mul(2048)).saturating_add(4<<20);
 if estimate>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":estimate}}));}
 let mut comparison=vec![];for indexed in [false,true]{
  let a=test_strategy(&contract,64,indexed,c)?;let b=test_strategy(&contract,256,indexed,c)?;
  comparison.push(json!({"strategy":if indexed{"inverted-index"}else{"scan"},"fit":a,"selection":b,"selectionWork":a["primitiveWork"].as_u64().unwrap()+b["primitiveWork"].as_u64().unwrap()}));
 }
 for key in ["fit","selection"]{if comparison[0][key]["queryResultsDigest"]!=comparison[1][key]["queryResultsDigest"]{return Err("E_INVARIANT: generated indexing strategy semantic mismatch".into());}}
 let winner=comparison.iter().min_by_key(|r|r["selectionWork"].as_u64().unwrap()).unwrap();
 let indexed=winner["strategy"]=="inverted-index";
 let final_assessment=test_strategy(&contract,1024,indexed,c)?;
 let fingerprint=digest("control.original.record.index.mechanism",&json!({"objective":objective,"sourceRoot":root,"contract":contract,"selectedStrategy":winner["strategy"]}))?;
 let (files,android)=emit(&contract,&fingerprint,indexed)?;
 let result=json!({"schema":"asterion.control.index-mechanism-invention/1","state":"native-indexed-catalog-source-proposed","complete":true,"objectiveComplete":false,"originalObjective":objective,"sourceRoot":root,"contract":contract,"mechanismDigest":fingerprint,"nativeProspectiveAssessment":{"candidateStrategies":comparison,"selectedStrategy":winner["strategy"],"candidateFrozenBeforeFinalEvaluation":true,"finalGeneratedEvaluation":final_assessment,"independentlyAuthoredEvaluationEstablished":false},"generatedFiles":files,"androidCandidate":android,"provenance":{"reusedInfrastructure":"native generic typed record parsing, scan and inverted index candidate operations, generic Java/Python durable backends, interface primitives and local loopback adapter","generatedMechanism":"source-derived field shape, search relation, data index strategy selected by actual native work and prospective cases, cross-language source and connected search-first workspace","algorithmProvidedByOwner":false,"domainSpecificImplementationTemplateCopied":false,"originalApplicationFrameworkUsed":false,"hostExecutionObserved":false,"androidDeviceExecuted":false},"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false});
 let required=resident_bytes(&result)?.saturating_mul(2);if required>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":required}}));}Ok(result)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn original_fields_derive_a_new_index_schema_and_native_strategy_instead_of_domain_generator(){
  let c=AtomicBool::new(false);let goal="Build a persistent research collection. Each note record has title, topic, labels as multiple text values, and source. Search title, topic and labels by words. Add, update and remove records. Retain records across restarts. Show a compact list with record details.";
  let q=json!({"objective":goal,"sourceRoot":"original/record-index","grant":{"memoryBytes":128<<20}});
  let r=invent(&q,&c).unwrap();assert_eq!(r["state"],"native-indexed-catalog-source-proposed");assert_eq!(r["contract"]["searchableFields"],json!(["title","topic","labels"]));assert_eq!(r["nativeProspectiveAssessment"]["selectedStrategy"],"inverted-index");assert_eq!(r["contract"]["interfacePlan"]["layout"],"list");assert_eq!(r["androidCandidate"]["generatedFiles"].as_array().unwrap().len(),6);
 }
}
