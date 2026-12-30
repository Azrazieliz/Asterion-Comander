//! Native contextual word-sense ranking fitted exclusively from original
//! source annotations, with document-disjoint calibration and held assessment.
//! Source concept ranking is not proof of an utterance, fact or intent.
use crate::{hash,Result};
use serde::Deserialize;
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},io::Read,sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
mod packed{include!("original-contextual-sense-parts.rs");}
mod transport;
pub use transport::{rank_foreign,annotate_foreign_graph};
const MANIFEST:&str=include_str!("../assets/original-contextual-sense-manifest.json");
const ASSESSMENT:&str=include_str!("../assets/original-contextual-sense-assessment.json");
const EXPANDED_ASSESSMENT:&str=include_str!("../assets/original-source-expanded-sense-assessment.json");
pub const SOURCE_ROOT:&str="original-contextual-sense:9315f7bbd0515b7e75dc51c915ab05da736346968d4466f9e93bba9f1eaf5cac";
static MANIFEST_VALUE:OnceLock<Result<Value>>=OnceLock::new();
fn manifest()->Result<&'static Value>{
 MANIFEST_VALUE.get_or_init(||{
  let v:Value=serde_json::from_str(MANIFEST).map_err(|e|e.to_string())?;
  let assessment:Value=serde_json::from_str(ASSESSMENT).map_err(|e|e.to_string())?;
  if v["schema"]!="asterion.control.original-contextual-sense-bank/1"||v["assessmentSha256"]!=hash(ASSESSMENT.as_bytes())||
     v["originalArchiveSha256"]!=assessment["originalArchiveSha256"]||v["lexicalArchiveSha256"]!=crate::lexical_knowledge::ORIGINAL_SHA256||
     v["partitionSha256"]!=assessment["partitionSha256"]||assessment["independentContextImprovement"]!=true||
     assessment["heldInputsUsedToFit"]!=false||assessment["heldParametersUpdated"]!=false||v["externalModel"]!=false||
     v["chosen"]!=assessment["chosen"]||v["parts"].as_array().is_none_or(|rows|rows.len()!=packed::PARTS.len()){
    return Err("E_INTEGRITY: original contextual sense assessment".into());
  }
  Ok(v)
 }).as_ref().map_err(Clone::clone)
}
static EXPANDED_VALUE:OnceLock<Result<Value>>=OnceLock::new();
fn expanded_assessment()->Result<&'static Value>{
 EXPANDED_VALUE.get_or_init(||{
  let v:Value=serde_json::from_str(EXPANDED_ASSESSMENT).map_err(|e|e.to_string())?;
  let original=manifest()?;
  if v["schema"]!="asterion.control.original-shared-concept-context-assessment/1"||v["incumbentSourceSha256"]!=original["modelSourceSha256"]||
     v["originalArchiveSha256"]!=original["originalArchiveSha256"]||v["partitionSha256"]!=original["partitionSha256"]||
     v["lexicalArchiveSha256"]!=crate::lexical_knowledge::ORIGINAL_SHA256||v["independentContextImprovement"]!=true||
     v["heldInputsUsedToFit"]!=false||v["heldParametersUpdated"]!=false||v["chosen"]["delta"]!=0.0||v["chosen"]["gamma"]!=0.0||
     v["heldRegression"][1]["correct"].as_u64().unwrap_or(0)<=v["heldRegression"][0]["correct"].as_u64().unwrap_or(u64::MAX){
     return Err("E_INTEGRITY: source-expanded contextual sense assessment".into());
  }
  Ok(v)
 }).as_ref().map_err(Clone::clone)
}
#[derive(Deserialize)]struct Sense{count:u32,features:BTreeMap<u64,u32>}
#[derive(Deserialize)]struct Lexeme{senses:BTreeMap<String,Sense>,feature_totals:BTreeMap<u64,u32>}
#[derive(Clone,Copy)]struct Param{alpha:f64,beta:f64}
fn feature(parts:&[&str])->u64{let mut h=14695981039346656037u64;for p in parts{for b in (p.len()as u64).to_le_bytes().iter().chain(p.as_bytes()){h=(h^*b as u64).wrapping_mul(1099511628211);}}h}
fn normalize(word:&str)->String{word.replace('_'," ").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn features(words:&[String],target:usize)->BTreeSet<u64>{
 let mut out=BTreeSet::new();let a=target.saturating_sub(6);let b=words.len().min(target.saturating_add(7));let normal=words.iter().map(|w|normalize(w)).collect::<Vec<_>>();
 for i in a..b{if i==target||normal[i].is_empty(){continue;}
  let w=normal[i].as_str();if w.chars().any(char::is_alphabetic){out.insert(feature(&["bag",w]));}
  let delta=i as isize-target as isize;if delta.abs()<=2{out.insert(feature(&["relative",&delta.to_string(),w]));}
 }
 if target>=2{out.insert(feature(&["left-pair",&normal[target-2],&normal[target-1]]));}
 if target+2<words.len(){out.insert(feature(&["right-pair",&normal[target+1],&normal[target+2]]));}
 if target>0&&target+1<words.len(){out.insert(feature(&["around",&normal[target-1],&normal[target+1]]));}
 out
}
fn ranks(lex:&Lexeme,features:&BTreeSet<u64>,p:Param)->Vec<Value>{
 let total=lex.senses.values().map(|s|s.count as u64).sum::<u64>()as f64;let k=lex.senses.len()as f64;
 if total==0.0{return vec![];}let mut values=vec![];
 for (label,sense) in &lex.senses{
  let prior=(sense.count as f64+0.5)/(total+0.5*k);let mut score=prior.ln();let mut support=0u64;
  if p.alpha!=0.0{for fid in features{let Some(&count)=lex.feature_totals.get(fid)else{continue;};
    let own=sense.features.get(fid).copied().unwrap_or(0)as f64;
    let contextual=(own+prior*p.beta)/(count as f64+p.beta);
    score+=p.alpha*(contextual/prior).ln();support+=1;
  }}
  values.push((label,score,prior,sense.count,support));
 }
 values.sort_by(|a,b|b.1.total_cmp(&a.1).then_with(||a.0.cmp(b.0)));
 values.into_iter().map(|(label,score,prior,count,support)|json!({"synset":label,"score":score,"fitPrior":prior,"fitAnnotations":count,"matchedContextFeatures":support})).collect()
}
/// The calibrated successor does not activate the experimental global
/// synset features (selected weight was zero). It instead combines the
/// incumbent context counts with the complete original lexical candidates.
fn expanded_ranks(lex:Option<&Lexeme>,source:&BTreeMap<String,usize>,features:&BTreeSet<u64>,p:Param,lambda:f64)->Vec<Value>{
 let mut ids=BTreeSet::<String>::new();ids.extend(source.keys().cloned());if let Some(lex)=lex{ids.extend(lex.senses.keys().cloned());}
 let source_mass=ids.iter().map(|id|1.0/(source.get(id).copied().unwrap_or(ids.len())as f64+1.0)).sum::<f64>();
 let local_total=ids.iter().map(|id|lex.and_then(|m|m.senses.get(id)).map_or(0,|s|s.count)as u64).sum::<u64>()as f64;
 let mut rows=vec![];
 for id in &ids{
   let sense=lex.and_then(|m|m.senses.get(id));let count=sense.map_or(0,|s|s.count);
   let source_prior=(1.0/(source.get(id).copied().unwrap_or(ids.len())as f64+1.0))/source_mass;
   let prior=(count as f64+lambda*source_prior)/(local_total+lambda);let mut score=prior.ln();let mut support=0u64;
   if let Some(lex)=lex{for f in features{if let Some(&total)=lex.feature_totals.get(f){
     let own=sense.and_then(|s|s.features.get(f)).copied().unwrap_or(0)as f64;
     let contextual=(own+prior*p.beta)/(total as f64+p.beta);score+=p.alpha*(contextual/prior).ln();support+=1;
   }}}
   rows.push((id,score,prior,count,support,source.get(id).copied()));
 }
 rows.sort_by(|a,b|b.1.total_cmp(&a.1).then_with(||a.0.cmp(b.0)));
 rows.into_iter().map(|(id,score,prior,count,support,ordinal)|json!({"synset":id,"score":score,"fitPrior":prior,"fitAnnotations":count,"matchedContextFeatures":support,"originalSenseOrdinal":ordinal,"sourceOnlyCandidate":count==0})).collect()
}
struct Cached{rows:BTreeMap<String,Lexeme>,estimated:u64,age:u64}
pub struct Bank{memory:u64,used:u64,age:u64,cache:BTreeMap<usize,Cached>,lexical:crate::lexical_knowledge::Bank}
impl Bank{
 pub fn new(memory:u64)->Self{Self{memory:memory/2,used:0,age:0,cache:BTreeMap::new(),lexical:crate::lexical_knowledge::Bank::new(memory/2)}}
 fn shard(&mut self,key:&str,cancel:&AtomicBool)->Result<&BTreeMap<String,Lexeme>>{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native contextual sense".into());}
  let id=Sha256::digest(key.as_bytes())[0]as usize%64;self.age=self.age.saturating_add(1);
  if !self.cache.contains_key(&id){
   let index=manifest()?;let row=&index["buckets"][id.to_string()];let number=|field:&str|row[field].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INTEGRITY: native contextual sense shard extent".to_owned());
   let part=number("part")?;let start=number("offset")?;let bytes=number("bytes")?;let raw=number("decodedBytes")?;
   let estimate=(raw as u64).saturating_mul(8).saturating_add(bytes as u64).saturating_add(512<<10);
   if estimate>self.memory{return Err(format!("E_RESOURCE: native contextual sense shard requires {estimate} bytes"));}
   while self.used.saturating_add(estimate)>self.memory{
    let Some(old)=self.cache.iter().min_by_key(|(_,r)|r.age).map(|(id,_)|*id)else{return Err("E_RESOURCE: contextual sense resident cache".into());};
    self.used=self.used.saturating_sub(self.cache.remove(&old).unwrap().estimated);
   }
   let data=packed::PARTS.get(part).and_then(|p|p.get(start..start.checked_add(bytes)?)).ok_or("E_INTEGRITY: contextual sense bytes")?;
   if row["sha256"]!=hash(data){return Err("E_INTEGRITY: contextual sense shard changed".into());}
   let mut plain=Vec::with_capacity(raw);flate2::read::GzDecoder::new(data).take(raw as u64+1).read_to_end(&mut plain).map_err(|e|e.to_string())?;
   if plain.len()!=raw{return Err("E_INTEGRITY: contextual sense decoded extent".into());}
   let rows:BTreeMap<String,Lexeme>=serde_json::from_slice(&plain).map_err(|e|e.to_string())?;
   self.used=self.used.saturating_add(estimate);self.cache.insert(id,Cached{rows,estimated:estimate,age:self.age});
  }
  let row=self.cache.get_mut(&id).unwrap();row.age=self.age;Ok(&row.rows)
 }
 pub fn rank(&mut self,lemma:&str,pos:&str,words:&[String],target:usize,cancel:&AtomicBool)->Result<Value>{self.rank_variant(lemma,pos,words,target,cancel,true)}
 pub fn rank_incumbent(&mut self,lemma:&str,pos:&str,words:&[String],target:usize,cancel:&AtomicBool)->Result<Value>{self.rank_variant(lemma,pos,words,target,cancel,false)}
 /// A linked source (for example the definition of the other participant
 /// in a comparison) contributes only bag features. It must not be inserted
 /// as fictitious neighboring tokens or treated as an independently settled
 /// interpretation of the current original expression. Compare the actual
 /// learned contribution against the exact local-context incumbent.
 pub fn rank_with_linked_source_context(&mut self,lemma:&str,pos:&str,words:&[String],target:usize,linked_words:&[String],cancel:&AtomicBool)->Result<Value>{
  if target>=words.len()||lemma.is_empty(){return Err("E_LEXICAL_INPUT: exact contextual word target".into());}
  let pos=match pos{"VERB"|"v"=>"v","NOUN"|"PROPN"|"n"=>"n","ADJ"|"a"|"s"=>"a","ADV"|"r"=>"r",_=>return Ok(json!({"state":"unresolved","reason":"not an annotated lexical part of speech"}))};
  let key=format!("{}\u{001f}{pos}",normalize(lemma));let idx=manifest()?;let param=Param{alpha:idx["chosen"]["alpha"].as_f64().ok_or("E_INTEGRITY: contextual alpha")?,beta:idx["chosen"]["beta"].as_f64().ok_or("E_INTEGRITY: contextual beta")?};
  let original=self.lexical.original_candidates(lemma,pos,cancel)?;let rows=self.shard(&key,cancel)?;let lex=rows.get(&key);
  let base_features=features(words,target);let mut added=BTreeMap::<u64,String>::new();
  for word in linked_words{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native linked source contextual meaning".into());}let normal=normalize(word);if normal.is_empty()||normal==normalize(lemma)||!normal.chars().any(char::is_alphabetic){continue;}let id=feature(&["bag",&normal]);if !base_features.contains(&id)&&lex.is_some_and(|l|l.feature_totals.contains_key(&id)){added.insert(id,normal);}}
  let mut augmented_features=base_features.clone();augmented_features.extend(added.keys().copied());
  let assessment=expanded_assessment()?;let lambda=assessment["chosen"]["lambda"].as_f64().filter(|v|*v>0.0).ok_or("E_INTEGRITY: source prior calibration")?;
  let base=expanded_ranks(lex,&original,&base_features,param,lambda);let mut augmented=expanded_ranks(lex,&original,&augmented_features,param,lambda);
  for row in &mut augmented{let id=row["synset"].as_str().unwrap_or("");let baseline=base.iter().find(|r|r["synset"]==id).and_then(|r|r["score"].as_f64());let contribution=row["score"].as_f64().zip(baseline).map(|(a,b)|a-b);
   let observed=lex.and_then(|m|m.senses.get(id));let supports=added.iter().filter_map(|(f,w)|{let n=observed.and_then(|r|r.features.get(f)).copied().unwrap_or(0);(n>0).then(||json!({"actualOriginalLinkedSourceWord":w,"actualLearnedOccurrenceCount":n,"actualLearnedAllSenseOccurrenceCount":lex.and_then(|r|r.feature_totals.get(f)).copied().unwrap_or(0)}))}).collect::<Vec<_>>();
   row["actualLocalContextScore"]=json!(baseline);row["actualLinkedSourceScoreContribution"]=json!(contribution);row["actualLinkedSourceFitEvidence"]=json!(supports);
  }
  Ok(json!({"schema":"asterion.control.linked-source-contextual-sense-proposals/1","state":if augmented.is_empty(){"unresolved"}else{"ranked-proposals"},"lemma":lemma,"pos":pos,"targetIndex":target,"actualExactLocalContextRankings":base,"actualLinkedSourceRankings":augmented,"actualLinkedBagFeaturesWithFitEvidence":added.values().collect::<Vec<_>>(),"actualOriginalModelSourceSha256":idx["modelSourceSha256"],"actualLinkedSourceContextQualificationEstablished":false,"actualOriginalOwnerSenseEstablished":false,"actualArtificialLocalRelativeFeaturesIntroduced":false,"externalModel":false}))
 }
 fn rank_variant(&mut self,lemma:&str,pos:&str,words:&[String],target:usize,cancel:&AtomicBool,expand:bool)->Result<Value>{
  if target>=words.len()||lemma.is_empty(){return Err("E_LEXICAL_INPUT: exact contextual word target".into());}
  let pos=match pos{"VERB"|"v"=>"v","NOUN"|"PROPN"|"n"=>"n","ADJ"|"a"|"s"=>"a","ADV"|"r"=>"r",_=>return Ok(json!({"state":"unresolved","reason":"not an annotated lexical part of speech"}))};
  let key=format!("{}\u{001f}{pos}",normalize(lemma));let idx=manifest()?;let param=Param{alpha:idx["chosen"]["alpha"].as_f64().ok_or("E_INTEGRITY: contextual alpha")?,beta:idx["chosen"]["beta"].as_f64().ok_or("E_INTEGRITY: contextual beta")?};
  let original=if expand{self.lexical.original_candidates(lemma,pos,cancel)?}else{BTreeMap::new()};
  let rows=self.shard(&key,cancel)?;let lex=rows.get(&key);let fs=features(words,target);
  let expanded=if expand{Some(expanded_assessment()?)}else{None};
  let rankings=if let Some(assessment)=expanded{let lambda=assessment["chosen"]["lambda"].as_f64().filter(|v|*v>0.0).ok_or("E_INTEGRITY: source prior calibration")?;expanded_ranks(lex,&original,&fs,param,lambda)}
    else{lex.map(|lex|ranks(lex,&fs,param)).unwrap_or_default()};
  Ok(json!({"schema":"asterion.control.original-contextual-sense-ranking/1","state":if rankings.is_empty(){"unresolved"}else{"ranked"},
    "lemma":lemma,"pos":pos,"targetIndex":target,"originalSurface":words[target],"rankings":rankings,"sourceRoot":SOURCE_ROOT,
    "originalArchiveSha256":idx["originalArchiveSha256"],"modelSourceSha256":idx["modelSourceSha256"],"assessmentSha256":idx["assessmentSha256"],
    "independentAggregateImprovement":true,"heldCorrectBaseline":expanded.map_or(idx["held"][0].clone(),|a|a["heldRegression"][0]["correct"].clone()),
    "heldCorrectCandidate":expanded.map_or(idx["held"][1].clone(),|a|a["heldRegression"][1]["correct"].clone()),"heldTotal":idx["heldTotal"],
    "sourceInventoryExpanded":expand,"sourceExpansionAssessmentSha256":expanded.map(|_|hash(EXPANDED_ASSESSMENT.as_bytes())),"globalContextModelActivated":false,
    "contextualMeaningEstablished":false,"heldParametersUpdated":false,"externalModel":false,"generalUnderstandingQualified":false}))
 }
}
pub fn rank(lemma:&str,pos:&str,words:&[String],target:usize,memory:u64,cancel:&AtomicBool)->Result<Value>{Bank::new(memory).rank(lemma,pos,words,target,cancel)}

/// Attach source-trained contextual sense hypotheses to the actual original
/// dependency graph. Each sentence retains its own context. Multiple lemma
/// candidates and unresolved tokens remain separate, not silently collapsed.
pub fn annotate_graph(model:&crate::StructureModel,graph:&Value,memory:u64,cancel:&AtomicBool)->Result<Value>{
    let nodes=graph["tokens"].as_array().ok_or("E_LEXICAL_INPUT: original dependency graph tokens")?;
    let ids=nodes.iter().enumerate().map(|(i,row)|row["id"].as_u64().map(|id|(id,i)).ok_or_else(||"E_LEXICAL_INPUT: source token identity".to_owned())).collect::<Result<BTreeMap<_,_>>>()?;
    if ids.len()!=nodes.len(){return Err("E_LEXICAL_INPUT: duplicate original token identity".into());}
    let mut groups=BTreeMap::<u64,Vec<usize>>::new();
    for (i,node) in nodes.iter().enumerate(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native contextual graph".into());}
        let mut id=node["id"].as_u64().unwrap();let mut seen=BTreeSet::new();
        loop{
            if !seen.insert(id){return Err("E_LEXICAL_INPUT: dependency cycle in original context".into());}
            let current=nodes.get(*ids.get(&id).ok_or("E_LEXICAL_INPUT: missing source dependency token")?).ok_or("E_LEXICAL_INPUT: original source dependency index")?;
            let parent=current["head"].as_u64().ok_or("E_LEXICAL_INPUT: original source dependency head")?;
            if parent==0{groups.entry(id).or_default().push(i);break;}id=parent;
        }
    }
    let mut bank=Bank::new(memory/2);let mut rows=vec![];let mut total=0u64;let mut ranked=0u64;let mut output_bytes=0u64;
    for (root,indices) in groups{
        let words=indices.iter().map(|&i|nodes[i]["surface"].as_str().unwrap_or("").to_owned()).collect::<Vec<_>>();
        for (target,&i) in indices.iter().enumerate(){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native contextual graph".into());}
            let token=&nodes[i];let pos=token["partOfSpeech"].as_str().unwrap_or("");
            if !matches!(pos,"NOUN"|"PROPN"|"VERB"|"ADJ"|"ADV"){continue;}
            total+=1;let surface=&words[target];let mut lemmas=BTreeSet::from([normalize(surface)]);
            if let Some(space)=&model.semantic{lemmas.extend(space.lemmas(surface));}
            let mut candidates=vec![];
            for lemma in lemmas{
                if lemma.is_empty(){continue;}
                let ranking=bank.rank(&lemma,pos,&words,target,cancel)?;
                if ranking["state"]=="ranked"{candidates.push(json!({"lemma":lemma,"rankings":ranking["rankings"]}));}
            }
            if !candidates.is_empty(){ranked+=1;}
            let row=json!({"sourceToken":token["id"],"sentenceRoot":root,"sourceSpan":token["byteSpan"],"originalSurface":surface,"partOfSpeech":pos,"lemmaCandidates":candidates,"contextualMeaningEstablished":false});
            output_bytes=output_bytes.saturating_add(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4);
            if output_bytes>memory/2{return Err(format!("E_RESOURCE: native contextual graph evidence requires {} bytes",output_bytes.saturating_mul(2)));}
            rows.push(row);
        }
    }
    rows.sort_by_key(|r|r["sourceToken"].as_u64().unwrap_or(0));
    let idx=manifest()?;
    Ok(json!({"schema":"asterion.control.original-contextual-sense-graph/1","sourceRoot":SOURCE_ROOT,"modelSourceSha256":idx["modelSourceSha256"],"assessmentSha256":idx["assessmentSha256"],
       "sourceTokenCount":nodes.len(),"lexicalTokens":total,"rankedTokens":ranked,"originalTokens":rows,"independentAggregateImprovement":true,
       "heldCorrectBaseline":expanded_assessment()?["heldRegression"][0]["correct"],"heldCorrectCandidate":expanded_assessment()?["heldRegression"][1]["correct"],"heldTotal":idx["heldTotal"],"sourceInventoryExpanded":true,"sourceExpansionAssessmentSha256":hash(EXPANDED_ASSESSMENT.as_bytes()),"contextualMeaningEstablished":false,"worldFactsAsserted":false,"externalModel":false}))
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn native_original_counts_rank_a_real_word_with_independent_assessment_identity(){
  let c=AtomicBool::new(false);let words=["The","bank","approved","the","loan","."].into_iter().map(str::to_owned).collect::<Vec<_>>();
  let r=rank("bank","NOUN",&words,1,64<<20,&c).unwrap();
  assert_eq!(r["state"],"ranked");assert_eq!(r["contextualMeaningEstablished"],false);assert!(r["rankings"].as_array().unwrap().len()>1);
  assert!(r["heldCorrectCandidate"].as_u64().unwrap()>r["heldCorrectBaseline"].as_u64().unwrap());
 }
}
