#!/usr/bin/env python3
"""Independent actual source execution and rendered connected search workspace
assessment. Native receives original objectives only, never this driver."""
import argparse,pathlib,json,hashlib,subprocess,sys,os,base64,importlib.util,re,collections,time
from playwright.sync_api import sync_playwright
CASES={
 "media":{"goal":"Build a persistent multimedia library. Each media record has title, creator, tags as multiple text values, and path. Search title, creator and tags by words. Add, update and remove records. Retain records across restarts. Show a gallery with record details.","fields":["title","creator","tags","path"],"many":"tags","search":["title","creator","tags"],"layout":"gallery","data":[{"title":["Moonlight documentary"],"creator":["Amélie"],"tags":["Archive","日本語"],"path":["/media/film-01.mp4"]},{"title":["Ocean photographs"],"creator":["David"],"tags":["Nature","Archive"],"path":["/media/ocean"]}]},
 "project":{"goal":"Build a persistent project archive. Each document record has subject, project, summary, labels as multiple text values, and location. Search subject, project and labels by words. Add, update and remove records. Retain records across restarts. Show a compact list with record details.","fields":["subject","project","summary","labels","location"],"many":"labels","search":["subject","project","labels"],"layout":"list","data":[{"subject":["Architecture decisions"],"project":["Orion"],"summary":["Long technical note"],"labels":["Reviewed","日本語"],"location":["/documents/report.pdf"]},{"subject":["Budget records"],"project":["Apollo"],"summary":["Planning"],"labels":["Finance","Reviewed"],"location":["/documents/budget.csv"]}]},
 "equipment":{"goal":"Build a persistent equipment inventory. Search records by name, owner and category. Show a compact list with record details.","fields":["name","owner","category"],"many":None,"search":["name","owner","category"],"layout":"list","inferred":True,"data":[{"name":["Inspection camera"],"owner":["Amélie 日本語"],"category":["Optics"]},{"name":["Torque wrench"],"owner":["David"],"category":["Tools"]}]}
}
def sha(value):return hashlib.sha256(value).hexdigest()
def write(path,value):path.write_text(json.dumps(value,indent=2,ensure_ascii=False)+"\n")
def run(cmd):
 r=subprocess.run(list(map(str,cmd)),capture_output=True,text=True);r.check_returncode();return r.stdout
def native(kernel,goal,name):
 q={"operation":"cognition.engineering.mechanism.invent","objective":goal,"sourceRoot":"original/independent-record-index-"+name,"grant":{"steps":16384,"memoryBytes":128<<20}}
 with subprocess.Popen([str(kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p:
  p.stdin.write(json.dumps(q)+"\n");p.stdin.flush();r=json.loads(p.stdout.readline())
 assert r["ok"],r
 result=r["result"];assert result["state"]=="native-indexed-catalog-source-proposed",str(result)[:2000]
 return result
def materialize(root,files):
 pins={}
 for f in files:
  path=pathlib.PurePosixPath(f["path"]);assert not path.is_absolute()and all(x not in ('..','.','')for x in path.parts)and str(path)not in pins
  data=f["source"].encode();assert sha(data)==f["sha256"];out=root/path;out.parent.mkdir(parents=True,exist_ok=True);out.write_bytes(data);pins[str(path)]=sha(data)
 return pins
def normative(row,search,query):
 want=set(re.findall(r"[^\W_]+",query.lower(),re.UNICODE))
 actual=set()
 for field in search:
  for v in row[field]:actual.update(re.findall(r"[^\W_]+",v.lower(),re.UNICODE))
 return want<=actual
def load_catalog(root):
 spec=importlib.util.spec_from_file_location("independent_generated_catalog_"+root.name,root/"catalog.py");mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod);return mod.Catalog
def java_replay(root,result,case,a):
 Catalog=load_catalog(root);catalog=Catalog();fields=case["fields"];many=case["many"];rows={}
 for i in range(1200):
  row={f:([f"tag{i%19}",f"segment{i%7}"]if f==many else [f"{f} word{(i+j)%61} shared"])for j,f in enumerate(fields)}
  rows[f"record-{i:04}"]=row
 for i in range(0,1200,13):
  key=f"record-{i:04}";rows[key][fields[0]]=[f"replacement{i%11} updated"]
 for i in range(0,1200,17):rows.pop(f"record-{i:04}")
 rows["first"]=case["data"][0];rows["second"]=case["data"][1]
 for k,v in rows.items():catalog.put(k,v)
 # Independently exercise replacement/removal after actual indexing.
 replaced=case["data"][0].copy();replaced[fields[0]]=["Renamed special record"];catalog.put("first",replaced);rows["first"]=replaced
 catalog.remove("record-0001");rows.pop("record-0001",None)
 queries=["", "missing-token","shared","renamed","日本語", "word12 shared","tag3","segment6"]+[f"word{i}"for i in range(61)]+[f"word{i} tag{i%19}"for i in range(61)]
 expected={q:[k for k in sorted(rows)if normative(rows[k],case["search"],q)]for q in queries}
 for q,v in expected.items():assert list(catalog.search(q))==v,(q,list(catalog.search(q))[:10],v[:10])
 store=root/"python.catalog";catalog.save(store);assert load_catalog(root).open(store).search("renamed").keys()=={"first"}
 oracle=root/"oracle.tsv";oracle.write_text("".join(base64.b64encode(q.encode()).decode()+"\t"+",".join(ids)+"\n"for q,ids in expected.items()))
 clazz=next(f["path"][:-5]for f in result["generatedFiles"]if f["language"]=="java")
 driver=root/"IndependentCatalog.java"
 driver.write_text('''import java.nio.file.*;import java.nio.charset.StandardCharsets;import java.util.*;
public class IndependentCatalog {
 public static void main(String[] args)throws Exception{
 CLASS store=CLASS.open(Path.of(args[0]));int checks=0;
 for(String line:Files.readAllLines(Path.of(args[1]),StandardCharsets.UTF_8)){
  String[] bits=line.split("\\t",-1);String query=new String(Base64.getDecoder().decode(bits[0]),StandardCharsets.UTF_8);
  String observed=String.join(",",store.search(query).keySet());if(!observed.equals(bits[1]))throw new AssertionError(query+" => "+observed);checks++;
 }
 Map<String,List<String>> record=new LinkedHashMap<>(store.get("first"));record.put(CLASS.FIELDS[0],List.of("Java updated café 日本語"));store.put("first",record);if(!store.remove("second"))throw new AssertionError("remove");
 store.save(Path.of(args[2]));System.out.println(checks);
 }
}'''.replace("CLASS",clazz))
 classes=root/"java-classes";classes.mkdir();run([a.javac,"--release","17","-d",classes,root/(clazz+".java"),driver]);output=root/"java.catalog"
 checks=int(run([a.java,"-cp",classes,"IndependentCatalog",store,oracle,output]).strip());assert checks==len(expected)
 reopened=load_catalog(root).open(output);assert list(reopened.search("java café"))==["first"]and "second"not in reopened.search("")
 assert reopened.rows["first"][fields[0]]==("Java updated café 日本語",)
 return {"actualPythonQueryChecks":len(expected),"actualIndependentJavaQueryChecks":checks,"actualCrossLanguagePersistentRestart":True,"actualRecordCount":len(rows),"pythonStoreSha256":sha(store.read_bytes()),"javaStoreSha256":sha(output.read_bytes()),"independentDriverSha256":sha(driver.read_bytes())}
def browser_eval(root,case,a):
 store=root/"browser.catalog";server=subprocess.Popen([sys.executable,str(root/"server.py"),"--store",str(store),"--port","0"],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
 try:
  port=int(server.stdout.readline().strip());url=f"http://127.0.0.1:{port}/"
  with sync_playwright()as pw:
   browser=pw.chromium.launch(executable_path=a.chromium,args=["--no-sandbox"]);page=browser.new_page(viewport={"width":1200,"height":850});errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
   page.goto(url);page.wait_for_function("document.querySelector('#status').textContent.includes('current')")
   def add(id,row):
    page.locator("#new-record").click();page.locator("#identity").fill(id)
    for f in case["fields"]:page.locator("[name='"+f+"']").fill(", ".join(row[f]))
    page.get_by_role("button",name="Save").click();page.wait_for_function("!document.querySelector('dialog').open");page.wait_for_function("document.querySelector('#records').textContent.includes("+json.dumps(id)+")")
   add("alpha",case["data"][0]);add("beta",case["data"][1])
   assert page.locator(".record").count()==2
   page.locator("#search").fill(case["data"][0][case["fields"][0]][0].split()[0]);page.wait_for_function("document.querySelectorAll('.record').length===1");assert "alpha" in page.locator(".record").inner_text()
   page.locator("#search").fill("");page.wait_for_function("document.querySelectorAll('.record').length===2")
   def geometry():
    return page.evaluate("""() => ({layout:document.documentElement.dataset.layout,width:innerWidth,documentWidth:document.documentElement.scrollWidth,grid:getComputedStyle(document.querySelector('#records')).gridTemplateColumns,buttonMinimum:Math.min(...[...document.querySelectorAll('button:not([hidden])')].filter(e=>e.getBoundingClientRect().height>0).map(e=>e.getBoundingClientRect().height)),primaryContrast:(()=>{const lum=s=>{const c=s.match(/\\d+/g).slice(0,3).map(v=>{const n=Number(v)/255;return n<=.04045?n/12.92:((n+.055)/1.055)**2.4;});return .2126*c[0]+.7152*c[1]+.0722*c[2]};const e=document.querySelector('#new-record'),a=lum(getComputedStyle(e).color),b=lum(getComputedStyle(e).backgroundColor);return(Math.max(a,b)+.05)/(Math.min(a,b)+.05)})()})""")
   desktop=geometry();page.screenshot(path=str(root/"desktop.png"),full_page=True)
   page.set_viewport_size({"width":390,"height":844});mobile=geometry();page.screenshot(path=str(root/"mobile.png"),full_page=True)
   for g in (desktop,mobile):assert g["layout"]==case["layout"] and g["documentWidth"]==g["width"] and g["buttonMinimum"]>=44 and g["primaryContrast"]>=4.5,g
   assert (len(desktop["grid"].split())>1)==(case["layout"]=="gallery")
   page.get_by_role("button",name="Details for alpha").click();page.locator("[name='"+case["fields"][0]+"']").fill("Revised original record");page.get_by_role("button",name="Save").click();page.wait_for_function("document.querySelector('#records').textContent.includes('Revised original record')")
   page.reload();page.wait_for_function("document.querySelector('#records').textContent.includes('Revised original record')")
   page.get_by_role("button",name="Details for beta").click();page.locator("#remove-record").click();page.wait_for_function("document.querySelectorAll('.record').length===1")
   assert "alpha" in page.locator(".record").inner_text()and not errors,errors
   browser.close()
  # Restart the actual persistent server, not just the client page.
  server.terminate();server.wait(timeout=10)
  restarted=subprocess.Popen([sys.executable,str(root/"server.py"),"--store",str(store),"--port","0"],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
  try:
   import urllib.request
   port=int(restarted.stdout.readline().strip());data=json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/api/records?q=Revised",timeout=10));assert list(data)==["alpha"]
  finally:restarted.terminate();restarted.wait(timeout=10)
  return {"actualBrowserRendered":True,"actualLoopbackBackendConnected":True,"actualRecordAddSearchEditDeleteAndRestart":True,"desktop":desktop,"mobile":mobile,"screenshots":{"desktop":sha((root/"desktop.png").read_bytes()),"mobile":sha((root/"mobile.png").read_bytes())},"actualAndroidDeviceExecuted":False,"generalUserFacingQualityEstablished":False}
 finally:
  if server.poll()is None:server.terminate();server.wait(timeout=10)
def apk(root,result,a):
 android=result["androidCandidate"];files=android["generatedFiles"];pins={f["path"]:f["sha256"]for f in files}
 for f in files:assert sha(f["source"].encode())==f["sha256"]
 # Toolchain projection only normalizes the assessment envelope; no source
 # or package byte changes are made before actual javac/D8/AAPT2.
 draft={"schema":"asterion.control.complete-system-source-draft/1","originalNativeSchema":android["schema"],"publicationAuthorized":False,"originalSnapshotModified":False,"namespace":android["namespace"],"designDigest":result["mechanismDigest"],"sourceDigest":sha(json.dumps(pins,sort_keys=True).encode()),"files":files}
 f=root/"android-draft.json";write(f,draft);report=root/"apk-assessment.json"
 cmd=[sys.executable,str(pathlib.Path(__file__).with_name("verify_control_generated_system_apk.py")),str(f),"--javac",a.javac,"--java",a.java,"--android-jar",a.android_jar,"--aapt2",a.aapt2,"--r8-jar",a.r8_jar,"--apk",str(root/"candidate.apk"),"--report",str(report)]
 r=subprocess.run(cmd,capture_output=True,text=True);(root/"apk.log").write_text(r.stdout+r.stderr);r.check_returncode()
 j=json.loads(report.read_text());assert j["sourcePins"]==pins and j["unsigned"]and not j["androidDeviceExecuted"];return j
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--android-jar",required=True);p.add_argument("--aapt2",required=True);p.add_argument("--r8-jar",required=True);p.add_argument("--chromium",required=True);p.add_argument("--case",choices=CASES);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True);reports={}
 for name,case in CASES.items():
  if a.case and a.case!=name:continue
  root=(a.out/name).resolve();root.mkdir(exist_ok=True);r=native(a.kernel,case["goal"],name);write(root/"native.json",r);pins=materialize(root,r["generatedFiles"])
  assert [f["id"]for f in r["contract"]["recordFields"]]==case["fields"]and r["contract"]["searchableFields"]==case["search"]and r["contract"]["interfacePlan"]["layout"]==case["layout"]
  assert r["nativeProspectiveAssessment"]["candidateFrozenBeforeFinalEvaluation"]and r["nativeProspectiveAssessment"]["selectedStrategy"]=="inverted-index"
  if case.get("inferred"):assert r["contract"]["requirementsInference"]["fieldSchemaInferredFromSearchRoles"]and r["contract"]["requirementsInference"]["editableRecordOperationsInferredAsImplementation"]and r["contract"]["requirementsInference"]["exactWordMatchingInferredAsImplementation"]
  host=java_replay(root,r,case,a);print(json.dumps({"case":name,"actualHost":host}),flush=True)
  rendered=browser_eval(root,case,a);print(json.dumps({"case":name,"actualRendered":rendered}),flush=True)
  mobile=apk(root,r,a)
  reports[name]={"originalObjective":case["goal"],"nativeMechanismDigest":r["mechanismDigest"],"nativeContract":r["contract"],"nativeProspectiveAssessment":r["nativeProspectiveAssessment"],"exactGeneratedHostPins":pins,"actualHost":host,"actualWebQuality":rendered,"actualAndroidApk":mobile}
  print(json.dumps({"case":name,"actualUnsignedApk":True,"androidDeviceExecuted":False}),flush=True)
 write(a.out/"assessment.json",{"schema":"asterion.control.original-record-index-application-assessment/1","originalObjectivesDevelopmentAuthored":True,"independentDriversNotProvidedToNative":True,"cases":reports,"generalEngineeringQualified":False,"allOriginalRequirementsQualified":False,"actualAndroidDeviceExecuted":False})
if __name__=="__main__":main()
