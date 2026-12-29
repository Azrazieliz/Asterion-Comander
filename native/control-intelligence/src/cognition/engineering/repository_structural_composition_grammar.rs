//! Source-derived structural interface algebra for the shared native search.
//! Unlike a generic `object` hole with an expanded record skeleton, every
//! aggregate is a reusable typed subproblem. Recursive constructors and
//! projections can therefore compose arbitrarily many independent source
//! operators across different object layouts and programming languages.
//! None of the structural hypotheses is evidence of successful transfer;
//! the original guarded source calls and independent public evaluation remain
//! the authority on behavior.
use super::*;

fn role(s:&Value)->Result<String,String>{
    Ok(match s["kind"].as_str(){
        Some("record"|"array"|"union")=>format!("repository-interface-{}",digest("control.repository.structural-interface-role",s)?),
        _=>grammar_type(s),
    })
}
fn hole(name:&str,t:&str)->Value{json!({"$hole":name,"type":t,"bind":{}})}
fn var(name:&str)->Value{json!({"op":"var","name":name})}
fn get(value:Value,key:&str)->Value{json!({"op":"get","value":value,"path":format!("/{}",escape(key))})}
fn bind(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn key_present(record:Value,key:&str)->Value{json!({"op":"compare","operator":"in","args":[{"op":"const","value":key},{"op":"keys","value":record}]})}
fn is_optional(s:&Value,k:&str)->bool{source_projection::record_field_optional(s,k)}

#[derive(Clone)]
struct Schema { shape:Value, roots:BTreeSet<String> }
/// Keep only distinct exact source schemas; not historical values or labels.
/// A child preserves the provenance of each original interface sharing it.
fn gather(shape:&Value,roots:&BTreeSet<String>,catalog:&mut BTreeMap<String,Schema>,cancel:&AtomicBool)->Result<(),String>{
    let mut pending=vec![shape];
    while let Some(s)=pending.pop(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native structural interface inventory".into());}
        let identity=s.to_string();
        let r=catalog.entry(identity).or_insert_with(||Schema{shape:s.clone(),roots:BTreeSet::new()});
        r.roots.extend(roots.iter().cloned());
        match s["kind"].as_str(){
            Some("record")=>pending.extend(s["fields"].as_object().into_iter().flat_map(|f|f.values())),
            Some("array")=>pending.push(&s["items"]),
            Some("union")=>pending.extend(s["options"].as_array().into_iter().flatten()),
            _=>{},
        }
    }
    Ok(())
}
struct Builder<'a>{
    seen:BTreeSet<String>, rows:Vec<Value>, steps:u64, bytes:u64,
    max_steps:u64,max_bytes:u64, deferred:bool, cancel:&'a AtomicBool,
}
impl Builder<'_>{
    fn add(&mut self,ty:&str,expr:Value,requires:&BTreeMap<String,String>,roots:&BTreeSet<String>)->Result<bool,String>{
        if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native structural interface productions".into());}
        let pin=digest("control.repository.structural-interface-production",&json!([ty,expr,requires,roots]))?;
        if self.seen.contains(&pin){return Ok(true);}
        let row=json!({"id":pin,"resultType":ty,"template":expr,"requires":requires,"sourceRoots":roots});
        let bytes=(row.to_string().len() as u64).saturating_mul(4);
        if self.steps>=self.max_steps||self.bytes.saturating_add(bytes)>self.max_bytes{
            self.deferred=true;return Ok(false);
        }
        self.seen.insert(pin);self.steps+=1;self.bytes=self.bytes.saturating_add(bytes);self.rows.push(row);Ok(true)
    }
}

/// One-level structural rules are deliberately reusable. A deep or wide
/// record is not a special fixed-depth grammar template; its children are
/// independent typed derivations. Optional absence remains distinct from null.
fn schema_rules(s:&Schema,b:&mut Builder<'_>)->Result<bool,String>{
    let shape=&s.shape;let t=role(shape)?;let roots=&s.roots;let empty=BTreeMap::new();
    match shape["kind"].as_str(){
        Some("record")=>{
            let fields=shape["fields"].as_object().ok_or("E_TYPE: structural record fields")?;
            let mut required=BTreeMap::new();
            for (k,v) in fields{
                let child=role(v)?;
                if !is_optional(shape,k){required.insert(k.clone(),hole(&format!("field_{}",escape(k)),&child));}
            }
            // Construct a complete required interface, then independently
            // compose optional additions in any order. Required fields can
            // be produced by arbitrarily nested source expressions.
            if !b.add(&t,json!({"op":"record","fields":required}),&empty,roots)?{return Ok(false);}
            let local=format!("__structural_record_{}",&t[t.len()-24..]);
            for(k,v)in fields{
                let child=role(v)?;
                if is_optional(shape,k){
                    let addition=BTreeMap::from([(k.clone(),hole("introduced_field",&child))]);
                    if !b.add(&t,json!({"op":"merge","replace":true,"args":[hole("record_state",&t),{"op":"record","fields":addition}]}),&empty,roots)?{return Ok(false);}
                    // May obtain an optional field only from the branch
                    // demonstrating presence; absence takes a separately
                    // synthesized alternative, never a historical default.
                    let present=key_present(var(&local),k);
                    if !b.add("boolean",bind(&local,hole("record",&t),present.clone()),&empty,roots)?{return Ok(false);}
                    let branch=json!({"op":"if","condition":present,"then":get(var(&local),k),"else":hole("absent_alternative",&child)});
                    if !b.add(&child,bind(&local,hole("record",&t),branch),&empty,roots)?{return Ok(false);}
                }else if !b.add(&child,get(hole("source_record",&t),k),&empty,roots)?{return Ok(false);}
            }
        },
        Some("array")=>{
            let item=role(&shape["items"])?;
            // General collection lengths follow the original contract.
            // A fixed-length schema can still be transferred or mapped
            // from an exact observed source, never claimed by a free concat.
            if shape["length"].is_null(){
                if !b.add(&t,json!({"op":"array","items":[]}),&empty,roots)?||
                   !b.add(&t,json!({"op":"array","items":[hole("element",&item)]}),&empty,roots)?||
                   !b.add(&t,json!({"op":"concat","args":[hole("left",&t),hole("right",&t)]}),&empty,roots)?{return Ok(false);}
            }
        },
        Some("union")=>{
            for option in shape["options"].as_array().ok_or("E_TYPE: structural alternative definitions")?{
                let child=role(option)?;
                if child==t{continue;}
                // The particular alternative supplies an ordinary typed
                // value, checked by the actual union contract at every
                // lowered source invocation.
                if !b.add(&t,hole("alternative",&child),&empty,roots)?{return Ok(false);}
                let namespace=digest("control.repository.structural-interface-alternative",&json!([shape,option]))?;
                let local=format!("__structural_union_{}",&namespace[..24]);
                match repository_observed_port_guard::condition_for_shape(option,var(&local),&namespace[..24]){
                    Ok(check)=>{
                        if !b.add("boolean",bind(&local,hole("source_alternative",&t),check.clone()),&empty,roots)?{return Ok(false);}
                        let branch=json!({"op":"if","condition":check,"then":var(&local),"else":hole("different_alternative",&child)});
                        if !b.add(&child,bind(&local,hole("source_alternative",&t),branch),&empty,roots)?{return Ok(false);}
                    },
                    Err(e) if e.starts_with("E_TYPE")||e.starts_with("E_RESOURCE")=>{},
                    Err(e)=>return Err(e),
                }
            }
        },
        _=>return Ok(true),
    }
    b.add(&t,json!({"op":"if","condition":hole("condition","boolean"),"then":hole("successful_branch",&t),"else":hole("alternative_branch",&t)}),&empty,roots)
}

/// A source family is not selected by vocabulary or by matching whole record
/// names. The exact original argument and result contracts are linked as
/// independently constructible roles. Multiple original language closures
/// can form new, intermediate, nested source mechanisms by ordinary search.
fn donor_rule(d:&Donor,b:&mut Builder<'_>)->Result<bool,String>{
    let argument=donor_input_contract(d);let input_role=role(&argument)?;let output_role=role(&d.return_shape)?;
    let roots=BTreeSet::from([d.root.clone(),donor_root(d)]);
    // A broad acquired `any` production can also fit a nominal search
    // hole. Therefore enforce the *actual* source interface at this new
    // typed call boundary even where the old generic route skips its guard.
    // This retains exact source identity instead of inventing a donor.
    let expression=repository_observed_port_guard::guarded_call(&d.pin,&d.entry,&argument,&d.return_shape,hole("original_argument",&input_role))?;
    b.add(&output_role,expression,&BTreeMap::new(),&roots)
}

/// Typed cross-schema collection transformation. The item role belongs to
/// the source list; a target item may be built from it, from other source
/// calls and from other project inputs. Intermediate layouts are productive.
fn map_rule(source:&Schema,target:&Schema,b:&mut Builder<'_>)->Result<bool,String>{
    let a=&source.shape;let z=&target.shape;
    if a["kind"]!="array"||z["kind"]!="array"{return Ok(true);}
    if z["length"].is_number()&&a["length"]!=z["length"]{return Ok(true);}
    let input=role(a)?;let output=role(z)?;let item_ty=role(&a["items"])?;let target_ty=role(&z["items"])?;
    let namespace=digest("control.repository.structural-sequence-mapping",&json!([a,z]))?;
    let item=format!("__structural_item_{}",&namespace[..20]);let index=format!("__structural_index_{}",&namespace[..20]);
    let scope=BTreeMap::from([(item.clone(),item_ty.clone()),(index.clone(),"integer".into())]);
    let roots=source.roots.union(&target.roots).cloned().collect::<BTreeSet<_>>();
    for(name,ty)in &scope{if !b.add(ty,var(name),&BTreeMap::from([(name.clone(),ty.clone())]),&roots)?{return Ok(false);}}
    let body=json!({"$hole":"constructed_element","type":target_ty,"bind":scope});
    b.add(&output,json!({"op":"map","value":hole("source_sequence",&input),"itemName":item,"indexName":index,"body":body}),&BTreeMap::new(),&roots)
}

pub(super) fn augment(prior:&Value,input:&Value,output:&Value,donors:&[Donor],source_root:&str,fit_pin:&str,steps:u64,memory:u64,cancel:&AtomicBool)->Result<(Value,Value),String>{
    let fit_root=format!("original-repository-observed-interface:{fit_pin}");
    let fit_roots=BTreeSet::from([source_root.to_owned(),fit_root]);
    let empty=BTreeMap::new();let mut schemas=BTreeMap::new();
    gather(input,&fit_roots,&mut schemas,cancel)?;gather(output,&fit_roots,&mut schemas,cancel)?;
    for d in donors{let roots=BTreeSet::from([d.root.clone(),donor_root(d)]);gather(&donor_input_contract(d),&roots,&mut schemas,cancel)?;gather(&d.return_shape,&roots,&mut schemas,cancel)?;}
    let mut builder=Builder{seen:prior["productions"].as_array().into_iter().flatten().filter_map(|v|v["id"].as_str().map(str::to_owned)).collect(),rows:vec![],steps:0,bytes:0,max_steps:steps,max_bytes:memory,deferred:false,cancel};
    let input_role=role(input)?;let output_role=role(output)?;
    // Keep existing generic productions operative for compatibility and
    // competing hypotheses; use a single bridge for the requested result.
    // Do not alter the start type of a resumed existing search.
    let input_added=builder.add(&input_role,json!({"op":"input","path":""}),&empty,&fit_roots)?;
    if output_role!=grammar_type(output){let _=builder.add(&grammar_type(output),hole("typed_original_result",&output_role),&empty,&fit_roots)?;}
    let mut ordered=schemas.values().collect::<Vec<_>>();
    ordered.sort_by_key(|s|(std::cmp::Reverse(s.shape==*output),std::cmp::Reverse(s.shape==*input),s.shape.to_string()));
    let mut examined_schemas=0usize;let mut examined_donors=0usize;let mut examined_maps=0usize;let mut unavailable_donors=vec![];
    // Prior exact productions consume no new construction allowance on a
    // renewed grant. Source callable producers first, so an unavailable
    // schema never causes the rest of the original donor catalog to vanish.
    if input_added&&!builder.deferred{
        for d in donors{match donor_rule(d,&mut builder){Ok(true)=>examined_donors+=1,Ok(false)=>break,Err(e) if e.starts_with("E_TYPE")||e.starts_with("E_RESOURCE")=>{unavailable_donors.push(json!({"sourceRoot":d.root,"sourceSymbol":d.symbol,"reason":e}));examined_donors+=1;},Err(e)=>return Err(e)}}
    }
    if !builder.deferred{for s in &ordered{if !schema_rules(s,&mut builder)?{break;}examined_schemas+=1;}}
    let arrays=ordered.iter().copied().filter(|s|s.shape["kind"]=="array").collect::<Vec<_>>();
    if !builder.deferred{
        'pairs:for diag in 0..arrays.len().saturating_mul(2){for i in 0..=diag{let j=diag-i;if i>=arrays.len()||j>=arrays.len(){continue;}if !map_rule(arrays[i],arrays[j],&mut builder)?{break 'pairs;}examined_maps+=1;}}
    }
    let complete=!builder.deferred&&examined_schemas==schemas.len()&&examined_donors==donors.len()&&examined_maps==arrays.len().saturating_mul(arrays.len());
    let report=json!({"actualStructuralInterfaceCount":schemas.len(),"actualStructuralInterfacesExamined":examined_schemas,"actualSourceCallableContractsExamined":examined_donors,"actualUnavailableSourceCallableContracts":unavailable_donors,"actualSequenceMappingsExamined":examined_maps,"actualPossibleSequenceMappings":arrays.len().saturating_mul(arrays.len()),"actualNewStructuralProductions":builder.steps,"actualNewStructuralProductionBytes":builder.bytes,"actualStructuralInterfaceInventoryIncomplete":!complete,"actualOriginalIndependentEvaluationOpened":false,"structuralRoleNamesAreConstructionHypothesesNotBehavioralEvidence":true});
    let mut grammar=prior.clone();grammar["productions"].as_array_mut().ok_or("E_SCHEMA: structural composition grammar")?.extend(builder.rows);
    Ok((grammar,report))
}
