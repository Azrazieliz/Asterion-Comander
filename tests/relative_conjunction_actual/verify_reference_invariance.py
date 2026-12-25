"""Original ambiguity, common source outcome, open binding intersection and withdrawal."""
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
def reset():
 global context
 context=json.loads(args.source_context.read_text())
try:
 for question,common,bindings in [('Does it serve Paris?','supported',[]),('Who uses it?','open-bindings',['vera'])]:
  reset();assert ask('Atlas owns Lyra.')["state"]=="answered"
  d=ask(question);r=d.get('answers') or {}
  assert d['state']=='answered' and r['status']=='reference-independent-answer' and r['commonSourceStatus']==common,r
  assert r['referenceSelected'] is False and r['actualReferenceRemainsUnknown'] and r['independentCurrentProofReplay']
  assert set(r['allSourceOptions'])=={'atlas','lyra'} and r['sharedSupportedBindings']==bindings
  assert sorted(n for n,proof in r['readingsAndProofs']if proof['closureComplete'])==['atlas','lyra']
  assert r['worldFactsAsserted'] is False and r['closedWorldCompletenessClaim'] is False
 reset();assert ask('Atlas owns Lyra.')["state"]=="answered"
 root=next(f['sources'][0]for f in context['knowledge']['bases']if f['atom']=={'predicate':'serve','negative':False,'arguments':['atlas','paris']})
 d=ask('Does it serve Paris?',remove=[root]);assert (d.get('answers') or {}).get('status')!='reference-independent-answer'
 print('PASS: common answers under multiple live source readings, open binding intersection, source withdrawal, no selected identity or new fact.')
finally:p.stdin.close();p.wait()
