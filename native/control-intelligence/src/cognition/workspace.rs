//! Natural-language interaction with one shared semantic working context.
//! Acquired speech acts select computations through typed meaning, not text
//! keywords. All durable storage, source selection and effects remain host-owned.
use super::{language,planning,semantic};
use semantic::{Atom,Bindings,Epistemic,Fact,Interval,ReasonState,Rule};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

const SCHEMA:&str="asterion.control.interaction/1";
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct CapabilityExperience{invocations:u64,work:u64,resolved:u64,unresolved:u64,last_gap:Value}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Interaction{
    schema:String,id:String,text:String,language:String,source:String,model:Value,
    knowledge:ReasonState,operators:Vec<planning::Operator>,phase:String,
    pending:Option<Value>,meaning:Value,interpretations:Value,answers:Value,
    response_meanings:Vec<Value>,response_index:usize,responses:Vec<Value>,
    plan:Value,blocker:Value,turn:u64,total_work:u64,
    experiences:BTreeMap<String,CapabilityExperience>,
}
fn encode<T:Serialize>(v:&T)->Result<Value,String>{serde_json::to_value(v).map_err(|e|e.to_string())}
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn nonempty(q:&Value,key:&str)->Result<String,String>{q[key].as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or_else(||format!("E_INPUT: nonempty {key}"))}
fn seal(s:&Interaction)->Result<Value,String>{let v=encode(s)?;Ok(json!({"value":v,"digest":digest("control.interaction.checkpoint",&v)?}))}
fn open(q:&Value,cancel:&AtomicBool)->Result<Interaction,String>{
    if let Some(cp)=q.get("checkpoint"){
        if cp["digest"]!=digest("control.interaction.checkpoint",&cp["value"])?{return Err("E_INTEGRITY: interaction checkpoint".into());}
        let s:Interaction=decode(&cp["value"],"interaction checkpoint")?;
        if s.schema!=SCHEMA{return Err("E_REVISION: interaction checkpoint".into());}
        s.knowledge.validate_resume()?;return Ok(s);
    }
    let text=nonempty(q,"text")?;let source=nonempty(q,"sourceId")?;
    let model=if let Some(model)=q.get("model"){model.clone()}else{
        language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),cancel)?["model"].clone()
    };
    let knowledge=if let Some(k)=q.get("knowledge"){
        let s:ReasonState=decode(k,"host-owned semantic context")?;s.validate_resume()?;s
    }else{ReasonState::new(decode(q.get("facts").unwrap_or(&json!([])),"facts")?,decode(q.get("rules").unwrap_or(&json!([])),"rules")?)?};
    let operators=decode(q.get("operators").unwrap_or(&json!([])),"acquired transitions")?;
    let experiences=q.get("selfModel").map(|v|decode(v,"capability experiences")).transpose()?.unwrap_or_default();
    Ok(Interaction{schema:SCHEMA.into(),id:q["objectiveId"].as_str().map(str::to_owned).unwrap_or(digest("control.interaction.objective",&json!({"source":source,"text":text}))?),
        text,language:q["language"].as_str().unwrap_or("en").into(),source,model,knowledge,operators,
        phase:"parse".into(),pending:None,meaning:Value::Null,interpretations:Value::Null,answers:Value::Null,
        response_meanings:vec![],response_index:0,responses:vec![],plan:Value::Null,blocker:Value::Null,turn:0,total_work:0,experiences})
}
fn atoms(value:&Value)->Result<Vec<Atom>,String>{
    let rows=value.get("atoms").ok_or("E_SEMANTIC_GAP: acquired speech act lacks compositional atoms")?;
    let a:Vec<Atom>=decode(rows,"interpreted atoms")?;if a.is_empty(){return Err("E_SEMANTIC_GAP: no interpreted proposition".into());}
    for atom in &a{atom.validate(false)?;}Ok(a)
}
fn experience(s:&mut Interaction,mechanism:&str,work:u64,resolved:Option<bool>,gap:Value){
    let e=s.experiences.entry(mechanism.into()).or_default();e.invocations=e.invocations.saturating_add(1);e.work=e.work.saturating_add(work);
    if let Some(ok)=resolved{if ok{e.resolved=e.resolved.saturating_add(1);}else{e.unresolved=e.unresolved.saturating_add(1);e.last_gap=gap;}}
    s.total_work=s.total_work.saturating_add(work);
}
fn reject(s:&mut Interaction,kind:&str,detail:Value){s.phase="blocked".into();s.blocker=json!({"kind":kind,"detail":detail});}

/// Conjunctive variable binding shares one substitution across all predicates.
/// A contradictory grounded fact is not silently selected as a true answer.
fn query(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>)->Result<Value,String>{
    let mut solutions=vec![(Bindings::new(),Vec::<Value>::new())];let mut summaries=Vec::new();
    for query in queries{
        let answer=knowledge.query(query,time)?;let mut next=Vec::new();
        for(bindings,evidence)in &solutions{
            for candidate in answer["positive"].as_array().ok_or("E_INVARIANT: semantic positive evidence")?{
                let atom:Atom=decode(&candidate["atom"],"grounded answer")?;
                if knowledge.query(&atom,time)?["status"]!="supported"{continue;}
                let mut b=bindings.clone();if semantic::unify_atom(query,&atom,&mut b)?{
                    let mut e=evidence.clone();e.push(candidate.clone());next.push((b,e));
                }
            }
        }solutions=next;summaries.push(answer);
    }
    let inconsistent=summaries.iter().any(|a|a["status"]=="inconsistent");
    let refuted=summaries.iter().any(|a|a["status"]=="refuted");
    let status=if inconsistent{"inconsistent"}else if !solutions.is_empty(){"supported"}else if refuted{"refuted"}else{"unknown"};
    Ok(json!({"status":status,"conjuncts":summaries,"solutions":solutions.iter().map(|(b,e)|json!({"bindings":b,"evidence":e})).collect::<Vec<_>>(),
        "closureComplete":knowledge.complete(),"absenceIsFalse":false}))
}
fn step(s:&mut Interaction,grant:&Value,time:Option<i64>,cancel:&AtomicBool)->Result<(),String>{
    match s.phase.as_str(){
        "parse"=>{
            let mut request=json!({"model":s.model,"text":s.text,"language":s.language,"grant":grant});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=language::parse(&request,cancel)?;s.interpretations=result["interpretations"].clone();
            let terminal=result["state"]!="suspended";
            experience(s,"language.parse",result["progress"]["grantWork"].as_u64().unwrap_or(0),terminal.then_some(result["state"]=="understood"),result.clone());
            if !terminal{s.pending=Some(result["checkpoint"].clone());s.blocker=result["suspension"].clone();}
            else if result["state"]=="understood"{s.meaning=result["interpretations"][0]["meaning"].clone();s.pending=None;s.phase="interpret".into();}
            else{reject(s,"linguistic-evidence",result);}
        },
        "interpret"=>{
            let act=s.meaning["act"].as_str().unwrap_or("");
            match act{
                "assert"=>{
                    let mut facts=Vec::new();for atom in atoms(&s.meaning)?{
                        if let Err(e)=atom.validate(true){reject(s,"reference-resolution",json!({"detail":e,"atom":atom}));return Ok(());}
                        let id=digest("control.utterance.fact",&json!({"source":s.source,"atom":atom}))?;
                        if !s.knowledge.bases.iter().any(|f|f.id==id){facts.push(Fact{id,atom,epistemic:Epistemic::Trusted,sources:vec![s.source.clone()],valid:Interval::default()});}
                    }
                    s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),facts,vec![])?;s.phase="reason".into();
                },
                "rule"=>{
                    let r=Rule{id:digest("control.utterance.rule",&json!({"source":s.source,"meaning":s.meaning}))?,
                        premises:decode(&s.meaning["premises"],"acquired conditional premises")?,conclusion:decode(&s.meaning["conclusion"],"acquired conditional conclusion")?,
                        sources:vec![s.source.clone()],epistemic:Epistemic::Trusted};
                    if !s.knowledge.rules.iter().any(|old|old.id==r.id){s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),vec![],vec![r])?;}
                    s.phase="reason".into();
                },
                "query"|"goal"=>{atoms(&s.meaning)?;s.phase="reason".into();},
                _=>reject(s,"semantic-speech-act",s.meaning.clone()),
            }
        },
        "reason"=>{
            let result=semantic::execute_cancelable(&json!({"operation":"cognition.semantic.reason","checkpoint":s.knowledge,
                "workGrant":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20)}),cancel)?;
            s.knowledge=decode(&result["checkpoint"],"semantic result")?;
            experience(s,"semantic.reason",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["complete"]==true).then_some(true),Value::Null);
            if result["complete"]==true{
                let proof=semantic::execute_cancelable(&json!({"operation":"cognition.semantic.verify","facts":s.knowledge.bases,"rules":s.knowledge.rules,"beliefs":s.knowledge.beliefs}),cancel)?;
                if proof["verified"]!=true{return Err("E_PROOF: semantic closure was not independently replayed".into());}
                s.phase=if s.meaning["act"]=="goal"{"plan"}else{"answer"}.into();s.blocker=Value::Null;
            }else{s.blocker=result["suspensionReason"].clone();}
        },
        _=>return continue_step(s,grant,time,cancel),
    }Ok(())
}
fn continue_step(s:&mut Interaction,grant:&Value,time:Option<i64>,cancel:&AtomicBool)->Result<(),String>{
    match s.phase.as_str(){
        "answer"=>{
            if s.meaning["act"]=="rule"{s.answers=json!({"status":"attributed-rule-retained","source":s.source});s.phase="done".into();return Ok(());}
            let queries=atoms(&s.meaning)?;s.answers=query(&s.knowledge,&queries,time)?;let mut seen=BTreeSet::new();
            if s.answers["status"]=="supported"{
                for solution in s.answers["solutions"].as_array().ok_or("E_INVARIANT: query solutions")?{
                    for evidence in solution["evidence"].as_array().ok_or("E_INVARIANT: query evidence")?{
                        let atom=evidence["atom"].clone();let key=digest("control.communicated.atom",&atom)?;
                        if seen.insert(key){s.response_meanings.push(json!({"act":"assert","atoms":[atom]}));}
                    }
                }
            }else if s.answers["status"]=="refuted"{
                for answer in s.answers["conjuncts"].as_array().ok_or("E_INVARIANT: conjuncts")?{
                    for evidence in answer["negative"].as_array().ok_or("E_INVARIANT: negative evidence")?{
                        s.response_meanings.push(json!({"act":"assert","atoms":[evidence["atom"]]}));
                    }
                }
            }else{s.response_meanings.push(json!({"act":s.answers["status"],"atoms":queries}));}
            experience(s,"semantic.query",1,Some(s.answers["status"]=="supported"||s.answers["status"]=="refuted"),s.answers.clone());
            s.phase=if s.answers["status"]=="unknown"{"investigate"}else{"realize"}.into();
        },
        "investigate"=>{
            let mut request=json!({"operation":"cognition.semantic.abduce","query":atoms(&s.meaning)?,"facts":s.knowledge.bases,"rules":s.knowledge.rules,
                "workGrant":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20)});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=semantic::execute_cancelable(&request,cancel)?;
            experience(s,"semantic.abduce",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["complete"]==true).then_some(true),Value::Null);
            s.answers["hypotheses"]=result["explanations"].clone();s.answers["hypothesesAreFacts"]=json!(false);
            if result["complete"]==true{s.pending=None;s.phase="realize".into();}else{s.pending=Some(result["checkpoint"].clone());s.blocker=result["reason"].clone();}
        },
        "plan"=>{
            let initial=s.knowledge.beliefs.iter().flatten().filter(|b|!b.epistemic.conditional()&&b.valid.contains(time))
                .filter(|b|s.knowledge.query(&b.atom,time).is_ok_and(|r|r["status"]=="supported")).map(|b|b.atom.clone()).collect::<Vec<_>>();
            let mut request=json!({"operation":"cognition.plan.search","initial":initial,"goal":atoms(&s.meaning)?,"operators":s.operators,
                "workGrant":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20)});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=planning::execute_cancelable(&request,cancel)?;
            experience(s,"plan.search",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["state"]!="suspended").then_some(result["state"]=="plan_found"),result["missingCompetence"].clone());
            if result["state"]=="suspended"{s.pending=Some(result["checkpoint"].clone());s.blocker=result["reason"].clone();}
            else{s.pending=None;s.plan=result.clone();if result["state"]=="plan_found"{s.phase="awaiting-action".into();}else{reject(s,"transition-evidence",result);}}
        },
        "realize"=>{
            if s.response_index==s.response_meanings.len(){s.phase="done".into();return Ok(());}
            let mut request=json!({"model":s.model,"meaning":s.response_meanings[s.response_index],"language":s.language,"grant":grant});
            if let Some(cp)=&s.pending{request["generationCheckpoint"]=cp.clone();}
            let result=language::realize(&request,cancel)?;
            experience(s,"language.realize",result["progress"]["grantWork"].as_u64().unwrap_or(0),(result["state"]!="suspended").then_some(result["state"]=="realized"),s.response_meanings[s.response_index].clone());
            if result["state"]=="suspended"{s.pending=Some(result["generationCheckpoint"].clone());s.blocker=result["suspension"].clone();}
            else if result["state"]=="realized"{s.responses.push(result);s.pending=None;s.response_index+=1;}
            else{reject(s,"expressive-knowledge",json!({"communicativeState":s.response_meanings[s.response_index],"generation":result}));}
        },
        "done"|"blocked"|"awaiting-action"=>{},
        _=>return Err("E_CONTINUATION: unknown cognitive phase".into()),
    }Ok(())
}
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=open(q,cancel)?;let grant=q.get("grant").cloned().unwrap_or(json!({}));
    let turns=grant.get("transitions").map(|v|v.as_u64().ok_or("E_TYPE: cognitive transition grant")).transpose()?.unwrap_or(8);
    if turns==0{return Err("E_RESOURCE: positive renewable cognitive transition grant".into());}
    let before=s.total_work;let mut transitions=0;let mut zero_progress=false;
    for _ in 0..turns{
        if matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){break;}
        if cancel.load(Ordering::Acquire){s.blocker=json!({"kind":"interrupted"});break;}
        let phase=s.phase.clone();let work=s.total_work;
        step(&mut s,&grant,q["time"].as_i64(),cancel)?;transitions+=1;
        if phase==s.phase&&s.total_work==work&&!matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){
            zero_progress=true;break;
        }
    }
    s.turn=s.turn.checked_add(1).ok_or("E_RESOURCE: exact cognitive continuation counter")?;
    let answer=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
    let completed=s.phase=="done"&&matches!(s.answers["status"].as_str(),Some("supported"|"refuted"|"attributed-rule-retained"));
    let status=match s.phase.as_str(){"done"=>"answered","blocked"=>"unresolved","awaiting-action"=>"awaiting-action",_=>"suspended"};
    let sources=s.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(s.knowledge.rules.iter().flat_map(|r|r.sources.iter())).cloned().collect::<BTreeSet<_>>();
    Ok(json!({"schema":"asterion.control.interaction-result/1","state":status,"phase":s.phase,"objectiveId":s.id,
        "objectiveComplete":completed,"blocked":matches!(s.phase.as_str(),"blocked"|"awaiting-action")||zero_progress,
        "blockKind":if zero_progress{"resource-admission"}else if s.phase=="awaiting-action"{"external-observation"}else{"competence-or-evidence"},
        "checkpoint":seal(&s)?,"answer":if answer.is_empty(){Value::Null}else{json!(answer)},"meaning":s.meaning,
        "interpretations":s.interpretations,"answers":s.answers,"plan":s.plan,"blocker":s.blocker,
        "context":{"knowledge":s.knowledge,"selfModel":s.experiences,"modelRevision":s.model["revision"],"sourceDependencies":sources},
        "progress":{"workThisGrant":s.total_work-before,"workTotal":s.total_work,"transitions":transitions,"revision":s.turn,"zeroProgress":zero_progress},
        "grounding":{"utteranceSource":s.source,"worldEffectsExecuted":false,"independentRetentionApproved":false,
            "assertionAuthority":"source-attributed owner statement, not an external observation"},
        "generalLanguageQualified":false,"generalIntelligenceQualified":false}))
}
