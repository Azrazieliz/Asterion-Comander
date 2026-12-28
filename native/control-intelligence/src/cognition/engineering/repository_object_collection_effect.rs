//! Exact source-owned collection state transitions. Preserve evaluation
//! order, failure conditions, first-match semantics and mutation results
//! while reifying object members into native explicit state values.
use super::*;
impl Lower<'_>{
 pub(super) fn collection_effect_call(&self,call:&Value)->bool{
  if k(call)!="Call"||k(&call["func"])!="Attribute"{return false;}
  let Some(field)=attr(&call["func"]["value"],&self.method.receiver)else{return false;};
  self.class.members.get(field).and_then(|r|r.shape.as_ref()).is_some_and(|s|matches!(s["kind"].as_str(),Some("array"|"record")))&&matches!(call["func"]["attr"].as_str(),Some("append"|"extend"|"update"|"clear"|"remove"|"pop"|"insert"|"setdefault"))
 }
 fn original_primitive_available(&self,primitive:&str)->bool{
  if self.method.arguments.iter().any(|name|name==primitive)||self.method.receiver==primitive{return false;}
  let mut shadowed=false;walk(&self.method.definition["body"],&mut |node|{if name(node)==Some(primitive)&&k(&node["ctx"])=="Store"{shadowed=true;}});
  for node in &self.module().body{
   match k(node){
    "FunctionDef"|"AsyncFunctionDef"|"ClassDef"=>if node["name"]==primitive{shadowed=true;},
    "Import"|"ImportFrom"=>for alias in node["names"].as_array().into_iter().flatten(){let raw=alias["name"].as_str().unwrap_or("");let local=alias["asname"].as_str().unwrap_or_else(||if k(node)=="Import"{raw.split('.').next().unwrap_or(raw)}else{raw});if local==primitive||raw=="*"{shadowed=true;}},
    _=>walk(node,&mut |part|{if name(part)==Some(primitive)&&k(&part["ctx"])=="Store"{shadowed=true;}})
   }
  }
  !shadowed
 }
 fn conditional_lines(pre:&mut Vec<String>,condition:&str,yes:&[String],no:&[String]){
  pre.push(format!("if {condition}:"));for row in yes{pre.push(format!("    {row}"));}if !no.is_empty(){pre.push("else:".into());for row in no{pre.push(format!("    {row}"));}}
 }
 fn collection_type(&self,field:&str)->R<String>{self.class.members.get(field).and_then(|r|r.shape.as_ref()).and_then(|s|s["kind"].as_str()).filter(|s|matches!(*s,"array"|"record")).map(str::to_owned).ok_or("E_SCOPE: exact source-owned mutable collection type unresolved".into())}
 fn array_index(&mut self,collection:&str,raw:&str,pre:&mut Vec<String>,clamp:bool)->String{
  let numeric=self.temp("collection_integer_index");
  Self::conditional_lines(pre,&format!("type({raw}) is bool"),&[format!("{numeric} = 1 if {raw} else 0")],&[format!("if type({raw}) is not int:"),"    raise TypeError('original member collection index is not an integer')".into(),format!("{numeric} = {raw}")]);
  let normalized=self.temp("collection_normalized_index");pre.push(format!("{normalized} = {numeric} if {numeric} >= 0 else len({collection}) + {numeric}"));
  if clamp{pre.push(format!("{normalized} = 0 if {normalized} < 0 else (len({collection}) if {normalized} > len({collection}) else {normalized})"));}
  else{Self::conditional_lines(pre,&format!("{normalized} < 0 or {normalized} >= len({collection})"),&["raise IndexError('original member collection index out of range')".into()],&[]);}
  normalized
 }
 fn without_array_index(&mut self,collection:&str,index:&str)->String{let i=self.temp("collection_ordinal");format!("[{collection}[{i}] for {i} in range(len({collection})) if {i} != {index}]")}
 fn without_record_key(&mut self,collection:&str,key:&str)->String{let i=self.temp("collection_key");format!("{{{i}: {collection}[{i}] for {i} in {collection} if {i} != {key}}}")}
 /// A call returning None is still an effectful operation. Receiver and
 /// operands are materialized at the actual source evaluation point, before
 /// replacing the receiver state. Collection aliases remain an explicit gap.
 pub(super) fn collection_effect_expression(&mut self,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if !self.collection_effect_call(call){return Ok(None);}
  let field=attr(&call["func"]["value"],&self.method.receiver).ok_or("E_SCOPE: exact source collection receiver")?.to_owned();
  let operation=call["func"]["attr"].as_str().ok_or("E_SCOPE: exact source collection operation")?.to_owned();let ty=self.collection_type(&field)?;
  if ty=="array"&&matches!(operation.as_str(),"remove"|"insert"|"pop")&&["len","range","type"].iter().any(|p|!self.original_primitive_available(p)){return Err("E_SCOPE: exact source module shadows a primitive used by collection state projection".into());}
  if matches!(operation.as_str(),"append"|"insert"|"setdefault"){let mut borrowed=false;for arg in call["args"].as_array().into_iter().flatten(){if let Some(role)=attr(arg,&self.method.receiver){borrowed|=self.class.members.get(role).and_then(|r|r.shape.as_ref()).is_none_or(|s|matches!(s["kind"].as_str(),Some("array"|"record"|"any")));}}if borrowed{return Err("E_SCOPE: original collection mutation creates a shared mutable member alias outside explicit state projection".into());}}
  if call["args"].as_array().into_iter().flatten().chain(call["keywords"].as_array().into_iter().flatten().map(|r|&r["value"])).any(|a|self.effectful_expression(a)){return Err("E_SCOPE: collection receiver identity during state-mutating argument evaluation unresolved".into());}
  // Capture the original receiver before any argument expression; do not
  // accidentally re-read a changed receiver or duplicate argument evaluation.
  let collection=self.temp("prior_owned_collection");pre.push(format!("{collection} = {}",self.state_field(&field)));let args=self.args(call,pre)?;
  let positional=call["args"].as_array().map_or(0,Vec::len);let keywords=call["keywords"].as_array().map_or(0,Vec::len);
  let result=self.temp("owned_collection_method_result");let mut output="None".to_owned();
  let replacement=match(operation.as_str(),ty.as_str(),args.as_slice()){
   ("append","array",[x])if keywords==0=>Some(format!("{collection} + [{x}]")),
   ("extend","array",[x])if keywords==0=>{let i=self.temp("collection_extend_value");Some(format!("{collection} + [{i} for {i} in ({x})]"))},
   ("clear","array",[])=>Some("[]".into()),("clear","record",[])=>Some("{}".into()),
   ("update","record",values)if positional<=1=>{
    let mut parts=vec![format!("**{collection}")];if positional==1{parts.push(format!("**({})",values[0]));}
    for keyword in &values[positional..]{let(key,value)=keyword.split_once('=').ok_or("E_SCOPE: exact source dictionary update keyword")?;parts.push(format!("{}: {value}",quote(key)));}Some(format!("{{{}}}",parts.join(", ")))
   },
   ("remove","array",[x])if keywords==0=>{
    let matching=self.temp("collection_matching_ordinals");let i=self.temp("collection_match_ordinal");pre.push(format!("{matching} = [{i} for {i} in range(len({collection})) if {collection}[{i}] == {x}]"));
    Self::conditional_lines(pre,&format!("len({matching}) == 0"),&["raise ValueError('original member collection value not present')".into()],&[]);
    let index=self.temp("collection_first_matching_ordinal");pre.push(format!("{index} = {matching}[0]"));Some(self.without_array_index(&collection,&index))
   },
   ("insert","array",[raw,x])if keywords==0=>{
    let index=self.array_index(&collection,raw,pre,true);let i=self.temp("before_insert_ordinal");let j=self.temp("after_insert_ordinal");Some(format!("[{collection}[{i}] for {i} in range(len({collection})) if {i} < {index}] + [{x}] + [{collection}[{j}] for {j} in range(len({collection})) if {j} >= {index}]"))
   },
   ("pop","array",values)if keywords==0&&values.len()<=1=>{
    let raw=values.first().map(String::as_str).unwrap_or("-1");let index=self.array_index(&collection,raw,pre,false);pre.push(format!("{result} = {collection}[{index}]"));output=result.clone();Some(self.without_array_index(&collection,&index))
   },
   ("pop","record",values)if keywords==0&&matches!(values.len(),1|2)=>{
    let key=&values[0];let updated=self.without_record_key(&collection,key);let y=[format!("{result} = {collection}[{key}]"),self.update_field(&field,&updated)];
    let no=if let Some(default)=values.get(1){vec![format!("{result} = {default}")]}else{vec!["raise KeyError('original member collection key not present')".into()]};
    Self::conditional_lines(pre,&format!("{key} in {collection}"),&y,&no);output=result.clone();None
   },
   ("setdefault","record",values)if keywords==0&&matches!(values.len(),1|2)=>{
    let key=&values[0];let default=values.get(1).map(String::as_str).unwrap_or("None");let y=[format!("{result} = {collection}[{key}]")];let no=[format!("{result} = {default}"),self.update_field(&field,&format!("{{**{collection}, {key}: {default}}}"))];
    Self::conditional_lines(pre,&format!("{key} in {collection}"),&y,&no);output=result.clone();None
   },
   _=>return Err(format!("E_SCOPE: original owned collection operation {operation} has an unresolved source argument profile"))
  };
  if let Some(replacement)=replacement{pre.push(self.update_field(&field,&replacement));}
  Ok(Some(output))
 }
 /// Deletion of a member value or its exact indexed collection element
 /// unfolds to a new explicit carrier. Source errors remain source errors.
 pub(super) fn delete_owned(&mut self,target:&Value,depth:usize,lines:&mut Vec<String>)->R<()> {
  if let Some(field)=attr(target,&self.method.receiver){
   let field=field.to_owned();let state=self.state.clone();let removed=self.without_record_key(&state,&quote(&field));Self::indent(lines,depth,&format!("if {} not in {state}:",quote(&field)));Self::indent(lines,depth+1,"raise AttributeError('original member absent')");Self::indent(lines,depth,&format!("{state} = {removed}"));return Ok(());
  }
  if k(target)!="Subscript"{return Err("E_SCOPE: original deletion target not an owned receiver/member collection".into());}
  let field=attr(&target["value"],&self.method.receiver).ok_or("E_SCOPE: original deletion receiver not independently owned")?.to_owned();let ty=self.collection_type(&field)?;
  if ty=="array"&&["len","range","type"].iter().any(|p|!self.original_primitive_available(p)){return Err("E_SCOPE: exact source module shadows a primitive used by collection deletion projection".into());}
  if self.effectful_expression(&target["slice"]){return Err("E_SCOPE: collection deletion index changes receiver identity".into());}
  let mut pre=vec![];let collection=self.temp("prior_deleted_collection");pre.push(format!("{collection} = {}",self.state_field(&field)));let raw_key=self.expression(&target["slice"],&mut pre)?;let key=self.temp("deleted_collection_key");pre.push(format!("{key} = ({raw_key})"));
  let after=if ty=="array"{let index=self.array_index(&collection,&key,&mut pre,false);self.without_array_index(&collection,&index)}else{Self::conditional_lines(&mut pre,&format!("{key} not in {collection}"),&["raise KeyError('original member collection key not present')".into()],&[]);self.without_record_key(&collection,&key)};
  pre.push(self.update_field(&field,&after));for row in pre{Self::indent(lines,depth,&row);}Ok(())
 }
}
