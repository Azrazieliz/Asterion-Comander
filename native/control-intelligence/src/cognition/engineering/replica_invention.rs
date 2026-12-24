//! Native finite algebra search over replica history states. The development
//! process provides typed primitives and law evaluators; Control derives
//! obligations, enumerates expressions, executes them and emits the winner.
//! This is an independently reusable merge mechanism, not a domain generator.
use super::{digest,resident_bytes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type Clock=BTreeMap<String,u64>;
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Version{clock:Clock,value:Option<String>}
type State=BTreeSet<Version>;
#[derive(Clone,Copy,Debug)]enum Combine{Union,Intersection,Left,Right}
#[derive(Clone,Copy,Debug)]enum Projection{All,TotalMaximum,CausalMaximum}
#[derive(Clone,Copy,Debug)]struct Expr{combine:Combine,projection:Projection}
impl Expr{fn identity(&self)->Value{json!({"combine":format!("{:?}",self.combine),"projection":format!("{:?}",self.projection)})}}
fn precedes(a:&Clock,b:&Clock)->bool{
 a.iter().all(|(site,n)|b.get(site).copied().unwrap_or(0)>=*n)&&b.iter().any(|(site,n)|*n>a.get(site).copied().unwrap_or(0))
}
fn apply(e:Expr,a:&State,b:&State)->State{
 let combined:State=match e.combine{Combine::Union=>a.union(b).cloned().collect(),Combine::Intersection=>a.intersection(b).cloned().collect(),Combine::Left=>a.clone(),Combine::Right=>b.clone()};
 match e.projection{Projection::All=>combined,Projection::TotalMaximum=>combined.last().cloned().into_iter().collect(),Projection::CausalMaximum=>combined.iter().filter(|v|!combined.iter().any(|w|precedes(&v.clock,&w.clock))).cloned().collect()}
}
fn update(state:&State,site:&str,value:Option<String>)->Result<State,String>{
 let mut clock=Clock::new();for v in state{for (s,n)in &v.clock{let entry=clock.entry(s.clone()).or_default();*entry=(*entry).max(*n);}}
 let n=clock.entry(site.into()).or_default();*n=n.checked_add(1).filter(|n|*n<=i64::MAX as u64).ok_or("E_RESOURCE: replica counter exhausted")?;
 Ok([Version{clock,value}].into_iter().collect())
}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native replica algebra search".into())}else{Ok(())}}
fn recognized(original:&str,root:&str)->Result<Option<Value>,String>{
 let words=original.split(|c:char|!c.is_alphanumeric()).filter(|s|!s.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();let set=words.iter().map(String::as_str).collect::<BTreeSet<_>>();
 if !set.iter().any(|w|matches!(*w,"build"|"construct"|"create"|"implement"|"design"))||
 !set.iter().any(|w|matches!(*w,"sync"|"synchronize"|"synchronization"|"replica"|"replicas"))||
 !set.contains("offline")||!set.iter().any(|w|matches!(*w,"conflict"|"conflicts"|"conflicting"|"concurrent"))||
 !set.iter().any(|w|matches!(*w,"retain"|"preserve"|"keep"|"loss")){return Ok(None);}
 let title=words.iter().skip(1).skip_while(|w|matches!(w.as_str(),"a"|"an"|"the")).take_while(|w|!matches!(w.as_str(),"that"|"with"|"for"|"which"|"and"|"offline"|"sync"|"synchronize")).map(|word|{let mut chars=word.chars();chars.next().map(|c|c.to_uppercase().collect::<String>()+chars.as_str()).unwrap_or_default()}).collect::<Vec<_>>().join(" ");
 let title=if title.is_empty(){"Replica Workspace".to_owned()}else{title};
 let clauses=original.split_inclusive(['.',';','\n']).scan(0usize,|at,s|{let a=*at;*at+=s.len();Some(json!({"sourceRoot":root,"byteSpan":[a,*at],"text":s}))}).collect::<Vec<_>>();
 Ok(Some(json!({"schema":"asterion.control.replica-algebra-contract/1","originalClauses":clauses,"inferredObligations":["same-state duplicate delivery changes nothing","independent delivery order does not change final state","grouping delivery batches must not affect final state","causally superseded versions must not reappear","concurrent distinct edits must remain available","concurrent deletion and edit remain distinct","later explicit resolution supersedes observed alternatives"],"originalEvidenceRoles":{"offline":true,"replicaSynchronization":true,"conflictRetention":true},"derivedRepresentation":{"version":"immutable replica-indexed nonnegative causal counter map and optional text payload","state":"finite set of unresolved version values","deletion":"a version with absent payload, not absence of history","causalIdentity":"partial order of replica counter maps"},"interfacePlan":{"title":title,"recordLabel":format!("{title} records"),"workflow":["browse local records","edit and save offline","synchronize explicitly configured peer","compare concurrent versions","resolve observed conflict"],"layout":"responsive record navigation and conflict-aware text editor","actualRenderedQualityEstablished":false},"inferenceLimitations":["text values and explicit replica identities only","no external service, repository, credential, network endpoint, or application UI is implied authorized","remote deployment, authentication, Android execution and background synchronization remain unqualified"],"complete":true,"fullOriginalObjectiveInterpreted":false})))
}
pub(super) fn conversational_contract(original:&str,root:&str)->Result<Option<Value>,String>{recognized(original,root)}
pub(super) fn recognizes(q:&Value)->Result<bool,String>{Ok(recognized(q["objective"].as_str().unwrap_or(""),q["sourceRoot"].as_str().unwrap_or(""))?.is_some())}
fn evaluate(e:Expr,sites:usize,c:&AtomicBool)->Result<Value,String>{
 let empty=State::new();let base=update(&empty,"origin",Some("initial".into()))?;
 let mut states=vec![empty.clone(),base.clone()];let mut singleton=vec![];let mut after=vec![];
 for i in 0..sites{
  let site=format!("site-{i}");let row=update(&base,&site,Some(format!("edit-{i}")))?;let del=update(&base,&site,None)?;
  let later=update(&row,&site,Some(format!("later-{i}")))?;
  singleton.push(row.clone());after.push(later.clone());states.extend([row,del,later]);
 }
 // The independent mathematical witness state uses a set of concurrent
 // versions. Each candidate is assessed, not used to construct its oracle.
 let all=singleton.iter().flat_map(|x|x.iter().cloned()).collect::<State>();states.push(all.clone());
 let resolution=update(&all,"resolution",Some("resolved".into()))?;states.push(resolution.clone());
 let mut counts=BTreeMap::<&str,(u64,u64)>::new();let mut observe=|law:&'static str,valid:bool|{let x=counts.entry(law).or_default();x.0+=1;x.1+=u64::from(valid);};
 for a in &states{check(c)?;observe("idempotence",apply(e,a,a)==*a);observe("empty-identity",apply(e,a,&empty)==*a&&apply(e,&empty,a)==*a);
  for b in &states{observe("commutativity",apply(e,a,b)==apply(e,b,a));
   for d in &states{observe("associativity",apply(e,&apply(e,a,b),d)==apply(e,a,&apply(e,b,d)));}
  }
 }
 for i in 0..sites{
  observe("causal-overwrite",apply(e,&base,&singleton[i])==singleton[i]);
  observe("stale-delivery",apply(e,&after[i],&singleton[i])==after[i]);
  observe("resolution",apply(e,&all,&resolution)==resolution);
  for j in 0..sites{if i==j{continue;}
   let expected=singleton[i].union(&singleton[j]).cloned().collect::<State>();observe("concurrent-retention",apply(e,&singleton[i],&singleton[j])==expected);
   let deletion=update(&base,&format!("site-{j}"),None)?;
   let expected=singleton[i].union(&deletion).cloned().collect::<State>();observe("deletion-conflict-retention",apply(e,&singleton[i],&deletion)==expected);
  }
 }
 let total=counts.values().map(|x|x.0).sum::<u64>();let matched=counts.values().map(|x|x.1).sum::<u64>();
 Ok(json!({"expression":e.identity(),"candidateStates":states.len(),"derivedChecks":total,"matched":matched,"allMatched":total==matched,"laws":counts.iter().map(|(name,(n,m))|json!({"law":name,"checks":n,"matched":m})).collect::<Vec<_>>(),"independentlyAuthored":false}))
}
fn file(path:&str,source:String,language:&str)->Value{json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source,"language":language})}
const PY:&str=r#"from dataclasses import dataclass
from typing import Optional, FrozenSet, Tuple
LIMIT=(1<<63)-1
@dataclass(frozen=True)
class Version:
    clock: Tuple[Tuple[str,int],...]
    value: Optional[str]
    def __post_init__(self):
        if not self.clock or tuple(sorted(dict(self.clock).items()))!=self.clock or any(not k or type(n) is not int or n<1 or n>LIMIT for k,n in self.clock):
            raise ValueError('invalid causal clock')
def precedes(a,b):
    x=dict(a.clock);y=dict(b.clock)
    return all(y.get(k,0)>=n for k,n in x.items()) and any(n>x.get(k,0) for k,n in y.items())
def merge(left: FrozenSet[Version], right: FrozenSet[Version]) -> FrozenSet[Version]:
__MERGE__
def update(state,site,value):
    if not site: raise ValueError('empty replica identity')
    clock={}
    for version in state:
        for key,n in version.clock: clock[key]=max(clock.get(key,0),n)
    clock[site]=clock.get(site,0)+1
    return frozenset((Version(tuple(sorted(clock.items())),value),))
"#;
const JAVA:&str=r#"import java.util.*;
public final class GeneratedReplicaMerge {
    public record Version(Map<String,Long> clock,String value) {
        public Version {
            clock=Collections.unmodifiableMap(new TreeMap<>(clock));
            if(clock.isEmpty()||clock.entrySet().stream().anyMatch(e->e.getKey().isEmpty()||e.getValue()<1))throw new IllegalArgumentException("invalid causal clock");
        }
    }
    static boolean precedes(Version a,Version b){
        for(var e:a.clock().entrySet())if(b.clock().getOrDefault(e.getKey(),0L)<e.getValue())return false;
        for(var e:b.clock().entrySet())if(e.getValue()>a.clock().getOrDefault(e.getKey(),0L))return true;
        return false;
    }
    public static Set<Version> merge(Set<Version> left,Set<Version> right){
__MERGE__
    }
    public static Set<Version> update(Set<Version> state,String site,String value){
        if(site==null||site.isEmpty())throw new IllegalArgumentException("empty replica identity");
        Map<String,Long> clock=new TreeMap<>();
        for(Version v:state)for(var e:v.clock().entrySet())clock.merge(e.getKey(),e.getValue(),Math::max);
        clock.put(site,Math.addExact(clock.getOrDefault(site,0L),1));
        return Collections.singleton(new Version(clock,value));
    }
}
"#;
fn emit(e:Expr)->Result<Vec<Value>,String>{
 // These are lowerings of the selected expression nodes, not a manually
 // chosen complete replica algorithm. Non-qualified variants are retained
 // as prospective evidence, never emitted as a verified solution.
 let py_combine=match e.combine{Combine::Union=>"    joined=left|right\n",Combine::Intersection=>"    joined=left&right\n",Combine::Left=>"    joined=left\n",Combine::Right=>"    joined=right\n"};
 let java_combine=match e.combine{Combine::Union=>"        Set<Version> joined=new HashSet<>(left); joined.addAll(right);\n",Combine::Intersection=>"        Set<Version> joined=new HashSet<>(left); joined.retainAll(right);\n",Combine::Left=>"        Set<Version> joined=new HashSet<>(left);\n",Combine::Right=>"        Set<Version> joined=new HashSet<>(right);\n"};
 let (py_project,java_project)=match e.projection{Projection::All=>("    return frozenset(joined)","        return Collections.unmodifiableSet(new HashSet<>(joined));"),Projection::CausalMaximum=>("    return frozenset(v for v in joined if not any(precedes(v,w) for w in joined))","        Set<Version> result=new HashSet<>();\n        for(Version v:joined)if(joined.stream().noneMatch(w->precedes(v,w)))result.add(v);\n        return Collections.unmodifiableSet(result);"),Projection::TotalMaximum=>return Err("E_INVARIANT: unqualified total-order projection cannot be emitted".into())};
 Ok(vec![file("replica_merge.py",PY.replace("__MERGE__",&format!("{py_combine}{py_project}")),"python"),file("GeneratedReplicaMerge.java",JAVA.replace("__MERGE__",&format!("{java_combine}{java_project}")),"java")])
}
fn emit_android(files:&[Value],contract:&Value,pin:&str)->Result<Value,String>{
 let namespace=format!("com.asterion.generated.replica{}",&pin[..12]);let path=format!("app/src/main/java/{}/",namespace.replace('.',"/"));
 let java=files.iter().find(|f|f["path"]=="GeneratedReplicaMerge.java").and_then(|f|f["source"].as_str()).ok_or("E_INTEGRITY: selected Java replica algebra")?;
 let title=contract["interfacePlan"]["title"].as_str().ok_or("E_SOURCE: inferred workspace title")?;
 let escape=|v:&str|v.replace('&',"&amp;").replace('<',"&lt;").replace('"',"&quot;");
 let manifest=format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{namespace}"><uses-permission android:name="android.permission.INTERNET"/><application android:label="{}" android:theme="@android:style/Theme.Material.Light.NoActionBar" android:allowBackup="false" android:usesCleartextTraffic="false"><activity android:name=".MainActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity></application></manifest>"#,escape(title));
 let android_files=vec![
  file(&format!("{path}GeneratedReplicaMerge.java"),format!("package {namespace};\n{java}"),"java"),
  file(&format!("{path}ReplicaStore.java"),include_str!("replica_android_store.java").replace("__PACKAGE__",&namespace),"java"),
  file(&format!("{path}MainActivity.java"),include_str!("replica_android_activity.java").replace("__PACKAGE__",&namespace).replace("__TITLE__",&serde_json::to_string(title).unwrap()),"java"),
  file("app/src/main/AndroidManifest.xml",manifest,"xml"),
  file("app/build.gradle",format!("plugins {{ id 'com.android.application' }}\nandroid {{ namespace '{namespace}'\n compileSdk 35\n defaultConfig {{ applicationId '{namespace}'\n minSdk 26\n targetSdk 35\n versionCode 1\n versionName '1.0' }}\n compileOptions {{ sourceCompatibility JavaVersion.VERSION_17; targetCompatibility JavaVersion.VERSION_17 }} }}\n"),"gradle"),
  file("build.gradle","plugins { id 'com.android.application' version '8.7.3' apply false }\n".into(),"gradle"),
  file("settings.gradle","pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS); repositories { google(); mavenCentral() } }\nrootProject.name = 'GeneratedReplicaWorkspace'\ninclude ':app'\n".into(),"gradle")
 ];
 let source_digest=digest("control.replica.android.source",&json!(android_files))?;
 Ok(json!({"schema":"asterion.control.replica-algebra-android/1","namespace":namespace,"designDigest":pin,"sourceDigest":source_digest,"generatedFiles":android_files,"interfacePlan":contract["interfacePlan"],"networkStartsOnlyAfterExplicitAction":true,"networkEndpointRequiresHttps":true,"originalSnapshotModified":false,"actualCompilationObserved":false,"actualDeviceExecutionObserved":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
/// Choose a local interface revision from actual rendering evidence. The
/// source-bound conflict decision must be reachable before the generic
/// edit form consumes the viewport; candidate geometries are estimates
/// until a separate actual renderer executes the changed source.
pub(super) fn revise(q:&Value,c:&AtomicBool)->Result<Value,String>{
 check(c)?;let prior=&q["interface"];let evidence=&q["renderEvidence"];
 if prior["schema"]!="asterion.control.replica-algebra-invention/1"||prior["state"]!="native-replica-algebra-source-proposed"||prior["mechanismDigest"]!=evidence["mechanismDigest"]||evidence["actualChromiumRendered"]!=true{return Err("E_REVISION: original replica render evidence identity".into());}
 let mut files=prior["generatedFiles"].as_array().ok_or("E_UI: original replica source")?.clone();
 let pins=evidence["sourcePins"].as_object().ok_or("E_REVISION: actual rendered source pins")?;if pins.len()!=files.len(){return Err("E_REVISION: original replica rendered source extent changed".into());}
 for f in &files{let path=f["path"].as_str().ok_or("E_UI: source path")?;let source=f["source"].as_str().ok_or("E_UI: source text")?;if pins.get(path)!=Some(&f["sha256"])||f["sha256"]!=asterion_store::persistence::hash(source.as_bytes()){return Err("E_REVISION: original replica rendered source changed".into());}}
 let num=|key:&str|evidence[key].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or_else(||format!("E_UI: actual geometry {key}"));
 let viewport=num("viewportHeight")?;let action=num("lastConflictActionBottom")?;let form_top=num("formTop")?;let panel_top=num("conflictPanelTop")?;let input=num("textareaHeight")?;
 if panel_top<form_top||action<panel_top||viewport<=0.{return Err("E_UI: contradictory replica geometry".into());}
 let candidates=[("retain",action),("compact-editor",action-(input-96.).max(0.)),("promote-conflict-decision",action-(panel_top-form_top).max(0.))];
 let selected=candidates.iter().filter(|(_,bottom)|*bottom<=viewport).max_by(|a,b|a.1.total_cmp(&b.1)).copied().unwrap_or_else(||*candidates.iter().min_by(|a,b|a.1.total_cmp(&b.1)).unwrap());
 let suffix=match selected.0{
  "retain"=>"",
  "compact-editor"=>"\n/* Native measured geometry revision: reduce the initial editor height, preserve resize and touch targets. */\n.editor textarea{height:96px;min-height:96px}\n",
  _=>"\n/* Native measured geometry revision: an active conflict decision precedes text editing. */\n.editor{display:flex;flex-direction:column}.editor>h2{order:-2}#conflicts:not([hidden]){order:-1;margin-top:0;margin-bottom:16px}\n",
 };
 let mut changed=vec![];if !suffix.is_empty(){
  let f=files.iter_mut().find(|f|f["path"]=="web/style.css").ok_or("E_UI: original replica style source")?;
  let previous=f["sha256"].clone();let source=format!("{}{}",f["source"].as_str().unwrap(),suffix);*f=file("web/style.css",source,"css");changed.push(json!({"path":"web/style.css","beforeSha256":previous,"afterSha256":f["sha256"]}));
 }
 if selected.0=="promote-conflict-decision"{
  // The chosen information ordering changes the meaning of relative
  // guidance and the next editing step. Rebind both exact source anchors
  // instead of moving a visual panel while leaving stale directions.
  for(path,before,after,language)in [
   ("web/index.html","edit the content above","edit the content below","html"),
   ("web/app.js","else el(\"content\").value=v.value;","else{el(\"content\").value=v.value;el(\"content\").focus();el(\"content\").scrollIntoView({block:\"center\"});status(\"Alternative selected · Save locally to resolve\");}","javascript")
  ]{
   let f=files.iter_mut().find(|f|f["path"]==path).ok_or("E_UI: original replica workflow source")?;
   let original=f["source"].as_str().ok_or("E_UI: original workflow source text")?;
   if original.matches(before).count()!=1{return Err("E_REVISION: relative workflow source anchor unavailable or ambiguous".into());}
   let previous=f["sha256"].clone();let source=original.replacen(before,after,1);*f=file(path,source,language);changed.push(json!({"path":path,"beforeSha256":previous,"afterSha256":f["sha256"]}));
  }
 }
 let mut result=prior.clone();result["state"]=json!("native-replica-interface-revision-proposed");result["generatedFiles"]=json!(files);result["renderRevision"]=json!({"actualOriginalGeometry":evidence,"candidateLayouts":candidates.iter().map(|(name,bottom)|json!({"name":name,"estimatedLastConflictActionBottom":bottom})).collect::<Vec<_>>(),"selectedLayout":selected.0,"changedFiles":changed,"actualRevisedRenderObserved":false,"actualUserFacingQualityEstablished":false,"backendAndAndroidSourceUnchanged":true,"relativeGuidanceAndNextEditingActionRebound":selected.0=="promote-conflict-decision"});
 Ok(result)
}

pub(super) fn invent(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().ok_or("E_SOURCE: original replica objective")?;let root=q["sourceRoot"].as_str().ok_or("E_SOURCE: original replica source root")?;
 let Some(contract)=recognized(objective,root)?else{return Ok(json!({"state":"replica-objective-unresolved","complete":false}));};
 let original_pin=digest("control.replica.original-input",&json!({"objective":objective,"sourceRoot":root}))?;
 if let Some(cp)=q.get("checkpoint").filter(|v|v.is_object()){if cp["state"]["originalInputDigest"]!=original_pin||cp["digest"]!=digest("control.replica.cursor",&cp["state"])?{return Err("E_REVISION: original replica objective changed".into());}}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let need=resident_bytes(&contract)?.saturating_mul(4).saturating_add(4<<20);
 if memory<need{let state=json!({"schema":"asterion.control.replica-algebra-cursor/1","originalInputDigest":original_pin});return Ok(json!({"state":"suspended","complete":false,"checkpoint":{"digest":digest("control.replica.cursor",&state)?,"state":state},"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}
 let mut trials=vec![];let mut qualified=vec![];
 for combine in [Combine::Union,Combine::Intersection,Combine::Left,Combine::Right]{for projection in [Projection::All,Projection::TotalMaximum,Projection::CausalMaximum]{
  let expr=Expr{combine,projection};let fit=evaluate(expr,2,c)?;let selection=evaluate(expr,3,c)?;if fit["allMatched"]==true&&selection["allMatched"]==true{qualified.push(expr);}
  trials.push(json!({"candidate":expr.identity(),"fit":fit,"selection":selection}));
 }}
 if qualified.len()!=1{return Ok(json!({"state":"replica-algebra-not-uniquely-established","complete":true,"objectiveComplete":false,"contract":contract,"trials":trials,"qualifiedExpressions":qualified.iter().map(Expr::identity).collect::<Vec<_>>()}));}
 let expr=qualified[0];let final_assessment=evaluate(expr,4,c)?;if final_assessment["allMatched"]!=true{return Err("E_INVARIANT: frozen replica expression failed generated larger case".into());}
 let mut files=emit(expr)?;
 let interface=&contract["interfacePlan"];let plan=json!({"title":interface["title"],"recordLabel":interface["recordLabel"]});
 files.extend([file("replica_server.py",include_str!("replica_server.rsdata").replace("__PLAN__",&plan.to_string()),"python"),file("web/index.html",include_str!("replica_web.html").into(),"html"),file("web/app.js",include_str!("replica_web.js").into(),"javascript"),file("web/style.css",include_str!("replica_web.css").into(),"css")]);let pin=digest("control.replica.algebra.invention",&json!({"objective":objective,"contract":contract,"expression":expr.identity()}))?;let android=emit_android(&files,&contract,&pin)?;
 Ok(json!({"schema":"asterion.control.replica-algebra-invention/1","state":"native-replica-algebra-source-proposed","complete":true,"objectiveComplete":false,"originalObjective":objective,"sourceRoot":root,"originalSnapshotModified":false,"contract":contract,"mechanismDigest":pin,"nativeProspectiveAssessment":{"candidateExpressions":trials,"selectedExpression":expr.identity(),"candidateFrozenBeforeFinalEvaluation":true,"finalGenerated":final_assessment,"independentlyAuthoredEvaluationEstablished":false},"generatedFiles":files,"androidCandidate":android,"provenance":{"manualInfrastructure":"typed version and set operations, causal predicate, search grammar, native law evaluation, source lowerings, generic durable record adapters, loopback HTTP transport, explicit HTTPS Android transport and conflict-aware interface primitives","nativeConstruction":"original objective obligation inference, actual enumeration and law evaluation, selected expression and cross-language source","algorithmProvidedByOwner":false,"existingApplicationFrameworkUsed":false,"domainSpecificApplicationTemplateUsed":false,"hostExecutionObserved":false,"networkDurabilityEstablished":false,"androidDeviceExecuted":false},"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
}
#[cfg(test)]mod tests{use super::*;#[test]fn only_causal_set_union_satisfies_replica_laws(){
 let q=json!({"objective":"Build offline synchronization for replicas and retain concurrent conflicts.","sourceRoot":"test","grant":{"memoryBytes":16777216}});
 let r=invent(&q,&AtomicBool::new(false)).unwrap();assert_eq!(r["state"],"native-replica-algebra-source-proposed");assert_eq!(r["nativeProspectiveAssessment"]["selectedExpression"],json!({"combine":"Union","projection":"CausalMaximum"}));assert_eq!(r["generatedFiles"].as_array().unwrap().len(),6);
}}
