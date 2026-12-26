//! Learn new mutually recursive relational algorithms from independently
//! supplied complete behavioral examples. Input and output relation roles,
//! head projections, join variables and recursive dataflow are induced from
//! facts, not an owner-provided rule vocabulary or graph-specific generator.
use super::{digest,nonempty,source_projection,transfer_learning::Budget};
use super::repository_system_invention::{Example,examples};
use serde::Serialize;use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Serialize)]struct Relation{fields:Vec<(String,String)>,input:bool}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]struct Atom{relation:String,args:Vec<String>}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]struct Comparison{left:String,right:String,op:String}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]#[serde(rename_all="camelCase")]
struct Rule{head:Atom,positive:Vec<Atom>,negative:Vec<Atom>,comparisons:Vec<Comparison>,join_order:Vec<usize>,source_clause:usize}
type Schema=BTreeMap<String,Relation>;
type Facts=BTreeMap<String,BTreeSet<String>>;
fn scalar(v:&Value)->Option<&'static str>{if v.is_string(){Some("string")}else if v.as_i64().is_some(){Some("integer")}else if v.is_boolean(){Some("boolean")}else{None}}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<=40&&s.bytes().next().is_some_and(|c|c.is_ascii_alphabetic())&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn infer(rows:&[Example])->Option<Schema>{
 let mut out=Schema::new();for is_input in [true,false]{let sources=rows.iter().map(|r|if is_input{&r.input}else{&r.output}).collect::<Vec<_>>();let keys=sources[0].as_object()?.keys().cloned().collect::<Vec<_>>();
 if keys.is_empty()||sources.iter().any(|v|v.as_object().is_none_or(|x|!x.keys().eq(keys.iter()))){return None;}
 for key in keys{if !ident(&key)||out.contains_key(&key){return None;}let all=sources.iter().map(|v|v[&key].as_array()).collect::<Option<Vec<_>>>()?;let flat=all.into_iter().flatten().collect::<Vec<_>>();let first=flat.first()?.as_object()?;
 if !(1..=4).contains(&first.len())||flat.len()>4096{return None;}let mut fields=vec![];for(k,v)in first{let kind=scalar(v)?;if !ident(k)||flat.iter().any(|x|x.as_object().is_none_or(|o|o.keys().ne(first.keys()))||x.get(k).and_then(scalar)!=Some(kind)){return None;}fields.push((k.clone(),kind.into()));}out.insert(key,Relation{fields,input:is_input});}}
 if out.len()>10{return None;}Some(out)
}
fn facts(schema:&Schema,row:&Example,include_expected:bool)->Result<Facts,String>{
 let mut f=Facts::new();for(k,r)in schema{let arr=if r.input{row.input.get(k)}else if include_expected{row.output.get(k)}else{None};let mut values=BTreeSet::new();
 if arr.is_none()&&((r.input&&!row.input.is_null())||(!r.input&&include_expected)){return Err("E_TYPE: expected complete input/output relation missing".into());}if let Some(arr)=arr{for x in arr.as_array().ok_or("E_TYPE: source relation rows")?{let o=x.as_object().ok_or("E_TYPE: source relational fact record")?;if o.len()!=r.fields.len()||r.fields.iter().any(|(k,kind)|o.get(k).and_then(scalar)!=Some(kind.as_str())){return Err("E_TYPE: source relation typed shape changed".into());}if !values.insert(x.to_string())&&!r.input{return Err("E_EVIDENCE: original unordered output set contains duplicate facts".into());}}}
 f.insert(k.clone(),values);}Ok(f)
}
type Env=BTreeMap<String,Value>;
fn rows(f:&Facts,name:&str)->Result<Vec<Value>,String>{f[name].iter().map(|r|serde_json::from_str(r).map_err(|_|"E_INVARIANT: encoded relation row".into())).collect()}
fn unify(atom:&Atom,schema:&Schema,row:&Value,env:&Env)->Option<Env>{let mut out=env.clone();for(arg,(field,_))in atom.args.iter().zip(&schema[&atom.relation].fields){let value=row.get(field)?;if let Some(old)=out.get(arg){if old!=value{return None;}}else{out.insert(arg.clone(),value.clone());}}Some(out)}
fn fires(rule:&Rule,schema:&Schema,f:&Facts,b:&mut Budget,c:&AtomicBool)->Result<BTreeSet<String>,String>{
 let mut envs=vec![Env::new()];for atom in &rule.positive{let rows=rows(f,&atom.relation)?;let mut next=vec![];
 for env in &envs{for r in &rows{if c.load(Ordering::Acquire){return Err("E_CANCELLED: recursive rule discovery".into());}b.spend(1,1)?;if let Some(x)=unify(atom,schema,r,env){next.push(x);if next.len()>8192{return Err("E_RESOURCE: relational candidate join extent".into());}}}}envs=next;}
 let mut out=BTreeSet::new();for env in envs{let valid=rule.comparisons.iter().all(|x|{let a=&env[&x.left];let z=&env[&x.right];match x.op.as_str(){"eq"=>a==z,"ne"=>a!=z,"lt"=>a.as_i64()<z.as_i64(),"le"=>a.as_i64()<=z.as_i64(),_=>false}});if valid{let value=json!(schema[&rule.head.relation].fields.iter().zip(&rule.head.args).map(|((k,_),v)|(k.clone(),env[v].clone())).collect::<BTreeMap<_,_>>());out.insert(value.to_string());}}
 Ok(out)
}
fn assignments(kinds:&[String],bound:&BTreeMap<String,String>,allow_new:bool,max:usize)->Vec<(Vec<String>,BTreeMap<String,String>)>{
 let mut result=vec![(vec![],bound.clone())];for kind in kinds{let mut next=vec![];for (args,env) in result{for (v,t) in &env{if t==kind{let mut a=args.clone();a.push(v.clone());next.push((a,env.clone()));}}if allow_new{let name=format!("v{}",env.len());let mut e=env;e.insert(name.clone(),kind.clone());let mut a=args;a.push(name);next.push((a,e));}if next.len()>=max{break;}}
 next.truncate(max);result=next;}result
}
fn atoms(schema:&Schema,name:&str,bound:&BTreeMap<String,String>,allow_new:bool)->Vec<(Atom,BTreeMap<String,String>)>{let types=schema[name].fields.iter().map(|(_,t)|t.clone()).collect::<Vec<_>>();assignments(&types,bound,allow_new,80).into_iter().map(|(args,env)|(Atom{relation:name.into(),args},env)).collect()}
/// Canonicalize conjunction order and alpha-renaming so equivalent source
/// syntax does not masquerade as independent architecture ambiguity.
fn canonical_rule(r:&Rule)->Rule{
 fn rename(atom:&Atom,vars:&mut BTreeMap<String,String>)->Atom{let mut rewritten=atom.clone();for n in &mut rewritten.args{let next=format!("v{}",vars.len());*n=vars.entry(n.clone()).or_insert(next).clone();}rewritten}
 let n=r.positive.len();let orders=match n{1=>vec![vec![0]],2=>vec![vec![0,1],vec![1,0]],3=>vec![vec![0,1,2],vec![0,2,1],vec![1,0,2],vec![1,2,0],vec![2,0,1],vec![2,1,0]],_=>vec![(0..n).collect()]};
 orders.into_iter().map(|order|{let mut vars=BTreeMap::new();let head=rename(&r.head,&mut vars);let positive=order.iter().map(|i|rename(&r.positive[*i],&mut vars)).collect::<Vec<_>>();let mut comparisons=r.comparisons.iter().map(|x|{let mut left=vars[&x.left].clone();let mut right=vars[&x.right].clone();if matches!(x.op.as_str(),"eq"|"ne")&&left>right{std::mem::swap(&mut left,&mut right);}Comparison{left,right,op:x.op.clone()}}).collect::<Vec<_>>();comparisons.sort();
 Rule{head,positive,negative:vec![],comparisons,join_order:(0..n).collect(),source_clause:0}}).min().unwrap_or_else(||r.clone())
}
fn rule_options(schema:&Schema,limit:usize,b:&mut Budget,c:&AtomicBool,positive_examples:&[Facts])->Result<(Vec<Rule>,usize,bool),String>{
 let mut discovered=BTreeSet::new();let mut attempted=0;let mut truncated=false;
 let mut signatures=BTreeSet::new();
 // Generate range-restricted heads over one or two typed joined atoms.
 // All admissible relations, including other outputs and the target itself,
 // participate, enabling recursive and mutually recursive graph dataflow.
 let mut source_roles=schema.keys().collect::<Vec<_>>();source_roles.sort_by_key(|n|!schema[*n].input);
 'enumerate:for a in source_roles{for(first,env)in atoms(schema,a,&BTreeMap::new(),true){
 let mut bodies=vec![(vec![first.clone()],env.clone())];
 for z in schema.keys(){for(second,extended)in atoms(schema,z,&env,true){if second.args.iter().any(|x|env.contains_key(x))&&second!=first{bodies.push((vec![first.clone(),second],extended));}}}
 // Three-way joins are available only when the original data contains
 // explicitly distinct relation roles; avoid unbounded self-product search.
 let pairs=bodies.iter().filter(|(as_,_)|as_.len()==2&&as_[0].relation!=as_[1].relation).take(16).cloned().collect::<Vec<_>>();
 for (body,e) in pairs{for z in schema.keys().filter(|n|!body.iter().any(|a|&a.relation==*n)){for(third,extended)in atoms(schema,z,&e,true).into_iter().take(12){if third.args.iter().any(|x|e.contains_key(x)){let mut new=body.clone();new.push(third);bodies.push((new,extended));}}}}
 for (body,env) in bodies{for(target,_)in schema.iter().filter(|(_,r)|!r.input){for(head,_)in atoms(schema,target,&env,false){if body.contains(&head){continue;}
 let mut comparison_sets=vec![vec![]];for (i,(a,kind))in env.iter().enumerate(){for(z,z_kind)in env.iter().skip(i+1){if z_kind==kind{comparison_sets.push(vec![Comparison{left:a.clone(),right:z.clone(),op:"ne".into()}]);if kind=="integer"{comparison_sets.push(vec![Comparison{left:a.clone(),right:z.clone(),op:"lt".into()}]);comparison_sets.push(vec![Comparison{left:z.clone(),right:a.clone(),op:"lt".into()}]);}}}}comparison_sets.truncate(20);
 for comparisons in comparison_sets{if attempted>=limit{truncated=true;break 'enumerate;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: inductive relational rules".into());}attempted+=1;
 let r=canonical_rule(&Rule{head:head.clone(),positive:body.clone(),negative:vec![],comparisons,join_order:(0..body.len()).collect(),source_clause:0});
 if !signatures.insert(r.clone()){continue;}
 let mut any=false;let mut safe=true;for facts in positive_examples{let values=fires(&r,schema,facts,b,c)?;any|=!values.is_empty();if !values.is_subset(&facts[target]){safe=false;break;}}
 if any&&safe{discovered.insert(r);}
 }}}}
 }}
 let mut out=discovered.into_iter().collect::<Vec<_>>();out.sort_by_key(|r|(r.positive.len()+r.comparisons.len(),!r.positive.iter().all(|a|schema[&a.relation].input),r.clone()));Ok((out,attempted,truncated))
}
fn close(schema:&Schema,initial:&Facts,rules:&[&Rule],expected:Option<&Facts>,b:&mut Budget,c:&AtomicBool)->Result<(Facts,usize,bool),String>{
 let mut current=initial.clone();let mut rounds=0;let mut changed=true;
 while changed{rounds+=1;changed=false;for r in rules{let new=fires(r,schema,&current,b,c)?;let old=current.get_mut(&r.head.relation).unwrap();let count=old.len();old.extend(new);changed|=old.len()!=count;
 if old.len()>8192{return Err("E_RESOURCE: inferred state relation extent".into());}if expected.is_some_and(|f|!old.is_subset(&f[&r.head.relation])){return Ok((current,rounds,false));}}
 if rounds>=256&&changed{return Ok((current,rounds,false));}}
 Ok((current,rounds,true))
}
fn deficit(schema:&Schema,now:&Facts,want:&Facts)->usize{schema.iter().filter(|(_,r)|!r.input).map(|(k,_)|want[k].difference(&now[k]).count()).sum()}
fn exact_score(schema:&Schema,initial:&[Facts],wanted:&[Facts],rules:&[&Rule],b:&mut Budget,c:&AtomicBool)->Result<Option<(usize,usize)>,String>{let mut missing=0;let mut rounds=0;for(x,y)in initial.iter().zip(wanted){let (f,r,ok)=close(schema,x,rules,Some(y),b,c)?;if !ok{return Ok(None);}missing+=deficit(schema,&f,y);rounds=rounds.max(r);}Ok(Some((missing,rounds)))}
fn synthesize(schema:&Schema,initial:&[Facts],wanted:&[Facts],rules:&[Rule],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Vec<usize>>,usize,bool),String>{
 let limit=q["grant"]["maxRuleSetComparisons"].as_u64().unwrap_or(4096).clamp(128,30000)as usize;let width=q["grant"]["maxRuleSearchFrontier"].as_u64().unwrap_or(32).clamp(4,128)as usize;let depth=q["grant"]["maxInventedRules"].as_u64().unwrap_or(4).clamp(1,8)as usize;
 let mut frontier=vec![vec![]];let mut evaluated=0;let mut truncated=false;
 for _ in 0..depth{let mut next=vec![];let mut wins=vec![];let mut seen=BTreeSet::new();
 'frontier:for prior in &frontier{for index in 0..rules.len(){if evaluated>=limit{truncated=true;break 'frontier;}if prior.contains(&index){continue;}let mut choice=prior.clone();choice.push(index);choice.sort_unstable();if !seen.insert(choice.clone()){continue;}let rs=choice.iter().map(|i|&rules[*i]).collect::<Vec<_>>();evaluated+=1;
 if let Some((score,rounds))=exact_score(schema,initial,wanted,&rs,b,c)?{if score==0{wins.push(choice);}else{let cost=rs.iter().map(|r|r.positive.len()+r.comparisons.len()).sum::<usize>();next.push((score,cost,rounds,choice));}}}}
 if !wins.is_empty(){wins.sort_by_key(|choice|choice.iter().map(|i|rules[*i].positive.len()+rules[*i].comparisons.len()).sum::<usize>());let cost=wins[0].iter().map(|i|rules[*i].positive.len()+rules[*i].comparisons.len()).sum::<usize>();wins.retain(|ch|ch.iter().map(|i|rules[*i].positive.len()+rules[*i].comparisons.len()).sum::<usize>()==cost);return Ok((wins,evaluated,truncated));}
 if evaluated>=limit||next.is_empty(){break;}next.sort_by(|a,b|(a.0,a.1,a.2,&a.3).cmp(&(b.0,b.1,b.2,&b.3)));if next.len()>width{truncated=true;}next.truncate(width);frontier=next.into_iter().map(|r|r.3).collect();}
 Ok((vec![],evaluated,truncated))
}
fn semantic(schema:&Schema,rules:&[&Rule])->Value{json!({"relations":schema,"rules":rules,"strata":schema.keys().map(|k|(k,0)).collect::<BTreeMap<_,_>>(),"returns":schema.iter().filter(|(_,r)|!r.input).map(|(k,_)|k).collect::<Vec<_>>()})}
fn canonical_output(schema:&Schema,result:&Value)->Result<Facts,String>{let x=Example{input:Value::Null,output:result.clone(),span:(0,0)};let all=facts(schema,&x,true)?;if result.as_object().is_none_or(|o|o.len()!=schema.values().filter(|r|!r.input).count()||o.keys().any(|k|schema.get(k).is_none_or(|r|r.input))){return Err("E_EVIDENCE: output relation portfolio changed".into());}Ok(all)}
fn output_only(schema:&Schema,f:&Facts)->Facts{f.iter().filter(|(k,_)|!schema[*k].input).map(|(k,v)|(k.clone(),v.clone())).collect()}
fn counterfactual_inputs(schema:&Schema,rows:&[Example])->Vec<Value>{
 let mut out=vec![];let mut seen=BTreeSet::new();
 for row in rows{for (k,r)in schema.iter().filter(|(_,r)|r.input){let Some(xs)=row.input[k].as_array()else{continue;};if xs.is_empty(){continue;}
 let mut changes=vec![];for i in 0..xs.len().min(3){let mut y=xs.clone();y.remove(i);changes.push(y);}
 if xs.len()>=2{for (field,_)in &r.fields{let mut y=xs.clone();let mut new=xs[0].clone();new[field]=xs[1][field].clone();y.push(new);changes.push(y);}}
 for changed in changes{let mut input=row.input.clone();input[k]=json!(changed);if !rows.iter().any(|e|e.input==input)&&seen.insert(input.to_string()){out.push(input);if out.len()>=32{return out;}}}
 }}out
}
fn ambiguity_questions(schema:&Schema,rows:&[Example],rules:&[Rule],wins:&[Vec<usize>],b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut questions=vec![];for input in counterfactual_inputs(schema,rows){let test=Example{input:input.clone(),output:Value::Null,span:(0,0)};let initial=facts(schema,&test,false)?;let mut predictions=BTreeSet::new();
 for win in wins.iter().take(6){let selected=win.iter().map(|i|&rules[*i]).collect::<Vec<_>>();let (result,_,ok)=close(schema,&initial,&selected,None,b,c)?;if ok{predictions.insert(json!(output_only(schema,&result)).to_string());}}
 if predictions.len()>1{questions.push(json!({"input":input,"distinctPredictedRelationSets":predictions.iter().filter_map(|s|serde_json::from_str::<Value>(s).ok()).collect::<Vec<_>>(),"actualExpectedOutputUnknown":true,"independentOriginalBehaviorRequired":true}));if questions.len()>=6{break;}}
 }Ok(questions)
}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;let rows=examples(&objective)?;let mut b=Budget::new(q)?;b.memory(q)?;
 if !(3..=32).contains(&rows.len()){return Err("E_EVIDENCE: three or more independently described complete relation observations required".into());}
 let prose=objective.split('{').next().unwrap_or(&objective).to_ascii_lowercase();if !["unordered","order does not matter","irrespective of order","set of"].iter().any(|s|prose.contains(s)){return Err("E_SCOPE: original unordered set semantics required; ordered output is not silently discarded".into());}
 let Some(schema)=infer(&rows)else{return Err("E_SCOPE: original typed relation interface unresolved".into());};
 let initial=rows.iter().map(|r|facts(&schema,r,false)).collect::<Result<Vec<_>,_>>()?;let expected=rows.iter().map(|r|facts(&schema,r,true)).collect::<Result<Vec<_>,_>>()?;
 let cap=q["grant"]["maxInducedRuleHypotheses"].as_u64().unwrap_or(4000).clamp(128,24000)as usize;let (rules,attempted,rule_truncated)=rule_options(&schema,cap,&mut b,c,&expected)?;
 let (wins,evals,search_truncated)=synthesize(&schema,&initial,&expected,&rules,q,&mut b,c)?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;let obligations=language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?;
 let mut result=json!({"schema":"asterion.control.independent-relational-algorithm/1","originalObjective":objective,"sourceRoot":root,"originalObligationContract":obligations,"objectiveExamples":rows.iter().map(|e|json!({"input":e.input,"output":e.output,"sourceSpan":[e.span.0,e.span.1]})).collect::<Vec<_>>(),"inferredRelationDataStructures":schema,"actualRuleHypothesesExamined":attempted,"safeSupportedCandidateRules":rules.len(),"actualRuleSetComparisons":evals,"candidateRuleSearchTruncated":rule_truncated||search_truncated,"globalAlgorithmUniquenessEstablished":false,"actualWholeObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if wins.len()!=1{result["state"]=json!(if wins.is_empty(){"native-recursive-program-not-derived"}else{"native-recursive-architecture-ambiguous"});result["supportedRuleSetCount"]=json!(wins.len());if wins.len()>1{result["nativeDiscriminatingObjectiveQuestions"]=json!(ambiguity_questions(&schema,&rows,&rules,&wins,&mut b,c)?);}result["alternativeRuleSets"]=json!(wins.iter().take(6).map(|w|w.iter().map(|i|&rules[*i]).collect::<Vec<_>>()).collect::<Vec<_>>());result["receipt"]=b.receipt();return Ok(result);}
 let selected=wins[0].iter().map(|i|&rules[*i]).collect::<Vec<_>>();let s=semantic(&schema,&selected);let p=super::relational_fixed_point_invention::compile_inferred_rules(&s)?;let pin=digest("control.target-source-program",&p)?;
 let mut max_rounds=0;for (i,row)in rows.iter().enumerate(){let actual=b.run(&p,&row.input,c)?;if output_only(&schema,&canonical_output(&schema,&actual["output"])? )!=output_only(&schema,&expected[i]){return Err("E_INTEGRITY: native recursive lowering disagrees with original observed behavior".into());}
 let(_,rounds,ok)=close(&schema,&initial[i],&selected,Some(&expected[i]),&mut b,c)?;if !ok{return Err("E_INTEGRITY: native recursive saturation disagrees with observed data".into());}max_rounds=max_rounds.max(rounds);}
 result["nativeInducedRules"]=json!(selected);result["frozenProgramDigest"]=json!(pin);result["program"]=p.clone();result["maximumObservedSaturationRounds"]=json!(max_rounds);
 let mut independent=vec![];let mut all=true;let mut deeper=false;
 if let Some(doc)=q.get("independentEvaluationDocument"){let text=nonempty(doc,"text")?;let sha=asterion_store::persistence::hash(text.as_bytes());if doc["sha256"]!=sha||doc["sourceRoot"]==root||sha==asterion_store::persistence::hash(objective.as_bytes()){return Err("E_PROVENANCE: separately authored original acceptance required".into());}
 for row in examples(&text)?{if rows.iter().any(|e|e.input==row.input){return Err("E_PROVENANCE: held input reused discovery facts".into());}let initial=facts(&schema,&row,false)?;let want=facts(&schema,&row,true)?;let actual=b.run(&p,&row.input,c)?;let matches=output_only(&schema,&canonical_output(&schema,&actual["output"])?)==output_only(&schema,&want);let(_,rounds,ok)=close(&schema,&initial,&selected,None,&mut b,c)?;deeper|=rounds>max_rounds;all&=matches&&ok;independent.push(json!({"input":row.input,"expected":row.output,"actual":actual["output"],"matched":matches&&ok,"comparison":"unordered-relation-sets","sourceSpan":[row.span.0,row.span.1],"sourceSha256":sha,"actualReferenceSaturationRounds":rounds}));}}
 result["independentFrozenObjectiveEvaluation"]=json!(independent);result["independentRecursionDepthExceedsDiscovery"]=json!(deeper);result["receipt"]=b.receipt();
 if !all||independent.len()<2{result["state"]=json!("native-recursive-algorithm-needs-or-failed-independent-acceptance");return Ok(result);}
 let input=super::repository_system_invention::shape(&rows.iter().map(|r|r.input.clone()).collect::<Vec<_>>());let output=super::repository_system_invention::shape(&rows.iter().map(|r|r.output.clone()).collect::<Vec<_>>());
 for row in &independent{if !source_projection::matches_value_shape(&input,&row["input"])?||!source_projection::matches_value_shape(&output,&row["expected"])?{return Err("E_EVIDENCE: held public relation shape changed".into());}}
 let(files,selection,complete)=super::repository_system_invention::package_invented_algorithm(&p,&input,&output,&objective,&independent)?;
 result["generatedFiles"]=json!(files);result["derivedPublicInputInterface"]=input;result["derivedPublicOutputInterface"]=output;result["targetLanguageSelection"]=selection;result["completeTargetSourcePackage"]=json!(complete);result["actualTargetPackageCompilationEstablished"]=json!(false);result["outputOrderSemantics"]=json!("original explicitly unordered typed relation sets");result["state"]=json!(if complete{"native-independent-recursive-algorithm-package-proposed"}else{"native-recursive-target-package-unresolved"});Ok(result)
}
