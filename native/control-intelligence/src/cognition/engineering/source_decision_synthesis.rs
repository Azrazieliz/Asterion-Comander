//! Learn an independent lazy decision program from a *complete* typed source
//! quotient and observed original results. No target expression or source
//! body is copied. Predicates come exclusively from guaranteed-constant
//! original source partitions (never from arbitrary representative values).
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

#[derive(Clone,Debug)]enum Op{Flag,LitEq(Value),LitLt(Value),PairEq(usize),PairLt(usize)}
#[derive(Clone)]struct Atom{arg:usize,op:Op,source:String,out:Vec<bool>}
fn number(v:&Value)->Result<i128,String>{v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from)).ok_or_else(||"E_TYPE: exact integer decision witness required".to_owned())}
fn test(a:usize,op:&Op,row:&[Value])->Result<bool,String>{let x=&row[a];Ok(match op{Op::Flag=>x.as_bool().ok_or("E_TYPE: Boolean source witness")?,Op::LitEq(v)=>x==v,Op::LitLt(v)=>number(x)?<number(v)?,Op::PairEq(j)=>x==&row[*j],Op::PairLt(j)=>number(x)?<number(&row[*j])?})}
fn atoms(domain:&Value,names:&[String],rows:&[Vec<Value>],cap:usize)->Result<Vec<Atom>,String>{
    let types=domain["originalFormalTypes"].as_array().ok_or("E_SCOPE: original typed decision proof")?;let axes=domain["actualDisjointExhaustiveAxisPartitions"].as_array().ok_or("E_SCOPE: original typed decision boundaries")?;
    let comps=domain["actualRelatedSourceFormalComponents"].as_array().ok_or("E_SCOPE: original typed decision relation components")?;
    if names.len()!=types.len()||axes.len()!=types.len()||comps.len()!=types.len(){return Err("E_TYPE: source decision formal extent changed".into());}
    let mut list=vec![];for i in 0..names.len(){let n=&names[i];let ty=types[i].as_str().ok_or("E_TYPE: decision formal source type")?;
        if ty=="bool"{list.push((i,Op::Flag,n.clone()));continue;}
        for cell in axes[i].as_array().ok_or("E_SCOPE: source decision axis classes")?{let c=&cell["class"];let v=&c["value"];match c["kind"].as_str(){
            Some("integer-singleton")=>{let num=number(v)?;let literal=format!("{num}{ty}");list.push((i,Op::LitEq(v.clone()),format!("{n} == {literal}")));list.push((i,Op::LitLt(v.clone()),format!("{n} < {literal}")));},
            Some("string-singleton")=>{let literal=format!("{:?}",v.as_str().ok_or("E_TYPE: original decision string boundary")?);list.push((i,Op::LitEq(v.clone()),format!("{n} == {literal}")));},_=>(),
        }}
        for j in i+1..names.len(){if comps[i]!=comps[j]||types[i]!=types[j]{continue;}list.push((i,Op::PairEq(j),format!("{n} == {}",names[j])));
            if ty!="&str"{list.push((i,Op::PairLt(j),format!("{n} < {}",names[j])));}}
    }
    if list.len()>cap{return Err("E_RESOURCE: native complete decision basis exceeds grant".into());}
    // Trace equality only removes redundant candidate predicates; it is not
    // used as a proof outside this independently proven complete domain.
    let mut unique=BTreeMap::<Vec<bool>,Atom>::new();for (arg,op,source)in list{
        let out=rows.iter().map(|r|test(arg,&op,r)).collect::<Result<Vec<_>,_>>()?;
        if out.iter().all(|v|*v)||out.iter().all(|v|!*v){continue;}
        let a=Atom{arg,op,source,out:out.clone()};if unique.get(&out).is_none_or(|old|(a.source.len(),&a.source)<(old.source.len(),&old.source)){unique.insert(out,a);}
    }
    let mut v=unique.into_values().collect::<Vec<_>>();v.sort_by(|a,b|a.source.cmp(&b.source));Ok(v)
}
#[derive(Clone,Copy)]struct Node{a:usize,lo:usize,hi:usize}
#[derive(Clone,Copy)]struct Answer{node:usize,path_cost:u64,depth:usize}
struct Search<'a>{basis:&'a[Atom],labels:&'a[usize],weights:&'a[u64],terminals:&'a[String],bool_output:bool,cancel:&'a AtomicBool,fuel:u64,work:u64,visits:usize,state_cap:usize,beam:usize,
 nodes:Vec<Node>,intern:BTreeMap<(usize,usize,usize),usize>,memo:BTreeMap<Vec<usize>,Answer>}
impl Search<'_>{
 fn charge(&mut self,n:usize)->Result<(),String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source decision search".into());}let n=n as u64;if n>self.fuel{return Err("E_RESOURCE: bounded decision architecture search exhausted".into());}self.fuel-=n;self.work+=n;Ok(())}
 fn intern(&mut self,a:usize,lo:usize,hi:usize)->usize{if lo==hi{return lo;}if let Some(&v)=self.intern.get(&(a,lo,hi)){return v;}let ix=self.nodes.len()+self.terminals.len();self.nodes.push(Node{a,lo,hi});self.intern.insert((a,lo,hi),ix);ix}
 fn solve(&mut self,rows:&[usize],depth:usize)->Result<Answer,String>{
    self.charge(rows.len())?;let first=self.labels[rows[0]];if rows.iter().all(|&i|self.labels[i]==first){return Ok(Answer{node:first,path_cost:0,depth:0});}
    if let Some(&a)=self.memo.get(rows){return Ok(a);}if depth>128||self.visits>=self.state_cap{return Err("E_RESOURCE: independent source decision search state grant".into());}self.visits+=1;
    let mut parent_hist=vec![0u64;self.terminals.len()];for &r in rows{parent_hist[self.labels[r]]+=1;}let parent_imp=rows.len()as f64-parent_hist.iter().map(|n|(*n as f64).powi(2)).sum::<f64>()/rows.len()as f64;
    let mut split=vec![];for a in 0..self.basis.len(){self.charge(rows.len())?;let(mut h0,mut h1)=(vec![0u64;self.terminals.len()],vec![0u64;self.terminals.len()]);let(mut n0,mut n1)=(0u64,0u64);for &r in rows{
        if self.basis[a].out[r]{n1+=1;h1[self.labels[r]]+=1;}else{n0+=1;h0[self.labels[r]]+=1;}}
        if n0==0||n1==0{continue;}let impurity=(n0+n1)as f64-h0.iter().map(|n|(*n as f64).powi(2)).sum::<f64>()/n0 as f64-h1.iter().map(|n|(*n as f64).powi(2)).sum::<f64>()/n1 as f64;
        let weight=self.weights[self.basis[a].arg];split.push((a,(impurity-parent_imp)/weight as f64,n0.max(n1),self.basis[a].source.len()));
    }
    split.sort_by(|a,b|a.1.total_cmp(&b.1).then_with(||(a.2,a.3,a.0).cmp(&(b.2,b.3,b.0))));let mut best=None::<Answer>;
    for (a,_,_,_) in split.into_iter().take(self.beam){self.charge(rows.len())?;let(mut lo,mut hi)=(vec![],vec![]);for &r in rows{if self.basis[a].out[r]{hi.push(r);}else{lo.push(r);}}
        let l=self.solve(&lo,depth+1)?;let h=self.solve(&hi,depth+1)?;let cost=(rows.len()as u64).saturating_mul(self.weights[self.basis[a].arg]).saturating_add(l.path_cost).saturating_add(h.path_cost);let d=1+l.depth.max(h.depth);
        if best.is_none_or(|v|(cost,d)<(v.path_cost,v.depth)){best=Some(Answer{node:self.intern(a,l.node,h.node),path_cost:cost,depth:d});}
    }
    let best=best.ok_or("E_EVIDENCE: original source decisions are not separable by their proved complete-domain basis")?;self.memo.insert(rows.to_vec(),best);Ok(best)
 }
 fn evaluate(&self,mut root:usize,row:&[Value])->Result<usize,String>{while root>=self.terminals.len(){let n=self.nodes[root-self.terminals.len()];let a=&self.basis[n.a];root=if test(a.arg,&a.op,row)?{n.hi}else{n.lo};}Ok(root)}
 fn render(&self,root:usize,limit:usize,seen:&mut BTreeSet<usize>)->Result<String,String>{
    if root<self.terminals.len(){return Ok(self.terminals[root].clone());}seen.insert(root);let Node{a,lo,hi}=self.nodes[root-self.terminals.len()];let p=format!("({})",self.basis[a].source);
    let mut recur=|i|self.render(i,limit,seen);
    let s=if !self.bool_output{let yes=recur(hi)?;let no=recur(lo)?;format!("(if {p} {{ {yes} }} else {{ {no} }})")}else{match(lo,hi){(0,1)=>p,(1,0)=>format!("!{p}"),(0,_)=>format!("({p} && {})",recur(hi)?),(1,_)=>format!("(!{p} || {})",recur(hi)?),
        (_,0)=>format!("(!{p} && {})",recur(lo)?),(_,1)=>format!("({p} || {})",recur(lo)?),_=>{let yes=recur(hi)?;let no=recur(lo)?;format!("(if {p} {{ {yes} }} else {{ {no} }})")}}};
    if s.len()>limit{return Err("E_RESOURCE: materialized source decision expression exceeds grant".into());}Ok(s)
 }
}
pub(super) fn programs(domain:&Value,labels:&[bool],names:&[String],q:&Value,cancel:&AtomicBool)->Result<(Vec<Value>,u64),String>{
 let classes=labels.iter().map(|&v|v as usize).collect::<Vec<_>>();derive(domain,&classes,names,&["false".to_owned(),"true".to_owned()],true,q,cancel)
}
pub(super) fn transducers(domain:&Value,labels:&[usize],names:&[String],terminals:&[String],q:&Value,cancel:&AtomicBool)->Result<(Vec<Value>,u64),String>{
 if terminals.is_empty()||terminals.len()>128||labels.iter().any(|&v|v>=terminals.len()){return Err("E_TYPE: finite symbolic source output recipe identities".into());}derive(domain,labels,names,terminals,false,q,cancel)
}
fn derive(domain:&Value,labels:&[usize],names:&[String],terminals:&[String],bool_output:bool,q:&Value,cancel:&AtomicBool)->Result<(Vec<Value>,u64),String>{
 if domain["completeDeclaredTypedScalarDomainCovered"]!=true||domain["sourceResultProvenConstantWithinEachCell"]!=true||domain["sampleBasedEquivalenceClaim"]!=false{return Err("E_EVIDENCE: independent source invention requires complete typed domain, not samples".into());}
 let rows=domain["actualPositionalCellWitnesses"].as_array().filter(|v|v.len()==labels.len()&&!v.is_empty()&&v.len()<=4096).ok_or("E_SCOPE: source decision evidence extent")?.iter().map(|r|r["representatives"].as_array().cloned().ok_or("E_SCOPE: source decision witness")).collect::<Result<Vec<_>,_>>()?;
 let cap=q["grant"]["maxDecisionAtoms"].as_u64().unwrap_or(128).min(512)as usize;let basis=atoms(domain,names,&rows,cap)?;let grant=q["grant"]["maxDecisionSearchWork"].as_u64().unwrap_or(1500000).min(20000000);
 let state_cap=q["grant"]["maxDecisionSearchStates"].as_u64().unwrap_or(512).min(4096)as usize;let source_cap=q["grant"]["maxDecisionSourceBytes"].as_u64().unwrap_or(16384).min(131072)as usize;
 let weights=if let Some(arr)=q.get("actualSourceFormalPredicateCosts").and_then(Value::as_array){if arr.len()!=names.len(){return Err("E_TYPE: measured dependency cost formals".into());}arr.iter().map(|x|x.as_u64().filter(|v|*v>0&&*v<=10000).ok_or_else(||"E_TYPE: measured dependency work cost".to_owned())).collect::<Result<Vec<_>,String>>()?}else{vec![1;names.len()]};
 let mut models=vec![];let mut unique=BTreeSet::new();let mut total=0u64;
 for (beam,allocation) in [(1usize,grant/3),(3,grant-grant/3)]{
    let mut search=Search{basis:&basis,labels,weights:&weights,terminals,bool_output,cancel,fuel:allocation,work:0,visits:0,state_cap,beam,nodes:vec![],intern:BTreeMap::new(),memo:BTreeMap::new()};
    let result=search.solve(&(0..rows.len()).collect::<Vec<_>>(),0);total+=search.work;
    let a=match result{Ok(a)=>a,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
    if rows.iter().zip(labels).any(|(r,&y)|search.evaluate(a.node,r)!=Ok(y)){return Err("E_EVIDENCE: independently inferred decision program does not match all original cells".into());}
    let mut reached=BTreeSet::new();let source=search.render(a.node,source_cap,&mut reached)?;if !unique.insert(source.clone()){continue;}
    models.push(json!({"nativeSynthesizedRustBody":format!("{{ {source} }}"),"distinctExecutableDecisionNodes":reached.len(),"maximumDecisionDepth":a.depth,"totalEstimatedPredicateCostAcrossCompleteCells":a.path_cost,"predicateCostWeights":weights,"totalPredicateChecksAcrossCompleteCells":if weights.iter().all(|v|*v==1){Some(a.path_cost)}else{None},"comparedDistinctSourceBoundaryPredicates":basis.len(),"exploredObservationSubproblems":search.visits,"strategyBranchWidth":beam,"nativePredicateSearchWork":search.work,"sourceCopiedFromOriginal":false,"actualCompleteCellLabelsReproduced":rows.len()}));
 }Ok((models,total))
}
