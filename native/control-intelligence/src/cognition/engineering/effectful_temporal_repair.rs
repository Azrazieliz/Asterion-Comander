//! Structural fallback for an ordinary temporal consistency failure in a
//! source workflow whose effectful/untyped procedures cannot enter the pure
//! typed VM. Construct a candidate by reusing actual original invariant
//! observations and guards at the last verification boundary. No execution
//! or inference of undocumented external APIs; independent acceptance needed.
use super::*;
fn kind(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn named(v:&Value)->Option<&str>{if kind(v)=="Name"{v["id"].as_str()}else{None}}
fn stems(s:&str)->BTreeSet<String>{words(s).into_iter().map(|w|{for suffix in ["ation","ations","ing","ed","es","s","e"]{if let Some(root)=w.strip_suffix(suffix){if root.len()>=4{return root.trim_end_matches('e').to_owned();}}}w}).collect()}
fn walk(v:&Value,depth:usize,f:&mut impl FnMut(&Value)){if depth>128{return;}f(v);match v{Value::Object(o)=>for x in o.values(){walk(x,depth+1,f)},Value::Array(a)=>for x in a{walk(x,depth+1,f)},_=>{}}}
fn line(v:&Value,key:&str)->Option<usize>{v[key].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|n|*n>0)}
fn names(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();walk(v,0,&mut|v|if let Some(n)=named(v){out.insert(n.to_owned());});out}
fn contains(v:&Value,k:&str)->bool{let mut found=false;walk(v,0,&mut|n|if kind(n)==k{found=true;});found}
fn direct_call(v:&Value)->Option<&str>{if kind(v)=="Expr"&&kind(&v["value"])=="Call"{named(&v["value"]["func"])}else{None}}

fn captured_collection(function:&Value,collection:&str,arity:usize,index:usize,observation:&str,before:usize)->bool{
 let mut captured=false;walk(function,0,&mut|n|{
   if kind(n)!="Call"||kind(&n["func"])!="Attribute"||n["func"]["attr"]!="append"||named(&n["func"]["value"])!=Some(collection){return;}
   let Some(args)=n["args"].as_array().filter(|v|v.len()==1)else{return;};if kind(&args[0])!="Tuple"{return;}
   let Some(items)=args[0]["elts"].as_array().filter(|v|v.len()==arity)else{return;};
   // The invariant witness is an actual captured observation call, not a
   // guessed constant or a hard-coded source field name.
   if kind(&items[index])=="Call"&&named(&items[index]["func"])==Some(observation)&&line(n,"lineno").is_some_and(|at|at<before){captured=true;}
 });captured
}
fn explicit_certification(function:&Value,goal:&BTreeSet<String>)->bool{
 let mut found=false;walk(function,0,&mut|n|if kind(n)=="Return"{walk(&n["value"],0,&mut|x|{
   if kind(x)=="keyword"&&x["value"]["value"]==true&&x["arg"].as_str().is_some_and(|k|!stems(k).is_disjoint(goal)){found=true;}
 })});found
}
#[derive(Clone)]struct Candidate{first:usize,guard_end:usize,insert_after:usize,loop_name:String,guard_witness:String,source_function:String,preflight:Option<Value>,score:usize}
fn find_in_block(rows:&[Value],function:&Value,fun_name:&str,goal:&BTreeSet<String>,defs:&BTreeSet<String>,guards:&BTreeSet<String>,score:usize,out:&mut Vec<Candidate>,d:usize){
 if d>32{return;}
 for(i,node)in rows.iter().enumerate(){
   if kind(node)=="For"{
    let Some(collection)=named(&node["iter"])else{continue;};
    if kind(&node["target"])!="Tuple"{continue;}let Some(targets)=node["target"]["elts"].as_array()else{continue;};
    let Some(target_names)=targets.iter().map(|x|named(x).map(str::to_owned)).collect::<Option<Vec<_>>>()else{continue;};
    let Some(body)=node["body"].as_array()else{continue;};
    // Search only the dominating entry guard before any state assignment or
    // effectful body. Duplicate exact original validation prelude, not work.
    let mut matched=None;
    for guard in body{
      if direct_call(guard).is_some_and(|name|defs.contains(name)){continue;}
      if kind(guard)!="If"||!guard["orelse"].as_array().is_some_and(Vec::is_empty)||!guard["body"].as_array().is_some_and(|v|v.len()==1&&kind(&v[0])=="Raise"){break;}
      let test=&guard["test"];let Some(ops)=test["ops"].as_array().filter(|a|a.len()==1)else{break;};
      let Some(comparators)=test["comparators"].as_array().filter(|a|a.len()==1)else{break;};
      if kind(test)!="Compare"||kind(&ops[0])!="NotEq"||kind(&test["left"])!="Call"{break;}
      let Some(saved)=named(&comparators[0])else{break;};let Some(index)=target_names.iter().position(|v|v==saved)else{break;};
      let Some(observation)=named(&test["left"]["func"]).filter(|n|defs.contains(*n))else{break;};let Some(before)=line(node,"lineno")else{break;};if !captured_collection(function,collection,target_names.len(),index,observation,before){break;}
      let observed=names(&test["left"]);if !target_names.iter().any(|name|name!=saved&&observed.contains(name)){break;}
      let Some(end)=line(guard,"end_lineno")else{break;};matched=Some((saved.to_owned(),end));break;
    }
    let Some((saved,guard_end))=matched else{continue;};
    // Later sibling verification phase may provide effects (callbacks, I/O,
    // validation); preserve every original phase. Recheck after the last
    // contiguous verifying loop, before the next original final guard.
    let later=rows.iter().skip(i+1).take_while(|n|kind(n)=="For").collect::<Vec<_>>();
    let Some(last)=later.last().copied()else{continue;};
    if !later.iter().all(|n|contains(n,"Raise"))||rows.get(i+1+later.len()).is_none_or(|n|kind(n)!="If"){continue;}
    let Some(first)=line(node,"lineno")else{continue;};let Some(insert_after)=line(last,"end_lineno")else{continue;};
    if first>=guard_end||guard_end>=insert_after{continue;}
    // An already-existing final pass over the same witness collection must
    // not be duplicated merely because a later verification loop exists.
    if later.iter().any(|n|named(&n["iter"])==Some(collection)){continue;}
    let preflight=last["body"].as_array().and_then(|r|r.first()).filter(|n|direct_call(n).is_some_and(|call|guards.contains(call))).filter(|n|names(n).is_disjoint(&names(&last["target"]))).cloned();
    // Require explicit certification source in a function whose name has
    // original objective role support; do not select merely by source code.
    out.push(Candidate{first,guard_end,insert_after,loop_name:collection.into(),guard_witness:saved,source_function:fun_name.into(),preflight,score});
   }
   for key in ["body","orelse","finalbody"]{if let Some(body)=node[key].as_array(){find_in_block(body,function,fun_name,goal,defs,guards,score,out,d+1);}}
 }
}
fn source_range(lines:&[&str],a:usize,z:usize)->Option<String>{if a==0||z<a||z>lines.len(){return None;}Some(lines[a-1..z].concat())}
pub(super) fn propose(q:&Value,evidence:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let objective=q["probeObjective"].as_str().unwrap_or("");let goal=stems(objective);let direct=words(objective);
 let temporal=direct.iter().any(|w|matches!(w.as_str(),"earlier"|"later"|"during"|"while"|"through"|"before"|"after"))&&direct.iter().any(|w|matches!(w.as_str(),"final"|"completion"|"verified"|"success"|"successful"));
 let consistency=direct.iter().any(|w|matches!(w.as_str(),"changed"|"edited"|"intact"|"unchanged"|"consistent"|"stale"|"integrity"));
 if !temporal||!consistency{return Ok(None);}
 let snapshot=&q["snapshot"];let Some(files)=snapshot["files"].as_array()else{return Ok(None);};let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let mut candidates=vec![];let mut diagnostics=vec![];
 for row in files{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original temporal source repair".into());}
   let path=row["path"].as_str().unwrap_or("");let source=row["source"].as_str().unwrap_or("");if !path.ends_with(".py")||source.len()>512*1024{continue;}
   if row["sha256"].as_str().is_some_and(|v|v!=asterion_store::persistence::hash(source.as_bytes())){return Err("E_INTEGRITY: original temporal source bytes changed".into());}
   let ast=match super::super::python_syntax::module(source,memory/8){Ok(v)=>v,Err(e)=>{diagnostics.push(json!({"path":path,"actualSourceParseDiagnostic":e}));continue;}};
   let mut defs=BTreeSet::new();let mut guards=BTreeSet::new();walk(&ast,0,&mut|n|if kind(n)=="FunctionDef"{if let Some(name)=n["name"].as_str(){defs.insert(name.to_owned());if contains(&n["body"],"Raise"){guards.insert(name.to_owned());}}});
   for fun in ast["body"].as_array().into_iter().flatten().filter(|n|kind(n)=="FunctionDef"){
    let fun_name=fun["name"].as_str().unwrap_or("");if stems(fun_name).is_disjoint(&goal)||!explicit_certification(fun,&goal){continue;}
    let score=stems(fun_name).intersection(&goal).count()*100+usize::from(direct.contains(fun_name))*50;
    let mut options=vec![];find_in_block(fun["body"].as_array().map(Vec::as_slice).unwrap_or(&[]),fun,fun_name,&goal,&defs,&guards,score,&mut options,0);
    for option in options{candidates.push((path.to_owned(),source.to_owned(),option));}
   }
 }
 candidates.sort_by_key(|(p,_,v)|(std::cmp::Reverse(v.score),p.clone(),v.first,v.insert_after));
 let Some((path,source,best))=candidates.first()else{return Ok(None);};
 if candidates.get(1).is_some_and(|(_,_,z)|z.score==best.score){return Ok(Some(json!({"schema":"asterion.control.source-autodiscovered-repair/1","state":"source-entry-discovery-unresolved","originalObjective":objective,"reason":"Competing original effectful invariant revalidation boundaries require independent selection","candidateBoundaries":candidates.iter().map(|(p,_,v)|json!({"actualSourcePath":p,"actualFunction":v.source_function,"originalGuardLoopLine":v.first,"laterVerificationEndLine":v.insert_after,"score":v.score})).collect::<Vec<_>>(),"entryDiscovery":evidence,"complete":true,"objectiveComplete":false,"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})));}
 let lines=source.split_inclusive('\n').collect::<Vec<_>>();let Some(original)=source_range(&lines,best.first,best.guard_end)else{return Ok(None);};
 let mut inserted=original.clone();
 if let Some(check)=&best.preflight{let a=line(check,"lineno").ok_or("E_INTEGRITY: original preflight location")?;let z=line(check,"end_lineno").ok_or("E_INTEGRITY: original preflight end")?;
   if let Some(text)=source_range(&lines,a,z){let header=lines[best.first-1];if let Some((_,body))=inserted.split_once('\n'){inserted=format!("{header}{text}{body}");}}
 }
 let at=lines[..best.insert_after].iter().map(|l|l.len()).sum::<usize>();
 let after=format!("{}{}{}",&source[..at],inserted,&source[at..]);
 super::super::python_syntax::module(&after,memory/8)?;
 let mut next=snapshot.clone();let row=next["files"].as_array_mut().ok_or("E_INTEGRITY: original source files")?.iter_mut().find(|r|r["path"]==*path).ok_or("E_INTEGRITY: original source path missing")?;
 let before_hash=asterion_store::persistence::hash(source.as_bytes());let after_hash=asterion_store::persistence::hash(after.as_bytes());row["source"]=json!(after);row["sha256"]=json!(after_hash);
 let proof=json!({"actualFunction":best.source_function,"actualCapturedObservationCollection":best.loop_name,"actualCapturedInvariant":best.guard_witness,"originalEntryGuardLines":[best.first,best.guard_end],"actualLaterVerificationEndLine":best.insert_after,"originalGuardBytesCopiedUnchanged":original,"insertedGuardSource":inserted,"actualSourceInsertByte":at,"existingPreflightGuardReused":best.preflight.is_some(),"actualWholeRuntimeConsistencyEstablished":false,"sourceParseEstablished":true,"independentOriginalTemporalBehaviorStillRequired":true});
 let source_root=q["sourceRoot"].as_str().map(str::to_owned).unwrap_or_else(||format!("repository:{}@{}",snapshot["repositoryId"].as_str().unwrap_or("original"),snapshot["revision"].as_str().unwrap_or("exact-source")));let pin=digest("control.original-effectful-temporal-source-repair",&json!({"originalObjective":objective,"originalSourceSha256":before_hash,"candidateSourceSha256":after_hash,"proof":proof}))?;
 Ok(Some(json!({"schema":"asterion.control.source-autodiscovered-repair/1","state":"objective-derived-isolated-repair-proposed","sourceRoot":source_root,"originalObjective":objective,"candidate":{"sourcePath":path,"actualOriginalFunction":best.source_function,"sourceRepairProof":proof},"candidateSnapshot":next,"targetLanguage":"python","frozenCandidateDigest":pin,"actualSourceTransaction":{"sourceEdits":[{"path":path,"beforeSource":source,"beforeSha256":before_hash,"afterSource":after,"afterSha256":after_hash}]},"entryDiscovery":evidence,"unresolvedOriginalSourceDiagnostics":diagnostics,"actualHostCompilationEstablished":false,"actualIndependentOriginalBehaviorEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"complete":true,"objectiveComplete":false,"originalSnapshotModified":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
