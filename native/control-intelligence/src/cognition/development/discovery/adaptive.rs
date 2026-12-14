//! Evidence-derived construction productions for the existing cumulative
//! induction engine. Only fit observations and typed input contracts enter
//! construction. The new productions execute in WP09 and inherit all normal
//! discovery/reuse/withdrawal rules. They do not predict by example lookup.
use super::*;

struct Expansion<'a>{
    grammar:Grammar,
    templates:BTreeSet<String>,
    remaining:u64,
    memory:u64,
    estimated:u64,
    cancel:&'a AtomicBool,
}
impl Expansion<'_>{
    fn charge(&mut self,n:u64)->Result<(),String>{
        if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: production construction".into());}
        self.remaining=self.remaining.checked_sub(n).ok_or("E_RESOURCE: evidence-derived grammar construction grant")?;
        Ok(())
    }
    fn add(&mut self,kind:&str,template:Value,roots:&BTreeSet<String>)->Result<(),String>{
        self.charge(1)?;
        let key=digest("control.discovery.adaptive-production",&json!({"type":kind,"template":template}))?;
        if !self.templates.insert(key.clone()){return Ok(());}
        let production=Production{id:format!("evidence-derived/{key}"),result_type:kind.into(),
            template,requires:BTreeMap::new(),source_roots:roots.iter().cloned().collect()};
        self.estimated=self.estimated.saturating_add(engineering::resident_bytes(&encode(&production)?)?.saturating_mul(4));
        if self.estimated>self.memory{return Err("E_RESOURCE: evidence-derived grammar resident grant".into());}
        self.grammar.productions.push(production);Ok(())
    }
}
fn hole(name:&str,kind:&str)->Value{json!({"$hole":name,"type":kind})}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn literal(v:Value)->Value{json!({"op":"const","value":v})}
fn compare(operator:&str,left:Value,right:Value)->Value{json!({"op":"compare","operator":operator,"args":[left,right]})}
fn type_valid(v:&Value,t:&str)->bool{super::super::matches_type(v,t)}
fn exact_integer(v:&Value)->Option<i128>{v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from))}
fn numeric_order(a:&Value,b:&Value,kind:&str)->Option<std::cmp::Ordering>{
    if let (Some(a),Some(b))=(exact_integer(a),exact_integer(b)){return Some(a.cmp(&b));}
    if kind=="integer"{return None;}
    // Mixed binary64/large exact integers are not assumed comparable without
    // an admitted representation conversion. Preserve exact integer ordering.
    for v in [a,b]{if exact_integer(v).is_some_and(|n|n.unsigned_abs()>(1u128<<53)){return None;}}
    let (a,b)=(a.as_f64()?,b.as_f64()?);
    if a.is_finite()&&b.is_finite(){a.partial_cmp(&b)}else{None}
}
fn integer(operator:&str,left:Value,right:Value)->Value{json!({"op":"integer","operator":operator,"args":[left,right]})}
fn element_type(contract:&Value,path:&str)->Option<&'static str>{
    match contract["elementTypes"][path].as_str(){Some("integer")=>Some("integer"),_=>None}
}

pub(super) fn expand(base:Option<Grammar>,contract:&Value,q:&Value,cancel:&AtomicBool)->Result<Grammar,String>{
    let rows=engineering::observations(&q["observations"],true)?;
    let fields:BTreeMap<String,String>=serde_json::from_value(contract["inputTypes"].clone())
        .map_err(|e|format!("E_TYPE: construction input axes: {e}"))?;
    let output=nonempty(contract,"outputType")?;
    if fields.is_empty()||!matches!(output,"any"|"number"|"integer"|"boolean"|"string"|"object"|"array"|"null"){
        return Err("E_TYPE: explicit typed construction interface required".into());
    }
    let source_roots:BTreeSet<String>=rows.iter().map(|r|r.source_root.clone()).collect();
    let grammar=base.unwrap_or_else(||Grammar{schema:"asterion.control.program-productions/1".into(),start:output.into(),
        productions:vec![],functions:BTreeMap::new(),source_digests:BTreeMap::new()});
    let templates=grammar.productions.iter().map(|p|digest("control.discovery.adaptive-production",
        &json!({"type":p.result_type,"template":p.template}))).collect::<Result<_,String>>()?;
    let mut e=Expansion{estimated:engineering::resident_bytes(&encode(&grammar)?)?.saturating_mul(4),grammar,templates,
        remaining:q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000),
        memory:grant_memory(q)?,cancel};
    let mut kinds=BTreeSet::from([output.to_owned()]);
    let mut numeric_fields=Vec::new();
    for (path,kind) in &fields{
        e.charge(rows.len() as u64)?;
        if !super::super::pointer_valid(path)||!super::super::is_type(kind)||
            rows.iter().any(|r|r.input.pointer(path).is_none_or(|v|!type_valid(v,kind))){
            return Err(format!("E_DOMAIN: fit observations do not support declared input {path}"));
        }
        kinds.insert(kind.clone());e.add(kind,input(path),&source_roots)?;
        if kind=="integer"||kind=="number"{
            numeric_fields.push((path,kind));
            // An adjacent observed boundary is a hypothesis, not a learned
            // threshold certified outside the sampled interval. Do not copy
            // expected output into literals or candidate programs.
            let mut values:Vec<(&Value,&Value,&String)>=rows.iter().filter_map(|r|{
                let v=r.input.pointer(path)?;
                Some((v,&r.output,&r.source_root))
            }).collect();
            // The chosen sort must be a total order over the measured domain.
            // If mixed representation has no exact order, decline this gate.
            let mixed=values.iter().any(|v|exact_integer(v.0).is_none());
            if mixed&&values.iter().any(|v|exact_integer(v.0).is_some_and(|n|n.unsigned_abs()>(1u128<<53))){continue;}
            if values.iter().any(|v|numeric_order(v.0,v.0,kind).is_none()){continue;}
            values.sort_by(|a,b|numeric_order(a.0,b.0,kind).expect("admitted homogeneous numeric ordering"));
            for pair in values.windows(2){
                e.charge(1)?;
                let (lo,hi)=(&pair[0],&pair[1]);
                if numeric_order(lo.0,hi.0,kind)==Some(std::cmp::Ordering::Less)&&lo.1!=hi.1{
                    let roots=BTreeSet::from([lo.2.clone(),hi.2.clone()]);
                    e.add("boolean",compare("lt",input(path),literal(hi.0.clone())),&roots)?;
                    kinds.insert("boolean".into());
                }
            }
        }
        if kind=="array"||kind=="string"{
            e.add("integer",json!({"op":"length","value":input(path)}),&source_roots)?;
            kinds.insert("integer".into());
        }
        if kind=="array"&&element_type(contract,path)==Some("integer"){
            e.charge(rows.len() as u64)?;
            for r in &rows{
                let a=r.input.pointer(path).and_then(Value::as_array).ok_or("E_DOMAIN: aggregate array")?;
                e.charge(a.len() as u64)?;
                if a.iter().any(|v|!v.is_i64()&&!v.is_u64()){
                    return Err("E_DOMAIN: integer aggregate element contract changed".into());
                }
            }
            e.add("integer",json!({"op":"fold","value":input(path),"initial":literal(json!(0)),
                "body":integer("add",json!({"op":"var","name":"acc"}),json!({"op":"var","name":"item"}))}),&source_roots)?;
            kinds.insert("integer".into());
        }
    }
    // Relational gates are admitted only for identically declared units. A
    // missing unit is not inferred to be dimensionless. Thresholds above
    // use a literal sampled on the same axis, avoiding cross-axis conversion.
    for (i,(a,ak)) in numeric_fields.iter().enumerate(){
        for (b,bk) in numeric_fields.iter().skip(i+1){
            e.charge(rows.len() as u64)?;
            let au=&contract["units"][a.as_str()];
            let bu=&contract["units"][b.as_str()];
            if ak!=bk||!au.is_string()||au!=bu{continue;}
            let mut less=false;let mut not_less=false;
            for r in &rows{
                let x=r.input.pointer(a).ok_or("E_DOMAIN: relational axis")?;
                let y=r.input.pointer(b).ok_or("E_DOMAIN: relational axis")?;
                match numeric_order(x,y,ak){
                    Some(std::cmp::Ordering::Less)=>less=true,
                    Some(_)=>not_less=true,
                    None=>{less=false;not_less=false;break;},
                }
            }
            if less&&not_less{
                e.add("boolean",compare("lt",input(a),input(b)),&source_roots)?;
                e.add("boolean",compare("lt",input(b),input(a)),&source_roots)?;
                kinds.insert("boolean".into());
            }
        }
    }
    // Branch bodies remain typed construction holes: the induction engine
    // searches actual composable computations, including retained functions.
    // These are not per-example templates and no evaluator labels are read.
    if kinds.contains("boolean"){
        for kind in &kinds{
            e.add(kind,json!({"op":"if","condition":hole("condition","boolean"),
                "then":hole("positive",kind),"else":hole("negative",kind)}),&source_roots)?;
        }
    }
    e.grammar.validate()?;
    Ok(e.grammar)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn fit_derived_regime_is_executable_and_protected_labels_are_refused(){
        let c=AtomicBool::new(false);
        let q=json!({"operation":"cognition.development.discover","constructProductions":true,
            "contract":{"inputTypes":{"/choose":"boolean","/x":"integer","/y":"integer"},"outputType":"integer"},
            "observations":[
                {"id":"a","sourceRoot":"fit:a","input":{"choose":true,"x":2,"y":9},"output":2,"partition":"fit"},
                {"id":"b","sourceRoot":"fit:b","input":{"choose":false,"x":3,"y":8},"output":8,"partition":"fit"},
                {"id":"c","sourceRoot":"fit:c","input":{"choose":true,"x":5,"y":1},"output":5,"partition":"fit"},
                {"id":"d","sourceRoot":"fit:d","input":{"choose":false,"x":7,"y":4},"output":4,"partition":"fit"}],
            "grant":{"steps":5000,"executionSteps":4096,"primitiveWork":1000000,"memoryBytes":134217728}});
        let mut r=super::super::execute(&q,&c).unwrap();
        for _ in 0..100{
            if r["state"]=="candidate"{break;}
            r=super::super::execute(&json!({"operation":"cognition.development.discover.resume","checkpoint":r["checkpoint"],
                "grant":q["grant"]}),&c).unwrap();
        }
        assert_eq!(r["state"],"candidate");
        // Test actual WP09 candidate on fresh inputs rather than inspect its text.
        let body=r["mechanism"].clone();
        for (choose,expected) in [(true,11),(false,-2)]{
            let result=super::super::super::execute_mechanism(&json!({"mechanism":body,
                "input":{"choose":choose,"x":11,"y":-2},"grant":{"steps":4096,"primitiveWork":1000000}}),&c).unwrap();
            assert_eq!(result["result"],json!(expected));
        }
        let mut held=q;held["observations"][0]["partition"]=json!("evaluation");
        assert!(super::super::execute(&held,&c).unwrap_err().contains("protected evaluation"));
    }
}
