"""Independent actual Node v24 TypeScript source workflow and candidate repair.
Native receives original files and natural objectives; no entry or evaluation
examples from the independent host driver. Node's own TypeScript strip parser
produces executed JS source, not a bespoke interpreter; independent type
checker qualification is not claimed (tsc is not assumed installed).
Usage: verify.py <kernel> <repo> <output> [--diagnose-only]
"""
import hashlib,itertools,json,pathlib,subprocess,sys,shutil
kernel=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
node=shutil.which('node');assert node
files={
 'src/model.ts':'''export interface Transfer { id: string; active: boolean; region: string; requested: number; capacity: number; verified: boolean; compromised: boolean; }
export interface ReadinessReport { accepted: string[]; healthy: boolean; blocked: boolean; count: number; }
export interface Job { id: string; attempts: number; limit: number; transient: boolean; paused: boolean; }
export interface RetryReport { dispatch: boolean; queue: boolean; status: string; }
''',
 'src/eligibility.ts':'''import type { Transfer } from './model.ts';
export function eligible(transfer: Transfer, region: string): boolean { return transfer.region === region && transfer.requested <= transfer.capacity && transfer.active; }
''',
 'src/integrity.ts':'''import type { Transfer } from './model.ts';
export function integrity(transfer: Transfer): boolean { return transfer.verified && !transfer.compromised; }
''',
 'src/reports.ts':'''import type { Transfer, ReadinessReport } from './model.ts';
import { eligible as acceptedByRegion } from './eligibility.ts';
import { integrity } from './integrity.ts';
export function transferReadinessReport(transfers: readonly Transfer[], region: string): ReadinessReport {
    const active = transfers.filter(t => t.active);
    const accepted = active.filter(t => acceptedByRegion(t, region));
    const acceptedIds = accepted.map(t => t.id);
    const healthy = accepted.every(t => integrity(t));
    const blocked = active.some(t => !integrity(t));
    return { accepted: acceptedIds, healthy, blocked, count: accepted.length };
}
''',
 'src/retry_policy.ts':'''export function retryAuthorized(transient: boolean, paused: boolean): boolean {
    // Distinct developer policy from capacity.
    return transient || !paused;
}
''',
 'src/retry_budget.ts':'''export function hasAttemptBudget(attempts: number, limit: number): boolean {
    // Equality is exhausted; retained bug must be repaired from the objective.
    return attempts <= limit;
}
''',
 'src/dispatch.ts':'''import { retryAuthorized as allowed } from './retry_policy.ts';
import { hasAttemptBudget as available } from './retry_budget.ts';
export function retryDispatch(attempts: number, limit: number, transient: boolean, paused: boolean): boolean { return allowed(transient, paused) && available(attempts, limit); }
''',
 'src/queue.ts':'''import { retryAuthorized } from './retry_policy.ts';
import { hasAttemptBudget } from './retry_budget.ts';
export function retryQueue(attempts: number, limit: number, transient: boolean, paused: boolean): boolean { return hasAttemptBudget(attempts, limit) && retryAuthorized(transient, paused); }
''',
 'src/summary.ts':'''import type { RetryReport } from './model.ts';
import { retryDispatch } from './dispatch.ts';
import { retryQueue } from './queue.ts';
export function retryReport(attempts: number, limit: number, transient: boolean, paused: boolean): RetryReport {
  const dispatch = retryDispatch(attempts, limit, transient, paused);
  const queue = retryQueue(attempts, limit, transient, paused);
  return { dispatch, queue, status: dispatch && queue ? "ready" : "held" };
}
''',
 'src/scheduler.ts':'''import type { Job } from './model.ts';
import { retryDispatch } from './dispatch.ts';
export function readyJobs(jobs: Job[]): string[] { return jobs.filter(j => retryDispatch(j.attempts,j.limit,j.transient,j.paused)).map(j => j.id); }
''',
 'src/recovery.ts':'''import { retryQueue } from './queue.ts';
export function recoveryState(attempts: number, limit: number, transient: boolean, paused: boolean): string { if (retryQueue(attempts,limit,transient,paused)) { return 'reschedule'; } return 'stop'; }
''',
 'src/audit.ts':'''export function auditVisible(status: string): boolean { return status !== "hidden"; }
''',
 'src/ledger.ts':'''import type { Job } from './model.ts';
import { readyJobs } from './scheduler.ts';
export interface Ledger { ready: number; total: number; }
export function journal(jobs: Job[]): Ledger { return { ready: readyJobs(jobs).length, total: jobs.length }; }
''',
 'src/notification.ts':'''import { retryReport } from './summary.ts';
export function notice(attempts: number, limit: number, transient: boolean, paused: boolean): string { return retryReport(attempts,limit,transient,paused).status === "ready" ? "scheduled" : "waiting"; }
''',
 'src/limits.ts':'''export function withinFloor(size: number, floor: number): boolean { return size >= floor; }
''',
 'src/access.ts':'''export function restricted(active: boolean, disabled: boolean): boolean { return active && !disabled; }
''',
}
for path in ('native/control-intelligence/src/cognition/engineering/repository.rs','native/control-intelligence/src/cognition/engineering/source_role_learning.rs'):
 files[path]=(repo/path).read_text(encoding='utf-8')
snapshot={'repositoryId':'fixture/connected-typed-transfer-and-retry-workflow','revision':'exact-original-typescript-source','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
proc=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res.get('error');return res['result']
def run(q,label):
 for i in range(500):
  d=invoke(q)
  if d.get('complete'):break
  q['checkpoint']=d['checkpoint']
  if i%10==0:print(label,i,d.get('progress'),d.get('blocker'),flush=True)
 (out/(label+'.json')).write_text(json.dumps(d,indent=2));assert d.get('complete'),d.get('state');return d,i+1
grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':768<<20}
# Actual original TS compile output generated by the host Node parser; execute
# transformed source in a separate directory and preserve exact import paths.
def host_bundle(name,source):
 source_dir=out/name/'original';compiled=out/name/'compiled';source_dir.mkdir(parents=True,exist_ok=True);compiled.mkdir(parents=True,exist_ok=True)
 for path,text in source.items():
  if path.endswith('.ts'):
   target=source_dir/path;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(text,encoding='utf-8')
 compiler=out/'strip-types.mjs';compiler.write_text('''import fs from 'node:fs'; import path from 'node:path'; import { stripTypeScriptTypes } from 'node:module';
function compile(dir, dest){fs.mkdirSync(dest,{recursive:true});for(const ent of fs.readdirSync(dir,{withFileTypes:true})){const p=path.join(dir,ent.name), q=path.join(dest,ent.name);if(ent.isDirectory())compile(p,q);else if(ent.name.endsWith('.ts')) fs.writeFileSync(q,stripTypeScriptTypes(fs.readFileSync(p,'utf8'),{mode:'strip'}));}}
compile(process.argv[2],process.argv[3]);''')
 subprocess.run([node,str(compiler),str(source_dir),str(compiled)],check=True,capture_output=True,text=True)
 driver=compiled/'driver.mjs';driver.write_text('''import fs from 'node:fs'; import {transferReadinessReport} from './src/reports.ts'; import {retryDispatch} from './src/dispatch.ts'; import {retryQueue} from './src/queue.ts'; import {retryReport} from './src/summary.ts'; import {readyJobs} from './src/scheduler.ts'; import {recoveryState} from './src/recovery.ts'; import {journal} from './src/ledger.ts'; import {notice} from './src/notification.ts';
const vals=JSON.parse(fs.readFileSync(0,'utf-8'));const result=vals.map(x=>{if(x.mode==='report')return transferReadinessReport(x.transfers,x.region);if(x.mode==='retry'){const args=[x.attempts,x.limit,x.transient,x.paused];return {dispatch:retryDispatch(...args),queue:retryQueue(...args),report:retryReport(...args),recovery:recoveryState(...args),notice:notice(...args)};}if(x.mode==='jobs')return {ids:readyJobs(x.jobs),ledger:journal(x.jobs)};throw Error('invalid independent test input')});console.log(JSON.stringify(result));''')
 return driver,compiled
original_host,original_compiled=host_bundle('baseline',files)
def host(driver,rows):return json.loads(subprocess.check_output([node,str(driver)],input=json.dumps(rows,ensure_ascii=False),text=True))
# Distinct source-only natural behavioral observation, no known source path,
# function name descriptor, owner input, expected output or test file.
q={'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate the transfer readiness report behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'sourceDerivedStructuralProbes':True,'targetedObjectiveProbes':True,'grant':grant}
diagnosis,dsteps=run(q,'native-diagnosis');assert diagnosis['state']=='source-probes-observed' and not diagnosis['ownerSuppliedEntryPoints'],diagnosis.get('state')
selected=diagnosis['entryDiscovery']['selectedEntries'];assert len(selected)==1 and selected[0]['symbol']=='transferReadinessReport',selected
report=diagnosis['sourceEntries'][0];rows=[{'mode':'report',**case['input']} for case in report['cases']];actual=host(original_host,rows)
for case,expected in zip(report['cases'],actual):assert case['state']=='observed-completion' and case['output']==expected,(case,expected)
# Independent larger workflows including mixed eligible/ineligible rows, empty
# collections, Unicode IDs, cross-region cases, exact numeric fractions and
# booleans. Actual native repository public call via typed input gate.
def transfer(id,active=True,region='europe',requested=2.5,capacity=3.0,verified=True,compromised=False):return dict(id=id,active=active,region=region,requested=requested,capacity=capacity,verified=verified,compromised=compromised)
independent=[{'mode':'report','transfers':[],'region':'europe'},{'mode':'report','transfers':[transfer('α'),transfer('😀',region='asia'),transfer('held',compromised=True)],'region':'europe'},{'mode':'report','transfers':[transfer('a',requested=2.5,capacity=2.5),transfer('b',requested=2.500001,capacity=2.5),transfer('c',False,compromised=True)],'region':'europe'},{'mode':'report','transfers':[transfer(f'asset-{i}',region='asia' if i%3==0 else 'europe',active=i%5!=0,requested=(i%7)*0.25,capacity=1.5,verified=i%4!=0,compromised=i%13==0) for i in range(75)],'region':'europe'}]
ind_expected=host(original_host,independent);entry={'language':'typescript','path':'src/reports.ts','symbol':'transferReadinessReport'}
linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':grant});assert len(linked['sourceClosure'])==4 and not linked['ambientModuleCodeExecuted'],linked['sourceClosure']
for i,(row,expected)in enumerate(zip(independent,ind_expected)):
 request={'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':entry,'input':{k:v for k,v in row.items() if k!='mode'},'grant':grant}
 result,_=run(request,'direct-workflow-'+str(i));assert result['state']=='repository-computed' and result['result']==expected,(expected,result)
summary={'schema':'asterion.control.native-typescript-repository-actual/1','originalSourceCount':len(files),'nativeNoOwnerEntryInputsOrOutputs':True,'originalTypedSourceClosure':linked['sourceClosure'],'nativeSourceGeneratedActualHostCases':len(rows),'independentLargerActualHostWorkflows':len(independent),'nativeDiscoveryTransitions':dsteps,'actualNodeVersion':subprocess.check_output([node,'--version'],text=True).strip(),'actualTypeScriptHostParserTranspiledSource':True,'actualHostTypeCheckerExecuted':False,'actualOriginalHostCodeExecuted':True,'originalRepositoryUnchanged':True,'publicationAuthorized':False}
if '--diagnose-only' not in sys.argv:
 req=[]
 for role in ('retry dispatch decision','retry queue decision'):
  req.extend([f'When transient is true and paused is false and attempts is less than limit, the {role} must return true.',f'When transient is false, the {role} must return false.',f'When paused is true, the {role} must return false.',f'When attempts is equal to limit, the {role} must return false.',f'When attempts is greater than limit, the {role} must return false.'])
 repaired,rsteps=run({'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':' '.join(req),'grant':grant},'native-repair');assert repaired['state']=='objective-derived-isolated-repair-proposed' and not repaired['ownerSuppliedEntryPoints'],repaired.get('state')
 assert {x['symbol'] for x in repaired['entryDiscovery']['selectedEntries']}=={'retryDispatch','retryQueue'},repaired['entryDiscovery']['selectedEntries']
 candidate=repaired['candidate'];edits={x['path']:x['replacementSource'] for x in candidate['sourceEdits']};assert set(edits)=={'src/retry_policy.ts','src/retry_budget.ts'},edits
 assert edits['src/retry_policy.ts']==files['src/retry_policy.ts'].replace('transient || !paused','transient && !paused') and edits['src/retry_budget.ts']==files['src/retry_budget.ts'].replace('attempts <= limit','attempts < limit')
 assert candidate['sourceTokenWitnessSet']['entireOriginalTypeScriptRepositoryClosureRelinked'] and candidate['actualCallerRelinkExactProgramDigest'] and repaired['detail']['explicitOrPreservationFailures']==0 and repaired['detail']['unresolvedDownstreamBehaviorChanges']==0
 fixed_driver,_=host_bundle('candidate',{**files,**edits})
 retries=[{'mode':'retry','attempts':a,'limit':l,'transient':t,'paused':p} for a,l,t,p in itertools.product([-1.25,0,1.5,2.5,3.0],[0,2.5,3],(False,True),(False,True))]
 job_rows=[{'mode':'jobs','jobs':[{'id':f'job-{i}',**{k:v for k,v in r.items() if k!='mode'}} for i,r in enumerate(retries[j:j+15])]} for j in range(0,len(retries),15)]
 baseline=host(original_host,retries+job_rows);fixed=host(fixed_driver,retries+job_rows);assert baseline!=fixed
 for row,res in zip(retries,fixed):
  expected=row['transient'] and not row['paused'] and row['attempts']<row['limit'];assert res=={'dispatch':expected,'queue':expected,'report':{'dispatch':expected,'queue':expected,'status':'ready' if expected else 'held'},'recovery':'reschedule' if expected else 'stop','notice':'scheduled' if expected else 'waiting'},(row,res)
 for row,res in zip(job_rows,fixed[len(retries):]):
  accepted=[j['id'] for j in row['jobs'] if j['transient'] and not j['paused'] and j['attempts']<j['limit']];assert res=={'ids':accepted,'ledger':{'ready':len(accepted),'total':len(row['jobs'])}},(row,res)
 summary.update({'autonomousTwoSourceNativeCandidate':True,'changedSources':{p:hashlib.sha256(v.encode()).hexdigest() for p,v in edits.items()},'nativeRepairTransitions':rsteps,'actualIndependentHostRetryScenarios':len(retries),'actualIndependentHostBatchWorkflows':len(job_rows),'actualCandidateHostTranspiledAndExecuted':True,'nativeCandidateExactWholeClosureRelinked':True})
proc.stdin.close();proc.wait();(out/'assessment.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
