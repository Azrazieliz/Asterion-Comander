//! Numeric chart cognition over actual measured visual marks and original
//! OCR candidate spans. A calibrated axis is an inferred relationship;
//! preserve source witnesses, uncertainty, and missing scale/labels.
use super::*;
#[path="source_chart_relational_inference.rs"] mod source_chart_relational_inference;
#[path="source_grouped_chart_inference.rs"] mod source_grouped_chart_inference;
#[path="source_chart_relational_sources.rs"] mod source_chart_relational_sources;
#[derive(Clone,Copy)]struct Box2{l:f64,t:f64,r:f64,b:f64}
impl Box2{fn x(self)->f64{(self.l+self.r)/2.}fn y(self)->f64{(self.t+self.b)/2.}fn width(self)->f64{self.r-self.l}fn height(self)->f64{self.b-self.t}}
#[derive(Clone)]struct Ocr{id:String,text:String,b:Box2}
#[derive(Clone)]struct Mark{identity:u64,b:Box2,pixels:u64}
#[derive(Clone)]struct Axis{slope:f64,intercept:f64,ticks:Vec<(Ocr,f64)>,residual:f64,uncertainty:f64}
struct Series{root:String,panel:String,id:String,marks:Vec<Mark>,labels:Vec<Option<Ocr>>,axis:Option<Axis>}
fn bounds(values:&[Value],at:usize)->Option<Box2>{let b=Box2{l:values.get(at)?.as_f64()?,t:values.get(at+1)?.as_f64()?,r:values.get(at+2)?.as_f64()?,b:values.get(at+3)?.as_f64()?};if b.width()>0.&&b.height()>0.{Some(b)}else{None}}
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn axis(labels:&[Ocr],panel:Box2,marks:&[Mark])->Option<Axis>{
 let left=marks.iter().map(|m|m.b.l).fold(f64::INFINITY,f64::min);
 let candidates=labels.iter().filter_map(|line|{
  let value=line.text.trim().parse::<f64>().ok()?;if !value.is_finite(){return None;}
  let b=line.b;
  (b.r<=left&&b.l>=panel.l-panel.width()*0.22&&b.y()>=panel.t-b.height()&&b.y()<=panel.b+b.height()).then_some((line.clone(),value))
 }).collect::<Vec<_>>();
 let mut accepted=vec![];let mut identities=BTreeSet::new();
 for anchor in &candidates{
  let mut group=candidates.iter().filter(|(l,_)|(l.b.r-anchor.0.b.r).abs()<=l.b.height().max(anchor.0.b.height())*1.1).cloned().collect::<Vec<_>>();
  group.sort_by(|a,b|a.0.b.y().total_cmp(&b.0.b.y()));
  if group.len()<3||!identities.insert(group.iter().map(|p|p.0.id.clone()).collect::<Vec<_>>())||group.windows(2).any(|p|p[1].0.b.y()-p[0].0.b.y()<p[0].0.b.height().max(p[1].0.b.height())*0.8||p[1].1>=p[0].1){continue;}
  let n=group.len()as f64;let y=group.iter().map(|p|p.0.b.y()).sum::<f64>()/n;let v=group.iter().map(|p|p.1).sum::<f64>()/n;
  let variance=group.iter().map(|p|(p.0.b.y()-y).powi(2)).sum::<f64>();if variance<=0.{continue;}
  let slope=group.iter().map(|p|(p.0.b.y()-y)*(p.1-v)).sum::<f64>()/variance;let intercept=v-slope*y;
  if !slope.is_finite()||slope>=0.{continue;}
  let residual=group.iter().map(|p|(slope*p.0.b.y()+intercept-p.1).abs()).fold(0.,f64::max);
  let min_tick=group.windows(2).map(|p|(p[1].1-p[0].1).abs()).fold(f64::INFINITY,f64::min);
  let glyph=group.iter().map(|p|p.0.b.height()).fold(0.,f64::max);
  // Three independently observed ticks must support the same scale.
  if residual>min_tick*0.07||residual>glyph*slope.abs()*0.4+0.001{continue;}
  let uncertainty=residual+slope.abs()*(glyph/2.0+1.0);accepted.push(Axis{slope,intercept,ticks:group,residual,uncertainty});
 }
 accepted.sort_by(|a,b|b.ticks.len().cmp(&a.ticks.len()).then_with(||a.residual.total_cmp(&b.residual)));
 let first=accepted.first()?.clone();
 if accepted.iter().skip(1).any(|other|other.ticks.len()==first.ticks.len()&&(other.slope-first.slope).abs()>first.slope.abs()*0.02){return None;}
 Some(first)
}
fn category_labels(ocr:&[Ocr],marks:&[Mark],panel:Box2)->Vec<Option<Ocr>>{
 let baseline=marks.iter().map(|m|m.b.b).fold(f64::NEG_INFINITY,f64::max);
 marks.iter().map(|mark|{
  let tolerance=mark.b.width()*0.65;
  let candidates=ocr.iter().filter(|line|line.b.t>=baseline-2.&&line.b.t<=baseline+panel.height()*0.18&&(line.b.x()-mark.b.x()).abs()<=tolerance&&line.text.chars().any(char::is_alphabetic)).collect::<Vec<_>>();
  if let [v]=candidates.as_slice(){Some((*v).clone())}else{None}
 }).collect()
}
fn series(s:&Interaction)->Vec<Series>{
 let mut out=vec![];
 for(root,facts)in s.evidence.original_image_facts(){
  let safe=facts.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root).collect::<Vec<_>>();
  let mut shapes=BTreeMap::<String,Box2>::new();let mut text=BTreeMap::<String,String>::new();let mut admitted=BTreeSet::<String>::new();let mut panels=BTreeMap::<String,Box2>::new();
  for f in &safe{if f.epistemic!=Epistemic::Observed{continue;}let a=&f.atom.arguments;let Some(id)=a.first().and_then(Value::as_str)else{continue;};
   match f.atom.predicate.as_str(){
    "image_layout_candidate_bounds"=>{if id.starts_with(&root){if let Some(b)=bounds(a,1){panels.insert(id.into(),b);}}},
    "local_ocr_candidate_bounds"=>{if let Some(b)=bounds(a,1){shapes.insert(id.into(),b);}},
    "local_ocr_candidate_text"=>{if let Some(v)=a.get(1).and_then(Value::as_str){text.insert(id.into(),v.into());}},
    "local_ocr_candidate_support"=>{if a.get(1).and_then(Value::as_u64).is_some_and(|n|n>0&&Some(n)==a.get(2).and_then(Value::as_u64)){admitted.insert(id.into());}},
    _=>{}
   }
  }
  let ocr=shapes.into_iter().filter_map(|(id,b)|if admitted.contains(&id){text.get(&id).filter(|v|!v.trim().is_empty()&&!v.contains('�')).map(|v|Ocr{id,text:v.clone(),b})}else{None}).collect::<Vec<_>>();
  for f in &safe{
   if f.epistemic!=Epistemic::Observed||f.atom.predicate!="image_chart_series_candidate"{continue;}
   let a=&f.atom.arguments;let(Some(panel),Some(id))=(a.first().and_then(Value::as_str),a.get(1).and_then(Value::as_str))else{continue;};
   let Some(p)=panels.get(panel).copied()else{continue;};
   if !safe.iter().any(|f|f.epistemic==Epistemic::Hypothesis&&f.atom.predicate=="image_chart_relative_pattern_hypothesis"&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&f.atom.arguments.get(1).and_then(Value::as_str)==Some("vertical_bar_series")){continue;}
   let Some(geometry)=safe.iter().find(|f|f.epistemic==Epistemic::Observed&&f.atom.predicate=="image_chart_candidate_sample_geometry"&&f.atom.arguments.first().and_then(Value::as_str)==Some(id))else{continue;};
   let Some(items)=geometry.atom.arguments.get(1).and_then(Value::as_array)else{continue;};let mut marks=vec![];
   for row in items{let Some(v)=row.as_array()else{continue;};let (Some(identity),Some(b),Some(pixels))=(v.first().and_then(Value::as_u64),bounds(v,1),v.get(5).and_then(Value::as_u64))else{continue;};if b.l>=p.l&&b.r<=p.r&&b.t>=p.t&&b.b<=p.b&&pixels>0{marks.push(Mark{identity,b,pixels});}}
   if marks.len()<3||marks.len()!=items.len(){continue;}
   marks.sort_by(|a,b|a.b.l.total_cmp(&b.b.l));if marks.windows(2).any(|r|r[0].b.r>r[1].b.l){continue;}
   let scale=axis(&ocr,p,&marks);let labels=category_labels(&ocr,&marks,p);
   out.push(Series{root:root.to_owned(),panel:panel.into(),id:id.into(),marks,labels,axis:scale});
  }
 }out
}
fn display(s:&Series,i:usize)->String{s.labels[i].as_ref().map(|l|l.text.clone()).unwrap_or_else(||format!("bar {}",i+1))}
fn value(s:&Series,i:usize)->Option<f64>{let axis=s.axis.as_ref()?;let mark=s.marks.get(i)?;let y=mark.b.t;let first=axis.ticks.first()?.0.b.y();let last=axis.ticks.last()?.0.b.y();let spacing=axis.ticks.windows(2).map(|p|p[1].0.b.y()-p[0].0.b.y()).fold(f64::INFINITY,f64::min);if y<first-spacing/2.||y>last+spacing/2.{return None;}Some(axis.slope*y+axis.intercept)}
fn generalized_projection(s:&Interaction,query:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<(Value,Value,String)>,String>{if words(&s.text).iter().take(3).any(|w|matches!(w.as_str(),"make"|"draw"|"create"|"compose"|"illustrate"|"visualize"|"visualise"|"design")){return Ok(None);}let q=words(query);let explicit=q.iter().any(|w|matches!(w.as_str(),"chart"|"graph"|"plot"|"bar"|"bars"|"series"|"data"))&&q.iter().any(|w|matches!(w.as_str(),"highest"|"largest"|"maximum"|"most"|"lowest"|"smallest"|"minimum"|"least"|"difference"|"compare"|"higher"|"lower"|"greater"|"less"|"mean"|"average"|"sum"|"total"|"trend"|"increase"|"decrease"|"rising"|"falling"|"value"|"values"|"measure"|"above"|"below"|"exceed"|"exceeds"|"under"));if !explicit||q.iter().take(3).any(|w|matches!(w.as_str(),"create"|"draw"|"make"|"generate"|"edit"|"fix"|"repair"))||q.iter().any(|w|matches!(w.as_str(),"line"|"lines"|"curve"|"curves"|"crossing"|"intersect")){return Ok(None);}let mut sources=source_chart_relational_sources::rasters(s,cancel)?;sources.extend(source_chart_relational_sources::vectors(s,cancel)?);let mut readings=vec![];for source in sources.iter().take(8){if let Some((r,t))=source_chart_relational_inference::interpret(source,query,cancel)?{readings.push((source,r,t));}}if readings.len()!=1{return Ok(None);}let(source,receipt,text)=readings.pop().unwrap();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if super::super::engineering::resident_bytes(&receipt)?.saturating_mul(2)>memory/2{return Ok(None);}let relations=receipt["actualQuestionComposition"].clone();let meaning=json!({"act":"visual-chart-query","composition":"native-source-chart-relational-inference/1","operation":relations["actualOperation"],"utteranceSource":s.source,"operandSources":[source.root],"conditionalOriginalSourceRelationOperand":relations,"worldTruthEstablished":false,"externalEffectsAuthorized":false});let answer=json!({"status":"source-chart-estimate","sourceRoot":source.root,"panel":source.panel,"actualNativeSourceChartRelationalInference":receipt,"actualConditionalQuantitativeSourceRelations":relations,"actualTypedConditionalSourceChartPropositions":receipt["actualTypedConditionalSourceChartPropositions"],"worldTruthEstablished":false,"externalEffectsAuthorized":false});Ok(Some((meaning,answer,text)))}
pub(super) fn unified_scene_quantitative_reasoning(scene:&Value,objective:&str)->Option<(Value,String)>{source_grouped_chart_inference::reason_from_unified_scene(scene,objective)}
pub(super) fn unified_grouped_scene_observation(source:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{Ok(source_grouped_chart_inference::analyze(source,"",cancel)?.map(|(r,_)|r))}
pub(super) fn answer_grouped_source(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{if !s.meaning.is_null()||words(&s.text).iter().take(3).any(|w|matches!(w.as_str(),"make"|"draw"|"create"|"compose"|"illustrate"|"visualize"|"visualise"|"design"|"edit"|"fix"|"repair")){return Ok(false);}let mut rows=vec![];for source in super::visual_render_review::vector_chart_sources(s,cancel)?{if let Some((r,t))=source_grouped_chart_inference::analyze(&source,&s.text,cancel)?{rows.push((r,t));}}if rows.len()!=1{return Ok(false);}let(reading,text)=rows.pop().unwrap();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if super::super::engineering::resident_bytes(&reading)?.saturating_mul(2)>memory/2{return Ok(false);}let root=reading["actualSelectedOriginalSourceRoot"].clone();s.meaning=json!({"act":"visual-chart-query","composition":"native-original-grouped-chart-interpretation/1","utteranceSource":s.source,"operandSources":[root],"externalEffectsAuthorized":false});s.answers=json!({"status":"source-grouped-chart-interpretation","sourceRoot":root,"actualNativeOriginalGroupedChartInterpretation":reading,"worldTruthEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"source-structure-arbitrated-grouped-chart-and-independent-axis-legend-evidence"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.source-structure-arbitrated-grouped-chart",1,Some(true),Value::Null);Ok(true)}
pub(super) fn answer_generalized(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{if !s.meaning.is_null(){return Ok(false);}let Some((meaning,answer,reply))=generalized_projection(s,&s.text,grant,cancel)?else{return Ok(false);};s.meaning=meaning;s.answers=answer;let receipt=super::source_visual_proof_transfer::retain_chart(s,grant)?;if !receipt.is_null(){s.answers["actualConditionalNativeSourceProofRetention"]=receipt;}s.responses.push(json!({"text":reply,"basis":"conditional-original-source-mark-geometry-and-independent-tick-calibration"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.generalized-source-chart-relational-inference",1,Some(true),Value::Null);Ok(true)}
pub(super) fn projection(s:&Interaction,query:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<(Value,Value,String)>,String>{
 if let Some(v)=generalized_projection(s,query,grant,cancel)?{return Ok(Some(v));}
 let lower=query.to_lowercase();let tokens=words(&lower);let has=|v:&str|tokens.iter().any(|t|t==v);
 let operation=if has("highest")||has("largest")||has("maximum"){"highest"}else if has("lowest")||has("smallest")||has("minimum"){"lowest"}else if has("difference")||has("compare"){"difference"}else if has("average")||has("mean"){"average"}else if has("trend"){"trend"}else if has("value")||has("measure"){"value"}else{return Ok(None);};
 let mut candidates=series(s);if candidates.len()!=1{return Ok(None);}let series=candidates.pop().unwrap();
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if (series.marks.len()as u64).saturating_mul(512)>memory{return Ok(None);}
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: native chart interpretation".into());}
 let mut selected=series.labels.iter().enumerate().filter(|(_,l)|l.as_ref().is_some_and(|l|lower.contains(&l.text.to_lowercase()))).map(|(i,_)|i).collect::<Vec<_>>();
 for pair in tokens.windows(2){if pair[0]=="bar"{if let Ok(n)=pair[1].parse::<usize>(){if n>0&&n<=series.marks.len()&&!selected.contains(&(n-1)){selected.push(n-1);}}}}
 if !has("bar")&&!has("bars")&&!has("chart")&&!has("series")&&!has("axis")&&selected.is_empty(){return Ok(None);}
 let estimates=(0..series.marks.len()).map(|i|value(&series,i)).collect::<Vec<_>>();
 let calibrated=estimates.iter().all(Option::is_some);
 let result=match operation{
  "highest"|"lowest"=>{let order=if operation=="highest"{std::cmp::Ordering::Less}else{std::cmp::Ordering::Greater};let index=(1..series.marks.len()).fold(0,|best,i|if series.marks[i].b.t.total_cmp(&series.marks[best].b.t)==order{i}else{best});if let Some(v)=estimates[index]{format!("{} has the {} estimated value, approximately {:.1} on the detected chart scale.",display(&series,index),operation,v)}else{format!("{} has the {} visible top. The numeric scale is not established.",display(&series,index),operation)}},
  "difference" if selected.len()==2=>if let(Some(a),Some(b))=(estimates[selected[0]],estimates[selected[1]]){format!("The estimated difference between {} and {} is approximately {:.1} chart units.",display(&series,selected[0]),display(&series,selected[1]),(a-b).abs())}else{format!("Their visible tops differ by {:.1} pixels; a numeric axis was not established.",(series.marks[selected[0]].b.t-series.marks[selected[1]].b.t).abs())},
  "average" if calibrated=>format!("The mean of the {} estimated bar values is approximately {:.1} chart units.",estimates.len(),estimates.iter().flatten().sum::<f64>()/estimates.len()as f64),
  "average"=>"The chart shows relative bar heights, but there is insufficient measured numeric scale to calculate a mean.".into(),
  "trend"=>{let rises=series.marks.windows(2).filter(|r|r[1].b.t<r[0].b.t).count();let falls=series.marks.windows(2).filter(|r|r[1].b.t>r[0].b.t).count();format!("From left to right, the visible series rises {rises} times and falls {falls} times. This describes the detected chart geometry, not an external cause.")},
  "value" if selected.len()==1=>if let Some(v)=estimates[selected[0]]{format!("{} is approximately {:.1} on the detected chart scale.",display(&series,selected[0]),v)}else{format!("I can locate {}, but I cannot establish its numeric scale.",display(&series,selected[0]))},
  _=>return Ok(None)
 };
 let axis=series.axis.as_ref().map(|a|json!({"slope":a.slope,"intercept":a.intercept,"maximumResidual":a.residual,"estimatedValueUncertainty":a.uncertainty,"sourceTickWitnesses":a.ticks.iter().map(|(l,v)|json!({"sourceOcrLine":l.id,"candidateText":l.text,"centerY":l.b.y(),"parsedValue":v})).collect::<Vec<_>>() }));
 let rows=series.marks.iter().enumerate().map(|(i,m)|json!({"label":display(&series,i),"markIdentity":m.identity,"bounds":[m.b.l,m.b.t,m.b.r,m.b.b],"measuredPixels":m.pixels,"estimatedValue":estimates[i],"sourceLabelWitness":series.labels[i].as_ref().map(|l|&l.id)})).collect::<Vec<_>>();
 let result=if let Some(a)=series.axis.as_ref(){format!("{result} Axis-reading uncertainty is estimated at approximately ±{:.1} units; OCR and chart interpretation remain hypotheses.",a.uncertainty)}else{result};
 let meaning=json!({"act":"visual-chart-query","composition":"original-image-chart-interpretation/1","operation":operation,"utteranceSource":s.source,"operandSources":[series.root]});
 let answer=json!({"status":"source-chart-estimate","sourceRoot":series.root,"panel":series.panel,"series":series.id,"axisCalibration":axis,"marks":rows,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 Ok(Some((meaning,answer,result)))
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some((meaning,answer,reply))=projection(s,&s.text,grant,cancel)?else{return Ok(false);};
 s.meaning=meaning;s.answers=answer;let receipt=super::source_visual_proof_transfer::retain_chart(s,grant)?;if !receipt.is_null(){s.answers["actualConditionalNativeSourceProofRetention"]=receipt;}s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"vision.calibrated-chart-intelligence",1,Some(true),Value::Null);Ok(true)
}
