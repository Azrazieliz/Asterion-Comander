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
/// A semantic slot's address is relative to an actual structurally
/// homologous record occurrence, not a hard-coded semantic predicate name.
/// Preserve every object field and literal array position. A repeated
/// record coordinate may vary only when its typed source schema matches.
#[derive(Clone,Debug,Ord,PartialOrd,Eq,PartialEq,Serialize,Deserialize)]
enum AddressPart{Field(String),Index(usize),RecordOccurrence{schema:String}}
#[derive(Clone,Debug,Ord,PartialOrd,Eq,PartialEq,Serialize,Deserialize)]
struct RelativeAddress{parts:Vec<AddressPart>}
fn pointer_part(raw:&str)->Option<String>{
 let mut out=String::new();let mut chars=raw.chars();
 while let Some(c)=chars.next(){if c=='~'{match chars.next()?{'0'=>out.push('~'),'1'=>out.push('/'),_=>return None}}else{out.push(c);}}
 Some(out)
}
fn role_placeholder(value:&Value)->Option<usize>{
 let fields=value.as_object()?;if fields.len()!=1{return None;}usize::try_from(fields.get("$structuralRole")?.as_u64()?).ok()
}
/// Stream a typed structural schema of a record. Retain the exact
/// recursive field and array topology, role categories/types, and
/// immutable literal values (including branch/polarity discriminators) without allocating a second copy of the source graph. The source
/// graph's admitted extent, rather than a fixed role/record count, governs
/// this projection.
fn put(hash:&mut sha2::Sha256,value:&[u8]){use sha2::Digest;hash.update((value.len()as u64).to_le_bytes());hash.update(value);}
fn shape(value:&Value,slots:&[Slot],digest:&mut sha2::Sha256)->Option<bool>{
 if let Some(i)=role_placeholder(value){let slot=slots.get(i)?;put(digest,b"aligned-role");put(digest,slot.category.as_bytes());put(digest,slot.original_type.as_bytes());return Some(true);}
 match value{
  Value::Object(o)=>{put(digest,b"record");put(digest,&(o.len()as u64).to_le_bytes());let mut has_role=false;let mut fields=o.iter().collect::<Vec<_>>();fields.sort_by(|(a,_),(b,_)|a.cmp(b));for(k,v)in fields{put(digest,k.as_bytes());has_role|=shape(v,slots,digest)?;}Some(has_role)},
  Value::Array(a)=>{put(digest,b"ordered");put(digest,&(a.len()as u64).to_le_bytes());let mut has_role=false;for node in a{has_role|=shape(node,slots,digest)?;}Some(has_role)},
  Value::String(value)=>{put(digest,b"literal-string");put(digest,value.as_bytes());Some(false)},Value::Number(value)=>{put(digest,b"literal-number");put(digest,value.to_string().as_bytes());Some(false)},Value::Bool(value)=>{put(digest,b"literal-boolean");put(digest,&[u8::from(*value)]);Some(false)},Value::Null=>{put(digest,b"literal-null");Some(false)}
 }
}
fn record_schema(node:&Value,slots:&[Slot])->Option<String>{
 use sha2::Digest;let mut digest=sha2::Sha256::new();put(&mut digest,b"asterion.control.typed-semantic-record-shape/2");
 shape(node,slots,&mut digest)?.then(||format!("{:x}",digest.finalize()))
}
fn relative_address(frame:&Frame,pointer:&str)->Option<RelativeAddress>{
 let mut node=&frame.template;let mut parts=Vec::new();let mut relative=false;
 for raw in pointer.strip_prefix('/')?.split('/'){
  let field=pointer_part(raw)?;
  match node {
   Value::Object(o)=>{node=o.get(&field)?;parts.push(AddressPart::Field(field));}
   Value::Array(a)=>{
    if field.starts_with('0')&&field.len()>1{return None;}let i=field.parse::<usize>().ok()?;node=a.get(i)?;
    // An object operand by itself is not a repeated semantic record.
    // Require a genuine typed record (multiple fields, at least one
    // literal discriminator field and an aligned role somewhere within).
    // Only the enclosing record coordinate can vary. The argument index
    // within its ordered array remains exact.
    let record=node.as_object().filter(|o|o.len()>1&&o.values().any(|v|matches!(v,Value::String(_)|Value::Bool(_)|Value::Number(_))));
    if record.is_some(){
     if let Some(schema)=record_schema(node,&frame.slots){parts.push(AddressPart::RecordOccurrence{schema});relative=true;continue;}
    }
    parts.push(AddressPart::Index(i));
   }
   _=>return None
  }
 }
 if !relative||role_placeholder(node).is_none(){return None;}Some(RelativeAddress{parts})
}
#[derive(Clone,Debug,Ord,PartialOrd,Eq,PartialEq,Serialize,Deserialize)]
struct Key{context:Context,from:Role,to:Role,
 #[serde(default,skip_serializing_if="Option::is_none")]relative_address:Option<RelativeAddress>,
 #[serde(default,skip_serializing_if="is_false")]relative_path:bool}
fn is_false(value:&bool)->bool{!*value}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Pair{from:String,to:String}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Law{key:Key,first:Pair,second:Pair}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Composition{
 pub generated_frame_id:String,base_frame_id:String,laws:Vec<Law>,
 // Concrete semantic pointers selected before opening the held objective.
 // Old validated compositions have no field and reconstruct exactly.
 #[serde(default,skip_serializing_if="Vec::is_empty")]targets:Vec<String>
}
fn one_change(a:&Frame,b:&Frame)->Option<Key>{let context=Context::from(a);if context!=Context::from(b)||a.template!=b.template||a.slots.len()!=b.slots.len(){return None;}
 let mut change=None;for(x,y)in a.slots.iter().zip(&b.slots){let from=Role::from(x);let to=Role::from(y);if !from.same_semantic_role(&to){return None;}if from==to{continue;}if from.path.is_empty()||to.path.is_empty()||change.is_some(){return None;}change=Some(Key{context:context.clone(),from,to,relative_address:None,relative_path:false});}change}
fn local_path_prefix(key:&Key)->Option<Vec<Edge>>{
 if key.from.path==key.to.path{return None;}
 let shared=key.from.path.iter().zip(&key.to.path).take_while(|(a,b)|a==b).count();
 let old=&key.from.path[shared..];let new=&key.to.path[shared..];
 if old.is_empty()||new.is_empty()||old.iter().chain(new).any(|e|e.direction!="down"){return None;}
 Some(key.from.path[..shared].to_vec())
}
fn transferable_keys(a:&Frame,b:&Frame)->Vec<Key>{
 let Some(key)=one_change(a,b)else{return vec![];};let mut keys=vec![key.clone()];
 if let Some(address)=relative_address(a,&key.from.pointer).filter(|v|relative_address(b,&key.to.pointer).as_ref()==Some(v)){
  let prefix=local_path_prefix(&key);
  let mut relative=key;relative.from.pointer.clear();relative.to.pointer.clear();relative.relative_address=Some(address);keys.push(relative.clone());
  if let Some(prefix)=prefix{
   // A local dependency rewrite may transfer beneath an independently
   // observed enclosing dependency context. Its original prefix is
   // evidence, not part of the reusable local change. The law requires
   // two genuinely different donor prefixes in law_basis below.
   relative.from.path=relative.from.path[prefix.len()..].to_vec();relative.to.path=relative.to.path[prefix.len()..].to_vec();
   relative.relative_path=true;keys.push(relative);
  }
 }
 keys
}
fn matching_application(frame:&Frame,law:&Law,slot:&Slot)->Option<Vec<Edge>>{
 let mut role=Role::from(slot);
 if let Some(address)=&law.key.relative_address{
  if relative_address(frame,&slot.pointer).as_ref()!=Some(address){return None;}role.pointer.clear();
 }
 let mut rewritten=Vec::new();
 if law.key.relative_path{
  if law.key.relative_address.is_none()||law.key.from.path.is_empty()||law.key.to.path.is_empty()||!role.path.ends_with(&law.key.from.path){return None;}
  let prefix=&role.path[..role.path.len()-law.key.from.path.len()];
  // Whole enclosing structure is retained; only exact local suffix changes.
  rewritten.extend(prefix.iter().cloned());role.path=law.key.from.path.clone();
 }
 if role!=law.key.from{return None;}
 rewritten.extend(law.key.to.path.iter().cloned());Some(rewritten)
}
fn matching_targets(frame:&Frame,law:&Law)->Vec<String>{
 if Context::from(frame)!=law.key.context{return vec![];}
 frame.slots.iter().filter(|slot|matching_application(frame,law,slot).is_some()).map(|slot|slot.pointer.clone()).collect()
}
fn exact_frame_id(f:&Frame)->Result<String>{pin(&json!({"template":f.template,"slots":f.slots,"rootPos":f.root_pos,"rootMood":f.root_mood,"question":f.question,"interrogative":f.interrogative,"polarity":f.polarity,"functionalWitnesses":f.functional_witnesses}))}
fn witness_sets(a:&Witness,b:&Witness)->(BTreeSet<String>,BTreeSet<String>){(BTreeSet::from([a.source.clone(),a.confirmation.clone(),b.source.clone(),b.confirmation.clone()]),BTreeSet::from([a.content.clone(),b.content.clone()]))}
fn disjoint(a:&Witness,b:&Witness)->bool{let(s,p)=witness_sets(a,b);s.len()==4&&p.len()==2}
fn by_id<'a>(frames:&BTreeMap<&str,&'a Frame>,id:&str)->Result<&'a Frame>{frames.get(id).copied().ok_or_else(||"E_INTEGRITY: original semantic frame unavailable".into())}
fn obs<'a>(rows:&BTreeMap<&str,&'a Witness>,id:&str)->Result<&'a Witness>{rows.get(id).copied().ok_or_else(||"E_INTEGRITY: authentic semantic construction witness unavailable".into())}
type LawEvidence=(String,BTreeSet<String>,BTreeSet<String>,Option<Vec<Edge>>);
fn pair_basis(pair:&Pair,key:&Key,frames:&BTreeMap<&str,&Frame>,rows:&BTreeMap<&str,&Witness>)->Result<LawEvidence>{
 let a=obs(rows,&pair.from)?;let b=obs(rows,&pair.to)?;let x=by_id(frames,&a.frame)?;let y=by_id(frames,&b.frame)?;
 if a.family!=b.family||!disjoint(a,b)||!a.valid(x)?||!b.valid(y)?||!transferable_keys(x,y).contains(key){return Err("E_INTEGRITY: source-disjoint semantic role rewrite does not reconstruct".into());}
 let prefix=if key.relative_path{Some(local_path_prefix(&one_change(x,y).ok_or("E_INTEGRITY: missing local original role rewrite")?).ok_or("E_INTEGRITY: missing local dependency prefix")?)}else{None};
 let(s,p)=witness_sets(a,b);Ok((a.family.clone(),s,p,prefix))
}
fn law_basis(law:&Law,frames:&BTreeMap<&str,&Frame>,rows:&BTreeMap<&str,&Witness>)->Result<(BTreeSet<String>,BTreeSet<String>,BTreeSet<String>)>{
 let(a,mut s,mut p,first_prefix)=pair_basis(&law.first,&law.key,frames,rows)?;let(b,t,q,second_prefix)=pair_basis(&law.second,&law.key,frames,rows)?;
 if a==b||!s.is_disjoint(&t)||!p.is_disjoint(&q){return Err("E_SCOPE: semantic role rewrite needs two independent original graph families".into());}
 if law.key.relative_path&&(first_prefix.is_none()||first_prefix==second_prefix){return Err("E_SCOPE: local semantic syntax rewrite requires distinct original enclosing dependency contexts".into());}
 s.extend(t);p.extend(q);Ok((BTreeSet::from([a,b]),s,p))
}
fn make(base:&Frame,laws:&[Law],targets:&[String],frames:&BTreeMap<&str,&Frame>,rows:&BTreeMap<&str,&Witness>)->Result<Option<Frame>>{
 if laws.is_empty()||!targets.is_empty()&&targets.len()!=laws.len(){return Ok(None);}
 let mut f=base.clone();let kind=family(base)?;let mut changed=BTreeSet::new();let mut support=BTreeSet::new();let mut pins=BTreeSet::new();let mut applied_laws=BTreeSet::new();
 for(i,law)in laws.iter().enumerate(){
  let(families,roots,content)=law_basis(law,frames,rows)?;let target=if targets.is_empty(){if law.key.relative_address.is_some(){return Ok(None);}&law.key.from.pointer}else{&targets[i]};
  if families.contains(&kind)||Context::from(base)!=law.key.context||!changed.insert(target.clone())||!matching_targets(base,law).contains(target){return Ok(None);}
  let law_id=pin(&serde_json::to_value(law).map_err(|e|e.to_string())?)?;
  // The same independently witnessed law can be applied to multiple actual
  // homologous record occurrences. Count its source support once. Distinct
  // rewrite laws still require disjoint original donor evidence.
  if applied_laws.insert(law_id){
   if !support.is_disjoint(&roots)||!pins.is_disjoint(&content){return Ok(None);}
   support.extend(roots);pins.extend(content);
   for pair in [&law.first,&law.second]{for id in [&pair.from,&pair.to]{let witness=obs(rows,id)?;f.source_roots.extend([witness.source.clone(),witness.confirmation.clone()]);f.source_works.insert(witness.confirmation.clone());}}
  }else if law.key.relative_address.is_none(){return Ok(None);}
  let Some(original)=base.slots.iter().find(|s|&s.pointer==target)else{return Ok(None);};
  let Some(rewritten)=matching_application(base,law,original)else{return Ok(None);};
  let Some(slot)=f.slots.iter_mut().find(|s|&s.pointer==target)else{return Ok(None);};
  slot.path=rewritten;slot.position=law.key.to.position;slot.observed_pos=law.key.to.observed_pos.clone();
 }
 // Distinct non-root roles cannot be collapsed onto the same source node
 // path. Preserve the observed semantic graph and every untouched operand.
 if f.slots.iter().filter(|s|!s.path.is_empty()).map(|s|&s.path).collect::<BTreeSet<_>>().len()!=f.slots.iter().filter(|s|!s.path.is_empty()).count(){return Ok(None);}
 f.id=exact_frame_id(&f)?;Ok(Some(f))
}
fn index<'a>(bank:&'a Bank)->(BTreeMap<&'a str,&'a Frame>,BTreeMap<&'a str,&'a Witness>){(bank.frames.iter().map(|f|(f.id.as_str(),f)).collect(),bank.role_witnesses.iter().map(|w|(w.id.as_str(),w)).collect())}
pub(super) fn validate(bank:&Bank)->Result<()> {let(frames,rows)=index(bank);if frames.len()!=bank.frames.len()||rows.len()!=bank.role_witnesses.len(){return Err("E_INTEGRITY: duplicate semantic composition identity".into());}
 for w in rows.values(){if !w.valid(by_id(&frames,&w.frame)?)?{return Err("E_INTEGRITY: semantic composition original witness changed".into());}}
 let mut generated=BTreeSet::new();for proof in &bank.role_compositions{if !generated.insert(&proof.generated_frame_id)||proof.base_frame_id==proof.generated_frame_id{return Err("E_INTEGRITY: duplicate or cyclic semantic composition".into());}let base=by_id(&frames,&proof.base_frame_id)?;let actual=by_id(&frames,&proof.generated_frame_id)?;let rebuilt=make(base,&proof.laws,&proof.targets,&frames,&rows)?.ok_or("E_INTEGRITY: originally composed semantic frame is no longer reconstructible")?;if actual.id!=rebuilt.id||exact_frame_id(actual)?!=actual.id||!rebuilt.source_roots.is_subset(&actual.source_roots)||!rebuilt.source_works.is_subset(&actual.source_works){return Err("E_INTEGRITY: exact composed semantic role frame or provenance changed".into());}}
 Ok(())}
/// Construct one best supported new frame solely from original fitting
/// witnesses. Distinct seed choices permit multi-role composition without
/// enumerating every combinatorial combination. An incomplete heuristic is
/// not claimed to be an exhaustive structural proof.
#[derive(Clone)]
struct SupportedLaw{law:Law,families:BTreeSet<String>,roots:BTreeSet<String>,pins:BTreeSet<String>}
struct Application{law:usize,slot:usize,pointer:String,path:Vec<Edge>}
struct FrameCandidate{frame:Frame,chosen:Vec<usize>,changed:BTreeSet<usize>,laws:BTreeSet<usize>,roots:BTreeSet<String>,pins:BTreeSet<String>}
impl FrameCandidate{
 fn new(base:&Frame)->Self{Self{frame:base.clone(),chosen:vec![],changed:BTreeSet::new(),laws:BTreeSet::new(),roots:BTreeSet::new(),pins:BTreeSet::new()}}
 fn admit(&mut self,app_index:usize,apps:&[Application],laws:&[SupportedLaw])->bool{
  let app=&apps[app_index];let law=&laws[app.law];let repeat=self.laws.contains(&app.law);
  if self.changed.contains(&app.slot)||repeat&&law.law.key.relative_address.is_none()||!repeat&&(!self.roots.is_disjoint(&law.roots)||!self.pins.is_disjoint(&law.pins)){return false;}
  // Old validation is invariant: two distinct non-root roles cannot
  // collapse to the same source node path. Reconstruct the changed
  // path just once and reject before changing any other operand.
  let mut paths=BTreeSet::new();if self.frame.slots.iter().enumerate().any(|(i,slot)|{let path=if i==app.slot{&app.path}else{&slot.path};!path.is_empty()&&!paths.insert(path)}){return false;}drop(paths);
  let slot=&mut self.frame.slots[app.slot];slot.path=app.path.clone();slot.position=law.law.key.to.position;slot.observed_pos=law.law.key.to.observed_pos.clone();
  self.changed.insert(app.slot);self.chosen.push(app_index);
  if self.laws.insert(app.law){self.roots.extend(law.roots.iter().cloned());self.pins.extend(law.pins.iter().cloned());}
  true
 }
}
/// Index actual one-slot structural neighbors before comparing original
/// witnesses. Duplicate confirmed originals of one frame do not cause
/// repeated parsing or shape projection for every donor pair.
fn neighbor_keys(frame:&Frame)->Result<Vec<String>>{
 let context=Context::from(frame);let roles=frame.slots.iter().map(Role::from).collect::<Vec<_>>();let mut out=Vec::new();
 for(i,role)in roles.iter().enumerate(){if role.path.is_empty(){continue;}
  let untouched=roles.iter().enumerate().filter(|(j,_)|*j!=i).map(|(_,r)|r).collect::<Vec<_>>();
  out.push(pin(&json!([context,role.pointer,role.category,role.value_type,untouched]))?);
 }
 Ok(out)
}
pub(super) fn propose(bank:&Bank,memory:u64,c:&AtomicBool)->Result<Option<(Frame,Composition)>>{
 let(frames,rows)=index(bank);let mut by_family=BTreeMap::<String,BTreeMap<String,Vec<&Witness>>>::new();
 for w in rows.values(){cancelled(c)?;if !w.valid(by_id(&frames,&w.frame)?)?{return Err("E_INTEGRITY: original semantic role witness changed before composition".into());}by_family.entry(w.family.clone()).or_default().entry(w.frame.clone()).or_default().push(w);}
 let mut pairs=BTreeMap::<Key,Vec<Pair>>::new();let mut resident=0u64;
 for group in by_family.into_values(){
  let mut neighbors=BTreeMap::<String,Vec<&str>>::new();let mut index_bytes=0u64;
  for id in group.keys(){cancelled(c)?;let frame=by_id(&frames,id)?;for key in neighbor_keys(frame)?{
   index_bytes=index_bytes.saturating_add((key.len()as u64).saturating_mul(4).saturating_add(128));
   if index_bytes>memory/8{return Err("E_RESOURCE: semantic structural neighbor index".into());}neighbors.entry(key).or_default().push(id);
  }}
  for mut adjacent in neighbors.into_values(){adjacent.sort_unstable();adjacent.dedup();for(i,a_id)in adjacent.iter().enumerate(){for b_id in adjacent.iter().skip(i+1){cancelled(c)?;
   let x=by_id(&frames,a_id)?;let y=by_id(&frames,b_id)?;
   for(a_id,b_id,x,y)in [(a_id,b_id,x,y),(b_id,a_id,y,x)]{
    let keys=transferable_keys(x,y);if keys.is_empty(){continue;}
    let a_rows=group.get(*a_id).ok_or("E_INTEGRITY: original source neighbor frame missing")?;let b_rows=group.get(*b_id).ok_or("E_INTEGRITY: original source neighbor frame missing")?;
    for a in a_rows{for b in b_rows{cancelled(c)?;if !disjoint(a,b){continue;}
     for key in &keys{let pair=Pair{from:a.id.clone(),to:b.id.clone()};resident=resident.saturating_add((serde_json::to_vec(&json!([key,pair])).map_err(|e|e.to_string())?.len()as u64)*4+128);
      if resident.saturating_add(index_bytes)>memory/4{return Err("E_RESOURCE: semantic structural rewrite acquisition frontier".into());}pairs.entry(key.clone()).or_default().push(pair);
     }
    }}
   }
  }}}
 }
 let mut laws=vec![];
 for(key,donors)in pairs{
  let mut witnessed=Vec::new();let mut pair_bytes=0u64;let mut witness_bytes=0u64;
  // Actual donor evidence is checked once per original pair, not for each
  // cross-family combination. Retire this temporary inventory after its
  // laws are constructed rather than permanently charging discarded rows.
  for pair in donors{cancelled(c)?;pair_bytes=pair_bytes.saturating_add((serde_json::to_vec(&json!([key,pair])).map_err(|e|e.to_string())?.len()as u64)*4+128);
   if let Ok((family,roots,pins,prefix))=pair_basis(&pair,&key,&frames,&rows){
    witness_bytes=witness_bytes.saturating_add((family.len()as u64+64).saturating_mul(2)).saturating_add(roots.iter().chain(&pins).map(|p|p.len()as u64+64).sum::<u64>().saturating_mul(2)).saturating_add(prefix.as_ref().map_or(0,|p|p.len()as u64*192));
    if resident.saturating_add(witness_bytes)>memory/3{return Err("E_RESOURCE: semantic original role law witness inventory".into());}
    witnessed.push((pair,family,roots,pins,prefix));
   }
  }
  for(i,a)in witnessed.iter().enumerate(){for b in witnessed.iter().skip(i+1){cancelled(c)?;
   if a.1==b.1||!a.2.is_disjoint(&b.2)||!a.3.is_disjoint(&b.3)||key.relative_path&&(a.4.is_none()||a.4==b.4){continue;}
   let families=BTreeSet::from([a.1.clone(),b.1.clone()]);let roots=a.2.union(&b.2).cloned().collect::<BTreeSet<_>>();let pins=a.3.union(&b.3).cloned().collect::<BTreeSet<_>>();
   let law=Law{key:key.clone(),first:a.0.clone(),second:b.0.clone()};
   let support_bytes=(families.iter().chain(&roots).chain(&pins).map(|v|v.len()as u64+64).sum::<u64>()).saturating_mul(2);
   resident=resident.saturating_add((serde_json::to_vec(&law).map_err(|e|e.to_string())?.len()as u64)*4+128).saturating_add(support_bytes);
   if resident.saturating_add(witness_bytes)>memory/3{return Err("E_RESOURCE: independent semantic role law inventory".into());}
   laws.push(SupportedLaw{law,families,roots,pins});
  }}
  resident=resident.saturating_sub(pair_bytes);
 }
 let mut best:Option<(usize,usize,String,Frame,Composition)>=None;
 let generated=bank.role_compositions.iter().map(|x|x.generated_frame_id.as_str()).collect::<BTreeSet<_>>();
 for base in &bank.frames{cancelled(c)?;if generated.contains(base.id.as_str()){continue;}
  let kind=family(base)?;let context=Context::from(base);let mut applications=Vec::new();let mut app_bytes=0u64;
  for(index,support)in laws.iter().enumerate(){cancelled(c)?;if support.families.contains(&kind)||support.law.key.context!=context{continue;}
   for(slot,role)in base.slots.iter().enumerate(){if let Some(path)=matching_application(base,&support.law,role){
    app_bytes=app_bytes.saturating_add((role.pointer.len()as u64).saturating_mul(4)).saturating_add((path.len()as u64).saturating_mul(192)).saturating_add(128);
    if resident.saturating_add(app_bytes)>memory/2{return Err("E_RESOURCE: semantic role application frontier".into());}applications.push(Application{law:index,slot,pointer:role.pointer.clone(),path});
   }}
  }
  // One fit-frozen competitor as before, but evaluate source-proven role
  // applications incrementally. Every law's independent donor receipt is
  // verified once; a candidate's unchanged operands are not repeatedly
  // reconstructed for each unsuccessful extension.
  for seed in 0..applications.len(){cancelled(c)?;let mut candidate=FrameCandidate::new(base);if !candidate.admit(seed,&applications,&laws){continue;}
   for next in 0..applications.len(){cancelled(c)?;if next!=seed{candidate.admit(next,&applications,&laws);}}
   candidate.frame.id=exact_frame_id(&candidate.frame)?;if frames.contains_key(candidate.frame.id.as_str()){continue;}
   let count=candidate.chosen.len();let laws_count=candidate.laws.iter().map(|&i|&laws[i].law.key).collect::<BTreeSet<_>>().len();
   let proof=Composition{generated_frame_id:candidate.frame.id.clone(),base_frame_id:base.id.clone(),laws:candidate.chosen.iter().map(|&i|laws[applications[i].law].law.clone()).collect(),targets:candidate.chosen.iter().map(|&i|applications[i].pointer.clone()).collect()};
   let key=pin(&serde_json::to_value(&proof).map_err(|e|e.to_string())?)?;
   if best.as_ref().is_none_or(|(n,k,p,_,_)|laws_count>*n||laws_count==*n&&(count>*k||count==*k&&key<*p)){
    // Reconstruct from the actual original independent evidence before
    // freezing. This also supplies complete source roots for the proposed
    // frame; the incremental search cannot manufacture provenance.
    if let Some(rebuilt)=make(base,&proof.laws,&proof.targets,&frames,&rows)?{
     if rebuilt.id!=candidate.frame.id{return Err("E_INTEGRITY: incremental semantic role composition differs from source reconstruction".into());}
     best=Some((laws_count,count,key,rebuilt,proof));
    }
   }
  }
 }
 Ok(best.map(|(_,_,_,frame,proof)|(frame,proof)))
}
