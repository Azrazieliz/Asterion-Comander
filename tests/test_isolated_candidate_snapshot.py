"""Actual staged-tree and opt-in real local container acceptance."""
import os
from pathlib import Path
import subprocess
import pytest
from asterion_remote.isolated_test_runner import _snapshot,IsolatedContainerTests

def git(root,*args):
    return subprocess.run(["git","-C",str(root),*args],check=True,capture_output=True,text=True).stdout.strip()

def fixture(root):
    root.mkdir()
    git(root,"init","-q")
    (root/"tests").mkdir()
    (root/"value.py").write_text("value=2\n",encoding="utf-8")
    (root/"tests"/"test_value.py").write_text(
        "from pathlib import Path\nfrom value import value\n"
        "def test_fixture():\n"
        "    assert value == 2\n"
        "    assert not Path('/src/.git').exists()\n"
        "    assert not Path('/src/local-secret.txt').exists()\n",encoding="utf-8")
    git(root,"add",".")

def test_snapshot_contains_exact_index_not_live_or_untracked(tmp_path):
    root=tmp_path/"work";fixture(root)
    (root/"value.py").write_text("value=999\n",encoding="utf-8")
    (root/"local-secret.txt").write_text("synthetic private data",encoding="utf-8")
    destination=tmp_path/"snapshot";destination.mkdir()
    tree=_snapshot(root,destination)
    assert tree==git(root,"write-tree")
    assert (destination/"value.py").read_text()=="value=2\n"
    assert not (destination/".git").exists()
    assert not (destination/"local-secret.txt").exists()

def test_real_container_accepts_pass_and_rejects_failure(tmp_path):
    image=os.environ.get("ASTERION_TEST_CONTAINER_IMAGE")
    if not image:pytest.skip("explicit pinned local test image not configured")
    root=tmp_path/"work";fixture(root)
    (root/"local-secret.txt").write_text("synthetic private data",encoding="utf-8")
    runner=IsolatedContainerTests(image,{"fixture1":["tests/test_value.py"]})
    passed=runner(root,"fixture1")
    assert passed["exit_code"]==0,passed
    assert passed["tree_sha"]==git(root,"write-tree")
    (root/"value.py").write_text("value=3\n",encoding="utf-8");git(root,"add","value.py")
    failed=runner(root,"fixture1")
    assert failed["exit_code"]==1,failed
    assert passed["receipt_sha256"]!=failed["receipt_sha256"]


def test_snapshot_does_not_apply_checkout_archival_rewrite_or_omit_tracked_files(tmp_path):
    root=tmp_path/"work";fixture(root)
    (root/".gitattributes").write_bytes(b"hidden.py export-ignore\nversion.txt export-subst\n")
    (root/"hidden.py").write_bytes(b"necessary_for_scope = True\n")
    (root/"version.txt").write_bytes(b"$Format:%H$\n")
    git(root,"add",".")
    destination=tmp_path/"snapshot";destination.mkdir()
    assert _snapshot(root,destination)==git(root,"write-tree")
    assert (destination/"hidden.py").read_bytes()==b"necessary_for_scope = True\n"
    assert (destination/"version.txt").read_bytes()==b"$Format:%H$\n"


def test_isolated_transcript_retains_only_tail_and_rejects_excess_output(monkeypatch):
    import hashlib
    import sys
    import asterion_remote.isolated_test_runner as runner
    monkeypatch.setattr(runner,"TEST_OUTPUT_TAIL",16)
    monkeypatch.setattr(runner,"TEST_OUTPUT_LIMIT",1024)
    code,records=runner._run_bounded_gate([sys.executable,"-c",
        "import sys; sys.stdout.buffer.write(b'x'*80); sys.stderr.buffer.write(b'y'*40)"],os.environ.copy(),5)
    assert code==0
    assert records["stdout"]==(b"x"*16,80,hashlib.sha256(b"x"*80).hexdigest())
    assert records["stderr"]==(b"y"*16,40,hashlib.sha256(b"y"*40).hexdigest())
    with pytest.raises(RuntimeError,match="isolated_test_output_limit_exceeded"):
        runner._run_bounded_gate([sys.executable,"-c","print('x'*2048)"],os.environ.copy(),5)


def test_container_retirement_requires_positive_exact_local_daemon_readback(monkeypatch):
    from types import SimpleNamespace
    import asterion_remote.isolated_test_runner as runner
    name="asterion-test-"+"a"*32
    calls=[]
    observed={"returncode":0,"stdout":b""}
    def execute(argv,**_):
        calls.append(argv)
        if argv[3]=="rm":return SimpleNamespace(returncode=1,stdout=b"")
        return SimpleNamespace(**observed)
    monkeypatch.setattr(runner.subprocess,"run",execute)
    runner._retire_gate_container(name,{})
    assert calls[0][-1]==name and "name=^/"+name+"$" in calls[1]
    observed["stdout"]=name.encode()
    with pytest.raises(RuntimeError,match="retirement_not_verified"):
        runner._retire_gate_container(name,{})
    observed.update(returncode=1,stdout=b"")
    with pytest.raises(RuntimeError,match="retirement_not_verified"):
        runner._retire_gate_container(name,{})

def test_offline_gradle_gate_binds_exact_reviewed_source_candidate_and_safe_tasks(tmp_path,monkeypatch):
    import hashlib
    import asterion_remote.isolated_test_runner as runner
    root=tmp_path/"work";root.mkdir();git(root,"init","-q")
    files={"settings.gradle.kts":"include(\":app\")","app/build.gradle.kts":"plugins { id(\"com.android.application\") }",
           "app/src/main/java/app/Product.kt":"package app\nfun candidate() = true\n"}
    for path,text in files.items():
        p=root/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text,encoding="utf-8")
    git(root,"add",".")
    hashes={path:hashlib.sha256(text.encode()).hexdigest() for path,text in files.items()}
    monkeypatch.setattr(runner.shutil,"which",lambda _: "/usr/bin/docker")
    monkeypatch.setattr(runner.IsolatedGradleBuilds,"preflight",lambda _: {"PATH":"/usr/bin"})
    commands=[];retired=[]
    def execute(argv,env,timeout):
        commands.append(argv)
        mount=next(a for a in argv if a.startswith("type=bind,source="))
        snapshot=Path(mount.split("source=",1)[1].split(",target=",1)[0])
        assert (snapshot/"app/src/main/java/app/Product.kt").read_text()==files["app/src/main/java/app/Product.kt"]
        assert not (snapshot/".git").exists()
        return 0,{"stdout":(b"BUILD SUCCESSFUL",16,hashlib.sha256(b"BUILD SUCCESSFUL").hexdigest()),"stderr":(b"",0,hashlib.sha256(b"").hexdigest())}
    monkeypatch.setattr(runner,"_run_bounded_gate",execute)
    monkeypatch.setattr(runner,"_retire_gate_container",lambda name,_: retired.append(name))
    profile={"tasks":[":app:compileDebugKotlin",":app:testDebugUnitTest"],"source_sha256":{k:v for k,v in hashes.items() if not k.endswith("Product.kt")},"candidate_sha256":{"app/src/main/java/app/Product.kt":hashes["app/src/main/java/app/Product.kt"]}}
    gate=runner.IsolatedGradleBuilds("sha256:"+"a"*64,{"product-gate":profile})
    result=gate(root,"product-gate")
    assert result["tree_sha"]==git(root,"write-tree") and result["exit_code"]==0 and len(result["receipt_sha256"])==64
    assert result["verification_profile"]=="reviewed-offline-gradle-v1" and result["installation_executed"] is False
    argv=commands[0]
    assert "--network=none" in argv and "--pull=never" in argv and "--read-only" in argv and "--cap-drop=ALL" in argv
    assert "--offline" in gate._COMMAND and argv[-2:]==profile["tasks"] and len(retired)==1
    (root/"app/src/main/java/app/Product.kt").write_text("package app\nfun candidate() = false\n",encoding="utf-8")
    git(root,"add",".")
    with pytest.raises(RuntimeError,match="reviewed_candidate_source_changed"):gate(root,"product-gate")
    assert len(commands)==1
    for invalid in [":app:publish",":app:installDebug","--init-script=/src/malicious",":app:compileDebugKotlin;touch /outside"]:
        with pytest.raises(ValueError,match="unapproved_gradle_task"):
            runner.IsolatedGradleBuilds("sha256:"+"a"*64,{"product-gate":{**profile,"tasks":[invalid]}})

def test_native_product_gate_verified_plan_pins_new_sources_and_does_not_change_canonical_repo(tmp_path,monkeypatch):
    import hashlib,json
    from asterion_remote.native_product_build_gate import NativeProductDraftGate
    import asterion_remote.isolated_test_runner as runner
    root=tmp_path/"canonical";root.mkdir();git(root,"init","-q")
    files={"settings.gradle.kts":"include(\":app\")","app/build.gradle.kts":"plugins { id(\"com.android.application\") }",
           "app/src/main/java/app/Existing.kt":"package app\nfun existing() = true\n"}
    for path,text in files.items():
        p=root/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text,encoding="utf-8")
    git(root,"add",".");git(root,"-c","user.name=Fixture","-c","user.email=fixture@example.invalid","commit","-qm","reviewed baseline")
    baseline=git(root,"rev-parse","HEAD");original_tree=git(root,"write-tree")
    path="app/src/main/java/app/product/New.kt";data=b"package app.product\nfun candidate() = true\n"
    original={path:hashlib.sha256(text.encode()).hexdigest() for path,text in files.items()};candidate=hashlib.sha256(data).hexdigest()
    plan={"schema":"asterion.control.reviewed-product-build-plan/1","isolatedSnapshotDigest":"b"*64,"reviewedRepositoryId":"owner/fixture","reviewedRepositoryRevision":baseline,
          "originalSourcePins":[{"path":p,"sha256":sha} for p,sha in original.items()],
          "modules":[{"sourceSet":"app/src/main/java","buildSource":"app/build.gradle.kts","buildSourceSha256":original["app/build.gradle.kts"],"settingsSource":"settings.gradle.kts","settingsSourceSha256":original["settings.gradle.kts"]}],
          "generatedFiles":[{"path":path,"sha256":candidate}],"allComponentsMapped":True,"unplacedComponents":[],
          "requiredGate":"reviewed-offline-gradle-v1","ownerApprovalRequired":True,"buildExecutionObserved":False,"installationAuthorized":False,"publicationAuthorized":False,"externalEffectsAuthorized":False}
    digest=hashlib.sha256(json.dumps(plan,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()).hexdigest();plan["planSha256"]=digest
    profile={"tasks":[":app:compileDebugKotlin"],"source_sha256":{k:v for k,v in original.items() if not k.endswith("Existing.kt")},"candidate_sha256":{path:candidate}}
    monkeypatch.setattr(runner.shutil,"which",lambda _: "/usr/bin/docker")
    monkeypatch.setattr(runner.IsolatedGradleBuilds,"preflight",lambda _: {"PATH":"/usr/bin"})
    commands=[]
    def execute(argv,env,timeout):
        commands.append(argv);mount=next(a for a in argv if a.startswith("type=bind,source="))
        snapshot=Path(mount.split("source=",1)[1].split(",target=",1)[0])
        assert (snapshot/path).read_bytes()==data and (snapshot/"app/src/main/java/app/Existing.kt").read_text()==files["app/src/main/java/app/Existing.kt"]
        return 0,{"stdout":(b"BUILD SUCCESSFUL",16,hashlib.sha256(b"BUILD SUCCESSFUL").hexdigest()),"stderr":(b"",0,hashlib.sha256(b"").hexdigest())}
    monkeypatch.setattr(runner,"_run_bounded_gate",execute)
    monkeypatch.setattr(runner,"_retire_gate_container",lambda *_:None)
    gate=runner.IsolatedGradleBuilds("sha256:"+"a"*64,{"product-gate":profile})
    isolated=tmp_path/"isolated";isolated.mkdir();native=NativeProductDraftGate(root,isolated,gate)
    options={"plan":plan,"approved_snapshot_digest":"b"*64,"approved_plan_sha256":digest,"trusted_repository_id":"owner/fixture","baseline_commit":baseline,"generated_sources":{path:data},"task_id":"product-gate"}
    result=native.verify(**options)
    assert result["compiled_candidate_verified"] and result["original_repository_modified"] is False and result["release_authorized"] is False
    assert git(root,"rev-parse","HEAD")==baseline and git(root,"write-tree")==original_tree and not (root/path).exists()
    assert len(commands)==1
    with pytest.raises(ValueError,match="exact_plan_approval_changed"):
        native.verify(**{**options,"plan":{**plan,"modules":[]}})
    with pytest.raises(ValueError,match="source_bytes_changed"):
        native.verify(**{**options,"generated_sources":{path:b"changed"}})
    assert len(commands)==1
