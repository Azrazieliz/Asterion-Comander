//! Shared ordinary event reasoning from exact current attributed source
//! clauses. A source-described event is not an observed physical occurrence.
//! Strict chronology composes; reported cause remains an attributed relation
//! and its chains never establish a causal effect.
use super::*;
use std::collections::VecDeque;
#[derive(Clone,Default)]
struct Event{root:String,id:String,predicate:BTreeSet<String>,roles:BTreeMap<String,BTreeSet<String>>,tense:BTreeSet<String>,statements:BTreeSet<String>,witnesses:Vec<Value>,contrary:bool}
#[derive(Clone)]
struct Edge{from:String,to:String,predicate:String,negative:bool,root:String,witness:Value}
fn charge(work:&mut u64,c:&AtomicBool)->Result<bool,String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original event source proof".into());}if *work==0{return Ok(false);}*work-=1;Ok(true)}
fn witness(row:&Value)->Value{json!({"actualOriginalSourceExpression":row["actualSourceExpression"],"actualExactSourceAtomExpression":row["actualOriginalAtomExpression"],"actualExactSourceAtom":row["actualExactNativeAtom"],"actualCurrentSourcePinIds":row["actualCurrentSourcePinIds"],"actualSignedSourcePolarity":row["actualSourcePolarity"],"actualOriginalSourceProof":row["actualOrdinarySourceProof"],"worldOccurrenceEstablished":false})}
fn collect(rows:&[Value],work:&mut u64,c:&AtomicBool)->Result<(BTreeMap<String,Event>,Vec<Edge>),String>{
 let mut events=BTreeMap::<String,Event>::new();let mut edges=Vec::new();
 for row in rows{if !charge(work,c)?{return Ok((BTreeMap::new(),vec![]));}let Ok(atom)=decode::<Atom>(&row["actualExactNativeAtom"],"current original source event atom")else{continue;};
  let (Some(root),Some(negative))=(row["actualOriginalSourceRoot"].as_str(),row["actualSourcePolarity"].as_bool())else{continue;};
  let Some(terms)=row["actualExactArgumentTermIds"].as_array()else{continue;};let Some(id)=terms.first().and_then(Value::as_str)else{continue;};
  if row["actualExactRoleTypes"][0]!="event"{continue;}
  if matches!(atom.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement"){
   let event=events.entry(id.into()).or_insert_with(||Event{root:root.into(),id:atom.arguments.first().and_then(Value::as_str).unwrap_or("").into(),..Event::default()});
   if event.root!=root{event.contrary=true;continue;}if negative{event.contrary=true;event.witnesses.push(witness(row));continue;}
   match atom.predicate.as_str(){
    "event_relation"=>{if let Some(v)=atom.arguments.get(1).and_then(Value::as_str){event.predicate.insert(v.into());}},
    "event_argument"=>{if let(Some(role),Some(value))=(atom.arguments.get(1).and_then(Value::as_str),atom.arguments.get(2)){event.roles.entry(role.into()).or_default().insert(value.to_string());}},
    "event_grammatical_tense"=>{if let Some(v)=atom.arguments.get(1).and_then(Value::as_str){event.tense.insert(v.into());}},
    "event_source_statement"=>{if let Some(v)=atom.arguments.get(1).and_then(Value::as_str){event.statements.insert(v.into());}},
    _=>{},
   }event.witnesses.push(witness(row));
  }else if matches!(atom.predicate.as_str(),"event_before"|"event_reported_cause"|"event_overlap"|"event_temporal_association"|"event_reported_contrast"){
   let Some(to)=terms.get(1).and_then(Value::as_str)else{continue;};if row["actualExactRoleTypes"][1]!="event"{continue;}
   edges.push(Edge{from:id.into(),to:to.into(),predicate:atom.predicate,negative,root:root.into(),witness:witness(row)});
  }
 }
 // The same exact event occurrence can be described by more than one
 // source clause, but incompatible frame slots cannot be silently merged.
 events.retain(|_,e|e.predicate.len()==1&&e.roles.get("subject").is_some_and(|v|v.len()==1)&&e.roles.values().all(|v|v.len()==1)&&e.tense.len()<=1&&!e.contrary);
 edges.retain(|e|events.get(&e.from).is_some_and(|v|v.root==e.root)&&events.get(&e.to).is_some_and(|v|v.root==e.root)&&e.from!=e.to);
 Ok((events,edges))
}
fn matches(e:&Event,desc:&Value)->bool{
 let sig=&desc["signature"];let Some(pred)=sig["predicate"].as_str()else{return false;};if !e.predicate.contains(pred)||sig["grammaticalTense"].as_str().is_some_and(|t|!e.tense.contains(t)){return false;}
 let Some(roles)=sig["roles"].as_array().filter(|v|!v.is_empty())else{return false;};
 roles.iter().all(|r|r["role"].as_str().is_some_and(|role|e.roles.get(role).is_some_and(|v|v.contains(&r["value"].to_string()))))&&roles.iter().any(|r|r["role"]=="subject")
}
fn label(e:&Event)->String{
 // An event_source_statement can contain several events from the same
 // authored sentence. Render this exact event frame, not that whole
 // sentence twice, and retain every additional original semantic role.
 let get=|name:&str|e.roles.get(name).and_then(|v|v.iter().next()).and_then(|v|serde_json::from_str::<Value>(v).ok()).map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string()));
 let mut text=format!("{} {}",get("subject").unwrap_or_default(),e.predicate.iter().next().cloned().unwrap_or_default());for name in ["object","direct-object"]{if let Some(v)=get(name){text.push(' ');text.push_str(&v);}}
 for name in e.roles.keys().filter(|n|!matches!(n.as_str(),"subject"|"object"|"direct-object")){if let Some(v)=get(name){text.push_str(&format!(" [{}: {v}]",name.strip_prefix("oblique:").unwrap_or(name)));}}
 text
}
fn named(ids:&[String],events:&BTreeMap<String,Event>)->Vec<Value>{ids.iter().filter_map(|id|events.get(id).map(|e|json!({"actualSourceScopedEventTerm":id,"actualOriginalEventDescription":label(e),"actualOriginalEventIdentity":e.id,"actualOriginalEventRoot":e.root,"actualEventFrameProofWitnesses":e.witnesses}))).collect()}
fn symmetric(p:&str)->bool{matches!(p,"event_overlap"|"event_temporal_association"|"event_reported_contrast")}
fn direct<'a>(edges:&'a[Edge],root:&str,predicate:&str,a:&str,b:&str,negative:bool)->Vec<&'a Edge>{edges.iter().filter(|e|e.root==root&&e.predicate==predicate&&e.negative==negative&&(e.from==a&&e.to==b||symmetric(predicate)&&e.from==b&&e.to==a)).collect()}
/// Demand-directed graph traversal retains independently different initial
/// transitions; no enumeration of unrelated all-pairs paths. Strict source
/// ordering and reported explanatory chains are never interchanged.
fn paths(edges:&[Edge],root:&str,predicate:&str,start:&str,goal:&str,work:&mut u64,c:&AtomicBool)->Result<(Vec<Vec<usize>>,bool),String>{
 let mut outgoing=BTreeMap::<&str,Vec<usize>>::new();for(i,e)in edges.iter().enumerate(){if !charge(work,c)?{return Ok((vec![],false));}if e.root==root&&e.predicate==predicate&&!e.negative{outgoing.entry(&e.from).or_default().push(i);}}
 let mut output=Vec::new();let mut complete=true;
 for first in outgoing.get(start).into_iter().flatten(){let mut todo=VecDeque::from([vec![*first]]);let mut visited=BTreeSet::<String>::from([start.into()]);
  while let Some(path)=todo.pop_front(){if !charge(work,c)?{complete=false;break;}let node=&edges[*path.last().unwrap()].to;if node==goal{output.push(path);break;}if !visited.insert(node.clone()){continue;}
   for next in outgoing.get(node.as_str()).into_iter().flatten(){if !charge(work,c)?{complete=false;break;}let e=&edges[*next];if visited.contains(&e.to)||path.iter().any(|i|edges[*i].from==e.to){continue;}let mut p=path.clone();p.push(*next);todo.push_back(p);}
  }if !complete{break;}
 }Ok((output,complete))
}
fn proof_path(path:&[usize],edges:&[Edge],events:&BTreeMap<String,Event>,root:&str,predicate:&str)->Value{
 let mut ids=Vec::new();if let Some(i)=path.first(){ids.push(edges[*i].from.clone());}ids.extend(path.iter().map(|i|edges[*i].to.clone()));let mut opposing=Vec::new();let mut witnessed=Vec::new();
 for &i in path{let e=&edges[i];witnessed.push(e.witness.clone());opposing.extend(direct(edges,root,predicate,&e.from,&e.to,true).into_iter().map(|e|e.witness.clone()));if predicate=="event_before"{opposing.extend(direct(edges,root,predicate,&e.to,&e.from,false).into_iter().map(|e|e.witness.clone()));}}
 json!({"actualExactOrderedEventWitnesses":named(&ids,events),"actualOriginalEventRelationStepWitnesses":witnessed,"actualOpposingIntermediateRelationWitnesses":opposing,"actualStrictTemporalComposition":predicate=="event_before"&&path.len()>1,"actualReportedExplanationChainNotCausalIdentification":predicate=="event_reported_cause","worldOccurrenceEstablished":false})
}
fn pair_surface(x:&Event,y:&Event,state:&str,predicate:&str,chain:&BTreeSet<String>)->String{
 let text=match(state,predicate){("contested",_)=>format!("The source descriptions give competing evidence for ‘{}’ and ‘{}’.",label(x),label(y)),("source-supported","event_before")=>format!("The original source places ‘{}’ before ‘{}’.",label(x),label(y)),("source-contrary","event_before")=>format!("The original source contradicts the proposed order of ‘{}’ before ‘{}’.",label(x),label(y)),("source-supported","event_reported_cause")=>format!("The source reports ‘{}’ as an explanation for ‘{}’; this is not an identified causal effect.",label(x),label(y)),("reported-explanatory-chain-only",_)=>"The source contains an attributed explanatory chain, not a direct causal conclusion.".into(),("source-supported",_)=>format!("The original source relates ‘{}’ and ‘{}’ by {}.",label(x),label(y),predicate.strip_prefix("event_").unwrap_or(predicate).replace('_'," ")),_=>format!("The original source explicitly opposes the proposed relationship between ‘{}’ and ‘{}’.",label(x),label(y))};
 if chain.is_empty(){text}else{format!("{text} Source chain: {}.",chain.iter().cloned().collect::<Vec<_>>().join("; "))}
}
fn pair(events:&BTreeMap<String,Event>,edges:&[Edge],a:&str,b:&str,predicate:&str,work:&mut u64,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 let(Some(x),Some(y))=(events.get(a),events.get(b))else{return Ok(None);};if x.root!=y.root||a==b{return Ok(None);}
 let root=&x.root;let supports=direct(edges,root,predicate,a,b,false);let contrary=direct(edges,root,predicate,a,b,true);
 let (forward,f_complete)=if matches!(predicate,"event_before"|"event_reported_cause"){paths(edges,root,predicate,a,b,work,c)?}else{(vec![],true)};
 let (reverse,r_complete)=if predicate=="event_before"{paths(edges,root,predicate,b,a,work,c)?}else{(vec![],true)};
 let forward_proofs=forward.iter().map(|p|proof_path(p,edges,events,root,predicate)).collect::<Vec<_>>();let reverse_proofs=reverse.iter().map(|p|proof_path(p,edges,events,root,predicate)).collect::<Vec<_>>();
 let direct_positive=!supports.is_empty();let yes=direct_positive||predicate=="event_before"&&!forward.is_empty();let no=!contrary.is_empty()||predicate=="event_before"&&!reverse.is_empty();let contested_guard=forward_proofs.iter().any(|p|p["actualOpposingIntermediateRelationWitnesses"].as_array().is_some_and(|a|!a.is_empty()));
 if !yes&&!no&&forward.is_empty(){return Ok(None);}
 let state=if yes&&no||yes&&contested_guard{"contested"}else if yes{"source-supported"}else if no{"source-contrary"}else{"reported-explanatory-chain-only"};
 let chain=forward.iter().filter(|p|p.len()>1).map(|p|{let mut ids=vec![edges[p[0]].from.clone()];ids.extend(p.iter().map(|i|edges[*i].to.clone()));ids.iter().filter_map(|i|events.get(i)).map(label).collect::<Vec<_>>().join(" → ")}).collect::<BTreeSet<_>>();
 let surface=pair_surface(x,y,state,predicate,&chain);
 Ok(Some((json!({"actualOriginalSourceRoot":root,"actualExactSourceEventPair":named(&[a.into(),b.into()],events),"actualRequestedEventRelationship":predicate,"actualSupportingDirectOriginalSourceWitnesses":supports.iter().map(|e|&e.witness).collect::<Vec<_>>(),"actualContraryDirectOriginalSourceWitnesses":contrary.iter().map(|e|&e.witness).collect::<Vec<_>>(),"actualForwardExactSourceProofAlternatives":forward_proofs,"actualReverseStrictTemporalProofAlternatives":reverse_proofs,"actualSourceRelationState":state,"actualSourcePathSearchComplete":f_complete&&r_complete,"actualWorldOccurrenceEstablished":false,"causalIdentificationEstablished":false,"externalEffectsAuthorized":false}),surface)))
}
pub(super) fn answer_reading(s:&Interaction,reading:&Value,plan:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if s.evidence.is_empty(){return Ok(None);}let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let Some((_graph,rows))=super::source_rule_dialogue::current_source_proof_inventory(s,plan,&mut work,c)?else{return Ok(None);};
 let(events,edges)=collect(&rows,&mut work,c)?;if events.is_empty()||edges.is_empty(){return Ok(None);}
 let mut pairs=Vec::new();let mut text=BTreeSet::new();let mut alternatives=BTreeSet::new();
 if let Some(predicate)=reading["relation"].as_str().filter(|p|matches!(*p,"event_before"|"event_reported_cause"|"event_overlap"|"event_temporal_association"|"event_reported_contrast")){
  let left=events.iter().filter(|(_,e)|matches(e,&reading["left"])).map(|(id,_)|id.clone()).collect::<Vec<_>>();let right=events.iter().filter(|(_,e)|matches(e,&reading["right"])).map(|(id,_)|id.clone()).collect::<Vec<_>>();
  for a in &left{for b in &right{if !charge(&mut work,c)?{break;}if a==b||events[a].root!=events[b].root{continue;}alternatives.insert((a.clone(),b.clone()));if let Some((proof,surface))=pair(&events,&edges,a,b,predicate,&mut work,c)?{text.insert(surface);pairs.push(proof);}}}
 }else if let Some(inquiry)=reading["eventInquiry"].as_str(){
  let (predicate,incoming,outgoing)=match inquiry{"reported-explanation"=>("event_reported_cause",true,false),"reported-consequence"=>("event_reported_cause",false,true),"predecessors"=>("event_before",true,false),"successors"=>("event_before",false,true),"temporal-context"=>("event_before",true,true),"contemporaneous"=>("event_temporal_association",true,true),_=>return Ok(None)};
  for(a,e)in events.iter().filter(|(_,e)|matches(e,&reading["description"])){for(b,x)in &events{if !charge(&mut work,c)?{break;}if a==b||e.root!=x.root{continue;}
   for (left,right)in [(b,a,incoming),(a,b,outgoing)].into_iter().filter(|(_,_,enabled)|*enabled).map(|(a,b,_)|(a,b)){if let Some((proof,surface))=pair(&events,&edges,left,right,predicate,&mut work,c)?{alternatives.insert((left.clone(),right.clone()));text.insert(surface);pairs.push(proof);}}
  }}
 }
 if pairs.is_empty(){return Ok(None);}let unresolved=alternatives.len().saturating_sub(pairs.len());let complete=work>0&&pairs.iter().all(|p|p["actualSourcePathSearchComplete"]==true);
 let summary=if alternatives.len()>1||!complete||unresolved>0{"Separate source event bindings and unresolved alternatives remain distinct; no common physical occurrence is assumed."}else{"This is an attributed source event relationship, not independently verified occurrence or physical causation."};
 Ok(Some((json!({"schema":"asterion.control.ordinary-current-source-event-proof/1","actualOriginalNativeEventReading":reading,"actualSourceEventProofAlternatives":pairs,"actualSeparateSourceEventBindingCount":alternatives.len(),"actualUnresolvedSourceEventBindingCount":unresolved,"actualExaminedSourceEventProofSearchComplete":complete,"physicalIdentityOrCauseNotEstablished":true,"externalEffectsAuthorized":false}),format!("{} {}",text.into_iter().collect::<Vec<_>>().join(" "),summary))))
}
/// A compound native event question must use one coherent binding of its
/// source occurrences for every requested relationship. Group causes and
/// other non-pairwise original relations remain explicit unresolved scopes.
pub(super) fn answer_graph(s:&Interaction,reading:&Value,plan:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if s.evidence.is_empty()||reading["allOriginalSourceTokensCovered"]!=true||reading["originalSourceRelationsNotExpandedByAssumption"]!=true{return Ok(None);}
 let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let Some((_graph,rows))=super::source_rule_dialogue::current_source_proof_inventory(s,plan,&mut work,c)?else{return Ok(None);};let(events,edges)=collect(&rows,&mut work,c)?;
 let roots=events.values().map(|e|e.root.clone()).collect::<BTreeSet<_>>();let Some(nodes)=reading["eventNodes"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let Some(relations)=reading["relations"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let mut worlds=Vec::new();let mut text=BTreeSet::new();
 for root in roots{let mut mapping=BTreeMap::<u64,String>::new();let mut unresolved=Vec::new();for d in nodes{if !charge(&mut work,c)?{return Ok(None);}let Some(id)=d["sourceClauseRoot"].as_u64()else{return Ok(None);};
   let matches=events.iter().filter(|(_,e)|e.root==root&&matches(e,d)).map(|(id,_)|id.clone()).collect::<Vec<_>>();if matches.len()==1{mapping.insert(id,matches[0].clone());}else{unresolved.push(json!({"actualOriginalEventClauseId":id,"actualCompetingCurrentSourceEventCandidates":named(&matches,&events)}));}
  }
  let mut proofs=Vec::new();for relation in relations{if !charge(&mut work,c)?{return Ok(None);}let (Some(left),Some(right),Some(predicate))=(relation["leftClauseRoots"].as_array(),relation["rightClauseRoots"].as_array(),relation["relation"].as_str())else{continue;};
   if left.len()!=1||right.len()!=1||relation["groupRelationNotPairwise"]==true{unresolved.push(json!({"actualOriginalGroupedSourceRelationship":relation,"groupRelationNotExpandedToPairwise":true}));continue;}
   let (Some(a),Some(b))=(left[0].as_u64().and_then(|id|mapping.get(&id)),right[0].as_u64().and_then(|id|mapping.get(&id)))else{unresolved.push(json!({"actualOriginalSourceRelationship":relation,"state":"source-event-binding-unresolved"}));continue;};
   if let Some((proof,surface))=pair(&events,&edges,a,b,predicate,&mut work,c)?{text.insert(surface);proofs.push(proof);}else{unresolved.push(json!({"actualOriginalSourceRelationship":relation,"state":"source-relationship-not-established"}));}
  }
  if !proofs.is_empty(){worlds.push(json!({"actualOriginalSourceRoot":root,"actualJointSourceEventBinding":mapping,"actualSourceRelationshipProofs":proofs,"actualUnresolvedOriginalRelationOrReferenceScopes":unresolved,"actualEveryOriginalSourceRelationshipProved":unresolved.is_empty()&&proofs.iter().all(|p|p["actualSourcePathSearchComplete"]==true&&matches!(p["actualSourceRelationState"].as_str(),Some("source-supported"|"source-contrary"))),"worldTruthEstablished":false}));}
 }
 if worlds.is_empty(){return Ok(None);}
 let incomplete=worlds.iter().any(|w|w["actualEveryOriginalSourceRelationshipProved"]!=true);
 let summary=if incomplete{"Some original event or group-relation scopes remain unresolved. I have not merged different source event identities."}else{"The original source establishes or contradicts these event relationships as listed. They are not verified physical causation."};
 Ok(Some((json!({"schema":"asterion.control.ordinary-current-source-event-graph-proof/1","actualOriginalNativeEventGraph":reading,"actualJointSourceEventGraphAlternatives":worlds,"externalEffectsAuthorized":false,"worldTruthEstablished":false}),format!("{} {}",text.into_iter().collect::<Vec<_>>().join(" "),summary))))
}

/// Rebind original evidence against the current source-qualified inventory;
/// replay supplied paths in place. Reachability is used only to establish
/// missing first-edge coverage, not to regenerate proof chains or prose.
fn replay_path_set(events:&BTreeMap<String,Event>,edges:&[Edge],root:&str,predicate:&str,start:&str,goal:&str,proofs:&Value,work:&mut u64,c:&AtomicBool)->Result<Option<Vec<Vec<usize>>>,String>{
 let Some(rows)=proofs.as_array()else{return Ok(None);};let mut replayed=vec![];let mut outgoing=BTreeMap::<&str,Vec<usize>>::new();let mut incoming=BTreeMap::<&str,Vec<usize>>::new();
 for(i,e)in edges.iter().enumerate(){if !charge(work,c)?{return Ok(None);}if e.root==root&&e.predicate==predicate&&!e.negative{outgoing.entry(&e.from).or_default().push(i);incoming.entry(&e.to).or_default().push(i);}}
 let mut first=BTreeSet::new();for row in rows{let Some(nodes)=row["actualExactOrderedEventWitnesses"].as_array()else{return Ok(None);};let Some(witnesses)=row["actualOriginalEventRelationStepWitnesses"].as_array()else{return Ok(None);};if nodes.len()!=witnesses.len()+1||witnesses.is_empty(){return Ok(None);}let ids=nodes.iter().map(|n|n["actualSourceScopedEventTerm"].as_str().map(str::to_owned)).collect::<Option<Vec<_>>>();let Some(ids)=ids else{return Ok(None);};if ids.first().map(String::as_str)!=Some(start)||ids.last().map(String::as_str)!=Some(goal)||ids.iter().collect::<BTreeSet<_>>().len()!=ids.len(){return Ok(None);}let mut path=vec![];
  for(pair,witness)in ids.windows(2).zip(witnesses){if !charge(work,c)?{return Ok(None);}let possible=outgoing.get(pair[0].as_str()).into_iter().flatten().filter(|i|edges[**i].to==pair[1]&&edges[**i].witness==*witness).copied().collect::<Vec<_>>();let Some(index)=possible.into_iter().find(|i|!path.is_empty()||!first.contains(i))else{return Ok(None);};path.push(index);}
  if !first.insert(path[0])||proof_path(&path,edges,events,root,predicate)!=*row{return Ok(None);}replayed.push(path);
 }
 // Reverse reachability from the requested goal with the initial source
 // endpoint excluded proves which first transitions can yield an acyclic
 // path. The exact already-supplied witness path for each is retained.
 let mut reachable=BTreeSet::from([goal.to_owned()]);let mut frontier=VecDeque::from([goal.to_owned()]);while let Some(at)=frontier.pop_front(){if !charge(work,c)?{return Ok(None);}for &i in incoming.get(at.as_str()).into_iter().flatten(){let before=&edges[i].from;if before!=start&&reachable.insert(before.clone()){frontier.push_back(before.clone());}}}
 let expected=outgoing.get(start).into_iter().flatten().filter(|i|reachable.contains(&edges[**i].to)).copied().collect::<BTreeSet<_>>();if first!=expected{return Ok(None);}Ok(Some(replayed))
}
fn validate_pair(events:&BTreeMap<String,Event>,edges:&[Edge],a:&str,b:&str,predicate:&str,proof:&Value,work:&mut u64,c:&AtomicBool)->Result<Option<(String,bool)>,String>{
 let(Some(x),Some(y))=(events.get(a),events.get(b))else{return Ok(None);};if x.root!=y.root||a==b||proof["actualOriginalSourceRoot"]!=x.root||proof["actualRequestedEventRelationship"]!=predicate||proof["actualExactSourceEventPair"]!=json!(named(&[a.into(),b.into()],events))||proof["actualSourcePathSearchComplete"]!=true||proof["actualWorldOccurrenceEstablished"]!=false||proof["causalIdentificationEstablished"]!=false||proof["externalEffectsAuthorized"]!=false{return Ok(None);}
 let root=&x.root;let supports=direct(edges,root,predicate,a,b,false);let contrary=direct(edges,root,predicate,a,b,true);if proof["actualSupportingDirectOriginalSourceWitnesses"]!=json!(supports.iter().map(|e|&e.witness).collect::<Vec<_>>())||proof["actualContraryDirectOriginalSourceWitnesses"]!=json!(contrary.iter().map(|e|&e.witness).collect::<Vec<_>>()){return Ok(None);}
 let forward=if matches!(predicate,"event_before"|"event_reported_cause"){let Some(v)=replay_path_set(events,edges,root,predicate,a,b,&proof["actualForwardExactSourceProofAlternatives"],work,c)?else{return Ok(None);};v}else{if proof["actualForwardExactSourceProofAlternatives"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}vec![]};
 let reverse=if predicate=="event_before"{let Some(v)=replay_path_set(events,edges,root,predicate,b,a,&proof["actualReverseStrictTemporalProofAlternatives"],work,c)?else{return Ok(None);};v}else{if proof["actualReverseStrictTemporalProofAlternatives"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}vec![]};
 let yes=!supports.is_empty()||predicate=="event_before"&&!forward.is_empty();let no=!contrary.is_empty()||predicate=="event_before"&&!reverse.is_empty();let contested=proof["actualForwardExactSourceProofAlternatives"].as_array().into_iter().flatten().any(|r|r["actualOpposingIntermediateRelationWitnesses"].as_array().is_some_and(|v|!v.is_empty()));let state=if yes&&no||yes&&contested{"contested"}else if yes{"source-supported"}else if no{"source-contrary"}else if !forward.is_empty(){"reported-explanatory-chain-only"}else{return Ok(None);};if proof["actualSourceRelationState"]!=state{return Ok(None);}
 let chain=forward.iter().filter(|p|p.len()>1).map(|p|{let mut ids=vec![edges[p[0]].from.clone()];ids.extend(p.iter().map(|i|edges[*i].to.clone()));ids.iter().filter_map(|i|events.get(i)).map(label).collect::<Vec<_>>().join(" → ")}).collect::<BTreeSet<_>>();Ok(Some((pair_surface(x,y,state,predicate,&chain),matches!(state,"source-supported"|"source-contrary"))))
}
/// Reconstruct the original inquiry's full set of attributed relationship
/// alternatives from the current source inventory. A named relationship
/// answer and an open question about predecessors/explanations have
/// different proof shapes. Neither may stand in for the other.
fn validated_document_inquiry(s:&Interaction,reading:&Value,proof:&Value,events:&BTreeMap<String,Event>,edges:&[Edge],work:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(inquiry)=reading["eventInquiry"].as_str()else{return Ok(None);};let (predicate,incoming,outgoing)=match inquiry{"reported-explanation"=>("event_reported_cause",true,false),"reported-consequence"=>("event_reported_cause",false,true),"predecessors"=>("event_before",true,false),"successors"=>("event_before",false,true),"temporal-context"=>("event_before",true,true),"contemporaneous"=>("event_temporal_association",true,true),_=>return Ok(None)};
 if proof["schema"]!="asterion.control.ordinary-current-source-event-proof/1"||proof["actualOriginalNativeEventReading"]!=*reading||proof["actualExaminedSourceEventProofSearchComplete"]!=true||proof["physicalIdentityOrCauseNotEstablished"]!=true||proof["externalEffectsAuthorized"]!=false{return Ok(None);}
 let anchors=events.iter().filter(|(_,e)|matches(e,&reading["description"])).map(|(id,_)|id.clone()).collect::<BTreeSet<_>>();if anchors.is_empty(){return Ok(None);}
 let mut replayed=Vec::new();let mut alternatives=BTreeSet::new();let mut surfaces=BTreeSet::new();let mut atoms=Vec::new();let mut qualified=true;
 for a in &anchors{let e=&events[a];for(b,x)in events{if !charge(work,c)?{return Ok(None);}if a==b||e.root!=x.root{continue;}
  for(left,right)in [(b,a,incoming),(a,b,outgoing)].into_iter().filter(|(_,_,enabled)|*enabled).map(|(a,b,_)|(a,b)){
   if let Some((r,surface))=pair(events,edges,left,right,predicate,work,c)?{if r["actualSourcePathSearchComplete"]!=true{return Ok(None);}qualified&=r["actualSourceRelationState"]=="source-supported";alternatives.insert((left.clone(),right.clone()));surfaces.insert(surface.clone());atoms.push(Atom{predicate:predicate.into(),arguments:vec![json!(events[left].id),json!(events[right].id)],negative:false});replayed.push((r,surface));}
  }
 }}
 if *work==0||replayed.is_empty()||proof["actualSourceEventProofAlternatives"]!=json!(replayed.iter().map(|(r,_)|r).collect::<Vec<_>>())||proof["actualSeparateSourceEventBindingCount"]!=json!(alternatives.len())||proof["actualUnresolvedSourceEventBindingCount"]!=json!(alternatives.len().saturating_sub(replayed.len())){return Ok(None);}
 let summary=if alternatives.len()>1||alternatives.len()>replayed.len(){"Separate source event bindings and unresolved alternatives remain distinct; no common physical occurrence is assumed."}else{"This is an attributed source event relationship, not independently verified occurrence or physical causation."};let text=format!("{} {}",surfaces.into_iter().collect::<Vec<_>>().join(" "),summary);
 if !s.responses.iter().any(|r|r["text"]==text){return Ok(None);}
 let mut reports=Vec::new();for(mut row,surface)in replayed{row["actualScopeDeliveryText"]=json!(surface);row["actualScopeDeliverySha256"]=json!(asterion_store::persistence::hash(surface.as_bytes()));reports.push(row);}
 let complete=qualified&&anchors.len()==1&&reading["originalQuestionOperator"]["generalizationRequested"]!=true;
 Ok(Some(json!({"schema":"asterion.control.validated-native-original-event-result/1","actualSource":s.source,"actualOriginalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOffset":s.source_text_origin_offset,"actualProject":super::meaning_context::project_identity(s),"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalEventQueryAtoms":atoms,"actualVerifiedOriginalRelationReports":reports,"actualSourceMeaningProofKind":"current-attributed-document-event-inquiry","actualOriginalSemanticAndSourceScopeReplayed":true,"actualAllOriginalRelationProofsComplete":complete,"actualOriginalSourceScopeDeliveryText":text,"actualOriginalSourceScopeDeliverySha256":asterion_store::persistence::hash(text.as_bytes()),"actualRelationProofReceiptDigest":digest("control.validated-original-event-proof",&json!(reports))?,"actualCurrentSourceEvidenceInventoryRebound":true,"actualOriginalSourceAnchorCount":anchors.len(),"actualNoUnobservedSourceEventsAsserted":true,"actualGeneralizationOrFrequencyNotEstablished":true,"actualEventMeaningAttributedNotIndependentPhysicalObservation":true,"causalIdentificationEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false})))
}
/// The event dialogue caller has independently checked the original
/// request's structural graph and exact marker/source spans before this
/// source-inventory replay. This certificate describes source meaning only.
pub(super) fn validated_result(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if s.evidence.is_empty(){return Ok(None);}let mut work=grant["work"].as_u64().unwrap_or(0);if work==0{return Ok(None);}let Some((_graph,rows))=super::source_rule_dialogue::current_source_proof_inventory(s,None,&mut work,c)?else{return Ok(None);};let (events,edges)=collect(&rows,&mut work,c)?;if events.is_empty()||edges.is_empty()||work==0{return Ok(None);}
 if s.answers["actualOriginalSourceEventProof"].is_object()&&s.meaning["sourceEventReading"]["eventInquiry"].is_string(){return validated_document_inquiry(s,&s.meaning["sourceEventReading"],&s.answers["actualOriginalSourceEventProof"],&events,&edges,&mut work,c);}
 let mut surfaces=BTreeSet::<String>::new();let mut exact_pairs=vec![];let mut complete=true;let mut predicate_atoms=vec![];
 let (kind,proof,text)=if s.answers["actualOriginalSourceEventProof"].is_object(){
  let proof=&s.answers["actualOriginalSourceEventProof"];let reading=&s.meaning["sourceEventReading"];let Some(predicate)=reading["relation"].as_str()else{return Ok(None);};if proof["schema"]!="asterion.control.ordinary-current-source-event-proof/1"||proof["actualOriginalNativeEventReading"]!=*reading||proof["actualExaminedSourceEventProofSearchComplete"]!=true||proof["physicalIdentityOrCauseNotEstablished"]!=true||proof["externalEffectsAuthorized"]!=false{return Ok(None);}
  let left=events.iter().filter(|(_,e)|matches(e,&reading["left"])).map(|(i,_)|i).collect::<Vec<_>>();let right=events.iter().filter(|(_,e)|matches(e,&reading["right"])).map(|(i,_)|i).collect::<Vec<_>>();let mut expected=BTreeSet::new();for a in &left{for b in &right{if !charge(&mut work,c)?{return Ok(None);}if a!=b&&events[*a].root==events[*b].root{expected.insert((a.as_str().to_owned(),b.as_str().to_owned()));}}}
  let Some(reports)=proof["actualSourceEventProofAlternatives"].as_array()else{return Ok(None);};if reports.is_empty()||proof["actualSeparateSourceEventBindingCount"].as_u64()!=Some(expected.len()as u64)||proof["actualUnresolvedSourceEventBindingCount"].as_u64()!=Some(expected.len().saturating_sub(reports.len())as u64){return Ok(None);}let mut found=BTreeSet::new();
  for p in reports{let Some(pair)=p["actualExactSourceEventPair"].as_array()else{return Ok(None);};let [a,b]=pair.as_slice()else{return Ok(None);};let(Some(a),Some(b))=(a["actualSourceScopedEventTerm"].as_str(),b["actualSourceScopedEventTerm"].as_str())else{return Ok(None);};if !expected.contains(&(a.to_owned(),b.to_owned()))||!found.insert((a.to_owned(),b.to_owned())){return Ok(None);}let Some((surface,qualified))=validate_pair(&events,&edges,a,b,predicate,p,&mut work,c)?else{return Ok(None);};complete&=qualified;let mut verified=p.clone();verified["actualScopeDeliveryText"]=json!(surface);verified["actualScopeDeliverySha256"]=json!(asterion_store::persistence::hash(surface.as_bytes()));surfaces.insert(surface);exact_pairs.push(verified);predicate_atoms.push(Atom{predicate:predicate.into(),arguments:vec![json!(events[a].id),json!(events[b].id)],negative:false});}
  complete&=found==expected&&expected.len()==1;let summary=if expected.len()>1||found!=expected{"Separate source event bindings and unresolved alternatives remain distinct; no common physical occurrence is assumed."}else{"This is an attributed source event relationship, not independently verified occurrence or physical causation."};("current-attributed-document-event-pair",proof,format!("{} {}",surfaces.into_iter().collect::<Vec<_>>().join(" "),summary))
 }else{
  let proof=&s.answers["actualOriginalSourceEventGraphProof"];let reading=&s.meaning["sourceEventGraph"];if proof["schema"]!="asterion.control.ordinary-current-source-event-graph-proof/1"||proof["actualOriginalNativeEventGraph"]!=*reading||proof["worldTruthEstablished"]!=false||proof["externalEffectsAuthorized"]!=false{return Ok(None);}
  let Some(nodes)=reading["eventNodes"].as_array()else{return Ok(None);};let Some(relations)=reading["relations"].as_array()else{return Ok(None);};let Some(worlds)=proof["actualJointSourceEventGraphAlternatives"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let roots=events.values().map(|e|e.root.clone()).collect::<BTreeSet<_>>();let mut eligible=BTreeSet::new();let mut competing_joint_bindings=false;for root in &roots{let counts=nodes.iter().map(|d|events.values().filter(|e|&e.root==root&&matches(e,d)).count()).collect::<Vec<_>>();if counts.iter().all(|n|*n==1){eligible.insert(root.clone());}else if counts.iter().all(|n|*n>0){competing_joint_bindings=true;}}
  let mut seen=BTreeSet::new();for world in worlds{let Some(root)=world["actualOriginalSourceRoot"].as_str()else{return Ok(None);};if !seen.insert(root.to_owned())||!eligible.contains(root)||world["actualEveryOriginalSourceRelationshipProved"]!=true||world["actualUnresolvedOriginalRelationOrReferenceScopes"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}let mut mapping=BTreeMap::<u64,String>::new();for d in nodes{if !charge(&mut work,c)?{return Ok(None);}let Some(id)=d["sourceClauseRoot"].as_u64()else{return Ok(None);};let Some((key,_))=events.iter().find(|(_,e)|e.root==root&&matches(e,d))else{return Ok(None);};mapping.insert(id,key.clone());}if world["actualJointSourceEventBinding"]!=json!(mapping){return Ok(None);}let Some(reports)=world["actualSourceRelationshipProofs"].as_array()else{return Ok(None);};if reports.len()!=relations.len(){return Ok(None);}
   for (r,p)in relations.iter().zip(reports){let(Some(left),Some(right),Some(predicate))=(r["leftClauseRoots"].as_array(),r["rightClauseRoots"].as_array(),r["relation"].as_str())else{return Ok(None);};if left.len()!=1||right.len()!=1||r["groupRelationNotPairwise"]==true{return Ok(None);}let(Some(a),Some(b))=(left[0].as_u64().and_then(|i|mapping.get(&i)),right[0].as_u64().and_then(|i|mapping.get(&i)))else{return Ok(None);};let Some((surface,qualified))=validate_pair(&events,&edges,a,b,predicate,p,&mut work,c)?else{return Ok(None);};complete&=qualified;let mut verified=p.clone();verified["actualScopeDeliveryText"]=json!(surface);verified["actualScopeDeliverySha256"]=json!(asterion_store::persistence::hash(surface.as_bytes()));surfaces.insert(surface);exact_pairs.push(verified);predicate_atoms.push(Atom{predicate:predicate.into(),arguments:vec![json!(events[a].id),json!(events[b].id)],negative:false});}
  }
  complete&=seen==eligible&&seen.len()==1&&!competing_joint_bindings;let summary="The original source establishes or contradicts these event relationships as listed. They are not verified physical causation.";("current-attributed-document-connected-events",proof,format!("{} {}",surfaces.into_iter().collect::<Vec<_>>().join(" "),summary))
 };
 if work==0||!s.responses.iter().any(|r|r["text"]==text){return Ok(None);}Ok(Some(json!({"schema":"asterion.control.validated-native-original-event-result/1","actualSource":s.source,"actualOriginalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOffset":s.source_text_origin_offset,"actualProject":super::meaning_context::project_identity(s),"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalEventQueryAtoms":predicate_atoms,"actualVerifiedOriginalRelationReports":exact_pairs,"actualSourceMeaningProofKind":kind,"actualOriginalSemanticAndSourceScopeReplayed":true,"actualAllOriginalRelationProofsComplete":complete,"actualOriginalSourceScopeDeliveryText":text,"actualOriginalSourceScopeDeliverySha256":asterion_store::persistence::hash(text.as_bytes()),"actualRelationProofReceiptDigest":digest("control.validated-original-event-proof",&json!(exact_pairs))?,"actualCurrentSourceEvidenceInventoryRebound":true,"actualEventMeaningAttributedNotIndependentPhysicalObservation":true,"causalIdentificationEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false})))
}
