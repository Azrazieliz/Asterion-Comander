"""Actual connector receipt shape adaptation in general hybrid graph.
Owner opts into exact field/type relocation. No new read or service authority."""
import json,pathlib,subprocess,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();cap=json.loads(pathlib.Path(sys.argv[2]).read_text());out=pathlib.Path(sys.argv[3]).resolve()
grant={'memoryBytes':768<<20,'steps':23,'work':23,'transitions':12};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(op,**kwargs):
 p.stdin.write(json.dumps({'operation':'cognition.integration.hybrid_workflow.'+op,'grant':grant,**kwargs})+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def call(op,**kwargs):
 r=raw(op,**kwargs);assert r['ok'],r.get('error');return r['result']
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,native_computation_skills
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
 for i in range(25):native_computation_skills.create('native:adaptive-'+str(i),'Actual isolated fixture '+str(i),cap,0)
 target='native:adaptive-0';native_computation_skills.create(target,'Actual revision two',cap,1);catalog=client.get(prefix+'/capabilities',headers=headers).json()
 inputs={'step1':{'problem':{'stage1':{'dependencyValues':[2,3]},'stage2':{'local':0,'dependencyValues':[4,1]},'stage3':{'local':0,'dependencyValues':[1,2]}}},'step2':{'problem':{'stage1':{'dependencyValues':[6,1]},'stage2':{'local':0,'dependencyValues':[2,1]},'stage3':{'local':0,'dependencyValues':[4,1]}}}}
 nodes=[{'id':'observe','kind':'read','capability':'skills.inspect','inputs':{'skill_id':target}},{'id':'calculate','kind':'native','capsule':cap,'inputs':inputs},{'id':'list','kind':'read','capability':'skills.catalog','inputs':{}}]
 # The declared producer path follows an unavailable earlier envelope shape.
 # Owner opted into finding the same exact named field in actual read output.
 links=[{'fromNode':'observe','fromPath':'/metadata/version','toNode':'calculate','toPath':'/step1/problem/stage1/local','bindingPolicy':'unique-same-field-type'},{'fromNode':'calculate','fromPath':'/step2/stage3','toNode':'list','toPath':'/limit'}]
 d=call('compile',catalog=catalog,objective='Read current skill version from the actual result even if the exact named field moved to a different envelope',nodes=nodes,links=links);defn=d['definition']
 def initial(definition,run):
  state=call('start',definition=definition,requestId=run);state=call('advance',checkpoint=state['checkpoint']);assert state['state']=='awaiting-read';return state
 def observe(state):
  plan={k:state['request'][k] for k in ('capability','revision','request_id','inputs')};resp=client.post(prefix+'/read',headers=headers,json=plan);assert resp.status_code==200;receipt=resp.json()
  return call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId']),receipt
 state=initial(defn,'adaptive-native-relocation');state,receipt=observe(state);assert receipt['payload']['version']==2 and 'metadata' not in receipt['payload']
 grants=0;reads=1
 while state['state']!='completed':
  grants+=1;assert grants<100
  if state['state']=='awaiting-read':state,second=observe(state);reads+=1
  else:state=call('advance',checkpoint=state['checkpoint'])
 assert reads==2 and len(state['outputs']['list']['items'])==22
 assert state['outputs']['calculate']=={'step1':{'stage1':7,'stage2':11,'stage3':8},'step2':{'stage1':14,'stage2':17,'stage3':22}}
 witness=state['receipts'][1]['resultBindings'][0];assert witness['expectedPath']=='/metadata/version' and witness['actualPath']=='/version' and witness['bindingOrigin']=='unique-compatible-observed-field-relocation' and not witness['additionalInvocationAuthorized']
 # Same real output cannot adapt without explicit policy.
 strict=[{k:v for k,v in links[0].items() if k!='bindingPolicy'},links[1]]
 strict_def=call('compile',catalog=catalog,objective='Strict field reference',nodes=nodes,links=strict)['definition'];strict_state,_=observe(initial(strict_def,'adaptive-strict-negative'));denied=raw('advance',checkpoint=strict_state['checkpoint']);assert not denied['ok']
 # Actual catalog returns multiple distinct rows with the same exact field;
 # a location cannot be invented instead of asking for a unique source.
 ambiguous_nodes=[{'id':'observe','kind':'read','capability':'skills.catalog','inputs':{'limit':5}},nodes[1],nodes[2]]
 ambiguous_def=call('compile',catalog=catalog,objective='Ambiguous field relocation negative',nodes=ambiguous_nodes,links=links)['definition'];ambiguous_state,ambiguous_receipt=observe(initial(ambiguous_def,'adaptive-ambiguous-negative'));assert len(ambiguous_receipt['payload']['items'])==5;denied=raw('advance',checkpoint=ambiguous_state['checkpoint']);assert not denied['ok'] and 'unique field identity' in denied.get('error','')
 p.stdin.close();p.wait();report={'actualReadReceipt':receipt,'actualRelocatedBindingWitness':witness,'actualNativeExecutionReceipt':state['receipts'][1],'actualFinalReadReceipt':second,'actualFinalItemCount':22,'noAdditionalReadForAdaptation':reads==2,'withoutOptInRejected':True,'actualMultipleCompatibleFieldsRejected':True,'physicalAndroidExecution':False,'externalEffectsAuthorized':False}
 (out/'adaptive-hybrid-binding-assessment.json').write_text(json.dumps(report,indent=2));print('verified unique actual read-field relocation, native result, dynamic worker read, ambiguity and no-opt-in rejection')
