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

_CONTEXT_KEYS=('knowledge','nativeLearning','selfModel','discourse')
_MISSING=object()

def _json_pin(value):
    return _hash(_line(value)[:-1])

def _pointer(value,pointer):
    if not isinstance(pointer,str) or not pointer.startswith('/'):return _MISSING
    for part in pointer[1:].split('/'):
        key=part.replace('~1','/').replace('~0','~')
        if isinstance(value,dict) and key in value:value=value[key]
        elif isinstance(value,list) and key.isdigit() and (key=='0' or not key.startswith('0')) and len(key)<10 and int(key)<len(value):value=value[int(key)]
        else:return _MISSING
    return value

def _strict_equal(a,b):
    # JSON booleans are not numeric expectation values.
    if isinstance(a,bool) or isinstance(b,bool):return type(a) is type(b) and a==b
    return _line(a)==_line(b)

def _matches(value,assertion):
    if value is _MISSING:return False
    expected=assertion.get('expected');comparison=assertion['comparison']
    eq=lambda other:_strict_equal(value,other)
    contains=lambda other:(isinstance(value,str) and isinstance(other,str) and other in value) or (isinstance(value,list) and any(_strict_equal(x,other) for x in value))
    if comparison=='equals':return eq(expected)
    if comparison=='not-equals':return not eq(expected)
    if comparison=='contains':return contains(expected)
    if comparison=='contains-all':return isinstance(expected,list) and all(contains(x) for x in expected)
    if comparison=='any-of':return isinstance(expected,list) and any(eq(x) for x in expected)
    if comparison=='set-equals':return isinstance(value,list) and isinstance(expected,list) and {_line(x) for x in value}=={_line(x) for x in expected}
    if comparison=='numeric-range':return type(value) in (int,float) and assertion['minimum']<=value<=assertion['maximum']
    return False

def _final_pointer(pointer,last):
    # Ignore assertions about the predecessor's earlier turns. At least one
    # actual successor answer/meaning observation must be independently judged.
    if pointer.startswith('/originalScenarioTurns/'):
        return pointer.startswith(f'/originalScenarioTurns/{last}/') and any(pointer.startswith(f'/originalScenarioTurns/{last}/{k}') for k in ('answer','meaning'))
    return any(pointer==f'/{k}' or pointer.startswith(f'/{k}/') for k in ('answer','answers','meaning'))

def _effect_free(value):
    return not any(value.get(k) is True for k in ('externalEffectsAuthorized','publicationAuthorized','productionKernelActivated','worldEffectsExecuted'))


class NativeIntelligenceBehaviorGate:
    preflight=IsolatedContainerTests.preflight
    _COMMAND=(
        'set -eu; mkdir -p /work/home /work/cargo-home /work/target /work/tmp; '
        'test -x /opt/asterion-rust/bin/cargo; test -d /opt/asterion-cargo-home; '
        'cp -R /opt/asterion-cargo-home/. /work/cargo-home/; cd /src; '
        '/opt/asterion-rust/bin/cargo build --locked --offline --manifest-path "$1" --bin control-kernel 1>&2; '
        'test -x /work/target/debug/control-kernel; '
        'printf "ASTERION_COMPILED_RUNTIME_READY\\n"; sha256sum /work/target/debug/control-kernel; '
        'shift; '
        'for source in "$@"; do '
        'package=${source#native/}; package=${package%%/*}; crate=$(printf "%s" "$package" | tr "-" "_"); '
        'relative=${source#native/*/}; matched=none; '
        'for dep in /work/target/debug/deps/"$crate"-*.d /work/target/debug/deps/"$crate"_*.d /work/target/debug/"$crate".d $(find "/work/target/debug/build/$package" -type f -name "*.d" 2>/dev/null || true); do '
        'test -f "$dep" || continue; '
        'if awk -v absolute="/src/$source" -v project="$source" -v relative="$relative" \'{for(i=1;i<=NF;i++)if($i==absolute||$i==project||$i==relative)found=1} END{exit !found}\' "$dep"; then '
        'matched=$(sha256sum "$dep" | cut -d " " -f 1); break; fi; done; '
        'printf "ASTERION_COMPILED_SOURCE %s %s\\n" "$source" "$matched"; done; '
        'exec /work/target/debug/control-kernel --host-continuation'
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

    def run(self,worktree,expected_tree,*,predecessor_contexts=None,collect_predecessor_contexts=None,additional_owned_sources=()):
        worktree=Path(worktree).resolve(strict=True);environment=self.preflight()
        additional_owned_sources=tuple(sorted(set(additional_owned_sources)))
        if len(additional_owned_sources)>256 or any(not re.fullmatch(r'native/control-[A-Za-z0-9_-]+/src/(?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_.-]+\.rs',path) or any(x in ('.','..') for x in path.split('/')) for path in additional_owned_sources):
            raise ValueError('exact admitted additional native source paths required')
        if self.suite_file.is_relative_to(worktree) or self.comparator.is_relative_to(worktree):raise ValueError('oracle and comparator must not be candidate-source files')
        with tempfile.TemporaryDirectory(prefix='asterion-native-intelligence-suite-') as tmp:
            root=Path(tmp).resolve();root.chmod(0o755);snapshot=root/'src';snapshot.mkdir();tree=_snapshot(worktree,snapshot)
            if tree!=expected_tree or _hash((snapshot/self.manifest_path).read_bytes())!=self.original_manifest_sha256:raise ValueError('exact runtime tree or original build manifest changed')
            name='asterion-test-'+uuid.uuid4().hex
            argv=['docker','--context','default','run','--rm','-i','--name',name,'--pull=never','--network','none','--read-only','--cap-drop','ALL','--security-opt','no-new-privileges','--pids-limit','128',f'--memory={self.memory_mb}m',f'--cpus={self.cpus}','--log-driver=none','--tmpfs','/tmp:rw,noexec,nosuid,nodev,size=256m','--tmpfs',f'/work:rw,nosuid,nodev,size={self.work_mb}m,mode=1777','--mount',f'type=bind,source={snapshot},target=/src,readonly','--workdir','/work','--user','65534:65534','--env','HOME=/work/home','--env','CARGO_HOME=/work/cargo-home','--env','CARGO_TARGET_DIR=/work/target','--env','CARGO_NET_OFFLINE=true','--env','TMPDIR=/work/tmp','--env','RUSTC=/opt/asterion-rust/bin/rustc','--entrypoint','/bin/sh',self.image,'-c',self._COMMAND,'asterion-native-suite',self.manifest_path,*additional_owned_sources]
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
                        compiled_sources=[]
                        for source in additional_owned_sources:
                            line=read_line().decode('ascii').split()
                            if len(line)!=3 or line[:2]!=['ASTERION_COMPILED_SOURCE',source] or line[2]!='none' and not _SHA.fullmatch(line[2]):
                                raise RuntimeError('exact compiled-source dependency observation unavailable')
                            compiled_sources.append({'path':source,'actualCompilerDependencyFileSha256':None if line[2]=='none' else line[2],
                                'actualCompiledDependencyReferenceObserved':line[2]!='none'})
                        runtime_identity=f'{tree}:{binary_pin}';cursor=None;seen=set()
                        handoffs=collect_predecessor_contexts if collect_predecessor_contexts is not None else {};handoff_bytes=0;handoff_skipped=[];continuity=[]
                        input_cases=self.input_suite['body']['cases'];oracle_cases=self.suite['body']['cases']
                        def call(q):
                            process.stdin.write(_line(q));process.stdin.flush()
                            return _checked(json.loads(read_line()))
                        def hold_baseline_context(cursor):
                            nonlocal handoff_bytes
                            if predecessor_contexts is not None or collect_predecessor_contexts is None:return
                            state=cursor.get('body',{});i=state.get('at')
                            if type(i) is not int or not 0<=i<len(input_cases) or i in handoffs:return
                            case=input_cases[i];turns=case['request'].get('turns',[]);last=len(turns)-1
                            if last<1 or state.get('turn')!=last or state.get('child') is not None:return
                            if not any(_final_pointer(a['outputPointer'],last) for a in oracle_cases[i]['independentAssertions']):return
                            context=state.get('context')
                            if not isinstance(context,dict) or not all(k in context for k in _CONTEXT_KEYS):
                                handoff_skipped.append({'caseId':case['caseId'],'reason':'predecessor did not produce complete native conversation context'});return
                            prefix=state.get('turnReceipts')
                            if not isinstance(prefix,list) or len(prefix)!=last:return
                            selected={k:context[k] for k in _CONTEXT_KEYS}
                            item={'caseIndex':i,'inputCaseDigest':case['inputCaseDigest'],'predecessorRuntimeIdentity':runtime_identity,
                                  'prefixTurnReceipts':prefix,'prefixContext':selected,'prefixContextSha256':_json_pin(selected),'registeredOrdinaryUtteranceIdentities':state.get('registeredOrdinaryUtteranceIdentities') is True}
                            n=len(_line(item))
                            if n>2*1024*1024 or handoff_bytes+n>8*1024*1024 or len(handoffs)>=16:
                                handoff_skipped.append({'caseId':case['caseId'],'reason':'independent continuity evidence resource extent'});return
                            handoffs[i]=item;handoff_bytes+=n
                        def assess_handoff(item):
                            i=item['caseIndex'];case=input_cases[i];turns=case['request']['turns'];last=len(turns)-1
                            if item['inputCaseDigest']!=case['inputCaseDigest'] or item['prefixContextSha256']!=_json_pin(item['prefixContext']) or len(item['prefixTurnReceipts'])!=last:
                                raise RuntimeError('exact actual predecessor continuity input changed')
                            turn=turns[last];source_basis=f'independent-suite:{self.input_digest}:{i}:{last}';source='utterance:'+_hash(source_basis.encode('utf-8')) if item['registeredOrdinaryUtteranceIdentities'] else source_basis
                            grant={'memoryBytes':192<<20,'work':20000,'transitions':16,'steps':4000000,'primitiveWork':150000000}
                            q={'operation':'cognition.interact','requestId':f'continuity-{i}-{last}','sourceId':source,
                               'objectiveId':source+':objective','grant':grant,'text':turn['text'],
                               'language':turn['language'],'objectiveAnalysisAuthorized':True,**item['prefixContext']}
                            seen_cont=set();actual=None
                            while True:
                                process.stdin.write(_line(q));process.stdin.flush();response=json.loads(read_line())
                                if response.get('ok') is False:
                                    actual={'state':'actual-native-executor-failure','actualNativeExecutionError':response.get('error','native continuation failed')};break
                                actual=_checked(response)
                                if not _effect_free(actual):raise RuntimeError('unexpected effects in isolated successor conversation')
                                if actual.get('state')!='suspended':break
                                cp=actual.get('checkpoint');pin=_json_pin(cp)
                                if not isinstance(cp,dict) or pin in seen_cont or len(seen_cont)>=64:
                                    actual={'state':'actual-native-continuation-no-progress'};break
                                seen_cont.add(pin);q={'operation':'cognition.interact','checkpoint':cp,'grant':grant}
                            actual['originalScenarioTurns']=item['prefixTurnReceipts']+[{k:actual.get(k) for k in ('answer','meaning','answers','phase','state','blocker')}]
                            assessments=[]
                            for assertion in oracle_cases[i]['independentAssertions']:
                                ptr=assertion['outputPointer']
                                if not _final_pointer(ptr,last):continue
                                value=_pointer(actual,ptr)
                                assessments.append({'originalObservablePointer':ptr,'actualValuePresent':value is not _MISSING,
                                    'actualObservedValueSha256':None if value is _MISSING else _json_pin(value),'matchedIndependentOracle':_matches(value,assertion)})
                            return {'caseId':case['caseId'],'predecessorRuntimeIdentity':item['predecessorRuntimeIdentity'],
                                'successorRuntimeIdentity':runtime_identity,'actualOriginalPrefixContextSha256':item['prefixContextSha256'],'registeredOrdinaryUtteranceIdentities':item['registeredOrdinaryUtteranceIdentities'],
                                'exactOriginalFinalTurnSha256':_json_pin(turn),'originalInputWitness':oracle_cases[i]['originalInputWitness'],'independentOriginalOracleWitness':oracle_cases[i]['independentOriginalOracleWitness'],'actualSuccessorState':actual.get('state'),
                                'actualFinalOutcomeComparisons':assessments,'candidateContinuedOriginalContext':item['registeredOrdinaryUtteranceIdentities'] and actual.get('state') not in ('actual-native-executor-failure','actual-native-continuation-no-progress','awaiting-action','suspended',None) and bool(assessments) and all(a['matchedIndependentOracle'] for a in assessments),
                                'rawPredecessorContextRetainedInReceipt':False,'productionMemoryModified':False}

                        while True:
                            q={'operation':'cognition.integration.self_evolution.run_behavior_inputs','inputSuite':self.input_suite,'reviewedInputSuiteDigest':self.input_digest,'isolatedRuntimeIdentity':runtime_identity,'grant':{'memoryBytes':192<<20,'work':20000,'transitions':16,'steps':4000000,'primitiveWork':150000000}}
                            if cursor is not None:q['suiteCheckpoint']=cursor
                            result=call(q)
                            if result.get('runReceipt') is not None:
                                receipt=result['runReceipt'];break
                            cursor=result.get('suiteCheckpoint')
                            if not isinstance(cursor,dict) or cursor.get('digest') in seen or not isinstance(cursor.get('digest'),str):raise RuntimeError('actual compiled runtime did not progress through original input suite')
                            seen.add(cursor['digest']);hold_baseline_context(cursor)
                        if predecessor_contexts is not None:
                            continuity=[assess_handoff(item) for item in predecessor_contexts.values()]
                        process.stdin.close();code=process.wait(timeout=10)
                        if code or failure:raise RuntimeError('actual compiled runtime failed during original input suite')
                    finally:
                        timer.cancel()
                        if process.poll() is None:stop('native suite retired');process.wait(timeout=5)
                        reader.join(timeout=5)
                if reader.is_alive() or failure:raise RuntimeError('actual native suite incomplete')
            finally:_retire_gate_container(name,environment)
            return {'schema':'asterion.control.actual-isolated-compiled-intelligence-run/1','tree':tree,'actualBinarySha256':binary_pin,'runtimeIdentity':runtime_identity,'inputSuiteDigest':self.input_digest,'actualRunReceipt':receipt,'stdoutSha256':stdout_hash.hexdigest(),'stderrSha256':stderr_hash.hexdigest(),'actualCompilerDiagnosticTail':stderr_tail.decode('utf-8','replace'),'oracleDisclosedToCandidate':False,'actualAdditionalNativeCompiledSourceCoverage':compiled_sources,'crossVersionContinuityEvidence':continuity,'continuitySelectionOmissions':handoff_skipped,'installation_executed':False,'publication_executed':False}

    def compare(self,baseline,candidate):
        if baseline['tree']==candidate['tree'] or baseline['runtimeIdentity']==candidate['runtimeIdentity'] or any(r.get('inputSuiteDigest')!=self.input_digest or r.get('oracleDisclosedToCandidate') is not False for r in (baseline,candidate)):
            raise ValueError('distinct actual baseline/candidate runtime identities and original inputs required')
        comparison=self._trusted({'operation':'cognition.integration.self_evolution.compare_behavior_suite','suite':self.suite,'baselineRun':baseline['actualRunReceipt'],'candidateRun':candidate['actualRunReceipt'],'actualPairedWorkerRuntimeIdentityReviewed':True})
        continuity=candidate.get('crossVersionContinuityEvidence',[])
        if any(x['predecessorRuntimeIdentity']!=baseline['runtimeIdentity'] or x['successorRuntimeIdentity']!=candidate['runtimeIdentity'] for x in continuity):raise ValueError('actual cross-version predecessor/successor runtime identity changed')
        return {'schema':'asterion.control.trusted-compiled-intelligence-suite-comparison/1','actualBaselineRuntime':baseline['runtimeIdentity'],'actualCandidateRuntime':candidate['runtimeIdentity'],'trustedComparatorSha256':self.comparator_sha256,'inputSuiteDigest':self.input_digest,'oracleDisclosedToEitherRuntime':False,'actualOriginalIndependentSuiteComparison':comparison,
                'actualAdditionalNativeCompiledSourceCoverage':candidate.get('actualAdditionalNativeCompiledSourceCoverage',[]),'actualCrossVersionConversationContinuity':{'originalCasesContinued':len(continuity),'actualCases':continuity,'selectionOmissions':baseline.get('continuitySelectionOmissions',[]),
                    'independentOriginalConversationContinuityQualified':bool(continuity) and all(x['candidateContinuedOriginalContext'] for x in continuity) and not baseline.get('continuitySelectionOmissions'),
                    'actualProductionStoreMigrationEstablished':False,'rawPredecessorContextPersisted':False},
                'productionKernelActivated':False,'publicationAuthorized':False}
