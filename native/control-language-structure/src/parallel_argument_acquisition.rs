//! Learn bilingual participant-role correspondence from parallel ORIGINAL
//! document sentences, without assuming that two subjects/objects correspond.
//! First identify both participants independently by original dictionary
//! synset intersection or exact proper-name/number identity; only then
//! observe whether role order agrees or flips. Role labels are not anchors.
//! No predicate synonym rule, world fact or language activation is produced.
mod event_alignment;
use crate::{read_conllu,interlingual_bank,lexical_knowledge,Result,Sentence,Word};
use serde_json::{json,Value};use sha2::{Digest,Sha256};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn pos(w:&Word)->&str{w.tag.split('|').next().unwrap_or("")}
fn norm(s:&str)->String{s.to_lowercase().trim().replace('_'," ")}
fn docs(t:&str)->BTreeMap<String,String>{let mut out=BTreeMap::new();let mut doc="";for l in t.lines(){if let Some(d)=l.strip_prefix("# newdoc id = "){doc=d.trim();}else if let Some(id)=l.strip_prefix("# sent_id = "){if !doc.is_empty(){out.insert(id.trim().into(),doc.into());}}}out}
struct Frame{v:usize,arguments:[usize;2],pattern:String}
fn frames(s:&Sentence)->Vec<Frame>{
 let mut out=vec![];for (i,v) in s.words.iter().enumerate(){if pos(v)!="VERB"{continue;}let mut sub=vec![];let mut obj=vec![];
  for(j,w)in s.words.iter().enumerate().filter(|(_,w)|w.head==i+1){if matches!(pos(w),"NOUN"|"PROPN"|"NUM"|"PRON"){
   if matches!(w.relation.as_str(),"nsubj"|"nsubj:pass"){sub.push(j);}
   if matches!(w.relation.as_str(),"obj"|"obl:agent"){obj.push(j);}
  }}
  let([a],[b])=(sub.as_slice(),obj.as_slice())else{continue;};let pattern=format!("{}|{}",s.words[*a].relation,s.words[*b].relation);
  if !s.words.iter().any(|w|(w.head==*a+1||w.head==*b+1)&&w.relation=="conj"){out.push(Frame{v:i,arguments:[*a,*b],pattern});}
 }out
}
struct Sources{de:interlingual_bank::Bank,en:lexical_knowledge::Bank,mem:BTreeMap<(String,String,String),BTreeSet<String>>}
impl Sources{
 fn concepts(&mut self,language:&str,w:&Word,c:&AtomicBool)->Result<BTreeSet<String>>{
  let kind=match pos(w){"VERB"=>"VERB","NOUN"=>"NOUN",_=>return Ok(BTreeSet::new())};let key=(language.to_owned(),kind.to_owned(),norm(&w.lemma));if let Some(v)=self.mem.get(&key){return Ok(v.clone());}
  let ids:BTreeSet<String>=if language=="en"{self.en.original_candidates(&key.2,if kind=="VERB"{"v"}else{"n"},c)?.into_keys().collect()}
  else{let r=self.de.source_lemma_evidence(language,&key.2,Some(kind),c)?;r["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|x|x["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()};
  self.mem.insert(key,ids.clone());Ok(ids)
 }
 fn anchor(&mut self,foreign:&str,x:&Word,y:&Word,c:&AtomicBool)->Result<Option<Value>>{
  if matches!(pos(x),"PROPN"|"NUM")&&pos(x)==pos(y)&&!x.form.trim().is_empty()&&(norm(&x.form)==norm(&y.form)||(!x.lemma.is_empty()&&x.lemma!="_"&&norm(&x.lemma)==norm(&y.lemma))){
   return Ok(Some(json!({"basis":"exact-original-proper-name-or-number","sourceSpelling":x.form,"targetSpelling":y.form})));
  }
  let (l,r)=(self.concepts(foreign,x,c)?,self.concepts("en",y,c)?);let ids=l.intersection(&r).collect::<Vec<_>>();if ids.is_empty(){Ok(None)}else{Ok(Some(json!({"basis":"shared-original-lexical-concepts","sourceLemma":x.lemma,"targetLemma":y.lemma,"originalEnglishSynsetIds":ids,"independentContextSenseDisambiguation":false})))}
 }
}
fn lower(n:u64,total:u64)->f64{if total==0{return 0.;}let t=total as f64;let p=n as f64/t;let z=1.96;(p+z*z/(2.*t)-z*(p*(1.-p)/t+z*z/(4.*t*t)).sqrt())/(1.+z*z/t)}
pub fn acquire(foreign:&str,src:&str,eng:&str,provenance:&Value,memory:u64,c:&AtomicBool)->Result<Value>{
 if !matches!(foreign,"de"|"fr"|"ja")||memory<96<<20{return Err("E_RESOURCE: supported bilingual source and local memory grant required".into());}
 for(lang,text)in [(foreign,src),("en",eng)]{if provenance["sources"][lang]["completeSha256"]!=sha(text.as_bytes())||provenance["sources"][lang]["completeBytes"]!=text.len()||provenance["sources"][lang]["license"]!="CC-BY-SA-3.0"{return Err("E_SOURCE: original aligned source identity or attribution mismatch".into());}}
 let left=read_conllu(src,c)?;let right=read_conllu(eng,c)?;let (ld,rd)=(docs(src),docs(eng));let targets=right.sentences.iter().map(|s|(&s.source,s)).collect::<BTreeMap<_,_>>();
 if targets.len()!=right.sentences.len(){return Err("E_SOURCE: duplicate original parallel sentence identity".into());}
 let mut bank=Sources{de:interlingual_bank::Bank::new(memory/2),en:lexical_knowledge::Bank::new(memory/3),mem:BTreeMap::new()};
 // The original banks are sharded on the first SHA byte. Reading in corpus
 // order would decompress the same independent dictionary shards repeatedly.
 // A source-only inventory changes I/O order, not data, split or evidence.
 for(lang,corpus)in [(foreign,&left),("en",&right)]{
  let mut requested=BTreeMap::new();for sent in &corpus.sentences{let mut positions=event_alignment::document_tokens(sent);for frame in frames(sent){positions.extend([frame.v,frame.arguments[0],frame.arguments[1]]);}for at in positions{let token=&sent.words[at];if !matches!(pos(token),"VERB"|"NOUN"){continue;}let lemma=norm(&token.lemma);let bucket=Sha256::digest(lemma.as_bytes())[0]%64;requested.entry((bucket,lemma,pos(token))).or_insert(token);}}
  for(_,token)in requested{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original dictionary source inventory".into());}bank.concepts(lang,token,c)?;}
 }
 let mut seen=BTreeSet::new();let mut rows=vec![];let mut open_events=vec![];let mut aligned=0u64;let mut candidates=0u64;let mut verb_matched=0u64;let mut ambiguous=0u64;
 for a in &left.sentences{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native parallel role acquisition".into());}
  let Some(b)=targets.get(&a.source)else{continue;};let Some(doc)=ld.get(&a.source).filter(|v|Some(*v)==rd.get(&a.source))else{continue;};if !seen.insert(a.source.clone()){return Err("E_SOURCE: duplicate original parallel source".into());}aligned+=1;
  open_events.extend(event_alignment::align(foreign,a,b,doc,&mut bank,memory/8,c)?);
  let (af,bf)=(frames(a),frames(b));let mut pairs=vec![];
  for x in &af{for y in &bf{candidates+=1;let Some(verb)=bank.anchor(foreign,&a.words[x.v],&b.words[y.v],c)?else{continue;};verb_matched+=1;
   let mut matrix=vec![];for &i in &x.arguments{let mut row=vec![];for &j in &y.arguments{row.push(bank.anchor(foreign,&a.words[i],&b.words[j],c)?);}matrix.push(row);}
   let straight=matrix[0][0].is_some()&&matrix[1][1].is_some();let flip=matrix[0][1].is_some()&&matrix[1][0].is_some();if straight==flip{if straight{ambiguous+=1;}continue;}
   let perm=if straight{[0,1]}else{[1,0]};let witnesses=[0usize,1].iter().map(|&i|json!({"sourceToken":x.arguments[i]+1,"targetToken":y.arguments[perm[i]]+1,"independentAnchor":matrix[i][perm[i]]})).collect::<Vec<_>>();
   let row=json!({"document":doc,"sentence":a.source,"sourceTextSha256":sha(a.text.as_bytes()),"targetTextSha256":sha(b.text.as_bytes()),"sourcePredicate":a.words[x.v].lemma,"targetPredicate":b.words[y.v].lemma,"sourcePredicateToken":x.v+1,"targetPredicateToken":y.v+1,"predicateWitness":verb,"participantIdentityWitnesses":witnesses,"sourceRolePattern":x.pattern,"targetRolePattern":y.pattern,"permutation":perm});
   pairs.push((x.v,y.v,row));
  }}
  // A single role-bearing event may not be silently aligned to two events
  // in the translated passage even if some head concepts happen to overlap.
  let mut na=BTreeMap::new();let mut nb=BTreeMap::new();for(x,y,_)in &pairs{*na.entry(*x).or_insert(0)+=1;*nb.entry(*y).or_insert(0)+=1;}
  for(x,y,r)in pairs{if na[&x]==1&&nb[&y]==1{rows.push(r);}else{ambiguous+=1;}}
 }
 let mut fit=BTreeMap::<String,[u64;2]>::new();let mut hold=BTreeMap::<String,[u64;2]>::new();let mut docs_fit=BTreeMap::<String,BTreeSet<String>>::new();let mut docs_hold=BTreeMap::<String,BTreeSet<String>>::new();
 let mut entries_by=BTreeMap::<String,Vec<Value>>::new();
 for row in &rows{let key=format!("{} => {}",row["sourceRolePattern"].as_str().unwrap(),row["targetRolePattern"].as_str().unwrap());let document=row["document"].as_str().unwrap();let train=Sha256::digest(document.as_bytes())[0]%5!=0;
  let perm=usize::from(row["permutation"]==json!([1,0]));if train{fit.entry(key.clone()).or_default()[perm]+=1;docs_fit.entry(key.clone()).or_default().insert(document.into());}else{hold.entry(key.clone()).or_default()[perm]+=1;docs_hold.entry(key.clone()).or_default().insert(document.into());}
  entries_by.entry(key).or_default().push(json!({"fit":train,"originalWitness":row}));
 }
 let mut learned=vec![];for(key,n)in fit{let expected=usize::from(n[1]>n[0]);let frozen=n[0]!=n[1]&&n[expected]>=12&&docs_fit[&key].len()>=8&&lower(n[expected],n[0]+n[1])>=0.75;
  let h=hold.get(&key).copied().unwrap_or_default();let tested=frozen&&h[expected]>=12&&docs_hold.get(&key).is_some_and(|s|s.len()>=8)&&lower(h[expected],h[0]+h[1])>=0.75;
  learned.push(json!({"shapePair":key,"fitCountsIdentityReversed":n,"fitDocuments":docs_fit[&key].len(),"frozenBeforeHeldout":frozen,"proposedPermutation":if frozen{json!(if expected==0{[0,1]}else{[1,0]})}else{Value::Null},"heldoutCountsIdentityReversed":h,"heldoutDocuments":docs_hold.get(&key).map_or(0,BTreeSet::len),"heldoutLower95":lower(h[expected],h[0]+h[1]),"sourceSpanPatternIndependentlyCorroborated":tested,"witnesses":entries_by.get(&key)}));
 }
 let lexical=interlingual_bank::status()?;
 Ok(json!({"originalLexicalArgumentSources":{"sourceLanguage":foreign,"sourceDictionarySha256":lexical["languages"][foreign]["sourceSha256"],"originalEnglishArchiveSha256":lexical["originalEnglishArchiveSha256"],"sourcePackRevision":lexical["revision"]},"schema":"asterion.control.independently-anchored-parallel-argument-acquisition/1","sourceLanguage":foreign,"targetLanguage":"en","originalProvenance":provenance,"alignedSentences":aligned,"candidateFramePairs":candidates,"independentlyLinkedPredicatePairs":verb_matched,"ambiguousAlignmentsExcluded":ambiguous,"uniqueDoublyParticipantAnchoredPairs":rows.len(),"learnedStructuralPatterns":learned,"roleLabelsWereNotUsedAsIdentityAnchors":true, "openValencyEventAssignments":event_alignment::assessment(open_events,&rows,c)?,"bothParticipantIdentitiesRequired":true,"universalPredicateRoleCorrespondence":false,"actualContextSenseDisambiguation":false,"worldFactsAsserted":false,"productionActivation":false,"externalEffectsAuthorized":false}))
}
