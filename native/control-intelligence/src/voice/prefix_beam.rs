//! Acoustic-only incremental CTC prefix inference. Historical greedy decoding is
//! deliberately unchanged. A beam is not an accepted model or calibrated confidence.
use std::{collections::BTreeMap,sync::Arc};

pub const CONTRACT: &str = "asterion.control.ctc-prefix-beam/1";
const NEG: f64 = f64::NEG_INFINITY;
fn add(a:f64,b:f64)->f64 {
    if a==NEG{return b;} if b==NEG{return a;}
    let m=a.max(b); m+((a-m).exp()+(b-m).exp()).ln()
}
pub fn log_probabilities(row:&[f64])->Result<Vec<f64>,String>{
    if !(2..=96).contains(&row.len()) || row.iter().any(|v|!v.is_finite()||v.abs()>1e6){
        return Err("E_CTC_SCORES: finite bounded complete inventory required".into());
    }
    let m=row.iter().copied().fold(NEG,f64::max);
    let z=row.iter().map(|x|(x-m).exp()).sum::<f64>().ln();
    Ok(row.iter().map(|x|x-m-z).collect())
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Extent {pub token:usize,pub start_sample:u64,pub end_sample:u64}
#[derive(Clone,Debug)]
struct Trace {span:Extent,previous:Option<Arc<Trace>>}
#[derive(Clone,Debug)]
struct Ending {mass:f64,best:f64,trace:Option<Arc<Trace>>}
impl Default for Ending {fn default()->Self{Self{mass:NEG,best:NEG,trace:None}}}
fn extents(trace:&Option<Arc<Trace>>)->Vec<Extent>{
    let mut spans=Vec::new();let mut item=trace.as_deref();
    while let Some(node)=item{spans.push(node.span.clone());item=node.previous.as_deref();}
    spans.reverse();spans
}
#[derive(Clone,Debug,Default)]
struct Prefix {blank:Ending,nonblank:Ending}
impl Prefix{fn mass(&self)->f64{add(self.blank.mass,self.nonblank.mass)}}
#[derive(Clone,Debug)]
pub struct Alternative {pub tokens:Vec<usize>,pub log_mass:f64,pub spans:Vec<Extent>}
#[derive(Clone,Debug)]
pub struct Observation {
    pub alternatives:Vec<Alternative>,
    /// Common prefix of surviving hypotheses, not a proof against future revision.
    pub shared_prefix:Vec<usize>,
    pub retained_log_mass:f64,
    pub frames:u64,
    pub mean_blank_posterior:f64,
    pub mean_entropy:f64,
    pub greedy_nonblank_frames:u64,
}
impl Observation{
    pub fn margin(&self)->Option<f64>{
        if self.alternatives.len()<2{None}else{Some(self.alternatives[0].log_mass-self.alternatives[1].log_mass)}
    }
}
/// All states and expansion work are bounded; exact summation is conditional on
/// retained prefixes. Trace extents are the best surviving alignment, NOT gold timing.
pub struct PrefixBeam {
    classes:usize,width:usize,max_tokens:usize,max_frames:u64,
    expected:u64,frames:u64,terminal:bool,closed:bool,
    states:BTreeMap<Vec<usize>,Prefix>,blank_sum:f64,entropy_sum:f64,nonblank:u64,
}
impl PrefixBeam {
    pub fn new(classes:usize,width:usize,max_tokens:usize,max_frames:u64,start:u64)->Result<Self,String>{
        if !(2..=96).contains(&classes)||!(2..=32).contains(&width)||!(1..=1024).contains(&max_tokens)
            ||!(1..=1500).contains(&max_frames)||start.checked_add(max_frames*320).is_none(){
            return Err("E_CTC_LIMIT: bounded beam, inventory, tokens and sample clock required".into());
        }
        let mut states=BTreeMap::new();
        states.insert(vec![],Prefix{blank:Ending{mass:0.0,best:0.0,trace:None},nonblank:Ending::default()});
        Ok(Self{classes,width,max_tokens,max_frames,expected:start,frames:0,terminal:false,closed:false,
            states,blank_sum:0.0,entropy_sum:0.0,nonblank:0})
    }
    /// Observed final short window is admitted only as terminal, with its real extent.
    /// No implicit blank, padding of observed extents, gap or repeat-clock repair.
    pub fn advance(&mut self,logits:&[f64],start:u64,end:u64,terminal:bool)->Result<(),String>{self.advance_ranked(logits,start,end,terminal,|_|0.)}
    /// A separately measured source-prior candidate may rank retained prefixes;
    /// original acoustic path masses and source-clock alignments are unchanged.
    pub fn advance_ranked(&mut self,logits:&[f64],start:u64,end:u64,terminal:bool,mut prior:impl FnMut(&[usize])->f64)->Result<(),String>{
        if self.closed||self.terminal||self.frames>=self.max_frames||start!=self.expected
            ||end<=start||end-start>320||(!terminal&&end-start!=320)||logits.len()!=self.classes{
            return Err("E_CTC_CLOCK: invalid, retired, incomplete or discontinuous beam input".into());
        }
        let lp=log_probabilities(logits)?;
        let mut next:BTreeMap<Vec<usize>,Prefix>=BTreeMap::new();
        for (tokens,p) in &self.states {
            for (ending,is_blank) in [(&p.blank,true),(&p.nonblank,false)] {
                if ending.mass==NEG{continue;}
                let dst=next.entry(tokens.clone()).or_default();
                extend(&mut dst.blank,ending,lp[0],None,false,start,end);
                for k in 1..self.classes{
                    let same=tokens.last()==Some(&k);
                    if same&&!is_blank {
                        let dst=next.entry(tokens.clone()).or_default();
                        extend(&mut dst.nonblank,ending,lp[k],Some(k),true,start,end);
                    }else if tokens.len()<self.max_tokens{
                        let mut key=tokens.clone();key.push(k);
                        let dst=next.entry(key).or_default();
                        extend(&mut dst.nonblank,ending,lp[k],Some(k),false,start,end);
                    }
                }
            }
        }
        let mut ranked:Vec<_>=next.into_iter().map(|(key,state)|{let score=state.mass()+prior(&key);(key,state,score)}).collect();
        if ranked.iter().any(|r|!r.2.is_finite()&&r.2!=NEG){return Err("E_CTC_PRIOR: nonfinite source-prior ranking".into())}
        ranked.sort_by(|a,b|b.2.total_cmp(&a.2).then_with(||a.0.cmp(&b.0)));
        ranked.truncate(self.width);
        self.states=ranked.into_iter().map(|(key,state,_)|(key,state)).collect();
        self.expected=end;self.frames+=1;self.terminal=terminal;
        self.blank_sum+=lp[0].exp();
        self.entropy_sum-=lp.iter().map(|v|v.exp()*v).sum::<f64>();
        if lp.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then_with(||b.0.cmp(&a.0))).map(|x|x.0).unwrap_or(0)!=0{self.nonblank+=1;}
        Ok(())
    }
    /// Exact surviving prefix identities without rebuilding their source
    /// alignment traces on every acoustic frame.
    pub fn retained_prefixes(&self)->impl Iterator<Item=&[usize]>{self.states.keys().map(Vec::as_slice)}
    pub fn observe(&self)->Observation{
        let mut alternatives:Vec<_>=self.states.iter().map(|(key,p)|{
            let best=if p.blank.best>=p.nonblank.best{&p.blank}else{&p.nonblank};
            Alternative{tokens:key.clone(),log_mass:p.mass(),spans:extents(&best.trace)}
        }).collect();
        alternatives.sort_by(|a,b|b.log_mass.total_cmp(&a.log_mass).then_with(||a.tokens.cmp(&b.tokens)));
        let retained_log_mass=alternatives.iter().fold(NEG,|m,a|add(m,a.log_mass));
        let mut shared_prefix=alternatives.first().map(|a|a.tokens.clone()).unwrap_or_default();
        for a in &alternatives{let n=shared_prefix.iter().zip(&a.tokens).take_while(|(x,y)|x==y).count();shared_prefix.truncate(n);}
        Observation{alternatives,shared_prefix,retained_log_mass,frames:self.frames,
            mean_blank_posterior:self.blank_sum/self.frames.max(1)as f64,
            mean_entropy:self.entropy_sum/self.frames.max(1)as f64,greedy_nonblank_frames:self.nonblank}
    }
    pub fn finish(&mut self)->Result<Observation,String>{
        if self.closed||self.frames==0{return Err("E_CTC_CLOSED: no open observed sequence".into());}
        self.closed=true;Ok(self.observe())
    }
    pub fn cancel(&mut self){self.states.clear();self.closed=true;}
}
fn extend(dst:&mut Ending,src:&Ending,lp:f64,token:Option<usize>,repeat:bool,start:u64,end:u64){
    dst.mass=add(dst.mass,src.mass+lp);
    let score=src.best+lp;
    if score>dst.best{
        dst.best=score;dst.trace=src.trace.clone();
        if let Some(token)=token{
            if repeat{if let Some(last)=&src.trace{let mut span=last.span.clone();span.end_sample=end;
                dst.trace=Some(Arc::new(Trace{span,previous:last.previous.clone()}));}}
            else{dst.trace=Some(Arc::new(Trace{span:Extent{token,start_sample:start,end_sample:end},previous:src.trace.clone()}));}
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn enumerate(rows:&[Vec<f64>],i:usize,path:&mut Vec<usize>,mass:f64,out:&mut BTreeMap<Vec<usize>,f64>){
        if i==rows.len(){let mut key=vec![];let mut prev=None;
            for k in path.iter().copied(){if k!=0&&prev!=Some(k){key.push(k);}prev=Some(k);}
            *out.entry(key).or_insert(0.0)+=mass;return;}
        for k in 0..rows[i].len(){path.push(k);enumerate(rows,i+1,path,mass*rows[i][k],out);path.pop();}
    }
    #[test]fn prefix_mass_matches_independent_enumeration(){
        let p=vec![vec![0.4_f64,0.35,0.25],vec![0.3,0.5,0.2],vec![0.45,0.4,0.15]];
        let mut exact=BTreeMap::new();enumerate(&p,0,&mut vec![],1.0,&mut exact);
        let mut b=PrefixBeam::new(3,32,8,3,100).unwrap();
        for (i,row)in p.iter().enumerate(){b.advance(&row.iter().map(|x|x.ln()).collect::<Vec<_>>(),100+320*i as u64,100+320*(i+1)as u64,false).unwrap();}
        let obs=b.finish().unwrap();assert_eq!(obs.alternatives.len(),exact.len());
        for a in obs.alternatives{assert!((a.log_mass.exp()-exact[&a.tokens]).abs()<1e-12);}
        assert!(obs.retained_log_mass.abs()<1e-12);
    }
    #[test]fn repeated_symbols_and_real_tail_extent(){
        let mut b=PrefixBeam::new(2,8,8,8,0).unwrap();
        b.advance(&[-8.0,8.0],0,320,false).unwrap();
        b.advance(&[8.0,-8.0],320,640,false).unwrap();
        b.advance(&[-8.0,8.0],640,701,true).unwrap();
        assert!(b.advance(&[0.0,1.0],701,1021,false).is_err());
        let o=b.finish().unwrap();assert_eq!(o.alternatives[0].tokens,vec![1,1]);
        assert_eq!(o.alternatives[0].spans[1].end_sample,701);
        b.cancel();assert!(b.observe().alternatives.is_empty());
    }
    #[test]fn invalid_chunk_does_not_mutate(){
        let mut b=PrefixBeam::new(2,8,8,8,0).unwrap();
        assert!(b.advance(&[0.0,f64::NAN],0,320,false).is_err());
        assert!(b.advance(&[0.0,1.0],1,321,false).is_err());
        assert_eq!(b.observe().frames,0);
        b.advance(&[0.0,1.0],0,320,false).unwrap();
    }
}
