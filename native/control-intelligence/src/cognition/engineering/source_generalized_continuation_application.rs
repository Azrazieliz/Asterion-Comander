//! An ordinary newly invented computation does not need predefined task
//! families or an already structured stage DAG to become a background,
//! interruption-resumable application. The original source compiler derives
//! its executable control stack; the host only owns durable lease/commit
//! semantics. Every source candidate and lifecycle obligation remains
//! distinct from actual runtime qualification or permission to execute.
use super::*;
use super::super::{recursive_continuation_compiler as continuity,source_backends};
type R<T>=Result<T,String>;
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source generalized continuation project".into())}else{Ok(())}}
fn row(path:&str,source:String)->Value{json!({"path":path,"sha256":hash(&source),"source":source})}
fn scope(route:&Value,graph:&Value,objective:&str)->Value{if route["actualOriginalRequirementSourceScope"].is_object(){route["actualOriginalRequirementSourceScope"].clone()}else{route_portfolio::scope(&route["result"],graph,objective)}}
fn scope_ids(scope:&Value)->BTreeSet<u64>{scope["actualOriginalScopedMechanismRequirements"].as_array().into_iter().flatten().filter(|r|r["actualExactSourceMechanismScope"]==true||r["actualSoleOriginalObjectiveScope"]==true).filter_map(|r|r["actualOriginalRequirement"].as_u64()).collect()}
fn shape(s:&Value)->bool{source_projection::matches_value_shape(s,&Value::Null).is_ok()}
fn exact_signal(r:&Value,objective:&str)->bool{
 if r["originalNegativeDirectiveSignal"]==true||r["actualRequirementAttachmentUnresolved"]==true{return false;}
 let(Some(a),Some(z),Some(word))=(r["originalSpan"][0].as_u64(),r["originalSpan"][1].as_u64(),r["originalWord"].as_str())else{return false;};
 objective.get(a as usize..z as usize).is_some_and(|s|s.to_lowercase()==word)
}
fn lifecycle(objective:&str,graph:&Value,boundary:&Value)->R<Option<Value>>{
 if boundary["body"]["originalObjectiveSha256"]!=hash(objective)||boundary["body"]["originalRequirementGraphDigest"]!=graph["digest"]||boundary["digest"]!=digest("control.whole-application-boundary-ir",&boundary["body"])?{return Err("E_INTEGRITY: actual original lifecycle boundary graph changed".into());}
 let mut background=vec![];let mut durable=vec![];let mut unresolved=vec![];let mut negative=BTreeSet::new();let mut negative_durable=false;
 for r in boundary["body"]["candidateBoundaryObligations"].as_array().into_iter().flatten(){let role=r["boundaryRole"].as_str().unwrap_or("");for s in r["exactOriginalSignals"].as_array().into_iter().flatten(){
  if s["originalNegativeDirectiveSignal"]==true{if role=="durable-state"{negative_durable=true;}if let Some(id)=s["requirement"].as_u64(){negative.insert(id);}continue;}if !exact_signal(s,objective){continue;}let word=s["originalWord"].as_str().unwrap_or("");
  match role{"background-lifecycle" if matches!(word,"asynchronous"|"async"|"background"|"worker"|"queue")=>background.push(s.clone()),
   "durable-state" if matches!(word,"persistent"|"persist"|"persistence"|"durable"|"restart"|"resume"|"recover"|"restore")=>durable.push(s.clone()),
   "background-lifecycle"|"durable-state"=>unresolved.push(s.clone()),_=>{}}
 }}
 // A background component or re-openable computation is distinct from
 // general application data persistence. Preserve the actual positive
 // original lifecycle attachment instead of assuming all stored data are
 // continuation state.
 let resume=durable.iter().any(|r|matches!(r["originalWord"].as_str(),Some("restart"|"resume"|"recover"|"restore")));
 if negative_durable||background.is_empty()&&!resume{return Ok(None);}let semantic=graph["body"]["originalRequirementNodes"].as_array().ok_or("E_SCOPE: original continuation requirement nodes")?;
 let ids=background.iter().chain(&durable).filter_map(|r|r["requirement"].as_u64()).filter(|id|!negative.contains(id)).collect::<BTreeSet<_>>();
 let mut retry=vec![];let mut retry_negated=false;for n in semantic{let predicate=n["originalPredicate"].as_str().unwrap_or("").to_lowercase();let Some(word)=n["candidatePredicateForms"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|s|matches!(*s,"retry"|"retries")).or_else(||matches!(predicate.as_str(),"retry"|"retries").then_some(predicate.as_str()))else{continue;};
  let Some(a)=n["predicateSpan"][0].as_u64().map(|x|x as usize)else{continue;};let Some(z)=n["predicateSpan"][1].as_u64().map(|x|x as usize)else{continue;};if objective.get(a..z).is_none(){continue;}if n["negativeDirectiveSignal"]==true{retry_negated=true;}else{retry.push(json!({"actualOriginalRetryPredicate":word,"actualOriginalSourceSpan":[a,z],"actualOriginalRequirement":n["sourceClauseId"]}));}}
 let policy=json!({"actualOwnerExplicitRetrySupported":!retry.is_empty()&&!retry_negated,"actualOriginalRetrySignals":retry,"actualOriginalRetryNegated":retry_negated,"actualAutomaticRetryPolicyUnresolved":!retry.is_empty(),"actualExpiredPureWorkerLeaseRestartsFromLastCommittedCursor":true,"actualOriginalUnrequestedExternalEffectsAuthorized":false});
 Ok(Some(json!({"actualOriginalLifecycleBoundaryRequirements":ids,"actualExactOriginalBackgroundSignals":background,"actualExactOriginalDurableContinuationSignals":durable,"actualOriginalOtherLifecycleSignalsRemainUnresolved":unresolved,"actualOriginalNegativeLifecycleRequirementsRetained":negative,"actualOriginalFailurePolicy":policy,"actualSelectedRuntimeArchitectureIsSourceGroundedHypothesis":true})))
}
fn requested_target(candidate:&Value)->Option<&str>{candidate["targetLanguageSelection"]["selectedLanguage"].as_str().or_else(||candidate["targetLanguage"].as_str()).or_else(||candidate["actualTargetSourceLowering"]["selectedLanguage"].as_str())}
fn identity_manifest(files:&[Value])->R<BTreeMap<String,String>>{let mut manifest=BTreeMap::new();for file in files{let path=nonempty(file,"path")?;let source=file["source"].as_str().ok_or("E_SCOPE: exact source program package")?;let pin=hash(source);if !super::super::repository::path_ok(&path)||file["sha256"]!=pin||manifest.insert(path,pin).is_some(){return Err("E_INTEGRITY: exact original source package manifest changed".into());}}Ok(manifest)}
const HOST:&str=r#"import argparse
import hashlib
import json
import math
import sqlite3
import time
import uuid
from contextlib import closing
from pathlib import Path

_ROOT = Path(__file__).resolve().parent
_PLAN_BYTES = (_ROOT / 'continuation_plan.json').read_bytes()
if hashlib.sha256(_PLAN_BYTES).hexdigest() != _EXPECTED_CONTINUATION_PLAN:
    raise ValueError('original continuation plan identity changed')
_PLAN = json.loads(_PLAN_BYTES)
_KERNEL_PATH = _ROOT / 'continuation_kernel.py'
if hashlib.sha256(_KERNEL_PATH.read_bytes()).hexdigest() != _PLAN['kernelSha256']:
    raise ValueError('original continuation kernel source changed')
from continuation_kernel import solve as _advance_kernel

def encoded(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, sort_keys=True, separators=(',', ':'))

def pin(text):
    return hashlib.sha256(text.encode('utf-8')).hexdigest()

def shape(contract, value):
    k = contract['kind']
    if k == 'any': return True
    if k == 'null': return value is None
    if k == 'string': return type(value) is str
    if k == 'boolean': return type(value) is bool
    if k in ('integer', 'unsignedInteger'):
        return type(value) is int and contract.get('minimum', 0 if k == 'unsignedInteger' else -(2**63)) <= value <= contract.get('maximum', 2**64-1 if k == 'unsignedInteger' else 2**63-1)
    if k == 'number': return type(value) is int or (type(value) is float and math.isfinite(value))
    if k == 'array':
        return type(value) is list and ('length' not in contract or len(value) == contract['length']) and all(shape(contract['items'], x) for x in value)
    if k == 'record':
        fields = contract['fields']
        required = set(fields) - set(contract.get('optionalFields', []))
        return type(value) is dict and required <= set(value) and (contract.get('additional', False) or set(value) <= set(fields)) and all(shape(fields[n], value[n]) for n in fields if n in value)
    if k == 'union': return any(shape(t, value) for t in contract['options'])
    return False

def connect(path):
    db = sqlite3.connect(path, isolation_level=None, timeout=5)
    db.row_factory = sqlite3.Row
    db.execute('PRAGMA journal_mode=WAL')
    db.execute('PRAGMA synchronous=FULL')
    db.execute('''CREATE TABLE IF NOT EXISTS continuation_jobs(
        id TEXT PRIMARY KEY, source TEXT NOT NULL, architecture TEXT NOT NULL, plan TEXT NOT NULL, input_json TEXT NOT NULL,
        input_sha TEXT NOT NULL, revision INTEGER NOT NULL CHECK(revision>=0),
        status TEXT NOT NULL, cursor_json TEXT NOT NULL, cursor_sha TEXT NOT NULL,
        transitions INTEGER NOT NULL CHECK(transitions>=0), worker TEXT,
        lease_until REAL, result_json TEXT, result_sha TEXT, failure TEXT,
        updated REAL NOT NULL)''')
    return db

def verified(db, job):
    row = db.execute('SELECT * FROM continuation_jobs WHERE id=?', (job,)).fetchone()
    if row is None: raise KeyError('unknown continuation job')
    if row['source'] != _PLAN['sourceProgramIdentity'] or row['architecture'] != _PLAN['continuationArchitectureIdentity'] or row['plan'] != _EXPECTED_CONTINUATION_PLAN or pin(row['input_json']) != row['input_sha'] or pin(row['cursor_json']) != row['cursor_sha']:
        raise ValueError('exact persisted original continuation changed')
    original = json.loads(row['input_json'])
    cursor = json.loads(row['cursor_json'])
    if not shape(_PLAN['originalInput'], original):
        raise ValueError('persisted input no longer matches original source ABI')
    if cursor is not None:
        if cursor['sourceProgramIdentity'] != row['source'] or cursor['continuationArchitectureIdentity'] != row['architecture'] or encoded(cursor['originalInput']) != row['input_json'] or cursor['totalTransitions'] != row['transitions']:
            raise ValueError('persisted cursor belongs to a different source or input')
    elif row['status'] != 'completed' and row['transitions'] != 0:
        raise ValueError('persisted unfinished continuation lost its lexical cursor')
    if row['status'] not in ('pending','paused','running','completed','cancelled','failed'):
        raise ValueError('invalid persisted continuation lifecycle phase')
    if row['status']=='running' and (not row['worker'] or row['lease_until'] is None):
        raise ValueError('persisted live worker has no exact lease owner')
    if row['status']=='completed':
        if row['result_json'] is None or pin(row['result_json'])!=row['result_sha'] or cursor is not None or not shape(_PLAN['originalOutput'],json.loads(row['result_json'])):
            raise ValueError('persisted result provenance changed')
    elif row['result_json'] is not None or row['result_sha'] is not None:
        raise ValueError('unfinished continuation cannot have an established result')
    return row, original, cursor

def submit(path, original, job=None):
    if not shape(_PLAN['originalInput'], original): raise ValueError('original computational input contract mismatch')
    text = encoded(original)
    job = job or uuid.uuid4().hex
    if not job: raise ValueError('nonempty original job identity required')
    now = time.time()
    with closing(connect(path)) as db:
        db.execute('INSERT INTO continuation_jobs(id,source,architecture,plan,input_json,input_sha,revision,status,cursor_json,cursor_sha,transitions,worker,lease_until,result_json,result_sha,failure,updated) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)',
                   (job, _PLAN['sourceProgramIdentity'], _PLAN['continuationArchitectureIdentity'], _EXPECTED_CONTINUATION_PLAN, text, pin(text), 0, 'pending', 'null', pin('null'), 0, None, None, None, None, None, now, ))
    return job

def status(path,job):
    with closing(connect(path)) as db:
        row, _, cursor = verified(db,job)
        return {'job':job, 'sourceProgramIdentity':row['source'], 'continuationArchitectureIdentity':row['architecture'], 'continuationPlanSha256':row['plan'], 'status':row['status'],
                'revision':row['revision'], 'totalTransitions':row['transitions'],
                'pendingInstructionCount':None if cursor is None else len(cursor['machine']['tasks']),
                'result':None if row['result_json'] is None else json.loads(row['result_json']),
                'failure':row['failure'], 'leaseUntil':row['lease_until']}

def claim(path, worker, lease, job=None):
    if not worker or not math.isfinite(lease) or lease <= 0: raise ValueError('positive worker lease required')
    now=time.time()
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        try:
            if job is None:
                picked=db.execute("SELECT id FROM continuation_jobs WHERE source=? AND architecture=? AND plan=? AND (status='pending' OR (status='running' AND lease_until<=?)) ORDER BY updated,id LIMIT 1", (_PLAN['sourceProgramIdentity'],_PLAN['continuationArchitectureIdentity'],_EXPECTED_CONTINUATION_PLAN,now)).fetchone()
                if picked is None: db.execute('COMMIT'); return None
                job=picked['id']
            row,original,cursor=verified(db,job)
            if row['status']!='pending' and not (row['status']=='running' and row['lease_until']<=now):
                db.execute('COMMIT'); return None
            revision=row['revision']+1
            changed=db.execute("UPDATE continuation_jobs SET revision=?,status='running',worker=?,lease_until=?,updated=? WHERE id=? AND revision=?", (revision,worker,now+lease,now,job,row['revision']))
            if changed.rowcount!=1: raise RuntimeError('original continuation claim conflict')
            db.execute('COMMIT')
            return {'job':job,'revision':revision,'worker':worker,'original':original,'cursor':cursor,'total':row['transitions']}
        except BaseException:
            if db.in_transaction: db.execute('ROLLBACK')
            raise

def commit(path, claim, outcome, error=None):
    now=time.time()
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        try:
            row, original, prior = verified(db,claim['job'])
            if row['status']!='running' or row['revision']!=claim['revision'] or row['worker']!=claim['worker'] or row['lease_until']<=now:
                db.execute('COMMIT'); return False
            if encoded(original)!=encoded(claim['original']) or encoded(prior)!=encoded(claim['cursor']) or row['transitions']!=claim['total']:
                raise ValueError('original worker claim changed before commit')
            if error is not None:
                next_status='failed'; cursor=row['cursor_json']; result=None; total=row['transitions']
            else:
                if type(outcome) is not dict or outcome.get('state') not in ('completed','suspended') or type(outcome.get('transitions')) is not int or outcome['transitions']<=0 or outcome.get('totalTransitions')!=row['transitions']+outcome['transitions']:
                    raise ValueError('invalid native continuation transition result')
                total=outcome['totalTransitions']
                if outcome['state']=='completed':
                    if outcome['cursor'] is not None or not shape(_PLAN['originalOutput'],outcome['result']):
                        raise ValueError('native completion violated original output boundary')
                    next_status='completed'; cursor='null'; result=encoded(outcome['result'])
                else:
                    next_cursor=outcome['cursor']
                    if type(next_cursor) is not dict or next_cursor['sourceProgramIdentity']!=row['source'] or next_cursor['continuationArchitectureIdentity']!=row['architecture'] or encoded(next_cursor['originalInput'])!=row['input_json'] or next_cursor['totalTransitions']!=total or not next_cursor['machine']['tasks']:
                        raise ValueError('native suspension lost exact original execution state')
                    next_status='pending'; cursor=encoded(next_cursor); result=None
            changed=db.execute('''UPDATE continuation_jobs SET revision=revision+1,status=?,cursor_json=?,cursor_sha=?,transitions=?,worker=NULL,lease_until=NULL,result_json=?,result_sha=?,failure=?,updated=? WHERE id=? AND revision=?''',
                (next_status,cursor,pin(cursor),total,result,None if result is None else pin(result),error,now,claim['job'],claim['revision']))
            if changed.rowcount!=1: raise RuntimeError('original continuation compare-and-swap conflict')
            db.execute('COMMIT'); return True
        except BaseException:
            if db.in_transaction: db.execute('ROLLBACK')
            raise

def work_once(path, worker, quantum, lease, job=None):
    if type(quantum) is not int or quantum<=0: raise ValueError('positive original continuation quantum required')
    owned=claim(path,worker,lease,job)
    if owned is None: return None
    try:
        outcome=_advance_kernel({'originalInput':owned['original'],'cursor':owned['cursor'],'stepBudget':quantum})
    except Exception as failure:
        committed=commit(path,owned,None,error=type(failure).__name__+': '+str(failure))
        result=status(path,owned['job']); result['workerCommitAccepted']=committed; return result
    # Invalid or contradictory native source results leave the prior exact
    # cursor committed, rather than fabricating a newly completed outcome.
    try:
        committed=commit(path,owned,outcome)
    except (ValueError,TypeError,KeyError) as failure:
        committed=commit(path,owned,None,error=type(failure).__name__+': '+str(failure))
    result=status(path,owned['job']); result['workerCommitAccepted']=committed; return result

def control(path,job,operation):
    allowed={'pause':('pending','running'), 'resume':('paused',), 'cancel':('pending','running','paused','failed')}
    if _PLAN['actualOriginalFailurePolicy']['actualOwnerExplicitRetrySupported']:
        allowed['retry']=('failed',)
    if operation not in allowed: raise ValueError('unadmitted original lifecycle control')
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        try:
            row,_,_=verified(db,job)
            if row['status'] not in allowed[operation]:
                db.execute('COMMIT'); return status(path,job)
            next_status='paused' if operation=='pause' else 'cancelled' if operation=='cancel' else 'pending'
            changed=db.execute('UPDATE continuation_jobs SET revision=revision+1,status=?,worker=NULL,lease_until=NULL,failure=?,updated=? WHERE id=? AND revision=?', (next_status,None if operation=='retry' else row['failure'],time.time(),job,row['revision']))
            if changed.rowcount!=1: raise RuntimeError('original continuation control conflict')
            db.execute('COMMIT')
        except BaseException:
            if db.in_transaction: db.execute('ROLLBACK')
            raise
    return status(path,job)

def main():
    parser=argparse.ArgumentParser(description='Source-derived original native continuation worker')
    parser.add_argument('--db',required=True)
    sub=parser.add_subparsers(dest='operation',required=True)
    s=sub.add_parser('submit'); s.add_argument('--input',required=True); s.add_argument('--job')
    for operation in ('status','pause','resume','cancel')+ (('retry',) if _PLAN['actualOriginalFailurePolicy']['actualOwnerExplicitRetrySupported'] else ()):
        p=sub.add_parser(operation); p.add_argument('--job',required=True)
    w=sub.add_parser('work'); w.add_argument('--job'); w.add_argument('--quantum',type=int,required=True); w.add_argument('--lease-seconds',type=float,required=True); w.add_argument('--worker',default=None); w.add_argument('--until-idle',action='store_true')
    a=parser.parse_args()
    if a.operation=='submit': outcome={'job':submit(a.db,json.loads(a.input),a.job)}
    elif a.operation=='status': outcome=status(a.db,a.job)
    elif a.operation=='work':
        owner=a.worker or uuid.uuid4().hex
        outcome=work_once(a.db,owner,a.quantum,a.lease_seconds,a.job)
        while a.until_idle and outcome is not None and outcome.get('workerCommitAccepted') is True and (a.job is None or outcome['status']=='pending'):
            print(encoded(outcome),flush=True)
            outcome=work_once(a.db,owner,a.quantum,a.lease_seconds,a.job)
    else: outcome=control(a.db,a.job,a.operation)
    print(encoded(outcome),flush=True)

if __name__=='__main__': main()
"#;
fn continuation_files(program:&Value,input:&Value,output:&Value,architecture:&Value,original_policy:&Value,b:&mut Budget,c:&AtomicBool)->R<(Value,Value,Vec<Value>)>{
 stop(c)?;analysis::pure_closed(program)?;
 // Real source compiler allocation derives from the admitted native work
 // and memory grant. Large source graphs require renewable resources, not
 // a permanent domain-dependent instruction ceiling.
 let limit=usize::try_from(b.remaining_steps().min(b.memory_limit()/4096)).map_err(|_|"E_RESOURCE: native continuation source instruction allocation")?;
 let(machine,mut plan)=continuity::compile_resumable(program,limit,c)?;
 let instructions=plan["actualNativeInstructionCount"].as_u64().ok_or("E_INTEGRITY: actual generated continuation instruction extent")?;
 b.spend(instructions.max(1),instructions.max(1))?;b.memory(&json!({"actualNativeResumableProgram":machine,"actualOriginalDerivedContinuationArchitecture":plan}))?;
 let output_source=source_backends::emit(&json!({"program":machine,"language":"python"}))?;
 if output_source["pythonInputAbi"]!="exact complete native input value"{return Err("E_SCOPE: original continuation kernel input ABI unresolved".into());}
 let source=nonempty(&output_source["generatedFiles"][0],"source")?;
 let computational_source=nonempty(&plan,"actualOriginalSourceProgramIdentity")?;let native_pin=digest("control.target-source-program",&machine)?;
 let manifest=json!({"schema":"asterion.control.generated-source-resumable-computation/1","sourceProgramIdentity":computational_source,"continuationArchitectureIdentity":plan["actualExactContinuationArchitectureIdentity"],"kernelProgramIdentity":native_pin,"kernelSha256":hash(&source),"originalInput":input,"originalOutput":output,"actualOriginalFailurePolicy":original_policy,"actualOriginalLifecycleRequirements":architecture,"actualNativeInstructionCount":instructions,"actualSourceAtomicEvaluationBoundaries":plan["actualOriginalSourceAtomicEvaluationBoundaries"],"actualHostManagedCursorRequired":true,"actualOriginalComputationCannotAuthorizeAmbientEffects":true,"productionActivationAuthorized":false,"externalEffectsAuthorized":false});
 let text=manifest.to_string();let worker=format!("_EXPECTED_CONTINUATION_PLAN = {:?}\n{HOST}",hash(&text));
 let files=vec![row("continuation_kernel.py",source),row("continuation_plan.json",text),row("continuation_worker.py",worker)];
 plan["actualOriginalHostContinuationManifest"]=manifest.clone();plan["actualNativeGeneratedHostUsesDurableLeaseAndAtomicRevisionCAS"]=json!(true);plan["actualNativeGeneratedWorkerComputesOutsidePersistenceTransaction"]=json!(true);plan["actualNativeGeneratedOwnerPauseAndCancellationRetainLastCommittedSourceCursor"]=json!(true);plan["actualHostRuntimeCompiledOrExecuted"]=json!(false);plan["actualOriginalExternalEffectsAuthorizedDuringConstruction"]=json!(false);
 Ok((machine,plan,files))
}
pub(super) fn propose(q:&Value,objective:&str,root:&str,graph:&Value,boundary:&Value,routes:&[Value],b:&mut Budget,c:&AtomicBool)->R<(Vec<Value>,Value)>{
 if q["reviewedEffectProtocolContract"].is_object()||q["reviewedServiceContractDocument"].is_object(){return Ok((vec![],Value::Null));}
 if graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Err("E_INTEGRITY: exact original continuation objective graph".into());}
 let Some(lifecycle)=lifecycle(objective,graph,boundary)?else{return Ok((vec![],Value::Null));};
 let policy=&lifecycle["actualOriginalFailurePolicy"];let original_nodes=graph["body"]["originalRequirementNodes"].as_array().ok_or("E_SCOPE: original continuation requirement nodes")?;
 let actual_lifecycle=lifecycle["actualOriginalLifecycleBoundaryRequirements"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let unimplemented=lifecycle["actualOriginalOtherLifecycleSignalsRemainUnresolved"].as_array().into_iter().flatten().chain(policy["actualOriginalRetrySignals"].as_array().into_iter().flatten()).filter_map(|r|r.get("requirement").or_else(||r.get("actualOriginalRequirement")).and_then(Value::as_u64)).collect::<BTreeSet<_>>();
 let mut candidates=vec![];let mut pending=vec![];let mut seen=BTreeSet::new();
 for route in routes{stop(c)?;let Some(candidate)=route.get("result")else{continue;};if route_portfolio::failure(candidate)||candidate["originalObjective"]!=objective||candidate["productionActivationAuthorized"]==true||candidate["externalEffectsAuthorized"]!=false||candidate["publicationAuthorized"]!=false||candidate["candidateSnapshot"].is_object()||candidate["actualOriginalAsyncComponentPlan"].is_object()||candidate["actualOriginalSharedStateApplicationArchitecture"].is_object()||candidate["actualGeneratedResumableNativeKernel"].is_object(){continue;}
  let Some(p)=candidate.get("program").or_else(||candidate.get("nativeFeatureProgram")).filter(|p|p["schema"]=="asterion.program/1"&&p["numericPolicy"]=="strict-reference-v1")else{continue;};
  let(Some(input),Some(output))=(candidate.get("derivedPublicInputInterface").or_else(||candidate.get("publicInput")).filter(|s|shape(s)),candidate.get("derivedPublicOutputInterface").or_else(||candidate.get("publicOutput")).filter(|s|shape(s)))else{continue;};
  let candidate_scope=scope(route,graph,objective);let original_scope=scope_ids(&candidate_scope);if original_scope.is_empty()||original_scope.iter().all(|id|actual_lifecycle.contains(id)){continue;}if analysis::pure_closed(p).is_err(){continue;}
  let Some(existing)=candidate["generatedFiles"].as_array().filter(|v|!v.is_empty())else{continue;};let manifest=identity_manifest(existing)?;
  if ["continuation_kernel.py","continuation_worker.py","continuation_plan.json"].iter().any(|name|manifest.contains_key(*name)){continue;}
  let pin=digest("control.original-generalized-continuation-computation",&json!({"program":p,"originalInput":input,"originalOutput":output,"sourceManifest":manifest,"originalScope":original_scope}))?;if !seen.insert(pin.clone()){continue;}
  // Existing application language and package remain authoritative. Do not
  // substitute a Python worker for an explicitly different target platform.
  let target=requested_target(candidate).or_else(||if existing.iter().any(|f|f["path"].as_str().is_some_and(|s|s.ends_with(".py")))&&!existing.iter().any(|f|f["path"].as_str().is_some_and(|s|s.ends_with(".java")||s.ends_with(".kt")||s.ends_with(".rs")||s.ends_with(".ts")||s.ends_with(".js"))){Some("python")}else{None});
  if target!=Some("python"){
   pending.push(json!({"actualOriginalSourceCandidate":pin,"actualOriginalTargetLanguage":target,"actualOriginalComputationalContinuationDerivationAvailable":true,"actualRequiredHostTargetLifecycleLoweringUnresolved":true}));continue;
  }
  let (machine,plan,added)=match continuation_files(p,input,output,&lifecycle,policy,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{pending.push(json!({"actualOriginalComputationSourceCandidate":pin,"actualOriginalContinuationSourceConstructionUnresolved":e}));continue;}};
  let mut files=existing.clone();files.extend(added);if let Some(readme)=files.iter_mut().find(|f|f["path"]=="README.md"){let mut source=readme["source"].as_str().ok_or("E_SCOPE: original application README")?.to_owned();source.push_str("\n\n## Resumable native computational work\nThe original application computation is unchanged. The source-derived continuation worker can persist and resume its actual lexical execution. Run the generated continuation_worker.py with --db PATH and the explicit submit, status, work, pause, resume, or cancel command. The work command requires a positive --quantum and --lease-seconds; --until-idle explicitly runs renewable work. No work starts on import. Atomic source evaluation boundaries may require a larger execution grant.\n");readme["source"]=json!(source);readme["sha256"]=json!(hash(&source));}
  let source_manifest=identity_manifest(&files)?;
  let integrated_lifecycle=actual_lifecycle.difference(&unimplemented).copied().collect::<BTreeSet<_>>();let proposed: BTreeSet<u64>=original_scope.union(&integrated_lifecycle).filter(|id|!unimplemented.contains(id)).copied().collect();
  let unresolved=original_nodes.iter().filter(|r|r["sourceClauseId"].as_u64().is_none_or(|id|!proposed.contains(&id))).map(|r|json!({"actualOriginalRequirement":r["sourceClauseId"],"exactOriginalPredicate":r["originalPredicate"],"actualOriginalRequirementScopeUnresolved":true})).collect::<Vec<_>>();
  let frozen=digest("control.original-generalized-source-continuation-project",&json!({"originalComputeProgram":p,"sourceManifest":source_manifest,"actualNativeContinuationProgram":machine,"originalRequirementGraph":graph["digest"],"originalScope":proposed}))?;
  let result=json!({"schema":"asterion.control.original-generalized-source-continuation-project/1","state":"native-original-generalized-resumable-computation-source-candidate-unverified","originalObjective":objective,"sourceRoot":root,"originalRequirementGraphDigest":graph["digest"],"originalObligationContract":candidate["originalObligationContract"],"targetLanguage":"python","targetLanguageSelection":{"selectedLanguage":"python","actualOriginalApplicationLanguagePreserved":true,"actualCompilationEstablished":false},"program":p,"frozenProgramDigest":digest("control.target-source-program",p)?,"derivedPublicInputInterface":input,"derivedPublicOutputInterface":output,"actualGeneratedResumableNativeKernel":machine,"actualOriginalGeneralizedContinuationArchitecture":plan,"actualOriginalLifecycleSourceMechanism":{"nativeStaticComponentEntry":"continuation_worker.py","actualMechanism":{"actualOriginalNativeSourceProgramDigest":digest("control.target-source-program",p)?,"actualOriginalLifecycleBoundaryEvidence":lifecycle},"originalRequirementIds":integrated_lifecycle},"actualOriginalComputationalSourceMechanism":{"nativeStaticComponentEntry":"original_application","actualMechanism":{"actualSourceRoute":route["route"],"actualOriginalComputationalCandidateDigest":pin,"actualOriginalSourceManifest":manifest},"originalRequirementIds":original_scope},"actualOriginalUnresolvedRequirementsPreserved":unresolved,"generatedFiles":files,"frozenCandidateDigest":frozen,"actualOriginalGeneratedApplicationComputationPreserved":true,"actualOriginalNativeProgramContinuationDerivedFromItsControlFlow":true,"actualOriginalUnreviewedExternalEffectInvoked":false,"actualOriginalHostRuntimeExecuted":false,"actualIndependentOriginalMeaningEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
  if b.memory(&json!({"earlier":candidates,"next":result})).is_err(){pending.push(json!({"actualOriginalComputationSourceCandidate":pin,"actualOriginalContinuationCandidateRetentionMemoryRenewalRequired":true}));break;}candidates.push(result);
 }
 Ok((candidates,json!({"actualOriginalGeneralizedContinuationRequirementArchitecture":lifecycle,"actualOriginalUnresolvedContinuationSourceAlternatives":pending,"actualRuntimeOrIndependentEvaluationPerformed":false,"actualExternalEffectAuthorityGranted":false})))
}
