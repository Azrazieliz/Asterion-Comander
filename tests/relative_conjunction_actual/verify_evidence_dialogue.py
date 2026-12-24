"""Sustained native evidence-seeking dialogue from actual acquired rules."""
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
 d=turn('Does Nova support Orion?');assert d['state']=='answered' and d['answers']['status']=='unknown'
 inquiry=d['answers']['conversationalEvidenceInquiry'];assert inquiry['status']=='awaiting-independent-observation' and inquiry['externalEffectsAuthorized'] is False
 assert inquiry['goal']=={'predicate':'support','arguments':['nova','orion'],'negative':False}
 need=inquiry['candidateObservation'];assert (need['predicate'],tuple(need['arguments'])) in {('host',('lyon','orion')),('serve',('nova','paris'))},inquiry
 assert inquiry['candidateInAlternatives']>=1 and inquiry['alternativesConsidered']>=1
 assert 'can you establish whether this is true' in d['answer']
 assert not any(f['atom']==need for f in context['knowledge']['bases'])
 d=turn('Vera owns Lyra.');assert d['state']=='answered' and not d['answers'].get('conversationalEvidenceFeedback')
 assert context['discourse']['activeSourceInvestigation']['status']=='awaiting-independent-observation'
 fact=inquiry['candidateSurface'];assert isinstance(fact,str) and fact
 d=turn(fact);assert d['state']=='answered' and d['answers']['status']=='supported'
 fb=d['answers']['conversationalEvidenceFeedback'];assert fb['replayedQuery']['status']=='supported' and fb['newObservation']==need
 assert fb['originalGoal']==inquiry['goal'] and fb['newWitnesses']
 assert 'earlier question' in d['answer'] and 'Nova supports Orion' in d['answer']
 assert not any(f['atom']==inquiry['goal'] for f in context['knowledge']['bases'])
 assert context['discourse']['activeSourceInvestigation']['status']=='resolved-by-new-source-evidence'
 print('PASS: native acquired rules automatically proposed missing evidence in ordinary dialogue, retained the question over unrelated conversation, and independently revisited and answered it upon later observation without turning an abductive hypothesis into a fact.')
finally:p.stdin.close();p.wait()
