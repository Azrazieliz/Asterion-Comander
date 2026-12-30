//! Induce reusable anonymous constituent precedence from independently
//! replayed native grammar across different source-qualified structures.
//! No sentence, predicate spelling, entity, answer token or lexical value is
//! retained or copied. Precedence transfers only as a candidate ordering;
//! independent full native semantic replay remains the admission criterion.
use super::*;

pub(super) fn anonymous_role(raw:&str)->String{
 let tag=raw.split(':').next().unwrap_or("");
 if !tag.is_empty()&&tag.bytes().all(|b|b.is_ascii_alphabetic()||b==b'-'||b==b'_'){tag.into()}else{"source-unspecified-grammatical-role".into()}
}
fn descriptor(category:&str,kind:&str,role:&str)->String{json!([category,anonymous_role(kind),anonymous_role(role)]).to_string()}
pub(super) fn topology(p:&Program)->Value{
 json!(p.groups.iter().map(|g|{
  let children=g.parts.iter().enumerate().map(|(slot,part)|{
   let d=match part{Part::Leaf(i)=>{let l=&p.leaves[*i];descriptor("leaf",&l.kind,if l.grammar_role.is_empty(){&l.kind}else{&l.grammar_role})},Part::Group(i)=>{let child=&p.groups[*i];descriptor("group",&child.kind,if child.grammar_role.is_empty(){&child.kind}else{&child.grammar_role})}};
   json!({"occurrence":slot,"originalPart":part,"anonymousChildRole":d})
  }).collect::<Vec<_>>();
  json!({"groupKind":g.kind,"relativeGrammarRole":anonymous_role(if g.grammar_role.is_empty(){&g.kind}else{&g.grammar_role}),"permutable":g.permutable,"children":children})
 }).collect::<Vec<_>>())
}
fn legacy(shape:&Value)->Option<Value>{
 let groups=shape["constituentTopology"].as_array()?;let leaves=shape["leafRoleKinds"].as_array()?;
 let mut output=vec![];
 for g in groups{
  let kind=g["kind"].as_str()?;let mut children=vec![];
  for (slot,part) in g["parts"].as_array()?.iter().enumerate(){
   let index=usize::try_from(part["index"].as_u64()?).ok()?;
   let (category,k)=match part["kind"].as_str()?{"leaf"=>("leaf",leaves.get(index)?.as_str()?),"group"=>("group",groups.get(index)?["kind"].as_str()?),_=>return None};
   let role=if kind=="original-composed-clause"&&category=="leaf"{match k{"canonical-predicate-lemma"=>"predicate","finite-grammatical-support"=>"finite-auxiliary","negative-scope-marker"=>"negative","source-particle"=>"particle",_=>k}}else{k};
   children.push(json!({"occurrence":slot,"originalPart":part,"anonymousChildRole":descriptor(category,k,role)}));
  }
  output.push(json!({"groupKind":kind,"relativeGrammarRole":anonymous_role(kind),"permutable":g["permutable"],"children":children}));
 }
 Some(json!(output))
}
fn valid_role_descriptor(raw:&str,part:&Value)->bool{
 let Ok(values)=serde_json::from_str::<Vec<String>>(raw)else{return false;};let [category,kind,role]=values.as_slice()else{return false;};
 part["kind"]==*category&&kind==&anonymous_role(kind)&&role==&anonymous_role(role)
}
pub(super) fn valid_topology(shape:&Value,new:&Value)->bool{
 let Some(groups)=shape["constituentTopology"].as_array()else{return false;};let Some(t)=new.as_array().filter(|v|v.len()==groups.len())else{return false;};
 for (g,r) in groups.iter().zip(t){
  if g["kind"]!=r["groupKind"]||g["permutable"]!=r["permutable"]||r["relativeGrammarRole"].as_str().is_none_or(|v|v!=anonymous_role(v)){return false;}
  let Some(parts)=g["parts"].as_array()else{return false;};let Some(children)=r["children"].as_array().filter(|v|v.len()==parts.len())else{return false;};
  if children.iter().zip(parts).enumerate().any(|(i,(child,part))|child["occurrence"]!=json!(i)||child["originalPart"]!=*part||child["anonymousChildRole"].as_str().is_none_or(|d|!valid_role_descriptor(d,part))){return false;}
 }
 true
}
pub(super) fn context_key(shape:&Value)->Result<String,String>{
 // This is a shared morphological context, not a whole sentence shape.
 // New role counts, modifiers, lexical values and embedded structures are
 // deliberately absent; competing word order is still independently tested.
 digest("control.productive-native-constituent-order-context",&json!([shape["language"],shape["grammarRevision"],shape["sourceInventoryRevision"],shape["queryScope"],shape["negative"],shape["tenseAlternatives"],shape["aspectAlternatives"],shape["actualFiniteRootMood"]]))
}
fn group_key(group:&Value)->String{json!([group["groupKind"],group["relativeGrammarRole"]]).to_string()}
type Pair=(String,String,String);
#[derive(Default)]
struct Vote<'a>{forward:Vec<&'a Value>,reverse:Vec<&'a Value>,interleaved:Vec<&'a Value>}
fn disjoint(a:&Value,b:&Value)->bool{
 if a["originalSource"]==b["originalSource"]||a["originalSourceTextSha256"]==b["originalSourceTextSha256"]||a["shapeDigest"]==b["shapeDigest"]{return false;}
 let roots=a["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();!roots.is_empty()&&b["sourceRoots"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().filter_map(Value::as_str).all(|s|!roots.contains(s)))
}
fn observation(row:&Value)->Value{json!({"actualOriginalGrammarOrderSource":row["originalSource"],"actualOriginalGrammarOrderSourceSha256":row["originalSourceTextSha256"],"actualIndependentAnonymousShape":row["shapeDigest"],"actualPriorFullReplayDigest":row["actualPriorIndependentFullReplayDigest"],"actualOriginalOrderObservationDigest":row["digest"],"actualSourceRoots":row["sourceRoots"]})}
fn add_unique<'a>(rows:&mut Vec<&'a Value>,row:&'a Value){if !rows.iter().any(|v|v["digest"]==row["digest"]){rows.push(row);}}
fn charge(remaining:&mut u64,c:&AtomicBool)->bool{if *remaining==0||c.load(Ordering::Acquire){false}else{*remaining-=1;true}}
fn qualified_pair<'a>(rows:&[&'a Value],remaining:&mut u64,c:&AtomicBool)->Option<(&'a Value,&'a Value)>{
 for (i,a) in rows.iter().enumerate(){for b in rows.iter().skip(i+1){if !charge(remaining,c){return None;}if disjoint(a,b){return Some((*a,*b));}}}None
}
fn topological(n:usize,edges:&BTreeSet<(usize,usize)>)->Option<Vec<usize>>{
 let mut count=vec![0usize;n];let mut out=vec![Vec::<usize>::new();n];
 for &(a,b) in edges{if a>=n||b>=n||a==b{return None;}count[b]+=1;out[a].push(b);}
 let mut ready=(0..n).filter(|i|count[*i]==0).collect::<BTreeSet<_>>();let mut order=vec![];
 while let Some(i)=ready.pop_first(){order.push(i);for &j in &out[i]{count[j]=count[j].checked_sub(1)?;if count[j]==0{ready.insert(j);}}}
 (order.len()==n).then_some(order)
}
pub(super) fn proposals(s:&Interaction,p:&Program,donors:&[&Value],memory:u64,remaining:&mut u64,c:&AtomicBool)->Result<Vec<(State,Value)>,String>{
 let current=topology(p);let current_shape=super::shape(p);let ctx=context_key(&current_shape)?;let mut votes=BTreeMap::<Pair,Vote>::new();let mut approximate_memory=0u64;let mut consulted=BTreeSet::<String>::new();let mut incomplete=false;
 let donor_allowance=remaining.saturating_mul(2)/3;let mut donor_work=donor_allowance;
 'donors:for row in donors{
  if !charge(&mut donor_work,c){incomplete=true;break;}
  if row["originalSource"]==s.source||row["originalSourceTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes())||context_key(&row["anonymousStructuralShape"])?!=ctx{continue;}
  let topo=if valid_topology(&row["anonymousStructuralShape"],&row["actualAnonymousProductiveConstituentTopology"]){row["actualAnonymousProductiveConstituentTopology"].clone()}else{let Some(v)=legacy(&row["anonymousStructuralShape"])else{continue;};v};
  let Some(groups)=topo.as_array()else{continue;};let Ok(orders)=decode::<Vec<Vec<usize>>>(&row["actualPreviouslyVerifiedConstituentOrder"],"source constituent precedent observation")else{continue;};if orders.len()!=groups.len(){continue;}
  let mut valid=true;for(g,order)in groups.iter().zip(&orders){let n=g["children"].as_array().map_or(0,Vec::len);if order.len()!=n||order.iter().copied().collect::<BTreeSet<_>>()!=(0..n).collect(){valid=false;break;}}
  if !valid{continue;}
  if let Some(id)=row["digest"].as_str(){consulted.insert(id.into());}
  for (group,order) in groups.iter().zip(&orders){
   if group["permutable"]!=true{continue;}
   let Some(children)=group["children"].as_array()else{continue;};let key=group_key(group);let mut ranges=BTreeMap::<String,(usize,usize)>::new();
   for (position,&occurrence) in order.iter().enumerate(){if !charge(&mut donor_work,c){incomplete=true;break 'donors;}let Some(role)=children[occurrence]["anonymousChildRole"].as_str()else{continue;};ranges.entry(role.into()).and_modify(|r|r.1=position).or_insert((position,position));}
   let roles=ranges.iter().collect::<Vec<_>>();
   for i in 0..roles.len(){for j in i+1..roles.len(){
    if !charge(&mut donor_work,c){incomplete=true;break 'donors;}
    let (a,ar)=roles[i];let (b,br)=roles[j];let pair=(key.clone(),a.clone(),b.clone());
    approximate_memory=approximate_memory.saturating_add(32+key.len()as u64+a.len()as u64+b.len()as u64);
    if approximate_memory>memory/8{incomplete=true;break 'donors;}
    let vote=votes.entry(pair).or_default();if ar.1<br.0{add_unique(&mut vote.forward,row);}else if br.1<ar.0{add_unique(&mut vote.reverse,row);}else{add_unique(&mut vote.interleaved,row);}
   }}
  }
 }
 *remaining=remaining.saturating_sub(donor_allowance.saturating_sub(donor_work));
 let mut chosen=Vec::<(usize,Vec<usize>,Value)>::new();
 for (gi,group) in current.as_array().into_iter().flatten().enumerate(){
  if group["permutable"]!=true{continue;};let Some(children)=group["children"].as_array()else{continue;};let key=group_key(group);let mut positions=BTreeMap::<String,Vec<usize>>::new();
  for (i,row) in children.iter().enumerate(){if let Some(role)=row["anonymousChildRole"].as_str(){positions.entry(role.into()).or_default().push(i);}}
  let roles=positions.keys().cloned().collect::<Vec<_>>();let mut edges=BTreeSet::<(usize,usize)>::new();let mut proof=vec![];let mut competing=vec![];
  'pairs:for i in 0..roles.len(){for j in i+1..roles.len(){
   if !charge(remaining,c){incomplete=true;break 'pairs;}
   let Some(vote)=votes.get(&(key.clone(),roles[i].clone(),roles[j].clone()))else{continue;};
   if !vote.interleaved.is_empty()||!vote.forward.is_empty()&&!vote.reverse.is_empty(){competing.push(json!({"actualCompetingRoleClasses":[roles[i],roles[j]],"forwardSourceCount":vote.forward.len(),"reverseSourceCount":vote.reverse.len(),"interleavedSourceCount":vote.interleaved.len(),"noFixedPrecedenceInferred":true}));continue;}
   let (before,after,rows)=if !vote.forward.is_empty(){(&roles[i],&roles[j],&vote.forward)}else{(&roles[j],&roles[i],&vote.reverse)};
   let Some((a,b))=qualified_pair(rows,remaining,c)else{continue;};let mut proposed=vec![];
   for &left in &positions[before]{for &right in &positions[after]{if !charge(remaining,c){incomplete=true;break 'pairs;}proposed.push((left,right));}}
   edges.extend(proposed.iter().copied());proof.push(json!({"actualProductivePrecedenceBefore":before,"actualProductivePrecedenceAfter":after,"actualTargetRoleOccurrenceEdges":proposed,"actualIndependentSourceObservations":[observation(a),observation(b)],"actualDistinctSourceShapes":true,"actualSourceDisjoint":true,"actualProposedNotMandatoryGrammarRule":true}));
  }}
  if proof.is_empty(){continue;}
  let Some(order)=topological(children.len(),&edges)else{continue;};if order.iter().copied().eq(0..children.len()){continue;}
  chosen.push((gi,order,json!({"actualTargetConstituentGroup":gi,"actualTransferredIndependentPrecedence":proof,"actualCompetingSourceOrderObservations":competing,"actualAllTargetRoleOccurrencesPreserved":true})));
 }
 if chosen.is_empty(){return Ok(vec![]);}
 let preferred=p.groups.iter().map(|g|(0..g.parts.len()).collect::<Vec<_>>()).collect::<Vec<_>>();
 let mut result=Vec::new();let mut seen=BTreeSet::new();let mut used=0u64;
 // One coherent combination of locally induced orders, then each separate
 // locale as an alternative. No exponential cross product or factorial
 // enumeration is used for these transfer proposals; the incumbent native
 // fallback search remains independent and retains every unexplored form.
 let mut combinations=vec![chosen.iter().collect::<Vec<_>>()];if chosen.len()>1{combinations.extend(chosen.iter().map(|r|vec![r]));}
 for selected in combinations{
  if !charge(remaining,c){incomplete=true;break;}
  let mut order=preferred.clone();let mut proofs=vec![];
  for row in selected{order[row.0]=row.1.clone();proofs.push(row.2.clone());}
  if !seen.insert(order.clone()){continue;}
  let state=State{lexical:vec![0;p.leaves.len()],orders:order,first_axis:0};if !super::super::valid_state(p,&state){continue;}
  let receipt=json!({"actualProductiveConstituentOrderTransfer":true,"actualInducedConstituentPrecedenceProposals":proofs,"actualOriginalScopedGrammarContext":ctx,"actualIndependentSourceOrdersConsulted":consulted,"actualIncompleteOptionalDonorSearch":incomplete||*remaining==0,"actualNoFixedOriginalWholeShapeRequired":true,"actualRepeatedConstituentOccurrencesNotUnified":true,"actualNewFullNativeMeaningReplayRequired":true,"actualNoGrammarSearchSpacePruned":true,"externalEffectsAuthorized":false});
  let extent=crate::cognition::workspace::serialized_extent(&state)?.saturating_add(crate::cognition::workspace::serialized_extent(&receipt)?).saturating_mul(8);if used.saturating_add(extent)>memory/8{break;}used=used.saturating_add(extent);result.push((state,receipt));
 }
 Ok(result)
}
