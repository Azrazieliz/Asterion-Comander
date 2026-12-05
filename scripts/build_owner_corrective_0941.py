"""Build the owner-only corrective 0.9.41 candidate on the existing Windows PC.

No key generation, no public publishing, no phone installation. The existing
paired transfer API is used only after signature, package, native ABI, asset
and APK checksum verification. The original signed APK remains untouched.
"""
from __future__ import annotations
import hashlib,json,os,re,shutil,subprocess,sys,time,urllib.request,urllib.error,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
DONOR=Path("D:/AsterionControlCellular939-0b4056ba/Asterion-Control-v0.9.39-cellular-release.apk")
CERT="9bc439712a0a460cc4703ebf254aaaf9bf3cc6e67b0ced6fc12162ed3ca3b9ad"
MODEL="assets/models/Qwen3-0.6B-Q4_K_M.gguf"
MODEL_SHA="373db06783953f0981572d008f183eb2167b93304f5adbf7c4ce6ed6a91ee437"
ENDPOINT="assets/control-cellular-endpoint.json"
ARTIFACT=15309178253
ARTIFACT_SHA="4eb5da7d0a3fb0447c75b2dfd10016e14ed25c512e05cc9bdb8020759fd925f5"
ARTIFACT_SOURCE="8ebcbedac74664083bd3901c1b7bdfaedf32be25"
CPP={"CMakeLists.txt":"ea81cc53b00fd5e67367de039ad6fe673f12e82f","context_pack.h":"c4dd0bb8df56b3a6f17c79dae146a5cbc5e5912f","native_vision.cpp":"086d9c07b02d2f0be1a215125ccc2974aa068da8","native_vision.h":"3b3de420c3483fea86f605021c1523d093131d96","on_device_llm.cpp":"4472b37cad14fc8d7a700946f9c42d893cf6091e"}
RUNTIME="4b77dee0524c64b8471869232e2958bd9589607d"
BASE=Path(os.environ["LOCALAPPDATA"])/"AsterionControl"
SDK=Path(os.environ["LOCALAPPDATA"])/"Android/Sdk"
JAVA=Path("C:/Program Files/Android/Android Studio/jbr")
KEY=Path.home()/".android/debug.keystore"
WORK=ROOT/"_owner_0941"
WORK.mkdir(exist_ok=True)
LOG=WORK/"build.log"
ENV=dict(os.environ,JAVA_HOME=str(JAVA),ANDROID_HOME=str(SDK),ANDROID_SDK_ROOT=str(SDK),
         ASTERION_OWNER_KEYSTORE_PATH=str(KEY),GRADLE_USER_HOME=str(WORK/"gradle-home"),
         GIT_TERMINAL_PROMPT="0",GCM_INTERACTIVE="Never",
         TEMP=str(WORK/"tmp"),TMP=str(WORK/"tmp"))
(WORK/"tmp").mkdir(exist_ok=True)
ENV["PATH"]=str(JAVA/"bin")+os.pathsep+ENV.get("PATH","")
def emit(stage,**fields):
    print(json.dumps({"stage":stage,**fields},separators=(",",":")),flush=True)
def require(ok,message):
    if not ok:raise RuntimeError(message)
def sha(p):
    h=hashlib.sha256()
    with Path(p).open("rb") as f:
        for chunk in iter(lambda:f.read(1024*1024),b""):h.update(chunk)
    return h.hexdigest()
def git(*args):
    return subprocess.check_output(["git","-C",str(ROOT),*args],env=ENV,stderr=subprocess.DEVNULL,text=True,timeout=60).strip()
def run(args,**kw):
    args=[str(x) for x in args]
    if args[0].lower().endswith((".bat",".cmd")):
        args=["cmd.exe","/d","/c",subprocess.list2cmdline(args)]
    return subprocess.run(args,env=ENV,check=True,**kw)
def capture(args,timeout=120):
    return run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=timeout,text=True,encoding="utf-8",errors="replace").stdout
def get_cert(path,signer):
    report=capture([signer,"verify","--print-certs",path],180)
    # SDK 35 uses "Signer #1"; SDK 37 labels the signature scheme.
    # Require every reported APK signing certificate to equal the owner pin.
    certs=re.findall(r"(?m)^\s*(?:Signer #\d+|V[234](?:\.\d+)? Signer):?\s+certificate SHA-256 digest:\s*([0-9a-fA-F]{64})\s*$",report)
    require(bool(certs),"APK signer fingerprint missing from verification output")
    require(set(x.lower() for x in certs)=={CERT},"APK signing certificate differs from original owner")
    return CERT
def copy_member(z,name,target,expected=None):
    info=z.getinfo(name)
    require(info.file_size>0 and info.file_size<2*1024**3,"Invalid asset size")
    target.parent.mkdir(parents=True,exist_ok=True)
    with z.open(info) as inp,target.open("wb") as out:shutil.copyfileobj(inp,out,1024*1024)
    if expected:require(sha(target)==expected,"Asset checksum mismatch: "+target.name)
    return sha(target)
def verify_packaged_runtime(apk, profile, native_sha, endpoint_sha):
    expected = {MODEL: (profile["bytes"], MODEL_SHA),
                ENDPOINT: (None, endpoint_sha),
                "lib/arm64-v8a/libasterion_llm.so": (None, native_sha)}
    require(MODEL == "assets/models/"+profile["file"] and
            profile["sha256"] == MODEL_SHA, "Packaged model does not match signed profile")
    with zipfile.ZipFile(apk) as archive:
        for name, (size, digest) in expected.items():
            require(archive.namelist().count(name)==1, "Missing or ambiguous packaged asset: "+name)
            entry=archive.getinfo(name)
            require(entry.file_size>0 and (size is None or entry.file_size==size), "Packaged size differs: "+name)
            h=hashlib.sha256()
            with archive.open(entry) as stream:
                for chunk in iter(lambda:stream.read(1024*1024),b""):h.update(chunk)
            require(h.hexdigest()==digest, "Packaged asset differs: "+name)

def github_token():
    gh=shutil.which("gh")
    if gh:
        p=subprocess.run([gh,"auth","token","--hostname","github.com"],env=ENV,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,timeout=20,text=True)
        if p.returncode==0 and p.stdout.strip():return p.stdout.strip()
    p=subprocess.run(["git","credential","fill"],input="protocol=https\nhost=github.com\n\n",env=ENV,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,timeout=20,text=True,cwd=ROOT)
    if p.returncode==0:
        fields=dict(line.split("=",1) for line in p.stdout.splitlines() if "=" in line)
        if fields.get("password"):return fields["password"]
    raise RuntimeError("Existing GitHub authentication unavailable for retained native artifact")
def download(url,path,expected,token=None):
    if path.is_file() and sha(path)==expected:return
    req=urllib.request.Request(url,headers={"User-Agent":"Asterion-owner-build","Accept":"application/vnd.github+json"})
    # Never carry a GitHub bearer to the redirect/object-storage origin.
    if token:req.add_unredirected_header("Authorization","Bearer "+token)
    tmp=path.with_suffix(".partial")
    with urllib.request.urlopen(req,timeout=90) as r,tmp.open("wb") as f:shutil.copyfileobj(r,f,1024*1024)
    require(sha(tmp)==expected,"Downloaded archive checksum mismatch")
    os.replace(tmp,path)
def select_java():
    """Match Java 25 CI; Tor contains Java 24 (major 68) bytecode."""
    candidates=[JAVA,Path(os.environ.get("JAVA_HOME","C:/nonexistent"))]
    for base in (Path("C:/Program Files/Java"),Path("C:/Program Files/Eclipse Adoptium"),
        Path("C:/Program Files/Microsoft"),Path("D:/Tools"),Path.home()/".jdks",
        Path.home()/".gradle/jdks",Path("D:/AsterionGradleCache/jdks"),WORK/"jdk25"):
        if base.is_dir():candidates.extend(p for p in base.iterdir() if p.is_dir())
    def usable(p):
        compiler=p/"bin/javac.exe"
        if not compiler.is_file():return False
        r=subprocess.run([str(compiler),"-version"],capture_output=True,text=True,errors="replace",timeout=20)
        return r.returncode==0 and re.match(r"javac 25(?:\.|\s|$)",(r.stdout+r.stderr).strip()) is not None
    home=next((p for p in candidates if usable(p)),None)
    if home is None:
        # Official free Temurin release, immutable SHA-256 from vendor's release.
        archive=WORK/"OpenJDK25U-jdk_x64_windows_hotspot_25.0.5.1_2.zip"
        digest="849d380ab0a64d9098e7d3a2de28beb73841c3b255c8284f019ccd8748c5eb5b"
        url="https://github.com/adoptium/temurin25-binaries/releases/download/jdk-25.0.5.1%2B2/OpenJDK25U-jdk_x64_windows_hotspot_25.0.5.1_2.zip"
        download(url,archive,digest)
        folder=WORK/"jdk25";folder.mkdir(exist_ok=True)
        with zipfile.ZipFile(archive) as z:
            for entry in z.infolist():
                require((folder/entry.filename).resolve().is_relative_to(folder.resolve()),"Invalid JDK archive path")
            z.extractall(folder)
        home=next((p for p in folder.iterdir() if p.is_dir() and usable(p)),None)
    require(home is not None,"Compatible verified Java 25 compiler unavailable")
    ENV["JAVA_HOME"]=str(home)
    ENV["PATH"]=str(home/"bin")+os.pathsep+os.environ.get("PATH","")
    emit("java_toolchain_verified",version=capture([home/"bin/javac.exe","-version"],20).strip())
    return home

def gradle():
    # Match the verified CI Gradle version. Reuse an existing installation if present.
    roots=[Path.home()/".gradle/wrapper/dists/gradle-9.3.1-bin",
           Path("D:/AsterionGradleCache/wrapper/dists/gradle-9.3.1-bin"),WORK/"gradle"]
    for root in roots:
        if root.exists():
            found=next(root.rglob("gradle-9.3.1/bin/gradle.bat"),None)
            if found:return found
    base="https://services.gradle.org/distributions/gradle-9.3.1-bin.zip"
    with urllib.request.urlopen(base+".sha256",timeout=30) as r:expected=r.read(128).decode("ascii").strip()
    require(re.fullmatch("[0-9a-f]{64}",expected) is not None,"Gradle distribution hash invalid")
    archive=WORK/"gradle-9.3.1-bin.zip"
    download(base,archive,expected)
    target=WORK/"gradle"
    target.mkdir(exist_ok=True)
    with zipfile.ZipFile(archive) as z:
        for member in z.infolist():
            require((target/member.filename).resolve().is_relative_to(target.resolve()),"Invalid Gradle archive path")
        z.extractall(target)
    result=target/"gradle-9.3.1/bin/gradle.bat"
    require(result.is_file(),"Gradle executable missing")
    return result
def api(path,method="GET",payload=None,timeout=30):
    base=(BASE/"agent-host.txt").read_text().strip().rstrip("/")
    token=(BASE/"control-token.txt").read_text().strip()
    req=urllib.request.Request(base+"/api/v1"+path,method=method,headers={"Authorization":"Bearer "+token,"Content-Type":"application/json"},
        data=None if payload is None else json.dumps(payload).encode())
    with urllib.request.urlopen(req,timeout=timeout) as r:return json.load(r)
def main():
    require(os.name=="nt" and str(ROOT).upper().startswith("D:\\"),"Original Windows D: build root required")
    require(DONOR.is_file() and KEY.is_file() and (JAVA/"bin/java.exe").is_file(),"Original APK/signing/build inputs missing")
    require((SDK/"platforms/android-37.0/android.jar").is_file(),"Qualified Android platform missing")
    require(not git("status","--porcelain","--untracked-files=no"),"Tracked source changes present")
    require("versionCode 941" in (ROOT/"android/app/build.gradle").read_text(),"Wrong release version")
    require(git("remote","get-url","origin").lower().rstrip("/").endswith(("azrazieliz/asterion-comander","azrazieliz/asterion-comander.git")),"Unexpected source repository")
    for name,expected in CPP.items():
        require(git("hash-object","--",str(ROOT/"android/app/src/main/cpp"/name))==expected,"Native source mismatch: "+name)
    tools=SDK/"build-tools/37.0.0"
    signer=tools/"apksigner.bat";aapt=tools/"aapt.exe"
    require(signer.is_file() and aapt.is_file(),"Android signing tools missing")
    get_cert(DONOR,signer)
    phone=api("/phone")
    installed=phone.get("info",{}).get("control_version_name","")
    require(phone.get("paired") and phone.get("reachable") and installed in ("0.9.40","0.9.41"),"Expected paired Samsung not reachable")
    emit("source_and_original_signer_verified",source=git("rev-parse","HEAD"),installed=installed)
    with zipfile.ZipFile(DONOR) as z:
        model=ROOT/"android/app/src/main"/MODEL
        copy_member(z,MODEL,model,MODEL_SHA)
        endpoint=ROOT/"android/app/src/main"/ENDPOINT
        endpoint_sha=copy_member(z,ENDPOINT,endpoint)
        cfg=json.loads(endpoint.read_text("utf-8"))
        require(cfg.get("port")==8996 and cfg.get("version") in (1,2) and cfg.get("certificate_der_b64"),"Original paired endpoint invalid")
    archive=WORK/"native-artifact.zip"
    if not archive.is_file() or sha(archive)!=ARTIFACT_SHA:
        download("https://api.github.com/repos/Azrazieliz/Asterion-Comander/actions/artifacts/"+str(ARTIFACT)+"/zip",archive,ARTIFACT_SHA,github_token())
    with zipfile.ZipFile(archive) as z:
        def entry(name):
            matches=[n for n in z.namelist() if n.rsplit("/",1)[-1]==name]
            require(len(matches)==1,"Ambiguous native artifact entry")
            return matches[0]
        manifest=json.loads(z.read(entry("build.json")))
        require(manifest.get("source_commit")==ARTIFACT_SOURCE and manifest.get("runtime_revision")==RUNTIME
            and manifest.get("abi")=="arm64-v8a" and manifest.get("vulkan_linked") is True
            and manifest.get("cpu_backend_retained") is True,"Native artifact provenance mismatch")
        native=ROOT/"android/app/src/main/jniLibs/arm64-v8a/libasterion_llm.so"
        native_sha=copy_member(z,entry("libasterion_llm.so"),native,manifest["native_library_sha256"])
        require(native.stat().st_size==manifest["native_library_bytes"],"Native library size mismatch")
        elf=z.read(entry("native-elf.txt")).decode("utf-8")
        require("AArch64" in elf and all("Java_com_asterion_control_OnDeviceLlm_"+name in elf for name in
            ("nativeLoadProfile","nativeGenerate","nativeConfigureContext","nativeAnalyzeImage","nativeVisionAvailable","nativeBackendReport","nativeVulkanProbe")),"Native JNI contract mismatch")
    emit("runtime_assets_verified",artifact=ARTIFACT,native_sha256=native_sha,model_sha256=MODEL_SHA)
    select_java()
    g=gradle()
    # The shared Windows transform cache failed to expose the Tor AAR's actual
    # classes despite a valid download. Use an isolated Gradle home. Do not
    # alter shared caches, installed dependencies or owner toolchains.
    emit("building_signed_candidate",gradle="9.3.1",version="0.9.41",isolated_cache=True)
    with LOG.open("wb") as out:
        run([g,"--no-daemon","--max-workers=2","--console=plain",":app:assembleRelease"],cwd=ROOT/"android",stdout=out,stderr=subprocess.STDOUT,timeout=1800)
    apk=ROOT/"android/app/build/outputs/apk/release/app-release.apk"
    require(apk.is_file(),"Release APK missing")
    get_cert(apk,signer)
    badging=capture([aapt,"dump","badging",apk],120)
    require("package: name='com.asterion.control'" in badging and "versionCode='941'" in badging
        and "versionName='0.9.41'" in badging and "application-debuggable" not in badging,"APK package/version/debuggable mismatch")
    profile=json.loads((ROOT/"android/app/src/main/assets/models/control-model.json").read_text("utf-8"))
    verify_packaged_runtime(apk,profile,native_sha,endpoint_sha)
    dest=ROOT/"Asterion-Control-v0.9.41-owner-candidate.apk"
    require(not dest.exists() or sha(dest)==sha(apk),"Conflicting existing candidate")
    if not dest.exists():shutil.copyfile(apk,dest)
    digest=sha(dest)
    size=dest.stat().st_size
    receipt={"source":git("rev-parse","HEAD"),"version":"0.9.41","version_code":941,
      "path":str(dest),"size":size,"sha256":digest,"signer":CERT,"artifact":ARTIFACT,"native_sha256":native_sha,"physical_accepted":False}
    (WORK/"signed-candidate.json").write_text(json.dumps(receipt,indent=2),encoding="utf-8")
    emit("signed_candidate_verified",**receipt)
    if "--deliver" not in sys.argv:return
    # Owner explicitly requested a copy to the existing paired Samsung.
    # No public feed, new gateway, unattended install, or automatic resend.
    result=api("/phone/transfers","POST",{"pc_path":str(dest)},timeout=45)
    ident=result["id"]
    require(re.fullmatch("[a-f0-9]{32}",ident) is not None,"Transfer receipt invalid")
    emit("phone_transfer_accepted",transfer_id=ident)
    (WORK/"transfer-id.txt").write_text(ident)
    until=time.monotonic()+1200
    last=-1
    while time.monotonic()<until:
        row=api("/phone/transfers/"+ident,timeout=30)
        require(row.get("id")==ident,"Transfer receipt identity changed")
        state=row.get("state")
        done=row.get("bytes_sent",0)
        if done//(32*1024*1024)!=last:
            last=done//(32*1024*1024)
            emit("phone_transfer_progress",bytes=done,size=size,state=state)
        if state=="completed":
            proof=row.get("result") or {}
            require(proof.get("verified") is True and proof.get("sha256")==digest and proof.get("size")==size
                and proof.get("location","").startswith("Downloads/Asterion Control/"),"Phone delivery not checksum verified")
            emit("phone_delivery_verified",transfer_id=ident,sha256=digest,size=size,location=proof["location"],installed=False)
            return
        if state in ("failed","cancelled","outcome_unknown") and not row.get("worker_active"):
            raise RuntimeError("Transfer not completed: "+str(state)+"; retained receipt "+ident)
        time.sleep(2)
    raise RuntimeError("Transfer status not yet verified; retained receipt "+ident)
if __name__=="__main__":
    try:main()
    except Exception as exc:
        # Keep raw build logs only on the owner PC, do not disclose tokens.
        emit("blocked",error=type(exc).__name__,detail=str(exc)[:280],build_log=str(LOG))
        raise SystemExit(1)
