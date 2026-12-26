//! Static source-bound desktop interaction qualification plan. Derive controls,
//! actual callback closures, visible state writes, and original goal role
//! hypotheses from exact candidate source; never manufacture runtime success.
use super::*;
fn kind(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn name(v:&Value)->Option<String>{match kind(v){"Name"=>v["id"].as_str().map(str::to_owned),"Attribute"=>Some(format!("{}.{}",name(&v["value"])?,v["attr"].as_str()?)),_=>None}}
fn kw<'a>(call:&'a Value,k:&str)->Option<&'a Value>{call["keywords"].as_array()?.iter().find(|r|r["arg"]==k).map(|r|&r["value"])}
fn string(v:&Value)->Option<String>{(kind(v)=="Constant").then(||v["value"].as_str().map(str::to_owned)).flatten()}
fn walk(v:&Value,depth:usize,f:&mut impl FnMut(&Value)){if depth>128{return;}f(v);match v{Value::Object(o)=>for x in o.values(){walk(x,depth+1,f)},Value::Array(a)=>for x in a{walk(x,depth+1,f)},_=>{}}}
fn line(v:&Value)->Value{json!({"line":v["lineno"],"endLine":v["end_lineno"],"column":v["col_offset"],"endColumn":v["end_col_offset"]})}
fn declarations(ast:&Value)->BTreeMap<String,Vec<Value>>{let mut out=BTreeMap::<String,Vec<Value>>::new();walk(ast,0,&mut |v|{if matches!(kind(v),"FunctionDef"|"AsyncFunctionDef"){if let Some(n)=v["name"].as_str(){out.entry(n.into()).or_default().push(v.clone());}}});out}
fn calls(node:&Value)->Vec<Value>{let mut out=vec![];walk(&node["body"],0,&mut|v|if kind(v)=="Call"{if let Some(n)=name(&v["func"]){out.push(json!({"callee":n,"sourceLocation":line(v)}));}});out}
fn closure(entry:&str,decls:&BTreeMap<String,Vec<Value>>)->Value{
 let tail=entry.rsplit('.').next().unwrap_or(entry);let mut pending=vec![tail.to_owned()];let mut visited=BTreeSet::new();let mut result=vec![];
 while let Some(n)=pending.pop(){if visited.len()>=32||!visited.insert(n.clone()){continue;}let Some(rows)=decls.get(&n)else{continue;};if rows.len()!=1{result.push(json!({"callback":n,"sourceOwnershipAmbiguous":true}));continue;}
   let node=&rows[0];let cs=calls(node);for c in &cs{if let Some(target)=c["callee"].as_str().and_then(|s|s.rsplit('.').next()){if decls.get(target).is_some_and(|r|r.len()==1){pending.push(target.to_owned());}}}
   result.push(json!({"callback":n,"definitionLocation":line(node),"actualSourceCalls":cs}));
 }json!(result)
}
fn qualification_roles(objective:&str,obligations:&Value,label:&str,callback:&str,closure:&Value)->Vec<Value>{
 let mut source=super::super::repository_autodiscovery::words(&format!("{label} {callback}"));
 for r in closure.as_array().into_iter().flatten(){for c in r["actualSourceCalls"].as_array().into_iter().flatten(){if let Some(n)=c["callee"].as_str(){source.extend(super::super::repository_autodiscovery::words(n));}}}
 let mut out=vec![];
 for row in obligations["candidateObligations"].as_array().into_iter().flatten(){if row["negativeDirectiveSignal"]==true{continue;}let p=row["originalPredicate"].as_str().unwrap_or("");let words=super::super::repository_autodiscovery::words(p);if !source.is_disjoint(&words){out.push(json!({"originalClauseId":row["clauseId"],"exactOriginalPredicate":p,"originalArguments":row["originalArgumentRoles"],"originalSemanticRoleNotIndependentlyEstablished":true}));}}
 if out.is_empty(){for (ordinal,s)in objective.split(['.',';','\n']).enumerate(){let words=super::super::repository_autodiscovery::words(s);let direct=super::super::repository_autodiscovery::words(&format!("{label} {callback}"));if direct.intersection(&words).count()>=2{out.push(json!({"originalSentenceOrdinal":ordinal,"exactOriginalSentence":s.trim(),"originalSemanticRoleNotIndependentlyEstablished":true}));}}}
 out
}
pub(super) fn plan(files:&BTreeMap<String,String>,objective:&str,obligations:&Value,memory:u64)->Value{
 let mut controls=vec![];let mut unresolved=vec![];
 for(path,source)in files{if !path.ends_with(".py")||!source.contains("tkinter"){continue;}let ast=match super::super::python_syntax::module(source,memory/8){Ok(v)=>v,Err(e)=>{unresolved.push(json!({"path":path,"actualSourceParseDiagnostic":e}));continue;}};let decls=declarations(&ast);
   walk(&ast,0,&mut|v|{if controls.len()>=128||kind(v)!="Call"{return;}let Some(callee)=name(&v["func"])else{return;};let last=callee.rsplit('.').next().unwrap_or("");
     let (label,target,event)=if let Some(command)=kw(v,"command"){(kw(v,"text").and_then(string),name(command),"command")}
     else if matches!(last,"bind"|"protocol"|"after"){let args=v["args"].as_array().map(Vec::as_slice).unwrap_or(&[]);if args.len()<2{return;} (string(&args[0]),name(&args[1]),last)}
     else{return;};let Some(cb)=target else{unresolved.push(json!({"path":path,"sourceLocation":line(v),"unresolvedCallbackExpression":true}));return;};
     let owned=closure(&cb,&decls);let roles=qualification_roles(objective,obligations,label.as_deref().unwrap_or(""),&cb,&owned);
     controls.push(json!({"actualSourcePath":path,"actualSourceSha256":adapter::sha(source),"sourceLocation":line(v),"controlCreationOrEvent":callee,"declaredVisibleLabel":label,"eventKind":event,"actualCallback":cb,"staticOwnedCallbackClosure":owned,"candidateOriginalGoalRoles":roles,"requiresActualVisualOrAccessibilityObservation":true,"requiresActualInteractionAndStateObservation":true,"independentRuntimeOutcomeEstablished":false}));
   });
 }
 if controls.is_empty()&&unresolved.is_empty(){return Value::Null;}
 let mut covered=BTreeSet::new();for row in &controls{for role in row["candidateOriginalGoalRoles"].as_array().into_iter().flatten(){if let Some(n)=role["originalClauseId"].as_u64(){covered.insert(n);}}}
 let missing=obligations["candidateObligations"].as_array().into_iter().flatten().filter(|r|r["negativeDirectiveSignal"]!=true&&r["clauseId"].as_u64().is_some_and(|id|!covered.contains(&id))).map(|r|json!({"originalClauseId":r["clauseId"],"originalPredicate":r["originalPredicate"],"noSourceUiRoleHypothesisEstablished":true})).collect::<Vec<_>>();
 json!({"schema":"asterion.control.source-bound-ui-runtime-review-plan/1","originalObjectiveSha256":adapter::sha(objective),"actualCandidateControls":controls,"unresolvedSourceControls":unresolved,"originalObligationsWithoutControlHypothesis":missing,"sourceControlsAreNotActualRuntimeEvidence":true,"requiresIndependentActualUserFlowAcceptance":true,"graphicalLaunchAuthorized":false,"actualGraphicalInteractionEstablished":false})
}
