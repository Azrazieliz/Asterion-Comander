//! Source-trained multiword lexical boundary hypotheses. The original source
//! annotation is not a guarantee of meaning, and the dependency graph stays
//! intact; possible compounds retain exact original token and byte spans.
use crate::{hash,Result,cancelled};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::sync::{OnceLock,atomic::AtomicBool};
const ASSESSMENT:&str=include_str!("../assets/original-phrase-boundary-assessment.json");
const MODEL:&[u8]=include_bytes!("../assets/original-phrase-boundary-model.bin");
const HEADER:usize=12;
const PHRASE_ROW:usize=32;
const FEATURE_ROW:usize=24;
struct Bank {phrases:usize,features:usize,assessment:Value,alpha:f64,threshold:f64,minimum:u32}
struct Row{negative:u32,positive:u32,offset:usize,count:usize}
static BANK:OnceLock<Result<Bank>>=OnceLock::new();
// Flat immutable binary tables use no per-phrase heap maps, decompression
// buffer or source-token copies. Charge the complete mapped model plus
// conservative metadata overhead against the actual mobile invocation.
const MODEL_GRANT:u64=2<<20;
fn number(bytes:&[u8],offset:usize)->Result<u32>{
 Ok(u32::from_be_bytes(bytes.get(offset..offset+4).ok_or("E_INTEGRITY: phrase model field")?.try_into().unwrap()))
}
fn binary_key(text:&str)->[u8;16]{
 let full=Sha256::digest(text.as_bytes());full[..16].try_into().unwrap()
}
fn row_at(base:usize,size:usize,index:usize)->Result<&'static [u8]>{
 let start=base.checked_add(index.checked_mul(size).ok_or("E_INTEGRITY: phrase model offset")?).ok_or("E_INTEGRITY: phrase model offset")?;
 MODEL.get(start..start+size).ok_or_else(||"E_INTEGRITY: phrase model row extent".into())
}
fn search_rows(base:usize,size:usize,extent:usize,key:[u8;16])->Result<Option<&'static [u8]>>{
 let(mut a,mut b)=(0,extent);
 while a<b{let mid=a+(b-a)/2;let row=row_at(base,size,mid)?;
  match row[..16].cmp(&key){std::cmp::Ordering::Less=>a=mid+1,std::cmp::Ordering::Greater=>b=mid,std::cmp::Ordering::Equal=>return Ok(Some(row))}
 }Ok(None)
}
impl Bank{
 fn phrase(&self,key:[u8;16])->Result<Option<Row>>{
  let Some(row)=search_rows(HEADER,PHRASE_ROW,self.phrases,key)?else{return Ok(None);};
  Ok(Some(Row{negative:number(row,16)?,positive:number(row,20)?,offset:number(row,24)?as usize,count:number(row,28)?as usize}))
 }
 fn feature(&self,row:&Row,key:[u8;16])->Result<Option<[u32;2]>>{
  if row.offset.checked_add(row.count).is_none_or(|v|v>self.features){return Err("E_INTEGRITY: phrase model feature reference".into());}
  let base=HEADER+PHRASE_ROW*self.phrases+FEATURE_ROW*row.offset;
  search_rows(base,FEATURE_ROW,row.count,key)?.map(|r|Ok([number(r,16)?,number(r,20)?])).transpose()
 }
}
fn bank(memory:u64)->Result<&'static Bank>{
 if memory<MODEL_GRANT{return Err(format!("E_RESOURCE: original phrase boundary memory requires {MODEL_GRANT}"));}
 BANK.get_or_init(||{
  let assessment:Value=serde_json::from_str(ASSESSMENT).map_err(|e|e.to_string())?;
  let held=&assessment["held"];let baseline=&assessment["heldBaseline"];let selected=&assessment["selection"];
  if assessment["schema"]!="asterion.control.original-phrase-boundary-assessment/1"||assessment["qualified"]!=true||
   assessment["externalModel"]!=false||assessment["heldParametersUpdated"]!=false||assessment["rawTextRedistributed"]!=false||
   assessment["modelKeyEncoding"]!="sha256-prefix128-utf8"||
   assessment["modelPacking"]!="APB1 sorted fixed-width phrase and feature tables"||
   assessment["modelSha256"]!=hash(MODEL)||assessment["lexicalArchiveSha256"]!=crate::lexical_knowledge::ORIGINAL_SHA256||
   assessment["sourcePartitionSha256"]!="786e028e4c36dc477ae045a2c2b7b73021fe75fd6e5f35f7929a715fe8b2c94e"||
   assessment["sourceArchiveSha256"]!="9315f7bbd0515b7e75dc51c915ab05da736346968d4466f9e93bba9f1eaf5cac"||
   held["precision"].as_f64().unwrap_or(0.)<0.85||selected["precision"].as_f64().unwrap_or(0.)<0.85||
   held["f1"].as_f64().unwrap_or(0.)<=baseline["f1"].as_f64().unwrap_or(1.){
    return Err("E_INTEGRITY: original phrase-boundary independent assessment".into());
  }
  if MODEL.get(..4)!=Some(b"APB1")||MODEL.len()as u64>=MODEL_GRANT||assessment["modelBytes"].as_u64()!=Some(MODEL.len()as u64){return Err("E_INTEGRITY: original phrase-boundary extent".into());}
  let phrases=number(MODEL,4)?as usize;let features=number(MODEL,8)?as usize;
  let length=HEADER.checked_add(PHRASE_ROW.checked_mul(phrases).ok_or("E_INTEGRITY: phrase model extent")?).and_then(|v|v.checked_add(FEATURE_ROW.checked_mul(features)?)).ok_or("E_INTEGRITY: phrase model extent")?;
  if length!=MODEL.len()||assessment["modelPhrases"].as_u64()!=Some(phrases as u64)||assessment["modelFeatures"].as_u64()!=Some(features as u64){return Err("E_INTEGRITY: original phrase-boundary candidate count".into());}
  let(mut prior,mut offset)=(None,0usize);
  for i in 0..phrases{
   let row=row_at(HEADER,PHRASE_ROW,i)?;let key:&[u8]=&row[..16];
   if prior.is_some_and(|p:&[u8]|p>=key)||number(row,20)?==0||number(row,24)?as usize!=offset{return Err("E_INTEGRITY: original phrase table ordering or reference".into());}
   prior=Some(key);let count=number(row,28)?as usize;
   let end=offset.checked_add(count).filter(|e|*e<=features).ok_or("E_INTEGRITY: phrase feature extent")?;let mut pf=None;
   for j in offset..end{let feature=row_at(HEADER+PHRASE_ROW*phrases,FEATURE_ROW,j)?;let k=&feature[..16];if pf.is_some_and(|p:&[u8]|p>=k){return Err("E_INTEGRITY: phrase feature ordering".into());}pf=Some(k);}
   offset=end;
  }
  if offset!=features{return Err("E_INTEGRITY: phrase feature count".into());}
  let alpha=selected["alpha"].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_INTEGRITY: original phrase-boundary context weight")?;
  let threshold=selected["logitThreshold"].as_f64().filter(|v|v.is_finite()).ok_or("E_INTEGRITY: original phrase-boundary threshold")?;
  let minimum=selected["minimumFitPositives"].as_u64().and_then(|v|u32::try_from(v).ok()).filter(|v|*v>0).ok_or("E_INTEGRITY: original phrase-boundary support")?;
  Ok(Bank{phrases,features,assessment,alpha,threshold,minimum})
 }).as_ref().map_err(Clone::clone)
}
fn logit(p:f64)->f64{(p/(1.-p)).ln()}
fn normalize(text:&str)->Vec<String>{text.replace('_'," ").split_whitespace().map(str::to_lowercase).collect()}
fn rank_words(bank:&Bank,words:&[String],memory:u64,c:&AtomicBool)->Result<Vec<Value>>{
 let limit=memory.saturating_sub(MODEL_GRANT);if (words.len() as u64).saturating_mul(512)>limit{return Err("E_RESOURCE: original phrase-boundary token workspace".into());}
 let mut out=vec![];let mut resident=0u64;for start in 0..words.len(){cancelled(c)?;
  for end in start.saturating_add(2)..=words.len().min(start.saturating_add(6)){
   let phrase=words[start..end].join(" ");
   let Some(row)=bank.phrase(binary_key(&phrase))?else{continue;};
   let(negative,positive)=(row.negative,row.positive);
   if positive<bank.minimum{continue;}
   let prior=(positive as f64+0.5)/(positive as f64+negative as f64+2.);let lp=logit(prior);let mut local=0.;let mut support=0u64;
   let mut fs=vec![];if start>0{fs.push(format!("l:{}",words[start-1]));}
   if end<words.len(){fs.push(format!("r:{}",words[end]));}
   if start>1{fs.push(format!("ll:{}",words[start-2]));}
   if end+1<words.len(){fs.push(format!("rr:{}",words[end+1]));}
   if start>0&&end<words.len(){fs.push(format!("both:{} {}",words[start-1],words[end]));}
   for f in fs{if let Some([n,p])=bank.feature(&row,binary_key(&f))?{if (n as u64+p as u64)>=2{let post=(p as f64+4.*prior)/(n as f64+p as f64+4.);local+=logit(post)-lp;support+=1;}}}
   let score=lp+bank.alpha*local;
   if score<bank.threshold{continue;}
   let row=json!({"startToken":start,"endTokenExclusive":end,"normalizedPhrase":phrase,"score":score,"fitPositiveSpans":positive,"fitNegativeSpans":negative,"matchedContextFeatures":support,"meaningEstablished":false});
   resident=resident.saturating_add(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4);
   if resident>limit{return Err("E_RESOURCE: original phrase-boundary retained candidates".into());}out.push(row);
  }
 }Ok(out)
}
fn receipt(bank:&Bank,rows:Vec<Value>)->Value{
 json!({"schema":"asterion.control.original-phrase-boundary-hypotheses/1","modelSha256":bank.assessment["modelSha256"],"assessmentSha256":hash(ASSESSMENT.as_bytes()),"originalSourceArchiveSha256":bank.assessment["sourceArchiveSha256"],"sourcePartitionSha256":bank.assessment["sourcePartitionSha256"],
 "held":bank.assessment["held"],"heldBaseline":bank.assessment["heldBaseline"],"candidates":rows,"heldParametersUpdated":false,"externalModel":false,"meaningEstablished":false,"generalUnderstandingQualified":false})
}
fn sense_admission(memory:u64)->(u64,Option<u64>){
 let available=memory.saturating_sub(MODEL_GRANT);
 if available>=crate::phrase_sense::MEMORY.saturating_add(512<<10){(memory-crate::phrase_sense::MEMORY,Some(crate::phrase_sense::MEMORY))}else{(memory,None)}
}
fn attach_sense(row:&mut Value,words:&[String],memory:Option<u64>,c:&AtomicBool)->Result<()>{
 let a=row["startToken"].as_u64().ok_or("E_SOURCE: phrase sense candidate start")?as usize;
 let e=row["endTokenExclusive"].as_u64().ok_or("E_SOURCE: phrase sense candidate end")?as usize;
 row["sourceSenseHypotheses"]=if let Some(memory)=memory{
  match crate::phrase_sense::rank(words,a,e,memory,c){Ok(mut value)=>{
    // The full independent assessment remains retained in the model
    // receipt. Avoid repeating large metadata for each source candidate.
    if let Some(fields)=value.as_object_mut(){fields.remove("heldJoint");}value
   },Err(error)if error.starts_with("E_RESOURCE")=>json!({"state":"deferred","reason":"physical-memory-grant","detail":error,"meaningEstablished":false}),Err(error)=>return Err(error)}
 }else{json!({"state":"deferred","reason":"physical-memory-grant","meaningEstablished":false})};Ok(())
}
pub fn rank(tokens:&[String],memory:u64,c:&AtomicBool)->Result<Value>{
 let bytes=tokens.iter().map(|s|s.len()as u64).sum::<u64>();
 if bytes.saturating_mul(8)>memory.saturating_sub(MODEL_GRANT){return Err("E_RESOURCE: original phrase source token bytes".into());}
 let b=bank(memory)?;let words=tokens.iter().flat_map(|t|normalize(t)).collect::<Vec<_>>();let(working,sense)=sense_admission(memory);
 let mut rows=rank_words(b,&words,working,c)?;let mut output=0u64;for row in &mut rows{attach_sense(row,&words,sense,c)?;output=output.saturating_add(serde_json::to_vec(row).map_err(|e|e.to_string())?.len()as u64*4);if output>working.saturating_sub(MODEL_GRANT){return Err("E_RESOURCE: native phrase meaning evidence".into());}}Ok(receipt(b,rows))
}
pub fn annotate_graph(graph:&Value,original:&str,memory:u64,c:&AtomicBool)->Result<Value>{
 let b=bank(memory)?;let tokens=graph["tokens"].as_array().ok_or("E_SOURCE: original phrase-boundary graph tokens")?;
 if graph["originalSha256"]!=hash(original.as_bytes()){return Err("E_SOURCE: original phrase-boundary text identity".into());}
 let mut rows=vec![];let mut resident=0u64;let mut segments=vec![];let(working,sense)=sense_admission(memory);
 if let Some(parts)=graph["sentenceSegments"].as_array(){for part in parts{let count=part["tokenCount"].as_u64().unwrap_or(0)as usize;if count==0{continue;}let offset=part["tokenOffset"].as_u64().ok_or("E_SOURCE: phrase-boundary segment offset")?as usize;let end=offset.checked_add(count).ok_or("E_RESOURCE: phrase-boundary segment extent")?;segments.push((offset,end));}}
 else{segments.push((0,tokens.len()));}
 for (start,end) in segments{cancelled(c)?;let slice=tokens.get(start..end).ok_or("E_SOURCE: phrase-boundary segment extent")?;
  let mut words=vec![];let mut owners=vec![];
  for (i,t) in slice.iter().enumerate(){let surface=t["surface"].as_str().ok_or("E_SOURCE: phrase-boundary original token surface")?;
   for word in normalize(surface){words.push(word);owners.push(i);}}
  let candidates=rank_words(b,&words,working.saturating_sub(resident),c)?;
  for mut row in candidates{
   let a=row["startToken"].as_u64().ok_or("E_SOURCE: phrase candidate start")?as usize;let e=row["endTokenExclusive"].as_u64().ok_or("E_SOURCE: phrase candidate end")?as usize;
   let first=owners[a];let last=owners[e-1];
   // A parser token may represent multiple separate pieces. Preserve
   // exact source intervals only when candidate edges match token boundaries.
   if a>0&&owners[a-1]==first||e<owners.len()&&owners[e]==last{continue;}
   let from=slice[first]["byteSpan"][0].as_u64().ok_or("E_SOURCE: phrase byte start")?as usize;
   let to=slice[last]["byteSpan"][1].as_u64().ok_or("E_SOURCE: phrase byte end")?as usize;
   let source=original.get(from..to).ok_or("E_SOURCE: original phrase byte span")?;
   row["sourceSpan"]=json!([from,to]);row["originalSurface"]=json!(source);
   row["sourceTokenIds"]=json!(slice[first..=last].iter().map(|r|&r["id"]).collect::<Vec<_>>());
   row["sentenceTokenOffset"]=json!(start);attach_sense(&mut row,&words,sense,c)?;
   resident=resident.saturating_add(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4);
   if resident>working.saturating_sub(MODEL_GRANT){return Err("E_RESOURCE: original phrase-boundary graph evidence".into());}rows.push(row);
  }
 }Ok(receipt(b,rows))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn learned_phrase_hypotheses_preserve_original_source_and_unresolved_meaning(){
  let tokens=["We","can","of","course","continue","."].into_iter().map(str::to_owned).collect::<Vec<_>>();
  let r=rank(&tokens,32<<20,&AtomicBool::new(false)).unwrap();
  assert!(r["candidates"].as_array().unwrap().iter().any(|r|r["normalizedPhrase"]=="of course"&&r["startToken"]==2&&r["endTokenExclusive"]==4));
  assert_eq!(r["meaningEstablished"],false);assert!(r["held"]["precision"].as_f64().unwrap()>r["heldBaseline"]["precision"].as_f64().unwrap());
 }
}
