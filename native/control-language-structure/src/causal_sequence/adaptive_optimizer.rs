//! Selective resumable blockwise adaptive preconditioning. A learned model
//! no longer needs one global step size for rare input rows, recurrent gates
//! and output classifiers. Retain the actual squared-gradient history per
//! coefficient block, rather than allocate two full-size Adam moments.
use super::*;
const BLOCK_WIDTH:usize=256;
#[derive(Clone,Serialize,Deserialize)]pub struct AdaptiveOptimizerState{mean_square:Vec<f32>,active_updates:Vec<u32>,#[serde(default,skip_serializing_if="false_value")]active_gradient_trust:bool}
fn blocks(n:usize)->usize{n.div_ceil(BLOCK_WIDTH)}
pub(super) fn extent(n:usize)->u64{(blocks(n)as u64).saturating_mul(112)}
pub(super) fn serialized_extent(n:usize)->u64{(blocks(n)as u64).saturating_mul(40)}
pub(super) fn work_extent(n:usize,visited:u64)->u64{visited.saturating_mul(18).saturating_add((blocks(n)as u64).saturating_mul(48))}
impl AdaptiveOptimizerState{
 pub(super) fn new(n:usize)->Self{Self{mean_square:vec![0.;blocks(n)],active_updates:vec![0;blocks(n)],active_gradient_trust:false}}
 pub(super) fn valid(&self,n:usize)->bool{self.mean_square.len()==blocks(n)&&self.active_updates.len()==blocks(n)&&self.mean_square.iter().zip(&self.active_updates).all(|(&v,&k)|v.is_finite()&&v>=0.&&(k>0||v==0.))}
 /// Transfer only exact whole blocks with identical coefficient membership.
 /// A relocated, split, or newly introduced block has no comparable EMA.
 pub(super) fn remap_whole_blocks(&self,old_n:usize,new_n:usize,segments:&[(usize,usize,usize)])->Self{
  let mut out=Self::new(new_n);out.active_gradient_trust=self.active_gradient_trust;let mut segment=0usize;
  for block in 0..blocks(new_n){let start=block*BLOCK_WIDTH;let len=BLOCK_WIDTH.min(new_n-start);
   while segment<segments.len()&&segments[segment].1.saturating_add(segments[segment].2)<=start{segment+=1;}
   let Some(&(old,new,count))=segments.get(segment)else{break;};
   if start<new||start.saturating_add(len)>new.saturating_add(count){continue;}
   let source=old+(start-new);if source%BLOCK_WIDTH!=0||source>=old_n||BLOCK_WIDTH.min(old_n-source)!=len{continue;}
   let prior=source/BLOCK_WIDTH;out.mean_square[block]=self.mean_square[prior];out.active_updates[block]=self.active_updates[prior];
  }out
 }
 pub(super) fn active_gradient_trust(&self)->bool{self.active_gradient_trust}
 /// The legacy second moments average over all block coefficients and are
 /// mathematically incomparable with a nonzero-observation moment. Preserve
 /// the exact previous model and start a fresh estimator only in the isolated
 /// candidate, without changing its already learned coefficients.
 pub(super) fn upgrade_active_gradient_trust(&mut self){if !self.active_gradient_trust{self.mean_square.fill(0.);self.active_updates.fill(0);self.active_gradient_trust=true;}}
 pub(super) fn active_block_count(&self)->usize{self.active_updates.iter().filter(|&&v|v>0).count()}
}
/// Compute an effective per-block update scale from the actual normalized
/// gradient. Sparse zero blocks are not advanced. Bias correction uses each
/// block's own count, so rare acquired operators are not treated as having
/// accumulated another module's unrelated update history.
pub(super) fn apply(gradient:gradient_storage::Buffer,weights:&mut[f32],state:&mut AdaptiveOptimizerState,normalization:f32,lr:f32)->Result<()> {
 if !state.valid(weights.len())||!normalization.is_finite()||normalization<=0.||!lr.is_finite()||lr<=0.{return Err("E_INTEGRITY: adaptive native optimizer state".into());}
 if state.active_gradient_trust{return active_gradient_update(gradient,weights,state,normalization,lr);}
 let count=blocks(weights.len());let mut squared=vec![0f64;count];let norm=f64::from(normalization);
 gradient.visit_slices(|start,values|{let mut offset=start;let mut pos=0;while pos<values.len(){let block=offset/BLOCK_WIDTH;let len=(BLOCK_WIDTH-offset%BLOCK_WIDTH).min(values.len()-pos);let total=values[pos..pos+len].iter().map(|&g|{let x=f64::from(g)*norm;x*x}).sum::<f64>();squared[block]+=total;offset+=len;pos+=len;}});
 if squared.iter().any(|v|!v.is_finite()){return Err("E_NUMERIC: non-finite normalized native derivative".into());}
 let mut factors=vec![0f32;count];for (i,&sum)in squared.iter().enumerate(){if sum==0.{continue;}let size=BLOCK_WIDTH.min(weights.len()-i*BLOCK_WIDTH)as f64;let mean=sum/size;let k=state.active_updates[i].saturating_add(1);let ema=0.99*f64::from(state.mean_square[i])+0.01*mean;
  if !ema.is_finite()||ema>f32::MAX as f64{return Err("E_NUMERIC: non-finite adaptive gradient history".into());}state.mean_square[i]=ema as f32;state.active_updates[i]=k;
  let corrected=ema/(1.-0.99f64.powi(k.min(100_000)as i32)).max(1e-12);factors[i]=(f64::from(lr)/(corrected.sqrt()+1e-6)).min(f64::from(lr)*64.)as f32;
 }
 // Bound each coefficient step as well as the preconditioner; this is a
 // numerical stability rule, not a model-content or task restriction.
 let max_step=lr*0.5;gradient.visit_slices(|start,values|{let mut offset=start;let mut pos=0;while pos<values.len(){let block=offset/BLOCK_WIDTH;let len=(BLOCK_WIDTH-offset%BLOCK_WIDTH).min(values.len()-pos);let factor=factors[block]*normalization;if factor>0.{for (w,&g) in weights[offset..offset+len].iter_mut().zip(&values[pos..pos+len]){*w-=(factor*g).clamp(-max_step,max_step);}}offset+=len;pos+=len;}});
 Ok(())
}

/// Estimate the scale that is actually present in each active coefficient
/// block. Rare gradients are no longer attenuated by an arbitrary maximum
/// inverse gain, and zeros from absent sparse vocabulary rows are not
/// evidence about the derivative scale of active coordinates. A single
/// trust scaling preserves the direction of each normalized block; clipping
/// every coordinate separately would destroy its relative gradient signal.
fn active_gradient_update(gradient:gradient_storage::Buffer,weights:&mut[f32],state:&mut AdaptiveOptimizerState,normalization:f32,lr:f32)->Result<()>{
 let count=blocks(weights.len());let norm=f64::from(normalization);let nominal=f64::from(lr);
 let mut squared=vec![0f64;count];let mut active=vec![0u32;count];let mut max_gradient=vec![0f64;count];let mut max_parameter=vec![0f64;count];
 gradient.visit_slices(|start,values|{for(i,&g)in values.iter().enumerate(){if g==0.{continue;}let at=start+i;let k=at/BLOCK_WIDTH;let x=f64::from(g)*norm;squared[k]+=x*x;active[k]=active[k].saturating_add(1);max_gradient[k]=max_gradient[k].max(x.abs());max_parameter[k]=max_parameter[k].max(f64::from(weights[at]).abs());}});
 if squared.iter().any(|v|!v.is_finite())||max_gradient.iter().any(|v|!v.is_finite())||max_parameter.iter().any(|v|!v.is_finite()){return Err("E_NUMERIC: original active gradient or parameter extent is non-finite".into());}
 // The adaptive floor follows actual numerical derivative magnitude rather
 // than coupling every rare vocabulary/recurrent block to a fixed maximum
 // preconditioner. The floor is at floating arithmetic noise scale relative
 // to the current largest derivative. It never uses held-out data or labels.
 let floor=max_gradient.iter().copied().fold(0f64,f64::max).mul_add(f64::from(f32::EPSILON),f64::MIN_POSITIVE.sqrt());
 let mut factors=vec![0f64;count];let mut next=Vec::<(usize,f32,u32)>::with_capacity(count);
 for i in 0..count{if active[i]==0{continue;}let mean=squared[i]/f64::from(active[i]);let k=state.active_updates[i].saturating_add(1);let ema=0.99*f64::from(state.mean_square[i])+0.01*mean;
  if !ema.is_finite()||ema>f32::MAX as f64{return Err("E_NUMERIC: non-finite active derivative history".into());}
  let corrected=ema/(1.-0.99f64.powi(k.min(100_000)as i32)).max(1e-12);let rms=mean.sqrt();let denominator=corrected.sqrt().max(floor).max(rms*f64::from(f32::EPSILON));
  // Coefficient magnitudes give a local trust scale for blocks that have
  // genuinely grown; very small or initially zero parameters can still
  // learn at the nominal numerical learning rate. One shared scaling
  // bounds both RMS displacement and any single unstable coordinate.
  let trust=nominal*max_parameter[i].max(1.0);let factor=(nominal/denominator).min(trust/rms.max(floor)).min(4.*trust/max_gradient[i].max(floor));
  if !factor.is_finite()||factor<0.{return Err("E_NUMERIC: active native gradient trust factor".into());}
  factors[i]=factor;next.push((i,ema as f32,k));
 }
 // Verify the exact proposed changes before mutating the incumbent-derived
 // isolated candidate, so a failed physical/numerical update leaves no
 // partially applied coefficient block or advanced optimizer history.
 let mut stable=true;gradient.visit_slices(|start,values|{for(i,&g)in values.iter().enumerate(){let at=start+i;let after=f64::from(weights[at])-factors[at/BLOCK_WIDTH]*norm*f64::from(g);stable&=after.is_finite()&&after.abs()<=f32::MAX as f64;}});if !stable{return Err("E_NUMERIC: active native gradient trust proposal exceeds precision".into());}
 gradient.visit_slices(|start,values|{for(i,&g)in values.iter().enumerate(){let at=start+i;weights[at]=(f64::from(weights[at])-factors[at/BLOCK_WIDTH]*norm*f64::from(g))as f32;}});
 for(i,ema,k)in next{state.mean_square[i]=ema;state.active_updates[i]=k;}Ok(())
}
