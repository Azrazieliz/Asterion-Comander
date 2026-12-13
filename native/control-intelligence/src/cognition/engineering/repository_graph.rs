//! Revision-bound engineering investigation built on the existing native source
//! scanner. Lexical alternatives remain alternatives; coverage correlation does
//! not become a causal proof or authority to publish a repair.
use super::{digest,encode,required};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};

const SCHEMA:&str="asterion.control.repository-analysis/1";
const DOMAIN:&str="control.engineering.repository-analysis";
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn raw(value:&str)->String{super::python_source::raw_digest(value)}
fn path_ok(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&path.split('/').all(|part|!part.is_empty()&&part!="."&&part!="..")}
fn file_id(path:&str)->String{format!("file:{path}")}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Unit{path:String,language:String,source:String,#[serde(default)]sha256:String,#[serde(default)]source_root:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Location{path:String,sha256:String,#[serde(default)]symbol_id:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Link{id:String,kind:String,from:Location,to:Location,source_root:String,receipt:String,receipt_sha256:String,partition:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Trace{id:String,source_root:String,repository_revision:String,partition:String,outcome:String,coverage:Vec<Location>,receipt:String,receipt_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Change{path:String,expected_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Node{id:String,path:String,name:String,kind:String,source_sha256:String,source_root:String,byte_start:usize,byte_end:usize,parent:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Edge{from:String,to:String,kind:String,evidence:Value}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct Coverage{passed:BTreeSet<String>,failed:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{
    schema:String,repository:String,revision:String,snapshot:String,units:Vec<Unit>,reports:BTreeMap<String,Value>,
    nodes:BTreeMap<String,Node>,names:BTreeMap<String,Vec<String>>,aliases:BTreeMap<String,Vec<String>>,calls:Vec<Value>,dependencies:Vec<Value>,edges:Vec<Edge>,reverse:BTreeMap<String,Vec<usize>>,
    links:Vec<Link>,changes:Vec<Change>,traces:Vec<Trace>,coverage:BTreeMap<String,Coverage>,diagnostics:Vec<Value>,
    phase:String,unit_cursor:usize,call_cursor:usize,candidate_cursor:usize,link_cursor:usize,trace_cursor:usize,
    impacted:BTreeSet<String>,impact_frontier:VecDeque<String>,impact_scan:Option<(String,usize)>,
    work:u64,reused_units:u64,parsed_units:u64,
}
fn snapshot(repository:&str,revision:&str,units:&[Unit])->Result<String,String>{
    let pins=units.iter().map(|u|(&u.path,(&u.language,&u.sha256,&u.source_root))).collect::<BTreeMap<_,_>>();
    digest("control.engineering.repository-snapshot",&json!({"repository":repository,"revision":revision,"pins":pins}))
}
fn seal(state:&State)->Result<Value,String>{let value=encode(state)?;Ok(json!({"state":value,"digest":digest(DOMAIN,&value)?}))}
fn open(value:&Value)->Result<State,String>{
    if value["digest"]!=digest(DOMAIN,&value["state"])?{return Err("E_INTEGRITY: repository analysis continuation".into());}
    let state:State=decode(&value["state"],"repository analysis continuation")?;
    if state.schema!=SCHEMA||state.snapshot!=snapshot(&state.repository,&state.revision,&state.units)?
        ||state.unit_cursor>state.units.len()||state.call_cursor>state.calls.len()||state.link_cursor>state.links.len()||state.trace_cursor>state.traces.len()
        ||!matches!(state.phase.as_str(),"units"|"calls"|"links"|"impact"|"traces"|"complete"){
        return Err("E_CONTINUATION: repository revision or phase cursor".into());
    }
    for unit in &state.units{if !path_ok(&unit.path)||unit.sha256!=raw(&unit.source){return Err("E_REVISION: repository source pin".into());}}
    if state.edges.iter().any(|e|!state.nodes.contains_key(&e.from)||!state.nodes.contains_key(&e.to))
        ||state.reverse.values().flatten().any(|&i|i>=state.edges.len())
        ||state.impacted.iter().chain(&state.impact_frontier).any(|id|!state.nodes.contains_key(id)){
        return Err("E_CONTINUATION: repository graph reference".into());
    }Ok(state)
}
fn location(units:&[Unit],nodes:&BTreeMap<String,Node>,at:&Location)->Result<String,String>{
    let unit=units.iter().find(|u|u.path==at.path).ok_or("E_SCOPE: trace/dependency path is absent from the source snapshot")?;
    if unit.sha256!=at.sha256{return Err("E_REVISION: trace/dependency source differs from the analyzed bytes".into());}
    let id=at.symbol_id.clone().unwrap_or_else(||file_id(&at.path));
    if nodes.get(&id).is_none_or(|node|node.path!=at.path||node.source_sha256!=at.sha256){return Err("E_SCOPE: trace/dependency symbol is absent from its exact source".into());}Ok(id)
}
fn admitted_evidence(partition:&str,source:&str,receipt:&str,pin:&str)->Result<(),String>{
    if !matches!(partition,"acquisition"|"development"|"observation"){
        return Err("E_EVALUATION: protected/held-out evaluation material cannot enter engineering diagnosis".into());
    }
    if source.is_empty()||receipt.is_empty()||pin!=raw(receipt){return Err("E_PROVENANCE: source-bound exact original report bytes and matching SHA-256 required".into());}Ok(())
}
fn start(q:&Value)->Result<State,String>{
    let repository=super::nonempty(q,"repository")?;let revision=super::nonempty(q,"revision")?;
    let mut units:Vec<Unit>=decode(required(q,"files")?,"exact repository source units")?;if units.is_empty(){return Err("E_INPUT: repository source units required".into());}
    let mut paths=BTreeSet::new();
    for unit in &mut units{
        if !path_ok(&unit.path)||!paths.insert(unit.path.clone()){return Err("E_SCOPE: unique canonical repository paths required".into());}
        let actual=raw(&unit.source);if !unit.sha256.is_empty()&&unit.sha256!=actual{return Err("E_REVISION: source SHA-256 mismatch".into());}unit.sha256=actual;
        unit.language=unit.language.to_lowercase();if unit.source_root.is_empty(){unit.source_root=format!("repository:{repository}:{}@{}",unit.path,unit.sha256);}
    }
    let snapshot=snapshot(&repository,&revision,&units)?;
    let changes:Vec<Change>=decode(q.get("changes").unwrap_or(&json!([])),"proposed source changes")?;
    let mut changed=BTreeSet::new();
    for change in &changes{if !changed.insert(&change.path)||units.iter().find(|u|u.path==change.path).is_none_or(|u|u.sha256!=change.expected_sha256){return Err("E_REVISION: changed source requires an exact current snapshot pin".into());}}
    let links:Vec<Link>=decode(q.get("links").unwrap_or(&json!([])),"original dependency reports")?;
    let traces:Vec<Trace>=decode(q.get("traces").unwrap_or(&json!([])),"original observed execution traces")?;
    let mut ids=BTreeSet::new();
    for link in &links{if link.id.is_empty()||link.kind.is_empty()||!ids.insert(&link.id){return Err("E_ID: distinct original dependency report identities".into());}admitted_evidence(&link.partition,&link.source_root,&link.receipt,&link.receipt_sha256)?;}
    let mut ids=BTreeSet::new();
    for trace in &traces{
        if trace.id.is_empty()||trace.repository_revision!=revision||!ids.insert(&trace.id)||!matches!(trace.outcome.as_str(),"pass"|"fail"){
            return Err("E_REVISION: exact-revision distinct observed pass/fail trace identities required".into());
        }
        admitted_evidence(&trace.partition,&trace.source_root,&trace.receipt,&trace.receipt_sha256)?;
    }
    let mut reports=BTreeMap::new();
    if let Some(prior)=q.get("prior"){
        let prior=open(prior)?;if prior.repository!=repository{return Err("E_SCOPE: cached repository identity differs".into());}
        for unit in &units{if prior.units.iter().any(|old|old.path==unit.path&&old.sha256==unit.sha256&&old.language==unit.language){
            if let Some(report)=prior.reports.get(&unit.path){reports.insert(unit.path.clone(),report.clone());}
        }}
    }
    Ok(State{schema:SCHEMA.into(),repository,revision,snapshot,units,reports,nodes:BTreeMap::new(),names:BTreeMap::new(),aliases:BTreeMap::new(),calls:vec![],dependencies:vec![],edges:vec![],reverse:BTreeMap::new(),links,changes,traces,coverage:BTreeMap::new(),diagnostics:vec![],
        phase:"units".into(),unit_cursor:0,call_cursor:0,candidate_cursor:0,link_cursor:0,trace_cursor:0,impacted:BTreeSet::new(),impact_frontier:VecDeque::new(),impact_scan:None,work:0,reused_units:0,parsed_units:0})
}
impl State{
    fn edge(&mut self,from:String,to:String,kind:&str,evidence:Value){
        let index=self.edges.len();self.reverse.entry(to.clone()).or_default().push(index);self.edges.push(Edge{from,to,kind:kind.into(),evidence});
    }
    fn unit(&mut self,cancel:&AtomicBool)->Result<(),String>{
        let unit=self.units[self.unit_cursor].clone();let file=file_id(&unit.path);
        let report=if let Some(report)=self.reports.get(&unit.path){self.reused_units+=1;report.clone()}else{
            match crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source","files":[{"path":unit.path,"language":unit.language,"source":unit.source,"revision":self.revision}]}),cancel){
                Ok(report)=>{self.parsed_units+=1;self.reports.insert(unit.path.clone(),report.clone());report},
                Err(error)if error.starts_with("E_CANCELLED")||error.starts_with("E_RESOURCE")=>return Err(error),
                Err(error)=>{self.diagnostics.push(json!({"kind":"unresolved-source-structure","path":unit.path,"sourceSha256":unit.sha256,"detail":error}));json!({"files":[],"calls":[],"dependencies":[]})}
            }
        };
        self.nodes.insert(file.clone(),Node{id:file.clone(),path:unit.path.clone(),name:unit.path.clone(),kind:"source-unit".into(),source_sha256:unit.sha256.clone(),source_root:unit.source_root.clone(),byte_start:0,byte_end:unit.source.len(),parent:None});
        let symbols=report["files"].as_array().and_then(|files|files.first()).and_then(|f|f["symbols"].as_array()).cloned().unwrap_or_default();
        for value in &symbols{
            let scanner_id=super::nonempty(value,"id")?;let name=super::nonempty(value,"name")?;let kind=super::nonempty(value,"kind")?;
            let begin=value["byte_start"].as_u64().ok_or("E_SOURCE: native source span")? as usize;let end=value["byte_end"].as_u64().ok_or("E_SOURCE: native source span")? as usize;
            if begin>end||end>unit.source.len()||!unit.source.is_char_boundary(begin)||!unit.source.is_char_boundary(end){return Err("E_SOURCE: native symbol span does not match exact source bytes".into());}
            // The lexical scanner's historical identity includes a line but
            // not a byte offset. Same-line overloads therefore need distinct
            // source-span identities while retaining every possible owner.
            let id=format!("symbol:{}",digest("control.repository.symbol-span",&json!({"path":unit.path,"sha256":unit.sha256,"begin":begin,"end":end,"name":name,"kind":kind}))?);
            self.aliases.entry(scanner_id).or_default().push(id.clone());
            let node=Node{id:id.clone(),path:unit.path.clone(),name:name.clone(),kind:kind.clone(),source_sha256:unit.sha256.clone(),source_root:unit.source_root.clone(),byte_start:begin,byte_end:end,parent:None};
            if kind=="function"{self.names.entry(name).or_default().push(id.clone());}
            self.nodes.insert(id.clone(),node);self.edge(file.clone(),id,"declares",json!({"sourceRoot":unit.source_root,"sourceSha256":unit.sha256,"certainty":"observed lexical declaration"}));
        }
        for value in &symbols{if let(Some(parent),Some(id))=(value["parent"].as_str(),value["id"].as_str()){
            let parents=self.aliases.get(parent).cloned().unwrap_or_default();let children=self.aliases.get(id).cloned().unwrap_or_default();
            for child in children{for parent in &parents{
                let p=&self.nodes[parent];let c=&self.nodes[&child];
                if parent!=&child&&p.path==c.path&&p.byte_start<c.byte_start&&c.byte_end<=p.byte_end{
                    self.nodes.get_mut(&child).unwrap().parent=Some(parent.clone());self.edge(parent.clone(),child.clone(),"contains",json!({"sourceRoot":unit.source_root,"sourceSha256":unit.sha256,"certainty":"observed lexical enclosure"}));
                }
            }}
        }}
        if let Some(calls)=report["calls"].as_array(){self.calls.extend(calls.iter().cloned());}
        if let Some(dependencies)=report["dependencies"].as_array(){self.dependencies.extend(dependencies.iter().cloned());}
        self.unit_cursor+=1;Ok(())
    }
    fn step(&mut self,cancel:&AtomicBool)->Result<(),String>{
        match self.phase.as_str(){
            "units"=>if self.unit_cursor<self.units.len(){self.unit(cancel)?;}else{self.phase="calls".into();},
            "calls"=>if let Some(call)=self.calls.get(self.call_cursor){
                let names=self.names.get(call["target"].as_str().unwrap_or(""));
                let owners=self.aliases.get(call["caller"].as_str().unwrap_or(""));let target_count=names.map_or(0,Vec::len);
                let pair=if target_count>0{owners.and_then(|rows|rows.get(self.candidate_cursor/target_count)).zip(names.and_then(|rows|rows.get(self.candidate_cursor%target_count))).map(|(from,to)|(from.clone(),to.clone()))}else{None};
                if let Some((caller,target))=pair{
                    let evidence=json!({"invocation":call,"candidateCount":target_count,"callerCandidates":owners.map_or(0,Vec::len),"compilerResolved":false,
                        "certainty":"same-name lexical candidate; imports, overloads, macros, dynamic dispatch and foreign bindings remain unresolved"});
                    self.edge(caller,target,"possible-call",evidence);self.candidate_cursor+=1;
                }else{
                    if names.is_none_or(Vec::is_empty)||owners.is_none_or(Vec::is_empty){self.diagnostics.push(json!({"kind":"unresolved-call","invocation":call}));}
                    self.call_cursor+=1;self.candidate_cursor=0;
                }
            }else{self.phase="links".into();},
            "links"=>if let Some(link)=self.links.get(self.link_cursor).cloned(){
                let from=location(&self.units,&self.nodes,&link.from)?;let to=location(&self.units,&self.nodes,&link.to)?;
                self.edge(from,to,"reported-dependency",json!({"report":link.id,"kind":link.kind,"sourceRoot":link.source_root,"receiptSha256":link.receipt_sha256,
                    "certainty":"original report supplied by authorized host; source/hash binding checked; report truth not independently authenticated"}));self.link_cursor+=1;
            }else{
                let changed=self.changes.iter().map(|c|c.path.as_str()).collect::<BTreeSet<_>>();
                for node in self.nodes.values(){if changed.contains(node.path.as_str()){self.impacted.insert(node.id.clone());self.impact_frontier.push_back(node.id.clone());}}
                self.phase="impact".into();
            },
            "impact"=>if let Some((id,cursor))=self.impact_scan.take(){
                if let Some(&edge)=self.reverse.get(&id).and_then(|rows|rows.get(cursor)){
                    let caller=self.edges[edge].from.clone();if self.impacted.insert(caller.clone()){self.impact_frontier.push_back(caller);}
                    self.impact_scan=Some((id,cursor+1));
                }
            }else if let Some(id)=self.impact_frontier.pop_front(){self.impact_scan=Some((id,0));}else{self.phase="traces".into();},
            "traces"=>if let Some(trace)=self.traces.get(self.trace_cursor){
                let mut covered=BTreeSet::new();
                for at in &trace.coverage{let id=location(&self.units,&self.nodes,at)?;covered.insert(id);covered.insert(file_id(&at.path));}
                for id in covered{let counts=self.coverage.entry(id).or_default();if trace.outcome=="fail"{counts.failed.insert(trace.id.clone());}else{counts.passed.insert(trace.id.clone());}}
                self.trace_cursor+=1;
            }else{self.phase="complete".into();},
            "complete"=>{},_=>return Err("E_CONTINUATION: repository analysis phase".into()),
        }
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: repository investigation work cursor")?;Ok(())
    }
    fn result(&self)->Value{
        let failures=self.traces.iter().filter(|t|t.outcome=="fail").count()as f64;
        let mut suspects=self.coverage.iter().filter(|(_,c)|!c.failed.is_empty()).map(|(id,coverage)|{
            let failed=coverage.failed.len()as f64;let passed=coverage.passed.len()as f64;
            let score=failed/(failures*(failed+passed)).sqrt();
            json!({"node":self.nodes[id],"suspiciousness":score,"failedTraces":coverage.failed,"passingTraces":coverage.passed,
                "withinProposedChangeImpact":self.impacted.contains(id),"causalStatus":"hypothesis from observed coverage; no causal defect proof"})
        }).collect::<Vec<_>>();
        suspects.sort_by(|a,b|b["suspiciousness"].as_f64().unwrap_or(0.).total_cmp(&a["suspiciousness"].as_f64().unwrap_or(0.)).then_with(||a["node"]["id"].as_str().cmp(&b["node"]["id"].as_str())));
        let obligations=self.impacted.iter().map(|id|{
            let coverage=self.coverage.get(id);json!({"node":self.nodes[id],"kind":if coverage.is_some_and(|c|!c.failed.is_empty()){"reproduce-and-discriminate-failure"}else if coverage.is_some_and(|c|!c.passed.is_empty()){"retain-observed-passing-behavior"}else{"acquire-uncovered-regression-evidence"},
                "passingTraceIds":coverage.map(|c|&c.passed),"failingTraceIds":coverage.map(|c|&c.failed),"requires":"independent execution on exact original and candidate source revisions; execution authority remains separate"})
        }).collect::<Vec<_>>();
        let affected=self.impacted.iter().map(|id|self.nodes[id].path.clone()).collect::<BTreeSet<_>>();
        json!({"schema":"asterion.control.repository-investigation/1","repository":self.repository,"revision":self.revision,"snapshotDigest":self.snapshot,
            "sourcePins":self.units.iter().map(|u|json!({"path":u.path,"language":u.language,"sha256":u.sha256,"sourceRoot":u.source_root})).collect::<Vec<_>>(),
            "nodes":self.nodes,"relationships":self.edges,"originalImportDeclarations":self.dependencies,
            "impact":{"changedUnits":self.changes,"affectedUnits":affected,"affectedNodes":self.impacted,"scope":"reverse closure over exact declaration and supplied dependency edges plus every unresolved same-name call alternative","completeForUnknownDynamicDependencies":false},
            "rootCauseHypotheses":suspects,"regressionObligations":obligations,"unresolved":self.diagnostics,
            "traceEvidence":{"accepted":self.traces.len(),"failed":failures as usize,"sources":self.traces.iter().map(|t|json!({"id":t.id,"sourceRoot":t.source_root,"receiptSha256":t.receipt_sha256,"outcome":t.outcome})).collect::<Vec<_>>(),"partition":"acquisition/development/observation only"},
            "attribution":{"native":"source analysis, candidate dependency linking, exact reverse closure and coverage localization","external":"original source bytes and observed execution/dependency reports"},
            "compilerBindingEstablished":false,"defectProven":false,"repairPublicationAuthorized":false,"independentQualification":false})
    }
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if q.get("checkpoint").is_some()&&["files","changes","links","traces","prior"].iter().any(|key|q.get(*key).is_some()){
        return Err("E_REVISION: a saved repository inquiry cannot silently change inputs; start a new pinned inquiry with prior to reuse unchanged source analysis".into());
    }
    let mut state=if let Some(cp)=q.get("checkpoint"){open(cp)?}else{start(q)?};
    for(key,prior)in [("repository",&state.repository),("revision",&state.revision)]{if q.get(key).is_some_and(|v|v.as_str()!=Some(prior)){return Err("E_REVISION: source identity changed under repository continuation".into());}}
    let grant=q.get("grant").unwrap_or(&Value::Null);let steps=grant.get("steps").map_or(Ok(128),|v|v.as_u64().ok_or("E_TYPE: repository work grant"))?;
    let memory=grant.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: repository memory grant"))?;
    let before=state.work;let mut resident=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64*8;let mut blocker=Value::Null;
    while state.phase!="complete"&&state.work-before<steps{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        let scanner=if state.phase=="units"{state.units.get(state.unit_cursor).filter(|u|!state.reports.contains_key(&u.path)).map_or(0,|u|u.source.len()as u64*64)}else{0};
        if resident.saturating_add(scanner)>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(scanner),"basis":"conservative source/index/scanner byte accounting; physical resident memory unqualified"});break;}
        let before_nodes=state.nodes.len();let before_edges=state.edges.len();let old_phase=state.phase.clone();
        match state.step(cancel){Ok(())=>{},Err(error)if error.starts_with("E_CANCELLED")||error.starts_with("E_RESOURCE")=>{blocker=json!({"kind":"resource","detail":error});break;},Err(error)=>return Err(error)}
        if state.nodes.len()!=before_nodes||old_phase!=state.phase||state.phase=="traces"{resident=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64*8;}
        else{resident=resident.saturating_add((state.edges.len()-before_edges)as u64*8192);}
    }
    let complete=state.phase=="complete";
    let report=if complete{state.result()}else{Value::Null};
    Ok(json!({"state":if complete{"analyzed"}else{"suspended"},"complete":complete,"objectiveComplete":false,"report":report,"checkpoint":seal(&state)?,"blocker":blocker,
        "progress":{"phase":state.phase,"workThisGrant":state.work-before,"workTotal":state.work,"parsedUnits":state.parsed_units,"unchangedUnitAnalysesReused":state.reused_units,"nodes":state.nodes.len(),"relationships":state.edges.len(),"previousAnalysisReplayed":0},
        "independentQualification":false,"canonicalWrite":false}))
}

#[cfg(test)]
mod tests{
    use super::*;
    fn files()->Value{json!([
        {"path":"math.rs","language":"rust","source":"pub fn scale(x: i64) -> i64 { x * 2 }\n"},
        {"path":"service.rs","language":"rust","source":"fn serve(x: i64) -> i64 { scale(x) }\n"},
        {"path":"alternate.rs","language":"rust","source":"fn scale(x: i64) -> i64 { x + 9 }\n"}])}
    fn request()->Value{
        let files=files();let math=raw(files[0]["source"].as_str().unwrap());
        json!({"repository":"fixture/repository","revision":"original-revision","files":files,"changes":[{"path":"math.rs","expectedSha256":math}],"grant":{"steps":1,"memoryBytes":134217728}})
    }
    fn finish(mut q:Value)->Value{
        for _ in 0..500{
            let out=execute(&q,&AtomicBool::new(false)).unwrap();if out["complete"]==true{return out;}
            assert!(out["blocker"].is_null(),"{out}");q=json!({"checkpoint":out["checkpoint"],"grant":{"steps":1,"memoryBytes":134217728}});
        }
        panic!("finite repository investigation watchdog");
    }
    #[test]
    fn exact_cross_file_impact_preserves_ambiguous_call_alternatives_and_restart(){
        let q=request();let narrow=finish(q.clone());let mut wide=q;wide["grant"]["steps"]=json!(1000);let wide=finish(wide);
        assert_eq!(narrow["report"],wide["report"]);assert_eq!(narrow["progress"]["workTotal"],wide["progress"]["workTotal"]);
        let report=&narrow["report"];let edges=report["relationships"].as_array().unwrap().iter().filter(|e|e["kind"]=="possible-call").collect::<Vec<_>>();
        assert_eq!(edges.len(),2);assert!(edges.iter().all(|e|e["evidence"]["compilerResolved"]==false));
        assert_eq!(report["impact"]["affectedUnits"],json!(["math.rs","service.rs"]));
        assert_eq!(report["compilerBindingEstablished"],false);assert_eq!(report["defectProven"],false);
        assert!(report["regressionObligations"].as_array().unwrap().iter().all(|row|row["kind"]=="acquire-uncovered-regression-evidence"));
    }
    #[test]
    fn unchanged_units_reuse_native_analysis_across_new_repository_revisions(){
        let first=finish(request());let mut next=request();next["revision"]=json!("new-revision");next["prior"]=first["checkpoint"].clone();
        let cached=finish(next);assert_eq!(cached["progress"]["parsedUnits"],0);assert_eq!(cached["progress"]["unchangedUnitAnalysesReused"],3);
        assert_ne!(cached["report"]["snapshotDigest"],first["report"]["snapshotDigest"]);
        let mut changed=request();changed["revision"]=json!("edited-revision");changed["prior"]=first["checkpoint"].clone();changed["files"][2]["source"]=json!("fn scale(x: i64) -> i64 { x + 10 }\n");
        let updated=finish(changed);assert_eq!(updated["progress"]["parsedUnits"],1);assert_eq!(updated["progress"]["unchangedUnitAnalysesReused"],2);
    }
    #[test]
    fn observed_failure_and_passing_traces_generate_source_bound_regression_obligations(){
        let mut q=request();let pin=raw(q["files"][0]["source"].as_str().unwrap());
        q["traces"]=json!(["pass","fail"].iter().map(|outcome|{
            let receipt=format!("inert development receipt: {outcome}");json!({"id":outcome,"sourceRoot":format!("observed:{outcome}"),"repositoryRevision":"original-revision","partition":"development","outcome":outcome,
                "coverage":[{"path":"math.rs","sha256":pin}],"receiptSha256":raw(&receipt),"receipt":receipt})
        }).collect::<Vec<_>>());
        let out=finish(q.clone());let report=&out["report"];assert_eq!(report["rootCauseHypotheses"].as_array().unwrap().len(),1);
        assert_eq!(report["rootCauseHypotheses"][0]["passingTraces"],json!(["pass"]));assert_eq!(report["rootCauseHypotheses"][0]["failedTraces"],json!(["fail"]));
        assert!(report["regressionObligations"].as_array().unwrap().iter().any(|row|row["kind"]=="reproduce-and-discriminate-failure"));
        q["traces"][0]["partition"]=json!("evaluation");assert!(execute(&q,&AtomicBool::new(false)).unwrap_err().contains("protected/held-out"));
    }
    #[test]
    fn changed_source_or_report_pins_and_resumed_input_changes_are_rejected(){
        let mut q=request();q["files"][0]["sha256"]=json!("wrong");assert!(execute(&q,&AtomicBool::new(false)).unwrap_err().contains("SHA-256"));
        let first=execute(&request(),&AtomicBool::new(false)).unwrap();
        assert!(execute(&json!({"checkpoint":first["checkpoint"],"revision":"changed"}),&AtomicBool::new(false)).is_err());
        assert!(execute(&json!({"checkpoint":first["checkpoint"],"traces":[]}),&AtomicBool::new(false)).is_err());
        let mut corrupted=first["checkpoint"].clone();corrupted["state"]["work"]=json!(0);
        assert!(execute(&json!({"checkpoint":corrupted}),&AtomicBool::new(false)).unwrap_err().contains("E_INTEGRITY"));
        let stopped=execute(&request(),&AtomicBool::new(true)).unwrap();assert_eq!(stopped["progress"]["workTotal"],0);assert_eq!(stopped["blocker"]["kind"],"cancelled");
        let resumed=finish(json!({"checkpoint":stopped["checkpoint"],"grant":{"steps":1}}));assert_eq!(resumed["report"],finish(request())["report"]);
    }
}
