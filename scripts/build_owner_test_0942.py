"""Owner-only 0.9.42 physical test APK, not a production release.

Build exactly the qualified corrective source in an isolated worktree.
Use an additional local non-debuggable ownerTest variant, never bypass or
modify the repository's production qualification tasks. Retain the exact
signed 0.9.41 donor's existing AI/model/runtime and pinned endpoint bytes.
No signing key export, publication, unattended installation or host restart.
"""
from pathlib import Path
import hashlib, ipaddress, json, os, re, shutil, socket, subprocess, sys, time
import urllib.request, urllib.parse, zipfile

BASE="5869acc2f5f5715e43720d6df69471db31b4a9a7"
CERT="9bc439712a0a460cc4703ebf254aaaf9bf3cc6e67b0ced6fc12162ed3ca3b9ad"
DONOR_SHA="b4fc82783f879ba40db0b0c8c9e6805cf6861bda4c2a3ea3cbf394815b6c48f0"
DONOR_ROOT=Path("D:/AsterionControlCorrective941-4567cc28")
DONOR=DONOR_ROOT/"Asterion-Control-v0.9.41-owner-candidate.apk"
TOOLS=DONOR_ROOT/"_owner_0941"
ROOT=Path("D:/AsterionControlOwnerTest942-5869acc")
WORK=ROOT/"_owner_test_0942"
STATE=Path(os.environ["LOCALAPPDATA"])/"AsterionControl"
SDK=Path(os.environ["LOCALAPPDATA"])/"Android/Sdk"
SIGNER=SDK/"build-tools/37.0.0/apksigner.bat"
AAPT=SDK/"build-tools/37.0.0/aapt.exe"
KEY=Path.home()/".android/debug.keystore"
GRADLE=TOOLS/"gradle/gradle-9.3.1/bin/gradle.bat"
ENV=dict(os.environ,GIT_TERMINAL_PROMPT="0",GCM_INTERACTIVE="Never",
         ASTERION_OWNER_KEYSTORE_PATH=str(KEY),ANDROID_HOME=str(SDK),ANDROID_SDK_ROOT=str(SDK),
         GRADLE_USER_HOME=str(TOOLS/"gradle-home"),ASTERION_CONTROL_RELEASE_VERSION_CODE="942",
         ASTERION_CONTROL_RELEASE_VERSION_NAME="0.9.42")
# No ambient AI packaging overrides. The existing production gates remain intact.
for name in ("ASTERION_CONTROL_AI_DELIVERY_ROOT","ASTERION_CONTROL_APKSIGNER","ASTERION_CONTROL_AAPT"):
    ENV.pop(name,None)

def emit(stage,**fields):
    print(json.dumps({"stage":stage,**fields},separators=(",",":")),flush=True)

def need(ok,message):
    if not ok: raise RuntimeError(message)

def sha(path):
    h=hashlib.sha256()
    with Path(path).open("rb") as f:
        for chunk in iter(lambda:f.read(1024*1024),b""):h.update(chunk)
    return h.hexdigest()

def run(args,**kw):
    args=list(map(str,args))
    if args[0].lower().endswith((".bat",".cmd")):
        args=["cmd.exe","/d","/c",subprocess.list2cmdline(args)]
    return subprocess.run(args,env=ENV,check=True,**kw)

def capture(args,timeout=120):
    return run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=timeout,
               text=True,encoding="utf-8",errors="replace").stdout.strip()

def git(path,*args):
    return capture(["git","-C",path,*args],240)

def cert(apk):
    report=capture([SIGNER,"verify","--print-certs",apk],180)
    certs=re.findall(r"(?m)^\s*(?:Signer #\d+|V[234](?:\.\d+)? Signer):?\s+certificate SHA-256 digest:\s*([0-9a-fA-F]{64})\s*$",report)
    need(bool(certs) and set(x.lower() for x in certs)=={CERT},"Original APK certificate mismatch")
    return CERT

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*a,**kw):return None

def api(path,method="GET",payload=None,timeout=30):
    base=(STATE/"agent-host.txt").read_text().strip().rstrip("/")
    url=urllib.parse.urlsplit(base)
    need(url.scheme=="http" and url.port==8911 and not url.username and not url.password
         and not url.path and not url.query and not url.fragment,"Original worker endpoint invalid")
    address=ipaddress.ip_address(url.hostname)
    need(address.version==4 and (address.is_private or address.is_loopback),"Worker endpoint not private")
    # Binding a socket verifies this address is currently assigned to this PC.
    with socket.socket(socket.AF_INET,socket.SOCK_STREAM) as check:check.bind((str(address),0))
    token=(STATE/"control-token.txt").read_text().strip()
    need(len(token)>=32,"Original worker authorization missing")
    req=urllib.request.Request(base+"/api/v1"+path,method=method,
        headers={"Authorization":"Bearer "+token,"Content-Type":"application/json"},
        data=None if payload is None else json.dumps(payload).encode())
    with urllib.request.build_opener(urllib.request.ProxyHandler({}),NoRedirect()).open(req,timeout=timeout) as response:
        return json.load(response)

def write_receipt(path,record):
    tmp=path.with_suffix(".tmp")
    tmp.write_text(json.dumps(record,indent=2),encoding="utf-8")
    os.replace(tmp,path)

def member_digest(z,name):
    h=hashlib.sha256()
    with z.open(name) as f:
        for chunk in iter(lambda:f.read(1024*1024),b""):h.update(chunk)
    return h.hexdigest()

def main():
    need(os.name=="nt","Existing owner Windows build host required")
    need(not ROOT.exists(),"Existing test workspace; inspect its receipts, do not replay")
    need(all(p.is_file() for p in (DONOR,SIGNER,AAPT,KEY,GRADLE,SDK/"platforms/android-37.0/android.jar")),
         "Owner donor, signer or installed toolchain unavailable")
    # Exact donor signed bytes independently checked, not a newly selected model.
    need(sha(DONOR)==DONOR_SHA,"Verified 0.9.41 donor changed")
    cert(DONOR)
    installed=api("/phone")
    info=installed.get("info") or {}
    need(installed.get("paired") and installed.get("reachable") and
         info.get("control_package")=="com.asterion.control" and info.get("control_version_code")==941,
         "Original paired 0.9.41 phone is not presently verified")
    java=next((x for x in (TOOLS/"jdk25").glob("*/bin/javac.exe")
               if capture([x,"-version"],20).startswith("javac 25")),None)
    need(java is not None,"Existing Java 25 unavailable")
    ENV["JAVA_HOME"]=str(java.parent.parent)
    ENV["PATH"]=str(java.parent)+os.pathsep+ENV.get("PATH","")
    need(git(DONOR_ROOT,"remote","get-url","origin").lower().rstrip("/").endswith(
         ("azrazieliz/asterion-comander","azrazieliz/asterion-comander.git")),"Original repository mismatch")
    git(DONOR_ROOT,"fetch","--no-tags","origin","refs/heads/work/control-owner-audit-corrections-20261204")
    need(git(DONOR_ROOT,"cat-file","-t",BASE)=="commit","Exact tested source missing")
    git(DONOR_ROOT,"worktree","add","--detach",ROOT,BASE)
    need(git(ROOT,"rev-parse","HEAD")==BASE and not git(ROOT,"status","--porcelain","--untracked-files=no"),
         "Exact isolated test source not established")
    WORK.mkdir()
    emit("source_and_installed_signer_verified",source=BASE,installed="0.9.41",test_version="0.9.42")
    # Retain exact donor model assets, including profiles and native runtime.
    # Do not import donor classes, manifests, resources or executable app code.
    main=ROOT/"android/app/src/main"
    expected={}
    with zipfile.ZipFile(DONOR) as z:
        names=z.namelist()
        retained=[n for n in names if not n.endswith("/") and
            (n.startswith("assets/models/") or n=="assets/control-cellular-endpoint.json"
             or re.fullmatch(r"lib/arm64-v8a/libasterion_llm\.so",n))]
        need("assets/control-cellular-endpoint.json" in retained and
             "lib/arm64-v8a/libasterion_llm.so" in retained and
             any(n.endswith(".gguf") for n in retained),"Donor runtime, model or endpoint incomplete")
        need(len(retained)==len(set(retained)),"Ambiguous donor members")
        for n in retained:
            need(".." not in n.split("/") and "\\" not in n,"Unsafe donor member")
            out=main/(n.replace("lib/","jniLibs/",1) if n.startswith("lib/") else n)
            need(out.resolve().is_relative_to(main.resolve()),"Invalid donor member path")
            out.parent.mkdir(parents=True,exist_ok=True)
            with z.open(n) as inp,out.open("wb") as target:shutil.copyfileobj(inp,target,1024*1024)
            expected[n]=member_digest(z,n)
            need(sha(out)==expected[n],"Retained donor asset mismatch")
    emit("frozen_installed_runtime_retained",members=len(expected))
    # Add a LOCAL test-only build type. Production :assembleRelease still
    # requires its unmodified verified production AI delivery.
    gradle_file=ROOT/"android/app/build.gradle"
    original=gradle_file.read_text("utf-8")
    need("verifyOwnerAiDelivery" in original and "verifyOwnerReleaseApk" in original,
         "Production qualification gates missing")
    local=original+"""
// LOCAL owner-only physical qualification variant; never publish this APK.
android {
  buildTypes {
    ownerTest {
      initWith release
      matchingFallbacks = ['release']
      signingConfig signingConfigs.ownerRelease
      debuggable false
    }
  }
}
"""
    gradle_file.write_text(local,encoding="utf-8")
    write_receipt(WORK/"build-intent.json",{"source":BASE,"version_code":942,
        "variant":"ownerTest","donor_sha256":DONOR_SHA,"retained":expected,"production_release":False})
    emit("building_owner_test",version="0.9.42",variant="ownerTest")
    log=WORK/"build.log"
    with log.open("wb") as out:
        run([GRADLE,"--no-daemon","--max-workers=2","--console=plain",":app:assembleOwnerTest"],
            cwd=ROOT/"android",stdout=out,stderr=subprocess.STDOUT,timeout=1800)
    candidates=list((ROOT/"android/app/build/outputs/apk/ownerTest").glob("*.apk"))
    need(len(candidates)==1,"Exact owner test APK not produced")
    apk=candidates[0]
    cert(apk)
    badging=capture([AAPT,"dump","badging",apk],180)
    need("package: name='com.asterion.control'" in badging and
         "versionCode='942'" in badging and "versionName='0.9.42'" in badging and
         "application-debuggable" not in badging,"APK identity/version/debuggable mismatch")
    with zipfile.ZipFile(apk) as z:
        names=z.namelist()
        for name,digest in expected.items():
            need(names.count(name)==1 and member_digest(z,name)==digest,
                 "Packaged frozen asset differs: "+name)
        need({n for n in names if not n.endswith("/") and n.startswith("assets/models/")}==
             {n for n in expected if n.startswith("assets/models/")},"Additional model asset in test APK")
    dest=ROOT/"Asterion-Control-v0.9.42-owner-test.apk"
    need(not dest.exists(),"Existing candidate conflict")
    shutil.copyfile(apk,dest)
    digest=sha(dest);size=dest.stat().st_size
    receipt={"source":BASE,"variant":"ownerTest","version":"0.9.42","version_code":942,
             "path":str(dest),"size":size,"sha256":digest,"signer":CERT,
             "donor_sha256":DONOR_SHA,"frozen_assets_verified":True,
             "production_release":False,"installed":False}
    write_receipt(WORK/"signed-candidate.json",receipt)
    emit("signed_test_candidate_verified",**receipt)
    # One explicit owner-authorized private transfer; retain intent and ID,
    # never silently resend a potentially admitted file.
    phone=api("/phone")
    need(phone.get("paired") and phone.get("reachable") and
         (phone.get("info") or {}).get("control_version_code")==941,"Paired phone changed before transfer")
    write_receipt(WORK/"delivery-intent.json",{"source":BASE,"size":size,"sha256":digest})
    result=api("/phone/transfers","POST",{"pc_path":str(dest)},timeout=45)
    ident=result["id"]
    need(re.fullmatch(r"[a-f0-9]{32}",ident) is not None,"Invalid transfer receipt")
    (WORK/"transfer-id.txt").write_text(ident)
    emit("phone_transfer_admitted",transfer_id=ident)
    until=time.monotonic()+1200
    last=-1
    while time.monotonic()<until:
        row=api("/phone/transfers/"+ident,timeout=30)
        need(row.get("id")==ident,"Transfer receipt identity changed")
        state=row.get("state");done=row.get("bytes_sent",0)
        if done//(32*1024*1024)!=last:
            last=done//(32*1024*1024)
            emit("phone_transfer_progress",bytes=done,size=size,state=state)
        if state=="completed":
            proof=row.get("result") or {}
            need(proof.get("verified") is True and proof.get("sha256")==digest and
                 proof.get("size")==size and proof.get("location","").startswith("Downloads/Asterion Control/"),
                 "Phone delivery not checksum-verified")
            receipt.update(delivered=True,transfer_id=ident,location=proof["location"])
            write_receipt(WORK/"signed-candidate.json",receipt)
            emit("phone_delivery_verified",**receipt)
            return
        if state in ("failed","cancelled","outcome_unknown") and not row.get("worker_active"):
            raise RuntimeError("Transfer not complete; retained receipt "+ident)
        time.sleep(2)
    raise RuntimeError("Transfer remains unverified; inspect retained receipt "+ident)

if __name__=="__main__":
    try:main()
    except Exception as exc:
        # Keep raw build and signer diagnostics on the existing PC.
        emit("blocked",error=type(exc).__name__,detail=str(exc)[:280],
             log=str(WORK/"build.log"))
        raise SystemExit(1)
