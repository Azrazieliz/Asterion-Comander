//! Independent bilingual lexical correspondence acquisition from original
//! aligned source sentences. No lexical translation pairs are supplied: the
//! native learner aligns unique dependency-role paths and freezes recurring
//! statistically supported correspondences before unseen document replay.
//! These are source-alignment hypotheses, not unconditional lexical truth.
use super::{read_conllu,Result,Sentence};use serde_json::{json,Value};use sha2::{Digest,Sha256};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const SCHEMA:&str="asterion.control.parallel-role-lexical-acquisition/1";
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
pub(super) fn docs(text:&str)->BTreeMap<String,String>{let mut current=String::new();let mut out=BTreeMap::new();for line in text.lines(){if let Some(v)=line.strip_prefix("# newdoc id = "){current=v.trim().into();}else if let Some(v)=line.strip_prefix("# sent_id = "){if !current.is_empty(){out.insert(v.trim().into(),current.clone());}}}out}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]pub(super) struct Lexeme{pub(super) lemma:String,pub(super) pos:String}
impl Lexeme{fn key(&self)->String{json!([self.lemma,self.pos]).to_string()}}
pub(super) fn lexical(word:&super::Word)->Option<Lexeme>{let pos=word.tag.split('|').next()?;if !matches!(pos,"VERB"|"NOUN"|"ADJ"|"ADV")||word.lemma=="_"||word.lemma.is_empty()||!word.lemma.chars().any(char::is_alphabetic){return None;}Some(Lexeme{lemma:word.lemma.to_lowercase(),pos:pos.into()})}
/// Unique source paths are aligned by role hierarchy, not token positions or
/// matching character spelling. Repeated sibling slots remain unresolved.
fn path_for(s:&Sentence,i:usize)->Option<String>{
 let lex=lexical(s.words.get(i)?)?;let mut at=i;let mut path=vec![];let mut seen=BTreeSet::new();
 loop{if !seen.insert(at){return None;}let node=s.words.get(at)?;let coarse=node.relation.split(':').next().unwrap_or(&node.relation);if excluded_role(coarse){return None;}path.push(coarse);if node.head==0{break;}if node.head>s.words.len(){return None;}at=node.head-1;}
 path.reverse();Some(format!("{}:{}",path.join("/"),lex.pos))
}
fn excluded_role(role:&str)->bool{matches!(role,"punct"|"fixed"|"flat"|"compound"|"aux"|"cop"|"case"|"det"|"dep"|"list"|"reparandum")}
fn source_frame(s:&Sentence,i:usize)->Vec<String>{
 let mut frame=s.words.iter().filter(|w|w.head==i+1).filter_map(|w|{let role=w.relation.split(':').next()?;let pos=w.tag.split('|').next()?;(!excluded_role(role)&&!role.is_empty()&&!pos.is_empty()&&pos!="_").then(||format!("{role}:{pos}"))}).collect::<Vec<_>>();frame.sort();frame
}
pub(super) fn slots(s:&Sentence)->BTreeMap<String,Lexeme>{
 unique_context_slots(s).into_iter().map(|(path,(lex,_))|(path,lex)).collect()
}
fn unique_context_slots(s:&Sentence)->BTreeMap<String,(Lexeme,Vec<String>)>{
 let mut all=BTreeMap::<String,Vec<(Lexeme,Vec<String>)>>::new();for(i,w)in s.words.iter().enumerate(){let Some(lex)=lexical(w)else{continue;};let Some(path)=path_for(s,i)else{continue;};all.entry(path).or_default().push((lex,source_frame(s,i)));}
 all.into_iter().filter_map(|(slot,rows)|{if rows.len()==1{Some((slot,rows.into_iter().next().unwrap()))}else{None}}).collect()
}
/// Exact current native grammar witness uses the same productive path/frame
/// representation as original parallel source acquisition. No translation
/// or predicate meaning is inferred here.
pub fn current_structural_context(nodes:&[Value],root:u64)->Option<Value>{
 let mut by_id=BTreeMap::new();for node in nodes{let id=node["id"].as_u64()?;if id==0||by_id.insert(id,node).is_some(){return None;}}
 let original=*by_id.get(&root)?;let pos=original["partOfSpeech"].as_str()?;let mut at=root;let mut path=vec![];let mut seen=BTreeSet::new();
 loop{if !seen.insert(at){return None;}let node=*by_id.get(&at)?;let role=node["relation"].as_str()?.split(':').next()?;if excluded_role(role){return None;}path.push(role);let head=node["head"].as_u64()?;if head==0{break;}at=head;}
 path.reverse();let path=format!("{}:{}",path.join("/"),pos);
 let mut frame=nodes.iter().filter(|n|n["head"].as_u64()==Some(root)).filter_map(|n|{let role=n["relation"].as_str()?.split(':').next()?;let pos=n["partOfSpeech"].as_str()?;(!excluded_role(role)&&!role.is_empty()&&!pos.is_empty()&&pos!="_").then(||format!("{role}:{pos}"))}).collect::<Vec<_>>();frame.sort();
 Some(json!({"rolePath":path,"dependentRoleShape":frame,"actualNativePredicateTokenIdentity":root,"actualNativePredicateByteSpan":original["byteSpan"],"worldFactsAsserted":false}))
}
#[derive(Clone)]struct Pair{left:Lexeme,right:Lexeme,sentence:String,document:String,role:String,left_frame:Vec<String>,right_frame:Vec<String>}
fn pairs(left:&Sentence,right:&Sentence,document:&str)->Vec<Pair>{let a=unique_context_slots(left);let b=unique_context_slots(right);let sentence=left.source.clone();a.into_iter().filter_map(|(role,(lexeme,left_frame))|{let (r,right_frame)=b.get(&role)?;Some(Pair{left:lexeme,right:r.clone(),sentence:sentence.clone(),document:document.into(),role,left_frame,right_frame:right_frame.clone()})}).collect()}
#[derive(Default)]struct Counts{count:usize,documents:BTreeSet<String>,sentences:BTreeSet<String>,roles:BTreeSet<String>,examples:Vec<Value>}
impl Counts{fn add(&mut self,p:&Pair){self.count+=1;self.documents.insert(p.document.clone());self.sentences.insert(p.sentence.clone());self.roles.insert(p.role.clone());if self.examples.len()<12{self.examples.push(json!({"parallelSentence":p.sentence,"document":p.document,"dependencyRolePath":p.role,"sourceLemma":p.left.lemma,"targetLemma":p.right.lemma}));}}}
fn inventory(pairs:&[Pair])->BTreeMap<Lexeme,BTreeMap<Lexeme,Counts>>{let mut rows=BTreeMap::<Lexeme,BTreeMap<Lexeme,Counts>>::new();for p in pairs{rows.entry(p.left.clone()).or_default().entry(p.right.clone()).or_default().add(p);}rows}
fn score(counts:&BTreeMap<Lexeme,Counts>)->Option<(&Lexeme,&Counts,usize,usize)>{let total=counts.values().map(|x|x.count).sum::<usize>();let mut sorted=counts.iter().collect::<Vec<_>>();sorted.sort_by(|a,b|b.1.count.cmp(&a.1.count).then(a.0.cmp(b.0)));let (best,n)=*sorted.first()?;let second=sorted.get(1).map(|p|p.1.count).unwrap_or(0);Some((best,n,second,total))}
fn reverse(pairs:&[Pair])->Vec<Pair>{pairs.iter().map(|p|Pair{left:p.right.clone(),right:p.left.clone(),sentence:p.sentence.clone(),document:p.document.clone(),role:p.role.clone(),left_frame:p.right_frame.clone(),right_frame:p.left_frame.clone()}).collect()}
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct ContextLexeme{lexeme:Lexeme,role:String,frame:Option<Vec<String>>}
impl ContextLexeme{fn context(&self)->Value{json!({"rolePath":self.role,"dependentRoleShape":self.frame,"contextGranularity":if self.frame.is_some(){"dependency-frame"}else{"dependency-path"}})}}
fn contextual_inventory(pairs:&[Pair])->BTreeMap<ContextLexeme,BTreeMap<ContextLexeme,Counts>>{
 let mut rows=BTreeMap::<ContextLexeme,BTreeMap<ContextLexeme,Counts>>::new();
 for p in pairs{for framed in [false,true]{let a=ContextLexeme{lexeme:p.left.clone(),role:p.role.clone(),frame:framed.then(||p.left_frame.clone())};let b=ContextLexeme{lexeme:p.right.clone(),role:p.role.clone(),frame:framed.then(||p.right_frame.clone())};rows.entry(a).or_default().entry(b).or_default().add(p);}}rows
}
fn contextual_best(counts:&BTreeMap<ContextLexeme,Counts>)->Option<(&ContextLexeme,&Counts,usize,usize)>{
 let total=counts.values().map(|x|x.count).sum();let mut ranked=counts.iter().collect::<Vec<_>>();ranked.sort_by(|a,b|b.1.count.cmp(&a.1.count).then(a.0.cmp(b.0)));let (best,n)=*ranked.first()?;Some((best,n,ranked.get(1).map(|p|p.1.count).unwrap_or(0),total))
}
fn contextual_correspondences(fit:&[Pair],held:&[Pair],cancel:&AtomicBool)->Result<Vec<Value>>{
 let forward=contextual_inventory(fit);let inverse=contextual_inventory(&reverse(fit));let mut frozen=vec![];
 for (a,counts) in &forward{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original multilingual context acquisition".into());}let Some((b,support,second,total))=contextual_best(counts)else{continue;};
  if support.count<3||support.documents.len()<2||support.count<=second||support.count*100<total*55{continue;}
  let Some(rev)=inverse.get(b).and_then(contextual_best)else{continue;};if rev.0!=a||rev.1.count<=rev.2||rev.1.count*100<rev.3*45{continue;}
  frozen.push((a.clone(),b.clone(),json!({"sourceLemma":a.lexeme.lemma,"sourcePartOfSpeech":a.lexeme.pos,"targetLemma":b.lexeme.lemma,"targetPartOfSpeech":b.lexeme.pos,"sourceContext":a.context(),"targetContext":b.context(),"fitSupport":support.count,"fitAlternativeSupport":total-support.count,"fitDistinctDocuments":support.documents,"inverseFitSupport":rev.1.count,"inverseFitAlternatives":rev.3-rev.1.count,"actualOriginalFitContextExamplesDigest":hash(serde_json::to_string(&support.examples).map_err(|e|e.to_string())?.as_bytes())})));
 }
 // Both directional mappings were frozen before any independent label
 // was read. Retain the actual opposing aligned context alternatives.
 drop(forward);drop(inverse);let forward_held=contextual_inventory(held);let reverse_held=contextual_inventory(&reverse(held));let mut rows=vec![];
 for(a,b,mut row)in frozen{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original multilingual independent context replay".into());}
  let source=forward_held.get(&a);let target=reverse_held.get(&b);let n=source.map(|v|v.values().map(|x|x.count).sum::<usize>()).unwrap_or(0);let inverse_n=target.map(|v|v.values().map(|x|x.count).sum::<usize>()).unwrap_or(0);let support=source.and_then(|m|m.get(&b));let inverse_support=target.and_then(|m|m.get(&a));let yes=support.map(|x|x.count).unwrap_or(0);let inverse_yes=inverse_support.map(|x|x.count).unwrap_or(0);
  let qualified=yes>=2&&inverse_yes>=2&&yes*2>n&&inverse_yes*2>inverse_n&&support.is_some_and(|x|x.documents.len()>=2)&&inverse_support.is_some_and(|x|x.documents.len()>=2);
  row["heldoutSupport"]=json!(yes);row["heldoutAlternativeSupport"]=json!(n-yes);row["inverseHeldoutSupport"]=json!(inverse_yes);row["inverseHeldoutAlternativeSupport"]=json!(inverse_n-inverse_yes);row["heldoutDistinctDocuments"]=json!(support.map(|x|x.documents.clone()).unwrap_or_default());row["actualOriginalHeldContextExamplesDigest"]=json!(hash(serde_json::to_string(&support.map(|x|x.examples.clone()).unwrap_or_default()).map_err(|e|e.to_string())?.as_bytes()));row["status"]=json!(if qualified{"source-disjoint-contextual-structural-correspondence-hypothesis"}else{"contextual-correspondence-not-independently-confirmed"});row["semanticTruthQualified"]=json!(false);row["worldFactsAsserted"]=json!(false);rows.push(row);
 }Ok(rows)
}
/// Partition by original document identity before observing any lexical
/// output. Both language files must preserve the same source sentence and
/// document identifiers. A stable hash split keeps adjacent original source
/// sentences grouped; no score influences the partition.
pub fn acquire(left_text:&str,right_text:&str,left_language:&str,right_language:&str,provenance:Value,cancel:&AtomicBool)->Result<Value>{
 if left_language==right_language||left_language.is_empty()||right_language.is_empty(){return Err("E_LANGUAGE: two original source languages required".into());}
 let ld=docs(left_text);let rd=docs(right_text);let left=read_conllu(left_text,cancel)?;let right=read_conllu(right_text,cancel)?;
 let r=right.sentences.iter().map(|s|(s.source.as_str(),s)).collect::<BTreeMap<_,_>>();let mut fit=vec![];let mut heldout=vec![];let mut fit_docs=BTreeSet::new();let mut held_docs=BTreeSet::new();let(mut aligned,mut fit_sentences,mut held_sentences,mut unmatched)=(0usize,0usize,0usize,0usize);
 for s in &left.sentences{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native parallel role acquisition".into());}let Some(t)=r.get(s.source.as_str())else{unmatched+=1;continue;};let Some(doc)=ld.get(&s.source).filter(|v|rd.get(&s.source)==Some(*v))else{unmatched+=1;continue;};aligned+=1;let digest=Sha256::digest(doc.as_bytes());let independent=digest[0]%4==0;
  if independent{held_docs.insert(doc.clone());held_sentences+=1;heldout.extend(pairs(s,t,doc));}else{fit_docs.insert(doc.clone());fit_sentences+=1;fit.extend(pairs(s,t,doc));}}
 if fit_docs.len()<8||held_docs.len()<4||!fit_docs.is_disjoint(&held_docs){return Err("E_LANGUAGE: not enough independent aligned original documents".into());}
 let source=inventory(&fit);let target=inventory(&reverse(&fit));
 // Freeze all proposals and their support before looking at heldout labels.
 let mut frozen=vec![];for (a,counts) in &source{let Some((b,support,second,total))=score(counts)else{continue;};if support.count<3||support.documents.len()<2||support.count<=second||support.count*100<total*55{continue;}
  let Some(rev)=target.get(b).and_then(score)else{continue;};if rev.0!=a||rev.1.count<=rev.2||rev.1.count*100<rev.3*45{continue;}
  frozen.push((a.clone(),b.clone(),json!({"sourceLemma":a.lemma,"sourcePartOfSpeech":a.pos,"targetLemma":b.lemma,"targetPartOfSpeech":b.pos,"fitSupport":support.count,"fitAlternativeSupport":total-support.count,"fitDistinctDocuments":support.documents,"fitDistinctParallelSentences":support.sentences,"fitRolePaths":support.roles,"fitSourceEvidence":support.examples,"inverseFitSupport":rev.1.count,"inverseFitAlternatives":rev.3-rev.1.count,"fitConditionalConfidence":support.count as f64/total as f64,"inverseConditionalConfidence":rev.1.count as f64/rev.3 as f64})));
 }
 drop(source);drop(target);let held=inventory(&heldout);let mut rows=vec![];let(mut covered,mut correct,mut candidates_with_heldout,mut validated)=(0usize,0usize,0usize,0usize);
 for (a,b,mut row) in frozen{let counts=held.get(&a);let n=counts.map(|m|m.values().map(|v|v.count).sum::<usize>()).unwrap_or(0);let support=counts.and_then(|m|m.get(&b));let yes=support.map(|v|v.count).unwrap_or(0);covered+=n;correct+=yes;candidates_with_heldout+=usize::from(n>0);
  let held_documents=support.map(|v|v.documents.clone()).unwrap_or_default();let held_sentences=support.map(|v|v.sentences.clone()).unwrap_or_default();let held_examples=support.map(|v|v.examples.clone()).unwrap_or_default();let qualified=yes>=1&&yes*2>=n&&support.is_some_and(|v|!v.documents.is_empty());validated+=usize::from(qualified);
  row["heldoutSupport"]=json!(yes);row["heldoutAlternativeSupport"]=json!(n-yes);row["heldoutDistinctDocuments"]=json!(held_documents);row["heldoutDistinctParallelSentences"]=json!(held_sentences);row["heldoutSourceEvidence"]=json!(held_examples);row["heldoutConditionalAgreement"]=if n>0{json!(yes as f64/n as f64)}else{Value::Null};row["status"]=json!(if qualified{"source-disjoint-structural-correspondence-hypothesis"}else if n==0{"awaiting-independent-aligned-source"}else{"independent-alignment-not-confirmed"});row["semanticTruthQualified"]=json!(false);row["worldFactsAsserted"]=json!(false);rows.push(row);
 }
 rows.sort_by(|a,b|b["heldoutSupport"].as_u64().cmp(&a["heldoutSupport"].as_u64()).then(b["fitSupport"].as_u64().cmp(&a["fitSupport"].as_u64())).then(a["sourceLemma"].as_str().cmp(&b["sourceLemma"].as_str())));
 drop(held);let contextual=contextual_correspondences(&fit,&heldout,cancel)?;let contextual_qualified=contextual.iter().filter(|r|r["status"]=="source-disjoint-contextual-structural-correspondence-hypothesis").count();
 let result=json!({"schema":SCHEMA,"sourceLanguage":left_language,"targetLanguage":right_language,"sourceOriginalSha256":hash(left_text.as_bytes()),"targetOriginalSha256":hash(right_text.as_bytes()),"provenance":provenance,"alignedOriginalSentences":aligned,"unmatchedOriginalSentences":unmatched,"fitSentences":fit_sentences,"heldoutSentences":held_sentences,"fitDocuments":fit_docs,"heldoutDocuments":held_docs,"fitAlignedRoleOccurrences":fit.len(),"heldoutAlignedRoleOccurrences":heldout.len(),"frozenCandidates":rows.len(),"candidatesWithHeldout":candidates_with_heldout,"sourceDisjointAlignmentHypotheses":validated,"coveredHeldoutRoleOccurrences":covered,"matchingHeldoutRoleOccurrences":correct,"heldoutStructuralAlignmentAgreement":correct as f64/covered.max(1)as f64,"correspondences":rows,"contextualCorrespondences":contextual,"sourceDisjointContextualCorrespondenceHypotheses":contextual_qualified,"actualDependencyContextRepresentationsAcquired":true,"fitFrozenBeforeHeldout":true,"heldoutParametersUpdated":false,"originalDocumentDisjoint":true,"manualLexicalPairsSupplied":false,"externalModel":false,"generalTranslationQualified":false,"semanticTruthQualified":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});Ok(result)
}
