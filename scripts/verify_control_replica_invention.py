#!/usr/bin/env python3
"""Independent event-DAG oracle, actual compiled generated Java and Python,
loopback connected application replay, persistence and browser assessment."""
import argparse,pathlib,json,random,subprocess,hashlib,base64,os,sys,importlib.util,urllib.request,urllib.error,socket,time,contextlib
from collections import Counter
from verify_control_real_behavioral_compiler_repair import native,sha,write,run
RUNNER=r'''
import java.util.*;import java.io.*;import java.nio.charset.StandardCharsets;
public class ReplicaReplay {
 static String canonical(Set<GeneratedReplicaMerge.Version> versions){
  List<String> rows=new ArrayList<>();for(var v:versions){StringBuilder b=new StringBuilder();for(var e:new TreeMap<>(v.clock()).entrySet())b.append(e.getKey()).append("=").append(e.getValue()).append(",");
   rows.add(b.toString()+"~"+(v.value()==null?"!":Base64.getEncoder().encodeToString(v.value().getBytes(StandardCharsets.UTF_8))));}
  Collections.sort(rows);return String.join(";",rows);
 }
 public static void main(String[] args)throws Exception{
  var reader=new BufferedReader(new InputStreamReader(System.in));List<Set<GeneratedReplicaMerge.Version>> states=new ArrayList<>();String line;
  while((line=reader.readLine())!=null){String[] t=line.split(" ",-1);switch(t[0]){
   case "R":states.clear();for(int i=0;i<4;i++)states.add(Set.of());break;
   case "E":{int i=Integer.parseInt(t[1]);states.set(i,GeneratedReplicaMerge.update(states.get(i),"p"+i,new String(Base64.getDecoder().decode(t[2]),StandardCharsets.UTF_8)));break;}
   case "D":{int i=Integer.parseInt(t[1]);states.set(i,GeneratedReplicaMerge.update(states.get(i),"p"+i,null));break;}
   case "M":{int i=Integer.parseInt(t[1]),j=Integer.parseInt(t[2]);states.set(i,GeneratedReplicaMerge.merge(states.get(i),states.get(j)));break;}
  }
  System.out.println(String.join("|",states.stream().map(ReplicaReplay::canonical).toList()));
  }
 }
}
'''
def eval_core(root,out,java,javac):
 spec=importlib.util.spec_from_file_location("generated_replica_merge",root/"replica_merge.py");m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m)
 runner=out/"ReplicaReplay.java";runner.write_text(RUNNER);classes=out/"classes";classes.mkdir(exist_ok=True)
 c=run([javac,"--release","17","-d",classes,root/"GeneratedReplicaMerge.java",runner]);(out/"compiler.log").write_text(c.stdout+c.stderr);assert c.returncode==0,c.stderr
 def canonical(versions):
  return ";".join(sorted("".join(k+"="+str(n)+","for k,n in v.clock)+"~"+("!"if v.value is None else base64.b64encode(v.value.encode()).decode())for v in versions))
 rng=random.Random(826492);ops=[];expected=[];oracle_checks=0;concurrent=0;deletions=0
 for hist in range(60):
  ops.append("R");expected.append("|||");states=[frozenset()for _ in range(4)];dag=[set()for _ in range(4)];anc={};payload={};event=0
  for i in range(100):
   peer=rng.randrange(4);kind=rng.randrange(5)
   if kind<3:
    value=None if kind==0 else f"h{hist}-e{event}-p{peer}";event+=1
    anc[event]=set(dag[peer]);anc[event].update(a for v in dag[peer]for a in anc[v]);payload[event]=value
    dag[peer]={event};states[peer]=m.update(states[peer],"p"+str(peer),value)
    ops.append(("D "+str(peer))if value is None else("E "+str(peer)+" "+base64.b64encode(value.encode()).decode()))
    deletions+=value is None
   else:
    other=rng.randrange(4);union=dag[peer]|dag[other];dag[peer]={x for x in union if not any(x in anc[y]for y in union)}
    states[peer]=m.merge(states[peer],states[other]);ops.append(f"M {peer} {other}")
   for k in range(4):
    assert Counter(v.value for v in states[k])==Counter(payload[x]for x in dag[k]),(hist,i,k)
    oracle_checks+=1;concurrent+=len(dag[k])>1
   expected.append("|".join(canonical(s)for s in states))
 result=subprocess.run([java,"-cp",str(classes),"ReplicaReplay"],input="\n".join(ops)+"\n",text=True,capture_output=True,check=True)
 actual=result.stdout.splitlines();assert actual==expected
 return {"actualGeneratedJavaCompiled":True,"actualCrossLanguageOperations":len(ops),"independentEventDagOraclePeerChecks":oracle_checks,"observedConcurrentPeerStates":concurrent,"deletionOperations":deletions,"javaPythonExactStateAgreement":True,"actualTraceSha256":sha(result.stdout.encode()),"independentlyAuthored":True}
def port():
 with socket.socket()as s:s.bind(("127.0.0.1",0));return s.getsockname()[1]
def http(url,path,data=None):
 req=urllib.request.Request(url+path,data=None if data is None else json.dumps(data).encode(),headers={"Content-Type":"application/json"})
 with urllib.request.urlopen(req,timeout=10)as response:return json.load(response)
def network(root,out,browser,kernel,native_plan):
 from playwright.sync_api import sync_playwright
 pa,pb=port(),port();ua=f"http://127.0.0.1:{pa}";ub=f"http://127.0.0.1:{pb}";ps={}
 def start(site,p,peer):
  logfile=open(out/(site+".log"),"a")
  proc=subprocess.Popen([sys.executable,str(root/"replica_server.py"),"--site",site,"--port",str(p),"--store",str(out/(site+".json")),"--peer",peer],stdout=logfile,stderr=logfile);ps[site]=(proc,logfile)
  for _ in range(100):
   if proc.poll()is not None:raise RuntimeError("generated server exited")
   try:http(f"http://127.0.0.1:{p}","/state");return
   except OSError:time.sleep(.03)
  raise RuntimeError("generated server failed to start")
 def stop(site):
  proc,log=ps.pop(site);proc.terminate();proc.wait(timeout=10);log.close()
 def edit(url,key,value,expected=None):
  if expected is None:expected=http(url,"/state")["records"].get(key,[])
  return http(url,"/edit",{"key":key,"value":value,"expected":expected})
 def state(url,key):return http(url,"/state")["records"].get(key,[])
 def values(url,key):return Counter(v["value"]for v in state(url,key))
 checks=[]
 def ck(name,v):assert v,name;checks.append(name)
 try:
  start("alpha",pa,ub);start("beta",pb,ua)
  edit(ua,"project","original");http(ua,"/sync",{})
  ck("initial actual HTTP transfer",values(ub,"project")==Counter(["original"]))
  stop("beta");edit(ua,"project","alpha offline edit")
  try:http(ua,"/sync",{});raise AssertionError("offline sync unexpectedly succeeded")
  except urllib.error.HTTPError as e:ck("actual offline failure",e.code==503)
  stop("alpha");start("alpha",pa,ub)
  ck("offline edit durable restart",values(ua,"project")==Counter(["alpha offline edit"]))
  start("beta",pb,ua);edit(ub,"project","beta offline edit")
  http(ua,"/sync",{})
  ck("concurrent actual peer convergence",state(ua,"project")==state(ub,"project") and values(ua,"project")==Counter(["alpha offline edit","beta offline edit"]))
  old=state(ua,"project")
  with sync_playwright()as pw:
   b=pw.chromium.launch(executable_path=browser,args=["--no-sandbox"])
   page=b.new_page(viewport={"width":1280,"height":800});page.goto(ua);page.get_by_role("button",name="project 2 conflicting changes").click()
   page.get_by_text("Concurrent changes",exact=True).wait_for();ck("desktop conflict actually rendered",page.get_by_text("alpha offline edit",exact=True).is_visible()and page.get_by_text("beta offline edit",exact=True).is_visible())
   page.screenshot(path=str(out/"desktop-conflict-before.png"))
   def geometry(page):
    return page.evaluate("""() => {let f=document.querySelector('#edit').getBoundingClientRect(), panel=document.querySelector('#conflicts').getBoundingClientRect(), buttons=[...document.querySelectorAll('#versions article button')], t=document.querySelector('#content').getBoundingClientRect();return {viewportHeight:innerHeight,formTop:f.top,conflictPanelTop:panel.top,textareaHeight:t.height,firstConflictActionBottom:buttons[0].getBoundingClientRect().bottom,lastConflictActionBottom:buttons[buttons.length-1].getBoundingClientRect().bottom};}""")
   before=geometry(page);source_pins={f["path"]:sha((root/f["path"]).read_bytes())for f in native_plan["generatedFiles"]}
   evidence={**before,"actualChromiumRendered":True,"mechanismDigest":native_plan["mechanismDigest"],"sourcePins":source_pins}
   revision,_,_=native(kernel,{"operation":"cognition.engineering.interface.revise","interface":native_plan,"renderEvidence":evidence,"grant":{"memoryBytes":128<<20}})
   assert revision["state"]=="native-replica-interface-revision-proposed";write(out/"native-interface-revision.json",revision)
   assert revision["androidCandidate"]==native_plan["androidCandidate"]
   for f in revision["generatedFiles"]:
    changed=f["sha256"]!=source_pins[f["path"]];assert not changed or f["path"]in ("web/style.css","web/index.html","web/app.js")
    (root/f["path"]).write_text(f["source"]);assert sha((root/f["path"]).read_bytes())==f["sha256"]
   page.reload();page.get_by_role("button",name="project 2 conflicting changes").click();after=geometry(page)
   ck("native measured conflict revision exposes all decisions",after["lastConflictActionBottom"]<=after["viewportHeight"] and after["lastConflictActionBottom"]<before["lastConflictActionBottom"])
   page.screenshot(path=str(out/"desktop-conflict.png"))
   ck("native revision repairs relative workflow guidance",page.get_by_text("Choose an alternative or edit the content below.",exact=False).is_visible())
   page.get_by_role("button",name="Use this text").first.click()
   ck("native revision guides chosen alternative to resolution editor",page.locator("#content").evaluate("e => document.activeElement===e") and page.get_by_text("Alternative selected · Save locally to resolve",exact=True).is_visible() and page.get_by_role("button",name="Save locally").evaluate("e => {let b=e.getBoundingClientRect();return b.top>=0&&b.bottom<=innerHeight;}"))
   mobile_conflict=b.new_page(viewport={"width":390,"height":844},is_mobile=True,has_touch=True);mobile_conflict.goto(ua);mobile_conflict.get_by_role("button",name="project 2 conflicting changes").click();mobile_conflict.screenshot(path=str(out/"mobile-conflict.png"));ck("mobile conflict no horizontal overflow",mobile_conflict.evaluate("document.documentElement.scrollWidth <= window.innerWidth"))
   page.locator("#content").fill("resolved by user");page.get_by_role("button",name="Save locally").click();page.get_by_text("Saved locally",exact=True).last.wait_for()
   ck("browser resolution persisted",values(ua,"project")==Counter(["resolved by user"]))
   mobile=b.new_page(viewport={"width":390,"height":844},is_mobile=True,has_touch=True);mobile.goto(ua);mobile.get_by_role("button",name="project Saved locally").click();ck("mobile editor no horizontal overflow",mobile.evaluate("document.documentElement.scrollWidth <= window.innerWidth"))
   mobile.screenshot(path=str(out/"mobile-editor.png"));b.close()
  try:edit(ua,"project","stale",old);raise AssertionError("stale edit unexpectedly accepted")
  except urllib.error.HTTPError as e:ck("stale user edit rejected",e.code==409)
  http(ua,"/sync",{});ck("resolved version propagates",values(ub,"project")==Counter(["resolved by user"]))
  edit(ua,"project",None);edit(ub,"project","beta later update");http(ub,"/sync",{})
  ck("concurrent deletion and edit both preserved",values(ua,"project")==Counter([None,"beta later update"])and state(ua,"project")==state(ub,"project"))
  edit(ua,"project",None);http(ua,"/sync",{})
  ck("explicit deletion resolution retained",values(ub,"project")==Counter([None]))
  http(ub,"/sync",{});ck("duplicate actual delivery idempotent",values(ua,"project")==Counter([None]))
  stop("alpha");stop("beta");start("alpha",pa,ub);start("beta",pb,ua)
  ck("both durable restarts preserve tombstone",values(ua,"project")==values(ub,"project")==Counter([None]))
 finally:
  for site in list(ps):stop(site)
 return {"actualLoopbackHTTPChecks":checks,"actualNetworkChecks":len(checks),"actualMeasuredRevision":{"before":before,"after":after,"nativeSelectedLayout":revision["renderRevision"]["selectedLayout"],"backendAndAndroidSourceUnchanged":True},"actualChromiumDesktopAndMobile":True,"externalCloudServiceQualified":False,"androidDeviceExecuted":False,"screenshots":{"desktop":sha((out/"desktop-conflict.png").read_bytes()),"mobile":sha((out/"mobile-editor.png").read_bytes())}}
def main():
 p=argparse.ArgumentParser()
 for attr in("kernel","out"):p.add_argument("--"+attr,type=pathlib.Path,required=True)
 p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--browser",required=True);p.add_argument("--android-jar",required=True);p.add_argument("--aapt2",required=True);p.add_argument("--r8-jar",required=True);a=p.parse_args();a.out=a.out.resolve();a.out.mkdir(parents=True,exist_ok=True)
 objectives=["Build a project notes workspace that synchronizes replicas. Retain concurrent conflicts and offline edits without data loss.","Create an equipment maintenance log that can synchronize replicas. Preserve conflicting offline edits."]
 reports=[]
 for i,objective in enumerate(objectives):
  root=a.out/("generated-"+str(i));root.mkdir(exist_ok=True)
  result,quanta,seconds=native(a.kernel,{"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"independent-original-replica-objective-"+str(i),"grant":{"memoryBytes":128<<20,"work":64,"steps":4096}})
  write(a.out/("native-"+str(i)+".json"),result);assert result["state"]=="native-replica-algebra-source-proposed",result
  for f in result["generatedFiles"]:
   path=root/f["path"];path.parent.mkdir(parents=True,exist_ok=True);data=f["source"].encode();assert sha(data)==f["sha256"];path.write_bytes(data)
  core_dir=a.out/("core-"+str(i));core_dir.mkdir(exist_ok=True);network_dir=a.out/("network-"+str(i));network_dir.mkdir(exist_ok=True)
  core=eval_core(root,core_dir,a.java,a.javac);net=network(root,network_dir,a.browser,a.kernel,result)
  draft=a.out/("android-"+str(i)+".json");write(draft,result["androidCandidate"])
  apk=a.out/("candidate-"+str(i)+".apk");receipt=a.out/("apk-"+str(i)+".json")
  c=run([sys.executable,pathlib.Path(__file__).with_name("verify_control_generated_system_apk.py"),draft,"--java",a.java,"--javac",a.javac,"--android-jar",a.android_jar,"--aapt2",a.aapt2,"--r8-jar",a.r8_jar,"--apk",apk,"--report",receipt]);(a.out/("apk-"+str(i)+".log")).write_text(c.stdout+c.stderr);assert c.returncode==0,c.stderr
  android=json.loads(receipt.read_text())
  reports.append({"objective":objective,"mechanismDigest":result["mechanismDigest"],"nativeProspectiveAssessment":result["nativeProspectiveAssessment"],"provenance":result["provenance"],"actualCore":core,"actualNetwork":net,"actualUnsignedAndroidApk":android,"nativeQuanta":quanta,"nativeSeconds":seconds})
  print(json.dumps({"product":i,"core":core,"network":net,"androidApkBytes":android["apkBytes"]}),flush=True)
 write(a.out/"assessment.json",{"schema":"asterion.control.replica-algebra-connected-assessment/1","products":reports,"generalEngineeringQualified":False,"deviceExecution":False})
if __name__=="__main__":main()
