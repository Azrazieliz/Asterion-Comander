//! Resource-admitted contiguous original-source BPTT. A recurrent carry
//! is exact only at one coefficient revision, so updating every attention
//! window forces quadratic full-prefix replay on long records. A training
//! span can be larger than its attention window: each query still sees
//! exactly the configured causal window, while a longer recurrent
//! derivative can connect observations across it. No weight/state changes
//! occur until this admitted span's normal optimizer update.
use super::*;
fn mul(a:u64,b:u64)->u64{a.saturating_mul(b)}
/// Count exactly the causal attention incidences when a detached suffix
/// of the original source precedes a current differentiable span.
pub(super) fn window_pairs(context:usize,prior:usize,steps:usize)->u64{
 let window=context as u64;let prior=(prior as u64).min(window.saturating_sub(1));let n=steps as u64;
 let rising=n.min(window.saturating_sub(prior));
 let triangular=if rising%2==0{mul(rising/2,rising.saturating_add(1))}else{mul(rising,rising.saturating_add(1)/2)};
 mul(rising,prior).saturating_add(triangular).saturating_add(mul(n.saturating_sub(rising),window))
}
pub(super) fn work_extent(cfg:&Config,v:usize,prior:usize,span:usize)->u64{
 let n=span as u64;let d=cfg.width as u64;let l=cfg.depth as u64;let square=mul(d,d);
 let outputs=if cfg.factored_output{cfg.output_group_extent(v)as u64}else{v as u64};
 let base=mul(outputs.saturating_add(cfg.structural_role_classes as u64),d).saturating_add(mul(mul(l,square),2))
  .saturating_add(if cfg.gated_memory{mul(mul(l,d),12)}else{0}).saturating_add(if cfg.normalized_recurrent{mul(mul(l,d),12)}else{0});
 let attention=if cfg.attention_heads>0{
  // Q/K/V/output and their reverse products, plus actual bounded-window
  // dot product and softmax incidence. A detached prefix still has exact
  // projection work and key/value derivatives.
  mul(mul(square,8),n.saturating_add(prior as u64)).saturating_add(mul(d.saturating_mul(4).saturating_add(cfg.attention_heads as u64),window_pairs(cfg.context,prior,span).saturating_mul(2)))
 }else{0};
 let update=cfg.parameters(v).ok().map_or(u64::MAX,|count|gradient_storage::update_extent(count,v,cfg.width,span,cfg.factored_output));
 mul(mul(base,n).saturating_add(attention),4).saturating_add(if cfg.factored_output{update.saturating_mul(4)}else{0})
  .saturating_add(if cfg.adaptive_optimizer{cfg.parameters(v).ok().map_or(u64::MAX,|count|adaptive_optimizer::work_extent(count,update))}else{0})
}
/// Replaying/ingesting a source prefix does not allocate gradients or
/// a second model, but still retains the actual recurrent/attention
/// suffix and forward temporaries. Charge that resident representation
/// independently, including a suffix that can fill during replay.
pub(super) fn forward_resident_extent(cfg:&Config,v:usize,history:usize)->u64{
 let count=match cfg.parameters(v){Ok(n)=>n,Err(_)=>return u64::MAX};let d=cfg.width as u64;let l=cfg.depth as u64;
 let layers=mul(l,mul(d,16).saturating_add(96));
 let suffix=if cfg.attention_heads>0{mul(history.min(cfg.context.saturating_sub(1))as u64,mul(d,8).saturating_add(64))}else{0};
 mul(count as u64,4).saturating_add(layers).saturating_add(suffix).saturating_add(mul(d,64)).saturating_add(mul(v as u64,96)).saturating_add(mul(cfg.structural_role_classes as u64,180))
 .saturating_add(if cfg.adaptive_optimizer{adaptive_optimizer::extent(count)}else{0})
}
pub(super) fn resident_extent(cfg:&Config,v:usize,prior:usize,span:usize)->u64{
 let count=match cfg.parameters(v){Ok(n)=>n,Err(_)=>return u64::MAX};let d=cfg.width as u64;let l=cfg.depth as u64;let t=span as u64;let positions=t.saturating_add(prior as u64);
 // One in-place FP32 learned checkpoint plus the exact dense/sparse
 // gradient carrier. Serialized transport, the immutable source corpus
 // and tokenizer indexes are separately accounted by the fitting owner.
 let model=(count as u64).saturating_mul(4).saturating_add(gradient_storage::gradient_extent(count,v,cfg.width,span,cfg.factored_output));
 let states=mul(mul(t.saturating_add(1),l),mul(d,8).saturating_add(48)).saturating_add(mul(t,mul(d,16).saturating_add(96)));
 let gates=(if cfg.gated_memory{mul(mul(t,l),mul(d,8).saturating_add(96))}else{0}).saturating_add(if cfg.normalized_recurrent{mul(mul(t,l),mul(d,4).saturating_add(96))}else{0});
 let attention=if cfg.attention_heads>0{mul(positions,mul(d,24).saturating_add(mul(cfg.attention_heads as u64,8)).saturating_add(192)).saturating_add(mul(t,mul(d,8))).saturating_add(mul(d,64)).saturating_add(mul(positions.min(cfg.context as u64),mul(cfg.attention_heads as u64,8))).saturating_add(mul(cfg.attention_heads as u64,64))}else{0};
 model.saturating_add(states).saturating_add(gates).saturating_add(attention)
  .saturating_add(mul(v as u64,96)).saturating_add(mul(cfg.structural_role_classes as u64,180))
  .saturating_add(if cfg.adaptive_optimizer{adaptive_optimizer::extent(count)}else{0})
}
/// The fit quantum may extend a recurrent derivative beyond the configured
/// attention window, but not beyond actual memory, native work, source
/// record extent, or a numerically stable effective update step.
pub(super) fn max_span(cfg:&Config,v:usize,prior:usize,remaining:usize,leading_prefix:usize,per_supervised_step:f64,per_update:bool,memory:u64,work:u64)->usize{
 let allowable_targets=if per_supervised_step.is_finite()&&per_supervised_step>0.&&per_supervised_step<=0.100001{if per_update{remaining}else{(0.100001/per_supervised_step).floor().max(0.) as usize}}else{0};
 let high=remaining.min(leading_prefix.saturating_add(allowable_targets));
 let mut low=0usize;let mut high=high;while low<high{let mid=low+(high-low+1)/2;
  if resident_extent(cfg,v,prior,mid)<=memory&&work_extent(cfg,v,prior,mid)<=work{low=mid;}else{high=mid-1;}}
 low
}

/// Retain the longest original contextual prefix that can actually carry
/// a gradient from at least the first supervised token. Attention's window
/// limits attention, not recurrent credit assignment. For older prefixes
/// that cannot coexist with the differentiable suffix, account real forward
/// ingestion before deciding which tail remains affordable. When that debt
/// itself exceeds this work grant, keep the longest feasible future tail
/// and allow the ordinary renewable prefix ingestion cursor to advance.
pub(super) fn contextual_prefix_tail(cfg:&Config,v:usize,prior:usize,leading:usize,per_supervised_step:f64,forward_step:u64,extra_target_work:u64,memory:u64,work:u64)->usize{
 if leading==0||!per_supervised_step.is_finite()||per_supervised_step<=0.||per_supervised_step>0.100001{return 0;}
 let admit=|tail:usize,include_forward:bool|{
  let forward=leading-tail;let actual_prior=if cfg.attention_heads>0{prior.saturating_add(forward).min(cfg.context.saturating_sub(1))}else{0};
  let span=tail.saturating_add(1);let charge=work_extent(cfg,v,actual_prior,span).saturating_add(extra_target_work).saturating_add(if include_forward{(forward as u64).saturating_mul(forward_step)}else{0});
  resident_extent(cfg,v,actual_prior,span)<=memory&&charge<=work
 };
 // A supervised reverse step costs at least its forward ingestion. Thus
 // retaining another prefix position cannot reduce the admitted upper
 // estimate; the exact work bound accounts its prior attention occupancy.
 let search=|include_forward:bool|{let mut low=0usize;let mut high=leading;while low<high{let mid=low+(high-low+1)/2;if admit(mid,include_forward){low=mid;}else{high=mid-1;}}low};
 if admit(0,true){search(true)}else{search(false)}
}
