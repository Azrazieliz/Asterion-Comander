//! Invent a runtime linear-system algorithm from original source equations
//! whose coefficients are themselves arbitrary input-dependent executable
//! mechanisms. Static affine elimination cannot choose pivots for these
//! systems. Derive a problem-specific coefficient inventory, fraction-free
//! runtime elimination, exact integer back-substitution and structured
//! output reconstruction. Original postconditions remain the authority.
//! No examples, prebuilt application domain, or candidate execution needed.
use super::*;

#[derive(Clone)]struct Form{coefficients:BTreeMap<String,Value>,residual:Value}
#[derive(Clone)]struct Row{coefficients:BTreeMap<String,Value>,rhs:Value,original:Value}
fn int(op:&str,a:Value,z:Value)->Value{
    if let(Some(x),Some(y))=(a["value"].as_i64().filter(|_|a["op"]=="const"),z["value"].as_i64().filter(|_|z["op"]=="const")){
        let reduced=match op{"add"=>x.checked_add(y),"sub"=>x.checked_sub(y),"mul"=>x.checked_mul(y),_=>None};if let Some(v)=reduced{return cn(json!(v));}
    }
    let zero=cn(json!(0));let one=cn(json!(1));
    if (op=="add"||op=="sub")&&z==zero||op=="mul"&&z==one{return a;}
    if op=="add"&&a==zero||op=="mul"&&a==one{return z;}
    if op=="mul"&&(a==zero||z==zero){return zero;}
    json!({"op":"integer","operator":op,"args":[a,z]})
}
fn compare(op:&str,a:Value,z:Value)->Value{json!({"op":"compare","operator":op,"args":[a,z]})}
fn at(v:Value,i:Value)->Value{json!({"op":"at","value":v,"key":i})}
fn len(v:Value)->Value{json!({"op":"length","value":v})}
fn concat(values:Vec<Value>)->Value{json!({"op":"concat","args":values})}
fn singleton(v:Value)->Value{json!({"op":"array","items":[v]})}
fn record(rows:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":rows.into_iter().collect::<BTreeMap<_,_>>()})}
fn bind(rows:Vec<(&str,Value)>,body:Value)->Value{json!({"op":"let","bindings":rows.into_iter().map(|(n,v)|json!({"name":n,"value":v})).collect::<Vec<_>>(),"body":body})}
fn choose(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn assert(condition:Value,code:&str,value:Value)->Value{json!({"op":"assert","condition":condition,"code":code,"value":value})}
fn range(end:Value)->Value{json!({"op":"range","start":cn(json!(0)),"end":end})}
fn def(body:Value)->Value{json!({"parameters":["matrix_packet"],"body":body})}
fn call(name:&str,args:Value)->Value{json!({"op":"call","name":name,"args":[args]})}
fn known(expr:&Value)->bool{!source_dependent(expr,false)}
fn scale(mut form:Form,k:Value)->Form{
    for value in form.coefficients.values_mut(){*value=int("mul",value.clone(),k.clone());}
    form.coefficients.retain(|_,v|*v!=cn(json!(0)));form.residual=int("mul",form.residual,k);form
}
fn sum(a:Form,z:Form,subtract:bool)->Form{
    let op=if subtract{"sub"}else{"add"};let mut coefficients=a.coefficients;
    for(k,v)in z.coefficients{let old=coefficients.remove(&k).unwrap_or_else(||cn(json!(0)));let value=int(op,old,v);if value!=cn(json!(0)){coefficients.insert(k,value);}}
    Form{coefficients,residual:int(op,a.residual,z.residual)}
}
fn linear(expr:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<Form>>{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original input-dependent matrix derivation".into());}b.spend(1,1)?;
    if let Some(path)=output_path(expr){return Ok(Some(Form{coefficients:BTreeMap::from([(path,cn(json!(1)))]),residual:cn(json!(0))}));}
    if known(expr){return Ok(Some(Form{coefficients:BTreeMap::new(),residual:expr.clone()}));}
    if expr["op"]!="integer"{return Ok(None);}
    let Some(args)=expr["args"].as_array().filter(|a|a.len()==2)else{return Ok(None);};
    match expr["operator"].as_str(){
        Some("add"|"sub")=>{let(Some(a),Some(z))=(linear(&args[0],b,c)?,linear(&args[1],b,c)?)else{return Ok(None);};Ok(Some(sum(a,z,expr["operator"]=="sub")))},
        Some("mul") if known(&args[0])=>Ok(linear(&args[1],b,c)?.map(|f|scale(f,args[0].clone()))),
        Some("mul") if known(&args[1])=>Ok(linear(&args[0],b,c)?.map(|f|scale(f,args[1].clone()))),
        _=>Ok(None),
    }
}
fn conjuncts<'a>(v:&'a Value,out:&mut Vec<&'a Value>){if v["op"]=="and"{if let Some(items)=v["items"].as_array(){for x in items{conjuncts(x,out);}return;}}out.push(v);}
fn row(expr:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<Row>>{
    if expr["op"]!="compare"||expr["operator"]!="eq"{return Ok(None);}
    let Some(args)=expr["args"].as_array().filter(|a|a.len()==2)else{return Ok(None);};
    let(Some(a),Some(z))=(linear(&args[0],b,c)?,linear(&args[1],b,c)?)else{return Ok(None);};
    let rhs=int("sub",z.residual.clone(),a.residual.clone());let difference=sum(a,z,true);
    if difference.coefficients.is_empty(){return Ok(None);}
    Ok(Some(Row{coefficients:difference.coefficients,rhs,original:expr.clone()}))
}
fn leaves(path:&str,shape:&Value,columns:&mut BTreeSet<String>,b:&mut Budget,c:&AtomicBool)->R<bool>{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original dynamic linear result shape".into());}b.spend(1,1)?;
    match shape["kind"].as_str(){
        Some("integer")=>{columns.insert(path.into());Ok(true)},
        Some("record")=>{let Some(fields)=shape["fields"].as_object()else{return Ok(false);};for(k,v)in fields{if source_projection::record_field_optional(shape,k)||!leaves(&format!("{path}/{}",esc(k)),v,columns,b,c)?{return Ok(false);}}Ok(true)},
        Some("array")=>{let Some(n)=shape["length"].as_u64()else{return Ok(false);};for i in 0..n{if !leaves(&format!("{path}/{i}"),&shape["items"],columns,b,c)?{return Ok(false);}}Ok(true)},
        _=>Ok(false),
    }
}
fn output(path:&str,shape:&Value,columns:&[String],solution:Value)->Option<Value>{
    Some(match shape["kind"].as_str()?{
        "integer"=>at(solution,cn(json!(columns.iter().position(|v|v==path)?))),
        "record"=>json!({"op":"record","fields":shape["fields"].as_object()?.iter().map(|(k,v)|Some((k.clone(),output(&format!("{path}/{}",esc(k)),v,columns,solution.clone())?))).collect::<Option<BTreeMap<_,_>>>()?}),
        "array"=>json!({"op":"array","items":(0..shape["length"].as_u64()?).map(|i|output(&format!("{path}/{i}"),&shape["items"],columns,solution.clone())).collect::<Option<Vec<_>>>()?}),
        _=>return None,
    })
}
/// Produce one elimination step over arbitrary runtime source coefficients.
/// The next pivot is chosen from the retained rows, so an input-dependent
/// zero on the original diagonal is not mistaken for an incompatible task.
fn eliminate_step()->Value{
    let packet=variable("matrix_packet");let rows=get(packet.clone(),"/remaining");let column=get(packet.clone(),"/column");let pivots=get(packet.clone(),"/pivots");
    let pivot_candidates=json!({"op":"filter","value":range(len(rows.clone())),"itemName":"matrix_row_index","indexName":"matrix_candidate_index","body":compare("ne",at(get(at(rows.clone(),variable("matrix_row_index")),"/coefficients"),column.clone()),cn(json!(0)))});
    let pivot_index=assert(compare("gt",len(variable("matrix_possible_pivots")),cn(json!(0))),"E_ORIGINAL_SOURCE_DYNAMIC_LINEAR_RANK_UNRESOLVED",at(variable("matrix_possible_pivots"),cn(json!(0))));
    let pivot=at(rows.clone(),variable("matrix_pivot_index"));let pcoeff=at(get(variable("matrix_pivot"),"/coefficients"),column.clone());
    let nonpivot=json!({"op":"filter","value":range(len(rows.clone())),"itemName":"matrix_other_index","indexName":"matrix_other_position","body":compare("ne",variable("matrix_other_index"),variable("matrix_pivot_index"))});
    let selected=at(rows,variable("matrix_remaining_index"));let rcoeff=at(get(variable("matrix_equation"),"/coefficients"),column);
    // Fraction-free row replacement: p*C - r*P. Avoid multiplying a row
    // whose pivot coefficient is already zero. Checked native arithmetic
    // intentionally reports representation overflow instead of truncating.
    let transformed_coefficients=json!({"op":"map","value":get(variable("matrix_equation"),"/coefficients"),"itemName":"matrix_old_coefficient","indexName":"matrix_coefficient_index","body":int("sub",int("mul",variable("matrix_pivot_coefficient"),variable("matrix_old_coefficient")),int("mul",variable("matrix_row_coefficient"),at(get(variable("matrix_pivot"),"/coefficients"),variable("matrix_coefficient_index"))))});
    let transformed_rhs=int("sub",int("mul",variable("matrix_pivot_coefficient"),get(variable("matrix_equation"),"/rhs")),int("mul",variable("matrix_row_coefficient"),get(variable("matrix_pivot"),"/rhs")));
    let transformed=choose(compare("eq",variable("matrix_row_coefficient"),cn(json!(0))),variable("matrix_equation"),record(vec![("coefficients",transformed_coefficients),("rhs",transformed_rhs)]));
    let remaining=json!({"op":"map","value":nonpivot,"itemName":"matrix_remaining_index","indexName":"matrix_remaining_position","body":bind(vec![("matrix_equation",selected),("matrix_row_coefficient",rcoeff)],transformed)});
    bind(vec![("matrix_possible_pivots",pivot_candidates),("matrix_pivot_index",pivot_index),("matrix_pivot",pivot),("matrix_pivot_coefficient",pcoeff)],record(vec![("remaining",remaining),("pivots",concat(vec![pivots,singleton(variable("matrix_pivot"))]))]))
}
fn solve_step(count:usize)->Value{
    let packet=variable("matrix_packet");let column=get(packet.clone(),"/column");let pivot=at(get(packet.clone(),"/pivots"),column.clone());let solution=get(packet,"/solution");
    // Only columns strictly after the pivot have already been solved. Use
    // those actual values and the original source-derived row in the sum.
    let sum=json!({"op":"fold","value":range(cn(json!(count))),"initial":cn(json!(0)),"itemName":"matrix_sum_index","indexName":"matrix_sum_position","accumulatorName":"matrix_sum","body":choose(compare("gt",variable("matrix_sum_index"),column.clone()),int("add",variable("matrix_sum"),int("mul",at(get(variable("matrix_selected_equation"),"/coefficients"),variable("matrix_sum_index")),at(solution.clone(),variable("matrix_sum_index")))),variable("matrix_sum"))});
    let numerator=int("sub",get(variable("matrix_selected_equation"),"/rhs"),sum);let denominator=at(get(variable("matrix_selected_equation"),"/coefficients"),column.clone());
    let solved=assert(compare("ne",variable("matrix_denominator"),cn(json!(0))),"E_ORIGINAL_SOURCE_DYNAMIC_LINEAR_RANK_UNRESOLVED",assert(compare("eq",int("rem",variable("matrix_numerator"),variable("matrix_denominator")),cn(json!(0))),"E_ORIGINAL_SOURCE_DYNAMIC_LINEAR_NONINTEGRAL",int("div",variable("matrix_numerator"),variable("matrix_denominator"))));
    let updated=json!({"op":"map","value":solution,"itemName":"matrix_old_solution","indexName":"matrix_solution_index","body":choose(compare("eq",variable("matrix_solution_index"),column),variable("matrix_new_solution"),variable("matrix_old_solution"))});
    bind(vec![("matrix_selected_equation",pivot),("matrix_numerator",numerator),("matrix_denominator",denominator),("matrix_new_solution",solved)],updated)
}

/// The symbolic rows and complete output inventory are acquired from the
/// original source. All runtime code is generated as a new checked-native
/// algorithm with three independently lowerable callable boundaries. The
/// source contract caller still wraps it with its untouched full predicate.
pub(super) fn construct(symbolic:&Value,shape:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,BTreeMap<String,Value>,Value)>>{
    let mut columns=BTreeSet::new();if !leaves("/output",shape,&mut columns,b,c)?||columns.is_empty(){return Ok(None);}
    let columns=columns.into_iter().collect::<Vec<_>>();let set=columns.iter().cloned().collect::<BTreeSet<_>>();let mut clauses=vec![];conjuncts(symbolic,&mut clauses);let mut rows=vec![];
    for clause in clauses{if let Some(r)=row(clause,b,c)?{if r.coefficients.keys().all(|k|set.contains(k)){rows.push(r);}}}
    if rows.len()<columns.len()||columns.iter().any(|k|!rows.iter().any(|r|r.coefficients.contains_key(k))){return Ok(None);}
    // Do not duplicate existing constant-coefficient affine construction.
    // A genuinely input-dependent coefficient is the new mechanism's reason
    // for existence, including original linked source calculations in it.
    if !rows.iter().flat_map(|r|r.coefficients.values()).any(|x|x["op"]!="const"){return Ok(None);}
    let n=columns.len();let source_id=digest("control.original-dynamic-coefficient-linear-system",&json!([symbolic,shape]))?;
    let prefix=format!("predicate_dynamic_matrix_{}",&source_id[..20]);let matrix=format!("{prefix}_coefficients");let eliminate=format!("{prefix}_elimination");let solve=format!("{prefix}_back_substitution");
    let mut matrix_rows=vec![];for r in &rows{let mut coefficients=vec![];for k in &columns{b.spend(1,1)?;let coeff=r.coefficients.get(k).cloned().unwrap_or_else(||cn(json!(0)));let Some(expression)=rewrite(&coeff,&BTreeMap::new())else{return Ok(None);};coefficients.push(expression);}let Some(rhs)=rewrite(&r.rhs,&BTreeMap::new())else{return Ok(None);};matrix_rows.push(record(vec![("coefficients",json!({"op":"array","items":coefficients})),("rhs",rhs)]));}
    let matrix_body=json!({"op":"array","items":matrix_rows});
    // The coefficient mechanism is passed the exact public input by its
    // caller. Rebind input projections to its explicit parameter rather
    // than allowing a nested callable to depend on ambient global state.
    fn rebind(v:&Value)->Value{if v["op"]=="const"{return v.clone();}if v["op"]=="input"{return get(variable("matrix_packet"),v["path"].as_str().unwrap_or(""));}match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),if v["op"]=="match"&&k=="pattern"{x.clone()}else{rebind(x)})).collect()),Value::Array(a)=>Value::Array(a.iter().map(rebind).collect()),_=>v.clone()}}
    let functions=BTreeMap::from([(matrix.clone(),def(rebind(&matrix_body))),(eliminate.clone(),def(eliminate_step())),(solve.clone(),def(solve_step(n)))]);
    let state=variable("matrix_elimination_state");let index=variable("matrix_column");let initial=record(vec![("remaining",call(&matrix,reference(""))),("pivots",cn(json!([])))]);
    let elimination=json!({"op":"iterate","stateName":"matrix_elimination_state","indexName":"matrix_column","initial":initial,"maximum":cn(json!(n)),"condition":compare("lt",index.clone(),cn(json!(n))),"body":call(&eliminate,record(vec![("remaining",get(state.clone(),"/remaining")),("pivots",get(state,"/pivots")),("column",index)]))});
    let pivots=get(get(variable("matrix_eliminated"),"/state"),"/pivots");
    let solution_initial=json!({"op":"map","value":range(cn(json!(n))),"itemName":"matrix_empty_item","indexName":"matrix_empty_index","body":cn(json!(0))});
    let solution=json!({"op":"iterate","stateName":"matrix_solution_state","indexName":"matrix_back_ordinal","initial":solution_initial,"maximum":cn(json!(n)),"condition":compare("lt",variable("matrix_back_ordinal"),cn(json!(n))),"body":call(&solve,record(vec![("pivots",pivots),("solution",variable("matrix_solution_state")),("column",int("sub",cn(json!(n-1)),variable("matrix_back_ordinal")))]))});
    let Some(result)=output("/output",shape,&columns,get(variable("matrix_solved"),"/state"))else{return Ok(None);};
    let body=bind(vec![("matrix_eliminated",elimination),("matrix_solved",assert(get(variable("matrix_eliminated"),"/complete"),"E_ORIGINAL_SOURCE_DYNAMIC_LINEAR_ELIMINATION_INCOMPLETE",solution))],assert(get(variable("matrix_solved"),"/complete"),"E_ORIGINAL_SOURCE_DYNAMIC_LINEAR_BACKSUBSTITUTION_INCOMPLETE",result));
    let report=json!({"actualOriginalInputDependentCoefficientSystemIdentity":source_id,"actualSourceOutputMatrixColumns":columns,"actualOriginalMatrixEquationRows":rows.iter().map(|r|json!({"actualEntailedOriginalSourceEquation":r.original,"actualDerivedSymbolicCoefficientExpressions":r.coefficients,"actualDerivedOriginalRightHandSide":r.rhs})).collect::<Vec<_>>(),"actualNewRuntimeAlgorithmModules":[matrix,eliminate,solve],"actualInputDependentRuntimePivotSelection":true,"actualFractionFreeIntegerElimination":true,"actualIntegralBackSubstitutionRequired":true,"actualUnderconstrainedOrSingularInputRemainsExplicitFailure":true,"actualNativeCheckedArithmeticOverflowUnresolved":true,"actualFullOriginalPredicateStillRequired":true,"actualOriginalIndependentEvaluationOpened":false,"actualCandidateInvokedDuringConstruction":false});
    b.memory(&json!([body,functions,report]))?;Ok(Some((body,functions,report)))
}
