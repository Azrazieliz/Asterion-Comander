//! Lower original native graph dataflow links into a pure role overlay.
//! Whole external records may have varying actual branch/optional presence;
//! upstream output supplies only its exact reviewed nested destination
//! port. Do not silently drop prior links, overwrite a conflicting value,
//! normalize raw keys, or borrow historical example inputs.
use super::{esc,st,R,variable,select};
use serde_json::{json,Value};
fn var(name:&str)->Value{json!({"op":"var","name":name})}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn get(value:Value,key:&str)->Value{json!({"op":"get","value":value,"path":format!("/{}",esc(key))})}
fn match_value(value:Value,pattern:Value)->Value{get(json!({"op":"match","value":value,"pattern":pattern}),"matched")}
fn typed(value:Value,t:&str)->Value{match_value(value,json!({"$var":"overlay_type","$type":t}))}
fn choose(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn check(condition:Value,value:Value,code:&str)->Value{json!({"op":"assert","condition":condition,"value":value,"code":code})}
fn exact_equal(a:Value,b:Value)->Value{match_value(json!({"op":"array","items":[a,b]}),json!([{"$var":"overlay_same_value"},{"$var":"overlay_same_value"}]))}
fn pointer_parts(path:&str)->R<Vec<String>>{if path.is_empty(){return Ok(vec![]);}let rest=path.strip_prefix('/').ok_or("E_TYPE: original graph link JSON pointer")?;rest.split('/').map(|s|{let mut chars=s.chars();let mut decoded=String::new();while let Some(c)=chars.next(){if c!='~'{decoded.push(c);continue;}match chars.next(){Some('0')=>decoded.push('~'),Some('1')=>decoded.push('/'),_=>return Err("E_TYPE: original graph role pointer escape".into())}}Ok(decoded)}).collect()}
struct Lower{prefix:String,next:usize}
impl Lower{
 fn name(&mut self,role:&str)->String{let name=format!("{}_{}_{}",self.prefix,role,self.next);self.next+=1;name}
 fn has_key(&mut self,object:Value,key:&str)->Value{
  let item=self.name("key");let acc=self.name("seen");let index=self.name("index");
  json!({"op":"fold","value":{"op":"keys","value":object},"initial":constant(json!(false)),"itemName":item,"indexName":index,"accumulatorName":acc,
   "body":{"op":"or","items":[var(&acc),match_value(var(&item),json!(key))]}})
 }
 fn insert(&mut self,parent:Value,path:&[String],upstream:Value)->R<Value>{
  let Some((head,tail))=path.split_first()else{return Ok(check(exact_equal(parent,upstream.clone()),upstream,"original-native-graph-link-conflicting-whole-input"));};
  let supplied=self.name("supplied");let object=self.name("record");let presence=self.name("present");let old=self.name("old");
  // Native skill insertion treats absent/null parent as an empty record,
  // but does not permit overwriting a scalar parent or conflicting leaf.
  let admitted=choose(typed(var(&supplied),"null"),constant(json!({})),check(typed(var(&supplied),"object"),var(&supplied),"original-native-graph-linked-parent-not-record"));
  let previous=choose(var(&presence),get(var(&object),head),constant(Value::Null));
  let replacement=if tail.is_empty(){choose(var(&presence),check(exact_equal(var(&old),upstream.clone()),upstream.clone(),"original-native-graph-link-conflicting-external-value"),upstream)}
     else{self.insert(var(&old),tail,upstream)?};
  let fields=std::collections::BTreeMap::from([(head.clone(),replacement)]);
  let merged=json!({"op":"merge","replace":true,"args":[var(&object),{"op":"record","fields":fields}]});
  let inner=letv(&old,previous,merged);
  let inner=letv(&presence,self.has_key(var(&object),head),inner);
  Ok(letv(&supplied,parent,letv(&object,admitted,inner)))
 }
}
/// Apply the exact original ordered links to the freshly selected external
/// stage input. A complete stage input supplied by its one root link receives
/// no unrelated external record. Descendant links preserve other keys.
pub(super) fn stage_argument(stage:&str,external:Option<Value>,links:&[Value],scope:&str)->R<Value>{
 let prefix=scope.get(..16).ok_or("E_INTEGRITY: original graph role scope identity")?;let mut lower=Lower{prefix:format!("graph_link_{prefix}_{stage}"),next:0};
 let relevant=links.iter().filter(|l|l["toStage"]==stage).collect::<Vec<_>>();
 let supplied=external.is_some();let mut assembled=external.unwrap_or_else(||constant(Value::Null));
 for link in relevant{
  let source=st(link,"fromStage")?;let from=link["fromPath"].as_str().ok_or("E_TYPE: original linked source output path")?;let to=link["toPath"].as_str().ok_or("E_TYPE: original linked consumer path")?;
  let upstream=select(variable(source),from);let path=pointer_parts(to)?;
  if path.is_empty()&&!supplied{assembled=upstream;continue;}
  let name=lower.name("upstream");let inserted=lower.insert(assembled,&path,var(&name))?;assembled=letv(&name,upstream,inserted);
 }
 Ok(assembled)
}
