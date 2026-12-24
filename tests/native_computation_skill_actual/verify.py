import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();parent=json.loads(pathlib.Path(sys.argv[2]).read_text());o=pathlib.Path(sys.argv[3]).resolve();o.mkdir(parents=True,exist_ok=True)
ctx=parent['context'];records=ctx['discourse']['originalConstructionProjectCatalog'];projects=[e['body'] for e in records[:2]]
grant={'memoryBytes':768<<20,'steps':17,'work':17,'transitions':12}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q,proc=p):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());return res

def ok(q,proc=p):
 res=invoke(q,proc);assert res['ok'],res.get('error');return res['result']
# Direct capsule creation from two independently invented original programs.
q={'operation':'cognition.integration.native_skill.create','name':'production-chain','objective':'Create a reusable native skill that feeds the first project stage 3 output into the second project stage 1 local input.','sourceRoot':'utterance:'+hashlib.sha256(b'portable skill source').hexdigest(),'candidates':projects,'links':[{'fromStage':'step1','fromPath':'/stage3','toStage':'step2','toPath':'/problem/stage1/local'}],'grant':{'memoryBytes':768<<20,'steps':100000}}
created=ok(q);assert created['state']=='native-computation-skill-created';cap=created['capsule'];(o/'capsule.json').write_text(json.dumps(cap,indent=2));assert cap['body']['links'][0]['producerShape']['kind']=='integer' and cap['body']['links'][0]['consumerShape']['kind']=='integer';assert cap['body']['externalInputShape']['fields']['step2']['fields']['problem']['fields']['stage1']['fields']['local']['kind']=='supplied-by-upstream'
# Explicitly stop and reopen the host: portable source is self-contained,
# independent of the original conversation or previous host process.
p.stdin.close();p.wait();p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
cap=json.loads((o/'capsule.json').read_text());inspected=ok({'operation':'cognition.integration.native_skill.inspect','capsule':cap},p);assert inspected['state']=='valid-portable-native-computation-skill'
# The projects have independently derived algorithms: sum of dependencies,
# maximum, difference, followed by max, sum, sum. Fresh inputs include
# negative, positive, and near-boundary values not in the original corpus.
from copy import deepcopy
def case(i):
 sa=[i-2,4];sb=[i+6,-1];sc=[1,i-3];ta=[i*2,-i];tb=[4,-2];tc=[i,5]
 a={'problem':{'stage1':{'local':7+i,'dependencyValues':sa},'stage2':{'local':0,'dependencyValues':sb},'stage3':{'local':0,'dependencyValues':sc}}}
 b={'problem':{'stage1':{'dependencyValues':ta},'stage2':{'local':0,'dependencyValues':tb},'stage3':{'local':0,'dependencyValues':tc}}}
 x1=7+i+sum(sa);x2=x1+max(sb);x3=x2-sum(sc);y1=x3+max(ta);y2=y1+sum(tb);y3=y2+sum(tc)
 return {'step1':a,'step2':b},{'step1':{'stage1':x1,'stage2':x2,'stage3':x3},'step2':{'stage1':y1,'stage2':y2,'stage3':y3}}

def run(req_id,inputs,proc=p):
 d=ok({'operation':'cognition.integration.native_skill.start','capsule':cap,'requestId':req_id,'inputs':inputs,'grant':grant},proc);assert d['state']=='suspended';count=0
 for j in range(500):
  q={'operation':'cognition.integration.native_skill.resume','checkpoint':d['checkpoint'],'grant':grant};d=ok(q,proc);count+=1
  if d['state']!='suspended':break
 assert d['state']=='completed',d;d['actualGrantCount']=count;return d
rows=[]
for i in [77,-32,1024,-888]:
 inputs,expected=case(i); d=run('req-'+str(i),inputs);assert d['results']==expected,(d['results'],expected);assert len(d['stageReceipts'])==2 and d['actualGrantCount']>1;assert len(set(x['inputDigest'] for x in d['stageReceipts']))==2;rows.append({'originalInput':inputs,'independentExpected':expected,'receipt':d})
 print('portable native skill actual run',i,d['results']['step2'],d['actualGrantCount'],flush=True)
# Tampered bytes and conflicting explicit input are rejected.
bad=deepcopy(cap);bad['body']['stages'][0]['program']['body']={'op':'const','value':999};assert not invoke({'operation':'cognition.integration.native_skill.inspect','capsule':bad},p)['ok']
inputs,_=case(77);inputs['step2']['problem']['stage1']['local']=10**8
d=ok({'operation':'cognition.integration.native_skill.start','capsule':cap,'requestId':'conflicting-port','inputs':inputs,'grant':grant},p);conflict=False
for _ in range(500):
 res=invoke({'operation':'cognition.integration.native_skill.resume','checkpoint':d['checkpoint'],'grant':grant},p)
 if not res['ok']:
  assert 'conflicting external value' in res.get('error',''),res;conflict=True;break
 d=res['result'];assert d['state']=='suspended',d
assert conflict
p.stdin.close();p.wait();report={'portableCapsuleDigest':cap['digest'],'freshProcessImport':True,'actualStandaloneRuns':rows,'tamperedProgramRejected':True,'conflictingExplicitInputRejected':True,'actualExternalEffectsAuthorized':False,'independentExpectedFormula':'four new inputs calculated by separately authored arithmetic oracle, not the prospective source samples'};(o/'assessment.json').write_text(json.dumps(report,indent=2));print('verified portable two-program native skill, 4 fresh cases, actual native resumptions, corrupted capsule and input conflict rejection',flush=True)
