"""Induce a novel relational rule from independently observed native facts,
freeze training candidates before source-disjoint validation, and withdraw
the hypothesis when later explicit contradictory evidence appears."""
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
def wanted(row):
 p=row['rule']['premises'];h=row['rule']['conclusion']
 return [a['predicate'] for a in p]==['serve','host'] and h['predicate']=='support' and p[0]['arguments']==[{'var':'x'},{'var':'y'}] and p[1]['arguments']==[{'var':'y'},{'var':'z'}] and h['arguments']==[{'var':'x'},{'var':'z'}]
try:
 assert not context['knowledge']['rules'], 'Original context must have independently stated facts, no prelearned rule.'
 for text in ('Atlas supports Orion.','Nova supports Vega.','Ceres serves Rome.','Rome hosts Helios.','Ceres supports Helios.','Dione serves Oslo.','Oslo hosts Selene.','Dione supports Selene.'):
  d=turn(text);assert d['state']=='answered' and d['answers']['status']=='supported'
 d=turn('What patterns can you infer?');assert d['state']=='answered' and d['answers']['status']=='pattern-discovery-complete'
 row=next(r for r in d['answers']['hypotheses'] if wanted(r))
 assert row['status']=='source-disjoint-validated-hypothesis',row
 assert len(row['fitDistinctRoots'])>=2 and len(row['heldoutDistinctRoots'])>=1
 assert set(row['fitSources']).isdisjoint(row['heldoutSources'])
 assert row['unknownPredictions']>=1 and not row['ruleActivated'] and not context['knowledge']['rules']
 assert d['answers']['absenceIsFalse'] is False
 d=turn('Lyra does not support Orion.');assert d['state']=='answered' and d['answers']['status']=='supported'
 if args.expect_feedback:
  feedback=d['answers']['patternLearningFeedback']['newEvidence'];assert any(r['status']=='explicit-counterexample' and wanted({'rule':r['rule']}) for r in feedback)
  assert 'marked the pattern as refuted' in d['answer']
 d=turn('What patterns have you learned?');assert d['state']=='answered'
 row=next(r for r in d['answers']['hypotheses'] if wanted(r))
 assert row['status']=='refuted' and row['explicitContraryEvidence'] and not row['ruleActivated']
 assert not context['knowledge']['rules']
 print('PASS: independently discovered two-relation composition, internally selected source-disjoint heldout validation, unknown cases left unknown, later explicit counterexample refuted hypothesis without activating false rule.')
finally:p.stdin.close();p.wait()
