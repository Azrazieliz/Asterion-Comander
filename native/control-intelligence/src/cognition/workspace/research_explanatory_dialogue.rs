//! Contextual research reasoning over currently admitted original structured
//! sources. A user question can start pure exploratory analysis; mixed-source
//! episode identity and independent assessment always remain explicit review.
use super::*;
use crate::cognition::research_explanatory_agenda;
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
    let original=s.text.trim().to_owned();
    let lower=original.to_ascii_lowercase();
    let tokens=lower.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).collect::<BTreeSet<_>>();
    let explanatory=tokens.contains("why")||tokens.contains("cause")||tokens.contains("causes")||
        tokens.contains("explanations")||tokens.contains("influence")||
        (tokens.contains("explain")&&(tokens.contains("change")||tokens.contains("difference")||tokens.contains("trend")))||
        tokens.contains("contributed")||tokens.contains("factor")||tokens.contains("factors");
    if !explanatory{return Ok(false);}
    let (observations,scopes)=autonomous_goal_dialogue::actual_original_observations(s)?;
    let documents=s.evidence.explanatory_documents()?;
    if observations.as_array().is_none_or(Vec::is_empty)&&documents.as_array().is_none_or(Vec::is_empty){return Ok(false);}
    let mut q=json!({"objective":original,"sourceObservations":observations,"sourceScopes":scopes,"originalExplanatoryDocuments":documents,
        "skills":project_competence_dialogue::skills(s),"catalog":s.integration_catalog,"externalEffectsAuthorized":false,"grant":grant});
    let contract=&s.objective_analysis["sourceObligationContract"];
    if contract["originalObjective"]==original&&contract.is_object(){q["sourceObligationContract"]=contract.clone();}
    let transferred=project_research_transfer::plan(s,&q,cancel)?;
    let mut project_binding=Value::Null;
    let result=if let Some((result,binding))=transferred{project_binding=binding;result}else{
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
    result};
    // Actual source text takes precedence over an empty statistical
    // investigation when the original relevant passages can be recovered.
    if result["state"]=="research-evidence-acquisition-needed"&&observations.as_array().is_none_or(Vec::is_empty)&&document_question_dialogue::answer(s,grant,cancel,false)?{return Ok(true);}
    let relation=project_relational_knowledge_dialogue::evaluate(s,&original,&observations,&scopes,grant,cancel)?;
    let mut support=project_binding["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
    support.extend(project_relational_knowledge_dialogue::dependencies(&relation));
    if !support.is_empty(){if !project_binding.is_object(){project_binding=json!({});}project_binding["sourceDependencies"]=json!(support);}
    let roots=scopes.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).chain(s.evidence.roots()).collect::<BTreeSet<_>>();
    let status=result["state"].as_str().unwrap_or("");
    s.meaning=json!({"act":"source-grounded-explanatory-research","composition":"competing-hypothesis-agenda/1","utteranceSource":s.source,
        "operandSources":roots,"causalDirectionEstablished":false,"externalEffectsAuthorized":false});
    let mut text=match status{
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
    text.push_str(&project_relational_knowledge_dialogue::summary(&relation));
    s.answers=json!({"status":"source-grounded-explanatory-research","candidate":result,"projectCompetenceBinding":project_binding,
        "currentFreshRetainedRelationMethodAssessment":relation,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    Ok(true)
}
