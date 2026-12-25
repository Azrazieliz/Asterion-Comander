"""A decision with genuinely conflicting objectives requires learning only the specific missing priority."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def run(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def ask(text,lang='en',remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':lang,'objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  res=run(q);assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'language':lang,'state':d['state'],'answer':d['answer'],'status':(d.get('answers') or {}).get('status'),'meaning':d.get('meaning')},ensure_ascii=False),flush=True);return d
try:
 for q in('Atlas does not serve Lyon.','Nova does not serve Paris.'):assert ask(q)['state']=='answered'
 before=context['knowledge']['bases'];q='Which would you choose for serving Paris and serving Lyon: Atlas or Nova?';v=ask(q)
 p=v['answers']['criterionPriorityDeliberation']['pending'];assert p['questionOptions']==['serving Paris','serving Lyon'] and p['alternativesIfFirstPriority']==['atlas'] and p['alternativesIfSecondPriority']==['nova'];assert v['answers']['recommendedAlternative'] is None
 r=ask('The second one.');e=r['answers']['criterionPriorityDeliberation'];assert e['recommendedAlternative']==r['answers']['recommendedAlternative']=='nova' and e['explicitPriorities'][0]['offeredObjectiveText']=='serving Lyon'
 assert e['externalEffectsAuthorized'] is False and context['knowledge']['bases']==before and not context['discourse'].get('pendingCriterionPriorityQuestion')
 print('PASS: source-evidenced tradeoff, one decisive owner priority, same objective re-evaluated, no authorization or world fact added.')
finally:p.stdin.close();p.wait()
