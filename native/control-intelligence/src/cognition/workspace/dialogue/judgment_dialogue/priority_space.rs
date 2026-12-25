//! Deliberation about what the *person* prioritizes. Enumerate unknown
//! ordinal criterion priorities, never numeric utilities. The mechanism can
//! be conclusive while some priorities remain unspecified. Missing world
//! facts and conflicting evidence are not treated as preferences or defaults.
use std::collections::BTreeSet;
#[derive(Clone,Debug,PartialEq,Eq)]pub(super) enum ResultSpace{Resolved{winner:usize,orders:usize},Ask{pair:[usize;2],left:Vec<usize>,right:Vec<usize>,orders:usize},Indeterminate}
fn possibilities(order:&[usize],scores:&[Vec<bool>])->BTreeSet<usize>{
 let mut active=(0..scores.len()).collect::<BTreeSet<_>>();
 for &criteria in order{if active.iter().any(|a|scores[*a][criteria]){active.retain(|a|scores[*a][criteria]);}if active.len()==1{break;}}
 active
}
fn orders(n:usize,rel:&[[usize;2]],current:&mut Vec<usize>,out:&mut Vec<Vec<usize>>){
 if current.len()==n{out.push(current.clone());return;}for i in 0..n{if current.contains(&i)||rel.iter().any(|r|r[1]==i&&!current.contains(&r[0])){continue;}current.push(i);orders(n,rel,current,out);current.pop();}
}
pub(super) fn analyze(scores:&[Vec<bool>],rel:&[[usize;2]])->ResultSpace{
 let Some(n)=scores.first().map(Vec::len)else{return ResultSpace::Indeterminate;};if !(2..=6).contains(&n)||!(2..=4).contains(&scores.len())||scores.iter().any(|a|a.len()!=n)||rel.len()>15||rel.iter().any(|p|p[0]>=n||p[1]>=n||p[0]==p[1]){return ResultSpace::Indeterminate;}
 let mut os=vec![];orders(n,rel,&mut vec![],&mut os);if os.is_empty(){return ResultSpace::Indeterminate;}
 let all=os.iter().map(|o|possibilities(o,scores)).collect::<Vec<_>>();let candidates=all.iter().flatten().copied().collect::<BTreeSet<_>>();if candidates.len()==1{return ResultSpace::Resolved{winner:*candidates.first().unwrap(),orders:os.len()};}
 let mut best=None;for i in 0..n{for j in i+1..n{let mut b:[BTreeSet<usize>;2]=Default::default();let mut ct=[0usize,0];for(o,c)in os.iter().zip(&all){let bin=usize::from(o.iter().position(|k|*k==i)>o.iter().position(|k|*k==j));b[bin].extend(c.iter().copied());ct[bin]+=1;}
  if ct.contains(&0)||b[0]==b[1]{continue;}let rank=(b[0].len().max(b[1].len()),b[0].len()*ct[0]+b[1].len()*ct[1],ct[0].abs_diff(ct[1]),i,j);
  if best.as_ref().is_none_or(|(prev,_)|rank<*prev){best=Some((rank,ResultSpace::Ask{pair:[i,j],left:b[0].iter().copied().collect(),right:b[1].iter().copied().collect(),orders:os.len()}));}
 }}
 best.map(|p|p.1).unwrap_or(ResultSpace::Indeterminate)
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn learn_only_a_decisive_preference(){let a=vec![vec![true,false,true,false],vec![false,true,true,false]];match analyze(&a,&[]){ResultSpace::Ask{pair,left,right,orders}=>{assert_eq!(pair,[0,1]);assert_eq!(left,vec![0]);assert_eq!(right,vec![1]);assert_eq!(orders,24);},x=>panic!("{x:?}")};assert_eq!(analyze(&a,&[[1,0]]),ResultSpace::Resolved{winner:1,orders:12});}
 #[test]fn no_fabricated_tiebreak_or_cyclic_preference(){let t=vec![vec![true,false],vec![true,false]];assert_eq!(analyze(&t,&[]),ResultSpace::Indeterminate);assert_eq!(analyze(&t,&[[0,1],[1,0]]),ResultSpace::Indeterminate);}
}
