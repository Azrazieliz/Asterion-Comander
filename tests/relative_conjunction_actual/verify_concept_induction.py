"""Native concept induction from independently observed positive and negative
class features, with frozen fit and disjoint independent validation."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);ap.add_argument('--expect-feedback',action='store_true');args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context={};grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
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
 positives=('Aster','Bore','Cetus','Dione','Eos','Faron')
 negatives=('Ada','Mira','Vera','Omar','Lyra','Iris')
 for name in positives:
  d=turn(f'{name} is a field unit. {name} uses Atlas. {name} supports Orion.');assert d['state']=='answered'
 for i,name in enumerate(negatives):
  feature=f'{name} uses Atlas. {name} does not support Orion.' if i%2==0 else f'{name} does not use Atlas. {name} supports Orion.'
  d=turn(f'{name} is not a field unit. {feature}');assert d['state']=='answered'
 d=turn('Nova uses Atlas. Nova supports Orion.');assert d['state']=='answered'
 d=turn('What defines a field unit?');assert d['state']=='answered' and d['answers']['status']=='concept-induction-complete'
 expected={('use',('entity','atlas')),('support',('entity','orion'))}
 def features(row):return {(a['predicate'],tuple(x['var'] if isinstance(x,dict) else x for x in a['arguments'])) for a in row['hypothesizedDefinition']['premises'] if not a['negative']}
 row=next(r for r in d['answers']['hypotheses'] if features(r)==expected)
 assert row['status']=='source-disjoint-validated-concept-hypothesis',row
 assert row['heldoutPositiveMatches']>=1 and row['heldoutExplicitNegativesExcluded']>=1 and not row['heldoutContradictions']
 assert set(row['fitSourceRoots']).isdisjoint(row['heldoutSourceRoots'])
 assert any(r['entity']=='nova' and not r['classMembershipEstablished'] for r in row['newClassObservationObjectives'])
 assert not row['ruleActivated'] and not d['answers']['ruleActivated'] and not d['answers']['absenceIsFalse']
 assert not any(f['atom']['predicate']=='be' and f['atom']['arguments']==['nova','a field unit'] for f in context['knowledge']['bases'])
 d=turn('Nova is not a field unit.');assert d['state']=='answered' and d['answers']['nativeConceptLearningFeedback']['newlyRefuted']>=1
 assert 'marked the concept hypothesis as refuted' in d['answer']
 assert any(r['status']=='refuted-by-independent-source-observation' for r in context['discourse']['nativeConceptHypotheses']['a field unit']['hypotheses'])
 print('PASS: independently induced a new two-feature concept definition from positive and explicit contrasting source examples, froze fit candidates, validated source-disjoint new entities, and proposed a new observation without asserting class membership.')
finally:p.stdin.close();p.wait()
