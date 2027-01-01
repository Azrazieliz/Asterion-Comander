//! Convert a missing workflow role into a genuinely acquired portable skill
//! using existing owned source-grammar acquisition, typed program search and
//! source-disjoint evaluation. Never invent expected answers or use holdout
//! labels to select a second candidate after an independent evaluation fails.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,native_skill};
#[path="source_shape_grammar.rs"] mod source_shape_grammar;
#[path="goal_predecessor_migration.rs"] mod predecessor_migration;
#[path="goal_representation_transport.rs"] mod representation_transport;
#[path="goal_callable_abstraction.rs"] mod callable_abstraction;
type R<T>=Result<T,String>;
#[path="goal_graph_operator.rs"] mod graph_operator;
pub fn compile_qualified_terminal_harvest(cap:&Value,target:&str,bindings:&BTreeMap<String,String>,scope:&str)->R<Value>{graph_operator::build_external(cap,target,bindings,scope)}
#[path="goal_prior_repair.rs"] mod prior_repair;
#[path="goal_residual_evolution.rs"] mod residual_evolution;
#[path="goal_ordinary_program_evolution.rs"] mod ordinary_evolution;
#[path="goal_ordinary_partial_evolution.rs"] mod ordinary_partial;
#[path="goal_program_abstraction.rs"] mod program_abstraction;
#[path="goal_relational_donors.rs"] mod relational_donors;
#[path="goal_context_representation_donors.rs"] mod context_donors;
pub fn verified_native_context_representation_archive(w:&Value)->Option<Value>{context_donors::verified_archive(w)}
pub fn native_context_computation_input_pin(coordinates:Vec<String>,peers:Vec<String>)->String{context_donors::input_pin(coordinates,peers)}
pub fn native_context_coordinate_spec(rows:&[&Value],base:&[String],extra:&[String])->Option<Value>{context_donors::coordinate_spec(rows,base,extra)}
#[path="goal_relational_fit_selection.rs"] mod relational_fit_selection;
#[path="goal_historical_regression.rs"] mod historical_regression;
#[path="goal_transition_lift.rs"] mod transition_lift;
#[path="goal_inverse_lift.rs"] mod inverse_lift;
#[path="goal_higher_order_lift.rs"] mod higher_order_lift;
#[path="goal_behavioral_abstraction.rs"] mod behavioral_abstraction;
pub fn validate_behavioral_operator_manifest(stage:&Value,manifest:&Value)->R<()>{behavioral_abstraction::validate_manifest(stage,manifest)}
#[path="goal_relation_algebra_lift.rs"] mod relation_algebra;
pub fn compile_current_relational_recurrence(rule:&super::semantic::Rule,enumerate:bool)->R<(Value,Value)>{
 relational_donors::compile_current_relational_recurrence(rule,enumerate)
}
pub fn propose_source_conditional_compositions(witnesses:&[Value],prior:&Value,excluded:&BTreeSet<String>,work:u64,memory:u64,c:&AtomicBool)->R<Value>{
 relational_donors::ordinary_composition_hypotheses(witnesses,prior,excluded,work,memory,c)
}
pub fn validate_retained_abstraction_manifest(stage:&Value,capsule_body:&Value)->R<()>{program_abstraction::validate_stage_manifest(stage,capsule_body)}
pub fn validate_historical_behavioral_operator_manifest(stage:&Value,body:&Value,manifest:&Value)->R<()>{behavioral_abstraction::validate_historical_manifest(stage,body,manifest)}
pub fn rebase_historical_behavioral_operator(stage:&Value,origin:&Value,lease:&str,pins:&Value)->R<Value>{behavioral_abstraction::rebase_manifest(stage,origin,lease,pins)}
pub fn rebase_historical_abstraction(stage:&Value,origin:&Value,lease_digest:&str,authorized_content:&Value)->R<Value>{program_abstraction::rebased_history(stage,origin,lease_digest,authorized_content)}
pub fn actual_selected_abstraction_carrier_outcome(study:&Value,candidate:&Value,assessment:&Value,fit:&BTreeSet<String>,held:&BTreeSet<String>,cases:&Value)->R<Value>{program_abstraction::selected_carrier_outcome(study,candidate,assessment,fit,held,cases)}
pub fn augment_shared_program_abstraction(grammar:&Value,corpus:&Value,c:&AtomicBool)->Result<(Value,Value),String>{program_abstraction::augment(grammar,corpus,c)}
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: competence acquisition {k}"))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stop(c:&AtomicBool)->R<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: workflow competence acquisition".into())}else{Ok(())}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn terms(s:&str)->BTreeSet<String>{let mut t=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){t.push(' ');}t.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}t.split_whitespace().filter(|w|w.len()>1).map(str::to_owned).collect()}
fn grammar_type(shape:&Value)->Option<&'static str>{
    if shape["nullable"]==true{return Some("any");}
    match shape["kind"].as_str(){Some("integer")=>Some("integer"),Some("number")=>Some("number"),Some("boolean")=>Some("boolean"),Some("string")=>Some("string"),Some("null")=>Some("null"),
        Some("array")=>Some("array"),Some("record")=>Some("object"),Some("union")=>{let variants=shape["variants"].as_array()?;let mut types=variants.iter().map(grammar_type).collect::<Option<BTreeSet<_>>>()?;if types.len()==1{types.pop_first()}else if types.is_empty(){None}else{Some("any")}},_=>None}
}
fn observed_shape_complete(s:&Value)->bool{
    if s["kind"]=="unobserved"{return false;}
    match s["kind"].as_str(){
        Some("record")=>s["fields"].as_object().is_some_and(|m|m.values().all(observed_shape_complete)),
        Some("array")=>s["item"]["kind"]=="unobserved"||observed_shape_complete(&s["item"]),Some("union")=>s["variants"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(observed_shape_complete)),_=>grammar_type(s).is_some()
    }
}
fn legacy_grammar_type(shape:&Value)->Option<&'static str>{match shape["kind"].as_str(){Some("integer")=>Some("integer"),Some("number")=>Some("number"),Some("boolean")=>Some("boolean"),Some("string")=>Some("string"),Some("array")=>Some("array"),Some("record")=>Some("object"),_=>None}}
fn legacy_shape_complete(s:&Value)->bool{if s["kind"]=="unobserved"{return false;}match s["kind"].as_str(){Some("record")=>s["fields"].as_object().is_some_and(|m|m.len()<=32&&m.values().all(legacy_shape_complete)),Some("array")=>legacy_shape_complete(&s["item"]),Some("union")=>s["variants"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(legacy_shape_complete)),_=>legacy_grammar_type(s).is_some()}}
fn table_grammar_type(shape:&Value,variants:bool)->Option<&'static str>{if variants{if observed_shape_complete(shape){grammar_type(shape)}else{None}}else if legacy_shape_complete(shape){legacy_grammar_type(shape)}else{None}}

#[derive(Clone)]
struct Table{source:String,scope:String,sha:String,upstream:BTreeSet<String>,path:String,rows:Vec<Value>,fields:BTreeMap<String,String>,shapes:BTreeMap<String,Value>,partition:String,projection:Value,record_ordinals:Vec<usize>}
fn retain_source_table(table:Table,out:&mut Vec<Table>,available:&mut u64,variants:bool)->R<()>{
 if variants{let bytes=serde_json::to_vec(&json!([table.rows,table.fields,table.shapes,table.record_ordinals,table.path,table.projection])).map_err(|e|e.to_string())?.len()as u64;let need=bytes.saturating_mul(6).saturating_add(1024);
  if need>*available{return Err(format!("E_RESOURCE: exact original structured source role inventory requires at least {need} additional allocated bytes"));}*available-=need;}
 out.push(table);Ok(())
}
fn find_tables(doc:&Value,path:&str,source:&Table,out:&mut Vec<Table>,depth:u8,c:&AtomicBool,variants:bool,available:&mut u64)->R<()>{
    stop(c)?;if !variants&&(depth>8||out.len()>64){return Err("E_RESOURCE: original competence tables".into());}
    if let Some(rows)=doc.as_array(){
        // Original signed relational records are also executable Boolean
        // proof tasks: the input is the original premise set and unsigned
        // query identity, while the independent original outcome polarity
        // is the label. Retain the exact source row ordinals and projection
        // identity; never furnish held polarity to the candidate.
        if rows.len()>=2 {
            let mut relational=BTreeMap::<(String,usize),Vec<(usize,Value)>>::new();
            for(i,row)in rows.iter().enumerate(){let Some(o)=row.as_object().filter(|o|o.len()==3&&o.contains_key("id")&&o.contains_key("facts")&&o.contains_key("outcome"))else{continue;};if o["id"].as_str().is_none_or(str::is_empty){continue;}
             let Ok(facts)=serde_json::from_value::<Vec<crate::cognition::semantic::Atom>>(o["facts"].clone())else{continue;};let Ok(mut outcome)=serde_json::from_value::<crate::cognition::semantic::Atom>(o["outcome"].clone())else{continue;};
             if outcome.validate(true).is_err()||facts.iter().any(|a|a.validate(true).is_err()||a==&outcome||a==&outcome.opposite())||matches!(outcome.predicate.as_str(),"facts"|"query"){continue;}
             let key=(outcome.predicate.clone(),outcome.arguments.len());let polarity=!outcome.negative;outcome.negative=false;
             relational.entry(key.clone()).or_default().push((i,json!({"facts":facts,"query":outcome,(key.0):polarity})));
            }
            for((predicate,arity),subset)in relational{if subset.len()<2{continue;}let projected=subset.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>();let mut fields=BTreeMap::new();let mut shapes=BTreeMap::new();
             for k in ["facts","query",predicate.as_str()]{let observations=projected.iter().filter_map(|r|r.get(k)).collect::<Vec<_>>();let Ok(shape)=native_skill::shape(&observations)else{continue;};let Some(typ)=table_grammar_type(&shape,variants)else{continue;};fields.insert(k.to_owned(),typ.to_owned());shapes.insert(k.to_owned(),shape);}
             if fields.len()==3{let mut table=source.clone();table.path=path.into();table.rows=projected;table.fields=fields;table.shapes=shapes;table.projection=json!({"kind":"exact-original-signed-relation-to-conditional-computation","originalTargetPredicate":predicate,"originalTargetArity":arity,"originalPremisesPointer":"/facts","originalTargetIdentityPointer":"/outcome","originalOutcomePolarityPointer":"/outcome/negative","originalOutcomeProjection":"positive-polarity-is-true","outcomePolaritySuppliedAsInput":false});table.record_ordinals=subset.into_iter().map(|(i,_)|i).collect();retain_source_table(table,out,available,variants)?;}
            }
        }
        if (if variants{rows.len()>=2}else{(2..=256).contains(&rows.len())})&&rows.iter().all(Value::is_object){
            let mut fields=BTreeMap::new();let mut shapes=BTreeMap::new();
            let original_roles=if variants{rows.iter().flat_map(|row|row.as_object().unwrap().keys().cloned()).collect::<BTreeSet<_>>()}else{rows[0].as_object().unwrap().keys().cloned().collect::<BTreeSet<_>>()};
            for k in original_roles{
                if !variants&&k.len()>96{continue;}stop(c)?;
                let observed=rows.iter().filter_map(|r|r.get(&k)).collect::<Vec<_>>();if observed.is_empty()||!variants&&observed.len()!=rows.len(){continue;}
                let Ok(mut shape)=native_skill::shape(&observed)else{continue;};
                if observed.len()!=rows.len(){shape["optional"]=json!(true);}
                let Some(t)=table_grammar_type(&shape,variants)else{continue;};
                fields.insert(k.clone(),t.to_owned());shapes.insert(k,shape);
            }
            if fields.len()>=2&&(variants||fields.len()<=32){let mut table=source.clone();table.path=path.into();table.rows=rows.clone();table.fields=fields;table.shapes=shapes;retain_source_table(table,out,available,variants)?;}
        }
        // Modern original sources may contain tables below array-carried
        // records, not only directly named object properties. Exact JSON
        // pointers preserve parent and record identity.
        if variants{for(i,row)in rows.iter().enumerate(){if row.is_object()||row.is_array(){find_tables(row,&format!("{path}/{i}"),source,out,depth.saturating_add(1),c,variants,available)?;}}}
    }else if let Some(m)=doc.as_object(){for(k,v)in m{find_tables(v,&format!("{path}/{}",esc(k)),source,out,depth.saturating_add(1),c,variants,available)?;}}
    Ok(())
}
fn tables_version(q:&Value,c:&AtomicBool,variants:bool)->R<Vec<Table>>{
    let mut out=Vec::new();let mut ids=BTreeSet::new();let mut scopes=BTreeSet::new();let mut body_pins=BTreeSet::new();let mut fit_witnesses=BTreeSet::new();let mut eval_witnesses=BTreeSet::new();let mut available=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/3;
    let fit=q["fitSourceIds"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: select original construction sources")?;
    let eval=q["evaluationSourceIds"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: select separate original evaluation sources")?;
    let fit:BTreeSet<_>=fit.iter().filter_map(Value::as_str).collect();let eval:BTreeSet<_>=eval.iter().filter_map(Value::as_str).collect();
    if fit.is_empty()||eval.is_empty()||!fit.is_disjoint(&eval){return Err("E_SCOPE: construction and independent evaluation sources must be disjoint".into());}
    for r in q["sourceObservations"].as_array().ok_or("E_TYPE: exact original source observations")?{
        stop(c)?;let id=st(r,"sourceId")?;let scope=st(r,"sourceScopeDigest")?;let digest=st(r,"sourceSha256")?;let raw=st(r,"sourceJson")?;
        let partition=if fit.contains(id){"fit"}else if eval.contains(id){"evaluation"}else{continue};
        if r["originalSourceOperatorOnly"]==true||r["sourceKind"]=="reviewed-actual-compiler-revision-experience"{return Err("E_SCOPE: historical original revision operators cannot supply current fit or independent outcome labels".into());}
        if partition=="evaluation"&&(r["providerReportedOnly"]==true||r["sourceKind"]=="reviewed-partner-outcome-observation"){
            return Err("E_EVIDENCE: a provider's own typed outcome claim cannot independently qualify newly learned competence".into());
        }
        if !ids.insert(id)||!scopes.insert(scope)||!body_pins.insert(digest)||!hex(scope)||!hex(digest)||sha(raw)!=digest||raw.len()>512*1024||
            r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: distinct exact selected original bodies required".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original structured competence evidence")?;
        let upstream=r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|hex(p)).map(str::to_owned).ok_or("E_SCOPE: original upstream source witness pin")).collect::<Result<BTreeSet<_>,_>>()?;
        let partition_witnesses=if partition=="fit"{&mut fit_witnesses}else{&mut eval_witnesses};partition_witnesses.insert(digest.to_owned());partition_witnesses.extend(upstream.iter().cloned());
        let source=Table{source:id.into(),scope:scope.into(),sha:digest.into(),upstream,path:String::new(),rows:vec![],fields:BTreeMap::new(),shapes:BTreeMap::new(),partition:partition.into(),projection:Value::Null,record_ordinals:vec![]};
        // Preserve the original pointer selection, if the source was a
        // narrow connector result rather than an entire chosen document.
        if let Some(pointers)=r.get("selectedPointers"){
            for path in pointers.as_array().ok_or("E_SCOPE: original selected field pointers")?{
                let p=path.as_str().ok_or("E_TYPE: selected original field path")?;
                find_tables(doc.pointer(p).ok_or("E_EVIDENCE: selected collection missing")?,p,&source,&mut out,0,c,variants,&mut available)?;
            }
        }else{find_tables(&doc,"",&source,&mut out,0,c,variants,&mut available)?;}
        let prior=&q["ordinaryFailureCurriculum"]["body"]["actualPriorOriginalErrorCase"];if partition=="fit"&&prior["sourceId"]==id&&prior["sourceSha256"]==digest&&prior["sourceScopeDigest"]==scope{if let Some(pointer)=prior["actualOriginalRecordPointer"].as_str(){let parent=pointer.rsplit_once('/').map(|(p,_)|p).unwrap_or("");if !out.iter().any(|t|t.source==id&&t.path==parent){if let Some(record)=doc.pointer(pointer).and_then(Value::as_object){let mut table=source.clone();table.path=pointer.into();table.rows=vec![Value::Object(record.clone())];for(k,v)in record{if let Ok(shape)=native_skill::shape(&[v]){if let Some(kind)=table_grammar_type(&shape,variants){table.fields.insert(k.clone(),kind.into());table.shapes.insert(k.clone(),shape);}}}if table.fields.len()>=2{table.projection=json!({"kind":"exact-original-single-record","historicalErrorOnlyConstructionEvidence":true});table.record_ordinals=vec![0];retain_source_table(table,&mut out,&mut available,variants)?;}}}}}
    }
    if !fit_witnesses.is_disjoint(&eval_witnesses){return Err("E_SCOPE: original upstream observation witnesses overlap between construction and assessment".into());}
    if !fit.iter().all(|i|ids.contains(i))||!eval.iter().all(|i|ids.contains(i)){return Err("E_SCOPE: selected source not currently available".into());}
    Ok(out)
}
fn tables(q:&Value,c:&AtomicBool)->R<Vec<Table>>{tables_version(q,c,true)}
fn target(q:&Value)->R<(String,Option<Value>,String)>{
    let draft=&q["goalDraft"];let body=&draft["body"];
    let objective=st(body,"originalObjective")?;
    if body["schema"]!="asterion.control.goal-backward-workflow-draft/1"||draft["digest"]!=sha(&body.to_string())||body["externalEffectsAuthorized"]!=false{
        return Err("E_INTEGRITY: exact unresolved goal draft required".into());
    }
    if !q["ordinaryFailureCurriculum"].is_null(){let current=super::workspace::ordinary_goal_outcome::reviewed_curriculum(q)?;let b=&current["body"];let shape=b["actualRequiredOutputShape"].clone();if grammar_type(&shape).is_none(){return Err("E_TYPE: original ordinary error output contract cannot be learned".into());}return Ok((st(b,"actualRequiredOutputRole")?.into(),Some(shape),objective.into()));}
    if let Some(selected)=q.get("selectedGap").filter(|v|!v.is_null()){
        let found=body["missingEvidence"].as_array().into_iter().flatten().find(|r|r["node"]==selected["node"]&&r["inputPath"]==selected["inputPath"])
            .ok_or("E_SCOPE: selected acquisition gap no longer exists")?;
        if found["reason"]!="no established producer or original observation"{return Err("E_SCOPE: resolve ambiguous existing evidence before inventing a mechanism".into());}
        let mut shape=found["requiredShape"].clone();
        let kind=shape["kind"].as_str().or_else(||shape["type"].as_str()).ok_or("E_TYPE: target role shape")?.to_owned();
        if shape["kind"].is_null(){shape["kind"]=json!(if kind=="object"{"record"}else{kind.as_str()});}
        if grammar_type(&shape).is_none(){return Err("E_TYPE: target role lacks an observed learnable structured interface".into());}
        Ok((st(found,"logicalRole")?.to_owned(),Some(shape),objective.into()))
    }else{
        if body["status"]!="workflow-competence-unresolved"{return Err("E_SCOPE: choose exact missing goal role".into())};
        if let Some((role,shape))=super::experience_kernel::selected_gap_target(draft){return Ok((role,Some(shape),objective.into()));}
        Ok((String::new(),None,objective.into()))
    }
}
fn value_kind(shape:&Value,target:Option<&Value>,variants:bool)->bool{target.is_none_or(|required|if variants{native_skill::compatible(shape,required)||source_shape_grammar::structural_contract_only(shape,required)}else{native_skill::legacy_compatible(shape,required)})}
fn same_shape(a:&Value,b:&Value)->bool{a==b}
// Field correspondence uses observed *shape*, names and roles only. No
// assessment output label values enter mapping rank or program search.
fn field_options<'a>(table:&'a Table,name:&str,shape:&Value,variants:bool)->Vec<(&'a str,usize)>{
    let words=terms(name);let expected=canon(name);
    let mut options=table.shapes.iter().filter_map(|(k,observed)|{
        let exact_name=if variants{k.as_str()==name||!expected.is_empty()&&canon(k)==expected}else{canon(k)==expected};let exact_type=same_shape(observed,shape);
        // Only exact original role identity can propose a changed observed
        // type contract. It is an owner-reviewed role hypothesis, not an
        // instruction to fit from the independent outcome or claim success.
        if !exact_type&&(!variants||!exact_name){return None;}
        let score=if exact_name&&exact_type{100}else if exact_name{95}else{10*words.intersection(&terms(k)).count()};Some((k.as_str(),score))
    }).collect::<Vec<_>>();
    options.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    if options.first().is_some_and(|x|x.1==100){options.retain(|x|x.1==100);}
    options
}
fn interface_bindings(fit:&Table,evaluation:&Table,outputs:&BTreeSet<String>,eouts:&BTreeSet<String>,c:&AtomicBool,variants:bool)->R<Vec<(usize,Vec<Value>)>>{
    let mut roles=fit.fields.iter().filter(|(k,_)|!outputs.contains(*k)).filter_map(|(name,kind)|{
        let shape=fit.shapes.get(name)?;let mut options:Vec<(&str,usize)>=field_options(evaluation,name,shape,variants);
        options.retain(|(n,_)|!eouts.contains(*n));
        if variants&&options.is_empty()&&shape["optional"]==true&&!evaluation.rows.iter().any(|r|r.get(name.as_str()).is_some())&&!eouts.contains(name){options.push((name.as_str(),94));}
        (!options.is_empty()).then_some((name,kind,shape,options))
    }).collect::<Vec<_>>();
    if roles.is_empty()||roles.len()>8{return Ok(Vec::new());}
    roles.sort_by_key(|r|r.3.len());
    let mut beam=vec![(0usize,eouts.clone(),Vec::<Value>::new())];
    for(name,kind,shape,options) in roles{
        stop(c)?;let mut next=Vec::new();
        for(score,used,rows) in beam{
            for(field,rank) in &options{
                if used.contains(*field){continue;}
                let mut selected=used.clone();selected.insert((*field).to_owned());
                let mut bindings=rows.clone();
                let mut binding=json!({"role":name,"type":kind,"shape":shape,"fitField":name,"evaluationField":field,
                    "correspondenceEvidence":if *rank==100{"exact-label-and-type"}else if *rank==95{"exact-label-observed-interface-variant"}else if *rank==94{"known-original-optional-role-absent-in-all-assessment-records"}else if *rank>0{"overlapping-role-label-and-type"}else{"type-compatible-unresolved-role"}});
                if *rank==94{binding["evaluationObservedShape"]=json!({"kind":"unobserved","optional":true});binding["evaluationRoleTypeUsedOnlyForOriginalCorrespondence"]=json!(true);}else if let Some(observed)=evaluation.shapes.get(*field).filter(|s|*s!=shape){binding["evaluationObservedShape"]=observed.clone();binding["evaluationRoleTypeUsedOnlyForOriginalCorrespondence"]=json!(true);}
                bindings.push(binding);
                next.push((score+rank,selected,bindings));
            }
        }
        next.sort_by(|a,b|b.0.cmp(&a.0).then_with(||json!(a.2).to_string().cmp(&json!(b.2).to_string())));
        next.truncate(24);beam=next;if beam.is_empty(){break;}
    }
    Ok(beam.into_iter().map(|(score,_,mut bindings)|{
        bindings.sort_by(|a,b|a["role"].as_str().cmp(&b["role"].as_str()));(score,bindings)
    }).collect())
}
/// Enumerate complete typed role correspondence with outcome values excluded.
/// Unlike the legacy beam, this never silently omits a required construction
/// field or drops a viable injective mapping because of lexical rank.
fn adaptive_interface_bindings(fit:&Table,evaluation:&Table,outputs:&BTreeSet<String>,eouts:&BTreeSet<String>,work:u64,memory:u64,c:&AtomicBool)->R<Vec<(usize,Vec<Value>)>>{
 let mut roles=Vec::new();
 for(name,kind)in fit.fields.iter().filter(|(k,_)|!outputs.contains(*k)){
  let Some(shape)=fit.shapes.get(name)else{return Ok(vec![]);};let mut options=field_options(evaluation,name,shape,true);
  options.retain(|(n,_)|!eouts.contains(*n));
  if options.is_empty()&&shape["optional"]==true&&!evaluation.rows.iter().any(|r|r.get(name.as_str()).is_some())&&!eouts.contains(name){options.push((name.as_str(),94));}
  if options.is_empty(){return Ok(vec![]);}roles.push((name,kind,shape,options));
 }
 if roles.is_empty(){return Ok(vec![]);}
 roles.sort_by_key(|r|(r.3.len(),r.0.to_owned()));
 // A complete matching is necessary before spending on alternatives.
 fn augment(i:usize,roles:&[(&String,&String,&Value,Vec<(&str,usize)>)],occupied:&mut BTreeMap<String,usize>,seen:&mut BTreeSet<String>)->bool{
  for(field,_)in &roles[i].3{if !seen.insert((*field).to_owned()){continue;}let prior=occupied.get(*field).copied();
   if prior.is_none_or(|j|augment(j,roles,occupied,seen)){occupied.insert((*field).to_owned(),i);return true;}
  }false
 }
 let mut occupied=BTreeMap::new();for i in 0..roles.len(){stop(c)?;if !augment(i,&roles,&mut occupied,&mut BTreeSet::new()){return Ok(vec![]);}}
 let mut stack=vec![(0usize,0usize,eouts.clone(),Vec::<Value>::new())];let mut out=Vec::new();let mut bytes=0u64;let mut spent=0u64;
 while let Some((at,score,used,rows))=stack.pop(){
  stop(c)?;spent+=1;if spent>work{return Err("E_RESOURCE: renewable complete typed role correspondence requires more allocation or exact role evidence".into());}
  if at==roles.len(){let mut bindings=rows;bindings.sort_by(|a,b|a["role"].as_str().cmp(&b["role"].as_str()));out.push((score,bindings));continue;}
  let(name,kind,shape,options)=&roles[at];
  for(field,rank)in options.iter().rev(){
   if used.contains(*field){continue;}
   let mut selected=used.clone();selected.insert((*field).to_owned());let mut next=rows.clone();
   let mut binding=json!({"role":name,"type":kind,"shape":shape,"fitField":name,"evaluationField":field,
    "correspondenceEvidence":if *rank==100{"exact-label-and-type"}else if *rank==95{"exact-label-observed-interface-variant"}else if *rank==94{"known-original-optional-role-absent-in-all-assessment-records"}else if *rank>0{"overlapping-role-label-and-type"}else{"type-compatible-unresolved-role"}});
   if *rank==94{binding["evaluationObservedShape"]=json!({"kind":"unobserved","optional":true});binding["evaluationRoleTypeUsedOnlyForOriginalCorrespondence"]=json!(true);}
   else if let Some(obs)=evaluation.shapes.get(*field).filter(|s|*s!=*shape){binding["evaluationObservedShape"]=obs.clone();binding["evaluationRoleTypeUsedOnlyForOriginalCorrespondence"]=json!(true);}
   next.push(binding);bytes=bytes.saturating_add(serde_json::to_vec(&json!([selected,next])).map_err(|e|e.to_string())?.len()as u64*4+128);
   if bytes>memory{return Err("E_RESOURCE: complete typed role mapping alternatives exceed current memory; retain exact role scope for further allocation".into());}
   stack.push((at+1,score+rank,selected,next));
  }
 }
 out.sort_by(|a,b|b.0.cmp(&a.0).then_with(||json!(a.1).to_string().cmp(&json!(b.1).to_string())));Ok(out)
}
fn causal_mapping_basis(q:&Value,mapping:&Value)->Value{
 if !q["selectedGap"].is_null(){return Value::Null;}
 let choices=super::experience_kernel::acquisition_gap_choices(&q["goalDraft"]);
 if let Some(pin)=mapping["actualSelectedCausalGapBasisDigest"].as_str(){return choices.into_iter().find(|r|sha(&r.to_string())==pin).unwrap_or(Value::Null);}
 if choices.len()==1{choices.into_iter().next().unwrap()}else{Value::Null}
}
fn table_ref(t:&Table)->Value{let mut value=json!({"sourceId":t.source,"scopeDigest":t.scope,"sourceSha256":t.sha,"originalIndependentWitnessSha256s":t.upstream,"collectionPointer":t.path,"rowCount":t.rows.len(),"partition":t.partition});if t.projection.is_object(){value["actualOriginalRowProjection"]=t.projection.clone();value["actualOriginalRecordOrdinals"]=json!(t.record_ordinals);}value}
fn exact_record_columns(fit:&Table,evaluation:&Table,required:&Value,variants:bool)->Option<(Vec<Value>,BTreeSet<String>,BTreeSet<String>)>{
    let fields=required["fields"].as_object()?;if fields.is_empty()||fields.len()>16{return None;}
    let mut bindings=Vec::new();let mut used_fit=BTreeSet::new();let mut used_eval=BTreeSet::new();
    for(name,shape)in fields{
        if !variants&&(shape["optional"]==true||shape["nullable"]==true){return None;}
        let f=fit.shapes.iter().filter(|(k,s)|canon(k)==canon(name)&&value_kind(s,Some(shape),variants)).collect::<Vec<_>>();
        let e=evaluation.shapes.iter().filter(|(k,s)|canon(k)==canon(name)&&value_kind(s,Some(shape),variants)).collect::<Vec<_>>();
        if variants&&shape["optional"]==true&&f.is_empty()&&e.is_empty(){continue;}
        if f.len()!=1||e.len()!=1||!variants&&!same_shape(f[0].1,e[0].1)||!used_fit.insert(f[0].0.clone())||!used_eval.insert(e[0].0.clone()){return None;}
        let mut binding=json!({"originalOutcomeFieldRole":name,"fitField":f[0].0,"evaluationField":e[0].0,"shape":f[0].1,"correspondenceEvidence":"exact-label-and-type"});
        if !same_shape(f[0].1,e[0].1){binding["evaluationObservedShape"]=e[0].1.clone();binding["correspondenceEvidence"]=json!("exact-label-observed-interface-variant");binding["evaluationRoleTypeUsedOnlyForOriginalCorrespondence"]=json!(true);}
        bindings.push(binding);
    }
    if bindings.is_empty(){None}else{Some((bindings,used_fit,used_eval))}
}
/// A uniquely aligned same-interface cohort supplies multiple actual
/// independent sources without choosing a successful table after evaluation.
/// Ambiguous collections within a source remain separate reviewed choices.
fn coalesce_exact_mappings(choices:Vec<(usize,Value)>)->Vec<(usize,Value)>{
 let mut groups=BTreeMap::<String,Vec<(usize,Value)>>::new();let mut result=Vec::new();
 for (score,m) in choices{
  let exact=m["fitOutputField"]==m["evaluationOutputField"]&&m["evaluationOutputObservedShape"].is_null()&&m["structuredOutputBindings"].as_array().is_none_or(|a|a.iter().all(|r|r["correspondenceEvidence"]=="exact-label-and-type"))&&m["inputRoles"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|r|r["correspondenceEvidence"]=="exact-label-and-type"));
  if !exact{result.push((score,m));continue;}
  let mut signature=m.clone();if let Some(b)=signature.as_object_mut(){for k in ["fitTable","evaluationTable","mappingDigest"]{b.remove(k);}}
  groups.entry(signature.to_string()).or_default().push((score,m));
 }
 for(_,mut group)in groups{
  let mut fit=BTreeMap::<String,Value>::new();let mut hold=BTreeMap::<String,Value>::new();let mut ambiguity=false;
  for(_,m)in &group{for(key,part)in [("fitTable",&mut fit),("evaluationTable",&mut hold)]{
   let t=&m[key];let root=t["sourceId"].as_str().unwrap_or("").to_owned();if root.is_empty(){ambiguity=true;continue;}
   if part.insert(root,t.clone()).is_some_and(|prior|prior!=*t){ambiguity=true;}
  }}
  let extent=|part:&BTreeMap<String,Value>|part.values().map(|t|t["rowCount"].as_u64().unwrap_or(257)).sum::<u64>();
  // Complete Cartesian fit/evaluation correspondence proves a single
  // shared interface; do not silently combine partly compatible cohorts.
  if ambiguity||group.len()!=fit.len().saturating_mul(hold.len())||extent(&fit)>256||extent(&hold)>256||fit.len()+hold.len()<=2{
   result.extend(group);continue;
  }
  group.sort_by_key(|(_,m)|m["mappingDigest"].as_str().unwrap_or("").to_owned());let(score,mut m)=group.remove(0);
  let fits=fit.into_values().collect::<Vec<_>>();let holds=hold.into_values().collect::<Vec<_>>();
  m["fitTable"]=fits[0].clone();m["evaluationTable"]=holds[0].clone();m["fitTables"]=json!(fits);m["evaluationTables"]=json!(holds);
  m["exactCommonInterfaceMultipleOriginalSources"]=json!(true);m["sourceTableCohortFrozenBeforeOutcomeEvaluation"]=json!(true);
  m.as_object_mut().unwrap().remove("mappingDigest");m["mappingDigest"]=json!(sha(&m.to_string()));result.push((score,m));
 }result
}
pub fn mapping_tables(mapping:&Value,eval:bool)->Vec<&Value>{
 let(singular,plural)=if eval{("evaluationTable","evaluationTables")}else{("fitTable","fitTables")};
 mapping[plural].as_array().map(|a|a.iter().collect()).unwrap_or_else(||vec![&mapping[singular]])
}
/// Reopen the current objective's exact transported role names. This is
/// not a similarity-based substitute for the old failed input tuple.
/// Each original fit field remains the old program's logical port; the
/// separately reviewed current source role supplies only its fresh held
/// value. Output roles are never admitted as input.
fn transported_interface_bindings(fit:&Table,evaluation:&Table,outputs:&BTreeSet<String>,eouts:&BTreeSet<String>,roles:&BTreeMap<String,String>,c:&AtomicBool)->R<Vec<(usize,Vec<Value>)>>{
 let mut bindings=Vec::new();let mut used=BTreeSet::new();
 for (name,kind) in fit.fields.iter().filter(|(k,_)|!outputs.contains(*k)){
  stop(c)?;let mut desired=roles.iter().filter(|(old,_)|canon(old)==canon(name));
  let Some((_,wanted))=desired.next()else{return Ok(vec![]);};if desired.next().is_some(){return Ok(vec![]);}
  let matching=evaluation.fields.keys().filter(|field|canon(field)==canon(wanted)&&!eouts.contains(*field)).collect::<Vec<_>>();
  let [field]=matching.as_slice()else{return Ok(vec![]);};
  if !used.insert((*field).clone()){return Ok(vec![]);}
  let shape=&fit.shapes[name];let observed=&evaluation.shapes[*field];
  if shape["optional"]==true||observed["optional"]==true||!native_skill::compatible(shape,observed)||!native_skill::compatible(observed,shape){return Ok(vec![]);}
  bindings.push(json!({"role":name,"type":kind,"shape":shape,"fitField":name,"evaluationField":field,"actualReviewedCurrentStructuralRole":wanted,"correspondenceEvidence":"unique-current-original-typed-role-transport","evaluationRoleTypeUsedOnlyForOriginalCorrespondence":true}));
 }
 if bindings.len()!=roles.len(){return Ok(vec![]);}bindings.sort_by(|a,b|a["role"].as_str().cmp(&b["role"].as_str()));Ok(vec![(100*bindings.len(),bindings)])
}
/// A prior ordinary error may be only one original record. A fresh
/// domain's independently selected *construction* records can add
/// discriminating observations without replacing that original tuple or
/// altering any independently selected evaluation source. The projection
/// is an exact per-table original-field mapping, not rewritten source data.
fn transported_fit_cohort(mapping:&Value,ts:&[Table],transport:&(BTreeMap<String,String>,String),historical:&BTreeSet<String>,c:&AtomicBool)->R<Option<Value>>{
 let old=&mapping["fitTable"];let mut by_root=BTreeMap::<String,Vec<(&Table,Value)>>::new();
 for t in ts.iter().filter(|t|t.partition=="fit"&&t.source!=old["sourceId"].as_str().unwrap_or("")&&t.projection.is_null()){
  stop(c)?;if historical.contains(&t.sha)||!t.upstream.is_disjoint(historical){continue;}let mut aliases=BTreeMap::<String,String>::new();let mut used=BTreeSet::new();let mut valid=true;
  for row in mapping["inputRoles"].as_array().into_iter().flatten(){
   let role=st(row,"role")?;let wanted=transport.0.iter().find(|(old,_)|canon(old)==canon(role)).map(|(_,r)|r);
   let Some(wanted)=wanted else{valid=false;break;};let matching=t.shapes.iter().filter(|(k,_)|canon(k)==canon(wanted)).collect::<Vec<_>>();
   let [(field,shape)]=matching.as_slice()else{valid=false;break;};
   if shape["optional"]==true||!native_skill::compatible(shape,&row["shape"])||!native_skill::compatible(&row["shape"],shape)||!used.insert((*field).clone()){valid=false;break;}
   aliases.insert(role.into(),(*field).clone());
  }
  if !valid||aliases.len()!=transport.0.len(){continue;}
  let outputs=t.shapes.iter().filter(|(name,shape)|canon(name)==canon(&transport.1)&&shape["optional"]!=true&&native_skill::compatible(shape,&mapping["outputShape"])&&native_skill::compatible(&mapping["outputShape"],shape)&&!used.contains(*name)).collect::<Vec<_>>();
  let [(output,_)]=outputs.as_slice()else{continue;};
  by_root.entry(t.source.clone()).or_default().push((t,json!({"actualOriginalTable":table_ref(t),"actualInputFieldsByOriginalLogicalRole":aliases,"actualOriginalOutputField":output,"actualSourceIsConstructionOnly":true,"actualOriginalRecordsNotRewritten":true})));
 }
 let mut fit=vec![old.clone()];let mut aliases=Vec::new();let mut rows=old["rowCount"].as_u64().unwrap_or(257);
 for (_,choices) in by_root{let [(t,proof)]=choices.as_slice()else{continue;};let count=t.rows.len()as u64;
  if fit.len()>=16||rows.saturating_add(count)>256{continue;}
  rows+=count;fit.push(table_ref(t));aliases.push(proof.clone());
 }
 if aliases.is_empty(){return Ok(None);}
 let mut adapted=mapping.clone();adapted["fitTables"]=json!(fit);adapted["actualTransportedConstructionFieldBindings"]=json!(aliases);adapted["exactCommonInterfaceMultipleOriginalSources"]=json!(true);adapted["sourceTableCohortFrozenBeforeOutcomeEvaluation"]=json!(true);adapted["actualConstructionDomainRoleTransportOnly"]=json!(true);
 adapted.as_object_mut().unwrap().remove("mappingDigest");adapted["mappingDigest"]=json!(sha(&adapted.to_string()));Ok(Some(adapted))
}
fn mappings_version(q:&Value,ts:&[Table],c:&AtomicBool,variants:bool,adaptive:bool)->R<Vec<Value>>{
    let (role,kind,objective)=target(q)?;let mut targets=vec![(role,kind,Value::Null)];
    let ordinary=&q["ordinaryFailureCurriculum"];let transport=super::workspace::ordinary_goal_outcome::transported_role_names(ordinary);
    let prior_output=ordinary["body"]["actualPriorOriginalOutputRole"].as_str();
    if ordinary["body"]["actualCrossDomainRoleTransport"].is_object()&&(transport.is_none()||prior_output.is_none()){return Err("E_INTEGRITY: exact reviewed ordinary cross-domain role transport required".into());}
    if adaptive&&q["selectedGap"].is_null()&&q["ordinaryFailureCurriculum"].is_null(){
      let choices=super::experience_kernel::acquisition_gap_choices(&q["goalDraft"]);
      if !choices.is_empty(){targets=choices.into_iter().filter_map(|basis|Some((basis["unfulfilledObjectiveRole"]["actualPredicateSymbol"].as_str()?.to_owned(),Some(basis["requiredOutputShape"].clone()),basis))).collect();}
    }
    let sibling_roles=targets.iter().filter(|(_,_,b)|!b.is_null()).map(|(r,_,_)|canon(r)).collect::<BTreeSet<_>>();
    let goal=terms(&objective);let mut out=Vec::new();let mut mapping_bytes=0u64;
    let work=q["grant"]["steps"].as_u64().unwrap_or(100000);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let bind=|fit:&Table,evaluation:&Table,outputs:&BTreeSet<String>,eouts:&BTreeSet<String>|if let Some((roles,_))=&transport{transported_interface_bindings(fit,evaluation,outputs,eouts,roles,c)}else if adaptive{adaptive_interface_bindings(fit,evaluation,outputs,eouts,work,memory/4,c)}else{interface_bindings(fit,evaluation,outputs,eouts,c,variants)};
    for(role,kind,basis)in targets{
    for fit in ts.iter().filter(|t|t.partition=="fit"){
        for evaluation in ts.iter().filter(|t|t.partition=="evaluation"){
            stop(c)?;
            for(output,typ)in &fit.fields{
                let shape=&fit.shapes[output];if shape["optional"]==true||!value_kind(shape,kind.as_ref(),variants){continue;}
                let overlap=terms(output).intersection(&goal).count();
                let original_role=prior_output.unwrap_or(&role);if !original_role.is_empty()&&canon(output)!=canon(original_role)||original_role.is_empty()&&overlap==0{continue;}
                let evaluation_options=if let Some((_,current))=&transport{
                    let options=evaluation.fields.keys().filter(|field|canon(field)==canon(current)).map(|field|(field.as_str(),100)).collect::<Vec<_>>();
                    if options.len()!=1{continue;}options
                }else{field_options(evaluation,output,shape,variants)};
                for(eout,output_score) in evaluation_options{
                    let observed=&evaluation.shapes[eout];if observed["optional"]==true||!value_kind(observed,kind.as_ref(),variants){continue;}
                    let mut outputs=BTreeSet::from([output.clone()]);let mut eouts=BTreeSet::from([eout.to_owned()]);
                    if adaptive{outputs.extend(fit.fields.keys().filter(|k|sibling_roles.contains(&canon(k))).cloned());eouts.extend(evaluation.fields.keys().filter(|k|sibling_roles.contains(&canon(k))).cloned());}
                    for(input_score,inputs) in bind(fit,evaluation,&outputs,&eouts)?{
                        let mut m=json!({"fieldRole":if role.is_empty(){output}else{&role},"outputType":typ,"outputShape":shape,"fitOutputField":output,"evaluationOutputField":eout,
                            "inputRoles":inputs,"fitTable":table_ref(fit),"evaluationTable":table_ref(evaluation),
                            "originalObjective":objective,"labelsInvented":false,"requiresSeparateMappingReview":true,
                            "separateAcquisitionAndAssessmentSources":true,
                            "evaluationOutcomeValuesUsedInMapping":false,"structuralAndLexicalRoleCorrespondence":true});
                        if transport.is_some(){m["actualCurrentStructuralRoleTransportDigest"]=ordinary["body"]["actualCrossDomainRoleTransport"]["digest"].clone();m["actualOutputRoleCorrespondence"]=json!("unique-current-original-typed-role-transport");}
                        if !same_shape(observed,shape){m["evaluationOutputObservedShape"]=observed.clone();if transport.is_none(){m["actualOutputRoleCorrespondence"]=json!("exact-label-observed-interface-variant");}m["evaluationRoleTypeUsedOnlyForOriginalCorrespondence"]=json!(true);}
                        if adaptive{m["actualCompleteTypedCorrespondenceEnumeration"]=json!(true);if !basis.is_null(){m["actualSelectedCausalGapBasisDigest"]=json!(sha(&basis.to_string()));m["actualCurrentRoleObligationIdentity"]=basis["actualCurrentRoleObligationIdentity"].clone();m["actualOtherUnfulfilledGoalOutcomeRolesExcludedFromInput"]=json!(sibling_roles);}}
                        m["mappingDigest"]=json!(sha(&m.to_string()));
                        if adaptive{mapping_bytes=mapping_bytes.saturating_add(serde_json::to_vec(&m).map_err(|e|e.to_string())?.len()as u64*8);if mapping_bytes>memory/2{return Err("E_RESOURCE: original typed role alternatives exceed the current mapping allocation".into());}}out.push((overlap*10000+output_score+input_score,m));if !adaptive&&out.len()>512{return Err("E_RESOURCE: choose narrower original competence evidence".into());}
                    }
                }
            }
            // An original requested record can be defined by separately
            // authored outcome columns. The consumer's actual required
            // record shape supplies role names, never expected values.
            if let Some(required)=kind.as_ref().filter(|s|s["kind"]=="record"&&transport.is_none()){
                if let Some((bindings,mut outputs,mut eouts))=exact_record_columns(fit,evaluation,required,variants){
                    if adaptive{outputs.extend(fit.fields.keys().filter(|k|sibling_roles.contains(&canon(k))).cloned());eouts.extend(evaluation.fields.keys().filter(|k|sibling_roles.contains(&canon(k))).cloned());}
                    for(input_score,inputs)in bind(fit,evaluation,&outputs,&eouts)?{
                        let shape=json!({"kind":"record","fields":bindings.iter().filter_map(|r|Some((r["originalOutcomeFieldRole"].as_str()?,r["shape"].clone()))).collect::<BTreeMap<_,_>>()});
                        let mut m=json!({"fieldRole":role,"outputType":"object","outputShape":shape,"structuredOutputBindings":bindings,
                            "fitOutputField":"structured-original-record","evaluationOutputField":"structured-original-record","inputRoles":inputs,
                            "fitTable":table_ref(fit),"evaluationTable":table_ref(evaluation),"originalObjective":objective,
                            "recordShapeFromOriginalConsumerContract":true,"labelsInvented":false,"requiresSeparateMappingReview":true,
                            "separateAcquisitionAndAssessmentSources":true,"evaluationOutcomeValuesUsedInMapping":false,"structuralAndLexicalRoleCorrespondence":true});
                        if adaptive{m["actualCompleteTypedCorrespondenceEnumeration"]=json!(true);if !basis.is_null(){m["actualSelectedCausalGapBasisDigest"]=json!(sha(&basis.to_string()));m["actualCurrentRoleObligationIdentity"]=basis["actualCurrentRoleObligationIdentity"].clone();m["actualOtherUnfulfilledGoalOutcomeRolesExcludedFromInput"]=json!(sibling_roles);}}
                        m["mappingDigest"]=json!(sha(&m.to_string()));if adaptive{mapping_bytes=mapping_bytes.saturating_add(serde_json::to_vec(&m).map_err(|e|e.to_string())?.len()as u64*8);if mapping_bytes>memory/2{return Err("E_RESOURCE: original structured role alternatives exceed the current mapping allocation".into());}}out.push((input_score+bindings.len()*100,m));
                        if !adaptive&&out.len()>512{return Err("E_RESOURCE: choose narrower original structured competence evidence".into());}
                    }
                }
            }
        }
    }
    }
    let curriculum=&q["ordinaryFailureCurriculum"];if !curriculum.is_null(){let b=&curriculum["body"];let roles=b["actualPriorTypedExternalInputRoles"].as_array().into_iter().flatten().filter_map(|r|r["logicalRole"].as_str()).map(canon).collect::<BTreeSet<_>>();let wanted=canon(b["actualRequiredOutputRole"].as_str().unwrap_or(""));let prior=canon(b["actualPriorOriginalOutputRole"].as_str().unwrap_or_else(||b["actualRequiredOutputRole"].as_str().unwrap_or("")));out.retain(|(_,m)|{let current=m["inputRoles"].as_array().into_iter().flatten().filter_map(|r|r["role"].as_str()).map(canon).collect::<BTreeSet<_>>();current==roles&&current.len()==m["inputRoles"].as_array().map_or(0,Vec::len)&&canon(m["fitOutputField"].as_str().unwrap_or(""))==prior&&canon(m["evaluationOutputField"].as_str().unwrap_or(""))==wanted});}
    let mut out=coalesce_exact_mappings(out);
    if let Some(transport)=&transport{
        let historical=curriculum["body"]["actualPreviousSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let mut expanded=Vec::new();for(score,m)in &out{if let Some(cohort)=transported_fit_cohort(m,ts,transport,&historical,c)?{expanded.push((score.saturating_add(100),cohort));}}out.extend(expanded);
    }
    if !curriculum.is_null(){let failed=&curriculum["body"]["actualPriorOriginalErrorCase"];let record=failed["actualOriginalRecordPointer"].as_str().unwrap_or("");let parent=record.rsplit_once('/').map(|(p,_)|p).unwrap_or("");out.retain(|(_,m)|m["fitOutputField"]==failed["actualOriginalOutcomeFieldName"]&&failed["actualOriginalInputRolePointers"].as_array().is_some_and(|rows|rows.iter().all(|r|m["inputRoles"].as_array().into_iter().flatten().any(|i|i["fitField"]==r["actualOriginalFieldName"]&&canon(i["role"].as_str().unwrap_or(""))==canon(r["logicalRole"].as_str().unwrap_or("")))))&&mapping_tables(m,false).into_iter().any(|t|t["sourceId"]==failed["sourceId"]&&t["sourceSha256"]==failed["sourceSha256"]&&t["scopeDigest"]==failed["sourceScopeDigest"]&&(t["collectionPointer"]==parent||t["actualOriginalRowProjection"]["kind"]=="exact-original-single-record"&&t["collectionPointer"]==record)));for(_,m)in &mut out{m["actualOrdinaryFailureCurriculumDigest"]=curriculum["digest"].clone();m.as_object_mut().unwrap().remove("mappingDigest");m["mappingDigest"]=json!(sha(&m.to_string()));}}
    out.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1["mappingDigest"].as_str().cmp(&b.1["mappingDigest"].as_str())));
    if adaptive{let extent=serde_json::to_vec(&out).map_err(|e|e.to_string())?.len()as u64*8;if extent>memory/2{return Err("E_RESOURCE: original typed role alternatives exceed the current mapping allocation".into());}Ok(out.into_iter().map(|(_,m)|m).collect())}else{Ok(out.into_iter().take(128).map(|(_,m)|m).collect())}
}
fn mappings(q:&Value,ts:&[Table],c:&AtomicBool)->R<Vec<Value>>{mappings_version(q,ts,c,true,true)}
fn cases(table:&Table,m:&Value,eval:bool)->R<Vec<Value>>{
    let mut output=Vec::new();let mut known=BTreeMap::new();
    let output_field=st(m,if eval{"evaluationOutputField"}else{"fitOutputField"})?;
    let roles=m["inputRoles"].as_array().ok_or("E_TYPE: acquired input interface")?;
    for (i,row)in table.rows.iter().enumerate(){
        let mut input=BTreeMap::new();let mut absent=vec![];
        for r in roles{
            let role=st(r,"role")?;let field=st(r,if eval{"evaluationField"}else{"fitField"})?;
            let observed=if eval{r.get("evaluationObservedShape").unwrap_or(&r["shape"])}else{&r["shape"]};
            if let Some(v)=row.get(field){input.insert(role,v);}else if observed["optional"]==true{absent.push(role);}else{return Err("E_INTEGRITY: original labeled input field missing".into());}
        }
        let input=json!(input);
        let y=if let Some(bindings)=m["structuredOutputBindings"].as_array(){
            let mut record=BTreeMap::new();for binding in bindings{
                let role=st(binding,"originalOutcomeFieldRole")?;let field=st(binding,if eval{"evaluationField"}else{"fitField"})?;
                let observed=if eval{binding.get("evaluationObservedShape").unwrap_or(&binding["shape"])}else{&binding["shape"]};
                if let Some(value)=row.get(field){record.insert(role,value);}else if observed["optional"]!=true{return Err("E_INTEGRITY: original separately labeled record field missing".into());}
            }json!(record)
        }else{row.get(output_field).ok_or("E_INTEGRITY: original labeled output missing")?.clone()};
        let distinct=sha(&input.to_string());
        if let Some(prior)=known.insert(distinct,y.clone()){if prior!=y{return Err("E_EVIDENCE: contradictory original labels for the same exact input".into());}continue;}
        let ordinal=table.record_ordinals.get(i).copied().unwrap_or(i);
        let mut case=json!({"id":sha(&json!([table.source,table.path,ordinal,table.sha]).to_string()),"sourceRoot":table.source,
            "partition":if eval{"evaluation"}else{"fit"},"input":input,"output":y});
        if !absent.is_empty(){case["actualOriginallyAbsentInputRoles"]=json!(absent);}
        if table.projection.is_object(){case["actualOriginalRecordPointer"]=json!(if table.projection["kind"]=="exact-original-single-record"{table.path.clone()}else{format!("{}/{}",table.path,ordinal)});case["actualOriginalRowProjection"]=table.projection.clone();}
        output.push(case);
    }
    Ok(output)
}
fn cohort_cases(ts:&[Table],mapping:&Value,eval:bool)->R<Vec<Value>>{
 let mut out=Vec::new();let mut known=BTreeMap::new();let part=if eval{"evaluation"}else{"fit"};
 for reference in mapping_tables(mapping,eval){
  let table=ts.iter().find(|t|t.partition==part&&table_ref(t)==*reference).ok_or("E_SCOPE: exact selected original cohort table unavailable")?;
  let adapted=if !eval{let matches=mapping["actualTransportedConstructionFieldBindings"].as_array().into_iter().flatten().filter(|r|r["actualOriginalTable"]==*reference).collect::<Vec<_>>();if matches.is_empty(){None}else{
   let [r]=matches.as_slice()else{return Err("E_INTEGRITY: ambiguous transported original construction table".into());};if r["actualSourceIsConstructionOnly"]!=true||r["actualOriginalRecordsNotRewritten"]!=true{return Err("E_SCOPE: transported original construction table is not fit-only".into());}
   let mut local=mapping.clone();local["fitOutputField"]=r["actualOriginalOutputField"].clone();for input in local["inputRoles"].as_array_mut().ok_or("E_TYPE: transported original fit role bindings")?{
    let role=st(input,"role")?.to_owned();let field=r["actualInputFieldsByOriginalLogicalRole"].get(&role).and_then(Value::as_str).ok_or("E_SCOPE: exact transported original fit field unavailable")?;
    input["fitField"]=json!(field);
   }Some(local)
  }}else{None};
  let before=out.len();for mut row in cases(table,adapted.as_ref().unwrap_or(mapping),eval)?{if adapted.is_some(){row["actualOriginalTransportedFitBinding"]=json!({"actualOriginalTable":reference,"actualOriginalFieldPointers":mapping["actualTransportedConstructionFieldBindings"].as_array().into_iter().flatten().find(|r|r["actualOriginalTable"]==*reference),"actualOriginalValuesUnchanged":true});}let pin=sha(&row["input"].to_string());if let Some(old)=known.insert(pin,row["output"].clone()){
    if old!=row["output"]{return Err("E_EVIDENCE: contradictory original labels across selected source cohort".into());}continue;
   }out.push(row);}
  if out.len()==before{return Err("E_EVIDENCE: selected source cohort member contributes no distinct original case".into());}
 }
 if !(2..=256).contains(&out.len()){return Err("E_EVIDENCE: bounded distinct original inputs required in each source cohort".into());}
 if !eval&&out.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{return Err("E_EVIDENCE: original construction observations do not distinguish a varying output from a constant".into());}
 Ok(out)
}
fn corpus(q:&Value,mapping:&Value,discovered:&[Value],c:&AtomicBool,variants:bool,adaptive_inventory:bool,structural_fit:Option<&[Value]>,structural_rank:&mut Option<Vec<String>>)->R<Vec<Value>>{
    let mut corpus=Vec::new();
    let assessment_roots:BTreeSet<_>=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let assessment_content=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|id|assessment_roots.contains(id))).flat_map(|r|witness_pins(r)).collect::<BTreeSet<_>>();
    let memory=&q["actualContinualExperienceMemory"];let null=Value::Null;let ledger=if memory["digest"]==sha(&memory["body"].to_string()){&memory["body"]["actualSelectiveMechanismCompetition"]}else{&null};let ranked_skills=if let Some(order)=structural_rank.as_ref(){
        if order.len()!=q["skills"].as_object().map_or(0,|catalog|catalog.len()){return Err("E_INTEGRITY: cached structural capability inventory extent".into());}
        let mut rows=Vec::new();let mut seen=BTreeSet::new();for name in order{let Some((key,cap))=q["skills"].as_object().into_iter().flatten().find(|(key,_)|*key==name)else{return Err("E_INTEGRITY: cached structural capability source changed".into());};if !seen.insert(key){return Err("E_INTEGRITY: duplicate structural capability rank".into());}rows.push((key.as_str(),cap));}rows
    }else if let Some(fit)=structural_fit{let current=super::experience_kernel::structural_scope_prior_ledger(q,&assessment_content);let ranked=super::experience_kernel::rank_skill_references_with_structural_scope(&q["skills"],mapping,&current,fit);*structural_rank=Some(ranked.iter().map(|(name,_)|(*name).to_owned()).collect());ranked}else{super::experience_kernel::rank_skill_references_with_evidence(&q["skills"],mapping,ledger)};
    let extent=if adaptive_inventory{ranked_skills.len()}else{ranked_skills.len().min(32)};
    for(name,skill)in ranked_skills.into_iter().take(extent){
        stop(c)?;native_skill::validate_capsule(skill)?;
        // A catalog can contain unrelated previously qualified mechanisms.
        // Exclude the entire overlapping capsule rather than poison the new
        // fit/holdout study or admit a leakage-bearing sibling stage.
        let overlap=skill["body"]["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|assessment_content.contains(p))||skill["body"]["creationSource"].as_str().is_some_and(|r|assessment_roots.contains(r))||skill["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|assessment_roots.contains(r))||skill["body"]["stages"].as_array().into_iter().flatten().any(|stage|stage["sourceRoot"].as_str().is_some_and(|r|assessment_roots.contains(r))||stage["originalEvidenceSources"].as_array().into_iter().flatten().any(|r|r["sourceId"].as_str().is_some_and(|r|assessment_roots.contains(r))||!witness_pins(r).is_disjoint(&assessment_content)));
        let whole=&skill["body"]["wholeGraphIndependentAssessmentSource"];
        if overlap||adaptive_inventory&&whole.is_object()&&(whole["sourceId"].as_str().is_some_and(|r|assessment_roots.contains(r))||!witness_pins(whole).is_disjoint(&assessment_content)){continue;}
        // A whole learned dataflow graph is a candidate computation in
        // its own right. Source-independent current fit/evaluation still
        // judge it exactly like a newly acquired expression.
        let predecessor_roots=predecessor_migration::roots(q,name);
        if !predecessor_roots.is_disjoint(&assessment_roots.iter().map(|r|(*r).to_owned()).collect::<BTreeSet<_>>()){continue;}
        if adaptive_inventory{
            for mut donor in graph_operator::donors(name,skill,mapping)?{
                if !predecessor_roots.is_empty(){let mut lineage=donor["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();lineage.extend(predecessor_roots.iter().cloned());donor["sourceLineage"]=json!(lineage);donor["actualRecoveredPredecessorSourceOnly"]=json!(true);}
                corpus.push(donor);
            }
        }else if corpus.len()<48&&corpus.iter().filter(|r:&&Value|r["actualFrozenWholeGraphDonor"].is_object()).count()<8{let donors=graph_operator::donors(name,skill,mapping)?;let available=8usize.saturating_sub(corpus.iter().filter(|r|r["actualFrozenWholeGraphDonor"].is_object()).count());corpus.extend(donors.into_iter().take(available));}
        for stage in skill["body"]["stages"].as_array().into_iter().flatten(){
            let mut lineage=predecessor_roots.clone();
            if let Some(root)=stage["sourceRoot"].as_str(){lineage.insert(root.to_owned());}
            if let Some(root)=skill["body"]["creationSource"].as_str(){lineage.insert(root.to_owned());}
            for root in skill["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str){lineage.insert(root.to_owned());}
            let support=stage["originalEvidenceSources"].as_array().cloned().unwrap_or_default();
            lineage.extend(support.iter().filter_map(|r|r["sourceId"].as_str().map(str::to_owned)));
            let mut content=support.iter().flat_map(witness_pins).collect::<BTreeSet<_>>();content.extend(skill["body"]["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
            let (retained_abstraction,transfer_provenance)=program_abstraction::active_retained_manifest(stage);
            let mut retained_row=json!({"sourceRoot":format!("acquired-skill:{}:{}:{}",name,skill["digest"],stage["id"]),
                "sourceLineage":lineage,"sourceContentLineage":content,"retainedSourceEvidence":support,"program":stage["program"],"inputTypes":program_abstraction::input_types(&stage["inputShape"]),"originalComputationDomainIdentity":sha(&stage["sourceObjective"].to_string()),"actualRetainedQualifiedAbstractions":retained_abstraction});if retained_row["actualRetainedQualifiedAbstractions"].is_null(){retained_row.as_object_mut().unwrap().remove("actualRetainedQualifiedAbstractions");}if transfer_provenance.is_object(){retained_row["actualRetainedHistoricalAbstractionTransferProvenance"]=transfer_provenance;}
            let direct_behavioral=stage.get("actualQualifiedBehavioralOperatorManifest").map(|m|(m,&stage["actualIndependentObservedInterfaceExpansion"]));
            let historical_behavioral=stage.get("actualHistoricalQualifiedBehavioralOperatorManifest").map(|h|(&h["body"]["originalQualifiedOperatorManifest"],&h["body"]["originalQualifiedCarrierInterface"]));
            if let Some((manifest,interface))=direct_behavioral.or(historical_behavioral){
                let role=interface["body"]["actualOutputRecordRole"].as_str().ok_or("E_INTEGRITY: original learned behavioral operator carrier output")?;
                if let Some(kind)=grammar_type(&stage["outputShape"]["fields"][role]){retained_row["actualRetainedBehavioralOperatorManifest"]=manifest.clone();retained_row["actualRetainedBehavioralOperatorResultType"]=json!(kind);}
            }
            if !predecessor_roots.is_empty(){retained_row["actualRecoveredPredecessorSourceOnly"]=json!(true);retained_row["actualOriginalPredecessorOwnerLineage"]=json!(predecessor_roots);}
            corpus.push(retained_row);
            if !adaptive_inventory&&corpus.len()>64{return Err("E_RESOURCE: source program acquisition corpus".into());}
        }
    }
    // Actual ordinary source outcomes remain distinct from independent
    // qualification. Reconstruct only from current authorized immutable
    // capsules, and expose as candidate-only source abstraction operands.
    if memory["digest"]==sha(&memory["body"].to_string())&&memory["body"]["historicalValuesRetained"]==false&&memory["body"]["externalEffectsAuthorized"]==false{
      for row in memory["body"]["witnesses"].as_array().into_iter().flatten().filter(|r|r["kind"]=="native-ordinary-source-procedure-observation"){
       let roots=row["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let content=row["originalEvidenceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if roots.is_empty()||content.is_empty()||!roots.is_disjoint(&assessment_roots)||!content.is_disjoint(&assessment_content){continue;}
       if let Some(candidate)=super::workspace::ordinary_goal_outcome::reopen(row,&q["skills"],&q["grant"],c)?{corpus.push(candidate);}
      }
    }
    corpus.extend(discovered.iter().cloned());
    if corpus.iter().any(|r|r["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|assessment_roots.contains(s))||
        r["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|assessment_content.contains(s))||
        r["sourceProgramWitness"]["sourceSha256"].as_str().is_some_and(|s|assessment_content.contains(s))){
        return Err("E_SCOPE: retained operator corpus shares independent assessment source identity or content lineage".into());
    }
    // Generic exact input projections are schema/compiler infrastructure.
    // They are derived from original observed fields, even when no earlier
    // operator corpus is available; no task-specific algorithm is inserted.
    fn projections(shape:&Value,path:&str,out:&mut Vec<(String,String)>,variants:bool){
        if let Some(t)=if variants{grammar_type(shape)}else{legacy_grammar_type(shape)}{out.push((path.to_owned(),t.to_owned()));}
        if shape["kind"]=="record"&&(!variants||shape["nullable"]!=true){for(k,v)in shape["fields"].as_object().into_iter().flatten(){if (if variants{observed_shape_complete(v)}else{legacy_shape_complete(v)})&&v["optional"]!=true&&v["nullable"]!=true{projections(v,&format!("{path}/{}",esc(k)),out,variants);}}}
    }
    if variants&&mapping["inputRoles"].as_array().is_some_and(|roles|roles.iter().any(|r|r["shape"]["optional"]==true)){
        let root_pin=sha(&json!([mapping["fitTable"]["sourceId"],mapping["fitTable"]["sourceSha256"],mapping["fitTable"]["collectionPointer"],"whole-original-input-record"]).to_string());
        corpus.push(json!({"sourceRoot":format!("workflow-observed-input-port:{root_pin}"),"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":{"op":"input","path":""}},"inputTypes":{"":"object"}}));
        for role in mapping["inputRoles"].as_array().into_iter().flatten().filter(|r|r["shape"]["optional"]==true){
            let name=st(role,"role")?;let pin=sha(&json!([root_pin,name,"exact-role-presence"]).to_string());
            let element="observed_role_presence_key";let acc="observed_role_presence_seen";
            let body=json!({"op":"fold","value":{"op":"keys","value":{"op":"input","path":""}},"initial":{"op":"const","value":false},"itemName":element,"indexName":"observed_role_presence_index","accumulatorName":acc,"body":{"op":"or","items":[{"op":"var","name":acc},{"op":"get","value":{"op":"match","value":{"op":"var","name":element},"pattern":name},"path":"/matched"}]}});
            corpus.push(json!({"sourceRoot":format!("workflow-observed-input-port:{pin}"),"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":body},"inputTypes":{"":"object"}}));
        }
    }
    for role in mapping["inputRoles"].as_array().into_iter().flatten(){
        let name=st(role,"role")?;let mut ports=Vec::new();projections(&role["shape"],&format!("/{}",esc(name)),&mut ports,variants);
        for(path,typ)in ports{
            let input_types=json!({(path.clone()):typ});
            corpus.push(json!({"sourceRoot":format!("workflow-observed-input-port:{}",sha(&json!([mapping["fitTable"]["sourceId"],mapping["fitTable"]["sourceSha256"],mapping["fitTable"]["collectionPointer"],path,typ]).to_string())),
                "program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":{"op":"input","path":path}},"inputTypes":input_types}));
            if !adaptive_inventory&&corpus.len()>192{return Err("E_RESOURCE: original structured input projection extent".into());}
        }
    }
    Ok(corpus)
}
/// A record constructor's field names come from actual original observed
/// destination shape. Only typed holes are inserted: every computed field
/// expression must still be found by source-acquired program search.
/// Derive the new portable skill's external input interface from the
/// actual candidate program, not every column that happened to be present
/// in its fit table. Keep a complete top-level record/array container when
/// the program traverses it, rather than inventing sparse nested values.
fn actual_input_contract(program:&Value,mapping:&Value,fit:&Value)->R<Value>{
    fn paths(v:&Value,out:&mut BTreeSet<String>){
        if v["op"]=="const"{return;}
        if v["op"]=="input"{if let Some(p)=v["path"].as_str(){out.insert(p.to_owned());}else{out.insert(String::new());}}
        match v{Value::Object(m)=>for(k,x)in m{if v["op"]!="match"||k!="pattern"{paths(x,out)}},Value::Array(a)=>for x in a{paths(x,out)},_=>{}}
    }
    let mut read=BTreeSet::new();paths(program,&mut read);
    let known=mapping["inputRoles"].as_array().ok_or("E_TYPE: actual original input roles")?.iter()
        .filter_map(|r|r["role"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
    let mut used=BTreeSet::new();let mut complete=true;
    for p in &read{
        let Some(token)=p.strip_prefix('/').and_then(|p|p.split('/').next()).filter(|x|!x.is_empty())else{complete=false;break;};
        let role=token.replace("~1","/").replace("~0","~");
        if !known.contains(&role)||fit.as_array().is_none_or(|rows|rows.iter().any(|row|row["input"].pointer(p).is_none())){complete=false;break;}
        used.insert(role);
    }
    if !complete||used.is_empty(){used=known.clone();}
    let omitted=known.difference(&used).cloned().collect::<Vec<_>>();
    Ok(json!({"actualProgramReadPaths":read,"selectedActualInputRoles":used,"omittedUnusedOriginalTableRoles":omitted,
        "conservativeFullInterfaceRequired":!complete,"actualProgramDerivedInterface":true,
        "evaluationOutputLabelsUsedToSelectInputs":false}))
}
fn projected_cases(rows:&Value,contract:&Value)->R<Vec<Value>>{
    let roles=contract["selectedActualInputRoles"].as_array().ok_or("E_TYPE: actual source program input-role contract")?;
    let mut known=BTreeMap::new();let mut output=Vec::new();let all=rows.as_array().ok_or("E_TYPE: original source cases")?;
    let roots=all.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>();
    for row in all{
        let mut selected=BTreeMap::new();for name in roles{let key=name.as_str().ok_or("E_TYPE: actual input role name")?;
            if let Some(value)=row["input"].get(key){selected.insert(key.to_owned(),value.clone());}
            else if !row["actualOriginallyAbsentInputRoles"].as_array().is_some_and(|r|r.iter().any(|name|name==key)){return Err("E_EVIDENCE: original case lacks actual program input role".into());}
        }
        let input=json!(selected);let pin=sha(&input.to_string());let y=row["output"].clone();
        if let Some(prior)=known.insert(pin,y.clone()){if prior!=y{return Err("E_EVIDENCE: actual computation input projection has contradictory original outcome labels".into());}continue;}
        let mut current=row.clone();current["input"]=input;output.push(current);
    }
    if output.len()<2||output.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>()!=roots{return Err("E_EVIDENCE: actual learned input interface lacks distinct original observations from each selected source".into());}Ok(output)
}
pub fn augment_structural_grammar(grammar:&Value,mapping:&Value)->R<Value>{
    let mut out=grammar.clone();let shape=&mapping["outputShape"];
    // Abstract executable key operands bind to actual current construction
    // schema roles, never prior concrete field names or held values.
    fn schema_keys(shape:&Value,out:&mut BTreeSet<String>){if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{out.insert(k.clone());schema_keys(v,out);}}if let Some(a)=shape["variants"].as_array(){for s in a{schema_keys(s,out);}}if let Some(item)=shape.get("item"){schema_keys(item,out);}}
    let mut roles=BTreeSet::new();for row in mapping["inputRoles"].as_array().into_iter().flatten(){if let Some(role)=row["role"].as_str(){roles.insert(role.into());}schema_keys(&row["shape"],&mut roles);}schema_keys(shape,&mut roles);
    let fit_tables=mapping_tables(mapping,false);let mut role_roots=fit_tables.iter().filter_map(|t|t["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
    if !roles.is_empty()&&!role_roots.is_empty(){let role_root=format!("original-observed-schema-role:{}",sha(&json!([fit_tables,roles]).to_string()));role_roots.insert(role_root.clone());
        let productions=out["productions"].as_array_mut().ok_or("E_TYPE: actual original schema role productions")?;
        for role in &roles{let template=json!({"op":"const","value":role});let id=engineering::digest("control.engineering.production",&json!({"type":"string","template":template,"requires":{}}))?;if !productions.iter().any(|r|r["id"]==id){productions.push(json!({"id":id,"resultType":"string","template":template,"requires":{},"sourceRoots":role_roots}));}}
        out["sourceDigests"][role_root.as_str()]=json!(sha(&json!(roles).to_string()));for t in fit_tables{if let Some(id)=t["sourceId"].as_str(){out["sourceDigests"][id]=t["sourceSha256"].clone();}}
    }
    fn template(s:&Value,next:&mut usize,required_only:bool)->Option<Value>{
        if s["kind"]=="record"&&s["nullable"]!=true{
            let mut fields=BTreeMap::new();for(k,v)in s["fields"].as_object()?{if required_only&&v["optional"]==true{continue;}fields.insert(k,template(v,next,required_only)?);}
            Some(json!({"op":"record","fields":fields}))
        }else{let t=grammar_type(s)?;let id=format!("schema-hole-{}",*next);*next+=1;Some(json!({"$hole":id,"type":t,"bind":{}}))}
    }
    fn has_optional(s:&Value)->bool{s["fields"].as_object().is_some_and(|f|f.values().any(|v|v["optional"]==true||has_optional(v)))||s["variants"].as_array().is_some_and(|a|a.iter().any(has_optional))}
    let mut record_options=vec![];if shape["kind"]=="record"{record_options.push(shape.clone());}else if shape["kind"]=="union"{record_options.extend(shape["variants"].as_array().into_iter().flatten().filter(|v|v["kind"]=="record").cloned());}
    if record_options.is_empty(){return Ok(out);}
    let schema_root=format!("original-observed-record-shape:{}",sha(&json!([mapping["fitTable"]["sourceId"],mapping["fitTable"]["sourceSha256"],shape]).to_string()));
    let mut proposals=vec![];
    for mut record in record_options{
        // A nullable record may be selected by a native conditional; its
        // actual non-null branch still admits the observed record roles.
        if record["nullable"]==true{record.as_object_mut().unwrap().remove("nullable");}
        let mut n=0;if let Some(node)=template(&record,&mut n,false){if n>0&&n<=24{proposals.push(node);}}
        if has_optional(&record){let mut n=0;if let Some(node)=template(&record,&mut n,true){if n<=24{proposals.push(node);}}
          // Separate optional role constructors compose through the existing
          // generic record merge rather than enumerate all presence subsets.
          for(key,field)in record["fields"].as_object().into_iter().flatten().filter(|(_,s)|s["optional"]==true){let mut n=0;if let Some(value)=template(field,&mut n,false){if n<=24{proposals.push(json!({"op":"record","fields":{(key):value}}));}}}
        }
    }
    let mut added=false;for node in proposals{let id=format!("schema-structure-{}",&sha(&node.to_string())[..24]);let productions=out["productions"].as_array_mut().ok_or("E_TYPE: actual acquired grammar productions")?;
        if !productions.iter().any(|r|r["id"]==id.as_str()){productions.push(json!({"id":id,"resultType":"object","template":node,"requires":{},"sourceRoots":[mapping["fitTable"]["sourceId"],schema_root]}));added=true;}}
    if added{out["sourceDigests"][schema_root.as_str()]=json!(sha(&shape.to_string()));if let Some(id)=mapping["fitTable"]["sourceId"].as_str(){out["sourceDigests"][id]=mapping["fitTable"]["sourceSha256"].clone();}}
    Ok(out)
}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn checkpoint(v:&Value)->R<Value>{if v["digest"]!=sha(&v["body"].to_string()){return Err("E_INTEGRITY: competence acquisition cursor".into());}Ok(v["body"].clone())}
fn suspended(v:&Value,blocker:Value)->Value{json!({"state":"suspended","phase":v["phase"],"checkpoint":seal(v),
    "blocker":blocker,"activationAuthorized":false,"externalEffectsAuthorized":false})}
fn grant(q:&Value,v:&Value)->R<Value>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let held=(v.to_string().len() as u64).saturating_mul(8).saturating_add(65536);
    let available=memory.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: competence cursor and child grant")?;
    let steps=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(4000).max(1);
    Ok(json!({"memoryBytes":available,"steps":steps,"work":steps}))
}
/// Reusable acquired-fit scheduling for scalar, field, and local transition
/// search. Each caller owns an exact sealed grammar and construction partition.
/// Alternate native whole search with bounded fit DAG proposals only after
/// the complete native frontier has needed another grant.
pub fn resume_acquired_fit_search(state:&mut Value,grammar:&Value,fit:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
    let collection_available=grammar["start"]=="array"&&state["collectionFitPriorityFinished"]!=true
        &&fit.as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|r["output"].is_array()));
    let scalar_available=state["compactFitPriorityFinished"]!=true;
    if grammar.is_object()&&state["nextCompactFitPriority"]==true&&(scalar_available||collection_available){
        let collection=collection_available&&(!scalar_available||state["nextCollectionFitPriority"]!=false);
        let cursor_key=if collection{"collectionFitPriorityCursor"}else{"compactFitPriorityCursor"};
        let finished_key=if collection{"collectionFitPriorityFinished"}else{"compactFitPriorityFinished"};
        let operation=if collection{"cognition.engineering.prioritize_acquired_collection_construction"}else{"cognition.engineering.prioritize_acquired_construction"};
        let proposal=engineering::execute_cancelable(&json!({"operation":operation,
            "grammar":grammar,"observations":fit,"searchCheckpoint":state["child"],
            "checkpoint":state[cursor_key],"grant":grant}),c)?;
        state["child"]=proposal["searchCheckpoint"].clone();
        state[cursor_key]=proposal["checkpoint"].clone();
        state["nextCompactFitPriority"]=json!(false);state["nextCollectionFitPriority"]=json!(!collection);
        if proposal["state"]=="fallback"||proposal["blocker"]["kind"]=="memory"{
            state[finished_key]=json!(true);state[cursor_key]=Value::Null;
        }
        state["actualCompactFitPriorityProgress"]=json!({"state":proposal["state"],"attempted":proposal["attempted"],
          "priorityMechanism":proposal["priorityMechanism"],"actualCollectionOperation":proposal["collectionOperation"],
          "completeSearchPreserved":proposal["completeSearchPreserved"],"independentLabelsConsulted":false});
        return Ok(json!({"state":"suspended","checkpoint":state["child"],"reason":proposal["blocker"]}));
    }
    let result=engineering::resume_search(&state["child"],grant,c)?;
    if grammar.is_object(){state["nextCompactFitPriority"]=json!(true);}
    Ok(result)
}
pub fn reset_acquired_fit_priority(state:&mut Value){
    state["nextCompactFitPriority"]=json!(false);state["compactFitPriorityFinished"]=json!(false);
    state["compactFitPriorityCursor"]=Value::Null;state["actualCompactFitPriorityProgress"]=Value::Null;
    state["nextCollectionFitPriority"]=json!(true);state["collectionFitPriorityFinished"]=json!(false);state["collectionFitPriorityCursor"]=Value::Null;
}
/// Execute the frozen complete candidate on actual original fit rows before
/// the independent partition is consumed. Derived local transition or field
/// success is insufficient evidence of whole-program correctness. Only
/// compact actual result pins are retained; unfinished VM frames survive.
fn resume_whole_fit_replay(state:&mut Value,program:&Value,fit:&[Value],g:&Value,c:&AtomicBool,observer:&BTreeSet<String>)->R<Value>{
    let program_pin=sha(&program.to_string());let fit_pin=sha(&json!(fit).to_string());
    if state.is_null(){*state=json!({"programContentSha256":program_pin,"fitContentSha256":fit_pin,"at":0,"vm":null,"actualResultWitnesses":[]});}
    if !observer.is_empty(){if state.get("actualObservedCallableNames").is_none(){if state["at"]!=0||!state["vm"].is_null(){return Err("E_INTEGRITY: cannot attach native call observer after fitting began".into());}state["actualObservedCallableNames"]=json!(observer);state["actualOwnedCallObservationRows"]=json!([]);}else if state["actualObservedCallableNames"]!=json!(observer){return Err("E_INTEGRITY: original fitting callable observer scope changed".into());}}
    else if state.get("actualObservedCallableNames").is_some(){return Err("E_INTEGRITY: original fitting callable observer disappeared".into());}
    if state["programContentSha256"]!=program_pin||state["fitContentSha256"]!=fit_pin{return Err("E_INTEGRITY: whole original fit replay changed".into());}
    let mut at=state["at"].as_u64().unwrap_or(u64::MAX)as usize;
    if at>fit.len()||state["actualResultWitnesses"].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: whole original fit replay cursor".into());}
    let mut remaining=g["steps"].as_u64().unwrap_or(4096);
    while at<fit.len()&&remaining>0{
        stop(c)?;let row=&fit[at];
        if row["partition"]!="fit"{return Err("E_SCOPE: independent outcome cannot enter original whole fit replay".into());}
        if state["vm"].is_null(){state["vm"]=if observer.is_empty(){super::continuation::start(program,&row["input"])?}else{super::continuation::start_observed(program,&row["input"],observer)?};}
        let mut grant=g.clone();grant["steps"]=json!(remaining.min(512));
        let result=super::continuation::resume(&state["vm"],&grant,c)?;
        let used=result["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: original whole fit replay work receipt")?;
        if used>remaining{return Err("E_RESOURCE: original whole fit replay exceeded granted work".into());}remaining-=used.max(1);
        if result["state"]=="suspended"{state["vm"]=result["checkpoint"].clone();return Ok(json!({"state":"suspended","blocker":result["blocker"]}));}
        let matched=result["state"]=="completed"&&result["result"]==row["output"];
        let witness=json!({"originalFitCaseId":row["id"],"originalSourceRoot":row["sourceRoot"],"actualResultContentSha256":if result["state"]=="completed"{json!(sha(&result["result"].to_string()))}else{Value::Null},
            "expectedResultContentSha256":sha(&row["output"].to_string()),"matched":matched,"actualExecutionReceipt":result["receipt"],"actualExecutionBlocker":result["blocker"]});
        if !matched{return Ok(json!({"state":"contradicted","actualWholeProgramFitCounterexample":witness,"independentLabelsConsulted":false}));}
        if !observer.is_empty(){state["actualOwnedCallObservationRows"].as_array_mut().ok_or("E_INTEGRITY: exact native call fit observer rows")?.push(json!({"sourceRoot":row["sourceRoot"],"observation":row["id"],"actualOwnedCallArgumentObservation":result["receipt"]["actualOwnedCallArgumentObservation"]}));}
        state["actualResultWitnesses"].as_array_mut().unwrap().push(witness);at+=1;state["at"]=json!(at);state["vm"]=Value::Null;
    }
    if at<fit.len(){return Ok(json!({"state":"suspended","blocker":{"kind":"work-grant"}}));}
    let mut receipt=json!({"state":"replayed","completeOriginalFitCount":at,"wholeProgramContentSha256":program_pin,"actualFitWitnessDigest":sha(&state["actualResultWitnesses"].to_string()),"allOriginalWholeFitCasesMatched":true,"independentLabelsConsulted":false});
    if !observer.is_empty(){receipt["actualOwnedCallObservationRows"]=state["actualOwnedCallObservationRows"].clone();}Ok(receipt)
}
/// Reconstruct the exact selected assessment cases without importing a
/// candidate's reported outputs. Used by revision for differential baseline
/// execution on the same fresh original inputs.
pub fn original_assessment_cases(q:&Value,c:&AtomicBool)->R<Vec<Value>>{
    let t=tables(q,c)?;let m=mappings(q,&t,c)?;
    if let Some(mapping)=m.iter().find(|r|r["mappingDigest"]==q["selectedMappingDigest"]){return cohort_cases(&t,mapping,true);}
    let legacy=tables_version(q,c,false)?;let options=mappings_version(q,&legacy,c,false,false)?;
    let mapping=options.iter().find(|r|r["mappingDigest"]==q["selectedMappingDigest"]).ok_or("E_SCOPE: exact selected revised assessment mapping")?;
    cohort_cases(&legacy,mapping,true)
}
fn acquisition_source_lineage(v:&Value,mapping:&Value)->(Vec<Value>,BTreeSet<String>){
    let mut original_sources=Vec::new();
    for (eval,kind) in [(false,"construction"),(true,"independent-assessment")]{for t in mapping_tables(mapping,eval){original_sources.push(json!({"sourceId":t["sourceId"],"sourceSha256":t["sourceSha256"],
            "sourceScopeDigest":t["scopeDigest"],"originalIndependentWitnessSha256s":t["originalIndependentWitnessSha256s"],"supportKind":kind}));}}

    for r in v["corpus"].as_array().into_iter().flatten().filter_map(|r|r.get("sourceProgramWitness")){
        original_sources.push(json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],
            "sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"],"supportKind":"source-operator"}));
    }
    for r in v["corpus"].as_array().into_iter().flatten().flat_map(|r|r["retainedSourceEvidence"].as_array().into_iter().flatten()){
        original_sources.push(json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"],"supportKind":"source-operator"}));
    }
    let mut inherited:BTreeSet<String>=v["corpus"].as_array().into_iter().flatten().flat_map(|r|r["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect();
    if v["actualPriorStructuralRepair"].is_object()||v["actualPriorResidualEvolution"].is_object(){let scope=&v["priorRepairConstructionScope"]["body"];for r in scope["actualConstructionSourceEvidence"].as_array().into_iter().flatten(){let mut row=r.clone();row["supportKind"]=json!("source-operator");original_sources.push(row);}inherited.extend(scope["originalConstructionContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
    if v["actualOrdinaryCorrectionConstructed"]==true{let scope=&v["actualOrdinaryEvolutionParent"]["scope"]["body"];for r in scope["actualConstructionSourceEvidence"].as_array().into_iter().flatten(){let mut row=r.clone();row["supportKind"]=json!("source-operator");original_sources.push(row);}inherited.extend(scope["originalConstructionContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
    inherited.extend(v["actualPriorResidualEvolution"]["actualPriorIndependentFailureContentPinsExcludedFromFutureQualification"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    inherited.extend(v["actualUnifiedCausalGapBasis"]["originalIndependentSourcePins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    let mut seen=BTreeSet::new();original_sources.retain(|r|seen.insert(r.to_string()));(original_sources,inherited)
}
fn local_transition_available(v:&Value)->bool{
 v["candidate"]["actualTransitionSourceCandidate"]["program"].is_object()&&v["originalObservedStateTracePlan"].is_object()
}
fn next_portable_phase(v:&Value)->&'static str{if local_transition_available(v){"prepare-local-transition-transfer"}else{"portable-skill-construction"}}
/// Prepare a distinct reusable step only from the actual frozen transition
/// source and later original independently observed transitions. Project
/// external roles using fit source alone, then remove any evaluation input
/// already observed in that exact local interface.
fn local_transition_study(q:&Value,v:&Value,c:&AtomicBool)->R<Option<Value>>{
 let plan=&v["originalObservedStateTracePlan"];let candidate=&v["candidate"]["actualTransitionSourceCandidate"];
 let fit=&plan["body"]["actualOriginalFitTransitionCases"];let Some(rows)=fit.as_array().filter(|a|a.len()>=2)else{return Ok(None);};
 let Some(fields)=rows[0]["input"].as_object()else{return Ok(None);};
 let roles=fields.keys().map(|name|json!({"role":name})).collect::<Vec<_>>();
 let contract=actual_input_contract(&candidate["program"],&json!({"inputRoles":roles}),fit)?;
 let fitting=match projected_cases(fit,&contract){Ok(case)=>case,Err(_)=>return Ok(None)};
 // The original whole-goal mapping and source scope have already been
 // verified. Reopen original raw trajectory rows, not generated model states.
 let raw=original_assessment_cases(q,c)?;
 let Some(held)=super::state_trace_synthesis::independent_transition_cases(plan,&raw,c)?else{return Ok(None);};
 let all_evaluation=match projected_cases(&json!(held),&contract){Ok(case)=>case,Err(_)=>return Ok(None)};
 let original_count=all_evaluation.len();let fit_inputs=fitting.iter().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>();
 let mut evaluation=all_evaluation.into_iter().filter(|r|!fit_inputs.contains(&sha(&r["input"].to_string()))).collect::<Vec<_>>();
 if evaluation.len()<2||evaluation.iter().filter_map(|r|r["originalTrajectoryCaseId"].as_str()).collect::<BTreeSet<_>>().len()<2{return Ok(None);}
 // Bounded proposal uses source identity order, never outcome labels, to
 // select an explicitly scoped extent. Parent whole-sequence assessment
 // remains separate and complete.
 evaluation.sort_by_key(|r|sha(&r["input"].to_string()));evaluation.truncate(256);
 let expected_roots=mapping_tables(&v["mapping"],true).into_iter().filter_map(|r|r["sourceId"].as_str()).collect::<BTreeSet<_>>();
 if evaluation.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>()!=expected_roots{return Ok(None);}
 let mut fitting=fitting;fitting.sort_by_key(|r|sha(&r["input"].to_string()));
 let fit_count=fitting.len();
 if fitting.len()>48{let total=fitting.len();fitting=(0..48).map(|i|fitting[i*(total-1)/47].clone()).collect();}
 Ok(Some(json!({"candidate":candidate,"actualInputContract":contract,"fit":fitting,"evaluation":evaluation,
  "originalDistinctTransitionFitCount":fit_count,"originalDistinctTransitionAssessmentCount":original_count,
  "freshLocalAssessmentCount":evaluation.len(),"originalObservedAlignmentDigest":plan["digest"],
  "candidateFrozenInOriginalWholeSequenceBeforeEvaluation":true,"historicalIndependentLabelsFedIntoConstruction":false})))
}
/// A retained pure mechanism may already solve the fresh objective. Freeze
/// bounded source-disjoint competitors using original fit interface and
/// structural role correspondence alone, before any heldout execution.
/// No historical inputs, labels, or constants are copied into bindings.
fn incumbent_history(q:&Value)->BTreeMap<String,Value>{let mut profiles=BTreeMap::<String,(BTreeSet<String>,BTreeSet<String>)>::new();for row in super::experience_kernel::executable_experience::reopened_outcome_witnesses(q){let Some(id)=row["artifactIdentity"].as_str()else{continue;};let e=&row["originalEvidenceReceipt"];let fit=e["constructionContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let held=e["independentHeldContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let result=profiles.entry(id.to_owned()).or_default();for case in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){if let Some((id,_,passed))=super::experience_kernel::executable_case_identity::verified_pin(case,&fit,&held){if passed{result.0.insert(id);}else{result.1.insert(id);}}}}
 profiles.into_iter().map(|(id,(yes,no))|(id,json!({"knownIndependentSuccessCasePins":yes,"knownIndependentCounterexampleCasePins":no,"actualCoverageTransportComplete":q["actualHostNativeCaseCoverageTransportComplete"]==true}))).collect()}
/// Reconstruct the frozen executable from its still-current original
/// capsule and exact role map. No copy of every incumbent AST occupies the
/// persistent competition frontier, and no held outcome can select a map.
fn reopen_incumbent_program(q:&Value,old:&Value)->R<Value>{if old["actualFrozenRepresentationTransport"].is_object(){return representation_transport::reopen_competitor(q,old);}let name=st(old,"retainedSkillName")?;let cap=&q["skills"][name];native_skill::validate_capsule(cap)?;if cap["digest"]!=old["retainedCapsuleDigest"]{return Err("E_SCOPE: frozen incumbent capsule changed".into());}let Some([stage])=cap["body"]["stages"].as_array().map(Vec::as_slice)else{return Err("E_SCOPE: frozen incumbent stage changed".into());};if stage["programDigest"]!=old["retainedStageProgramDigest"]{return Err("E_INTEGRITY: frozen incumbent executable changed".into());}let original=&stage["program"];let output=st(old,"actualFrozenOutputCorrespondence")?;let map=old["actualFrozenInputCorrespondence"].as_object().ok_or("E_SCOPE: frozen incumbent role map")?;
 let program=if old["actualDirectInputRoleProjection"].is_null()&&old["program"].is_object(){old["program"].clone()}else if old["actualDirectInputRoleProjection"]==true&&original["body"]["op"]=="record"&&original["body"]["fields"].get(output).is_some(){let mut p=original.clone();p["body"]=original["body"]["fields"][output].clone();p}else{let(functions,callable)=engineering::link_pure_mechanism(original,&format!("retained-fresh-competition:{}",cap["digest"]))?;let fields=map.iter().map(|(prior,fresh)|Ok((prior.clone(),json!({"op":"input","path":format!("/{}",esc(fresh.as_str().ok_or("E_INTEGRITY: frozen incumbent role correspondence")?))})))).collect::<R<BTreeMap<_,_>>>()?;json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":{"op":"get","value":{"op":"call","name":callable,"args":[{"op":"record","fields":fields}]},"path":format!("/{}",esc(output))}})};
 if old["programDigest"]!=engineering::digest("control.engineering.source",&program)?||old["programContentSha256"]!=sha(&program.to_string()){return Err("E_INTEGRITY: reconstructed incumbent content differs from pre-held freeze".into());}engineering::validate_owned_execution(&program)?;Ok(program)
}
fn freeze_incumbent_competition(q:&Value,mapping:&Value,fit:&[Value],evaluation:&[Value],candidate:&Value,transport:&Value,c:&AtomicBool)->R<(Vec<Value>,bool,usize)>{
 let Ok(current_input)=native_skill::shape(&fit.iter().map(|r|&r["input"]).collect::<Vec<_>>())else{return Ok((vec![],true,0));};
 let Ok(current_output)=native_skill::shape(&fit.iter().map(|r|&r["output"]).collect::<Vec<_>>())else{return Ok((vec![],true,0));};
 let Some(current_fields)=current_input["fields"].as_object()else{return Ok((vec![],true,0));};
 let output_role=st(mapping,"fieldRole")?;
 let evaluation_roots=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let evaluation_pins=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|s|evaluation_roots.contains(s))).flat_map(witness_pins).collect::<BTreeSet<_>>();
 let mut choices=Vec::new();let mut seen=BTreeSet::new();let history=incumbent_history(q);
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){
  stop(c)?;
  // Only the existing host retained project catalog or an actually
  // independently acquired transient study skill can be an incumbent.
  if !name.starts_with("project:")&&!name.starts_with("transient-study:"){continue;}
  native_skill::validate_capsule(cap)?;let b=&cap["body"];
  let Some([stage])=b["stages"].as_array().map(Vec::as_slice)else{continue;};
  if b["links"].as_array().is_none_or(|a|!a.is_empty()){continue;}
  let mut roots=BTreeSet::<String>::new();for v in [&b["creationSource"],&stage["sourceRoot"]]{if let Some(s)=v.as_str(){roots.insert(s.to_owned());}}
  roots.extend(b["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  let mut pins=b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  for support in stage["originalEvidenceSources"].as_array().into_iter().flatten(){if let Some(s)=support["sourceId"].as_str(){roots.insert(s.to_owned());}pins.extend(witness_pins(support));}
  if roots.iter().any(|r|evaluation_roots.contains(r.as_str()))||!pins.is_disjoint(&evaluation_pins){continue;}
  let Some(prior_fields)=stage["inputShape"]["fields"].as_object()else{continue;};
  let Some(outputs)=stage["outputShape"]["fields"].as_object()else{continue;};
  let output=if outputs.get(output_role).is_some_and(|s|native_skill::compatible(&current_output,s)||native_skill::compatible(s,&current_output)){output_role.to_owned()}
   else{let possible=outputs.iter().filter(|(_,s)|native_skill::compatible(&current_output,s)||native_skill::compatible(s,&current_output)).map(|(n,_)|n.clone()).collect::<Vec<_>>();let [name]=possible.as_slice()else{continue;};name.clone()};
  let mut correspondence=BTreeMap::<String,String>::new();let mut used=BTreeSet::new();let mut valid=true;
  // Exact named source roles first. Unnamed cross-schema roles may only
  // bind through a unique remaining compatible structural correspondence.
  for(p,s)in prior_fields{if let Some(fresh)=current_fields.get(p){if !native_skill::compatible(fresh,s){valid=false;break;}correspondence.insert(p.clone(),p.clone());used.insert(p.clone());}}
  if !valid{continue;}
  for(p,s)in prior_fields{if correspondence.contains_key(p){continue;}
   let available=current_fields.iter().filter(|(k,fresh)|!used.contains(*k)&&native_skill::compatible(fresh,s)).map(|(k,_)|k.clone()).collect::<Vec<_>>();
   let [role]=available.as_slice()else{valid=false;break;};correspondence.insert(p.clone(),role.clone());used.insert(role.clone());
  }
  if !valid||correspondence.is_empty(){continue;}
  let historical_inputs=native_skill::stage_observed_input_pins(stage)?;
  // Input identity is not a label. A previously observed identical stage
  // input cannot provide fresh independent behavioral comparison even when
  // it is repackaged in a different current source document.
  if evaluation.iter().any(|r|{
    let fresh=correspondence.iter().map(|(old,current)|r["input"].get(current).map(|v|(old.clone(),v))).collect::<Option<BTreeMap<_,_>>>();
    fresh.is_none_or(|x|native_skill::stage_input_witness_digest(&json!(x)).map_or(true,|digest|historical_inputs.contains(&digest)))
  }){continue;}
  let direct_input=correspondence.iter().all(|(a,b)|a==b)&&current_fields.len()==prior_fields.len();
  let direct_role=direct_input&&output==output_role;
  let original=&stage["program"];
  let direct_body=if direct_input&&original["body"]["op"]=="record"{original["body"]["fields"].get(&output).cloned()}else{None};
  let pure_direct=direct_body.is_some();
  let program=if let Some(body)=direct_body{let mut p=original.clone();p["body"]=body;p}
   else{
    let Ok((functions,callable))=engineering::link_pure_mechanism(original,&format!("retained-fresh-competition:{}",cap["digest"]))else{continue;};
    let fields=correspondence.iter().map(|(prior,fresh)|(prior.clone(),json!({"op":"input","path":format!("/{}",esc(fresh))}))).collect::<BTreeMap<_,_>>();
    json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,
      "body":{"op":"get","value":{"op":"call","name":callable,"args":[{"op":"record","fields":fields}]},"path":format!("/{}",esc(&output))}})
   };
  if engineering::validate_owned_execution(&program).is_err(){continue;}let identity=sha(&program.to_string());
  if !seen.insert(cap["digest"].to_string()){continue;}
  choices.push(json!({"retainedSkillName":name,"retainedCapsuleDigest":cap["digest"],"retainedStageProgramDigest":stage["programDigest"],
    "actualDirectInputRoleProjection":direct_input,"programDigest":engineering::digest("control.engineering.source",&program)?,"programContentSha256":identity,"trainingRoots":roots,"originalSourceContentPins":pins,
    "actualFrozenInputCorrespondence":correspondence,"actualFrozenOutputCorrespondence":output,"exactSameExternalRoleContract":direct_role,
    "comparableDirectNativeProgram":pure_direct&&direct_role,"identicalCandidateProgramContent":program==candidate["program"],
    "actualHistoricalCompetenceCoverage":history.get(cap["digest"].as_str().unwrap_or("")).cloned().unwrap_or(Value::Null),"independentLabelsUsedToSelectCorrespondence":false,"externalEffectsAuthorized":false}));
 }
 choices.extend(representation_transport::competing(q,transport,fit,evaluation,candidate,&seen,&history,c)?);
 choices.sort_by_key(|r|(!r["exactSameExternalRoleContract"].as_bool().unwrap_or(false),std::cmp::Reverse(r["actualHistoricalCompetenceCoverage"]["knownIndependentSuccessCasePins"].as_array().map_or(0,Vec::len)),!r["comparableDirectNativeProgram"].as_bool().unwrap_or(false),r["retainedCapsuleDigest"].as_str().unwrap_or("").to_owned()));
 let total=choices.len();let budget=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let mut admitted=0u64;choices.retain(|row|{let bytes=(row.to_string().len() as u64).saturating_mul(2);if bytes>budget.saturating_sub(admitted){false}else{admitted+=bytes;true}});let complete=choices.len()==total;Ok((choices,complete,total))
}
fn after_candidate_assessment_phase(v:&Value)->&'static str{
 if v["frozenIncumbentCompetition"].as_array().is_some_and(|a|!a.is_empty())&&v["incumbentCompetitionCompleted"]!=true{"compare-incumbent-original-fit"}else{next_portable_phase(v)}
}
fn advance_incumbent(v:&mut Value){let next=v["incumbentAt"].as_u64().unwrap_or(0)+1;v["incumbentAt"]=json!(next);v["incumbentFitReplay"]=Value::Null;v["child"]=Value::Null;v["phase"]=json!("compare-incumbent-original-fit");}
/// Freeze a genuinely different source-derived fit mechanism before any
/// protected current outcomes are observed. Resume the already-owned
/// native fit frontier, never re-fit or tune from independent labels.
fn has_acquired_abstraction(candidate:&Value,study:&Value)->bool{
 let ids=candidate["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 study["actualAcquiredCompositeProductions"].as_array().into_iter().flatten().any(|r|r["productionDigest"].as_str().is_some_and(|id|ids.contains(id)))
}
fn freeze_fit_portfolio_alternative(v:&mut Value,mapping:&Value,g:&Value,c:&AtomicBool)->R<()>{
 let primary=v["actualFrozenFitPortfolioPrimary"].clone();let basis=&v["actualFitPortfolioFreezeBasis"];
 if basis["actualOriginalFitDigest"]!=sha(&v["fit"].to_string())||basis["actualAcquiredGrammarDigest"]!=sha(&v["constructionGrammar"].to_string())||basis["actualPrimaryProgramDigest"]!=primary["programDigest"]||basis["actualIndependentLabelsConsulted"]!=false{return Err("E_INTEGRITY: exact original fit portfolio source changed".into());}
 let contract=actual_input_contract(&primary["program"],mapping,&v["fit"])?;let fingerprint=program_abstraction::mechanism_graph_identity(&primary["program"]);
 if basis["actualPrimaryMechanismGraphDigest"]!=fingerprint{return Err("E_INTEGRITY: frozen original fit architecture changed".into());}
 let mut frontier=v["actualFitPortfolioAlternativeSearchFrontier"].clone();let mut alternative=Value::Null;let mut remaining=g["steps"].as_u64().unwrap_or(4096);let mut attempts=v["actualFitPortfolioAlternativeSourceAttempts"].as_array().cloned().unwrap_or_default();let mut disposition=Value::Null;let mut pending=frontier.is_object();let mut blocker=Value::Null;let mut count=v["actualFitPortfolioComparisonAttemptCount"].as_u64().unwrap_or(0);let mut chain=v["actualFitPortfolioComparisonAttemptChain"].as_str().unwrap_or("").to_owned();let mut kept_bytes=attempts.iter().map(|r|r.to_string().len()as u64).sum::<u64>();let max_receipt=g["memoryBytes"].as_u64().unwrap_or(64<<20)/64;let mut record=|row:Value|{count=count.saturating_add(1);chain=sha(&json!([chain,row]).to_string());let bytes=row.to_string().len()as u64;if bytes<=max_receipt.saturating_sub(kept_bytes){kept_bytes+=bytes;attempts.push(row);}};
 while remaining>0{
  stop(c)?;let mut budget=g.clone();budget["steps"]=json!(remaining);budget["totalNativeSteps"]=json!(remaining);let result=engineering::resume_search(&frontier,&budget,c)?;
  let used=result["receipt"]["schedulingStepsThisGrant"].as_u64().unwrap_or(0).saturating_add(result["receipt"]["nativeStepsThisGrant"].as_u64().unwrap_or(0));remaining=remaining.saturating_sub(used.max(1));
  let previous=frontier["digest"].clone();frontier=result["checkpoint"].clone();disposition=result["reason"].clone();blocker=if result["reason"]["kind"]=="memory"{result["reason"].clone()}else{result["blocker"].clone()};pending=frontier.is_object()&&matches!(result["state"].as_str(),Some("suspended"|"candidate"));
  if result["state"]!="candidate"{if pending&&frontier["digest"]==previous&&used==0&&!blocker.is_object(){pending=false;}break;}let candidate=&result["candidate"];
  if candidate["fit"]["allObservedCasesMatched"]!=true{continue;}let next_fingerprint=program_abstraction::mechanism_graph_identity(&candidate["program"]);
  let next_contract=match actual_input_contract(&candidate["program"],mapping,&v["fit"]){Ok(contract)=>contract,Err(_)=>{record(json!({"actualFitProgramDigest":candidate["programDigest"],"actualSameExternalInputRoleContract":false,"actualOriginalInterfaceUnresolved":true}));continue;}};
  let same_interface=next_contract["selectedActualInputRoles"]==contract["selectedActualInputRoles"];let distinct=next_fingerprint!=fingerprint&&candidate["programDigest"]!=primary["programDigest"];
  record(json!({"actualFitProgramDigest":candidate["programDigest"],"actualValueFreeMechanismGraphDigest":next_fingerprint,"actualSameExternalInputRoleContract":same_interface,"actualStructurallyDifferentMechanism":distinct}));
  if same_interface&&distinct{alternative=candidate.clone();pending=false;break;}
 }
 drop(record);v["actualFitPortfolioComparisonAttemptCount"]=json!(count);v["actualFitPortfolioComparisonAttemptChain"]=json!(chain);
 if alternative.is_null()&&pending{
  // A renewed fit-only quantum may discover a genuinely different
  // executable without consulting any independent outcome. Preserve the
  // exact engine frontier and accumulated comparison identities, instead
  // of silently discarding that mechanism search at the first grant.
  v["actualFitPortfolioAlternativeSearchFrontier"]=frontier;v["actualFitPortfolioAlternativeSourceAttempts"]=json!(attempts);v["actualFitPortfolioAlternativeBlocker"]=blocker;v["actualFitPortfolioAlternativeSearchDisposition"]=json!({"actualStructurallyDifferentSameInterfaceAlternativeFrozen":false,"actualRemainingFitSearchDisposition":disposition,"actualFitOnlyContinuationRetained":true,"actualIndependentLabelsConsulted":false});return Ok(());
 }
 v["actualFitPortfolioAlternativeBlocker"]=Value::Null;v["actualFitPortfolioAlternativeSourceAttempts"]=Value::Null;v["actualFrozenFitPortfolioAlternative"]=alternative.clone();v["actualFitPortfolioAlternativeSearchDisposition"]=json!({"actualStructurallyDifferentSameInterfaceAlternativeFrozen":alternative.is_object(),"actualSourceFitCandidateComparisons":attempts,"actualSourceFitCandidateComparisonCount":count,"actualSourceFitCandidateComparisonDigestChain":chain,"actualPendingFitFrontierDigest":frontier["digest"],"actualRemainingFitSearchDisposition":disposition,"actualIndependentLabelsConsulted":false,"actualFutureAlternativesRequireFreshIndependentAssessment":true});
 // The unresolved fit-only frontier remains a proposal, not permission to
 // try another candidate against the same protected source after failure.
 v["actualFitPortfolioAlternativeSearchFrontier"]=Value::Null;v["actualFrozenFitPortfolioReady"]=primary;v["actualFitPortfolioFreezeComplete"]=json!(true);v["phase"]=json!("construct-from-fit-only");Ok(())
}
fn independent_native_work(assessment:&Value)->Option<u64>{
 assessment["results"].as_array()?.iter().try_fold(0u64,|sum,row|sum.checked_add(row["receipt"]["totalNativeWork"].as_u64()?))
}
fn prior_success(row:&Value)->BTreeSet<&str>{row["actualHistoricalCompetenceCoverage"]["knownIndependentSuccessCasePins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()}
fn prior_failure(row:&Value)->BTreeSet<&str>{row["actualHistoricalCompetenceCoverage"]["knownIndependentCounterexampleCasePins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()}
fn direct_cost(row:&Value)->Option<(u64,u64)>{if row["comparableDirectNativeProgram"]!=true{return None;}Some((row["actualIndependentNativeSteps"].as_u64()?,row["actualIndependentNativeWork"].as_u64()?))}
fn stronger_incumbent(a:&Value,b:&Value,passed:bool)->bool{
 let raw_a=prior_success(a);let raw_b=prior_success(b);let no_a=prior_failure(a);let no_b=prior_failure(b);let yes_a=raw_a.difference(&no_a).copied().collect::<BTreeSet<_>>();let yes_b=raw_b.difference(&no_b).copied().collect::<BTreeSet<_>>();if !yes_b.is_subset(&yes_a)||no_a.iter().any(|p|yes_b.contains(p)){return false;}
 // Do not rank outcomes from different historical scopes by a pooled score.
 // Exact previous case coverage is a partial order; direct native resource
 // measurements are comparable only on the same freshly observed cases.
 let strictly_more=yes_a!=yes_b||no_b.iter().any(|p|yes_a.contains(p)&&!yes_b.contains(p));
 if !passed{return strictly_more;}match(direct_cost(a),direct_cost(b)){(Some((sa,wa)),Some((sb,wb)))=>sa<=sb&&wa<=wb&&(strictly_more||sa<sb||wa<wb),_=>strictly_more&&a["actualComparedProgramDigest"]==b["actualComparedProgramDigest"]}
}
fn incumbent_decision(v:&Value)->Value{
 let rows=v["actualIncumbentComparisons"].as_array().cloned().unwrap_or_default();let candidate_steps=v["assessment"]["receipt"]["nativeStepsTotal"].as_u64();let candidate_work=independent_native_work(&v["assessment"]);
 let passed=rows.iter().filter(|r|r["actualIndependentAssessmentPassed"]==true&&r["exactSameExternalRoleContract"]==true&&r["actualIndependentEvidenceDigest"]==v["assessment"]["evidenceDigest"]).collect::<Vec<_>>();
 let defeated=rows.iter().filter(|r|r["actualIndependentAssessmentPassed"]==false&&r["actualOriginalFitAllMatched"]==true&&r["exactSameExternalRoleContract"]==true&&r["actualIndependentEvidenceDigest"]==v["assessment"]["evidenceDigest"]).collect::<Vec<_>>();
 let frontier=|choices:&[&Value],passed:bool|{choices.iter().copied().filter(|b|!choices.iter().copied().any(|a|a["retainedCapsuleDigest"]!=b["retainedCapsuleDigest"]&&stronger_incumbent(a,b,passed))).map(|r|r["retainedCapsuleDigest"].clone()).collect::<Vec<_>>()};
 let passing_frontier=frontier(&passed,true);let defeated_frontier=frontier(&defeated,false);let admitted=v["actualFrozenAdmittedIncumbentCount"].as_u64().unwrap_or_else(||v["frozenIncumbentCompetition"].as_array().map_or(0,|a|a.len()as u64));let inventory=v["actualFrozenCompatibleIncumbentInventoryCount"].as_u64().unwrap_or(admitted);
 let complete=v["actualFrozenIncumbentInventoryComplete"]!=false&&admitted==inventory&&rows.len()as u64==admitted;
 let mut recommendation="retain-new-source-derived-candidate";let mut selected=Value::Null;let mut replacement=Value::Null;
 if complete&&v["assessment"]["passed"]==true{
  if let [id]=passing_frontier.as_slice(){if let Some(old)=passed.iter().copied().find(|r|r["retainedCapsuleDigest"]==*id){let faster=direct_cost(old).zip(candidate_steps.zip(candidate_work)).is_some_and(|((prior_steps,prior_work),(steps,work))|steps<=prior_steps&&work<=prior_work&&(steps<prior_steps||work<prior_work));
   if faster{recommendation="replace-exact-incumbent-after-owner-review";replacement=id.clone();}else if old["identicalCandidateProgramContent"]==true||direct_cost(old).zip(candidate_steps.zip(candidate_work)).is_some_and(|((prior_steps,prior_work),(steps,work))|prior_steps<=steps&&prior_work<=work){recommendation="reuse-existing-equally-qualified-incumbent";selected=id.clone();}}
  }else if passed.is_empty(){if let [id]=defeated_frontier.as_slice(){recommendation="replace-exact-incumbent-after-owner-review";replacement=id.clone();}}
 }
 json!({"schema":"asterion.control.actual-fresh-executable-competence-competition/1","actualFrozenCompetitorCount":admitted,"actualCompatibleIncumbentInventoryCount":inventory,"actualCompleteCompatibleIncumbentComparison":complete,"actualPassingNondominatedIncumbents":passing_frontier,"actualPreviouslyValidatedDefeatedIncumbents":defeated_frontier,"actualDistinctIncomparableValidatedCompetencePreserved":true,
  "actualSameFreshSourceCompetitorComparisons":rows,"candidateProgramDigest":v["assessment"]["programDigest"],"candidateIndependentResultDigest":v["assessment"]["resultDigest"],"freshIndependentEvidenceDigest":v["assessment"]["evidenceDigest"],"candidatePassedAllFreshOriginalCases":v["assessment"]["passed"],"candidateActualIndependentNativeSteps":candidate_steps,"candidateActualIndependentNativeWork":candidate_work,
  "recommendedRetention":recommendation,"preferredExistingCompetenceDigest":selected,"exactImprovedIncumbentCapsuleDigest":replacement,"newIndependentBehavioralOrMeasuredExecutionBenefitEstablished":recommendation=="replace-exact-incumbent-after-owner-review","historicalLabelsUsedToConstructAlternateCandidate":false,"activationAuthorized":false,"externalEffectsAuthorized":false})
}
fn portable_incumbent_decision(v:&Value,q:&Value,cap:&Value,source_rows:&[Value],inherited:&BTreeSet<String>)->R<(Value,Value)>{
 let current_fit=source_rows.iter().filter(|r|r["supportKind"]=="construction"||r["supportKind"]=="source-operator").flat_map(witness_pins).chain(inherited.iter().cloned()).collect::<BTreeSet<_>>();
 let current_held=source_rows.iter().filter(|r|r["supportKind"]=="independent-assessment").flat_map(witness_pins).collect::<BTreeSet<_>>();
 let cases=super::experience_kernel::executable_case_identity::assessed_cases(&v["assessment"],&v["evaluation"],source_rows,&v["mapping"],&current_fit)?;
 if v["actualIndependentIncumbentCompetition"].is_null(){if v["actualFrozenCompatibleIncumbentInventoryCount"].as_u64().unwrap_or(0)>0{return Ok((incumbent_decision(v),cases));}return Ok((Value::Null,cases));}
 let mut comparisons=v["actualIncumbentComparisons"].as_array().cloned().unwrap_or_default();let Some([current])=cap["body"]["stages"].as_array().map(Vec::as_slice)else{return Ok((v["actualIndependentIncumbentCompetition"].clone(),cases));};
 for row in &mut comparisons{if row["exactSameExternalRoleContract"]!=true{continue;}let prior=q["skills"].as_object().into_iter().flatten().map(|(_,skill)|skill).find(|skill|skill["digest"]==row["retainedCapsuleDigest"]);
  let exact=prior.and_then(|skill|skill["body"]["stages"].as_array()).and_then(|stages|if stages.len()==1{Some(&stages[0])}else{None}).is_some_and(|stage|stage["inputShape"]==current["inputShape"]&&stage["outputShape"]==current["outputShape"]);
  if !exact{row["exactSameExternalRoleContract"]=json!(false);row["comparableDirectNativeProgram"]=json!(false);row["actualPortableObservedTypeContractDiffers"]=json!(true);}
 }
 let basis=json!({"actualIncumbentComparisons":comparisons,"frozenIncumbentCompetition":v["frozenIncumbentCompetition"],"actualFrozenAdmittedIncumbentCount":v["actualFrozenAdmittedIncumbentCount"],"actualFrozenCompatibleIncumbentInventoryCount":v["actualFrozenCompatibleIncumbentInventoryCount"],"actualFrozenIncumbentInventoryComplete":v["actualFrozenIncumbentInventoryComplete"]!=false&&q["actualHostNativeCaseCoverageTransportComplete"]!=false,"assessment":v["assessment"]});let mut decision=incumbent_decision(&basis);decision["actualPortableObservedRoleComparisonRevalidated"]=json!(true);
 if decision["recommendedRetention"]=="replace-exact-incumbent-after-owner-review"{
  let old=decision["exactImprovedIncumbentCapsuleDigest"].clone();let prior=q["skills"].as_object().into_iter().flatten().map(|(_,skill)|skill).find(|skill|skill["digest"]==old);
  let required_pairs=prior.and_then(|skill|skill["body"]["stages"].as_array()).into_iter().flatten().flat_map(|stage|stage["actualIndependentObservedInterfaceExpansion"]["body"]["actualIndependentRowWitnesses"].as_array().into_iter().flatten()).filter_map(|row|Some((row["actualIndependentInputDigest"].as_str()?.to_owned(),row["actualIndependentOutputDigest"].as_str()?.to_owned()))).collect::<BTreeSet<_>>();
  let historical=super::experience_kernel::executable_experience::reopened_outcome_witnesses(q);
  let mut previous_cases=BTreeSet::<String>::new();let mut represented_pairs=BTreeSet::<(String,String)>::new();let mut prior_sources=BTreeSet::<String>::new();
  for w in historical.iter().filter(|w|w["artifactIdentity"]==old){
   let e=&w["originalEvidenceReceipt"];let fit=e["constructionContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let held=e["independentHeldContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
   for row in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){if let Some((pin,sources,true))=super::experience_kernel::executable_case_identity::verified_pin(row,&fit,&held){previous_cases.insert(pin);prior_sources.extend(sources);if let(Some(a),Some(b))=(row["actualOriginalPortableStageInputWitnessDigest"].as_str(),row["actualOriginalPortableStageExpectedOutputWitnessDigest"].as_str()){represented_pairs.insert((a.to_owned(),b.to_owned()));}}}
  }
  for r in historical_regression::previous_regression_refs(q,&old){if let Some(pin)=r["actualOriginalHistoricalCasePin"].as_str(){previous_cases.insert(pin.to_owned());prior_sources.extend(r["actualOriginalHistoricalContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}
  let current_success=cases["body"]["actualIndependentExecutableCaseComparisons"].as_array().into_iter().flatten().filter_map(|row|{let(pin,_,passed)=super::experience_kernel::executable_case_identity::verified_pin(row,&current_fit,&current_held)?;passed.then_some(pin)}).collect::<BTreeSet<_>>();
  let replay=&v["actualHistoricalRegressionReceipt"];let rb=&replay["body"];
  let replay_pins=if replay["state"]=="historical-original-regression-evaluated"&&rb["actualHistoricalIncumbentArtifact"]==old&&rb["actualFrozenCandidateProgramDigest"]==v["assessment"]["programDigest"]&&rb["actualFreshIndependentResultDigest"]==v["assessment"]["resultDigest"]&&rb["historicalRegressionIsNewIndependentGain"]==false{replay["actualHistoricallyPreservedCasePins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>()}else{BTreeSet::new()};
  if !replay_pins.is_empty(){for r in rb["actualHistoricalOriginalWorkCaseReferences"].as_array().into_iter().flatten().filter(|r|r["actualOriginalHistoricalCasePin"].as_str().is_some_and(|p|replay_pins.contains(p))){if let(Some(a),Some(b))=(r["actualOriginalPortableStageInputWitnessDigest"].as_str(),r["actualOriginalPortableStageExpectedOutputWitnessDigest"].as_str()){represented_pairs.insert((a.to_owned(),b.to_owned()));}}}
  let preserved=current_success.union(&replay_pins).cloned().collect::<BTreeSet<_>>();
  let missing=previous_cases.difference(&preserved).cloned().collect::<BTreeSet<_>>();let linked=!required_pairs.is_empty()&&required_pairs.is_subset(&represented_pairs);
  let mechanisms=if let Some(prior)=prior{historical_regression::mechanism_preservation(prior,cap,replay,&v["assessment"])?}else{Value::Null};
  let mechanism_complete=mechanisms["body"]["actualCompleteHistoricallyQualifiedMechanismPreservation"]==true;
  // Independently observed ordinary transfers are real additional
  // validated scopes. A challenger passing new Work cases cannot erase
  // a rare previously successful scope it has never actually preserved.
  // Keep the live incumbent and challenger until the exact source case
  // is independently compared again or the unchanged executable is
  // demonstrably carried forward.
  let mut prior_scoped=BTreeSet::new();let mut candidate_scoped=BTreeSet::new();let mut candidate_scoped_fail=BTreeSet::new();let mut exact_same_program=true;
  let ordinary=q["actualContinualExperienceMemory"].as_object().filter(|_|q["actualContinualExperienceMemory"]["digest"]==sha(&q["actualContinualExperienceMemory"]["body"].to_string())).map(|_|&q["actualContinualExperienceMemory"]["body"]["witnesses"]).unwrap_or(&Value::Null);
  for w in q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().chain(ordinary.as_array().into_iter().flatten()){
   let Some((id,_,passed))=super::experience_kernel::relational_application_contract::verified_scope_comparison(w)else{continue;};
   if w["artifactIdentity"]==old&&passed{prior_scoped.insert(id);exact_same_program&=w["originalEvidenceReceipt"]["actualEvaluatedProgramDigest"]==v["assessment"]["programDigest"];}
   else if w["artifactIdentity"]==cap["digest"]{if passed{candidate_scoped.insert(id);}else{candidate_scoped_fail.insert(id);}}
  }
  let missing_scoped=if exact_same_program{BTreeSet::new()}else{prior_scoped.difference(&candidate_scoped).cloned().collect::<BTreeSet<_>>()};
  let scoped_complete=missing_scoped.is_empty()&&prior_scoped.is_disjoint(&candidate_scoped_fail);
  let complete=scoped_complete&&q["actualHostNativeCaseCoverageTransportComplete"]==true&&linked&&!previous_cases.is_empty()&&missing.is_empty()&&!prior_sources.is_empty()&&prior_sources.is_disjoint(&current_held)&&replay["actualHistoricalReplayComplete"]==true&&mechanism_complete;
  decision["actualIndependentlyBoundHistoricalMechanismPreservation"]=mechanisms;
  decision["actualHistoricalRegressionReceipt"]=replay.clone();
  decision["actualCumulativeHistoricalNonregressionBasis"]=json!({"actualPreviouslySuccessfulOrdinaryTransferCasePins":prior_scoped,"actualSuccessorIndependentOrdinaryTransferCasePins":candidate_scoped,"actualSuccessorCounterexampleOrdinaryTransferCasePins":candidate_scoped_fail,"actualMissingPreviouslySuccessfulOrdinaryTransferCasePins":missing_scoped,"actualOrdinaryTransferScopeCoveragePreserved":scoped_complete,"actualPreviouslyQualifiedIncumbentArtifact":old,"actualPreviouslyIndependentStageProofCaseCount":required_pairs.len(),"actualReopenedPriorStageProofCaseCount":represented_pairs.len(),"actualExactKnownSuccessfulPriorCasePins":previous_cases,"actualPreviouslySuccessfulCasesNotYetVerifiedOnFrozenCandidate":missing,"actualOriginalPriorStageProofScopeRepresented":linked,"actualCompletePreviouslyQualifiedBehaviorPreserved":complete,"actualIndependentlyBoundHistoricalMechanismsPreserved":mechanism_complete,"actualCurrentIndependentGainIsSeparateFromPriorSourceScopes":prior_sources.is_disjoint(&current_held),"actualHistoricalRegressionReplayOnlyAfterFrozenCandidate":true,"actualPriorRegressionReplayIsNotNewIndependentGain":true,"existingExactOwnerReviewedOriginalSourceRequired":true,"activationAuthorized":false});
  if !complete{
   // A faster or more successful fresh case is actual progress, but
   // cannot evict the earlier independently acquired competence while
   // original validated historical cases remain unverified on this
   // frozen candidate. Retain the new contender and incumbent separately.
   decision["actualFreshScopedImprovementCandidate"]=old;decision["recommendedRetention"]=json!("retain-new-source-derived-candidate");decision["exactImprovedIncumbentCapsuleDigest"]=Value::Null;decision["actualHistoricalReplacementDeferred"]=json!(true);
  }
 }
 Ok((decision,cases))
}

fn role_obligation(q:&Value,mapping:&Value)->R<Value>{
 let (mut role,mut shape,objective)=target(q)?;let basis=causal_mapping_basis(q,mapping);if !basis.is_null(){role=basis["unfulfilledObjectiveRole"]["actualPredicateSymbol"].as_str().unwrap_or(&role).to_owned();shape=Some(basis["requiredOutputShape"].clone());}let body=&q["goalDraft"]["body"];
 let consumer=if let Some(g)=q.get("selectedGap"){body["nodes"].as_array().into_iter().flatten().find(|n|n["id"]==g["node"]).map(|n|json!({"capabilityDigest":n["capabilityDigest"],"inputPath":g["inputPath"]})).unwrap_or(Value::Null)}else{Value::Null};
 let mut result=json!({"originalObjectiveSha256":sha(&objective),"goalLogicalRole":role,"mappedOutcomeRole":mapping["fieldRole"],"originalRequiredShape":shape,"outputShape":mapping["outputShape"],"originalConsumerContract":consumer});if !mapping["actualCurrentRoleObligationIdentity"].is_null(){result["actualCurrentRoleObligationIdentity"]=mapping["actualCurrentRoleObligationIdentity"].clone();}Ok(result)
}
fn witness_pins(table:&Value)->BTreeSet<String>{std::iter::once(table["sourceSha256"].as_str()).flatten().chain(table["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect()}
pub fn acquire(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;
    // Source-only predecessor migration is private to reviewed
    // acquisition. Ordinary invocation catalogs and active aliases never
    // receive these recoverable mechanism donors.
    let migrated=predecessor_migration::merge(q)?;let q=migrated.as_ref().unwrap_or(q);
    let predecessor_catalog=predecessor_migration::reference(q);
    if !q["checkpoint"].is_null()&&q["checkpoint"]["body"]["actualRetainedPredecessorDonorCatalog"]!=predecessor_catalog{return Err("E_SCOPE: original frozen predecessor source migration scope changed".into());}
    // Bridge ordinary and durable Work document identities only after the
    // host has reopened an exact selected root/revision/content. In the
    // ordinary repair path both preview and execution use the same canonical
    // native source scope; the independent source partition is unchanged.
    let mut prepared;
    let q=if q["ordinaryFailureChoicesRequested"]==true||!q["ordinaryFailureCurriculum"].is_null(){
        prepared=q.clone();
        super::workspace::ordinary_goal_outcome::canonicalize_work_source_scopes(&mut prepared)?;
        if prepared["objective"].is_null(){prepared["objective"]=prepared["goalDraft"]["body"]["originalObjective"].clone();}
        &prepared
    }else{q};
    if q["ordinaryFailureChoicesRequested"]==true{
        let fit=q["fitSourceIds"].as_array().ok_or("E_SCOPE: original construction partition required")?;
        if fit.is_empty()||q["evaluationSourceIds"].as_array().is_none_or(Vec::is_empty){return Err("E_SCOPE: separate original construction and new independent sources required".into());}
        // Never allow outcome labels in the goal discovery that precedes
        // repair construction. Only the exact selected construction sources
        // enter this fresh native objective formulation.
        let mut construction=q.clone();
        construction["sourceObservations"]=json!(q["sourceObservations"].as_array().into_iter().flatten().filter(|r|fit.contains(&r["sourceId"])).collect::<Vec<_>>());
        construction["sourceScopes"]=json!(q["sourceScopes"].as_array().into_iter().flatten().filter(|r|fit.contains(&r["sourceId"])).collect::<Vec<_>>());
        construction["originalExplanatoryDocuments"]=Value::Null;
        let result=super::goal_workflow_adapter::discover(&construction,c,false)?;
        let draft=&result["draft"];
        if draft["digest"].is_null(){return Ok(json!({"state":"ordinary-failure-original-objective-unresolved","externalEffectsAuthorized":false,"activationAuthorized":false}));}
        let mut current=q.clone();current["goalDraft"]=draft.clone();
        let candidates=super::workspace::ordinary_goal_outcome::curricula(&current,draft).into_iter().filter(|row|{
            let mut selected=current.clone();selected["ordinaryFailureCurriculum"]=row.clone();selected["actualOrdinaryFailureCurriculumReviewed"]=json!(true);
            super::workspace::ordinary_goal_outcome::reviewed_curriculum(&selected).is_ok()
        }).collect::<Vec<_>>();
        return Ok(json!({"state":"review-ordinary-failure-curriculum","originalGoalDraft":draft,"choices":candidates,"independentOutcomeLabelsUsedInConstruction":false,"actualSeparateOwnerMappingAndWorkReviewRequired":true,"externalEffectsAuthorized":false,"activationAuthorized":false}));
    }
    let mut ts=tables(q,c)?;let mut choices=match mappings(q,&ts,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")&&q["scopeDigest"].is_string()=>mappings_version(q,&ts,c,true,false)?,Err(e)=>return Err(e)};let mut variant_interface=true;
    let discovered=super::source_operator_corpus::discover(q,c)?;
    let mut retained_relational=relational_donors::scope_pins(q);retained_relational.extend(context_donors::scope_pins(q));
    if !q["priorFailureLearningReceipt"].is_null(){let prior=checkpoint(&q["priorFailureLearningReceipt"])?;if prior["schema"]!="asterion.control.original-competence-failure/1"||prior["externalEffectsAuthorized"]!=false||q["previousFailureDiagnosticReviewed"]!=true{return Err("E_SCOPE: exact owner-reviewed prior failed competence required".into());}}
    let scope_for=|options:&[Value]|{let mut basis=json!([q["goalDraft"]["digest"],q["selectedGap"],options,discovered.iter().map(|r|&r["sourceProgramWitness"]).collect::<Vec<_>>()]);
        if !q["ordinaryFailureCurriculum"].is_null(){basis.as_array_mut().unwrap().push(q["ordinaryFailureCurriculum"]["digest"].clone());}
        if !retained_relational.is_empty(){basis.as_array_mut().unwrap().push(json!(retained_relational));}
        if q["actualHostRevalidatedNativeOutcomeStudies"].as_array().is_some_and(|a|!a.is_empty())||q["actualHostNativeCaseCoverageTransportComplete"]==false{basis.as_array_mut().unwrap().push(json!({"actualHostRetainedNativeOutcomeScopeDigest":sha(&q["actualHostRevalidatedNativeOutcomeStudies"].to_string()),"actualHostNativeCaseCoverageTransportComplete":q["actualHostNativeCaseCoverageTransportComplete"]}));}

        if q["priorFailureLearningReceipt"].is_null(){sha(&basis.to_string())}else{sha(&json!([basis,q["priorFailureLearningReceipt"]["digest"]]).to_string())}
    };
    let mut scope=scope_for(&choices);
    let Some(selected)=q["selectedMappingDigest"].as_str() else{
        return Ok(json!({"state":"review-original-competence-acquisition","scopeDigest":scope,"choices":choices,"sourceOperatorWitnesses":discovered.iter().map(|r|&r["sourceProgramWitness"]).collect::<Vec<_>>(),
            "heldOutLabelsUsedInConstruction":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
    };
    let historical_cursor=!q["checkpoint"].is_null()&&q["checkpoint"]["body"].get("actualReviewedRoleInterfaceVersion").is_none_or(|v|v.as_u64()==Some(1));
    if q["scopeDigest"]!=scope||historical_cursor{
        // Reopen a previously owner-reviewed exact fixed-role mapping under
        // its original enumeration. Newly discovered variant roles cannot
        // silently alter the prior approved source selection or cursor.
        let prior_variant_choices=mappings_version(q,&ts,c,true,false)?;let prior_variant_scope=scope_for(&prior_variant_choices);
        if !historical_cursor&&q["scopeDigest"]==prior_variant_scope&&prior_variant_choices.iter().any(|m|m["mappingDigest"]==selected){
            choices=prior_variant_choices;scope=prior_variant_scope;
        }else{
        let old_tables=tables_version(q,c,false)?;let old_choices=mappings_version(q,&old_tables,c,false,false)?;let old_scope=scope_for(&old_choices);
        if q["scopeDigest"]!=old_scope||!old_choices.iter().any(|m|m["mappingDigest"]==selected){return Err("E_SCOPE: original source competence mapping changed".into());}
        ts=old_tables;choices=old_choices;scope=old_scope;variant_interface=false;
        }
    }
    let mapping=choices.iter().find(|m|m["mappingDigest"]==selected).ok_or("E_SCOPE: unreviewed original competence mapping")?;
    // New reviewed studies enumerate every currently admitted source role;
    // old sealed cursors retain their exact prior inventory recipe.
    let adaptive_inventory=variant_interface&&(q["checkpoint"].is_null()||matches!(q["checkpoint"]["body"]["actualSourceInventoryVersion"].as_u64(),Some(2|3)));
    let structural_inventory=adaptive_inventory&&(q["checkpoint"].is_null()||q["checkpoint"]["body"]["actualSourceInventoryVersion"]==3);
    let structural_rank_revision=if structural_inventory{json!(sha(&json!([mapping["mappingDigest"],q["actualContinualExperienceMemory"]["digest"],q["skills"].as_object().into_iter().flatten().map(|(n,c)|json!([n,c["digest"]])).collect::<Vec<_>>(),q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().map(|r|&r["witnessDigest"]).collect::<Vec<_>>(),q["actualHostRevalidatedNativeOutcomeStudies"],q["actualHostNativeCaseCoverageTransportComplete"]]).to_string()))}else{Value::Null};
    let mut structural_rank=if structural_inventory&&q["checkpoint"]["body"]["actualStructuralRankRevision"]==structural_rank_revision{q["checkpoint"]["body"]["actualStructuralSkillRankOrder"].as_array().map(|a|a.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>())}else{None};
    let structural_fit=if structural_inventory&&structural_rank.is_none(){Some(cohort_cases(&ts,mapping,false)?)}else{None};
    let causal_basis=causal_mapping_basis(q,mapping);if mapping["actualSelectedCausalGapBasisDigest"].is_string()&&causal_basis.is_null(){return Err("E_SCOPE: exact selected typed causal acquisition role changed".into());}
    let gap_construction_pins=causal_basis["originalIndependentSourcePins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
    if mapping_tables(mapping,true).iter().any(|r|!witness_pins(r).is_disjoint(&gap_construction_pins)){return Err("E_SCOPE: actual causal-gap construction observations cannot also qualify the new executable".into());}

    let mut former_inputs=BTreeSet::new();let mut prior_executable=Value::Null;let mut prior_scope=Value::Null;let obligation=role_obligation(q,mapping)?;
    if !q["priorFailureLearningReceipt"].is_null(){
        let failure=checkpoint(&q["priorFailureLearningReceipt"])?;
        if failure["schema"]!="asterion.control.original-competence-failure/1"||
            (failure["goalDigest"]!=q["goalDraft"]["digest"]&&failure["originalStableRoleObligation"]!=obligation)||failure["originalObjective"]!=mapping["originalObjective"]||
            failure["externalEffectsAuthorized"]!=false||failure["originalAssessment"]["passed"]==true{
            return Err("E_SCOPE: exact earlier failed original-objective assessment required".into());
        }
        if q["previousFailureDiagnosticReviewed"]!=true{return Err("E_SCOPE: explicitly review use of failed assessment for revised construction".into());}
        let old_tables=|eval:bool|{let(one,many)=if eval{("previousEvaluationTable","previousEvaluationTables")}else{("previousFitTable","previousFitTables")};failure[many].as_array().map(|a|a.iter().collect::<Vec<_>>()).unwrap_or_else(||vec![&failure[one]])};
        let old_holdout=old_tables(true);let old_fit=old_tables(false);let overlap=|a:&Value,b:&Value|a["sourceId"]==b["sourceId"]||!witness_pins(a).is_disjoint(&witness_pins(b));
        if old_holdout.iter().any(|old|mapping_tables(mapping,false).iter().any(|r|overlap(r,old))||
            q["sourceObservations"].as_array().into_iter().flatten().any(|r|q["operatorSourceIds"].as_array().into_iter().flatten().any(|id|id==&r["sourceId"])&&overlap(r,old))){
            return Err("E_SCOPE: prior failed independent outcome sources cannot become construction labels or source operators".into());
        }
        if old_fit.iter().chain(old_holdout.iter()).any(|prior|mapping_tables(mapping,true).iter().any(|r|overlap(r,prior))){return Err("E_SCOPE: revised candidate requires a genuinely new independent assessment source".into());}
        if failure["failedExecutable"]["program"].is_object(){if failure["failedExecutable"]["programDigest"]!=failure["originalAssessment"]["programDigest"]||failure["failedExecutable"]["programContentSha256"]!=sha(&failure["failedExecutable"]["program"].to_string()){return Err("E_INTEGRITY: previous independently assessed failed executable changed".into());}prior_executable=failure["failedExecutable"].clone();if failure["originalAssessment"]["state"]=="evaluated"&&failure["originalAssessment"]["results"].as_array().is_some_and(|a|a.iter().any(|r|r["passed"]==false)){prior_scope=prior_repair::validate_scope(q,&prior_executable)?;}}
        for x in failure["originalEvaluationInputPins"].as_array().into_iter().flatten().filter_map(Value::as_str){former_inputs.insert(x.to_owned());}
    }
    let mut v=if q["checkpoint"].is_null(){
        let fit_cases=cohort_cases(&ts,mapping,false)?;let eval_cases=cohort_cases(&ts,mapping,true)?;
        let trace=super::state_trace_synthesis::detect(&fit_cases,mapping,c)?;
        let suspected=super::state_trace_synthesis::suspected_observation_only_roles(&fit_cases,mapping);
        if trace.is_none()&&!suspected.is_empty(){
            return Ok(json!({"state":"competence-original-state-trace-role-review-required","selectedMapping":mapping,
                "observationOnlyOriginalTraceRoles":suspected,"reason":"actual after-state trace reveals the target but the original state transition interface is ambiguous",
                "historicalOutcomeLabelsAdmittedAsInput":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
        }
        let (effective_mapping,fit_cases,eval_cases)=if let Some(plan)=&trace{
            (super::state_trace_synthesis::sanitized_mapping(mapping,plan)?,super::state_trace_synthesis::sanitized_cases(&fit_cases,plan)?,
                super::state_trace_synthesis::sanitized_cases(&eval_cases,plan)?)
        }else{(mapping.clone(),fit_cases,eval_cases)};
        let fit_inputs:BTreeSet<_>=fit_cases.iter().map(|r|sha(&r["input"].to_string())).collect();
        if !fit_inputs.is_disjoint(&former_inputs)||fit_cases.iter().any(|r|prior_executable["actualInputContract"]["selectedActualInputRoles"].as_array().and_then(|roles|roles.iter().map(|role|{let key=role.as_str()?;Some((key,r["input"].get(key)?))}).collect::<Option<BTreeMap<_,_>>>()).is_some_and(|input|former_inputs.contains(&sha(&json!(input).to_string())))){return Err("E_SCOPE: prior protected independent input cannot become construction label through another wrapper".into());}
        if eval_cases.iter().any(|r|{let h=sha(&r["input"].to_string());fit_inputs.contains(&h)||former_inputs.contains(&h)}){return Err("E_EVIDENCE: evaluation contains an already observed construction input".into());}
        let source_corpus=corpus(q,&effective_mapping,&discovered,c,variant_interface,adaptive_inventory,structural_fit.as_deref(),&mut structural_rank)?;
        let base_corpus_digest=sha(&json!(source_corpus).to_string());
        let ordinary=&q["ordinaryFailureCurriculum"];
        let mut ordinary_parent=Value::Null;
        let ordinary_baseline=if ordinary.is_object(){
            let witness=&ordinary["body"]["actualPriorOrdinaryFailureWitnessDigest"];
            let old=source_corpus.iter().find(|row|row["actualOrdinarySourceOutcomeWitnessDigest"]==*witness);
            if let Some(old)=old{
                if sha(&old["program"].to_string())!=ordinary["body"]["actualPriorExecutableProgramDigest"]{return Err("E_INTEGRITY: frozen original ordinary program changed".into());}
                if trace.is_none()&&prior_scope.is_null(){ordinary_parent=ordinary_evolution::freeze(ordinary,old,&effective_mapping,&fit_cases)?.unwrap_or(Value::Null);}
                let frozen=ordinary_parent["prior"].is_object();let executable=if frozen{&ordinary_parent["prior"]["program"]}else{&old["program"]};
                json!({"actualPriorOrdinaryFailureWitnessDigest":witness,"actualPriorOrdinaryCurriculumDigest":ordinary["digest"],"program":executable,"programDigest":engineering::digest("control.engineering.source",executable)?,"trainingRoots":old["sourceLineage"],"inputRoles":ordinary["body"]["actualPriorTypedExternalInputRoles"],"actualFrozenCurrentInputRoles":ordinary_parent["prior"]["actualInputContract"]["selectedActualInputRoles"],"actualFrozenCurrentRoleCorrespondence":ordinary_parent["actualInputRoleCorrespondence"],"actualFrozenBeforeIndependentOutcomeEvaluation":true,"historicalIndependentQualificationEstablished":false})
            }else{json!({"actualPriorOrdinaryFailureWitnessDigest":witness,"actualOriginalExecutableReopenRequired":true,"historicalIndependentQualificationEstablished":false})}
        }else{Value::Null};
        let donor_study=Value::Null;
        let has_relational_donors=(relational_donors::supports_mapping(&effective_mapping)&&q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().is_some_and(|a|!a.is_empty()))||context_donors::available(q,&effective_mapping);
        let corpus_digest=sha(&json!(source_corpus).to_string());
        json!({"schema":"asterion.control.goal-competence-acquisition-cursor/1","actualRetainedPredecessorDonorCatalog":predecessor_catalog,"scopeDigest":scope,"mapping":mapping,"actualReviewedRoleInterfaceVersion":if variant_interface{2}else{1},"actualSourceInventoryVersion":if structural_inventory{3}else if adaptive_inventory{2}else{1},
            "effectiveOriginalConstructionMapping":effective_mapping,"originalObservedStateTracePlan":trace,
            "corpusDigest":corpus_digest,"baseCorpusDigest":base_corpus_digest,"actualRelationalDonorStudy":donor_study,"actualUnifiedCausalGapBasis":causal_basis,"priorFailureDigest":q["priorFailureLearningReceipt"]["digest"],"priorRepairConstructionScope":prior_scope,"corpus":source_corpus,"fit":fit_cases,"evaluation":eval_cases,
            "actualFrozenOrdinaryOriginalMechanism":ordinary_baseline,"actualOrdinaryEvolutionParent":ordinary_parent,"nextSourceGrammarPhase":if has_relational_donors&&!ordinary_parent.is_object(){"acquire-qualified-relational-donors"}else{"acquire-source-grammar"},"actualDirectRelationalFitSelectionEnabled":variant_interface&&q["priorFailureLearningReceipt"].is_null()&&!ordinary_parent.is_object(),
            "phase":if ordinary_parent.is_object(){"acquire-source-grammar"}else if variant_interface&&q["priorFailureLearningReceipt"].is_null()&&trace.is_none()&&transition_lift::available(q,&effective_mapping){"construct-qualified-transition-lift-from-fit-only"}else if variant_interface&&q["priorFailureLearningReceipt"].is_null(){"construct-qualified-graph-from-fit-only"}else if has_relational_donors{"acquire-qualified-relational-donors"}else{"acquire-source-grammar"},"child":null,"candidate":null})
    }else{checkpoint(&q["checkpoint"])?};
    let effective_mapping=if v["originalObservedStateTracePlan"].is_object(){super::state_trace_synthesis::sanitized_mapping(mapping,&v["originalObservedStateTracePlan"])?}else{mapping.clone()};
    if v["schema"]!="asterion.control.goal-competence-acquisition-cursor/1"||
        v["scopeDigest"]!=scope||v["mapping"]!=*mapping||(!v["effectiveOriginalConstructionMapping"].is_null()&&v["effectiveOriginalConstructionMapping"]!=effective_mapping)||
        (!causal_basis.is_null()&&v["actualUnifiedCausalGapBasis"]!=causal_basis)||v["priorFailureDigest"]!=q["priorFailureLearningReceipt"]["digest"]||v["priorRepairConstructionScope"]!=prior_scope||v["baseCorpusDigest"].as_str().unwrap_or(v["corpusDigest"].as_str().unwrap_or(""))!=sha(&json!(corpus(q,&effective_mapping,&discovered,c,variant_interface,adaptive_inventory,structural_fit.as_deref(),&mut structural_rank)?).to_string())||v["corpusDigest"]!=sha(&v["corpus"].to_string()){
        return Err("E_SCOPE: resumed original competence evidence or source skill inventory changed".into());
    }
    if structural_inventory{v["actualStructuralRankRevision"]=structural_rank_revision;v["actualStructuralSkillRankOrder"]=json!(structural_rank);}
    let g=match grant(q,&v){Ok(g)=>g,Err(e)if adaptive_inventory&&e.starts_with("E_RESOURCE")=>{let minimum=(v.to_string().len() as u64).saturating_mul(8).saturating_add(65537);return Ok(suspended(&v,json!({"kind":"memory","actualSourceInventoryRetained":true,"minimumMemoryBytes":minimum,"actualOriginalSourceOperatorCount":v["corpus"].as_array().map_or(0,Vec::len)})));},Err(e)=>return Err(e)};
    match v["phase"].as_str(){
        Some("acquire-qualified-relational-donors")|Some("acquire-composed-relational-donors")=>{
            let composing=v["phase"]=="acquire-composed-relational-donors";
            let mut base=corpus(q,&effective_mapping,&discovered,c,variant_interface,adaptive_inventory,structural_fit.as_deref(),&mut structural_rank)?;
            let previous=v["corpus"].as_array().into_iter().flatten().filter(|r|r["actualAcquisitionSourceKind"]=="source-qualified-relational-native-computation"&&r["actualFrozenWholeGraphDonor"]["actualCurrentContextRepresentationBinding"].is_null()).cloned().collect::<Vec<_>>();
            let prior_context=v["corpus"].as_array().into_iter().flatten().filter(|r|r["actualFrozenWholeGraphDonor"]["actualCurrentContextRepresentationBinding"].is_object()).cloned().collect::<Vec<_>>();
            let fit=v["fit"].as_array().ok_or("E_INTEGRITY: exact current relational donor construction inputs")?;
            let held=v["evaluation"].as_array().ok_or("E_INTEGRITY: exact current relational donor independent inputs")?;
            let previous_study=&v["actualRelationalDonorStudy"];
            let (rows,mut study)=if !composing&&previous_study["actualOriginalRelationRoleSearchCompleteBeforeContext"]==true{(previous,previous_study.clone())}else if relational_donors::supports_mapping(&effective_mapping){relational_donors::collect(q,&effective_mapping,fit,held,&previous,previous_study,composing,c)?}else{(previous,Value::Null)};
            let relational_complete=study.is_null()||study["actualOriginalRelationRoleSearchCompleteBeforeContext"]==true&&!composing||study["actualConstructionRoleSearchComplete"]==true;
            let (context_rows,context_study)=if !composing&&context_donors::available(q,&effective_mapping)&&previous_study["actualContextRoleStudy"]["actualContextRoleSearchComplete"]!=true{
                context_donors::collect(q,&effective_mapping,fit,&prior_context,&previous_study["actualContextRoleStudy"]["actualContextRoleSearchCursor"],c)?
            }else{(prior_context,previous_study["actualContextRoleStudy"].clone())};
            if study.is_null(){study=json!({"actualConstructionRoleSearchComplete":true,"actualOriginalCompositionSearchComplete":true});}
            if !composing{study["actualOriginalRelationRoleSearchCompleteBeforeContext"]=json!(relational_complete);}if context_study.is_object(){study["actualContextRoleStudy"]=context_study.clone();study["actualConstructionRoleSearchComplete"]=json!(relational_complete&&context_study["actualContextRoleSearchComplete"]==true);if context_study["actualContextRoleSearchComplete"]!=true{study["actualUnresolvedResourceFrontier"]=context_study["actualContextRoleResourceBlocker"].clone();}}
            base.extend(rows);base.extend(context_rows);base.extend(v["corpus"].as_array().into_iter().flatten().filter(|r|r["actualPartialOriginalFitCoverage"].is_object()).cloned());v["corpusDigest"]=json!(sha(&json!(base).to_string()));v["corpus"]=json!(base);
            let complete=study.is_null()||study["actualConstructionRoleSearchComplete"]==true;let blocker=study["actualUnresolvedResourceFrontier"].clone();v["actualRelationalDonorStudy"]=study;
            if complete{
                let tried=v["actualPreviouslyComparedComposedRelationPrograms"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
                let direct=v["actualDirectRelationalFitSelectionEnabled"]==true&&v["corpus"].as_array().into_iter().flatten().any(|r|r["actualAcquisitionSourceKind"]=="source-qualified-relational-native-computation"&&r["actualFrozenWholeGraphDonor"]["actualSourceCompositionBasis"].is_object()==composing&&!tried.contains(sha(&r["program"].to_string()).as_str()));
                let next=if composing{if direct{"construct-composed-relational-from-fit-only"}else if v["actualRelationalDonorStudy"]["actualOriginalCompositionSearchComplete"]==true{"acquire-source-grammar"}else{"acquire-composed-relational-donors"}}else if direct{"construct-qualified-relational-from-fit-only"}else if v["actualDirectRelationalFitSelectionEnabled"]==true{"acquire-composed-relational-donors"}else{"acquire-source-grammar"};
                v["phase"]=json!(next);v["child"]=Value::Null;
            }
            let reason=if !complete{json!({"kind":"current-relational-donor-search","actualPendingSourceRoleSearch":blocker})}else if composing&&v["phase"]=="acquire-composed-relational-donors"{v["actualRelationalDonorStudy"]["actualOriginalCompositionResourceBlocker"].clone()}else{Value::Null};
            return Ok(suspended(&v,reason));
        }
        Some("acquire-source-grammar")=>{
            let native_corpus=v["corpus"].as_array().into_iter().flatten().filter(|r|r["abstractCandidateOnly"]!=true).cloned().collect::<Vec<_>>();
            let mut request=json!({"corpus":native_corpus,"start":mapping["outputType"],"retainWholePrograms":false,"retainClosedSubplans":true,"grant":g});
            if !v["child"].is_null(){request["checkpoint"]=v["child"].clone();}
            let acquired=engineering::acquire_grammar(&request,c)?;
            if acquired["state"]=="acquired"{let grammar=augment_structural_grammar(&acquired["grammar"],&effective_mapping)?;let grammar=super::intrinsic_grammar::augment(&grammar,&effective_mapping)?;let grammar=graph_operator::augment(&grammar,&v["corpus"])?;
                let layout=representation_transport::proposals(q,&effective_mapping,&v["fit"],&v["corpus"],&g,c)?;
                let grammar=representation_transport::augment(&grammar,&layout,&effective_mapping)?;
                v["actualFrozenSourceRepresentationTransportProposals"]=layout;
                let callables=callable_abstraction::proposals(q,&v["corpus"],&effective_mapping,&g,c)?;
                let grammar=callable_abstraction::augment(&grammar,&callables)?;
                v["actualFrozenOpenSourceCallableProposals"]=callables;
                if variant_interface{v["actualSourceShapedRepresentationGrammar"]=grammar;v["actualSourceShapedRepresentationFrontier"]=Value::Null;v["phase"]=json!("acquire-source-shaped-representations");}else{v["actualBaseAcquiredGrammar"]=grammar;v["phase"]=json!("acquire-source-abstractions");}v["actualRenewableAbstractionFrontier"]=Value::Null;v["child"]=Value::Null;}
            else if acquired["state"]=="suspended"{v["child"]=acquired["checkpoint"].clone();}else{return Err("E_EVIDENCE: original program grammar unavailable".into());}
            Ok(suspended(&v,acquired["blocker"].clone()))
        }
        Some("acquire-source-shaped-representations")=>{
            let generated=source_shape_grammar::advance(&v["actualSourceShapedRepresentationGrammar"],&effective_mapping,&v["fit"],&v["actualSourceShapedRepresentationFrontier"],&g,c)?;
            if !matches!(generated["state"].as_str(),Some("suspended"|"yielded"|"acquired")){return Err("E_INTEGRITY: original native source representation frontier disposition".into());}
            v["actualSourceShapeRepresentationStudy"]=generated["study"].clone();v["actualSourceShapedRepresentationFrontier"]=generated["checkpoint"].clone();v["actualSourceShapedRepresentationGrammar"]=generated["grammar"].clone();
            // Partial newly acquired representation grammar is already
            // productive; interleave actual native fitting rather than wait
            // for every shape relationship to be enumerated.
            let pin=sha(&generated["grammar"].to_string());
            if generated["state"]=="suspended"&&v["actualLastSourceShapedGrammarQueryPin"]==pin{
                let mut blocker=generated["blocker"].clone();if blocker["kind"]=="memory"{engineering::include_parent_memory(&mut blocker,(v.to_string().len()as u64).saturating_mul(8).saturating_add(65536));}
                return Ok(suspended(&v,blocker));
            }
            if generated["state"]=="acquired"&&v["actualLastSourceShapedGrammarQueryPin"]==pin&&v["actualPriorExhaustedSourceShapeRepresentationFitReceipt"].is_object(){return Ok(json!({"state":"competence-construction-unresolved","selectedMapping":mapping,"actualSourceShapeRepresentationStudy":generated["study"],"actualPriorExhaustedSameSourceShapeGrammarFitReceipt":v["actualPriorExhaustedSourceShapeRepresentationFitReceipt"],"independentEvaluationEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));}
            v["actualLastSourceShapedGrammarQueryPin"]=json!(pin);v["actualBaseAcquiredGrammar"]=generated["grammar"].clone();if generated["state"]=="acquired"{v["actualSourceShapedRepresentationGrammar"]=Value::Null;}v["actualRenewableAbstractionFrontier"]=Value::Null;
            v["actualLastAbstractionGrammarFitPin"]=Value::Null;v["actualPriorExhaustedAbstractionFitReceipt"]=Value::Null;
            v["phase"]=json!("acquire-source-abstractions");v["child"]=Value::Null;Ok(suspended(&v,Value::Null))
        }
        Some("acquire-source-abstractions")=>{
            let abstraction_corpus=v["corpus"].as_array().into_iter().flatten().filter(|r|!r["actualPartialOriginalFitCoverage"].is_object()).cloned().collect::<Vec<_>>();let protected=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|q["evaluationSourceIds"].as_array().is_some_and(|ids|ids.contains(&r["sourceId"]))).flat_map(witness_pins).collect::<BTreeSet<_>>();let macro_ledger=super::experience_kernel::structural_scope_prior_ledger(q,&protected);let empty_macro_models=Value::Null;let macro_models=if q["actualHostNativeCaseCoverageTransportComplete"]==false{&empty_macro_models}else{&macro_ledger["body"]["actualAbstractProductionCarrierScopeAssociations"]};let current_features=v["fit"].as_array().into_iter().flatten().map(|r|super::experience_kernel::executable_scope_learning::features(&r["input"])).collect::<Vec<_>>();
            let acquired=program_abstraction::advance_renewable(&v["actualBaseAcquiredGrammar"],&json!(abstraction_corpus),macro_models,&current_features,&g,&v["actualRenewableAbstractionFrontier"],c)?;
            if acquired["state"]=="suspended"{v["actualRenewableAbstractionFrontier"]=acquired["checkpoint"].clone();let mut blocker=acquired["blocker"].clone();if blocker["kind"]=="memory"{let held=(v.to_string().len()as u64).saturating_mul(8).saturating_add(65536);engineering::include_parent_memory(&mut blocker,held);}return Ok(suspended(&v,blocker));}
            if !matches!(acquired["state"].as_str(),Some("acquired"|"yielded")){return Err("E_EVIDENCE: source computational abstraction frontier unresolved".into());}
            let grammar=acquired["grammar"].clone();let grammar_pin=sha(&grammar.to_string());let old=v["actualLastAbstractionGrammarFitPin"].clone();v["actualSourceDisjointProgramAbstractionStudy"]=acquired["study"].clone();v["actualRenewableAbstractionFrontier"]=acquired["checkpoint"].clone();if acquired["state"]=="acquired"{v["actualBaseAcquiredGrammar"]=Value::Null;if old==grammar_pin&&v["actualPriorExhaustedAbstractionFitReceipt"].is_object(){if v["actualSourceShapedRepresentationFrontier"].is_object(){v["phase"]=json!("acquire-source-shaped-representations");v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));}return Ok(json!({"state":"competence-construction-unresolved","selectedMapping":mapping,"actualSourceAbstractionSearchComplete":true,"actualPriorExhaustedSameGrammarFitReceipt":v["actualPriorExhaustedAbstractionFitReceipt"],"actualSourceDisjointProgramAbstractionStudy":v["actualSourceDisjointProgramAbstractionStudy"],"independentEvaluationEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));}}else if old==grammar_pin{return Ok(suspended(&v,Value::Null));}v["actualLastAbstractionGrammarFitPin"]=json!(grammar_pin);
                let (mut grammar,behavioral_study)=behavioral_abstraction::augment(&grammar,&v["corpus"])?;v["actualRetainedBehavioralOperatorStudy"]=behavioral_study;
                if v["actualOrdinaryEvolutionParent"].is_object()&&q["ordinaryFailureCurriculum"]["body"]["actualPriorObservedFailureBoundary"]["actualTerminalOutcomeObserved"]==false{
                    if !v["actualOrdinaryPartialRepresentationStudy"].is_object(){
                        v["constructionGrammar"]=grammar;v["phase"]=json!("acquire-ordinary-partial-representations");return Ok(suspended(&v,Value::Null));
                    }
                    grammar=ordinary_partial::augment(&grammar,&v["actualOrdinaryPartialRepresentationStudy"],&v["actualOrdinaryEvolutionParent"],&v["fit"])?;
                }
                let grammar_pin=sha(&grammar.to_string());
                if prior_scope.is_null(){if let Some(plan)=graph_operator::partial_composition_plan(&v["corpus"],&v["fit"])?{if v["actualPartialGraphCompositionPlan"]["digest"]!=plan["digest"]{v["actualPartialGraphCompositionPlan"]=plan;v["actualPartialGraphCompositionCursor"]=Value::Null;v["actualPartialGraphCompositionDone"]=json!(false);v["actualPartialGraphCompositionTurn"]=json!(true);v["actualGenericConstructionExhausted"]=json!(false);}}}
                if prior_scope.is_object(){if let Some(search)=prior_repair::start(&prior_executable,&effective_mapping,&grammar,&v["fit"])?{v["constructionGrammar"]=grammar;v["actualPriorResidualAttempted"]=json!(false);v["actualPriorStructuralFrontier"]=Value::Null;v["actualPriorResidualFrontier"]=Value::Null;v["phase"]=json!("repair-prior-executable-from-fresh-fit");v["child"]=search;return Ok(suspended(&v,Value::Null));}v["actualPriorStructuralRepairDisposition"]=json!("prior-typed-interface-not-exactly-established");}
                if v["actualOrdinaryEvolutionParent"].is_object()&&v["actualOrdinaryEvolutionAttemptedGrammarPin"]!=grammar_pin{
                    v["actualOrdinaryEvolutionAttemptedGrammarPin"]=json!(grammar_pin);
                    if let Some(search)=ordinary_evolution::start(&v["actualOrdinaryEvolutionParent"],&effective_mapping,&grammar,&v["fit"])?{
                        v["constructionGrammar"]=grammar;v["actualOrdinaryResidualAttempted"]=json!(false);v["actualOrdinaryStructuralFrontier"]=Value::Null;v["actualOrdinaryResidualFrontier"]=Value::Null;v["phase"]=json!("repair-ordinary-executable-from-original-fit");v["child"]=search;return Ok(suspended(&v,Value::Null));
                    }v["actualOrdinaryEvolutionDisposition"]=json!({"state":"ordinary-parent-source-edit-unavailable-current-grammar","independentLabelsConsulted":false});
                }
                // Automatically factor fixed structured outputs into
                // original typed field-expression goals. The complete
                // assembled program still receives one independent
                // whole-output assessment, never field-wise holdout tuning.
                if v["originalObservedStateTracePlan"].is_object(){
                    let search=super::state_trace_synthesis::start(&grammar,&v["originalObservedStateTracePlan"],&effective_mapping)?;
                    v["constructionGrammar"]=grammar;v["phase"]=json!("construct-observed-state-transition");v["child"]=search;
                }else if let Some(search)=super::structured_program_synthesis::start(&grammar,&v["fit"],&mapping["outputShape"])?{
                    v["constructionGrammar"]=grammar;v["phase"]=json!("construct-structured-fields");v["child"]=search;
                }else{
                    let search=engineering::start_search(&json!({"grammar":grammar,"observations":v["fit"]}),false)?;
                    v["constructionGrammar"]=grammar;v["phase"]=json!("construct-from-fit-only");v["child"]=search;
                }
            Ok(suspended(&v,Value::Null))
        }

        Some("acquire-ordinary-partial-representations")=>{
            let result=ordinary_partial::advance(&v["actualOrdinaryEvolutionParent"],&v["fit"],&v["actualOrdinaryPartialRepresentationCursor"],&g,c)?;
            if result["state"]=="suspended"{
                v["actualOrdinaryPartialRepresentationCursor"]=result["checkpoint"].clone();let mut blocker=result["blocker"].clone();if blocker["kind"]=="memory"{engineering::include_parent_memory(&mut blocker,(v.to_string().len()as u64).saturating_mul(8).saturating_add(65536));}return Ok(suspended(&v,blocker));
            }
            if result["state"]!="completed"{return Err("E_INTEGRITY: actual ordinary partial representation frontier changed".into());}
            v["actualOrdinaryPartialRepresentationStudy"]=result["study"].clone();v["actualOrdinaryPartialRepresentationCursor"]=Value::Null;
            let grammar=ordinary_partial::augment(&v["constructionGrammar"],&v["actualOrdinaryPartialRepresentationStudy"],&v["actualOrdinaryEvolutionParent"],&v["fit"])?;
            v["actualOrdinaryEvolutionAttemptedGrammarPin"]=json!(sha(&grammar.to_string()));
            if let Some(search)=ordinary_evolution::start(&v["actualOrdinaryEvolutionParent"],&effective_mapping,&grammar,&v["fit"])?{
                v["constructionGrammar"]=grammar;v["actualOrdinaryResidualAttempted"]=json!(false);v["actualOrdinaryStructuralFrontier"]=Value::Null;v["actualOrdinaryResidualFrontier"]=Value::Null;v["phase"]=json!("repair-ordinary-executable-from-original-fit");v["child"]=search;
            }else{
                v["actualOrdinaryEvolutionDisposition"]=json!({"state":"ordinary-parent-source-edit-unavailable-current-grammar","actualPartialSourceRepresentationsAvailable":result["study"]["actualPartialRepresentations"].as_array().is_some_and(|a|!a.is_empty()),"independentLabelsConsulted":false});
                if let Some(search)=super::structured_program_synthesis::start(&grammar,&v["fit"],&mapping["outputShape"])?{
                    v["constructionGrammar"]=grammar;v["phase"]=json!("construct-structured-fields");v["child"]=search;
                }else{v["child"]=engineering::start_search(&json!({"grammar":grammar,"observations":v["fit"]}),false)?;v["constructionGrammar"]=grammar;v["phase"]=json!("construct-from-fit-only");}
                reset_acquired_fit_priority(&mut v);
            }
            Ok(suspended(&v,Value::Null))
        }
        Some("construct-cross-family-relation-algebra-from-fit-only")|Some("construct-cross-family-behavioral-abstraction-from-fit-only")|Some("construct-qualified-higher-order-lift-from-fit-only")|Some("construct-qualified-inverse-lift-from-fit-only")|Some("construct-qualified-transition-lift-from-fit-only")|Some("construct-qualified-relational-from-fit-only")|Some("construct-composed-relational-from-fit-only")|Some("construct-qualified-graph-from-fit-only")|Some("construct-from-fit-only")|Some("construct-structured-fields")|Some("construct-observed-state-transition")|Some("repair-prior-executable-from-fresh-fit")|Some("evolve-prior-executable-from-actual-computed-result")|Some("repair-ordinary-executable-from-original-fit")|Some("evolve-ordinary-executable-from-computed-result")=>{
            // The learner receives the acquisition partition exclusively.
            let structured=v["phase"]=="construct-structured-fields";let stateful=v["phase"]=="construct-observed-state-transition";let ordinary_repair=v["phase"]=="repair-ordinary-executable-from-original-fit";let ordinary_residual=v["phase"]=="evolve-ordinary-executable-from-computed-result";let repairing=v["phase"]=="repair-prior-executable-from-fresh-fit"||ordinary_repair;let residual=v["phase"]=="evolve-prior-executable-from-actual-computed-result"||ordinary_residual;
            let ordinary_parent=v["actualOrdinaryEvolutionParent"].clone();let selected_prior=if ordinary_repair||ordinary_residual{&ordinary_parent["prior"]}else{&prior_executable};let selected_scope=if ordinary_repair||ordinary_residual{&ordinary_parent["scope"]}else{&prior_scope};
            let graph_fit=v["phase"]=="construct-qualified-graph-from-fit-only";let transition_fit=v["phase"]=="construct-qualified-transition-lift-from-fit-only";let inverse_fit=v["phase"]=="construct-qualified-inverse-lift-from-fit-only";let higher_order_fit=v["phase"]=="construct-qualified-higher-order-lift-from-fit-only";let behavioral_fit=v["phase"]=="construct-cross-family-behavioral-abstraction-from-fit-only";let relation_algebra_fit=v["phase"]=="construct-cross-family-relation-algebra-from-fit-only";let composed_relational_fit=v["phase"]=="construct-composed-relational-from-fit-only";let relational_fit=v["phase"]=="construct-qualified-relational-from-fit-only"||composed_relational_fit;
            let partial_pending=!graph_fit&&!relational_fit&&!transition_fit&&!inverse_fit&&!higher_order_fit&&!behavioral_fit&&!relation_algebra_fit&&!repairing&&!residual&&v["actualPartialGraphCompositionPlan"].is_object()&&v["actualPartialGraphCompositionDone"]!=true;
            let portfolio_ready=v["actualFrozenFitPortfolioReady"].is_object();
            let partial_turn=!portfolio_ready&&partial_pending&&(v["actualPartialGraphCompositionTurn"]==true||v["actualGenericConstructionExhausted"]==true);
            if partial_pending{v["actualPartialGraphCompositionTurn"]=json!(!partial_turn);}
            // A missing producer/consumer bridge can be discovered from
            // actual acquired mechanisms even when neither has the whole
            // requested interface alone. Interleave with the incumbent
            // general grammar search rather than monopolizing the grant.
            let cross_pending=(v["phase"]=="construct-from-fit-only"||graph_fit)&&v["originalObservedStateTracePlan"].is_null()&&v["actualCrossCapsuleComputationFinished"]!=true&&prior_scope.is_null()&&!ordinary_parent["prior"].is_object()&&(graph_operator::compositional_graph::available(q)||graph_operator::cross_capsule::available(q));
            let cross_turn=!portfolio_ready&&!partial_turn&&cross_pending&&(v["actualNextCrossCapsuleComputationTurn"]==true||v["actualGenericConstructionExhaustedForCrossCapsule"]==true);
            if cross_pending&&!partial_turn&&!portfolio_ready{v["actualNextCrossCapsuleComputationTurn"]=json!(!cross_turn);}
            // A fresh composition uses the general role-graph frontier;
            // a previously suspended legacy pair is still resumed exactly.
            // New graphs can contain any number of qualified component
            // calls and several computed inputs at every downstream node.
            let legacy_pair_turn=cross_turn&&v["actualCrossCapsuleComputationCursor"].is_object();
            let graph_composition_turn=cross_turn&&!legacy_pair_turn;
            let mut search=if graph_composition_turn{graph_operator::compositional_graph::resume(q,&effective_mapping,&v["corpus"],&v["fit"],&v["actualCompositionalNativeGraphCursor"],&g,c)?}else if legacy_pair_turn{graph_operator::cross_capsule::resume(q,&effective_mapping,&v["corpus"],&v["fit"],&v["actualCrossCapsuleComputationCursor"],&g,c)?}else if portfolio_ready{json!({"state":"candidate","candidate":v["actualFrozenFitPortfolioReady"].take()})}else if partial_turn{graph_operator::resume_partial_composition(&v["actualPartialGraphCompositionPlan"],&v["fit"],&v["constructionGrammar"],&v["actualPartialGraphCompositionCursor"],&g,c)?}else if relational_fit{relational_fit_selection::resume(&v["corpus"],&v["fit"],&v["child"],&g,&v["actualPreviouslyComparedComposedRelationPrograms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect(),composed_relational_fit,c)?}else if relation_algebra_fit{relation_algebra::resume(q,&effective_mapping,&v["corpus"],&v["fit"],&v["child"],&g,c)?}else if behavioral_fit{behavioral_abstraction::resume(q,&effective_mapping,&v["corpus"],&v["fit"],&v["child"],&g,c)?}else if higher_order_fit{transition_lift::resume_higher_order(q,&effective_mapping,&v["corpus"],&v["fit"],&v["child"],&g,c)?}else if inverse_fit{transition_lift::resume_inverse(q,&effective_mapping,&v["corpus"],&v["fit"],&v["child"],&g,c)?}else if transition_fit{transition_lift::resume(q,&effective_mapping,&v["corpus"],&v["fit"],&v["child"],&g,c)?}else if graph_fit{graph_operator::direct_search::resume(q,&effective_mapping,&v["corpus"],&v["fit"],&v["child"],&g,c)?}else if residual{residual_evolution::resume(selected_prior,selected_scope,&v["fit"],&v["child"],&g,c)?}else if repairing{engineering::resume_search(&v["child"],&g,c)?}else if stateful{super::state_trace_synthesis::resume(&v["child"],&v["originalObservedStateTracePlan"],&g,c)?}
                else if structured{super::structured_program_synthesis::resume(&v["child"],&v["constructionGrammar"],&v["fit"],&g,c)?}
                else{let grammar=v["constructionGrammar"].clone();let fit=v["fit"].clone();resume_acquired_fit_search(&mut v,&grammar,&fit,&g,c)?};
            if cross_turn{
                if graph_composition_turn{v["actualCompositionalNativeGraphStudy"]=search["receipt"].clone();}else{v["actualCrossCapsuleComputationStudy"]=search["receipt"].clone();}
                if search["state"]=="suspended"{if graph_composition_turn{v["actualCompositionalNativeGraphCursor"]=search["checkpoint"].clone();}else{v["actualCrossCapsuleComputationCursor"]=search["checkpoint"].clone();}return Ok(suspended(&v,search["reason"].clone()));}
                if legacy_pair_turn&&search["state"]!="candidate"{v["actualCrossCapsuleComputationCursor"]=Value::Null;v["actualNextCrossCapsuleComputationTurn"]=json!(true);return Ok(suspended(&v,Value::Null));}
                v["actualCrossCapsuleComputationFinished"]=json!(true);v["actualCrossCapsuleComputationCursor"]=Value::Null;v["actualCompositionalNativeGraphCursor"]=Value::Null;
                if search["state"]=="candidate"{
                    v["actualCrossCapsulePredecessorFitFrontier"]=json!({"phase":v["phase"],"child":v["child"],"actualOriginalFitScopeUnchanged":true,"actualCompositionalGraphAlternativeFrontier":if graph_composition_turn{search["checkpoint"].clone()}else{Value::Null}});
                    let donor=search["actualCrossCapsuleDonor"].clone();let corpus=v["corpus"].as_array_mut().ok_or("E_INTEGRITY: exact native source operator corpus")?;
                    if !corpus.iter().any(|r|r["sourceRoot"]==donor["sourceRoot"]&&r["program"]==donor["program"]){corpus.push(donor);}
                    v["corpusDigest"]=json!(sha(&v["corpus"].to_string()));
                }else if v["actualGenericConstructionExhaustedForCrossCapsule"]!=true{
                    return Ok(suspended(&v,Value::Null));
                }
            }
            if partial_turn{
                if search["state"]=="suspended"{v["actualPartialGraphCompositionCursor"]=search["checkpoint"].clone();return Ok(suspended(&v,search["reason"].clone()));}
                v["actualPartialGraphCompositionDone"]=json!(true);v["actualPartialGraphCompositionCursor"]=Value::Null;
                if search["state"]!="candidate"{v["actualPartialGraphCompositionDisposition"]=search;if v["actualGenericConstructionExhausted"]==true&&v["actualPartialGraphRemainingFrontier"].is_object(){v["child"]=v["actualPartialGraphRemainingFrontier"].take();v["phase"]=json!("construct-qualified-graph-from-fit-only");}return Ok(suspended(&v,Value::Null));}
            }
            // The prior structural repair and residual invention are
            // competing renewable fit-only strategies, not a serial search
            // with a permanent expansion ceiling. A physical suspension is
            // never evidence that the original search is exhausted. Retain
            // the exact original frontier while the alternative receives its
            // own computation, then renew whichever remains available.
            if repairing&&!ordinary_repair&&search["state"]=="suspended"{
                let baseline=&search["checkpoint"]["state"]["baseline"];
                if baseline["sourceDigest"]==prior_executable["programDigest"]&&baseline["allObservedCasesMatched"]==false{
                    if v["actualPriorResidualAttempted"]!=true{
                        v["actualPriorResidualAttempted"]=json!(true);
                        if let Some(cursor)=residual_evolution::prepare(&prior_executable,&prior_scope,&q["priorFailureLearningReceipt"],&effective_mapping,&v["constructionGrammar"],&v["fit"],baseline)?{v["actualPriorResidualFrontier"]=cursor;}
                    }
                    if v["actualPriorResidualFrontier"].is_object(){v["actualPriorStructuralFrontier"]=search["checkpoint"].clone();v["child"]=v["actualPriorResidualFrontier"].take();v["phase"]=json!("evolve-prior-executable-from-actual-computed-result");return Ok(suspended(&v,Value::Null));}
                }
            }
            if residual&&!ordinary_residual&&search["state"]=="suspended"&&v["actualPriorStructuralFrontier"].is_object(){v["actualPriorResidualFrontier"]=search["checkpoint"].clone();v["child"]=v["actualPriorStructuralFrontier"].take();v["phase"]=json!("repair-prior-executable-from-fresh-fit");return Ok(suspended(&v,Value::Null));}
            let search_reason=search["reason"].clone();
            // Competing fit-only correction strategies renew their work
            // independently. Native structural edit search must not consume
            // the entire grant before the retained computation can be
            // abstracted into a new residual mechanism (or vice versa).
            if ordinary_repair&&search["state"]=="suspended"&&search["checkpoint"]["state"]["baseline"]["allObservedCasesMatched"]==false{
                if v["actualOrdinaryResidualAttempted"]!=true{
                    v["actualOrdinaryResidualAttempted"]=json!(true);
                    if let Some(cursor)=ordinary_evolution::prepare_residual(&ordinary_parent,&effective_mapping,&v["constructionGrammar"],&v["fit"],&search["checkpoint"]["state"]["baseline"])?{v["actualOrdinaryResidualFrontier"]=cursor;}
                }
                if v["actualOrdinaryResidualFrontier"].is_object(){v["actualOrdinaryStructuralFrontier"]=search["checkpoint"].clone();v["child"]=v["actualOrdinaryResidualFrontier"].take();v["phase"]=json!("evolve-ordinary-executable-from-computed-result");return Ok(suspended(&v,Value::Null));}
            }
            if ordinary_residual&&search["state"]=="suspended"&&v["actualOrdinaryStructuralFrontier"].is_object(){v["actualOrdinaryResidualFrontier"]=search["checkpoint"].clone();v["child"]=v["actualOrdinaryStructuralFrontier"].take();v["phase"]=json!("repair-ordinary-executable-from-original-fit");return Ok(suspended(&v,Value::Null));}
            if relational_fit{
                v["actualDirectRelationalProgramFitStudy"]=search["receipt"].clone();
                if search["state"]=="exhausted"{
                    if composed_relational_fit{
                        let mut tried=v["actualPreviouslyComparedComposedRelationPrograms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
                        tried.extend(v["corpus"].as_array().into_iter().flatten().filter(|r|r["actualFrozenWholeGraphDonor"]["actualSourceCompositionBasis"].is_object()).map(|r|sha(&r["program"].to_string())));
                        v["actualPreviouslyComparedComposedRelationPrograms"]=json!(tried);
                    }
                    v["phase"]=json!(if composed_relational_fit&&v["actualRelationalDonorStudy"]["actualOriginalCompositionSearchComplete"]==true{"acquire-source-grammar"}else{"acquire-composed-relational-donors"});v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));
                }
            }
            if relation_algebra_fit{
                v["actualCrossFamilyRelationAlgebraFitStudy"]=search["receipt"].clone();v["actualRelationAlgebraAttempted"]=json!(true);
                if search["state"]=="exhausted"{let phase=v["nextSourceGrammarPhase"].as_str().filter(|p|matches!(*p,"acquire-qualified-relational-donors"|"acquire-source-grammar")).ok_or("E_INTEGRITY: exact native source grammar fallback phase")?.to_owned();
                    let next=if v["actualHigherOrderLiftAttempted"]!=true&&higher_order_lift::available(q,&effective_mapping){"construct-qualified-higher-order-lift-from-fit-only"}else if v["actualInverseLiftAttempted"]!=true&&inverse_lift::available(q,&effective_mapping){"construct-qualified-inverse-lift-from-fit-only"}else if v["actualBehavioralAbstractionAttempted"]!=true&&behavioral_abstraction::available(q,&effective_mapping){"construct-cross-family-behavioral-abstraction-from-fit-only"}else{phase.as_str()};v["phase"]=json!(next);v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));}
            }
            if behavioral_fit{
                v["actualCrossFamilyBehavioralAbstractionFitStudy"]=search["receipt"].clone();v["actualBehavioralAbstractionAttempted"]=json!(true);
                if search["state"]=="exhausted"{
                    let phase=v["nextSourceGrammarPhase"].as_str().filter(|p|matches!(*p,"acquire-qualified-relational-donors"|"acquire-source-grammar")).ok_or("E_INTEGRITY: exact native source grammar fallback phase")?.to_owned();
                    v["phase"]=json!(phase);v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));
                }
            }
            if higher_order_fit{
                v["actualCrossFamilyHigherOrderLiftFitStudy"]=search["receipt"].clone();v["actualHigherOrderLiftAttempted"]=json!(true);
                if search["state"]=="exhausted"{
                    let phase=v["nextSourceGrammarPhase"].as_str().filter(|p|matches!(*p,"acquire-qualified-relational-donors"|"acquire-source-grammar")).ok_or("E_INTEGRITY: exact native source grammar fallback phase")?.to_owned();
                    v["phase"]=json!(if v["actualInverseLiftAttempted"]!=true&&inverse_lift::available(q,&effective_mapping){"construct-qualified-inverse-lift-from-fit-only"}else if v["actualBehavioralAbstractionAttempted"]!=true&&behavioral_abstraction::available(q,&effective_mapping){"construct-cross-family-behavioral-abstraction-from-fit-only"}else{phase.as_str()});v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));
                }
                if search["state"]=="candidate"{
                    let donor=search["actualHigherOrderLiftDonor"].clone();
                    let corpus=v["corpus"].as_array_mut().ok_or("E_INTEGRITY: exact native source operator corpus")?;
                    if !corpus.iter().any(|r|r["sourceRoot"]==donor["sourceRoot"]&&r["program"]==donor["program"]){corpus.push(donor);}
                    v["corpusDigest"]=json!(sha(&v["corpus"].to_string()));
                }
            }
            if inverse_fit{
                v["actualInductiveInverseLiftFitStudy"]=search["receipt"].clone();v["actualInverseLiftAttempted"]=json!(true);
                if search["state"]=="exhausted"{
                    let phase=v["nextSourceGrammarPhase"].as_str().filter(|p|matches!(*p,"acquire-qualified-relational-donors"|"acquire-source-grammar")).ok_or("E_INTEGRITY: exact native source grammar fallback phase")?.to_owned();
                    v["phase"]=json!(if v["actualBehavioralAbstractionAttempted"]!=true&&behavioral_abstraction::available(q,&effective_mapping){"construct-cross-family-behavioral-abstraction-from-fit-only"}else{phase.as_str()});v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));
                }
                if search["state"]=="candidate"{
                    let donor=search["actualInverseLiftDonor"].clone();
                    let corpus=v["corpus"].as_array_mut().ok_or("E_INTEGRITY: exact native source operator corpus")?;
                    if !corpus.iter().any(|r|r["sourceRoot"]==donor["sourceRoot"]&&r["program"]==donor["program"]){corpus.push(donor);}
                    v["corpusDigest"]=json!(sha(&v["corpus"].to_string()));
                }
            }
            if transition_fit{
                v["actualInductiveTransitionLiftFitStudy"]=search["receipt"].clone();
                if search["state"]=="exhausted"{
                    v["phase"]=json!("construct-qualified-graph-from-fit-only");v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));
                }
                if search["state"]=="candidate"{
                    let donor=search["actualTransitionLiftDonor"].clone();
                    let corpus=v["corpus"].as_array_mut().ok_or("E_INTEGRITY: exact native source operator corpus")?;
                    if !corpus.iter().any(|r|r["sourceRoot"]==donor["sourceRoot"]&&r["program"]==donor["program"]){corpus.push(donor);}
                    v["corpusDigest"]=json!(sha(&v["corpus"].to_string()));
                }
            }
            if graph_fit&&!cross_turn{
                v["actualDirectNativeGraphFitStudy"]=search["receipt"].clone();
                if search["state"]=="exhausted"||search["state"]=="partial-composition-ready"{
                    if let Some(partials)=search["actualPartialGraphDonors"].as_array(){let corpus=v["corpus"].as_array_mut().ok_or("E_INTEGRITY: exact native source operator corpus")?;for donor in partials{if !corpus.iter().any(|r|r["sourceRoot"]==donor["sourceRoot"]&&r["program"]==donor["program"]){corpus.push(donor.clone());}else if let Some(row)=corpus.iter_mut().find(|r|r["sourceRoot"]==donor["sourceRoot"]&&r["program"]==donor["program"]){*row=donor.clone();}}}v["corpusDigest"]=json!(sha(&v["corpus"].to_string()));
                    v["actualPartialGraphRemainingFrontier"]=if search["state"]=="partial-composition-ready"{search["checkpoint"].clone()}else{Value::Null};
                    let phase=v["nextSourceGrammarPhase"].as_str().filter(|p|matches!(*p,"acquire-qualified-relational-donors"|"acquire-source-grammar")).ok_or("E_INTEGRITY: exact native source grammar fallback phase")?.to_owned();
                    let new_lift=search["state"]=="exhausted"&&v["originalObservedStateTracePlan"].is_null()&&v["constructionGrammar"].is_null();
                    let higher_order=new_lift&&v["actualHigherOrderLiftAttempted"]!=true&&higher_order_lift::available(q,&effective_mapping);
                    let new_inverse=new_lift&&v["actualInverseLiftAttempted"]!=true&&inverse_lift::available(q,&effective_mapping);
                    v["phase"]=json!(if new_lift&&v["actualRelationAlgebraAttempted"]!=true&&relation_algebra::available(q,&effective_mapping){"construct-cross-family-relation-algebra-from-fit-only"}else if higher_order{"construct-qualified-higher-order-lift-from-fit-only"}else if new_inverse{"construct-qualified-inverse-lift-from-fit-only"}else if new_lift&&v["actualBehavioralAbstractionAttempted"]!=true&&behavioral_abstraction::available(q,&effective_mapping){"construct-cross-family-behavioral-abstraction-from-fit-only"}else{phase.as_str()});v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));
                }
                if search["state"]=="candidate"{
                    let donor=search["actualGraphDonor"].clone();
                    let corpus=v["corpus"].as_array_mut().ok_or("E_INTEGRITY: exact native source operator corpus")?;
                    if !corpus.iter().any(|r|r["sourceRoot"]==donor["sourceRoot"]&&r["program"]==donor["program"]){corpus.push(donor);}
                    v["corpusDigest"]=json!(sha(&v["corpus"].to_string()));
                }
            }
            if search["state"]=="candidate"{
                let mut candidate=search["candidate"].clone();
                if !portfolio_ready&&!partial_turn&&!cross_turn&&!behavioral_fit&&!relation_algebra_fit&&!higher_order_fit&&!inverse_fit&&!transition_fit&&!graph_fit&&!relational_fit&&!structured&&!stateful&&!repairing&&!residual&&prior_scope.is_null()&&!ordinary_parent["prior"].is_object()&&v["actualFitPortfolioFreezeComplete"]!=true&&search["checkpoint"].is_object()&&(has_acquired_abstraction(&candidate,&v["actualSourceDisjointProgramAbstractionStudy"])||v["corpus"].as_array().is_some_and(|rows|rows.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>().len()>1)){
                    v["actualFrozenFitPortfolioPrimary"]=candidate.clone();v["actualFitPortfolioAlternativeSearchFrontier"]=search["checkpoint"].clone();
                    v["actualFitPortfolioFreezeBasis"]=json!({"actualOriginalFitDigest":sha(&v["fit"].to_string()),"actualAcquiredGrammarDigest":sha(&v["constructionGrammar"].to_string()),"actualPrimaryProgramDigest":candidate["programDigest"],"actualPrimaryMechanismGraphDigest":program_abstraction::mechanism_graph_identity(&candidate["program"]),"actualIndependentLabelsConsulted":false,"actualPriorSourceAbstractionIntroduced":has_acquired_abstraction(&candidate,&v["actualSourceDisjointProgramAbstractionStudy"]),"actualSourceMechanismPortfolioUsesOriginalFitOnly":true});
                    v["phase"]=json!("freeze-fit-portfolio-alternative");return Ok(suspended(&v,Value::Null));
                }
                if ordinary_repair{v["actualOrdinaryStructuralCorrection"]=ordinary_evolution::structural_candidate(&ordinary_parent,&v["fit"],&mut candidate)?;}
                else if repairing{v["actualPriorStructuralRepair"]=prior_repair::candidate(&prior_executable,&prior_scope,&v["fit"],&mut candidate)?;}
                v["actualOrdinaryCorrectionConstructed"]=json!(ordinary_repair||ordinary_residual);
                if ordinary_parent["prior"].is_object()&&v["actualOrdinaryPartialRepresentationStudy"].is_object(){
                    let selected=ordinary_partial::selected(&v["actualOrdinaryPartialRepresentationStudy"],&mut candidate,&ordinary_parent)?;
                    v["actualSelectedOrdinaryPartialRepresentations"]=selected.clone();
                    if selected.as_array().is_some_and(|a|!a.is_empty()){
                        v["actualSelectedOrdinaryPartialRepresentations"]=selected.clone();candidate["actualSelectedOrdinaryPartialRepresentations"]=selected;v["actualOrdinaryCorrectionConstructed"]=json!(true);
                    }
                }
                if residual{v["actualPriorResidualEvolution"]=candidate["actualFrozenResidualEvolution"].clone();}
                if ordinary_repair||ordinary_residual{v["actualOrdinaryCorrectionConstructed"]=json!(true);v["actualOrdinaryStructuralFrontier"]=Value::Null;v["actualOrdinaryResidualFrontier"]=Value::Null;}
                if prior_executable["programContentSha256"].as_str()==Some(sha(&candidate["program"].to_string()).as_str()){
                    return Ok(json!({"state":"competence-repeated-previous-failed-mechanism","selectedMapping":mapping,"actualEarlierFailedProgramDigest":prior_executable["programDigest"],"actualRepeatedProgramContentSha256":prior_executable["programContentSha256"],"freshIndependentAssessmentConsumed":false,"requiresNewDiscriminatingConstructionObservationsOrMechanism":true,"heldOutLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
                }
                v["actualProtectedPartialProcedureInputIdentityStudy"]=Value::Null;
                let mut contract=actual_input_contract(&candidate["program"],&effective_mapping,&v["fit"])?;
                let preserved_prior=if ordinary_parent["prior"].is_object(){&ordinary_parent["prior"]}else{selected_prior};
                if (repairing||residual||ordinary_parent["prior"].is_object())&&contract["selectedActualInputRoles"]!=preserved_prior["actualInputContract"]["selectedActualInputRoles"]{contract["actualReadRoleSubsetBeforePriorInterfacePreservation"]=contract["selectedActualInputRoles"].clone();contract["selectedActualInputRoles"]=preserved_prior["actualInputContract"]["selectedActualInputRoles"].clone();contract["omittedUnusedOriginalTableRoles"]=json!([]);contract["preserveExactPriorPublicInputRoleContract"]=json!(true);}
                let effective_fit=projected_cases(&v["fit"],&contract)?;
                let effective_eval=match projected_cases(&v["evaluation"],&contract){
                    Ok(rows)=>rows,
                    Err(error)=>return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,
                        "actualDerivedInputContract":contract,"actualFailureReason":error,"freshIndependentAssessmentSourceRequired":true,
                        "heldOutLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}))
                };
                v["actualSelectedRecoverablePredecessorMechanismMigration"]=predecessor_migration::selected(q,&candidate,&v["constructionGrammar"]);
                let original_fit_inputs=effective_fit.iter().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>();
                if effective_eval.iter().any(|r|{let h=sha(&r["input"].to_string());original_fit_inputs.contains(&h)||former_inputs.contains(&h)}){
                    return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,
                        "actualDerivedInputContract":contract,"actualFailureReason":"actual learned input interface repeats a fit input in the independent original assessment",
                        "freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
                }
                if candidate["actualFrozenWholeGraphDonor"].is_object(){
                    let identity=match graph_operator::input_identity::verify(q,&candidate,&effective_fit,&effective_eval,c){
                        Ok(proof)=>proof,
                        Err(error)if error.starts_with("E_EVIDENCE")||error.starts_with("E_SCOPE")=>return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualDerivedInputContract":contract,"actualFailureReason":error,"frozenOriginalGraphAdapterProgramDigest":candidate["programDigest"],"freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false})),
                        Err(error)=>return Err(error)
                    };
                    if identity["body"]["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true{return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualDerivedInputContract":contract,"actualProtectedGraphInputIdentityStudy":identity,"frozenOriginalGraphAdapterProgramDigest":candidate["programDigest"],"actualFailureReason":"current independent source repeats a mapped original graph computational input or does not provide distinct mapped observations","freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
                    v["actualProtectedGraphInputIdentityStudy"]=identity;
                }
                if candidate["actualFrozenPartialProcedureComposition"].is_object(){
                    let members=candidate["actualFrozenPartialProcedureComposition"]["plan"]["body"]["actualSourceDisjointMemberProcedures"].as_array().ok_or("E_INTEGRITY: frozen original conditional procedure members")?;let mut proof=Vec::new();
                    for member in members{let donor=&member["donor"];match graph_operator::input_identity::verify(q,donor,&effective_fit,&effective_eval,c){Ok(p)if p["body"]["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]==true=>proof.push(p),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Ok(_)|Err(_) =>return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualFrozenConditionalProcedureProgramDigest":candidate["programDigest"],"actualFailureReason":"original conditional procedure member lacks fresh source-disjoint mapped input proof","freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false}))}}
                    v["actualProtectedPartialProcedureInputIdentityStudy"]=seal(&json!({"actualFrozenCompositeProgramContentSha256":sha(&candidate["program"].to_string()),"actualOriginalMemberMappedInputProofs":proof,"actualIndependentOutcomeLabelsRead":false}));
                }
                if candidate["actualFrozenRelationalDonor"].is_object(){
                    let identity=match relational_donors::protected_mapped_inputs(q,&v["corpus"],&candidate,&effective_fit,&effective_eval,c){
                        Ok(proof)=>proof,
                        Err(error)if error.starts_with("E_EVIDENCE")||error.starts_with("E_SCOPE")=>return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualDerivedInputContract":contract,"actualFailureReason":error,"frozenOriginalRelationalProgramDigest":candidate["programDigest"],"freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false})),
                        Err(error)=>return Err(error)
                    };
                    if identity["body"]["actualIndependentMappedRelationInputsNovelWithinOriginalScope"]!=true{return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualDerivedInputContract":contract,"actualProtectedMappedRelationalInputIdentityStudy":identity,"frozenOriginalRelationalProgramDigest":candidate["programDigest"],"actualFailureReason":"independent original relation facts and query repeat a mapped computation input, previous source relation input, or already contain the queried outcome","freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
                    v["actualProtectedMappedRelationalInputIdentityStudy"]=identity;
                }
                // A whole portable contextual production may be selected
                // inside a larger native construction. Its actual mapped
                // inputs remain protected even without the direct selector's
                // exact standalone-program receipt.
                let selected_productions=candidate["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
                let mut portable_proofs=Vec::new();for row in v["corpus"].as_array().into_iter().flatten().filter(|r|r["actualFrozenWholeGraphDonor"]["actualCurrentContextRepresentationBinding"].is_object()){
                    let production=format!("whole-graph-{}",&sha(&row["program"].to_string())[..20]);if !selected_productions.contains(production.as_str())||candidate["actualFrozenRelationalDonor"]["sourceRoot"]==row["sourceRoot"]{continue;}
                    let component=json!({"program":row["program"]});match context_donors::protected(q,row,&component,&effective_fit,&effective_eval,c){
                        Ok(proof)if proof["body"]["actualIndependentMappedRelationInputsNovelWithinOriginalScope"]==true=>portable_proofs.push(proof),
                        Err(error)if error.starts_with("E_CANCELLED")||error.starts_with("E_INTEGRITY")=>return Err(error),
                        Ok(_)|Err(_)=>return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualDerivedInputContract":contract,"actualFailureReason":"selected contextual representation component lacks independently novel mapped original inputs","freshIndependentAssessmentSourceRequired":true,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false}))
                    }
                }v["actualProtectedContextRepresentationComponentStudies"]=json!(portable_proofs);
                let Some(call_policy)=callable_abstraction::selected(q,&v["actualFrozenOpenSourceCallableProposals"],&candidate,c)?else{return Ok(json!({"state":"competence-construction-unresolved","actualOriginalSelectedCallableClosureChanged":true,"independentEvaluationEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));};
                v["actualFrozenSelectedOpenCallablePolicy"]=call_policy;
                v["actualFrozenAlternateOpenCallablePolicy"]=Value::Null;
                if v["actualFrozenFitPortfolioAlternative"].is_object(){
                    if let Some(alternate)=callable_abstraction::selected(q,&v["actualFrozenOpenSourceCallableProposals"],&v["actualFrozenFitPortfolioAlternative"],c)?{v["actualFrozenAlternateOpenCallablePolicy"]=alternate;}else{v["actualFrozenFitPortfolioAlternative"]=Value::Null;v["actualFrozenAlternateCallableClosureUnresolved"]=json!(true);}
                }
                let layout=representation_transport::selected(q,&v["actualFrozenSourceRepresentationTransportProposals"],&candidate,&effective_fit,&effective_eval,c)?;
                if layout["actualAllSelectedTransfersIndependentlyNovel"]!=true{return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualDerivedInputContract":contract,"actualProtectedOriginalRepresentationTransferStudy":layout,"actualFailureReason":"frozen cross-representation mechanism lacks a new source-independent mapped input or reversible current layout","freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
                v["actualProtectedOriginalRepresentationTransferStudy"]=layout;
                if v["actualFrozenFitPortfolioAlternative"].is_object(){
                    let alternate=representation_transport::selected(q,&v["actualFrozenSourceRepresentationTransportProposals"],&v["actualFrozenFitPortfolioAlternative"],&effective_fit,&effective_eval,c)?;
                    if alternate["actualAllSelectedTransfersIndependentlyNovel"]!=true{
                        v["actualFrozenAlternativeRepresentationTransportProtectedInputUnresolved"]=alternate;
                        v["actualFrozenFitPortfolioAlternative"]=Value::Null;
                    }else{v["actualProtectedAlternativeRepresentationTransferStudy"]=alternate;}
                }
                let(incumbents,complete,total)=freeze_incumbent_competition(q,mapping,&effective_fit,&effective_eval,&candidate,&v["actualFrozenSourceRepresentationTransportProposals"],c)?;v["actualFrozenCompatibleIncumbentInventoryCount"]=json!(total);v["actualFrozenIncumbentInventoryComplete"]=json!(complete);v["actualFrozenAdmittedIncumbentCount"]=json!(incumbents.len());v["frozenIncumbentCompetition"]=json!(incumbents);
                v["actualIncumbentComparisons"]=json!([]);v["incumbentAt"]=json!(0);v["incumbentCompetitionCompleted"]=json!(false);v["incumbentFitReplay"]=Value::Null;
                // Local field/transition fits have not yet executed the
                // assembled whole original procedure. Reserve independent
                // evaluation until that actual source fit is replayed.
                if stateful||structured||candidate["fit"]["allObservedCasesMatched"]!=true||!callable_abstraction::names(&v["actualFrozenSelectedOpenCallablePolicy"]).is_empty()||v["actualFrozenFitPortfolioAlternative"].is_object()&&!callable_abstraction::names(&v["actualFrozenAlternateOpenCallablePolicy"]).is_empty(){
                    v["effectiveInputContract"]=contract;v["candidate"]=candidate;v["child"]=Value::Null;
                    v["wholeFitReplay"]=Value::Null;v["phase"]=json!("replay-composed-whole-original-fit");
                    reset_acquired_fit_priority(&mut v);
                }else{
                    let eval=engineering::start_evaluation(&json!({"candidate":candidate,"cases":effective_eval}))?;
                    v["effectiveInputContract"]=contract;v["fit"]=json!(effective_fit);v["evaluation"]=json!(effective_eval);
                    v["candidate"]=candidate;v["phase"]=json!("independent-source-evaluation");v["child"]=eval;v["constructionGrammar"]=Value::Null;v["compactFitPriorityCursor"]=Value::Null;v["collectionFitPriorityCursor"]=Value::Null;v["actualCrossCapsuleComputationCursor"]=Value::Null;v["actualCompositionalNativeGraphCursor"]=Value::Null;v["actualSourceShapedRepresentationGrammar"]=Value::Null;v["actualSourceShapedRepresentationFrontier"]=Value::Null;
                }
            }else if search["state"]=="suspended"{v["child"]=search["checkpoint"].clone();}
            else if ordinary_repair||ordinary_residual{
                if ordinary_repair{
                    let baseline=&search["checkpoint"]["state"]["baseline"];
                    v["actualOrdinaryStructuralCorrectionDisposition"]=json!({"state":search["state"],"actualBaselineFitReceiptDigest":sha(&baseline.to_string()),"actualSearchReceipt":search["receipt"],"independentLabelsConsulted":false});
                    if v["actualOrdinaryResidualAttempted"]!=true&&baseline["allObservedCasesMatched"]==false{v["actualOrdinaryResidualAttempted"]=json!(true);if let Some(cursor)=ordinary_evolution::prepare_residual(&ordinary_parent,&effective_mapping,&v["constructionGrammar"],&v["fit"],baseline)?{v["actualOrdinaryResidualFrontier"]=cursor;}}
                    if v["actualOrdinaryResidualFrontier"].is_object(){v["actualOrdinaryStructuralFrontier"]=Value::Null;v["child"]=v["actualOrdinaryResidualFrontier"].take();v["phase"]=json!("evolve-ordinary-executable-from-computed-result");return Ok(suspended(&v,Value::Null));}
                }else{v["actualOrdinaryResidualCorrectionDisposition"]=search["receipt"].clone();if v["actualOrdinaryStructuralFrontier"].is_object(){v["actualOrdinaryResidualFrontier"]=Value::Null;v["child"]=v["actualOrdinaryStructuralFrontier"].take();v["phase"]=json!("repair-ordinary-executable-from-original-fit");return Ok(suspended(&v,Value::Null));}}
                v["actualOrdinaryEvolutionDisposition"]=json!({"state":"ordinary-native-predecessor-correction-frontiers-unresolved-derive-alternative-from-current-fit","independentLabelsConsulted":false});
                v["child"]=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;v["phase"]=json!("construct-from-fit-only");reset_acquired_fit_priority(&mut v);
            }
            else if repairing{
                let baseline=&search["checkpoint"]["state"]["baseline"];
                if search["state"]=="already-satisfies-evidence"{return Ok(json!({"state":"competence-prior-failure-needs-discriminating-fresh-fit","selectedMapping":mapping,"actualPriorFreshFitAllMatched":true,"actualPriorFreshFitReceiptDigest":sha(&baseline.to_string()),"freshIndependentAssessmentConsumed":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
                if baseline["sourceDigest"]!=prior_executable["programDigest"]||baseline["allObservedCasesMatched"]!=false{return Ok(json!({"state":"competence-prior-structural-repair-baseline-unresolved","actualRepairSearchReceipt":search["receipt"],"freshIndependentAssessmentConsumed":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
                v["actualPriorStructuralRepairDisposition"]=json!({"state":"structural-repair-frontier-finished-derive-alternative-from-current-fit","actualNativeSearchState":search["state"],"actualBaselineFitReceiptDigest":sha(&baseline.to_string()),"independentLabelsConsulted":false});
                // An actually completed structural frontier may yield to a
                // separate prior-computation abstraction. Do not restart an
                // existing residual cursor or discard it after suspension.
                if v["actualPriorResidualAttempted"]!=true{v["actualPriorResidualAttempted"]=json!(true);if let Some(cursor)=residual_evolution::prepare(&prior_executable,&prior_scope,&q["priorFailureLearningReceipt"],&effective_mapping,&v["constructionGrammar"],&v["fit"],baseline)?{v["actualPriorResidualFrontier"]=cursor;}}
                if v["actualPriorResidualFrontier"].is_object(){v["actualPriorStructuralFrontier"]=Value::Null;v["child"]=v["actualPriorResidualFrontier"].take();v["phase"]=json!("evolve-prior-executable-from-actual-computed-result");return Ok(suspended(&v,Value::Null));}
                v["child"]=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;v["phase"]=json!("construct-from-fit-only");reset_acquired_fit_priority(&mut v);
            }
            else if residual{
                v["actualPriorResidualEvolutionDisposition"]=search["receipt"].clone();if v["actualPriorStructuralFrontier"].is_object(){v["actualPriorResidualFrontier"]=Value::Null;v["child"]=v["actualPriorStructuralFrontier"].take();v["phase"]=json!("repair-prior-executable-from-fresh-fit");return Ok(suspended(&v,Value::Null));}v["child"]=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;v["phase"]=json!("construct-from-fit-only");reset_acquired_fit_priority(&mut v);
            }
            else if stateful{
                let next=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;
                v["actualObservedTransitionConstructionUnresolved"]=search;
                v["phase"]=json!("construct-from-fit-only");v["child"]=next;
            }
            else if structured{
                // One alternate whole-structure search is allowed on the
                // same original fit partition only. No independent case has
                // been consulted, and future holdout results cannot select
                // a different candidate from this construction source.
                let next=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;
                v["actualFactorizedConstructionUnresolved"]=search;
                v["phase"]=json!("construct-from-fit-only");v["child"]=next;
            }
            else if v["actualPartialGraphCompositionPlan"].is_object()&&v["actualPartialGraphCompositionDone"]!=true{v["actualGenericConstructionExhausted"]=json!(true);v["actualPartialGraphCompositionTurn"]=json!(true);return Ok(suspended(&v,Value::Null));}
            else if v["actualPartialGraphRemainingFrontier"].is_object(){v["child"]=v["actualPartialGraphRemainingFrontier"].take();v["phase"]=json!("construct-qualified-graph-from-fit-only");return Ok(suspended(&v,Value::Null));}
            else if cross_pending&&v["actualCrossCapsuleComputationFinished"]!=true{v["actualGenericConstructionOriginalExhaustionReceipt"]=search["receipt"].clone();v["actualGenericConstructionExhaustedForCrossCapsule"]=json!(true);v["actualNextCrossCapsuleComputationTurn"]=json!(true);return Ok(suspended(&v,Value::Null));}
            else if v["actualRenewableAbstractionFrontier"].is_object(){v["actualPriorExhaustedAbstractionFitReceipt"]=search["receipt"].clone();v["phase"]=json!("acquire-source-abstractions");v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));}
            else if v["actualSourceShapedRepresentationFrontier"].is_object(){v["actualPriorExhaustedSourceShapeRepresentationFitReceipt"]=search["receipt"].clone();v["phase"]=json!("acquire-source-shaped-representations");v["child"]=Value::Null;return Ok(suspended(&v,Value::Null));}
            else{return Ok(json!({"state":"competence-construction-unresolved","selectedMapping":mapping,
                "actualSourceShapeRepresentationStudy":v["actualSourceShapeRepresentationStudy"],"constructionReceipt":search["receipt"],"actualCrossFamilyBehavioralAbstractionFitStudy":v["actualCrossFamilyBehavioralAbstractionFitStudy"],"actualCrossFamilyRelationAlgebraFitStudy":v["actualCrossFamilyRelationAlgebraFitStudy"],"actualDirectNativeGraphFitStudy":v["actualDirectNativeGraphFitStudy"],"actualDirectRelationalProgramFitStudy":v["actualDirectRelationalProgramFitStudy"],"actualFactorizedConstructionUnresolved":v["actualFactorizedConstructionUnresolved"],
                "independentEvaluationEstablished":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
            Ok(suspended(&v,search_reason))
        }
        Some("freeze-fit-portfolio-alternative")=>{
            freeze_fit_portfolio_alternative(&mut v,&effective_mapping,&g,c)?;Ok(suspended(&v,v["actualFitPortfolioAlternativeBlocker"].clone()))
        }
        Some("replay-composed-whole-original-fit")=>{
            let fit=projected_cases(&v["fit"],&v["effectiveInputContract"])?;
            let program=v["candidate"]["program"].clone();
            let observer=callable_abstraction::names(&v["actualFrozenSelectedOpenCallablePolicy"]);
            let replay=resume_whole_fit_replay(&mut v["wholeFitReplay"],&program,&fit,&g,c,&observer)?;
            if replay["state"]=="suspended"{return Ok(suspended(&v,replay["blocker"].clone()));}
            if replay["state"]!="replayed"{
                // Actual original fit contradiction can guide a different
                // construction, since protected assessment has not begun.
                if (v["candidate"]["actualFrozenCrossCapsuleComputation"].is_object()||v["candidate"]["actualFrozenCompositionalNativeGraph"].is_object())&&v["actualCrossCapsulePredecessorFitFrontier"]["actualOriginalFitScopeUnchanged"]==true{
                    let fallback=v["actualCrossCapsulePredecessorFitFrontier"].take();v["actualCrossCapsuleWholeFitContradiction"]=replay;v["wholeFitReplay"]=Value::Null;v["candidate"]=Value::Null;v["effectiveInputContract"]=Value::Null;
                    v["phase"]=fallback["phase"].clone();v["child"]=fallback["child"].clone();if fallback["actualCompositionalGraphAlternativeFrontier"].is_object(){v["actualCompositionalNativeGraphCursor"]=fallback["actualCompositionalGraphAlternativeFrontier"].clone();v["actualCrossCapsuleComputationFinished"]=json!(false);}return Ok(suspended(&v,Value::Null));
                }
                if !v["constructionGrammar"].is_object(){return Ok(json!({"state":"competence-construction-unresolved","actualWholeOriginalFitCounterexample":replay,"independentEvaluationEstablished":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
                v["actualComposedWholeFitContradiction"]=replay;v["actualPriorResidualEvolution"]=Value::Null;v["wholeFitReplay"]=Value::Null;v["candidate"]=Value::Null;v["effectiveInputContract"]=Value::Null;v["actualProtectedPartialProcedureInputIdentityStudy"]=Value::Null;
                v["child"]=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;
                v["phase"]=json!("construct-from-fit-only");reset_acquired_fit_priority(&mut v);
                return Ok(suspended(&v,Value::Null));
            }
            if !observer.is_empty(){v["actualSelectedCallableWholeFitObservation"]=replay.clone();}
            let alternate_observer=callable_abstraction::names(&v["actualFrozenAlternateOpenCallablePolicy"]);
            if v["actualFrozenFitPortfolioAlternative"].is_object()&&!alternate_observer.is_empty(){
                let alternate=v["actualFrozenFitPortfolioAlternative"]["program"].clone();
                let observed=resume_whole_fit_replay(&mut v["actualAlternateCallableFitReplay"],&alternate,&fit,&g,c,&alternate_observer)?;
                if observed["state"]=="suspended"{return Ok(suspended(&v,observed["blocker"].clone()));}
                if observed["state"]!="replayed"{v["actualFrozenAlternateCallableFitContradiction"]=observed;v["actualFrozenFitPortfolioAlternative"]=Value::Null;}
                else{v["actualAlternateCallableWholeFitObservation"]=observed;}
                v["actualAlternateCallableFitReplay"]=Value::Null;
            }
            let evaluation=projected_cases(&v["evaluation"],&v["effectiveInputContract"])?;
            v["actualComposedWholeOriginalFitReplay"]=replay;v["wholeFitReplay"]=Value::Null;v["actualCrossCapsuleComputationCursor"]=Value::Null;v["actualCompositionalNativeGraphCursor"]=Value::Null;v["actualSourceShapedRepresentationGrammar"]=Value::Null;v["actualSourceShapedRepresentationFrontier"]=Value::Null;v["fit"]=json!(fit);v["evaluation"]=json!(evaluation);
            if v["candidate"]["actualFrozenCrossCapsuleComputation"].is_object()||v["candidate"]["actualFrozenCompositionalNativeGraph"].is_object(){
                v["actualCrossCapsulePredecessorFitFrontier"]=Value::Null;v["phase"]=json!("protect-cross-capsule-source-inputs");v["actualCrossCapsuleProtectedInputCursor"]=Value::Null;v["child"]=Value::Null;
            }else{
                let eval=engineering::start_evaluation(&json!({"candidate":v["candidate"],"cases":v["evaluation"],"actualObservedOwnedEntryFunctions":callable_abstraction::names(&v["actualFrozenSelectedOpenCallablePolicy"])}))?;
                v["phase"]=json!("independent-source-evaluation");v["child"]=eval;
            }
            v["constructionGrammar"]=Value::Null;Ok(suspended(&v,Value::Null))
        }
        Some("protect-cross-capsule-source-inputs")=>{
            let graph=v["candidate"]["actualFrozenCompositionalNativeGraph"].is_object();
            let p=if graph{graph_operator::compositional_graph::protect(q,&v["candidate"],&v["fit"],&v["evaluation"],&v["actualCrossCapsuleProtectedInputCursor"],&g,c)?}else{graph_operator::cross_capsule::protect(q,&v["candidate"],&v["fit"],&v["evaluation"],&v["actualCrossCapsuleProtectedInputCursor"],&g,c)?};
            if p["state"]=="suspended"{v["actualCrossCapsuleProtectedInputCursor"]=p["checkpoint"].clone();return Ok(suspended(&v,p["blocker"].clone()));}
            let valid=if graph{graph_operator::compositional_graph::valid_protected(&v["candidate"],&p["proof"])}else{graph_operator::cross_capsule::valid_protected(&v["candidate"],&p["proof"])};
            if p["state"]!="protected"||!valid{return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,"actualFrozenCrossCapsuleSourceComputation":v["candidate"]["actualFrozenCrossCapsuleComputation"],"actualFrozenCompositionalNativeGraph":v["candidate"]["actualFrozenCompositionalNativeGraph"],"actualOriginalProtectedCrossCapsuleInputAssessment":p,"freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
            if graph{v["actualProtectedCompositionalNativeGraphInputStudy"]=p["proof"].clone();}else{v["actualProtectedCrossCapsuleInputIdentityStudy"]=p["proof"].clone();}v["actualCrossCapsuleProtectedInputCursor"]=Value::Null;
            let eval=engineering::start_evaluation(&json!({"candidate":v["candidate"],"cases":v["evaluation"],"actualObservedOwnedEntryFunctions":callable_abstraction::names(&v["actualFrozenSelectedOpenCallablePolicy"])}))?;
            v["phase"]=json!("independent-source-evaluation");v["child"]=eval;Ok(suspended(&v,Value::Null))
        }
        Some("independent-source-evaluation")=>{
            if v["candidate"]["actualFrozenCompositionalNativeGraph"].is_object()&&!graph_operator::compositional_graph::valid_protected(&v["candidate"],&v["actualProtectedCompositionalNativeGraphInputStudy"]){return Err("E_INTEGRITY: frozen original composed role graph lacks protected all-component source novelty".into());}
            if v["candidate"]["actualFrozenCrossCapsuleComputation"].is_object()&&!graph_operator::cross_capsule::valid_protected(&v["candidate"],&v["actualProtectedCrossCapsuleInputIdentityStudy"]){return Err("E_INTEGRITY: frozen original composed computation lacks protected component source novelty".into());}
            let composite=&v["actualProtectedPartialProcedureInputIdentityStudy"];if composite.is_object()&&(composite["digest"]!=sha(&composite["body"].to_string())||composite["body"]["actualFrozenCompositeProgramContentSha256"]!=sha(&v["candidate"]["program"].to_string())||composite["body"]["actualIndependentOutcomeLabelsRead"]!=false){return Err("E_INTEGRITY: frozen conditional procedure mapped source proof changed".into());}
            let protected=&v["actualProtectedGraphInputIdentityStudy"];
            if protected.is_object()&&(protected["digest"]!=sha(&protected["body"].to_string())||protected["body"]["exactFrozenAdapterProgramContentSha256"]!=sha(&v["candidate"]["program"].to_string())||protected["body"]["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true||protected["body"]["independentOutcomeLabelsRead"]!=false){return Err("E_INTEGRITY: frozen original graph input novelty receipt changed".into());}
            let relational_identity=&v["actualProtectedMappedRelationalInputIdentityStudy"];
            if relational_identity.is_object()&&(relational_identity["digest"]!=sha(&relational_identity["body"].to_string())||relational_identity["body"]["actualFrozenExecutableProgramContentSha256"]!=sha(&v["candidate"]["program"].to_string())||relational_identity["body"]["actualIndependentMappedRelationInputsNovelWithinOriginalScope"]!=true||relational_identity["body"]["independentOutcomeLabelsRead"]!=false){return Err("E_INTEGRITY: frozen original relation mapped input novelty receipt changed".into());}
            let assessed=if v["actualFrozenFitPortfolioSelectedAssessment"].is_object(){v["actualFrozenFitPortfolioSelectedAssessment"].take()}else{engineering::resume_evaluation(&v["child"],&g,c)?};
            if assessed["state"]=="suspended"{v["child"]=assessed["checkpoint"].clone();return Ok(suspended(&v,assessed["blocker"].clone()));}
            if assessed["state"]=="evaluated"&&assessed["passed"]==true{
                let proof=callable_abstraction::observe(&v["actualFrozenSelectedOpenCallablePolicy"],&v["actualSelectedCallableWholeFitObservation"],&assessed,&v["candidate"])?;
                if proof.is_object()&&proof["body"]["actualAllSelectedCallablesHaveNovelIndependentMappedInputs"]!=true{return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","actualProtectedOpenCallableInputStudy":proof,"actualIndependentWholeProgramOutcomePassed":true,"actualQualificationNotEstablishedForNovelMappedInputs":true,"freshIndependentAssessmentSourceRequired":true,"heldIdentityUsedToSelectAlternativeMechanism":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));}
                v["actualProtectedOpenCallableInputStudy"]=proof;
            }
            if v["actualFrozenFitPortfolioAlternative"].is_object()&&v["actualFrozenFitPortfolioComparisonCompleted"]!=true{
                if assessed["state"]!="evaluated"||assessed["programDigest"]!=v["actualFrozenFitPortfolioPrimary"]["programDigest"]||v["candidate"]!=v["actualFrozenFitPortfolioPrimary"]||v["actualFitPortfolioFreezeComplete"]!=true{return Err("E_INTEGRITY: original frozen primary portfolio assessment changed".into());}
                v["actualFrozenFitPortfolioPrimaryAssessment"]=assessed;v["child"]=engineering::start_evaluation(&json!({"candidate":v["actualFrozenFitPortfolioAlternative"],"cases":v["evaluation"],"actualObservedOwnedEntryFunctions":callable_abstraction::names(&v["actualFrozenAlternateOpenCallablePolicy"])}))?;
                v["phase"]=json!("independent-frozen-fit-portfolio-alternative");return Ok(suspended(&v,Value::Null));
            }
            {let candidate=v["candidate"].clone();program_abstraction::qualify(&mut v["actualSourceDisjointProgramAbstractionStudy"],&candidate,&assessed);}
            if assessed["state"]!="evaluated"||assessed["passed"]!=true{
                let (sources,inherited)=acquisition_source_lineage(&v,mapping);let construction_scope=prior_repair::construction_scope(&sources,&inherited);
                let unified_outcome=super::experience_kernel::acquired_outcome(&json!({"digest":v["candidate"]["programDigest"]}),&v["candidate"],&assessed,mapping,&sources,&inherited,&Value::Null,&v["evaluation"],&v["actualSourceDisjointProgramAbstractionStudy"],None)?;
                let failure=seal(&json!({"schema":"asterion.control.original-competence-failure/1",
                    "goalDigest":q["goalDraft"]["digest"],"originalObjective":mapping["originalObjective"],
                    "failedCandidateDigest":sha(&v["candidate"].to_string()),"actualFrozenTransitionLift":v["candidate"]["actualFrozenTransitionLift"],"actualFrozenInverseLift":v["candidate"]["actualFrozenInverseLift"],"actualFrozenHigherOrderLift":v["candidate"]["actualFrozenHigherOrderLift"],"actualFrozenBehavioralAbstraction":v["candidate"]["actualFrozenBehavioralAbstraction"],"actualFrozenRelationAlgebraInvention":v["candidate"]["actualFrozenRelationAlgebraInvention"],"actualFrozenResidualEvolution":v["candidate"]["actualFrozenResidualEvolution"],"originalAssessment":assessed,"actualProtectedGraphInputIdentityStudy":v["actualProtectedGraphInputIdentityStudy"],"actualProtectedMappedRelationalInputIdentityStudy":v["actualProtectedMappedRelationalInputIdentityStudy"],"actualProtectedContextRepresentationComponentStudies":v["actualProtectedContextRepresentationComponentStudies"],
                    "previousFitTable":mapping["fitTable"],"previousEvaluationTable":mapping["evaluationTable"],"previousFitTables":mapping_tables(mapping,false),"previousEvaluationTables":mapping_tables(mapping,true),"originalStableRoleObligation":obligation,"actualUnifiedExperienceOutcome":unified_outcome,
                    "failedExecutable":{"program":v["candidate"]["program"],"programContentSha256":sha(&v["candidate"]["program"].to_string()),"programDigest":assessed["programDigest"],"trainingRoots":v["candidate"]["trainingRoots"],"actualInputContract":v["effectiveInputContract"],"exactOriginalConstructionScope":construction_scope},
                    "originalEvaluationInputPins":v["evaluation"].as_array().unwrap().iter().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>(),
                    "externalEffectsAuthorized":false}));
                return Ok(json!({"state":"competence-independent-evaluation-failed","selectedMapping":mapping,"actualDerivedInputContract":v["effectiveInputContract"],
                    "independentAssessment":assessed,"actualInductiveTransitionLiftFitStudy":v["actualInductiveTransitionLiftFitStudy"],"actualInductiveInverseLiftFitStudy":v["actualInductiveInverseLiftFitStudy"],"actualCrossFamilyHigherOrderLiftFitStudy":v["actualCrossFamilyHigherOrderLiftFitStudy"],"actualCrossFamilyBehavioralAbstractionFitStudy":v["actualCrossFamilyBehavioralAbstractionFitStudy"],"actualCrossFamilyRelationAlgebraFitStudy":v["actualCrossFamilyRelationAlgebraFitStudy"],"failureLearningReceipt":failure,"actualUnifiedExperienceOutcome":unified_outcome,"actualFrozenFitPortfolioComparison":v["actualFrozenFitPortfolioComparison"],"actualFitPortfolioAlternativeSearchDisposition":v["actualFitPortfolioAlternativeSearchDisposition"],"actualIndependentlyComparedFitPortfolioCarrierOutcomes":v["actualIndependentlyComparedFitPortfolioCarrierOutcomes"],"actualUnifiedCausalGapBasis":v["actualUnifiedCausalGapBasis"],"actualSourceDisjointProgramAbstractionStudy":v["actualSourceDisjointProgramAbstractionStudy"],"heldOutLabelsFedBackIntoSearch":false,
                    "requiresNewIndependentEvaluationSourceBeforeAnotherCandidate":true,"externalEffectsAuthorized":false,"activationAuthorized":false}));
            }
            v["assessment"]=assessed;v["phase"]=json!(after_candidate_assessment_phase(&v));v["child"]=Value::Null;
            if prior_scope.is_object()&&prior_executable["program"].is_object()&&prior_executable["actualInputContract"]["selectedActualInputRoles"]==v["effectiveInputContract"]["selectedActualInputRoles"]{
                let mut baseline=json!({"program":prior_executable["program"],"cases":v["evaluation"]});if prior_executable["trainingRoots"].is_array(){baseline["trainingRoots"]=prior_executable["trainingRoots"].clone();}
                v["child"]=engineering::start_evaluation(&baseline)?;v["phase"]=json!("independent-prior-mechanism-comparison");
            }else if q["ordinaryFailureCurriculum"].is_object(){
                let old=&v["actualFrozenOrdinaryOriginalMechanism"];
                let roles=old["actualFrozenCurrentInputRoles"].as_array().map(|rows|rows.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>()).unwrap_or_else(||old["inputRoles"].as_array().into_iter().flatten().filter_map(|r|r["logicalRole"].as_str()).collect::<BTreeSet<_>>());
                let compatible=!roles.is_empty()&&v["evaluation"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|r["input"].as_object().is_some_and(|m|m.keys().map(String::as_str).collect::<BTreeSet<_>>()==roles)));
                if old["program"].is_object()&&old["actualFrozenBeforeIndependentOutcomeEvaluation"]==true&&compatible{
                    let baseline=json!({"program":old["program"],"trainingRoots":old["trainingRoots"],"cases":v["evaluation"],"actualPriorOnlyUnsupportedComparison":{"programDigest":old["programDigest"],"priorFailureWitnessDigest":old["actualPriorOrdinaryFailureWitnessDigest"],"curriculumDigest":old["actualPriorOrdinaryCurriculumDigest"],"evaluatorRevision":v["assessment"]["evaluatorRevision"]}});
                    v["child"]=engineering::start_evaluation(&baseline)?;v["phase"]=json!("independent-ordinary-prior-mechanism-comparison");
                }else{v["actualOrdinaryPriorMechanismComparison"]=json!({"state":"ordinary-prior-executable-or-exact-role-correspondence-unresolved","actualFreshIndependentCandidatePassed":true,"demonstratedFreshDifferentialImprovement":false,"actualOriginalOrdinaryOutcomeWasNotHeldQualification":true,"priorActiveCompetenceReplacementAuthorized":false,"activationAuthorized":false});if v["actualOrdinaryCorrectionConstructed"]==true{return Ok(json!({"state":"competence-ordinary-correction-independent-prior-comparison-unresolved","actualIndependentCandidateAssessment":v["assessment"],"actualOrdinaryPriorMechanismComparison":v["actualOrdinaryPriorMechanismComparison"],"actualNewCompetenceRetentionRecommended":false,"requiresFreshIndependentComparison":true,"externalEffectsAuthorized":false,"activationAuthorized":false}));}}
            }
            Ok(suspended(&v,Value::Null))
        }
        Some("independent-frozen-fit-portfolio-alternative")=>{
            let actual=engineering::resume_evaluation(&v["child"],&g,c)?;if actual["state"]=="suspended"{v["child"]=actual["checkpoint"].clone();return Ok(suspended(&v,actual["blocker"].clone()));}
            let primary=v["actualFrozenFitPortfolioPrimary"].clone();let alternative=v["actualFrozenFitPortfolioAlternative"].clone();let first=v["actualFrozenFitPortfolioPrimaryAssessment"].clone();
            if actual["state"]!="evaluated"||first["state"]!="evaluated"||actual["programDigest"]!=alternative["programDigest"]||first["programDigest"]!=primary["programDigest"]||first["evidenceDigest"]!=actual["evidenceDigest"]||program_abstraction::mechanism_graph_identity(&primary["program"])==program_abstraction::mechanism_graph_identity(&alternative["program"]){return Err("E_INTEGRITY: frozen independent original mechanism portfolio changed".into());}
            if actual["passed"]==true{
                let proof=callable_abstraction::observe(&v["actualFrozenAlternateOpenCallablePolicy"],&v["actualAlternateCallableWholeFitObservation"],&actual,&alternative)?;
                if proof.is_object()&&proof["body"]["actualAllSelectedCallablesHaveNovelIndependentMappedInputs"]!=true{return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","actualProtectedAlternateOpenCallableInputStudy":proof,"actualIndependentAlternateWholeOutcomePassed":true,"freshIndependentAssessmentSourceRequired":true,"heldIdentityUsedToSelectAlternativeMechanism":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));}
                v["actualProtectedAlternateOpenCallableInputStudy"]=proof;
            }
            let first_pass=first["passed"]==true;let alternate_pass=actual["passed"]==true;let measured=first_pass&&alternate_pass&&first["receipt"]["nativeStepsTotal"].as_u64().zip(actual["receipt"]["nativeStepsTotal"].as_u64()).is_some_and(|(a,b)|b<a)&&independent_native_work(&first).zip(independent_native_work(&actual)).is_some_and(|(a,b)|b<a);
            let take_alternate=alternate_pass&&(!first_pass||measured);let (winner,winner_assessment,other,other_assessment)=if take_alternate{(&alternative,&actual,&primary,&first)}else{(&primary,&first,&alternative,&actual)};
            let (sources,inherited)=acquisition_source_lineage(&v,mapping);let mut other_study=v["actualSourceDisjointProgramAbstractionStudy"].clone();program_abstraction::qualify(&mut other_study,other,other_assessment);
            let other_outcome=super::experience_kernel::acquired_outcome(&json!({"digest":other["programDigest"]}),other,other_assessment,mapping,&sources,&inherited,&Value::Null,&v["evaluation"],&other_study,None)?;
            v["actualIndependentlyComparedFitPortfolioCarrierOutcomes"]=json!([other_outcome]);
            v["actualFrozenFitPortfolioComparison"]=seal(&json!({"schema":"asterion.control.independently-compared-frozen-native-fit-portfolio/1","actualOriginalFitFreezeBasis":v["actualFitPortfolioFreezeBasis"],"actualOriginalAlternateFreezeDisposition":v["actualFitPortfolioAlternativeSearchDisposition"],"actualExactSameFreshIndependentEvidenceDigest":actual["evidenceDigest"],"actualPrimaryProgramDigest":primary["programDigest"],"actualAlternativeProgramDigest":alternative["programDigest"],"actualPrimaryIndependentResultDigest":first["resultDigest"],"actualAlternativeIndependentResultDigest":actual["resultDigest"],"actualPrimaryIndependentPassed":first_pass,"actualAlternativeIndependentPassed":alternate_pass,"actualSelectedProgramDigest":winner["programDigest"],"actualSelectedIndependentResultDigest":winner_assessment["resultDigest"],"actualAlternativeStrictMeasuredNativeBenefit":measured,"actualPrimaryNativeWork":independent_native_work(&first),"actualAlternativeNativeWork":independent_native_work(&actual),"actualSameExternalInputRoleContract":true,"allAlternativesFrozenBeforeIndependentOutcomes":true,"independentOutcomeLabelsFedBackIntoConstruction":false,"standaloneAbstractionCausalAttributionEstablished":false,"priorActiveCompetenceReplacementAuthorized":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));
            if take_alternate{v["actualProtectedOriginalRepresentationTransferStudy"]=v["actualProtectedAlternativeRepresentationTransferStudy"].clone();
                v["actualFrozenSelectedOpenCallablePolicy"]=v["actualFrozenAlternateOpenCallablePolicy"].clone();
                v["actualSelectedCallableWholeFitObservation"]=v["actualAlternateCallableWholeFitObservation"].clone();
                v["actualProtectedOpenCallableInputStudy"]=v["actualProtectedAlternateOpenCallableInputStudy"].clone();
            }
            v["candidate"]=winner.clone();v["actualFrozenFitPortfolioSelectedAssessment"]=winner_assessment.clone();v["actualFrozenFitPortfolioComparisonCompleted"]=json!(true);v["actualFrozenFitPortfolioPrimary"]=Value::Null;v["actualFrozenFitPortfolioPrimaryAssessment"]=Value::Null;v["actualFrozenFitPortfolioAlternative"]=Value::Null;v["child"]=Value::Null;
            if let Some(rows)=v["frozenIncumbentCompetition"].as_array_mut(){for row in rows{row["identicalCandidateProgramContent"]=json!(row["programDigest"]==winner["programDigest"]);}}
            v["phase"]=json!("independent-source-evaluation");Ok(suspended(&v,Value::Null))
        }
        Some("independent-ordinary-prior-mechanism-comparison")=>{
            let baseline=engineering::resume_evaluation(&v["child"],&g,c)?;
            if baseline["state"]=="suspended"{v["child"]=baseline["checkpoint"].clone();return Ok(suspended(&v,baseline["blocker"].clone()));}
            let old=&v["actualFrozenOrdinaryOriginalMechanism"];
            if old["actualFrozenBeforeIndependentOutcomeEvaluation"]!=true||old["actualPriorOrdinaryCurriculumDigest"]!=q["ordinaryFailureCurriculum"]["digest"]||baseline["state"]!="evaluated"||baseline["programDigest"]!=old["programDigest"]||baseline["evidenceDigest"]!=v["assessment"]["evidenceDigest"]||v["assessment"]["passed"]!=true{return Err("E_INTEGRITY: independent ordinary prior mechanism comparison changed".into());}
            let failed=baseline["failedObservations"].as_array().map(Vec::len).unwrap_or(0);
            let unsupported=baseline["results"].as_array().into_iter().flatten().filter(|r|r["actualPriorNativeComputationUnsupported"]==true).count();
            let policy=&baseline["actualPriorOnlyUnsupportedComparison"];
            if unsupported>failed||unsupported>0&&(policy["programDigest"]!=old["programDigest"]||policy["priorFailureWitnessDigest"]!=old["actualPriorOrdinaryFailureWitnessDigest"]||policy["curriculumDigest"]!=old["actualPriorOrdinaryCurriculumDigest"]||policy["evaluatorRevision"]!=v["assessment"]["evaluatorRevision"]||baseline["actualPriorUnsupportedOriginalObservationCount"]!=json!(unsupported)){return Err("E_INTEGRITY: exact prior computation inability comparison changed".into());}
            let comparable_failures=failed-unsupported;
            let wrong_results=baseline["results"].as_array().into_iter().flatten().filter(|r|r["passed"]==false&&r.get("actual").is_some()).count();
            let comparison=json!({"state":"ordinary-prior-mechanism-fresh-differential-evaluated","actualPriorOrdinaryFailureWitnessDigest":old["actualPriorOrdinaryFailureWitnessDigest"],"actualPriorCurriculumDigest":old["actualPriorOrdinaryCurriculumDigest"],"priorProgramDigest":baseline["programDigest"],"candidateProgramDigest":v["assessment"]["programDigest"],"freshSharedIndependentEvidenceDigest":baseline["evidenceDigest"],"baselineActualResultDigest":baseline["resultDigest"],"candidateActualResultDigest":v["assessment"]["resultDigest"],"actualPriorFailureCasesOnFreshAssessment":failed,"actualCorrectedFreshCases":comparable_failures,"actualPriorComparableWrongResultCases":wrong_results,"actualPriorUnsupportedNativeComputationCases":unsupported,"actualNewWholeCarrierExecutableWherePriorUnavailable":unsupported,"actualUnsupportedPriorNotSemanticWrongResultOrSupremacy":true,"candidatePassedAllFreshCases":true,"demonstratedFreshDifferentialImprovement":comparable_failures>0,"actualFreshExecutionCompetenceExtensionEstablished":unsupported>0,"actualOriginalOrdinaryOutcomeWasNotHeldQualification":true,"actualPriorOrdinaryErrorUsedOnlyInConstruction":true,"priorActiveCompetenceReplacementAuthorized":false,"activationAuthorized":false});
            v["actualOrdinaryPriorMechanismComparison"]=comparison.clone();v["freshDifferentialPriorMechanismAssessment"]=comparison;
            if v["actualOrdinaryCorrectionConstructed"]==true&&failed==0{return Ok(json!({"state":"competence-ordinary-correction-no-new-independent-improvement","actualOrdinaryStructuralCorrection":v["actualOrdinaryStructuralCorrection"],"actualFrozenResidualCorrection":v["actualPriorResidualEvolution"],"actualFreshDifferentialPriorMechanismAssessment":v["freshDifferentialPriorMechanismAssessment"],"actualPreviousCompetencePreserved":true,"actualNewCompetenceRetentionRecommended":false,"independentLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
            v["child"]=Value::Null;v["phase"]=json!(after_candidate_assessment_phase(&v));Ok(suspended(&v,Value::Null))
        }
        Some("independent-prior-mechanism-comparison")=>{
            let baseline=engineering::resume_evaluation(&v["child"],&g,c)?;
            if baseline["state"]=="suspended"{v["child"]=baseline["checkpoint"].clone();return Ok(suspended(&v,baseline["blocker"].clone()));}
            if baseline["state"]!="evaluated"||baseline["programDigest"]!=prior_executable["programDigest"]||baseline["evidenceDigest"]!=v["assessment"]["evidenceDigest"]{return Err("E_INTEGRITY: actual fresh prior mechanism comparison changed".into());}
            let failures=baseline["failedObservations"].as_array().map(Vec::len).unwrap_or(0);
            v["freshDifferentialPriorMechanismAssessment"]=json!({"priorProgramDigest":baseline["programDigest"],"candidateProgramDigest":v["assessment"]["programDigest"],"freshSharedIndependentEvidenceDigest":baseline["evidenceDigest"],"baselineActualResultDigest":baseline["resultDigest"],"candidateActualResultDigest":v["assessment"]["resultDigest"],"actualPriorFailureCasesOnFreshAssessment":failures,"actualCorrectedFreshCases":failures,"candidatePassedAllFreshCases":true,"demonstratedFreshDifferentialImprovement":failures>0,"historicalHeldOutLabelsReused":false,"activationAuthorized":false});
            // The new correction is an evolution only if its predecessor
            // is actually less capable on the exact fresh independent source.
            // A passing, redundant successor must not become a retained upgrade.
            if v["actualPriorResidualEvolution"].is_object()&&failures==0{return Ok(json!({"state":"competence-residual-evolution-no-new-independent-improvement","actualFrozenCorrectiveEvolution":v["actualPriorResidualEvolution"],"actualFreshDifferentialPriorMechanismAssessment":v["freshDifferentialPriorMechanismAssessment"],"actualPreviousCompetencePreserved":true,"actualNewCompetenceRetentionRecommended":false,"independentLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
            v["child"]=Value::Null;v["phase"]=json!(after_candidate_assessment_phase(&v));Ok(suspended(&v,Value::Null))
        }
        Some("compare-incumbent-original-fit")=>{
            let at=v["incumbentAt"].as_u64().unwrap_or(0)as usize;
            let competitors=v["frozenIncumbentCompetition"].as_array().ok_or("E_INTEGRITY: original frozen incumbent competition")?;
            let Some(old)=competitors.get(at).cloned()else{
                v["incumbentCompetitionCompleted"]=json!(true);v["actualIndependentIncumbentCompetition"]=incumbent_decision(&v);
                v["frozenIncumbentCompetition"]=Value::Null;v["phase"]=json!(next_portable_phase(&v));return Ok(suspended(&v,Value::Null));
            };
            let fit=v["fit"].as_array().ok_or("E_INTEGRITY: exact current original fit observations")?.clone();
            let program=reopen_incumbent_program(q,&old)?;let replay=resume_whole_fit_replay(&mut v["incumbentFitReplay"],&program,&fit,&g,c,&BTreeSet::new())?;
            if replay["state"]=="suspended"{return Ok(suspended(&v,replay["blocker"].clone()));}
            if replay["state"]!="replayed"{
                v["actualIncumbentComparisons"].as_array_mut().unwrap().push(json!({"retainedCapsuleDigest":old["retainedCapsuleDigest"],"retainedSkillName":old["retainedSkillName"],
                    "actualFrozenInputCorrespondence":old["actualFrozenInputCorrespondence"],"exactSameExternalRoleContract":old["exactSameExternalRoleContract"],"actualHistoricalCompetenceCoverage":old["actualHistoricalCompetenceCoverage"],
                    "actualOriginalFitAllMatched":false,"actualOriginalFitContradiction":replay,"freshIndependentAssessmentConsumedForIncumbent":false}));
                advance_incumbent(&mut v);return Ok(suspended(&v,Value::Null));
            }
            v["incumbentFitReceipt"]=replay;v["incumbentFitReplay"]=Value::Null;
            v["child"]=engineering::start_evaluation(&json!({"program":program,"trainingRoots":old["trainingRoots"],"cases":v["evaluation"]}))?;
            v["phase"]=json!("compare-incumbent-independent-source");Ok(suspended(&v,Value::Null))
        }
        Some("compare-incumbent-independent-source")=>{
            let at=v["incumbentAt"].as_u64().unwrap_or(0)as usize;
            let old=v["frozenIncumbentCompetition"].as_array().and_then(|a|a.get(at)).ok_or("E_INTEGRITY: original frozen incumbent competition")?.clone();
            let assessed=engineering::resume_evaluation(&v["child"],&g,c)?;
            if assessed["state"]=="suspended"{return Ok({v["child"]=assessed["checkpoint"].clone();suspended(&v,assessed["blocker"].clone())});}
            if assessed["state"]!="evaluated"||assessed["programDigest"]!=old["programDigest"]||assessed["evidenceDigest"]!=v["assessment"]["evidenceDigest"]{return Err("E_INTEGRITY: exact original same fresh incumbent assessment changed".into());}
            let fail=assessed["failedObservations"].as_array().map(Vec::len).unwrap_or(0);
            let(source_rows,_)=acquisition_source_lineage(&v,mapping);
            let mut construction_pins=old["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();construction_pins.extend(mapping_tables(mapping,false).into_iter().flat_map(witness_pins));
            let exact_cases=super::experience_kernel::executable_case_identity::assessed_cases(&assessed,&v["evaluation"],&source_rows,mapping,&construction_pins)?;
            let comparison=json!({"retainedCapsuleDigest":old["retainedCapsuleDigest"],"retainedSkillName":old["retainedSkillName"],
                "retainedStageProgramDigest":old["retainedStageProgramDigest"],"actualComparedProgramDigest":assessed["programDigest"],"actualFrozenInputCorrespondence":old["actualFrozenInputCorrespondence"],
                "actualFrozenOutputCorrespondence":old["actualFrozenOutputCorrespondence"],"actualFrozenRepresentationTransport":old["actualFrozenRepresentationTransport"],"actualProtectedRepresentationTransportInputProof":old["actualProtectedRepresentationTransportInputProof"],"actualCrossRepresentationComparisonNotReplacementAuthority":old["actualCrossRepresentationComparisonNotReplacementAuthority"],"exactSameExternalRoleContract":old["exactSameExternalRoleContract"],"comparableDirectNativeProgram":old["comparableDirectNativeProgram"],"actualHistoricalCompetenceCoverage":old["actualHistoricalCompetenceCoverage"],
                "identicalCandidateProgramContent":old["identicalCandidateProgramContent"],"actualOriginalFitAllMatched":true,"actualOriginalFitReplay":v["incumbentFitReceipt"],
                "actualIndependentAssessmentPassed":assessed["passed"],"actualIndependentExecutableCaseStudy":exact_cases,"actualIncumbentComparisonConstructionContentPins":construction_pins,"actualIndependentFailureCount":fail,"actualIndependentResultDigest":assessed["resultDigest"],
                "actualIndependentEvidenceDigest":assessed["evidenceDigest"],"actualIndependentNativeSteps":assessed["receipt"]["nativeStepsTotal"],"actualIndependentNativeWork":independent_native_work(&assessed),"freshIndependentAssessmentConsumedForIncumbent":true,
                "candidatePassedAllFreshOriginalCases":true,"activationAuthorized":false});
            v["actualIncumbentComparisons"].as_array_mut().unwrap().push(comparison);
            v["incumbentFitReceipt"]=Value::Null;advance_incumbent(&mut v);Ok(suspended(&v,Value::Null))
        }
        Some("prepare-local-transition-transfer")=>{
            let Some(study)=local_transition_study(q,&v,c)?else{
                v["localTransitionQualificationDisposition"]=json!({"state":"independent-original-transition-evidence-insufficient","wholeSequenceQualificationPreserved":true});
                v["phase"]=json!("portable-skill-construction");return Ok(suspended(&v,Value::Null));
            };
            let assessment=engineering::start_evaluation(&json!({"candidate":study["candidate"],"cases":study["evaluation"]}))?;
            v["localTransitionStudy"]=study;v["child"]=assessment;v["phase"]=json!("independent-local-transition-evaluation");
            Ok(suspended(&v,Value::Null))
        }
        Some("independent-local-transition-evaluation")=>{
            let evaluated=engineering::resume_evaluation(&v["child"],&g,c)?;
            if evaluated["state"]=="suspended"{v["child"]=evaluated["checkpoint"].clone();return Ok(suspended(&v,evaluated["blocker"].clone()));}
            if evaluated["state"]!="evaluated"||evaluated["passed"]!=true{
                // Independent transition labels cannot tune the frozen local
                // procedure. The separately qualified whole goal is retained.
                v["localTransitionQualificationDisposition"]=json!({"state":"independent-local-transition-assessment-failed","assessment":evaluated,"wholeSequenceQualificationPreserved":true});
                v["localTransitionStudy"]=Value::Null;v["child"]=Value::Null;v["phase"]=json!("portable-skill-construction");return Ok(suspended(&v,Value::Null));
            }
            let rows=v["localTransitionStudy"]["evaluation"].as_array().ok_or("E_INTEGRITY: original independent local transition rows")?;
            let outputs=rows.iter().map(|r|json!({"state":r["output"]})).collect::<Vec<_>>();
            let (Ok(input_shape),Ok(output_shape))=(native_skill::shape(&rows.iter().map(|r|&r["input"]).collect::<Vec<_>>()),native_skill::shape(&outputs.iter().collect::<Vec<_>>()))else{
                v["localTransitionQualificationDisposition"]=json!({"state":"independent-local-transition-port-shape-unresolved","wholeSequenceQualificationPreserved":true});
                v["localTransitionStudy"]=Value::Null;v["child"]=Value::Null;v["phase"]=json!("portable-skill-construction");return Ok(suspended(&v,Value::Null));
            };
            v["localTransitionStudy"]["independentObservedInputShape"]=input_shape;v["localTransitionStudy"]["independentObservedOutputShape"]=output_shape;
            v["localTransitionStudy"]["independentAssessment"]=evaluated;v["localTransitionStudy"]["evaluation"]=Value::Null;
            v["child"]=Value::Null;v["phase"]=json!("portable-local-transition-skill");Ok(suspended(&v,Value::Null))
        }
        Some("portable-local-transition-skill")=>{
            let study=&v["localTransitionStudy"];let mut program=study["candidate"]["program"].clone();let body=program["body"].take();
            program["body"]=json!({"op":"record","fields":{"state":body}});
            let examples=study["fit"].as_array().ok_or("E_INTEGRITY: original actual local transition fit observations")?.iter().map(|row|{
                let output=json!({"state":row["output"]});
                json!({"input":row["input"],"expected":output,"actual":output,"matched":true,"evidenceKind":"source-executable-prediction-replay","sourceRowId":row["id"]})
            }).collect::<Vec<_>>();
            let source=format!("acquired-original-local-transition:{scope}");let objective=format!("Apply one independently observed state transition: {}",st(mapping,"originalObjective")?);
            let (sources,pins)=acquisition_source_lineage(&v,mapping);
            let source_candidate=json!({"originalEvidenceSources":sources,"originalSourceContentPins":pins,"complete":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,
              "sourceRoot":source,"originalObjective":objective,"program":program,"prospectiveEvaluation":examples,"sourceExamplesAreExecutablePredictions":true});
            match native_skill::create(&json!({"name":format!("local-transition-{}",&scope[..16]),"objective":objective,"sourceRoot":source,"candidates":[source_candidate],"grant":g}),c){
                Ok(created)if created["state"]=="native-computation-skill-created"=>{
                    let memory=g["memoryBytes"].as_u64().unwrap_or(64<<20);
                    let local_capsule=match native_skill::expand_independently_observed_goal_interface(&created["capsule"],&study["independentAssessment"],"state",memory).and_then(|qualified|native_skill::with_observed_transition_interface(&qualified,&study["originalObservedAlignmentDigest"],&study["independentAssessment"])){
                        Ok(qualified)=>qualified,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{
                            v["localTransitionQualificationDisposition"]=json!({"state":"portable-local-transition-interface-unresolved","actualIndependentLocalProgramPassed":true,"actualOriginalInterfaceProofBlocker":e,"wholeSequenceQualificationPreserved":true});
                            v["localTransitionStudy"]=Value::Null;v["phase"]=json!("portable-skill-construction");return Ok(suspended(&v,Value::Null));
                        }
                    };
                    let local_stage=&local_capsule["body"]["stages"][0];
                    let identical=q["skills"].as_object().into_iter().flatten().filter(|(name,_)|name.starts_with("project:")||name.starts_with("transient-study:")).find_map(|(_,cap)|{
                        let [stage]=cap["body"]["stages"].as_array()?.as_slice()else{return None;};
                        if cap["body"]["links"].as_array().is_some_and(Vec::is_empty)&&stage["program"]==local_stage["program"]&&stage["inputShape"]==local_stage["inputShape"]&&stage["outputShape"]==local_stage["outputShape"]&&(!local_capsule["body"]["originalObservedTransitionInterface"].is_object()||cap["body"]["originalObservedTransitionInterface"].is_object()){cap["digest"].as_str()}else{None}
                    });
                    if let Some(existing)=identical{
                        v["localTransitionQualificationDisposition"]=json!({"state":"existing-identical-local-transition-mechanism","existingCapsuleDigest":existing,
                            "actualRecentIndependentLocalAssessmentResultDigest":study["independentAssessment"]["resultDigest"],"actualSameExecutableAndPortContract":true,
                            "historicalIncumbentSourceDisjointTransferClaimed":false,"newDuplicateExecutableNotRetained":true,"wholeSequenceQualificationPreserved":true});
                    }else{v["actualIndependentlyQualifiedTransitionCompetence"]=json!({"state":"acquired-source-derived-workflow-competence","capsule":local_capsule,"constructionCandidate":study["candidate"],
                        "selectedMapping":mapping,"actualDerivedInputContract":study["actualInputContract"],"independentAssessment":study["independentAssessment"],
                        "originalObservedAlignmentDigest":study["originalObservedAlignmentDigest"],"actualOriginalDistinctFitTransitionCount":study["originalDistinctTransitionFitCount"],
                        "actualOriginalDistinctAssessmentTransitionCount":study["originalDistinctTransitionAssessmentCount"],"actualFreshLocalTransitionAssessmentCount":study["freshLocalAssessmentCount"],
                        "actualPortableLocalTransitionFitReplayCount":examples.len(),"singleStateTransitionCompetence":true,"wholeSequenceCompetenceNotDuplicated":true,
                        "sourceDisjointEvaluationPassed":true,"historicalEvaluationLabelsFedIntoConstruction":false,"requiresHostOriginalSourceAuthenticationBeforeRetention":true,
                        "activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});}
                },
                Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
                _=>v["localTransitionQualificationDisposition"]=json!({"state":"portable-local-transition-interface-unresolved","wholeSequenceQualificationPreserved":true})
            }
            v["localTransitionStudy"]=Value::Null;v["phase"]=json!("portable-skill-construction");Ok(suspended(&v,Value::Null))
        }
        Some("historical-original-regression")=>{
            let replay=historical_regression::resume(&mut v,q,&g,c)?;
            if replay["state"]=="suspended"{return Ok(suspended(&v,replay["blocker"].clone()));}
            v["actualHistoricalRegressionReceipt"]=replay;v["phase"]=json!("portable-skill-construction");Ok(suspended(&v,Value::Null))
        }
        Some("portable-skill-construction")=>{
            let role=st(mapping,"fieldRole")?;
            let mut program=v["candidate"]["program"].clone();
            let body=program["body"].take();
            program["body"]=json!({"op":"record","fields":{(role):body}});
            let examples=v["fit"].as_array().unwrap().iter().map(|r|{
                let output=json!({(role):r["output"]});
                json!({"input":r["input"],"expected":output,"actual":output,"matched":true,
                    "sourceRowId":r["id"],"evidenceKind":"source-executable-prediction-replay"})
            }).collect::<Vec<_>>();
            let source=format!("acquired-workflow-competence:{scope}");
            let (original_sources,inherited)=acquisition_source_lineage(&v,mapping);
            let outcome_sources=original_sources.clone();
            let candidate=json!({"originalEvidenceSources":original_sources,"originalSourceContentPins":inherited,"complete":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"sourceRoot":source,
                "originalObjective":mapping["originalObjective"],"program":program,"prospectiveEvaluation":examples,
                "sourceExamplesAreExecutablePredictions":true});
            let capsule=if v["actualFrozenPortableCapsule"].is_object(){native_skill::validate_capsule(&v["actualFrozenPortableCapsule"])?;v["actualFrozenPortableCapsule"].clone()}else{
            let created=native_skill::create(&json!({"name":format!("workflow-role-{}",&scope[..16]),"objective":mapping["originalObjective"],
                "sourceRoot":source,"candidates":[candidate],"grant":g}),c)?;
            if created["state"]!="native-computation-skill-created"{return Err("E_EVIDENCE: acquired source did not establish a portable typed skill".into());}
            let memory=g["memoryBytes"].as_u64().unwrap_or(64<<20);
            let capsule=match native_skill::expand_independently_observed_goal_interface(&created["capsule"],&v["assessment"],role,memory){
                Ok(qualified)=>qualified,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE: native skill requires at least ")=>{let minimum=e.strip_prefix("E_RESOURCE: native skill requires at least ").and_then(|v|v.split_whitespace().next()).and_then(|v|v.parse::<u64>().ok()).unwrap_or(memory.saturating_add(1));return Ok(suspended(&v,json!({"kind":"memory","minimumMemoryBytes":minimum,"detail":e})));},
                Err(e)=>return Ok(json!({"state":"source-derived-workflow-portable-interface-unresolved","selectedMapping":mapping,"constructionCandidate":v["candidate"],"independentAssessment":v["assessment"],"actualOriginalIndependentNativeProgramPassed":true,"actualPortableInterfaceQualified":false,"actualOriginalInterfaceProofBlocker":e,"sourceDisjointEvaluationPassed":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
            };let manifest=program_abstraction::qualified_manifest(&capsule["body"]["stages"][0],&capsule["body"],&v["actualSourceDisjointProgramAbstractionStudy"],&v["candidate"],&v["assessment"])?;
            if manifest.is_object(){match native_skill::attach_qualified_abstraction_manifest(&capsule,&manifest,memory){Ok(cap)=>cap,Err(e)if e.starts_with("E_RESOURCE: native skill requires at least ")=>{let minimum=e.strip_prefix("E_RESOURCE: native skill requires at least ").and_then(|v|v.split_whitespace().next()).and_then(|v|v.parse::<u64>().ok()).unwrap_or(memory.saturating_add(1));return Ok(suspended(&v,json!({"kind":"memory","minimumMemoryBytes":minimum,"detail":e})));},Err(e)=>return Err(e)}}else{capsule}};
            let capsule=if v["candidate"]["actualFrozenBehavioralAbstraction"].is_object()&&capsule["body"]["stages"][0]["actualQualifiedBehavioralOperatorManifest"].is_null(){
                let manifest=behavioral_abstraction::manifest(&capsule["body"]["stages"][0],&v["candidate"],&v["assessment"])?;
                let memory=g["memoryBytes"].as_u64().unwrap_or(64<<20);
                match native_skill::attach_qualified_behavioral_operator(&capsule,&manifest,memory){
                    Ok(qualified)=>qualified,Err(e)if e.starts_with("E_RESOURCE: native skill requires at least ")=>{let minimum=e.strip_prefix("E_RESOURCE: native skill requires at least ").and_then(|v|v.split_whitespace().next()).and_then(|v|v.parse::<u64>().ok()).unwrap_or(memory.saturating_add(1));return Ok(suspended(&v,json!({"kind":"memory","minimumMemoryBytes":minimum,"detail":e})));},Err(e)=>return Err(e)
                }
            }else{capsule};
            let (competition,exact_cases)=portable_incumbent_decision(&v,q,&capsule,&outcome_sources,&inherited)?;
            if competition["actualHistoricalReplacementDeferred"]==true&&v["actualHistoricalRegressionReceipt"].is_null()&&competition["actualFreshScopedImprovementCandidate"].is_string(){
                v["actualHistoricalRegressionTarget"]=competition["actualFreshScopedImprovementCandidate"].clone();
                v["actualFrozenPortableCapsule"]=capsule;v["phase"]=json!("historical-original-regression");return Ok(suspended(&v,Value::Null));
            }
            let unified_outcome=super::experience_kernel::acquired_outcome(&capsule,&v["candidate"],&v["assessment"],mapping,&outcome_sources,&inherited,&competition,&v["evaluation"],&v["actualSourceDisjointProgramAbstractionStudy"],Some(&exact_cases))?;
            let acquired_concept_bridge=relational_donors::acquired_concept_bridge(&v,&unified_outcome,&outcome_sources);
            let behavioral_used=v["candidate"]["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)
                .chain(v["candidate"]["actualFieldFitConstructionReceipts"].as_array().into_iter().flatten().filter(|r|r["actualOriginalFieldFitMatched"]==true).flat_map(|r|r["actualSourceProductionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)))
                .chain(v["candidate"]["actualTransitionSourceCandidate"]["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
            let actual_behavioral_productions=v["actualRetainedBehavioralOperatorStudy"]["actualRetainedAnonymousExecutableProductions"].as_array().into_iter().flatten().filter(|r|r["actualReusableBehavioralProductionDigest"].as_str().is_some_and(|id|behavioral_used.contains(id))&&v["assessment"]["passed"]==true&&v["assessment"]["programDigest"]==v["candidate"]["programDigest"]).map(|r|json!({"actualOriginalQualifiedReusableProduction":r,"actualNewWholeCarrierIndependentResultDigest":v["assessment"]["resultDigest"],"actualSelectedNewCarrierUsedProduction":true,"standaloneUniversalOperatorQualificationEstablished":false,"externalEffectsAuthorized":false})).collect::<Vec<_>>();
            Ok(json!({"state":"acquired-source-derived-workflow-competence","selectedMapping":mapping,"actualUnifiedExperienceOutcome":unified_outcome,"actualUnifiedCausalGapBasis":v["actualUnifiedCausalGapBasis"],"actualSourceDisjointProgramAbstractionStudy":v["actualSourceDisjointProgramAbstractionStudy"],
                "actualAcquiredRelationalConceptBridge":acquired_concept_bridge,"capsule":capsule,"constructionCandidate":v["candidate"],"independentAssessment":v["assessment"],
                "actualIndependentIncumbentCompetition":competition,"actualFrozenFitPortfolioComparison":v["actualFrozenFitPortfolioComparison"],"actualFitPortfolioAlternativeSearchDisposition":v["actualFitPortfolioAlternativeSearchDisposition"],"actualIndependentlyComparedFitPortfolioCarrierOutcomes":v["actualIndependentlyComparedFitPortfolioCarrierOutcomes"],
                "actualIndependentlyQualifiedOpenSourceCallableTransfer":v["actualProtectedOpenCallableInputStudy"],
                "actualIndependentlyQualifiedSourceRepresentationTransfer":representation_transport::independently_used(&v["actualProtectedOriginalRepresentationTransferStudy"],&v["candidate"],&v["assessment"]),
                "actualRetainedPredecessorConstructionSourceCatalog":v["actualRetainedPredecessorDonorCatalog"],"actualUnavailableOriginalPredecessorSources":q["actualUnavailableRecoverablePredecessorSources"],"actualIndependentlyUsedRecoverablePredecessorSourceMechanisms":predecessor_migration::independently_used(&v["actualSelectedRecoverablePredecessorMechanismMigration"],&v["candidate"],&v["assessment"]),"actualSourceShapeRepresentationStudy":v["actualSourceShapeRepresentationStudy"],"actualCompositionalNativeGraphFitStudy":v["actualCompositionalNativeGraphStudy"],"actualIndependentlyQualifiedCompositionalNativeGraph":if v["candidate"]["actualFrozenCompositionalNativeGraph"].is_object()&&v["assessment"]["passed"]==true&&v["assessment"]["programDigest"]==v["candidate"]["programDigest"]&&graph_operator::compositional_graph::valid_protected(&v["candidate"],&v["actualProtectedCompositionalNativeGraphInputStudy"]){json!({"actualFrozenSourceCompositionalNativeGraph":v["candidate"]["actualFrozenCompositionalNativeGraph"],"actualProtectedAllComponentInputIdentities":v["actualProtectedCompositionalNativeGraphInputStudy"],"actualIndependentWholeProgramAssessmentDigest":v["assessment"]["resultDigest"],"actualIndependentlyObservedWholeSourceComputationPassed":true,"universalGeneralCompetenceEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false})}else{Value::Null},"actualCrossCapsuleComputationFitStudy":v["actualCrossCapsuleComputationStudy"],"actualIndependentlyQualifiedCrossCapsuleComputation":if v["candidate"]["actualFrozenCrossCapsuleComputation"].is_object()&&v["assessment"]["passed"]==true&&v["assessment"]["programDigest"]==v["candidate"]["programDigest"]&&graph_operator::cross_capsule::valid_protected(&v["candidate"],&v["actualProtectedCrossCapsuleInputIdentityStudy"]){json!({"actualFrozenSourceComputation":v["candidate"]["actualFrozenCrossCapsuleComputation"],"actualProtectedOriginalComponentInputIdentities":v["actualProtectedCrossCapsuleInputIdentityStudy"],"actualIndependentWholeProgramAssessmentDigest":v["assessment"]["resultDigest"],"actualIndependentlyObservedWholeSourceComputationPassed":true,"universalGeneralCompetenceEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false})}else{Value::Null},"actualIndependentlyQualifiedTransitionCompetence":v["actualIndependentlyQualifiedTransitionCompetence"],
                "localTransitionQualificationDisposition":v["localTransitionQualificationDisposition"],
                "actualDerivedInputContract":v["effectiveInputContract"],"actualInductiveTransitionLiftFitStudy":v["actualInductiveTransitionLiftFitStudy"],"actualInductiveInverseLiftFitStudy":v["actualInductiveInverseLiftFitStudy"],"actualCrossFamilyHigherOrderLiftFitStudy":v["actualCrossFamilyHigherOrderLiftFitStudy"],"actualCrossFamilyBehavioralAbstractionFitStudy":v["actualCrossFamilyBehavioralAbstractionFitStudy"],"actualCrossFamilyRelationAlgebraFitStudy":v["actualCrossFamilyRelationAlgebraFitStudy"],"actualIndependentlyRequalifiedRetainedBehavioralProductions":actual_behavioral_productions,
                "actualIndependentlyQualifiedBehavioralAbstraction":if v["candidate"]["actualFrozenBehavioralAbstraction"].is_object(){json!({"actualOriginalDerivedBehavioralPrinciple":v["candidate"]["actualFrozenBehavioralAbstraction"],"actualFrozenProgramDigest":v["candidate"]["programDigest"],"actualIndependentTerminalResultDigest":v["assessment"]["resultDigest"],"actualIndependentWholeOutcomePassed":v["assessment"]["passed"],"actualHistoricalHeldValuesReused":false,"externalEffectsAuthorized":false})}else{Value::Null},
                "actualIndependentlyQualifiedCrossFamilyHigherOrderLift":if v["candidate"]["actualFrozenHigherOrderLift"].is_object(){json!({"actualOriginalDerivedMechanism":v["candidate"]["actualFrozenHigherOrderLift"],"actualFrozenProgramDigest":v["candidate"]["programDigest"],"actualWholeNewTerminalIndependentResultDigest":v["assessment"]["resultDigest"],"actualIndependentWholeOutcomePassed":v["assessment"]["passed"],"actualHistoricalValuesReused":false,"externalEffectsAuthorized":false})}else{Value::Null},
                "actualIndependentlyQualifiedSourceInverseLift":if v["candidate"]["actualFrozenInverseLift"].is_object(){json!({"actualOriginalDerivedMechanism":v["candidate"]["actualFrozenInverseLift"],"actualFrozenProgramDigest":v["candidate"]["programDigest"],"actualWholeInverseIndependentResultDigest":v["assessment"]["resultDigest"],"actualIndependentWholeOutcomePassed":v["assessment"]["passed"],"actualHistoricalValuesReused":false,"externalEffectsAuthorized":false})}else{Value::Null},
                "actualIndependentlyQualifiedSourceTransitionLift":if v["candidate"]["actualFrozenTransitionLift"].is_object(){json!({"actualOriginalDerivedMechanism":v["candidate"]["actualFrozenTransitionLift"],"actualFrozenProgramDigest":v["candidate"]["programDigest"],"actualWholeSequenceIndependentResultDigest":v["assessment"]["resultDigest"],"actualIndependentWholeOutcomePassed":v["assessment"]["passed"],"actualNewStandaloneLocalTransitionQualificationClaimed":false,"actualHistoricalValuesReused":false,"externalEffectsAuthorized":false})}else{Value::Null},"actualSourceQualifiedRelationalDonorStudy":relational_donors::qualification(&v["actualRelationalDonorStudy"],&v["corpus"],&v["candidate"],&v["assessment"]),"actualPriorStructuralRepair":v["actualPriorStructuralRepair"],"actualPriorResidualEvolution":v["actualPriorResidualEvolution"],"actualPriorResidualEvolutionDisposition":v["actualPriorResidualEvolutionDisposition"],"actualPriorStructuralRepairDisposition":v["actualPriorStructuralRepairDisposition"],"actualDirectNativeGraphFitStudy":v["actualDirectNativeGraphFitStudy"],"actualDirectRelationalProgramFitStudy":v["actualDirectRelationalProgramFitStudy"],"actualProtectedMappedRelationalInputIdentityStudy":v["actualProtectedMappedRelationalInputIdentityStudy"],"actualProtectedGraphInputIdentityStudy":v["actualProtectedGraphInputIdentityStudy"],"actualProtectedPartialProcedureInputIdentityStudy":v["actualProtectedPartialProcedureInputIdentityStudy"],"actualSourceGroundedGraphDonorCandidates":v["corpus"].as_array().into_iter().flatten().filter_map(|r|r.get("actualFrozenWholeGraphDonor")).collect::<Vec<_>>(),"freshDifferentialPriorMechanismAssessment":v["freshDifferentialPriorMechanismAssessment"],"actualOrdinaryPriorMechanismComparison":v["actualOrdinaryPriorMechanismComparison"],"actualOrdinaryStructuralCorrection":v["actualOrdinaryStructuralCorrection"],"actualOrdinaryStructuralCorrectionDisposition":v["actualOrdinaryStructuralCorrectionDisposition"],"actualSelectedOrdinaryPartialRepresentations":v["candidate"]["actualSelectedOrdinaryPartialRepresentations"],"actualOrdinaryResidualCorrectionDisposition":v["actualOrdinaryResidualCorrectionDisposition"],"actualOrdinaryEvolutionDisposition":v["actualOrdinaryEvolutionDisposition"],"independentAssessmentComparedCompleteStructuredOutcome":true,
                "actualFactorizedConstructionUnresolved":v["actualFactorizedConstructionUnresolved"],
                "actualComposedWholeOriginalFitReplay":v["actualComposedWholeOriginalFitReplay"],"actualComposedWholeFitContradiction":v["actualComposedWholeFitContradiction"],
                "actualObservedTransitionConstructionUnresolved":v["actualObservedTransitionConstructionUnresolved"],
                "originalObservedStateTraceRoleReceipt":if v["originalObservedStateTracePlan"].is_object(){json!({"alignmentDigest":v["originalObservedStateTracePlan"]["digest"],
                    "eventRole":v["originalObservedStateTracePlan"]["body"]["eventInputRole"],"outputMode":v["originalObservedStateTracePlan"]["body"]["outputMode"],
                    "observationOnlyRolesExcluded":v["originalObservedStateTracePlan"]["body"]["excludedObservationOnlyInputRoles"],
                    "actualTransitionFitObservationCount":v["originalObservedStateTracePlan"]["body"]["actualOriginalFitTransitionCases"].as_array().map(Vec::len).unwrap_or(0),
                    "derivedFromActualAdjacentOriginalPrefixObservations":v["originalObservedStateTracePlan"]["body"]["derivedFromObservedAdjacentPrefixesRatherThanAvailableFullTrace"]==true,
                    "actualAdjacentOriginalSourceWitnesses":v["originalObservedStateTracePlan"]["body"]["actualOriginalAdjacentPrefixSourceWitnesses"],
                    "independentWholeSequenceEvaluationEstablished":true})}else{Value::Null},
                "sourceDisjointEvaluationPassed":true,"historicalEvaluationLabelsFedIntoConstruction":false,
                "requiresHostOriginalSourceAuthenticationBeforeRetention":true,"activationAuthorized":false,
                "publicationAuthorized":false,"externalEffectsAuthorized":false}))
        }
        _=>Err("E_INTEGRITY: unknown competence acquisition continuation".into())
    }
}
