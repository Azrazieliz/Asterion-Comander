"""Actual source-goal deliberation with original learned rules, a missing
prerequisite, independent proof DAG, and later evidence/retraction. Also
exercise actual existing symbolic transition planning without execution."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);ap.add_argument('--core-only',action='store_true');args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384};count=0
source=lambda text:'utterance:'+hashlib.sha256(text.encode()).hexdigest()
def ask(text,remove=None,operators=None):
 global context,count
 count+=1;q={'operation':'cognition.interact','text':text,'sourceId':source(text),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel','operators') if k in context}}
 if remove:q['removeSources']=remove
 if operators is not None:q['operators']=operators
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context));(args.output/f'{count}.json').write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'deliberationState':d['answers'].get('goalDeliberation',{}).get('state')}),flush=True);return d
try:
 teaching='If a device supports a server, the device monitors the server.'
 a=ask(teaching);assert a['state']=='answered' and a['meaning']['act']=='rule',a['meaning'];assert a['meaning']['conclusion']['predicate']=='monitor'
 a=ask('How can Nova monitor Orion?');assert a['state']=='answered' and a['answers']['status']=='native-goal-deliberation';r=a['answers']['goalDeliberation'];assert r['state']=='conditional-prerequisite-routes',r;assert r['alternatives'];assert any(len([n for n in row['sourceProofGraph']['nodes'] if n['sourceRule']])>=2 for row in r['alternatives']),r
 assert all(row['sourceProofGraph']['independentProofVerified'] and not row['sourceProofGraph']['alteredRetainedKnowledge'] for row in r['alternatives']);assert all(not row['actualActionPlan'] for row in r['alternatives']);assert not r['externalEffectsAuthorized'];assert any(any(a['predicate']=='serve' and a['arguments']==['nova','paris'] for a in row['unobservedPrerequisites']) for row in r['alternatives'])
 goal=r['goalSource'];assert not any(f['atom']['predicate']=='monitor' and f['atom']['arguments']==['nova','orion'] for f in context['knowledge']['bases'])
 b=ask('Nova serves Paris.');assert b['state']=='answered';b=ask('How can Nova monitor Orion?' if args.core_only else 'What would be the next step?');r=b['answers']['goalDeliberation'];assert r['state']=='already-supported' and r['goalSource']==goal
 c=ask('How can Nova monitor Orion?' if args.core_only else 'What is still required?',remove=[source('Nova serves Paris.')]);r=c['answers']['goalDeliberation'];assert r['state']=='conditional-prerequisite-routes' and r['goalSource']==goal
 # source rule withdrawal invalidates prior routes while preserving independent
 # original goal and unrelated source evidence.
 d=ask('How can Nova monitor Orion?' if args.core_only else 'What remains to achieve that?',remove=[source(teaching)]);r=d['answers']['goalDeliberation'];assert r['state']=='source-route-unresolved' and r['goalSource']==goal
 assert not r['externalEffectsAuthorized']
 # A reviewed/represented transition operator supplies hypothetical executable
 # steps only. Actual plan replay must not modify retained observations.
 def atom(p,a,b):return {'predicate':p,'arguments':[a,b],'negative':False}
 op={'id':'independent-demo-transition','action':'Connect Nova to Paris using the documented procedure.','preconditions':[atom('be','nova','a device'),atom('be','paris','a city')],'add':[atom('serve','nova','paris')],'delete':[],'sources':['reviewed-test-transition-source'],'independently_qualified':False}
 e=ask('How can Nova serve Paris?',operators=[op]);r=e['answers']['goalDeliberation'];assert r['state']=='symbolically-verified-route-proposed' and r['independentSymbolicVerification']['verified'];assert r['unqualifiedTransitionHypotheses']==[op['id']];assert not r['actualExecutionPerformed'] and not r['predictedEffectsObserved'] and not r['externalEffectsAuthorized'];assert not any(f['atom']==atom('serve','nova','paris') for f in context['knowledge']['bases'])
 print(('CORE-ONLY PASS (retained conversational goal followup not tested): ' if args.core_only else 'PASS: ')+ 'native original goal understanding, multistep source prerequisite proof replay, later source observation and exact retraction, symbolic transition proposal with no real effects or unsupported qualification.')
finally:p.stdin.close();p.wait()
