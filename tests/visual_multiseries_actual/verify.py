import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();o=pathlib.Path(sys.argv[2]);evidence=json.loads((o/'evidence.json').read_text());queries=['Where do the line series cross?','Compare the trends of the line series.','Which line series finishes highest?']
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for idx,text in enumerate(queries):
 grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384};q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(idx)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,'reviewedSources':[evidence]}
 for i in range(150):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 a=d['answers'];print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':a.get('status') if isinstance(a,dict) else None,'crossings':len(a.get('orderReversals',[])) if isinstance(a,dict) else 0}),flush=True);(o/f'query-{idx}.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2));assert d['state']=='answered' and a['status']=='visual-trajectory-comparison' and a['sourceRoot']==evidence['sourceRoot'] and not a['worldTruthEstablished'];assert len(a['series'])==3 and len(a['orderReversals'])==3
 assert a['series'][0]['risingIntervals']==4 and a['series'][1]['fallingIntervals']==4 and a['series'][2]['risingIntervals']>0 and a['series'][2]['fallingIntervals']>0
 if idx==2:assert 'series 1, then series 3, then series 2' in d['answer']
p.stdin.close();p.wait()
