//! Independent native inference for the new original raw-pixel encoder,
//! trained end-to-end from actual source crops. Candidate weights are exact
//! source-pinned f32 values, not embedded/activated by this operation.
use super::engineering::resident_bytes;
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: raw visual encoder".into())}else{Ok(())}}
fn tensor(manifest:&Value,bytes:&[u8],name:&str,shape:&[usize])->Result<Vec<f32>,String>{
 let row=&manifest["tensors"][name];let actual:Vec<usize>=serde_json::from_value(row["shape"].clone()).map_err(|_|"E_INTEGRITY: original raw encoder shape")?;
 if actual!=shape{return Err(format!("E_INTEGRITY: original raw encoder tensor {name}"));}
 let at=row["offsetBytes"].as_u64().ok_or("E_INTEGRITY: tensor offset")?as usize;let count=shape.iter().try_fold(1usize,|a,&b|a.checked_mul(b)).ok_or("E_RESOURCE: tensor shape")?;
 let extent=count.checked_mul(4).ok_or("E_RESOURCE: tensor extent")?;let data=bytes.get(at..at.checked_add(extent).ok_or("E_RESOURCE: tensor extent")?).ok_or("E_INTEGRITY: original raw encoder bounds")?;
 if row["bytes"]!=extent||row["sha256"]!=asterion_store::persistence::hash(data){return Err("E_INTEGRITY: original raw encoder bytes or digest".into());}
 let value=data.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();if value.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: nonfinite raw encoder value".into());}Ok(value)
}
struct Layer{input:usize,output:usize,weights:Vec<f32>,bias:Vec<f32>}
fn convolve(values:&[f32],width:usize,height:usize,layer:&Layer,c:&AtomicBool)->Result<(Vec<f32>,usize,usize),String>{
 let ow=width.div_ceil(2);let oh=height.div_ceil(2);let mut output=vec![0.;ow*oh*layer.output];
 for y in 0..oh{check(c)?;for x in 0..ow{
  let dest=&mut output[(y*ow+x)*layer.output..(y*ow+x+1)*layer.output];dest.copy_from_slice(&layer.bias);
  for ky in 0..3{let yy=y*2+ky;if yy==0||yy>height{continue;}for kx in 0..3{let xx=x*2+kx;if xx==0||xx>width{continue;}
   let at=((yy-1)*width+xx-1)*layer.input;for (i,&v) in values[at..at+layer.input].iter().enumerate(){let offset=((ky*3+kx)*layer.input+i)*layer.output;
    for (out,&w) in dest.iter_mut().zip(&layer.weights[offset..offset+layer.output]){*out+=v*w;}}
  }}for v in dest{*v=v.max(0.);}
 }}Ok((output,ow,oh))
}
fn pool(values:&[f32],width:usize,height:usize,channels:usize,c:&AtomicBool)->Result<Vec<f32>,String>{
 let mut result=vec![0.;channels*6];
 for(i,(y0,y1,x0,x1)) in [(0,height,0,width),(0,height/2,0,width/2),(0,height/2,width/2,width),(height/2,height,0,width/2),(height/2,height,width/2,width)].into_iter().enumerate(){
  let area=((y1-y0)*(x1-x0))as f32;if area<=0.{return Err("E_VISUAL_INPUT: raw spatial field too small".into());}
  for y in y0..y1{check(c)?;for x in x0..x1{let at=(y*width+x)*channels;for(k,&v)in values[at..at+channels].iter().enumerate(){result[i*channels+k]+=v;}}}
  for v in &mut result[i*channels..(i+1)*channels]{*v/=area;}
 }
 for cell in values.chunks_exact(channels){for (v,&x) in result[5*channels..].iter_mut().zip(cell){*v=v.max(x);}}Ok(result)
}
fn linear(input:&[f32],weights:&[f32],bias:&[f32],relu:bool)->Vec<f32>{
 let mut out=bias.to_vec();let n=out.len();for(i,&x)in input.iter().enumerate(){for(o,&w)in out.iter_mut().zip(&weights[i*n..(i+1)*n]){*o+=x*w;}}
 if relu{for x in &mut out{*x=x.max(0.);}}out
}
/// Exact original-source raw model can be admitted once and reused across
/// many source-derived regions. No repeated JSON tensor reconstruction and
/// no imported/pretrained external model. Source qualification and model
/// activation remain distinct from the numerical inference ABI.
pub struct RawEncoder{
 classes:Vec<String>,pin:String,layers:Vec<Layer>,hidden_width:usize,hidden_w:Vec<f32>,hidden_b:Vec<f32>,class_w:Vec<f32>,class_b:Vec<f32>,resident:u64,field_memory:u64,
}
impl RawEncoder{
 pub fn from_source(manifest:&Value,bytes:&[u8],memory:u64)->Result<Self,String>{
  if manifest["schema"]!="asterion.control.owned-raw-visual-encoder/1"||manifest["externalModel"]!=false||manifest["inputExtent"]!=48||manifest["heldOpened"]!=false{return Err("E_INTEGRITY: original frozen raw visual model manifest".into());}
  let pin=asterion_store::persistence::hash(bytes);if manifest["packedSha256"]!=pin{return Err("E_INTEGRITY: original frozen raw visual weights changed".into());}
  let classes:Vec<String>=serde_json::from_value(manifest["classIds"].clone()).map_err(|_|"E_INTEGRITY: original raw source class order")?;
  if classes.is_empty()||classes.len()>1024||classes.iter().any(|v|v.is_empty())||classes.iter().collect::<std::collections::BTreeSet<_>>().len()!=classes.len(){return Err("E_INTEGRITY: exact original source classes".into());}
  let channels:Vec<usize>=if manifest["architecture"].is_object(){serde_json::from_value(manifest["architecture"]["channels"].clone()).map_err(|_|"E_INTEGRITY: original convolution architecture")?}else{vec![16,32,48]};
  let hidden_width=manifest["architecture"]["hiddenWidth"].as_u64().unwrap_or(128)as usize;
  if channels.len()!=3||channels.iter().any(|&v|v==0||v>1024)||hidden_width==0||hidden_width>8192{return Err("E_INTEGRITY: raw encoder architecture".into());}
  let field_memory=(48*48*channels.iter().copied().max().unwrap_or(0)as u64).saturating_mul(8).saturating_add((hidden_width as u64).saturating_mul(16));
  let resident=(bytes.len()as u64).saturating_add(classes.iter().map(|x|x.len()as u64+64).sum::<u64>()).saturating_add(64<<10);
  if resident.saturating_mul(2).saturating_add(field_memory)>memory{return Err("E_RESOURCE: native original raw model parameter/field admission".into());}
  let mut layers=vec![];let mut input=3;
  for(i,&output)in channels.iter().enumerate(){layers.push(Layer{input,output,weights:tensor(manifest,bytes,&format!("w{i}"),&[9*input,output])?,bias:tensor(manifest,bytes,&format!("b{i}"),&[output])?});input=output;}
  let hidden_w=tensor(manifest,bytes,"hiddenW",&[6*input,hidden_width])?;let hidden_b=tensor(manifest,bytes,"hiddenB",&[hidden_width])?;
  let class_w=tensor(manifest,bytes,"classW",&[hidden_width,classes.len()])?;let class_b=tensor(manifest,bytes,"classB",&[classes.len()])?;
  Ok(Self{classes,pin,layers,hidden_width,hidden_w,hidden_b,class_w,class_b,resident,field_memory})
 }
 pub fn source_classes(&self)->&[String]{&self.classes}
 pub fn pin(&self)->&str{&self.pin}
 pub fn resident_bytes(&self)->u64{self.resident}
 pub fn infer_logits(&self,rgb:&[u8],memory:u64,c:&AtomicBool)->Result<(Vec<f32>,[usize;3]),String>{
  if rgb.len()!=48*48*3{return Err("E_VISUAL_INPUT: exact original 48x48 preprocessed region".into());}
  if self.resident.saturating_add(self.field_memory)>memory{return Err("E_RESOURCE: raw encoder original feature field".into());}
  let mut values=rgb.iter().map(|&v|v as f32/127.5-1.).collect::<Vec<_>>();let (mut width,mut height)=(48,48);let mut input=3;
  for layer in &self.layers{check(c)?;(values,width,height)=convolve(&values,width,height,layer,c)?;input=layer.output;}
  let pooled=pool(&values,width,height,input,c)?;let hidden=linear(&pooled,&self.hidden_w,&self.hidden_b,true);
  if hidden.len()!=self.hidden_width{return Err("E_INTEGRITY: original raw embedding extent".into());}
  let logits=linear(&hidden,&self.class_w,&self.class_b,false);
  if logits.iter().any(|v|!v.is_finite()){return Err("E_VISUAL_NUMERICS: original raw encoder output overflow".into());}
  Ok((logits,[width,height,input]))
 }
 pub fn rank_rgb48(&self,rgb:&[u8],memory:u64,c:&AtomicBool)->Result<Value,String>{
  let(logits,extent)=self.infer_logits(rgb,memory,c)?;
  let mut ranked=(0..self.classes.len()).collect::<Vec<_>>();ranked.sort_by(|&a,&b|logits[b].total_cmp(&logits[a]).then(a.cmp(&b)));
  Ok(json!({"schema":"asterion.control.native-raw-visual-candidate/1","originalRasterSha256":asterion_store::persistence::hash(rgb),"frozenModelSha256":self.pin,"sourceClassIds":self.classes,"logits":logits,
    "featureFieldExtent":extent,"topSourceClasses":ranked.iter().take(5).map(|&i|json!({"classId":self.classes[i],"relativeLogit":logits[i]})).collect::<Vec<_>>(),"externalModel":false,"candidateActivated":false,"sourceClassTruthEstablished":false,"sceneMeaningEstablished":false}))
 }
}
pub fn rank(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let admission=resident_bytes(q)?.saturating_mul(3).saturating_add(16<<20);
 let available=memory.checked_sub(admission).ok_or("E_RESOURCE: original raw visual candidate workspace")?;
 let bits:Vec<u32>=serde_json::from_value(q["weightBits"].clone()).map_err(|_|"E_INTEGRITY: raw visual weight extent")?;
 let bytes=bits.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
 let rgb:Vec<u8>=serde_json::from_value(q["rgb48"].clone()).map_err(|_|"E_VISUAL_INPUT: original RGB region")?;
 let model=RawEncoder::from_source(&q["manifest"],&bytes,available)?;
 model.rank_rgb48(&rgb,available,c)
}
