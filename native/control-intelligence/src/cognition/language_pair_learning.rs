//! Original sentence-pair relational evidence, acquired from labelled source
//! utterances. No pretrained word/model vectors, no hand-written topic or
//! content classification, and no assertion that a scored relation is truth.
use serde::{Deserialize,Serialize};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use sha2::{Digest,Sha256};
pub const LABELS:[&str;3]=["entailment","neutral","contradiction"];
#[derive(Serialize,Deserialize)]
pub struct SourcePair{pub id:String,pub group:String,pub premise:String,pub hypothesis:String,pub label:String}
#[derive(Serialize,Deserialize)]
pub struct LexicalBank{
 pub schema:String,pub source_digest:String,pub minimum_source_support:u64,pub source_rows:u64,
 pub global:[u64;3],pub edit:BTreeMap<String,[u64;3]>,pub hypothesis:BTreeMap<String,[u64;3]>,
 #[serde(default,skip_serializing_if="is_false")] pub compositional:bool,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] pub spans:BTreeMap<String,[u64;3]>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] pub context:BTreeMap<String,[u64;3]>,
 #[serde(default,skip_serializing_if="is_false")] pub distributional:bool,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] pub distributional_words:BTreeMap<String,ContextSketch>,
 #[serde(skip)] distributional_seen:BTreeSet<String>
}
const CONTEXT_WIDTH:usize=96;
#[derive(Serialize,Deserialize)]
pub struct ContextSketch{pub occurrences:u64,pub buckets:Vec<i64>}
impl ContextSketch{
 fn new()->Self{Self{occurrences:0,buckets:vec![0;CONTEXT_WIDTH]}}
 fn valid(&self)->bool{self.occurrences>0&&self.buckets.len()==CONTEXT_WIDTH}
}
fn context_slot(neighbor:&str,offset:i32)->(usize,i64){
 // Deterministic signed feature hashing of an original token and relative
 // position; no pretrained vector or injected semantic vocabulary.
 let digest=Sha256::digest(format!("context\0{offset}\0{neighbor}").as_bytes());
 let key=u64::from_le_bytes(digest[..8].try_into().unwrap());
 ((key%(CONTEXT_WIDTH as u64))as usize,if digest[8]&1==0{1}else{-1})
}
fn observe_context(words:&mut BTreeMap<String,ContextSketch>,seen:&mut BTreeSet<String>,tokens:&[String],c:&AtomicBool)->Result<(),String>{
 // Multiple labels on one original premise do not multiply its
 // unsupervised context evidence. Same exact token sequence appears once.
 let identity=hash(&tokens.join("\u{1f}"));
 if !seen.insert(identity){return Ok(());}
 let keys=tokens.iter().map(|t|hash(t)).collect::<Vec<_>>();
 for (i,key) in keys.iter().enumerate(){check(c)?;let w=words.entry(key.clone()).or_insert_with(ContextSketch::new);w.occurrences+=1;
  for offset in [-2i32,-1,1,2]{let j=i as i64+offset as i64;if j<0||j>=keys.len()as i64{continue;}
   let (slot,sign)=context_slot(&keys[j as usize],offset);w.buckets[slot]+=sign;
  }
 }
 Ok(())
}
fn cosine(a:&ContextSketch,b:&ContextSketch)->f64{
 let (mut aa,mut bb,mut ab)=(0f64,0f64,0f64);
 for(&x,&y)in a.buckets.iter().zip(&b.buckets){let x=x as f64;let y=y as f64;aa+=x*x;bb+=y*y;ab+=x*y;}
 if aa==0.||bb==0.{0.}else{(ab/(aa*bb).sqrt()).clamp(-1.,1.)}
}
fn distributional_features(bank:&LexicalBank,a:&[String],b:&[String],edits:&[Edit<'_>],c:&AtomicBool)->Result<Vec<f32>,String>{
 let left=a.iter().map(|x|(x.as_str(),bank.distributional_words.get(&hash(x)))).collect::<Vec<_>>();
 let right=b.iter().map(|x|(x.as_str(),bank.distributional_words.get(&hash(x)))).collect::<Vec<_>>();
 let directed=|xs:&[(&str,Option<&ContextSketch>)],ys:&[(&str,Option<&ContextSketch>)]|->Result<[f32;5],String>{
  let(mut known,mut unknown_exact,mut weight,mut average,mut unmatched,mut unmatched_weight,mut unmatched_count)=(0usize,0usize,0f64,0f64,0f64,0f64,0usize);
  for &(x,w)in xs{check(c)?;let exact=ys.iter().any(|(y,_)|*y==x);if w.is_some(){known+=1;}
   let support=w.map_or(1.,|v|v.occurrences as f64);let confidence=1./(1.+support.ln());
   let score=if exact{if w.is_none(){unknown_exact+=1;}1.}else if let Some(word)=w{
    ys.iter().filter_map(|(_,other)|other.map(|other|cosine(word,other))).fold(0.,f64::max)
   }else{0.};
   average+=confidence*score;weight+=confidence;
   if !exact{unmatched+=confidence*score;unmatched_weight+=confidence;unmatched_count+=1;}
  }
  Ok([known as f32/xs.len().max(1)as f32,unknown_exact as f32/xs.len().max(1)as f32,(average/weight.max(f64::MIN_POSITIVE))as f32,(unmatched/unmatched_weight.max(f64::MIN_POSITIVE))as f32,unmatched_count as f32/xs.len().max(1)as f32])
 };
 let mut out=Vec::from(directed(&left,&right)?);out.extend(directed(&right,&left)?);
 let(mut replacements,mut supported,mut total)=(0usize,0usize,0f64);
 for e in edits{if let Edit::Replace(x,y)=e{replacements+=1;if let Some((a,b))=bank.distributional_words.get(&hash(x)).zip(bank.distributional_words.get(&hash(y))){supported+=1;total+=cosine(a,b);}}}
 out.extend([supported as f32/replacements.max(1)as f32,(total/supported.max(1)as f64)as f32]);
 Ok(out)
}
fn is_false(x:&bool)->bool{!*x}
fn hash(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original sentence pair observation".into())}else{Ok(())}}
pub fn tokenize(text:&str)->Vec<String>{
 let mut tokens=Vec::new();let mut word=String::new();
 for ch in text.chars().flat_map(char::to_lowercase){
  if ch.is_alphanumeric()||((ch=='\''||ch=='’')&&!word.is_empty()){word.push(if ch=='’'{'\''}else{ch});}
  else if !word.is_empty(){let trimmed=word.trim_matches('\'').to_owned();if !trimmed.is_empty(){tokens.push(trimmed);}word.clear();}
 }
 if !word.is_empty(){let trimmed=word.trim_matches('\'').to_owned();if !trimmed.is_empty(){tokens.push(trimmed);}}
 tokens
}
#[derive(Clone,Copy)]
enum Edit<'a>{Match(&'a str),Replace(&'a str,&'a str),Delete(&'a str),Insert(&'a str)}
fn edit_key(e:Edit<'_>)->String{
 match e{
  Edit::Match(a)=>hash(&format!("m\0{a}")),
  Edit::Replace(a,b)=>hash(&format!("r\0{a}\0{b}")),
  Edit::Delete(a)=>hash(&format!("d\0{a}")),
  Edit::Insert(b)=>hash(&format!("i\0{b}"))
 }
}
fn alignment<'a>(a:&'a[String],b:&'a[String],memory:u64,c:&AtomicBool)->Result<Vec<Edit<'a>>,String>{
 let w=b.len().checked_add(1).ok_or("E_RESOURCE: original token alignment extent")?;
 let n=a.len().checked_add(1).and_then(|x|x.checked_mul(w)).ok_or("E_RESOURCE: original token alignment extent")?;
 let needed=(n as u64).saturating_mul(8).saturating_add(((a.len()+b.len())as u64).saturating_mul(64)).saturating_add(4096);
 if needed>memory{return Err(format!("E_RESOURCE: original sentence alignment requires {needed} bytes"));}
 let mut d=Vec::new();d.try_reserve_exact(n).map_err(|_|"E_RESOURCE: original token alignment allocation")?;d.resize(n,0usize);
 for i in 0..=a.len(){d[i*w]=i;}for j in 0..=b.len(){d[j]=j;}
 for i in 1..=a.len(){check(c)?;for j in 1..=b.len(){let cost=usize::from(a[i-1]!=b[j-1]);d[i*w+j]=(d[(i-1)*w+j-1]+cost).min(d[(i-1)*w+j]+1).min(d[i*w+j-1]+1);}}
 let (mut i,mut j)=(a.len(),b.len());let mut out=Vec::new();
 while i>0||j>0{check(c)?;let cost=d[i*w+j];
  if i>0&&j>0&&a[i-1]==b[j-1]&&cost==d[(i-1)*w+j-1]{out.push(Edit::Match(&a[i-1]));i-=1;j-=1;}
  else if i>0&&j>0&&cost==d[(i-1)*w+j-1]+1{out.push(Edit::Replace(&a[i-1],&b[j-1]));i-=1;j-=1;}
  else if i>0&&cost==d[(i-1)*w+j]+1{out.push(Edit::Delete(&a[i-1]));i-=1;}
  else if j>0&&cost==d[i*w+j-1]+1{out.push(Edit::Insert(&b[j-1]));j-=1;}
  else{return Err("E_INVARIANT: original token alignment path".into());}
 }
 out.reverse();Ok(out)
}
/// Preserve ordered multi-token edits and neighboring unchanged language.
/// This learns compositional source evidence rather than treating every
/// changed token as an independent meaning observation.
struct SpanEvidence{spans:Vec<String>,context:Vec<String>,structural:[f32;8]}
fn span_evidence(edits:&[Edit<'_>],a_len:usize,b_len:usize)->SpanEvidence{
 let mut spans=vec![];let mut context=vec![];let mut i=0usize;let(mut multi,mut max_a,mut max_b,mut both_anchors,mut max_match)=(0usize,0usize,0usize,0usize,0usize);
 let mut leading=false;let mut trailing=false;
 while i<edits.len(){
  if let Edit::Match(first)=edits[i]{
   let start=i;let mut prior=first;i+=1;
   while i<edits.len(){if let Edit::Match(next)=edits[i]{context.push(hash(&format!("matched-pair\0{prior}\0{next}")));prior=next;i+=1;}else{break;}}
   max_match=max_match.max(i-start);continue;
  }
  let start=i;let mut a=vec![];let mut b=vec![];let mut pattern=String::new();
  while i<edits.len(){match edits[i]{
   Edit::Replace(x,y)=>{a.push(x);b.push(y);pattern.push('r');},
   Edit::Delete(x)=>{a.push(x);pattern.push('d');},
   Edit::Insert(y)=>{b.push(y);pattern.push('i');},
   Edit::Match(_)=>break,
  }i+=1;}
  max_a=max_a.max(a.len());max_b=max_b.max(b.len());if a.len().max(b.len())>1{multi+=1;}
  let left=if start>0{if let Edit::Match(v)=edits[start-1]{Some(v)}else{None}}else{None};
  let right=if i<edits.len(){if let Edit::Match(v)=edits[i]{Some(v)}else{None}}else{None};
  if left.is_some()&&right.is_some(){both_anchors+=1;}if start==0{leading=true;}if i==edits.len(){trailing=true;}
  let span=hash(&format!("span\0{}\0{}",a.join("\u{1f}"),b.join("\u{1f}")));
  context.push(hash(&format!("anchored-span\0{}\0{}\0{}",left.unwrap_or("$begin"),span,right.unwrap_or("$end"))));
  context.push(hash(&format!("anchored-operation\0{}\0{}\0{}",left.unwrap_or("$begin"),pattern,right.unwrap_or("$end"))));
  spans.push(span);
 }
 let n=spans.len().max(1)as f32;let count=edits.len().max(1)as f32;
 let structural=[spans.len()as f32/count,multi as f32/n,max_a as f32/a_len.max(1)as f32,max_b as f32/b_len.max(1)as f32,both_anchors as f32/n,leading as u8 as f32,trailing as u8 as f32,max_match as f32/count];
 SpanEvidence{spans,context,structural}
}
pub fn label_index(label:&str)->Result<usize,String>{LABELS.iter().position(|&x|x==label).ok_or("E_EVIDENCE: original sentence relation label".into())}
impl LexicalBank{
 pub fn new(source_digest:String,minimum_source_support:u64)->Result<Self,String>{
  if source_digest.is_empty()||minimum_source_support==0{return Err("E_INPUT: original acquisition source and support".into());}
  Ok(Self{schema:"asterion.control.owned-original-sentence-pair-lexical-bank/1".into(),source_digest,minimum_source_support,source_rows:0,global:[0;3],edit:BTreeMap::new(),hypothesis:BTreeMap::new(),compositional:false,spans:BTreeMap::new(),context:BTreeMap::new(),distributional:false,distributional_words:BTreeMap::new(),distributional_seen:BTreeSet::new()})
 }
 pub fn observe(&mut self,row:&SourcePair,memory:u64,c:&AtomicBool)->Result<(),String>{
  check(c)?;let k=label_index(&row.label)?;let a=tokenize(&row.premise);let b=tokenize(&row.hypothesis);
  if a.is_empty()||b.is_empty(){return Err("E_EVIDENCE: empty original sentence pair".into());}
  let edits=alignment(&a,&b,memory,c)?;
  if self.distributional{observe_context(&mut self.distributional_words,&mut self.distributional_seen,&a,c)?;observe_context(&mut self.distributional_words,&mut self.distributional_seen,&b,c)?;}
  if self.compositional{
   let composed=span_evidence(&edits,a.len(),b.len());
   for key in composed.spans.into_iter().collect::<BTreeSet<_>>(){self.spans.entry(key).or_default()[k]+=1;}
   for key in composed.context.into_iter().collect::<BTreeSet<_>>(){self.context.entry(key).or_default()[k]+=1;}
  }
  self.source_rows+=1;self.global[k]+=1;
  // A repeated word in the same original pair is not an independent
  // observation. Preserve one source witness per token/edit identity.
  let e=edits.into_iter().map(edit_key).collect::<BTreeSet<_>>();
  let h=b.into_iter().map(|t|hash(&t)).collect::<BTreeSet<_>>();
  for key in e{self.edit.entry(key).or_default()[k]+=1;}
  for key in h{self.hypothesis.entry(key).or_default()[k]+=1;}
  let estimate=((self.edit.len()+self.hypothesis.len()+self.spans.len()+self.context.len())as u64).saturating_mul(192).saturating_add(1<<20).saturating_add((self.distributional_words.len()as u64).saturating_mul(1024)).saturating_add((self.distributional_seen.len()as u64).saturating_mul(160));
  if estimate>memory{return Err(format!("E_RESOURCE: original lexical observations need {estimate} bytes"));}
  Ok(())
 }
 pub fn freeze(&mut self)->Result<(),String>{
  if self.global.iter().any(|&v|v==0){return Err("E_EVIDENCE: all three original source labels required".into());}
  let n=self.minimum_source_support;
  self.edit.retain(|_,v|v.iter().sum::<u64>()>=n);
  self.hypothesis.retain(|_,v|v.iter().sum::<u64>()>=n);self.spans.retain(|_,v|v.iter().sum::<u64>()>=n);self.context.retain(|_,v|v.iter().sum::<u64>()>=n);self.distributional_words.retain(|_,v|v.occurrences>=n.max(5));self.distributional_seen.clear();Ok(())
 }
 pub fn valid(&self)->bool{
  self.schema=="asterion.control.owned-original-sentence-pair-lexical-bank/1"&&self.source_rows==self.global.iter().sum::<u64>()&&self.global.iter().all(|&x|x>0)&&self.minimum_source_support>0&&
  (!self.distributional||self.compositional&&!self.distributional_words.is_empty()&&self.distributional_words.values().all(ContextSketch::valid))&&
  self.edit.values().chain(self.hypothesis.values()).chain(self.spans.values()).chain(self.context.values()).all(|v|v.iter().sum::<u64>()>=self.minimum_source_support&&v.iter().zip(self.global).all(|(&x,n)|x<=n))
 }
}
fn aggregate<'a>(keys:impl Iterator<Item=String>,counts:&BTreeMap<String,[u64;3]>,prior:[f64;3])->Vec<f32>{
 let mut sum=[0.;3];let mut weighted=[0.;3];let mut low=[0.;3];let mut high=[0.;3];let(mut n,mut known,mut total_w)=(0usize,0usize,0.0);
 for key in keys{
  n+=1;let Some(rows)=counts.get(&key)else{continue};known+=1;
  let support=rows.iter().sum::<u64>()as f64;let w=support.ln_1p();total_w+=w;
  for k in 0..3{
   // Smooth by the empirical source label prior; rare original evidence
   // remains uncertain instead of creating an infinite odds ratio.
   let x=((rows[k]as f64+5.*prior[k])/(support+5.)/prior[k]).ln();
   sum[k]+=x;weighted[k]+=w*x;low[k]=f64::min(low[k],x);high[k]=f64::max(high[k],x);
  }
 }
 let mut out=vec![(known as f64/n.max(1)as f64)as f32,(total_w/n.max(1)as f64)as f32];
 for k in 0..3{out.extend([(sum[k]/n.max(1)as f64)as f32,(weighted[k]/total_w.max(1.))as f32,low[k]as f32,high[k]as f32]);}
 out
}
pub const HYPOTHESIS_WIDTH:usize=17;
pub const JOINT_WIDTH:usize=49;
pub const COMPOSITIONAL_WIDTH:usize=85;
pub const DISTRIBUTIONAL_WIDTH:usize=97;
pub fn features(bank:&LexicalBank,premise:&str,hypothesis:&str,profile:&str,memory:u64,c:&AtomicBool)->Result<Vec<f32>,String>{
 check(c)?;let a=tokenize(premise);let b=tokenize(hypothesis);
 if a.is_empty()||b.is_empty(){return Err("E_EVIDENCE: original nonempty sentence pair".into());}
 let prior=bank.global.map(|n|n as f64/bank.source_rows as f64);if prior.iter().any(|v|!v.is_finite()||*v<=0.){return Err("E_INTEGRITY: original sentence pair label distribution".into());}
 let setb=b.iter().collect::<BTreeSet<_>>();let mut h=vec![(b.len()as f64).ln_1p()as f32,setb.len()as f32/b.len()as f32,b.iter().filter(|x|x.chars().any(|c|c.is_ascii_digit())).count()as f32/b.len()as f32];
 h.extend(aggregate(b.iter().map(|t|hash(t)),&bank.hypothesis,prior));
 if profile=="hypothesis-only"{return Ok(h);}
 if profile!="joint-alignment"&&profile!="joint-compositional"&&profile!="joint-distributional"{return Err("E_INPUT: original source feature profile".into());}
 if matches!(profile,"joint-compositional"|"joint-distributional")&&!bank.compositional{return Err("E_INTEGRITY: original phrase-context source bank required".into());}
 if profile=="joint-distributional"&&!bank.distributional{return Err("E_INTEGRITY: original distributional context bank required".into());}
 let edits=alignment(&a,&b,memory,c)?;
 let mut counts=[0usize;4];for e in &edits{counts[match e{Edit::Match(_)=>0,Edit::Replace(_,_)=>1,Edit::Delete(_)=>2,Edit::Insert(_)=>3}]+=1;}
 let seta=a.iter().collect::<BTreeSet<_>>();let inter=seta.intersection(&setb).count();let union=seta.union(&setb).count();
 let denom=a.len().max(b.len())as f32;let count=edits.len().max(1)as f32;
 let prefix=a.iter().zip(&b).take_while(|(a,b)|a==b).count();let suffix=a.iter().rev().zip(b.iter().rev()).take_while(|(a,b)|a==b).count();
 let subseq=|x:&[String],y:&[String]|x.len()<=y.len()&&y.windows(x.len()).any(|z|z==x);
 let na=a.iter().filter(|t|t.chars().any(|x|x.is_ascii_digit())).collect::<BTreeSet<_>>();
 let nb=b.iter().filter(|t|t.chars().any(|x|x.is_ascii_digit())).collect::<BTreeSet<_>>();
 let mut out=vec![(a.len()as f64).ln_1p()as f32,(a.len()as f32-b.len()as f32)/denom,counts[0]as f32/a.len()as f32,counts[0]as f32/b.len()as f32,
  inter as f32/union.max(1)as f32,inter as f32/seta.len()as f32,inter as f32/setb.len()as f32,counts[0]as f32/count,counts[1]as f32/count,counts[2]as f32/count,counts[3]as f32/count,
  prefix as f32/denom,suffix as f32/denom,(a==b)as u8 as f32,subseq(&a,&b)as u8 as f32,subseq(&b,&a)as u8 as f32,
  na.intersection(&nb).count()as f32/denom,na.symmetric_difference(&nb).count()as f32/denom];
 // Joint source alignment evidence, plus the exact same hypothesis-only
 // comparator features. This makes added relational evidence measurable.
 out.extend(aggregate(edits.iter().copied().map(edit_key),&bank.edit,prior));out.extend(h);
 if matches!(profile,"joint-compositional"|"joint-distributional"){
  let composed=span_evidence(&edits,a.len(),b.len());
  out.extend(aggregate(composed.spans.into_iter(),&bank.spans,prior));out.extend(aggregate(composed.context.into_iter(),&bank.context,prior));out.extend(composed.structural);
 }
 if profile=="joint-distributional"{out.extend(distributional_features(bank,&a,&b,&edits,c)?);}
 let width=match profile{"joint-distributional"=>DISTRIBUTIONAL_WIDTH,"joint-compositional"=>COMPOSITIONAL_WIDTH,_=>JOINT_WIDTH};
 if out.len()!=width{return Err("E_INVARIANT: native sentence pair feature extent".into());}Ok(out)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn source_lexical_relation_counts_and_alignment_features_are_original(){
  let c=AtomicBool::new(false);let mut b=LexicalBank::new("source".into(),1).unwrap();
  for (i,(a,h,l)) in [("A man sits.","A man sits.","entailment"),("A man sits.","A man stands.","contradiction"),("A man sits.","A man is outdoors.","neutral")].iter().enumerate(){
   b.observe(&SourcePair{id:i.to_string(),group:i.to_string(),premise:a.to_string(),hypothesis:h.to_string(),label:l.to_string()},64<<20,&c).unwrap();
  }b.freeze().unwrap();assert!(b.valid());
  let x=features(&b,"A man sits.","A man stands.","joint-alignment",64<<20,&c).unwrap();assert_eq!(x.len(),JOINT_WIDTH);
  let y=features(&b,"Any original premise.","A man stands.","hypothesis-only",64<<20,&c).unwrap();assert_eq!(y.len(),HYPOTHESIS_WIDTH);
  let same=features(&b,"A man sits.","A man sits.","joint-alignment",64<<20,&c).unwrap();assert_ne!(x,same);assert_eq!(same[13],1.0);
 }
 #[test]fn unsupervised_original_directional_context_is_deduplicated_and_learns_transferable_similarity(){
  let c=AtomicBool::new(false);let mut words=BTreeMap::new();let mut seen=BTreeSet::new();
  for text in ["the cat sleeps on a rug","the dog sleeps on a rug","one cat sleeps on a mat","one dog sleeps on a mat","bright cat sleeps on a bed","bright dog sleeps on a bed","the engine drives a motor","the cat sleeps on a rug"]{
   observe_context(&mut words,&mut seen,&tokenize(text),&c).unwrap();
  }
  let cat=&words[&hash("cat")];let dog=&words[&hash("dog")];let motor=&words[&hash("motor")];assert_eq!(cat.occurrences,3);assert_eq!(seen.len(),7);assert!(cosine(cat,dog)>cosine(cat,motor));assert!(cosine(cat,dog)>0.99);
 }
 #[test]fn ordered_phrase_edit_and_context_are_acquired_from_original_pairs(){
  let c=AtomicBool::new(false);let mut b=LexicalBank::new("source".into(),1).unwrap();b.compositional=true;
  for (i,(a,h,l)) in [("A man sits beside a table.","A man sits.","entailment"),("A man sits beside a table.","A man does not sit beside a table.","contradiction"),("A man sits beside a table.","A man is outdoors beside a table.","neutral")].iter().enumerate(){
   b.observe(&SourcePair{id:i.to_string(),group:i.to_string(),premise:a.to_string(),hypothesis:h.to_string(),label:l.to_string()},64<<20,&c).unwrap();
  }
  b.freeze().unwrap();assert!(b.valid()&&!b.spans.is_empty()&&!b.context.is_empty());
  let x=features(&b,"A man sits beside a table.","A man does not sit beside a table.","joint-compositional",64<<20,&c).unwrap();
  assert_eq!(x.len(),COMPOSITIONAL_WIDTH);assert_eq!(&x[..JOINT_WIDTH],features(&b,"A man sits beside a table.","A man does not sit beside a table.","joint-alignment",64<<20,&c).unwrap().as_slice());
 }

}
