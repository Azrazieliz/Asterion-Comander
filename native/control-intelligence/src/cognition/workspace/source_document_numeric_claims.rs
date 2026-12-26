//! Compare quantitative source statements with actual original document plot
//! stroke witnesses under independently retained printed-axis calibration
//! hypotheses. No invented measurements, world-value attribution, or series
//! identity. Parsing and visual value estimation are separate uncertainty.
use super::*;

#[derive(Clone,Debug)]
struct Num{start:usize,end:usize,value:f64}
fn numbers(s:&str)->Vec<Num>{
 let mut out=Vec::new();let b=s.as_bytes();let mut i=0;
 while i<b.len(){let start=i;
  let sign=matches!(b[i],b'+'|b'-')&&i+1<b.len()&&b[i+1].is_ascii_digit();
  if !b[i].is_ascii_digit()&&!sign{i+=1;continue;}
  if i>0&&(b[i-1].is_ascii_alphanumeric()||b[i-1]==b'.'){i+=1;continue;}
  if sign{i+=1;}while i<b.len()&&b[i].is_ascii_digit(){i+=1;}
  if i+1<b.len()&&b[i]==b'.'&&b[i+1].is_ascii_digit(){i+=1;while i<b.len()&&b[i].is_ascii_digit(){i+=1;}}
  if i<b.len()&&matches!(b[i],b'e'|b'E'){let mut e=i+1;if e<b.len()&&matches!(b[e],b'+'|b'-'){e+=1;}let from=e;while e<b.len()&&b[e].is_ascii_digit(){e+=1;}if e>from{i=e;}}
  if (start>0&&b[start-1]==b','&&start>1&&b[start-2].is_ascii_digit())||i+1<b.len()&&b[i]==b','&&b[i+1].is_ascii_digit(){continue;}
  if let Ok(v)=s[start..i].parse::<f64>(){if v.is_finite()&&v.abs()<1e15{out.push(Num{start,end:i,value:v});}}
 }
 out
}
fn has(s:&str,words:&[&str])->bool{token(s).iter().any(|w|words.contains(&w.as_str()))}
#[derive(Clone)]struct Claim{first:Num,second:Option<Num>,target:Option<Num>,operation:&'static str,modal:bool}
fn parse(s:&str)->Vec<Claim>{
 let n=numbers(s);let mut out=Vec::new();if n.len()<2||n.len()>8||has(s,&["not","never","no","ne","pas"]){return out;}
 let modal=has(s,&["if","may","might","could","would","should","expected","estimated","forecast","approximately","about","around","environ","hypothetical","not","never"]);
 for pair in n.windows(2){
  let a=&pair[0];let b=&pair[1];let prefix=&s[..a.start];let middle=&s[a.end..b.start];
  let at=has(prefix,&["at","when","for","x","time","year","position","pour","lorsque"])||prefix.trim_end().ends_with('=');
  let measure=has(middle,&["is","was","equals","equal","reaches","reached","value","y","measures","est","vaut","atteint","exceeds","above","below","less","greater","at","least","most"])||middle.contains('=')||middle.contains('<')||middle.contains('>');
  if at&&measure&&!has(middle,&["from","to","between","and","through","until"]){
   let operation=if middle.contains("<=")||has(middle,&["most"]){ "point-at-most" }else if middle.contains(">=")||has(middle,&["least"]){ "point-at-least" }else if middle.contains('<')||has(middle,&["below","less","under"]){ "point-less" }else if middle.contains('>')||has(middle,&["greater","above","exceeds","over"]){ "point-greater" }else{ "point-equality" };
   out.push(Claim{first:a.clone(),second:None,target:Some(b.clone()),operation,modal});
  }
 }
 for a in n.windows(2){
  let prefix=&s[..a[0].start];let middle=&s[a[0].end..a[1].start];let suffix=&s[a[1].end..];
  if !has(prefix,&["from","between","de","entre"])||!has(middle,&["to","and","et","à"]){continue;}
  let direction=if has(suffix,&["increased","increases","increase","rises","rose","grows","grew","augmente","increasing"]){Some("interval-increase")}else if has(suffix,&["decreased","decreases","decrease","fell","falls","declines","declined","diminue","decreasing"]){Some("interval-decrease")}else{None};
  let Some(mut operation)=direction else{continue;};
  let mut target=None;if let Some(next)=n.iter().find(|r|r.start>=a[1].end){let words=&s[a[1].end..next.start];if has(words,&["by","of","de"]){target=Some(next.clone());operation=if operation=="interval-increase"{"interval-positive-change"}else{"interval-negative-change"};}}
  out.push(Claim{first:a[0].clone(),second:Some(a[1].clone()),target,operation,modal});
 }
 out
}
pub(super) fn likely_numeric(s:&str)->bool{!parse(s).is_empty()}
fn original_text(k:&str)->bool{k=="original-document-text-geometry"||k=="original-document-reference-text-context"||k.starts_with("exact-original-")||k=="original-selected-pdf-text-span"}
fn span(n:&Num)->Value{json!({"actualNumericStatementLocalUtf8ByteStart":n.start,"actualNumericStatementLocalUtf8ByteEndExclusive":n.end,"parsedPrintedNumericValue":n.value})}
struct Range{low:f64,high:f64,witness:Value}
fn number(v:&Value)->Option<f64>{v.as_f64().filter(|x|x.is_finite())}
fn calibrated_range(v:&Value,text:&Value,axis:usize)->Option<(f64,f64)>{let ticks=v["originalTextLayerTickWitnesses"].as_array()?;let text=text.as_array()?;let slope=number(&v["conditionalLinearPixelToAxisSlope"])?;let intercept=number(&v["conditionalLinearPixelToAxisIntercept"])?;let residual=number(&v["maximumOriginalTickFitResidual"])?;if ticks.len()<3||ticks.len()>512||residual<0.{return None;}let mut lo=f64::INFINITY;let mut hi=f64::NEG_INFINITY;let mut max_error=0f64;let mut pixels=BTreeSet::new();for tick in ticks{let n=number(&tick["exactPrintedNumericValue"])?;let pixel=tick["axisPixelCoordinate"].as_u64()?;if !pixels.insert(pixel){return None;}let source=text.iter().find(|r|r["originalTextLineIndex"]==tick["originalTextLineIndex"])?;let printed=source["exactPrintedTickLabel"].as_str()?.trim().replace('−',"-");let original=printed.trim_end_matches('%').trim().parse::<f64>().ok()?;let box_=source["originalPixelTextBounds"].as_array()?;if box_.len()!=4||pixel!=(box_[axis].as_u64()?.checked_add(box_[axis+2].as_u64()?)?)/2||original!=n{return None;}max_error=max_error.max((slope*pixel as f64+intercept-n).abs());lo=lo.min(n);hi=hi.max(n);}let range=number(&v["originalTickValueRange"])?;if hi<=lo||(hi-lo-range).abs()>(range.abs()*1e-8).max(1e-8)||(max_error-residual).abs()>(range.abs()*1e-7).max(1e-7){None}else{Some((lo,hi))}}

fn estimate(m:&Value,x:f64)->Option<Range>{
 let xc=&m["conditionalOriginalXAxisTickCalibration"];let yc=&m["conditionalOriginalYAxisTickCalibration"];
 let tick_text=&m["actualExactSourceTickTextReceipts"];let (xlo,xhi)=calibrated_range(xc,tick_text,0)?;let (ylo,yhi)=calibrated_range(yc,tick_text,1)?;if x<xlo||x>xhi{return None;}
 let sx=number(&xc["conditionalLinearPixelToAxisSlope"])?.abs();let sy=number(&yc["conditionalLinearPixelToAxisSlope"])?.abs();
 let ex=number(&xc["maximumOriginalTickFitResidual"])?.abs()+sx*2.;let ey=number(&yc["maximumOriginalTickFitResidual"])?.abs()+sy*2.;
 if sx<=0.||sy<=0.||ex>(xhi-xlo)*0.20||ey>(yhi-ylo)*0.20{return None;}
 let panel:[u64;4]=serde_json::from_value(m["actualOriginalPlotPanelPixelBounds"].clone()).ok()?;let sx0=number(&xc["conditionalLinearPixelToAxisSlope"])?;let sy0=number(&yc["conditionalLinearPixelToAxisSlope"])?;let ix=number(&xc["conditionalLinearPixelToAxisIntercept"])?;let iy=number(&yc["conditionalLinearPixelToAxisIntercept"])?;let mut samples=Vec::new();let mut last=None;for r in m["actualOriginalPlotStrokePointWitnesses"].as_array()?{let [px,py]:[u64;2]=serde_json::from_value(r["originalPixel"].clone()).ok()?;if px<panel[0]||px>=panel[2]||py<panel[1]||py>=panel[3]||last.is_some_and(|p|px<=p){return None;}last=Some(px);let xv=number(&r["conditionalXValue"])?;let yv=number(&r["conditionalYValue"])?;if (xv-(sx0*px as f64+ix)).abs()>(xv.abs()*1e-8).max(1e-8)||(yv-(sy0*py as f64+iy)).abs()>(yv.abs()*1e-8).max(1e-8){return None;}if yv>=ylo&&yv<=yhi{samples.push((xv,yv,r));}}samples.sort_by(|a,b|a.0.total_cmp(&b.0));
 if samples.len()<3{return None;}
 let left=samples.iter().rposition(|r|r.0<=x-ex).or_else(||samples.iter().position(|r|(x-r.0).abs()<=ex&&r.0<=x))?;
 let right=samples.iter().position(|r|r.0>=x+ex).or_else(||samples.iter().rposition(|r|(x-r.0).abs()<=ex&&r.0>=x))?;
 if right<left||x<samples[left].0||x>samples[right].0{return None;}
 let extent=samples[right].0-samples[left].0;
 if extent>(xhi-xlo)*0.12+ex*2.||right-left>24{return None;}
 let slice=&samples[left..=right];let low=slice.iter().map(|r|r.1).fold(f64::INFINITY,f64::min)-ey;let high=slice.iter().map(|r|r.1).fold(f64::NEG_INFINITY,f64::max)+ey;
 Some(Range{low,high,witness:json!({"claimedXAxisCoordinate":x,"actualBracketingSourceStrokeWitnesses":slice.iter().map(|r|r.2).collect::<Vec<_>>(),"sourceConditionalYReadingEnvelope":[low,high],"conditionalPrintedTickCalibrationResidualAndPixelGuard":[ex,ey],"bothCoordinatesWithinActualPrintedTickRanges":true,"actualPrintedTickTextCalibrationAndSourcePixelArithmeticChecked":true,"interveningCurveOrSeriesIdentityNotEstablished":true})})
}
fn status(op:&str,r:&Range,target:Option<f64>)->&'static str{
 let lim=target.unwrap_or(0.);match op{
  "point-equality"|"interval-positive-change"|"interval-negative-change"=>if lim<r.low||lim>r.high{"conditional-source-reading-inconsistent-with-claim"}else{"conditional-source-reading-compatible-with-claim-not-exact-confirmation"},
  "point-greater"|"interval-increase"=>if r.low>lim{"conditional-source-reading-supports-inequality"}else if r.high<=lim{"conditional-source-reading-inconsistent-with-claim"}else{"conditional-source-reading-overlaps-claim-boundary"},
  "point-less"|"interval-decrease"=>if r.high<lim{"conditional-source-reading-supports-inequality"}else if r.low>=lim{"conditional-source-reading-inconsistent-with-claim"}else{"conditional-source-reading-overlaps-claim-boundary"},
  "point-at-least"=>if r.low>=lim{"conditional-source-reading-supports-inequality"}else if r.high<lim{"conditional-source-reading-inconsistent-with-claim"}else{"conditional-source-reading-overlaps-claim-boundary"},
  "point-at-most"=>if r.high<=lim{"conditional-source-reading-supports-inequality"}else if r.low>lim{"conditional-source-reading-inconsistent-with-claim"}else{"conditional-source-reading-overlaps-claim-boundary"},
  _=>"unresolved-source-claim",
 }
}
pub(super) fn compare(g:&Graph,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut plots=Vec::new();for n in g.nodes.values(){for m in &n.measurements{if m["kind"]!="conditional-source-plot-stroke-measurement"||m["actualOriginalPlotStrokePointWitnesses"].as_array().is_none_or(|a|a.len()<3){continue;}let mut labels=Vec::new();for l in g.links.iter().filter(|l|l.to==n.id&&l.relation=="actual_original_source_plot_path_candidate"){for edge in g.links.iter().filter(|edge|edge.from==l.from){if let Some(nn)=g.nodes.get(&edge.to){labels.extend(nn.labels.iter().filter(|r|original_text(&r.kind)).map(|r|r.value.as_str()));}}}plots.push((n,m,labels.join("; ")));if plots.len()>=24{break;}}if plots.len()>=24{break;}}
 if plots.is_empty(){return Ok(Value::Null);}
 let query=terms(objective);let mut claims=Vec::new();let mut seen=BTreeSet::new();for n in g.nodes.values(){stop(c)?;for l in n.labels.iter().filter(|l|original_text(&l.kind)||l.kind=="native-source-recording-recognition-text-hypothesis-not-owner-instruction"){if !seen.insert((n.source.clone(),l.value.clone())){continue;}let score=terms(&l.value).intersection(&query).count();for claim in parse(&l.value){claims.push((score,n,l,claim));}}}
 claims.sort_by_key(|r|std::cmp::Reverse(r.0));claims.truncate(12);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let labels=plots.iter().map(|r|r.2.clone()).collect::<Vec<_>>();let mut output=Vec::new();
 for (_,n,l,claim) in claims{stop(c)?;let mut ranks=BTreeMap::new();if memory>=192<<20{match control_perception_core::vision_narrative::source_goal_language_alignment(&l.value,&labels,memory/2,c){Ok(v)=>for r in v["candidateAlignments"].as_array().into_iter().flatten(){if let(Some(i),Some(s))=(r["index"].as_u64(),r["uncalibratedSourceLanguageAlignment"].as_f64()){ranks.insert(i as usize,s);}},Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>{}}}
  let mut candidates=Vec::new();for (i,(plot,m,descr)) in plots.iter().enumerate(){stop(c)?;let Some(first)=estimate(m,claim.first.value)else{continue;};let (range,expected)=if let Some(second)=&claim.second{let Some(end)=estimate(m,second.value)else{continue;};let sign=if claim.operation=="interval-negative-change"{-1.}else{1.};let lo=end.low-first.high;let hi=end.high-first.low;(Range{low:if sign>0.{lo}else{-hi},high:if sign>0.{hi}else{-lo},witness:json!({"actualFirstOriginalPlotCoordinateEvidence":first.witness,"actualSecondOriginalPlotCoordinateEvidence":end.witness,"conditionalDifferenceDirectionSign":sign})},claim.target.as_ref().map(|a|a.value))}else{(first,claim.target.as_ref().map(|a|a.value))};
   let overlap=terms(descr).intersection(&terms(&l.value)).count();let semantic=ranks.get(&i).copied();if overlap==0&&semantic.is_none_or(|v|v<0.08)&&plots.len()>1{continue;}
   candidates.push((overlap,semantic.unwrap_or(-1.),json!({"actualOriginalPlotSourceRoot":plot.source,"actualPlotSourceNode":plot.id,"actualPlotSourceWitnessFactIds":plot.witnesses,"actualOriginalPageRasterSha256":m["actualOriginalPageRasterSha256"],"conditionalSourcePlotPanelTextContext":descr,"actualClaimToNearbySourceTextTokenOverlap":overlap,"separateNativeClaimPlotSemanticAlignment":semantic,"conditionalSourceReadingState":status(claim.operation,&range,expected),"conditionalSourceReadingEnvelope":[range.low,range.high],"actualBracketingSourceEvidence":range.witness,"conditionalOriginalXAxisCalibration":m["conditionalOriginalXAxisTickCalibration"],"conditionalOriginalYAxisCalibration":m["conditionalOriginalYAxisTickCalibration"],"sameSeriesOrUnitsIdentityNotEstablished":true})));
  }
  candidates.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)));let rows=candidates.into_iter().take(6).map(|r|r.2).collect::<Vec<_>>();if rows.is_empty(){continue;}
  let states=rows.iter().filter_map(|r|r["conditionalSourceReadingState"].as_str()).collect::<BTreeSet<_>>();
  output.push(json!({"actualOriginalTextSourceRoot":n.source,"actualOriginalTextSourceNode":n.id,"actualOriginalTextWitnessFactId":l.witness,"actualSourceStatementTextOrSpeechRecognitionCandidate":l.value,"sourceStatementKind":l.kind,"actualOriginalTextOrConditionalNativeSpeechNotOwnerInstruction":true,"originalSourceTextNotNativeAcousticRecognitionHypothesis":original_text(&l.kind),"conditionalClaimOperator":claim.operation,"conditionalFirstXAxisReference":span(&claim.first),"conditionalSecondXAxisReference":claim.second.as_ref().map(span),"conditionalClaimedValue":claim.target.as_ref().map(span),"originalSourceLanguageModalNegativeOrApproximate":claim.modal,"actualCompetingPlotReadingComparisons":rows,"competingPlotReadingStates":states,"numericSourceCoordinateHypothesisNotEstablishedFact":true}));
 }
 Ok(json!({"schema":"asterion.control.original-document-quantitative-claim-plot-context/1","originalObjective":objective,"actualOriginalNumericTextAndPlotComparisons":output,"plotReadingUncertaintyAndSemanticReferentUncertaintySeparate":true,"seriesUnitsAndWorldValuesNotAutomaticallyEstablished":true,"externalActionAuthorized":false}))
}
