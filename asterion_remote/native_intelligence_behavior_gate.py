"""Whole-intelligence original-input verification of actual compiled native runtimes.

The trusted worker owns the frozen independent oracle and comparator. Each
candidate only receives the source-bound input projection over JSON stdin.
This is one real compiled-runtime run per reviewed tree, not a reconstruction
of pass/fail labels from candidate-supplied evidence. No network or deployment.
"""
from __future__ import annotations
from hashlib import sha256
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import tempfile
import threading
import uuid
from .isolated_test_runner import IsolatedContainerTests, _snapshot, _retire_gate_container

_SHA=re.compile(r'[a-f0-9]{64}')
_MAX_OUTPUT=16*1024*1024


def _hash(data):return sha256(data).hexdigest()
def _line(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode('utf-8')+b'\n'
def _checked(v):
    if not isinstance(v,dict) or v.get('ok') is False:raise RuntimeError('actual native intelligence response unavailable')
    return v


class NativeIntelligenceBehaviorGate:
    preflight=IsolatedContainerTests.preflight
    _COMMAND=(
        'set -eu; mkdir -p /work/home /work/cargo-home /work/target /work/tmp; '
        'test -x /opt/asterion-rust/bin/cargo; test -d /opt/asterion-cargo-home; '
        'cp -R /opt/asterion-cargo-home/. /work/cargo-home/; cd /src; '
        '/opt/asterion-rust/bin/cargo build --locked --offline --manifest-path "$1" --bin control-kernel 1>&2; '
        'test -x /work/target/debug/control-kernel; '
        'printf "ASTERION_COMPILED_RUNTIME_READY\\n"; sha256sum /work/target/debug/control-kernel; '
        'exec /work/target/debug/control-kernel'
    )

    def __init__(self, *, image_digest, suite_file, expected_suite_digest, expected_input_digest,
                 trusted_comparator, comparator_sha256, manifest_path, original_manifest_sha256,
                 timeout_s=1500, memory_mb=8192, work_mb=6144, cpus=4):
        if not isinstance(image_digest,str) or not re.fullmatch(r'sha256:[a-f0-9]{64}',image_digest):raise ValueError('pinned local native suite image required')
        if shutil.which('docker') is None:raise RuntimeError('local container runtime unavailable')
        if any(not isinstance(p,str) or not _SHA.fullmatch(p) for p in (expected_suite_digest,expected_input_digest,comparator_sha256,original_manifest_sha256)):
            raise ValueError('exact frozen suite, input, compiler manifest and comparator pins required')
        path=PurePosixPath(manifest_path)
        if path.is_absolute() or path.as_posix()!=manifest_path or path.name!='Cargo.toml' or any(not re.fullmatch(r'[A-Za-z0-9_.-]+',v) or v in ('.','..') for v in path.parts):raise ValueError('exact original Cargo manifest path required')
        if type(timeout_s) is not int or not 30<=timeout_s<=3600 or type(memory_mb) is not int or not 2048<=memory_mb<=32768 or type(work_mb) is not int or not 512<=work_mb<=memory_mb-512 or type(cpus) is not int or not 1<=cpus<=16:raise ValueError('invalid native suite resource admission')
        self.image=image_digest;self.suite_file=Path(suite_file).resolve(strict=True);self.comparator=Path(trusted_comparator).resolve(strict=True);self.comparator_sha256=comparator_sha256
        self.manifest_path=manifest_path;self.original_manifest_sha256=original_manifest_sha256;self.timeout_s=timeout_s;self.memory_mb=memory_mb;self.work_mb=work_mb;self.cpus=cpus
        full=json.loads(self.suite_file.read_bytes());self.suite=full.get('suite',full)
        if self.suite.get('digest')!=expected_suite_digest:raise ValueError('frozen independent oracle suite changed')
        projection=self._trusted({'operation':'cognition.integration.self_evolution.project_behavior_inputs','suite':self.suite})
        self.input_suite=projection.get('inputSuite');self.input_digest=expected_input_digest
        if not isinstance(self.input_suite,dict) or self.input_suite.get('digest')!=expected_input_digest:raise ValueError('actual trusted input-only suite projection changed')
        # Rejection of answer-bearing shape is independent of the runtime's
        # own claims. Source witnesses may name original oracle IDs only in
        # the full suite, which is never sent to either compiled runtime.
        def inspect(v):
            if isinstance(v,dict):
                for k,x in v.items():
                    if k in ('assertions','expected','comparison','minimum','maximum','independentOracleSourceIds','oracleSourceWitness'):raise ValueError('oracle disclosure in candidate runtime inputs')
                    inspect(x)
            elif isinstance(v,list):
                for x in v:inspect(x)
        # Inspect the suite envelope's observation contracts, not actual user
        # input data which may legitimately use a field named "expected".
        for case in self.input_suite['body']['cases']:
            inspect({k:x for k,x in case.items() if k not in ('request','turns','originalInputWitness','sourceInputWitness')})

    def _trusted(self,q):
        if _hash(self.comparator.read_bytes())!=self.comparator_sha256:raise ValueError('trusted comparator binary changed')
        result=subprocess.run([str(self.comparator)],input=_line(q),capture_output=True,timeout=120,check=False)
        if result.returncode or len(result.stdout)>_MAX_OUTPUT or len(result.stdout.splitlines())!=1:raise RuntimeError('trusted independent comparator failed')
        return _checked(json.loads(result.stdout))

    def run(self,worktree,expected_tree):
        worktree=Path(worktree).resolve(strict=True);environment=self.preflight()
        if self.suite_file.is_relative_to(worktree) or self.comparator.is_relative_to(worktree):raise ValueError('oracle and comparator must not be candidate-source files')
        with tempfile.TemporaryDirectory(prefix='asterion-native-intelligence-suite-') as tmp:
            root=Path(tmp).resolve();root.chmod(0o755);snapshot=root/'src';snapshot.mkdir();tree=_snapshot(worktree,snapshot)
            if tree!=expected_tree or _hash((snapshot/self.manifest_path).read_bytes())!=self.original_manifest_sha256:raise ValueError('exact runtime tree or original build manifest changed')
            name='asterion-test-'+uuid.uuid4().hex
            argv=['docker','--context','default','run','--rm','-i','--name',name,'--pull=never','--network','none','--read-only','--cap-drop','ALL','--security-opt','no-new-privileges','--pids-limit','128',f'--memory={self.memory_mb}m',f'--cpus={self.cpus}','--log-driver=none','--tmpfs','/tmp:rw,noexec,nosuid,nodev,size=256m','--tmpfs',f'/work:rw,nosuid,nodev,size={self.work_mb}m,mode=1777','--mount',f'type=bind,source={snapshot},target=/src,readonly','--workdir','/work','--user','65534:65534','--env','HOME=/work/home','--env','CARGO_HOME=/work/cargo-home','--env','CARGO_TARGET_DIR=/work/target','--env','CARGO_NET_OFFLINE=true','--env','TMPDIR=/work/tmp','--env','RUSTC=/opt/asterion-rust/bin/rustc','--entrypoint','/bin/sh',self.image,'-c',self._COMMAND,'asterion-native-suite',self.manifest_path]
            stderr_hash=sha256();stderr_tail=bytearray();stderr_bytes=0;stdout_hash=sha256();stdout_bytes=0;failure=[]
            try:
                with subprocess.Popen(argv,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=environment) as process:
                    def stop(reason):
                        failure.append(reason)
                        try:process.kill()
                        except OSError:pass
                    def drain():
                        nonlocal stderr_bytes
                        try:
                            while data:=process.stderr.read(32768):
                                stderr_bytes+=len(data);stderr_hash.update(data);stderr_tail.extend(data);del stderr_tail[:-50000]
                                if stderr_bytes>_MAX_OUTPUT:stop('actual compiler diagnostic resource extent exceeded');return
                        except OSError:stop('actual compiler diagnostic incomplete')
                    reader=threading.Thread(target=drain,daemon=True);reader.start();timer=threading.Timer(self.timeout_s,lambda:stop('native full suite deadline elapsed'));timer.daemon=True;timer.start()
                    def read_line():
                        nonlocal stdout_bytes
                        data=process.stdout.readline(_MAX_OUTPUT+1);stdout_hash.update(data);stdout_bytes+=len(data)
                        if not data or len(data)>_MAX_OUTPUT or not data.endswith(b'\n') or stdout_bytes>_MAX_OUTPUT:raise RuntimeError('actual native runtime output missing or exceeds admitted extent')
                        return data
                    try:
                        if read_line()!=b'ASTERION_COMPILED_RUNTIME_READY\n':raise RuntimeError('actual native kernel build did not complete')
                        binary_line=read_line().decode('ascii').split();binary_pin=binary_line[0]
                        if len(binary_line)!=2 or not _SHA.fullmatch(binary_pin) or binary_line[1]!='/work/target/debug/control-kernel':raise RuntimeError('actual compiled native runtime binary pin unavailable')
                        runtime_identity=f'{tree}:{binary_pin}';cursor=None;seen=set()
                        while True:
                            q={'operation':'cognition.integration.self_evolution.run_behavior_inputs','inputSuite':self.input_suite,'reviewedInputSuiteDigest':self.input_digest,'isolatedRuntimeIdentity':runtime_identity,'grant':{'memoryBytes':192<<20,'work':20000,'transitions':16,'steps':4000000,'primitiveWork':150000000}}
                            if cursor is not None:q['suiteCheckpoint']=cursor
                            process.stdin.write(_line(q));process.stdin.flush();result=_checked(json.loads(read_line()))
                            if result.get('runReceipt') is not None:
                                receipt=result['runReceipt'];break
                            cursor=result.get('suiteCheckpoint')
                            if not isinstance(cursor,dict) or cursor.get('digest') in seen or not isinstance(cursor.get('digest'),str):raise RuntimeError('actual compiled runtime did not progress through original input suite')
                            seen.add(cursor['digest'])
                        process.stdin.close();code=process.wait(timeout=10)
                        if code or failure:raise RuntimeError('actual compiled runtime failed during original input suite')
                    finally:
                        timer.cancel()
                        if process.poll() is None:stop('native suite retired');process.wait(timeout=5)
                        reader.join(timeout=5)
                if reader.is_alive() or failure:raise RuntimeError('actual native suite incomplete')
            finally:_retire_gate_container(name,environment)
            return {'schema':'asterion.control.actual-isolated-compiled-intelligence-run/1','tree':tree,'actualBinarySha256':binary_pin,'runtimeIdentity':runtime_identity,'inputSuiteDigest':self.input_digest,'actualRunReceipt':receipt,'stdoutSha256':stdout_hash.hexdigest(),'stderrSha256':stderr_hash.hexdigest(),'actualCompilerDiagnosticTail':stderr_tail.decode('utf-8','replace'),'oracleDisclosedToCandidate':False,'installation_executed':False,'publication_executed':False}

    def compare(self,baseline,candidate):
        if baseline['tree']==candidate['tree'] or baseline['runtimeIdentity']==candidate['runtimeIdentity'] or any(r.get('inputSuiteDigest')!=self.input_digest or r.get('oracleDisclosedToCandidate') is not False for r in (baseline,candidate)):
            raise ValueError('distinct actual baseline/candidate runtime identities and original inputs required')
        comparison=self._trusted({'operation':'cognition.integration.self_evolution.compare_behavior_suite','suite':self.suite,'baselineRun':baseline['actualRunReceipt'],'candidateRun':candidate['actualRunReceipt'],'actualPairedWorkerRuntimeIdentityReviewed':True})
        return {'schema':'asterion.control.trusted-compiled-intelligence-suite-comparison/1','actualBaselineRuntime':baseline['runtimeIdentity'],'actualCandidateRuntime':candidate['runtimeIdentity'],'trustedComparatorSha256':self.comparator_sha256,'inputSuiteDigest':self.input_digest,'oracleDisclosedToEitherRuntime':False,'actualOriginalIndependentSuiteComparison':comparison,'productionKernelActivated':False,'publicationAuthorized':False}
