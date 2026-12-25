//! Offline source acquisition; no service or pretrained language model.
//! Process each original conversation independently without materializing
//! the JSON tree of the complete corpus in memory.
use control_language_structure::question_information::{self as qi,Example};
use serde::de::{Deserializer as _,Visitor,SeqAccess,Error as _};use serde_json::{json,Value};use std::{fmt,collections::{BTreeMap,BTreeSet},env,fs::{self,File},io::{self,BufReader,Read,Write}};use sha2::{Sha256,Digest};
struct Source<R>{r:R,h:Sha256,n:u64}
impl<R:Read> Read for Source<R>{fn read(&mut self,d:&mut[u8])->io::Result<usize>{let n=self.r.read(d)?;self.n+=n as u64;if self.n>64<<20{return Err(io::Error::new(io::ErrorKind::InvalidData,"original source exceeds bound"));}self.h.update(&d[..n]);Ok(n)}}
fn exact(text:&str,s:&Value)->bool{let(Some(a),Some(b),Some(raw))=(s["start_index"].as_u64(),s["end_index"].as_u64(),s["text"].as_str())else{return false;};if b<=a||b>8192||raw.trim().is_empty(){return false;}if text.get(a as usize..b as usize)==Some(raw){return true;}let endpoints=text.char_indices().map(|(i,_)|i).chain(std::iter::once(text.len())).collect::<Vec<_>>();endpoints.get(a as usize).zip(endpoints.get(b as usize)).and_then(|(a,b)|text.get(*a..*b))==Some(raw)}
struct Corpus{rows:Vec<Example>,ids:BTreeSet<String>,duplicates:BTreeSet<String>,original_episodes:usize,domains:BTreeMap<String,usize>,turns:usize,paired:usize,multiple:usize,rejected_spans:usize}
struct Stream<'a>(&'a mut Corpus);
impl<'de>Visitor<'de> for Stream<'_>{type Value=();fn expecting(&self,f:&mut fmt::Formatter)->fmt::Result{f.write_str("array of original Taskmaster conversations")}
 fn visit_seq<A:SeqAccess<'de>>(self,mut seq:A)->Result<(),A::Error>{let c=self.0;
 while let Some(d)=seq.next_element::<Value>()?{let id=d["conversation_id"].as_str().ok_or_else(||A::Error::custom("missing original conversation ID"))?;
  c.original_episodes+=1;if !c.ids.insert(id.to_owned()){c.duplicates.insert(id.to_owned());}if c.original_episodes>20000{return Err(A::Error::custom("excessive original conversation identities"));}
  let instruction=d["instruction_id"].as_str().ok_or_else(||A::Error::custom("missing original instruction"))?;let domain=instruction.rsplit_once('-').filter(|(_,end)|end.parse::<u32>().is_ok()).map(|r|r.0).unwrap_or(instruction);
  *c.domains.entry(domain.to_owned()).or_default()+=1;let u=d["utterances"].as_array().ok_or_else(||A::Error::custom("missing original utterances"))?;c.turns+=u.len();if u.len()>4096{return Err(A::Error::custom("single conversation too long"));}
  for pair in u.windows(2){let q=&pair[0];let a=&pair[1];if q["speaker"]!="ASSISTANT"||a["speaker"]!="USER"{continue;}let(Some(qt),Some(at),Some(qi),Some(ai))=(q["text"].as_str(),a["text"].as_str(),q["index"].as_u64(),a["index"].as_u64())else{continue;};
   if ai!=qi+1||qt.len()>2048||at.len()>4096||qt.matches('?').count()!=1||!qt.trim_end().ends_with('?'){continue;}c.paired+=1;let mut labels=BTreeSet::new();let mut bad=false;
   for span in a["segments"].as_array().into_iter().flatten(){if !exact(at,span){bad=true;c.rejected_spans+=1;continue;}
    for annotation in span["annotations"].as_array().into_iter().flatten(){if let Some(label)=annotation["name"].as_str(){let parts=label.split('.').collect::<Vec<_>>();if parts.len()>=3&&!parts[1].is_empty(){labels.insert(parts[1].to_owned());}}}}
   if bad||labels.len()!=1{if labels.len()>1{c.multiple+=1;}continue;}c.rows.push(Example{episode:id.to_owned(),domain:domain.to_owned(),turn:qi as usize,question:qt.to_owned(),role:labels.into_iter().next().unwrap()});
  }
 }Ok(())}}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args=env::args().skip(1).collect::<Vec<_>>();let [original,provenance,held_domain,output,assessment]=args.as_slice()else{return Err("usage: original-woz.json source-provenance.json held-domain model.json.gz assessment.json".into());};
 let meta:Value=serde_json::from_slice(&fs::read(provenance)?)?;let mut stream=Source{r:File::open(original)?,h:Sha256::new(),n:0};let mut c=Corpus{rows:vec![],ids:BTreeSet::new(),duplicates:BTreeSet::new(),original_episodes:0,domains:BTreeMap::new(),turns:0,paired:0,multiple:0,rejected_spans:0};
 {let mut d=serde_json::Deserializer::from_reader(BufReader::new(&mut stream));(&mut d).deserialize_seq(Stream(&mut c))?;d.end()?;}
 if meta["sha256"]!=format!("{:x}",stream.h.finalize())||meta["bytes"].as_u64()!=Some(stream.n)||meta["license"]!="CC-BY-4.0"||meta["externalModel"]!=false{return Err("Original source hash, licence or extent differs".into());}
 c.rows.retain(|r|!c.duplicates.contains(&r.episode));
 let (m,mut ev)=qi::fit(&c.rows,meta,held_domain)?;let mut gzip=flate2::write::GzEncoder::new(File::create(output)?,flate2::Compression::default());serde_json::to_writer(&mut gzip,&m)?;gzip.finish()?.flush()?;
 ev["originalInput"]=json!({"originalEpisodes":c.original_episodes,"distinctEpisodeIds":c.ids.len(),"allDuplicateIdsExcludedFromAllSplits":c.duplicates,"speakerTurns":c.turns,"originalDomainCounts":c.domains,"questionToIndependentSpeakerPairs":c.paired,"multiRolePairsNotCollapsed":c.multiple,"invalidOriginalSourceSpansRejected":c.rejected_spans,"allUnambiguousOriginalRolePairs":c.rows.len()});fs::write(assessment,serde_json::to_vec_pretty(&ev)?)?;
 println!("originals {} episodes, {} linked questions; model {}",c.ids.len(),c.rows.len(),m.revision);for g in ["otherOriginalHeldoutEpisodes","unseenDomainOriginalEpisodes"]{let r=&ev[g];println!("{g}: eligible {} top1 {} admitted {} correct-admitted {} novel {} correct-novel {}",r["allEligibleOriginalPairs"],r["allTop1Correct"],r["selectivelyAccepted"],r["correctAccepted"],r["acceptedPreviouslyUnseen"],r["correctAcceptedPreviouslyUnseen"]);}Ok(())
}
