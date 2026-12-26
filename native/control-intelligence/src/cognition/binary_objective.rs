//! Relevance-guided interpretation of actual static binary evidence. This
//! retains precise observed declarations, offsets and graph relationships.
//! Names or instruction signatures alone do not establish original purpose.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};

fn tokens(text:&str)->BTreeSet<String>{
 let mut split=String::new();let mut prev=false;
 for ch in text.chars(){if !ch.is_alphanumeric(){split.push(' ');prev=false;continue;}if prev&&ch.is_uppercase(){split.push(' ');}split.extend(ch.to_lowercase());prev=ch.is_lowercase();}
 split.split_whitespace().filter(|w|w.chars().count()>2).filter(|w|!["the","and","for","what","which","where","how","does","about","this","that","with","from","original","software","function","functions","artifact"].contains(w)).map(str::to_owned).collect()
}
#[derive(Clone)]
struct Node{id:String,label:String,kind:&'static str,source:Value,terms:BTreeSet<String>}
#[derive(Default)]
struct Graph{nodes:BTreeMap<String,Node>,edges:BTreeMap<String,BTreeSet<(String,String)>>}
impl Graph{
 fn node(&mut self,id:String,label:String,kind:&'static str,source:Value,extra:&str){
  if self.nodes.len()>=65536||id.len()>1024||label.len()>1024{return;}let mut ts=tokens(&label);ts.extend(tokens(extra));self.nodes.entry(id.clone()).or_insert(Node{id,label,kind,source,terms:ts});
 }
 fn connect(&mut self,a:&str,b:&str,relation:&str){
  if a==b||!self.nodes.contains_key(a)||!self.nodes.contains_key(b){return;}
  if self.edges.get(a).map_or(0,BTreeSet::len)<128{self.edges.entry(a.into()).or_default().insert((b.into(),relation.into()));}
  if self.edges.get(b).map_or(0,BTreeSet::len)<128{self.edges.entry(b.into()).or_default().insert((a.into(),format!("inverse-of-{relation}")));}
 }
}
fn graph(g:&mut Graph,report:&Value,parent:&str,root:&str,depth:usize){
 if depth>3{return;}
 let prefix=format!("{parent}/");
 let mut sections=Vec::<(u64,u64,String)>::new();
 for row in report["sections"].as_array().into_iter().flatten(){
  let Some(name)=row["name"].as_str()else{continue;};let id=format!("{prefix}section:{}",row["sourceOffset"]);
  g.node(id.clone(),name.into(),"section",json!({"artifactSha256":root,"sourceOffset":row["sourceOffset"],"virtualAddress":row["virtualAddress"],"fileBytes":row["fileBytes"]}),"");g.connect(parent,&id,"contains-section");
  if let (Some(at),Some(size))=(row["virtualAddress"].as_u64(),row["fileBytes"].as_u64()){if size>0{sections.push((at,size,id));}}
 }
 let mut functions=BTreeMap::<u64,BTreeSet<String>>::new();let mut flows=vec![];
 for row in report["sourceBoundControlTransferDecode"]["functionControlFlow"].as_array().into_iter().flatten(){
  let(Some(name),Some(address))=(row["symbol"].as_str(),row["originalFunctionAddress"].as_u64())else{continue;};
  let id=format!("{prefix}function:{address}:{name}");let flow=&row["sourceStructuralFlow"];let mut tags=vec![];
  if flow["observedScalarReads"].as_u64().unwrap_or(0)>0{tags.push("observed scalar memory read");}
  if flow["observedScalarWrites"].as_u64().unwrap_or(0)>0{tags.push("observed scalar memory write");}
  if flow["observedDirectCalls"].as_u64().unwrap_or(0)>0{tags.push("observed direct call");}
  if flow["observedBackwardBranches"].as_u64().unwrap_or(0)>0{tags.push("observed backward branch possible loop");}
  g.node(id.clone(),name.into(),"function",json!({"artifactSha256":root,"originalFunctionAddress":address,"sourceOffset":row["sourceOffset"],"declaredBytes":row["declaredBytes"],"observedScalarReads":flow["observedScalarReads"],"observedScalarWrites":flow["observedScalarWrites"],"observedBackwardBranches":flow["observedBackwardBranches"],"wordFingerprint":flow["originalInstructionWordSha256"]}),&tags.join(" "));
  functions.entry(address).or_default().insert(id.clone());g.connect(parent,&id,"contains-function");
  flows.push((id,row));
 }
 for(id,row)in flows{
  for transfer in row["observedControlTransferInstructions"].as_array().into_iter().flatten(){
   if transfer["kind"]!="direct-call"{continue;}if let Some(ids)=transfer["directTargetAddress"].as_u64().and_then(|at|functions.get(&at)){
    if ids.len()==1{g.connect(&id,ids.first().unwrap(),"observed-direct-call-target");}
   }
  }
  for evidence in row["sourceStructuralFlow"]["sourceLinkedEvidence"].as_array().into_iter().flatten(){
   let Some(at)=evidence["addressHypothesis"]["virtualAddress"].as_u64().or_else(||evidence["computedAddress"].as_u64())else{continue;};
   // Relocatable and overlapping ranges do not establish a unique target
   // section merely because their displayed addresses happen to match.
   let candidates=sections.iter().filter(|(begins,size,_)|at.checked_sub(*begins).is_some_and(|d|d<*size)).collect::<Vec<_>>();
   if candidates.len()==1&&report["fileType"].as_u64()!=Some(1){g.connect(&id,&candidates[0].2,"observed-pc-relative-reference-into-section");}
  }
 }
 for field in ["imports","exports","linkedLibraries"]{
  for name in report[field].as_array().into_iter().flatten().filter_map(Value::as_str){
   let id=format!("{prefix}{field}:{name}");g.node(id.clone(),name.into(),"linked-name",json!({"artifactSha256":root,"originalTable":field,"originalName":name}),field);g.connect(parent,&id,"declares-linked-name");
  }
 }
 let mut methods=BTreeMap::new();
 for row in report["methods"].as_array().into_iter().flatten(){
  let Some(i)=row["methodIndex"].as_u64()else{continue;};let label=format!("{} {}",row["owner"].as_str().unwrap_or(""),row["name"].as_str().unwrap_or(""));
  let id=format!("{prefix}method:{i}");g.node(id.clone(),label,"declared-method",json!({"artifactSha256":root,"methodIndex":i,"sourceOffset":row["sourceOffset"],"prototype":row["prototype"]}),"method reference");methods.insert(i,id.clone());g.connect(parent,&id,"declares-method-reference");
 }
 for e in report["staticInvokeReferences"].as_array().into_iter().flatten(){
  if let(Some(a),Some(b))=(e["callerMethod"].as_u64().and_then(|i|methods.get(&i)),e["referencedMethod"].as_u64().and_then(|i|methods.get(&i))){g.connect(a,b,"observed-static-invoke-reference");}
 }
 for row in report["elements"].as_array().into_iter().flatten(){
  let Some(tag)=row["tag"].as_str()else{continue;};let label=format!("{tag} {}",row["attributes"].as_array().into_iter().flatten().filter_map(|x|x["observedValue"].as_str()).take(8).collect::<Vec<_>>().join(" "));
  let id=format!("{prefix}manifest:{}",row["sourceOffset"]);g.node(id.clone(),label,"manifest-element",json!({"artifactSha256":root,"sourceOffset":row["sourceOffset"],"tag":tag}),"declared manifest");g.connect(parent,&id,"declares-manifest-element");
 }
 for row in report["boundedNestedAnalysis"].as_array().into_iter().flatten(){
  let(Some(name),Some(sha))=(row["name"].as_str(),row["originalEntrySha256"].as_str())else{continue;};let id=format!("{prefix}member:{name}");
  g.node(id.clone(),name.into(),"original-archive-member",json!({"containingArtifactSha256":root,"originalEntrySha256":sha}),"");g.connect(parent,&id,"contains-original-member");
  graph(g,&row["analysis"],&id,sha,depth+1);
 }
}
pub(super) fn evidence(report:&Value,root:&str,objective:&str)->Value{
 if objective.trim().is_empty(){return Value::Null;}
 let terms=tokens(objective);let mut g=Graph::default();g.node("artifact".into(),report["format"].as_str().unwrap_or("artifact").into(),"original-artifact",json!({"artifactSha256":root}),"");graph(&mut g,report,"artifact",root,0);
 let mut scores=BTreeMap::<String,(usize,Vec<String>,Vec<String>)>::new();let mut queue=VecDeque::new();
 for node in g.nodes.values(){
  let matched=node.terms.intersection(&terms).cloned().collect::<Vec<_>>();if matched.is_empty(){continue;}
  let score=matched.len()*32;scores.insert(node.id.clone(),(score,matched,vec![]));queue.push_back((node.id.clone(),score,0usize));
 }
 // Context propagates only along witnessed edges. General container
 // membership is not sufficient to make every sibling relevant.
 while let Some((id,score,depth))=queue.pop_front(){if depth>=2||score<8{continue;}
  if let Some(edges)=g.edges.get(&id){for(next,relation)in edges{
   if relation.contains("contains-")||relation.contains("declares-"){continue;}
   let n=score/3;if scores.get(next).is_some_and(|r|r.0>=n){continue;}
   let mut path=scores.get(&id).map(|r|r.2.clone()).unwrap_or_default();path.push(format!("{id} {relation} {next}"));
   scores.insert(next.clone(),(n,vec![],path));queue.push_back((next.clone(),n,depth+1));
  }}
 }
 let mut ranked=scores.into_iter().collect::<Vec<_>>();ranked.sort_by(|a,b|b.1.0.cmp(&a.1.0).then(a.0.cmp(&b.0)));
 let candidates=ranked.iter().take(24).filter_map(|(id,(score,matched,path))|g.nodes.get(id).map(|node|json!({"name":node.label,"kind":node.kind,"sourceEvidence":node.source,
  "matchedOriginalObjectiveTerms":matched,"conditionalRelationshipPath":path,"ordinalRelevance":score,"actualPurposeIndependentlyEstablished":false}))).collect::<Vec<_>>();
 let covered=ranked.iter().flat_map(|(_,(_,m,_))|m.iter().cloned()).collect::<BTreeSet<_>>();
 json!({"schema":"asterion.control.static-artifact-goal-evidence/1","originalObjective":objective,"originalArtifactSha256":root,"observedGraphNodes":g.nodes.len(),
  "rankedCandidates":candidates,"unrepresentedObjectiveTerms":terms.difference(&covered).collect::<Vec<_>>(),"actualOriginalSemanticsEstablished":false,
  "objectiveComplete":false,"externalEffectsAuthorized":false})
}
