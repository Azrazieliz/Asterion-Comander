#!/usr/bin/env python3
"""Actual native raw-context -> acquired executable meaning regression.

All grammar seeds, raw context and numeric observations are explicitly developer
provided evidence. The target composed program is not supplied to the learner.
This trace qualifies a connected mechanism, not broad real-world language.
"""
import argparse, hashlib, json, pathlib, subprocess
p=argparse.ArgumentParser();p.add_argument('--kernel',type=pathlib.Path,required=True);p.add_argument('--output',type=pathlib.Path,required=True);p.add_argument('--continuations',type=pathlib.Path,required=True);p.add_argument('--model-output',type=pathlib.Path);a=p.parse_args();a.continuations.mkdir(parents=True,exist_ok=True)
def sha(value):return hashlib.sha256(json.dumps(value,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
proc=None;starts=0
def reopen():
 global proc,starts
 if proc is not None:proc.stdin.close();proc.wait()
 proc=subprocess.Popen([str(a.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);starts+=1
reopen()
def invoke(q):
 proc.stdin.write(json.dumps(q,ensure_ascii=False)+'\n');proc.stdin.flush();line=proc.stdout.readline()
 if not line:raise RuntimeError('kernel ended without a reply')
 r=json.loads(line)
 if not r.get('ok'):raise RuntimeError(r.get('error'))
 return r['result']
def save(name,q):
 path=a.continuations/(name+'.json');pending=path.with_suffix('.pending');pending.write_text(json.dumps(q,ensure_ascii=False));pending.replace(path)
build=invoke({'operation':'foundation.inspect'});model=invoke({'operation':'cognition.language.bootstrap'})['model']
context='Control calibrates Nexus.'
q={'operation':'cognition.language.investigate','model':model,'text':context,'language':'en','sourceWork':'developer-operational-context','sourceRoots':[sha(context)],'grant':{'work':113,'memoryBytes':134217728}}
context_grants=[]
while True:
 r=invoke(q);context_grants.append(r['progress'])
 if r['state']!='suspended':break
 if r['blocker']!='work':raise RuntimeError('context inquiry blocked: '+json.dumps(r['blocker']))
 q['checkpoint']=r['checkpoint'];save('context',q);reopen()
context_result=r;objectives=r['learningObjectives'];assert objectives and all(row['surface']=='calibrates' for row in objectives)
corpus=[]
for operator in ['add','mul']:
 source={'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','body':{'op':'integer','operator':operator,'args':[{'op':'input','path':'/x'},{'op':'input','path':'/y'}]}}
 corpus.append({'sourceRoot':sha(source),'inputTypes':{'/x':'number','/y':'number'},'program':source})
grammar=invoke({'operation':'cognition.engineering.acquire','start':'number','corpus':corpus})['grammar']
def row(index,x,y,output,partition):
 value={'input':{'x':x,'y':y},'output':output,'partition':partition};return dict(value,id=partition+str(index),sourceRoot=sha(value))
fit=[row(i,*values,'fit') for i,values in enumerate([(2,3,7),(3,1,10),(4,2,18)])]
evaluation=[row(i,*values,'evaluation') for i,values in enumerate([(-3,4,13),(0,7,7),(7,-4,45),(11,19,140)])]
grant={'steps':97,'executionSteps':1000,'memoryBytes':134217728,'primitiveWork':1000000}
q={'operation':'cognition.induction.start','grammar':grammar,'observations':fit,'grant':grant};induction_grants=[]
while True:
 r=invoke(q);induction_grants.append(r['progress'])
 if r['state']=='candidate':break
 if r['state']!='suspended' or r['blocker'].get('kind') not in ('renewable-work-grant','renewable-step-grant'):raise RuntimeError('native induction blocker: '+json.dumps(r.get('blocker')))
 q={'operation':'cognition.induction.resume','checkpoint':r['checkpoint'],'grant':grant};save('induction',q);reopen()
induced=r;candidate=r['candidate'];assert candidate['constructedBy']=='native-behavioral-compositional-induction'
lexical=[row['lexicalEvidence'] for row in objectives]
q={'operation':'cognition.language.ground','model':model,'lexicalEvidence':lexical,'candidates':[candidate],'observations':fit,'evaluation':evaluation,'grant':{'steps':1,'executionSteps':7,'memoryBytes':134217728}}
grounding_grants=[]
while True:
 r=invoke(q);grounding_grants.append(r['progress'])
 if r['state']!='suspended':break
 if r['blocker'] is not None and r['blocker'].get('kind') not in ('renewable-step-grant','renewable-work-grant'):raise RuntimeError('grounding blocked: '+json.dumps(r['blocker']))
 q['checkpoint']=r['checkpoint'];save('grounding',q);reopen()
assert r['state']=='grounded-within-observations',r;grounded=r;model=r['model']
model_output=a.model_output or a.continuations/'grounded-model.json';model_output.parent.mkdir(parents=True,exist_ok=True);model_bytes=(json.dumps(model,ensure_ascii=False,indent=2)+'\n').encode();model_output.write_bytes(model_bytes)
parsed=invoke({'operation':'cognition.language.parse','model':model,'text':'Nexus calibrates Knowledge.','language':'en'});assert parsed['state']=='understood',parsed
novel={'x':23,'y':-19};applied=invoke({'operation':'cognition.language.apply_grounded','model':model,'lexeme':lexical[0]['lexeme'],'input':novel,'grant':{'steps':1000,'memoryBytes':134217728}});assert applied['state']=='completed' and applied['result']==510,applied
retracted=invoke({'operation':'cognition.language.retract','model':model,'removeSources':[evaluation[0]['sourceRoot']]});assert retracted['state']=='needs-reacquisition' and retracted['model'] is None
report={'schema':'asterion.control.grounded-context-qualification/1','state':'mechanism-qualified','kernelSha256':hashlib.sha256(a.kernel.read_bytes()).hexdigest(),'nativeBuild':{key:build[key] for key in ['controlSourceRevision','sourceDirtyAtBuild','wp09Revision','host']},'context':context,'contextInvestigation':context_result,'contextGrants':context_grants,'nativeCandidate':candidate,'inductionProgress':induced['progress'],'inductionGrants':induction_grants,'fitObservations':fit,'protectedEvaluation':evaluation,'grounding':{k:v for k,v in grounded.items() if k!='model'},'groundingGrants':grounding_grants,'retainedModelRevision':model['revision'],'unseenClause':parsed,'unseenOperationalInput':novel,'actualOperationalResult':applied,'retraction':retracted,'nativeProcessStarts':starts,'attribution':{'externalDevelopment':['bootstrap annotations','raw regression context','numeric observation fixtures','source induction grammar seeds','algorithms and harness'],'nativeAcquired':['structural lexical hypotheses from raw context','new composed executable program selected by observed behavior','independently evaluated lexical-program meaning','meaning transfer to unfamiliar clause','execution on unfamiliar input']},'targetProgramSupplied':False,'fitOutputsSuppliedAsEvidence':True,'protectedExpectedOutputsAvailableToCandidate':False,'generalLanguageQualified':False,'realWorldGeneralizationQualified':False,'qualificationScope':'connected regression mechanism with explicitly developer-authored evidence'}
report['retainedModelSerializedSha256']=hashlib.sha256(model_bytes).hexdigest()
a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');proc.stdin.close();proc.wait();print(json.dumps({'state':report['state'],'nativeProcessStarts':starts,'actualOperationalResult':applied['result'],'inductionProgress':induced['progress']}))
