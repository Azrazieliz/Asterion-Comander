//! Invent arbitrary typed relational inference algorithms from original rules.
//! Derive variable bindings, join order, recursive positive fixed points and
//! safe stratified negative dependencies. The emitted algorithm is source IR,
//! not a graph/domain runtime selected by the application's name.
#[path="relational_delta_optimizer.rs"] mod relational_delta_optimizer;
use super::{analysis,digest,program,resident_bytes};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Serialize,Deserialize)]struct Relation{fields:Vec<(String,String)>,input:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Atom{relation:String,args:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Comparison{left:String,right:String,op:String}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct Rule{head:Atom,positive:Vec<Atom>,negative:Vec<Atom>,comparisons:Vec<Comparison>,join_order:Vec<usize>,source_clause:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Spec{relations:BTreeMap<String,Relation>,rules:Vec<Rule>,strata:BTreeMap<String,usize>,returns:Vec<String>}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<=40&&s.bytes().next().is_some_and(|c|c.is_ascii_alphabetic())&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn atom(s:&str)->Option<Atom>{let (r,a)=s.trim().split_once('(')?;let a=a.strip_suffix(')')?;let relation=r.trim();if !ident(relation){return None;}let args=a.split(',').map(str::trim).map(str::to_owned).collect::<Vec<_>>();if args.is_empty()||args.len()>4||args.iter().any(|a|!ident(a)){return None;}Some(Atom{relation:relation.into(),args})}
fn relation(s:&str,input:bool)->Option<(String,Relation)>{let(name,fields)=s.split_once(" with ")?;let name=name.trim();if !ident(name){return None;}let mut out=vec![];let mut unique=BTreeSet::new();for row in fields.split(','){let parts=row.split_whitespace().collect::<Vec<_>>();let [name,kind]=parts.as_slice()else{return None;};let kind=match *kind{"string"|"text"=>"string","integer"|"int"=>"integer","boolean"|"bool"=>"boolean",_=>return None};if !ident(name)||!unique.insert(*name){return None;}out.push((name.to_string(),kind.into()));}if out.is_empty()||out.len()>4{return None;}Some((name.into(),Relation{fields:out,input}))}
fn comparison(s:&str)->Option<Comparison>{for (separator,op)in [(" differs from ","ne"),(" equals ","eq"),(" at least ","ge"),(" at most ","le"),(" less than ","lt"),(" greater than ","gt"),(" != ","ne"),(" == ","eq"),(" < ","lt"),(" > ","gt")]{if let Some((a,b))=s.split_once(separator){if ident(a.trim())&&ident(b.trim()){return Some(Comparison{left:a.trim().into(),right:b.trim().into(),op:op.into()});}}}None}
fn bind_types(atom:&Atom,relations:&BTreeMap<String,Relation>,types:&mut BTreeMap<String,String>,allow_new:bool)->bool{let Some(r)=relations.get(&atom.relation)else{return false;};if r.fields.len()!=atom.args.len(){return false;}for(var,(_,kind))in atom.args.iter().zip(&r.fields){match types.get(var){Some(old)if old!=kind=>return false,Some(_)=>{},None if allow_new=>{types.insert(var.clone(),kind.clone());},None=>return false}}true}
fn join_order(atoms:&[Atom],relations:&BTreeMap<String,Relation>)->Vec<usize>{
 let mut todo=(0..atoms.len()).collect::<BTreeSet<_>>();let mut known=BTreeSet::<String>::new();let mut order=vec![];
 while !todo.is_empty(){let next=todo.iter().max_by_key(|i|{let a=&atoms[**i];let shared=a.args.iter().filter(|v|known.contains(*v)).count();let repeated=a.args.len()-a.args.iter().collect::<BTreeSet<_>>().len();(shared,repeated,std::cmp::Reverse(relations[&a.relation].fields.len()),std::cmp::Reverse(**i))}).copied().unwrap();todo.remove(&next);known.extend(atoms[next].args.iter().cloned());order.push(next);}
 order
}
fn relation_port(r:&Relation)->Value{
 use super::integrated_product::source_port_contract as port;
 port::array(port::record(r.fields.iter().map(|(name,kind)|(name.clone(),port::scalar(kind))).collect()))
}
pub(super) fn probe(original:&str,root:&str)->Result<Option<Value>,String>{
 let mut source=vec![];let mut start=0;for(end,ch)in original.char_indices().chain(std::iter::once((original.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){if start<end&&!original[start..end].trim().is_empty(){source.push(json!({"sourceRoot":root,"span":[start,end],"text":&original[start..end]}));}start=end.saturating_add(ch.len_utf8());}}
 let Some(title)=source.first().and_then(|x|x["text"].as_str())else{return Ok(None)};let title=title.trim().to_ascii_lowercase();if !title.contains("relational")||!title.contains("inference")||!title.split_whitespace().next().is_some_and(|x|matches!(x,"build"|"create"|"construct"|"design"|"implement")){return Ok(None);}
 let mut relations=BTreeMap::new();let mut unparsed=vec![];let mut returns=None;
 for(i,row)in source.iter().enumerate().skip(1){let raw=row["text"].as_str().unwrap().trim().to_ascii_lowercase();
  if let Some(s)=raw.strip_prefix("input relation "){let Some((name,r))=relation(s,true)else{return Ok(None)};if relations.insert(name,r).is_some(){return Ok(None);}}
  else if let Some(s)=raw.strip_prefix("derived relation "){let Some((name,r))=relation(s,false)else{return Ok(None)};if relations.insert(name,r).is_some(){return Ok(None);}}
  else if let Some(s)=raw.strip_prefix("rule "){unparsed.push((i,s.to_owned()));}
  else if let Some(s)=raw.strip_prefix("return "){let result=s.split(',').map(str::trim).map(str::to_owned).collect::<Vec<_>>();if result.is_empty()||returns.replace(result).is_some(){return Ok(None);}}
  else{return Ok(None);}
 }
 let Some(returns)=returns else{return Ok(None)};if !(2..=20).contains(&relations.len())||unparsed.is_empty()||unparsed.len()>32||returns.iter().any(|r|!relations.contains_key(r)){return Ok(None);}
 let mut rules=vec![];for (source_clause,raw)in unparsed{
  let Some((head,body))=raw.split_once(" when ")else{return Ok(None)};let Some(head)=atom(head)else{return Ok(None)};if relations.get(&head.relation).is_none_or(|r|r.input){return Ok(None);}
  let mut positive=vec![];let mut negative=vec![];let mut comparisons=vec![];
  for term in body.split(" and "){if let Some(s)=term.strip_prefix("not "){let Some(a)=atom(s)else{return Ok(None)};negative.push(a);}
   else if let Some(a)=atom(term){positive.push(a);}else if let Some(c)=comparison(term){comparisons.push(c);}else{return Ok(None);}}
  if positive.is_empty()||positive.len()>8||negative.len()>8||comparisons.len()>8{return Ok(None);}
  let mut types=BTreeMap::new();if positive.iter().any(|a|!bind_types(a,&relations,&mut types,true))||negative.iter().any(|a|!bind_types(a,&relations,&mut types,false))||!bind_types(&head,&relations,&mut types,false){return Ok(None);}
  if comparisons.iter().any(|c|types.get(&c.left).zip(types.get(&c.right)).is_none_or(|(a,b)|a!=b||!matches!(c.op.as_str(),"eq"|"ne")&&a!="integer")){return Ok(None);}
  let order=join_order(&positive,&relations);rules.push(Rule{head,positive,negative,comparisons,join_order:order,source_clause});
 }
 if relations.iter().any(|(name,r)|!r.input&&!rules.iter().any(|rule|rule.head.relation==*name)){return Ok(None);}
 // Negative cycles cannot be assigned a strictly descending dependency
 // stratum. Positive recursive cycles remain valid finite least fixed points.
 let mut strata=relations.keys().cloned().map(|name|(name,0usize)).collect::<BTreeMap<_,_>>();
 for round in 0..relations.len(){let mut changed=false;for rule in &rules{let needed=rule.positive.iter().map(|a|strata[&a.relation]).chain(rule.negative.iter().map(|a|strata[&a.relation]+1)).max().unwrap_or(0);
  let current=strata.get_mut(&rule.head.relation).unwrap();if needed>*current{*current=needed;changed=true;}}
  if !changed{break;}if round+1==relations.len(){return Ok(None);}
 }
 let spec=Spec{relations,rules,strata,returns};
 let ports=super::integrated_product::source_port_contract::contract(
  super::integrated_product::source_port_contract::record(spec.relations.iter().filter(|(_,r)|r.input).map(|(name,r)|(name.clone(),relation_port(r))).collect()),
  super::integrated_product::source_port_contract::record(spec.returns.iter().map(|name|(name.clone(),relation_port(&spec.relations[name]))).collect()));
 Ok(Some(json!({"schema":"asterion.control.relational-fixed-point-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"sourceClauses":source,"semantics":spec,"typedPorts":ports,"algorithm":"derive variable-equality join bindings and source-dependent strata, saturate each finite positive stratum to a least fixed point, then evaluate safe negated dependencies","outputOrderSemantics":"unordered sets of typed relation records; duplicate facts have no additional meaning","originalAlgorithmSpecified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn g(base:Value,k:&str)->Value{json!({"op":"get","value":base,"path":format!("/{k}")})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn iff(g:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":g,"then":a,"else":b})}
fn and(items:Vec<Value>)->Value{if items.is_empty(){c(json!(true))}else{json!({"op":"and","items":items})}}
fn append(x:Value,y:Value)->Value{json!({"op":"concat","args":[x,{"op":"array","items":[y]}]})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn fold(collection:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":collection,"initial":initial,"itemName":item,"indexName":format!("join_index_{item}_{acc}"),"accumulatorName":acc,"body":body})}
fn map(collection:Value,item:&str,body:Value)->Value{json!({"op":"map","value":collection,"itemName":item,"indexName":format!("map_index_{item}"),"body":body})}
fn filter(collection:Value,item:&str,body:Value)->Value{json!({"op":"filter","value":collection,"itemName":item,"indexName":format!("filter_index_{item}"),"body":body})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn call(name:&str,args:Vec<Value>)->Value{json!({"op":"call","name":name,"args":args})}
fn insert_unique(values:Value,item:Value)->Value{iff(cmp("in",item.clone(),values.clone()),values.clone(),append(values,item))}
fn union(existing:Value,new:Value,item:&str,acc:&str)->Value{fold(new,existing,item,acc,insert_unique(v(acc),v(item)))}
fn compile_rule(spec:&Spec,rule:&Rule)->Value{compile_rule_delta(spec,rule,None)}
fn compile_rule_delta(spec:&Spec,rule:&Rule,delta:Option<usize>)->Value{
 let mut bindings=c(json!([{}]));let mut known=BTreeSet::<String>::new();
 let mut order=rule.join_order.clone();if let Some(delta)=delta{order.retain(|i|*i!=delta);order.insert(0,delta);}
 for (index,at)in order.iter().enumerate(){let atom=&rule.positive[*at];let fields=&spec.relations[&atom.relation].fields;
  let env=format!("env_{index}");let row=format!("row_{index}");let collected=format!("collected_{index}");let nested=format!("nested_{index}");
  let mut result=known.iter().map(|x|(x.clone(),g(v(&env),x))).collect::<BTreeMap<_,_>>();let mut tests=vec![];
  for (var,(key,_))in atom.args.iter().zip(fields){let value=g(v(&row),key);if let Some(old)=result.get(var){tests.push(cmp("eq",old.clone(),value));}else{result.insert(var.clone(),value);}}
  let merged=json!({"op":"record","fields":result});let inner=fold(g(v(if delta==Some(*at){"delta"}else{"facts"}),&atom.relation),v(&collected),&row,&nested,iff(and(tests),append(v(&nested),merged),v(&nested)));
  bindings=fold(bindings,c(json!([])),&env,&collected,inner);known.extend(atom.args.iter().cloned());
 }
 let mut tests=vec![];for(i,atom)in rule.negative.iter().enumerate(){let row=format!("negative_row_{i}");let values=atom.args.iter().zip(&spec.relations[&atom.relation].fields).map(|(name,(key,_))|cmp("eq",g(v("joined"),name),g(v(&row),key))).collect::<Vec<_>>();
  tests.push(cmp("eq",len(filter(g(v("facts"),&atom.relation),&row,and(values))),c(json!(0))));}
 for compare in &rule.comparisons{tests.push(cmp(&compare.op,g(v("joined"),&compare.left),g(v("joined"),&compare.right)));}
 if !tests.is_empty(){bindings=filter(bindings,"joined",and(tests));}
 let head=spec.relations[&rule.head.relation].fields.iter().zip(&rule.head.args).map(|((field,_),var)|(field.clone(),g(v("bound"),var))).collect::<BTreeMap<_,_>>();
 map(bindings,"bound",json!({"op":"record","fields":head}))
}
fn build_at(spec:&Spec,prefix:&str)->Result<Value,String>{
 let mut functions=BTreeMap::new();for (i,rule)in spec.rules.iter().enumerate(){functions.insert(format!("inference_rule_{i}"),json!({"parameters":["facts"],"body":compile_rule(spec,rule)}));}
 let mut facts=BTreeMap::new();let mut domain=c(json!(0));
 for (name,r)in &spec.relations{if r.input{let input=json!({"op":"input","path":format!("{prefix}/{name}")});
   facts.insert(name.clone(),union(c(json!([])),input.clone(),"original_row","unique_rows"));
   // Count scalar occurrences rather than materializing a distinct domain.
   // This is a safe upper bound even across unlike typed scalar domains.
   domain=json!({"op":"integer","operator":"add","args":[domain,{"op":"integer","operator":"mul","args":[len(input),c(json!(r.fields.len()))]}]});
  }else{facts.insert(name.clone(),c(json!([])));}}
 let mut current=json!({"op":"record","fields":facts});let max=spec.strata.values().copied().max().unwrap_or(0);
 for level in 0..=max{
  let rules=spec.rules.iter().enumerate().filter(|(_,r)|spec.strata[&r.head.relation]==level).collect::<Vec<_>>();if rules.is_empty(){continue;}
  let mut next=v("facts");for(i,rule)in rules{
   let name=format!("rule_facts_{i}");let old=v(&name);let fresh=call(&format!("inference_rule_{i}"),vec![old.clone()]);
   let merged=union(g(old.clone(),&rule.head.relation),fresh,"derived_row","relation_set");
   let fields=spec.relations.keys().map(|k|(k.clone(),if k==&rule.head.relation{merged.clone()}else{g(old.clone(),k)})).collect::<BTreeMap<_,_>>();
   next=letv(&name,next,json!({"op":"record","fields":fields}));
  }
  let apply=format!("inference_stratum_{level}");functions.insert(apply.clone(),json!({"parameters":["facts"],"body":next}));
  // Range-restricted heads introduce no new scalar values. Each derived
  // relation has at most |active domain|^arity distinct tuples. This bound
  // grows from actual source data, not a hardcoded iteration count.
  let mut maximum=c(json!(1));for(name,r)in &spec.relations{if !r.input&&spec.strata[name]==level{let mut n=c(json!(1));for _ in &r.fields{n=json!({"op":"integer","operator":"mul","args":[n,v("domain_count")]});}
    maximum=json!({"op":"integer","operator":"add","args":[maximum,n]});}}
  let old=g(v("iterative"),"facts");let updated=call(&apply,vec![old.clone()]);let body=letv("next_facts",updated,json!({"op":"record","fields":{"facts":v("next_facts"),"changed":cmp("ne",v("next_facts"),old)}}));
  let iteration=json!({"op":"iterate","stateName":"iterative","indexName":"round","initial":{"op":"record","fields":{"facts":current,"changed":c(json!(true))}},"maximum":maximum,"condition":g(v("iterative"),"changed"),"body":body});
  current=letv(&format!("saturation_{level}"),iteration,json!({"op":"assert","condition":g(v(&format!("saturation_{level}")),"complete"),"code":"E_RELATIONAL_FIXED_POINT_NOT_REACHED","value":g(g(v(&format!("saturation_{level}")),"state"),"facts")}));
 }
 let output=letv("final_facts",current,json!({"op":"record","fields":spec.returns.iter().map(|k|(k.clone(),g(v("final_facts"),k))).collect::<BTreeMap<_,_>>() }));
 let p=program(letv("domain_count",domain,output),&functions);analysis::pure_closed(&p)?;Ok(p)
}
fn build(spec:&Spec)->Result<Value,String>{build_at(spec,"/problem")}
/// The observation-driven rule learner uses the same typed fixed-point
/// lowering as explicit symbolic requirements, but derives the rule bodies
/// itself. Direct public input records require no historical problem wrapper.
pub(super) fn compile_inferred_rules(semantics:&Value)->Result<Value,String>{
 let mut spec:Spec=serde_json::from_value(semantics.clone()).map_err(|e|e.to_string())?;
 if spec.rules.is_empty()||spec.rules.len()>32||spec.relations.is_empty(){return Err("E_SCOPE: inferred finite rule inventory".into());}
 for rule in &mut spec.rules{let mut types=BTreeMap::new();if rule.positive.is_empty()||rule.positive.iter().any(|a|!bind_types(a,&spec.relations,&mut types,true))||!bind_types(&rule.head,&spec.relations,&mut types,false)||spec.relations[&rule.head.relation].input||!rule.negative.is_empty()||rule.comparisons.iter().any(|c|types.get(&c.left).zip(types.get(&c.right)).is_none_or(|(a,b)|a!=b||!matches!(c.op.as_str(),"eq"|"ne")&&a!="integer")){return Err("E_TYPE: inferred recursive rule is not range restricted and typed".into());}rule.join_order=join_order(&rule.positive,&spec.relations);}
 if spec.strata.len()!=spec.relations.len()||spec.strata.values().any(|s|*s!=0)||spec.returns.iter().any(|x|spec.relations.get(x).is_none_or(|r|r.input)){return Err("E_SCOPE: positive finite inferred relation program required".into());}
 build_at(&spec,"")
}
/// Reuse the native finite relational compiler for independently acquired
/// source-bound rules, including safe negative dependencies. The relations,
/// joins, predicate bindings, recursion and stratification are derived from
/// the supplied semantic graph. No fixed graph-algorithm name, example count,
/// argument name or fixed iteration ceiling selects an implementation.
fn source_rule_strata(spec:&mut Spec,b:&mut super::transfer_learning::Budget,c:&AtomicBool)->Result<(),String>{
 if spec.relations.is_empty()||spec.rules.is_empty()||spec.returns.is_empty(){return Err("E_SCOPE: source-bound relational objective lacks rules or outputs".into());}
 for (name,relation) in &spec.relations{
  if !ident(name)||relation.fields.is_empty()||relation.fields.iter().map(|(n,_)|n).collect::<BTreeSet<_>>().len()!=relation.fields.len()||relation.fields.iter().any(|(n,k)|!ident(n)||!matches!(k.as_str(),"string"|"integer"|"boolean")){return Err("E_TYPE: source-derived relational field identity or type".into());}
  if !relation.input&&!spec.rules.iter().any(|rule|rule.head.relation==*name){return Err("E_SCOPE: original derived relation has no rule".into());}
 }
 for rule in &mut spec.rules{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source-bound relational rule validation".into());}
  let count=rule.positive.len().saturating_add(rule.negative.len()).saturating_add(rule.comparisons.len()).max(1)as u64;b.spend(1,count)?;
  let mut types=BTreeMap::new();
  if rule.positive.is_empty()||rule.positive.iter().any(|a|!bind_types(a,&spec.relations,&mut types,true))||!bind_types(&rule.head,&spec.relations,&mut types,false)||spec.relations[&rule.head.relation].input||rule.negative.iter().any(|a|!bind_types(a,&spec.relations,&mut types,false)){return Err("E_TYPE: source rule not finite, typed and range restricted".into());}
  if rule.comparisons.iter().any(|p|types.get(&p.left).zip(types.get(&p.right)).is_none_or(|(a,z)|a!=z||!matches!(p.op.as_str(),"eq"|"ne"|"lt"|"le"|"gt"|"ge")||!matches!(p.op.as_str(),"eq"|"ne")&&a!="integer")){return Err("E_TYPE: exact typed source-rule comparison".into());}
  rule.join_order=join_order(&rule.positive,&spec.relations);
 }
 if spec.returns.iter().any(|x|spec.relations.get(x).is_none_or(|r|r.input)){return Err("E_SCOPE: original derived relational outputs not present".into());}
 let mut strata=spec.relations.keys().cloned().map(|name|(name,0usize)).collect::<BTreeMap<_,_>>();
 for round in 0..strata.len(){let mut changed=false;
  for rule in &spec.rules{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original relational stratum inference".into());}b.spend(1,(rule.positive.len()+rule.negative.len()).max(1)as u64)?;
   let required=rule.positive.iter().map(|a|strata[&a.relation]).chain(rule.negative.iter().map(|a|strata[&a.relation]+1)).max().unwrap_or(0);
   let level=strata.get_mut(&rule.head.relation).unwrap();if required>*level{*level=required;changed=true;}
  }
  if !changed{spec.strata=strata;return Ok(());}
  if round+1==strata.len(){return Err("E_SCOPE: negative cycle has no stratified original rule semantics".into());}
 }
 Err("E_SCOPE: original relational stratum inference unresolved".into())
}
/// Normalize original data into the actually consumed relation operands once
/// and re-use those exact immutable values throughout the inferred rule
/// program. The adapters and output realization are source-derived native
/// expressions, not host calls or a domain-specific generator.
pub(super) fn compile_source_bound_rules(semantics:&Value,adapters:&BTreeMap<String,Value>,output_projection:&Value,b:&mut super::transfer_learning::Budget,cancel:&AtomicBool)->Result<Value,String>{
 let mut spec:Spec=serde_json::from_value(semantics.clone()).map_err(|e|e.to_string())?;
 b.memory(semantics)?;source_rule_strata(&mut spec,b,cancel)?;
 let expected=spec.relations.iter().filter(|(_,r)|r.input).map(|(n,_)|n).collect::<BTreeSet<_>>();
 if expected!=adapters.keys().collect::<BTreeSet<_>>(){return Err("E_SCOPE: exact source-derived relation adapter inventory required".into());}
 let mut p=build_at(&spec,"")?;
 fn rebind(n:&mut Value,expected:&BTreeSet<&String>,b:&mut super::transfer_learning::Budget,c:&AtomicBool)->Result<(),String>{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original relation operand binding".into());}
  b.spend(1,1)?;
  if n["op"]=="input"{let path=n["path"].as_str().ok_or("E_INTEGRITY: inferred relation input path")?;let name=path.strip_prefix('/').ok_or("E_TYPE: relation source path")?;if !expected.iter().any(|v|v.as_str()==name){return Err("E_SCOPE: non-original input in source-bound relation plan".into());}*n=g(v("original_source_relation_values"),name);return Ok(());}
  if let Some(fields)=n.as_object_mut(){for x in fields.values_mut(){rebind(x,expected,b,c)?;}}else if let Some(rows)=n.as_array_mut(){for x in rows{rebind(x,expected,b,c)?;}}
  Ok(())
 }
 rebind(&mut p["body"],&expected,b,cancel)?;if let Some(functions)=p["functions"].as_object_mut(){for f in functions.values_mut(){rebind(f,&expected,b,cancel)?;}}
 let body=p["body"].take();let bound=json!({"op":"record","fields":adapters});
 p["body"]=letv("original_source_relation_values",bound,letv("original_source_relation_results",body,output_projection.clone()));
 analysis::pure_closed(&p)?;b.memory(&p)?;
 Ok(json!({"schema":"asterion.control.source-bound-stratified-relational-program/1","actualOriginalTypedRuleSemantics":spec,"program":p,"actualSourceRelationAdapters":adapters,"actualSourceOutputProjection":output_projection,"actualOriginalDerivedRuleStrata":true,"actualOriginalAlgebraNotSelectedByDomainName":true,"actualOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
fn oracle(spec:&Spec,input:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut facts=BTreeMap::<String,Vec<Value>>::new();for(name,r)in &spec.relations{let mut rows=vec![];if r.input{for row in input[name].as_array().ok_or("E_TYPE: original facts collection")?{if !rows.contains(row){rows.push(row.clone());}}}facts.insert(name.clone(),rows);}
 fn unify(atom:&Atom,row:&Value,spec:&Spec,env:&BTreeMap<String,Value>)->Option<BTreeMap<String,Value>>{let mut env=env.clone();for(arg,(field,_))in atom.args.iter().zip(&spec.relations[&atom.relation].fields){let value=row.get(field)?;if let Some(old)=env.get(arg){if old!=value{return None;}}else{env.insert(arg.clone(),value.clone());}}Some(env)}
 fn join(i:usize,rule:&Rule,spec:&Spec,facts:&BTreeMap<String,Vec<Value>>,env:&BTreeMap<String,Value>,out:&mut Vec<Value>,cancel:&AtomicBool)->Result<(),String>{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original relational oracle".into());}
  if i<rule.positive.len(){let atom=&rule.positive[i];for row in &facts[&atom.relation]{if let Some(bound)=unify(atom,row,spec,env){join(i+1,rule,spec,facts,&bound,out,cancel)?;}}return Ok(());}
  for atom in &rule.negative{if facts[&atom.relation].iter().any(|row|unify(atom,row,spec,env).is_some()){return Ok(());}}
  for c in &rule.comparisons{let a=&env[&c.left];let b=&env[&c.right];let truth=match c.op.as_str(){"eq"=>a==b,"ne"=>a!=b,"lt"=>a.as_i64()<b.as_i64(),"le"=>a.as_i64()<=b.as_i64(),"gt"=>a.as_i64()>b.as_i64(),"ge"=>a.as_i64()>=b.as_i64(),_=>false};if !truth{return Ok(());}}
  let row=json!(spec.relations[&rule.head.relation].fields.iter().zip(&rule.head.args).map(|((k,_),var)|(k.clone(),env[var].clone())).collect::<BTreeMap<_,_>>());if !out.contains(&row){out.push(row);}Ok(())
 }
 let max=spec.strata.values().copied().max().unwrap_or(0);for level in 0..=max{let mut changed=true;while changed{changed=false;for rule in spec.rules.iter().filter(|r|spec.strata[&r.head.relation]==level){let mut additions=vec![];join(0,rule,spec,&facts,&BTreeMap::new(),&mut additions,cancel)?;let target=facts.get_mut(&rule.head.relation).unwrap();for row in additions{if !target.contains(&row){target.push(row);changed=true;}}}}}
 Ok(json!(spec.returns.iter().map(|k|(k.clone(),facts[k].clone())).collect::<BTreeMap<_,_>>()))
}
fn canonical_sets(v:&Value)->Result<Value,String>{let fields=v.as_object().ok_or("E_TYPE: inference output relation map")?;let mut result=BTreeMap::new();for(k,rows)in fields{let mut rows=rows.as_array().cloned().ok_or("E_TYPE: inference output fact collection")?;rows.sort_by_key(Value::to_string);let count=rows.len();rows.dedup();if rows.len()!=count{return Err("E_EVIDENCE: duplicate generated relational fact".into());}result.insert(k.clone(),json!(rows));}Ok(json!(result))}
fn sample(kind:&str,i:usize)->Value{match kind{"string"=>json!(format!("entity_{i}")),"integer"=>json!(i as i64-2),_=>json!(i%2==0)}}
fn cases(spec:&Spec,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];for seed in 0..6{let mut map=BTreeMap::new();for(index,(name,r))in spec.relations.iter().filter(|(_,r)|r.input).enumerate(){
  let mut rows=(0..5).map(|i|json!(r.fields.iter().enumerate().map(|(j,(field,kind))|(field.clone(),sample(kind,(i+j+seed+index)%5))).collect::<BTreeMap<_,_>>())).collect::<Vec<_>>();
  if seed==3&&!rows.is_empty(){rows.push(rows[0].clone());}if seed==4&&index%2==0||seed==5{rows.clear();}map.insert(name.clone(),json!(rows));
 }
 let input=json!(map);let expected=canonical_sets(&oracle(spec,&input,cancel)?)?;out.push(json!({"input":{"problem":input},"expected":expected,"origin":"source-schema shared-domain relational boundary facts","independentlyAuthored":false}));
 }Ok(out)
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().ok_or("E_TYPE: original inference objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: original inference source")?;
 let Some(contract)=probe(objective,root)?else{return Ok(json!({"state":"native-relational-fixed-point-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let spec:Spec=serde_json::from_value(contract["semantics"].clone()).map_err(|e|e.to_string())?;let p=build(&spec)?;let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: inference source retention")?;grant["memoryBytes"]=json!(memory);
 let mut evaluations=cases(&spec,cancel)?;for row in &mut evaluations{let run=crate::cognition::continuation::run(&p,&row["input"],&grant,cancel)?;if run["state"]!="completed"||canonical_sets(&run["result"])?!=row["expected"]{return Ok(json!({"state":"native-relational-fixed-point-verification-unresolved","complete":false,"contract":contract,"witness":row,"native":run,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}row["actual"]=run["result"].clone();row["matched"]=json!(true);row["nativeSteps"]=json!(run["receipt"]["totalSteps"].as_u64().unwrap_or(0));}
 // Independently validate a derived generic optimization against original
 // rule semantics before allowing it to replace exact baseline source.
 let baseline_steps=evaluations.iter().map(|r|r["nativeSteps"].as_u64().unwrap_or(0)).sum::<u64>();
 let mut optimized_record=json!({"selected":false,"baselineNativeSteps":baseline_steps});let mut selected=p;
 if let Ok((candidate,mut evidence))=relational_delta_optimizer::build_optimized(&spec){
  let mut alternative=vec![];let mut complete=true;let mut steps=0u64;for row in &evaluations{
   let run=match crate::cognition::continuation::run(&candidate,&row["input"],&grant,cancel){Ok(run)=>run,Err(e)=>{if cancel.load(Ordering::Acquire){return Err(e);}complete=false;break;}};
   if run["state"]!="completed"||canonical_sets(&run["result"]).ok().as_ref()!=Some(&row["expected"]){complete=false;break;}
   let count=run["receipt"]["totalSteps"].as_u64().unwrap_or(0);steps=steps.saturating_add(count);let mut row=row.clone();row["actual"]=run["result"].clone();row["nativeSteps"]=json!(count);alternative.push(row);
  }
  let choose=complete&&steps>0&&baseline_steps>steps;evidence["selected"]=json!(choose);evidence["allOriginalContractCasesMatched"]=json!(complete);evidence["baselineNativeSteps"]=json!(baseline_steps);evidence["optimizedNativeSteps"]=json!(steps);if choose{selected=candidate;evaluations=alternative;}optimized_record=evidence;
 }
 let p=selected;let pin=digest("control.target-source-program",&p)?;let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let source=serde_json::to_string_pretty(&contract).map_err(|e|e.to_string())?;files.push(json!({"path":"relation-inference-contract.json","source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":"json"}));
 let result=json!({"schema":"asterion.control.native-relational-fixed-point/1","state":"native-relational-fixed-point-source-proposed","originalObjective":objective,"sourceRoot":root,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":evaluations,"complete":true,"objectiveComplete":false,"recursiveRuleAlgorithmDerived":true,"recursiveAlgorithmOptimization":optimized_record,"originalJoinBindingsAndStrataInferred":true,"domainSpecificGeneratorUsed":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: recursive relational source retention".into());}Ok(result)
}
