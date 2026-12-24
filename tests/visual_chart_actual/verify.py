import json,pathlib,subprocess,hashlib,sys
o=pathlib.Path(sys.argv[2]);kernel=pathlib.Path(sys.argv[1]).resolve();evidence=json.loads((o/'evidence.json').read_text())
queries=['Which bar has the highest value?','What is the average bar value?','What is the chart trend?','What is the value of bar 1?','What is the difference between bar 1 and bar 3?']
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for idx,text in enumerate(queries):
 grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384};q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(idx)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,'reviewedSources':[evidence]}
 for i in range(150):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 a=d.get('answers',{});(o/f'query-{idx}.json').write_text(json.dumps({'answer':d['answer'],'answers':a,'state':d['state']},indent=2)); print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'chart':a}),flush=True)
 assert d['state']=='answered' and a['status']=='source-chart-estimate' and a['sourceRoot']==evidence['sourceRoot'] and not a['worldTruthEstablished'];assert len(a['axisCalibration']['sourceTickWitnesses'])>=3
 assert all(abs(m['estimatedValue']-v)<1 for m,v in zip(a['marks'],[60,80,100,70]))
p.stdin.close();p.wait()
