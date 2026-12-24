import json,pathlib,subprocess,hashlib,sys
k=pathlib.Path(sys.argv[1]).resolve();e=json.loads(pathlib.Path(sys.argv[2]).read_text());o=pathlib.Path(sys.argv[3])
text='What visual evidence is relevant to SCORE in this image?'
q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':{'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384},'reviewedSources':[e]}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
try:
 for _ in range(150):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':q['grant']}
 a=d['answers'];assert a['status']=='visual-context-evidence-answered' and not a['worldTruthEstablished'],d.get('answer')
 witnesses=[]
 for item in a['matchedRegions']:
  for label in item['node']['labels']:
   if label['kind']=='source-lexical-visual-hypothesis' and label['value']=='SCORE':
    assert label['lexical_evidence']['originalLexicalSupport'] and not label['lexical_evidence']['candidateTextVerified']
    witnesses.append(label)
 assert witnesses,'source-backed lexical alternative lost in shared graph'
 (o/'native-lexical-dialogue.json').write_text(json.dumps(d,indent=2));print(d['answer'],flush=True);print('actual shared visual-lexical evidence witnesses',len(witnesses))
finally:p.stdin.close();p.wait()
