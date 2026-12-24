"""Actual shared native answer surface synthesis. Multi-clause response must
preserve all original semantic claims and source proof witnesses."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def ask(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status')}),flush=True);return d
try:
 a=ask('I prefer detailed answers.');assert a['answers']['status']=='owner-communication-preference-acquired'
 b=ask('Who owns the device that serves the city that hosts Orion?');assert b['answers']['status']=='supported';assert {r['bindings']['answer'] for r in b['answers']['solutions']}=={'mira'};move=next(m for m in b['answers']['nativePragmaticResponsePlan']['rhetoricalMoves'] if m['move']=='supporting-explanation');gen=move['nativeCompositionalRealization'];assert gen['schema']=='asterion.control.native-relational-discourse-synthesis/1';assert gen['verifiedCoveredRelations']>=2 and gen['semanticAnswerUnchanged'] and gen['allOriginalVerifiedSourceClaimsRetained'];assert all(s['exactOriginalRelationalCoverage'] and all(c['sources'] for c in s['originalVerifiedSourceClaims']) for s in gen['segments']);assert all(s['text'] in b['answer'] for s in gen['segments']);assert len(gen['uncoveredEdgeIndices'])+gen['verifiedCoveredRelations']==len(move['content']);assert gen['sourceDocumentFit']==430 and gen['sourceDisjointHeldout']==110
 print('PASS: actual shared native factual answer used learned compositional syntax, independent generated semantic role replay, and retained every original proof claim and source witness.')
finally:p.stdin.close();p.wait()
