"""Actual native conversation planning -> exact isolated worker approval -> fresh native processor.
The adapter is an independent test host, not a physical Android execution trace.
"""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve()
grant={'memoryBytes':768<<20,'steps':20000,'work':20000,'transitions':12}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def talk(text,ctx,t):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 for _ in range(500):
  d=call(q)
  if d['state'] not in ('suspended','in_progress'):return d
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 raise AssertionError('conversation did not settle')
d=talk('Register native skill portable-chain in Skill Studio',ctx,1);assert d['state']=='awaiting-action',d.get('answer');plan=d['plan'];assert plan['kind']=='native-computation-skill-registry-draft';assert plan['expected_version']==0
cap=plan['capsule'];checked=call({'operation':'cognition.integration.native_skill.inspect','capsule':cap});assert checked['state']=='valid-portable-native-computation-skill';assert checked['skillDigest']==cap['digest']
# New conversation, no original capsule catalog.
n=211;sa=[n-2,4];sb=[n+6,-1];sc=[1,n-3];ta=[n*2,-n];tb=[4,-2];tc=[n,5];x=7+n+sum(sa);y=x+max(sb);z=y-sum(sc);a=z+max(ta);b=a+sum(tb);c=b+sum(tc)
inputs={'step1':{'problem':{'stage1':{'local':7+n,'dependencyValues':sa},'stage2':{'local':0,'dependencyValues':sb},'stage3':{'local':0,'dependencyValues':sc}}},'step2':{'problem':{'stage1':{'dependencyValues':ta},'stage2':{'local':0,'dependencyValues':tb},'stage3':{'local':0,'dependencyValues':tc}}}}
expected={'step1':{'stage1':x,'stage2':y,'stage3':z},'step2':{'stage1':a,'stage2':b,'stage3':c}}
run=talk('Run registered native skill '+plan['skill_id']+' with '+json.dumps(inputs),{},2);assert run['state']=='awaiting-action',run.get('answer');rp=run['plan'];assert rp['kind']=='native-computation-skill-registry-run';assert rp['inputs']==inputs and rp['skill_id']==plan['skill_id']
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456';os.environ['ASTERION_OWNER_APPROVAL_SECRET']='local-fixture-owner-approval-not-real-secret-123456'
 from asterion_remote import control_v2_routes,skill_studio,windows_reverse_rpc
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence/native-skills'
 for path in ('/draft','/load-approved'):assert windows_reverse_rpc.allowed('POST',prefix+path) and not windows_reverse_rpc.allowed('GET',prefix+path)
 assert not windows_reverse_rpc.allowed('POST',prefix+'/approve') and not windows_reverse_rpc.allowed('POST',prefix+'/load')
 body={k:plan[k] for k in ('skill_id','description','capsule','expected_version')};draft=client.post(prefix+'/draft',headers=headers,json=body);assert draft.status_code==200,draft.text;draft=draft.json()
 identity={'skill_id':rp['skill_id'],'version':draft['version'],'revision':draft['sha256']};assert client.post(prefix+'/load-approved',headers=headers,json={**identity,'approval_ms':1}).status_code==403
 approval_route='/api/v1/v2/skills/'+identity['skill_id']+'/approve';approval=client.post(approval_route,headers={**headers,'X-Owner-Approval':os.environ['ASTERION_OWNER_APPROVAL_SECRET']},json={'sha256':identity['revision']});assert approval.status_code==200
 current=skill_studio.details(identity['skill_id']);loaded=client.post(prefix+'/load-approved',headers=headers,json={**identity,'approval_ms':current['approved_ms']}).json();assert loaded['exactApprovedPortableDefinitionObserved'] and loaded['capsule']==cap
 # Close the native process and run with only the exact remotely retrieved artifact.
 p.stdin.close();p.wait();p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 checked=call({'operation':'cognition.integration.native_skill.inspect','capsule':loaded['capsule']});assert checked['skillDigest']==current['definition']['nativeCapsuleDigest']
 state=call({'operation':'cognition.integration.native_skill.start','capsule':loaded['capsule'],'inputs':rp['inputs'],'requestId':rp['request_id'],'grant':grant})
 for _ in range(100):
  if state['state']!='suspended':break
  state=call({'operation':'cognition.integration.native_skill.resume','checkpoint':state['checkpoint'],'grant':grant})
 assert state['state']=='completed' and state['results']==expected and state['executionEstablished']
 p.stdin.close();p.wait();loaded.pop('capsule');(out/'registry-dialogue-assessment.json').write_text(json.dumps({'actualNativeRegistrationPlan':{k:v for k,v in plan.items() if k!='capsule'},'actualNativeFreshConversationPlan':rp,'actualWorkerDraft':draft,'actualWorkerApprovalReceipt':loaded,'actualFreshNativeProcessExecution':state,'independentExpected':expected,'unapprovedRunDenied':True,'pairedTransportAllowlistChecked':True,'isolatedApprovalOnly':True,'physicalAndroidExecution':False},indent=2));print('verified actual native registry dialogue plan, exact worker approval fixture, and fresh local native execution',flush=True)
