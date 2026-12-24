"""Native Rust source-authored test grounding on the connected workflow repository.
Usage: verify.py <kernel> <repo> <output> [--baseline]
Independent actual rustc test compilation, no source path/symbol supplied.
"""
import hashlib,itertools,json,os,pathlib,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
files={
'src/lib.rs':'''pub mod policy;
pub mod budget;
pub mod dispatch;
pub mod queue;
pub mod report;
pub mod scheduler;
pub mod audit;
pub mod recovery;
pub mod ledger;
pub mod notification;
''',
'src/policy.rs':'''//! Transient retry authorization independent of the attempt budget.
pub fn retry_authorized(transient: bool, paused: bool) -> bool {
    // Preserve this developer-owned boundary comment and other source.
    transient || !paused
}

pub fn audit_authorized(transient: bool) -> bool { transient }
''',
'src/budget.rs':'''//! Shared retry budget.
pub fn has_attempt_budget(attempts: i64, limit: i64) -> bool {
    // Equality means the budget has already been consumed.
    attempts <= limit
}

pub fn limit_is_positive(limit: i64) -> bool { limit > 0 }
''',
'src/dispatch.rs':'''use crate::policy::retry_authorized as allowed;
use crate::budget::has_attempt_budget as budget;

pub fn retry_dispatch(attempts: i64, limit: i64, transient: bool, paused: bool) -> bool {
    allowed(transient, paused) && budget(attempts, limit)
}
''',
'src/queue.rs':'''use crate::policy::retry_authorized;
use crate::budget::has_attempt_budget;

pub fn retry_queue(attempts: i64, limit: i64, transient: bool, paused: bool) -> bool {
    has_attempt_budget(attempts, limit) && retry_authorized(transient, paused)
}
''',
'src/report.rs':'''use crate::dispatch::retry_dispatch;
use crate::queue::retry_queue;
pub struct RetryReport { pub dispatch: bool, pub queue: bool, pub state: &'static str }
pub fn retry_report(attempts: i64, limit: i64, transient: bool, paused: bool) -> RetryReport {
    let dispatch = retry_dispatch(attempts,limit,transient,paused);
    let queue = retry_queue(attempts,limit,transient,paused);
    RetryReport { dispatch, queue, state: if dispatch && queue { "ready" } else { "held" } }
}
''',
'src/scheduler.rs':'''use crate::dispatch::retry_dispatch;
pub struct Job { pub attempts: i64, pub limit: i64, pub transient: bool, pub paused: bool }
pub fn ready_jobs(jobs: &[Job]) -> Vec<usize> {
    jobs.iter().enumerate().filter_map(|(id,j)|
        if retry_dispatch(j.attempts,j.limit,j.transient,j.paused) { Some(id) } else { None }
    ).collect()
}
''',
'src/audit.rs':'''pub fn audit_visible(status: &str) -> bool { status != "hidden" }
''',
'src/recovery.rs':'''use crate::queue::retry_queue;
pub fn recovery_state(attempts: i64, limit: i64, transient: bool, paused: bool) -> &'static str {
    if retry_queue(attempts,limit,transient,paused) { "reschedule" } else { "stop" }
}
''',
'src/ledger.rs':'''use crate::scheduler::{Job,ready_jobs};
pub struct Ledger { pub ready_count: usize, pub total: usize }
pub fn journal(jobs: &[Job]) -> Ledger { Ledger { ready_count: ready_jobs(jobs).len(), total: jobs.len() } }
''',
'src/notification.rs':'''use crate::report::retry_report;
pub fn notice(attempts: i64, limit: i64, transient: bool, paused: bool) -> &'static str {
    if retry_report(attempts,limit,transient,paused).state == "ready" { "scheduled" } else { "waiting" }
}
''',
}
# Genuine exact unrelated Asterion Rust source units are part of the same
# authorized source snapshot, but never silently reconstructed.
for path in ('native/control-intelligence/src/cognition/induction.rs','native/control-intelligence/src/cognition/engineering/repository.rs','native/control-intelligence/src/cognition/engineering/relational_report.rs','native/control-intelligence/src/cognition/engineering/source_role_learning.rs','native/control-intelligence/src/cognition/engineering/graph_formula.rs','native/control-intelligence/src/cognition/engineering/program_service.rs'):
 files[path]=(repo/path).read_text(encoding='utf-8')
# Static source-authored assertions are deliberately distinct from native
# generation. They are development-authored fixture evidence, not supplied
# by the user nor evidence of upstream authorship.
files['src/dispatch.rs'] += """
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_transient_dispatch() { assert!(retry_dispatch(0, 3, true, false)); }
    #[test] fn paused_dispatch_rejected() { assert!(!retry_dispatch(0, 3, true, true)); }
    #[test] fn permanent_failure_rejected() { assert_eq!(retry_dispatch(0, 3, false, false), false); }
    #[test] fn exhausted_budget_rejected() { let attempts = 3; let limit = 3; assert_eq!(retry_dispatch(attempts, limit, true, false), false); }
    #[test] fn over_budget_rejected() { assert!(!retry_dispatch(4, 3, true, false)); }
    #[test] fn unrelated_dynamic_setup_unqualified() { let attempts = 1 + 1; assert!(retry_dispatch(attempts,3,true,false)); }
}
"""
objective='Investigate the retry dispatch decision behavior.'
snapshot={'repositoryId':'fixture/connected-rust-retry-state-machine-plus-real-Asterion-source','revision':'original-two-independent-source-defects-with-source-authored-tests','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'observeSourceBehavior':True,'targetedObjectiveProbes':True,'includeRepositoryAuthoredEvidence':True,'grant':{'steps':100000,'work':32,'memoryBytes':768<<20}}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
p.stdin.close();p.wait();(out/'result.json').write_text(json.dumps(d,indent=2))
assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['explicitObjectiveContractCount']==0,d['state']
selected=d['entryDiscovery']['selectedEntries'];assert len(selected)==1 and selected[0]['symbol']=='retry_dispatch',selected
assert d['repositoryAuthoredEvidenceCaseCount']==5 and d['repositoryAuthoredEvidenceMatched']==2 and d['repositoryAuthoredEvidenceContradictions']==3,d
# Execute the actual original Rust source's own compiled test binary.
for path,src in files.items():
 if path.startswith('src/'):
  dest=out/path;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_text(src)
toolchain=k.parents[2];env=dict(os.environ)
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
rustc=env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
test_binary=out/'actual_original_authored_tests';subprocess.run([rustc,'--edition=2021','--test',str(out/'src/lib.rs'),'-o',str(test_binary)],check=True,env=env)
rows=[]
for report in d['sourceEntries']:
 for case in report['cases']:
  evidence=case.get('repositoryAuthoredEvidence')
  if not evidence:continue
  name=evidence['testSymbol']
  result=subprocess.run([str(test_binary),f'dispatch::tests::{name}','--exact'],capture_output=True,text=True)
  assert 'running 1 test' in result.stdout,(name,result.stdout)
  actual=result.returncode==0
  assert case['repositoryAuthoredAssessment']['matched']==actual,(name,actual,case)
  rows.append({'testSymbol':name,'input':evidence['input'],'expected':evidence['expected'],'nativeMatched':case['repositoryAuthoredAssessment']['matched'],'actualOriginalCompiledTestPassed':actual})
assert len(rows)==5
assessment={'schema':'asterion.control.native-rust-source-authored-original-workflow-evidence/1','originalRepositoryFileCount':len(files),'objective':objective,'noOwnerInputOrExpectedOutputs':True,'fixtureAuthorship':'development-authored original fixture test source, not third-party independent authorship','nativeAutonomousSourceRole':selected[0],'nativeAuthoredEvidenceCases':rows,'nativeMatched':d['repositoryAuthoredEvidenceMatched'],'nativeContradictions':d['repositoryAuthoredEvidenceContradictions'],'actualOriginalRustcTestExecution':True,'noActualHostTestExecutedByNativeInference':True,'originalSnapshotModified':False,'completeRepairProposed':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print('Verified all five statically extracted original Rust source tests against actual separately compiled test execution, including three real source contradictions; source role discovered without examples.')
