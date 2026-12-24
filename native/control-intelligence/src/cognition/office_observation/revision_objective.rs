//! Objective-directed isolated revision planning over actual observed Office
//! structure. Source headers, row labels and shape texts supply roles, not
//! domain-specific operation vocabularies. Ambiguous source identities are
//! unresolved rather than guessed. Plan is review evidence, not execution.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn contains(haystack:&str,needle:&str)->bool{let hay=words(haystack);let n=words(needle);!n.is_empty()&&hay.windows(n.len()).any(|x|x==n)}
fn split_case<'a>(s:&'a str,delim:&str,last:bool)->Option<(&'a str,&'a str)>{let lower=s.to_ascii_lowercase();let i=if last{lower.rfind(delim)?}else{lower.find(delim)?};Some((&s[..i],&s[i+delim.len()..]))}
fn unquote(s:&str)->&str{let s=s.trim().trim_end_matches(['.',';','!','?']).trim();if s.len()>=2&&((s.starts_with('"')&&s.ends_with('"'))||(s.starts_with('\'')&&s.ends_with('\''))){&s[1..s.len()-1]}else{s}}
fn address(s:&str)->Option<(&str,u64)>{let i=s.find(|c:char|c.is_ascii_digit())?;let(col,row)=s.split_at(i);if col.is_empty()||!col.bytes().all(|b|b.is_ascii_uppercase()){return None;}Some((col,row.parse().ok()?))}
fn value(s:&str,kind:&str)->Option<Value>{let trimmed=s.trim().trim_end_matches([';','?','!']).trim();if trimmed.starts_with('"')||trimmed.starts_with('\''){return Some(json!(unquote(trimmed)));}match kind{
 "number"=>serde_json::from_str::<Value>(trimmed.trim_end_matches('.')).ok().filter(Value::is_number),"boolean"=>match trimmed.trim_end_matches('.').to_ascii_lowercase().as_str(){"true"|"yes"=>Some(json!(true)),"false"|"no"=>Some(json!(false)),_=>None},"text"|"iso-date-text"=>Some(json!(unquote(trimmed))),"blank"=>Some(json!(unquote(trimmed))),_=>None}}
fn spreadsheet(model:&Value,objective:&str)->Result<(Value,Value),String>{
 let (lhs,rhs)=split_case(objective," to ",true).or_else(||split_case(objective," with ",true)).ok_or("Replacement value is not established.")?;
 let (field_phrase,row_phrase)=split_case(lhs," for ",false).or_else(||split_case(lhs," in row ",false)).ok_or("Select a unique actual header and row label (the requested value is not enough).")?;
 let mut options=vec![];
 for sheet in model["worksheets"].as_array().into_iter().flatten(){let cells=sheet["cells"].as_array().ok_or("Actual worksheet cells unavailable.")?;let mut rows=BTreeMap::<u64,Vec<(&str,&Value)>>::new();
  for c in cells{let Some((col,row))=c["address"].as_str().and_then(address)else{continue;};rows.entry(row).or_default().push((col,c));}
  let Some((header_row,headers))=rows.iter().find(|(_,cells)|cells.iter().filter(|(_,c)|c["kind"]=="text"&&c["value"].as_str().is_some_and(|s|!s.trim().is_empty())).count()>=2)else{continue;};
  for(col,header)in headers{let Some(label)=header["value"].as_str()else{continue;};if !contains(field_phrase,label){continue;}let named_sheet=sheet["name"].as_str().is_some_and(|s|contains(field_phrase,s)||contains(row_phrase,s));
   for(row,items)in rows.range((header_row+1)..){let matched=items.iter().filter(|(_,cell)|cell["value"].as_str().is_some_and(|text|contains(row_phrase,text))).map(|(_,c)|(*c).clone()).collect::<Vec<_>>();
    if matched.is_empty(){continue;}let Some((_,target))=items.iter().find(|(candidate,_)|candidate==col)else{continue;};if !target["formula"].is_null(){continue;}let Some(replacement)=target["kind"].as_str().and_then(|kind|value(rhs,kind))else{continue;};
    if replacement==target["value"]{continue;}let edit=json!({"sheet":sheet["name"],"cell":target["address"],"expectedValue":target["value"],"expectedKind":target["kind"],"replacement":replacement});
    let witness=json!({"sheetPartSha256":sheet["partSha256"],"observedHeader":header,"matchedOriginalRowCells":matched,"targetCell":target,"actualRow":row,"sourceRoleInference":"unique actual header + original row label, exact coordinate"});options.push((named_sheet,edit,witness));
   }
  }
 }
 if options.iter().any(|r|r.0){options.retain(|r|r.0);}
 if options.len()!=1{return Err(format!("The objective matched {} distinct actual cells; confirm the exact sheet/header/row or replacement type.",options.len()));}let(_,edit,witness)=options.remove(0);Ok((edit,witness))
}
fn presentation(model:&Value,objective:&str)->Result<(Value,Value),String>{
 let (lhs,rhs)=split_case(objective," with ",true).or_else(||split_case(objective," to ",true)).ok_or("Replacement text is not established.")?;
 let replacement=unquote(rhs);if replacement.is_empty(){return Err("Replacement text is empty.".into());}let mut candidates=vec![];
 for slide in model["slides"].as_array().into_iter().flatten(){for shape in slide["shapes"].as_array().into_iter().flatten(){let Some(text)=shape["text"].as_str().filter(|s|!s.is_empty())else{continue;};
 if shape["textRuns"]!=1||!contains(lhs,text)||text==replacement{continue;}let edit=json!({"slideId":slide["slideId"],"shapeId":shape["shapeId"],"expectedText":text,"replacementText":replacement});let evidence=json!({"actualSlidePartSha256":slide["partSha256"],"actualOriginalShape":shape,"sourceRoleInference":"unique actual editable shape text"});candidates.push((edit,evidence));}}
 if candidates.len()!=1{return Err(format!("The objective matched {} exact editable text shapes; identify one original shape.",candidates.len()));}Ok(candidates.remove(0))
}
pub(super) fn plan(q:&Value,model:&Value)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_TYPE: original owner Office revision objective")?;
 let clauses=objective.split(';').map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>();if clauses.is_empty()||clauses.len()>64{return Err("E_RESOURCE: original revision objectives count".into());}
 let mut edits=vec![];let mut witnesses=vec![];let mut failures=vec![];let mut seen=BTreeSet::new();
 for clause in clauses{let planned=if model["kind"]=="spreadsheet"{spreadsheet(model,clause)}else{presentation(model,clause)};
  match planned{Ok((edit,witness))=>{let key=if model["kind"]=="spreadsheet"{format!("{}:{}",edit["sheet"],edit["cell"])}else{format!("{}:{}",edit["slideId"],edit["shapeId"])};if !seen.insert(key){failures.push(json!({"objective":clause,"reason":"Repeated target revision requires owner clarification."}));}else{edits.push(edit);witnesses.push(witness);}},Err(reason)=>failures.push(json!({"objective":clause,"reason":reason}))}
 }
 let body=json!({"sourceRoot":q["sourceRoot"],"originalSha256":q["sha256"],"mime":q["mime"],"originalObjective":objective,"edits":edits,"selectionEvidence":witnesses,"unresolvedObjectives":failures});
 let digest=asterion_store::persistence::hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?);Ok(json!({"schema":"asterion.control.office-owner-review-plan/1","state":if failures.is_empty()&&!edits.is_empty(){"review-required"}else{"unresolved-owner-objective"},"body":body,"planSha256":digest,"ownerReviewRequired":true,"originalSourceModified":false,"candidateProduced":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
