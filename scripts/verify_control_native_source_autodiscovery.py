#!/usr/bin/env python3
"""Independent original repository objectives; no entry descriptors, source
function names or held executable cases sent to Control. Actual Java compiler
and independent behavior matrix check the isolated native candidate."""
import argparse,hashlib,itertools,json,pathlib,subprocess,tempfile,time
def sha(x):return hashlib.sha256(x).hexdigest()
OBJECTIVE="""When open is false, the reservation boundary must return false.
When verified is false, the reservation boundary must return false.
When capacity is false, the reservation boundary must return false.
When open is true and verified is true and capacity is true, the reservation boundary must return true."""
FILES={
"admission/ReservationBoundary.java":"""package admission;
public final class ReservationBoundary {
  public static boolean canAdmit(boolean open, boolean verified, boolean capacity) {
    return open || verified || capacity;
  }
}
""",
"ui/ReservationLabel.java":"""package ui;
import admission.ReservationBoundary;
public final class ReservationLabel {
  public static String label(boolean open, boolean verified, boolean capacity) {
    return ReservationBoundary.canAdmit(open, verified, capacity) ? "accepted" : "rejected";
  }
}
""",
"service/ReservationDispatch.java":"""package service;
import admission.ReservationBoundary;
public final class ReservationDispatch {
  public static String route(boolean open, boolean verified, boolean capacity) {
    return ReservationBoundary.canAdmit(open, verified, capacity) ? "start" : "stop";
  }
}
""",
}
# Independent unrelated original source mechanisms share some typed inputs
# and owner-domain vocabulary, so selecting simply by Boolean shape is wrong.
for i,role in enumerate(("Audit","History","Display","Local","Export","Report","Statistics","Archive","Labels","Cache","Trace","Preview")):
 cls="Reservation"+role
 FILES[f"support/{cls}.java"]="package support;\npublic final class "+cls+" {\n"+"\n".join(f"  public static boolean flag{j}(boolean open, boolean verified, boolean capacity) {{ return "+["open","verified","capacity","open && capacity"][j]+"; }"for j in range(4))+"\n}\n"
AMBIGUOUS={"contract2/ReservationBoundary.java":FILES["admission/ReservationBoundary.java"].replace("package admission;","package contract2;")}
DRIVER="""import admission.ReservationBoundary;
import ui.ReservationLabel;
import service.ReservationDispatch;
public final class Independent {
  public static void main(String[] args) {
    int checks=0, failures=0;
    for(boolean a:new boolean[]{false,true})for(boolean b:new boolean[]{false,true})for(boolean c:new boolean[]{false,true}){
      boolean accepted=a&&b&&c;
      boolean[] assertions={ReservationBoundary.canAdmit(a,b,c)==accepted,
        ReservationLabel.label(a,b,c).equals(accepted?"accepted":"rejected"),
        ReservationDispatch.route(a,b,c).equals(accepted?"start":"stop")};
      for(boolean valid:assertions){checks++;if(!valid)failures++;}
      if(support.ReservationAudit.flag0(a,b,c)!=a)failures++;checks++;
    }
    System.out.println(checks+","+failures);
  }
}
"""
def native(kernel,files,objective,repo):
 q={"operation":"cognition.engineering.repository.objective_repair","snapshot":{"repositoryId":repo,"revision":"original-source-only","files":[{"path":p,"source":v}for p,v in sorted(files.items())]},"probeObjective":objective,"grant":{"work":128,"steps":4096,"memoryBytes":512<<20}}
 assert "entries" not in q
 started=time.monotonic();n=0;progress=[]
 with subprocess.Popen([str(kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p:
  while True:
   p.stdin.write(json.dumps(q)+"\n");p.stdin.flush();r=json.loads(p.stdout.readline());n+=1
   if not r["ok"]:return {"processQuanta":n,"nativeError":r["error"],"originalObjective":objective}
   result=r["result"]
   if result.get("complete"):break
   if n==1 or result.get("progress")!=progress[-1]:progress.append(result.get("progress"))
   b=result.get("blocker")
   if b is not None and b.get("kind") in ("memory","interrupted","cancelled"):return {"processQuanta":n,"unresolved":b,"progress":result.get("progress"),"originalObjective":objective}
   cp=result.get("checkpoint")
   if not cp or q.get("checkpoint")==cp:return {"processQuanta":n,"unresolved":"no new authenticated checkpoint","originalObjective":objective}
   q["checkpoint"]=cp
  p.stdin.close()
 return {"processQuanta":n,"elapsedSeconds":time.monotonic()-started,"originalObjective":objective,"nativeResult":result,"lastProgress":progress[-1] if progress else None}
def compile_java(files,java,javac):
 with tempfile.TemporaryDirectory(prefix="control-entry-discovery-")as tmp:
  root=pathlib.Path(tmp);sources=[]
  for path,source in {**files,"Independent.java":DRIVER}.items():
   f=root/path;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(source);sources.append(str(f))
  build=subprocess.run([javac,"--release","17","-d",str(root/"classes"),*sources],text=True,capture_output=True)
  if build.returncode:return {"compiled":False,"error":build.stderr}
  run=subprocess.run([java,"-cp",str(root/"classes"),"Independent"],text=True,capture_output=True,check=True)
  checks,failures=map(int,run.stdout.strip().split(","))
  return {"compiled":True,"executed":True,"checks":checks,"failures":failures,"sourcePins":{p:sha(v.encode())for p,v in files.items()}}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--actual-control-voice-source",type=pathlib.Path);a=p.parse_args()
 result=native(a.kernel,FILES,OBJECTIVE,"owner/original-admission-workflow")
 r=result.get("nativeResult",{});candidate=r.get("candidate") or {};revised=dict(FILES)
 refs={"original":compile_java(FILES,a.java,a.javac)}
 if candidate.get("sourcePath") in revised and isinstance(candidate.get("replacementSource"),str):
  assert candidate["beforeSha256"]==sha(revised[candidate["sourcePath"]].encode())
  revised[candidate["sourcePath"]]=candidate["replacementSource"]
  refs["nativeCandidate"]=compile_java(revised,a.java,a.javac)
 ambiguous=native(a.kernel,{**FILES,**AMBIGUOUS},OBJECTIVE,"owner/ambiguous-admission-workflow")
 actual=None
 if a.actual_control_voice_source:
  path="com/asterion/control/VoiceTransportPolicy.java"
  original=a.actual_control_voice_source.read_text()
  actual=native(a.kernel,{path:original},'When phase is "speaking" and began is true and completed is false, the voice transport policy must return true. When phase is "speaking" and began is true and completed is true, the voice transport policy must return false. When phase is "speaking" and began is false and completed is false, the voice transport policy must return false.',"owner/control-actual-source-readonly")
 report={"schema":"asterion.control.source-autodiscovery-original-assessment/1","originalFixtureDevelopmentAuthored":True,"independentDriverNotProvidedToNative":True,"independentDriverSha256":sha(DRIVER.encode()),"originalSourceFiles":len(FILES),"originalSourceFunctions":51,"fixture":result,"independentExecution":refs,"ambiguous":ambiguous,"actualControlOriginalSource":actual,"generalEngineeringQualified":False,"androidDeviceExecuted":False}
 a.out.write_text(json.dumps(report,indent=2)+"\n")
 print(json.dumps({"state":r.get("state"),"actualOriginalFiles":len(FILES),"actualOriginalFunctions":51,"selected":r.get("entryDiscovery",{}).get("selectedEntries"),"actualCompilerResults":{k:{f:v for f,v in x.items()if f!="sourcePins"}for k,x in refs.items()},"ambiguousResult":ambiguous.get("nativeResult",{}).get("state"),"actualSourceResult":actual.get("nativeResult",{}).get("state")if actual else None}))
 if not (refs.get("nativeCandidate",{}).get("failures")==0 and refs["original"].get("failures",0)>0 and ambiguous.get("nativeResult",{}).get("state")=="source-entry-discovery-unresolved"):raise SystemExit(1)
if __name__=="__main__":main()
