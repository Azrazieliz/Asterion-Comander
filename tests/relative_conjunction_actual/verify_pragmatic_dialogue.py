"""Actual source-pragmatic owner adaptation and content-bearing rhetorical
response generation with independent communication identity."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def source(text):return 'utterance:'+hashlib.sha256(('multilingual-'+text).encode()).hexdigest()
def turn(text,lang='en',remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':source(text),'language':lang,'objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'language':lang,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'learningStatus':(d['answers'] or {}).get('learningStatus'),'meaning':d['meaning']}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def values(d,expected):
 assert d['state']=='answered' and d['answers']['status']=='supported'
 assert {row['bindings'][d['meaning']['questionProjection']] for row in d['answers']['solutions']}==expected
def french_generation(d,subject,object):
 rows=d['answers']['foreignSurfaceRealization'];assert rows and all(r['exactSemanticReplay'] for r in rows)
 assert any(subject in r['text'] and object in r['text'] and 'possède' in r['text'] for r in rows),rows
 assert rows[0]['sourceSurfaceEvidence']['sourceFitSha256']=='d7806ef36cb14893c691beb873657c552ac956687ca2c1805a43bfc2ac53d0f8'
try:
 d=turn('I prefer detailed answers.');assert d['state']=='answered' and d['answers']['status']=='owner-communication-preference-acquired'
 preference=d['answers']['preference'];assert preference['scope']=='answer' and preference['dimension']=='verbosity' and preference['value']=='detailed'
 assert preference['sourceDescriptorEvidence']['originalSenseIds'] and not preference['authorizationBoundaryChanged']
 original_identity=context['discourse']['nativeCommunicationStrategy']['identity'];query='Who owns the device that serves the city that hosts Orion?'
 d=turn(query);values(d,{'mira'});detailed=d['answer'];plan=d['answers']['nativePragmaticResponsePlan'];assert plan['learnedVerbosityPreference']['value']=='detailed' and plan['semanticAnswerUnchanged']
 support=next(r for r in plan['rhetoricalMoves'] if r['move']=='supporting-explanation');assert support['content'] and all(r['sources'] for r in support['content'])
 d=turn('I prefer brief answers.');assert d['answers']['preference']['value']=='brief'
 d=turn(query);values(d,{'mira'});brief=d['answer'];plan=d['answers']['nativePragmaticResponsePlan'];assert plan['learnedVerbosityPreference']['value']=='brief' and not any(r['move']=='supporting-explanation' for r in plan['rhetoricalMoves']);assert len(brief)<len(detailed)
 d=turn('I feel tired today.');assert d['state']=='answered' and d['answers']['status']=='owner-reported-state-understood';assert d['answers']['report']['category']=='low-energy' and not d['answers']['report']['inferredPrivateMentalState'];assert 'tired' in d['answer'] and 'today' in d['answer']
 assert d['answers']['rhetoricalPlan'][1]['move']=='offer-user-steered-conversation'
 d=turn('I am excited about my project.');assert d['state']=='answered' and d['answers']['report']['category']=='positive';assert 'your project' in d['answer'] and d['answers']['rhetoricalPlan'][1]['move']=='curious-followup'
 identity=context['discourse']['nativeCommunicationStrategy'];assert identity['identity']==original_identity and identity['identityCopiedFromOwner'] is False and identity['experience']['ownerPreferenceObservations']>=2 and identity['experience']['ownerStateObservations']>=2
 print('PASS: independently parsed explicit scoped communication preferences changed the rhetorical content of the same semantically verified answer; actual first-person subjective reports produced distinct source-grounded pragmatic dialogue moves, preserving independent communication identity and no inferred private mental state.')
finally:p.stdin.close();p.wait()
