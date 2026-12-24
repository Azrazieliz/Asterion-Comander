"""Actual dependency-derived branch frontier across device telemetry and
a separate worker source, native computation branches, and dynamic read.
Fixture preserves already-observed branch across interruption."""
import json,pathlib,subprocess,sys,tempfile,os
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();cap=json.loads(pathlib.Path(sys.argv[2]).read_text());out=pathlib.Path(sys.argv[3]).resolve()
grant={'memoryBytes':768<<20,'steps':23,'work':23,'transitions':12};p=None
def restart():
 global p
 if p is not None:p.stdin.close();p.wait()
 p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(op,**kwargs):
 p.stdin.write(json.dumps({'operation':'cognition.integration.hybrid_workflow.'+op,'grant':grant,**kwargs})+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def call(op,**kwargs):
 r=raw(op,**kwargs);assert r['ok'],r.get('error');return r['result']
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,native_computation_skills
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
 for i in range(25):native_computation_skills.create('native:branch-'+str(i),'Actual isolated branch fixture '+str(i),cap,0)
 target='native:branch-0';native_computation_skills.create(target,'Actual revision two',cap,1);catalog=client.get(prefix+'/capabilities',headers=headers).json()
 inputs={'step1':{'problem':{'stage1':{'dependencyValues':[2,3]},'stage2':{'local':0,'dependencyValues':[4,1]},'stage3':{'local':0,'dependencyValues':[1,2]}}},'step2':{'problem':{'stage1':{'dependencyValues':[6,1]},'stage2':{'local':0,'dependencyValues':[2,1]},'stage3':{'local':0,'dependencyValues':[4,1]}}}}
 # Deliberately shuffled consumer-before-producer order; dependency graph,
 # not submitted sequence, establishes both initial reads and the final join.
 nodes=[{'id':'list','kind':'read','capability':'skills.catalog','inputs':{},'after':['calc-health']},{'id':'calc-version','kind':'native','capsule':cap,'inputs':inputs},{'id':'health','kind':'read','capability':'device.health','inputs':{}},{'id':'calc-health','kind':'native','capsule':cap,'inputs':inputs},{'id':'version','kind':'read','capability':'skills.inspect','inputs':{'skill_id':target}}]
 links=[{'fromNode':'version','fromPath':'/version','toNode':'calc-version','toPath':'/step1/problem/stage1/local'},{'fromNode':'health','fromPath':'/memory/availableBytes','toNode':'calc-health','toPath':'/step1/problem/stage1/local'},{'fromNode':'calc-version','fromPath':'/step2/stage3','toNode':'list','toPath':'/limit'}]
 restart();d=call('compile',catalog=catalog,objective='Observe two independent sources, calculate their separate budgets, then list skills only after both computations settle',nodes=nodes,links=links);assert d['state']=='hybrid-workflow-constructed';defn=d['definition']
 levels=defn['body']['executionFrontiers'];assert set(levels[0])=={'health','version'} and set(levels[1])=={'calc-version','calc-health'} and levels[2]==['list'],levels
 cycle=[{**nodes[0]},nodes[1],nodes[2],nodes[3],{**nodes[4],'after':['list']}];assert not raw('compile',catalog=catalog,objective='cycle',nodes=cycle,links=links)['ok']
 state=call('start',definition=defn,requestId='hybrid-branch-recovery');state=call('advance',checkpoint=state['checkpoint']);assert state['state']=='awaiting-reads',state
 requests={r['request']['capability']:r['request'] for r in state['requests']};assert set(requests)=={'device.health','skills.inspect'}
 actual=[]
 def observe(plan):
  req={k:plan[k] for k in ('capability','revision','request_id','inputs')};res=client.post(prefix+'/read',headers=headers,json=req);assert res.status_code==200,res.text;receipt=res.json();actual.append({'request':req,'receipt':receipt});return {'receipt':receipt,'sourceRoot':'fixture:'+receipt['requestId']}
 # Deliver the second branch first; reconstruct cursor in a fresh native process.
 observed=observe(requests['skills.inspect']);state=call('advance',checkpoint=state['checkpoint'],observations=[observed]);assert state['state']=='awaiting-reads';assert len(state['requests'])==1 and state['requests'][0]['request']['capability']=='device.health'
 restart();state=call('advance',checkpoint=state['checkpoint']);assert state['state']=='awaiting-reads' and len(state['requests'])==1
 observed=observe(state['requests'][0]['request']);n=observed['receipt']['payload']['memory']['availableBytes'];state=call('advance',checkpoint=state['checkpoint'],observations=[observed])
 grants=0
 while state['state']!='completed':
  grants+=1;assert grants<100
  if state['state']=='awaiting-read':
   observed=observe(state['request']);assert state['request']['inputs']=={'limit':22};state=call('advance',checkpoint=state['checkpoint'],observation=observed['receipt'],sourceRoot=observed['sourceRoot'])
  else:state=call('advance',checkpoint=state['checkpoint'])
 def expected(x):return {'step1':{'stage1':x+5,'stage2':x+9,'stage3':x+6},'step2':{'stage1':x+12,'stage2':x+15,'stage3':x+20}}
 assert len(actual)==3 and state['outputs']['calc-version']==expected(2) and state['outputs']['calc-health']==expected(n) and len(state['outputs']['list']['items'])==22
 p.stdin.close();p.wait();report={'submittedNodeOrder':[x['id'] for x in nodes],'independentlyDerivedDependencyFrontiers':levels,'actualReadReceipts':actual,'actualNativeExecutionReceipts':[r for r in state['receipts'] if r['kind']=='native'],'finalActualItemCount':22,'completedIndependentBranchWasNotRepeated':True,'freshProcessRecovery':True,'cycleRejected':True,'actualNativeWork':state['totalNativeWork'],'physicalAndroidExecution':False,'externalEffectsAuthorized':False}
 (out/'hybrid-branch-scheduler-assessment.json').write_text(json.dumps(report,indent=2));print('verified dependency-derived branches, out-of-order actual observations, no repeated completed read after process restart, and joined downstream worker result')
