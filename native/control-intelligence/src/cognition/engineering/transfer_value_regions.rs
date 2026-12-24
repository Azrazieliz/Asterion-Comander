//! Learn structured Rust source outputs from paired observed original fit
//! executions. Fit evidence supplies neither the new computation nor source
//! AST. A bounded expression search induces literal invariants, named input
//! projections, nested records/arrays, and typed conditional partitions.
//! Exact source reification and independent selection/final replay are separate.
use super::{digest,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Row{input:Value,expected:Value,paired:bool,id:Value}
#[derive(Clone)]struct Feature{native:Value,yes:BTreeSet<usize>}
fn scalar(ty:&str,v:&Value)->bool{match ty{"Str"=>v.is_string(),"Bool"=>v.is_boolean(),"I64"=>v.as_i64().is_some(),"U64"=>v.as_u64().is_some(),"I32"=>v.as_i64().is_some_and(|x|i32::try_from(x).is_ok()),"U32"=>v.as_u64().is_some_and(|x|u32::try_from(x).is_ok()),"Usize"=>v.as_u64().is_some_and(|x|u32::try_from(x).is_ok()),_=>false}}
fn int(v:&Value)->Option<i128>{v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from))}
fn order(a:&Value,b:&Value,op:&str)->bool{let Some((a,b))=int(a).zip(int(b))else{return false;};match op{"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,_=>false}}
fn input(name:&str)->Value{json!({"op":"input","path":format!("/{name}")})}
fn const_(v:Value)->Value{json!({"op":"const","value":v})}
fn equality(a:Value,b:Value,same:bool)->Value{let expr=json!({"op":"compare","operator":"in","args":[a,{"op":"array","items":[b]}]});if same{expr}else{json!({"op":"not","value":expr})}}
fn ordering(a:Value,b:Value,op:&str)->Value{json!({"op":"compare","operator":op,"numeric":"exact-real","args":[a,b]})}
fn if_(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn output_shape(v:&Value)->Value{match v{Value::Object(o)=>json!({"record":o.iter().map(|(k,v)|(k.clone(),output_shape(v))).collect::<BTreeMap<_,_>>() }),Value::Array(a)=>json!({"array":a.iter().map(output_shape).collect::<Vec<_>>()}),Value::Null=>json!("null"),Value::Bool(_)=>json!("boolean"),Value::Number(n)=>json!(if n.is_i64()||n.is_u64(){"integer"}else{"number"}),Value::String(_)=>json!("string")}}
fn extent(v:&Value)->usize{match v{Value::Object(o)=>1+o.values().map(extent).sum::<usize>(),Value::Array(a)=>a.iter().map(extent).sum(),_=>1}}
fn rows(report:&Value,fields:&BTreeMap<String,String>)->Result<Vec<Row>,String>{let mut out=vec![];let mut seen=BTreeMap::new();for row in report["cases"].as_array().into_iter().flatten(){
 if row["partition"]!="fit"||row["state"]!="observed-completion"||row["observedOriginalSource"]!=true||!row["nativeExecutionReceipt"].is_object()||row.get("sourceRelativeReferenceExcluded").is_some()||row.get("sourceRelativeReferenceUnqualified").is_some(){continue;}
 let Some(input)=row["input"].as_object()else{continue;};if fields.iter().any(|(f,t)|input.get(f).is_none_or(|x|!scalar(t,x))){continue;}
 let assessments=row["objectiveAssessment"].as_array().filter(|v|!v.is_empty());if let Some(a)=assessments{if a.iter().any(|r|r["expected"]!=a[0]["expected"]){return Err("E_EVIDENCE: inconsistent original structured fit expectations".into());}}
 let paired=assessments.is_some_and(|v|v.iter().any(|a|a["sourceRelativeOriginalReferenceObservation"]==true&&a["referenceOriginalExecutionReceipt"].is_object()));
 // Nonpaired explicit contracts are not evidence of this relative output
 // mechanism. Keep only actual original preservation rows outside it.
 if assessments.is_some()&&!paired{continue;}
 let expected=assessments.map_or_else(||row["output"].clone(),|v|v[0]["expected"].clone());let pin=digest("control.engineering.structured-region-fit-input",&row["input"])?;
 if let Some(prior)=seen.insert(pin,(expected.clone(),paired)){if prior!=(expected.clone(),paired){return Err("E_EVIDENCE: conflicting duplicate structured trace output".into());}continue;}
 out.push(Row{input:row["input"].clone(),expected,paired,id:row["id"].clone()});
 }Ok(out)}
fn feature(native:Value,rows:&[Row],predicate:impl Fn(&Value)->bool)->Option<Feature>{let yes=rows.iter().enumerate().filter(|(_,r)|predicate(&r.input)).map(|(i,_)|i).collect::<BTreeSet<_>>();if yes.is_empty()||yes.len()==rows.len(){None}else{Some(Feature{native,yes})}}
fn features(rows:&[Row],fields:&BTreeMap<String,String>)->Vec<Feature>{let mut all=vec![];for (name,ty) in fields{
 if ty=="Bool"{for polarity in [true,false]{let native=if polarity{input(name)}else{json!({"op":"not","value":input(name)})};if let Some(f)=feature(native,rows,|v|v[name].as_bool()==Some(polarity)){all.push(f);}}}
 let mut values=BTreeMap::new();for r in rows{values.insert(r.input[name].to_string(),r.input[name].clone());}
 for v in values.values(){for polarity in [true,false]{if let Some(f)=feature(equality(input(name),const_(v.clone()),polarity),rows,|x|(x[name]==*v)==polarity){all.push(f);}}if matches!(ty.as_str(),"I64"|"U64"|"I32"|"U32"|"Usize"){for op in ["lt","le","gt","ge"]{if let Some(f)=feature(ordering(input(name),const_(v.clone()),op),rows,|x|order(&x[name],v,op)){all.push(f);}}}}
 }
 let fields=fields.iter().collect::<Vec<_>>();for i in 0..fields.len(){for j in i+1..fields.len(){let (a,ta)=fields[i];let (b,tb)=fields[j];if ta!=tb{continue;}for polarity in [true,false]{if let Some(f)=feature(equality(input(a),input(b),polarity),rows,|x|(x[a]==x[b])==polarity){all.push(f);}}if matches!(ta.as_str(),"I64"|"U64"|"I32"|"U32"|"Usize"){for op in ["lt","le","gt","ge"]{if let Some(f)=feature(ordering(input(a),input(b),op),rows,|x|order(&x[a],&x[b],op)){all.push(f);}}}}}
 // Same fit-vector features remain distinguishable on future data. Limit
 // only the ranked search, never claim observational equivalence is semantic.
 all.sort_by_key(|f|(extent(&f.native),f.native.to_string()));all
}
fn rank(v:&mut Vec<Value>,limit:usize){v.sort_by_key(|x|(extent(x),x.to_string()));v.dedup();v.truncate(limit);}
fn products(parts:&[Vec<Value>],limit:usize)->Vec<Vec<Value>>{let mut choices=vec![vec![]];for part in parts{let mut next=vec![];for p in &choices{for v in part{let mut sel=p.clone();sel.push(v.clone());next.push(sel);}}next.sort_by_key(|v|(v.iter().map(extent).sum::<usize>(),json!(v).to_string()));next.dedup();next.truncate(limit);choices=next;if choices.is_empty(){break;}}choices}
fn fit(pairs:&[(usize,Value)],rows:&[Row],fields:&BTreeMap<String,String>,features:&[Feature],depth:usize,work:&mut usize,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: observed structured output induction".into());}if *work==0||depth>5||pairs.len()<2{return Ok(vec![]);}*work-=1;
 let mut direct=vec![];if !pairs[0].1.is_object()&&!pairs[0].1.is_array()&&pairs.iter().all(|(_,v)|v==&pairs[0].1){direct.push(const_(pairs[0].1.clone()));}
 let distinct=pairs.iter().map(|(_,v)|v.to_string()).collect::<BTreeSet<_>>();if distinct.len()>1{for name in fields.keys(){if pairs.iter().all(|(i,v)|rows[*i].input[name]==*v){direct.push(input(name));}}}
 if pairs.iter().all(|(_,v)|v.is_boolean()){for f in features{if pairs.iter().all(|(i,v)|v.as_bool()==Some(f.yes.contains(i))){direct.push(f.native.clone());}}}
 if !direct.is_empty(){rank(&mut direct,8);return Ok(direct);}
 // Construct independently fitted data representation rather than retaining
 // per-input memorized objects. Child output relations use the same actual
 // inputs and can introduce their own conditional computation.
 if let Some(obj)=pairs[0].1.as_object(){let keys=obj.keys().cloned().collect::<Vec<_>>();if keys.len()<=16&&pairs.iter().all(|(_,v)|v.as_object().is_some_and(|o|o.keys().eq(keys.iter()))){let mut parts=vec![];for key in &keys{let sub=pairs.iter().map(|(i,v)|(*i,v[key].clone())).collect::<Vec<_>>();parts.push(fit(&sub,rows,fields,features,depth+1,work,cancel)?);}for chosen in products(&parts,8){direct.push(json!({"op":"record","fields":keys.iter().cloned().zip(chosen).collect::<BTreeMap<_,_>>() }));}}}
 if let Some(arr)=pairs[0].1.as_array(){if arr.len()<=16&&pairs.iter().all(|(_,v)|v.as_array().is_some_and(|a|a.len()==arr.len())){let mut parts=vec![];for i in 0..arr.len(){let sub=pairs.iter().map(|(j,v)|(*j,v[i].clone())).collect::<Vec<_>>();parts.push(fit(&sub,rows,fields,features,depth+1,work,cancel)?);}for chosen in products(&parts,8){direct.push(json!({"op":"array","items":chosen}));}}}
 if !direct.is_empty(){rank(&mut direct,8);return Ok(direct);}
 // If direct projection/composition is insufficient, synthesize a bounded
 // conditional tree whose leaves must each generalize at least two fit rows.
 let mut splits=vec![];for f in features{let (a,b):(Vec<_>,Vec<_>)=pairs.iter().cloned().partition(|(i,_)|f.yes.contains(i));if a.len()<2||b.len()<2{continue;}let kinds=|r:&[(usize,Value)]|r.iter().map(|(_,v)|v.to_string()).collect::<BTreeSet<_>>().len();let score=kinds(&a)+kinds(&b);splits.push((score,std::cmp::Reverse(a.len().min(b.len())),extent(&f.native),f,a,b));}
 splits.sort_by_key(|(score,balance,size,f,_,_)|(*score,*balance,*size,f.native.to_string()));for (_,_,_,f,a,b) in splits.into_iter().take(24){if *work==0{break;}let aa=fit(&a,rows,fields,features,depth+1,work,cancel)?;if aa.is_empty(){continue;}let bb=fit(&b,rows,fields,features,depth+1,work,cancel)?;for x in &aa{for y in &bb{if x!=y{direct.push(if_(f.native.clone(),x.clone(),y.clone()));}}}rank(&mut direct,8);if direct.len()>=8{break;}}
 Ok(direct)
}
pub(super) fn derive(program:&Value,binding:&Value,report:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if binding["schema"]!="asterion.control.rust-source-binding/1"||binding["returnProjection"]!="json"{return Ok(vec![]);}
 if resident_bytes(report)?.saturating_mul(8)>memory{return Err("E_RESOURCE: structured relative fit workspace".into());}let Some(fields)=binding["originalDeclaredValueSignature"]["parameters"].as_object()else{return Ok(vec![]);};if fields.is_empty()||fields.len()>12{return Ok(vec![]);}
 let fields=fields.iter().filter_map(|(name,ty)|Some((name.clone(),ty.as_str()?.to_owned()))).collect::<BTreeMap<_,_>>();if fields.keys().any(|n|n.contains('/')||n.contains('~')){return Ok(vec![]);}
 let rows=rows(report,&fields)?;if rows.len()>512{return Ok(vec![]);}let positive=rows.iter().enumerate().filter(|(_,r)|r.paired).map(|(i,r)|(i,r.expected.clone())).collect::<Vec<_>>();if positive.len()<3||positive.len()==rows.len(){return Ok(vec![]);}
 let mut features=features(&rows,&fields);features.truncate(2048);let mut work=40_000;let applicability=rows.iter().enumerate().map(|(i,r)|(i,json!(r.paired))).collect::<Vec<_>>();let guards=fit(&applicability,&rows,&fields,&features,0,&mut work,cancel)?;
 // Correct neighboring original output regions may expose variable fields or
 // branch values that a single contradicted target region never varies.
 // Include only actual fit observations with a source-output representation
 // shape already demonstrated by paired expected outputs; keep a second
 // paired-only frontier, because neighboring behavior is not automatically
 // a proof that the same expression applies everywhere.
 let shapes=positive.iter().map(|(_,v)|output_shape(v).to_string()).collect::<BTreeSet<_>>();let mut augmented=positive.clone();for(i,row)in rows.iter().enumerate(){if !row.paired&&shapes.contains(&output_shape(&row.expected).to_string()){augmented.push((i,row.expected.clone()));}}
 let mut outputs=vec![];for training in [&augmented,&positive]{let inferred=fit(training,&rows,&fields,&features,0,&mut work,cancel)?;for expr in inferred{if !outputs.iter().any(|(x,_)|x==&expr){outputs.push((expr,training.iter().map(|(i,_)|rows[*i].id.clone()).collect::<Vec<_>>()));}}}
 let mut candidates=vec![];for guard in guards{for (output,evidence) in &outputs{let after=if_(guard.clone(),output.clone(),program["body"].clone());candidates.push(json!({"path":"/body","field":"$expression","before":program["body"],"after":after,"sourceNodeOperation":"paired-observed-structured-output-induction","resultType":"json","originalComputationOutsideInducedRegionPreserved":true,"actualFitEvidenceOnly":true,"selectionAndFinalEvidenceRead":false,"nativeInducedOutputExpression":output,"nativeInducedCondition":guard,"actualPairedFitSourceIds":positive.iter().map(|(i,_)|rows[*i].id.clone()).collect::<Vec<_>>(),"actualOutputRelationFitSourceIds":evidence,"originalFitEvidenceCount":rows.len(),"boundedExpressionFrontierNotExhaustive":true}));if candidates.len()>=64{return Ok(candidates);}}}
 Ok(candidates)
}
