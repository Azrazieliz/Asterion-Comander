//! General source-attributed before/after state expression algebra. Exact
//! original member/argument identities, collection projections, aggregates,
//! indexing, predicates and referring-phase semantics compose independent
//! behavioral requirements. These relations are never learned from the
//! original implementation's output and do not invent missing identities.
use super::*;
#[derive(Clone,Copy,PartialEq,Eq)]pub(super) enum Phase{Before,After}
fn phase_name(p:Phase)->&'static str{if p==Phase::Before{"before"}else{"after"}}
fn member(name:&str,p:Phase)->Value{json!({"kind":"member","name":name,"phase":phase_name(p)})}
fn phase_and_trim(mut ts:&[Token],mut phase:Phase)->(&[Token],Phase){
 loop{
  let next=if prefix(ts,&["previous","value","of"]){Some((3,Phase::Before))}else if prefix(ts,&["prior","value","of"]){Some((3,Phase::Before))}
  else if prefix(ts,&["before","state"])||prefix(ts,&["pre","state"]){Some((2,Phase::Before))}
  else if prefix(ts,&["after","state"])||prefix(ts,&["post","state"]){Some((2,Phase::After))}
  else if ts.first().is_some_and(|t|matches!(t.word.as_str(),"previous"|"prior"|"old"|"before"|"initial")){Some((1,Phase::Before))}
  else if ts.first().is_some_and(|t|matches!(t.word.as_str(),"updated"|"new"|"after"|"resulting")){Some((1,Phase::After))}
  else{None};
  if let Some((n,p))=next{ts=&ts[n..];phase=p;}else if ts.first().is_some_and(|t|matches!(t.word.as_str(),"the"|"a"|"an"|"current"|"its")){ts=&ts[1..];}else{break;}
 }
 (ts,phase)
}
fn exact_role(ts:&[Token],class:&Class,m:&Method,p:Phase)->Option<Value>{
 let (ts,p)=phase_and_trim(ts,p);
 if ts.len()==1{if let Some(v)=&ts[0].literal{return Some(json!({"kind":"literal","value":v}));}}
 let explicit_member=ts.first().is_some_and(|t|matches!(t.word.as_str(),"self"|"state"|"member"|"field"));
 let explicit_arg=ts.first().is_some_and(|t|matches!(t.word.as_str(),"argument"|"parameter"|"input"));
 let target=if explicit_arg||explicit_member{&ts[1..]}else{ts};
 let state=state_role(target,class);let args=m.arguments.iter().filter(|n|same_role(target,n)).collect::<Vec<_>>();
 match(state,args.as_slice()){(Some(n),_)if explicit_member=>Some(member(&n,p)),(_, [arg])if explicit_arg=>Some(json!({"kind":"argument","name":arg})),(Some(n),[])=>Some(member(&n,p)),(None,[arg])=>Some(json!({"kind":"argument","name":arg})),_=>None}
}
fn key_name(ts:&[Token])->Option<String>{
 let ts=trim(ts);if ts.is_empty(){return None;}if ts.len()==1&&ts[0].literal.as_ref().is_some_and(Value::is_string){return ts[0].literal.as_ref()?.as_str().map(str::to_owned);}
 if ts.iter().any(|t|t.word=="$literal"||!t.word.chars().all(|c|c.is_alphanumeric()||c=='_')){return None;}
 Some(ts.iter().map(|t|t.word.as_str()).collect::<Vec<_>>().join("_"))
}
fn boundary(ts:&[Token],markers:&[(&[&str],&str)])->Vec<(usize,usize,String)>{
 let mut result=vec![];for i in 1..ts.len(){for(p,op)in markers{if i+p.len()<ts.len()&&prefix(&ts[i..],p){result.push((i,i+p.len(),(*op).into()));break;}}}result
}
fn op_expr(kind:&str,fields:Vec<(&str,Value)>)->Value{let mut o=fields.into_iter().map(|(k,v)|(k.to_owned(),v)).collect::<serde_json::Map<_,_>>();o.insert("kind".into(),json!(kind));Value::Object(o)}
fn selection(ts:&[Token],class:&Class,m:&Method,p:Phase,depth:usize)->Option<Value>{
 let (ts,p)=phase_and_trim(ts,p);
 // Exact collection filtering: records/items/entries in a real member role
 // whose actual item field (or whole item) satisfies an independent relation.
 for(i,z,_)in boundary(ts,&[(&["where"],"where"),(&["whose"],"where"),(&["with"],"where")]){
  let mut lhs=&ts[..i];for prefix_tokens in [&["items","in"][..],&["records","in"][..],&["entries","in"][..],&["elements","in"][..]]{if prefix(lhs,prefix_tokens){lhs=&lhs[prefix_tokens.len()..];break;}}
  let Some(collection)=expression(lhs,class,m,p,depth+1)else{continue;};
  let rhs=&ts[z..];let comparisons:[(&[&str],&str);9]=[(&["is","not","equal","to"],"ne"),(&["is","greater","than"],"gt"),(&["is","less","than"],"lt"),(&["is","at","least"],"ge"),(&["is","at","most"],"le"),(&["is","equal","to"],"eq"),(&["equals"],"eq"),(&["is"],"eq"),(&["matches"],"eq")];
  for(a,b,operator)in boundary(rhs,&comparisons){let field=if rhs[..a].iter().all(|t|matches!(t.word.as_str(),"item"|"record"|"entry"|"element")){None}else{Some(key_name(&rhs[..a])?)};
   let wanted=expression(&rhs[b..],class,m,p,depth+1)?;
   let field=if let Some(name)=field{Some(projection_name(&name,&collection,class,m,true)?)}else{None};return Some(op_expr("filter",vec![("collection",collection),("field",json!(field)),("operator",json!(operator)),("operand",wanted)]));
  }
 }None
}
fn inferred_collection(tokens:&[Token],class:&Class,m:&Method,p:Phase,item:Option<&Value>)->Option<(Value,Value)>{
 let meaningful=tokens.iter().filter(|t|!matches!(t.word.as_str(),"the"|"a"|"an"|"all"|"each"|"item"|"items"|"record"|"records"|"entry"|"entries"|"element"|"elements"|"collection"|"list")).map(|t|stem(&t.word).to_owned()).collect::<BTreeSet<_>>();
 let item_shape=item.and_then(|e|if e["kind"]=="argument"{m.shapes.get(e["name"].as_str()?)}else if e["kind"]=="member"{class.members.get(e["name"].as_str()?)?.shape.as_ref()}else{None});
 let mut candidates=vec![];
 for(name,role)in &class.members{
  let Some(shape)=&role.shape else{continue;};if shape["kind"]!="array"{continue;}
  let compatible=item_shape.is_none_or(|t|shape["items"]["kind"]=="any"||control_source_compiler::value_projection::implies(t,&shape["items"]).unwrap_or(false));
  if !compatible{continue;}
  let own=tokenize(name).iter().map(|t|stem(&t.word).to_owned()).collect::<BTreeSet<_>>();
  let lexical=own.intersection(&meaningful).count();let linked=role.reads.iter().chain(&role.writes).filter(|n|*n!=&m.symbol).map(|name|words(name).into_iter().map(|w|stem(&w).to_owned()).collect::<BTreeSet<_>>().intersection(&meaningful).count()).max().unwrap_or(0);
  // Current-method writes indicate a source role candidate only. They
  // cannot alone distinguish two similarly typed original collections.
  candidates.push(((lexical,linked,usize::from(role.constructor)),name.clone(),json!({"actualOriginalCollectionMember":name,"actualOriginalMemberShape":shape,"actualOriginalConstructorInitialization":role.constructor,"actualOtherSourceReaders":role.reads,"actualOtherSourceWriters":role.writes,"originalRoleTermOverlap":lexical,"originalOtherMethodRoleOverlap":linked})));
 }
 candidates.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.clone()));let (score,name,evidence)=candidates.first()?;
 if candidates.len()>1&&(candidates[1].0==*score||score.0==0&&score.1==0){return None;}
 Some((member(name,p),json!({"actualIndependentlyBoundCollectionRole":evidence,"actualOtherTypedCollectionAlternatives":candidates.iter().skip(1).map(|x|&x.2).collect::<Vec<_>>(),"actualOriginalTypeAndCrossMethodEvidenceOnly":true})))
}
fn projection_name(raw:&str,collection:&Value,class:&Class,m:&Method,item:bool)->Option<String>{
 fn shape_of<'a>(e:&Value,class:&'a Class,m:&'a Method)->Option<&'a Value>{match e["kind"].as_str()?{"member"=>class.members.get(e["name"].as_str()?)?.shape.as_ref(),"argument"=>m.shapes.get(e["name"].as_str()?),"filter"=>shape_of(&e["collection"],class,m),_=>None}}
 let Some(mut shape)=shape_of(collection,class,m)else{return Some(raw.into());};if item{shape=shape.get("items")?;}
 let Some(fields)=shape["fields"].as_object()else{return Some(raw.into());};if fields.contains_key(raw){return Some(raw.into());}
 let tokens=tokenize(raw);let matches=fields.keys().filter(|k|same_role(&tokens,k)).cloned().collect::<Vec<_>>();let [name]=matches.as_slice()else{return None;};Some(name.clone())
}
fn expression(ts:&[Token],class:&Class,m:&Method,p:Phase,depth:usize)->Option<Value>{
 if depth>16{return None;}let(ts,p)=phase_and_trim(ts,p);if ts.is_empty(){return None;}if let Some(e)=exact_role(ts,class,m,p){return Some(e);}
 // Aggregates bind the actual collection expression before interpretation.
 // A field projection is an owner/source-named key, never a deduced field
 // from a desired result example.
 let aggregates:[(&[&str],&str);11]=[(&["number","of","items","in"],"count"),(&["number","of","records","in"],"count"),(&["number","of","entries","in"],"count"),(&["number","of","elements","in"],"count"),(&["length","of"],"count"),(&["size","of"],"count"),(&["count","of"],"count"),(&["number","of"],"count"),(&["sum","of"],"sum"),(&["total","of"],"sum"),(&["maximum","of"],"maximum")];
 for(mark,aggregate)in aggregates{
  if !prefix(ts,mark){continue;}let rest=&ts[mark.len()..];
  if aggregate=="count"{if let Some(value)=selection(rest,class,m,p,depth+1).or_else(||expression(rest,class,m,p,depth+1)).or_else(||inferred_collection(rest,class,m,p,None).map(|r|r.0)){return Some(op_expr("aggregate",vec![("operator",json!(aggregate)),("collection",value),("field",Value::Null)]));}}
  else{
   for(i,z,_)in boundary(rest,&[(&["in"],"in"),(&["of"],"of")]){
    if let(Some(key),Some(collection))=(key_name(&rest[..i]),expression(&rest[z..],class,m,p,depth+1)){
     let key=projection_name(&key,&collection,class,m,true)?;return Some(op_expr("aggregate",vec![("operator",json!(aggregate)),("collection",collection),("field",json!(key))]));
    }
   }
   if let Some(value)=expression(rest,class,m,p,depth+1){return Some(op_expr("aggregate",vec![("operator",json!(aggregate)),("collection",value),("field",Value::Null)]));}
  }
 }
 if prefix(ts,&["minimum","of"]){let rest=&ts[2..];for(i,z,_)in boundary(rest,&[(&["in"],"in"),(&["of"],"of")]){if let(Some(key),Some(collection))=(key_name(&rest[..i]),expression(&rest[z..],class,m,p,depth+1)){let key=projection_name(&key,&collection,class,m,true)?;return Some(op_expr("aggregate",vec![("operator",json!("minimum")),("collection",collection),("field",json!(key))]));}}
  if let Some(value)=expression(rest,class,m,p,depth+1){return Some(op_expr("aggregate",vec![("operator",json!("minimum")),("collection",value),("field",Value::Null)]));}
 }
 // Preserve arithmetic association by splitting at the last lowest-
 // precedence operator, rather than recognizing isolated lexical pairs.
 for group in [&[(&["plus"][..],"add"),(&["minus"][..],"subtract")][..],&[(&["times"][..],"multiply"),(&["multiplied","by"][..],"multiply"),(&["divided","by"][..],"divide")][..]]{
  for(i,z,operator)in boundary(ts,group).into_iter().rev(){if let(Some(left),Some(right))=(expression(&ts[..i],class,m,p,depth+1),expression(&ts[z..],class,m,p,depth+1)){return Some(op_expr("arithmetic",vec![("operator",json!(operator)),("left",left),("right",right)]));}}
 }
 for mark in [&["list","of"][..],&["values","of"][..],&["all","values","of"][..]]{
  if !prefix(ts,mark){continue;}let rest=&ts[mark.len()..];for(i,z,_)in boundary(rest,&[(&["from"],"from"),(&["in"],"in"),(&["of"],"of")]){
   if let(Some(key),Some(collection))=(key_name(&rest[..i]),expression(&rest[z..],class,m,p,depth+1)){
    let key=projection_name(&key,&collection,class,m,true)?;return Some(op_expr("projection",vec![("collection",collection),("field",json!(key))]));
   }
  }
 }
 if let Some(filtered)=selection(ts,class,m,p,depth+1){return Some(filtered);}
 // Actual dictionary key/array index is independently named.
 for mark in [&["entry","for"][..],&["value","for"][..],&["value","at","key"][..],&["item","at","index"][..]]{
  if !prefix(ts,mark){continue;}let tail=&ts[mark.len()..];for(i,z,_)in boundary(tail,&[(&["in"],"in"),(&["of"],"of")]){
   if let(Some(key),Some(collection))=(expression(&tail[..i],class,m,p,depth+1),expression(&tail[z..],class,m,p,depth+1)){return Some(op_expr("lookup",vec![("collection",collection),("key",key)]));}
  }
 }
 // Field projection on an actual named record operand.
 for(i,z,_)in boundary(ts,&[(&["of"],"of")]){if let(Some(key),Some(value))=(key_name(&ts[..i]),exact_role(&ts[z..],class,m,p)){let key=projection_name(&key,&value,class,m,false)?;return Some(op_expr("field",vec![("record",value),("field",json!(key))]));}}
 None
}
pub(super) fn comparison(tokens:&[Token],class:&Class,m:&Method,p:Phase)->Option<Value>{
 let patterns:[(&[&str],&str);15]=[(&["is","not","equal","to"],"ne"),(&["is","greater","than","or","equal","to"],"ge"),(&["is","less","than","or","equal","to"],"le"),(&["is","greater","than"],"gt"),(&["greater","than"],"gt"),(&["is","less","than"],"lt"),(&["less","than"],"lt"),(&["is","at","least"],"ge"),(&["at","least"],"ge"),(&["is","at","most"],"le"),(&["at","most"],"le"),(&["is","equal","to"],"eq"),(&["equals"],"eq"),(&["is","not"],"ne"),(&["is"],"eq")];
 let mut found=vec![];for(i,z,operator)in boundary(tokens,&patterns){if let(Some(left),Some(right))=(expression(&tokens[..i],class,m,p,0),expression(&tokens[z..],class,m,p,0)){let row=json!({"operator":operator,"left":left,"right":right});if !found.contains(&row){found.push(row);}}}
 if found.len()==1{found.pop()}else{None}
}
/// Preserve compound Boolean structure and exact membership tests over
/// source-bound state/argument roles rather than flattening guard words.
pub(super) fn predicate(tokens:&[Token],class:&Class,m:&Method,p:Phase,depth:usize)->Option<Value>{
 if depth>16{return None;}let tokens=trim(tokens);
 for word in ["or","and"]{
  let splits=tokens.iter().enumerate().filter(|(i,t)|*i>0&&*i+1<tokens.len()&&t.word==word&&!(word=="or"&&tokens.get(*i+1).is_some_and(|x|x.word=="equal"))).map(|(i,_)|i).collect::<Vec<_>>();
  if !splits.is_empty(){let mut rows=vec![];let mut start=0;for i in splits{rows.push(predicate(&tokens[start..i],class,m,p,depth+1)?);start=i+1;}rows.push(predicate(&tokens[start..],class,m,p,depth+1)?);return Some(json!({"kind":if word=="and"{"all"}else{"any"},"predicates":rows}));}
 }
 if prefix(tokens,&["not"]){return Some(json!({"kind":"negate","predicate":predicate(&tokens[1..],class,m,p,depth+1)?}));}
 let memberships:[(&[&str],&str);6]=[(&["does","not","contain"],"absent"),(&["does","contain"],"present"),(&["contains"],"present"),(&["is","not","in"],"absent-in"),(&["is","in"],"present-in"),(&["belongs","to"],"present-in")];
 for(i,z,kind)in boundary(tokens,&memberships){
  if let(Some(left),Some(right))=(expression(&tokens[..i],class,m,p,0),expression(&tokens[z..],class,m,p,0)){
   let(collection,item)=if kind.ends_with("-in"){(right,left)}else{(left,right)};return Some(json!({"kind":"membership","collection":collection,"item":item,"negated":kind.starts_with("absent")}));
  }
 }
 comparison(tokens,class,m,p)
}
fn contains_value(collection:&Value,item:&Value)->Option<bool>{if let Some(a)=collection.as_array(){Some(a.contains(item))}else if let Some(o)=collection.as_object(){Some(o.contains_key(item.as_str()?))}else if let Some(s)=collection.as_str(){Some(s.contains(item.as_str()?))}else{None}}
pub(super) fn predicate_value(g:&Value,before:&Value,args:&Value,after:&Value)->Option<bool>{
 match g["kind"].as_str(){
  Some("all")=>{for row in g["predicates"].as_array()?{if !predicate_value(row,before,args,after)?{return Some(false);}}Some(true)},
  Some("any")=>{for row in g["predicates"].as_array()?{if predicate_value(row,before,args,after)?{return Some(true);}}Some(false)},
  Some("negate")=>Some(!predicate_value(&g["predicate"],before,args,after)?),
  Some("membership")=>{let collection=evaluate(&g["collection"],before,args,after)?;let item=evaluate(&g["item"],before,args,after)?;let result=contains_value(&collection,&item)?;Some(if g["negated"]==true{!result}else{result})},
  _=>super::compare(&evaluate(&g["left"],before,args,after)?,&evaluate(&g["right"],before,args,after)?,g["operator"].as_str()?)
 }
}
pub(super) fn guard_value(g:&Value,before:&Value,args:&Value)->Option<bool>{predicate_value(g,before,args,before)}
pub(super) fn guard_atoms<'a>(g:&'a Value,rows:&mut Vec<&'a Value>){match g["kind"].as_str(){Some("all"|"any")=>for row in g["predicates"].as_array().into_iter().flatten(){guard_atoms(row,rows);},Some("negate")=>guard_atoms(&g["predicate"],rows),_=>rows.push(g)}}
pub(in super::super) fn python_guard(g:&Value,class:&Class,m:&Method,captures:&BTreeMap<String,String>,attribute_projection:bool)->Option<String>{
 let render=|x:&Value|python_expression(x,class,m,captures,attribute_projection,0);
 match g["kind"].as_str(){
  Some("all"|"any")=>{let op=if g["kind"]=="all"{" and "}else{" or "};Some(g["predicates"].as_array()?.iter().map(|r|Some(format!("({})",python_guard(r,class,m,captures,attribute_projection)?))).collect::<Option<Vec<_>>>()?.join(op))},
  Some("negate")=>Some(format!("not ({})",python_guard(&g["predicate"],class,m,captures,attribute_projection)?)),
  Some("membership")=>Some(format!("({}) {} ({})",render(&g["item"])?,if g["negated"]==true{"not in"}else{"in"},render(&g["collection"])?)),
  _=>{let op=match g["operator"].as_str()?{"eq"=>"==","ne"=>"!=","lt"=>"<","le"=>"<=","gt"=>">","ge"=>">=",_=>return None};Some(format!("({}) {op} ({})",render(&g["left"])?,render(&g["right"])?))}
 }
}
pub(in super::super) fn after_dependencies(e:&Value,deps:&mut BTreeSet<String>){match e{Value::Object(o)=>{if e["kind"]=="member"&&e["phase"]=="after"{if let Some(name)=e["name"].as_str(){deps.insert(name.into());}}
 if e["kind"]!="literal"{for x in o.values(){after_dependencies(x,deps);}}},Value::Array(a)=>for x in a{after_dependencies(x,deps);},_=>{}}}
fn derived_rule(name:String,e:Value,invariant:bool)->Option<Value>{let mut deps=BTreeSet::new();after_dependencies(&e,&mut deps);if deps.contains(&name){return None;}Some(json!({"member":name,"operation":"derived-expression","expression":e,"constructive":true,"actualDerivedExpressionPostStateDependencies":deps,"actualPostStateInvariant":invariant}))}
pub(super) fn return_relation(tokens:&[Token],class:&Class,m:&Method)->Option<Value>{
 let tokens=trim(tokens);let skip=if tokens.first().is_some_and(|t|matches!(t.word.as_str(),"return"|"returns"|"reports")){1}
 else if tokens.first().is_some_and(|t|matches!(t.word.as_str(),"get"|"gets"))&&(m.property||m.symbol.starts_with("get_")){1}else{return None;};
 let mut rest=&tokens[skip..];if prefix(rest,&["whether"]){
  let predicate=predicate(&rest[1..],class,m,Phase::After,0)?;
  return Some(json!({"member":"$result","operation":"derived-return-expression","expression":{"kind":"predicate-value","predicate":predicate},"constructive":true,"actualOriginalReturnRole":true}));
 }
 if rest.first().is_some_and(|t|t.word=="all"){rest=&rest[1..];}
 let expression=expression(rest,class,m,Phase::After,0).or_else(||if prefix(rest,&["no","value"]){Some(json!({"kind":"literal","value":null}))}else{None})?;
 Some(json!({"member":"$result","operation":"derived-return-expression","expression":expression,"constructive":true,"actualOriginalReturnRole":true}))
}
fn implicit_collection_relation(tokens:&[Token],class:&Class,m:&Method)->Option<Value>{
 let verb=tokens.first()?.word.as_str();let operation=match verb{"append"|"appends"=>"append","add"|"adds"|"register"|"registers"|"insert"|"inserts"=>"present","remove"|"removes"|"delete"|"deletes"|"discard"|"discards"=>"remove-one",_=>return None};
 if tokens[1..].iter().any(|t|t.word=="all"){return None;}
 let tail=&tokens[1..];let separators=tail.iter().enumerate().filter(|(_,t)|matches!(t.word.as_str(),"to"|"from"|"into")).map(|(i,_)|i).collect::<Vec<_>>();
 let(item,destination)=if let [i]=separators.as_slice(){if *i==0||*i+1>=tail.len(){return None;}(exact_role(&tail[..*i],class,m,Phase::Before)?,Some(&tail[*i+1..]))}
 else if separators.is_empty(){(exact_role(tail,class,m,Phase::Before)?,None)}else{return None;};
 if item["kind"]!="argument"{return None;}
 let(target,evidence)=if let Some(role)=destination{
  if let Some(name)=state_role(role,class){let shape=class.members.get(&name)?.shape.as_ref()?;if shape["kind"]!="array"{return None;}(member(&name,Phase::Before),json!({"actualExplicitOriginalDestinationRole":name,"actualOriginalMemberShape":shape}))}
  else{inferred_collection(role,class,m,Phase::Before,Some(&item))?}
 }else{inferred_collection(tail,class,m,Phase::Before,Some(&item))?};
 let name=target["name"].as_str()?;
 if operation=="present"{
  // Ordinary add/register/insert establishes presence, not a particular
  // ordering or duplicate policy. The repair may propose minimal append
  // as an implementation, but that is not asserted as owner semantics.
  return Some(json!({"member":name,"operation":"derived-membership","expression":item,"membership":"present","constructive":false,"actualOriginalMembershipOnlyNoInventedOrderingSemantics":true,"actualIndependentlyInferredCollectionDestination":evidence}));
 }
 Some(json!({"member":name,"operation":operation,"operand":item,"constructive":true,"actualIndependentlyInferredCollectionDestination":evidence}))
}
pub(super) fn relation(tokens:&[Token],class:&Class,m:&Method,invariant:bool)->Option<Value>{
 let tokens=trim(tokens);let class_words=tokenize(&class.reference.name).len();let tokens=if invariant&&class_words>0&&tokens.len()>class_words&&same_role(&tokens[..class_words],&class.reference.name){&tokens[class_words..]}else{tokens};
 // Declarative state equations are post-state relationships; explicit
 // previous/updated wording can independently bind either state phase.
 let patterns:[(&[&str],&str);9]=[(&["must","be","equal","to"],"eq"),(&["must","equal"],"eq"),(&["must","be"],"eq"),(&["should","equal"],"eq"),(&["always","equals"],"eq"),(&["is","always","equal","to"],"eq"),(&["is","equal","to"],"eq"),(&["equals"],"eq"),(&["is"],"eq")];
 for(i,z,_)in boundary(tokens,&patterns){let Some(name)=state_role(&tokens[..i],class)else{continue;};let Some(rhs)=expression(&tokens[z..],class,m,Phase::After,0)else{continue;};
  if rhs["kind"]=="literal"&&(!invariant||!tokens[z.saturating_sub(2)..z].iter().any(|t|matches!(t.word.as_str(),"must"|"always"|"should")))||rhs["kind"]=="argument"&&!invariant{continue;}if let Some(rule)=derived_rule(name,rhs,invariant){return Some(rule);}
 }
 // Imperative assignments refer to the current source operand unless
 // the source explicitly states after/updated/previous phase.
 if prefix(tokens,&["set"])||prefix(tokens,&["sets"])||prefix(tokens,&["update"])||prefix(tokens,&["updates"]){
  for(i,z,_)in boundary(tokens,&[(&["to"],"to")]){
   let Some(name)=state_role(&tokens[1..i],class)else{continue;};let Some(rhs)=expression(&tokens[z..],class,m,Phase::Before,0)else{continue;};
   if !matches!(rhs["kind"].as_str(),Some("literal"|"argument"|"member")){if let Some(rule)=derived_rule(name,rhs,invariant){return Some(rule);}}
  }
 }
 // Exact collection membership constraints are meaningful even without
 // authority to invent an arbitrary replacement list.
 for(i,z,op)in boundary(tokens,&[(&["must","not","contain"],"absent"),(&["does","not","contain"],"absent"),(&["must","contain"],"present"),(&["contains"],"present")]){
  if let(Some(name),Some(item))=(state_role(&tokens[..i],class),expression(&tokens[z..],class,m,Phase::After,0)){
   return Some(json!({"member":name,"operation":"derived-membership","expression":item,"membership":op,"constructive":false,"actualPostStateInvariant":invariant}));
  }
 }
 // Removal of ALL matching records is a different behavior from removing
 // one matching item; the independently named predicate determines it.
 if prefix(tokens,&["remove","all"])||prefix(tokens,&["removes","all"]){
  for(i,z,_)in boundary(tokens,&[(&["from"],"from")]){
   let Some(name)=state_role(&tokens[z..],class)else{continue;};let conditions=&tokens[2..i];
   let Some((a,b,_))=boundary(conditions,&[(&["where"],"where"),(&["whose"],"where"),(&["with"],"where")]).into_iter().next()else{continue;};
   if !conditions[..a].iter().all(|x|matches!(x.word.as_str(),"items"|"records"|"entries"|"elements")){continue;}
   let tail=&conditions[b..];for(x,y,op)in boundary(tail,&[(&["equals"],"eq"),(&["is","equal","to"],"eq"),(&["matches"],"eq"),(&["is"],"eq")]){
    if let(Some(field),Some(operand))=(key_name(&tail[..x]),expression(&tail[y..],class,m,Phase::Before,0)){
     let e=op_expr("filter",vec![("collection",member(&name,Phase::Before)),("field",json!(field)),("operator",json!(if op=="eq"{"ne"}else{"eq"})),("operand",operand)]);
     return derived_rule(name,e,invariant);
    }
   }
  }
 }
 if !invariant{return implicit_collection_relation(tokens,class,m);}
 None
}
fn numeric(op:&str,a:&Value,z:&Value)->Option<Value>{
 if let Some((a,z))=a.as_i64().zip(z.as_i64()){if op!="divide"{return match op{"add"=>a.checked_add(z),"subtract"=>a.checked_sub(z),"multiply"=>a.checked_mul(z),_=>None}.map(|x|json!(x));}}
 let(a,z)=a.as_f64().zip(z.as_f64())?;let n=match op{"add"=>a+z,"subtract"=>a-z,"multiply"=>a*z,"divide" if z!=0.0=>a/z,_=>return None};n.is_finite().then(||json!(n))
}
fn compare_value(a:&Value,z:&Value,op:&str)->Option<bool>{super::compare(a,z,op)}
fn collection_values(v:&Value)->Option<Vec<Value>>{if let Some(a)=v.as_array(){Some(a.clone())}else if let Some(o)=v.as_object(){Some(o.values().cloned().collect())}else{None}}
fn projected(row:&Value,key:&Value)->Option<Value>{if key.is_null(){Some(row.clone())}else{row.get(key.as_str()?).cloned()}}
pub(super) fn evaluate(e:&Value,before:&Value,args:&Value,after:&Value)->Option<Value>{
 match e["kind"].as_str()?{
  "literal"=>e.get("value").cloned(),
  "argument"=>args.get(e["name"].as_str()?).cloned(),
  "member"=>(if e["phase"]=="after"{after}else{before}).get(e["name"].as_str()?).cloned(),
  "field"=>evaluate(&e["record"],before,args,after)?.get(e["field"].as_str()?).cloned(),
  "lookup"=>{let collection=evaluate(&e["collection"],before,args,after)?;let key=evaluate(&e["key"],before,args,after)?;if let Some(s)=key.as_str(){collection.get(s).cloned()}else if let Some(i)=key.as_u64(){collection.get(usize::try_from(i).ok()?).cloned()}else{None}},
  "arithmetic"=>numeric(e["operator"].as_str()?,&evaluate(&e["left"],before,args,after)?,&evaluate(&e["right"],before,args,after)?),
  "predicate-value"=>Some(json!(predicate_value(&e["predicate"],before,args,after)?)),
  "projection"=>{let collection=evaluate(&e["collection"],before,args,after)?;Some(json!(collection_values(&collection)?.iter().map(|r|projected(r,&e["field"])).collect::<Option<Vec<_>>>()?))},
  "filter"=>{let collection=evaluate(&e["collection"],before,args,after)?;let wanted=evaluate(&e["operand"],before,args,after)?;let rows=collection.as_array()?;let mut result=vec![];for row in rows{if compare_value(&projected(row,&e["field"])?,&wanted,e["operator"].as_str()?)?{result.push(row.clone());}}Some(json!(result))},
  "aggregate"=>{let collection=evaluate(&e["collection"],before,args,after)?;let operator=e["operator"].as_str()?;
   if operator=="count"{if let Some(a)=collection.as_array(){return Some(json!(a.len()));}if let Some(o)=collection.as_object(){return Some(json!(o.len()));}if let Some(s)=collection.as_str(){return Some(json!(s.chars().count()));}return None;}
   let rows=collection_values(&collection)?;let values=rows.iter().map(|r|projected(r,&e["field"])).collect::<Option<Vec<_>>>()?;
   if operator=="sum"{let mut total=json!(0);for v in values{total=numeric("add",&total,&v)?;}return Some(total);}
   let mut iter=values.into_iter();let mut result=iter.next()?;for v in iter{if compare_value(&v,&result,if operator=="minimum"{"lt"}else if operator=="maximum"{"gt"}else{return None;})?{result=v;}}Some(result)
  },
  _=>None
 }
}
pub(super) fn satisfaction(rule:&Value,before:&Value,args:&Value,after:&Value)->Option<(bool,Option<Value>)>{
 let actual=after.get(rule["member"].as_str()?);
 match rule["operation"].as_str()?{
  "derived-expression"=>{let expected=evaluate(&rule["expression"],before,args,after)?;Some((actual==Some(&expected),Some(expected)))},
  "derived-membership"=>{let Some(actual)=actual else{return Some((false,None));};let wanted=evaluate(&rule["expression"],before,args,after)?;let present=if let Some(list)=actual.as_array(){list.contains(&wanted)}else if let Some(map)=actual.as_object(){map.contains_key(wanted.as_str()?)}else if let Some(text)=actual.as_str(){text.contains(wanted.as_str()?)}else{return None;};Some((present==(rule["membership"]=="present"),None))},
  _=>None
 }
}
fn py_value(v:&Value)->Option<String>{match v{Value::Null=>Some("None".into()),Value::Bool(x)=>Some(if *x{"True"}else{"False"}.into()),Value::Number(n)=>Some(n.to_string()),Value::String(s)=>Some(quote(s)),Value::Array(a)=>Some(format!("[{}]",a.iter().map(py_value).collect::<Option<Vec<_>>>()?.join(", "))),Value::Object(o)=>Some(format!("{{{}}}",o.iter().map(|(k,v)|Some(format!("{}: {}",quote(k),py_value(v)?))).collect::<Option<Vec<_>>>()?.join(", "))) }}
/// Translate actual derived state semantics to exact ordinary source
/// expression. Captured original before-state members use their distinct
/// local names when the expression will execute on an exit path.
pub(in super::super) fn python_expression(e:&Value,class:&Class,m:&Method,captures:&BTreeMap<String,String>,attribute_projection:bool,depth:usize)->Option<String>{
 if depth>16{return None;}let rec=|x:&Value|python_expression(x,class,m,captures,attribute_projection,depth+1);
 let project=|row:&str,key:&Value|->Option<String>{if key.is_null(){Some(row.into())}else{let key=key.as_str()?;if attribute_projection&&key.chars().next().is_some_and(|c|c.is_alphabetic()||c=='_')&&key.chars().all(|c|c.is_alphanumeric()||c=='_'){Some(format!("{row}.{key}"))}else{Some(format!("{row}[{}]",quote(key)))}}};
 match e["kind"].as_str()?{
  "literal"=>py_value(e.get("value")?),
  "argument"=>e["name"].as_str().filter(|n|m.arguments.iter().any(|a|a==*n)).map(str::to_owned),
  "member"=>{let name=e["name"].as_str().filter(|n|class.members.contains_key(*n))?;if e["phase"]!="after"{if let Some(local)=captures.get(name){return Some(local.clone());}}Some(format!("{}.{}",m.receiver,name))},
  "field"=>project(&format!("({})",rec(&e["record"])?),&e["field"]),
  "lookup"=>Some(format!("({})[{}]",rec(&e["collection"])?,rec(&e["key"])?)),
  "arithmetic"=>{let op=match e["operator"].as_str()?{"add"=>"+","subtract"=>"-","multiply"=>"*","divide"=>"/",_=>return None};Some(format!("({}) {op} ({})",rec(&e["left"])?,rec(&e["right"])?))},
  "predicate-value"=>python_guard(&e["predicate"],class,m,captures,attribute_projection),
  "projection"=>{let row=format!("_asterion_contract_item_{depth}");let selected=project(&row,&e["field"])?;Some(format!("[{selected} for {row} in ({})]",rec(&e["collection"])?))},
  "filter"=>{let op=match e["operator"].as_str()?{"eq"=>"==","ne"=>"!=","lt"=>"<","le"=>"<=","gt"=>">","ge"=>">=",_=>return None};let item=format!("_asterion_contract_item_{depth}");let selected=project(&item,&e["field"])?;Some(format!("[{item} for {item} in ({}) if ({selected}) {op} ({})]",rec(&e["collection"])?,rec(&e["operand"])?))},
  "aggregate"=>{let collection=rec(&e["collection"])?;let op=e["operator"].as_str()?;if op=="count"{return Some(format!("len({collection})"));}
   let func=match op{"sum"=>"sum","minimum"=>"min","maximum"=>"max",_=>return None};
   if e["field"].is_null(){Some(format!("{func}({collection})"))}
   else{let item=format!("_asterion_contract_item_{depth}");let selected=project(&item,&e["field"])?;Some(format!("{func}({selected} for {item} in ({collection}))"))}
  },
  _=>None
 }
}
pub(in super::super) fn argument_dependencies(e:&Value,deps:&mut BTreeSet<String>){match e{Value::Object(o)=>{if e["kind"]=="argument"{if let Some(name)=e["name"].as_str(){deps.insert(name.into());}}if e["kind"]!="literal"{for x in o.values(){argument_dependencies(x,deps);}}},Value::Array(a)=>for x in a{argument_dependencies(x,deps);},_=>{}}}
pub(in super::super) fn before_dependencies(e:&Value,deps:&mut BTreeSet<String>){match e{Value::Object(o)=>{if e["kind"]=="member"&&e["phase"]!="after"{if let Some(name)=e["name"].as_str(){deps.insert(name.into());}}
 if e["kind"]!="literal"{for x in o.values(){before_dependencies(x,deps);}}},Value::Array(a)=>for x in a{before_dependencies(x,deps);},_=>{}}}
pub(in super::super) fn has_projection(e:&Value)->bool{match e{Value::Object(o)=>e["kind"]!="literal"&&(e["kind"]=="field"||matches!(e["kind"].as_str(),Some("filter"|"aggregate"|"projection"))&&!e["field"].is_null()||o.values().any(has_projection)),Value::Array(a)=>a.iter().any(has_projection),_=>false}}
/// Solve actual independent before-state equations first, then propagate
/// post-state derived expression dependencies in topological order. A joint
/// repair is not fitted to a stale aggregate computed from another broken
/// member. Conflicting equations or cycles remain unresolved.
pub(super) fn resolve_post_state(observations:&[Value],actual:&Value)->Option<Value>{
 let mut corrected=actual.clone();corrected.as_object()?;let mut direct=BTreeMap::<String,Value>::new();let mut derived=BTreeMap::<String,Vec<&Value>>::new();
 for row in observations.iter().filter(|r|r["active"]==true&&r["actualViolationInheritedFromPreState"]!=true){
  let rule=&row["actualIndependentStateRelation"];
  if rule["operation"]=="derived-return-expression"{continue;}
  if rule["operation"]=="derived-expression"{let member=row["member"].as_str()?.to_owned();derived.entry(member).or_default().push(row);continue;}
  if row["matched"]==false&&row.get("expectedMemberValue").is_none(){return None;}
  if let Some(value)=row.get("expectedMemberValue"){let member=row["member"].as_str()?.to_owned();if direct.get(&member).is_some_and(|x|x!=value){return None;}direct.insert(member,value.clone());}
 }
 for(k,v)in &direct{corrected.as_object_mut()?.insert(k.clone(),v.clone());}
 while !derived.is_empty(){
  let ready=derived.iter().filter(|(_,rules)|rules.iter().all(|row|{let mut deps=BTreeSet::new();after_dependencies(&row["actualIndependentStateRelation"]["expression"],&mut deps);deps.iter().all(|d|!derived.contains_key(d))})).map(|(name,_)|name.clone()).collect::<Vec<_>>();
  if ready.is_empty(){return None;}
  for name in ready{
   let rules=derived.remove(&name)?;let mut expected=None;for row in rules{
    let value=evaluate(&row["actualIndependentStateRelation"]["expression"],row.get("actualOriginalBeforeState")?,row.get("actualOriginalArguments")?,&corrected)?;
    if expected.as_ref().is_some_and(|x|x!=&value)||direct.get(&name).is_some_and(|x|x!=&value){return None;}expected=Some(value);
   }corrected.as_object_mut()?.insert(name,expected?);
  }
 }
 Some(corrected)
}
