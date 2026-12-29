//! One response reuses the same exact native realization of a grounded
//! proposition across binding tuples, proof ancestors and correction clauses.
//! Work is divided among distinct semantic demands, not repeated for each
//! occurrence. The structural fallback is an explicit representation of
//! the verified source proposition, never a claim of fluent realization.
use super::*;
#[derive(Clone)]pub(in crate::cognition::workspace::dialogue) struct Surface{pub text:String,pub native:Option<Value>}
pub(in crate::cognition::workspace::dialogue) struct Cache{grant:Value,remaining:u64,planned:usize,rows:BTreeMap<String,Option<Value>>,memory:u64,bytes:u64}
impl Cache{
 pub(in crate::cognition::workspace::dialogue) fn new(grant:&Value,work:u64,planned:usize)->Self{Self{grant:grant.clone(),remaining:work,planned:planned.max(1),rows:BTreeMap::new(),memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8,bytes:0}}
 pub(in crate::cognition::workspace::dialogue) fn native(&mut self,s:&Interaction,a:&Atom,c:&AtomicBool)->Result<Option<Value>,String>{
  if a.validate(true).is_err(){return Ok(None);}
  let key=a.key();if let Some(row)=self.rows.get(&key){return Ok(row.clone());}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native cached proof realization".into());}
  if self.remaining<16{return Ok(None);}let slice=(self.remaining/self.planned.max(1)as u64).max(16).min(self.remaining);self.remaining-=slice;self.planned=self.planned.saturating_sub(1);
  let mut local=self.grant.clone();local["work"]=json!(slice);let result=super::realize(s,a,&local,c)?;
  let extent=crate::cognition::workspace::serialized_extent(&result)?.saturating_mul(4).saturating_add(key.len()as u64*4+128);
  if self.bytes.saturating_add(extent)<=self.memory{self.bytes+=extent;self.rows.insert(key,result.clone());}Ok(result)
 }
 pub(in crate::cognition::workspace::dialogue) fn exact(&mut self,s:&Interaction,a:&Atom,c:&AtomicBool)->Result<Surface,String>{
  if let Some(native)=self.native(s,a,c)?{if let Some(text)=native["text"].as_str().filter(|v|!v.trim().is_empty()){return Ok(Surface{text:text.to_owned(),native:Some(native)});}}
  Ok(Surface{text:structural(s,a),native:None})
 }
}
/// Keep predicate, explicit negation and every typed argument. A blank
/// grammatical surface may not suppress a proved proposition or negate it.
/// Original symbols are displayed rather than guessed translations.
pub(in crate::cognition::workspace::dialogue) fn structural(s:&Interaction,a:&Atom)->String{
 let prefix=match(s.language.as_str(),a.negative){("fr",true)=>"Relation négative : ",("fr",false)=>"Relation : ",("de",true)=>"Verneinte Relation: ",("de",false)=>"Relation: ",("ja",true)=>"否定関係：",("ja",false)=>"関係：",(_,true)=>"Negated relation: ",(_,false)=>"Relation: "};
 let args=a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ");format!("{prefix}{}({args})",a.predicate)
}
