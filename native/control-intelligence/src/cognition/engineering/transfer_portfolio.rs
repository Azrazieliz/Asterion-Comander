//! A portable experience-conditioned repertoire. Unlike a static catalogue,
//! it updates its preferences from actual source-disjoint transfer outcomes
//! and uses those outcomes to select an acquired algorithm on a later task.
//! No target labels participate in that algorithm selection; the selected
//! rule itself still performs separate fit and held-out verification.
use super::{analysis,digest,encode,nonempty,resident_bytes,transfer_learning};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const SCHEMA:&str="asterion.control.transfer-experience-portfolio/1";
const DOMAIN:&str="control.engineering.transfer-experience-portfolio";
const RULE_DOMAIN:&str="control.engineering.source-transfer-rule";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct RuleRecord{sealed_rule:Value,id:String,descriptors:Vec<String>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Experience{target_source_root:String,target_program_digest:String,original_objective:String,features:BTreeSet<String>,chosen_rule:String,outcome:String,selection_receipt_digest:String,heldout_passed:Option<bool>,evidence_roots:BTreeSet<String>,actual_receipt:Value,choice_basis:String}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Portfolio{schema:String,rules:Vec<RuleRecord>,experience:Vec<Experience>,source_roots:BTreeSet<String>,program_digests:BTreeSet<String>}
fn pin(s:&Portfolio)->Result<Value,String>{let body=encode(s)?;Ok(json!({"body":body,"digest":digest(DOMAIN,&body)?}))}
fn validate_rule(v:&Value)->Result<(),String>{if v["body"]["schema"]!="asterion.control.source-transfer-rule/1"||v["digest"]!=digest(RULE_DOMAIN,&v["body"])?||v["body"]["support"].as_array().is_none_or(|a|a.len()<2)||v["body"]["rootOperation"].as_str().is_none_or(str::is_empty){return Err("E_INTEGRITY: acquired portfolio rule identity".into());}Ok(())}
fn open(value:&Value)->Result<Portfolio,String>{
 if value["digest"]!=digest(DOMAIN,&value["body"])?{return Err("E_INTEGRITY: transfer experience portfolio identity changed".into());}
 let p:Portfolio=serde_json::from_value(value["body"].clone()).map_err(|e|format!("E_TYPE: portfolio: {e}"))?;
 if p.schema!=SCHEMA||p.rules.is_empty()||p.rules.len()>64||p.experience.len()>256{return Err("E_EVIDENCE: transfer experience portfolio extent".into());}
 let mut ids=BTreeSet::new();let mut roots=BTreeSet::new();let mut programs=BTreeSet::new();
 for r in &p.rules{validate_rule(&r.sealed_rule)?;if r.sealed_rule["digest"]!=r.id||!ids.insert(r.id.clone())||r.descriptors.is_empty(){return Err("E_INTEGRITY: duplicate or malformed portfolio rule".into());}
  for root in r.sealed_rule["body"]["sourceRoots"].as_array().ok_or("E_PROVENANCE: acquired source roots")?{if !roots.insert(root.as_str().ok_or("E_PROVENANCE: acquired source root")?.into()){return Err("E_PROVENANCE: overlapping rule acquisition sources".into());}}
  for program in r.sealed_rule["body"]["programDigests"].as_array().ok_or("E_PROVENANCE: acquired source programs")?{if !programs.insert(program.as_str().ok_or("E_PROVENANCE: acquired program identity")?.into()){return Err("E_PROVENANCE: repeated rule acquisition program".into());}}
 }
 for e in &p.experience{if !ids.contains(&e.chosen_rule)||e.actual_receipt["targetSourceRoot"]!=e.target_source_root||e.actual_receipt["originalProgramDigest"]!=e.target_program_digest||digest("control.engineering.portfolio.observation",&e.actual_receipt)?!=e.selection_receipt_digest||!roots.insert(e.target_source_root.clone())||!programs.insert(e.target_program_digest.clone())||e.original_objective.trim().is_empty(){return Err("E_INTEGRITY: changed or overlapping portfolio experience".into());}
  for root in &e.evidence_roots{if !roots.insert(root.clone()){return Err("E_PROVENANCE: repeated portfolio evaluation source".into());}}
  if e.actual_receipt["state"]!=e.outcome||e.actual_receipt["heldoutPassed"].as_bool()!=e.heldout_passed{return Err("E_INTEGRITY: changed experience outcome".into());}
 }
 if roots!=p.source_roots||programs!=p.program_digests{return Err("E_INTEGRITY: portfolio provenance index changed".into());}Ok(p)
}
fn text_features(text:&str)->BTreeSet<String>{
 let words=text.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>=3).map(str::to_owned).collect::<Vec<_>>();
 words.iter().map(|w|format!("word:{w}")).chain(words.windows(2).map(|p|format!("pair:{} {}",p[0],p[1]))).collect()
}
fn features(objective:&str,program:&Value)->Result<BTreeSet<String>,String>{
 let mut out=text_features(objective);let (nodes,_)=analysis::inspect_nodes(program,None)?;
 let mut types=BTreeMap::<String,usize>::new();for n in nodes{*types.entry(n.operation).or_default()+=1;}
 for (op,count) in types{out.insert(format!("source-op:{op}"));out.insert(format!("source-count:{op}:{}",usize::BITS-count.leading_zeros()));}Ok(out)
}
fn similarity(a:&BTreeSet<String>,b:&BTreeSet<String>)->f64{
 let lexical=|s:&String|s.starts_with("word:")||s.starts_with("pair:");
 let objective_intersection=a.intersection(b).filter(|v|lexical(v)).count();let objective_union=a.union(b).filter(|v|lexical(v)).count();
 let structural_intersection=a.intersection(b).filter(|v|!lexical(v)).count();let structural_union=a.union(b).filter(|v|!lexical(v)).count();
 let j=|x:usize,y:usize|if y==0{0.}else{x as f64/y as f64};
 0.80*j(objective_intersection,objective_union)+0.20*j(structural_intersection,structural_union)
}
fn memory(q:&Value)->Result<(),String>{if resident_bytes(q)?.saturating_mul(2)>q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20){return Err("E_RESOURCE: native transfer portfolio exceeds memory grant".into());}Ok(())}
pub(super) fn create(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 memory(q)?;let rows=q["rules"].as_array().filter(|v|!v.is_empty()&&v.len()<=64).ok_or("E_INPUT: acquired portfolio candidates required")?;
 let mut p=Portfolio{schema:SCHEMA.into(),rules:vec![],experience:vec![],source_roots:BTreeSet::new(),program_digests:BTreeSet::new()};
 for row in rows{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native portfolio creation".into());}let sealed=&row["rule"];validate_rule(sealed)?;let descriptions=row["originalObjectives"].as_array().filter(|r|!r.is_empty()&&r.len()<=32).ok_or("E_EVIDENCE: original acquisition objectives required")?.iter().map(|x|x.as_str().filter(|s|!s.trim().is_empty()).map(str::to_owned).ok_or("E_TYPE: original acquisition objective")).collect::<Result<Vec<_>,_>>()?;
  for root in sealed["body"]["sourceRoots"].as_array().ok_or("E_PROVENANCE: rule source roots")?{if !p.source_roots.insert(root.as_str().ok_or("E_TYPE: source root")?.into()){return Err("E_PROVENANCE: duplicate rule acquisition sources".into());}}
  for program in sealed["body"]["programDigests"].as_array().ok_or("E_PROVENANCE: rule source programs")?{if !p.program_digests.insert(program.as_str().ok_or("E_TYPE: source program digest")?.into()){return Err("E_PROVENANCE: duplicate acquired source programs".into());}}
  p.rules.push(RuleRecord{sealed_rule:sealed.clone(),id:nonempty(sealed,"digest")?,descriptors:descriptions});
 }
 let sealed=pin(&p)?;open(&sealed)?;
 Ok(json!({"state":"transfer-experience-portfolio-created","portfolio":sealed,"activationAuthorized":false,"publicationAuthorized":false,"sourceIdentityAuthenticated":false}))
}
fn rank(p:&Portfolio,objective:&str,program:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let target=features(objective,program)?;let lexical=text_features(objective);let mut scored=vec![];
 let (nodes,_)=analysis::inspect_nodes(program,None)?;
 for r in &p.rules{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native portfolio ranking".into());}let op=r.sealed_rule["body"]["rootOperation"].as_str().unwrap_or("");
  let occurrences=nodes.iter().filter(|n|n.operation==op).count();if occurrences==0{continue;}
  let prior=r.descriptors.iter().map(|d|similarity(&lexical,&text_features(d))).fold(0.,f64::max);
  let(mut positive,mut negative,mut context_matches)=(0.,0.,0usize);
  for e in p.experience.iter().filter(|e|e.chosen_rule==r.id){let sim=similarity(&target,&e.features);if sim<=0.{continue;}context_matches+=1;
   // A conservative weighted empirical posterior: weakly similar unrelated
   // experience cannot outweigh a strong same-context success or failure.
   let weight=4.*sim.powi(2);match e.heldout_passed{Some(true)=>positive+=weight,Some(false)=>negative+=weight,None=>if e.outcome=="no-transfer-candidate-qualified"{negative+=weight}else{}}
  }
  let posterior=(1.+positive)/(2.+positive+negative);let score=0.20*prior+0.80*posterior;
  scored.push(json!({"ruleDigest":r.id,"score":score,"weightedSuccess":positive,"weightedFailure":negative,"contextualExperienceCount":context_matches,"declaredObjectiveSimilarity":prior,"rootOperationOccurrences":occurrences,"fullPatternCompatibilityNotYetEstablished":true}));
 }
 scored.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)).then_with(||a["ruleDigest"].as_str().cmp(&b["ruleDigest"].as_str())));Ok(scored)
}
fn experiment(q:&Value,p:&mut Portfolio,rule_id:&str,ranking:Vec<Value>,choice:&str,cancel:&AtomicBool)->Result<Value,String>{
 if p.experience.len()>=256{return Err("E_RESOURCE: portfolio retention extent; retain a new authorized archival portfolio".into());}
 let rule=p.rules.iter().find(|r|r.id==rule_id).ok_or("E_SCOPE: chosen rule not in portfolio")?;
 let root=nonempty(q,"targetSourceRoot")?;let objective=nonempty(q,"originalObjective")?;let program=&q["targetProgram"];
 let program_pin=digest("control.engineering.source",program)?;if p.source_roots.contains(&root)||p.program_digests.contains(&program_pin){return Err("E_PROVENANCE: repeated original portfolio target".into());}
 let mut evidence=BTreeSet::new();for key in ["selectionCases","evaluationCases"]{for row in q[key].as_array().ok_or("E_EVIDENCE: source-disjoint experiment partitions")?{let source=nonempty(row,"sourceRoot")?;if source==root||p.source_roots.contains(&source)||!evidence.insert(source){return Err("E_PROVENANCE: repeated or overlapping portfolio evidence source".into());}}}
 let target_features=features(&objective,program)?;
 let mut result=transfer_learning::propose(&json!({"rule":rule.sealed_rule,"targetSourceRoot":root,"targetProgram":program,"selectionCases":q["selectionCases"],"evaluationCases":q["evaluationCases"],"grant":q["grant"]}),cancel)?;
 // A failed/ambiguous observation is meaningful experience but cannot be
 // relabelled as evidence of a repaired program or independent success.
 result["targetSourceRoot"]=json!(root);result["originalProgramDigest"]=json!(program_pin);
 let result_pin=digest("control.engineering.portfolio.observation",&result)?;let outcome=nonempty(&result,"state")?;let passed=result["heldoutPassed"].as_bool();
 p.source_roots.insert(root.clone());p.source_roots.extend(evidence.clone());p.program_digests.insert(program_pin.clone());
 p.experience.push(Experience{target_source_root:root,target_program_digest:program_pin,original_objective:objective,features:target_features,chosen_rule:rule_id.into(),outcome:outcome.clone(),selection_receipt_digest:result_pin,heldout_passed:passed,evidence_roots:evidence,actual_receipt:result.clone(),choice_basis:choice.into()});
 let sealed=pin(p)?;memory(&json!({"portfolio":sealed,"grant":q["grant"]}))?;
 Ok(json!({"state":"portfolio-experiment-observed","chosenRule":rule_id,"choiceBasis":choice,"rankingBeforeAnyTargetLabels":ranking,"ruleChoiceFrozenBeforeTargetLabels":true,"actualTransfer":result,"portfolio":sealed,"priorExperienceCount":p.experience.len()-1,"newExperienceCount":p.experience.len(),"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"sourceIdentityAuthenticated":false}))
}
/// A source-backed acquisition experiment on an explicitly selected prior
/// rule, useful for initial learning. The actual work executes natively.
pub(super) fn observe(q:&Value,cancel:&AtomicBool)->Result<Value,String>{memory(q)?;let mut p=open(&q["portfolio"])?;let id=nonempty(q,"ruleDigest")?;experiment(q,&mut p,&id,vec![],"original experiment selected acquired candidate",cancel)}
/// Select a rule from observed experience before revealing target case
/// labels. A tie is unresolved, rather than evaluating held-out evidence on
/// every candidate or fabricating confidence. Only that rule is executed;
/// its actual result becomes a new reusable, source-pinned experience.
pub(super) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 memory(q)?;let mut p=open(&q["portfolio"])?;let objective=nonempty(q,"originalObjective")?;let program=&q["targetProgram"];analysis::pure_closed(program)?;let ranking=rank(&p,&objective,program,cancel)?;
 let selected=ranking.first().filter(|top|ranking.get(1).is_none_or(|next|(top["score"].as_f64().unwrap_or(0.)-next["score"].as_f64().unwrap_or(0.)).abs()>1e-8)).and_then(|r|r["ruleDigest"].as_str()).map(str::to_owned);
 let Some(id)=selected else{return Ok(json!({"state":"portfolio-needs-discriminating-original-evidence","rankingBeforeAnyTargetLabels":ranking,"portfolio":q["portfolio"],"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 experiment(q,&mut p,&id,ranking,"source/context similarity and weighted empirical outcomes from earlier independent native experiments",cancel)
}

/// A checked source-disjoint portfolio provides acquired rules and complete
/// previous provenance, not target labels or arbitrary external abilities.
pub(super) fn acquired_rules(sealed:&Value)->Result<Value,String>{let p=open(sealed)?;Ok(json!({"rules":p.rules.iter().map(|r|&r.sealed_rule).collect::<Vec<_>>(),"sourceRoots":p.source_roots,"programDigests":p.program_digests}))}
