import json,pathlib,subprocess,hashlib,itertools,sys
kernel=pathlib.Path(sys.argv[1]).resolve();candidate=json.loads(pathlib.Path(sys.argv[2]).read_text());o=pathlib.Path(sys.argv[3]).resolve();o.mkdir(parents=True,exist_ok=True)
assert candidate['state']=='constraint-derived-mechanism-source-proposed';assert candidate['prospectiveEvaluation'] and all('actual' not in row for row in candidate['prospectiveEvaluation'])
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
created=call({'operation':'cognition.integration.native_skill.create','name':'instrument-constraint-solver','objective':'Create a portable reusable instrument constraint-solving native skill from the constructed source.','sourceRoot':'utterance:'+hashlib.sha256(b'portable solver skill').hexdigest(),'candidates':[candidate],'grant':{'memoryBytes':768<<20,'steps':5000000}})
assert created['state']=='native-computation-skill-created';assert created['actualCreationReplaySteps']>0;cap=created['capsule'];assert cap['body']['stages'][0]['sourceExamplesReplayed']==len(candidate['prospectiveEvaluation']);(o/'solver-capsule.json').write_text(json.dumps(cap,indent=2));print('constraint solver native source examples replayed',created['actualCreationReplaySteps'],flush=True)
p.stdin.close();p.wait();p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
relation=next(r['relationField'] for r in candidate['contract']['predicates'] if len(r.get('argumentBindings',[]))>2)
def independent(problem):
 ids=[v['id'] for v in problem['variables']];satisfying=[]
 for vals in itertools.product(*(v['domain'] for v in problem['variables'])):
  a=dict(zip(ids,vals))
  if all(a[r['id']]*r['gain']+r['offset']<=r['tolerance'] and a[r['id']]>=r['minimum'] for r in problem[relation]) and all(a[r['left']]!=a[r['right']] for r in problem['different']) and all(a[r['left']]==a[r['right']] for r in problem['same']):satisfying.append(a)
 return satisfying
base={'variables':[{'id':'beam','domain':[2,5,7]},{'id':'lens','domain':[1,5,9]},{'id':'cell','domain':[4,5,8]}],relation:[{'id':'beam','gain':3,'offset':1,'minimum':5,'tolerance':22},{'id':'lens','gain':2,'offset':3,'minimum':5,'tolerance':20},{'id':'cell','gain':4,'offset':-1,'minimum':4,'tolerance':24}],'different':[{'left':'lens','right':'cell'}],'same':[{'left':'beam','right':'lens'}]}
from copy import deepcopy
cases=[base,deepcopy(base),deepcopy(base)];cases[1][relation][2]['minimum']=8;cases[2]['same'].append({'left':'lens','right':'cell'})
rows=[]
for i,problem in enumerate(cases):
 expected=independent(problem);d=call({'operation':'cognition.integration.native_skill.start','capsule':cap,'requestId':'solver-case-'+str(i),'inputs':{'step1':{'problem':problem}},'grant':{'memoryBytes':768<<20}})
 for j in range(500):
  d=call({'operation':'cognition.integration.native_skill.resume','checkpoint':d['checkpoint'],'grant':{'steps':1000,'memoryBytes':768<<20}})
  if d['state']!='suspended':break
 assert d['state']=='completed';actual=d['results']['step1'];assert actual['ok']==bool(expected),(actual,expected)
 if expected:assert {r['id']:r['value'] for r in actual['assignment']} in expected
 else:assert actual['assignment']==[]
 rows.append({'input':problem,'independentlyEnumeratedSolutions':expected,'receipt':d});print('actual native constraint skill',i,actual,'independent solutions',len(expected),flush=True)
p.stdin.close();p.wait();(o/'solver-assessment.json').write_text(json.dumps({'actualCreationReplaySteps':created['actualCreationReplaySteps'],'actualReplayedCases':cap['body']['stages'][0]['sourceExamplesReplayed'],'freshProcessImport':True,'actualStandaloneConstraintCases':rows},indent=2))
