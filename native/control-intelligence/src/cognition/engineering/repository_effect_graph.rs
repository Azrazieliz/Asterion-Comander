//! Exact source-derived control flow, lexical dataflow and possible effect
//! graph for original Python and Rust orchestration. This representation is
//! independent of the pure native value VM. Static call/effect hypotheses do
//! not establish runtime binding, defect proof, or execution authority.
use super::*;
#[path="repository_rust_effect_graph.rs"]mod rust_graph;
#[path="repository_source_admission_analysis.rs"]mod source_admission;
const MAX_FUNCTIONS:usize=96;
const MAX_NODES:usize=4096;
fn k(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn lex(v:&Value)->Option<String>{match k(v){"Name"=>v["id"].as_str().map(str::to_owned),"Attribute"=>Some(format!("{}.{}",lex(&v["value"])?,v["attr"].as_str()?)),"Subscript"=>Some(format!("{}[{}]",lex(&v["value"])?,v["slice"]["value"].as_str().map(str::to_owned).or_else(||lex(&v["slice"])).unwrap_or_else(||"*".into()))),_=>None}}
fn span(v:&Value,lines:&[usize],size:usize)->Option<(usize,usize)>{
 let a=lines.get(v["lineno"].as_u64()?.checked_sub(1)? as usize)?.checked_add(v["col_offset"].as_u64()? as usize)?;
 let z=lines.get(v["end_lineno"].as_u64()?.checked_sub(1)? as usize)?.checked_add(v["end_col_offset"].as_u64()? as usize)?;
 (a<=z&&z<=size).then_some((a,z))
}
fn walk(v:&Value,d:usize,f:&mut impl FnMut(&Value)){if d>128{return;}f(v);match v{Value::Array(a)=>for x in a{walk(x,d+1,f)},Value::Object(o)=>for x in o.values(){walk(x,d+1,f)},_=>{}}}
fn body<'a>(v:&'a Value,name:&str)->&'a[Value]{v[name].as_array().map(Vec::as_slice).unwrap_or(&[])}
fn stems(s:&str)->BTreeSet<String>{words(s).into_iter().map(|w|{for suffix in ["ation","ations","ing","ed","es","s","e"]{if let Some(root)=w.strip_suffix(suffix){if root.len()>=4{return root.trim_end_matches('e').into();}}}w}).collect()}
#[derive(Clone)]struct Function<'a>{
 id:String,path:String,module:String,lexical_parent:String,name:String,node:&'a Value,sha:String,source_span:(usize,usize),score:usize,
}
#[derive(Clone)]struct Unit{path:String,module:String,source:String,sha:String,lines:Vec<usize>,ast:Value,imports:BTreeMap<String,String>}
fn imports(ast:&Value)->BTreeMap<String,String>{let mut out=BTreeMap::new();for n in body(ast,"body"){match k(n){
 "Import"=>for alias in body(n,"names"){if let Some(name)=alias["name"].as_str(){let alias_name=alias["asname"].as_str().unwrap_or_else(||name.split('.').next().unwrap_or(name));out.insert(alias_name.into(),name.into());}},
 "ImportFrom"=>{if n["level"].as_u64().unwrap_or(0)!=0{continue;}if let Some(module)=n["module"].as_str(){for alias in body(n,"names"){if let Some(name)=alias["name"].as_str().filter(|n|*n!="*"){out.insert(alias["asname"].as_str().unwrap_or(name).into(),format!("{module}.{name}"));}}}},_=>{}}}out}
fn functions<'a>(unit:&'a Unit,nodes:&'a[Value],scope:&str,out:&mut Vec<Function<'a>>,goal:&BTreeSet<String>,d:usize){
 if d>32{return;}
 for n in nodes{
   if matches!(k(n),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){let Some(name)=n["name"].as_str()else{continue;};let own=if scope.is_empty(){name.to_owned()}else{format!("{scope}.{name}")};
     if k(n)!="ClassDef"{if let Some(source_span)=span(n,&unit.lines,unit.source.len()){let id=format!("{}::{}@{}",unit.path,own,source_span.0);let score=stems(name).intersection(goal).count()*100+stems(&own).intersection(goal).count()*20+stems(&unit.path).intersection(goal).count()*10;
       out.push(Function{id,path:unit.path.clone(),module:unit.module.clone(),lexical_parent:scope.into(),name:name.into(),node:n,sha:unit.sha.clone(),source_span,score});}}
     functions(unit,body(n,"body"),&own,out,goal,d+1);
   }else{for key in ["body","orelse","finalbody"]{functions(unit,body(n,key),scope,out,goal,d+1);}for h in body(n,"handlers"){functions(unit,body(h,"body"),scope,out,goal,d+1);}}
 }
}
#[derive(Clone,Default)]struct Access{reads:BTreeSet<String>,writes:BTreeSet<String>,mutates:BTreeSet<String>,calls:Vec<Value>,effects:BTreeSet<String>}
fn expression(v:&Value,access:&mut Access,d:usize){
 if d>128{return;}
 match k(v){
 "Name"|"Attribute"|"Subscript"=>{if let Some(name)=lex(v){let ctx=k(&v["ctx"]);if matches!(ctx,"Store"|"Del"){access.writes.insert(name.clone());if k(v)!="Name"{access.effects.insert("possible-shared-object-state-write".into());}}else{access.reads.insert(name.clone());}}},
 "Call"=>{let callee=lex(&v["func"]);let tail=callee.as_deref().and_then(|n|n.rsplit('.').next()).unwrap_or("");
   let category=match tail{
    "open"|"read"|"read_bytes"|"read_text"|"stat"|"lstat"|"fstat"|"scandir"|"listdir"|"exists"|"get"|"fetchone"|"fetchall"=>"possible-resource-observation",
    "write"|"write_bytes"|"write_text"|"flush"|"fsync"|"rename"|"replace"|"unlink"|"mkdir"|"rmdir"|"commit"|"rollback"|"execute"|"executemany"=>"possible-resource-state-change",
    "append"|"extend"|"insert"|"update"|"clear"|"remove"|"pop"|"add"|"discard"|"setdefault"|"sort"=>"possible-object-mutation",
    "start"|"join"|"submit"|"create_task"|"wait"|"sleep"=>"possible-concurrent-or-time-boundary",
    "len"|"enumerate"|"range"|"zip"|"sorted"|"str"|"int"|"bool"|"dict"|"tuple"|"list"|"set"|"sum"|"min"|"max"|"isinstance"|"all"|"any" if callee.as_deref()==Some(tail)=>"builtin-value-operation-hypothesis",
    _=>"unresolved-call-effect-boundary"
   };
   if matches!(category,"possible-object-mutation"|"possible-resource-state-change")&&k(&v["func"])=="Attribute"{if let Some(receiver)=lex(&v["func"]["value"]){access.mutates.insert(receiver);}}
   access.effects.insert(category.into());access.calls.push(json!({"callee":callee,"sourceLocation":{"line":v["lineno"],"column":v["col_offset"]},"possibleEffectClass":category,"actualEffectEstablished":false}));
 },
 "Await"|"Yield"|"YieldFrom"=>{access.effects.insert("suspension-boundary".into());},
 "NamedExpr"=>{access.effects.insert("expression-assignment".into());},
 _=>{}
 }
 match v{Value::Array(a)=>for x in a{expression(x,access,d+1)},Value::Object(o)=>for(key,x)in o{if !matches!(key.as_str(),"body"|"orelse"|"handlers"|"finalbody"|"ctx"|"decorator_list"){expression(x,access,d+1)}},_=>{}}
}
fn statement_access(n:&Value)->Access{let mut a=Access::default();if matches!(k(n),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){if let Some(name)=n["name"].as_str(){a.writes.insert(name.into());}return a;}
 expression(n,&mut a,0);if matches!(k(n),"AugAssign"|"AnnAssign"){if let Some(v)=lex(&n["target"]){a.writes.insert(v.clone());if k(n)=="AugAssign"{a.reads.insert(v);}}}
 if matches!(k(n),"With"|"AsyncWith"){a.effects.insert("managed-resource-entry-and-exit".into());}
 if matches!(k(n),"Raise"|"Assert"){a.effects.insert("possible-abort-boundary".into());}a}
#[derive(Clone)]struct Node{id:usize,kind:String,loc:Option<(usize,usize)>,access:Access,phase:Vec<String>,certification:bool,invariant:bool,failure_outcome:Option<&'static str>}
#[derive(Clone,Default)]struct Exits{normal:Vec<usize>,breaks:Vec<usize>,continues:Vec<usize>,terminal:Vec<usize>}
struct Cfg<'a>{unit:&'a Unit,nodes:Vec<Node>,edges:BTreeSet<(usize,usize,String)>,unresolved:Vec<Value>,limit:usize}
impl<'a> Cfg<'a>{
 fn node(&mut self,n:Option<&Value>,kind:&str,phase:&[String])->Result<usize,String>{
   if self.nodes.len()>=self.limit{return Err("E_RESOURCE: original source control-flow node admission".into());}
   let id=self.nodes.len();let access=n.map(statement_access).unwrap_or_default();
   let invariant=n.is_some_and(|n|k(n)=="Assert"||k(n)=="If"&&body(n,"body").last().is_some_and(|r|k(r)=="Raise"));
   let certification=n.is_some_and(|n|k(n)=="Return"&&matches!(k(&n["value"]),"Dict"|"Call"|"Constant"));
   let loc=n.and_then(|n|span(n,&self.unit.lines,self.unit.source.len()));
   let failure_outcome=n.and_then(|v|match k(v){"Raise"=>Some("explicit-exception-exit"),"Return" if k(&v["value"])=="Constant"&&v["value"]["value"]==false=>Some("explicit-false-result"),_=>None});
   self.nodes.push(Node{id,kind:kind.into(),loc,access,phase:phase.to_vec(),certification,invariant,failure_outcome});Ok(id)
 }
 fn edge(&mut self,from:usize,to:usize,kind:&str){self.edges.insert((from,to,kind.into()));}
 fn connect(&mut self,from:&[usize],to:usize,kind:&str){for f in from{self.edge(*f,to,kind);}}
 fn block(&mut self,rows:&[Value],mut current:Vec<usize>,phase:&[String],d:usize)->Result<Exits,String>{
   if d>64{return Err("E_RESOURCE: original source phase nesting".into());}let mut out=Exits::default();
   for n in rows{let kind=k(n);let id=self.node(Some(n),kind,phase)?;self.connect(&current,id,"normal");
     if matches!(kind,"Return"|"Raise"){out.terminal.push(id);current=vec![];continue;}
     if kind=="Break"{out.breaks.push(id);current=vec![];continue;}
     if kind=="Continue"{out.continues.push(id);current=vec![];continue;}
     match kind{
      "If"=>{let t=self.node(None,"branch-true",phase)?;let f=self.node(None,"branch-false",phase)?;self.edge(id,t,"true");self.edge(id,f,"false");
        let mut yes=phase.to_vec();yes.push(format!("if:{id}:true"));let mut no=phase.to_vec();no.push(format!("if:{id}:false"));
        let a=self.block(body(n,"body"),vec![t],&yes,d+1)?;let b=self.block(body(n,"orelse"),vec![f],&no,d+1)?;current=a.normal;current.extend(b.normal);out.breaks.extend(a.breaks);out.breaks.extend(b.breaks);out.continues.extend(a.continues);out.continues.extend(b.continues);out.terminal.extend(a.terminal);out.terminal.extend(b.terminal);
      },
      "For"|"AsyncFor"|"While"=>{let enter=self.node(None,"loop-iteration",phase)?;let done=self.node(None,"loop-exhausted",phase)?;self.edge(id,enter,"loop-body");self.edge(id,done,"loop-exhausted-or-condition-false");
        let mut nested=phase.to_vec();nested.push(format!("loop:{id}"));let x=self.block(body(n,"body"),vec![enter],&nested,d+1)?;
        self.connect(&x.normal,id,"loop-next");self.connect(&x.continues,id,"loop-continue");out.terminal.extend(x.terminal);
        let y=self.block(body(n,"orelse"),vec![done],phase,d+1)?;current=y.normal;current.extend(x.breaks);out.terminal.extend(y.terminal);out.breaks.extend(y.breaks);out.continues.extend(y.continues);
      },
      "With"|"AsyncWith"=>{let mut nested=phase.to_vec();nested.push(format!("resource:{id}"));let x=self.block(body(n,"body"),vec![id],&nested,d+1)?;let exit=self.node(None,"managed-resource-exit",phase)?;self.connect(&x.normal,exit,"resource-normal-exit");self.connect(&x.terminal,exit,"resource-abrupt-exit-possible");self.connect(&x.breaks,exit,"resource-abrupt-exit-possible");self.connect(&x.continues,exit,"resource-abrupt-exit-possible");current=if x.normal.is_empty(){vec![]}else{vec![exit]};out.terminal.extend(x.terminal);out.breaks.extend(x.breaks);out.continues.extend(x.continues);
        self.unresolved.push(json!({"node":id,"reason":"context-manager exceptional suppression and abrupt exit semantics require actual source/runtime contract"}));
      },
      "Try"|"TryStar"=>{let mut nested=phase.to_vec();nested.push(format!("try:{id}"));let begin=self.nodes.len();let x=self.block(body(n,"body"),vec![id],&nested,d+1)?;let end=self.nodes.len();
        let normal=self.block(body(n,"orelse"),x.normal,&nested,d+1)?;let mut normal_end=normal.normal;let mut abrupt=x.terminal;abrupt.extend(normal.terminal);let mut breaks=x.breaks;breaks.extend(normal.breaks);let mut continues=x.continues;continues.extend(normal.continues);
        for handler in body(n,"handlers"){let h=self.node(Some(handler),"exception-handler",&nested)?;for prior in begin..end{self.edge(prior,h,"exception-possible");}let e=self.block(body(handler,"body"),vec![h],&nested,d+1)?;normal_end.extend(e.normal);abrupt.extend(e.terminal);breaks.extend(e.breaks);continues.extend(e.continues);}
        if body(n,"finalbody").is_empty(){current=normal_end;out.terminal.extend(abrupt);out.breaks.extend(breaks);out.continues.extend(continues);}
        else{let f=self.node(None,"finally-entry",phase)?;self.connect(&normal_end,f,"finally-normal");self.connect(&abrupt,f,"finally-abrupt");self.connect(&breaks,f,"finally-abrupt");self.connect(&continues,f,"finally-abrupt");let y=self.block(body(n,"finalbody"),vec![f],phase,d+1)?;current=if normal_end.is_empty(){vec![]}else{y.normal.clone()};out.terminal.extend(abrupt);out.terminal.extend(y.terminal);out.breaks.extend(breaks);out.breaks.extend(y.breaks);out.continues.extend(continues);out.continues.extend(y.continues);}
        self.unresolved.push(json!({"node":id,"reason":"exception type selection and finally suppression are conservative possible paths, not proven exact runtime control"}));
      },
      "Match"=>{self.unresolved.push(json!({"node":id,"reason":"match pattern dispatch semantics unresolved"}));for case in body(n,"cases"){let e=self.block(body(case,"body"),vec![id],phase,d+1)?;current.extend(e.normal);out.breaks.extend(e.breaks);out.continues.extend(e.continues);out.terminal.extend(e.terminal);}},
      _=>current=vec![id]
     }
   }out.normal=current;Ok(out)
 }
}
fn resolve(call:&str,fun:&Function,unit:&Unit,functions:&[Function])->(Vec<String>,String){
 let mut exact=vec![];let mut kind="unresolved-external-or-dynamic".to_owned();
 // Local lexical declaration takes precedence over same-name modules.
 if !call.contains('.'){
   let inner=format!("{}.{}",if fun.lexical_parent.is_empty(){fun.name.clone()}else{format!("{}.{}",fun.lexical_parent,fun.name)},call);
   let siblings=if fun.lexical_parent.is_empty(){call.to_owned()}else{format!("{}.{}",fun.lexical_parent,call)};
   for desired in [inner,siblings,call.to_owned()]{let found=functions.iter().filter(|z|z.path==fun.path&&if z.lexical_parent.is_empty(){z.name==desired}else{format!("{}.{}",z.lexical_parent,z.name)==desired}).map(|z|z.id.clone()).collect::<Vec<_>>();if !found.is_empty(){exact=found;kind="lexical-source-candidate".into();break;}}
 }else if let Some(method)=call.strip_prefix("self.").or_else(||call.strip_prefix("cls.")){if !method.contains('.')&&!fun.lexical_parent.is_empty(){exact=functions.iter().filter(|z|z.path==fun.path&&z.lexical_parent==fun.lexical_parent&&z.name==method).map(|z|z.id.clone()).collect();kind="same-owner-method-candidate".into();}}
 if exact.is_empty(){let(head,tail)=call.split_once('.').unwrap_or((call,""));if let Some(import)=unit.imports.get(head){let target=if tail.is_empty(){import.clone()}else{format!("{import}.{tail}")};exact=functions.iter().filter(|z|z.lexical_parent.is_empty()&&format!("{}.{}",z.module,z.name)==target).map(|z|z.id.clone()).collect();kind="exact-source-import-candidate".into();}}
 if exact.len()>1{kind="ambiguous-source-candidates".into();}else if exact.is_empty(){kind="unresolved-external-or-dynamic".into();}(exact,kind)
}
fn aliases(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|v|v.starts_with('.')||v.starts_with('['))||b.strip_prefix(a).is_some_and(|v|v.starts_with('.')||v.starts_with('['))}
fn dataflow(cfg:&Cfg,c:&AtomicBool)->Result<Value,String>{
 let n=cfg.nodes.len();let mut predecessors=vec![vec![];n];for(a,b,_)in &cfg.edges{predecessors[*b].push(*a);}
 // Reaching definitions through actual possible control edges, including loop
 // backedges. Strong kill only for the exact written lexical identity.
 let mut incoming=vec![BTreeSet::<(String,usize)>::new();n];let mut outgoing=incoming.clone();let mut converged=false;
 for _ in 0..n.saturating_mul(2).min(256).max(1){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source dataflow".into());}let mut changed=false;
   for node in &cfg.nodes{let mut merged=BTreeSet::new();for p in &predecessors[node.id]{merged.extend(outgoing[*p].iter().cloned());}if merged.len()>4096{return Err("E_RESOURCE: original reaching definition extent".into());}
     let mut next=merged.clone();next.retain(|(name,_)|!node.access.writes.contains(name));for name in node.access.writes.iter().chain(&node.access.mutates){next.insert((name.clone(),node.id));}
     if incoming[node.id]!=merged||outgoing[node.id]!=next{incoming[node.id]=merged;outgoing[node.id]=next;changed=true;}
   }if !changed{converged=true;break;}
 }
 let mut flows=vec![];let mut missing=vec![];for node in &cfg.nodes{for read in &node.access.reads{let found=incoming[node.id].iter().filter(|(name,_)|aliases(name,read)).collect::<Vec<_>>();if found.is_empty(){missing.push(json!({"node":node.id,"read":read,"parameter_global_or_unresolved":true}));}else{for (name,prior)in found{if flows.len()>=8192{break;}flows.push(json!({"writeNode":prior,"readNode":node.id,"writtenIdentity":name,"readIdentity":read,"exactIdentity":name==read,"possibleDefinitionNotRuntimeProof":true}));}}}}
 Ok(json!({"possibleReachingDefinitionEdges":flows,"unresolvedOrExternalReads":missing,"fixedPointConverged":converged,"dynamicAliasResolutionEstablished":false}))
}
fn reachable(edges:&[Vec<usize>],start:usize)->BTreeSet<usize>{let mut seen=BTreeSet::from([start]);let mut frontier=vec![start];while let Some(v)=frontier.pop(){for b in &edges[v]{if seen.insert(*b){frontier.push(*b);}}}seen}
fn invariant_frontier(cfg:&Cfg,c:&AtomicBool)->Result<Value,String>{
 let n=cfg.nodes.len();let mut forward=vec![vec![];n];let mut reverse=vec![vec![];n];for(a,b,_)in &cfg.edges{forward[*a].push(*b);reverse[*b].push(*a);}
 let mut later_cert=vec![BTreeSet::new();n];for cert in cfg.nodes.iter().filter(|n|n.certification).map(|n|n.id){for prior in reachable(&reverse,cert){later_cert[prior].insert(cert);}}
 let mut rows=vec![];
 for node in cfg.nodes.iter().filter(|n|n.invariant){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source invariant reasoning".into());}
   let reach=reachable(&forward,node.id);let mut potential=vec![];
   for next in cfg.nodes.iter().filter(|n|n.id!=node.id&&reach.contains(&n.id)&&!later_cert[n.id].is_empty()){
     let same_resource=node.access.reads.iter().any(|r|next.access.writes.iter().chain(&next.access.mutates).any(|w|aliases(r,w)));
     let possible_effect=next.access.effects.iter().any(|e|matches!(e.as_str(),"possible-resource-state-change"|"possible-object-mutation"|"possible-concurrent-or-time-boundary"|"suspension-boundary"|"unresolved-call-effect-boundary"));
     if !same_resource&&!possible_effect{continue;}
     potential.push(json!({"interveningNode":next.id,"possibleSharedWrittenIdentity":same_resource,"possibleExternalOrConcurrentEffect":possible_effect,"laterCertificationCandidates":later_cert[next.id],"physicalExternalMutationEstablished":false}));if potential.len()>=128{break;}
   }
   rows.push(json!({"sourceGuardNode":node.id,"exactReadIdentities":node.access.reads,"potentialInvalidationBeforeCertification":potential,"invariantSemanticsIndependentlyEstablished":false}));
 }
 Ok(json!(rows))
}
/// State-transition countermodel acquisition from the general source CFG.
/// A failed outcome can be reachable *after* a shared-state write, including
/// through earlier loop iterations. This is a path hypothesis, not a proof
/// that the input can actually follow the path. Explicit failure returns are
/// kept separate from normal successful certification and unknown returns.
fn failure_effect_frontiers(cfg:&Cfg,memory:u64,c:&AtomicBool)->Result<(Value,bool),String>{
 use std::collections::VecDeque;let n=cfg.nodes.len();if n==0{return Ok((json!([]),true));}
 let mut edges=vec![Vec::<(usize,&str)>::new();n];let mut backwards=vec![Vec::<(usize,&str)>::new();n];for(a,b,kind)in &cfg.edges{edges[*a].push((*b,kind.as_str()));backwards[*b].push((*a,kind.as_str()));}
 let search=|start:usize,graph:&[Vec<(usize,&str)>]|->Result<Vec<Option<(usize,String)>>,String>{let mut queue=VecDeque::from([start]);let mut parents=vec![None;n];let mut seen=vec![false;n];seen[start]=true;while let Some(node)=queue.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original failure-state reachability".into());}for &(next,kind)in &graph[node]{if !seen[next]{seen[next]=true;parents[next]=Some((node,kind.into()));queue.push_back(next);}}}Ok(parents)};
 let from_entry=search(0,&edges)?;let mut result=vec![];let mut extent=0u64;
 for failure in cfg.nodes.iter().filter(|n|n.failure_outcome.is_some()){
  let toward_failure=search(failure.id,&backwards)?;
  for mutation in cfg.nodes.iter().filter(|n|n.access.effects.contains("possible-shared-object-state-write")||n.access.effects.contains("possible-object-mutation")||!n.access.mutates.is_empty()){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original failure-state effect frontier".into());}
   if mutation.id!=0&&from_entry[mutation.id].is_none()||mutation.id!=failure.id&&toward_failure[mutation.id].is_none(){continue;}
   let mut entry_path=vec![];let mut at=mutation.id;while let Some((from,kind))=&from_entry[at]{entry_path.push(json!({"from":from,"to":at,"actualOriginalControlFlow":kind}));at=*from;}entry_path.reverse();
   let mut failure_path=vec![];let mut at=mutation.id;while let Some((to,kind))=&toward_failure[at]{failure_path.push(json!({"from":at,"to":to,"actualOriginalControlFlow":kind}));at=*to;}
   let row=json!({"actualFailureExitNode":failure.id,"actualFailureOutcomeKind":failure.failure_outcome,"actualOriginalFailureSpan":failure.loc.map(|(a,z)|[a,z]),"actualPossibleEarlierMutationNode":mutation.id,"actualOriginalMutationSpan":mutation.loc.map(|(a,z)|[a,z]),"actualMutationStatementKind":mutation.kind,"actualOriginalWrittenIdentities":mutation.access.writes,"actualOriginalPossibleMutatedIdentities":mutation.access.mutates,"actualOriginalEntryToMutationPath":entry_path,"actualOriginalMutationToFailurePath":failure_path,"actualEarlierLoopIterationCanReachFailure":failure_path.iter().any(|e|e["actualOriginalControlFlow"]=="loop-next"||e["actualOriginalControlFlow"]=="loop-continue"||e["actualOriginalControlFlow"]=="possible-next-item"),"actualRuntimeReachabilityOrDefectNotEstablished":true});
   extent=extent.saturating_add(resident_bytes(&row)?);if extent>memory{return Ok((json!(result),false));}result.push(row);
  }
 }
 Ok((json!(result),true))
}
pub(super) fn acquire_source_observer(evidence:&Value,b:&mut super::super::transfer_learning::Budget,c:&AtomicBool)->Result<Option<Value>,String>{source_admission::acquire_local_observer(evidence,b,c)}
pub(super) fn supports_original_counterexample_acquisition(snapshot:&Value,objective:&str)->bool{
 snapshot["files"].as_array().is_some_and(|f|f.iter().any(|r|r["path"].as_str().is_some_and(|p|p.ends_with(".rs"))))&&
 source_admission::has_explicit_original_source_material(objective)
}
pub(super) fn analyze(snapshot:&Value,objective:&str,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let manifest=super::super::source_port_inventory::manifest(snapshot)?;let goal=stems(objective);let mut units=vec![];let mut skipped=vec![];let mut retained_bytes=0u64;
 let files=snapshot["files"].as_array().ok_or("E_SCOPE: original exact source snapshot")?;
 let mut ranked_files=files.iter().filter(|row|row["path"].as_str().is_some_and(|p|p.ends_with(".py"))).map(|row|{
   let path=row["path"].as_str().unwrap_or("");let source=row["source"].as_str().unwrap_or("");
   let declarations=source.lines().filter(|l|{let t=l.trim_start();t.starts_with("def ")||t.starts_with("async def ")||t.starts_with("class ")}).take(512).collect::<Vec<_>>().join(" ");
   let score=stems(path).intersection(&goal).count()*100+stems(&declarations).intersection(&goal).count()*20;(Reverse(score),path.to_owned(),row)
 }).collect::<Vec<_>>();ranked_files.sort_by(|(a,p,_),(b,q,_)|a.cmp(b).then(p.cmp(q)));
 for (_,_,row)in ranked_files{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original untyped orchestration source analysis".into());}
   let path=nonempty(row,"path")?;let source=row["source"].as_str().ok_or("E_SCOPE: original exact source bytes")?;if !path.ends_with(".py"){continue;}if units.len()>=24||source.len()>512*1024{skipped.push(json!({"path":path,"reason":"bounded original Python analysis extent"}));continue;}
   let ast=match super::super::python_syntax::module(source,memory/8){Ok(v)=>v,Err(e)=>{skipped.push(json!({"path":path,"actualSourceParseDiagnostic":e}));continue;}};
   let extent=resident_bytes(&ast)?.saturating_add(source.len()as u64);
   if retained_bytes.saturating_add(extent)>memory/3{skipped.push(json!({"path":path,"reason":"bounded original source AST retention memory"}));continue;}retained_bytes+=extent;
   let mut lines=vec![0];for(i,b)in source.bytes().enumerate(){if b==b'\n'{lines.push(i+1);}}
   let module=row["module"].as_str().map(str::to_owned).or_else(||super::super::repository::implicit_python_module(&path)).unwrap_or_else(||path.clone());
   units.push(Unit{path:path.clone(),module,source:source.into(),sha:manifest[&path].clone(),lines,imports:imports(&ast),ast});
 }
 let mut found=vec![];for u in &units{functions(u,body(&u.ast,"body"),"", &mut found,&goal,0);}let mut total=found.len();let rust_present=files.iter().any(|r|r["path"].as_str().is_some_and(|p|p.ends_with(".rs")));let python_function_budget=if rust_present&&total>0{MAX_FUNCTIONS/2}else{MAX_FUNCTIONS};let python_node_budget=if rust_present&&total>0{MAX_NODES/2}else{MAX_NODES};let python_output_budget=if rust_present&&total>0{memory/6}else{memory/3};found.sort_by_key(|f|(Reverse(f.score),f.id.clone()));let mut reports=vec![];let mut report_bytes=0u64;let mut total_nodes=0;let mut call_links=vec![];
 for f in found.iter().take(python_function_budget){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original untyped function effect graph".into());}if total_nodes>=python_node_budget{break;}let u=units.iter().find(|u|u.path==f.path).unwrap();let mut cfg=Cfg{unit:u,nodes:vec![],edges:BTreeSet::new(),unresolved:vec![],limit:(python_node_budget-total_nodes).min(768)};
   let entry=cfg.node(None,"function-entry",&[])?;
   for key in ["posonlyargs","args","kwonlyargs"]{for param in body(&f.node["args"],key){if let Some(name)=param["arg"].as_str(){cfg.nodes[entry].access.writes.insert(name.into());}}}
   for key in ["vararg","kwarg"]{if let Some(name)=f.node["args"][key]["arg"].as_str(){cfg.nodes[entry].access.writes.insert(name.into());}}
   let out=match cfg.block(body(&f.node,"body"),vec![entry],&[],0){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{skipped.push(json!({"actualFunction":f.id,"reason":e}));continue;},Err(e)=>return Err(e)};
   let exit=match cfg.node(None,"function-exit",&[]){Ok(v)=>v,Err(e)=>{skipped.push(json!({"actualFunction":f.id,"reason":e}));continue;}};cfg.connect(&out.normal,exit,"implicit-return");cfg.connect(&out.terminal,exit,"explicit-return-or-raise");
   let mut function_call_links=vec![];for node in &mut cfg.nodes{for call in &mut node.access.calls{let(name,kind)=call["callee"].as_str().map(|name|resolve(name,f,u,&found)).unwrap_or((vec![],"unresolved-dynamic-call".into()));if name.len()==1{function_call_links.push(json!({"caller":f.id,"sourceNode":node.id,"possibleTarget":name[0],"sourceResolution":kind,"runtimeBindingEstablished":false}));}call["candidateSourceFunctions"]=json!(name);call["sourceResolution"]=json!(kind);}}
   let flow=match dataflow(&cfg,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>json!({"state":"bounded-dataflow-unresolved","reason":e}),Err(e)=>return Err(e)};
   let frontiers=invariant_frontier(&cfg,c)?;total_nodes+=cfg.nodes.len();
   let nodes=cfg.nodes.iter().map(|n|json!({"node":n.id,"statementKind":n.kind,"actualSourceSpan":n.loc.map(|(a,z)|[a,z]),"actualSourcePhasePath":n.phase,"readIdentities":n.access.reads,"writtenIdentities":n.access.writes,"possibleMutatedReceiverIdentities":n.access.mutates,"observedCallableExpressions":n.access.calls,"possibleEffectClasses":n.access.effects,"actualSourceInvariantGuard":n.invariant,"actualSourceReturnCertificationCandidate":n.certification,"actualExplicitFailureOutcome":n.failure_outcome,"sourceRuntimeEffectEstablished":false})).collect::<Vec<_>>();
   let edges=cfg.edges.iter().map(|(a,b,k)|json!({"from":a,"to":b,"possibleControlFlow":k})).collect::<Vec<_>>();
   let(failure_frontiers,failure_complete)=failure_effect_frontiers(&cfg,python_output_budget.saturating_sub(report_bytes)/2,c)?;let report=json!({"actualFunctionId":f.id,"actualSourcePath":f.path,"actualSourceSha256":f.sha,"actualDeclarationSpan":[f.source_span.0,f.source_span.1],"sourceRoleScore":f.score,"sourceDeclaredParameters":f.node["args"],"sourceLanguage":"python","pureTypedEntryNotRequired":true,"actualControlFlowNodes":nodes,"possibleControlFlowEdges":edges,"lexicalDataflow":flow,"possibleInvariantInvalidationFrontiers":frontiers,"possibleOriginalFailureEffectFrontiers":failure_frontiers,"actualFailureEffectFrontiersComplete":failure_complete,"unresolvedControlSemantics":cfg.unresolved});
   let extent=resident_bytes(&report)?;if report_bytes.saturating_add(extent)>python_output_budget{skipped.push(json!({"actualFunction":f.id,"reason":"bounded source effect graph output memory"}));break;}report_bytes+=extent;call_links.extend(function_call_links);reports.push(report);
 }
 let rust_output=(memory/3).saturating_sub(report_bytes);
 // Conservative physical scheduling estimate: graph rows, reaching
 // definitions and possible edges can expand far beyond raw source bytes.
 // The deferred original declarations remain explicitly identifiable.
 let rust_node_reservation=usize::try_from(rust_output/32768).unwrap_or(usize::MAX);
 let mut admission=if rust_present{source_admission::analyze(files,objective,memory,c)?}else{Value::Null};
 let focus=source_admission::focus(&admission);
 let (rust_total,rust_reports,rust_links,rust_skipped,rust_nodes,rust_bytes)=rust_graph::acquire(files,&manifest,&goal,&focus,memory,c,rust_node_reservation,rust_node_reservation,rust_output)?;
 source_admission::bind_graph(&mut admission,&rust_reports,&rust_links);
 total=total.saturating_add(rust_total);total_nodes=total_nodes.saturating_add(rust_nodes);report_bytes=report_bytes.saturating_add(rust_bytes);reports.extend(rust_reports);call_links.extend(rust_links);skipped.extend(rust_skipped);
 let mut summaries=BTreeMap::<String,BTreeSet<String>>::new();for row in &reports{let id=row["actualFunctionId"].as_str().unwrap_or("").to_owned();let effects=row["actualControlFlowNodes"].as_array().into_iter().flatten().flat_map(|n|n["possibleEffectClasses"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect();summaries.insert(id,effects);}
 for link in &mut call_links{let present=link["possibleTarget"].as_str().is_some_and(|id|summaries.contains_key(id));link["targetEffectGraphRetained"]=json!(present);}
 let mut converged=false;for _ in 0..summaries.len().max(1){let prior=summaries.clone();for link in &call_links{let caller=link["caller"].as_str().unwrap_or("");let target=link["possibleTarget"].as_str().unwrap_or("");if let Some(effects)=prior.get(target){if let Some(dst)=summaries.get_mut(caller){dst.extend(effects.iter().cloned());}}}if summaries==prior{converged=true;break;}}
 for row in &mut reports{let id=row["actualFunctionId"].as_str().unwrap_or("");row["possibleTransitiveSourceEffectSummary"]=json!(summaries.get(id));row["transitiveSourceEffectFixedPointConverged"]=json!(converged);}
 let mut diagnostic=vec![];for row in &reports{let score=row["sourceRoleScore"].as_u64().unwrap_or(0);for frontier in row["possibleOriginalFailureEffectFrontiers"].as_array().into_iter().flatten(){diagnostic.push((score+1,json!({"actualFunctionId":row["actualFunctionId"],"actualSourcePath":row["actualSourcePath"],"actualSourceSha256":row["actualSourceSha256"],"actualOriginalFailureEffectFrontier":frontier,"sourceRoleScore":score,"diagnosticHypothesis":"a shared state write can precede a failure exit; acquire or construct original state-preservation evidence","defectEstablished":false})));}if score==0{continue;}
  for inv in row["possibleInvariantInvalidationFrontiers"].as_array().into_iter().flatten(){let count=inv["potentialInvalidationBeforeCertification"].as_array().map(Vec::len).unwrap_or(0);if count>0{diagnostic.push((score+count.min(32)as u64,json!({"actualFunctionId":row["actualFunctionId"],"actualSourcePath":row["actualSourcePath"],"actualSourceSha256":row["actualSourceSha256"],"actualSourceInvariantFrontier":inv,"sourceRoleScore":score,"diagnosticHypothesis":"an observed guard may be invalidated before a later reported outcome; acquire independent temporal behavior evidence","defectEstablished":false})));}
  }
 }
 diagnostic.sort_by_key(|(score,row)|(Reverse(*score),row["actualFunctionId"].to_string()));diagnostic.truncate(24);
 Ok(json!({"schema":"asterion.control.original-source-effect-control-flow/1","originalObjective":objective,"originalSourceManifest":manifest,"actualSourceFunctionCount":total,"actualFunctionsAnalyzed":reports.len(),"actualControlFlowNodeCount":total_nodes,"actualFunctionEffectGraphs":reports,"possibleSourceCallGraph":call_links,"actualCrossRepresentationAdmissionEvidence":admission,"rankedSourceEffectDiagnosticHypotheses":diagnostic.into_iter().map(|(_,v)|v).collect::<Vec<_>>(),"unresolvedSourceOrBudgetCoverage":skipped,"omittedFunctionCount":total.saturating_sub(reports.len()),"actualRuntimeEffectAndCallBindingEstablished":false,"actualDefectEstablished":false,"independentOriginalBehaviorStillRequired":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"productionActivationAuthorized":false}))
}
