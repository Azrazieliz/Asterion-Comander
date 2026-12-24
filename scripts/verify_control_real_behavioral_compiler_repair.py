#!/usr/bin/env python3
"""Actual original public source compile and isolated native-proposed repair.
The external host runner uses only native bound declaration and generated
probes. Independent source-specific driver is withheld until selection."""
import argparse,pathlib,json,hashlib,subprocess,base64,concurrent.futures,time,os
def sha(value):return hashlib.sha256(value).hexdigest()
def run(cmd):return subprocess.run(list(map(str,cmd)),capture_output=True,text=True)
def write(path,value):path.write_text(json.dumps(value,indent=2)+"\n")
RUNNER=r'''
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.util.Base64;
public final class NativeGeneratedProbeRunner {
 public static void main(String[] args) throws Exception {
  Method target=Class.forName(args[0]).getMethod(args[1],String.class);
  Method reference=Class.forName(args[2]).getMethod(args[3],String.class);
  for(int i=4;i<args.length;i++){
   String text=new String(Base64.getDecoder().decode(args[i]),StandardCharsets.UTF_8);
   String observed;boolean success=true;
   try{Object result=target.invoke(null,text);observed=result instanceof Boolean?result.toString():"error";}
   catch(ReflectiveOperationException ex){observed="error";}
   try{reference.invoke(null,text);}catch(ReflectiveOperationException ex){success=false;}
   System.out.println(observed+","+success);
  }
 }
}
'''
def native(kernel,q):
 with subprocess.Popen([str(kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p:
  n=0;started=time.monotonic()
  while True:
   p.stdin.write(json.dumps(q)+"\n");p.stdin.flush();r=json.loads(p.stdout.readline());n+=1
   if not r["ok"]:raise RuntimeError(r)
   v=r["result"]
   if v.get("complete"):break
   b=v.get("blocker")
   if b and b.get("kind")in ("memory","interrupted","cancelled"):raise RuntimeError(b)
   cp=v.get("checkpoint");assert cp and q.get("checkpoint")!=cp;q["checkpoint"]=cp
  return v,n,time.monotonic()-started
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--lanes",type=int,required=True);a=p.parse_args()
 root=a.source.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=True)
 manifest=json.loads((root/"manifest.json").read_text());files={}
 for name,digest in manifest["sourceFilesSha256"].items():
  b=(root/"src"/name).read_bytes();assert sha(b)==digest;files[name]=b
 objective='This is a bit of an edge case, but Float.parseFloat("2.") returns the value 2.0f as expected, while NumberUtils.isParseable("2.") returns false.'
 q={"operation":"cognition.engineering.repository.objective_repair","snapshot":{"repositoryId":"apache/commons-lang","revision":"3.12.0-original-source","files":[{"path":n,"source":v.decode()}for n,v in files.items()]},"probeObjective":objective,"grant":{"work":128,"steps":4096,"memoryBytes":805306368}}
 result,n,seconds=native(a.kernel,q);write(out/"plan-result.json",result)
 print(json.dumps({"state":result["state"],"nativeQuanta":n,"elapsedSeconds":seconds,"candidateCount":len(result.get("plan",{}).get("candidateEdits",[]))}),flush=True)
 assert result["state"]=="objective-compiler-behavioral-frontier-proposed"
 plan=result["plan"];entry=plan["entry"];reference=plan["reference"];probes=plan["probes"]
 runner=out/"NativeGeneratedProbeRunner.java";runner.write_text(RUNNER);runner_classes=out/"runner-classes";runner_classes.mkdir(exist_ok=True)
 c=run([a.javac,"--release","8","-d",runner_classes,runner]);assert c.returncode==0,c.stderr
 original=root/"original-classes";assert original.is_dir()
 def replay(classes):
  cp=os.pathsep.join(map(str,[classes,original,runner_classes]))
  cmd=[a.java,"-cp",cp,"NativeGeneratedProbeRunner",entry["type"],entry["symbol"],reference["class"],reference["method"]]+[base64.b64encode(row["input"].encode()).decode()for row in probes]
  r=run(cmd);lines=r.stdout.splitlines()
  if r.returncode or len(lines)!=len(probes):return None,sha((r.stderr+r.stdout).encode())
  parsed=[]
  for line in lines:
   bits=line.split(",")
   if len(bits)!=2 or bits[0]not in ("true","false")or bits[1]not in ("true","false"):return None,sha((r.stderr+r.stdout).encode())
   parsed.append([x=="true"for x in bits])
  return parsed,sha(r.stdout.encode())
 baseline_values,baseline_hash=replay(original);assert baseline_values is not None
 baseline=[{"input":p["input"],"original":v[0],"referenceSuccess":v[1]}for p,v in zip(probes,baseline_values)]
 write(out/"baseline-observations.json",baseline)
 def compile_candidate(candidate):
  edit=candidate["edit"];source=files[edit["sourcePath"]];assert sha(source)==edit["beforeSha256"]
  start,end=edit["span"];assert source[start:end].decode()==edit["before"]
  changed=source[:start]+edit["replacement"].encode()+source[end:];assert sha(changed)==edit["afterSha256"]
  job=out/"candidates"/candidate["candidateId"];src=job/"src"/edit["sourcePath"];src.parent.mkdir(parents=True,exist_ok=True);src.write_bytes(changed);classes=job/"classes";classes.mkdir(exist_ok=True)
  c=run([a.javac,"--release","8","-cp",original,"-d",classes,src]);(job/"compiler.log").write_text(c.stdout+c.stderr)
  r={"candidateId":candidate["candidateId"],"sourceSha256":sha(changed),"compiled":c.returncode==0,"compilerExitCode":c.returncode,"compilerDiagnosticsSha256":sha((c.stdout+c.stderr).encode()),"executed":False,"outputs":[]}
  if c.returncode==0:
   vals,digest=replay(classes);r.update(executed=vals is not None,outputSha256=digest,outputs=[] if vals is None else [x[0]for x in vals])
   if vals is not None:assert [x[1]for x in vals]==[x[1]for x in baseline_values]
  return r
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as pool:
  observations=[]
  for i,r in enumerate(pool.map(compile_candidate,plan["candidateEdits"])):
   observations.append(r)
   if (i+1)%10==0:print(json.dumps({"compiledFrontierCandidates":i+1,"total":len(plan["candidateEdits"])}),flush=True)
 write(out/"candidate-observations.json",observations)
 assessment,an,at=native(a.kernel,{"operation":"cognition.engineering.repository.behavioral_compiler_assess","plan":plan,"planDigest":result["planDigest"],"baseline":baseline,"observations":observations,"grant":{"memoryBytes":256<<20}})
 write(out/"native-selection.json",assessment);selected=assessment.get("selectedCandidate")
 print(json.dumps({"state":assessment["state"],"selected":None if selected is None else selected["edit"],"nativeGeneratedProbes":len(probes)}),flush=True)
 independent=None
 if selected:
  e=selected["edit"];changed=files[e["sourcePath"]][:e["span"][0]]+e["replacement"].encode()+files[e["sourcePath"]][e["span"][1]:]
  full=out/"full-candidate-source"/e["sourcePath"];full.parent.mkdir(parents=True,exist_ok=True);full.write_bytes(changed)
  classes=out/"full-candidate-classes";classes.mkdir(exist_ok=True)
  source_list=out/"full-sources.txt";source_list.write_text("\n".join(str(full if n==e["sourcePath"] else root/"src"/n)for n in files)+"\n")
  c=run([a.javac,"--release","8","-d",classes,"@"+str(source_list)]);(out/"full-compiler.log").write_text(c.stdout+c.stderr)
  independent={"fullRepositoryCompiled":c.returncode==0,"originalSourceFileCount":len(files),"actualCompilerDiagnosticsSha256":sha((c.stdout+c.stderr).encode())}
  if c.returncode==0:
   # This independent development-authored driver was never sent to native
   # or the candidate execution/selection pipeline above.
   driver=root/"IndependentOriginalIssue.java";cc=run([a.javac,"--release","8","-cp",classes,"-d",classes,driver]);assert cc.returncode==0,cc.stderr
   test=run([a.java,"-cp",classes,"IndependentOriginalIssue"]);assert test.returncode==0,test.stderr
   independent.update(executed=True,driverSha256=sha(driver.read_bytes()),**json.loads(test.stdout))
 report={"schema":"asterion.control.real-behavioral-compiler-repair-assessment/1","originalSource":manifest["originalSource"],"originalSourceArtifactSha256":manifest["artifactSha256"],"originalIssue":manifest["issue"],"sourceFileCount":len(files),"sourceBytes":manifest["sourceBytes"],"originalEntrySupplied":False,"nativePlanDigest":result["planDigest"],"nativePlanQuanta":n,"nativePlanElapsedSeconds":seconds,"nativeCandidateCount":len(observations),"actualCompiledCandidates":sum(x["compiled"]for x in observations),"actualExecutedCandidates":sum(x["executed"]for x in observations),"nativeGeneratedProbeCount":len(probes),"baselineOutputSha256":baseline_hash,"nativeSelection":assessment,"independentFinalExecution":independent,"independentDriverWithheldFromNative":True,"originalRepositoryModified":False,"generalEngineeringQualified":False}
 write(out/"assessment.json",report);print(json.dumps({"actualFullRepositoryCompiled":None if independent is None else independent["fullRepositoryCompiled"],"independentFinal":independent}),flush=True)
 if not independent or not independent.get("executed")or independent.get("failures")!=0:raise SystemExit(1)
if __name__=="__main__":main()
