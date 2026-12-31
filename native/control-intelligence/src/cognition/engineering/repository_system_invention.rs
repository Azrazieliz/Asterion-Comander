//! Invent a compositional public system from original objective examples and
//! separately reviewed original repositories. No caller-picked operators,
//! destination ports, wiring, state role or application engine is admitted.
//! Selected source closures are linked into a new executable program and a
//! standalone multi-file package with typed interface and optional durability.
use super::{analysis,digest,mechanism_linker,mechanism_rust,nonempty,program,source_port_inventory,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]pub(super) struct Example{pub(super) input:Value,pub(super) output:Value,pub(super) span:(usize,usize)}
fn object_end(s:&str,start:usize)->Option<usize>{let mut level=0usize;let mut in_string=false;let mut escape=false;for(i,c)in s[start..].char_indices(){if in_string{if escape{escape=false;}else if c=='\\'{escape=true;}else if c=='"'{in_string=false;}continue;}match c{'"'=>in_string=true,'{'|'['=>level+=1,'}'|']'=>{level=level.checked_sub(1)?;if level==0{return Some(start+i+c.len_utf8());}},_=>{}}}None}
pub(super) fn examples(text:&str)->Result<Vec<Example>,String>{examples_with_grant(text,64<<20,&AtomicBool::new(false))}
pub(super) fn examples_with_grant(text:&str,memory:u64,c:&AtomicBool)->Result<Vec<Example>,String>{let mut rows=vec![];let mut cursor=0;let mut seen=BTreeMap::new();let mut retained=(text.len()as u64).saturating_mul(2);if retained>memory{return Err("E_RESOURCE: original example source extent exceeds current memory grant".into());}while let Some(i)=text[cursor..].find('{'){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source example acquisition".into());}let a=cursor+i;let Some(z)=object_end(text,a)else{break;};let before=text[cursor..a].to_ascii_lowercase();let first:Value=match serde_json::from_str(&text[a..z]){Ok(x)=>x,Err(_)=>{cursor=z;continue;}};
 let Some(j)=text[z..].find('{')else{break;};let b=z+j;let between=text[z..b].to_ascii_lowercase();let Some(end)=object_end(text,b)else{break;};
 if !before.split(|c:char|!c.is_alphabetic()).any(|x|matches!(x,"given"|"input"|"receives"))||!between.split(|c:char|!c.is_alphabetic()).any(|x|matches!(x,"return"|"returns"|"produce"|"produces"|"output"|"yields")){cursor=z;continue;}
 let second:Value=serde_json::from_str(&text[b..end]).map_err(|_|"E_EVIDENCE: objective output record")?;cursor=end;if !first.is_object()||!second.is_object(){return Err("E_TYPE: original system example must be named input/output records".into());}let key=first.to_string();if let Some(old)=seen.get(&key){if old!=&second{return Err("E_EVIDENCE: contradictory original objective examples".into());}continue;}retained=retained.saturating_add(super::resident_bytes(&first)?.saturating_add(super::resident_bytes(&second)?.saturating_mul(2)).saturating_add(key.len()as u64).saturating_add(256));if retained>memory{return Err("E_RESOURCE: retained original system examples exceed current memory grant; renew the source acquisition".into());}seen.insert(key,second.clone());rows.push(Example{input:first,output:second,span:(a,end)});}Ok(rows)}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn fields(v:&Value,p:&str,out:&mut BTreeSet<String>){out.insert(p.into());if let Some(o)=v.as_object(){for(k,v)in o{fields(v,&format!("{p}/{}",escape(k)),out);}}}
pub(super) fn shape(rows:&[Value])->Value{
 if rows.is_empty(){return json!({"kind":"any"});}
 if rows.iter().all(Value::is_object){
  let keys=rows.iter().flat_map(|v|v.as_object().unwrap().keys().cloned()).collect::<BTreeSet<_>>();
  let mut fields=BTreeMap::new();let mut optional=vec![];
  for key in keys{let observed=rows.iter().filter_map(|v|v.get(&key).cloned()).collect::<Vec<_>>();if observed.len()!=rows.len(){optional.push(key.clone());}fields.insert(key,shape(&observed));}
  let mut result=json!({"kind":"record","fields":fields,"additional":false});if !optional.is_empty(){result["optionalFields"]=json!(optional);}return result;
 }
 if rows.iter().all(Value::is_array){let items=rows.iter().flat_map(|x|x.as_array().unwrap().iter().cloned()).collect::<Vec<_>>();return json!({"kind":"array","items":shape(&items)});}
 let scalar=if rows.iter().all(Value::is_string){Some("string")}else if rows.iter().all(Value::is_boolean){Some("boolean")}else if rows.iter().all(|x|x.as_i64().is_some()){Some("integer")}else if rows.iter().all(|x|x.as_u64().is_some()){Some("unsignedInteger")}else if rows.iter().all(Value::is_number){Some("number")}else if rows.iter().all(Value::is_null){Some("null")}else{None};
 if let Some(tag)=scalar{return json!({"kind":tag});}
 // The original value extents contain a finite typed alternative set.
 // Preserve it rather than silently treating a mixed relation tuple or
 // state variant as an unconstrained any-shaped port.
 let mut groups=BTreeMap::<&str,Vec<Value>>::new();for row in rows{let kind=match row{Value::Object(_)=>"record",Value::Array(_)=>"array",Value::String(_)=>"string",Value::Bool(_)=>"boolean",Value::Null=>"null",Value::Number(_)=>"number"};groups.entry(kind).or_default().push(row.clone());}
 let mut options=groups.values().map(|r|shape(r)).collect::<Vec<_>>();options.sort_by_key(Value::to_string);options.dedup();if options.len()==1{options.pop().unwrap()}else{json!({"kind":"union","options":options})}
}
#[derive(Clone)]struct Donor{root:String,symbol:String,language:String,program:Value,names:Vec<(String,Value)>,return_shape:Value,source_binding:Value,link:BTreeMap<String,Value>,entry:String,pin:String}
// A selected composite source operator can carry an exact historically
// retained native stage even where that stage is not a direct production
// in the current grammar. Flatten only actually selected source closure
// identities and evidence; never the old concrete input/output examples.
fn selected_native_experience(donors:&[Donor],selected:&BTreeSet<usize>)->Vec<Value>{
 let mut pending=selected.iter().copied().collect::<Vec<_>>();let mut visited=BTreeSet::new();
 let mut stages=BTreeMap::<(String,String,String),Value>::new();
 while let Some(i)=pending.pop(){if !visited.insert(i){continue;}let d=&donors[i];
  for key in ["originalSourceEvidence","actualAuxiliaryOriginalSourceMechanisms"]{for source in d.source_binding[key].as_array().into_iter().flatten(){if let Some(i)=donors.iter().position(|candidate|source["actualOriginalSourceRoot"]==candidate.root&&source["actualOriginalSourcePort"]==candidate.symbol&&source["actualOriginalProgramDigest"]==candidate.pin){pending.push(i);}}}
  let binding=&d.source_binding;
  let rows=if binding["actualRetainedCapsuleDigest"].is_string(){vec![json!({"actualRetainedCapsuleDigest":binding["actualRetainedCapsuleDigest"],"actualOriginalStage":binding["actualOriginalStage"],"actualOriginalProgramDigest":d.pin,"actualSelectedSourceRoot":d.root,"actualReviewedProjectOriginResultPin":binding["actualReviewedProjectOriginResultPin"],"originalEvidenceSources":binding["originalEvidenceSources"]})]}else{binding["actualInheritedNativeExperienceSourceMechanisms"].as_array().cloned().unwrap_or_default()};
  for row in rows{if let (Some(root),Some(pin),Some(result))=(row["actualSelectedSourceRoot"].as_str(),row["actualOriginalProgramDigest"].as_str(),row["actualReviewedProjectOriginResultPin"].as_str()){stages.entry((root.to_owned(),pin.to_owned(),result.to_owned())).or_insert(row);}}
 }
 stages.into_values().collect()
}
fn donor_input_contract(d:&Donor)->Value{d.source_binding.get("actualOriginalWholeInputShape").cloned().unwrap_or_else(||json!({"kind":"record","fields":d.names.iter().cloned().collect::<BTreeMap<_,_>>(),"additional":false}))}
fn variable_record_contract(shape:&Value)->bool{match shape["kind"].as_str(){Some("record")=>shape["optionalFields"].as_array().is_some_and(|a|!a.is_empty())||shape["fields"].as_object().is_some_and(|o|o.values().any(variable_record_contract)),Some("array")=>variable_record_contract(&shape["items"]),Some("union")=>true,_=>false}}
fn needs_observed_port_guard(d:&Donor)->bool{d.source_binding["actualOriginalWholeInputShape"].is_object()||variable_record_contract(&donor_input_contract(d))||variable_record_contract(&d.return_shape)}
fn source_call(d:&Donor,input:Value)->Result<Value,String>{if needs_observed_port_guard(d){repository_observed_port_guard::call(d,input)}else{Ok(json!({"op":"call","name":d.entry,"args":[input]}))}}
pub(super) fn guarded_original_native_stage(stage:&Value,entry:&str,input:Value)->Result<Value,String>{
 let program_pin=nonempty(stage,"programDigest")?;
 let input_contract=repository_observed_port_guard::native_role_shape(&stage["inputShape"],0)?;
 let output_contract=repository_observed_port_guard::native_role_shape(&stage["outputShape"],0)?;
 repository_observed_port_guard::guarded_call(&program_pin,entry,&input_contract,&output_contract,input)
}
fn source_donor_capacity(q:&Value)->usize{let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);q["grant"]["maxSourceDonorPorts"].as_u64().unwrap_or_else(||memory/(8<<20)).max(1).min(usize::MAX as u64)as usize}
fn acquire(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Donor>,String>{let empty=vec![];let repos=q["reviewedSourceRepositories"].as_array().unwrap_or(&empty);let algorithms=q["reviewedInventedAlgorithms"].as_array().unwrap_or(&empty);let composites=q["reviewedCompositeAbstractions"].as_array().unwrap_or(&empty);if repos.len()+algorithms.len()+composites.len()==0||repos.len()+algorithms.len()+composites.len()>source_donor_capacity(q){return Err("E_SCOPE: independently reviewed original source or invented algorithm components exceed current resource admission".into());}let m=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let mut roots=BTreeSet::new();let mut hashes=BTreeSet::new();let mut ds=vec![];
 for repo in repos{let root=nonempty(repo,"sourceRoot")?;if !roots.insert(root.clone())||root==q["sourceRoot"].as_str().unwrap_or(""){return Err("E_PROVENANCE: duplicate donor or target source identity".into());}let snap=&repo["snapshot"];for f in snap["files"].as_array().ok_or("E_SCOPE: exact source unit inventory")?{let text=f["source"].as_str().ok_or("E_SCOPE: original source bytes")?;let hash=asterion_store::persistence::hash(text.as_bytes());if f.get("sha256").is_some()&&f["sha256"]!=hash||!hashes.insert(hash){return Err("E_PROVENANCE: duplicate or substituted original repository source bytes".into());}}
 for declaration in source_port_inventory::declarations(snap,&q["grant"],b,c)?{let name=declaration.name.clone();let language=declaration.language.clone();let linked=source_port_inventory::link(snap,&declaration,&q["grant"],b,c);
 let (p,declared,mut source_binding)=match linked{
  Ok(x)=>(x.program,x.signature,x.actual_source_binding),
  Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),
  Err(_)=>{let Some(recovery)=q["qualifiedRecoveredSourcePorts"].as_array().into_iter().flatten().find(|r|r["body"]["targetSourceRoot"]==root&&r["body"]["targetPublicPort"]==name)else{continue;};
   let (p,sig)=super::source_failure_evolution::reopen(recovery,&q["reviewedSourceRepositories"],&root,&name,&q["grant"],b,c)?;(p,sig,json!({"isolatedRecoveredSourcePortDigest":recovery["digest"],"originalSourceDeclaration":declaration.entry}))}
 };analysis::pure_closed(&p)?;let signature=&declared["inputProjection"];source_projection::validate(signature)?;let Some(args)=signature["shape"]["fields"].as_object()else{continue;};if signature["shape"]["optionalFields"].as_array().is_some_and(|a|!a.is_empty()){source_binding["actualOriginalWholeInputShape"]=signature["shape"].clone();}
 let return_shape=declared["returnProjection"]["shape"].clone();source_projection::matches_value_shape(&return_shape,&Value::Null)?;
 let pin=digest("control.target-source-program",&p)?;let(link,entry)=mechanism_linker::link(&p,&format!("new-system:{root}:{name}"))?;ds.push(Donor{root:root.clone(),symbol:name,language,program:p,names:args.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),return_shape,source_binding,link,entry,pin});if ds.len()>source_donor_capacity(q){return Err("E_RESOURCE: bounded independently inventoried donor ports exceeded".into());}}
 }
 for row in algorithms{let component=super::inferred_algorithm_component::acquire(row,b,c)?;let root=component.root;let name=component.name;let p=component.program;
 if root==q["sourceRoot"].as_str().unwrap_or("")||!roots.insert(root.clone()){return Err("E_PROVENANCE: duplicate invented component or target identity".into());}
 for key in ["objectiveSha256","independentSha256"]{if !hashes.insert(nonempty(&component.binding,key)?){return Err("E_PROVENANCE: reused invented component source evidence".into());}}
 let args=component.input["fields"].as_object().ok_or("E_SCOPE: admitted invented subsystem public input fields")?;let pin=digest("control.target-source-program",&p)?;let(link,entry)=mechanism_linker::link(&p,&format!("new-system:{root}:{name}"))?;
 ds.push(Donor{root,symbol:name,language:"native-invented".into(),program:p,names:args.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),return_shape:component.output,source_binding:component.binding,link,entry,pin});if ds.len()>source_donor_capacity(q){return Err("E_RESOURCE: bounded independently inventoried donor ports exceeded".into());}
 }
 for row in composites{
 let prior=&row["priorSystemArtifact"];if prior["reviewedCompositeAbstractions"].as_array().is_some_and(|x|!x.is_empty()){return Err("E_SCOPE: recursive composite abstraction admission requires explicit flattened source closure".into());}
 let prior_root=nonempty(prior,"sourceRoot")?;if prior_root==q["sourceRoot"].as_str().unwrap_or("")||!roots.insert(prior_root.clone()){return Err("E_PROVENANCE: prior composite system must have a distinct original objective".into());}
 // The original artifact catalog is historical evidence, not current
 // authority. The ordinary reviewed host reopens these exact active project
 // records; verify the same capsule bytes and record pins before replay.
 let historical=&prior["actualReviewedNativeExperienceSourceCorpus"];
 if historical["capsules"].as_object().is_some_and(|x|!x.is_empty()){
  let current=&q["liveProjectCompetenceCatalog"];
  if current["schema"]!="asterion.control.transient-qualified-project-competence-catalog/1"||current["externalEffectsAuthorized"]!=false||
     historical["capsules"].as_object().unwrap().iter().any(|(name,cap)|current["capsules"].get(name)!=Some(cap))||
     historical["capsulePins"].as_array().is_none_or(|pins|pins.iter().any(|p|current["capsulePins"].as_array().is_none_or(|active|!active.contains(p)))){return Err("E_PROVENANCE: prior composite requires exact currently reviewed original retained native source closure".into());}
 }
 let prior_repositories=&row["reviewedOriginalSourceRepositories"];verify_bound_system(prior,prior_repositories,&q["grant"],b,c)?;
 let doc=&row["originalIndependentEvaluationDocument"];let text=nonempty(doc,"text")?;let sha=asterion_store::persistence::hash(text.as_bytes());let independent_root=nonempty(doc,"sourceRoot")?;if doc["sha256"]!=sha||independent_root==prior_root||independent_root==q["sourceRoot"].as_str().unwrap_or("")||q["independentEvaluationDocument"]["sourceRoot"]==independent_root||q["independentEvaluationDocument"]["sha256"]==sha||!hashes.insert(sha.clone()){return Err("E_PROVENANCE: distinct prior original composite acceptance required".into());}
 let held=examples_with_grant(&text,b.memory_limit()/3,c)?;let prior_held=prior["independentFrozenObjectiveEvaluation"].as_array().ok_or("E_SCOPE: prior composite independent evaluation required")?;
 if held.len()!=prior_held.len()||held.iter().zip(prior_held).any(|(e,r)|r["input"]!=e.input||r["expected"]!=e.output||r["sourceSha256"]!=sha){return Err("E_PROVENANCE: prior composite independent original observations changed".into());}
 let prior_objective=nonempty(prior,"originalObjective")?;let fit=examples_with_grant(&prior_objective,b.memory_limit()/3,c)?;
 let prior_donors=reopen_bound_donors(prior,prior_repositories,&q["grant"],b,c)?;
 let recovered=composite_abstractions(&prior["program"],&prior_donors,&fit,prior_held,b,c)?;let pin=nonempty(row,"abstractionProgramDigest")?;let component=recovered.into_iter().find(|r|r["programDigest"]==pin).ok_or("E_INTEGRITY: requested abstraction is not independently reopened from prior source system")?;
 let mut source_closure=BTreeSet::from([prior_root.clone(),independent_root.clone(),sha.clone(),asterion_store::persistence::hash(prior_objective.as_bytes())]);let mut selected_prior=BTreeSet::new();
 for row in component["sourceDependencies"].as_array().ok_or("E_INTEGRITY: exact prior composite source operator closure")?{
  let i=prior_donors.iter().position(|d|row["root"]==d.root&&row["port"]==d.symbol&&row["programDigest"]==d.pin).ok_or("E_PROVENANCE: selected composite original source operator unavailable")?;
  selected_prior.insert(i);let (roots,pins)=repository_cross_source_abstraction::lineage(&prior_donors[i]);source_closure.extend(roots);source_closure.extend(pins);
 }
 let prior_native_stages=selected_native_experience(&prior_donors,&selected_prior);
 for stage in &prior_native_stages{source_closure.insert(stage["actualSelectedSourceRoot"].as_str().ok_or("E_INTEGRITY: prior native experience root")?.to_owned());for row in stage["originalEvidenceSources"].as_array().into_iter().flatten(){for key in ["sourceId","sourceSha256"]{if let Some(x)=row[key].as_str(){source_closure.insert(x.to_owned());}}for x in row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str){source_closure.insert(x.to_owned());}}}
 let name=format!("composition_{}",&pin[..16]);let p=component["program"].clone();let args=component["inputInterface"]["fields"].as_object().ok_or("E_SCOPE: typed composite interface")?;let(link,entry)=mechanism_linker::link(&p,&format!("new-system:{prior_root}:{name}"))?;
 ds.push(Donor{root:prior_root,symbol:name,language:"native-composite".into(),program:p,names:args.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),return_shape:component["outputInterface"].clone(),source_binding:json!({"priorCompositeAbstraction":component,"priorIndependentSourceRoot":independent_root,"priorIndependentSha256":sha,"inheritedOriginalSourceIdentities":source_closure,"actualInheritedNativeExperienceSourceMechanisms":prior_native_stages}),link,entry,pin});if ds.len()>source_donor_capacity(q){return Err("E_RESOURCE: bounded independently inventoried donor ports exceeded".into());}
 }
 Ok(ds)}
#[derive(Clone)]struct Term{code:Value,values:Vec<Value>,cost:usize,sources:BTreeSet<usize>,description:Value,ambiguous:bool,alternatives:Vec<Value>}
fn key(v:&[Value])->String{json!(v).to_string()}
fn keep(pool:&mut BTreeMap<String,Term>,term:Term,cap:usize)->Result<(),String>{let k=key(&term.values);if let Some(old)=pool.get_mut(&k){if term.cost<old.cost{*old=term;}else if term.cost==old.cost&&(term.description!=old.description||term.ambiguous){old.ambiguous=true;for code in std::iter::once(term.code).chain(term.alternatives){if code!=old.code&&!old.alternatives.contains(&code)&&old.alternatives.len()<4{old.alternatives.push(code);}}}return Ok(());}if pool.len()>=cap{return Err("E_RESOURCE: compositional observation class extent".into());}pool.insert(k,term);Ok(())}
fn projects(term:&Term)->Vec<Term>{let mut paths=BTreeSet::new();fields(&term.values[0],"",&mut paths);paths.into_iter().filter(|p|!p.is_empty()&&term.values.iter().all(|v|v.pointer(p).is_some())).map(|path|Term{code:json!({"op":"get","value":term.code,"path":path}),values:term.values.iter().map(|v|v.pointer(&path).unwrap().clone()).collect(),cost:term.cost+1,sources:term.sources.clone(),description:json!({"project":path,"from":term.description}),ambiguous:term.ambiguous,alternatives:term.alternatives.iter().map(|code|json!({"op":"get","value":code,"path":path})).collect()}).collect()}
fn tuple_indices<T>(lists:&[Vec<T>],limit:usize,mut f:impl FnMut(&[usize])->Result<(),String>)->Result<(),String>{if lists.iter().any(Vec::is_empty){return Ok(());}if lists.is_empty(){return f(&[]);}let mut idx=vec![0;lists.len()];let mut visited=0;loop{if visited>=limit{return Err("E_RESOURCE: source interface assignment enumeration exceeded".into());}visited+=1;f(&idx)?;let mut at=idx.len();loop{if at==0{return Ok(());}at-=1;idx[at]+=1;if idx[at]<lists[at].len(){break;}idx[at]=0;}}}
fn desired(rows:&[Value],pool:&BTreeMap<String,Term>)->Option<Term>{let direct=pool.get(&key(rows)).cloned();let record=(||{if rows.iter().all(Value::is_object){let first=rows[0].as_object()?;if rows.iter().any(|v|v.as_object().is_none_or(|o|o.keys().ne(first.keys()))){None}else{let mut fields=BTreeMap::new();let mut describe=BTreeMap::new();let mut sources=BTreeSet::new();let mut cost=1;let mut ambiguous=false;let mut replacement_fields=vec![];for k in first.keys(){let values=rows.iter().map(|v|v[k].clone()).collect::<Vec<_>>();let t=desired(&values,pool)?;for alternative in &t.alternatives{replacement_fields.push((k.clone(),alternative.clone()));}fields.insert(k.clone(),t.code);describe.insert(k.clone(),t.description);cost+=t.cost;sources.extend(t.sources);ambiguous|=t.ambiguous;}Some(Term{code:json!({"op":"record","fields":fields}),values:rows.to_vec(),cost,sources,description:json!({"assemblePublicOutputRecord":describe}),ambiguous,alternatives:replacement_fields.iter().take(4).map(|(k,code)|{let mut f=fields.clone();f.insert(k.clone(),code.clone());json!({"op":"record","fields":f})}).collect()})}}else{None}})();
 match(direct,record){(Some(a),Some(b))if a.cost==b.cost=>Some(Term{ambiguous:true,alternatives:std::iter::once(b.code).chain(a.alternatives.clone()).take(4).collect(),..a}),(Some(a),Some(b))=>Some(if a.cost<b.cost{a}else{b}),(a,b)=>a.or(b)}}
// A restricted source-equivalence proof: substitute exact linked lexical
// arguments and normalize associative concatenation only when every operand
// is proved a string by the inferred original input interface or literal.
// Other operators remain structurally identical. This is not a general
// claim that two observationally fitting programs are equivalent.
fn known_text(v:&Value,input:&Value)->bool{match v["op"].as_str(){Some("const")=>v["value"].is_string(),Some("concat")=>v["args"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|x|known_text(x,input))),Some("input")=>{let Some(path)=v["path"].as_str()else{return false;};let mut s=input;for k in path.strip_prefix('/').into_iter().flat_map(|x|x.split('/')){let k=k.replace("~1","/").replace("~0","~");let Some(v)=s["fields"].get(k.as_str())else{return false;};s=v;}s["kind"]=="string"},_=>false}}
fn normal(v:&Value,env:&BTreeMap<String,Value>,defs:&BTreeMap<String,Value>,input:&Value,depth:usize)->Option<Value>{if depth>64{return None;}let d=depth+1;let recurse=|x:&Value|normal(x,env,defs,input,d);
 match v["op"].as_str()?{
  "const"|"input"=>Some(v.clone()),"var"=>env.get(v["name"].as_str()?).cloned(),
  "call"=>{let f=defs.get(v["name"].as_str()?)?;let ps=f["parameters"].as_array()?;let args=v["args"].as_array()?;if ps.len()!=args.len(){return None;}let mut bindings=BTreeMap::new();for(p,arg)in ps.iter().zip(args){bindings.insert(p.as_str()?.into(),recurse(arg)?);}normal(&f["body"],&bindings,defs,input,d)},
  "let"=>{let mut bindings=env.clone();for r in v["bindings"].as_array()?{let value=normal(&r["value"],&bindings,defs,input,d)?;bindings.insert(r["name"].as_str()?.into(),value);}normal(&v["body"],&bindings,defs,input,d)},
  "record"=>Some(json!({"op":"record","fields":v["fields"].as_object()?.iter().map(|(k,x)|Some((k,recurse(x)?))).collect::<Option<BTreeMap<_,_>>>()?})),
  "get"=>{if v.get("default").is_some(){return None;}let path=v["path"].as_str()?;let mut value=recurse(&v["value"])?;if let Some(top)=value["path"].as_str().filter(|_|value["op"]=="input"){return Some(json!({"op":"input","path":format!("{top}{path}")}));}if path.is_empty(){return Some(value);}for key in path.strip_prefix('/')?.split('/'){let k=key.replace("~1","/").replace("~0","~");if value["op"]!="record"{return None;}value=value["fields"].get(k)?.clone();}Some(value)},
  "concat"=>{let mut args=vec![];for x in v["args"].as_array()?{let value=recurse(x)?;if !known_text(&value,input){return None;}if value["op"]=="concat"{args.extend(value["args"].as_array()?.iter().cloned());}else{args.push(value);}}Some(json!({"op":"concat","args":args}))},
  // The admitted non-string operations are unchanged, with all expression
  // children structurally equivalent after closed lexical substitution.
  "if"=>Some(json!({"op":"if","condition":recurse(&v["condition"])?,"then":recurse(&v["then"])?,"else":recurse(&v["else"])?})),
  "compare"=>Some(json!({"op":"compare","operator":v["operator"],"args":v["args"].as_array()?.iter().map(recurse).collect::<Option<Vec<_>>>()?})),
  _=>None
 }}
fn file(path:&str,source:String)->Value{json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source})}
fn rust_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{let engine=mechanism_rust::compile(p)?;
 let interface=r#"use super::engine::V;
use serde_json::{Map,Value};
pub fn decode(x:&Value)->Result<V,String>{Ok(match x{Value::Null=>V::Null,Value::Bool(b)=>V::Bool(*b),Value::Number(n)=>if let Some(i)=n.as_i64(){V::Int(i)}else if let Some(i)=n.as_u64(){V::UInt(i)}else{super::engine::float_value(n.as_f64().ok_or("finite JSON number required")?)?},Value::String(s)=>V::Text(s.clone()),Value::Array(a)=>V::List(a.iter().map(decode).collect::<Result<Vec<_>,_>>()?),Value::Object(o)=>V::Record(o.iter().map(|(k,v)|Ok((k.clone(),decode(v)?))).collect::<Result<_,String>>()?)})}
pub fn encode(x:V)->Result<Value,String>{Ok(match x{V::Null=>Value::Null,V::Bool(b)=>Value::Bool(b),V::Int(n)=>Value::Number(n.into()),V::UInt(n)=>Value::Number(n.into()),V::Float(bits)=>Value::Number(serde_json::Number::from_f64(f64::from_bits(bits)).ok_or("nonfinite native JSON result")?),V::Text(s)=>Value::String(s),V::List(a)=>Value::Array(a.into_iter().map(encode).collect::<Result<Vec<_>,_>>()?),V::Record(o)=>Value::Object(o.into_iter().map(|(k,v)|Ok((k,encode(v)?))).collect::<Result<Map<_,_>,String>>()?)})}
pub fn shape(s:&Value,x:&Value)->bool{
 match s["kind"].as_str().unwrap_or(""){
 "any"=>true,"null"=>x.is_null(),"boolean"=>x.is_boolean(),"string"=>x.is_string(),"integer"=>x.as_i64().is_some(),"unsignedInteger"=>x.as_u64().is_some(),"number"=>x.is_number(),
 "union"=>s["options"].as_array().is_some_and(|a|a.iter().any(|option|shape(option,x))),
 "array"=>x.as_array().is_some_and(|a|a.iter().all(|v|shape(&s["items"],v))),
 "record"=>{let Some(o)=x.as_object()else{return false;};let Some(f)=s["fields"].as_object()else{return false;};
  if s["additional"]!=true&&o.keys().any(|k|!f.contains_key(k)){return false;}
  for(k,v)in f{if let Some(a)=o.get(k){if !shape(v,a){return false;}}else if !s["optionalFields"].as_array().is_some_and(|a|a.iter().any(|name|name.as_str()==Some(k.as_str()))){return false;}}true},
 _=>false
 }
}
"#;
 let boundary=format!(r#"mod engine;mod interfaces;
pub mod store;
pub const INPUT:&str={input:?};
pub const OUTPUT:&str={output:?};
pub fn run(value:&serde_json::Value)->Result<serde_json::Value,String>{{
 let i:serde_json::Value=serde_json::from_str(INPUT).map_err(|e|e.to_string())?;
 if !interfaces::shape(&i,value){{return Err("input does not satisfy inferred public interface".into());}}
 let result=interfaces::encode(engine::solve(&interfaces::decode(value)?)?)?;
 let o:serde_json::Value=serde_json::from_str(OUTPUT).map_err(|e|e.to_string())?;
 if !interfaces::shape(&o,&result){{return Err("output does not satisfy inferred public interface".into());}}Ok(result)
}}
"#,input=input.to_string(),output=output.to_string());
 let state_module=if let Some(name)=state{format!(r#"use serde_json::Value;
use std::{{fs,io::Write,path::{{Path,PathBuf}}}};
const FIELD:&str={name:?};
struct Lock(PathBuf);
impl Drop for Lock{{fn drop(&mut self){{let _=fs::remove_file(&self.0);}}}}
/// State is an ordinary JSON value derived from the inferred roundtrip port.
/// Caller supplies the initial state on the first invocation. Subsequent
/// invocations read the exact last successful result and replace it atomically.
pub fn step(path:&Path,mut input:Value)->Result<Value,String>{{
 let mut lock=path.as_os_str().to_os_string();lock.push(".asterion.lock");let lock=PathBuf::from(lock);
 let _file=fs::OpenOptions::new().write(true).create_new(true).open(&lock).map_err(|e|format!("state is locked or unavailable: {{e}}"))?;let _guard=Lock(lock);
 let o=input.as_object_mut().ok_or("input record required")?;
 match fs::read(path){{Ok(bytes)=>{{let state=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;o.insert(FIELD.into(),state);}},Err(e)if e.kind()==std::io::ErrorKind::NotFound=>{{if !o.contains_key(FIELD){{return Err("explicit first-invocation initial state required".into());}}}},Err(e)=>return Err(e.to_string())}}
 let result=super::run(&input)?;let state=result.get(FIELD).ok_or("inferred state output absent")?;
 let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
 let tmp=parent.join(format!(".asterion-state-{{}}-{{}}.tmp",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos()));
 let write=(||->Result<(),String>{{let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e|e.to_string())?;let bytes=serde_json::to_vec(state).map_err(|e|e.to_string())?;f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;fs::rename(&tmp,path).map_err(|e|e.to_string())?;Ok(())}})();
 if let Err(e)=write{{let _=fs::remove_file(&tmp);return Err(e);}}Ok(result)
}}
"#)}else{"use serde_json::Value;use std::path::Path;pub fn step(_: &Path,_:Value)->Result<Value,String>{Err(\"No uniquely inferred durable state port in original objective\".into())}\n".into()};
 let cli=r#"#[path="lib.rs"] mod system;
use std::{io::{self,Read},path::Path};
fn main(){let result=(||->Result<serde_json::Value,String>{let mut raw=String::new();io::stdin().read_to_string(&mut raw).map_err(|e|e.to_string())?;let input=serde_json::from_str(&raw).map_err(|e|e.to_string())?;let args=std::env::args().skip(1).collect::<Vec<_>>();match args.as_slice(){[]=>system::run(&input),[flag,path]if flag=="--state"=>system::store::step(Path::new(path),input),_=>Err("usage: system [--state PATH] < input.json".into())}})();match result{Ok(v)=>println!("{v}"),Err(e)=>{eprintln!("{e}");std::process::exit(1);}}}
"#;
 let readme=format!("# Inferred source system\n\nOriginal objective:\n{objective}\n\nInputs and outputs are checked against the inferred public record interface. The source engine is pure. {}\n",if state.is_some(){"Use --state PATH and an explicit initial state on the first run; the selected state port is persisted as JSON using atomic replacement. No files are touched unless the caller explicitly runs this command."}else{"No durable state port was uniquely established."});
 Ok(vec![file("Cargo.toml","[package]\nname = \"invented-source-system\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nserde_json = \"1\"\n".into()),file("src/engine.rs",engine),file("src/interfaces.rs",interface.into()),file("src/lib.rs",boundary),file("src/store.rs",state_module),file("src/main.rs",cli.into()),file("README.md",readme)])
}
#[path="source_semantic_reopening.rs"] mod source_semantic_reopening;
#[path="compiled_package_integration.rs"] mod compiled_package_integration;
pub(super) fn integrate_compiled_lifecycle_package(files:&mut Vec<Value>,graph:Vec<Value>,target:&str,report:&Value)->Result<Value,String>{compiled_package_integration::integrate(files,graph,target,report)}
#[path="source_system_packages.rs"] mod packages;
#[path="incremental_program_invention.rs"] mod incremental_program_invention;
#[path="reactive_source_architecture.rs"] mod reactive_source_architecture;
#[path="source_inverse_architecture.rs"] mod source_inverse_architecture;
#[path="source_constructive_inverse.rs"] mod source_constructive_inverse;
#[path="repository_goal_architecture.rs"] mod goal_architecture;
#[path="repository_intrinsic_mechanism.rs"] mod intrinsic_mechanism;
#[path="higher_order_source_search.rs"] mod higher_order_source_search;
#[path="latent_stream_invention.rs"] mod latent_stream_invention;
#[path="grid_recurrence_synthesis.rs"] mod grid_recurrence_synthesis;
#[path="relational_state_synthesis.rs"] mod relational_state_synthesis;
#[path="graph_label_algorithm_synthesis.rs"] mod graph_label_algorithm_synthesis;
#[path="repository_shared_synthesis_kernel.rs"] mod repository_shared_synthesis_kernel;
#[path="repository_cross_source_abstraction.rs"] mod repository_cross_source_abstraction;
/// Reuse original shared source shape algebra without exposing the donor mechanism.
pub(super) fn source_shape_intersection(a:&Value,b:&Value,depth:usize)->Option<Value>{repository_cross_source_abstraction::shape_intersection(a,b,depth)}
#[path="repository_experience_mechanisms.rs"] mod repository_experience_mechanisms;
#[path="repository_observed_port_guard.rs"] pub(super) mod repository_observed_port_guard;
#[path="repository_portable_qualification.rs"] mod repository_portable_qualification;
#[path="relational_group_invention.rs"] mod relational_group_invention;
#[path="pairwise_relation_invention.rs"] mod pairwise_relation_invention;
#[path="recursive_structure_invention.rs"] mod recursive_structure_invention;
#[path="source_constraint_case_formulation.rs"] mod source_constraint_case_formulation;
#[path="synthesized_module_graph.rs"] mod synthesized_module_graph;
/// Lower a frozen original native callable graph without executing it.
pub(super) fn lower_contract_source_only(p:&Value,modules:&[String],target:&str,objective:&str)->Result<(Vec<Value>,Value),String>{synthesized_module_graph::derive_contract(p,modules,target,objective)}
#[path="polyglot_wire_backends.rs"] mod polyglot_wire_backends;
#[path="polyglot_native_graph.rs"] mod polyglot_native_graph;
/// The reviewed typed source architecture and original-example synthesis
/// use the same actual cross-runtime compiler. The former already knows
/// its source-boundary identities and must not rediscover arbitrary lexical
/// expressions or collapse a requested language graph to one target file.
pub(super) struct OriginalArchitectureBoundary{
 pub name:String,pub role:String,pub input:Value,pub output:Value,
 pub samples:Vec<(Value,Value)>,pub source_language:String,pub explicit_target_language:Option<String>,
}
pub(super) fn source_role_polyglot_requested(objective:&str)->bool{polyglot_native_graph::requested(objective)}
pub(super) fn compile_reviewed_source_role_graph(p:&Value,stages:Vec<OriginalArchitectureBoundary>,input:&Value,output:&Value,objective:&str,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,Value,Value),String>{
 let specs=stages.into_iter().map(|stage|polyglot_native_graph::ModuleSpec{name:stage.name,role:stage.role,input:stage.input,output:stage.output,samples:stage.samples,source_language:Some(stage.source_language),explicit_target_language:stage.explicit_target_language}).collect::<Vec<_>>();
 let guarded=polyglot_native_graph::guard_invented_components(p,&specs)?;
 let (files,report)=polyglot_native_graph::compile_owned(p,&specs,input,output,None,objective,b,c)?;
 Ok((files,report,guarded))
}
pub(super) fn observe_repair_lexical_sites(p:&Value,fit:&[(Value,Value,Value)],paths:&BTreeMap<String,BTreeSet<String>>,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{polyglot_native_graph::observe_repair_lexical_sites(p,fit,paths,b,c)}
#[path="lexical_boundary_invention.rs"] mod lexical_boundary_invention;
#[path="synthesized_interaction_ui.rs"] mod synthesized_interaction_ui;
// Derive interface adapters from the acquired type, never from output labels
// or domain-specific field names. A port can require a record not present in
// any original input: search its fields recursively and retain each wiring.
fn structural_arguments(shape:&Value,base:&[Term],rows:usize,limit:usize,work:&mut usize,c:&AtomicBool,depth:usize)->Result<Vec<Term>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: typed source interface construction".into());}
 let mut terms=base.iter().filter(|t|t.values.iter().all(|v|source_projection::matches_value_shape(shape,v).unwrap_or(false))).cloned().collect::<Vec<_>>();
 if shape["kind"]=="union"{if depth>=16{return Err("E_RESOURCE: nested native source variant construction depth".into());}for variant in shape["options"].as_array().ok_or("E_TYPE: original source union variants")?{for candidate in structural_arguments(variant,base,rows,limit,work,c,depth+1)?{if !terms.iter().any(|t|t.code==candidate.code){terms.push(candidate);}}}return Ok(terms);}
 if shape["kind"]!="record"{return Ok(terms);}
 if depth>=16{return Err("E_RESOURCE: nested source interface construction depth".into());}
 let fields=shape["fields"].as_object().ok_or("E_TYPE: source record interface fields")?;
 let names=fields.keys().cloned().collect::<Vec<_>>();let mut lists=vec![];
 for name in &names{let mut choices=structural_arguments(&fields[name],base,rows,limit,work,c,depth+1)?.into_iter().map(Some).collect::<Vec<_>>();if source_projection::record_field_optional(shape,name){choices.insert(0,None);}lists.push(choices);}
 tuple_indices(&lists,limit,|idx|{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: typed source interface construction".into());}
  if *work>=limit{return Err("E_RESOURCE: shared source system composition grant exhausted".into());}*work+=1;
  let selected=idx.iter().enumerate().filter_map(|(i,j)|lists[i][*j].as_ref().map(|t|(&names[i],t))).collect::<Vec<_>>();
  let code=json!({"op":"record","fields":selected.iter().map(|(n,t)|((*n).clone(),t.code.clone())).collect::<BTreeMap<_,_>>()});
  if terms.iter().any(|t|t.code==code){return Ok(());}
  let values=(0..rows).map(|row|json!(selected.iter().map(|(n,t)|((*n).clone(),t.values[row].clone())).collect::<BTreeMap<_,_>>())).collect::<Vec<_>>();
  let sources=selected.iter().flat_map(|(_,t)|t.sources.iter().copied()).collect();
  let alternatives=selected.iter().enumerate().flat_map(|(slot,(_,t))|t.alternatives.iter().map({let selected=&selected;move|alternative|json!({"op":"record","fields":selected.iter().enumerate().map(|(i,(n,t))|((*n).clone(),if i==slot{alternative.clone()}else{t.code.clone()})).collect::<BTreeMap<_,_>>()})})).take(4).collect();
  terms.push(Term{code,values,cost:1+selected.iter().map(|(_,t)|t.cost).sum::<usize>(),sources,description:json!({"sourceTypedRecordAdapter":selected.iter().map(|(n,t)|((*n).clone(),t.description.clone())).collect::<BTreeMap<_,_>>()}),ambiguous:selected.iter().any(|(_,t)|t.ambiguous),alternatives});Ok(())
 })?;Ok(terms)
}
// Build missing decision topology over acquired producers. Candidate leaves
// must already be executable source terms; branch boundaries are constrained
// by observed predicate vectors and both sides independently supported.
fn conditional_architecture(outputs:&[Value],pool:&BTreeMap<String,Term>,cap:usize,counter:&mut usize,c:&AtomicBool)->Result<Option<Term>,String>{
 let terms=pool.values().collect::<Vec<_>>();let mut predicates=BTreeMap::new();
 for t in &terms{if t.values.iter().all(Value::is_boolean)&&t.values.iter().any(|v|v==true)&&t.values.iter().any(|v|v==false){keep(&mut predicates,(**t).clone(),cap)?;}}
 for (i,a) in terms.iter().enumerate(){for b in terms.iter().skip(i+1){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source decision topology".into());}
  if !a.values.iter().chain(&b.values).all(|v|v.as_i64().is_some()){continue;}
  for op in ["eq","lt","gt"]{
   if *counter>=cap{return Ok(None);}*counter+=1;
   let values=a.values.iter().zip(&b.values).map(|(x,y)|{let(x,y)=(x.as_i64().unwrap(),y.as_i64().unwrap());json!(match op{"eq"=>x==y,"lt"=>x<y,_=>x>y})}).collect::<Vec<_>>();
   if values.iter().all(|v|v==&values[0]){continue;}
   let sources=a.sources.union(&b.sources).copied().collect();let code=json!({"op":"compare","operator":op,"args":[a.code,b.code]});
   let alternatives=a.alternatives.iter().map(|x|json!({"op":"compare","operator":op,"args":[x,b.code]})).chain(b.alternatives.iter().map(|x|json!({"op":"compare","operator":op,"args":[a.code,x]}))).take(4).collect();
   keep(&mut predicates,Term{code,values,cost:1+a.cost+b.cost,sources,description:json!({"derivedComparison":op,"left":a.description,"right":b.description}),ambiguous:a.ambiguous||b.ambiguous,alternatives},cap)?;
  }
 }}
 let rows=(0..outputs.len()).collect::<Vec<_>>();
 fn search(rows:&[usize],depth:usize,outputs:&[Value],terms:&[&Term],predicates:&BTreeMap<String,Term>,memo:&mut BTreeMap<(Vec<usize>,usize),Option<Term>>,work:&mut usize,cap:usize,c:&AtomicBool)->Result<Option<Term>,String>{
  let key=(rows.to_vec(),depth);if let Some(v)=memo.get(&key){return Ok(v.clone());}
  let mut found=BTreeMap::new();let ys=rows.iter().map(|i|outputs[*i].clone()).collect::<Vec<_>>();
  for t in terms{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source decision topology".into());}if *work>=cap{return Ok(None);}*work+=1;
   if rows.iter().all(|i|t.values[*i]==outputs[*i]){let mut leaf=(**t).clone();leaf.values=ys.clone();keep(&mut found,leaf,1)?;}}
  if depth>0&&found.is_empty(){for p in predicates.values(){if *work>=cap{return Ok(None);}*work+=1;
   let (left,right):(Vec<usize>,Vec<usize>)=rows.iter().copied().partition(|i|p.values[*i]==true);if left.len()<2||right.len()<2{continue;}
   let Some(a)=search(&left,depth-1,outputs,terms,predicates,memo,work,cap,c)?else{continue;};let Some(b)=search(&right,depth-1,outputs,terms,predicates,memo,work,cap,c)?else{continue;};
   let sources=p.sources.iter().chain(&a.sources).chain(&b.sources).copied().collect();let code=json!({"op":"if","condition":p.code,"then":a.code,"else":b.code});let alternatives=p.alternatives.iter().map(|x|json!({"op":"if","condition":x,"then":a.code,"else":b.code})).chain(a.alternatives.iter().map(|x|json!({"op":"if","condition":p.code,"then":x,"else":b.code}))).chain(b.alternatives.iter().map(|x|json!({"op":"if","condition":p.code,"then":a.code,"else":x}))).take(4).collect();
   keep(&mut found,Term{code,values:ys.clone(),cost:1+p.cost+a.cost+b.cost,sources,description:json!({"inventedSourceDecisionTopology":{"predicate":p.description,"trueProducer":a.description,"falseProducer":b.description,"trueSupport":left.len(),"falseSupport":right.len()}}),ambiguous:p.ambiguous||a.ambiguous||b.ambiguous,alternatives},1)?;
  }}
  let answer=found.into_values().next();memo.insert(key,answer.clone());Ok(answer)
 }
 fn goal(outputs:&[Value],rows:&[usize],terms:&[&Term],predicates:&BTreeMap<String,Term>,counter:&mut usize,cap:usize,c:&AtomicBool)->Result<Option<Term>,String>{
  if let Some(t)=search(rows,2,outputs,terms,predicates,&mut BTreeMap::new(),counter,cap,c)?{return Ok(Some(t));}
  let Some(first)=outputs.first().and_then(Value::as_object)else{return Ok(None);};if first.is_empty()||outputs.iter().any(|o|o.as_object().is_none_or(|o|o.keys().ne(first.keys()))){return Ok(None);}
  let mut children=BTreeMap::new();for k in first.keys(){let values=outputs.iter().map(|o|o[k].clone()).collect::<Vec<_>>();let Some(t)=goal(&values,rows,terms,predicates,counter,cap,c)?else{return Ok(None);};children.insert(k.clone(),t);}
  let fields=children.iter().map(|(k,t)|(k.clone(),t.code.clone())).collect::<BTreeMap<_,_>>();let alternatives=children.iter().flat_map(|(k,t)|t.alternatives.iter().map({let fields=&fields;move|x|{let mut f=fields.clone();f.insert(k.clone(),x.clone());json!({"op":"record","fields":f})}})).take(4).collect();
  Ok(Some(Term{code:json!({"op":"record","fields":fields}),values:outputs.to_vec(),cost:1+children.values().map(|t|t.cost).sum::<usize>(),sources:children.values().flat_map(|t|t.sources.iter().copied()).collect(),description:json!({"composedConditionalOutputRoles":children.iter().map(|(k,t)|(k,t.description.clone())).collect::<BTreeMap<_,_>>()}),ambiguous:children.values().any(|t|t.ambiguous),alternatives}))
 }
 goal(outputs,&rows,&terms,&predicates,counter,cap,c)
}
// A reusable higher-order abstraction: lift a single-step source closure
// into a sequential state machine. Role assignment is inferred from types
// and actual collection elements, not operation or domain names.
// Derive data-parallel and selection mechanisms from arbitrary scalar source
// ports over actual collection context. The same candidate can subsequently
// be consumed by a different source stage or a feedback machine.
fn collection_producers(base:&[Term],donors:&[Donor],inputs:&[Value],pool:&mut BTreeMap<String,Term>,limit:usize,cap:usize,counter:&mut usize,b:&mut Budget,c:&AtomicBool)->Result<(),String>{
 for sequence in base.iter().filter(|t|t.values.iter().all(Value::is_array)){
  let items=sequence.values.iter().flat_map(|v|v.as_array().unwrap()).collect::<Vec<_>>();if items.len()<3||!sequence.values.iter().any(|v|v.as_array().unwrap().len()>1){continue;}
  let mut paths=BTreeSet::new();fields(items[0],"",&mut paths);
  for (i,d) in donors.iter().enumerate(){for (item_slot,(_,ty)) in d.names.iter().enumerate(){for path in &paths{
   if !items.iter().all(|x|x.pointer(path).is_some_and(|x|source_projection::matches_value_shape(ty,x).unwrap_or(false))){continue;}
   let mut lists=vec![];for (slot,(_,s)) in d.names.iter().enumerate(){if slot==item_slot{lists.push(vec![sequence.clone()]);}else{lists.push(structural_arguments(s,base,inputs.len(),cap,counter,c,0)?);}}
   tuple_indices(&lists,cap,|ids|{if c.load(Ordering::Acquire){return Err("E_CANCELLED: lifted collection producer".into());}if *counter>=cap{return Err("E_RESOURCE: lifted collection assignment grant exhausted".into());}*counter+=1;
    let args=ids.iter().enumerate().map(|(slot,j)|&lists[slot][*j]).collect::<Vec<_>>();let codes=args.iter().map(|t|t.code.clone()).collect::<Vec<_>>();let element="source_lift_element";
    let mut sources=BTreeSet::from([i]);for t in &args{sources.extend(t.sources.iter().copied());}let mut functions=BTreeMap::new();for id in &sources{for(n,f)in &donors[*id].link{functions.insert(n.clone(),f.clone());}}
    for op in ["map","filter"]{if op=="filter"&&d.return_shape["kind"]!="boolean"{continue;}
     let make=|codes:&[Value]|->Result<Value,String>{let mut fields=d.names.iter().enumerate().map(|(slot,(name,_))|(name.clone(),codes[slot].clone())).collect::<BTreeMap<_,_>>();let var=json!({"op":"var","name":element});fields.insert(d.names[item_slot].0.clone(),if path.is_empty(){var}else{json!({"op":"get","value":var,"path":path})});let call=source_call(d,json!({"op":"record","fields":fields}))?;Ok(json!({"op":op,"value":codes[item_slot],"itemName":element,"indexName":"source_lift_position","body":call}))};
     let code=make(&codes)?;let p=program(code.clone(),&functions);let mut values=vec![];for input in inputs{match b.run(&p,input,c){Ok(r)if r["output"].is_array()=>values.push(r["output"].clone()),Ok(_)=>break,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>break,Err(e)=>return Err(e)}}if values.len()!=inputs.len(){continue;}
     let mut alternatives=vec![];for (slot,t) in args.iter().enumerate(){for alt in &t.alternatives{let mut codes=codes.clone();codes[slot]=alt.clone();alternatives.push(make(&codes)?);if alternatives.len()>=4{break;}}if alternatives.len()>=4{break;}}
     keep(pool,Term{code,values,cost:2+args.iter().map(|t|t.cost).sum::<usize>(),sources:sources.clone(),description:json!({"inventedCollectionSourceCoordination":{"operation":op,"sourceRoot":d.root,"sourcePort":d.symbol,"sourceDigest":d.pin,"elementArgument":d.names[item_slot].0,"elementProjection":path,"collection":sequence.description,"invariantArguments":d.names.iter().enumerate().filter(|(slot,_)|*slot!=item_slot).map(|(slot,(name,_))|(name,args[slot].description.clone())).collect::<BTreeMap<_,_>>()}}),ambiguous:args.iter().any(|t|t.ambiguous),alternatives},limit)?;
    }
    Ok(())
   })?;
  }}}
 }
 Ok(())
}
fn recurrent_producers(base:&[Term],donors:&[Donor],inputs:&[Value],pool:&mut BTreeMap<String,Term>,limit:usize,cap:usize,counter:&mut usize,b:&mut Budget,c:&AtomicBool)->Result<(),String>{
 for sequence in base.iter().filter(|t|t.values.iter().all(Value::is_array)){
  let items=sequence.values.iter().flat_map(|v|v.as_array().unwrap().iter()).collect::<Vec<_>>();if items.len()<3||!sequence.values.iter().any(|v|v.as_array().unwrap().len()>1){continue;}
  let mut item_paths=BTreeSet::new();fields(items[0],"",&mut item_paths);
  for (i,d) in donors.iter().enumerate(){if d.names.len()<2{continue;}
   for (state_slot,(_,state_type)) in d.names.iter().enumerate(){
    // Candidate accumulator seeds are real available context values; never
    // infer a seed by copying a desired output. Every feedback projection
    // comes from the independently acquired return type.
    let mut return_paths=vec![(String::new(),&d.return_shape)];let mut k=0;let mut extent=128u64;
    while k<return_paths.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: recurrent feedback interface traversal".into());}b.spend(1,1)?;let (p,s)=return_paths[k].clone();k+=1;if let Some(fs)=s["fields"].as_object(){for(n,t)in fs{let path=format!("{p}/{}",escape(n));extent=extent.saturating_add(path.len()as u64+128);if extent>b.memory_limit()/8{return Err("E_RESOURCE: recurrent feedback interface path memory grant".into());}return_paths.push((path,t));}}}
    for (feedback,_) in return_paths.iter().filter(|(_,t)|*t==state_type||state_type["kind"]=="any"){
     for (item_slot,(_,item_type)) in d.names.iter().enumerate(){if item_slot==state_slot{continue;}
      for path in &item_paths{if !items.iter().all(|v|v.pointer(path).is_some_and(|x|source_projection::matches_value_shape(item_type,x).unwrap_or(false))){continue;}
       let mut lists=vec![];for (slot,(_,s)) in d.names.iter().enumerate(){if slot==item_slot{lists.push(vec![sequence.clone()]);}else{lists.push(base.iter().filter(|t|t.values.iter().all(|v|source_projection::matches_value_shape(s,v).unwrap_or(false))).cloned().collect());}}
       tuple_indices(&lists,cap,|ids|{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: recurrent source coordination".into());}if *counter>=cap{return Err("E_RESOURCE: recurrent source assignment grant exhausted".into());}*counter+=1;
        let args=ids.iter().enumerate().map(|(slot,j)|&lists[slot][*j]).collect::<Vec<_>>();let accumulator="source_recurrence_accumulator";let item="source_recurrence_item";
        let body=|argument_codes:&[Value]|->Result<Value,String>{let mut fields=d.names.iter().enumerate().map(|(slot,(name,_))|(name.clone(),argument_codes[slot].clone())).collect::<BTreeMap<_,_>>();fields.insert(d.names[state_slot].0.clone(),json!({"op":"var","name":accumulator}));let v=json!({"op":"var","name":item});fields.insert(d.names[item_slot].0.clone(),if path.is_empty(){v}else{json!({"op":"get","value":v,"path":path})});let call=source_call(d,json!({"op":"record","fields":fields}))?;Ok(if feedback.is_empty(){call}else{json!({"op":"get","value":call,"path":feedback})})};
        let make=|codes:&[Value]|->Result<Value,String>{Ok(json!({"op":"fold","value":codes[item_slot],"initial":codes[state_slot],"itemName":item,"indexName":"source_recurrence_position","accumulatorName":accumulator,"body":body(codes)?}))};
        let codes=args.iter().map(|t|t.code.clone()).collect::<Vec<_>>();let code=make(&codes)?;
        let mut sources=BTreeSet::from([i]);for t in &args{sources.extend(t.sources.iter().copied());}let mut functions=BTreeMap::new();for id in &sources{for(n,f)in &donors[*id].link{functions.insert(n.clone(),f.clone());}}let p=program(code.clone(),&functions);let mut values=vec![];
        for input in inputs{match b.run(&p,input,c){Ok(r)=>{if !source_projection::matches_value_shape(state_type,&r["output"])?{return Ok(());}values.push(r["output"].clone());},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(()),Err(e)=>return Err(e)}}
        let mut alternatives=vec![];for (slot,t) in args.iter().enumerate(){for alt in &t.alternatives{let mut codes=codes.clone();codes[slot]=alt.clone();alternatives.push(make(&codes)?);if alternatives.len()>=4{break;}}if alternatives.len()>=4{break;}}
        let new=Term{code,values,cost:3+args.iter().map(|t|t.cost).sum::<usize>(),sources,description:json!({"inventedRecurrentSourceCoordination":{"sourceRoot":d.root,"sourceTransitionPort":d.symbol,"sourceDigest":d.pin,"stateArgument":d.names[state_slot].0,"stateFeedbackProjection":feedback,"itemArgument":d.names[item_slot].0,"elementProjection":path,"initialState":args[state_slot].description,"sequence":sequence.description,"invariantArguments":d.names.iter().enumerate().filter(|(slot,_)|*slot!=state_slot&&*slot!=item_slot).map(|(slot,(name,_))|(name,args[slot].description.clone())).collect::<BTreeMap<_,_>>()}}),ambiguous:args.iter().any(|t|t.ambiguous),alternatives};
        for term in projects(&new){keep(pool,term,limit)?;}keep(pool,new,limit)?;Ok(())
       })?;
      }
     }
    }
   }
  }
 }
 Ok(())
}
fn apply_observed_record_terms(records:Vec<Term>,donor:&Donor,index:usize,guarded:&Value,outputs:&[Value],pool:&mut BTreeMap<String,Term>,tried:&mut BTreeSet<String>,assignments:&mut usize,counter:&mut usize,cap:usize,limit:usize,b:&mut Budget,c:&AtomicBool)->Result<bool,String>{
 let mut complete=false;
 for record in records{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: observed native source role composition".into());}
  let identity=json!([index,"whole-original-record",record.description]).to_string();if !tried.insert(identity){continue;}
  if *counter>=cap{return Err("E_RESOURCE: shared source whole-record composition grant exhausted".into());}*counter+=1;*assignments+=1;
  let mut ys=vec![];for input in &record.values{match b.run(guarded,input,c){Ok(v)=>{if !source_projection::matches_value_shape(&donor.return_shape,&v["output"])?{break;}ys.push(v["output"].clone());},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>break,Err(e)=>return Err(e)}}if ys.len()!=outputs.len(){continue;}
  let call=|code:&Value|source_call(donor,code.clone());let mut sources=record.sources.clone();sources.insert(index);
  let new=Term{code:call(&record.code)?,values:ys,cost:1+record.cost,sources,description:json!({"originalSourcePort":donor.symbol,"originalSourceRoot":donor.root,"sourceDigest":donor.pin,"actualWholeObservedRoleRecord":record.description,"omittedOptionalRolesAreNotHistoricalDefaults":true}),ambiguous:record.ambiguous,alternatives:record.alternatives.iter().map(call).collect::<Result<Vec<_>,String>>()?};
  complete|=new.values.as_slice()==outputs&&!new.ambiguous;for term in projects(&new){keep(pool,term,limit)?;}keep(pool,new,limit)?;
 }
 Ok(complete)
}
fn compose_grid(inputs:&[Value],outputs:&[Value],donors:&[Donor],q:&Value,b:&mut Budget,c:&AtomicBool,counter:&mut usize)->Result<(Option<Term>,usize,usize),String>{
 let max=q["grant"]["maxObservationClasses"].as_u64().unwrap_or(512).clamp(16,4096)as usize;let cap=q["grant"]["maxAssignments"].as_u64().unwrap_or(4000).clamp(1,50000)as usize;let depth=q["grant"]["maxCompositionDepth"].as_u64().unwrap_or(3).clamp(1,5)as usize;let mut pool=BTreeMap::new();let mut paths=BTreeSet::new();fields(&inputs[0],"",&mut paths);for p in paths{if inputs.iter().all(|x|x.pointer(&p).is_some()){keep(&mut pool,Term{code:json!({"op":"input","path":p}),values:inputs.iter().map(|x|x.pointer(&p).unwrap().clone()).collect(),cost:1,sources:BTreeSet::new(),description:json!({"originalInputField":p}),ambiguous:false,alternatives:vec![]},max)?;}}
 let mut tried=BTreeSet::new();let mut assignments=0;let mut depth_done=0;for round in 1..=depth{if c.load(Ordering::Acquire){return Err("E_CANCELLED: independent source system invention".into());}let base=pool.values().cloned().collect::<Vec<_>>();for (i,donor)in donors.iter().enumerate(){
 if needs_observed_port_guard(donor){
  // First try already available exact complete records, including varying
  // optional presence, before any potentially large constructive search.
  // A direct admitted record has no additional adapter cost or old defaults.
  let formal=donor_input_contract(donor);let guarded=program(source_call(donor,json!({"op":"input","path":""}))?,&donor.link);
  let direct_records=base.iter().filter(|t|t.values.iter().all(|v|source_projection::matches_value_shape(&formal,v).unwrap_or(false))).cloned().collect::<Vec<_>>();
  let complete=apply_observed_record_terms(direct_records,donor,i,&guarded,outputs,&mut pool,&mut tried,&mut assignments,counter,cap,max,b,c)?;
  if !complete{
   let records=structural_arguments(&formal,&base,inputs.len(),cap,counter,c,0)?;
   apply_observed_record_terms(records,donor,i,&guarded,outputs,&mut pool,&mut tried,&mut assignments,counter,cap,max,b,c)?;
  }
  continue;
 }
 let mut lists=vec![];for (_,s) in &donor.names{lists.push(structural_arguments(s,&base,inputs.len(),cap,counter,c,0)?);}tuple_indices(&lists,cap,|idx|{let args=idx.iter().enumerate().map(|(j,&k)|&lists[j][k]).collect::<Vec<_>>();let identity=json!([i,args.iter().map(|t|&t.description).collect::<Vec<_>>()]).to_string();if !tried.insert(identity){return Ok(());}if *counter>=cap{return Err("E_RESOURCE: shared source system composition grant exhausted".into());}assignments+=1;*counter+=1;let mut ys=vec![];for row in 0..inputs.len(){let input=Value::Object(donor.names.iter().zip(&args).map(|((n,_),t)|(n.clone(),t.values[row].clone())).collect());match b.run(&donor.program,&input,c){Ok(v)=>{if !source_projection::matches_value_shape(&donor.return_shape,&v["output"])?{return Ok(());}ys.push(v["output"].clone());},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(()),Err(e)=>return Err(e)}}
 let mut sources=BTreeSet::from([i]);for t in &args{sources.extend(t.sources.iter().copied());}let new=Term{code:json!({"op":"call","name":donor.entry,"args":[{"op":"record","fields":donor.names.iter().zip(&args).map(|((n,_),t)|(n,t.code.clone())).collect::<BTreeMap<_,_>>()}]}),values:ys,cost:1+args.iter().map(|t|t.cost).sum::<usize>(),sources,description:json!({"originalSourcePort":donor.symbol,"originalSourceRoot":donor.root,"sourceDigest":donor.pin,"operands":donor.names.iter().zip(&args).map(|((n,_),t)|(n,&t.description)).collect::<BTreeMap<_,_>>() }),ambiguous:args.iter().any(|t|t.ambiguous),alternatives:args.iter().enumerate().flat_map(|(slot,t)|t.alternatives.iter().map({let args=&args;move |code|json!({"op":"call","name":donor.entry,"args":[{"op":"record","fields":donor.names.iter().zip(args.iter()).enumerate().map(|(j,((n,_),t))|(n,if j==slot{code.clone()}else{t.code.clone()})).collect::<BTreeMap<_,_>>()}]})})).take(4).collect()};
 for t in projects(&new){keep(&mut pool,t,max)?;}keep(&mut pool,new,max)?;Ok(())})?;}
 depth_done=round;if let Some(t)=desired(&outputs,&pool){if !t.sources.is_empty()&&!t.ambiguous{break;}}
 if round==1||round==depth{let available=pool.values().cloned().collect::<Vec<_>>();collection_producers(&available,donors,inputs,&mut pool,max,cap,counter,b,c)?;if let Some(t)=desired(outputs,&pool){if !t.sources.is_empty()&&!t.ambiguous{break;}}recurrent_producers(&available,donors,inputs,&mut pool,max,cap,counter,b,c)?;if let Some(t)=desired(outputs,&pool){if !t.sources.is_empty()&&!t.ambiguous{break;}}}
 }
 let mut direct=desired(outputs,&pool);
 let mut recurrence_alternative=None;
 if direct.is_none()&&!donors.is_empty(){if let Some(t)=graph_label_algorithm_synthesis::search(inputs,outputs,q,b,c)?{if !t.ambiguous{return Ok((Some(t),assignments,depth_done));}recurrence_alternative=Some(t);}}
 if direct.is_none()&&!donors.is_empty(){if let Some(t)=grid_recurrence_synthesis::search(inputs,outputs,q,b,c)?{if !t.ambiguous{return Ok((Some(t),assignments,depth_done));}recurrence_alternative=Some(t);}}
 if direct.is_none(){let work=(cap.saturating_sub(*counter)/3).saturating_mul(16);let cost=relational_group_invention::expand(&mut pool,inputs,outputs,q["objective"].as_str().unwrap_or(""),max,work,c)?;*counter=(*counter).saturating_add(cost.div_ceil(16));direct=desired(outputs,&pool);}
 if direct.is_none(){let work=(cap.saturating_sub(*counter)/3).saturating_mul(16);let cost=recursive_structure_invention::expand(&mut pool,inputs,outputs,donors,max,work,b,c)?;*counter=(*counter).saturating_add(cost.div_ceil(16));direct=desired(outputs,&pool);}
 if direct.is_none(){let work=(cap.saturating_sub(*counter)/3).saturating_mul(16);let cost=pairwise_relation_invention::expand(&mut pool,inputs,outputs,donors,max,work,b,c)?;*counter=(*counter).saturating_add(cost.div_ceil(16));direct=desired(outputs,&pool);}
 if direct.is_none(){let work=(cap.saturating_sub(*counter)/2).saturating_mul(16);let cost=higher_order_source_search::expand(&mut pool,inputs,outputs,donors,max,work,b,c)?;*counter=(*counter).saturating_add(cost.div_ceil(16));direct=desired(outputs,&pool);}
 if direct.is_none(){let work=cap.saturating_sub(*counter)/2;let cost=intrinsic_mechanism::expand(&mut pool,outputs,max,work,c)?;*counter+=cost;direct=desired(outputs,&pool);}
 let selected=if direct.is_none(){conditional_architecture(outputs,&pool,cap,counter,c)?}else{direct};
 let selected=if selected.as_ref().is_some_and(|t|!t.ambiguous){selected}else{recurrence_alternative.or(selected)};
 Ok((selected,assignments,depth_done))
}
fn dispatch_system(inputs:&[Value],outputs:&[Value],donors:&[Donor],q:&Value,b:&mut Budget,c:&AtomicBool,counter:&mut usize)->Result<Option<Term>,String>{
 let Some(first)=inputs[0].as_object()else{return Ok(None);};let mut architectures=vec![];
 for key in first.keys(){if !inputs.iter().all(|x|x[key].is_string()||x[key].is_boolean()){continue;}
 let mut groups=BTreeMap::<String,Vec<usize>>::new();for (i,x)in inputs.iter().enumerate(){groups.entry(x[key].to_string()).or_default().push(i);}
 if !(2..=6).contains(&groups.len())||groups.values().any(|v|v.len()<3){continue;}
 let mut sources=BTreeSet::new();let mut branches=vec![];let mut valid=true;let mut cost=1;
 for(action,ids)in groups{let x=ids.iter().map(|i|inputs[*i].clone()).collect::<Vec<_>>();let y=ids.iter().map(|i|outputs[*i].clone()).collect::<Vec<_>>();let (candidate,_,_)=compose_grid(&x,&y,donors,q,b,c,counter)?;
 let Some(t)=candidate.filter(|t|!t.ambiguous&&!t.sources.is_empty())else{valid=false;break;};let value:Value=serde_json::from_str(&action).map_err(|_|"E_TYPE: inferred operation discriminator")?;sources.extend(t.sources.iter().copied());cost+=t.cost+1;branches.push((value,t));}
 if !valid||sources.len()<2{continue;}
 let path=format!("/{}",escape(key));let mut body=json!({"op":"assert","condition":{"op":"const","value":false},"code":"E_UNKNOWN_ORIGINAL_OPERATION","value":{"op":"const","value":null}});
 for (value,t) in branches.iter().rev(){body=json!({"op":"if","condition":{"op":"compare","operator":"eq","args":[{"op":"input","path":path},{"op":"const","value":value}]},"then":t.code,"else":body});}
 let description=json!({"derivedOperationDiscriminator":path,"operationArchitectures":branches.iter().map(|(a,t)|json!({"originalOperationValue":a,"inferredBranch":t.description})).collect::<Vec<_>>(),"unknownOperationSemantics":"explicit rejection; not silent fallback"});
 architectures.push(Term{code:body,values:outputs.to_vec(),cost,sources,description,ambiguous:false,alternatives:vec![]});}
 architectures.sort_by_key(|t|(t.cost,t.code.to_string()));if architectures.len()==1{Ok(architectures.pop())}else if architectures.len()>1{let mut t=architectures.remove(0);t.ambiguous=true;t.alternatives=architectures.into_iter().map(|x|x.code).take(4).collect();Ok(Some(t))}else{Ok(None)}
}
// Recover portable, lexical-scope-closed abstractions from actual multi-stage
// source dataflow. Rename target-specific public paths to typed formal ports;
// preserve every exact acquired function and the independently replayed I/O.
fn composite_abstractions(p:&Value,donors:&[Donor],fit:&[Example],independent:&[Value],b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 if independent.len()<2{return Ok(vec![]);}let (nodes,_)=analysis::inspect_nodes(p,None)?;let mut candidates=vec![];
 fn source_dependencies(v:&Value,entries:&BTreeMap<String,usize>,out:&mut BTreeSet<usize>){match v{Value::Object(o)=>{if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(i)=v["name"].as_str().and_then(|n|entries.get(n)){out.insert(*i);}}for x in o.values(){source_dependencies(x,entries,out);}},Value::Array(a)=>for x in a{source_dependencies(x,entries,out);},_=>{}}}
 let entries=donors.iter().enumerate().map(|(i,d)|(d.entry.clone(),i)).collect::<BTreeMap<_,_>>();
 for n in nodes.iter().filter(|n|n.path.starts_with("/body")&&matches!(n.operation.as_str(),"call"|"fold"|"map"|"if")){
  let Some(expr)=p.pointer(&n.path)else{continue;};let mut used=BTreeSet::new();source_dependencies(expr,&entries,&mut used);if used.len()<2{continue;}
  candidates.push((expr.clone(),used,n.path.clone()));
 }
 candidates.sort_by_key(|(e,used,path)|(std::cmp::Reverse(used.len()),e.to_string().len(),path.clone()));let mut retained=vec![];let mut seen=BTreeSet::new();
 for (body,used,path) in candidates.into_iter().take(16){if retained.len()>=4{break;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: composite abstraction extraction".into());}
  let mut functions=BTreeMap::new();for id in &used{for(n,f)in &donors[*id].link{functions.insert(n.clone(),f.clone());}}let original=program(body,&functions);if analysis::pure_closed(&original).is_err(){continue;}
  let (nodes,_)=analysis::inspect_nodes(&original,None)?;let mut paths=BTreeSet::new();for n in nodes.iter().filter(|n|n.path.starts_with("/body")&&n.operation=="input"){let x=original.pointer(&n.path).ok_or("E_INVARIANT: abstraction source input node")?;paths.insert(x["path"].as_str().unwrap_or("").to_owned());}
  if paths.is_empty()||paths.len()>6{continue;}let names=paths.into_iter().enumerate().map(|(i,p)|(p,format!("argument_{i}"))).collect::<BTreeMap<_,_>>();
  let mut generalized=original.clone();for n in nodes.iter().filter(|n|n.path.starts_with("/body")&&n.operation=="input"){let x=generalized.pointer_mut(&n.path).ok_or("E_INVARIANT: abstraction original port")?;let old=x["path"].as_str().unwrap_or("");*x=json!({"op":"input","path":format!("/{}",names[old])});}analysis::pure_closed(&generalized)?;
  let pin=digest("control.target-source-program",&generalized)?;if !seen.insert(pin.clone()){continue;}
  let mut fit_inputs=vec![];let mut fit_outputs=vec![];let mut witnesses=vec![];let mut failed=false;
  for (input,independent_row) in fit.iter().map(|e|(&e.input,false)).chain(independent.iter().map(|r|(&r["input"],true))){
   let Some(record)=names.iter().map(|(p,name)|input.pointer(p).map(|v|(name.clone(),v.clone()))).collect::<Option<serde_json::Map<String,Value>>>()else{failed=true;break;};let args=Value::Object(record);
   let expected=match b.run(&original,input,c){Ok(r)=>r["output"].clone(),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{failed=true;break;},Err(e)=>return Err(e)};
   let actual=b.run(&generalized,&args,c)?;if actual["output"]!=expected{return Err("E_INTEGRITY: extracted formal abstraction changed source-stage behavior".into());}
   if !independent_row{fit_inputs.push(args.clone());fit_outputs.push(expected.clone());}witnesses.push(json!({"input":args,"expected":expected,"actual":actual["output"],"sourceStageReplay":true,"independentOriginalSystemInput":independent_row}));
  }
  if failed||fit_inputs.len()<3{continue;}let input=shape(&fit_inputs);let output=shape(&fit_outputs);let emitted=super::source_backends::emit(&json!({"program":generalized,"language":"python"}));let generated=emitted.ok().map(|v|v["generatedFiles"].clone()).unwrap_or(Value::Null);
  let abstraction=json!({"schema":"asterion.control.derived-composite-source-abstraction/1","program":generalized,"programDigest":pin,"inputInterface":input,"outputInterface":output,"originalSystemProgramDigest":digest("control.target-source-program",p)?,"originalStagePath":path,"originalInputRoleBindings":names,"sourceDependencies":used.iter().map(|i|json!({"root":donors[*i].root,"port":donors[*i].symbol,"programDigest":donors[*i].pin})).collect::<Vec<_>>(),"actualAbstractionReplays":witnesses,"generatedFiles":generated,"independentStageBehaviorDerivedFromOriginalSystem":true,"independentAbstractionObjectiveEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});retained.push(abstraction);
 }
 Ok(retained)
}
/// Reify actually discovered competing component expressions with exact
/// source dependency closure. They are original local-fit candidates, not
/// selected or independently qualified implementations.
fn contextual_feature_alternatives(t:&Term,donors:&[Donor],fit:&[Example],b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];let mut seen=BTreeSet::new();for body in std::iter::once(t.code.clone()).chain(t.alternatives.iter().cloned()){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original component alternative source reification".into());}b.spend(1,1)?;let mut pending=BTreeSet::new();fn calls(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}match v{Value::Object(o)=>for(k,x)in o{if v["op"]!="match"||k!="pattern"{calls(x,out);}},Value::Array(a)=>for v in a{calls(v,out)},_=>{}}}calls(&body,&mut pending);let mut used=BTreeSet::new();let mut definitions=BTreeMap::new();let mut compatible=true;
 while let Some(n)=pending.pop_first(){if definitions.contains_key(&n){continue;}let options=donors.iter().enumerate().filter(|(_,d)|d.link.contains_key(&n)).collect::<Vec<_>>();let [(i,d)]=options.as_slice()else{compatible=false;break;};if d.source_binding["actualOriginalDeclaration"].is_object()&&n!=d.entry{compatible=false;break;}used.insert(*i);for(k,v)in &d.link{if definitions.insert(k.clone(),v.clone()).is_some_and(|old|old!=*v){compatible=false;break;}}if !compatible{break;}}
 if !compatible{continue;}if used.is_empty()&&!intrinsic_mechanism::contains_invention(&t.description){continue;}let p=program(body,&definitions);if analysis::pure_closed(&p).is_err(){continue;}let pin=digest("control.target-source-program",&p)?;if !seen.insert(pin.clone()){continue;}let mut observations=vec![];let mut pass=true;for row in fit{match b.run(&p,&row.input,c){Ok(actual)if actual["output"]==row.output=>observations.push(json!({"input":row.input,"actual":actual["output"],"expected":row.output,"sourceSpan":row.span,"matched":true,"receipt":actual["receipt"]})),Ok(_)=>{pass=false;break;},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{pass=false;break;}}}if !pass{continue;}
 let dependencies=used.iter().map(|i|{let d=&donors[*i];json!({"sourceRoot":d.root,"sourcePort":d.symbol,"language":d.language,"originalSourceBinding":d.source_binding,"linkedEntry":d.entry,"exactLinkedFunctionNames":d.link.keys().collect::<Vec<_>>(),"originalProgramDigest":d.pin})}).collect::<Vec<_>>();out.push(json!({"state":"native-original-repository-feature-mechanism-contextual-candidate","program":p,"frozenNativeProgramDigest":pin,"actualOriginalFeatureFitExecution":observations,"selectedStaticSourceDependencies":dependencies.iter().filter(|d|d["originalSourceBinding"]["actualOriginalDeclaration"].is_object()).collect::<Vec<_>>(),"selectedOwnedExperienceSourceMechanisms":dependencies.iter().filter(|d|d["originalSourceBinding"]["actualRetainedCapsuleDigest"].is_string()).collect::<Vec<_>>(),"selectedOwnedCrossSourceAbstractions":dependencies.iter().filter(|d|d["originalSourceBinding"]["actualCrossSourceAbstractionDigest"].is_string()).collect::<Vec<_>>(),"actualOriginalLocalAlternativeFitEstablished":true,"actualOriginalWholeCallerSelectionEstablished":false,"actualIndependentOriginalEvidenceUsed":false}));b.memory(&json!(out))?;
 }Ok(out)
}
/// Reuse native source search for an internally inventoried repository
/// feature. Ports have already been independently linked from exact current
/// source or re-opened reviewed source receipts, never accepted as user IR.
pub(super) fn invent_repository_feature(q:&Value,fit:&[Example],ports:&[(String,source_port_inventory::Port)],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;if fit.len()<3||ports.len()>source_donor_capacity(q){return Err("E_SCOPE: original repository feature observations and linked roles require the current source resource grant".into());}
 let inputs=fit.iter().map(|e|e.input.clone()).collect::<Vec<_>>();let outputs=fit.iter().map(|e|e.output.clone()).collect::<Vec<_>>();
 if shape(&inputs)["kind"]!="record"{return Err("E_SCOPE: stable original repository feature input record required".into());}
 let mut donors=vec![];for (root,port) in ports{analysis::pure_closed(&port.program)?;let signature=&port.signature["inputProjection"];source_projection::validate(signature)?;
  let Some(args)=signature["shape"]["fields"].as_object()else{continue;};let return_shape=port.signature["returnProjection"]["shape"].clone();source_projection::matches_value_shape(&return_shape,&Value::Null)?;
  let pin=digest("control.target-source-program",&port.program)?;if pin!=port.program_digest{return Err("E_INTEGRITY: current repository linked feature source changed".into());}
  let (link,entry)=mechanism_linker::link(&port.program,&format!("repository-original-feature:{root}:{}",port.declaration.name))?;
  donors.push(Donor{root:root.clone(),symbol:port.declaration.name.clone(),language:port.declaration.language.clone(),program:port.program.clone(),names:args.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),return_shape,source_binding:json!({"actualOriginalDeclaration":port.declaration.entry,"actualOriginalSourceBinding":port.actual_source_binding}),link,entry,pin});
 }
 let (experience,_)=repository_experience_mechanisms::acquire(q,&shape(&inputs),&shape(&outputs),source_donor_capacity(q).saturating_sub(donors.len()),b,c)?;donors.extend(experience);let (abstractions,retained_abstractions,abstraction_report)=match repository_cross_source_abstraction::acquire(q,&donors,source_donor_capacity(q).saturating_sub(donors.len()),b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>(vec![],vec![],json!({"actualCrossSourceAbstractionAcquisitionUnresolved":e}))};donors.extend(abstractions);
 let mut count=0;let mut native_shared_report=Value::Null;let shared=repository_shared_synthesis_kernel::search_with_report(&inputs,&outputs,&donors,q,&objective,b,c,&mut native_shared_report,true)?;
 let latent=if shared.as_ref().is_some_and(|t|!t.ambiguous){shared.clone()}else{latent_stream_invention::search(&inputs,&outputs,q,&objective,b,c)?};
 let state=if latent.is_none(){relational_state_synthesis::search(&inputs,&outputs,q,b,c)?}else{None};
 let latent=latent.or_else(||state.clone().filter(|t|!t.ambiguous));
 let graph=if latent.is_none()&&donors.is_empty(){graph_label_algorithm_synthesis::search(&inputs,&outputs,q,b,c)?}else{None};
 let latent=latent.or_else(||graph.clone().filter(|t|!t.ambiguous));
 let recurrence=if latent.is_none()&&donors.is_empty(){grid_recurrence_synthesis::search(&inputs,&outputs,q,b,c)?}else{None};
 let (candidate,assignments,depth)=if latent.is_some()||recurrence.as_ref().is_some_and(|t|!t.ambiguous){(latent.or(recurrence),0,0)}else{let (existing,assignments,depth)=compose_grid(&inputs,&outputs,&donors,q,b,c,&mut count)?;(if existing.as_ref().is_some_and(|t|!t.ambiguous){existing}else{shared.or(state).or(graph).or(recurrence).or(existing)},assignments,depth)};
 let mut result=json!({"actualSourceRoleInventory":donors.iter().map(|d|json!({"sourceRoot":d.root,"sourcePort":d.symbol,"programDigest":d.pin,"originalSourceBinding":d.source_binding})).collect::<Vec<_>>(),"actualSourceOperandAssignments":count,"initialDirectAssignments":assignments,"completedCompositionDepth":depth,"fitOnlyOriginalObjectiveEvidence":true,"independentOriginalEvidenceUsed":false,"actualOriginalRepositoryWritten":false});result["actualNativeRepositorySharedSearch"]=native_shared_report;result["actualCrossSourceExecutableAbstractionAcquisition"]=abstraction_report;result["actualSourceBearingCrossLanguageAbstractions"]=json!(retained_abstractions);
 let Some(mut t)=candidate else{result["state"]=json!("native-original-repository-feature-mechanism-unresolved");return Ok(result);};
 if t.ambiguous&&!t.alternatives.is_empty(){let defs=donors.iter().flat_map(|d|d.link.iter().map(|(k,v)|(k.clone(),v.clone()))).collect::<BTreeMap<_,_>>();let input=shape(&inputs);
  if let Some(a)=normal(&t.code,&BTreeMap::new(),&defs,&input,0){if t.alternatives.iter().all(|v|normal(v,&BTreeMap::new(),&defs,&input,0).as_ref()==Some(&a)){t.ambiguous=false;}}
 }
 if t.ambiguous||t.sources.is_empty()&&!intrinsic_mechanism::contains_invention(&t.description){result["state"]=json!("native-original-repository-feature-mechanism-ambiguous");result["provisionalArchitecture"]=t.description.clone();result["actualCompetingExpressions"]=json!(t.alternatives);if q["nativeOriginalContextualSelectionRequested"]==true&&t.ambiguous{let alternatives=match b.investigation_slice(4){Ok(mut child)=>{let r=contextual_feature_alternatives(&t,&donors,fit,&mut child,c);b.settle_investigation(&child)?;match r{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{result["actualContextualCandidateReificationPending"]=json!(e);vec![]},Err(e)=>return Err(e)}},Err(e)=>{result["actualContextualCandidateReificationPending"]=json!(e);vec![]}};result["actualBoundedContextualProgramCandidates"]=json!(alternatives);result["actualContextualCandidateDiscoveryCompletenessEstablished"]=json!(false);}return Ok(result);}
 let mut defs=BTreeMap::new();for i in &t.sources{for(k,v)in &donors[*i].link{if defs.insert(k.clone(),v.clone()).is_some(){return Err("E_INTEGRITY: repository feature source namespace collision".into());}}}
 let p=program(t.code,&defs);analysis::pure_closed(&p)?;let mut fit_evidence=vec![];
 for row in fit{let r=b.run(&p,&row.input,c)?;if r["output"]!=row.output{return Err("E_INTEGRITY: newly invented repository feature failed original fit".into());}fit_evidence.push(json!({"input":row.input,"actual":r["output"],"expected":row.output,"sourceSpan":[row.span.0,row.span.1],"matched":true,"receipt":r["receipt"]}));}
 result["state"]=json!("native-original-repository-feature-mechanism-frozen");result["frozenNativeProgramDigest"]=json!(digest("control.target-source-program",&p)?);result["program"]=p;result["actualOriginalFeatureFitExecution"]=json!(fit_evidence);result["derivedPublicInputInterface"]=shape(&inputs);result["derivedPublicOutputInterface"]=shape(&outputs);result["inferredArchitecture"]=t.description;
 let actual_dependencies=t.sources.iter().map(|i|{let d=&donors[*i];json!({"sourceRoot":d.root,"sourcePort":d.symbol,"language":d.language,"originalSourceBinding":d.source_binding,"linkedEntry":d.entry,"exactLinkedFunctionNames":d.link.keys().collect::<Vec<_>>(),"originalProgramDigest":d.pin})}).collect::<Vec<_>>();result["selectedStaticSourceDependencies"]=json!(actual_dependencies.iter().filter(|d|d["originalSourceBinding"]["actualOriginalDeclaration"].is_object()).collect::<Vec<_>>());result["selectedOwnedExperienceSourceMechanisms"]=json!(actual_dependencies.iter().filter(|d|d["originalSourceBinding"]["actualRetainedCapsuleDigest"].is_string()).collect::<Vec<_>>());result["selectedOwnedCrossSourceAbstractions"]=json!(actual_dependencies.iter().filter(|d|d["originalSourceBinding"]["actualCrossSourceAbstractionDigest"].is_string()).collect::<Vec<_>>());
 Ok(result)
}
/// The same shared native grammar can synthesize a source-observed typed
/// intermediate scalar, collection or record, without a new application family.
/// Actual causal source observations may require a new lexical algorithm,
/// not an output literal or a pre-existing source operator.
pub(super) fn invent_causal_lexical_mechanisms(inputs:&[Value],allowed:&[Vec<Value>],q:&Value,objective:&str,b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{repository_shared_synthesis_kernel::constrained_local_repair(inputs,allowed,q,objective,b,c)}
pub(super) fn invent_source_role_adapter(q:&Value,fit:&[Example],b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{let inputs=fit.iter().map(|r|r.input.clone()).collect::<Vec<_>>();let outputs=fit.iter().map(|r|r.output.clone()).collect::<Vec<_>>();let Some(term)=repository_shared_synthesis_kernel::search(&inputs,&outputs,&[],q,"Derive the typed source-observed intermediate representation from the actual producer result",b,c)?else{return Ok(None);};if term.ambiguous{return Ok(None);}let p=program(term.code,&BTreeMap::new());analysis::pure_closed(&p)?;Ok(Some(json!({"program":p,"frozenProgramDigest":digest("control.target-source-program",&p)?,"construction":term.description,"actualIndependentWholeApplicationBehaviorEstablished":false})))}
pub(super) fn unified_deficiency_requirements(q:&Value)->Result<(BTreeSet<String>,Value),String>{repository_shared_synthesis_kernel::deficiency(q)}
pub(super) fn replay_synthesized_ui_action(plan:&Value,input:&Value,expected:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{synthesized_interaction_ui::independent_replay(plan,input,expected,b,c)}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{let objective=nonempty(q,"objective")?;let mut fit=examples_with_grant(&objective,q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/3,c)?;let correction=super::whole_project_goal::rederive_original_verification_fit(q,&objective,&mut fit)?;let mut result=run_with_fit(q,fit,None,c)?;if correction.is_object(){if let Some(rows)=result["objectiveExamples"].as_array_mut(){for row in rows{if correction["actualOriginalRequirementCounterexampleFitRows"].as_array().into_iter().flatten().any(|r|r["input"]==row["input"]){row["actualSourceDerivedOriginalRequirementCounterexample"]=json!(true);row["actualOwnerSuppliedExample"]=json!(false);row["actualIndependentHeldOutcome"]=json!(false);}}}result["actualOriginalRequirementCounterexampleConstructionEvidence"]=correction;}Ok(result)}
/// Internally derived fit constraints are not owner-provided examples or
/// independently labeled evaluation. Keep the exact original objective and
/// independently qualify all emitted mechanisms as before.
pub(super) fn run_with_fit(q:&Value,fit:Vec<Example>,derived:Option<&Value>,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;let mut b=Budget::new(q)?;b.memory(q)?;if q.get("histories").is_some()||q.get("program").is_some()||q.get("operators").is_some()||q.get("stateField").is_some(){return Err("E_SCOPE: source invention derives wiring and state roles independently".into());}
 if fit.len()<3{let donors=acquire(q,&mut b,c)?;return goal_architecture::discover(q,&objective,&root,&fit,&donors,&mut b,c);}
 let inputs=fit.iter().map(|e|e.input.clone()).collect::<Vec<_>>();let outputs=fit.iter().map(|e|e.output.clone()).collect::<Vec<_>>();let input_shape=shape(&inputs);let output_shape=shape(&outputs);if input_shape["kind"]!="record"||output_shape["kind"]!="record"{return Err("E_SCOPE: stable original public record examples required".into());}
 let no_prior_components=["reviewedSourceRepositories","reviewedInventedAlgorithms","reviewedCompositeAbstractions"].iter().all(|k|q[*k].as_array().is_none_or(|a|a.is_empty()));let mut donors=if no_prior_components{vec![]}else{acquire(q,&mut b,c)?};let (experience,retained_experience)=repository_experience_mechanisms::acquire(q,&input_shape,&output_shape,source_donor_capacity(q).saturating_sub(donors.len()),&mut b,c)?;donors.extend(experience);let (abstractions,retained_abstractions,abstraction_report)=match repository_cross_source_abstraction::acquire(q,&donors,source_donor_capacity(q).saturating_sub(donors.len()),&mut b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>(vec![],vec![],json!({"actualCrossSourceAbstractionAcquisitionUnresolved":e}))};donors.extend(abstractions);let no_prior_components=donors.is_empty();let mut total_assignments=0;
 let operation_goal=objective.split('{').next().unwrap_or(&objective).to_ascii_lowercase();let explicit_operations=operation_goal.split(|c:char|!c.is_alphabetic()).any(|x|matches!(x,"operations"|"commands"|"actions"|"workflows"));
 let mut native_shared_report=Value::Null;let shared=repository_shared_synthesis_kernel::search_with_report(&inputs,&outputs,&donors,q,&objective,&mut b,c,&mut native_shared_report,true)?;
 let latent=if shared.as_ref().is_some_and(|t|!t.ambiguous){shared.clone()}else{latent_stream_invention::search(&inputs,&outputs,q,&objective,&mut b,c)?};
 let state=if latent.is_none(){relational_state_synthesis::search(&inputs,&outputs,q,&mut b,c)?}else{None};
 let latent=latent.or_else(||state.clone().filter(|t|!t.ambiguous));
 let graph=if latent.is_none()&&!explicit_operations&&donors.is_empty(){graph_label_algorithm_synthesis::search(&inputs,&outputs,q,&mut b,c)?}else{None};
 let latent=latent.or_else(||graph.clone().filter(|t|!t.ambiguous));
 let recurrence=if latent.is_none()&&!explicit_operations&&donors.is_empty(){grid_recurrence_synthesis::search(&inputs,&outputs,q,&mut b,c)?}else{None};
 let early=if latent.is_some(){latent}else if explicit_operations{dispatch_system(&inputs,&outputs,&donors,q,&mut b,c,&mut total_assignments)?}else{recurrence.clone().filter(|t|!t.ambiguous)};
 let (term,assignments,depth_done)=if early.is_some(){(early,0,0)}else{let (direct,assignments,depth_done)=compose_grid(&inputs,&outputs,&donors,q,&mut b,c,&mut total_assignments)?;let t=if direct.as_ref().is_some_and(|t|!t.ambiguous){direct}else{shared.or(state).or(graph).or(recurrence).or(direct)};(t,assignments,depth_done)};
 let mut result=json!({"schema":"asterion.control.invented-source-system/1","originalObjective":objective,"sourceRoot":root,"objectiveExamples":fit.iter().map(|e|json!({"sourceSpan":[e.span.0,e.span.1],"input":e.input,"output":e.output})).collect::<Vec<_>>(),"derivedPublicInputInterface":input_shape,"derivedPublicOutputInterface":output_shape,"originalOperatorPortsInventoried":donors.iter().map(|d|json!({"root":d.root,"port":d.symbol,"programDigest":d.pin})).collect::<Vec<_>>(),"originalMultilingualSourcePorts":donors.iter().map(|d|json!({"root":d.root,"port":d.symbol,"language":d.language,"sourceBinding":d.source_binding,"typedReturnShape":d.return_shape})).collect::<Vec<_>>(),"actualSourceOperandAssignments":total_assignments,"initialDirectOperandAssignments":assignments,"completedCompositionDepth":depth_done,"manuallySuppliedSourceWiring":false,"originalMechanismFromIntrinsicProductionBasis":no_prior_components,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false,"actualTargetPackageCompilationEstablished":false,"naturalLanguageObjectiveInterpretationProven":false});
 result["actualReviewedNativeExperienceSourceCorpus"]=retained_experience;result["actualNativeRepositorySharedSearch"]=native_shared_report;result["actualCrossSourceExecutableAbstractionAcquisition"]=abstraction_report;result["actualSourceBearingCrossLanguageAbstractions"]=json!(retained_abstractions);result["actualExperienceIndependentIdentity"]=json!({"sourceRoot":q["independentEvaluationDocument"]["sourceRoot"],"sha256":q["independentEvaluationDocument"]["sha256"]});
 if let Some(model)=derived{result["objectiveExamples"]=json!([]);result["sourceDerivedConstraintFitEvidence"]=model["fitEvidence"].clone();result["sourceDerivedConstraintCasesAreIndependentOriginalEvaluation"]=json!(false);}
 if explicit_operations||q["reviewedInventedAlgorithms"].as_array().is_some_and(|x|!x.is_empty()){
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;
 result["originalObligationContract"]=language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?;
 }
 let Some(mut t)=term else{result["state"]=json!("native-source-system-objective-unresolved");return Ok(result);};
 if t.ambiguous&&!t.alternatives.is_empty()&&t.alternatives.len()<4{let mut defs=BTreeMap::new();for donor in &donors{for(k,v)in &donor.link{defs.insert(k.clone(),v.clone());}}if let Some(a)=normal(&t.code,&BTreeMap::new(),&defs,&input_shape,0){if t.alternatives.iter().all(|alt|normal(alt,&BTreeMap::new(),&defs,&input_shape,0).as_ref()==Some(&a)){t.ambiguous=false;result["sourceAssociativeStringEquivalenceEstablished"]=json!(true);result["provedEquivalentSourceArchitectureAlternatives"]=json!(t.alternatives.len());}}}
 if t.ambiguous&&!t.alternatives.is_empty(){if let Some(model)=derived{
   let mut matches=vec![];let mut evaluated=vec![];let mut defs=BTreeMap::new();for d in &donors{for(k,v)in &d.link{defs.insert(k.clone(),v.clone());}}
   let mut distinct=BTreeSet::new();for code in std::iter::once(t.code.clone()).chain(t.alternatives.iter().cloned()){if !distinct.insert(code.to_string()){continue;}let p=program(code.clone(),&defs);if analysis::pure_closed(&p).is_err(){continue;}let mut rows=vec![];let mut all=true;
     for row in model["falsificationCases"].as_array().into_iter().flatten(){match b.run(&p,&row["input"],c){Ok(v)=>{let matched=v["output"]==row["output"];all&=matched;rows.push(json!({"input":row["input"],"derivedRequirementExpected":row["output"],"actualCandidateOutput":v["output"],"matched":matched,"independentOriginalEvidence":false}));},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{all=false;rows.push(json!({"input":row["input"],"actualNativeFailure":e,"matched":false}));},Err(e)=>return Err(e)}}
     evaluated.push(json!({"candidateProgramDigest":digest("control.target-source-program",&p)?,"modelFalsificationAllMatched":all,"observations":rows}));if all{matches.push((code,rows));}
   }
   result["actualCompetingArchitecturesComparedByDerivedModelConstraints"]=json!(evaluated);
   if matches.len()==1{let (chosen,rows)=matches.remove(0);let mut dependencies=BTreeSet::new();fn deps(v:&Value,donors:&[Donor],out:&mut BTreeSet<usize>){if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(i)=donors.iter().position(|d|v["name"]==d.entry){out.insert(i);}}match v{Value::Object(o)=>for x in o.values(){deps(x,donors,out)},Value::Array(a)=>for x in a{deps(x,donors,out)},_=>{}}}deps(&chosen,&donors,&mut dependencies);
     t.code=chosen;t.sources=dependencies;t.ambiguous=false;t.alternatives.clear();t.description=json!({"inventedIntrinsicMechanism":"unique architecture selected by original-derived model constraints","selectedActualProgramExpression":t.code,"priorFitArchitectureHypothesis":t.description,"independentOriginalEvidenceUsedForSelection":false});
     result["actualSourceDerivedConstraintFalsificationReplay"]=json!(rows);result["sourceDerivedModelFalsificationAllMatched"]=json!(true);
   }
 }}
 let intrinsic_invented=intrinsic_mechanism::contains_invention(&t.description);result["nativeIntrinsicMechanismInvented"]=json!(intrinsic_invented);if t.ambiguous||t.sources.is_empty()&&!intrinsic_invented{result["state"]=json!("native-source-system-objective-architecture-ambiguous");result["provisionalArchitectureHypothesis"]=t.description.clone();
 let mut funcs=BTreeMap::new();for d in &donors{for(k,v)in &d.link{if funcs.insert(k.clone(),v.clone()).is_some(){return Err("E_INTEGRITY: source callable namespace collision".into());}}}
 let a=program(t.code.clone(),&funcs);let candidates=t.alternatives.iter().map(|code|program(code.clone(),&funcs)).collect::<Vec<_>>();let mut questions=vec![];let mut used=BTreeSet::new();
 for row in source_constraint_case_formulation::candidates(&inputs,&objective,48){let input=&row["input"];if questions.len()>=4{break;}if !used.insert(input.to_string()){continue;}
 let mut predicted=vec![];for candidate in std::iter::once(&a).chain(candidates.iter()){let output=match b.run(candidate,input,c){Ok(v)=>v["output"].clone(),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>json!({"actualNativePredictionFailure":e}),Err(e)=>return Err(e)};if !predicted.contains(&output){predicted.push(output);}}
 if predicted.len()>1{questions.push(json!({"newInput":input,"actualSourceDerivedFalsificationDimension":row["derivedFalsificationDimension"],"originalTypedInputPath":row["originalTypedInputPath"],"differentPredictedPublicOutputs":predicted,"actualExpectedOutputUnknown":true,"requiresIndependentOriginalObjectiveEvidence":true}));}
 }
 result["nativeDiscriminatingObjectiveQuestions"]=json!(questions);result["independentAcceptanceUsedToChooseArchitecture"]=json!(false);result["receipt"]=b.receipt();return Ok(result);}
 let mut funcs=BTreeMap::new();for i in &t.sources{for(k,v)in &donors[*i].link{if funcs.insert(k.clone(),v.clone()).is_some(){return Err("E_INTEGRITY: original callable namespace collision".into());}}}let p=program(t.code,&funcs);analysis::pure_closed(&p)?;let mut fit_executions=Vec::new();for e in &fit{let actual=b.run(&p,&e.input,c)?;if actual["output"]!=e.output{return Err("E_INTEGRITY: emitted source system changed original objective observations".into());}fit_executions.push(json!({"input":e.input,"expected":e.output,"actual":actual["output"],"matched":true,"originalSourceSpan":[e.span.0,e.span.1],"actualExecutionReceipt":actual["receipt"]}));}
 if result["sourceDerivedModelFalsificationAllMatched"]!=true{if let Some(model)=derived{let mut observations=vec![];let mut consistent=true;
   for row in model["falsificationCases"].as_array().into_iter().flatten(){let actual=b.run(&p,&row["input"],c)?;let matched=actual["output"]==row["output"];consistent&=matched;observations.push(json!({"input":row["input"],"derivedRequirementExpected":row["output"],"actualCandidateOutput":actual["output"],"matched":matched,"independentOriginalEvidence":false}));}
   result["actualSourceDerivedConstraintFalsificationReplay"]=json!(observations);result["sourceDerivedModelFalsificationAllMatched"]=json!(consistent);
   if !consistent{result["state"]=json!("native-frozen-source-system-failed-derived-constraint-falsification");result["receipt"]=b.receipt();return Ok(result);}
 }}
 let interface_candidate=match synthesized_interaction_ui::derive(q,&p,&fit,&objective,derived.is_some(),&mut b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{result["synthesizedInteractionDiscoveryBlocker"]=json!(e);None}};
 if let Some((_,plan))=&interface_candidate{result["synthesizedInteractionNavigation"]=plan.clone();}
 if derived.is_some(){
   if polyglot_native_graph::requested(&objective){let durable=super::repository_autodiscovery::words(&objective).iter().any(|w|matches!(w.as_str(),"durable"|"persist"|"persistent"|"resume"|"restart"));let mut states=vec![];if durable{for(k,v)in input_shape["fields"].as_object().into_iter().flatten(){if output_shape["fields"].get(k)==Some(v)&&fit.iter().any(|r|r.input[k]!=r.output[k]){states.push(k.clone());}}}let state=if states.len()==1{states.first().map(String::as_str)}else{None};result["derivedStateRoundtripPort"]=json!(state);result["durableRepresentationUnresolved"]=json!(durable&&state.is_none());if !q["reviewedServiceContractDocument"].is_null()||!q["reviewedServiceContractDocuments"].is_null(){result["actualOriginalEffectHostStillRequiresIndependentQualification"]=json!(true);}let proposed=polyglot_native_graph::synthesize(&p,&fit,&input_shape,&output_shape,state,&objective,&mut b,c);result["frozenProgramDigest"]=json!(digest("control.target-source-program",&p)?);result["program"]=p.clone();result["actualNativeWholeFitReplay"]=json!(fit_executions);result["completeTargetSourcePackage"]=json!(false);result["actualIndependentOriginalBehaviorEstablished"]=json!(false);result["actualWholeOriginalObjectiveFulfillmentEstablished"]=json!(false);match proposed{Ok(Some((files,report,reassembled)))=>{result["generatedFiles"]=json!(files);result["targetLanguageSelection"]=report;result["actualReassembledNativeCrossLanguageProgram"]=reassembled;result["state"]=json!("native-original-constraint-polyglot-source-proposed-independent-evidence-required");},Ok(None)=>{result["state"]=json!("native-original-constraint-polyglot-source-lowering-unresolved");},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{result["actualPolyglotComponentLoweringBlocker"]=json!(e);result["state"]=json!("native-original-constraint-polyglot-source-lowering-unresolved");}}result["receipt"]=b.receipt();return Ok(result);}
   let target=q["targetLanguage"].as_str().and_then(super::source_backends::canonical).or_else(||{let terms=super::repository_autodiscovery::words(&objective);["rust","go","kotlin","java","python","typescript","javascript"].into_iter().find(|name|terms.contains(*name))}).unwrap_or("python");
   let pin=digest("control.target-source-program",&p)?;
   let emitted=super::source_backends::emit(&json!({"program":p,"language":target}));
   let mut module_candidate=None;
   {match synthesized_module_graph::derive(&p,&fit,&objective,target,&mut b,c){Ok(v)=>module_candidate=v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>result["sourceModuleDecompositionBlocker"]=json!(e)}}
   if let Some((_,manifest))=&module_candidate{result["synthesizedSourceModuleGraph"]=manifest.clone();}
   result["frozenProgramDigest"]=json!(pin);result["program"]=p;result["inferredArchitecture"]=t.description.clone();result["actualNativeWholeFitReplay"]=json!(fit_executions);
   result["targetLanguageSelection"]=json!({"selectedLanguage":target,"directNativeProgramEmission":true});result["targetLanguage"]=json!(target);
   result["sourceGeneratedFromActualSynthesizedProgram"]=json!(true);result["ordinaryApplicationOutputTemplateUsed"]=json!(false);
   result["completeTargetSourcePackage"]=json!(false);result["actualIndependentOriginalBehaviorEstablished"]=json!(false);result["actualWholeOriginalObjectiveFulfillmentEstablished"]=json!(false);
   if let Some((files,_))=module_candidate{result["generatedFiles"]=json!(files);result["state"]=json!("native-original-constraint-program-direct-source-proposed-independent-evidence-required");}
   else{match emitted{Ok(e)=>{result["generatedFiles"]=e["generatedFiles"].clone();result["state"]=json!("native-original-constraint-program-direct-source-proposed-independent-evidence-required");},Err(e)=>{result["actualTargetSourceLoweringBlocker"]=json!(e);result["state"]=json!("native-original-constraint-program-source-lowering-unresolved");}}}
   if let Some((ui,_))=interface_candidate{if !ui.is_empty(){if let Some(files)=result["generatedFiles"].as_array_mut(){files.extend(ui);result["actualInteractionUiSourceGenerated"]=json!(true);}}}
   result["receipt"]=b.receipt();return Ok(result);
 }
 let pin=digest("control.target-source-program",&p)?;result["frozenProgramDigest"]=json!(pin);result["qualifiedRecoveredSourcePorts"]=q["qualifiedRecoveredSourcePorts"].clone();result["reviewedInventedAlgorithms"]=q["reviewedInventedAlgorithms"].clone();result["reviewedCompositeAbstractions"]=q["reviewedCompositeAbstractions"].clone();result["inferredArchitecture"]=t.description.clone();result["independentlyWiredSourcePortCount"]=json!(t.sources.len());result["actualSelectedCrossSourceAbstractionDigests"]=json!(t.sources.iter().filter_map(|i|donors[*i].source_binding["actualCrossSourceAbstractionDigest"].as_str()).collect::<Vec<_>>());
 let selected_experience=selected_native_experience(&donors,&t.sources);
 result["actualSelectedNativeExperienceSourceMechanisms"]=json!(selected_experience.iter().map(|d|{let mut receipt=d.clone();receipt.as_object_mut().unwrap().remove("originalEvidenceSources");receipt}).collect::<Vec<_>>());
 let lower=objective.to_ascii_lowercase();let durable=lower.split(|c:char|!c.is_alphabetic()).any(|w|matches!(w,"durable"|"persist"|"persistent"|"resume"|"restart"));let mut eligible_state=vec![];if durable{for(k,v)in input_shape["fields"].as_object().unwrap(){if output_shape["fields"].get(k)==Some(v)&&fit.iter().any(|e|e.input[k]!=e.output[k]){eligible_state.push(k.clone());}}}
 let state=if eligible_state.len()==1{eligible_state.first().map(String::as_str)}else{None};result["derivedStateRoundtripPort"]=json!(state);result["durabilityRequested"]=json!(durable);result["durableRepresentationUnresolved"]=json!(durable&&state.is_none());
 let mut independent=vec![];let mut native_all=true;if let Some(doc)=q.get("independentEvaluationDocument"){let text=nonempty(doc,"text")?;let hash=asterion_store::persistence::hash(text.as_bytes());let held_root=doc["sourceRoot"].as_str().unwrap_or("");let overlaps_selected=t.sources.iter().any(|i|{let(roots,pins)=repository_cross_source_abstraction::lineage(&donors[*i]);roots.iter().any(|r|r==held_root)||pins.contains(&hash)});if overlaps_selected||doc["sha256"]!=hash||doc["sourceRoot"]==root||donors.iter().any(|d|doc["sourceRoot"]==d.root||doc["sourceRoot"]==d.source_binding["originalObjectiveSourceRoot"]||doc["sourceRoot"]==d.source_binding["objectiveSourceRoot"]||doc["sourceRoot"]==d.source_binding["independentSourceRoot"]||doc["sha256"]==d.source_binding["objectiveSha256"]||doc["sha256"]==d.source_binding["independentSha256"])||hash==asterion_store::persistence::hash(objective.as_bytes()){return Err("E_PROVENANCE: independently sourced original acceptance document required".into());}let held=examples_with_grant(&text,b.memory_limit()/3,c)?;let seen=inputs.iter().map(Value::to_string).collect::<BTreeSet<_>>();for e in &held{if seen.contains(&e.input.to_string()){return Err("E_PROVENANCE: acceptance observation reused fitting input".into());}let answer=b.run(&p,&e.input,c)?;let matched=answer["output"]==e.output;native_all&=matched;independent.push(json!({"input":e.input,"expected":e.output,"actual":answer["output"],"matched":matched,"sourceSpan":[e.span.0,e.span.1],"sourceSha256":hash,"executionReceipt":answer["receipt"]}));}}
 result["actualNativeIndependentOutcomeComparisons"]=json!(independent);
 result["independentFrozenObjectiveEvaluation"]=json!(independent);
 result["actualNativeInterpretedIndependentBehaviorEstablished"]=json!(native_all&&independent.len()>=2);result["actualCrossSourceAbstractionCurrentObjectiveQualification"]=json!({"actualSelectedSourceAbstractionDigests":result["actualSelectedCrossSourceAbstractionDigests"],"actualIndependentTargetOutcomeCount":independent.len(),"actualFrozenTargetProgramDigest":pin,"actualSourceAbstractionSelectedAndIndependentTargetEvidenceMatched":native_all&&independent.len()>=2&&result["actualSelectedCrossSourceAbstractionDigests"].as_array().is_some_and(|r|!r.is_empty()),"actualSeparateTargetArchitectureReplayPassed":Value::Null,"externalEffectsAuthorized":false});
 let pure_no_extra_workflow=!durable&&["reviewedServiceContractDocument","reviewedEffectProtocolContract","independentEffectWorkflowDocument","independentStateWorkflowDocument","independentMultiResourceWorkflowDocument"].iter().all(|key|q[*key].is_null())&&q["reviewedServiceContractDocuments"].as_array().is_none_or(Vec::is_empty);
 if native_all&&pure_no_extra_workflow&&independent.len()>=2{
  result["program"]=p.clone();repository_portable_qualification::qualify(q,&root,&objective,&p,&pin,&fit_executions,&independent,&selected_experience,&donors,&t.sources,memory,c,&mut result)?;
 }
 result["receipt"]=b.receipt();
 if !native_all{result["completeTargetSourcePackage"]=json!(false);result["state"]=json!("native-frozen-source-system-failed-independent-objective-evaluation");return Ok(result);}
 let mut package_assessment_incomplete=false;
 let mut partitioned=None;
 let explicit_target=q["targetLanguage"].as_str().and_then(super::source_backends::canonical).or_else(||{let terms=super::repository_autodiscovery::words(&operation_goal);let names=["python","rust","go","kotlin","java","typescript","javascript","cpp"];let matched=names.into_iter().filter(|n|terms.contains(*n)).collect::<Vec<_>>();(matched.len()==1).then(||matched[0])});
 if let Some(target)=explicit_target.filter(|_|!durable){match synthesized_module_graph::derive(&p,&fit,&objective,target,&mut b,c){Ok(v)=>partitioned=v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{if e.starts_with("E_RESOURCE")&&result["actualNativeComputationIndependentlyQualified"]==true{package_assessment_incomplete=true;}result["sourceModuleDecompositionBlocker"]=json!(e);}}}
 if let Some((_,m))=&partitioned{result["synthesizedSourceModuleGraph"]=m.clone();}
 let polyglot_requested=polyglot_native_graph::requested(&objective);let polyglot_candidate=if polyglot_requested{match polyglot_native_graph::synthesize(&p,&fit,&input_shape,&output_shape,state,&objective,&mut b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_RESOURCE")&&result["actualNativeComputationIndependentlyQualified"]!=true=>return Err(e),Err(e)=>{if e.starts_with("E_RESOURCE"){package_assessment_incomplete=true;}result["actualPolyglotComponentLoweringBlocker"]=json!(e);None}}}else{None};if let Some((_,manifest,assembled))=&polyglot_candidate{result["actualFrozenPolyglotComponentGraph"]=manifest.clone();result["actualReassembledNativeCrossLanguageProgram"]=assembled.clone();}

 let native_independent=independent.clone();let mut all=true;
 for row in &mut independent{let input=row["input"].clone();let expected=row["expected"].clone();
  let architecture_replay=if let Some((_,m))=&partitioned{match b.run(&m["moduleReassembledNativeProgram"],&input,c){
   Ok(r)=>{let matched=r["output"]==expected;all&=matched;json!({"actual":r["output"],"matched":matched,"receipt":r["receipt"]})},
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_RESOURCE")&&result["actualNativeComputationIndependentlyQualified"]!=true=>return Err(e),
   Err(e)=>{if e.starts_with("E_RESOURCE"){package_assessment_incomplete=true;json!({"state":"resource-renewal-required","blocker":e})}else{all=false;json!({"matched":false,"actualOriginalSourceArchitectureExecutionBlocker":e})}}
  }}else{Value::Null};
  let polyglot_replay=if let Some((_,_,assembled))=&polyglot_candidate{match b.run(assembled,&input,c){
   Ok(r)=>{let matched=r["output"]==expected;all&=matched;json!({"actual":r["output"],"matchedOriginalIndependentOutcome":matched,"receipt":r["receipt"]})},
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_RESOURCE")&&result["actualNativeComputationIndependentlyQualified"]!=true=>return Err(e),
   Err(e)=>{if e.starts_with("E_RESOURCE"){package_assessment_incomplete=true;json!({"state":"resource-renewal-required","blocker":e})}else{all=false;json!({"matchedOriginalIndependentOutcome":false,"actualOriginalCrossLanguageExecutionBlocker":e})}}
  }}else{Value::Null};
  let ui_replay=if let Some((_,plan))=&interface_candidate{match synthesized_interaction_ui::independent_replay(plan,&input,&expected,&mut b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||result["actualNativeComputationIndependentlyQualified"]!=true=>return Err(e),Err(e)=>{if e.starts_with("E_RESOURCE"){package_assessment_incomplete=true;}else{all=false;}Some(json!({"matched":false,"actualOriginalInteractionAdapterExecutionBlocker":e}))}}}else{None};
  row["independentReassembledNativeModuleReplay"]=architecture_replay;row["independentReassembledCrossLanguageNativeReplay"]=polyglot_replay;row["independentSynthesizedUiActionAdapterReplay"]=json!(ui_replay);
 }
 result["independentFrozenObjectiveEvaluation"]=json!(independent);result["actualCrossSourceAbstractionCurrentObjectiveQualification"]=json!({"actualSelectedSourceAbstractionDigests":result["actualSelectedCrossSourceAbstractionDigests"],"actualIndependentTargetOutcomeCount":independent.len(),"actualFrozenTargetProgramDigest":pin,"actualSourceAbstractionSelectedAndIndependentTargetEvidenceMatched":native_all&&independent.len()>=2&&result["actualSelectedCrossSourceAbstractionDigests"].as_array().is_some_and(|r|!r.is_empty()),"actualSeparateTargetArchitectureReplayPassed":all&&!package_assessment_incomplete,"externalEffectsAuthorized":false});
 result["receipt"]=b.receipt();
 if !all{result["completeTargetSourcePackage"]=json!(false);result["state"]=json!("native-frozen-source-system-failed-independent-objective-evaluation");return Ok(result);}
 if package_assessment_incomplete{result["completeTargetSourcePackage"]=json!(false);result["actualTargetSourceArchitectureResourceRenewalRequired"]=json!(true);result["state"]=json!("native-source-system-target-platform-package-unresolved");return Ok(result);}

 let workflows=super::inferred_state_workflow::qualify(q,&objective,state,&input_shape,&p,&mut b,c)?;let workflow_required=durable&&t.description.get("derivedOperationDiscriminator").is_some();
 if workflows.as_ref().is_some_and(|x|x["allOriginalWorkflowObservationsMatched"]!=true){result["state"]=json!("native-frozen-source-system-failed-independent-state-workflow");result["independentStateWorkflowEvaluation"]=json!(workflows);return Ok(result);}
 let workflow_qualified=!workflow_required||workflows.is_some();result["independentStateWorkflowEvaluation"]=json!(workflows);result["independentStateWorkflowRequired"]=json!(workflow_required);result["independentStateWorkflowDocument"]=q["independentStateWorkflowDocument"].clone();
 match composite_abstractions(&p,&donors,&fit,&independent,&mut b,c){Ok(abstractions)=>result["derivedCompositeSourceAbstractions"]=json!(abstractions),Err(e)if e.starts_with("E_RESOURCE")&&result["actualNativeComputationIndependentlyQualified"]==true=>{result["actualCompositeSourceAbstractionResourceRenewalRequired"]=json!(e);result["completeTargetSourcePackage"]=json!(false);result["state"]=json!("native-source-system-target-platform-package-unresolved");result["receipt"]=b.receipt();return Ok(result);},Err(e)=>return Err(e)};
 let effects=super::source_effect_architecture::qualify(q,&objective,&input_shape,state,&p,&mut b,c)?;result["effectArchitecture"]=json!(effects);
 if !pure_no_extra_workflow&&native_all&&effects.is_none()&&!durable&&workflow_qualified&&independent.len()>=2{
  result["program"]=p.clone();repository_portable_qualification::qualify(q,&root,&objective,&p,&pin,&fit_executions,&native_independent,&selected_experience,&donors,&t.sources,memory,c,&mut result)?;
 }
 let (mut files,language,complete_package)=if polyglot_requested{match (polyglot_candidate,effects.as_ref()){(Some((files,report,_)),None)=>(files,report,false),(Some((graph_files,report,_)),Some(effect))=>{match packages::polyglot_effect_coordinator_package(&p,state,&input_shape,&output_shape,&objective,&independent,effect,graph_files,report){Ok(v)=>v,Err(e)=>{result["actualCrossLanguageEffectBoundaryUnresolved"]=json!(e);(vec![],json!({"selectedLanguage":"polyglot-local","actualBackendBlocker":"Original source-reviewed effect host could not admit the actual cross-language pure component graph; no substitute host selected"}),false)}}},(None,_)=>(vec![],json!({"selectedLanguage":Value::Null,"actualBackendBlocker":"Actual original requested cross-language component ownership/representation unresolved"}),false)}}else{match packages::select(&p,state,&input_shape,&output_shape,&objective,&donors,&t.sources,&independent,effects.as_ref()){Ok(v)=>v,Err(e)if result["actualNativeComputationIndependentlyQualified"]==true&&!e.starts_with("E_CANCELLED")&&!e.starts_with("E_INTEGRITY")&&!e.starts_with("E_PROVENANCE")=>{result["actualTargetSourceLoweringBlocker"]=json!(e);(vec![],json!({"selectedLanguage":Value::Null,"actualBackendBlocker":"Requested target package remains unresolved; independently assessed native computation retained separately"}),false)},Err(e)=>return Err(e)}};
 if effects.is_none()&&!durable{if let Some((modules,manifest))=partitioned{
  if language["selectedLanguage"]==manifest["targetLanguage"]&&language["selectedLanguage"]!="python"&&!complete_package&&language["targetPlatform"].is_null()&&!files.is_empty(){
   files=modules.clone();result["actualPackageUsesSynthesizedModuleGraph"]=json!(true);
  }
  if language["selectedLanguage"]=="rust"&&manifest["targetLanguage"]=="rust"&&complete_package{
   if let (Some(root),Some(engine))=(modules.iter().find(|f|f["path"]=="source_program.rs"),files.iter_mut().find(|f|f["path"]=="src/engine.rs")){
    *engine=file("src/engine.rs",nonempty(root,"source")?);
    for f in modules.iter().filter(|f|f["path"].as_str().is_some_and(|p|p.ends_with(".rs")&&p!="source_program.rs")){
     files.push(file(&format!("src/engine/{}",nonempty(f,"path")?),nonempty(f,"source")?));
    }
    let mut m=manifest.clone();m["actualPackageEntrySourcePath"]=json!("src/engine.rs");m["actualPackageSourceModuleDirectory"]=json!("src/engine");
    m["actualPackageCompilerDescriptor"]=json!({"executable":"cargo","argv":["check","--offline"],"workingDirectory":".","actualExecutionAuthorized":false,"actualCompilationEstablished":false});
    files.push(file("source_module_graph.json",m.to_string()));result["synthesizedSourceModuleGraph"]=m;result["actualPackageUsesSynthesizedModuleGraph"]=json!(true);
   }
  }
  if language["selectedLanguage"]=="javascript"&&manifest["targetLanguage"]=="javascript"&&complete_package{
   // Preserve the established CommonJS executable package: the direct
   // alternate graph is ES modules and must not silently change its ABI.
   result["isolatedDirectSynthesizedModuleSourceAlternative"]=json!(modules);
  }
  if language["selectedLanguage"]=="python"&&manifest["targetLanguage"]=="python"{
  // Existing generic CLI/ABI remains; only replace the computation engine
  // with the exact independently partitioned emitted program. Historical
  // /problem ABI has a special facade and must remain unchanged.
  let abi=super::source_backends::emit(&json!({"program":p,"language":"python"}))?;
  if abi["pythonInputAbi"]=="exact complete native input value"{
   if modules.iter().any(|f|f["path"]=="source_program.py"){
    if let Some(old)=files.iter_mut().find(|f|f["path"]=="engine.py"){*old=file("engine.py","from source_program import solve\n".into());files.extend(modules.into_iter().filter(|f|f["path"]!="pyproject.toml"));result["actualPackageUsesSynthesizedModuleGraph"]=json!(true);}
   }
  }
 }}}
 let mut complete_package=complete_package;
 if effects.is_none()&&!durable&&!files.is_empty(){match incremental_program_invention::augment(q,&objective,&p,&input_shape,&output_shape,&fit,&independent,&language,&mut files,&mut b,c){Ok(Some(report))=>{if report.get("actualIncrementalSourceArchitectureUnresolved").is_some(){complete_package=false;}result["actualNativeIncrementalSourceArchitecture"]=report;},Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{complete_package=false;result["actualNativeIncrementalSourceArchitectureUnresolved"]=json!(e);}}}else if incremental_program_invention::requested(&objective){complete_package=false;result["actualNativeIncrementalSourceArchitectureUnresolved"]=json!("incremental computation across original durable/effect lifecycle or unavailable source package remains unresolved");}
 if effects.is_none()&&!files.is_empty(){let reactive=if reactive_source_architecture::requested(&objective){match b.investigation_slice(3){Ok(mut child)=>{let r=reactive_source_architecture::augment(&objective,&p,&input_shape,&output_shape,&fit,&independent,&language,&mut files,&mut child,c);b.settle_investigation(&child)?;r},Err(e)=>Err(e)}}else{Ok(None)};match reactive{Ok(Some(report))=>{if report.get("actualReactiveSourceArchitectureUnresolved").is_some(){complete_package=false;}result["actualNativeReactiveSourceArchitecture"]=report;},Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{complete_package=false;result["actualNativeReactiveSourceArchitectureUnresolved"]=json!(e);}}}else if reactive_source_architecture::requested(&objective){complete_package=false;result["actualNativeReactiveSourceArchitectureUnresolved"]=json!("reactive partial source execution cannot infer external effect authorization or missing source package");}
 if effects.is_none()&&!files.is_empty(){let inverse=if source_inverse_architecture::requested(&objective){match b.investigation_slice(3){Ok(mut child)=>{let r=source_inverse_architecture::augment(q,&objective,&p,&input_shape,&output_shape,&fit,&independent,&language,&mut files,&mut child,c);b.settle_investigation(&child)?;r},Err(e)=>Err(e)}}else{Ok(None)};match inverse{Ok(Some(report))=>{if report.get("actualSourceInverseArchitectureUnresolved").is_some(){complete_package=false;}result["actualNativeSourceInverseArchitecture"]=report;},Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{complete_package=false;result["actualNativeSourceInverseArchitectureUnresolved"]=json!(e);}}}else if source_inverse_architecture::requested(&objective){complete_package=false;result["actualNativeSourceInverseArchitectureUnresolved"]=json!("inverse source preview cannot infer external effect authorization or missing source runtime");}
 if source_constructive_inverse::requested(&objective){
  let constructive=if effects.is_none()&&!files.is_empty(){match b.investigation_slice(3){Ok(mut child)=>{let r=source_constructive_inverse::augment(q,&objective,&p,&input_shape,&output_shape,&fit,&independent,&language,&mut files,&mut child,c);b.settle_investigation(&child)?;r},Err(e)=>Err(e)}}else{Ok(Some(json!({"actualSourceConstructiveInverseUnresolved":"actual pure forward source package unavailable or external effects unresolved"})))};
  match constructive{Ok(Some(report))=>{if report.get("actualSourceConstructiveInverseUnresolved").is_some(){complete_package=false;}result["actualNativeConstructiveSourceInverse"]=report;},Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{complete_package=false;result["actualNativeConstructiveSourceInverseUnresolved"]=json!(e);}}
 }
 if files.iter().any(|r|matches!(r["path"].as_str(),Some("reactive_source_architecture.json"|"source_inverse_architecture.json")))&&!files.iter().any(|r|r["path"]=="application_ui_plan.json"){if let Some(plan)=super::whole_project_goal::derive_repository_application_ui(&objective,&mut files,&language,&input_shape,&output_shape,&Value::Null,&Value::Null,&Value::Null)?{result["actualNativeComputedInteractionUiPlan"]=plan;}}
 if effects.is_none(){if let Some((ui,_))=interface_candidate{let adapter_ok=independent.iter().all(|r|r["independentSynthesizedUiActionAdapterReplay"].is_null()||r["independentSynthesizedUiActionAdapterReplay"]["matched"]==true);
 result["actualIndependentSynthesizedUiAdapterBehaviorEstablished"]=json!(adapter_ok&&independent.len()>=2);
 if adapter_ok&&!ui.is_empty(){files.extend(ui);result["actualInteractionUiSourceGenerated"]=json!(true);}
 }}if !files.is_empty()&&q["grant"]["skipNativeGeneratedSourceReopen"]!=true{match source_semantic_reopening::assess(&files,&language["selectedLanguage"],&input_shape,&output_shape,&fit,&independent,q,&mut b,c){Ok(report)=>{let contradicted=report["state"]=="native-frozen-reopened-source-contradicted";result["actualGeneratedSourceIndependentBehaviorEstablished"]=json!(report["actualOriginalIndependentBehaviorEstablished"]==true);result["actualGeneratedSourceLanguageSemanticAssessment"]=report;if contradicted{
 // A rejected emitted program remains an actual editable candidate,
 // not just a failure statistic. Retain the exact source bytes and
 // frozen computational intent for an isolated follow-up correction;
 // protected independent expected outcomes are not construction inputs.
 result["state"]=json!("native-frozen-generated-source-language-failed-independent-assessment");result["completeTargetSourcePackage"]=json!(false);result["actualEmittedSourcePackageRetainedForCorrection"]=json!(true);result["actualFrozenRejectedSourceManifestDigest"]=json!(digest("control.actual-rejected-generated-source-manifest",&json!(files.iter().map(|f|json!({"path":f["path"],"sha256":f["sha256"]})).collect::<Vec<_>>()))?);result["program"]=p;result["generatedFiles"]=json!(files);result["targetLanguageSelection"]=language;result["receipt"]=b.receipt();return Ok(result);}},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{result["actualGeneratedSourceIndependentBehaviorEstablished"]=json!(false);result["actualGeneratedSourceLanguageSemanticAssessmentUnresolved"]=json!(e);}}}if result["actualGeneratedSourceIndependentBehaviorEstablished"].is_null(){result["actualGeneratedSourceIndependentBehaviorEstablished"]=json!(false);}result["receipt"]=b.receipt();result["program"]=p;result["generatedFiles"]=json!(files);result["targetLanguageSelection"]=language;result["completeTargetSourcePackage"]=json!(complete_package);result["state"]=json!(if !complete_package{"native-source-system-target-platform-package-unresolved"}else if independent.len()>=2&&(!durable||state.is_some())&&workflow_qualified{"native-independent-source-system-package-proposed"}else{"native-source-system-package-needs-independent-objective-evidence"});

 Ok(result)
}

// Reopen a prior or successor invention against the exact admitted source
// originals. Re-link every original used closure and compare actual function
// definitions, rather than trusting a reported source architecture diagram.
fn reopen_bound_donors(artifact:&Value,repositories:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Donor>,String>{let root=nonempty(artifact,"sourceRoot")?; let reopen=json!({"sourceRoot":root,"objective":artifact["originalObjective"],"reviewedSourceRepositories":repositories,"qualifiedRecoveredSourcePorts":artifact["qualifiedRecoveredSourcePorts"],"reviewedInventedAlgorithms":artifact["reviewedInventedAlgorithms"],"reviewedCompositeAbstractions":artifact["reviewedCompositeAbstractions"],"liveProjectCompetenceCatalog":artifact["actualReviewedNativeExperienceSourceCorpus"],"actualRequiredRetainedExperienceDonorInventory":artifact["originalOperatorPortsInventoried"],"independentEvaluationDocument":artifact["actualExperienceIndependentIdentity"],"grant":grant});let mut ds=if ["reviewedSourceRepositories","reviewedInventedAlgorithms","reviewedCompositeAbstractions"].iter().all(|k|reopen[*k].as_array().is_none_or(|a|a.is_empty())){vec![]}else{acquire(&reopen,b,c)?};let (experience,_)=repository_experience_mechanisms::acquire(&reopen,&artifact["derivedPublicInputInterface"],&artifact["derivedPublicOutputInterface"],source_donor_capacity(&reopen).saturating_sub(ds.len()),b,c)?;ds.extend(experience);
let learned=repository_cross_source_abstraction::reopen(&artifact["actualSourceBearingCrossLanguageAbstractions"],&ds,b,c)?;ds.extend(learned);Ok(ds)}
pub(super) fn verify_bound_system(artifact:&Value,repositories:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let root=nonempty(artifact,"sourceRoot")?;let p=&artifact["program"];analysis::pure_closed(p)?;
 if artifact["schema"]!="asterion.control.invented-source-system/1"||artifact["state"]!="native-independent-source-system-package-proposed"||artifact["frozenProgramDigest"]!=digest("control.target-source-program",p)?||artifact["publicationAuthorized"]!=false||artifact["externalEffectsAuthorized"]!=false||artifact["productionActivationAuthorized"]!=false{return Err("E_INTEGRITY: isolated source system proposal changed".into());}
 let ds=reopen_bound_donors(artifact,repositories,grant,b,c)?;
 let actual=ds.iter().map(|d|json!({"root":d.root,"port":d.symbol,"programDigest":d.pin})).collect::<Vec<_>>();if artifact["originalOperatorPortsInventoried"]!=json!(actual){return Err("E_INTEGRITY: source system original callable inventory changed".into());}
 let original=p["functions"].as_object().ok_or("E_SCOPE: exact source-system linked definitions required")?;let mut expected=BTreeMap::new();let mut entries=BTreeMap::new();let mut used=BTreeSet::new();
 for d in &ds{if original.contains_key(&d.entry){used.insert(d.root.clone());entries.insert(d.entry.clone(),d.root.clone());for(k,v)in &d.link{if expected.insert(k.clone(),v.clone()).is_some(){return Err("E_INTEGRITY: duplicate source-owned definition in system".into());}}}}
 if p["functions"]!=json!(expected)||used.is_empty(){return Err("E_INTEGRITY: system does not contain only exact linked original closures".into());}
 fn descendants(v:&Value,entries:&BTreeMap<String,String>,edges:&mut BTreeSet<(String,String)>)->BTreeSet<String>{let mut children=BTreeSet::new();match v{Value::Object(o)=>{if v["op"]=="const"{return children;}for x in o.values(){children.extend(descendants(x,entries,edges));}if v["op"]=="call"{if let Some(root)=v["name"].as_str().and_then(|n|entries.get(n)){for inner in &children{if inner!=root{edges.insert((inner.clone(),root.clone()));}}children.insert(root.clone());}}},Value::Array(a)=>for x in a{children.extend(descendants(x,entries,edges));},_=>{}}children}
 let mut edges=BTreeSet::new();let reached=descendants(&p["body"],&entries,&mut edges);if reached!=used{return Err("E_INTEGRITY: system contains original linked definitions not actually reached by the fused public body".into());}
 let rows=artifact["independentFrozenObjectiveEvaluation"].as_array().filter(|v|v.len()>=2).ok_or("E_EVIDENCE: original independently assessed source system required")?;
 for r in rows{if r["matched"]!=true||b.run(p,&r["input"],c)?["output"]!=r["expected"]{return Err("E_EVIDENCE: previous independently authored source system acceptance no longer holds".into());}}
 if artifact["independentStateWorkflowRequired"]==true{
 let state=artifact["derivedStateRoundtripPort"].as_str();let workflow=super::inferred_state_workflow::qualify(&json!({"sourceRoot":root,"reviewedSourceRepositories":repositories,"reviewedInventedAlgorithms":artifact["reviewedInventedAlgorithms"],"independentStateWorkflowDocument":artifact["independentStateWorkflowDocument"]}),artifact["originalObjective"].as_str().ok_or("E_SCOPE: original retained system objective")?,state,&artifact["derivedPublicInputInterface"],p,b,c)?;
 if workflow.as_ref().is_none_or(|x|x["allOriginalWorkflowObservationsMatched"]!=true){return Err("E_EVIDENCE: original independently authored state histories no longer qualify reopened composition".into());}
 }
 Ok(json!({"exactSourceDefinitionsRelinked":expected.len(),"actualSourceComponentRoots":used,"actualCrossComponentDataflow":edges,"independentOriginalAcceptanceReplayed":rows.len()}))
}

/// Lower a newly induced algorithm whose operations are not retrieved from
/// original source repositories. Backend selection still obeys the objective.
pub(super) fn package_invented_algorithm(p:&Value,input:&Value,output:&Value,objective:&str,independent:&[Value])->Result<(Vec<Value>,Value,bool),String>{
 packages::select(p,None,input,output,objective,&[],&BTreeSet::new(),independent,None)
}

/// Lower a hypothesis over explicitly sequenced actual source roles using the
/// same complete platform package backends. Original goal interpretation and
/// independent behavior remain distinct from this source lowering.
pub(super) fn cross_language_requested(objective:&str)->bool{polyglot_native_graph::requested(objective)}
/// Reuse the same compiler for actual independently acquired explicit native
/// role boundaries (checked source clauses, operations, stateful dispatch).
pub(super) fn polyglot_owned_component_package(p:&Value,modules:&[(String,String,Value,Value,Vec<(Value,Value)>)],input:&Value,output:&Value,state:Option<&str>,objective:&str,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{let specs=modules.iter().map(|(name,role,input,output,samples)|polyglot_native_graph::ModuleSpec{name:name.clone(),role:role.clone(),input:input.clone(),output:output.clone(),samples:samples.clone(),source_language:None,explicit_target_language:None}).collect::<Vec<_>>();polyglot_native_graph::compile_owned(p,&specs,input,output,state,objective,b,c)}
/// Exact target language assignments originate in distinct admitted natural
/// component clauses, not a caller-provided override or donor identity.
pub(super) fn polyglot_owned_component_package_with_targets(p:&Value,modules:&[(String,String,Value,Value,Vec<(Value,Value)>,Option<String>)],input:&Value,output:&Value,state:Option<&str>,objective:&str,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{let specs=modules.iter().map(|(name,role,input,output,samples,target)|polyglot_native_graph::ModuleSpec{name:name.clone(),role:role.clone(),input:input.clone(),output:output.clone(),samples:samples.clone(),source_language:None,explicit_target_language:target.clone()}).collect::<Vec<_>>();polyglot_native_graph::compile_owned(p,&specs,input,output,state,objective,b,c)}
/// Compare the already frozen native source-module reassembly with an
/// independently observed outcome. No new search or source selection.
pub(super) fn assess_generated_source_language(files:&[Value],target:&Value,input_shape:&Value,output_shape:&Value,development:&[Example],independent:&[Value],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{source_semantic_reopening::assess(files,target,input_shape,output_shape,development,independent,q,b,c)}
pub(super) fn observe_module_replay(report:&Value,input:&Value,expected:Option<&Value>,rejection:Option<&str>,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let p=&report["actualReassembledNativeModuleProgram"];if p.is_null()||expected.is_none()&&rejection.is_none(){return Ok(None);}
 let actual=b.run(p,input,c);match actual{
 Ok(r)=>{let matched=expected.is_some_and(|x|*x==r["output"]);Ok(Some(json!({"actualOriginalInput":input,"actualFrozenModuleOutput":r["output"],"actualNativeReceipt":r["receipt"],"matched":matched})))},
 Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>Err(e),
 Err(e)=>Ok(Some(json!({"actualOriginalInput":input,"actualFrozenModuleRejection":e,"matched":rejection.is_some_and(|x|e.contains(x))})))
 }
}
pub(super) fn contract_component_source_graph(p:&Value,modules:&[String],target:&str,objective:&str,development:&[Value],b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{
 let(mut files,mut report)=synthesized_module_graph::derive_contract(p,modules,target,objective)?;
 let assembled=&report["actualReassembledNativeModuleProgram"];let mut replays=vec![];let mut seen=BTreeSet::new();
 for input in development.iter().take(24){if !seen.insert(input.to_string()){continue;}let original=b.run(p,input,c);let lowered=b.run(assembled,input,c);let evidence=match(original,lowered){
 (Ok(x),Ok(y))if x["output"]==y["output"]=>json!({"actualOriginalInput":input,"actualFrozenOriginalOutput":x["output"],"actualReassembledModuleOutput":y["output"],"actualOriginalReceipt":x["receipt"],"actualModuleReceipt":y["receipt"],"matched":true}),
 (Err(e),_)|(_,Err(e))if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),
 (Err(x),Err(y))if x==y=>json!({"actualOriginalInput":input,"actualPreservedNativeRejection":x,"matched":true}),
 _=>return Err("E_INTEGRITY: native source module lowering changed original development behavior".into())};replays.push(evidence);}
 report["actualNativeReassembledDevelopmentReplays"]=json!(replays);report["actualNativeReassembledDevelopmentEquivalenceEstablished"]=json!(!replays.is_empty());report["actualNativeReassembledBehaviorIndependentlyEstablished"]=json!(false);
 if let Some(row)=files.iter_mut().find(|r|r["path"]=="checked_contract_source_graph.json"){*row=file("checked_contract_source_graph.json",report.to_string());}Ok((files,report))
}
pub(super) fn package_ordinary_python_project(engine:&str,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{packages::py_ordinary_package(engine,input,output,objective)}
pub(super) fn package_inferred_source_workflow(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,independent:&[Value],effects:Option<&Value>)->Result<(Vec<Value>,Value,bool),String>{
 packages::select(p,state,input,output,objective,&[],&BTreeSet::new(),independent,effects)
}

#[cfg(test)]
mod structural_adapter_tests{
 use super::*;
 fn seed(path:&str,values:Vec<Value>)->Term{Term{code:json!({"op":"input","path":path}),values,cost:1,sources:BTreeSet::new(),description:json!({"originalInputField":path}),ambiguous:false,alternatives:vec![]}}
 #[test]fn nested_interface_is_assembled_without_name_correspondence(){
  let base=vec![seed("/arbitrary",vec![json!(3),json!(8)]),seed("/other",vec![json!("alpha"),json!("beta")])];
  let shape=json!({"kind":"record","fields":{"envelope":{"kind":"record","fields":{"amount":{"kind":"integer"},"label":{"kind":"string"}},"additional":false}},"additional":false});
  let mut work=0;let terms=structural_arguments(&shape,&base,2,100,&mut work,&AtomicBool::new(false),0).unwrap();
  assert_eq!(terms.len(),1);assert_eq!(terms[0].values,vec![json!({"envelope":{"amount":3,"label":"alpha"}}),json!({"envelope":{"amount":8,"label":"beta"}})]);
  assert_eq!(terms[0].code["fields"]["envelope"]["fields"]["amount"]["path"],"/arbitrary");assert_eq!(work,2);
 }
 #[test]fn interface_search_keeps_competing_wirings_and_honors_shared_budget(){
  let base=vec![seed("/a",vec![json!(1)]),seed("/b",vec![json!(2)])];let shape=json!({"kind":"record","fields":{"x":{"kind":"integer"}},"additional":false});
  let terms=structural_arguments(&shape,&base,1,20,&mut 0,&AtomicBool::new(false),0).unwrap();assert_eq!(terms.len(),2);assert_ne!(terms[0].code,terms[1].code);
  assert!(structural_arguments(&shape,&base,1,1,&mut 0,&AtomicBool::new(false),0).err().unwrap().starts_with("E_RESOURCE"));
 }
 #[test]fn empty_record_and_cancellation_are_explicit(){
  let shape=json!({"kind":"record","fields":{},"additional":false});let terms=structural_arguments(&shape,&[],2,10,&mut 0,&AtomicBool::new(false),0).unwrap();assert_eq!(terms[0].values,vec![json!({}),json!({})]);
  assert!(structural_arguments(&shape,&[],2,10,&mut 0,&AtomicBool::new(true),0).is_err());
 }
}
#[cfg(test)]
mod source_decision_topology_tests{
 use super::*;
 fn source(name:&str,values:Vec<Value>,source:usize)->Term{Term{code:json!({"op":"input","path":format!("/{name}")}),values,cost:1,sources:BTreeSet::from([source]),description:json!({"producer":name}),ambiguous:false,alternatives:vec![]}}
 #[test]fn derive_branch_and_output_role_from_producer_vectors(){
  let mut pool=BTreeMap::new();for t in [source("predicate",vec![json!(true),json!(false),json!(true),json!(false)],0),source("a",vec![json!("aa"),json!("bb"),json!("cc"),json!("dd")],1),source("b",vec![json!("ee"),json!("ff"),json!("gg"),json!("hh")],2)]{keep(&mut pool,t,20).unwrap();}
  let outputs=vec![json!({"arbitrary":"aa"}),json!({"arbitrary":"ff"}),json!({"arbitrary":"cc"}),json!({"arbitrary":"hh"})];
  let t=conditional_architecture(&outputs,&pool,1000,&mut 0,&AtomicBool::new(false)).unwrap().unwrap();
  assert_eq!(t.code["fields"]["arbitrary"]["op"],"if");assert_eq!(t.sources,BTreeSet::from([0,1,2]));assert!(!t.ambiguous);
 }
}
#[cfg(test)]
mod recurrent_source_coordination_tests{
 use super::*;
 #[test]fn compose_source_transition_as_variable_length_feedback_loop(){
  let original=program(json!({"op":"integer","operator":"sub","args":[{"op":"input","path":"/acc"},{"op":"input","path":"/incoming"}]}),&BTreeMap::new());
  let (link,entry)=mechanism_linker::link(&original,"source-recurrence-test").unwrap();let ty=json!({"kind":"integer"});let donor=Donor{root:"reviewed-source".into(),symbol:"transition".into(),language:"native".into(),program:original.clone(),names:vec![("acc".into(),ty.clone()),("incoming".into(),ty.clone())],return_shape:ty,source_binding:json!({}),link,entry,pin:digest("control.target-source-program",&original).unwrap()};
  let inputs=vec![json!({"basis":10,"list":[1,2]}),json!({"basis":20,"list":[3]}),json!({"basis":5,"list":[]})];
  let base=["/basis","/list"].iter().map(|p|Term{code:json!({"op":"input","path":p}),values:inputs.iter().map(|v|v.pointer(p).unwrap().clone()).collect(),cost:1,sources:BTreeSet::new(),description:json!({"originalInputField":p}),ambiguous:false,alternatives:vec![]}).collect::<Vec<_>>();
  let mut pool=BTreeMap::new();let mut b=Budget::new(&json!({})).unwrap();recurrent_producers(&base,&[donor],&inputs,&mut pool,128,100,&mut 0,&mut b,&AtomicBool::new(false)).unwrap();
  let t=pool.get(&key(&[json!(7),json!(17),json!(5)])).unwrap();assert_eq!(t.code["op"],"fold");assert_eq!(t.description["inventedRecurrentSourceCoordination"]["stateArgument"],"acc");assert_eq!(t.sources,BTreeSet::from([0]));
 }
}
#[cfg(test)]
mod lifted_collection_producer_tests{
 use super::*;
 #[test]fn source_predicate_lifts_into_unfamiliar_collection_selector(){
  let original=program(json!({"op":"compare","operator":"gt","args":[{"op":"input","path":"/candidate"},{"op":"input","path":"/boundary"}]}),&BTreeMap::new());let(link,entry)=mechanism_linker::link(&original,"source-lift-test").unwrap();let ty=json!({"kind":"integer"});let donor=Donor{root:"reviewed-predicate".into(),symbol:"accepts".into(),language:"native".into(),program:original.clone(),names:vec![("candidate".into(),ty.clone()),("boundary".into(),ty)],return_shape:json!({"kind":"boolean"}),source_binding:json!({}),link,entry,pin:digest("control.target-source-program",&original).unwrap()};
  let inputs=vec![json!({"threshold":2,"events":[{"arbitrary":1},{"arbitrary":4}]}),json!({"threshold":5,"events":[{"arbitrary":7}]}),json!({"threshold":0,"events":[]})];let base=["/threshold","/events"].iter().map(|p|Term{code:json!({"op":"input","path":p}),values:inputs.iter().map(|v|v.pointer(p).unwrap().clone()).collect(),cost:1,sources:BTreeSet::new(),description:json!({"originalInputField":p}),ambiguous:false,alternatives:vec![]}).collect::<Vec<_>>();
  let mut pool=BTreeMap::new();let mut b=Budget::new(&json!({})).unwrap();collection_producers(&base,&[donor],&inputs,&mut pool,128,100,&mut 0,&mut b,&AtomicBool::new(false)).unwrap();let t=pool.get(&key(&[json!([{"arbitrary":4}]),json!([{"arbitrary":7}]),json!([])])).unwrap();assert_eq!(t.code["op"],"filter");assert_eq!(t.description["inventedCollectionSourceCoordination"]["elementProjection"],"/arbitrary");
 }
}

pub(super) fn single_source_invocation(p:&Value,input:&Value,output:&Value,target:&str,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{polyglot_native_graph::single_source_invocation(p,input,output,target,b,c)}

pub(super) fn source_invocation_set(p:&Value,input:&Value,output:&Value,targets:&[String],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{polyglot_native_graph::source_invocation_set(p,input,output,targets,b,c)}

pub(super) fn source_invocation_bound(p:&Value,target:&str)->bool{polyglot_native_graph::source_invocation_bound(p,target)}

pub(super) fn source_invocation_witnesses(p:&Value,input:&Value,output:&Value,targets:&[String],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{polyglot_native_graph::source_invocation_witnesses(p,input,output,targets,b,c)}
