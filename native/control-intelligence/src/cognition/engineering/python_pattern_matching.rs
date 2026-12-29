//! Translate source-owned structural patterns into the existing lexical
//! decision/control representation. The subject is evaluated once, nested
//! pattern tests are lazy, captures arise only from the chosen alternative,
//! and guard failure retains Python's successfully matched bindings.
//! Unsupported dynamic class, star and non-string mapping semantics remain
//! explicit gaps, not approximate JSON matches.
use super::*;

struct Pattern{test:Value,captures:BTreeMap<String,Value>}
fn literal(v:Value)->Value{json!({"_type":"Constant","value":v})}
fn reference(id:&str)->Value{json!({"_type":"Name","id":id,"ctx":{"_type":"Load"}})}
fn assign(id:&str,value:Value)->Value{json!({"_type":"Assign","targets":[{"_type":"Name","id":id,"ctx":{"_type":"Store"}}],"value":value})}
fn branch(test:Value,body:Vec<Value>)->Value{json!({"_type":"If","test":test,"body":body,"orelse":[]})}
fn and(values:Vec<Value>)->Value{if values.is_empty(){literal(json!(true))}else if values.len()==1{values.into_iter().next().unwrap()}else{json!({"_type":"BoolOp","op":{"_type":"And"},"values":values})}}
fn or(values:Vec<Value>)->Value{json!({"_type":"BoolOp","op":{"_type":"Or"},"values":values})}
fn index(value:Value,key:Value)->Value{json!({"_type":"Subscript","value":value,"slice":literal(key),"ctx":{"_type":"Load"}})}
fn merge(to:&mut BTreeMap<String,Value>,from:BTreeMap<String,Value>)->Result<(),String>{for(name,value)in from{if to.insert(name,value).is_some(){return Err("E_SYNTAX: repeated Python pattern capture".into());}}Ok(())}
fn literal_pattern(v:&Value)->bool{kind(v)=="Constant"&&(v["value"].is_string()||v["value"].is_number()||v["value"].is_boolean()||v["value"].is_null())||kind(v)=="UnaryOp"&&matches!(kind(&v["op"]),"USub"|"UAdd")&&kind(&v["operand"])=="Constant"&&v["operand"]["value"].is_number()}

fn compile(pattern:&Value,subject:Value,depth:usize)->Result<Pattern,String>{
 if depth>64{return Err("E_RESOURCE: native recursive Python pattern extent".into());}
 let mut captures=BTreeMap::new();
 let test=match kind(pattern){
  "MatchValue" if literal_pattern(&pattern["value"])=>json!({"_type":"Compare","left":subject,"ops":[{"_type":"Eq"}],"comparators":[pattern["value"]]}),
  "MatchSingleton" if pattern["value"].is_boolean()||pattern["value"].is_null()=>json!({"_type":"AsterionOriginalSingletonPattern","subject":subject,"literal":pattern["value"]}),
  "MatchAs"=>{
   let test=if pattern["pattern"].is_null(){literal(json!(true))}else{let nested=compile(&pattern["pattern"],subject.clone(),depth+1)?;merge(&mut captures,nested.captures)?;nested.test};
   if !pattern["name"].is_null(){let n=name(&pattern["name"])?;merge(&mut captures,BTreeMap::from([(n,subject)]))?;}test
  },
  "MatchOr"=>{
   let rows=pattern["patterns"].as_array().filter(|v|!v.is_empty()).ok_or("E_SYNTAX: Python match alternatives")?;
   let choices=rows.iter().map(|p|compile(p,subject.clone(),depth+1)).collect::<Result<Vec<_>,_>>()?;
   let keys=choices[0].captures.keys().cloned().collect::<BTreeSet<_>>();
   if choices.iter().any(|p|p.captures.keys().cloned().collect::<BTreeSet<_>>()!=keys){return Err("E_SYNTAX: Python match alternatives bind different names".into());}
   for key in keys{
    let mut value=choices.last().unwrap().captures[&key].clone();
    for choice in choices[..choices.len()-1].iter().rev(){value=json!({"_type":"IfExp","test":choice.test,"body":choice.captures[&key],"orelse":value});}
    captures.insert(key,value);
   }
   or(choices.into_iter().map(|p|p.test).collect())
  },
  "MatchSequence"=>{
   let rows=pattern["patterns"].as_array().ok_or("E_SYNTAX: Python match sequence")?;
   if rows.iter().any(|v|kind(v)=="MatchStar"){return Err("E_UNSUPPORTED: original starred sequence pattern needs exact variable-length binding".into());}
   let mut tests=vec![json!({"_type":"AsterionOriginalSequencePattern","subject":subject,"length":rows.len()})];
   for(i,row)in rows.iter().enumerate(){let nested=compile(row,index(subject.clone(),json!(i)),depth+1)?;tests.push(nested.test);merge(&mut captures,nested.captures)?;}
   and(tests)
  },
  "MatchMapping"=>{
   if !pattern["rest"].is_null(){return Err("E_UNSUPPORTED: original rest mapping pattern needs exact remaining key identity".into());}
   let keys=pattern["keys"].as_array().ok_or("E_SYNTAX: Python match mapping keys")?;
   let rows=pattern["patterns"].as_array().filter(|a|a.len()==keys.len()).ok_or("E_SYNTAX: Python match mapping values")?;
   if keys.iter().any(|k|kind(k)!="Constant"||!k["value"].is_string()){return Err("E_UNSUPPORTED: original mapping pattern key is not a represented literal string".into());}
   let values=keys.iter().map(|k|k["value"].clone()).collect::<Vec<_>>();
   if values.iter().map(Value::to_string).collect::<BTreeSet<_>>().len()!=values.len(){return Err("E_SYNTAX: repeated mapping pattern key".into());}
   let mut tests=vec![json!({"_type":"AsterionOriginalMappingPattern","subject":subject,"keys":values})];
   for(k,row)in keys.iter().zip(rows){let nested=compile(row,index(subject.clone(),k["value"].clone()),depth+1)?;tests.push(nested.test);merge(&mut captures,nested.captures)?;}
   and(tests)
  },
  other=>return Err(format!("E_UNSUPPORTED: original dynamic structural pattern {other}"))
 };
 Ok(Pattern{test,captures})
}

impl Compiler<'_>{
 /// General semantic lowering; no generated source or source identity changes.
 /// Guard false does not undo source captures, and a completed case prevents
 /// subsequent alternatives. Both ordinary and protected paths consume this
 /// same representation, preserving break/continue/return/raise semantics.
 pub(super) fn expand_original_match(&mut self,statement:&Value,scope:&Scope)->Result<Vec<Value>,String>{
  // No synthetic capture may accidentally become an existing module binding.
  if self.module_initialization || node_contains(statement,&["Global","Nonlocal"]){return Err("E_UNSUPPORTED: original module/nonlocal pattern capture requires resolved namespace identity".into());}
  let raw=statement.to_string();
  let mut fresh=||loop{let n=format!("__asterion_pattern_{}",self.fresh().replace("$python-local:",""));if !scope.contains_key(&n)&&!self.definitions.contains_key(&n)&&!raw.contains(&n){break n;}};
  let subject=fresh();let done=fresh();
  let mut statements=vec![assign(&subject,statement["subject"].clone()),assign(&done,literal(json!(false)))];
  for case in statement["cases"].as_array().ok_or("E_SYNTAX: original Python match cases")?{
   let pattern=compile(&case["pattern"],reference(&subject),0)?;
   if pattern.captures.keys().any(|n|!scope.contains_key(n)||self.module_binding_ids.contains(n)){return Err("E_UNSUPPORTED: original pattern capture namespace not established".into());}
   let mut matched=pattern.captures.into_iter().map(|(name,value)|assign(&name,value)).collect::<Vec<_>>();
   let mut body=vec![assign(&done,literal(json!(true)))];body.extend(case["body"].as_array().ok_or("E_SYNTAX: original match case body")?.clone());
   if case["guard"].is_null(){matched.extend(body);}else{matched.push(branch(case["guard"].clone(),body));}
   let condition=and(vec![json!({"_type":"UnaryOp","op":{"_type":"Not"},"operand":reference(&done)}),pattern.test]);
   statements.push(branch(condition,matched));
  }
  Ok(statements)
 }

 pub(super) fn original_pattern_expression(&mut self,node:&Value,scope:&Scope,depth:usize)->Result<Value,String>{
  let subject=self.expression(&node["subject"],scope,depth+1)?;
  let (binding,v)=self.expression_once(subject);
  let result=match kind(node){
   "AsterionOriginalSingletonPattern"=>{
    let expected=node["literal"].clone();if self.mutable_source_values{self.source_same(v,constant(expected))}else if expected.is_null(){is_type(v,"null")}else{choose(is_type(v.clone(),"boolean"),raw_equal(v,constant(expected)),constant(json!(false)))}
   },
   "AsterionOriginalSequencePattern"=>{
    let shape=if self.mutable_source_values{json!({"op":"or","items":[self.source_type_is(v.clone(),"list"),self.source_type_is(v.clone(),"tuple")]})}else{self.source_type_is(v.clone(),"array")};
    let length=compare("eq",json!({"op":"length","value":self.source_read(v)}),constant(node["length"].clone()));
    choose(shape,length,constant(json!(false)))
   },
   "AsterionOriginalMappingPattern"=>{
    let shape=self.source_type_is(v.clone(),if self.mutable_source_values{"dict"}else{"object"});
    let keys=json!({"op":"keys","value":self.source_read(v)});
    let rows=node["keys"].as_array().ok_or("E_SYNTAX: original mapping pattern keys")?;
    let tests=rows.iter().map(|key|compare("in",constant(key.clone()),keys.clone())).collect::<Vec<_>>();
    choose(shape,if tests.is_empty(){constant(json!(true))}else{json!({"op":"and","items":tests})},constant(json!(false)))
   },
   _=>return Err("E_UNSUPPORTED: original source pattern expression".into())
  };
  Ok(local(vec![binding],result))
 }
}
