//! Quantifier-polarized noun substitution grounded in the originale lexical
//! hypernym graph. This is a conditional inference frontier, not a general
//! NLI classifier or an external model.
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;
#[derive(Clone,Debug)]
struct Node{form:String,pos:String,rel:String,head:usize,span:[usize;2]}
#[derive(Clone,Debug)]
pub struct Graph{nodes:Vec<Node>,root:usize,sha:String,context:String}
pub fn parse(model:&crate::StructureModel,text:&str,memory:u64,c:&AtomicBool)->Result<Graph,String>{
 let v=crate::analyze(model,text,memory,c)?;let mut nodes=vec![];
 for(i,r)in v["tokens"].as_array().ok_or("E_STRUCTURE: token graph")?.iter().enumerate(){
  if r["id"].as_u64()!=Some(i as u64+1){return Err("E_STRUCTURE: token identity".into());}
  nodes.push(Node{form:r["surface"].as_str().unwrap_or("").to_lowercase(),pos:r["partOfSpeech"].as_str().unwrap_or("").into(),rel:r["relation"].as_str().unwrap_or("").into(),head:r["head"].as_u64().unwrap_or(u64::MAX)as usize,span:serde_json::from_value(r["byteSpan"].clone()).map_err(|e|e.to_string())?});
 }
 Ok(Graph{nodes,root:v["root"].as_u64().unwrap_or(0)as usize,sha:v["originalSha256"].as_str().unwrap_or("").into(),context:text.into()})
}
fn polarity(g:&Graph,at:usize)->Option<&'static str>{
 let n=g.nodes.get(at)?;if n.pos!="NOUN"{return None;}
 let dep=g.nodes.iter().filter(|x|x.head==at+1).collect::<Vec<_>>();
 // Non-intersective nominal modifiers, apposition, compounds and relative
 // clauses may defeat simple class inclusion. Only determiner and
 // punctuation dependents establish this narrow licensed projection.
 if dep.iter().any(|d|!matches!(d.rel.as_str(),"det"|"punct"|"cop"|"nsubj")){return None;}
 let determiner=dep.iter().filter(|d|d.rel=="det").map(|d|d.form.as_str()).collect::<Vec<_>>();
 if determiner.len()!=1{return None;}
 let q=determiner[0];
 match n.rel.as_str(){
  "nsubj"=>match q{"a"|"an"|"some"=>Some("upward"),"all"|"every"|"each"|"no"=>Some("downward"),_=>None},
  "obj" if matches!(q,"a"|"an"|"some")=>{
   // Subject-level "no" moves the entire predicate into downward scope;
   // that case remains unresolved rather than reversing an unknown scope.
   if g.nodes.iter().any(|x|x.form=="no"){None}else{Some("upward")}
  },
  "root" if matches!(q,"a"|"an"|"some")&&dep.iter().any(|d|d.rel=="cop"&&matches!(d.form.as_str(),"is"|"are"|"was"|"were"))&&dep.iter().any(|d|d.rel=="nsubj")&&!g.nodes.iter().any(|x|x.form=="no")=>Some("upward"),
  _=>None,
 }
}
pub fn compare(a:&Graph,b:&Graph,bank:&mut crate::lexical_knowledge::Bank,c:&AtomicBool)->Result<Value,String>{
 let unresolved=||json!({"strict":"unresolved","contextual":"unresolved","meaningEstablished":false});
 if a.nodes.len()!=b.nodes.len()||a.root!=b.root||a.root==0{return Ok(unresolved());}
 let mut changed=None;
 for(i,(x,y))in a.nodes.iter().zip(&b.nodes).enumerate(){
  if x.head!=y.head||x.rel!=y.rel||x.pos!=y.pos{return Ok(unresolved());}
  if matches!(x.rel.split(':').next().unwrap_or(""),"conj"|"cc"|"advcl"|"ccomp"|"xcomp"|"acl")||matches!(x.form.as_str(),"not"|"n't"|"never"|"only"|"without"|"if"|"unless"|"may"|"might"|"could"|"would"|"must"|"should")||matches!(y.form.as_str(),"not"|"n't"|"never"|"only"|"without"|"if"|"unless"|"may"|"might"|"could"|"would"|"must"|"should"){return Ok(unresolved());}
  if x.form!=y.form{
   if x.rel=="det"&&matches!((x.form.as_str(),y.form.as_str()),("a","an")|("an","a")){continue;}
   if x.pos!="NOUN"||changed.replace(i).is_some(){return Ok(unresolved());}
  }
 }
 let Some(i)=changed else{return Ok(unresolved());};let(Some(direction),Some(other))=(polarity(a,i),polarity(b,i))else{return Ok(unresolved());};if direction!=other{return Ok(unresolved());}
 let(x,y,context)=if direction=="upward"{(&a.nodes[i],&b.nodes[i],&a.context)}else{(&b.nodes[i],&a.nodes[i],&b.context)};
 let evidence=bank.noun_entailment(&x.form,&y.form,context,c)?;
 Ok(json!({"strict":if evidence["allOriginalSensesCovered"]==true{"entailment"}else{"unresolved"},"contextual":if evidence["contextRankedSenseCovered"]==true{"entailment"}else{"unresolved"},"polarity":direction,"premiseSourceSha256":a.sha,"hypothesisSourceSha256":b.sha,"premiseChangedSpan":a.nodes[i].span,"hypothesisChangedSpan":b.nodes[i].span,"originalLexicalEvidence":evidence,"conditionalOnOriginalGraphAndReferentBinding":true,"meaningEstablished":false,"externalModel":false}))
}
