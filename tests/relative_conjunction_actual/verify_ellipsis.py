"""A sustained real conversation retains and reopens its previous query
graph; follows a new mention through all earlier constraints and joins."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def turn(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(('ellipsis-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'meaning':d['meaning']}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def ask(text,expected):
 d=turn(text);assert d['state']=='answered' and d['answers']['status']=='supported'
 assert {x['bindings']['answer'] for x in d['answers']['solutions']}==expected
 return d
try:
 a=ask('Who owns the device that serves the city that hosts Orion?',{'mira'})
 b=ask('And Vega?',{'omar'})
 receipt=b['meaning']['conjunctiveDiscourseSubstitution']
 assert receipt['replacedAnchor']=='orion' and receipt['replacement']=='vega' and receipt['priorAtoms']==a['meaning']['atoms']
 assert receipt['answerProjectionPreserved'] and receipt['classAndJoinConstraintsPreserved']
 assert len(receipt['substitutedRoles'])==1 and len(b['meaning']['atoms'])==len(a['meaning']['atoms'])
 for i,(before,after) in enumerate(zip(a['meaning']['atoms'],b['meaning']['atoms'])):
  assert before['predicate']==after['predicate'] and before['negative']==after['negative']
  for j,(left,right) in enumerate(zip(before['arguments'],after['arguments'])):
   assert right==('vega' if {'atomIndex':i,'argumentIndex':j} in receipt['substitutedRoles'] else left)
 c=ask('What about Orion?',{'mira'})
 assert c['meaning']['conjunctiveDiscourseSubstitution']['priorAtoms']==b['meaning']['atoms']
 print('PASS: previous five-atom question graph independently grounded, two terse follow-ups successively changed a single external referent while preserving all class constraints and joins.')
finally:p.stdin.close();p.wait()
