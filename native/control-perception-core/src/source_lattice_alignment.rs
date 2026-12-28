//! Shared source-lattice phrase alignment. Query or lexical hypotheses compete
//! against actual glyph alternatives, not against an invented corrected OCR
//! string. Missing characters remain explicit unsupported positions. The
//! algorithm applies to rotated labels, chart legends, documents and scenes.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug)]pub struct Alternative{pub label:char,pub cost:f64,pub source_recurrence:Option<Value>}
#[derive(Clone,Debug)]pub struct Glyph{pub alternatives:Vec<Alternative>,pub source_index:usize,pub bounds:Value}
#[derive(Clone,Debug)]pub struct Lattice{pub glyphs:Vec<Glyph>,pub observer:&'static str}
fn canonical(c:char)->Option<char>{if c.is_alphanumeric(){c.to_lowercase().next()}else{None}}
fn char_word(s:&str)->Vec<char>{s.chars().filter_map(canonical).collect()}
pub fn tokens(s:&str)->Vec<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect()}
fn alternatives(row:&Value,field:&str,probability:bool)->Vec<Alternative>{
 let mut a=BTreeMap::<char,(f64,Option<Value>)>::new();let rows=row[field].as_array().cloned().unwrap_or_default();let best=rows.iter().filter_map(|v|if probability{v["probability"].as_f64().filter(|v|*v>0.).map(|v|-v.ln())}else{v["distance"].as_f64()}).fold(f64::INFINITY,f64::min);
 for v in rows{let Some(raw_label)=v["label"].as_str().and_then(|v|v.chars().next())else{continue;};let Some(label)=canonical(raw_label)else{continue;};let Some(n)=(if probability{v["probability"].as_f64().filter(|p|*p>0.015).map(|p|-p.ln())}else{v["distance"].as_f64()})else{continue;};if !best.is_finite()||!n.is_finite(){continue;}
  let relative=if probability{(n-best)*0.46}else{(n-best)*12.};let absolute=if probability{n.min(5.)*0.15}else{n*2.0};
  // Recurrent same-source raster agreement is a second conditional glyph
  // evidence channel. Keep the original raw classifier alternative intact.
  let recurrence=if probability{v["probability"].as_f64().and_then(|p|super::source_glyph_sequence::original_peer_glyph_cost(row,raw_label,p))}else{None};
  let cost=(relative+absolute-recurrence.as_ref().map_or(0.,|x|x.0*0.55)).max(0.);
  let evidence=recurrence.map(|(_,v)|v);if a.get(&label).is_none_or(|(old,_)|cost<*old){a.insert(label,(cost,evidence));}
 }let mut rows=a.into_iter().map(|(label,(cost,source_recurrence))|Alternative{label,cost,source_recurrence}).collect::<Vec<_>>();rows.sort_by(|a,b|a.cost.total_cmp(&b.cost));rows.truncate(6);rows
}
pub fn from_text_evidence(text:&Value)->Vec<Lattice>{let mut out=vec![];if let Some(rows)=text["actualGlyphShapeCandidates"].as_array(){let glyphs=rows.iter().enumerate().filter_map(|(i,r)|{let a=alternatives(r,"conditionalAlternatives",false);if a.is_empty(){None}else{Some(Glyph{alternatives:a,source_index:i,bounds:r["originalGlyphLocalBounds"].clone()})}}).collect::<Vec<_>>();if glyphs.len()>=2{out.push(Lattice{glyphs,observer:"original-generic-glyph-raster-matcher"});}}
 let sequence=text.get("additionalConditionalBaselineAwareSequenceEvidence").or_else(||text.get("conditionalGlyphSequenceEvidence")).unwrap_or(text);
 if let Some(rows)=sequence["actualPixelGlyphCandidates"].as_array(){let glyphs=rows.iter().enumerate().filter_map(|(i,r)|{let a=alternatives(r,"conditionalAlternatives",true);if a.is_empty(){None}else{Some(Glyph{alternatives:a,source_index:i,bounds:r["actualGlyphCropLocalBounds"].clone()})}}).collect::<Vec<_>>();if glyphs.len()>=2{out.push(Lattice{glyphs,observer:"original-baseline-aware-glyph-sequence"});}}
 for(i,path)in sequence["actualSourceCompetingGlyphBoundaryPaths"].as_array().into_iter().flatten().enumerate(){if path["sourceGlyphIdentityEstablished"]!=false||path["actualSourceInkCoverage"].as_f64().is_none_or(|x|x<0.82||x>1.){continue;}if let Some(rows)=path["actualPixelGlyphCandidates"].as_array(){let glyphs=rows.iter().enumerate().filter_map(|(j,r)|{let a=alternatives(r,"conditionalAlternatives",true);if a.is_empty(){None}else{Some(Glyph{alternatives:a,source_index:j,bounds:json!({"actualCompetingSegmentationPathOrdinal":i,"actualSourceGlyphCropLocalBounds":r["actualGlyphCropLocalBounds"],"actualDerivedCropOrientation":sequence["derivedCropOrientation"]})})}}).collect::<Vec<_>>();if glyphs.len()>=2{out.push(Lattice{glyphs,observer:"original-competing-baseline-aware-glyph-boundary-path"});}}}
 out
}
#[derive(Clone,Debug)]pub struct Alignment{pub score:f64,pub support_fraction:f64,pub supported:usize,pub unsupported:usize,pub source_skipped:usize,pub source_start:usize,pub source_end:usize,pub witness:Vec<Value>,pub observer:&'static str}
#[derive(Clone,Copy)]enum Move{Start,Match,Missing,Skip}
#[derive(Clone,Copy)]struct State{cost:f64,supported:usize,unsupported:usize,skipped:usize,start:usize,mv:Move}
fn better(a:State,b:State)->bool{a.cost<b.cost-1e-8||(a.cost-b.cost).abs()<1e-8&&a.supported>b.supported}
/// Align one proposed phrase to a measured original glyph lattice. Semi-global
/// boundaries allow a printed numeric index or adjacent metadata to sit
/// outside the requested phrase; internal omitted glyphs incur explicit cost.
fn align_internal(l:&Lattice,phrase:&str,trace:bool)->Option<Alignment>{let p=char_word(phrase);let n=l.glyphs.len();let m=p.len();if m<3||m>96||n<2||n>180{return None;}let inf=State{cost:f64::INFINITY,supported:0,unsupported:0,skipped:0,start:0,mv:Move::Start};let stride=m+1;let mut dp=vec![inf;(n+1)*stride];for i in 0..=n{dp[i*stride]=State{cost:i as f64*0.055,supported:0,unsupported:0,skipped:0,start:i,mv:Move::Start};}for j in 1..=m{dp[j]=State{cost:j as f64*1.50,supported:0,unsupported:j,skipped:0,start:0,mv:Move::Missing};}
 for i in 1..=n{for j in 1..=m{let a=l.glyphs[i-1].alternatives.iter().find(|a|a.label==p[j-1]&&a.cost<=0.95);let prior=dp[(i-1)*stride+j-1];let mut best=State{cost:prior.cost+a.map_or(1.95,|a|a.cost.min(1.55)),supported:prior.supported+usize::from(a.is_some()),unsupported:prior.unsupported+usize::from(a.is_none()),skipped:prior.skipped,start:prior.start,mv:Move::Match};let prior=dp[(i-1)*stride+j];let v=State{cost:prior.cost+0.88,supported:prior.supported,unsupported:prior.unsupported,skipped:prior.skipped+1,start:prior.start,mv:Move::Skip};if better(v,best){best=v;}let prior=dp[i*stride+j-1];let v=State{cost:prior.cost+1.50,supported:prior.supported,unsupported:prior.unsupported+1,skipped:prior.skipped,start:prior.start,mv:Move::Missing};if better(v,best){best=v;}dp[i*stride+j]=best;}}
 let end=(1..=n).min_by(|&a,&b|{let aa=dp[a*stride+m];let bb=dp[b*stride+m];(aa.cost+(n-a)as f64*0.055).total_cmp(&(bb.cost+(n-b)as f64*0.055))})?;let result=dp[end*stride+m];if !result.cost.is_finite()||result.supported==0{return None;}
 let(mut i,mut j)=(end,m);let mut witness=vec![];while trace&&j>0{let s=dp[i*stride+j];match s.mv{Move::Match=>{let g=&l.glyphs[i-1];let a=g.alternatives.iter().find(|a|a.label==p[j-1]);witness.push(json!({"phraseCharacter":p[j-1].to_string(),"sourceGlyphIndex":g.source_index,"actualSourceGlyphLocalBounds":g.bounds,"actualAlternativeSupported":a.is_some_and(|v|v.cost<=0.95),"conditionalAlternativeCost":a.map(|a|a.cost),"actualIndependentSourceGlyphRecurrenceEvidence":a.and_then(|a|a.source_recurrence.as_ref())}));i-=1;j-=1;},Move::Skip=>{i-=1;},Move::Missing=>{witness.push(json!({"phraseCharacter":p[j-1].to_string(),"actualAlternativeSupported":false,"unobservedCharacterNotReconstructed":true}));j-=1;},Move::Start=>break,}}
 witness.reverse();let support=result.supported as f64/m as f64;let completion=(result.cost/m as f64).min(2.0);let span_coverage=(end.saturating_sub(result.start)as f64/n.max(1)as f64).min(1.);let score=(support*0.69+(1.-completion/2.)*0.23+span_coverage*0.08).clamp(0.,1.);Some(Alignment{score,support_fraction:support,supported:result.supported,unsupported:result.unsupported,source_skipped:result.skipped,source_start:result.start,source_end:end,witness,observer:l.observer})
}
pub fn align(l:&Lattice,phrase:&str)->Option<Alignment>{align_internal(l,phrase,true)}
pub fn score_only(l:&Lattice,phrase:&str)->Option<Alignment>{align_internal(l,phrase,false)}
pub fn compare_all(text:&Value,phrase:&str)->Vec<Alignment>{let mut out=from_text_evidence(text).iter().filter_map(|l|align(l,phrase)).collect::<Vec<_>>();out.sort_by(|a,b|b.score.total_cmp(&a.score).then_with(||b.supported.cmp(&a.supported)));out}
pub fn alignment_evidence(a:&Alignment)->Value{json!({"actualGlyphObserver":a.observer,"conditionalLatticeAlignmentScore":a.score,"sourceAlternativeSupportFraction":a.support_fraction,"actualSupportedPhraseCharacterCount":a.supported,"unsupportedPhraseCharacterCount":a.unsupported,"actualSkippedSourceGlyphCount":a.source_skipped,"sourceGlyphSpan":[a.source_start,a.source_end],"actualSourceGlyphAlternativeWitnesses":a.witness,"phraseIdentityEstablished":false})}
pub fn objective_phrase_candidates(objective:&str,max_words:usize)->Vec<(usize,usize,String)>{
 let words=tokens(objective);let stop:BTreeSet<_>=["the","this","that","these","those","what","which","where","when","why","how","would","could","should","does","did","can","will","with","from","and","for","then","about","using","under","into","through","identify","trace","describe","explain","please","show","tell","rather","than"].into_iter().collect();let mut out=vec![];
 for(i,w)in words.iter().enumerate(){if stop.contains(w.as_str())||w.len()<2{continue;}for n in 1..=max_words.min(words.len()-i){let last=&words[i+n-1];if stop.contains(last.as_str())||last.len()<2{continue;}let p=words[i..i+n].join(" ");if char_word(&p).len()>=3{out.push((i,i+n,p));}if out.len()>=220{return out;}}}out
}
