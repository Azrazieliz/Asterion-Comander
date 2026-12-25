//! Exact sum/product variable elimination over integer multiplicities.  Unlike
//! max-sum ranking, this distinguishes zero, one and several globally supported
//! mechanisms without ever materialising the full product of program choices.
//! Every local table/index and arithmetic operation is admitted or returns an
//! error. Exceeding resources never becomes constructive or negative evidence.
use std::collections::BTreeSet;
#[derive(Clone)] pub(super) struct Table{pub scope:Vec<usize>,pub counts:Vec<u64>}
pub(super) struct Space{pub sizes:Vec<usize>,rows:usize,mem:u64,pub max_local_rows:usize,pub joins:u64}
impl Space{
 pub fn new(sizes:Vec<usize>,rows:usize,mem:u64)->Result<Self,String>{if sizes.is_empty()||sizes.iter().any(|&v|v==0)||rows==0{return Err("E_TYPE: nonempty exact hypothesis domains and table grant required".into());}Ok(Self{sizes,rows,mem,max_local_rows:0,joins:0})}
 pub fn product(&self,scope:&[usize])->Result<u64,String>{let mut n=1u64;for i in scope{n=n.checked_mul(*self.sizes.get(*i).ok_or("E_SCOPE: unknown source choice index")? as u64).ok_or("E_RESOURCE: exact hypothesis multiplicity exceeds integer range")?;}Ok(n)}
 pub fn extent(&mut self,scope:&[usize])->Result<usize,String>{if scope.windows(2).any(|s|s[0]>=s[1]){return Err("E_TYPE: factor scope must be unique and ordered".into());}let n=self.product(scope)?;if n>self.rows as u64||n>self.mem/32{return Err("E_RESOURCE: exact local source hypothesis table exceeds grant".into());}self.max_local_rows=self.max_local_rows.max(n as usize);Ok(n as usize)}
 pub fn decode(&self,scope:&[usize],mut n:usize)->Vec<usize>{let mut a=vec![0;self.sizes.len()];for &i in scope.iter().rev(){a[i]=n%self.sizes[i];n/=self.sizes[i];}a}
 fn index(&self,scope:&[usize],a:&[usize])->usize{scope.iter().fold(0,|n,&i|n*self.sizes[i]+a[i])}
 pub fn marginal<F>(&mut self,initial:&[Table],keep:&[usize],mut grant:F)->Result<Table,String>where F:FnMut(usize)->Result<(),String>{
  let mut active=(0..self.sizes.len()).filter(|v|!keep.contains(v)).collect::<BTreeSet<_>>();
  let memory_bound=|fs:&[Table]|fs.iter().try_fold(0u64,|a,f|a.checked_add(f.counts.len()as u64*24+f.scope.len()as u64*32+256).ok_or("E_RESOURCE: exact source hypothesis bookkeeping".to_string()));
  self.extent(keep)?;if memory_bound(initial)?>self.mem/3{return Err("E_RESOURCE: exact source hypothesis evidence storage".into());}for t in initial{if self.extent(&t.scope)?!=t.counts.len(){return Err("E_TYPE: exact original hypothesis factor extent differs".into());}}let mut fs=initial.to_vec();
  while !active.is_empty(){
   let mut best=None::<(u64,usize,Vec<usize>)>;for &v in &active{let mut all=BTreeSet::from([v]);for t in fs.iter().filter(|t|t.scope.contains(&v)){all.extend(t.scope.iter().copied());}let scope=all.into_iter().collect::<Vec<_>>();let p=self.product(&scope)?;
    if best.as_ref().is_none_or(|(n,prev,_)|(p,v)<(*n,*prev)){best=Some((p,v,scope));}}
   let(_,v,scope)=best.unwrap();let n=self.extent(&scope)?;let rest=scope.iter().copied().filter(|&x|x!=v).collect::<Vec<_>>();let count=self.extent(&rest)?;let(mut selected,mut left):(Vec<Table>,Vec<Table>)=fs.into_iter().partition(|t|t.scope.contains(&v));if (memory_bound(&left)?+memory_bound(&selected)?).checked_add(count as u64*24).is_none_or(|s|s>self.mem/3){return Err("E_RESOURCE: exact source intermediate factors".into());}
   grant(n.saturating_mul(selected.len()+scope.len()+1))?;let mut sums=vec![0u64;count];
   for j in 0..n{let a=self.decode(&scope,j);let mut p=1u64;for f in &selected{p=p.checked_mul(f.counts[self.index(&f.scope,&a)]).ok_or("E_RESOURCE: exact source join multiplicity")?;if p==0{break;}}
    let k=self.index(&rest,&a);sums[k]=sums[k].checked_add(p).ok_or("E_RESOURCE: exact source marginal multiplicity")?;}
   self.joins+=1;selected.clear();left.push(Table{scope:rest,counts:sums});fs=left;active.remove(&v);
  }
  let n=self.extent(keep)?;grant(n.saturating_mul(fs.len()+keep.len()+1))?;let mut counts=vec![1u64;n];
  for (j,p)in counts.iter_mut().enumerate(){let a=self.decode(keep,j);for f in &fs{*p=p.checked_mul(f.counts[self.index(&f.scope,&a)]).ok_or("E_RESOURCE: exact source marginal product")?;if *p==0{break;}}}
  Ok(Table{scope:keep.to_vec(),counts})
 }
}
