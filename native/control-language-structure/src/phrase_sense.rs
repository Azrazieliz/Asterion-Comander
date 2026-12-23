//! Compact source-trained contextual sense ranking for original learned
//! multiword spans. No gold lemma/POS is supplied. Immutable fixed-width
//! tables maintain the actual mobile resource budget; conclusions remain
//! lexical meaning hypotheses, not established intent or world facts.
use crate::{hash,Result,cancelled};use serde_json::{json,Value};use sha2::{Sha256,Digest};
use std::{collections::BTreeSet,sync::{OnceLock,atomic::AtomicBool}};
const ASSESSMENT:&str=include_str!("../assets/original-phrase-sense-assessment.json");
const BOUNDARY_ASSESSMENT:&str=include_str!("../assets/original-phrase-boundary-assessment.json");
const PARTS:[&[u8];6]=[
 include_bytes!("../assets/original-phrase-sense-part-0.bin"),include_bytes!("../assets/original-phrase-sense-part-1.bin"),
 include_bytes!("../assets/original-phrase-sense-part-2.bin"),include_bytes!("../assets/original-phrase-sense-part-3.bin"),
 include_bytes!("../assets/original-phrase-sense-part-4.bin"),include_bytes!("../assets/original-phrase-sense-part-5.bin")
];
pub(super) const MEMORY:u64=3<<20;
const HEADER:usize=16;const PHRASE_ROW:usize=24;const SENSE_ROW:usize=16;const FEATURE_ROW:usize=10;const FEATURES_PER_PART:usize=35000;
struct Bank{phrases:usize,senses:usize,features:usize,metadata:Value,alpha:f64,beta:f64,lambda:f64}
struct Sense{id:String,ordinal:Option<u8>,fit:u16,offset:usize,count:usize}
static BANK:OnceLock<Result<Bank>>=OnceLock::new();
fn u32at(data:&[u8],i:usize)->Result<u32>{Ok(u32::from_be_bytes(data.get(i..i+4).ok_or("E_INTEGRITY: phrase sense field")?.try_into().unwrap()))}
fn u16at(data:&[u8],i:usize)->Result<u16>{Ok(u16::from_be_bytes(data.get(i..i+2).ok_or("E_INTEGRITY: phrase sense field")?.try_into().unwrap()))}
fn phrase_row(i:usize)->Result<&'static[u8]>{let at=HEADER+i*PHRASE_ROW;PARTS[0].get(at..at+PHRASE_ROW).ok_or_else(||"E_INTEGRITY: phrase sense row".into())}
fn sense_row(i:usize)->Result<&'static[u8]>{let at=i*SENSE_ROW;PARTS[1].get(at..at+SENSE_ROW).ok_or_else(||"E_INTEGRITY: phrase sense candidate row".into())}
fn feature_row(i:usize)->Result<&'static[u8]>{let part=2+i/FEATURES_PER_PART;let at=(i%FEATURES_PER_PART)*FEATURE_ROW;PARTS.get(part).and_then(|b|b.get(at..at+FEATURE_ROW)).ok_or_else(||"E_INTEGRITY: phrase sense feature row".into())}
fn key(s:&str)->[u8;16]{Sha256::digest(s.as_bytes())[..16].try_into().unwrap()}
fn feature(s:&str)->[u8;8]{key(s)[..8].try_into().unwrap()}
impl Bank{
 fn candidates(&self,phrase:&str)->Result<Vec<Sense>>{
  let k=key(phrase);let(mut a,mut b)=(0,self.phrases);
  while a<b{let i=a+(b-a)/2;let row=phrase_row(i)?;
   match row[..16].cmp(&k){std::cmp::Ordering::Less=>a=i+1,std::cmp::Ordering::Greater=>b=i,std::cmp::Ordering::Equal=>{
    let offset=u32at(row,16)?as usize;let count=u16at(row,20)?as usize;
    if offset.checked_add(count).is_none_or(|v|v>self.senses){return Err("E_INTEGRITY: phrase sense extent".into());}
    let mut result=vec![];for j in offset..offset+count{let r=sense_row(j)?;let pos=r[4]as char;let ordinal=if r[5]==255{None}else{Some(r[5])};
     let s=Sense{id:format!("{:08}-{pos}",u32at(r,0)?),ordinal,fit:u16at(r,6)?,offset:u32at(r,8)?as usize,count:u16at(r,12)?as usize};
     if s.offset.checked_add(s.count).is_none_or(|v|v>self.features){return Err("E_INTEGRITY: phrase sense feature extent".into());}result.push(s);
    }return Ok(result)
   }}
  }Ok(vec![])
 }
 fn count(&self,s:&Sense,k:[u8;8])->Result<u16>{
  let(mut a,mut b)=(s.offset,s.offset+s.count);
  while a<b{let i=a+(b-a)/2;let row=feature_row(i)?;
   match row[..8].cmp(&k){std::cmp::Ordering::Less=>a=i+1,std::cmp::Ordering::Greater=>b=i,std::cmp::Ordering::Equal=>return u16at(row,8)}
  }Ok(0)
 }
}
fn bank(memory:u64)->Result<&'static Bank>{
 if memory<MEMORY{return Err(format!("E_RESOURCE: native phrase sense requires {MEMORY} bytes"));}
 BANK.get_or_init(||{
  let meta:Value=serde_json::from_str(ASSESSMENT).map_err(|e|e.to_string())?;
  let boundary:Value=serde_json::from_str(BOUNDARY_ASSESSMENT).map_err(|e|e.to_string())?;
  let held=&meta["heldJoint"];let chosen=&meta["selectionParameters"];
  if meta["schema"]!="asterion.control.original-phrase-sense-joint-assessment/1"||meta["qualified"]!=true||
   meta["externalModel"]!=false||meta["heldParametersUpdated"]!=false||meta["goldLemmaOrPosAtInference"]!=false||meta["generalMeaningQualified"]!=false||
   meta["originalBoundaryModelSha256"]!=boundary["modelSha256"]||meta["originalBoundaryAssessmentSha256"]!=hash(BOUNDARY_ASSESSMENT.as_bytes())||
   meta["lexicalArchiveSha256"]!=crate::lexical_knowledge::ORIGINAL_SHA256||meta["sourcePartitionSha256"]!=boundary["sourcePartitionSha256"]||
   meta["featureCollisionCount"]!=0||meta["featureRowsPerPart"]!=FEATURES_PER_PART as u64||
   held["senseCorrect"].as_u64().unwrap_or(0)<=held["baselineCorrect"].as_u64().unwrap_or(u64::MAX){return Err("E_INTEGRITY: original phrase sense qualification".into());}
  let parts=meta["parts"].as_array().filter(|v|v.len()==PARTS.len()).ok_or("E_INTEGRITY: original phrase sense parts")?;
  let mut total=0usize;let mut digest=Sha256::new();
  for (part,entry) in PARTS.iter().zip(parts){
   if entry["bytes"].as_u64()!=Some(part.len()as u64)||entry["sha256"]!=hash(part){return Err("E_INTEGRITY: original phrase sense part bytes".into());}
   total=total.saturating_add(part.len());digest.update(part);
  }
  if meta["modelSha256"]!=format!("{:x}",digest.finalize())||meta["modelBytes"].as_u64()!=Some(total as u64)||total as u64>=MEMORY||PARTS[0].get(..4)!=Some(b"APS1"){return Err("E_INTEGRITY: original phrase sense packed identity".into());}
  let phrases=u32at(PARTS[0],4)?as usize;let senses=u32at(PARTS[0],8)?as usize;let features=u32at(PARTS[0],12)?as usize;
  if phrases as u64!=meta["phraseCount"].as_u64().unwrap_or(0)||senses as u64!=meta["senseCount"].as_u64().unwrap_or(0)||features as u64!=meta["featureCount"].as_u64().unwrap_or(0)||
    PARTS[0].len()!=HEADER+phrases*PHRASE_ROW||PARTS[1].len()!=senses*SENSE_ROW||PARTS[2..].iter().map(|p|p.len()).sum::<usize>()!=features*FEATURE_ROW{
     return Err("E_INTEGRITY: original phrase sense table extent".into());
  }
  let mut next=0usize;let mut prev=None;
  for i in 0..phrases{let r=phrase_row(i)?;let k=&r[..16];let count=u16at(r,20)?as usize;
   if prev.is_some_and(|p:&[u8]|p>=k)||u32at(r,16)?as usize!=next||count==0{return Err("E_INTEGRITY: original phrase sense ordering".into());}prev=Some(k);next=next.checked_add(count).filter(|n|*n<=senses).ok_or("E_INTEGRITY: phrase candidate count")?;
  }if next!=senses{return Err("E_INTEGRITY: original phrase candidate table".into());}
  next=0;
  for i in 0..senses{let r=sense_row(i)?;let count=u16at(r,12)?as usize;
   if !matches!(r[4],b'n'|b'v'|b'a'|b'r'|b's')||u32at(r,8)?as usize!=next{return Err("E_INTEGRITY: original phrase sense feature owner".into());}
   let end=next.checked_add(count).filter(|n|*n<=features).ok_or("E_INTEGRITY: phrase feature count")?;let mut prev=None;
   for j in next..end{let row=feature_row(j)?;let k=&row[..8];if prev.is_some_and(|p:&[u8]|p>=k){return Err("E_INTEGRITY: phrase feature ordering".into());}prev=Some(k);}
   next=end;
  }if next!=features{return Err("E_INTEGRITY: original phrase feature table".into());}
  let alpha=chosen["alpha"].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_INTEGRITY: phrase alpha")?;let beta=chosen["beta"].as_f64().filter(|v|v.is_finite()&&*v>0.).ok_or("E_INTEGRITY: phrase beta")?;let lambda=chosen["lambdaWeight"].as_f64().filter(|v|v.is_finite()&&*v>0.).ok_or("E_INTEGRITY: phrase prior")?;
  Ok(Bank{phrases,senses,features,metadata:meta,alpha,beta,lambda})
 }).as_ref().map_err(Clone::clone)
}
pub(super) fn rank(words:&[String],a:usize,e:usize,memory:u64,c:&AtomicBool)->Result<Value>{
 if a>=e||e>words.len(){return Err("E_SOURCE: original phrase meaning span".into());}
 let b=bank(memory)?;let phrase=words[a..e].join(" ");let candidates=b.candidates(&phrase)?;
 if candidates.is_empty(){return Ok(json!({"state":"unresolved","meaningEstablished":false,"externalModel":false}));}
 let mut fs=BTreeSet::new();
 for (i,w)in words[..a].iter().rev().take(4).enumerate(){fs.insert(feature(&format!("bag:{w}")));if i<2{fs.insert(feature(&format!("rel:-{}:{w}",i+1)));}}
 for (i,w)in words[e..].iter().take(4).enumerate(){fs.insert(feature(&format!("bag:{w}")));if i<2{fs.insert(feature(&format!("rel:+{}:{w}",i+1)));}}
 if a>0&&e<words.len(){fs.insert(feature(&format!("around:{} {}",words[a-1],words[e])));}
 let k=candidates.len();let source_mass=candidates.iter().map(|s|1./(s.ordinal.map_or(k,|v|v as usize)as f64+1.)).sum::<f64>();let fit=candidates.iter().map(|s|s.fit as u64).sum::<u64>()as f64;
 let mut totals=vec![];for f in &fs{cancelled(c)?;let total=candidates.iter().map(|s|b.count(s,*f).map(|n|n as u64)).collect::<Result<Vec<_>>>()?.into_iter().sum::<u64>();totals.push((*f,total));}
 let mut ranks=vec![];
 for s in &candidates{cancelled(c)?;
  let prior=(s.fit as f64+b.lambda*((1./(s.ordinal.map_or(k,|v|v as usize)as f64+1.))/source_mass))/(fit+b.lambda);
  let mut score=prior.ln();let mut support=0u64;for(f,total)in &totals{if *total>0{let own=b.count(s,*f)?as f64;let post=(own+b.beta*prior)/(*total as f64+b.beta);score+=b.alpha*(post/prior).ln();support+=1;}}
  ranks.push((s,score,support));
 }
 ranks.sort_by(|a,b|b.1.total_cmp(&a.1).then_with(||a.0.id.cmp(&b.0.id)));
 let baseline=candidates.iter().filter(|s|s.ordinal.is_some()).min_by_key(|s|(s.ordinal,s.id.clone())).map(|s|s.id.clone());
 let top=ranks.iter().take(3).map(|(s,score,support)|json!({"synset":s.id,"score":score,"fitAnnotations":s.fit,"originalSenseOrdinal":s.ordinal,"matchedContextFeatures":support,"meaningEstablished":false})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.original-phrase-sense-hypotheses/1","state":"ranked-hypotheses","candidateCount":ranks.len(),"topCandidates":top,"lexicalBaseline":baseline,
  "modelSha256":b.metadata["modelSha256"],"assessmentSha256":hash(ASSESSMENT.as_bytes()),"heldJoint":b.metadata["heldJoint"],"goldLemmaOrPosAtInference":false,"meaningEstablished":false,"externalModel":false}))
}
