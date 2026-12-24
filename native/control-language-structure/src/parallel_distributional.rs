//! Source-native statistical lexical alignment across divergent dependency
//! structures. A sparse bidirectional expectation-maximization learner uses
//! only original parallel sentence identities and content roles, seeded by
//! independently observable matching dependency paths. No word translations
//! are supplied. Candidate word senses remain source-evidence hypotheses.
use super::{read_conllu,Result,Sentence,parallel_role_acquisition::{docs,lexical,slots,Lexeme}};use serde_json::{json,Value};use sha2::{Digest,Sha256};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct SentencePair{source:Vec<Lexeme>,target:Vec<Lexeme>,roles:Vec<(Lexeme,Lexeme,String)>,document:String,sentence:String}
fn make(left:&Sentence,right:&Sentence,document:&str)->SentencePair{let unique=|s:&Sentence|s.words.iter().filter_map(lexical).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let a=slots(left);let b=slots(right);let roles=a.into_iter().filter_map(|(role,a)|Some((a,b.get(&role)?.clone(),role))).collect();SentencePair{source:unique(left),target:unique(right),roles,document:document.into(),sentence:left.source.clone()}}
fn reversed(rows:&[SentencePair])->Vec<SentencePair>{rows.iter().map(|r|SentencePair{source:r.target.clone(),target:r.source.clone(),roles:r.roles.iter().map(|(a,b,p)|(b.clone(),a.clone(),p.clone())).collect(),document:r.document.clone(),sentence:r.sentence.clone()}).collect()}
#[derive(Default)]struct Support{documents:BTreeSet<String>,sentences:BTreeSet<String>,role_documents:BTreeSet<String>,role_matches:usize}
type Table=BTreeMap<Lexeme,BTreeMap<Lexeme,f64>>;
fn compatible(a:&Lexeme,b:&Lexeme)->bool{a.pos==b.pos}
fn normalize(table:&mut Table){for row in table.values_mut(){let sum=row.values().sum::<f64>();if sum>0.{for value in row.values_mut(){*value/=sum;}}}}
fn fit(rows:&[SentencePair],cancel:&AtomicBool)->Result<(Table,BTreeMap<(Lexeme,Lexeme),Support>,Vec<Value>)>{
 let mut prior=Table::new();let mut support=BTreeMap::<(Lexeme,Lexeme),Support>::new();
 for row in rows{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native distributional lexical support".into());}for a in &row.source{for b in row.target.iter().filter(|b|compatible(a,b)){let key=(a.clone(),b.clone());if support.len()>=1_000_000&&!support.contains_key(&key){return Err("E_RESOURCE: native parallel lexical association extent".into());}let evidence=support.entry(key).or_default();evidence.documents.insert(row.document.clone());evidence.sentences.insert(row.sentence.clone());*prior.entry(a.clone()).or_default().entry(b.clone()).or_default()+=1.;}}for(a,b,_)in &row.roles{let e=support.entry((a.clone(),b.clone())).or_default();e.role_documents.insert(row.document.clone());e.role_matches+=1;*prior.entry(a.clone()).or_default().entry(b.clone()).or_default()+=8.;}}
 if support.len()>1_000_000{return Err("E_RESOURCE: native parallel lexical association extent".into());}
 normalize(&mut prior);let mut table=prior.clone();let mut trace=vec![];
 // A weak null channel absorbs words lacking a direct counterpart; an exact
 // role observation supplies a soft prior, not a hard alignment label.
 for epoch in 0..8{let mut counts=Table::new();let mut log_likelihood=0.;let mut target_occurrences=0usize;
  for row in rows{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native parallel lexical expectation maximization".into());}for target in &row.target{
   let words=row.source.iter().filter(|a|compatible(a,target)).filter_map(|a|table.get(a).and_then(|m|m.get(target)).map(|p|(a,*p))).collect::<Vec<_>>();if words.is_empty(){continue;}
   let denominator=words.iter().map(|(_,p)|p).sum::<f64>()+0.001;log_likelihood+=(denominator/(words.len()+1)as f64).ln();target_occurrences+=1;
   for (a,p) in words{*counts.entry(a.clone()).or_default().entry(target.clone()).or_default()+=p/denominator;}
  }}
  // Retain small original role-path statistical priors across epochs without
  // allowing heldout sentences or labels to influence any parameters.
  for (a,row) in &prior{for(b,p)in row{*counts.entry(a.clone()).or_default().entry(b.clone()).or_default()+=0.12*p;}}
  normalize(&mut counts);table=counts;trace.push(json!({"epoch":epoch+1,"fitTargetOccurrences":target_occurrences,"fitMeanLogLikelihood":log_likelihood/target_occurrences.max(1)as f64,"heldoutParametersUpdated":false}));
 }
 Ok((table,support,trace))
}
fn top(row:&BTreeMap<Lexeme,f64>)->Option<(&Lexeme,f64,f64)>{let mut r=row.iter().collect::<Vec<_>>();r.sort_by(|a,b|b.1.total_cmp(a.1).then(a.0.cmp(b.0)));let (a,p)=*r.first()?;Some((a,*p,r.get(1).map(|(_,n)|**n).unwrap_or(0.)))}
fn hash(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
pub fn acquire(left:&str,right:&str,left_language:&str,right_language:&str,provenance:Value,cancel:&AtomicBool)->Result<Value>{
 if left_language==right_language||left_language.is_empty()||right_language.is_empty(){return Err("E_LANGUAGE: two original source languages required".into());}
 let a=read_conllu(left,cancel)?;let b=read_conllu(right,cancel)?;let ad=docs(left);let bd=docs(right);let bm=b.sentences.iter().map(|s|(s.source.as_str(),s)).collect::<BTreeMap<_,_>>();let mut fit_rows=vec![];let mut heldout=vec![];let mut fit_docs=BTreeSet::new();let mut held_docs=BTreeSet::new();
 for left in &a.sentences{let Some(right)=bm.get(left.source.as_str())else{continue;};let Some(doc)=ad.get(&left.source).filter(|v|bd.get(&left.source)==Some(*v))else{continue;};let pair=make(left,right,doc);if Sha256::digest(doc.as_bytes())[0]%4==0{held_docs.insert(doc.clone());heldout.push(pair);}else{fit_docs.insert(doc.clone());fit_rows.push(pair);}}
 if fit_docs.len()<8||held_docs.len()<4||!fit_docs.is_disjoint(&held_docs){return Err("E_LANGUAGE: independent original parallel document partition".into());}
 let (forward,support,forward_trace)=fit(&fit_rows,cancel)?;let(backward,_,backward_trace)=fit(&reversed(&fit_rows),cancel)?;let mut frozen=vec![];
 for (a,row) in &forward{let Some((b,p,q))=top(row)else{continue;};let Some((reverse,r,s))=backward.get(b).and_then(top)else{continue;};if reverse!=a||p<0.18||r<0.18||p<q*1.15||r<s*1.15{continue;}let Some(e)=support.get(&(a.clone(),b.clone())).filter(|e|e.documents.len()>=2&&e.sentences.len()>=2)else{continue;};frozen.push((a.clone(),b.clone(),json!({"sourceLemma":a.lemma,"sourcePartOfSpeech":a.pos,"targetLemma":b.lemma,"targetPartOfSpeech":b.pos,"forwardFitProbability":p,"inverseFitProbability":r,"fitNextForwardProbability":q,"fitNextInverseProbability":s,"fitDistinctDocuments":e.documents,"fitParallelSentences":e.sentences,"fitStructuralRoleMatches":e.role_matches,"fitStructuralRoleDocuments":e.role_documents})));}
 let(mut covered,mut agreements,mut role_covered,mut role_agreements,mut good,mut seen_candidates)=(0usize,0usize,0usize,0usize,0usize,0usize);let mut candidates=vec![];
 for (a,b,mut row) in frozen{let(mut n,mut yes,mut rn,mut ry)=(0usize,0usize,0usize,0usize);let mut docs=BTreeSet::new();let mut proof=vec![];
  for h in &heldout{if !h.source.contains(&a){continue;}n+=1;let match_word=h.target.contains(&b);yes+=usize::from(match_word);let roles=h.roles.iter().filter(|(x,_,_)|x==&a).collect::<Vec<_>>();rn+=roles.len();ry+=roles.iter().filter(|(_,y,_)|y==&b).count();if match_word{docs.insert(h.document.clone());if proof.len()<12{proof.push(json!({"parallelSentence":h.sentence,"document":h.document,"sameOriginalParallelSentence":true,"matchingStructuralRolePaths":roles.iter().filter(|(_,y,_)|y==&b).map(|(_,_,p)|p).collect::<Vec<_>>() }));}}}
  covered+=n;agreements+=yes;role_covered+=rn;role_agreements+=ry;seen_candidates+=usize::from(n>0);let validated=yes>=1&&yes*2>=n;good+=usize::from(validated);row["heldoutSourceOccurrences"]=json!(n);row["heldoutTargetContainmentMatches"]=json!(yes);row["heldoutRoleAlignedOccurrences"]=json!(rn);row["heldoutExactRoleMatches"]=json!(ry);row["heldoutDistinctDocuments"]=json!(docs);row["heldoutSourceEvidence"]=json!(proof);row["status"]=json!(if validated{"source-disjoint-distributional-lexical-hypothesis"}else if n==0{"awaiting-independent-source"}else{"independent-source-agreement-insufficient"});row["semanticTruthQualified"]=json!(false);candidates.push(row);
 }
 candidates.sort_by(|a,b|b["heldoutTargetContainmentMatches"].as_u64().cmp(&a["heldoutTargetContainmentMatches"].as_u64()).then(b["fitParallelSentences"].as_array().map(Vec::len).cmp(&a["fitParallelSentences"].as_array().map(Vec::len))).then(a["sourceLemma"].as_str().cmp(&b["sourceLemma"].as_str())));
 Ok(json!({"schema":"asterion.control.parallel-distributional-acquisition/1","sourceLanguage":left_language,"targetLanguage":right_language,"sourceOriginalSha256":hash(left.as_bytes()),"targetOriginalSha256":hash(right.as_bytes()),"provenance":provenance,"fitDocuments":fit_docs,"heldoutDocuments":held_docs,"fitSentences":fit_rows.len(),"heldoutSentences":heldout.len(),"forwardTraining":forward_trace,"backwardTraining":backward_trace,"nativeSparseAssociationCount":support.len(),"frozenCandidates":candidates.len(),"candidatesWithHeldout":seen_candidates,"sourceDisjointDistributionalHypotheses":good,"coveredHeldoutSourceOccurrences":covered,"matchingHeldoutTargetContainment":agreements,"heldoutTargetContainmentAgreement":agreements as f64/covered.max(1)as f64,"heldoutStructuralRoleOccurrences":role_covered,"heldoutStructuralRoleMatches":role_agreements,"heldoutStructuralRoleAgreement":role_agreements as f64/role_covered.max(1)as f64,"candidates":candidates,"fitFrozenBeforeHeldout":true,"manualTranslationPairsSupplied":false,"originalDocumentDisjoint":true,"heldoutParametersUpdated":false,"externalModel":false,"semanticTruthQualified":false,"generalTranslationQualified":false}))
}
