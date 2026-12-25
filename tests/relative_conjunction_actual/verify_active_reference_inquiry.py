"""Shared native Japanese original case-evidence and raw source interaction.
Verifies only canonical unmarked two-participant source semantics."""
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
 context=d['context'];(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'language':lang,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'meaning':d.get('meaning')},ensure_ascii=False),flush=True);return d
try:
 a=ask('Atlas is a relay.');assert a['state']=='answered'
 a=ask('Nova is not a relay.');assert a['state']=='answered'
 a=ask('Atlas owns Nova.');assert a['state']=='answered'
 a=ask('Does it serve Paris?');detail=a['blocker']['detail'];active=detail['activeEvidenceQuestion'];assert active['plan']['schema']=='asterion.control.active-contrastive-inquiry/1' and set(active['plan']['options'])=={'atlas','nova'} and active['plan']['ifYes']==['atlas'] and active['plan']['ifNo']==['nova'];assert active['question'] and not active['plan']['externalEffectsAuthorized']
 v=ask('Yes.');assert v['meaning']['clarifiedBy']['value']=='atlas' and v['answers']['status']=='supported';assert v['meaning']['clarifiedBy']['evidenceReferenceSelection']['sourceGroundedDecision']['sourceSilenceIsNotNegative']
 print('PASS: ordinary uncertain pronoun produces question learned from current opposing facts; an actual yes selects its source-grounded reference and resumes the original question.')
finally:p.stdin.close();p.wait()
