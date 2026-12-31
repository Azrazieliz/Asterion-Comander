//! Differentiable causal projection reuse. The weights do not change within a
//! chunk: project each position once; aggregate all query contributions to its
//! key/value gradients before doing the reverse matrix products once.
use super::*;

pub(super) struct Projections {
    keys: Vec<Vec<f32>>,
    values: Vec<Vec<f32>>,
    key_grad: Vec<Vec<f32>>,
    value_grad: Vec<Vec<f32>>,
}

pub(super) struct Query {
    window_start:usize,
    q: Vec<f32>,
    prob: Vec<Vec<f32>>,
    mix: Vec<f32>,
    pub(super) output: Vec<f32>,
}

impl Projections {
    pub(super) fn new(m: &Checkpoint, tops: &[Vec<f32>], cancel: &AtomicBool) -> Result<Self> {
        let d=m.config.width;
        if m.config.attention_heads==0 {
            return Ok(Self{keys:vec![],values:vec![],key_grad:vec![],value_grad:vec![]});
        }
        let o=m.attention_offset();
        let mut keys=Vec::with_capacity(tops.len());
        let mut values=Vec::with_capacity(tops.len());
        for top in tops {
            cancelled(cancel)?;
            keys.push(m.transform(o+d*d,top));
            values.push(m.transform(o+2*d*d,top));
        }
        Ok(Self{keys,values,key_grad:vec![vec![0.;d];tops.len()],value_grad:vec![vec![0.;d];tops.len()]})
    }

    pub(super) fn query(&self,m:&Checkpoint,top:&[f32],t:usize)->Query{
        let d=m.config.width;
        let heads=m.config.attention_heads;
        let start_window=t.saturating_add(1).saturating_sub(m.config.context);let mut a=Query{window_start:start_window,q:vec![],prob:vec![],mix:vec![],output:top.to_vec()};
        if heads==0{return a;}
        let o=m.attention_offset();
        a.q=m.transform(o,top);
        a.mix=vec![0.;d];
        let dim=d/heads;
        let scale=(dim as f32).sqrt();
        for h in 0..heads {
            let start=h*dim;let end=start+dim;
            let mut p=self.keys[start_window..=t].iter().map(|k|a.q[start..end].iter().zip(&k[start..end]).map(|(x,y)|x*y).sum::<f32>()/scale).collect::<Vec<_>>();
            let max=p.iter().copied().fold(f32::NEG_INFINITY,f32::max);
            let z=p.iter_mut().map(|x|{*x=(*x-max).exp();*x}).sum::<f32>();
            for x in &mut p{*x/=z;}
            for (i,&w) in p.iter().enumerate(){for j in start..end{a.mix[j]+=w*self.values[start_window+i][j];}}
            a.prob.push(p);
        }
        for(y,v)in a.output.iter_mut().zip(m.transform(o+3*d*d,&a.mix)){*y+=v;}
        a
    }

    pub(super) fn accumulate<G:super::gradient_storage::Sink+?Sized>(&mut self,m:&Checkpoint,a:&Query,top:&[f32],t:usize,dy:&[f32],grad:&mut G,direct:&mut[f32]){
        let d=m.config.width;let heads=m.config.attention_heads;
        for(j,v)in dy.iter().enumerate(){direct[j]+=v;}
        if heads==0{return;}
        let o=m.attention_offset();
        let dm=m.backward_transform(o+3*d*d,&a.mix,dy,grad);
        let mut dq=vec![0.;d];
        let dim=d/heads;let scale=(dim as f32).sqrt();
        for h in 0..heads{
            let start=h*dim;let end=start+dim;let p=&a.prob[h];
            let da=self.values[a.window_start..=t].iter().map(|v|dm[start..end].iter().zip(&v[start..end]).map(|(x,y)|x*y).sum::<f32>()).collect::<Vec<_>>();
            let avg=p.iter().zip(&da).map(|(x,y)|x*y).sum::<f32>();
            for i in a.window_start..=t{
                let local=i-a.window_start;let ds=p[local]*(da[local]-avg)/scale;
                for j in start..end{
                    dq[j]+=ds*self.keys[i][j];
                    self.key_grad[i][j]+=ds*a.q[j];
                    self.value_grad[i][j]+=p[local]*dm[j];
                }
            }
        }
        let dx=m.backward_transform(o,top,&dq,grad);
        for j in 0..d{direct[j]+=dx[j];}
    }

    // Reverse iteration guarantees that every query which can reference this
    // position has contributed, including when that position is prefix-only.
    pub(super) fn finish_position<G:super::gradient_storage::Sink+?Sized>(&self,m:&Checkpoint,top:&[f32],t:usize,grad:&mut G,direct:&mut[f32]){
        if m.config.attention_heads==0{return;}
        let d=m.config.width;let o=m.attention_offset();
        if self.key_grad[t].iter().any(|v|*v!=0.){
            let x=m.backward_transform(o+d*d,top,&self.key_grad[t],grad);
            for j in 0..d{direct[j]+=x[j];}
        }
        if self.value_grad[t].iter().any(|v|*v!=0.){
            let y=m.backward_transform(o+2*d*d,top,&self.value_grad[t],grad);
            for j in 0..d{direct[j]+=y[j];}
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn accumulated_gradient_matches_uncached_attention(){
        let c=AtomicBool::new(false);
        for heads in [0,2,4] {
            let config=Config{width:8,depth:2,context:8,vocabulary:BASE,attention_heads:heads,gated_memory:false,normalized_recurrent:false,factored_output:false,factored_group_width:0,adaptive_optimizer:false,structural_role_classes:0};
            let n=config.parameters(BASE).unwrap();
            let m=Checkpoint{config,pieces:(0..256).map(|i|vec![i as u8]).chain([vec![],vec![]]).collect(),merges:vec![],weights:(0..n).map(|i|((i*37%101)as f32-50.)/257.).collect(),quantized:None,context_adapter:None,context_expert:None,updates:0,tokens:0,source_digest:"0".repeat(64),training_loss:0.,source_ids:BTreeSet::new(),source_text_digests:BTreeSet::new(),source_inventory_complete:true,fit_cursor:None,optimizer_state:None,role_labels:vec![],structural_target_tokens:0,structural_training_loss:0.,structural_subspan_features:false,structural_context_features:false,source_initialization_receipt:None,training_carry_evidence:None};
            let tops=(0..7).map(|t|(0..8).map(|i|((t*13+i*7)%29)as f32/17.-0.7).collect::<Vec<_>>()).collect::<Vec<_>>();
            let mut cached=Projections::new(&m,&tops,&c).unwrap();
            let mut old_grad=vec![0.;n];let mut new_grad=vec![0.;n];
            let mut old_future=vec![vec![0.;8];tops.len()];let mut new_future=old_future.clone();
            for t in (0..tops.len()).rev(){
                // First two positions are context-only but must receive
                // gradients from later supervised targets.
                if t>=2{
                    let reference=m.attention(&tops[..=t]);let q=cached.query(&m,&tops[t],t);
                    assert_eq!(reference.output,q.output);
                    let dy=(0..8).map(|i|((t*17+i*3)%23)as f32/11.-1.).collect::<Vec<_>>();
                    m.backward_attention(&reference,&tops[..=t],&dy,&mut old_grad,&mut old_future[..=t]);
                    cached.accumulate(&m,&q,&tops[t],t,&dy,&mut new_grad,&mut new_future[t]);
                }
                cached.finish_position(&m,&tops[t],t,&mut new_grad,&mut new_future[t]);
            }
            for(a,b)in old_grad.iter().zip(&new_grad).chain(old_future.iter().flatten().zip(new_future.iter().flatten())){
                assert!((a-b).abs()<2e-5,"gradient mismatch: {a} versus {b}");
            }
        }
    }
}
