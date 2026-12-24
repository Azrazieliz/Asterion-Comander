#!/usr/bin/env python3
"""Actual independent Java execution versus Control's linked original sources.
Cases are not used in source acquisition, inference or candidate generation."""
import argparse,hashlib,itertools,json,pathlib,random,subprocess,tempfile
def sha(x):return hashlib.sha256(x).hexdigest()
FILES={
"core/Arithmetic.java":"""package core;
public final class Arithmetic {
 public static int mix(int a, int b) { return (a + b) * 3 - a; }
 public static int quotient(int a, int b) { return b == 0 ? -12345 : a / b; }
 public static int residual(int a, int b) { return b == 0 ? -12345 : a % b; }
 public static boolean ordered(int a, int b) { return a <= b && a != b; }
 public static int revert(int a, int b) { return -a + b; }
}
""",
"flow/Dispatcher.java":"""package flow;
import core.Arithmetic;
public final class Dispatcher {
 public static int result(int a, int b) {
  final int mixed = Arithmetic.mix(a, b);
  if (Arithmetic.ordered(a, b)) { return mixed - Arithmetic.residual(a, b); }
  return mixed + Arithmetic.quotient(a, b);
 }
}
"""
}
METHODS=[("core/Arithmetic.java","core.Arithmetic",n)for n in ("mix","quotient","residual","ordered","revert")]+[("flow/Dispatcher.java","flow.Dispatcher","result")]
DRIVER="""import java.io.*;
public final class IndependentJVM {
 public static void main(String[] args) throws Exception {
  BufferedReader reader=new BufferedReader(new InputStreamReader(System.in));
  for(String row; (row=reader.readLine())!=null;){
   String[] fields=row.split(",");
   int a=Integer.parseInt(fields[0]),b=Integer.parseInt(fields[1]);
   System.out.println(core.Arithmetic.mix(a,b)+","+core.Arithmetic.quotient(a,b)+","+core.Arithmetic.residual(a,b)+","+core.Arithmetic.ordered(a,b)+","+core.Arithmetic.revert(a,b)+","+flow.Dispatcher.result(a,b));
  }
 }
}
"""
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 boundary=[-2147483648,-2147483647,-65536,-2,-1,0,1,2,65536,2147483646,2147483647]
 pairs=list(itertools.product(boundary,repeat=2));rng=random.Random(286152);pairs += [(rng.randint(-2**31,2**31-1),rng.randint(-2**31,2**31-1))for _ in range(160)]
 assert len(pairs)==281
 with tempfile.TemporaryDirectory(prefix="control-jvm-numerics-")as tmp:
  root=pathlib.Path(tmp);sources=[]
  for path,source in {**FILES,"IndependentJVM.java":DRIVER}.items():
   file=root/path;file.parent.mkdir(parents=True,exist_ok=True);file.write_text(source);sources.append(str(file))
  subprocess.run([a.javac,"--release","17","-d",str(root/"classes"),*sources],check=True,capture_output=True,text=True)
  result=subprocess.run([a.java,"-cp",str(root/"classes"),"IndependentJVM"],input="\n".join(f"{x},{y}"for x,y in pairs)+"\n",check=True,capture_output=True,text=True)
  expected=[[x=="true" if x in ("true","false") else int(x)for x in row.split(",")]for row in result.stdout.splitlines()]
 snap={"repositoryId":"owner/jvm-linked-original","revision":"source-only","files":[{"path":p,"source":v}for p,v in sorted(FILES.items())]}
 with subprocess.Popen([str(a.kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
  def invoke(q):
   proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline())
   if not r["ok"]:raise RuntimeError(r["error"])
   return r["result"]
  linked=[invoke({"operation":"cognition.engineering.repository.import","snapshot":snap,"entry":{"language":"java","path":path,"type":owner,"symbol":name,"parameterTypes":["int","int"]},"grant":{"memoryBytes":128<<20}})for path,owner,name in METHODS]
  mismatches=[];checks=0
  for i,(x,y) in enumerate(pairs):
   for j,link in enumerate(linked):
    res=invoke({"operation":"cognition.program.run","program":link["program"],"input":{"a":x,"b":y},"grant":{"steps":4096,"memoryBytes":64<<20}})
    actual=res.get("result")
    if actual!=expected[i][j] or res.get("state")!="completed":mismatches.append({"method":METHODS[j][2],"a":x,"b":y,"expected":expected[i][j],"actual":actual,"state":res.get("state")})
    checks+=1
  proc.stdin.close()
 out={"schema":"asterion.control.actual-jvm-numeric-source-assessment/1","originalSourcesDevelopmentAuthored":True,"independentJavaCompilerAndExecution":True,"actualNativeSourceExecution":True,"originalPairs":len(pairs),"originalSourceUnits":len(FILES),"linkedEntryCount":len(linked),"actualChecks":checks,"actualMismatches":mismatches,"originalSourcePins":{k:sha(v.encode())for k,v in FILES.items()},"originalDriverSha256":sha(DRIVER.encode()),"independentInputDigest":sha(json.dumps(pairs).encode()),"linkedSourceIdentity":[{k:l.get(k)for k in ("entry","sourceClosure","programDigest")}for l in linked],"generalEngineeringQualified":False,"androidDeviceExecuted":False}
 a.out.write_text(json.dumps(out,indent=2)+"\n");print(json.dumps({"actualChecks":checks,"mismatches":len(mismatches),"entries":len(linked)}))
 if mismatches:raise SystemExit(1)
if __name__=="__main__":main()
