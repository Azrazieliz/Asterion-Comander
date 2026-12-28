//! Coordinate-qualified multimodal relation algebra and conversational reference
//! revision. A source view gives geometric/temporal evidence, not physical
//! identity. A diagram arrow gives a conditional path, never executed cause.
use super::*;
use std::collections::VecDeque;
const KEY:&str="sourceVisualRelationConversation";
const SCHEMA:&str="asterion.control.source-visual-relation-conversation/1";
fn words(s:&str)->Vec<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect()}
fn normalized(s:&str)->String{words(s).join(" ")}
fn has(q:&[String],p:&str)->bool{let v=words(p);!v.is_empty()&&q.windows(v.len()).any(|x|x==v.as_slice())}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: visual relation reasoning".into())}else{Ok(())}}
fn pin(v:&Value)->Option<String>{let mut r=v.clone();r.as_object_mut()?.remove("digest");digest("control.source-visual-relation-conversation",&r).ok()}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["digest"].as_str()==pin(v).as_deref()&&v["worldTruthEstablished"]==false&&v["externalEffectsAuthorized"]==false}
fn scope(v:&Value)->bool{v["sourceRoot"].as_str().is_some_and(|p|!p.is_empty()&&p.len()<=512)}
fn label_kind(v:&Value)->&str{v["kind"].as_str().unwrap_or("conditional")}
fn original_label(v:&Value)->bool{let k=label_kind(v);k.starts_with("exact-original-")||k=="original-document-text-geometry"||k=="observed-candidate-receipt"}
#[derive(Clone,Debug)]struct Node{id:String,root:String,kind:String,labels:Vec<Value>,measures:Vec<Value>,witnesses:Value}
impl Node{fn from(v:&Value)->Option<Self>{Some(Self{id:v["id"].as_str()?.into(),root:v["source"].as_str()?.into(),kind:v["kind"].as_str().unwrap_or("source-node").into(),labels:v["labels"].as_array().cloned().unwrap_or_default(),measures:v["measurements"].as_array().cloned().unwrap_or_default(),witnesses:v["witnesses"].clone()})}fn name(&self)->String{self.labels.iter().filter(|l|l["value"].as_str().is_some_and(|v|!v.trim().is_empty()&&!v.contains('�'))).max_by_key(|l|u64::from(original_label(l))*100+u64::from(l["value"].as_str().is_some_and(|v|v.len()<=100))*20).and_then(|v|v["value"].as_str()).unwrap_or(&self.kind).chars().take(180).collect()}fn value(&self)->Value{json!({"id":self.id,"source":self.root,"kind":self.kind,"labels":self.labels,"measurements":self.measures,"witnesses":self.witnesses})}}
fn node_graph(receipt:&Value)->BTreeMap<String,Node>{let mut out=BTreeMap::new();for row in receipt["candidateVisualGoalGroundings"].as_array().into_iter().flatten(){if let Some(n)=Node::from(&row["sourceNode"]){out.insert(n.id.clone(),n);}}for row in receipt["conditionalSourceEvidencePaths"].as_array().into_iter().flatten(){if let Some(n)=Node::from(&row["connectedSourceNode"]){out.entry(n.id.clone()).or_insert(n);}}out}
#[derive(Clone,Debug)]struct Edge{a:String,b:String,op:&'static str,space:String,root:String,witness:Value}
fn valid_hash(v:&Value)->bool{v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()))}
fn box4(v:&Value)->Option<[f64;4]>{let b: [f64;4]=serde_json::from_value(v.clone()).ok()?;if b.iter().any(|x|!x.is_finite()||*x<0.||*x>1.)||b[0]>=b[2]||b[1]>=b[3]{None}else{Some(b)}}
fn add_edge(out:&mut Vec<Edge>,a:&Node,b:&Node,op:&'static str,space:&str,w1:&Value,w2:&Value,quantity:Value){out.push(Edge{a:a.id.clone(),b:b.id.clone(),op,space:space.into(),root:if space.starts_with("host-decoded-raster:"){space.into()}else{a.root.clone()},witness:json!({"firstOriginalSourceRoot":a.root,"secondOriginalSourceRoot":b.root,"firstActualSourceMeasurement":w1,"secondActualSourceMeasurement":w2,"actualRelationQuantity":quantity,"projectedOrSourceClockRelationNotPhysicalWorld":true})});}
struct RelationBudget{work:u64,memory:u64,used:u64,deferred:bool}
impl RelationBudget{
 fn charge(&mut self,work:u64,bytes:u64)->bool{if work>self.work||self.used.saturating_add(bytes)>self.memory{self.deferred=true;return false;}self.work-=work;self.used+=bytes;true}
}
fn relations(nodes:&BTreeMap<String,Node>,anchors:&BTreeSet<String>,budget:&mut RelationBudget,c:&AtomicBool)->Result<Vec<Edge>,String>{
 let all=nodes.values().filter(|n|!n.measures.is_empty()).collect::<Vec<_>>();let mut out=vec![];
 'pairs:for(i,a)in all.iter().enumerate(){check(c)?;for b in all.iter().skip(i+1){
  if !anchors.contains(&a.id)&&!anchors.contains(&b.id){continue;}
  for x in &a.measures{for y in &b.measures{
   if !budget.charge(1,0){break 'pairs;}let old=out.len();if x["kind"]!=y["kind"]{continue;}let wx=x["sourceWitnessFactId"].as_str().unwrap_or_default();let wy=y["sourceWitnessFactId"].as_str().unwrap_or_default();if wx.is_empty()||wy.is_empty(){continue;}
 let common_decoded=x["exactHostDecodedRasterCoordinateIdentity"].as_str().is_some_and(|v|!v.is_empty())&&x["exactHostDecodedRasterCoordinateIdentity"]==y["exactHostDecodedRasterCoordinateIdentity"]&&valid_hash(&x["actualCommonDecodedRasterRawSha256"])&&x["actualCommonDecodedRasterRawSha256"]==y["actualCommonDecodedRasterRawSha256"];
 if x["kind"]=="source-relative-image-region-box"&&(common_decoded||a.root==b.root&&valid_hash(&x["actualOriginalRasterSha256"])&&x["actualOriginalRasterSha256"]==y["actualOriginalRasterSha256"]&&x["sourceCoordinateSpace"].is_string()&&x["sourceCoordinateSpace"]==y["sourceCoordinateSpace"]){let(Some(u),Some(v))=(box4(&x["normalizedBounds"]),box4(&y["normalizedBounds"]))else{continue;};let space=if common_decoded{format!("host-decoded-raster:{}:{}",x["actualCommonDecodedRasterRawSha256"].as_str().unwrap(),x["exactHostDecodedRasterCoordinateIdentity"].as_str().unwrap())}else{format!("raster:{}:{}",x["actualOriginalRasterSha256"].as_str().unwrap(),x["sourceCoordinateSpace"].as_str().unwrap())};let mut put=|a:&Node,b:&Node,op,w1:&Value,w2:&Value,q:Value|add_edge(&mut out,a,b,op,&space,w1,w2,q);
 if u[2]<v[0]{put(a,b,"left",x,y,json!(v[0]-u[2]));}else if v[2]<u[0]{put(b,a,"left",y,x,json!(u[0]-v[2]));}if u[3]<v[1]{put(a,b,"above",x,y,json!(v[1]-u[3]));}else if v[3]<u[1]{put(b,a,"above",y,x,json!(u[1]-v[3]));}
 let overlap=(u[2].min(v[2])-u[0].max(v[0])).max(0.)*(u[3].min(v[3])-u[1].max(v[1])).max(0.);if overlap>0.{put(a,b,"overlaps",x,y,json!(overlap));put(b,a,"overlaps",y,x,json!(overlap));}else if u[2]<v[0]||v[2]<u[0]||u[3]<v[1]||v[3]<u[1]{put(a,b,"disjoint",x,y,json!(overlap));put(b,a,"disjoint",y,x,json!(overlap));}
 let inside=|a:[f64;4],b:[f64;4]|a[0]>b[0]&&a[1]>b[1]&&a[2]<b[2]&&a[3]<b[3];if inside(u,v){put(a,b,"inside",x,y,json!(overlap));}else if inside(v,u){put(b,a,"inside",y,x,json!(overlap));}
 let au=(u[2]-u[0])*(u[3]-u[1]);let av=(v[2]-v[0])*(v[3]-v[1]);if au>av*1.03{put(a,b,"larger-projected-box",x,y,json!(au/av));}else if av>au*1.03{put(b,a,"larger-projected-box",y,x,json!(av/au));}
 }else if a.root==b.root&&x["kind"]=="source-presentation-time-interval-us"&&valid_hash(&x["sourceTimelineReceiptSha256"])&&x["sourceTimelineReceiptSha256"]==y["sourceTimelineReceiptSha256"]{let(Some(a0),Some(a1),Some(b0),Some(b1),Some(ag),Some(bg))=(x["sourceStartUs"].as_i64(),x["sourceEndUs"].as_i64(),y["sourceStartUs"].as_i64(),y["sourceEndUs"].as_i64(),x["sourceTimingGuardUs"].as_u64(),y["sourceTimingGuardUs"].as_u64())else{continue;};let(ag,bg)=(ag.min(i64::MAX as u64)as i64,bg.min(i64::MAX as u64)as i64);if a0>=a1||b0>=b1{continue;}let space=format!("clock:{}",x["sourceTimelineReceiptSha256"].as_str().unwrap());if a1.saturating_add(ag)<b0.saturating_sub(bg){add_edge(&mut out,a,b,"before",&space,x,y,json!(b0.saturating_sub(bg).saturating_sub(a1.saturating_add(ag))));}else if b1.saturating_add(bg)<a0.saturating_sub(ag){add_edge(&mut out,b,a,"before",&space,y,x,json!(a0.saturating_sub(ag).saturating_sub(b1.saturating_add(bg))));}
 if a0.saturating_sub(ag)>b0.saturating_add(bg)&&a1.saturating_add(ag)<b1.saturating_sub(bg){add_edge(&mut out,a,b,"during",&space,x,y,json!("guard-separated-containment"));}else if b0.saturating_sub(bg)>a0.saturating_add(ag)&&b1.saturating_add(bg)<a1.saturating_sub(ag){add_edge(&mut out,b,a,"during",&space,y,x,json!("guard-separated-containment"));}
 }else if a.root==b.root&&x["kind"]=="source-supported-temporal-interval"&&x["sourceTemporalCoordinateSpace"].is_string()&&x["sourceTemporalCoordinateSpace"]==y["sourceTemporalCoordinateSpace"]{let(Some(a0),Some(a1),Some(b0),Some(b1))=(x["firstOrdinal"].as_u64(),x["lastOrdinal"].as_u64(),y["firstOrdinal"].as_u64(),y["lastOrdinal"].as_u64())else{continue;};if a0>=a1||b0>=b1{continue;}let space=format!("ordinal:{}",x["sourceTemporalCoordinateSpace"].as_str().unwrap());if a1<b0{add_edge(&mut out,a,b,"before",&space,x,y,json!(b0-a1));}else if b1<a0{add_edge(&mut out,b,a,"before",&space,y,x,json!(a0-b1));}if a0>b0&&a1<b1{add_edge(&mut out,a,b,"during",&space,x,y,json!("strict-source-ordinal-containment"));}else if b0>a0&&b1<a1{add_edge(&mut out,b,a,"during",&space,y,x,json!("strict-source-ordinal-containment"));}}
 if out.len()>old{
  let mut bytes=0u64;for e in &out[old..]{bytes=bytes.saturating_add(super::super::workspace::serialized_extent(&e.witness)?.saturating_mul(4).saturating_add(256));}
  if !budget.charge(0,bytes){out.truncate(old);break 'pairs;}
 }}}}}
 out.sort_by(|a,b|(&a.a,&a.b,a.op,&a.space).cmp(&(&b.a,&b.b,b.op,&b.space)));out.dedup_by(|a,b|a.a==b.a&&a.b==b.b&&a.op==b.op&&a.space==b.space);Ok(out)}
#[derive(Clone,Copy)]struct RelationRequest{op:&'static str,reverse:bool,first:usize,last:usize}
#[derive(Clone,Copy)]struct RelationScope{first:(usize,usize),second:(usize,usize),counterpart:bool}
fn relation_requests(q:&[String])->Vec<RelationRequest>{
 let patterns=[("to the left of","left",false),("left of","left",false),("to the right of","left",true),("right of","left",true),("above","above",false),("below","above",true),("beneath","above",true),("before","before",false),("after","before",true),("earlier than","before",false),("later than","before",true),("inside","inside",false),("within","inside",false),("contains","inside",true),("during","during",false),("overlap","overlaps",false),("overlaps","overlaps",false),("disjoint","disjoint",false),("larger","larger-projected-box",false),("smaller","larger-projected-box",true),("connected to","diagram-path",false),("connected","diagram-path",false),("connects","diagram-path",false),("connection","diagram-path",false),("path","diagram-path",false),("leads to","diagram-path",false),("flow from","diagram-path",false),("flows from","diagram-path",false),("flow into","diagram-path",false),("flows into","diagram-path",false),("flow toward","diagram-path",false),("flows toward","diagram-path",false)];
 let mut all=Vec::new();
 for (phrase,op,reverse)in patterns{let phrase=words(phrase);for i in 0..q.len(){if q.get(i..i+phrase.len())==Some(phrase.as_slice()){all.push(RelationRequest{op,reverse,first:i,last:i+phrase.len()});}}}
 all.sort_by_key(|r|(r.first,std::cmp::Reverse(r.last-r.first)));let mut out=Vec::<RelationRequest>::new();
 for r in all{if out.last().is_some_and(|p|r.first<p.last){continue;}out.push(r);}
 out
}
/// Bind the requested grammatical relation to the actual question span
/// *before* opening a potentially expensive perception graph. A general
/// explanation which mentions flow, relations, time or projected extents is
/// not itself an isolated binary coordinate question.
fn direct_relation_scope(s:&Interaction,q:&[String],r:&RelationRequest)->Option<RelationScope>{
 if q.is_empty(){return None;}
 let objective=&s.objective_analysis["sourceObligationContract"];
 if objective["schema"]=="asterion.control.original-objective-obligation-graph/1"&&objective["originalObjective"]==s.text{
  let clauses=control_language_structure::discourse::requested_content_clauses(objective);
  let distinct=clauses.iter().filter(|v|v["negativeDirectiveSignal"]!=true).filter_map(|v|v["clauseId"].as_u64()).collect::<BTreeSet<_>>();
  if distinct.len()>1{return None;}
 }
 // Several independently expressed sentence objectives belong to the common
 // goal/discourse route, not a specialist's first matching word.
 if s.text.matches(['?','？',';']).count()>1{return None;}
 let directly_questioned=q.iter().take(3).any(|w|matches!(w.as_str(),"is"|"are"|"was"|"were"|"does"|"do"|"did"|"can"|"could"|"which"|"what"|"who"|"whether"));
 let broad=q.iter().take(3).any(|w|matches!(w.as_str(),"describe"|"explain"|"analyze"|"analyse"|"interpret"|"summarize"|"overview"));
 let counterpart=q.iter().take(3).any(|w|matches!(w.as_str(),"what"|"which"|"who"));
 let seek=|needle:&str,start:usize|q.iter().enumerate().skip(start).find_map(|(i,w)|(w==needle).then_some(i));
 let begin=r.first;let end=r.last;
 // Explicit object-role markers give exact non-overlapping endpoint
 // windows. They are never inferred from two repeats of a noun elsewhere.
 let from=seek("from",begin).filter(|i|*i<=end+1);
 if let Some(from)=from{
  if let Some(to)=seek("to",from+1){if from+1<to&&to+1<q.len(){return Some(RelationScope{first:(from+1,to),second:(to+1,q.len()),counterpart:false});}}
 }
 if let Some(between)=seek("between",begin).filter(|i|*i<=end+2){
  if let Some(and)=seek("and",between+1){if between+1<and&&and+1<q.len(){return Some(RelationScope{first:(between+1,and),second:(and+1,q.len()),counterpart:false});}}
 }
 if !directly_questioned||broad{return None;}
 if begin==0||end>=q.len(){return None;}
 Some(RelationScope{first:(0,begin),second:(end,q.len()),counterpart})
}
fn in_span(r:&Value,span:(usize,usize))->bool{
 r["originalQuestionTokenSpan"][0].as_u64().zip(r["originalQuestionTokenSpan"][1].as_u64()).is_some_and(|(a,b)|a as usize>=span.0&&b as usize<=span.1)
}
fn scoped_anchor(refs:&[Value],span:(usize,usize))->Option<Value>{
 let rows=refs.iter().filter(|r|in_span(r,span)).collect::<Vec<_>>();
 // Where several unrelated source mentions occur in the same grammatical
 // role, the specialist has not established which one is the endpoint.
 // A single actual maximal source label is sufficient; otherwise defer.
 if rows.len()!=1{return None;}Some(rows[0].clone())
}
fn labels(q:&[String],nodes:&BTreeMap<String,Node>)->Vec<Value>{let mut map=BTreeMap::<(usize,usize,String),Vec<Value>>::new();for n in nodes.values(){for l in &n.labels{let Some(label)=l["value"].as_str()else{continue;};let t=words(label);if t.is_empty(){continue;}for start in (0..q.len()).filter(|i|q.get(*i..).is_some_and(|x|x.starts_with(&t))){map.entry((start,start+t.len(),normalized(label))).or_default().push(json!({"nodeId":n.id,"sourceRoot":n.root,"sourceKind":n.kind,"originalLabel":l,"originalSourceLabel":original_label(l),"sourceMeasurements":n.measures}));}}}
 let mut candidates=map.into_iter().map(|((a,b,label),mut rows)|{rows.sort_by_key(|v|std::cmp::Reverse(v["originalSourceLabel"]==true));rows.dedup_by(|a,b|a["nodeId"]==b["nodeId"]);(a,b,label,rows)}).collect::<Vec<_>>();candidates.sort_by_key(|(a,b,_,_)|(*a,std::cmp::Reverse(*b-*a)));let mut out=vec![];let mut pos=0;for(a,b,label,rows)in candidates{if a<pos{continue;}pos=b;out.push(json!({"label":label,"originalQuestionTokenSpan":[a,b],"candidateNodes":rows,"ownerSelectedNode":Value::Null,"referenceTruthEstablished":false}));}out}
fn node_qualifier(q:&[String],node:&Value)->bool{let root=node["sourceRoot"].as_str().unwrap_or_default();let kind=node["sourceKind"].as_str().unwrap_or_default();let id=node["nodeId"].as_str().unwrap_or_default();let page=q.windows(2).find_map(|x| (x[0]=="page").then(||x[1].parse::<u64>().ok()).flatten());if let Some(n)=page{if !id.contains(&format!(":page:{n}:"))&&!id.ends_with(&format!(":page:{n}"))&&!kind.contains(&format!("page {n}")){return false;}}
 let modality=if has(q,"video")||has(q,"recording")||has(q,"clip"){Some("recording")}else if has(q,"document")||has(q,"diagram")||has(q,"page"){Some("document")}else if has(q,"image")||has(q,"photo"){Some("image")}else{None};if let Some(m)=modality{if !root.contains(m)&&!(m=="recording"&&(root.contains("video")||root.contains("scene-continuity")))&&!(m=="image"&&root.contains("visual")){return false;}}true}
fn corrections(s:&Interaction,q:&[String],prior:&Value,refs:&mut [Value])->Vec<Value>{let correction=has(q,"i meant")||has(q,"i mean")||has(q,"not that")||has(q,"instead")||has(q,"rather than")||has(q,"the second one")||has(q,"the first one")||has(q,"not the first")||has(q,"not the second");if !correction||!valid(prior){return vec![];}let ambiguous_count=refs.iter().filter(|v|v["candidateNodes"].as_array().is_some_and(|a|a.len()>1)).count();let mut selections=vec![];for r in refs{if ambiguous_count>1&&!r["label"].as_str().is_some_and(|label|has(q,label)){continue;}let Some(rows)=r["candidateNodes"].as_array()else{continue};if rows.len()<2{continue;}let all=rows.iter().filter(|v|node_qualifier(q,v)).collect::<Vec<_>>();let ordinal=if has(q,"the first one")||has(q,"not the second"){Some(0)}else if has(q,"the second one")||has(q,"not the first"){Some(1)}else{None};let chosen=if let Some(i)=ordinal{if rows.len()==2{rows.get(i)}else{None}}else if all.len()==1{Some(all[0])}else{None};if let Some(n)=chosen{let id=n["nodeId"].clone();selections.push(json!({"referenceLabel":r["label"],"priorCandidateMapping":r["candidateNodes"],"selectedSourceNodeId":id,"selectedSourceRoot":n["sourceRoot"],"ownerCorrectionSource":s.source,"exactOwnerCorrection":s.text,"priorQuestionDigest":prior["digest"],"selectionOnlyNotObservedIdentity":true,"externalEffectsAuthorized":false}));r["ownerSelectedNode"]=id;}}
 selections}
fn chosen_ids(r:&Value)->Vec<String>{if let Some(id)=r["ownerSelectedNode"].as_str(){return vec![id.to_owned()];}r["candidateNodes"].as_array().into_iter().flatten().filter_map(|v|v["nodeId"].as_str().map(str::to_owned)).collect()}
fn transitive(op:&str)->bool{matches!(op,"left"|"above"|"before"|"inside"|"during"|"larger-projected-box")}
fn proof_path(edges:&[Edge],a:&str,b:&str,op:&str,budget:&mut RelationBudget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut proofs=Vec::new();let mut by_from=BTreeMap::<(&str,&str,&str),Vec<usize>>::new();let mut spaces=BTreeSet::new();
 for(i,e)in edges.iter().enumerate().filter(|(_,e)|e.op==op){
  if !budget.charge(1,0){return Ok(proofs);}
  by_from.entry((e.a.as_str(),e.root.as_str(),e.space.as_str())).or_default().push(i);
  if e.a==a{spaces.insert((e.root.as_str(),e.space.as_str()));}
 }
 for(root,space)in spaces{
  check(c)?;let mut queue=VecDeque::from([a.to_owned()]);let mut seen=BTreeSet::from([a.to_owned()]);let mut parents=BTreeMap::<String,usize>::new();
  while let Some(id)=queue.pop_front(){
   if !budget.charge(1,0){return Ok(proofs);}
   if id==b&&id!=a{
    let mut path=Vec::new();let mut cursor=id.as_str();
    while cursor!=a{let i=*parents.get(cursor).ok_or("E_INTEGRITY: original coordinate proof predecessor")?;path.push(i);cursor=edges[i].a.as_str();}
    path.reverse();let receipt=json!({"sourceRoot":root,"sharedActualCoordinateOrClock":space,"requestedRelation":op,"edgeWitnessChain":path.iter().map(|i|{let e=&edges[*i];json!({"from":e.a,"to":e.b,"relation":e.op,"actualSourceMeasurementWitness":e.witness})}).collect::<Vec<_>>(),"relationComposedByStrictCoordinateTransitivity":path.len()>1,"physicalIdentityOrCauseEstablished":false});
    if !budget.charge(0,super::super::workspace::serialized_extent(&receipt)?.saturating_mul(4)){return Ok(proofs);}proofs.push(receipt);break;
   }
   if !transitive(op)&&id!=a{continue;}
   for &i in by_from.get(&(id.as_str(),root,space)).into_iter().flatten(){
    if !budget.charge(1,0){return Ok(proofs);}
    let next=&edges[i].b;if seen.insert(next.clone()){parents.insert(next.clone(),i);queue.push_back(next.clone());}
   }
   if (parents.len() as u64).saturating_mul(256)>budget.memory.saturating_sub(budget.used){budget.deferred=true;return Ok(proofs);}
  }
 }
 Ok(proofs)
}
struct DiagramGraph{links:Vec<(String,String,bool,Value)>,adj:BTreeMap<String,Vec<(usize,bool)>>}
fn diagram_graph(receipt:&Value,nodes:&BTreeMap<String,Node>,budget:&mut RelationBudget,c:&AtomicBool)->Result<DiagramGraph,String>{
 let mut links=BTreeMap::<(String,String,String),Value>::new();
 'sources:for p in receipt["conditionalSourceEvidencePaths"].as_array().into_iter().flatten(){
  for l in p["sourceWitnessLinks"].as_array().into_iter().flatten(){
   check(c)?;if !budget.charge(1,0){break 'sources;}
   let(Some(x),Some(y),Some(rel))=(l["from"].as_str(),l["to"].as_str(),l["relation"].as_str())else{continue;};
   let directed=rel=="observed_arrow_shape_connection_hypothesis_not_causality";
   if !directed&&rel!="source_stroke_path_direction_unresolved"{continue;}
   let(Some(n),Some(m))=(nodes.get(x),nodes.get(y))else{continue;};
   if n.root!=m.root||l["witnesses"].as_array().is_none_or(|v|v.is_empty()){continue;}
   let key=(x.into(),y.into(),rel.into());if links.contains_key(&key){continue;}
   if !budget.charge(0,super::super::workspace::serialized_extent(l)?.saturating_mul(4).saturating_add(128)){break 'sources;}
   links.insert(key,l.clone());
  }
 }
 let mut graph=DiagramGraph{links:Vec::new(),adj:BTreeMap::new()};
 for ((a,b,relation),witness)in links{
  let directed=relation=="observed_arrow_shape_connection_hypothesis_not_causality";let i=graph.links.len();
  graph.adj.entry(a.clone()).or_default().push((i,false));if !directed{graph.adj.entry(b.clone()).or_default().push((i,true));}
  graph.links.push((a,b,directed,witness));
 }
 Ok(graph)
}
fn diagram_path(graph:&DiagramGraph,nodes:&BTreeMap<String,Node>,a:&str,b:&str,budget:&mut RelationBudget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let start=(a.to_owned(),true);let mut queue=VecDeque::from([start.clone()]);let mut visited=BTreeSet::from([start.clone()]);
 let mut parents=BTreeMap::<(String,bool),((String,bool),usize)>::new();let mut proofs=Vec::new();
 while let Some(key)=queue.pop_front(){
  check(c)?;if !budget.charge(1,0){return Ok(proofs);}
  if key.0==b&&key!=start{
   let mut path=Vec::new();let mut cursor=key.clone();while cursor!=start{let Some((prev,i))=parents.get(&cursor)else{return Err("E_INTEGRITY: original stroke proof predecessor".into());};path.push(graph.links[*i].3.clone());cursor=prev.clone();}
   path.reverse();let result=json!({"sourceRoot":nodes.get(a).map(|n|n.root.as_str()),"actualOriginalStrokeWitnessPath":path,"allArrowDirectionsConditional":key.1,"processExecutionOrCausationEstablished":false,"semanticDependencyRequiresIndependentSourceEvidence":true});
   if !budget.charge(0,super::super::workspace::serialized_extent(&result)?.saturating_mul(4)){return Ok(proofs);}proofs.push(result);continue;
  }
  for &(i,reverse)in graph.adj.get(&key.0).into_iter().flatten(){
   if !budget.charge(1,0){return Ok(proofs);}
   let(x,y,directed,_)=&graph.links[i];let next=if reverse{x}else{y};if next==a{continue;}let k=(next.clone(),key.1&&*directed);
   if visited.insert(k.clone()){parents.insert(k.clone(),(key.clone(),i));queue.push_back(k);}
  }
  if (parents.len()as u64).saturating_mul(320)>budget.memory.saturating_sub(budget.used){budget.deferred=true;return Ok(proofs);}
 }
 Ok(proofs)
}
fn answer_text(op:&str,rev:bool,a:&str,b:&str,supported:bool,opposite:bool)->String{let label=match(op,rev){("left",false)=>"left of",("left",true)=>"right of",("above",false)=>"above",("above",true)=>"below",("before",false)=>"before",("before",true)=>"after",("inside",false)=>"inside",("inside",true)=>"containing",("during",_)=>"during",("overlaps",_)=>"overlapping",("disjoint",_)=>"disjoint from",("larger-projected-box",false)=>"larger in projected box area than",("larger-projected-box",true)=>"smaller in projected box area than",("diagram-path",_)=>"connected by a conditional diagram stroke path to",_=>"related to"};if supported&&opposite{format!("The retained source views support competing readings of '{a}' {label} '{b}'. They are not a single coordinate-qualified conclusion.")}else if supported{format!("The source-qualified evidence supports '{a}' {label} '{b}'.")}else if opposite{format!("The source-qualified evidence supports the opposite strict relation, rather than '{a}' {label} '{b}'.")}else{format!("The available original source geometry or clock does not settle whether '{a}' is {label} '{b}'.")}}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{if !s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}let q=words(&s.text);let prior=s.discourse[KEY].clone();let correction=has(&q,"i meant")||has(&q,"i mean")||has(&q,"rather than")||has(&q,"instead")||has(&q,"the first one")||has(&q,"the second one")||has(&q,"not the first")||has(&q,"not the second");let requests=relation_requests(&q);let explicit=q.iter().any(|w|matches!(w.as_str(),"image"|"photo"|"video"|"recording"|"diagram"|"document"|"page"|"scene"|"figure"|"source"|"visual"));let follow=valid(&prior)&&(correction||q.iter().any(|w|matches!(w.as_str(),"that"|"those"|"them"|"it"|"second"|"first"|"then"|"previous"|"earlier")));
 if (!explicit&&!follow&&s.evidence.original_visual_facts().next().is_none())||requests.is_empty()&&!correction{return Ok(false);}
 if q.iter().take(3).any(|w|matches!(w.as_str(),"create"|"draw"|"design"|"edit"|"make"|"place")){return Ok(false);}
 if requests.len()>1{return Ok(false);}
 let rq=requests.first().copied();
 let direct_scope=rq.as_ref().and_then(|r|direct_relation_scope(s,&q,r));
 if !follow&&direct_scope.is_none(){return Ok(false);}
 check(c)?;
 let mut historical=false;let current_roots=s.evidence.original_visual_facts().map(|(r,_)|r.to_owned()).collect::<BTreeSet<_>>();let objective=if follow{format!("{} Context: {}",s.text,prior["originalQuestion"].as_str().unwrap_or_default().chars().take(800).collect::<String>())}else{s.text.clone()};let receipt=if !current_roots.is_empty(){match super::visual_context_graph::goal_evidence(s,&objective,grant,c)?{Some(v)=>v,None if follow=>{historical=true;prior["retainedSourceGoalEvidence"].clone()},None=>return Ok(false)}}else if follow{historical=true;prior["retainedSourceGoalEvidence"].clone()}else{return Ok(false)};
 if receipt["schema"]!="asterion.control.shared-source-visual-goal-evidence/1"||receipt["sourceTruthOrObjectiveFulfillmentEstablished"]!=false{return Ok(false);}let nodes=node_graph(&receipt);if nodes.len()<2{return Ok(false);}let mut refs=labels(&q,&nodes);
 if let Some(scope)=direct_scope{
  let left=scoped_anchor(&refs,scope.first);let right=scoped_anchor(&refs,scope.second);
  refs=match(left,right){
   (Some(a),Some(b))=>{
    // Repeated spelling is not evidence that the actual source roles are
    // different (or the same). Only distinguishable original occurrences
    // can enter this binary proof; broader role reasoning can still answer.
    if a["label"]==b["label"]&&chosen_ids(&a).iter().any(|id|chosen_ids(&b).contains(id)){return Ok(false);}
    vec![a,b]
   },
   (None,Some(b))if scope.counterpart=>vec![b],
   (Some(a),None)if scope.counterpart=>vec![a],
   _=>{if !follow{return Ok(false);}refs}
  };
 }
 let prior_refs=prior["referenceAssignments"].as_array().cloned().unwrap_or_default();if follow&&refs.len()<2{for p in prior_refs{if p["candidateNodes"].as_array().is_some_and(|r|r.iter().all(|v|v["nodeId"].as_str().is_some_and(|id|nodes.contains_key(id))))&&!refs.iter().any(|v|v["label"]==p["label"]){refs.push(p);}}}if follow{for r in &mut refs{if let Some(old)=prior["referenceAssignments"].as_array().into_iter().flatten().find(|p|p["label"]==r["label"]&&p["ownerSelectedNode"].is_string()){if r["candidateNodes"].as_array().is_some_and(|a|a.iter().any(|v|v["nodeId"]==old["ownerSelectedNode"])){r["ownerSelectedNode"]=old["ownerSelectedNode"].clone();}}} }
 let selections=corrections(s,&q,&prior,&mut refs);let(op,rev)=rq.map(|r|(r.op,r.reverse)).or_else(||if follow{Some((match prior["requestedRelation"].as_str()?{"left"=>"left","above"=>"above","before"=>"before","inside"=>"inside","during"=>"during","overlaps"=>"overlaps","disjoint"=>"disjoint","larger-projected-box"=>"larger-projected-box","diagram-path"=>"diagram-path",_=>return None},prior["requestedReverse"]==true))}else{None}).unwrap_or(("diagram-path",false));
 let anchors=refs.iter().flat_map(chosen_ids).collect::<BTreeSet<_>>();
 let mut relation_budget=RelationBudget{work:grant["primitiveWork"].as_u64().unwrap_or(1_000_000)/3,memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4,used:0,deferred:false};
 let diagram=if op=="diagram-path"{Some(diagram_graph(&receipt,&nodes,&mut relation_budget,c)?)}else{None};
 let coordinate_edges=if diagram.is_none(){relations(&nodes,&anchors,&mut relation_budget,c)?}else{Vec::new()};
 if refs.len()==1&&q.iter().any(|w|matches!(w.as_str(),"what"|"which"|"who")){
  let known=chosen_ids(&refs[0]);if known.len()!=1{return Ok(false);}let anchor=&known[0];let mut candidates=Vec::new();for n in nodes.values(){if &n.id==anchor{continue;}check(c)?;let(source,target)=if rev{(anchor.as_str(),n.id.as_str())}else{(n.id.as_str(),anchor.as_str())};let proof=if op=="diagram-path"{diagram_path(diagram.as_ref().unwrap(),&nodes,source,target,&mut relation_budget,c)?}else{proof_path(&coordinate_edges,source,target,op,&mut relation_budget,c)?};if !proof.is_empty(){candidates.push(json!({"nodeId":n.id,"sourceRoot":n.root,"sourceKind":n.kind,"originalLabel":n.labels.iter().find(|v|original_label(v)).or_else(||n.labels.first()),"projectedSourceRelationCandidateProof":proof,"sourceIdentityEstablished":false}));}}
  if !candidates.is_empty(){let names=candidates.iter().filter_map(|v|v["nodeId"].as_str().and_then(|id|nodes.get(id)).map(Node::name)).take(8).collect::<Vec<_>>();let anchor_name=refs[0]["label"].as_str().unwrap_or("the reference");let statement=format!("In the retained original source geometry or clock, the candidate counterparts to '{anchor_name}' for the requested {} relation are {}. These are source-qualified candidates, not an assertion of physical identity or the immediate next event.",if rev{format!("reverse {op}")}else{op.into()},names.join(", "));
   let result=json!({"schema":"asterion.control.native-source-visual-relation-reasoning/1","originalQuestion":s.text,"requestedRelation":op,"requestedReverse":rev,"referenceAssignments":refs,"candidateCounterparts":candidates,"retainedHistoricalSourceEvidenceUsed":historical,"actualNewSourceObservationUsed":!historical,"worldTruthEstablished":false,"externalEffectsAuthorized":false});let mut state=json!({"schema":SCHEMA,"originalQuestion":s.text,"requestedRelation":op,"requestedReverse":rev,"referenceAssignments":refs,"retainedSourceGoalEvidence":receipt,"ownerSourceReferenceCorrections":selections,"worldTruthEstablished":false,"externalEffectsAuthorized":false});state["digest"]=json!(pin(&state).unwrap_or_default());if s.discourse.is_null(){s.discourse=json!({});}if super::super::engineering::resident_bytes(&state)?<=256<<10{s.discourse[KEY]=state;}
   s.meaning=json!({"act":"native-source-visual-relation-counterpart-query","utteranceSource":s.source,"operandSources":receipt["sourceRoots"],"sourceWorldTruthEstablished":false,"externalEffectsAuthorized":false});s.answers=json!({"status":"source-qualified-visual-relation-counterparts","visualRelationReasoning":result,"sourceWorldTruthEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":statement,"basis":"actual-source-coordinate-relation-algebra"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"visual.source-projected-relation-counterpart",1,Some(true),Value::Null);return Ok(true);}
 }
 if refs.len()<2{return Ok(false);}let(a,b)=(&refs[0],&refs[1]);let aa=chosen_ids(a);let bb=chosen_ids(b);let ra=if rev{&bb}else{&aa};let rb=if rev{&aa}else{&bb};let mut cases=Vec::new();let relations=coordinate_edges;'candidates:for x in ra{for y in rb{if relation_budget.deferred{break 'candidates;}if x==y{continue;}check(c)?;let positive=if op=="diagram-path"{diagram_path(diagram.as_ref().unwrap(),&nodes,x,y,&mut relation_budget,c)?}else{proof_path(&relations,x,y,op,&mut relation_budget,c)?};let contrary=if matches!(op,"left"|"above"|"before"|"inside"|"during"|"larger-projected-box"){proof_path(&relations,y,x,op,&mut relation_budget,c)?}else if op=="overlaps"{proof_path(&relations,x,y,"disjoint",&mut relation_budget,c)?}else if op=="disjoint"{proof_path(&relations,x,y,"overlaps",&mut relation_budget,c)?}else{vec![]};if !positive.is_empty()||!contrary.is_empty(){cases.push(json!({"firstCandidateSourceNode":x,"secondCandidateSourceNode":y,"sourceQualifiedSupport":positive,"sourceQualifiedContrary":contrary,"sourceNodeIdentityEstablished":false}));}}}
 let unique=aa.len()==1&&bb.len()==1;let positive=cases.iter().any(|v|v["sourceQualifiedSupport"].as_array().is_some_and(|x|!x.is_empty()));let contrary=cases.iter().any(|v|v["sourceQualifiedContrary"].as_array().is_some_and(|x|!x.is_empty()));let ambiguous=!unique||cases.len()>1;
 // A potentially broad relational explanation with no actual source proof
 // does not become an ordinary completed answer just because a lexical
 // endpoint was found. Return control to source-grounded scene synthesis.
 if !follow&&!positive&&!contrary&&q.iter().take(3).any(|w|matches!(w.as_str(),"how"|"why"|"explain"|"describe"|"analyze"|"analyse")){return Ok(false);}
 let mut text=Vec::new();if relation_budget.deferred{text.push("Some original candidate relations could not be examined within the current inference grant; absence is not established.".into());}if !selections.is_empty(){text.push("I’ve applied your reference correction to this source comparison; it changes the intended referent, not the underlying source observation.".into());}let la=a["label"].as_str().unwrap_or("first reference");let lb=b["label"].as_str().unwrap_or("second reference");if ambiguous{text.push(format!("There are competing reference assignments for '{la}' and '{lb}'. Some source-qualified candidate relations {}. I can’t treat those as one identity or conclusion.",if positive&&contrary{"agree and conflict"}else if positive{"support the requested relation"}else if contrary{"support the opposite relation"}else{"remain unresolved"}));}else{text.push(answer_text(op,rev,la,lb,positive,contrary));}if historical{text.push("This uses the retained original source observations from the earlier turn; no new image or recording was observed.".into());}else if op=="diagram-path"{text.push("A visible arrow or stroke path is a conditional diagram interpretation, not proof of actual process execution or causation.".into());}else{text.push("The comparison is limited to measured projected extents or the same original source clock; it does not establish physical-world identity, distance or cause.".into());}
 let mut missing=Vec::new();if !unique{for r in [&refs[0],&refs[1]]{if chosen_ids(r).len()>1{let label=r["label"].as_str().unwrap_or("reference");let options=r["candidateNodes"].as_array().into_iter().flatten().map(|v|json!({"sourceNodeId":v["nodeId"],"sourceRoot":v["sourceRoot"],"sourceKind":v["sourceKind"],"originalLabel":v["originalLabel"]})).collect::<Vec<_>>();missing.push(json!({"question":format!("Which original source occurrence of '{label}' did you mean?"),"candidateSourceOccurrences":options,"newCaptureAuthorized":false}));}}}else if !positive&&!contrary{missing.push(json!({"question":format!("Can the intended '{la}' and '{lb}' be identified in one original raster/diagram or the same source presentation clock?"),"missingEvidence":"shared actual source coordinate/clock and independently matched reference regions","newCaptureAuthorized":false}));}if let Some(q)=missing.first().and_then(|v|v["question"].as_str()){text.push(q.into());}
 let result=json!({"schema":"asterion.control.native-source-visual-relation-reasoning/1","originalQuestion":s.text,"requestedRelation":op,"requestedReverse":rev,"referenceAssignments":refs,"ownerSourceReferenceCorrections":selections,"candidateCoordinateQualifiedProofs":cases,"actualSourceRelationSearchDeferred":relation_budget.deferred,"independentMissingEvidenceQuestions":missing,"retainedHistoricalSourceEvidenceUsed":historical,"actualNewSourceObservationUsed":!historical,"propertyOfOriginalSourceCoordinatesNotPhysicalIdentity":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false});let mut state=json!({"schema":SCHEMA,"originalQuestion":s.text,"requestedRelation":op,"requestedReverse":rev,"referenceAssignments":refs,"retainedSourceGoalEvidence":receipt,"ownerSourceReferenceCorrections":selections,"worldTruthEstablished":false,"externalEffectsAuthorized":false});state["digest"]=json!(pin(&state).unwrap_or_default());let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if super::super::engineering::resident_bytes(&result)?.saturating_mul(2)>memory/2{return Ok(false);}if s.discourse.is_null(){s.discourse=json!({});}if super::super::engineering::resident_bytes(&state)?<=256<<10{s.discourse[KEY]=state;}
 s.meaning=json!({"act":"native-source-visual-relation-query","utteranceSource":s.source,"operandSources":receipt["sourceRoots"],"requestedRelation":op,"ownerReferenceCorrection":selections,"sourceWorldTruthEstablished":false,"externalEffectsAuthorized":false});s.answers=json!({"status":"source-qualified-visual-relation-reasoning","visualRelationReasoning":result,"sourceWorldTruthEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text.join("\n"),"basis":"actual-source-coordinate-relation-algebra"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"visual.source-projected-relation-algebra",1,Some(true),Value::Null);Ok(true)}
