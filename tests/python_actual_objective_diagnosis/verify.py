"""Read-only native objective diagnosis on exact preexisting Asterion code.
Usage: verify.py <native-kernel> <repository> <output>
No supplied entry descriptor, Python parser result, sample matrix or error oracle.
"""
import ast, hashlib, json, pathlib, subprocess, sys
from fastapi import HTTPException
kernel=pathlib.Path(sys.argv[1]).resolve(); repo=pathlib.Path(sys.argv[2]).resolve(); out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
target='asterion_remote/native_phone_rpc.py'
paths=sorted(p for p in subprocess.check_output(['git','-C',str(repo),'ls-files','--','asterion_remote'],text=True).splitlines() if p.endswith('.py'))
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
objective=('When left is 0 and top is 0 and width is 1 and height is 1, the screen detail path must return "/screen/detail/0/0/1/1". '
'When left is 0 and top is 0 and width is 0 and height is 1, the screen detail path must raise HTTPException status 422. '
'When left is less than 0 and top is 0 and width is 1 and height is 1, the screen detail path must raise HTTPException status 422. '
'When left is 8191 and top is 8191 and width is 1 and height is 1, the screen detail path must return "/screen/detail/8191/8191/1/1". '
'When left is 8192 and top is 0 and width is 1 and height is 1, the screen detail path must reject.')
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-source-read-only-objective','files':[{'path':p,'source':v} for p,v in files.items()]}
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'targetedObjectiveProbes':True,'grant':{'steps':16384,'work':32,'memoryBytes':768<<20}}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
p.stdin.close();p.wait();(out/'result.json').write_text(json.dumps(d,indent=2))
assert d['state']=='source-probes-observed' and d['ownerSuppliedEntryPoints']==False and d['originalSnapshotModified']==False,d['state']
assert d['objectiveContradictions']==0 and d['explicitObjectiveContractCount']==5 and d['objectiveCoveredCases']>=5 and d['explicitlyDeclaredExceptionalObservations']>=3,d
# Independently execute the original function and compare every generated
# concrete witness; these are native-generated inputs, not independent ones.
source=files[target]; node=next(n for n in ast.parse(source).body if isinstance(n,ast.FunctionDef) and n.name=='screen_detail_path')
scope={'HTTPException':HTTPException};exec(compile(ast.get_source_segment(source,node),target,'exec'),scope);host=scope['screen_detail_path']
observations=[]
for report in d['sourceEntries']:
 if report['entry']['symbol']!='screen_detail_path':continue
 for row in report['cases']:
  args=row['input']
  try:expected=host(**args)
  except HTTPException as e:
   marker='PYTHON_DECLARED_RAISE:';actual=json.loads(row['blocker']['detail'].split(marker,1)[1])
   assert row['state']=='observed-noncompletion' and actual['constructor']=='HTTPException' and actual['arguments']==[e.status_code] and actual['keywords']['detail']==e.detail
   observations.append({'input':args,'independentHostExceptionStatus':e.status_code,'independentHostExceptionDetail':e.detail})
  else:
   assert row['state']=='observed-completion' and row['output']==expected
   observations.append({'input':args,'independentHostOutput':expected})
assert len(observations)>=5
summary={'schema':'asterion.control.actual-python-source-objective-diagnosis/1','originalObjective':objective,'sourceFileCount':len(files),'sourceSha256':{k:hashlib.sha256(v.encode()).hexdigest() for k,v in files.items()},'nativeNoSuppliedEntryPoints':True,'objectiveContractCount':d['explicitObjectiveContractCount'],'objectiveCoveredCases':d['objectiveCoveredCases'],'objectiveContradictions':d['objectiveContradictions'],'nativeDeclaredExceptionalObservations':d['explicitlyDeclaredExceptionalObservations'],'entryDiscovery':d['entryDiscovery'],'actualIndependentHostExecutionOfNativeGeneratedCases':observations,'nativeGeneratedNotIndependentlyAuthoredConcreteCases':True,'sourceNotModified':True,'qualification':'Read-only diagnosis of exact previously existing source; no claim complete intended behavior, unrestricted Python support, or repository repair.'}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(observations),'native-generated source cases against independently executed original host function.',flush=True)
