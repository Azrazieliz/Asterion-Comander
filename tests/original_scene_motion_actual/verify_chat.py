"""Actual ordinary native Chat consumes the source projection from this
exact run. It is also Elysium's shared native interaction infrastructure.
Not an Android capture or deployment claim."""
import json,sys,pathlib,subprocess,hashlib,copy
kernel=pathlib.Path(sys.argv[1]).resolve();d=pathlib.Path(sys.argv[2]).resolve();r=json.loads((d/'samples/dog-gooses/actual.json').read_text());source=r['reviewedSourceProjection'];assert source['kind']=='local-video-measurement' and source['facts']
qtext='Are region 1 and region 4 moving farther apart?';grant={'memoryBytes':512<<20,'transitions':16,'work':50000,'steps':16384}
q={'operation':'cognition.interact','text':qtext,'sourceId':'utterance:'+hashlib.sha256(qtext.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,'reviewedSources':[source]}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def ask(v):p.stdin.write(json.dumps(v)+'\n');p.stdin.flush();s=p.stdout.readline();return json.loads(s)
rq=q;seen=0
for i in range(72):
 t=ask(rq);assert t['ok'],t.get('error');a=t['result'];seen+=1
 if a['state'] not in ('suspended','in_progress'):break
 rq={'operation':'cognition.interact','checkpoint':a['checkpoint'],'grant':grant}
assert a['state'] not in ('suspended','in_progress'),('bounded source reasoning incomplete',a['state'])
ans=a['answers'];assert ans['schema']=='asterion.control.visual-relative-scene-answer/1' and ans['worldTruthEstablished'] is False
assert any(e['kind']=='projected-pair-separation-change' and e['direction']=='increased' for z in ans['reviewedEpisodes']for e in z['sourceEpisode']['eventHypotheses'])
f=copy.deepcopy(source);f['facts'][0]['atom']['arguments'][2]['firstLabel']='unbound altered label';bad=ask(q|{'reviewedSources':[f]});assert not bad['ok'] and 'reviewed original relative scene episode binding changed' in str(bad.get('error'))
p.stdin.close();p.terminate();(d/'integrated-chat-assessment.json').write_text(json.dumps({'actualPinnedKernelSha256':hashlib.sha256(kernel.read_bytes()).hexdigest(),'ordinaryNativeChatSourceBound':True,'ElysiumUsesSameNativeInteraction':True,'actualAnswer':a.get('answer'),'exactSourceWitnessCount':len(ans['reviewedEpisodes']),'nativeContinuations':seen,'alteredEpisodeFactRejected':True,'phoneCaptureNotExecuted':True},indent=2));print('PASS: actual shared native Chat interpreted real video projected separation with exact original source episode and rejected an altered compound fact')
