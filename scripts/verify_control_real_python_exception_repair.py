#!/usr/bin/env python3
"""Actual original Python package, native source-visible exception boundary
frontier, complete isolated interpreter observations and withheld final checks."""
import argparse,pathlib,json,hashlib,subprocess,sys,os,concurrent.futures,shutil
from verify_control_real_behavioral_compiler_repair import native,sha,write
RUNNER=r'''
import sys, json, importlib
request=json.load(sys.stdin);plan=request["plan"];entry=plan["entry"]
target=getattr(importlib.import_module(entry["module"]),entry["symbol"])
base=getattr(__import__("builtins"),plan["originalReportedBaseException"])
subclass=type(plan["originalReportedSubclass"],(base,),{})
def observe(probe,mode):
 def records():
  for i in range(probe["prefixLength"]):yield plan["originalReportedYieldValue"] if i==0 else plan["originalReportedYieldValue"]+":"+str(i)
  error={"reported-subclass":subclass,"reported-base":base,"other-exception":RuntimeError,"none":None}[probe["sourceException"]]
  if error is not None:raise error(plan["originalReportedExceptionMessage"])
 try:return {"kind":"return","value":list(target(records(),probe["indices"],**{entry["booleanKeyword"]:mode}))}
 except Exception as e:return {"kind":"error","type":type(e).__name__,"message":str(e)}
print(json.dumps([{"probe":probe,"original":observe(probe,True),"reference":observe(probe,False)}for probe in plan["probes"]]))
'''
INDEPENDENT=r'''
from more_itertools import extract
from itertools import count
import json
class PacketFailure(ValueError):pass
class CorruptRecord(ValueError):pass
def observe(values,exc,indices,monotonic):
 def events():
  yield from values
  if exc:raise exc("independent source interruption")
 try:return ("return",list(extract(events(),indices,monotonic=monotonic)))
 except Exception as e:return ("error",type(e).__name__,str(e))
checks=failures=0
for length in (0,1,3,7):
 values=[("entry",i)for i in range(length)]
 for exc in (None,ValueError,PacketFailure,CorruptRecord,RuntimeError):
  for indices in ([],[0],[length],[length+2],[0,0],[0,length],[0,2,2,6]):
   checks+=1
   reference=observe(values,exc,indices,False);actual=observe(values,exc,indices,True)
   if actual!=reference:failures+=1
for indices in ([-1],[2,1],[0,-1]):
 checks+=1
 try:list(extract([1,2,3],indices,monotonic=True));failures+=1
 except ValueError:pass
checks+=1
if list(extract(count(),[0,10,10,100],monotonic=True))!=[0,10,10,100]:failures+=1
checks+=1
if list(extract("abcdef",[2,0,2],monotonic=False))!=["c","a","c"]:failures+=1
print(json.dumps({"checks":checks,"failures":failures}))
'''
def main():
 p=argparse.ArgumentParser()
 for name in("kernel","source","out"):p.add_argument("--"+name,type=pathlib.Path,required=True)
 p.add_argument("--lanes",type=int,required=True);a=p.parse_args();root=a.source.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=True)
 manifest=json.loads((root/"manifest.json").read_text());files={}
 for name,digest in manifest["sourceFilesSha256"].items():
  b=(root/"src"/name).read_bytes();assert sha(b)==digest;files[name]=b
 objective="""Both modes should propagate the original input iterator exception instead of translating a valid index failure.
from more_itertools import extract
class RecordError(ValueError):
    pass
def records():
    yield "first"
    raise RecordError("record decoding failed")
for monotonic in (False, True):
    list(extract(records(), [1], monotonic=monotonic))
"""
 q={"operation":"cognition.engineering.repository.objective_repair","snapshot":{"repositoryId":"more-itertools/more-itertools","revision":manifest["originalCommit"],"files":[{"path":n,"source":v.decode()}for n,v in files.items()]},"probeObjective":objective,"grant":{"work":128,"steps":4096,"memoryBytes":512<<20}}
 result,n,seconds=native(a.kernel,q);write(out/"plan-result.json",result);assert result["state"]=="objective-compiler-exception-frontier-proposed",result
 plan=result["plan"];print(json.dumps({"nativeQuanta":n,"nativeElapsedSeconds":seconds,"candidateCount":len(plan["candidateEdits"]),"nativeGeneratedProbes":len(plan["probes"]),"inferredReachableFunctions":plan["inferredReachableFunctions"]}),flush=True)
 runner=out/"NativeExceptionReplay.py";runner.write_text(RUNNER)
 def replay(source):
  r=subprocess.run([sys.executable,"-B",str(runner)],input=json.dumps({"plan":plan}),capture_output=True,text=True,env={**os.environ,"PYTHONPATH":str(source),"PYTHONDONTWRITEBYTECODE":"1"})
  if r.returncode:return None,sha((r.stderr+r.stdout).encode())
  vals=json.loads(r.stdout);assert len(vals)==len(plan["probes"]);return vals,sha(r.stdout.encode())
 baseline,h=replay(root/"src");assert baseline is not None;write(out/"baseline.json",baseline)
 def compile_candidate(candidate):
  edit=candidate["edit"];source=files[edit["sourcePath"]];a,b=edit["span"];assert sha(source)==edit["beforeSha256"] and source[a:b].decode()==edit["before"]
  changed=source[:a]+edit["replacement"].encode()+source[b:];assert sha(changed)==edit["afterSha256"]
  job=out/"candidates"/candidate["candidateId"];src=job/"src";src.mkdir(parents=True,exist_ok=True)
  diagnostics=[];compiled=True
  for path,raw in files.items():
   dest=src/path;dest.parent.mkdir(parents=True,exist_ok=True);data=changed if path==edit["sourcePath"]else raw;dest.write_bytes(data)
   try:compile(data,path,"exec")
   except Exception as ex:compiled=False;diagnostics.append(str(ex))
  report={"candidateId":candidate["candidateId"],"sourceSha256":sha(changed),"compiled":compiled,"compilerDiagnosticsSha256":sha("\n".join(diagnostics).encode()),"executed":False,"outputs":[]}
  if compiled:
   rows,output_sha=replay(src);report.update(executed=rows is not None,outputSha256=output_sha,outputs=[]if rows is None else [x["original"]for x in rows])
   if rows is not None:assert [x["probe"]for x in rows]==plan["probes"]
  return report
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as e:observations=list(e.map(compile_candidate,plan["candidateEdits"]))
 write(out/"candidate-observations.json",observations)
 assessment,_,_=native(a.kernel,{"operation":"cognition.engineering.repository.exception_scope_assess","plan":plan,"planDigest":result["planDigest"],"baseline":baseline,"observations":observations,"grant":{"memoryBytes":128<<20}})
 write(out/"native-selection.json",assessment);selected=assessment["selectedCandidate"];independent=None
 print(json.dumps({"state":assessment["state"],"selected":None if selected is None else selected["edit"]}),flush=True)
 if selected:
  src=out/"candidates"/selected["candidateId"]/"src";driver=out/"IndependentExceptionTest.py";driver.write_text(INDEPENDENT)
  def test(source):
   r=subprocess.run([sys.executable,"-B",str(driver)],capture_output=True,text=True,env={**os.environ,"PYTHONPATH":str(source),"PYTHONDONTWRITEBYTECODE":"1"});assert r.returncode==0,r.stderr;return json.loads(r.stdout)
  before=test(root/"src");after=test(src);independent={"originalFullPackageCompiled":all(compile(b,n,"exec")is not None for n,b in files.items()),"candidateFullPackageCompiled":all(compile((src/n).read_bytes(),n,"exec")is not None for n in files),"actualPackageSourceFiles":len(files),"driverSha256":sha(driver.read_bytes()),"original":before,"candidate":after}
 report={"schema":"asterion.control.real-python-exception-repair-assessment/1","originalSource":manifest,"originalEntrySupplied":False,"nativePlanDigest":result["planDigest"],"nativeCandidateCount":len(observations),"actualCompiledCandidates":sum(r["compiled"]for r in observations),"actualExecutedCandidates":sum(r["executed"]for r in observations),"nativeGeneratedProbes":len(plan["probes"]),"nativeSelection":assessment,"independentFinalExecution":independent,"independentDriverWithheldFromNative":True,"originalRepositoryModified":False,"generalEngineeringQualified":False}
 write(out/"assessment.json",report);print(json.dumps({"independentFinal":independent}),flush=True)
 if not independent or independent["candidate"]["failures"]!=0:raise SystemExit(1)
if __name__=="__main__":main()
