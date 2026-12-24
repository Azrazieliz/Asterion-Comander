import json,pathlib,subprocess,sys,hashlib
kernel=pathlib.Path(sys.argv[1]).resolve();a=json.loads(pathlib.Path(sys.argv[2]).read_text());b=json.loads(pathlib.Path(sys.argv[3]).read_text());out=pathlib.Path(sys.argv[4]);out.mkdir(exist_ok=True,parents=True)
assert a['sourceRoot']!=b['sourceRoot']
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
try:
 text='What visual evidence is relevant to ALPHA across these images?'
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,'reviewedSources':[a,b]}
 for _ in range(150):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 ans=d['answers'];assert d['state']=='answered' and ans['status']=='visual-context-evidence-answered',d.get('answer')
 assert set(ans['sourceRoots'])=={a['sourceRoot'],b['sourceRoot']} and not ans['worldTruthEstablished']
 original={f['id'] for source in (a,b) for f in source['facts']}
 assert ans['sourceCorrespondences'],ans
 for link in ans['sourceCorrespondences']:
  assert link['kind']=='cross-image-text-correspondence-not-identity' and len(link['witnesses'])>=6 and set(link['witnesses'])<=original
 assert any(any(edge['relation']=='inferred_grid_row_cell' for edge in row['evidencePath']) for row in ans['matchedRegions'])
 (out/'native-context-answer.json').write_text(json.dumps(d,indent=2));print(d['answer'],flush=True)
 print(json.dumps({'actualReviewedImages':2,'nativeGraphNodes':ans['graphNodeCount'],'nativeGraphLinks':ans['graphLinkCount'],'exactCrossImageCorrespondences':len(ans['sourceCorrespondences']),'worldTruthEstablished':False}),flush=True)
finally:
 p.stdin.close();p.wait()
