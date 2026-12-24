"""Native original lexical taxonomy acquisition supplies a new class
relationship within a grounded conversational query, not an asserted world
fact. Polysemous source classes cannot establish unsupported categories."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context={};grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def source(text):return 'utterance:'+hashlib.sha256(('taxonomy-'+text).encode()).hexdigest()
def turn(text,remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':source(text),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context))
 print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':(d['answers'] or {}).get('status'),'meaning':d['meaning']}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
try:
 for text in ('Atlas is a laptop.','Mira owns Atlas.','Vera uses Atlas.','Lyra is a bat.','Ada owns Lyra.','Vera uses Lyra.'):
  d=turn(text);assert d['state']=='answered' and d['answers']['status']=='supported'
 assert 'laptop' in context['discourse']['nativeClassTaxonomy']['entries']
 assert not any(f['atom']['predicate']=='be' and f['atom']['arguments']==['atlas','a device'] for f in context['knowledge']['bases'])
 d=turn('Who owns the device that Vera uses?');assert d['state']=='answered' and d['answers']['status']=='supported'
 assert {r['bindings']['answer'] for r in d['answers']['solutions']}=={'mira'}
 evidence=d['meaning']['taxonomyPreparation']['evidence']
 row=next(r for r in evidence if r['sourceClass']=='a laptop' and r['targetClass']=='device')
 assert row['allSourceSensesCovered'] and row['originalLexicalEvidence']['originalSourcePaths']
 assert any(w['atom']['predicate']=='be' and w['atom']['arguments']==['atlas','device'] and w['epistemic']=='inferred' for sol in d['answers']['solutions'] for w in sol['evidence'])
 d=turn('Is Atlas a computer?');assert d['state']=='answered' and d['answers']['status']=='supported'
 d=turn('Is Lyra an animal?');assert d['answers']['status']=='unknown'
 assert not any(r['sourceClass']=='a bat' and r['targetClass']=='an animal' for r in d['meaning']['taxonomyPreparation']['evidence'])
 d=turn('Who owns the device that Vera uses?', [source('Atlas is a laptop.')]);assert d['answers']['status']=='unknown'
 assert not any(source('Atlas is a laptop.') in f['sources'] for f in context['knowledge']['bases'])
 assert any(r['id']==row['ruleId'] for r in context['knowledge']['rules']) # lexical hierarchy survives independent premise withdrawal
 print('PASS: original lexical concept acquisition derives class membership through source-backed rules, expands nested language query, rejects polysemous unsupported inference, and preserves lexical knowledge independently of withdrawn entity fact.')
finally:p.stdin.close();p.wait()
