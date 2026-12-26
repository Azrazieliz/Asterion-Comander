//! Induce a variable-length state recurrence from independently observed
//! prefix/suffix transitions. No domain engine or donor algorithm is required.
//! Candidate expressions are composed over typed values; the newly invented
//! whole recurrence is executed natively and lowered into a source package.
use super::{analysis,digest,nonempty,program,source_projection,transfer_learning::Budget};
use super::repository_system_invention::{Example,examples};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn cv(x:Value)->Value{json!({"op":"const","value":x})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn get(x:Value,p:&str)->Value{json!({"op":"get","value":x,"path":p})}
fn esc(x:&str)->String{x.replace('~',"~0").replace('/',"~1")}
fn input(p:&str)->Value{json!({"op":"input","path":p})}
fn stable(v:&Value)->String{v.to_string()}
#[derive(Clone)]struct Term{e:Value,rows:Vec<Value>,cost:usize}
type Pool=BTreeMap<String,Vec<Term>>;
fn signature(x:&[Value])->String{json!(x).to_string()}
fn keep(p:&mut Pool,t:Term,max:usize)->bool{
 let key=signature(&t.rows);if let Some(row)=p.get_mut(&key){if row[0].cost<t.cost||row.iter().any(|a|a.e==t.e){return false;}if row[0].cost>t.cost{row.clear();}if row.len()>=3{return false;}row.push(t);true}
 else if p.len()<max{p.insert(key,vec![t]);true}else{false}
}
fn paths(v:&Value,p:&str,into:&mut Vec<String>){if let Some(o)=v.as_object(){for(k,v)in o{let path=format!("{p}/{}",esc(k));into.push(path.clone());paths(v,&path,into);}}}
fn seed(p:&mut Pool,expression:Value,rows:Vec<Value>,max:usize){
 if rows.is_empty(){return;}let t=Term{e:expression.clone(),rows:rows.clone(),cost:1};keep(p,t,max);
 let mut fields=vec![];paths(&rows[0],"",&mut fields);for path in fields{if let Some(v)=rows.iter().map(|x|x.pointer(&path).cloned()).collect::<Option<Vec<_>>>(){keep(p,Term{e:get(expression.clone(),&path),rows:v,cost:2},max);}}
}
fn unary(a:&Term,op:&str)->Option<Term>{
 let rows=a.rows.iter().map(|x|match op{"length"=>x.as_array().map(|z|json!(z.len())).or_else(||x.as_str().map(|z|json!(z.chars().count()))),"singleton"=>Some(json!([x])),"not"=>x.as_bool().map(|b|json!(!b)),_=>None}).collect::<Option<Vec<_>>>()?;
 let e=if op=="singleton"{json!({"op":"array","items":[a.e]})}else if op=="not"{json!({"op":"not","value":a.e})}else{json!({"op":op,"value":a.e})};Some(Term{e,rows,cost:a.cost+1})
}
fn binary(a:&Term,b:&Term,op:&str)->Option<Term>{
 let commutative=matches!(op,"add"|"mul"|"eq"|"ne");if commutative&&stable(&a.e)>stable(&b.e){return None;}
 let rows=a.rows.iter().zip(&b.rows).map(|(x,y)|Some(match op{
 "add"=>json!(x.as_i64()?.checked_add(y.as_i64()?)?),"sub"=>json!(x.as_i64()?.checked_sub(y.as_i64()?)?),"mul"=>json!(x.as_i64()?.checked_mul(y.as_i64()?)?),
 "eq"=>json!(x==y),"ne"=>json!(x!=y),"lt"=>json!(x.as_i64()?<y.as_i64()?),"le"=>json!(x.as_i64()?<=y.as_i64()?),
 "in"=>json!(y.as_array()?.contains(x)),
 "concat"=>if let(Some(x),Some(y))=(x.as_array(),y.as_array()){json!(x.iter().chain(y).collect::<Vec<_>>())}else{json!(format!("{}{}",x.as_str()?,y.as_str()?))},
 "append"=>{let mut z=x.as_array()?.clone();z.push(y.clone());json!(z)},
 "without"=>{let mut z=x.as_array()?.clone();z.retain(|v|v!=y);json!(z)},
 _=>return None})).collect::<Option<Vec<_>>>()?;
 let e=match op{"add"|"sub"|"mul"=>json!({"op":"integer","operator":op,"args":[a.e,b.e]}),"eq"|"ne"|"lt"|"le"|"in"=>json!({"op":"compare","operator":op,"args":[a.e,b.e]}),"concat"=>json!({"op":"concat","args":[a.e,b.e]}),"append"=>json!({"op":"concat","args":[a.e,{"op":"array","items":[b.e]}]}),"without"=>json!({"op":"filter","value":a.e,"itemName":"filtered_value","indexName":"filtered_index","body":{"op":"compare","operator":"ne","args":[var("filtered_value"),b.e]}}),_=>return None};
 Some(Term{e,rows,cost:a.cost+b.cost+if op=="append"||op=="without"{2}else{1}})
}
/// Discover a new nested collection operator from actual element roles, not
/// domain labels: projection, equality partition, and membership partition
/// over any input/accumulator relation. This admits relational graph edges,
/// per-key state cells and structured sequence processing in the same search.
fn relation_terms(collection:&Term,selector:&[Term])->Vec<Term>{
 let Some(first)=collection.rows.iter().filter_map(Value::as_array).flatten().next()else{return vec![];};
 if !collection.rows.iter().all(Value::is_array){return vec![];}
 let mut roles=vec![String::new()];paths(first,"",&mut roles);roles.truncate(12);let mut out=vec![];
 for path in roles{let projected=collection.rows.iter().map(|r|r.as_array()?.iter().map(|x|if path.is_empty(){Some(x.clone())}else{x.pointer(&path).cloned()}).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>();
 let Some(projected)=projected else{continue;};let field=if path.is_empty(){var("nested_row")}else{get(var("nested_row"),&path)};
 if !path.is_empty(){out.push(Term{e:json!({"op":"map","value":collection.e,"itemName":"nested_row","indexName":"nested_position","body":field}),rows:projected.iter().map(|x|json!(x)).collect(),cost:collection.cost+2});}
 for key in selector.iter().take(32){for op in ["eq","ne","in"]{let selected=collection.rows.iter().zip(projected.iter().zip(&key.rows)).map(|(r,(values,k))|{
 let mut kept=vec![];for (original,x) in r.as_array()?.iter().zip(values){let test=match op{"eq"=>x==k,"ne"=>x!=k,"in"=>k.as_array()?.contains(x),_=>return None};if test{kept.push(original.clone());}}Some(json!(kept))}).collect::<Option<Vec<_>>>();
 let Some(rows)=selected else{continue;};let predicate=json!({"op":"compare","operator":op,"args":[field,key.e]});
 out.push(Term{e:json!({"op":"filter","value":collection.e,"itemName":"nested_row","indexName":"nested_position","body":predicate}),rows,cost:collection.cost+key.cost+3});}}
 }out
}
fn choose(g:&Term,a:&Term,b:&Term)->Option<Term>{
 if a.e==b.e||g.rows.iter().all(|v|v==&g.rows[0]){return None;}
 let rows=g.rows.iter().zip(a.rows.iter().zip(&b.rows)).map(|(g,(a,b))|Some(if g.as_bool()?{a.clone()}else{b.clone()})).collect::<Option<Vec<_>>>()?;
 Some(Term{e:json!({"op":"if","condition":g.e,"then":a.e,"else":b.e}),rows,cost:g.cost+a.cost+b.cost+1})
}
fn desired(p:&Pool,rows:&[Value])->Vec<Term>{
 let mut out=p.get(&signature(rows)).cloned().unwrap_or_default();
 if let Some(first)=rows.first().and_then(Value::as_object){if rows.iter().all(|r|r.as_object().is_some_and(|o|o.keys().eq(first.keys()))){
 let mut fields=BTreeMap::new();let mut alternates=vec![];let mut cost=1;let mut possible=true;
 for k in first.keys(){let values=rows.iter().map(|r|r[k].clone()).collect::<Vec<_>>();let candidates=desired(p,&values);let Some(t)=candidates.first()else{possible=false;break;};fields.insert(k.clone(),t.e.clone());cost+=t.cost;
 for candidate in candidates.iter().skip(1).take(2){alternates.push((k.clone(),candidate.e.clone()));}}
 if possible{out.push(Term{e:json!({"op":"record","fields":fields}),rows:rows.to_vec(),cost});for(k,e)in alternates.into_iter().take(3){let mut f=fields.clone();f.insert(k,e);out.push(Term{e:json!({"op":"record","fields":f}),rows:rows.to_vec(),cost});}}}}
 out.sort_by_key(|t|(t.cost,t.e.to_string()));out.dedup_by(|a,b|a.e==b.e);if let Some(cost)=out.first().map(|t|t.cost){out.retain(|t|t.cost==cost);}out.truncate(4);out
}
fn search(mut pool:Pool,rows:&[Value],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Term>,usize,bool),String>{
 let max=q["grant"]["maxAlgorithmObservationClasses"].as_u64().unwrap_or(1024).clamp(64,4096)as usize;
 let max_ops=q["grant"]["maxAlgorithmExpressions"].as_u64().unwrap_or(120000).clamp(1000,1000000)as usize;
 let mut visited=0;let mut exhausted=false;let mut prior=0;
 for _ in 0..5{
 let have=desired(&pool,rows);if !have.is_empty()&&!exhausted{return Ok((have,visited,false));}
 let mut terms=pool.values().filter_map(|r|r.first().cloned()).collect::<Vec<_>>();terms.sort_by_key(|t|(t.cost,t.e.to_string()));terms.truncate(160);
 for collection in terms.iter().filter(|t|t.rows.iter().all(Value::is_array)).take(12){for term in relation_terms(collection,&terms){if visited>=max_ops||pool.len()>=max{exhausted=true;break;}visited+=1;b.spend(1,rows.len()as u64)?;keep(&mut pool,term,max);}}
 for a in &terms{for op in ["length","singleton"]{b.spend(1,a.rows.len()as u64)?;visited+=1;if let Some(t)=unary(a,op){keep(&mut pool,t,max);}}}
 'pairs:for a in &terms{for z in &terms{for op in ["eq","ne","lt","le","in","add","sub","mul","concat","append","without"]{if visited>=max_ops||pool.len()>=max{exhausted=true;break 'pairs;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: algorithm expression search".into());}b.spend(1,a.rows.len()as u64)?;visited+=1;if let Some(t)=binary(a,z,op){keep(&mut pool,t,max);}}}}
 let mut guards=pool.values().filter_map(|r|r.first()).filter(|t|t.rows.iter().all(Value::is_boolean)).cloned().collect::<Vec<_>>();guards.sort_by_key(|t|(t.cost,t.e.to_string()));guards.truncate(32);
 let mut branches=pool.values().filter_map(|r|r.first()).cloned().collect::<Vec<_>>();branches.sort_by_key(|t|(t.cost,t.e.to_string()));branches.truncate(96);
 // Goal-directed branch partitioning: each side must match every observed
 // row on its own guard partition. Search only conditionals supported by
 // an actual change in output behavior, not arbitrary ternary products.
 let mut targets=vec![rows.to_vec()];if let Some(o)=rows[0].as_object(){for k in o.keys(){if rows.iter().all(|r|r.get(k).is_some()){targets.push(rows.iter().map(|r|r[k].clone()).collect());}}}
 'guards:for g in &guards{for want in &targets{let yes=branches.iter().filter(|t|g.rows.iter().zip(t.rows.iter().zip(want)).all(|(g,(x,y))|g!=&true||x==y)).take(8).collect::<Vec<_>>();let no=branches.iter().filter(|t|g.rows.iter().zip(t.rows.iter().zip(want)).all(|(g,(x,y))|g!=&false||x==y)).take(8).collect::<Vec<_>>();
 for a in &yes{for z in &no{if visited>=max_ops||pool.len()>=max{exhausted=true;break 'guards;}visited+=1;b.spend(1,rows.len()as u64)?;if let Some(t)=choose(g,a,z){keep(&mut pool,t,max);}}}}}
 if exhausted||prior==pool.len(){break;}prior=pool.len();
 }
 Ok((desired(&pool,rows),visited,exhausted))
}
#[derive(Clone)]struct Transition{prior:Value,after:Value,item:Value,index:usize,context:Value}
fn remove(x:&Value,path:&str)->Option<Value>{let mut o=x.as_object()?.clone();o.remove(path)?;Some(Value::Object(o))}
fn transition(rows:&[Example],field:&str,reverse:bool)->Option<(Vec<Example>,Vec<Transition>)>{
 let mut bases=vec![];let mut steps=vec![];
 for r in rows{let items=r.input[field].as_array()?;if items.is_empty(){bases.push(r.clone());continue;}let mut shorter=r.input.clone();let mut xs=items.clone();let item=if reverse{xs.remove(0)}else{xs.pop()?};shorter[field]=json!(xs);
 if let Some(before)=rows.iter().find(|e|e.input==shorter){steps.push(Transition{prior:before.output.clone(),after:r.output.clone(),item,index:items.len()-1,context:remove(&r.input,field)?});}}
 if bases.is_empty()||steps.len()<4||!steps.iter().any(|t|t.index>=1)||!steps.iter().any(|t|t.prior!=t.after){None}else{Some((bases,steps))}
}
fn fold(field:&str,reverse:bool,base:Value,body:Value)->Value{
 let path=format!("/{}",esc(field));let collection=if reverse{json!({"op":"fold","value":input(&path),"initial":cv(json!([])),"itemName":"reverse_element","indexName":"reverse_position","accumulatorName":"reverse_values","body":{"op":"concat","args":[{"op":"array","items":[var("reverse_element")]},var("reverse_values")]}})}else{input(&path)};
 json!({"op":"fold","value":collection,"initial":base,"itemName":"element","indexName":"position","accumulatorName":"previous","body":body})
}
fn candidate_programs_for(field:&str,reverse:bool,bases:&[Example],steps:&[Transition],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<(Value,usize)>,usize,bool),String>{
 let max=q["grant"]["maxAlgorithmObservationClasses"].as_u64().unwrap_or(1024).clamp(64,4096)as usize;
 let mut start=Pool::new();let base_outputs=bases.iter().map(|e|e.output.clone()).collect::<Vec<_>>();
 // Empty-sequence cases identify initial record components, with context
 // fields admitted only when every original empty-case observation agrees.
 let mut constants=vec![Value::Null,json!(false),json!(true),json!(0),json!(1),json!([]),json!(""),json!({})];
 let mut base_paths=vec![];paths(&base_outputs[0],"",&mut base_paths);for path in base_paths{let v=base_outputs[0].pointer(&path).unwrap();if base_outputs.iter().all(|x|x.pointer(&path)==Some(v)){constants.push(v.clone());}}
 if base_outputs.iter().all(|x|x==&base_outputs[0]){constants.push(base_outputs[0].clone());}
 constants.sort_by_key(stable);constants.dedup();for x in &constants{seed(&mut start,cv(x.clone()),vec![x.clone();bases.len()],max);}
 let context=remove(&bases[0].input,field).ok_or("E_SCOPE: context record")?;let mut cs=vec![];paths(&context,"",&mut cs);
 for p in &cs{if let Some(v)=bases.iter().map(|e|e.input.pointer(p).cloned()).collect::<Option<Vec<_>>>(){seed(&mut start,input(p),v,max);}}
 let (initial,used_start,exhausted_start)=search(start,&base_outputs,q,b,c)?;if initial.is_empty(){return Ok((vec![],used_start,exhausted_start));}
 let mut pool=Pool::new();let wanted=steps.iter().map(|t|t.after.clone()).collect::<Vec<_>>();
 for (name,values)in [("previous",steps.iter().map(|t|t.prior.clone()).collect()),("element",steps.iter().map(|t|t.item.clone()).collect()),("position",steps.iter().map(|t|json!(t.index)).collect())]{seed(&mut pool,var(name),values,max);}
 for x in constants{seed(&mut pool,cv(x.clone()),vec![x;steps.len()],max);}
 for p in &cs{if let Some(v)=steps.iter().map(|e|e.context.pointer(p).cloned()).collect::<Option<Vec<_>>>(){seed(&mut pool,input(p),v,max);}}
 let (steps,used_steps,exhausted_steps)=search(pool,&wanted,q,b,c)?;
 let mut out=vec![];for a in initial.iter().take(3){for z in steps.iter().take(4){out.push((program(fold(field,reverse,a.e.clone(),z.e.clone()),&BTreeMap::new()),a.cost+z.cost+1));}}
 Ok((out,used_start+used_steps,exhausted_start||exhausted_steps))
}
fn check(p:&Value,rows:&[Example],b:&mut Budget,c:&AtomicBool)->Result<bool,String>{for e in rows{match b.run(p,&e.input,c){Ok(r)if r["output"]==e.output=>{},Ok(_)=>return Ok(false),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(false),Err(e)=>return Err(e)}}Ok(true)}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;let rows=examples(&objective)?;let mut budget=Budget::new(q)?;budget.memory(q)?;
 if rows.len()<5{return Err("E_EVIDENCE: original independently described prefix/suffix observations needed".into());}
 let mut fields=BTreeSet::new();if let Some(o)=rows[0].input.as_object(){for(k,v)in o{if v.is_array()&&rows.iter().all(|e|e.input[k].is_array()){fields.insert(k.clone());}}}
 let mut programs=vec![];let mut explored=0;let mut search_truncated=false;let mut transition_counts=vec![];
 for field in &fields{for reverse in [false,true]{
 let Some((base,steps))=transition(&rows,field,reverse)else{continue;};transition_counts.push(json!({"field":field,"direction":if reverse{"suffix"}else{"prefix"},"originalEmptyExamples":base.len(),"originalAdjacentTransitions":steps.len()}));
 let (candidates,count,truncated)=candidate_programs_for(field,reverse,&base,&steps,q,&mut budget,c)?;explored+=count;search_truncated|=truncated;
 for(p,cost)in candidates{analysis::pure_closed(&p)?;if check(&p,&rows,&mut budget,c)?&&!programs.iter().any(|(x,_,_,_)|x==&p){programs.push((p,cost,field.clone(),reverse));}}
 }}
 programs.sort_by_key(|(p,cost,_,_)|(*cost,p.to_string()));
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;let obligations=language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?;
 let mut result=json!({"schema":"asterion.control.independent-sequence-algorithm/1","originalObjective":objective,"sourceRoot":root,"originalObligationContract":obligations,"originalPrefixAndSuffixTransitionEvidence":transition_counts,"objectiveExamples":rows.iter().map(|e|json!({"input":e.input,"output":e.output,"sourceSpan":[e.span.0,e.span.1]})).collect::<Vec<_>>(),"nativeExpressionHypothesesVisited":explored,"searchTruncated":search_truncated,"globalAlgorithmUniquenessEstablished":false,"successfulNativePrograms":programs.len(),"originalDonorAlgorithmCopied":false,"accumulatorStructureInferredFromOriginalObservedOutputRecords":true,"actualWholeObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let Some((p,cost,field,reverse))=programs.first()else{result["state"]=json!("native-algorithm-not-derived");return Ok(result);};
 let alternatives=programs.iter().filter(|(_,n,_,_)|n==cost).collect::<Vec<_>>();
 if alternatives.len()>1{let mut questions=vec![];let mut seen=BTreeSet::new();
 for row in &rows{let xs=row.input[field].as_array().unwrap();for mut change in [xs.iter().rev().cloned().collect::<Vec<_>>(),xs.iter().chain(xs).cloned().collect::<Vec<_>>()]{if change.len()>64{change.truncate(64);}let mut new=row.input.clone();new[field]=json!(change);if rows.iter().any(|r|r.input==new)||!seen.insert(new.to_string()){continue;}let mut outputs=BTreeSet::new();for (p,_,_,_)in alternatives.iter().take(4).copied(){if let Ok(r)=budget.run(p,&new,c){outputs.insert(r["output"].to_string());}}
 if outputs.len()>1{questions.push(json!({"input":new,"predictions":outputs.iter().filter_map(|s|serde_json::from_str::<Value>(s).ok()).collect::<Vec<_>>(),"independentExpectedOutputUnknown":true}));if questions.len()>=6{break;}}}if questions.len()>=6{break;}}
 result["state"]=json!("native-algorithm-architecture-ambiguous");result["nativeDiscriminatingObjectiveQuestions"]=json!(questions);result["receipt"]=budget.receipt();return Ok(result);}
 let pin=digest("control.target-source-program",p)?;result["frozenProgramDigest"]=json!(pin);result["derivedRecurrenceDirection"]=json!(if *reverse{"reverse"}else{"forward"});result["derivedSequenceInputField"]=json!(field);result["program"]=p.clone();
 let mut independent=vec![];let mut all=true;let mut novel_extent=false;let max_original_length=rows.iter().filter_map(|r|r.input[field].as_array()).map(Vec::len).max().unwrap_or(0);
 if let Some(doc)=q.get("independentEvaluationDocument"){let text=nonempty(doc,"text")?;let hash=asterion_store::persistence::hash(text.as_bytes());if doc["sha256"]!=hash||doc["sourceRoot"]==root||hash==asterion_store::persistence::hash(objective.as_bytes()){return Err("E_PROVENANCE: separately authored original evaluation required".into());}
 for r in examples(&text)?{if rows.iter().any(|e|e.input==r.input){return Err("E_PROVENANCE: independent input reused discovery example".into());}novel_extent|=r.input[field].as_array().is_some_and(|x|x.len()>max_original_length);let actual=budget.run(p,&r.input,c)?;let ok=actual["output"]==r.output;all&=ok;independent.push(json!({"input":r.input,"expected":r.output,"actual":actual["output"],"matched":ok,"sourceSpan":[r.span.0,r.span.1],"sourceSha256":hash}));}}
 result["independentFrozenObjectiveEvaluation"]=json!(independent);result["independentSequenceExtentExceedsDiscovery"]=json!(novel_extent);result["receipt"]=budget.receipt();if !all||independent.len()<2{result["state"]=json!("native-algorithm-needs-or-failed-independent-acceptance");return Ok(result);}
 let input=super::repository_system_invention::shape(&rows.iter().map(|r|r.input.clone()).collect::<Vec<_>>());let output=super::repository_system_invention::shape(&rows.iter().map(|r|r.output.clone()).collect::<Vec<_>>());
 for r in &independent{if !source_projection::matches_value_shape(&input,&r["input"])?||!source_projection::matches_value_shape(&output,&r["expected"])?{return Err("E_EVIDENCE: independent original public interface changed".into());}}
 let(files,selection,complete)=super::repository_system_invention::package_invented_algorithm(p,&input,&output,&objective,&independent)?;
 result["generatedFiles"]=json!(files);result["derivedPublicInputInterface"]=input;result["derivedPublicOutputInterface"]=output;result["targetLanguageSelection"]=selection;result["completeTargetSourcePackage"]=json!(complete);result["actualTargetPackageCompilationEstablished"]=json!(false);result["state"]=json!(if complete{"native-independent-variable-length-algorithm-package-proposed"}else{"native-algorithm-target-package-unresolved"});Ok(result)
}
