"""Native Rust autonomous two-source coordinated state-machine repair.
Usage: verify.py <kernel> <repo> <output> [--baseline]
Independent actual rustc host compilation, no source path/symbol supplied.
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
requirements=[]
for role in ('retry dispatch decision','retry queue decision'):
 requirements.extend([f'When transient is true and paused is false and attempts is less than limit, the {role} must return true.',f'When transient is false, the {role} must return false.',f'When paused is true, the {role} must return false.',f'When attempts is equal to limit, the {role} must return false.',f'When attempts is greater than limit, the {role} must return false.'])
objective=' '.join(requirements)
snapshot={'repositoryId':'fixture/connected-rust-retry-state-machine-plus-real-Asterion-source','revision':'original-two-independent-source-defects','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'grant':{'steps':32768,'work':32,'memoryBytes':768<<20}}
baseline_mode='--baseline' in sys.argv[4:];explicit_mode='--explicit-entries' in sys.argv[4:]
if explicit_mode:
 q['entries']=[{'language':'rust','path':'src/dispatch.rs','symbol':'retry_dispatch'},{'language':'rust','path':'src/queue.rs','symbol':'retry_queue'}]
 q['probeObjective']=objective.replace('the retry dispatch decision','retry_dispatch').replace('the retry queue decision','retry_queue')
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(60 if baseline_mode else 500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:
  child=d['checkpoint']['state'].get('child') or {};stage=child.get('state') or {};print('step',i,d.get('progress'),d.get('blocker'),'child',stage.get('phase'),stage.get('at'),stage.get('rejected'),flush=True)
p.stdin.close();p.wait();(out/'result.json').write_text(json.dumps(d,indent=2))
if baseline_mode:
 (out/'baseline-assessment.json').write_text(json.dumps({'nativeState':d.get('state'),'complete':d.get('complete'),'progress':d.get('progress'),'checkpointTransitions':i+1,'candidate':d.get('candidate'),'baselineQualification':'bounded before native Rust source discovery'},indent=2));print('Previous native discovery baseline:',d.get('state'),flush=True);sys.exit(0)
assert d['state']=='objective-derived-isolated-repair-proposed',d['state']
if not explicit_mode:assert not d['ownerSuppliedEntryPoints']
selected={r['symbol'] for r in (q['entries'] if explicit_mode else d['entryDiscovery']['selectedEntries'])};assert selected=={'retry_dispatch','retry_queue'},selected
candidate=d['candidate'];assert candidate['sourceClosureDerivedCandidate']==True and candidate['interproceduralExactHelperEdit']==True and not candidate['callerSourceReconstructionUsed']
source_edits={r['path']:r['replacementSource'] for r in candidate['sourceEdits']};assert set(source_edits)=={'src/policy.rs','src/budget.rs'},source_edits
assert source_edits['src/policy.rs']==files['src/policy.rs'].replace('transient || !paused','transient && !paused')
assert source_edits['src/budget.rs']==files['src/budget.rs'].replace('attempts <= limit','attempts < limit')
assert len(candidate['sourceTokenWitnessSet']['sourceTokenEdits'])==2 and candidate['sourceTokenWitnessSet']['entireOriginalRustRepositoryClosureRelinked']==True
assert candidate['actualCallerRelinkExactProgramDigest']==True and d['detail']['explicitOrPreservationFailures']==0 and d['detail']['unresolvedDownstreamBehaviorChanges']==0
# Compile and execute original and revised actual Rust package modules using
# rustc. Independent host checks exercise complex dependent workflows and
# original unselected modules, never execute a native source interpreter.
host='''#[path="src/policy.rs"] mod policy;
#[path="src/budget.rs"] mod budget;
#[path="src/dispatch.rs"] mod dispatch;
#[path="src/queue.rs"] mod queue;
#[path="src/report.rs"] mod report;
#[path="src/scheduler.rs"] mod scheduler;
#[path="src/audit.rs"] mod audit;
#[path="src/recovery.rs"] mod recovery;
#[path="src/ledger.rs"] mod ledger;
#[path="src/notification.rs"] mod notification;
fn main(){
 for attempts in [i64::MIN,-1,0,2,i64::MAX]{
  for limit in [i64::MIN,0,1,2,i64::MAX]{
   for transient in [false,true]{
    for paused in [false,true]{
     let a=dispatch::retry_dispatch(attempts,limit,transient,paused);
     let b=queue::retry_queue(attempts,limit,transient,paused);
     let r=report::retry_report(attempts,limit,transient,paused);
     let jobs=[scheduler::Job{attempts,limit,transient,paused}];
     let selected=scheduler::ready_jobs(&jobs);
     let ledger=ledger::journal(&jobs);
     println!("{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}",attempts,limit,transient,paused,a,b,r.dispatch,r.queue,r.state,selected.len(),ledger.ready_count,ledger.total,recovery::recovery_state(attempts,limit,transient,paused),notification::notice(attempts,limit,transient,paused),audit::audit_visible("active"));
    }
   }
  }
 }
}
'''
toolchain=k.parents[2];env=dict(os.environ)
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
rustc=env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
observations={}
for mode in ('baseline','repaired'):
 root=out/mode;root.mkdir(exist_ok=True)
 for path,source in files.items():
  file=root/path;file.parent.mkdir(parents=True,exist_ok=True);file.write_text(source_edits.get(path,source) if mode=='repaired' else source,encoding='utf-8')
 (root/'host.rs').write_text(host,encoding='utf-8');subprocess.run([rustc,'--edition=2021','host.rs','-o','host'],cwd=root,env=env,check=True)
 actual=subprocess.check_output([str(root/'host')],cwd=root,text=True);(root/'execution.txt').write_text(actual);rows=[]
 for line in actual.splitlines():
  a,l,t,p,*body=line.split(';');attempts=int(a);limit=int(l);transient=t=='true';paused=p=='true'
  yes=((transient and not paused) and attempts<limit) if mode=='repaired' else ((transient or not paused) and attempts<=limit)
  flag=str(yes).lower();count=str(int(yes));expected=[flag,flag,flag,flag,'ready' if yes else 'held',count,count,'1','reschedule' if yes else 'stop','scheduled' if yes else 'waiting','true'];assert body==expected,(line,expected)
  rows.append(line)
 observations[mode]=rows
assert len(observations['repaired'])==100 and any(a!=b for a,b in zip(observations['baseline'],observations['repaired']))
report={'schema':'asterion.control.rust-native-multi-source-autonomous-repair/1','originalObjective':objective,'originalFileCount':len(files),'sourceSha256':{k:hashlib.sha256(v.encode()).hexdigest() for k,v in files.items()},'nativeDiscoveredPublicFunctions':sorted(selected),'nativeTwoSourceCandidate':candidate,'nativeSelectedEdits':d['selectedEdits'],'nativeCandidateRejections':len(d.get('candidateRejections') or []),'nativeProspectiveCaseCount':len(d['detail']['prospectiveCases']),'nativeContinuationTransitions':i+1,'independentActualRustcHostCaseCount':100,'actualIndependentOriginalAndRepairedCompiledWorkflows':observations,'ownerSuppliedEntryPoints':explicit_mode,'scope':'Autonomous coordinated Rust source-token repair across two imported policy modules, actual compiled dependent state-machine workflow evidence. Not general unrestricted Rust or complete owner project development qualification.'}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print('Verified native coordinated two-source Rust repair across',len(files),'original source files plus 100 independent compiled host state-machine cases.')
