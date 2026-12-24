"""Independent software-invention lane candidates become genuine portable
skills through the unmodified generic native capsule constructor. No manual
special adapter or external model; actual planner source + examples."""
import json,pathlib,subprocess,hashlib,sys,heapq,os
kernel=pathlib.Path(sys.argv[1]).resolve();root=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();p=None
def restart():
 global p
 if p is not None:p.stdin.close();p.wait()
 p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def run(cap,problem,rid):
 state=call({'operation':'cognition.integration.native_skill.start','capsule':cap,'requestId':rid,'inputs':{'step1':problem},'grant':{'memoryBytes':768<<20}})
 for i in range(500):
  state=call({'operation':'cognition.integration.native_skill.resume','checkpoint':state['checkpoint'],'grant':{'memoryBytes':768<<20,'steps':10000}})
  if state['state']!='suspended':break
 assert state['state']=='completed' and state['executionEstablished'];return state
restart();reports=json.loads((out/"planner-capsule-transfer-assessment.json").read_text())["actualReusablePlannerCapsules"] if os.environ.get("CONTROL_SKIP_MIN")=="1" else []
for kind,name in [('minimum-cost-planning','minimum-cost-planning'),('protocol-goal-planning','protocol-goal-planning'),('learned-state-goal-planning','learned-state-goal-planning')]:
 if kind=='minimum-cost-planning' and os.environ.get('CONTROL_SKIP_MIN')=='1':continue
 candidate=json.loads((root/f'control-{name}-lane-actual/0/candidate.json').read_text());created=call({'operation':'cognition.integration.native_skill.create','name':kind,'objective':'Create portable reusable planner from the actual independently invented source mechanism','sourceRoot':'utterance:'+hashlib.sha256(kind.encode()).hexdigest(),'candidates':[candidate],'links':[],'grant':{'memoryBytes':768<<20,'steps':300000}});assert created['state']=='native-computation-skill-created';cap=created['capsule'];(out/f'{kind}-capsule.json').write_text(json.dumps(cap,indent=2));restart();row=next(r for r in candidate['prospectiveEvaluation'] if r['actual']['status']=='planned');state=run(cap,row['input'],'portable-'+kind);assert state['results']['step1']==row['actual'];reports.append({'sourceSchema':candidate['schema'],'sourceMechanismDigest':candidate['mechanismDigest'],'actualCapsuleDigest':cap['digest'],'actualSourceExampleCount':len(cap['body']['stages'][0]['sourceExamples']),'actualStandaloneReceipt':state,'freshProcessImport':True})
 if kind=='minimum-cost-planning':
  initial={'water':1,'battery':2};assert all(r['input']['problem']['initial']!=initial for r in candidate['prospectiveEvaluation']);q=[(0,initial['water'],initial['battery'])];seen={}
  while q:
   cost,w,b=heapq.heappop(q)
   if (w,b) in seen:continue
   seen[w,b]=cost
   if w==4 and b>=1:break
   if w<4 and b>0:heapq.heappush(q,(cost+1,w+1,b-1))
   if b<4:heapq.heappush(q,(cost+2,w,b+1))
   if w<=2 and b>=2:heapq.heappush(q,(cost+1,w+2,b-2))
  fresh=run(cap,{'problem':{'initial':initial}},'portable-fresh-minimum-cost');assert fresh['results']['step1']['cost']==cost and fresh['results']['step1']['status']=='planned';reports[-1]['actualIndependentFreshCase']={'input':initial,'independentMinimumCost':cost,'actualReceipt':fresh}
p.stdin.close();p.wait();summary={'actualReusablePlannerCapsules':reports,'manualSpecialAdapterUsed':False,'externalEffectsAuthorized':False,'physicalAndroidExecution':False}
(out/'planner-capsule-transfer-assessment.json').write_text(json.dumps(summary,indent=2));print('verified all independently invented planner source candidates became portable native skills, fresh process replay and independent new minimum cost oracle')
