"""Independent intervening question then exact earlier-reference self-repair."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def run(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def ask(text,lang='en',remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':lang,'objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  res=run(q);assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'language':lang,'state':d['state'],'answer':d['answer'],'status':(d.get('answers') or {}).get('status'),'meaning':d.get('meaning')},ensure_ascii=False),flush=True);return d
def source(text):return 'utterance:'+hashlib.sha256(text.encode()).hexdigest()
original='Does it serve Paris?'
side='Who owns Nova?'
repair='I meant Atlas.'
try:
 for q in('Atlas is a relay.','Nova is not a relay.','Atlas owns Nova.'):assert ask(q)['state']=='answered'
 pending=ask(original);assert pending['state']=='unresolved' and set(pending['blocker']['detail']['options'])=={'atlas','nova'}
 before=pending['context']['knowledge']['bases']
 v=ask(side);assert v['state']=='answered' and v['answer'] and 'omar' in v['answer'].lower(),v.get('answer')
 entries=v['context']['discourse']['openDiscourseQuestions'];assert [e['requestSource'] for e in entries]==[source(original)]
 assert v['context']['knowledge']['bases']==before
 v=ask(repair);assert v['state']=='answered' and v['answers']['status']=='supported',v.get('answer')
 c=v['meaning']['clarifiedBy'];assert c['value']=='atlas' and c['source']==source(original)
 assert c['evidenceReferenceSelection']['exactEarlierQuestion']==original and {source(repair),source(original)}<=set(c['referenceSources'])
 assert not v['context']['discourse'].get('openDiscourseQuestions') and v['context']['knowledge']['bases']==before
 print('PASS: independently answered intervening turn; exact earlier question resumed; no fact asserted.')
finally:p.stdin.close();p.wait()
