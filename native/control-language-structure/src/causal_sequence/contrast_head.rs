//! Shared exact target distributions for a complete original contextual
//! competition. A group or token softmax is computed once per actual hidden
//! state, rather than independently recomputing it for each observed rival.
use super::*;
use super::gradient_storage::Sink;

pub(super) struct Leaf{probabilities:Vec<f32>,expectation:Vec<f32>,start:usize}
pub(super) struct Head<'a>{model:&'a Checkpoint,hidden:&'a[f32],group_prob:Vec<f32>,leaves:BTreeMap<usize,Leaf>}
impl<'a> Head<'a>{
 pub(super) fn new(model:&'a Checkpoint,hidden:&'a[f32],target:usize,rivals:&[context_contrast::Rival],c:&AtomicBool)->Result<Self>{
  let d=model.config.width;let factored=model.config.factored_output;let width=if factored{model.config.output_group_width(model.pieces.len())}else{model.pieces.len()};
  let needed=std::iter::once(target).chain(rivals.iter().map(|r|r.target)).map(|t|t/width).collect::<BTreeSet<_>>();
  let group_prob=if factored{model.group_probabilities(hidden)}else{vec![1.]};let mut leaves=BTreeMap::new();
  for group in needed{cancelled(c)?;let start=group*width;let probabilities=if factored{model.group_tokens(hidden,group)}else{model.dense_tokens(hidden)};
   let mut expectation=vec![0.;d];for(i,&p)in probabilities.iter().enumerate(){let row=(start+i)*d;numerics::axpy(&mut expectation,&model.weights[row..row+d],p);}
   leaves.insert(group,Leaf{probabilities,expectation,start});
  }Ok(Self{model,hidden,group_prob,leaves})
 }
 fn group(&self,target:usize)->usize{if self.model.config.factored_output{target/self.model.config.output_group_width(self.model.pieces.len())}else{0}}
 pub(super) fn confidence(&self,target:usize)->f32{let group=self.group(target);let leaf=&self.leaves[&group];self.group_prob[group]*leaf.probabilities[target-leaf.start]}
 /// Difference of two negative log likelihood derivatives. The identical
 /// group-normalizer derivative cancels exactly, including for different
 /// groups; the leaf-normalizer derivative cancels for the same group.
 pub(super) fn hidden_difference(&self,target:usize,rival:usize,weight:f32,dy:&mut[f32])->bool{
  let d=self.model.config.width;let gt=self.group(target);let gr=self.group(rival);let m=self.model;let mut nonzero=false;
  for j in 0..d{let mut delta=m.weights[rival*d+j]-m.weights[target*d+j];
   if gt!=gr{let g=m.factor_offset();delta+=m.weights[g+gr*d+j]-m.weights[g+gt*d+j]+self.leaves[&gt].expectation[j]-self.leaves[&gr].expectation[j];}
   let add=weight*delta;nonzero|=add!=0.;dy[j]+=add;
  }nonzero
 }
 /// Accumulate the complete observed margin head. All target/rival weights
 /// sum to zero. Consequently group normalizers vanish, and leaf softmax
 /// normalizers are evaluated once per affected group and state. No rival
 /// or independent original evidence is dropped.
 pub(super) fn paired_backward<G:Sink+?Sized>(&self,baseline:&Self,target:usize,rivals:&[(usize,f32)],grad:&mut G){
  let m=self.model;let d=m.config.width;let mut coefficients=BTreeMap::<usize,f64>::new();let mut group_mass=BTreeMap::<usize,f64>::new();
  for &(rival,weight) in rivals{let w=f64::from(weight);*coefficients.entry(target).or_default()+=w;*coefficients.entry(rival).or_default()-=w;
   *group_mass.entry(self.group(target)).or_default()+=w;*group_mass.entry(self.group(rival)).or_default()-=w;}
  let difference=self.hidden.iter().zip(baseline.hidden).map(|(&a,&b)|a-b).collect::<Vec<_>>();
  let bias=m.bias();
  for(&group,&mass)in &group_mass{
   if m.config.factored_output&&mass!=0.{let offset=m.factor_offset()+group*d;numerics::axpy(grad.range_mut(offset,d),&difference,-(mass as f32));}
   let full=&self.leaves[&group];let detached=&baseline.leaves[&group];
   for(i,(&p,&q))in full.probabilities.iter().zip(&detached.probabilities).enumerate(){
    let id=full.start+i;let coeff=coefficients.get(&id).copied().unwrap_or(0.);let row=id*d;
    let a=(mass*f64::from(p)-coeff)as f32;let b=(mass*f64::from(q)-coeff)as f32;
    if a!=b{grad.add(bias+id,a-b);}
    if a!=0.{numerics::axpy(grad.range_mut(row,d),self.hidden,a);}
    if b!=0.{numerics::axpy(grad.range_mut(row,d),baseline.hidden,-b);}
   }
  }
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn model(factored:bool)->Checkpoint{
  let config=Config{width:8,depth:2,context:4,vocabulary:BASE,attention_heads:2,gated_memory:false,normalized_recurrent:false,factored_output:factored,factored_group_width:0,adaptive_optimizer:false,structural_role_classes:0};let n=config.parameters(BASE).unwrap();
  let pieces=(0..256).map(|i|vec![i as u8]).chain([vec![],vec![]]).collect();let weights=(0..n).map(|i|(((i*97)%257)as f32-128.)/512.).collect();
  Checkpoint{config,pieces,merges:vec![],weights,quantized:None,context_adapter:None,context_expert:None,updates:1,tokens:1,source_digest:"0".repeat(64),training_loss:0.,source_ids:BTreeSet::new(),source_text_digests:BTreeSet::new(),source_inventory_complete:true,fit_cursor:None,optimizer_state:None,role_labels:vec![],structural_target_tokens:0,structural_training_loss:0.,structural_subspan_features:false,structural_context_features:false,source_initialization_receipt:None,training_carry_evidence:None}
 }
 #[test]fn aggregate_original_rivals_matches_separate_exact_derivatives(){
  for factored in [false,true]{
   let m=model(factored);let c=AtomicBool::new(false);let h=[0.1,-0.5,0.3,0.2,0.7,-0.2,0.4,-0.8];let base=[-0.1,0.2,-0.3,0.9,-0.6,0.2,-0.4,0.1];
   let target=23;let rivals=[(24,0.04),(70,0.11),(235,0.035),(72,0.015)];
   let evidence=rivals.iter().map(|&(target,weight)|context_contrast::Rival{target,weight,shared_original_history:2}).collect::<Vec<_>>();
   let full=Head::new(&m,&h,target,&evidence,&c).unwrap();let detached=Head::new(&m,&base,target,&evidence,&c).unwrap();
   let mut old=vec![0.;m.parameter_count()];let mut new=old.clone();let mut expected=vec![0.;h.len()];let mut actual=expected.clone();
   let(target_p,target_g)=m.target_hidden_gradient_raw(&h,target);assert!((full.confidence(target)-target_p).abs()<1e-8);
   for &(rival,weight)in &rivals{
    let(p,rg)=m.target_hidden_gradient_raw(&h,rival);assert!((full.confidence(rival)-p).abs()<1e-8);
    for(j,g)in expected.iter_mut().enumerate(){*g+=weight*(target_g[j]-rg[j]);}
    full.hidden_difference(target,rival,weight,&mut actual);m.context_margin_head_backward(&h,&base,target,rival,weight,&mut old);
   }
   full.paired_backward(&detached,target,&rivals,&mut new);
   for(a,b)in expected.iter().zip(actual){assert!((a-b).abs()<2e-6,"hidden gradient {} {}",a,b);}
   for(a,b)in old.iter().zip(new){assert!((a-b).abs()<2e-6,"head gradient {} {}",a,b);}
  }
 }
}
