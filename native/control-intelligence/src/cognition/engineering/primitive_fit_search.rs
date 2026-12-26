//! Compact fit-only scheduling heuristic for original, pure typed primitives.
//! Keep a DAG of value vectors instead of materializing a large AST frontier.
//! This is not qualification or a replacement for the complete grammar search:
//! the proposed seed is replayed by the existing native evaluator, and the
//! original frontier remains intact if the seed or independent selection fails.
use super::{analysis,grammar,program,digest,encode,observations,resident_bytes,Grammar,Observation};
use crate::cognition::continuation;
use serde::{Serialize,Deserialize};use serde_json::{Value,json};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Serialize,Deserialize)]
struct Term{production:usize,children:Vec<usize>,kind:String,cost:usize,values:Vec<Value>,#[serde(default)] defined:Vec<bool>}
impl Term{fn total(&self)->bool{self.defined.is_empty()||self.defined.iter().all(|v|*v)}fn at_defined(&self,i:usize)->bool{self.defined.is_empty()||self.defined.get(i)==Some(&true)}}
#[derive(Serialize,Deserialize)]
struct Cursor{schema:String,grammar_digest:String,fit_digest:String,cost:usize,production:usize,partition:usize,positions:Vec<usize>,terms:Vec<Term>,seen:BTreeSet<String>,attempted:u64,#[serde(default)] record_seeds:BTreeSet<String>,#[serde(default)] arithmetic_seeds:BTreeSet<String>,#[serde(default)] branch_seeds:BTreeSet<String>}
fn substitute(value:&Value,holes:&BTreeMap<String,Value>)->Result<Value,String>{
    if let Some((id,_))=grammar::hole(value){return holes.get(id).cloned().ok_or("E_SCOPE: primitive composition hole".into());}
    if value["op"]=="const"{return Ok(value.clone());}
    Ok(match value{Value::Array(rows)=>Value::Array(rows.iter().map(|row|substitute(row,holes)).collect::<Result<_,_>>()?),
        Value::Object(rows)=>Value::Object(rows.iter().map(|(key,row)|Ok((key.clone(),substitute(row,holes)?))).collect::<Result<_,String>>()?),_=>value.clone()})
}
fn scoped_hole(value:&Value)->bool{
    if grammar::hole(value).is_some(){return value["bind"].as_object().is_some_and(|o|!o.is_empty());}
    if value["op"]=="const"{return false;}
    match value{Value::Array(rows)=>rows.iter().any(scoped_hole),Value::Object(rows)=>rows.values().any(scoped_hole),_=>false}
}
fn partitions(total:usize,n:usize)->Vec<Vec<usize>>{
    if n==0{return if total==0{vec![vec![]]}else{vec![]};}
    if total<n{return vec![];}let mut out=vec![];for first in 1..=total-n+1{for mut tail in partitions(total-first,n-1){tail.insert(0,first);out.push(tail);}}out
}
fn advance(pos:&mut Vec<usize>,choices:&[Vec<usize>])->bool{
    if pos.is_empty(){return false;}for i in (0..pos.len()).rev(){pos[i]+=1;if pos[i]<choices[i].len(){return true;}pos[i]=0;}false
}
/// Reuse only source functions actually reachable from the evaluated
/// production. Other reviewed functions need not be cloned or compiled for
/// each independent fitting observation.
fn reachable_functions(body:&Value,functions:&BTreeMap<String,Value>)->Result<BTreeMap<String,Value>,String>{
    let mut pending=vec![body];let mut names=BTreeSet::new();let mut result=BTreeMap::new();
    while let Some(row)=pending.pop(){
        if row["op"]=="const"{continue;}
        if row["op"]=="call"{
            let name=row["name"].as_str().ok_or("E_SCOPE: primitive source call identity")?;
            if names.insert(name){let function=functions.get(name).ok_or("E_SCOPE: primitive source call is not admitted")?;
                pending.push(&function["body"]);result.insert(name.to_owned(),function.clone());}
        }
        match row{Value::Array(rows)=>pending.extend(rows),Value::Object(rows)=>pending.extend(rows.values()),_=>{}}
    }Ok(result)
}
fn execute_term(production:&grammar::Production,children:&[usize],terms:&[Term],fit:&[Observation],functions:&BTreeMap<String,Value>,grant:&Value,cancel:&AtomicBool)->Result<Option<(Vec<Value>,Vec<bool>)>,String>{
    let mut keys=BTreeMap::new();grammar::holes(&production.template,&mut keys)?;
    if keys.len()!=children.len(){return Err("E_SCOPE: primitive fit scheduler operands".into());}
    let mut values=vec![];let mut defined=vec![];
    for (i,row) in fit.iter().enumerate(){
        if cancel.load(Ordering::Acquire){return Ok(None);}
        // An operand not defined on this observation cannot support a
        // strict composition there. Its missing value is never substituted
        // as a literal. Conditional proposals may later guard this domain.
        if children.iter().any(|&child|!terms[child].at_defined(i)){
            values.push(Value::Null);defined.push(false);continue;
        }
        let holes=keys.keys().zip(children).map(|(key,&child)|(key.clone(),json!({"op":"const","value":terms[child].values[i]}))).collect();
        let body=substitute(&production.template,&holes)?;let deps=reachable_functions(&body,functions)?;let source=program(body,&deps);
        // An ill-typed or unbound composition is merely an unsuccessful
        // priority proposal. Exact full search and independent replay remain.
        let vm=match continuation::start(&source,&row.input){Ok(vm)=>vm,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_SCOPE")||e.starts_with("E_UNSUPPORTED")=>return Ok(None),Err(e)=>return Err(e)};
        let result=continuation::resume(&vm,&json!({"steps":grant["executionSteps"].as_u64().unwrap_or(512),"memoryBytes":grant["memoryBytes"],"primitiveWork":grant["primitiveWork"].as_u64().unwrap_or(1_000_000)}),cancel)?;
        match result["state"].as_str(){
            Some("completed")=>{values.push(result["result"].clone());defined.push(true);},
            Some("blocked")=>{values.push(Value::Null);defined.push(false);},
            // An exhausted resource grant is not an observed semantic
            // failure. Do not retain an incomplete vector as domain evidence.
            _=>return Ok(None)
        }
    }
    if !defined.contains(&true){return Ok(None);}
    Ok(Some((values,defined)))
}
fn reify(term:usize,terms:&[Term],grammar:&Grammar,depth:usize,derivation:&mut Vec<String>)->Result<Value,String>{
    if depth>64{return Err("E_RESOURCE: primitive seed expression depth".into());}let term=terms.get(term).ok_or("E_SCOPE: primitive seed term")?;
    let production=grammar.productions.get(term.production).ok_or("E_SCOPE: primitive seed production")?;
    derivation.push(production.id.clone());let mut keys=BTreeMap::new();grammar::holes(&production.template,&mut keys)?;let mut holes=BTreeMap::new();
    for (key,&child) in keys.keys().zip(&term.children){holes.insert(key.clone(),reify(child,terms,grammar,depth+1,derivation)?);}
    substitute(&production.template,&holes)
}
/// An exact original record shape decomposes the fitting target by field.
/// Assemble independently found field vectors directly, instead of forcing
/// the complete native search through a width-exponential field product.
/// Every assembled seed is still fully replayed by the existing evaluator.
fn record_seed(s:&mut Cursor,grammar:&Grammar,target:&[Value])->Result<Option<Value>,String>{
    let Some(first)=target.first().and_then(Value::as_object)else{return Ok(None);};
    if !target.iter().all(|v|v.as_object().is_some_and(|o|o.keys().eq(first.keys()))){return Ok(None);}
    for (production,p) in grammar.productions.iter().enumerate(){
        if p.template["op"]!="record"||!analysis::compatible(&grammar.start,&p.result_type){continue;}
        let Some(fields)=p.template["fields"].as_object().filter(|o|o.keys().eq(first.keys()))else{continue;};
        let mut desired=BTreeMap::new();let mut valid=true;
        for (field,expression) in fields{let Some((hole,kind))=grammar::hole(expression)else{valid=false;break;};
            if desired.insert(hole.to_owned(),(kind.to_owned(),target.iter().map(|row|row[field].clone()).collect::<Vec<_>>())).is_some(){valid=false;break;}}
        if !valid||desired.is_empty(){continue;}
        let mut choices=vec![];for (kind,values) in desired.values(){let mut matching=s.terms.iter().enumerate().filter(|(_,term)|analysis::compatible(kind,&term.kind)&&term.total()&&&term.values==values).map(|(i,_)|i).collect::<Vec<_>>();matching.sort_by_key(|&i|(s.terms[i].cost,i));choices.push(matching);}
        if choices.iter().any(Vec::is_empty){continue;}
        let mut pos=vec![0;choices.len()];let mut scheduled=0;
        loop{
            let children=pos.iter().zip(&choices).map(|(&at,options)|options[at]).collect::<Vec<_>>();
            let key=digest("control.product.record-fit-seed",&json!({"production":p.id,"children":children}))?;
            if s.record_seeds.insert(key){let cost=1+children.iter().map(|&i|s.terms[i].cost).sum::<usize>();
                s.terms.push(Term{production,children,kind:p.result_type.clone(),cost,values:target.to_vec(),defined:vec![]});
                let mut derivation=vec![];let body=reify(s.terms.len()-1,&s.terms,grammar,0,&mut derivation)?;s.terms.pop();
                return Ok(Some(json!({"state":"seed","checkpoint":seal(s)?,"body":body,"derivation":derivation,"cost":cost,"attempted":s.attempted,"onlyOriginalFitUsed":true,"independentAssessmentEstablished":false})));}
            scheduled+=1;if scheduled>=1024||!advance(&mut pos,&choices){break;}
        }
    }Ok(None)
}
fn inverse_right(operation:&str,left:i64,target:i64)->Option<i64>{match operation{
    "add"=>target.checked_sub(left),"sub"=>left.checked_sub(target),
    "mul" if left!=0&&target.checked_rem(left)==Some(0)=>target.checked_div(left),_=>None
}}
fn integer_vector(rows:&[Value])->Option<Vec<i64>>{rows.iter().map(Value::as_i64).collect()}
/// Bidirectional exact fit-vector composition. Given an existing source
/// term, invert a source-acquired integer production against the target to
/// index the possible second operand. This avoids enumerating the entire
/// operand Cartesian product. It is a priority proposal only: actual
/// native program replay and independent qualification are unchanged.
fn arithmetic_seed(s:&mut Cursor,grammar:&Grammar,target:&[Value])->Result<Option<Value>,String>{
    let Some(target_vector)=integer_vector(target)else{return Ok(None);};
    let mut index:BTreeMap<Vec<i64>,Vec<usize>>=BTreeMap::new();
    for (i,t) in s.terms.iter().enumerate(){if t.total(){if let Some(values)=integer_vector(&t.values){index.entry(values).or_default().push(i);}}}
    for rows in index.values_mut(){rows.sort_by_key(|&i|(s.terms[i].cost,i));}
    let mut best:Option<(usize,usize,usize,usize,String)>=None;
    for (production,p) in grammar.productions.iter().enumerate(){
        if p.template["op"]!="integer"||!p.requires.is_empty()||!analysis::compatible(&grammar.start,&p.result_type){continue;}
        let Some(op)=p.template["operator"].as_str().filter(|v|matches!(*v,"add"|"sub"|"mul"))else{continue;};
        let Some(args)=p.template["args"].as_array().filter(|v|v.len()==2)else{continue;};
        let (Some((left_id,left_kind)),Some((right_id,right_kind)))=(grammar::hole(&args[0]),grammar::hole(&args[1]))else{continue;};
        if left_id==right_id{continue;}
        for (left,term) in s.terms.iter().enumerate(){
            if !analysis::compatible(left_kind,&term.kind)||!term.total(){continue;}
            let Some(values)=integer_vector(&term.values).filter(|v|v.len()==target_vector.len())else{continue;};
            let Some(needed)=values.iter().zip(&target_vector).map(|(&l,&t)|inverse_right(op,l,t)).collect::<Option<Vec<_>>>()else{continue;};
            let Some(rights)=index.get(&needed)else{continue;};
            for &right in rights{
                if !analysis::compatible(right_kind,&s.terms[right].kind){continue;}
                let children=if left_id<right_id{vec![left,right]}else{vec![right,left]};
                let signature=digest("control.product.arithmetic-inverse-fit-seed",&json!({"production":p.id,"children":children}))?;
                if s.arithmetic_seeds.contains(&signature){continue;}
                let cost=1usize.saturating_add(term.cost).saturating_add(s.terms[right].cost);
                let candidate=(cost,production,children[0],children[1],signature);
                if best.as_ref().is_none_or(|old|&candidate<old){best=Some(candidate);}
            }
        }
    }
    let Some((cost,production,a,b,signature))=best else{return Ok(None);};
    s.arithmetic_seeds.insert(signature);
    s.terms.push(Term{production,children:vec![a,b],kind:grammar.productions[production].result_type.clone(),cost,values:target.to_vec(),defined:vec![]});
    let mut derivation=vec![];let body=reify(s.terms.len()-1,&s.terms,grammar,0,&mut derivation)?;s.terms.pop();
    Ok(Some(json!({"state":"seed","checkpoint":seal(s)?,"body":body,"derivation":derivation,"cost":cost,"attempted":s.attempted,"onlyOriginalFitUsed":true,"independentAssessmentEstablished":false,"priorityMechanism":"source-acquired-exact-integer-fit-vector-inversion"})))
}
/// Discover a conditional program by joining three actual fit-vector
/// correspondences rather than enumerating the full condition/then/else
/// Cartesian product. A real predicate partitions the fit observations;
/// each branch need only match its selected rows. Both branches must have
/// witnesses. This is a priority proposal, never a proof of the branch
/// outside its observed region or a reason to discard the full frontier.
fn conditional_seed(s:&mut Cursor,grammar:&Grammar,target:&[Value],cancel:&AtomicBool)->Result<Option<Value>,String>{
    let mut best:Option<(usize,usize,Vec<usize>,String)>=None;
    let mut budget=100_000usize;
    for (production,p) in grammar.productions.iter().enumerate(){
        if p.template["op"]!="if"||!p.requires.is_empty()||!analysis::compatible(&grammar.start,&p.result_type){continue;}
        let (Some((ci,ct)),Some((ti,tt)),Some((ei,et)))=(grammar::hole(&p.template["condition"]),grammar::hole(&p.template["then"]),grammar::hole(&p.template["else"]))else{continue;};
        if ci==ti||ti==ei||ci==ei||ct!="boolean"{continue;}
        let mut keys=BTreeMap::new();grammar::holes(&p.template,&mut keys)?;
        if keys.len()!=3{continue;}
        for (c,cond) in s.terms.iter().enumerate(){
            if budget==0||cancel.load(Ordering::Acquire){break;}
            if !analysis::compatible(ct,&cond.kind)||!cond.total(){continue;}
            let Some(mask)=cond.values.iter().map(Value::as_bool).collect::<Option<Vec<bool>>>()else{continue;};
            if mask.len()!=target.len()||!mask.contains(&true)||!mask.contains(&false){continue;}
            let mut yes=vec![];let mut no=vec![];
            for (i,t) in s.terms.iter().enumerate(){
                if budget==0||cancel.load(Ordering::Acquire){break;}budget-=1;
                if t.values.len()!=target.len(){continue;}
                let compatible_yes=analysis::compatible(tt,&t.kind)&&mask.iter().zip(t.values.iter().zip(target)).enumerate().all(|(at,(m,(a,b)))|!*m||(t.at_defined(at)&&a==b));
                let compatible_no=analysis::compatible(et,&t.kind)&&mask.iter().zip(t.values.iter().zip(target)).enumerate().all(|(at,(m,(a,b)))|*m||(t.at_defined(at)&&a==b));
                if compatible_yes{yes.push(i);}if compatible_no{no.push(i);}
            }
            if budget==0||cancel.load(Ordering::Acquire){break;}
            yes.sort_by_key(|&i|(s.terms[i].cost,i));no.sort_by_key(|&i|(s.terms[i].cost,i));
            for &a in yes.iter().take(8){for &b in no.iter().take(8){
                if a==b{continue;}
                let children=keys.keys().map(|k|if k==ci{c}else if k==ti{a}else{b}).collect::<Vec<_>>();
                let signature=digest("control.product.conditional-partition-fit-seed",&json!({"production":p.id,"children":children}))?;
                if s.branch_seeds.contains(&signature){continue;}
                let cost=1usize.saturating_add(cond.cost).saturating_add(s.terms[a].cost).saturating_add(s.terms[b].cost);
                let candidate=(cost,production,children,signature);
                if best.as_ref().is_none_or(|old|&candidate<old){best=Some(candidate);}
            }}
        }
        if budget==0||cancel.load(Ordering::Acquire){break;}
    }
    let Some((cost,production,children,signature))=best else{return Ok(None);};
    s.branch_seeds.insert(signature);
    s.terms.push(Term{production,children,kind:grammar.productions[production].result_type.clone(),cost,values:target.to_vec(),defined:vec![]});
    let mut derivation=vec![];let body=reify(s.terms.len()-1,&s.terms,grammar,0,&mut derivation)?;s.terms.pop();
    Ok(Some(json!({"state":"seed","checkpoint":seal(s)?,"body":body,"derivation":derivation,"cost":cost,"attempted":s.attempted,"onlyOriginalFitUsed":true,"independentAssessmentEstablished":false,"priorityMechanism":"source-derived-conditional-fit-partition-composition"})))
}
fn seal(state:&Cursor)->Result<Value,String>{let v=encode(state)?;Ok(json!({"state":v,"digest":digest("control.product.primitive-fit-schedule",&v)?}))}
pub(super) fn resume(grammar_value:&Value,fit_value:&Value,checkpoint:Option<&Value>,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let grammar=Grammar::read(grammar_value)?;let fit=observations(fit_value,true)?;let grammar_digest=digest("control.product.primitive-fit-grammar",grammar_value)?;let fit_digest=digest("control.product.primitive-fit-observations",fit_value)?;
    let mut s=if let Some(cp)=checkpoint{if cp["digest"]!=digest("control.product.primitive-fit-schedule",&cp["state"])?{return Err("E_INTEGRITY: primitive fit scheduling cursor".into());}
        let s:Cursor=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_CHECKPOINT: primitive fit scheduling: {e}"))?;
        if s.schema!="asterion.control.primitive-fit-schedule/1"||s.grammar_digest!=grammar_digest||s.fit_digest!=fit_digest{return Err("E_REVISION: primitive fit schedule input changed".into());}s
    }else{Cursor{schema:"asterion.control.primitive-fit-schedule/1".into(),grammar_digest,fit_digest,cost:1,production:0,partition:0,positions:vec![],terms:vec![],seen:BTreeSet::new(),attempted:0,record_seeds:BTreeSet::new(),arithmetic_seeds:BTreeSet::new(),branch_seeds:BTreeSet::new()}};
    fn contains_array(v:&Value)->bool{match v{Value::Array(_)=>true,Value::Object(rows)=>rows.values().any(contains_array),_=>false}}
    let collection_values=fit.iter().any(|r|contains_array(&r.input)||contains_array(&r.output));
    let target=fit.iter().map(|row|row.output.clone()).collect::<Vec<_>>();let work=grant["steps"].as_u64().unwrap_or(4096).min(512);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut used=0u64;
    if let Some(seed)=arithmetic_seed(&mut s,&grammar,&target)?{return Ok(seed);}
    if let Some(seed)=conditional_seed(&mut s,&grammar,&target,cancel)?{return Ok(seed);}
    if let Some(seed)=record_seed(&mut s,&grammar,&target)?{return Ok(seed);}
    // These are only limits on a cheap *priority proposal*, never on the
    // complete search or on the product's permitted behavior.
    while s.cost<=7&&s.attempted<8192&&used<work&&!cancel.load(Ordering::Acquire){
        let resident=resident_bytes(&encode(&s)?)?.saturating_mul(2);
        if resident>memory/2{return Ok(json!({"state":"suspended","checkpoint":seal(&s)?,"attempted":s.attempted,"cost":s.cost,"blocker":{"kind":"memory","minimumMemoryBytes":resident.saturating_mul(2).saturating_add(1<<20)}}));}
        if s.production>=grammar.productions.len(){s.cost+=1;s.production=0;s.partition=0;s.positions.clear();continue;}
        let p=&grammar.productions[s.production];let mut hole_types=BTreeMap::new();grammar::holes(&p.template,&mut hole_types)?;
        if !p.requires.is_empty()||scoped_hole(&p.template)||hole_types.len()>4||(!collection_values&&(p.result_type=="array"||hole_types.values().any(|kind|kind=="array"))){s.production+=1;s.partition=0;s.positions.clear();continue;}
        let splits=partitions(s.cost-1,hole_types.len());if s.partition>=splits.len(){s.production+=1;s.partition=0;s.positions.clear();continue;}
        let choices=hole_types.values().zip(&splits[s.partition]).map(|(kind,cost)|s.terms.iter().enumerate().filter(|(_,term)|term.cost==*cost&&analysis::compatible(kind,&term.kind)).map(|(i,_)|i).collect::<Vec<_>>()).collect::<Vec<_>>();
        if choices.iter().any(Vec::is_empty){s.partition+=1;s.positions.clear();continue;}
        if s.positions.is_empty(){s.positions=vec![0;choices.len()];}
        let children=s.positions.iter().zip(&choices).map(|(&at,options)|options[at]).collect::<Vec<_>>();
        let production=s.production;let cost=s.cost;if !advance(&mut s.positions,&choices){s.partition+=1;s.positions.clear();}
        s.attempted+=1;used=used.saturating_add(fit.len().max(1)as u64);
        let Some((values,defined))=execute_term(p,&children,&s.terms,&fit,&grammar.functions,grant,cancel)?else{continue;};
        let signature=digest("control.product.fit-vector",&json!({"kind":p.result_type,"values":values,"defined":defined}))?;
        let novel=s.seen.insert(signature);let matches=analysis::compatible(&grammar.start,&p.result_type)&&defined.iter().all(|v|*v)&&values==target;
        // Preserve distinct original input identities even when their fit
        // values coincide. Independent cases may distinguish their roles.
        let distinct_input=p.template["op"]=="input";
        if !novel&&!matches&&!distinct_input{continue;}
        s.terms.push(Term{production,children,kind:p.result_type.clone(),cost,values,defined});
        if matches{let mut derivation=vec![];let body=reify(s.terms.len()-1,&s.terms,&grammar,0,&mut derivation)?;
            // Do not collapse distinct possible target programs merely because
            // they agree on the fitting observations. A failed independent
            // selection may resume this exact fit-only enumeration.
            if !novel&&!distinct_input{s.terms.pop();}
            return Ok(json!({"state":"seed","checkpoint":seal(&s)?,"body":body,"derivation":derivation,"cost":cost,"attempted":s.attempted,"onlyOriginalFitUsed":true,"independentAssessmentEstablished":false}));}
        if let Some(seed)=record_seed(&mut s,&grammar,&target)?{return Ok(seed);}
    }
    if let Some(seed)=arithmetic_seed(&mut s,&grammar,&target)?{return Ok(seed);}
    if let Some(seed)=conditional_seed(&mut s,&grammar,&target,cancel)?{return Ok(seed);}
    if s.cost>7||s.attempted>=8192{return Ok(json!({"state":"fallback","attempted":s.attempted}));}
    Ok(json!({"state":"suspended","checkpoint":seal(&s)?,"attempted":s.attempted,"cost":s.cost}))
}

#[cfg(test)]
mod inverse_tests{
 use super::*;
 #[test]fn exact_inverse_rejects_overflow_and_nonsingular_products(){
    assert_eq!(inverse_right("add",-4,7),Some(11));assert_eq!(inverse_right("sub",9,-2),Some(11));
    assert_eq!(inverse_right("mul",-3,12),Some(-4));assert_eq!(inverse_right("mul",3,10),None);
    assert_eq!(inverse_right("mul",0,0),None);assert_eq!(inverse_right("mul",-1,i64::MIN),None);
    assert_eq!(inverse_right("add",-1,i64::MAX),None);
 }
}
