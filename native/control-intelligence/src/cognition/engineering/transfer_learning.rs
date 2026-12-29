//! Native, evidence-qualified source transformation acquisition. A learned
//! transformation is neither a predefined mutation catalogue nor an activated
//! policy. It is induced by joint anti-unification of distinct, behaviorally
//! confirmed before/after programs and replayed against a source-disjoint
//! target. Target candidates are constructed without access to target labels.
use super::{analysis,digest,encode,nonempty,resident_bytes};
use crate::cognition::continuation;
use serde::{Deserialize,Serialize};
use serde_json::{json,Map,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

const SCHEMA:&str="asterion.control.source-transfer-rule/1";
const DOMAIN:&str="control.engineering.source-transfer-rule";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(tag="kind",content="value",rename_all="camelCase")]
enum Pattern { Literal(Value), Object(BTreeMap<String,Pattern>), Array(Vec<Pattern>), Hole(Hole) }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
struct Hole { id:usize, shape:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Rule { schema:String, before:Pattern, after:Pattern, hole_count:usize, root_operation:String,
    source_roots:BTreeSet<String>, program_digests:BTreeSet<String>, support:Vec<Value>, context_levels:usize }
#[derive(Clone)]
struct Witness { root:String, before:Value, after:Value, cases:Vec<Value>, paths:Vec<String> }
pub(super) struct Budget { steps:u64, primitive:u64, memory:u64, consumed:u64, native_work:u64 }
impl Budget {
 pub(super) fn new(q:&Value)->Result<Self,String>{let x=&q["grant"];let steps=x["steps"].as_u64().unwrap_or(100000);let primitive=x["primitiveWork"].as_u64().unwrap_or(10000000);let memory=x["memoryBytes"].as_u64().unwrap_or(64<<20);
  if steps==0||primitive==0||memory==0{return Err("E_RESOURCE: positive transfer grants required".into());}Ok(Self{steps,primitive,memory,consumed:0,native_work:0})}
 pub(super) fn memory(&self,v:&Value)->Result<(),String>{if resident_bytes(v)?.saturating_mul(2)>self.memory{return Err("E_RESOURCE: transfer evidence exceeds memory grant".into());}Ok(())}
 pub(super) fn spend(&mut self,step:u64,native:u64)->Result<(),String>{if step>self.steps||native>self.primitive{return Err("E_RESOURCE: transfer execution exhausted grant".into());}self.steps-=step;self.primitive-=native;self.consumed=self.consumed.checked_add(step).ok_or("E_RESOURCE: transfer step counter")?;self.native_work=self.native_work.checked_add(native).ok_or("E_RESOURCE: transfer native counter")?;Ok(())}
 fn run_native(&mut self,program:&Value,input:&Value,cancel:&AtomicBool)->Result<Value,String>{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source transfer".into());}
  if self.steps==0||self.primitive==0{return Err("E_RESOURCE: transfer evaluation grant exhausted".into());}
  self.memory(&json!({"program":program,"input":input}))?;
  let grant=json!({"steps":self.steps,"primitiveWork":self.primitive,"memoryBytes":self.memory/2});
  let actual=continuation::run(program,input,&grant,cancel)?;
  let receipt=&actual["receipt"];let steps=receipt["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: missing native transfer execution receipt")?;let native=receipt["nativeWorkThisGrant"].as_u64().ok_or("E_EVIDENCE: missing native primitive receipt")?;
  self.spend(steps.max(1),native)?;
  Ok(actual)
 }
 pub(super) fn run(&mut self,program:&Value,input:&Value,cancel:&AtomicBool)->Result<Value,String>{let actual=self.run_native(program,input,cancel)?;match actual["state"].as_str(){Some("completed")=>Ok(json!({"output":actual["result"],"receipt":actual["receipt"]})),Some("suspended")=>Err("E_RESOURCE: transfer evaluation needs a larger renewable work or memory grant".into()),_=>Err(format!("E_EXECUTION: native transfer evaluation blocked: {}",actual["blocker"]))}}
 /// Preserve genuine original source-declared exceptional outcomes separately
 /// from successful values and arbitrary native/runtime/resource failures.
 /// The same native execution and receipt accounting is used by ordinary run.
 pub(super) fn run_source_outcome(&mut self,program:&Value,input:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{let actual=self.run_native(program,input,cancel)?;match actual["state"].as_str(){Some("completed")=>Ok(Some(json!({"state":"returned","output":actual["result"],"receipt":actual["receipt"]}))),Some("suspended")=>Err("E_RESOURCE: source outcome needs a renewed native work or memory grant".into()),_=>{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source outcome".into());}let probe=json!({"state":"observed-noncompletion","blocker":actual["blocker"]});Ok(super::repository_probe_objective::source_declared_exception(&probe).map(|exception|json!({"state":"source-declared-exception","exception":exception,"receipt":actual["receipt"],"actualNativeSourceBlocker":actual["blocker"]})))}}}
 /// Isolate speculative source investigation under a fraction of the
 /// remaining native grant. Only work actually consumed in this child is
 /// settled against the original budget; no additional execution authority.
 pub(super) fn investigation_slice(&self,divisor:u64)->Result<Self,String>{let n=divisor.max(1);let steps=self.steps/n;let primitive=self.primitive/n;if steps==0||primitive==0{return Err("E_RESOURCE: native source investigation quantum unavailable".into());}Ok(Self{steps,primitive,memory:self.memory,consumed:0,native_work:0})}
 pub(super) fn settle_investigation(&mut self,child:&Self)->Result<(),String>{self.spend(child.consumed,child.native_work)}
 pub(super) fn remaining_steps(&self)->u64{self.steps}
 pub(super) fn memory_limit(&self)->u64{self.memory}
 pub(super) fn remaining_primitive(&self)->u64{self.primitive}
 pub(super) fn receipt(&self)->Value{json!({"nativeSteps":self.consumed,"nativePrimitiveWork":self.native_work,"candidateExecutionAuthority":"pure owned native program; no ambient effects"})}
}
pub(super) fn prefix(parent:&str,child:&str)->bool{parent==child||child.strip_prefix(parent).is_some_and(|p|p.starts_with('/'))}
fn shape(v:&Value)->String{if let Some(op)=v.get("op").and_then(Value::as_str){format!("expression:{op}")}else{analysis::scalar_type(v)}}
fn changed_paths(a:&Value,b:&Value,path:&str,out:&mut Vec<String>){
 if a==b{return;}
 match (a,b){
  (Value::Object(a),Value::Object(b)) if a.keys().eq(b.keys())=>for(k,v)in a{changed_paths(v,&b[k],&format!("{path}/{}",analysis::escape(k)),out);},
  (Value::Array(a),Value::Array(b)) if a.len()==b.len()=>for(i,(a,b))in a.iter().zip(b).enumerate(){changed_paths(a,b,&format!("{path}/{i}"),out);},
  _=>out.push(path.to_owned())
 }
}
fn ancestry(before:&Value,after:&Value)->Result<Vec<String>,String>{
 analysis::pure_closed(before)?;analysis::pure_closed(after)?;
 let mut changes=vec![];changed_paths(before,after,"",&mut changes);
 if changes.is_empty(){return Err("E_EVIDENCE: acquisition example has no source change".into());}
 let (nodes,_)=analysis::inspect_nodes(before,None)?;
 let mut paths=nodes.into_iter().filter(|n|changes.iter().all(|c|prefix(&n.path,c))&&after.pointer(&n.path).is_some_and(|v|v.get("op").and_then(Value::as_str).is_some())).map(|n|n.path).collect::<Vec<_>>();
 paths.sort_by_key(|p|std::cmp::Reverse(p.len()));paths.dedup();
 if paths.is_empty(){return Err("E_UNSUPPORTED: change spans more than one owned expression declaration".into());}
 Ok(paths)
}
/// A complex correction may span multiple changed leaf expressions but still
/// be one coherent original expression declaration. Distinct independently
/// reached function declarations cannot be falsely collapsed to one rule.
pub(super) fn coherent_expression_change(before:&Value,after:&Value)->Result<bool,String>{match ancestry(before,after){Ok(v)=>Ok(!v.is_empty()),Err(e)if e.starts_with("E_UNSUPPORTED:")=>Ok(false),Err(e)=>Err(e)}}
fn pattern(values:&[&Value],holes:&mut Vec<Vec<Value>>,right:bool,key:Option<&str>)->Result<Pattern,String>{
 if values.is_empty(){return Err("E_INVARIANT: empty anti-unification support".into());}
 if values.iter().all(|x|*x==values[0]){return Ok(Pattern::Literal(values[0].clone()));}
 // Operation identity is not a wildcard; a reusable mechanism must preserve
 // concrete control/data-flow skeletons, rather than match arbitrary opcodes.
 if key==Some("op"){return Err("E_EVIDENCE: distinct source operators at the same structural position".into());}
 if values.iter().all(|x|x.is_object()){
  let first=values[0].as_object().unwrap();
  if values.iter().all(|v|v.as_object().unwrap().keys().eq(first.keys())){
   let mut out=BTreeMap::new();for k in first.keys(){let child=values.iter().map(|v|&v[k]).collect::<Vec<_>>();out.insert(k.clone(),pattern(&child,holes,right,Some(k))?);}return Ok(Pattern::Object(out));
  }
 }
 if values.iter().all(|x|x.is_array()){
  let n=values[0].as_array().unwrap().len();if values.iter().all(|v|v.as_array().unwrap().len()==n){return Ok(Pattern::Array((0..n).map(|i|pattern(&values.iter().map(|x|&x[i]).collect::<Vec<_>>(),holes,right,None)).collect::<Result<Vec<_>,_>>()?));}
 }
 let kind=shape(values[0]);if values.iter().any(|v|shape(v)!=kind){return Err("E_EVIDENCE: incompatible generalized source shapes".into());}
 let vector=values.iter().map(|v|(*v).clone()).collect::<Vec<_>>();
 let id=if let Some(index)=holes.iter().position(|v|*v==vector){index}else if right{return Err("E_EVIDENCE: replacement variation has no corresponding source binding".into());}else{holes.push(vector);holes.len()-1};
 Ok(Pattern::Hole(Hole{id,shape:kind}))
}
fn bind(pattern:&Pattern,value:&Value,bindings:&mut BTreeMap<usize,Value>)->bool{match pattern{
 Pattern::Literal(v)=>v==value,
 Pattern::Hole(h)=>shape(value)==h.shape&&match bindings.get(&h.id){Some(v)=>v==value,None=>{bindings.insert(h.id,value.clone());true}},
 Pattern::Object(p)=>value.as_object().is_some_and(|m|m.len()==p.len()&&p.iter().all(|(k,v)|m.get(k).is_some_and(|x|bind(v,x,bindings)))),
 Pattern::Array(p)=>value.as_array().is_some_and(|a|a.len()==p.len()&&p.iter().zip(a).all(|(p,v)|bind(p,v,bindings)))}}
fn instantiate(pattern:&Pattern,bindings:&BTreeMap<usize,Value>)->Result<Value,String>{match pattern{
 Pattern::Literal(v)=>Ok(v.clone()),Pattern::Hole(h)=>bindings.get(&h.id).cloned().ok_or("E_EVIDENCE: unbound learned source variation".into()),
 Pattern::Object(p)=>Ok(Value::Object(p.iter().map(|(k,v)|Ok((k.clone(),instantiate(v,bindings)?))).collect::<Result<Map<_,_>,String>>()?)),
 Pattern::Array(p)=>Ok(Value::Array(p.iter().map(|v|instantiate(v,bindings)).collect::<Result<Vec<_>,String>>()?))}}
fn holes_of(p:&Pattern,h:&mut BTreeMap<usize,String>,ops:&mut usize)->Result<(),String>{match p{
 Pattern::Hole(v)=>{if h.insert(v.id,v.shape.clone()).is_some_and(|old|old!=v.shape){return Err("E_EVIDENCE: inconsistent learned binding shape".into());}},
 Pattern::Literal(v)=>{if v.get("op").and_then(Value::as_str).is_some(){*ops+=1;}},
 Pattern::Object(v)=>{if matches!(v.get("op"),Some(Pattern::Literal(op)) if op.is_string()){*ops+=1;}for child in v.values(){holes_of(child,h,ops)?;}},
 Pattern::Array(v)=>for child in v{holes_of(child,h,ops)?;}}
 Ok(())}
fn verify_rule(rule:&Rule)->Result<(),String>{
 if rule.schema!=SCHEMA||rule.support.len()<2||rule.source_roots.len()<2||rule.program_digests.len()<4||rule.root_operation.is_empty()||rule.before==rule.after||rule.hole_count==0{return Err("E_EVIDENCE: incomplete acquired transfer rule".into());}
 let mut before=BTreeMap::new();let mut after=BTreeMap::new();let(mut a,mut b)=(0,0);
 holes_of(&rule.before,&mut before,&mut a)?;holes_of(&rule.after,&mut after,&mut b)?;
 if before.len()!=rule.hole_count||before.keys().copied().ne(0..rule.hole_count)||after.iter().any(|(i,s)|before.get(i)!=Some(s))||a==0||b==0{return Err("E_EVIDENCE: invalid learned structural binding".into());}Ok(())
}
pub(super) fn cases(value:&Value,roots:&mut BTreeSet<String>,inputs:&mut BTreeSet<String>)->Result<Vec<Value>,String>{
 let rows=value.as_array().filter(|a|a.len()>=2&&a.len()<=256).ok_or("E_EVIDENCE: distinct counterexample and preservation cases required")?;
 for row in rows{let root=nonempty(row,"sourceRoot")?;if !roots.insert(root){return Err("E_PROVENANCE: duplicate or overlapping evidence source root".into());}if row.get("input").is_none()||row.get("expected").is_none(){return Err("E_EVIDENCE: explicit input and independently authored expected output required".into());}
  if !inputs.insert(digest("control.engineering.transfer.input",&row["input"])?) {return Err("E_PROVENANCE: repeated input within evidence partitions".into());}}
 Ok(rows.clone())}
pub(super) fn evaluate_pair(before:&Value,after:&Value,rows:&[Value],budget:&mut Budget,cancel:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let mut actuals=Vec::new();let(mut failure,mut preservation,mut all)=(false,false,true);
 for row in rows{let left=budget.run(before,&row["input"],cancel)?;let right=budget.run(after,&row["input"],cancel)?;
  let original=left["output"]==row["expected"];let changed=right["output"]==row["expected"];failure|=!original;preservation|=original;all&=changed;
  actuals.push(json!({"sourceRoot":row["sourceRoot"],"inputDigest":digest("control.engineering.transfer.input",&row["input"])?,"baselineOutput":left["output"],"candidateOutput":right["output"],"expected":row["expected"],"baselineMatched":original,"candidateMatched":changed,"baselineReceipt":left["receipt"],"candidateReceipt":right["receipt"]}));}
 Ok((actuals,failure&&preservation&&all))
}

/// Acquire a generalized edit only when every distinct original before/after
/// pair actually fixes a counterexample and preserves a correct behavior.
/// No target program or held-out labels enter this operation.
pub(super) fn learn(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut budget=Budget::new(q)?;budget.memory(q)?;
 let examples=q["examples"].as_array().filter(|v|v.len()>=2&&v.len()<=32).ok_or("E_EVIDENCE: at least two distinct original fixed programs required")?;
 let mut roots=BTreeSet::new();let mut digests=BTreeSet::new();let mut witnesses=vec![];let mut support=vec![];
 for item in examples{let root=nonempty(item,"sourceRoot")?;if !roots.insert(root.clone()){return Err("E_PROVENANCE: duplicate acquisition source root".into());}
  let before=item["beforeProgram"].clone();let after=item["afterProgram"].clone();let bd=digest("control.engineering.source",&before)?;let ad=digest("control.engineering.source",&after)?;
  if !digests.insert(bd.clone())||!digests.insert(ad.clone()){return Err("E_PROVENANCE: repeated original or corrected source program".into());}
  let paths=ancestry(&before,&after)?;let evidence=cases(&item["cases"],&mut roots,&mut BTreeSet::new())?;
  let (actual,qualified)=evaluate_pair(&before,&after,&evidence,&mut budget,cancel)?;
  if !qualified{return Ok(json!({"state":"acquisition-evidence-rejected","sourceRoot":root,"actualEvidence":actual,"receipt":budget.receipt(),"activationAuthorized":false,"publicationAuthorized":false}));}
  support.push(json!({"sourceRoot":root,"beforeDigest":bd,"afterDigest":ad,"actualEvidence":actual}));witnesses.push(Witness{root,before,after,cases:evidence,paths});
 }
 // Search the same minimal changed expression and its enclosing lexical
 // structures across projects. Prefer one additional common parent context
 // when it is available; avoid a rule that needlessly captures an entire
 // unrelated program or silently guesses an output-only parameter.
 let max=witnesses.iter().map(|w|w.paths.len()).min().unwrap_or(0).min(3);
 let mut chosen=None;
 for level in (0..max).rev(){
  let before=witnesses.iter().map(|w|w.before.pointer(&w.paths[level]).unwrap()).collect::<Vec<_>>();let after=witnesses.iter().map(|w|w.after.pointer(&w.paths[level]).unwrap()).collect::<Vec<_>>();
  let Some(op)=before[0]["op"].as_str()else{continue;};if before.iter().any(|v|v["op"]!=op){continue;}
  let mut h=vec![];let Ok(a)=pattern(&before,&mut h,false,None)else{continue;};let Ok(b)=pattern(&after,&mut h,true,None)else{continue;};
  let mut valid=h.len()>0&&a!=b;for i in 0..witnesses.len(){let mut bindings=BTreeMap::new();valid&=bind(&a,before[i],&mut bindings)&&instantiate(&b,&bindings).is_ok_and(|v|v==*after[i]);}
  if valid{chosen=Some((a,b,h.len(),op.to_owned(),level));break;}
 }
 let Some((before,after,hole_count,root_operation,context_levels))=chosen else{return Ok(json!({"state":"no-transferable-structural-change","actualSupport":support,"receipt":budget.receipt(),"activationAuthorized":false,"publicationAuthorized":false}));};
 for (i,w) in witnesses.iter().enumerate(){support[i]["minimalChangedExpression"]=json!(w.paths[0]);support[i]["learnedContextExpression"]=json!(w.paths[context_levels]);support[i]["declaredCaseCount"]=json!(w.cases.len());debug_assert_eq!(support[i]["sourceRoot"],w.root);}
 let rule=Rule{schema:SCHEMA.into(),before,after,hole_count,root_operation,source_roots:roots,program_digests:digests,support,context_levels};verify_rule(&rule)?;let body=encode(&rule)?;let seal=digest(DOMAIN,&body)?;budget.memory(&body)?;
 Ok(json!({"state":"candidate-transfer-rule-acquired","rule":{"body":body,"digest":seal},"receipt":budget.receipt(),"crossProjectBehavioralEvidence":true,"sourceIdentityAuthenticated":false,"independentGeneralizationQualified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}

/// Construct every structurally compatible isolated edit before inspecting
/// target labels; select using one partition and freeze the unique candidate
/// before any held-out evaluation. All original source remains unchanged.
pub(super) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut budget=Budget::new(q)?;budget.memory(q)?;
 let sealed=&q["rule"];if sealed["digest"]!=digest(DOMAIN,&sealed["body"])?{return Err("E_INTEGRITY: acquired source transformation identity changed".into());}
 let rule:Rule=serde_json::from_value(sealed["body"].clone()).map_err(|e|format!("E_TYPE: acquired transfer rule: {e}"))?;verify_rule(&rule)?;
 let root=nonempty(q,"targetSourceRoot")?;let program=&q["targetProgram"];analysis::pure_closed(program)?;let original_digest=digest("control.engineering.source",program)?;
 let mut roots=rule.source_roots.clone();if !roots.insert(root.clone())||rule.program_digests.contains(&original_digest){return Err("E_PROVENANCE: target source is not disjoint from acquisition".into());}
 let (nodes,_)=analysis::inspect_nodes(program,None)?;let mut candidates=BTreeMap::<String,(String,Value)>::new();let mut matched=0usize;
 for node in nodes{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source transfer".into());}if node.operation!=rule.root_operation{continue;}budget.spend(1,0)?;
  let Some(source)=program.pointer(&node.path)else{continue;};let mut bindings=BTreeMap::new();if !bind(&rule.before,source,&mut bindings){continue;}matched+=1;
  let replacement=instantiate(&rule.after,&bindings)?;if replacement==*source{continue;}let mut candidate=program.clone();*candidate.pointer_mut(&node.path).ok_or("E_INVARIANT: original source span changed")?=replacement;
  if analysis::pure_closed(&candidate).is_err(){continue;}let pin=digest("control.engineering.source",&candidate)?;candidates.entry(pin).or_insert((node.path,candidate));
  if candidates.len()>128{return Err("E_RESOURCE: too many structurally compatible isolated transfer sites; narrower original source scope required".into());}
 }
 budget.memory(&json!(candidates))?;
 let mut inputs=BTreeSet::new();let selection=cases(&q["selectionCases"],&mut roots,&mut inputs)?;let evaluation=cases(&q["evaluationCases"],&mut roots,&mut inputs)?;
 let candidate_pins=candidates.keys().cloned().collect::<Vec<_>>();let candidate_set_digest=digest("control.engineering.transfer-candidate-set",&json!(candidate_pins))?;
 let mut inspected=vec![];let mut admitted=vec![];
 for (pin,(path,candidate)) in candidates{match evaluate_pair(program,&candidate,&selection,&mut budget,cancel){
  Ok((observed,passed))=>{inspected.push(json!({"candidateDigest":pin,"sourcePath":path,"passedSelection":passed,"actualSelection":observed}));if passed{admitted.push((pin,path,candidate));}},
  Err(error)if error.starts_with("E_EXECUTION:")=>inspected.push(json!({"candidateDigest":pin,"sourcePath":path,"passedSelection":false,"candidateExecutionBlocker":error})),
  Err(error)=>return Err(error)
 }}
 if admitted.len()!=1{return Ok(json!({"state":if admitted.is_empty(){"no-transfer-candidate-qualified"}else{"ambiguous-transfer-sites"},"structuralMatches":matched,"candidateSetDigest":candidate_set_digest,"selection":inspected,"heldoutInspected":false,"receipt":budget.receipt(),"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 let (pin,path,candidate)=admitted.pop().unwrap();let (heldout,passed)=evaluate_pair(program,&candidate,&evaluation,&mut budget,cancel)?;
 Ok(json!({"state":if passed{"source-transfer-candidate-heldout-verified"}else{"heldout-transfer-rejected"},"structuralMatches":matched,"candidateSetDigest":candidate_set_digest,"candidateSetFrozenBeforeSelection":true,"candidateFrozenBeforeHeldout":true,"ruleDigest":sealed["digest"],"targetSourceRoot":root,"originalProgramDigest":original_digest,"candidateProgramDigest":pin,"candidateProgram":candidate,"editedSourcePath":path,"selection":inspected,"actualHeldout":heldout,"heldoutPassed":passed,"receipt":budget.receipt(),"sourceIdentityAuthenticated":false,"independentGeneralizationQualified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"originalSnapshotModified":false}))
}

/// Shared label-free structural edit extraction for coordinated learned
/// mechanisms. Both this and single-rule transfer use the same validated
/// pattern binding and replacement instantiation machinery.
pub(super) fn structural_edits(sealed:&Value,program:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if sealed["digest"]!=digest(DOMAIN,&sealed["body"])?{return Err("E_INTEGRITY: acquired source transformation identity changed".into());}
 let rule:Rule=serde_json::from_value(sealed["body"].clone()).map_err(|e|format!("E_TYPE: acquired transfer rule: {e}"))?;verify_rule(&rule)?;
 let (nodes,_)=analysis::inspect_nodes(program,None)?;let mut out=vec![];
 for node in nodes{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native structural transfer extraction".into());}if node.operation!=rule.root_operation{continue;}budget.spend(1,0)?;
  let Some(source)=program.pointer(&node.path)else{continue;};let mut bindings=BTreeMap::new();if !bind(&rule.before,source,&mut bindings){continue;}
  let replacement=instantiate(&rule.after,&bindings)?;if replacement==*source{continue;}
  out.push(json!({"path":node.path,"before":source,"after":replacement,"ruleDigest":sealed["digest"],"rootOperation":rule.root_operation}));
 }
 Ok(out)
}
/// Unqualified structural component of a more complex joint mechanism. This
/// is deliberately NOT a sealed independent rule: only the enclosing joint
/// cross-project evidence can authorize it as a candidate construction.
pub(super) fn joint_pattern(before:&[Value],after:&[Value])->Result<Value,String>{
 if before.len()<2||before.len()!=after.len(){return Err("E_EVIDENCE: distinct source component pairs required".into());}let op=nonempty(&before[0],"op")?;if before.iter().any(|v|v["op"]!=op){return Err("E_EVIDENCE: inconsistent original component operation".into());}
 let mut holes=vec![];let a=pattern(&before.iter().collect::<Vec<_>>(),&mut holes,false,None)?;let b=pattern(&after.iter().collect::<Vec<_>>(),&mut holes,true,None)?;
 if holes.is_empty()||a==b{return Err("E_EVIDENCE: jointly learned component has no transferable source variation".into());}
 for (x,y) in before.iter().zip(after){let mut bindings=BTreeMap::new();if !bind(&a,x,&mut bindings)||instantiate(&b,&bindings)?!=*y{return Err("E_EVIDENCE: learned structural component does not reconstruct original observed replacement".into());}}
 let body=json!({"schema":"asterion.control.joint-source-pattern/1","before":encode(&a)?,"after":encode(&b)?,"holeCount":holes.len(),"rootOperation":op});Ok(json!({"digest":digest("control.engineering.joint-source-pattern",&body)?,"body":body,"independentRuleQualified":false}))
}
pub(super) fn joint_edits(sealed:&Value,program:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let body=&sealed["body"];if body["schema"]!="asterion.control.joint-source-pattern/1"||sealed["digest"]!=digest("control.engineering.joint-source-pattern",body)?||sealed["independentRuleQualified"]!=false{return Err("E_INTEGRITY: unqualified joint source component".into());}
 let a:Pattern=serde_json::from_value(body["before"].clone()).map_err(|e|format!("E_TYPE: joint source pattern {e}"))?;let b:Pattern=serde_json::from_value(body["after"].clone()).map_err(|e|format!("E_TYPE: joint source pattern {e}"))?;
 let mut ah=BTreeMap::new();let mut bh=BTreeMap::new();let(mut ac,mut bc)=(0,0);holes_of(&a,&mut ah,&mut ac)?;holes_of(&b,&mut bh,&mut bc)?;
 if ah.is_empty()||ah.len() as u64!=body["holeCount"].as_u64().unwrap_or(0)||ah.keys().copied().ne(0..ah.len())||bh.iter().any(|(i,s)|ah.get(i)!=Some(s))||ac==0||bc==0||a==b{return Err("E_EVIDENCE: invalid shared structural component".into());}
 let op=nonempty(body,"rootOperation")?;let (nodes,_)=analysis::inspect_nodes(program,None)?;let mut result=vec![];
 for node in nodes{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint source pattern extraction".into());}if node.operation!=op{continue;}budget.spend(1,0)?;let Some(source)=program.pointer(&node.path)else{continue;};let mut bindings=BTreeMap::new();if bind(&a,source,&mut bindings){let replacement=instantiate(&b,&bindings)?;if replacement!=*source{result.push(json!({"path":node.path,"before":source,"after":replacement,"componentDigest":sealed["digest"]}));}}}Ok(result)
}
