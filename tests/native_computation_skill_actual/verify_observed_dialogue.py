import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['context'];obs=json.loads(pathlib.Path(sys.argv[3]).read_text());o=pathlib.Path(sys.argv[4]).resolve();o.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'memoryBytes':768<<20,'steps':31,'work':31,'transitions':12}
def call(q,expected_ok=True):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok']==expected_ok,res.get('error');return res['result'] if expected_ok else res.get('error')
def talk(text,ctx,t):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 for i in range(500):
  d=call(q)
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 assert d['state']=='answered',d.get('blocker');print(text[:90],d['answers'].get('status'),flush=True);return d
created=talk('Create native skill observed-chain from the first project and the second project linking step1:/stage3 to step2:/problem/stage1/local',ctx,1);ctx=created['context']
# Use the actual previously executed crawler worker receipt and exercise
# the actual native semantic admission, then copy the same host observation
# record fields as ControlIntegrationServices.admit. No outside request is
# sent by this fixture and the original source payload remains exact.
root='acquired:'+obs['payloadSha256'];plan={'request_id':obs['requestId'],'capability':obs['capability'],'revision':obs['revision'],'access':obs['access']}
admission=call({'operation':'cognition.integration.observe','receipt':obs,'plan':plan,'sourceRoot':root,'knowledge':ctx['knowledge'],'grant':grant});assert admission['state']=='observed' and admission['actualReceiptObserved'];ctx['knowledge']=admission['knowledge'];ctx['discourse']['lastEvidenceObservationKind']='single';ctx['discourse']['lastIntegrationObservation']={'receipt':obs,'sourceRoot':root,'originalSource':'utterance:'+hashlib.sha256(b'isolated original crawler goal').hexdigest()}
inputs={'step1':{'problem':{'stage1':{'dependencyValues':[7,11]},'stage2':{'local':0,'dependencyValues':[3,-2]},'stage3':{'local':0,'dependencyValues':[5,1]}}},'step2':{'problem':{'stage1':{'dependencyValues':[4,8]},'stage2':{'local':0,'dependencyValues':[6,2]},'stage3':{'local':0,'dependencyValues':[9,3]}}}}
bindings=[{'requestId':'latest','payloadPath':'/captured','stageId':'step1','inputPath':'/problem/stage1/local'}]
actual=talk('Run native skill observed-chain with observed '+json.dumps({'inputs':inputs,'bindings':bindings}),ctx,2);a=actual['answers'];assert a['status']=='native-computation-skill-executed';assert a['observationBindingReceipt']['body']['externalInputDigest']==a['execution']['externalInputDigest'];assert a['observationBindingReceipt']['body']['bindings'][0]['originalReceiptSha256']==obs['payloadSha256'];assert root in actual['meaning']['operandSources'];v=obs['payload']['captured'];x1=v+18;x2=x1+3;x3=x2-6;y1=x3+8;y2=y1+8;y3=y2+12;expected={'step1':{'stage1':x1,'stage2':x2,'stage3':x3},'step2':{'stage1':y1,'stage2':y2,'stage3':y3}};assert a['execution']['results']==expected
# A source record by itself must not authorize use: removing the admitted
# semantic knowledge while retaining the copied raw receipt causes rejection.
bad=dict(ctx);bad['knowledge']=created['context']['knowledge'];# actual context was mutated above; reconstruct prior source knowledge from original stored project.
bad['knowledge']=json.loads(pathlib.Path(sys.argv[2]).read_text())['context']['knowledge'];text='Run native skill observed-chain with observed '+json.dumps({'inputs':inputs,'bindings':bindings});q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(b'unadmitted receipt').hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:bad[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in bad}};denied=call(q);assert denied['state']!='answered' and 'no retained actual connector read receipts' in json.dumps(denied.get('blocker')),denied.get('blocker')
p.stdin.close();p.wait();(o/'observed-dialogue-assessment.json').write_text(json.dumps({'actualNativeCreationStatus':created['answers']['status'],'actualNativeObservedExecutionStatus':a['status'],'actualNativeBindingReceipt':a['observationBindingReceipt'],'actualNativeExecution':a['execution'],'sourceRoot':root,'actualSemanticAdmission':{k:admission[k] for k in ('state','sourceRoot','actualReceiptObserved','addedSourceAttributedFacts','payloadSha256')},'independentlyCalculatedExpected':expected,'unadmittedDuplicateRawReceiptRejected':True,'actualAnswer':actual['answer']},indent=2));print('verified ordinary native skill invocation consumes actual admitted crawler receipt without copied value',flush=True)
