import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();o=pathlib.Path(sys.argv[2]);o.mkdir(parents=True,exist_ok=True);context={}
requests=['Mira delivered a letter to Leon in Paris.','Mira delivered a radio to Omar in Lyon.','Ada delivered a parcel to Omar in Bristol.','Compare the reported events involving Mira.','What do the reported events have in common?','Summarize the events involving Omar.']
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for idx,text in enumerate(requests):
 grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384};q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(idx)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for i in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];a=d['answers'];
 if idx==2:(o/'actual-assertions-context.json').write_text(json.dumps(context));
 (o/f'{idx}.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2));print(json.dumps({'text':text,'answer':d['answer'],'state':d['state'],'status':a.get('status') if isinstance(a,dict) else None,'blocker':d['blocker'],'events':len(a.get('events',[])) if isinstance(a,dict) else 0}),flush=True)
 assert d['state']=='answered'
 if idx<3:assert d['meaning']['openEventFrame']['predicate']=='deliver'
 if idx>=3:assert a['status']=='attributed-event-comparison' and a['sourceTruthIndependentlyEstablished']==False
 if idx==3:
  assert len(a['events'])==2 and {r['value'] for r in a['sharedRoles']}=={'mira','deliver'};assert {'object','oblique:to','oblique:in'}<={v['role'] for v in a['differingRoles']}
 if idx==4:assert len(a['events'])==3 and any(r['value']=='deliver' for r in a['sharedRoles'])
 if idx==5:assert len(a['events'])==2 and all('Omar' in row['statement'] for row in a['events'])
p.stdin.close();p.wait()
