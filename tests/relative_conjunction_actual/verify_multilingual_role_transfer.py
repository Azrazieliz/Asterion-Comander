"""A native original-corpus French pack parses/generates real sentences and
learns a source-disjoint semantic role mapping across English/French; the
same owned knowledge is queried in either language without rewriting facts."""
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
 assert {v for row in d['answers']['solutions'] for v in row['bindings'].values()}==expected
def french_generation(d,subject,object):
 rows=d['answers']['foreignSurfaceRealization'];assert rows and all(r['exactSemanticReplay'] for r in rows)
 assert any(subject in r['text'] and object in r['text'] and 'possède' in r['text'] for r in rows),rows
 assert rows[0]['sourceSurfaceEvidence']['sourceFitSha256']=='d7806ef36cb14893c691beb873657c552ac956687ca2c1805a43bfc2ac53d0f8'
try:
 before=context['knowledge']['bases'];rules=context['knowledge']['rules']
 teaching=['When I say Mira possède Atlas, I mean Mira owns Atlas.','When I say Omar possède Nova, I mean Omar owns Nova.','When I say Ada possède Lyra, I mean Ada owns Lyra.']
 for text,status in zip(teaching,['fitting-owner-equivalence','frozen-awaiting-heldout-equivalence','source-disjoint-validated-role-equivalence']):
  d=turn(text);assert d['state']=='answered' and d['answers']['learningStatus']==status
  assert d['answers']['candidateMapping']['sourcePredicate']=='fr:posséder' and d['answers']['candidateMapping']['targetPredicate']=='own'
  assert d['answers']['candidateMapping']['targetRoleFromSource']==[0,1]
  evidence=d['interpretations'][0]['sourcePair']['sourceCorpusSenseEvidence']
  assert evidence['language']=='fr' and evidence['sourceFitSha256']=='d7806ef36cb14893c691beb873657c552ac956687ca2c1805a43bfc2ac53d0f8'
  assert evidence['distributionalRepresentation'] and evidence['originalFiniteFormProfiles']
  assert context['knowledge']['bases']==before and context['knowledge']['rules']==rules
 d=turn('Qui possède Atlas ?','fr');values(d,{'mira'});french_generation(d,'Mira','Atlas')
 assert d['meaning']['roleEquivalenceTransfer'][0]['sourceDisjointValidated']
 assert d['meaning']['foreignRoleShape']['nativeModelRevision']=='db966e36a84241c68979d6a8de9ac07d2ff9be7fe0cf809910a3d7e0e3ca54ee'
 d=turn('Vera owns Orion.');assert d['state']=='answered'
 d=turn('Qui possède Orion ?','fr');values(d,{'vera'});french_generation(d,'Vera','Orion')
 d=turn('Ada possède Vega.','fr');assert d['state']=='answered' and d['meaning']['atoms']==[{'predicate':'fr:posséder','arguments':['ada','vega'],'negative':False}]
 d=turn('Who owns Vega?');values(d,{'ada'})
 assert d['meaning']['roleEquivalenceTransfer'][0]['transformedAtom']['predicate']=='fr:posséder'
 d=turn('Nova utilise Vega.','fr');assert d['state']=='answered' and d['meaning']['atoms'][0]['predicate']=='fr:utiliser'
 d=turn('Qui utilise Vega ?','fr');values(d,{'nova'});assert 'Nova utilise Vega.' in d['answer']
 d=turn('Qui possède Atlas ?','fr',[source(teaching[0])]);assert d['state']=='answered' and d['answers']['status']=='unknown' and not d['meaning'].get('roleEquivalenceTransfer')
 assert 'Je ne dispose' in d['answer']
 print('PASS: independently trained French corpus pack parses new source sentences, validated cross-language role learning transfers knowledge in both directions, actual French generated clauses pass exact native role replay, and source deletion withdraws learned equivalence.')
finally:p.stdin.close();p.wait()
