//! Own-repository cross-language source intelligence. Independent typed
//! source implementations of the same original role establish a common
//! executable contract; no externally supplied reference snapshot or
//! test labels are needed. Compare each native source role once per shared
//! neutral input, use converging source semantics to diagnose an actual
//! outlier, and derive local causal repairs or new guarded source bridges.
//! Cross-language agreement is evidence, not proof of the owner's intent.
use super::*;
use super::super::{repository,repository_autodiscovery::words,repository_objective_repair,repository_probes};
use std::cmp::Reverse;
type R<T>=Result<T,String>;

fn production(path:&str)->bool{
 !path.split('/').any(|p|matches!(p,"test"|"tests"|"__pycache__")||p.starts_with("test_")||p.ends_with("_test.py")||p.ends_with("Test.java")||p.ends_with(".test.ts")||p.ends_with("_test.go"))
}
fn source_language(path:&str)->Option<&'static str>{
 let ext=path.rsplit('.').next()?;
 Some(match ext{"rs"=>"rust","py"=>"python","java"=>"java","kt"|"kts"=>"kotlin","ts"|"tsx"=>"typescript","js"|"jsx"=>"javascript","go"=>"go","c"=>"c","cc"|"cpp"|"cxx"|"hpp"=>"cpp",_=>return None})
}
fn family(language:&str)->&str{match language{"javascript"|"js"|"typescript"|"ts"=>"typescript","cpp"|"c++"|"c"=>"c-family","java"|"kotlin"=>"jvm",other=>other}}
fn directional(objective:&str)->Option<(String,String)>{
 // An explicit natural-language reference direction can qualify two
 // independently sourced implementations. Otherwise require convergence of
 // two distinct source language families and treat the result as a hypothesis.
 let lower=objective.to_lowercase();
 let markers=["match","consistent with","compatible with","equivalent to","same as","conform to"];
 for marker in markers{
  for (at,_) in lower.match_indices(marker){
   let end=at+marker.len();
   if lower[..at].chars().next_back().is_some_and(|x|x.is_alphanumeric()||x=='_')||lower[end..].chars().next().is_some_and(|x|x.is_alphanumeric()||x=='_'){continue;}
   let before=&lower[..at];let after=&lower[end..];
   fn source_languages(s:&str)->BTreeSet<String>{let w=words(s);["rust","python","java","kotlin","typescript","javascript","go","cpp","c"].iter().filter(|x|w.contains(**x)).map(|x|(*x).to_owned()).collect()}
   let left=source_languages(before);let right=source_languages(after);
   if left.len()==1&&right.len()==1&&left!=right{return Some((left.into_iter().next()?,right.into_iter().next()?));}
  }
 }
 None
}
fn role(d:&source_port_inventory::Declaration)->String{
 // Identifier spelling can change across languages, but argument direction
 // and token order cannot: "a_to_b" is not "b_to_a".
 let chars=d.entry["symbol"].as_str().unwrap_or("").chars().collect::<Vec<_>>();
 let mut tokens=vec![];let mut token=String::new();
 for(i,&ch)in chars.iter().enumerate(){
  if !ch.is_alphanumeric(){if !token.is_empty(){tokens.push(std::mem::take(&mut token));}continue;}
  let split=i>0&&ch.is_uppercase()&&(chars[i-1].is_lowercase()||chars[i-1].is_uppercase()&&chars.get(i+1).is_some_and(|x|x.is_lowercase()));
  if split&&!token.is_empty(){tokens.push(std::mem::take(&mut token));}
  token.extend(ch.to_lowercase());
 }
 if !token.is_empty(){tokens.push(token);}tokens.join(" ")
}
fn independent(a:&Port,z:&Port,hashes:&BTreeMap<String,String>)->bool{
 if a.declaration.language==z.declaration.language||!a.dependency_paths.is_disjoint(&z.dependency_paths){return false;}
 let left=a.dependency_paths.iter().filter_map(|p|hashes.get(p)).collect::<BTreeSet<_>>();
 let right=z.dependency_paths.iter().filter_map(|p|hashes.get(p)).collect::<BTreeSet<_>>();
 !left.is_empty()&&!right.is_empty()&&a.dependency_paths.iter().all(|p|hashes.contains_key(p))&&z.dependency_paths.iter().all(|p|hashes.contains_key(p))&&left.is_disjoint(&right)
}
#[derive(Clone,Copy)]struct Numeric{lo:i128,hi:i128,integer:bool}
fn numeric(shape:&Value)->Option<Numeric>{match shape["kind"].as_str()?{
 "integer"=>Some(Numeric{lo:shape["minimum"].as_i64().unwrap_or(i64::MIN)as i128,hi:shape["maximum"].as_i64().unwrap_or(i64::MAX)as i128,integer:true}),
 "unsignedInteger"=>Some(Numeric{lo:shape["minimum"].as_u64().unwrap_or(0)as i128,hi:shape["maximum"].as_u64().unwrap_or(u64::MAX)as i128,integer:true}),
 "number"=>Some(Numeric{lo:i64::MIN as i128,hi:i64::MAX as i128,integer:false}),
 _=>None
}}
fn numeric_leaves(shape:&Value,out:&mut Vec<Numeric>){
 if let Some(n)=numeric(shape){out.push(n);return;}
 if let Some(fs)=shape["fields"].as_object(){for v in fs.values(){numeric_leaves(v,out);}}
 if shape["kind"]=="array"{numeric_leaves(&shape["items"],out);}
}
fn common_numeric(rows:&[Numeric])->Option<Value>{
 let lo=rows.iter().map(|n|n.lo).max()?;let hi=rows.iter().map(|n|n.hi).min()?;
 if lo>hi{return None;}
 if rows.iter().all(|n|!n.integer){return Some(json!({"kind":"number"}));}
 if lo>=0&&hi>i64::MAX as i128{Some(json!({"kind":"unsignedInteger","minimum":u64::try_from(lo).ok()?,"maximum":u64::try_from(hi).ok()?}))}
 else{Some(json!({"kind":"integer","minimum":i64::try_from(lo.max(i64::MIN as i128)).ok()?,"maximum":i64::try_from(hi.min(i64::MAX as i128)).ok()?}))}
}
/// Intersect primitive and structural declarations to form a genuine common
/// execution domain. Role-aligned counterparts are preferred; a conservative
/// source-wide numeric intersection is available when fields were renamed.
/// The exact source-adapter implication checks are still authoritative.
fn narrow(shape:&Value,others:&[&Value],all_numeric:&[Numeric])->Option<Value>{
 if let Some(n)=numeric(shape){
  let mut rows=vec![n];
  let directly=others.iter().filter_map(|v|numeric(v)).collect::<Vec<_>>();
  if directly.is_empty(){rows.extend(all_numeric.iter().copied());}else{rows.extend(directly);}
  return common_numeric(&rows);
 }
 match shape["kind"].as_str()?{
  "record"=>{
   let fields=shape["fields"].as_object()?;
   let proposed=fields.iter().map(|(name,field)|{
    let counterparts=others.iter().filter_map(|s|s["fields"].get(name)).collect::<Vec<_>>();
    Some((name.clone(),narrow(field,&counterparts,all_numeric)?))
   }).collect::<Option<BTreeMap<_,_>>>()?;
   // Populate all named members; a mandatory common member can be admitted
   // by a source where that member was originally optional.
   Some(json!({"kind":"record","fields":proposed,"additional":false}))
  },
  "array"=>{
   let mut lengths=shape.get("length").and_then(Value::as_u64).into_iter().collect::<BTreeSet<_>>();
   for other in others{if let Some(n)=other.get("length").and_then(Value::as_u64){lengths.insert(n);}}
   if lengths.len()>1{return None;}
   let counterparts=others.iter().filter_map(|v|v.get("items")).collect::<Vec<_>>();
   let item=narrow(&shape["items"],&counterparts,all_numeric)?;
   let mut out=json!({"kind":"array","items":item});if let Some(n)=lengths.first(){out["length"]=json!(n);}Some(out)
  },
  "boolean"|"string"|"null"=>Some(shape.clone()),
  _=>None
 }
}
/// Result comparison uses a common representation, not a declaration from
/// one arbitrarily preferred implementation. Numeric equality is exact
/// value equality; an integer can be compared with its losslessly
/// representable floating form without losing original target type.
fn widened_output(shape:&Value)->Option<Value>{
 if numeric(shape).is_some(){return Some(json!({"kind":"number"}));}
 match shape["kind"].as_str()?{
  "record"=>{let f=shape["fields"].as_object()?;let mut result=json!({"kind":"record","fields":f.iter().map(|(k,s)|Some((k.clone(),widened_output(s)?))).collect::<Option<BTreeMap<_,_>>>()?,"additional":false});
   if let Some(opt)=shape.get("optionalFields"){result["optionalFields"]=opt.clone();}Some(result)},
  "array"=>Some(json!({"kind":"array","items":widened_output(&shape["items"])?})),
  "boolean"|"string"|"null"=>Some(shape.clone()),_=>None
 }
}
fn integer_value(v:&Value)->Option<i128>{
 if let Some(n)=v.as_i64(){return Some(n as i128);}
 if let Some(n)=v.as_u64(){return Some(n as i128);}
 let f=v.as_f64()?;
 if f.is_finite()&&f.fract()==0.0&&f.abs()<=9_007_199_254_740_992.0{Some(f as i128)}else{None}
}
fn equivalent(a:&Value,z:&Value)->bool{
 if a==z{return true;}
 if a.is_number()&&z.is_number(){return integer_value(a).zip(integer_value(z)).is_some_and(|(x,y)|x==y);}
 if let Some((x,y))=a.as_array().zip(z.as_array()){return x.len()==y.len()&&x.iter().zip(y).all(|(a,z)|equivalent(a,z));}
 if let Some((x,y))=a.as_object().zip(z.as_object()){return x.len()==y.len()&&x.iter().all(|(k,v)|y.get(k).is_some_and(|r|equivalent(v,r)));}
 false
}
fn typed_output(value:&Value,shape:&Value)->Option<Value>{
 if source_projection::matches_value_shape(shape,value).ok()?{return Some(value.clone());}
 let converted=match shape["kind"].as_str()?{
  "integer"=>json!(i64::try_from(integer_value(value)?).ok()?),
  "unsignedInteger"=>json!(u64::try_from(integer_value(value)?).ok()?),
  "array"=>Value::Array(value.as_array()?.iter().map(|v|typed_output(v,&shape["items"])).collect::<Option<Vec<_>>>()?),
  "record"=>{let fields=shape["fields"].as_object()?;let actual=value.as_object()?;let mut out=serde_json::Map::new();for(k,v)in actual{out.insert(k.clone(),typed_output(v,fields.get(k)?)?);}Value::Object(out)},
  _=>return None
 };
 source_projection::matches_value_shape(shape,&converted).ok()?.then_some(converted)
}
struct NeutralGroup{ports:Vec<Port>,maps:Vec<reference_alignment::Aligned>,shape:Value,output:Value,alignment:Vec<Value>}
fn align_group(ports:&[Port],b:&mut Budget,c:&AtomicBool)->R<Option<NeutralGroup>>{
 for (anchor,base) in ports.iter().enumerate(){
  let input=&base.signature["inputProjection"]["shape"];
  let others=ports.iter().enumerate().filter(|(i,_)|*i!=anchor).map(|(_,p)|&p.signature["inputProjection"]["shape"]).collect::<Vec<_>>();
  let mut leaves=vec![];for p in ports{numeric_leaves(&p.signature["inputProjection"]["shape"],&mut leaves);}
  let Some(shape)=narrow(input,&others,&leaves)else{continue;};
  let Some(output)=widened_output(&base.signature["returnProjection"]["shape"])else{continue;};
  let mut neutral=base.clone();neutral.signature["inputProjection"]["shape"]=shape.clone();neutral.signature["returnProjection"]["shape"]=output.clone();
  let neutral_key=neutral.declaration.name.clone();
  let target=BTreeMap::from([(neutral_key.clone(),neutral)]);
  let known=BTreeMap::from([(neutral_key.clone(),vec![])]);
  let mut maps=vec![];let mut alignment=vec![];
  for p in ports{
   let reference=BTreeMap::from([(p.declaration.name.clone(),p.clone())]);
   match reference_alignment::align(&target,reference,&known,b,c){
    Ok((mut rows,proof))=>{let Some(aligned)=rows.remove(&neutral_key)else{break;};maps.push(aligned);alignment.extend(proof);},
    Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>break,
   }
  }
  if maps.len()==ports.len(){return Ok(Some(NeutralGroup{ports:ports.to_vec(),maps,shape,output,alignment}));}
 }
 Ok(None)
}
struct Observation{input:Value,partition:String,evidence:Vec<Option<Value>>}
fn observations(g:&NeutralGroup,rows:&[Value],reserved:bool,selection:Option<&[usize]>,b:&mut Budget,c:&AtomicBool)->R<Vec<Observation>>{
 let mut out=vec![];
 for row in rows{
  let is_reserved=row["partition"]=="final-evaluation";if is_reserved!=reserved{continue;}
  let x=&row["input"];let mut results=vec![];
  // A single shared execution matrix per neutral input avoids repeatedly
  // evaluating the same donor for every potential defective implementation.
  for (i,map) in g.maps.iter().enumerate(){results.push(if selection.is_none_or(|selected|selected.contains(&i)){map.observe_evidence(x,b,c)?}else{None});}
  out.push(Observation{input:x.clone(),partition:row["partition"].as_str().unwrap_or("").into(),evidence:results});
 }
 Ok(out)
}
struct Outlier{target:usize,refs:Vec<usize>,contradictions:usize,admitted:usize}
/// Enumerate maximal, pairwise source-disjoint reference cohorts. Greedily
/// choosing the first language implementation could hide genuine competing
/// semantic roles; every admitted compatible cohort participates.
fn cohorts(g:&NeutralGroup,target:usize,hashes:&BTreeMap<String,String>,direction:&Option<(String,String)>,b:&mut Budget,c:&AtomicBool)->R<Vec<Vec<usize>>>{
 let p=&g.ports[target];let mut possible=BTreeSet::new();
 for(j,r)in g.ports.iter().enumerate(){if target==j||!independent(p,r,hashes){continue;}
  if let Some((wanted,reference))=direction{if &p.declaration.language!=wanted||&r.declaration.language!=reference{continue;}}
  else if family(&p.declaration.language)==family(&r.declaration.language){continue;}
  possible.insert(j);
 }
 let mut edges=BTreeMap::<usize,BTreeSet<usize>>::new();
 for &i in &possible{for &j in &possible{
  if i!=j&&independent(&g.ports[i],&g.ports[j],hashes)&&family(&g.ports[i].declaration.language)!=family(&g.ports[j].declaration.language){edges.entry(i).or_default().insert(j);}
 }}
 let mut frontier=vec![(vec![],possible,BTreeSet::new())];let mut out=vec![];
 while let Some((r,mut p,mut x))=frontier.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source-disjoint reference cohort inference".into());}b.spend(1,1)?;
  if p.is_empty()&&x.is_empty(){if r.len()>=if direction.is_some(){1}else{2}{out.push(r);}continue;}
  let available=p.iter().copied().collect::<Vec<_>>();
  for v in available{
   let neighbors=edges.get(&v).cloned().unwrap_or_default();
   let mut next=r.clone();next.push(v);
   frontier.push((next,p.intersection(&neighbors).copied().collect(),x.intersection(&neighbors).copied().collect()));
   p.remove(&v);x.insert(v);
  }
  b.memory(&json!({"actualReferenceCohorts":out,"actualPendingCohortSearch":frontier}))?;
 }
 Ok(out)
}
fn outliers(g:&NeutralGroup,rows:&[Observation],hashes:&BTreeMap<String,String>,direction:&Option<(String,String)>,b:&mut Budget,c:&AtomicBool)->R<Vec<Outlier>>{
 let mut winners=vec![];
 for i in 0..g.ports.len(){
  let mut proposals=vec![];let mut consensus=BTreeMap::<usize,Value>::new();let mut competing=false;
  for refs in cohorts(g,i,hashes,direction,b,c)?{
   let mut contradicted=0;let mut admitted=0;let mut conflict=false;let mut outputs=vec![];let mut values_by_row=BTreeMap::new();
   for (at,row) in rows.iter().enumerate(){
    let values=refs.iter().map(|j|row.evidence[*j].as_ref().map(|e|&e["output"])).collect::<Option<Vec<_>>>();
    let Some(values)=values else{continue;};
    let wanted=values[0];
    if values.iter().any(|v|!equivalent(v,wanted)){conflict=true;break;}
    admitted+=1;if !outputs.iter().any(|x|equivalent(x,wanted)){outputs.push(wanted.clone());}
    values_by_row.insert(at,wanted.clone());
    if row.evidence[i].as_ref().is_none_or(|v|!equivalent(&v["output"],wanted)){contradicted+=1;}
   }
   if conflict||admitted<2||(outputs.len()<2&&direction.is_none()){continue;}
   for(at,value)in values_by_row{
    if consensus.get(&at).is_some_and(|prior|!equivalent(prior,&value)){competing=true;break;}
    consensus.insert(at,value);
   }
   if contradicted>0{proposals.push(Outlier{target:i,refs,contradictions:contradicted,admitted});}
  }
  if competing{continue;}
  proposals.sort_by_key(|r|(Reverse(r.refs.len()),Reverse(r.admitted),r.refs.clone()));
  if let Some(best)=proposals.into_iter().next(){winners.push(best);}
 }
 Ok(winners)
}
fn target_value(g:&NeutralGroup,o:&Outlier,row:&Observation)->Option<(Value,Value,Value)>{
 let refs=o.refs.iter().map(|i|row.evidence[*i].as_ref()).collect::<Option<Vec<_>>>()?;
 let neutral=&refs.first()?["output"];
 if refs.iter().any(|r|!equivalent(&r["output"],neutral)){return None;}
 let target=&g.maps[o.target];
 let input=target.neutral_input_to_original(&row.input)?;
 let expected=target.neutral_output_to_original(neutral)?;
 let expected=typed_output(&expected,&g.ports[o.target].signature["returnProjection"]["shape"])?;
 let first=refs[0];
 let evidence=json!({"output":expected,"actualOriginalReferenceExecutionReceipt":first["actualOriginalReferenceExecutionReceipt"],"actualNativeReferenceAdapterExecutionReceipt":first["actualNativeReferenceAdapterExecutionReceipt"],"actualSharedNeutralSourceEvidence":refs,"actualCommonNeutralInput":row.input,"actualNeutralConsensusOutput":neutral,"actualTargetRoleReprojection":expected,"actualCrossLanguageSourceEquationConsensus":true});
 Some((input,expected,evidence))
}
fn outside_common(g:&NeutralGroup,o:&Outlier,row:&Value)->R<bool>{
 let neutral=g.maps[o.target].adapt_reference_input(&row["input"]);
 match neutral{Some(v)=>Ok(!source_projection::matches_value_shape(&g.shape,&v)?),None=>Ok(true)}
}
fn preservation_observations(g:&NeutralGroup,o:&Outlier,rows:&[Value],reserved:bool,b:&mut Budget,c:&AtomicBool)->R<Vec<(Value,Value)>>{
 let mut out=vec![];let target=&g.ports[o.target];
 for row in rows{
  if (row["partition"]=="final-evaluation")!=reserved||!outside_common(g,o,row)?{continue;}
  if let Some(original)=observed_execution(target,&row["input"],b,c)?{out.push((row["input"].clone(),original["output"].clone()));}
 }
 Ok(out)
}
fn repair(
 q:&Value,snapshot:&Value,g:&NeutralGroup,o:&Outlier,rows:&[Observation],probes:&[Value],b:&mut Budget,memory:u64,c:&AtomicBool
)->R<Value>{
 let target=&g.ports[o.target];let original=repository::import(&json!({"snapshot":snapshot,"entry":target.entry,"grant":{"memoryBytes":memory}}),c)?;
 if original["state"]!="linked"||original["program"]!=target.program{return Err("E_INTEGRITY: original cross-language target did not reopen identically".into());}
 let mut cases=vec![];
 for row in rows{let Some((x,want,reference))=target_value(g,o,row)else{continue;};
  let baseline=observed_execution(target,&x,b,c)?;
  let id=digest("control.internal-neutral-source-contract-observation",&json!({"target":target.entry,"input":x,"expected":want,"actualIndependentSourceComparators":reference}))?;
  cases.push(json!({"id":id,"input":x,"partition":if row.partition=="candidate-selection"{"candidate-selection"}else{"fit"},"state":if baseline.is_some(){"observed-completion"}else{"actual-original-source-execution-failed"},"observedOriginalSource":true,"output":baseline.as_ref().map(|r|r["output"].clone()),"nativeExecutionReceipt":baseline.as_ref().map(|r|r["receipt"].clone()),"objectiveAssessment":[{"expected":want,"actualReferenceDirectedOriginalSourceRequirement":true,"actualOriginalReferenceObservation":reference}]}));
 }
 let mut result=json!({"schema":"asterion.control.internal-cross-language-source-contract-repair/1","state":"native-internal-source-role-contradiction","actualOriginalDefectiveRoleHypothesis":target.entry,"actualSourceDisjointCorroboratingRoles":o.refs.iter().map(|i|g.ports[*i].entry.clone()).collect::<Vec<_>>(),"actualOriginalTargetContradictions":o.contradictions,"actualAdmittedSharedSourceContractInputs":o.admitted,"actualOriginalCommonInputShape":g.shape,"actualCommonNeutralOutputShape":g.output,"actualTypedRoleAlignment":g.alignment,"actualOriginalSourceContractCases":cases,"actualCrossLanguageConsensusIsOwnerIntentProof":false,"actualExistingAuthoredTestLabelsOpened":false,"actualOriginalRepositoryModified":false,"actualHostCompilationEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if q["diagnoseOnly"]==true{return Ok(result);}
 let fit=json!({"actualReferenceDirectedCausalFit":true,"cases":cases,"actualIndependentAuthoredEvaluationOpened":false});
 let original_shape=&target.signature["inputProjection"]["shape"];
 let preserve_rows=if original_shape!=&g.shape{
  repository_probes::probes(original_shape,&json!({"actualOriginalTargetRole":target.entry,"independentCommonSourceShape":g.shape,"purpose":"original-valid-context-preservation-outside-neutral-domain"}),&[],memory/8,c)?
 }else{vec![]};
 let original_preservation=preservation_observations(g,o,&preserve_rows,false,b,c)?;
 let mut candidates=vec![];
 let mut slice=b.investigation_slice(4)?;
 let causal=repository_objective_repair::reference_directed_causal_plans(&target.program,&fit,&q["grant"],memory,&mut slice,c);
 b.settle_investigation(&slice)?;
 match causal{
  Ok(plans)=>for edits in plans{if let Ok(p)=repository_objective_repair::materialize(&target.program,&json!(edits)){if p!=target.program{candidates.push((p,json!({"kind":"native-cross-language-causal-source-invention","actualOriginalSourceEdits":edits})));}}},
  Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>result["actualCausalSourceInventionPending"]=json!(e)
 }
 for &j in &o.refs{
  if let Ok(p)=g.maps[o.target].guarded_transfer_from(&g.maps[j],&g.shape,&target.signature["returnProjection"]["shape"]){candidates.push((p,json!({"kind":"native-guarded-cross-language-source-mechanism","actualOriginalIndependentDonor":g.ports[j].entry,"actualOutsideCommonInputDomainUsesOriginalTarget":true}))); }
 }
 let mut viable=BTreeMap::<String,Value>::new();let mut considered=BTreeSet::new();
 for (p,reason) in candidates{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native cross-language mechanism competition".into());}
  let pin=digest("control.internal-cross-language-source-mechanism",&p)?;if !considered.insert(pin.clone()){continue;}
  let mut replay=vec![];let mut good=true;
  for row in rows{let Some((input,want,_))=target_value(g,o,row)else{continue;};
   let got=match b.run(&p,&input,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{good=false;break;}};
   if got["output"]!=want{good=false;break;}
   replay.push(json!({"input":input,"actualSourceConsensusTargetOutput":want,"actualIndependentCandidateOutput":got["output"],"matched":true}));
  }
  if !good||replay.len()<2{continue;}
  let mut preservation=vec![];
  for(input,want)in &original_preservation{
   let got=match b.run(&p,input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>{good=false;break;}};
   if got["output"]!=*want{good=false;break;}
   preservation.push(json!({"input":input,"actualOriginalOutputOutsideCommonDomain":want,"actualCandidateOutput":got["output"],"matched":true}));
  }
  if !good{continue;}
  let source=match repository_objective_repair::materialize_verified_transfer(snapshot,&target.entry,&original,&p,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
  let source_pin=digest("control.internal-cross-language-reopened-source",&source["sourceProposal"])?;
  viable.entry(source_pin).or_insert(json!({"actualNativeProgramDigest":pin,"actualSourceMechanismReason":reason,"actualSourceReplay":replay,"actualOriginalOutsideCommonDomainPreservationReplay":preservation,"actualMaterializedAndReopenedSource":source}));
 }
 let local=viable.values().filter(|r|r["actualSourceMechanismReason"]["kind"]=="native-cross-language-causal-source-invention").cloned().collect::<Vec<_>>();
 let selected=if local.is_empty(){viable.values().cloned().collect::<Vec<_>>()}else{local};
 if selected.len()!=1{result["actualDistinctViableOriginalSourceMechanisms"]=json!(selected);return Ok(result);}
 let frozen=&selected[0];let frozen_pin=digest("control.internal-cross-language-frozen-source-repair",frozen)?;
 // Original reserved source observations have not been opened before this
 // exact source candidate is frozen. Only the common typed domain is claimed.
 let reserved=observations(g,probes,true,Some(&o.refs),b,c)?;let mut passed=true;let mut evaluated=vec![];
 for row in &reserved{
  let Some((input,want,proof))=target_value(g,o,row)else{
   if o.refs.iter().all(|j|row.evidence[*j].is_some()){passed=false;evaluated.push(json!({"actualCommonInput":row.input,"actualReservedCompetingReferenceBehaviorOrTargetType":true,"matched":false}));}
   continue;
  };
  let got=match b.run(&frozen["actualMaterializedAndReopenedSource"]["relinkedProgram"],&input,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{passed=false;evaluated.push(json!({"input":input,"actualReopenedSourceFailure":e,"matched":false}));continue;}};
  let matched=got["output"]==want;passed&=matched;evaluated.push(json!({"input":input,"actualCorroboratingSourceExpected":want,"actualOriginalIndependentSourceEvidence":proof,"actualReopenedTargetOutput":got["output"],"actualReopenedTargetReceipt":got["receipt"],"matched":matched}));
 }
 let mut preserve_results=vec![];
 for(input,want)in preservation_observations(g,o,&preserve_rows,true,b,c)?{
  let got=match b.run(&frozen["actualMaterializedAndReopenedSource"]["relinkedProgram"],&input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{passed=false;preserve_results.push(json!({"input":input,"actualReopenedSourceError":e,"matched":false}));continue;}};
  let matched=got["output"]==want;passed&=matched;preserve_results.push(json!({"input":input,"actualOriginalOutsideCommonDomainOutput":want,"actualReopenedTargetOutput":got["output"],"matched":matched}));
 }
 result["actualOriginalReservedOutsideCommonDomainPreservation"]=json!(preserve_results);
 result["actualFrozenCrossLanguageRepair"]=json!({"candidateDigest":frozen_pin,"candidate":frozen});
 result["actualReservedIndependentSourceExecutions"]=json!(evaluated);
 result["actualAffectedUnrelatedPublicRootsPreservationEstablished"]=json!(false);
 if evaluated.iter().any(|r|r["matched"]==true)&&passed{result["state"]=json!("native-frozen-cross-language-source-contract-repair-candidate");result["sourceProposal"]=frozen["actualMaterializedAndReopenedSource"]["sourceProposal"].clone();}
 Ok(result)
}

pub(super) fn run(q:&Value,objective:&str,discovery:&Value,c:&AtomicBool)->R<Option<Value>>{
 let snapshot=&q["snapshot"];let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let direction=directional(objective);
 let manifest=snapshot["files"].as_array().ok_or("E_SCOPE: original exact cross-language source inventory")?;
 let languages=manifest.iter().filter_map(|r|r["path"].as_str().filter(|p|production(p)).and_then(source_language)).collect::<BTreeSet<_>>();
 if let Some((target,reference))=&direction{
  if !languages.contains(target.as_str())||!languages.contains(reference.as_str()){return Ok(None);}
 }else if languages.iter().map(|l|family(l)).collect::<BTreeSet<_>>().len()<3{return Ok(None);}
 let mut b=Budget::new(q)?;
 let hashes=source_hashes(snapshot)?;
 let terms=words(objective);
 let mut roles=BTreeMap::<String,Vec<source_port_inventory::Declaration>>::new();
 let mut source_only=Value::Object(snapshot.as_object().ok_or("E_SCOPE: original repository metadata")?.iter().filter(|(k,_)|k.as_str()!="files").map(|(k,v)|(k.clone(),v.clone())).collect());
 source_only["files"]=json!(manifest.iter().filter(|r|r["path"].as_str().is_some_and(production)).cloned().collect::<Vec<_>>());
 for d in source_port_inventory::declarations(&source_only,&json!({"memoryBytes":memory/2}),&mut b,c)?{
  if d.entry["path"].as_str().is_none_or(|p|!production(p)){continue;}
  let key=role(&d);if !key.is_empty(){roles.entry(key).or_default().push(d);}
 }
 let mut groups=roles.into_iter().filter(|(_,r)|r.iter().map(|d|if direction.is_some(){d.language.as_str()}else{family(&d.language)}).collect::<BTreeSet<_>>().len()>=if direction.is_some(){2}else{3}).map(|(key,r)|{
  let score=words(&key).intersection(&terms).count();(score,key,r)
 }).collect::<Vec<_>>();
 groups.sort_by_key(|r|(Reverse(r.0),r.1.clone()));
 let strongest=groups.first().map_or(0,|r|r.0);
 let mut reports=vec![];
 for(score,role,definitions)in groups{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: cross-language source role investigation".into());}
  if strongest>0&&score<strongest{continue;}
  let mut ports=vec![];
  for d in definitions{
   match link(snapshot,&d,memory/4,c,&mut b){
    Ok(p)if p.dependency_paths.iter().all(|x|production(x))=>ports.push(p),
    Ok(_)=>{},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}
   }
  }
  if ports.iter().map(|p|if direction.is_some(){p.declaration.language.as_str()}else{family(&p.declaration.language)}).collect::<BTreeSet<_>>().len()<if direction.is_some(){2}else{3}{continue;}
  let Some(neutral)=align_group(&ports,&mut b,c)?else{continue;};
  let identity=json!({"originalRole":role,"actualNeutralInput":neutral.shape,"originalSourceOwners":ports.iter().map(|p|p.entry.clone()).collect::<Vec<_>>()});
  let probes=repository_probes::probes(&neutral.shape,&identity,&[],memory/8,c)?;
  let development=observations(&neutral,&probes,false,None,&mut b,c)?;
  let mut winners=outliers(&neutral,&development,&hashes,&direction,&mut b,c)?;
  if winners.len()!=1{
   if !winners.is_empty(){reports.push(json!({"actualOriginalSourceRole":role,"actualCompetingOutlierHypotheses":winners.iter().map(|r|neutral.ports[r.target].entry.clone()).collect::<Vec<_>>() }));}
   continue;
  }
  let winner=winners.pop().unwrap();
  match repair(q,snapshot,&neutral,&winner,&development,&probes,&mut b,memory/2,c){
   Ok(v)=>reports.push(v),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>reports.push(json!({"actualOriginalSourceRole":role,"actualOutlierOriginalEntry":neutral.ports[winner.target].entry,"actualRepairSearchUnresolved":e}))
  }
 }
 if reports.is_empty(){return Ok(None);}
 let mut result=json!({"schema":"asterion.control.original-repository-internal-cross-language-contracts/1","state":"native-internal-cross-language-source-contract-diagnosis","originalObjective":objective,"entryDiscovery":discovery,"actualOriginalCrossLanguageContractDirection":direction,"actualInternalSourceRoleDiagnoses":reports,"actualRepositoryModified":false,"actualOwnerIntentIndependentlyEstablished":false,"actualExistingTestLabelsOpened":false,"actualHostCompilationEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()});
 let proposals=reports.iter().filter_map(|r|r.get("sourceProposal")).cloned().collect::<Vec<_>>();
 if proposals.len()==1{result["state"]=json!("native-frozen-internal-cross-language-source-repair-candidate");result["sourceProposal"]=proposals[0].clone();}
 Ok(Some(result))
}
