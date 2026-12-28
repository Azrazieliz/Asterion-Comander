//! Compose independently acquired desired-role clauses under their actual
//! shared original linguistic controller. A desired conjunction differs
//! from sequential literal sentence splitting: the controlled argument can
//! be reused without synthesizing source text, and every arm keeps its local
//! modifiers and negation. Disjunction, uncertain control, and conditional
//! scope are not silently converted to conjunction.
use super::*;
use super::super::{conditional_goal,composed_scope,source_lexical_forms};

fn atom_identity(a:&Atom)->String{if a.predicate=="source_scoped_predication"{super::super::scoped_predication::scoped_atom_neutral_key(a)}else{a.key()}}
fn node<'a>(nodes:&'a[Value],root:u64)->Option<&'a Value>{nodes.iter().find(|n|id(n)==Some(root))}
fn base(n:&Value)->&str{rel(n).split(':').next().unwrap_or("")}
fn subject(nodes:&[Value],root:u64)->Option<Option<u64>>{
 let rows=children(nodes,root).filter(|n|base(n)=="nsubj"||base(n)=="csubj").collect::<Vec<_>>();match rows.as_slice(){[]=>Some(None),[n]if base(n)=="nsubj"=>Some(id(n)),_=>None}
}

fn reading(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,g:&Value,rank:usize,grant:&Value,english:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,repair:&Value,c:&AtomicBool)->Result<Option<(Vec<Atom>,Value)>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let roots=nodes.iter().filter(|n|n["head"]==0&&n["partOfSpeech"]=="VERB").collect::<Vec<_>>();let [matrix]=roots.as_slice()else{return Ok(None);};let Some(mid)=id(matrix)else{return Ok(None);};
 let language=model.language.as_str();let memory=grant["memoryBytes"].as_u64().unwrap_or(0);
 let Some(Some(owner))=subject(nodes,mid)else{return Ok(None);};let Some(owner_node)=node(nodes,owner)else{return Ok(None);};if owner_node["partOfSpeech"]!="PRON"{return Ok(None);}
 let owner_person=owner_node["tag"].as_str().is_some_and(|t|t.contains("Person=1"))||if let Some(pack)=pack{
  let profile=control_language_structure::source_morphosyntax::token_profiles(pack,owner_node,memory/4)?;
  profile.as_ref().and_then(|v|control_language_structure::source_morphosyntax::unique_feature(v,"Person")).as_deref()==Some("1")||pack.surface["pronounProfiles"][surface(owner_node).to_lowercase()].as_object().is_some_and(|r|!r.is_empty()&&r.keys().all(|role|role.starts_with("1:")))
 }else{matches!(surface(owner_node).to_lowercase().as_str(),"i"|"we")};if !owner_person{return Ok(None);}
 let forms=source_lexical_forms::token_forms(model,matrix,memory/2)?;
 let mut anchors=BTreeSet::new();for lemma in ["want","wish","desire","need","require","intend","prefer"]{anchors.extend(english.original_candidates(lemma,"v",c)?.into_keys());}
 let mut force_witnesses=vec![];for (lemma,forms) in forms{let senses=conditional_goal::lex(language,&lemma,"v",english,inter,c)?;let matched=senses.intersection(&anchors).cloned().collect::<Vec<_>>();if !matched.is_empty(){force_witnesses.push(json!({"originalLemma":lemma,"actualVolitionalConceptIds":matched,"actualOriginalLemmaEvidence":forms}));}}
 if force_witnesses.is_empty(){return Ok(None);}
 let complements=children(nodes,mid).filter(|n|matches!(base(n),"xcomp"|"ccomp")&&n["partOfSpeech"]=="VERB").collect::<Vec<_>>();let [first]=complements.as_slice()else{return Ok(None);};let Some(first_id)=id(first)else{return Ok(None);};
 let objects=children(nodes,mid).filter(|n|base(n)=="obj").collect::<Vec<_>>();if objects.len()>1{return Ok(None);}
 let Some(first_subject)=subject(nodes,first_id)else{return Ok(None);};let first_controller=if let Some(id)=first_subject{id}else if base(first)=="xcomp"{if let Some(obj)=objects.first(){let Some(id)=id(obj)else{return Ok(None);};id}else{owner}}else{return Ok(None);};
 // Require complete positive matrix scope; auxiliaries, negative or
 // intensifying matrix operators require the independent modal path, not
 // a lossy strengthening of the desire into an unconditional purpose.
 let mut matrix_covered=conditional_goal::subtree(nodes,owner);matrix_covered.insert(mid);
 if let Some(obj)=objects.first(){let Some(i)=id(obj)else{return Ok(None);};if first_subject.is_some(){return Ok(None);}matrix_covered.extend(conditional_goal::subtree(nodes,i));}
 for n in children(nodes,mid){let Some(i)=id(n)else{return Ok(None);};if i==first_id||matrix_covered.contains(&i){continue;}let repair_tree=conditional_goal::subtree(nodes,i);if repair["actualOriginalRevisionIntent"]==true&&repair["originalDelimitedScopeStart"].as_u64().is_some_and(|end|repair_tree.iter().all(|i|node(nodes,*i).is_some_and(|n|n["byteSpan"][1].as_u64().is_some_and(|b|b<=end)))){matrix_covered.extend(repair_tree);continue;}if base(n)=="punct"&&children(nodes,i).next().is_none(){matrix_covered.insert(i);}else{return Ok(None);}}
 let mut root_order=vec![first_id];let mut controllers=BTreeMap::from([(first_id,first_controller)]);let mut edges=Vec::new();let mut connectors=BTreeSet::new();let mut next=0;
 while next<root_order.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native controlled source goal composition".into());}let current=root_order[next];next+=1;
  for n in children(nodes,current).filter(|n|base(n)=="conj"&&n["partOfSpeech"]=="VERB"){
   let Some(child)=id(n)else{return Ok(None);};if controllers.contains_key(&child){return Ok(None);}
   let marks=children(nodes,child).filter(|m|base(m)=="cc").collect::<Vec<_>>();let [mark]=marks.as_slice()else{return Ok(None);};let Some(mark_id)=id(mark)else{return Ok(None);};if composed_scope::original_operator(language,mark)!=Some("all")||children(nodes,mark_id).next().is_some()||!connectors.insert(mark_id){return Ok(None);}
   let Some(own)=subject(nodes,child)else{return Ok(None);};let controller=own.unwrap_or(controllers[&current]);controllers.insert(child,controller);root_order.push(child);
   edges.push(json!({"actualOriginalParentClause":current,"actualOriginalChildClause":child,"actualOriginalConjunctionToken":mark,"actualChildOriginalController":controller,"actualSourceControllerInheritedFromParent":own.is_none(),"actualOriginalConjoinedScope":"desired-all"}));
  }
 }
 if root_order.len()<2{return Ok(None);}
 let all=root_order.iter().copied().chain(std::iter::once(mid)).collect::<BTreeSet<_>>();
 let mut covered=matrix_covered;covered.extend(&connectors);
 let mut clauses=Vec::new();let mut goals=Vec::new();
 for root in root_order{let mut local=conditional_goal::local_ids(nodes,root,&all);let Some(explicit)=subject(nodes,root)else{return Ok(None);};
  if children(nodes,root).any(|n|base(n)=="advcl"){return Ok(None);}
  local.retain(|i|!connectors.contains(i));if local.iter().any(|i|!covered.insert(*i)){return Ok(None);}
  let controller=if explicit.is_none(){Some(controllers[&root])}else{None};
  if let Some(id)=controller{for i in conditional_goal::subtree(nodes,id){local.insert(i);}}
  let Some(content)=conditional_goal::clause(s,language,model,g,rank,&local,root,controller,true,grant,c)?else{return Ok(None);};
  let a=decode::<Vec<Atom>>(&content["atoms"],"complete original coordinated desired role")?;if a.is_empty(){return Ok(None);}goals.extend(a);clauses.push(content);
 }
 if nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return Ok(None);}
 let mut unique=BTreeSet::new();goals.retain(|a|unique.insert(atom_identity(a)));
 let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
 Ok(Some((goals,json!({"actualOriginalOwnerGoalRepairOperator":repair,"actualOriginalVolitionalSource":matrix,"actualOwnerSubjectSource":owner_node,"actualVolitionalConceptEvidence":force_witnesses,"actualOriginalIndependentDesiredClauseContents":clauses,"actualOriginalConjoinedRoleEdges":edges,"actualCompleteOriginalGoalRoleCoverage":true,"completeOriginalGoalRoleCoverage":true,"actualOriginalDesiredConjunctionNoObservedTruth":true,"actualIndependentGoalClausesRetainLocalScope":true,"actualSourceObligationContract":contract,"sourceObligationContract":contract,"nativeDependencyWitness":g,"nativeStructureRevision":model.revision,"externalEffectsAuthorized":false}))))
}

pub(super) fn acquire(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<(String,Vec<Atom>,Value)>,String>{
 if s.text.trim_end().ends_with(['?','？'])||s.text.split_whitespace().count()<4{return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 if !s.text.split(|c:char|!c.is_alphabetic()).any(|w|["en","fr","de"].iter().any(|lang|composed_scope::original_operator(lang,&json!({"surface":w,"relation":"cc","partOfSpeech":"CCONJ"}))==Some("all"))){return Ok(None);}
 let language=super::super::super::source_requested_operation::language_for_structure(s,grant)?;
 if !matches!(language.as_str(),"en"|"fr"|"de"){return Ok(None);}
 // This only gates structural acquisition; operator semantics is verified
 // on every exact native dependency candidate.
 let possible=s.text.split(|c:char|!c.is_alphabetic()).any(|w|composed_scope::original_operator(&language,&json!({"surface":w,"relation":"cc","partOfSpeech":"CCONJ"}))==Some("all"));if !possible{return Ok(None);}
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};
 let model=if let Some(p)=pack{&p.model}else if language=="en"{control_language_structure::embedded::model(memory)?}else{return Ok(None);};
 let graph=control_language_structure::analyze(model,&s.text,memory,c)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,c)?;
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let repair=super::super::cross_context_correction::factorized_marker(s,&language,grant,c)?.unwrap_or(Value::Null);let mut alternatives=BTreeMap::new();for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
 if let Some((goals,receipt))=reading(s,model,pack,g,rank,grant,&mut english,&mut inter,&repair,c)?{
 let key=goals.iter().map(atom_identity).collect::<BTreeSet<_>>();alternatives.entry(key).or_insert((goals,receipt));
 }}
 if alternatives.len()!=1{return Ok(None);}let(goals,receipt)=alternatives.into_values().next().unwrap();Ok(Some((language,goals,receipt)))
}

/// Original source fallback only where the actual independently projected
/// goal role cannot be realized in the current response language. Every
/// displayed byte has an exact original span, including the inherited
/// controller. No claim of translated generation is made.
pub(super) fn original_surface(s:&Interaction,goal:&Atom)->Option<String>{
 for component in s.meaning["goalComponents"].as_array().into_iter().flatten(){
  if super::super::original_goal_component_source(s,component).is_none(){continue;}
  let evidence=&component["originalStructuralEvidence"];let Some(raw)=evidence["sourceObligationContract"]["originalObjective"].as_str()else{continue;};
  if Some(raw.trim())!=component["text"].as_str(){continue;}
  for clause in evidence["actualOriginalIndependentDesiredClauseContents"].as_array().into_iter().flatten(){
   let Some(atoms)=decode::<Vec<Atom>>(&clause["atoms"],"original independently projected goal surface").ok()else{continue;};if !atoms.contains(goal){continue;}
   let mut spans=Vec::new();for row in clause["sourceTokens"].as_array().into_iter().flatten(){let a=row["originalSpan"][0].as_u64()?as usize;let b=row["originalSpan"][1].as_u64()?as usize;if raw.get(a..b)!=row["originalText"].as_str(){return None;}spans.push((a,b));}
   spans.sort();spans.dedup();let mut pieces=Vec::new();let Some(&(mut a,mut b))=spans.first()else{continue;};
   for (x,y) in spans.into_iter().skip(1){if x<b{return None;}if raw.get(b..x)?.chars().all(char::is_whitespace){b=y;}else{pieces.push(raw.get(a..b)?);a=x;b=y;}}
   pieces.push(raw.get(a..b)?);let actual=pieces.join(" … ");return Some(match s.language.as_str(){"fr"=>format!("« {actual} »"),"de"=>format!("„{actual}“"),"ja"=>format!("「{actual}」"),_=>format!("“{actual}”")});
  }
 }
 None
}
