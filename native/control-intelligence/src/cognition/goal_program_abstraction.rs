//! Native higher-level computation acquisition by structural anti-unification
//! of source-disjoint real program fragments. Every concrete leaf (including
//! identical literal/input values) is replaced by a typed reusable operand;
//! the repeated-operand equivalence relation is preserved within each donor.
//! Candidate macros are ordinary grammar terms and receive the same fit-only
//! search, frozen independent evaluation and incumbent competition as any
//! newly constructed native program.
use super::{engineering};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn concrete(t:&str)->bool{matches!(t,"integer"|"number"|"boolean"|"string"|"array"|"object"|"null")}
pub(super) fn input_types(shape:&Value)->Value{fn walk(v:&Value,p:&str,m:&mut BTreeMap<String,String>){if let Some(k)=v["kind"].as_str(){let k=if k=="record"{"object"}else{k};if concrete(k){m.insert(p.into(),k.into());}}if let Some(fields)=v["fields"].as_object(){for(k,v)in fields{if v["nullable"]!=true&&v["optional"]!=true{walk(v,&format!("{p}/{}",esc(k)),m);}}}}
 let mut out=BTreeMap::new();walk(shape,"",&mut out);json!(out)}
#[derive(Clone)]struct Candidate{template:Value,kind:String,operators:usize,holes:usize,witness:Value,roots:BTreeSet<String>,pins:BTreeSet<String>,domain:String,program_digest:String}
struct Builder<'a>{nodes:&'a BTreeMap<String,Value>,root:&'a str,holes:BTreeMap<String,(String,String)>,operators:usize,budget:usize}
impl Builder<'_>{
 fn hole(&mut self,v:&Value,p:&str)->Option<Value>{let node=self.nodes.get(p)?;let kind=node["resultType"].as_str()?;if !concrete(kind)||!node["lexicalDefinitions"].as_object().is_none_or(|m|m.is_empty()){return None;}let key=json!([v,node["lexicalDefinitions"]]).to_string();let n=self.holes.len();let(id,t)=self.holes.entry(key).or_insert_with(||(format!("p{n}"),kind.into()));Some(json!({"$hole":id,"type":t,"bind":{}}))}
 fn expr(&mut self,v:&Value,p:&str,depth:usize)->Option<Value>{let node=self.nodes.get(p)?;let op=v["op"].as_str()?;let t=node["resultType"].as_str()?;if !concrete(t){return None;}if !node["lexicalDefinitions"].as_object().is_none_or(|m|m.is_empty()){return None;}
 // Do not preserve a source-specific callable, variable, property, record
 // key, literal, or binder name. Lift the entire typed leaf if it cannot be
 // anonymized. Branches with ordinary explicit dataflow are retained.
 if depth==0||self.budget==0||matches!(op,"const"|"input"|"var"|"call"|"let"|"get"|"record"|"object"|"match"|"map"|"filter"|"fold"|"sort"|"group"|"unique"|"iterate"|"attempt"){return if p==self.root{None}else{self.hole(v,p)};}
 let fields=v.as_object()?;if fields.iter().any(|(k,x)|k!="op"&&!x.is_object()&&!x.is_array()&&!(k=="operator"&&x.is_string())&&!x.is_boolean()){return if p==self.root{None}else{self.hole(v,p)};}
 let has_child=fields.keys().any(|k|self.nodes.keys().any(|q|q.strip_prefix(&format!("{p}/{}",esc(k))).is_some_and(|s|s.is_empty()||s.starts_with('/'))));if !has_child{return if p==self.root{None}else{self.hole(v,p)};}
 self.operators+=1;self.budget-=1;let mut result=serde_json::Map::new();for(k,x)in fields{if k=="op"||k=="operator"||x.is_boolean(){result.insert(k.clone(),x.clone());continue;}let child=self.container(x,&format!("{p}/{}",esc(k)),depth-1)?;result.insert(k.clone(),child);}Some(Value::Object(result))
 }
 fn container(&mut self,v:&Value,p:&str,depth:usize)->Option<Value>{if v.get("op").and_then(Value::as_str).is_some(){return self.expr(v,p,depth);}if let Some(rows)=v.as_array(){return Some(Value::Array(rows.iter().enumerate().map(|(i,x)|self.container(x,&format!("{p}/{i}"),depth)).collect::<Option<Vec<_>>>()?));}
 // Non-expression maps can contain source-specific field names and labels.
 // Do not accidentally preserve them as a generalized computation.
 None}
}
fn programs(row:&Value,c:&AtomicBool)->R<Vec<Candidate>>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source computational abstraction".into());}let pins=row["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).map(str::to_owned).collect::<BTreeSet<_>>();let roots=row["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if pins.is_empty()||roots.is_empty(){return Ok(vec![]);}let program=&row["program"];let Ok(a)=engineering::analyze_program(program,row.get("inputTypes"))else{return Ok(vec![]);};if a["pure"]!=true{return Ok(vec![]);}let nodes=a["nodes"].as_array().into_iter().flatten().filter_map(|n|Some((n["path"].as_str()?.to_owned(),n.clone()))).collect::<BTreeMap<_,_>>();if nodes.len()>1024{return Ok(vec![]);}let domain=row["originalComputationDomainIdentity"].as_str().or_else(||row["sourceProgramWitness"]["sourceKind"].as_str()).unwrap_or("original-program").to_owned();let program_digest=sha(&program.to_string());let mut out=Vec::new();
 for(p,n)in nodes.iter().filter(|(p,_)|p.starts_with("/body")).take(128){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source computational abstraction".into());}let Some(kind)=n["resultType"].as_str().filter(|t|concrete(t))else{continue;};let Some(v)=program.pointer(p)else{continue;};for depth in [2usize,4]{let mut b=Builder{nodes:&nodes,root:p,holes:BTreeMap::new(),operators:0,budget:6};let Some(template)=b.expr(v,p,depth)else{continue;};if b.operators<2||b.holes.is_empty()||b.holes.len()>6{continue;}let witness=json!({"sourceRoot":row["sourceRoot"],"originalSourceRoots":roots,"originalSourceContentPins":pins,"actualOriginalProgramSha256":program_digest,"originalFragmentPointer":p,"originalFragmentDigest":sha(&v.to_string()),"abstractTemplateDigest":sha(&template.to_string()),"concreteValueLeavesRetained":false});out.push(Candidate{template,kind:kind.into(),operators:b.operators,holes:b.holes.len(),witness,roots:roots.clone(),pins:pins.clone(),domain:domain.clone(),program_digest:program_digest.clone()});if out.len()>=64{return Ok(out);}}}
 Ok(out)}
pub(super) fn augment(grammar:&Value,corpus:&Value,c:&AtomicBool)->R<(Value,Value)>{let mut grouped=BTreeMap::<String,Vec<Candidate>>::new();for row in corpus.as_array().into_iter().flatten().take(64){for p in programs(row,c)?{grouped.entry(json!([p.kind,p.template]).to_string()).or_default().push(p);}}
 let mut ranked=Vec::new();for(_,mut group)in grouped{if group.len()<2{continue;}group.sort_by_key(|r|r.program_digest.clone());let mut selected=Vec::<Candidate>::new();let mut pins=BTreeSet::new();let mut roots=BTreeSet::new();let mut program_ids=BTreeSet::new();let mut domains=BTreeSet::new();for candidate in group{if !pins.is_disjoint(&candidate.pins)||!roots.is_disjoint(&candidate.roots)||!program_ids.insert(candidate.program_digest.clone()){continue;}pins.extend(candidate.pins.iter().cloned());roots.extend(candidate.roots.iter().cloned());domains.insert(candidate.domain.clone());selected.push(candidate);}if selected.len()<2||domains.len()<2{continue;}let first=&selected[0];let priority=first.operators.saturating_mul(selected.len()).saturating_mul(4).saturating_sub(first.holes);ranked.push((priority,selected,roots));}
 ranked.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1[0].template.to_string().cmp(&b.1[0].template.to_string())));let mut out=grammar.clone();let productions=out["productions"].as_array_mut().ok_or("E_TYPE: acquired abstraction destination grammar")?;let mut receipts=Vec::new();for(_,selected,roots)in ranked.into_iter().take(24){let first=&selected[0];let shape=json!({"type":first.kind,"template":first.template,"requires":{}});let id=engineering::digest("control.engineering.production",&shape)?;if productions.iter().any(|p|p["id"]==id){continue;}productions.push(json!({"id":id,"resultType":first.kind,"template":first.template,"requires":{},"sourceRoots":roots}));receipts.push(json!({"productionDigest":id,"valueFreeTypedMacroTemplate":first.template,"actualIndependentFragmentWitnesses":selected.iter().map(|p|&p.witness).collect::<Vec<_>>(),"sourceIndependentOccurrences":selected.len(),"preservedInteriorOperationCount":first.operators,"typedAbstractOperandCount":first.holes,"actualIndependentQualificationEstablished":false,"concreteHistoricalValuesRetained":false}));}
 Ok((out,json!({"schema":"asterion.control.source-disjoint-program-abstraction-study/1","actualAcquiredCompositeProductions":receipts,"heldOutcomeLabelsConsulted":false,"activationAuthorized":false,"externalEffectsAuthorized":false})))}

/// A source-backed macro is only credited when the actual selected native
/// search derivation names it and the frozen entire program passes held
/// original evaluation. Candidate availability alone is not acquisition.
pub(super) fn qualify(study:&mut Value,candidate:&Value,assessment:&Value){if !study.is_object(){return;}let derivation=candidate["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let passed=assessment["state"]=="evaluated"&&assessment["passed"]==true&&assessment["programDigest"]==candidate["programDigest"];
 let mut used=Vec::new();for row in study["actualAcquiredCompositeProductions"].as_array_mut().into_iter().flatten(){let selected=row["productionDigest"].as_str().is_some_and(|p|derivation.contains(p));row["actualSelectedNativeConstructionUsedProduction"]=json!(selected);row["actualIndependentQualificationEstablished"]=json!(selected&&passed);if selected&&passed{used.push(row["productionDigest"].clone());}}
 study["actualSourceDisjointQualifiedMacroDigests"]=json!(used);study["actualFrozenWholeProgramAssessmentDigest"]=assessment["resultDigest"].clone();study["actualFrozenProgramDigest"]=candidate["programDigest"].clone();
}
