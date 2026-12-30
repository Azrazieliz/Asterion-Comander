//! Native self-supervised observed-context learning. Each masked target is an
//! exact original source piece withheld from BOTH directional states. A
//! right-to-left shared recurrent trajectory supplies real differentiable
//! evidence; causal prediction and generation continue to use only history.
use super::*;

pub(super) fn suffix_range(m:&Checkpoint,ids:&[usize],target:usize,anchor:usize)->std::ops::Range<usize>{
    let end=ids.len().saturating_sub(usize::from(ids.last()==Some(&EOS)));
    let start=target.saturating_add(1).min(end);let window=m.config.context;
    // The boundary is tied to the configured native context allocation,
    // never to an example or a language. All targets in a block share a
    // reverse trajectory, including across fitting quantum boundaries.
    let local=target.saturating_sub(anchor);let boundary=anchor.saturating_add(local.checked_div(window).unwrap_or(0).saturating_add(2).saturating_mul(window)).min(end);
    start..boundary.max(start)
}
fn forward_work(m:&Checkpoint,n:usize)->u64{consistent_prefix::step_work(m).saturating_mul(n as u64)}
fn reverse_work(m:&Checkpoint,n:usize)->u64{forward_work(m,n).saturating_mul(4)}
fn target_work(m:&Checkpoint,n:usize)->u64{
    let v=if m.config.factored_output{factored_output::group_extent(m.pieces.len())}else{m.pieces.len()};
    (m.config.width as u64).saturating_mul(v as u64).saturating_mul(n as u64).saturating_mul(5)
}
fn trajectory_bytes(m:&Checkpoint,n:usize)->u64{
    (n as u64).saturating_add(1).saturating_mul(m.config.depth as u64).saturating_mul((m.config.width as u64).saturating_mul(if m.config.gated_memory{15}else{7}).saturating_add(96))
        .saturating_add((n as u64).saturating_mul((m.config.width as u64).saturating_mul(8).saturating_add(96)))
}
fn ranges(m:&Checkpoint,ids:&[usize],start:usize,n:usize,learn_from:usize,anchor:usize,roles:&[Vec<structural_supervision::AlignedRole>])->(BTreeMap<usize,usize>,usize){
    let mut blocks=BTreeMap::<usize,usize>::new();let mut masks=0usize;
    let mut add=|position:usize|{let r=suffix_range(m,ids,position,anchor);if r.is_empty(){return false;}blocks.entry(r.end).and_modify(|s|*s=(*s).min(r.start)).or_insert(r.start);true};
    for t in learn_from..n{
        let at=start.saturating_add(t);let target=at.saturating_add(1);
        if ids.get(target).is_some_and(|id|*id!=EOS&&*id!=BOS)&&add(target){masks+=1;}
        if m.structural_context_features&&roles.get(t).is_some_and(|r|!r.is_empty()){add(at);}
    }
    (blocks,masks)
}
pub(super) fn extra(m:&Checkpoint,ids:&[usize],start:usize,n:usize,learn_from:usize,anchor:usize,roles:&[Vec<structural_supervision::AlignedRole>],rivals:&[Vec<context_contrast::Rival>],margin:bool,enabled:bool)->(u64,u64,usize){
    let base=context_contrast::gradient_steps(rivals,margin);
    if !enabled||learn_from>=n{return(0,0,base);}
    let(blocks,masks)=ranges(m,ids,start,n,learn_from,anchor,roles);
    let extent=blocks.iter().map(|(e,s)|e-s).fold(0usize,usize::saturating_add);
    if extent==0{return(0,0,base);}
    let gradient_steps=base.saturating_add(extent);
    let old=gradient_storage::gradient_extent(m.parameter_count(),m.pieces.len(),m.config.width,base,m.config.factored_output);
    let new=gradient_storage::gradient_extent(m.parameter_count(),m.pieces.len(),m.config.width,gradient_steps,m.config.factored_output);
    let old_update=gradient_storage::update_extent(m.parameter_count(),m.pieces.len(),m.config.width,base,m.config.factored_output);
    let new_update=gradient_storage::update_extent(m.parameter_count(),m.pieces.len(),m.config.width,gradient_steps,m.config.factored_output);
    let bytes=blocks.iter().map(|(e,s)|trajectory_bytes(m,e-s)).fold(0u64,u64::saturating_add).saturating_add(new.saturating_sub(old));
    let work=reverse_work(m,extent).saturating_add(target_work(m,masks)).saturating_add(new_update.saturating_sub(old_update).saturating_mul(if m.config.adaptive_optimizer{18}else{4}));
    (work,bytes,gradient_steps)
}
fn coordinate(j:usize,d:usize)->(usize,f32){((j+d/2)%d,if j%2==0{0.5}else{-0.5})}
pub(super) fn add_right(left:&[f32],right:Option<&[f32]>)->Vec<f32>{merge_right(left.to_vec(),right)}
pub(super) fn merge_right(mut output:Vec<f32>,right:Option<&[f32]>)->Vec<f32>{
    if let Some(right)=right{for(j,x)in output.iter_mut().enumerate(){let(k,weight)=coordinate(j,right.len());*x+=weight*right[k];}}
    output
}
struct Reverse{start:usize,end:usize,states:Vec<Vec<Vec<f32>>>,traces:Vec<Vec<recurrent_memory::Trace>>,future:Vec<Vec<f32>>}
impl Reverse{
    fn new(m:&Checkpoint,ids:&[usize],start:usize,end:usize,c:&AtomicBool)->Result<Self>{
        let mut states=vec![m.initial()];let mut traces=vec![];
        for &id in ids[start..end].iter().rev(){cancelled(c)?;if m.config.gated_memory{let mut step=vec![];states.push(m.step_with_trace(id,states.last().unwrap(),Some(&mut step)));traces.push(step);}else{states.push(m.step(id,states.last().unwrap()));}}
        Ok(Self{start,end,states,traces,future:vec![vec![0.;m.config.width];end-start]})
    }
    fn right(&self,r:std::ops::Range<usize>)->Option<&[f32]>{if r.end!=self.end||r.start<self.start||r.is_empty(){return None;}self.states.get(r.len())?.last().map(Vec::as_slice)}
    fn gradient(&mut self,len:usize,gradient:&[f32],gain:f32){if len==0{return;}let dst=&mut self.future[len-1];for(j,&g)in gradient.iter().enumerate(){let(k,w)=coordinate(j,dst.len());dst[k]+=g*w*gain;}}
    fn backward(self,m:&Checkpoint,ids:&[usize],grad:&mut gradient_storage::Buffer,c:&AtomicBool)->Result<u64>{
        let d=m.config.width;let depth=m.config.depth;let mut carry=m.initial();let mut steps=0u64;
        for t in (0..self.future.len()).rev(){cancelled(c)?;for(j,&g)in self.future[t].iter().enumerate(){carry[depth-1][j]+=g;}if carry.iter().flatten().all(|v|*v==0.){continue;}
            let id=ids[self.end-1-t];steps+=1;
            for l in (0..depth).rev(){let o=m.layer(l);let state=&self.states[t+1][l];let prev=&self.states[t][l];let x=if l==0{&m.weights[id*d..(id+1)*d]}else{&self.states[t+1][l-1]};let mut dx=vec![0.;d];let mut dh=vec![0.;d];
                for i in 0..d{let dz=if m.config.gated_memory{let gate=o+2*d*d+d;let trace=&self.traces[t][l];let rev=recurrent_memory::backward(carry[l][i],trace.candidate[i],trace.gate[i],x[i],prev[i],m.weights[gate+i],m.weights[gate+d+i]);
                    grad.add(gate+i,rev.a);grad.add(gate+d+i,rev.b);grad.add(gate+2*d+i,rev.bias);dx[i]+=rev.input;dh[i]+=rev.previous;rev.candidate_logit
                }else{carry[l][i]*(1.-state[i]*state[i])};grad.add(o+2*d*d+i,dz);let xo=o+i*d;let ho=o+d*d+i*d;numerics::axpy(grad.range_mut(xo,d),x,dz);numerics::axpy(grad.range_mut(ho,d),prev,dz);numerics::axpy(&mut dx,&m.weights[xo..xo+d],dz);numerics::axpy(&mut dh,&m.weights[ho..ho+d],dz);}
                carry[l]=dh;if l==0{for(j,&g)in dx.iter().enumerate(){grad.add(id*d+j,g);}}else{for(j,&g)in dx.iter().enumerate(){carry[l-1][j]+=g;}}
            }
        }Ok(steps)
    }
}
pub(super) struct Fit{anchor:usize,blocks:BTreeMap<usize,Reverse>,pub(super) masks:u64,pub(super) mask_loss:f64,pub(super) role_targets:u64,pub(super) mask_derivatives:u64}
impl Fit{
    pub(super) fn new(m:&Checkpoint,ids:&[usize],start:usize,n:usize,learn_from:usize,anchor:usize,roles:&[Vec<structural_supervision::AlignedRole>],enabled:bool,c:&AtomicBool)->Result<Self>{
        let mut blocks=BTreeMap::new();if enabled{for(end,a)in ranges(m,ids,start,n,learn_from,anchor,roles).0{blocks.insert(end,Reverse::new(m,ids,a,end,c)?);}}
        Ok(Self{anchor,blocks,masks:0,mask_loss:0.,role_targets:0,mask_derivatives:0})
    }
    pub(super) fn right(&self,m:&Checkpoint,ids:&[usize],position:usize)->Option<&[f32]>{let r=suffix_range(m,ids,position,self.anchor);self.blocks.get(&r.end)?.right(r)}
    pub(super) fn derivative(&mut self,m:&Checkpoint,ids:&[usize],position:usize,g:&[f32],scale:f32){let r=suffix_range(m,ids,position,self.anchor);if let Some(block)=self.blocks.get_mut(&r.end){block.gradient(r.len(),g,scale);}}
    pub(super) fn mask(&mut self,m:&Checkpoint,ids:&[usize],position:usize,left:&[f32],target:usize,causal_probability:f32)->Result<Option<Vec<f32>>>{
        if target==BOS||target==EOS{return Ok(None);}
        let Some(right)=self.right(m,ids,position)else{return Ok(None);};
        let combined=add_right(left,Some(right));let (probability,grad)=m.target_hidden_gradient_raw(&combined,target);
        let advantage=(probability.max(1e-20).ln()-causal_probability.max(1e-20).ln()).clamp(-40.,40.);
        let weight=0.25/(1.+advantage.exp());
        if !probability.is_finite()||!causal_probability.is_finite()||!weight.is_finite()||grad.iter().any(|v|!v.is_finite()){return Err("E_NUMERIC: original native masked-context derivative".into());}
        self.masks+=1;self.mask_loss-=f64::from(probability.max(1e-20).ln());
        // The causal likelihood baseline and output decoder are detached.
        // Train both actual shared recurrent directions, not a fictional
        // opposite label or the future-conditioned causal decoder.
        if grad.iter().any(|g|*g*weight!=0.){self.derivative(m,ids,position,&grad,weight);self.mask_derivatives+=1;Ok(Some(grad.into_iter().map(|g|g*weight).collect()))}else{Ok(None)}
    }
    pub(super) fn backward(self,m:&Checkpoint,ids:&[usize],grad:&mut gradient_storage::Buffer,c:&AtomicBool)->Result<u64>{let mut n=0u64;for block in self.blocks.into_values(){n=n.saturating_add(block.backward(m,ids,grad,c)?);}Ok(n)}
}
/// Frozen observed-source representation. The same block boundary and
/// right-to-left recurrence are reused for every target in that block.
/// No weights, labels or prior context are modified.
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct FrozenBlock{start:usize,end:usize,first_len:usize,states:Vec<Vec<f32>>}
impl FrozenBlock{
    fn contains(&self,r:&std::ops::Range<usize>)->bool{self.end==r.end&&self.start<=r.start&&r.len()>=self.first_len&&!r.is_empty()&&r.len()-self.first_len<self.states.len()}
    pub(super) fn cost(m:&Checkpoint,ids:&[usize],position:usize,anchor:usize,prior:Option<&Self>)->u64{
        let r=suffix_range(m,ids,position,anchor);if r.is_empty()||prior.is_some_and(|b|b.contains(&r)){0}else{forward_work(m,r.len())}
    }
    pub(super) fn right<'a>(cache:&'a mut Option<Self>,m:&Checkpoint,ids:&[usize],position:usize,anchor:usize,memory:u64,c:&AtomicBool)->Result<Option<&'a[f32]>>{
        let r=suffix_range(m,ids,position,anchor);if r.is_empty(){return Ok(None);}
        if !cache.as_ref().is_some_and(|b|b.contains(&r)){
            // Keep as many exact future targets as physically fit. A
            // smaller allocation recomputes later suffix states instead of
            // silently shortening their original observed source context.
            let vector=(m.config.width as u64).saturating_mul(24).saturating_add(128);
            let recurrent=(m.config.depth as u64).saturating_mul((m.config.width as u64).saturating_mul(16).saturating_add(128));
            let capacity=memory.saturating_sub(recurrent)/vector;
            if capacity==0{return Err(format!("E_RESOURCE: native observed right-context state requires {} bytes",vector.saturating_add(recurrent)));}
            let keep=r.len().min(capacity.min(usize::MAX as u64)as usize);let first_len=r.len()-keep+1;
            *cache=None;let mut hidden=m.initial();let mut states=Vec::with_capacity(keep);
            for (i,&id) in ids[r.clone()].iter().rev().enumerate(){cancelled(c)?;hidden=m.step(id,&hidden);if i+1>=first_len{states.push(hidden.last().unwrap().clone());}}
            *cache=Some(Self{start:r.start,end:r.end,first_len,states});
        }
        let block=cache.as_ref().unwrap();
        Ok(block.states.get(r.len()-block.first_len).map(Vec::as_slice))
    }
    pub(super) fn resident_bytes(&self,m:&Checkpoint)->u64{(self.states.len()as u64).saturating_mul((m.config.width as u64).saturating_mul(24).saturating_add(128))}
    pub(super) fn valid(&self,m:&Checkpoint,ids:&[usize])->bool{self.start<self.end&&self.end<=ids.len()&&self.first_len>0&&self.first_len<=self.end-self.start&&self.states.len()==self.end-self.start-self.first_len+1&&self.states.iter().all(|r|r.len()==m.config.width&&r.iter().all(|x|x.is_finite()&&x.abs()<=1.))}
}

#[derive(Clone,Serialize,Deserialize,Default)]struct LanguageMetric{targets:u64,causal_loss:f64,masked_loss:f64,improved:u64,worsened:u64,groups:BTreeSet<String>,contextual_targets:u64,contextual_causal_loss:f64,contextual_masked_loss:f64,contextual_groups:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]pub(super) struct Assessment{token_context_profile:String,by_language:BTreeMap<String,LanguageMetric>}
impl Assessment{
    pub(super) fn new(m:&Checkpoint)->Self{
        use sha2::{Digest,Sha256};let mut profile=Sha256::new();
        profile.update(b"asterion-original-observed-context-token-boundary/1");profile.update((m.config.context as u64).to_le_bytes());profile.update((m.pieces.len()as u64).to_le_bytes());profile.update((m.merges.len()as u64).to_le_bytes());
        for p in &m.pieces{profile.update((p.len()as u64).to_le_bytes());profile.update(p);}
        for(a,b)in &m.merges{profile.update((*a as u64).to_le_bytes());profile.update((*b as u64).to_le_bytes());}
        Self{token_context_profile:format!("{:x}",profile.finalize()),by_language:BTreeMap::new()}
    }
    pub(super) fn valid(&self,total:u64)->bool{
        self.token_context_profile.len()==64&&self.token_context_profile.bytes().all(|b|b.is_ascii_hexdigit())&&self.by_language.values().map(|m|m.targets).fold(0u64,u64::saturating_add)<=total&&self.by_language.values().all(|m|m.improved.saturating_add(m.worsened)<=m.targets&&m.groups.len()as u64<=m.targets&&m.contextual_targets<=m.targets&&m.contextual_groups.is_subset(&m.groups)&&m.contextual_groups.len()as u64<=m.contextual_targets&&m.contextual_causal_loss.is_finite()&&m.contextual_masked_loss.is_finite()&&m.contextual_causal_loss>=0.&&m.contextual_masked_loss>=0.&&m.groups.iter().all(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))&&m.causal_loss.is_finite()&&m.masked_loss.is_finite()&&m.causal_loss>=0.&&m.masked_loss>=0.)
    }
    pub(super) fn score_cost(m:&Checkpoint)->u64{target_work(m,1)}
    pub(super) fn observe(&mut self,m:&Checkpoint,row:&Example,left:&[f32],right:&[f32],target:usize)->Result<()>{
        if target==BOS||target==EOS{return Err("E_INTEGRITY: observed original context target must be an actual lexical piece".into());}
        // Same frozen numerical backbone/decoder; the only difference is
        // observed right context excluding the actual target.
        let a=m.exact_target_raw(left,target).confidence;
        let b=m.exact_target_raw(&add_right(left,Some(right)),target).confidence;
        if !a.is_finite()||!b.is_finite()||a<0.||b<0.||a>1.||b>1.{return Err("E_NUMERIC: original frozen masked-context probability".into());}
        let metric=self.by_language.entry(row.language.clone()).or_default();
        metric.targets+=1;metric.causal_loss-=f64::from(a.max(1e-20).ln());metric.masked_loss-=f64::from(b.max(1e-20).ln());
        metric.improved+=u64::from(b>a);metric.worsened+=u64::from(b<a);let group=hash(row.source.as_bytes());metric.groups.insert(group.clone());
        if row.has_original_context(){metric.contextual_targets+=1;metric.contextual_causal_loss-=f64::from(a.max(1e-20).ln());metric.contextual_masked_loss-=f64::from(b.max(1e-20).ln());metric.contextual_groups.insert(group);}Ok(())
    }
    pub(super) fn report(&self,checkpoint:&str,source:&str,partition:Option<&str>,trained:bool,complete:bool,independent:bool,min_tokens:u64,min_groups:u64,min_gain:f64)->Value{
        let languages=self.by_language.iter().map(|(language,m)|{let n=m.targets.max(1)as f64;let gain=(m.causal_loss-m.masked_loss)/n;json!({"language":language,"actualObservedMaskedTargetTokens":m.targets,"actualIndependentSourceGroups":m.groups,"actualCausalOnlyMeanCrossEntropy":m.causal_loss/n,"actualObservedBidirectionalMeanCrossEntropy":m.masked_loss/n,"actualObservedContextGain":gain,"actualOriginalPrecedingContextTargetTokens":m.contextual_targets,"actualOriginalPrecedingContextSourceGroups":m.contextual_groups,"actualOriginalPrecedingContextGain":(m.contextual_targets>0).then(||(m.contextual_causal_loss-m.contextual_masked_loss)/m.contextual_targets as f64),"actualOriginalPrecedingContextNotFabricated":true,"actualImprovedOriginalTargets":m.improved,"actualWorsenedOriginalTargets":m.worsened,"actualOriginalObservedContextLanguageEvidenceQualified":trained&&complete&&independent&&language!="und"&&!language.is_empty()&&m.targets>=min_tokens&&m.groups.len()as u64>=min_groups&&gain>=min_gain})}).collect::<Vec<_>>();
        let mut report=json!({"schema":"asterion.control.frozen-original-observed-context-assessment/1","exactCheckpointSha256":checkpoint,"originalEvaluationSourceDigest":source,"originalPartition":partition,"actualExactOriginalTokenAndRightContextBoundaryProfile":self.token_context_profile,"actualCheckpointReceivedNativeObservedContextDerivatives":trained,"assessmentComplete":complete,"exactSourceAndTextDisjoint":independent,"actualPerLanguageObservedContext":languages,"actualSameOriginalSourceTargetsComparedWithAndWithoutRightContext":true,"actualTargetWithheldFromBothDirections":true,"sameFrozenNumericalDecoder":true,"weightsUpdated":false,"candidateActivated":false,"actualFreeformUnderstandingNotEstablished":true,"actualCausalGenerationReceivesNoFutureSource":true});
        let Ok(encoded)=serde_json::to_vec(&report)else{return Value::Null;};let digest=hash(&encoded);report["actualObservedContextAssessmentDigest"]=json!(digest);report
    }
}
