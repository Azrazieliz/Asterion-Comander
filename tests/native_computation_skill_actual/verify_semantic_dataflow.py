"""Meaning-to-field transfer against unfamiliar actual worker field names.
No fixed operation-specific mapping or external inference."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from unittest.mock import patch
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve();grant={'memoryBytes':768<<20,'steps':1000,'work':50000,'transitions':12};dialogue_grant={**grant,'transitions':20};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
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
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,intelligence_services as service
 records={'records':[{'revisionNumber':2,'serialNumber':101,'capacity':99},{'revisionNumber':4,'serialNumber':102,'capacity':85},{'revisionNumber':6,'serialNumber':103,'capacity':77}]};path=pathlib.Path(isolated)/'unfamiliar-actual-versions.json';path.write_text(json.dumps(records));invocations=[]
 def actual_read(args):invocations.append(1);return json.loads(path.read_text())
 extra=service.Service('fixture.inventory-history','Observe actual inventory history','Read actual inventory history records with each revision number, serial number and capacity. This is a read-only original source.', 'local-inventory','local-read',service.DeviceHealth,actual_read,{})
 with patch.object(service,'SERVICES',service.SERVICES+(extra,)),patch.object(service,'BY_ID',{**service.BY_ID,extra.ident:extra}):
  app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';catalog=client.get(prefix+'/capabilities',headers=headers).json();objective='Observe actual inventory history then for each returned item use native skill portable-chain with all dependency values set to [2,3] and all local set to zero except step1 stage1 local using item version number'
  built=talk('Build hybrid workflow inventory-meaning to '+objective,ctx,1,catalog);assert built['answers']['status']=='hybrid-workflow-constructed';definition=built['context']['discourse']['hybridWorkflowCatalog']['inventory-meaning']['body']['definition'];run=talk('Run hybrid workflow inventory-meaning',built['context'],2);state=call('start',definition=definition,requestId=run['plan']['request_id']);reads=[]
  for i in range(100):
   if state['state']=='completed':break
   if state['state']=='awaiting-read':
    r={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};assert r['capability']==extra.ident;resp=client.post(prefix+'/read',headers=headers,json=r);assert resp.status_code==200,resp.text;reads.append(resp.json());state=call('advance',checkpoint=state['checkpoint'],observation=reads[-1],sourceRoot='fixture:'+reads[-1]['requestId'])
   else:assert state['state']=='suspended',state;state=call('advance',checkpoint=state['checkpoint'])
  if state['state']!='completed':
   (out/'semantic-dataflow-unresolved.json').write_text(json.dumps({'state':state.get('state'),'blocker':state.get('blocker'),'checkpoint':state.get('checkpoint')},indent=2));raise AssertionError(state.get('blocker'))
  actual=state['outputs']['map'];chosen=actual['selectionEvidence']['bindings'][0];assert actual['itemCount']==3 and chosen['fromPath']=='/revisionNumber' and chosen['bindingOrigin']=='native-semantic-common-field-hypothesis' and not chosen['semanticEvidence']['independentSemanticEquivalenceEstablished'];assert [r['results']['step2']['stage3'] for r in actual['records']]==[18,20,22] and len(invocations)==1
 p.stdin.close();p.wait();(out/'semantic-dataflow-assessment.json').write_text(json.dumps({'originalOwnerObjective':objective,'actualSourceReceipt':reads[0]['payloadSha256'],'actualSemanticBinding':chosen,'actualSourceInvocations':len(invocations),'actualNativeResults':[r['results'] for r in actual['records']],'physicalAndroidExecution':False,'externalEffectsAuthorized':False},indent=2));print('verified unfamiliar actual field name grounded from native meaning hypothesis and same typed source computations, no manual mapping or external inference')
