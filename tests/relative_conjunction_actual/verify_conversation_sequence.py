"""A multi-sentence ordinary turn learns and applies source facts in
sequence, including a historical reference and nested open-language query,
while all facts retain the original owner's single source boundary."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context={};grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def source(text):return 'utterance:'+hashlib.sha256(('sequence-'+text).encode()).hexdigest()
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
def sequence(text,count):
 d=turn(text);assert d['state']=='answered' and d['answers']['status']=='conversation-sequence-complete'
 assert d['answers']['allAnswered'] and d['answers']['clauseCount']==count
 rows=d['answers']['clauses']
 assert all(r['externalEffectsAuthorized'] is False for r in rows)
 for r in rows:
  a,b=r['sourceSpan'];assert text.encode()[a:b].decode()==r['originalText']
 return d,rows
try:
 first='Atlas is a device. Mira owns Atlas. Who owns that device?'
 d,rows=sequence(first,3)
 assert rows[0]['meaning']['act']=='assert' and rows[1]['meaning']['act']=='assert' and rows[2]['meaning']['act']=='query'
 assert 'Mira owns Atlas.' in rows[2]['answer']
 assert rows[2]['meaning']['groundedDiscourseReferences'][0]['entity']=='atlas'
 assert len([f for f in context['knowledge']['bases'] if f['sources'][0]==source(first)])==2
 second='Paris is a city. Atlas serves Paris. Paris hosts Orion. Who owns the device that serves the city that hosts Orion?'
 d,rows=sequence(second,4)
 assert rows[-1]['meaning']['relativeConjunction'] and len(rows[-1]['meaning']['atoms'])==5
 assert {x['bindings']['answer'] for x in rows[-1]['answerReceipt']['solutions']}=={'mira'}
 assert len([f for f in context['knowledge']['bases'] if f['sources'][0]==source(second)])==3
 d=turn('Who owns Atlas?', [source(first)]);assert d['answers']['status']=='unknown'
 assert not any(source(first) in f['sources'] for f in context['knowledge']['bases'])
 assert any(source(second) in f['sources'] for f in context['knowledge']['bases'])
 print('PASS: independently parsed multi-act conversation learns facts, resolves references and applies nested reasoning in one original utterance; source withdrawal preserves independent later turn.')
finally:p.stdin.close();p.wait()
