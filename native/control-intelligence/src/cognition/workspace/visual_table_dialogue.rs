//! Structured reading of an actual owner-reviewed document screenshot, using
//! exact OCR candidate geometry. No inferred text is silently promoted into
//! trusted knowledge or used as an execution instruction.
use super::*;
use super::super::vision_table::{self,Cell};
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let text=s.text.to_lowercase();let words=text.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();
 if !["table","spreadsheet","column","columns","rows","grid"].iter().any(|w|words.contains(w)){return Ok(false);}
 let mut grids=vec![];
 for(root,facts)in s.evidence.original_image_facts(){
  let mut bounds=BTreeMap::new();let mut texts=BTreeMap::new();let mut tentative=BTreeMap::new();let mut support=BTreeMap::new();
  for f in facts{if f.epistemic!=Epistemic::Observed||f.atom.negative||!f.valid.contains(s.time)||f.sources.len()!=1||f.sources[0]!=root{continue;}let a=&f.atom.arguments;let Some(id)=a.first().and_then(Value::as_str)else{continue;};if !id.starts_with(root){continue;}
   match f.atom.predicate.as_str(){
    "local_ocr_candidate_bounds"=>{if let [_,l,t,r,b,..]=a.as_slice(){if let(Some(l),Some(t),Some(r),Some(b))=(l.as_f64(),t.as_f64(),r.as_f64(),b.as_f64()){bounds.insert(id.to_owned(),[l,t,r,b]);}}},
    "local_ocr_candidate_text"=>if let Some(v)=a.get(1).and_then(Value::as_str){texts.insert(id.to_owned(),v.to_owned());},
    "local_ocr_tentative_text"=>if let Some(v)=a.get(1).and_then(Value::as_str){tentative.insert(id.to_owned(),v.to_owned());},
    "local_ocr_candidate_support"=>if let(Some(admitted),Some(total))=(a.get(1).and_then(Value::as_u64),a.get(2).and_then(Value::as_u64)){if admitted>0&&admitted<=total{support.insert(id.to_owned(),(admitted,total));}},
    _=>{}
   }
  }
  let cells=bounds.into_iter().filter_map(|(witness,bounds)|{let text=texts.remove(&witness)?;let tentative_text=tentative.remove(&witness)?;let(admitted,total)=support.remove(&witness)?;if tentative_text.trim().is_empty(){return None;}Some(Cell{witness,text,tentative_text,admitted,total,bounds})}).collect::<Vec<_>>();
  if (cells.len()as u64).saturating_mul(4096)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){continue;}
  let grid=vision_table::reconstruct(&cells,cancel)?;if grid["state"]=="reconstructed"{grids.push((root.to_owned(),grid));}
 }
 if grids.len()!=1{return Ok(false);}let(root,grid)=grids.pop().unwrap();let interpretation=vision_table::interpret(&grid,&s.text);
 let reply=if interpretation["state"]!="answered"{format!("I detected a possible table, but cannot resolve this operation: {}. OCR readings remain conditional.",interpretation["reason"].as_str().unwrap_or("source evidence is incomplete"))}else if interpretation["operation"]=="describe"{let header=grid["columns"].as_array().into_iter().flatten().filter_map(|x|x["headerCandidate"].as_str()).collect::<Vec<_>>().join(", ");format!("The measured text-cell layout supports an inferred grid of {} rows and {} columns. Candidate headers: {}. {} text regions could not be assigned. The cell readings remain OCR hypotheses.",interpretation["rowCount"],interpretation["columnCount"],if header.is_empty(){"not established"}else{&header},grid["unassignedRecognizedRegions"])}else{let mut body=format!("Using the detected {} column, the {} is approximately {}.",interpretation["header"].as_str().unwrap_or("numeric"),interpretation["operation"].as_str().unwrap_or("result"),interpretation["result"]);if let Some(w)=interpretation["rowsAtExtremum"].as_array().filter(|v|!v.is_empty()){let labels=w.iter().map(|r|r["cells"].as_array().into_iter().flatten().filter_map(|c|c["text"].as_str()).collect::<Vec<_>>().join(" | ")).collect::<Vec<_>>();body.push_str(&format!(" Matching rows: {}.",labels.join("; ")));}body.push_str(" This result is conditional on the original OCR candidates, not independently verified document text.");body};
 s.meaning=json!({"act":"visual-table-query","composition":"original-image-ocr-document-grid/1","utteranceSource":s.source,"operandSources":[root]});
 s.answers=json!({"schema":"asterion.control.visual-table-dialogue/1","status":"visual-table-structure-answered","sourceRoot":root,"grid":grid,"interpretation":interpretation,"sourceAssertionsEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.visual-document-grid",1,Some(true),Value::Null);Ok(true)
}
