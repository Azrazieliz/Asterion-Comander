"""A new proposition embedded in an attributed belief/speech statement must
remain scoped, queryable, and distinct from an independently established fact."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context={};grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def turn(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(('scope-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'meaning':d['meaning']}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def atom(pred,left,right,negative=False):return {'predicate':pred,'arguments':[left,right],'negative':negative}
def embedded(a):return {'proposition':a}
def check(text,expected,depth):
 d=turn(text);assert d['state']=='answered' and d['answers']['status']=='supported'
 assert d['meaning']['composition']=='asterion.control.propositional-scope/1'
 assert d['meaning']['atoms']==[expected] and d['meaning']['scopeDepth']==depth
 assert d['meaning']['openSourceAdmission']['nestedPropositionNotAssertedAsWorldFact']
 return d
try:
 leaf=atom('serve','atlas','paris')
 belief=atom('believe','mira',embedded(leaf))
 nested=atom('say','mira',embedded(atom('think','vera',embedded(leaf))))
 check('Mira believes that Atlas serves Paris.',belief,2)
 check('Mira says that Vera thinks that Atlas serves Paris.',nested,3)
 q=check('Who believes that Atlas serves Paris?',atom('believe',{'var':'answer'},embedded(leaf)),2)
 assert {v['bindings']['answer'] for v in q['answers']['solutions']}=={'mira'}
 check('Does Mira believe that Atlas serves Paris?',belief,2)
 d=turn('What does Mira believe?');assert d['state']=='answered' and d['answers']['status']=='supported'
 assert any(embedded(leaf) in sol['bindings'].values() for sol in d['answers']['solutions'])
 assert 'Atlas serves Paris' in d['answer'] and 'attributed' in d['answer'].lower()
 # Scope does not entail its content: no base fact or independent query
 # solution for either the proposition or the nested reported attitude.
 for text in ('Does Atlas serve Paris?','Does Vera think that Atlas serves Paris?'):
  d=turn(text);assert d['answers']['status']=='unknown' and not d['answers'].get('solutions')
 print('PASS: independently composed nested proposition structure and attribution; natural query retrieves attributed content without asserting that content as a world fact.')
finally:p.stdin.close();p.wait()
