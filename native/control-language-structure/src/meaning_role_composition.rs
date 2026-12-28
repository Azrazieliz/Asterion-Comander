//! Derive independent, typed dependency-role rewrite laws across genuinely
//! different authored semantic graph families. A law changes a single
//! source-relative syntactic role, never its semantic pointer, value type,
//! predicate, polarity, functional context or surrounding roles. Combine
//! compatible laws into a new exact semantic frame on a previously unseen
//! graph family. One deterministic fit-selected composition enters the
//! independent whole-meaning comparison; no held outcomes select rewrites.
use super::{Bank,Edge,Frame,Slot};
use super::super::{Result,hash,cancelled};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
fn pin(v:&Value)->Result<String>{Ok(hash(&serde_json::to_vec(v).map_err(|e|e.to_string())?))}
fn family(f:&Frame)->Result<String>{pin(&f.template)}
fn hex(v:&str)->bool{v.len()==64&&v.bytes().all(|c|c.is_ascii_hexdigit())}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(super) struct Witness{pub id:String,pub frame:String,pub source:String,pub confirmation:String,pub content:String,pub family:String}
impl Witness{
 fn body(&self)->Value{json!([self.frame,self.source,self.confirmation,self.content,self.family])}
 fn valid(&self,f:&Frame)->Result<bool>{Ok(self.frame==f.id&&self.source!=self.confirmation&&hex(&self.content)&&self.family==family(f)?&&self.id==pin(&self.body())?&&f.source_roots.contains(&self.source)&&f.source_roots.contains(&self.confirmation)&&f.source_works.contains(&self.confirmation))}
}
pub(super) fn witness(frame:&Frame,row:&Value)->Result<Witness>{let mut w=Witness{id:String::new(),frame:frame.id.clone(),source:row["originalSource"].as_str().ok_or("E_SCOPE: original semantic source")?.into(),confirmation:row["confirmationSource"].as_str().ok_or("E_SCOPE: original semantic authority")?.into(),content:row["originalSha256"].as_str().ok_or("E_INTEGRITY: original semantic content pin")?.into(),family:family(frame)?};w.id=pin(&w.body())?;if !w.valid(frame)?{return Err("E_INTEGRITY: original independently authored semantic role witness".into());}Ok(w)}
#[derive(Clone,Debug,Ord,PartialOrd,Eq,PartialEq,Serialize,Deserialize)]struct Context{root_pos:String,root_mood:String,question:bool,interrogative:bool,polarity:bool,functional:BTreeSet<(String,String)>}
impl Context{fn from(f:&Frame)->Self{Self{root_pos:f.root_pos.clone(),root_mood:f.root_mood.clone(),question:f.question,interrogative:f.interrogative,polarity:f.polarity,functional:f.functional_witnesses.clone()}}}
#[derive(Clone,Debug,Ord,PartialOrd,Eq,PartialEq,Serialize,Deserialize)]struct Role{pointer:String,category:String,value_type:String,path:Vec<Edge>,position:i8,observed_pos:String}
impl Role{fn from(s:&Slot)->Self{Self{pointer:s.pointer.clone(),category:s.category.clone(),value_type:s.original_type.clone(),path:s.path.clone(),position:s.position,observed_pos:s.observed_pos.clone()}}fn same_semantic_role(&self,b:&Self)->bool{self.pointer==b.pointer&&self.category==b.category&&self.value_type==b.value_type}}
#[derive(Clone,Debug,Ord,PartialOrd,Eq,PartialEq,Serialize,Deserialize)]struct Key{context:Context,from:Role,to:Role}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Pair{from:String,to:String}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Law{key:Key,first:Pair,second:Pair}
#[derive(Clone,Debug,Serialize,Deserialize)]pub(super) struct Composition{pub generated_frame_id:String,base_frame_id:String,laws:Vec<Law>}
fn one_change(a:&Frame,b:&Frame)->Option<Key>{let context=Context::from(a);if context!=Context::from(b)||a.template!=b.template||a.slots.len()!=b.slots.len(){return None;}
 let mut change=None;for(x,y)in a.slots.iter().zip(&b.slots){let from=Role::from(x);let to=Role::from(y);if !from.same_semantic_role(&to){return None;}if from==to{continue;}if from.path.is_empty()||to.path.is_empty()||change.is_some(){return None;}change=Some(Key{context:context.clone(),from,to});}change}
fn exact_frame_id(f:&Frame)->Result<String>{pin(&json!({"template":f.template,"slots":f.slots,"rootPos":f.root_pos,"rootMood":f.root_mood,"question":f.question,"interrogative":f.interrogative,"polarity":f.polarity,"functionalWitnesses":f.functional_witnesses}))}
fn witness_sets(a:&Witness,b:&Witness)->(BTreeSet<String>,BTreeSet<String>){(BTreeSet::from([a.source.clone(),a.confirmation.clone(),b.source.clone(),b.confirmation.clone()]),BTreeSet::from([a.content.clone(),b.content.clone()]))}
fn disjoint(a:&Witness,b:&Witness)->bool{let(s,p)=witness_sets(a,b);s.len()==4&&p.len()==2}
fn by_id<'a>(frames:&BTreeMap<&str,&'a Frame>,id:&str)->Result<&'a Frame>{frames.get(id).copied().ok_or_else(||"E_INTEGRITY: original semantic frame unavailable".into())}
fn obs<'a>(rows:&BTreeMap<&str,&'a Witness>,id:&str)->Result<&'a Witness>{rows.get(id).copied().ok_or_else(||"E_INTEGRITY: authentic semantic construction witness unavailable".into())}
fn pair_basis(pair:&Pair,key:&Key,frames:&BTreeMap<&str,&Frame>,rows:&BTreeMap<&str,&Witness>)->Result<(String,BTreeSet<String>,BTreeSet<String>)>{let a=obs(rows,&pair.from)?;let b=obs(rows,&pair.to)?;let x=by_id(frames,&a.frame)?;let y=by_id(frames,&b.frame)?;
 if a.family!=b.family||!disjoint(a,b)||!a.valid(x)?||!b.valid(y)?||one_change(x,y).as_ref()!=Some(key){return Err("E_INTEGRITY: source-disjoint semantic role rewrite does not reconstruct".into());}let(s,p)=witness_sets(a,b);Ok((a.family.clone(),s,p))}
fn law_basis(law:&Law,frames:&BTreeMap<&str,&Frame>,rows:&BTreeMap<&str,&Witness>)->Result<(BTreeSet<String>,BTreeSet<String>,BTreeSet<String>)>{let(a,mut s,mut p)=pair_basis(&law.first,&law.key,frames,rows)?;let(b,t,q)=pair_basis(&law.second,&law.key,frames,rows)?;
 if a==b||!s.is_disjoint(&t)||!p.is_disjoint(&q){return Err("E_SCOPE: semantic role rewrite needs two independent original graph families".into());}s.extend(t);p.extend(q);Ok((BTreeSet::from([a,b]),s,p))}
fn make(base:&Frame,laws:&[Law],frames:&BTreeMap<&str,&Frame>,rows:&BTreeMap<&str,&Witness>)->Result<Option<Frame>>{if laws.is_empty(){return Ok(None);}let mut f=base.clone();let kind=family(base)?;let mut changed=BTreeSet::new();let mut support=BTreeSet::new();let mut pins=BTreeSet::new();
 for law in laws{let(families,roots,content)=law_basis(law,frames,rows)?;if families.contains(&kind)||Context::from(base)!=law.key.context||!support.is_disjoint(&roots)||!pins.is_disjoint(&content)||!changed.insert(law.key.from.pointer.clone()){return Ok(None);}let Some(slot)=f.slots.iter_mut().find(|s|Role::from(s)==law.key.from)else{return Ok(None);};slot.path=law.key.to.path.clone();slot.position=law.key.to.position;slot.observed_pos=law.key.to.observed_pos.clone();support.extend(roots);pins.extend(content);
  for pair in [&law.first,&law.second]{for id in [&pair.from,&pair.to]{let witness=obs(rows,id)?;f.source_roots.extend([witness.source.clone(),witness.confirmation.clone()]);f.source_works.insert(witness.confirmation.clone());}}
 }
 // Distinct non-root roles cannot be collapsed onto the same source node
 // path. Preserve the observed semantic graph and every untouched operand.
 if f.slots.iter().filter(|s|!s.path.is_empty()).map(|s|&s.path).collect::<BTreeSet<_>>().len()!=f.slots.iter().filter(|s|!s.path.is_empty()).count(){return Ok(None);}
 f.id=exact_frame_id(&f)?;Ok(Some(f))}
fn index<'a>(bank:&'a Bank)->(BTreeMap<&'a str,&'a Frame>,BTreeMap<&'a str,&'a Witness>){(bank.frames.iter().map(|f|(f.id.as_str(),f)).collect(),bank.role_witnesses.iter().map(|w|(w.id.as_str(),w)).collect())}
pub(super) fn validate(bank:&Bank)->Result<()> {let(frames,rows)=index(bank);if frames.len()!=bank.frames.len()||rows.len()!=bank.role_witnesses.len(){return Err("E_INTEGRITY: duplicate semantic composition identity".into());}
 for w in rows.values(){if !w.valid(by_id(&frames,&w.frame)?)?{return Err("E_INTEGRITY: semantic composition original witness changed".into());}}
 let mut generated=BTreeSet::new();for proof in &bank.role_compositions{if !generated.insert(&proof.generated_frame_id)||proof.base_frame_id==proof.generated_frame_id{return Err("E_INTEGRITY: duplicate or cyclic semantic composition".into());}let base=by_id(&frames,&proof.base_frame_id)?;let actual=by_id(&frames,&proof.generated_frame_id)?;let rebuilt=make(base,&proof.laws,&frames,&rows)?.ok_or("E_INTEGRITY: originally composed semantic frame is no longer reconstructible")?;if actual.id!=rebuilt.id||exact_frame_id(actual)?!=actual.id||!rebuilt.source_roots.is_subset(&actual.source_roots)||!rebuilt.source_works.is_subset(&actual.source_works){return Err("E_INTEGRITY: exact composed semantic role frame or provenance changed".into());}}
 Ok(())}
/// Construct one best supported new frame solely from original fitting
/// witnesses. Distinct seed choices permit multi-role composition without
/// enumerating every combinatorial combination. An incomplete heuristic is
/// not claimed to be an exhaustive structural proof.
pub(super) fn propose(bank:&Bank,memory:u64,c:&AtomicBool)->Result<Option<(Frame,Composition)>>{let(frames,rows)=index(bank);let mut by_family=BTreeMap::<String,Vec<&Witness>>::new();for w in rows.values(){cancelled(c)?;if !w.valid(by_id(&frames,&w.frame)?)?{return Err("E_INTEGRITY: original semantic role witness changed before composition".into());}by_family.entry(w.family.clone()).or_default().push(w);}
 let mut pairs=BTreeMap::<Key,Vec<Pair>>::new();let mut resident=0u64;for group in by_family.into_values(){for(i,a)in group.iter().enumerate(){for b in group.iter().skip(i+1){cancelled(c)?;if a.frame==b.frame||!disjoint(a,b){continue;}let x=by_id(&frames,&a.frame)?;let y=by_id(&frames,&b.frame)?;for (a,b,x,y) in [(a,b,x,y),(b,a,y,x)]{let Some(key)=one_change(x,y)else{continue;};let pair=Pair{from:a.id.clone(),to:b.id.clone()};resident=resident.saturating_add((serde_json::to_vec(&json!([key,pair])).map_err(|e|e.to_string())?.len()as u64)*4+128);if resident>memory/4{return Err("E_RESOURCE: semantic structural rewrite acquisition frontier".into());}pairs.entry(key).or_default().push(pair);}}}}
 let mut laws=vec![];for (key,donors)in pairs{for(i,a)in donors.iter().enumerate(){for b in donors.iter().skip(i+1){cancelled(c)?;let law=Law{key:key.clone(),first:a.clone(),second:b.clone()};if law_basis(&law,&frames,&rows).is_ok(){resident=resident.saturating_add((serde_json::to_vec(&law).map_err(|e|e.to_string())?.len()as u64)*4+128);if resident>memory/3{return Err("E_RESOURCE: independent semantic role law inventory".into());}laws.push(law);}}}}
 let mut best:Option<(usize,String,Frame,Composition)>=None;let generated=bank.role_compositions.iter().map(|x|x.generated_frame_id.as_str()).collect::<BTreeSet<_>>();
 for base in &bank.frames{cancelled(c)?;if generated.contains(base.id.as_str()){continue;}let viable=laws.iter().filter(|law|Context::from(base)==law.key.context&&base.slots.iter().any(|s|Role::from(s)==law.key.from)).collect::<Vec<_>>();for(seed_at,seed)in viable.iter().enumerate(){cancelled(c)?;let mut chosen=vec![(**seed).clone()];let Some(mut frame)=make(base,&chosen,&frames,&rows)?else{continue;};
  for (i,next)in viable.iter().enumerate(){cancelled(c)?;if i==seed_at{continue;}let mut more=chosen.clone();more.push((**next).clone());if let Some(composed)=make(base,&more,&frames,&rows)?{chosen=more;frame=composed;}}
  if frames.contains_key(frame.id.as_str()){continue;}let count=chosen.len();let proof=Composition{generated_frame_id:frame.id.clone(),base_frame_id:base.id.clone(),laws:chosen};let key=pin(&serde_json::to_value(&proof).map_err(|e|e.to_string())?)?;
  if best.as_ref().is_none_or(|(n,k,_,_)|count>*n||count==*n&&key<*k){best=Some((count,key,frame,proof));}
 }}Ok(best.map(|(_,_,frame,proof)|(frame,proof)))
}
