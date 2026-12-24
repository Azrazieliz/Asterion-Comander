//! Original dependency-role evidence for pair learning. No hand-written
//! domain categories: actual learned source parse roles preserve direction,
//! participants, scope and modifiers instead of bag-of-words similarity.
use serde_json::Value;
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Clone,Debug)]
struct Node{form:String,pos:String,tag:String,rel:String,head:usize,margin:f64}
#[derive(Clone,Debug)]
struct Graph{nodes:Vec<Node>,root:usize,edges:BTreeSet<(String,String,String)>,roles:BTreeSet<(String,String)>,arguments:BTreeSet<(String,String,String)>,modifiers:BTreeSet<(String,String,String)>,numbers:BTreeMap<String,BTreeSet<String>>,negative:BTreeSet<String>}
fn principal(rel:&str)->&str{rel.split(':').next().unwrap_or(rel)}
fn words(v:&Value)->Result<Graph,String>{
 let rows=v["tokens"].as_array().ok_or("E_STRUCTURE: original source dependency nodes")?;let mut nodes=vec![Node{form:"$root".into(),pos:"ROOT".into(),tag:"ROOT".into(),rel:"root".into(),head:0,margin:0.}];
 for(i,row)in rows.iter().enumerate(){if row["id"].as_u64()!=Some(i as u64+1){return Err("E_STRUCTURE: original dependency identity".into());}
  nodes.push(Node{form:row["surface"].as_str().ok_or("E_STRUCTURE: original token")?.to_lowercase(),pos:row["partOfSpeech"].as_str().unwrap_or("").into(),tag:row["tag"].as_str().unwrap_or("").into(),rel:row["relation"].as_str().unwrap_or("").into(),head:row["head"].as_u64().unwrap_or(u64::MAX)as usize,margin:row["decisionMargin"].as_f64().unwrap_or(0.)});
 }
 let root=v["root"].as_u64().unwrap_or(0)as usize;if root==0||root>=nodes.len(){return Err("E_STRUCTURE: original dependency root".into());}
 let mut g=Graph{nodes,root,edges:BTreeSet::new(),roles:BTreeSet::new(),arguments:BTreeSet::new(),modifiers:BTreeSet::new(),numbers:BTreeMap::new(),negative:BTreeSet::new()};
 for n in g.nodes.iter().skip(1){if n.head>=g.nodes.len(){return Err("E_STRUCTURE: original dependency head".into());}if n.pos=="PUNCT"{continue;}
  let h=&g.nodes[n.head];let rel=principal(&n.rel).to_owned();
  g.edges.insert((h.form.clone(),rel.clone(),n.form.clone()));g.roles.insert((n.form.clone(),rel.clone()));
  if matches!(rel.as_str(),"nsubj"|"csubj"|"obj"|"iobj"|"obl"|"xcomp"|"ccomp"){g.arguments.insert((h.form.clone(),rel.clone(),n.form.clone()));}
  if matches!(rel.as_str(),"amod"|"advmod"|"nmod"|"obl"|"acl"|"compound"|"appos"){g.modifiers.insert((h.form.clone(),rel.clone(),n.form.clone()));}
  if rel=="nummod"||n.pos=="NUM"{g.numbers.entry(h.form.clone()).or_default().insert(n.form.clone());}
  // Negation is explicit source morphology or an exact negation token in
  // a parsed grammatical scope. This is a structural hypothesis only.
  if n.tag.split('|').any(|x|x=="Polarity=Neg")||matches!(n.form.as_str(),"not"|"n't"|"never"|"no"|"without"){
   let scope=if n.head==0{g.nodes[root].form.clone()}else{h.form.clone()};g.negative.insert(scope);
  }
 }
 Ok(g)
}
fn overlap<T:Ord>(a:&BTreeSet<T>,b:&BTreeSet<T>)->[f32;3]{let n=a.intersection(b).count()as f32;[n/a.len().max(1)as f32,n/b.len().max(1)as f32,n/a.union(b).count().max(1)as f32]}
fn ratios(g:&Graph)->[f32;4]{let n=g.nodes.len().saturating_sub(1).max(1)as f32;[g.arguments.len()as f32/n,g.modifiers.len()as f32/n,g.negative.len()as f32/n,g.nodes.iter().skip(1).map(|v|v.margin.max(0.).ln_1p()as f32).sum::<f32>()/n]}
pub const STRUCTURAL_WIDTH:usize=32;
pub struct PairStructure(Graph);
impl PairStructure{pub fn byte_estimate(&self)->u64{let g=&self.0;((g.nodes.len()*256+g.edges.len()*256+g.roles.len()*160+g.arguments.len()*256+g.modifiers.len()*256+g.numbers.len()*160+g.negative.len()*96)as u64).saturating_add(1024)}}
pub fn analyze_structure(model:&crate::StructureModel,text:&str,memory:u64,c:&AtomicBool)->Result<PairStructure,String>{Ok(PairStructure(words(&crate::analyze(model,text,memory,c)?)?))}
pub fn compare_structure(premise:&PairStructure,hypothesis:&PairStructure)->Result<Vec<f32>,String>{
 let a=&premise.0;let b=&hypothesis.0;let mut f=vec![];
 f.extend(overlap(&a.edges,&b.edges));f.extend(overlap(&a.roles,&b.roles));f.extend(overlap(&a.arguments,&b.arguments));f.extend(overlap(&a.modifiers,&b.modifiers));f.extend(overlap(&a.negative,&b.negative));
 f.extend([(a.nodes[a.root].form==b.nodes[b.root].form)as u8 as f32,(a.nodes[a.root].pos==b.nodes[b.root].pos)as u8 as f32,(a.nodes[a.root].tag==b.nodes[b.root].tag)as u8 as f32]);
 f.extend(ratios(a));f.extend(ratios(b));
 let mut swaps=0usize;for (head,role,arg)in &a.arguments{if matches!(role.as_str(),"nsubj"|"obj"|"iobj")&&b.arguments.iter().any(|(h,r,o)|h==head&&o==arg&&r!=role){swaps+=1;}}
 let same_head_numbers=a.numbers.iter().filter(|(k,_)|b.numbers.contains_key(*k)).count();let mismatch=a.numbers.iter().filter(|(k,v)|b.numbers.get(*k).is_some_and(|x|*v!=x)).count();
 f.extend([swaps as f32/a.arguments.len().max(1)as f32,same_head_numbers as f32/a.numbers.len().max(1)as f32,mismatch as f32/same_head_numbers.max(1)as f32,
  a.negative.symmetric_difference(&b.negative).count()as f32/a.negative.union(&b.negative).count().max(1)as f32,
  a.modifiers.difference(&b.modifiers).count()as f32/a.modifiers.len().max(1)as f32,b.modifiers.difference(&a.modifiers).count()as f32/b.modifiers.len().max(1)as f32]);
 if f.len()!=STRUCTURAL_WIDTH{return Err("E_INVARIANT: original structural feature extent".into());}Ok(f)
}
pub fn graph_features(premise:&Value,hypothesis:&Value)->Result<Vec<f32>,String>{compare_structure(&PairStructure(words(premise)?),&PairStructure(words(hypothesis)?))}
pub fn features(model:&crate::StructureModel,premise:&str,hypothesis:&str,memory:u64,c:&AtomicBool)->Result<Vec<f32>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original structural pair evidence".into());}
 let a=analyze_structure(model,premise,memory,c)?;let b=analyze_structure(model,hypothesis,memory,c)?;compare_structure(&a,&b)
}
#[cfg(test)]mod tests{
 use super::*;use serde_json::json;
 #[test]fn exact_source_argument_direction_and_modifier_removal_are_distinct(){
  let node=|id,form,head,rel,pos|json!({"id":id,"surface":form,"head":head,"relation":rel,"partOfSpeech":pos,"decisionMargin":10});
  let a=json!({"root":2,"tokens":[node(1,"dog",2,"nsubj","NOUN"),node(2,"chases",0,"root","VERB"),node(3,"cat",2,"obj","NOUN"),node(4,"small",3,"amod","ADJ")]});
  let b=json!({"root":2,"tokens":[node(1,"cat",2,"nsubj","NOUN"),node(2,"chases",0,"root","VERB"),node(3,"dog",2,"obj","NOUN")]});
  let f=graph_features(&a,&b).unwrap();assert_eq!(f.len(),STRUCTURAL_WIDTH);assert_eq!(f[15],1.);assert_eq!(f[26],1.);assert_eq!(f[30],1.);
 }
}
