//! Combine only actually observed original glyph alternatives with the owned
//! original lexical bank. Never complete missing glyphs, change admitted
//! glyph identities, or silently promote a word candidate to observed text.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: visual lexical lattice".into())}else{Ok(())}}
#[derive(Clone)]struct Beam{text:String,cost:f64,witness:Vec<Value>}
pub(crate) fn decode(lattice:&Value,context:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Value,String>{
 let rows=lattice.as_array().ok_or("E_EVIDENCE: original glyph lattice")?;if rows.len()<2||rows.len()>64{return Err("E_EVIDENCE: glyph lattice extent".into());}
 let mut words:Vec<Vec<&Value>>=vec![];for row in rows{check(c)?;if words.is_empty()||row["spaceBefore"]==true{words.push(vec![]);}words.last_mut().unwrap().push(row);}
 let mut results=vec![];
 for group in words{check(c)?;if group.iter().all(|v|v["admitted"]==true){continue;}
  let mut beam=vec![Beam{text:String::new(),cost:0.,witness:vec![]}];let mut possible=true;
  for row in &group{let Some(alts)=row["alternatives"].as_array()else{possible=false;break;};let kept=alts.iter().filter(|v|v["label"].as_str().is_some_and(|x|x.chars().count()==1)&&v["distance"].as_f64().is_some_and(|v|v.is_finite()&&v>=0.)).filter(|v|row["admitted"]!=true||v["globallyAdmitted"]==true).take(4).collect::<Vec<_>>();if kept.is_empty(){possible=false;break;}
   let min=kept.iter().filter_map(|v|v["distance"].as_f64()).fold(f64::INFINITY,f64::min);let mut next=vec![];for prior in &beam{for alt in &kept{check(c)?;let label=alt["label"].as_str().unwrap();let mut b=prior.clone();b.text.push_str(label);b.cost+=alt["distance"].as_f64().unwrap()-min;b.witness.push(json!({"bounds":row["bounds"],"label":label,"originalDistance":alt["distance"],"originallyAdmitted":row["admitted"]}));next.push(b);}}
   next.sort_by(|a,b|a.cost.total_cmp(&b.cost).then(a.text.cmp(&b.text)));let mut unique=BTreeSet::new();next.retain(|v|unique.insert(v.text.clone()));next.truncate(12);beam=next;
  }
  if !possible||beam.is_empty(){continue;}
  let mut candidates=vec![];
  for b in beam.into_iter().take(6){check(c)?;let lexical=if b.text.chars().all(|v|v.is_alphabetic()) {match bank.lookup(&b.text,None,context,c){Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>Value::Null}}else{Value::Null};
   let senses=lexical["senses"].as_array().cloned().unwrap_or_default();let best=senses.first().cloned().unwrap_or(Value::Null);let context_score=best["contextScore"].as_u64().unwrap_or(0);
   candidates.push(json!({"wordCandidate":b.text,"relativeObservedPixelCost":b.cost,"originalGlyphWitnesses":b.witness,"originalLexicalSupport":!senses.is_empty(),"originalLexicalSourceRoot":lexical["sourceRoot"],"originalLexicalFileSha256":best["originalLexicalFileSha256"],"originalLexicalSense":best["lexicalSense"]["sense"],"originalContextScore":context_score,"candidateTextVerified":false}));
  }
  candidates.sort_by(|a,b|b["originalLexicalSupport"].as_bool().cmp(&a["originalLexicalSupport"].as_bool()).then_with(||b["originalContextScore"].as_u64().cmp(&a["originalContextScore"].as_u64())).then_with(||a["relativeObservedPixelCost"].as_f64().unwrap_or(f64::INFINITY).total_cmp(&b["relativeObservedPixelCost"].as_f64().unwrap_or(f64::INFINITY))));
  results.push(json!({"glyphCount":group.len(),"rankedWordCandidates":candidates,"missingGlyphsReconstructed":false,"admittedGlyphsChanged":false}));
 }
 Ok(json!({"schema":"asterion.control.visual-ocr-lexical-hypothesis/1","wordHypotheses":results,"sourcePixelAlternativesOnly":true,"lexicalContextOnly":true,"observedTextEstablished":false,"externalModel":false}))
}
pub(super) fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{let mut bank=control_language_structure::lexical_knowledge::Bank::new(q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20));decode(&q["originalGlyphLattice"],q["context"].as_str().unwrap_or(""),&mut bank,c)}
