//! Construct a genuine runtime constraint algorithm from arbitrary original
//! typed source predicates. Output roles become a problem-specific set of
//! variables and exact domain providers. Native search phases are synthesized
//! from that graph; no application family, sampled desired output or
//! externally supplied algorithm is required. Original postconditions remain
//! executable authority and ambiguity is never replaced by a guessed result.
use super::*;
#[path="source_predicate_integer_domains.rs"] mod integer_domains;
#[path="source_predicate_sequence_search.rs"] mod sequence_search;
#[path="source_predicate_boolean_solver.rs"] mod boolean_solver;
#[path="source_predicate_difference_solver.rs"] mod difference_solver;
#[derive(Clone)]enum Domain{Literal(Vec<Value>),Integer{lower:i64,upper:i64},Owned(usize),Sequence(sequence_search::SequenceDomain)}
#[derive(Clone)]struct Variable{path:String,shape:Value,domain:Domain}
fn v(s:&str)->Value{json!({"op":"var","name":s})}
fn cn(x:Value)->Value{json!({"op":"const","value":x})}
fn g(x:Value,path:&str)->Value{if path.is_empty(){x}else{json!({"op":"get","value":x,"path":path})}}
fn rec(fields:impl IntoIterator<Item=(String,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn r(fields:Vec<(&str,Value)>)->Value{rec(fields.into_iter().map(|(k,x)|(k.into(),x)))}
fn cmp(op:&str,a:Value,z:Value)->Value{json!({"op":"compare","operator":op,"args":[a,z]})}
fn iff(c:Value,a:Value,z:Value)->Value{json!({"op":"if","condition":c,"then":a,"else":z})}
fn not(x:Value)->Value{json!({"op":"not","value":x})}
fn and(xs:Vec<Value>)->Value{if xs.is_empty(){cn(json!(true))}else{json!({"op":"and","items":xs})}}
fn or(xs:Vec<Value>)->Value{json!({"op":"or","items":xs})}
fn length(x:Value)->Value{json!({"op":"length","value":x})}
fn at(x:Value,i:Value)->Value{json!({"op":"at","value":x,"key":i})}
fn integer(op:&str,a:Value,z:Value)->Value{json!({"op":"integer","operator":op,"args":[a,z]})}
fn bind(rows:Vec<(&str,Value)>,body:Value)->Value{json!({"op":"let","bindings":rows.into_iter().map(|(n,x)|json!({"name":n,"value":x})).collect::<Vec<_>>(),"body":body})}
fn assertion(condition:Value,code:&str,value:Value)->Value{json!({"op":"assert","condition":condition,"code":code,"value":value})}
fn def(body:Value)->Value{json!({"parameters":["packet"],"body":body})}
fn dbefore()->Value{cn(json!({"found":false,"ambiguous":false,"value":null}))}
fn dresult(x:Value)->Value{r(vec![("found",cn(json!(true))),("ambiguous",cn(json!(false))),("value",x)])}
fn key(i:usize)->String{format!("role_{i}")}
fn path_key(base:&str,k:&str)->String{format!("{base}/{}",esc(k))}
fn variable_inventory(path:&str,shape:&Value,domain:Option<usize>,sequences:&BTreeMap<String,sequence_search::SequenceDomain>,variables:&mut Vec<Variable>,b:&mut Budget,c:&AtomicBool)->Result<bool,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original constraint variable inventory".into());}b.spend(1,1)?;
 if let Some(i)=domain{variables.push(Variable{path:path.into(),shape:shape.clone(),domain:Domain::Owned(i)});return Ok(true);}
 let kind=shape["kind"].as_str().unwrap_or("");
 let domain=match kind{
  "boolean"=>Domain::Literal(vec![json!(false),json!(true)]),"null"=>Domain::Literal(vec![Value::Null]),
  "integer"=>{let lo=if shape.get("minimum").is_some_and(|v|!v.is_null()){let Some(v)=shape["minimum"].as_i64()else{return Ok(false);};v}else{i64::MIN};let hi=if shape.get("maximum").is_some_and(|v|!v.is_null()){let Some(v)=shape["maximum"].as_i64()else{return Ok(false);};v}else{i64::MAX};if lo>hi{return Ok(false);}Domain::Integer{lower:lo,upper:hi}},
  "unsignedInteger"=>{let Some(hi)=shape["maximum"].as_i64()else{return Ok(false);};let lo=if shape.get("minimum").is_some_and(|v|!v.is_null()){let Some(v)=shape["minimum"].as_i64()else{return Ok(false);};v}else{0};if lo<0||lo>hi{return Ok(false);}Domain::Integer{lower:lo,upper:hi}},
  "record"=>{let Some(fields)=shape["fields"].as_object()else{return Ok(false);};for(k,t)in fields{if source_projection::record_field_optional(shape,k)||!variable_inventory(&path_key(path,k),t,None,sequences,variables,b,c)?{return Ok(false);}}return Ok(true);},
  "array"=>{if let Some(actual)=sequences.get(path){Domain::Sequence(actual.clone())}else{let Some(n)=shape["length"].as_u64().and_then(|n|usize::try_from(n).ok())else{return Ok(false);};for i in 0..n{if !variable_inventory(&path_key(path,&i.to_string()),&shape["items"],None,sequences,variables,b,c)?{return Ok(false);}}return Ok(true);}},
  _=>return Ok(false)
 };variables.push(Variable{path:path.into(),shape:shape.clone(),domain});Ok(true)
}
fn domain_cost(d:&Domain)->u64{match d{Domain::Literal(v)=>v.len()as u64,Domain::Integer{lower,upper}=>((*upper as i128-*lower as i128+1).min(u64::MAX as i128))as u64,Domain::Owned(_)|Domain::Sequence(_)=>u64::MAX}}
fn source_deps(x:&Value,variables:&[Variable],deps:&mut BTreeSet<usize>)->bool{
 if x["op"]=="const"{return true;}if x["op"]=="input"{let Some(path)=x["path"].as_str()else{return false;};if path=="/input"||path.starts_with("/input/"){return true;}if path=="/output"||path.starts_with("/output/"){
  if let Some((i,_))=variables.iter().enumerate().find(|(_,v)|v.path==path||path.strip_prefix(v.path.as_str()).is_some_and(|s|s.starts_with('/'))){deps.insert(i);return true;}
  return false;
 }return false;}if x["op"]=="call"{return false;}
 match x{Value::Object(o)=>o.iter().filter(|(k,_)|x["op"]!="match"||k.as_str()!="pattern").all(|(_,z)|source_deps(z,variables,deps)),Value::Array(a)=>a.iter().all(|z|source_deps(z,variables,deps)),_=>true}
}
fn conjunction(x:&Value,out:&mut Vec<Value>){if x["op"]=="and"{if let Some(items)=x["items"].as_array(){for t in items{conjunction(t,out);}return;}}out.push(x.clone());}
fn lower_partial(x:&Value,variables:&[Variable],assigned:&BTreeSet<usize>,packet:&Value)->Option<Value>{
 if x["op"]=="const"{return Some(x.clone());}
 if x["op"]=="input"{let path=x["path"].as_str()?;if path=="/input"||path.starts_with("/input/"){return Some(g(g(packet.clone(),"/input"),path.strip_prefix("/input")?));}
 let (i,variable)=variables.iter().enumerate().find(|(i,v)|assigned.contains(i)&&(v.path==path||path.strip_prefix(v.path.as_str()).is_some_and(|s|s.starts_with('/'))))?;
 return Some(g(g(g(packet.clone(),"/bindings"),&format!("/{}",key(i))),path.strip_prefix(variable.path.as_str())?));}
 if x["op"]=="call"{return None;}
 Some(match x{Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|Some((k.clone(),if x["op"]=="match"&&k=="pattern"{v.clone()}else{lower_partial(v,variables,assigned,packet)?}))).collect::<Option<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|v|lower_partial(v,variables,assigned,packet)).collect::<Option<Vec<_>>>()?),_=>x.clone()})
}
fn full_value(path:&str,shape:&Value,variables:&[Variable],packet:&Value)->Option<Value>{
 if let Some((i,_))=variables.iter().enumerate().find(|(_,v)|v.path==path){return Some(g(g(packet.clone(),"/bindings"),&format!("/{}",key(i))));}
 Some(match shape["kind"].as_str()?{"record"=>rec(shape["fields"].as_object()?.iter().map(|(k,t)|Some((k.clone(),full_value(&path_key(path,k),t,variables,packet)?))).collect::<Option<Vec<_>>>()?),
 "array"=>{let n=usize::try_from(shape["length"].as_u64()?).ok()?;json!({"op":"array","items":(0..n).map(|i|full_value(&path_key(path,&i.to_string()),&shape["items"],variables,packet)).collect::<Option<Vec<_>>>()?})},_=>return None})
}
fn linked_wrapper(p:&Value,name:&str,functions:&mut BTreeMap<String,Value>)->Result<(),String>{let(defs,entry)=mechanism_linker::link(p,&format!("original-source-constraint-search:{name}"))?;for(k,x)in defs{if functions.insert(k,x).is_some(){return Err("E_INTEGRITY: original constraint callable namespace collision".into());}}if functions.insert(name.into(),def(call(&entry,v("packet")))).is_some(){return Err("E_INTEGRITY: original constraint boundary collision".into());}Ok(())}
fn domain_function(variable:&Variable,name:&str,contract:&Contract,variables:&[Variable],catalog:&[Owned],functions:&mut BTreeMap<String,Value>)->Result<Value,String>{
 let body=match &variable.domain{
 Domain::Literal(values)=>cn(json!({"extent":values.len(),"start":0,"items":values})),
 Domain::Integer{lower,upper}=>cn(json!({"lower":lower,"upper":upper,"empty":false})),
 Domain::Sequence(source)=>sequence_search::runtime(source,variables).ok_or("E_SCOPE: original finite sequence runtime source domain")?,
 Domain::Owned(i)=>{let o=&catalog[*i];let(defs,entry)=mechanism_linker::link(&o.port.program,&format!("source-constraint-domain:{name}"))?;for(k,v)in defs{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original source domain callable namespace collision".into());}}
 let fields=args(&o.port).ok_or("E_SCOPE: original typed finite source domain formals")?.keys().map(|k|{let value=if let Some(role)=contract.outputs.iter().find(|r|&r.name==k){full_value(&path_key("/output",k),&role.shape,variables,&v("packet")).ok_or("E_SCOPE: original conditional domain complete role reconstruction")?}else{g(g(v("packet"),"/input"),&format!("/{}",esc(k)))};Ok((k.clone(),value))}).collect::<Result<Vec<_>,String>>()?;let source=call(&entry,rec(fields));bind(vec![("values",source)],r(vec![("extent",length(v("values"))),("start",cn(json!(0))),("items",v("values"))]))}
 };
 if functions.insert(name.into(),def(body)).is_some(){return Err("E_INTEGRITY: original source domain function collision".into());}
 Ok(match &variable.domain{Domain::Owned(i)=>json!({"actualOriginalDomainSource":owned_row(&catalog[*i]),"actualDomainValueShape":variable.shape,"actualRequiredEarlierOutputRoles":source_domain_dependencies::output_dependencies(contract,catalog,*i)}),Domain::Literal(values)=>json!({"actualOriginalFiniteType":variable.shape,"actualLiteralDomainCardinality":values.len()}),Domain::Integer{lower,upper}=>json!({"actualOriginalFiniteType":variable.shape,"actualLazyIntegerDomainLower":lower,"actualLazyIntegerDomainUpper":upper,"actualCompleteNativeSignedExtentRepresented":true}),Domain::Sequence(d)=>sequence_search::report(d)})
}
fn combine(old:Value,new:Value,existential:bool)->Value{
 if existential{return iff(g(old.clone(),"/found"),old,new);}
 let different=cmp("ne",g(old.clone(),"/value"),g(new.clone(),"/value"));
 iff(not(g(new.clone(),"/found")),old.clone(),iff(not(g(old.clone(),"/found")),new.clone(),r(vec![("found",cn(json!(true))),("ambiguous",or(vec![g(old.clone(),"/ambiguous"),g(new,"/ambiguous"),different])),("value",g(old,"/value"))])))
}
fn prefix_ready(deps:&[BTreeSet<usize>],assigned:&BTreeSet<usize>)->usize{deps.iter().take_while(|d|d.is_subset(assigned)).count()}
fn exact_assignment(next:&Value,variable:&Variable,variables:&[Variable],assigned:&BTreeSet<usize>,packet:&Value)->Option<Value>{
 if next["op"]!="compare"||next["operator"]!="eq"{return None;}let args=next["args"].as_array().filter(|v|v.len()==2)?;
 for(left,right)in [(&args[0],&args[1]),(&args[1],&args[0])]{if left["op"]=="input"&&left["path"]==variable.path{if let Some(value)=lower_partial(right,variables,assigned,packet){return Some(value);}}}if variable.shape["kind"]=="integer"{if let Some(expression)=source_predicate_constructive_invention::isolate_unit_integer_equation(next,&variable.path){return lower_partial(&expression,variables,assigned,packet);}}None
}
fn domain_admits(variable:&Variable,domain:Value,value:Value)->Value{match &variable.domain{Domain::Sequence(_)=>and(vec![not(g(domain.clone(),"/empty")),g(json!({"op":"match","value":value.clone(),"pattern":{"$var":"constraint_sequence_candidate","$type":"array"}}),"/matched"),cmp("ge",length(value.clone()),g(domain.clone(),"/lower")),cmp("le",length(value.clone()),g(domain.clone(),"/upper")),json!({"op":"fold","value":value,"itemName":"constraint_sequence_member","indexName":"constraint_sequence_member_index","accumulatorName":"constraint_sequence_member_admission","initial":cn(json!(true)),"body":and(vec![v("constraint_sequence_member_admission"),cmp("in",v("constraint_sequence_member"),g(domain,"/items"))])})]),Domain::Integer{..}=>and(vec![not(g(domain.clone(),"/empty")),g(json!({"op":"match","value":value.clone(),"pattern":{"$var":"constraint_integer_candidate","$type":"integer"}}),"/matched"),cmp("ge",value.clone(),g(domain.clone(),"/lower")),cmp("le",value,g(domain,"/upper"))]),_=>cmp("in",value,g(domain,"/items"))}}
fn implicit_integer_extent(variable:&Variable)->bool{matches!(&variable.domain,Domain::Integer{..})&&variable.shape["kind"]=="integer"&&(variable.shape["minimum"].as_i64().is_none()||variable.shape["maximum"].as_i64().is_none())}
fn domain_dependencies(contract:&Contract,catalog:&[Owned],variables:&[Variable])->Option<Vec<BTreeSet<usize>>>{
 variables.iter().map(|variable|{let mut deps=BTreeSet::new();if let Domain::Owned(source)=&variable.domain{for role in source_domain_dependencies::output_dependencies(contract,catalog,*source){let root=path_key("/output",&role);let indices=variables.iter().enumerate().filter(|(_,v)|v.path==root||v.path.strip_prefix(root.as_str()).is_some_and(|p|p.starts_with('/'))).map(|(i,_)|i).collect::<BTreeSet<_>>();if indices.is_empty(){return None;}deps.extend(indices);}}Some(deps)}).collect()
}
fn ordered_variables(variables:&[Variable],constraints:&[Value],deps:&[BTreeSet<usize>],domain_deps:&[BTreeSet<usize>])->Option<Vec<usize>>{
 let mut assigned=BTreeSet::new();let mut order=vec![];while assigned.len()<variables.len(){let next=(0..variables.len()).filter(|i|!assigned.contains(i)&&domain_deps[*i].is_subset(&assigned)).min_by_key(|i|{let mut now=assigned.clone();now.insert(*i);let start=prefix_ready(deps,&assigned);let bounds=if matches!(&variables[*i].domain,Domain::Integer{..}){integer_domains::ordered_bounds(&constraints[start..],&variables[*i],variables,&assigned,&v("packet")).len()}else{0};let ungrounded=implicit_integer_extent(&variables[*i])&&bounds==0&&constraints.get(start).and_then(|row|exact_assignment(row,&variables[*i],variables,&assigned,&v("packet"))).is_none();(ungrounded,std::cmp::Reverse(prefix_ready(deps,&now)),std::cmp::Reverse(bounds),domain_cost(&variables[*i].domain),variables[*i].path.clone())})?;assigned.insert(next);order.push(next);}Some(order)
}
/// Return a freshly compiled source search algorithm with exact callable
/// boundaries. No candidate/native program is executed to obtain its logic.
pub(super) fn construct(contract:&Contract,catalog:&[Owned],objective:&str,b:&mut Budget,c:&AtomicBool)->Result<Option<(Value,Vec<String>,Value)>,String>{
 let pre=guards_program(contract,catalog,&contract.pre,false)?;let post=guards_program(contract,catalog,&contract.post,true)?;
 // Public-only providers are evaluated once. Assignment-dependent providers
 // run only after their actual typed source arguments are available in the
 // search prefix. The original complete predicate membership remains an
 // independent public-boundary check.
 let mut relation_contract=contract.clone();for role in &mut relation_contract.outputs{role.domain=None;}
 let relation_post=guards_program(&relation_contract,catalog,&relation_contract.post,true)?;
 // Acquire a safely ordered original conjunction prefix. An unsupported
 // dynamic dependency disables partial pruning without modifying the
 // full actual source predicate used by every accepted complete model.
 let symbolic=match b.investigation_slice(4){Ok(mut child)=>{let actual=source_predicate_constructive_invention::normalize_original_source(&relation_post,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None}},Err(_)=>None};
 let text=objective.to_ascii_lowercase();let result_text=contract.clause.outputs.to_ascii_lowercase();let existential=["any valid","any solution","one valid","one solution","a solution"].iter().any(|phrase|result_text.contains(*phrase))&&!["not","never","unique","exactly one","only one","all solutions"].iter().any(|phrase|text.contains(*phrase));
 if let Some(relation)=symbolic.as_ref(){if let Ok(mut child)=b.investigation_slice(3){let invented=boolean_solver::construct(contract,relation,&pre,&post,existential,&mut child,c);b.settle_investigation(&child)?;match invented{Ok(Some(v))=>return Ok(Some(v)),Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>{}}}}
 // Difference-constraint graphs can solve coupled ordering, exact integral
 // equalities and dynamic source domains without iterating output magnitude.
 if let Some(relation)=symbolic.as_ref(){if let Ok(mut child)=b.investigation_slice(3){let invented=difference_solver::construct(contract,relation,&pre,&post,existential,&mut child,c);b.settle_investigation(&child)?;match invented{Ok(Some(v))=>return Ok(Some(v)),Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>{}}}}
 let sequences=sequence_search::discover(contract,symbolic.as_ref(),b,c)?;let mut variables=vec![];for role in &contract.outputs{if !variable_inventory(&path_key("/output",&role.name),&role.shape,role.domain,&sequences,&mut variables,b,c)?{return Ok(None);}}if variables.is_empty(){return Ok(None);}
 let mut constraints=vec![];let mut deps=vec![];if let Some(normalized)=symbolic{let mut rows=vec![];conjunction(&normalized,&mut rows);for row in rows{let mut found=BTreeSet::new();if !source_deps(&row,&variables,&mut found){break;}constraints.push(row);deps.push(found);}}
 let Some(domain_deps)=domain_dependencies(contract,catalog,&variables)else{return Ok(None);};let Some(order)=ordered_variables(&variables,&constraints,&deps,&domain_deps)else{return Ok(None);};let mut functions=BTreeMap::new();let mut modules=vec![];let mut evidence=vec![];
 linked_wrapper(&pre,"original_constraint_input_admission",&mut functions)?;linked_wrapper(&post,"original_constraint_output_admission",&mut functions)?;linked_wrapper(&relation_post,"original_constraint_relation_admission",&mut functions)?;modules.extend(["original_constraint_input_admission".into(),"original_constraint_output_admission".into(),"original_constraint_relation_admission".into()]);
 let mut domain_calls=vec![];for(i,variable)in variables.iter().enumerate(){let name=format!("invented_constraint_domain_{i}");let origin=domain_function(variable,&name,contract,&variables,catalog,&mut functions)?;if domain_deps[i].is_empty(){domain_calls.push((key(i),call(&name,r(vec![("input",v("packet")),("bindings",rec(Vec::<(String,Value)>::new()))]))));}modules.push(name);evidence.push(json!({"actualOriginalOutputRolePath":variable.path,"derivedDomain":origin}));}
 let output=output_shape(contract);let Some(value)=full_value("/output",&output,&variables,&v("packet"))else{return Ok(None);};
 let relation=call("original_constraint_relation_admission",r(vec![("input",g(v("packet"),"/input")),("output",v("complete_output"))]));
 let leaf=bind(vec![("complete_output",value)],iff(relation,dresult(v("complete_output")),dbefore()));let leaf_name="invented_constraint_complete_model".to_owned();functions.insert(leaf_name.clone(),def(leaf));modules.push(leaf_name.clone());
 let mut prior=leaf_name;let mut stages=vec![];
 for depth in (0..order.len()).rev(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original constraint search phase synthesis".into());}b.spend(1,1)?;let i=order[depth];let assigned=order[..depth].iter().copied().collect::<BTreeSet<_>>();
 let ready_before=if depth==0{0}else{prefix_ready(&deps,&order[..depth-1].iter().copied().collect())};let ready_now=prefix_ready(&deps,&assigned);
 let guards=constraints[ready_before..ready_now].iter().map(|x|lower_partial(x,&variables,&assigned,&v("packet"))).collect::<Option<Vec<_>>>().ok_or("E_SCOPE: original partial predicate dependency binding")?;
 let base_domain=if domain_deps[i].is_empty(){g(g(v("packet"),"/domains"),&format!("/{}",key(i)))}else{call(&format!("invented_constraint_domain_{i}"),v("packet"))};let ordinal=v("domain_ordinal");
 let packet_for=|context:Value,choice:Value|{let mut fields=assigned.iter().map(|j|(key(*j),g(g(context.clone(),"/bindings"),&format!("/{}",key(*j))))).collect::<Vec<_>>();fields.push((key(i),choice));r(vec![("input",g(context.clone(),"/input")),("domains",g(context,"/domains")),("bindings",rec(fields))])};
 let next=|choice:Value|call(&prior,packet_for(v("packet"),choice));
 // The next still-unresolved original conjunct may mathematically fix this
 // variable from the earlier chosen variables and inputs. Propagate that
 // actual equation rather than enumerate an otherwise enormous domain.
 let direct=constraints.get(ready_now).and_then(|x|exact_assignment(x,&variables[i],&variables,&assigned,&v("packet")));let derived=direct.is_some();
 let is_integer=matches!(&variables[i].domain,Domain::Integer{..});let is_sequence=matches!(&variables[i].domain,Domain::Sequence(_));let bounds=if is_integer{integer_domains::ordered_bounds(&constraints[ready_now..],&variables[i],&variables,&assigned,&v("packet"))}else{vec![]};
 // A previously unbounded representation must acquire a real constraint or
 // exact equation. Do not select a nominal full-extent brute-force program
 // whose entire useful search domain remains unrelated to the objective.
 if implicit_integer_extent(&variables[i])&&!derived&&bounds.is_empty(){return Ok(None);}
 let domain=if is_integer{integer_domains::narrow(base_domain,&bounds)}else{base_domain};
 let search=if let Some(expression)=direct{bind(vec![("equation_value",expression)],iff(domain_admits(&variables[i],v("current_domain"),v("equation_value")),next(v("equation_value")),dbefore()))}
 else if let Domain::Integer{lower,upper}=&variables[i].domain{integer_domains::enumerate(v("current_domain"),*lower,*upper,&next,existential)}else if is_sequence{let name=format!("invented_constraint_sequence_branch_{i}");let search=sequence_search::search(&name,v("current_domain"),&|context,choice|call(&prior,packet_for(context,choice)),existential,&mut functions)?;modules.push(name);search}else{
  let step=bind(vec![("next_solution",next(at(g(v("current_domain"),"/items"),ordinal)))],combine(v("search_state"),v("next_solution"),existential));
  let condition=not(g(v("search_state"),if existential{"/found"}else{"/ambiguous"}));let iteration=json!({"op":"iterate","stateName":"search_state","indexName":"domain_ordinal","maximum":g(v("current_domain"),"/extent"),"condition":condition,"initial":dbefore(),"body":step});g(iteration,"/state")
 };
 let nonempty=if is_integer||is_sequence{not(g(v("current_domain"),"/empty"))}else{cmp("gt",g(v("current_domain"),"/extent"),cn(json!(0)))};
 let solve=bind(vec![("current_domain",domain)],iff(nonempty,search,dbefore()));
 let stage=iff(and(guards),solve,dbefore());let name=format!("invented_constraint_search_role_{i}");functions.insert(name.clone(),def(stage));modules.push(name.clone());stages.push(json!({"actualInventedSearchPhase":name,"actualOriginalOutputRole":variables[i].path,"actualSearchDepth":depth,"actualNextExecutablePhase":prior,"actualOriginalConjunctionPrefixReadyBefore":ready_before,"actualOriginalConjunctionPrefixReadyNow":ready_now,"actualEnumeratedSourceDomainModule":format!("invented_constraint_domain_{i}"),"actualRequiredPriorDomainVariables":domain_deps[i].iter().map(|j|variables[*j].path.clone()).collect::<Vec<_>>(),"actualDomainGeneratedAfterSourceDependenciesAssigned":!domain_deps[i].is_empty(),"actualOriginalEquationAvoidedDomainEnumeration":derived,"actualSourceDerivedRuntimeIntegerBounds":integer_domains::report(&bounds),"actualCompleteSignedSourceDomainLazySegments":is_integer,"actualOriginalFiniteCollectionDomainLazyOrdinalConstruction":is_sequence}));prior=name;
 }
 let domain_graph=rec(domain_calls);let entry=bind(vec![("domains",domain_graph),("solved",call(&prior,r(vec![("input",v("packet")),("domains",v("domains")),("bindings",rec(Vec::<(String,Value)>::new()))])))],
 assertion(g(v("solved"),"/found"),"E_ORIGINAL_SOURCE_NO_SATISFYING_MODEL",if existential{g(v("solved"),"/value")}else{assertion(not(g(v("solved"),"/ambiguous")),"E_ORIGINAL_SOURCE_AMBIGUOUS_RESULT",g(v("solved"),"/value"))}));
 let core_name="invented_constraint_problem_solver".to_owned();functions.insert(core_name.clone(),def(entry));modules.push(core_name.clone());
 let input=input("");let checked=assertion(call("original_constraint_input_admission",input.clone()),"E_ORIGINAL_SOURCE_PRECONDITION",bind(vec![("solved",call(&core_name,input.clone()))],assertion(call("original_constraint_output_admission",r(vec![("input",input),("output",v("solved"))])),"E_ORIGINAL_SOURCE_POSTCONDITION",v("solved"))));
 let p=program(checked,&functions);analysis::pure_closed(&p)?;b.memory(&p)?;
 stages.sort_by_key(|s|s["actualSearchDepth"].as_u64().unwrap_or(u64::MAX));let report=json!({"actualAlgorithm":"original source-domain constraint synthesis with lazy source-bounded collection generation, topological assignment-dependent domain production, source-derived conditional integer interval propagation, exact overflow-safe lazy signed domain iteration, dependency pruning and complete original predicate assessment","actualIndependentNativeProgramDerived":true,"actualOriginalTypedOutputVariablesAndDomains":evidence,"actualOriginalConstraintDependencySets":deps,"actualOriginalDomainProviderDependencySets":domain_deps,"actualOriginalConjunctionPrefixExpressions":constraints,"actualInventedVariableOrder":order.iter().map(|i|variables[*i].path.clone()).collect::<Vec<_>>(),"actualExecutableSearchPhaseGraph":stages,"actualOriginalPreconditionProgramDigest":digest("control.source-constraint-original-pre",&pre)?,"actualOriginalPostconditionProgramDigest":digest("control.source-constraint-original-post",&post)?,"actualOriginalRelationWithoutRedundantDomainRecomputationDigest":digest("control.source-constraint-original-relation",&relation_post)?,"actualOriginalExplicitExistentialChoiceSignal":existential,"actualUnspecifiedSelectionNeverArbitrarilyResolvesMultipleModels":!existential,"allSourceDomainCardinalitiesBoundByActualOriginalTypesOrSourceProviders":true,"actualInputAndPriorAssignmentDependentIntegerBounds":true,"actualFullSignedNativeTypeDomainNotTruncatedToSampleRanges":true,"nativeProgramInvokedDuringConstruction":false,"actualSourcePredicateBehaviorQualified":false,"actualIndependentAuthoredEvaluationEstablished":false});b.memory(&report)?;Ok(Some((p,modules,report)))
}
