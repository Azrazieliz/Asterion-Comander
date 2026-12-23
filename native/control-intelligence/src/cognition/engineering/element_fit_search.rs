//! Candidate elementwise transformations from exact original list behavior.
//! A one-to-one correspondence is a *fit-only proposal*: the complete source
//! expression is still replayed on original whole-list fit and independent
//! source assessments. The general native search frontier is never pruned.
use super::{analysis,grammar,primitive_fit_search,digest,encode,observations,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn value_kind(values:&[&Value])->Option<String>{
    let kinds=values.iter().map(|value|{let v=analysis::scalar_type(value);if v=="integer"{"number".to_owned()}else{v}}).collect::<BTreeSet<_>>();
    if kinds.len()==1{kinds.into_iter().next().filter(|v|matches!(v.as_str(),"number"|"boolean"|"string"))}else{None}
}
fn original_projection<'a>(body:&Value,input:&'a Value)->Option<&'a Value>{
    match body["op"].as_str(){
        Some("input")=>input.pointer(body["path"].as_str()?),
        Some("get")=>original_projection(&body["value"],input)?.pointer(body["path"].as_str()?),
        _=>None,
    }
}
fn map_binding(template:&Value)->Option<(&str,&str,&str)>{
    if template["op"]=="map"{let binder=template["itemName"].as_str()?;let body=&template["body"];let (hole,kind)=grammar::hole(body)?;
        if hole!="__control_original_map_body"{return None;}
        let item=body["bind"].get(binder)?.as_str()?;return Some((binder,item,kind));}
    if template["op"]=="let"{return map_binding(&template["body"]);}None
}
fn has_scope(value:&Value)->bool{
    if grammar::hole(value).is_some(){return value["bind"].as_object().is_some_and(|o|!o.is_empty());}if value["op"]=="const"{return false;}
    match value{Value::Array(a)=>a.iter().any(has_scope),Value::Object(o)=>o.values().any(has_scope),_=>false}
}
fn projections(grammar_value:&Value,fit_value:&Value,memory:u64)->Result<Vec<Value>,String>{
    let original=grammar::Grammar::read(grammar_value)?;let fit=observations(fit_value,true)?;
    if fit.iter().any(|r|!r.output.is_array()||!r.input.is_object()){return Ok(vec![]);}
    let mut result=vec![];let mut resident=0u64;
    for input in &original.productions{
        if input.result_type!="array"||!input.requires.is_empty(){continue;}
        let mut holes=BTreeMap::new();grammar::holes(&input.template,&mut holes)?;
        if !holes.is_empty(){continue;}
        let mut pairs=vec![];let mut valid=true;
        for row in &fit{
            let Some(sequence)=original_projection(&input.template,&row.input).and_then(Value::as_array)else{valid=false;break;};
            let output=row.output.as_array().unwrap();if sequence.len()!=output.len(){valid=false;break;}
            for (index,(element,expected)) in sequence.iter().zip(output).enumerate(){pairs.push((row,index,element,expected));}
        }
        if !valid||pairs.is_empty(){continue;}
        let Some(item_kind)=value_kind(&pairs.iter().map(|p|p.2).collect::<Vec<_>>())else{continue;};
        let Some(output_kind)=value_kind(&pairs.iter().map(|p|p.3).collect::<Vec<_>>())else{continue;};
        let mut key="__control_original_list_element".to_owned();while fit.iter().any(|r|r.input.get(&key).is_some()){key.push('_');}
        let input_path=format!("/{key}");
        let mut derived=vec![];
        for (row,index,element,expected) in &pairs{
            let mut observed=row.input.clone();observed[&key]=(*element).clone();
            let id=digest("control.product.original-element-fit",&json!({"originalObservation":row.id,"arrayProduction":input.id,"index":index}))?;
            derived.push(json!({"id":id,"sourceRoot":row.source_root,"partition":"fit","input":observed,"output":expected}));
        }
        for map in &original.productions{
            let Some((binder,item,body_kind))=map_binding(&map.template)else{continue;};
            if item!=item_kind||body_kind!=output_kind||!map.requires.is_empty(){continue;}
            let mut holes=BTreeMap::new();grammar::holes(&map.template,&mut holes)?;
            let array_holes=holes.iter().filter(|(_,kind)|kind.as_str()=="array").map(|(h,_)|h.clone()).collect::<Vec<_>>();
            if holes.len()!=2||array_holes.len()!=1{continue;}
            let Some(var)=original.productions.iter().find(|p|p.template==json!({"op":"var","name":binder})&&p.result_type==item_kind&&p.requires==BTreeMap::from([(binder.to_owned(),item_kind.clone())]))else{continue;};
            let mut scalar=original.clone();scalar.start=output_kind.clone();scalar.productions.clear();
            for p in &original.productions{
                if p.id==var.id{
                    let mut row=p.clone();row.template=json!({"op":"input","path":input_path});row.requires.clear();scalar.productions.push(row);continue;
                }
                if !p.requires.is_empty()||has_scope(&p.template)||matches!(p.result_type.as_str(),"array"|"object"){continue;}
                let mut holes=BTreeMap::new();grammar::holes(&p.template,&mut holes)?;
                if holes.values().any(|kind|matches!(kind.as_str(),"array"|"object")){continue;}
                scalar.productions.push(p.clone());
            }
            scalar.validate()?;
            let projection=json!({"mapProduction":map.id,"mapTemplate":map.template,"arrayProduction":input.id,"arrayTemplate":input.template,
                "arrayHole":array_holes[0],"bodyHole":"__control_original_map_body","itemName":binder,"projectionInput":input_path,
                "scalarGrammar":encode(&scalar)?,"elementFit":derived,"originalElementCount":pairs.len(),"originalFitOnly":true});
            resident=resident.saturating_add(resident_bytes(&projection)?.saturating_mul(2));
            if resident>memory{return Err("E_RESOURCE: source element priority projection workspace".into());}result.push(projection);
        }
    }
    Ok(result)
}
fn rebind(v:&Value,path:&str,binder:&str)->Value{
    if v["op"]=="const"{return v.clone();}
    if v["op"]=="input"&&v["path"]==path{return json!({"op":"var","name":binder});}
    match v{Value::Array(rows)=>Value::Array(rows.iter().map(|row|rebind(row,path,binder)).collect()),Value::Object(rows)=>Value::Object(rows.iter().map(|(k,row)|(k.clone(),rebind(row,path,binder))).collect()),_=>v.clone()}
}
fn fill(v:&Value,array_hole:&str,array:&Value,body_hole:&str,body:&Value)->Result<Value,String>{
    if let Some((hole,_))=grammar::hole(v){if hole==array_hole{return Ok(array.clone());}if hole==body_hole{return Ok(body.clone());}return Err("E_SCOPE: original elementwise map unresolved hole".into());}
    if v["op"]=="const"{return Ok(v.clone());}
    Ok(match v{Value::Array(rows)=>Value::Array(rows.iter().map(|row|fill(row,array_hole,array,body_hole,body)).collect::<Result<_,_>>()?),Value::Object(rows)=>Value::Object(rows.iter().map(|(k,row)|Ok((k.clone(),fill(row,array_hole,array,body_hole,body)?))).collect::<Result<_,String>>()?),_=>v.clone()})
}
fn seal(state:&Value)->Result<Value,String>{Ok(json!({"state":state,"digest":digest("control.product.elementwise-fit-priority",state)?}))}
pub(super) fn resume(grammar:&Value,fit:&Value,checkpoint:Option<&Value>,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let binding=digest("control.product.elementwise-priority-input",&json!({"grammar":grammar,"fit":fit}))?;
    let candidates=match projections(grammar,fit,grant["memoryBytes"].as_u64().unwrap_or(64<<20)){Ok(c)=>c,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"fallback","attempted":0,"reason":e})),Err(e)=>return Err(e)};
    let needed=resident_bytes(&json!(candidates))?.saturating_mul(2);
    if needed>grant["memoryBytes"].as_u64().unwrap_or(64<<20){return Ok(json!({"state":"fallback","attempted":0,"reason":"element priority physical grant; complete search retained"}));}
    let mut state=if let Some(cp)=checkpoint{
        if cp["digest"]!=digest("control.product.elementwise-fit-priority",&cp["state"])?||cp["state"]["binding"]!=binding{return Err("E_REVISION: original element fit cursor changed".into());}cp["state"].clone()
    }else{json!({"binding":binding,"index":0,"finishedAttempts":0,"inner":Value::Null})};
    let index=state["index"].as_u64().ok_or("E_CHECKPOINT: element fit candidate index")?as usize;
    let Some(candidate)=candidates.get(index)else{return Ok(json!({"state":"fallback","attempted":state["finishedAttempts"]}));};
    let mut local_grant=grant.clone();local_grant["memoryBytes"]=json!(grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(needed));
    let scalar=primitive_fit_search::resume(&candidate["scalarGrammar"],&candidate["elementFit"],state.get("inner").filter(|v|v.is_object()),&local_grant,cancel)?;
    let attempts=state["finishedAttempts"].as_u64().unwrap_or(0).saturating_add(scalar["attempted"].as_u64().unwrap_or(0));
    if scalar["state"]=="suspended"{state["inner"]=scalar["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":seal(&state)?,"attempted":attempts,"blocker":scalar["blocker"]}));}
    if scalar["state"]=="seed"{
        state["inner"]=scalar["checkpoint"].clone();
        let body=rebind(&scalar["body"],&super::nonempty(candidate,"projectionInput")?,&super::nonempty(candidate,"itemName")?);
        let expression=fill(&candidate["mapTemplate"],&super::nonempty(candidate,"arrayHole")?,&candidate["arrayTemplate"],&super::nonempty(candidate,"bodyHole")?,&body)?;
        let mut derivation=vec![candidate["mapProduction"].clone(),candidate["arrayProduction"].clone()];
        derivation.extend(scalar["derivation"].as_array().ok_or("E_EVIDENCE: original scalar fit derivation")?.iter().cloned());
        return Ok(json!({"state":"seed","checkpoint":seal(&state)?,"body":expression,"derivation":derivation,"cost":scalar["cost"].as_u64().unwrap_or(0).saturating_add(2),"attempted":attempts,
            "originalFitOnly":true,"elementCorrespondenceHypothesis":true,"independentWholeListAssessmentEstablished":false}));
    }
    state["finishedAttempts"]=json!(attempts);state["index"]=json!(index+1);state["inner"]=Value::Null;
    Ok(json!({"state":"suspended","checkpoint":seal(&state)?,"attempted":attempts}))
}
