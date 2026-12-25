//! Native supervised discourse reference retrieval. The gold original entity
//! links are used ONLY for training/evaluation labels. Input is a mention,
//! earlier source tokens, independently observed grammatical context, and
//! relative distances; no entity ID, domain, document ID, gold coreference
//! chain, generated summary, pretrained embedding, or outside inference.
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};use sha2::{Sha256,Digest};
const N:usize=1<<18;
#[derive(Clone,Deserialize,Serialize)]pub struct Token{pub word:String,pub lemma:String,pub pos:String,pub role:String,pub number:String,pub gender:String,pub governor:String,pub previous:String,pub next:String}
#[derive(Clone,Deserialize,Serialize)]pub struct Candidate{pub token:Token,pub distance:u16,pub sentences_back:u16,pub speaker_relation:String,pub previous_lemma_mentions:u16,pub source_token:String}
#[derive(Deserialize)]pub struct Case{pub document:String,pub genre:String,pub source_id:String,pub reference:Token,pub candidates:Vec<Candidate>,pub gold:Vec<usize>}
#[derive(Serialize,Deserialize)]pub struct Model{pub schema:String,pub weight:Vec<i16>,pub minimum_margin:i32,pub source:Value,pub revision:String}
fn h(s:&str)->u32{s.bytes().fold(0x811c9dc5,|h,b|(h^u32::from(b)).wrapping_mul(16777619))}
fn id(group:u32,a:u32,b:u32)->u32{let v=group.wrapping_mul(0x9e3779b9)^a.rotate_left(13)^b.wrapping_mul(0x85ebca6b);(v^(v>>16))&(N as u32-1)}
fn bin(n:usize)->u32{if n==0{0}else{(usize::BITS-n.leading_zeros()).min(12)}}
fn eq(a:&str,b:&str)->u32{if a.is_empty()||b.is_empty(){0}else if a==b{1}else{2}}
fn fields(q:&Token,v:&Candidate,at:usize)->Vec<u32>{let t=&v.token;let (qw,cw,qr,cr,cp)= (h(&q.lemma),h(&t.lemma),h(&q.role),h(&t.role),h(&t.pos));let d=bin(v.distance as usize);let age=v.sentences_back as u32;let rank=bin(at+1);let (n,g)=(eq(&q.number,&t.number),eq(&q.gender,&t.gender));let repetition=bin(v.previous_lemma_mentions as usize);let speaker=h(&v.speaker_relation);
 let mut fs=vec![id(1,0,0),id(2,rank,0),id(3,d,0),id(4,age,0),id(5,cp,0),id(6,cr,0),id(7,repetition,0),id(8,n,g),id(9,qw,cr),id(10,qw,cp),id(11,qw,cw),id(12,qw,h(&t.number)),id(13,qw,h(&t.gender)),id(14,qw,d),id(15,qw,rank),id(16,qr,cr),id(17,qr,cp),id(18,age,cr),id(19,age,rank),id(20,h(&q.governor),cw),id(21,h(&q.governor),h(&t.governor)),id(22,qr,eq(&q.governor,&t.governor)),id(23,h(&q.previous),cw),id(24,h(&q.next),cw),id(25,h(&t.previous),qw),id(26,h(&t.next),qw),id(27,n,rank),id(28,speaker,qr),id(29,speaker,age),id(30,cr,repetition),id(31,qw,repetition),id(32,h(&q.governor),cp),id(33,age,cp),id(34,rank,cr),id(35,qw,h(&t.governor)),id(36,qw,h(&t.previous)),id(37,h(&q.governor),cr),id(38,h(&q.word),cr),id(39,h(&q.word),cw)];fs.sort_unstable();fs.dedup();fs}
fn none(q:&Token,c:&[Candidate])->Vec<u32>{let qw=h(&q.lemma);let eqnum=c.iter().filter(|v|eq(&q.number,&v.token.number)==1).count();let proper=c.iter().filter(|v|v.token.pos=="PROPN").count();let same_subjects=c.iter().filter(|v|v.sentences_back==0&&v.token.role=="nsubj").count();let mut fs=vec![id(64,0,0),id(65,qw,0),id(66,h(&q.role),0),id(67,h(&q.governor),qw),id(68,bin(c.len()),0),id(69,qw,bin(eqnum)),id(70,qw,bin(proper)),id(71,qw,bin(same_subjects)),id(72,h(&q.previous),qw),id(73,h(&q.next),qw)];fs.sort_unstable();fs.dedup();fs}
#[derive(Clone)]struct Encoded{opts:Vec<Vec<u32>>,gold:Vec<usize>,hold:bool,doc:String,sid:String}
fn enc(v:&Case,hold:&str)->Option<Encoded>{if v.candidates.len()>24||v.gold.iter().any(|i|*i>=v.candidates.len()){return None;}let mut o=vec![none(&v.reference,&v.candidates)];o.extend(v.candidates.iter().enumerate().map(|(i,c)|fields(&v.reference,c,i)));let g=if v.gold.is_empty(){vec![0]}else{v.gold.iter().map(|i|i+1).collect()};Some(Encoded{opts:o,gold:g,hold:v.genre==hold,doc:v.document.clone(),sid:v.source_id.clone()})}
fn choose<F:Fn(usize)->i32>(x:&Encoded,w:F,remove:bool)->Vec<(i32,usize)>{let mut a=x.opts.iter().enumerate().filter(|(i,_)|!remove||*i==0||!x.gold.contains(i)).map(|(i,fs)|(fs.iter().map(|k|w(*k as usize)).sum::<i32>(),i)).collect::<Vec<_>>();a.sort_unstable_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));a}
#[derive(Default,Clone,Copy)]struct W{v:i32,sum:i64,last:u32}
fn bump(w:&mut[W],f:&[u32],delta:i32,step:u32){for k in f{let x=&mut w[*k as usize];x.sum+=(step-x.last)as i64*x.v as i64;x.last=step;x.v+=delta;}}
fn prediction(m:&Model,x:&Encoded,removed:bool)->(usize,i32){let v=choose(x,|k|m.weight[k]as i32,removed);if v.len()<2{return(0,0);}(v[0].1,v[0].0-v[1].0)}
fn assess(m:&Model,x:&[Encoded],held:bool)->Value{let(mut n,mut positive,mut correct,mut pc,mut baseline,mut accepted,mut ac,mut false_link,mut miss_trials,mut miss_abstain)=(0,0,0,0,0,0,0,0,0,0);let(mut docs,mut witness)=(BTreeSet::new(),vec![]);
 for v in x.iter().filter(|v|v.hold==held){n+=1;docs.insert(&v.doc);let present=v.gold!=[0];positive+=present as usize;baseline+=v.gold.contains(&1)as usize;let(i,g)=prediction(m,v,false);let good=v.gold.contains(&i);correct+=good as usize;pc+=(good&&present)as usize;if i>0&&g>=m.minimum_margin{accepted+=1;ac+=good as usize;false_link+=(!present)as usize;if witness.len()<12{witness.push(json!({"originalReference":v.sid,"selectedOptionRank":i,"originalGoldLink":good,"margin":g}));}}
 if present{miss_trials+=1;let(j,g)=prediction(m,v,true);miss_abstain+=(j==0||g<m.minimum_margin)as usize;}
 }
 json!({"documents":docs.len(),"originalReferences":n,"atLeastOneSourceNominalInWindow":positive,"nearestNominalCorrect":baseline,"nativeTopChoiceCorrectIncludingNoLink":correct,"nativeCorrectAmongAnswerable":pc,"selectiveNominalLinks":accepted,"correctAmongSelectiveNominalLinks":ac,"linksWhenNoOriginalAntecedentInWindow":false_link,"allGoldNominalsRemovedTrials":miss_trials,"abstentionsAfterRemoval":miss_abstain,"witnessExamples":witness})
}
pub fn fit(all:[&[Case];3],original:Value,held_genre:&str,cancel:&AtomicBool)->Result<(Model,Value),String>{
 let mut docs=BTreeMap::new();let mut sets:[Vec<Encoded>;3]=Default::default();let mut used=0usize;
 for(i,rows)in all.into_iter().enumerate(){for v in rows{if docs.insert(v.document.clone(),i).is_some_and(|j|j!=i){return Err("E_SOURCE: discourse document crosses original split".into());}let Some(e)=enc(v,held_genre)else{return Err("E_SOURCE: invalid candidate list or original target".into());};used+=e.opts.iter().map(|p|p.len()*4+24).sum::<usize>();if used>384<<20{return Err("E_RESOURCE: native discourse evidence".into());}sets[i].push(e);}}
 let data=&sets[0];let mut order=data.iter().enumerate().filter(|(_,r)|!r.hold).map(|(i,_)|i).collect::<Vec<_>>();if order.len()<100{return Err("E_SOURCE: not enough original discourse".into());}
 let mut w=vec![W::default();N];let mut step=0u32;let mut rng=489321u64;
 for epoch in 0..8{for i in(1..order.len()).rev(){rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);order.swap(i,rng as usize%(i+1));}
  for(j,&i)in order.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source discourse fitting".into());}let a=&data[i];
   for removed in [false,true]{if removed&&(a.gold==[0]||(j+epoch)%3!=0){continue;}step+=1;let sorted=choose(a,|k|w[k].v,removed);let g=|k:usize|if removed{k==0}else{a.gold.contains(&k)};
    let Some(&(gs,gi))=sorted.iter().find(|(_,i)|g(*i))else{continue;};let Some(&(ws,wi))=sorted.iter().find(|(_,i)|!g(*i))else{continue;};if gs<ws+4{bump(&mut w,&a.opts[gi],1,step);bump(&mut w,&a.opts[wi],-1,step);}
   }
  }
 }
 let weights=w.into_iter().map(|x|(((x.sum+(step+1-x.last)as i64*x.v as i64)*64)/(step+1)as i64).clamp(-32767,32767)as i16).collect();
 let mut m=Model{schema:"asterion.control.learned-original-discourse-antecedent-ranker/1".into(),weight:weights,minimum_margin:i32::MAX,source:original,revision:String::new()};let mut cal=vec![];
 for d in sets[1].iter().filter(|v|!v.hold){for removed in [false,true]{if removed&&d.gold==[0]{continue;}let(i,g)=prediction(&m,d,removed);if i>0{cal.push((g,!removed&&d.gold.contains(&i)));}}}
 cal.sort_by_key(|r|std::cmp::Reverse(r.0));let mut good=0;let mut best=None;for(i,(gap,ok))in cal.iter().enumerate(){good+=*ok as usize;if i+1<cal.len()&&cal[i+1].0==*gap{continue;}if i+1>=32&&good*100>=(i+1)*90{best=Some((*gap,good,i+1));}}if let Some((g,_,_))=best{m.minimum_margin=g.max(1);}
 m.revision=format!("{:x}",Sha256::digest(serde_json::to_vec(&m).map_err(|e|e.to_string())?));
 let r=json!({"schema":"asterion.control.original-discourse-link-transfer-evaluation/1","modelRevision":m.revision,"heldGenre":held_genre,"fitOriginalReferenceInstances":order.len(),"evidenceBytes":used,"developmentSelective90PercentGate":best,"unseenOriginalDocuments":assess(&m,&sets[2],false),"withheldGenreOriginalDocuments":assess(&m,&sets[2],true),"independentConversationInteractionExecuted":false,"oracleGoldMentionCandidatesAtInference":false,"sourceSyntaxIsSuppliedInThisAssessment":m.source["goldSourcePartialStructuralInputAtEvaluation"].as_bool().unwrap_or(true),"directReferentSelectionQualified":false,"productionActivated":false});Ok((m,r))
}
/// Return a bounded, reversible proposal over the caller's observed source
/// options. Even an accepted rank is not a grounded selection or permission.
pub fn rank(m:&Model,q:&Token,cs:&[Candidate],grant:u64)->Result<Value,String>{rank_observed(m,q,cs,grant,false)}
pub(crate) fn rank_observed(m:&Model,q:&Token,cs:&[Candidate],grant:u64,lab_diagnostics:bool)->Result<Value,String>{if grant<3<<20||m.weight.len()!=N||cs.len()>24||cs.is_empty()||cs.iter().any(|c|c.source_token.is_empty()||c.source_token.len()>256){return Err("E_RESOURCE: discourse context or model bounds".into());}let case=Case{document:String::new(),genre:String::new(),source_id:String::new(),reference:q.clone(),candidates:cs.to_vec(),gold:vec![]};let v=enc(&case,"").unwrap();let(i,gap)=prediction(m,&v,false);let accepted=i!=0&&gap>=m.minimum_margin;let mut result=json!({"schema":"asterion.control.source-discourse-reference-proposal/1","modelRevision":m.revision,"state":if accepted{"evidenced-contextual-proposal"}else{"abstained"},"sourceCandidateToken":if accepted{Some(&cs[i-1].source_token)}else{None},"margin":gap,"requiredMargin":m.minimum_margin,"identityEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});if lab_diagnostics{result["unacceptedTopSourceTokenForMeasurementOnly"]=json!(if i>0{Some(&cs[i-1].source_token)}else{None});result["nativeNominalSourceOptions"]=json!(cs.iter().map(|v|&v.source_token).collect::<Vec<_>>());}Ok(result)}
