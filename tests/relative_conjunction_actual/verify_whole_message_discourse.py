"""Original multi-clause source to ordinary open topic. Every exact original relation must survive."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def turn(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(('topic-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'coverage':(d['answers'] or {}).get('coverage')}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def atom(pred,left,right,negative=False):return {'predicate':pred,'arguments':[left,right],'negative':negative}
try:
 d=turn('Mira owns Atlas, uses Nova, and supports Orion.');assert d['state']=='answered' and d['answers']['status']=='supported'
 expected={('own',('mira','atlas')),('use',('mira','nova')),('support',('mira','orion'))};assert {(a['predicate'],tuple(a['arguments'])) for a in d['meaning']['atoms']}==expected
 assert expected<={(f['atom']['predicate'],tuple(f['atom']['arguments'])) for f in context['knowledge']['bases'] if not f['atom']['negative']}
 before=context['knowledge']['bases'];d=turn('Tell me about Mira.');assert d['state']=='answered' and d['answers']['status']=='supported'
 proof=d['answers']['wholeMessageProofDiscourse'];plan=proof['wholeMessageProofDiscoursePlan'];claims=d['answers']['topicSummary']
 assert plan['allOriginalClausesExactlyOnce'] and plan['newWorldRelationCreated'] is False
 index=[i for group in plan['groups'] for i in group['sourceClauseIndices']];assert sorted(index)==list(range(len(claims)))
 nary=[s for s in proof['segments'] if len(s['edgeIndices'])>=3];assert nary
 assert any({(row['atom']['predicate'],tuple(row['atom']['arguments'])) for row in s['originalVerifiedSourceClaims']}>=expected and s['text'] in d['answer'] and s['exactOriginalRelationalCoverage'] for s in nary)
 assert context['knowledge']['bases']==before and proof['semanticAnswerUnchanged'] and not proof['externalEffectsAuthorized']
 print('PASS: original source -> whole-message discourse -> actual source-acquired n-ary realization; all source propositions, no new facts.')
finally:p.stdin.close();p.wait()
