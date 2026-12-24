import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['context'];o=pathlib.Path(sys.argv[3]).resolve();o.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
grant={'memoryBytes':768<<20,'steps':31,'work':31,'transitions':12}
def talk(text,ctx,t):
 req_id='utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest()
 q={'operation':'cognition.interact','text':text,'sourceId':req_id,'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 for i in range(500):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 assert d['state']=='answered',d.get('blocker');print(text[:80],d['answer'][:160],d['answers'].get('status'),flush=True);return d
create=talk('Create native skill portable-chain from the first project and the second project linking step1:/stage3 to step2:/problem/stage1/local',ctx,1)
a=create['answers'];assert a['status']=='original-native-source-constructed' and a['candidate']['schema']=='asterion.control.portable-native-skill-source/1';capsule=a['candidate']['capsule'];assert capsule['digest']==create['context']['discourse']['nativeComputationSkillCatalog']['portable-chain']['digest']
# An unrelated ordinary conversation turn must preserve the reusable skill.
other=talk('What is 4 plus 7?',create['context'],2)
assert 'portable-chain' in other['context']['discourse']['nativeComputationSkillCatalog']
# Fresh cases computed independently of source. Use one positive and one negative.
runs=[]
for j,n in enumerate([99,-87],3):
 sa=[n-2,4];sb=[n+6,-1];sc=[1,n-3];ta=[n*2,-n];tb=[4,-2];tc=[n,5];x=7+n+sum(sa);y=x+max(sb);z=y-sum(sc);a=z+max(ta);b=a+sum(tb);c=b+sum(tc)
 obj={'step1':{'problem':{'stage1':{'local':7+n,'dependencyValues':sa},'stage2':{'local':0,'dependencyValues':sb},'stage3':{'local':0,'dependencyValues':sc}}},'step2':{'problem':{'stage1':{'dependencyValues':ta},'stage2':{'local':0,'dependencyValues':tb},'stage3':{'local':0,'dependencyValues':tc}}}}
 expected={'step1':{'stage1':x,'stage2':y,'stage3':z},'step2':{'stage1':a,'stage2':b,'stage3':c}}
 d=talk('Run native skill portable-chain with '+json.dumps(obj),other['context'],j);assert d['answers']['status']=='native-computation-skill-executed' and d['answers']['execution']['results']==expected;runs.append({'expected':expected,'result':d,'input':obj})
p.stdin.close();p.wait();(o/'dialogue-assessment.json').write_text(json.dumps({'created':create,'unrelatedTurnRetained':True,'runs':runs},indent=2));print('verified genuine skill creation and fresh execution through normal conversation',flush=True)
