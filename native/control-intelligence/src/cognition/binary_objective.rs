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
struct GraphBudget{remaining_work:u64,remaining_bytes:u64,deferred_nodes:u64,deferred_edges:u64,deferred_witnesses:u64}
#[derive(Default)]
struct Graph{nodes:BTreeMap<String,Node>,edges:BTreeMap<String,BTreeSet<(String,String)>>,witnesses:BTreeMap<(String,String,String),Vec<Value>>,resource:Option<GraphBudget>}
#[path="binary_goal_graph.rs"] mod binary_goal_graph;
pub(super) use binary_goal_graph::{evidence_with_grant,actual_effects};
pub(super) fn static_goal_grant()->Value{json!({"work":50000,"memoryBytes":64u64<<20})}
impl GraphBudget{fn reserve(&mut self,work:u64,bytes:u64)->bool{if work>self.remaining_work||bytes>self.remaining_bytes{return false;}self.remaining_work-=work;self.remaining_bytes-=bytes;true}}

impl Graph{
 fn node(&mut self,id:String,label:String,kind:&'static str,source:Value,extra:&str){
  if let Some(b)=&mut self.resource{if self.nodes.contains_key(&id){return;}let bytes=super::engineering::resident_bytes(&source).unwrap_or(u64::MAX).saturating_mul(2).saturating_add((id.len()+label.len()+extra.len()+192)as u64);if !b.reserve(1,bytes){b.deferred_nodes+=1;return;}}else if self.nodes.len()>=65536||id.len()>1024||label.len()>1024{return;}let mut ts=tokens(&label);ts.extend(tokens(extra));self.nodes.entry(id.clone()).or_insert(Node{id,label,kind,source,terms:ts});
 }
 fn connect(&mut self,a:&str,b:&str,relation:&str){
  if a==b||!self.nodes.contains_key(a)||!self.nodes.contains_key(b){return;}
  if let Some(budget)=&mut self.resource{
   if self.edges.get(a).is_some_and(|v|v.contains(&(b.into(),relation.into()))){return;}
   if !budget.reserve(1,(a.len()+b.len()+relation.len()+128)as u64*2){budget.deferred_edges+=1;return;}
   self.edges.entry(a.into()).or_default().insert((b.into(),relation.into()));
   self.edges.entry(b.into()).or_default().insert((a.into(),format!("inverse-of-{relation}")));
  }else{
   if self.edges.get(a).map_or(0,BTreeSet::len)<128{self.edges.entry(a.into()).or_default().insert((b.into(),relation.into()));}
   if self.edges.get(b).map_or(0,BTreeSet::len)<128{self.edges.entry(b.into()).or_default().insert((a.into(),format!("inverse-of-{relation}")));}
  }
 }
 fn witnessed(&mut self,a:&str,b:&str,relation:&str,source:&Value){
  self.connect(a,b,relation);
  if self.edges.get(a).is_some_and(|e|e.contains(&(b.into(),relation.into()))){let rows=self.witnesses.entry((a.into(),b.into(),relation.into())).or_default();if !rows.contains(source){if let Some(b)=&mut self.resource{let bytes=super::engineering::resident_bytes(source).unwrap_or(u64::MAX).saturating_mul(2);if b.reserve(1,bytes){rows.push(source.clone());}else{b.deferred_witnesses+=1;}}else if rows.len()<8{rows.push(source.clone());}}}
 }
}
fn graph(g:&mut Graph,report:&Value,parent:&str,root:&str,depth:usize){
 if g.resource.is_none()&&depth>3{return;}if let Some(b)=&mut g.resource{if !b.reserve(1,parent.len()as u64+64){b.deferred_nodes+=1;return;}}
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
  if flow["observedBackwardBranches"].as_u64().unwrap_or(0)>0{tags.push("observed backward branch possible loop");}let fixed=&flow["actualWholeFunctionAbstractFixedPoint"];if fixed["actualLocalFrameEventWitnesses"].as_u64().unwrap_or(0)>0{tags.push("actual local stack frame dataflow");}if fixed["state"]=="source-fixed-point-complete"{tags.push("merged conditional control flow and loop-stable source roles");}
  g.node(id.clone(),name.into(),"function",json!({"artifactSha256":root,"originalFunctionAddress":address,"sourceOffset":row["sourceOffset"],"declaredBytes":row["declaredBytes"],"observedScalarReads":flow["observedScalarReads"],"observedScalarWrites":flow["observedScalarWrites"],"observedBackwardBranches":flow["observedBackwardBranches"],"wordFingerprint":flow["originalInstructionWordSha256"],"actualWholeFunctionAbstractFixedPointState":fixed["state"],"actualLocalFrameEventWitnesses":fixed["actualLocalFrameEventWitnesses"],"actualReachableOriginalBlocksAnalyzed":fixed["actualReachableOriginalBlocksAnalyzed"],"conditionalObservedReturnRoleAgreement":fixed["conditionalObservedReturnRoleAgreement"]}),&tags.join(" "));
  functions.entry(address).or_default().insert(id.clone());g.connect(parent,&id,"contains-function");
  flows.push((id,row));
 }
 for(id,row)in flows{
  for transfer in row["observedControlTransferInstructions"].as_array().into_iter().flatten(){
   if transfer["kind"]!="direct-call"{continue;}if let Some(ids)=transfer["directTargetAddress"].as_u64().and_then(|at|functions.get(&at)){
    if ids.len()==1{g.witnessed(&id,ids.first().unwrap(),"observed-direct-call-target",transfer);}
   }
  }
  for evidence in row["sourceStructuralFlow"]["sourceLinkedEvidence"].as_array().into_iter().flatten(){
   let Some(at)=evidence["addressHypothesis"]["virtualAddress"].as_u64().or_else(||evidence["computedAddress"].as_u64())else{continue;};
   // Relocatable and overlapping ranges do not establish a unique target
   // section merely because their displayed addresses happen to match.
   let candidates=sections.iter().filter(|(begins,size,_)|at.checked_sub(*begins).is_some_and(|d|d<*size)).collect::<Vec<_>>();
   if candidates.len()==1&&report["fileType"].as_u64()!=Some(1){g.witnessed(&id,&candidates[0].2,"observed-pc-relative-reference-into-section",evidence);}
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
  if let(Some(a),Some(b))=(e["callerMethod"].as_u64().and_then(|i|methods.get(&i)),e["referencedMethod"].as_u64().and_then(|i|methods.get(&i))){g.witnessed(a,b,"observed-static-invoke-reference",e);}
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
/// Directed static source relationships, never runtime path or action
/// authority. Binary symbols, source offsets, nesting and source-observed
/// call/invoke references enter the SAME native scoped meaning graph used
/// for source documents and multimodal reasoning. The path computation uses
/// actual directed witnessed edges; lexical terms only select candidate
/// original source entities, not edges or causal semantics.
fn shared_binary_meaning(g:&Graph,root:&str,objective:&str,ranked:&[(String,(usize,Vec<String>,Vec<String>))])->Result<Value,String>{
 use super::semantic::{Atom,meaning_graph::{MeaningGraph,SourcePin,Modality,ContextScope,ScopeMode,Qualification}};
 let mut selected=ranked.iter().take(24).map(|(id,_)|id.clone()).collect::<BTreeSet<_>>();
 let anchors=ranked.iter().filter(|(_,r)|!r.1.is_empty()).filter(|(id,_)|g.nodes.get(id).is_some_and(|n|matches!(n.kind,"function"|"declared-method"))).take(6).map(|(id,_)|id.clone()).collect::<Vec<_>>();
 let mut paths=Vec::new();let mut expanded=0usize;let mut exhausted=false;
 for from in &anchors{for to in &anchors{if from==to||expanded>=4096{continue;}let mut work=VecDeque::from([(from.clone(),Vec::<(String,String,String)>::new())]);let mut seen=BTreeSet::from([from.clone()]);
  while let Some((id,path))=work.pop_front(){expanded+=1;if expanded>4096{exhausted=true;break;}if id==*to&&!path.is_empty(){for(a,b,_)in &path{selected.insert(a.clone());selected.insert(b.clone());}
    let steps=path.iter().map(|(a,b,r)|json!({"actualOriginalFrom":g.nodes.get(a).map(|n|json!({"entityId":n.id,"label":n.label,"sourceEvidence":n.source})),"actualOriginalTo":g.nodes.get(b).map(|n|json!({"entityId":n.id,"label":n.label,"sourceEvidence":n.source})),"actualSourceRelation":r,"actualOriginalTransferWitnesses":g.witnesses.get(&(a.clone(),b.clone(),r.clone())).cloned().unwrap_or_default()})).collect::<Vec<_>>();
    paths.push(json!({"interpretation":"static-source-call-or-invoke-reachability","sourceFrom":from,"sourceTo":to,"actualDirectedSteps":steps,"dynamicInvocationEstablished":false,"actualProgramExecutionEstablished":false}));break;
  }
  if path.len()>=12{exhausted=true;continue;}for(next,relation)in g.edges.get(&id).into_iter().flatten(){if !matches!(relation.as_str(),"observed-direct-call-target"|"observed-static-invoke-reference")||!seen.insert(next.clone()){continue;}
    let mut next_path=path.clone();next_path.push((id.clone(),next.clone(),relation.clone()));work.push_back((next.clone(),next_path));}
  }
 }}
 let mut graph=MeaningGraph::default();let mut pin_by_sha=BTreeMap::<String,String>::new();let mut expression_ids=Vec::new();let scope=ContextScope{mode:ScopeMode::SourceAttributed,identity:format!("binary-source:{}",asterion_store::persistence::hash(format!("{root}:{objective}").as_bytes())),original_source:Some(format!("artifact-sha256:{root}")),project_identity:None,language:None,time:None,binding_scope:None};
 let mut ensure_pin=|graph:&mut MeaningGraph,sha:&str|->Result<String,String>{if let Some(pin)=pin_by_sha.get(sha){return Ok(pin.clone());}let pin=graph.add_source(SourcePin{root:format!("artifact-sha256:{sha}"),modality:Modality::StructuredWork,sha256:Some(sha.into()),sha256_kind:Some("exact-original-artifact-bytes".into()),scope_digest:Some(root.into()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:None})?;pin_by_sha.insert(sha.into(),pin.clone());Ok(pin)};
 let root_pin=ensure_pin(&mut graph,root)?;
 selected.insert("artifact".into());
 // Bounded source graph projection; all graph omission is explicit, never
 // interpreted as proof of absence of a relationship.
 if selected.len()>64{exhausted=true;}
 let selected=selected.into_iter().take(64).collect::<BTreeSet<_>>();
 for id in &selected{let Some(node)=g.nodes.get(id)else{continue;};let sha=node.source["artifactSha256"].as_str().filter(|s|s.len()==64).unwrap_or(root);let pin=ensure_pin(&mut graph,sha)?;
  let kind=Atom{predicate:"binary-source:original-role".into(),arguments:vec![json!(node.id),json!(node.kind),json!(node.label)],negative:false};expression_ids.push(graph.add_atom(&scope,&kind,&pin,Qualification::SourceAttributed)?);
 }
 let mut edge_count=0usize;for id in &selected{for(next,relation)in g.edges.get(id).into_iter().flatten(){if !selected.contains(next)||relation.starts_with("inverse-of-"){continue;}if edge_count>=96{exhausted=true;break;}let source=g.nodes[id].source["artifactSha256"].as_str().filter(|s|s.len()==64).unwrap_or(root);let p=ensure_pin(&mut graph,source)?;let atom=Atom{predicate:format!("binary-source:{relation}"),arguments:vec![json!(id),json!(next)],negative:false};expression_ids.push(graph.add_atom(&scope,&atom,&p,Qualification::SourceAttributed)?);edge_count+=1;}}
 if !expression_ids.is_empty(){let _=graph.add_conjunction(&scope,expression_ids.clone(),Qualification::SourceAttributed,&root_pin)?;}graph.validate()?;
 Ok(json!({"actualSourceQualifiedMeaningGraph":graph,"actualOriginalSourceRoleExpressions":expression_ids,"actualDirectedStaticSourcePathProofs":paths,"actualSourceGraphSearchExpansion":expanded,"sourceGraphProjectionBounded":exhausted,"sourceCoverageComplete":false,"actualProgramExecutionEstablished":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false}))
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
 let unified=shared_binary_meaning(&g,root,objective,&ranked).unwrap_or_else(|e|json!({"state":"source-semantic-projection-unresolved","actualBlocker":e,"externalEffectsAuthorized":false}));
 json!({"schema":"asterion.control.static-artifact-goal-evidence/1","originalObjective":objective,"originalArtifactSha256":root,"observedGraphNodes":g.nodes.len(),
  "rankedCandidates":candidates,"sharedSourceQualifiedBinaryMeaning":unified,"unrepresentedObjectiveTerms":terms.difference(&covered).collect::<Vec<_>>(),"actualOriginalSemanticsEstablished":false,
  "objectiveComplete":false,"externalEffectsAuthorized":false})
}
