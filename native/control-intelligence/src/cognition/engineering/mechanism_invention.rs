//! Compile original finite constructive behavioral objectives into new ordinary
//! native programs. The generic assignment/search compiler and source
//! backends are reusable infrastructure. No task-specific Java domain engine,
//! scheduling algorithm, graph implementation or fixed answer is copied.
use super::{digest,nonempty,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn get(o:Value,k:&str)->Value{json!({"op":"get","value":o,"path":format!("/{k}")})}
fn arr(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
fn rec(items:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":items.into_iter().collect::<BTreeMap<_,_>>()})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn cond(g:Value,y:Value,n:Value)->Value{json!({"op":"if","condition":g,"then":y,"else":n})}
fn and(items:Vec<Value>)->Value{json!({"op":"and","items":items})}
fn or(items:Vec<Value>)->Value{json!({"op":"or","items":items})}
fn not(x:Value)->Value{json!({"op":"not","value":x})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn call(n:&str,args:Vec<Value>)->Value{json!({"op":"call","name":n,"args":args})}
fn bind(n:&str,x:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":n,"value":x}],"body":body})}
fn fold(value:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":value,"initial":initial,"itemName":item,"indexName":format!("generated-ordinal:{item}:{acc}"),"accumulatorName":acc,"body":body})}
fn map(value:Value,item:&str,body:Value)->Value{json!({"op":"map","value":value,"itemName":item,"indexName":format!("generated-map-ordinal:{item}"),"body":body})}
fn concat(a:Value,b:Value)->Value{json!({"op":"concat","args":[a,b]})}
fn add(a:Value,b:Value)->Value{json!({"op":"integer","operator":"add","args":[a,b]})}
fn range(end:Value)->Value{json!({"op":"range","start":c(json!(0)),"end":end})}
fn status(ok:bool,assignment:Value)->Value{rec(vec![("ok",c(json!(ok))),("assignment",assignment)])}
fn fnrow(params:&[&str],body:Value)->Value{json!({"parameters":params,"body":body})}
fn words(source:&str)->Vec<String>{source.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn has(l:&[String],w:&str)->bool{l.iter().any(|a|a==w)}
fn source_clauses(original:&str,root:&str)->Result<Vec<Value>,String>{let mut out=vec![];let mut a=0;
 for(i,ch)in original.char_indices(){if matches!(ch,'.'|';'|'\n'){if a<i&&original[a..i].trim().len()>0{out.push(source_row(original,root,a,i)?);}a=i+ch.len_utf8();}}
 if a<original.len()&&original[a..].trim().len()>0{out.push(source_row(original,root,a,original.len())?);}Ok(out)
}
fn source_row(original:&str,root:&str,a:usize,b:usize)->Result<Value,String>{let text=original.get(a..b).ok_or("E_SOURCE: original constructive objective span")?;let value=json!({"sourceRoot":root,"span":[a,b],"text":text});Ok(json!({"id":digest("control.mechanism.original.requirement",&value)?,"source":value}))}
/// Infer a *relational contract*, separate from search. Domain names are
/// original spans; the compiler below does not know application categories.
fn derive(original:&str,root:&str)->Result<Value,String>{
 let clauses=source_clauses(original,root)?;let mut mode=None;let mut nouns=vec![];let mut constraints=vec![];let mut assumptions=vec![];let mut unresolved=vec![];
 for row in &clauses{let w=words(row["source"]["text"].as_str().unwrap_or(""));let mut used=false;
  if let Some(at)=w.iter().position(|v|matches!(v.as_str(),"arrange"|"order"|"assign"|"allocate"|"choose"|"schedule")){
   let proposed=if matches!(w[at].as_str(),"arrange"|"order"|"schedule"){"positional"}else{"explicit-domains"};
   if mode.is_none(){mode=Some(proposed);
    nouns=w[at+1..].iter().skip_while(|v|matches!(v.as_str(),"the"|"all"|"every"|"each"|"a"|"an")).take_while(|v|!matches!(v.as_str(),"so"|"such"|"with"|"to"|"into"|"an"|"a"|"one"|"allowed"|"among"|"from"|"and"|"according"|"that")).take(4).cloned().collect();
    assumptions.push(json!({"sourceRequirement":row["id"],"proposal":if proposed=="positional"{"one distinct position per original member; finite positions are derived from actual membership extent"}else{"each variable supplies its own finite allowed values"},"originalRequirement":false}));used=true;
   }
  }
  let pairwise=has(&w,"adjacent")||has(&w,"conflict")||has(&w,"conflicting")||has(&w,"connected")||has(&w,"pairs")||has(&w,"pair");
  let mut relations=vec![];
  if has(&w,"before")||has(&w,"precedes")||has(&w,"precede"){relations.push(("before","lt"));}
  if pairwise&&(has(&w,"different")||has(&w,"distinct")){relations.push(("different","ne"));}
  if pairwise&&(has(&w,"same")||has(&w,"equal")){relations.push(("same","eq"));}
  for(field,operator)in relations{
   if !constraints.iter().any(|r:&Value|r["relationField"]==field){
    constraints.push(json!({"quantifier":"all-input-relation-rows","relationField":field,"left":"left","right":"right","operator":operator,"sourceRequirement":row["id"]}));
   }used=true;
  }
  if has(&w,"unique")||has(&w,"once")||!pairwise&&(has(&w,"distinct")||has(&w,"different"))||w.windows(2).any(|p|p==["no","two"]){
   if !constraints.iter().any(|r|r["quantifier"]=="all-pairwise-distinct"){
    constraints.push(json!({"quantifier":"all-pairwise-distinct","sourceRequirement":row["id"]}));
   }used=true;
  }
  if w.first().is_some_and(|v|matches!(v.as_str(),"return"|"report")){used=true;}
  if !used{unresolved.push(row.clone());}
 }
 let Some(mode)=mode else{return Ok(json!({"complete":false,"sourceClauses":clauses,"reason":"no constructive finite domain was derived"}));};
 if mode=="positional"&&!constraints.iter().any(|r|r["quantifier"]=="all-pairwise-distinct"){
  constraints.insert(0,json!({"quantifier":"all-pairwise-distinct","engineeringAssumption":true,"sourceRequirement":clauses.first().map(|r|r["id"].clone()).unwrap_or_default()}));
 }
 if constraints.is_empty(){return Ok(json!({"complete":false,"reason":"no original executable relationship was derived","sourceClauses":clauses}));}
 if mode=="explicit-domains"&&constraints.iter().any(|r|r["operator"]=="lt"){return Ok(json!({"complete":false,"reason":"ordering over explicit domains requires original numeric domain semantics","sourceClauses":clauses}));}
 Ok(json!({"schema":"asterion.control.constructive-relational-contract/1","complete":unresolved.is_empty(),"sourceClauses":clauses,"unresolved":unresolved,"originalDomainLabel":nouns.join(" "),"domainMode":mode,"predicates":constraints,"assumptions":assumptions,"mapping":{"variables":if mode=="positional"{"items"}else{"variables"},"relationRows":{"left":"variable id","right":"variable id"}},"algorithmProvidedByOriginalSource":false,"fullOriginalObjectiveInterpreted":false,"scope":"finite relational constructive mechanism; not a complete application"}))
}
fn compile(contract:&Value,propagation:bool)->Result<Value,String>{
 let mode=contract["domainMode"].as_str().ok_or("E_MECHANISM: original domain mode")?;
 let predicates=contract["predicates"].as_array().ok_or("E_MECHANISM: original predicates")?;
 let mut functions=BTreeMap::<String,Value>::new();
 // Generated owned helper for lookup in arbitrary partial assignments.
 functions.insert("lookup".into(),fnrow(&["assignment","id"],fold(v("assignment"),rec(vec![("found",c(json!(false))),("value",c(Value::Null))]),"row","found",
  cond(cmp("eq",get(v("row"),"id"),v("id")),rec(vec![("found",c(json!(true))),("value",get(v("row"),"value"))]),v("found")))));
 let accepted=rec(vec![("ok",c(json!(true))),("seen",concat(get(v("acc"),"seen"),arr(vec![v("element")])) )]);
 let denied=rec(vec![("ok",c(json!(false))),("seen",get(v("acc"),"seen"))]);
 let can_add=and(vec![get(v("acc"),"ok"),not(cmp("in",v("element"),get(v("acc"),"seen")))]);
 let distinct_result=fold(v("values"),rec(vec![("ok",c(json!(true))),("seen",arr(vec![]))]),"element","acc",cond(can_add,accepted,denied));
 functions.insert("distinct".into(),fnrow(&["values"],get(distinct_result,"ok")));
 // Infer monotonic domain propagation from the same declared relation
 // predicates. This is general constraint compilation, not a prewritten
 // topological-sort or coloring mechanism: each generated rule projects
 // supported values through the actual source-derived comparator.
 functions.insert("lookup_domain".into(),fnrow(&["variables","id"],get(call("lookup",vec![map(v("variables"),"domain_row",rec(vec![("id",get(v("domain_row"),"id")),("value",get(v("domain_row"),"domain"))])),v("id")]),"value")));
 let mut validity=vec![];let mut support=vec![];let mut input_validity=vec![call("distinct",vec![v("ids")])];
 for(i,predicate)in predicates.iter().enumerate(){
  if predicate["quantifier"]=="all-pairwise-distinct"{
   validity.push(call("distinct",vec![map(v("assignment"),"row",get(v("row"),"value"))]));
   let collision=and(vec![cmp("ne",get(v("other"),"id"),v("member_id")),cmp("eq",len(get(v("other"),"domain")),c(json!(1))),
       cmp("eq",json!({"op":"at","value":get(v("other"),"domain"),"key":c(json!(0))}),v("candidate_value"))]);
   support.push(fold(v("variables"),c(json!(true)),"other","supported",and(vec![v("supported"),not(collision)])));
   continue;
  }
  if predicate["quantifier"]=="owned-program-relation"{
   let field=predicate["relationField"].as_str().ok_or("E_MECHANISM: acquired relation field")?;
   let (owned,root)=super::mechanism_linker::link(&predicate["program"],&format!("predicate-{i}"))?;
   for(name,function)in owned{if functions.insert(name,function).is_some(){return Err("E_DEPENDENCY: acquired prototype namespace collision".into());}}
   let bindings=predicate["argumentBindings"].as_array().ok_or("E_MECHANISM: source typed argument bindings")?;
   let assigned=bindings.iter().filter(|b|b["kind"]=="assigned-value").collect::<Vec<_>>();
   if assigned.len()!=1{return Err("E_MECHANISM: generic unary acquired relation requires one assigned input".into());}
   let variable=assigned[0]["variableField"].as_str().ok_or("E_MECHANISM: linked source member field")?;
   let argument_record=|row:&str,assigned_value:Value|->Result<Value,String>{
    let fields=bindings.iter().map(|b|Ok((b["parameter"].as_str().ok_or("E_MECHANISM: typed source argument name")?,if b["kind"]=="assigned-value"{assigned_value.clone()}else{get(v(row),b["field"].as_str().ok_or("E_MECHANISM: original row argument field")?)}))).collect::<Result<Vec<_>,String>>()?;
    Ok(rec(fields))
   };
   let name=format!("predicate_{i}");
   let valid_pair=bind("bound",call("lookup",vec![v("assignment"),get(v("pair"),variable)]),
    cond(get(v("bound"),"found"),call(&root,vec![argument_record("pair",get(v("bound"),"value"))?]),c(json!(true))));
   functions.insert(name.clone(),fnrow(&["assignment","pairs"],fold(v("pairs"),c(json!(true)),"pair","prior",and(vec![v("prior"),valid_pair]))));
   validity.push(call(&name,vec![v("assignment"),get(v("problem"),field)]));
   let support_rule=cond(cmp("eq",get(v("edge"),variable),v("member_id")),call(&root,vec![argument_record("edge",v("candidate_value"))?]),c(json!(true)));
   support.push(fold(get(v("problem"),field),c(json!(true)),"edge","supported",and(vec![v("supported"),support_rule])));
   input_validity.push(fold(get(v("problem"),field),c(json!(true)),"edge","valid",and(vec![v("valid"),cmp("in",get(v("edge"),variable),v("ids"))])));
   continue;
  }
  let field=predicate["relationField"].as_str().ok_or("E_MECHANISM: source relation field")?;let operator=predicate["operator"].as_str().filter(|o|matches!(*o,"lt"|"ne"|"eq")).ok_or("E_MECHANISM: source relation comparator")?;
  let name=format!("predicate_{i}");
  let valid_pair=bind("left",call("lookup",vec![v("assignment"),get(v("pair"),"left")]),
    bind("right",call("lookup",vec![v("assignment"),get(v("pair"),"right")]),
    cond(and(vec![get(v("left"),"found"),get(v("right"),"found")]),cmp(operator,get(v("left"),"value"),get(v("right"),"value")),c(json!(true)))));
  functions.insert(name.clone(),fnrow(&["assignment","pairs"],fold(v("pairs"),c(json!(true)),"pair","prior",and(vec![v("prior"),valid_pair]))));
  validity.push(call(&name,vec![v("assignment"),get(v("problem"),field)]));
  let relation_pair=get(v("problem"),field);
  let left_support=fold(call("lookup_domain",vec![v("variables"),get(v("edge"),"right")]),c(json!(false)),"other_value","witness",or(vec![v("witness"),cmp(operator,v("candidate_value"),v("other_value"))]));
  let right_support=fold(call("lookup_domain",vec![v("variables"),get(v("edge"),"left")]),c(json!(false)),"other_value","witness",or(vec![v("witness"),cmp(operator,v("other_value"),v("candidate_value"))]));
  let left_is=cmp("eq",get(v("edge"),"left"),v("member_id"));let right_is=cmp("eq",get(v("edge"),"right"),v("member_id"));
  let supported=cond(and(vec![left_is.clone(),right_is.clone()]),cmp(operator,v("candidate_value"),v("candidate_value")),
   cond(left_is,left_support,cond(right_is,right_support,c(json!(true)))));
  support.push(fold(relation_pair,c(json!(true)),"edge","supported",and(vec![v("supported"),supported])));
  input_validity.push(fold(get(v("problem"),field),c(json!(true)),"edge","valid",and(vec![v("valid"),cmp("in",get(v("edge"),"left"),v("ids")),cmp("in",get(v("edge"),"right"),v("ids"))])));
 }
 functions.insert("partial_valid".into(),fnrow(&["assignment","problem"],and(validity)));
 functions.insert("input_valid".into(),fnrow(&["ids","problem"],and(input_validity)));
 functions.insert("supported_value".into(),fnrow(&["variables","member_id","candidate_value","problem"],and(support)));
 let domains=map(v("variables"),"member",rec(vec![("id",get(v("member"),"id")),("domain",json!({"op":"filter","value":get(v("member"),"domain"),"itemName":"proposed","indexName":"generated-filter-ordinal:proposed","body":call("supported_value",vec![v("variables"),get(v("member"),"id"),v("proposed"),v("problem")])}))]));
 functions.insert("propagate_once".into(),fnrow(&["variables","problem"],domains));
 functions.insert("propagate".into(),fnrow(&["variables","problem"],bind("next_domains",call("propagate_once",vec![v("variables"),v("problem")]),
  cond(cmp("eq",v("variables"),v("next_domains")),v("next_domains"),call("propagate",vec![v("next_domains"),v("problem")])))));
 functions.insert("nonempty_domains".into(),fnrow(&["variables"],fold(v("variables"),c(json!(true)),"item","valid",and(vec![v("valid"),cmp("gt",len(get(v("item"),"domain")),c(json!(0)))]))));

 let empty=status(false,arr(vec![]));let extended=concat(v("assignment"),arr(vec![rec(vec![("id",get(v("item"),"id")),("value",v("choice"))])]));
 let restricted=map(v("variables"),"candidate_row",cond(cmp("eq",get(v("candidate_row"),"id"),get(v("item"),"id")),rec(vec![("id",get(v("candidate_row"),"id")),("domain",arr(vec![v("choice")]))]),v("candidate_row")));
 let recurse=if propagation{bind("narrow",call("propagate",vec![restricted,v("problem")]),cond(call("nonempty_domains",vec![v("narrow")]),call("search",vec![add(v("index"),c(json!(1))),v("next"),v("narrow"),v("problem")]),v("best")))}
 else{call("search",vec![add(v("index"),c(json!(1))),v("next"),v("variables"),v("problem")])};
 let search_step=cond(get(v("best"),"ok"),v("best"),bind("next",extended,cond(call("partial_valid",vec![v("next"),v("problem")]),recurse,v("best"))));
 functions.insert("search".into(),fnrow(&["index","assignment","variables","problem"],
   cond(cmp("eq",v("index"),len(v("variables"))),
    cond(call("partial_valid",vec![v("assignment"),v("problem")]),status(true,v("assignment")),empty.clone()),
    bind("item",json!({"op":"at","value":v("variables"),"key":v("index")}),fold(get(v("item"),"domain"),empty,"choice","best",search_step)))));
 let variables=if mode=="positional"{map(get(v("problem"),"items"),"member",rec(vec![("id",v("member")),("domain",range(len(get(v("problem"),"items"))))]))}else{get(v("problem"),"variables")};
 let result=if propagation{bind("initial_domains",call("propagate",vec![v("variables"),v("problem")]),cond(call("nonempty_domains",vec![v("initial_domains")]),call("search",vec![c(json!(0)),arr(vec![]),v("initial_domains"),v("problem")]),status(false,arr(vec![]))))}
 else{for name in ["lookup_domain","supported_value","propagate_once","propagate","nonempty_domains"]{functions.remove(name);}call("search",vec![c(json!(0)),arr(vec![]),v("variables"),v("problem")])};
 let output=if mode=="positional"{bind("result",result,cond(get(v("result"),"ok"),rec(vec![("ok",c(json!(true))),("assignment",get(v("result"),"assignment")),("order",map(json!({"op":"sort","order":"numeric","value":get(v("result"),"assignment"),"key":get(v("item"),"value")}),"ordered",get(v("ordered"),"id")))]),v("result")))}else{result};
 let body=bind("problem",json!({"op":"input","path":"/problem"}),bind("variables",variables,
  bind("ids",map(v("variables"),"variable",get(v("variable"),"id")),
   cond(call("input_valid",vec![v("ids"),v("problem")]),output,rec(vec![("ok",c(json!(false))),("error",c(json!("invalid-variable-or-relation-identity")))])))));
 Ok(json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body}))
}
/// Independent executable specification: enumerate complete assignments
/// without the compiled partial-pruning algorithm, then test relations.
pub(super) fn oracle(contract:&Value,problem:&Value,cancel:&AtomicBool)->Result<Option<bool>,String>{
 let mode=contract["domainMode"].as_str().ok_or("E_MECHANISM: domain")?;
 let predicates=contract["predicates"].as_array().ok_or("E_MECHANISM: relations")?;
 let items=if mode=="positional"{let list=problem["items"].as_array().ok_or("E_MECHANISM: problem items")?;
  list.iter().map(|id|(id.clone(),(0..list.len()).map(|i|json!(i)).collect::<Vec<_>>())).collect::<Vec<_>>()
 }else{problem["variables"].as_array().ok_or("E_MECHANISM: problem variables")?.iter().map(|r|Ok((r["id"].clone(),r["domain"].as_array().ok_or("E_MECHANISM: allowed values")?.clone()))).collect::<Result<Vec<_>,String>>()?};
 let mut identifiers=BTreeSet::new();for(id,_)in &items{if !identifiers.insert(id.to_string()){return Ok(None);}}
 for p in predicates{if let Some(field)=p["relationField"].as_str(){for edge in problem[field].as_array().ok_or("E_MECHANISM: relation rows")?{
  if p["quantifier"]=="owned-program-relation"{
   for binding in p["argumentBindings"].as_array().ok_or("E_MECHANISM: source bindings")?.iter().filter(|b|b["kind"]=="assigned-value"){
    if !identifiers.contains(&edge[binding["variableField"].as_str().unwrap()].to_string()){return Ok(None);}
   }
  }else if !identifiers.contains(&edge["left"].to_string())||!identifiers.contains(&edge["right"].to_string()){return Ok(None);}
 }}}
 let mut indices=vec![0usize;items.len()];if items.iter().any(|(_,domain)|domain.is_empty()){return Ok(Some(false));}
 loop{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: independent complete-assignment verifier".into());}
  let assignment=items.iter().enumerate().map(|(i,(key,domain))|(key.to_string(),domain[indices[i]].clone())).collect::<BTreeMap<_,_>>();
  if satisfies(predicates,problem,&assignment,cancel)?{return Ok(Some(true));}
  let mut next=false;for i in (0..indices.len()).rev(){indices[i]+=1;if indices[i]<items[i].1.len(){next=true;break;}indices[i]=0;}
  if !next{return Ok(Some(false));}
 }
}
fn satisfies(predicates:&[Value],problem:&Value,assignment:&BTreeMap<String,Value>,cancel:&AtomicBool)->Result<bool,String>{
 for p in predicates{
  if p["quantifier"]=="all-pairwise-distinct"{if assignment.values().map(Value::to_string).collect::<BTreeSet<_>>().len()!=assignment.len(){return Ok(false);}continue;}
  if p["quantifier"]=="owned-program-relation"{
   let field=p["relationField"].as_str().ok_or("E_MECHANISM: original source relation field")?;
   for row in problem[field].as_array().ok_or("E_MECHANISM: original source relationship rows")?{
    let input=super::mechanism_owned_predicate::bound_input(p,row,assignment)?;
    if !super::mechanism_owned_predicate::evaluate(p,&input,cancel)?{return Ok(false);}
   }
   continue;
  }
  let field=p["relationField"].as_str().ok_or("E_MECHANISM: relation name")?;
  for edge in problem[field].as_array().ok_or("E_MECHANISM: independent relation rows")?{
   let a=assignment.get(&edge["left"].to_string()).ok_or("E_MECHANISM: assignment left")?;let b=assignment.get(&edge["right"].to_string()).ok_or("E_MECHANISM: assignment right")?;
   let matches=match p["operator"].as_str(){Some("lt")=>a.as_i64().zip(b.as_i64()).is_some_and(|(x,y)|x<y),Some("ne")=>a!=b,Some("eq")=>a==b,_=>false};if !matches{return Ok(false);}
  }
 }Ok(true)
}
pub(super) fn validates(contract:&Value,problem:&Value,output:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let expected=oracle(contract,problem,cancel)?;validate_expected(contract,problem,output,expected,cancel)
}
fn validate_expected(contract:&Value,problem:&Value,output:&Value,expected:Option<bool>,cancel:&AtomicBool)->Result<bool,String>{
 if expected.is_none(){return Ok(output["ok"]==false&&output["error"]=="invalid-variable-or-relation-identity");}
 if output["ok"].as_bool()!=expected{return Ok(false);}if expected==Some(false){return Ok(output["assignment"]==json!([]));}
 let rows=output["assignment"].as_array().ok_or("E_MECHANISM: generated assignment")?;
 let mut assignment=BTreeMap::new();for row in rows{if assignment.insert(row["id"].to_string(),row["value"].clone()).is_some(){return Ok(false);}}
 let mode=contract["domainMode"].as_str().unwrap();let expected_keys=if mode=="positional"{problem["items"].as_array().unwrap().iter().map(Value::to_string).collect::<BTreeSet<_>>()}else{problem["variables"].as_array().unwrap().iter().map(|r|r["id"].to_string()).collect::<BTreeSet<_>>()};
 if assignment.keys().cloned().collect::<BTreeSet<_>>()!=expected_keys{return Ok(false);}
 if mode=="positional"{let n=expected_keys.len();if assignment.values().any(|v|v.as_u64().is_none_or(|i|i>=n as u64)){return Ok(false);}
  let order=output["order"].as_array().ok_or("E_MECHANISM: ordered witness")?;
  if order.len()!=n||order.iter().enumerate().any(|(i,id)|assignment.get(&id.to_string())!=Some(&json!(i))){return Ok(false);}
 }else{for var in problem["variables"].as_array().unwrap(){if !var["domain"].as_array().unwrap().contains(&assignment[&var["id"].to_string()]){return Ok(false);}}}
 satisfies(contract["predicates"].as_array().unwrap(),problem,&assignment,cancel)
}
fn prospective(contract:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mode=contract["domainMode"].as_str().unwrap();let predicates=contract["predicates"].as_array().unwrap();let mut result=vec![];
 for one in 0..10{let count=if one>=8{6}else{4};let ids=(0..count).map(|i|format!("member_{one}_{i}")).collect::<Vec<_>>();
  let mut problem=if mode=="positional"{json!({"items":if one==5{vec![]}else{ids.clone()}})}else{json!({"variables":if one==5{vec![]}else{ids.iter().enumerate().map(|(i,id)|json!({"id":id,"domain":if one==3{vec![0]}else if one==6&&i==0{vec![]}else{vec![0,1,2,3]}})).collect::<Vec<_>>()}})};
  for predicate in predicates{let Some(field)=predicate["relationField"].as_str()else{continue;};let pairs:Vec<Value>=match one{0=>vec![json!({"left":ids[0],"right":ids[1]}),json!({"left":ids[1],"right":ids[2]})],1=>vec![json!({"left":ids[2],"right":ids[0]}),json!({"left":ids[0],"right":ids[1]})],2=>vec![json!({"left":ids[0],"right":ids[1]}),json!({"left":ids[1],"right":ids[0]})],3=>vec![json!({"left":ids[0],"right":ids[1]})],4=>vec![json!({"left":ids[0],"right":"missing-variable"})],8|9=>if mode=="positional"{(1..ids.len()).rev().map(|i|json!({"left":ids[i],"right":ids[i-1]})).collect()}else{(0..ids.len()).map(|i|json!({"left":ids[i],"right":ids[(i+1)%ids.len()]})).collect()},_=>vec![]};problem[field]=json!(pairs);}
  if one==7{if mode=="positional"{problem["items"][3]=problem["items"][0].clone();}else{problem["variables"][3]["id"]=problem["variables"][0]["id"].clone();}}
  let expected=oracle(contract,&problem,cancel)?;
  result.push(json!({"id":digest("control.mechanism.prospective.case",&json!({"contract":contract,"ordinal":one}))?,"input":problem,"expectedSatisfiable":expected,"partition":if matches!(one,0|1|3|6){"fit"}else if matches!(one,2|4|8){"candidate-selection"}else{"final-evaluation"},"origin":"automatic finite-domain and relation edge cases; separate complete enumeration, same original contract","independentlyAuthored":false}));
 }
 Ok(result)
}

fn invention_pin(q:&Value)->Result<String,String>{let mut identity=json!({"objective":q["objective"],"sourceRoot":q["sourceRoot"]});if q.get("snapshot").is_some(){identity["snapshot"]=q["snapshot"].clone();identity["entries"]=q["entries"].clone();}digest("control.mechanism.original-invention-input",&identity)}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.mechanism-invention/1","state":"suspended","complete":false,"objectiveComplete":false,
 "checkpoint":{"state":state,"digest":digest("control.mechanism.invention.cursor",state)?},"blocker":blocker,
 "progress":{"phase":state["phase"],"strategy":state["strategy"],"case":state["case"],"observedTrials":state["receipts"].as_array().map_or(0,Vec::len)},"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
fn source_result(state:&Value,memory:u64,held:u64)->Result<Value,String>{
 let contract=&state["contract"];let program=&state["program"];let original=&state["objective"];let source=&state["sourceRoot"];
 let fingerprint=digest("control.mechanism.invention",&json!({"contract":contract,"program":program}))?;let class=format!("Mechanism{}",&fingerprint[..12]);
 let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),program)?;
 let python=format!("{prelude}\ndef solve(problem):\n    return {expression}\n");
 let java=super::mechanism_java::compile(program,&class)?;
 let result=json!({"schema":"asterion.control.mechanism-invention/1","state":"constraint-derived-mechanism-source-proposed","complete":true,"objectiveComplete":false,
  "originalObjective":original,"sourceRoot":source,"contract":contract,"program":program,"mechanismDigest":fingerprint,"prospectiveEvaluation":state["scenarios"],
  "nativeProspectiveAssessment":{"candidateStrategies":state["strategies"],"selectedStrategy":state["selected"],"observedTrials":state["receipts"],"selectedBeforeFinalEvaluation":true,"allSelectedProspectiveCasesPassed":true,"independentSourceQualificationEstablished":false},
  "generatedFiles":[{"path":"mechanism.py","source":python,"sha256":asterion_store::persistence::hash(python.as_bytes()),"language":"python"},{"path":format!("{class}.java"),"source":java,"sha256":asterion_store::persistence::hash(java.as_bytes()),"language":"java"}],
  "provenance":{"reusedInfrastructure":"manually implemented generic constructive search alternatives, primitive WP09 interpreter and generic source backends","generatedMechanism":"native derivation of relational contract, named owned functions, actual strategy comparison, selected recursive control/data flow and complete Python/Java source for this objective","algorithmProvidedByOwner":false,"sourcePredicateAcquiredNotInvented":contract["sourcePredicateAcquiredNotInvented"]==true,"predicateDerivedFromOriginalObjective":contract["predicateDerivedFromOriginalObjective"]==true,"predefinedApplicationFrameworkUsed":false,"domainSpecificImplementationTemplateCopied":false,"automaticCasesIndependentlyAuthored":false,"hostExecutionObserved":false,"androidDeviceExecuted":false},
  "originalSnapshotModified":false,"independentApplicationQualityEstablished":false,"generalEngineeringQualified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let required=resident_bytes(&result)?.saturating_mul(2);if required>memory{return suspended(state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(required)}));}Ok(result)
}
fn derive_original_contract(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 // Prefer complete typed semantics; the older finite-relation reader
 // cannot silently discard a compound source predicate.
 if let Some(contract)=super::mechanism_semantic_expression::derive(original,root,memory,cancel)?{return Ok(contract);}
 let base=derive(original,root)?;
 if original.split(|c:char|matches!(c,'.'|';'|'\n')).any(|clause|{
  let t=words(clause);has(&t,"assigned")&&has(&t,"value")&&(has(&t,"when")||has(&t,"if"))
 }){return Ok(json!({"complete":false,"reason":"original typed expression was not completely interpreted","sourceClauses":source_clauses(original,root)?}));}
 Ok(base)
}
fn normalize_contract_samples(contract:&mut Value)->Result<(),String>{
 if contract["sourcePredicateAcquiredNotInvented"]==true||contract["predicateDerivedFromOriginalObjective"]==true{
  let samples=contract["sourceInputSamples"].take();
  contract["sourceInputSamplesDigest"]=json!(digest("control.mechanism.source-input-samples",&samples)?);
  contract["sourceInputSamplesCount"]=json!(samples.as_array().map_or(0,Vec::len));
  contract.as_object_mut().unwrap().remove("sourceInputSamples");
 }Ok(())
}
pub(super) fn conversational_contract(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let terms=words(original);
 // Require an explicit constructive output, not merely a question about
 // choosing a real-world item. The inferred mechanism has no host effects.
 if !terms.first().is_some_and(|v|matches!(v.as_str(),"assign"|"allocate"|"arrange"|"order"|"schedule"|"choose"))||
     !(has(&terms,"return")||has(&terms,"report")){return Ok(None);}
 let mut contract=derive_original_contract(original,root,memory,cancel)?;
 if contract["complete"]!=true{return Ok(None);}
 normalize_contract_samples(&mut contract)?;Ok(Some(contract))
}
pub(super) fn invent(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if q["operation"]=="cognition.engineering.mechanism.invent"&&super::replica_invention::recognizes(q)?{return super::replica_invention::invent(q,cancel);}
 if q["operation"]=="cognition.engineering.mechanism.invent"&&super::index_invention::recognizes(q)?{return super::index_invention::invent(q,cancel);}
 if q["operation"]=="cognition.engineering.mechanism.invent"&&super::graph_recurrence_invention::recognizes(q)?{return super::graph_recurrence_invention::invent(q,cancel);}
 if q["operation"]=="cognition.engineering.mechanism.invent"&&super::lifecycle_invention::recognizes(q)?{return super::lifecycle_invention::invent(q,cancel);}
 let original=nonempty(q,"objective")?;let source=nonempty(q,"sourceRoot")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let identity=invention_pin(q)?;
 let mut state=if let Some(cursor)=q.get("checkpoint"){
  let s=&cursor["state"];if cursor["digest"]!=digest("control.mechanism.invention.cursor",s)?||s["inputDigest"]!=identity{return Err("E_REVISION: original mechanism objective or cursor changed".into());}s.clone()
 }else{
  let mut contract=if q["operation"]=="cognition.engineering.mechanism.invent_from_source"{super::mechanism_owned_predicate::derive(q,memory,cancel)?}else{
   derive_original_contract(&original,&source,memory,cancel)?
  };
  if contract["complete"]!=true{return Ok(json!({"schema":"asterion.control.mechanism-invention/1","state":"mechanism-contract-unresolved","contract":contract,"generalEngineeringQualified":false,"publicationAuthorized":false}));}
  let scenarios=if contract["sourcePredicateAcquiredNotInvented"]==true||contract["predicateDerivedFromOriginalObjective"]==true{
    let rows=super::mechanism_owned_predicate::prospective(&contract,cancel)?;
    normalize_contract_samples(&mut contract)?;rows
  }else{prospective(&contract,cancel)?};
  let programs=json!([{"strategy":"constraint-propagating","propagation":true},{"strategy":"complete-enumerative","propagation":false}]);
  json!({"schema":"asterion.control.mechanism-invention-cursor/1","inputDigest":identity,"objective":original,"sourceRoot":source,"contract":contract,"scenarios":scenarios,"candidates":programs,
    "phase":"candidate-evaluation","strategy":0,"case":0,"receipts":[],"strategies":[],"vm":null,"program":null})
 };
 if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
 let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));let Some(remaining)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
 if state["phase"]=="emit"{return source_result(&state,remaining,held);}
 let final_phase=state["phase"]=="final-evaluation";
 let strategy=state["strategy"].as_u64().unwrap_or(0)as usize;
 if state["program"].is_null(){
  let candidate=&state["candidates"][strategy];let program=compile(&state["contract"],candidate["propagation"]==true)?;super::analysis::pure_closed(&program)?;
  state["program"]=program;return suspended(&state,Value::Null);
 }
 let cases=state["scenarios"].as_array().ok_or("E_CHECKPOINT: prospective mechanism cases")?;
 let next=cases.iter().enumerate().skip(state["case"].as_u64().unwrap_or(0)as usize).find(|(_,row)|(row["partition"]=="final-evaluation")==final_phase).map(|(i,row)|(i,row.clone()));
 let Some((at,case))=next else{
  if final_phase{state["phase"]=json!("emit");return suspended(&state,Value::Null);}
  let current=state["candidates"][strategy]["strategy"].clone();
  let rows=state["receipts"].as_array().unwrap().iter().filter(|r|r["strategy"]==current&&r["partition"]!="final-evaluation").collect::<Vec<_>>();
  let wanted=cases.iter().filter(|r|r["partition"]!="final-evaluation").count();
  let passed=rows.len()==wanted&&rows.iter().all(|r|r["matched"]==true);
  let dominated=rows.iter().any(|r|r["selectionDisposition"]=="observed-cost-dominated");let semantic_failed=rows.iter().any(|r|r["matched"]==false);
  let worst=rows.iter().filter_map(|r|r["nativeSteps"].as_u64()).max().unwrap_or(u64::MAX);
  let total=rows.iter().filter_map(|r|r["nativeSteps"].as_u64()).sum::<u64>();
  let program_digest=digest("control.mechanism.strategic-program",&state["program"])?;state["strategies"].as_array_mut().unwrap().push(json!({"index":strategy,"strategy":current,"programDigest":program_digest,"allCandidateCasesPassed":passed,"observedCostDominance":dominated,"semanticFailureEstablished":semantic_failed,"worstObservedSteps":worst,"totalObservedSteps":total}));
  let next=strategy+1;
  if next<state["candidates"].as_array().unwrap().len(){state["strategy"]=json!(next);state["case"]=json!(0);state["program"]=Value::Null;return suspended(&state,Value::Null);}
  let summaries=state["strategies"].as_array().unwrap();
  let Some(best)=summaries.iter().filter(|r|r["allCandidateCasesPassed"]==true).min_by_key(|r|(r["worstObservedSteps"].as_u64().unwrap_or(u64::MAX),r["totalObservedSteps"].as_u64().unwrap_or(u64::MAX))).cloned()else{
    return Ok(json!({"schema":"asterion.control.mechanism-invention/1","state":"native-mechanism-candidates-unresolved","complete":true,"objectiveComplete":false,"originalObjective":original,"contract":state["contract"],"nativeProspectiveAssessment":state["receipts"],"strategies":state["strategies"],"publicationAuthorized":false,"generalEngineeringQualified":false}));
  };
  let best_index=best["index"].as_u64().unwrap()as usize;
  let program=compile(&state["contract"],state["candidates"][best_index]["propagation"]==true)?;
  if best["programDigest"]!=digest("control.mechanism.strategic-program",&program)?{return Err("E_INTEGRITY: selected mechanism program was not reconstructed exactly".into());}
  state["program"]=program;state["selected"]=best;state["strategy"]=json!(best_index);
  state["candidates"]=Value::Null;state["phase"]=json!("final-evaluation");state["case"]=json!(0);return suspended(&state,Value::Null);
 };
 let strategy_name=if final_phase{state["selected"]["strategy"].clone()}else{state["candidates"][strategy]["strategy"].clone()};
 let program=&state["program"];
 if state["vm"].is_null(){state["vm"]=crate::cognition::continuation::start(program,&json!({"problem":case["input"]}))?;state["case"]=json!(at);return suspended(&state,Value::Null);}
 let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(remaining);
 let result=crate::cognition::continuation::resume(&state["vm"],&grant,cancel)?;
 if result["state"]=="suspended"{
  // An incumbent's worst completed candidate-scenario cost is a proven
  // upper bound for selection. A competing strategy that already consumed
  // more steps on one scenario cannot beat it under this minimax criterion.
  // This is a relative optimization decision, not a lifetime work ceiling
  // or a conclusion that the competing algorithm is semantically wrong.
  if !final_phase{
   let incumbent=state["strategies"].as_array().into_iter().flatten().filter(|r|r["allCandidateCasesPassed"]==true)
      .filter_map(|r|r["worstObservedSteps"].as_u64()).min();
   let steps=result["receipt"]["totalSteps"].as_u64().unwrap_or(0);
   if incumbent.is_some_and(|best|steps>best){
    state["receipts"].as_array_mut().unwrap().push(json!({"strategy":strategy_name,"partition":case["partition"],"caseId":case["id"],"matched":Value::Null,
     "nativeSteps":steps,"nativeWork":result["receipt"]["totalNativeWork"],"selectionDisposition":"observed-cost-dominated","incumbentWorstCompletedSteps":incumbent,"semanticIncorrectnessEstablished":false}));
    state["vm"]=Value::Null;state["case"]=json!(state["scenarios"].as_array().unwrap().len());return suspended(&state,Value::Null);
   }
  }
  state["vm"]=result["checkpoint"].clone();let mut b=result["blocker"].clone();super::include_parent_memory(&mut b,held);return suspended(&state,b);
 }
 let matched=result["state"]=="completed"&&validate_expected(&state["contract"],&case["input"],&result["result"],case["expectedSatisfiable"].as_bool(),cancel)?;
 state["receipts"].as_array_mut().unwrap().push(json!({"strategy":strategy_name,"partition":case["partition"],"caseId":case["id"],"matched":matched,"nativeSteps":result["receipt"]["totalSteps"],"nativeWork":result["receipt"]["totalNativeWork"],"observedFailure":if matched{Value::Null}else{result["result"].clone()}}));
 state["vm"]=Value::Null;state["case"]=json!(at+1);
 if !matched&&final_phase{return Ok(json!({"schema":"asterion.control.mechanism-invention/1","state":"frozen-mechanism-failed-prospective-evaluation","complete":true,"objectiveComplete":false,"contract":state["contract"],"nativeProspectiveAssessment":state["receipts"],"selectedStrategy":state["selected"],"publicationAuthorized":false,"generalEngineeringQualified":false}));}
 suspended(&state,Value::Null)
}
