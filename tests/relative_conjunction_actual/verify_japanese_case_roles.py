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
 st=run({'operation':'cognition.language.native_japanese_case_role_status'});assert st['ok'];d=st['result'];e=d['originalIndependentEvaluation'];assert e['heldoutOriginalSentences']==543 and e['heldoutObservedRoleSupported']==60 and e['heldoutOriginalBareFormSourceAttested']==8 and not e['heldoutParametersUpdated'] and not e['generalLanguageQualified']
 a=ask('太郎が本を読む。');assert a['state']=='answered' and a['meaning']['atoms'][0]['predicate']=='ja:unmarked:読む' and a['meaning']['atoms'][0]['arguments']==['太郎','本'];assert not a['meaning']['foreignRoleShape']['sourceTemporalAndPolarityScopeQualified'];assert a['meaning']['foreignRoleShape']['completeSourceCoverage']
 a=ask('太郎が本を読む？');assert a['state']=='answered' and a['meaning']['act']=='query' and a['answers']['status']=='supported';assert a['meaning']['foreignRoleShape']['sourceSpeechForce']['force']=='question'
 a=ask('太郎が魚を読む？');assert a['answers']['status']=='unknown' and a['meaning']['act']=='query';assert not any(f['atom']['predicate']=='ja:unmarked:読む' and f['atom']['arguments']==['太郎','魚'] for f in context['knowledge']['bases'])
 a=ask('猫が魚を見る。');assert a['state']=='answered' and a['meaning']['atoms'][0]['predicate']=='ja:unmarked:見る' and a['meaning']['atoms'][0]['arguments']==['猫','魚']
 a=ask('猫が魚を見る？');assert a['state']=='answered' and a['answers']['status']=='supported'
 a=ask('太郎が本を読む？',remove=['utterance:'+hashlib.sha256('太郎が本を読む。'.encode()).hexdigest()]);assert a['answers']['status']=='unknown'
 a=ask('猫が魚を見る？');assert a['answers']['status']=='supported'
 print('PASS: original source Japanese case-role acquisition, exact raw source composition, independent entities and source withdrawal.')
finally:p.stdin.close();p.wait()
