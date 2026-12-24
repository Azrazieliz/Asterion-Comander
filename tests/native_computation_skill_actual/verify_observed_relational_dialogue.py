"""Actual arbitrary connector JSON schemas -> native relational reasoning.
Existing real isolated worker reads, actual semantic observation admission,
ordinary natural follow-up questions. Independently computed ground truth."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve()
cap=ctx['discourse']['nativeComputationSkillCatalog']['portable-chain'];grant={'memoryBytes':768<<20,'steps':1000,'work':1000,'transitions':12};dialogue_grant={**grant,'work':50000,'transitions':20};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def talk(text,ctx,t):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':dialogue_grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 for _ in range(500):
  d=raw(q)
  if d['state'] not in ('suspended','in_progress'):return d
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':dialogue_grant}
 raise AssertionError('conversation did not settle')
def admit(ctx,receipt):
 root='acquired:'+receipt['payloadSha256'];plan={'request_id':receipt['requestId'],'capability':receipt['capability'],'revision':receipt['revision'],'access':receipt['access']}
 a=raw({'operation':'cognition.integration.observe','receipt':receipt,'plan':plan,'sourceRoot':root,'knowledge':ctx['knowledge'],'grant':grant});assert a['state']=='observed' and a['actualReceiptObserved']
 result={**ctx,'knowledge':a['knowledge'],'discourse':{**ctx['discourse'],'lastEvidenceObservationKind':'single','lastIntegrationObservation':{'receipt':receipt,'sourceRoot':root,'originalSource':'utterance:'+hashlib.sha256(b'isolated original observation').hexdigest()}}}
 return result,root,a['addedSourceAttributedFacts']
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,native_computation_skills,skill_studio
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
 for i in range(5):
  draft=native_computation_skills.create('native:rel-'+str(i),'Actual isolated fixture artifact '+str(i),cap,0)
  if i in (1,2):skill_studio.approve(draft['id'],draft['sha256'])
 target='native:rel-0';native_computation_skills.create(target,'Actual revision two',cap,1);native_computation_skills.create(target,'Actual revision three',cap,2)
 catalog=client.get(prefix+'/capabilities',headers=headers).json()
 def read(capability,inputs):
  descriptor=next(d for d in catalog['descriptors'] if d['id']==capability);r=client.post(prefix+'/read',headers=headers,json={'capability':capability,'revision':descriptor['revision'],'inputs':inputs,'request_id':'actual-relational-'+capability.replace('.','-')});assert r.status_code==200,r.text;return r.json()
 receipt=read('skills.catalog',{'limit':20});actual_rows=receipt['payload']['items'];assert len(actual_rows)==5
 initial,root,added=admit(ctx,receipt);report=[]
 for i,question in enumerate(['How many skills are approved?','Count skills by state.','Which skill has the highest version?','How many skills are draft with version above 1?','Average version by state.'],1):
  result=talk(question,initial,i);assert result['state']=='answered' and result['answers']['status']=='observed-relational-query-result',result.get('answer');a=result['answers'];assert a['sourceRoot']==root and a['originalReceiptSha256']==receipt['payloadSha256'] and not a['additionalToolInvocation'];d=a['derivedQuery']
  if i==1:assert d['operation']=='count' and d['results'][0]['value']==sum(row['state']=='approved' for row in actual_rows)==2
  if i==2:assert d['operation']=='count' and {r['group']:r['value'] for r in d['results']}=={state:sum(row['state']==state for row in actual_rows) for state in {r['state'] for r in actual_rows}}
  if i==3:assert d['operation']=='max' and d['results'][0]['value']==3 and d['results'][0]['extremaRows'][0]['identity']==target
  if i==4:assert d['operation']=='count' and len(d['filters'])==2 and d['results'][0]['value']==sum(row['state']=='draft' and row['version']>1 for row in actual_rows)==1
  if i==5:assert d['operation']=='mean' and all(abs(r['value']-(sum(row['version'] for row in actual_rows if row['state']==r['group'])/sum(row['state']==r['group'] for row in actual_rows)))<1e-8 for r in d['results'])
  report.append({'question':question,'actualNativeAnswer':result['answer'],'actualDerivedPlan':a})
 health=read('device.health',{});health_ctx,health_root,health_added=admit(ctx,health)
 ratio=talk('What percentage of total memory is available?',health_ctx,6);assert ratio['answers']['status']=='observed-relational-query-result',ratio.get('answer')
 a=ratio['answers'];d=a['derivedQuery'];expected=100*health['payload']['memory']['availableBytes']/health['payload']['memory']['totalBytes'];assert d['operation']=='percentage' and abs(d['result']-expected)<1e-8 and a['sourceRoot']==health_root
 report.append({'question':'What percentage of total memory is available?','actualNativeAnswer':ratio['answer'],'actualDerivedPlan':a,'independentExpected':expected})
 bad={**initial,'knowledge':ctx['knowledge']};untrusted=talk('How many skills are approved?',bad,7);assert untrusted['answers'].get('status')!='observed-relational-query-result'
 p.stdin.close();p.wait();(out/'observed-relational-dialogue-assessment.json').write_text(json.dumps({'actualWorkerReceipts':[receipt,health],'actualNativeSemanticAdmissions':[added,health_added],'independentlyVerifiedOriginalQueries':report,'rawUnadmittedReceiptRejected':True,'noAdditionalToolCallsForAnswers':True,'physicalAndroidExecution':False,'externalEffectsAuthorized':False},indent=2));print('verified original actual connector source filtering, grouped count, extrema and cross-field ratio with actual source facts')
