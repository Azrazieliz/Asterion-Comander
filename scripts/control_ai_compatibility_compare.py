"""Single-residency native comparison of the two OLMo adapters."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import secrets
import subprocess
import time

import httpx
from transformers import AutoTokenizer


def compare(root, out, *, retained_native=None, candidate_native=None, only_candidate=False):
    root = root.resolve(strict=True)
    base = root/'Olmo-3-7B-Instruct-Q3_K_S.gguf'
    options = json.loads((root/'gguf-options.json').read_text())
    expected = next(item for item in options['options'] if item['name'] == base.name)
    with base.open('rb') as stream:
        assert base.stat().st_size == expected['bytes']
        assert hashlib.file_digest(stream, 'sha256').hexdigest() == expected['sha256']
    server = root/'runtime-engine/llama-server'
    engine_version = subprocess.check_output([str(server), '--version'], stderr=subprocess.STDOUT, text=True)
    if 'commit 4b77dee' not in engine_version:
        raise RuntimeError('The retained native runtime revision is required')
    retained = ((retained_native or root/'parent-native')/'control-adapter-f16.gguf').resolve(strict=True)
    candidate = ((candidate_native or root/'compatibility-native')/'control-adapter-f16.gguf').resolve(strict=True)
    adapter_digests = {}
    for path in retained, candidate:
        identity = json.loads((path.parent/'native-adapter.json').read_text())
        with path.open('rb') as stream:
            assert hashlib.file_digest(stream, 'sha256').hexdigest() == identity['adapter_sha256']
        adapter_digests[str(path)] = identity['adapter_sha256']
    os.environ.update(HF_HUB_OFFLINE='1',TRANSFORMERS_OFFLINE='1',TOKENIZERS_PARALLELISM='false')
    tokenizer = AutoTokenizer.from_pretrained(root/'base', local_files_only=True, trust_remote_code=False)
    cases = [json.loads(line) for line in (root/'compatibility-corpus/holdout.jsonl').read_text().splitlines() if line]
    out.mkdir(exist_ok=False)
    params = ['--host','127.0.0.1','--port','18753','--ctx-size','2048','--parallel','1','-ngl','0',
              '-t','6','--cache-type-k','q8_0','--cache-type-v','q8_0','--flash-attn','on','-b','128','-ub','64',
              '--load-mode','mmap','--no-repack','--no-warmup','--lora-init-without-apply',
              '--no-jinja','--chat-template','chatml']
    origin = 'http://127.0.0.1:18753'
    api_key = secrets.token_urlsafe(32)
    (out/'configuration.json').write_text(json.dumps({'base':expected,'base_repository':options['repo'],
        'base_revision':options['revision'],'engine_version':engine_version.strip(),
        'server_arguments':params,'maximum_output_tokens':256,'adapter_sha256':adapter_digests,
        'only_candidate':only_candidate,
        'sampling':'greedy','seed':42,'production_promoted':False},indent=2))
    with (out/'server.log').open('w') as log:
        runner = subprocess.Popen([str(server),'-m',str(base),'--lora',str(retained),
                                   '--lora',str(candidate),*params,'--api-key',api_key], stdout=log, stderr=subprocess.STDOUT)
        try:
            with httpx.Client(base_url=origin, trust_env=False, timeout=160,
                              headers={'Authorization':'Bearer '+api_key}) as client:
                for attempt in range(120):
                    if runner.poll() is not None:
                        raise RuntimeError(f'Native runtime exited {runner.returncode}')
                    try:
                        if client.get('/health', timeout=2).status_code == 200:
                            break
                    except httpx.TransportError:
                        pass
                    time.sleep(0.5)
                else:
                    raise RuntimeError('Native readiness timed out')
                models = client.get('/lora-adapters').raise_for_status().json()
                assert [Path(item['path']).resolve() for item in models] == [retained,candidate]
                with (out/'generations.jsonl').open('x') as receipts:
                    for case in cases:
                        prompt = tokenizer.apply_chat_template(case['messages'][:-1], tokenize=False,
                                                               add_generation_prompt=True)
                    active = ((1,'continuation'),) if only_candidate else ((0,'retained'),(1,'continuation'))
                    for index, name in active:
                            params = {'prompt':prompt,'n_predict':256,'temperature':0.0,'seed':42,
                                      'cache_prompt':False,'lora':[{'id':index,'scale':1.0}]}
                            start = time.monotonic()
                            result = client.post('/completion', json=params).raise_for_status().json()
                            receipt = {'adapter':name,'case':case['workflow_family'],'source':case['source'],
                                       'text':result['content'],'timings':result['timings'],
                                       'stopped_limit':result.get('stopped_limit'),
                                       'elapsed_seconds':time.monotonic()-start}
                            receipts.write(json.dumps(receipt)+'\n')
                            receipts.flush()
                            print(json.dumps({k:v for k,v in receipt.items() if k!='text'}),flush=True)
        finally:
            runner.terminate()
            try:
                runner.wait(timeout=10)
            except subprocess.TimeoutExpired:
                runner.kill()
                runner.wait()

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, required=True, help='Verified model and corpus staging directory')
    parser.add_argument('--out', type=Path, required=True, help='New directory for independent raw generations')
    parser.add_argument('--retained-native', type=Path, help='Verified native adapter directory for the baseline')
    parser.add_argument('--candidate-native', type=Path, help='Verified native adapter directory for the continuation')
    parser.add_argument('--only-candidate', action='store_true',
                        help='Reuse the earlier baseline generations from the identical configuration')
    args = parser.parse_args()
    compare(args.root, args.out, retained_native=args.retained_native,
            candidate_native=args.candidate_native, only_candidate=args.only_candidate)
