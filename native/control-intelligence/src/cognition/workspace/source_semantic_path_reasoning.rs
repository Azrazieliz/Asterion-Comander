//! Composed semantic routes between independently read references in the
//! original source. A query supplies the role positions, not the relation
//! facts. Physical and conditional links remain distinct; neither proximity
//! nor a shared source root constitutes a causal or directional endpoint.
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone,Copy,PartialEq,Eq)]
enum Mode{Directed,Connection,Temporal}
#[derive(Clone)]
struct Anchor{first:usize,last:usize,label:String,nodes:Vec<String>}
#[derive(Clone)]
struct Step{edge:usize,reverse:bool,cost:u64}
#[derive(Clone)]
struct Route{origin:String,target:String,steps:Vec<Step>,cost:u64,alternatives:u64}
fn mode(q:&[String])->Option<Mode>{
 let has=|word:&str|q.iter().any(|w|w==word);
 let pair=|a:&str,b:&str|q.windows(2).any(|w|w[0]==a&&w[1]==b);
 if has("from")&&has("to")||pair("lead","to")||pair("leads","to")||pair("points","to")||pair("route","to"){Some(Mode::Directed)}
 else if has("before")||has("after")||has("precede")||has("follows"){Some(Mode::Temporal)}
 else if q.iter().any(|w|matches!(w.as_str(),"connected"|"connects"|"connect"|"connection"|"related"|"relate"|"relationship"|"relationships"|"path"|"route"|"linked"|"links"|"between")){Some(Mode::Connection)}
 else{None}
}
pub(super) fn requested(q:&str)->bool{
 let q=token(q);
 mode(&q).is_some()&&q.iter().any(|w|matches!(w.as_str(),"how"|"what"|"which"|"why"|"does"|"do"|"is"|"are"|"explain"|"trace"|"show"|"describe"|"identify"))
}
/// The exact source label has to be independently admitted. Query echoes,
/// direct owner labels, and historical recollection cannot become new anchors.
fn admitted(l:&Label)->bool{
 !l.witness.is_empty()&&!l.value.contains('�')&&!l.kind.contains("objective")&&!l.kind.contains("user")&&!l.kind.contains("prior-memory")&&!l.kind.contains("owner-supplied")&&!l.kind.contains("source-analogue")
}
fn meaningful_anchor_words(w:&[String])->bool{
 w.iter().any(|x|!matches!(x.as_str(),"the"|"a"|"an"|"this"|"that"|"it"|"source"|"image"|"diagram"|"picture"|"object"|"region"|"node"|"line"|"arrow"|"from"|"to"|"between"|"and"|"or"|"of"|"in"|"at"|"true"|"false"))
}
fn anchors(g:&Graph,q:&[String],remaining:&mut u64,c:&AtomicBool)->Result<Option<Vec<Anchor>>,String>{
 let mut spans=BTreeMap::<(usize,usize,String),BTreeSet<String>>::new();
 for n in g.nodes.values(){
  stop(c)?;if g.source_roots.contains(&n.id){continue;}
  for l in n.labels.iter().filter(|l|admitted(l)){
   let words=token(&l.value);if words.is_empty()||words.len()>q.len()||!meaningful_anchor_words(&words){continue;}
   let effort=q.len().saturating_mul(words.len()) as u64;
   if effort>*remaining{return Ok(None);}*remaining-=effort;
   for i in 0..=q.len()-words.len(){if q[i..i+words.len()]==words[..]{
    spans.entry((i,i+words.len(),words.join(" "))).or_default().insert(n.id.clone());
   }}
  }
 }
 // Maximal actual spans prevent nested words from becoming invented extra
 // objectives. Distinct endpoint readings retain all physical occurrences.
 let keys=spans.keys().cloned().collect::<Vec<_>>();
 let mut out=Vec::new();
 for ((first,last,label),nodes)in spans{
  if keys.iter().any(|(a,b,_)|*a<=first&&*b>=last&&(*a<first||*b>last)){continue;}
  out.push(Anchor{first,last,label,nodes:nodes.into_iter().collect()});
 }
 out.sort_by_key(|a|(a.first,a.last));
 if out.windows(2).any(|w|w[0].last>w[1].first){return Ok(None);}
 Ok(Some(out))
}
/// Relations are typed by the actual observer that produced the evidence,
/// not by words copied out of the objective. Graph hygiene edges cannot
/// masquerade as semantic paths. Costs rank evidence families; they are not
/// probabilities or learned confidence percentages.
fn relation_step(e:&Link,mode:Mode,reverse:bool)->Option<u64>{
 if e.witnesses.is_empty(){return None;}
 let k=e.kind.as_str();let r=e.relation.as_str();
 let direction=k=="source-diagram-conditional-direction"||r.contains("directional_connector")||r.contains("directed_connector");
 let temporal=k=="source-temporal-relation-not-causation"||r.contains("temporal_precedes")||r.contains("source_precedes");
 let association=r.contains("text")&&(r.contains("association")||r.contains("overlaps_native_visual_crop"))||r.contains("source_stroke_path_candidate_terminal");
 let semantic=matches!(k,"source-conditional-native-compositional-role-relation"|"source-conditional-native-compositional-role-relation-role-agnostic"|"independently-learned-relational-concept"|"independently-measured-rule-semantic-relation"|"source-conditional-native-semantic-part");
 let branch=k=="conditional-source-diagram-branch-not-directed-dependency";
 let geometry=k=="same-authenticated-decoded-source-geometry-not-semantic-identity";
 if direction{return match mode{Mode::Temporal=>None,Mode::Directed if reverse=>None,_=>Some(5)};}
 if temporal{return match mode{Mode::Directed=>None,Mode::Temporal if reverse=>None,_=>Some(5)};}
 // Association only translates a source role endpoint; by itself it cannot
 // establish a directional relationship. The search tracks a distinct actual
 // directional/semantic relation in the completed path.
 if association{return Some(9);}
 if semantic&&mode==Mode::Connection{return Some(6);}
 if branch&&mode==Mode::Connection{return Some(10);}
 if geometry&&r.contains("overlaps")&&mode==Mode::Connection{return Some(12);}
 None
}
fn pivotal(e:&Link,mode:Mode)->bool{
 match mode{
  Mode::Directed=>e.kind=="source-diagram-conditional-direction"||e.relation.contains("directional_connector")||e.relation.contains("directed_connector"),
  Mode::Temporal=>e.kind=="source-temporal-relation-not-causation"||e.relation.contains("temporal_precedes")||e.relation.contains("source_precedes"),
  Mode::Connection=>!e.relation.contains("text")&&!e.relation.contains("ocr")&&!e.relation.contains("overlaps_native_visual_crop")
 }
}
type Key=(String,bool);
fn route(g:&Graph,start:&Anchor,end:&Anchor,mode:Mode,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Option<Route>,bool),String>{
 let target=end.nodes.iter().cloned().collect::<BTreeSet<_>>();
 let mut frontier=BinaryHeap::<Reverse<(u64,Key)>>::new();
 let mut dist=BTreeMap::<Key,u64>::new();
 let mut predecessor=BTreeMap::<Key,(Key,Step)>::new();
 let mut ways=BTreeMap::<Key,u64>::new();
 let mut origin=BTreeMap::<Key,String>::new();
 for a in &start.nodes{let k=(a.clone(),false);frontier.push(Reverse((0,k.clone())));dist.insert(k.clone(),0);ways.insert(k.clone(),1);origin.insert(k,a.clone());}
 let mut best:Option<(u64,Key)>=None;let mut total=0u64;
 while let Some(Reverse((cost,key)))=frontier.pop(){
  stop(c)?;
  if best.as_ref().is_some_and(|(v,_)|cost>*v){break;}
  if dist.get(&key)!=Some(&cost){continue;}
  if target.contains(&key.0)&&key.1&&origin.get(&key)!=Some(&key.0){
   total=total.saturating_add(ways.get(&key).copied().unwrap_or(1));
   if best.is_none(){best=Some((cost,key.clone()));}
   continue;
  }
  let outgoing=g.outgoing.get(&key.0).into_iter().flatten().map(|i|(*i,false));
  let incoming=g.incoming.get(&key.0).into_iter().flatten().map(|i|(*i,true));
  for (i,reverse)in outgoing.chain(incoming){
   if *work==0{return Ok((None,false));}*work-=1;
   let e=&g.links[i];let next=if reverse{&e.from}else{&e.to};
   if g.source_roots.contains(next)||!g.nodes.contains_key(next){continue;}
   let Some(step_cost)=relation_step(e,mode,reverse)else{continue;};
   let next_key=(next.clone(),key.1||pivotal(e,mode));
   let next_cost=cost.saturating_add(step_cost);
   if dist.get(&next_key).is_some_and(|prior|next_cost>*prior){continue;}
   let additional=ways.get(&key).copied().unwrap_or(1);
   if dist.get(&next_key)==Some(&next_cost){let n=ways.entry(next_key).or_default();*n=n.saturating_add(additional);continue;}
   let used=(dist.len() as u64).saturating_add(frontier.len() as u64).saturating_mul(512);
   if used.saturating_add(next.len() as u64*8)>memory{return Ok((None,false));}
   dist.insert(next_key.clone(),next_cost);ways.insert(next_key.clone(),additional);
   let from=origin.get(&key).cloned().unwrap_or_else(||key.0.clone());origin.insert(next_key.clone(),from);
   predecessor.insert(next_key.clone(),(key.clone(),Step{edge:i,reverse,cost:step_cost}));
   frontier.push(Reverse((next_cost,next_key)));
  }
 }
 let Some((cost,target_key))=best else{return Ok((None,true));};
 let Some(from)=origin.get(&target_key).cloned()else{return Ok((None,true));};
 let mut steps=Vec::new();let mut key=target_key.clone();
 while let Some((prev,step))=predecessor.get(&key){
  steps.push(step.clone());key=prev.clone();
 }
 steps.reverse();
 Ok((Some(Route{origin:from,target:target_key.0,steps,cost,alternatives:total}),true))
}
fn relation_text(g:&Graph,step:&Step)->String{
 let e=&g.links[step.edge];let a=&g.nodes[if step.reverse{&e.to}else{&e.from}];let b=&g.nodes[if step.reverse{&e.from}else{&e.to}];
 let relation=e.relation.replace('_'," ").replace('-'," ");
 if step.reverse{format!("{} ← [{}] ← {}",display(a),relation,display(b))}
 else{format!("{} — [{}] → {}",display(a),relation,display(b))}
}
/// The caller may use this result only as a conditional, scoped source
/// relation reading. Every step contains original witnesses. Inability to
/// find a path is distinct from a proved absence; unsearched alternatives
/// and equally supported paths remain visible to the ordinary answer.
pub(super) fn analyze(g:&Graph,objective:&str,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if !requested(objective){return Ok(None);}
 let q=token(objective);let Some(mode)=mode(&q)else{return Ok(None);};
 let mut work=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;
 let Some(a)=anchors(g,&q,&mut work,c)?else{return Ok(None);};
 if a.len()<2{return Ok(None);}
 // Multiple real references are evaluated in original lexical order. This
 // never claims unrelated clauses form a single transitive causal claim.
 let mut rows=Vec::new();let mut text=Vec::new();let mut roots=BTreeSet::new();
 for pair in a.windows(2){
  let (left,right)=(&pair[0],&pair[1]);let between=&q[left.last..right.first];
  let reverse=mode==Mode::Temporal&&between.iter().any(|w|w=="after"||w=="follows");
  let (first,last)=if reverse{(right,left)}else{(left,right)};
  let(route,complete)=route(g,first,last,mode,&mut work,memory,c)?;
  match route{
   Some(route)=>{
    let mut witnesses=Vec::new();
    for step in &route.steps{let e=&g.links[step.edge];roots.insert(g.nodes[&e.from].source.clone());roots.insert(g.nodes[&e.to].source.clone());witnesses.push(json!({"from":e.from,"to":e.to,"relation":e.relation,"sourceEvidenceKind":e.kind,"originalWitnesses":e.witnesses,"traversedReverse":step.reverse,"evidenceCost":step.cost}));}
    let reading=route.steps.iter().map(|s|relation_text(g,s)).collect::<Vec<_>>().join("; ");
    text.push(format!("Between {} and {}: {}.{}",first.label,last.label,reading,if route.alternatives>1{" Other equally ranked source readings remain possible."}else{""}));
    rows.push(json!({"firstObjectiveReference":first.label,"lastObjectiveReference":last.label,"firstOriginalSourceNode":route.origin,"lastOriginalSourceNode":route.target,"actualWitnessedSourcePath":witnesses,"actualEvidenceCost":route.cost,"equallyRankedSourceRouteCount":route.alternatives,"sourcePathSearchComplete":complete,"physicalCauseOrWorldTruthEstablished":false}));
   }
   None=>rows.push(json!({"firstObjectiveReference":first.label,"lastObjectiveReference":last.label,"sourcePathSearchComplete":complete,"actualWitnessedSourcePath":Value::Null,"absenceOfRelationshipEstablished":false}))
  }
 }
 if text.is_empty(){return Ok(None);}
 for row in &rows{if row["actualWitnessedSourcePath"].is_null(){text.push(format!("I haven't established the relationship between {} and {} from the source.",row["firstObjectiveReference"].as_str().unwrap_or("the first reference"),row["lastObjectiveReference"].as_str().unwrap_or("the other reference")));}}
 text.push("These are source-supported readings, not an independently verified real-world causal chain.".into());
 let response=text.join("\n");
 Ok(Some((json!({"schema":"asterion.control.native-original-source-semantic-route/1","originalObjective":objective,"actualOriginalSourceRoots":roots,"actualReferenceBindingCount":a.len(),"actualScopedReferencePaths":rows,"independentPhysicalWorldTruthEstablished":false,"externalEffectsAuthorized":false}),response)))
}
