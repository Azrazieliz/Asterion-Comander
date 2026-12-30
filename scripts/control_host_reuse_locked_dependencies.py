"""Recompile the exact snapshotted Control host source using completed locked
Cargo dependency artifacts, official build.rs source identity, bounded CPU
affinity and no incremental cache. Host-only; no JNI/deployment claim."""
import pathlib,subprocess,shlex,os,json,hashlib,sys,tomllib,argparse
args=argparse.ArgumentParser(description=__doc__)
args.add_argument("source_root",type=pathlib.Path);args.add_argument("locked_main_log",type=pathlib.Path);args.add_argument("output",type=pathlib.Path)
args.add_argument("--prior-lock",type=pathlib.Path)
args.add_argument("--owned-package-log",type=pathlib.Path)
args.add_argument("--prior-build-receipt",type=pathlib.Path)
args.add_argument("--perception-build-receipt",type=pathlib.Path)
args.add_argument("--perception-cargo-metadata",type=pathlib.Path)
options=args.parse_args()
root=options.source_root.resolve();native=root/"native/control-intelligence";log=options.locked_main_log.resolve();out=options.output.resolve()
supplemental=bool(options.prior_lock or options.owned_package_log or options.prior_build_receipt)
if supplemental and not (options.prior_lock and options.owned_package_log and options.prior_build_receipt):
 raise ValueError("A split locked graph requires the complete prior lock, actual new owned package Cargo log, and previous exact build receipt")
owned_log=options.owned_package_log.resolve() if supplemental else None
if bool(options.perception_build_receipt)!=bool(options.perception_cargo_metadata) or options.perception_build_receipt and not supplemental:raise ValueError("An exact perception package receipt and locked metadata are both required with split graph reuse")
out.mkdir(exist_ok=False)
def exact_rustc_command(crate,recorded_log=None):
 marker="rustc --crate-name "+crate+" "
 recorded_log=recorded_log or log
 for line in reversed(recorded_log.read_text().splitlines()):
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
  # Prior owned language source is replaced by the exact fresh separately
  # compiled package; its historical binary is not a reusable dependency.
  if not p.is_file() and not (supplemental and n=="control_language_structure"):raise ValueError("Completed locked dependency artifact absent: "+str(p))
  extern[n]=str(p);i+=2
 elif argv[i]=="-L":libs+=argv[i:i+2];i+=2
 elif argv[i]=="--cfg":cfgs+=argv[i:i+2];i+=2
 else:i+=1
def sha(p):
 with open(p,"rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
# Require a strict exact lock delta, not a package version approximation.
lock_path=native/"Cargo.lock"
lock=tomllib.loads(lock_path.read_text())
manifest=tomllib.loads((native/"Cargo.toml").read_text())
split_proof=None
owned_source_pins={}
def recorded_package(crate):
 command=exact_rustc_command(crate,owned_log)
 if pathlib.Path(command[0]).resolve()!=pathlib.Path(rustc).resolve():
  raise ValueError("Owned package uses a different toolchain: "+crate)
 out_dir=pathlib.Path(command[command.index("--out-dir")+1])
 extras=[command[i+1].split("=",1)[1] for i,x in enumerate(command[:-1]) if x=="-C" and command[i+1].startswith("extra-filename=")]
 if len(extras)!=1:raise ValueError("Exact owned package artifact filename absent: "+crate)
 artifact=out_dir/("lib"+crate+extras[0]+".rlib")
 if not artifact.is_file():raise ValueError("Completed actual owned Cargo package artifact absent: "+str(artifact))
 package=root/"native"/crate.replace("_","-")
 source=[pathlib.Path(x) for x in command if x.endswith("/src/lib.rs") or x=="src/lib.rs"]
 if len(source)!=1 or not source[0].is_absolute() or source[0].resolve()!=(package/"src/lib.rs").resolve():
  raise ValueError("Actual owned package command does not bind this exact checkout: "+crate)
 actual={}
 for i,x in enumerate(command[:-1]):
  if x=="--extern":
   n,p=command[i+1].split("=",1);p=pathlib.Path(p);p=p.with_suffix(".rlib") if p.suffix==".rmeta" else p
   if not p.is_file():raise ValueError("Owned package locked dependency absent: "+str(p))
   actual[n]=p.resolve()
 for name,p in actual.items():
  if name in extern:
   if p!=pathlib.Path(extern[name]).resolve():raise ValueError("Owned package dependency artifact differs from locked main graph: "+name)
  elif "dependency="+str(p.parent) not in libs:
   raise ValueError("Owned package non-direct dependency artifact outside original locked graph: "+name)
 source_paths=[package/"Cargo.toml"]+sorted((package/"src").rglob("*"))
 if (package/"Cargo.lock").is_file():source_paths.append(package/"Cargo.lock")
 if (package/"assets").is_dir():source_paths+=sorted((package/"assets").rglob("*"))
 source_pins={str(p.relative_to(root)):sha(p) for p in source_paths if p.is_file() and not p.is_symlink()}
 owned_source_pins.update(source_pins)
 return artifact,{"exactSourceSha256":source_pins,"actualLockedRustcCommandSha256":hashlib.sha256(json.dumps(command,separators=(",",":")).encode()).hexdigest(),"actualCargoBuildLogSha256":sha(owned_log)}
if supplemental:
 prior=tomllib.loads(options.prior_lock.read_text())
 def package_key(p):return (p["name"],p["version"],p.get("source",""))
 old_rows={package_key(p):p for p in prior["package"]}
 new_rows={package_key(p):p for p in lock["package"]}
 additions=set(new_rows)-set(old_rows);removals=set(old_rows)-set(new_rows)
 expected_additions={("control-source-compiler","0.1.0","")}
 if options.perception_build_receipt:expected_additions.add(("control-perception-core","0.1.0",""))
 split_python_syntax = "control-python-syntax" in manifest.get("dependencies",{})
 if split_python_syntax:expected_additions.add(("control-python-syntax","0.1.0",""))
 if removals or additions!=expected_additions:
  raise ValueError("Unexpected package inventory change in split locked graph")
 for key,old in old_rows.items():
  current=new_rows[key].copy()
  if key[0]=="control-intelligence":
   deps=current["dependencies"].copy()
   if deps.count("control-source-compiler")!=1:raise ValueError("Expected owned compiler dependency missing from root lock")
   deps.remove("control-source-compiler")
   if options.perception_build_receipt:
    if deps.count("control-perception-core")!=1:raise ValueError("Exact owned perception dependency absent from root lock")
    deps.remove("control-perception-core")
   if split_python_syntax:
    if deps.count("control-python-syntax")!=1 or "rustpython-parser" in deps:raise ValueError("Exact root Python projection dependency restructuring differs")
    deps.remove("control-python-syntax");deps.append("rustpython-parser");deps.sort()
   current["dependencies"]=deps
  if old!=current:raise ValueError("A previous exact locked package changed: "+str(key))
 receipt=json.loads(options.prior_build_receipt.read_text())
 if receipt.get("lockedCargoCommandLogSha256")!=sha(log):raise ValueError("Previous exact host build receipt does not bind the recorded prior Cargo graph")
 previous_source=options.prior_build_receipt.parent/"actual-build-rs-output.txt"
 old_shared=next((x.split("=",2)[2] for x in previous_source.read_text().splitlines() if x.startswith("cargo:rustc-env=CONTROL_BUILD_SHARED_TREE=")),None)
 new_shared=subprocess.check_output(["git","rev-parse","HEAD:shared/asterion-files"],cwd=root,text=True).strip()
 if not old_shared or old_shared!=new_shared or subprocess.check_output(["git","status","--porcelain","--untracked-files=normal","--","shared/asterion-files"],cwd=root,text=True).strip():
  raise ValueError("Previous immutable shared source tree does not match the current exact checkout")
 for name,p in extern.items():
  if name=="control_language_structure":continue
  expected=receipt.get("lockedDependencies",{}).get(name,{})
  if expected.get("sha256")!=sha(p) or expected.get("bytes")!=pathlib.Path(p).stat().st_size:
   raise ValueError("Previous exact locked reusable artifact changed: "+name)
 if "Finished `dev` profile" not in owned_log.read_text() or "error: could not compile" in owned_log.read_text():
  raise ValueError("Separate actual owned package Cargo build did not complete successfully")
 metadata={}
 for crate in (("control_language_structure","control_source_compiler","control_python_syntax") if split_python_syntax else ("control_language_structure","control_source_compiler")):
  artifact,detail=recorded_package(crate);extern[crate]=str(artifact);metadata[crate]=detail
 if options.perception_build_receipt:
  path=options.perception_build_receipt.resolve();pr=json.loads(path.read_text());cm=options.perception_cargo_metadata.resolve()
  if pr.get("schema")!="asterion.control.owned-perception-compilation-boundary/1" or not pr.get("actualCompiledOriginalOwnedSource") or pr.get("actualPriorLockedDependencyCommandLogSha256")!=sha(log) or pr.get("actualLockedCargoMetadataSha256")!=sha(cm):
   raise ValueError("Separate perception package must bind actual prior dependency graph and locked Cargo metadata")
  artifact=path.parent/"libcontrol_perception_core.rlib"
  if not artifact.is_file() or sha(artifact)!=pr["nativeLibrarySha256"] or artifact.stat().st_size!=pr["nativeLibraryBytes"]:raise ValueError("Exact actual owned perception RLIB differs")
  package=root/"native/control-perception-core";pmanifest=tomllib.loads((package/"Cargo.toml").read_text())
  current_package=new_rows[("control-perception-core","0.1.0","")]
  entries=[v for v in json.loads(cm.read_text())["packages"] if v["name"]=="control-perception-core"]
  expected_deps={"asterion-store","serde","serde_json","sha2"}
  if len(entries)!=1 or set(v["name"] for v in entries[0]["dependencies"])!=expected_deps or set(pmanifest["dependencies"])!=expected_deps or set(current_package["dependencies"])!=expected_deps:
   raise ValueError("Exact perception package lock or dependency set changed")
  base=native/"src/cognition";files=list((package/"src").rglob("*.rs"))+[package/"Cargo.toml",lock_path]+list(base.glob("vision*.rs"))+[base/"factor_graph.rs"]+list((native/"assets/visual").rglob("*"))
  actual_source={str(p.relative_to(root)):sha(p) for p in files if p.is_file()}
  if actual_source!=pr["sourceSha256"]:raise ValueError("Separate exact perception package source/asset/lock bytes differ from this snapshot")
  for name in ("asterion_store","serde","serde_json","sha2"):
   old=pr["exactLockedDependencies"].get(name,{});p=pathlib.Path(extern[name])
   if old.get("sha256")!=sha(p) or old.get("bytes")!=p.stat().st_size:raise ValueError("Perception locked dependency differs: "+name)
  owned_source_pins.update(actual_source)
  extern["control_perception_core"]=str(artifact)
  metadata["control_perception_core"]={"exactSourceSha256":actual_source,"actualSeparateNativePackageReceiptSha256":sha(path),"actualLockedCargoMetadataSha256":sha(cm)}
 if split_python_syntax:
  syntax_root=root/"native/control-python-syntax"; syntax_manifest=tomllib.loads((syntax_root/"Cargo.toml").read_text())
  declaration=manifest["dependencies"]["control-python-syntax"]
  if declaration!={"path":"../control-python-syntax","optional":True} or (native/declaration["path"]).resolve()!=syntax_root.resolve() or "dep:control-python-syntax" not in manifest["features"]["full-runtime"]:raise ValueError("Owned Python syntax crate not bound to exact full-runtime graph")
  sdeps=syntax_manifest["dependencies"];wanted={"rustpython-parser","serde_json","unicode-normalization"}
  if set(sdeps)!=wanted or set(new_rows[("control-python-syntax","0.1.0","")]["dependencies"])!=wanted or sdeps["rustpython-parser"]!={"version":"=0.4.0","default-features":False,"features":["num-bigint","location"]} or "rustpython-parser" in manifest["dependencies"]:raise ValueError("Owned Python syntax compiler dependency contract differs")
  if "rustpython_parser" not in extern:raise ValueError("Prior native Python grammar bytes not bound")
  metadata["control_python_syntax"]["exactPriorParserArtifactSha256"]=sha(extern["rustpython_parser"])
  # Preserve the exact parser's dependency path for the separately compiled
  # syntax crate; remove only the main crate's direct RustPython extern.
  libs += ["-L","dependency="+str(pathlib.Path(extern["rustpython_parser"]).parent)]
  del extern["rustpython_parser"]
 split_proof={"exactPriorCargoLockSha256":sha(options.prior_lock),"previousHostBuildReceiptSha256":sha(options.prior_build_receipt),"separateActualOwnedPackageCargoLogSha256":sha(owned_log),"unchangedPreviousLockedPackageRows":len(old_rows),"newOwnedPackages":sorted(x[0]+"@"+x[1] for x in additions),"sharedSourceTree":new_shared,"actualOwnedPackages":metadata}
pins={n:{"sha256":sha(p),"bytes":pathlib.Path(p).stat().st_size}for n,p in extern.items()}
if split_proof:
 for name,detail in split_proof["actualOwnedPackages"].items():pins[name].update(detail)
# Full-runtime must always bind the new owned compiler. If it came from a
# normal fresh main Cargo build rather than separate exact lock-delta reuse,
# bind the actual package command and source in the same recorded build.
compiler_dependency=manifest.get("dependencies",{}).get("control-source-compiler")
full_runtime=any(cfg=='feature="full-runtime"' for cfg in cfgs)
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
 if not split_proof:
  owned_log=log
  artifact,detail=recorded_package("control_source_compiler")
  if artifact.resolve()!=pathlib.Path(extern["control_source_compiler"]).resolve():
   raise ValueError("Actual main compiler dependency differs from the owned package artifact")
  pins["control_source_compiler"].update(detail)
if full_runtime and "control-python-syntax" in manifest.get("dependencies",{}):
 if "control_python_syntax" not in extern or "rustpython_parser" in extern:raise ValueError("Full runtime must use only the separately compiled exact Python syntax crate")
if full_runtime and manifest.get("dependencies",{}).get("control-perception-core") is not None and "control_perception_core" not in extern:
 raise ValueError("Exact separate owned perception dependency is required")
if full_runtime and manifest.get("dependencies",{}).get("control-engineering-core") is not None and "control_engineering_core" not in extern:
 raise ValueError("Exact separately compiled owned engineering dependency is required; build the current locked native package graph before reuse")
if full_runtime and manifest.get("dependencies",{}).get("control-cognitive-execution-core") is not None:
 if "control_cognitive_execution_core" not in extern or split_proof:raise ValueError("Exact separately compiled owned cognitive execution dependency is required; build the current locked native package graph before reuse")
 owned_log=log
 artifact,detail=recorded_package("control_cognitive_execution_core")
 if artifact.resolve()!=pathlib.Path(extern["control_cognitive_execution_core"]).resolve():
  raise ValueError("Actual root compiler cognitive execution dependency differs from the owned package artifact")
 # The borrowed canonical language, inference, planning and artifact modules
 # remain inside the root source tree. Pin the complete source inputs rather
 # than admitting a separately built crate based only on its local manifest.
 execution_root=root/"native/control-cognitive-execution-core"
 execution_inputs=[execution_root/"Cargo.toml",lock_path]+list((execution_root/"src").rglob("*.rs"))+list((native/"src").rglob("*.rs"))
 execution_pins={str(p.relative_to(root)):sha(p) for p in execution_inputs if p.is_file() and not p.is_symlink()}
 owned_source_pins.update(execution_pins);detail["exactSourceSha256"].update(execution_pins);pins["control_cognitive_execution_core"].update(detail)
if full_runtime and manifest.get("dependencies",{}).get("control-semantic-core") is not None and "control_semantic_core" not in extern:
 raise ValueError("Exact separately compiled owned semantic proof dependency is required; build the current locked native package graph before reuse")
if full_runtime and manifest.get("dependencies",{}).get("control-voice-core") is not None:
 if "control_voice_core" not in extern or split_proof:raise ValueError("Exact separately compiled owned voice dependency is required; build the current locked native package graph before reuse")
 owned_log=log
 artifact,detail=recorded_package("control_voice_core")
 if artifact.resolve()!=pathlib.Path(extern["control_voice_core"]).resolve():
  raise ValueError("Actual root compiler voice dependency differs from the owned package artifact")
 voice_root=root/"native/control-voice-core"
 voice_inputs=[voice_root/"build.rs",native/"build.rs",lock_path]+list((native/"src/voice").rglob("*.rs"))+list((native/"assets/pronunciation-en").rglob("*"))
 voice_pins={str(p.relative_to(root)):sha(p) for p in voice_inputs if p.is_file() and not p.is_symlink()}
 owned_source_pins.update(voice_pins)
 detail["exactSourceSha256"].update(voice_pins)
 pins["control_voice_core"].update(detail)
libs += [z for p in extern.values()for z in ["-L","dependency="+str(pathlib.Path(p).parent)]]
for n,p in extern.items():
 if pathlib.Path(p).name==f"lib{n}.rlib":(out/f"lib{n}-locked.rlib").symlink_to(p)
libs += ["-L","dependency="+str(out)]
dep=[v for n,p in extern.items()for v in ["--extern",n+"="+p]]
# Restrict LLVM's view of CPUs to avoid peak compiler concurrency. No code
# semantics or source identity changes arise from the host build profile.
from control_compiler_resource_profile import profile as compiler_profile, available_cpus, owned_partition_profiles
available=available_cpus();resource_profile=owned_partition_profiles(root)["control-intelligence"] if (root/"native/control-engineering-core/Cargo.toml").is_file() else compiler_profile(root,cpus=available)
cpu_count=int(os.environ.get("CONTROL_HOST_CPU_COUNT",resource_profile["compilerWorkers"]));codegen_units=int(os.environ.get("CONTROL_HOST_CODEGEN_UNITS",resource_profile["codegenUnits"]))
if not 1<=cpu_count<=len(available) or codegen_units<1:raise ValueError("Native compiler profile exceeds available CPUs or has no code generation units")
cpus=set(available[:cpu_count])
def bind():os.sched_setaffinity(0,cpus)
identity_tool=out/"native-build-identity"
subprocess.run([rustc,"--edition=2021",str(native/"build.rs"),"--extern","sha2="+extern["sha2"],*libs,"-o",str(identity_tool)],cwd=native,check=True,preexec_fn=bind)
env={k:v for k,v in os.environ.items()if not k.startswith("ASTERION_CONTROL_SOURCE_") and k!="ASTERION_CONTROL_NATIVE_INPUTS_SHA256"}
env.update(CARGO_MANIFEST_DIR=str(native),OUT_DIR=str(out),CARGO_CFG_TARGET_OS="linux",CARGO_PKG_NAME="control-intelligence",CARGO_PKG_VERSION="0.1.0")
identity=subprocess.check_output([identity_tool],cwd=native,env=env,text=True,preexec_fn=bind);(out/"actual-build-rs-output.txt").write_text(identity)
for line in identity.splitlines():
 if line.startswith("cargo:rustc-env="):
  k,v=line[len("cargo:rustc-env="):].split("=",1);env[k]=v
print(json.dumps({"state":"host_source_pinned","nativeInputsSha256":env["CONTROL_BUILD_INPUTS_SHA256"],"sourceDirtyAtBuild":env["CONTROL_BUILD_DIRTY"],"explicitSourceIdentityPin":env["CONTROL_BUILD_EXPLICIT_PIN"],"cpus":sorted(cpus),"incremental":False,"codegenUnits":codegen_units,"actualResourceSchedulingProfile":resource_profile}),flush=True)
common=[rustc,"--edition=2021","-C","opt-level=0","-C","debuginfo=0","-C","strip=debuginfo","-C","codegen-units="+str(codegen_units),*cfgs,*libs,*dep]
lib=out/"libcontrol_intelligence.rlib"
subprocess.run([*common,"--crate-name","control_intelligence","--crate-type","rlib","-C","metadata=control_host20_nonincremental",str(native/"src/lib.rs"),"-o",str(lib)],cwd=native,env=env,check=True,preexec_fn=bind)
print(json.dumps({"state":"native_library_compiled","bytes":lib.stat().st_size,"sha256":sha(lib)}),flush=True)
kernel=out/"control-kernel"
subprocess.run([*common,"--crate-name","control_kernel","--crate-type","bin","--extern","control_intelligence="+str(lib),str(native/"src/bin/control-kernel.rs"),"-o",str(kernel)],cwd=native,env=env,check=True,preexec_fn=bind)
if any(sha(p)!=pins[n]["sha256"] for n,p in extern.items()):raise ValueError("A locked dependency changed during host construction")
if owned_source_pins and any(sha(root/p)!=expected for p,expected in owned_source_pins.items()):raise ValueError("Owned dependent source input changed during host construction")
receipt={"schema":"asterion.control.exact-host-resource-bounded-build/1","hostOnly":True,"nativeInputsSha256":env["CONTROL_BUILD_INPUTS_SHA256"],"sourceDirtyAtBuild":env["CONTROL_BUILD_DIRTY"],"sourceIdentityPin":env["CONTROL_BUILD_EXPLICIT_PIN"],"lockedCargoCommandLogSha256":sha(log),"exactControlCargoLockSha256":sha(lock_path),"exactLockedGraphSplitProof":split_proof,"lockedDependencies":pins,"nativeLibrarySha256":sha(lib),"nativeKernelSha256":sha(kernel),"nativeKernelBytes":kernel.stat().st_size,"incremental":False,"codegenUnits":codegen_units,"cpuAffinityCount":len(cpus),"physicalAndroidExecuted":False,"externalModel":False}
(out/"build-receipt.json").write_text(json.dumps(receipt,indent=2)+"\n");print(json.dumps(receipt),flush=True)
