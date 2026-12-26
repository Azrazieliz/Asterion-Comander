//! Native relational structure mapping over actual source observations.
//! Entity correspondences and relation correspondences are discovered
//! together from connected graphs, rather than copying an answer from a
//! similar word. Case outcomes are excluded from formation and independently
//! held-out source cases test the proposed transfer.
use super::*;
const MAX_FACTS:usize=512;
const MAX_CASES:usize=32;
#[derive(Clone)]
struct Edge{a:String,b:String,predicate:String,negative:bool,id:String,sources:BTreeSet<String>}
#[derive(Clone,Default)]
struct Mapping{entities:BTreeMap<String,String>,relations:BTreeMap<String,String>,matched:Vec<(usize,usize)>,score:i32}
fn source_edges(s:&Interaction)->Vec<Edge>{
 let mut out=vec![];let mut seen=BTreeSet::new();let eligible=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.atom.arguments.len()==2&&!f.atom.predicate.starts_with("event_")).take(MAX_FACTS).collect::<Vec<_>>();let actual=eligible.iter().map(|f|f.atom.key()).collect::<BTreeSet<_>>();
 for f in eligible{
  let [a,b]=f.atom.arguments.as_slice()else{continue;};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{continue;};
  if a==b||f.sources.is_empty()||actual.contains(&f.atom.opposite().key())||!seen.insert(f.atom.key()){continue;}
  // Retained bases can be defeated by derived negative evidence too. A
  // surface assertion alone is not an unambiguous observation for transfer.
  if !s.knowledge.query(&f.atom,s.time).ok().is_some_and(|r|r["status"]=="supported"){continue;}
  out.push(Edge{a:a.into(),b:b.into(),predicate:f.atom.predicate.clone(),negative:f.atom.negative,id:f.id.clone(),sources:f.sources.iter().cloned().collect()});
 }out
}
fn incident(e:&Edge,at:&str)->bool{e.a==at||e.b==at}
fn component(edges:&[Edge],anchor:&str,exclude:Option<&str>)->Vec<usize>{
 let mut nodes=BTreeSet::from([anchor.to_owned()]);let mut result=BTreeSet::new();
 for _ in 0..3{let old=nodes.clone();for(i,e)in edges.iter().enumerate(){if exclude==Some(e.predicate.as_str())||result.len()>=24{continue;}if old.contains(&e.a)||old.contains(&e.b){result.insert(i);nodes.insert(e.a.clone());nodes.insert(e.b.clone());}}if old==nodes{break;}}
 result.into_iter().collect()
}
fn bind(map:&mut BTreeMap<String,String>,source:&str,target:&str)->bool{
 if let Some(v)=map.get(source){return v==target;}if map.values().any(|v|v==target){return false;}map.insert(source.into(),target.into());true
}
fn extend(base:&Mapping,a:&Edge,b:&Edge,ai:usize,bi:usize)->Option<Mapping>{
 if a.negative!=b.negative||base.matched.iter().any(|(i,j)|*i==ai||*j==bi){return None;}
 // At least one already mapped participant must connect each added edge
 // to the current correspondence graph. No disconnected feature bag.
 if !base.entities.contains_key(&a.a)&&!base.entities.contains_key(&a.b){return None;}
 let mut next=base.clone();if !bind(&mut next.entities,&a.a,&b.a)||!bind(&mut next.entities,&a.b,&b.b)||!bind(&mut next.relations,&a.predicate,&b.predicate){return None;}
 let exact=if a.predicate==b.predicate{3}else{0};let shared=if a.a==b.a||a.b==b.b{1}else{0};
 next.score+=5+exact+shared;next.matched.push((ai,bi));Some(next)
}
fn mapping_key(m:&Mapping)->String{let mut edges=m.matched.clone();edges.sort_unstable();json!([m.entities,m.relations,edges]).to_string()}
fn align(edges:&[Edge],source:&str,target:&str,exclude:Option<&str>,budget:&mut u64,cancel:&AtomicBool)->Vec<Mapping>{
 let a=component(edges,source,exclude);let b=component(edges,target,exclude);if a.len()<3||b.len()<3{return vec![];}
 let seed=Mapping{entities:BTreeMap::from([(source.to_owned(),target.to_owned())]),..Default::default()};let mut beam=vec![seed];let mut best=vec![];
 for _ in 0..8{if *budget<16||cancel.load(Ordering::Acquire){break;}let mut next=BTreeMap::<String,Mapping>::new();
  'expand:for m in &beam{for &i in &a{for &j in &b{if *budget==0||cancel.load(Ordering::Acquire){break 'expand;}*budget-=1;
   if let Some(candidate)=extend(m,&edges[i],&edges[j],i,j){let key=mapping_key(&candidate);next.entry(key).or_insert(candidate);}
  }}}
  if next.is_empty(){break;}beam=next.into_values().collect();beam.sort_by(|x,y|y.score.cmp(&x.score).then(y.entities.len().cmp(&x.entities.len())).then(mapping_key(x).cmp(&mapping_key(y))));beam.truncate(24);
  best.extend(beam.iter().filter(|m|m.matched.len()>=3&&m.entities.len()>=3&&m.relations.len()>=2).cloned());best.sort_by_key(|m|std::cmp::Reverse(m.score));best.truncate(24);
 }
 let top=best.first().map(|m|m.score).unwrap_or(0);best.retain(|m|m.score==top);let mut seen=BTreeSet::new();best.retain(|m|seen.insert(mapping_key(m)));best
}
fn edge_receipt(e:&Edge)->Value{json!({"subject":e.a,"object":e.b,"predicate":e.predicate,"negative":e.negative,"actualFactId":e.id,"sourceRoots":e.sources})}
fn receipt(edges:&[Edge],m:&Mapping)->Value{
 let pairs=m.matched.iter().map(|(i,j)|json!({"sourceEdge":edge_receipt(&edges[*i]),"targetEdge":edge_receipt(&edges[*j]),"samePolarity":true,"sameOrderedRoleCorrespondence":true,"lexicallyIdenticalPredicate":edges[*i].predicate==edges[*j].predicate,"relationSemanticEquivalenceNotAssumed":true})).collect::<Vec<_>>();
 json!({"entityCorrespondences":m.entities,"relationCorrespondences":m.relations,"independentlyObservedStructuralPairs":pairs,"connectedEdgeCount":m.matched.len(),"structuralScore":m.score,"oneToOneEntityMapping":true,"oneToOnePredicateMapping":true,"sourceAnalogicalStructureNotWorldFact":true})
}
fn graph_roots(edges:&[Edge],m:&Mapping,source_side:bool)->BTreeSet<String>{m.matched.iter().flat_map(|(i,j)|edges[if source_side{*i}else{*j}].sources.iter().cloned()).collect()}
fn observation(s:&Interaction,query:&Atom,entity:&str,fixed_slot:usize,edges:&[Edge],source:&str,m:&Mapping)->Vec<Value>{
 let mut out=vec![];
 for fact in s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.atom.predicate==query.predicate&&f.atom.arguments.len()==2&&f.atom.arguments[fixed_slot].as_str()==Some(source)){
  if !s.knowledge.query(&fact.atom,s.time).ok().is_some_and(|r|r["status"]=="supported"){continue;}
  let Some(value)=fact.atom.arguments[1-fixed_slot].as_str()else{continue;};let Some(mapped)=m.entities.get(value)else{continue;};
  let mut proposal=query.clone();proposal.arguments[fixed_slot]=json!(entity);proposal.arguments[1-fixed_slot]=json!(mapped);proposal.negative=fact.atom.negative;
  if proposal.validate(true).is_err(){continue;}
  let src=graph_roots(edges,m,true);let target=graph_roots(edges,m,false);let mut actual=src.clone();actual.extend(fact.sources.iter().cloned());
  if !actual.is_disjoint(&target)||fact.sources.is_empty(){continue;}
  out.push(json!({"proposal":proposal,"sourceCaseAnchor":source,"sourceOutcomeWitness":{"fact":fact.id,"atom":fact.atom,"sources":fact.sources},"structuralMapping":receipt(edges,m),"sourceCaseEvidenceRoots":actual,"targetStructureEvidenceRoots":target,"outcomeExcludedFromMappingFormation":true,"stillNeedsIndependentTargetObservation":true,"outcomeWitnessCurrentlySupported":true}));
 }
 out
}
pub(super) fn explain(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||s.meaning["act"]!="query"{return Ok(());}
 let query=atoms(&s.meaning)?;let [query]=query.as_slice()else{return Ok(());};let [a,b]=query.arguments.as_slice()else{return Ok(());};
 let(entity,slot)=if let(Some(a),true)=(a.as_str(),b.as_object().is_some_and(|o|o.len()==1&&o.get("var").and_then(Value::as_str).is_some())){(a,0)}else if let(Some(b),true)=(b.as_str(),a.as_object().is_some_and(|o|o.len()==1&&o.get("var").and_then(Value::as_str).is_some())){(b,1)}else{return Ok(());};
 let edges=source_edges(s);if component(&edges,entity,Some(&query.predicate)).len()<3{return Ok(());}
 let mut cases=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.atom.predicate==query.predicate&&f.atom.arguments.len()==2).filter_map(|f|f.atom.arguments[slot].as_str()).filter(|v|*v!=entity).map(str::to_owned).collect::<BTreeSet<_>>().into_iter().take(MAX_CASES).collect::<Vec<_>>();
 // Partition source case identity before inspecting mapped outputs.
 cases.sort_by_key(|v|asterion_store::persistence::hash(v.as_bytes()));
 let mut remaining=grant["work"].as_u64().unwrap_or(0).min(32768);let initial=remaining;let mut fit=vec![];let mut held=vec![];
 for source in cases{if remaining<128||cancel.load(Ordering::Acquire){break;}
  let bucket=source.bytes().fold(2166136261u32,|h,b|(h^b as u32).wrapping_mul(16777619))%3;
  let mappings=align(&edges,&source,entity,Some(&query.predicate),&mut remaining,cancel);
  // Every equally strong correspondence must license the same outcome.
  // Ignoring a mapping with an unmapped outcome silently turns incomplete
  // structure into agreement, especially across unfamiliar domains.
  let mut outcomes=vec![];let mut consensus:Option<String>=None;let mut ambiguous=mappings.is_empty();
  for m in &mappings{
   let rows=observation(s,query,entity,slot,&edges,&source,m);
   let proposals=rows.iter().map(|r|r["proposal"].to_string()).collect::<BTreeSet<_>>();
   if proposals.len()!=1{ambiguous=true;break;}
   let proposed=proposals.into_iter().next().unwrap();
   if consensus.as_ref().is_some_and(|prior|prior!=&proposed){ambiguous=true;break;}
   consensus=Some(proposed);outcomes.extend(rows);
  }
  if ambiguous{continue;}
  if let Some(row)=outcomes.into_iter().next(){if bucket==0{held.push(row);}else{fit.push(row);}}
 }
 let mut families=BTreeMap::<String,Vec<Value>>::new();for row in fit{families.entry(row["proposal"].to_string()).or_default().push(row);}
 let mut results=vec![];
 for(_,group)in families{let mut used=BTreeSet::<String>::new();let mut independent=vec![];for row in group{let roots=row["sourceCaseEvidenceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if roots.is_empty()||!roots.is_disjoint(&used){continue;}used.extend(roots);independent.push(row);}
  if independent.is_empty(){continue;}let proposed=&independent[0]["proposal"];let mut validation=vec![];let mut contrary=vec![];let mut held_roots=BTreeSet::<String>::new();
  for row in &held{let roots=row["sourceCaseEvidenceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if roots.is_empty()||!roots.is_disjoint(&used)||!roots.is_disjoint(&held_roots){continue;}held_roots.extend(roots);if row["proposal"]==*proposed{validation.push(row.clone());}else{contrary.push(row.clone());}}
  results.push(json!({"proposedTargetRelation":proposed,"actualFitCaseMappings":independent,"independentHeldoutCaseMappings":validation,"differentHeldoutOutcomes":contrary,"sourceDisjointValidation":!validation.is_empty()&&contrary.is_empty(),"hypothesisNotWorldFact":true,"requiresActualTargetObservation":true}));
 }
 if !results.is_empty(){
  results.sort_by_key(|r|(r["sourceDisjointValidation"]!=true,std::cmp::Reverse(r["actualFitCaseMappings"].as_array().map(Vec::len).unwrap_or(0))));
  s.answers["sourceStructuralAnalogy"]=json!({"originalUnresolvedQuery":query,"candidateTransferredRelations":results,"actualCaseOutcomeExcludedFromMapping":true,"heldoutNotUsedForFormation":true,"targetAnswerStillUnknown":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
  let mut suggestions=vec![];for r in results.iter().take(3){if let Ok(atom)=decode::<Atom>(&r["proposedTargetRelation"],"source structural analogy proposal"){let t=if s.language=="en"{realize_scoped_leaf(s,&json!(atom),grant,cancel)?.unwrap_or_else(||format!("{} {}",atom.predicate,atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))}else{surface_graph::realize_multilingual(s,&atom,grant,cancel)?.and_then(|v|v["text"].as_str().map(str::to_owned)).unwrap_or_else(||format!("{} {}",atom.predicate,atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))};
   let qualification=if r["sourceDisjointValidation"]==true{"an independently checked structural analogy"}else{"a provisional structural analogy"};suggestions.push(format!("{t} ({qualification})"));
  }}
  if !suggestions.is_empty(){s.responses.push(json!({"text":format!("I can’t establish the answer directly. Connected similarities in the retained source cases suggest these possibilities to investigate: {}. They are not confirmed observations of the target.",suggestions.join(" / ")),"basis":"source-structural-analogy"}));}
 }
 if initial>remaining{experience(s,"semantic.source-structural-analogy",initial-remaining,Some(!results.is_empty()),Value::Null);}Ok(())
}

const FOCUS:&str="sourceStructuralAnalogyFocus";
fn norm(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn operation(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())};
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{let Some(p)=control_language_structure::multilingual_pack::get(&language,memory)?else{return Ok(None);}; &p.model};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64())else{return Ok(None);};
 let question=s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 let imperative=nodes.iter().find(|n|n["id"]==root).is_some_and(|n|n["partOfSpeech"]=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp"))||n["partOfSpeech"]=="VERB"&&!nodes.iter().any(|n|n["head"]==root&&n["relation"]=="nsubj"));
 if !question&&!imperative{return Ok(None);}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut anchors=BTreeSet::new();for(w,p)in [("analogy","n"),("analogous","a"),("analogical","a"),("similar","a"),("similarity","n"),("resemble","v"),("correspond","v"),("comparison","n"),("compare","v")]{anchors.extend(english.original_candidates(w,p,cancel)?.into_keys());}
 let mut witnesses=vec![];let mut deictic=false;let mut nominal_spans=vec![];
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let raw=n["surface"].as_str().unwrap_or("");deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3");
  if matches!(pos,"NOUN"|"PROPN"){nominal_spans.push(n["byteSpan"].clone());}
  let part=match pos{"NOUN"=>"n","VERB"=>"v","ADJ"=>"a","ADV"=>"r",_=>continue};let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));}
  for form in forms{let ids=if language=="en"{english.original_candidates(&form,part,cancel)?.into_keys().collect::<BTreeSet<_>>()}else{foreign.english_senses(&language,&form,Some(pos),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect()};
   let overlap=ids.intersection(&anchors).cloned().collect::<Vec<_>>();if !overlap.is_empty(){witnesses.push(json!({"sourceLemma":form,"originalSourceSpan":n["byteSpan"],"sharedOriginalAnalogySynsets":overlap}));}
  }
 }
 if witnesses.is_empty(){return Ok(None);}Ok(Some(json!({"sourceLanguage":language,"sourceAnalogyOperationWitnesses":witnesses,"sourceNominalHeadSpans":nominal_spans,"sourceDeicticReference":deictic,"originalStructure":graph,"sourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,&graph,&Value::Null).unwrap_or(Value::Null)})))
}
fn actual_label_matches(s:&Interaction,edges:&[Edge],w:&Value)->Vec<String>{
 let raw=norm(&s.text);let nodes=w["originalStructure"]["tokens"].as_array().cloned().unwrap_or_default();let labels=edges.iter().flat_map(|e|[&e.a,&e.b]).filter(|v|!matches!(v.as_str(),"i"|"me"|"you"|"we"|"us")).cloned().collect::<BTreeSet<_>>();
 let mut hits=vec![];for label in labels{let normalized=norm(&label);if normalized.is_empty()||!format!(" {raw} ").contains(&format!(" {normalized} ")){continue;}
  let names=normalized.split_whitespace().collect::<BTreeSet<_>>();if nodes.iter().any(|n|matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))&&names.contains(norm(n["surface"].as_str().unwrap_or("")).as_str())){hits.push(label);}}
 // Longer complete owner labels outrank their substring only when they
 // occupy the same overt phrase. Two distinct namesakes remain ambiguous.
 let clone=hits.clone();hits.retain(|v|!clone.iter().any(|other|other!=v&&norm(other).split_whitespace().count()>norm(v).split_whitespace().count()&&format!(" {} ",norm(other)).contains(&format!(" {} ",norm(v)))));hits
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.text.len()>1024||s.knowledge.bases.len()<6{return Ok(false);}
 if !s.text.trim_end().ends_with(['?','？'])&&!s.text.split_whitespace().next().is_some_and(|w|matches!(w.to_lowercase().as_str(),"compare"|"contrast"|"relate"|"analogize"|"comparez"|"vergleiche")){return Ok(false);}
 let Some(w)=operation(s,grant,cancel)?else{return Ok(false);};let edges=source_edges(s);let mut names=actual_label_matches(s,&edges,&w);
 if names.is_empty()&&w["sourceDeicticReference"]==true{
  names=s.discourse[FOCUS]["entityPair"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|edges.iter().any(|e|incident(e,v))).map(str::to_owned).collect();
 }
 let [a,b]=names.as_slice()else{return Ok(false);};if a==b{return Ok(false);}
 let mut budget=grant["work"].as_u64().unwrap_or(0).min(32768);let initial=budget;let maps=align(&edges,a,b,None,&mut budget,cancel);
 let mut results=vec![];for m in maps{let ar=graph_roots(&edges,&m,true);let br=graph_roots(&edges,&m,false);if ar.is_empty()||br.is_empty()||!ar.is_disjoint(&br){continue;}results.push((m,ar,br));}
 if results.is_empty(){return Ok(false);}
 let language=w["sourceLanguage"].as_str().unwrap_or("en").to_owned();s.language=language.clone();
 let mut text=match language.as_str(){"fr"=>format!("Voici les correspondances structurelles établies dans les descriptions de {a} et {b} :"),"de"=>format!("Hier sind die strukturellen Entsprechungen in den vorhandenen Beschreibungen von {a} und {b}:"),"ja"=>format!("{a} と {b} の記録から確認できる構造的な対応："),_=>format!("Here are the structural correspondences in the recorded descriptions of {a} and {b}:")};
 let mut reports=vec![];let mut roots=BTreeSet::new();
 for (i,(m,ar,br)) in results.iter().take(3).enumerate(){
  roots.extend(ar.iter().cloned());roots.extend(br.iter().cloned());
  let map=receipt(&edges,m);let mapped=m.matched.iter().take(8).map(|(x,y)|{let left=&edges[*x];let right=&edges[*y];format!("{} · {} · {} ↔ {} · {} · {}",left.a,left.predicate,left.b,right.a,right.predicate,right.b)}).collect::<Vec<_>>();
  if i>0{text.push_str("\nAlternative correspondence:");}text.push_str("\n");text.push_str(&mapped.join("\n"));
  let matched_source=m.matched.iter().map(|(i,_)|*i).collect::<BTreeSet<_>>();let matched_target=m.matched.iter().map(|(_,i)|*i).collect::<BTreeSet<_>>();
  let source_unmatched=component(&edges,a,None).into_iter().filter(|i|!matched_source.contains(i)).map(|i|edge_receipt(&edges[i])).collect::<Vec<_>>();
  let target_unmatched=component(&edges,b,None).into_iter().filter(|i|!matched_target.contains(i)).map(|i|edge_receipt(&edges[i])).collect::<Vec<_>>();
  reports.push(json!({"structuralAnalogy":map,"actualSourceRoots":ar,"actualComparisonRoots":br,"unmatchedObservedSourceRelations":source_unmatched,"unmatchedObservedTargetRelations":target_unmatched,"unmatchedDoesNotMeanFalse":true}));
 }
 text.push_str(match language.as_str(){"fr"=>"\nCes correspondances sont structurelles ; elles ne prouvent pas que les relations ont le même sens ni qu'un résultat se transférera.","de"=>"\nDie Entsprechungen sind strukturell. Sie beweisen weder gleiche Bedeutung noch eine Übertragbarkeit der Ergebnisse.","ja"=>"\n構造上の対応であり、同一の意味や結果の転移を証明するものではありません。",_=>"\nThese are structural correspondences, not proof that the relations have the same meaning or that outcomes will transfer."});
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FOCUS]=json!({"source":s.source,"entityPair":names,"sourceRoots":roots,"actualStructureRevalidated":true});
 s.meaning=json!({"act":"source-structural-analogy","originalSource":s.source,"sourceObligationContract":w["sourceObligationContract"],"selectedAnalogyEntities":names,"sourceRoots":roots});
 s.answers=json!({"status":"source-structural-analogies-found","originalAnalogyWitness":w,"candidateMappings":reports,"competingInterpretationsRetained":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"language.native-structural-analogy",initial.saturating_sub(budget).max(1),Some(true),Value::Null);Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut r=s.discourse[FOCUS]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if let Some(id)=s.discourse[FOCUS]["source"].as_str().filter(|v|registered_utterance(v)){r.insert(id.into());}r}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{if roots(s).is_disjoint(removed){s.discourse[FOCUS].clone()}else{Value::Null}}
