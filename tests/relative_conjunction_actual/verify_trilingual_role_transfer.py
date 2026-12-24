"""Three-language source-disjoint role transfer with general mapping-path
composition and source-case interrogative reasoning."""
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
 teaching_fr=['When I say Mira possède Atlas, I mean Mira owns Atlas.','When I say Omar possède Nova, I mean Omar owns Nova.','When I say Ada possède Lyra, I mean Ada owns Lyra.']
 teaching_de=['When I say Mira besitzt Atlas, I mean Mira owns Atlas.','When I say Vera besitzt Orion, I mean Vera owns Orion.','When I say Ada besitzt Vega, I mean Ada owns Vega.']
 for lang,teaching,predicate in [('fr',teaching_fr,'fr:posséder'),('de',teaching_de,'de:besitzen')]:
  for text,status in zip(teaching,['fitting-owner-equivalence','frozen-awaiting-heldout-equivalence','source-disjoint-validated-role-equivalence']):
   d=turn(text);assert d['state']=='answered' and d['answers']['learningStatus']==status
   assert d['answers']['candidateMapping']['sourcePredicate']==predicate and d['answers']['candidateMapping']['targetPredicate']=='own'
   assert d['interpretations'][0]['sourcePair']['sourceCorpusSenseEvidence']['language']==lang
 d=turn('Wer besitzt Atlas?','de');values(d,{'mira'});assert 'Mira besitzt Atlas.' in d['answer'] and d['answers']['foreignSurfaceRealization'][0]['exactSemanticReplay']
 d=turn('Ada possède Vega.','fr');assert d['state']=='answered'
 assert not any(f['atom']['predicate']=='own' and f['atom']['arguments']==['ada','vega'] for f in context['knowledge']['bases'])
 d=turn('Wer besitzt Vega?','de');values(d,{'ada'});assert 'Ada besitzt Vega.' in d['answer']
 path=d['meaning']['roleEquivalenceTransfer'][0]['mappingPath'];assert len(path)==2 and [e['outputAtom']['predicate'] for e in path]==['own','fr:posséder']
 assert all(e['sourceDisjointValidated'] and set(e['fitSources']).isdisjoint(e['heldoutSources']) for e in path)
 assert d['meaning']['foreignRoleShape']['sourceCaseRoleProjection'] is True
 d=turn('Vera besitzt Orion.','de');assert d['state']=='answered' and d['meaning']['atoms'][0]['predicate']=='de:besitzen'
 d=turn('Qui possède Orion ?','fr');values(d,{'vera'});french_generation(d,'Vera','Orion')
 path=d['meaning']['roleEquivalenceTransfer'][0]['mappingPath'];assert len(path)==2 and [e['outputAtom']['predicate'] for e in path]==['own','de:besitzen']
 d=turn('Wer besitzt Orion?','de');values(d,{'vera'});assert 'Vera besitzt Orion.' in d['answer']
 d=turn('Wer besitzt Vega?','de',[source(teaching_de[0])]);assert d['answers']['status']=='unknown' and not d['meaning'].get('roleEquivalenceTransfer') and 'Mir fehlen' in d['answer']
 print('PASS: independently source-trained German structural and role-case reasoning, validated German/English and French/English semantic mappings, and newly acquired facts transferred between German and French over a validated two-edge mapping path without rewriting facts.')
finally:p.stdin.close();p.wait()
