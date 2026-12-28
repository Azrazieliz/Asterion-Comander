//! Owned original photo/narrative joint alignment. A similarity score is not
//! a verified observation, a generated description or general visual reasoning.
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::sync::{OnceLock,atomic::{AtomicBool,Ordering}};
#[path="vision_spatial_representation.rs"] mod vision_spatial_representation;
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
// Exact request-local numerical reuse. Same actual RGB bytes and original
// model weights imply the same convolution field, regardless of which native
// observer requested it. No prior image or user language survives the native
// request. Retained capacity is charged to a small fraction of its grant.
struct GridMemo{model:usize,width:usize,height:usize,source:Vec<u8>,grid:Vec<f32>,w:usize,h:usize,bytes:u64}
struct TextMemo{model:usize,text:String,vector:Vec<f32>,bytes:u64}
struct PrototypeMemo{vector:Vec<u32>,scores:std::sync::Arc<Vec<f32>>,bytes:u64}
#[derive(Default)]struct VisualMathCache{depth:usize,budget:u64,used:u64,grids:std::collections::VecDeque<GridMemo>,texts:std::collections::VecDeque<TextMemo>,prototype_scores:std::collections::VecDeque<PrototypeMemo>}
thread_local!{static VISUAL_MATH_CACHE:std::cell::RefCell<VisualMathCache>=std::cell::RefCell::new(VisualMathCache::default());}
fn trim_math(c:&mut VisualMathCache,target:u64){while c.used>target{let g=c.grids.front().map_or(0,|r|r.bytes);let t=c.texts.front().map_or(0,|r|r.bytes);let p=c.prototype_scores.front().map_or(0,|r|r.bytes);if g.max(t).max(p)==0{c.used=0;break;}let bytes=if p>=g&&p>=t{c.prototype_scores.pop_front().unwrap().bytes}else if g>=t{c.grids.pop_front().unwrap().bytes}else{c.texts.pop_front().unwrap().bytes};c.used=c.used.saturating_sub(bytes);}}
pub struct ExactVisualComputationScope{_local:std::marker::PhantomData<std::rc::Rc<()>>}
pub fn exact_visual_computation_scope(memory:u64)->ExactVisualComputationScope{VISUAL_MATH_CACHE.with(|v|{let mut v=v.borrow_mut();let budget=memory/32;if v.depth==0{v.grids.clear();v.texts.clear();v.prototype_scores.clear();v.used=0;v.budget=budget;}else{v.budget=v.budget.min(budget);let budget=v.budget;trim_math(&mut v,budget);}v.depth+=1;});ExactVisualComputationScope{_local:std::marker::PhantomData}}
impl Drop for ExactVisualComputationScope{fn drop(&mut self){VISUAL_MATH_CACHE.with(|v|{let mut v=v.borrow_mut();v.depth=v.depth.saturating_sub(1);if v.depth==0{v.grids.clear();v.texts.clear();v.prototype_scores.clear();v.used=0;v.budget=0;}});}}
/// Each output row is independent. Parallelize only sufficiently dense
/// original convolutional work; every destination coefficient keeps its
/// original ky/kx/channel accumulation order, so no numerical semantics or
/// learned precision is changed. Row slices are disjoint, no atomic sums.
fn convolve_rows(l:&Layer,x:&[f32],h:usize,w:usize,ow:usize,first:usize,y:&mut [f32],c:&AtomicBool)->Result<(),String>{
 let row_width=ow*l.output;for (local_row,dest_row) in y.chunks_exact_mut(row_width).enumerate(){check(c)?;let row=first+local_row;for col in 0..ow{let dest=&mut dest_row[col*l.output..(col+1)*l.output];dest.copy_from_slice(&l.b);for ky in 0..3{let yy=row*l.stride+ky;if yy==0||yy>h{continue;}for kx in 0..3{let xx=col*l.stride+kx;if xx==0||xx>w{continue;}let pixels=&x[((yy-1)*w+xx-1)*l.input..((yy-1)*w+xx)*l.input];for(ch,&v)in pixels.iter().enumerate(){let at=((ky*3+kx)*l.input+ch)*l.output;for(value,&weight)in dest.iter_mut().zip(&l.w[at..at+l.output]){*value+=v*weight;}}}}for v in dest{*v=v.max(0.0);}}}Ok(())
}
fn raster_feature_grid(rgb:&[u8],width:usize,height:usize,m:&Model,c:&AtomicBool)->Result<(Vec<f32>,usize,usize),String>{
 if width==0||height==0||width.checked_mul(height).and_then(|v|v.checked_mul(3))!=Some(rgb.len()){return Err("E_VISUAL_INPUT: exact original RGB raster dimensions".into());}check(c)?;let identity=m as *const Model as usize;
 let prior=VISUAL_MATH_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0{return None;}let i=cache.grids.iter().position(|v|v.model==identity&&v.width==width&&v.height==height&&v.source.as_slice()==rgb)?;let row=cache.grids.remove(i)?;let output=(row.grid.clone(),row.w,row.h);cache.grids.push_back(row);Some(output)});if let Some(v)=prior{check(c)?;return Ok(v);}
 let mut x:Vec<f32>=rgb.iter().map(|&v|v as f32/127.5-1.0).collect();let(mut h,mut w)=(height,width);
 let cpu=std::thread::available_parallelism().map(|v|v.get()).unwrap_or(1);
 for l in &m.layers{let oh=h.div_ceil(l.stride);let ow=w.div_ceil(l.stride);let mut y=vec![0.0f32;oh*ow*l.output];let operations=oh.saturating_mul(ow).saturating_mul(l.input).saturating_mul(l.output).saturating_mul(9);let workers=(operations/(1<<20)).max(1).min(cpu).min(oh.max(1));if workers==1{convolve_rows(l,&x,h,w,ow,0,&mut y,c)?;}else{let rows=oh.div_ceil(workers);let per=rows*ow*l.output;std::thread::scope(|scope|{let mut tasks=Vec::new();let input=&x;for(i,chunk)in y.chunks_mut(per).enumerate(){tasks.push(scope.spawn(move||convolve_rows(l,input,h,w,ow,i*rows,chunk,c)));}for task in tasks{task.join().map_err(|_|"E_INTERNAL: native exact convolution worker failed".to_owned())??;}Ok::<(),String>(())})?;}x=y;h=oh;w=ow;}
 check(c)?;let cost=(rgb.len()as u64).saturating_add((x.len()as u64).saturating_mul(4)).saturating_mul(2).saturating_add(512);VISUAL_MATH_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0||cost>cache.budget{return;}let target=cache.budget.saturating_sub(cost);trim_math(&mut cache,target);cache.used=cache.used.saturating_add(cost);cache.grids.push_back(GridMemo{model:identity,width,height,source:rgb.to_vec(),grid:x.clone(),w,h,bytes:cost});});Ok((x,w,h))
}

/// Expose the original learned convolutional feature field before spatial
/// averaging. This shares the same actual owned weights; no new model is
/// embedded and no crop label or target annotation is required.
pub fn dense_grid(rgb:&[u8],width:usize,height:usize,memory:u64,c:&AtomicBool)->Result<(Vec<f32>,usize,usize),String>{
 let cells=width.checked_mul(height).ok_or("E_RESOURCE: native feature field extent")? as u64;
 let buffer=cells.saturating_mul(64).saturating_add(4<<20);
 if buffer>memory{return Err(format!("E_RESOURCE: native dense feature field requires {buffer} bytes"));}
 let m=model(memory.saturating_sub(buffer))?;raster_feature_grid(rgb,width,height,m,c)
}
fn raster_pooled(rgb:&[u8],m:&Model,c:&AtomicBool)->Result<Vec<f32>,String>{
 if rgb.len()!=SIDE*SIDE*3{return Err("E_VISUAL_INPUT: expected 96x96 RGB source-preprocessed raster".into());}
 let (x,w,h)=raster_feature_grid(rgb,SIDE,SIDE,m,c)?;Ok(pool_feature_grid(&x,w,h))
}
fn pool_feature_grid(x:&[f32],w:usize,h:usize)->Vec<f32>{
 let channels=48;let mut pooled=vec![0.0;6*channels];
 for (i,(y0,y1,x0,x1))in [(0,h,0,w),(0,h/2,0,w/2),(0,h/2,w/2,w),(h/2,h,0,w/2),(h/2,h,w/2,w)].into_iter().enumerate(){
  let count=((y1-y0)*(x1-x0)) as f32;
  for row in y0..y1{for col in x0..x1{let pixels=&x[(row*w+col)*channels..(row*w+col+1)*channels];for(ch,&v)in pixels.iter().enumerate(){pooled[i*channels+ch]+=v/count;}}}
 }
 for pixel in x.chunks_exact(channels){for (o,&v)in pooled[5*channels..].iter_mut().zip(pixel){*o=o.max(v);}}
 pooled
}
fn raster_embedding(rgb:&[u8],m:&Model,c:&AtomicBool)->Result<Vec<f32>,String>{Ok(project(&raster_pooled(rgb,m,c)?,&m.image_w))}
fn text_embedding(text:&str,m:&Model,c:&AtomicBool)->Result<Vec<f32>,String>{
 check(c)?;let identity=m as *const Model as usize;let prior=VISUAL_MATH_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0{return None;}let i=cache.texts.iter().position(|row|row.model==identity&&row.text==text)?;let row=cache.texts.remove(i)?;let output=row.vector.clone();cache.texts.push_back(row);Some(output)});if let Some(v)=prior{check(c)?;return Ok(v);}
 let lower=text.to_lowercase();let mut counts=vec![0u32;TEXT];
 for word in lower.split(|ch:char|!ch.is_ascii_lowercase()&&!ch.is_ascii_digit()).filter(|v|!v.is_empty()){
  check(c)?;let hash=Sha256::digest(word.as_bytes());let ix=(u32::from_be_bytes(hash[..4].try_into().unwrap())as usize)%TEXT;counts[ix]=counts[ix].saturating_add(1);
 }
 let mut tf:Vec<f32>=counts.iter().zip(&m.idf).map(|(&n,&idf)|if n==0{0.0}else{(1.0+(n as f32).ln())*idf}).collect();
 normalize(&mut tf,1e-8);let output=project(&tf,&m.text_w);check(c)?;let cost=(text.len()as u64).saturating_add((output.len()as u64).saturating_mul(4)).saturating_mul(2).saturating_add(256);VISUAL_MATH_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0||cost>cache.budget{return;}let target=cache.budget.saturating_sub(cost);trim_math(&mut cache,target);cache.used=cache.used.saturating_add(cost);cache.texts.push_back(TextMemo{model:identity,text:text.into(),vector:output.clone(),bytes:cost});});Ok(output)
}
pub fn encode(rgb:&[u8],descriptions:&[String],memory:u64,c:&AtomicBool)->Result<(Vec<f32>,Vec<Vec<f32>>),String>{
 let need=(MODEL.len() as u64).saturating_mul(3).saturating_add(5<<20).saturating_add(descriptions.iter().map(|x|x.len()as u64+EMBED as u64*4).sum::<u64>());
 if memory<need{return Err(format!("E_RESOURCE: owned visual narrative request requires {need} bytes"));}
 let m=model(memory)?;check(c)?;
 let image=raster_embedding(rgb,m,c)?;let mut text=Vec::with_capacity(descriptions.len());
 for d in descriptions{text.push(text_embedding(d,m,c)?);}Ok((image,text))
}
/// Enrolled class heads are not needed to learn a new concept from actual
/// source examples. Expose both learned image and pre-class pooled features
/// with exact native encoder revision.
pub(crate) fn original_open_visual_descriptor(rgb:&[u8],memory:u64,c:&AtomicBool)->Result<(Vec<f32>,Vec<f32>,String),String>{let m=model(memory)?;let pooled=raster_pooled(rgb,m,c)?;let embedding=project(&pooled,&m.image_w);let pin=m.manifest["packedModelSha256"].as_str().ok_or("E_INTEGRITY: exact native source encoder revision")?.to_owned();Ok((embedding,pooled,pin))}
/// Preserve the actual pre-pooling spatial composition from the same
/// native convolution, alongside the exact existing embedding and pool.
pub(crate) fn original_open_visual_compositional_descriptor(rgb:&[u8],memory:u64,c:&AtomicBool)->Result<(Vec<f32>,Vec<f32>,String,Vec<f32>,Value,Vec<f32>,usize,usize),String>{let m=model(memory)?;if rgb.len()!=SIDE*SIDE*3{return Err("E_VISUAL_INPUT: original crop extent".into());}let (grid,w,h)=raster_feature_grid(rgb,SIDE,SIDE,m,c)?;let pooled=pool_feature_grid(&grid,w,h);let embedding=project(&pooled,&m.image_w);let pin=m.manifest["packedModelSha256"].as_str().ok_or("E_INTEGRITY: exact native source encoder revision")?.to_owned();let (composition,receipt)=vision_spatial_representation::represent(&grid,w,h,rgb,c)?;Ok((embedding,pooled,pin,composition,receipt,grid,w,h))}
/// Exact linear decomposition of a specified native image-embedding
/// direction across the actual pre-pooling activation field. Max pooling is
/// apportioned equally across tied maxima. Sum of signed source-cell
/// contributions reproduces the existing normalized embedding alignment;
/// this is native model attribution, not proof of a physical referent.
pub(crate) fn original_spatial_direction_evidence(grid:&[f32],w:usize,h:usize,direction:&[f32],memory:u64,c:&AtomicBool)->Result<(Vec<f64>,f64),String>{let m=model(memory)?;let ch=48;if w<2||h<2||grid.len()!=w*h*ch||direction.len()!=EMBED||direction.iter().any(|x|!x.is_finite()){return Err("E_INTEGRITY: native spatial direction evidence extent".into());}let expected=pool_feature_grid(grid,w,h);let mut projection=vec![0f32;EMBED];let mut weights=vec![0f64;ch*6];for(i,&p)in expected.iter().enumerate(){check(c)?;for j in 0..EMBED{projection[j]+=p*m.image_w[i*EMBED+j];weights[i]+=m.image_w[i*EMBED+j]as f64*direction[j]as f64;}}let n=projection.iter().map(|x|x*x).sum::<f32>().sqrt().max(1e-6)as f64;let mut max_count=vec![0usize;ch];for a in grid.chunks_exact(ch){for(j,&v)in a.iter().enumerate(){if v==expected[5*ch+j]{max_count[j]+=1;}}}let mut evidence=vec![0f64;w*h];for y in 0..h{check(c)?;for x in 0..w{let q=usize::from(x>=w/2)+2*usize::from(y>=h/2);let qw=if x<w/2{w/2}else{w-w/2};let qh=if y<h/2{h/2}else{h-h/2};let k=y*w+x;for j in 0..ch{let a=grid[k*ch+j]as f64;let global=weights[j]/(w*h)as f64;let quadrant=weights[(q+1)*ch+j]/(qw*qh)as f64;let max=if grid[k*ch+j]==expected[5*ch+j]{weights[5*ch+j]/max_count[j].max(1)as f64}else{0.};evidence[k]+=a*(global+quadrant+max)/n;}}}let exact=projection.iter().zip(direction).map(|(&x,&q)|x as f64*q as f64/n).sum();Ok((evidence,exact))}
/// Exact owned text vectors for source phrase comparison. Reusing the
/// validated text space does not require rerunning the image convolution.
pub(crate) fn source_phrase_vectors(descriptions:&[String],memory:u64,c:&AtomicBool)->Result<Vec<Vec<f32>>,String>{
 let working=descriptions.iter().map(|d|(d.len()as u64).saturating_mul(8)).max().unwrap_or(0);
 let retained=(descriptions.len()as u64).saturating_mul(EMBED as u64*4+128);
 let needed=(MODEL.len()as u64).saturating_mul(3).saturating_add(5<<20).saturating_add(working).saturating_add(retained);
 if memory<needed{return Err(format!("E_RESOURCE: native visual phrase evidence vectors require {needed} bytes of current allocation"));}
 let m=model(memory)?;descriptions.iter().map(|d|{check(c)?;text_embedding(d,m,c)}).collect()
}
/// Compare goal language to source-derived visual concepts using the owned
/// caption-trained text space. Text-to-text alignment is not visual evidence
/// or a verified relevance probability; the caller retains original witnesses.
/// Reuse the owned cross-modal text embedding against actual original-image
/// embeddings previously extracted from exact source crop bytes. The returned
/// vector is a conditional alignment basis, not a visual observation.
pub(crate) fn original_source_visual_goal_embedding(text:&str,memory:u64,c:&AtomicBool)->Result<(Vec<f32>,String),String>{if text.trim().is_empty()||text.len()>4096{return Err("E_RESOURCE: native original source visual objective text extent".into());}let m=model(memory)?;let vector=text_embedding(text,m,c)?;let pin=m.manifest["packedModelSha256"].as_str().ok_or("E_INTEGRITY: exact native source encoder revision")?.to_owned();if vector.len()!=96||vector.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: native original source goal embedding width".into());}Ok((vector,pin))}
pub fn source_goal_language_alignment(objective:&str,candidates:&[String],memory:u64,c:&AtomicBool)->Result<Value,String>{
 if objective.trim().is_empty()||candidates.is_empty(){return Err("E_INPUT: visual source goal and candidate text required".into());}
 let text_extent=(objective.len()as u64).max(candidates.iter().map(|v|v.len()as u64).max().unwrap_or(0)).saturating_mul(8);
 let needed=(MODEL.len()as u64).saturating_mul(3).saturating_add(5<<20).saturating_add(text_extent).saturating_add((candidates.len()as u64).saturating_mul(1024));
 if memory<needed{return Err(format!("E_RESOURCE: visual source goal-language scope requires {needed} bytes of current allocation"));}
 let m=model(memory)?;let q=text_embedding(objective,m,c)?;let mut rows=Vec::new();for(i,candidate)in candidates.iter().enumerate(){check(c)?;let x=text_embedding(candidate,m,c)?;let value=q.iter().zip(x).map(|(&a,b)|a*b).sum::<f32>();rows.push(json!({"index":i,"uncalibratedSourceLanguageAlignment":value,"candidateTextSha256":sha(candidate.as_bytes())}));}Ok(json!({"schema":"asterion.control.owned-visual-language-goal-alignment/1","modelSha256":m.manifest["packedModelSha256"],"objectiveSha256":sha(objective.as_bytes()),"candidateAlignments":rows,"textAlignmentNotVisualObservation":true,"externalModel":false}))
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
/// Independent original analogue rows share no accumulation state. Reuse the
/// complete exact native rank evidence for a repeated source/role embedding,
/// and parallelize large original banks without altering per-score arithmetic.
fn cached_prototype_scores(vector:&[f32])->Option<std::sync::Arc<Vec<f32>>>{VISUAL_MATH_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0{return None;}let i=cache.prototype_scores.iter().position(|v|v.vector.len()==vector.len()&&v.vector.iter().zip(vector).all(|(&x,&y)|x==y.to_bits()))?;let row=cache.prototype_scores.remove(i)?;let output=row.scores.clone();cache.prototype_scores.push_back(row);Some(output)})}
fn all_prototype_scores(vector:&[f32],n:usize,memory:u64,c:&AtomicBool)->Result<std::sync::Arc<Vec<f32>>,String>{check(c)?;if vector.len()!=EMBED||vector.iter().any(|v|!v.is_finite())||PROTOTYPES.len()!=n.saturating_mul(EMBED){return Err("E_INTEGRITY: original native analogue score inventory".into());}if (n as u64).saturating_mul(4)>memory/4{return Err("E_RESOURCE: native analogue similarity vector".into());}if let Some(v)=cached_prototype_scores(vector){if v.len()==n{check(c)?;return Ok(v);}}
 let mut scores=vec![0.0f32;n];let workers=(n.saturating_mul(EMBED)/(1<<20)).max(1).min(std::thread::available_parallelism().map(|x|x.get()).unwrap_or(1)).min(n.max(1));let score_rows=|first:usize,rows:&mut[f32]|->Result<(),String>{for(i,v)in rows.iter_mut().enumerate(){if i%64==0{check(c)?;}let start=(first+i)*EMBED;let prototype=&PROTOTYPES[start..start+EMBED];*v=vector.iter().zip(prototype).map(|(&x,&q)|x*(q as i8 as f32)/127.0).sum::<f32>();}Ok(())};if workers==1{score_rows(0,&mut scores)?;}else{let each=n.div_ceil(workers);std::thread::scope(|scope|{let f=&score_rows;let mut tasks=Vec::new();for(i,chunk)in scores.chunks_mut(each).enumerate(){tasks.push(scope.spawn(move||f(i*each,chunk)));}for task in tasks{task.join().map_err(|_|"E_INTERNAL: original analogue score worker failed".to_owned())??;}Ok::<(),String>(())})?;}check(c)?;let scores=std::sync::Arc::new(scores);let cost=(n as u64).saturating_mul(4).saturating_add((vector.len()as u64)*4).saturating_mul(2).saturating_add(512);VISUAL_MATH_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0||cost>cache.budget{return;}let target=cache.budget.saturating_sub(cost);trim_math(&mut cache,target);cache.used=cache.used.saturating_add(cost);cache.prototype_scores.push_back(PrototypeMemo{vector:vector.iter().map(|v|v.to_bits()).collect(),scores:scores.clone(),bytes:cost});});Ok(scores)}
pub fn prototype_indices(image:&[f32],objective:Option<&str>,memory:u64,c:&AtomicBool)->Result<Vec<(usize,f32,Option<f32>)>,String>{
 if image.len()!=EMBED||image.iter().any(|v|!v.is_finite()){return Err("E_VISUAL_INPUT: original visual embedding".into());}
 let m=model(memory)?;let bank=prototypes(memory,m)?;
 let objective=objective.filter(|s|!s.trim().is_empty()).map(|text|text_embedding(text,m,c)).transpose()?;
 let native=all_prototype_scores(image,bank.rows.len(),memory,c)?;let relevance=objective.as_ref().map(|text|all_prototype_scores(text,bank.rows.len(),memory,c)).transpose()?;let mut scores=native.iter().enumerate().map(|(i,&score)|(i,score,relevance.as_ref().map(|v|v[i]))).collect::<Vec<_>>();
 scores.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));Ok(scores)
}
/// Exact leading source analogues. Visual rank uses precisely the same
/// all-prototype dot product and deterministic tie-break as the full rank.
/// Objective alignment is calculated only for the actually retained
/// visual witnesses: it never changes the rank, so scoring it on every
/// discarded prototype for every current crop wastes substantial work.
pub(crate) fn prototype_top_indices(image:&[f32],objective_vector:Option<&[f32]>,limit:usize,memory:u64,c:&AtomicBool)->Result<(Vec<(usize,f32,Option<f32>)>,usize),String>{let(rows,n,_)=prototype_top_indices_with_scores(image,objective_vector,limit,memory,c)?;Ok((rows,n))}
/// Exact per-prototype similarities retained once per actual source crop.
/// Same-source contrastive regional ranking reuses these actual native image
/// embeddings without a second convolution or rescoring the entire bank.
pub(crate) fn prototype_top_indices_with_scores(image:&[f32],objective_vector:Option<&[f32]>,limit:usize,memory:u64,c:&AtomicBool)->Result<(Vec<(usize,f32,Option<f32>)>,usize,Vec<f32>),String>{if image.len()!=EMBED||image.iter().any(|v|!v.is_finite())||objective_vector.is_some_and(|v|v.len()!=EMBED||v.iter().any(|x|!x.is_finite())){return Err("E_VISUAL_INPUT: original visual embedding extent".into());}let m=model(memory)?;let bank=prototypes(memory,m)?;let n=bank.rows.len();let budget=(n as u64).saturating_mul(20);if budget>memory/4{return Err(format!("E_RESOURCE: native analogue rank requires {budget} bytes"));}let actual=all_prototype_scores(image,n,memory,c)?;let original=actual.as_ref().clone();let mut scores=actual.iter().enumerate().map(|(i,&score)|(i,score)).collect::<Vec<_>>();let ordering=|a:&(usize,f32),b:&(usize,f32)|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0));let keep=limit.min(n);if keep==0{return Ok((vec![],n,original));}if keep<scores.len(){scores.select_nth_unstable_by(keep,ordering);scores.truncate(keep);}scores.sort_by(ordering);let rows=scores.into_iter().map(|(i,sim)|(i,sim,prototype_objective_score(i,objective_vector))).collect();Ok((rows,n,original))}
pub(crate) fn prototype_objective_score(i:usize,objective_vector:Option<&[f32]>)->Option<f32>{let v=objective_vector?;if v.len()!=EMBED{return None;}if let Some(scores)=cached_prototype_scores(v){if let Some(&score)=scores.get(i){return Some(score);}}let start=i.checked_mul(EMBED)?;let original=PROTOTYPES.get(start..start.checked_add(EMBED)?)?;Some(v.iter().zip(original).map(|(&x,&q)|x*(q as i8 as f32)/127.0).sum::<f32>())}
/// Internal source bank access for cross-view semantic induction. It returns
/// the exact immutable fit-caption receipts, never labels inferred from an
/// unrelated caller or a second external model.
/// Exact packed original fit-source visual embeddings, exposed only after the
/// existing corpus/model revision and source provenance verification.
pub(crate) fn original_analogue_vector(index:usize,memory:u64)->Result<Vec<f32>,String>{let m=model(memory)?;let b=prototypes(memory,m)?;if index>=b.rows.len(){return Err("E_INTEGRITY: source analogue index".into());}let start=index*EMBED;Ok(PROTOTYPES[start..start+EMBED].iter().map(|&v|(v as i8 as f32)/127.).collect())}
pub(crate) fn original_analogue_bank(memory:u64)->Result<(&'static [Value],Value),String>{let m=model(memory)?;let b=prototypes(memory,m)?;Ok((&b.rows,json!({"modelSha256":m.manifest["packedModelSha256"],"sourcePrototypeMetadataSha256":b.assessment["prototypeMetadataSha256"],"exactFitPrototypeCount":b.rows.len(),"externalModel":false})))}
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
 let mut result=json!({"schema":"asterion.control.owned-visual-source-analogues/1","state":"ranked","rasterSha256":sha(&rgb),"sourceAnalogueCandidates":rows,"allPrototypeCount":scores.len(),"objectiveComparedSeparately":q["objective"].as_str().is_some_and(|s|!s.trim().is_empty()),"modelSha256":m.manifest["packedModelSha256"],"prototypeBankSha256":bank.assessment["packedVectorsSha256"],"prototypeAssessment":bank.assessment["metrics"],"originalSource":bank.assessment["originalNarrativesSource"],"sourceLicense":"CC BY 4.0","sourceNarrativesDescribeDifferentOriginalImages":true,"visualDescriptionVerified":false,"generalVisualQualified":false,"externalModel":false});
 if q["includeCurrentConceptHypotheses"]==true{result["currentImageConceptHypotheses"]=concepts_from_embedding(&image,q["objective"].as_str(),memory,c)?;}
 Ok(result)
}

// Owned concept head fitted on actual human-verified source labels. This
// is a different mechanism from analogous photo retrieval: a current-image
// score, with unknown training labels excluded rather than treated negative.
const CONCEPT_PACKED:&[u8]=include_bytes!("../../assets/visual/original-visual-concept-head.f32");
const CONCEPT_ASSESSMENT:&str=include_str!("../../assets/visual/original-visual-concept-head-assessment.json");
struct Concepts{weights:Vec<f32>,ids:Vec<String>,names:Vec<String>,assessment:Value}
static CONCEPTS:OnceLock<Result<Concepts,String>>=OnceLock::new();
fn concept_model(memory:u64,m:&Model)->Result<&'static Concepts,String>{
 let need=(CONCEPT_PACKED.len()as u64).saturating_mul(2).saturating_add(CONCEPT_ASSESSMENT.len()as u64*5).saturating_add(5<<20);
 if memory<need{return Err(format!("E_RESOURCE: native original concept head requires {need} bytes"));}
 CONCEPTS.get_or_init(||{
  let a:Value=serde_json::from_str(CONCEPT_ASSESSMENT).map_err(|e|e.to_string())?;
  if a["schema"]!="asterion.control.owned-visual-concept-head/1"||a["weightsSha256"]!=sha(CONCEPT_PACKED)||a["originalFittedEncoderSha256"]!=m.assessment["modelSha256"]||a["originalSourceManifestSha256"]!=m.assessment["sourceManifestSha256"]||a["mode"]!="embedding"||a["featureCount"]!=EMBED||a["unknownLabelIgnored"]!=true||a["externalModel"]!=false||a["heldParametersUpdated"]!=false||a["heldOpenedAfterSelectionFrozen"]!=true||a["qualifiedVisualConceptRanking"]!=true{return Err("E_INTEGRITY: original concept head source and scope".into());}
  let ids:Vec<String>=serde_json::from_value(a["sourceClassIds"].clone()).map_err(|_|"E_INTEGRITY: original concept class IDs")?;
  let names:Vec<String>=serde_json::from_value(a["sourceClassNames"].clone()).map_err(|_|"E_INTEGRITY: original concept class names")?;
  if ids.is_empty()||ids.len()!=names.len()||ids.iter().collect::<std::collections::BTreeSet<_>>().len()!=ids.len()||CONCEPT_PACKED.len()!=(EMBED+1)*ids.len()*4{return Err("E_INTEGRITY: original concept tensor dimensions".into());}
  let weights=CONCEPT_PACKED.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();if weights.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: nonfinite concept head weights".into());}
  Ok(Concepts{weights,ids,names,assessment:a})
 }).as_ref().map_err(Clone::clone)
}
fn logits_from_embedding(image:&[f32],head:&Concepts,c:&AtomicBool)->Result<Vec<f32>,String>{
 if image.len()!=EMBED||image.iter().any(|v|!v.is_finite()){return Err("E_VISUAL_INPUT: original own visual embedding".into());}
 check(c)?;let k=head.ids.len();let mut logits=head.weights[EMBED*k..].to_vec();
 for(i,&v)in image.iter().enumerate(){for(j,score)in logits.iter_mut().enumerate(){*score+=v*head.weights[i*k+j];}}
 Ok(logits)
}
pub fn concept_logits(rgb:&[u8],memory:u64,c:&AtomicBool)->Result<Vec<f32>,String>{
 let m=model(memory)?;let head=concept_model(memory,m)?;let image=raster_embedding(rgb,m,c)?;logits_from_embedding(&image,head,c)
}
fn concepts_from_embedding(image:&[f32],objective:Option<&str>,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let m=model(memory)?;let head=concept_model(memory,m)?;let logits=logits_from_embedding(image,head,c)?;
 let objective=objective.filter(|v|!v.trim().is_empty()).map(|v|text_embedding(v,m,c)).transpose()?;
 let mut relevance=vec![];
 for name in &head.names{check(c)?;relevance.push(if let Some(query)=&objective{let candidate=text_embedding(name,m,c)?;Some(query.iter().zip(candidate).map(|(&a,b)|a*b).sum::<f32>())}else{None});}
 // Maintain separate visual and language scores. Pareto layers express a
 // joint ordering without fabricating a calibrated scalar relevance model.
 let learned_mention=if objective.is_some(){Some(mention_logits(&logits,&relevance.iter().map(|r|r.unwrap()).collect::<Vec<_>>(),head,m,memory)?)}else{None};
 let mut layers=vec![0usize;logits.len()];
 if objective.is_some(){
  let mut remaining=(0..logits.len()).collect::<std::collections::BTreeSet<_>>();let mut rank=0;
  while !remaining.is_empty(){
   check(c)?;let front=remaining.iter().filter(|&&i|!remaining.iter().any(|&j|j!=i&&logits[j]>=logits[i]&&relevance[j].unwrap()>=relevance[i].unwrap()&&(logits[j]>logits[i]||relevance[j].unwrap()>relevance[i].unwrap()))).copied().collect::<Vec<_>>();
   if front.is_empty(){return Err("E_INVARIANT: original visual relevance ordering".into());}for i in front{layers[i]=rank;remaining.remove(&i);}rank+=1;
  }
 }
 let mut indices=(0..logits.len()).collect::<Vec<_>>();
 indices.sort_by(|&a,&b|layers[a].cmp(&layers[b]).then(logits[b].total_cmp(&logits[a])).then(a.cmp(&b)));
 let mut mention_order=(0..logits.len()).collect::<Vec<_>>();if let Some(sc)=&learned_mention{mention_order.sort_by(|&a,&b|sc[b].total_cmp(&sc[a]).then(a.cmp(&b)));}
 let rows=indices.into_iter().map(|i|json!({"classIndex":i,"sourceClassId":head.ids[i],"label":head.names[i],"visualLogit":logits[i],"learnedPositiveScore":1./(1.+(-logits[i]).exp()),"objectiveTextSimilarity":relevance[i],"objectiveMentionLogit":learned_mention.as_ref().map(|scores|scores[i]),"jointParetoLayer":if objective.is_some(){Some(layers[i])}else{None},"currentSceneTruthEstablished":false})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.owned-current-image-concept-hypotheses/1","state":"ranked","allSourceConceptCount":head.ids.len(),"conceptHypotheses":rows,"objectiveMentionRanking":if objective.is_some(){Some(mention_order)}else{None},"objectiveMentionRankingScope":"learned explicit narrative concept mentions among verified labels, not arbitrary established relevance","objectiveComparedSeparately":objective.is_some(),"sourceDomain":"original-photo-verified-labels","objectiveOrdering":"nondominated layers; separate learned visual and text similarity scores","originalEncoderSha256":m.manifest["packedModelSha256"],"conceptHeadSha256":head.assessment["weightsSha256"],"heldMetrics":{"knownLabelPairs":head.assessment["held"]["verifiedLabelPairs"],"knownClasses":head.assessment["held"]["verifiedClasses"],"macroAuc":head.assessment["held"]["macroRocAuc"],"macroAveragePrecision":head.assessment["held"]["macroAveragePrecision"]},"unknownLabelsTreatedAsNegative":false,"verifiedSceneTruthEstablished":false,"objectLocalizationEstablished":false,"generalVisualQualified":false,"externalModel":false}))
}
/// Compact actual source context assessed by the existing locally fitted
/// verified-label head. Uses the already computed original visual embedding,
/// without re-encoding or copying labels from analogue images. Per-class
/// historical discrimination is available for conditional interpretation;
/// none of these numbers is a calibrated probability for a novel raster.
pub(crate) fn source_context_classes(image:&[f32],memory:u64,c:&AtomicBool)->Result<Value,String>{
 let m=model(memory)?;let head=concept_model(memory,m)?;let scores=logits_from_embedding(image,head,c)?;
 let mut order=(0..scores.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|scores[b].total_cmp(&scores[a]).then(a.cmp(&b)));
 let assessed=head.assessment["held"]["classes"].as_array().ok_or("E_INTEGRITY: original photo class qualification rows")?;
 if assessed.len()!=scores.len(){return Err("E_INTEGRITY: original photo class qualification scope".into());}
 let rows=order.into_iter().enumerate().map(|(rank,i)|json!({"sourceClassId":head.ids[i],"label":head.names[i],"actualVisualRelativeRank":rank+1,"actualVisualLogit":scores[i],"originalIndependentPhotoClassDiscrimination":assessed[i],"positiveSourceLabelHypothesisOnly":true})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.owned-verified-photo-label-source-context/1","originalEncoderSha256":m.manifest["packedModelSha256"],"originalConceptHeadSha256":head.assessment["weightsSha256"],"actualAllVerifiedLabelClassScores":rows,"sourceClassCount":scores.len(),"originalPhotoConditionedNotCropLocalization":true,"novelSourceClassIdentityEstablished":false,"externalModel":false}))
}
pub fn concept_query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: source-preprocessed RGB bytes")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let m=model(memory)?;let image=raster_embedding(&rgb,m,c)?;
 let mut result=concepts_from_embedding(&image,q["objective"].as_str(),memory,c)?;result["rasterSha256"]=json!(sha(&rgb));Ok(result)
}

#[cfg(test)]
mod concept_tests{
 use super::*;
 #[test]fn visual_concept_hypotheses_keep_objective_and_image_scores_distinct(){
  let c=AtomicBool::new(false);let q=json!({"rgb96":vec![128u8;SIDE*SIDE*3],"objective":"Describe relevant visual objects","grant":{"memoryBytes":64<<20}});
  let r=concept_query(&q,&c).unwrap();let rows=r["conceptHypotheses"].as_array().unwrap();assert_eq!(rows.len(),r["allSourceConceptCount"].as_u64().unwrap()as usize);
  assert_eq!(r["verifiedSceneTruthEstablished"],false);assert_eq!(r["objectLocalizationEstablished"],false);assert_eq!(r["objectiveComparedSeparately"],true);assert!(rows.windows(2).all(|p|p[0]["jointParetoLayer"].as_u64()<=p[1]["jointParetoLayer"].as_u64()));
  assert!(rows.iter().all(|v|v["objectiveTextSimilarity"].is_number()&&v["visualLogit"].is_number()&&v["currentSceneTruthEstablished"]==false));
  c.store(true,Ordering::Release);assert!(concept_query(&q,&c).is_err());
 }
}

// Learned joint visual/language explicit narrative mention association. The
// underlying evidence remains separate, neither score verifies scene meaning.
const MENTION_PACKED:&[u8]=include_bytes!("../../assets/visual/original-visual-objective-ranker.f32");
const MENTION_ASSESSMENT:&str=include_str!("../../assets/visual/original-visual-objective-ranker-assessment.json");
static MENTION:OnceLock<Result<Vec<f32>,String>>=OnceLock::new();
fn mention_logits(visual:&[f32],text:&[f32],head:&Concepts,m:&Model,memory:u64)->Result<Vec<f32>,String>{
 if visual.len()!=head.ids.len()||text.len()!=visual.len()||memory<(1<<20){return Err("E_RESOURCE: original objective mention extent".into());}
 let w=MENTION.get_or_init(||{
  let a:Value=serde_json::from_str(MENTION_ASSESSMENT).map_err(|e|e.to_string())?;
  if a["schema"]!="asterion.control.owned-visual-objective-mention-ranker/1"||a["weightsSha256"]!=sha(MENTION_PACKED)||a["originalConceptHeadSha256"]!=head.assessment["weightsSha256"]||a["originalEncoderSha256"]!=m.assessment["modelSha256"]||a["heldParametersUpdated"]!=false||a["qualifiedExplicitMentionRanking"]!=true||a["externalModel"]!=false||MENTION_PACKED.len()!=7*4{return Err("E_INTEGRITY: original objective mention model".into());}
  let w=MENTION_PACKED.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();if w.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: original objective mention coefficients".into());}Ok(w)
 }).as_ref().map_err(Clone::clone)?;
 Ok(visual.iter().zip(text).map(|(&v,&t)|{let p=1./(1.+(-v).exp());[v,t,p,p*t,v*t,t*t].iter().zip(&w[..6]).map(|(&f,&w)|f*w).sum::<f32>()+w[6]}).collect())
}
pub fn concept_objective_scores(rgb:&[u8],objective:&str,memory:u64,c:&AtomicBool)->Result<(Vec<f32>,Vec<f32>),String>{
 let m=model(memory)?;let head=concept_model(memory,m)?;let image=raster_embedding(rgb,m,c)?;let logits=logits_from_embedding(&image,head,c)?;
 let query=text_embedding(objective,m,c)?;let mut relevance=vec![];for name in &head.names{check(c)?;let candidate=text_embedding(name,m,c)?;relevance.push(query.iter().zip(candidate).map(|(&a,b)|a*b).sum::<f32>());}
 let joint=mention_logits(&logits,&relevance,head,m,memory)?;Ok((logits,joint))
}

const REGION_PACKED:&[u8]=include_bytes!("../../assets/visual/original-visual-region-head.f32");
const REGION_ASSESSMENT:&str=include_str!("../../assets/visual/original-visual-region-head-assessment.json");
struct RegionHead{weights:Vec<f32>,ids:Vec<String>,names:Vec<String>,assessment:Value}
static REGION:OnceLock<Result<RegionHead,String>>=OnceLock::new();
fn region_model(memory:u64,m:&Model)->Result<&'static RegionHead,String>{
 if memory<((REGION_PACKED.len()*2+REGION_ASSESSMENT.len()*5)as u64+(5<<20)){return Err("E_RESOURCE: original region head physical memory".into());}
 REGION.get_or_init(||{
  let a:Value=serde_json::from_str(REGION_ASSESSMENT).map_err(|e|e.to_string())?;
  if a["schema"]!="asterion.control.owned-visual-annotated-region-head/1"||a["weightsSha256"]!=sha(REGION_PACKED)||a["originalFittedEncoderSha256"]!=m.assessment["modelSha256"]||a["mode"]!="pool"||a["featureCount"]!=288||a["qualifiedAnnotatedRegionRanking"]!=true||a["heldImagesDisjointFromOriginalEncoderFitAndSelection"]!=true||a["heldParametersUpdated"]!=false||a["externalModel"]!=false{return Err("E_INTEGRITY: original annotated region source and model".into());}
  let ids:Vec<String>=serde_json::from_value(a["sourceClassIds"].clone()).map_err(|_|"E_INTEGRITY: source region class IDs")?;let names:Vec<String>=serde_json::from_value(a["sourceClassNames"].clone()).map_err(|_|"E_INTEGRITY: source region class names")?;
  if ids.is_empty()||ids.len()!=names.len()||REGION_PACKED.len()!=289*ids.len()*4{return Err("E_INTEGRITY: original source region head dimensions".into());}
  let w=REGION_PACKED.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();if w.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: original region head nonfinite coefficients".into());}
  Ok(RegionHead{weights:w,ids,names,assessment:a})
 }).as_ref().map_err(Clone::clone)
}
fn region_from_pool(pool:&[f32],head:&RegionHead)->Result<Vec<f32>,String>{
 if pool.len()!=288{return Err("E_VISUAL_INPUT: original region pooled feature size".into());}let k=head.ids.len();let mut scores=head.weights[288*k..].to_vec();for(i,&p)in pool.iter().enumerate(){for(j,v)in scores.iter_mut().enumerate(){*v+=p*head.weights[i*k+j];}}Ok(scores)
}
pub fn region_logits(rgb:&[u8],memory:u64,c:&AtomicBool)->Result<Vec<f32>,String>{let m=model(memory)?;let head=region_model(memory,m)?;let pool=raster_pooled(rgb,m,c)?;region_from_pool(&pool,head)}
// These candidate profiles enroll the source categories from observed
// source support, not a manually selected application vocabulary. The
// previous validated head remains intact and stays the default.
const EXPANDED_POOL:&[u8]=include_bytes!("../../assets/visual/original-expanded-relation-region-pooled.f32");
const EXPANDED_POOL_ASSESSMENT:&str=include_str!("../../assets/visual/original-expanded-relation-region-pooled-assessment.json");
const EXPANDED_NATIVE:&[u8]=include_bytes!("../../assets/visual/original-expanded-relation-region-native.f32");
const EXPANDED_NATIVE_ASSESSMENT:&str=include_str!("../../assets/visual/original-expanded-relation-region-native-assessment.json");
struct ExpandedRegionHead{head:RegionHead,feature_width:usize}
static EXPANDED_POOL_HEAD:OnceLock<Result<ExpandedRegionHead,String>>=OnceLock::new();
static EXPANDED_NATIVE_HEAD:OnceLock<Result<ExpandedRegionHead,String>>=OnceLock::new();
fn expanded_source(profile:&str)->Result<(&'static [u8],&'static str,&'static OnceLock<Result<ExpandedRegionHead,String>>,usize),String>{
 match profile{
  "expanded-relation-pooled"=>Ok((EXPANDED_POOL,EXPANDED_POOL_ASSESSMENT,&EXPANDED_POOL_HEAD,288)),
  "expanded-relation-native"=>Ok((EXPANDED_NATIVE,EXPANDED_NATIVE_ASSESSMENT,&EXPANDED_NATIVE_HEAD,96)),
  _=>Err("E_VISUAL_INPUT: unknown owned region profile".into())
 }
}
fn expanded_model(profile:&str,memory:u64,m:&Model)->Result<&'static ExpandedRegionHead,String>{
 let (packed,receipt,slot,width)=expanded_source(profile)?;
 if memory<(packed.len()*2+receipt.len()*5)as u64+(5<<20){return Err("E_RESOURCE: expanded original region head memory".into());}
 slot.get_or_init(||{
  let a:Value=serde_json::from_str(receipt).map_err(|e|e.to_string())?;
  if a["schema"]!="asterion.control.owned-expanded-relation-region-head/1"||a["profile"]!=profile||
    a["weightsSha256"]!=sha(packed)||a["originalFittedEncoderSha256"]!=m.assessment["modelSha256"]||
    a["packedEncoderSha256"]!=m.manifest["packedModelSha256"]||a["featureCount"]!=width||
    a["heldOpenedAfterSelectionFrozen"]!=true||a["heldParametersUpdated"]!=false||
    a["heldPhotosDisjointFromPriorJointPhotoTest"]!=true||a["originalFitSelectionOnly"]!=true||
    a["qualifiedAnnotatedExpandedRegionRanking"].as_bool().is_none()||a["externalModel"]!=false||
    a["objectDetectionEstablished"]!=false||a["generalVisualQualified"]!=false{
   return Err("E_INTEGRITY: expanded original region source and candidate".into());
  }
  let ids:Vec<String>=serde_json::from_value(a["sourceClassIds"].clone()).map_err(|_|"E_INTEGRITY: expanded source class IDs")?;
  let names:Vec<String>=serde_json::from_value(a["sourceClassNames"].clone()).map_err(|_|"E_INTEGRITY: expanded source class names")?;
  if ids.is_empty()||ids.len()!=names.len()||ids.iter().collect::<std::collections::BTreeSet<_>>().len()!=ids.len()||
    (width+1).checked_mul(ids.len()).and_then(|n|n.checked_mul(4))!=Some(packed.len()){
   return Err("E_INTEGRITY: expanded source region head dimensions".into());
  }
  let weights=packed.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();
  if weights.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: expanded region nonfinite coefficients".into());}
  Ok(ExpandedRegionHead{head:RegionHead{weights,ids,names,assessment:a},feature_width:width})
 }).as_ref().map_err(Clone::clone)
}
fn selected_region(rgb:&[u8],memory:u64,c:&AtomicBool,profile:&str)->Result<(&'static RegionHead,Vec<f32>),String>{
 let m=model(memory)?;let pool=raster_pooled(rgb,m,c)?;
 if profile=="original"{
  let head=region_model(memory,m)?;return Ok((head,region_from_pool(&pool,head)?));
 }
 let expanded=expanded_model(profile,memory,m)?;
 let x=if expanded.feature_width==288{pool}else{project(&pool,&m.image_w)};
 let head=&expanded.head;let n=expanded.feature_width;let k=head.ids.len();
 let mut scores=head.weights[n*k..].to_vec();
 for (i,&v) in x.iter().enumerate(){check(c)?;for (j,s) in scores.iter_mut().enumerate(){*s+=v*head.weights[i*k+j];}}
 Ok((head,scores))
}
// Reuse the exact original encoder and head while acquiring a second native
// representation from the same raw crop. The old model remains unchanged.
pub fn metric_region_source(rgb:&[u8],memory:u64,c:&AtomicBool)->Result<(Vec<f32>,Vec<f32>,Vec<String>,Value),String>{
 let m=model(memory)?;let pool=raster_pooled(rgb,m,c)?;let expanded=expanded_model("expanded-relation-pooled",memory,m)?;
 let head=&expanded.head;let n=expanded.feature_width;let k=head.ids.len();let mut scores=head.weights[n*k..].to_vec();
 for (i,&v)in pool.iter().enumerate(){check(c)?;for (j,s) in scores.iter_mut().enumerate(){*s+=v*head.weights[i*k+j];}}
 Ok((pool,scores,head.ids.clone(),head.assessment["weightsSha256"].clone()))
}
pub fn region_evidence(rgb:&[u8],memory:u64,c:&AtomicBool,profile:&str)->Result<(Vec<(String,String,f64)>,Value),String>{
 let (head,logits)=selected_region(rgb,memory,c,profile)?;
 let max=logits.iter().copied().fold(f32::NEG_INFINITY,f32::max)as f64;
 let log_denom=logits.iter().map(|&v|(v as f64-max).exp()).sum::<f64>().ln()+max;
 let rows=head.ids.iter().zip(&head.names).zip(logits).map(|((id,name),v)|(id.clone(),name.clone(),v as f64-log_denom)).collect();
 Ok((rows,json!({"rasterSha256":sha(rgb),"regionHeadSha256":head.assessment["weightsSha256"],"regionProfile":profile,"independentlyImprovedAnnotatedRegionRanking":if profile=="original"{head.assessment["qualifiedAnnotatedRegionRanking"]==true}else{head.assessment["qualifiedAnnotatedExpandedRegionRanking"]==true},"automaticallyActivated":false})))
}
pub fn joint_region_memory(profile:&str)->Result<u64,String>{
 let (packed,receipt)=if profile=="original"{(REGION_PACKED,REGION_ASSESSMENT)}else{let (p,r,_,_)=expanded_source(profile)?;(p,r)};
 Ok((MODEL.len() as u64).saturating_mul(3).saturating_add(5<<20)
 .saturating_add((packed.len()*2+receipt.len()*5)as u64+(5<<20)))
}
pub fn region_query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: original supplied region RGB")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let profile=q["regionProfile"].as_str().unwrap_or("original");let (head,logits)=selected_region(&rgb,memory,c,profile)?;
 let mut order=(0..logits.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|logits[b].total_cmp(&logits[a]).then(a.cmp(&b)));
 let max=logits.iter().copied().fold(f32::NEG_INFINITY,f32::max);let denom=logits.iter().map(|&v|(v-max).exp()).sum::<f32>();
 Ok(json!({"schema":"asterion.control.owned-supplied-region-concept-hypotheses/1","state":"ranked","rasterSha256":sha(&rgb),"regionProfile":profile,"independentlyImprovedAnnotatedRegionRanking":if profile=="original"{head.assessment["qualifiedAnnotatedRegionRanking"]==true}else{head.assessment["qualifiedAnnotatedExpandedRegionRanking"]==true},"allEnrolledRegionClasses":head.ids.len(),"rankedRegionHypotheses":order.iter().map(|&i|json!({"classIndex":i,"sourceClassId":head.ids[i],"label":head.names[i],"visualLogit":logits[i],"enrolledCategoryRelativeScore":(logits[i]-max).exp()/denom})).collect::<Vec<_>>(),"headSha256":head.assessment["weightsSha256"],"heldAnnotatedRegionMetrics":head.assessment["held"],"regionRasterSuppliedNotDetected":true,"objectDetectionEstablished":false,"verifiedSceneTruthEstablished":false,"generalVisualQualified":false,"externalModel":false}))
}
