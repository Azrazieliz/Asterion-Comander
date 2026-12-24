//! Objective-directed, resource-bounded re-observation of an original image.
//! Unlike a fixed region list, measure new crops chosen from actual owned
//! model results. All outputs are candidate locations, not confirmed object
//! detections; the original raster and target/source-model provenance remain
//! intact. Multiple objectives share exact cached crop evidence.
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use super::{engineering::resident_bytes,vision,vision_metric::RegionRanker};
#[derive(Clone)]struct Region{b:[f64;4],source:String,depth:usize,parent:Option<usize>,crop:String,scores:BTreeMap<String,f64>}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: active visual perception".into())}else{Ok(())}}
fn row_box(v:&Value)->Result<[f64;4],String>{let b:[f64;4]=serde_json::from_value(v.clone()).map_err(|_|"E_VISUAL_INPUT: original region box")?;if b.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)||b[0]>=b[2]||b[1]>=b[3]{return Err("E_VISUAL_INPUT: original normalized region".into());}Ok(b)}
fn shape(b:[f64;4])->[i64;4]{b.map(|x|(x*10000.).round()as i64)}
fn iou(a:[f64;4],b:[f64;4])->f64{let n=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);n/((a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-n).max(1e-12)}
fn words(v:&str)->Vec<String>{v.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).map(str::to_owned).collect()}
fn transforms(b:[f64;4])->Vec<[f64;4]>{let w=b[2]-b[0];let h=b[3]-b[1];let cx=(b[0]+b[2])*0.5;let cy=(b[1]+b[3])*0.5;let mut result=vec![];
 for(scale,x,y) in [(0.65,-0.17,-0.17),(0.65,0.17,-0.17),(0.65,-0.17,0.17),(0.65,0.17,0.17),(0.80,0.,0.),(1.25,0.,0.),(1.0,-0.20,0.),(1.0,0.20,0.),(1.0,0.,-0.20),(1.0,0.,0.20)]{
  let nx=cx+x*w;let ny=cy+y*h;let a=[(nx-w*scale*0.5).clamp(0.,1.),(ny-h*scale*0.5).clamp(0.,1.),(nx+w*scale*0.5).clamp(0.,1.),(ny+h*scale*0.5).clamp(0.,1.)];if a[2]-a[0]>=0.035&&a[3]-a[1]>=0.035{result.push(a);}
 }result}
fn score(r:&Region,id:&str)->f64{let p=r.scores.get(id).copied().unwrap_or(1e-12).max(1e-12);let other=r.scores.iter().filter(|(k,_)|k.as_str()!=id).map(|(_,v)|*v).fold(1e-12,f64::max);let area=(r.b[2]-r.b[0])*(r.b[3]-r.b[1]);
 // Ranking is an ordinal native candidate policy, not measurement of object
 // existence. Retain moderate area preference against full-frame guesses,
 // avoid choosing tiny fragments solely on high class margin.
 p.ln()+0.30*(p/other).ln()-0.12*(area.max(1e-12).ln()+2.1).abs()
}
fn diverse(rows:&[Region],target:&str,limit:usize,range:std::ops::Range<usize>)->Vec<usize>{let mut ranked=range.collect::<Vec<_>>();ranked.sort_by(|&a,&b|score(&rows[b],target).total_cmp(&score(&rows[a],target)).then(a.cmp(&b)));let mut out:Vec<usize>=vec![];for i in ranked{if out.iter().all(|&j|iou(rows[i].b,rows[j].b)<0.85){out.push(i);if out.len()>=limit{break;}}}out}
pub(super) fn query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let available=memory.checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: original raster active perception")?;
 let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: original photo RGB")?;let extent=|k:&str|q[k].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_VISUAL_INPUT: original raster extent");let w=extent("width")?;let h=extent("height")?;
 if w.checked_mul(h).and_then(|v|v.checked_mul(3))!=Some(rgb.len()){return Err("E_VISUAL_INPUT: original raster pixel extent".into());}
 let limit=q["grant"]["regionObservations"].as_u64().unwrap_or(64).clamp(12,128)as usize;let coarse=q["coarseRegions"].as_u64().unwrap_or(16).clamp(8,24).min(limit as u64)as usize;
 let rounds=q["grant"]["refinementRounds"].as_u64().unwrap_or(2).clamp(1,4)as usize;let (ranker,receipt)=vision::embedded_source_ranker()?;
 let props=super::vision_hierarchy::selected(&rgb,w,h,coarse,0.75,&json!({"tileWeight":0.5,"boundaryWeight":0.35,"noveltyPower":1.0}),available,c)?;
 let measure=|b:[f64;4],source:String,depth:usize,parent:Option<usize>|->Result<Region,String>{check(c)?;let crop=vision::letterbox_scene_crop(&rgb,w,h,b,c)?;let result=ranker.rank_rgb(&crop,available,c)?;let scores=result["rankedRegionHypotheses"].as_array().ok_or("E_EVIDENCE: owned crop score")?.iter().map(|r|Ok((r["sourceClassId"].as_str().ok_or("E_EVIDENCE: source class key")?.to_owned(),r["relativeSimilarity"].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_EVIDENCE: source class score")?))).collect::<Result<BTreeMap<_,_>,String>>()?;Ok(Region{b,source,depth,parent,crop:asterion_store::persistence::hash(&crop),scores})};
 let mut rows=vec![];let mut seen=BTreeSet::new();for p in &props{let b=row_box(&p["box"])?;if seen.insert(shape(b)){rows.push(measure(b,"coarse-original-raster-proposal".into(),0,None)?);}}
 if rows.is_empty(){return Ok(json!({"state":"unresolved","reason":"no original region proposal","externalModel":false}));}
 let label_source:Value=serde_json::from_str(include_str!("../../assets/visual/original-visual-relation-source.json")).map_err(|e|e.to_string())?;
 let labels=label_source["originalLabels"].as_object().ok_or("E_EVIDENCE: owned class lexical source")?;let objective=q["objective"].as_str().unwrap_or("");let token=words(objective);
 let target_ids=if let Some(id)=q["sourceClassId"].as_str(){if rows[0].scores.contains_key(id)&&labels.contains_key(id){vec![id.to_owned()]}else{return Err("E_EVIDENCE: unknown original visual concept".into());}}else{labels.iter().filter_map(|(id,label)|{let form=words(label.as_str()?);(rows[0].scores.contains_key(id)&&!form.is_empty()&&token.windows(form.len()).any(|x|x==form)).then_some(id.clone())}).take(3).collect::<Vec<_>>()};
 if target_ids.is_empty(){return Ok(json!({"state":"unresolved","reason":"no enrolled visual concept matches the original objective","objective":objective,"externalModel":false}));}
 let initial=rows.len();let mut expanded=BTreeSet::new();let mut iteration=0;
 for depth in 1..=rounds{check(c)?;let mut parents=vec![];for id in &target_ids{parents.extend(diverse(&rows,id,4,0..rows.len()));}parents.sort_unstable();parents.dedup();let mut plans=vec![];for parent in parents{if !expanded.insert(parent){continue;}let b=rows[parent].b;for child in transforms(b){if seen.insert(shape(child)){plans.push((parent,child));}}}
  if plans.is_empty(){break;}let available_count=limit.saturating_sub(rows.len());if available_count==0{break;}
  // Interleave parents so one high metric region cannot consume all original
  // re-observations before other candidate hypotheses get measured.
  let mut grouped:BTreeMap<usize,Vec<[f64;4]>>=BTreeMap::new();for (p,b)in plans{grouped.entry(p).or_default().push(b);}
  let mut order=vec![];for i in 0..10{for(p,boxes)in &grouped{if let Some(b)=boxes.get(i){order.push((*p,*b));}}}
  for(parent,b)in order.into_iter().take(available_count){rows.push(measure(b,"objective-conditioned-original-crop".into(),depth,Some(parent))?);}
  iteration=depth;
 }
 let show=|i:usize,id:&str|{let row=&rows[i];json!({"ordinal":i,"box":row.b,"source":row.source,"parentOrdinal":row.parent,"depth":row.depth,"cropRasterSha256":row.crop,"relativeSourceClassScore":row.scores[id],"ordinalObjectiveScore":score(row,id)})};
 let targets=target_ids.iter().map(|id|json!({"sourceClassId":id,"originalLabel":labels[id],"initialClassRank":diverse(&rows,id,10,0..initial).into_iter().map(|i|show(i,id)).collect::<Vec<_>>(),"activeClassRank":diverse(&rows,id,10,0..rows.len()).into_iter().map(|i|show(i,id)).collect::<Vec<_>>() })).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.active-original-visual-perception/1","state":"ranked","originalObjective":objective,"originalRasterSha256":asterion_store::persistence::hash(&rgb),"sourceExtent":[w,h],"sourceModelDigest":receipt["nativeModelDigest"],"actualCoarseObservations":initial,"actualReobservations":rows.len()-initial,"actualRefinementRounds":iteration,"regionObservationLimit":limit,"targetCandidates":targets,"annotationSupplied":false,"objectDetectionEstablished":false,"candidateActivated":false,"externalModel":false}))
}
