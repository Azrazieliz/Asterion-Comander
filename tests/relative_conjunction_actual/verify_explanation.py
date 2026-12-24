"""A normal conversational explanation of real proof witnesses, including
open vocabulary predicates previously rejected by the fixed realizer."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)

def turn(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(('explanation-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'explanationSteps':len(d.get('explanationSteps') or [])}),flush=True)
 return d
try:
 a=turn('Who owns the device that serves the city that hosts Orion?');assert a['state']=='answered' and a['meaning']['relativeConjunction'] and a['answers']['status']=='supported'
 assert {x['bindings']['answer'] for x in a['answers']['solutions']}=={'mira'}
 b=turn('Why?');assert b['state']=='answered' and b['meaning']['explain'] and b['answers']['status']=='supported'
 rows=b['explanationSteps'];assert len(rows)==5
 for predicate in ('host','serve'):
  row=next(x for x in rows if x['meaning']['atoms'][0]['predicate']==predicate)
  evidence=row['surfaceRealization'];assert evidence['realizer']=='source-lexical-structural-replay/1',evidence
  assert evidence['exactRoleAndPolarityReplay'] and evidence['corpusSurfaceFormAttested'] and evidence['lexicalEvidence']['lemma']==predicate
  assert evidence['lexicalEvidence']['originalAttestedCount']>0 and evidence['meaning']==row['meaning']
  assert evidence['worldFactsAsserted'] is False
 assert all(r['belief'] and r['sources'] for r in rows)
 for name,result in [('question',a),('explanation',b)]:
  (args.output/f'{name}.json').write_text(json.dumps({k:result[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','explanationSteps','interpretations')},indent=2))
 print('PASS: proof explanation follows exact selected native witnesses; previously unsupported open verbs generated with original lexical form evidence and structural replay.',flush=True)
finally:p.stdin.close();p.wait()
