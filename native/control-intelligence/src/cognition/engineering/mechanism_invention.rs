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
  if has(&w,"return")||has(&w,"report")||has(&w,"possible")||has(&w,"impossible")||has(&w,"valid")||has(&w,"none"){used=true;}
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
fn compile(contract:&Value)->Result<Value,String>{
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
 let recurse=bind("narrow",call("propagate",vec![restricted,v("problem")]),cond(call("nonempty_domains",vec![v("narrow")]),call("search",vec![add(v("index"),c(json!(1))),v("next"),v("narrow"),v("problem")]),v("best")));
 let search_step=cond(get(v("best"),"ok"),v("best"),bind("next",extended,cond(call("partial_valid",vec![v("next"),v("problem")]),recurse,v("best"))));
 functions.insert("search".into(),fnrow(&["index","assignment","variables","problem"],
   cond(cmp("eq",v("index"),len(v("variables"))),
    cond(call("partial_valid",vec![v("assignment"),v("problem")]),status(true,v("assignment")),empty.clone()),
    bind("item",json!({"op":"at","value":v("variables"),"key":v("index")}),fold(get(v("item"),"domain"),empty,"choice","best",search_step)))));
 let variables=if mode=="positional"{map(get(v("problem"),"items"),"member",rec(vec![("id",v("member")),("domain",range(len(get(v("problem"),"items"))))]))}else{get(v("problem"),"variables")};
 let result=bind("initial_domains",call("propagate",vec![v("variables"),v("problem")]),cond(call("nonempty_domains",vec![v("initial_domains")]),call("search",vec![c(json!(0)),arr(vec![]),v("initial_domains"),v("problem")]),status(false,arr(vec![]))));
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
 for p in predicates{if let Some(field)=p["relationField"].as_str(){for edge in problem[field].as_array().ok_or("E_MECHANISM: relation rows")?{if !identifiers.contains(&edge["left"].to_string())||!identifiers.contains(&edge["right"].to_string()){return Ok(None);}}}}
 let mut indices=vec![0usize;items.len()];if items.iter().any(|(_,domain)|domain.is_empty()){return Ok(Some(false));}
 loop{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: independent complete-assignment verifier".into());}
  let assignment=items.iter().enumerate().map(|(i,(key,domain))|(key.to_string(),domain[indices[i]].clone())).collect::<BTreeMap<_,_>>();
  if satisfies(predicates,problem,&assignment)?{return Ok(Some(true));}
  let mut next=false;for i in (0..indices.len()).rev(){indices[i]+=1;if indices[i]<items[i].1.len(){next=true;break;}indices[i]=0;}
  if !next{return Ok(Some(false));}
 }
}
fn satisfies(predicates:&[Value],problem:&Value,assignment:&BTreeMap<String,Value>)->Result<bool,String>{
 for p in predicates{
  if p["quantifier"]=="all-pairwise-distinct"{if assignment.values().map(Value::to_string).collect::<BTreeSet<_>>().len()!=assignment.len(){return Ok(false);}continue;}
  let field=p["relationField"].as_str().ok_or("E_MECHANISM: relation name")?;
  for edge in problem[field].as_array().ok_or("E_MECHANISM: independent relation rows")?{
   let a=assignment.get(&edge["left"].to_string()).ok_or("E_MECHANISM: assignment left")?;let b=assignment.get(&edge["right"].to_string()).ok_or("E_MECHANISM: assignment right")?;
   let matches=match p["operator"].as_str(){Some("lt")=>a.as_i64().zip(b.as_i64()).is_some_and(|(x,y)|x<y),Some("ne")=>a!=b,Some("eq")=>a==b,_=>false};if !matches{return Ok(false);}
  }
 }Ok(true)
}
pub(super) fn validates(contract:&Value,problem:&Value,output:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let expected=oracle(contract,problem,cancel)?;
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
 satisfies(contract["predicates"].as_array().unwrap(),problem,&assignment)
}
fn prospective(contract:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mode=contract["domainMode"].as_str().unwrap();let predicates=contract["predicates"].as_array().unwrap();let mut result=vec![];
 for one in 0..8{let ids=(0..4).map(|i|format!("member_{one}_{i}")).collect::<Vec<_>>();
  let mut problem=if mode=="positional"{json!({"items":if one==5{vec![]}else{ids.clone()}})}else{json!({"variables":if one==5{vec![]}else{ids.iter().enumerate().map(|(i,id)|json!({"id":id,"domain":if one==3{vec![0]}else if one==6&&i==0{vec![]}else{vec![0,1,2,3]}})).collect::<Vec<_>>()}})};
  for predicate in predicates{let Some(field)=predicate["relationField"].as_str()else{continue;};let pairs:Vec<Value>=match one{0=>vec![json!({"left":ids[0],"right":ids[1]}),json!({"left":ids[1],"right":ids[2]})],1=>vec![json!({"left":ids[2],"right":ids[0]}),json!({"left":ids[0],"right":ids[1]})],2=>vec![json!({"left":ids[0],"right":ids[1]}),json!({"left":ids[1],"right":ids[0]})],3=>vec![json!({"left":ids[0],"right":ids[1]})],4=>vec![json!({"left":ids[0],"right":"missing-variable"})],_=>vec![]};problem[field]=json!(pairs);}
  if one==7{if mode=="positional"{problem["items"][3]=problem["items"][0].clone();}else{problem["variables"][3]["id"]=problem["variables"][0]["id"].clone();}}
  let expected=oracle(contract,&problem,cancel)?;
  result.push(json!({"id":digest("control.mechanism.prospective.case",&json!({"contract":contract,"ordinal":one}))?,"input":problem,"expectedSatisfiable":expected,"origin":"automatic finite-domain and relation edge cases; separate complete enumeration, same original contract","independentlyAuthored":false}));
 }
 Ok(result)
}
pub(super) fn invent(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=nonempty(q,"objective")?;let source=nonempty(q,"sourceRoot")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let contract=derive(&original,&source)?;
 if contract["complete"]!=true{return Ok(json!({"schema":"asterion.control.mechanism-invention/1","state":"mechanism-contract-unresolved","contract":contract,"generalEngineeringQualified":false,"publicationAuthorized":false}));}
 let program=compile(&contract)?;super::analysis::pure_closed(&program)?;
 let fingerprint=digest("control.mechanism.invention",&json!({"contract":contract,"program":program}))?;let class=format!("Mechanism{}",&fingerprint[..12]);
 let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),&program)?;
 let python=format!("{prelude}\ndef solve(problem):\n    return {expression}\n");
 let java=super::mechanism_java::compile(&program,&class)?;
 let scenarios=prospective(&contract,cancel)?;
 let result=json!({"schema":"asterion.control.mechanism-invention/1","state":"constraint-derived-mechanism-source-proposed","complete":true,"objectiveComplete":false,
  "originalObjective":original,"sourceRoot":source,"contract":contract,"program":program,"mechanismDigest":fingerprint,"prospectiveEvaluation":scenarios,
  "generatedFiles":[{"path":"mechanism.py","source":python,"sha256":asterion_store::persistence::hash(python.as_bytes()),"language":"python"},{"path":format!("{class}.java"),"source":java,"sha256":asterion_store::persistence::hash(java.as_bytes()),"language":"java"}],
  "provenance":{"reusedInfrastructure":"manually implemented finite-domain search compiler, primitive WP09 interpreter and generic source backends","generatedMechanism":"native derivation of relational contract, named owned functions, relation-specific monotonic domain propagation, recursive construction control/data flow and complete Python/Java source for this objective","algorithmProvidedByOwner":false,"predefinedApplicationFrameworkUsed":false,"domainSpecificImplementationTemplateCopied":false,"automaticCasesIndependentlyAuthored":false,"hostExecutionObserved":false,"androidDeviceExecuted":false},
  "originalSnapshotModified":false,"independentApplicationQualityEstablished":false,"generalEngineeringQualified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let required=resident_bytes(&result)?.saturating_mul(2);if required>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":required},"publicationAuthorized":false,"externalEffectsAuthorized":false}));}Ok(result)
}
