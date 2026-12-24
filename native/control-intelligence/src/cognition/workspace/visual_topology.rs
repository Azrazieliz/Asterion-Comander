//! Answer structural questions about original image-derived diagram
//! evidence. Global graph traversal and counterfactual removal are computed
//! from exact connector witnesses, never invented arrows or causal facts.
use super::*;
type EdgeMap=BTreeMap<(String,String),String>;
struct Graph{root:String,panel:String,nodes:BTreeSet<String>,labels:BTreeMap<String,BTreeSet<String>>,directed:EdgeMap,undirected:EdgeMap}
fn words(v:&str)->Vec<String>{v.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn graphs(s:&Interaction)->Vec<Graph>{
 let mut out=vec![];
 for(root,facts)in s.evidence.original_image_facts(){
  let current=|f:&&Fact|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root;
  let rows=facts.iter().filter(current).collect::<Vec<_>>();let mut panels=BTreeMap::<String,BTreeSet<String>>::new();
  for f in &rows{if f.epistemic==Epistemic::Observed&&f.atom.predicate=="image_diagram_outline_candidate"{
    let a=&f.atom.arguments;if let(Some(panel),Some(node))=(a.first().and_then(Value::as_str),a.get(1).and_then(Value::as_str)){
       if panel.starts_with(root)&&node.starts_with(&format!("{panel}:diagram-node:")){panels.entry(panel.into()).or_default().insert(node.into());}
    }
  }}
  for(panel,nodes)in panels{
   let mut g=Graph{root:root.into(),panel,nodes,labels:BTreeMap::new(),directed:BTreeMap::new(),undirected:BTreeMap::new()};
   for f in &rows{if f.epistemic!=Epistemic::Hypothesis{continue;}let a=&f.atom.arguments;
    let(Some(left),Some(right))=(a.first().and_then(Value::as_str),a.get(1).and_then(Value::as_str))else{continue;};
    if !g.nodes.contains(left){continue;}
    match f.atom.predicate.as_str(){
     "image_diagram_node_label_hypothesis"=>{if !words(right).is_empty(){g.labels.entry(left.into()).or_default().insert(right.into());}},
     "image_diagram_directed_connector_hypothesis" if left!=right&&g.nodes.contains(right)=>{g.directed.insert((left.into(),right.into()),f.id.clone());},
     "image_diagram_undirected_connection_hypothesis" if left!=right&&g.nodes.contains(right)=>{g.undirected.insert((left.into(),right.into()),f.id.clone());g.undirected.insert((right.into(),left.into()),f.id.clone());},
     _=>{}
    }
   }out.push(g);
  }
 }out
}
fn display(g:&Graph,node:&str)->String{
 if let Some(labels)=g.labels.get(node){if labels.len()==1{return labels.iter().next().unwrap().clone();}}
 format!("node {}",node.rsplit(':').next().unwrap_or(node))
}
fn mentions(g:&Graph,q:&[String])->Option<Vec<(usize,String)>>{
 let mut names=BTreeMap::<Vec<String>,BTreeSet<String>>::new();
 for n in &g.nodes{names.entry(words(&format!("node {}",n.rsplit(':').next().unwrap_or(n)))).or_default().insert(n.clone());
  if let Some(labels)=g.labels.get(n){for label in labels{names.entry(words(label)).or_default().insert(n.clone());}}
 }
 let mut found=vec![];let mut i=0;
 while i<q.len(){let mut matching=names.iter().filter(|(tokens,_)|!tokens.is_empty()&&q[i..].starts_with(tokens)).collect::<Vec<_>>();
  matching.sort_by_key(|(t,_)|std::cmp::Reverse(t.len()));
  if let Some((tokens,nodes))=matching.first(){if nodes.len()!=1{return None;}found.push((i,nodes.iter().next().unwrap().clone()));i+=tokens.len();}else{i+=1;}
 }Some(found)
}
fn adjacency(nodes:&BTreeSet<String>,edges:&EdgeMap,reverse:bool)->BTreeMap<String,Vec<String>>{
 let mut out=nodes.iter().map(|n|(n.clone(),Vec::new())).collect::<BTreeMap<_,_>>();
 for((a,b),_)in edges{let(x,y)=if reverse{(b,a)}else{(a,b)};out.get_mut(x).unwrap().push(y.clone());}out
}
fn reach(adj:&BTreeMap<String,Vec<String>>,start:&str,removed:Option<&str>,c:&AtomicBool)->Result<BTreeMap<String,Option<String>>,String>{
 let mut prior=BTreeMap::new();if removed==Some(start){return Ok(prior);}let mut queue=std::collections::VecDeque::from([start.to_owned()]);prior.insert(start.into(),None);
 while let Some(x)=queue.pop_front(){if c.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: image diagram traversal".into());}
  for y in &adj[&x]{if removed==Some(y.as_str())||prior.contains_key(y){continue;}prior.insert(y.clone(),Some(x.clone()));queue.push_back(y.clone());}
 }Ok(prior)
}
fn path(prior:&BTreeMap<String,Option<String>>,to:&str)->Vec<String>{
 if !prior.contains_key(to){return vec![];}let mut out=vec![to.to_owned()];let mut x=to;
 while let Some(Some(y))=prior.get(x){out.push(y.clone());x=y;}out.reverse();out
}
fn witness(g:&Graph,nodes:&[String],edges:&EdgeMap,reverse:bool)->Value{
 let facts=nodes.windows(2).filter_map(|p|edges.get(&(if reverse{(p[1].clone(),p[0].clone())}else{(p[0].clone(),p[1].clone())}))).collect::<Vec<_>>();
 json!({"nodeIds":nodes,"labels":nodes.iter().map(|n|display(g,n)).collect::<Vec<_>>(),"connectorFactIds":facts,"conditionalOnVisualHypotheses":true})
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.evidence.is_empty()||!s.meaning.is_null(){return Ok(false);}
 let q=words(&s.text);let has=|word:&str|q.iter().any(|w|w==word);
 let operation=if has("upstream"){"ancestors"}else if has("downstream"){"descendants"}else if has("remove")||has("removed")||has("fails")||has("unavailable"){"removal"}else if has("path")||has("route")||has("reach")||has("reachable"){"path"}else if has("connected")||has("connections"){"component"}else{return Ok(false);};
 let mut candidates=graphs(s).into_iter().filter_map(|g|{let mentions=mentions(&g,&q)?;if mentions.is_empty(){None}else{Some((g,mentions))}}).collect::<Vec<_>>();
 if candidates.len()!=1{return Ok(false);}
 let(g,ms)=candidates.pop().unwrap();let need=(g.nodes.len()as u64).saturating_mul(512).saturating_add((g.directed.len()+g.undirected.len())as u64*256).saturating_add(1<<20);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if need>memory{return Ok(false);}
 let names=ms.into_iter().map(|(_,n)|n).collect::<Vec<_>>();if names.len()>2{return Ok(false);}
 let mut op=operation;if op=="path"&&names.len()==1{op=if has("from"){"descendants"}else if has("to"){"ancestors"}else{return Ok(false);};}
 if names.len()!=if op=="path"{2}else{1}{return Ok(false);}
 let start=&names[0];let use_undirected=op=="component";let reverse=op=="ancestors";
 let edges=if use_undirected{&g.undirected}else{&g.directed};let adj=adjacency(&g.nodes,edges,reverse);
 let prior=reach(&adj,start,None,c)?;let mut witnesses=vec![];let mut affected=vec![];
 let text=match op{
  "path"=>{let p=path(&prior,&names[1]);if p.is_empty(){format!("I could not establish a directed path from {} to {} in the visible arrow evidence.",display(&g,start),display(&g,&names[1]))}else{let labels=p.iter().map(|n|display(&g,n)).collect::<Vec<_>>();witnesses.push(witness(&g,&p,edges,false));format!("The detected arrows support this candidate path: {}.",labels.join(" → "))}},
  "removal"=>{
   // Explicit graph counterfactual: only reachability changes, not actual
   // business consequences, failures or implied dependency semantics.
   let incoming=adjacency(&g.nodes,&g.directed,true);
   let starts=g.nodes.iter().filter(|n|incoming[*n].is_empty()&&!adj[*n].is_empty()).collect::<Vec<_>>();let sinks=g.nodes.iter().filter(|n|adj[*n].is_empty()&&!incoming[*n].is_empty()).collect::<Vec<_>>();
   for a in starts{let before=reach(&adj,a,None,c)?;let after=reach(&adj,a,Some(start),c)?;
    for b in &sinks{if before.contains_key(*b)&&!after.contains_key(*b){let p=path(&before,b);witnesses.push(witness(&g,&p,edges,false));affected.push(json!({"source":display(&g,a),"sink":display(&g,b)}));}}
   }
   format!("If {} is removed from the detected arrow graph, {} observed source-to-sink path connections lose reachability in that graph. This is a structural hypothetical, not a prediction of actual system failure.",display(&g,start),affected.len())
  },
  _=>{for n in prior.keys().filter(|n|*n!=start){let p=path(&prior,n);witnesses.push(witness(&g,&p,edges,reverse));}
    let labels=prior.keys().filter(|n|*n!=start).map(|n|display(&g,n)).collect::<Vec<_>>();
    format!("In the detected diagram, {} has {} {} candidate nodes{}.",display(&g,start),labels.len(),if reverse{"upstream"}else if use_undirected{"connected"}else{"downstream"},if labels.is_empty(){String::new()}else{format!(": {}",labels.join(", "))})
  }
 };
 if crate::cognition::engineering::resident_bytes(&json!(witnesses))?.saturating_mul(3)>memory{return Ok(false);}
 let receipt=json!({"schema":"asterion.control.visual-topology-question/1","originalQuestion":s.text,"operation":op,"sourceRoot":g.root,"panel":g.panel,
   "nodeCount":g.nodes.len(),"directedConnectorCount":g.directed.len(),"undirectedConnectorCount":g.undirected.len()/2,
   "witnesses":witnesses,"lostReachabilityPairs":affected,"hypothetical":true,"visualSceneTruthEstablished":false,"externalEffectsAuthorized":false});
 s.meaning=json!({"act":"source-visual-topology-query","utteranceSource":s.source,"imageSource":g.root,"operation":op});
 s.answers=json!({"status":"visual-topology-hypothesis","visualTopology":receipt,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("{text} The labels and connector directions are image-derived hypotheses; the diagram alone does not establish real-world causation.")}));
 s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.original-diagram-topology-query",g.nodes.len()as u64,Some(true),Value::Null);Ok(true)
}
