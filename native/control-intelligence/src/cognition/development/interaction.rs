//! Matched producer/consumer experiments through the actual developmental
//! evaluator and existing WP09 consumers. Every dependency combination runs;
//! joint improvement cannot be attributed to the producer by association.
use super::{diagnosis, validate_mechanism};
use crate::cognition::engineering;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeSet, str::FromStr, sync::atomic::{AtomicBool, Ordering}};

const DOMAIN:&str="control.development.interaction-checkpoint";
const SCOPE:&str="control.development.interaction-scope";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct ExecutionPolicy { memory_bytes:u64, execution_steps:u64, primitive_work:u64 }
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Scope {
    baseline:String, mechanisms:Vec<Value>, baseline_consumer:String, consumers:Vec<Value>,
    cases:Value, quality_contract:Value, input_slot:String,
    #[serde(default,skip_serializing_if="Option::is_none",deserialize_with="present_value")] without_value:Option<Value>,
    execution_policy:ExecutionPolicy,
}
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct State {
    schema:String, scope:Scope, scope_digest:String, source_closure:BTreeSet<String>,
    consumer_index:usize, inner:Option<Value>, completed:Vec<Value>, summary:Option<Value>,
    native_steps:u64, measurement_work:u64, summary_work:u64, revision:u64,
}
fn present_value<'de,D:serde::Deserializer<'de>>(d:D)->Result<Option<Value>,D::Error>{Value::deserialize(d).map(Some)}
fn encode<T:Serialize>(v:&T)->Result<Value,String>{engineering::encode(v)}
fn digest(domain:&str,v:&Value)->Result<String,String>{engineering::digest(domain,v)}
fn resident(v:&Value)->Result<u64,String>{engineering::resident_bytes(v)}
fn text<'a>(v:&'a Value,key:&str)->Result<&'a str,String>{v[key].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: interaction {key}"))}
fn quality(v:&Value)->Result<Value,String>{
    let mut q=v.clone();let object=q.as_object_mut().ok_or("E_TYPE: interaction quality contract")?;
    object.entry("domain").or_insert(json!(""));
    for row in q["criteria"].as_array_mut().ok_or("E_TYPE: interaction quality dimensions")?{
        let fields=row.as_object_mut().ok_or("E_TYPE: interaction quality criterion")?;
        fields.entry("actualPointer").or_insert(json!(""));
        for key in ["expectedPointer","absoluteTolerance","relativeTolerance","minimumGain","minimum","maximum","valueType"]{
            fields.entry(key).or_insert(Value::Null);
        }
    }Ok(q)
}
fn child_scope(s:&Scope,index:usize)->Value{
    let mut downstream=json!({"consumer":s.consumers[index],"inputSlot":s.input_slot});
    if let Some(value)=&s.without_value{downstream["withoutValue"]=value.clone();}
    json!({"baseline":s.baseline,"mechanisms":s.mechanisms,"cases":s.cases,
        "qualityContract":s.quality_contract,"downstream":downstream,"contrasts":[]})
}
fn validate(s:&Scope)->Result<BTreeSet<String>,String>{
    if s.mechanisms.len()<2||s.consumers.len()<2||s.baseline.is_empty()||s.baseline_consumer.is_empty(){
        return Err("E_INPUT: retained and candidate producers and consumers are required".into());
    }
    if s.execution_policy.memory_bytes==0||s.execution_policy.execution_steps==0||s.execution_policy.primitive_work==0{
        return Err("E_RESOURCE: positive common frozen execution policy required".into());
    }
    let mut roots=BTreeSet::new();let mut producer_ids=BTreeSet::new();let mut consumer_ids=BTreeSet::new();
    let baseline_consumer=s.consumers.iter().find(|m|m["id"]==s.baseline_consumer).ok_or("E_SCOPE: exact retained consumer missing")?;
    for(group,ids)in [(&s.mechanisms,&mut producer_ids),(&s.consumers,&mut consumer_ids)]{
        for m in group{
            validate_mechanism(m)?;
            if !ids.insert(text(m,"id")?.to_owned())||m["id"]=="without"{return Err("E_SCOPE: distinct interaction source identities required; without is reserved".into());}
            for root in m["sourceRoots"].as_array().ok_or("E_PROVENANCE: full interaction source closure")?{
                roots.insert(root.as_str().ok_or("E_TYPE: interaction source root")?.to_owned());
            }
        }
    }
    if !producer_ids.contains(&s.baseline){return Err("E_SCOPE: exact retained producer missing".into());}
    for consumer in &s.consumers{
        if consumer["contract"]!=baseline_consumer["contract"]{
            return Err("E_INCOMPATIBLE: matched consumers require the same input, output and meaning contracts; explicit migration is unsupported here".into());
        }
        let p=&consumer["program"];
        if p["returnTrace"]==true||p.as_object().is_none_or(|fields|fields.keys().any(|key|
            !matches!(key.as_str(),"schema"|"numericPolicy"|"body"|"functions"|"returnTrace"))){
            return Err("E_UNSUPPORTED: every matched consumer needs an importable exact ordinary output contract".into());
        }
        let analysis=engineering::analyze_program(p,Some(&consumer["contract"]["inputTypes"]))?;
        let paths=analysis["inputPaths"].as_array().ok_or("E_TYPE: actual consumer input paths")?;
        let under=|path:&str,parent:&str|path==parent||path.strip_prefix(parent).is_some_and(|tail|tail.starts_with('/'));
        if !paths.iter().filter_map(Value::as_str).any(|p|under(p,&s.input_slot))
            ||paths.iter().filter_map(Value::as_str).any(|p|p!=s.input_slot&&under(&s.input_slot,p)){
            return Err("E_INCOMPATIBLE: every actual consumer must use the replaceable slot without reading its ancestor".into());
        }
    }
    let cases=engineering::observations(&s.cases,false)?;
    if !cases.iter().any(|r|r.partition=="evaluation")||!cases.iter().any(|r|r.partition=="retention"){
        return Err("E_EVIDENCE: matched experiment requires evaluation and retention evidence".into());
    }
    for row in cases{
        if row.partition=="fit"||roots.contains(&row.source_root){
            return Err("E_SCOPE: the union of ALL producer and consumer lineages must be disjoint before any factorial cell runs".into());
        }
    }
    Ok(roots)
}
fn start(q:&Value)->Result<State,String>{
    let grant=q.get("grant").unwrap_or(&Value::Null);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
    let explicit=if let Some(value)=q.get("executionGrant"){
        let fields=value.as_object().ok_or("E_TYPE: executionGrant must be an object of exact positive u64 resource ceilings")?;
        for(key,value)in fields{
            if !matches!(key.as_str(),"memoryBytes"|"executionSteps"|"primitiveWork"){
                return Err(format!("E_TYPE: unsupported executionGrant field {key}"));
            }
            if value.as_u64().is_none_or(|value|value==0){
                return Err(format!("E_TYPE: executionGrant.{key} must be an exact positive u64"));
            }
        }
        Some(fields)
    }else{None};
    let policy=ExecutionPolicy{
        memory_bytes:explicit.and_then(|v|v.get("memoryBytes")).and_then(Value::as_u64).unwrap_or(memory/2),
        execution_steps:explicit.and_then(|v|v.get("executionSteps")).and_then(Value::as_u64).or_else(||grant["executionSteps"].as_u64()).unwrap_or(512),
        primitive_work:explicit.and_then(|v|v.get("primitiveWork")).and_then(Value::as_u64).or_else(||grant["primitiveWork"].as_u64()).unwrap_or(1_000_000),
    };
    let mut raw=json!({"baseline":q["baseline"],"mechanisms":q["mechanisms"],"baselineConsumer":q["baselineConsumer"],
        "consumers":q["consumers"],"cases":q["cases"],"qualityContract":quality(&q["qualityContract"])?,
        "inputSlot":q["inputSlot"],"executionPolicy":policy});
    if let Some(value)=q.get("withoutValue"){raw["withoutValue"]=value.clone();}
    let scope:Scope=serde_json::from_value(raw).map_err(|e|format!("E_TYPE: interaction scope: {e}"))?;
    let source_closure=validate(&scope)?;let scope_digest=digest(SCOPE,&encode(&scope)?)?;
    Ok(State{schema:"asterion.control.interaction-comparison/1".into(),scope,scope_digest,source_closure,
        consumer_index:0,inner:None,completed:Vec::new(),summary:None,native_steps:0,measurement_work:0,summary_work:0,revision:0})
}
fn seal(s:&State)->Result<Value,String>{let v=encode(s)?;Ok(json!({"digest":digest(DOMAIN,&v)?,"state":v}))}
fn frozen_memory(policy:&ExecutionPolicy,actual:Value)->Value{
    json!({"kind":"frozen-comparison-memory","resourceClass":"experiment","policyBoundary":"native-profile",
        "frozenMemoryBytes":policy.memory_bytes,"actualBlocker":actual,"resumeCanChangeFrozenPolicy":false,
        "requires":"a new matched experiment with the same larger frozen memory ceiling for every cell"})
}
fn frozen_primitive(policy:&ExecutionPolicy,actual:Value)->Value{
    json!({"kind":"frozen-comparison-primitive","resourceClass":"experiment","policyBoundary":"native-profile",
        "frozenPrimitiveWork":policy.primitive_work,"frozenMemoryBytes":policy.memory_bytes,"actualBlocker":actual,
        "resumeCanChangeFrozenPolicy":false,
        "requires":"a new matched experiment with a common admitted primitive-work and memory policy for every cell"})
}
fn verify_child(cp:&Value,scope:&Scope,index:usize,complete:bool)->Result<(),String>{
    if cp["digest"]!=digest("control.development.comparison-checkpoint",&cp["state"])?
        ||cp["state"]["schema"]!="asterion.control.development-comparison/1"
        ||cp["state"]["scope"]!=child_scope(scope,index)
        ||complete&&cp["state"]["assessment"].is_null(){
        return Err("E_INTEGRITY: actual factorial child changed mechanisms, consumer, cases, criteria or completion".into());
    }Ok(())
}
fn open(cp:&Value)->Result<State,String>{
    if cp["digest"]!=digest(DOMAIN,&cp["state"])?{return Err("E_INTEGRITY: factorial comparison checkpoint".into());}
    let s:State=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_CHECKPOINT: factorial comparison: {e}"))?;
    if s.schema!="asterion.control.interaction-comparison/1"||s.scope_digest!=digest(SCOPE,&encode(&s.scope)?)?
        ||s.source_closure!=validate(&s.scope)?||s.consumer_index!=s.completed.len()||s.consumer_index>s.scope.consumers.len()
        ||s.consumer_index==s.scope.consumers.len()&&s.inner.is_some(){
        return Err("E_CHECKPOINT: exact factorial scope, union lineage or durable cursor changed".into());
    }
    let(mut native,mut measure)=(0u64,0u64);
    for(index,child)in s.completed.iter().enumerate(){
        verify_child(child,&s.scope,index,true)?;
        native=native.checked_add(child["state"]["nativeSteps"].as_u64().ok_or("E_CHECKPOINT: child native work")?).ok_or("E_RESOURCE: native work counter")?;
        measure=measure.checked_add(child["state"]["measurementWork"].as_u64().ok_or("E_CHECKPOINT: child measurement work")?).ok_or("E_RESOURCE: measurement work counter")?;
    }
    if let Some(child)=&s.inner{
        verify_child(child,&s.scope,s.consumer_index,false)?;
        native=native.checked_add(child["state"]["nativeSteps"].as_u64().ok_or("E_CHECKPOINT: pending native work")?).ok_or("E_RESOURCE: native work counter")?;
        measure=measure.checked_add(child["state"]["measurementWork"].as_u64().ok_or("E_CHECKPOINT: pending measurement work")?).ok_or("E_RESOURCE: measurement work counter")?;
    }
    if native!=s.native_steps||measure!=s.measurement_work||s.summary.is_some()&&s.consumer_index!=s.scope.consumers.len(){
        return Err("E_CHECKPOINT: actual factorial work or summary cursor changed".into());
    }Ok(s)
}

fn exact_number(v:&Value)->Option<BigRational>{
    if let Some(o)=v.as_object(){
        if o.len()!=2{return None;}
        let n=v["numerator"].as_i64().map(BigInt::from).or_else(||v["numerator"].as_u64().map(BigInt::from))?;
        let d=v["denominator"].as_u64().filter(|d|*d>0)?;
        return Some(BigRational::new(n,BigInt::from(d)));
    }
    let text=v.as_number()?.to_string();
    let(m,e)=text.split_once(['e','E']).map(|(m,e)|Some((m,e.parse::<i32>().ok()?))).unwrap_or(Some((text.as_str(),0)))?;
    let(w,f)=m.split_once('.').unwrap_or((m,""));let n=BigInt::from_str(&format!("{w}{f}")).ok()?;
    let power=e.checked_sub(i32::try_from(f.len()).ok()?)?;if power.unsigned_abs()>4096{return None;}
    let d=BigInt::from(10u8).pow(power.unsigned_abs());
    Some(if power>=0{BigRational::from_integer(n*d)}else{BigRational::new(n,d)})
}
fn recorded_ratio(v:&Value)->Option<BigRational>{
    let component=|key:&str|v[key].as_str().filter(|s|s.len()<=4096).and_then(|s|BigInt::from_str(s).ok());
    let n=component("numerator")?;let d=component("denominator")?;
    (d>BigInt::zero()).then(||BigRational::new(n,d))
}
fn number_record(v:BigRational)->Value{json!({"numerator":v.numer().to_string(),"denominator":v.denom().to_string(),
    "approximateDecimalDisplay":v.to_f64().filter(|v|v.is_finite()).map(|v|v.to_string()),"decisionUsesApproximation":false})}
fn effects(a:&Value,p:&Value,c:&Value,j:&Value,read:fn(&Value)->Option<BigRational>)->Value{
    let values=read(a).zip(read(p)).zip(read(c)).zip(read(j));
    let Some((((a,p),c),j))=values else{return json!({"status":"nonnumeric; exact observations retained","numericEffectEstablished":false});};
    json!({"status":"measured-exact-numeric-contrasts","producer":number_record(&p-&a),"consumer":number_record(&c-&a),
        "joint":number_record(&j-&a),"interaction":number_record(j-p-c+a),"causalClaim":false})
}
fn rows<'a>(s:&'a State,consumer:usize,producer:&str)->Result<Vec<&'a Value>,String>{
    Ok(s.completed[consumer]["state"]["measurements"].as_array().ok_or("E_CHECKPOINT: actual completed factorial measurements")?
        .iter().filter(|r|r["implementation"]==producer).collect())
}
fn pair(before:&[&Value],after:&[&Value],criteria:&Value)->Result<Value,String>{
    if before.len()!=after.len(){return Err("E_INTEGRITY: factorial measurement denominator changed".into());}
    let mut improvements=Vec::new();let mut regressions=Vec::new();let mut failures=Vec::new();let mut retention=true;let mut executed=true;
    for(a,b)in before.iter().zip(after){
        if a["observation"]!=b["observation"]||a["inputDigest"]!=b["inputDigest"]||a["expectedDigest"]!=b["expectedDigest"]{
            return Err("E_INTEGRITY: factorial cells changed frozen input or truth".into());
        }
        executed&=b["executionCompleted"]==true;
        if b["hardRequirementsPassed"]!=true{
            failures.push(b["observation"].clone());if b["partition"]=="retention"{retention=false;}
        }
        let left=a["dimensions"].as_array().ok_or("E_CHECKPOINT: reference quality dimensions")?;
        let right=b["dimensions"].as_array().ok_or("E_CHECKPOINT: candidate quality dimensions")?;
        if left.len()!=right.len(){return Err("E_INTEGRITY: factorial quality dimensions differ".into());}
        for(x,y)in left.iter().zip(right){
            if x["id"]!=y["id"]||x["kind"]!=y["kind"]||x["hard"]!=y["hard"]{return Err("E_INTEGRITY: factorial metric meaning changed".into());}
            let numeric=recorded_ratio(&x["absoluteErrorExact"]).zip(recorded_ratio(&y["absoluteErrorExact"]));
            let criterion=criteria.as_array().and_then(|rows|rows.iter().find(|row|row["id"]==x["id"]))
                .ok_or("E_INTEGRITY: factorial criterion absent from original frozen contract")?;
            let floor=exact_number(&criterion["minimumGain"]);
            let win=x["passed"]!=true&&y["passed"]==true||numeric.as_ref().is_some_and(|(x,y)|y<x&&floor.as_ref().is_none_or(|floor|x-y>=*floor));
            let loss=x["passed"]==true&&y["passed"]!=true||numeric.as_ref().is_some_and(|(x,y)|y>x);
            let entry=json!({"case":b["observation"],"dimension":y["id"],"hard":y["hard"]});
            if win{improvements.push(entry.clone());}if loss{
                regressions.push(entry);if b["partition"]=="retention"{retention=false;}
            }
        }
    }
    let benefit=executed&&failures.is_empty()&&regressions.is_empty()&&!improvements.is_empty();
    Ok(json!({"casesRequired":after.len(),"casesObserved":after.len(),"executionComplete":executed,
        "hardFailures":failures,"allHardRequirementsPassed":failures.is_empty()&&executed,"retentionPassed":retention,"observedImprovements":improvements,"observedRegressions":regressions,
        "scopedBenefitObserved":benefit,"independentQualification":false}))
}
fn summary(s:&State)->Result<Value,String>{
    let baseline_consumer=s.scope.consumers.iter().position(|c|c["id"]==s.scope.baseline_consumer).ok_or("E_CHECKPOINT: retained consumer identity")?;
    let reference=rows(s,baseline_consumer,&s.scope.baseline)?;
    let cases=s.scope.cases.as_array().ok_or("E_TYPE: factorial cases")?;
    let required=cases.len();let mut cells=Vec::new();
    let mut producer_ids=s.scope.mechanisms.iter().map(|m|text(m,"id").map(str::to_owned)).collect::<Result<Vec<_>,_>>()?;
    if s.scope.without_value.is_some(){producer_ids.push("without".into());}
    for(ci,consumer)in s.scope.consumers.iter().enumerate(){for(pi,producer)in producer_ids.iter().enumerate(){
        let measured=rows(s,ci,producer)?;
        if measured.len()!=required{return Err("E_INCOMPLETE: a required factorial cell is absent from the actual denominator".into());}
        let mechanism=s.scope.mechanisms.iter().find(|m|m["id"]==*producer);
        let actual=s.completed[ci]["state"]["assessment"]["alternatives"].as_array().and_then(|a|a.iter().find(|a|a["id"]==*producer))
            .ok_or("E_CHECKPOINT: actual factorial execution identity missing")?;
        cells.push(json!({"id":format!("cell/{pi}/{ci}"),"producer":producer,"producerRevision":mechanism.map(|m|&m["revision"]),
            "consumer":consumer["id"],"consumerRevision":consumer["revision"],"consumerProgramDigest":consumer["programDigest"],
            "executionProgramDigest":actual["executionProgramDigest"],"producerDependencies":mechanism.map(|m|&m["dependencies"]),
            "consumerDependencies":consumer["dependencies"],"executionPolicy":s.scope.execution_policy,
            "measurements":measured,"casesRequired":required,"casesObserved":measured.len(),
            "actualOutputsCompleted":measured.iter().filter(|m|m["executionCompleted"]==true).count(),
            "sourceLineageDigest":digest("control.development.factorial-source-closure",&json!(s.source_closure))?}));
    }}
    let mut combinations=Vec::new();
    for producer in s.scope.mechanisms.iter().filter(|m|m["id"]!=s.scope.baseline){
        let id=text(producer,"id")?;let producer_only=rows(s,baseline_consumer,id)?;
        let producer_comparison=pair(&reference,&producer_only,&s.scope.quality_contract["criteria"])?;
        for(ci,consumer)in s.scope.consumers.iter().enumerate().filter(|(_,c)|c["id"]!=s.scope.baseline_consumer){
            let consumer_only=rows(s,ci,&s.scope.baseline)?;let joint=rows(s,ci,id)?;
            let consumer_comparison=pair(&reference,&consumer_only,&s.scope.quality_contract["criteria"])?;
            let joint_comparison=pair(&reference,&joint,&s.scope.quality_contract["criteria"])?;
            let successor_producer=pair(&consumer_only,&joint,&s.scope.quality_contract["criteria"])?;
            let mut observed=Vec::new();
            for(i,case)in cases.iter().enumerate(){
                let(a,p,c,j)=(reference[i],producer_only[i],consumer_only[i],joint[i]);
                for other in [p,c,j]{
                    if a["observation"]!=other["observation"]||a["inputDigest"]!=other["inputDigest"]||a["expectedDigest"]!=other["expectedDigest"]{
                        return Err("E_INTEGRITY: factorial contrast changed actual frozen conditions".into());
                    }
                }
                let complete=[a,p,c,j].iter().all(|v|v["executionCompleted"]==true);
                let mut dimensions=Vec::new();
                for criterion in s.scope.quality_contract["criteria"].as_array().ok_or("E_TYPE: frozen factorial quality criteria")?{
                    let path=criterion["actualPointer"].as_str().unwrap_or("");
                    let value=|row:&Value|row["actual"].pointer(path).cloned().unwrap_or(Value::Null);
                    let dimension=text(criterion,"id")?;
                    let measured=|row:&Value|row["dimensions"].as_array().and_then(|d|d.iter().find(|d|d["id"]==dimension)).cloned().unwrap_or(Value::Null);
                    let(ma,mp,mc,mj)=(measured(a),measured(p),measured(c),measured(j));
                    dimensions.push(json!({"id":dimension,"actualPointer":path,
                        "outputEffects":if complete{effects(&value(a),&value(p),&value(c),&value(j),exact_number)}else{json!({"status":"incomplete-observation","causalClaim":false})},
                        "absoluteErrorEffects":if complete&&criterion["kind"]=="numeric"{
                            effects(&ma["absoluteErrorExact"],&mp["absoluteErrorExact"],&mc["absoluteErrorExact"],&mj["absoluteErrorExact"],recorded_ratio)
                        }else{Value::Null},
                        "requirementTransitions":{"retained":ma["passed"],"producerOnly":mp["passed"],"consumerOnly":mc["passed"],"joint":mj["passed"]},
                        "numericChangeImpliesBenefit":false}));
                }
                observed.push(json!({"case":case["id"],"sourceRoot":case["sourceRoot"],"partition":case["partition"],
                    "inputDigest":a["inputDigest"],"expectedDigest":a["expectedDigest"],"complete":complete,
                    "actualOutputs":{"retained":a["actual"],"producerOnly":p["actual"],"consumerOnly":c["actual"],"joint":j["actual"]},
                    "outputDigests":{"retained":a["outputDigest"],"producerOnly":p["outputDigest"],"consumerOnly":c["outputDigest"],"joint":j["outputDigest"]},
                    "executionCompleted":{"retained":a["executionCompleted"],"producerOnly":p["executionCompleted"],"consumerOnly":c["executionCompleted"],"joint":j["executionCompleted"]},
                    "dimensions":dimensions,"causalClaim":false}));
            }
            let joint_benefit=joint_comparison["scopedBenefitObserved"]==true;
            let producer_benefit=producer_comparison["scopedBenefitObserved"]==true;
            let consumer_benefit=consumer_comparison["scopedBenefitObserved"]==true;
            combinations.push(json!({"producer":id,"producerRevision":producer["revision"],"consumer":consumer["id"],"consumerRevision":consumer["revision"],
                "retainedProducer":s.scope.baseline,"retainedConsumer":s.scope.baseline_consumer,
                "producerWithRetainedConsumer":producer_comparison,"consumerWithRetainedProducer":consumer_comparison,
                "jointFromRetainedPair":joint_comparison,"producerWithSuccessorConsumer":successor_producer,
                "producerBenefitWithUnchangedConsumer":producer_benefit,
                "observedBenefitOnlyInJointPair":joint_benefit&&!producer_benefit&&!consumer_benefit,
                "observations":observed,"causalNecessityEstablished":false,"activationAuthorized":false,
                "interpretation":"descriptive matched source and condition effects; global causal attribution and independent qualification are not established"}));
        }
    }
    Ok(json!({"schema":"asterion.control.factorial-observation/1","scopeDigest":s.scope_digest,
        "baselineProducer":s.scope.baseline,"baselineConsumer":s.scope.baseline_consumer,
        "qualityContract":s.scope.quality_contract,"executionPolicy":s.scope.execution_policy,"sourceClosure":s.source_closure,
        "cellsRequired":producer_ids.len()*s.scope.consumers.len(),"cellsObserved":cells.len(),"casesRequiredPerCell":required,
        "cells":cells,"combinations":combinations,"completeMatchedInventory":true,
        "schedulerGrantMeaning":"steps renew scheduling only; every cell retains the same frozen memory, primitive-work and VM-slice ceilings",
        "causalClaim":false,"independentQualification":false,"activationAuthorized":false,"publicationAuthorized":false,
        "exposedEvidenceReusableAsFreshQualification":false,"physicalDeviceQualification":false}))
}

pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    for field in ["scores","results","assessment","observations","summary"]{
        if q.get(field).is_some(){return Err("E_AUTHORITY: factorial diagnosis requires actual authenticated native child outputs".into());}
    }
    let grant=q.get("grant").cloned().unwrap_or(json!({}));let steps=grant["steps"].as_u64().unwrap_or(4096);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
    if steps==0||memory==0{return Err("E_RESOURCE: positive factorial continuation grant required".into());}
    if resident(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: factorial input exceeds admitted working memory".into());}
    let mut s=if let Some(cp)=q.get("checkpoint"){
        for frozen in ["baseline","mechanisms","consumers","baselineConsumer","cases","qualityContract","inputSlot","withoutValue","executionGrant"]{
            if q.get(frozen).is_some(){return Err("E_REVISION: factorial resume cannot replace frozen source or experimental conditions".into());}
        }open(cp)?
    }else{
        if q["operation"].as_str().is_some_and(|o|o.ends_with("resume")||o.ends_with("diagnose")){
            return Err("E_AUTHORITY: authenticated factorial continuation required".into());
        }start(q)?
    };
    if q["operation"]=="cognition.development.interaction.diagnose"&&s.summary.is_none(){return Err("E_INCOMPLETE: actual complete matched factorial observations required".into());}
    let before=(s.native_steps,s.measurement_work,s.summary_work);let start_consumer=s.consumer_index;
    let mut blocker=Value::Null;let mut used=0u64;
    if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});}
    else if s.consumer_index<s.scope.consumers.len(){
        let reserved=resident(&encode(&s)?)?.saturating_mul(3);let needed=reserved.saturating_add(s.scope.execution_policy.memory_bytes);
        if needed>memory{blocker=json!({"kind":"memory","resourceClass":"memory","minimumMemoryBytes":needed,"requestedMemoryBytes":needed});}
        else{
            let local=json!({"steps":steps,"candidateTurns":grant["candidateTurns"].as_u64().unwrap_or(4),
                "executionSteps":s.scope.execution_policy.execution_steps,"primitiveWork":s.scope.execution_policy.primitive_work,
                "memoryBytes":s.scope.execution_policy.memory_bytes});
            let mut request=if let Some(cp)=&s.inner{json!({"operation":"cognition.development.compare.resume","checkpoint":cp})}
                else{let mut start=child_scope(&s.scope,s.consumer_index);start["operation"]=json!("cognition.development.compare");start};
            request["grant"]=local;
            // The child checks this before it can return a durable checkpoint.
            // Preserve our exact outer state if its immutable comparison profile
            // cannot even admit the request or the existing child continuation.
            let child_admission=resident(&request)?.saturating_mul(2);
            if child_admission>s.scope.execution_policy.memory_bytes{
                blocker=frozen_memory(&s.scope.execution_policy,json!({"kind":"memory","phase":"child-request-admission",
                    "minimumMemoryBytes":child_admission,"requestedMemoryBytes":child_admission}));
            }else{
            let observed=diagnosis::execute(&request,cancel)?;
            let native=observed["receipt"]["nativeStepsThisGrant"].as_u64().ok_or("E_INVARIANT: actual factorial native work")?;
            let measured=observed["receipt"]["measurementWorkThisGrant"].as_u64().ok_or("E_INVARIANT: actual factorial measurement work")?;
            used=native.checked_add(measured).ok_or("E_RESOURCE: factorial grant work counter")?;
            s.native_steps=s.native_steps.checked_add(native).ok_or("E_RESOURCE: factorial native work counter")?;
            s.measurement_work=s.measurement_work.checked_add(measured).ok_or("E_RESOURCE: factorial measurement work counter")?;
            blocker=observed["blocker"].clone();
            let cp=observed["checkpoint"].clone();verify_child(&cp,&s.scope,s.consumer_index,observed["complete"]==true)?;
            if observed["complete"]==true{s.completed.push(cp);s.inner=None;s.consumer_index+=1;}
            else{s.inner=Some(cp);
                if blocker["kind"]=="memory"{
                    blocker=frozen_memory(&s.scope.execution_policy,blocker);
                }else if blocker["kind"]=="primitive-grant"{
                    blocker=frozen_primitive(&s.scope.execution_policy,blocker);
                }
            }
            }
        }
    }
    if s.consumer_index==s.scope.consumers.len()&&s.summary.is_none()&&!cancel.load(Ordering::Acquire){
        let count=s.scope.mechanisms.len()as u64*s.scope.consumers.len()as u64;
        let work=resident(&json!(s.completed))?.div_ceil(32).saturating_mul(count.max(1));
        let estimate=resident(&encode(&s)?)?.saturating_mul(4).saturating_add(resident(&json!(s.completed))?.saturating_mul(count.saturating_add(2)));
        if work>steps.saturating_sub(used){
            blocker=if work<=steps{json!({"kind":"renewable-step-grant","resourceClass":"work","remainingStage":"factorial-summary"})}
                else{json!({"kind":"diagnostic-work","resourceClass":"work","requestedSteps":work,"minimumWork":work})};
        }else if estimate>memory{blocker=json!({"kind":"memory","resourceClass":"memory","minimumMemoryBytes":estimate,"requestedMemoryBytes":estimate});}
        else{s.summary=Some(summary(&s)?);s.summary_work=s.summary_work.checked_add(work).ok_or("E_RESOURCE: factorial summary work counter")?;blocker=Value::Null;}
    }
    s.revision=s.revision.checked_add(1).ok_or("E_RESOURCE: factorial checkpoint revision")?;
    let complete=s.summary.is_some();
    let actual_work=(s.native_steps-before.0)+(s.measurement_work-before.1)+(s.summary_work-before.2);
    Ok(json!({"schema":"asterion.control.interaction-comparison-result/1","state":if complete{"compared"}else{"suspended"},
        "complete":complete,"objectiveComplete":false,"scopeDigest":s.scope_digest,"summary":s.summary,"checkpoint":seal(&s)?,"blocker":blocker,
        "progress":{"zeroProgress":actual_work==0&&s.consumer_index==start_consumer,"consumerComparisonsCompleted":s.consumer_index,
            "consumerComparisonsRequired":s.scope.consumers.len(),"currentConsumer":s.scope.consumers.get(s.consumer_index).map(|c|&c["id"])},
        "receipt":{"nativeStepsThisGrant":s.native_steps-before.0,"nativeStepsTotal":s.native_steps,
            "measurementWorkThisGrant":s.measurement_work-before.1,"measurementWorkTotal":s.measurement_work,
            "summaryWorkThisGrant":s.summary_work-before.2,"summaryWorkTotal":s.summary_work,"totalWorkThisGrant":actual_work,
            "revision":s.revision,"hostAuthenticatedContinuationRequired":true},
        "independentQualification":false,"activationAuthorized":false,"publicationAuthorized":false}))
}
