#!/usr/bin/env python3
"""Actual native inferred-protocol project source, independent Java replay,
real unsigned Android source assembly, and actual rendered browser workflows.
No device installation, signature, network/background effect implementation,
or final professional product qualification is claimed.
"""
import argparse,functools,hashlib,http.server,json,pathlib,re,subprocess,threading,zipfile,xml.etree.ElementTree as ET
from playwright.sync_api import sync_playwright
def sha(x):return hashlib.sha256(x).hexdigest()
def run(*args):
 r=subprocess.run(list(map(str,args)),capture_output=True,text=True,check=True)
 return r.stdout+r.stderr
class Quiet(http.server.SimpleHTTPRequestHandler):
 def log_message(self,*args):pass
def measure_prior(a,domain,prior,pins):
 root=a.prior_projects/domain
 handler=functools.partial(Quiet,directory=str(root/"web"));server=http.server.ThreadingHTTPServer(("127.0.0.1",0),handler);threading.Thread(target=server.serve_forever,daemon=True).start();url=f"http://127.0.0.1:{server.server_port}/"
 try:
  with sync_playwright()as pw:
   browser=pw.chromium.launch(executable_path=str(a.chromium),args=["--no-sandbox","--disable-dev-shm-usage","--disable-background-networking"])
   page=browser.new_page(viewport={"width":390,"height":844},device_scale_factor=1,has_touch=True);page.goto(url);page.locator("#actions button").first.wait_for()
   mobile=page.evaluate("""()=>({viewportWidth:innerWidth,viewportHeight:innerHeight,actionPanelHeight:document.querySelector('.controls').getBoundingClientRect().height,overviewTop:document.querySelector('.overview').getBoundingClientRect().top,overflowPx:document.documentElement.scrollWidth-innerWidth,fullPageHeight:document.documentElement.scrollHeight,minVisibleControlHeight:Math.min(...[...document.querySelectorAll('button')].map(b=>b.getBoundingClientRect().height).filter(x=>x>0))})""")
   browser.close()
 finally:server.shutdown();server.server_close()
 return {"projectDigest":prior["projectDigest"],"actualChromiumRendered":True,"sourcePins":pins,"mobile":mobile}
def materialize(a,domain,title,objective):
 source=a.candidates/domain;candidate=json.loads((source/"candidate.json").read_text())
 evidence=None
 if a.prior_projects:
  prior_root=a.prior_projects/domain;prior=json.loads((prior_root/"native-project-receipt.json").read_text())
  pins={f["path"]:f["sha256"]for f in prior["generatedFiles"]}
  assert all(sha((prior_root/path).read_bytes())==digest for path,digest in pins.items())
  evidence=measure_prior(a,domain,prior,pins)
  q={"operation":"cognition.induction.protocol_project_revise","candidate":candidate,"priorProject":prior,"renderEvidence":evidence,"grant":{"memoryBytes":128<<20}}
 else:q={"operation":"cognition.induction.protocol_project","candidate":candidate,"title":title,"originalObjective":objective,"grant":{"memoryBytes":128<<20}}
 rr=json.loads(subprocess.check_output([str(a.kernel)],input=json.dumps(q,separators=(',',':'))+"\n",text=True));r=rr.get("result",rr)
 assert r["state"]=="native-project-source-proposed"and r["sourceModelDigest"]==candidate["candidate"]["modelDigest"]and r["externalEffectsAuthorized"]is False
 out=a.out/domain;out.mkdir(parents=True,exist_ok=True);pins={}
 for f in r["generatedFiles"]:
  rel=pathlib.PurePosixPath(f["path"]);assert not rel.is_absolute()and ".."not in rel.parts and f["path"]not in pins
  data=f["source"].encode();assert sha(data)==f["sha256"];path=out/rel;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data);pins[f["path"]]=f["sha256"]
 (out/"native-project-receipt.json").write_text(json.dumps(r,sort_keys=True))
 if evidence:
  assert r["renderRevision"]["actualPriorRenderObserved"]and not r["renderRevision"]["originalLearnedTransitionsChanged"]and r["renderRevision"]["compactActionsDerived"]
  (out/"prior-render-evidence.json").write_text(json.dumps(evidence,indent=2,sort_keys=True)+"\n")
 return out,r,pins
def java_host(a,root,domain):
 cases=json.loads((a.candidates/domain/"independent-held.json").read_text());(root/"held.json").write_text(json.dumps(cases))
 host=root/"host";host.mkdir(exist_ok=True)
 probe=host/"ProtocolHostTest.java";probe.write_text("""package com.asterion.generated.protocol;
import org.json.*;import java.nio.file.*;
public class ProtocolHostTest {public static void main(String[] args)throws Exception{
JSONArray cases=new JSONArray(Files.readString(Path.of(args[0]))),results=new JSONArray();
for(int i=0;i<cases.length();i++){JSONArray events=cases.getJSONObject(i).getJSONArray("events"),obs=new JSONArray();int s=Protocol.initialState();
for(int j=0;j<events.length();j++){JSONObject r=Protocol.step(s,events.get(j));if(!r.getBoolean("known"))throw new AssertionError("unknown held");s=r.getInt("state");obs.put(r.get("output"));}
JSONObject unknown=Protocol.step(s,new JSONObject().put("never-observed",true));if(unknown.getBoolean("known")||unknown.getInt("state")!=s)throw new AssertionError("unknown mutated state");results.put(obs);}
System.out.println(results);}}
""")
 classes=host/"classes";classes.mkdir(exist_ok=True)
 run(a.javac,"--release","17","-cp",a.json_jar,"-d",classes,root/"android/src/com/asterion/generated/protocol/Protocol.java",probe)
 results=json.loads(run(a.java,"-cp",str(classes)+":"+str(a.json_jar),"com.asterion.generated.protocol.ProtocolHostTest",root/"held.json"))
 expected=[c["expected"]for c in cases];assert results==expected
 return {"actualGeneratedJavaCompiled":True,"heldTraces":len(expected),"heldSteps":sum(map(len,expected)),"allPassed":True,"unknownEventPreservedState":True}
def apk(a,root,r):
 android=root/"android";classes=root/"android-classes";classes.mkdir(exist_ok=True);dex=root/"dex";dex.mkdir(exist_ok=True)
 manifest=android/"AndroidManifest.xml";ns="{http://schemas.android.com/apk/res/android}";xml=ET.parse(manifest).getroot()
 assert xml.attrib["package"]==r["applicationId"] and not xml.findall("uses-permission")
 run(a.javac,"--release","17","-cp",a.android_jar,"-d",classes,*android.rglob("*.java"))
 run(a.java,"-cp",a.r8_jar,"com.android.tools.r8.D8","--min-api","29","--lib",a.android_jar,"--output",dex,*classes.rglob("*.class"))
 res=root/"compiled-res.zip";run(a.aapt2,"compile","--dir",android/"res","-o",res)
 dst=root/(r["applicationId"]+".apk");run(a.aapt2,"link","-I",a.android_jar,"--manifest",manifest,"-o",dst,res)
 with zipfile.ZipFile(dst,"a",compression=zipfile.ZIP_DEFLATED)as z:
  for d in sorted(dex.glob("classes*.dex")):z.write(d,d.name)
 badging=run(a.aapt2,"dump","badging",dst);permissions=run(a.aapt2,"dump","permissions",dst)
 assert f"name='{r['applicationId']}'"in badging and "com.asterion.generated.protocol.MainActivity"in badging
 assert not re.findall(r"uses-permission: name='([^']+)'",permissions)
 with zipfile.ZipFile(dst)as z:
  assert z.testzip()is None and {"classes.dex","AndroidManifest.xml","resources.arsc"}<=set(z.namelist())
  assert not any(n.upper().startswith("META-INF/")and n.upper().endswith((".RSA",".DSA",".SF"))for n in z.namelist())
 return {"actualUnsignedApkAssembled":True,"apkSha256":sha(dst.read_bytes()),"apkBytes":dst.stat().st_size,"actualAndroidJavaCompiled":True,"actualAndroidResourcesCompiled":True,"permissions":[],"androidDeviceExecuted":False,"badging":badging}
def browser_eval(a,root,r,domain):
 web=root/"web";handler=functools.partial(Quiet,directory=str(web));server=http.server.ThreadingHTTPServer(("127.0.0.1",0),handler);threading.Thread(target=server.serve_forever,daemon=True).start();url=f"http://127.0.0.1:{server.server_port}/"
 cases=json.loads((a.candidates/domain/"independent-held.json").read_text());events=cases[0]["events"]+cases[-1]["events"][:20]
 # An independently held trace must start from the original initial state.
 # Use the long held trace for actual UI operations and journal pagination.
 events=cases[-1]["events"][:24];expected=cases[-1]["expected"][:24]
 observations={};errors=[];outside=[]
 try:
  with sync_playwright()as pw:
   browser=pw.chromium.launch(executable_path=str(a.chromium),args=["--no-sandbox","--disable-dev-shm-usage","--disable-background-networking"])
   for name,width,height in [("desktop",1280,850),("mobile",390,844)]:
    context=browser.new_context(viewport={"width":width,"height":height},device_scale_factor=1,has_touch=name=="mobile")
    page=context.new_page();page.on("pageerror",lambda e:errors.append(str(e)));page.on("request",lambda req:outside.append(req.url)if not req.url.startswith(url)else None)
    page.goto(url);page.locator("#actions button").first.wait_for()
    layout=page.evaluate("""()=>({title:document.querySelector('h1').textContent,style:document.querySelector('main').className,stateCards:document.querySelectorAll('.state-card').length,overflow:document.documentElement.scrollWidth-innerWidth,buttons:[...document.querySelectorAll('button')].map(b=>({w:b.getBoundingClientRect().width,h:b.getBoundingClientRect().height,top:b.getBoundingClientRect().top,bottom:b.getBoundingClientRect().bottom})),firstActionVisible:document.querySelector('#actions button').getBoundingClientRect().top<innerHeight,actionPanelHeight:document.querySelector('.controls').getBoundingClientRect().height,overviewTop:document.querySelector('.overview').getBoundingClientRect().top,fullPageHeight:document.documentElement.scrollHeight,rejectedGroups:document.querySelectorAll('.rejected-events').length})""")
    assert layout["title"]==r["interfacePlan"]["title"] and layout["style"].split()[0]==r["interfacePlan"]["layoutStyle"] and layout["stateCards"]==r["interfacePlan"]["stateCount"] and layout["overflow"]<=1 and all(b["w"]>=44 and b["h"]>=44 for b in layout["buttons"]if b["w"]>0 and b["h"]>0) and layout["firstActionVisible"]
    shot=root/f"{name}.png";page.screenshot(path=str(shot),full_page=True)
    layout["screenshotSha256"]=sha(shot.read_bytes());observations[name]=layout
    # Actual UI events through native-generated source; not a direct
    # function-only test. Validate persisted owner-local output after each.
    browser_steps=0
    if name=="mobile":
     for event,truth in zip(events,expected):
      buttons=page.locator("[data-event]").all()
      matches=[b for b in buttons if json.loads(b.get_attribute("data-event"))==event]
      assert len(matches)==1
      if not matches[0].is_visible():matches[0].locator("xpath=ancestor::details").locator("summary").click()
      matches[0].click();stored=page.evaluate("key=>JSON.parse(localStorage.getItem('owned-local-protocol:'+key))",r["sourceModelDigest"])
      assert stored["history"][-1]["output"]==truth;browser_steps+=1
     page.reload();page.locator("#actions button").first.wait_for()
     stored=page.evaluate("key=>JSON.parse(localStorage.getItem('owned-local-protocol:'+key))",r["sourceModelDigest"])
     assert len(stored["history"])==len(expected)
     page.locator("#older").click();assert page.locator("#history .record").count()==12
     page.locator("#newer").click();assert page.locator("#history .record").count()==12
     page.screenshot(path=str(root/"mobile-history.png"),full_page=True)
     page.on("dialog",lambda dialog:dialog.accept());page.locator("#reset").click()
     stored=page.evaluate("key=>JSON.parse(localStorage.getItem('owned-local-protocol:'+key))",r["sourceModelDigest"]);assert not stored["history"]and stored["state"]==0
     if a.prior_projects:
      page.evaluate("key=>localStorage.setItem('owned-local-protocol:'+key,'invalid saved journal')",r["sourceModelDigest"])
      page.reload();page.locator("#reset").wait_for();assert "could not be opened"in page.locator("#notice").inner_text()
      assert page.locator("#actions button").first.is_disabled()
      page.locator("#reset").click();assert "Local journal ready"in page.locator("#notice").inner_text()
      observations[name]["actualCorruptedLocalJournalNotSilentlyOverwritten"]=True
     observations[name].update({"actualHeldSourceEvents":browser_steps,"actualReloadPersistence":True,"actualPagedHistory":True,"actualExplicitReset":True})
    context.close()
   browser.close()
 finally:server.shutdown();server.server_close()
 assert not errors,errors;assert not outside,outside
 return {"actualBrowserRendered":True,"actualOriginalCandidateEventsExecuted":True,"onlyLocalRequests":True,"layout":observations,"actualAndroidDeviceRendered":False}
def main():
 p=argparse.ArgumentParser()
 for name in ("kernel","candidates","out","javac","java","json-jar","android-jar","aapt2","r8-jar","chromium"):p.add_argument("--"+name,type=pathlib.Path,required=True)
 p.add_argument("--revision",required=True);p.add_argument("--prior-projects",type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True);reports=[]
 objectives=[("document-sync","Document synchronization","Track local and remote changes, reconcile clean/dirty copies, resolve conflicts explicitly and preserve state when invalid operations are attempted."),("background-job","Background job lifecycle","Persist a background job lifecycle with queueing, launch, pause/resume, retries, successful publication, cancellation and invalid-transition rejection.")]
 for domain,title,objective in objectives:
  root,r,pins=materialize(a,domain,title,objective);host=java_host(a,root,domain);android=apk(a,root,r);browser=browser_eval(a,root,r,domain)
  assert all(sha((root/path).read_bytes())==digest for path,digest in pins.items())
  report={"domain":domain,"sourceModelDigest":r["sourceModelDigest"],"actualNativeProjectDigest":r["projectDigest"],"interfacePlan":r["interfacePlan"],"generatedFilePins":pins,"actualGeneratedJavaHost":host,"actualAndroid":android,"actualBrowser":browser,"manualReusableInfrastructure":r["manualGenericInfrastructure"],"actualIndependentlyInferredMechanismReused":True,"realNetworkOrBackgroundEffectsImplemented":False,"actualDeviceQualified":False}
  if a.prior_projects:
   baseline=json.loads((root/"prior-render-evidence.json").read_text())["mobile"];revised=browser["layout"]["mobile"]
   assert revised["actionPanelHeight"]<baseline["actionPanelHeight"]and revised["overviewTop"]<baseline["overviewTop"]
   report["nativeRenderDerivedRevision"]=r["renderRevision"];report["actualBeforeAfterMobile"]={"prior":baseline,"revised":{"actionPanelHeight":revised["actionPanelHeight"],"overviewTop":revised["overviewTop"],"fullPageHeight":revised["fullPageHeight"]},"actualRevisedRenderObserved":True}
  (root/"assessment.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n");reports.append(report);print(json.dumps({"domain":domain,"host":host,"actualUnsignedApk":android["apkBytes"],"layout":r["interfacePlan"]["layoutStyle"],"browserMobile":browser["layout"]["mobile"]["actualHeldSourceEvents"]}),flush=True)
 assert reports[0]["interfacePlan"]["layoutStyle"]!=reports[1]["interfacePlan"]["layoutStyle"]
 (a.out/"assessment.json").write_text(json.dumps({"schema":"asterion.control.native-inferred-protocol-project-assessment/1","sourceRevision":a.revision,"reports":reports,"actualDifferentLayoutCompositions":True,"realDomainApplicationsQualified":False,"professionalInterfaceQualified":False,"androidDeviceExecuted":False,"generalEngineeringQualified":False},indent=2,sort_keys=True)+"\n")
if __name__=="__main__":main()
