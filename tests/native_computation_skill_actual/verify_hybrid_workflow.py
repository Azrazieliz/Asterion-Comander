"""Actual paired worker read -> independently generated native dataflow
computation -> dynamic second worker read, with resumable host handshake.
The fixture is isolated, not real owner authorization or physical Android."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();capsule=json.loads(pathlib.Path(sys.argv[2]).read_text());out=pathlib.Path(sys.argv[3]).resolve()
grant={'memoryBytes':768<<20,'steps':23,'work':23,'transitions':12}
p=None
def restart():
 global p
 if p is not None:p.stdin.close();p.wait()
 p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def call(op,**kwargs):
 res=raw({'operation':'cognition.integration.hybrid_workflow.'+op,'grant':grant,**kwargs});assert res['ok'],res.get('error');return res['result']
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456';os.environ['ASTERION_OWNER_APPROVAL_SECRET']='local-fixture-owner-approval-not-real-secret-123456'
 from asterion_remote import control_v2_routes,skill_studio,native_computation_skills
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
 for i in range(29):native_computation_skills.create('native:fixture-'+str(i),'Independent fixture artifact '+str(i),capsule,0)
 target='native:fixture-0';native_computation_skills.create(target,'Revised fixture target version two',capsule,1)
 catalog=client.get(prefix+'/capabilities',headers=headers).json();assert catalog['schema']=='asterion.control.integration-catalog/1'
 # Explicit dependency semantics, but service identities can be derived
 # from the clause and actual current capability catalog.
 inputs={'step1':{'problem':{'stage1':{'dependencyValues':[2,3]},'stage2':{'local':0,'dependencyValues':[4,1]},'stage3':{'local':0,'dependencyValues':[1,2]}}},'step2':{'problem':{'stage1':{'dependencyValues':[6,1]},'stage2':{'local':0,'dependencyValues':[2,1]},'stage3':{'local':0,'dependencyValues':[4,1]}}}}
 nodes=[{'id':'observe-version','kind':'read','objective':'Inspect an exact reusable skill definition version and revision identity','capability':'skills.inspect','inputs':{'skill_id':target}},{'id':'calculate-budget','kind':'native','capsule':capsule,'inputs':inputs},{'id':'list-budget','kind':'read','objective':'Discover reusable skills','capability':'skills.catalog','inputs':{}}]
 links=[{'fromNode':'observe-version','fromPath':'/version','toNode':'calculate-budget','toPath':'/step1/problem/stage1/local'},{'fromNode':'calculate-budget','fromPath':'/step2/stage3','toNode':'list-budget','toPath':'/limit'}]
 restart()
 built=call('compile',catalog=catalog,objective='Inspect the exact skill version, calculate a proportional resource budget with this portable skill, then list that number of reusable skills',nodes=nodes,links=links);assert built['state']=='hybrid-workflow-constructed';definition=built['definition']
 # Security: changed descriptor and illegal result-derived public URLs denied.
 bad=json.loads(json.dumps(catalog));bad['descriptors'][0]['description']+=' bad'
 assert not raw({'operation':'cognition.integration.hybrid_workflow.compile','grant':grant,'catalog':bad,'objective':'probe','nodes':nodes,'links':links})['ok']
 badnodes=[nodes[0],{'id':'public','kind':'read','capability':'crawler.capture','inputs':{}}];badlinks=[{'fromNode':'observe-version','fromPath':'/id','toNode':'public','toPath':'/url'}]
 assert not raw({'operation':'cognition.integration.hybrid_workflow.compile','grant':grant,'catalog':catalog,'objective':'unsafe dynamic public read','nodes':badnodes,'links':badlinks})['ok']
 assessments=[]
 for version in [2,3]:
  if version==3:native_computation_skills.create(target,'Revised fixture target version three',capsule,2)
  state=call('start',definition=definition,requestId='hybrid-live-'+str(version));actual_reads=[];grants=0;restarted=False;negative=False
  while state['state']!='completed':
   grants+=1;assert grants<100
   assert state['state'] in ('suspended','awaiting-read'),state
   if state['state']=='awaiting-read':
    plan=state['request'];request={k:plan[k] for k in ('capability','revision','request_id','inputs')}
    returned=client.post(prefix+'/read',headers=headers,json=request);assert returned.status_code==200,returned.text;receipt=returned.json();actual_reads.append({'plan':plan,'receipt':receipt})
    if not negative:
     forged={**receipt,'requestId':'forged-request-identity'};assert not raw({'operation':'cognition.integration.hybrid_workflow.advance','grant':grant,'checkpoint':state['checkpoint'],'observation':forged,'sourceRoot':'fixture:wrong'})['ok'];negative=True
    # Fresh process between native plan and actual host observation.
    if not restarted:restart();restarted=True
    state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
   else:state=call('advance',checkpoint=state['checkpoint'])
  # Independent arithmetic from actual first source value, not generated examples.
  expected_first={'stage1':version+5,'stage2':version+9,'stage3':version+6};expected_second={'stage1':version+12,'stage2':version+15,'stage3':version+20}
  expected_limit=version+20;outputs=state['outputs'];assert outputs['observe-version']['version']==version
  assert outputs['calculate-budget']=={'step1':expected_first,'step2':expected_second},outputs['calculate-budget']
  assert actual_reads[1]['plan']['inputs']=={'limit':expected_limit}
  assert len(outputs['list-budget']['items'])==expected_limit
  assert len(state['receipts'])==3 and state['totalNativeWork']>0
  assessments.append({'firstActualVersion':version,'independentExpectedNativeResults':{'step1':expected_first,'step2':expected_second},'actualDynamicLimit':expected_limit,'actualFinalItemCount':len(outputs['list-budget']['items']),'exactConnectorReadReceipts':actual_reads,'actualNativeExecutionReceipt':state['receipts'][1],'workflowReceiptDigest':hashlib.sha256(json.dumps(state,sort_keys=True).encode()).hexdigest(),'actualNativeWork':state['totalNativeWork'],'grants':grants,'freshProcessResumed':restarted,'mismatchedReceiptRejected':negative})
 p.stdin.close();p.wait()
 report={'workflowDigest':definition['digest'],'nodeKinds':[n['kind'] for n in definition['body']['nodes']],'links':links,'actualIndependentCases':assessments,'tamperedCatalogRejected':True,'derivedPublicEndpointRejected':True,'isolatedActualWorkerService':True,'physicalAndroidExecution':False,'externalEffectsAuthorized':False}
 (out/'hybrid-workflow-assessment.json').write_text(json.dumps(report,indent=2));print('verified actual read → native computation → dynamic read; live changing versions changed both native results and actual second read limits; process restart and receipt mismatch tested')
