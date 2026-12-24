"""Original repository-author test evidence independent of native generation.
Usage: verify.py <kernel> <repository> <output>
Native receives unmodified actual original source and actual test bytes only;
no entry description, extracted fixture list, or host test result supplied.
"""
import ast, hashlib, json, pathlib, subprocess, sys
from fastapi import HTTPException
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
target='asterion_remote/native_phone_rpc.py';testpath='tests/test_screen_pixel_transport.py'
paths=sorted(p for p in subprocess.check_output(['git','-C',str(repo),'ls-files','--','asterion_remote'],text=True).splitlines() if p.endswith('.py'))+[testpath]
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-source-plus-original-authored-tests','files':[{'path':p,'source':v} for p,v in files.items()]}
objective='When left is 0 and top is 0 and width is 1 and height is 1, the screen detail path must return "/screen/detail/0/0/1/1".'
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'targetedObjectiveProbes':True,'includeRepositoryAuthoredEvidence':True,'grant':{'steps':16384,'work':32,'memoryBytes':768<<20}}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
p.stdin.close();p.wait();(out/'result.json').write_text(json.dumps(d,indent=2))
assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['originalSnapshotModified']==False,d['state']
assert d['explicitObjectiveContractCount']==1 and d['objectiveCoveredCases']==1 and d['objectiveContradictions']==0
assert d['repositoryAuthoredEvidenceCaseCount']==5 and d['repositoryAuthoredEvidenceMatched']==5 and d['repositoryAuthoredEvidenceContradictions']==0 and d['repositoryAuthoredEvidenceUnqualified']==0,d
# Independent inspection of exact preexisting pytest fixture and actual host
# source execution in an isolated function scope, never running test module
# setup or sending owner hardware requests.
testtree=ast.parse(files[testpath]);testnode=next(n for n in testtree.body if isinstance(n,ast.FunctionDef) and n.name=='test_detail_rejects_invalid_native_bounds_before_dispatch')
parameterized=next(n for n in testnode.decorator_list if isinstance(n,ast.Call));expected_bounds=ast.literal_eval(parameterized.args[1])
source=files[target];node=next(n for n in ast.parse(source).body if isinstance(n,ast.FunctionDef) and n.name=='screen_detail_path')
scope={'HTTPException':HTTPException};exec(compile(ast.get_source_segment(source,node),target,'exec'),scope);host=scope['screen_detail_path']
observations=[];extraction=None;generated_cases=0
for report in d['sourceEntries']:
 if report['entry']['symbol']!='screen_detail_path':continue
 extraction=report['repositoryAuthoredExtraction']
 for case in report['cases']:
  if not case.get('repositoryAuthoredEvidence'):
   generated_cases+=1;assert case['state']=='observed-completion' and case['output']==host(**case['input']);continue
  evidence=case['repositoryAuthoredEvidence'];result=case['repositoryAuthoredAssessment']
  assert evidence['sourcePath']==testpath and evidence['sourceSha256']==hashlib.sha256(files[testpath].encode()).hexdigest()
  assert evidence['testSymbol']==testnode.name and evidence['independentOfCurrentNativeObjectiveGeneration']==True and evidence['actualOriginalHostTestExecutedByNativeInference']==False
  assert evidence['expected']['constructor']=='HTTPException'
  fields={'.'.join(field['path']):field['value'] for field in evidence['expected']['qualifiedFields']};assert fields=={'status_code':422,'detail.dispatched':False}
  assert result['matched']==True and result['actualOriginalHostTestExecuted']==False
  args=tuple(case['input'][name] for name in ('left','top','width','height'))
  try:host(*args)
  except HTTPException as e:assert e.status_code==fields['status_code'] and e.detail['dispatched']==fields['detail.dispatched']
  else:raise AssertionError(('actual original host did not raise',args))
  observations.append({'originalFixture':list(args),'sourceEvidence':evidence,'nativeAuthoredAssessment':result,'independentHostExceptionStatus':fields['status_code']})
assert len(observations)==5 and generated_cases==1
assert {json.dumps(r['originalFixture']) for r in observations}=={json.dumps(list(v)) for v in expected_bounds}
assert any(type(r['originalFixture'][2]) is bool for r in observations)
assert extraction['testFunctionsSeen']>=1 and extraction['strictStaticTargetTestProfilesAdmitted']==1 and extraction['completeOriginalTestSuiteCoverageEstablished']==False
summary={'schema':'asterion.control.actual-python-original-authored-test-evidence/1','originalSourcePath':target,'originalTestSourcePath':testpath,'originalTestSourceSha256':hashlib.sha256(files[testpath].encode()).hexdigest(),'actualSourceFileCount':len(files),'nativeObjectiveGeneratedCaseCount':generated_cases,'existingRepositoryAuthoredSourceCaseCount':len(observations),'nativeMatchedOriginalAuthoredAssertions':d['repositoryAuthoredEvidenceMatched'],'nativeContradictedOriginalAuthoredAssertions':d['repositoryAuthoredEvidenceContradictions'],'nativeUnqualifiedOriginalAuthoredAssertions':d['repositoryAuthoredEvidenceUnqualified'],'sourceExtractionReport':extraction,'sourceAuthoredCasesIndependentlyHostCompared':observations,'originalHostTestModuleExecuted':False,'nativeNoSuppliedEntryPoints':True,'scope':'Qualified original static pytest parametrize/raises assertions independently of current native objective generation, actual original source compared separately. No general test execution, authorship identity, or complete suite coverage claim.'}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(observations),'pre-existing repository-authored static exception fixtures separately from native-generated objective case.')
