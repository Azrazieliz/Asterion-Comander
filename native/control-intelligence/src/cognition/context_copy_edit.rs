//! Original human-rewrite-trained source copy edit proposals. A source
//! antecedent hypothesis is not a confirmed meaning or an executed action.
use super::context_reference::{tokens,ix,bucket,role,flag,Token};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
const DIM:usize=65536;
const PACKED:&[u8]=include_bytes!("../../assets/language/original-context-copy-edit-weights.f32");
const ASSESSMENT:&str=include_str!("../../assets/language/original-context-copy-edit-assessment.json");
struct Model{weights:Vec<f32>,assessment:Value,removed:usize,copied:usize,bias:f32}
static MODEL:OnceLock<Result<Model,String>>=OnceLock::new();
fn sha(v:&[u8])->String{format!("{:x}",Sha256::digest(v))}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original source copy edit".into())}else{Ok(())}}
fn model(memory:u64)->Result<&'static Model,String>{
 let need=PACKED.len()as u64*2+2*(1<<20);if memory<need{return Err(format!("E_RESOURCE: native original source copy edit requires {need} bytes"));}
 MODEL.get_or_init(||{
  let a:Value=serde_json::from_str(ASSESSMENT).map_err(|e|e.to_string())?;
  if a["schema"]!="asterion.control.owned-context-copy-edit/1"||a["weightsSha256"]!=sha(PACKED)||PACKED.len()!=DIM*8||a["externalModel"]!=false||a["heldOpenedAfterSelectionFrozen"]!=true||a["heldParametersUpdated"]!=false||a["qualifiedSingleCopyEditRecovery"]!=true{return Err("E_INTEGRITY: original source copy edit provenance or weights".into());}
  let weights=PACKED.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();
  if weights.iter().any(|x|!x.is_finite()){return Err("E_INTEGRITY: nonfinite source copy edit coefficients".into());}
  let removed=a["maxObservedRemovedSpan"].as_u64().ok_or("E_INTEGRITY: original removal extent")?as usize;
  let copied=a["maxObservedCopySpan"].as_u64().ok_or("E_INTEGRITY: original copy extent")?as usize;
  let bias=a["identityBias"].as_f64().filter(|v|v.is_finite()).ok_or("E_INTEGRITY: original identity bias")?as f32;
  Ok(Model{weights,assessment:a,removed,copied,bias})
 }).as_ref().map_err(Clone::clone)
}
type Features=BTreeMap<usize,f32>;
fn add(f:&mut Features,value:String){*f.entry(ix(&value)).or_default()+=1.}
fn score(fs:&Features,w:&[f32])->f32{fs.iter().map(|(&i,&v)|w[i]*v).sum()}
fn phrase(ts:&[Token])->String{ts.iter().map(|t|t.term.as_str()).collect::<Vec<_>>().join(" ")}
fn site_features(q:&[Token],site:Option<(usize,usize)>)->Features{
 let mut fs=Features::new();let first=q.first().map_or("",|t|t.term.as_str());
 add(&mut fs,"site:bias".into());add(&mut fs,format!("questionFirst:{first}"));add(&mut fs,format!("qLength:{}",bucket(q.len()as f64,&[4.,7.,10.,15.])));
 let Some((start,end))=site else{add(&mut fs,"identity".into());return fs;};
 let removed=&q[start..end];let before=if start==0{"<begin>"}else{q[start-1].term.as_str()};let after=q.get(end).map_or("<end>",|t|t.term.as_str());let surface=phrase(removed);
 let pos=bucket(start as f64/q.len().max(1)as f64,&[0.2,0.4,0.6,0.8]);let len=end-start;
 for feature in ["edit".into(),format!("removedLength:{len}"),format!("position:{pos}"),format!("before:{before}"),format!("after:{after}"),format!("removed:{surface}"),format!("neighbor:{before}:{after}"),format!("removedBefore:{surface}:{before}"),format!("removedAfter:{surface}:{after}"),format!("firstRemoved:{}",removed.first().map_or("<insert>",|t|t.term.as_str())),format!("lastRemoved:{}",removed.last().map_or("<insert>",|t|t.term.as_str()))]{add(&mut fs,feature);}
 for t in removed{add(&mut fs,format!("removedTerm:{}",t.term));add(&mut fs,format!("removedTermQuestion:{}:{first}",t.term));}
 if start==0{add(&mut fs,"start".into());}if end==q.len(){add(&mut fs,"end".into());}fs
}
fn pointer_features(q:&[Token],site:(usize,usize),h:&[Vec<Token>],span:Option<(usize,usize,usize)>,qset:&BTreeSet<&str>,overlap:&[f64])->Features{
 let mut f=Features::new();let surface=phrase(&q[site.0..site.1]);let first=q.first().map_or("",|t|t.term.as_str());
 for feature in ["pointer:bias".into(),format!("site:{surface}"),format!("siteLength:{}",site.1-site.0),format!("qFirst:{first}")]{add(&mut f,feature);}
 let Some((i,start,end))=span else{add(&mut f,"delete".into());add(&mut f,format!("deleteSite:{surface}"));return f;};
 let turn=&h[i];let ts=&turn[start..end];let unique=ts.iter().map(|t|t.term.as_str()).collect::<BTreeSet<_>>();let length=end-start;let origin=role(i);let dist=bucket((h.len()-1-i)as f64,&[1.,2.,4.,8.,16.]);
 let cap=|t:&Token|t.raw.chars().next().is_some_and(|c|c.is_ascii_uppercase());let ov=bucket(unique.intersection(qset).count()as f64/length.max(1)as f64,&[0.25,0.5,0.75,1.]);let pos=bucket(start as f64/turn.len().max(1)as f64,&[0.25,0.5,0.75]);let to=bucket(overlap[i],&[0.1,0.25,0.5,0.75]);
 for feature in ["copy".into(),format!("copyLength:{length}"),format!("origin:{origin}"),format!("distance:{dist}"),format!("siteRole:{surface}:{origin}"),format!("siteSpanLength:{surface}:{length}"),format!("siteDistance:{surface}:{dist}"),format!("spanOverlap:{ov}"),format!("sourcePosition:{pos}"),format!("capital:{}",flag(ts.iter().any(cap))),format!("allCapital:{}",flag(ts.iter().all(cap))),format!("turnOverlap:{to}"),format!("siteTurnOverlap:{surface}:{to}"),format!("pointerPhrase:{}",phrase(ts)),format!("pointerFirst:{}",ts[0].term),format!("pointerLast:{}",ts[ts.len()-1].term)]{add(&mut f,feature);}
 for term in ts{for v in [format!("pointerTerm:{}",term.term),format!("termRole:{}:{origin}",term.term),format!("siteTerm:{surface}:{}",term.term)]{add(&mut f,v);}for word in qset{add(&mut f,format!("queryTerm:{word}:{}",term.term));}}
 f
}
pub fn propose(history:&[String],question:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let m=model(memory)?;check(cancel)?;
 if history.len()<2||!history[0].trim().is_empty()||!history[1].trim().is_empty(){return Err("E_TYPE: copy edit profile uses ordinary dialogue, not title context".into());}
 let extent=history.iter().map(|t|t.len()as u64).sum::<u64>().saturating_add(question.len()as u64);
 if extent.saturating_mul(64).saturating_add(4<<20)>memory{return Err("E_RESOURCE: original source copy edit history exceeds available physical grant".into());}
 let q=tokens(question);let h=history.iter().map(|t|tokens(t)).collect::<Vec<_>>();
 let site_weights=&m.weights[0..DIM];let pointer_weights=&m.weights[DIM..];
 let identity_score=score(&site_features(&q,None),site_weights);let mut best_score=identity_score+m.bias;let mut best=None;let mut sites=1u64;
 for start in 0..=q.len(){check(cancel)?;for end in start..=q.len().min(start.saturating_add(m.removed)){let candidate=score(&site_features(&q,Some((start,end))),site_weights);sites+=1;if candidate>best_score{best_score=candidate;best=Some((start,end));}}}
 let mut output=q.iter().map(|t|t.term.clone()).collect::<Vec<_>>();let mut span=Value::Null;let mut pointer_score=None;let mut pointers=0u64;let mut edit=Value::Null;
 if let Some((start,end))=best{
  let qset=q.iter().map(|t|t.term.as_str()).collect::<BTreeSet<_>>();
  let overlap=h.iter().map(|turn|turn.iter().map(|t|t.term.as_str()).collect::<BTreeSet<_>>().intersection(&qset).count()as f64/qset.len().max(1)as f64).collect::<Vec<_>>();
  let mut chosen=None;let mut highest=score(&pointer_features(&q,(start,end),&h,None,&qset,&overlap),pointer_weights);pointers=1;
  for(i,turn)in h.iter().enumerate(){for a in 0..turn.len(){check(cancel)?;for b in a+1..=turn.len().min(a.saturating_add(m.copied)){let candidate=score(&pointer_features(&q,(start,end),&h,Some((i,a,b)),&qset,&overlap),pointer_weights);pointers+=1;if candidate>highest{highest=candidate;chosen=Some((i,a,b));}}}}
  let replacement=if let Some((i,a,b))=chosen{let values=&h[i][a..b];span=json!({"historyIndex":i,"tokenStart":a,"tokenEnd":b,"exactSurfaceTokens":values.iter().map(|t|&t.raw).collect::<Vec<_>>()});values.iter().map(|t|t.term.clone()).collect::<Vec<_>>()}else{vec![]};
  output.splice(start..end,replacement);pointer_score=Some(highest);edit=json!({"questionTokenStart":start,"questionTokenEnd":end,"removedSurfaceTokens":q[start..end].iter().map(|t|&t.raw).collect::<Vec<_>>(),"sourceSpan":span});
 }
 Ok(json!({"schema":"asterion.control.original-source-copy-edit-hypothesis/1","state":"proposed","normalizedHypothesisTokens":output,"questionEdit":edit,"identityScore":identity_score,"selectedSiteScore":best_score,"selectedPointerScore":pointer_score,"candidateSites":sites,"candidateSpans":pointers,"modelSha256":m.assessment["weightsSha256"],"heldMetrics":m.assessment["held"],"exactSourceCopyOnly":true,"externalModel":false,"confirmedMeaning":false,"autoApplyAuthorized":false,"generalComprehensionQualified":false}))
}
pub fn execute_cancelable(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let h:Vec<String>=serde_json::from_value(q["history"].clone()).map_err(|_|"E_TYPE: exact conversation history")?;
 let question=q["question"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_TYPE: original question")?;
 propose(&h,question,q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),c)
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn ordinary_source_copy_preserves_unconfirmed_scope_and_cancellation(){
  let c=AtomicBool::new(false);let history=vec!["".into(),"".into(),"Where is Alpha?".into(),"Alpha is in Paris.".into()];
  let r=propose(&history,"What about it?",64<<20,&c).unwrap();
  assert_eq!(r["exactSourceCopyOnly"],true);assert_eq!(r["confirmedMeaning"],false);assert_eq!(r["autoApplyAuthorized"],false);
  if let Some(span)=r["questionEdit"]["sourceSpan"].as_object(){let turn=span["historyIndex"].as_u64().unwrap()as usize;let start=span["tokenStart"].as_u64().unwrap()as usize;let end=span["tokenEnd"].as_u64().unwrap()as usize;assert!(turn>=2&&turn<history.len());let t=tokens(&history[turn]);assert_eq!(span["exactSurfaceTokens"],json!(t[start..end].iter().map(|v|&v.raw).collect::<Vec<_>>()));}
  assert!(propose(&history,"What about it?",1,&c).is_err());c.store(true,Ordering::Release);assert!(propose(&history,"What about it?",64<<20,&c).is_err());
 }
}
