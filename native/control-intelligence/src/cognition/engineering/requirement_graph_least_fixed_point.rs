//! Construct a least fixed point from exact original finite product domains
//! and source-derived monotonicity, rather than inventing a public initial
//! state or asking for an arbitrary iteration cap. Dynamic guards preserve
//! actual source result domains and ascending progression. Unknown operator
//! semantics never establish a monotone recurrence.
use super::*;

#[derive(Clone,Copy,PartialEq,Eq)]enum Relation{Independent,Monotone,Unresolved}
fn merge(values:impl IntoIterator<Item=Relation>)->Relation{let mut result=Relation::Independent;for v in values{match v{Relation::Unresolved=>return v,Relation::Monotone=>result=v,Relation::Independent=>{}}}result}
fn const_bool(v:&Value)->Option<bool>{(v["op"]=="const").then(||v["value"].as_bool()).flatten()}
fn boolean_form(v:&Value)->bool{matches!(v["op"].as_str(),Some("and"|"or"|"not"|"compare"))||const_bool(v).is_some()}
fn const_nonnegative(v:&Value)->bool{v["op"]=="const"&&v["value"].as_i64().is_some_and(|n|n>=0)}
fn dependent_path(path:&str,fields:&BTreeSet<String>)->bool{
 if path.is_empty(){return !fields.is_empty();}let Some(first)=path.strip_prefix('/').and_then(|p|p.split('/').next())else{return true;};fields.contains(&first.replace("~1","/").replace("~0","~"))
}
/// Analyze an unrolled actual native source expression. Structural product
/// projections, positive Boolean connectives and suitably oriented numeric
/// operators preserve the lattice ordering. Input-invariant computations
/// may be complex but do not change as feedback values grow.
fn monotonic(v:&Value,fields:&BTreeSet<String>,env:&BTreeMap<String,Relation>,b:&mut Budget,c:&AtomicBool)->R<Relation>{
 abort(b,c)?;
 let Some(op)=v["op"].as_str()else{if let Some(a)=v.as_array(){let rows=a.iter().map(|x|monotonic(x,fields,env,b,c)).collect::<R<Vec<_>>>()?;return Ok(merge(rows));}if let Some(o)=v.as_object(){let rows=o.values().map(|x|monotonic(x,fields,env,b,c)).collect::<R<Vec<_>>>()?;return Ok(merge(rows));}return Ok(Relation::Independent);};
 if op=="const"{return Ok(Relation::Independent);}if op=="input"{return Ok(if dependent_path(v["path"].as_str().unwrap_or(""),fields){Relation::Monotone}else{Relation::Independent});}
 if op=="var"{return Ok(env.get(v["name"].as_str().unwrap_or("")).copied().unwrap_or(Relation::Unresolved));}
 if op=="let"{let mut local=env.clone();let mut relations=vec![];for row in v["bindings"].as_array().into_iter().flatten(){let name=row["name"].as_str().ok_or("E_SCOPE: original feedback lexical binding")?;let relation=monotonic(&row["value"],fields,&local,b,c)?;local.insert(name.into(),relation);relations.push(relation);}relations.push(monotonic(&v["body"],fields,&local,b,c)?);return Ok(merge(relations));}
 // A min/max expressed by an ordinary source comparison and selection is
 // monotone jointly in both operands even though the comparison alone is
 // not monotone jointly. Derive the operation from the actual source tree.
 if op=="if"&&v["condition"]["op"]=="compare"&&matches!(v["condition"]["operator"].as_str(),Some("lt"|"le"|"gt"|"ge")){if let Some(args)=v["condition"]["args"].as_array().filter(|r|r.len()==2){if (&v["then"]==&args[0] && &v["else"]==&args[1])||(&v["then"]==&args[1] && &v["else"]==&args[0]){return Ok(merge([monotonic(&args[0],fields,env,b,c)?,monotonic(&args[1],fields,env,b,c)?]));}}}

 if matches!(op,"map"|"fold"){
  let value=monotonic(&v["value"],fields,env,b,c)?;let mut local=env.clone();local.insert(v["itemName"].as_str().unwrap_or("item").into(),value);
  local.insert(v["indexName"].as_str().unwrap_or("index").into(),Relation::Independent);
  let seed=if op=="fold"{let state=monotonic(&v["initial"],fields,env,b,c)?;let acc=v["accumulatorName"].as_str().unwrap_or("acc");if value==Relation::Independent&&state==Relation::Independent{local.insert(acc.into(),Relation::Independent);let constant_body=monotonic(&v["body"],fields,&local,b,c)?;if constant_body==Relation::Independent{return Ok(Relation::Independent);}}
   local.insert(acc.into(),Relation::Monotone);state}else{Relation::Independent};
  let body=monotonic(&v["body"],fields,&local,b,c)?;
  // A feedback-dependent collection may be mapped only when its input
  // cardinality is already part of a finite product domain. A fold whose
  // recurrence is monotone in the accumulator and item preserves order.
  return Ok(merge([value,seed,body]));
 }
 let Some(obj)=v.as_object()else{return Ok(Relation::Unresolved);};
 let mut parts=BTreeMap::new();for(k,x)in obj{if k!="op"{parts.insert(k.as_str(),monotonic(x,fields,env,b,c)?);}}
 let overall=merge(parts.values().copied());if overall!=Relation::Monotone{return Ok(overall);}
 let rel=|key:&str|parts.get(key).copied().unwrap_or(Relation::Independent);
 let arg=|i:usize|v["args"].get(i);
 // Fixed structural record/array construction and projections preserve
 // the product ordering. Indexed selection must not change its index.
 let valid=match op{
  "record"|"array"|"and"|"or"=>true,
  "get"=>v.get("default").is_none()&&v["path"].is_string(),
  "at"=>rel("key")==Relation::Independent,
  "source.value" if v["operator"]=="index"=>if let Some(index)=arg(1){monotonic(index,fields,env,b,c)?==Relation::Independent}else{false},
  "if"=>{let condition=rel("condition");condition==Relation::Independent||v["then"]==v["else"]||const_bool(&v["then"])==Some(true)&&const_bool(&v["else"])==Some(false)},
  "assert"=>rel("condition")==Relation::Independent,
  "integer"=>{let Some((a,z))=arg(0).zip(arg(1))else{return Ok(Relation::Unresolved);};let left=monotonic(a,fields,env,b,c)?;let right=monotonic(z,fields,env,b,c)?;match v["operator"].as_str(){Some("add")=>true,Some("sub")=>right==Relation::Independent,Some("mul")=>left==Relation::Independent&&const_nonnegative(a)||right==Relation::Independent&&const_nonnegative(z),_=>false}},
  "compare"=>{let Some((a,z))=arg(0).zip(arg(1))else{return Ok(Relation::Unresolved);};let left=monotonic(a,fields,env,b,c)?;let right=monotonic(z,fields,env,b,c)?;match v["operator"].as_str(){Some("ge"|"gt")=>left==Relation::Monotone&&right==Relation::Independent,Some("le"|"lt")=>right==Relation::Monotone&&left==Relation::Independent,Some("eq")=>left==Relation::Monotone&&boolean_form(a)&&const_bool(z)==Some(true)||right==Relation::Monotone&&boolean_form(z)&&const_bool(a)==Some(true),Some("ne")=>left==Relation::Monotone&&boolean_form(a)&&const_bool(z)==Some(false)||right==Relation::Monotone&&boolean_form(z)&&const_bool(a)==Some(false),_=>false}},
  _=>false
 };
 Ok(if valid{Relation::Monotone}else{Relation::Unresolved})
}
/// A shape defines a finite product domain and its exact mathematical
/// bottom. No neutral value is inferred from a semantic word or sample.
fn lattice(shape:&Value,least:bool,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,u128)>>{
 abort(b,c)?;
 Ok(match shape["kind"].as_str(){
  Some("boolean")=>Some((json!(!least),1)),
  Some("integer"|"unsignedInteger")=>{let unsigned=shape["kind"]=="unsignedInteger";if unsigned&&shape["maximum"].as_i64().is_none(){return Ok(None);}let lo=shape["minimum"].as_i64().unwrap_or(if unsigned{0}else{i64::MIN});let hi=shape["maximum"].as_i64().unwrap_or(i64::MAX);if lo>hi{return Ok(None);}Some((json!(if least{lo}else{hi}),(hi as i128-lo as i128)as u128))},
  Some("record")=>{if shape["additional"]!=false{return Ok(None);}let Some(fields)=shape["fields"].as_object()else{return Ok(None);};let mut bottom=BTreeMap::new();let mut height=0u128;for(k,t)in fields{if source_projection::record_field_optional(shape,k){return Ok(None);}let Some((value,h))=lattice(t,least,b,c)?else{return Ok(None);};let Some(n)=height.checked_add(h)else{return Ok(None);};height=n;bottom.insert(k.clone(),value);}Some((json!(bottom),height))},
  Some("array")=>{let Some(n)=shape["length"].as_u64().and_then(|n|usize::try_from(n).ok())else{return Ok(None);};let Some((item,h))=lattice(&shape["items"],least,b,c)?else{return Ok(None);};let bytes=super::super::super::super::resident_bytes(&item)?.saturating_add(32).saturating_mul(n as u64).saturating_mul(3);if bytes>b.memory_limit()/8{return Err("E_RESOURCE: original finite product bottom allocation".into());}let Some(height)=h.checked_mul(n as u128)else{return Ok(None);};Some((json!(vec![item;n]),height))},
  _=>None
 })
}
fn input_dependencies(binding:&Binding,region:&BTreeSet<usize>)->R<bool>{
 let deps=super::dependencies(binding);if deps.is_disjoint(region){return Ok(false);}
 match binding{Binding::Adapted(_)=>Ok(true),Binding::Invented{expression,..}=>{
  // The acquired exact original producer projection is a monotone product
  // mapping; a learned arbitrary adapter requires its own separate proof.
  fn projection(v:&Value)->bool{if v["op"]=="get"&&v.get("default").is_none(){return projection(&v["value"]);}v["op"]=="var"&&v["name"].as_str().is_some_and(|n|n.starts_with("graph_stage_"))}
  if projection(expression){Ok(true)}else{Err("Original recurrent interface contains an unproved nonmonotone adapter".into())}
 },Binding::Public(_)=>Ok(false)}
}
pub(super) fn derive(control:&Control,selected:&Selection,regions:&[Vec<usize>],assignment:&Assignment,b:&mut Budget,c:&AtomicBool)->R<Seeds>{
 let least=control.extremum.ok_or("E_INTEGRITY: original extremal fixed-point direction")?;let mut fields=BTreeMap::new();let mut shapes=BTreeMap::new();let mut certificates=Vec::new();let mut max_height=0u128;
 for region in regions.iter().filter(|r|recursive(r,&assignment.edges)){let members=region.iter().copied().collect::<BTreeSet<_>>();let mut height=0u128;
  for i in region{let source=selected.choices[*i].as_ref().ok_or("E_INTEGRITY: original finite recurrent source component")?;let Some((bottom,h))=lattice(&source.output,least,b,c)?else{return Err("Original extremal fixed-point source output is not an established finite ordered product domain".into());};height=height.checked_add(h).ok_or("E_RESOURCE: original finite product lattice height representation")?;
   let mut dependent=BTreeSet::new();for(name,binding)in &assignment.arguments[*i]{if input_dependencies(binding,&members)?{dependent.insert(name.clone());}}
   // All feedback-dependent argument roles must themselves be ordered
   // products or ordinary scalar domains, and cannot use arbitrary lists
   // whose cardinality changes under source projection.
   for name in &dependent{let shape=&source.input["fields"][name];if !ordered_input(shape){return Err("Original feedback argument lacks an established product ordering".into());}}
   let Some(symbolic)=super::super::super::normalize_original_source(&source.program,b,c)?else{return Err("Original recurrent source semantics cannot yet be structurally normalized".into());};
   if monotonic(&symbolic,&dependent,&BTreeMap::new(),b,c)?==Relation::Unresolved{return Err("Original recurrent source mechanism does not have a supported monotone-order proof".into());}
   fields.insert(*i,cn(bottom.clone()));shapes.insert(*i,source.output.clone());
   certificates.push(json!({"actualOriginalSourceStage":i,"actualOriginalSourceMechanismDigest":source.identity,"actualOriginalSourceProgramDigest":digest("control.least-fixed-point-source-program",&source.program)?,"actualOriginalNormalizedSourceMonotonicityExpression":symbolic,"actualOriginalOrderedFeedbackInputRoles":dependent,"actualOriginalFiniteProductShape":source.output,"actualOriginalDerivedMathematicalExtremum":bottom,"actualOriginalMaximumStrictProgressSteps":h.to_string(),"actualSourceTotalityUniversallyEstablished":false,"actualRuntimeDomainAndAscendingChecksRequired":true}));
  }
  max_height=max_height.max(height);
 }
 if fields.is_empty(){return Err("No original least fixed-point source region".into());}let required=max_height.checked_add(1).ok_or("E_RESOURCE: original finite product stabilization height")?;
 let maximum=control.maximum.map_or(required,|n|required.min(n as u128));
 let quantum=maximum.min(i64::MAX as u128) as u64;
 let proof=json!({"actualOriginalLeastFixedPointSemanticsExplicitlyRequested":least,"actualOriginalGreatestFixedPointSemanticsExplicitlyRequested":!least,"actualOriginalMonotoneFiniteProductCertificates":certificates,"actualOriginalMathematicalMaximumEvaluationRounds":required.to_string(),"actualOriginalAppliedIterationBoundary":maximum.to_string(),"actualOriginalNativeIterationUsesExactResourceResumableQuantization":maximum>i64::MAX as u128,"actualOriginalIndependentOwnerMeaningEstablished":false,"actualExtremalFixedPointConditionalOnSuccessfulSourceDomainEvaluation":true});
 b.memory(&proof)?;Ok(Seeds{fields,public:assignment.public.clone(),max:cn(json!(quantum)),lattice_shapes:shapes,proof,extremum:Some(least),exact_rounds:Some(maximum)})
}
fn ordered_input(shape:&Value)->bool{match shape["kind"].as_str(){Some("boolean"|"integer")=>true,Some("unsignedInteger")=>shape["maximum"].as_i64().is_some(),Some("record")=>shape["additional"]==false&&shape["fields"].as_object().is_some_and(|fs|fs.iter().all(|(k,t)|!source_projection::record_field_optional(shape,k)&&ordered_input(t))),Some("array")=>shape["length"].as_u64().is_some()&&ordered_input(&shape["items"]),_=>false}}
fn cmp(op:&str,a:Value,z:Value)->Value{json!({"op":"compare","operator":op,"args":[a,z]})}
fn all(items:Vec<Value>)->Value{json!({"op":"and","items":items})}
fn any(items:Vec<Value>)->Value{json!({"op":"or","items":items})}
/// Runtime check of exact finite source domain and ascending order. This
/// prevents an incorrect source type or unexpected value from masquerading
/// as convergence. It does not silently coerce the source's produced value.
pub(super) fn guard(shape:&Value,old:Value,new:Value,depth:usize,least:bool)->R<Value>{Ok(match shape["kind"].as_str(){
 Some("boolean")=>all(vec![any(vec![eq(new.clone(),cn(json!(true))),eq(new.clone(),cn(json!(false)))]),any(vec![eq(old,cn(json!(!least))),eq(new,cn(json!(least)))])]),
 Some("integer"|"unsignedInteger")=>{let lo=shape["minimum"].as_i64().unwrap_or(if shape["kind"]=="unsignedInteger"{0}else{i64::MIN});let hi=shape["maximum"].as_i64().unwrap_or(i64::MAX);all(vec![eq(new.clone(),json!({"op":"integer","operator":"add","args":[new.clone(),cn(json!(0))]})),cmp("ge",new.clone(),cn(json!(lo))),cmp("le",new.clone(),cn(json!(hi))),cmp(if least{"ge"}else{"le"},new,old)])},
 Some("record")=>{let fields=shape["fields"].as_object().ok_or("E_INTEGRITY: original finite lattice field inventory")?;let reconstructed=rec(fields.keys().map(|k|(k.clone(),get(new.clone(),&format!("/{}",esc(k))))).collect());let mut conditions=vec![eq(new.clone(),reconstructed)];
  for(k,t)in fields{let path=format!("/{}",esc(k));conditions.push(guard(t,get(old.clone(),&path),get(new.clone(),&path),depth+1,least)?);}all(conditions)},
 Some("array")=>{let n=shape["length"].as_u64().ok_or("E_INTEGRITY: original finite lattice array cardinality")?;let index=format!("least_fixed_point_index_{depth}");let item=format!("least_fixed_point_item_{depth}");let acc=format!("least_fixed_point_valid_{depth}");let prior=json!({"op":"at","value":old,"key":var(&index)});let item_check=guard(&shape["items"],prior,var(&item),depth+1,least)?;
  all(vec![eq(json!({"op":"length","value":new}),cn(json!(n))),json!({"op":"fold","value":new,"itemName":item,"indexName":index,"accumulatorName":acc,"initial":cn(json!(true)),"body":all(vec![var(&acc),item_check])})])},
 _=>return Err("E_INTEGRITY: unsupported finite lattice runtime guard".into())})}
pub(super) fn progress(shape:&Value,old:&Value,new:&Value,least:bool)->bool{if !source_projection::matches_value_shape(shape,new).unwrap_or(false){return false;}match shape["kind"].as_str(){Some("boolean")=>old.as_bool().zip(new.as_bool()).is_some_and(|(a,z)|if least{!a||z}else{!z||a}),Some("integer"|"unsignedInteger")=>old.as_i64().zip(new.as_i64()).is_some_and(|(a,z)|if least{a<=z}else{z<=a}),Some("record")=>shape["fields"].as_object().is_some_and(|fs|fs.iter().all(|(k,t)|old.get(k).zip(new.get(k)).is_some_and(|(a,z)|progress(t,a,z,least)))),Some("array")=>old.as_array().zip(new.as_array()).is_some_and(|(a,z)|a.len()==z.len()&&a.iter().zip(z).all(|(a,z)|progress(&shape["items"],a,z,least))),_=>false}}


/// Native iterate has a signed scalar maximum. Express an arbitrary exact
/// finite lattice round boundary as base-Q digits and nested renewable
/// iterations, rather than truncating an owner/source count. All segments
/// stop immediately at the first established extremal fixed point.
pub(super) fn quantized_iteration(base:Value,rounds:u128,region:usize)->R<Value>{
 let q=i64::MAX as u128;if rounds==0{return Err("E_INTEGRITY: original fixed-point zero iteration boundary".into());}
 if rounds<=q{return Ok(base);}
 let mut digits=Vec::new();let mut left=rounds;while left>0{digits.push((left%q)as u64);left/=q;}
 let mut bindings=Vec::new();let initial=format!("extremal_region_{region}_quantum_initial");bindings.push(json!({"name":initial,"value":base["initial"]}));let mut previous=initial;
 for(power,digit)in digits.into_iter().enumerate().rev(){if digit==0{continue;}let mut nested=base.clone();nested["maximum"]=cn(json!(if power==0{digit}else{i64::MAX as u64}));
  for depth in 1..=power{let state=format!("extremal_region_{region}_quantum_{power}_{depth}_state");let index=format!("extremal_region_{region}_quantum_{power}_{depth}_index");nested["initial"]=var(&state);
   nested=json!({"op":"iterate","stateName":state,"indexName":index,"initial":cn(Value::Null),"maximum":cn(json!(if depth==power{digit}else{i64::MAX as u64})),"condition":{"op":"not","value":get(var(&state),"/converged")},"body":get(nested,"/state")});
  }
  nested["initial"]=var(&previous);let result=format!("extremal_region_{region}_quantum_{power}_result");let state=format!("extremal_region_{region}_quantum_{power}_final_state");bindings.push(json!({"name":result,"value":nested}));bindings.push(json!({"name":state,"value":get(var(&result),"/state")}));previous=state;
 }
 Ok(json!({"op":"let","bindings":bindings,"body":{"op":"record","fields":{"state":var(&previous),"complete":get(var(&previous),"/converged")}}}))
}

/// Ordinary natural typed source equations share this exact finite product
/// extremal architecture, without requiring pre-acquired empirical role
/// components or copying an output example into an initial state.
fn intrinsic_rewrite(v:&Value,state:&str)->R<Value>{if v["op"]=="const"{return Ok(v.clone());}if v["op"]=="input"{let p=v["path"].as_str().ok_or("E_SCOPE: original recurrent natural source role")?;if p=="/output"||p.starts_with("/output/"){return Ok(get(get(var(state),"/values"),p.strip_prefix("/output").unwrap_or("")));}if p=="/input"||p.starts_with("/input/"){return Ok(inp(p.strip_prefix("/input").unwrap_or("")));}return Err("E_SCOPE: unbound original natural recurrent source role".into());}Ok(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),intrinsic_rewrite(x,state)?))).collect::<R<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|intrinsic_rewrite(x,state)).collect::<R<Vec<_>>>()?),_=>v.clone()})}
pub(super) fn intrinsic(control:&Control,update:&Value,step_pre:&Value,input_shape:&Value,output_shape:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value)>>{let Some(least)=control.extremum else{return Ok(None);};if control.initial_requested||control.report_status{return Ok(None);}let Some((bottom,height))=lattice(output_shape,least,b,c)?else{return Ok(None);};let dependent=BTreeSet::from(["output".to_owned()]);if monotonic(update,&dependent,&BTreeMap::new(),b,c)?!=Relation::Monotone{return Ok(None);}let exact=height.checked_add(1).ok_or("E_RESOURCE: original natural finite product round boundary")?;let rounds=control.maximum.map_or(exact,|limit|exact.min(limit as u128));if rounds==0{return Ok(None);}
 let state="natural_extremal_feedback_state";let next="natural_extremal_feedback_next";let result="natural_extremal_feedback_iteration";let candidate=intrinsic_rewrite(update,state)?;let step=intrinsic_rewrite(step_pre,state)?;let value=rec(BTreeMap::from([("values".into(),var(next)),("converged".into(),eq(var(next),get(var(state),"/values")))]));let guarded=json!({"op":"assert","condition":guard(output_shape,get(var(state),"/values"),var(next),0,least)?,"code":"E_ORIGINAL_SOURCE_EXTREMAL_FIXED_POINT_DOMAIN_OR_MONOTONICITY_VIOLATION","value":value});let body=json!({"op":"assert","condition":step,"code":"E_ORIGINAL_RECURRENT_SOURCE_STEP_PRECONDITION_UNRESOLVED","value":{"op":"let","bindings":[{"name":next,"value":candidate}],"body":guarded}});let base=json!({"op":"iterate","stateName":state,"indexName":"natural_extremal_feedback_round","initial":rec(BTreeMap::from([("values".into(),cn(bottom.clone())),("converged".into(),cn(json!(false)))])),"maximum":cn(json!(rounds.min(i64::MAX as u128)as i64)),"condition":{"op":"not","value":get(var(state),"/converged")},"body":body});let iter=quantized_iteration(base,rounds,0)?;let p=program(json!({"op":"let","bindings":[{"name":result,"value":iter}],"body":{"op":"assert","condition":get(var(result),"/complete"),"code":"E_ORIGINAL_SOURCE_GRAPH_FIXED_POINT_NOT_REACHED","value":get(get(var(result),"/state"),"/values")}}),&BTreeMap::new());analysis::pure_closed(&p)?;
 let evidence=json!({"actualOriginalExtremalFixedPointControlSpan":control.span,"actualControlSpanRelativeToExactOriginalControlClause":true,"actualOriginalFixedPointDirection":if least{"least"}else{"greatest"},"actualOriginalFiniteProductShape":output_shape,"actualOriginalExternalInputShape":input_shape,"actualOriginalExtremalProductValue":bottom,"actualOriginalFiniteProductHeight":height.to_string(),"actualExactLatticeRoundBoundary":exact.to_string(),"actualOriginalExplicitWorkLimit":control.maximum,"actualActualDerivedRoundBoundary":rounds.to_string(),"actualOriginalUpdateExpressionMonotonicOrderAnalysisEstablished":true,"actualOriginalUpdateTotalityOnEveryFiniteProductValueIndependentlyEstablished":false,"actualOriginalTypedUpdateExpressionDigest":digest("control.original-natural-recurrence-update",update)?,"actualOriginalSourceStepPreconditionRetained":step_pre,"actualRuntimeAscendingOrDescendingProductOrderGuard":true,"actualOriginalConvergenceMustBeEstablishedBeforeReturn":true,"actualIndependentOriginalMeaningOrExecutionEstablished":false});b.memory(&p)?;b.memory(&evidence)?;Ok(Some((p,evidence)))}
