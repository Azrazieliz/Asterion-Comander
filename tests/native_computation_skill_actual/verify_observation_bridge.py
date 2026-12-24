import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();capsule=json.loads(pathlib.Path(sys.argv[2]).read_text());observation=json.loads(pathlib.Path(sys.argv[3]).read_text());out=pathlib.Path(sys.argv[4]).resolve();out.mkdir(parents=True,exist_ok=True)
assert observation['schema']=='asterion.control.integration-observation/1' and observation['capability']=='crawler.research' and observation['observedOnly'];assert hashlib.sha256(observation['payloadJson'].encode()).hexdigest()==observation['payloadSha256'];payload=json.loads(observation['payloadJson']);assert payload==observation['payload'];assert payload['captured']>=2 and len(payload['sources'])>payload['captured']
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'memoryBytes':768<<20,'steps':17}
def call(q,expected_ok=True):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok']==expected_ok,res.get('error');return res['result'] if expected_ok else res.get('error')
# The connector value is intentionally omitted from the user's external
# input. The bridge obtains it directly from the actual original payload.
inputs={'step1':{'problem':{'stage1':{'dependencyValues':[7,11]},'stage2':{'local':0,'dependencyValues':[3,-2]},'stage3':{'local':0,'dependencyValues':[5,1]}}},'step2':{'problem':{'stage1':{'dependencyValues':[4,8]},'stage2':{'local':0,'dependencyValues':[6,2]},'stage3':{'local':0,'dependencyValues':[9,3]}}}}
source_root='acquired:'+observation['payloadSha256'];observations=[{'sourceRoot':source_root,'receipt':observation}];bindings=[{'requestId':observation['requestId'],'payloadPath':'/captured','stageId':'step1','inputPath':'/problem/stage1/local'}]
q={'operation':'cognition.integration.native_skill.start_observed','capsule':capsule,'requestId':'observed-crawler-native-skill','inputs':inputs,'observations':observations,'observationBindings':bindings,'grant':grant}
d=call(q);receipt=d['observationBindingReceipt'];assert receipt['body']['bindings'][0]['originalReceiptSha256']==observation['payloadSha256'];assert receipt['body']['externalInputDigest']==d['checkpoint']['value']['externalInputDigest'];assert d['checkpoint']['value']['externalInputs']['step1']['problem']['stage1']['local']==payload['captured']
for i in range(500):
 d=call({'operation':'cognition.integration.native_skill.resume','checkpoint':d['checkpoint'],'grant':grant})
 if d['state']!='suspended':break
assert d['state']=='completed';assert d['externalInputDigest']==receipt['body']['externalInputDigest'];v=payload['captured'];a=v+18;b=a+3;c=b-6;x=c+8;y=x+8;z=y+12;expected={'step1':{'stage1':a,'stage2':b,'stage3':c},'step2':{'stage1':x,'stage2':y,'stage3':z}};assert d['results']==expected,(d['results'],expected)
# Contradictory copied raw value, forged payload and an internal dataflow
# target cannot generate an execution receipt.
from copy import deepcopy
bad=deepcopy(q);bad['inputs']['step1']['problem']['stage1']['local']=10**8;assert 'conflicts' in call(bad,False)
bad=deepcopy(q);bad['observations'][0]['receipt']['payloadJson']+=' ';assert 'exact read-only' in call(bad,False)
bad=deepcopy(q);bad['observationBindings'][0]['stageId']='step2';assert 'overlaps' in call(bad,False)
p.stdin.close();p.wait();report={'actualCrawlerObservationRequestId':observation['requestId'],'actualCapturedCount':payload['captured'],'originalReceiptSha256':observation['payloadSha256'],'actualBindingReceipt':receipt,'actualNativeExecution':d,'independentlyCalculatedExpected':expected,'tamperingRejected':True,'conflictingExplicitInputRejected':True,'overlappingInternalBindingRejected':True,'sourceTruthIndependentlyEstablished':False,'externalActionsAuthorized':False};(out/'observation-bridge-assessment.json').write_text(json.dumps(report,indent=2));print('verified actual crawler worker receipt -> typed native program input -> independent two-stage execution',d['results'],flush=True)
