//! Read-only projection of named original source-role occurrences from the
//! common native meaning graph and its existing conversational index. A
//! source question, negated proposition, desire or hypothetical can mention
//! a participant without establishing the proposition as true. Exact source
//! mention identity is deliberately separate from factual proof support.
use super::*;
use crate::cognition::semantic::meaning_graph::{Admission,Expression,MeaningGraph,Modality,Qualification,TermKind};

fn owner_role_slot(role:&str)->Option<usize>{match role.split(':').next()?{"subject"|"nsubj"=>Some(if role=="nsubj:pass"{1}else{0}),"object"|"obj"=>Some(1),"indirect-object"|"iobj"=>Some(2),"location"|"oblique"|"obl"=>Some(if role=="obl:agent"{0}else{3}),_=>None}}
fn lexical_boundary(c:char)->bool{!c.is_alphanumeric()&&!matches!(c,'_'|'\''|'’'|'-')}
fn literal_match(raw:&str,entity:&str)->bool{!raw.is_empty()&&raw.to_lowercase()==entity.to_lowercase()}
fn exact_literal_occurrences(text:&str,entity:&str,language:&str)->Vec<(usize,usize)>{
 if entity.is_empty(){return vec![];}let mut folded=String::new();let mut boundaries=BTreeMap::<usize,usize>::new();for(i,c)in text.char_indices(){boundaries.insert(folded.len(),i);folded.extend(c.to_lowercase());}boundaries.insert(folded.len(),text.len());let needle=entity.chars().flat_map(char::to_lowercase).collect::<String>();if needle.is_empty(){return vec![];}
 // The folded-to-original byte map avoids rescanning every possible
 // substring for each source name, even for variable-width Unicode.
 // A Japanese name next to a case particle needs its actual source role
 // span; a text substring alone cannot qualify that lexical attachment.
 let mut out=vec![];for (i,_) in folded.match_indices(&needle){let Some((&a,&b))=boundaries.get(&i).zip(boundaries.get(&(i+needle.len())))else{continue;};let Some(raw)=text.get(a..b)else{continue;};if !literal_match(raw,entity){continue;}
  if text.get(..a).and_then(|v|v.chars().next_back()).is_some_and(|c|!lexical_boundary(c))||text.get(b..).and_then(|v|v.chars().next()).is_some_and(|c|!lexical_boundary(c)){continue;}
  if language=="ja"&&!entity.chars().any(|c|c.is_alphabetic()){continue;}out.push((a,b));
 }out
}
fn source_has_role(atoms:&[Atom],entity:&str,slot:usize)->bool{atoms.iter().any(|a|entity_mentions(a).iter().any(|(i,v)|*i==slot&&*v==entity))}
fn exact_role_rows(text:&str,offset:u64,language:&str,m:&Value,atoms:&[Atom])->Vec<Value>{
 let mut rows=vec![];
 for p in m["sourceRoleParticipants"].as_array().into_iter().flatten(){let Some(entity)=p["entity"].as_str().filter(|v|!v.is_empty())else{continue;};let Some(slot)=p["role"].as_str().and_then(owner_role_slot)else{continue;};if !source_has_role(atoms,entity,slot){continue;}
  let Some((a,b))=p["originalSourceSpan"][0].as_u64().zip(p["originalSourceSpan"][1].as_u64()).filter(|(a,b)|a<b)else{continue;};let tag=p["sourceHeadTag"].as_str().unwrap_or("");
  // The original reference token may have been a pronoun referring to
  // another source; it is not a new independent literal name occurrence.
  if tag.split('|').next()==Some("PRON")||tag.contains("PronType=Prs")||tag.contains("PronType=Dem"){continue;}
  let mut possible=vec![];if p["actualOriginalRoleSpanAbsolute"]!=true{possible.push((a,b));}if let Some(local)=a.checked_sub(offset).zip(b.checked_sub(offset)){if !possible.contains(&local){possible.push(local);}}
  let exact=possible.into_iter().filter_map(|(a,b)|{let raw=text.get(usize::try_from(a).ok()?..usize::try_from(b).ok()?)?;let literal=literal_match(raw,entity);let head=p["sourceHeadSurface"].as_str().filter(|v|!v.is_empty()).is_some_and(|v|raw.contains(v));
   // A parser-supplied canonical participant role is accepted only with
   // its actual original lexical occurrence, not a detached semantic label.
   let grammatical=matches!(tag.split('|').next(),Some("NOUN"|"PROPN"))&&head;
   if !literal&&!grammatical{return None;}Some((a,b,raw,literal))}).collect::<Vec<_>>();
  let [(a,b,raw,literal)]=exact.as_slice()else{continue;};let Some(absolute)=offset.checked_add(*a).zip(offset.checked_add(*b))else{continue;};
  let value=json!({"entity":entity,"slot":slot,"originalSourceSpan":[absolute.0,absolute.1],"actualOriginalRoleText":raw,"actualSourceLiteralNameMatch":literal,"actualOriginalRoleFeatureWitness":p,"actualOriginalRoleLanguage":language,"actualRoleOccurrenceNotWorldTruth":true});if !rows.contains(&value){rows.push(value);}
 }
 rows
}
/// Exact role occurrences at ordinary source admission belong to the same
/// sealed conversation row as its original text/meaning, not a second store.
pub(in crate::cognition::workspace::dialogue) fn current_role_occurrences(s:&Interaction)->Vec<Value>{
 let mut rows=vec![];let atoms=super::super::atoms(&s.meaning).unwrap_or_default();
 rows.extend(exact_role_rows(&s.text,s.source_text_origin_offset,&s.language,&s.meaning,&atoms));
 for clause in s.answers["clauses"].as_array().into_iter().flatten(){let m=&clause["meaning"];let Some((a,b))=clause.get("sourceSpan").and_then(|span|span[0].as_u64().zip(span[1].as_u64())).or_else(||clause["clause"]["startByte"].as_u64().zip(clause["clause"]["endByte"].as_u64()))else{continue;};let Some(text)=s.text.get(a as usize..b as usize)else{continue;};if clause.get("originalText").or_else(||clause["clause"].get("text")).and_then(Value::as_str)!=Some(text){continue;}
  let Some(offset)=s.source_text_origin_offset.checked_add(a)else{continue;};let language=clause["answerLanguage"].as_str().unwrap_or(&s.language);let atoms=super::super::atoms(m).unwrap_or_default();for row in exact_role_rows(text,offset,language,m,&atoms){if !rows.contains(&row){rows.push(row);}}
 }
 rows
}
#[derive(Clone,Default)]pub(in crate::cognition::workspace::dialogue) struct Occurrences{pub by_source:BTreeMap<String,Vec<Value>>,pub unresolved:BTreeMap<String,Vec<Value>>,pub actual_resource_deferred_sources:BTreeSet<String>,budget:u64,used:u64}
impl Occurrences{fn reserve(&mut self,row:&Value,source:&str)->bool{let bytes=crate::cognition::workspace::serialized_extent(row).unwrap_or(u64::MAX).saturating_mul(8);if self.used.saturating_add(bytes)>self.budget{self.actual_resource_deferred_sources.insert(source.into());return false;}self.used=self.used.saturating_add(bytes);true}}

fn admitted_owner<'a>(s:&Interaction,graph:&'a MeaningGraph,alternative:&crate::cognition::semantic::meaning_graph::Alternative,rows:&[&'a Value])->Option<(&'a crate::cognition::semantic::meaning_graph::SourcePin,&'a Value,[u64;2],&'a str)>{
 let pin=graph.sources.get(&alternative.original_source_pin)?;if pin.modality!=Modality::OwnerUtterance||!(registered_utterance(&pin.root)||pin.root.strip_prefix("transient:").is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit())))||!super::super::semantic_context::contextual_root_available(s,&pin.root){return None;}let span=alternative.original_span.or(pin.original_byte_span)?;if pin.root==s.source&&span[1]>s.source_text_origin_offset{return None;}
 for row in rows{if row["originalSource"]!=pin.root||row["actualOriginalProjectIdentity"]!=json!(super::super::super::meaning_context::project_identity(s)){continue;}let Some(text)=row["originalText"].as_str()else{continue;};if row["actualOriginalTextSha256"]!=asterion_store::persistence::hash(text.as_bytes()){continue;}
  let Some(source_start)=row["originalUtteranceByteSpan"][0].as_u64()else{continue;};let Some((a,b))=span[0].checked_sub(source_start).zip(span[1].checked_sub(source_start))else{continue;};let Some(local)=text.get(a as usize..b as usize)else{continue;};
  // The independent meaning alternative and existing conversation turn
  // must still pin exactly the same owner bytes, including clause scopes.
  let Some([pa,pb])=pin.original_byte_span else{continue;};let Some((pa,pb))=pa.checked_sub(source_start).zip(pb.checked_sub(source_start))else{continue;};let Some(pin_text)=text.get(pa as usize..pb as usize)else{continue;};if pin.sha256.as_deref()!=Some(asterion_store::persistence::hash(pin_text.as_bytes()).as_str()){continue;}
  if pin.root.starts_with("transient:")&&!super::super::conversation_graph::live_row_current(s,row){continue;}
  return Some((pin,*row,span,local));
 }
 None
}
fn term_children(graph:&MeaningGraph,terms:&[String],pending:&mut Vec<String>){let mut seen=BTreeSet::new();let mut stack=terms.to_vec();while let Some(id)=stack.pop(){if !seen.insert(id.clone()){continue;}let Some(node)=graph.terms.get(&id)else{continue;};match &node.term{TermKind::Proposition{expression}=>pending.push(expression.clone()),TermKind::Structure{components,..}=>stack.extend(components.values().cloned()),_=>{}}}}
fn root_set(s:&Interaction,graph:&MeaningGraph,node:&crate::cognition::semantic::meaning_graph::ExpressionNode,root:&crate::cognition::semantic::meaning_graph::ExpressionNode,source:&str)->Option<BTreeSet<String>>{
 let mut out=BTreeSet::from([source.to_owned()]);for pin in node.source_pins.union(&root.source_pins){let root=&graph.sources.get(pin)?.root;if !super::super::semantic_context::contextual_root_available(s,root){return None;}out.insert(root.clone());}Some(out)
}
fn matching_role_occurrences(row:&Value,span:[u64;2],local:&str,entity:&str,slot:usize,language:&str)->Vec<Value>{
 let mut out=vec![];
 for r in row["actualOriginalSourceRoleOccurrences"].as_array().into_iter().flatten(){if r["entity"]!=entity||r["slot"].as_u64()!=Some(slot as u64){continue;}let Some((a,b))=r["originalSourceSpan"][0].as_u64().zip(r["originalSourceSpan"][1].as_u64())else{continue;};if span[0]<=a&&a<b&&b<=span[1]&&local.get((a-span[0])as usize..(b-span[0])as usize)==r["actualOriginalRoleText"].as_str(){out.push(r.clone());}}
 if !out.is_empty(){return out;}
 for (a,b) in exact_literal_occurrences(local,entity,language){let Some(start)=span[0].checked_add(a as u64)else{continue;};let Some(end)=span[0].checked_add(b as u64)else{continue;};out.push(json!({"entity":entity,"slot":slot,"originalSourceSpan":[start,end],"actualOriginalRoleText":&local[a..b],"actualSourceLiteralNameMatch":true,"actualSourceLiteralOccurrenceRoleNotIndependentlyLocalized":true,"actualOriginalRoleLanguage":language,"actualOriginalRoleFeatureWitness":Value::Null,"actualRoleOccurrenceNotWorldTruth":true}));}
 out
}
fn add_occurrence(out:&mut Occurrences,graph:&MeaningGraph,alt:&crate::cognition::semantic::meaning_graph::Alternative,node_id:&str,source:&str,scope:[u64;2],roots:&BTreeSet<String>,atom:Option<&Atom>,role:Value,force:&str,language:&str)->Result<(),String>{
 let Some(node)=graph.expressions.get(node_id)else{return Ok(());};let identity=digest("control.qualified-original-source-role-occurrence",&json!([alt.original_source_pin,alt.original_meaning_digest,alt.expression,node_id,role["entity"],role["slot"],role["originalSourceSpan"],role["actualOriginalRoleText"]]))?;
 let row=json!({"actualSourceRoleOccurrenceIdentity":identity,"actualOriginalSource":source,"actualOriginalSourceSpan":scope,"actualOriginalRoleSpan":role["originalSourceSpan"],"entity":role["entity"],"slot":role["slot"],"actualOriginalRoleOccurrence":role,"actualOriginalOwnerSemanticSourcePin":alt.original_source_pin,"actualOriginalMeaningDigest":alt.original_meaning_digest,"actualOriginalMeaningAlternative":alt.expression,"actualOriginalMeaningExpression":node_id,"actualSourceMeaningAdmission":alt.admission,"actualSourceMeaningQualification":node.qualification,"actualOriginalSpeechAct":force,"actualOriginalSourceLanguage":language,"actualOriginalMentionScopeMode":node.scope.mode,"actualSourceMentionAtom":atom,"actualSourceTurnPosition":alt.turn_position,"sourceRoots":roots,"actualSourceMentionNotAPropositionProof":true,"actualOriginalIndependentAdmittedMeaningOccurrence":alt.admission==Admission::IndependentlyAdmitted,"externalEffectsAuthorized":false});
 if out.by_source.get(source).is_some_and(|rows|rows.contains(&row)){return Ok(());}if out.reserve(&row,source){out.by_source.entry(source.into()).or_default().push(row);}Ok(())
}
/// A query-local source reference pattern contains a named-role
/// placeholder and exact current coarguments. It selects original
/// source occurrences to replay; it is not evaluated against world
/// knowledge and has no truth/absence inference.
fn pattern_slots(patterns:&[Atom],atom:&Atom)->BTreeSet<usize>{
 let mut slots=BTreeSet::new();
 for pattern in patterns.iter().filter(|p|p.predicate==atom.predicate&&p.arguments.len()==atom.arguments.len()){
  let mut eligible=true;let mut target=None;
  for(index,(expected,actual))in pattern.arguments.iter().zip(&atom.arguments).enumerate(){
   if expected["var"]=="__original_reference_occurrence"{if target.is_some()||actual.as_str().is_none(){eligible=false;break;}target=Some(index);}else if expected!=actual{eligible=false;break;}
  }
  if eligible{if let Some(index)=target{slots.insert(index);}}
 }slots
}
fn alternative_relevant(s:&Interaction,graph:&MeaningGraph,alt:&crate::cognition::semantic::meaning_graph::Alternative,patterns:&[Atom],rows:&[&Value],cancel:Option<&AtomicBool>)->bool{
 let fixed=patterns.iter().flat_map(|p|p.arguments.iter()).filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut pending=vec![alt.expression.clone()];let mut visited=BTreeSet::new();let unresolved=matches!(alt.admission,Admission::StructuralAlternative|Admission::Unresolved);let mut unknown=unresolved;
 while let Some(id)=pending.pop(){if cancel.is_some_and(|c|c.load(Ordering::Acquire)){return true;}if !visited.insert(id.clone()){continue;}let Some(node)=graph.expressions.get(&id)else{unknown=true;continue;};if !node.source_pins.contains(&alt.original_source_pin){continue;}
  match &node.expression{
   Expression::Answer{..}=>continue,
   Expression::Atom{atom,argument_terms,..}=>{if !pattern_slots(patterns,atom).is_empty(){return true;}term_children(graph,argument_terms,&mut pending);},
   Expression::SourceRole{roles,..}=>{
    if unresolved||node.qualification==Qualification::Unresolved{unknown=true;
     if roles.iter().filter_map(|r|graph.terms.get(&r.term)).any(|term|matches!(&term.term,TermKind::Entity{canonical}if canonical.as_str().is_some_and(|name|fixed.contains(name)))){return true;}
    }
   },
   _=>{unknown|=node.qualification==Qualification::Unresolved;pending.extend(node.expression.children().into_iter().map(str::to_owned));}
  }
 }
 // An unresolved original clause with an actual coargument literal
 // remains a potentially relevant competitor. An independently
 // understood unrelated source relation cannot fill this exact pattern.
 if !unknown{return false;}let Some((_pin,row,_scope,local))=admitted_owner(s,graph,alt,rows)else{return true;};
 let language=row["originalLanguage"].as_str().unwrap_or("auto");
 fixed.iter().any(|name|!exact_literal_occurrences(local,name,language).is_empty())
}
/// Build only a projection of actual owner source alternatives. No inferred
/// answer nodes, class labels, unresolved structural terms, or old predicates
/// mentioned only by a compositional response become new participant names.
pub(in crate::cognition::workspace::dialogue) fn build(s:&Interaction,graph:&MeaningGraph,conversation:&[Value])->Occurrences{build_scoped(s,graph,conversation,None,None,None)}
pub(in crate::cognition::workspace::dialogue) fn build_filtered(s:&Interaction,graph:&MeaningGraph,conversation:&[Value],patterns:&[Atom],only_sources:Option<&BTreeSet<String>>,cancel:Option<&AtomicBool>)->Occurrences{build_scoped(s,graph,conversation,Some(patterns),only_sources,cancel)}
fn build_scoped(s:&Interaction,graph:&MeaningGraph,conversation:&[Value],patterns:Option<&[Atom]>,only_sources:Option<&BTreeSet<String>>,cancel:Option<&AtomicBool>)->Occurrences{
 let mut out=Occurrences{budget:if s.meaning_memory_grant==0{8<<20}else{s.meaning_memory_grant/8},..Occurrences::default()};let mut rows=BTreeMap::<String,Vec<&Value>>::new();for row in conversation{if let Some(source)=row["originalSource"].as_str(){rows.entry(source.into()).or_default().push(row);}}
 let project=super::super::super::meaning_context::project_identity(s);let mut complete_readings=BTreeMap::<(String,[u64;2]),BTreeSet<(String,String)>>::new();let mut alternatives=graph.alternatives.iter().collect::<Vec<_>>();alternatives.sort_by_key(|r|std::cmp::Reverse(r.turn_position));
 let relevant=patterns.map(|patterns|{
  let mut scopes=BTreeSet::new();let mut scope_extent=0u64;for alt in &alternatives{if cancel.is_some_and(|c|c.load(Ordering::Acquire)){out.actual_resource_deferred_sources.insert(s.source.clone());break;}let Some(pin)=graph.sources.get(&alt.original_source_pin)else{continue;};
   if pin.modality!=Modality::OwnerUtterance||only_sources.is_some_and(|sources|!sources.contains(&pin.root))||!super::super::semantic_context::contextual_root_available(s,&pin.root)||pin.root==s.source&&alt.original_span.or(pin.original_byte_span).is_none_or(|[_,b]|b>s.source_text_origin_offset){continue;}
   if graph.expressions.get(&alt.expression).is_some_and(|root|root.scope.project_identity!=project){continue;}
   if alternative_relevant(s,graph,alt,patterns,rows.get(&pin.root).map(Vec::as_slice).unwrap_or(&[]),cancel){
    let key=(pin.root.clone(),alt.original_span.or(pin.original_byte_span));
    if !scopes.contains(&key){let extent=pin.root.len()as u64*4+128;if scope_extent.saturating_add(extent)>out.budget/2{out.actual_resource_deferred_sources.insert(pin.root.clone());break;}scope_extent=scope_extent.saturating_add(extent);scopes.insert(key);}
   }
  }out.used=out.used.saturating_add(scope_extent);scopes
 });
 for alt in alternatives{
  if cancel.is_some_and(|c|c.load(Ordering::Acquire)){out.actual_resource_deferred_sources.insert(s.source.clone());break;}
  let Some(pin)=graph.sources.get(&alt.original_source_pin)else{continue;};if pin.modality!=Modality::OwnerUtterance||only_sources.is_some_and(|sources|!sources.contains(&pin.root))||!super::super::semantic_context::contextual_root_available(s,&pin.root)||pin.root==s.source&&alt.original_span.or(pin.original_byte_span).is_none_or(|[_,b]|b>s.source_text_origin_offset){continue;}
  if relevant.as_ref().is_some_and(|scope|!scope.contains(&(pin.root.clone(),alt.original_span.or(pin.original_byte_span)))){continue;}
  let Some(source_rows)=rows.get(&pin.root)else{out.actual_resource_deferred_sources.insert(pin.root.clone());continue;};let Some((pin,row,span,local))=admitted_owner(s,graph,alt,source_rows)else{out.actual_resource_deferred_sources.insert(pin.root.clone());continue;};let Some(root)=graph.expressions.get(&alt.expression)else{continue;};if root.scope.project_identity!=project{continue;}
  let language=row["originalLanguage"].as_str().or(root.scope.language.as_deref()).unwrap_or("auto");let force=if let Expression::Speech{original_act,..}=&root.expression{original_act.as_str()}else{row["actualAdmittedAct"].as_str().unwrap_or("")};
  let unresolved=matches!(alt.admission,Admission::StructuralAlternative|Admission::Unresolved);if !unresolved{
   let reading=(alt.expression.clone(),alt.original_meaning_digest.clone());
   if patterns.is_some(){let extent=(reading.0.len()+reading.1.len()+pin.root.len())as u64*4+128;if out.used.saturating_add(extent)>out.budget{out.actual_resource_deferred_sources.insert(pin.root.clone());continue;}out.used=out.used.saturating_add(extent);}
   complete_readings.entry((pin.root.clone(),span)).or_default().insert(reading);
  }let mut stack=vec![alt.expression.clone()];let mut visited=BTreeSet::new();let mut barrier=vec![];let mut visited_extent=0u64;
  while let Some(id)=stack.pop(){if cancel.is_some_and(|c|c.load(Ordering::Acquire)){out.actual_resource_deferred_sources.insert(pin.root.clone());break;}if !visited.insert(id.clone()){continue;}
   if patterns.is_some(){visited_extent=visited_extent.saturating_add(id.len()as u64*4+128);if out.used.saturating_add(visited_extent)>out.budget{out.actual_resource_deferred_sources.insert(pin.root.clone());break;}}
   let Some(node)=graph.expressions.get(&id)else{continue;};if node.scope.project_identity!=project||!node.source_pins.contains(&alt.original_source_pin){continue;}
   let Some(roots)=root_set(s,graph,node,root,&pin.root)else{if patterns.is_some(){out.actual_resource_deferred_sources.insert(pin.root.clone());}continue;};
   match &node.expression{
    Expression::Answer{..}=>continue, // Answer membership is a different independently rechecked route.
    Expression::Atom{atom,argument_terms,..} if !unresolved&&!matches!(node.qualification,Qualification::Unresolved)=>{
     let filtered_slots=patterns.map(|patterns|pattern_slots(patterns,atom));
     for (slot,entity) in entity_mentions(atom){
      if filtered_slots.as_ref().is_some_and(|v|!v.contains(&slot)){continue;}
      // Plain atom arguments must retain actual entity term identity in
      // the shared graph. Structured scoped predicates/event role schema
      // themselves distinguish the original semantic operand position.
      if atom.predicate!="source_scoped_predication"&&atom.predicate!="event_argument"&&!argument_terms.get(slot).and_then(|id|graph.terms.get(id)).is_some_and(|term|matches!(&term.term,TermKind::Entity{canonical}if canonical==entity)){
       if patterns.is_some(){barrier.push(json!({"actualOriginalMatchingRoleIdentityUnresolved":true,"actualOriginalSourceMeaningExpression":id,"actualOriginalSourceRolePosition":slot,"actualOriginalSourceRelation":atom}));}continue;
      }
      let roles=matching_role_occurrences(row,span,local,entity,slot,language);
      if patterns.is_some()&&roles.iter().all(|role|role["actualSourceLiteralOccurrenceRoleNotIndependentlyLocalized"]==true){barrier.push(json!({"actualOriginalMatchingNamedRoleNotIndependentlyLocalized":true,"actualOriginalSourceMeaningExpression":id,"actualOriginalSourceRolePosition":slot,"actualOriginalSourceRelation":atom}));}
      for role in roles{let _=add_occurrence(&mut out,graph,alt,&id,&pin.root,span,&roots,Some(atom),role,force,language);}
     }
     term_children(graph,argument_terms,&mut stack);
    },
    Expression::SourceRole{roles,..}=>{
     for role in roles{let Some(term)=graph.terms.get(&role.term)else{continue;};let TermKind::Entity{canonical}=&term.term else{continue;};let Some(entity)=canonical.as_str().filter(|v|!v.is_empty())else{continue;};let slot=owner_role_slot(&role.role).or_else(||matches!(role.role.as_str(),"actual-contextual-topic-entity"|"comparison-operand").then_some(0));let Some(slot)=slot else{continue;};
      let Some([a,b])=role.original_span else{continue;};let local_span=if role.span_coordinate=="original-owner-utterance-byte"{a.checked_sub(span[0]).zip(b.checked_sub(span[0]))}else if role.span_coordinate=="exact-original-local-structural-source-span"{Some((a,b))}else{None};let Some((a,b))=local_span else{continue;};let Some(raw)=local.get(a as usize..b as usize)else{continue;};if !literal_match(raw,entity){continue;}
      let projected=json!({"entity":entity,"slot":slot,"originalSourceSpan":[span[0]+a,span[0]+b],"actualOriginalRoleText":raw,"actualSourceLiteralNameMatch":true,"actualSourceLiteralOccurrenceRoleNotIndependentlyLocalized":true,"actualOriginalRoleLanguage":language,"actualOriginalRoleFeatureWitness":Value::Null,"actualRoleOccurrenceNotWorldTruth":true});
      if unresolved||matches!(node.qualification,Qualification::Unresolved){barrier.push(json!({"actualUnresolvedOriginalRoleOccurrence":projected,"actualOriginalSourceMeaningExpression":id,"actualOriginalSourceMeaningAlternative":alt.expression}));}
      else if patterns.is_none()&&matches!(node.qualification,Qualification::NativeAdmittedMeaning|Qualification::ExplicitOwnerStatement|Qualification::SourceAttributed|Qualification::Desired|Qualification::Hypothetical){let _=add_occurrence(&mut out,graph,alt,&id,&pin.root,span,&roots,None,projected,force,language);}
     }
    },
    _=>stack.extend(node.expression.children().into_iter().map(str::to_owned)),
   }
  }
  if patterns.is_some()&&unresolved&&barrier.is_empty(){barrier.push(json!({"actualOriginalPotentiallyRelevantScopeMeaningUnresolved":true,"actualOriginalSourceMeaningAlternative":alt.expression}));}
  if !barrier.is_empty(){let result=json!({"actualOriginalSource":pin.root,"actualOriginalSourceSpan":span,"actualOriginalMeaningAlternative":alt.expression,"actualUnresolvedSourceRoleOccurrences":barrier,"actualInterveningOriginalScopeNotAnEstablishedReferent":true});if !out.unresolved.get(&pin.root).is_some_and(|values|values.contains(&result))&&out.reserve(&result,&pin.root){out.unresolved.entry(pin.root.clone()).or_default().push(result);}}
 }
 if patterns.is_some(){
  let mut conflicting=vec![];
  for ((source,span),readings)in &complete_readings{if readings.len()<2{continue;}
   let mut candidates=BTreeMap::<(String,String),BTreeSet<String>>::new();for reading in readings{candidates.insert(reading.clone(),BTreeSet::new());}
   for row in out.by_source.get(source).into_iter().flatten().filter(|r|r["actualOriginalSourceSpan"]==json!(span)){
    if let Some((id,digest))=row["actualOriginalMeaningAlternative"].as_str().zip(row["actualOriginalMeaningDigest"].as_str()){if let Some(values)=candidates.get_mut(&(id.into(),digest.into())){values.insert(json!([row["entity"],row["slot"],row["actualOriginalRoleSpan"]]).to_string());}}
   }
   if candidates.values().collect::<BTreeSet<_>>().len()>1{conflicting.push((source.clone(),json!({"actualOriginalSource":source,"actualOriginalSourceSpan":span,"actualCompetingCompleteSourceRolePatternReadings":candidates.into_iter().map(|(key,values)|json!({"actualOriginalMeaningAlternative":key.0,"actualOriginalMeaningDigest":key.1,"actualCompatibleOriginalRoleOccurrences":values})).collect::<Vec<_>>(),"actualInterveningOriginalScopeNotAnEstablishedReferent":true})));}
  }
  for(source,row)in conflicting{if out.reserve(&row,&source){out.unresolved.entry(source).or_default().push(row);}}
 }
 // Distinct complete semantic readings can disagree on the relation while
 // preserving the same original explicitly mentioned participant. Admit
 // only that exact common role occurrence without declaring the remainder
 // of the utterance unambiguous. Any omitted/source-deferred view prevents
 // this new qualification rather than letting one retained reading win.
 for (source,occurrences) in &mut out.by_source{if out.actual_resource_deferred_sources.contains(source){continue;}let mut coverage=BTreeMap::<String,BTreeSet<(String,String)>>::new();
  let key=|r:&Value|json!([r["actualOriginalSourceSpan"],r["actualOriginalRoleSpan"],r["entity"],r["slot"],r["actualOriginalRoleOccurrence"]["actualOriginalRoleText"]]).to_string();
  for r in occurrences.iter(){if let Some((a,b))=r["actualOriginalMeaningAlternative"].as_str().zip(r["actualOriginalMeaningDigest"].as_str()){coverage.entry(key(r)).or_default().insert((a.into(),b.into()));}}
  for r in occurrences.iter_mut(){let Some(span)=decode::<[u64;2]>(&r["actualOriginalSourceSpan"],"original competing mention scope").ok()else{continue;};if out.unresolved.get(source).is_some_and(|rows|rows.iter().any(|v|v["actualOriginalSourceSpan"]==json!(span))){continue;}let Some(all)=complete_readings.get(&(source.clone(),span))else{continue;};if all.len()>1&&coverage.get(&key(r))==Some(all){r["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]=json!(true);r["actualCompleteOriginalReadingCount"]=json!(all.len());r["actualCompleteOriginalReadingInventoryDigest"]=json!(digest("control.common-original-reference-role-alternative-inventory",&json!(all)).ok());r["actualOtherOriginalScopeMeaningsNotResolved"]=json!(true);}}
 }
 out
}
