//! Source-preserving semantic edits to a previous inquiry. Unchanged
//! operands, polarity, binder equality, exclusions, projection and original
//! reference receipts may not disappear merely because one operand changes.
use super::*;
fn contains(value:&Value,entity:&Value)->bool{value==entity||match value{Value::Array(a)=>a.iter().any(|v|contains(v,entity)),Value::Object(o)=>o.values().any(|v|contains(v,entity)),_=>false}}
fn occurs(atoms:&[Atom],entity:&Value)->bool{atoms.iter().any(|a|a.arguments.iter().any(|v|contains(v,entity)))}
fn dependencies(prior:&Value,old:&[Atom],new:&[Atom])->Result<Value,String>{
 let original=&prior["actualOriginalReferenceMeaningDependencies"];if original.is_null(){return Ok(Value::Null);}
 let fields=original.as_object().ok_or("E_SCOPE: original inquiry reference receipts")?;let mut retained=serde_json::Map::new();
 for(field,rows)in fields{if !matches!(field.as_str(),"sourcePragmaticRoleReferences"|"multilingualDiscourseReferences"){return Err("E_SCOPE: unrecognized original reference obligation".into());}let mut surviving=vec![];
  for row in rows.as_array().ok_or("E_SCOPE: original inquiry reference occurrences")?{let entity=&row["entity"];if !entity.is_string()||!occurs(old,entity)&&!contains(&prior["excludedBinding"],entity){return Err("E_INTEGRITY: original reference has no original operand".into());}
   // A selected source occurrence is dropped only when its entity has
   // disappeared entirely from the revised inquiry. If the entity appears
   // elsewhere, its original proof cannot be silently discarded.
   if occurs(new,entity)||contains(&prior["excludedBinding"],entity){surviving.push(row.clone());}
  }if !surviving.is_empty(){retained.insert(field.clone(),json!(surviving));}
 }
 Ok(if retained.is_empty(){Value::Null}else{Value::Object(retained)})
}
/// Construct a query with identical original semantic operators and only
/// the explicitly selected operand substitutions. The dependency projection
/// is derived from the exact old and new semantic expressions, never from
/// answer values or a candidate-generated claim of preservation.
pub(super) fn construct(prior:&Value,new:Vec<Atom>,changed:&[(usize,usize)])->Result<Value,String>{
 let old=decode::<Vec<Atom>>(&prior["atoms"],"original retained inquiry operands")?;
 if old.len()!=new.len()||old.is_empty()||changed.is_empty(){return Err("E_SCOPE: original inquiry expression extent changed".into());}
 let expected=changed.iter().copied().collect::<BTreeSet<_>>();if expected.len()!=changed.len(){return Err("E_INTEGRITY: repeated source inquiry substitution".into());}
 let mut actual=BTreeSet::new();for(i,(a,b))in old.iter().zip(&new).enumerate(){if a.predicate!=b.predicate||a.negative!=b.negative||a.arguments.len()!=b.arguments.len(){return Err("E_SCOPE: inquiry revision changed unrelated predicate or polarity".into());}b.validate(false)?;for(j,(a,b))in a.arguments.iter().zip(&b.arguments).enumerate(){if a!=b{actual.insert((i,j));}}}
 if actual!=expected{return Err("E_SCOPE: changed inquiry operands differ from the selected source occurrences".into());}
 query::validate_exclusion(&new,prior.get("excludedBinding").filter(|v|!v.is_null()))?;
 let refs=dependencies(prior,&old,&new)?;let mut revised=prior.clone();revised["atoms"]=json!(new);if refs.is_null(){revised.as_object_mut().map(|m|m.remove("actualOriginalReferenceMeaningDependencies"));}else{revised["actualOriginalReferenceMeaningDependencies"]=refs;}Ok(revised)
}
pub(super) fn validate(s:&Interaction,prior:&Value,revised:&Value,changed:&Value)->Result<bool,String>{
 let changes=decode::<Vec<(usize,usize)>>(changed,"selected exact inquiry role occurrences")?;let atoms=decode::<Vec<Atom>>(&revised["atoms"],"revised original native inquiry")?;let expected=construct(prior,atoms,&changes)?;
 if &expected!=revised{return Err("E_INTEGRITY: revised inquiry changed non-selected semantic metadata or reference lineage".into());}
 Ok(super::super::super::discourse_purpose::original_query_references_live(s,&expected))
}
/// The query descriptor is a retained proof contract; ordinary meaning
/// stores selected source occurrence receipts in its existing fields.
/// Re-materialize them rather than leaving an opaque extra descriptor key
/// which the later ordinary descriptor correctly rejects as unknown input.
pub(super) fn materialize(meaning:&mut Value){let refs=meaning.as_object_mut().and_then(|m|m.remove("actualOriginalReferenceMeaningDependencies")).unwrap_or_default();if let Some(fields)=refs.as_object(){for(field,rows)in fields{if matches!(field.as_str(),"sourcePragmaticRoleReferences"|"multilingualDiscourseReferences"){meaning[field]=rows.clone();}}}}
/// The replacement expression can itself refer to an earlier source
/// participant. Carry only the selected replacement witness (not the
/// rejected contrast anchor) into the ordinary current reference contract.
/// A delayed explicit selection revalidates the exact retained witness.
pub(super) fn selected_references(s:&Interaction,meaning:&mut Value,witness:&Value,confirmed:bool)->Result<bool,String>{
 let mut pending=vec![witness];let mut refs=serde_json::Map::<String,Value>::new();let atoms=decode::<Vec<Atom>>(&meaning["atoms"],"source inquiry replacement reference scope")?;
 while let Some(w)=pending.pop(){
  for field in ["actualOriginalFragmentNominalRoleWitness","actualOriginalFragmentPronounRoleWitness","actualNativeSourceRoleReference","actualSelectedNominalRoleWitness"]{let source=&w[field];if !source.is_object()||!source["entity"].is_string()||!occurs(&atoms,&source["entity"]){continue;}
   let mut row=source.clone();let field=if row["actualSourceOccurrenceIdentity"].is_string(){if confirmed&&row["evidence"].is_object(){if row["evidence"]["actualReferenceRequiresExplicitChoice"]==true{row["evidence"]["actualOwnerConfirmedSourceOccurrenceReference"]=json!(true);}if row["evidence"]["actualSourceDescriptionBinding"].is_object(){row["evidence"]["actualOwnerConfirmedDescriptionReference"]=json!(true);}}"multilingualDiscourseReferences"}
    else if row["actualOccurrenceIdentity"].is_string(){if confirmed&&row["actualReferenceRequiresExplicitChoice"]==true{row["actualOwnerConfirmedSourceOccurrenceReference"]=json!(true);}"sourcePragmaticRoleReferences"}else{continue;};
   let rows=refs.entry(field).or_insert_with(||json!([])).as_array_mut().ok_or("E_SCOPE: selected replacement reference rows")?;if !rows.contains(&row){rows.push(row);}
  }
  if let Some(inner)=w.get("actualCurrentFragmentSourceRole").filter(|v|v.is_object()){pending.push(inner);}
 }
 let exact=Value::Object(refs.clone());if !super::super::super::referent_context::correction_references_live(s,&exact){return Ok(false);}
 for(field,rows)in refs{if meaning[&field].is_null(){meaning[&field]=json!([]);}let target=meaning[&field].as_array_mut().ok_or("E_SCOPE: original retained inquiry reference array")?;for row in rows.as_array().into_iter().flatten(){if !target.contains(row){target.push(row.clone());}}}
 Ok(true)
}
