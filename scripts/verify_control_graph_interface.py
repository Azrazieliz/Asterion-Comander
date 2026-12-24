#!/usr/bin/env python3
"""Independent graph workspace interaction + rendered layout assessment.
The native emitter is the only production source of candidate assets.
"""
import argparse,functools,hashlib,http.server,json,pathlib,subprocess,tempfile,threading,zipfile,xml.etree.ElementTree as ET,re
from playwright.sync_api import sync_playwright
def sha(data):return hashlib.sha256(data).hexdigest()
class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self,*a):pass
def run_kernel(binary,objective):
    p=subprocess.Popen([binary],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    req={"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"independent-graph-interface-objective","grant":{"memoryBytes":128<<20,"steps":16384}}
    try:
        while True:
            p.stdin.write(json.dumps(req)+"\n");p.stdin.flush()
            line=p.stdout.readline()
            if not line:raise RuntimeError("Kernel exited")
            r=json.loads(line)
            if "result" in r and r.get("ok") is True:r=r["result"]
            if r.get("state")!="suspended":break
            req["checkpoint"]=r["checkpoint"]
        assert r["state"]=="native-incremental-graph-source-proposed",str(r)[:3000]
        return r
    finally:
        p.stdin.close();p.wait(timeout=10)
def evaluate(browser,ui,group,screens):
    files=ui["generatedFiles"];config=ui["config"];prefix=config["digest"][:12];assert config["localField"]==group["localField"] and config["dependencyField"]==group["dependencyField"] and config["resultField"]==group["resultField"]
    with tempfile.TemporaryDirectory() as tmp:
        root=pathlib.Path(tmp)
        for f in files:
            path=root/f["path"];assert path.parent==root;raw=f["source"].encode();assert sha(raw)==f["sha256"];path.write_bytes(raw)
        handler=functools.partial(Quiet,directory=str(root));server=http.server.ThreadingHTTPServer(("127.0.0.1",0),handler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        url=f"http://127.0.0.1:{server.server_port}/graph_workspace.html"
        context=browser.new_context(viewport={"width":1280,"height":900})
        page=context.new_page();errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
        page.goto(url);page.locator("#status").wait_for()
        def node(id):return page.locator(".node").filter(has=page.get_by_text(id,exact=True))
        def wait_save():page.wait_for_function("document.querySelector('#status').textContent==='Saved locally' && !document.querySelector('#save').disabled")
        def add(id,val,deps):
            page.locator("#new").click();page.locator("#name").fill(id);page.locator("#local").fill(str(val))
            for d in deps:page.get_by_label(d,exact=True).check()
            page.locator("#save").click();wait_save();assert node(id).count()==1
        def values():return {x.get_attribute("data-id"):int(x.locator("b").inner_text())for x in page.locator(".node").all()}
        for name,val,deps in zip("abcde",group["initialLocals"],[[],["a"],["a"],["b","c"],[]]):add(name,val,deps)
        assert values()==group["initialValues"];assert page.locator("#edges path").count()==4
        node("a").click();page.locator("#local").fill(str(group["changedLocal"]));page.locator("#save").click();wait_save()
        assert values()==group["updatedValues"];assert page.locator(".node.changed").count()==4
        assert set(page.locator(".node.changed").evaluate_all("(els)=>els.map(e=>e.dataset.id)"))==set("abcd")
        node("d").click();page.screenshot(path=str(screens/(prefix+"-desktop.png")),full_page=True)
        def layout():
            return page.evaluate(r"""() => ({width:innerWidth, documentWidth:document.documentElement.scrollWidth,
                 nodeLabelContrast:(()=>{const lum=s=>{const c=s.match(/\d+/g).slice(0,3).map(v=>{const n=Number(v)/255;return n<=.04045?n/12.92:((n+.055)/1.055)**2.4;});return .2126*c[0]+.7152*c[1]+.0722*c[2]};const n=document.querySelector('.node'),a=lum(getComputedStyle(n.querySelector('strong')).color),b=lum(getComputedStyle(n).backgroundColor);return (Math.max(a,b)+.05)/(Math.min(a,b)+.05)})(),
                 visibleButtons:[...document.querySelectorAll('button:not([hidden])')].filter(e=>e.getBoundingClientRect().height>0).map(e=>({label:e.textContent,height:e.getBoundingClientRect().height,width:e.getBoundingClientRect().width})),graphScrollable:document.querySelector('.viewport').scrollWidth>=document.querySelector('.viewport').clientWidth})""")
        desktop=layout()
        node("a").click();page.get_by_label("d",exact=True).check();page.locator("#save").click();page.wait_for_function("document.querySelector('#error').textContent.includes('Cyclic')")
        assert values()==group["updatedValues"];assert node("a").count()==1
        node("a").click();page.locator("#local").fill(str(1<<63));page.locator("#save").click();page.wait_for_function("document.querySelector('#error').textContent.includes('overflow')")
        assert values()==group["updatedValues"]
        node("a").click();page.locator("#remove").click();page.wait_for_function("document.querySelector('#error').textContent.includes('Unknown dependency')")
        assert values()==group["updatedValues"]
        page.reload();page.wait_for_function("document.querySelector('#status').textContent==='Workspace restored'");assert values()==group["updatedValues"];assert page.locator(".node.changed").count()==4
        page.set_viewport_size({"width":390,"height":844});node("a").click();page.screenshot(path=str(screens/(prefix+"-mobile.png")),full_page=True);mobile=layout()
        for l in [desktop,mobile]:
            assert l["width"]==l["documentWidth"] and l["nodeLabelContrast"]>=4.5,l
            assert all(b["height"]>=44 and b["width"]>=44 for b in l["visibleButtons"]),l
        # Independently exercise exact values that the JS Number type cannot represent.
        boundary=group.get("signedBoundary",{"localMin":-(1<<63),"valueMin":-(1<<63),"localMax":(1<<63)-1,"valueMax":(1<<63)-1,"derivedOverflowLocal":1})
        add("signed-boundary",boundary["localMin"],[]);assert values()["signed-boundary"]==boundary["valueMin"]
        node("signed-boundary").click();page.locator("#local").fill(str(boundary["localMax"]));page.locator("#save").click();wait_save();assert values()["signed-boundary"]==boundary["valueMax"]
        snapshot=values();page.locator("#new").click();page.locator("#name").fill("derived-overflow");page.locator("#local").fill(str(boundary["derivedOverflowLocal"]));page.get_by_label("signed-boundary",exact=True).check();page.locator("#save").click();page.wait_for_function("document.querySelector('#error').textContent.toLowerCase().includes('overflow')")
        assert values()==snapshot and node("derived-overflow").count()==0
        assert not errors,errors
        context.close();server.shutdown();server.server_close()
        return {"config":config,"actualBrowserRendered":True,"actualAsyncWorkerEvaluation":True,"independentValuesVerified":True,"affectedNodesVerified":4,"invalidCandidateRollbackChecks":4,"exactSignedBoundariesVerified":True,"derivedOverflowRejected":True,"reloadPersistenceVerified":True,"desktop":desktop,"mobile":mobile,"exactGeneratedSourcePins":{f["path"]:f["sha256"]for f in files},"screenshots":{k:sha((screens/(prefix+"-"+k+".png")).read_bytes())for k in ["desktop","mobile"]},"androidDeviceExecuted":False}
def apk_assessment(ui,tools,out):
    android=ui["androidCandidate"];package=android["package"];pins={}
    with tempfile.TemporaryDirectory() as tmp:
        root=pathlib.Path(tmp)
        for f in android["generatedFiles"]:
            rel=pathlib.PurePosixPath(f["path"]);assert not rel.is_absolute() and ".." not in rel.parts and f["path"] not in pins
            raw=f["source"].encode();assert sha(raw)==f["sha256"];pins[f["path"]]=f["sha256"];path=root/rel;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(raw)
        for f in ui["generatedFiles"]:assert pins["assets/"+f["path"]]==f["sha256"]
        manifest=root/"AndroidManifest.xml";ns="{http://schemas.android.com/apk/res/android}";m=ET.parse(manifest).getroot()
        assert m.attrib["package"]==package and not m.findall("uses-permission")
        minapi=m.find("uses-sdk").attrib[ns+"minSdkVersion"]
        classes=root/"classes";classes.mkdir();dex=root/"dex";dex.mkdir()
        def run(*cmd):
            r=subprocess.run(list(map(str,cmd)),check=True,capture_output=True,text=True);return r.stdout+r.stderr
        javac,java,androidjar,aapt,r8=tools
        run(javac,"--release","17","-cp",androidjar,"-d",classes,*root.rglob("*.java"))
        run(java,"-cp",r8,"com.android.tools.r8.D8","--min-api",minapi,"--lib",androidjar,"--output",dex,*classes.rglob("*.class"))
        apk=root/"workspace.apk";run(aapt,"link","-I",androidjar,"--manifest",manifest,"-A",root/"assets","-o",apk)
        dexes=list(dex.glob("classes*.dex"));assert dexes
        with zipfile.ZipFile(apk,"a",compression=zipfile.ZIP_DEFLATED)as z:
            for d in dexes:z.write(d,d.name)
        badging=run(aapt,"dump","badging",apk);permissions=run(aapt,"dump","permissions",apk)
        assert f"name='{package}'" in badging and f"name='{package}.GraphActivity'" in badging
        assert not re.findall(r"uses-permission: name='([^']+)'",permissions)
        with zipfile.ZipFile(apk)as z:
            assert z.testzip() is None and {"AndroidManifest.xml","classes.dex"}<=set(z.namelist())
            assert all(sha(z.read("assets/"+f["path"]))==f["sha256"]for f in ui["generatedFiles"])
            assert not any(n.upper().startswith("META-INF/")and n.upper().endswith((".RSA",".DSA",".SF"))for n in z.namelist())
        assert all(sha((root/path).read_bytes())==digest for path,digest in pins.items())
        dest=out/(package+".apk");dest.write_bytes(apk.read_bytes())
        return {"actualUnsignedApkAssembled":True,"androidDeviceExecuted":False,"exactSourcePins":pins,"assetPinsVerified":True,"permissions":[],"apkSha256":sha(dest.read_bytes()),"apkBytes":dest.stat().st_size,"toolSha256":{k:sha(pathlib.Path(t).read_bytes())for k,t in zip(["javac","java","android.jar","aapt2","r8.jar"],tools)},"badging":badging}
def main():
    p=argparse.ArgumentParser();p.add_argument("--kernel");p.add_argument("--work",type=pathlib.Path);p.add_argument("--fixture",required=True,type=pathlib.Path);p.add_argument("--screens",required=True,type=pathlib.Path);p.add_argument("--report",required=True,type=pathlib.Path);p.add_argument("--development-template-dir",type=pathlib.Path);p.add_argument("--android-tools",nargs=5);a=p.parse_args()
    assert sum(bool(v)for v in [a.kernel,a.work,a.development_template_dir])==1
    retained=json.loads(a.work.read_bytes())["mechanisms"] if a.work else []
    a.screens.mkdir(parents=True,exist_ok=True);data=json.loads(a.fixture.read_text());reports=[]
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path=__import__("os").environ.get("CONTROL_CHROMIUM_BINARY","/usr/bin/chromium"),args=["--no-sandbox","--disable-dev-shm-usage","--disable-background-networking"])
        for i,group in enumerate(data["groups"]):
            if a.work:
                mechanism=next(x for x in retained if x["originalObjective"]==group["objective"]);assert mechanism["state"]=="native-incremental-graph-source-proposed" and not mechanism["publicationAuthorized"]
                ui=mechanism["interfaceCandidate"];assert ui["originalMechanismDigest"]==mechanism["mechanismDigest"]
            elif a.kernel:ui=run_kernel(a.kernel,group["objective"])["interfaceCandidate"]
            else:
                config={k:group[k]for k in ["localField","dependencyField","resultField"]};config.update({"digest":sha(group["objective"].encode()),"entity":["task","assembly"][i],"arithmetic":"add","aggregate":["maximum","sum"][i],"emptyAggregate":"0"})
                source={"graph_contract.js":"const GRAPH_CONTRACT=Object.freeze("+json.dumps(config)+");"}
                for name in ["graph_workspace.html","graph_workspace.css","graph_workspace.js","graph_workspace_worker.js"]:source[name]=(a.development_template_dir/name).read_text()
                ui={"config":config,"generatedFiles":[{"path":k,"source":v,"sha256":sha(v.encode())}for k,v in source.items()]}
            report=evaluate(browser,ui,group,a.screens)
            if a.android_tools:
                assert a.kernel or a.work;report["androidApkAssessment"]=apk_assessment(ui,a.android_tools,a.screens)
            reports.append(report)
        browser.close()
    report={"schema":"asterion.control.independent-graph-workspace-render/1","actualNativeEmittedSources":bool(a.kernel or a.work),"sourceWorkSha256":sha(a.work.read_bytes())if a.work else None,"actualRetainedWorkSource":bool(a.work),"developmentTemplateSmokeOnly":bool(a.development_template_dir),"fixtureSha256":sha(a.fixture.read_bytes()),"reports":reports,"androidDeviceExecuted":False,"generalInterfaceInventionQualified":False}
    a.report.write_text(json.dumps(report,indent=2));print(json.dumps({"actualNativeEmittedSources":bool(a.kernel or a.work),"renderedWorkspaces":len(reports),"rollbackChecks":sum(r["invalidCandidateRollbackChecks"]for r in reports),"actualAsyncWorkerEvaluation":True}))
if __name__=="__main__":main()
