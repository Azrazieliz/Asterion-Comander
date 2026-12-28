//! Original pronunciation-source acoustic units. No external speech model or
//! supplied acoustic timestamps. Derive label sequences from exact original
//! transcript words, preserving explicit unknown-word grapheme alternatives.
use super::scorer;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::OnceLock;
const DICT:&str=concat!(include_str!("../../assets/pronunciation-en/cmudict.dict.000"),include_str!("../../assets/pronunciation-en/cmudict.dict.001"));
const PHONE_SOURCE:&str=include_str!("../../assets/pronunciation-en/cmudict.phones");
const DICT_SHA:&str="81917843c7f44ce2b094ac63873c2c7a4cf802040792c455ba3ca406891c3d22";
const PHONES_SHA:&str="ffb588a5e55684723582c7256e1d2f9fadb130011392d9e59237c76e34c2cfd6";
const START:u32=0xe000;
const BOUNDARY:char='\u{e0ff}';
struct Lexicon{forward:BTreeMap<String,String>,stress:BTreeMap<String,Vec<u8>>,inverse:BTreeMap<String,Vec<String>>,phones:Vec<String>}
static LEXICON:OnceLock<Result<Lexicon,String>>=OnceLock::new();
fn bank()->Result<&'static Lexicon,String>{
 LEXICON.get_or_init(||{
  if scorer::sha256(DICT.as_bytes())!=DICT_SHA||scorer::sha256(PHONE_SOURCE.as_bytes())!=PHONES_SHA{return Err("E_CTC_LEXICON: original pronunciation source identity changed".into())}
  let phones=PHONE_SOURCE.lines().filter_map(|x|x.split_whitespace().next().map(str::to_owned)).collect::<Vec<_>>();
  if phones.len()!=39||phones.iter().collect::<BTreeSet<_>>().len()!=phones.len(){return Err("E_CTC_LEXICON: original phone inventory changed".into())}
  let index=phones.iter().enumerate().map(|(i,p)|(p.as_str(),char::from_u32(START+i as u32).unwrap())).collect::<BTreeMap<_,_>>();
  let mut forward=BTreeMap::new();let mut stress=BTreeMap::new();let mut inverse=BTreeMap::<String,Vec<String>>::new();
  for line in DICT.lines(){
   let mut words=line.split_whitespace();let Some(word)=words.next()else{continue};if word.starts_with('#')||word.starts_with(';'){continue;}
   let word=word.rsplit_once('(').filter(|(_,end)|end.ends_with(')')&&end[..end.len()-1].bytes().all(|c|c.is_ascii_digit())).map(|(w,_)|w).unwrap_or(word).to_ascii_uppercase();
   let mut sequence=String::new();let mut stresses=vec![];let mut valid=true;
   for phone in words{if phone.starts_with('#'){break}let base=phone.trim_end_matches(|c:char|c.is_ascii_digit());if let Some(c)=index.get(base){sequence.push(*c);stresses.push(phone[base.len()..].parse::<u8>().ok().filter(|v|*v<=2).unwrap_or(3));}else{valid=false;break;}}
   if !valid||sequence.is_empty()||word.is_empty(){continue;}
   if !forward.contains_key(&word){forward.insert(word.clone(),sequence.clone());stress.insert(word.clone(),stresses);}
   let variants=inverse.entry(sequence).or_default();if !variants.contains(&word){variants.push(word);}
  }
  if forward.len()<100_000{return Err("E_CTC_LEXICON: original dictionary extent incomplete".into())}
  for v in inverse.values_mut(){v.sort();}
  Ok(Lexicon{forward,stress,inverse,phones})
 }).as_ref().map_err(Clone::clone)
}
pub(super) fn contract()->Value{json!({"origin":"https://github.com/cmusphinx/cmudict","revision":"74790861f652b15e4ac49015a90074ad62a27690","dictionarySha256":DICT_SHA,"phonesSha256":PHONES_SHA,"labelUnit":"source-derived ARPAbet phone identity; lexical stress projection; explicit word-interval separator; exact grapheme fallback for unavailable pronunciation","pronunciationSelection":"first original source variant for fit; all source variants for lexical decode","lexicalPrior":"derived counts from admitted fit transcripts only","noAcousticTimingInvented":true,"externalModel":false})}
pub(super) fn words(text:&str)->impl Iterator<Item=String>+'_ {text.split_whitespace().map(str::to_ascii_uppercase)}
pub(super) fn encode(text:&str)->Result<(String,Value),String>{
 let lex=bank()?;let mut labels=String::new();let mut phone_words=0;let mut fallback=0;let mut count=0;
 for original in text.split_whitespace(){
  if count>0{labels.push(BOUNDARY);}count+=1;let upper=original.to_ascii_uppercase();
  if let Some(seq)=lex.forward.get(&upper){labels.push_str(seq);phone_words+=1;}
  else{if original.chars().any(|c|c.is_control()||(START..=BOUNDARY as u32).contains(&(c as u32))){return Err("E_CTC_LEXICON: unsupported original grapheme extent".into())}labels.push_str(original);fallback+=1;}
 }
 if count==0{return Err("E_CTC_LEXICON: original transcript contains no lexical units".into())}
 Ok((labels.clone(),json!({"originalTranscriptSha256":scorer::sha256(text.as_bytes()),"derivedLabelSha256":scorer::sha256(labels.as_bytes()),"originalWordCount":count,"sourcePronunciationWords":phone_words,"exactGraphemeFallbackWords":fallback,"sourceDictionarySha256":DICT_SHA,"goldTimingAvailable":false})))
}
/// Complete original first lexical variant, including source stress.
pub(super) fn source_pronunciation(word:&str)->Result<Option<(Vec<(String,u8)>,String)>,String>{
 let lex=bank()?;let key=word.to_ascii_uppercase();let Some(labels)=lex.forward.get(&key)else{return Ok(None);};
 let stress=lex.stress.get(&key).ok_or("E_PRONUNCIATION: source stress inventory missing")?;
 if labels.chars().count()!=stress.len(){return Err("E_PRONUNCIATION: source stress extent changed".into());}
 let phones=labels.chars().zip(stress.iter()).map(|(c,stress)|(lex.phones[(c as u32-START)as usize].clone(),*stress)).collect();
 Ok(Some((phones,DICT_SHA.into())))
}
pub(super) fn phone_name(c:char)->Result<Option<String>,String>{
 let lex=bank()?;Ok(if is_phone(c){Some(lex.phones[(c as u32-START)as usize].clone())}else{None})
}
pub(super) fn is_phone(c:char)->bool{(START..START+39).contains(&(c as u32))}
/// Source dictionary exact phone-prefix access. The ordered inverse index
/// permits compositional lexical segmentation without another large trie or
/// requiring any word to occur in an acoustic fitting transcript.
pub(super) fn source_phone_prefix(sequence:&str)->Result<(bool,Vec<(String,Option<Vec<u8>>)>),String>{
 let lex=bank()?;
 let reachable=lex.inverse.range(sequence.to_owned()..).next().is_some_and(|(key,_)|key.starts_with(sequence));
 let words=lex.inverse.get(sequence).into_iter().flatten().map(|word|{
  let stress=lex.forward.get(word).filter(|p|p.as_str()==sequence).and_then(|_|lex.stress.get(word)).cloned();(word.clone(),stress)
 }).collect();Ok((reachable,words))
}
fn edit_one(a:&str,b:&str)->bool{
 let a=a.chars().collect::<Vec<_>>();let b=b.chars().collect::<Vec<_>>();
 if a.len().abs_diff(b.len())>1{return false}
 let mut i=0;let mut j=0;let mut edits=0;
 while i<a.len()&&j<b.len(){if a[i]==b[j]{i+=1;j+=1;continue;}edits+=1;if edits>1{return false}if a.len()==b.len(){i+=1;j+=1;}else if a.len()>b.len(){i+=1;}else{j+=1;}}
 edits+(a.len()-i)+(b.len()-j)==1
}
#[derive(Clone,Debug)]
pub(super) struct Decoded{pub text:String,pub unresolved:usize,pub approximate:usize,pub words:usize,pub evidence:Value}
fn rank(options:&[String],prior:&BTreeMap<String,u64>)->(Option<String>,bool){
 if options.len()==1{return (Some(options[0].clone()),false)}
 let mut rows=options.iter().map(|w|(prior.get(w).copied().unwrap_or(0),w)).collect::<Vec<_>>();rows.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(b.1)));
 if rows.first().is_some_and(|x|x.0>0&&rows.get(1).is_none_or(|y|y.0<x.0)){(Some(rows[0].1.clone()),false)}else{(None,true)}
}
/// Exact closed-segment decoding for live acoustic constituent composition.
/// No edit-distance prediction is performed on incomplete or unrecognized
/// phone sequences; exact homophones remain counted rather than invented.
pub(super) fn exact_segment(segment:&str,prior:&BTreeMap<String,u64>)->Result<Option<(String,usize)>,String>{
 let lex=bank()?;
 if segment.is_empty()||segment.chars().any(char::is_whitespace){return Ok(None);}
 if segment.chars().all(|c|!is_phone(c)&&!c.is_control()&&c!=BOUNDARY){return Ok(Some((segment.to_owned(),1)));}
 if !segment.chars().all(is_phone){return Ok(None);}
 let Some(options)=lex.inverse.get(segment)else{return Ok(None);};
 let(selected,_)=rank(options,prior);Ok(selected.map(|w|(w,options.len())))
}
pub(super) fn decode(labels:&str,prior:&BTreeMap<String,u64>)->Result<Decoded,String>{
 let lex=bank()?;let mut words=vec![];let mut evidence=vec![];let mut unresolved=0;let mut approximate=0;
 for segment in labels.split(BOUNDARY).filter(|x|!x.is_empty()){
  if segment.chars().all(|c|!is_phone(c)&&!c.is_control()){
   words.push(segment.to_owned());evidence.push(json!({"mode":"actual-grapheme-emission","word":segment}));continue;
  }
  if !segment.chars().all(is_phone){words.push("?".into());unresolved+=1;continue;}
  let phone_names=segment.chars().map(|c|lex.phones[(c as u32-START)as usize].clone()).collect::<Vec<_>>();
  if let Some(options)=lex.inverse.get(segment){
   let (word,ambiguous)=rank(options,prior);let selected=word.unwrap_or_else(||"?".into());if ambiguous{unresolved+=1;}
   evidence.push(json!({"mode":"exact-source-pronunciation","phones":phone_names,"originalLexicalAlternatives":options,"selected":selected,"ambiguous":ambiguous,"sourceDictionarySha256":DICT_SHA}));words.push(selected);continue;
  }
  // One-edit alternatives are searched only among words actually observed
  // in authorized fit text, not an unrestricted hallucinated dictionary
  // completion. They remain approximate and cannot establish acceptance.
  let mut near=Vec::new();for word in prior.keys(){if lex.forward.get(word).is_some_and(|p|edit_one(segment,p)){near.push(word.clone());}}
  let (word,_)=rank(&near,prior);let selected=word.unwrap_or_else(||"?".into());if selected=="?"{unresolved+=1;}else{approximate+=1;}
  evidence.push(json!({"mode":"bounded-fit-lexical-edit-hypothesis","phones":phone_names,"alternatives":near,"selected":selected,"sourceDictionarySha256":DICT_SHA}));words.push(selected);
 }
 Ok(Decoded{text:words.join(" "),unresolved,approximate,words:words.len(),evidence:json!({"wordEvidence":evidence,"unresolvedWords":unresolved,"approximateWords":approximate,"originalLexicalIdentityNotEstablishedFromAmbiguousPhones":true,"sourceDictionarySha256":DICT_SHA})})
}

/// Derive a bounded lexical lattice from an observed phone beam. Exact variants
/// retain homophones for independent char-head discrimination. Near variants
/// originate only in the actual fit vocabulary and are explicitly approximate.
pub(super) fn lexical_alternatives(labels:&str,prior:&BTreeMap<String,u64>,width:usize)->Result<Vec<(String,bool)>,String>{
 let lex=bank()?;let width=width.clamp(1,16);let mut paths=vec![(String::new(),false,0f64)];
 for segment in labels.split(BOUNDARY).filter(|x|!x.is_empty()){
  let mut words=vec![];
  if segment.chars().all(|c|!is_phone(c)&&!c.is_control()){words.push((segment.to_ascii_uppercase(),false));}
  else if segment.chars().all(is_phone){
   if let Some(options)=lex.inverse.get(segment){words.extend(options.iter().cloned().map(|w|(w,false)));}
   else{words.extend(prior.keys().filter(|w|lex.forward.get(*w).is_some_and(|p|edit_one(segment,p))).cloned().map(|w|(w,true)));}
  }
  if words.is_empty(){return Ok(vec![]);}
  words.sort_by(|a,b|prior.get(&b.0).unwrap_or(&0).cmp(prior.get(&a.0).unwrap_or(&0)).then(a.0.cmp(&b.0)));
  words.truncate(width);
  let mut next=vec![];
  for (prefix,approx,score) in &paths{for (word,near)in &words{
   let value=if prefix.is_empty(){word.clone()}else{format!("{prefix} {word}")};
   if value.len()>1024{continue;}
   let mass=((*prior.get(word).unwrap_or(&0)as f64)+1.).ln()-if *near{2.}else{0.};
   next.push((value,*approx||*near,*score+mass));
  }}
  next.sort_by(|a,b|b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));next.dedup_by(|a,b|a.0==b.0);next.truncate(width);paths=next;
 }
 Ok(paths.into_iter().filter(|v|!v.0.is_empty()).map(|(text,near,_)|(text,near)).collect())
}
