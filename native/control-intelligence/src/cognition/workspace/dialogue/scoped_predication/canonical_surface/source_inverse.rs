//! Renewable immutable original-fit inverse morphology index. The index
//! contains only actually observed source corpus lexical forms, never an
//! owner utterance, generated reply or conversational entity. A complete
//! prior lexical lookup can be reused exactly; a partial global index
//! contributes its entire exact prefix and leaves the remaining source
//! rows to the request-local preparation cursor.
use super::*;
use std::sync::{Arc,Mutex,OnceLock};

#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct Key{language:String,structure:String,semantic:Option<String>,surface:String}
#[derive(Clone)]
struct Record{surface:Arc<str>,count:u64,semantic:bool}
#[derive(Default)]
struct Index{stage:u8,last:Option<String>,rows:BTreeMap<String,Vec<Record>>,bytes:u64,age:u64}
struct Complete{rows:Vec<Record>,bytes:u64,age:u64}
#[derive(Default)]
struct Cache{age:u64,indices:BTreeMap<Key,Index>,complete:BTreeMap<(Key,String),Complete>,bytes:u64}
static CACHE:OnceLock<Mutex<Cache>>=OnceLock::new();
struct OriginalRow{surface:String,forms:Vec<(String,u64)>,semantic:bool}
pub(super) struct Bootstrap{pub found:BTreeMap<String,Vec<Form>>,pub pending:BTreeSet<String>,pub stage:String,pub last:Option<String>,pub work:u64,pub indexed_prefix_used:bool,pub completed_lemmas_reused:usize}
fn key(model:&control_language_structure::StructureModel,inventory:&Value)->Key{Key{language:model.language.clone(),structure:model.revision.clone(),semantic:model.semantic.as_ref().map(|m|m.revision.clone()),surface:inventory["revision"].as_str().unwrap_or("").into()}}
fn fallback(wanted:&BTreeSet<String>)->Bootstrap{Bootstrap{found:BTreeMap::new(),pending:wanted.clone(),stage:"semantic".into(),last:None,work:0,indexed_prefix_used:false,completed_lemmas_reused:0}}
fn form(k:&Key,lemma:&str,row:&Record)->Form{Form{surface:row.surface.to_string(),evidence:if row.semantic{json!({"actualOriginalSourceLemma":lemma,"actualOriginalAttestedLexicalSurfaceCount":row.count,"actualSourceSemanticRevision":k.semantic,"actualImmutableSourceInverseIndexWitness":true})}else{json!({"actualOriginalSourceLemma":lemma,"actualOriginalFiniteMorphologySurface":row.surface.as_ref(),"actualSourceMorphologyInventoryRevision":k.surface,"actualImmutableSourceInverseIndexWitness":true})}}}
fn convert(k:&Key,lemma:&str,rows:&[Record])->Vec<Form>{rows.iter().map(|r|form(k,lemma,r)).collect()}
fn budget(memory:u64)->u64{memory/12}
fn touch(c:&mut Cache)->u64{c.age=c.age.saturating_add(1);c.age}
fn trim(c:&mut Cache,limit:u64,keep:Option<&Key>){
 while c.bytes>limit{
  let complete=c.complete.iter().filter(|((k,_),_)|keep.is_none_or(|v|v!=k)).min_by_key(|(_,r)|r.age).map(|(k,r)|(k.clone(),r.age));
  let index=c.indices.iter().filter(|(k,_)|keep.is_none_or(|v|v!=*k)).min_by_key(|(_,r)|r.age).map(|(k,r)|(k.clone(),r.age));
  match(complete,index){(None,None)=>break,(Some((k,a)),Some((j,b)))if a<=b=>{let _=j;if let Some(v)=c.complete.remove(&k){c.bytes=c.bytes.saturating_sub(v.bytes);}},(Some((k,_)),None)=>{if let Some(v)=c.complete.remove(&k){c.bytes=c.bytes.saturating_sub(v.bytes);}},(_,Some((k,_)))=>{if let Some(v)=c.indices.remove(&k){c.bytes=c.bytes.saturating_sub(v.bytes);}}}
 }
}
fn next_row(index:&mut Index,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>)->Option<OriginalRow>{
 loop{match index.stage{
  0=>{let Some(space)=&model.semantic else{index.stage=1;index.last=None;continue;};let row=match &index.last{Some(last)=>space.forms.range::<String,_>((Excluded(last.clone()),Unbounded)).next(),None=>space.forms.iter().next()};if let Some((surface,lemmas))=row{return Some(OriginalRow{surface:surface.clone(),forms:lemmas.iter().map(|(l,n)|(l.clone(),u64::from(*n))).collect(),semantic:true});}index.stage=1;index.last=None;},
  1=>{let Some(pack)=pack else{index.stage=2;index.last=None;continue;};let row=match &index.last{Some(last)=>pack.finite_source_lemmas.range::<String,_>((Excluded(last.clone()),Unbounded)).next(),None=>pack.finite_source_lemmas.iter().next()};if let Some((surface,lemmas))=row{return Some(OriginalRow{surface:surface.clone(),forms:lemmas.iter().map(|l|(l.clone(),1)).collect(),semantic:false});}index.stage=2;index.last=None;},
  _=>return None
 }}
}
pub(super) fn bootstrap(model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,inventory:&Value,wanted:&BTreeSet<String>,grant:&Value,cancel:&AtomicBool)->Result<Bootstrap,String>{
 if wanted.is_empty(){let mut initial=fallback(wanted);initial.stage="complete".into();return Ok(initial);}
 let k=key(model,inventory);if k.surface.is_empty(){return Ok(fallback(wanted));}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let limit=budget(memory);let Ok(mut cache)=CACHE.get_or_init(||Mutex::new(Cache::default())).lock()else{return Ok(fallback(wanted));};
 trim(&mut cache,limit,None);let age=touch(&mut cache);let mut result=fallback(wanted);
 for lemma in wanted{if let Some(row)=cache.complete.get_mut(&(k.clone(),lemma.clone())){row.age=age;result.found.insert(lemma.clone(),convert(&k,lemma,&row.rows));result.pending.remove(lemma);result.completed_lemmas_reused+=1;}}
 if result.pending.is_empty(){result.stage="complete".into();return Ok(result);}
 let mut index=if let Some(v)=cache.indices.remove(&k){cache.bytes=cache.bytes.saturating_sub(v.bytes);v}else{Index{bytes:512,age,..Index::default()}};index.age=age;
 // Reserve an actual fraction for source-only index construction; the
 // same grant still advances the requested morphology/generation. The
 // source index continues from its exact immutable cursor next request.
 let work=grant["work"].as_u64().unwrap_or(0)/4;let available=limit.saturating_sub(cache.bytes);
 while result.work<work&&!cancel.load(Ordering::Acquire){
  let Some(row)=next_row(&mut index,model,pack)else{break;};
  let cost=64u64.saturating_add(row.surface.len()as u64).saturating_add(row.forms.iter().map(|(l,_)|48u64.saturating_add(if index.rows.contains_key(l){0}else{64+l.len()as u64})).sum::<u64>());
  if index.bytes.saturating_add(cost)>available{break;}
  let surface:Arc<str>=Arc::from(row.surface.as_str());for (lemma,count)in row.forms{index.rows.entry(lemma).or_default().push(Record{surface:surface.clone(),count,semantic:row.semantic});}
  index.last=Some(row.surface);index.bytes=index.bytes.saturating_add(cost);result.work+=1;
 }
 result.indexed_prefix_used=index.stage>0||index.last.is_some();
 for lemma in &result.pending{if let Some(rows)=index.rows.get(lemma){result.found.entry(lemma.clone()).or_default().extend(convert(&k,lemma,rows));}}
 result.last=index.last.clone();result.stage=match index.stage{0=>"semantic",1=>"foreign",_=>"complete"}.into();
 if index.stage==2{result.pending.clear();}
 if index.bytes<=available{cache.bytes=cache.bytes.saturating_add(index.bytes);cache.indices.insert(k.clone(),index);}
 Ok(result)
}
/// Admit only actual packaged original source corpus forms after complete
/// exact request-local lexical traversal. No negative cache for arbitrary
/// novel user terms, and no generated result/owner text retention.
pub(super) fn remember(model:&control_language_structure::StructureModel,inventory:&Value,rows:&BTreeMap<String,Vec<Form>>,memory:u64){
 let k=key(model,inventory);let limit=budget(memory);let Ok(mut cache)=CACHE.get_or_init(||Mutex::new(Cache::default())).lock()else{return;};if cache.indices.get(&k).is_some_and(|v|v.stage==2){return;}trim(&mut cache,limit,None);let age=touch(&mut cache);
 for (lemma,forms)in rows{let mut actual=vec![];let mut extent=lemma.len()as u64+128;for form in forms{
  if form.evidence["actualOriginalSourceLemma"].as_str()!=Some(lemma.as_str()){continue;}let semantic=form.evidence["actualSourceSemanticRevision"].as_str().is_some_and(|r|k.semantic.as_deref()==Some(r));let finite=form.evidence["actualSourceMorphologyInventoryRevision"].as_str()==Some(k.surface.as_str())&&form.evidence["actualOriginalFiniteMorphologySurface"]==form.surface;
  if !semantic&&!finite{continue;}extent=extent.saturating_add(96+form.surface.len()as u64);actual.push(Record{surface:Arc::from(form.surface.as_str()),count:form.evidence["actualOriginalAttestedLexicalSurfaceCount"].as_u64().unwrap_or(1),semantic});
 }
 if actual.is_empty(){continue;}let id=(k.clone(),lemma.clone());if let Some(v)=cache.complete.get_mut(&id){v.age=age;continue;}
 if cache.bytes.saturating_add(extent)>limit{continue;}cache.bytes=cache.bytes.saturating_add(extent);cache.complete.insert(id,Complete{rows:actual,bytes:extent,age});
 }
}
