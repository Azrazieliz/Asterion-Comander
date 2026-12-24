"""Original TypeScript-authored node:test + strict assertion evidence.
The native engine receives exact test bytes but never executes them. Compare
static extracted original literal fixtures/expected values to actual host
Node test results separately. No owner-supplied entry or expected cases.
"""
import hashlib,json,pathlib,subprocess,sys,shutil
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True);node=shutil.which('node');assert node
files={'src/model.ts':'''export interface Access { active: boolean; verified: boolean; threshold: number; used: number; }
export interface Decision { allowed: boolean; remaining: number; }
''','src/admission.ts':'''import type { Access, Decision } from './model.ts';
export function accessDecision(access: Access): Decision {
 const allowed = access.active || access.verified;
 return { allowed, remaining: access.threshold - access.used };
}
''','tests/access.test.ts':'''import assert from 'node:assert/strict';
import { test } from 'node:test';
import { accessDecision as decide } from '../src/admission.ts';
import type { Access } from '../src/model.ts';
const threshold = 2.5;
test('original mixed unverified access is denied', (context) => {
 const access: Access = { active: true, verified: false, threshold, used: 1.5 };
 assert.deepStrictEqual(decide(access), { allowed: false, remaining: 1.0 });
});
test('original verified but inactive access denied', () => {
 assert.deepStrictEqual(decide({ active: false, verified: true, threshold: 1.25, used: 0.25 }), { allowed: false, remaining: 1 });
});
test('original both active and verified', () => {
 assert.deepStrictEqual(decide({ active: true, verified: true, threshold: 2.5, used: 2.5 }), { allowed: true, remaining: 0 });
});
test('original inactive unverified access', () => {
 const access = { active: false, verified: false, threshold: 1, used: 2 };
 assert.deepStrictEqual(decide(access), { allowed: false, remaining: -1 });
});
test('dynamic setup is not static original evidence', () => {
 const flags = [true, false].map(x => x);
 assert.deepStrictEqual(decide({ active: flags[0], verified: flags[1], threshold: 3, used: 1 }), { allowed: false, remaining: 2 });
});
'''}
for path,text in files.items():
 p=out/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
# Actual independent original TS test host execution (not native inference).
result=subprocess.run([node,'--test','--test-reporter=tap',str(out/'tests/access.test.ts')],capture_output=True,text=True);(out/'actual-original-test.tap').write_text(result.stdout+result.stderr);assert result.returncode!=0
snapshot={'repositoryId':'fixture/original-typescript-authored-access-tests','revision':'exact-original','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
proc=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':512<<20}
q={'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate the access decision behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'targetedObjectiveProbes':True,'includeRepositoryAuthoredEvidence':True,'grant':grant}
for i in range(500):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();response=json.loads(proc.stdout.readline());assert response['ok'],response;d=response['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
(out/'native.json').write_text(json.dumps(d,indent=2));assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'];assert len(d['entryDiscovery']['selectedEntries'])==1 and d['entryDiscovery']['selectedEntries'][0]['symbol']=='accessDecision'
report=d['sourceEntries'][0];rows=[r for r in report['cases'] if r.get('repositoryAuthoredEvidence')];assert len(rows)==4,rows
assert sum(r['repositoryAuthoredAssessment']['matched']==False for r in rows)==2 and sum(r['repositoryAuthoredAssessment']['matched']==True for r in rows)==2
for row in rows:
 evidence=row['repositoryAuthoredEvidence'];assert evidence['targetModule']=='src/admission.ts' and evidence['targetSymbol']=='accessDecision' and evidence['sourceSha256']==hashlib.sha256(files['tests/access.test.ts'].encode()).hexdigest() and evidence['independentOfCurrentNativeObjectiveGeneration'];assert not evidence['actualOriginalHostTestExecutedByNativeInference'];title=evidence['testSymbol'];prefix='ok' if row['repositoryAuthoredAssessment']['matched'] else 'not ok';assert any(line.startswith(prefix+' ') and title in line for line in result.stdout.splitlines()),(title,prefix,result.stdout)
assert report['repositoryAuthoredExtraction']['unqualifiedTestFunctions']==1
# Independently source-authored-only objective repair, no owner test case,
# function descriptor, oracle expected values or manually specified Boolean
# relation. Native uses exact same original test assertions as expectations.
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':'Repair the access decision from original authored tests.','repairFromOriginalAuthoredEvidence':True,'grant':grant}
for i in range(500):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();response=json.loads(proc.stdout.readline());assert response['ok'],response;repair=response['result']
 if repair['complete']:break
 q['checkpoint']=repair['checkpoint']
proc.stdin.close();proc.wait();(out/'native-authored-repair.json').write_text(json.dumps(repair,indent=2));assert repair['state'] in ('objective-derived-isolated-repair-proposed','objective-derived-isolated-repair-needs-evidence') and not repair['ownerSuppliedEntryPoints'],repair.get('state')
proof=repair['originalAuthoredRepairEvidence'];assert proof['qualifiedOriginalAuthoredAssertions']==4 and proof['originalAuthoredContradictions']==2 and proof['originalAuthoredMatches']==2 and proof['candidateOriginalAuthoredAssertionsReplayed']==4 and proof['candidateOriginalAuthoredFailures']==0 and not proof['independentHeldOutTestQualificationEstablished'],proof
assert repair['detail']['explicitOrPreservationFailures']==0 and repair['detail']['unresolvedDownstreamBehaviorChanges']>0 and repair['state']=='objective-derived-isolated-repair-needs-evidence',repair['detail']
candidate=repair['candidate'];assert candidate['sourcePath']=='src/admission.ts' and candidate['replacementSource']==files['src/admission.ts'].replace('access.active || access.verified','access.active && access.verified') and candidate['actualCallerRelinkExactProgramDigest']
patched=out/'candidate';patched.mkdir(exist_ok=True)
for path,text in {**files,'src/admission.ts':candidate['replacementSource']}.items():
 p=patched/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
fixed=subprocess.run([node,'--test','--test-reporter=tap',str(patched/'tests/access.test.ts')],capture_output=True,text=True);(out/'actual-candidate-test.tap').write_text(fixed.stdout+fixed.stderr);assert fixed.returncode==0,(fixed.stdout,fixed.stderr);assert sum(line.startswith('ok ') for line in fixed.stdout.splitlines())==5
assessment={'schema':'asterion.control.actual-typescript-original-authored-assertion-evidence/1','originalSourceCount':len(files),'nativeNoOwnerEntryInputsOutputs':True,'originalRepositoryAuthoredStaticAssertions':4,'originalAuthoredContradictions':2,'originalAuthoredPreservedMatches':2,'originalDynamicTestAbstained':True,'actualIndependentNodeOriginalTestsExecuted':True,'actualNativeTestSourceExecuted':False,'originalAuthoredOnlyNativeRepair':True,'actualCandidateOriginalHostTestsPassed':5,'nativeMandatoryAuthoredCasesPassed':4,'nativeObservedUntestedBehaviorChanges':repair['detail']['unresolvedDownstreamBehaviorChanges'],'independentOriginalHostOnlyQualification':True,'originalSnapshotModified':False,'publicationAuthorized':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
