"""Actual Asterion diagnostic classification across structured records.
Usage: verify.py <kernel> <repo> <output>
No supplied entry points for autonomous diagnosis; separate direct native
execution verifies independently authored host input observations.
"""
import ast, hashlib, json, pathlib, subprocess, sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
target='asterion_remote/diagnostic_analysis.py'
paths=sorted(p for p in subprocess.check_output(['git','-C',str(repo),'ls-files','--','asterion_remote'],text=True).splitlines() if p.endswith('.py'))
files={p:(repo/p).read_text(encoding='utf-8') for p in paths};source=files[target]
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-source-read-only-structured-maps','files':[{'path':p,'source':v} for p,v in files.items()]}
entry={'language':'python','module':'asterion_remote.diagnostic_analysis','symbol':'_observed_category'}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');return r['result']
linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':{'memoryBytes':768<<20}})
(out/'linkage.json').write_text(json.dumps(linked,indent=2)); assert linked['state']=='linked' and not linked['ambientModuleCodeExecuted']
binding=linked['originalEntryBinding'];assert binding['inputProjection']['shape']['fields']['event']['fields']=={};signature=binding['originalDeclaredValueSignature']
paths_observed=signature['sourceObservedStringKeyAccessPaths'];assert ['event','kind'] in paths_observed and ['event','attributes','status_code'] in paths_observed and ['event','state'] in paths_observed,paths_observed
# Independent actual original function and its exact original category set
# declarations, no imported module execution or synthesized host oracle.
tree=ast.parse(source);selected=[]
for node in tree.body:
 if isinstance(node,ast.Assign) and len(node.targets)==1 and isinstance(node.targets[0],ast.Name) and node.targets[0].id in ('_FAILURE','_FAILURE_KINDS'):selected.append(node)
 if isinstance(node,ast.FunctionDef) and node.name=='_observed_category':selected.append(node)
scope={};exec(compile(ast.Module(body=selected,type_ignores=[]),target,'exec'),scope);host=scope['_observed_category']
rows=[('http_failure',{'status_code':403},'running'),('http_failure',{'status_code':401},'failed'),('http_failure',{},'completed'),('http_failure',{'status_code':None},'running'),('http_failure',{'status_code':'403'},'queued'),('crash',{},'running'),('anr',{'status_code':403},'completed'),('worker_dead',{},'failed'),('download_stalled',{},'running'),('exception',{},'running'),('transport_error',{},'running'),('engine_failure',{},'running'),('app_exit',{},'running'),('control_failure',{},'running'),('security_failure',{},'running'),('unknown',{},'error'),('unknown',{},'timed_out'),('unknown',{},'queued'),('success',{},'completed'),('unknown',{'status_code':403},'running'),('http_failure',{'status_code':False},'running'),('',{},'paused')]
obs=[]
for kind,attrs,state in rows:
 event={'kind':kind,'attributes':attrs,'state':state};expected=host(event)
 q={'operation':'cognition.program.run','program':linked['program'],'input':{'event':event},'grant':{'steps':100000,'memoryBytes':256<<20}}
 for _ in range(120):
  d=invoke(q)
  if d['state']!='suspended':break
  q={'operation':'cognition.program.resume','checkpoint':d['checkpoint'],'grant':{'steps':100000,'memoryBytes':256<<20}}
 assert d['state']=='completed' and d['result']==expected,(event,expected,d.get('blocker'))
 obs.append({'event':event,'hostOutcome':expected,'nativeOutcome':d['result']})
print('Actual direct runtime comparison:',len(obs),'independent nested-record cases',flush=True)
(out/'direct-assessment.json').write_text(json.dumps({'actualIndependentHostCases':len(obs),'cases':obs,'sourceBinding':binding},indent=2))
objective=('When event.kind is "http_failure" and event.attributes.status_code is 403, the observed category must return "http_403_observed_not_root_cause". '
'When event.kind is "http_failure" and event.attributes.status_code is 401, the observed category must return "http_failure_reported". '
'When event.kind is "crash", the observed category must return "crash_reported". '
'When event.kind is "transport_error", the observed category must return "transport_error_reported". '
'When event.kind is "unknown" and event.state is "running", the observed category must return null. '
'When event.kind is "unknown" and event.state is "failed", the observed category must return "failure_state_reported".')
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'targetedObjectiveProbes':True,'grant':{'steps':16384,'work':32,'memoryBytes':768<<20}}
for i in range(500):
 result=invoke(q)
 if result['complete']:break
 q['checkpoint']=result['checkpoint']
 if i%10==0:print('step',i,result.get('progress'),result.get('blocker'),flush=True)
(out/'diagnosis.json').write_text(json.dumps(result,indent=2));assert result['state']=='source-probes-observed' and result['ownerSuppliedEntryPoints']==False,result['state']
assert result['explicitObjectiveContractCount']==6 and result['objectiveCoveredCases']>=6 and result['objectiveContradictions']==0,result
generated=[]
for report in result['sourceEntries']:
 if report['entry']['symbol']!='_observed_category':continue
 for row in report['cases']:
  expected=host(row['input']['event']);assert row['state']=='observed-completion' and row['output']==expected,(row,expected)
  generated.append({'input':row['input'],'hostOutcome':expected})
p.stdin.close();p.wait();assert len(generated)>=6
summary={'schema':'asterion.control.actual-python-structured-mapping-diagnosis/1','originalSourcePath':target,'originalSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'actualSourceFileCount':len(files),'sourceObservedStringKeyAccessPaths':paths_observed,'nominalInputProjection':binding['inputProjection'],'nativeProspectiveWitnessProjection':signature['sourceAccessWitnessProjection'],'independentlyAuthoredActualHostCases':obs,'originalNaturalObjective':objective,'ownerSuppliedEntryPointsForDiagnosis':False,'nativeGeneratedActualHostEvaluatedCases':generated,'objectiveCoveredCases':result['objectiveCoveredCases'],'objectiveContradictions':result['objectiveContradictions'],'scope':'Original pure JSON mapping, nonescaping static string membership, inferred nested structural witnesses; no general Python host execution or full behavior guarantee.'}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(generated),'native objective-derived structured record cases against independently executed original source',flush=True)
