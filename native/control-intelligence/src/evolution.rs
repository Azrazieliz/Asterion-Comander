//! Scoped native source evolution. The producer edits arithmetic Executable
//! source; the host verifier and succession journal are outside that source's
//! import graph. This does not claim general autonomous source engineering.
#[path="evolution/challenge.rs"]
mod challenge;
#[path="evolution/lowering.rs"]
pub(super) mod lowering;
#[path="evolution/producer.rs"]
mod producer;
#[path="evolution/store.rs"]
mod store;
#[path="evolution/verifier.rs"]
mod verifier;

use asterion_store::{compiler, executor::Environment, execution_budget::ExecutionBudget, Package};
use num_traits::ToPrimitive;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::Path, sync::atomic::{AtomicBool, Ordering}};

pub(super) const SAFE: i64 = 9_007_199_254_740_991;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Expr {
    Input { name: String },
    Const { value: i64 },
    Add { args: [Box<Expr>; 2] },
    Sub { args: [Box<Expr>; 2] },
    Mul { args: [Box<Expr>; 2] },
    Quot { args: [Box<Expr>; 2] },
    IfLt { name: String, threshold: i64, args: [Box<Expr>; 2] },
}
pub(super) type Domain = BTreeMap<String, [i64; 2]>;

pub(super) struct Meter<'a> {
    remaining: u64,
    pub spent: u64,
    cancel: &'a AtomicBool,
}
impl<'a> Meter<'a> {
    pub(super) fn new(work: u64, cancel: &'a AtomicBool) -> Result<Self, String> {
        if work == 0 { return Err("E_RESOURCE: positive work grant required".into()); }
        Ok(Self { remaining: work, spent: 0, cancel })
    }
    pub fn charge(&mut self, work: u64) -> Result<(), String> {
        if self.cancel.load(Ordering::Acquire) { return Err("E_CANCELLED: native source experiment".into()); }
        self.remaining = self.remaining.checked_sub(work).ok_or("E_RESOURCE: evolution work grant exhausted; retained revision unchanged")?;
        self.spent += work;
        Ok(())
    }
}

impl Expr {
    pub fn names(&self, out: &mut BTreeSet<String>, meter: &mut Meter<'_>) -> Result<(), String> {
        meter.charge(1)?;
        match self {
            Expr::Input { name } => { out.insert(name.clone()); }
            Expr::Const { value } => {
                if value.unsigned_abs() > SAFE as u64 { return Err("E_TYPE: constant outside WP09 safe-int-v1".into()); }
            }
            Expr::IfLt { name, threshold, args } => {
                if threshold.unsigned_abs() > SAFE as u64 { return Err("E_TYPE: guard threshold outside WP09 safe-int-v1".into()); }
                out.insert(name.clone());
                args[0].names(out, meter)?;
                args[1].names(out, meter)?;
            }
            Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } | Expr::Quot { args } => {
                args[0].names(out, meter)?;
                args[1].names(out, meter)?;
            }
        }
        Ok(())
    }
    pub fn source(&self) -> String {
        match self {
            Expr::Input { name } => name.clone(),
            Expr::Const { value } => value.to_string(),
            Expr::Add { args } => format!("({} + {})", args[0].source(), args[1].source()),
            Expr::Sub { args } => format!("({} - {})", args[0].source(), args[1].source()),
            Expr::Mul { args } => format!("({} * {})", args[0].source(), args[1].source()),
            Expr::Quot { args } => format!("quot({},{})", args[0].source(), args[1].source()),
            Expr::IfLt { name, threshold, args } =>
                format!("(if {name} < {threshold} then {} else {})", args[0].source(), args[1].source()),
        }
    }
    pub fn nodes(&self) -> u64 {
        match self {
            Expr::Input { .. } | Expr::Const { .. } => 1,
            Expr::IfLt { args, .. } => 4 + args[0].nodes() + args[1].nodes(),
            Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } | Expr::Quot { args } => 1 + args[0].nodes() + args[1].nodes(),
        }
    }
}

fn validate_domain(expr: &Expr, domain: &Domain, meter: &mut Meter<'_>) -> Result<(), String> {
    if domain.is_empty() { return Err("E_TYPE: nonempty bounded input domain required".into()); }
    let mut names = BTreeSet::new();
    expr.names(&mut names, meter)?;
    for (name, [lo, hi]) in domain {
        if name.is_empty() || !name.as_bytes()[0].is_ascii_alphabetic()
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || ["if", "then", "else", "true", "false", "null", "not", "and", "or", "result"].contains(&name.as_str())
            || lo > hi || lo.unsigned_abs() > SAFE as u64 || hi.unsigned_abs() > SAFE as u64 {
            return Err("E_TYPE: invalid source input name or safe integer interval".into());
        }
    }
    if !names.is_subset(&domain.keys().cloned().collect()) { return Err("E_SCOPE: expression references undeclared input".into()); }
    verifier::validate_shape(expr,meter)?;
    verifier::safe_domain(expr, domain, meter)?;
    Ok(())
}

fn source(expr: &Expr, domain: &Domain) -> String {
    let signature = domain.keys().map(|name| format!("{name}:int")).collect::<Vec<_>>().join(",");
    let guards = domain.iter().map(|(name, [lo, hi])| format!("requires not({name} < {lo}) requires not({hi} < {name})")).collect::<Vec<_>>().join(" ");
    format!("asterion 2; package ControlCandidate intelligence; export fn apply({signature}) -> int {guards} = {};\n", expr.source())
}

fn compile_candidate(expr: &Expr, domain: &Domain, path: &Path) -> Result<String, String> {
    compiler::compile(&source(expr, domain), path, &[]).map_err(|e| format!("E_COMPILER: actual WP09 source rejected: {e}"))
}

fn run_candidate(package: &Package, inputs: &Value, execution: &ExecutionBudget, cancel: &AtomicBool) -> Result<Value, String> {
    Environment::new(package, &[]).and_then(|env| env.run_budget("ControlCandidate/apply", inputs, 0, false, cancel, execution))
        .map_err(|e| format!("E_EXECUTION: WP09 candidate failed: {e}"))
}

/// Fresh values are made only after candidate source is frozen. A candidate has
/// no randomness, process, filesystem, network or verifier API in its grammar.
fn independent_inputs(domain: &Domain, count: usize, meter: &mut Meter<'_>) -> Result<Vec<Value>, String> {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| format!("E_ENTROPY: independent challenge generation: {e}"))?;
    let mut stream = u64::from_le_bytes(seed[..8].try_into().map_err(|_| "E_INVARIANT")?) | 1;
    let mut next = || { stream ^= stream << 13; stream ^= stream >> 7; stream ^= stream << 17; stream };
    let mut rows = Vec::new();
    for edge in 0..3 {
        let mut row = Map::new();
        for (name, [lo, hi]) in domain {
            meter.charge(1)?;
            let value = match edge { 0 => *lo, 1 => *hi, _ => 0i64.max(*lo).min(*hi) };
            row.insert(name.clone(), json!(value));
        }
        rows.push(Value::Object(row));
    }
    for _ in 0..count {
        let mut row = Map::new();
        for (name, [lo, hi]) in domain {
            meter.charge(1)?;
            let width = i128::from(*hi) - i128::from(*lo) + 1;
            let value = i128::from(*lo) + i128::from(next()) % width;
            row.insert(name.clone(), json!(i64::try_from(value).map_err(|_| "E_INVARIANT: generated interval")?));
        }
        rows.push(Value::Object(row));
    }
    Ok(rows)
}

fn execution_budget(q: &Value) -> Result<ExecutionBudget, String> {
    ExecutionBudget::from_request(q.get("executionBudget")).map_err(|e| e.to_string())
}
fn work_grant(q: &Value) -> Result<u64, String> {
    q.get("maximumWork").map_or(Ok(5_000_000), |v| v.as_u64().ok_or_else(|| "E_TYPE: maximumWork".into()))
}
fn count(q: &Value, key: &str, default: usize) -> Result<usize, String> {
    q.get(key).map_or(Ok(default), |v| v.as_u64().and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0).ok_or_else(|| format!("E_TYPE: positive {key} required")))
}

fn memory_grant(q:&Value)->Result<u64,String>{
    q.get("memory_bytes").map_or(Ok(asterion_store::operative::Limits::default().memory_bytes),
        |v|v.as_u64().filter(|n|*n>0).ok_or_else(||"E_TYPE: positive native memory grant required".into()))
}

/// A conservative source-derived admission estimate, not a measured allocator
/// peak. Dense polynomial construction can grow much faster than source text;
/// charge its possible terms, coefficient widths, candidate ASTs and proof
/// copies before allocating those structures. The caller can renew the grant.
fn admit_source_memory(expr:&Expr,domain:&Domain,maximum_candidates:usize,memory:u64,meter:&mut Meter<'_>)->Result<Value,String>{
    #[derive(Clone,Copy)]
    struct Shape{terms:u128,degree:u128,bits:u128}
    fn shape(expr:&Expr,meter:&mut Meter<'_>)->Result<Shape,String>{
        meter.charge(1)?;
        Ok(match expr{
            Expr::Input{..}=>Shape{terms:1,degree:1,bits:1},
            Expr::Const{value}=>Shape{terms:u128::from(*value!=0),degree:0,
                bits:u128::from((64-value.unsigned_abs().leading_zeros()).max(1))},
            Expr::Quot{args}=>shape(&args[0],meter)?,
            Expr::IfLt{args,..}=>{
                let a=shape(&args[0],meter)?;let b=shape(&args[1],meter)?;
                Shape{terms:a.terms.saturating_add(b.terms).saturating_add(1),
                    degree:a.degree.max(b.degree),bits:a.bits.max(b.bits).max(53)}
            },
            Expr::Add{args}|Expr::Sub{args}|Expr::Mul{args}=>{
                let a=shape(&args[0],meter)?;let b=shape(&args[1],meter)?;
                if matches!(expr,Expr::Mul{..}){
                    let collisions=a.terms.min(b.terms).max(1);
                    let extra=u128::from(128-collisions.saturating_sub(1).leading_zeros());
                    Shape{terms:a.terms.saturating_mul(b.terms),degree:a.degree.saturating_add(b.degree),
                        bits:a.bits.saturating_add(b.bits).saturating_add(extra)}
                }else{Shape{terms:a.terms.saturating_add(b.terms),degree:a.degree.max(b.degree),bits:a.bits.max(b.bits).saturating_add(1)}}
            },
        })
    }
    let derived=shape(expr,meter)?;
    let variables=domain.len()as u128;
    let longest=domain.keys().map(String::len).max().unwrap_or(0)as u128;
    let term_bytes=192u128.saturating_add(variables.saturating_mul(160u128.saturating_add(longest)))
        .saturating_add(derived.bits.div_ceil(8));
    let polynomial_working=derived.terms.saturating_mul(term_bytes).saturating_mul(variables.saturating_add(16));
    let nodes=derived.terms.max(1).saturating_mul(derived.degree.saturating_add(1)).saturating_mul(4);
    let candidate_working=nodes.saturating_mul(384u128.saturating_add(longest.saturating_mul(2)))
        .saturating_mul(maximum_candidates as u128).saturating_mul(3);
    let estimate=(16u128<<20).saturating_add(polynomial_working).saturating_add(candidate_working);
    if estimate>u128::from(memory){return Err(format!("E_RESOURCE: conservative evolution working-set estimate {estimate} bytes exceeds host memory grant {memory}; no candidate construction admitted"));}
    Ok(json!({"kind":"conservative-source-combinatorial-admission","estimatedBytes":estimate.to_string(),"memoryGrant":memory,
        "termUpperBound":derived.terms.to_string(),"degreeUpperBound":derived.degree.to_string(),
        "coefficientBitsUpperBound":derived.bits.to_string(),"measuredAllocationPeak":false}))
}

pub fn execute(q: &Value) -> Result<Value, String> { execute_cancel(q, &AtomicBool::new(false)) }

pub fn execute_cancel(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let op = q.get("operation").or_else(|| q.get("op")).and_then(Value::as_str).ok_or("E_TYPE: evolution operation")?;
    let path = q["workspace"].as_str().ok_or("E_AUTHORITY: host-bound evolution workspace required")?;
    let memory=memory_grant(q)?;
    if memory<16<<20{return Err("E_RESOURCE: evolution source/journal working-set admission needs at least 16 MiB under the current host implementation".into());}
    let mut store = store::Store::open(Path::new(path))?;
    match op {
        "evolution.inspect" => store.inspect(),
        "evolution.verify_current" => verify_retained(q,&store,cancel,false),
        "evolution.verify_previous" => verify_retained(q,&store,cancel,true),
        "evolution.open_challenge" => challenge::open(q,&store,cancel),
        "evolution.assess_challenge" => challenge::assess(q,&store,cancel),
        "evolution.challenge_status" => challenge::status(q,&store),
        "evolution.optimize" => optimize(q, &mut store, cancel),
        "evolution.rollback" => store.rollback(q["expectedCurrent"].as_str().ok_or("E_CONFLICT: exact current revision required")?),
        "evolution.invoke" => {
            let revision = store.current()?;
            // A learned invocation is bound to the exact qualified revision,
            // not whichever implementation happens to be live after rollback.
            // Compare and execute under the same exclusive workspace lock.
            if let Some(expected) = q.get("expectedRevision") {
                if revision.is_empty() || expected.as_str() != Some(revision.as_str()) {
                    return Err("E_CONFLICT: requested executable revision is no longer active".into());
                }
            }
            let record = store.current_record()?;
            let expr: Expr = serde_json::from_value(record["expression"].clone()).map_err(|e| e.to_string())?;
            let domain: Domain = serde_json::from_value(record["domain"].clone()).map_err(|e| e.to_string())?;
            let mut meter = Meter::new(work_grant(q)?, cancel)?;
            validate_domain(&expr, &domain, &mut meter)?;
            verifier::validate_inputs(&q["inputs"], &domain)?;
            let package = store.open_package(&record)?;
            let receipt = run_candidate(&package, &q["inputs"], &execution_budget(q)?, cancel)?;
            let expected = verifier::evaluate(&expr, &q["inputs"], &mut meter)?;
            if receipt["result"].as_i64() != expected.to_i64() { return Err("E_VERIFICATION: retained program disagrees with host arithmetic".into()); }
            let mut answer=json!({"revision": revision, "receipt": receipt, "verified": true,
                "scope": "qualified bounded arithmetic executable", "generalIntelligenceQualified": false});
            if q["includeSourceExpression"]==true{
                if q["expectedRevision"]!=revision||q["domain"]!=record["domain"]{
                    return Err("E_CONFLICT: exact active source and domain required for reuse".into());
                }
                answer["sourceExpression"]=record["expression"].clone();
            }
            Ok(answer)
        }
        _ => Err(format!("E_UNSUPPORTED: evolution operation {op}")),
    }
}

/// Verify that an already retained successor implements the caller's exact
/// source contract. This never rebases the original source onto the successor,
/// promotes a revision, rewrites an experiment, or changes the live lineage.
fn verify_retained(q:&Value,store:&store::Store,cancel:&AtomicBool,previous:bool)->Result<Value,String>{
    let current=store.current()?;
    let expected=q["expectedCurrent"].as_str().filter(|pin|!pin.is_empty()).ok_or("E_CONFLICT: exact current revision required for source reuse")?;
    if current!=expected{return Err("E_CONFLICT: current revision changed before independent reuse verification".into());}
    let target=if previous {
        let prior=q["expectedPrevious"].as_str().filter(|pin|!pin.is_empty()).ok_or("E_CONFLICT: exact previous revision required for rollback qualification")?;
        if prior!=store.previous(){return Err("E_CONFLICT: previous revision changed before verification".into());}
        prior
    }else{expected};
    let record=store.integrity_record(target)?;
    let mut qualification=store.qualification(target,&record)?;
    let requalify=record["verifierRevision"]!=verifier::revision() && qualification.is_none();
    let original:Expr=serde_json::from_value(q["expression"].clone()).map_err(|e|format!("E_TYPE: requested source expression: {e}"))?;
    let retained:Expr=serde_json::from_value(record["expression"].clone()).map_err(|e|format!("E_INTEGRITY: retained expression: {e}"))?;
    let domain:Domain=serde_json::from_value(q["domain"].clone()).map_err(|e|format!("E_TYPE: requested input domain: {e}"))?;
    let retained_domain:Domain=serde_json::from_value(record["domain"].clone()).map_err(|e|format!("E_INTEGRITY: retained input domain: {e}"))?;
    if domain!=retained_domain{return Err("E_CONFLICT: requested reuse domain differs from the retained exact source contract".into());}
    let mut meter=Meter::new(work_grant(q)?,cancel)?;
    validate_domain(&original,&domain,&mut meter)?;
    validate_domain(&retained,&domain,&mut meter)?;
    let admission=admit_source_memory(&original,&domain,1,memory_grant(q)?,&mut meter)?;
    let proof=verifier::equivalent(&original,&retained,&domain,&mut meter)?;
    if requalify {
        // Old evidence is not permission to execute a package. Rebuild the
        // exact safe source and require byte-for-byte package identity first.
        meter.charge(retained.nodes())?;
        let temp=store.trial_directory()?;
        let path=temp.path().join("reevaluated.asterion");
        let rebuilt=compile_candidate(&retained,&domain,&path)?;
        if record["packageRevision"]!=rebuilt || record["packageSha256"]!=store::Store::package_hash(&path)? {
            return Err("E_REQUALIFY: newly compiled source does not reproduce the exact retained package".into());
        }
    }
    let mut inputs=record["retainedInputs"].as_array().cloned().filter(|rows|!rows.is_empty())
        .ok_or("E_EVIDENCE: current executable lacks retained independently checked inputs")?;
    let fresh=count(q,"challengeCount",8)?;
    inputs.extend(independent_inputs(&domain,fresh,&mut meter)?);
    verifier::boundary_inputs(&original,&domain,&mut inputs,&mut meter)?;
    let mut distinct=BTreeSet::new();inputs.retain(|row|distinct.insert(row.to_string()));
    let package=store.open_package(&record)?;
    let budget=execution_budget(q)?;
    let mut steps=0u64;
    for row in &inputs{
        meter.charge(original.nodes().saturating_add(retained.nodes()))?;
        verifier::validate_inputs(row,&domain)?;
        let expected=verifier::evaluate(&original,row,&mut meter)?;
        if expected!=verifier::evaluate(&retained,row,&mut meter)?{return Err("E_VERIFICATION: source reuse arithmetic disagrees after exact proof".into());}
        let receipt=run_candidate(&package,row,&budget,cancel)?;
        if receipt["result"].as_i64()!=expected.to_i64(){return Err("E_VERIFICATION: current native package disagrees with the requested source contract".into());}
        steps=steps.checked_add(receipt["steps"].as_u64().ok_or("E_RECEIPT: current native execution steps missing")?).ok_or("E_RESOURCE: source reuse step accounting overflow")?;
    }
    if requalify {
        meter.charge(1)?;
        let evidence=json!({"schema":"asterion.control.retained-requalification/1","targetRevision":target,
            "sourceSha256":record["sourceSha256"],"packageSha256":record["packageSha256"],
            "packageRevision":record["packageRevision"],"verifierRevision":verifier::revision(),
            "previousVerifierRevision":record["verifierRevision"],"domain":domain,"proof":proof,
            "packageRecompiled":true,"verified":true,"checkedInputs":inputs.len(),"independentInputs":inputs,
            "freshChallengesRequested":fresh,"runtimeSteps":steps,"sourceRewritten":false,
            "promotionPerformed":false,"generalIntelligenceQualified":false});
        qualification=Some(store.qualify(target,&record,&evidence)?);
    }
    let artifact=if previous{Value::Null}else{store.artifact()?};
    Ok(json!({"equivalent":true,"verified":true,"proof":proof,"current":current,"artifact":artifact,
        "verifiedRevision":target,"packageRecompiled":requalify,"requalified":requalify,"qualification":qualification,
        "reused":true,"improved":false,"promotionPerformed":false,"sourceRewritten":false,
        "packageIntegrityVerified":true,"exactDomainVerified":true,"checkedInputs":inputs.len(),"runtimeSteps":steps,
        "memoryAdmission":admission,"work":meter.spent,"generalIntelligenceQualified":false}))
}

fn optimize(q: &Value, store: &mut store::Store, cancel: &AtomicBool) -> Result<Value, String> {
    let mut meter = Meter::new(work_grant(q)?, cancel)?;
    meter.charge(1)?;
    let execution = execution_budget(q)?;
    let challenge_count = count(q, "challengeCount", 24)?;
    let maximum_candidates = count(q, "maximumCandidates", 64)?;
    let gate=challenge::gate(q,store)?;
    let q=gate.as_ref().map_or(q,|g|&g.request);
    let heldout=gate.as_ref().map(|g|&g.evidence);
    let mut plan=json!({"operation":"evolution.optimize",
        "expectedCurrent":q["expectedCurrent"].as_str().unwrap_or(""),"expression":q["expression"],"domain":q["domain"],
        "challengeCount":challenge_count,"maximumCandidates":maximum_candidates,"executionBudget":execution.describe(),
        "verifierRevision":verifier::revision()});
    if let Some(binding)=heldout {plan["heldoutEvidence"]=binding.clone();}
    let plan_digest=store::hash(&asterion_store::operative::canonical(&plan).map_err(|e|e.to_string())?);
    let checkpoint = store.read_checkpoint()?.filter(|v|v["planDigest"]==plan_digest);
    let before = store.current()?;
    if !before.is_empty() {store.current_record()?;}
    if let Some(done)=checkpoint.as_ref().filter(|v|v["state"]=="complete"){
        let mut result=done["result"].clone();
        if result["current"]!=before{return Err("E_CONFLICT: this request already completed, but its effect is no longer current; no promotion replayed".into());}
        result["replayedReceipt"]=json!(true);
        return Ok(result);
    }
    let resumed=checkpoint.as_ref().filter(|v|["candidate-experiment","promotion-ready"].contains(&v["state"].as_str().unwrap_or("")));
    if let Some(saved)=resumed {
        if saved["baseline"]!=before && saved["target"]!=before && !(before.is_empty() && saved["initialCurrent"]=="") {
            return Err("E_CONFLICT: retained source changed while experiment was interrupted; automatic replay prohibited".into());
        }
    }else if q["expectedCurrent"].as_str().unwrap_or("") != before {
        return Err("E_CONFLICT: expectedCurrent must match retained executable; no live source mutated".into());
    }
    let (baseline, domain, parent): (Expr, Domain, String) = if let Some(saved)=resumed {
        (serde_json::from_value(saved["baselineExpression"].clone()).map_err(|e|e.to_string())?,
            serde_json::from_value(saved["domain"].clone()).map_err(|e|e.to_string())?,saved["baselineParent"].as_str().unwrap_or("").to_owned())
    }else if before.is_empty() {
        (serde_json::from_value(q["expression"].clone()).map_err(|e| format!("E_TYPE: bounded integer expression: {e}"))?,
         serde_json::from_value(q["domain"].clone()).map_err(|e| format!("E_TYPE: domain: {e}"))?, String::new())
    } else {
        let record = store.current_record()?;
        if q.get("expression").is_some() && q["expression"] != record["expression"] { return Err("E_CONFLICT: supplied baseline differs from current source".into()); }
        if q.get("domain").is_some() && q["domain"] != record["domain"] { return Err("E_CONFLICT: experiment cannot silently change retained domain".into()); }
        (serde_json::from_value(record["expression"].clone()).map_err(|e| e.to_string())?,
         serde_json::from_value(record["domain"].clone()).map_err(|e| e.to_string())?, before.clone())
    };
    validate_domain(&baseline, &domain, &mut meter)?;
    let memory_admission=admit_source_memory(&baseline,&domain,maximum_candidates,memory_grant(q)?,&mut meter)?;
    let trial_root = store.trial_directory()?;
    let (baseline_path,baseline_pin)=if let Some(saved)=resumed {
        let record=store.retained_record(saved["baseline"].as_str().ok_or("E_INTEGRITY: checkpoint baseline")?)?;
        (store.package_path(&record)?,record["packageRevision"].as_str().ok_or("E_INTEGRITY: baseline package revision")?.to_owned())
    }else{
        let path=trial_root.path().join("baseline.asterion");
        let pin=compile_candidate(&baseline,&domain,&path)?;
        (path,pin)
    };
    if let Some(gate)=&gate {
        if q["expectedCurrent"]=="" && (gate.evidence["sourceSha256"]!=store::hash(source(&baseline,&domain).as_bytes())
            || gate.evidence["packageSha256"]!=store::Store::package_hash(&baseline_path)?) {
            return Err("E_INTEGRITY: activation candidate differs from the assessed package".into());
        }
    }
    let baseline_package = Package::open(&baseline_path).map_err(|e| e.to_string())?;
    meter.charge(u64::try_from(challenge_count).map_err(|_| "E_RESOURCE: challenge extent")?)?;
    let mut retained = Vec::new();
    if let Some(saved)=resumed {
        retained=saved["independentInputs"].as_array().cloned().ok_or("E_INTEGRITY: checkpoint independent inputs")?;
    }else if !before.is_empty() {
        retained = store.current_record()?["retainedInputs"].as_array().cloned().unwrap_or_default();
    }
    // Producer sees the source and domain, never these generated values.
    let mut candidates = producer::candidates(&baseline, &domain, maximum_candidates, &mut meter)?;
    if resumed.is_none(){
        retained.extend(independent_inputs(&domain, challenge_count, &mut meter)?);
        if let Some(gate)=&gate {retained.extend(gate.points.iter().cloned());}
        verifier::boundary_inputs(&baseline,&domain,&mut retained,&mut meter)?;
    }
    let mut unique = BTreeSet::new();
    retained.retain(|v| unique.insert(v.to_string()));
    let mut baseline_steps = resumed.and_then(|v|v["baselineRuntimeSteps"].as_u64()).unwrap_or(0);
    if resumed.is_none(){for row in &retained {
        meter.charge(baseline.nodes())?;
        verifier::validate_inputs(row, &domain)?;
        let result = run_candidate(&baseline_package, row, &execution, cancel)?;
        if result["result"].as_i64() != verifier::evaluate(&baseline, row, &mut meter)?.to_i64() { return Err("E_VERIFICATION: baseline compiler/runtime disagreement".into()); }
        baseline_steps = baseline_steps.checked_add(result["steps"].as_u64().ok_or("E_RECEIPT: actual WP09 steps missing")?).ok_or("E_RESOURCE: step accounting overflow")?;
    }}
    let baseline_record = json!({"schema":"asterion.control.executable-revision/1", "parent":parent,
        "expression":baseline, "domain":domain, "source":source(&baseline,&domain), "packageRevision":baseline_pin,
        "verifierRevision":verifier::revision(), "retainedInputs":retained,
        "evidence":{"kind":"baseline-compiled-and-independent-arithmetic-checked","cases":retained.len(),"runtimeSteps":baseline_steps},
        "scope":"bounded safe-int executable with optional checked guards and polynomial or constant-divisor quotient leaves","heldoutEvidence":heldout,"generalIntelligenceQualified":false});
    let baseline_revision = if let Some(saved)=resumed{saved["baseline"].as_str().ok_or("E_INTEGRITY: checkpoint baseline revision")?.to_owned()}
        else if before.is_empty() { store.retain(&baseline_record, &baseline_path)? } else { before.clone() };
    let mut best = baseline.clone();
    let mut best_steps = baseline_steps;
    let mut best_path = baseline_path;
    let mut best_pin = baseline_pin;
    let mut best_revision=baseline_revision.clone();
    let mut reports = resumed.and_then(|v|v["trials"].as_array()).cloned().unwrap_or_default();
    if let Some(saved)=resumed{
        best_revision=saved["bestRevision"].as_str().ok_or("E_INTEGRITY: checkpoint best revision")?.to_owned();
        let best_record=store.retained_record(&best_revision)?;
        best=serde_json::from_value(best_record["expression"].clone()).map_err(|e|e.to_string())?;
        best_steps=saved["bestRuntimeSteps"].as_u64().ok_or("E_INTEGRITY: checkpoint measured work")?;
        best_path=store.package_path(&best_record)?;
        best_pin=best_record["packageRevision"].as_str().ok_or("E_INTEGRITY: checkpoint package revision")?.to_owned();
        if reports.len()>candidates.len(){return Err("E_INTEGRITY: checkpoint completed more candidates than constructed".into());}
        candidates.drain(..reports.len());
    }
    let checkpoint_body=|state:&str, reports:&[Value], best_revision:&str,best_steps:u64,target:&str,work:u64|json!({
        "state":state,"planDigest":plan_digest,"initialCurrent":q["expectedCurrent"].as_str().unwrap_or(""),
        "baseline":baseline_revision,"baselineExpression":baseline,"baselineParent":parent,"domain":domain,
        "independentInputs":retained,"baselineRuntimeSteps":baseline_steps,"bestRevision":best_revision,
        "bestRuntimeSteps":best_steps,"completedCandidates":reports.len(),"trials":reports,"target":target,"work":work});
    // Both source identity and independent cases survive a process stop. The
    // active pointer is exposed only after this complete baseline checkpoint.
    let retained_target=resumed.filter(|v|v["state"]=="promotion-ready").and_then(|v|v["target"].as_str()).unwrap_or("");
    store.checkpoint(&checkpoint_body(if retained_target.is_empty(){"candidate-experiment"}else{"promotion-ready"},
        &reports,&best_revision,best_steps,retained_target,meter.spent))?;
    if before.is_empty() { store.activate("", &baseline_revision, "bootstrap-baseline")?; }
    while let Some((hypothesis, candidate)) = candidates.pop_front() {
        meter.charge(candidate.nodes())?;
        let assessment = (|| -> Result<(Value, std::path::PathBuf, String), String> {
            let proof = verifier::equivalent(&baseline, &candidate, &domain, &mut meter)?;
            let candidate_path = trial_root.path().join(format!("candidate-{}.asterion", reports.len()));
            let pin = compile_candidate(&candidate, &domain, &candidate_path)?;
            let package = Package::open(&candidate_path).map_err(|e| e.to_string())?;
            let mut steps = 0u64;
            for row in &retained {
                meter.charge(candidate.nodes())?;
                let receipt = run_candidate(&package, row, &execution, cancel)?;
                let expected = verifier::evaluate(&baseline, row, &mut meter)?;
                if receipt["result"].as_i64() != expected.to_i64() { return Err("E_COUNTEREXAMPLE: compiled candidate result changed an independent input".into()); }
                let measured = receipt["steps"].as_u64().ok_or("E_RECEIPT: candidate runtime steps missing")?;
                steps = steps.checked_add(measured).ok_or("E_RESOURCE: candidate step accounting overflow")?;
            }
            Ok((json!({"hypothesis":hypothesis,"sourceSha256":store::hash(source(&candidate,&domain).as_bytes()),
                "expression":candidate,"proof":proof,"cases":retained.len(),"runtimeSteps":steps,"packageRevision":pin}),candidate_path,pin))
        })();
        match assessment {
            Ok((report, path, pin)) => {
                let steps = report["runtimeSteps"].as_u64().ok_or("E_RECEIPT")?;
                if steps < best_steps {
                    best = candidate; best_steps = steps; best_path = path; best_pin = pin;
                    let retained_candidate=json!({"schema":"asterion.control.executable-revision/1","parent":baseline_revision,
                        "expression":best,"domain":domain,"source":source(&best,&domain),"packageRevision":best_pin,
                        "verifierRevision":verifier::revision(),"retainedInputs":retained,
                        "evidence":{"kind":"verified-nonactive-candidate","proof":report["proof"],"cases":retained.len(),
                            "baselineRuntimeSteps":baseline_steps,"runtimeSteps":best_steps},
                        "scope":"bounded safe-int executable with optional checked guards and polynomial or constant-divisor quotient leaves","heldoutEvidence":heldout,"generalIntelligenceQualified":false});
                    best_revision=store.retain(&retained_candidate,&best_path)?;
                }
                reports.push(report);
            }
            Err(error) => {
                // Resource interruption is a resumable execution state, not
                // negative evidence about a source candidate. Do not mark the
                // unfinished candidate complete or retire it from the search.
                if cancel.load(Ordering::Acquire) || error.starts_with("E_RESOURCE:") || error.contains("E_CANCELLED")
                    || error.contains("E_RESOURCE_EXHAUSTED") || error.contains("E_LIMIT: execution budget") { return Err(error); }
                reports.push(json!({"hypothesis":hypothesis,"expression":candidate,
                    "source":source(&candidate,&domain),"rejected":true,"error":error}));
            }
        }
        store.checkpoint(&checkpoint_body("candidate-experiment",&reports,&best_revision,best_steps,"",meter.spent))?;
    }
    let improved = best_steps < baseline_steps;
    let mut promotion_receipt = None;
    let after = if improved {
        let promotion = store.stage_promotion(&baseline_revision,&best_revision)?;
        let record = json!({"schema":"asterion.control.executable-revision/1","parent":baseline_revision,
            "expression":best,"domain":domain,"source":source(&best,&domain),"packageRevision":best_pin,
            "verifierRevision":verifier::revision(),"retainedInputs":retained,
            "evidence":{"kind":"exact-equivalence-safe-domain-and-actual-native-execution","cases":retained.len(),
                "baselineRuntimeSteps":baseline_steps,"runtimeSteps":best_steps,"savedRuntimeSteps":baseline_steps-best_steps,"trials":reports},
            "promotionReceipt":promotion,
            "scope":"bounded safe-int executable with optional checked guards and polynomial or constant-divisor quotient leaves","heldoutEvidence":heldout,"generalIntelligenceQualified":false});
        let revision = store.retain(&record, &best_path)?;
        meter.charge(1)?;
        if !retained_target.is_empty() && retained_target!=revision {
            return Err("E_CONFLICT: prepared promotion no longer has the same evidence-bound target".into());
        }
        store.checkpoint(&checkpoint_body("promotion-ready",&reports,&best_revision,best_steps,&revision,meter.spent))?;
        promotion_receipt=Some(promotion);
        revision
    } else { baseline_revision.clone() };
    let experiment = store.experiment(&json!({"schema":"asterion.control.source-experiment/1","baseline":baseline_revision,
        "current":after,"baselineRuntimeSteps":baseline_steps,"candidateRuntimeSteps":best_steps,"improved":improved,
        "independentInputs":retained,"trials":reports,"verifierRevision":verifier::revision(),
        "heldoutEvidence":heldout,"promotionReceipt":promotion_receipt}))?;
    // A restart after activation must be able to recover the immutable
    // evidence even when the final convenience checkpoint was not saved.
    if improved && store.current()?!=after{store.activate(&baseline_revision,&after,"verified-source-optimization")?;}
    let result = json!({"scope":"native executable source evolution","baseline":baseline_revision,"current":after,"improved":improved,
        "experiment":experiment,"promotionReceipt":promotion_receipt,"heldoutEvidence":heldout,"artifact":store.artifact()?,"resumedCheckpoint":resumed.is_some(),"memoryAdmission":memory_admission,
        "deficiency":{"kind":"redundant executable computation","baselineAstNodes":baseline.nodes(),"baselineRuntimeSteps":baseline_steps},
        "candidateAstNodes":best.nodes(),"candidateRuntimeSteps":best_steps,"savedRuntimeSteps":baseline_steps-best_steps,
        "independentChecks":{"verifierRevision":verifier::revision(),"exactProgramEquivalence":true,
            "exactPolynomialEquivalence":!matches!(baseline,Expr::Quot{..}|Expr::IfLt{..}),
            "exactNumeratorPolynomialEquivalence":!matches!(baseline,Expr::IfLt{..}),
            "guardBoundariesChecked":matches!(baseline,Expr::IfLt{..}),
            "quotientDivisorPreserved":matches!(baseline,Expr::Quot{..}),"safeIntermediateDomain":true,
            "freshChallengeCount":challenge_count,"retainedAndBoundaryCases":retained.len(),"candidateHasVerifierImports":false},
        "trials":reports,"work":meter.spent,"source":source(&best,&domain),"expression":best,
        "generalIntelligenceQualified":false,"generalSourceEngineeringQualified":false,
        "isolation":"WP09 pure typed expression runtime; no candidate filesystem/network/process/clock imports; host verifier and journal outside candidate scope"});
    store.checkpoint(&json!({"state":"complete","planDigest":plan_digest,"result":result}))?;
    Ok(result)
}
