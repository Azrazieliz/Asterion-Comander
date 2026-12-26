//! Joint lattice of independently emitted grapheme and phonetic evidence.
//! Scores a complete candidate against both measured acoustic heads rather than
//! selecting a word only because its spelling or nearest phone string looks plausible.
use super::{phonetic_units,prefix_beam::PrefixBeam};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const NEG:f64=f64::NEG_INFINITY;
fn add(a:f64,b:f64)->f64{
 if a==NEG{return b;}if b==NEG{return a;}let m=a.max(b);m+((a-m).exp()+(b-m).exp()).ln()
}
fn probabilities(rows:&[Vec<f32>])->Result<Vec<Vec<f64>>,String>{
 if rows.is_empty(){return Err("E_JOINT_ACOUSTIC: no observed frames".into());}
 let width=rows[0].len();
 rows.iter().map(|row|{
  if row.len()!=width||width<2||row.iter().any(|v|!v.is_finite()){return Err("E_JOINT_ACOUSTIC: invalid observed head".into());}
  let max=row.iter().copied().fold(f32::NEG_INFINITY,f32::max)as f64;
  let z=max+row.iter().map(|x|(*x as f64-max).exp()).sum::<f64>().ln();
  Ok(row.iter().map(|x|*x as f64-z).collect())
 }).collect()
}
/// Exact CTC forward mass for one proposed literal sequence, including all
/// legal collapsed alignments and the mandatory blank between repeated labels.
fn sequence_mass(rows:&[Vec<f64>],tokens:&[usize])->f64{
 if tokens.is_empty()||rows.is_empty()||tokens.iter().any(|k|*k==0||*k>=rows[0].len()){return NEG;}
 if tokens.len()+tokens.windows(2).filter(|w|w[0]==w[1]).count()>rows.len(){return NEG;}
 let n=tokens.len()*2+1;
 let labels=(0..n).map(|i|if i%2==0{0}else{tokens[i/2]}).collect::<Vec<_>>();
 let skip=(0..n).map(|i|i>1&&labels[i]!=0&&labels[i]!=labels[i-2]).collect::<Vec<_>>();
 let mut before=vec![NEG;n];let mut after=vec![NEG;n];
 before[0]=rows[0][0];before[1]=rows[0][tokens[0]];
 for(t,row)in rows.iter().enumerate().skip(1){
  // A causal CTC path can move forward at most two expanded states
  // per actual frame. Exclude only states that are not reachable or
  // could never reach either terminal; all legal mass is preserved.
  after.fill(NEG);
  let remaining=rows.len()-1-t;
  let lower=(n-2).saturating_sub(remaining.saturating_mul(2));
  let upper=(t.saturating_mul(2)+1).min(n-1);
  if lower>upper{return NEG;}
  for i in lower..=upper{
   let mut mass=before[i];
   if i>0{mass=add(mass,before[i-1]);}
   if skip[i]{mass=add(mass,before[i-2]);}
   after[i]=mass+row[labels[i]];
  }
  std::mem::swap(&mut before,&mut after);
 }
 add(before[n-1],before[n-2])
}
fn index(labels:&[String],text:&str)->Option<Vec<usize>>{
 text.chars().map(|ch|labels.iter().position(|s|s.chars().eq(std::iter::once(ch))).filter(|n|*n!=0)).collect()
}
fn observations(rows:&[Vec<f32>],labels:&[String],samples:usize)->Result<Vec<(String,f64)>,String>{
 let mut beam=PrefixBeam::new(labels.len(),24,1024,1500,0)?;
 for (i,row)in rows.iter().enumerate(){
  let start=i*320;let end=(start+320).min(samples);
  beam.advance(&row.iter().map(|x|*x as f64).collect::<Vec<_>>(),start as u64,end as u64,end-start<320)?;
 }
 Ok(beam.finish()?.alternatives.into_iter().map(|r|(r.tokens.iter().map(|&i|labels[i].as_str()).collect(),r.log_mass)).collect())
}
fn norm(text:&str)->String{text.split_whitespace().collect::<Vec<_>>().join(" ")}
fn compatible_case(labels:&[String],text:&str)->Option<(String,Vec<usize>)>{
 for value in [text.to_owned(),text.to_ascii_uppercase(),text.to_ascii_lowercase()]{
  if let Some(ids)=index(labels,&value){return Some((value,ids));}
 }
 None
}
#[derive(Default)]
struct Origin{grapheme:bool,source_prior:bool,phone:bool,phone_approximation:bool,phone_sequences:BTreeSet<String>}
/// Cross-head candidate coverage is explicit. No arbitrary word prediction is
/// asserted as recognized; unknown spellings remain candidates from the char head.
pub(super) fn decode(chars:&[Vec<f32>],phones:&[Vec<f32>],char_labels:&[String],phone_labels:&[String],samples:usize,
 fit_words:&BTreeMap<String,u64>)->Result<Value,String>{
 decode_with_prior(chars,phones,char_labels,phone_labels,samples,fit_words,None)
}
pub(super) fn decode_with_prior(chars:&[Vec<f32>],phones:&[Vec<f32>],char_labels:&[String],phone_labels:&[String],samples:usize,
 fit_words:&BTreeMap<String,u64>,prior:Option<&super::source_language_decoder::SourceLanguageModel>)->Result<Value,String>{
 if chars.len()!=phones.len()||chars.len()!=samples.div_ceil(320)||samples==0{return Err("E_JOINT_ACOUSTIC: shared observed clock mismatch".into());}
 let cp=probabilities(chars)?;let pp=probabilities(phones)?;
 let char_obs=observations(chars,char_labels,samples)?;let phone_obs=observations(phones,phone_labels,samples)?;
 let mut candidates=BTreeMap::<String,Origin>::new();
 for (s,_)in &char_obs{
  let value=norm(s);
  if !value.is_empty(){candidates.entry(value.to_ascii_uppercase()).or_default().grapheme=true;}
 }
 // Include genuine dictionary variants of surviving phone paths. Homophones
 // compete on independent grapheme acoustics instead of being assigned by name.
 for (s,_)in &phone_obs{
  for (text,approximate) in phonetic_units::lexical_alternatives(s,fit_words,8)?{
   let value=norm(&text);
   if value.is_empty(){continue;}
   let r=candidates.entry(value.to_ascii_uppercase()).or_default();
   r.phone=true;r.phone_approximation|=approximate;
   // An approximate spelling cannot claim the observed wrong phone sequence
   // as its own pronunciation: rescore the dictionary-derived replacement.
   if !approximate{r.phone_sequences.insert(s.clone());}
  }
 }
 // The source-learned language prior participates during prefix search,
 // before acoustic candidate pruning, not merely after the old beam lost
 // alternatives. The raw dual-head frontier remains intact for comparison.
 const PRIOR_WEIGHT:f64=0.35;
 const INSERTION:f64=0.5;
 let original_proposed=candidates.len();
 let learned_frontier=if let Some(source)=prior{
  let logits=chars.iter().map(|r|r.iter().map(|x|*x as f64).collect::<Vec<_>>()).collect::<Vec<_>>();
  let proposal=source.decode_inventory(char_labels,1024,&logits,samples,PRIOR_WEIGHT,INSERTION)?;
  for r in proposal["rankedHypotheses"].as_array().into_iter().flatten(){
   let value=norm(r["hypothesis"].as_str().unwrap_or(""));
   if !value.is_empty(){candidates.entry(value.to_ascii_uppercase()).or_default().source_prior=true;}
  }
  Some(proposal)
 }else{None};
 let proposed=candidates.len();let mut ranked=vec![];let mut prior_ranked=vec![];let mut exact_phone_mass_cache=BTreeMap::<Vec<usize>,f64>::new();
 for (text,mut origin)in candidates{
  let Some((literal,character_ids))=compatible_case(char_labels,&text)else{continue;};
  let char_mass=sequence_mass(&cp,&character_ids);
  if !char_mass.is_finite(){continue;}
  if let Ok((derived,_))=phonetic_units::encode(&literal){origin.phone_sequences.insert(derived);}
  let best_phone=origin.phone_sequences.iter().filter_map(|s|index(phone_labels,s).map(|ids|{let mass=if let Some(v)=exact_phone_mass_cache.get(&ids){*v}else{let v=sequence_mass(&pp,&ids);exact_phone_mass_cache.insert(ids,v);v};(mass,s)})).filter(|r|r.0.is_finite()).max_by(|a,b|a.0.total_cmp(&b.0));
  let Some((phone_mass,phone_sequence))=best_phone else{continue;};
  // Both losses are observed on the same frame clock. The equal weighting is
  // a declared uncalibrated candidate; no evaluation reference influences it.
  let score=(char_mass+phone_mass)/(2.*chars.len()as f64);
  let base=json!({"hypothesis":literal,"graphemeLogMass":char_mass,"phoneLogMass":phone_mass,
   "phoneticSequence":phone_sequence,"jointLogMassPerFrame":score,"retainedGraphemeBeamOrigin":origin.grapheme,
   "retainedPhoneLexicalOrigin":origin.phone,"approximatePhoneLexicalOrigin":origin.phone_approximation});
  if let Some(source)=prior{if let Some(language)=source.sequence_log_probability(&character_ids){
   let combined=score+(PRIOR_WEIGHT*language+INSERTION*character_ids.len()as f64)/chars.len()as f64;
   let mut row=base.clone();row["sourceLanguageLogProbability"]=json!(language);row["sourcePriorJointScore"]=json!(combined);row["sourcePriorBeamOrigin"]=json!(origin.source_prior);prior_ranked.push((combined,row));
  }}
  // A new language-guided proposal cannot retroactively enter baseline.
  if origin.grapheme||origin.phone{ranked.push((score,base));}
 }
 ranked.sort_by(|a,b|b.0.total_cmp(&a.0).then_with(||a.1["hypothesis"].as_str().cmp(&b.1["hypothesis"].as_str())));
 let best=ranked.first().map(|x|&x.1);let margin=ranked.get(1).map(|r|ranked[0].0-r.0);
 prior_ranked.sort_by(|a,b|b.0.total_cmp(&a.0).then_with(||a.1["hypothesis"].as_str().cmp(&b.1["hypothesis"].as_str())));
 let prior_result=prior.map(|source|json!({"bestHypothesis":prior_ranked.first().and_then(|r|r.1["hypothesis"].as_str()),"jointlyScorableCandidates":prior_ranked.len(),"sourcePriorWeight":PRIOR_WEIGHT,"tokenInsertionScore":INSERTION,"actualFitLanguageEvidence":source.evidence(),"selectedFromObservedAcousticFrontier":true,"independentQualification":false,"candidateActivated":false,"alternatives":prior_ranked.into_iter().take(24).map(|r|r.1).collect::<Vec<_>>(),"sourcePriorPrefixSearch":learned_frontier.is_some()}));
 Ok(json!({"schema":"asterion.control.native-joint-source-acoustic-candidates/1","bestHypothesis":best.and_then(|v|v["hypothesis"].as_str()),
  "actualSharedFrames":chars.len(),"actualOriginalSamples":samples,"originalUniqueTextCandidates":original_proposed,"combinedFrontierUniqueTextCandidates":proposed,
  "jointlyScorableCandidates":ranked.len(),"jointMarginPerFrame":margin,"headWeighting":"equal uncalibrated",
  "bestGraphemeOnlyHypothesis":char_obs.first().map(|v|&v.0),"bestPhoneOnlyHypothesis":phone_obs.first().map(|v|&v.0),
  "alternatives":ranked.into_iter().take(32).map(|r|r.1).collect::<Vec<_>>(),"fitWordCount":fit_words.len(),
  "sourceLearnedLanguagePriorCandidate":prior_result,"uniqueExactPhoneAlignmentsScored":exact_phone_mass_cache.len(),"exactCtcReachabilityBandUsed":true,"goldTimingAvailable":false,"recognitionAcquired":false,"activationAuthorized":false,"externalModel":false}))
}

#[cfg(test)]
mod exact_band_tests{
 use super::*;
 fn dense_reference(rows:&[Vec<f64>],tokens:&[usize])->f64{
  if tokens.is_empty(){return NEG;}let n=tokens.len()*2+1;
  let label=|i:usize|if i%2==0{0}else{tokens[i/2]};
  let mut before=vec![NEG;n];before[0]=rows[0][0];before[1]=rows[0][tokens[0]];
  for row in &rows[1..]{
   let mut after=vec![NEG;n];
   for i in 0..n{let k=label(i);let mut mass=before[i];if i>0{mass=add(mass,before[i-1]);}
    if i>1&&k!=0&&k!=label(i-2){mass=add(mass,before[i-2]);}after[i]=mass+row[k];}
   before=after;
  }add(before[n-1],before[n-2])
 }
 #[test]fn reachable_band_preserves_exact_ctc_mass(){
  for n in 1..16{
   let logits=(0..n).map(|t|(0..4).map(|i|((t*13+i*7)%23)as f32/7.).collect::<Vec<_>>()).collect::<Vec<_>>();
   let rows=probabilities(&logits).unwrap();
   for ids in [vec![1],vec![1,1],vec![1,2],vec![3,1,1,2],vec![3,2,1,3,2]]{
    let old=dense_reference(&rows,&ids);let new=sequence_mass(&rows,&ids);
    assert_eq!(old,new,"frames {n} tokens {ids:?}");
   }
  }
 }
}
