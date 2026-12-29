//! Counterfactual logical worlds over the same attributed semantic engine.
//! This is an isolated symbolic comparison, not identification of real causes.
use super::{Atom,Epistemic,Fact,Interval,ReasonState};
use crate::cognition::workspace::query::{self,Projection};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};

fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{
    T::deserialize(v).map_err(|e|format!("E_TYPE: {name}: {e}"))
}
fn digest(domain:&str,v:&Value)->Result<String,String>{
    asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct PurposeQuery{
    query_identity:String, original_source:String, original_text:String, query:Vec<Atom>,
    #[serde(default,skip_serializing_if="Option::is_none")] excluded_binding:Option<Value>,
}
fn zero(v:&usize)->bool{*v==0}
fn validate_purposes(rows:&[PurposeQuery])->Result<(),String>{
    let mut keys=BTreeSet::new();
    // The branch already meters the exact live serialized extent and
    // resumes each independent query cursor. A fixed number of purposes,
    // atoms or original text bytes is not a permanent capability limit.
    for p in rows{
        if p.query_identity.is_empty()||p.query_identity.len()>128||!keys.insert(&p.query_identity)||p.original_text.is_empty()||
            p.original_source.strip_prefix("utterance:").is_none_or(|s|s.len()!=64||!s.bytes().all(|b|b.is_ascii_hexdigit()))||
            p.query.is_empty(){return Err("E_SOURCE: conversation purpose query identity".into());}
        for a in &p.query{a.validate(false)?;}query::validate_exclusion(&p.query,p.excluded_binding.as_ref())?;
    }Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Branch{
    schema:String,binding:String,base:ReasonState,working:ReasonState,queries:Vec<Atom>,
    assumptions:Vec<Atom>,retract:Vec<Atom>,replace_opposites:bool,time:Option<i64>,source_root:String,
    phase:String,pending:Option<Value>,factual:Value,alternative:Value,total_work:u64,digest:String,
    #[serde(default,skip_serializing_if="Option::is_none")] query_excluded:Option<Value>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] conversation_purposes:Vec<PurposeQuery>,
    #[serde(default,skip_serializing_if="zero")] purpose_index:usize,
    #[serde(default,skip_serializing_if="Vec::is_empty")] factual_purpose_answers:Vec<Value>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] alternative_purpose_answers:Vec<Value>,
}
impl Branch{
    fn binding(&self)->Result<String,String>{
        let mut input=json!({"baseRevision":self.base.revision,"queries":self.queries,
            "assumptions":self.assumptions,"retract":self.retract,"replaceOpposites":self.replace_opposites,
            "time":self.time,"sourceRoot":self.source_root});
        // Omitted fields keep exact historical single-question bindings.
        if let Some(excluded)=&self.query_excluded{input["queryExcluded"]=excluded.clone();}
        if !self.conversation_purposes.is_empty(){input["conversationPurposes"]=json!(self.conversation_purposes);}
        digest("control.semantic.hypothetical-input",&input)
    }
    fn seal(&mut self)->Result<(),String>{
        self.digest.clear();self.digest=digest("control.semantic.hypothetical-checkpoint",&serde_json::to_value(&*self).map_err(|e|e.to_string())?)?;Ok(())
    }
    fn start(q:&Value)->Result<Self,String>{
        let base=if let Some(value)=q.get("knowledge"){
            let state:ReasonState=decode(value,"factual semantic context")?;state.validate_resume()?;state
        }else{ReasonState::new(decode(q.get("facts").unwrap_or(&json!([])),"factual observations")?,decode(q.get("rules").unwrap_or(&json!([])),"factual rules")?)?};
        let queries:Vec<Atom>=decode(&q["query"],"counterfactual query")?;
        let assumptions:Vec<Atom>=decode(q.get("assumptions").unwrap_or(&json!([])),"explicit hypothetical assumptions")?;
        let retract:Vec<Atom>=decode(q.get("retract").unwrap_or(&json!([])),"exact hypothetical fact exclusions")?;
        if queries.is_empty()||(assumptions.is_empty()&&retract.is_empty()){return Err("E_HYPOTHETICAL: query and explicit branch change required".into());}
        for atom in &queries{atom.validate(false)?;}for atom in assumptions.iter().chain(&retract){atom.validate(true)?;}
        let replace_opposites=q.get("replaceOpposites").map(|v|v.as_bool().ok_or("E_TYPE: explicit opposite replacement")).transpose()?.unwrap_or(false);
        let time=q.get("time").map(|v|if v.is_null(){Ok(None)}else{v.as_i64().map(Some).ok_or("E_TYPE: hypothetical query time")}).transpose()?.flatten();
        let source_root=q["sourceRoot"].as_str().filter(|v|!v.is_empty()).ok_or("E_PROVENANCE: explicit hypothetical statement source")?.to_owned();
        let query_excluded=q.get("queryExcluded").filter(|v|!v.is_null()).cloned();query::validate_exclusion(&queries,query_excluded.as_ref())?;
        let conversation_purposes:Vec<PurposeQuery>=decode(q.get("conversationPurposes").unwrap_or(&json!([])),"original separate conversation purposes")?;validate_purposes(&conversation_purposes)?;
        let mut state=Self{schema:"asterion.control.hypothetical-branch/1".into(),binding:String::new(),working:base.clone(),base,queries,assumptions,retract,replace_opposites,time,source_root,
            phase:"factual-reason".into(),pending:None,factual:Value::Null,alternative:Value::Null,total_work:0,digest:String::new(),query_excluded,conversation_purposes,purpose_index:0,factual_purpose_answers:vec![],alternative_purpose_answers:vec![]};
        state.binding=state.binding()?;Ok(state)
    }
    fn alternative_state(&self)->Result<ReasonState,String>{
        let mut facts=self.base.bases.iter().filter(|fact|{
            !fact.valid.contains(self.time)||(!self.retract.contains(&fact.atom)&&
                (!self.replace_opposites||!self.assumptions.iter().any(|a|a.opposite()==fact.atom)))
        }).cloned().collect::<Vec<_>>();
        let mut seen=BTreeSet::new();
        for atom in &self.assumptions{
            if seen.insert(atom.key()){
                facts.push(Fact{id:digest("control.semantic.hypothetical-assumption",&json!({"branch":self.binding,"atom":atom}))?,
                    atom:atom.clone(),epistemic:Epistemic::Assumption,sources:vec![self.source_root.clone()],valid:Interval::default()});
            }
        }
        ReasonState::new(facts,self.base.rules.clone())
    }
    fn restore(q:&Value,cp:&Value)->Result<Self,String>{
        let mut state:Self=decode(cp,"hypothetical continuation")?;let pin=state.digest.clone();state.seal()?;
        if pin!=state.digest||state.schema!="asterion.control.hypothetical-branch/1"||state.binding!=state.binding()?||
            !matches!(state.phase.as_str(),"factual-reason"|"factual-verify"|"factual-query"|"factual-purpose"|"alternative-reason"|"alternative-verify"|"alternative-query"|"alternative-purpose"|"complete"){
            return Err("E_CONTINUATION: invalid hypothetical cursor identity".into());
        }
        for (field,expected) in [("query",json!(state.queries)),("assumptions",json!(state.assumptions)),("retract",json!(state.retract)),
            ("replaceOpposites",json!(state.replace_opposites)),("time",json!(state.time)),("sourceRoot",json!(state.source_root)),
            ("facts",json!(state.base.bases)),("rules",json!(state.base.rules)),
            ("queryExcluded",json!(state.query_excluded)),("conversationPurposes",json!(state.conversation_purposes))]{
            if q.get(field).is_some_and(|v|v!=&expected){return Err("E_REVISION: hypothetical inputs changed".into());}
        }
        if let Some(value)=q.get("knowledge"){let base:ReasonState=decode(value,"factual context")?;if base.revision!=state.base.revision{return Err("E_REVISION: factual context changed".into());}}
        validate_purposes(&state.conversation_purposes)?;query::validate_exclusion(&state.queries,state.query_excluded.as_ref())?;
        let n=state.conversation_purposes.len();let f=state.factual_purpose_answers.len();let a=state.alternative_purpose_answers.len();
        let cursor=match state.phase.as_str(){"factual-purpose"=>state.purpose_index<n&&state.purpose_index==f&&a==0,"alternative-purpose"=>state.purpose_index<n&&state.purpose_index==a&&f==n,"complete"=>f==n&&a==n&&state.purpose_index==0,phase if phase.starts_with("alternative")=>f==n&&a==0&&state.purpose_index==0,_=>f==0&&a==0&&state.purpose_index==0};
        if !cursor{return Err("E_CONTINUATION: separate hypothetical purpose cursor".into());}state.base.validate_resume()?;state.working.validate_resume()?;Ok(state)
    }
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut branch=if let Some(cp)=q.get("checkpoint"){Branch::restore(q,cp)?}else{Branch::start(q)?};
    let limit=q["grant"]["work"].as_u64().unwrap_or(10000);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    if limit==0||memory==0{return Err("E_RESOURCE: positive renewable hypothetical grants required".into());}
    let start=branch.total_work;let mut blocker=Value::Null;let mut invalid=false;
    while branch.phase!="complete"&&branch.total_work-start<limit{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=(serde_json::to_vec(&branch).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);
        let available=memory.saturating_sub(resident);
        if available==0{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
        let remaining=limit-(branch.total_work-start);
        let factual=branch.phase.starts_with("factual");
        let digit=if factual{"factual"}else{"alternative"};
        let stage=branch.phase.rsplit('-').next().unwrap().to_owned();
        let result=match stage.as_str(){
            "reason"=>super::execute_cancelable(&json!({"operation":"cognition.semantic.reason","checkpoint":branch.working,
                "workGrant":remaining,"memoryBytes":available}),cancel)?,
            "verify"=>{
                let mut request=json!({"operation":"cognition.semantic.verify","workGrant":remaining,"memoryBytes":available});
                if let Some(cp)=&branch.pending{request["checkpoint"]=cp.clone();}else{
                    request["facts"]=json!(branch.working.bases);request["rules"]=json!(branch.working.rules);request["beliefs"]=json!(branch.working.beliefs);
                }
                super::execute_cancelable(&request,cancel)?
            },
            "query"=>query::execute(&branch.working,&branch.queries,branch.time,branch.pending.as_ref(),
                &json!({"work":remaining,"memoryBytes":available}),if factual{Projection::Bindings}else{Projection::SourceConditional},branch.query_excluded.as_ref(),cancel)?,
            "purpose"=>{let purpose=branch.conversation_purposes.get(branch.purpose_index).ok_or("E_STATE: hypothetical purpose cursor")?;
                query::execute(&branch.working,&purpose.query,branch.time,branch.pending.as_ref(),&json!({"work":remaining,"memoryBytes":available}),if factual{Projection::Bindings}else{Projection::SourceConditional},purpose.excluded_binding.as_ref(),cancel)?},
            _=>return Err("E_INVARIANT: hypothetical branch phase".into()),
        };
        let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);
        let complete=result["complete"]==true;
        let charge=if complete{used.max(1)}else{used};if charge>remaining{return Err("E_INVARIANT: hypothetical stage exceeded work grant".into());}
        branch.total_work=branch.total_work.checked_add(charge).ok_or("E_RESOURCE: hypothetical work counter")?;
        if result["state"]=="blocked"{blocker=json!({"kind":"hypothetical-proof","detail":result["blocker"],"stage":digit});invalid=true;break;}
        if stage=="reason"{branch.working=decode(&result["checkpoint"],"hypothetical semantic closure")?;}else if !complete{branch.pending=Some(result["checkpoint"].clone());}
        if !complete{
            blocker=result["blocker"].clone();
            if blocker.is_null()&&result["suspensionReason"]=="memory-grant"{blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2)});}
            else{crate::cognition::engineering::include_parent_memory(&mut blocker,resident);}
            break;
        }
        branch.pending=None;
        match stage.as_str(){
            "reason"=>branch.phase=format!("{digit}-verify"),
            "verify"=>{if result["verified"]!=true{return Err("E_PROOF: hypothetical derivations not independently replayed".into());}branch.phase=format!("{digit}-query");},
            "query" if factual=>{branch.factual=result["answer"].clone();if branch.conversation_purposes.is_empty(){branch.working=branch.alternative_state()?;branch.phase="alternative-reason".into();}else{branch.phase="factual-purpose".into();}},
            "query"=>{branch.alternative=result["answer"].clone();branch.phase=if branch.conversation_purposes.is_empty(){"complete"}else{"alternative-purpose"}.into();},
            "purpose" if factual=>{branch.factual_purpose_answers.push(result["answer"].clone());branch.purpose_index+=1;if branch.purpose_index==branch.conversation_purposes.len(){branch.purpose_index=0;branch.working=branch.alternative_state()?;branch.phase="alternative-reason".into();}},
            "purpose"=>{branch.alternative_purpose_answers.push(result["answer"].clone());branch.purpose_index+=1;if branch.purpose_index==branch.conversation_purposes.len(){branch.purpose_index=0;branch.phase="complete".into();}},
            _=>unreachable!(),
        }
    }
    let complete=branch.phase=="complete";branch.seal()?;
    let mut response=json!({"state":if complete{"hypothetical-evaluated"}else if invalid{"blocked"}else{"suspended"},
        "complete":complete,"objectiveComplete":false,"factual":branch.factual,"alternative":branch.alternative,
        "assumptions":branch.assumptions,"retractedAtoms":branch.retract,"replaceOpposites":branch.replace_opposites,
        "baseRevision":branch.base.revision,"baseModified":false,"interventionIsObservation":false,"causalIdentificationEstablished":false,
        "scope":"isolated symbolic alternatives under explicit assumptions and source-attributed rules, not real-world causal identification",
        "externalEffectsAuthorized":false,"checkpoint":branch,"blocker":blocker,
        "progress":{"workThisGrant":branch.total_work-start,"workTotal":branch.total_work,"phase":branch.phase,"previousWorldsReplayed":0}});
    if !branch.conversation_purposes.is_empty(){response["purposeComparisonComplete"]=json!(complete);
      response["conversationPurposeComparisons"]=if complete{json!(branch.conversation_purposes.iter().enumerate().map(|(i,p)|json!({"queryIdentity":p.query_identity,"originalQuestionSource":p.original_source,"originalQuestionText":p.original_text,"originalQuery":p.query,"excludedBinding":p.excluded_binding,"factual":branch.factual_purpose_answers[i],"alternative":branch.alternative_purpose_answers[i],"separateQueryScopePreserved":true,"sameVerifiedFactualAndAlternativeClosures":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})).collect::<Vec<_>>())}else{Value::Null};
    }Ok(response)
}

#[cfg(test)]
mod tests{
    use super::super::Rule;
    use super::*;
    #[test]fn explicit_hypothetical_replacement_compares_replayed_worlds_without_mutation(){
        let changed=Atom{predicate:"changed".into(),arguments:vec![json!("revision")],negative:false};
        let review=Atom{predicate:"review_required".into(),arguments:vec![json!("revision")],negative:false};
        let initial=vec![Fact{id:"original-revision".into(),atom:changed.opposite(),epistemic:Epistemic::Observed,sources:vec!["original/revision".into()],valid:Interval::default()}];
        let rules=vec![
            Rule{id:"changed-review".into(),premises:vec![changed.clone()],conclusion:review.clone(),sources:vec!["original/process".into()],epistemic:Epistemic::Trusted},
            Rule{id:"unchanged-no-review".into(),premises:vec![changed.opposite()],conclusion:review.opposite(),sources:vec!["original/process".into()],epistemic:Epistemic::Trusted}
        ];
        let base=ReasonState::new(initial,rules).unwrap();let stop=AtomicBool::new(false);
        let mut request=json!({"knowledge":base,"query":[review],"assumptions":[changed],"replaceOpposites":true,
            "sourceRoot":"owner/hypothetical","grant":{"work":1,"memoryBytes":64<<20}});
        let original=serde_json::to_value(&base).unwrap();let mut rounds=0;
        let result=loop{let r=execute(&request,&stop).unwrap();if r["complete"]==true{break r;}
            assert_eq!(r["state"],"suspended","{}",r["blocker"]);request["checkpoint"]=r["checkpoint"].clone();
            rounds+=1;assert!(rounds<200);};
        assert_eq!(result["factual"]["status"],"refuted");
        assert_eq!(result["alternative"]["status"],"conditional");
        assert_eq!(result["baseModified"],false);assert_eq!(result["causalIdentificationEstablished"],false);
        assert_eq!(serde_json::to_value(&base).unwrap(),original);
    }
}
