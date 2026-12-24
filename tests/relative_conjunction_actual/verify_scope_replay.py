"""A later question projects a nested proposition and asks for its source
explanation; full attributed clauses are regenerated and semantically replayed."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def turn(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(('scope-replay-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'explanationSteps':d.get('explanationSteps')}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations','explanationSteps')},indent=2))
 return d
try:
 q=turn('What does Mira say?');assert q['state']=='answered' and q['answers']['status']=='supported'
 assert 'Vera thinks that Atlas serves Paris.' in q['answer'] and 'attributed' in q['answer'].lower(),q['answer']
 assert any(v.get('proposition',{}).get('predicate')=='think' for sol in q['answers']['solutions'] for v in sol['bindings'].values() if isinstance(v,dict))
 d=turn('Why?');assert d['state']=='answered' and d['answers']['status']=='supported'
 assert 'Mira says that Vera thinks that Atlas serves Paris.' in d['answer'],d['answer']
 row=d['explanationSteps'][0];assert row['surfaceRealization']['realizer']=='source-recursive-proposition-replay/1' and row['surfaceRealization']['exactScopedSemanticReplay']
 assert row['surfaceRealization']['meaning']==row['meaning'] and not row['surfaceRealization']['worldFactsAsserted']
 print('PASS: full nested attributed content and its original scoped proof were naturally reconstructed through exact native semantic replay.')
finally:p.stdin.close();p.wait()
