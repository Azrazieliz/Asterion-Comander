"""Actual shared native story creation, independent original source event
planning, productive morphology, independent structural replay, and fiction
separation from real-world knowledge. No intermediate supplied by test."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context={};grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def ask(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context));(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status')}),flush=True);return d
try:
 a=ask('Write a short story in which Mira loses a key and later finds it.');assert a['state']=='answered' and a['answers']['status']=='fictional-narrative-composed';r=a['answers']['creativeNarrative']['record'];assert [e['predicate'] for e in r['lexicallyInducedPlan']['fictionalEvents']]==['lose','look','find'];assert r['lexicallyInducedPlan']['fictionalEvents'][1]['objectCase']=='for';assert r['objective']['goalAnaphoraBoundToInitialObject'];assert all(e['exactIntendedRoleReplay'] for e in r['realization']['realizedFictionalEvents']);assert 'lost a key' in a['answer'] and 'looked for the key' in a['answer'] and 'found the key' in a['answer'];assert not a['answers']['creativeNarrative']['retentionAuthorizedByStoryRequest'];assert not a['answers']['creativeNarrative']['worldFactsAsserted']
 b=ask('Tell me a story where Ada breaks a toy and later repairs it.');assert b['state']=='answered' and b['answers']['status']=='fictional-narrative-composed';r=b['answers']['creativeNarrative']['record'];assert [e['predicate'] for e in r['lexicallyInducedPlan']['fictionalEvents']]==['break','replace','repair'];assert r['lexicallyInducedPlan']['fictionalEvents'][1]['object']=='a part of the toy';assert r['realization']['realizedFictionalEvents'][2]['actualSourceFiniteForm']['productiveSourceInducedEdit'];assert r['realization']['realizedFictionalEvents'][2]['actualSourceFiniteForm']['independentSourceLemmaTypes']>=8;assert 'replaced a part of the toy' in b['answer'] and 'repaired the toy' in b['answer'];assert all(e['exactIntendedRoleReplay'] for e in r['realization']['realizedFictionalEvents']);assert not b['answers']['creativeNarrative']['worldFactsAsserted'];assert not b['answers']['externalEffectsAuthorized']
 c=ask('Write a short story where Mira forgets a name and later remembers it.');assert c['answers']['status']=='fictional-objective-unresolved';assert not c['answers']['creativeNarrative']['worldFactsAsserted']
 # Fiction must not become real source knowledge. Compare exact retained bases
 # where available, rather than asking a question that might be misparsed.
 know=context.get('knowledge',{});assert not any(f.get('atom',{}).get('predicate') in {'lose','find','break','repair','replace'} for f in know.get('bases',[]))
 print('PASS: independently parsed coordinated fictional endpoints and local anaphora, derived distinct missing intermediate events from original lexical definitions, independently induced an unattested finite morphology from original corpus types and re-parsed novel complete fictional clauses; unresolved objective remained unresolved and no world facts or actions were authorized.')
finally:p.stdin.close();p.wait()
