#!/usr/bin/env python3
"""Actual original source compile and isolated native-proposed lexical repair.
The reporter's constructor and invocation, not a manually bound entry,
establish the native frontier. Independent final evaluation is withheld."""
import argparse,pathlib,json,hashlib,subprocess,base64,concurrent.futures,os
from verify_control_real_behavioral_compiler_repair import sha,run,write,native
RUNNER=r'''
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.util.Base64;
public final class NativeInstanceProbeRunner {
 static String decode(String s){return new String(Base64.getDecoder().decode(s),StandardCharsets.UTF_8);}
 public static void main(String[] args) throws Exception {
  Class<?> owner=Class.forName(args[0]);
  Method target=owner.getMethod(args[1],String.class);
  Method reference=Class.forName(args[2]).getMethod(args[3],String.class);
  int n=Integer.parseInt(args[4]);String[] constructor=new String[n];
  for(int i=0;i<n;i++)constructor[i]=decode(args[5+i]);
  Object instance=owner.getConstructor(String[].class).newInstance((Object)constructor);
  for(int i=5+n;i<args.length;i++){
   String text=decode(args[i]);String actual;boolean success=true;
   try{Object result=target.invoke(instance,text);actual=result instanceof Boolean?result.toString():"error";}
   catch(ReflectiveOperationException ex){actual="error";}
   try{reference.invoke(null,text);}catch(ReflectiveOperationException ex){success=false;}
   System.out.println(actual+","+success);
  }
 }
}
'''
INDEPENDENT=r'''
import org.apache.commons.validator.UrlValidator;
public class IndependentOriginalIssue {
 public static void main(String[] args){
  UrlValidator u=new UrlValidator(new String[]{"http","https"});
  int rows=0,fail=0;
  String[] valid={"http://tech.yahoo.com/rc/desktops/102;_ylt=Ao8yevQHlZ4On0O3ZJGXLEQFLZA5","http://example.org/a;b","https://example.net/folder;version=2/readme.txt","http://example.com/","https://example.org/a%20b","http://example.com/a;b;c","http://example.com/a?b=c","https://example.org/a-b_c.txt","http://example.org/a;version=3?mode=read","https://example.net/a%3Bb","http://example.org/one/two","http://example.org/;a","http://example.org/a;","https://example.org/a;b#fragment"};
  String[] invalid={"ftp://example.org/a;b","http:///a;b","http://example.org/a b","http://example.org/a<b","http://example.org/a\\" ,"http://example.org/a|b","http://example.org//a;b","file:///tmp/a;b","http://example.org/a\nb","not-a-url","http://","https://example.org/a{b}"};
  for(String s:valid){rows++;if(!u.isValid(s)){fail++;System.err.println("valid rejected: "+s);}}
  for(String s:invalid){rows++;if(u.isValid(s)){fail++;System.err.println("invalid accepted: "+s);}}
  System.out.println("{\"checks\":"+rows+",\"failures\":"+fail+"}");
 }
}
'''
def main():
 p=argparse.ArgumentParser()
 for name in ("kernel","source","out"):p.add_argument("--"+name,type=pathlib.Path,required=True)
 p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--lanes",type=int,required=True);a=p.parse_args()
 root=a.source.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=True)
 manifest=json.loads((root/"manifest.json").read_text());files={}
 for name,digest in manifest["sourceFilesSha256"].items():
  b=(root/"src"/name).read_bytes();assert sha(b)==digest;files[name]=b
 objective='A valid URL returns false. Original reporter test: String[] schemes = {"http","https"}; UrlValidator urlValidator = new UrlValidator(schemes); urlValidator.isValid("http://tech.yahoo.com/rc/desktops/102;_ylt=Ao8yevQHlZ4On0O3ZJGXLEQFLZA5");'
 q={"operation":"cognition.engineering.repository.objective_repair","snapshot":{"repositoryId":"apache/commons-validator","revision":"1.3.0-original-source","files":[{"path":n,"source":v.decode()}for n,v in files.items()]},"probeObjective":objective,"grant":{"work":128,"steps":4096,"memoryBytes":805306368}}
 result,n,seconds=native(a.kernel,q);write(out/"plan-result.json",result)
 print(json.dumps({"state":result["state"],"nativeQuanta":n,"elapsedSeconds":seconds,"candidateCount":len(result.get("plan",{}).get("candidateEdits",[]))}),flush=True)
 assert result["state"]=="objective-compiler-behavioral-frontier-proposed"
 plan=result["plan"];entry=plan["entry"];reference=plan["reference"];probes=plan["probes"];constructor=plan["sourceRoleBinding"]["constructor"]
 assert constructor["parameterTypes"]==["String[]"];args=constructor["arguments"][0]
 runner=out/"NativeInstanceProbeRunner.java";runner.write_text(RUNNER);runner_classes=out/"runner-classes";runner_classes.mkdir(exist_ok=True)
 c=run([a.javac,"--release","8","-d",runner_classes,runner]);assert c.returncode==0,c.stderr
 original=root/"original-classes";deps=sorted((root/"deps").glob("*.jar"));assert original.is_dir()
 def cp(*dirs):return os.pathsep.join(map(str,[*dirs,*deps]))
 def encode(s):return base64.b64encode(s.encode()).decode()
 def replay(classes):
  cmd=[a.java,"-cp",cp(classes,original,runner_classes),"NativeInstanceProbeRunner",entry["type"],entry["symbol"],reference["class"],reference["method"],str(len(args)),*[encode(s)for s in args],*[encode(row["input"])for row in probes]]
  r=run(cmd);lines=r.stdout.splitlines()
  if r.returncode or len(lines)!=len(probes):return None,sha((r.stderr+r.stdout).encode())
  parsed=[]
  for line in lines:
   bits=line.split(",")
   if len(bits)!=2 or any(x not in ("true","false")for x in bits):return None,sha((r.stderr+r.stdout).encode())
   parsed.append([x=="true"for x in bits])
  return parsed,sha(r.stdout.encode())
 baseline_values,baseline_hash=replay(original);assert baseline_values is not None
 baseline=[{"input":p["input"],"original":v[0],"referenceSuccess":v[1]}for p,v in zip(probes,baseline_values)];write(out/"baseline-observations.json",baseline)
 def compile_candidate(candidate):
  edit=candidate["edit"];source=files[edit["sourcePath"]];assert sha(source)==edit["beforeSha256"]
  start,end=edit["span"];assert source[start:end].decode()==edit["before"]
  changed=source[:start]+edit["replacement"].encode()+source[end:];assert sha(changed)==edit["afterSha256"]
  job=out/"candidates"/candidate["candidateId"];src=job/"src"/edit["sourcePath"];src.parent.mkdir(parents=True,exist_ok=True);src.write_bytes(changed);classes=job/"classes";classes.mkdir(exist_ok=True)
  c=run([a.javac,"--release","8","-cp",cp(original),"-d",classes,src]);(job/"compiler.log").write_text(c.stdout+c.stderr)
  r={"candidateId":candidate["candidateId"],"sourceSha256":sha(changed),"compiled":c.returncode==0,"compilerExitCode":c.returncode,"compilerDiagnosticsSha256":sha((c.stdout+c.stderr).encode()),"executed":False,"outputs":[]}
  if c.returncode==0:
   vals,digest=replay(classes);r.update(executed=vals is not None,outputSha256=digest,outputs=[] if vals is None else [x[0]for x in vals])
   if vals is not None:assert [x[1]for x in vals]==[x[1]for x in baseline_values]
  return r
 observations=[]
 # Preserve the frozen candidate order and record every compile and execution.
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as pool:
  for i,r in enumerate(pool.map(compile_candidate,plan["candidateEdits"])):
   observations.append(r)
   if(i+1)%10==0:print(json.dumps({"compiledFrontierCandidates":i+1,"total":len(plan["candidateEdits"])}),flush=True)
 write(out/"candidate-observations.json",observations)
 assessment,an,at=native(a.kernel,{"operation":"cognition.engineering.repository.behavioral_compiler_assess","plan":plan,"planDigest":result["planDigest"],"baseline":baseline,"observations":observations,"grant":{"memoryBytes":256<<20}})
 write(out/"native-selection.json",assessment);selected=assessment.get("selectedCandidate");independent=None
 print(json.dumps({"state":assessment["state"],"selected":None if selected is None else selected["edit"],"nativeGeneratedProbes":len(probes)}),flush=True)
 if selected:
  e=selected["edit"];changed=files[e["sourcePath"]][:e["span"][0]]+e["replacement"].encode()+files[e["sourcePath"]][e["span"][1]:]
  full=out/"full-candidate-source"/e["sourcePath"];full.parent.mkdir(parents=True,exist_ok=True);full.write_bytes(changed);classes=out/"full-candidate-classes";classes.mkdir(exist_ok=True)
  source_list=out/"full-sources.txt";source_list.write_text("\n".join(str(full if n==e["sourcePath"]else root/"src"/n)for n in files)+"\n")
  c=run([a.javac,"--release","8","-cp",cp(),"-d",classes,"@"+str(source_list)]);(out/"full-compiler.log").write_text(c.stdout+c.stderr)
  independent={"fullRepositoryCompiled":c.returncode==0,"originalSourceFileCount":len(files),"actualCompilerDiagnosticsSha256":sha((c.stdout+c.stderr).encode())}
  if c.returncode==0:
   driver=out/"IndependentOriginalIssue.java";driver.write_text(INDEPENDENT);driver_classes=out/"independent-classes";driver_classes.mkdir(exist_ok=True)
   cc=run([a.javac,"--release","8","-cp",cp(original),"-d",driver_classes,driver]);assert cc.returncode==0,cc.stderr
   before=run([a.java,"-cp",cp(driver_classes,original),"IndependentOriginalIssue"])
   after=run([a.java,"-cp",cp(driver_classes,classes),"IndependentOriginalIssue"])
   (out/"original-independent.log").write_text(before.stdout+before.stderr);(out/"candidate-independent.log").write_text(after.stdout+after.stderr)
   assert before.returncode==after.returncode==0
   independent.update(executed=True,driverSha256=sha(driver.read_bytes()),prior=json.loads(before.stdout),candidate=json.loads(after.stdout))
 report={"schema":"asterion.control.real-instance-lexical-repair-assessment/1","originalSource":manifest["originalSource"],"originalSourceArtifactSha256":manifest["artifactSha256"],"originalIssue":manifest["issue"],"sourceFileCount":len(files),"sourceBytes":manifest["sourceBytes"],"originalEntrySupplied":False,"nativePlanDigest":result["planDigest"],"nativePlanQuanta":n,"nativePlanElapsedSeconds":seconds,"nativeCandidateCount":len(observations),"actualCompiledCandidates":sum(x["compiled"]for x in observations),"actualExecutedCandidates":sum(x["executed"]for x in observations),"nativeGeneratedProbeCount":len(probes),"baselineOutputSha256":baseline_hash,"nativeSelection":assessment,"independentFinalExecution":independent,"independentDriverWithheldFromNative":True,"originalRepositoryModified":False,"generalEngineeringQualified":False}
 write(out/"assessment.json",report);print(json.dumps({"independentFinal":independent}),flush=True)
 if not independent or not independent.get("executed")or independent["candidate"]["failures"]!=0:raise SystemExit(1)
if __name__=="__main__":main()
