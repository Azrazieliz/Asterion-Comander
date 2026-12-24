//! Conditional source-grounded inference over a narrow event proposition
//! fragment. The learned dependency graph is evidence, not a truth oracle.
//! Projection preserves original role identity and explicit scope; anything
//! not licensed by the compiled structural fragment remains unresolved.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;
#[derive(Clone,Debug)]
struct Node{form:String,pos:String,tag:String,rel:String,head:usize,spans:[usize;2]}
fn principal(s:&str)->&str{s.split(':').next().unwrap_or(s)}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Phrase{head:String,words:Vec<(String,String)>}
#[derive(Clone,Debug)]
pub struct Proposition{predicate:String,aspect:Vec<String>,arguments:BTreeMap<String,Phrase>,locations:BTreeSet<Phrase>,negative:bool,subject_identified:bool,root_span:[usize;2],original_sha:String}
fn phrase(nodes:&[Node],children:&[Vec<usize>],id:usize,locative:bool)->Option<Phrase>{
 let root=nodes.get(id)?;
 if !matches!(root.pos.as_str(),"NOUN"|"PROPN"){return None;}
 let mut todo=vec![id];let mut words=vec![];let mut visited=BTreeSet::new();let mut cases=vec![];
 while let Some(i)=todo.pop(){
  if !visited.insert(i){return None;}let n=&nodes[i];let rel=if i==id{"$head"}else{principal(&n.rel)};
  if i!=id&&!matches!(rel,"det"|"amod"|"compound"|"flat"|"nummod"|"case"){return None;}
  if i!=id&&!matches!(n.pos.as_str(),"DET"|"ADJ"|"NOUN"|"PROPN"|"NUM"|"ADP"){return None;}
  if matches!(n.form.as_str(),"no"|"all"|"every"|"each"|"not"|"any"|"neither"|"none"|"only"|"other"|"former"|"alleged"|"fake"){return None;}
  if rel=="det"&&!matches!(n.form.as_str(),"a"|"an"|"the"){return None;}
  if rel=="case"{cases.push(n.form.as_str());}
  words.push((i,rel.to_owned(),n.form.clone()));
  todo.extend(children[i].iter().copied());
 }
 if locative{
  if cases.len()!=1||!matches!(cases[0],"in"|"on"|"at"|"under"|"above"|"inside"|"outside"|"near"|"beside"|"behind"|"beneath"){return None;}
 }else if !cases.is_empty(){return None;}
 words.sort_by_key(|r|r.0);
 Some(Phrase{head:root.form.clone(),words:words.into_iter().map(|(_,rel,form)|(rel,form)).collect()})
}
fn graph(v:&Value)->Option<(Vec<Node>,Vec<Vec<usize>>,usize)>{
 let rows=v["tokens"].as_array()?;let mut nodes=vec![Node{form:String::new(),pos:String::new(),tag:String::new(),rel:String::new(),head:0,spans:[0,0]}];
 for(i,r)in rows.iter().enumerate(){if r["id"].as_u64()!=Some(i as u64+1){return None;}
  nodes.push(Node{form:r["surface"].as_str()?.to_lowercase(),pos:r["partOfSpeech"].as_str()?.into(),tag:r["tag"].as_str()?.into(),rel:r["relation"].as_str()?.into(),head:usize::try_from(r["head"].as_u64()?).ok()?,spans:serde_json::from_value(r["byteSpan"].clone()).ok()?});
 }
 let root=usize::try_from(v["root"].as_u64()?).ok()?;if root==0||root>=nodes.len(){return None;}
 let mut children=vec![vec![];nodes.len()];for(i,n)in nodes.iter().enumerate().skip(1){if n.head>=nodes.len()||n.head==i||n.head==0&&i!=root{return None;}children[n.head].push(i);}
 let mut visible=BTreeSet::new();let mut stack=vec![root];while let Some(i)=stack.pop(){if !visible.insert(i){return None;}stack.extend(children[i].iter().copied());}
 if visible.len()!=nodes.len()-1{return None;}Some((nodes,children,root))
}
pub fn from_graph(v:&Value)->Option<Proposition>{
 if v["questionPunctuation"]==true{return None;}
 let(nodes,children,root)=graph(v)?;let predicate=&nodes[root];
 if predicate.pos!="VERB"||predicate.tag.contains("Mood=Imp"){return None;}
 let mut arguments=BTreeMap::new();let mut locations=BTreeSet::new();let mut aspect=vec![];let mut negative=false;let mut subject_identified=false;
 for &i in &children[root]{let n=&nodes[i];
  match principal(&n.rel){
   "punct"=>{if n.form!="."||!children[i].is_empty(){return None;}},
   "aux"=>{if n.rel!="aux"||!matches!(n.form.as_str(),"is"|"are"|"was"|"were"|"am")||!children[i].is_empty(){return None;}aspect.push((i,n.form.clone()));},
   "advmod"|"neg"=>{if n.form!="not"||negative||!children[i].is_empty(){return None;}negative=true;},
   "nsubj"|"obj"|"iobj"=>{
    if n.rel.contains(':'){return None;}let p=phrase(&nodes,&children,i,false)?;
    if n.rel=="nsubj"{
     // Contradiction is conditional on same explicitly named participant;
     // two indefinite witnesses need not be the same individual.
     subject_identified=n.pos=="PROPN"&&p.words.iter().all(|(rel,_)|matches!(rel.as_str(),"$head"|"flat"|"compound"));
     if !subject_identified&&!p.words.iter().any(|(rel,w)|rel=="det"&&matches!(w.as_str(),"a"|"an"|"the")){return None;}
    }
    if arguments.insert(n.rel.clone(),p).is_some(){return None;}
   },
   "obl"=>{if n.rel!="obl"{return None;}locations.insert(phrase(&nodes,&children,i,true)?);},
   _=>return None,
  }
 }
 if !arguments.contains_key("nsubj")||aspect.len()!=1{return None;}
 aspect.sort_by_key(|r|r.0);
 // Restrict to explicit progressive events, preserving auxiliary tense.
 if !predicate.tag.contains("VerbForm=Part")&&!predicate.form.ends_with("ing"){return None;}
 Some(Proposition{predicate:predicate.form.clone(),aspect:aspect.into_iter().map(|(_,w)|w).collect(),arguments,locations,negative,subject_identified,root_span:predicate.spans,original_sha:v["originalSha256"].as_str()?.to_owned()})
}
pub fn analyze(model:&crate::StructureModel,text:&str,memory:u64,c:&AtomicBool)->Result<Option<Proposition>,String>{Ok(from_graph(&crate::analyze(model,text,memory,c)?))}
pub fn compare(a:Option<&Proposition>,b:Option<&Proposition>)->Value{
 let (Some(a),Some(b))=(a,b)else{return json!({"relation":"unresolved","reason":"event projection outside licensed grammatical scope","meaningEstablished":false});};
 let common=a.predicate==b.predicate&&a.aspect==b.aspect&&a.arguments==b.arguments;
 let (relation,rule)=if !common{("unresolved","predicate, tense or participant identity not established")}
 else if a.negative==b.negative&&a.locations==b.locations{("entailment","same-projected-event")}
 else if !a.negative&&!b.negative&&b.locations.is_subset(&a.locations){("entailment","positive-event-locative-constraint-projection")}
 else if a.subject_identified&&b.subject_identified&&a.negative!=b.negative&&a.locations==b.locations&&a.arguments.len()==1{("contradiction","same-explicit-named-participant-opposite-event-polarity")}
 else{("unresolved","different or unlicensed scope")};
 json!({"relation":relation,"rule":rule,"premiseSourceSha256":a.original_sha,"hypothesisSourceSha256":b.original_sha,"premisePredicateSpan":a.root_span,"hypothesisPredicateSpan":b.root_span,"premiseLocativeConstraints":a.locations.len(),"hypothesisLocativeConstraints":b.locations.len(),"conditionalOnCorrectDependencyAndReferentBinding":true,"meaningEstablished":false,"worldFactsAsserted":false,"externalModel":false})
}
#[cfg(test)]mod tests{
 use super::*;
 fn event(name:&str,subject:&str,neg:bool,loc:bool)->Value{
  let n=|id,form:&str,pos:&str,tag:&str,head,rel:&str|json!({"id":id,"surface":form,"partOfSpeech":pos,"tag":tag,"head":head,"relation":rel,"byteSpan":[id,id+1]});
  let mut v=vec![n(1,name,subject,subject,3,"nsubj"),n(2,"is","AUX","AUX",3,"aux"),n(3,"running","VERB","VERB|VerbForm=Part",0,"root")];
  if neg{v.push(n(4,"not","PART","PART",3,"advmod"));}
  if loc{let i=v.len()+1;v.extend([n(i,"in","ADP","ADP",i+2,"case"),n(i+1,"a","DET","DET",i+2,"det"),n(i+2,"park","NOUN","NOUN",3,"obl")]);}
  json!({"tokens":v,"root":3,"originalSha256":"test"})
 }
 #[test]fn positive_projection_and_named_contradiction_keep_direction(){
  let a=from_graph(&event("Alice","PROPN",false,true)).unwrap();let b=from_graph(&event("Alice","PROPN",false,false)).unwrap();let c=from_graph(&event("Alice","PROPN",true,false)).unwrap();
  assert_eq!(compare(Some(&a),Some(&b))["relation"],"entailment");assert_eq!(compare(Some(&b),Some(&a))["relation"],"unresolved");assert_eq!(compare(Some(&b),Some(&c))["relation"],"contradiction");assert_eq!(compare(Some(&a),Some(&c))["relation"],"unresolved");
 }
}
