//! Requirement-derived relational comprehension as a compositional source
//! mechanism, not a catalog of report/management application generators.
//! A lexical binder introduces a typed entity role; joins, correlated
//! quantifiers, arithmetic, projections and folds then inhabit one expression
//! graph. Original source callables may appear under any binder. Every
//! inferred binding is checked against the actual collection/record shape.
use super::*;
use super::super::finite_domain_program_synthesis as ir;
use ir::{c as val,v,g,int,cmp,iff,arr,call,fold,map,filter,len};
type R<T>=Result<T,String>;
type Fields=BTreeMap<String,Value>;
#[derive(Clone,Debug)]
struct Token{word:String,start:usize,end:usize}
fn lex(s:&str)->R<Vec<Token>>{
 let mut out=vec![]; let mut i=0;
 while i<s.len(){
  let c=s[i..].chars().next().unwrap();
  if c.is_whitespace(){i+=c.len_utf8();continue;}
  let start=i;
  if c.is_alphanumeric()||c=='_' {
   i+=c.len_utf8();while i<s.len(){let c=s[i..].chars().next().unwrap();if !c.is_alphanumeric()&&c!='_'{break;}i+=c.len_utf8();}
  }else if c=='"'{
   i+=1;let mut escape=false;let mut closed=false;while i<s.len(){let c=s[i..].chars().next().unwrap();i+=c.len_utf8();if escape{escape=false;}else if c=='\\'{escape=true;}else if c=='"'{closed=true;break;}}
   if !closed{return Err("Unclosed original query text literal".into());}
  }else if ".,;:()[]=!<>+-*/".contains(c){
   i+=c.len_utf8();if matches!(c,'='|'!'|'<'|'>')&&s[i..].starts_with('='){i+=1;}
  }else{return Err(format!("Unresolved original query syntax at byte {start}"));}
  out.push(Token{word:s[start..i].into(),start,end:i});
 }
 Ok(out)
}
fn ident(s:&str)->bool{s.chars().next().is_some_and(|c|c.is_alphabetic()||c=='_')&&s.chars().all(|c|c.is_alphanumeric()||c=='_')}
fn record(fields:Fields)->Value{json!({"kind":"record","fields":fields,"additional":false})}
fn array(items:Value)->Value{json!({"kind":"array","items":items})}
fn scalar(name:&str)->Option<Value>{Some(json!({"kind":match name.to_ascii_lowercase().as_str(){"int"|"integer"|"long"|"whole"=>"integer","string"|"text"=>"string","bool"|"boolean"=>"boolean","null"=>"null",_=>return None}}))}
fn shape(v:&Value)->Value{json!({"kind":if v.is_i64(){"integer"}else if v.is_boolean(){"boolean"}else if v.is_string(){"string"}else{"null"}})}
fn is_integer(t:&Value)->bool{t["kind"]=="integer"}
fn is_boolean(t:&Value)->bool{t["kind"]=="boolean"}
fn type_compatible(actual:&Value,expected:&Value)->bool{control_source_compiler::value_projection::implies(actual,expected).unwrap_or(false)}
fn concrete(t:&Value,depth:usize)->bool{
 if depth>16{return false;}match t["kind"].as_str(){Some("record")=>t["fields"].as_object().is_some_and(|f|f.iter().all(|(k,v)|!source_projection::record_field_optional(t,k)&&concrete(v,depth+1))),Some("array")=>concrete(&t["items"],depth+1),Some("integer"|"string"|"boolean"|"null")=>true,_=>false}
}
#[derive(Clone,Debug)]
enum Node{Literal(Value),Public(String),Role(String),Field(Box<Typed>,String),Arithmetic(&'static str,Box<Typed>,Box<Typed>),Compare(&'static str,Box<Typed>,Box<Typed>),Logic(&'static str,Box<Typed>,Box<Typed>),Not(Box<Typed>),Choose(Box<Typed>,Box<Typed>,Box<Typed>),Source(usize,BTreeMap<String,Typed>),LocalCall(String,BTreeMap<String,Typed>),Record(BTreeMap<String,Typed>),Query{mode:Mode,collection:Box<Typed>,role:String,condition:Box<Typed>,projection:Box<Typed>}}
#[derive(Clone,Copy,Debug)]enum Mode{Rows,Count,Sum,Exists,All}
#[derive(Clone,Debug)]struct Typed{kind:Node,shape:Value}
fn typed(kind:Node,shape:Value)->Typed{Typed{kind,shape}}
fn literal(v:Value)->Typed{typed(Node::Literal(v.clone()),shape(&v))}
#[derive(Clone,Debug)]
pub(super) struct LocalSignature{pub(super) symbol:String,pub(super) arguments:Fields,pub(super) result:Value}
struct Parser<'a>{tokens:&'a[Token],i:usize,public:Fields,bindings:Fields,used:BTreeSet<String>,sources:BTreeSet<usize>,catalog:&'a[Owned],next_binder:usize,scope:BTreeMap<String,String>,declaration_spans:Vec<(usize,usize)>,local_functions:BTreeMap<String,LocalSignature>}
impl Parser<'_>{
 fn peek(&self)->Option<&str>{self.tokens.get(self.i).map(|t|t.word.as_str())}
 fn eat(&mut self,s:&str)->bool{if self.peek().is_some_and(|x|x.eq_ignore_ascii_case(s)){self.i+=1;true}else{false}}
 fn expect(&mut self,s:&str)->R<()>{if self.eat(s){Ok(())}else{Err(format!("Expected original query connective {s}; found {:?}",self.peek()))}}
 fn word(&mut self)->R<String>{let s=self.peek().ok_or("Unexpected end of original query")?.to_owned();self.i+=1;Ok(s)}
 fn name(&mut self)->R<String>{let s=self.word()?;if !ident(&s){return Err("Expected original named entity/field role".into());}Ok(s)}
 fn matches_phrase(&mut self,p:&[&str])->bool{let before=self.i;if p.iter().all(|s|self.eat(s)){true}else{self.i=before;false}}
 fn shape_decl(&mut self,depth:usize)->R<Value>{
  if depth>16{return Err("Original type nesting exceeds admitted expression extent".into());}
  let s=self.name()?; if matches!(s.to_ascii_lowercase().as_str(),"list"|"array"|"collection"){
   if self.eat("of"){return Ok(array(self.shape_decl(depth+1)?));}self.expect("[")?;let t=self.shape_decl(depth+1)?;self.expect("]")?;return Ok(array(t));
  }
  if s.eq_ignore_ascii_case("record"){self.expect("(")?;let t=self.fields_decl(depth+1)?;self.expect(")")?;return Ok(record(t));}
  scalar(&s).ok_or_else(||format!("Unresolved declared source query type {s}"))
 }
 fn fields_decl(&mut self,depth:usize)->R<Fields>{
  let mut fields=Fields::new();loop{let name=self.name()?;self.expect(":")?;let kind=self.shape_decl(depth)?;if fields.insert(name,kind).is_some(){return Err("Conflicting original record field declarations".into());}if !self.eat(","){break;}}
  Ok(fields)
 }
 fn declarations(&mut self)->R<()>{
  // Explicit ordinary typed requirements and actual source declarations are
  // alternative type anchors; an ambiguous competing source type is omitted.
  while self.matches_phrase(&["input"])||self.matches_phrase(&["inputs"])||self.matches_phrase(&["given"]){
   let start=self.tokens[self.i-1].start;let n=self.name()?;
   let t=if self.eat("("){let f=self.fields_decl(0)?;self.expect(")")?;array(record(f))}else{self.expect(":")?;self.shape_decl(0)?};
   if let Some(old)=self.public.get(&n){if !type_compatible(&t,old)||!type_compatible(old,&t){return Err(format!("Original explicit declaration conflicts with actual source type of {n}"));}}
   self.public.insert(n,t);self.declaration_spans.push((start,self.tokens[self.i-1].end));
   if !self.eat(";"){self.expect(".")?;}
  }
  Ok(())
 }
 fn relation(&mut self)->R<(String,Typed)>{
  self.eat("each");self.eat("every");let alias=self.name()?;self.expect("in")?;
  let collection=self.atom()?;if collection.shape["kind"]!="array"{return Err("Original quantified role has no actual collection representation".into());}
  if self.scope.contains_key(&alias){return Err("Shadowed original quantified role is ambiguous".into());}
  let internal=format!("native_query_role_{}",self.next_binder);self.next_binder+=1;
  self.scope.insert(alias.clone(),internal.clone());self.bindings.insert(internal.clone(),collection.shape["items"].clone());Ok((alias,collection))
 }
 fn leave(&mut self,alias:&str)->R<String>{let internal=self.scope.remove(alias).ok_or("Lost actual query role scope")?;self.bindings.remove(&internal);Ok(internal)}
 fn path(&mut self)->R<Typed>{
  let n=self.name()?;let mut e=if let Some(role)=self.scope.get(&n){typed(Node::Role(role.clone()),self.bindings[role].clone())}else{let t=self.public.get(&n).ok_or_else(||format!("No actual declared record/collection/query role {n}"))?.clone();self.used.insert(n.clone());typed(Node::Public(n),t)};
  while self.peek()==Some(".")&&self.tokens.get(self.i+1).is_some_and(|t|ident(&t.word)){self.i+=1;
   let field=self.name()?;let t=e.shape["fields"].get(&field).filter(|_|e.shape["kind"]=="record"&&!source_projection::record_field_optional(&e.shape,&field)).ok_or_else(||format!("No actual required field {field} at original query role"))?.clone();
   e=typed(Node::Field(Box::new(e),field),t);
  }Ok(e)
 }
 fn query(&mut self,mode:Mode)->R<Typed>{
  // For each role in collection [where predicate], return projected records.
  // Count/exists/all bind their own inner roles; sum may consume an arbitrary
  // numeric expression under exactly the same lexical binder.
  self.eat("of");let(alias,collection)=self.relation()?;
  let condition=if self.eat("where")||self.matches_phrase(&["such","that"]){self.expression(0)?}else if matches!(mode,Mode::Exists|Mode::All){return Err("Quantifier requires an original explicit predicate".into());}else{literal(json!(true))};
  if !is_boolean(&condition.shape){return Err("Original relational selection predicate is not Boolean".into());}
  let projection=match mode{
   Mode::Rows=>{self.eat(",");if !self.eat("return")&&!self.eat("produce")&&!self.eat("select"){return Err("Original quantified collection has no explicit result projection".into());}self.projections()?},
   Mode::Sum=>{if !self.eat("sum")&&!self.eat("value")&&!self.eat("yield"){return Err("Original sum must identify a value for each selected row".into());}let e=self.expression(0)?;if !is_integer(&e.shape){return Err("Original sum has no integer additive representation".into());}e},
   _=>literal(json!(true)),
  };
  let role=self.leave(&alias)?;
  let t=match mode{Mode::Rows=>array(projection.shape.clone()),Mode::Count|Mode::Sum=>json!({"kind":"integer"}),Mode::Exists|Mode::All=>json!({"kind":"boolean"})};
  Ok(typed(Node::Query{mode,collection:Box::new(collection),role,condition:Box::new(condition),projection:Box::new(projection)},t))
 }
 fn projections(&mut self)->R<Typed>{
  let first=self.expression(0)?;
  if !self.eat("as"){return Ok(first);}
  let n=self.name()?;let mut f=BTreeMap::from([(n,first)]);
  while self.eat(","){let e=self.expression(0)?;self.expect("as")?;let n=self.name()?;if f.insert(n,e).is_some(){return Err("Duplicate original result field role".into());}}
  let t=record(f.iter().map(|(k,v)|(k.clone(),v.shape.clone())).collect());Ok(typed(Node::Record(f),t))
 }
 fn source_call(&mut self,name:&str)->R<Typed>{
  if let Some(signature)=self.local_functions.get(name).cloned(){
   let fields=&signature.arguments;let mut args=BTreeMap::new();self.expect("(")?;
   if !self.eat(")"){loop{
    let k=if self.tokens.get(self.i+1).is_some_and(|t|t.word=="="){let k=self.name()?;self.expect("=")?;k}else if fields.len()==1{fields.keys().next().unwrap().clone()}else{return Err("Original recursive multiargument call requires named role bindings".into());};
    let arg=self.expression(0)?;let t=fields.get(&k).ok_or("Unknown original recursive formal parameter")?;if !type_compatible(&arg.shape,t)||args.insert(k,arg).is_some(){return Err("Original recursive invocation type/binding conflict".into());}
    if self.eat(")"){break;}self.expect(",")?;
   }}
   if args.len()!=fields.len(){return Err("Unbound original recursive callable parameter".into());}
   return Ok(typed(Node::LocalCall(signature.symbol,args),signature.result))
  }

  let options=self.catalog.iter().enumerate().filter(|(_,r)|r.port.declaration.entry["symbol"].as_str().is_some_and(|s|s.eq_ignore_ascii_case(name))&&analysis::pure_closed(&r.port.program).is_ok()).map(|(i,_)|i).collect::<Vec<_>>();
  let [i]=options.as_slice()else{return Err(format!("Original callable {name} has no unique actual closed source semantics"));};
  let source=&self.catalog[*i].port.signature;
  let input=source["inputProjection"]["shape"].clone();let output=source["returnProjection"]["shape"].clone();
  if !concrete(&input,0)||!concrete(&output,0)||input["kind"]!="record"{return Err("Original callable type not fully established".into());}
  let fields=input["fields"].as_object().ok_or("Original callable fields are not named")?.clone();
  let mut args=BTreeMap::new();self.expect("(")?;
  if !self.eat(")"){loop{
   let k=if self.tokens.get(self.i+1).is_some_and(|t|t.word=="="){let k=self.name()?;self.expect("=")?;k}else if fields.len()==1{fields.keys().next().unwrap().clone()}else{return Err("Multiargument original source call requires named role bindings".into());};
   let arg=self.expression(0)?;let t=fields.get(&k).ok_or("Unknown actual source parameter")?;if !type_compatible(&arg.shape,t)||args.insert(k,arg).is_some(){return Err("Original source invocation type/binding conflict".into());}
   if self.eat(")"){break;}self.expect(",")?;
  }}
  if args.len()!=fields.len(){return Err("Original source invocation has unbound parameters".into());}
  self.sources.insert(*i);Ok(typed(Node::Source(*i,args),output))
 }
 fn atom(&mut self)->R<Typed>{
  if self.eat("if"){
   let test=self.expression(0)?;self.expect("then")?;let yes=self.expression(0)?;if !self.eat("else")&&!self.eat("otherwise"){return Err("Original conditional requires an alternative".into());}let no=self.expression(0)?;
   if !is_boolean(&test.shape){return Err("Original conditional has no Boolean guard".into());}
   let result=if type_compatible(&yes.shape,&no.shape){no.shape.clone()}else if type_compatible(&no.shape,&yes.shape){yes.shape.clone()}else{return Err("Original conditional branches have no established common output type".into());};
   return Ok(typed(Node::Choose(Box::new(test),Box::new(yes),Box::new(no)),result));
  }

  if self.eat("("){let e=self.expression(0)?;self.expect(")")?;return Ok(e);}
  if self.eat("not"){let e=self.expression(6)?;if !is_boolean(&e.shape){return Err("Negation requires Boolean meaning".into());}return Ok(typed(Node::Not(Box::new(e)),json!({"kind":"boolean"})));}
  if self.eat("-"){let e=self.expression(6)?;if !is_integer(&e.shape){return Err("Unary subtraction requires integer meaning".into());}return Ok(typed(Node::Arithmetic("sub",Box::new(literal(json!(0))),Box::new(e)),json!({"kind":"integer"})));}
  if self.matches_phrase(&["for","each"])||self.matches_phrase(&["for","every"]){return self.query(Mode::Rows);}
  if self.eat("count"){return self.query(Mode::Count);}if self.eat("sum"){return self.query(Mode::Sum);}if self.eat("exists")||self.matches_phrase(&["there","exists"]){return self.query(Mode::Exists);}if self.eat("all"){return self.query(Mode::All);}
  let n=self.peek().ok_or("Missing original selected value")?.to_owned();
  if n.starts_with('"'){self.i+=1;return Ok(literal(serde_json::from_str(&n).map_err(|_|"Invalid original query string literal")?));}
  if let Ok(n)=n.parse::<i64>(){self.i+=1;return Ok(literal(json!(n)));}
  if self.eat("true"){return Ok(literal(json!(true)));}if self.eat("false"){return Ok(literal(json!(false)));}if self.eat("null"){return Ok(literal(Value::Null));}
  if self.tokens.get(self.i+1).is_some_and(|t|t.word=="("){let n=self.name()?;return self.source_call(&n);}
  self.path()
 }
 fn operator(&mut self)->Option<(&'static str,u8)>{
  for (phrase,op,rank) in [
   (&["or"][..],"or",1),(&["and"][..],"and",2),
   (&["is","not","equal","to"][..],"ne",3),(&["is","greater","than","or","equal","to"][..],"ge",3),(&["is","less","than","or","equal","to"][..],"le",3),
   (&["is","equal","to"][..],"eq",3),(&["is","greater","than"][..],"gt",3),(&["is","less","than"][..],"lt",3),
   (&["equals"][..],"eq",3),(&["="][..],"eq",3),(&["=="][..],"eq",3),(&["!="][..],"ne",3),(&[">="][..],"ge",3),(&["<="][..],"le",3),(&[">"][..],"gt",3),(&["<"][..],"lt",3),
   (&["plus"][..],"add",4),(&["minus"][..],"sub",4),(&["+"][..],"add",4),(&["-"][..],"sub",4),
   (&["times"][..],"mul",5),(&["*"][..],"mul",5),(&["modulo"][..],"rem",5)
  ]{if self.matches_phrase(phrase){return Some((op,rank));}}None
 }
 fn expression(&mut self,min:u8)->R<Typed>{
  let mut a=self.atom()?;loop{let start=self.i;let Some((op,rank))=self.operator()else{break;};if rank<min{self.i=start;break;}let z=self.expression(rank+1)?;
   a=if rank>=4{if !is_integer(&a.shape)||!is_integer(&z.shape){return Err("Arithmetic operands lack exact integer representation".into());}typed(Node::Arithmetic(op,Box::new(a),Box::new(z)),json!({"kind":"integer"}))}
   else if rank==3{if matches!(op,"eq"|"ne"){if !type_compatible(&a.shape,&z.shape)&&!type_compatible(&z.shape,&a.shape){return Err("Compared original roles have no common value type".into());}}else if !is_integer(&a.shape)||!is_integer(&z.shape){return Err("Ordered comparison lacks original integer roles".into());}typed(Node::Compare(op,Box::new(a),Box::new(z)),json!({"kind":"boolean"}))}
   else{if !is_boolean(&a.shape)||!is_boolean(&z.shape){return Err("Original logical connective lacks two Boolean values".into());}typed(Node::Logic(op,Box::new(a),Box::new(z)),json!({"kind":"boolean"}))};
  }Ok(a)
 }
}
fn negate(e:Value)->Value{iff(e,val(json!(false)),val(json!(true)))}
fn equal(a:Value,z:Value)->Value{cmp("in",a,arr(vec![z]))}
fn field_record(f:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":f})}
fn lower(e:&Typed,sources:&BTreeMap<usize,String>)->R<Value>{
 let lower_one=|a:&Typed|lower(a,sources);
 Ok(match &e.kind{
  Node::Literal(x)=>val(x.clone()),Node::Public(n)=>json!({"op":"input","path":format!("/{}",esc(n))}),Node::Role(n)=>v(n),
  Node::Field(a,f)=>g(lower_one(a)?,&format!("/{}",esc(f))),
  Node::Arithmetic(op,a,z)=>int(op,lower_one(a)?,lower_one(z)?),
  Node::Compare(op,a,z)=>{let a=lower_one(a)?;let z=lower_one(z)?;match *op{"eq"=>equal(a,z),"ne"=>negate(equal(a,z)),_=>cmp(op,a,z)}},
  Node::Logic(op,a,z)=>{let a=lower_one(a)?;let z=lower_one(z)?;if *op=="and"{iff(a,z,val(json!(false)))}else{iff(a,val(json!(true)),z)}},
  Node::Not(a)=>negate(lower_one(a)?),Node::Choose(test,yes,no)=>iff(lower_one(test)?,lower_one(yes)?,lower_one(no)?),
  Node::LocalCall(name,args)=>call(name,args.values().map(lower_one).collect::<R<_>>()?),
  Node::Source(i,args)=>call(sources.get(i).ok_or("Actual original source invocation unlinked")?,vec![field_record(args.iter().map(|(k,a)|Ok((k.clone(),lower_one(a)?))).collect::<R<_>>()?)]),
  Node::Record(f)=>field_record(f.iter().map(|(k,a)|Ok((k.clone(),lower_one(a)?))).collect::<R<_>>()?),
  Node::Query{mode,collection,role,condition,projection}=>{
   let sequence=lower_one(collection)?;let condition=lower_one(condition)?;
   let selected=filter(sequence.clone(),role,&format!("{role}_filter_index"),condition);
   match mode{
    Mode::Rows=>map(selected,role,lower_one(projection)?),
    Mode::Count=>len(selected),
    Mode::Sum=>fold(selected,val(json!(0)),role,&format!("{role}_total"),int("add",v(&format!("{role}_total")),lower_one(projection)?)),
    Mode::Exists=>cmp("gt",len(selected),val(json!(0))),
    Mode::All=>cmp("eq",len(selected),len(sequence))
   }
  }
 })
}
fn observed(e:&Typed,input:&Value,env:&mut BTreeMap<String,Value>,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Value>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native quantified requirement".into());}b.spend(1,1)?;
 Ok(match &e.kind{
  Node::Literal(x)=>x.clone(),Node::Public(n)=>input.get(n).ok_or("Actual public query input missing")?.clone(),Node::Role(n)=>env.get(n).ok_or("Actual lexical query role missing")?.clone(),
  Node::Field(a,f)=>observed(a,input,env,catalog,b,c)?.get(f).ok_or("Actual record projection missing")?.clone(),
  Node::Arithmetic(op,a,z)=>{
   let a=observed(a,input,env,catalog,b,c)?.as_i64().ok_or("Actual arithmetic operand is not integer")?;
   let z=observed(z,input,env,catalog,b,c)?.as_i64().ok_or("Actual arithmetic operand is not integer")?;
   json!(match *op{"add"=>a.checked_add(z),"sub"=>a.checked_sub(z),"mul"=>a.checked_mul(z),"rem"=>a.checked_rem(z),_=>None}.ok_or("E_EXECUTION: original query arithmetic is undefined")?)
  },
  Node::Compare(op,a,z)=>{let a=observed(a,input,env,catalog,b,c)?;let z=observed(z,input,env,catalog,b,c)?;
   json!(match *op{"eq"=>a==z,"ne"=>a!=z,_=>{let a=a.as_i64().ok_or("Original ordered input not integer")?;let z=z.as_i64().ok_or("Original ordered input not integer")?;match *op{"lt"=>a<z,"le"=>a<=z,"gt"=>a>z,"ge"=>a>=z,_=>return Err("E_INTEGRITY: unknown quantified comparator".into())}}})
  },
  Node::Logic(op,a,z)=>{let a=observed(a,input,env,catalog,b,c)?.as_bool().ok_or("Actual logical input not Boolean")?;if *op=="and"&&!a||*op=="or"&&a{json!(a)}else{observed(z,input,env,catalog,b,c)?}},
  Node::Not(a)=>json!(!observed(a,input,env,catalog,b,c)?.as_bool().ok_or("Negated original meaning not Boolean")?),
  Node::Choose(test,yes,no)=>{let selected=if observed(test,input,env,catalog,b,c)?.as_bool().ok_or("Original conditional guard not Boolean")?{yes}else{no};observed(selected,input,env,catalog,b,c)?},
  Node::LocalCall(_,_)=>return Err("E_INTEGRITY: recursive local query requires whole original source interpreter".into()),
  Node::Record(fields)=>{let mut result=serde_json::Map::new();for(k,a)in fields{result.insert(k.clone(),observed(a,input,env,catalog,b,c)?);}Value::Object(result)},
  Node::Source(i,args)=>{let mut data=serde_json::Map::new();for(k,a)in args{data.insert(k.clone(),observed(a,input,env,catalog,b,c)?);}let actual=b.run(&catalog[*i].port.program,&Value::Object(data),c)?;actual["output"].clone()},
  Node::Query{mode,collection,role,condition,projection}=>{
   let sequence=observed(collection,input,env,catalog,b,c)?;
   let sequence=sequence.as_array().ok_or("Original query source is not collection")?;
   let mut count=0i64;let mut total=0i64;let mut outputs=vec![];
   for row in sequence{
    if env.insert(role.clone(),row.clone()).is_some(){return Err("E_INTEGRITY: collision in original quantified lexical identity".into());}
    let included=observed(condition,input,env,catalog,b,c)?.as_bool().ok_or("Actual original predicate is not Boolean")?;
    if included{count=count.checked_add(1).ok_or("E_RESOURCE: query result count")?;match mode{
     Mode::Rows=>outputs.push(observed(projection,input,env,catalog,b,c)?),
     Mode::Sum=>{let next=observed(projection,input,env,catalog,b,c)?.as_i64().ok_or("Actual selected value not integer")?;total=total.checked_add(next).ok_or("E_EXECUTION: original selected sum overflow")?;},_=>{}
    }}env.remove(role);
   }
   match mode{Mode::Rows=>json!(outputs),Mode::Count=>json!(count),Mode::Sum=>json!(total),Mode::Exists=>json!(count>0),Mode::All=>json!(count as usize==sequence.len())}
  }
 })
}
fn catalog_fields(catalog:&[Owned])->Fields{
 let mut fields=Fields::new();let mut conflict=BTreeSet::new();
 for p in catalog{let input=&p.port.signature["inputProjection"]["shape"];if input["kind"]!="record"{continue;}for(k,t)in input["fields"].as_object().into_iter().flatten(){if !concrete(t,0)||source_projection::record_field_optional(input,k){continue;}if fields.get(k).is_some_and(|v|v!=t){conflict.insert(k.clone());}else{fields.insert(k.clone(),t.clone());}}}
 for k in conflict{fields.remove(&k);}fields
}
fn has_quantifier(e:&Typed)->bool{match &e.kind{Node::Query{..}=>true,Node::Record(f)|Node::Source(_,f)|Node::LocalCall(_,f)=>f.values().any(has_quantifier),Node::Choose(a,z,q)=>has_quantifier(a)||has_quantifier(z)||has_quantifier(q),Node::Field(a,_)|Node::Not(a)=>has_quantifier(a),Node::Arithmetic(_,a,z)|Node::Compare(_,a,z)|Node::Logic(_,a,z)=>has_quantifier(a)||has_quantifier(z),_=>false}}
fn bind_count(e:&Typed)->usize{match &e.kind{Node::Query{collection,condition,projection,..}=>1+bind_count(collection)+bind_count(condition)+bind_count(projection),Node::Record(f)|Node::Source(_,f)|Node::LocalCall(_,f)=>f.values().map(bind_count).sum(),Node::Choose(a,z,q)=>bind_count(a)+bind_count(z)+bind_count(q),Node::Field(a,_)|Node::Not(a)=>bind_count(a),Node::Arithmetic(_,a,z)|Node::Compare(_,a,z)|Node::Logic(_,a,z)=>bind_count(a)+bind_count(z),_=>0}}
fn describe(e:&Typed)->Value{
 let node=match &e.kind{
  Node::Literal(x)=>json!({"literal":x}),Node::Public(x)=>json!({"input":x}),Node::Role(x)=>json!({"lexicalRole":x}),
  Node::Field(a,f)=>json!({"record":describe(a),"field":f}),Node::Not(a)=>json!({"not":describe(a)}),
  Node::Arithmetic(op,a,z)|Node::Compare(op,a,z)|Node::Logic(op,a,z)=>json!({"operator":op,"operands":[describe(a),describe(z)]}),
  Node::Source(i,args)=>json!({"actualSourceCatalogIndex":i,"arguments":args.iter().map(|(k,a)|(k,describe(a))).collect::<BTreeMap<_,_>>() }),
  Node::Choose(a,z,q)=>json!({"condition":describe(a),"then":describe(z),"else":describe(q)}),Node::LocalCall(name,args)=>json!({"actualOriginalDerivedCallable":name,"arguments":args.iter().map(|(k,a)|(k,describe(a))).collect::<BTreeMap<_,_>>() }),
  Node::Record(f)=>json!({"resultFields":f.iter().map(|(k,a)|(k,describe(a))).collect::<BTreeMap<_,_>>() }),
  Node::Query{mode,collection,role,condition,projection}=>json!({"quantifier":format!("{mode:?}"),"lexicalRole":role,"collection":describe(collection),"predicate":describe(condition),"projection":describe(projection)})
 };json!({"actualType":e.shape,"expression":node})
}
fn parser<'a>(tokens:&'a[Token],catalog:&'a[Owned],public:Fields)->Parser<'a>{Parser{tokens,i:0,public,bindings:Fields::new(),used:BTreeSet::new(),sources:BTreeSet::new(),catalog,next_binder:0,scope:BTreeMap::new(),declaration_spans:vec![],local_functions:BTreeMap::new()}}
fn parse_with(objective:&str,catalog:&[Owned],public:Fields,require_query:bool)->R<(Typed,Fields,BTreeSet<usize>,Vec<(usize,usize)>)>{
 let tokens=lex(objective)?;let mut p=parser(&tokens,catalog,public);
 p.declarations()?;
 // Exact optional objective framing, no silently discarded unknown clauses.
 if p.eat("create")||p.eat("build")||p.eat("implement"){
  p.eat("a");if !p.eat("program")&&!p.eat("tool")&&!p.eat("function")&&!p.eat("application"){return Err("Original quantified program boundary unresolved".into());}
  p.eat("that");p.eat("which");
 }
 let returning=p.eat("return")||p.eat("produce")||p.eat("compute");
 let query=if returning{p.projections()?}else{p.expression(0)?};
 p.eat(".");if p.i!=p.tokens.len(){return Err(format!("Unresolved original requirement at byte {}",p.tokens[p.i].start));}
 if require_query&&(!has_quantifier(&query)||p.used.is_empty())||!concrete(&query.shape,0){return Err("No established complete typed original collection expression".into());}
 let fields=p.used.iter().map(|k|(k.clone(),p.public[k].clone())).collect();
 Ok((query,fields,p.sources,p.declaration_spans))
}
fn parse(objective:&str,catalog:&[Owned])->R<(Typed,Fields,BTreeSet<usize>,Vec<(usize,usize)>)>{parse_with(objective,catalog,catalog_fields(catalog),true)}
pub(super) fn schema(declarations:&str,catalog:&[Owned])->R<Fields>{
 let tokens=lex(declarations)?;let mut p=parser(&tokens,catalog,catalog_fields(catalog));p.declarations()?;
 if p.i!=p.tokens.len(){return Err("Unresolved original project input declaration".into());}Ok(p.public)
}
fn compile_query(query:&Typed,sources:&BTreeSet<usize>,catalog:&[Owned],namespace:&str)->R<Value>{
 let mut fs=BTreeMap::new();let mut linked=BTreeMap::new();
 for &i in sources{let(f,n)=mechanism_linker::link(&catalog[i].port.program,&format!("quantified-query:{namespace}:{i}"))?;for(k,v)in f{if fs.insert(k,v).is_some(){return Err("E_INTEGRITY: actual query source namespace conflict".into());}}linked.insert(i,n);}
 let p=program(lower(query,&linked)?,&fs);analysis::pure_closed(&p)?;Ok(p)
}
pub(super) struct Fragment{expression:Typed,pub(super) inputs:Fields,pub(super) output:Value,pub(super) program:Value,pub(super) description:Value,pub(super) source_rows:Vec<Value>,pub(super) binding_count:usize}
pub(super) fn fragment(text:&str,catalog:&[Owned],known:&Fields)->R<Fragment>{
 let(expression,inputs,sources,_)=parse_with(text,catalog,known.clone(),false)?;
 let output=expression.shape.clone();let p=compile_query(&expression,&sources,catalog,&hash(text))?;
 let source_rows=sources.iter().map(|i|owned_row(&catalog[*i])).collect();let description=describe(&expression);let binding_count=bind_count(&expression);
 Ok(Fragment{expression,inputs,output,program:p,description,source_rows,binding_count})
}
pub(super) struct RecursiveFragment{pub(super) body:Value,pub(super) output:Value,pub(super) inputs:Fields,pub(super) functions:BTreeMap<String,Value>,pub(super) source_rows:Vec<Value>,pub(super) description:Value}
pub(super) fn recursive_fragment(text:&str,catalog:&[Owned],known:&Fields,locals:&BTreeMap<String,LocalSignature>,namespace:&str)->R<RecursiveFragment>{
 let tokens=lex(text)?;let mut p=parser(&tokens,catalog,known.clone());p.local_functions=locals.clone();
 let returning=p.eat("return")||p.eat("produce");let expression=if returning{p.projections()?}else{p.expression(0)?};
 p.eat(".");if p.i!=p.tokens.len(){return Err(format!("Unresolved original recursive expression at byte {}",p.tokens[p.i].start));}
 let mut fs=BTreeMap::new();let mut linked=BTreeMap::new();
 for &i in &p.sources{let(f,n)=mechanism_linker::link(&catalog[i].port.program,&format!("recursive-original-fragment:{namespace}:{i}"))?;for(k,v)in f{if fs.insert(k,v).is_some(){return Err("E_INTEGRITY: recursive source namespace conflict".into());}}linked.insert(i,n);}
 let body=lower(&expression,&linked)?;let output=expression.shape.clone();let inputs=p.used.iter().map(|k|(k.clone(),p.public[k].clone())).collect();
 Ok(RecursiveFragment{body,output,inputs,functions:fs,source_rows:p.sources.iter().map(|i|owned_row(&catalog[*i])).collect(),description:describe(&expression)})
}
pub(super) fn parameter_fields(text:&str,catalog:&[Owned])->R<Fields>{
 let tokens=lex(text)?;let mut p=parser(&tokens,catalog,Fields::new());if tokens.is_empty(){return Ok(Fields::new());}
 let fields=p.fields_decl(0)?;if p.i!=tokens.len(){return Err("Unresolved original view parameter declarations".into());}Ok(fields)
}
pub(super) fn formal_signature(text:&str,catalog:&[Owned])->R<(String,Fields,Value)>{
 let tokens=lex(text)?;let mut p=parser(&tokens,catalog,Fields::new());let name=p.name()?;p.expect("(")?;
 let fields=if p.eat(")"){Fields::new()}else{let f=p.fields_decl(0)?;p.expect(")")?;f};
 if !p.eat("returns"){p.expect("-")?;p.expect(">")?;}
 let result=p.shape_decl(0)?;if p.i!=tokens.len(){return Err("Unresolved original recursive signature clause".into());}Ok((name,fields,result))
}
pub(super) fn evaluate(fragment:&Fragment,data:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Value>{observed(&fragment.expression,data,&mut BTreeMap::new(),catalog,b,c)}
pub(super) fn requested(objective:&str)->bool{let s=objective.to_ascii_lowercase();s.contains("for each ")||s.contains("for every ")||s.contains("count of ")||s.contains("sum of ")||s.contains("there exists ")}
pub(super) fn run(_q:&Value,objective:&str,root:&str,graph:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 if !requested(objective)||graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Ok(None);}
 let host=super::application_computation_project::split(objective);
 let (query,fields,sources,spans)=match parse(&host.core,catalog){Ok(x)=>x,Err(reason)=>return Ok(Some(json!({"schema":"asterion.control.quantified-query-invention/1","state":"native-original-quantified-query-meaning-unresolved","actualOriginalQueryInterpretationBlocker":reason,"originalObjective":objective,"externalEffectsAuthorized":false})))};
 let input=record(fields);let output=query.shape.clone();let p=compile_query(&query,&sources,catalog,&hash(objective))?;
 let mut rows=vec![];let mut distinct=BTreeSet::new();
 for seed in 0..8{let Some(data)=boundary_value(&input,seed,0)else{continue;};if !distinct.insert(data.to_string()){continue;}let reference=match observed(&query,&data,&mut BTreeMap::new(),catalog,b,c){Ok(x)=>x,Err(e)if e.starts_with("E_EXECUTION")||e.starts_with("E_TYPE")=>continue,Err(e)=>return Err(e)};
  let actual=b.run(&p,&data,c)?;if actual["output"]!=reference{return Err("E_INTEGRITY: actual lowered native query diverged from separate original expression interpretation".into());}
  rows.push(json!({"originalTypedInput":data,"actualSourceExpressionInterpretation":reference,"actualNativeProgramOutput":actual["output"],"matched":true,"independentlyAuthoredWholeObjective":false}));
 }
 let(mut f,language,complete)=super::super::repository_system_invention::package_inferred_source_workflow(&p,None,&input,&output,objective,&[],None)?;
 let application=super::application_computation_project::integrate(&host,objective,&mut f,&language,&input,&output,&p,&json!([]))?;
 let source_rows=sources.iter().map(|i|owned_row(&catalog[*i])).collect::<Vec<_>>();
 Ok(Some(json!({"schema":"asterion.control.quantified-query-invention/1","state":if f.is_empty(){"native-original-quantified-query-lowering-unresolved"}else{"native-original-quantified-query-source-candidate-unqualified"},"originalObjective":objective,"sourceRoot":root,"originalRequirementGraphDigest":graph["digest"],"actualOriginalTypedDeclarationSpans":spans.iter().map(|r|host.span(*r)).collect::<Vec<_>>(),"actualOriginalDerivedQuantifiedExpression":describe(&query),"actualIndependentCollectionBindingCount":bind_count(&query),"actualOriginalAcquiredSourceMechanisms":source_rows,"actualSeparateNativeExpressionReplay":rows,"actualInternalLoweringWitnessCount":rows.len(),"actualNativeQuerySemanticsEstablished":rows.len()>=2,"derivedPublicInputInterface":input,"derivedPublicOutputInterface":output,"program":p,"frozenProgramDigest":digest("control.target-source-program",&p)?,"generatedFiles":f,"actualSourceComputationApplication":application,"targetLanguageSelection":language,"actualTargetBackendPackageGenerated":complete,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"originalIndependentMeaningEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()})))
}
