//! Original-source lexical probability resource for neural residual
//! acquisition. Each original source group is assigned to one of two
//! deterministic folds. During fitting its own fold is never consulted;
//! independent inference combines both frozen original fitting folds.
//! No protected assessment row or externally generated model is acquired.
use super::*;
use std::io::{Read,Write};
use sha2::{Digest,Sha256};

#[derive(Clone,Serialize,Deserialize,Default)]
struct Counts{total:u64,next:BTreeMap<u32,u64>}
impl Counts{fn add(&mut self,id:u32)->bool{self.total=self.total.saturating_add(1);let new=!self.next.contains_key(&id);*self.next.entry(id).or_default()+=1;new}fn valid(&self,v:usize)->bool{self.total>0&&self.next.iter().all(|(&i,&n)|(i as usize)<v&&n>0)&&self.next.values().try_fold(0u64,|sum,&n|sum.checked_add(n))==Some(self.total)}}
#[derive(Clone,Serialize,Deserialize,Default)]
struct Fold{unigram:Counts,bigram:BTreeMap<u32,Counts>,trigram:BTreeMap<u64,Counts>,groups:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Metadata{pub source_digest:String,pub vocabulary_digest:String,pub packed_sha256:String,pub packed_bytes:u64,pub estimated_resident_bytes:u64,pub original_targets:u64,pub original_source_groups:u64}
#[derive(Clone,Serialize,Deserialize)]struct OriginalPrior{source_digest:String,vocabulary_digest:String,vocabulary_size:usize,folds:[Fold;2]}
pub(super) struct Prior{data:OriginalPrior,packed:Vec<u8>,pub metadata:Metadata,unigram_bases:Option<[Vec<f32>;3]>}
fn key(a:usize,b:usize)->u64{(a as u64)<<32|b as u64}
fn vocabulary_digest(pieces:&[Vec<u8>],merges:&[(usize,usize)])->Result<String>{struct Sink(Sha256);impl Write for Sink{fn write(&mut self,b:&[u8])->std::io::Result<usize>{self.0.update(b);Ok(b.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,&(pieces,merges)).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))}
pub(super) fn fold(source:&str)->usize{let digest=hash(source.as_bytes());usize::from(digest.as_bytes()[0]%2)}
fn estimated(data:&OriginalPrior)->u64{data.folds.iter().map(|f|{let rows=f.bigram.len().saturating_add(f.trigram.len());let pairs=f.bigram.values().chain(f.trigram.values()).map(|r|r.next.len()as u64).sum::<u64>();(rows as u64).saturating_mul(256).saturating_add(pairs.saturating_mul(64)).saturating_add((f.unigram.next.len()+f.groups.len())as u64*128)}).fold(0u64,u64::saturating_add)}
impl Prior{
 fn make(data:OriginalPrior,packed:Vec<u8>,metadata:Metadata,memory:u64)->Self{
  let cache=(data.vocabulary_size as u64).saturating_mul(12);let live=metadata.estimated_resident_bytes.saturating_add(metadata.packed_bytes);let unigram_bases=if memory.saturating_sub(live)>cache.saturating_mul(64).saturating_add(16<<20){Some(std::array::from_fn(|mode|{let a=if mode==0{None}else{Some(&data.folds[0].unigram)};let b=if mode==1{None}else{Some(&data.folds[1].unigram)};let mut p=vec![1./data.vocabulary_size as f32;data.vocabulary_size];Self::apply(&mut p,a,b);p}))}else{None};Self{data,packed,metadata,unigram_bases}
 }
 pub(super) fn resident_bytes(&self)->u64{self.metadata.estimated_resident_bytes.saturating_add(self.metadata.packed_bytes).saturating_add(self.unigram_bases.as_ref().map_or(0,|p|p.iter().map(|x|x.capacity()as u64*4).sum()))}

 pub(super) fn build(rows:&[Example],pieces:&[Vec<u8>],merges:&[(usize,usize)],source_digest:&str,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Self>{
  Self::build_inner(rows,pieces,merges,source_digest,memory,work,c,false)
 }
 fn build_inner(rows:&[Example],pieces:&[Vec<u8>],merges:&[(usize,usize)],source_digest:&str,memory:u64,work:&mut u64,c:&AtomicBool,allow_one_fresh_fold:bool)->Result<Self>{
  if rows.is_empty()||pieces.len()>u32::MAX as usize||digest_rows(rows)!=source_digest{return Err("E_SCOPE: exact source-derived transformer lexical prior requires original fitting rows".into());}
  let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);let encoder=indexed_tokenizer::Encoder::new(merges,max,indexed_tokenizer::Encoder::estimate(merges.len(),max)<=memory/8);let mut data=OriginalPrior{source_digest:source_digest.into(),vocabulary_digest:vocabulary_digest(pieces,merges)?,vocabulary_size:pieces.len(),folds:[Fold::default(),Fold::default()]};
  let mut totals=0u64;let mut resident=0u64;for row in rows{cancelled(c)?;take_work(work,encoder.work_extent(row.prefix.len()).saturating_add(encoder.work_extent(row.text.len())))?;let prefix=encoder.encode(&row.prefix);let start=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&row.text)).chain(row.target_end()).collect::<Vec<_>>();take_work(work,ids.len()as u64*128)?;let f=&mut data.folds[fold(&row.source)];if f.groups.insert(hash(row.source.as_bytes())){resident=resident.saturating_add(128);}
   for i in start..ids.len()-1{let target=ids[i+1]as u32;let b=ids[i]as u32;if f.unigram.add(target){resident=resident.saturating_add(128);}if !f.bigram.contains_key(&b){resident=resident.saturating_add(256);}if f.bigram.entry(b).or_default().add(target){resident=resident.saturating_add(64);}if i>0{let k=key(ids[i-1],ids[i]);if !f.trigram.contains_key(&k){resident=resident.saturating_add(256);}if f.trigram.entry(k).or_default().add(target){resident=resident.saturating_add(64);}}totals+=1;}
   if resident>memory/2{return Err("E_RESOURCE: original source lexical prior workspace exhausted".into());}
  }
  let live=estimated(&data);if (!allow_one_fresh_fold&&data.folds.iter().any(|f|f.groups.is_empty()||f.unigram.total==0))||live>memory/2{return Err("E_RESOURCE: independent original source folds or prior physical extent".into());}
  let mut zip=flate2::write::ZlibEncoder::new(Vec::new(),flate2::Compression::fast());serde_json::to_writer(&mut zip,&data).map_err(|e|e.to_string())?;let packed=zip.finish().map_err(|e|e.to_string())?;
  if live.saturating_add(packed.len()as u64)>memory{return Err("E_RESOURCE: exact retained original lexical prior bytes".into());}
  let metadata=Metadata{source_digest:source_digest.into(),vocabulary_digest:data.vocabulary_digest.clone(),packed_sha256:hash(&packed),packed_bytes:packed.len()as u64,estimated_resident_bytes:live,original_targets:totals,original_source_groups:data.folds.iter().map(|f|f.groups.len()as u64).sum()};
  Ok(Self::make(data,packed,metadata,memory))
 }
 /// Merge a genuinely fresh original source cohort into the exact earlier
 /// lexical resource. Original group folds are immutable. The existing
 /// candidate remains recoverable and no historical source is re-tokenized.
 pub(super) fn extend(&self,rows:&[Example],pieces:&[Vec<u8>],merges:&[(usize,usize)],cumulative_digest:&str,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Self>{
  let fresh_digest=digest_rows(rows);if cumulative_digest!=hash(format!("{}:{}",self.metadata.source_digest,fresh_digest).as_bytes())||rows.iter().any(|r|self.original_source_fold(&r.source).is_some()){return Err("E_SCOPE: exact fresh original lexical source succession".into());}
  let incumbent=self.resident_bytes();let available=memory.saturating_sub(incumbent.saturating_mul(2));
  let fresh=Self::build_inner(rows,pieces,merges,&fresh_digest,available,work,c,true)?;
  if fresh.data.vocabulary_digest!=self.data.vocabulary_digest||fresh.data.vocabulary_size!=self.data.vocabulary_size{return Err("E_INTEGRITY: original lexical vocabulary changed during succession".into());}
  let fresh_extent=fresh.resident_bytes();
  if incumbent.saturating_mul(2).saturating_add(fresh_extent.saturating_mul(2))>memory{return Err("E_RESOURCE: exact cumulative lexical merge peak".into());}
  take_work(work,self.metadata.estimated_resident_bytes.saturating_add(fresh.metadata.estimated_resident_bytes)/16)?;
  let mut data=self.data.clone();data.source_digest=cumulative_digest.to_owned();
  fn merge(target:&mut Counts,from:Counts)->Result<()>{target.total=target.total.checked_add(from.total).ok_or("E_RESOURCE: cumulative lexical occurrence count")?;for(id,n)in from.next{let count=target.next.entry(id).or_default();*count=count.checked_add(n).ok_or("E_RESOURCE: cumulative lexical transition count")?;}Ok(())}
  let new_targets=fresh.metadata.original_targets;
  for(to,from)in data.folds.iter_mut().zip(fresh.data.folds){cancelled(c)?;if !to.groups.is_disjoint(&from.groups){return Err("E_SCOPE: original lexical source group repeated".into());}to.groups.extend(from.groups);merge(&mut to.unigram,from.unigram)?;
   for(k,v)in from.bigram{cancelled(c)?;merge(to.bigram.entry(k).or_default(),v)?;}for(k,v)in from.trigram{cancelled(c)?;merge(to.trigram.entry(k).or_default(),v)?;}
  }
  if !data.folds[0].groups.is_disjoint(&data.folds[1].groups){return Err("E_INTEGRITY: cumulative lexical source fold identity".into());}
  let live=estimated(&data);let mut zip=flate2::write::ZlibEncoder::new(Vec::new(),flate2::Compression::fast());serde_json::to_writer(&mut zip,&data).map_err(|e|e.to_string())?;let packed=zip.finish().map_err(|e|e.to_string())?;
  if incumbent.saturating_add(live).saturating_add(packed.len()as u64)>memory{return Err("E_RESOURCE: exact cumulative lexical source retention".into());}
  let metadata=Metadata{source_digest:cumulative_digest.into(),vocabulary_digest:data.vocabulary_digest.clone(),packed_sha256:hash(&packed),packed_bytes:packed.len()as u64,estimated_resident_bytes:live,original_targets:self.metadata.original_targets.checked_add(new_targets).ok_or("E_RESOURCE: cumulative original lexical targets")?,original_source_groups:data.folds.iter().map(|f|f.groups.len()as u64).sum()};
  Ok(Self::make(data,packed,metadata,memory.saturating_sub(incumbent)))
 }
 pub(super) fn read(meta:&Metadata,packed:Vec<u8>,pieces:&[Vec<u8>],merges:&[(usize,usize)],memory:u64)->Result<Self>{
  if packed.len()as u64!=meta.packed_bytes||hash(&packed)!=meta.packed_sha256||meta.estimated_resident_bytes.saturating_add(meta.packed_bytes)>memory||meta.vocabulary_digest!=vocabulary_digest(pieces,merges)?{return Err("E_INTEGRITY: original transformer lexical prior identity".into());}
  let mut reader=flate2::read::ZlibDecoder::new(packed.as_slice()).take(memory);let data:OriginalPrior=serde_json::from_reader(&mut reader).map_err(|e|e.to_string())?;
  let v=pieces.len();if data.vocabulary_size!=v||data.source_digest!=meta.source_digest||data.vocabulary_digest!=meta.vocabulary_digest||estimated(&data)!=meta.estimated_resident_bytes||data.folds.iter().map(|f|f.unigram.total).sum::<u64>()!=meta.original_targets||data.folds.iter().map(|f|f.groups.len()as u64).sum::<u64>()!=meta.original_source_groups||!data.folds[0].groups.is_disjoint(&data.folds[1].groups)||data.folds.iter().any(|f|!f.unigram.valid(v)||f.bigram.iter().any(|(&k,r)|k as usize>=v||!r.valid(v))||f.trigram.iter().any(|(&k,r)|(k>>32)as usize>=v||(k&0xffff_ffff)as usize>=v||!r.valid(v))){return Err("E_INTEGRITY: transformer source prior inventory".into());}
  Ok(Self::make(data,packed,meta.clone(),memory))
 }
 pub(super) fn packed(&self)->&[u8]{&self.packed}
 pub(super) fn original_source_fold(&self,source:&str)->Option<usize>{let f=fold(source);self.data.folds[f].groups.contains(&hash(source.as_bytes())).then_some(f)}
 pub(super) fn original_unigram_bias(&self)->Vec<f32>{let v=self.data.vocabulary_size;let total=self.data.folds.iter().map(|f|f.unigram.total).sum::<u64>()as f64+0.5*v as f64;(0..v).map(|i|{let count=self.data.folds.iter().map(|f|f.unigram.next.get(&(i as u32)).copied().unwrap_or(0)).sum::<u64>();((count as f64+0.5)/total).ln()as f32}).collect()}
 fn apply(p:&mut[f32],a:Option<&Counts>,b:Option<&Counts>){
  let total=a.map_or(0,|r|r.total).saturating_add(b.map_or(0,|r|r.total));if total==0{return;}
  let distinct=match(a,b){(Some(a),Some(b))=>a.next.len().saturating_add(b.next.len()).saturating_sub(a.next.keys().filter(|k|b.next.contains_key(k)).count()),(Some(a),None)=>a.next.len(),(None,Some(b))=>b.next.len(),_=>0};
  let denom=total as f64+distinct as f64;let escape=(distinct as f64/denom)as f32;for x in p.iter_mut(){*x*=escape;}for r in [a,b].into_iter().flatten(){for(&id,&n)in &r.next{p[id as usize]+=(n as f64/denom)as f32;}}
 }
 pub(super) fn probabilities(&self,history:&[usize],own_source_fold:Option<usize>)->Vec<f32>{
  let (a,b)=match own_source_fold{Some(0)=>(None,Some(&self.data.folds[1])),Some(1)=>(Some(&self.data.folds[0]),None),_=>(Some(&self.data.folds[0]),Some(&self.data.folds[1]))};let mut p=if let Some(cache)=&self.unigram_bases{cache[match own_source_fold{Some(0)=>0,Some(1)=>1,_=>2}].clone()}else{let mut p=vec![1./self.data.vocabulary_size as f32;self.data.vocabulary_size];Self::apply(&mut p,a.map(|f|&f.unigram),b.map(|f|&f.unigram));p};
  if let Some(&last)=history.last(){Self::apply(&mut p,a.and_then(|f|f.bigram.get(&(last as u32))),b.and_then(|f|f.bigram.get(&(last as u32))));if history.len()>1{let k=key(history[history.len()-2],last);Self::apply(&mut p,a.and_then(|f|f.trigram.get(&k)),b.and_then(|f|f.trigram.get(&k)));}}p
 }
}

#[cfg(test)]
mod succession_tests{
 use super::*;
 fn source_in(f:usize,skip:usize)->String{(0..).map(|i|format!("native-original-group-{i}")).filter(|s|fold(s)==f).nth(skip).unwrap()}
 fn row(source:&str,text:&str)->Example{serde_json::from_value(json!({"source":source,"text":text,"prefix":"\n[user]\noriginal context\n\n[assistant]\n","language":"en","context_kind":"native-original-correspondence|matched-current-role-baseline/1"})).unwrap()}
 #[test]fn cumulative_original_lexical_prior_preserves_independent_folds(){
  let first=source_in(0,0);let second=source_in(1,0);let new=source_in(0,1);let earlier=[row(&first,"alpha"),row(&second,"beta")];let fresh=[row(&new,"gamma")];
  let pieces=(0..BASE).map(|i|if i<256{vec![i as u8]}else{vec![]}).collect::<Vec<_>>();let cancel=AtomicBool::new(false);let mut work=100_000_000;let memory=64<<20;
  let mut prior=Prior::build(&earlier,&pieces,&[],&digest_rows(&earlier),memory,&mut work,&cancel).unwrap();let cached=prior.probabilities(&[97,98],Some(0));let base=prior.unigram_bases.take();assert!(base.is_some());assert_eq!(cached,prior.probabilities(&[97,98],Some(0)));prior.unigram_bases=base;let immutable=prior.metadata.packed_sha256.clone();let cumulative=hash(format!("{}:{}",prior.metadata.source_digest,digest_rows(&fresh)).as_bytes());
  let successor=prior.extend(&fresh,&pieces,&[],&cumulative,memory,&mut work,&cancel).unwrap();assert_eq!(prior.metadata.packed_sha256,immutable);assert_eq!(prior.metadata.original_source_groups,2);assert_eq!(successor.metadata.original_source_groups,3);assert_eq!(successor.original_source_fold(&first),Some(0));assert_eq!(successor.original_source_fold(&second),Some(1));assert_eq!(successor.original_source_fold(&new),Some(0));
  assert_eq!(prior.probabilities(&[97,98],Some(0)),successor.probabilities(&[97,98],Some(0)));let fake=hash(format!("{}:{}",successor.metadata.source_digest,digest_rows(&fresh)).as_bytes());assert!(successor.extend(&fresh,&pieces,&[],&fake,memory,&mut work,&cancel).is_err());
 }
}
