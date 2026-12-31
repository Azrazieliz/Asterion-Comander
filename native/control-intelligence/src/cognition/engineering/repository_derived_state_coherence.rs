//! Source-derived coherence of state held by interconnected receivers.
//! A derived result reused after an upstream mutation is not an absent
//! constructor field. Follow the actual value dependence, storage identity,
//! key projection and selective writer effects through the original classes.
//! All inferred repairs remain isolated source candidates for independent
//! behavior evaluation. Names alone cannot establish one of these contracts.
use super::*;

fn walk<'a>(n:&'a Value,p:&mut Vec<&'a Value>){if n.is_object(){p.push(n);for x in n.as_object().unwrap().values(){walk(x,p)}}else if let Some(a)=n.as_array(){for x in a{walk(x,p)}}}
fn nodes(n:&Value)->Vec<&Value>{let mut r=vec![];walk(n,&mut r);r}
fn methods(n:&Value)->impl Iterator<Item=&Value>{body(n,"body").iter().filter(|x|k(x)=="FunctionDef"&&body(x,"decorator_list").is_empty())}
fn formals(n:&Value)->Option<Vec<&str>>{let a=&n["args"];if !a["vararg"].is_null()||!a["kwarg"].is_null()||!body(a,"kwonlyargs").is_empty(){return None;}body(a,"posonlyargs").iter().chain(body(a,"args")).map(|x|x["arg"].as_str()).collect()}
fn assignment(n:&Value)->Option<(&Value,&Value)>{if k(n)=="Assign"&&body(n,"targets").len()==1{Some((&n["targets"][0],&n["value"]))}else{None}}
fn own_call<'a>(n:&'a Value,owner:&str)->Option<(&'a str,&'a str,&'a [Value])>{if k(n)!="Call"||!body(n,"keywords").is_empty(){return None;}let f=&n["func"];if k(f)!="Attribute"{return None;}Some((self_attr(&f["value"],owner)?,f["attr"].as_str()?,body(n,"args")))}
fn item<'a>(n:&'a Value,owner:&str)->Option<(&'a str,&'a Value)>{if k(n)!="Subscript"{return None;}Some((self_attr(&n["value"],owner)?,&n["slice"]))}
fn bool_return(n:&Value,v:bool)->bool{k(n)=="Return"&&k(&n["value"])=="Constant"&&n["value"]["value"].as_bool()==Some(v)}
fn null(n:&Value)->bool{k(n)=="Constant"&&n["value"].is_null()}
fn pointer_key(n:&Value)->Option<usize>{if k(n)=="Constant"{n["value"].as_u64().and_then(|v|usize::try_from(v).ok())}else{None}}
pub(super) fn exact_site(u:&Unit,n:&Value)->Value{span(&u.source,n).map(|(a,z)|json!({"actualOriginalSourcePath":u.path,"actualOriginalSourceSpan":[a,z],"actualOriginalSourceSha256":hash(&u.source[a..z]),"actualOriginalText":&u.source[a..z]})).unwrap_or(Value::Null)}
#[derive(Clone)]pub(super) struct Receiver<'a>{pub(super) unit:&'a Unit,pub(super) node:&'a Value,pub(super) allocation:Value}
fn located_class<'a>(units:&'a [Unit],u:&Unit,constructor:&str)->Option<(&'a Unit,&'a Value)>{
 let mut bindings=vec![];for row in body(&u.ast,"body"){if k(row)=="ImportFrom"&&row["level"].as_u64().unwrap_or(0)==0{let m=row["module"].as_str()?;for a in body(row,"names"){let original=a["name"].as_str()?;if a["asname"].as_str().unwrap_or(original)==constructor{bindings.push((m,original));}}}else if k(row)=="ClassDef"&&row["name"]==constructor{bindings.push((u.module.as_str(),constructor));}}
 let [(m,original)]=bindings.as_slice()else{return None;};
 if body(&u.ast,"body").iter().any(|row|matches!(k(row),"FunctionDef"|"AsyncFunctionDef")&&row["name"]==constructor||assignment(row).is_some_and(|(t,_)|name(t)==Some(constructor))){return None;}
 let matching=units.iter().filter(|x|x.module==*m).flat_map(|x|body(&x.ast,"body").iter().filter(move|n|k(n)=="ClassDef"&&n["name"]==*original).map(move|n|(x,n))).collect::<Vec<_>>();if matching.len()==1{Some(matching[0])}else{None}
}
fn direct_constructor<'a>(units:&'a[Unit],u:&'a Unit,call:&Value,shadowed:&BTreeSet<String>)->Option<Receiver<'a>>{
 if k(call)!="Call"{return None;}let symbol=name(&call["func"])?;if shadowed.contains(symbol){return None;}let(unit,node)=located_class(units,u,symbol)?;if sensitive(node["name"].as_str().unwrap_or(""))||!body(node,"bases").is_empty(){return None;}
 Some(Receiver{unit,node,allocation:json!({"actualOriginalConstructorAllocation":exact_site(u,call),"actualAllocatedClassSource":unit.path,"actualAllocatedClass":node["name"],"actualAllocationNotRuntimeReceipt":true})})
}
fn original_argument<'a>(call:&'a Value,formal:&str,position:usize)->Option<&'a Value>{
 let args=body(call,"args");if args.iter().any(|a|k(a)=="Starred")||body(call,"keywords").iter().any(|a|a["arg"].is_null()){return None;}
 let named=body(call,"keywords").iter().filter(|a|a["arg"]==formal).collect::<Vec<_>>();match(args.get(position),named.as_slice()){(Some(v),[])=>Some(v),(None,[v])=>Some(&v["value"]),_=>None}
}
/// Derive constructor-injected receiver classes from every exact original
/// caller that can be traced through its source-local dominating class
/// allocations. Distinct scopes and ambiguous/rebound paths are explicit
/// blockers, not inferred common class names or independent runtime proof.
fn injected_receivers<'a>(units:&'a[Unit],target_unit:&'a Unit,target_class:&'a Value,formals:&BTreeMap<String,usize>,b:&mut Budget,c:&AtomicBool)->Result<BTreeMap<String,Receiver<'a>>,String>{
 if formals.is_empty(){return Ok(BTreeMap::new());}
 type Site=(String,usize,usize);
 let mut all=BTreeSet::<Site>::new();let mut admitted=BTreeMap::<String,BTreeMap<Site,Receiver<'a>>>::new();
 let target=target_class["name"].as_str().unwrap_or("");
 let is_target=|u:&Unit,n:&Value|k(n)=="Call"&&name(&n["func"]).and_then(|symbol|located_class(units,u,symbol)).is_some_and(|(unit,node)|unit.path==target_unit.path&&node["name"]==target);
 for u in units{
  check(b,c)?;let source_nodes=nodes(&u.ast);b.spend(1,source_nodes.len()as u64)?;for n in source_nodes{if is_target(u,n){if let Some((a,z))=span(&u.source,n){all.insert((u.path.clone(),a,z));}}}
  let parameters=|f:&Value|body(&f["args"],"posonlyargs").iter().chain(body(&f["args"],"args")).chain(body(&f["args"],"kwonlyargs")).chain(std::iter::once(&f["args"]["vararg"])).chain(std::iter::once(&f["args"]["kwarg"])).filter_map(|a|a["arg"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  let mut blocks=vec![(body(&u.ast,"body"),BTreeSet::new())];
  for row in body(&u.ast,"body"){if k(row)=="FunctionDef"||k(row)=="AsyncFunctionDef"{blocks.push((body(row,"body"),parameters(row)));}else if k(row)=="ClassDef"{for f in methods(row){blocks.push((body(f,"body"),parameters(f)));}}}
  for (rows,mut shadowed) in blocks{
   let mut local=BTreeMap::<String,Receiver<'a>>::new();
   // Python function locals shadow imported names throughout the complete
   // lexical block, even before a later assignment. For allocation values
   // themselves the actual sequential binding remains source ordered.
   let mut dynamic_scope=false;for row in rows{for n in nodes(row){if k(n)=="Name"&&k(&n["ctx"])=="Store"{if let Some(v)=name(n){shadowed.insert(v.to_owned());}}if matches!(k(n),"Global"|"Nonlocal"){dynamic_scope=true;}}}
   if dynamic_scope{continue;}
   for row in rows{
    check(b,c)?;let direct=match k(row){"Assign"|"AnnAssign"=>Some(&row["value"]),"Return"|"Expr"=>Some(&row["value"]),_=>None};
    if let Some(expression)=direct{
     // A constructor returned inside a product/record or supplied to
     // another call is evaluated in this same lexical scope. Do not lose
     // it merely because the expression root is not the constructor.
     // Deferred closures, comprehensions and inline rebinding require
     // their own reaching-definition analysis and remain unresolved.
     let expression_nodes=nodes(expression);
     if !expression_nodes.iter().any(|n|matches!(k(n),"Lambda"|"GeneratorExp"|"ListComp"|"SetComp"|"DictComp"|"NamedExpr"|"Await"|"Yield"|"YieldFrom")){
      for call in expression_nodes.into_iter().filter(|n|k(n)=="Call"){
     if is_target(u,call)&&name(&call["func"]).is_some_and(|n|!shadowed.contains(n)){
      if let Some((a,z))=span(&u.source,call){
       for (formal,position) in formals{if let Some(arg)=original_argument(call,formal,*position){
        let resolved=if let Some(key)=name(arg){local.get(key).cloned()}else{direct_constructor(units,u,arg,&shadowed)};
        if let Some(mut found)=resolved{
         found.allocation=json!({"actualResolvedInjectedAllocation":found.allocation,"actualOriginalConstructorCallsite":exact_site(u,call),"actualOriginalBoundReceiverArgument":exact_site(u,arg),"actualOriginalConstructorFormal":formal,"actualOriginalConstructorFormalPosition":position,"actualSourceDominatingAllocationNotRuntimeReceipt":true});
         admitted.entry(formal.clone()).or_default().insert((u.path.clone(),a,z),found);
        }
       }}
      }
     }
    }
     }
    }
    // A direct assignment after every value evaluation extends the
    // reaching constructor binding. Branch/loop writes invalidate older
    // reaching facts instead of being treated as an unconditional value.
    if let Some((target,value))=assignment(row){if let Some(local_name)=name(target){
     let resolved=if let Some(prior)=name(value){local.get(prior).cloned()}else{direct_constructor(units,u,value,&shadowed)};
     local.remove(local_name);if let Some(mut source)=resolved{source.allocation=json!({"actualOriginalAllocationBinding":exact_site(u,row),"actualPreviousSourceAllocation":source.allocation});local.insert(local_name.to_owned(),source);}
     continue;
    }}
    for n in nodes(row){if k(n)=="Name"&&matches!(k(&n["ctx"]),"Store"|"Del"){if let Some(key)=name(n){local.remove(key);}}}
   }
  }
 }
 if all.is_empty(){return Ok(BTreeMap::new());}
 let mut receivers=BTreeMap::new();for(formal,rows)in admitted{
  if rows.keys().cloned().collect::<BTreeSet<_>>()!=all{continue;}
  let identities=rows.values().map(|r|(r.unit.path.clone(),r.node["name"].to_string())).collect::<BTreeSet<_>>();
  if identities.len()!=1{continue;}let mut representative=rows.values().next().unwrap().clone();
  representative.allocation=json!({"actualOriginalInjectedReceiverClassSource":representative.unit.path,"actualOriginalInjectedReceiverClass":representative.node["name"],"actualAllLocatedOriginalConstructorCallsites":rows.values().map(|r|&r.allocation).collect::<Vec<_>>(),"actualOriginalSourceCallsiteCount":all.len(),"actualUnknownExternalCallersNotQualified":true,"actualOriginalInjectedReceiverRequiresIndependentRuntimeVerification":true,"actualSharedConstructorCallsiteAnalysisForAllInjectedFormals":true});
  receivers.insert(formal,representative);
 }Ok(receivers)
}
pub(super) fn receivers<'a>(units:&'a[Unit],u:&'a Unit,class:&'a Value,b:&mut Budget,c:&AtomicBool)->Result<BTreeMap<String,Receiver<'a>>,String>{
 let mut out=BTreeMap::new();let Some(init)=methods(class).find(|n|n["name"]=="__init__")else{return Ok(out);};let Some(owner)=receiver(init)else{return Ok(out);};
 let formals=formals(init).unwrap_or_default();let requested=body(init,"body").iter().filter_map(assignment).filter_map(|(target,value)|{self_attr(target,owner)?;let formal=name(value)?;Some((formal.to_owned(),formals.iter().position(|v|*v==formal)?.checked_sub(1)?))}).collect::<BTreeMap<_,_>>();
 let injected=injected_receivers(units,u,class,&requested,b,c)?;
 for row in body(init,"body"){let Some((target,value))=assignment(row)else{continue;};let Some(field)=self_attr(target,owner).filter(|v|!sensitive(v))else{continue;};
  let resolved=if let Some(formal)=name(value){injected.get(formal).cloned()}else{
   let (constructor,injected)=if k(value)=="Call"{(value,false)}else if k(value)=="IfExp"&&name(&value["body"]).is_some()&&k(&value["orelse"])=="Call"{(&value["orelse"],true)}else{continue;};
   let Some(constructor_name)=name(&constructor["func"])else{continue;};let Some((unit,node))=located_class(units,u,constructor_name)else{continue;};if sensitive(node["name"].as_str().unwrap_or(""))||!body(node,"bases").is_empty(){continue;}
   Some(Receiver{unit,node,allocation:json!({"actualDefaultReceiverClass":node["name"],"actualReceiverClassSource":unit.path,"actualInjectedAlternativeRequiresIndependentInterfaceReview":injected})})
  };
  if let Some(mut r)=resolved{r.allocation["assignment"]=exact_site(u,row);r.allocation["actualReceiverClassSource"]=json!(r.unit.path);if out.insert(field.to_owned(),r).is_some(){return Ok(BTreeMap::new());}}
 }Ok(out)
}
pub(super) fn member_method<'a>(r:&Receiver<'a>,n:&str)->Option<&'a Value>{let rows=methods(r.node).filter(|v|v["name"]==n).collect::<Vec<_>>();if rows.len()==1&&!sensitive(n){Some(rows[0])}else{None}}
/// Exact lookup key: direct formal or one original tuple/list local alias.
fn key_parameters<'a>(method:&'a Value,key:&'a Value)->Option<Vec<&'a str>>{
 let source=if let Some(n)=name(key){let candidates=body(method,"body").iter().filter_map(assignment).filter(|(t,_)|name(t)==Some(n)).map(|(_,v)|v).collect::<Vec<_>>();match candidates.as_slice(){[]=>key,[v]=>v,_=>return None}}else{key};
 if matches!(k(source),"Tuple"|"List"){body(source,"elts").iter().map(name).collect()}else{Some(vec![name(source)?])}
}
fn reader_key(method:&Value)->Option<(String,Vec<usize>,Value)>{
 let args=formals(method)?;let owner=*args.first()?;let mut r=BTreeMap::<(String,Vec<usize>),Value>::new();for n in nodes(method){let Some((field,key))=item(n,owner)else{continue;};if k(&n["ctx"])!="Load"{continue;}let names=key_parameters(method,key)?;let positions=names.into_iter().map(|n|args.iter().position(|v|*v==n).and_then(|i|i.checked_sub(1))).collect::<Option<Vec<_>>>()?;r.insert((field.into(),positions),n.clone());}if r.len()!=1{return None;}let ((field,positions),node)=r.into_iter().next()?;Some((field,positions,node))
}
/// Selective deletion contracts are derived from iteration over exactly the
/// same observed container, one key projection and one matching deletion.
fn selective_clear(method:&Value,field:&str,key_index:usize)->Option<usize>{
 let args=formals(method)?;let owner=*args.first()?;let [loop_node]=body(method,"body")else{return None;};if k(loop_node)!="For"||!body(loop_node,"orelse").is_empty(){return None;}let key=name(&loop_node["target"])?;let iter=&loop_node["iter"];let container=if k(iter)=="Call"&&name(&iter["func"])==Some("list")&&body(iter,"args").len()==1&&body(iter,"keywords").is_empty(){&iter["args"][0]}else{return None;};if self_attr(container,owner)!=Some(field){return None;}
 let [cond]=body(loop_node,"body")else{return None;};if k(cond)!="If"||!body(cond,"orelse").is_empty(){return None;}let test=&cond["test"];if k(test)!="Compare"||body(test,"ops").len()!=1||test["ops"][0]["_type"]!="Eq"||body(test,"comparators").len()!=1{return None;}
 let project=|v:&Value|if k(v)=="Subscript"&&name(&v["value"])==Some(key){pointer_key(&v["slice"])==Some(key_index)}else{key_index==0&&name(v)==Some(key)};
 let (left,right)=(&test["left"],&test["comparators"][0]);let formal=if project(left){name(right)?}else if project(right){name(left)?}else{return None;};let ordinal=args.iter().position(|v|*v==formal)?.checked_sub(1)?;
 let [operation]=body(cond,"body")else{return None;};if k(operation)!="Delete"||body(operation,"targets").len()!=1{return None;}let (target,key_expr)=item(&operation["targets"][0],owner)?;if target!=field||name(key_expr)!=Some(key){return None;}Some(ordinal)
}
/// The store's key projection must originate from the actual computed
/// object being retained, not merely a coincidentally shared field name.
fn writeback_key_field(method:&Value,field:&str,key_index:usize)->Option<String>{
 let f=formals(method)?;let [owner,argument]=f.as_slice()else{return None;};let mut keys=vec![];
 for n in nodes(method){let Some((t,v))=assignment(n)else{continue;};let Some((container,key))=item(t,owner)else{continue;};if container!=field{continue;}if name(v)!=Some(*argument){return None;}let projected=if matches!(k(key),"Tuple"|"List"){body(key,"elts").get(key_index)?}else if key_index==0{key}else{return None;};if k(projected)!="Attribute"||name(&projected["value"])!=Some(*argument){return None;}keys.push(projected["attr"].as_str()?.to_owned());}
 if keys.len()==1{keys.pop()}else{None}
}
fn constructed_field<'a>(units:&[Unit],u:&Unit,expression:&'a Value,field:&str)->Option<&'a Value>{
 if k(expression)!="Call"||!body(expression,"keywords").is_empty(){return None;}let constructor=name(&expression["func"])?;let (def_unit,class)=located_class(units,u,constructor)?;
 if !body(class,"bases").is_empty(){return None;}let position=if let Some(init)=methods(class).find(|m|m["name"]=="__init__"){
  let f=formals(init)?;let owner=*f.first()?;let bindings=body(init,"body").iter().filter_map(assignment).filter(|(t,_)|self_attr(t,owner)==Some(field)).map(|(_,v)|v).collect::<Vec<_>>();let [v]=bindings.as_slice()else{return None;};let name=name(v)?;f.iter().position(|x|*x==name)?.checked_sub(1)?
 }else{
  // Resolve the actual standard dataclass constructor contract from its
  // imported decorator and field declaration order. Preserve uncertainty
  // for customized/inherited construction rather than infer from names.
  let [decorator]=body(class,"decorator_list")else{return None;};
  let function=if k(decorator)=="Call"{if !body(decorator,"args").is_empty()||body(decorator,"keywords").iter().any(|v|v["arg"]!="frozen"||v["value"]["value"].as_bool().is_none()){return None;}&decorator["func"]}else{decorator};
  let decorator_name=name(function)?;let declared=body(&def_unit.ast,"body").iter().any(|r|k(r)=="ImportFrom"&&r["module"]=="dataclasses"&&r["level"].as_u64().unwrap_or(0)==0&&body(r,"names").iter().any(|a|a["name"]=="dataclass"&&a["asname"].as_str().unwrap_or("dataclass")==decorator_name));
  if !declared{return None;}let fields=body(class,"body").iter().filter(|n|k(n)=="AnnAssign"&&n["value"].is_null()).map(|n|name(&n["target"])).collect::<Option<Vec<_>>>()?;fields.iter().position(|n|*n==field)?
 };body(expression,"args").get(position)
}
/// The source mutator must itself report precisely whether its keyed write
/// occurred. Rejection/unchanged returns occur before the write, and the
/// unique successful return is after it; no invented success test.
fn guarded_writer(method:&Value,field:&str)->Option<usize>{
 let args=formals(method)?;let owner=*args.first()?;let rows=body(method,"body");if rows.len()<2||!bool_return(rows.last()?,true){return None;}
 let mut write=None;for (i,row)in rows[..rows.len()-1].iter().enumerate(){if let Some((t,_))=assignment(row){if let Some((f,v))=item(t,owner){if f!=field||write.is_some(){return None;}let idx=args.iter().position(|x|Some(*x)==name(v))?.checked_sub(1)?;write=Some((i,idx));continue;}}
  if write.is_some()||k(row)!="If"||!body(row,"orelse").is_empty()||body(row,"body").iter().any(|n|!bool_return(n,false)&&k(n)!="Raise"){return None;}
 }write.map(|(_,idx)|idx)
}
fn cached_return(row:&Value,local:&str)->bool{if k(row)!="If"||!body(row,"orelse").is_empty(){return false;}let test=&row["test"];if k(test)!="Compare"||body(test,"ops").len()!=1||!matches!(k(&test["ops"][0]),"IsNot"|"NotEq")||body(test,"comparators").len()!=1||name(&test["left"])!=Some(local)||!null(&test["comparators"][0]){return false;}matches!(body(row,"body"),[r] if k(r)=="Return"&&name(&r["value"])==Some(local))}
fn writeback<'a>(rows:&'a [Value],owner:&str,derived:&str,value:&str)->Option<(&'a str,&'a Value)>{let hits=rows.iter().filter_map(|row|{let v=if k(row)=="Expr"{&row["value"]}else{return None;};let (r,m,args)=own_call(v,owner)?;if r==derived&&args.len()==1&&name(&args[0])==Some(value){Some((m,row))}else{None}}).collect::<Vec<_>>();if hits.len()==1{Some(hits[0])}else{None}}
pub(super) fn propose(units:&[Unit],objective:&str,b:&mut Budget,c:&AtomicBool)->Result<Vec<Patch>,String>{
 let objective_words=words(objective);let mut patches=vec![];
 for u in units{for class in body(&u.ast,"body").iter().filter(|n|k(n)=="ClassDef"){
  check(b,c)?;let members=receivers(units,u,class,b,c)?;if members.len()<2{continue;}
  for consumer in methods(class).filter(|m|m["name"]!="__init__"){check(b,c)?;let Some(owner)=receiver(consumer)else{continue;};let rows=body(consumer,"body");let consumer_name=consumer["name"].as_str().unwrap_or("");if !words(consumer_name).iter().any(|x|objective_words.contains(x)){continue;}
   for (at,row) in rows.iter().enumerate(){let Some((local,call))=assignment(row).and_then(|(t,v)|Some((name(t)?,v)))else{continue;};let Some((derived,lookup,lookup_args))=own_call(call,owner)else{continue;};if !rows.get(at+1).is_some_and(|v|cached_return(v,local)){continue;}let Some(derived_class)=members.get(derived)else{continue;};let Some(lookup_method)=member_method(derived_class,lookup)else{continue;};let Some((derived_store,lookup_keys,lookup_read))=reader_key(lookup_method)else{continue;};
    for (offset,build) in rows[at+2..].iter().enumerate(){check(b,c)?;let Some((result,expression))=assignment(build).and_then(|(t,v)|Some((name(t)?,v)))else{continue;};let Some((put_method,put_site))=writeback(&rows[at+3+offset..],owner,derived,result)else{continue;};let Some(put)=member_method(derived_class,put_method)else{continue;};
     for read_node in nodes(expression){let Some((upstream,read,read_args))=own_call(read_node,owner)else{continue;};if upstream==derived{continue;}let Some(up)=members.get(upstream)else{continue;};let Some(reader)=member_method(up,read)else{continue;};let Some((primary_store,primary_keys,primary_read))=reader_key(reader)else{continue;};let [primary_position]=primary_keys.as_slice()else{continue;};let Some(shared_consumer_name)=read_args.get(*primary_position).and_then(name)else{continue;};let matched=lookup_keys.iter().enumerate().filter(|(_,i)|lookup_args.get(**i).and_then(name)==Some(shared_consumer_name)).map(|(n,_)|n).collect::<Vec<_>>();let [key_index]=matched.as_slice()else{continue;};let Some(stored_key_field)=writeback_key_field(put,&derived_store,*key_index)else{continue;};if constructed_field(units,u,expression,&stored_key_field).and_then(name)!=Some(shared_consumer_name){continue;}
      let clearers=methods(derived_class.node).filter_map(|m|{let method_name=m["name"].as_str()?;if sensitive(method_name){return None;}let position=selective_clear(m,&derived_store,*key_index)?;let f=formals(m)?;if f.len()!=2||position!=0{return None;}Some(m)}).collect::<Vec<_>>();let [clear]=clearers.as_slice()else{continue;};let clear_name=clear["name"].as_str().unwrap_or("");
      for updater in methods(class){check(b,c)?;let Some(update_owner)=receiver(updater)else{continue;};let updater_name=updater["name"].as_str().unwrap_or("");if !words(updater_name).iter().any(|x|objective_words.contains(x)){continue;}let body=body(updater,"body");if body.len()<2{continue;}for (i,mutation)in body.iter().enumerate(){
       let Some((flag,value))=assignment(mutation).and_then(|(t,v)|Some((name(t)?,v)))else{continue;};let Some((receiver,writer,arguments))=own_call(value,update_owner)else{continue;};if receiver!=upstream{continue;}let Some(writer_method)=member_method(up,writer)else{continue;};let Some(write_key)=guarded_writer(writer_method,&primary_store)else{continue;};let Some(key_argument)=arguments.get(write_key).and_then(name)else{continue;};let Some(formal)=formals(updater)else{continue;};if !formal.iter().any(|x|*x==key_argument)||sensitive(key_argument)||sensitive(flag){continue;}
       let [return_row]=&body[i+1..]else{continue;};if k(return_row)!="Return"||name(&return_row["value"])!=Some(flag){continue;}
       if nodes(updater).iter().any(|n|own_call(n,update_owner).is_some_and(|(r,m,_)|r==derived&&m==clear_name)){continue;}
       let Some((a,z))=span(&u.source,return_row)else{continue;};let line=u.source[..a].rfind('\n').map_or(0,|x|x+1);let indent=&u.source[line..a];if !indent.bytes().all(|v|v==b' '||v==b'\t'){continue;}let deeper=if indent.contains('\t'){"\t"}else{"    "};let before=u.source[a..z].to_owned();let after=format!("if {flag}:\n{indent}{deeper}{update_owner}.{derived}.{clear_name}({key_argument})\n{indent}{before}");
       let proof=json!({"actualOriginalStateCoherenceDependency":true,"actualConsumerReceiverSource":derived_class.allocation,"actualUpstreamReceiverSource":up.allocation,"actualOriginalReusableLookup":exact_site(derived_class.unit,&lookup_read),"actualOriginalPrimaryRead":exact_site(up.unit,&primary_read),"actualOriginalConsumerSourceBuild":exact_site(u,build),"actualOriginalComputedValueStorage":exact_site(u,put_site),"actualOriginalDerivedStorageWriter":exact_site(derived_class.unit,put),"actualOriginalPrimaryMutation":exact_site(up.unit,writer_method),"actualOriginalPrimaryMutationCaller":exact_site(u,mutation),"actualOriginalSelectiveDerivedStateWriter":exact_site(derived_class.unit,clear),"actualOriginalSourceKeyValueBinding":key_argument,"actualOriginalPrimaryReaderKeyFormalPosition":primary_position,"actualOriginalDerivedKeyProjection":key_index,"actualOriginalComputedResultKeyField":stored_key_field,"actualOriginalSelectiveWriterGuardFromReturn":flag,"actualSourceConditionalConsumerRequiresRuntimeIndependenceReview":true,"actualOriginalUnrelatedDerivedEntriesPreservedBySelectiveSourceWriter":true,"actualOriginalPriorFailuresAndNoOpRemainUnchangedByGuard":true,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
       if !patches.iter().any(|p:&Patch|p.path==u.path&&p.start==a&&p.after==after){patches.push(Patch{path:u.path.clone(),start:a,end:z,before,after,proof});}
      }}}
     }
    }
   }
  }
 }
 // Conflicting ways to align a derived storage role are not arbitrarily
 // resolved. Preserve the existing source and require further evidence.
 let mut seen=BTreeSet::new();if patches.iter().any(|p|!seen.insert((p.path.clone(),p.start,p.end))){return Ok(vec![]);}Ok(patches)
}
