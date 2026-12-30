//! Reopen original correction occurrences independently of later answer text.
//! The source atom is not an identity of the originally referred participant.
use super::*;

pub(super) fn occurrence<'a>(record:&'a Value,index:usize)->Option<&'a Value>{record["foreignMeaning"]["actualOriginalCorrectionClauseOccurrences"].as_array()?.get(index)}
pub(super) fn occurrence_live(s:&Interaction,source:&Value,offset:u64,text:&str,index:usize,atom:&Value,row:&Value)->bool{
 if row["actualOriginalCorrectionAtomOrdinal"].as_u64()!=Some(index as u64)||row["actualOriginalAtom"]!=*atom{return false;}
 let Some((a,b))=row["actualOriginalClauseLocalSpan"][0].as_u64().zip(row["actualOriginalClauseLocalSpan"][1].as_u64())else{return false;};
 let Some(raw)=text.get(a as usize..b as usize)else{return false;};let Some((x,y))=offset.checked_add(a).zip(offset.checked_add(b))else{return false;};
 if row["actualOriginalClauseSpan"]!=json!([x,y])||row["actualOriginalClauseTextSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return false;}
 let Some((clause,within))=row["actualOriginalClauseOrdinal"].as_u64().zip(row["actualOriginalAtomWithinClauseOrdinal"].as_u64())else{return false;};
 let Ok(id)=digest("control.original-correction-atom-occurrence",&json!([source,x,y,clause,within,atom]))else{return false;};if row["actualOriginalCorrectionAtomOccurrenceIdentity"]!=id{return false;}
 let Some(args)=atom["arguments"].as_array()else{return false;};let Some(roles)=row["actualOriginalRoleOccurrenceBindings"].as_array()else{return false;};if args.len()!=roles.len(){return false;}
 for(i,(argument,role))in args.iter().zip(roles).enumerate(){if role["actualOriginalArgumentPosition"].as_u64()!=Some(i as u64)||role["actualOriginalArgumentValue"]!=*argument||role["actualSourceRoleOccurrenceNotRawNameIdentity"]!=true{return false;}
  let span=&role["actualExactOriginalRoleSpan"];if !span.is_null(){let Some((l,r))=span[0].as_u64().zip(span[1].as_u64())else{return false;};if !(x<=l&&l<r&&r<=y)||text.get((l-offset)as usize..(r-offset)as usize).is_none(){return false;}}
  if !digest("control.original-correction-role-occurrence",&json!([id,i,span,argument])).is_ok_and(|v|role["actualOriginalRoleOccurrenceIdentity"]==v){return false;}
  if let Some(shared)=role["actualIndependentlyQualifiedSharedAntecedentIdentity"].as_str(){let reference=&role["actualOriginalSourceReferenceWitness"];if reference["entity"]!=*argument||!foreign_roles::correction_antecedent_identity(s,reference).is_some_and(|v|v==shared){return false;}}
 }
 true
}
pub(super) fn clause_record(s:&Interaction,plan:&Value,index:usize,atom:&Atom)->Result<Value,String>{
 let record=&plan["record"];let Some(row)=occurrence(record,index)else{if record["foreignMeaning"]["actualOriginalCorrectionClauseOccurrences"].is_array(){return Err("E_INTEGRITY: missing original correction occurrence".into());}return Ok(record.clone());};
 let text=record["originalText"].as_str().ok_or("E_INTEGRITY: original correction text")?;let offset=plan["originalSourceTextOffset"].as_u64().ok_or("E_INTEGRITY: original correction source offset")?;
 if !occurrence_live(s,&record["originalSource"],offset,text,index,&json!(atom),row){return Err("E_INTEGRITY: original correction occurrence changed".into());}
 let clause=row["actualOriginalClauseOrdinal"].as_u64().ok_or("E_INTEGRITY: original correction clause ordinal")? as usize;
 let reading=&record["foreignMeaning"]["foreignRoleShape"]["originalIndependentCorrectionClauses"][clause]["sourceReading"];
 let within=row["actualOriginalAtomWithinClauseOrdinal"].as_u64().unwrap_or(u64::MAX)as usize;
 if reading["meaning"]["atoms"].get(within)!=Some(&json!(atom))||reading["sourceEvidence"]["completeSourceCoverage"]!=true{return Err("E_INTEGRITY: original independent correction scope changed".into());}
 let mut local=record.clone();local["foreignMeaning"]=reading["meaning"].clone();if local["foreignMeaning"]["foreignRoleShape"].is_null(){local["foreignMeaning"]["foreignRoleShape"]=reading["sourceEvidence"].clone();}local["clauseSpan"]=row["actualOriginalClauseLocalSpan"].clone();local["actualOriginalCorrectionAtomOccurrence"]=row.clone();Ok(local)
}
pub(super) fn binding_key(s:&Interaction,domain:&Value,source:usize)->Option<String>{
 let occurrence=&domain["actualOriginalCorrectionAtomOccurrence"];let role=occurrence["actualOriginalRoleOccurrenceBindings"].get(source)?;
 if let Some(shared)=role["actualIndependentlyQualifiedSharedAntecedentIdentity"].as_str(){if foreign_roles::correction_antecedent_identity(s,&role["actualOriginalSourceReferenceWitness"]).as_deref()!=Some(shared){return None;}return Some(json!(["qualified-source-antecedent",shared]).to_string());}
 Some(json!(["original-source-role-occurrence",role["actualOriginalRoleOccurrenceIdentity"].as_str()?]).to_string())
}
/// Unbound repeated source labels do not establish that different target
/// participants are interchangeable. Exact identity/opposition remains
/// automatic; a changed lexical participant requires independent grounds.
pub(super) fn unresolved_repeated_role(plan:&Value,index:usize,original:&Atom,row:&Value)->bool{
 let Some(occurrence)=occurrence(&plan["record"],index)else{return false;};
 let Ok(target)=decode::<Atom>(&row["replacementAtom"],"source occurrence target")else{return false;};
 for(i,value)in original.arguments.iter().enumerate(){if !value.is_string()||original.predicate=="be"&&i==1||occurrence["actualOriginalRoleOccurrenceBindings"][i]["actualIndependentlyQualifiedSharedAntecedentIdentity"].is_string()||target.arguments.contains(value){continue;}
  if plan["originalAtoms"].as_array().into_iter().flatten().enumerate().any(|(j,a)|j!=index&&a["arguments"].as_array().is_some_and(|v|v.contains(value))){return true;}
 }false
}

/// Same target availability is not identity of independently grounded
/// antecedents. Keep known distinct references apart when an otherwise
/// equivalent physical source correction would erase an obligation.
pub(super) fn compatible_shared_references(s:&Interaction,a:&Value,b:&Value)->bool{
 let ids=|row:&Value|->Option<BTreeSet<String>>{let mut result=BTreeSet::new();for role in row["actualOriginalRoleOccurrenceBindings"].as_array().into_iter().flatten(){if let Some(id)=role["actualIndependentlyQualifiedSharedAntecedentIdentity"].as_str(){if foreign_roles::correction_antecedent_identity(s,&role["actualOriginalSourceReferenceWitness"]).as_deref()!=Some(id){return None;}result.insert(id.to_owned());}}Some(result)};
 ids(a).zip(ids(b)).is_some_and(|(x,y)|x==y)
}
