//! Control's working terms are ordinary WP09 JSON values, not a second file format.
//! Exact one-field {"var":"name"} objects denote logical variables in this adapter.
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub type Bindings = BTreeMap<String, Value>;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Atom {
    pub predicate: String,
    #[serde(default, alias = "args")]
    pub arguments: Vec<Value>,
    #[serde(default)]
    pub negative: bool,
}
impl Atom {
    pub fn opposite(&self) -> Self { let mut a=self.clone(); a.negative=!a.negative; a }
    pub fn validate(&self, grounded: bool) -> Result<(), String> {
        if self.predicate.is_empty() { return Err("E_TYPE: nonempty semantic predicate".into()); }
        for a in &self.arguments { validate_term(a)?; }
        if grounded && self.arguments.iter().any(|a| !variables(a).is_empty()) {
            return Err("E_GROUND: semantic observation contains an unresolved variable".into());
        }
        Ok(())
    }
    pub fn key(&self) -> String { serde_json::to_string(self).expect("serializable atom") }
    pub fn index_key(&self) -> String { format!("{}:{}:{}",self.negative,self.arguments.len(),self.predicate) }
}

pub fn variable(value:&Value)->Option<&str> {
    value.as_object().filter(|v|v.len()==1).and_then(|v|v.get("var")).and_then(Value::as_str)
}
pub fn validate_term(value:&Value)->Result<(),String>{
    let mut pending=vec![value];
    while let Some(v)=pending.pop(){match v{
        Value::Object(o)=>{
            if o.len()==1 && o.contains_key("var") && !o["var"].as_str().is_some_and(|s|!s.is_empty()){
                return Err("E_TYPE: nonempty semantic variable name".into());
            }
            pending.extend(o.values());
        },Value::Array(a)=>pending.extend(a),_=>{}
    }}Ok(())
}
pub fn variables(value:&Value)->BTreeSet<String>{
    let mut out=BTreeSet::new();let mut pending=vec![value];
    while let Some(v)=pending.pop(){if let Some(name)=variable(v){out.insert(name.to_owned());continue;}
        match v{Value::Object(o)=>pending.extend(o.values()),Value::Array(a)=>pending.extend(a),_=>{}}
    }out
}
fn resolve(value:&Value,bindings:&Bindings)->Result<Value,String>{
    let mut v=value;let mut seen=BTreeSet::new();
    while let Some(name)=variable(v){
        if !seen.insert(name){return Err("E_BINDING: cyclic variable environment".into());}
        match bindings.get(name){Some(next)=>v=next,None=>break}
    }Ok(v.clone())
}
fn occurs(name:&str,value:&Value,bindings:&Bindings)->Result<bool,String>{
    let mut pending=vec![value.clone()];let mut visited=BTreeSet::new();
    while let Some(v)=pending.pop(){if let Some(n)=variable(&v){
        if n==name{return Ok(true);}
        if visited.insert(n.to_owned()){if let Some(next)=bindings.get(n){pending.push(next.clone());}}
    }else{match v{Value::Object(o)=>pending.extend(o.into_values()),Value::Array(a)=>pending.extend(a),_=>{}}}}
    Ok(false)
}
/// Most-general structural unification, with an occurs check and transactional bindings.
/// A failed alternative cannot leave partial substitutions in its caller.
pub fn unify(left:&Value,right:&Value,bindings:&mut Bindings)->Result<bool,String>{
    validate_term(left)?;validate_term(right)?;
    let mut next=bindings.clone();let mut pending=vec![(left.clone(),right.clone())];
    while let Some((a,b))=pending.pop(){let a=resolve(&a,&next)?;let b=resolve(&b,&next)?;
        if a==b{continue;}
        if let Some(name)=variable(&a){if occurs(name,&b,&next)?{return Ok(false);}next.insert(name.to_owned(),b);continue;}
        if let Some(name)=variable(&b){if occurs(name,&a,&next)?{return Ok(false);}next.insert(name.to_owned(),a);continue;}
        match (a,b){
            (Value::Array(a),Value::Array(b)) if a.len()==b.len()=>pending.extend(a.into_iter().zip(b)),
            (Value::Object(a),Value::Object(mut b)) if a.len()==b.len()=>{
                for(k,v)in a{let Some(w)=b.remove(&k)else{return Ok(false)};pending.push((v,w));}
            },_=>return Ok(false)
        }
    }
    *bindings=next;Ok(true)
}
pub fn unify_atom(left:&Atom,right:&Atom,bindings:&mut Bindings)->Result<bool,String>{
    if left.predicate!=right.predicate||left.negative!=right.negative||left.arguments.len()!=right.arguments.len(){return Ok(false);}
    unify(&json!(left.arguments),&json!(right.arguments),bindings)
}
fn subst(value:&Value,bindings:&Bindings,active:&mut BTreeSet<String>,depth:usize)->Result<Value,String>{
    if depth>256{return Err("E_RESOURCE: semantic term stack admission".into());}
    if let Some(name)=variable(value){if let Some(replacement)=bindings.get(name){
        if !active.insert(name.to_owned()){return Err("E_BINDING: cyclic substitution".into());}
        let result=subst(replacement,bindings,active,depth+1);active.remove(name);return result;
    }}
    match value{
        Value::Array(a)=>Ok(Value::Array(a.iter().map(|v|subst(v,bindings,active,depth+1)).collect::<Result<_,_>>()?)),
        Value::Object(o)=>Ok(Value::Object(o.iter().map(|(k,v)|Ok((k.clone(),subst(v,bindings,active,depth+1)?))).collect::<Result<Map<_,_>,String>>()?)),
        _=>Ok(value.clone())
    }
}
pub fn substitute(value:&Value,bindings:&Bindings)->Result<Value,String>{subst(value,bindings,&mut BTreeSet::new(),0)}
pub fn substitute_atom(atom:&Atom,bindings:&Bindings)->Result<Atom,String>{
    Ok(Atom{predicate:atom.predicate.clone(),negative:atom.negative,arguments:atom.arguments.iter().map(|v|substitute(v,bindings)).collect::<Result<_,_>>()?})
}

fn generalize(columns:&[Value],memo:&mut BTreeMap<String,String>,depth:usize)->Result<Value,String>{
    if depth>256{return Err("E_RESOURCE: conceptual induction stack admission".into());}
    let first=columns.first().ok_or("E_TYPE: nonempty conceptual examples")?;
    if columns.iter().all(|v|v==first){return Ok(first.clone());}
    if let Some(a)=first.as_array(){if columns.iter().all(|v|v.as_array().is_some_and(|b|b.len()==a.len())){
        return Ok(Value::Array((0..a.len()).map(|i|generalize(&columns.iter().map(|v|v[i].clone()).collect::<Vec<_>>(),memo,depth+1)).collect::<Result<_,_>>()?));
    }}
    if let Some(a)=first.as_object(){if columns.iter().all(|v|v.as_object().is_some_and(|b|b.len()==a.len()&&a.keys().all(|k|b.contains_key(k)))){
        return Ok(Value::Object(a.keys().map(|k|Ok((k.clone(),generalize(&columns.iter().map(|v|v[k].clone()).collect::<Vec<_>>(),memo,depth+1)?))).collect::<Result<Map<_,_>,String>>()?));
    }}
    let signature=serde_json::to_string(columns).map_err(|e|e.to_string())?;
    let new_name=format!("v{}",memo.len());let name=memo.entry(signature).or_insert(new_name);
    Ok(json!({"var":name}))
}
/// Least-general generalization preserves repeated relationships across all examples.
/// It is a hypothesis; validation and provenance are handled by the acquisition layer.
pub fn anti_unify(examples:&[Value])->Result<Value,String>{
    if examples.is_empty(){return Err("E_TYPE: conceptual examples required".into());}
    if examples.iter().any(|v|!variables(v).is_empty()){return Err("E_GROUND: induction evidence must contain actual values".into());}
    generalize(examples,&mut BTreeMap::new(),0)
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn occurs_check_and_failed_match_leave_no_bindings(){
        let x=json!({"var":"x"});let mut b=Bindings::new();
        assert!(!unify(&x,&json!([x]),&mut b).unwrap());assert!(b.is_empty());
        assert!(!unify(&json!([{"var":"x"},{"var":"x"}]),&json!([1,2]),&mut b).unwrap());assert!(b.is_empty());
    }
    #[test]fn structural_generalization_preserves_identity_and_unfamiliar_nesting(){
        let examples=[json!({"edge":[{"id":"a"},{"id":"a"}],"kind":"owned"}),json!({"edge":[{"id":"b"},{"id":"b"}],"kind":"owned"})];
        let g=anti_unify(&examples).unwrap();let mut b=Bindings::new();
        assert!(unify(&g,&json!({"edge":[{"id":"c"},{"id":"c"}],"kind":"owned"}),&mut b).unwrap());
        assert!(!unify(&g,&json!({"edge":[{"id":"c"},{"id":"d"}],"kind":"owned"}),&mut Bindings::new()).unwrap());
        assert_eq!(substitute(&g,&b).unwrap(),json!({"edge":[{"id":"c"},{"id":"c"}],"kind":"owned"}));
    }
}

/// Conservative canonical key for exact ground-term postings. Unlike raw
/// JSON serialization, this is invariant to object insertion order. Values
/// whose represented numeric equality cannot be guaranteed by a key (e.g.
/// floating-point signed zero or implementation-specific decimal encodings)
/// deliberately fall back to structural unification instead of being pruned.
pub(crate) fn exact_term_posting_key(value:&Value)->Option<String>{
 fn append(v:&Value,out:&mut String,depth:usize)->Option<()>{
  if depth>64||out.len()>512{return None;}
  match v{
   Value::Null=>out.push('n'),Value::Bool(b)=>out.push(if *b{'t'}else{'f'}),
   Value::Number(n)=>{if !n.is_i64()&&!n.is_u64(){return None;}out.push('i');out.push_str(&n.to_string());out.push(';');}
   Value::String(s)=>{out.push('s');out.push_str(&serde_json::to_string(s).ok()?);}
   Value::Array(values)=>{out.push('[');for a in values{append(a,out,depth+1)?;out.push(',');}out.push(']');}
   Value::Object(map)=>{if variable(v).is_some(){return None;}out.push('{');let mut keys=map.keys().collect::<Vec<_>>();keys.sort_unstable();for k in keys{out.push_str(&serde_json::to_string(k).ok()?);out.push(':');append(map.get(k)?,out,depth+1)?;out.push(',');}out.push('}');}
  }
  (out.len()<=512).then_some(())
 }
 let mut out=String::new();append(value,&mut out,0)?;Some(out)
}
pub(crate) fn exact_atom_posting_key(atom:&Atom)->Option<String>{
 let keys=atom.arguments.iter().map(exact_term_posting_key).collect::<Option<Vec<_>>>()?;
 serde_json::to_string(&(atom.index_key(),keys)).ok().filter(|s|s.len()<=4096)
}
