//! Induce Boolean correction regions from actual original reference-relative
//! fit executions. Unlike literal contract lowering, the learner derives
//! previously absent guard conjunctions from typed input relationships and
//! conflicting observations, before candidate selection or final replay.
//! Exact source materialization and host execution remain separate.
use super::{digest,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Observation{input:Value,expected:bool,original:bool,id:Value,paired:bool}
#[derive(Clone)]struct Term{native:Value,positive:BTreeSet<usize>,exclude:BTreeSet<usize>}
#[derive(Clone)]struct Region{native:Value,positive:BTreeSet<usize>,terms:usize}
fn scalar(ty:&str,v:&Value)->bool{match ty{"Str"=>v.is_string(),"Bool"=>v.is_boolean(),"I64"=>v.as_i64().is_some(),"U64"=>v.as_u64().is_some(),"I32"=>v.as_i64().is_some_and(|x|i32::try_from(x).is_ok()),"U32"=>v.as_u64().is_some_and(|x|u32::try_from(x).is_ok()),"Usize"=>v.as_u64().is_some_and(|x|u32::try_from(x).is_ok()),_=>false}}
fn input(name:&str)->Value{json!({"op":"input","path":format!("/{name}")})}
fn equal(a:Value,b:Value,same:bool)->Value{let eq=json!({"op":"compare","operator":"in","args":[a,{"op":"array","items":[b]}]});if same{eq}else{json!({"op":"not","value":eq})}}
fn integer(v:&Value)->Option<i128>{v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from))}
fn ordered(a:&Value,b:&Value,op:&str)->bool{let Some((a,b))=integer(a).zip(integer(b))else{return false;};match op{"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,_=>false}}
fn ordinal_op(a:Value,b:Value,op:&str)->Value{json!({"op":"compare","operator":op,"numeric":"exact-real","args":[a,b]})}
fn combine(op:&str,items:impl IntoIterator<Item=Value>)->Option<Value>{items.into_iter().reduce(|a,b|json!({"op":op,"items":[a,b]}))}
fn rows(report:&Value,fields:&BTreeMap<String,String>)->Result<Vec<Observation>,String>{
 let mut rows=vec![];let mut seen=BTreeMap::new();for row in report["cases"].as_array().into_iter().flatten(){
  if row["partition"]!="fit"||row["state"]!="observed-completion"||row["observedOriginalSource"]!=true||!row["nativeExecutionReceipt"].is_object(){continue;}
  if row.get("sourceRelativeReferenceExcluded").is_some()||row.get("sourceRelativeReferenceUnqualified").is_some(){continue;}
  let Some(original)=row["output"].as_bool()else{continue;};let Some(v)=row["input"].as_object()else{continue;};if fields.iter().any(|(f,t)|v.get(f).is_none_or(|x|!scalar(t,x))){continue;}
  let evidence=row["objectiveAssessment"].as_array().filter(|v|!v.is_empty());let Some(expected)=evidence.map_or(Some(original),|v|v.first()?.get("expected")?.as_bool())else{continue;};
  if evidence.is_some_and(|v|v.iter().any(|r|r["expected"].as_bool()!=Some(expected))){return Err("E_EVIDENCE: inconsistent original paired fit expectation".into());}
  let paired=evidence.is_some_and(|v|v.iter().any(|a|a["sourceRelativeOriginalReferenceObservation"]==true&&a["referenceOriginalExecutionReceipt"].is_object()));
  let pin=digest("control.engineering.behavior-region-fit-input",&row["input"])?;if let Some(prior)=seen.insert(pin,expected){if prior!=expected{return Err("E_EVIDENCE: inconsistent duplicate original paired fit expectation".into());}continue;}
  rows.push(Observation{input:row["input"].clone(),expected,original,id:row["id"].clone(),paired});
 }
 Ok(rows)
}
fn term(native:Value,observations:&[Observation],side:bool,predicate:impl Fn(&Value)->bool)->Option<Term>{
 let positive=observations.iter().enumerate().filter(|(_,r)|r.expected==side&&predicate(&r.input)).map(|(i,_)|i).collect::<BTreeSet<_>>();
 let exclude=observations.iter().enumerate().filter(|(_,r)|r.expected!=side&&!predicate(&r.input)).map(|(i,_)|i).collect::<BTreeSet<_>>();
 if positive.is_empty(){None}else{Some(Term{native,positive,exclude})}
}
fn terms(observations:&[Observation],fields:&BTreeMap<String,String>,seed:usize,side:bool)->Vec<Term>{
 let mut result=vec![];let input_values=&observations[seed].input;
 for (name,ty) in fields{let v=&input_values[name];for same in [true,false]{
  // Literal inequalities are learned from contrasting original fit values,
  // never from unobserved values supplied by the development process.
  let mut literals=BTreeMap::<String,Value>::new();for r in observations{if scalar(ty,&r.input[name])&&(r.input[name]==*v)==same{literals.insert(r.input[name].to_string(),r.input[name].clone());}}
  for literal in literals.values(){let native=equal(input(name),json!({"op":"const","value":literal}),same);if let Some(t)=term(native,observations,side,|x|(x[name]==*literal)==same){if t.positive.contains(&seed){result.push(t);}}}
 }
  if matches!(ty.as_str(),"I64"|"U64"|"I32"|"U32"|"Usize"){
   // Exact integer boundary relationships. Fit literals are the only
   // candidate boundary source; no new comparator thresholds are invented.
   let mut literals=BTreeMap::<i128,Value>::new();for r in observations{if let Some(n)=integer(&r.input[name]){literals.insert(n,r.input[name].clone());}}
   for literal in literals.values(){for op in ["lt","le","gt","ge"]{if !ordered(v,literal,op){continue;}if let Some(t)=term(ordinal_op(input(name),json!({"op":"const","value":literal}),op),observations,side,|x|ordered(&x[name],literal,op)){if t.positive.contains(&seed){result.push(t);}}}}
  }
 }
 let pairs=fields.iter().collect::<Vec<_>>();for i in 0..pairs.len(){for j in i+1..pairs.len(){let (a,ta)=pairs[i];let (b,tb)=pairs[j];if ta!=tb{continue;}let same=input_values[a]==input_values[b];if let Some(t)=term(equal(input(a),input(b),same),observations,side,|x|(x[a]==x[b])==same){if t.positive.contains(&seed){result.push(t);}}
  if matches!(ta.as_str(),"I64"|"U64"|"I32"|"U32"|"Usize"){for op in ["lt","le","gt","ge"]{if !ordered(&input_values[a],&input_values[b],op){continue;}if let Some(t)=term(ordinal_op(input(a),input(b),op),observations,side,|x|ordered(&x[a],&x[b],op)){if t.positive.contains(&seed){result.push(t);}}}}
 }}
 // Observationally identical terms are not automatically equivalent source
 // functions. Preserve all alternatives, but rank high support and contrast.
 result.sort_by_key(|t|(std::cmp::Reverse(t.exclude.len()),std::cmp::Reverse(t.positive.len()),t.native.to_string()));result
}
fn regions(terms:&[Term],negative:&BTreeSet<usize>,seed:usize,work:&mut usize,cancel:&AtomicBool)->Result<Vec<Region>,String>{
 fn search(terms:&[Term],negative:&BTreeSet<usize>,chosen:&mut BTreeSet<usize>,covered:&BTreeSet<usize>,support:&BTreeSet<usize>,seen:&mut BTreeSet<Vec<usize>>,out:&mut Vec<Region>,work:&mut usize,cancel:&AtomicBool,depth:usize)->Result<(),String>{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native observed correction-region induction".into());}if *work==0||out.len()>=64{return Ok(());}*work-=1;
  let key=chosen.iter().copied().collect::<Vec<_>>();if !seen.insert(key){return Ok(());}
  if negative.is_subset(covered){if support.len()>=2&&!chosen.is_empty(){let native=combine("and",chosen.iter().map(|i|terms[*i].native.clone())).ok_or("E_INVARIANT: observed correction region")?;out.push(Region{native,positive:support.clone(),terms:chosen.len()});}return Ok(());}
  if chosen.len()>=depth{return Ok(());}let next=negative.difference(covered).min_by_key(|n|terms.iter().filter(|t|t.exclude.contains(*n)).count()).copied().unwrap();
  for (i,t) in terms.iter().enumerate(){if chosen.contains(&i)||!t.exclude.contains(&next){continue;}let new_support=support.intersection(&t.positive).copied().collect::<BTreeSet<_>>();if new_support.len()<2{continue;}let new_coverage=covered.union(&t.exclude).copied().collect();chosen.insert(i);search(terms,negative,chosen,&new_coverage,&new_support,seen,out,work,cancel,depth)?;chosen.remove(&i);if out.len()>=64||*work==0{break;}}
  Ok(())
 }
 let support=terms.iter().filter(|t|t.positive.contains(&seed)).flat_map(|t|t.positive.iter().copied()).collect();
 let mut result=vec![];for depth in 1..=4{search(terms,negative,&mut BTreeSet::new(),&BTreeSet::new(),&support,&mut BTreeSet::new(),&mut result,work,cancel,depth)?;if !result.is_empty(){break;}}
 result.sort_by_key(|r|(r.terms,std::cmp::Reverse(r.positive.len()),r.native.to_string()));Ok(result)
}
/// Return several frozen structural proposals ranked by exact observed fit
/// support and minimum predicate size. No selection/final observation is read.
pub(super) fn derive(program:&Value,binding:&Value,report:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if binding["schema"]!="asterion.control.rust-source-binding/1"||binding["returnProjection"]!="boolean"||program["functions"].as_object().is_none_or(|v|!v.is_empty()){return Ok(vec![]);}
 if resident_bytes(report)?.saturating_mul(8)>memory{return Err("E_RESOURCE: observed correction-region induction admission".into());}
 let Some(fields)=binding["originalDeclaredValueSignature"]["parameters"].as_object()else{return Ok(vec![]);};if fields.is_empty()||fields.len()>12{return Ok(vec![]);}
 let fields=fields.iter().filter_map(|(name,ty)|Some((name.clone(),ty.as_str()?.to_owned()))).collect::<BTreeMap<_,_>>();if fields.keys().any(|v|v.contains('/')||v.contains('~')){return Ok(vec![]);}
 let observations=rows(report,&fields)?;if observations.len()>256||observations.iter().filter(|r|r.paired&&r.original!=r.expected).count()<2{return Ok(vec![]);}
 let mut sides=BTreeMap::<bool,Vec<(Value,Value)>>::new();let mut work=100_000usize;
 for side in [true,false]{let positives=observations.iter().enumerate().filter(|(_,r)|r.expected==side&&r.original!=side).map(|(i,_)|i).collect::<BTreeSet<_>>();let negative=observations.iter().enumerate().filter(|(_,r)|r.expected!=side).map(|(i,_)|i).collect::<BTreeSet<_>>();if positives.is_empty(){continue;}if positives.len()<2||negative.is_empty(){return Ok(vec![]);}
  let positive_domain=observations.iter().enumerate().filter(|(_,r)|r.expected==side).map(|(i,_)|i).collect::<BTreeSet<_>>();let mut unique=BTreeMap::<String,Region>::new();let mut domain_explained=BTreeSet::new();
  // Correcting contradictions and representing the entire positive fit domain
  // are separately useful. A repair can generalize a missing branch through
  // correct original neighboring examples, not just erroneous samples.
  for seed in positives.iter().chain(positive_domain.difference(&positives)){
   if domain_explained.contains(seed){continue;}let mut terms=terms(&observations,&fields,*seed,side);terms.truncate(256);for r in regions(&terms,&negative,*seed,&mut work,cancel)?{domain_explained.extend(r.positive.iter().copied());unique.insert(r.native.to_string(),r);}if work==0{break;}
  }
  let mut choices=unique.into_values().collect::<Vec<_>>();choices.sort_by_key(|r|(r.terms,std::cmp::Reverse(r.positive.len()),r.native.to_string()));let mut covers=vec![];
  for domain in [&positive_domain,&positives]{for lead in 0..choices.len().min(8){let mut missing=domain.clone();let mut used=vec![];let mut picked=BTreeSet::new();while !missing.is_empty(){let selected=if used.is_empty(){Some(lead)}else{choices.iter().enumerate().filter(|(i,r)|!picked.contains(i)&&!r.positive.is_disjoint(&missing)).min_by_key(|(_,r)|(std::cmp::Reverse(r.positive.intersection(&missing).count()),r.terms,r.native.to_string())).map(|(i,_)|i)};let Some(i)=selected else{break;};let r=&choices[i];picked.insert(i);missing=missing.difference(&r.positive).copied().collect();used.push(r.clone());}
   if !missing.is_empty(){continue;}let guard=combine("or",used.iter().map(|r|r.native.clone())).ok_or("E_INVARIANT: correction-region cover")?;let proof=json!({"expected":side,"fitContradictions":positives.len(),"fitOppositeEvidence":negative.len(),"representedCompletePositiveFitDomain":*domain==positive_domain,"boundedSearchNotExhaustive":true,"regions":used.iter().map(|r|json!({"expression":r.native,"fitPositiveSupport":r.positive.iter().map(|i|observations[*i].id.clone()).collect::<Vec<_>>(),"fitCorrectionSupport":r.positive.intersection(&positives).map(|i|observations[*i].id.clone()).collect::<Vec<_>>(),"termCount":r.terms})).collect::<Vec<_>>()});if !covers.iter().any(|(g,_)|g==&guard){covers.push((guard,proof));}}}
  if covers.is_empty(){return Ok(vec![]);}covers.sort_by_key(|(guard,proof)|(!proof["representedCompletePositiveFitDomain"].as_bool().unwrap_or(false),proof["regions"].as_array().into_iter().flatten().map(|r|r["termCount"].as_u64().unwrap_or(u64::MAX)).fold(0u64,u64::saturating_add),proof["regions"].as_array().map_or(usize::MAX,Vec::len),guard.to_string()));sides.insert(side,covers);
 }
 let pass=vec![(Value::Null,Value::Null)];let yes=sides.get(&true).unwrap_or(&pass);let no=sides.get(&false).unwrap_or(&pass);let mut out=vec![];let before=&program["body"];
 for (y,yp) in yes{for(n,np) in no{for positive_first in [true,false]{let mut after=before.clone();for (side,guard)in if positive_first{[(true,y),(false,n)]}else{[(false,n),(true,y)]}{if guard.is_null(){continue;}after=if side{json!({"op":"or","items":[after,guard]})}else{json!({"op":"if","condition":guard,"then":{"op":"const","value":false},"else":after})};}if after==*before||out.iter().any(|r:&Value|r["after"]==after){continue;}out.push(json!({"path":"/body","field":"$expression","before":before,"after":after,"sourceNodeOperation":"observed-fit-correction-region-induction","resultType":"boolean","actualFitEvidenceOnly":true,"selectionAndFinalEvidenceRead":false,"originalComputationOutsideInducedRegionPreserved":true,"regionEvidence":[yp,np],"actualFitRows":observations.len(),"nativeInducedNewConditionNotSupplied":true}));if out.len()>=64{return Ok(out);}}}}
 Ok(out)
}
