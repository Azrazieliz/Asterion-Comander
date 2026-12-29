//! Separate receiver-state observation from proof of fully closed evaluation.
//! An unresolved language operator no longer erases exact local field access
//! requirements. Such a consumer is usable only as a conditional source repair
//! hypothesis; it cannot establish a movable initializer or a normal continuation.
use super::*;

pub(super) fn argument_names(v:&Value,out:&mut BTreeSet<String>)->bool {
 match k(v){
  "Constant"=>true,
  "Name"=>name(v).is_some_and(|n|!sensitive(n)&&{out.insert(n.to_owned());true}),
  "Attribute"=>v["attr"].as_str().is_some_and(|n|!n.starts_with("__")&&!sensitive(n))&&argument_names(&v["value"],out),
  "Subscript"=>argument_names(&v["value"],out)&&argument_names(&v["slice"],out),
  "Slice"=>["lower","upper","step"].into_iter().all(|n|v[n].is_null()||argument_names(&v[n],out)),
  "BinOp"=>argument_names(&v["left"],out)&&argument_names(&v["right"],out),
  "UnaryOp"=>argument_names(&v["operand"],out),
  "Compare"=>argument_names(&v["left"],out)&&body(v,"comparators").iter().all(|x|argument_names(x,out)),
  "BoolOp"=>body(v,"values").iter().all(|x|argument_names(x,out)),
  "IfExp"=>["test","body","orelse"].into_iter().all(|n|argument_names(&v[n],out)),
  "Tuple"|"List"|"Set"=>body(v,"elts").iter().all(|x|argument_names(x,out)),
  "Dict"=>body(v,"keys").len()==body(v,"values").len()&&body(v,"keys").iter().all(|x|argument_names(x,out))&&body(v,"values").iter().all(|x|argument_names(x,out)),
  _=>false
 }
}
pub(super) fn call_argument_names(call:&Value)->Option<BTreeSet<String>> {
 let mut result=BTreeSet::new();
 (body(call,"args").iter().all(|x|argument_names(x,&mut result))&&body(call,"keywords").iter().all(|x|x["arg"].is_string()&&argument_names(&x["value"],&mut result))).then_some(result)
}
pub(super) fn simple_call(call:&Value)->bool {
 body(call,"args").iter().all(|x|matches!(k(x),"Name"|"Constant"))&&body(call,"keywords").iter().all(|x|x["arg"].is_string()&&matches!(k(&x["value"]),"Name"|"Constant"))
}
fn consumer_expr(v:&Value,owner:&str,locals:&BTreeSet<String>,methods:&BTreeSet<String>,deps:&mut BTreeSet<String>)->bool {
 if v.is_null(){return true;}
 if let Some(field)=self_attr(v,owner){return !field.starts_with("__")&&!sensitive(field)&&!methods.contains(field);}
 if k(v)=="Call"{
  let Some(callee)=self_attr(&v["func"],owner).filter(|n|methods.contains(*n)&&!sensitive(n))else{return false;};
  if !body(v,"args").iter().all(|x|consumer_expr(x,owner,locals,methods,deps))||!body(v,"keywords").iter().all(|x|x["arg"].is_string()&&consumer_expr(&x["value"],owner,locals,methods,deps)){return false;}
  deps.insert(callee.to_owned());return true;
 }
 match k(v){
  "Name"=>name(v).is_some_and(|n|n!=owner&&locals.contains(n)&&!sensitive(n)),
  "Constant"=>true,
  "Attribute"=>v["attr"].as_str().is_some_and(|n|!n.starts_with("__")&&!sensitive(n))&&consumer_expr(&v["value"],owner,locals,methods,deps),
  "Subscript"=>["value","slice"].into_iter().all(|n|consumer_expr(&v[n],owner,locals,methods,deps)),
  "Slice"=>["lower","upper","step"].into_iter().all(|n|consumer_expr(&v[n],owner,locals,methods,deps)),
  "BinOp"=>["left","right"].into_iter().all(|n|consumer_expr(&v[n],owner,locals,methods,deps)),
  "UnaryOp"=>consumer_expr(&v["operand"],owner,locals,methods,deps),
  "Compare"=>consumer_expr(&v["left"],owner,locals,methods,deps)&&body(v,"comparators").iter().all(|x|consumer_expr(x,owner,locals,methods,deps)),
  "BoolOp"=>body(v,"values").iter().all(|x|consumer_expr(x,owner,locals,methods,deps)),
  "IfExp"=>["test","body","orelse"].into_iter().all(|n|consumer_expr(&v[n],owner,locals,methods,deps)),
  "Tuple"|"List"|"Set"=>body(v,"elts").iter().all(|x|consumer_expr(x,owner,locals,methods,deps)),
  "Dict"=>body(v,"keys").len()==body(v,"values").len()&&body(v,"keys").iter().all(|x|!x.is_null()&&consumer_expr(x,owner,locals,methods,deps))&&body(v,"values").iter().all(|x|consumer_expr(x,owner,locals,methods,deps)),
  _=>false
 }
}
/// Recognize source-only value consumers without treating dynamic arithmetic,
/// aggregate/index access, or conditions as a proven effect-free computation.
/// No ambient call, mutation through an argument, or escaped receiver is admitted.
pub(super) fn consumer_block(rows:&[Value],owner:&str,locals:&mut BTreeSet<String>,methods:&BTreeSet<String>,deps:&mut BTreeSet<String>,b:&mut Budget,c:&AtomicBool)->Result<bool,String>{
 for row in rows{check(b,c)?;let ok=match k(row){
  "Pass"=>true,
  "Expr"|"Return"=>consumer_expr(&row["value"],owner,locals,methods,deps),
  "Assign"=>consumer_expr(&row["value"],owner,locals,methods,deps)&&body(row,"targets").iter().all(|x|name(x).filter(|n|*n!=owner&&!sensitive(n)).is_some_and(|n|{locals.insert(n.to_owned());true})),
  "AnnAssign"=>!row["value"].is_null()&&consumer_expr(&row["value"],owner,locals,methods,deps)&&name(&row["target"]).filter(|n|*n!=owner&&!sensitive(n)).is_some_and(|n|{locals.insert(n.to_owned());true}),
  "If"=>if consumer_expr(&row["test"],owner,locals,methods,deps){let mut yes=locals.clone();let mut no=locals.clone();let a=consumer_block(body(row,"body"),owner,&mut yes,methods,deps,b,c)?;let z=consumer_block(body(row,"orelse"),owner,&mut no,methods,deps,b,c)?;*locals=yes.intersection(&no).cloned().collect();a&&z}else{false},
  _=>false};if !ok{return Ok(false);}
 }Ok(true)
}
pub(super) fn read_fields(summary:&Value)->BTreeSet<String>{
 summary["actualOriginalFieldReads"].as_array().into_iter().flatten().filter_map(|x|x["field"].as_str().map(str::to_owned)).chain(summary["requiredPriorStateFields"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()
}
