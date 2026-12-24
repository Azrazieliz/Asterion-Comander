"""A new owner conditional must actually generalize to independently stated
future context, using typed joins and role-swapping, not a supplied rule AST."""
import argparse, hashlib, json, subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);ap.add_argument('--source-context',type=Path);args=ap.parse_args()
args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text()) if args.source_context else {};grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def turn(text):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(('rule-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context));print(json.dumps({'text':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'meaning':d['meaning']}),flush=True)
 (args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps({k:d[k] for k in ('state','phase','meaning','answer','answers','blocked','grounding','interpretations')},indent=2))
 return d
def rule(text,clauses,premises,predicate):
 r=turn(text);assert r['state']=='answered' and r['meaning']['composition']=='asterion.control.open-conditional-rule/1',r['meaning']
 assert r['meaning']['act']=='rule' and len(r['meaning']['premises'])==premises
 assert r['meaning']['conclusion']['predicate']==predicate
 assert r['meaning']['openSourceAdmission']['sourceClauseCount']==clauses
 return r
def ask(text,expected):
 d=turn(text);assert d['state']=='answered' or (not expected and d['state']=='unresolved' and d['answers']['status']=='unknown')
 assert d['answers']['status']==('supported' if expected else 'unknown')
 projection={v['var'] for a in d['meaning']['atoms'] for v in a['arguments'] if isinstance(v,dict) and 'var' in v};assert len(projection)==1
 key=projection.pop();assert {x['bindings'][key] for x in d['answers'].get('solutions',[]) if key in x['bindings']}==expected,d['answers']
 return d
try:
 if not args.source_context:
  a=rule('If a device serves a city, the city trusts the device.',2,3,'trust')
  b=rule('If a device serves a city and the city hosts a server, the device supports the server.',3,5,'support')
  for statement in ('Atlas is a device.','Nova is a device.','Lyra is a service.','Paris is a city.','Lyon is a city.','Orion is a server.','Atlas serves Paris.','Nova serves Lyon.','Lyra serves Paris.','Paris hosts Orion.'):
   r=turn(statement);assert r['state']=='answered' and r['answers']['status']=='supported'
 ask('Who trusts Atlas?',{'paris'})
 ask('Who trusts Lyra?',set())
 ask('Who supports Orion?',{'atlas'})
 print('PASS: independently stated conditionals acquired before facts; novel open predicates and typed multi-clause joins led to range-restricted inferred relations, not memorized answers.')
finally:p.stdin.close();p.wait()
