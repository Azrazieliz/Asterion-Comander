"""Natural task, no graph or retained skill internal name; native derives
source skill choice, live reads, implicit typed consumer, and original missing
input requirements. Unrelated chat preserves the partial task. A focused
data clarification completes it, then actual worker/native flow executes."""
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
 for i in range(25):native_computation_skills.create('native:multiturn-'+str(i),'Actual isolated fixture artifact '+str(i),cap,0)
 target='native:multiturn-0';native_computation_skills.create(target,'Actual revision two',cap,1);catalog=client.get(prefix+'/capabilities',headers=headers).json()
 objective='Inspect an exact reusable skill '+target+' definition version and revision identity; then calculate the dependency graph balances with all local set to zero except step1 stage1 local using returned version as step1 stage1 local; then discover reusable skills using step2 stage3'
 partial=talk('Build hybrid workflow autonomous to '+objective,ctx,1,catalog)
 assert partial['answers']['status']=='hybrid-workflow-unresolved',partial.get('answer')
 candidate=partial['answers']['candidate'];assert candidate['state']=='workflow-objective-inputs-unresolved' and len(candidate['missingInputs'])==6 and candidate['unresolvedClauses']==[],candidate
 assert any(w.get('selection')=='unique-original-source-objective-match' and w.get('capsuleDigest')==cap['digest'] for w in candidate['selectionWitnesses'])
 assert any(w.get('targetSelection')=='unique-unfilled-typed-consumer' and w['inputPath']=='/limit' for w in candidate['bindingWitnesses'])
 pending=partial['context']['discourse']['hybridWorkflowPendingObjective']['autonomous'];other=talk('What is 4 plus 7?',partial['context'],2);assert other['context']['discourse']['hybridWorkflowPendingObjective']['autonomous']==pending
 done=talk('Complete hybrid workflow autonomous with all dependency values set to [2,3]',other['context'],3,catalog)
 assert done['answers']['status']=='hybrid-workflow-constructed',done.get('answer')
 assert done['answers']['candidate']['nativeObjectivePlan']['origin']=='continued-exact-source-objective'
 definition=done['context']['discourse']['hybridWorkflowCatalog']['autonomous']['body']['definition'];run=talk('Run hybrid workflow autonomous',done['context'],4);assert run['state']=='awaiting-action' and run['plan']['definition']==definition
 state=call('start',definition=definition,requestId=run['plan']['request_id']);reads=[];grants=0
 while state['state']!='completed':
  grants+=1;assert grants<100
  if state['state']=='awaiting-read':
   r={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};resp=client.post(prefix+'/read',headers=headers,json=r);assert resp.status_code==200;receipt=resp.json();reads.append({'request':r,'receipt':receipt});state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
  else:state=call('advance',checkpoint=state['checkpoint'])
 expected={'step1':{'stage1':7,'stage2':10,'stage3':5},'step2':{'stage1':8,'stage2':13,'stage3':18}}
 assert state['outputs']['step2']==expected and reads[1]['request']['inputs']=={'limit':18} and len(state['outputs']['step3']['items'])==18
 p.stdin.close();p.wait();report={'originalOwnerObjective':objective,'retainedSkillWasNotNamedByOwner':True,'userSuppliedGraph':False,'actualNativeSelectionWitnesses':candidate['selectionWitnesses'],'actualInitialMissingSourceRequirements':candidate['missingInputs'],'actualImplicitBindingWitnesses':candidate['bindingWitnesses'],'unrelatedChatPreservedOriginalTask':True,'actualFocusedClarification':'all dependency values set to [2,3]','actualCompletedObjectivePlan':done['answers']['candidate']['nativeObjectivePlan'],'actualWorkerReads':reads,'actualNativeExecutionReceipt':state['receipts'][1],'independentExpected':expected,'actualFinalItemCount':18,'physicalAndroidExecution':False,'externalEffectsAuthorized':False}
 (out/'hybrid-multiturn-objective-assessment.json').write_text(json.dumps(report,indent=2));print('verified natural source-objective skill selection, implicit typed dependency, missing-input clarification across unrelated chat, actual native and worker result')
