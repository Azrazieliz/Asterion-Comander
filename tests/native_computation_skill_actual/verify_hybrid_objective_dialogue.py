"""One original natural-language objective, no graph or capability IDs:
actual native task formulation -> live capability choice -> typed result
binding -> actual connector/native execution. Inputs explicitly provided
as ordinary values, not an already solved program or graph specification."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve()
cap=ctx['discourse']['nativeComputationSkillCatalog']['portable-chain'];grant={'memoryBytes':768<<20,'steps':31,'work':31,'transitions':12};dialogue_grant={**grant,'work':50000,'transitions':20};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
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
 for i in range(25):native_computation_skills.create('native:objective-'+str(i),'Actual isolated fixture artifact '+str(i),cap,0)
 target='native:objective-0';native_computation_skills.create(target,'Actual revision two',cap,1);catalog=client.get(prefix+'/capabilities',headers=headers).json()
 objective='Inspect an exact reusable skill '+target+' definition version and revision identity then use native skill portable-chain with all dependency values set to [2,3] and all local set to zero using returned version as step1 stage1 local then discover reusable skills using step2 stage3 as the limit'
 d=talk('Build hybrid workflow natural to '+objective,ctx,1,catalog)
 assert d['state']=='answered' and d['answers']['status']=='hybrid-workflow-constructed',d.get('answer')
 plan=d['answers']['candidate']['nativeObjectivePlan'];assert not plan['userSuppliedGraph'] and plan['graphNodeCount']==3 and plan['graphLinkCount']==2 and plan['noValuesInvented']
 definition=d['context']['discourse']['hybridWorkflowCatalog']['natural']['body']['definition'];nodes=definition['body']['nodes'];links=definition['body']['links'];assert [n['descriptor']['id'] for n in nodes if n['kind']=='read']==['skills.inspect','skills.catalog'];assert links[0]['fromPath']=='/version' and links[0]['toPath']=='/step1/problem/stage1/local' and links[1]['fromPath']=='/step2/stage3' and links[1]['toPath']=='/limit'
 assert nodes[1]['inputs']['step1']['problem']['stage1']['dependencyValues']==[2,3] and 'local' not in nodes[1]['inputs']['step1']['problem']['stage1']
 run=talk('Run hybrid workflow natural',d['context'],2);assert run['state']=='awaiting-action' and run['plan']['definition']==definition
 state=call('start',definition=definition,requestId=run['plan']['request_id']);reads=[];grants=0
 while state['state']!='completed':
  grants+=1;assert grants<100
  if state['state']=='awaiting-read':
   r={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};resp=client.post(prefix+'/read',headers=headers,json=r);assert resp.status_code==200,resp.text;receipt=resp.json();reads.append({'request':r,'receipt':receipt});state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
  else:state=call('advance',checkpoint=state['checkpoint'])
 # Independent evaluation from actual version 2 and explicit owner array [2,3].
 expected={'step1':{'stage1':7,'stage2':10,'stage3':5},'step2':{'stage1':8,'stage2':13,'stage3':18}}
 assert state['outputs']['step2']==expected,(state['outputs']['step2'],expected)
 assert len(reads)==2 and reads[1]['request']['inputs']=={'limit':18} and len(state['outputs']['step3']['items'])==18
 p.stdin.close();p.wait();report={'originalOwnerObjective':objective,'userSuppliedGraph':False,'actualNativeObjectivePlan':plan,'actualDerivedLinks':links,'actualDerivedOperationIdentities':[n['descriptor']['id'] if n['kind']=='read' else n['capsule']['digest'] for n in nodes],'independentExpected':expected,'actualWorkerReads':reads,'actualNativeExecutionReceipt':state['receipts'][1],'actualFinalItemCount':18,'objectivePureGraphAndReadOnly':True,'physicalAndroidExecution':False,'externalEffectsAuthorized':False}
 (out/'hybrid-objective-dialogue-assessment.json').write_text(json.dumps(report,indent=2));print('verified one original natural-language objective autonomously formulated live read/native/read graph and typed ports, actual worker and native result correct')
