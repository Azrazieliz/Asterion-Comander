//! Owner-authored conditional goals: original volitional content, trigger,
//! exception and necessary condition remain separate semantic scopes.
//! Applicability is re-evaluated from actual source evidence, never assumed
//! from a desired outcome or interpreted as permission to act.
use super::*;
#[path="conditional_goal/source_goal_relations.rs"] mod source_goal_relations;
const FIELD:&str="sourceConditionalGoalContext";const LIVE_FIELD:&str="sourceLiveConditionalGoalContext";const SCHEMA:&str="asterion.control.source-conditional-goal/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
pub(super) fn subtree(nodes:&[Value],root:u64)->BTreeSet<u64>{let mut out=BTreeSet::new();let mut frontier=vec![root];while let Some(i)=frontier.pop(){if out.insert(i){frontier.extend(children(nodes,i).filter_map(id));}}out}
pub(super) fn local_ids(nodes:&[Value],root:u64,exclude:&BTreeSet<u64>)->BTreeSet<u64>{let mut out=subtree(nodes,root);for id in exclude{if *id!=root&&out.contains(id){out=out.difference(&subtree(nodes,*id)).copied().collect();}}out}
fn projection(g:&Value,root:u64,ids:&BTreeSet<u64>,excluded:&BTreeSet<u64>,controller:Option<u64>)->Value{
 let mut copy=g.clone();let mut rows=g["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!excluded.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut rows{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}else if controller.is_some()&&id(n)==controller{n["head"]=json!(root);n["relation"]=json!("nsubj");}}
 copy["tokens"]=json!(rows);copy["root"]=json!(root);copy
}
fn source_rows(nodes:&[Value],ids:&BTreeSet<u64>,text:&str)->Vec<Value>{nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).filter_map(|n|{let a=n["byteSpan"][0].as_u64()?as usize;let b=n["byteSpan"][1].as_u64()?as usize;Some(json!({"token":n["id"],"originalSpan":[a,b],"originalText":text.get(a..b)?}))}).collect()}
/// The independently acquired source connective and its complete modifier
/// scope determines condition direction and alternatives. Necessary-only
/// conditions may not become sufficient triggers; unknown or competing
/// semantic roles remain explicit instead of selecting a surface phrase.
fn original_condition_kind(marker:&Value)->Option<&'static str>{
 let candidates=marker["candidateOperatorMeanings"].as_array()?;
 let set=candidates.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if set.len()!=candidates.len(){return None;}
 if set==BTreeSet::from(["conditional-trigger"]){Some("sufficient-trigger")}
 else if set==BTreeSet::from(["necessary-condition"]){Some("necessary-condition")}
 else if set==BTreeSet::from(["exception-condition"]){Some("exception-condition")}
 else if set==BTreeSet::from(["temporal-association"]){Some("temporal-trigger")}
 else if set==BTreeSet::from(["temporal-association","conditional-trigger"]){Some("temporal-or-conditional-trigger-unresolved")}
 else{None}
}
fn scoped_original_marker<'a>(scope:&'a Value,parent:u64,child:u64,marker:&Value,modifiers:&[&Value])->Option<(&'static str,&'a Value)>{
 let edge=scope["scopeEdges"].as_array()?.iter().find(|r|r["parentClauseTokenId"].as_u64()==Some(parent)&&r["childClauseTokenId"].as_u64()==Some(child)&&r["actualPredictedAttachment"]=="advcl")?;
 let m=edge["originalOperatorMarkers"].as_array()?.iter().find(|r|r["originalMarker"]["tokenId"].as_u64()==id(marker)&&r["originalMarker"]["originalSpan"]==marker["byteSpan"]&&r["originalMarker"]["originalText"]==marker["surface"])?;
 let represented=m["originalMarkerModifiers"].as_array()?;
 if represented.len()!=modifiers.len()||modifiers.iter().any(|node|!represented.iter().any(|r|r["tokenId"].as_u64()==id(node)&&r["originalSpan"]==node["byteSpan"]&&r["originalText"]==node["surface"])){return None;}
 let interpretation=&m["actualCompositionalSourceOperatorReading"];
 if interpretation.is_object()&&(interpretation["actualNegatedRelationshipNotClauseTruth"]==true||interpretation["actualUnresolvedMarkerModifierScope"]==true){return None;}
 if !modifiers.is_empty(){
   // Multi-token connectors are admitted only from complete acquired
   // source expression evidence. Do not ignore a modifier or negate the
   // whole proposition solely because the connector was negative.
   let expected=std::iter::once(id(marker)?).chain(modifiers.iter().filter_map(|m|id(m))).collect::<BTreeSet<_>>();
   let actual=interpretation["actualOriginalMarkerExpression"]["actualOriginalMarkerTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
   if expected!=actual||interpretation["actualComposedOperatorFamilies"]!=m["candidateOperatorMeanings"]{return None;}
 }
 Some((original_condition_kind(m)?,m))
}
pub(super) fn lex(language:&str,form:&str,part:&str,english:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
 if language=="en"{return Ok(english.original_candidates(form,part,cancel)?.into_keys().collect());}let p=match part{"v"=>"VERB","a"=>"ADJ",_=>"NOUN"};
 Ok(inter.english_senses(language,form,Some(p),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())
}
pub(super) fn clause(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,g:&Value,rank:usize,ids:&BTreeSet<u64>,root:u64,controller:Option<u64>,desired_scope:bool,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};
 let mut excluded=BTreeSet::new();
 for n in children(nodes,root).filter(|n|rel(n)=="mark"){
  if let Some(i)=id(n){excluded.insert(i);excluded.extend(children(nodes,i).filter(|q|matches!(rel(q),"fixed"|"advmod")).filter_map(id));}
 }
 let selected=projection(g,root,ids,&excluded,controller);
 let ordinary=if language=="en"{open_dialogue::modal_content_candidates(s,model,&selected,rank,memory,false,cancel)?}
 else if controller.is_none(){
  // Foreign finite incumbent path requires an exact contiguous original
  // clause. The shared scoped path below handles a noncontiguous source
  // controller without constructing a synthetic foreign sentence.
  let mut spans=selected["tokens"].as_array().into_iter().flatten().filter_map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Vec<_>>();spans.sort();
  if spans.windows(2).any(|p|s.text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){vec![]}else if let(Some(a),Some(b))=(spans.first(),spans.last()){if let Some(raw)=s.text.get(a.0..b.1){foreign_roles::repair_reading(s,raw,language,grant,cancel)?.into_iter().collect()}else{vec![]}}else{vec![]}
 }else{vec![]};
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(language,memory)?};
 let scoped=if desired_scope{scoped_predication::composed_desired_goal_leaf(s,model,pack,&selected,rank,grant,ordinary.is_empty(),cancel)?}
 else{scoped_predication::composed_leaf(s,model,pack,&selected,rank,grant["work"].as_u64().unwrap_or(0),memory,ordinary.is_empty(),cancel)?};
 // Independently complete richer source role/modifier scope takes
 // precedence over a flatter binary reading. Existing ordinary source
 // roles retain the efficient incumbent when no richer scope is needed.
 let rows=if scoped.is_empty(){ordinary}else{scoped};
 let mut candidates=BTreeMap::new();
 for row in rows{let meaning=&row["meaning"];if meaning["act"]!="assert"||!meaning["supersedesFact"].is_null(){continue;}
  let a=atoms(meaning).unwrap_or_default();if a.is_empty()||a.iter().any(|a|a.validate(true).is_err()){continue;}
  candidates.entry(json!(&a).to_string()).or_insert(json!({"atoms":a,"originalClauseRoot":root,"sourceTokens":source_rows(nodes,ids,&s.text),"excludedGrammaticalMarkerTokens":excluded,"sourceControllerRole":controller,"structuralReading":row,"propositionNotWorldFact":true}));
 }
 if candidates.len()==1{Ok(candidates.into_values().next())}else{Ok(None)}
}
fn reading(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,g:&Value,rank:usize,grant:&Value,english:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,repair:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(matrix)=nodes.iter().find(|r|r["head"]==0&&pos(r)=="VERB")else{return Ok(None);};let Some(mid)=id(matrix)else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(language,memory)?};
 let scope=super::super::source_requested_operation::semantic_scope_for_graph(s,model,g,0,memory/4,rank==0,cancel)?;
 let mut owners=vec![];for n in children(nodes,mid).filter(|n|rel(n)=="nsubj"&&pos(n)=="PRON"){
  let direct=n["tag"].as_str().is_some_and(|t|t.contains("Person=1"))||language=="en"&&matches!(word(n).to_lowercase().as_str(),"i"|"we");
  let source_person=if let Some(pack)=pack{let profile=control_language_structure::source_morphosyntax::token_profiles(pack,n,memory/4)?;profile.as_ref().and_then(|v|control_language_structure::source_morphosyntax::unique_feature(v,"Person")).as_deref()==Some("1")||pack.surface["pronounProfiles"][word(n).to_lowercase()].as_object().is_some_and(|rows|!rows.is_empty()&&rows.keys().all(|role|role.starts_with("1:")))}else{false};
  if direct||source_person{owners.push(n);}
 }
 if owners.len()!=1||s.text.trim_end().ends_with(['?','？']){return Ok(None);}
 let mut anchors=BTreeSet::new();for a in ["want","wish","desire","need","require","intend","prefer"]{anchors.extend(english.original_candidates(a,"v",cancel)?.into_keys());}
 let actual=source_lexical_forms::token_forms(model,matrix,grant["memoryBytes"].as_u64().unwrap_or(64<<20)/2)?;let mut forms=actual.iter().filter(|(_,r)|r["basis"]!="exact-original-surface").map(|(f,_)|f.clone()).collect::<BTreeSet<_>>();if forms.is_empty(){forms=actual.keys().cloned().collect();}
 let mut witnesses=vec![];for f in forms{let ids=lex(language,&f,"v",english,inter,cancel)?;let overlap=ids.intersection(&anchors).cloned().collect::<Vec<_>>();if !overlap.is_empty(){witnesses.push(json!({"sourceLemma":f,"originalVolitionalSynsets":overlap,"sourceSpan":matrix["byteSpan"]}));}}
 if witnesses.is_empty(){return Ok(None);}
 let goals=children(nodes,mid).filter(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB").collect::<Vec<_>>();let [goal]=goals.as_slice()else{return Ok(None);};let Some(gid)=id(goal)else{return Ok(None);};
 // Follow actual subordinate attachment, including nested guards and
 // multiple separately attached conditions; markers stay on their edges.
 let mut all=BTreeSet::from([mid,gid]);let mut frontier=vec![mid,gid];let mut edges=vec![];let mut relation_edges=vec![];let mut posn=0;
 while posn<frontier.len(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original owner goal relationship scope".into());}let head=frontier[posn];posn+=1;
  for source_edge in scope["scopeEdges"].as_array().into_iter().flatten().filter(|e|e["parentClauseTokenId"]==head&&e["actualPredictedAttachment"].as_str().is_some_and(|v|v.split(':').next()==Some("advcl"))){
   let Some(child)=source_edge["childClauseTokenId"].as_u64()else{return Ok(None);};if !nodes.iter().any(|n|id(n)==Some(child)){return Ok(None);}let marks=children(nodes,child).filter(|n|rel(n)=="mark").collect::<Vec<_>>();
   if !all.insert(child){return Ok(None);}frontier.push(child);
   let mut guard=false;if let [m]=marks.as_slice(){let modifiers=children(nodes,id(m).unwrap_or(0)).collect::<Vec<_>>();if let Some((kind,acquired))=scoped_original_marker(&scope,head,child,m,&modifiers){edges.push(json!({"scopeParent":head,"guardClauseRoot":child,"conditionKind":kind,"originalMarker":m,"originalMarkerModifiers":modifiers,"originalMarkerMeaningCandidates":acquired["candidateOperatorMeanings"],"actualAcquiredOriginalMarkerInterpretation":acquired,"guardNotWorldFact":true}));guard=true;}}
   if !guard{let Some(edge)=source_goal_relations::edge(&scope,nodes,&s.text,head,child)else{return Ok(None);};relation_edges.push(edge);}
  }
 }
 if edges.is_empty()&&relation_edges.is_empty(){return Ok(None);}
 let mut covered=BTreeSet::new();
 let matrix_ids=local_ids(nodes,mid,&all);
 let goal_explicit_subj=children(nodes,gid).any(|n|rel(n)=="nsubj");
 let controller=if goal_explicit_subj{None}else if rel(goal)=="xcomp"{
  let objects=children(nodes,mid).filter(|n|rel(n)=="obj").collect::<Vec<_>>();
  match objects.as_slice(){[obj]=>id(obj),[]=>id(owners[0]),_=>return Ok(None)}
 }else{return Ok(None);};
 let controller_ids=controller.map(|i|subtree(nodes,i)).unwrap_or_default();
 let mut matrix_operators=vec![];let mut matrix_negative=false;let mut unresolved_force=false;
 for n in nodes.iter().filter(|n|id(n).is_some_and(|i|matrix_ids.contains(&i))){
  let i=id(n).unwrap();if !covered.insert(i){return Ok(None);}
  let bounded_repair=repair["originalDelimitedScopeStart"].as_u64().is_some_and(|end|n["byteSpan"][1].as_u64().is_some_and(|b|b<=end))&&repair["actualOriginalRevisionIntent"]==true;
  if bounded_repair{continue;}
  if i==mid||i==id(owners[0]).unwrap_or(0)||controller_ids.contains(&i)||pos(n)=="PUNCT"{continue;}
  if n["head"]==mid&&matches!(rel(n),"aux"|"advmod"|"discourse"|"neg"){
   let raw=word(n).to_lowercase();let neg=n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||rel(n)=="neg"||pack.is_some_and(|p|p.surface["negativeForms"].get(&raw).is_some())||language=="en"&&matches!(raw.as_str(),"not"|"never");
   let original=source_lexical_forms::token_forms(model,n,memory/2)?;
   matrix_negative|=neg;
   let grammatical_support=rel(n)=="aux"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin"))&&language=="en"&&original.keys().any(|v|v=="do");
   unresolved_force|=!neg&&!grammatical_support;
   matrix_operators.push(json!({"actualOriginalVolitionalModifier":n,"actualOriginalLexicalMorphology":original,"actualMatrixNegation":neg,"actualPureGrammaticalSupport":grammatical_support,"actualMatrixForceQualificationRetained":true}));continue;
  }
  return Ok(None);
 }
 let mut gi=local_ids(nodes,gid,&all);covered.extend(gi.iter().copied());gi.extend(controller_ids);
 let Some(desired)=clause(s,language,model,g,rank,&gi,gid,controller,true,grant,cancel)?else{return Ok(None);};
 let mut guards=vec![];
 for edge in &edges{let Some(r)=edge["guardClauseRoot"].as_u64()else{return Ok(None);};let local=local_ids(nodes,r,&all);
  if local.iter().any(|i|!covered.insert(*i)){return Ok(None);}
  let Some(content)=clause(s,language,model,g,rank,&local,r,None,false,grant,cancel)?else{return Ok(None);};
  guards.push(json!({"originalScopeEdge":edge,"content":content}));
 }
 let mut relations=vec![];for edge in &relation_edges{let Some(r)=edge["relationClauseRoot"].as_u64()else{return Ok(None);};let local=local_ids(nodes,r,&all);if local.iter().any(|i|!covered.insert(*i)){return Ok(None);}let inherited=if edge["scopeParent"]==gid{controller}else{None};let content=source_goal_relations::content(s,language,model,g,rank,&local,edge,&scope,inherited,grant,cancel)?;relations.push(json!({"originalRelationScopeEdge":edge,"content":content}));}
 let unresolved_relations=relations.iter().any(source_goal_relations::unresolved);
 if nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return Ok(None);}
 let negative_markers=matrix_operators.iter().filter(|r|r["actualMatrixNegation"]==true).filter_map(|r|r["actualOriginalVolitionalModifier"]["surface"].as_str().map(str::to_lowercase)).collect::<BTreeSet<_>>();
 let negative_qualified=!matrix_negative||if language=="fr"{negative_markers.contains("pas")&&negative_markers.iter().all(|v|matches!(v.as_str(),"pas"|"ne"|"n'"))}else{negative_markers.len()==1};
 let negative=matrix_negative&&negative_qualified;unresolved_force|=!negative_qualified;
 let mut contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);if contract.is_object(){contract["originalStructuralScopeGraph"]=scope;}
 Ok(Some(json!({"originalVolitionalMatrix":witnesses,"ownerSubjectSourceSpan":owners[0]["byteSpan"],"matrixRoot":mid,"goalRoot":gid,"matrixNegated":negative,"actualVolitionalNegativeScopeQualified":negative_qualified,"actualOriginalVolitionalOperators":matrix_operators,"actualVolitionalForceUnresolved":unresolved_force,"actualOriginalOwnerGoalRepairOperator":repair,"desiredContent":desired,"scopedGuards":guards,"actualOriginalAdditionalGoalRelations":relations,"actualOriginalGoalRelationScopeUnresolved":unresolved_relations,"actualAllOriginalRelationshipMeaningsEstablished":!unresolved_relations,"originalSourceGraph":g,"originalSourceObligationContract":contract,"allOriginalSourceTokensRepresented":true,"controllerNotInvented":true,"ownerGoalNotCurrentExecutionAuthority":true})))
}
fn goal_proof(s:&Interaction,a:&Atom,grant:&Value,remaining:&mut u64,c:&AtomicBool)->R<Value>{
 Ok(super::condition_revalidation::evaluate(s,a,grant,remaining,c)?.unwrap_or_else(||json!({"query":a,"status":"unknown","closureComplete":false,"actualOriginalGoalProofDeferredByGrant":true,"actualOriginalScopedConditionPreserved":true,"absenceIsFalse":false,"externalEffectsAuthorized":false})))
}
fn assess(s:&Interaction,reading:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let mut remaining=grant["work"].as_u64().unwrap_or(0);
 let mut guards=vec![];let mut targets=vec![];
 for g in reading["scopedGuards"].as_array().into_iter().flatten(){
  let atoms=decode::<Vec<Atom>>(&g["content"]["atoms"],"original conditional goal guard")?;let mut results=vec![];
  for a in atoms{let result=goal_proof(s,&a,grant,&mut remaining,c)?;results.push(json!({"atom":a,"actualProof":result}));}
  let nested=g["originalScopeEdge"]["scopeParent"]!=reading["matrixRoot"]&&g["originalScopeEdge"]["scopeParent"]!=reading["goalRoot"];
  let support=results.iter().all(|r|r["actualProof"]["status"]=="supported");let refuted=results.iter().any(|r|r["actualProof"]["status"]=="refuted");let conflicting=results.iter().any(|r|r["actualProof"]["status"]=="inconsistent");
  let status=if conflicting{"conflicting"}else if support{"supported"}else if refuted{"refuted"}else{"unknown"};
  let kind=g["originalScopeEdge"]["conditionKind"].as_str().unwrap_or("");
  let applicability=if nested{"nested-condition-scope-retained-not-flattened"}else{match(kind,status){
   ("sufficient-trigger","supported")=>"trigger-established",("sufficient-trigger","refuted")=>"trigger-not-established",("exception-condition","supported")=>"exception-established",("exception-condition","refuted")=>"exception-excluded-by-evidence",("necessary-condition","refuted")=>"necessary-condition-explicitly-refuted",("necessary-condition","supported")=>"necessary-condition-met-not-sufficient",("temporal-trigger",_)=>"temporal-trigger-needs-occurrence-scope",("temporal-or-conditional-trigger-unresolved",_)=>"condition-unresolved",_=>"condition-unresolved"}};
  guards.push(json!({"originalGuard":g,"currentUnderlyingEvidence":results,"guardStatus":status,"applicability":applicability,"unknownNotFalse":true}));
 }
 for a in decode::<Vec<Atom>>(&reading["desiredContent"]["atoms"],"original conditional desired content")?{targets.push(json!({"atom":a,"actualProof":goal_proof(s,&a,grant,&mut remaining,c)?,"desireOrIntentionNotProvedByContent":true}));}
 let mut related=Vec::new();for row in reading["actualOriginalAdditionalGoalRelations"].as_array().into_iter().flatten(){let mut evidence=Vec::new();if row["content"]["actualOriginalRelationClauseMeaningEstablished"]==true{for a in decode::<Vec<Atom>>(&row["content"]["atoms"],"original attached goal relation content")?{let proof=goal_proof(s,&a,grant,&mut remaining,c)?;evidence.push(json!({"atom":a,"actualProof":proof}));}}related.push(json!({"originalRelation":row,"currentUnderlyingRelatedContentEvidence":evidence,"actualRelatedContentNotCausalOrTemporalOrGoalFulfillment":true}));}
 let scoped=super::super::source_presence_state::conditional_knowledge_applicability(reading,&guards,&targets,&related);let applicable=scoped.as_ref().and_then(|r|r["actualConditionalGoalApplicabilityDisposition"].as_str()).unwrap_or("scope-or-trigger-unresolved");
 Ok(json!({"conditionAssessments":guards,"desiredContentAssessments":targets,"actualOriginalRelatedContentAssessments":related,"applicabilityStatus":applicable,"actualExactNativeConditionalGoalApplicability":scoped,"actualAttachedGuardApplicabilityNotDesiredOutcome":true,"allScopesIndependentlyRetained":true,"actualGoalFulfillmentEstablished":false,"actualNativeSourceProofWork":grant["work"].as_u64().unwrap_or(0).saturating_sub(remaining),"externalEffectsAuthorized":false}))
}
fn surface(s:&Interaction,a:&Value,grant:&Value,cancel:&AtomicBool)->R<String>{
 let a=decode::<Atom>(a,"conditional goal surface")?;if s.language=="en"{if let Some(t)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(t);}}
 else if let Some(t)=surface_graph::realize_multilingual(s,&a,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)){return Ok(t);}
 Ok(format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))
}
type R<T>=Result<T,String>;
fn source_content_surface(s:&Interaction,reading:&Value,content:&Value,grant:&Value,c:&AtomicBool)->R<String>{
 let mut generated=vec![];let mut complete=true;for raw in content["atoms"].as_array().into_iter().flatten(){let atom=decode::<Atom>(raw,"actual original conditional goal content")?;
  let text=if s.language=="en"{realize_scoped_leaf(s,&json!(atom),grant,c)?}else{surface_graph::realize_multilingual(s,&atom,grant,c)?.and_then(|r|r["text"].as_str().map(str::to_owned))};
  if let Some(text)=text{generated.push(text);}else{complete=false;}
 }
 if complete&&!generated.is_empty(){return Ok(generated.join(" "));}
 // Preserve the actual retained source-language clause rather than a
 // fabricated paraphrase of an unknown modifier or nonfinite controller.
 if let Some(original)=reading["originalSourceObligationContract"]["originalObjective"].as_str(){let mut ranges=content["sourceTokens"].as_array().into_iter().flatten().filter_map(|r|{let a=r["originalSpan"][0].as_u64()?as usize;let b=r["originalSpan"][1].as_u64()?as usize;(original.get(a..b)==r["originalText"].as_str()).then_some((a,b))}).collect::<Vec<_>>();ranges.sort();
  let mut pieces=vec![];if let Some(&(start,end))=ranges.first(){let(mut a,mut b)=(start,end);for(x,y)in ranges.into_iter().skip(1){if original.get(b..x).is_some_and(|v|v.chars().all(char::is_whitespace)){b=y;}else{if let Some(raw)=original.get(a..b){pieces.push(raw.to_owned());}a=x;b=y;}}if let Some(raw)=original.get(a..b){pieces.push(raw.to_owned());}}
  if !pieces.is_empty(){let raw=pieces.join(" … ");return Ok(match s.language.as_str(){"fr"=>format!("« {raw} »"),"de"=>format!("„{raw}“"),"ja"=>format!("「{raw}」"),_=>format!("“{raw}”")});}
 }
 content["atoms"].as_array().into_iter().flatten().map(|a|surface(s,a,grant,c)).collect::<Result<Vec<_>,_>>().map(|v|v.join(" "))
}
fn condition_phrase(language:&str,state:&str)->&'static str{match(language,state){
 ("fr","trigger-established")=>"Le déclencheur indiqué est étayé",("de","trigger-established")=>"Der angegebene Auslöser ist belegt",("ja","trigger-established")=>"示された開始条件には根拠があります",(_,"trigger-established")=>"The stated trigger is currently supported",
 ("fr","trigger-not-established")=>"Le déclencheur est explicitement contredit",("de","trigger-not-established")=>"Der Auslöser wird ausdrücklich widerlegt",("ja","trigger-not-established")=>"開始条件は明示的に反証されています",(_,"trigger-not-established")=>"The trigger is explicitly refuted",
 ("fr","exception-established")=>"L’exception indiquée est étayée",("de","exception-established")=>"Die angegebene Ausnahme ist belegt",("ja","exception-established")=>"例外条件には根拠があります",(_,"exception-established")=>"The stated exception is supported",
 ("fr","exception-excluded-by-evidence")=>"L’exception est explicitement exclue",("de","exception-excluded-by-evidence")=>"Die Ausnahme ist ausdrücklich ausgeschlossen",("ja","exception-excluded-by-evidence")=>"例外条件は明示的に否定されています",(_,"exception-excluded-by-evidence")=>"The stated exception is explicitly refuted",
 ("fr","necessary-condition-met-not-sufficient")=>"Cette condition nécessaire est étayée, mais ne suffit pas",("de","necessary-condition-met-not-sufficient")=>"Diese notwendige Bedingung ist belegt, aber nicht hinreichend",("ja","necessary-condition-met-not-sufficient")=>"必要条件には根拠がありますが、十分条件ではありません",(_,"necessary-condition-met-not-sufficient")=>"This necessary condition is supported, but not sufficient",
 ("fr","necessary-condition-explicitly-refuted")=>"Cette condition nécessaire est explicitement contredite",("de","necessary-condition-explicitly-refuted")=>"Diese notwendige Bedingung ist ausdrücklich widerlegt",("ja","necessary-condition-explicitly-refuted")=>"必要条件は明示的に反証されています",(_,"necessary-condition-explicitly-refuted")=>"This necessary condition is explicitly refuted",
 ("fr","nested-condition-scope-retained-not-flattened")=>"Cette condition imbriquée conserve sa portée propre",("de","nested-condition-scope-retained-not-flattened")=>"Diese verschachtelte Bedingung behält ihren eigenen Geltungsbereich",("ja","nested-condition-scope-retained-not-flattened")=>"入れ子の条件は独自の範囲のままです",(_,"nested-condition-scope-retained-not-flattened")=>"A nested condition remains separately scoped",
 ("fr","temporal-trigger-needs-occurrence-scope")=>"Le déclencheur temporel exige une preuve d’occurrence",("de","temporal-trigger-needs-occurrence-scope")=>"Der zeitliche Auslöser erfordert einen tatsächlichen Ereignisbeleg",("ja","temporal-trigger-needs-occurrence-scope")=>"時間条件には実際の発生の根拠が必要です",(_,"temporal-trigger-needs-occurrence-scope")=>"The temporal trigger needs actual occurrence evidence",
 ("fr",_)=>"Cette condition reste indéterminée",("de",_)=>"Diese Bedingung bleibt ungeklärt",("ja",_)=>"この条件は未確定です",_=>"This condition remains unresolved"
}}
fn text(s:&Interaction,reading:&Value,assessment:&Value,grant:&Value,cancel:&AtomicBool)->R<String>{
 let desired=source_content_surface(s,reading,&reading["desiredContent"],grant,cancel)?;
 let force_unknown=reading["actualVolitionalForceUnresolved"]==true;let negative=reading["matrixNegated"]==true;
 let lead=match(s.language.as_str(),force_unknown,negative){
  ("fr",true,_)=>"La formulation exprime un objectif conditionnel dont la modalité exacte reste à préciser :",("fr",false,true)=>"Votre intention négative porte sur :",("fr",false,false)=>"Votre objectif conditionnel est :",
  ("de",true,_)=>"Die Aussage bezeichnet ein bedingtes Ziel; die genaue Modalität bleibt offen:",("de",false,true)=>"Deine negative Absicht bezieht sich auf:",("de",false,false)=>"Dein bedingtes Ziel lautet:",
  ("ja",true,_)=>"条件付きの目標が述べられていますが、正確な意図の強さは未確定です：",("ja",false,true)=>"否定的な意図の対象は：",("ja",false,false)=>"条件付きの目標は：",
  (_,true,_)=>"This expresses a possible conditional goal; the precise volitional force remains qualified:",(_,false,true)=>"You have expressed a negative intention concerning:",_=>"Your intended outcome is conditional:"
 };
 let lead=if reading["scopedGuards"].as_array().is_some_and(Vec::is_empty)&&!force_unknown&&!negative{match s.language.as_str(){"fr"=>"Votre objectif exprimé est :", "de"=>"Dein ausgedrücktes Ziel lautet:","ja"=>"表明された目標は：",_=>"Your intended outcome is:"}}else{lead};
 let mut sentences=vec![format!("{lead} {desired}")];
 for row in assessment["conditionAssessments"].as_array().into_iter().flatten(){let content=&row["originalGuard"]["content"];let terms=source_content_surface(s,reading,content,grant,cancel)?;sentences.push(format!("{}: {terms}",condition_phrase(&s.language,row["applicability"].as_str().unwrap_or(""))));}
 for row in assessment["actualOriginalRelatedContentAssessments"].as_array().into_iter().flatten(){let relation=&row["originalRelation"];let edge=&relation["originalRelationScopeEdge"];let content=&relation["content"];let kind=edge["actualUniqueOriginalRelationMeaning"].as_str().unwrap_or("");let exact=source_goal_relations::source_quote(reading,content);let phrase=source_goal_relations::relation_phrase(&s.language,kind);let label=if content["actualOriginalRelationClauseMeaningEstablished"]==true{source_content_surface(s,reading,content,grant,cancel)?}else{exact.map(|e|format!("«{e}»")).unwrap_or_default()};let mut sentence=if let Some(parent)=source_goal_relations::parent_quote(reading,edge){let attached=match s.language.as_str(){"fr"=>"rattaché à", "de"=>"bezogen auf","ja"=>"対象",_=>"attached to"};format!("{phrase} ({attached} «{parent}»): {label}")}else{format!("{phrase}: {label}")};if source_goal_relations::unresolved(relation){sentence.push(' ');sentence.push_str(match s.language.as_str(){"fr"=>"La relation ou son participant exact reste à préciser.","de"=>"Die Beziehung oder ihr genauer Beteiligter bleibt zu klären.","ja"=>"関係または正確な参与者は未確定です。",_=>"The exact relationship or its participant remains unresolved."});}sentences.push(sentence);}
 if let Some(meaning)=super::super::source_presence_state::describe_conditional_applicability(&assessment["actualExactNativeConditionalGoalApplicability"],&s.language){sentences.push(meaning);}
 sentences.push(match s.language.as_str(){"fr"=>"J’évalue les conditions de l’objectif d’origine, sans présumer son accomplissement ni l’exécuter.","de"=>"Damit sind die Bedingungen des ursprünglichen Ziels bewertet; Ausführung oder Erfüllung wird nicht vorausgesetzt.","ja"=>"元の目標と条件を評価しただけで、実行や達成を仮定していません。",_=>"This assesses the original goal and its conditions; it does not execute the goal or treat an unobserved outcome as completed."}.into());Ok(sentences.join("

"))
}
fn pin(v:&Value)->R<String>{let mut row=v.clone();row.as_object_mut().map(|m|m.remove("digest"));digest("control.source-conditional-goal",&row)}
fn live_scope(s:&Interaction)->Option<&str>{super::super::meaning_context::ephemeral_elysium_context(s)}
fn field(s:&Interaction)->&'static str{if live_scope(s).is_some(){LIVE_FIELD}else{FIELD}}
fn deferred_field(s:&Interaction)->&'static str{if live_scope(s).is_some(){"sourceLiveConditionalGoalDeferredReferences"}else{"sourceConditionalGoalDeferredReferences"}}
fn owner_source(s:&Interaction,source:&str)->bool{
 if let Some(lease)=live_scope(s){let Some(generation)=s.evidence.source_packet_generation()else{return false;};return super::super::meaning_context::contextual_owner_source(s,source)&&s.evidence.source_packet_generation_current()&&!s.evidence.current_scope_revoked_roots().contains(source)&&(source==s.source||super::super::evidence::packet_source_allowed(lease,generation,source)&&super::conversation_graph::live_source_is_current(s,source));}
 registered_utterance(source)
}
pub(in crate::cognition::workspace) fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["actualEphemeralConditionalGoalContextOnly"].is_null()&&v["digest"].as_str()==pin(v).ok().as_deref()}
fn structural_record(s:&Interaction,r:&Value)->bool{
 if let Some(lease)=live_scope(s){r["schema"]==SCHEMA&&r["originalSource"].as_str().is_some_and(|source|owner_source(s,source))&&r["actualEphemeralConditionalGoalContextOnly"]==true&&r["actualLiveConditionalGoalLease"]==lease&&r["actualLiveConditionalGoalProject"]==json!(super::super::meaning_context::project_identity(s))&&r["externalEffectsAuthorized"]==false&&r["digest"].as_str()==pin(r).ok().as_deref()}else{valid(r)}
}
pub(super) fn verified_record(s:&Interaction,r:&Value)->bool{
 if !structural_record(s,r)||r["projectScope"]!=json!(super::super::meaning_context::project_identity(s)){return false;}
 let Some(source)=r["originalSource"].as_str()else{return false;};let Some(text)=r["originalText"].as_str()else{return false;};
 if !owner_source(s,source)||r["originalSourceTextSha256"]!=asterion_store::persistence::hash(text.as_bytes())||r["conditionalGoalReading"]["allOriginalSourceTokensRepresented"]!=true{return false;}
 if source==s.source&&text==s.text&&r["originalSourceOffset"].as_u64()==Some(s.source_text_origin_offset){return true;}
 super::conversation_graph::entries(s).into_iter().any(|e|e["originalSource"]==source&&e["originalText"]==text&&e["originalUtteranceByteSpan"][0]==r["originalSourceOffset"]&&(live_scope(s).is_none()||super::conversation_graph::live_row_current(s,&e)))
}
pub(super) fn rows(s:&Interaction)->Vec<Value>{s.discourse[field(s)].as_array().into_iter().flatten().filter(|r|if live_scope(s).is_some(){verified_record(s,r)}else{valid(r)}).cloned().collect()}
/// Exact partially interpreted original relation scope, never an accepted
/// complete native goal or authority. Ordinary current interpretation may
/// independently recover better meaning instead of terminating here.
pub(super) fn current_goal_records(s:&Interaction)->Vec<Value>{s.discourse[field(s)].as_array().into_iter().flatten().filter(|r|r["originalSource"]==s.source&&r["originalText"]==s.text&&r["originalSourceOffset"].as_u64()==Some(s.source_text_origin_offset)&&verified_record(s,r)).cloned().collect()}
pub(super) fn current_partial_goal_record(s:&Interaction)->Option<Value>{let mut candidates=current_goal_records(s).into_iter().filter(|r|r["conditionalGoalReading"]["actualOriginalGoalRelationScopeUnresolved"]==true);let first=candidates.next()?;candidates.next().is_none().then_some(first)}
fn identity(r:&Value)->&Value{r.get("conditionalGoalIdentity").unwrap_or(&r["originalSource"])}
fn original_occurrence(reading:&Value,id:&Value)->Option<Value>{let root=id.as_u64()?;let n=reading["originalSourceGraph"]["tokens"].as_array()?.iter().find(|r|r["id"]==root)?;Some(json!([n["byteSpan"],n["surface"]]))}
fn relation_occurrence(reading:&Value,row:&Value)->Option<Value>{let e=&row["originalRelationScopeEdge"];Some(json!([original_occurrence(reading,&e["scopeParent"])?,original_occurrence(reading,&e["relationClauseRoot"])?,row["content"]["sourceTokens"].as_array()?.iter().map(|t|json!([t["originalSpan"],t["originalText"]])).collect::<Vec<_>>(),e["actualOriginalRelationEdge"]["originalOperatorMarkers"]]))}
/// Renewed exact interpretation may replace a missing relation participant
/// when the already-established relation direction, original occurrences and
/// all other admitted conditions agree. A newer parse alone may not erase a
/// competing relation reading or infer its intended owner selection.
fn supersedes(new:&Value,old:&Value)->bool{
 if new["originalSource"]!=old["originalSource"]||new["originalText"]!=old["originalText"]||new["originalSourceOffset"]!=old["originalSourceOffset"]{return false;}let n=&new["conditionalGoalReading"];let o=&old["conditionalGoalReading"];if o["actualOriginalGoalRelationScopeUnresolved"]!=true||n["actualOriginalGoalRelationScopeUnresolved"]==true||o["actualOriginalRelationReadingSelectionUnresolved"]==true||n["matrixNegated"]!=o["matrixNegated"]||n["actualVolitionalForceUnresolved"]!=o["actualVolitionalForceUnresolved"]||n["actualOriginalVolitionalOperators"]!=o["actualOriginalVolitionalOperators"]||n["desiredContent"]["atoms"]!=o["desiredContent"]["atoms"]||n["scopedGuards"]!=o["scopedGuards"]{return false;}
 let Some(old_rel)=o["actualOriginalAdditionalGoalRelations"].as_array()else{return false;};let Some(new_rel)=n["actualOriginalAdditionalGoalRelations"].as_array()else{return false;};if old_rel.is_empty()||old_rel.len()!=new_rel.len(){return false;}old_rel.iter().all(|r|{let old_edge=&r["originalRelationScopeEdge"];let Some(kind)=old_edge["actualUniqueOriginalRelationMeaning"].as_str()else{return false;};if old_edge["actualOriginalRelationMeaningUnresolved"]==true{return false;}let Some(occurrence)=relation_occurrence(o,r)else{return false;};let matches=new_rel.iter().filter(|candidate|relation_occurrence(n,candidate).as_ref()==Some(&occurrence)&&candidate["originalRelationScopeEdge"]["actualUniqueOriginalRelationMeaning"]==kind&&!source_goal_relations::unresolved(candidate)).collect::<Vec<_>>();matches.len()==1&&(r["content"]["actualOriginalRelationClauseMeaningEstablished"]!=true||r["content"]["atoms"]==matches[0]["content"]["atoms"])})
}
fn bind_record(s:&Interaction,r:&mut Value)->R<()>{if let Some(lease)=live_scope(s){r["actualEphemeralConditionalGoalContextOnly"]=json!(true);r["actualLiveConditionalGoalLease"]=json!(lease);r["actualLiveConditionalGoalProject"]=json!(super::super::meaning_context::project_identity(s));}r["digest"]=json!(pin(r)?);if !structural_record(s,r){return Err("E_SCOPE: original conditional goal context no longer valid".into());}Ok(())}
fn write_many(s:&mut Interaction,mut new:Vec<Value>)->R<()>{
 if new.is_empty(){return Ok(());}for r in &mut new{bind_record(s,r)?;}let mut prior=rows(s);prior.retain(|v|!new.iter().any(|r|identity(v)==identity(r)||supersedes(r,v)));new.extend(prior);let mut prior=new;
 let memory=if s.meaning_memory_grant>0{s.meaning_memory_grant}else{64<<20};let k=field(s);let deferred=deferred_field(s);let old=crate::cognition::workspace::serialized_extent(&s.discourse[k])?;let resident=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(4).saturating_sub(old.saturating_mul(4));let budget=memory.saturating_sub(resident).saturating_div(8).max(old);let mut used=0u64;let mut omitted=vec![];prior.retain(|row|{let extent=crate::cognition::workspace::serialized_extent(row).unwrap_or(u64::MAX);if used==0||used.saturating_add(extent)<=budget{used=used.saturating_add(extent);true}else{omitted.push(json!({"originalSource":row["originalSource"],"originalTextSha256":row["originalText"].as_str().map(|t|asterion_store::persistence::hash(t.as_bytes())),"conditionalGoalIdentity":identity(row),"actualOriginalGoalRelationScopeUnresolved":row["conditionalGoalReading"]["actualOriginalGoalRelationScopeUnresolved"],"actualCompetingOriginalGoalRelationReadingIdentities":row["conditionalGoalReading"]["actualCompetingOriginalGoalRelationReadingIdentities"],"actualSourceConditionalGoalIndexDeferredByMemory":true}));false}});if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[deferred]=json!(omitted);s.discourse[k]=json!(prior);Ok(())
}
fn write(s:&mut Interaction,r:Value)->R<()>{write_many(s,vec![r])}
fn make_record(s:&Interaction,language:&str,reading:&Value,assessment:&Value)->R<Value>{let identity=digest("control.source-conditional-goal-identity",&json!([s.source,s.source_text_origin_offset,reading["desiredContent"],reading["matrixNegated"],reading["actualOriginalVolitionalOperators"],reading["scopedGuards"],reading["actualOriginalAdditionalGoalRelations"]]))?;let mut record=json!({"schema":SCHEMA,"conditionalGoalIdentity":identity,"originalSource":s.source,"originalText":s.text,"originalLanguage":language,"originalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalSourceOffset":s.source_text_origin_offset,"projectScope":super::super::meaning_context::project_identity(s),"conditionalGoalReading":reading,"currentAssessment":assessment,"knowledgeRevision":if assessment.is_null(){Value::Null}else{json!(s.knowledge.revision)},"sourceRoots":[s.source],"externalEffectsAuthorized":false});bind_record(s,&mut record)?;Ok(record)}

/// A live native conditional goal enters the common contextual selector
/// without pretending its guards are additional desired outcomes or a
/// granted execution. Each guard occurrence retains its exact attachment.
pub(super) fn live_projection(s:&Interaction)->Vec<Value>{
 let Some(lease)=live_scope(s)else{return vec![];};rows(s).into_iter().filter_map(|r|{let source=r["originalSource"].as_str()?;let id=identity(&r).as_str()?;let text=r["originalText"].as_str()?;let reading=&r["conditionalGoalReading"];let mut conditions=Vec::new();for a in reading["desiredContent"]["atoms"].as_array().into_iter().flatten(){conditions.push(json!({"atom":a,"kind":"conditional-desired-goal-content","originalSourceEvidence":{"originalSource":source,"actualOriginalVolitionalScope":reading["originalVolitionalMatrix"],"matrixNegated":reading["matrixNegated"]}}));}for guard in reading["scopedGuards"].as_array().into_iter().flatten(){for a in guard["content"]["atoms"].as_array().into_iter().flatten(){conditions.push(json!({"atom":a,"kind":"original-conditional-goal-guard","originalSourceEvidence":{"originalSource":source,"originalScopeEdge":guard["originalScopeEdge"],"guardNotExecutionAuthority":true}}));}}
 for relation in reading["actualOriginalAdditionalGoalRelations"].as_array().into_iter().flatten(){for a in relation["content"]["atoms"].as_array().into_iter().flatten(){conditions.push(json!({"atom":a,"kind":"original-goal-related-content","originalSourceEvidence":{"originalSource":source,"originalRelationScopeEdge":relation["originalRelationScopeEdge"],"actualRelatedContentNotGoalFulfillment":true}}));}}
 let latest=s.discourse["actualLatestNativeConversationSource"]["actualOriginalSource"].as_str();let partial=reading["actualOriginalGoalRelationScopeUnresolved"]==true;let active=!partial&&(latest==Some(source)||r["actualCurrentReassessmentSource"].as_str().is_some_and(|p|latest==Some(p)&&owner_source(s,p))||s.meaning["actualOriginalConditionalGoalSource"]==source);
 Some(json!({"kind":"conditional-goal","identity":id,"originalSource":source,"originalText":text,"originalTextSha256":r["originalSourceTextSha256"],"sourceRoots":[source],"conditions":conditions,"originalSourceObligationContract":reading["originalSourceObligationContract"],"originalSourceLanguage":r["originalLanguage"],"actualLiveConditionalGoalLease":lease,"actualOriginalProjectIdentity":r["projectScope"],"actualVolatileSourceGoalProjectionOnly":true,"actualRetainedConditionalGoalDigest":r["digest"],"actualOrigin":{"conditionalGoalIdentity":id,"originalSourceLanguage":r["originalLanguage"],"originalConditionalGoal":reading,"currentConditionalGoalAssessment":r["currentAssessment"],"actualGoalOrExecutionNotEstablished":true},"actualCurrentPurpose":active,"actualOriginalConditionalGoalScopePartial":partial,"actualOriginalGoalRelationScopeUnresolved":partial,"externalEffectsAuthorized":false}))}).collect()
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->R<bool>{
 if !owner_source(s,&s.source)||!s.meaning.is_null(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if (s.text.len()as u64).saturating_mul(64)>memory/4||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let language=if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{s.language.clone()};
 if !matches!(language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}
 // Use the ordinary exact acquired original connective contract, rather
 // than pre-screening a fixed multilingual keyword inventory. A goal with
 // no relevant attached source condition does not run extra lattice work.
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};let model=if let Some(p)=pack{&p.model}else if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{return Ok(false);};
 let contract=super::super::source_requested_operation::request_contract(s,model,memory,cancel)?;
 let acquired=contract["originalStructuralScopeGraph"]["scopeEdges"].as_array().into_iter().flatten().any(|edge|
   edge["actualPredictedAttachment"].as_str().is_some_and(|v|v.split(':').next()==Some("advcl"))&&(edge["originalOperatorMarkers"].as_array().into_iter().flatten().any(|m|original_condition_kind(m).is_some())||edge["actualCompositionalRelationScopeAlternatives"].as_array().is_some_and(|v|!v.is_empty())));
 let unresolved_attachment=contract["sourceTokens"].as_array().into_iter().flatten().any(|token|
   token["partOfSpeech"]=="SCONJ"||token["dependentRole"]=="mark");
 if !acquired&&!unresolved_attachment{return Ok(false);}
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let repair=cross_context_correction::factorized_marker(s,&language,grant,cancel)?.unwrap_or(Value::Null);
 let mut readings=BTreeMap::new();for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){if let Some(r)=reading(s,&language,model,g,rank,grant,&mut english,&mut inter,&repair,cancel)?{
  let key=json!([r["desiredContent"]["atoms"],r["matrixNegated"],r["actualOriginalVolitionalOperators"],r["scopedGuards"].as_array().into_iter().flatten().map(|x|json!([x["originalScopeEdge"]["scopeParent"],x["originalScopeEdge"]["conditionKind"],x["content"]["atoms"]])).collect::<Vec<_>>(),r["actualOriginalAdditionalGoalRelations"].as_array().into_iter().flatten().map(source_goal_relations::signature).collect::<Vec<_>>()]).to_string();readings.entry(key).or_insert(r);
 }}
 if readings.is_empty(){return Ok(false);}if readings.len()>1{let identities=readings.keys().map(|k|asterion_store::persistence::hash(k.as_bytes())).collect::<BTreeSet<_>>();let mut candidates=Vec::new();for(key,mut reading)in readings.into_iter(){reading["actualOriginalRelationReadingSelectionUnresolved"]=json!(true);reading["actualOriginalGoalRelationScopeUnresolved"]=json!(true);reading["actualAllOriginalRelationshipMeaningsEstablished"]=json!(false);reading["actualCompetingOriginalGoalRelationReadingIdentities"]=json!(identities);reading["actualThisOriginalGoalRelationReadingIdentity"]=json!(asterion_store::persistence::hash(key.as_bytes()));candidates.push(make_record(s,&language,&reading,&Value::Null)?);}write_many(s,candidates)?;return Ok(false);}let reading=readings.into_values().next().unwrap();let assessment=assess(s,&reading,grant,cancel)?;let record=make_record(s,&language,&reading,&assessment)?;write(s,record.clone())?;
 if reading["actualOriginalGoalRelationScopeUnresolved"]==true{return Ok(false);}s.language=language;let response=text(s,&reading,&assessment,grant,cancel)?;
 s.meaning=json!({"act":"source-conditional-goal-assessment","composition":SCHEMA,"originalSource":s.source,"sourceObligationContract":reading["originalSourceObligationContract"],"conditionalGoalContent":reading["desiredContent"],"scopedGuards":reading["scopedGuards"],"actualOriginalAdditionalGoalRelations":reading["actualOriginalAdditionalGoalRelations"],"actualOriginalGoalRelationScopeUnresolved":reading["actualOriginalGoalRelationScopeUnresolved"],"actualOriginalConditionalGoalRecord":record,"actualOriginalConditionalGoalSource":s.source,"actualOwnerVolitionalMatrixNegated":reading["matrixNegated"],"actualVolitionalForceUnresolved":reading["actualVolitionalForceUnresolved"],"actualOriginalGoalScopeRoot":reading["goalRoot"],"actualOriginalGoalMatrixRoot":reading["matrixRoot"],"readOnly":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-conditional-goal-retained","conditionalGoalRecord":record,"actualOriginalWholeGoalRelationMeaningEstablished":true,"actualOriginalGoalRelationScopeMeaningUnresolved":false,"actualGoalFulfillmentEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":response,"basis":"native-source-conditional-goal"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
pub(super) fn resume_source(s:&mut Interaction,intent:&Value,witness:&Value,language:&str,grant:&Value,cancel:&AtomicBool)->R<bool>{
 let Some(source)=intent["originalSource"].as_str().filter(|v|owner_source(s,v))else{return Ok(false);};

 // Older retained records predate the project pin; they remain eligible
 // only when the exact original retained source is independently verified.
 let mut candidates=rows(s).into_iter().filter(|r|r["originalSource"]==source&&identity(r)==&intent["actualOrigin"]["conditionalGoalIdentity"]&&r["originalText"].as_str().is_some_and(|text|intent["originalTextSha256"]==asterion_store::persistence::hash(text.as_bytes()))&&(r["projectScope"].is_null()||r["projectScope"]==json!(super::super::meaning_context::project_identity(s)))).collect::<Vec<_>>();
 if candidates.len()!=1{return Ok(false);}let mut record=candidates.pop().unwrap();let reading=record["conditionalGoalReading"].clone();if reading["allOriginalSourceTokensRepresented"]!=true{return Ok(false);}
 let source_valid=record["originalText"].as_str().is_some_and(|text|super::conversation_graph::entries(s).into_iter().any(|r|r["originalSource"]==source&&r["originalText"]==text&&r["originalUtteranceByteSpan"][0]==record["originalSourceOffset"]));if !source_valid||live_scope(s).is_some()&&(!verified_record(s,&record)||record["digest"]!=intent["actualRetainedConditionalGoalDigest"]){return Ok(false);}
 let mut assessment=assess(s,&reading,grant,cancel)?;s.language=language.into();let mut response=text(s,&reading,&assessment,grant,cancel)?;
 // A previously reviewed original source has its own proof/clock boundary;
 // report its still-valid source-conditioned interpretation independently
 // from ordinary current knowledge, never as a new acoustic/visual event.
 if live_scope(s).is_some(){let reviewed=super::super::source_presence_state::contextual_objective_source_evidence(s,identity(&record).as_str().unwrap_or(""));let exact=&reviewed["actualExactSourceConditionalGoalApplicability"];if reviewed["actualOriginalGoalSource"]==source&&reviewed["actualNativeIntentIdentity"]==intent["identity"]&&reviewed["actualOriginalIntentKind"]=="conditional-goal"&&reviewed["actualOriginalIntentTextSha256"]==record["originalSourceTextSha256"]&&exact["actualOriginalConditionalScopeReadingDigest"]==asterion_store::persistence::hash(reading.to_string().as_bytes())&&reviewed["externalEffectsAuthorized"]==false{if let Some(detail)=super::super::source_presence_state::describe_conditional_applicability(exact,language){let intro=match language{"fr"=>"Selon les sources déjà examinées, dont la portée reste valide :", "de"=>"Nach den zuvor geprüften, weiterhin gültigen Quellen:","ja"=>"以前に確認し、範囲が現在も有効な資料によると：",_=>"From the previously reviewed sources whose evidence scope remains valid:"};response.push_str(&format!("\n\n{intro} {detail}"));assessment["actualPreviouslyReviewedIndependentSourceApplicability"]=json!({"actualReviewedAssessmentInputSource":reviewed["actualNativeAssessmentInputSource"],"actualOriginalSourceFactReferences":reviewed["actualOriginalSourceFactReferences"],"actualOriginalSourceRoots":reviewed["actualOriginalSourceRoots"],"actualExactSourceConditionalGoalApplicability":exact,"actualPreviouslyReviewedNotNewCurrentObservation":true,"externalEffectsAuthorized":false});}}}
 let mut current_roots=BTreeSet::from([source.to_owned(),s.source.clone()]);current_roots.extend(assessment["actualPreviouslyReviewedIndependentSourceApplicability"]["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));record["sourceRoots"]=json!(current_roots);record["currentAssessment"]=assessment;record["knowledgeRevision"]=json!(s.knowledge.revision);record["actualCurrentReassessmentSource"]=json!(s.source);record["projectScope"]=json!(super::super::meaning_context::project_identity(s));record["digest"]=json!(pin(&record)?);write(s,record.clone())?;
 s.meaning=json!({"act":"source-conditional-goal-assessment","composition":SCHEMA,"originalSource":s.source,"actualOriginalConditionalGoalSource":source,"selectedIntentIdentity":intent["identity"],"conditionalGoalContent":reading["desiredContent"],"scopedGuards":reading["scopedGuards"],"actualOriginalAdditionalGoalRelations":reading["actualOriginalAdditionalGoalRelations"],"actualOriginalGoalRelationScopeUnresolved":reading["actualOriginalGoalRelationScopeUnresolved"],"actualOriginalConditionalGoalRecord":record,"actualOwnerVolitionalMatrixNegated":reading["matrixNegated"],"actualVolitionalForceUnresolved":reading["actualVolitionalForceUnresolved"],"actualOriginalGoalScopeRoot":reading["goalRoot"],"actualOriginalGoalMatrixRoot":reading["matrixRoot"],"actualCurrentIntentReferenceProof":witness,"sourceRoots":current_roots,"readOnly":true,"externalEffectsAuthorized":false});
 let partial=reading["actualOriginalGoalRelationScopeUnresolved"]==true;s.answers=json!({"status":"source-conditional-goal-reassessed","conditionalGoalRecord":record,"actualOriginalGoalScopeAndConditionsRevalidated":true,"actualOriginalWholeGoalRelationMeaningEstablished":!partial,"actualOriginalGoalRelationScopeMeaningUnresolved":partial,"actualOriginalGoalNotReplacedByReference":true,"sourceRoots":current_roots,"actualGoalFulfillmentEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":response,"basis":"native-original-conditional-goal-continuation"}));s.phase=if partial{"blocked"}else{"done"}.into();s.pending=None;s.blocker=if partial{json!({"code":"E_MEANING_SCOPE","reason":"original owner goal retains unresolved relationship or participant meaning","actualOriginalGoalSource":source,"actualCannotInferMissingRelationMeaning":true})}else{Value::Null};Ok(true)
}
pub(super) fn observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->R<()>{
 if s.phase!="done"||cancel.load(Ordering::Acquire){return Ok(());}
 let mutation=matches!(s.meaning["act"].as_str(),Some("assert"|"rule"|"source-composed-conditional-declaration"|"role-equivalence-teaching"|"source-owner-lexical-definition"))||!s.revision_receipt.is_null();
 let changed=if mutation{super::discourse_purpose::condition_changed_signatures(s)}else{BTreeSet::new()};
 let mut reports=vec![];let mut remaining=budget;
 // Save each affected original goal's pending proof request even if
 // this turn's work allocation is exhausted. A subsequent unrelated
 // ordinary conversation can finish the same original goal assessment.
 let mut scheduled=rows(s);scheduled.sort_by_key(|r|(!r["actualPendingOriginalConditionReassessment"].is_object(),r["actualPendingOriginalConditionReassessment"]["actualProofAttempts"].as_u64().unwrap_or(0)));
 for mut r in scheduled{if cancel.load(Ordering::Acquire){break;}
  if !verified_record(s,&r)||live_scope(s).is_some()&&super::intent_context::live_intent_lifecycle_blocked(s,"conditional-goal",identity(&r).as_str().unwrap_or(""),r["originalSource"].as_str().unwrap_or(""),r["originalSourceTextSha256"].as_str()){continue;}
  let reading=&r["conditionalGoalReading"];
  let relevant=reading["scopedGuards"].as_array().into_iter().flatten().flat_map(|g|g["content"]["atoms"].as_array().into_iter().flatten()).chain(reading["desiredContent"]["atoms"].as_array().into_iter().flatten()).chain(reading["actualOriginalAdditionalGoalRelations"].as_array().into_iter().flatten().flat_map(|g|g["content"]["atoms"].as_array().into_iter().flatten())).filter_map(|a|decode::<Atom>(a,"retained conditional goal").ok()).any(|a|super::condition_revalidation::affected(&a,&changed));
  let pending=r["actualPendingOriginalConditionReassessment"].is_object();
  if !relevant&&!pending{continue;}
  if relevant{
   let first=r["actualPendingOriginalConditionReassessment"]["actualFirstTriggerSource"].as_str().unwrap_or(&s.source).to_owned();
   r["actualPendingOriginalConditionReassessment"]=json!({"actualOriginalGoalIdentity":identity(&r),"actualFirstTriggerSource":first,"actualLatestTriggerSource":s.source,"actualDependencyKnowledgeRevision":s.knowledge.revision,"actualProofAttempts":r["actualPendingOriginalConditionReassessment"]["actualProofAttempts"].as_u64().unwrap_or(0),"actualOriginalScopeUnmodified":true,"externalEffectsAuthorized":false});
  }
  if remaining==0{write(s,r)?;continue;}
  r["actualPendingOriginalConditionReassessment"]["actualProofAttempts"]=json!(r["actualPendingOriginalConditionReassessment"]["actualProofAttempts"].as_u64().unwrap_or(0).saturating_add(1));
  let local=json!({"work":remaining,"memoryBytes":if s.meaning_memory_grant>0{s.meaning_memory_grant}else{64<<20}});
  let new=assess(s,&r["conditionalGoalReading"],&local,cancel)?;
  remaining=remaining.saturating_sub(new["actualNativeSourceProofWork"].as_u64().unwrap_or(0).max(1));
  let complete=new["conditionAssessments"].as_array().into_iter().flatten().flat_map(|g|g["currentUnderlyingEvidence"].as_array().into_iter().flatten()).chain(new["desiredContentAssessments"].as_array().into_iter().flatten()).chain(new["actualOriginalRelatedContentAssessments"].as_array().into_iter().flatten().flat_map(|g|g["currentUnderlyingRelatedContentEvidence"].as_array().into_iter().flatten())).all(|p|p["actualProof"]["closureComplete"]==true);
  if !complete{write(s,r)?;continue;}
  let prior=r["currentAssessment"]["applicabilityStatus"].clone();let trigger=r["actualPendingOriginalConditionReassessment"]["actualLatestTriggerSource"].clone();
  r["currentAssessment"]=new.clone();r["knowledgeRevision"]=json!(s.knowledge.revision);r["actualCurrentReassessmentSource"]=json!(s.source);r.as_object_mut().map(|m|m.remove("actualPendingOriginalConditionReassessment"));
  let mut roots=r["originalSource"].as_str().into_iter().map(str::to_owned).collect::<BTreeSet<_>>();let available=s.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(s.knowledge.rules.iter().flat_map(|r|r.sources.iter())).map(String::as_str).collect::<BTreeSet<_>>();let source_available=|root:&str|!root.is_empty()&&(registered_utterance(root)||available.contains(root)||root==s.source||root.starts_with("transient:")&&super::semantic_context::contextual_root_available(s,root))&&super::semantic_context::contextual_root_available(s,root);
  for root in [trigger.as_str(),Some(s.source.as_str())].into_iter().flatten(){if source_available(root){roots.insert(root.to_owned());}}
  let mut agenda=vec![&new];while let Some(v)=agenda.pop(){match v{Value::Object(m)=>for(key,value)in m{if matches!(key.as_str(),"source"|"sourceRoot"|"originalSource"|"actualOriginalOwnerConditionalSource"|"utteranceSource"){if let Some(root)=value.as_str().filter(|v|source_available(v)){roots.insert(root.into());}}else if matches!(key.as_str(),"sources"|"sourceRoots"|"referenceSources"|"actualNativeProofSourceRoots"|"actualOriginalOwnerConditionalSourceRoots"){roots.extend(value.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|source_available(v)).map(str::to_owned));}else{agenda.push(value);}},Value::Array(v)=>agenda.extend(v),_=>{}}}r["sourceRoots"]=json!(roots);
  if new["applicabilityStatus"]!=prior{reports.push(json!({"originalGoalSource":r["originalSource"],"originalGoalText":r["originalText"],"previousApplicability":prior,"currentApplicability":new["applicabilityStatus"],"currentSourceAssessment":new,"actualObservationSource":trigger,"actualReassessmentSource":s.source,"newExecutionAuthorized":false}));}
  write(s,r)?;
 }
 if !reports.is_empty(){s.answers["conditionalGoalReassessments"]=json!(reports);for r in &reports{s.responses.push(json!({"text":format!("That information also changes the condition assessment for your earlier goal: “{}”. The current state is {}.",r["originalGoalText"].as_str().unwrap_or(""),r["currentApplicability"].as_str().unwrap_or("").replace('-'," ")),"basis":"native-source-conditional-goal-reassessment"}));}}
 Ok(())
}

pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for row in rows(s){if let Some(source)=row["originalSource"].as_str(){out.insert(source.to_owned());}out.extend(row["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for key in ["actualFirstTriggerSource","actualLatestTriggerSource"]{if let Some(source)=row["actualPendingOriginalConditionReassessment"][key].as_str().filter(|v|owner_source(s,v)){out.insert(source.into());}}}out.extend(s.discourse[deferred_field(s)].as_array().into_iter().flatten().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)));out}
fn survival_rows(rows:impl Iterator<Item=Value>,removed:&BTreeSet<String>)->Value{json!(rows.filter(|r|r["originalSource"].as_str().is_some_and(|v|!removed.contains(v))).map(|mut r|{r["currentAssessment"]=Value::Null;r["knowledgeRevision"]=Value::Null;r["sourceRoots"]=json!([r["originalSource"]]);r.as_object_mut().map(|m|m.remove("actualPendingOriginalConditionReassessment"));if r["actualCurrentReassessmentSource"].as_str().is_some_and(|x|removed.contains(x)){r["actualCurrentReassessmentSource"]=Value::Null;}r.as_object_mut().map(|m|m.remove("digest"));r["digest"]=json!(pin(&r).unwrap_or_default());r}).collect::<Vec<_>>())}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{survival_rows(s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).cloned(),removed)}
pub(super) fn surviving_live(s:&Interaction,removed:&BTreeSet<String>)->Value{if live_scope(s).is_none(){return Value::Null;}survival_rows(rows(s).into_iter(),removed)}
