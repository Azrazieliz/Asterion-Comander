"""Native independent multi-criterion conversational judgment from source
objectives and owned evidence, including subsequent changes and conflict."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);ap.add_argument('--expect-feedback',action='store_true');args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
count=0
def turn(text):
 global context,count
 count+=1
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((f'pattern-{count}-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'coverage':(d['answers'] or {}).get('coverage')}),flush=True)
 (args.output/f'{count}.json').write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
try:
 question='Which would you choose for serving Paris and supporting Orion: Atlas or Nova?'
 d=turn(question);assert d['state']=='answered' and d['answers']['status']=='native-evidence-judgment'
 assert d['answers']['recommendedAlternative']=='atlas' and d['answers']['independentJudgment'] and not d['answers']['unknownMeansFalse']
 rows={r['alternative']:r for r in d['answers']['alternatives']};assert [r['status'] for r in rows['atlas']['criteria']]==['supported','supported']
 assert [r['status'] for r in rows['nova']['criteria']]==['unknown','unknown'];assert 'unestablished' in d['answer']
 assert {a['predicate'] for a in d['answers']['criteria']}=={'serve','support'}
 assert all(r['completeSourceCoverage'] for r in d['meaning']['criterionSourceEvidence'])
 d=turn('Nova serves Paris.');assert d['state']=='answered'
 d=turn(question);assert d['state']=='answered' and d['answers']['recommendedAlternative'] is None
 rows={r['alternative']:r for r in d['answers']['alternatives']};assert [r['status'] for r in rows['nova']['criteria']]==['supported','supported']
 assert 'clearly better' in d['answer']
 d=turn('Atlas does not support Orion.');assert d['answers']['status']=='inconsistent' and any(f['atom']=={'predicate':'support','arguments':['atlas','orion'],'negative':True} for f in context['knowledge']['bases'])
 d=turn(question);assert d['state']=='answered' and d['answers']['recommendedAlternative']=='nova'
 rows={r['alternative']:r for r in d['answers']['alternatives']};assert any(r['status']=='inconsistent' for r in rows['atlas']['criteria'])
 assert 'conflicting evidence' in d['answer'] and not d['answers']['externalEffectsAuthorized']
 print('PASS: independently understood two original relational decision criteria, evaluated each alternative from owned source proofs, changed judgment with newly observed evidence, preserved unresolved and contradictory evidence, and did not impose unsupported preferences.')
finally:p.stdin.close();p.wait()
