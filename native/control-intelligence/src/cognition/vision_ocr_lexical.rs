//! Original glyph-lattice lexical interpretation. Candidate search is lazy
//! over the actual measured alternatives, with an explicit physical frontier;
//! no missing glyph is completed and no source text is inferred from a goal.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,BinaryHeap};
use std::sync::atomic::{AtomicBool,Ordering};
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: visual lexical lattice".into())}else{Ok(())}}
#[derive(Clone)]struct Alternative<'a>{label:&'a str,cost:f64,distance:f64}
#[derive(Clone)]struct Path{cost:f64,positions:Vec<usize>}
impl PartialEq for Path{fn eq(&self,other:&Self)->bool{self.cost.total_cmp(&other.cost).is_eq()&&self.positions==other.positions}}
impl Eq for Path{}
impl PartialOrd for Path{fn partial_cmp(&self,other:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(other))}}
impl Ord for Path{fn cmp(&self,other:&Self)->std::cmp::Ordering{other.cost.total_cmp(&self.cost).then_with(||other.positions.cmp(&self.positions))}}
fn exact_rows<'a>(rows:&[&'a Value])->Option<Vec<Vec<Alternative<'a>>>>{let mut all=Vec::new();for row in rows{let mut choices=BTreeMap::<&str,f64>::new();for item in row["alternatives"].as_array()?{let (Some(label),Some(distance))=(item["label"].as_str(),item["distance"].as_f64())else{continue;};if label.chars().count()!=1||!distance.is_finite()||distance<0.||row["admitted"]==true&&item["globallyAdmitted"]!=true{continue;}choices.entry(label).and_modify(|v|*v=v.min(distance)).or_insert(distance);}if choices.is_empty(){return None;}let minimum=choices.values().copied().fold(f64::INFINITY,f64::min);let mut normalized=choices.into_iter().map(|(label,distance)|Alternative{label,cost:distance-minimum,distance}).collect::<Vec<_>>();normalized.sort_by(|a,b|a.cost.total_cmp(&b.cost).then(a.label.cmp(b.label)));all.push(normalized);}Some(all)}
fn word(path:&Path,alts:&[Vec<Alternative<'_>>])->String{path.positions.iter().enumerate().map(|(i,j)|alts[i][*j].label).collect::<Vec<_>>().join("")}
fn proof(path:&Path,rows:&[&Value],alts:&[Vec<Alternative<'_>>])->Vec<Value>{path.positions.iter().enumerate().map(|(i,j)|{let a=&alts[i][*j];json!({"bounds":rows[i]["bounds"],"label":a.label,"originalDistance":a.distance,"originallyAdmitted":rows[i]["admitted"]})}).collect()}
fn exact_candidate(path:Path,rows:&[&Value],alts:&[Vec<Alternative<'_>>],text:String,lexical:Option<Value>)->Value{let evidence=lexical.unwrap_or(Value::Null);let file=evidence["exactOriginalLexicalWitnesses"].as_object().and_then(|v|v.values().next()).map(|r|r["sourceFileSha256"].clone()).unwrap_or(Value::Null);json!({"wordCandidate":text,"relativeObservedPixelCost":path.cost,"originalGlyphWitnesses":proof(&path,rows,alts),"originalLexicalSupport":evidence.is_object(),"originalLexicalSourceRoot":evidence["originalLexicalSourceRoot"],"originalLexicalFileSha256":file,"actualExactOriginalLexicalRecordEvidence":evidence,"originalLexicalSense":Value::Null,"originalContextScore":0,"candidateTextVerified":false})}
/// A measured lattice may contain an arbitrarily large number of complete
/// glyph combinations. Work and memory admit their actual best-first search;
/// unvisited combinations remain explicitly unresolved, not nonexistent.
pub(crate) fn decode_bounded(lattice:&Value,context:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let rows=lattice.as_array().ok_or("E_EVIDENCE: original glyph lattice")?;if rows.len()<2{return Err("E_EVIDENCE: glyph lattice extent".into());}let initial_work=work;let source_extent=rows.iter().map(|r|r["alternatives"].as_array().map_or(0,Vec::len)as u64).sum::<u64>().saturating_mul(96).saturating_add(rows.len()as u64*96);if source_extent>memory/3{return Err("E_RESOURCE: original glyph alternative extent".into());}
 let mut words:Vec<Vec<&Value>>=vec![];for row in rows{check(c)?;if words.is_empty()||row["spaceBefore"]==true{words.push(vec![]);}words.last_mut().unwrap().push(row);}
 let mut results=Vec::new();let mut cached=BTreeMap::<String,Option<Value>>::new();let mut cache_bytes=0u64;let mut output_bytes=0u64;let mut pending=0usize;
 for group in words{check(c)?;if group.iter().all(|v|v["admitted"]==true){continue;}let Some(alts)=exact_rows(&group)else{pending+=1;continue;};if work==0{pending+=1;continue;}
  // The actual measured rival margin controls how far beyond the strongest
  // lexical candidate to inspect. It is not a dictionary completion rule.
  let mut gaps=alts.iter().filter_map(|row|row.get(1)).map(|a|a.cost).filter(|v|*v>0.).collect::<Vec<_>>();gaps.sort_by(f64::total_cmp);let ambiguity_guard=gaps.get(gaps.len()/2).copied().unwrap_or(0.).max(1e-12);
  let zero=vec![0usize;alts.len()];let mut heap=BinaryHeap::from([Path{cost:0.,positions:zero.clone()}]);let mut seen=BTreeSet::from([zero]);let unit=64u64.saturating_add(alts.len()as u64*24);let mut search_mem=unit;let mut candidates=Vec::new();let mut strongest_lexical=None::<f64>;let mut deferred=false;let mut explored=0u64;
  while let Some(path)=heap.pop(){check(c)?;if work==0||strongest_lexical.is_some_and(|best|path.cost>best+ambiguity_guard){heap.push(path);deferred=true;break;}work-=1;explored+=1;
   let text=word(&path,&alts);let lexical=if let Some(v)=cached.get(&text){v.clone()}else if text.chars().all(char::is_alphabetic){let v=match bank.exact_lexeme_evidence(&text,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};let extent=v.as_ref().map(|r|r.to_string().len()as u64*3).unwrap_or(0).saturating_add(text.len()as u64*3+80);if cache_bytes.saturating_add(extent)<=memory/8{cache_bytes+=extent;cached.insert(text.clone(),v.clone());}v}else{None};
   if lexical.is_some(){strongest_lexical=Some(strongest_lexical.map_or(path.cost,|v|v.min(path.cost)));}
   // Always retain the best raw observation and all physically admitted
   // competing lexical readings. Lack of a lexical record is not a defect
   // in the actual original spelling; raw alternatives remain in the lattice.
   if lexical.is_some()||candidates.is_empty(){let row=exact_candidate(path.clone(),&group,&alts,text,lexical);let bytes=row.to_string().len()as u64*3;if output_bytes.saturating_add(bytes)>memory/4{deferred=true;break;}output_bytes+=bytes;candidates.push(row);}
   for i in 0..alts.len(){if work==0{deferred=true;break;}work-=1;let j=path.positions[i];if j+1>=alts[i].len(){continue;}let mut indices=path.positions.clone();indices[i]+=1;if seen.contains(&indices){continue;}if search_mem.saturating_add(unit)>memory/4{deferred=true;continue;}search_mem+=unit;let cost=path.cost-alts[i][j].cost+alts[i][j+1].cost;seen.insert(indices.clone());heap.push(Path{cost,positions:indices});}
  }
  // Sense lookup is deliberately limited to *already* source-supported glyph
  // candidates. Original context can distinguish lexical meanings, but it
  // cannot make a missing glyph appear or outrank arbitrarily distant pixels.
  if !context.trim().is_empty(){for row in candidates.iter_mut().filter(|r|r["originalLexicalSupport"]==true){let Some(text)=row["wordCandidate"].as_str()else{continue;};let required=(text.chars().count()as u64).saturating_add(context.chars().count()as u64).saturating_add(32);if required>work{deferred=true;break;}work-=required;let lexical=match bank.lookup(text,None,context,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};if let Some(best)=lexical["senses"].as_array().and_then(|v|v.first()){row["originalLexicalSense"]=best["lexicalSense"]["sense"].clone();row["originalContextScore"]=best["contextScore"].clone();}}}
  candidates.sort_by(|a,b|b["originalLexicalSupport"].as_bool().cmp(&a["originalLexicalSupport"].as_bool()).then_with(||a["relativeObservedPixelCost"].as_f64().unwrap_or(f64::INFINITY).total_cmp(&b["relativeObservedPixelCost"].as_f64().unwrap_or(f64::INFINITY))).then_with(||b["originalContextScore"].as_u64().cmp(&a["originalContextScore"].as_u64())));
  if deferred||!heap.is_empty(){pending+=1;}
  results.push(json!({"glyphCount":group.len(),"rankedWordCandidates":candidates,"actualCompleteOriginalCandidateCombinationsExplored":explored,"actualMeasuredAlternativeAmbiguityGuard":ambiguity_guard,"actualWiderOriginalCandidateFrontierUnresolved":deferred||!heap.is_empty(),"actualNextOriginalRawCandidateCost":heap.peek().map(|v|v.cost),"missingGlyphsReconstructed":false,"admittedGlyphsChanged":false}));
 }
 Ok(json!({"schema":"asterion.control.visual-ocr-lexical-hypothesis/1","wordHypotheses":results,"actualOriginalCandidateWorkUsed":initial_work.saturating_sub(work),"actualDeferredOrUnresolvedOriginalGlyphGroups":pending,"sourcePixelAlternativesOnly":true,"lexicalContextOnly":true,"observedTextEstablished":false,"externalModel":false}))
}
pub(crate) fn decode(lattice:&Value,context:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Value,String>{decode_bounded(lattice,context,bank,8192,16<<20,c)}
pub(super) fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let work=q["grant"]["work"].as_u64().unwrap_or(8192);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);decode_bounded(&q["originalGlyphLattice"],q["context"].as_str().unwrap_or(""),&mut bank,work,memory/2,c)}
