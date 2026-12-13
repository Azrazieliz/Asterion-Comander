//! Failure localization over immutable acquired evidence. Annotated holdouts
//! are accepted for evaluation only and never mutate the learned model.
use super::*;
use std::collections::BTreeSet;

pub(super) fn diagnose(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let input=text(request,"text")?;
    inspect(&model,input,request["language"].as_str(),request.get("observation"),request,cancel)
}
fn boundary(input:&str,start:usize,end:usize,surface:&str)->bool{
    let word=|c:char|c.is_alphanumeric()||c=='_';
    (!surface.chars().next().is_some_and(word)||!input[..start].chars().next_back().is_some_and(word))&&
    (!surface.chars().next_back().is_some_and(word)||!input[end..].chars().next().is_some_and(word))
}
pub(super) fn inspect(model:&LanguageModel,input:&str,language:Option<&str>,observation:Option<&Value>,request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut coverage=vec![false;input.len()];let mut matched_forms=Vec::new();
    for lexeme in array(&model.grammar,"lexemes")?{
        cancelled(cancel)?;
        if language.is_some_and(|lang|lexeme["language"]!=lang){continue;}
        for form in forms::licensed(lexeme,model,request,cancel)?{
            let surface=text(&form,"text")?;
            for(start,_)in input.match_indices(surface){let end=start+surface.len();
                if !boundary(input,start,end,surface){continue;}
                coverage[start..end].fill(true);
                matched_forms.push(json!({"byteSpan":[start,end],"form":form["id"],"lexeme":lexeme["id"],"category":lexeme["category"]}));
            }
        }
    }
    for rule in array(&model.grammar,"rules")?{for segment in array(rule,"segments")?{for atom in segment.as_array().ok_or("E_LANGUAGE_MODEL: segment")?{
        if let Some(literal)=atom["text"].as_str().filter(|v|!v.is_empty()){
            for(start,_)in input.match_indices(literal){let end=start+literal.len();if boundary(input,start,end,literal){coverage[start..end].fill(true);}}
        }
    }}}
    let mut gaps=Vec::new();let mut start=None;
    for(pos,c)in input.char_indices(){let uncovered=!c.is_whitespace()&&!coverage[pos];
        if uncovered&&start.is_none(){start=Some(pos);}
        if !uncovered{if let Some(a)=start.take(){gaps.push(json!({"byteSpan":[a,pos],"text":&input[a..pos],"kind":"unacquired-surface"}));}}
    }
    if let Some(a)=start{gaps.push(json!({"byteSpan":[a,input.len()],"text":&input[a..],"kind":"unacquired-surface"}));}
    for gap in &mut gaps{
        gap["morphologicalAnalyses"]=json!(forms::inverse(model,text(gap,"text")?,language,request,cancel)?);
    }
    let mut nodes=Vec::new();let mut counts=BTreeMap::<String,u64>::new();
    if let Some(row)=observation{
        if row["partition"]!="selection"||row["text"]!=input{return Err("E_LANGUAGE_EVALUATION: exact selection-only annotation required".into());}
        let source_nodes=array(&row["tree"],"nodes")?;let chars=input.chars().collect::<Vec<_>>();
        for node in source_nodes{
            cancelled(cancel)?;let mut reasons=BTreeSet::<String>::new();
            let category=node["category"].as_str().ok_or("E_LANGUAGE_EVALUATION: category")?;
            if !array(&model.grammar,"categories")?.iter().any(|value|value==category){reasons.insert("unacquired-category".into());}
            if let Some(id)=node["lexeme"].as_str(){
                if let Some(lexical)=array(&model.grammar,"lexemes")?.iter().find(|value|value["id"]==id){
                    let span=node["lexicalSpan"].as_array().filter(|v|v.len()==2).ok_or("E_LANGUAGE_EVALUATION: lexical span")?;
                    let a=span[0].as_u64().ok_or("E_LANGUAGE_EVALUATION: lexical start")? as usize;
                    let z=span[1].as_u64().ok_or("E_LANGUAGE_EVALUATION: lexical end")? as usize;
                    let surface=chars.get(a..z).ok_or("E_LANGUAGE_EVALUATION: lexical extent")?.iter().collect::<String>();
                    if !forms::licensed(lexical,model,request,cancel)?.iter().any(|f|f["text"]==surface){reasons.insert("unacquired-lexical-form".into());}
                    if !model.lexical_meanings.get(id).is_some_and(|values|values.iter().any(|value|value.value==node["lexicalMeaning"])){
                        reasons.insert("unacquired-lexical-meaning".into());
                    }
                }else{reasons.insert("unacquired-lexical-identity".into());}
            }
            for(key,value)in feature_values(&node["features"])?{
                if !model.grammar["featureDomains"][&key].as_array().is_some_and(|domain|domain.iter().any(|v|v==&value)){
                    reasons.insert("unacquired-feature-domain".into());
                }
            }
            let mut structural=0;let mut fully_aligned=0;let mut semantic_conditions=0;
            for rule in array(&model.grammar,"rules")?.iter().filter(|rule|rule["category"]==node["category"]){
                let mut shape=rule.clone();shape["requires"]=json!({});shape["lexicalFeatures"]=json!({});
                for child in shape["children"].as_array_mut().ok_or("E_LANGUAGE_MODEL: children")?{child["features"]=json!({});}
                if acquisition::matches_rule(&shape,node,source_nodes,&chars)?{structural+=1;}
                if acquisition::matches_rule(rule,node,source_nodes,&chars)?{
                    fully_aligned+=1;let actual=feature_values(&node["features"])?;
                    if model.rule_meanings.get(text(rule,"id")?).is_some_and(|recipes|recipes.iter().any(|r|r.features.iter().all(|(k,v)|actual.get(k)==Some(v)))){semantic_conditions+=1;}
                }
            }
            if structural==0{reasons.insert("unsupported-compositional-shape".into());}
            else if fully_aligned==0{reasons.insert("unsupported-feature-relationship".into());}
            else if semantic_conditions==0{reasons.insert("overspecific-semantic-condition".into());}
            for reason in &reasons{*counts.entry(reason.clone()).or_default()+=1;}
            nodes.push(json!({"node":node["id"],"category":category,"causes":reasons,"matchingShapes":structural,"matchingFeatureRules":fully_aligned,"matchingSemanticConditions":semantic_conditions}));
        }
    }
    let objectives=gaps.iter().map(|gap|json!({"kind":"acquire-lexical-evidence","surface":gap["text"],"span":gap["byteSpan"],
        "requiredEvidence":["attributed original contexts","observable or executable consequences"],"meaningMustNotBeGuessed":true})).collect::<Vec<_>>();
    Ok(json!({"state":"diagnosed","observation":observation.map(|row|row["id"].clone()),"sourceWork":observation.map(|row|row["sourceWork"].clone()),"modelRevision":model.revision,"inputDigest":digest("control-language-diagnostic-input",&json!({"text":input,"language":language}))?,
        "unacquiredSurfaces":gaps,"recognizedForms":matched_forms,"nodeFailures":nodes,"causeCounts":counts,"learningObjectives":objectives,
        "usesProtectedSelectionAnnotation":observation.is_some(),"selectionUsedToFit":false,"modelMutated":false,
        "groundingBoundary":"linguistic correspondence does not establish a world fact or executable competence","generalLanguageQualified":false}))
}
