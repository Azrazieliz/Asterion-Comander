//! Acquire a scientific model contract from a natural objective and original
//! numeric table. Exact source field/provenance grounding, declared/empirical
//! uncertainty and source-separated assessment are prerequisites, not guesses.
use super::{science_discovery,science_skill_candidate};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug)]struct Unit{dimensions:BTreeMap<String,i32>,scale:f64,offset:f64,basis:String}
#[derive(Clone,Debug)]struct Column{original:String,name:String,words:Vec<String>,unit:Option<String>}
#[derive(Clone)]struct Token{word:String,start:usize,end:usize}
#[derive(Clone)]struct Mention{column:usize,start:usize,end:usize}
fn txt<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_EVIDENCE: original scientific {k}"))}
fn number(s:&str)->Option<f64>{s.trim().parse::<f64>().ok().filter(|x|x.is_finite()&&x.abs()<1e100)}
fn tokens(text:&str)->Vec<Token>{let mut out=vec![];let mut start=None;for(i,c)in text.char_indices(){if c.is_alphanumeric(){if start.is_none(){start=Some(i);}}else if let Some(s)=start.take(){out.push(Token{word:text[s..i].to_lowercase(),start:s,end:i});}}if let Some(s)=start{out.push(Token{word:text[s..].to_lowercase(),start:s,end:text.len()});}out}
fn canonical(s:&str)->String{let mut out=String::new();let mut separator=false;for c in s.chars(){if c.is_ascii_alphanumeric(){if separator&&!out.is_empty(){out.push('_');}separator=false;out.push(c.to_ascii_lowercase());}else{separator=true;}}out}
fn identifier(s:&str)->bool{!s.is_empty()&&s.len()<=40&&s.as_bytes()[0].is_ascii_alphabetic()&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn header(s:&str)->Result<Column,String>{let original=s.trim().to_owned();let (name,unit)=if original.ends_with(']'){if let Some(i)=original.rfind('['){(original[..i].trim(),Some(original[i+1..original.len()-1].trim().to_owned()))}else{return Err("E_TYPE: malformed source unit header".into());}}else{(original.as_str(),None)};
 let ascii=canonical(name);let name_id=if identifier(&ascii){ascii}else if name.is_empty(){return Err("E_TYPE: original scientific field name is empty".into());}else{format!("field_{}",&asterion_store::persistence::hash(name.as_bytes())[..24])};
 Ok(Column{original:original.clone(),name:name_id,words:tokens(name).into_iter().map(|t|t.word).collect(),unit})}
/// Bounded RFC4180-style comma-separated text: quotes and escaped quotes
/// preserve original fields, CRLF and LF accepted, no invented missing cells.
fn csv_with_memory(text:&str,memory:u64)->Result<Vec<Vec<String>>,String>{if (text.len()as u64).saturating_mul(16)>memory{return Err("E_RESOURCE: actual original scientific table source extent".into());}
 let mut chars=text.trim_start_matches('\u{feff}').chars().peekable();let mut rows=vec![];let mut row=vec![];let mut field=String::new();let mut quoted=false;let mut after=false;let mut touched=false;
 while let Some(c)=chars.next(){if quoted{if c=='"'{if chars.peek()==Some(&'"'){chars.next();field.push('"');}else{quoted=false;after=true;}}else{field.push(c);}continue;}
  if after&&!matches!(c,','|'\n'|'\r'){return Err("E_TYPE: unexpected text after quoted CSV field".into());}
  match c{'"' if field.is_empty()&&!after=>{quoted=true;touched=true;},'"'=>return Err("E_TYPE: malformed quote in original CSV field".into()),','=>{row.push(std::mem::take(&mut field));after=false;touched=true;},'\n'|'\r'=>{if c=='\r'&&chars.peek()==Some(&'\n'){chars.next();}row.push(std::mem::take(&mut field));if touched||row.iter().any(|x|!x.trim().is_empty()){rows.push(std::mem::take(&mut row));}else{row.clear();}touched=false;after=false;},_=>{field.push(c);touched=true;}}
  
 }
 if quoted{return Err("E_TYPE: unterminated original CSV quote".into());}
 if touched||!row.is_empty()||!field.is_empty(){row.push(field);rows.push(row);}
 if rows.len()<2||rows[0].is_empty()||rows.iter().any(|r|r.len()!=rows[0].len()){return Err("E_TYPE: exact rectangular original scientific table".into());}Ok(rows)}
fn dims(items:&[(&str,i32)])->BTreeMap<String,i32>{items.iter().map(|(k,n)|(k.to_string(),*n)).collect()}
fn atom(unit:&str)->Option<(BTreeMap<String,i32>,f64)>{let d=|k:&str|dims(&[(k,1)]);Some(match unit{
 "1"|"rad"|"dimensionless"=>(BTreeMap::new(),1.),"%"=>(BTreeMap::new(),0.01),"m"=>(d("length"),1.),"cm"=>(d("length"),0.01),"mm"=>(d("length"),0.001),"km"=>(d("length"),1000.),"s"=>(d("time"),1.),"ms"=>(d("time"),0.001),"min"=>(d("time"),60.),"h"=>(d("time"),3600.),"kg"=>(d("mass"),1.),"g"=>(d("mass"),0.001),"mg"=>(d("mass"),1e-6),"A"=>(d("electric_current"),1.),"K"=>(d("temperature"),1.),"mol"=>(d("amount"),1.),"cd"=>(d("luminous_intensity"),1.),
 "Hz"=>(dims(&[("time",-1)]),1.),"N"=>(dims(&[("mass",1),("length",1),("time",-2)]),1.),"Pa"=>(dims(&[("mass",1),("length",-1),("time",-2)]),1.),"kPa"=>(dims(&[("mass",1),("length",-1),("time",-2)]),1000.),"J"=>(dims(&[("mass",1),("length",2),("time",-2)]),1.),"W"=>(dims(&[("mass",1),("length",2),("time",-3)]),1.),"kW"=>(dims(&[("mass",1),("length",2),("time",-3)]),1000.),"C"=>(dims(&[("electric_current",1),("time",1)]),1.),"V"=>(dims(&[("mass",1),("length",2),("time",-3),("electric_current",-1)]),1.),"ohm"|"Ω"=>(dims(&[("mass",1),("length",2),("time",-3),("electric_current",-2)]),1.),"L"=>(dims(&[("length",3)]),0.001),"mL"=>(dims(&[("length",3)]),1e-6),_=>return None})}
fn unit(column:&Column)->Unit{
 let Some(original)=column.unit.as_deref().filter(|s|!s.is_empty())else{return Unit{dimensions:dims(&[(format!("unknown_{}",column.name.chars().take(30).collect::<String>()).as_str(),1)]),scale:1.,offset:0.,basis:"source-unit-not-declared-opaque-dimension".into()};};
 if matches!(original,"degC"|"°C"){return Unit{dimensions:dims(&[("temperature",1)]),scale:1.,offset:273.15,basis:"explicit-source-affine-temperature-to-SI".into()};}
 let mut powers=BTreeMap::<String,i32>::new();let mut scale=1f64;let mut valid=true;let mut parsed_atoms=0usize;let normalized=original.replace('·',"*").replace(' ',"*");let mut first=true;
 for side in normalized.split('/'){let sign=if first{1}else{-1};first=false;for part in side.split('*').filter(|s|!s.is_empty()){let(token,exp)=part.split_once('^').map(|(a,b)|(a,b.parse::<i32>().ok())).unwrap_or((part,Some(1)));let Some(exp)=exp.filter(|e|e.unsigned_abs()<=8)else{valid=false;break;};let Some((dimensions,factor))=atom(token)else{valid=false;break;};let exp=exp*sign;parsed_atoms+=1;scale*=factor.powi(exp);for(k,v)in dimensions{*powers.entry(k).or_default()+=v*exp;}}}
 powers.retain(|_,v|*v!=0);
 if valid&&parsed_atoms>0&&scale.is_finite()&&scale>0.&&powers.values().all(|p|p.unsigned_abs()<=16){return Unit{dimensions:powers,scale,offset:0.,basis:"explicit-known-source-unit-converted-to-SI".into()};}
 let normalized=canonical(original);let name=format!("unit_{}",if normalized.is_empty(){column.name.chars().take(32).collect::<String>()}else{normalized.chars().take(34).collect::<String>()});Unit{dimensions:dims(&[(name.as_str(),1)]),scale:1.,offset:0.,basis:"explicit-unresolved-source-unit-preserved-as-opaque-dimension".into()}
}
fn unit_record(c:&Column,u:&Unit)->Value{json!({"originalHeader":c.original,"nativeColumn":c.name,"declaredUnit":c.unit,"dimensions":u.dimensions,"numericScaleToNative":u.scale,"affineOffsetToNative":u.offset,"basis":u.basis})}
fn mentions(objective:&str,columns:&[Column],eligible:&BTreeSet<usize>)->(Vec<Token>,Vec<Mention>){
 let ts=tokens(objective);let mut m=vec![];for(i,c)in columns.iter().enumerate(){if !eligible.contains(&i)||c.words.is_empty(){continue;}for start in 0..ts.len(){if start+c.words.len()<=ts.len()&&ts[start..start+c.words.len()].iter().map(|t|&t.word).eq(c.words.iter()){
  m.push(Mention{column:i,start,end:start+c.words.len()});}}}
 // Prefer exact longest header phrase over a nested shorter alias at the
 // same text occurrence; separate mentions remain separate evidence.
 let full=m.clone();m.retain(|x|!full.iter().any(|y|y.column!=x.column&&y.start<=x.start&&y.end>=x.end&&y.end-y.start>x.end-x.start));
 (ts,m)
}
fn selected(q:&Value,key:&str,columns:&[Column])->Result<Option<Vec<usize>>,String>{
 let Some(raw)=q.get(key)else{return Ok(None);};let values=if let Some(s)=raw.as_str(){vec![s]}else{raw.as_array().ok_or("E_TYPE: declared source column labels")?.iter().map(|v|v.as_str().ok_or("E_TYPE: source column label")).collect::<Result<Vec<_>,_>>()?};
 let mut out=vec![];for text in values{let candidate=columns.iter().enumerate().filter(|(_,c)|c.original==text||c.name==canonical(text)).map(|(i,_)|i).collect::<Vec<_>>();if candidate.len()!=1||out.contains(&candidate[0]){return Err(format!("E_EVIDENCE: distinct exact source column label {text}"));}out.push(candidate[0]);}Ok(Some(out))
}
fn unresolved(root:&str,table_root:&str,digest:&str,columns:&[Column],reason:&str,evidence:Value)->Value{json!({"schema":"asterion.control.native-scientific-table-contract/1","state":"scientific-source-contract-unresolved","sourceRoot":root,"tableRoot":table_root,"exactTableDigest":digest,"originalHeaders":columns.iter().map(|c|&c.original).collect::<Vec<_>>(),"unresolvedReason":reason,"roleEvidence":evidence,"scientificHypothesisExecuted":false,"externalEffectsAuthorized":false})}
fn source_uncertainty_name(name:&str,response:&str)->bool{["sigma","standard_deviation","stddev","std_dev"].iter().any(|suffix|name==format!("{response}_{suffix}")||name==format!("{suffix}_{response}"))}
fn is_uncertainty(name:&str)->bool{["sigma","standard_deviation","stddev","std_dev","uncertainty"].iter().any(|suffix|name.starts_with(&format!("{suffix}_"))||name.ends_with(&format!("_{suffix}"))||name==*suffix)}

// Native multilingual source grammar independently associates a predictive
// clause with exact original column mentions. No lexical alias invents
// a missing field and conflicting source role readings remain unresolved.
fn native_predictive_roles(objective:&str,columns:&[Column],mentions:&[Mention],tokens:&[Token],q:&Value,c:&AtomicBool)->Result<(BTreeSet<(usize,Vec<usize>)>,Value),String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/3;let work=q["grant"]["work"].as_u64().unwrap_or(20000)/4;
 let language=match control_language_structure::language_id_runtime::identify(objective,memory/4){Ok(value)=>value["bestCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja")&&value["relativeSourceEvidenceQualified"]==true&&value["sourceEvidenceQualified"]==true).unwrap_or("en").to_owned(),Err(e)if e.starts_with("E_RESOURCE")=>"en".into(),Err(e)=>return Err(e)};
 let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};
 let Some(model)=model else{return Ok((BTreeSet::new(),Value::Null));};
 let contract=match control_language_structure::discourse::original_request_contract(model,objective,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok((BTreeSet::new(),Value::Null))};
 let anchors=["predict","model","estimate","forecast","infer","calculate"].iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).collect::<Vec<_>>();
 let ontology=json!([{"operationId":"original-scientific-predictive-relation","requiresOriginalArgumentRole":false,"anchorConcepts":anchors}]);
 let grounding=match control_language_structure::operation_grounding::acquire(model,objective,&contract,&ontology,None,work,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok((BTreeSet::new(),Value::Null))};
 if grounding["complete"]!=true{return Ok((BTreeSet::new(),grounding));}
 let mut assignments=BTreeSet::new();let mut proofs=Vec::new();
 for reading in grounding["actualNativeOperationReadings"].as_array().into_iter().flatten(){
  if reading["actualOriginalNegativeDirective"]==true||reading["uniquePredicateOperationReading"]!="original-scientific-predictive-relation"&&reading["actualUniqueJointSourceScopeCandidate"]!="original-scientific-predictive-relation"{continue;}
  let Some(clause)=contract["candidateObligations"].as_array().into_iter().flatten().find(|r|r["clauseId"]==reading["originalClauseId"])else{continue;};
  let mut response=BTreeSet::new();let mut predictors=BTreeSet::new();let mut actual_roles=Vec::new();
  for role in clause["originalArgumentRoles"].as_array().into_iter().flatten(){let Some((lo,hi))=role["originalSpan"][0].as_u64().zip(role["originalSpan"][1].as_u64())else{continue;};
   let matched=mentions.iter().filter(|m|tokens[m.start].start as u64<=lo&&tokens[m.end-1].end as u64>=hi).map(|m|m.column).collect::<BTreeSet<_>>();
   if matched.len()!=1{continue;}let col=*matched.first().unwrap();let kind=role["role"].as_str().unwrap_or("").split(':').next().unwrap_or("");
   if matches!(kind,"obj"|"object"){response.insert(col);}else if matches!(kind,"obl"|"iobj"|"nmod"|"oblique"){predictors.insert(col);}else{continue;}
   actual_roles.push(json!({"actualOriginalColumn":columns[col].original,"actualOriginalRole":role}));
  }
  if response.len()==1&&!predictors.is_empty()&&response.is_disjoint(&predictors){let r=*response.first().unwrap();assignments.insert((r,predictors.iter().copied().collect()));proofs.push(json!({"actualOriginalPredictiveClause":clause,"actualNativePredicateReading":reading,"actualExactOriginalColumnRoles":actual_roles}));}
 }
 Ok((assignments,json!({"actualStructuralPredictiveRoleCandidates":proofs,"actualOriginalLanguage":language,"actualOriginalSourceContract":contract,"actualSourcePredictiveOperationGrounding":grounding,"unrestrictedNaturalLanguageUnderstandingClaimed":false})))
}
pub(super) fn acquire(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=txt(q,"objective")?;let root=txt(q,"sourceRoot")?;let table_root=txt(q,"tableRoot")?;if objective.len()>16384||root.len()>2048||table_root.len()>2048{return Err("E_RESOURCE: bounded original scientific objective/source identity".into());}let text=txt(q,"tableCsv")?;let exact_digest=asterion_store::operative::digest("control.scientific-original-table",&json!(text)).map_err(|e|e.to_string())?;
 if q.get("tableDigest").is_some_and(|v|v!=&json!(exact_digest)){return Err("E_INTEGRITY: original scientific table identity changed".into());}
 let table=csv_with_memory(text,q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/3)?;let columns=table[0].iter().map(|h|header(h)).collect::<Result<Vec<_>,_>>()?;
 if columns.iter().map(|c|&c.name).collect::<BTreeSet<_>>().len()!=columns.len(){return Err("E_EVIDENCE: ambiguous normalized original table header aliases".into());}
 let unresolved=|reason:&str,evidence:Value|unresolved(root,table_root,&exact_digest,&columns,reason,evidence);
 let source_candidates=if let Some(known)=selected(q,"sourceColumn",&columns)?{known}else{columns.iter().enumerate().filter(|(_,c)|matches!(c.name.as_str(),"source_root"|"acquisition_source"|"independent_source_id"|"measurement_source_root")).map(|(i,_)|i).collect()};
 if source_candidates.len()!=1{return Ok(unresolved("one original independently identified acquisition source column must be grounded",json!({"sourceColumnCandidates":source_candidates.iter().map(|i|&columns[*i].original).collect::<Vec<_>>()})));}
 if q["rowSourcesDeclaredIndependent"]!=true{return Ok(unresolved("distinct row identifiers do not establish independent measurement acquisition; original source independence declaration required",Value::Null));}
 let source=source_candidates[0];let rows=&table[1..];if rows.len()<16{return Ok(unresolved("Sufficient original independent source rows required for construction and reserved assessment",json!({"actualRows":rows.len()})));}
 let eligible=columns.iter().enumerate().filter(|(i,c)|*i!=source&&!is_uncertainty(&c.name)&&rows.iter().all(|row|number(&row[*i]).is_some())).map(|(i,_)|i).collect::<BTreeSet<_>>();
 let (ts,ms)=mentions(objective,&columns,&eligible);let mention_evidence=ms.iter().map(|m|json!({"column":columns[m.column].original,"sourceSpan":[ts[m.start].start,ts[m.end-1].end],"surface":&objective[ts[m.start].start..ts[m.end-1].end]})).collect::<Vec<_>>();
 let verbs=["predict","model","estimate","explain","infer","forecast","fit"];
 let negated_predicate=ts.iter().enumerate().any(|(i,t)|verbs.contains(&t.word.as_str())&&ts[i.saturating_sub(3)..i].iter().any(|p|matches!(p.word.as_str(),"not"|"never"|"don")));
 if negated_predicate{return Ok(unresolved("original objective negates the candidate predictive action; do not silently invert source intent",json!(mention_evidence)));}
 let restricted_roles=ts.iter().any(|t|matches!(t.word.as_str(),"not"|"without"|"except"|"exclude"|"excluding"|"instead"|"rather"));
 if restricted_roles&&q.get("predictorColumns").is_none()&&q.get("objectiveRoleEvidence").is_none(){return Ok(unresolved("negated/excluded role scope requires a uniquely grounded source interpretation; do not include a possibly excluded original field",json!(mention_evidence)));}
 let connector=|i:usize|->bool{matches!(ts[i].word.as_str(),"from"|"using"|"given")||(ts[i].word=="based"&&ts.get(i+1).is_some_and(|t|t.word=="on"))||(ts[i].word=="as"&&ts.get(i+1).is_some_and(|t|t.word=="a")&&ts.get(i+2).is_some_and(|t|t.word=="function"))};
 let mut assignments=BTreeSet::<(usize,Vec<usize>)>::new();let mut candidates=BTreeSet::new();
 for(v,t)in ts.iter().enumerate(){if !verbs.contains(&t.word.as_str()){continue;}let next=(v+1..ts.len()).find(|i|connector(*i));let end=next.unwrap_or(ts.len());let response=ms.iter().filter(|m|m.start>v&&m.end<=end).map(|m|m.column).collect::<BTreeSet<_>>();candidates.extend(response.iter().copied());
  if response.len()==1{let response=*response.iter().next().unwrap();let inputs=if let Some(c)=next{ms.iter().filter(|m|m.start>c&&m.column!=response).map(|m|m.column).collect::<BTreeSet<_>>()}else if let Some(c)=(0..v).find(|i|connector(*i)){ms.iter().filter(|m|m.start>c&&m.end<=v&&m.column!=response).map(|m|m.column).collect()}else{BTreeSet::new()};if !inputs.is_empty(){assignments.insert((response,inputs.into_iter().collect()));}}
 }
 let (native_assignments,native_role_trace)=native_predictive_roles(objective,&columns,&ms,&ts,q,cancel)?;
 if !native_assignments.is_empty(){if !assignments.is_empty()&&assignments.is_disjoint(&native_assignments){return Ok(unresolved("Independent native predictive clause roles conflict with the original literal field interpretation",json!({"nativeSourceRoleEvidence":native_role_trace,"exactOriginalHeaderMentions":mention_evidence})));}if assignments.is_empty(){assignments=native_assignments;}else{assignments=assignments.intersection(&native_assignments).cloned().collect();}}
 let mut supplied_role_trace=Value::Null;
 if let Some(trace)=q.get("objectiveRoleEvidence"){
  if trace["sourceRoot"]!=root||trace["originalText"]!=objective{return Ok(unresolved("supplied role trace does not preserve exact original objective identity",json!(mention_evidence)));}
  let grounded=|span:&Value|->Result<usize,String>{let start=span["startByte"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_TYPE: source role start byte")?;let end=span["endByte"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_TYPE: source role end byte")?;
   let source=objective.get(start..end).ok_or("E_EVIDENCE: original role span is outside exact source text")?;let words=tokens(source).into_iter().map(|t|t.word).collect::<Vec<_>>();let choices=columns.iter().enumerate().filter(|(i,c)|eligible.contains(i)&&c.words==words).map(|(i,_)|i).collect::<Vec<_>>();if choices.len()!=1{return Err("E_EVIDENCE: exact original role span not uniquely grounded to source header".into());}Ok(choices[0])};
  let target=grounded(&trace["responseSpan"])?;let inputs=trace["predictorSpans"].as_array().ok_or("E_TYPE: explained source predictor spans")?.iter().map(grounded).collect::<Result<BTreeSet<_>,_>>()?;
  if inputs.contains(&target)||inputs.is_empty(){return Ok(unresolved("supplied source role spans overlap or lack explanatory fields",json!(mention_evidence)));}
  let assignment=(target,inputs.into_iter().collect::<Vec<_>>());if !assignments.is_empty()&&!assignments.contains(&assignment){return Ok(unresolved("source-grounded supplied role trace conflicts with independently grounded original predictive clause",json!({"mentions":mention_evidence,"suppliedRoleTrace":trace})));}
  assignments.insert(assignment);supplied_role_trace=json!({"originalSourceIdentityAndHeaderSpansVerified":true,"reportedRoleInterpretationNotReauthenticated":true,"sourceRoleTrace":trace});
 }
 let response_declared=selected(q,"responseColumn",&columns)?;
 let predictor_declared=selected(q,"predictorColumns",&columns)?;
 let response=if let Some(v)=&response_declared{if v.len()!=1{return Ok(unresolved("the current static scientific source mechanism requires one response column",json!(mention_evidence)));}v[0]}else if assignments.iter().map(|x|x.0).collect::<BTreeSet<_>>().len()==1{assignments.iter().next().unwrap().0}else if candidates.len()==1{*candidates.iter().next().unwrap()}else{return Ok(unresolved("objective/source header roles do not establish one response column; preserve target ambiguity",json!({"mentions":mention_evidence,"candidateResponses":candidates.iter().map(|i|&columns[*i].original).collect::<Vec<_>>()})));};
 if !eligible.contains(&response){return Ok(unresolved("grounded response column is not complete finite numeric source data",json!(mention_evidence)));}
 let predictors=if let Some(v)=&predictor_declared{v.clone()}else{let sets=assignments.iter().filter(|x|x.0==response).map(|x|x.1.clone()).collect::<BTreeSet<_>>();if sets.len()==1{sets.into_iter().next().unwrap()}else if sets.is_empty(){let remaining=eligible.iter().filter(|i|**i!=response).copied().collect::<Vec<_>>();if remaining.len()==1||q["inferPredictorsFromRemainingNumericColumns"]==true{remaining}else{return Ok(unresolved("explanatory field roles remain ambiguous among original numeric columns",json!({"mentions":mention_evidence,"candidatePredictors":remaining.iter().map(|i|&columns[*i].original).collect::<Vec<_>>()})));}}else{return Ok(unresolved("multiple incompatible explanatory-field assignments remain grounded",json!(mention_evidence)));}};
 if predictors.is_empty()||predictors.iter().any(|i|*i==response||!eligible.contains(i)){return Ok(unresolved("Complete original explanatory fields distinct from response must be grounded",json!(mention_evidence)));}
 let ru=unit(&columns[response]);let vu=predictors.iter().map(|i|unit(&columns[*i])).collect::<Vec<_>>();
 let sigma_candidates=if let Some(v)=selected(q,"uncertaintyColumn",&columns)?{if q["uncertaintyKind"]!="standard-deviation"{return Ok(unresolved("declared uncertainty column requires explicit standard-deviation meaning",json!(mention_evidence)));}v}else{columns.iter().enumerate().filter(|(_,c)|source_uncertainty_name(&c.name,&columns[response].name)).map(|(i,_)|i).collect()};
 if sigma_candidates.len()>1{return Ok(unresolved("multiple original response standard-deviation columns remain ambiguous",json!(mention_evidence)));}
 let sigma_column=sigma_candidates.first().copied();let sigma_unit=if let Some(i)=sigma_column{let u=if columns[i].unit.is_none(){ru.clone()}else{unit(&columns[i])};if u.dimensions!=ru.dimensions{return Ok(unresolved("response and uncertainty source units are not dimension-compatible",json!(mention_evidence)));}Some(u)}else{None};
 let mut identities=BTreeSet::new();let mut acquired=vec![];
 for row in rows{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: scientific source table acquisition".into());}let id=row[source].trim();if id.is_empty()||id==table_root||id==root||!identities.insert(id.to_owned()){return Ok(unresolved("repeated or missing original acquisition source identity; correlated source rows need explicit grouping, not independent-count inflation",json!({"sourceColumn":columns[source].original})));}
 let mut input=BTreeMap::new();for(i,u)in predictors.iter().zip(&vu){let v=number(&row[*i]).unwrap()*u.scale+u.offset;if !v.is_finite()||v.abs()>=1e100{return Err("E_RANGE: converted source input".into());}input.insert(columns[*i].name.clone(),json!(v));}
 let value=number(&row[response]).unwrap()*ru.scale+ru.offset;if !value.is_finite()||value.abs()>=1e100{return Err("E_RANGE: converted source response".into());}
 let sd=if let(Some(i),Some(u))=(sigma_column,&sigma_unit){number(&row[i]).map(|s|s*u.scale)}else{q.get("measurementStandardDeviation").and_then(Value::as_f64).map(|s|s*ru.scale)};
 if (sigma_column.is_some()||q.get("measurementStandardDeviation").is_some())&&sd.is_none_or(|s|!s.is_finite()||s<=0.){return Ok(unresolved("every grounded original measurement standard deviation must be finite and positive",json!(mention_evidence)));}
 let partition=asterion_store::operative::digest("control.scientific-table-source-partition",&json!({"objectiveSource":root,"acquisitionSource":id})).map_err(|e|e.to_string())?;
 acquired.push((partition,id.to_owned(),json!(input),value,sd));}
 acquired.sort_by(|a,b|a.0.cmp(&b.0));let heldout=acquired.len()/4;let uncertainty_basis=if sigma_column.is_some(){"original response standard-deviation source column"}else if q.get("measurementStandardDeviation").is_some(){"explicit source-declared common response standard deviation"}else{"pooled within-identical-input construction replicate variation; independent declared acquisition roots, common residual-scale assumption; not instrument accuracy"};
 let empirical=if sigma_column.is_none()&&q.get("measurementStandardDeviation").is_none(){let mut groups=BTreeMap::<String,Vec<f64>>::new();for row in &acquired[heldout..]{groups.entry(row.2.to_string()).or_default().push(row.3);}
 let(mut dof,mut ss,mut replicate_groups)=(0usize,0f64,0usize);for values in groups.values().filter(|v|v.len()>=2){let mean=values.iter().sum::<f64>()/values.len()as f64;ss+=values.iter().map(|x|(x-mean).powi(2)).sum::<f64>();dof+=values.len()-1;replicate_groups+=1;}
 if dof<4||replicate_groups<2||!ss.is_finite()||ss<=0.{return Ok(unresolved("measurement standard deviations absent; construction source repeats cannot establish positive empirical common variation",json!({"constructionReplicateGroups":replicate_groups,"degreesOfFreedom":dof,"assessmentOutcomesNotUsed":true})));}Some((ss/dof as f64).sqrt())}else{None};
 let encode=|row:&(String,String,Value,f64,Option<f64>)|json!({"id":row.1,"sourceRoot":row.1,"input":row.2,"value":row.3,"standardDeviation":row.4.or(empirical).unwrap_or(0.),"kind":"observation"});
 let assessment=acquired[..heldout].iter().map(encode).collect::<Vec<_>>();let construction=acquired[heldout..].iter().map(encode).collect::<Vec<_>>();
 let mut declarations=vec![];for(i,u)in predictors.iter().zip(&vu){let name=&columns[*i].name;let values=acquired.iter().map(|r|r.2[name].as_f64().unwrap());let lo=values.clone().fold(f64::INFINITY,f64::min);let hi=values.fold(f64::NEG_INFINITY,f64::max);if hi<=lo{return Ok(unresolved("grounded explanatory field does not vary in original source domain",json!({"column":columns[*i].original})));}declarations.push(json!({"name":name,"minimum":lo,"maximum":hi,"dimensions":u.dimensions}));}
 let mut scales=construction.iter().filter_map(|m|m["standardDeviation"].as_f64()).collect::<Vec<_>>();scales.sort_by(f64::total_cmp);let experiment_sigma=scales[scales.len()/2];
 let request=json!({"operation":"cognition.science.discover","objective":objective,"sourceRoot":root,"variables":declarations,"response":{"name":columns[response].name,"measurementStandardDeviation":experiment_sigma,"dimensions":ru.dimensions},"constructionMeasurements":construction,"assessmentMeasurements":assessment,"grant":q.get("grant").cloned().unwrap_or(json!({}))});
 let role=json!({"responseHeader":columns[response].original,"predictorHeaders":predictors.iter().map(|i|&columns[*i].original).collect::<Vec<_>>(),"responseSupplied":response_declared.is_some(),"predictorsSupplied":predictor_declared.is_some(),"originalObjectiveHeaderMentions":mention_evidence,"suppliedRoleTraceEvidence":supplied_role_trace,"nativeOriginalPredictiveRoleEvidence":native_role_trace,"interpretationBasis":"exact original header mentions in explicit predictive role constructions or declared original fields; unresolved alternate role assignments are not guessed","unrestrictedNaturalLanguageUnderstandingClaimed":false});
 let mut outcome=json!({"schema":"asterion.control.native-scientific-table-contract/1","state":"native-scientific-source-contract-acquired","originalObjective":objective,"sourceRoot":root,"tableRoot":table_root,"exactTableDigest":exact_digest,"originalHeaders":columns.iter().map(|c|&c.original).collect::<Vec<_>>(),"roleEvidence":role,"responseUnitEvidence":unit_record(&columns[response],&ru),"predictorUnitEvidence":predictors.iter().zip(&vu).map(|(i,u)|unit_record(&columns[*i],u)).collect::<Vec<_>>(),"uncertaintyBasis":uncertainty_basis,"originalSourceIndependence":"distinct explicitly declared acquisition source identities, not independently authenticated physical provenance","partitionBasis":"deterministic source-identity digest order, one-quarter held out; no response outcomes used to assign split","domainBasis":"original observed explanatory ranges including reserved input covariates; never extrapolate from invented source ranges","derivedScientificDiscoveryRequest":request,"scientificHypothesisExecuted":false,"physicalExperimentExecuted":false,"causalClaim":false,"externalEffectsAuthorized":false});
 if q["contractOnly"]!=true{let actual=science_discovery::discover(&request,cancel)?;let assessed=actual["independentInvestigation"]["computationComplete"]==true;
 outcome["state"]=json!(if assessed{"native-scientific-source-contract-and-discovery-completed"}else{"native-scientific-source-contract-acquired-investigation-pending"});outcome["scientificHypothesisExecuted"]=json!(true);
 if assessed&&q["proposeReusableSkill"]==true{match science_skill_candidate::retain(&json!({"kind":"static-hypothesis","discovery":actual,"assessmentCheckpoint":actual["independentInvestigation"]["checkpoint"],"grant":request["grant"]}),cancel){Ok(proposal)=>outcome["actualSourceQualifiedSkillProposal"]=proposal,Err(reason)=>outcome["sourceSkillProposalUnavailable"]=json!(reason)}outcome["genericSkillAdmissionNotAutomaticallyPerformed"]=json!(true);}
 outcome["actualScientificDiscovery"]=actual;}
 Ok(outcome)
}
