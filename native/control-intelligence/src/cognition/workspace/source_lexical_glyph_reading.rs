//! Constrain uncertain visual text to actual original glyph alternatives
//! using independently acquired general lexical evidence. The owner
//! objective never supplies candidate characters or expected words. A lexeme
//! is a conditional visual reading, not printed-text or object identity.
use super::*;
type R<T>=Result<T,String>;
#[derive(Clone)]
struct GlyphChoice{label:char,raw:f64}
#[derive(Clone)]
struct Reading{word:String,cost:f64,witness:Value,raw_path:Vec<Value>}
fn score(p:f64)->f64{-p.max(1e-10).ln()}
fn choices(row:&Value)->Vec<GlyphChoice>{
 if row["conditionalInvalidSegmentationProbability"].as_f64().is_none_or(|v|!v.is_finite()||v>0.35){return Vec::new();}
 let mut out=BTreeMap::<char,f64>::new();
 for a in row["conditionalAlternatives"].as_array().into_iter().flatten(){
  let Some(c)=a["label"].as_str().filter(|s|s.chars().count()==1).and_then(|s|s.chars().next()).filter(|c|c.is_alphabetic())else{continue;};
  let Some(p)=a["probability"].as_f64().filter(|v|v.is_finite()&&*v>=0.06&&*v<=1.0)else{continue;};
  let c=c.to_lowercase().next().unwrap_or(c);let e=out.entry(c).or_default();*e=(*e).max(p);
 }
 let mut out=out.into_iter().map(|(label,raw)|GlyphChoice{label,raw}).collect::<Vec<_>>();out.sort_by(|a,b|b.raw.total_cmp(&a.raw));out
}
fn quantized(cost:f64)->i64{(cost*1_000_000.).round() as i64}
fn path_cost(rows:&[Vec<GlyphChoice>],path:&[usize])->f64{rows.iter().zip(path).map(|(r,i)|score(r[*i].raw)).sum()}
fn word_readings(rows:&[&Value],bank:&mut control_language_structure::lexical_knowledge::Bank,cached:&mut BTreeMap<String,Option<Value>>,work:&mut u64,memory:u64,c:&AtomicBool)->R<(Vec<Reading>,bool)>{
 if rows.len()<2{return Ok((Vec::new(),true));}
 let alternatives=rows.iter().map(|g|choices(g)).collect::<Vec<_>>();
 if alternatives.iter().any(Vec::is_empty){return Ok((Vec::new(),true));}
 let first=vec![0usize;rows.len()];let original_cost=path_cost(&alternatives,&first);
 let cost_margin=0.65*rows.len() as f64;
 let mut frontier=BTreeSet::<(i64,Vec<usize>)>::from([(quantized(original_cost),first.clone())]);let mut seen=BTreeSet::from([first]);
 let mut readings=Vec::new();let mut complete=true;let mut best=f64::INFINITY;
 while let Some((_,path))=frontier.pop_first(){
  stop(c)?;let cost=path_cost(&alternatives,&path);
  if cost>original_cost+cost_margin||cost>best+0.38*rows.len()as f64{break;}
  if cost/rows.len()as f64>1.55{break;}
  if *work<rows.len()as u64||((seen.len() as u64).saturating_mul(rows.len()as u64*8+128))>memory{complete=false;break;}*work-=rows.len()as u64;
  let word=alternatives.iter().zip(&path).map(|(r,i)|r[*i].label).collect::<String>();
  let lex=if let Some(v)=cached.get(&word){v.clone()}else{
   if *work==0{complete=false;break;}*work-=1;
   let value=match bank.exact_lexeme_evidence(&word,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{complete=false;break;},Err(e)=>return Err(e)};
   cached.insert(word.clone(),value.clone());value
  };
  if let Some(witness)=lex{
   best=best.min(cost);
   let raw_path=rows.iter().zip(alternatives.iter().zip(&path)).enumerate().map(|(i,(row,(a,at)))|json!({"originalGlyphIndex":i,"actualOriginalGlyphCropLocalBounds":row["actualGlyphCropLocalBounds"],"actualMeasuredGlyphAlternative":a[*at].label.to_string(),"actualRawClassifierProbability":a[*at].raw,"originalGlyphAlternativeUsedWithoutInsertion":true})).collect();
   readings.push(Reading{word,cost,witness,raw_path});
  }
  for i in 0..path.len(){let next=path[i]+1;if next>=alternatives[i].len(){continue;}let mut p=path.clone();p[i]=next;if seen.insert(p.clone()){frontier.insert((quantized(path_cost(&alternatives,&p)),p));}}
 }
 readings.sort_by(|a,b|a.cost.total_cmp(&b.cost).then_with(||a.word.cmp(&b.word)));Ok((readings,complete))
}
fn glyph_words(rows:&[Value])->Vec<Vec<&Value>>{
 let mut groups=Vec::<Vec<&Value>>::new();
 for g in rows{
  if groups.is_empty()||g["spaceBefore"]==true{groups.push(Vec::new());}
  groups.last_mut().unwrap().push(g);
 }
 groups
}
pub(super) fn analyze(scene:&mut Scene,grant:&Value,c:&AtomicBool)->R<Value>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let mut work=grant["work"].as_u64().unwrap_or(10000)/6;
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory);
 let mut cached=BTreeMap::<String,Option<Value>>::new();let mut proposed=Vec::new();let mut evidence=Vec::new();let mut used=0u64;let mut deferred=0usize;
 for o in scene.occurrences.values(){
  stop(c)?;if !matches!(&o.scope,Scope::Raster{..})||o.source_facts.is_empty(){continue;}
  for a in &o.source_attributes{
   let e=&a["actualOriginalPixelGlyphSequenceEvidence"];
   if e["schema"]!="asterion.control.owned-generic-source-glyph-sequence/1"||e["actualOriginalTextIdentityEstablished"]!=false||e["externalModelUsed"]!=false||e["actualSourceInkCoverage"].as_f64().is_none_or(|v|v<0.72){continue;}
   // Raw strongly supported text is already admitted through the original
   // observer; spend lexical work only on actual unresolved source glyphs.
   if control_perception_core::source_glyph_sequence::conditional_source_text_supported(e){continue;}
   let Some(rows)=e["actualPixelGlyphCandidates"].as_array()else{continue;};let mut words=Vec::new();let mut unique=true;let mut phrase=Vec::new();
   for group in glyph_words(rows){
    let(readings,complete)=word_readings(&group,&mut bank,&mut cached,&mut work,memory/4,c)?;
    let first=readings.first();let margin=first.zip(readings.get(1)).map(|(a,b)|b.cost-a.cost);
    let qualified=complete&&first.is_some()&&margin.is_none_or(|d|d>=0.25*group.len()as f64);
    if qualified{phrase.push(first.unwrap().word.clone());}else{unique=false;}
    words.push(json!({"actualMeasuredGlyphWordLength":group.len(),"actualLexicallySupportedPixelAlternatives":readings.iter().map(|r|json!({"candidate":r.word,"actualRawGlyphPathCost":r.cost,"independentGenericLexicalWitness":r.witness,"actualOriginalGlyphAlternativePath":r.raw_path})).collect::<Vec<_>>(),"actualCloseAlternativeSearchCompleted":complete,"actualUniqueConditionalLexicalReading":qualified}));
   }
   if words.iter().all(|w|w["actualLexicallySupportedPixelAlternatives"].as_array().is_none_or(Vec::is_empty)){continue;}
   let receipt=json!({"actualOriginalGlyphOccurrence":o.id,"actualOriginalGlyphSourceDigest":fingerprint(e),"actualOriginalGlyphWordReadings":words,"actualConditionalFullSourceLabel":if unique&&!phrase.is_empty(){Some(phrase.join(" "))}else{None},"originalObjectiveVocabularyUsed":false,"actualPrintedTextIdentityEstablished":false,"actualPhysicalRoleOrClassEstablished":false});
   let extent=crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2);if used.saturating_add(extent)>memory/2{deferred+=1;continue;}used+=extent;
   if let Some(text)=receipt["actualConditionalFullSourceLabel"].as_str(){proposed.push((o.id.clone(),text.to_owned(),o.source_facts.clone(),receipt.clone()));}
   evidence.push(receipt);
  }
  if work==0{deferred+=1;break;}
 }
 for(id,label,refs,receipt)in proposed{
  scene.concept(&id,&label,"conditional-native-original-source-lexical-glyph-reading",refs,None);
  if let Some(o)=scene.occurrences.get_mut(&id){o.source_attributes.push(receipt);}
 }
 if evidence.is_empty(){return Ok(Value::Null);}
 Ok(json!({"schema":"asterion.control.native-original-source-lexical-glyph-reading/1","actualOriginalLexicalVisualReadings":evidence,"actualDeferredLexicalSourceRegions":deferred,"originalObjectiveSuppliedLexicalCandidates":false,"actualOriginalPixelOrPrintedTextTruthPromoted":false,"externalEffectsAuthorized":false}))
}
