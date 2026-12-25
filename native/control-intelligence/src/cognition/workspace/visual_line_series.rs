//! Reason over multiple independently measured visual trajectories, including
//! order reversals and ambiguous intervals. Sample averages are not pixels
//! at exact intersections, and unknown legends/scales remain unresolved.
use super::*;
#[derive(Clone,Copy)]struct Sample{left:f64,right:f64,y:f64,pixels:u64}
impl Sample{fn center(self)->f64{(self.left+self.right)/2.}fn length(self)->f64{self.right-self.left}}
struct Trace{source:String,panel:String,id:String,witness:String,samples:Vec<Sample>}
fn traces(s:&Interaction)->BTreeMap<(String,String),Vec<Trace>>{
 let mut out=BTreeMap::<(String,String),Vec<Trace>>::new();
 for(root,facts)in s.evidence.original_image_facts(){let observed=facts.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root).collect::<Vec<_>>();
  for fact in &observed{if fact.epistemic!=Epistemic::Observed||fact.atom.predicate!="image_chart_series_candidate"{continue;}
   let a=&fact.atom.arguments;let (Some(panel),Some(id))=(a.first().and_then(Value::as_str),a.get(1).and_then(Value::as_str))else{continue;};
   if !observed.iter().any(|f|f.epistemic==Epistemic::Hypothesis&&f.atom.predicate=="image_chart_relative_pattern_hypothesis"&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&f.atom.arguments.get(1).and_then(Value::as_str)==Some("visible_color_series_trace")){continue;}
   let Some(geometry)=observed.iter().find(|f|f.epistemic==Epistemic::Observed&&f.atom.predicate=="image_chart_candidate_sample_geometry"&&f.atom.arguments.first().and_then(Value::as_str)==Some(id))else{continue;};
   let Some(rows)=geometry.atom.arguments.get(2).and_then(Value::as_array)else{continue;};let mut values=vec![];
   for row in rows{let Some(r)=row.as_array()else{continue;};let (Some(left),Some(right),Some(y),Some(pixels))=(r.first().and_then(Value::as_f64),r.get(1).and_then(Value::as_f64),r.get(2).and_then(Value::as_f64),r.get(3).and_then(Value::as_u64))else{continue;};if left.is_finite()&&right.is_finite()&&y.is_finite()&&right>left&&pixels>0{values.push(Sample{left,right,y,pixels});}}
   if values.len()!=rows.len()||values.len()<3||values.windows(2).any(|p|p[0].right>p[1].left){continue;}
   out.entry((root.into(),panel.into())).or_default().push(Trace{source:root.into(),panel:panel.into(),id:id.into(),witness:geometry.id.clone(),samples:values});
  }
 }
 for rows in out.values_mut(){rows.sort_by_key(|r|r.id.rsplit(':').next().and_then(|v|v.parse::<u64>().ok()).unwrap_or(u64::MAX));}out
}
fn points(a:&Trace,b:&Trace)->Vec<(f64,f64,usize,usize)>{
 let mut out=vec![];for (i,x) in a.samples.iter().enumerate(){let candidate=b.samples.iter().enumerate().filter_map(|(j,y)|{let width=x.right.min(y.right)-x.left.max(y.left);(width>0.&&width>=x.length().min(y.length())*0.5).then_some((j,y,width))}).max_by(|a,b|a.2.total_cmp(&b.2));
  if let Some((j,y,_))=candidate{out.push(((x.center()+y.center())/2.,x.y-y.y,i,j));}}
 out
}
fn ordinal(v:&str)->Option<usize>{v.parse::<usize>().ok().filter(|n|*n>0).map(|n|n-1)}
pub(super) fn projection(s:&Interaction,query:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<(Value,Value,String)>,String>{
 let words=query.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();let has=|v:&str|words.iter().any(|t|t==v);
 if !["series","line","lines","curve","curves","chart","plot"].iter().any(|v|has(v)){return Ok(None);}
 let operation=if ["cross","crosses","crossing","intersect","intersections","overtake","overtakes"].iter().any(|v|has(v)){"crossing"}else if ["trend","rises","rising","falls","falling","increase","decrease"].iter().any(|v|has(v)){"trend"}else if ["finish","finishes","end","ends","last","final"].iter().any(|v|has(v))&&["higher","highest","lower","lowest","compare"].iter().any(|v|has(v)){"last-rank"}else if ["compare","difference","different","relative"].iter().any(|v|has(v)){"compare"}else{return Ok(None);};
 let mut groups=traces(s);groups.retain(|_,r|r.len()>=2&&r.len()<=16);if groups.len()!=1{return Ok(None);}
 let (_,rows)=groups.into_iter().next().unwrap();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if rows.iter().map(|r|r.samples.len()as u64).sum::<u64>().saturating_mul(2048)>memory{return Ok(None);}
 let mut selected=words.windows(2).filter_map(|p|if matches!(p[0].as_str(),"series"|"line"|"curve"){ordinal(&p[1])}else{None}).collect::<BTreeSet<_>>();if selected.iter().any(|i|*i>=rows.len()){return Ok(None);}if selected.is_empty(){selected.extend(0..rows.len());}
 let indexes=selected.into_iter().collect::<Vec<_>>();let mut pair_rows=vec![];let mut all_crossings=vec![];
 for (position,i) in indexes.iter().enumerate(){for j in indexes.iter().skip(position+1){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: visual trajectory comparison".into());}
  let aligned=points(&rows[*i],&rows[*j]);let mut crossings=vec![];
  let mut previous:Option<(f64,f64,usize,usize)>=None;let mut definite:Option<(f64,f64,usize,usize)>=None;
  for &(x,d,a,b) in &aligned{if previous.is_some_and(|(_,_,pa,pb)|a!=pa+1||b!=pb+1){definite=None;}previous=Some((x,d,a,b));if d.abs()<=2.{continue;}
   if let Some((before_x,before_d,_,_))=definite{if before_d.signum()!=d.signum(){let item=json!({"firstSeries":i+1,"secondSeries":j+1,"xInterval":[before_x,x],"sampleDifferenceBefore":before_d,"sampleDifferenceAfter":d,"conditionalOnDetectedTraces":true,"exactIntersectionEstablished":false});all_crossings.push(item.clone());crossings.push(item);}}
   definite=Some((x,d,a,b));
  }
  pair_rows.push(json!({"firstSeries":i+1,"secondSeries":j+1,"overlappingSamples":aligned.iter().map(|(x,d,a,b)|json!({"approximateX":x,"firstMinusSecondPixelY":d,"firstSample":a,"secondSample":b})).collect::<Vec<_>>(),"orderReversals":crossings}));
 }}
 let summaries=indexes.iter().map(|i|{let row=&rows[*i];let up=row.samples.windows(2).filter(|p|p[1].y<p[0].y-2.).count();let down=row.samples.windows(2).filter(|p|p[1].y>p[0].y+2.).count();json!({"series":i+1,"observedSeries":row.id,"sourceGeometryFact":row.witness,"firstSampleY":row.samples[0].y,"lastSampleY":row.samples.last().unwrap().y,"risingIntervals":up,"fallingIntervals":down,"samples":row.samples.iter().map(|p|json!({"left":p.left,"right":p.right,"meanY":p.y,"sampledPixels":p.pixels})).collect::<Vec<_>>()})}).collect::<Vec<_>>();
 let reply=match operation{
  "crossing"=>if all_crossings.is_empty(){"No crossing is established from the overlapping sampled trajectories. This does not rule out crossings between samples.".into()}else{format!("The detected trajectories have {} relative order reversals: {}. These locate possible crossings between sampled windows, not exact intersection points.",all_crossings.len(),all_crossings.iter().map(|r|format!("series {} and {} around image x {:.0}–{:.0}",r["firstSeries"],r["secondSeries"],r["xInterval"][0].as_f64().unwrap(),r["xInterval"][1].as_f64().unwrap())).collect::<Vec<_>>().join("; "))},
  "last-rank"=>{let mut order=indexes.clone();order.sort_by(|a,b|rows[*a].samples.last().unwrap().y.total_cmp(&rows[*b].samples.last().unwrap().y));if has("lower")||has("lowest"){order.reverse();}format!("From the last measured windows, the visible order is {}. This is a relative pixel-height comparison; the numeric axis and exact endpoints are not established.",order.iter().map(|i|format!("series {}",i+1)).collect::<Vec<_>>().join(", then "))},
  _=>format!("{} detected trajectories: {}. {} relative order reversals are supported by overlapping measurement windows; the legend, units and exact intersections remain unresolved.",summaries.len(),summaries.iter().map(|r|format!("series {} rises in {} and falls in {} sampled intervals",r["series"],r["risingIntervals"],r["fallingIntervals"])).collect::<Vec<_>>().join("; "),all_crossings.len())
 };
 let meaning=json!({"act":"visual-trajectory-comparison","composition":"original-image-multiseries-traces/1","utteranceSource":s.source,"operation":operation,"operandSources":[rows[0].source]});
 let answer=json!({"status":"visual-trajectory-comparison","schema":"asterion.control.visual-trajectory-comparison/1","sourceRoot":rows[0].source,"panel":rows[0].panel,"operation":operation,"series":summaries,"pairComparisons":pair_rows,"orderReversals":all_crossings,"numericAxisEstablished":false,"exactIntersectionsEstablished":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 Ok(Some((meaning,answer,reply)))
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some((meaning,answer,reply))=projection(s,&s.text,grant,cancel)?else{return Ok(false);};
 s.meaning=meaning;s.answers=answer;s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"vision.multiseries-trajectory-reasoning",1,Some(true),Value::Null);Ok(true)
}
