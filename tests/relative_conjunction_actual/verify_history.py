"""A grounded conversation reuses an older typed referent after an unrelated
turn, then changes its answer when a real earlier source is withdrawn."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context={};grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def source(text):return 'utterance:'+hashlib.sha256(('history-'+text).encode()).hexdigest()
def turn(text,remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':source(text),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context));print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'meaning':d['meaning'],'historyFrames':len((context['discourse'] or {}).get('groundedDiscourseHistory',[]))}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def ask(text,expected,target,remove=None):
 d=turn(text,remove);assert d['state']=='answered' or (not expected and d['state']=='unresolved' and d['answers']['status']=='unknown')
 assert d['answers']['status']==('supported' if expected else 'unknown')
 projection={v['var'] for a in d['meaning']['atoms'] for v in a['arguments'] if isinstance(v,dict) and 'var' in v};assert len(projection)==1
 key=projection.pop();assert {x['bindings'][key] for x in d['answers'].get('solutions',[]) if key in x['bindings']}==expected
 assert any(r['entity']==target and r['evidence']['mentionWitnesses'] and r['evidence']['classWitnesses'] for r in d['meaning']['groundedDiscourseReferences'])
 return d
try:
 for statement in ('Atlas is a device.','Mira owns Atlas.','Lyra is a service.','Ada owns Lyra.'):
  r=turn(statement);assert r['state']=='answered' and r['answers']['status']=='supported'
 assert len(context['discourse']['groundedDiscourseHistory'])>=4
 ask('Who owns that device?',{'mira'},'atlas')
 ask('Who owns that service?',{'ada'},'lyra')
 (args.output/'pre-retraction-context.json').write_text(json.dumps(context))
 ask('Who owns that device?',set(),'atlas',[source('Mira owns Atlas.')])
 assert not any(w['sources']==[source('Mira owns Atlas.')] for f in context['discourse']['groundedDiscourseHistory'] for a in f['atoms'] for w in a['witnesses'])
 print('PASS: independently grounded typed referent recalled after unrelated turn; query still resolves the referent after source withdrawal but no longer claims the withdrawn ownership relationship.')
finally:p.stdin.close();p.wait()
