"""A historical typed referent in an explicit correction retains the
references that established its identity, and source deletion withdraws
the dependent correction without affecting unrelated assertions."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context={};grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def source(text):return 'utterance:'+hashlib.sha256(('history-correction-'+text).encode()).hexdigest()
def turn(text,remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':source(text),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'meaning':d['meaning']}),flush=True)
 return d
def query(text,expected,remove=None):
 d=turn(text,remove);assert (d['answers'] or {}).get('status')==('supported' if expected else 'unknown')
 values={v for x in d['answers'].get('solutions',[]) for v in x['bindings'].values()};assert values==expected
 return d
try:
 for text in ('Atlas is a device.','Atlas uses Orion.','Lyra is a service.','Ada owns Lyra.'):
  d=turn(text);assert d['state']=='answered' and d['answers']['status']=='supported'
 correction='Actually, that device uses Vega.'
 d=turn(correction);assert d['state']=='answered' and d['answers']['status']=='supported'
 assert d['meaning']['atoms']==[{'predicate':'use','arguments':['atlas','vega'],'negative':False}]
 assert d['meaning']['supersedesFact'] and d['meaning']['groundedDiscourseReferences']
 fact=next(f for f in context['knowledge']['bases'] if f['atom']==d['meaning']['atoms'][0])
 assert fact['sources'][0]==source(correction)
 assert source('Atlas is a device.') in fact['sources'] and source('Atlas uses Orion.') in fact['sources']
 query('What does Atlas use?',{'vega'})
 query('What does Atlas use?',set(),[source('Atlas is a device.')])
 query('Who owns Lyra?',{'ada'})
 print('PASS: independently grounded historical nominal correction with source-backed identity; deletion withdraws its dependent meaning without erasing unrelated conversation.')
finally:p.stdin.close();p.wait()
