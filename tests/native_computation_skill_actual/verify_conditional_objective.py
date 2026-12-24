"""One natural conditional objective is formulated into a source-bound
data-dependent read choice. Actual differing worker source states select
different existing read branches at run time, no new authority."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve()
cap=ctx['discourse']['nativeComputationSkillCatalog']['portable-chain'];grant={'memoryBytes':768<<20,'steps':1000,'work':50000,'transitions':12};dialogue_grant={**grant,'work':50000,'transitions':20};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def call(op,**kw):return raw({'operation':'cognition.integration.hybrid_workflow.'+op,'grant':grant,**kw})
def talk(text,ctx,t,catalog=None):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':dialogue_grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 if catalog is not None:q['integrationCatalog']=catalog
 for _ in range(500):
  d=raw(q)
  if d['state'] not in ('suspended','in_progress'):return d
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':dialogue_grant}
 raise AssertionError('conversation did not settle')
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,native_computation_skills
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
 for i in range(5):native_computation_skills.create('native:conditional-'+str(i),'Actual isolated fixture artifact '+str(i),cap,0)
 target='native:conditional-0';catalog=client.get(prefix+'/capabilities',headers=headers).json()
 objective='Inspect an exact reusable skill '+target+' definition version and revision identity then if returned version is at least 2, discover reusable skills otherwise observe paired computer resource health'
 built=talk('Build hybrid workflow conditional to '+objective,ctx,1,catalog)
 assert built['answers']['status']=='hybrid-workflow-constructed',built.get('answer')
 plan=built['answers']['candidate']['nativeObjectivePlan'];assert not plan['userSuppliedGraph']
 defn=built['context']['discourse']['hybridWorkflowCatalog']['conditional']['body']['definition'];nodes=defn['body']['nodes'];assert nodes[1]['kind']=='conditional-read'
 assert nodes[0]['descriptor']['id']=='skills.inspect' and nodes[1]['branches']['then']['descriptor']['id']=='skills.catalog' and nodes[1]['branches']['otherwise']['descriptor']['id']=='device.health'
 reports=[]
 for version in (1,2):
  if version==2:native_computation_skills.create(target,'Actual revision two',cap,1)
  run=talk('Run hybrid workflow conditional',built['context'],version+1);assert run['state']=='awaiting-action' and run['plan']['definition']==defn
  state=call('start',definition=defn,requestId=run['plan']['request_id']);reads=[];iterations=0
  while state['state']!='completed':
   iterations+=1;assert iterations<30,state
   if state['state']=='awaiting-read':
    request={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};resp=client.post(prefix+'/read',headers=headers,json=request);assert resp.status_code==200,resp.text;receipt=resp.json();reads.append(receipt);state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
   else:state=call('advance',checkpoint=state['checkpoint'])
  expected='device.health' if version==1 else 'skills.catalog';assert len(reads)==2 and reads[1]['capability']==expected
  evidence=state['receipts'][1]['receipt']['decisionEvidence'];assert evidence['actualLeftValue']==version and evidence['actualRightValue']==2 and evidence['decision']==(version>=2) and evidence['selectedCapability']==expected
  reports.append({'actualOriginalVersion':version,'actualReads':reads,'actualDecisionEvidence':evidence,'onlySelectedAlternativeExecuted':True})
 p.stdin.close();p.wait();report={'originalOwnerObjective':objective,'userSuppliedGraph':False,'actualNativeConditionalPlan':plan,'actualDecisionRuns':reports,'externalEffectsAuthorized':False,'physicalAndroidExecution':False}
 (out/'conditional-objective-assessment.json').write_text(json.dumps(report,indent=2));print('verified natural source-bound condition selected different actual read branches as actual source changed; unselected branch never invoked')
