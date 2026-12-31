//! Exact normalized two-level language output distribution. The learned
//! group classifier and tied token embeddings define a joint probability
//! P(group|context) * P(token|group,context). Training a known token needs
//! only its group and the group classifier, rather than a full vocabulary
//! projection. Greedy inference prunes groups by the rigorous joint upper
//! bound P(group); no approximate shortlist or external model is involved.
use super::{Checkpoint,BOS,numerics,gradient_storage::Sink};
pub(super) fn group_width(v:usize)->usize{
 let w=v.isqrt().max(1);w+usize::from(w*w<v)
}
pub(super) fn groups(v:usize)->usize{let w=group_width(v);v.div_ceil(w)}
pub(super) fn group_extent(v:usize)->usize{groups(v)+group_width(v)}
fn softmax(mut logits:Vec<f32>)->Vec<f32>{let max=logits.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=logits.iter_mut().map(|v|{*v=(*v-max).exp();*v}).sum::<f32>();for v in &mut logits{*v/=z;}logits}
pub(super) struct Target{pub confidence:f32,group:Option<(usize,Vec<f32>)>,start:usize,tokens:Vec<f32>}
impl Checkpoint{
 pub(super) fn factor_offset(&self)->usize{self.structural_role_offset()-self.config.output_groups(self.pieces.len())*(self.config.width+1)}
 pub(super) fn group_probabilities(&self,h:&[f32])->Vec<f32>{let v=self.pieces.len();let d=self.config.width;let n=self.config.output_groups(v);let start=self.factor_offset();softmax((0..n).map(|g|self.weight(start+n*d+g)+self.dot_weights(start+g*d,h)).collect())}
 fn token_range(&self,g:usize)->std::ops::Range<usize>{let width=self.config.output_group_width(self.pieces.len());let start=g*width;start..(start+width).min(self.pieces.len())}
 pub(super) fn group_tokens(&self,h:&[f32],g:usize)->Vec<f32>{let d=self.config.width;let bias=self.bias();softmax(self.token_range(g).map(|i|self.weight(bias+i)+self.dot_weights(i*d,h)).collect())}
 pub(super) fn dense_tokens(&self,h:&[f32])->Vec<f32>{let d=self.config.width;let bias=self.bias();softmax((0..self.pieces.len()).map(|i|self.weight(bias+i)+self.dot_weights(i*d,h)).collect())}
 pub(super) fn exact_target(&self,h:&[f32],target:usize)->Target{let adapted=self.adapted_output(h);self.exact_target_raw(&adapted,target)}
 pub(super) fn exact_target_raw(&self,h:&[f32],target:usize)->Target{
   if !self.config.factored_output{let p=self.dense_tokens(h);return Target{confidence:p[target],group:None,start:0,tokens:p};}
   let g=target/self.config.output_group_width(self.pieces.len());let start=self.token_range(g).start;let gp=self.group_probabilities(h);let p=self.group_tokens(h,g);
   Target{confidence:gp[g]*p[target-start],group:Some((g,gp)),start,tokens:p}
 }
 pub(super) fn exact_target_backward<G:Sink+?Sized>(&self,h:&[f32],target:usize,mut output:Target,grad:&mut G)->Vec<f32>{
   let d=self.config.width;let mut dy=vec![0.;d];let bias=self.bias();
   if let Some((g,mut groups))=output.group.take(){
     groups[g]-=1.;let start=self.factor_offset();let n=groups.len();
     for(i,&e)in groups.iter().enumerate(){grad.add(start+n*d+i,e);let row=start+i*d;numerics::axpy(grad.range_mut(row,d),h,e);numerics::axpy(&mut dy,&self.weights[row..row+d],e);}
   }
   output.tokens[target-output.start]-=1.;
   for(i,&e)in output.tokens.iter().enumerate(){let token=output.start+i;grad.add(bias+token,e);let row=token*d;numerics::axpy(grad.range_mut(row,d),h,e);numerics::axpy(&mut dy,&self.weights[row..row+d],e);}
   dy
 }
 /// Exact decoder derivative for a scalar-weighted negative log target
 /// probability. The contextual objective can change the difference
 /// between full-history and lexical-ablation log odds, rather than
 /// forcing all new competence through the already learned hidden map.
 fn weighted_head_derivative<G:Sink+?Sized>(&self,h:&[f32],target:usize,weight:f32,grad:&mut G){
   let mut output=self.exact_target_raw(h,target);let d=self.config.width;let bias=self.bias();
   if let Some((g,mut groups))=output.group.take(){groups[g]-=1.;let start=self.factor_offset();let n=groups.len();for(i,&e)in groups.iter().enumerate(){let e=e*weight;if e==0.{continue;}grad.add(start+n*d+i,e);numerics::axpy(grad.range_mut(start+i*d,d),h,e);}}
   output.tokens[target-output.start]-=1.;for(i,&e)in output.tokens.iter().enumerate(){let e=e*weight;if e==0.{continue;}let token=output.start+i;grad.add(bias+token,e);numerics::axpy(grad.range_mut(token*d,d),h,e);}
 }
 /// Gradient of the observed full-context log-odds advantage over the
 /// same exact shared source suffix. Both decoder terms are differentiated
 /// at frozen current hidden vectors. An invariant lexical bias cancels
 /// in the difference; the ablated recurrent state is not trained toward
 /// a fabricated contrary label. This shares the actual native decoder.
 pub(super) fn context_margin_head_backward<G:Sink+?Sized>(&self,full:&[f32],ablated:&[f32],target:usize,rival:usize,weight:f32,grad:&mut G){
   self.weighted_head_derivative(full,target,weight,grad);self.weighted_head_derivative(full,rival,-weight,grad);
   self.weighted_head_derivative(ablated,target,-weight,grad);self.weighted_head_derivative(ablated,rival,weight,grad);
 }
 pub(super) fn target_hidden_gradient_raw(&self,h:&[f32],target:usize)->(f32,Vec<f32>){let mut output=self.exact_target_raw(h,target);let confidence=output.confidence;let d=self.config.width;let mut dy=vec![0.;d];if let Some((g,mut groups))=output.group.take(){groups[g]-=1.;let start=self.factor_offset();for(i,&e)in groups.iter().enumerate(){let row=start+i*d;numerics::axpy(&mut dy,&self.weights[row..row+d],e);}}output.tokens[target-output.start]-=1.;for(i,&e)in output.tokens.iter().enumerate(){let row=(output.start+i)*d;numerics::axpy(&mut dy,&self.weights[row..row+d],e);} (confidence,dy)}
 /// Complete distribution for legacy diagnostic consumers; the operational
 /// fit/generate/assessment paths use the exact targeted methods below.
 pub(super) fn output_probabilities(&self,h:&[f32])->Vec<f32>{let adapted=self.adapted_output(h);self.output_probabilities_raw(adapted.as_ref())}
 pub(super) fn output_probabilities_raw(&self,h:&[f32])->Vec<f32>{
    if !self.config.factored_output{return self.dense_tokens(h);}
    let gp=self.group_probabilities(h);let mut out=Vec::with_capacity(self.pieces.len());
    for(g,&p)in gp.iter().enumerate(){out.extend(self.group_tokens(h,g).into_iter().map(|q|p*q));}out
 }
 /// Exact highest-probability continuation set. The kth retained joint
 /// probability is a rigorous upper-bound stop for every remaining group.
 /// This returns genuine competing learned hypotheses, not a sampled list.
 pub(super) fn exact_top_k(&self,h:&[f32],k:usize,exclude_bos:bool)->(Vec<(usize,f32)>,usize){let adapted=self.adapted_output(h);let h=adapted.as_ref();
  let k=k.max(1).min(self.pieces.len());let mut best=Vec::<(usize,f32)>::new();let rank=|rows:&mut Vec<(usize,f32)>|{rows.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));rows.truncate(k);};
  if !self.config.factored_output{let p=self.dense_tokens(h);best.extend(p.iter().enumerate().filter(|(id,_)|!exclude_bos||*id!=BOS).map(|(id,&p)|(id,p)));rank(&mut best);return (best,p.len());}
  let group=self.group_probabilities(h);let mut order=(0..group.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|group[b].total_cmp(&group[a]).then(a.cmp(&b)));let mut scored=group.len();
  for g in order{if best.len()==k&&best.last().is_some_and(|(_,p)|group[g]<*p){break;}let local=self.group_tokens(h,g);scored+=local.len();let start=self.token_range(g).start;best.extend(local.into_iter().enumerate().filter(|(i,_)|!exclude_bos||start+*i!=BOS).map(|(i,p)|(start+i,p*group[g])));rank(&mut best);}(best,scored)
 }
 /// Exact best token and (when requested) exact target probability. Since
 /// every conditional token probability lies in [0,1], a group probability
 /// is an upper bound for every member's joint score. Keep equal-bound
 /// groups to preserve deterministic lowest-token-ID ties.
 pub(super) fn best_and_confidence(&self,h:&[f32],target:Option<usize>,exclude_bos:bool)->(usize,Option<f32>,usize){let adapted=self.adapted_output(h);let h=adapted.as_ref();
    if !self.config.factored_output{let p=self.dense_tokens(h);let best=(0..p.len()).filter(|&i|!exclude_bos||i!=BOS).max_by(|&a,&b|p[a].total_cmp(&p[b]).then(b.cmp(&a))).unwrap();return (best,target.map(|i|p[i]),p.len());}
    let v=self.pieces.len();let gp=self.group_probabilities(h);let target_g=target.map(|i|i/self.config.output_group_width(v));let target_p=target_g.map(|g|self.group_tokens(h,g));let confidence=target.zip(target_g).zip(target_p.as_ref()).map(|((token,g),p)|gp[g]*p[token-self.token_range(g).start]);
    let mut group_order=(0..gp.len()).collect::<Vec<_>>();group_order.sort_by(|&a,&b|gp[b].total_cmp(&gp[a]).then(a.cmp(&b)));
    let mut best:Option<(usize,f32)>=None;let mut evaluated=if let Some(p)=&target_p{p.len()+gp.len()}else{gp.len()};
    for g in group_order{
       if best.is_some_and(|(_,p)|gp[g]<p){break;}
       let owned;let local=if Some(g)==target_g{target_p.as_ref().unwrap()}else{owned=self.group_tokens(h,g);evaluated+=owned.len();&owned};
       let start=self.token_range(g).start;
       for(i,&p)in local.iter().enumerate(){let token=start+i;if exclude_bos&&token==BOS{continue;}let joint=gp[g]*p;
        if best.is_none_or(|(old,value)|joint.total_cmp(&value).is_gt()||joint.to_bits()==value.to_bits()&&token<old){best=Some((token,joint));}}
    }
    (best.expect("nonempty bounded native vocabulary").0,confidence,evaluated)
 }
}
