//! Typed role-hole templates over the exact native meaning graph.
//! Templates retain source scope, speech force, role equality, modality,
//! original expression topology and candidate—not action—authority.
//! Language fragments, reviewed perceptual operands and desired action
//! parameters can use the same path-based abstraction without flattening
//! hidden qualifiers or treating a source label as world identity.
use super::{meaning_graph::{MeaningGraph,Expression,Qualification,ScopeMode,SpeechForce,TermKind},Atom};
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub(in crate::cognition) enum RoleType{Entity,Concept,Description,Literal,Variable,Group,Event,Structure,Proposition}
#[derive(Clone,Serialize,Deserialize)]
pub(in crate::cognition) struct Occurrence{
 pub expression:String,pub atom_ordinal:Option<usize>,pub value_path:Vec<String>,pub original_value:Value,pub role:String,pub term_identity:String,
 pub mode:String,pub original_span:Option<[u64;2]>,pub whole_scoped_operand:bool,pub source_qualification:Qualification,
}
#[derive(Clone,Serialize,Deserialize)]
pub(in crate::cognition) struct Slot{pub identity:String,pub role_type:RoleType,pub occurrences:Vec<Occurrence>,pub original_term:Value,pub exact_executable_role:bool}
#[derive(Clone,Serialize,Deserialize)]
pub(in crate::cognition) struct Template{
 pub root:String,pub original_force:Option<SpeechForce>,pub original_act:Option<String>,pub source_pins:BTreeSet<String>,pub original_topology:Vec<Value>,pub original_atoms:Vec<Atom>,pub slots:BTreeMap<String,Slot>,pub native_read_only_projection_possible:bool,
}
#[derive(Clone,Serialize,Deserialize)]
pub(in crate::cognition) struct Builder{pub template:Template,pending:Vec<String>,seen:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]
pub(in crate::cognition) struct Replacement{
 pub role_type:RoleType,pub value:Value,pub scoped_operand:Option<Value>,pub lexical_identity:Value,pub actual_source_operand_receipt:Value,
}
#[derive(Clone,Serialize,Deserialize)]
pub(in crate::cognition) struct Projection{
 pub original_root:String,pub slot_identity:String,pub original_force:Option<SpeechForce>,pub source_pins:BTreeSet<String>,pub original_topology:Vec<Value>,pub original_atoms:Vec<Atom>,pub transformed_atoms:Vec<Atom>,pub native_read_only_atoms:Option<Vec<Atom>>,pub exact_role_changes:Vec<Value>,pub replacement:Replacement,
}
fn term_value(kind:&TermKind)->(RoleType,Value){match kind{
 TermKind::Entity{canonical}=>(RoleType::Entity,canonical.clone()),TermKind::Concept{identity,..}=>(RoleType::Concept,json!(identity)),TermKind::Event{identity}=>(RoleType::Event,json!(identity)),TermKind::Variable{name,..}=>(RoleType::Variable,json!({"var":name})),TermKind::Literal{value}=>(RoleType::Literal,value.clone()),TermKind::Structure{value,..}=>(RoleType::Structure,value.clone()),TermKind::Proposition{expression}=>(RoleType::Proposition,json!({"expression":expression})),
}}
fn child_term(graph:&MeaningGraph,root:&str,path:&[String])->Option<String>{let mut id=root.to_owned();for part in path{let node=graph.terms.get(&id)?;let TermKind::Structure{components,..}=&node.term else{return None;};id=components.get(part)?.clone();}Some(id)}
fn operand_kind(v:&Value)->Option<RoleType>{Some(match v["mode"].as_str()?{"named-entity"|"source-resolved-entity"|"exact-entity"=>RoleType::Entity,"source-literal"=>RoleType::Literal,"query-variable"=>RoleType::Variable,"source-coordinated-group"=>RoleType::Group,"existential-description"|"definite-description"|"source-bare-description"|"source-description"=>RoleType::Description,_=>return None})}
fn put_slot(t:&mut Template,kind:RoleType,term:&Value,occurrence:Occurrence,qualifier:Value,executable:bool)->Result<(),String>{
 // Exact graph term identity preserves shared variables/participants.
 // Distinct attributed nominal restrictions do not become one global
 // entity hole merely because their display strings match.
 let identity=digest("control.semantic-context-role-hole",&json!([occurrence.term_identity,kind,qualifier]))?;
 let slot=t.slots.entry(identity.clone()).or_insert_with(||Slot{identity,role_type:kind,occurrences:vec![],original_term:term.clone(),exact_executable_role:executable});
 slot.exact_executable_role&=executable;slot.occurrences.push(occurrence);Ok(())
}
impl Builder{
 pub(in crate::cognition) fn start(graph:&MeaningGraph,root:&str)->Result<Self,String>{
  let node=graph.expressions.get(root).ok_or("E_SOURCE: prior semantic template expression absent")?;let (force,act)=if let Expression::Speech{force,original_act,..}=&node.expression{(Some(*force),Some(original_act.clone()))}else{(None,None)};
  let native=node.scope.mode==ScopeMode::NativeContext&&matches!(force,Some(SpeechForce::Assert|SpeechForce::Question|SpeechForce::Explain|SpeechForce::Count|SpeechForce::Alternative));
  Ok(Self{template:Template{root:root.into(),original_force:force,original_act:act,source_pins:BTreeSet::new(),original_topology:vec![],original_atoms:vec![],slots:BTreeMap::new(),native_read_only_projection_possible:native},pending:vec![root.into()],seen:BTreeSet::new()})
 }
 pub(in crate::cognition) fn complete(&self)->bool{self.pending.is_empty()}
 pub(in crate::cognition) fn finish(self,graph:&MeaningGraph)->Result<Template,String>{if !self.complete(){return Err("E_CONTINUATION: original typed role template incomplete".into());}let mut t=self.template;if t.native_read_only_projection_possible&&graph.native_atoms(&t.root).as_ref()!=Some(&t.original_atoms){t.native_read_only_projection_possible=false;}Ok(t)}
 pub(in crate::cognition) fn step(&mut self,graph:&MeaningGraph,c:&AtomicBool)->Result<(),String>{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native semantic context template".into());}let Some(id)=self.pending.pop()else{return Ok(());};if !self.seen.insert(id.clone()){return Ok(());}let node=graph.expressions.get(&id).ok_or("E_CONTINUATION: original template expression removed")?;let t=&mut self.template;t.source_pins.extend(node.source_pins.iter().cloned());
  t.original_topology.push(json!({"expressionIdentity":id,"originalExpression":node.expression,"originalContextScope":node.scope,"actualSourceQualification":node.qualification,"actualOriginalSourcePins":node.source_pins}));
  if node.scope.mode!=ScopeMode::NativeContext||matches!(node.qualification,Qualification::SourceAttributed|Qualification::Hypothetical|Qualification::Desired|Qualification::Unresolved|Qualification::CompetingInterpretation){t.native_read_only_projection_possible=false;}
  match &node.expression{
   Expression::Atom{atom,argument_terms,..}=>{let ordinal=t.original_atoms.len();t.original_atoms.push(atom.clone());
    if atom.predicate=="source_scoped_predication"{
     let Some(frame)=atom.arguments.get(1)else{t.native_read_only_projection_possible=false;return Ok(());};let Some(frame_term)=argument_terms.get(1)else{return Err("E_INTEGRITY: scoped template frame term".into());};let Some(roles)=frame["roles"].as_array()else{t.native_read_only_projection_possible=false;return Ok(());};
     for(i,row)in roles.iter().enumerate(){let operand=&row["operand"];let Some(kind)=operand_kind(operand)else{continue;};let term_path=vec!["roles".into(),i.to_string(),"operand".into(),"term".into()];let Some(term_id)=child_term(graph,frame_term,&term_path)else{return Err("E_INTEGRITY: original scoped operand term path".into());};
      let mut qualifier=operand.clone();if let Some(obj)=qualifier.as_object_mut(){obj.remove("display");obj.remove("actualNominalHeadPartOfSpeech");if matches!(kind,RoleType::Entity){obj.insert("mode".into(),json!("exact-entity"));}}
      put_slot(t,kind,&operand["term"],Occurrence{expression:id.clone(),atom_ordinal:Some(ordinal),value_path:vec!["arguments".into(),"1".into(),"roles".into(),i.to_string(),"operand".into()],original_value:operand.clone(),role:row["role"].as_str().unwrap_or("scoped-role").into(),term_identity:term_id.clone(),mode:"native-scoped-operand".into(),original_span:None,whole_scoped_operand:true,source_qualification:node.qualification},qualifier,true)?;
      // Attached properties belong to this particular canonical operand.
      // Distinct participants with similar lexical labels do not share
      // one global property slot. Exact mirrored descriptor scopes can
      // produce a read-only native query after verified typed substitution.
      let mut pending=operand["constraints"].as_array().into_iter().flatten().enumerate().map(|(j,v)|(vec!["roles".into(),i.to_string(),"operand".into(),"constraints".into(),j.to_string()],v)).collect::<Vec<_>>();
      while let Some((path,modifier))=pending.pop(){if modifier["lexicalIdentity"].is_object(){let mut lexical_path=path.clone();lexical_path.push("lexicalIdentity".into());if let Some(modifier_term_id)=child_term(graph,frame_term,&lexical_path){let mut value_path=vec!["arguments".into(),"1".into()];value_path.extend(lexical_path);let exact=complete_description_mirror(operand)&&editable_property_tree(modifier);put_slot(t,RoleType::Concept,&modifier["lexicalIdentity"],Occurrence{expression:id.clone(),atom_ordinal:Some(ordinal),value_path,original_value:modifier["lexicalIdentity"].clone(),role:modifier["relation"].as_str().unwrap_or("modifier").into(),term_identity:modifier_term_id,mode:"attributed-lexical-modifier".into(),original_span:None,whole_scoped_operand:false,source_qualification:node.qualification},json!([term_id,row["role"],path[4..],modifier["partOfSpeech"],modifier["relation"],modifier["sourceGrammaticalFeatures"]]),exact)?;}}
       for(j,v)in modifier["children"].as_array().into_iter().flatten().enumerate(){let mut child=path.clone();child.extend(["children".into(),j.to_string()]);pending.push((child,v));}
      }
     }
    }else{for(i,term_id)in argument_terms.iter().enumerate(){let term=graph.terms.get(term_id).ok_or("E_INTEGRITY: original atom role term")?;let(kind,value)=term_value(&term.term);let original=atom.arguments.get(i).ok_or("E_INTEGRITY: original argument role ordinal")?;let executable=matches!(kind,RoleType::Entity|RoleType::Literal|RoleType::Variable);put_slot(t,kind,&value,Occurrence{expression:id.clone(),atom_ordinal:Some(ordinal),value_path:vec!["arguments".into(),i.to_string()],original_value:original.clone(),role:if atom.predicate=="be"&&i==1{"class-concept".into()}else{format!("argument-{}",i+1)},term_identity:term_id.clone(),mode:"native-atom-argument".into(),original_span:None,whole_scoped_operand:false,source_qualification:node.qualification},Value::Null,executable)?;}}
   },
   Expression::SourceRole{roles,..}=>{t.native_read_only_projection_possible=false;for role in roles{let term=graph.terms.get(&role.term).ok_or("E_INTEGRITY: attributed source template role term")?;let(kind,value)=term_value(&term.term);put_slot(t,kind,&value,Occurrence{expression:id.clone(),atom_ordinal:None,value_path:vec![],original_value:value.clone(),role:role.role.clone(),term_identity:role.term.clone(),mode:"source-attributed-role".into(),original_span:role.original_span,whole_scoped_operand:false,source_qualification:node.qualification},json!([role.span_coordinate,role.original_span]),false)?;}},
   Expression::QueryScope{class_constraints,excluded_binding,..}=>{if !class_constraints.is_empty()||excluded_binding.is_some(){t.native_read_only_projection_possible=false;}},
   Expression::Speech{..}|Expression::All{..}=>{},
   _=>t.native_read_only_projection_possible=false,
  }
  self.pending.extend(node.expression.children().into_iter().rev().map(str::to_owned));Ok(())
 }
}
fn read_path<'a>(mut value:&'a Value,path:&[String])->Option<&'a Value>{for key in path{value=if value.is_array(){value.get(key.parse::<usize>().ok()?)?}else{value.get(key)?};}Some(value)}
fn operand_path(occurrence:&Occurrence)->Option<Vec<String>>{
 let path=&occurrence.value_path;if path.len()<8||path[0]!="arguments"||path[1]!="1"||path[2]!="roles"||path[4]!="operand"||path[5]!="constraints"||path.last()?.as_str()!="lexicalIdentity"{return None;}
 Some(path[..5].to_vec())
}
fn complete_description_mirror(operand:&Value)->bool{
 matches!(operand["mode"].as_str(),Some("source-bare-description"|"definite-description"|"existential-description"|"source-description"))&&operand["term"]["descriptionHead"]==operand["head"]&&operand["head"].is_object()&&operand["constraints"].is_array()&&operand["term"]["descriptionConstraints"]==operand["constraints"]
}
fn editable_property_tree(modifier:&Value)->bool{
 matches!((modifier["relation"].as_str(),modifier["partOfSpeech"].as_str()),(Some("amod"),Some("ADJ"))|(Some("advmod"),Some("ADV")))&&modifier["children"].as_array().is_some_and(Vec::is_empty)&&modifier["lexicalIdentity"]["alternatives"].as_array().is_some_and(|v|!v.is_empty())&&modifier["sourceGrammaticalFeatures"].as_array().is_some_and(|v|v.iter().all(|feature|feature.as_str().is_some_and(|f|!f.starts_with("PronType=")&&!f.starts_with("Mood="))))
}
fn property_fragment_fits(occurrence:&Occurrence,row:&Value,replacement:&Replacement)->bool{
 let Some(original)=read_path(row,&occurrence.value_path[..occurrence.value_path.len().saturating_sub(1)])else{return false;};
 let Some(op)=replacement.scoped_operand.as_ref()else{return false;};let f=&replacement.actual_source_operand_receipt;
 let old_features=original["sourceGrammaticalFeatures"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let tag=f["actualOriginalFragmentOperandWitness"]["actualOriginalRoleHead"]["tag"].as_str().unwrap_or("");let current_features=tag.split('|').skip(1).collect::<BTreeSet<_>>();
 // A current explicit negative/modal/temporal feature cannot be erased
 // by inherited scope. Number agreement must not contradict a known
 // original property occurrence; absent features are inherited, not
 // invented. An original negative property itself needs exact current
 // negative-fragment evidence before an executable substitution.
 for feature in &current_features{if feature.starts_with("Polarity=")||feature.starts_with("Mood=")||feature.starts_with("Tense=")||feature.starts_with("Aspect="){if !old_features.contains(feature){return false;}}if feature.starts_with("Number=")&&old_features.iter().any(|v|v.starts_with("Number=")&&v!=feature){return false;}}
 if old_features.contains("Polarity=Neg")&&!current_features.contains("Polarity=Neg"){return false;}
 replacement.role_type==RoleType::Concept&&editable_property_tree(original)&&op["actualNominalHeadPartOfSpeech"]==original["partOfSpeech"]&&op["constraints"].as_array().is_some_and(Vec::is_empty)&&op["head"]==replacement.lexical_identity&&op["term"]["descriptionHead"]==op["head"]&&op["term"]["descriptionConstraints"]==op["constraints"]&&f["actualCompleteOriginalFragmentCoverage"]==true&&f["actualOriginalHeadLexicalIdentity"]==replacement.lexical_identity&&f["actualOriginalCaseRoleMarkers"].as_array().is_some_and(Vec::is_empty)&&replacement.lexical_identity["alternatives"].as_array().is_some_and(|v|!v.is_empty())
}
/// Native description terms duplicate their exact qualifier tree inside the
/// scoped operand. Substitute one typed semantic role in both representations
/// atomically; the original participant identity and every unrelated role
/// remain unchanged. A source-resolved entity is not a new description merely
/// because one of its lexical properties was mentioned differently.
fn replace_occurrence(row:&mut Value,occurrence:&Occurrence,value:&Value,replacement:&Replacement)->Result<bool,String>{
 if occurrence.mode!="attributed-lexical-modifier"{return Ok(replace_path(row,&occurrence.value_path,&occurrence.original_value,value));}
 let Some(path)=operand_path(occurrence)else{return Ok(false);};let Some(before)=read_path(row,&path)else{return Ok(false);};let mirrored=complete_description_mirror(before);
 if !property_fragment_fits(occurrence,row,replacement){return Ok(false);}
 let mut next=before.clone();let modifier_path=&occurrence.value_path[5..];
 if !replace_path(&mut next,modifier_path,&occurrence.original_value,value){return Ok(false);}
 if mirrored{let mut term_path=vec!["term".to_owned(),"descriptionConstraints".to_owned()];term_path.extend_from_slice(&modifier_path[1..]);if !replace_path(&mut next,&term_path,&occurrence.original_value,value)||!complete_description_mirror(&next){return Ok(false);}}
 // The earlier display literally described the old lexical property.
 // Generate the new operand from its actual structure, not those words.
 next.as_object_mut().map(|m|m.remove("display"));
 let old=before.clone();Ok(replace_path(row,&path,&old,&next))
}
fn replace_path(value:&mut Value,path:&[String],old:&Value,replacement:&Value)->bool{
 let mut current=value;for key in path{let next=if current.is_array(){key.parse::<usize>().ok().and_then(|i|current.get_mut(i))}else{current.get_mut(key.as_str())};let Some(next)=next else{return false;};current=next;}if *current!=*old{return false;}*current=replacement.clone();true
}
pub(in crate::cognition) fn types_compatible(slot:RoleType,replacement:RoleType)->bool{
 slot==replacement||slot==RoleType::Variable&&matches!(replacement,RoleType::Entity|RoleType::Literal|RoleType::Concept|RoleType::Description|RoleType::Group)||replacement==RoleType::Variable&&matches!(slot,RoleType::Entity|RoleType::Literal|RoleType::Description|RoleType::Concept|RoleType::Group)||matches!((slot,replacement),(RoleType::Concept,RoleType::Description)|(RoleType::Description,RoleType::Concept))
}
impl Template{
 pub(in crate::cognition) fn apply(&self,slot_id:&str,replacement:&Replacement)->Result<Option<Projection>,String>{
  let Some(slot)=self.slots.get(slot_id)else{return Ok(None);};if !types_compatible(slot.role_type,replacement.role_type){return Ok(None);}let mut rows=self.original_atoms.iter().map(|a|serde_json::to_value(a).map_err(|e|e.to_string())).collect::<Result<Vec<_>,_>>()?;
  let mut executable=self.native_read_only_projection_possible&&slot.exact_executable_role;let mut changes=vec![];
  for occurrence in &slot.occurrences{
   let value=if occurrence.whole_scoped_operand{
    // A standalone property supplies no independently established new
    // noun or participant. It may replace an original property-shaped
    // operand, or an exact attached lexical modifier, but not silently
    // turn the containing entity/description into that property.
    if replacement.role_type==RoleType::Concept&&replacement.scoped_operand.as_ref().is_some_and(|op|matches!(op["actualNominalHeadPartOfSpeech"].as_str(),Some("ADJ"|"ADV")))&&occurrence.original_value["actualNominalHeadPartOfSpeech"]!=replacement.scoped_operand.as_ref().unwrap()["actualNominalHeadPartOfSpeech"]{return Ok(None);}
    let Some(v)=replacement.scoped_operand.as_ref()else{executable=false;changes.push(json!({"actualOriginalRoleOccurrence":occurrence,"actualCurrentSourceReplacement":replacement,"actualStructuredOperandRecompositionRequired":true}));continue;};v.clone()}else if occurrence.mode=="attributed-lexical-modifier"{if !replacement.lexical_identity.is_object(){executable=false;continue;}replacement.lexical_identity.clone()}else{if matches!(replacement.role_type,RoleType::Description|RoleType::Group|RoleType::Concept){executable=false;}replacement.value.clone()};
   if let Some(i)=occurrence.atom_ordinal{let Some(row)=rows.get_mut(i)else{return Err("E_INTEGRITY: template original atom ordinal".into());};if !replace_occurrence(row,occurrence,&value,replacement)?{if occurrence.mode=="attributed-lexical-modifier"{return Ok(None);}return Err("E_INTEGRITY: exact original semantic hole changed".into());}}else{executable=false;}
   changes.push(json!({"actualOriginalRoleOccurrence":occurrence,"actualExactReplacementValue":value,"actualPriorTermEqualityPreservedAcrossOccurrences":true,"actualMirroredNominalConstraintRecomposition":occurrence.mode=="attributed-lexical-modifier"}));
  }
  if changes.is_empty(){return Ok(None);}let transformed=rows.into_iter().map(|v|serde_json::from_value::<Atom>(v).map_err(|e|format!("E_TYPE: contextual role projection: {e}"))).collect::<Result<Vec<_>,_>>()?;if transformed.iter().any(|a|a.validate(false).is_err()){return Ok(None);}
  Ok(Some(Projection{original_root:self.root.clone(),slot_identity:slot_id.into(),original_force:self.original_force,source_pins:self.source_pins.clone(),original_topology:self.original_topology.clone(),original_atoms:self.original_atoms.clone(),native_read_only_atoms:if executable&&!transformed.is_empty(){Some(transformed.clone())}else{None},transformed_atoms:transformed,exact_role_changes:changes,replacement:replacement.clone()}))
 }
}

/// Replay a desired-role *proposal* independently of executable query
/// authority. Exact native goal atoms, role occurrences and topology must
/// survive; no change to the previously admitted goal or world is implied.
pub(in crate::cognition) fn replay_desired_role(graph:&MeaningGraph,root:&str,slot:&str,replacement:&Replacement,expected:&[Atom],work:&mut u64,c:&AtomicBool)->Result<Option<Projection>,String>{
 let Some(node)=graph.expressions.get(root)else{return Ok(None);};if node.scope.mode!=ScopeMode::Desired||!matches!(&node.expression,Expression::Speech{force:SpeechForce::Plan|SpeechForce::Goal,..}){return Ok(None);}
 let mut b=Builder::start(graph,root)?;while !b.complete(){if *work==0{return Ok(None);}*work-=1;b.step(graph,c)?;}
 let t=b.finish(graph)?;let mut original=t.original_atoms.iter().map(Atom::key).collect::<Vec<_>>();let mut wanted=expected.iter().map(Atom::key).collect::<Vec<_>>();original.sort();wanted.sort();if original!=wanted{return Ok(None);}
 let Some(target)=t.slots.get(slot).filter(|v|v.exact_executable_role&&!v.occurrences.is_empty()&&v.occurrences.iter().all(|o|o.atom_ordinal.is_some()&&o.source_qualification==Qualification::Desired))else{return Ok(None);};
 let Some(p)=t.apply(slot,replacement)?else{return Ok(None);};if p.exact_role_changes.len()!=target.occurrences.len()||p.exact_role_changes.iter().any(|r|r.get("actualExactReplacementValue").is_none())||p.transformed_atoms.iter().any(|a|a.validate(true).is_err()){return Ok(None);}
 Ok(Some(p))
}
impl Projection{
 /// Exact source-template replay before an executable read-only meaning
 /// can be used after continuation or a later explicit owner choice.
 pub(in crate::cognition) fn revalidate_native(&self,graph:&MeaningGraph)->Result<bool,String>{
  let Some(expected)=self.native_read_only_atoms.as_ref()else{return Ok(false);};if graph.native_atoms(&self.original_root).as_ref()!=Some(&self.original_atoms)||!self.source_pins.iter().all(|p|graph.sources.contains_key(p)){return Ok(false);}
  let Some(root)=graph.expressions.get(&self.original_root)else{return Ok(false);};if !matches!(&root.expression,Expression::Speech{force,..}if Some(*force)==self.original_force){return Ok(false);}
  for row in &self.original_topology{let Some(id)=row["expressionIdentity"].as_str()else{return Ok(false);};let Some(n)=graph.expressions.get(id)else{return Ok(false);};if row["originalExpression"]!=json!(n.expression)||row["originalContextScope"]!=json!(n.scope)||row["actualSourceQualification"]!=json!(n.qualification)||n.scope.mode!=ScopeMode::NativeContext{return Ok(false);}match &n.expression{Expression::Speech{..}|Expression::Atom{..}|Expression::All{..}=>{},Expression::QueryScope{class_constraints,excluded_binding,..}if class_constraints.is_empty()&&excluded_binding.is_none()=>{},_=>return Ok(false)}}
  let mut atoms=self.original_atoms.iter().map(|a|serde_json::to_value(a).map_err(|e|e.to_string())).collect::<Result<Vec<_>,_>>()?;
  for row in &self.exact_role_changes{let occurrence=serde_json::from_value::<Occurrence>(row["actualOriginalRoleOccurrence"].clone()).map_err(|e|format!("E_TYPE: original contextual role occurrence: {e}"))?;let Some(i)=occurrence.atom_ordinal else{return Ok(false);};let Some(original)=self.original_atoms.get(i)else{return Ok(false);};let Some(expression)=graph.expressions.get(&occurrence.expression)else{return Ok(false);};if !matches!(&expression.expression,Expression::Atom{atom,..}if atom==original)||!graph.terms.contains_key(&occurrence.term_identity){return Ok(false);}let Some(atom)=atoms.get_mut(i)else{return Ok(false);};if occurrence.mode=="attributed-lexical-modifier"&&operand_path(&occurrence).and_then(|path|read_path(atom,&path)).is_none_or(|v|!complete_description_mirror(v)){return Ok(false);}let value=&row["actualExactReplacementValue"];let expected_replacement=if occurrence.whole_scoped_operand{self.replacement.scoped_operand.as_ref()}else if occurrence.mode=="attributed-lexical-modifier"{Some(&self.replacement.lexical_identity)}else{Some(&self.replacement.value)};if expected_replacement!=Some(value)||!replace_occurrence(atom,&occurrence,value,&self.replacement)?{return Ok(false);}}
  let atoms=atoms.into_iter().map(|a|serde_json::from_value::<Atom>(a).map_err(|e|format!("E_TYPE: contextual replay atom: {e}"))).collect::<Result<Vec<_>,_>>()?;Ok(&atoms==expected&&atoms==self.transformed_atoms&&atoms.iter().all(|a|a.validate(false).is_ok()))
 }
}
