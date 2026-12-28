//! Native sparse discourse learning from explicit owner choices between
//! complete, independently grounded interpretations. This is a semantic
//! transition model, not next-token co-occurrence: labels contain an
//! abstract role/topology intervention, and every candidate still has to
//! replay its original graph. Qualification is evaluated across disjoint
//! original source cases, against the empirical role-only incumbent.
use super::*;
const FIELD:&str="sourceQualifiedContextualTransitionExperience";
const MODEL:&str="asterion.control.source-contextual-transition-experience/1";
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
struct Shape{role:String,context:String,abstract_context:String}
#[derive(Clone,Serialize,Deserialize)]
struct Case{schema:String,project:Value,language:String,source_roots:BTreeSet<String>,pins:BTreeMap<String,SourcePin>,selection_root:String,selection_sha:String,alternatives:Vec<Shape>,selected:usize}
fn key(v:&Value)->Result<String,String>{digest("control.source-contextual-transition-shape",v)}
fn shape(c:&Candidate)->Result<Shape,String>{
 let p=&c.projection;
 let roles=p.exact_role_changes.iter().map(|r|{let v=&r["actualOriginalRoleOccurrence"];json!([v["atom_ordinal"],v["role"],v["mode"],v["value_path"],v["whole_scoped_operand"]])}).collect::<Vec<_>>();
 let role=key(&json!([p.original_force,p.replacement.role_type,roles,c.native_executable,c.parallel_question_projection]))?;
 // Keep meaning-bearing predicate identities and scoped grammatical roles,
 // but do not learn entity names, answer values or utterance wording.
 let predicates=p.original_atoms.iter().map(|a|{
  if a.predicate=="source_scoped_predication"{json!([a.predicate,a.arguments.first().and_then(|v|v.get("lemma")),a.negative])}
  else{json!([a.predicate,a.arguments.len(),a.negative])}
 }).collect::<Vec<_>>();
 let context=key(&json!([p.original_force,predicates,p.original_topology.iter().map(|r|r["originalExpression"]["kind"].clone()).collect::<Vec<_>>(),p.replacement.role_type,c.fragment["actualOriginalLanguage"],c.prior.language]))?;
 let abstract_context=key(&json!([p.original_force,p.original_atoms.iter().map(|a|if a.predicate=="source_scoped_predication"{let frame=a.arguments.get(1).unwrap_or(&Value::Null);json!([a.negative,frame["roles"].as_array().into_iter().flatten().map(|r|json!([r["role"],r["operand"]["mode"],r["case"]])).collect::<Vec<_>>(),frame["scope"].as_array().into_iter().flatten().map(|r|json!([r["kind"],r["operator"],r["negative"]])).collect::<Vec<_>>()])}else{json!([a.arguments.len(),a.negative,a.arguments.iter().map(|arg|if arg.get("var").is_some(){"variable"}else if arg.is_number(){"number"}else if arg.is_object(){"structured"}else if arg.is_array(){"group"}else{"entity-or-literal"}).collect::<Vec<_>>()])}).collect::<Vec<_>>(),p.original_topology.iter().map(|r|r["originalExpression"]["kind"].clone()).collect::<Vec<_>>(),p.replacement.role_type,c.fragment["actualOriginalLanguage"],c.prior.language]))?;
 Ok(Shape{role,context,abstract_context})
}
fn choice_shape(row:&Value)->Result<Option<Shape>,String>{
 let primary=shape(&decode::<Candidate>(&row["candidate"],"original independently available contextual choice")?)?;
 for alternative in row["actualEquivalentContextTemplateReadings"].as_array().into_iter().flatten(){if shape(&decode::<Candidate>(alternative,"equivalent contextual choice")?)?!=primary{return Ok(None);}}
 Ok(Some(primary))
}
fn valid(s:&Interaction,g:&MeaningGraph,row:&Case)->bool{
 row.schema==MODEL&&row.project==json!(super::super::super::meaning_context::project_identity(s))&&row.alternatives.len()>1&&row.selected<row.alternatives.len()&&row.source_roots.contains(&row.selection_root)&&row.pins.iter().all(|(id,pin)|g.sources.get(id)==Some(pin)&&row.source_roots.contains(&pin.root))&&g.sources.values().any(|pin|pin.modality==Modality::OwnerUtterance&&pin.root==row.selection_root&&pin.sha256.as_deref()==Some(row.selection_sha.as_str()))
}
fn rows(s:&Interaction)->Vec<Case>{s.discourse[FIELD].as_array().into_iter().flatten().filter_map(|row|{let body=&row["body"];if row["digest"].as_str()!=digest("control.source-contextual-transition-experience",body).ok().as_deref(){return None;}serde_json::from_value(body.clone()).ok()}).collect()}
fn seal(row:&Case)->Result<Value,String>{let v=json!(row);Ok(json!({"body":v,"digest":digest("control.source-contextual-transition-experience",&v)?}))}
pub(super) fn observe(s:&mut Interaction,g:&MeaningGraph,choices:&[Value],i:usize,old_pin:&SourcePin)->Result<(),String>{
 // The answer to a displayed clarification is direct supervision only for
 // that original ambiguous interpretation, not truth or action authority.
 if !registered_utterance(&s.source)||choices.len()<2||i>=choices.len(){return Ok(());}let selected=decode::<Candidate>(&choices[i]["candidate"],"owner-selected original source meaning")?;if !selected.native_executable||!selected.projection.revalidate_native(g)?{return Ok(());}
 let Some(language)=selected.fragment["actualOriginalLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))else{return Ok(());};if choices.iter().flat_map(|v|std::iter::once(&v["candidate"]).chain(v["actualEquivalentContextTemplateReadings"].as_array().into_iter().flatten())).any(|v|v["fragment"]["actualOriginalLanguage"].as_str()!=Some(language)){return Ok(());}
 let mut pins=BTreeMap::new();let mut alternatives=vec![];
 for row in choices{let c=decode::<Candidate>(&row["candidate"],"original independently available contextual choice")?;if !prior_valid(s,g,&c){return Ok(());}let Some(label)=choice_shape(row)?else{return Ok(());};alternatives.push(label);
  for candidate in std::iter::once(c).chain(row["actualEquivalentContextTemplateReadings"].as_array().into_iter().flatten().map(|r|decode::<Candidate>(r,"equivalent contextual choice")).collect::<Result<Vec<_>,_>>()?.into_iter()){if !prior_valid(s,g,&candidate){return Ok(());}let anchors=context_retrieval::anchor_pins(&candidate.prior);for id in candidate.projection.source_pins.iter().chain(std::iter::once(&candidate.prior.source_pin)).chain(anchors.iter()){let Some(pin)=g.sources.get(id)else{return Ok(());};pins.insert(id.clone(),pin.clone());}}
 }
 for (id,pin) in &g.sources{if pin==old_pin{pins.insert(id.clone(),pin.clone());}}
 let mut source_roots=pins.values().map(|p|p.root.clone()).collect::<BTreeSet<_>>();source_roots.insert(s.source.clone());
 let case=Case{schema:MODEL.into(),project:json!(super::super::super::meaning_context::project_identity(s)),language:language.into(),source_roots,pins,selection_root:s.source.clone(),selection_sha:asterion_store::persistence::hash(s.text.as_bytes()),alternatives,selected:i};
 let mut learned=rows(s);learned.retain(|v|v.selection_root!=case.selection_root);learned.push(case);s.discourse[FIELD]=json!(learned.iter().map(seal).collect::<Result<Vec<_>,_>>()?);Ok(())
}
fn disjoint(a:&Case,b:&Case)->bool{
 a.source_roots.is_disjoint(&b.source_roots)&&a.selection_sha!=b.selection_sha&&!a.pins.values().filter_map(|v|v.sha256.as_ref()).any(|sha|b.pins.values().any(|p|p.sha256.as_ref()==Some(sha)))
}
fn counts<'a>(rows:impl Iterator<Item=&'a Case>,choice:&Shape,level:u8)->(u64,u64){
 let(mut yes,mut total)=(0,0);
 for row in rows{
  let same=|v:&Shape|v.role==choice.role&&(level==0||level==1&&v.abstract_context==choice.abstract_context||level==2&&v.context==choice.context);
  if row.alternatives.iter().filter(|v|same(v)).count()!=1{continue;}total+=1;if same(&row.alternatives[row.selected]){yes+=1;}
 }(yes,total)
}
fn predict_level(rows:&[&Case],options:&[Shape],level:u8)->Option<(usize,Vec<Value>)>{
 let mut best:Option<(usize,u64,u64)>=None;let mut tie=false;let mut scores=vec![];
 for (i,candidate) in options.iter().enumerate(){let (yes,total)=counts(rows.iter().copied(),candidate,level);scores.push(json!({"actualObservedSelectionCount":yes,"actualAvailableRoleCount":total,"roleShape":candidate.role,"contextShape":candidate.context,"abstractContextShape":candidate.abstract_context,"actualLearnedContextLevel":level}));if total<2{return None;}let ratio_cmp=best.map(|(_,y,t)|(u128::from(yes)*u128::from(t)).cmp(&(u128::from(y)*u128::from(total))));match ratio_cmp{None|Some(std::cmp::Ordering::Greater)=>{best=Some((i,yes,total));tie=false;},Some(std::cmp::Ordering::Equal)=>tie=true,_=>{}}}
 if tie{return None;}let(i,yes,total)=best?;if yes==0||total<2{return None;}Some((i,scores))
}
fn predict(rows:&[&Case],options:&[Shape],contextual:bool)->Option<(usize,Vec<Value>)>{if contextual{predict_level(rows,options,2).or_else(||predict_level(rows,options,1))}else{predict_level(rows,options,0)}}
/// Return a preference only when source-disjoint, same-language replay
/// improves upon empirical role-only prediction on all eligible historical
/// choices as well as having independent current support. This never prunes
/// an actual competing current interpretation.
pub(super) fn preference(s:&Interaction,g:&MeaningGraph,choices:&[Value],available:u64,memory:u64)->Result<Option<(usize,Value)>,String>{
 let bytes=crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?;if bytes.saturating_mul(8)>memory||bytes>available.saturating_mul(32){return Ok(None);}
 let Some(options)=choices.iter().map(choice_shape).collect::<Result<Option<Vec<_>>,String>>()?else{return Ok(None);};
 let current_roots=choices.iter().flat_map(|v|std::iter::once(&v["candidate"]).chain(v["actualEquivalentContextTemplateReadings"].as_array().into_iter().flatten())).flat_map(|v|v["projection"]["source_pins"].as_array().into_iter().flatten().filter_map(Value::as_str)).filter_map(|id|g.sources.get(id)).collect::<Vec<_>>();
 let Some(current_language)=choices.first().and_then(|v|v["candidate"]["fragment"]["actualOriginalLanguage"].as_str()).filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))else{return Ok(None);};if choices.iter().flat_map(|v|std::iter::once(&v["candidate"]).chain(v["actualEquivalentContextTemplateReadings"].as_array().into_iter().flatten())).any(|v|v["fragment"]["actualOriginalLanguage"].as_str()!=Some(current_language)){return Ok(None);}
 let current_sha=asterion_store::persistence::hash(s.text.as_bytes());let all=rows(s);let rows=all.iter().filter(|r|r.selection_sha!=current_sha&&!r.pins.values().any(|p|p.sha256.as_deref()==Some(current_sha.as_str()))&&valid(s,g,r)&&r.language==current_language&&!r.source_roots.contains(&s.source)&&current_roots.iter().all(|p|!r.source_roots.contains(&p.root)&&p.sha256.as_ref().is_none_or(|sha|!r.pins.values().any(|q|q.sha256.as_ref()==Some(sha))))).collect::<Vec<_>>();
 // Pairwise source dependency checks and the entire independent replay must
 // fit the remaining grant; do not silently qualify a favorable subset.
 let size=rows.len()as u64;let width=rows.iter().map(|v|v.alternatives.len()as u64).max().unwrap_or(0).max(options.len()as u64);
 let work=(bytes/32).saturating_add(size.saturating_mul(size).saturating_mul(width).saturating_mul(width).saturating_mul(8));if size<3||work>available{return Ok(None);}
 // Collapse correlated source cases before any evidence counts. Multiple
 // owner selections depending on one original source are not independent.
 let mut parent=(0..rows.len()).collect::<Vec<_>>();fn find(parent:&[usize],mut i:usize)->usize{while parent[i]!=i{i=parent[i];}i}
 for i in 0..rows.len(){for j in 0..i{if !disjoint(rows[i],rows[j]){let a=find(&parent,i);let b=find(&parent,j);if a!=b{parent[a]=b;}}}}
 let mut members=BTreeMap::<usize,Vec<&Case>>::new();for(i,row)in rows.iter().enumerate(){members.entry(find(&parent,i)).or_default().push(*row);}
 let mut independent=vec![];for component in members.into_values(){if component.len()==1{independent.push(component[0]);}}
 if independent.len()<3{return Ok(None);}let mut comparison=vec![];let(mut correct,mut baseline)=(0usize,0usize);
 for(i,held)in independent.iter().enumerate(){let fit=independent.iter().enumerate().filter_map(|(j,r)|(i!=j).then_some(*r)).collect::<Vec<_>>();
  let contextual=predict(&fit,&held.alternatives,true).map(|p|p.0);let empirical=predict(&fit,&held.alternatives,false).map(|p|p.0);correct+=(contextual==Some(held.selected))as usize;baseline+=(empirical==Some(held.selected))as usize;
  comparison.push(json!({"actualIndependentHeldOwnerSelectionSource":held.selection_root,"actualOriginalSelectionOrdinal":held.selected+1,"actualContextPredictionOrdinal":contextual.map(|i|i+1),"actualEmpiricalRolePredictionOrdinal":empirical.map(|i|i+1)}));
 }
 if correct!=independent.len()||correct<=baseline{return Ok(None);}
 let Some((preferred,scores))=predict(&independent,&options,true)else{return Ok(None);};
 Ok(Some((preferred,json!({"schema":"asterion.control.native-source-qualified-semantic-transition-proposal/1","actualLanguage":current_language,"actualConservativeWorkCharge":work,"actualIndependentSourceCount":independent.len(),"actualContextualCorrect":correct,"actualEmpiricalRoleCorrect":baseline,"actualIndependentChoiceReplay":comparison,"actualCurrentRoleTransitionScores":scores,"actualPreferredOriginalChoiceOrdinal":preferred+1,"actualCurrentProposalNotAnIndependentSemanticProof":true,"actualAllCompetingOriginalChoicesRetained":true,"actualPreferenceNotProofOfCurrentMeaning":true,"externalEffectsAuthorized":false}))))
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).into_iter().flat_map(|r|r.source_roots).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r.source_roots.is_disjoint(removed)).filter_map(|r|seal(&r).ok()).collect::<Vec<_>>())}
