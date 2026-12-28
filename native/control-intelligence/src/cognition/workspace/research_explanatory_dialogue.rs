//! Contextual research reasoning over currently admitted original structured
//! sources. A user question can start pure exploratory analysis; mixed-source
//! episode identity and independent assessment always remain explicit review.
use super::*;
use crate::cognition::research_explanatory_agenda;
/// A single unambiguous pair of currently selected original standalone
/// observations can support an actual independent research comparison. Freeze
/// fit versus assessment by source view identity, never prediction outcomes.
fn independent_pair(preview:&Value,observations:&Value)->Option<Value>{
 let views=preview["views"].as_array()?;let mut pairs=Vec::new();for(i,a)in views.iter().enumerate(){for b in views.iter().skip(i+1){
  if a["sameEpisodeIdentityRequiresOwnerReview"]!=false||b["sameEpisodeIdentityRequiresOwnerReview"]!=false||a["fields"]!=b["fields"]{continue;}
  let (Some(at),Some(bt))=(a["targetChoices"].as_array().filter(|v|v.len()==1),b["targetChoices"].as_array().filter(|v|v.len()==1))else{continue;};if at[0]["fieldRole"]!=bt[0]["fieldRole"]{continue;}
  let (Some(aa),Some(bb))=(a["sourceTables"].as_array().filter(|v|v.len()==1),b["sourceTables"].as_array().filter(|v|v.len()==1))else{continue;};if aa[0]["sourceId"]==bb[0]["sourceId"]||aa[0]["sourceSha256"]==bb[0]["sourceSha256"]{continue;}
  let get=|t:&Value|observations.as_array()?.iter().find(|r|r["sourceId"]==t["sourceId"]&&r["sourceSha256"]==t["sourceSha256"]&&r["sourceScopeDigest"]==t["scopeDigest"]&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false);
  let(Some(ar),Some(br))=(get(&aa[0]),get(&bb[0]))else{continue;};let witnesses=|r:&Value|std::iter::once(r["sourceSha256"].as_str().unwrap_or("").to_owned()).chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();if !witnesses(ar).is_disjoint(&witnesses(br)){continue;}
  let fields=a["fields"].as_object()?;if fields.len()<2||fields.len()>9{continue;}let target=at[0]["fieldRole"].as_str()?;
  let all_vary=|t:&Value,r:&Value|->Option<bool>{let doc:Value=serde_json::from_str(r["sourceJson"].as_str()?).ok()?;let values=doc.pointer(t["collectionPointer"].as_str()?)?.as_array()?;Some(fields.keys().all(|k|values.iter().filter_map(|v|v.get(k)).map(Value::to_string).collect::<BTreeSet<_>>().len()>1))};if all_vary(&aa[0],ar)!=Some(true)||all_vary(&bb[0],br)!=Some(true){continue;}
  let(fit,assessment)=if a["viewDigest"].as_str()<b["viewDigest"].as_str(){(a,b)}else{(b,a)};let bindings=fields.keys().map(|k|(k.clone(),json!(k))).collect::<serde_json::Map<String,Value>>();pairs.push(json!({"fitViewDigest":fit["viewDigest"],"targetRole":target,"assessmentViewDigest":assessment["viewDigest"],"assessmentRoleBindings":bindings}));
 }}if pairs.len()==1{pairs.pop()}else{None}
}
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
    let documents=s.evidence.explanatory_prose_documents()?;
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
    let result=if preview["state"]=="review-original-explanatory-evidence"&&independent_pair(&preview,&observations).is_some(){
        q["scopeDigest"]=preview["scopeDigest"].clone();q["selectedStudy"]=independent_pair(&preview,&observations).unwrap_or(Value::Null);match research_explanatory_agenda::study(&q,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_SCOPE")||e.starts_with("E_EVIDENCE")=>preview,Err(e)=>return Err(e)}
    }else if preview["state"]=="review-original-explanatory-evidence"&&choices.len()==1{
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
    // Actual source-attributed relational meaning belongs in the user-facing
    // research dialogue, not just the numerical model count. Partial native
    // role scope remains explicitly attributed and does not become causal
    // proof. Use the same native ordinary source realization mechanism.
    let body=&result["body"];let claims=body["attributedOriginalExplanatoryClaims"].as_array().or_else(||body["attributedExplanatoryClaims"].as_array());if let Some(claims)=claims{
        let mut displayed=BTreeSet::<String>::new();let mut remaining=grant["work"].as_u64().unwrap_or(4096)/16;let mut extent=0u64;let byte_limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4096;
        for claim in claims{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native explanatory research source realization".into());}if remaining<16{break;}remaining-=16;
            let partial=&claim["actualAttributedPartialExplanatoryRoleScope"];let realized=if partial.is_object(){source_document_attributed_scope::surface_clause_interpretation(partial,&s.language)}else{let atom=if claim["attributedRelation"].is_object(){&claim["attributedRelation"]}else{&claim["attributedHypothesis"]};if atom.is_object(){dialogue::realize_document_conclusion(s,atom,grant,cancel)?}else{None}};
            let Some(statement)=realized else{continue;};if !displayed.insert(statement.clone()){continue;}let size=statement.len()as u64;if extent.saturating_add(size)>byte_limit{break;}extent+=size;let intro=if partial.is_object(){""}else{match s.language.as_str(){"fr"=>"Selon l'interprétation de la source originale : ","de"=>"Nach der Interpretation der Originalquelle: ","ja"=>"元の資料の解釈では：",_=>"According to the original source reading: "}};text.push_str("\n\n");text.push_str(intro);text.push_str(&statement);
        }
        if !displayed.is_empty(){let note=match s.language.as_str(){"fr"=>" Ces éléments proviennent des sources; ils ne démontrent pas à eux seuls la direction d'un effet.","de"=>" Diese Aussagen stammen aus den Quellen und belegen für sich keine Wirkungsrichtung.","ja"=>" これらは資料の記述であり、因果の方向を独立して証明するものではありません。",_=>" These are attributed source interpretations; they do not independently establish a causal direction."};text.push_str(note);}
    }
    text.push_str(&project_relational_knowledge_dialogue::summary(&relation));
    s.answers=json!({"status":"source-grounded-explanatory-research","candidate":result,"projectCompetenceBinding":project_binding,
        "currentFreshRetainedRelationMethodAssessment":relation,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    Ok(true)
}
