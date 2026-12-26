//! Reusable local requirement frames over exact original spans. Learned
//! structural token/semantic evidence is retained, but compound coordination
//! and role references are not forced to follow a single long parser clause.
//! The caller supplies an admitted action vocabulary; entity resolution uses
//! original concept evidence and rejects competitive hypotheses.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug)]pub(super) struct Word{pub word:String,pub a:usize,pub z:usize}
#[derive(Clone,Debug)]pub(super) struct Clause{pub words:Vec<Word>,pub a:usize,pub z:usize}
#[derive(Clone,Debug,Default)]pub(super) struct Evidence{pub labels:BTreeSet<String>,pub pos:BTreeSet<String>,pub raw:Vec<Value>}
pub(super) fn tokens(s:&str)->Vec<Word>{let mut out=vec![];let mut start=None;for(i,c)in s.char_indices(){if c.is_alphanumeric()||c=='_'{if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){out.push(Word{word:s[a..i].to_lowercase(),a,z:i});}}if let Some(a)=start{out.push(Word{word:s[a..].to_lowercase(),a,z:s.len()});}out}
fn overlap(span:&Value,a:usize,z:usize)->bool{span[0].as_u64().zip(span[1].as_u64()).is_some_and(|(x,y)|(x as usize)<z&&(y as usize)>a)}
pub(super) fn evidence(graph:&Value,a:usize,z:usize)->Evidence{let mut result=Evidence::default();for t in graph["sourceTokens"].as_array().into_iter().flatten().filter(|v|overlap(&v["originalSpan"],a,z)){if let Some(p)=t["partOfSpeech"].as_str(){result.pos.insert(p.into());}}
 let mut seen=BTreeSet::new();for clause in graph["candidateObligations"].as_array().into_iter().flatten(){for arg in clause["originalArgumentRoles"].as_array().into_iter().flatten().filter(|x|overlap(&x["originalSpan"],a,z)){let lexical=&arg["lexicalHypothesis"]["lexicalConcept"];if lexical["decisionMargin"].as_i64().unwrap_or(0)<=0{continue;}if seen.insert(json!([arg["originalSpan"],lexical["labels"]]).to_string()){for l in lexical["labels"].as_array().into_iter().flatten().filter_map(Value::as_str){result.labels.insert(l.into());}result.raw.push(json!({"originalSpan":arg["originalSpan"],"originalText":arg["originalText"],"originalStructuralRole":arg["role"],"lexicalConcept":lexical}));}}}result}
fn has_predicate(graph:&Value,w:&Word)->bool{let e=evidence(graph,w.a,w.z);
 // A coordinated noun misgrouped as a dependency-parser predicate must
 // not split a registration list. Actual verbal POS or lexical verb
 // evidence is required unless the domain-neutral action recognizer
 // already admitted the surface verb.
 let verbal=e.pos.contains("VERB")||e.pos.contains("AUX")||e.labels.iter().any(|x|x.starts_with("v."));
 verbal&&(graph["candidateObligations"].as_array().into_iter().flatten().any(|c|overlap(&c["predicateSpan"],w.a,w.z))||e.pos.contains("VERB"))}
fn coordinator(w:&str)->bool{matches!(w,"and"|"or"|"then"|"also"|"but"|"must"|"should"|"can"|"that"|"where")}
fn next_head(words:&[Word],i:usize,graph:&Value,known:impl Fn(&str)->bool)->bool{let mut skip=0;for w in words.iter().skip(i).take(4){if coordinator(&w.word)||matches!(w.word.as_str(),"please"|"then"|"also"){skip+=1;continue;}return known(&w.word)||has_predicate(graph,w)&&skip==0;}false}
fn emit(rows:&mut Vec<Clause>,mut p:Vec<Word>){while p.last().is_some_and(|w|coordinator(&w.word)){p.pop();}while p.first().is_some_and(|w|matches!(w.word.as_str(),"and"|"or"|"then"|"also"|"but")){p.remove(0);}if let (Some(a),Some(z))=(p.first(),p.last()){let(a,z)=(a.a,z.z);rows.push(Clause{words:p,a,z});}}
/// Commas inside nominal lists are not predicate boundaries; commas and
/// conjunctions introducing actual independent actions are. A parser label
/// may support a split but cannot discard the retained exact source words.
pub(super) fn segment(s:&str,words:&[Word],graph:&Value,known:impl Fn(&str)->bool+Copy)->Vec<Clause>{let mut rows=vec![];let mut part=vec![];for(i,w)in words.iter().enumerate(){let gap=if i==0{""}else{&s[words[i-1].z..w.a]};let decimal_gap=i>0&&gap=="."&&words[i-1].word.bytes().all(|b|b.is_ascii_digit())&&w.word.bytes().all(|b|b.is_ascii_digit());let sentence=!decimal_gap&&gap.chars().any(|c|matches!(c,'.'|';'|'!'|'?'|'\n'));let comma=gap.contains(',')&&next_head(words,i,graph,known);
 let coordinated=coordinator(&w.word)&&next_head(words,i+1,graph,known)&&part.iter().any(|p:&Word|known(&p.word)||has_predicate(graph,p));
 if (sentence||comma||coordinated)&&!part.is_empty(){emit(&mut rows,std::mem::take(&mut part));}part.push(w.clone());}emit(&mut rows,part);rows}
/// Split independent coordinated entity noun phrases inside one action frame.
pub(super) fn nominal_groups<'a>(objective:&str,words:&'a[Word])->Vec<&'a[Word]>{let mut out=vec![];let mut start=0;for(i,w)in words.iter().enumerate(){let comma=i>start&&objective[words[i-1].z..w.a].contains(',');if comma||matches!(w.word.as_str(),"and"|"or"){if i>start{out.push(&words[start..i]);}start=if matches!(w.word.as_str(),"and"|"or"){i+1}else{i};}}if start<words.len(){out.push(&words[start..]);}out}
pub(super) fn singular(w:&str)->String{if let Some(s)=w.strip_suffix("ies"){format!("{s}y")}else if w.ends_with("ss")||w.ends_with("us")||w.ends_with("is"){w.into()}else if w.ends_with("ches")||w.ends_with("shes")||w.ends_with("xes")||w.ends_with("sses"){w[..w.len()-2].into()}else if w.len()>3{w.strip_suffix('s').unwrap_or(w).into()}else{w.into()}}
fn informative(n:&str)->bool{n.starts_with("n.")&&!matches!(n,"n.ACT"|"n.STATE"|"n.COGNITION"|"n.COMMUNICATION"|"n.ATTRIBUTE"|"n.EVENT"|"n.RELATION"|"n.TIME"|"n.QUANTITY"|"n.OTHER")}
pub(super) fn role_profile(graph:&Value,a:usize,z:usize)->BTreeSet<String>{evidence(graph,a,z).labels.into_iter().filter(|s|informative(s)).collect()}
/// Resolve exact named role or a uniquely supported semantic coreference.
/// Broad category evidence is not asserted lexical equivalence. Competitors
/// remain explicit, so a generic noun never selects arbitrarily among two
/// similarly typed registered entities.
pub(super) fn resolve(words:&[Word],graph:&Value,entities:&BTreeMap<String,((usize,usize),BTreeSet<String>)>)->Option<(String,Value)>{
 let mut exact=BTreeSet::new();for i in 0..words.len(){for n in entities.keys(){let parts=n.split('_').collect::<Vec<_>>();if i+parts.len()<=words.len()&&parts.iter().enumerate().all(|(j,p)|if j+1==parts.len(){singular(&words[i+j].word)==*p}else{words[i+j].word==*p}){exact.insert(n.clone());}}}
 if exact.len()==1{let n=exact.into_iter().next().unwrap();return Some((n.clone(),json!({"basis":"exact registered source entity name","entityDeclarationSpan":[entities[&n].0.0,entities[&n].0.1],"referenceSpan":[words.first()?.a,words.last()?.z],"originalRoleHypothesis":true})));}if !exact.is_empty(){return None;}
 let mut matches=BTreeMap::<String,Vec<Value>>::new();for w in words{let e=evidence(graph,w.a,w.z);if !e.pos.iter().any(|p|matches!(p.as_str(),"NOUN"|"PROPN")){continue;}let profile=e.labels.iter().filter(|x|informative(x)).cloned().collect::<BTreeSet<_>>();if profile.is_empty(){continue;}
 for(n,(span,known))in entities{let common=profile.intersection(known).cloned().collect::<Vec<_>>();if !common.is_empty(){matches.entry(n.clone()).or_default().push(json!({"sourceReferenceSpan":[w.a,w.z],"sourceReferenceWord":w.word,"originalEntitySpan":[span.0,span.1],"learnedConceptAgreement":common,"actualOriginalSemanticEvidence":e.raw}));}}}
 if matches.len()!=1{return None;}let (n,rows)=matches.into_iter().next().unwrap();Some((n,json!({"basis":"unique source noun concept reference hypothesis","originalLearnedConceptEvidence":rows,"exactLexicalEquivalenceNotEstablished":true,"originalRoleHypothesis":true})))
}
