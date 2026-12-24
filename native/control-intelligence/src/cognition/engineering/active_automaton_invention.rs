//! Active invention of a deterministic observable interaction machine from
//! an exact unfamiliar owned executable. Observation-table closure and
//! consistency discover control topology; generated counterexamples refine
//! it. No original state names, transition rules, or product domains are read.
use super::{analysis,digest,program,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
type Word=Vec<usize>;type Trace=Vec<Value>;type Row=Vec<Trace>;
fn ptr(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn unptr(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn paths(x:&Value,p:&str,out:&mut BTreeSet<String>){match x{Value::Array(_)=>{out.insert(p.into());},Value::Object(m)=>for(k,v)in m{paths(v,&format!("{p}/{}",ptr(k)),out);},_=>{}}}
fn scalar_kind(v:&Value)->Option<&'static str>{if v.is_string(){Some("string")}else if v.is_boolean(){Some("boolean")}else if v.as_i64().is_some(){Some("integer")}else{None}}
fn put(x:&mut Value,path:&str,v:Value)->Result<(),String>{if path.is_empty(){*x=v;return Ok(());}*x.pointer_mut(path).ok_or("E_EVIDENCE: original action path absent")?=v;Ok(())}
fn trace_at(output:&Value,path:&str)->Result<Trace,String>{
 let mut node=output;for key in path.trim_start_matches('/').split('/').filter(|_|!path.is_empty()){
  if node.as_object().is_none_or(|m|m.len()!=1){return Err("E_TYPE: observable trace must be the full source result or its sole record envelope".into());}
  node=node.get(unptr(key)).ok_or("E_EVIDENCE: original observable trace path changed")?;
 }
 node.as_array().cloned().ok_or("E_TYPE: observable source result must be a sequence".into())
}
fn wrap_trace(trace:Value,path:&str)->Value{if path.is_empty(){return trace;}path.trim_start_matches('/').split('/').rev().fold(trace,|v,k|json!(BTreeMap::from([(unptr(k),v)])))}
#[derive(Clone)]
struct Interface{input_path:String,output_path:String,baseline:Value,alphabet:Vec<Value>}
fn infer(observations:&[Value])->Result<Interface,String>{
 if observations.len()<2||observations.len()>64{return Err("E_EVIDENCE: 2 to 64 original behavioral traces required".into());}
 let first=&observations[0];let mut inputs=BTreeSet::new();let mut outputs=BTreeSet::new();paths(&first["input"],"", &mut inputs);paths(&first["expected"],"", &mut outputs);
 let mut fits=vec![];
 for ip in inputs{if ip.is_empty(){continue;}let mut alphabet=BTreeMap::new();let mut kinds=BTreeSet::new();let mut baseline=first["input"].clone();if put(&mut baseline,&ip,json!([])).is_err()||!baseline.is_object(){continue;}
  let mut good=true;for row in observations{
   let Some(actions)=row["input"].pointer(&ip).and_then(Value::as_array)else{good=false;break;};let mut other=row["input"].clone();if put(&mut other,&ip,json!([])).is_err()||other!=baseline{good=false;break;}
   for a in actions{let Some(k)=scalar_kind(a)else{good=false;break;};kinds.insert(k);alphabet.insert(a.to_string(),a.clone());}
  }
  if !good||kinds.len()!=1||!(2..=20).contains(&alphabet.len()){continue;}
  for op in &outputs{if observations.iter().all(|row|trace_at(&row["expected"],op).ok().zip(row["input"].pointer(&ip).and_then(Value::as_array)).is_some_and(|(t,a)|t.len()==a.len())){
   fits.push(Interface{input_path:ip.clone(),output_path:op.clone(),baseline:baseline.clone(),alphabet:alphabet.values().cloned().collect()});
  }}
 }
 if fits.len()!=1{return Err("E_EVIDENCE: no unique source-observed action sequence and causal output trace interface".into());}Ok(fits.remove(0))
}
struct Oracle<'a>{source:&'a Value,interface:Interface,grant:Value,cancel:&'a AtomicBool,cache:BTreeMap<Word,Trace>,queries:usize,budget:usize,max_word:usize,native_steps:u64,cache_bytes:u64}
impl Oracle<'_>{
 fn input(&self,word:&[usize])->Result<Value,String>{let mut input=self.interface.baseline.clone();let events=word.iter().map(|i|self.interface.alphabet.get(*i).cloned().ok_or("E_TYPE: unknown action alphabet index")).collect::<Result<Vec<_>,_>>()?;put(&mut input,&self.interface.input_path,json!(events))?;Ok(input)}
 fn word(&self,actions:&[Value])->Result<Word,String>{actions.iter().map(|a|self.interface.alphabet.iter().position(|v|v==a).ok_or("E_EVIDENCE: original action outside observed alphabet".into())).collect()}
 fn query(&mut self,word:&[usize])->Result<Trace,String>{
  if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: active automata invention".into());}
  if let Some(trace)=self.cache.get(word){return Ok(trace.clone());}
  if self.queries>=self.budget||word.len()>self.max_word{return Err("E_RESOURCE: source membership query budget or word extent".into());}
  let input=self.input(word)?;let result=crate::cognition::continuation::run(self.source,&input,&self.grant,self.cancel)?;
  self.queries+=1;self.native_steps=self.native_steps.saturating_add(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0));
  if result["state"]!="completed"{return Err("E_EVIDENCE: exact original source membership query did not execute to completion".into());}
  let trace=trace_at(&result["result"],&self.interface.output_path)?;if trace.len()!=word.len(){return Err("E_EVIDENCE: source does not return one observation per input action".into());}
  // Causality is necessary for a Mealy model. A later action may never
  // retroactively alter an already observed original prefix.
  for end in 0..word.len(){if let Some(previous)=self.cache.get(&word[..end]){if previous.as_slice()!=&trace[..end]{return Err("E_EVIDENCE: source behavior is not prefix causal".into());}}}
  for (candidate,seen)in self.cache.range(word.to_vec()..).take_while(|(k,_)|k.starts_with(word)){if candidate.len()>word.len()&&seen[..word.len()]!=trace[..]{return Err("E_EVIDENCE: source behavior is not prefix causal".into());}}
  let bytes=resident_bytes(&json!(trace))?.saturating_add(word.len()as u64*16+128);
  self.cache_bytes=self.cache_bytes.checked_add(bytes).ok_or("E_RESOURCE: source observation cache extent")?;
  if self.cache_bytes.saturating_mul(2)>self.grant["memoryBytes"].as_u64().unwrap_or(128<<20)/2{return Err("E_RESOURCE: active observation cache memory grant".into());}
  self.cache.insert(word.to_vec(),trace.clone());Ok(trace)
 }
 fn row(&mut self,prefix:&[usize],experiments:&[Word])->Result<Row,String>{
  experiments.iter().map(|suffix|{let mut full=prefix.to_vec();full.extend(suffix);let result=self.query(&full)?;Ok(result[prefix.len()..].to_vec())}).collect()
 }
}
#[derive(Clone)]
struct Transition{from:usize,action:usize,to:usize,output:Value}
#[derive(Clone)]
struct Machine{states:Vec<Word>,transitions:Vec<Transition>}
impl Machine{
 fn simulate(&self,word:&[usize])->Result<Trace,String>{let mut at=0;let mut output=vec![];for symbol in word{let t=self.transitions.iter().find(|r|r.from==at&&r.action==*symbol).ok_or("E_INVARIANT: learned transition missing")?;at=t.to;output.push(t.output.clone());}Ok(output)}
}
fn close_table(oracle:&mut Oracle<'_>,access:&mut Vec<Word>,experiments:&mut Vec<Word>,max_states:usize)->Result<Machine,String>{
 loop{
  if access.len()>512||experiments.len()>128{return Err("E_RESOURCE: active observation table extent".into());}
  let rows=access.iter().map(|p|oracle.row(p,experiments)).collect::<Result<Vec<_>,_>>()?;
  let mut distinct=vec![];for (i,r)in rows.iter().enumerate(){if !distinct.iter().any(|j: &usize|rows[*j]==*r){distinct.push(i);}}
  if distinct.len()>max_states{return Err("E_RESOURCE: learned control topology exceeds granted states".into());}
  let alphabet=oracle.interface.alphabet.len();let mut extension=None;
  'closed:for p in access.iter(){for action in 0..alphabet{let mut q=p.clone();q.push(action);let row=oracle.row(&q,experiments)?;
    if !rows.contains(&row){extension=Some(q);break 'closed;}
  }}
  if let Some(p)=extension{access.push(p);continue;}
  let mut discrimination=None;
  'consistent:for i in 0..access.len(){for j in i+1..access.len(){if rows[i]!=rows[j]{continue;}for action in 0..alphabet{
    let mut a=access[i].clone();a.push(action);let mut b=access[j].clone();b.push(action);let ra=oracle.row(&a,experiments)?;let rb=oracle.row(&b,experiments)?;
    if let Some(k)=ra.iter().zip(&rb).position(|(a,b)|a!=b){let mut e=vec![action];e.extend(&experiments[k]);if experiments.contains(&e){return Err("E_INVARIANT: existing experiment failed consistency".into());}discrimination=Some(e);break 'consistent;}
  }}}
  if let Some(e)=discrimination{experiments.push(e);continue;}
  let states=distinct.iter().map(|i|access[*i].clone()).collect::<Vec<_>>();let mut transitions=vec![];
  for (i,p)in states.iter().enumerate(){for action in 0..alphabet{let mut next=p.clone();next.push(action);let trace=oracle.query(&next)?;let row=oracle.row(&next,experiments)?;
    let target=distinct.iter().position(|j|rows[*j]==row).ok_or("E_INVARIANT: open learned table")?;transitions.push(Transition{from:i,action,to:target,output:trace.last().cloned().ok_or("E_INVARIANT: original action observation absent")?});
  }}
  return Ok(Machine{states,transitions});
 }
}
fn validation_words(machine:&Machine,alphabet:usize,round:usize,walks:usize,max_word:usize)->Vec<Word>{
 let mut words=BTreeSet::new();for a in 0..alphabet{for b in 0..alphabet{words.insert(vec![a,b]);}}
 for state in &machine.states{for a in 0..alphabet{let mut prefix=state.clone();prefix.push(a);prefix.push((a+round+1)%alphabet);if prefix.len()<=max_word{words.insert(prefix);}}}
 let mut random=0x9e3779b97f4a7c15u64.wrapping_add(round as u64*7919);for i in 0..walks{
  let length=(6+i%23).min(max_word);let mut word=Vec::new();for _ in 0..length{random=random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);word.push(((random>>32)as usize)%alphabet);}words.insert(word);
 }
 words.into_iter().collect()
}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn g(base:Value,k:&str)->Value{json!({"op":"get","value":base,"path":format!("/{}",ptr(k))})}
fn eq(a:Value,b:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,b]})}
fn rec(fields:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn input_guards(base:&Value,target:&str,path:&str,out:&mut Vec<Value>){
 if path==target{return;}if !target.starts_with(&(path.to_owned()+"/"))&&!path.is_empty(){out.push(eq(json!({"op":"input","path":path}),c(base.clone())));return;}
 if let Some(m)=base.as_object(){for(k,v)in m{input_guards(v,target,&format!("{path}/{}",ptr(k)),out);}}
}
fn lower(machine:&Machine,interface:&Interface)->Result<Value,String>{
 let transitions=machine.transitions.iter().map(|t|json!({"state":t.from,"action":interface.alphabet[t.action],"next":t.to,"output":t.output})).collect::<Vec<_>>();
 let matched=json!({"op":"filter","value":c(json!(transitions)),"itemName":"edge","indexName":"edge_index","body":{"op":"and","items":[eq(g(v("edge"),"state"),g(v("acc"),"state")),eq(g(v("edge"),"action"),v("symbol"))]}});
 let next=rec(vec![("state",g(v("selected"),"next")),("trace",json!({"op":"concat","args":[g(v("acc"),"trace"),{"op":"array","items":[g(v("selected"),"output")]}]}))]);
 let selected=json!({"op":"at","value":v("matching"),"key":c(json!(0))});
 let step=json!({"op":"let","bindings":[{"name":"matching","value":matched}],"body":{"op":"assert","condition":eq(json!({"op":"length","value":v("matching")}),c(json!(1))),"code":"E_UNOBSERVED_ACTION","value":{"op":"let","bindings":[{"name":"selected","value":selected}],"body":next}}});
 let folded=json!({"op":"fold","value":{"op":"input","path":interface.input_path},"initial":c(json!({"state":0,"trace":[]})),"itemName":"symbol","indexName":"symbol_index","accumulatorName":"acc","body":step});
 let mut body=g(folded,"trace");for key in interface.output_path.trim_start_matches('/').split('/').filter(|_|!interface.output_path.is_empty()).rev(){body=json!({"op":"record","fields":BTreeMap::from([(unptr(key),body)])});}
 let mut guards=vec![];input_guards(&interface.baseline,&interface.input_path,"",&mut guards);if !guards.is_empty(){body=json!({"op":"assert","condition":{"op":"and","items":guards},"code":"E_UNOBSERVED_SOURCE_CONTEXT","value":body});}
 let p=program(body,&BTreeMap::new());analysis::pure_closed(&p)?;Ok(p)
}
fn python_source(p:&Value,base:&Value)->Result<String,String>{
 let params=base.as_object().ok_or("E_TYPE: source original record parameters")?.keys().cloned().collect::<Vec<_>>();
 if params.iter().any(|k|k.is_empty()||!k.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')||!k.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')){return Err("E_TYPE: source parameter requires a language binding".into());}
 let (expr,prelude)=super::python_backend::compile("",&json!({"parameters":params}),p)?;
 let mut arg="_original_input".to_owned();while params.contains(&arg){arg.push('_');}
 let assignments=params.iter().map(|k|format!("    {k} = {arg}.get({})\n",serde_json::to_string(k).unwrap())).collect::<String>();
 Ok(format!("{prelude}\ndef solve({arg}):\n{assignments}    return {expr}\n"))
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().ok_or("E_TYPE: active source interaction objective")?;let source_root=q["sourceRoot"].as_str().ok_or("E_TYPE: active source provenance")?;
 let source=&q["sourceProgram"];analysis::pure_closed(source)?;let source_pin=digest("control.target-source-program",source)?;if q.get("sourceProgramDigest").is_some()&&q["sourceProgramDigest"]!=source_pin{return Err("E_EVIDENCE: exact source program changed".into());}
 let observations=q["observations"].as_array().ok_or("E_EVIDENCE: original source traces missing")?;let interface=infer(observations)?;
 let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
 let available=memory.checked_sub(resident_bytes(q)?.saturating_mul(2)).filter(|n|*n>=8<<20).ok_or("E_RESOURCE: active source observations")?;grant["memoryBytes"]=json!(available);
 let budget=q["queryBudget"].as_u64().unwrap_or(2400).min(10000)as usize;let max_states=q["maxStates"].as_u64().unwrap_or(32).min(64)as usize;
 let max_word=q["maxWordLength"].as_u64().unwrap_or(64).min(128)as usize;let walks=q["validationWalks"].as_u64().unwrap_or(80).min(240)as usize;
 if budget<64||max_states<2||max_word<8||walks<16{return Err("E_RESOURCE: insufficient explicit active synthesis extent".into());}
 let mut oracle=Oracle{source,interface:interface.clone(),grant:grant.clone(),cancel,cache:BTreeMap::new(),queries:0,budget,max_word,native_steps:0,cache_bytes:0};
 let mut seed_words=vec![];
 for observation in observations{let actions=observation["input"].pointer(&interface.input_path).and_then(Value::as_array).ok_or("E_EVIDENCE: original action sample")?;let word=oracle.word(actions)?;
  if oracle.query(&word)?!=trace_at(&observation["expected"],&interface.output_path)?{return Err("E_EVIDENCE: original independently supplied source observation contradicted actual source".into());}
  if !seed_words.contains(&word){seed_words.push(word);}
 }
 let mut access=vec![vec![]];let mut experiments=(0..interface.alphabet.len()).map(|i|vec![i]).collect::<Vec<_>>();let mut counterexamples=vec![];let mut heldout=Vec::<(Word,Trace)>::new();let mut final_machine=None;
 for round in 0..16{
  let machine=close_table(&mut oracle,&mut access,&mut experiments,max_states)?;let mut discrepancy=None;let mut tested=vec![];
  for word in seed_words.iter().cloned().chain(validation_words(&machine,interface.alphabet.len(),round,walks,max_word)){
   let novel=!oracle.cache.contains_key(&word);let expected=oracle.query(&word)?;let actual=machine.simulate(&word)?;
   if expected!=actual{discrepancy=Some((word,expected,actual));break;}if novel{tested.push((word,expected));}
  }
  if let Some((word,expected,actual))=discrepancy{
   counterexamples.push(json!({"actions":word.iter().map(|i|&interface.alphabet[*i]).collect::<Vec<_>>(),"source":expected,"candidate":actual}));
   for end in 0..=word.len(){let prefix=word[..end].to_vec();if !access.contains(&prefix){access.push(prefix);}}continue;
  }
  heldout=tested;if heldout.len()<8{return Err("E_EVIDENCE: insufficient distinct generated source holdout traces".into());}final_machine=Some(machine);break;
 }
 let machine=final_machine.ok_or("E_EVIDENCE: active machine counterexamples remain unresolved")?;let p=lower(&machine,&interface)?;let mut evaluations=vec![];
 let topology=json!({"states":machine.states.iter().enumerate().map(|(i,w)|json!({"id":i,"accessActions":w.iter().map(|a|&interface.alphabet[*a]).collect::<Vec<_>>()})).collect::<Vec<_>>(),"transitions":machine.transitions.iter().map(|t|json!({"from":t.from,"action":interface.alphabet[t.action],"to":t.to,"output":t.output})).collect::<Vec<_>>(),"alphabet":interface.alphabet,"discriminatingSuffixes":experiments.iter().map(|w|w.iter().map(|i|&interface.alphabet[*i]).collect::<Vec<_>>()).collect::<Vec<_>>()});
 // Re-run generated independent implementation, rather than only testing
 // the learner's internal table simulator against the original source.
 for (word,trace)in heldout.iter().take(24){let input=oracle.input(word)?;let expected=wrap_trace(json!(trace),&interface.output_path);let run=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;
  if run["state"]!="completed"||run["result"]!=expected{return Ok(json!({"state":"native-active-automaton-verification-unresolved","complete":false,"originalObjective":objective,"sourceRoot":source_root,"sourceProgramDigest":source_pin,"candidateProgram":p,"learnedTopology":topology,"sourceMembershipQueries":oracle.queries,"counterexamples":counterexamples,"verifiedGeneratedCasesBeforeBlocker":evaluations,"witness":{"input":input,"expected":expected,"native":run},"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
  evaluations.push(json!({"input":input,"expected":expected,"actual":run["result"],"matched":true,"independentlyAuthored":false,"origin":"generated source-oracle holdout"}));
 }
 let pin=digest("control.target-source-program",&p)?;let mut files=vec![];let py=python_source(&p,&interface.baseline)?;files.push(json!({"path":"source_program.py","source":py,"sha256":asterion_store::persistence::hash(py.as_bytes()),"language":"python"}));
 for language in ["java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}

 let source=serde_json::to_string_pretty(&topology).map_err(|e|e.to_string())?;files.push(json!({"path":"interaction-topology.json","source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":"json"}));
 let contract=json!({"schema":"asterion.control.active-automaton-contract/1","complete":true,"sourceProgramDigest":source_pin,"sourceActionPath":interface.input_path,"observableTracePath":interface.output_path,"originalFixedContext":interface.baseline,"observedAlphabet":interface.alphabet,"behavioralContract":"deterministic prefix-causal finite action/output protocol; learned states are observational equivalence classes, not copied source state definitions","boundedEquivalenceOnly":true,"unknownActionsRejected":true,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let result=json!({"schema":"asterion.control.native-active-automaton/1","state":"native-active-automaton-source-proposed","originalObjective":objective,"sourceRoot":source_root,"contract":contract,"sourceProgramDigest":source_pin,"mechanismDigest":pin,"program":p,"complete":true,"objectiveComplete":false,"learnedTopology":topology,"prospectiveEvaluation":evaluations,"generatedFiles":files,"sourceMembershipQueries":oracle.queries,"sourceNativeSteps":oracle.native_steps,"originalObservationCount":observations.len(),"generatedHoldoutTraceCount":heldout.len(),"counterexamples":counterexamples,"originalSourceStateDefinitionsReadForTopology":false,"domainSpecificTransitionGeneratorUsed":false,"unboundedEquivalenceProven":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if resident_bytes(&result)?.saturating_mul(2)>available{return Err("E_RESOURCE: learned protocol retention".into());}Ok(result)
}

/// Reconstruct the exact learned native program from its retained topology
/// before another reasoning mechanism may use that topology as executable
/// knowledge. No original source definitions are inspected.
pub(super) fn verified_topology(candidate:&Value)->Result<Value,String>{
 let topology=&candidate["learnedTopology"];let contract=&candidate["contract"];
 if candidate["complete"]!=true||candidate["externalEffectsAuthorized"]!=false||candidate["publicationAuthorized"]!=false||contract["schema"]!="asterion.control.active-automaton-contract/1"||candidate["unboundedEquivalenceProven"]!=false{return Err("E_EVIDENCE: exact qualified learned interaction candidate required".into());}
 let alphabet=topology["alphabet"].as_array().cloned().ok_or("E_TYPE: learned alphabet")?;
 if alphabet!=contract["observedAlphabet"].as_array().cloned().unwrap_or_default()||alphabet.len()<2||alphabet.len()>20{return Err("E_EVIDENCE: learned action alphabet changed".into());}
 let interface=Interface{input_path:contract["sourceActionPath"].as_str().ok_or("E_TYPE: action path")?.into(),output_path:contract["observableTracePath"].as_str().ok_or("E_TYPE: output path")?.into(),baseline:contract["originalFixedContext"].clone(),alphabet};
 let word=|row:&Value|->Result<Word,String>{row.as_array().ok_or("E_TYPE: learned access actions")?.iter().map(|a|interface.alphabet.iter().position(|v|v==a).ok_or("E_TYPE: unknown learned access action".into())).collect()};
 let mut states=vec![];for(i,row)in topology["states"].as_array().ok_or("E_TYPE: learned state list")?.iter().enumerate(){if row["id"]!=i{return Err("E_EVIDENCE: learned state order changed".into());}states.push(word(&row["accessActions"])?);}
 if states.is_empty()||states.len()>64||!states[0].is_empty(){return Err("E_TYPE: learned state extent".into());}
 let mut transitions=vec![];let mut unique=BTreeSet::new();for row in topology["transitions"].as_array().ok_or("E_TYPE: learned transition list")?{let from=row["from"].as_u64().ok_or("E_TYPE: learned state")?as usize;let to=row["to"].as_u64().ok_or("E_TYPE: learned state")?as usize;let action=interface.alphabet.iter().position(|a|a==&row["action"]).ok_or("E_TYPE: learned edge action")?;
  if from>=states.len()||to>=states.len()||!unique.insert((from,action)){return Err("E_EVIDENCE: learned transition graph is not deterministic".into());}transitions.push(Transition{from,to,action,output:row["output"].clone()});}
 if unique.len()!=states.len()*interface.alphabet.len(){return Err("E_EVIDENCE: learned transition graph incomplete".into());}
 let machine=Machine{states,transitions};let rebuilt=lower(&machine,&interface)?;if rebuilt!=candidate["program"]||digest("control.target-source-program",&rebuilt)?!=candidate["mechanismDigest"]{return Err("E_EVIDENCE: learned topology does not reconstruct exact source".into());}
 for(i,word)in machine.states.iter().enumerate(){let mut state=0;for action in word{state=machine.transitions.iter().find(|t|t.from==state&&t.action==*action).ok_or("E_EVIDENCE: missing learned access edge")?.to;}if state!=i{return Err("E_EVIDENCE: learned access sequence changed".into());}}
 Ok(topology.clone())
}
