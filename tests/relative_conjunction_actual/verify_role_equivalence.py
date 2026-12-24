"""Corpus-trained grammatical roles and independently taught relation
transformations transfer to new participants, with source-bound revocation."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);ap.add_argument('--resume-learning',action='store_true');args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def source(text):return 'utterance:'+hashlib.sha256(('role-equivalence-'+text).encode()).hexdigest()
def turn(text,remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':source(text),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'learningStatus':(d['answers'] or {}).get('learningStatus'),'meaning':d['meaning']}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def values(d,expected):
 assert d['state']=='answered' and d['answers']['status']=='supported'
 assert {v for row in d['answers']['solutions'] for v in row['bindings'].values()}==expected
try:
 # Native active relations were established in original actual conversation.
 if not args.resume_learning:
  d=turn('What is owned by Mira?');values(d,{'atlas'})
  assert d['meaning']['semanticRoleShape']['voice']=='passive'
  d=turn('Who is Atlas owned by?');values(d,{'mira'})
  assert d['meaning']['semanticRoleShape']['voice']=='passive'
  d=turn('Orion is supported by Atlas.');assert d['state']=='answered' and d['meaning']['atoms']==[{'predicate':'support','arguments':['atlas','orion'],'negative':False}]
  values(turn('Who supports Orion?'),{'atlas'})
 before=context['knowledge']['bases'];rules=context['knowledge']['rules']
 teaching=['When I say Atlas belongs to Mira, I mean Mira owns Atlas.','When I say Nova belongs to Omar, I mean Omar owns Nova.','When I say Lyra belongs to Ada, I mean Ada owns Lyra.']
 statuses=['fitting-owner-equivalence','frozen-awaiting-heldout-equivalence','source-disjoint-validated-role-equivalence']
 for text,status in zip(teaching[2:] if args.resume_learning else teaching,statuses[2:] if args.resume_learning else statuses):
  d=turn(text);assert d['state']=='answered' and d['answers']['learningStatus']==status
  assert d['answers']['candidateMapping']['targetRoleFromSource']==[1,0]
  assert d['answers']['candidateMapping']['sourcePredicate']=='preposition:belong:to'
  pair=d['interpretations'][0]['sourcePair']
  if not args.resume_learning:
   assert pair['sourceCorpusSenseEvidence']['originalSenseInventory'] and pair['sourceCorpusSenseEvidence']['actualContextRanking']['originalArchiveSha256']
  assert context['knowledge']['bases']==before and context['knowledge']['rules']==rules
 d=turn('Vera owns Orion.');assert d['state']=='answered'
 d=turn('What belongs to Vera?');values(d,{'orion'})
 receipt=d['meaning']['roleEquivalenceTransfer'][0]
 assert receipt['sourceDisjointValidated'] and not receipt['worldFactsAsserted']
 assert receipt['mapping']['targetRoleFromSource']==[1,0]
 assert receipt['originalAtom']['predicate']=='preposition:belong:to' and receipt['transformedAtom']['predicate']=='own'
 values(turn('Who does Orion belong to?'),{'vera'})
 d=turn('What belongs to Vera?', [source(teaching[0])])
 assert (d['answers'] or {}).get('status')=='unknown' and not d['meaning'].get('roleEquivalenceTransfer')
 print('PASS: learned semantic role mapping passes a withheld example and applies to new entities; source deletion revokes learned wording.' if args.resume_learning else 'PASS: native corpus role representation transfers active/passive queries; independently taught semantic role mapping passes a withheld example and applies to new entities; source deletion revokes learned wording.')
finally:p.stdin.close();p.wait()
