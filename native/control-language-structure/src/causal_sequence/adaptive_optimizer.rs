//! Selective resumable blockwise adaptive preconditioning. A learned model
//! no longer needs one global step size for rare input rows, recurrent gates
//! and output classifiers. Retain the actual squared-gradient history per
//! coefficient block, rather than allocate two full-size Adam moments.
use super::*;
const BLOCK_WIDTH:usize=256;
#[derive(Clone,Serialize,Deserialize)]pub struct AdaptiveOptimizerState{mean_square:Vec<f32>,active_updates:Vec<u32>}
fn blocks(n:usize)->usize{n.div_ceil(BLOCK_WIDTH)}
pub(super) fn extent(n:usize)->u64{(blocks(n)as u64).saturating_mul(64)}
pub(super) fn serialized_extent(n:usize)->u64{(blocks(n)as u64).saturating_mul(40)}
pub(super) fn work_extent(n:usize,visited:u64)->u64{visited.saturating_mul(10).saturating_add((blocks(n)as u64).saturating_mul(24))}
impl AdaptiveOptimizerState{
 pub(super) fn new(n:usize)->Self{Self{mean_square:vec![0.;blocks(n)],active_updates:vec![0;blocks(n)]}}
 pub(super) fn valid(&self,n:usize)->bool{self.mean_square.len()==blocks(n)&&self.active_updates.len()==blocks(n)&&self.mean_square.iter().zip(&self.active_updates).all(|(&v,&k)|v.is_finite()&&v>=0.&&(k>0||v==0.))}
 /// Transfer only exact whole blocks with identical coefficient membership.
 /// A relocated, split, or newly introduced block has no comparable EMA.
 pub(super) fn remap_whole_blocks(&self,old_n:usize,new_n:usize,segments:&[(usize,usize,usize)])->Self{
  let mut out=Self::new(new_n);let mut segment=0usize;
  for block in 0..blocks(new_n){let start=block*BLOCK_WIDTH;let len=BLOCK_WIDTH.min(new_n-start);
   while segment<segments.len()&&segments[segment].1.saturating_add(segments[segment].2)<=start{segment+=1;}
   let Some(&(old,new,count))=segments.get(segment)else{break;};
   if start<new||start.saturating_add(len)>new.saturating_add(count){continue;}
   let source=old+(start-new);if source%BLOCK_WIDTH!=0||source>=old_n||BLOCK_WIDTH.min(old_n-source)!=len{continue;}
   let prior=source/BLOCK_WIDTH;out.mean_square[block]=self.mean_square[prior];out.active_updates[block]=self.active_updates[prior];
  }out
 }
 pub(super) fn active_block_count(&self)->usize{self.active_updates.iter().filter(|&&v|v>0).count()}
}
/// Compute an effective per-block update scale from the actual normalized
/// gradient. Sparse zero blocks are not advanced. Bias correction uses each
/// block's own count, so rare acquired operators are not treated as having
/// accumulated another module's unrelated update history.
pub(super) fn apply(gradient:gradient_storage::Buffer,weights:&mut[f32],state:&mut AdaptiveOptimizerState,normalization:f32,lr:f32)->Result<()> {
 if !state.valid(weights.len())||!normalization.is_finite()||normalization<=0.||!lr.is_finite()||lr<=0.{return Err("E_INTEGRITY: adaptive native optimizer state".into());}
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
