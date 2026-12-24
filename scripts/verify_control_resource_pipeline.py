#!/usr/bin/env python3
"""Actual independent concurrent HTTP resource-effect verification. Only
loopback fixture endpoints are contacted. Source construction receives no
fixture data or expected results."""
import argparse,asyncio,collections,functools,hashlib,http.server,importlib.util,json,pathlib,subprocess,sys,tempfile,threading,time
def sha(x):return hashlib.sha256(x).hexdigest()
DATA_ONE=b'first original binary fixture\x00'*8192
DATA_TWO=bytes(range(256))*1024
DATA_RETRY=b'recovered independent original resource\x00'*4096
DATA_SLOW=bytes(range(256))*4096
class Server(http.server.ThreadingHTTPServer):
 daemon_threads=True
 def __init__(self,address,marker):
  super().__init__(address,Handler);self.marker=marker;self.lock=threading.Lock();self.hits=collections.Counter();self.active=0;self.peak=0;self.active_by=collections.Counter();self.peak_by=collections.Counter()
class Handler(http.server.BaseHTTPRequestHandler):
 def log_message(self,*a):pass
 def do_GET(self):
  name=self.path.split('?')[0];key=self.path;server=self.server
  phase=(key.split('?',1)[-1][:1] if name in ("/one","/two") else "")
  with server.lock:
   server.hits[key]+=1;count=server.hits[key];server.active+=1;server.peak=max(server.peak,server.active)
   if phase:server.active_by[phase]+=1;server.peak_by[phase]=max(server.peak_by[phase],server.active_by[phase])
  try:
   if name=='/retry' and count==1:self.send_response(503);self.end_headers();return
   data={'/one':DATA_ONE,'/two':DATA_TWO,'/retry':DATA_RETRY,'/slow':DATA_SLOW}[name]
   self.send_response(200);self.send_header('Content-Length',str(len(data)));self.end_headers()
   if name=='/slow':(server.marker/('slow-'+key.split('?',1)[-1])).write_text('started')
   elif name in ('/one','/two'):time.sleep(.18)
   for i in range(0,len(data),4096):
    self.wfile.write(data[i:i+4096]);self.wfile.flush()
    if name=='/slow':time.sleep(.015)
  except (BrokenPipeError,ConnectionResetError):pass
  finally:
   with server.lock:
    server.active-=1
    if phase:server.active_by[phase]-=1
JAVA=r'''
import java.util.*;
import java.util.concurrent.*;
import java.nio.file.*;
import org.json.*;
public final class ResourceAssessment {
 public static void main(String[] args)throws Exception{
  var type=Class.forName(args[0]);Object runner=type.getConstructor(Path.class,int.class,int.class).newInstance(Path.of(args[1]),2,4000);
  Map<String,CompletableFuture<?>> pending=new LinkedHashMap<>();
  try{
   JSONArray commands=new JSONArray(new String(System.in.readAllBytes(),java.nio.charset.StandardCharsets.UTF_8));
   for(int i=0;i<commands.length();i++){
    JSONObject c=commands.getJSONObject(i);String op=c.getString("op");
    switch(op){
     case "enqueue"->pending.put(c.getString("id"),(CompletableFuture<?>)type.getMethod("enqueue",String.class,String.class,String.class).invoke(runner,c.getString("id"),c.getString("url"),c.getString("destination")));
     case "retry"->pending.put(c.getString("id"),(CompletableFuture<?>)type.getMethod("retry",String.class).invoke(runner,c.getString("id")));
     case "wait"->{JSONArray ids=c.getJSONArray("ids");for(int k=0;k<ids.length();k++)pending.get(ids.getString(k)).join();}
     case "recover-live"->{Path marker=Path.of(c.getString("marker"));long deadline=System.nanoTime()+10_000_000_000L;while(!Files.exists(marker)&&System.nanoTime()<deadline)Thread.sleep(10);if(!Files.exists(marker))throw new IllegalStateException("loopback server did not start active resource");
       if(!((List<?>)type.getMethod("recoverQueued").invoke(runner)).isEmpty())throw new IllegalStateException("recovery duplicated active resource");}

     case "cancel"->{Path marker=Path.of(c.getString("marker"));long deadline=System.nanoTime()+10_000_000_000L;while(!Files.exists(marker)&&System.nanoTime()<deadline)Thread.sleep(10);if(!Files.exists(marker))throw new IllegalStateException("loopback server did not start slow resource");
      ((CompletableFuture<?>)type.getMethod("cancel",String.class).invoke(runner,c.getString("id"))).join();}
     default->throw new IllegalArgumentException(op);
    }
   }
   for(var f:pending.values())f.join();
   Object result=((CompletableFuture<?>)type.getMethod("snapshot").invoke(runner)).join();System.out.println(result==null?"null":result.toString());
  }finally{((AutoCloseable)runner).close();}
 }
}
'''
async def wait_marker(path):
 for _ in range(1000):
  if path.exists():return
  await asyncio.sleep(.01)
 raise RuntimeError('loopback server did not start slow resource')
def state(snapshot,id):return next(r['state']for r in snapshot['records']if r['id']==id)
async def python_phase(mod,root,url,marker,expect,server):
 journal=root/'journal.json';runner=mod.ResourcePipeline(journal,2,4.0)
 try:
  one=await runner.enqueue('p-one',url+'/one?p-one',root/'p-one.bin');two=await runner.enqueue('p-two',url+'/two?p-two',root/'p-two.bin')
  await asyncio.gather(one,two);snap=await runner.snapshot()
  assert state(snap,'p-one')==expect['successState'] and state(snap,'p-two')==expect['successState']
  assert (root/'p-one.bin').read_bytes()==DATA_ONE and (root/'p-two.bin').read_bytes()==DATA_TWO
  with server.lock:assert server.peak_by['p']>=2,'actual Python effect requests did not overlap'
  retry_path=root/'retry.bin';retry_path.write_bytes(b'previous exact destination')
  retry=await runner.enqueue('retry',url+'/retry?retry',retry_path);await retry;snap=await runner.snapshot()
  assert state(snap,'retry')==expect['failureState'] and retry_path.read_bytes()==b'previous exact destination'
  slow_path=root/'p-slow.bin';slow_path.write_bytes(b'previous slow destination')
  slow=await runner.enqueue('p-slow',url+'/slow?p-slow',slow_path)
  await wait_marker(marker/'slow-p-slow');assert not await runner.recover_queued(),'recovery duplicated a live resource';await runner.cancel('p-slow');await slow
  snap=await runner.snapshot();assert state(snap,'p-slow')==expect['cancellationState'] and slow_path.read_bytes()==b'previous slow destination'
 finally:await runner.close()
 return journal
async def python_reopen(mod,journal,server):
 with server.lock:prior=sum(server.hits.values())
 runner=mod.ResourcePipeline(journal,2,4.0)
 try:
  recovered=await runner.recover_queued();assert not recovered
  snap=await runner.snapshot()
 finally:await runner.close()
 with server.lock:assert sum(server.hits.values())==prior
 return snap
def main():
 p=argparse.ArgumentParser();p.add_argument('work',type=pathlib.Path);p.add_argument('held',type=pathlib.Path);p.add_argument('--javac',required=True);p.add_argument('--java',required=True);p.add_argument('--json-jar',required=True);p.add_argument('--report',type=pathlib.Path,required=True);a=p.parse_args()
 x=json.loads(a.work.read_text());held=json.loads(a.held.read_text());reports=[]
 for mechanism in x['mechanisms']:
  expect=next(g for g in held['groups']if g['objective']==mechanism['originalObjective'])
  assert mechanism['contract']['effectPipeline']['dataflow'][0]['primitive']=='read-http-stream' and not mechanism['externalEffectsAuthorized']
  with tempfile.TemporaryDirectory(prefix='actual-generated-resource-')as tmp:
   root=pathlib.Path(tmp);files={};pins={}
   for f in mechanism['generatedFiles']:
    path=root/f['path'];assert path.parent==root;raw=f['source'].encode();assert sha(raw)==f['sha256'];path.write_bytes(raw);files[f['language']]=path;pins[f['path']]=f['sha256']
   sys.path.insert(0,str(root))
   for name in ('lifecycle','resource_pipeline'):sys.modules.pop(name,None)
   spec=importlib.util.spec_from_file_location('resource_pipeline',files['python-effects']);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
   driver=root/'ResourceAssessment.java';driver.write_text(JAVA)
   subprocess.run([a.javac,'-cp',a.json_jar,'-d',str(root),str(files['java']),str(files['java-worker']),str(files['java-effects']),str(driver)],check=True,capture_output=True,text=True)
   marker=root/'markers';marker.mkdir();server=Server(('127.0.0.1',0),marker);thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
   url=f'http://127.0.0.1:{server.server_port}'
   try:
    journal=asyncio.run(python_phase(module,root,url,marker,expect,server))
    with server.lock:python_peak=server.peak_by["p"]
    (root/'j-slow.bin').write_bytes(b'previous java slow destination')
    commands=[{'op':'retry','id':'retry'},{'op':'wait','ids':['retry']},
      {'op':'enqueue','id':'j-one','url':url+'/one?j-one','destination':str(root/'j-one.bin')},{'op':'enqueue','id':'j-two','url':url+'/two?j-two','destination':str(root/'j-two.bin')},{'op':'wait','ids':['j-one','j-two']},
      {'op':'enqueue','id':'j-slow','url':url+'/slow?j-slow','destination':str(root/'j-slow.bin')},{'op':'recover-live','marker':str(marker/'slow-j-slow')},{'op':'cancel','id':'j-slow','marker':str(marker/'slow-j-slow')}]
    r=subprocess.run([a.java,'-cp',str(root)+':'+a.json_jar,'ResourceAssessment',files['java-effects'].stem,str(journal)],input=json.dumps(commands),capture_output=True,text=True)
    if r.returncode:raise RuntimeError('actual generated Java effect pipeline: '+r.stderr)
    final=json.loads(r.stdout);assert state(final,'retry')==expect['successState']
    assert (root/'retry.bin').read_bytes()==DATA_RETRY
    for id,data in [('j-one',DATA_ONE),('j-two',DATA_TWO)]:
     assert state(final,id)==expect['successState'] and (root/(id+'.bin')).read_bytes()==data
    assert state(final,'j-slow')==expect['cancellationState'] and (root/'j-slow.bin').read_bytes()==b'previous java slow destination'
    with server.lock:java_peak=server.peak_by['j'];assert java_peak>=2;hits=dict(server.hits);assert hits['/retry?retry']==2
    reopened=asyncio.run(python_reopen(module,journal,server));assert reopened==final
    reports.append({'mechanismDigest':mechanism['mechanismDigest'],'originalObjective':mechanism['originalObjective'],'sourcePins':pins,'compiledJava':True,'executedPython':True,'pythonPeakConcurrentHttpRequests':python_peak,'javaPeakConcurrentHttpRequests':java_peak,'exactResourceBytesVerified':5,'actualCancellationPreservedDestination':2,'liveRecoveryPreservedActiveWork':True,'actualFailurePreservedDestination':True,'actualCrossLanguageRetryAndRestart':True,'terminalRecoverDidNotDuplicateRequests':True,'localHttpRequests':hits})
   finally:server.shutdown();server.server_close();sys.path.remove(str(root))
 report={'schema':'asterion.control.generated-resource-pipeline-host-assessment/1','originalWorkSha256':sha(a.work.read_bytes()),'independentlyAuthoredHostRequirementsSha256':sha(a.held.read_bytes()),'actualHostExecution':True,'actualConcurrentHttpEffects':True,'loopbackOnly':True,'externalServiceContacted':False,'androidDeviceExecuted':False,'generalEngineeringQualified':False,'reports':reports}
 a.report.write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print(json.dumps({'mechanisms':len(reports),'exactResourceDownloads':sum(r['exactResourceBytesVerified']for r in reports),'actualCancellationChecks':sum(r['actualCancellationPreservedDestination']for r in reports),'crossLanguageRestartAndRetry':len(reports),'externalServiceContacted':False,'ok':True}))
if __name__=='__main__':main()
