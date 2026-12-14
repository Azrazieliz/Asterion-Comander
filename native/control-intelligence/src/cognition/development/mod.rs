//! Control-owned development of executable intelligence. Pure numerical producers and closed
//! WP09 consumers share the mechanism execution boundary. Content identity is never host authority.
pub mod architecture;
pub mod diagnosis;
pub mod discovery;
pub mod interaction;
mod numerical;
mod semantic_consumer;

use super::{continuation, engineering};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, sync::atomic::{AtomicBool, Ordering}};

const MECHANISM: &str = "asterion.control.computational-mechanism/1";
const EXECUTION: &str = "asterion.control.mechanism-execution/1";
const EXECUTION_DOMAIN: &str = "control.development.execution-checkpoint";

pub(crate) fn digest(domain: &str, value: &Value) -> Result<String, String> {
    engineering::digest(domain, value)
}
pub(crate) fn nonempty(value: &Value, key: &str) -> Result<String, String> {
    engineering::nonempty(value, key)
}
fn is_type(kind: &str) -> bool {
    matches!(kind, "any" | "null" | "boolean" | "integer" | "number" | "string" | "array" | "object")
}
fn continuation_operation(operation: &str) -> bool {
    // Exact operation profile of the pinned shared explicit-stack VM. This is
    // admission metadata, not another interpreter or a computational language.
    matches!(operation,"const"|"input"|"var"|"if"|"assert"|"let"|"and"|"or"|"call"
        |"map"|"filter"|"fold"|"group"|"sort"|"unique"|"iterate"|"range"
        |"entries"|"length"|"keys"|"normalize"|"digest"|"not"|"text.chars"|"text.byte-length"
        |"match"|"identity"|"object"|"at"|"rational"|"text.slice"|"linear.solve"
        |"chunk.digest"|"bytes.length"|"bytes.sha256"|"bytes.concat"|"compare"|"integer"
        |"arithmetic"|"concat"|"merge"|"array"|"record"|"get")
}
fn admit_request(q: &Value, memory: u64) -> Result<(), String> {
    let required = engineering::resident_bytes(q)?.saturating_mul(4);
    if required > memory { return Err(format!("E_RESOURCE: developmental input requires {required} estimated bytes before cloning; retained host input is unchanged")); }
    Ok(())
}
pub(crate) fn matches_type(value: &Value, kind: &str) -> bool {
    match kind {
        "any" => true, "null" => value.is_null(), "boolean" => value.is_boolean(),
        "integer" => value.is_i64() || value.is_u64(), "number" => value.is_number(),
        "string" => value.is_string(), "array" => value.is_array(), "object" => value.is_object(),
        _ => false,
    }
}
fn pointer_valid(path: &str) -> bool {
    if !path.is_empty() && !path.starts_with('/') { return false; }
    let mut chars = path.chars();
    while let Some(c) = chars.next() {
        if c == '~' && !matches!(chars.next(), Some('0' | '1')) { return false; }
    }
    true
}
pub(crate) fn roots(value: &Value) -> Result<BTreeSet<String>, String> {
    value.as_array().ok_or("E_PROVENANCE: sourceRoots must be original root identities")?.iter()
        .map(|r| r.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
             .ok_or_else(|| "E_PROVENANCE: nonempty original root identity".into())).collect()
}

/// Prepare exact operational identity, without admitting or activating it.
/// Optional contract meanings are hashed verbatim: same dimensions do not
/// permit reinterpretation of units, coordinates or class ordering.
pub(crate) fn make_mechanism(q: &Value) -> Result<Value, String> {
    let id = nonempty(q, "id")?;
    let program = q.get("program").ok_or("E_INPUT: executable mechanism program required")?;
    let contract = q.get("contract").ok_or("E_INPUT: mechanism contract required")?;
    let inputs = contract["inputTypes"].as_object().ok_or("E_TYPE: explicit inputTypes contract required")?;
    let output = contract["outputType"].as_str().filter(|t| is_type(t))
        .ok_or("E_TYPE: supported outputType contract required")?;
    for (path, kind) in inputs {
        if !pointer_valid(path) || !kind.as_str().is_some_and(is_type) {
            return Err("E_TYPE: typed input contract requires valid JSON pointers and native types".into());
        }
    }
    semantic_consumer::validate_contract(contract)?;
    let analysis = engineering::analyze_program(program, Some(&contract["inputTypes"]))?;
    if analysis["pure"] != true { return Err("E_EFFECT: developmental mechanisms cannot invoke ambient host effects".into()); }
    if analysis["lexicallyClosed"] != true { return Err("E_SCOPE: mechanism contains unresolved lexical or function dependencies".into()); }
    if analysis["nodes"].as_array().is_some_and(|nodes| nodes.iter().any(|node| node["operation"] == "rewrite")) {
        return Err("E_PROFILE: dynamic rewrite rule computation requires an operational source-closure contract before mechanism evolution".into());
    }
    if let Some(nodes) = analysis["nodes"].as_array() {
        for node in nodes {
            let operation = node["operation"].as_str().ok_or("E_TYPE: executable operation identity")?;
            if !continuation_operation(operation) {
                return Err(format!("E_PROFILE: {operation} is outside the pinned resumable mechanism execution profile"));
            }
        }
    }
    if let Some(functions) = program["functions"].as_object() {
        for (name, f) in functions {
            let parameters = f["parameters"].as_array().ok_or("E_TYPE: function parameters")?;
            let mut names = BTreeSet::new();
            if name.is_empty() || parameters.iter().any(|p| p.as_str().filter(|p| !p.is_empty()).is_none_or(|p| !names.insert(p))) {
                return Err("E_SCOPE: unique nonempty function and parameter names required".into());
            }
        }
    }
    let body_type = if program["returnTrace"] == true { "object" } else {
        analysis["nodes"].as_array().and_then(|a| a.iter().find(|r| r["path"] == "/body"))
            .and_then(|r| r["resultType"].as_str()).unwrap_or("any")
    };
    if output != "any" && body_type != "any" && body_type != output && !(output == "number" && body_type == "integer") {
        return Err(format!("E_TYPE: declared output {output} contradicts executable result {body_type}"));
    }
    let mut source_roots = roots(&q["sourceRoots"])?;
    if source_roots.is_empty() { return Err("E_PROVENANCE: executable acquisition source closure required".into()); }
    let dependencies = q.get("dependencies").cloned().unwrap_or(json!([]));
    let mut ids = BTreeSet::new();
    for dep in dependencies.as_array().ok_or("E_TYPE: exact mechanism dependencies required")? {
        let key = (nonempty(dep, "id")?, nonempty(dep, "revision")?);
        nonempty(dep, "programDigest")?;
        if !ids.insert(key) { return Err("E_DEPENDENCY: duplicate dependency revision".into()); }
        if let Some(name) = dep.get("functionName") {
            let name = name.as_str().ok_or("E_TYPE: dependency functionName")?;
            let definition = program["functions"].get(name).ok_or("E_DEPENDENCY: declared function has no executable body")?;
            if let Some(pin) = dep.get("definitionDigest") {
                if pin != &digest("control.development.function", definition)? {
                    return Err("E_DEPENDENCY: executable dependency definition changed".into());
                }
            }
        }
        if let Some(lineage) = dep.get("sourceRoots") { source_roots.extend(roots(lineage)?); }
    }
    let predecessor = q.get("predecessor").cloned().unwrap_or(Value::Null);
    let mut mechanism = json!({"schema":MECHANISM,"id":id,"program":program,
        "programDigest":digest("control.engineering.source",program)?,"contract":contract,
        "sourceRoots":source_roots,"dependencies":dependencies,"predecessor":predecessor});
    mechanism["revision"] = json!(digest("control.development.mechanism", &mechanism)?);
    Ok(mechanism)
}

pub(crate) fn validate_mechanism(mechanism: &Value) -> Result<Value, String> {
    if mechanism["schema"] != MECHANISM { return Err("E_SCHEMA: executable computational mechanism required".into()); }
    let rebuilt = make_mechanism(mechanism)?;
    if rebuilt != *mechanism { return Err("E_INTEGRITY: mechanism operational identity or revision changed".into()); }
    engineering::analyze_program(&mechanism["program"], Some(&mechanism["contract"]["inputTypes"]))
}

fn verify_input(mechanism: &Value, input: &Value) -> Result<(), String> {
    for (path, kind) in mechanism["contract"]["inputTypes"].as_object().ok_or("E_TYPE: input contract")? {
        if input.pointer(path).is_none_or(|value| !matches_type(value, kind.as_str().unwrap_or(""))) {
            return Err(format!("E_DOMAIN: unsupported mechanism input at {path}"));
        }
    }
    Ok(())
}

/// Runtime trace observes the existing VM's actual admitted frame transitions.
/// It does not instrument the program or change shared execution semantics.
#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Execution {
    schema: String, mechanism: Value, input: Value, input_digest: String, vm: Value,
    reached_paths: BTreeMap<String, u64>, reached_functions: BTreeSet<String>,
    transitions: u64, primitive_work: u64, revision: u64,
}
fn seal_execution(state: &Execution) -> Result<Value, String> {
    let state = engineering::encode(state)?;
    Ok(json!({"digest":digest(EXECUTION_DOMAIN,&state)?,"state":state}))
}
fn open_execution(cp: &Value) -> Result<Execution, String> {
    if cp["digest"] != digest(EXECUTION_DOMAIN, &cp["state"])? { return Err("E_INTEGRITY: mechanism execution checkpoint".into()); }
    let state: Execution = serde_json::from_value(cp["state"].clone()).map_err(|e| format!("E_CHECKPOINT: mechanism execution: {e}"))?;
    validate_mechanism(&state.mechanism)?;
    if state.schema != EXECUTION || state.input_digest != digest("control.development.input", &state.input)?
        || state.vm["state"]["program"] != state.mechanism["program"] || state.vm["state"]["input"] != state.input
        || state.vm["state"]["totalSteps"].as_u64() != Some(state.transitions)
        || state.vm["state"]["nativeWork"].as_u64() != Some(state.primitive_work) {
        return Err("E_REVISION: mechanism execution source, input or cursor mismatch".into());
    }
    verify_input(&state.mechanism, &state.input)?;
    Ok(state)
}
fn execute_mechanism(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    if semantic_consumer::applies(&q["mechanism"])||semantic_consumer::applies(&q["checkpoint"]["state"]["mechanism"]){
        semantic_consumer::run(q,cancel)
    }else{execute_raw_mechanism(q,cancel)}
}
fn execute_raw_mechanism(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    admit_request(q,q["grant"]["memoryBytes"].as_u64().unwrap_or(64 << 20))?;
    let mut state = if let Some(cp) = q.get("checkpoint") {
        if q.get("mechanism").is_some() || q.get("input").is_some() {
            return Err("E_REVISION: execution resume cannot replace frozen mechanism or input".into());
        }
        open_execution(cp)?
    } else {
        let mechanism = q.get("mechanism").ok_or("E_INPUT: executable mechanism required")?.clone();
        validate_mechanism(&mechanism)?;
        let input = q.get("input").ok_or("E_INPUT: explicit mechanism input required")?.clone();
        verify_input(&mechanism, &input)?;
        Execution { schema: EXECUTION.into(), vm: continuation::start(&mechanism["program"], &input)?,
            input_digest:digest("control.development.input", &input)?, mechanism,input,
            reached_paths:BTreeMap::new(),reached_functions:BTreeSet::new(),transitions:0,primitive_work:0,revision:0 }
    };
    let grant = q.get("grant").cloned().unwrap_or(json!({}));
    let steps = grant["steps"].as_u64().unwrap_or(512);
    let memory = grant["memoryBytes"].as_u64().unwrap_or(64 << 20);
    let work = grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
    if steps == 0 || memory == 0 || work == 0 { return Err("E_RESOURCE: positive mechanism grant required".into()); }
    let before = state.transitions;
    let work_before = state.primitive_work;
    let mut last = json!({"state":"suspended","blocker":{"kind":"renewable-step-grant"}});
    for _ in 0..steps {
        if cancel.load(Ordering::Acquire) { last["blocker"] = json!({"kind":"interrupted"}); break; }
        let reserve = engineering::resident_bytes(&engineering::encode(&state)?)?.saturating_mul(2);
        if reserve >= memory { last["blocker"] = json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}); break; }
        let consumed = state.primitive_work.saturating_sub(work_before);
        if consumed >= work { last["blocker"] = json!({"kind":"primitive-grant","requestedPrimitiveWork":work.saturating_add(1)}); break; }
        let frame = state.vm["state"]["frames"].as_array().and_then(|frames| frames.last()).cloned();
        let result = continuation::resume(&state.vm, &json!({"steps":1,"memoryBytes":memory-reserve,"primitiveWork":work-consumed}), cancel)?;
        let advanced = result["receipt"]["stepsThisGrant"].as_u64().ok_or("E_INVARIANT: mechanism VM work receipt")?;
        state.transitions = state.transitions.checked_add(advanced).ok_or("E_RESOURCE: mechanism work counter")?;
        state.primitive_work = state.primitive_work.checked_add(result["receipt"]["nativeWorkThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: primitive work counter")?;
        if advanced > 0 {
            if let Some(frame) = frame.filter(|f| f["phase"] == "enter") {
                let path = nonempty(&frame, "path")?;
                let count = state.reached_paths.entry(path.clone()).or_default();
                *count = count.checked_add(1).ok_or("E_RESOURCE: execution trace counter")?;
                if let Some(functions) = state.mechanism["program"]["functions"].as_object() {
                    for name in functions.keys() {
                        let prefix = format!("/functions/{}/body", name.replace('~',"~0").replace('/',"~1"));
                        if path == prefix { state.reached_functions.insert(name.clone()); }
                    }
                }
            }
        }
        state.vm = result["checkpoint"].clone();
        let should_stop = result["state"] != "suspended" || result["blocker"]["kind"] != "renewable-step-grant";
        last = result;
        if should_stop { break; }
    }
    state.revision = state.revision.checked_add(1).ok_or("E_RESOURCE: mechanism execution revision")?;
    let completed = last["state"] == "completed";
    let output_valid = completed && matches_type(&last["result"], state.mechanism["contract"]["outputType"].as_str().unwrap_or(""));
    let dependencies: Vec<_> = state.mechanism["dependencies"].as_array().unwrap().iter().map(|dependency| {
        let reached = dependency["functionName"].as_str().map(|name| state.reached_functions.contains(name));
        json!({"dependency":dependency,"declared":true,"reached":reached,"necessity":"unmeasured",
            "causalContribution":"unmeasured","measurement":"actual admitted WP09 function-body entry where bound"})
    }).collect();
    Ok(json!({"schema":"asterion.control.mechanism-observation/1","state":if completed && !output_valid {"contract-failed"}else{last["state"].as_str().unwrap_or("suspended")},
        "complete":completed,"computationComplete":completed,"objectiveComplete":false,
        "mechanismRevision":state.mechanism["revision"],"programDigest":state.mechanism["programDigest"],"inputDigest":state.input_digest,
        "result":last.get("result"),"outputTypeSatisfied":if completed{json!(output_valid)}else{Value::Null},
        "execution":{"reachedPaths":state.reached_paths,"reachedFunctions":state.reached_functions,"dependencies":dependencies,
            "traceScope":"successful VM source-frame entries; failed primitives and necessity are not inferred"},
        "receipt":{"nativeStepsThisGrant":state.transitions-before,"nativeStepsTotal":state.transitions,
            "primitiveWorkThisGrant":state.primitive_work-work_before,"primitiveWorkTotal":state.primitive_work,
            "primitiveWorkAccounting":"completed native primitives only; failed indivisible attempts may consume additional work",
            "traceMode":"bounded diagnostic tracing; state is reopened and sealed for each observed VM transition",
            "traceOverheadMeasured":false,
            "revision":state.revision,"resourceScope":"source-derived residency admission and actual VM transitions; no phone measurement"},
        "checkpoint":seal_execution(&state)?,"blocker":last["blocker"],"independentQualification":false,"activationAuthorized":false}))
}

pub fn execute_cancelable(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let op = q["operation"].as_str().ok_or("E_TYPE: development operation")?;
    if let Some(grant) = q.get("grant") {
        for value in grant.as_object().ok_or("E_TYPE: explicit development grant object")?.values() {
            if value.as_u64().is_none_or(|n| n == 0) {
                return Err("E_RESOURCE: developmental resource grants must be positive exact integers".into());
            }
        }
    }
    if op.starts_with("cognition.development.numerical.") { return numerical::execute(q,cancel); }
    if op.starts_with("cognition.development.architecture.") || op.starts_with("cognition.development.representation.") {
        return architecture::execute(q,cancel);
    }
    if op.starts_with("cognition.development.discover") || op.starts_with("cognition.development.reuse") {
        return discovery::execute(q,cancel);
    }
    if matches!(op,"cognition.development.compare"|"cognition.development.compare.resume"|"cognition.development.diagnose") {
        return diagnosis::execute(q,cancel);
    }
    if matches!(op,"cognition.development.interaction.compare"|"cognition.development.interaction.resume"|"cognition.development.interaction.diagnose") {
        return interaction::execute(q,cancel);
    }
    match op {
        "cognition.development.inspect" => Ok(json!({"schema":"asterion.control.development-capabilities/1",
            "programFormat":"asterion.program/1","mechanismSchema":MECHANISM,
            "wp09Revision":crate::foundation::WP09_REVISION,"candidateOnly":true,
            "continuationAuthority":"authenticated existing host task storage; content digests confer no authority",
            "independentQualification":false,"activationAuthorized":false})),
        "cognition.development.mechanism.prepare" => {
            if cancel.load(Ordering::Acquire) { return Err("E_CANCELLED: mechanism preparation".into()); }
            admit_request(q,q["grant"]["memoryBytes"].as_u64().unwrap_or(64 << 20))?;
            let mechanism = make_mechanism(q)?;
            let analysis = validate_mechanism(&mechanism)?;
            let resident = engineering::resident_bytes(&mechanism)?;
            let stored = serde_json::to_vec(&mechanism).map_err(|e|e.to_string())?.len();
            if resident.saturating_mul(4) > q["grant"]["memoryBytes"].as_u64().unwrap_or(64 << 20) {
                return Err("E_RESOURCE: mechanism preparation memory grant".into());
            }
            Ok(json!({"state":"prepared","mechanism":mechanism,"analysis":analysis,"objectiveComplete":false,
                "resources":{"serializedBytes":stored,"estimatedResidentBytes":resident,"physicalMemoryMeasured":false},
                "identityAuthenticated":false,"independentQualification":false,"activationAuthorized":false}))
        },
        "cognition.development.mechanism.execute" | "cognition.development.mechanism.resume" => {
            if numerical::package::applies(&q["mechanism"])||numerical::package::applies(&q["checkpoint"]["state"]["mechanism"]){
                numerical::package::run(q,cancel)
            }else{execute_mechanism(q,cancel)}
        },
        "cognition.development.review.prepare" => diagnosis::prepare_review(q,cancel),
        _ => Err(format!("E_UNSUPPORTED: native development operation {op}")),
    }
}
