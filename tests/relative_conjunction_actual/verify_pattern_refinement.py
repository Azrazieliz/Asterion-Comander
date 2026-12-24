"""Independently refine a refuted hypothesis using an acquired class guard;
formulate missing discriminating evidence before independent confirmation."""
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
 for text in ('Ceres is a device.','Dione is a device.'):
  d=turn(text);assert d['state']=='answered' and d['answers']['status']=='supported'
 d=turn('What patterns have you learned?');assert d['state']=='answered'
 row=next(r for r in d['answers']['refinements'] if wanted({'rule':r['previousRule']}) and r['discoveredGuard']['arguments']==[{'var':'x'},'a device'])
 assert row['status']=='refined-awaiting-discriminating-guard-evidence',row
 assert row['heldoutGuardEvidence'] and row['unresolvedCounterexamples']
 assert any(a['arguments']==['lyra','a device'] for a in row['proposedObservationCases'])
 assert not row['ruleActivated'] and row['absenceIsFalse'] is False
 d=turn('Lyra is not a device.');assert d['state']=='answered' and d['answers']['status']=='supported'
 d=turn('What patterns have you learned?');assert d['state']=='answered'
 row=next(r for r in d['answers']['refinements'] if wanted({'rule':r['previousRule']}) and r['discoveredGuard']['arguments']==[{'var':'x'},'a device'])
 assert row['status']=='refined-source-disjoint-validated-hypothesis',row
 assert row['explicitlyExcludedCounterexamples'] and not row['unresolvedCounterexamples']
 assert set(row['fitSources']).isdisjoint(row['heldoutSources'])
 assert not row['ruleActivated'] and row['absenceIsFalse'] is False
 assert not any(r['conclusion']['predicate']=='support' for r in context['knowledge']['rules'])
 print('PASS: independently inferred a discriminating class condition from fit examples, evaluated it against heldout evidence, formulated an observation goal, and revised its refuted hypothesis only after explicit contrary guard evidence.')
finally:p.stdin.close();p.wait()
