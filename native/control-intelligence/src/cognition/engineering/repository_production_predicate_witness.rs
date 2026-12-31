//! Source-derived branch-condition witnesses, not expected outputs. An
//! independent, re-opened source oracle still determines actual behavior.
//! Exact caller argument roles and earlier immutable bindings are preserved.
use super::*;
#[derive(Clone)] enum Scalar { Input(String), Literal(Value), Extremum(bool,Vec<Scalar>) }
struct Fuel<'a>{left:u64,cancel:&'a AtomicBool}
impl Fuel<'_>{fn spend(&mut self,n:u64)->R<()>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: production predicate witness".into());}if n>self.left{return Err("E_RESOURCE: source predicate witness expansion".into());}self.left-=n;Ok(())}}
fn scalar(node:&Value,ct:&Contract,f:&mut Fuel<'_>,depth:usize)->R<Option<Scalar>>{
 f.spend(1)?;if depth>128{return Ok(None)};if let Some(binding)=projected_argument(node,&ct.projected_arguments){return Ok(Some(Scalar::Input(binding.formal.clone())));}
 Ok(match k(node){
  "Name"=>{let Some(name)=node["id"].as_str()else{return Ok(None)};if let Some(role)=ct.mapped.get(name){Some(Scalar::Input(role.clone()))}else if let Some(binding)=ct.source_slice.iter().find(|a|a.name==name){scalar(&binding.value,ct,f,depth+1)?}else{None}},
  "Constant"=>{let v=&node["value"];(v.is_number()||v.is_string()||v.is_boolean()||v.is_null()).then(||Scalar::Literal(v.clone()))},
  "Call"=>{
   let Some(name)=node["func"]["id"].as_str().filter(|n|matches!(*n,"min"|"max"))else{return Ok(None)};
   if !ct.extrema_names_unshadowed||ct.mapped.contains_key(name)||ct.source_slice.iter().any(|a|a.name==name)||node["keywords"].as_array().is_none_or(|a|!a.is_empty()){return Ok(None)};
   // Only the builtin extrema of two or more explicit scalar operands.
   let Some(args)=node["args"].as_array().filter(|a|a.len()>=2)else{return Ok(None)};let mut values=Vec::new();
   for arg in args{let Some(v)=scalar(arg,ct,f,depth+1)?else{return Ok(None)};values.push(v);}Some(Scalar::Extremum(name=="max",values))
  },_=>None
 })
}
type Groups=Vec<Vec<Value>>;
fn opposite(op:&str)->Option<&'static str>{Some(match op{"eq"=>"ne","ne"=>"eq","gt"=>"le","ge"=>"lt","lt"=>"ge","le"=>"gt",_=>return None})}
fn reverse(op:&str)->Option<&'static str>{Some(match op{"eq"=>"eq","ne"=>"ne","gt"=>"lt","ge"=>"le","lt"=>"gt","le"=>"ge",_=>return None})}
fn combine(left:Groups,right:Groups,and:bool,f:&mut Fuel<'_>)->R<Groups>{
 if !and{let mut result=left;f.spend(right.iter().map(|g|g.len()as u64+1).sum())?;result.extend(right);return Ok(result);}
 let mut result=Vec::new();for a in &left{for b in &right{f.spend((a.len()+b.len()+1)as u64)?;let mut group=a.clone();group.extend(b.iter().cloned());result.push(group);}}Ok(result)
}
fn compare(a:&Scalar,op:&str,b:&Scalar,f:&mut Fuel<'_>)->R<Option<Groups>>{
 f.spend(1)?;
 if let Scalar::Extremum(max,children)=a{
  // For a total ordered scalar domain max(xs)<y iff every x<y;
  // min(xs)<y iff at least one x<y. Reverse for > or >=.
  let Some(and)=(match op{"lt"|"le"=>Some(*max),"gt"|"ge"=>Some(!*max),_=>None})else{return Ok(None)};
  let mut result=if and{vec![vec![]]}else{vec![]};for child in children{let Some(next)=compare(child,op,b,f)?else{return Ok(None)};result=combine(result,next,and,f)?;}return Ok(Some(result));
 }
 if matches!(b,Scalar::Extremum(..)){return compare(b,reverse(op).unwrap_or(op),a,f);}
 let condition=match(a,b){
  (Scalar::Input(field),Scalar::Input(other))=>json!({"path":[field],"operator":op,"valueExpression":{"op":"input-field","path":[other]}}),
  (Scalar::Input(field),Scalar::Literal(value))=>json!({"path":[field],"operator":op,"value":value}),
  (Scalar::Literal(_),Scalar::Input(_))=>return compare(b,reverse(op).unwrap_or(op),a,f),
  _=>return Ok(None),
 };Ok(Some(vec![vec![condition]]))
}
fn predicate(node:&Value,truth:bool,ct:&Contract,f:&mut Fuel<'_>,depth:usize)->R<Option<Groups>>{
 f.spend(1)?;if depth>128{return Ok(None)};
 match k(node){
  "BoolOp"=>{let and=match k(&node["op"]){"And"=>truth,"Or"=>!truth,_=>return Ok(None)};let Some(children)=node["values"].as_array()else{return Ok(None)};let mut result=if and{vec![vec![]]}else{vec![]};for child in children{let Some(next)=predicate(child,truth,ct,f,depth+1)?else{return Ok(None)};result=combine(result,next,and,f)?;}Ok(Some(result))},
  "UnaryOp" if k(&node["op"])=="Not"=>predicate(&node["operand"],!truth,ct,f,depth+1),
  "Compare"=>{let Some(ops)=node["ops"].as_array()else{return Ok(None)};let Some(rights)=node["comparators"].as_array().filter(|r|r.len()==ops.len())else{return Ok(None)};let mut left=&node["left"];let mut result=if truth{vec![vec![]]}else{vec![]};for(operator,right)in ops.iter().zip(rights){let operation=match k(operator){"Eq"=>"eq","NotEq"=>"ne","Lt"=>"lt","LtE"=>"le","Gt"=>"gt","GtE"=>"ge",_=>return Ok(None)};let op=if truth{operation}else{opposite(operation).unwrap_or(operation)};let (Some(a),Some(b))=(scalar(left,ct,f,depth+1)?,scalar(right,ct,f,depth+1)?)else{return Ok(None)};let Some(next)=compare(&a,op,&b,f)?else{return Ok(None)};result=combine(result,next,truth,f)?;left=right;}Ok(Some(result))},
  "Name"=>{if let Some(binding)=node["id"].as_str().and_then(|n|ct.source_slice.iter().find(|a|a.name==n)){return predicate(&binding.value,truth,ct,f,depth+1)};let Some(Scalar::Input(field))=scalar(node,ct,f,depth+1)?else{return Ok(None)};Ok(Some(vec![vec![json!({"path":[field],"operator":"eq","value":truth})]]))},
  _=>Ok(None)
 }
}
pub(super) fn groups(ct:&Contract,memory:u64,c:&AtomicBool)->R<Value>{
 let mut fuel=Fuel{left:memory/256,cancel:c};let mut rows=Vec::<Value>::new();let mut seen=BTreeSet::<String>::new();
 // Group expansion is only an optional probe optimization. If unsupported
 // or resource-bounded, preserve independent generic literal coverage.
 for truth in [true,false]{let groups=match predicate(&ct.expected_expression,truth,ct,&mut fuel,0){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>break,Err(e)=>return Err(e)};
  for group in groups{if group.is_empty(){continue;}let key=json!(group).to_string();if seen.insert(key){rows.push(json!({"conditions":group,"actualOriginalSourcePredicateTruthHint":truth,"notExpectedOutput":true}));}}
 }
 Ok(json!(rows))
}
