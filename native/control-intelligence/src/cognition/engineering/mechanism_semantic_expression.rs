//! Construct new typed, pure relational operators from original declarative
//! requirements. The expression structure is independent of the WP09 backend;
//! its separately implemented evaluator checks original requirements, not
//! the generated candidate program.
use super::{digest,resident_bytes};use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="camelCase")]
enum Number{Literal{value:i64},Field{name:String},Arithmetic{operator:String,left:Box<Number>,right:Box<Number>}}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="camelCase")]
enum Predicate{Comparison{operator:String,left:Number,right:Number},All{items:Vec<Predicate>},Any{items:Vec<Predicate>},Negation{value:Box<Predicate>}}
fn tokens(text:&str)->Vec<String>{
 let mut out=vec![];let mut word=String::new();
 for c in text.chars(){if c.is_alphanumeric()||c=='_'{word.extend(c.to_lowercase());}else{
  if !word.is_empty(){out.push(std::mem::take(&mut word));}
  if matches!(c,'('|')'|'+'|'-'|'*'|'<'|'>'|'='|'!'){out.push(c.to_string());}
 }}
 if !word.is_empty(){out.push(word);}out
}
struct Parser<'a>{words:&'a[String],at:usize}
impl<'a> Parser<'a>{
 fn peek(&self)->&str{self.words.get(self.at).map(String::as_str).unwrap_or("")}
 fn take(&mut self,pattern:&[&str])->bool{
  if self.words.get(self.at..self.at+pattern.len()).is_some_and(|w|w.iter().zip(pattern).all(|(a,b)|a==b)){
   self.at+=pattern.len();true}else{false}
 }
 fn primary(&mut self)->Option<Number>{
  while matches!(self.peek(),"the"|"its"|"their"){self.at+=1;}
  if self.take(&["("]){let value=self.sum()?;if !self.take(&[")"]){return None;}return Some(value);}
  if self.take(&["-"])||self.take(&["negative"]){let right=self.primary()?;return Some(Number::Arithmetic{operator:"sub".into(),left:Box::new(Number::Literal{value:0}),right:Box::new(right)});}
  let next=self.peek().to_owned();if next.is_empty(){return None;}
  if matches!(next.as_str(),"and"|"or"|"is"|"at"|"than"|"to"|"equal"|"plus"|"minus"|"times"|"multiplied"|"greater"|"less"|")"){return None;}
  self.at+=1;
  if let Ok(value)=next.parse::<i64>(){return Some(Number::Literal{value});}
  if next=="zero"{return Some(Number::Literal{value:0});}if next=="one"{return Some(Number::Literal{value:1});}
  if next=="assigned"{if matches!(self.peek(),"value"|"amount"|"quantity"|"number"){self.at+=1;}return Some(Number::Field{name:"assigned_value".into()});}
  if !next.chars().all(|c|c.is_alphanumeric()||c=='_')||!next.chars().next()?.is_alphabetic(){return None;}
  Some(Number::Field{name:next})
 }
 fn product(&mut self)->Option<Number>{
  let mut left=self.primary()?;
  while self.take(&["times"])||self.take(&["multiplied","by"])||self.take(&["*"]){let right=self.primary()?;left=Number::Arithmetic{operator:"mul".into(),left:Box::new(left),right:Box::new(right)};}
  Some(left)
 }
 fn sum(&mut self)->Option<Number>{
  let mut left=self.product()?;
  loop{let operator=if self.take(&["plus"])||self.take(&["+"]){"add"}else if self.take(&["minus"])||self.take(&["-"]){"sub"}else{break;};
   let right=self.product()?;left=Number::Arithmetic{operator:operator.into(),left:Box::new(left),right:Box::new(right)};
  }Some(left)
 }
 fn comparison(&mut self)->Option<Predicate>{
  let left=self.sum()?;self.take(&["is"]);
  if self.take(&["nonnegative"])||self.take(&["not","negative"]){return Some(Predicate::Comparison{operator:"ge".into(),left,right:Number::Literal{value:0}});}
  if self.take(&["positive"]){return Some(Predicate::Comparison{operator:"gt".into(),left,right:Number::Literal{value:0}});}
  let options:[(&[&str],&str);23]=[
   (&["not","equal","to"],"ne"),(&["greater","than","or","equal","to"],"ge"),(&["less","than","or","equal","to"],"le"),
   (&["no","greater","than"],"le"),(&["no","less","than"],"ge"),(&["at","least"],"ge"),(&["at","most"],"le"),
   (&["greater","than"],"gt"),(&["less","than"],"lt"),(&["equal","to"],"eq"),(&["equals"],"eq"),
   (&["not"],"ne"),(&["above"],"gt"),(&["below"],"lt"),(&["<","="],"le"),(&[">","="],"ge"),(&["!","="],"ne"),(&["=","="],"eq"),
   (&["<"],"lt"),(&[">"],"gt"),(&["="],"eq"),(&["exceeds"],"gt"),(&["does","not","exceed"],"le")];
  let operator=options.iter().find(|(phrase,_)|self.take(phrase)).map(|(_,op)|*op)?;
  Some(Predicate::Comparison{operator:operator.into(),left,right:self.sum()?})
 }
 fn atom(&mut self)->Option<Predicate>{
  if self.take(&["not"]){return Some(Predicate::Negation{value:Box::new(self.atom()?)});}
  let saved=self.at;
  if self.take(&["("]){if let Some(value)=self.disjunction(){if self.take(&[")"]){return Some(value);}}self.at=saved;}
  self.comparison()
 }
 fn conjunction(&mut self)->Option<Predicate>{let mut items=vec![self.atom()?];while self.take(&["and"]){items.push(self.atom()?);}Some(if items.len()==1{items.pop()?}else{Predicate::All{items}})}
 fn disjunction(&mut self)->Option<Predicate>{let mut items=vec![self.conjunction()?];while self.take(&["or"]){items.push(self.conjunction()?);}Some(if items.len()==1{items.pop()?}else{Predicate::Any{items}})}
}
impl Number{
 fn lower(&self)->Value{match self{Self::Literal{value}=>json!({"op":"const","value":value}),Self::Field{name}=>json!({"op":"input","path":format!("/{name}")}),Self::Arithmetic{operator,left,right}=>json!({"op":"integer","operator":operator,"args":[left.lower(),right.lower()]})}}
 fn collect(&self,names:&mut BTreeSet<String>,literals:&mut BTreeSet<i64>){match self{Self::Literal{value}=>{literals.insert(*value);},Self::Field{name}=>{names.insert(name.clone());},Self::Arithmetic{left,right,..}=>{left.collect(names,literals);right.collect(names,literals);}}}
 fn compute(&self,input:&Value)->Result<i64,String>{match self{Self::Literal{value}=>Ok(*value),Self::Field{name}=>input[name].as_i64().ok_or("E_TYPE: inferred integer relation field".into()),Self::Arithmetic{operator,left,right}=>{
   let a=left.compute(input)?;let b=right.compute(input)?;match operator.as_str(){"add"=>a.checked_add(b),"sub"=>a.checked_sub(b),"mul"=>a.checked_mul(b),_=>None}.ok_or("E_NUMERIC: original integer expression overflow".into())
 }}}
}
impl Predicate{
 fn lower(&self)->Value{match self{Self::Comparison{operator,left,right}=>json!({"op":"compare","operator":operator,"args":[left.lower(),right.lower()]}),Self::All{items}=>json!({"op":"and","items":items.iter().map(Self::lower).collect::<Vec<_>>()}),Self::Any{items}=>json!({"op":"or","items":items.iter().map(Self::lower).collect::<Vec<_>>()}),Self::Negation{value}=>json!({"op":"not","value":value.lower()})}}
 fn collect(&self,names:&mut BTreeSet<String>,literals:&mut BTreeSet<i64>){match self{Self::Comparison{left,right,..}=>{left.collect(names,literals);right.collect(names,literals);},Self::All{items}|Self::Any{items}=>for p in items{p.collect(names,literals)},Self::Negation{value}=>value.collect(names,literals)}}
 fn holds(&self,input:&Value)->Result<bool,String>{Ok(match self{
 Self::Comparison{operator,left,right}=>{let(a,b)=(left.compute(input)?,right.compute(input)?);match operator.as_str(){"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,"eq"=>a==b,"ne"=>a!=b,_=>return Err("E_TYPE: inferred comparison".into())}},
 Self::All{items}=>{for p in items{if !p.holds(input)?{return Ok(false);}}true},
 Self::Any{items}=>{for p in items{if p.holds(input)?{return Ok(true);}}false},Self::Negation{value}=>!value.holds(input)?})}
}
pub(super) fn evaluate(expression:&Value,input:&Value)->Result<bool,String>{
 let semantic:Predicate=serde_json::from_value(expression.clone()).map_err(|e|format!("E_TYPE: original typed semantic expression: {e}"))?;semantic.holds(input)
}
pub(super) fn derive(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let mut domain=None;let mut rules=vec![];let mut cross=Vec::<Value>::new();let mut clauses=vec![];let mut start=0;
 let mut spans=original.char_indices().filter(|(_,c)|matches!(c,'.'|';'|'\n')).map(|(i,c)|(i,i+c.len_utf8())).collect::<Vec<_>>();spans.push((original.len(),original.len()));
 for (end,next) in spans{
  let text=&original[start..end];let begin=start;start=next;if text.trim().is_empty(){continue;}
  let w=tokens(text);if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original expression inference".into());}
  let source=json!({"sourceRoot":root,"span":[begin,end],"text":text});let requirement=digest("control.mechanism.expression.requirement",&source)?;
  if matches!(w.first().map(String::as_str),Some("assign"|"allocate"|"choose")){
   if domain.is_some(){return Ok(None);}
   let label=w[1..].iter().skip_while(|x|matches!(x.as_str(),"every"|"each"|"all"|"a"|"an"|"the")).take_while(|x|!matches!(x.as_str(),"a"|"an"|"allowed"|"from"|"to"|"with")).cloned().collect::<Vec<_>>().join(" ");
   if label.is_empty(){return Ok(None);}domain=Some(label);
  }else if w.iter().any(|t|matches!(t.as_str(),"pair"|"pairs"|"conflicting"|"adjacent"|"connected"|"linked"))&&
      w.iter().any(|t|t=="assigned")&&w.iter().any(|t|matches!(t.as_str(),"value"|"values")){
   // Combine source-derived typed unary expressions with independently
   // stated relationships between input members. No domain-specific
   // application engine or special-case problem solver is inserted.
   if w.iter().any(|t|matches!(t.as_str(),"when"|"if"|"unless"|"except"|"or")){return Ok(None);}
   let relations=[("different","ne",w.iter().any(|t|matches!(t.as_str(),"different"|"distinct"))),
                  ("same","eq",w.iter().any(|t|matches!(t.as_str(),"same"|"equal"))),
                  ("before","lt",w.iter().any(|t|matches!(t.as_str(),"before"|"precedes"|"precede")))];
   let offered=relations.into_iter().filter(|x|x.2).collect::<Vec<_>>();
   let [(field,operator,_)]=offered.as_slice()else{return Ok(None);};
   if cross.iter().any(|v|v["relationField"]==*field){return Ok(None);}
   cross.push(json!({"quantifier":"all-input-relation-rows","relationField":field,"left":"left","right":"right",
      "operator":operator,"sourceRequirement":requirement,"sourceRelationClause":source}));
  }else if matches!(w.first().map(String::as_str),Some("each"|"every"|"all")){
   let Some(at)=w.iter().position(|t|t=="when"||t=="if"||t=="satisfies")else{return Ok(None);};
   if !w[..at].iter().any(|t|matches!(t.as_str(),"valid"|"satisfy"|"satisfies"|"allowed"|"acceptable")){return Ok(None);}
   let mut parser=Parser{words:&w[at+1..],at:0};let Some(rule)=parser.disjunction()else{return Ok(None);};
   if parser.at!=parser.words.len(){return Ok(None);}rules.push(rule);
  }else if !w.first().is_some_and(|t|matches!(t.as_str(),"return"|"report")){return Ok(None);}
  clauses.push(json!({"id":requirement,"source":source}));
 }
 let Some(domain)=domain else{return Ok(None);};if rules.is_empty(){return Ok(None);}
 let formula=if rules.len()==1{rules.pop().unwrap()}else{Predicate::All{items:rules}};
 let mut names=BTreeSet::new();let mut literals=BTreeSet::new();formula.collect(&mut names,&mut literals);
 if !names.contains("assigned_value")||names.len()<2{return Ok(None);}
 let source_semantic=json!(formula);let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":formula.lower()});super::analysis::pure_closed(&program)?;
 let field=format!("relation_{}",&digest("control.mechanism.original.expression",&source_semantic)?[..12]);
 let inputs=names.iter().map(|name|(name.clone(),json!({"kind":"integer"}))).collect::<BTreeMap<_,_>>();
 let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"inferred-original-integer-expression","shape":{"kind":"record","fields":inputs,"additional":false}});
 super::source_projection::validate(&projection)?;
 let bindings=names.iter().map(|name|if name=="assigned_value"{json!({"parameter":name,"kind":"assigned-value","variableField":"id"})}else{json!({"parameter":name,"kind":"row-value","field":name})}).collect::<Vec<_>>();
 let mut values=BTreeSet::from([-3_i64,-1,0,1,2,3,7,10]);for n in literals{for n in [n.saturating_sub(1),n,n.saturating_add(1)]{values.insert(n);}}
 let values=values.into_iter().collect::<Vec<_>>();let names=names.into_iter().collect::<Vec<_>>();let base=names.iter().map(|n|(n.clone(),json!(0))).collect::<serde_json::Map<_,_>>();
 let mut samples=vec![];let mut seen=BTreeSet::new();let mut append=|row:serde_json::Map<String,Value>|->Result<(),String>{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original inferred expression input design".into());}let row=Value::Object(row);if formula.holds(&row).is_ok()&&seen.insert(row.to_string()){samples.push(row);}Ok(())};
 append(base.clone())?;
 for i in 0..names.len(){for &x in &values{let mut row=base.clone();row.insert(names[i].clone(),json!(x));append(row)?;}
  for j in i+1..names.len(){for &x in &values{for &y in &values{let mut row=base.clone();row.insert(names[i].clone(),json!(x));row.insert(names[j].clone(),json!(y));append(row)?;}}}
 }
 // Mix distinct field values for compound predicates without relying only
 // on zero-background one-variable or pairwise perturbations.
 for i in 0..values.len()*names.len(){let row=names.iter().enumerate().map(|(j,n)|(n.clone(),json!(values[(i*(j+1)+j*j)%values.len()]))).collect();append(row)?;}
 let bytes=resident_bytes(&json!(samples))?.saturating_mul(2);if bytes>memory{return Err(format!("E_RESOURCE: inferred semantic expression inputs require {bytes} bytes"));}
 let requirement_ids=clauses.iter().filter(|r|{let w=tokens(r["source"]["text"].as_str().unwrap_or(""));w.first().is_some_and(|t|matches!(t.as_str(),"each"|"every"|"all"))&&w.iter().any(|t|matches!(t.as_str(),"when"|"if"|"satisfies"))}).map(|r|r["id"].clone()).collect::<Vec<_>>();
 let identity=json!({"sourceRoot":root,"sourceClauseIds":clauses.iter().map(|r|r["id"].clone()).collect::<Vec<_>>(),"expressionDigest":digest("control.mechanism.inferred-semantic-expression",&source_semantic)?,"entry":{"symbol":"native_inferred_expression","language":"original-objective"}});
 let mut predicates=vec![json!({"quantifier":"owned-program-relation","relationField":field,"sourceRequirement":requirement_ids,"argumentBindings":bindings,"program":program,"inputProjection":projection,"sourceIdentity":identity,"assignedParameter":"assigned_value","originalSemanticExpression":source_semantic})];
 predicates.extend(cross);
 Ok(Some(json!({"schema":"asterion.control.constructive-relational-contract/1","complete":true,"fullOriginalObjectiveInterpreted":false,"scope":"composed integer expressions and member relationships derived from original requirements; not a complete application","sourceClauses":clauses,"originalDomainLabel":domain,"domainMode":"explicit-domains",
 "mapping":{"variables":"variables","relationRows":bindings},"predicates":predicates,
 "assumptions":[{"proposal":"typed integer arithmetic and supplied row fields; one finite set of allowed assigned values per source member","originalRequirement":false}],"sourceInputSamples":samples,"originalAlgorithmProvidedByOwner":false,"sourcePredicateAcquiredNotInvented":false,"predicateDerivedFromOriginalObjective":true})))
}
