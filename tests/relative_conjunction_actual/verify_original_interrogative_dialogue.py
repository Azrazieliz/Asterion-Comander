"""Shared native Japanese original case-evidence and raw source interaction.
Verifies only canonical unmarked two-participant source semantics."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def run(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def ask(text,lang='ja',remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':lang,'objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  res=run(q);assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'language':lang,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'meaning':d.get('meaning')},ensure_ascii=False),flush=True);return d
try:
 a=ask('太郎が本を読む。');assert a['state']=='answered' and a['meaning']['atoms'][0]['arguments']==['太郎','本']
 a=ask('誰が本を読む？');assert a['answers']['status']=='supported' and a['meaning']['atoms'][0]['arguments'][0]=={'var':'answer'} and '太郎' in a['answer'],a
 witnesses=a['meaning']['foreignRoleShape']['sourceInterrogativeEvidence'][0];assert witnesses['originalJapaneseForm']=='誰' and witnesses['independentSourceSenses'] and not witnesses['heldoutUsedForInference']
 a=ask('太郎が何を読む？');assert a['answers']['status']=='supported' and a['meaning']['atoms'][0]['arguments'][1]=={'var':'answer'} and '本' in a['answer'],a
 a=ask('誰が本を読む？',remove=['utterance:'+hashlib.sha256('太郎が本を読む。'.encode()).hexdigest()]);assert a['answers']['status']=='unknown' and not a['answers'].get('solutions'),a
 print('PASS: independently sourced WH slot composition, two role positions and actual fact withdrawal; narrow ordinary Japanese, no general fluency claim.')
finally:p.stdin.close();p.wait()
