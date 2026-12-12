//! Contrastive abstraction of semantic conditions. Only distinctions varying
//! across fit witnesses of the same recipe can be removed. A competing recipe
//! that would become indistinguishable prevents that abstraction.
use super::*;

pub(super) fn generalize(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut model=read_model(request)?;let previous=model.revision.clone();
    let report=abstract_conditions(&mut model,cancel)?;let model=seal_model(model)?;
    Ok(json!({"state":"acquired","model":model,"predecessorRevision":previous,"abstractions":report,
        "selectionUsedToFit":false,"generalLanguageQualified":false,"qualification":"fit-supported hypothesis; independent unfamiliar compositions still require evaluation"}))
}
pub(super) fn abstract_conditions(model:&mut LanguageModel,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let mut report=Vec::new();
    for(rule,rows)in &mut model.rule_meanings{
        cancelled(cancel)?;
        let originals=rows.clone();let mut groups=BTreeMap::<String,Vec<&Correspondence>>::new();
        for row in &originals{groups.entry(digest("control-language-semantic-recipe",&row.value)?).or_default().push(row);}
        for witnesses in groups.values(){
            if witnesses.len()<2{continue;}
            let first=witnesses[0];let mut common=first.features.clone();
            common.retain(|key,value|witnesses.iter().all(|row|row.features.get(key)==Some(value)));
            if witnesses.iter().all(|row|row.features==common){continue;}
            let conflicts=originals.iter().filter(|row|row.value!=first.value&&common.iter().all(|(k,v)|row.features.get(k)==Some(v))).count();
            if conflicts>0{report.push(json!({"rule":rule,"state":"rejected-overgeneralization","competingRecipes":conflicts,"witnesses":witnesses.len()}));continue;}
            let mut sources=witnesses.iter().flat_map(|row|row.sources.iter().cloned()).collect::<Vec<_>>();sources.sort();sources.dedup();
            if rows.iter().any(|row|row.value==first.value&&row.features==common){continue;}
            let removed=first.features.keys().filter(|key|!common.contains_key(*key)).cloned().collect::<Vec<_>>();
            rows.push(Correspondence{value:first.value.clone(),sources:sources.clone(),features:common.clone()});
            report.push(json!({"rule":rule,"state":"fit-supported-abstraction","remainingConditions":common,"varyingConditionsAbstracted":removed,
                "witnesses":witnesses.len(),"sources":sources,"operationalEffect":"existing inverse parser and generator can compose unfamiliar witnessed feature combinations"}));
        }
    }
    Ok(report)
}
