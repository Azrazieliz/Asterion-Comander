"""Actual live worker evidence contributes to a draft against a currently
advertised signed partner fixture. No external provider is invoked.
Actual approval UI/device invocation intentionally outside this host test."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve();grant={'memoryBytes':768<<20,'steps':1000,'work':50000,'transitions':12};dialogue_grant={**grant,'transitions':20};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(q,success=True):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok']==success,res.get('error');return res['result'] if success else res['error']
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
 from asterion_remote import control_v2_routes
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';worker=client.get(prefix+'/capabilities',headers=headers).json();rev='a'*64
 partner={'package':'org.fixture.telemetry','name':'Telemetry notebook','authorityRevision':rev,'ownerApproved':True,'actions':[{'name':'add-note','intent':'Create a reviewed telemetry note','module':'notebook'}]};catalog=raw({'operation':'cognition.integration.catalog.compose','worker':worker,'partners':[partner]});descriptor=next(r for r in catalog['descriptors'] if r['id']=='partner:org.fixture.telemetry:add-note')
 objective='Observe paired computer resource health then prepare a reviewed action draft for telemetry notebook add-note with payload '+json.dumps({'body':'Actual device health observation','availableBytes':{'$observed':{'node':'observe','path':'/memory/availableBytes'}}})
 built=talk('Build hybrid workflow telemetry-note to '+objective,ctx,1,catalog);assert built['answers']['status']=='hybrid-workflow-constructed',built.get('answer');definition=built['context']['discourse']['hybridWorkflowCatalog']['telemetry-note']['body']['definition'];nodes=definition['body']['nodes'];assert [n['kind'] for n in nodes]==['read','reviewed-proposal'];assert nodes[1]['descriptor']['id']==descriptor['id']
 run=talk('Run hybrid workflow telemetry-note',built['context'],2);assert run['state']=='awaiting-action';state=call('start',definition=definition,requestId=run['plan']['request_id']);reads=[];iterations=0
 while state['state']!='completed':
  iterations+=1;assert iterations<40,state.get('blocker')
  if state['state']=='awaiting-read':
   request={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};assert request['capability']=='device.health';resp=client.post(prefix+'/read',headers=headers,json=request);assert resp.status_code==200,resp.text;receipt=resp.json();reads.append(receipt);state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
  else:state=call('advance',checkpoint=state['checkpoint'])
 proposal=state['outputs'][nodes[-1]['id']];body=proposal['body'];assert len(reads)==1 and body['state']=='owner-review-required' and not body['providerInvoked'] and not body['worldEffectsExecuted'] and not body['externalEffectsAuthorized'];assert body['signedAction']['payload']['availableBytes']==reads[0]['payload']['memory']['availableBytes'];assert body['signedAction']['expected_authority_revision']==rev and body['argumentWitnesses'][0]['sourcePath']=='/memory/availableBytes';assert body['ownerPayloadApprovalRequired'] and body['separateSingleUseActionReviewRequired']
 (out/'reviewed-proposal-presentation-fixture.json').write_text(json.dumps({'definition':definition,'execution':state,'actualNativeRunResult':run},indent=2))
 # The host retains only a verified exact draft and the original workflow digest.
 retained=run['context'];retained['discourse']['hybridReviewedDrafts']={'telemetry-note':{'draft':proposal,'workflowDigest':definition['digest'],'sourceRoot':run['plan']['originalSource'],'requestId':run['plan']['request_id']}}
 review=talk('Review hybrid draft telemetry-note '+proposal['digest'],retained,3,catalog);assert review['state']=='awaiting-action' and review['plan']['kind']=='signed-action' and review['plan']['payload']==body['signedAction']['payload'] and review['plan']['reviewDraftDigest']==proposal['digest'];assert review['meaning']['hostAuthorityGranted']==False
 changed=raw({'operation':'cognition.integration.catalog.compose','worker':worker,'partners':[{**partner,'authorityRevision':'b'*64}]});denied=talk('Review hybrid draft telemetry-note '+proposal['digest'],retained,4,changed);assert denied['state']!='awaiting-action',denied
 p.stdin.close();p.wait();summary={'originalOwnerObjective':objective,'userSuppliedGraph':False,'actualDerivedPlan':built['answers']['candidate']['nativeObjectivePlan'],'actualWorkerObservationSha256':reads[0]['payloadSha256'],'actualReviewDraft':proposal,'actualSourceValueMatches':True,'providerInvoked':False,'laterExplicitDigestApprovedOnlyReview':True,'changedSignerRejected':True,'signedPartnerAdvertisementFixtureOnly':True,'physicalAndroidExecution':False}
 (out/'reviewed-action-draft-assessment.json').write_text(json.dumps(summary,indent=2));print('verified natural goal derives exact actual source field into signer-bound review draft, no provider invocation or action authority')
