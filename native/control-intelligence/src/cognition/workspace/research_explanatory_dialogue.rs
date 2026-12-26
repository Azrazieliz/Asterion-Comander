//! Contextual research reasoning over currently admitted original structured
//! sources. A user question can start pure exploratory analysis; mixed-source
//! episode identity and independent assessment always remain explicit review.
use super::*;
use crate::cognition::research_explanatory_agenda;
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if !s.meaning.is_null()||!s.objective_analysis_authorized||s.evidence.is_empty(){return Ok(false);}
    let original=s.text.trim();
    let lower=original.to_ascii_lowercase();
    let explanatory=lower.starts_with("why ")||lower.starts_with("what explains ")||
        lower.starts_with("investigate why ")||lower.starts_with("investigate the causes ")||
        lower.starts_with("compare explanations ")||lower.starts_with("explain the causes ");
    if !explanatory{return Ok(false);}
    let (observations,scopes)=s.evidence.goal_workflow_sources()?;
    if observations.as_array().is_none_or(Vec::is_empty){return Ok(false);}
    let mut q=json!({"objective":original,"sourceObservations":observations,"sourceScopes":scopes,
        "skills":s.discourse["nativeComputationSkillCatalog"],"catalog":s.integration_catalog,"externalEffectsAuthorized":false,"grant":grant});
    let contract=&s.objective_analysis["sourceObligationContract"];
    if contract["originalObjective"]==original&&contract.is_object(){q["sourceObligationContract"]=contract.clone();}
    let preview=research_explanatory_agenda::study(&q,cancel)?;
    let choices=preview["views"].as_array().into_iter().flatten().filter(|v|v["targetChoices"].as_array().is_some_and(|a|!a.is_empty())).collect::<Vec<_>>();
    let result=if preview["state"]=="review-original-explanatory-evidence"&&choices.len()==1{
        let v=choices[0];
        let target=v["targetChoices"].as_array().unwrap();
        if v["sameEpisodeIdentityRequiresOwnerReview"]==false&&target.len()==1{
            // The currently selected source already admits the pure reading;
            // this is internal exploratory comparison, not an experiment.
            q["scopeDigest"]=preview["scopeDigest"].clone();
            q["selectedStudy"]=json!({"fitViewDigest":v["viewDigest"],"targetRole":target[0]["fieldRole"]});
            research_explanatory_agenda::study(&q,cancel)?
        }else{preview}
    }else{preview};
    let status=result["state"].as_str().unwrap_or("");
    s.meaning=json!({"act":"source-grounded-explanatory-research","composition":"competing-hypothesis-agenda/1","utteranceSource":s.source,
        "operandSources":s.evidence.roots().collect::<Vec<_>>(),"causalDirectionEstablished":false,"externalEffectsAuthorized":false});
    let text=match status{
        "explanatory-hypotheses-and-observation-agenda"=>{
            let b=&result["body"];
            let n=b["predictiveHypotheses"].as_array().map(Vec::len).unwrap_or(0);
            let causal=b["causalOrientationAlternatives"].as_array().map(Vec::len).unwrap_or(0);
            let requests=b["discriminatingObservations"].as_array().into_iter().flatten().filter_map(|r|r["acquisitionObjective"].as_str()).take(3).collect::<Vec<_>>();
            format!("I compared {n} predictive explanations and retained {causal} possible causal orientations for the selected original observations. The observed patterns do not establish causal direction. The most useful new evidence is: {}",if requests.is_empty(){"independent measurements and episode chronology".into()}else{requests.join(" ")})
        },
        "research-evidence-acquisition-needed"=>"I can formulate the competing explanation classes, but the selected original evidence does not yet contain a structured observation set. I identified the evidence to acquire; no observation or intervention has been invented.".into(),
        _=>"I found several possible source views or response roles. Review the exact original table or episode join and intended target before comparing competing explanations; I will not assume that equal-looking source keys refer to the same event.".into(),
    };
    s.answers=json!({"status":"source-grounded-explanatory-research","candidate":result,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    Ok(true)
}
