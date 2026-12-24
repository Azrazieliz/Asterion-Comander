"""Actual owner repository: native omission versus explicit null diagnosis.
Usage: verify.py <kernel> <repository> <output>
No supplied entry points, no supplied concrete examples; original source
lookups establish optional paths separately from the nominal open map type.
"""
import ast, hashlib, json, pathlib, subprocess, sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
target='asterion_remote/diagnostic_analysis.py'
paths=sorted(p for p in subprocess.check_output(['git','-C',str(repo),'ls-files','--','asterion_remote'],text=True).splitlines() if p.endswith('.py'))
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-source-read-only-optional-mapping','files':[{'path':p,'source':v} for p,v in files.items()]}
objective=('When event.kind is "http_failure" and event.attributes.status_code is absent, the observed category must return "http_failure_reported". '
'When event.kind is "http_failure" and event.attributes.status_code is null, the observed category must return "http_failure_reported". '
'When event.kind is "http_failure" and event.attributes.status_code is present and event.attributes.status_code is 403, the observed category must return "http_403_observed_not_root_cause". '
'When event.kind is "http_failure" and event.attributes.status_code is present and event.attributes.status_code is 401, the observed category must return "http_failure_reported".')
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'targetedObjectiveProbes':True,'grant':{'steps':16384,'work':32,'memoryBytes':768<<20}}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
p.stdin.close();p.wait();(out/'result.json').write_text(json.dumps(d,indent=2))
assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['originalSnapshotModified']==False,d['state']
assert d['explicitObjectiveContractCount']==4 and d['objectiveCoveredCases']>=4 and d['objectiveContradictions']==0
source=files[target];tree=ast.parse(source);selected=[]
for node in tree.body:
 if isinstance(node,ast.Assign) and len(node.targets)==1 and isinstance(node.targets[0],ast.Name) and node.targets[0].id in ('_FAILURE','_FAILURE_KINDS'):selected.append(node)
 if isinstance(node,ast.FunctionDef) and node.name=='_observed_category':selected.append(node)
scope={};exec(compile(ast.Module(body=selected,type_ignores=[]),target,'exec'),scope);host=scope['_observed_category']
observations=[];witness_shape=None
for report in d['sourceEntries']:
 if report['entry']['symbol']!='_observed_category':continue
 witness_shape=report['inputProjection']['shape']
 assert witness_shape['fields']['event']['fields']['attributes']['optionalFields']==['status_code'],witness_shape
 assert report['nominalOriginalInputProjection']['shape']['fields']['event']['fields']=={}
 for case in report['cases']:
  event=case['input']['event'];expected=host(event);assert case['state']=='observed-completion' and case['output']==expected
  attrs=event['attributes'];present='status_code' in attrs
  observations.append({'nativeGeneratedInput':case['input'],'fieldPresent':present,'fieldValue':attrs.get('status_code'),'nativeAndIndependentHostOutcome':expected,'nativeObjectiveAssessment':case['objectiveAssessment']})
assert any(not r['fieldPresent'] for r in observations)
assert any(r['fieldPresent'] and r['fieldValue'] is None for r in observations)
assert any(r['fieldPresent'] and r['fieldValue']==403 for r in observations)
assert any(r['fieldPresent'] and r['fieldValue']==401 for r in observations)
summary={'schema':'asterion.control.actual-python-optional-mapping-objective-diagnosis/1','originalSourcePath':target,'originalSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'actualSourceFileCount':len(files),'originalNaturalObjective':objective,'ownerSuppliedEntryPoints':False,'nativeSourceWitnessShape':witness_shape,'nativeGeneratedActualHostEvaluatedCases':observations,'objectiveCoveredCases':d['objectiveCoveredCases'],'objectiveContradictions':d['objectiveContradictions'],'scope':'Native source-derived optional key absence/presence/null distinction on the actual original Asterion diagnostic classification function; independent actual host comparison of native-generated cases; no claim complete intended behavior.'}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(observations),'distinct native-generated omission, explicit null, and present-value host cases.')
