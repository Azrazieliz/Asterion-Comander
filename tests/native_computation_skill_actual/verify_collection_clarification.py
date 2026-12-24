"""An unfamiliar actual read-only worker descriptor exposes ambiguous
collections. Exact owner clarification resumes the retained read without
additional provider invocation; separate semantic field inference fixture."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from unittest.mock import patch
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve();cap=ctx['discourse']['nativeComputationSkillCatalog']['portable-chain'];grant={'memoryBytes':768<<20,'steps':1000,'work':50000,'transitions':12};dialogue_grant={**grant,'transitions':20};p=None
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
 from asterion_remote import control_v2_routes,intelligence_services as service
 records={'approvedRoster':[{'version':2},{'version':4}], 'pendingRoster':[{'version':3},{'version':5},{'version':7}]};path=pathlib.Path(isolated)/'unfamiliar-rosters.json';path.write_text(json.dumps(records));invocations=[]
 def actual_read(args):invocations.append(1);return json.loads(path.read_text())
 extra=service.Service('fixture.rosters','Observe actual inventory rosters','Read the paired inventory rosters, actual approved roster records and pending roster records with each current version.', 'local-inventory','local-read',service.DeviceHealth,actual_read,{})
 with patch.object(service,'SERVICES',service.SERVICES+(extra,)),patch.object(service,'BY_ID',{**service.BY_ID,extra.ident:extra}):
  app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';catalog=client.get(prefix+'/capabilities',headers=headers).json();objective='Observe actual inventory rosters then for every returned item use native skill portable-chain with all dependency values set to [2,3] and all local set to zero except step1 stage1 local using item version'
  built=talk('Build hybrid workflow roster-task to '+objective,ctx,1,catalog);assert built['answers']['status']=='hybrid-workflow-constructed';definition=built['context']['discourse']['hybridWorkflowCatalog']['roster-task']['body']['definition'];run=talk('Run hybrid workflow roster-task',built['context'],2);state=call('start',definition=definition,requestId=run['plan']['request_id']);reads=[]
  for i in range(20):
   if state.get('blocker',{} ) and state['blocker'].get('kind')=='owner-collection-clarification':break
   if state['state']=='awaiting-read':
    r={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};assert r['capability']==extra.ident;resp=client.post(prefix+'/read',headers=headers,json=r);assert resp.status_code==200,resp.text;reads.append(resp.json());state=call('advance',checkpoint=state['checkpoint'],observation=reads[-1],sourceRoot='fixture:'+reads[-1]['requestId'])
   else:state=call('advance',checkpoint=state['checkpoint'])
  assert state['state']=='suspended' and set(state['blocker']['candidatePaths'])=={'/approvedRoster','/pendingRoster'} and len(invocations)==1
  retained=run['context'];retained['discourse']['hybridWorkflowContinuations']={'roster-task':{'workflowDigest':definition['digest'],'requestId':run['plan']['request_id'],'sourceRoot':run['plan']['originalSource'],'checkpoint':state['checkpoint']}}
  restart();resume=talk('Resume hybrid workflow roster-task using collection /pendingRoster',retained,3,catalog);assert resume['state']=='awaiting-action' and resume['plan']['collectionClarification']['collectionPath']=='/pendingRoster';state=call('advance',checkpoint=state['checkpoint'],collectionClarification=resume['plan']['collectionClarification'])
  for i in range(100):
   if state['state']=='completed':break
   assert state['state']=='suspended',state;state=call('advance',checkpoint=state['checkpoint'])
  actual=state['outputs']['map'];assert actual['itemCount']==3 and actual['collectionPath']=='/pendingRoster' and len(invocations)==1 and actual['selectionEvidence']['ownerClarificationEvidence']['collectionPath']=='/pendingRoster';assert [r['results']['step2']['stage3'] for r in actual['records']]==[19,21,23]
  reports.append({'actualOriginalSourceReceipt':reads[0]['payloadSha256'],'actualOwnerClarification':resume['plan']['collectionClarification'],'actualResultCount':actual['itemCount'],'actualCollectionPath':actual['collectionPath'],'actualNativeResults':[r['results'] for r in actual['records']],'actualSourceInvocations':len(invocations),'freshProcessResumed':True})
 p.stdin.close();p.wait();(out/'collection-clarification-assessment.json').write_text(json.dumps({'actualUnfamiliarServiceFixture':True,'runs':reports,'externalEffectsAuthorized':False,'physicalAndroidExecution':False},indent=2));print('verified actual unfamiliar ambiguous collection source retained across explicit later owner clarification, no repeated provider read, all actual source computations match independent oracle')
