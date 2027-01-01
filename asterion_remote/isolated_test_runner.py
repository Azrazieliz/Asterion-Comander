"""Local, no-network container test gate for Control's independent candidates.

Requires a PRE-EXISTING pinned image with Python and tests installed. The
candidate model never supplies Docker arguments, commands, paths or image name.
No container installed means hard BLOCKED, never a simulated test receipt.
"""
from __future__ import annotations

import hashlib
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import json
import tempfile
import subprocess
import threading
import uuid


SNAPSHOT_MAX_BYTES=512*1024*1024
SNAPSHOT_MAX_FILES=40_000

_GIT_ROUTING_ENV={"GIT_DIR","GIT_WORK_TREE","GIT_COMMON_DIR","GIT_INDEX_FILE","GIT_NAMESPACE",
                  "GIT_OBJECT_DIRECTORY","GIT_ALTERNATE_OBJECT_DIRECTORIES","GIT_QUARANTINE_PATH",
                  "GIT_CONFIG","GIT_CONFIG_PARAMETERS","GIT_CONFIG_COUNT","GIT_REPLACE_REF_BASE",
                  "GIT_TEMPLATE_DIR","GIT_CEILING_DIRECTORIES"}

def _isolated_git_env():
    # git -C changes the working directory, not inherited repository, object
    # or index overrides. Never let a service/parent checkout redirect a
    # candidate's plumbing to a live index or object store.
    return {**{k:v for k,v in os.environ.items() if k.upper() not in _GIT_ROUTING_ENV and
               not k.upper().startswith(("GIT_CONFIG_KEY_","GIT_CONFIG_VALUE_"))},
            "GIT_TERMINAL_PROMPT":"0","GIT_NO_REPLACE_OBJECTS":"1","GIT_NO_LAZY_FETCH":"1"}



def _snapshot_entries(git,tree,destination):
    # Archive filters (export-ignore/export-subst) must not act on the
    # staged tree that the receipt claims was independently tested.
    listing=git("ls-tree","-r","-l","-z",tree)
    total=0;entries=[];case_paths=set();prefix_spelling={}
    for entry in listing.split(b"\0"):
        if not entry:continue
        metadata,raw_path=entry.split(b"\t",1)
        mode,kind,digest,extent=metadata.decode("ascii").split()
        path=raw_path.decode("utf-8")
        parts=PurePosixPath(path)
        case_key=parts.as_posix().casefold()
        if (kind!="blob" or mode not in ("100644","100755") or len(digest)!=len(tree) or
            not re.fullmatch(r"[a-f0-9]+",digest) or parts.is_absolute() or parts.as_posix()!=path or
            case_key in case_paths or not parts.parts or any(
                piece in (".","..") or piece.casefold()==".git" or
                ":" in piece or "\\" in piece or piece.endswith((" ",".")) or
                any(ord(c)<32 or ord(c)==127 for c in piece) or
                re.fullmatch(r"(?i)(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?",piece)
                for piece in parts.parts)):
            raise RuntimeError("unsafe_candidate_snapshot_entry")
        for end in range(1,len(parts.parts)):
            prefix="/".join(parts.parts[:end]);folded=prefix.casefold()
            if prefix_spelling.setdefault(folded,prefix)!=prefix:
                raise RuntimeError("candidate_snapshot_directory_spelling_conflict")
        target=destination.joinpath(*parts.parts)
        if not target.resolve().is_relative_to(destination):
            raise RuntimeError("unsafe_candidate_snapshot_entry")
        size=int(extent);total+=size
        if size<0 or total>SNAPSHOT_MAX_BYTES or len(entries)>=SNAPSHOT_MAX_FILES:
            raise RuntimeError("candidate_snapshot_size_exceeded")
        case_paths.add(case_key)
        entries.append((target,digest,size,mode))
    return entries


def _snapshot(worktree: Path, destination: Path) -> str:
    """Materialize exact admitted index bytes, without archive rewrite or Git metadata."""
    git_env=_isolated_git_env()
    def git(*args):
        return subprocess.run(["git","-C",str(worktree),*args],check=True,
                              capture_output=True,timeout=60,env=git_env).stdout
    tree=git("write-tree").decode("ascii").strip()
    if not re.fullmatch(r"[a-f0-9]{40}|[a-f0-9]{64}",tree):
        raise RuntimeError("invalid_candidate_tree")
    entries=_snapshot_entries(git,tree,destination)
    algorithm="sha1" if len(tree)==40 else "sha256"
    with subprocess.Popen(["git","-C",str(worktree),"cat-file","--batch"],
                          stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,
                          env=git_env) as reader:
        def stop():
            try:reader.kill()
            except OSError:pass
        cutoff=threading.Timer(90,stop);cutoff.daemon=True;cutoff.start()
        try:
            for target,digest,size,mode in entries:
                command=digest.encode("ascii")
                reader.stdin.write(command+b"\n");reader.stdin.flush()
                expected=command+b" blob "+str(size).encode("ascii")+b"\n"
                if reader.stdout.readline(128)!=expected:raise RuntimeError("candidate_snapshot_source_mismatch")
                verifier=hashlib.new(algorithm,b"blob "+str(size).encode("ascii")+b"\0",usedforsecurity=False)
                target.parent.mkdir(parents=True,exist_ok=True)
                with target.open("xb") as output:
                    remaining=size
                    while remaining:
                        data=reader.stdout.read(min(65536,remaining))
                        if not data:raise RuntimeError("candidate_snapshot_content_incomplete")
                        output.write(data);verifier.update(data);remaining-=len(data)
                if reader.stdout.read(1)!=b"\n" or verifier.hexdigest()!=digest:
                    raise RuntimeError("candidate_snapshot_source_mismatch")
                target.chmod(0o755 if mode=="100755" else 0o644)
            reader.stdin.close()
            if reader.wait(timeout=5):raise RuntimeError("candidate_snapshot_reader_failed")
        except BaseException:
            stop()
            raise
        finally:cutoff.cancel()
    return tree


TEST_OUTPUT_TAIL=50_000
TEST_OUTPUT_LIMIT=8*1024*1024


def _run_bounded_gate(argv,environment,timeout_s):
    # Candidate processes may write arbitrary output. Keep only the
    # diagnostic tail and authenticate all admitted bytes without capturing
    # unbounded output in host RAM. An incomplete transcript isn't evidence.
    records={}
    stop_reason=[]
    with subprocess.Popen(argv,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                          env=environment) as process:
        def stop(reason):
            stop_reason.append(reason)
            try:process.kill()
            except OSError:pass

        def drain(label,channel):
            tail=bytearray();count=0;digest=hashlib.sha256()
            try:
                while data:=channel.read(32768):
                    count+=len(data)
                    if count>TEST_OUTPUT_LIMIT:
                        stop("isolated_test_output_limit_exceeded")
                        return
                    digest.update(data)
                    tail.extend(data)
                    if len(tail)>TEST_OUTPUT_TAIL:del tail[:-TEST_OUTPUT_TAIL]
                records[label]=(bytes(tail),count,digest.hexdigest())
            except OSError:
                stop("isolated_test_output_incomplete")

        readers=[threading.Thread(target=drain,args=(label,channel),daemon=True)
                 for label,channel in (("stdout",process.stdout),("stderr",process.stderr))]
        for reader in readers:reader.start()
        try:
            code=process.wait(timeout=timeout_s)
        except subprocess.TimeoutExpired:
            stop("isolated_test_deadline_exhausted")
            process.wait(timeout=5)
            raise RuntimeError("isolated_test_deadline_exhausted") from None
        finally:
            for reader in readers:reader.join(timeout=5)
        if stop_reason or len(records)!=2 or any(reader.is_alive() for reader in readers):
            raise RuntimeError(stop_reason[0] if stop_reason else "isolated_test_output_incomplete")
        return code,records


def _retire_gate_container(name,environment):
    if not re.fullmatch(r"asterion-test-[a-f0-9]{32}",name):
        raise RuntimeError("invalid_test_container_identity")
    subprocess.run(["docker","--context","default","rm","-f",name],
                   env=environment,capture_output=True,timeout=20,check=False)
    # --rm and a failed rm can both mean the exact container is gone.
    # Require positive daemon readback rather than equating exit codes.
    observed=subprocess.run(["docker","--context","default","ps","-a","--filter","name=^/"+name+"$",
                             "--format","{{.Names}}"],env=environment,capture_output=True,timeout=10,check=False)
    if observed.returncode or observed.stdout.strip():
        raise RuntimeError("isolated_test_container_retirement_not_verified")


def pytest_failure_progress(stdout, suite_sha256):
    """Conservative heuristic from a completed failing pytest suite, NOT proof.

    Only comparable pass/fail-only summaries from the same reviewed test
    configuration can influence which failed tree is shown to the model.
    Never use a diagnostic count to approve a candidate or bypass full tests.
    """
    lines = stdout[-50000:].decode("utf-8", "replace").splitlines()
    if not lines:
        return None
    match = re.fullmatch(r"(.+) in \d+(?:\.\d+)?s", lines[-1].strip().strip("=").strip())
    if not match:
        return None
    counts = {}
    for item in match.group(1).split(", "):
        field = re.fullmatch(r"(\d{1,6}) (passed|failed|warnings?)", item)
        if field is None:
            return None
        name = "warnings" if field[2].startswith("warning") else field[2]
        if name in counts:
            return None
        counts[name] = int(field[1])
    if not 1 <= counts.get("failed", 0) <= 100000:
        return None
    passed, failed = counts.get("passed", 0), counts["failed"]
    if passed + failed > 100000:
        return None
    return {"suite_sha256": suite_sha256, "passed": passed, "failed": failed}


def pytest_failed_nodes(stdout, reviewed_paths):
    """Bounded, advisory test identities; never grant a new source scope."""
    approved = set(reviewed_paths)
    nodes = []
    for line in stdout[-50000:].decode("utf-8", "replace").splitlines():
        # Pytest short summary prints the node ID before the optional ' - '.
        if not line.startswith("FAILED "):
            continue
        node = line[7:].split(" - ", 1)[0].strip()
        match = re.fullmatch(r"(tests/[A-Za-z0-9_]+\.py)::((?:[A-Za-z_]\w*::)?test_\w+)(?:\[[^\r\n]{1,120}\])?", node)
        if match is None or match[1] not in approved:
            continue
        entry = {"path": match[1], "symbol": match[2]}
        if entry not in nodes:
            nodes.append(entry)
        if len(nodes) == 8:
            break
    return nodes


class IsolatedContainerTests:
    def __init__(self, image_digest, task_tests, *, timeout_s=180):
        if not isinstance(image_digest,str) or not re.fullmatch(
                r"sha256:[0-9a-f]{64}",image_digest):
            raise ValueError("pinned_local_image_id_required")
        if not isinstance(task_tests,dict) or not task_tests:
            raise ValueError("trusted_test_map_required")
        if not 10 <= timeout_s <= 600:
            raise ValueError("invalid_test_time_budget")
        for key,paths in task_tests.items():
            if not re.fullmatch(r"[a-z][a-z0-9_-]{3,79}",key):
                raise ValueError("invalid_test_task")
            if not isinstance(paths,list) or not paths:
                raise ValueError("no_trusted_tests")
            for path in paths:
                p=Path(path)
                if (p.is_absolute() or ".." in p.parts or
                        len(p.parts)!=2 or p.parts[0]!="tests" or
                        not p.name.startswith("test_") or p.suffix!=".py"):
                    raise ValueError("unapproved_test_path")
        if shutil.which("docker") is None:
            raise RuntimeError("local_container_runtime_not_available")
        self.image=image_digest
        self.tests=task_tests
        self.timeout_s=timeout_s

    def preflight(self):
        # A binary on PATH is not proof of a functioning isolated runtime.
        # Never pull an image or contact a remote Docker context.
        environment={k:v for k,v in os.environ.items() if k not in
                     {"DOCKER_HOST","DOCKER_CONTEXT","DOCKER_TLS_VERIFY","DOCKER_CERT_PATH"}}
        result=subprocess.run(["docker","context","inspect","default","--format","{{.Endpoints.docker.Host}}"],
            env=environment,capture_output=True,text=True,timeout=10,check=False)
        host=result.stdout.strip()
        if result.returncode or not (host.startswith("unix://") or host.startswith("npipe://")):
            raise RuntimeError("local_container_context_not_verified")
        checked=subprocess.run(["docker","--context","default","image","inspect","--format","{{.Id}}",self.image],
            env=environment,capture_output=True,text=True,timeout=15,check=False)
        if checked.returncode or checked.stdout.strip()!=self.image:
            raise RuntimeError("pinned_local_test_image_unavailable")
        return environment

    def __call__(self, worktree, task_id):
        test_paths=self.tests.get(task_id)
        if not test_paths:
            raise ValueError("task_has_no_reviewed_test_suite")
        worktree=Path(worktree).resolve(strict=True)
        environment=self.preflight()
        with tempfile.TemporaryDirectory(prefix="asterion-candidate-") as directory:
            root=Path(directory).resolve()
            # Docker runs unprivileged; permit traversal of this temporary root.
            root.chmod(0o755)
            snapshot=root/"src";snapshot.mkdir()
            tree=_snapshot(worktree,snapshot)
            test_hashes={}
            for p in test_paths:
                target=snapshot/p
                if not target.is_file():
                    raise ValueError("trusted_test_missing")
                test_hashes[p]=hashlib.sha256(target.read_bytes()).hexdigest()
            name="asterion-test-"+uuid.uuid4().hex
            argv=[
                "docker","--context","default","run","--name",name,"--rm","--pull=never","--network=none",
                "--read-only","--cap-drop=ALL","--security-opt=no-new-privileges",
                "--pids-limit=128","--memory=1536m","--cpus=2","--log-driver=none",
                "--tmpfs","/tmp:rw,noexec,nosuid,size=256m",
                "--mount",f"type=bind,source={snapshot},target=/src,readonly",
                "--workdir","/src","--user","65534:65534",
                "--env","PYTHONDONTWRITEBYTECODE=1","--env","PYTEST_DISABLE_PLUGIN_AUTOLOAD=1",
                self.image,"python","-m","pytest","-q","-p","no:cacheprovider",*test_paths
            ]
            try:
                return_code,records=_run_bounded_gate(argv,environment,self.timeout_s)
            finally:
                # A timed-out Docker client does not prove its container died.
                _retire_gate_container(name,environment)
            stdout,_,_=records["stdout"]
            transcript={label:{"bytes":value[1],"sha256":value[2]} for label,value in records.items()}
            receipt=hashlib.sha256(
                b"ASTERION-ISOLATED-TEST-V4\0"+json.dumps({"image":self.image,"task":task_id,
                    "tree":tree,"test_sha256":test_hashes,"timeout":self.timeout_s,
                    "exit_code":return_code,"transcript":transcript},sort_keys=True).encode()).hexdigest()
            suite_digest = hashlib.sha256(json.dumps({
                "image":self.image, "task":task_id, "tests":test_hashes,
                "runner":"pytest-v4", "timeout":self.timeout_s,
            },sort_keys=True).encode("utf-8")).hexdigest()
            progress = (pytest_failure_progress(stdout, suite_digest)
                        if return_code == 1 else None)
            return {"exit_code":return_code,"tree_sha":tree,
                    "receipt_sha256":receipt,"runner_kind":"isolated_container","transcript":transcript,
                    "output_tail":stdout[-1000:].decode("utf-8","replace"),
                    **({"diagnostic_progress":progress} if progress is not None else {}),
                    **({"failed_test_nodes":pytest_failed_nodes(stdout, test_paths)}
                       if return_code == 1 else {})}

class IsolatedGradleBuilds:
    """Owner-configured, exact staged-tree Android/JVM verification gate.

    The caller supplies only the existing task ID and isolated worktree.
    Commands, module tasks, source pins, and the local toolchain image are
    separately configured by the owning host. No signing, installation,
    publication, dependency fetching, or host execution is allowed.
    """
    _TASK = re.compile(
        r"(?::[A-Za-z][A-Za-z0-9_-]*)*:(?:compile[A-Za-z0-9]*Kotlin|"
        r"compile[A-Za-z0-9]*JavaWithJavac|test[A-Za-z0-9]*UnitTest|test|check|"
        r"lint[A-Za-z0-9]*|assemble[A-Za-z0-9]*Debug)"
    )
    _SOURCE = {"settings.gradle", "settings.gradle.kts", "build.gradle", "build.gradle.kts", "gradle.properties"}
    # This fixed script and its image are the host runner, not source-owned
    # shell. Candidate Gradle scripts execute only inside the container.
    _COMMAND = (
        "set -eu; mkdir -p /work/src /work/home /work/gradle-home /work/tmp; "
        "test -x /opt/asterion-gradle/bin/gradle; test -d /opt/asterion-gradle-home; "
        "cp -R /src/. /work/src/; cp -R /opt/asterion-gradle-home/. /work/gradle-home/; "
        "cd /work/src; exec /opt/asterion-gradle/bin/gradle --offline --no-daemon "
        "--console=plain --no-build-cache --max-workers=2 \"$@\""
    )

    def __init__(self,image_digest,task_builds,*,timeout_s=600,memory_mb=4096,work_mb=3072,cpus=2):
        if not isinstance(image_digest,str) or not re.fullmatch(r"sha256:[0-9a-f]{64}",image_digest):
            raise ValueError("pinned_local_gradle_image_id_required")
        if not isinstance(task_builds,dict) or not task_builds:
            raise ValueError("trusted_gradle_build_map_required")
        if type(timeout_s) is not int or not 10<=timeout_s<=1800 or type(memory_mb) is not int or not 2048<=memory_mb<=32768 or type(work_mb) is not int or not 512<=work_mb<=memory_mb-512 or type(cpus) is not int or not 1<=cpus<=16:
            raise ValueError("invalid_gradle_resource_budget")
        self.tasks={}
        for task_id,profile in task_builds.items():
            if not isinstance(task_id,str) or not re.fullmatch(r"[a-z][a-z0-9_-]{3,79}",task_id) or not isinstance(profile,dict) or not {"tasks","source_sha256"}.issubset(profile) or set(profile)-{"tasks","source_sha256","candidate_sha256"}:
                raise ValueError("invalid_reviewed_gradle_profile")
            tasks=profile["tasks"];pins=profile["source_sha256"]
            if not isinstance(tasks,list) or not 1<=len(tasks)<=16 or any(not isinstance(t,str) or len(t)>160 or self._TASK.fullmatch(t) is None for t in tasks) or len(set(tasks))!=len(tasks):
                raise ValueError("unapproved_gradle_task")
            if not isinstance(pins,dict) or not pins:
                raise ValueError("reviewed_gradle_source_pins_required")
            for path,digest in pins.items():
                if not isinstance(path,str) or not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest):
                    raise ValueError("invalid_gradle_source_pin")
                p=PurePosixPath(path)
                if p.is_absolute() or p.as_posix()!=path or not p.parts or p.name not in self._SOURCE or any(piece in (".","..") or not re.fullmatch(r"[A-Za-z0-9_.-]+",piece) for piece in p.parts):
                    raise ValueError("unapproved_gradle_source_path")
            if not any(PurePosixPath(p).name.startswith("settings.gradle") for p in pins) or not any(PurePosixPath(p).name.startswith("build.gradle") for p in pins):
                raise ValueError("reviewed_gradle_settings_and_build_required")
            candidate_pins=profile.get("candidate_sha256",{})
            if not isinstance(candidate_pins,dict):raise ValueError("invalid_candidate_source_pins")
            for path,digest in candidate_pins.items():
                if not isinstance(path,str) or not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest):
                    raise ValueError("invalid_candidate_source_pin")
                p=PurePosixPath(path)
                if p.is_absolute() or p.as_posix()!=path or not p.parts or p.suffix not in (".kt",".java",".xml") or any(piece in (".","..") or not re.fullmatch(r"[A-Za-z0-9_.$-]+",piece) for piece in p.parts):
                    raise ValueError("unapproved_candidate_source_path")
            self.tasks[task_id]={"tasks":tuple(tasks),"source_sha256":dict(pins),"candidate_sha256":dict(candidate_pins)}
        if shutil.which("docker") is None:
            raise RuntimeError("local_container_runtime_not_available")
        self.image=image_digest;self.timeout_s=timeout_s;self.memory_mb=memory_mb;self.work_mb=work_mb;self.cpus=cpus

    preflight=IsolatedContainerTests.preflight

    def __call__(self,worktree,task_id):
        profile=self.tasks.get(task_id)
        if profile is None:raise ValueError("task_has_no_reviewed_gradle_build")
        worktree=Path(worktree).resolve(strict=True);environment=self.preflight()
        with tempfile.TemporaryDirectory(prefix="asterion-gradle-candidate-") as directory:
            root=Path(directory).resolve();root.chmod(0o755)
            snapshot=root/"src";snapshot.mkdir()
            tree=_snapshot(worktree,snapshot)
            for path,pin in profile["source_sha256"].items():
                target=snapshot.joinpath(*PurePosixPath(path).parts)
                if not target.is_file() or hashlib.sha256(target.read_bytes()).hexdigest()!=pin:
                    raise RuntimeError("reviewed_gradle_source_changed")
            for path,pin in profile["candidate_sha256"].items():
                target=snapshot.joinpath(*PurePosixPath(path).parts)
                if not target.is_file() or hashlib.sha256(target.read_bytes()).hexdigest()!=pin:
                    raise RuntimeError("reviewed_candidate_source_changed")
            name="asterion-test-"+uuid.uuid4().hex
            argv=["docker","--context","default","run","--name",name,"--rm","--pull=never","--network=none",
                "--read-only","--cap-drop=ALL","--security-opt=no-new-privileges","--pids-limit=256",
                f"--memory={self.memory_mb}m",f"--cpus={self.cpus}","--log-driver=none",
                "--tmpfs","/tmp:rw,noexec,nosuid,nodev,size=256m",
                "--tmpfs",f"/work:rw,nosuid,nodev,size={self.work_mb}m,mode=1777",
                "--mount",f"type=bind,source={snapshot},target=/src,readonly",
                "--workdir","/work","--user","65534:65534",
                "--env","HOME=/work/home","--env","GRADLE_USER_HOME=/work/gradle-home",
                "--env","GRADLE_OPTS=-Djava.io.tmpdir=/work/tmp",
                "--entrypoint","/bin/sh",self.image,"-c",self._COMMAND,"asterion-gradle",*profile["tasks"]]
            try:
                code,records=_run_bounded_gate(argv,environment,self.timeout_s)
            finally:
                _retire_gate_container(name,environment)
            transcript={label:{"bytes":value[1],"sha256":value[2]} for label,value in records.items()}
            body={"image":self.image,"task":task_id,"tree":tree,"gradle_tasks":list(profile["tasks"]),
                  "source_sha256":profile["source_sha256"],"candidate_sha256":profile["candidate_sha256"],"timeout":self.timeout_s,"memory_mb":self.memory_mb,"work_mb":self.work_mb,"cpus":self.cpus,
                  "exit_code":code,"transcript":transcript}
            receipt=hashlib.sha256(b"ASTERION-ISOLATED-GRADLE-V1\0"+json.dumps(body,sort_keys=True).encode()).hexdigest()
            return {"exit_code":code,"tree_sha":tree,"receipt_sha256":receipt,"runner_kind":"isolated_container",
                "verification_profile":"reviewed-offline-gradle-v1","gradle_tasks":list(profile["tasks"]),
                "transcript":transcript,"output_tail":records["stdout"][0][-1000:].decode("utf-8","replace"),
                "installation_executed":False,"publication_executed":False}


class IsolatedRustBuilds:
    """Trusted offline Cargo compile/test gate for a reviewed original tree.

    Only the owning host chooses the pinned local image, original Cargo
    manifest/lock/test source hashes, integration target names and resource
    budget. Candidate source cannot supply a command, environment, compiler,
    credentials, network or signing/publishing action. The verified exact
    staged tree is bound read-only; only toolchain cache and build outputs reside in writable disposable container directories.
    """
    _SOURCE = {"Cargo.toml", "Cargo.lock"}
    _TOKEN = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_-]*")
    _COMMAND = (
        "set -eu; mkdir -p /work/home /work/cargo-home /work/target /work/tmp; "
        "test -x /opt/asterion-rust/bin/cargo; test -d /opt/asterion-cargo-home; "
        "cp -R /opt/asterion-cargo-home/. /work/cargo-home/; "
        "cd /src; manifest=\"$1\"; shift; exec /opt/asterion-rust/bin/cargo test --locked --offline "
        "--manifest-path \"$manifest\" \"$@\""
    )
    preflight=IsolatedContainerTests.preflight

    def __init__(self,image_digest,task_profiles,*,timeout_s=900,memory_mb=4096,work_mb=3072,cpus=2):
        if not isinstance(image_digest,str) or not re.fullmatch(r"sha256:[0-9a-f]{64}",image_digest):
            raise ValueError("pinned_local_rust_image_id_required")
        if not isinstance(task_profiles,dict) or not task_profiles:
            raise ValueError("trusted_rust_build_map_required")
        if type(timeout_s) is not int or not 10<=timeout_s<=3600 or type(memory_mb) is not int or not 2048<=memory_mb<=32768 or type(work_mb) is not int or not 512<=work_mb<=memory_mb-512 or type(cpus) is not int or not 1<=cpus<=16:
            raise ValueError("invalid_rust_resource_budget")
        self.tasks={}
        for task_id,profile in task_profiles.items():
            if not isinstance(task_id,str) or not re.fullmatch(r"[a-z][a-z0-9_-]{3,79}",task_id) or not isinstance(profile,dict) or not {"manifest","test_targets","source_sha256"}.issubset(profile) or set(profile)-{"manifest","test_targets","source_sha256","candidate_sha256"}:
                raise ValueError("invalid_reviewed_rust_profile")
            manifest=profile["manifest"];root=self._path(manifest)
            if root.name!="Cargo.toml":raise ValueError("reviewed_cargo_manifest_required")
            targets=profile["test_targets"]
            if not isinstance(targets,list) or not targets or any(not isinstance(t,str) or self._TOKEN.fullmatch(t) is None for t in targets) or len(set(targets))!=len(targets):
                raise ValueError("reviewed_rust_integration_targets_required")
            pins=profile["source_sha256"]
            if not isinstance(pins,dict) or not pins or manifest not in pins or not any(PurePosixPath(p).name=="Cargo.lock" for p in pins):
                raise ValueError("reviewed_cargo_manifest_lock_and_test_pins_required")
            for path,digest in pins.items():
                source=self._path(path)
                if not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest):
                    raise ValueError("invalid_reviewed_rust_source_pin")
                if source.name not in self._SOURCE and not(source.suffix==".rs" and "tests" in source.parts):
                    raise ValueError("unapproved_rust_test_source_pin")
            for target in targets:
                path=(root.parent/"tests"/(target+".rs")).as_posix()
                if path not in pins:
                    raise ValueError("independent_original_rust_test_source_must_be_pinned")
            candidate_pins=profile.get("candidate_sha256",{})
            if not isinstance(candidate_pins,dict):raise ValueError("invalid_rust_candidate_source_pins")
            for path,digest in candidate_pins.items():
                source=self._path(path)
                if source.suffix!=".rs" or "tests" in source.parts or path in pins or not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest):
                    raise ValueError("unapproved_rust_candidate_source_pin")
            self.tasks[task_id]={"manifest":manifest,"test_targets":tuple(targets),"source_sha256":dict(pins),"candidate_sha256":dict(candidate_pins)}
        if shutil.which("docker") is None:
            raise RuntimeError("local_container_runtime_not_available")
        self.image=image_digest;self.timeout_s=timeout_s;self.memory_mb=memory_mb;self.work_mb=work_mb;self.cpus=cpus

    @staticmethod
    def _path(path):
        if not isinstance(path,str):raise ValueError("invalid_reviewed_rust_path")
        p=PurePosixPath(path)
        if p.is_absolute() or p.as_posix()!=path or not p.parts or any(piece in (".","..") or not re.fullmatch(r"[A-Za-z0-9_.-]+",piece) for piece in p.parts):
            raise ValueError("unapproved_rust_source_path")
        return p

    def __call__(self,worktree,task_id):
        profile=self.tasks.get(task_id)
        if profile is None:raise ValueError("task_has_no_reviewed_rust_build")
        worktree=Path(worktree).resolve(strict=True);environment=self.preflight()
        with tempfile.TemporaryDirectory(prefix="asterion-rust-candidate-") as directory:
            root=Path(directory).resolve();root.chmod(0o755)
            snapshot=root/"src";snapshot.mkdir()
            tree=_snapshot(worktree,snapshot)
            for path,pin in {**profile["source_sha256"],**profile["candidate_sha256"]}.items():
                target=snapshot.joinpath(*PurePosixPath(path).parts)
                if not target.is_file() or hashlib.sha256(target.read_bytes()).hexdigest()!=pin:
                    raise RuntimeError("reviewed_rust_source_changed")
            name="asterion-test-"+uuid.uuid4().hex
            targets=[x for target in profile["test_targets"] for x in ("--test",target)]
            argv=["docker","--context","default","run","--name",name,"--rm","--pull=never","--network=none",
                "--read-only","--cap-drop=ALL","--security-opt=no-new-privileges","--pids-limit=256",
                f"--memory={self.memory_mb}m",f"--cpus={self.cpus}","--log-driver=none",
                "--tmpfs","/tmp:rw,noexec,nosuid,nodev,size=256m",
                "--tmpfs",f"/work:rw,nosuid,nodev,size={self.work_mb}m,mode=1777",
                "--mount",f"type=bind,source={snapshot},target=/src,readonly",
                "--workdir","/work","--user","65534:65534",
                "--env","HOME=/work/home","--env","CARGO_HOME=/work/cargo-home",
                "--env","CARGO_TARGET_DIR=/work/target","--env","CARGO_NET_OFFLINE=true",
                "--env","TMPDIR=/work/tmp","--env","RUSTC=/opt/asterion-rust/bin/rustc",
                "--entrypoint","/bin/sh",self.image,"-c",self._COMMAND,"asterion-rust",profile["manifest"],*targets]
            try:
                code,records=_run_bounded_gate(argv,environment,self.timeout_s)
            finally:
                _retire_gate_container(name,environment)
            transcript={label:{"bytes":value[1],"sha256":value[2]} for label,value in records.items()}
            body={"image":self.image,"task":task_id,"tree":tree,"manifest":profile["manifest"],"test_targets":list(profile["test_targets"]),
                  "source_sha256":profile["source_sha256"],"candidate_sha256":profile["candidate_sha256"],"timeout":self.timeout_s,
                  "memory_mb":self.memory_mb,"work_mb":self.work_mb,"cpus":self.cpus,"exit_code":code,"transcript":transcript}
            receipt=hashlib.sha256(b"ASTERION-ISOLATED-RUST-V1\0"+json.dumps(body,sort_keys=True).encode()).hexdigest()
            return {"exit_code":code,"tree_sha":tree,"receipt_sha256":receipt,"runner_kind":"isolated_container",
                "verification_profile":"reviewed-locked-offline-rust-integration-v1","test_targets":list(profile["test_targets"]),
                "qualificationFailed":code==101,"transcript":transcript,
                "output_tail":records["stderr"][0][-1000:].decode("utf-8","replace"),
                # Cargo's actual test outcomes are on stdout. Keep a bounded
                # observed local tail for independent witness checks; the
                # published repair receipt carries only its reviewed marker.
                "test_output_tail":records["stdout"][0][-8192:].decode("utf-8","replace"),
                "installation_executed":False,"publication_executed":False}
