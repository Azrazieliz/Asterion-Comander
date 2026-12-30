//! Evidence-driven next-step synthesis across native planning, research,
//! source discovery, competence acquisition and reusable knowledge artifacts.
//! A recommendation is a source-bound proposal, never a new authority or an
//! assertion that a capability producer fulfilled the original objective.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,goal_workflow_adapter,goal_source_discovery,goal_competence_acquisition,research_explanatory_agenda};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: discovery supervisor {k}"))}
fn stop(c:&AtomicBool)->R<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: next discovery synthesis".into())}else{Ok(())}}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>1&&!matches!(*w,"the"|"and"|"for"|"from"|"source"|"original"|"actual"|"current"|"selected"|"role"|"evidence"|"with")).map(str::to_owned).collect()}
fn exact<'a>(v:&'a Value,objective:&str,schemas:&[&str])->R<&'a Value>{
    let body=&v["body"];
    if v["digest"]!=sha(&body.to_string())||body["originalObjective"]!=objective||
        !body["schema"].as_str().is_some_and(|s|schemas.contains(&s))||body["externalEffectsAuthorized"]!=false{
        return Err("E_INTEGRITY: exact current original-objective draft required".into());
    }
    Ok(body)
}
fn selected_work(q:&Value)->R<Vec<Value>>{
    let mut selected=Vec::new();let mut seen=BTreeSet::new();
    for row in q["selectedSettledWork"].as_array().into_iter().flatten(){
        let id=st(row,"taskId")?;let result=st(row,"resultPin")?;
        if !seen.insert(id)||!hex(result)||row["selectedOriginalWorkRevalidated"]!=true||row["externalEffectsAuthorized"]!=false{
            return Err("E_SCOPE: exact selected settled original Work evidence required".into());
        }
        // The metadata itself is an observed settlement, not independent
        // evidence of the objective or its producer's claimed completion.
        selected.push(row.clone());
    }
    Ok(selected)
}
fn revision(q:&Value,goal:&Value,research:&Value,work:&[Value])->String{
    let skills=q["skills"].as_object().into_iter().flatten().map(|(k,v)|json!([k,v["digest"]])).collect::<Vec<_>>();
    let sources=q["sourceObservations"].as_array().into_iter().flatten().map(|v|json!([v["sourceId"],v["sourceScopeDigest"],v["sourceSha256"],v["selectedPointers"]])).collect::<Vec<_>>();
    let scopes=q["sourceScopes"].as_array().into_iter().flatten().map(|v|json!([v["sourceId"],v["scopeDigest"]])).collect::<Vec<_>>();
    sha(&json!({"objective":q["objective"],"goalDigest":goal["digest"],"researchDigest":research["digest"],"skills":skills,
        "originalSources":sources,"originalTextDocuments":q["originalExplanatoryDocuments"].as_array().into_iter().flatten().map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"]])).collect::<Vec<_>>(),
        "selectedScopes":scopes,"catalogRevision":q["catalog"]["catalogRevision"],"currentPrinciplePlanningChecks":q["priorPrinciplePlanningChecks"].as_array().into_iter().flatten().map(|p|p["digest"].clone()).collect::<Vec<_>>(),
        "acceptedMeaningProjection":q["acceptedMeaningExperienceProjection"]["digest"],"continualMemoryDigest":q["actualContinualExperienceMemory"]["digest"],"durableQualifiedExperienceWitnessDigests":q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().map(|r|r["witnessDigest"].clone()).collect::<Vec<_>>(),"currentProjectMethodArtifactDigests":q["currentProjectMethodArtifactDigests"],"actualOriginalResearchStudyPins":q["sourceResearchStudies"].as_array().into_iter().flatten().map(|s|s["originalResearchWorkPin"].clone()).collect::<Vec<_>>(),"settledWork":work.iter().map(|v|json!([v["taskId"],v["resultPin"]])).collect::<Vec<_>>()}).to_string())
}
fn downstream(body:&Value,start:&str)->usize{
    let mut visited=BTreeSet::new();let mut queue=VecDeque::from([start.to_owned()]);
    while let Some(node)=queue.pop_front(){if !visited.insert(node.clone()){continue;}
        for e in body["links"].as_array().into_iter().flatten().filter(|e|e["fromNode"]==node){
            if let Some(to)=e["toNode"].as_str(){queue.push_back(to.into());}
        }
    }
    visited.len().max(1)
}
#[derive(Clone)]
struct Proposal{body:Value,base:i64,impact:usize,novel:bool,readiness:i64,roles:BTreeSet<String>,role_impacts:BTreeMap<String,usize>}
fn proposal_metadata_bytes(p:&Proposal)->u64{
    p.roles.iter().map(|r|(r.len()as u64).saturating_mul(4).saturating_add(160)).sum::<u64>().saturating_add(256)
}
fn proposal_extent(p:&Proposal)->u64{(p.body.to_string().len()as u64).saturating_mul(3).saturating_add(proposal_metadata_bytes(p))}
/// A physical-grant frontier retains the exact most useful current
/// proposals plus compact identities of deferred alternatives. Unchanged
/// prior presentations and observed failure/retention evidence participate
/// before allocating full source scopes, rather than only after a large
/// unbounded proposal map has already been created.
struct ProposalInventory<'a>{
    entries:BTreeMap<String,(Proposal,u64,i64)>,priority:BTreeSet<(i64,String)>,
    deferred:BTreeMap<String,Proposal>,compact_deferred:BTreeSet<String>,
    used:u64,deferred_used:u64,budget:u64,deferred_budget:u64,omitted_deferred:usize,
    previous:&'a BTreeSet<String>,acquisition:&'a Value,
}
impl<'a> ProposalInventory<'a>{
    fn new(memory:u64,previous:&'a BTreeSet<String>,acquisition:&'a Value)->Self{
        Self{entries:BTreeMap::new(),priority:BTreeSet::new(),deferred:BTreeMap::new(),compact_deferred:BTreeSet::new(),
            used:0,deferred_used:0,budget:memory/3,deferred_budget:memory/12,omitted_deferred:0,previous,acquisition}
    }
    fn score(&self,id:&str,p:&Proposal)->i64{
        let disposition=super::experience_acquisition::action_disposition(self.acquisition,&p.body,&p.roles);
        let suppression=if disposition["redundantAlreadyRetainedCapabilityReview"]==true||disposition["requiresFreshOriginalEvidenceBeforeRepeatedMechanismAcquisition"]==true{1000}else{0};
        p.base.saturating_add((p.impact as f64).ln_1p().mul_add(15.,0.)as i64).saturating_add(p.readiness)
            .saturating_add(disposition["typedAcquisitionPriorityAdjustment"].as_i64().unwrap_or(0))
            .saturating_add(if p.novel{8}else{0}).saturating_sub(if self.previous.contains(id){60}else{0}).saturating_sub(suppression)
    }
    fn defer(&mut self,id:String,mut proposal:Proposal){
        // Keep only role/priority metadata, never a second full source
        // snapshot. A future offer for the same exact scope can reconstruct
        // the full value from the still-current original inputs.
        proposal.body=Value::Null;
        let extent=proposal_metadata_bytes(&proposal).saturating_add(id.len()as u64+64);
        if self.deferred_used.saturating_add(extent)<=self.deferred_budget{
            self.deferred_used=self.deferred_used.saturating_add(extent);self.deferred.insert(id,proposal);
        }else if self.deferred_used.saturating_add(id.len()as u64+96)<=self.deferred_budget{
            self.deferred_used=self.deferred_used.saturating_add(id.len()as u64+96);self.compact_deferred.insert(id);
        }else{
            // The count reports an actual unretained candidate extent. It
            // is not a permanent exclusion or proof of absent competence.
            self.omitted_deferred=self.omitted_deferred.saturating_add(1);
        }
    }
    fn offer(&mut self,kind:&str,title:&str,scope:Value,role:&str,impact:usize,base:i64,ready:i64,novel:bool){
        let id=sha(&json!([kind,scope]).to_string());
        let body=||json!({"actionDigest":id,"kind":kind,"title":title,"exactScope":scope,
            "executionAuthorized":false,"externalEffectsAuthorized":false,"requiresSeparateScopeReview":true,"independentOriginalOutcomeStillRequired":true});
        let mut cached_rank=None;
        let mut p=if let Some((p,extent,priority))=self.entries.remove(&id){
            cached_rank=Some(priority);
            self.used=self.used.saturating_sub(extent);self.priority.remove(&(priority,id.clone()));p
        }else if let Some(mut p)=self.deferred.remove(&id){
            self.deferred_used=self.deferred_used.saturating_sub(proposal_metadata_bytes(&p).saturating_add(id.len()as u64+64));p.body=body();p
        }else{
            if self.compact_deferred.remove(&id){self.deferred_used=self.deferred_used.saturating_sub(id.len()as u64+96);}
            Proposal{body:body(),base,impact:0,novel,readiness:ready,roles:BTreeSet::new(),role_impacts:BTreeMap::new()}
        };
        let prior=p.role_impacts.entry(role.to_owned()).or_default();
        let changed_impact=impact>*prior;
        if changed_impact{p.impact=p.impact.saturating_add(impact-*prior);*prior=impact;}
        let changed_role=p.roles.insert(role.to_owned());
        let changed=changed_impact||changed_role||base>p.base||ready>p.readiness||novel&&!p.novel;
        p.base=p.base.max(base);p.readiness=p.readiness.max(ready);p.novel|=novel;
        let extent=proposal_extent(&p);
        let rank=if changed{self.score(&id,&p)}else{cached_rank.unwrap_or_else(||self.score(&id,&p))};
        if extent>self.budget{self.defer(id,p);return;}
        if self.used.saturating_add(extent)>self.budget{
            let mut freed=0u64;let mut evict=Vec::new();
            for(low,other)in &self.priority{
                if *low>rank||*low==rank&&other<=&id{break;}
                if let Some((_,bytes,_))=self.entries.get(other){freed=freed.saturating_add(*bytes);evict.push(other.clone());}
                if self.used.saturating_sub(freed).saturating_add(extent)<=self.budget{break;}
            }
            if self.used.saturating_sub(freed).saturating_add(extent)>self.budget{self.defer(id,p);return;}
            for old in evict{if let Some((proposal,bytes,priority))=self.entries.remove(&old){
                self.used=self.used.saturating_sub(bytes);self.priority.remove(&(priority,old.clone()));self.defer(old,proposal);
            }}
        }
        self.used=self.used.saturating_add(extent);self.priority.insert((rank,id.clone()));self.entries.insert(id,(p,extent,rank));
    }
}
fn offer(map:&mut ProposalInventory<'_>,kind:&str,title:&str,scope:Value,role:&str,impact:usize,base:i64,ready:i64,novel:bool){
    map.offer(kind,title,scope,role,impact,base,ready,novel);
}
fn acquisition_actions(map:&mut ProposalInventory<'_>,m:&Value,draft_digest:&Value,impact:usize,research:bool)->R<()>{
    let role=st(m,"logicalRole")?;
    let objective=m["acquisitionObjective"].as_str().unwrap_or("Acquire exact original observation for the selected missing role.");
    let gap_scope=json!({"sourceDraftDigest":draft_digest,"node":m["node"],"inputPath":m["inputPath"],"logicalRole":role,
        "requiredShape":m["requiredShape"],"acquisitionObjective":objective,"freshObservationDesign":m["freshObservationDesign"]});
    let uncertainty=m["freshObservationDesign"]["predictiveDisagreement"].as_f64().filter(|x|x.is_finite()&&*x>=0.0).unwrap_or(0.0);
    let active_bonus=(uncertainty.ln_1p()*8.).min(20.) as i64;
    let base=if research{62+active_bonus}else{74};
    for a in m["acquisitionCandidates"].as_array().into_iter().flatten(){
        match a["candidateKind"].as_str(){
            Some("typed-reviewed-partner-outcome-mechanism")=>{
                let scope=json!({"sourceDraftDigest":draft_digest,"capabilityId":a["capabilityId"],"package":a["package"],"action":a["action"],
                    "descriptorRevision":a["descriptorRevision"],"authorityRevision":a["authorityRevision"],"typedContractDigest":a["typedContractDigest"],
                    "declaredResultPath":a["declaredResultPath"],"requiredPayloadShape":a["requiredPayloadShape"],
                    "actualResultObserved":false,"requiresSeparateExactPayloadAndDisclosureReview":true});
                offer(map,"review-typed-partner-outcome-mechanism",&format!("Review the advertised typed partner mechanism for {role}"),scope,role,impact,base+6,3,true);
            }
            Some("source-derived-original-interface")=>{
                let scope=json!({"sourceDraftDigest":draft_digest,"candidateDigest":a["candidateDigest"],"sourceId":a["sourceId"],
                    "sourceScopeDigest":a["sourceScopeDigest"],"originalContractSha256":a["originalContractSha256"],
                    "requiredOwnerPublicInputs":a["symbolicRequirements"]["requiredOwnerPublicInputs"],
                    "symbolicRequirementsDigest":a["symbolicRequirements"]["requirementsDigest"],
                    "nativeContinuation":"cognition.integration.hybrid_workflow.review_discovered_read"});
                offer(map,"review-discovered-original-interface",&format!("Resolve the original source read for {role}"),scope,role,impact,base+8,if a["symbolicRequirements"]["requiredOwnerPublicInputs"].as_object().is_some_and(|v|v.is_empty()){10}else{4},true);
            }
            Some("reviewed-original-source")=>{
                let scope=json!({"sourceId":a["sourceId"],"sourceKind":a["sourceKind"],"scopeDigest":a["scopeDigest"],"requestedRole":role,
                    "requiredShape":m["requiredShape"],"acquisitionObjective":objective,"freshObservationRequired":research,
                    "outputAvailabilityEstablished":false});
                offer(map,"acquire-original-source-observation",&format!("Acquire the exact original {role} observation"),scope,role,impact,base,6,true);
            }
            Some("described-read-mechanism")=>{
                let scope=json!({"capabilityId":a["capabilityId"],"revision":a["revision"],"requiredArguments":a["requiredArguments"],
                    "requestedRole":role,"acquisitionObjective":objective,"outputAvailabilityEstablished":false});
                offer(map,"review-described-observation-mechanism",&format!("Review the actual read mechanism for {role}"),scope,role,impact,base-4,2,true);
            }
            _=>{}
        }
    }
    if m["alternativeProducers"].as_array().is_some_and(|v|!v.is_empty()){
        offer(map,"resolve-ambiguous-typed-producer",&format!("Resolve the competing mechanisms for {role}"),
            json!({"gap":gap_scope,"actualAlternativeProducers":m["alternativeProducers"]}),role,impact,base+4,3,true);
    }else if m["acquisitionCandidates"].as_array().is_none_or(Vec::is_empty){
        let kind=if research{"acquire-fresh-discriminating-observation"}else{"resolve-missing-observation-or-competence"};
        offer(map,kind,&format!("Obtain the missing original {role} evidence"),gap_scope.clone(),role,impact,base,0,true);
        if !research&&m["reason"]=="no established producer or original observation"{
            offer(map,"acquire-missing-workflow-competence",&format!("Learn a genuinely missing mechanism for {role}"),
                json!({"gap":gap_scope,"sourceDisjointFitAndEvaluationRequired":true,"nativeContinuation":"cognition.integration.hybrid_workflow.acquire_competence"}),
                role,impact,base-2,0,true);
        }
    }
    Ok(())
}
fn obligations(map:&mut ProposalInventory<'_>,goal:&Value,research:&Value,objective:&str){
    let audit=goal.get("independentOriginalObjectiveCoverageReview").or_else(||research.get("independentOriginalObjectiveCoverageReview"));
    if let Some(a)=audit{
        for clause in a["obligationCoverage"].as_array().into_iter().flatten(){
            let missing=clause["candidateTracePreservesPredicate"]!=true||
                clause["candidateUnrepresentedArgumentSpans"].as_array().is_some_and(|v|!v.is_empty());
            if !missing{continue;}
            let role=clause["predicateOriginalText"].as_str().unwrap_or("original objective obligation");
            let critical=clause["negativeDirectiveSignal"]==true;
            offer(map,"resolve-unrepresented-original-obligation",&format!("Account for the original obligation: {role}"),
                json!({"clauseId":clause["clauseId"],"predicateOriginalText":role,"originalObjectiveSha256":a["originalObjectiveSha256"],
                    "unrepresentedArgumentSpans":clause["candidateUnrepresentedArgumentSpans"],"semanticScopeAlternatives":clause["semanticScopeAlternatives"],
                    "outcomeStatus":"independent-observation-required"}),role,2,if critical{120}else{88},1,true);
        }
        for m in a["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten(){
            if m["negativePolaritySignal"]!=true&&m["quantitySignal"]!=true{continue;}
            let role=m["token"]["originalText"].as_str().unwrap_or("negative or quantitative source constraint");
            offer(map,"resolve-unrepresented-literal-constraint",&format!("Preserve the exact constraint ‘{role}’ before execution"),
                json!({"originalObjectiveSha256":a["originalObjectiveSha256"],"sourceModifier":m,
                    "meaningEstablished":false,"outcomeStatus":"independent-observation-required"}),role,3,125,1,true);
        }
    }
    offer(map,"independent-original-outcome-observation","Establish actual original-objective fulfillment from independent evidence",
        json!({"originalObjective":objective,"question":"Obtain or select independently authored behavioral, source or execution evidence that distinguishes success from a producer's own claims.",
            "producerClaimUsedAsOutcomeEvidence":false,"expectedAnswerInvented":false}),
        "original independent outcome",1,63,0,true);
}
fn work_actions(map:&mut ProposalInventory<'_>,work:&[Value],goal_digest:&Value,goal:&Value,q:&Value){
    for w in work{
        let id=w["taskId"].as_str().unwrap_or("");let pin=&w["resultPin"];
        if w["sourceWorkSkillDigest"].as_str().is_some_and(hex){
            let procedure=&w["actualReviewedPortableSourceWorkflow"];let graph=&procedure["portableExecutionGraph"];let qualified=procedure["actualCurrentOriginalWorkReplayed"]==true&&procedure["externalEffectsAuthorized"]==false&&graph["digest"]==sha(&graph["body"].to_string())&&graph["body"]["stages"].as_array().is_some_and(|stages|!stages.is_empty()&&stages.iter().all(|s|s["freshSourcePrerequisiteAlternatives"].as_array().is_some_and(|a|a.iter().any(|g|g["sourceDisjointGraphReproductionEstablished"]==true))));
            offer(map,"review-reusable-source-work-skill","Transfer a verified original-evidence workflow to fresh selected sources",
                json!({"taskId":id,"resultPin":pin,"sourceWorkSkillDigest":w["sourceWorkSkillDigest"],
                    "historicalValuesReusable":false,"freshSelectedSourceBindingsRequired":true,
                    "hostContinuation":"prepareOriginalServiceSkillTransfer","actualCurrentReviewedExecutionGraph":if qualified{procedure.clone()}else{Value::Null},"actualSourceDisjointDependencyGraphQualified":qualified,"currentObjectiveMayBeNew":qualified,"currentObjective":q["objective"]}),"fresh original evidence skill transfer",2,if qualified{96}else{67},if qualified{8}else{3},true);
        }
        let failed=&w["actualFailedCompetenceLearningBasis"];
        let stable=&failed["originalStableRoleObligation"];let role=stable["goalLogicalRole"].as_str().unwrap_or("");
        let same_role=stable["originalObjectiveSha256"].as_str()==goal["originalObjective"].as_str().map(sha).as_deref()&&if role.is_empty(){goal["status"]=="workflow-competence-unresolved"}else{
            goal["missingEvidence"].as_array().into_iter().flatten().any(|g|g["logicalRole"]==role&&g["reason"]=="no established producer or original observation"&&g["requiredShape"]==stable["originalRequiredShape"]&&g["inputPath"]==stable["originalConsumerContract"]["inputPath"]&&goal["nodes"].as_array().into_iter().flatten().any(|n|n["id"]==g["node"]&&n["capabilityDigest"]==stable["originalConsumerContract"]["capabilityDigest"]))
        };
        if (failed["originalGoalDigest"]==*goal_digest||same_role)&&failed["failureLearningReceiptDigest"].as_str().is_some_and(hex){
            let role=failed["originalFieldRole"].as_str().filter(|s|!s.is_empty()).unwrap_or("original workflow competence");
            let prior=std::iter::once(failed["previousFitSourceSha256"].as_str()).flatten().chain(std::iter::once(failed["previousEvaluationSourceSha256"].as_str()).flatten()).chain(failed["previousOriginalFitWitnessPins"].as_array().into_iter().flatten().filter_map(Value::as_str)).chain(failed["previousOriginalEvaluationWitnessPins"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
            let fresh=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false&&r["sourceSha256"].as_str().is_some_and(|p|hex(p)&&!prior.contains(p))&&r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|p|!prior.contains(p))).map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"]})).collect::<Vec<_>>();
            offer(map,"revise-actual-failed-competence",&format!("Derive a revised mechanism for {role} using fresh independent assessment sources"),
                json!({"taskId":id,"resultPin":pin,"originalGoalDraftDigest":goal_digest,"actualFailedCompetenceLearningBasis":failed,
                    "requiresNewIndependentAssessmentSource":true,"currentFreshSourceCandidates":fresh,"currentFreshSourceCandidatesAreNotYetQualifiedAssessment":true,"historicalHeldOutLabelsReusable":false,
                    "nativeContinuation":"cognition.integration.hybrid_workflow.acquire_competence","activationAuthorized":false}),
                role,4,114,if fresh.is_empty(){0}else{7},true);
        }
        if w["sourceSynthesisMethodDigest"].as_str().is_some_and(hex){
            offer(map,"review-reusable-source-synthesis-method","Retain the actual original-source reading method for source-disjoint transfer",
                json!({"taskId":id,"resultPin":pin,"sourceSynthesisMethodDigest":w["sourceSynthesisMethodDigest"],
                    "historicalValuesReusable":false,"freshSelectedSourceBindingsRequired":true,
                    "hostContinuation":"reviewProjectCompetenceFromWork","methodTruthQualified":false}),
                "fresh original-source research method",2,77,4,true);
        }
        for g in w["actualOriginalResearchGaps"].as_array().into_iter().flatten(){
            let role=g["originalFacet"].as_str().unwrap_or("original research obligation");
            offer(map,"review-original-work-research-gap",&format!("Acquire original evidence for {role}"),json!({"taskId":id,"resultPin":pin,
                "originalFacetId":g["facetId"],"originalAcquisitionObjective":g["nextOriginalResearchObjective"],"originalGapReason":g["reason"],
                "sourceBasisDigest":w["sourceSynthesisBasisDigest"],"actualEvidenceStillRequired":true,"externalReadAuthorized":false}),
                role,3,87,3,true);
        }
        for f in w["actualOriginalFailureBasis"].as_array().into_iter().flatten(){
            let role=f["originalBehaviorRole"].as_str().unwrap_or("actual original failure");
            offer(map,"review-actual-work-failure-repair",&format!("Diagnose and correct the original observed failure: {role}"),
                json!({"taskId":id,"resultPin":pin,"actualFailureBasis":f,"failureBasisDigest":sha(&f.to_string()),
                    "actualFailureNotProducerClaim":true,"separateOriginalSourceDiagnosisRequired":true,
                    "hostContinuation":if w["resultSchema"]=="asterion.control.self-upgrade-worker-assessment/1"{"reviewFailedSelfUpgrade"}else{""},
                    "unchangedBehaviorIndependentlyReassessed":true,"sourceMutationAuthorized":false}),
                role,4,112,5,true);
        }
        if w["researchSkillDigest"].as_str().is_some_and(hex){
            offer(map,"review-reusable-explanatory-research-skill","Transfer the learned research role schema to new original observations",
                json!({"taskId":id,"resultPin":pin,"researchSkillDigest":w["researchSkillDigest"],
                    "historicalValuesReusable":false,"freshSelectedSourceBindingsRequired":true,
                    "nativeContinuation":"cognition.integration.hybrid_workflow.explanatory_research"}),"fresh explanatory evidence",2,65,3,true);
        }
        if w["actualEditableDocumentEncoded"]==true&&w["originalSourceEvidenceRevalidated"]==true{
            offer(map,"review-original-knowledge-artifact","Use verified source-derived knowledge as a new project evidence input",
                json!({"taskId":id,"resultPin":pin,"knowledgeArtifactDigest":w["knowledgeArtifactDigest"],
                    "retainInProjectRequiresOwnerSelection":true,"historicalSourceTruthIndependentlyEstablished":false}),
                "reusable project knowledge",1,54,4,true);
        }
        if let Some(disagreed)=w["observedBehaviourDisagreementCount"].as_u64().filter(|n|*n>0){
            let conflicts=w["contradictoryOriginalObservations"].as_u64().unwrap_or(0);
            let (kind,title)=if conflicts>0{("reconcile-contradictory-original-project-observations","Resolve actual conflicting original project behavior records before attributing a defect")}
                else{("review-original-project-counterfactual-diagnosis","Use the independently observed project disagreement to isolate the actual behavior mechanism")};
            offer(map,kind,title,json!({"taskId":id,"resultPin":pin,"actualDisagreedInputs":disagreed,
                "contradictoryOriginalObservations":conflicts,"sourceDefectEstablished":false,
                "hostContinuation":"projectExperimentChoices","newRepositoryMutationAuthorized":false}),
                "actual source project behavior",3,if conflicts>0{102}else{94},6,true);
        }
        if w["blindMeasuredExperimentReported"]==true{
            offer(map,"review-measured-reusable-laboratory-competence","Review a genuine original blind experiment for reusable local computation competence",
                json!({"taskId":id,"resultPin":pin,"observedExperimentSchema":w["resultSchema"],
                    "producerClaimUsedAsOutcomeEvidence":false,"hostContinuation":"privateMeasuredSkills","activationAuthorized":false}),
                "source-separated reusable laboratory skill",2,77,5,true);
        }
        if w["sourceDisjointSkillAssessmentReported"]==true&&w["portableSkillDigest"].as_str().is_some_and(hex){
            offer(map,"review-source-acquired-portable-competence","Admit the newly constructed portable mechanism only after exact independent assessment review",
                json!({"taskId":id,"resultPin":pin,"capsuleDigest":w["portableSkillDigest"],
                    "independentAssessmentReceiptDigest":w["independentAssessmentReceiptDigest"],
                    "retentionAuthorityGranted":false,"activationAuthorized":false}),
                "new reusable native competence",3,93,4,true);
        }
        // A producer's report that a source candidate or artifact finished is
        // a reason to nominate independent outcome evidence, never completion.
        if w["reportedComplete"]==true&&w["independentOutcomeEvidenceEstablished"]!=true{
            offer(map,"review-independent-work-outcome",&format!("Review genuine independent outcome evidence for selected Work {id}"),
                json!({"taskId":id,"resultPin":pin,"reportedResultSchema":w["resultSchema"],
                    "producerCompletionClaim":w["reportedComplete"],"producerClaimUsedAsOutcomeEvidence":false}),
                "actual source-work outcome",1,70,2,true);
        }
    }
}
/// Reopen every exact admitted durable principle before ranking by the
/// actual currently disjoint sources. A shared current source inventory
/// is scanned once per admitted rule page rather than independently for
/// every retained study. This is a transient conditional reasoning view,
/// not a newly qualified capsule or promotion of old conclusions.
fn durable_principle_checks(q:&Value,c:&AtomicBool)->R<(Vec<Value>,Value)>{
    struct CurrentStudy<'a>{witness:&'a Value,profile:&'a Value,cap:&'a Value}
    let sources=q["sourceObservations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut groups=BTreeMap::<Vec<usize>,Vec<CurrentStudy<'_>>>::new();
    let mut admitted_witnesses=0usize;let mut irrelevant=0usize;
    for row in q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten(){
        stop(c)?;
        if row["kind"]!="native-qualified-observed-principle"||row["independentQualificationEstablished"]!=true||row["historicalValuesRetained"]!=false||row["externalEffectsAuthorized"]!=false{continue;}
        let mut body=row.clone();let Some(digest)=body.as_object_mut().and_then(|b|b.remove("witnessDigest"))else{continue;};if digest!=sha(&body.to_string()){continue;}
        let profile=&row["originalEvidenceReceipt"]["qualifiedPrincipleStudyProfile"];let b=&profile["body"];
        if profile["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.retained-original-principle-study-profile/1"||b["actualNativeStudyReplayed"]!=true||b["sourceDependencies"]!=row["sourceDependencies"]||b["externalEffectsAuthorized"]!=false{continue;}
        let cap=&b["portablePrincipleCapsule"];let cb=&cap["body"];
        if cap["digest"]!=sha(&cb.to_string())||cb["schema"]!="asterion.control.portable-observed-principle-capsule/1"||
            cb["historicalValuesRetained"]!=false||cb["activationAuthorized"]!=false||cb["externalEffectsAuthorized"]!=false{continue;}
        // Validate every original independently qualified rule against its
        // own original capsule before allowing any shared planning view.
        let history=cb["sourceDependencies"].as_array().into_iter().flatten().filter_map(|row|row["sourceSha256"].as_str()).collect::<BTreeSet<_>>();
        let historical_ids=cb["sourceDependencies"].as_array().into_iter().flatten().filter_map(|row|row["sourceId"].as_str()).collect::<BTreeSet<_>>();
        let mut old=row["originalEvidenceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
        old.extend(history.iter().copied());
        old.extend(cb["sourceDependencies"].as_array().into_iter().flatten().flat_map(|r|r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)));
        if !cb["rules"].as_array().is_some_and(|rules|!rules.is_empty()&&rules.iter().all(|p|{
            let rule=&p["body"];p["digest"]==sha(&rule.to_string())&&rule["qualifiedOnObservedSourceDisjointCases"]==true&&
                rule["sourcePins"].as_array().is_some_and(|pins|pins.len()>=3&&pins.iter().all(|id|id.as_str().is_some_and(|id|history.contains(id))))
        })){continue;}
        let eligible=sources.iter().enumerate().filter(|(_,r)|r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false&&r["providerReportedOnly"]!=true&&r["sourceKind"]!="reviewed-partner-outcome-observation"&&
            r["sourceId"].as_str().is_some_and(|id|!historical_ids.contains(id))&&r["sourceSha256"].as_str().is_some_and(|p|!old.contains(p))&&
            r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|p|!old.contains(p))).map(|(i,_)|i).collect::<Vec<_>>();
        if eligible.is_empty(){irrelevant+=1;continue;}
        groups.entry(eligible).or_default().push(CurrentStudy{witness:row,profile,cap});
        admitted_witnesses+=1;
    }
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut out=Vec::new();let mut deferred=Vec::new();let mut actual_pages=0usize;let mut retained=0u64;let mut total_rules=0usize;
    let group_count=groups.len();
    for(indices,studies)in groups{
        stop(c)?;
        let prior_retained=retained;let mut output_retained=0u64;
        let eligible=indices.iter().map(|i|sources[*i].clone()).collect::<Vec<_>>();
        let roots=eligible.iter().filter_map(|r|r["sourceId"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
        if roots.is_empty(){continue;}
        let mut all_rules=BTreeMap::<String,&Value>::new();let mut dependencies=BTreeMap::<String,&Value>::new();
        for study in &studies{
            let original_capsule=study.cap;
            for rule in original_capsule["body"]["rules"].as_array().into_iter().flatten(){if let Some(id)=rule["digest"].as_str(){all_rules.entry(id.into()).or_insert(rule);}}
            for source in original_capsule["body"]["sourceDependencies"].as_array().into_iter().flatten(){dependencies.entry(sha(&source.to_string())).or_insert(source);}
        }
        total_rules=total_rules.saturating_add(all_rules.len());
        let current=json!({"sourceObservations":eligible,"grant":q["grant"]});
        let dependencies=dependencies.into_values().collect::<Vec<_>>();let ordered=all_rules.into_values().collect::<Vec<_>>();
        let mut checks=BTreeMap::<String,Vec<Value>>::new();let mut compositions=Vec::new();let mut actual_merged_receipts=Vec::new();
        // The current portable capsule wire reader accepts up to 256 rules
        // per page. Page all original rules, preserving every receipt; that
        // transport extent is not the ceiling of retained intelligence.
        for page in ordered.chunks(256){
            stop(c)?;
            let aggregate=json!({"schema":"asterion.control.portable-observed-principle-capsule/1","rules":page,
                "sourceDependencies":dependencies,"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false,
                "actualTransientSharedOriginalRuleView":true});
            let cap=json!({"digest":sha(&aggregate.to_string()),"body":aggregate});
            let page_cost=engineering::resident_bytes(&cap)?.saturating_mul(2).saturating_add(engineering::resident_bytes(&current)?.saturating_mul(2));
            if page_cost.saturating_add(retained)>memory/2{
                deferred.extend(page.iter().map(|r|r["digest"].clone()));continue;
            }
            let result=super::goal_learning_cycle::apply_principle_capsule(&cap,&current,&roots,c)?;
            actual_pages+=1;actual_merged_receipts.push(result["digest"].clone());
            for check in result["body"]["currentRoleChecks"].as_array().into_iter().flatten(){
                let Some(id)=check["ruleDigest"].as_str()else{continue;};
                if !page.iter().any(|r|r["digest"]==id){return Err("E_INTEGRITY: transient original principle check identity changed".into());}
                let bytes=engineering::resident_bytes(check)?.saturating_mul(2);
                if retained.saturating_add(bytes)>memory/4{deferred.push(json!(id));continue;}
                retained+=bytes;checks.entry(id.into()).or_default().push(check.clone());
            }
            for composition in result["body"]["compositeChecks"].as_array().into_iter().flatten(){
                let bytes=engineering::resident_bytes(composition)?.saturating_mul(2);
                if retained.saturating_add(bytes)>memory/4{continue;}
                retained+=bytes;compositions.push(composition.clone());
            }
        }
        drop(ordered);drop(dependencies);
        for study in studies{
            stop(c)?;
            let rules=study.cap["body"]["rules"].as_array().into_iter().flatten().filter_map(|r|r["digest"].as_str()).collect::<BTreeSet<_>>();
            let current_checks=rules.iter().flat_map(|r|checks.get(*r).into_iter().flatten().cloned()).collect::<Vec<_>>();
            if !current_checks.iter().any(|r|r["state"]!="current-structural-observation-needed"){continue;}
            let composite=current_checks.iter().map(|r|r["ruleDigest"].as_str().unwrap_or("")).collect::<BTreeSet<_>>();
            let own_compositions=compositions.iter().filter(|r|r["componentPrinciples"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|v|v.as_str().is_some_and(|id|rules.contains(id)&&composite.contains(id))))).cloned().collect::<Vec<_>>();
            let cb=json!({"schema":"asterion.control.fresh-principle-planning-obligations/1","originalCapsuleDigest":study.cap["digest"],
                "currentRoleChecks":current_checks,"compositeChecks":own_compositions,"actualSharedCurrentSourceEvaluationReceipts":actual_merged_receipts,
                "actualOriginalCapsuleRulesNotMergedIntoNewQualification":true,"historicalValuesReused":false,"freshOutcomeEstablished":false,"externalEffectsAuthorized":false});
            let current_checks=json!({"digest":sha(&cb.to_string()),"body":cb});
            let body=json!({"schema":"asterion.control.current-goal-principle-planning-profile/1","retainedOriginalStudyProfileDigest":study.profile["digest"],
                "currentPrinciplePlanningChecks":current_checks,"actualDurableExperienceWitnessDigest":study.witness["witnessDigest"],
                "actualReviewedWorkSourceDependencies":study.witness["sourceDependencies"],"freshOutcomeEstablished":false,"externalEffectsAuthorized":false});
            let bytes=engineering::resident_bytes(&body)?.saturating_mul(2);
            if retained.saturating_add(bytes)>memory/3{deferred.extend(rules.iter().map(|d|json!(d)));continue;}
            retained+=bytes;output_retained=output_retained.saturating_add(bytes);
            out.push(json!({"digest":sha(&body.to_string()),"body":body}));
        }
        // Shared source mappings and transient rule checks from this group
        // are released; they must not reserve memory again for every later
        // independent original source inventory.
        retained=prior_retained.saturating_add(output_retained);
    }
    deferred.sort_by_key(Value::to_string);deferred.dedup();
    let report=json!({"actualAdmittedDurablePrincipleWitnesses":admitted_witnesses,"actualNoDisjointCurrentSourceWitnesses":irrelevant,
        "actualDistinctCurrentSourceInventories":group_count,"actualUniqueOriginalRulesConsidered":total_rules,
        "actualSharedSourceEvaluationPages":actual_pages,"actualResourceDeferredOriginalRuleDigests":deferred,
        "actualRetainedCurrentPrincipleProfiles":out.len(),"actualNoNewQualificationOrActivation":true});
    Ok((out,report))
}
pub(super) fn propose(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let objective=st(q,"objective")?;
    if objective.len()>4096||q.to_string().len()>8*1024*1024{return Err("E_RESOURCE: original next-discovery scope".into());}
    let goal=if let Some(g)=q.get("goalDraft"){g.clone()}else{
        let discovered=goal_workflow_adapter::discover(q,c,false)?;
        discovered["draft"].clone()
    };
    let gb=exact(&goal,objective,&["asterion.control.goal-backward-workflow-draft/1"])?;
    let research=q.get("researchAgenda").cloned().unwrap_or(Value::Null);
    let empty=Value::Null;
    let rb=if research.is_null(){&empty}else{exact(&research,objective,&["asterion.control.explanatory-research-agenda/1","asterion.control.pre-observation-research-agenda/1"])?};
    let work=selected_work(q)?;
    let current_revision=revision(q,&goal,&research,&work);
    let acquisition=super::experience_acquisition::study(q,&goal,&research,&work,c)?;
    let mut old_actions=BTreeSet::new();
    if let Some(p)=q.get("priorDiscovery"){
        let body=exact(p,objective,&["asterion.control.next-discovery-supervisor/1"])?;
        if body["evidenceRevision"]==current_revision{
            if let Some(id)=body["recommendedNextDiscovery"]["actionDigest"].as_str(){old_actions.insert(id.to_owned());}
            old_actions.extend(body["unchangedPreviouslyPresentedActionDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        }
    }
    let mut proposals=ProposalInventory::new(q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),&old_actions,&acquisition);
    obligations(&mut proposals,gb,rb,objective);
    let investigation=super::research_investigation::derive(q,&goal,&research,c)?;
    for inquiry in investigation["body"]["actualUnansweredTypedInquiries"].as_array().into_iter().flatten(){
        let Some(role)=inquiry["logicalRole"].as_str()else{continue;};let question=inquiry["proposedOriginalResearchQuestion"].as_str().unwrap_or("");
        let opposite=inquiry["actualScopeOrPolarityAmbiguity"]==true||inquiry["actualComparedAttributedEvidence"].as_array().is_some_and(|v|v.iter().any(|r|r["actualOpposingSourceStatements"]==true));let info=inquiry["actualEstimatedInformationPriority"].as_i64().unwrap_or(0);
        let routes=inquiry["actualSelectedSourceAndReadMechanismAlternatives"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        offer(&mut proposals,"acquire-fresh-discriminating-observation",&format!("Investigate the unresolved original {role} relation"),json!({"actualInvestigationDigest":investigation["digest"],"actualTypedInquiry":inquiry,"proposedOriginalSourceQuery":question,"sourceDraftDigest":goal["digest"],"sourceTruthEstablished":false,"queryDisclosedExternally":false}),role,if opposite{4}else{2},(if opposite{116}else{82})+info,1,true);
        let mut content=BTreeSet::<String>::new();let refs=inquiry["actualOriginalPublicCaptureCandidates"].as_array().into_iter().flatten().filter(|r|r["actualOriginalContentDigest"].as_str().is_some_and(|d|content.insert(d.into()))).map(|r|&r["actualSelectedResearchSourceRef"]).filter(|r|r["kind"]=="public-research-document"&&r["taskId"].is_string()&&r["resultPin"].as_str().is_some_and(hex)&&r["originalSourceRoot"].is_string()).cloned().collect::<Vec<_>>();
        for batch in refs.chunks(16){offer(&mut proposals,"review-original-source-conceptual-synthesis",&format!("Compare original captured definitions and evidence for {role}"),json!({"actualInvestigationDigest":investigation["digest"],"actualTypedInquiryDigest":inquiry["inquiryDigest"],"actualOriginalQuestionRole":role,"proposedOriginalSourceQuery":question,"selectedOriginalSourceRefs":batch,"hostContinuation":"reviewOriginalSourceSynthesis","additionalPublicFetchAuthorized":false,"actualTypedConceptualTruthEstablished":false}),role,3,(if opposite{118}else{94})+info,5,true);}
        for route in routes.iter(){if route["access"]=="public-source-read"{
            offer(&mut proposals,"review-original-public-research-query",&format!("Review independent original public evidence for {role}"),json!({"actualInvestigationDigest":investigation["digest"],"actualTypedInquiryDigest":inquiry["inquiryDigest"],"actualOriginalQuestionRole":role,"proposedOriginalSourceQuery":question,"capabilityId":route["capabilityId"],"revision":route["revision"],"actualReadMechanismDescriptorDigest":route["actualDescriptorDigest"],"originalPublicCaptureCandidates":inquiry["actualOriginalPublicCaptureCandidates"],"queryDisclosedExternally":false,"separatePublicSourceScopeRequired":true,"actualOriginalScopeNotYetSelected":true}),role,3,(if opposite{109}else{90})+info,3,true);
        }}
    }
    for need in acquisition["body"]["actualTypedAcquisitionNeeds"].as_array().into_iter().flatten(){
        let role=need["logicalRole"].as_str().unwrap_or("original source role");
        let basis=&need["exactOriginalBasis"];
        let curriculum=&basis["actualOrdinaryFailureCurriculum"];if curriculum.is_object(){let b=&curriculum["body"];let scope=json!({"actualTypedAcquisitionNeed":need,"ordinaryFailureCurriculum":curriculum,"sourceDraftDigest":goal["digest"],"goalDraftDigest":goal["digest"],"desiredOutcome":objective,"sourceDisjointFitAndEvaluationRequired":true,"nativeContinuation":"cognition.integration.hybrid_workflow.acquire_competence"});if b["actualContradictoryOriginalOutcomesRequireResolution"]==true{offer(&mut proposals,"resolve-original-evidence-contradiction",&format!("Resolve competing original outcomes for the observed {role} error"),scope,role,4,126,0,true);}else if b["actualPriorOriginalSourceRecordRevalidated"]==true&&b["actualFreshIndependentSourceCandidates"].as_array().is_some_and(|a|!a.is_empty()){offer(&mut proposals,"acquire-missing-original-goal-competence",&format!("Derive a revised computation for the actual observed {role} error"),scope,role,4,124,0,true);}else{offer(&mut proposals,"acquire-fresh-discriminating-observation",&format!("Reopen the original {role} error and obtain new independent observations"),scope,role,4,112,0,true);}continue;}
        if basis["actualAcceptedMeaningProjectionDigest"].is_string()&&matches!(need["needKind"].as_str(),Some("meaning-role-unresolved"|"missing-original-information"|"missing-information-or-mechanism-unresolved")){
            offer(&mut proposals,"acquire-fresh-discriminating-observation",&format!("Resolve the original typed meaning or evidence for {role}"),json!({"actualTypedAcquisitionNeed":need,"sourceDraftDigest":goal["digest"],"actualOriginalEvidenceStillRequired":true}),role,2,76,0,true);
        }
    }
    // A prior scope boundary is not a request for arbitrary new training.
    // Reopen actual already selected original source representations and
    // reserve independent source candidates before suggesting another
    // mechanism. All proposals use the ordinary existing continuations.
    let alternatives=&acquisition["body"]["actualBoundarySourceAcquisitionAlternatives"];
    let ab=&alternatives["body"];
    for n in ab["actualReviewedTypedNeedCandidates"].as_array().into_iter().flatten(){
        stop(c)?;let role=n["logicalRole"].as_str().unwrap_or("");if role.is_empty(){continue;}
        let candidates=&ab["actualSourceCandidateInventory"]["actualRoleSourceCandidates"];
        for r in ab["actualPriorSourceRepresentationChoices"].as_array().into_iter().flatten().filter(|r|r["actualNeedDigest"]==n["needDigest"]){
            offer(&mut proposals,"acquire-original-source-observation",&format!("Reopen the selected original {} evidence for {role}",r["actualOriginalSourceRepresentation"].as_str().unwrap_or("source")),json!({"actualBoundarySourceAcquisitionDigest":alternatives["digest"],"actualTypedAcquisitionNeed":n,"actualBoundaryOriginalRepresentationReview":r,"sourceId":r["sourceId"],"sourceKind":r["sourceKind"],"scopeDigest":r["scopeDigest"],"requestedRole":role,"requiredShape":n["requiredShape"],"acquisitionObjective":objective,"outputAvailabilityEstablished":false,"freshObservationRequired":false}),role,3,111,if r["actualOriginalStructuredSourceAlreadyAvailable"]==true{6}else{0},true);
        }
        let Some(row)=candidates.as_array().into_iter().flatten().find(|r|r["actualNeedDigest"]==n["needDigest"])else{continue;};
        for r in row["actualOriginalRolePointerAlternatives"].as_array().into_iter().flatten(){
            let src=&r["actualOriginalSource"];
            offer(&mut proposals,"acquire-original-source-observation",&format!("Review exact already-observed original field candidates for {role}"),json!({"actualBoundarySourceAcquisitionDigest":alternatives["digest"],"actualTypedAcquisitionNeed":n,"actualBoundaryOriginalRolePointerReview":r,"sourceId":src["sourceId"],"sourceKind":src["sourceKind"],"scopeDigest":src["sourceScopeDigest"],"requestedRole":role,"requiredShape":n["requiredShape"],"acquisitionObjective":objective,"freshObservationRequired":false,"outputAvailabilityEstablished":false}),role,3,119,8,true);
        }
        if n["actualExactExistingTypedGoalGap"].is_object(){
            for pair in row["actualIndependentObservedInterfacePairs"].as_array().into_iter().flatten(){
                offer(&mut proposals,"acquire-missing-workflow-competence",&format!("Derive an alternative computation for the original {role} from separate actual source interfaces"),json!({"actualBoundarySourceAcquisitionDigest":alternatives["digest"],"actualTypedAcquisitionNeed":n,"actualBoundaryIndependentInterfacePair":pair,"gap":n["actualExactExistingTypedGoalGap"],"sourceDraftDigest":goal["digest"],"sourceDisjointFitAndEvaluationRequired":true,"nativeContinuation":"cognition.integration.hybrid_workflow.acquire_competence","actualSeparateMappingAndIndependentEvaluationStillRequired":true}),role,4,108,5,true);
            }
        }
        // Competing missing-representation hypotheses remain unresolved.
        // If the needed evidence is not already admitted, explicitly ask
        // for it; do not treat absent observation as an absent capability.
        if n["exactOriginalBasis"]["actualCurrentOriginalCapabilityScope"]["actualPotentialMissingRepresentationPrerequisites"].as_array().is_some_and(|a|!a.is_empty()){
            offer(&mut proposals,"acquire-fresh-discriminating-observation",&format!("Obtain the unresolved original representation needed to distinguish the {role} capability alternatives"),json!({"actualBoundarySourceAcquisitionDigest":alternatives["digest"],"actualTypedAcquisitionNeed":n,"actualCompetingOriginalCapabilityAlternatives":n["exactOriginalBasis"]["actualCurrentOriginalCapabilityScope"]["actualTransferableRepresentationHypotheses"],"sourceDraftDigest":goal["digest"],"actualNoCurrentSuccessOrCausalPrerequisiteEstablished":true}),role,3,109,0,true);
        }
    }
    for w in acquisition["body"]["selectedActualWorkLearningTransitions"].as_array().into_iter().flatten(){
        if w["state"]!="actual-independent-mechanism-counterexample"||w["originalObjectiveDigest"]!=sha(objective)||w["currentFreshOriginalSourceCandidates"].as_array().is_some_and(|a|!a.is_empty()){continue;}
        let role=w["originalRoleObligation"]["logicalRole"].as_str().unwrap_or("failed original competence");
        offer(&mut proposals,"acquire-fresh-discriminating-observation",&format!("Acquire independent new evidence for {role} before another mechanism attempt"),json!({"taskId":w["taskId"],"resultPin":w["resultPin"],"originalFailedMechanismSourcePins":w["originalWorkSourcePins"],"actualPriorFailureOutcomeDigest":w["actualUnifiedExperienceOutcome"]["digest"],"sourceDraftDigest":goal["digest"]}),role,3,111,0,true);
    }
    // A previously acquired principle is only a hypothesis about fresh
    // selected roles. Use it to propose relevant discriminating observations,
    // never to fabricate an answer or skip the original independent outcome.
    let mut relevant_terms=words(objective);
    for gap in gb["missingEvidence"].as_array().into_iter().flatten(){relevant_terms.extend(words(gap["logicalRole"].as_str().unwrap_or("")));}
    let (durable_principles,durable_principle_extent)=durable_principle_checks(q,c)?;
    for profile in q["priorPrinciplePlanningChecks"].as_array().into_iter().flatten().chain(durable_principles.iter()){
        stop(c)?;let b=&profile["body"];let checks=&b["currentPrinciplePlanningChecks"];let cb=&checks["body"];
        if profile["digest"]!=sha(&b.to_string())||checks["digest"]!=sha(&cb.to_string())||b["schema"]!="asterion.control.current-goal-principle-planning-profile/1"||cb["schema"]!="asterion.control.fresh-principle-planning-obligations/1"||b["freshOutcomeEstablished"]!=false||cb["historicalValuesReused"]!=false||cb["externalEffectsAuthorized"]!=false{continue;}
        for r in cb["currentRoleChecks"].as_array().into_iter().flatten(){
            if r["freshRelationEstablished"]!=false||r["historicalValuesReused"]!=false{continue;}
            let state=r["state"].as_str().unwrap_or("");
            let conditional=matches!(state,"current-conditional-applicability-inferred"|"current-conditional-context-revision-inferred"|"current-conditional-obligation-correspondence-inferred"|"current-conditional-role-quotient-inferred");
            let opposed=state=="current-relation-contradicted"&&r["contradictingIndependentCurrentSources"].as_u64().unwrap_or(0)>0;
            if !conditional&&!opposed&&!matches!(state,"current-relation-check-proposed"|"current-role-disambiguation-needed"){continue;}
            let mappings=r["currentRoleMappings"].as_array().filter(|v|!v.is_empty());
            let Some(mappings)=mappings else{continue};
            let mut roles=BTreeSet::new();let mut valid=true;
            for m in mappings{let Some(nodes)=m.as_array().filter(|v|!v.is_empty())else{valid=false;break;};for n in nodes{
                let Some(path)=n["currentRolePointer"].as_str() else{valid=false;break;};
                if !q["sourceObservations"].as_array().into_iter().flatten().any(|a|a["sourceId"]==n["sourceId"]&&a["sourceScopeDigest"]==n["sourceScopeDigest"]&&a["sourceSha256"]==n["sourceSha256"]&&a["originalSourceSelected"]==true&&a["externalEffectsAuthorized"]==false){valid=false;break;}
                roles.extend(words(path));
            }}
            let relevant=roles.intersection(&relevant_terms).cloned().collect::<Vec<_>>();
            if !valid{continue;}
            let relation=r["relation"].as_str().unwrap_or("source relation");
            // An independently observed current relation can expose a
            // still-missing original outcome. Previously the general
            // supervisor discarded these inferred states as irrelevant or
            // already checked. Use the actual value-free learned procedure
            // to formulate a fresh discriminating acquisition for that
            // missing role, without substituting a predicted observation.
            if conditional&&r["currentPredictionSearchComplete"]==true&&r["contradictingIndependentCurrentSources"].as_u64().unwrap_or(0)==0&&r["supportedIndependentCurrentSources"].as_u64().unwrap_or(0)>0{
                for prediction in ["actualCurrentConditionalConsequenceInferences","actualCurrentConditionalContextRevisionInferences","actualCurrentConditionalObligationCorrespondenceInferences","actualCurrentConditionalRoleQuotientInferences"].iter().flat_map(|key|r[*key].as_array().into_iter().flatten()){
                    stop(c)?;
                    if prediction["historicalValuesReused"]!=false||prediction["externalEffectsAuthorized"]!=false||
                        !(prediction["directOutcomeObserved"]==false||prediction["directCounterpartObserved"]==false){continue;}
                    let Some(source)=q["sourceObservations"].as_array().into_iter().flatten().find(|v|v["sourceId"]==prediction["sourceId"]&&v["sourceSha256"]==prediction["sourceSha256"]&&v["sourceScopeDigest"]==prediction["sourceScopeDigest"]&&v["originalSourceSelected"]==true&&v["externalEffectsAuthorized"]==false)else{continue;};
                    let Some(target)=prediction["missingOutcomeRolePointer"].as_str().or_else(||prediction["originalCounterpartRolePointer"].as_str())else{continue;};
                    let prediction_value=["conditionalInferredConsequence","conditionalInferredContextValue","conditionalObligationCorrespondence","conditionalInferredCounterpartRoleValue"].iter().find_map(|k|prediction.get(*k));
                    let target_terms=words(target);
                    let exact_gap=gb["missingEvidence"].as_array().into_iter().flatten().any(|g|{
                        let role=g["logicalRole"].as_str().unwrap_or("");let port=g["inputPath"].as_str().unwrap_or("");
                        let matches=target==role||target==port||port.rsplit('/').next().is_some_and(|p|p==target);
                        matches&&prediction_value.is_some_and(|v|super::native_skill::validate_observed_value(v,&g["requiredShape"],port).is_ok())
                    });
                    if relevant.is_empty()&&target_terms.is_disjoint(&relevant_terms)&&!exact_gap{continue;}
                    offer(&mut proposals,"acquire-fresh-discriminating-observation",&format!("Obtain the original missing {target} outcome and test the learned {relation} implication"),json!({
                        "originalGoalDraftDigest":goal["digest"],"sourceDraftDigest":goal["digest"],"actualOriginalRuleDigest":r["ruleDigest"],"actualCurrentConditionalPrediction":prediction,
                        "actualCurrentSourcePin":{"sourceId":source["sourceId"],"sourceSha256":source["sourceSha256"],"sourceScopeDigest":source["sourceScopeDigest"]},
                        "actualOriginalMissingRolePointer":target,"actualExactCurrentGoalRoleCandidate":exact_gap,
                        "actualOutcomeAlreadyObserved":false,"freshIndependentOriginalOutcomeRequired":true,"historicalValuesReused":false,"externalReadAuthorized":false
                    }),target,if exact_gap{5}else{2},if exact_gap{117}else{89},4,true);
                }
                // Do not separately re-request an already performed
                // antecedent check; the new missing outcome is the gap.
                continue;
            }
            if relevant.is_empty(){continue;}
            let contradicted=r["contradictingIndependentCurrentSources"].as_u64().unwrap_or(0);
            let supported=r["supportedIndependentCurrentSources"].as_u64().unwrap_or(0);
            if contradicted>0{
                offer(&mut proposals,"review-current-source-principle-hypothesis",&format!("Distinguish why the learned {relation} relation fails on current {} evidence",relevant.join(", ")),
                    json!({"currentPrincipleProfileDigest":profile["digest"],"ruleDigest":r["ruleDigest"],"currentRoleMappings":mappings,"relation":relation,"currentContradictingSourceCount":contradicted,"actualCounterexampleRevisionProposals":r["counterfactualRevisionProposals"],"actualOriginalCurrentContraryObservationAssessments":r["currentRelationAssessments"],"currentSupportingSourceCount":supported,"freshRelationEstablished":false,"historicalValuesReused":false,"requiredIndependentOriginalObservation":true}),&relevant.join(" / "),relevant.len().max(2),109,6,true);continue;
            }
            if supported>0&&r["state"]!="current-role-disambiguation-needed"{continue;} // current observed check already performed
            let discriminators=r["informativeObservationProposals"].as_array().into_iter().flatten().filter(|p|p["digest"].as_str()==Some(sha(&p["body"].to_string()).as_str())).flat_map(|p|p["body"]["observationProposals"].as_array().into_iter().flatten()).filter(|p|p["relationOutcomeUsedToChooseMapping"]==false).max_by_key(|p|p["distinguishedHypothesisPairs"].as_u64().unwrap_or(0));
            let title=if discriminators.is_some(){format!("Resolve competing {relation} role mappings for {} with the most distinguishing original observation",relevant.join(", "))}else{format!("Check whether a previously learned {relation} principle applies to {}",relevant.join(", "))};
            offer(&mut proposals,"review-current-source-principle-hypothesis",&title,json!({"currentPrincipleProfileDigest":profile["digest"],"ruleDigest":r["ruleDigest"],"currentRoleMappings":mappings,"relation":relation,"bestCurrentDiscriminatingObservation":discriminators,"freshRelationEstablished":false,"historicalValuesReused":false,"requiredIndependentOriginalObservation":true}),&relevant.join(" / "),relevant.len(),if discriminators.is_some(){95}else{81},4,true);
        }
    }
    let mut current_original_graph=Value::Null;
    if q["sourceObservations"].as_array().is_some_and(|r|!r.is_empty()){
        let mut graph_query=q.clone();graph_query["goalDraft"]=goal.clone();
        current_original_graph=super::research_evidence_graph::study(&graph_query,c)?;
        let graph=&current_original_graph;
        let graph_body=&graph["body"];
        if graph_body["attributedDirectedRelations"].as_array().is_some_and(|r|!r.is_empty()){
            offer(&mut proposals,"review-unified-knowledge-revision","Derive and assess transferable abstractions from actual source relation pathways",
                json!({"evidenceGraphScopeDigest":graph_body["scopeDigest"],"nativeContinuation":"cognition.integration.hybrid_workflow.revise_knowledge"}),
                "general relation abstraction",4,87,4,true);
        }
        if graph_body["crossSourceJoinChoices"].as_array().is_some_and(|r|!r.is_empty()){
            offer(&mut proposals,"review-original-evidence-graph","Reconcile the selected original sources across identity, time and measurement regimes",
                json!({"evidenceGraphScopeDigest":graph_body["scopeDigest"],"originalEvidenceGraphDigest":graph["digest"],
                    "nativeContinuation":"cognition.integration.hybrid_workflow.reconcile_original_evidence"}),
                "original evidence correspondence",3,85,5,true);
        }
        for r in graph_body["conflictingOrChangingObservations"].as_array().into_iter().flatten(){
            let role=r["logicalProperty"].as_str().unwrap_or("original observation");
            offer(&mut proposals,"resolve-original-evidence-contradiction",&format!("Acquire independent comparable evidence for {role}"),
                json!({"graphDigest":graph["digest"],"conflictDigest":r["conflictDigest"],"requirement":r["nextObservationRequirement"],
                    "goalImpact":r["goalImpact"],"originalObservationConflict":r["kind"]}),role,4,115,2,true);
        }
    }

    for m in gb["missingEvidence"].as_array().into_iter().flatten(){
        stop(c)?;let impact=downstream(gb,m["node"].as_str().unwrap_or(""));
        acquisition_actions(&mut proposals,m,&goal["digest"],impact,false)?;
    }
    for m in rb["missingEvidence"].as_array().into_iter().flatten(){
        stop(c)?;acquisition_actions(&mut proposals,m,&research["digest"],2,true)?;
    }
    for r in rb["originalSourceResearchProposals"].as_array().into_iter().flatten(){
        offer(&mut proposals,"review-original-public-research-query","Review the original-source research query and actual read mechanism",
            json!({"researchAgendaDigest":research["digest"],"capabilityId":r["capabilityId"],"revision":r["revision"],
                "proposedOriginalSourceQuery":r["proposedOriginalSourceQuery"],"requiredUnresolvedInputs":r["requiredUnresolvedInputs"],
                "queryDisclosedExternally":false,"separatePublicSourceScopeRequired":true}),"fresh independent research source",2,61,3,true);
    }
    if gb["status"]=="workflow-competence-unresolved"{
        let scope=json!({"goalDraftDigest":goal["digest"],"desiredOutcome":objective,
            "sourceDisjointFitAndEvaluationRequired":true,"nativeContinuation":"cognition.integration.hybrid_workflow.acquire_competence"});
        offer(&mut proposals,"acquire-missing-original-goal-competence","Acquire a new original capability that can produce the requested outcome",scope,
            objective,4,91,0,true);
        // Existing shared engineering mechanisms can derive an original
        // construction contract for a genuinely unsupported goal. A probe
        // nominates the real native construction request, not a fictional skill.
        let root=format!("original-goal:{}",sha(objective));
        let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
        match engineering::probe_original_construction(objective,&root,memory,c){
            Ok(Some(request)) if request["externalEffectsAuthorized"]==false&&request["publicationAuthorized"]==false=>{
                offer(&mut proposals,"review-native-original-project-construction","Develop an original source mechanism from the actual objective contract",
                    json!({"goalDraftDigest":goal["digest"],"sourceConstructionRequest":request,"constructionRequestDigest":sha(&request.to_string()),
                        "sourceRoot":root,"publicationAuthorized":false}),objective,4,97,5,true);
            }
            Err(e) if c.load(Ordering::Acquire)=>return Err(e),
            _=>{} // unsupported construction does not hide other evidence routes
        }
    }
    if gb["status"]=="review-source-derived-workflow"{
        if gb["nodes"].as_array().is_some_and(|n|n.len()>=2){
            offer(&mut proposals,"acquire-portable-composite-goal-skill","Learn a reusable composition of the independently derived goal graph",
                json!({"goalDraftDigest":goal["digest"],"nativeContinuation":"cognition.integration.hybrid_workflow.acquire_composite_skill",
                    "originalValuesEmbeddedInSkill":false,"freshIndependentAssessmentRequired":true}),
                objective,gb["nodes"].as_array().unwrap().len(),83,5,true);
        }

        offer(&mut proposals,"review-complete-typed-workflow","Compile the currently complete typed source-derived workflow for exact review",
            json!({"goalDraftDigest":goal["digest"],"nativeContinuation":"cognition.integration.hybrid_workflow.compile_reviewed_goal",
                "actualExecutionEstablished":false}),objective,gb["nodes"].as_array().map(Vec::len).unwrap_or(1),83,10,true);
    }
    let mut current_knowledge=Value::Null;
    if q["sourceObservations"].as_array().is_some_and(|r|!r.is_empty())&&(!q["priorKnowledgeRevision"].is_null()||!q["knowledgeRevision"].is_null()){
        let mut current=q.clone();current["goalDraft"]=goal.clone();
        let k=if current_original_graph.is_object(){super::knowledge_revision::revise_from_current_graph(&current,&current_original_graph,c)?}
            else{super::knowledge_revision::revise(&current,c)?};
        current_knowledge=k.clone();
        offer(&mut proposals,"review-unified-knowledge-revision","Reassess source-backed abstractions and dependent native skills from current original evidence",
            json!({"knowledgeRevisionDigest":k["digest"],"nativeContinuation":"cognition.integration.hybrid_workflow.revise_knowledge"}),
            "reusable causal and discriminative knowledge",4,95,5,true);
        for imp in k["body"]["improvementContracts"].as_array().into_iter().flatten(){
            let role=imp["logicalRole"].as_str().unwrap_or("original learned capability");
            offer(&mut proposals,"review-original-knowledge-improvement",&format!("Construct and differentially evaluate a revised mechanism for {role}"),
                json!({"knowledgeRevisionDigest":k["digest"],"selectedImprovementDigest":imp["improvementDigest"],"actualAffectedSkill":imp["baselineSkillDigest"],
                    "requiresFreshIndependentAssessment":true,"activationAuthorized":false}),
                role,4,110,5,true);
        }
    }
    work_actions(&mut proposals,&work,&goal["digest"],gb,q);
    let mut pre_deferred=proposals.deferred.keys().chain(proposals.compact_deferred.iter()).cloned().collect::<Vec<_>>();
    pre_deferred.sort();pre_deferred.dedup();
    let unretained_deferred=proposals.omitted_deferred;
    let frontier_extent=proposals.used.saturating_add(proposals.deferred_used);
    let mut ranked=Vec::new();let mut suppressed=Vec::new();
    for(_, (mut p,_,_))in proposals.entries{
        let disposition=super::experience_acquisition::action_disposition(&acquisition,&p.body,&p.roles);
        if disposition["redundantAlreadyRetainedCapabilityReview"]==true||disposition["requiresFreshOriginalEvidenceBeforeRepeatedMechanismAcquisition"]==true{suppressed.push(json!({"actionDigest":p.body["actionDigest"],"kind":p.body["kind"],"disposition":disposition}));continue;}
        p.body["actualUnifiedAcquisitionDisposition"]=disposition.clone();
        let old=old_actions.contains(st(&p.body,"actionDigest")?);
        let score=p.base+((p.impact as f64).ln_1p()*15.) as i64+p.readiness+disposition["typedAcquisitionPriorityAdjustment"].as_i64().unwrap_or(0)+if p.novel{8}else{0}-if old{60}else{0};
        p.body["priority"]=json!({"score":score,"actualGoalOrEvidenceDependenciesUnblocked":p.impact,
            "newCapabilityOrEvidenceRequested":p.novel,"reviewReadiness":p.readiness,
            "sameProposalAlreadyPresentedWithUnchangedEvidence":old,"priorityIsNotOutcomeQualification":true});
        p.body["coveredRoles"]=json!(p.roles);
        ranked.push((score,p.body));
    }
    ranked.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1["actionDigest"].as_str().cmp(&b.1["actionDigest"].as_str())));
    let action_budget=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let mut action_bytes=0u64;let mut actions=Vec::new();let mut deferred_actions=pre_deferred.into_iter().map(Value::String).collect::<Vec<_>>();for(_,action)in ranked{let extent=action.to_string().len() as u64;if action_bytes.saturating_add(extent)>action_budget{deferred_actions.push(action["actionDigest"].clone());continue;}action_bytes+=extent;actions.push(action);}
    let strategies=super::discovery_strategy::strategies(gb,rb,&actions,&work,c)?;
    let strategic_first=strategies["candidateStrategyAlternatives"].as_array().and_then(|plans|plans.first())
        .and_then(|p|p["body"]["orderedConditionalReviewStages"].as_array()).and_then(|stages|stages.first())
        .and_then(|stage|stage["steps"].as_array()).into_iter().flatten().filter_map(|step|step["selectedActionDigest"].as_str())
        .filter_map(|id|actions.iter().find(|a|a["actionDigest"]==id&&a["priority"]["sameProposalAlreadyPresentedWithUnchangedEvidence"]==false))
        .max_by_key(|a|a["priority"]["score"].as_i64().unwrap_or(0));
    let next=strategic_first.or_else(||actions.iter().find(|a|a["priority"]["sameProposalAlreadyPresentedWithUnchangedEvidence"]==false)).cloned().unwrap_or(Value::Null);
    let mut graph_input=q.clone();graph_input["goalDraft"]=goal.clone();graph_input["actualUnifiedAcquisitionAgenda"]=acquisition.clone();graph_input["actualSharedConceptualInvestigation"]=investigation.clone();
    let mut outcomes=graph_input["actualExperienceOutcomeLedger"].as_array().cloned().unwrap_or_default();
    outcomes.extend(acquisition["body"]["selectedActualWorkLearningTransitions"].as_array().into_iter().flatten().map(|r|r["actualUnifiedExperienceOutcome"].clone()).filter(Value::is_object));graph_input["actualExperienceOutcomeLedger"]=json!(outcomes);
    let graph=super::experience_kernel::build(&graph_input,c)?;let graph=super::experience_kernel::planning_view(&graph);
    let body=json!({"schema":"asterion.control.next-discovery-supervisor/1","originalObjective":objective,"actualUnifiedExperienceAcquisitionAgenda":acquisition,"actualSharedConceptualInvestigation":investigation,"actualUnifiedExperienceGraph":graph,"suppressedExperienceActions":suppressed,
        "goalDraftDigest":goal["digest"],"researchAgendaDigest":research["digest"],"evidenceRevision":current_revision,
        "originalSourceObligationContract":gb["sourceObligationContract"],"independentOriginalObjectiveCoverageReview":gb["independentOriginalObjectiveCoverageReview"],
        "rankedActions":actions,"actualResourceDeferredActionDigests":deferred_actions,"actualAdditionalResourceDeferredActionExtent":unretained_deferred,"actualLiveProposalFrontierBytes":frontier_extent,"actualDeferredScopeReconstructableFromCurrentSourceRevision":true,"actualDurablePrinciplePlanningExtent":durable_principle_extent,"candidateOriginalGoalStrategies":strategies,"recommendedNextDiscovery":next,"unchangedPreviouslyPresentedActionDigests":old_actions,"selectedSettledWorkPins":work.iter().map(|w|json!({"taskId":w["taskId"],"resultPin":w["resultPin"]})).collect::<Vec<_>>(),
        "producerCompletionClaimsUsedAsOutcomeEvidence":false,"actualObjectiveFulfillmentEstablished":false,
        "automaticExternalExecutionAuthorized":false,"externalEffectsAuthorized":false});
    Ok(json!({"state":"review-next-discovery-proposals","body":body,"digest":sha(&body.to_string()),"goalDraft":goal,"researchAgenda":research, "knowledgeRevision":current_knowledge,"currentOriginalEvidenceGraph":current_original_graph,"externalEffectsAuthorized":false}))
}
/// Invoke only a reviewed, currently source-bound, pure local continuation.
/// External reads are returned for their existing exact-URI review, and
/// document/skill transfers retain their specialist host review boundaries.
pub(super) fn advance(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;
    if q.get("selectedStrategyDigest").is_some(){return advance_strategy(q,c);}

    let objective=st(q,"objective")?;
    let agenda=&q["reviewedDiscovery"];let body=exact(agenda,objective,&["asterion.control.next-discovery-supervisor/1"])?;
    let selected=st(q,"selectedActionDigest")?;
    let action=body["rankedActions"].as_array().into_iter().flatten().find(|a|a["actionDigest"]==selected).ok_or("E_SCOPE: exact selected next discovery action required")?;
    let goal=&q["goalDraft"];let _=exact(goal,objective,&["asterion.control.goal-backward-workflow-draft/1"])?;
    let null=Value::Null;let research=q.get("researchAgenda").unwrap_or(&null);
    if !research.is_null(){exact(research,objective,&["asterion.control.explanatory-research-agenda/1","asterion.control.pre-observation-research-agenda/1"])?;}
    let work=selected_work(q)?;
    if body["evidenceRevision"]!=revision(q,goal,research,&work)||body["goalDraftDigest"]!=goal["digest"]||body["researchAgendaDigest"]!=research["digest"]{
        return Err("E_SCOPE: next discovery's original evidence and capability state changed; replan".into());
    }
    let scope=&action["exactScope"];
    let result=match action["kind"].as_str(){
        Some("review-complete-typed-workflow")=>goal_workflow_adapter::compile_reviewed_goal(q,goal,c)?,
        Some("review-unified-knowledge-revision")=>{
            let mut query=q.clone();query["goalDraft"]=goal.clone();super::knowledge_revision::revise(&query,c)?
        },
        Some("review-original-knowledge-improvement")=>{
            let mut query=q.clone();
            if agenda["knowledgeRevision"]["digest"]!=scope["knowledgeRevisionDigest"]{
                return Err("E_SCOPE: exact source-derived knowledge revision changed".into());
            }
            query["knowledgeRevision"]=agenda["knowledgeRevision"].clone();
            query["selectedImprovementDigest"]=scope["selectedImprovementDigest"].clone();
            super::knowledge_improvement::improve(&query,c)?
        },
        Some("review-original-evidence-graph")=>{
            let mut query=q.clone();query["goalDraft"]=goal.clone();super::research_evidence_graph::study(&query,c)?
        },
        Some("review-current-source-principle-hypothesis")=>json!({"state":"review-current-source-principle-observation","selectedScope":scope,"historicalOutcomeTreatedAsCurrent":false,"actualReadAuthorized":false,"externalEffectsAuthorized":false}),
        Some("resolve-original-evidence-contradiction")=>json!({"state":"review-next-original-evidence-acquisition",
            "selectedScope":scope,"externalEffectsAuthorized":false,"actualReadAuthorized":false}),

        Some("acquire-portable-composite-goal-skill")=>{
            let mut acquisition=q.clone();acquisition["goalDraft"]=goal.clone();acquisition["reviewedGoalDraftDigest"]=goal["digest"].clone();
            super::goal_composite_skill::acquire(&acquisition,c)?
        },

        Some("review-native-original-project-construction")=>{
            let mut request=scope["sourceConstructionRequest"].clone();
            if scope["constructionRequestDigest"]!=sha(&request.to_string())||request["externalEffectsAuthorized"]!=false||request["publicationAuthorized"]!=false{
                return Err("E_SCOPE: exact pure original construction proposal changed".into());
            }
            if let Some(cursor)=q.get("constructionCheckpoint"){request["checkpoint"]=cursor.clone();}
            request["grant"]=q["grant"].clone();
            engineering::execute_cancelable(&request,c)?
        }
        Some("review-discovered-original-interface")=>{
            let draft=if scope["sourceDraftDigest"]==goal["digest"]{goal}else if scope["sourceDraftDigest"]==research["digest"]{research}else{return Err("E_SCOPE: selected symbolic interface draft changed".into())};
            let source=q["sourceObservations"].as_array().into_iter().flatten().find(|s|s["sourceId"]==scope["sourceId"]&&s["sourceScopeDigest"]==scope["sourceScopeDigest"]&&s["sourceSha256"]==scope["originalContractSha256"])
                .ok_or("E_SCOPE: exact original interface document no longer selected")?;
            goal_source_discovery::review(&json!({"goalDraft":draft,"candidateDigest":scope["candidateDigest"],"originalSource":source,
                "publicInputs":q["connectorPublicInputs"],"publicInputsDeclared":q["connectorPublicInputsDeclared"]}),c)?
        }
        Some("revise-actual-failed-competence")=>{
            if q["priorFailureLearningReceipt"]["digest"]!=scope["actualFailedCompetenceLearningBasis"]["failureLearningReceiptDigest"]||
                q["priorFailureTaskId"]!=scope["taskId"]||q["priorFailureResultPin"]!=scope["resultPin"]||q["previousFailureDiagnosticReviewed"]!=true{
                json!({"state":"review-exact-previous-failure-and-new-independent-assessment","selectedScope":scope,"externalEffectsAuthorized":false,
                    "priorFailedHoldoutLabelsNotReused":true})
            }else{
                let mut acquisition=q.clone();acquisition["goalDraft"]=goal.clone();
                let role=scope["actualFailedCompetenceLearningBasis"]["originalFieldRole"].as_str().unwrap_or("");
                let choices=goal["body"]["missingEvidence"].as_array().into_iter().flatten().filter(|m|m["logicalRole"]==role).collect::<Vec<_>>();
                if choices.len()==1{acquisition["selectedGap"]=json!({"node":choices[0]["node"],"inputPath":choices[0]["inputPath"]});}
                goal_competence_acquisition::acquire(&acquisition,c)?
            }
        },
        Some("acquire-missing-workflow-competence"|"acquire-missing-original-goal-competence")=>{
            let mut acquisition=q.clone();acquisition["goalDraft"]=goal.clone();
            if scope["ordinaryFailureCurriculum"].is_object(){if q["fitSourceIds"].as_array().is_none_or(Vec::is_empty)||q["evaluationSourceIds"].as_array().is_none_or(Vec::is_empty){return Ok(json!({"state":"review-ordinary-error-construction-and-independent-source-selection","selectedActionDigest":selected,"selectedScope":scope,"actualPriorErrorCaseIsConstructionOnly":true,"externalEffectsAuthorized":false}));}acquisition["ordinaryFailureCurriculum"]=scope["ordinaryFailureCurriculum"].clone();acquisition["actualOrdinaryFailureCurriculumReviewed"]=json!(true);acquisition["selectedGap"]=Value::Null;
                // Discovery can expose exact mapping candidates, but an
                // ordinary failure revision must enter separately reviewed
                // durable Work to preserve independent evaluation and
                // recoverable incumbent comparison outside this dialogue.
                if let Some(o)=acquisition.as_object_mut(){o.remove("selectedMappingDigest");o.remove("scopeDigest");o.remove("checkpoint");}
            }
            if scope["actualBoundaryIndependentInterfacePair"].is_object(){
                super::experience_acquisition::reviewed_boundary_source_pair(&acquisition,scope,&body["actualUnifiedExperienceAcquisitionAgenda"])?;
                if q["fitSourceIds"].as_array().is_none_or(Vec::is_empty)||q["evaluationSourceIds"].as_array().is_none_or(Vec::is_empty){return Ok(json!({"state":"review-alternative-original-construction-and-independent-source-selection","selectedActionDigest":selected,"selectedScope":scope,"actualExplicitConstructionAndIndependentSourceSelectionRequired":true,"externalEffectsAuthorized":false}));}
            }
            if action["kind"]=="acquire-missing-workflow-competence"{
                acquisition["selectedGap"]=json!({"node":scope["gap"]["node"],"inputPath":scope["gap"]["inputPath"]});
            }
            goal_competence_acquisition::acquire(&acquisition,c)?
        }
        Some("review-typed-partner-outcome-mechanism"|"acquire-fresh-discriminating-observation"|"review-original-public-research-query"|"acquire-original-source-observation"|
            "review-described-observation-mechanism"|"resolve-ambiguous-typed-producer"|"resolve-missing-observation-or-competence")=>{
            json!({"state":"review-next-original-evidence-acquisition","selectedScope":scope,"externalEffectsAuthorized":false,
                "actualReadAuthorized":false,"providerInvoked":false})
        }
        Some("review-reusable-explanatory-research-skill")=>{
            if q["researchSkill"]["digest"]!=scope["researchSkillDigest"]{return Ok(json!({"state":"review-fresh-explanatory-source-role-bindings","selectedScope":scope,"externalEffectsAuthorized":false}));}
            research_explanatory_agenda::study(q,c)?
        }
        _=>json!({"state":"review-specialist-continuation","selectedScope":scope,"externalEffectsAuthorized":false,
            "existingSpecialistOwnerReviewRequired":true})
    };
    // Underlying pure engine responses may omit the blanket flag; an actual
    // request to authorize an external effect is never passed through.
    if result["externalEffectsAuthorized"]==true||result["publicationAuthorized"]==true||result["activationAuthorized"]==true{
        return Err("E_SCOPE: discovery continuation unexpectedly claimed authority".into());
    }
    Ok(json!({"state":"review-next-discovery-continuation","selectedActionDigest":selected,"selectedAction":action,
        "nativeContinuationResult":result,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,
        "separateHostAuthorityStillRequiredForExternalActions":true}))
}

/// Explicitly reviewed current strategy first stage only. Each eligible
/// action re-enters the exact original action review path and inherits its
/// source/catalog verification. No source effect is executed here.
fn advance_strategy(q:&Value,c:&AtomicBool)->R<Value>{
    let objective=st(q,"objective")?;let agenda=&q["reviewedDiscovery"];let body=exact(agenda,objective,&["asterion.control.next-discovery-supervisor/1"])?;
    if q["reviewedFirstStrategyStage"]!=true{return Err("E_SCOPE: explicit review of first original strategy stage required".into());}
    let selected=st(q,"selectedStrategyDigest")?;
    let plan=body["candidateOriginalGoalStrategies"]["candidateStrategyAlternatives"].as_array().into_iter().flatten()
        .find(|p|p["digest"]==selected).ok_or("E_SCOPE: exact source-derived strategy selection required")?;
    let b=&plan["body"];if plan["digest"]!=sha(&b.to_string())||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: original strategy candidate changed".into());}
    let goal=&q["goalDraft"];exact(goal,objective,&["asterion.control.goal-backward-workflow-draft/1"])?;
    let null=Value::Null;let research=q.get("researchAgenda").unwrap_or(&null);let work=selected_work(q)?;
    if body["evidenceRevision"]!=revision(q,goal,research,&work)||body["goalDraftDigest"]!=goal["digest"]||b["originalGoalDraftDigest"]!=goal["digest"]{
        return Err("E_SCOPE: original strategy evidence changed, replan".into());
    }
    let stage=b["orderedConditionalReviewStages"].as_array().and_then(|a|a.first()).ok_or("E_SCOPE: no current reviewed original strategy stage")?;
    let steps=stage["steps"].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: original strategy stage needs source revision")?;
    if !steps.iter().any(|a|a["selectedActionDigest"]==q["selectedActionDigest"]){return Err("E_SCOPE: selected action is not in the exact first strategy stage".into());}
    let mut executed=Vec::new();let mut pending=Vec::new();
    for step in steps{
        stop(c)?;let id=st(step,"selectedActionDigest")?;
        let action=body["rankedActions"].as_array().into_iter().flatten().find(|a|a["actionDigest"]==id&&a["exactScope"]==step["exactOriginalScope"]).ok_or("E_INTEGRITY: strategy action no longer matches original review")?;
        // Pure structural analysis and native workflow review can run
        // locally; experimental acquisitions, source construction, and
        // real tool reads remain separate exact specialist decisions.
        let pure=matches!(action["kind"].as_str(),Some("review-original-evidence-graph"|"review-unified-knowledge-revision"|"review-complete-typed-workflow"));
        if pure&&executed.len()<3{
            let mut query=q.clone();query.as_object_mut().unwrap().remove("selectedStrategyDigest");query.as_object_mut().unwrap().remove("reviewedFirstStrategyStage");
            query["selectedActionDigest"]=json!(id);
            match advance(&query,c){
                Ok(result)=>executed.push(json!({"selectedActionDigest":id,"actualPureNativeContinuationInvoked":true,"actualResult":result,"independentOutcomeEvidenceEstablished":false})),
                Err(e) if c.load(Ordering::Acquire)=>return Err(e),
                Err(e)=>pending.push(json!({"selectedActionDigest":id,"state":"pure-native-continuation-unresolved","actualDiagnostic":e,"separateOriginalScopeReviewRequired":true}))
            }
        }else{pending.push(json!({"selectedActionDigest":id,"state":"existing-specialist-review-required","exactScope":action["exactScope"],"executionAuthorized":false}));}
    }
    Ok(json!({"state":"original-strategy-first-stage-reviewed","selectedStrategyDigest":selected,"originalStrategyEvidenceRevision":body["evidenceRevision"],
        "actualPureNativeContinuationReceipts":executed,"pendingExistingSpecialistReviews":pending,"laterStagesRequireActualSettledOutcomeAndReplanning":true,
        "originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"automaticExternalExecutionAuthorized":false}))
}
