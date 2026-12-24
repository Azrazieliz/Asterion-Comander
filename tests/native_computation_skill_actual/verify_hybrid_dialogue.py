"""Actual native Chat constructs a mixed workflow from plain read-clause
descriptions and retained native skill, derives exact live capabilities, and
requests owner-authorized run/resume. Existing paired worker and a fresh
native process execute actual dataflow; this is not physical Android."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve()
cap=ctx['discourse']['nativeComputationSkillCatalog']['portable-chain'];grant={'memoryBytes':768<<20,'steps':17,'work':17,'transitions':12};dialogue_grant={**grant,'work':50000,'transitions':20};p=None
def restart():
 global p
 if p is not None:p.stdin.close();p.wait()
 p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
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
 for i in range(26):native_computation_skills.create('native:dialogue-'+str(i),'Actual isolated fixture artifact '+str(i),cap,0)
 target='native:dialogue-0';native_computation_skills.create(target,'Actual revision two',cap,1);catalog=client.get(prefix+'/capabilities',headers=headers).json()
 inputs={'step1':{'problem':{'stage1':{'dependencyValues':[2,3]},'stage2':{'local':0,'dependencyValues':[4,1]},'stage3':{'local':0,'dependencyValues':[1,2]}}},'step2':{'problem':{'stage1':{'dependencyValues':[6,1]},'stage2':{'local':0,'dependencyValues':[2,1]},'stage3':{'local':0,'dependencyValues':[4,1]}}}}
 blueprint={'objective':'Inspect the exact skill revision, compute a budget, then discover the number of reusable skills indicated by the calculation','nodes':[{'id':'observe-version','kind':'read','objective':'Inspect an exact reusable skill definition version and revision identity','inputs':{'skill_id':target}},{'id':'calculate-budget','kind':'native','skill':'portable-chain','inputs':inputs},{'id':'list-budget','kind':'read','objective':'Discover reusable skills','inputs':{}}],'links':[{'fromNode':'observe-version','fromPath':'/version','toNode':'calculate-budget','toPath':'/step1/problem/stage1/local'},{'fromNode':'calculate-budget','fromPath':'/step2/stage3','toNode':'list-budget','toPath':'/limit'}]}
 restart();built=talk('Build hybrid workflow budget with '+json.dumps(blueprint),ctx,1,catalog)
 assert built['state']=='answered' and built['answers']['status']=='hybrid-workflow-constructed',built.get('answer')
 defn=built['context']['discourse']['hybridWorkflowCatalog']['budget']['body']['definition'];assert [n['descriptor']['id'] for n in defn['body']['nodes'] if n['kind']=='read']==['skills.inspect','skills.catalog'];assert defn['body']['nodes'][1]['capsule']['digest']==cap['digest']
 other=talk('What is 4 plus 7?',built['context'],2);assert other['context']['discourse']['hybridWorkflowCatalog']['budget']['body']['definition']==defn
 run=talk('Run hybrid workflow budget',other['context'],3);assert run['state']=='awaiting-action' and run['plan']['kind']=='hybrid-workflow-run';plan=run['plan'];assert plan['definition']==defn and plan['request_id']
 (out/'hybrid-java-host-fixture.json').write_text(json.dumps({'owner':{'text':'Run hybrid workflow budget','grant':{'work':200,'memoryBytes':768<<20}},'actualNativeRunResult':run,'catalog':catalog,'capsule':cap},indent=2))
 state=call('start',definition=defn,requestId=plan['request_id']);reads=[];grants=0;resumed=False;resume_plan=None
 while state['state']!='completed':
  grants+=1;assert grants<100
  if state['state']=='awaiting-read':
   r={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};resp=client.post(prefix+'/read',headers=headers,json=r);assert resp.status_code==200;receipt=resp.json();reads.append({'request':r,'receipt':receipt});state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
  else:state=call('advance',checkpoint=state['checkpoint'])
  if grants==4 and not resumed:
   context=run['context'];saved={'workflowDigest':defn['digest'],'requestId':plan['request_id'],'sourceRoot':plan['originalSource'],'checkpoint':state['checkpoint']};context['discourse']['hybridWorkflowContinuations']={'budget':saved}
   restart();unrelated=talk('What is 8 plus 6?',context,4);assert unrelated['context']['discourse']['hybridWorkflowContinuations']['budget']==saved
   resume=talk('Resume hybrid workflow budget',unrelated['context'],5);assert resume['state']=='awaiting-action' and resume['plan']['retainedContinuation']==saved
   resume_plan=resume['plan']['kind'];resumed=True
 assert state['outputs']['calculate-budget']=={'step1':{'stage1':7,'stage2':11,'stage3':8},'step2':{'stage1':14,'stage2':17,'stage3':22}}
 assert len(reads)==2 and reads[1]['request']['inputs']=={'limit':22} and len(state['outputs']['list-budget']['items'])==22
 p.stdin.close();p.wait();report={'actualNativeConstructionStatus':built['answers']['status'],'nativeSelectedLiveCapabilities':['skills.inspect','skills.catalog'],'ownerBlueprintContainedNoReadCapabilityIds':True,'nativeWorkflowDigest':defn['digest'],'nativeRunPlan':plan['kind'],'nativeResumePlan':resume_plan,'unrelatedTurnPreservedGraphAndCursor':True,'actualWorkerReads':reads,'actualNativeExecutionReceipt':state['receipts'][1],'actualFinalItemCount':22,'freshProcessRecovered':resumed,'physicalAndroidExecution':False,'externalEffectsAuthorized':False}
 (out/'hybrid-dialogue-assessment.json').write_text(json.dumps(report,indent=2));print('verified actual Chat plan autonomously selected live read services, retained native skill, actual paired workflow execution and explicit resume')
