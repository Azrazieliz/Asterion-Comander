"""A normal broad information request selects and synthesizes relevant
verified native evidence, including conflicting reports and coverage."""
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
 # Actual original context comprises independently stated class, ownership,
 # use, service and hosting facts. No summary-specific graph is supplied.
 d=turn('What do you know about Atlas?');assert d['state']=='answered' and d['answers']['status']=='supported'
 assert d['meaning']['composition']=='asterion.control.grounded-topic-synthesis/1'
 rows=d['answers']['topicSummary'];direct=[r['atom'] for r in rows if r['direct']]
 expected=[atom('be','atlas','a device'),atom('own','mira','atlas'),atom('use','vera','atlas'),atom('serve','atlas','paris')]
 assert len(direct)==len(expected) and all(f in direct for f in expected),direct
 assert all(r['evidence'] and all(w['sources'] for w in r['evidence']) for r in rows)
 related=[r['atom'] for r in rows if not r['direct']]
 assert atom('host','paris','orion') in related and atom('own','omar','nova') not in related
 assert d['answers']['coverage']['proofClosureVerified'] and d['answers']['coverage']['omittedCandidateRows']==0
 assert 'Atlas serves Paris' in d['answer'] and 'Related context' in d['answer']
 # Independent contrary statement, not an instruction to overwrite prior
 # evidence. The summary must explicitly preserve both source witnesses.
 d=turn('Mira does not own Atlas.')
 assert atom('own','mira','atlas',True) in d['meaning']['atoms']
 d=turn('Tell me about Atlas.');assert d['state']=='answered' and d['answers']['status']=='inconsistent'
 assert 'Conflicting evidence' in d['answer']
 conflicts=d['answers']['conflicts'];assert any(r['atom']['predicate']=='own' and r['evidence'] and r['contraryEvidence'] for r in conflicts)
 d=turn('What can you tell me about Zorven?');assert d['state']=='answered' and d['answers']['status']=='unknown' and not d['answers']['topicSummary']
 print('PASS: independently grounded broad topic synthesis, direct and one-hop evidence relevance, exact contradiction witnesses, explicit bounded coverage, and honest unknown.')
finally:p.stdin.close();p.wait()
