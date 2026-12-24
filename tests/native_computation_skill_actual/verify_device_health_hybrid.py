"""Actual existing local-host telemetry through the paired worker service.
No production owner machine, arbitrary device address, or mutation."""
import os,json,pathlib,subprocess,sys
from fastapi import FastAPI
from fastapi.testclient import TestClient
os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
from asterion_remote import control_v2_routes
app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
catalog=client.get(prefix+'/capabilities',headers=headers).json();desc=next(d for d in catalog['descriptors'] if d['id']=='device.health');print(desc['revision'],flush=True)
cap=json.loads(pathlib.Path(sys.argv[2]).read_text());g={'memoryBytes':768<<20,'steps':1000,'work':1000,'transitions':12}
p=subprocess.Popen([sys.argv[1],'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(op,**fields):
 q={'operation':'cognition.integration.hybrid_workflow.'+op,'grant':g,**fields};p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');return r['result']
inputs={'step1':{'problem':{'stage1':{'dependencyValues':[2,3]},'stage2':{'local':0,'dependencyValues':[4,1]},'stage3':{'local':0,'dependencyValues':[1,2]}}},'step2':{'problem':{'stage1':{'dependencyValues':[6,1]},'stage2':{'local':0,'dependencyValues':[2,1]},'stage3':{'local':0,'dependencyValues':[4,1]}}}}
nodes=[{'id':'health','kind':'read','capability':'device.health','inputs':{}},{'id':'compute','kind':'native','capsule':cap,'inputs':inputs}];links=[{'fromNode':'health','fromPath':'/memory/availableBytes','toNode':'compute','toPath':'/step1/problem/stage1/local'}]
d=call('compile',catalog=catalog,objective='Observe actual available memory bytes then apply our resource allocation computation',nodes=nodes,links=links);assert d['state']=='hybrid-workflow-constructed';d=call('start',definition=d['definition'],requestId='hybrid-live-device-health')
d=call('advance',checkpoint=d['checkpoint']);assert d['state']=='awaiting-read';req={k:d['request'][k] for k in ('capability','revision','request_id','inputs')}
assert client.post(prefix+'/read',json=req).status_code==401
bad=client.post(prefix+'/read',headers=headers,json={**req,'inputs':{'device':'unknown'}});assert bad.status_code==422
actual=client.post(prefix+'/read',headers=headers,json=req);assert actual.status_code==200,actual.text;receipt=actual.json();health=receipt['payload'];assert 'host' not in health and 'os' not in health and 'disks' not in health and 'mount' not in receipt['payloadJson'];n=health['memory']['availableBytes'];assert type(n)==int and n>0
d=call('advance',checkpoint=d['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
for i in range(50):
 if d['state']=='completed':break
 d=call('advance',checkpoint=d['checkpoint'])
assert d['state']=='completed' and d['outputs']['compute']=={'step1':{'stage1':n+5,'stage2':n+9,'stage3':n+6},'step2':{'stage1':n+12,'stage2':n+15,'stage3':n+20}}
p.stdin.close();p.wait();report={'actualWorkerTelemetryReceipt':receipt,'actualNativeExecution':d['receipts'][1],'independentExpected':{'step1':{'stage1':n+5,'stage2':n+9,'stage3':n+6},'step2':{'stage1':n+12,'stage2':n+15,'stage3':n+20}},'unauthenticatedReadRejected':True,'arbitraryDeviceRejected':True,'rawHostIdentifiersOmitted':True,'workerFixtureHostOnly':True,'externalEffectsAuthorized':False}
pathlib.Path(sys.argv[3],'device-health-hybrid-assessment.json').write_text(json.dumps(report,indent=2));print('actual local host available memory measurement entered actual native workflow, correct independent result',flush=True)
