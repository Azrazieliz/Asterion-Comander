"""One original natural collection objective, cardinality independent actual
source execution across a varying number of live worker records."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve();cap=ctx['discourse']['nativeComputationSkillCatalog']['portable-chain'];grant={'memoryBytes':768<<20,'steps':1000 if os.environ.get('CONTROL_INFER_COLLECTION')=='1' else 23,'work':50000,'transitions':12};dialogue_grant={**grant,'transitions':20};p=None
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
 raise AssertionError('ordinary chat did not settle')
restart();reports=[]
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,native_computation_skills
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';catalog=client.get(prefix+'/capabilities',headers=headers).json()
 objective='Discover reusable skills then for each returned item in items use native skill portable-chain with all dependency values set to [2,3] and all local set to zero using item version as step1 stage1 local for up to 16 items then use native skill portable-chain with all dependency values set to [2,3] and all local set to zero using all item results step2 stage3 as step1 stage1 dependency values'
 if os.environ.get('CONTROL_LEGACY_PORT_WORDS')=='1':objective=objective.replace('step1 stage1 dependency values','step1 stage1 dependencyValues')
 inferred=os.environ.get('CONTROL_INFER_COLLECTION')=='1'
 if inferred:objective=objective.replace('for each returned item in items','for each returned item').replace(' for up to 16 items','').replace('all local set to zero using item version as step1 stage1 local','all local set to zero except step1 stage1 local using item version')
 built=talk('Build hybrid workflow bulk-review to '+objective,ctx,1,catalog);assert built['answers']['status']=='hybrid-workflow-constructed',built.get('answer');definition=built['context']['discourse']['hybridWorkflowCatalog']['bulk-review']['body']['definition'];nodes=definition['body']['nodes'];assert [n['kind'] for n in nodes]==['read','foreach','native'];assert (nodes[1]['collectionPath'] is None if inferred else nodes[1]['collectionPath']=='/items') and nodes[1]['itemBindings'][0]['toPath']=='/step1/problem/stage1/local'
 if os.environ.get("CONTROL_PLAN_ONLY")=="1":
  p.stdin.close();p.wait();(out/"foreach-spaced-natural-plan-assessment.json").write_text(json.dumps({"originalOwnerObjective":objective,"actualNativeObjectivePlan":built["answers"]["candidate"]["nativeObjectivePlan"],"actualDefinitionDigest":definition["digest"]},indent=2));print("verified full natural qualified spaced field name and map/reduce plan");sys.exit(0)
 for count in (3,7):
  for i in range(count):
   name='native:bulk-'+str(i)
   if i>=3 or count==3:native_computation_skills.create(name,'Actual isolated item '+str(i),cap,0)
   if i%2==0:native_computation_skills.create(name,'Actual revised item '+str(i),cap,1 if i>=3 or count==3 else 2)
  run=talk('Run hybrid workflow bulk-review',built['context'],count);assert run['state']=='awaiting-action';state=call('start',definition=definition,requestId=run['plan']['request_id']);reads=[];iterations=0;restarted=False
  while state['state']!='completed':
   iterations+=1;assert iterations<1000,state.get('blocker')
   if state['state']=='awaiting-read':
    r={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};resp=client.post(prefix+'/read',headers=headers,json=r);assert resp.status_code==200,resp.text;receipt=resp.json();reads.append(receipt);state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
   else:
    if not restarted and state['checkpoint']['body'].get('foreachCursor',{} ) and state['checkpoint']['body']['foreachCursor']['body']['next']>=1:restart();restarted=True
    state=call('advance',checkpoint=state['checkpoint'])
  assert len(reads)==1 and restarted;actual=state['outputs'][nodes[1]['id']];items=reads[0]['payload']['items'];assert actual['itemCount']==len(items)==count
  if inferred:assert actual['collectionPath']=='/items' and actual['selectionEvidence']['selectionBasis']=='unique-compatible-actual-collection' and actual['selectionEvidence']['bindings'][0]['fromPath']=='/version'
  for record,item in zip(actual['records'],items):
   v=item['version'];expected={'step1':{'stage1':v+5,'stage2':v+8,'stage3':v+3},'step2':{'stage1':v+6,'stage2':v+11,'stage3':v+16}};assert record['results']==expected and record['execution']['executionEstablished'],(record,expected)
  expected_sum=sum(item['version']+16 for item in items);reduce_expected={'step1':{'stage1':expected_sum,'stage2':expected_sum+3,'stage3':expected_sum-2},'step2':{'stage1':expected_sum+1,'stage2':expected_sum+6,'stage3':expected_sum+11}};assert actual['projections']['reduction-input']==[item['version']+16 for item in items] and state['outputs']['reduce']==reduce_expected, (state['outputs']['reduce'],reduce_expected)
  (out/('foreach-presentation-fixture-'+str(count)+'.json')).write_text(json.dumps({'definition':definition,'execution':state,'actualNativeRunResult':run},indent=2))
  reports.append({'actualReducerResult':state['outputs']['reduce'],'independentReducerExpected':reduce_expected,'actualItemCount':count,'actualSourceReceipt':reads[0]['payloadSha256'],'actualCollectionDigest':actual['collectionDigest'],'actualExecutionRecords':actual['records'],'freshNativeProcessResumed':restarted,'oneSourceRead':len(reads)==1,'actualNativeWork':actual['totalNativeWork']})
 p.stdin.close();p.wait();summary={'originalOwnerObjective':objective,'userSuppliedGraph':False,'actualNativeObjectivePlan':built['answers']['candidate']['nativeObjectivePlan'],'sameIndependentDefinitionAcrossDifferentCardinalities':True,'collectionStructureInferredFromActualSource':inferred,'runs':reports,'physicalAndroidExecution':False,'externalEffectsAuthorized':False}
 (out/('foreach-inferred-objective-assessment.json' if inferred else 'foreach-objective-assessment.json')).write_text(json.dumps(summary,indent=2));print('verified natural bulk objective, actual source collection cardinality determines exact distinct native executions, fresh process resume and independent per-item oracle')
