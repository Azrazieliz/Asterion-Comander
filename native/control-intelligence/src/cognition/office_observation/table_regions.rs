//! Source-native sparse worksheet table-region hypotheses. Original cell
//! coordinates, gaps and observed typed row consistency establish candidate
//! header/record partitions. Distinct side-by-side/stacked regions are kept;
//! ambiguous overlapping alternatives are not treated as original schema.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug)]
pub(super) struct Column{pub index:u32,pub label:String,pub header:Value}
#[derive(Clone,Debug)]
pub(super) struct Region{pub header_row:u64,pub left:u32,pub right:u32,pub last_row:u64,pub columns:Vec<Column>,pub rows:Vec<(u64,BTreeMap<u32,Value>)>,pub score:u64,pub evidence:Value}
pub(super) fn address(s:&str)->Option<(u32,u64)>{let i=s.find(|c:char|c.is_ascii_digit())?;let(col,row)=s.split_at(i);if col.is_empty()||!col.bytes().all(|b|b.is_ascii_uppercase()){return None;}let mut n=0u32;for c in col.bytes(){n=n.checked_mul(26)?.checked_add((c-b'A'+1)as u32)?;}let r=row.parse::<u64>().ok()?;if n==0||r==0{return None;}Some((n,r))}
pub(super) fn value_of(c:&Value)->&Value{if c["nativeFormulaDerivation"]["state"]=="derived"{&c["nativeFormulaDerivation"]["derivedValue"]}else{&c["value"]}}
fn kind_of(c:&Value)->&str{if c["nativeFormulaDerivation"]["state"]=="derived"{let v=value_of(c);if v.is_number(){"number"}else if v.is_boolean(){"boolean"}else if v.is_string(){"text"}else{"blank"}}else{c["kind"].as_str().unwrap_or("")}}
fn value(c:&Value)->bool{(!c["formula"].is_string()||c["nativeFormulaDerivation"]["state"]=="derived")&&!value_of(c).is_null()&&matches!(kind_of(c),"number"|"boolean"|"text"|"iso-date-text")}
fn header(c:&Value)->Option<&str>{if c["formula"].is_null()&&c["kind"]=="text"{c["value"].as_str().filter(|s|!s.trim().is_empty())}else{None}}
fn overlaps(a:&Region,b:&Region)->bool{a.header_row<=b.last_row&&b.header_row<=a.last_row&&a.left<=b.right&&b.left<=a.right}
pub(super) fn infer(sheet:&Value)->Result<(Vec<Region>,Vec<Value>),String>{
 let cells=sheet["cells"].as_array().ok_or("E_TYPE: actual original worksheet cells")?;let mut grid=BTreeMap::<u64,BTreeMap<u32,Value>>::new();
 for c in cells{if let Some((col,row))=c["address"].as_str().and_then(address){if value(c){grid.entry(row).or_default().insert(col,c.clone());}}}
 let mut candidates=Vec::<Region>::new();
 for (&row,cells) in &grid{
  // Consecutive labelled original columns form a header candidate. A gap
  // is a meaningful boundary for distinct side-by-side table hypotheses.
  let mut runs=Vec::<Vec<Column>>::new();let mut run=Vec::<Column>::new();
  for (&index,cell) in cells{let Some(label)=header(cell)else{if !run.is_empty(){runs.push(std::mem::take(&mut run));}continue;};if run.last().is_some_and(|prior|prior.index+1!=index){runs.push(std::mem::take(&mut run));}run.push(Column{index,label:label.into(),header:cell.clone()});}if !run.is_empty(){runs.push(run);}
  for columns in runs{if columns.len()<2||columns.len()>256{continue;}let unique=columns.iter().map(|c|c.label.trim().to_lowercase()).collect::<BTreeSet<_>>();if unique.len()!=columns.len(){continue;}
   let left=columns[0].index;let right=columns.last().unwrap().index;let mut regions=vec![];let mut observed_types=BTreeMap::<u32,BTreeMap<String,usize>>::new();let mut previous=row;
   for (&r,fields) in grid.range((row+1)..){if r>previous+1{break;}let selected=fields.range(left..=right).filter(|(_,c)|value(c)).map(|(i,c)|(*i,c.clone())).collect::<BTreeMap<_,_>>();if selected.is_empty(){break;}
    // A row after a type-stable numeric/boolean region consisting wholly
    // of new text labels may be a stacked header; retain as separate.
    let all_text=selected.len()>=2&&selected.values().all(|c|header(c).is_some());
    let prior_typed=observed_types.values().any(|k|k.get("number").copied().unwrap_or(0)>0||k.get("boolean").copied().unwrap_or(0)>0);
    if all_text&&prior_typed&&selected.len()==columns.len(){break;}
    for(col,c)in &selected{*observed_types.entry(*col).or_default().entry(kind_of(c).into()).or_default()+=1;}
    regions.push((r,selected));previous=r;
   }
   if regions.is_empty(){continue;}
   let occupied=regions.iter().map(|(_,r)|r.len()).sum::<usize>();let possible=regions.len()*columns.len();let agreement=observed_types.values().map(|k|k.values().copied().max().unwrap_or(0)).sum::<usize>();let nontext=observed_types.values().filter(|k|k.get("number").copied().unwrap_or(0)>0||k.get("boolean").copied().unwrap_or(0)>0).count();
   let leading_boundary=grid.get(&row.saturating_sub(1)).is_none_or(|prior|prior.range(left..=right).next().is_none());
   let score=(regions.len().min(64)*6+columns.len()*2+occupied*20/possible.max(1)+agreement*30/occupied.max(1)+nontext*8+if leading_boundary{12}else{0})as u64;
   let evidence=json!({"actualHeaderRow":row,"actualFirstColumn":left,"actualLastColumn":right,"actualDataRows":regions.iter().map(|(n,_)|*n).collect::<Vec<_>>(),"actualPopulatedCells":occupied,"possibleCellsInCandidateRectangle":possible,"actualColumnTypeAgreementCount":agreement,"columnsWithActualNumericOrBooleanValues":nontext,"originalLeadingRowGap":leading_boundary,"hypothesisScore":score,"headerMeaningEstablished":false,"actualOriginalCellCoordinatesPreserved":true});
   candidates.push(Region{header_row:row,left,right,last_row:previous,columns,rows:regions,score,evidence});
  }
 }
 candidates.sort_by(|a,b|b.score.cmp(&a.score).then(a.header_row.cmp(&b.header_row)).then(a.left.cmp(&b.left)));let mut accepted:Vec<Region>=vec![];let mut uncertain=vec![];let mut excluded=Vec::<Region>::new();
 for candidate in candidates{if excluded.iter().any(|r|overlaps(r,&candidate)){continue;}if let Some(prior)=accepted.iter().find(|r|overlaps(r,&candidate)){
   // Do not silently use two nearly equally supported overlapping schemas.
   if prior.score.saturating_sub(candidate.score)<=3{uncertain.push(json!({"reason":"overlapping near-equal source header hypotheses","first":prior.evidence,"second":candidate.evidence}));excluded.push(prior.clone());excluded.push(candidate);accepted.retain(|r|!excluded.iter().any(|x|overlaps(x,r)));}continue;
  }accepted.push(candidate);}
 accepted.sort_by_key(|r|(r.header_row,r.left));Ok((accepted,uncertain))
}
