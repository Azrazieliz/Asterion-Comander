import json,pathlib,subprocess,hashlib,time,urllib.request,urllib.error,sys
kernel=pathlib.Path(sys.argv[1]).resolve();o=pathlib.Path(sys.argv[3]).resolve();o.mkdir(parents=True,exist_ok=True)
parent=json.loads(pathlib.Path(sys.argv[2]).read_text());ctx=parent['context'];text='Turn the third project into an asynchronous service.'
grant={'memoryBytes':768<<20,'transitions':16,'work':100000,'steps':16384};q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(120):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['state'] not in ('suspended','in_progress'):break
 q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
p.stdin.close();p.wait();(o/'chat-result.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2));c=d['answers']['candidate'];print('native',d['state'],c.get('state'),flush=True);assert c['state']=='native-program-service-source-proposed' and c['sourceRoot']==d['meaning']['utteranceSource']
for f in c['generatedFiles']:
 path=o/f['path'];path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
subprocess.run([sys.executable,'-m','py_compile',o/'source_program.py',o/'service.py'],check=True)
db=o/'isolated.sqlite3';db.unlink(missing_ok=True)
def start():
 proc=subprocess.Popen([sys.executable,'service.py','--port','0','--database',str(db)],cwd=o,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
 line=proc.stdout.readline().strip()
 if not line.startswith('READY '):raise RuntimeError('No real local listening service: '+proc.stderr.read())
 return proc,'http://127.0.0.1:'+line.split()[1]
def send(base,path,body=None):
 req=urllib.request.Request(base+path,data=None if body is None else json.dumps(body).encode(),headers={'Content-Type':'application/json'} if body is not None else {})
 try:
  with urllib.request.urlopen(req,timeout=5) as response:return response.status,json.load(response)
 except urllib.error.HTTPError as error:return error.code,json.load(error)
def inputs(i):
 sa=[i-2,4];sb=[i+6,-1];sc=[1,i-3];ta=[i*2,-i];tb=[4,-2];tc=[i,5]
 x1=7+i+sum(sa);x2=x1+max(sb);x3=x2-sum(sc);y1=x3+max(ta);y2=y1+sum(tb);y3=y2+sum(tc)
 obj={'problem':{'source':{'problem':{'stage1':{'local':7+i,'dependencyValues':sa},'stage2':{'local':0,'dependencyValues':sb},'stage3':{'local':0,'dependencyValues':sc}}},'target':{'problem':{'stage1':{'local':8888,'dependencyValues':ta},'stage2':{'local':0,'dependencyValues':tb},'stage3':{'local':0,'dependencyValues':tc}}}}}
 return obj,{'upstream':{'stage1':x1,'stage2':x2,'stage3':x3},'downstream':{'stage1':y1,'stage2':y2,'stage3':y3}}
proc,base=start();cases=[]
try:
 status,schema=send(base,'/schema');assert status==200 and schema==c['serviceContract'];assert send(base,'/health')[1]['programDigest']==c['programDigest']
 for index,i in enumerate([77,-32,1024]):
  obj,exp=inputs(i);rid=f'independent-job-{index}';code,receipt=send(base,'/jobs',{'requestId':rid,'input':obj});assert code==202;cases.append({'requestId':rid,'input':obj,'expected':exp,'initial':receipt})
 for case in cases:
  for _ in range(100):
   code,receipt=send(base,'/jobs/'+case['requestId']);assert code==200
   if receipt['state'] not in ('queued','running'):break
   time.sleep(.02)
  assert receipt['state']=='completed' and receipt['result']==case['expected'];case['actual']=receipt
  code,duplicate=send(base,'/jobs',{'requestId':case['requestId'],'input':case['input']});assert code==200 and duplicate==receipt
 code,_=send(base,'/jobs',{'requestId':cases[0]['requestId'],'input':cases[1]['input']});assert code==409
 code,_=send(base,'/jobs',{'requestId':'invalid-job-01','input':{'problem':{}}});assert code==422
finally:proc.terminate();proc.wait(timeout=10)
proc,base=start()
try:
 for case in cases:assert send(base,'/jobs/'+case['requestId'])==(200,case['actual'])
finally:proc.terminate();proc.wait(timeout=10)
report={'nativeCandidate':c,'actualLoopbackTcpHTTP':True,'actualAsyncIndependentJobs':cases,'idempotentDuplicateObserved':True,'mismatchedIdentityRejected':True,'badStructuredInputRejected':True,'restartRetainedAllReceipts':True,'externalDeploymentAuthorized':False};(o/'assessment.json').write_text(json.dumps(report,indent=2));print('Verified real loopback HTTP, three independent asynchronous jobs, duplicate identity, malformed input, and persistence across actual service restart.',flush=True)
