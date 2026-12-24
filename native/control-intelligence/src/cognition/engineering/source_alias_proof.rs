//! Sound, narrowly scoped lexical equivalence for reconstructed owned source.
//! A local alias of an already bound immutable value can be removed without
//! changing evaluation, error behavior, control flow, call identity, or
//! numeric semantics. Other initializers are retained in original order.
//! Alpha-renaming is capture avoiding. No algebraic rewriting, evaluation
//! sampling, arbitrary dead-code elimination, or unknown binder is accepted.
use super::{analysis,digest,resident_bytes};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Default)]struct Stats{next:usize,removed:usize,retained:usize,renamed:usize}
impl Stats{fn binding(&mut self)->Result<String,String>{let n=self.next;self.next=self.next.checked_add(1).ok_or("E_RESOURCE: lexical proof binding identities")?;Ok(format!("proof_local_{n}"))}fn evidence(&self)->Value{json!({"removedBoundVariableAliases":self.removed,"retainedEvaluatedBindings":self.retained,"canonicalLexicalVariables":self.renamed})}}
type Scope=BTreeMap<String,String>;
fn name<'a>(v:&'a Value,field:&str)->Result<&'a str,String>{v[field].as_str().filter(|n|!n.is_empty()).ok_or("E_SCOPE: lexical proof binding name".into())}
fn exact_keys(node:&Value,keys:&[&str])->bool{node.as_object().is_some_and(|v|v.len()==keys.len()&&keys.iter().all(|k|v.contains_key(*k)))}
fn rewrite(node:&Value,scope:&Scope,stats:&mut Stats,cancel:&AtomicBool,depth:usize)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: lexical source equivalence".into());}if depth>256{return Err("E_RESOURCE: lexical source proof stack".into())}
 let op=name(node,"op")?;let mut result=node.clone();
 match op{
  "const"=>{if !exact_keys(node,&["op","value"]){return Err("E_UNSUPPORTED: literal proof shape".into());}return Ok(result);},
  "input"=>{if !exact_keys(node,&["op","path"])&&!exact_keys(node,&["op"]){return Err("E_UNSUPPORTED: input proof shape".into());}return Ok(result);},
  "var"=>{if !exact_keys(node,&["op","name"]){return Err("E_UNSUPPORTED: lexical reference shape".into());}let id=scope.get(name(node,"name")?).ok_or("E_SCOPE: unresolved immutable lexical reference")?;result["name"]=json!(id);stats.renamed+=1;return Ok(result);},
  "let"=>{if !exact_keys(node,&["op","bindings","body"]){return Err("E_UNSUPPORTED: lexical block shape".into());}let rows=node["bindings"].as_array().ok_or("E_SCOPE: lexical block bindings")?;let mut scope=scope.clone();let mut retained=vec![];
   for binding in rows{if !exact_keys(binding,&["name","value"]){return Err("E_UNSUPPORTED: lexical binding shape".into());}let prior=name(binding,"name")?;let value=rewrite(&binding["value"],&scope,stats,cancel,depth+1)?;
    if value["op"]=="var"&&exact_keys(&value,&["op","name"]){let id=name(&value,"name")?.to_owned();if !scope.values().any(|bound|*bound==id){return Err("E_SCOPE: alias is not a previously bound immutable value".into());}scope.insert(prior.to_owned(),id);stats.removed+=1;}
    else{let fresh=stats.binding()?;scope.insert(prior.to_owned(),fresh.clone());retained.push(json!({"name":fresh,"value":value}));stats.retained+=1;}}
   let mut body=rewrite(&node["body"],&scope,stats,cancel,depth+1)?;
   // Adjacent sequential lets are one evaluation sequence. Preserve every
   // non-alias binding and its order, including potentially failing reads.
   if body["op"]=="let"&&exact_keys(&body,&["op","bindings","body"]){retained.extend(body["bindings"].as_array().ok_or("E_INVARIANT: canonical lexical bindings")?.iter().cloned());body=body["body"].clone();}
   return if retained.is_empty(){Ok(body)}else{Ok(json!({"op":"let","bindings":retained,"body":body}))};},
  "call"=>{if !exact_keys(node,&["op","name","args"]){return Err("E_UNSUPPORTED: call proof shape".into());}let _=name(node,"name")?;},
  "if"=>{if !exact_keys(node,&["op","condition","then","else"]){return Err("E_UNSUPPORTED: conditional proof shape".into());}for field in ["condition","then","else"]{result[field]=rewrite(&node[field],scope,stats,cancel,depth+1)?;}return Ok(result);},
  "not"=>{if !exact_keys(node,&["op","value"]){return Err("E_UNSUPPORTED: negation proof shape".into());}result["value"]=rewrite(&node["value"],scope,stats,cancel,depth+1)?;return Ok(result);},
  "and"|"or"=>{if !exact_keys(node,&["op","items"]){return Err("E_UNSUPPORTED: logical proof shape".into());}result["items"]=json!(node["items"].as_array().ok_or("E_SCOPE: logical items")?.iter().map(|n|rewrite(n,scope,stats,cancel,depth+1)).collect::<Result<Vec<_>,_>>()?);return Ok(result);},
  "compare"=>{if !exact_keys(node,&["op","operator","args"])&&!exact_keys(node,&["op","operator","numeric","args"]){return Err("E_UNSUPPORTED: comparison proof shape".into());}},
  "integer"=>{if !exact_keys(node,&["op","operator","args"]){return Err("E_UNSUPPORTED: integer proof shape".into());}},
  "concat"=>{if !exact_keys(node,&["op","args"]){return Err("E_UNSUPPORTED: concatenation proof shape".into());}},
  _=>return Err(format!("E_UNSUPPORTED: no sound lexical normalization for operation {op}"))
 }
 result["args"]=json!(node["args"].as_array().ok_or("E_SCOPE: lexical callable operands")?.iter().map(|n|rewrite(n,scope,stats,cancel,depth+1)).collect::<Result<Vec<_>,_>>()?);Ok(result)
}
fn normal_form(program:&Value,cancel:&AtomicBool)->Result<(Value,Value),String>{
 analysis::pure_closed(program)?;let mut output=program.clone();let mut whole=Stats::default();output["body"]=rewrite(&program["body"],&Scope::new(),&mut whole,cancel,0)?;
 if let Some(functions)=program.get("functions"){for (name_,f) in functions.as_object().ok_or("E_SCOPE: lexical source functions")?{if !exact_keys(f,&["parameters","body"]){return Err("E_UNSUPPORTED: lexical source declaration shape".into());}let mut scope=Scope::new();let params=f["parameters"].as_array().ok_or("E_SCOPE: lexical callable parameters")?;let mut canonical=vec![];let mut seen=BTreeSet::new();for (i,param) in params.iter().enumerate(){let n=param.as_str().filter(|n|!n.is_empty()).ok_or("E_SCOPE: lexical callable parameter")?;if !seen.insert(n){return Err("E_SCOPE: duplicate lexical callable parameter".into());}let id=format!("proof_param_{i}");scope.insert(n.to_owned(),id.clone());canonical.push(id);}
   // Each function has its own immutable parameter scope; never leak a
   // canonical binding across different source declaration signatures.
   whole.next=0;output["functions"][name_]["parameters"]=json!(canonical);output["functions"][name_]["body"]=rewrite(&f["body"],&scope,&mut whole,cancel,0)?;}}
 analysis::pure_closed(&output)?;Ok((output,whole.evidence()))
}
pub(super) fn prove(left:&Value,right:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 if resident_bytes(&json!({"left":left,"right":right}))?.saturating_mul(4)>memory{return Err("E_RESOURCE: lexical source proof exceeds memory grant".into());}
 let (a,sa)=match normal_form(left,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_UNSUPPORTED:")=>return Ok(json!({"state":"lexical-proof-unsupported","reason":e})),Err(e)=>return Err(e)};
 let (b,sb)=match normal_form(right,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_UNSUPPORTED:")=>return Ok(json!({"state":"lexical-proof-unsupported","reason":e})),Err(e)=>return Err(e)};
 let da=digest("control.engineering.source",&a)?;let db=digest("control.engineering.source",&b)?;let same=a==b;
 Ok(json!({"schema":"asterion.control.immutable-lexical-source-equivalence/1","state":if same{"lexical-source-equivalent"}else{"lexical-source-not-equivalent"},"leftOriginalDigest":digest("control.engineering.source",left)?,"rightOriginalDigest":digest("control.engineering.source",right)?,"leftCanonicalDigest":da,"rightCanonicalDigest":db,"left":sa,"right":sb,"canonicalEquality":same,"proofScope":"immutable lexical alpha-renaming and removal of already-bound variable aliases only, preserving every non-alias initializer, all calls and exact operation/control structure","executionResourceReceiptsEquivalent":false,"activationAuthorized":false,"publicationAuthorized":false}))
}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{prove(&q["leftProgram"],&q["rightProgram"],q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)}
/// Restore exact original callable parameter identities after canonical alias
/// normalization, enabling learned source patterns to retain their actual
/// original source binding vocabulary. Only use this when the original
/// before program already has this normalized representation, so acquired
/// rules cannot silently change the target matching coordinate system.
fn restore_parameters(node:&mut Value,rename:&BTreeMap<String,String>)->Result<(),String>{match node{Value::Object(o)=>{if o.get("op").and_then(Value::as_str)==Some("const"){return Ok(());}if o.get("op").and_then(Value::as_str)==Some("var"){let id=o.get("name").and_then(Value::as_str).ok_or("E_SCOPE: normalized lexical variable")?;if let Some(original)=rename.get(id){o.insert("name".into(),json!(original));}return Ok(());}if o.get("op").and_then(Value::as_str)==Some("let"){for binding in o.get("bindings").and_then(Value::as_array).ok_or("E_SCOPE: canonical retained bindings")?{if binding["name"].as_str().is_some_and(|s|rename.values().any(|v|v==s)){return Err("E_UNSUPPORTED: restored original parameter would collide with canonical retained binding".into());}}}for v in o.values_mut(){restore_parameters(v,rename)?;}},Value::Array(a)=>for v in a{restore_parameters(v,rename)?;},_=>{}}Ok(())}
pub(super) fn normalize_for_acquisition(program:&Value,original:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let (mut output,_)=match normal_form(program,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_UNSUPPORTED:")=>return Ok(None),Err(e)=>return Err(e)};
 if let Some(functions)=output.get_mut("functions"){let rows=functions.as_object_mut().ok_or("E_SCOPE: normalized source functions")?;let original_rows=original["functions"].as_object().ok_or("E_SCOPE: original callable parameter identities")?;if rows.len()!=original_rows.len()||rows.keys().ne(original_rows.keys()){return Ok(None);}for (id,f) in rows{let old=original_rows[id]["parameters"].as_array().ok_or("E_SCOPE: original callable parameters")?;let canonical=f["parameters"].as_array().filter(|v|v.len()==old.len()).ok_or("E_SCOPE: canonical callable parameters")?;let mut rename=BTreeMap::new();for (a,b) in canonical.iter().zip(old){rename.insert(a.as_str().ok_or("E_SCOPE: canonical parameter identity")?.to_owned(),b.as_str().ok_or("E_SCOPE: original parameter identity")?.to_owned());}match restore_parameters(&mut f["body"],&rename){Ok(())=>{},Err(e)if e.starts_with("E_UNSUPPORTED:")=>return Ok(None),Err(e)=>return Err(e)}f["parameters"]=json!(old);}}
 let proof=prove(program,&output,memory,cancel)?;if proof["state"]!="lexical-source-equivalent"{return Ok(None);}Ok(Some((output,proof)))
}
