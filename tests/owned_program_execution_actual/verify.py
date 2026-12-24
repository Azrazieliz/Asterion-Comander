import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();o=pathlib.Path(sys.argv[3]);o.mkdir(parents=True,exist_ok=True)
parent=json.loads(pathlib.Path(sys.argv[2]).read_text());ctx=parent['context'];catalog=ctx['discourse']['originalConstructionProjectCatalog'];assert len(catalog)==3
cases=[]
for i in [31,-17]:
 sa=[i-2,4];sb=[i+6,-1];sc=[1,i-3];ta=[i*2,-i];tb=[4,-2];tc=[i,5]
 x1=7+i+sum(sa);x2=x1+max(sb);x3=x2-sum(sc);y1=x3+max(ta);y2=y1+sum(tb);y3=y2+sum(tc)
 obj={'problem':{'source':{'problem':{'stage1':{'local':7+i,'dependencyValues':sa},'stage2':{'local':0,'dependencyValues':sb},'stage3':{'local':0,'dependencyValues':sc}}},'target':{'problem':{'stage1':{'local':8888,'dependencyValues':ta},'stage2':{'local':0,'dependencyValues':tb},'stage3':{'local':0,'dependencyValues':tc}}}}}
 expected={'upstream':{'stage1':x1,'stage2':x2,'stage3':x3},'downstream':{'stage1':y1,'stage2':y2,'stage3':y3}}
 cases.append((f'Run the third project with {json.dumps(obj)}',obj,expected,catalog[2]['body']['sourceRoot']))
 # First independent project, same newly authored source inputs.
 source=obj['problem']['source'];cases.append((f'Execute the first project with {json.dumps(source)}',source,expected['upstream'],catalog[0]['body']['sourceRoot']))
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for idx,(text,obj,expected,source) in enumerate(cases):
 grant={'memoryBytes':768<<20,'transitions':1,'work':11,'steps':16384};q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(idx)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 for j in range(150):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':{'memoryBytes':768<<20,'transitions':3,'work':47,'steps':16384}}
 a=d['answers'];print(json.dumps({'query':text,'state':d['state'],'answer':d['answer'],'status':a.get('status'),'continuations':j,'expected':expected,'actual':a.get('actualResult'),'receipt':a.get('nativeExecutionReceipt')}),flush=True)
 assert d['state']=='answered' and a['status']=='owned-program-executed' and a['actualResult']==expected and a['programSource']==source and a['newOriginalInput']==obj and a['actualExecutionEstablished'] and not a['externalEffectsAuthorized']
 assert j>0 and a['nativeExecutionReceipt']['totalSteps']>0
 (o/f'{idx}.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2))
p.stdin.close();p.wait()
