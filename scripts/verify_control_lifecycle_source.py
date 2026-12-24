#!/usr/bin/env python3
"""Independent original event traces, actual Python/Java worker execution,
cross-language restart continuity and durable snapshot corruption checks.
Independent cases are not passed to native source construction."""
import argparse,asyncio,hashlib,importlib.util,json,pathlib,subprocess,tempfile
def sha(x):return hashlib.sha256(x).hexdigest()
DRIVER=r'''
import java.util.*;
import java.util.concurrent.*;
import java.nio.file.*;
import org.json.*;
public final class LifecycleAssessment{
 public static void main(String[] args)throws Exception{
  var type=Class.forName(args[0]);Object worker=type.getConstructor(Path.class).newInstance(Path.of(args[1]));
  try{
   JSONArray events=new JSONArray(new String(System.in.readAllBytes(),java.nio.charset.StandardCharsets.UTF_8));
   var submit=type.getMethod("submit",String.class,String.class);List<CompletableFuture<?>> pending=new ArrayList<>();
   for(int i=0;i<events.length();i++){JSONObject event=events.getJSONObject(i);pending.add((CompletableFuture<?>)submit.invoke(worker,event.getString("id"),event.getString("kind")));}
   for(var f:pending)f.join();
   Object result=((CompletableFuture<?>)type.getMethod("snapshot").invoke(worker)).join();System.out.println(result==null?"null":result.toString());
  }finally{((AutoCloseable)worker).close();}
 }
}
'''
def assert_expected(case,result):
 expected=case['expectedOutcomes'];events=case['events'];assert result['records']==case['expectedRecords'],(case,result)
 actual=[[r['before'],r['after'],r['accepted']]for r in result['history']]
 assert actual==expected and len(actual)==len(events),(case,result)
 for row,original in zip(result['history'],events):assert row['id']==original['id'] and row['kind']==original['kind']
 assert result['accepted']==sum(x[2]for x in expected) and result['rejected']==sum(not x[2]for x in expected)
async def python_worker(module,path,events):
 worker=module.LifecycleWorker(path)
 try:
  outcomes=await asyncio.gather(*(worker.submit(e['id'],e['kind'])for e in events))
  state=await worker.snapshot();return state,outcomes
 finally:await worker.close()
def main():
 p=argparse.ArgumentParser();p.add_argument('work',type=pathlib.Path);p.add_argument('held',type=pathlib.Path);p.add_argument('--javac',required=True);p.add_argument('--java',required=True);p.add_argument('--json-jar',required=True);p.add_argument('--report',type=pathlib.Path,required=True);a=p.parse_args()
 work=json.loads(a.work.read_text());held=json.loads(a.held.read_text());reports=[]
 for mechanism in work['lifecycles']:
  assert mechanism['state']=='native-lifecycle-source-proposed' and not mechanism['provenance']['predefinedApplicationFrameworkUsed']
  group=next(g for g in held['groups']if g['objective']==mechanism['originalObjective'])
  with tempfile.TemporaryDirectory(prefix='control-actual-lifecycle-')as tmp:
   root=pathlib.Path(tmp);files={};pins={}
   for f in mechanism['generatedFiles']:
    path=root/f['path'];assert path.parent==root
    raw=f['source'].encode();assert sha(raw)==f['sha256'];path.write_bytes(raw);files[f['language']]=path;pins[f['path']]=f['sha256']
   spec=importlib.util.spec_from_file_location('generated_lifecycle',files['python']);mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
   driver=root/'LifecycleAssessment.java';driver.write_text(DRIVER)
   subprocess.run([a.javac,'-cp',a.json_jar,'-d',str(root),str(files['java']),str(files['java-worker']),str(driver)],check=True,capture_output=True,text=True)
   def java_worker(path,events,fail=False):
    r=subprocess.run([a.java,'-cp',str(root)+':'+a.json_jar,'LifecycleAssessment',files['java-worker'].stem,str(path)],input=json.dumps(events,ensure_ascii=False),capture_output=True,text=True)
    if fail:assert r.returncode!=0 and 'snapshot identity changed' in r.stderr,r.stderr;return None
    if r.returncode:raise RuntimeError('Actual generated Java lifecycle: '+r.stderr)
    return json.loads(r.stdout)
   checks=[]
   for case in group['cases']:
    events=case['events'];pure=mod.apply({'prior':None,'events':events});assert_expected(case,pure)
    native=work['nativeHeld'][mechanism['mechanismDigest']][case['id']];assert_expected(case,native);assert native==pure
    split=len(events)//2
    for direction in ('Python-to-Java-to-Python','Java-to-Python-to-Java'):
     path=root/(case['id']+'-'+direction+'.json')
     if direction.startswith('Python'):
      first,_=asyncio.run(python_worker(mod,path,events[:split]));final=java_worker(path,events[split:]);reopened,_=asyncio.run(python_worker(mod,path,[]))
     else:
      first=java_worker(path,events[:split]);final,_=asyncio.run(python_worker(mod,path,events[split:]));reopened=java_worker(path,[])
     assert len(first['history'])==split;assert_expected(case,final);assert final==reopened==pure
     # Actual byte-level corruption of a copied state envelope is detected.
     damaged=root/('damaged-'+direction+'.json');envelope=json.loads(path.read_text());envelope['payload']+=' ';damaged.write_text(json.dumps(envelope))
     try:mod.LifecycleWorker(damaged);raise AssertionError('Python accepted damaged state')
     except ValueError as e:assert 'snapshot identity changed' in str(e)
     java_worker(damaged,[],fail=True)
     checks.append({'caseId':case['id'],'crossLanguageDirection':direction,'eventCount':len(events),'backgroundWorkersActuallyExecuted':True,'durableRestartContinuity':True,'snapshotCorruptionRejectedByBoth':True,'independentlyAuthored':True})
   reports.append({'mechanismDigest':mechanism['mechanismDigest'],'actualOriginalObjective':mechanism['originalObjective'],'generatedSourcePins':pins,'checks':checks,'javaCompiled':True,'pythonLoadedAndExecuted':True})
 report={'schema':'asterion.control.cross-language-lifecycle-host-assessment/1','originalWorkSha256':sha(a.work.read_bytes()),'independentTraceSha256':sha(a.held.read_bytes()),'reports':reports,'actualHostExecution':True,'androidDeviceExecuted':False,'externalServiceContacted':False,'generalEngineeringQualified':False}
 a.report.write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print(json.dumps({'lifecycles':len(reports),'independentTraces':sum(len(r['checks'])//2 for r in reports),'actualCrossLanguageBackgroundRestartChecks':sum(len(r['checks'])for r in reports),'eventChecks':sum(c['eventCount']for r in reports for c in r['checks']),'ok':True}))
if __name__=='__main__':main()
