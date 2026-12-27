//! Compact only fully superseded adjacent source assertions/revisions.
//! An ordinary correction is a new owner-attributed state, not evidence
//! that the preceding answer was never made. Exact original receipts are
//! retained, including the complete reversible correction chain.
use super::*;
fn atom_set(v:&Value)->Option<BTreeSet<String>>{
 let rows=v.as_array()?;let mut out=BTreeSet::new();for row in rows{let a=decode::<Atom>(row,"actual source revision proposition").ok()?;a.validate(true).ok()?;out.insert(a.key());}if out.is_empty(){None}else{Some(out)}
}
fn prior_replacement(row:&Value,source:&str)->Option<(BTreeSet<String>,BTreeSet<String>)>{
 let receipt=&row["answerReceipt"]["actualMeaningRevisionCommunication"];let binding=&receipt["actualRevisionReceipt"];
 if row["answered"]!=true||receipt["priorPropositionsNotPresentedAsCurrent"]!=true||binding["replacementSource"]!=source{return None;}
 let before=atom_set(&receipt["actualOriginalPriorPropositions"])?;let after=atom_set(&binding["replacementAtoms"])?;
 // Retain every independent new statement; it must not be hidden by
 // focusing on the correction of another proposition.
 if binding["actualIndependentNewAssertionAtoms"].as_array().is_some_and(|v|!v.is_empty()){return None;}
 let native=receipt["actualCurrentReplacementRealizations"].as_array()?;
 let realized=native.iter().filter_map(|r|decode::<Atom>(&r["actualReplacement"],"original replacement surface").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
 if realized!=after{return None;}if before==after{return None;}Some((before,after))
}
fn final_current(s:&Interaction,row:&Value)->Result<bool,String>{
 let receipt=&row["answerReceipt"]["actualMeaningRevisionCommunication"];let Some(realized)=receipt["actualCurrentReplacementRealizations"].as_array()else{return Ok(false);};
 for r in realized{let a=decode::<Atom>(&r["actualReplacement"],"actual retained replacement")?;let proof=s.knowledge.query(&a,s.time)?;
  if proof["status"]!="supported"||proof["closureComplete"]!=true||!proof["positive"].as_array().into_iter().flatten().any(|w|w["belief"]==r["actualCurrentOwnerSourceWitness"]["belief"]&&w["sources"]==r["actualCurrentOwnerSourceWitness"]["sources"]){return Ok(false);}
 }Ok(!realized.is_empty())
}
pub(super) fn consecutive(s:&Interaction,rows:&[Value],start:usize,assertion:bool)->Result<Option<(usize,String,Value)>,String>{
 let first=&rows[start];let language=first["answerLanguage"].as_str().unwrap_or(&s.language);
 let(mut end,mut current)=if assertion{let original=atoms(&first["meaning"])?;if original.is_empty(){return Ok(None);}(start,original.iter().map(Atom::key).collect::<BTreeSet<_>>())}
 else{let Some((_,replacement))=prior_replacement(first,&s.source)else{return Ok(None);};(start,replacement)};
 let mut links=vec![];
 for i in start+1..rows.len(){let next=&rows[i];if next["answerLanguage"].as_str()!=Some(language){break;}let Some((prior,after))=prior_replacement(next,&s.source)else{break;};
  if prior!=current{break;}links.push(json!({"actualSupersededClauseOrdinal":end,"actualReplacementClauseOrdinal":i,"exactPriorPropositionKeys":prior,"exactReplacementPropositionKeys":after,"actualOriginalRevisionReceipt":next["answerReceipt"]["actualMeaningRevisionCommunication"]["actualRevisionReceipt"]}));current=after;end=i;
 }
 if end==start||!final_current(s,&rows[end])?{return Ok(None);}let Some(text)=rows[end]["answer"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};
 Ok(Some((end,text.to_owned(),json!({"actualOriginalSupersessionChain":links,"actualFinalCurrentRevisionCommunication":rows[end]["answerReceipt"]["actualMeaningRevisionCommunication"],"allOriginalSourceClausesAndHistoricalAnswersRetained":true,"actualPriorObsoleteAssertionsNotRepresentedAsCurrent":true,"newWorldTruthNotIndependentlyEstablished":true}))))
}
