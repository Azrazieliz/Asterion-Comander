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
#[derive(Serialize,Deserialize)]struct OriginalPrior{source_digest:String,vocabulary_digest:String,vocabulary_size:usize,folds:[Fold;2]}
pub(super) struct Prior{data:OriginalPrior,packed:Vec<u8>,pub metadata:Metadata}
fn key(a:usize,b:usize)->u64{(a as u64)<<32|b as u64}
fn vocabulary_digest(pieces:&[Vec<u8>],merges:&[(usize,usize)])->Result<String>{struct Sink(Sha256);impl Write for Sink{fn write(&mut self,b:&[u8])->std::io::Result<usize>{self.0.update(b);Ok(b.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,&(pieces,merges)).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))}
pub(super) fn fold(source:&str)->usize{let digest=hash(source.as_bytes());usize::from(digest.as_bytes()[0]%2)}
fn estimated(data:&OriginalPrior)->u64{data.folds.iter().map(|f|{let rows=f.bigram.len().saturating_add(f.trigram.len());let pairs=f.bigram.values().chain(f.trigram.values()).map(|r|r.next.len()as u64).sum::<u64>();(rows as u64).saturating_mul(256).saturating_add(pairs.saturating_mul(64)).saturating_add((f.unigram.next.len()+f.groups.len())as u64*128)}).fold(0u64,u64::saturating_add)}
impl Prior{
 pub(super) fn build(rows:&[Example],pieces:&[Vec<u8>],merges:&[(usize,usize)],source_digest:&str,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Self>{
  if rows.is_empty()||pieces.len()>u32::MAX as usize||digest_rows(rows)!=source_digest{return Err("E_SCOPE: exact source-derived transformer lexical prior requires original fitting rows".into());}
  let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);let encoder=indexed_tokenizer::Encoder::new(merges,max,indexed_tokenizer::Encoder::estimate(merges.len(),max)<=memory/8);let mut data=OriginalPrior{source_digest:source_digest.into(),vocabulary_digest:vocabulary_digest(pieces,merges)?,vocabulary_size:pieces.len(),folds:[Fold::default(),Fold::default()]};
  let mut totals=0u64;let mut resident=0u64;for row in rows{cancelled(c)?;take_work(work,encoder.work_extent(row.prefix.len()).saturating_add(encoder.work_extent(row.text.len())))?;let prefix=encoder.encode(&row.prefix);let start=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&row.text)).chain(row.target_end()).collect::<Vec<_>>();take_work(work,ids.len()as u64*128)?;let f=&mut data.folds[fold(&row.source)];if f.groups.insert(hash(row.source.as_bytes())){resident=resident.saturating_add(128);}
   for i in start..ids.len()-1{let target=ids[i+1]as u32;let b=ids[i]as u32;if f.unigram.add(target){resident=resident.saturating_add(128);}if !f.bigram.contains_key(&b){resident=resident.saturating_add(256);}if f.bigram.entry(b).or_default().add(target){resident=resident.saturating_add(64);}if i>0{let k=key(ids[i-1],ids[i]);if !f.trigram.contains_key(&k){resident=resident.saturating_add(256);}if f.trigram.entry(k).or_default().add(target){resident=resident.saturating_add(64);}}totals+=1;}
   if resident>memory/2{return Err("E_RESOURCE: original source lexical prior workspace exhausted".into());}
  }
  let live=estimated(&data);if data.folds.iter().any(|f|f.groups.is_empty()||f.unigram.total==0)||live>memory/2{return Err("E_RESOURCE: independent original source folds or prior physical extent".into());}
  let mut zip=flate2::write::ZlibEncoder::new(Vec::new(),flate2::Compression::fast());serde_json::to_writer(&mut zip,&data).map_err(|e|e.to_string())?;let packed=zip.finish().map_err(|e|e.to_string())?;
  if live.saturating_add(packed.len()as u64)>memory{return Err("E_RESOURCE: exact retained original lexical prior bytes".into());}
  let metadata=Metadata{source_digest:source_digest.into(),vocabulary_digest:data.vocabulary_digest.clone(),packed_sha256:hash(&packed),packed_bytes:packed.len()as u64,estimated_resident_bytes:live,original_targets:totals,original_source_groups:data.folds.iter().map(|f|f.groups.len()as u64).sum()};
  Ok(Self{data,packed,metadata})
 }
 pub(super) fn read(meta:&Metadata,packed:Vec<u8>,pieces:&[Vec<u8>],merges:&[(usize,usize)],memory:u64)->Result<Self>{
  if packed.len()as u64!=meta.packed_bytes||hash(&packed)!=meta.packed_sha256||meta.estimated_resident_bytes.saturating_add(meta.packed_bytes)>memory||meta.vocabulary_digest!=vocabulary_digest(pieces,merges)?{return Err("E_INTEGRITY: original transformer lexical prior identity".into());}
  let mut reader=flate2::read::ZlibDecoder::new(packed.as_slice()).take(memory);let data:OriginalPrior=serde_json::from_reader(&mut reader).map_err(|e|e.to_string())?;
  let v=pieces.len();if data.vocabulary_size!=v||data.source_digest!=meta.source_digest||data.vocabulary_digest!=meta.vocabulary_digest||estimated(&data)!=meta.estimated_resident_bytes||data.folds.iter().map(|f|f.unigram.total).sum::<u64>()!=meta.original_targets||data.folds.iter().map(|f|f.groups.len()as u64).sum::<u64>()!=meta.original_source_groups||!data.folds[0].groups.is_disjoint(&data.folds[1].groups)||data.folds.iter().any(|f|!f.unigram.valid(v)||f.bigram.iter().any(|(&k,r)|k as usize>=v||!r.valid(v))||f.trigram.iter().any(|(&k,r)|(k>>32)as usize>=v||(k&0xffff_ffff)as usize>=v||!r.valid(v))){return Err("E_INTEGRITY: transformer source prior inventory".into());}
  Ok(Self{data,packed,metadata:meta.clone()})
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
  let (a,b)=match own_source_fold{Some(0)=>(None,Some(&self.data.folds[1])),Some(1)=>(Some(&self.data.folds[0]),None),_=>(Some(&self.data.folds[0]),Some(&self.data.folds[1]))};let mut p=vec![1./self.data.vocabulary_size as f32;self.data.vocabulary_size];
  Self::apply(&mut p,a.map(|f|&f.unigram),b.map(|f|&f.unigram));if let Some(&last)=history.last(){Self::apply(&mut p,a.and_then(|f|f.bigram.get(&(last as u32))),b.and_then(|f|f.bigram.get(&(last as u32))));if history.len()>1{let k=key(history[history.len()-2],last);Self::apply(&mut p,a.and_then(|f|f.trigram.get(&k)),b.and_then(|f|f.trigram.get(&k)));}}p
 }
}
