"""A natural hypothetical replaces exactly one existing source-backed role,
reuses acquired rules, and remains conversationally open without modifying
the factual context."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def turn(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(('scenario-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'meaning':d['meaning']}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def values(branch):
 return {v for field in ('solutions','conditionalSolutions') for row in (branch.get(field) or []) for v in row['bindings'].values()}
def atom(predicate,left,right):return {'predicate':predicate,'arguments':[left,right],'negative':False}
try:
 original_bases=context['knowledge']['bases'];original_rules=context['knowledge']['rules']
 d=turn('Suppose Atlas serves Lyon instead of Paris. Who trusts Atlas?')
 assert d['state']=='answered' and d['answers']['status']=='counterfactual-evaluated'
 assert d['meaning']['composition']=='asterion.control.conversational-scenario/1'
 assert d['meaning']['assumptions']==[atom('serve','atlas','lyon')] and d['meaning']['retract']==[atom('serve','atlas','paris')]
 assert d['meaning']['scenarioSourceEvidence']['exactReplacementEvidence']['changedRole']==1
 assert values(d['answers']['factual'])=={'paris'} and values(d['answers']['alternative'])=={'lyon'}
 assert d['answers']['baseModified'] is False
 initial=d['meaning']['scenarioSource']
 d=turn('Under that assumption, who supports Orion?')
 assert d['state']=='answered' and d['meaning']['scenarioSource']==initial and d['answers']['status']=='counterfactual-evaluated'
 assert values(d['answers']['factual'])=={'atlas'} and not values(d['answers']['alternative'])
 d=turn('Who trusts Atlas?');assert d['answers']['status']=='supported' and values(d['answers'])=={'paris'}
 assert context['knowledge']['bases']==original_bases and context['knowledge']['rules']==original_rules
 d=turn('What if Atlas serves Lyon instead?');assert d['answers']['status']=='counterfactual-evaluated'
 assert values(d['answers']['factual'])=={'paris'} and values(d['answers']['alternative'])=={'lyon'}
 assert d['meaning']['scenarioSourceEvidence']['querySourceEvidence']['basis']=='exact prior query graph retained'
 assert d['meaning']['scenarioSourceEvidence']['exactReplacementEvidence']['implicitContrastUniquelyGrounded']
 d=turn('If Lyra is a device, who trusts Lyra?')
 assert d['state']=='answered' and d['answers']['status']=='counterfactual-evaluated'
 assert not values(d['answers']['factual']) and values(d['answers']['alternative'])=={'paris'}
 assert context['knowledge']['bases']==original_bases and context['knowledge']['rules']==original_rules
 print('PASS: independently parsed hypothetical replacement and follow-up reused acquired rule reasoning; explicit assumptions changed only the alternative branch, not the factual knowledge.')
finally:p.stdin.close();p.wait()
