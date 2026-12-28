//! Independent object behavioral contracts. Source-owned documentation and
//! the original objective describe relations over before/after state and the
//! source argument identities, not just a scalar return value. Attribution
//! and exact role binding are independent of observed implementation output.
use super::*;
#[path="repository_object_expression_contracts.rs"] pub(super) mod generalized;
#[derive(Clone,Debug,PartialEq,Eq)]
struct Token{word:String,literal:Option<Value>}
fn tokenize(s:&str)->Vec<Token>{
 let mut out=vec![];let mut iter=s.char_indices().peekable();
 while let Some((at,ch))=iter.next(){
  if ch=='"'||ch=='\''&&!s[..at].chars().next_back().is_some_and(char::is_alphanumeric){
   let mut end=at+ch.len_utf8();let mut escaped=false;let mut closed=false;
   while let Some((i,x))=iter.next(){end=i+x.len_utf8();if escaped{escaped=false;continue;}if x=='\\'{escaped=true;continue;}if x==ch{closed=true;break;}}
   if !closed{return vec![];}
   let raw=&s[at+ch.len_utf8()..end-ch.len_utf8()];
   let value=if ch=='"'{serde_json::from_str::<String>(&s[at..end]).ok()}else{Some(raw.replace("\\'","'").replace("\\\\","\\"))};
   let Some(value)=value else{return vec![];};out.push(Token{word:"$literal".into(),literal:Some(json!(value))});continue;
  }
  if ch.is_ascii_digit()||ch=='-'&&iter.peek().is_some_and(|(_,x)|x.is_ascii_digit()){
   let mut end=at+ch.len_utf8();while iter.peek().is_some_and(|(_,x)|x.is_ascii_digit()||*x=='.'){let(i,x)=iter.next().unwrap();end=i+x.len_utf8();}
   let raw=s[at..end].trim_end_matches('.');let value=raw.parse::<i64>().ok().map(|n|json!(n)).or_else(||raw.parse::<f64>().ok().filter(|n|n.is_finite()).map(|n|json!(n)));
   out.push(Token{word:raw.into(),literal:value});continue;
  }
  if !ch.is_alphanumeric(){if ch==','{out.push(Token{word:",".into(),literal:None});}continue;}
  let mut word=ch.to_lowercase().collect::<String>();let mut last=ch;
  while let Some(&(_,x))=iter.peek(){if !x.is_alphanumeric(){break;}if x.is_uppercase()&&last.is_lowercase(){break;}iter.next();word.extend(x.to_lowercase());last=x;}
  let literal=match word.as_str(){"true"=>Some(json!(true)),"false"=>Some(json!(false)),"zero"=>Some(json!(0)),"one"=>Some(json!(1)),"null"|"none"=>Some(Value::Null),_=>None};out.push(Token{word,literal});
 }
 out
}
fn stem(s:&str)->&str{if s.len()>3&&s.ends_with('s')&&!s.ends_with("ss"){&s[..s.len()-1]}else{s}}
fn prefix(tokens:&[Token],pat:&[&str])->bool{tokens.len()>=pat.len()&&tokens.iter().zip(pat).all(|(t,p)|t.word==*p)}
fn trim(mut tokens:&[Token])->&[Token]{while tokens.first().is_some_and(|t|matches!(t.word.as_str(),"the"|"a"|"an"|"current"|"its"|"new"|"self"|"this"|"member"|"field"|"parameter")){tokens=&tokens[1..];}while tokens.last().is_some_and(|t|matches!(t.word.as_str(),"field"|"member"|"property"|"value"|"parameter")){tokens=&tokens[..tokens.len()-1];}tokens}
fn same_role(tokens:&[Token],symbol:&str)->bool{let actual=tokenize(symbol);let tokens=trim(tokens);!actual.is_empty()&&tokens.len()==actual.len()&&tokens.iter().zip(actual).all(|(t,a)|stem(&t.word)==stem(&a.word))}
fn role_occurs(tokens:&[Token],symbol:&str)->bool{let n=tokenize(symbol).len();n>0&&tokens.windows(n).any(|p|same_role(p,symbol))}
fn state_role(tokens:&[Token],class:&Class)->Option<String>{let names=class.members.keys().filter(|s|same_role(tokens,s)).collect::<Vec<_>>();match names.as_slice(){[s]=>Some((*s).clone()),_=>None}}
fn operand(tokens:&[Token],class:&Class,m:&Method)->Option<Value>{
 let explicit=tokens.first().is_some_and(|t|matches!(t.word.as_str(),"self"|"state"));let tokens=trim(tokens);if tokens.len()==1{if let Some(v)=&tokens[0].literal{return Some(json!({"kind":"literal","value":v}));}}
 let state=state_role(tokens,class);let args=m.arguments.iter().filter(|p|same_role(tokens,p)).collect::<Vec<_>>();
 let explicitly_state=explicit;
 match(state,args.as_slice()){(Some(s),[])=>Some(json!({"kind":"member","name":s})),(Some(s),_)if explicitly_state=>Some(json!({"kind":"member","name":s})),(None,[a])=>Some(json!({"kind":"argument","name":a})),_=>None}
}
fn member_expr(tokens:&[Token],class:&Class,m:&Method)->Option<Value>{
 if let Some(first)=tokens.first(){if first.word=="state"||first.word=="self"{return state_role(&tokens[1..],class).map(|name|json!({"kind":"member","name":name}));}}
 operand(tokens,class,m)
}
fn guard(tokens:&[Token],class:&Class,m:&Method)->Option<Value>{
 let patterns:&[(&[&str],&str)]=&[(&["is","not","equal","to"],"ne"),(&["is","greater","than","or","equal","to"],"ge"),(&["is","less","than","or","equal","to"],"le"),(&["is","greater","than"],"gt"),(&["greater","than"],"gt"),(&["exceeds"],"gt"),(&["is","above"],"gt"),(&["is","less","than"],"lt"),(&["less","than"],"lt"),(&["is","below"],"lt"),(&["is","at","least"],"ge"),(&["at","least"],"ge"),(&["is","at","most"],"le"),(&["at","most"],"le"),(&["is","not"],"ne"),(&["equals"],"eq"),(&["is","equal","to"],"eq"),(&["is"],"eq")];
 let mut found=vec![];for i in 1..tokens.len(){for(p,op)in patterns{if !prefix(&tokens[i..],p){continue;}let z=i+p.len();if z>=tokens.len(){continue;}
  if let(Some(left),Some(right))=(member_expr(&tokens[..i],class,m),member_expr(&tokens[z..],class,m)){let v=json!({"operator":op,"left":left,"right":right});if !found.contains(&v){found.push(v);}}
 }}if found.len()==1{found.pop()}else{None}
}
fn relation(tokens:&[Token],class:&Class,m:&Method)->Option<Value>{
 let tokens=trim(tokens);let mut found=vec![];
 // A property-bound verb gives an exact independent post-state value only
 // when its field and operand resolve uniquely to real source identities.
 let verbs:&[(&[&str],&str,&str)]=&[(&["increase"],"add","by"),(&["increases"],"add","by"),(&["increment"],"add","by"),(&["increments"],"add","by"),(&["decrease"],"subtract","by"),(&["decreases"],"subtract","by"),(&["decrement"],"subtract","by"),(&["decrements"],"subtract","by"),(&["set"],"assign","to"),(&["sets"],"assign","to"),(&["reset"],"assign","to"),(&["resets"],"assign","to"),(&["append"],"append","to"),(&["appends"],"append","to"),(&["remove"],"remove-one","from"),(&["removes"],"remove-one","from")];
 for (pattern,op,separator)in verbs{if !prefix(tokens,pattern){continue;}for i in pattern.len()+1..tokens.len(){if tokens[i].word!=*separator{continue;}
  let(a,z)=if matches!(*op,"append"|"remove-one"){(&tokens[i+1..],&tokens[pattern.len()..i])}else{(&tokens[pattern.len()..i],&tokens[i+1..])};
  if let(Some(member),Some(value))=(state_role(a,class),member_expr(z,class,m)){found.push(json!({"member":member,"operation":op,"operand":value,"constructive":true}));}
 }}
 for pattern in ["clear","clears","empty","empties","preserve","preserves","retain","retains"]{if prefix(tokens,&[pattern]){if let Some(member)=state_role(&tokens[1..],class){let op=if matches!(pattern,"clear"|"clears"|"empty"|"empties"){"clear"}else{"unchanged"};found.push(json!({"member":member,"operation":op,"constructive":true}));}}}
 for pattern in ["leave","leaves","keep","keeps"]{if prefix(tokens,&[pattern])&&tokens.last().is_some_and(|t|t.word=="unchanged"){if let Some(member)=state_role(&tokens[1..tokens.len()-1],class){found.push(json!({"member":member,"operation":"unchanged","constructive":true}));}}}
 // Declarative field-level relations are applied as postconditions, not
 // guessed from what the original implementation happens to produce.
 for i in 1..tokens.len(){let Some(member)=state_role(&tokens[..i],class)else{continue;};let tail=&tokens[i..];
  let patterns:&[(&[&str],&str)]=&[(&["must","remain","unchanged"],"unchanged"),(&["must","not","change"],"unchanged"),(&["remains","unchanged"],"unchanged"),(&["is","unchanged"],"unchanged"),(&["must","be","non","negative"],"nonnegative"),(&["must","remain","non","negative"],"nonnegative"),(&["cannot","be","negative"],"nonnegative"),(&["must","never","be","negative"],"nonnegative"),(&["must","remain","unique"],"unique"),(&["must","contain","no","duplicates"],"unique"),(&["cannot","contain","duplicates"],"unique"),(&["must","not","contain","duplicates"],"unique")];
  for(p,op)in patterns{if tail.len()==p.len()&&prefix(tail,p){found.push(json!({"member":member,"operation":op,"constructive":*op=="unchanged"}));}}
  for(p,op)in [(&["must","equal"][..],"assign"),(&["must","be","set","to"][..],"assign"),(&["must","increase","by"][..],"add"),(&["must","decrease","by"][..],"subtract"),(&["never","drops","below"][..],"minimum"),(&["must","be","at","least"][..],"minimum"),(&["must","be","at","most"][..],"maximum")]{
   if prefix(tail,p){if let Some(value)=member_expr(&tail[p.len()..],class,m){found.push(json!({"member":member,"operation":op,"operand":value,"constructive":!matches!(op,"minimum"|"maximum")}));}}
  }
 }
 found.dedup();if found.len()==1{found.pop()}else{None}
}
fn strip_subject<'a>(tokens:&'a[Token],class:&Class,m:&Method,attributed:bool)->Option<&'a[Token]>{
 let tokens=trim(tokens);let mut subjects=vec![m.symbol.clone(),format!("{} {}",class.reference.name,m.symbol)];if attributed{subjects.push("this method".into());}
 for symbol in subjects{let n=tokenize(&symbol).len();if n>0&&tokens.len()>n&&same_role(&tokens[..n],&symbol){let mut rest=&tokens[n..];if rest.first().is_some_and(|t|matches!(t.word.as_str(),"must"|"should"|"will")){rest=&rest[1..];}return Some(rest);}}
 if attributed{Some(tokens)}else{None}
}
fn parse_clause(tokens:&[Token],class:&Class,m:&Method,attributed:bool,invariant:bool)->Option<Value>{
 let tokens=if invariant{tokens}else{strip_subject(tokens,class,m,attributed)?};
 // Conditional scopes are never erased. A condition must itself compile
 // into a relation over uniquely bound before-state/argument roles.
 let separators=tokens.iter().enumerate().filter(|(_,t)|matches!(t.word.as_str(),"if"|"when"|"unless")).map(|(i,_)|i).collect::<Vec<_>>();
 let (body,condition)=if let [i]=separators.as_slice(){
  let negated=tokens[*i].word=="unless";
  if *i==0{let comma=tokens.iter().position(|t|t.word==","||t.word=="then")?;let g=guard(&tokens[1..comma],class,m).or_else(||generalized::predicate(&tokens[1..comma],class,m,generalized::Phase::Before,0))?;(&tokens[comma+1..],Some(json!({"guard":g,"negated":negated}))) }
  else{let g=guard(&tokens[i+1..],class,m).or_else(||generalized::predicate(&tokens[i+1..],class,m,generalized::Phase::Before,0))?;(&tokens[..*i],Some(json!({"guard":g,"negated":negated})))}
 }else if separators.is_empty(){(tokens,None)}else{return None;};
 let body=strip_subject(body,class,m,true)?;let advanced=invariant||body.iter().any(|t|matches!(t.word.as_str(),"previous"|"updated"|"after"|"before"|"number"|"count"|"sum"|"length"|"total"|"where"|"whose"));let mut rule=(if !invariant{generalized::return_relation(body,class,m)}else{None}).or_else(||if advanced{generalized::relation(body,class,m,invariant).or_else(||relation(body,class,m))}else{relation(body,class,m).or_else(||generalized::relation(body,class,m,false))})?;
 if invariant&&rule["constructive"]==true&&rule["operation"]!="unchanged"&&rule["actualPostStateInvariant"]!=true{return None;}
 if invariant&&rule["operation"]=="unchanged"{return None;}
 if let Some(condition)=condition{rule["condition"]=condition;}
 Some(rule)
}
fn annotations(module:&Module,m:&Method)->Vec<Value>{
 let mut rows=vec![];if let Some(text)=&m.docstring{rows.push(json!({"kind":"original-method-docstring","text":text,"sourceSpan":span(&module.source,&m.definition)}));}
 let Some((start,_))=span(&module.source,&m.definition)else{return rows;};
 let Some(line_start)=module.source[..start].rfind('\n').map(|i|i+1).or(Some(0))else{return rows;};let indentation=&module.source[line_start..start];
 let mut before=line_start;let mut leading=vec![];
 while before>0{let line_end=before-1;let begin=module.source[..line_end].rfind('\n').map_or(0,|i|i+1);let line=&module.source[begin..line_end];let Some(comment)=line.strip_prefix(indentation).and_then(|s|s.strip_prefix('#'))else{break;};leading.push(json!({"kind":"original-leading-method-comment","text":comment.trim(),"sourceSpan":[begin,line_end]}));before=begin;}
 leading.reverse();rows.extend(leading);rows
}
pub(super) fn derive(objective:&str,module:&Module,class:&Class,m:&Method)->R<Vec<Value>>{
 let mut sources=annotations(module,m);sources.push(json!({"kind":"original-owner-objective","text":objective}));
 if let Some(text)=doc(&class.definition){sources.push(json!({"kind":"original-class-docstring","text":text,"sourceSpan":span(&module.source,&class.definition)}));}
 let mut out=vec![];let mut ids=BTreeSet::new();
 for source in sources{
  let text=source["text"].as_str().unwrap_or("");let attributed=source["kind"]!="original-owner-objective"&&source["kind"]!="original-class-docstring";
  for(a,z)in super::super::super::repository_probe_objective::clause_spans(text){
   let raw=&text[a..z];let tokens=tokenize(raw);if tokens.is_empty(){continue;}
   let explicit_method=role_occurs(&tokens,&m.symbol);let class_attributed=source["kind"]=="original-class-docstring"||source["kind"]=="original-owner-objective"&&role_occurs(&tokens,&class.reference.name);
   let invariant=!explicit_method&&!attributed&&class_attributed;
   let Some(mut rule)=parse_clause(&tokens,class,m,attributed||explicit_method,invariant)else{continue;};
   let identity=json!({"class":class.reference.name,"method":m.symbol,"path":module.path,"sourceKind":source["kind"],"sourceClauseText":raw,"relation":rule});let id=digest("control.original.object.state.contract",&identity)?;if !ids.insert(id.clone()){continue;}
   rule["id"]=json!(id);rule["actualOriginalSourceContractEvidence"]=json!({"sourcePath":module.path,"sourceSha256":sha(&module.source),"source":source,"clause":raw,"clauseBytes":[a,z],"actualClassWideInvariant":invariant,"actualOriginalSourceMemberIdentity":true,"actualOwnerSourceExpectationIndependentOfImplementationOutput":true});out.push(rule);
  }
 }
 Ok(out)
}
fn value(expr:&Value,state:&Value,args:&Value)->Option<Value>{generalized::evaluate(expr,state,args,state)}
fn compare(a:&Value,b:&Value,op:&str)->Option<bool>{match op{"eq"=>Some(a==b),"ne"=>Some(a!=b),_=>{if let Some((a,b))=a.as_i64().zip(b.as_i64()){return Some(match op{"gt"=>a>b,"ge"=>a>=b,"lt"=>a<b,"le"=>a<=b,_=>return None});}let(a,b)=a.as_f64().zip(b.as_f64())?;if !a.is_finite()||!b.is_finite(){return None;}Some(match op{"gt"=>a>b,"ge"=>a>=b,"lt"=>a<b,"le"=>a<=b,_=>return None})}}}
fn condition(rule:&Value,state:&Value,args:&Value)->Option<bool>{if rule.get("condition").is_none(){return Some(true);}let c=&rule["condition"];let matched=generalized::guard_value(&c["guard"],state,args)?;Some(if c["negated"]==true{!matched}else{matched})}
fn transition(rule:&Value,state:&Value,args:&Value)->Option<Value>{let op=rule["operation"].as_str()?;if op=="assign"{return value(&rule["operand"],state,args);}let prior=state.get(rule["member"].as_str()?)?;
 match op{"unchanged"=>Some(prior.clone()),"assign"=>value(&rule["operand"],state,args),"add"|"subtract"=>{let operand=value(&rule["operand"],state,args)?;if let Some((a,z))=prior.as_i64().zip(operand.as_i64()){return if op=="add"{a.checked_add(z)}else{a.checked_sub(z)}.map(|n|json!(n));}let(a,z)=prior.as_f64().zip(operand.as_f64())?;let n=if op=="add"{a+z}else{a-z};n.is_finite().then(||json!(n))},"clear"=>if prior.is_array(){Some(json!([]))}else if prior.is_object(){Some(json!({}))}else if prior.is_string(){Some(json!(""))}else{None},"append"|"remove-one"=>{let mut items=prior.as_array()?.clone();let operand=value(&rule["operand"],state,args)?;if op=="append"{items.push(operand);}else{let position=items.iter().position(|v|*v==operand)?;items.remove(position);}Some(json!(items))},_=>None}
}
fn satisfied(rule:&Value,state:&Value,args:&Value,after:&Value)->Option<(bool,Option<Value>)>{
 if matches!(rule["operation"].as_str(),Some("derived-expression"|"derived-membership")){return generalized::satisfaction(rule,state,args,after);}
 let actual=after.get(rule["member"].as_str()?);
 if rule["constructive"]==true{let wanted=transition(rule,state,args)?;return Some((actual==Some(&wanted),Some(wanted)));}
 let Some(actual)=actual else{return Some((false,None));};
 match rule["operation"].as_str()?{"nonnegative"=>Some((compare(actual,&json!(0),"ge")?,None)),"minimum"|"maximum"=>{let target=value(&rule["operand"],state,args)?;Some((compare(actual,&target,if rule["operation"]=="minimum"{"ge"}else{"le"})?,None))},"unique"=>{let list=actual.as_array()?;Some((list.iter().enumerate().all(|(i,x)|!list[..i].contains(x)),None))},_=>None}
}
pub(super) fn assess(contracts:&[Value],before:&Value,args:&Value,after:&Value)->Vec<Value>{assess_internal(contracts,before,args,after,None)}
pub(super) fn assess_with_result(contracts:&[Value],before:&Value,args:&Value,after:&Value,result:&Value)->Vec<Value>{assess_internal(contracts,before,args,after,Some(result))}
fn assess_internal(contracts:&[Value],before:&Value,args:&Value,after:&Value,result:Option<&Value>)->Vec<Value>{
 let mut out=vec![];for rule in contracts{
  if rule["operation"]=="source-json-persistence"{
   if let Some(row)=super::repository_owned_resources::persistence_assessment(rule,before,after){out.push(row);}else{out.push(json!({"contractId":rule["id"],"active":Value::Null,"actualIndependentStateRelation":rule}));}
   continue;
  }
  let active=condition(rule,before,args);let Some(true)=active else{out.push(json!({"contractId":rule["id"],"active":active,"actualIndependentStateRelation":rule}));continue;};
  if rule["operation"]=="derived-return-expression"{
   let expected=generalized::evaluate(&rule["expression"],before,args,after);let mut row=json!({"contractId":rule["id"],"active":true,"member":"$result","actualIndependentStateRelation":rule,"actualIndependentlyDerivedReturnContract":true,"actualOriginalReturnObservationAvailable":result.is_some()});
   if let (Some(expected),Some(actual))=(expected,result){row["matched"]=json!(actual==&expected);row["expectedReturnValue"]=expected;row["actualMethodReturnValue"]=actual.clone();}
   out.push(row);continue;
  }
  let result=satisfied(rule,before,args,after);let mut row=json!({"contractId":rule["id"],"active":true,"member":rule["member"],"actualIndependentStateRelation":rule,"actualStatePostValue":rule["member"].as_str().and_then(|member|after.get(member))});
  if rule["operation"]=="derived-expression"{let mut members=BTreeSet::new();let mut arguments=BTreeSet::new();generalized::before_dependencies(&rule["expression"],&mut members);generalized::argument_dependencies(&rule["expression"],&mut arguments);row["actualOriginalBeforeState"]=Value::Object(members.into_iter().filter_map(|k|before.get(&k).map(|v|(k,v.clone()))).collect());row["actualOriginalArguments"]=Value::Object(arguments.into_iter().filter_map(|k|args.get(&k).map(|v|(k,v.clone()))).collect());}
  if let Some((matched,expected))=result{
   row["matched"]=json!(matched);
   if !matched&&(rule["actualPostStateInvariant"]==true||rule["actualOriginalSourceContractEvidence"]["actualClassWideInvariant"]==true){
    let already_broken=satisfied(rule,before,args,before).is_some_and(|(m,_)|!m);
    let mut dependencies=BTreeSet::new();generalized::after_dependencies(&rule["expression"],&mut dependencies);if let Some(member)=rule["member"].as_str(){dependencies.insert(member.into());}
    let unchanged=dependencies.iter().all(|member|before.get(member)==after.get(member));
    row["actualViolationInheritedFromPreState"]=json!(already_broken&&unchanged);row["actualOriginalInvariantDependencyMembers"]=json!(dependencies);
   }
   if let Some(expected)=expected{row["expectedMemberValue"]=expected;}
  }
  out.push(row);
 }out
}
/// A full repair fitting target is constructed from independent constructive
/// member relations. Conflicting or nonconstructive requirements remain
/// evidence, never supply invented state values to causal synthesis.
pub(super) fn expected_state(observations:&[Value],actual:&Value)->Option<Value>{generalized::resolve_post_state(observations,actual)}
/// Independent previously observed relations must hold; only fields with a
/// constructive previously violated requirement may change on a repair.
pub(super) fn compare_candidate(old:&[Value],new:&[Value],before:&Value,after:&Value)->(bool,bool){
 let mut allowed=BTreeSet::new();let mut resource_paths=BTreeSet::new();let mut improvement=false;
 for row in old.iter().filter(|r|r["active"]==true&&r["matched"].is_boolean()&&r["actualViolationInheritedFromPreState"]!=true){
  let Some(other)=new.iter().find(|r|r["contractId"]==row["contractId"])else{return(false,false);};
  if row["matched"]==true&&other["matched"]!=true{return(false,false);}
  if row["matched"]==false&&other["matched"]==true{
   if let Some(member)=row["member"].as_str().filter(|m|*m!="$result"){allowed.insert(member.to_owned());}
   if let Some(path)=row["actualResourcePath"].as_str(){resource_paths.insert(path.to_owned());}
   improvement=true;
  }
 }
 if new.iter().any(|r|r["active"]==true&&r["matched"]==false&&r["actualViolationInheritedFromPreState"]!=true&&!old.iter().any(|o|o["contractId"]==r["contractId"]&&o["matched"]==false)){return(false,false);}
 loop{let count=allowed.len();for row in old.iter().filter(|r|r["active"]==true&&r["matched"]==true&&r["actualIndependentStateRelation"]["operation"]=="derived-expression"){
  let Some(candidate)=new.iter().find(|r|r["contractId"]==row["contractId"]&&r["active"]==true&&r["matched"]==true)else{continue;};
  let Some(member)=candidate["member"].as_str()else{continue;};let mut dependencies=BTreeSet::new();generalized::after_dependencies(&row["actualIndependentStateRelation"]["expression"],&mut dependencies);
  if !dependencies.is_disjoint(&allowed){allowed.insert(member.into());}
 }if allowed.len()==count{break;}}
 let changed=actual_member_changes(before,after);let preserved=changed.iter().all(|r|r["actualMember"].as_str().is_some_and(|m|allowed.contains(m)));
 let store=super::repository_owned_resources::STORE;
 let preserved=preserved&&(before.get(store)==after.get(store)||super::repository_owned_resources::unrelated_namespace_preserved(&before[store],&after[store],&resource_paths));
 (preserved,improvement&&preserved)
}
pub(super) fn return_repaired(old:&[Value],new:&[Value])->bool{
 let contradicted=old.iter().filter(|r|r["actualIndependentlyDerivedReturnContract"]==true&&r["active"]==true&&r["matched"]==false).collect::<Vec<_>>();
 !contradicted.is_empty()&&contradicted.iter().all(|r|new.iter().any(|z|z["contractId"]==r["contractId"]&&z["matched"]==true))
}
/// Produce both sides of source-attributed relational guards using the
/// actual reachable receiver values. Generic typed probes do not guarantee
/// testing e.g. an argument crossing a previously acquired state threshold.
/// The exact source argument projection still determines admission.
pub(super) fn argument_witnesses(contracts:&[Value],before:&Value,base:&[Value],shape:&Value,fresh:bool)->Vec<Value>{
 let mut rows=vec![];
 for args in base{
  let Some(fields)=args.as_object()else{continue;};
  for rule in contracts{
   let guard=&rule["condition"]["guard"];if !guard.is_object(){continue;}let mut atoms=vec![];generalized::guard_atoms(guard,&mut atoms);
   for guard in atoms{
    if guard["kind"]=="membership"&&guard["item"]["kind"]=="argument"{
     let arg=guard["item"]["name"].as_str().unwrap_or("");let projection=shape["fields"].get(arg);let collection=value(&guard["collection"],before,args);
     if let (Some(projection),Some(collection))=(projection,collection){let candidates=if let Some(items)=collection.as_array(){items.iter().take(2).cloned().collect::<Vec<_>>()}else if let Some(fields)=collection.as_object(){fields.keys().take(2).map(|k|json!(k)).collect::<Vec<_>>()}else{vec![]};
      for witness in candidates{if source_projection::matches_value_shape(projection,&witness).unwrap_or(false){let mut candidate=fields.clone();candidate.insert(arg.to_owned(),witness);let candidate=Value::Object(candidate);if !rows.contains(&candidate){rows.push(candidate);}}}
     }
    }
    for (left,right)in [(&guard["left"],&guard["right"]),(&guard["right"],&guard["left"]) ]{
    if left["kind"]!="argument"{continue;}let Some(arg)=left["name"].as_str()else{continue;};let Some(target)=value(right,before,args)else{continue;};let Some(projection)=shape["fields"].get(arg)else{continue;};
    let mut witnesses=vec![target.clone()];let step=if fresh{2}else{1};
    if let Some(n)=target.as_i64(){for candidate in [n.checked_sub(step),n.checked_add(step)].into_iter().flatten(){witnesses.push(json!(candidate));}}
    else if let Some(n)=target.as_f64(){for candidate in [n-step as f64,n+step as f64].into_iter().filter(|n|n.is_finite()){witnesses.push(json!(candidate));}}
    else if let Some(b)=target.as_bool(){witnesses.push(json!(!b));}
    for witness in witnesses{
     if !source_projection::matches_value_shape(projection,&witness).unwrap_or(false){continue;}
     let mut candidate=fields.clone();candidate.insert(arg.to_owned(),witness);let candidate=Value::Object(candidate);
     if !rows.contains(&candidate){rows.push(candidate);}
    }
   }}
  }
  if !rows.contains(args){rows.push(args.clone());}
 }
 rows
}
