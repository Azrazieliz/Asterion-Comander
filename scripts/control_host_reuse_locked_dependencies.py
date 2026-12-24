"""Recompile the exact snapshotted Control host source using completed locked
Cargo dependency artifacts, official build.rs source identity, bounded CPU
affinity and no incremental cache. Host-only; no JNI/deployment claim."""
import pathlib,subprocess,shlex,os,json,hashlib,sys,tomllib
root=pathlib.Path(sys.argv[1]).resolve();native=root/"native/control-intelligence";log=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(exist_ok=False)
def exact_rustc_command(crate):
 marker="rustc --crate-name "+crate+" "
 for line in reversed(log.read_text().splitlines()):
  if marker not in line:continue
  if "process didn't exit successfully: `" in line:
   command=line.split("process didn't exit successfully: `",1)[1].split("` (",1)[0]
  elif "Running `" in line:
   command=line.split("Running `",1)[1].rsplit("`",1)[0]
  else:continue
  argv=shlex.split(command)
  for i in range(len(argv)-2):
   if pathlib.Path(argv[i]).name in ("rustc","rustc.exe") and argv[i+1:i+3]==["--crate-name",crate]:
    return argv[i:]
 raise ValueError("No exact recorded locked Cargo rustc invocation for "+crate)
argv=exact_rustc_command("control_intelligence")
rustc=argv[0];extern={};libs=[];cfgs=[];i=1
while i<len(argv):
 if argv[i]=="--extern":
  n,p=argv[i+1].split("=",1);p=pathlib.Path(p);p=p.with_suffix(".rlib") if p.suffix==".rmeta" else p
  if not p.is_file():raise ValueError("Completed locked dependency artifact absent: "+str(p))
  extern[n]=str(p);i+=2
 elif argv[i]=="-L":libs+=argv[i:i+2];i+=2
 elif argv[i]=="--cfg":cfgs+=argv[i:i+2];i+=2
 else:i+=1
def sha(p):
 with open(p,"rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
pins={n:{"sha256":sha(p),"bytes":pathlib.Path(p).stat().st_size}for n,p in extern.items()}
# A newly decomposed owned package cannot be satisfied by the old locked
# artifact list. Demand an exact fresh command and actual completed artifact
# when its Cargo feature is active. Bind source bytes as well as binary bytes.
lock_path=native/"Cargo.lock"
lock=tomllib.loads(lock_path.read_text())
manifest=tomllib.loads((native/"Cargo.toml").read_text())
compiler_dependency=manifest.get("dependencies",{}).get("control-source-compiler")
full_runtime=any(cfg=='feature="full-runtime"' for cfg in cfgs)
compiler_pins=None
if compiler_dependency is not None and full_runtime:
 if "control_source_compiler" not in extern:
  raise ValueError("Fresh exact locked Cargo control_source_compiler artifact required for full-runtime")
 compiler=(native/compiler_dependency["path"]).resolve()
 if compiler != (root/"native/control-source-compiler").resolve():
  raise ValueError("Unexpected owned source compiler package location")
 package=next((x for x in lock["package"] if x["name"]=="control-source-compiler"),None)
 parent=next((x for x in lock["package"] if x["name"]=="control-intelligence"),None)
 owned_manifest=tomllib.loads((compiler/"Cargo.toml").read_text())
 if (not package or package.get("source") or package.get("checksum") or parent is None
     or "control-source-compiler" not in parent.get("dependencies",[])
     or package["version"]!=owned_manifest["package"]["version"]
     or set(package.get("dependencies",[]))!=set(owned_manifest["dependencies"])):
  raise ValueError("Exact owned source compiler lock dependency declaration mismatch")
 compiler_argv=exact_rustc_command("control_source_compiler")
 if pathlib.Path(compiler_argv[0]).resolve()!=pathlib.Path(rustc).resolve():
  raise ValueError("Owned source compiler was not built by the exact locked toolchain")
 compiler_sources=[pathlib.Path(x) for x in compiler_argv if x.endswith("/src/lib.rs") or x=="src/lib.rs"]
 if len(compiler_sources)!=1:
  raise ValueError("Recorded source compiler root source file is ambiguous")
 compiler_source=compiler_sources[0]
 if compiler_source.is_absolute() and compiler_source.resolve()!=(compiler/"src/lib.rs").resolve():
  raise ValueError("Recorded compiler build used a different checkout")
 # Cargo invokes package rustc with relative src/lib.rs sometimes. Bind that
 # only when the verbose command recorded the full owned manifest directory.
 if not compiler_source.is_absolute():
  if compiler_source.parts==("src","lib.rs"):
   if str(compiler) not in log.read_text():
    raise ValueError("Relative compiler input has no exact checkout provenance in recorded Cargo build")
  elif (native/compiler_source).resolve()!=(compiler/"src/lib.rs").resolve():
   raise ValueError("Relative source compiler input does not match exact checkout")
 def compiler_extern(name):
  for i,x in enumerate(compiler_argv[:-1]):
   if x=="--extern":
    key,path=compiler_argv[i+1].split("=",1)
    if key==name:
     path=pathlib.Path(path)
     if path.suffix==".rmeta":path=path.with_suffix(".rlib")
     return path.resolve()
  raise ValueError("Owned compiler locked dependency absent: "+name)
 for name in ("serde_json","sha2"):
  if compiler_extern(name)!=pathlib.Path(extern[name]).resolve():
   raise ValueError("Owned compiler dependency artifact differs from locked Control graph: "+name)
 files=[compiler/"Cargo.toml"]+sorted((compiler/"src").rglob("*"))
 compiler_pins={str(p.relative_to(root)):sha(p) for p in files if p.is_file() and not p.is_symlink()}
 pins["control_source_compiler"]["exactSourceSha256"]=compiler_pins
 pins["control_source_compiler"]["actualLockedRustcCommandSha256"]=hashlib.sha256(json.dumps(compiler_argv,separators=(",",":")).encode()).hexdigest()

libs += [z for p in extern.values()for z in ["-L","dependency="+str(pathlib.Path(p).parent)]]
for n,p in extern.items():
 if pathlib.Path(p).name==f"lib{n}.rlib":(out/f"lib{n}-locked.rlib").symlink_to(p)
libs += ["-L","dependency="+str(out)]
dep=[v for n,p in extern.items()for v in ["--extern",n+"="+p]]
# Restrict LLVM's view of CPUs to avoid peak compiler concurrency. No code
# semantics or source identity changes arise from the host build profile.
available=sorted(os.sched_getaffinity(0));cpus=set(available[:2])
def bind():os.sched_setaffinity(0,cpus)
identity_tool=out/"native-build-identity"
subprocess.run([rustc,"--edition=2021",str(native/"build.rs"),"--extern","sha2="+extern["sha2"],*libs,"-o",str(identity_tool)],cwd=native,check=True,preexec_fn=bind)
env={k:v for k,v in os.environ.items()if not k.startswith("ASTERION_CONTROL_SOURCE_") and k!="ASTERION_CONTROL_NATIVE_INPUTS_SHA256"}
env.update(CARGO_MANIFEST_DIR=str(native),OUT_DIR=str(out),CARGO_CFG_TARGET_OS="linux",CARGO_PKG_NAME="control-intelligence",CARGO_PKG_VERSION="0.1.0")
identity=subprocess.check_output([identity_tool],cwd=native,env=env,text=True,preexec_fn=bind);(out/"actual-build-rs-output.txt").write_text(identity)
for line in identity.splitlines():
 if line.startswith("cargo:rustc-env="):
  k,v=line[len("cargo:rustc-env="):].split("=",1);env[k]=v
print(json.dumps({"state":"host_source_pinned","nativeInputsSha256":env["CONTROL_BUILD_INPUTS_SHA256"],"sourceDirtyAtBuild":env["CONTROL_BUILD_DIRTY"],"explicitSourceIdentityPin":env["CONTROL_BUILD_EXPLICIT_PIN"],"cpus":sorted(cpus),"incremental":False,"codegenUnits":8}),flush=True)
common=[rustc,"--edition=2021","-C","opt-level=0","-C","debuginfo=0","-C","strip=debuginfo","-C","codegen-units=8",*cfgs,*libs,*dep]
lib=out/"libcontrol_intelligence.rlib"
subprocess.run([*common,"--crate-name","control_intelligence","--crate-type","rlib","-C","metadata=control_host20_nonincremental",str(native/"src/lib.rs"),"-o",str(lib)],cwd=native,env=env,check=True,preexec_fn=bind)
print(json.dumps({"state":"native_library_compiled","bytes":lib.stat().st_size,"sha256":sha(lib)}),flush=True)
kernel=out/"control-kernel"
subprocess.run([*common,"--crate-name","control_kernel","--crate-type","bin","--extern","control_intelligence="+str(lib),str(native/"src/bin/control-kernel.rs"),"-o",str(kernel)],cwd=native,env=env,check=True,preexec_fn=bind)
if any(sha(p)!=pins[n]["sha256"] for n,p in extern.items()):raise ValueError("A locked dependency changed during host construction")
if compiler_pins and any(sha(root/p)!=expected for p,expected in compiler_pins.items()):raise ValueError("Owned source compiler input changed during host construction")
receipt={"schema":"asterion.control.exact-host-resource-bounded-build/1","hostOnly":True,"nativeInputsSha256":env["CONTROL_BUILD_INPUTS_SHA256"],"sourceDirtyAtBuild":env["CONTROL_BUILD_DIRTY"],"sourceIdentityPin":env["CONTROL_BUILD_EXPLICIT_PIN"],"lockedCargoCommandLogSha256":sha(log),"exactControlCargoLockSha256":sha(lock_path),"lockedDependencies":pins,"nativeLibrarySha256":sha(lib),"nativeKernelSha256":sha(kernel),"nativeKernelBytes":kernel.stat().st_size,"incremental":False,"codegenUnits":8,"cpuAffinityCount":len(cpus),"physicalAndroidExecuted":False,"externalModel":False}
(out/"build-receipt.json").write_text(json.dumps(receipt,indent=2)+"\n");print(json.dumps(receipt),flush=True)
