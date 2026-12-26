//! Candidate elementwise transformations from exact original list behavior.
//! A one-to-one correspondence is a *fit-only proposal*: the complete source
//! expression is still replayed on original whole-list fit and independent
//! source assessments. The general native search frontier is never pruned.
use super::{analysis,grammar,primitive_fit_search,digest,encode,observations,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn value_kind(values:&[&Value])->Option<String>{
    if values.is_empty(){return None;}
    let kinds=values.iter().map(|value|analysis::scalar_type(value)).collect::<BTreeSet<_>>();
    if kinds.iter().all(|k|matches!(k.as_str(),"integer"|"number")){return Some(if kinds.contains("number"){"number"}else{"integer"}.to_owned());}
    if kinds.len()==1{kinds.into_iter().next().filter(|v|matches!(v.as_str(),"boolean"|"string"|"object"|"array"))}else{None}
}
fn original_projection<'a>(body:&Value,input:&'a Value)->Option<&'a Value>{
    match body["op"].as_str(){
        Some("input")=>input.pointer(body["path"].as_str()?),
        Some("get")=>original_projection(&body["value"],input)?.pointer(body["path"].as_str()?),
        _=>None,
    }
}
fn map_binding(template:&Value)->Option<(&str,&str,&str,&str,&str,Option<&str>)>{
    if matches!(template["op"].as_str(),Some("map"|"filter")){
        let binder=template["itemName"].as_str()?;let body=&template["body"];let (hole,kind)=grammar::hole(body)?;
        let item=body["bind"].get(binder)?.as_str()?;
        let index=template["indexName"].as_str().filter(|name|body["bind"].get(*name).and_then(Value::as_str)==Some("integer"));
        return Some((binder,item,kind,template["op"].as_str()?,hole,index));
    }
    if template["op"]=="let"{return map_binding(&template["body"]);}None
}
fn bind_to_inputs(v:&Value,bindings:&BTreeMap<String,String>)->Value{
    if v["op"]=="const"{return v.clone();}
    if v["op"]=="var"{if let Some(path)=v["name"].as_str().and_then(|n|bindings.get(n)){return json!({"op":"input","path":path});}}
    match v{Value::Array(a)=>Value::Array(a.iter().map(|x|bind_to_inputs(x,bindings)).collect()),Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),if v["op"]=="match"&&k=="pattern"{x.clone()}else{bind_to_inputs(x,bindings)})).collect()),_=>v.clone()}
}
fn has_scope(value:&Value)->bool{
    if grammar::hole(value).is_some(){return value["bind"].as_object().is_some_and(|o|!o.is_empty());}if value["op"]=="const"{return false;}
    match value{Value::Array(a)=>a.iter().any(has_scope),Value::Object(o)=>o.values().any(has_scope),_=>false}
}
/// An exact original subsequence may admit several equivalent alignments
/// (e.g. duplicate equal inputs). A token receives a keep/drop example only
/// if *every* valid original alignment agrees. No guessed duplicate label
/// enters fitting; the full original list is still independently replayed.
fn subsequence_labels(input:&[Value],output:&[Value],memory:u64)->Result<Option<Vec<Option<bool>>>,String>{
    let n=input.len();let m=output.len();if m>n{return Ok(None);}
    let width=m.checked_add(1).ok_or("E_RESOURCE: source subsequence alignment extent")?;
    let height=n.checked_add(1).ok_or("E_RESOURCE: source subsequence alignment extent")?;
    let cells=height.checked_mul(width).ok_or("E_RESOURCE: source subsequence alignment extent")?;
    let bytes=(cells as u64).saturating_mul(2).saturating_add((n as u64).saturating_mul(8));
    if bytes>memory{return Err("E_RESOURCE: source subsequence alignment workspace".into());}
    let mut prefix=vec![false;cells];let mut suffix=vec![false;cells];
    let at=|i:usize,j:usize| i*width+j;
    prefix[0]=true;
    for i in 0..n{for j in 0..=m{if prefix[at(i,j)]{prefix[at(i+1,j)]=true;if j<m&&input[i]==output[j]{prefix[at(i+1,j+1)]=true;}}}}
    if !prefix[at(n,m)]{return Ok(None);}
    suffix[at(n,m)]=true;
    for i in (0..n).rev(){for j in (0..=m).rev(){suffix[at(i,j)]=suffix[at(i+1,j)]||(j<m&&input[i]==output[j]&&suffix[at(i+1,j+1)]);}}
    let mut result=Vec::with_capacity(n);
    for i in 0..n{
        let keep=(0..m).any(|j|prefix[at(i,j)]&&input[i]==output[j]&&suffix[at(i+1,j+1)]);
        let drop=(0..=m).any(|j|prefix[at(i,j)]&&suffix[at(i+1,j)]);
        result.push(match(keep,drop){(true,false)=>Some(true),(false,true)=>Some(false),_=>None});
    }Ok(Some(result))
}
fn projections(grammar_value:&Value,fit_value:&Value,memory:u64)->Result<Vec<Value>,String>{
    let original=grammar::Grammar::read(grammar_value)?;let fit=observations(fit_value,true)?;
    if fit.iter().any(|r|!r.output.is_array()||!r.input.is_object()){return Ok(vec![]);}
    let mut result=vec![];let mut resident=0u64;
    for input in &original.productions{
        if input.result_type!="array"||!input.requires.is_empty(){continue;}
        let mut holes=BTreeMap::new();grammar::holes(&input.template,&mut holes)?;
        if !holes.is_empty(){continue;}
        let mut arrays=vec![];let mut valid=true;
        for row in &fit{
            let Some(sequence)=original_projection(&input.template,&row.input).and_then(Value::as_array)else{valid=false;break;};
            arrays.push((row,sequence,row.output.as_array().unwrap()));
        }
        if !valid||arrays.iter().all(|(_,sequence,_)|sequence.is_empty()){continue;}
        let Some(item_kind)=value_kind(&arrays.iter().flat_map(|(_,seq,_)|seq.iter()).collect::<Vec<_>>())else{continue;};
        let mut key="__control_original_list_element".to_owned();while fit.iter().any(|r|r.input.get(&key).is_some()){key.push('_');}
        let input_path=format!("/{key}");
        let mut index_key=format!("{key}_index");while fit.iter().any(|r|r.input.get(&index_key).is_some()){index_key.push('_');}
        let index_path=format!("/{index_key}");
        for map in &original.productions{
            let Some((binder,item,body_kind,operation,body_hole,index_binder))=map_binding(&map.template)else{continue;};
            if !analysis::compatible(item,&item_kind)||!map.requires.is_empty(){continue;}
            let mut pairs=vec![];let mut aligned=true;
            if operation=="map"{
                if arrays.iter().any(|(_,input,output)|input.len()!=output.len()){continue;}
                let Some(output_kind)=value_kind(&arrays.iter().flat_map(|(_,_,out)|out.iter()).collect::<Vec<_>>())else{continue;};
                if !analysis::compatible(body_kind,&output_kind){continue;}
                for(row,sequence,output)in &arrays{for(index,(element,expected))in sequence.iter().zip(output.iter()).enumerate(){pairs.push((*row,index,element,expected.clone()));}}
            }else{
                if body_kind!="boolean"{continue;}
                for(row,sequence,output)in &arrays{
                    let Some(labels)=subsequence_labels(sequence,output,memory)?else{aligned=false;break;};
                    for(index,label)in labels.into_iter().enumerate(){if let Some(label)=label{pairs.push((*row,index,&sequence[index],json!(label)));}}
                }
                if !aligned{continue;}
            }
            if pairs.is_empty(){continue;}
            let mut derived=vec![];
            for (row,index,element,expected) in &pairs{
                let mut observed=row.input.clone();observed[&key]=(*element).clone();if index_binder.is_some(){observed[&index_key]=json!(index);}
                let id=digest("control.product.original-element-fit",&json!({"originalObservation":row.id,"arrayProduction":input.id,"index":index,"operation":operation}))?;
                derived.push(json!({"id":id,"sourceRoot":row.source_root,"partition":"fit","input":observed,"output":expected}));
            }
            let mut holes=BTreeMap::new();grammar::holes(&map.template,&mut holes)?;
            let array_holes=holes.iter().filter(|(h,kind)|h.as_str()!=body_hole&&kind.as_str()=="array").map(|(h,_)|h.clone()).collect::<Vec<_>>();
            if holes.len()!=2||array_holes.len()!=1{continue;}
            let mut bindings=BTreeMap::from([(binder.to_owned(),input_path.clone())]);
            let mut binding_types=BTreeMap::from([(binder.to_owned(),item.to_owned())]);
            if let Some(name)=index_binder{bindings.insert(name.to_owned(),index_path.clone());binding_types.insert(name.to_owned(),"integer".to_owned());}
            let Some(_)=original.productions.iter().find(|p|p.template==json!({"op":"var","name":binder})&&analysis::compatible(item,&p.result_type)&&p.requires.contains_key(binder))else{continue;};
            let mut scalar=original.clone();scalar.start=body_kind.to_owned();scalar.productions.clear();
            for p in &original.productions{
                // Exact lexical source productions for this acquired item
                // and index, including record field projections, become
                // ordinary fit inputs. Nested binders remain with complete
                // higher-order search; no unresolved captured variable is
                // admitted into this local lexical body proposal.
                if has_scope(&p.template)||p.requires.iter().any(|(name,ty)|binding_types.get(name).is_none_or(|t|!analysis::compatible(ty,t))){continue;}
                let mut row=p.clone();row.template=bind_to_inputs(&p.template,&bindings);row.requires.clear();scalar.productions.push(row);
            }
            scalar.validate()?;
            let projection=json!({"mapProduction":map.id,"mapTemplate":map.template,"arrayProduction":input.id,"arrayTemplate":input.template,
                "arrayHole":array_holes[0],"bodyHole":body_hole,"itemName":binder,"projectionInput":input_path,"projectionBindings":bindings,
                "scalarGrammar":encode(&scalar)?,"elementFit":derived,"originalElementCount":pairs.len(),"collectionOperation":operation,"originalFitOnly":true});
            resident=resident.saturating_add(resident_bytes(&projection)?.saturating_mul(2));
            if resident>memory{return Err("E_RESOURCE: source element priority projection workspace".into());}result.push(projection);
        }
    }
    Ok(result)
}
fn rebind(v:&Value,bindings:&BTreeMap<String,String>)->Value{
    if v["op"]=="const"{return v.clone();}
    if v["op"]=="input"{if let Some((binder,_))=bindings.iter().find(|(_,path)|v["path"]==path.as_str()){return json!({"op":"var","name":binder});}}
    match v{Value::Array(rows)=>Value::Array(rows.iter().map(|row|rebind(row,bindings)).collect()),Value::Object(rows)=>Value::Object(rows.iter().map(|(k,row)|(k.clone(),if v["op"]=="match"&&k=="pattern"{row.clone()}else{rebind(row,bindings)})).collect()),_=>v.clone()}
}
fn fill(v:&Value,array_hole:&str,array:&Value,body_hole:&str,body:&Value)->Result<Value,String>{
    if let Some((hole,_))=grammar::hole(v){if hole==array_hole{return Ok(array.clone());}if hole==body_hole{return Ok(body.clone());}return Err("E_SCOPE: original elementwise map unresolved hole".into());}
    if v["op"]=="const"{return Ok(v.clone());}
    Ok(match v{Value::Array(rows)=>Value::Array(rows.iter().map(|row|fill(row,array_hole,array,body_hole,body)).collect::<Result<_,_>>()?),Value::Object(rows)=>Value::Object(rows.iter().map(|(k,row)|Ok((k.clone(),fill(row,array_hole,array,body_hole,body)?))).collect::<Result<_,String>>()?),_=>v.clone()})
}
fn seal(state:&Value)->Result<Value,String>{Ok(json!({"state":state,"digest":digest("control.product.elementwise-fit-priority",state)?}))}
pub(super) fn resume(grammar:&Value,fit:&Value,checkpoint:Option<&Value>,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let binding=digest("control.product.elementwise-priority-input",&json!({"grammar":grammar,"fit":fit}))?;
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut state=if let Some(cp)=checkpoint{
        if cp["digest"]!=digest("control.product.elementwise-fit-priority",&cp["state"])?||cp["state"]["binding"]!=binding{return Err("E_REVISION: original element fit cursor changed".into());}cp["state"].clone()
    }else{json!({"binding":binding,"index":0,"finishedAttempts":0,"inner":Value::Null,"activeProjection":Value::Null})};
    let index=state["index"].as_u64().ok_or("E_CHECKPOINT: element fit candidate index")?as usize;
    if state["activeProjection"].is_null(){
        let candidates=match projections(grammar,fit,memory){Ok(c)=>c,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"fallback","attempted":state["finishedAttempts"],"reason":e})),Err(e)=>return Err(e)};
        let Some(candidate)=candidates.get(index)else{return Ok(json!({"state":"fallback","attempted":state["finishedAttempts"]}));};
        // Freeze just the selected source role correspondence and its
        // actual fitting labels. Repeated grants resume that local body
        // directly, without rebuilding every possible original alignment.
        state["activeProjection"]=candidate.clone();
    }
    let candidate=state["activeProjection"].clone();
    let needed=resident_bytes(&candidate)?.saturating_mul(2);
    if needed>=memory{return Ok(json!({"state":"fallback","attempted":state["finishedAttempts"],"reason":"element priority physical grant; complete search retained"}));}
    let mut local_grant=grant.clone();local_grant["memoryBytes"]=json!(memory.saturating_sub(needed));
    let scalar=primitive_fit_search::resume(&candidate["scalarGrammar"],&candidate["elementFit"],state.get("inner").filter(|v|v.is_object()),&local_grant,cancel)?;
    let attempts=state["finishedAttempts"].as_u64().unwrap_or(0).saturating_add(scalar["attempted"].as_u64().unwrap_or(0));
    if scalar["state"]=="suspended"{state["inner"]=scalar["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":seal(&state)?,"attempted":attempts,"blocker":scalar["blocker"]}));}
    if scalar["state"]=="seed"{
        state["inner"]=scalar["checkpoint"].clone();
        let bindings:BTreeMap<String,String>=serde_json::from_value(candidate["projectionBindings"].clone()).map_err(|e|format!("E_TYPE: original lexical fit binding: {e}"))?;
        let body=rebind(&scalar["body"],&bindings);
        let expression=fill(&candidate["mapTemplate"],&super::nonempty(&candidate,"arrayHole")?,&candidate["arrayTemplate"],&super::nonempty(&candidate,"bodyHole")?,&body)?;
        let mut derivation=vec![candidate["mapProduction"].clone(),candidate["arrayProduction"].clone()];
        derivation.extend(scalar["derivation"].as_array().ok_or("E_EVIDENCE: original scalar fit derivation")?.iter().cloned());
        return Ok(json!({"state":"seed","checkpoint":seal(&state)?,"body":expression,"derivation":derivation,"cost":scalar["cost"].as_u64().unwrap_or(0).saturating_add(2),"attempted":attempts,
            "originalFitOnly":true,"elementCorrespondenceHypothesis":true,"collectionOperation":candidate["collectionOperation"],"independentWholeListAssessmentEstablished":false}));
    }
    state["finishedAttempts"]=json!(attempts);state["index"]=json!(index+1);state["inner"]=Value::Null;state["activeProjection"]=Value::Null;
    Ok(json!({"state":"suspended","checkpoint":seal(&state)?,"attempted":attempts}))
}


#[cfg(test)]
mod tests{
    #[test]fn ambiguous_duplicate_subsequence_labels_are_not_fitted(){
        let original=serde_json::json!([2,2,3]);let retained=serde_json::json!([2]);
        assert_eq!(super::subsequence_labels(original.as_array().unwrap(),retained.as_array().unwrap(),4096).unwrap(),Some(vec![None,None,Some(false)]));
        let original=serde_json::json!([2,3,2]);let retained=serde_json::json!([2,2]);
        assert_eq!(super::subsequence_labels(original.as_array().unwrap(),retained.as_array().unwrap(),4096).unwrap(),Some(vec![Some(true),Some(false),Some(true)]));
    }
}
