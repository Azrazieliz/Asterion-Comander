//! Exact inter-component call graph for a frozen native program. A selected
//! source component may invoke another selected component inside a branch,
//! loop or helper without hoisting that invocation out of its lexical scope.
//! Cross-runtime cycles remain unresolved; internal single-runtime recursion
//! is unaffected. Actual native per-port observation replays include guards
//! at *every* dynamic selected call, not just public sample boundaries.
use super::*;
type R<T>=Result<T,String>;
pub(super) struct Nesting{pub ids:BTreeMap<String,String>,pub edges:BTreeMap<String,BTreeSet<String>>}
impl Nesting{
 pub(super) fn any(&self)->bool{self.edges.values().any(|e|!e.is_empty())}
 pub(super) fn direct_ports(&self,name:&str)->BTreeMap<String,String>{self.edges.get(name).into_iter().flatten().map(|n|(n.clone(),self.ids[n].clone())).collect()}
 pub(super) fn reachable_from(&self,roots:&BTreeSet<String>)->BTreeSet<String>{let mut seen=roots.clone();let mut queue=roots.iter().cloned().collect::<Vec<_>>();while let Some(n)=queue.pop(){if let Some(edges)=self.edges.get(&n){for next in edges{if seen.insert(next.clone()){queue.push(next.clone());}}}}seen}
}
pub(super) fn derive(definitions:&BTreeMap<String,Value>,specs:&[ModuleSpec])->R<Nesting>{
 let ids=specs.iter().enumerate().map(|(i,s)|(s.name.clone(),format!("port_{i}"))).collect::<BTreeMap<_,_>>();if ids.len()!=specs.len(){return Err("E_INTEGRITY: duplicate selected native boundary".into());}
 let mut edges=BTreeMap::new();for name in ids.keys(){let mut reached=BTreeSet::new();let mut dependencies=BTreeSet::new();let mut pending=BTreeSet::from([name.clone()]);while let Some(n)=pending.pop_first(){if !reached.insert(n.clone()){continue;}if n!=*name&&ids.contains_key(&n){dependencies.insert(n);continue;}let function=definitions.get(&n).ok_or("E_INTEGRITY: exact native component helper missing")?;calls(&function["body"],&mut pending);}edges.insert(name.clone(),dependencies);}
 let mut ready=BTreeSet::new();while let Some(name)=edges.iter().find(|(n,e)|!ready.contains(*n)&&e.is_subset(&ready)).map(|(n,_)|n.clone()){ready.insert(name);}if ready.len()!=ids.len(){return Err("E_SCOPE: original selected runtime boundaries form a mutually recursive dependency; explicit same-runtime grouping or independent continuation contract required".into());}
 Ok(Nesting{ids,edges})
}
/// Exact worker source closure with direct selected dependency calls replaced
/// by explicit one-record source port stubs. The original source function is
/// retained in the full program for native comparison, never duplicated in
/// the generated dependent worker.
pub(super) fn isolated_worker(name:&str,definitions:&BTreeMap<String,Value>,nesting:&Nesting)->R<(Value,BTreeMap<String,String>)>{
 let ports=nesting.direct_ports(name);let mut pending=BTreeSet::from([name.to_owned()]);let mut kept=BTreeMap::new();
 while let Some(n)=pending.pop_first(){if kept.contains_key(&n){continue;}let original=definitions.get(&n).ok_or("E_INTEGRITY: actual original source boundary disappeared")?;
  if ports.contains_key(&n){let arg=original["parameters"].as_array().filter(|a|a.len()==1).and_then(|a|a[0].as_str()).ok_or("E_SCOPE: nested source call requires an exact one-record ABI")?;kept.insert(n,json!({"parameters":[arg],"body":{"op":"var","name":arg}}));}
  else{calls(&original["body"],&mut pending);kept.insert(n,original.clone());}}
 let p=program(call(name,input("")),&kept);analysis::pure_closed(&p)?;
 // No selected worker may read coordinator-global input from inside its
 // source helpers, since only its actual call argument crosses the ABI.
 let(nodes,_)=analysis::inspect_nodes(&p,None)?;if nodes.iter().any(|n|n.operation=="input"&&n.path.starts_with("/functions/")){return Err("E_SCOPE: nested component has an implicit coordinator-global operand; derive an explicit source input boundary first".into());}
 Ok((p,ports))
}
/// Guard every actual selected source invocation, including nested
/// control-dependent calls. The original bodies are still executed natively;
/// no process, external source or outcome labels are accessed here.
pub(super) fn guarded_definitions(original:&BTreeMap<String,Value>,specs:&[ModuleSpec])->R<BTreeMap<String,Value>>{
 let mut all=original.clone();for s in specs{let f=original.get(&s.name).ok_or("E_INTEGRITY: original selected callback definition absent")?;let arg=f["parameters"].as_array().filter(|v|v.len()==1).and_then(|v|v[0].as_str()).ok_or("E_SCOPE: exact source boundary function parameter")?;let pin=digest("control.polyglot.nested-original-source-guard",&json!({"actualSource":s.name,"input":s.input,"output":s.output,"body":f}))?;let inner=format!("__nested_source_guard_body_{}",&pin[..24]);if all.insert(inner.clone(),f.clone()).is_some(){return Err("E_INTEGRITY: source callback guard namespace collision".into());}
 let body=super::super::repository_observed_port_guard::guarded_call(&pin,&inner,&s.input,&s.output,variable(arg))?;
 all.insert(s.name.clone(),json!({"parameters":[arg],"body":body}));}
 Ok(all)
}
pub(super) const PY_CALLBACK:&str=r#"import sys
from component_wire import encode,decode,MAX
from engine import _COMPONENTS,_asterion_local_port
try:
    if len(sys.argv)!=3: raise ValueError('fixed source callback arguments')
    caller,callee=sys.argv[1:]
    if caller not in _COMPONENTS or callee not in _COMPONENTS[caller].get('actualNestedComponentPortIds',[]): raise ValueError('source callback not in reviewed component dependency graph')
    raw=sys.stdin.buffer.read(MAX+1)
    result=bytes([0])+encode(_asterion_local_port(callee,decode(raw)))
except Exception as failure:
    result=bytes([1])+encode(str(failure)[:4096])
sys.stdout.buffer.write(result)
"#;
pub(super) const NODE_CALLBACK:&str=r#"'use strict';
const fs=require('node:fs'),{dispatchNested}=require('./component_dispatch.cjs'),{wireEncode,wireDecode,WMAX}=require('./component_wire.cjs');
try{if(process.argv.length!==4)throw Error('fixed source callback arguments');const raw=fs.readFileSync(0);if(raw.length>WMAX)throw Error('callback frame extent');const output=dispatchNested(process.argv[2],process.argv[3],wireDecode(raw));process.stdout.write(Buffer.concat([Buffer.from([0]),wireEncode(output)]));}
catch(e){try{process.stdout.write(Buffer.concat([Buffer.from([1]),wireEncode(String(e).slice(0,4096))]));}catch(_){process.exitCode=2;}}
"#;
