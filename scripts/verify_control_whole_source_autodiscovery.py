#!/usr/bin/env python3
"""Read-only whole original Control Java source repository scope.
No source entry descriptors, no mutation or publication."""
import argparse,pathlib,json,subprocess,hashlib,time
p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--revision",required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--grant-mib",type=int,default=768);p.add_argument("--work-steps",type=int,default=32);p.add_argument("--cursor-out",type=pathlib.Path);p.add_argument("--resume",type=pathlib.Path);a=p.parse_args()
paths=[x for x in subprocess.check_output(["git","ls-tree","-r","--name-only",a.revision,"android/app/src/main/java"],text=True).splitlines()if x.endswith(".java")]
files=[]
for path in paths:
 raw=subprocess.check_output(["git","show",f"{a.revision}:{path}"]);files.append({"path":path,"source":raw.decode(),"sha256":hashlib.sha256(raw).hexdigest()})
objective='When phase is "speaking" and began is true and completed is false, the voice transport policy must return true. When phase is "speaking" and began is true and completed is true, the voice transport policy must return false. When phase is "speaking" and began is false and completed is false, the voice transport policy must return false.'
q={"operation":"cognition.engineering.repository.objective_repair","snapshot":{"repositoryId":"owner/asterion-control-whole-java-readonly","revision":a.revision,"files":files},"probeObjective":objective,"grant":{"work":a.work_steps,"steps":4096,"memoryBytes":a.grant_mib<<20}}
if a.resume:q["checkpoint"]=json.loads(a.resume.read_text())
started=time.monotonic();n=0;last=None;result=None
print(json.dumps({"originalSourceFiles":len(files),"originalSourceBytes":sum(len(r["source"].encode())for r in files),"sourceRevision":a.revision}),flush=True)
with subprocess.Popen([str(a.kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
 while True:
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush()
  line=proc.stdout.readline();n+=1
  if not line:result={"state":"native-process-ended","returnCode":proc.poll()};break
  env=json.loads(line)
  if not env["ok"]:result={"state":"native-error","error":env["error"]};break
  result=env["result"];progress=result.get("progress")or {}
  phase=progress.get("phase")
  if n==1 or phase!=last or n%25==0:print(json.dumps({"quantum":n,"progress":progress,"blocker":result.get("blocker"),"state":result.get("state")}),flush=True);last=phase
  if result.get("complete"):break
  if result.get("blocker")is not None and result["blocker"].get("kind")in ("memory","interrupted","cancelled"):break
  cp=result.get("checkpoint")
  if not cp or q.get("checkpoint")==cp:break
  q["checkpoint"]=cp
 proc.stdin.close()
if result is not None:
 cursor=result.pop("checkpoint",None)
 if cursor is not None and a.cursor_out:a.cursor_out.write_text(json.dumps(cursor))
report={"schema":"asterion.control.whole-original-source-entry-discovery-assessment/1","originalSourceFiles":len(files),"originalSourceBytes":sum(len(r["source"].encode())for r in files),"sourceRevision":a.revision,"ownerSuppliedEntryPoints":False,"sourceManifest":[{"path":r["path"],"sha256":r["sha256"]}for r in files],"originalObjective":objective,"nativeQuanta":n,"elapsedSeconds":time.monotonic()-started,"nativeResult":result,"generalEngineeringQualified":False,"actualDeviceExecution":False}
a.out.write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps({"state":result.get("state"),"nativeQuanta":n,"elapsedSeconds":report["elapsedSeconds"],"selectedEntries":result.get("entryDiscovery",{}).get("selectedEntries"),"originalSourceFiles":len(files)}),flush=True)
