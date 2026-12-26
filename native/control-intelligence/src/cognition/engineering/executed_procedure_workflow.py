"""Fixed local source-carrying procedure composition. No automatic execution.
Execute only inside the separately authorized isolated offline project worker.
"""
import argparse,hashlib,json,os,pathlib,subprocess,sys
ROOT=pathlib.Path(__file__).resolve().parent
PLAN=json.loads((ROOT/'source-procedure-plan.json').read_text(encoding='utf-8'))

def matches(spec,x):
    k=spec['kind']
    if k=='record':return isinstance(x,dict) and (spec.get('additional',False) or set(x)<=set(spec['fields'])) and all((n in x and matches(s,x[n])) or (n not in x and n in spec.get('optionalFields',())) for n,s in spec['fields'].items())
    if k=='array':return isinstance(x,list) and len(x)<=4096 and ('length' not in spec or len(x)==spec['length']) and all(matches(spec['items'],v) for v in x)
    if k=='integer':return type(x) is int and spec.get('minimum',-(2**63))<=x<=spec.get('maximum',2**63-1)
    if k=='unsignedInteger':return type(x) is int and spec.get('minimum',0)<=x<=spec.get('maximum',2**64-1)
    if k=='number':return type(x) in (int,float)
    if k=='boolean':return isinstance(x,bool)
    if k=='string':return isinstance(x,str)
    if k=='null':return x is None
    if k=='any':return True
    if k=='union':return any(matches(s,x) for s in spec['options'])
    return False

def pointer(data,path):
    if path=='':return data
    for token in path[1:].split('/'):data=data[token.replace('~1','/').replace('~0','~')]
    return data

def invoke(stage,value):
    if not matches(stage['observedInputShape'],value):raise ValueError('destination value violates prior independently observed callable interface')
    directory=(ROOT/stage['componentPath']).resolve()
    if ROOT not in directory.parents:raise ValueError('source component escaped project')
    if {p.relative_to(directory).as_posix() for p in directory.rglob('*') if p.is_file()}!=set(stage['actualPriorSourceManifest']):raise ValueError('retained exact original source inventory changed')
    for name,pin in stage['actualPriorSourceManifest'].items():
        file=(directory/name).resolve()
        if directory not in file.parents or not file.is_file() or hashlib.sha256(file.read_bytes()).hexdigest()!=pin:raise ValueError('retained exact original source bytes changed')
    encoded=json.dumps(value,ensure_ascii=False,allow_nan=False).encode('utf-8')
    if len(encoded)>16*1024*1024:raise ValueError('source procedure request extent')
    # A clean process environment prevents accidental credential inheritance.
    # OS-level isolation must be supplied by the separately approved worker.
    env={'PATH':os.defpath,'PYTHONIOENCODING':'utf-8','PYTHONNOUSERSITE':'1'}
    proc=subprocess.run([sys.executable,'-I','-B',str(ROOT/'procedure_runner.py'),str(directory),stage['module'],stage['symbol'],stage['argumentMode']],cwd=directory,env=env,input=encoded,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=60,check=False)
    if proc.returncode!=0 or len(proc.stdout)>16*1024*1024:raise RuntimeError('reviewed source procedure did not produce bounded output')
    output=json.loads(proc.stdout)
    if not matches(stage['observedOutputShape'],output):raise ValueError('actual destination output differs from prior observed callable shape')
    return output

def run(value,*,execute_reviewed_local_procedures=False):
    if not execute_reviewed_local_procedures:raise ValueError('explicit isolated local source execution required')
    if not matches(PLAN['publicInput'],value):raise ValueError('destination public source input shape differs')
    results={}
    for stage in PLAN['stages']:
        args={k:(value[b['field']] if b['source']=='public-input' else pointer(results[b['stage']],b['path'])) for k,b in stage['inputBindings'].items()}
        results[stage['stage']]=invoke(stage,args)
    return {'component_'+str(i)+'_result':results[i] for i in PLAN['sinks']}
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--execute-reviewed-local-procedures',action='store_true');a=p.parse_args();print(json.dumps(run(json.load(sys.stdin),execute_reviewed_local_procedures=a.execute_reviewed_local_procedures),ensure_ascii=False,allow_nan=False))
