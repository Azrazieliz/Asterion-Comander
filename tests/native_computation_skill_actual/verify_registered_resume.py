"""Actual native conversation-resume plan consumes retained exact execution cursor.
Exact paired approval is checked by the independent fixture before each grant.
This exercises the actual native kernel and worker, not a physical Android device.
"""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();artifact=json.loads(pathlib.Path(sys.argv[2]).read_text());out=pathlib.Path(sys.argv[3]).resolve()
prior=json.loads((out/'registry-dialogue-assessment.json').read_text());rp=prior['actualNativeFreshConversationPlan'];id=rp['skill_id'];source='utterance:'+hashlib.sha256(b'actual registered native skill owner request').hexdigest()
grant={'memoryBytes':768<<20,'steps':17,'work':17,'transitions':12};dialogue_grant={**grant,'work':1000,'transitions':16}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def talk(text,ctx,t):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':dialogue_grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 for _ in range(500):
  d=call(q)
  if d['state'] not in ('suspended','in_progress'):return d
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':dialogue_grant}
 raise AssertionError('conversation did not settle')
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456';os.environ['ASTERION_OWNER_APPROVAL_SECRET']='local-fixture-owner-approval-not-real-secret-123456'
 from asterion_remote import control_v2_routes,skill_studio
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence/native-skills'
 draft=client.post(prefix+'/draft',headers=headers,json={'skill_id':id,'description':'Exact retained native capsule for continued computation','capsule':artifact,'expected_version':0}).json();identity={'skill_id':id,'version':draft['version'],'revision':draft['sha256']}
 assert client.post('/api/v1/v2/skills/'+id+'/approve',headers={**headers,'X-Owner-Approval':os.environ['ASTERION_OWNER_APPROVAL_SECRET']},json={'sha256':identity['revision']}).status_code==200
 approved=skill_studio.details(id);pin={**identity,'approval_ms':approved['approved_ms']};loaded=client.post(prefix+'/load-approved',headers=headers,json=pin).json();capsule=loaded.pop('capsule')
 state=call({'operation':'cognition.integration.native_skill.start','capsule':capsule,'inputs':rp['inputs'],'requestId':rp['request_id'],'grant':grant});state=call({'operation':'cognition.integration.native_skill.resume','checkpoint':state['checkpoint'],'grant':grant});assert state['state']=='suspended'
 original_cursor=state['checkpoint'];saved={'skillId':id,'requestId':rp['request_id'],'sourceRoot':source,'approvalReceipt':loaded,'checkpoint':original_cursor}
 unrelated=talk('What is 4 plus 7?',{'discourse':{'registeredNativeSkillContinuations':{id:saved}}},1)
 assert unrelated['context']['discourse']['registeredNativeSkillContinuations'][id]==saved
 plan=talk('Resume registered native skill '+id,unrelated['context'],2);assert plan['state']=='awaiting-action' and plan['plan']['retainedContinuation']==saved
 # A changed approval cannot resume the pinned checkpoint.
 assert client.post(prefix+'/load-approved',headers=headers,json={**pin,'approval_ms':pin['approval_ms']+1}).status_code==403
 p.stdin.close();p.wait();p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 grants=1
 while state['state']=='suspended':
  receipt=client.post(prefix+'/load-approved',headers=headers,json=pin).json();assert receipt['revision']==loaded['revision'] and receipt['approvalMs']==loaded['approvalMs'] and receipt['capsule']==capsule
  state=call({'operation':'cognition.integration.native_skill.resume','checkpoint':state['checkpoint'],'grant':grant});grants+=1;assert grants<100
 assert state['state']=='completed' and state['results']==prior['independentExpected']
 report={'actualNativeResumePlan':plan['plan']['kind'],'retainedCheckpointDigest':original_cursor['digest'],'freshNativeProcessContinued':True,'completedGrantCount':grants,'actualExecution':state,'ownerApprovalFixtureOnly':True,'changedApprovalRejected':True,'unrelatedTurnPreservedContinuation':True,'physicalAndroidExecution':False}
 (out/'registered-resume-assessment.json').write_text(json.dumps(report,indent=2));print('verified actual registered skill cursor continued across unrelated turn and fresh process, with exact approval rechecked')
p.stdin.close();p.wait()
