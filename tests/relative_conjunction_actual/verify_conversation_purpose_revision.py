"""A genuine independent multi-turn discussion: two earlier questions with
different answer purposes, intervening topic, later real source evidence,
then contrary evidence. Same native query verifier must revisit both original
objectives without creating new facts or confusing silence with negation."""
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
def source(t):return 'utterance:'+hashlib.sha256(t.encode()).hexdigest()
q1='Does Nova serve Paris?'
q2='Who owns the device that serves Paris?'
q3='Does Paris host Orion?'
try:
 a=ask(q1);assert a['state']=='answered' and a['answers']['status']=='unknown'
 b=ask(q2);assert b['state']=='answered' and b['answers']['status']=='supported' and {r['bindings']['answer']for r in b['answers']['solutions']}=={'mira'}
 assert ask(q3)['answers']['status']=='supported'
 state=context['discourse']['sourceDialoguePurposes'];assert {q1,q2,q3}<={r['originalText']for r in state}
 observed='Nova serves Paris.';old={v['id']for v in context['knowledge']['bases']};d=ask(observed)
 updates={r['originalQuestionText']:r for r in d['answers']['conversationPurposeUpdates']}
 assert set(updates)=={q1,q2}
 assert updates[q1]['priorAnswerOutcome']['status']=='unknown' and updates[q1]['currentAnswerOutcome']['status']=='supported'
 aq=updates[q2];assert {r['answer']for r in aq['priorAnswerOutcome']['supportedBindings']}=={'mira'} and {r['answer']for r in aq['currentAnswerOutcome']['supportedBindings']}=={'mira','omar'}
 assert all(r['independentNativeQueryReplayed'] and r['currentActualQueryProof']['closureComplete'] and r['worldFactsAsserted']==False and r['externalEffectsAuthorized']==False for r in updates.values())
 changed={v['id']:v for v in context['knowledge']['bases']if v['id']not in old};assert len(changed)==1 and next(iter(changed.values()))['atom']=={'predicate':'serve','negative':False,'arguments':['nova','paris']}
 d=ask('Nova does not serve Paris.')
 changes={r['originalQuestionText']:r for r in d['answers']['conversationPurposeUpdates']}
 assert changes[q1]['currentAnswerOutcome']['status']=='inconsistent' and q3 not in changes
 assert all(not r['worldFactsAsserted'] and r['currentActualQueryProof']['absenceIsFalse']==False for r in changes.values())
 print('PASS: independently grounded earlier unanswered and open-binding questions updated across an intervening topic, new source contradiction preserved, no extra facts.')
finally:p.stdin.close();p.wait()
