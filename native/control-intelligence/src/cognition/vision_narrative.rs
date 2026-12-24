//! Owned original photo/narrative joint alignment. A similarity score is not
//! a verified observation, a generated description or general visual reasoning.
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::sync::{OnceLock,atomic::{AtomicBool,Ordering}};
const MODEL:&[u8]=include_bytes!("../../assets/visual/original-narrative-encoder.f32");
const MANIFEST:&str=include_str!("../../assets/visual/original-narrative-encoder-runtime.json");
const ASSESSMENT:&str=include_str!("../../assets/visual/original-narrative-encoder-assessment.json");
const SIDE:usize=96;const EMBED:usize=96;const TEXT:usize=2048;
#[derive(Clone)]struct Layer{input:usize,output:usize,stride:usize,w:Vec<f32>,b:Vec<f32>}
struct Model{layers:Vec<Layer>,image_w:Vec<f32>,text_w:Vec<f32>,idf:Vec<f32>,manifest:Value,assessment:Value}
static LOADED:OnceLock<Result<Model,String>>=OnceLock::new();
fn sha(v:&[u8])->String{format!("{:x}",Sha256::digest(v))}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: owned visual narrative encoder".into())}else{Ok(())}}
fn model(memory:u64)->Result<&'static Model,String>{
 let need=(MODEL.len() as u64).saturating_mul(3).saturating_add(5<<20);
 if memory<need{return Err(format!("E_RESOURCE: owned visual narrative encoder requires {need} bytes"));}
 LOADED.get_or_init(||{
  let m:Value=serde_json::from_str(MANIFEST).map_err(|e|e.to_string())?;
  let a:Value=serde_json::from_str(ASSESSMENT).map_err(|e|e.to_string())?;
  if m["schema"]!="asterion.control.owned-visual-narrative-runtime/1"||m["packedModelSha256"]!=sha(MODEL)||m["assessmentSha256"]!=sha(ASSESSMENT.as_bytes())||m["externalModel"]!=false||
    a["modelSha256"]!=m["originalFittedModelSha256"]||a["sourceManifestSha256"]!=m["sourceManifestSha256"]||a["qualified"]!=true||a["heldParametersUpdated"]!=false||a["heldOpenedAfterSelectionFrozen"]!=true||a["externalModel"]!=false {
      return Err("E_INTEGRITY: original photo-narrative model and independent evidence".into());
  }
  let read=|name:&str,shape:&[usize]|->Result<Vec<f32>,String>{
   let t=&m["tensors"][name];let actual:Vec<usize>=serde_json::from_value(t["shape"].clone()).map_err(|_|format!("E_INTEGRITY: tensor shape {name}"))?;
   if actual!=shape{return Err(format!("E_INTEGRITY: tensor extent {name}"));}
   let at=t["offsetBytes"].as_u64().ok_or("E_INTEGRITY: tensor offset")? as usize;let count=shape.iter().product::<usize>().checked_mul(4).ok_or("E_INTEGRITY: tensor count")?;
   if t["bytes"].as_u64()!=Some(count as u64){return Err("E_INTEGRITY: tensor length".into());}
   let bytes=MODEL.get(at..at.checked_add(count).ok_or("E_INTEGRITY: tensor bound")?).ok_or("E_INTEGRITY: tensor bounds")?;
   if t["sha256"]!=sha(bytes){return Err(format!("E_INTEGRITY: tensor source {name}"));}
   let values:Vec<_>=bytes.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect();
   if values.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: nonfinite tensor".into());}Ok(values)
  };
  let mut layers=Vec::new();let mut input=3;
  for(i,(stride,output))in [(2,12),(2,20),(2,32),(1,48),(1,48)].into_iter().enumerate(){
   layers.push(Layer{input,output,stride,w:read(&format!("w{i}"),&[3,3,input,output])?,b:read(&format!("b{i}"),&[output])?});input=output;
  }
  Ok(Model{layers,image_w:read("imageW",&[288,EMBED])?,text_w:read("textW",&[TEXT,EMBED])?,idf:read("idf",&[TEXT])?,manifest:m,assessment:a})
 }).as_ref().map_err(Clone::clone)
}
fn normalize(v:&mut [f32],epsilon:f32){let norm=v.iter().map(|x|x*x).sum::<f32>().sqrt().max(epsilon);for x in v{*x/=norm;}}
fn project(v:&[f32],w:&[f32])->Vec<f32>{let mut out=vec![0.0;EMBED];for(i,&x)in v.iter().enumerate(){if x!=0.0{for (o,&weight)in out.iter_mut().zip(&w[i*EMBED..(i+1)*EMBED]){*o+=x*weight;}}}normalize(&mut out,1e-6);out}
fn raster_embedding(rgb:&[u8],m:&Model,c:&AtomicBool)->Result<Vec<f32>,String>{
 if rgb.len()!=SIDE*SIDE*3{return Err("E_VISUAL_INPUT: expected 96x96 RGB source-preprocessed raster".into());}
 let mut x:Vec<f32>=rgb.iter().map(|&v|v as f32/127.5-1.0).collect();let(mut h,mut w)=(SIDE,SIDE);
 for l in &m.layers{
  let oh=h.div_ceil(l.stride);let ow=w.div_ceil(l.stride);let mut y=vec![0.0f32;oh*ow*l.output];
  for row in 0..oh{check(c)?;for col in 0..ow{
   let dest=&mut y[(row*ow+col)*l.output..(row*ow+col+1)*l.output];
   dest.copy_from_slice(&l.b);
   for ky in 0..3{let yy=row*l.stride+ky;if yy==0||yy>h{continue;}for kx in 0..3{let xx=col*l.stride+kx;if xx==0||xx>w{continue;}
    let pixels=&x[((yy-1)*w+xx-1)*l.input..((yy-1)*w+xx)*l.input];
    for(ch,&v)in pixels.iter().enumerate(){
     let at=((ky*3+kx)*l.input+ch)*l.output;
     for (value,&weight)in dest.iter_mut().zip(&l.w[at..at+l.output]){*value+=v*weight;}
    }
   }}
   for v in dest{*v=v.max(0.0);}
  }}
  x=y;h=oh;w=ow;
 }
 let channels=48;let mut pooled=vec![0.0;6*channels];
 for (i,(y0,y1,x0,x1))in [(0,h,0,w),(0,h/2,0,w/2),(0,h/2,w/2,w),(h/2,h,0,w/2),(h/2,h,w/2,w)].into_iter().enumerate(){
  let count=((y1-y0)*(x1-x0)) as f32;
  for row in y0..y1{for col in x0..x1{let pixels=&x[(row*w+col)*channels..(row*w+col+1)*channels];for(ch,&v)in pixels.iter().enumerate(){pooled[i*channels+ch]+=v/count;}}}
 }
 for pixel in x.chunks_exact(channels){for (o,&v)in pooled[5*channels..].iter_mut().zip(pixel){*o=o.max(v);}}
 Ok(project(&pooled,&m.image_w))
}
fn text_embedding(text:&str,m:&Model,c:&AtomicBool)->Result<Vec<f32>,String>{
 let lower=text.to_lowercase();let mut counts=vec![0u32;TEXT];
 for word in lower.split(|ch:char|!ch.is_ascii_lowercase()&&!ch.is_ascii_digit()).filter(|v|!v.is_empty()){
  check(c)?;let hash=Sha256::digest(word.as_bytes());let ix=(u32::from_be_bytes(hash[..4].try_into().unwrap())as usize)%TEXT;counts[ix]=counts[ix].saturating_add(1);
 }
 let mut tf:Vec<f32>=counts.iter().zip(&m.idf).map(|(&n,&idf)|if n==0{0.0}else{(1.0+(n as f32).ln())*idf}).collect();
 normalize(&mut tf,1e-8);Ok(project(&tf,&m.text_w))
}
pub fn encode(rgb:&[u8],descriptions:&[String],memory:u64,c:&AtomicBool)->Result<(Vec<f32>,Vec<Vec<f32>>),String>{
 let need=(MODEL.len() as u64).saturating_mul(3).saturating_add(5<<20).saturating_add(descriptions.iter().map(|x|x.len()as u64+EMBED as u64*4).sum::<u64>());
 if memory<need{return Err(format!("E_RESOURCE: owned visual narrative request requires {need} bytes"));}
 let m=model(memory)?;check(c)?;
 let image=raster_embedding(rgb,m,c)?;let mut text=Vec::with_capacity(descriptions.len());
 for d in descriptions{text.push(text_embedding(d,m,c)?);}Ok((image,text))
}
pub fn execute_cancelable(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: source-preprocessed RGB bytes")?;
 let descriptions:Vec<String>=serde_json::from_value(q["narrativeCandidates"].clone()).map_err(|_|"E_VISUAL_INPUT: narrative candidate strings")?;
 if descriptions.is_empty()||descriptions.iter().any(|x|x.trim().is_empty()){return Err("E_VISUAL_INPUT: nonempty natural language hypotheses".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let (image,text)=encode(&rgb,&descriptions,memory,c)?;
 let mut scores:Vec<_>=text.iter().enumerate().map(|(i,v)|(i,v.iter().zip(&image).map(|(&a,&b)|a*b).sum::<f32>())).collect();
 scores.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));let m=model(memory)?;
 Ok(json!({"schema":"asterion.control.owned-photo-narrative-hypotheses/1","state":"ranked","rasterSha256":sha(&rgb),"rankedNarratives":scores.iter().map(|&(i,score)|json!({"candidateIndex":i,"text":descriptions[i],"similarity":score})).collect::<Vec<_>>(),
  "modelSha256":m.manifest["packedModelSha256"],"trainingPairCount":m.assessment["fitPairs"],"held":m.assessment["held"],"heldBaseline":m.assessment["heldBaseline"],
  "candidateHypothesesProvidedNotGenerated":true,"visualDescriptionVerified":false,"causalMeaningEstablished":false,"externalModel":false,"generalVisualQualified":false}))
}

const PROTOTYPES:&[u8]=include_bytes!("../../assets/visual/original-narrative-prototypes.i8");
const PROTOTYPE_TEXT:&str=include_str!("../../assets/visual/original-narrative-prototypes.json");
const PROTOTYPE_ASSESSMENT:&str=include_str!("../../assets/visual/original-narrative-prototype-assessment.json");
struct Prototypes{rows:Vec<Value>,assessment:Value}
static PROTOTYPE_BANK:OnceLock<Result<Prototypes,String>>=OnceLock::new();
fn prototypes(memory:u64,m:&Model)->Result<&'static Prototypes,String>{
 let need=(MODEL.len() as u64).saturating_mul(3).saturating_add(5<<20).saturating_add((PROTOTYPE_TEXT.len()as u64).saturating_mul(6)).saturating_add(PROTOTYPES.len()as u64);
 if memory<need{return Err(format!("E_RESOURCE: native original narrative analogue bank requires {need} bytes"));}
 PROTOTYPE_BANK.get_or_init(||{
  let a:Value=serde_json::from_str(PROTOTYPE_ASSESSMENT).map_err(|e|e.to_string())?;
  if a["schema"]!="asterion.control.owned-visual-narrative-prototype-bank/1"||a["packedVectorsSha256"]!=sha(PROTOTYPES)||a["prototypeMetadataSha256"]!=sha(PROTOTYPE_TEXT.as_bytes())||a["fittedModelSha256"]!=m.assessment["modelSha256"]||
   a["sourceManifestSha256"]!=m.assessment["sourceManifestSha256"]||a["qualifiedAsSourceAnalogueRanking"]!=true||a["fitOnly"]!=true||a["externalModel"]!=false||a["heldParametersUpdated"]!=false{return Err("E_INTEGRITY: original analogue bank and qualification".into());}
  let rows:Vec<Value>=serde_json::from_str(PROTOTYPE_TEXT).map_err(|e|e.to_string())?;
  if a["prototypeCount"].as_u64()!=Some(rows.len()as u64)||PROTOTYPES.len()!=rows.len()*EMBED{return Err("E_INTEGRITY: original analogue tensor dimensions".into());}
  for row in &rows{let text=row["sourceNarrative"].as_str().ok_or("E_INTEGRITY: original narrative prototype text")?;
   if row["sourceNarrativeSha256"]!=sha(text.as_bytes())||row["sourceImageId"].as_str().is_none_or(|x|x.is_empty()){return Err("E_INTEGRITY: original analogue source record".into());}}
  Ok(Prototypes{rows,assessment:a})
 }).as_ref().map_err(Clone::clone)
}
pub fn prototype_indices(image:&[f32],objective:Option<&str>,memory:u64,c:&AtomicBool)->Result<Vec<(usize,f32,Option<f32>)>,String>{
 if image.len()!=EMBED||image.iter().any(|v|!v.is_finite()){return Err("E_VISUAL_INPUT: original visual embedding".into());}
 let m=model(memory)?;let bank=prototypes(memory,m)?;
 let objective=objective.filter(|s|!s.trim().is_empty()).map(|text|text_embedding(text,m,c)).transpose()?;
 let mut scores=Vec::with_capacity(bank.rows.len());
 for (i,prototype)in PROTOTYPES.chunks_exact(EMBED).enumerate(){
  if i%64==0{check(c)?;}
  let score=image.iter().zip(prototype).map(|(&x,&q)|x*(q as i8 as f32)/127.0).sum::<f32>();
  let relevance=objective.as_ref().map(|text|text.iter().zip(prototype).map(|(&x,&q)|x*(q as i8 as f32)/127.0).sum::<f32>());
  scores.push((i,score,relevance));
 }
 scores.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));Ok(scores)
}
pub fn analogue_query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: source-preprocessed RGB bytes")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let m=model(memory)?;let bank=prototypes(memory,m)?;
 let image=raster_embedding(&rgb,m,c)?;let scores=prototype_indices(&image,q["objective"].as_str(),memory,c)?;
 // Every admitted source prototype is evaluated. The requested output count
 // only controls the presentation of analogue evidence.
 let limit=q["presentationCount"].as_u64().unwrap_or(3).min(scores.len()as u64)as usize;
 let rows=scores.iter().take(limit).map(|&(i,similarity,relevance)|{
  let mut row=bank.rows[i].clone();row["visualSimilarity"]=json!(similarity);row["objectiveTextSimilarity"]=json!(relevance);
  row["currentSceneTruthEstablished"]=json!(false);row
 }).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.owned-visual-source-analogues/1","state":"ranked","rasterSha256":sha(&rgb),"sourceAnalogueCandidates":rows,"allPrototypeCount":scores.len(),"objectiveComparedSeparately":q["objective"].as_str().is_some_and(|s|!s.trim().is_empty()),"modelSha256":m.manifest["packedModelSha256"],"prototypeBankSha256":bank.assessment["packedVectorsSha256"],"prototypeAssessment":bank.assessment["metrics"],"originalSource":bank.assessment["originalNarrativesSource"],"sourceLicense":"CC BY 4.0","sourceNarrativesDescribeDifferentOriginalImages":true,"visualDescriptionVerified":false,"generalVisualQualified":false,"externalModel":false}))
}
