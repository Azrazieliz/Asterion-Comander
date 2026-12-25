"""Re-use immutable host dependency artifacts built by the exact locked Control
Cargo graph, while compiling the exact clean native acoustic source with the
official build.rs identity. No admission override or synthetic build pin."""
import hashlib,json,os,pathlib,shlex,subprocess,sys
if len(sys.argv)!=4:
 raise SystemExit("usage: with_control_native_identity.py -- python /path/to/this_script DEPENDENCY_CHECKOUT LOCKED_CARGO_RUSTC_LOG NEW_OUTPUT_DIRECTORY")
root=pathlib.Path.cwd();graph=pathlib.Path(sys.argv[1]).resolve(strict=True);log=pathlib.Path(sys.argv[2]).resolve(strict=True);out=pathlib.Path(sys.argv[3]).resolve()
if out.is_relative_to(root):raise ValueError("Host artifacts must remain outside the clean committed source checkout")
if out.exists():raise ValueError("New direct host artifact directory required")
def git(r,*a):return subprocess.check_output(["git","-C",str(r),*a],text=True).strip()
if git(root,"status","--porcelain","--untracked-files=normal"):raise ValueError("Exact committed source required")
if git(root,"rev-parse","HEAD:shared/asterion-files")!=git(graph,"rev-parse","HEAD:shared/asterion-files") or git(graph,"status","--porcelain","--untracked-files=normal","--","shared/asterion-files"):raise ValueError("Immutable shared dependency source changed")
# The previous complete locked host dependency build used this exact lock;
# optional direct dependency changes in the newer workspace cannot replace it.
if git(root,"show","HEAD:native/control-intelligence/Cargo.lock")!=git(graph,"show","HEAD:native/control-intelligence/Cargo.lock"):
 # Graph branch has an earlier root; verify the entire package/version/checksum
 # inventory rather than assuming root package dependency lists are equivalent.
 import tomllib
 def inventory(t):return sorted((x["name"],x["version"],x.get("source",""),x.get("checksum","")) for x in tomllib.loads(t)["package"])
 if inventory(git(root,"show","HEAD:native/control-intelligence/Cargo.lock"))!=inventory((graph/"native/control-intelligence/Cargo.lock").read_text()):raise ValueError("Locked dependency inventory differs")
line=[x for x in log.read_text().splitlines() if "rustc --crate-name control_intelligence " in x][-1]
command=line.split("process didn't exit successfully: `",1)[1].split("` (",1)[0]
argv=shlex.split(command);rustc=argv[0]
externs={};libraries=[]
i=1
while i<len(argv):
 if argv[i]=="--extern":name,path=argv[i+1].split("=",1);externs[name]=path;i+=2
 elif argv[i]=="-L":libraries.extend(argv[i:i+2]);i+=2
 else:i+=1
needed=["asterion_store","serde","serde_json","sha2","ed25519_dalek","tempfile","getrandom","fs2"]
assert all(pathlib.Path(externs[n]).is_file() for n in needed)
out.mkdir()
def sha(p):
 with open(p,"rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
dependency_pins={n:{"sha256":sha(externs[n]),"bytes":pathlib.Path(externs[n]).stat().st_size}for n in needed}
libraries += [z for n in needed for z in ["-L","dependency="+str(pathlib.Path(externs[n]).parent)]]
# Cargo's new artifact layout can expose an unhashed rlib filename. The
# transitive rustc locator needs a search alias, not a modified dependency.
(out/"libasterion_store-locked.rlib").symlink_to(externs["asterion_store"])
depflags=[x for n in needed for x in ["--extern",n+"="+externs[n]]]
native=root/"native/control-intelligence"
build_script=out/"native-build-identity"
subprocess.run([rustc,"--edition=2021",str(native/"build.rs"),"--extern","sha2="+externs["sha2"],*libraries,"-o",str(build_script)],check=True)
env=os.environ|{"CARGO_MANIFEST_DIR":str(native),"OUT_DIR":str(out),"CARGO_CFG_TARGET_OS":"linux"}
identity=subprocess.check_output([build_script],cwd=native,env=env,text=True)
(out/"actual-build-rs-output.txt").write_text(identity)
for line in identity.splitlines():
 if line.startswith("cargo:rustc-env="):
  k,v=line[len("cargo:rustc-env="):].split("=",1);env[k]=v
if env.get("CONTROL_BUILD_DIRTY")!="false" or env.get("CONTROL_BUILD_EXPLICIT_PIN")!="true" or env.get("CONTROL_BUILD_INPUTS_SHA256")!=env.get("ASTERION_CONTROL_NATIVE_INPUTS_SHA256"):
 raise ValueError("Official exact native build identity not established")
common=[rustc,"--edition=2021","-C","opt-level=2","-C","codegen-units=8","-C","debuginfo=0",*libraries,*depflags]
lib=out/"libcontrol_intelligence.rlib"
subprocess.run([*common,"--crate-name","control_intelligence","--crate-type","rlib","-C","metadata=actual_acoustic_host_tools",str(native/"src/lib.rs"),"-o",str(lib)],cwd=native,env=env,check=True)
artifacts={}
for name in ["control-voice-source-hmm"] if (native/"src/bin/control-voice-source-hmm.rs").is_file() else ["control-voice-prepare","control-voice-fit","control-voice-score","control-voice-calibrate"]:
 dest=out/name
 subprocess.run([*common,"--crate-name",name.replace("-","_"),"--crate-type","bin","--extern","control_intelligence="+str(lib),"-L","dependency="+str(out),str(native/"src/bin"/(name+".rs")),"-o",str(dest)],cwd=native,env=env,check=True)
 artifacts[name]={"sha256":sha(dest),"bytes":dest.stat().st_size}
if any(sha(externs[n])!=dependency_pins[n]["sha256"] for n in needed):raise ValueError("A locked reusable dependency changed during native link")
receipt={"schema":"asterion.control.exact-native-acoustic-host-compile/1","sourceRevision":git(root,"rev-parse","HEAD"),"sourceTree":git(root,"rev-parse","HEAD^{tree}"),"sharedTree":git(root,"rev-parse","HEAD:shared/asterion-files"),"nativeInputsSha256":env["CONTROL_BUILD_INPUTS_SHA256"],"explicitSourceIdentityPin":True,"officialBuildRsOutputSha256":sha(out/"actual-build-rs-output.txt"),"lockedReusableDependencies":dependency_pins,"dependencySharedTree":git(graph,"rev-parse","HEAD:shared/asterion-files"),"dependencyBuildLogSha256":sha(log),"lockedManifestSha256":sha(native/"Cargo.lock"),"artifacts":artifacts,"hostOnly":True,"externalModel":False}
(out/"build-receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
print(json.dumps(receipt,indent=2))
