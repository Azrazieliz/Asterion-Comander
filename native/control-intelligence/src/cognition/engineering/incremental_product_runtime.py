"""Source-derived incremental execution of independently generated mechanisms.
Only exact typed stage-input identity permits reuse; any changed source input
or projected dependency value invalidates that stage. No domain registry.
"""
import hashlib
import importlib.util
import json
import re
from pathlib import Path
ROOT=Path(__file__).resolve().parent
PLAN=json.loads((ROOT/'incremental-plan.json').read_text(encoding='utf-8'))
LIMIT=2*1024*1024
def canonical(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def pin(v):return hashlib.sha256(canonical(v).encode('utf-8')).hexdigest()
def project(plan,value):
    kind=plan['kind']
    if kind=='identity':return value
    if kind=='record':
        if type(value)is not dict:raise ValueError('source record projection')
        return {name:project(spec['projection'],value[spec['sourceField']])for name,spec in plan['fields'].items()}
    if kind=='array':
        if type(value)is not list:raise ValueError('source array projection')
        return [project(plan['item'],x)for x in value]
    raise ValueError('unknown source projection')
def load_sources():
    modules={}
    for stage in PLAN['stages']:
        name=stage['name']
        if not re.fullmatch(r'[A-Za-z][A-Za-z0-9_]{0,47}',name)or name in modules:raise ValueError('invalid original stage identity')
        path=ROOT/'components'/f'{name}.py'
        if hashlib.sha256(path.read_bytes()).hexdigest()!=stage['sourceSha256']:raise ValueError('exact source stage bytes changed')
        spec=importlib.util.spec_from_file_location('owned_stage_'+name,path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);modules[name]=module.solve
    return modules
MODULES=load_sources()
def evaluate(original_input,previous_cache=None):
    external=original_input['problem'];old=previous_cache if type(previous_cache)is dict else {}
    output={};cache={};receipts=[]
    for stage in PLAN['stages']:
        name=stage['name'];logical={}
        for port in stage['inputs']:
            if 'external' in port:logical[port['field']]=external[port['external']]
            else:logical[port['field']]=project(port['projection'],output[port['from']][port['output']])
        actual_input={'problem':logical}if stage['problemEnvelope']else logical
        input_digest=pin({'programDigest':stage['programDigest'],'input':actual_input})
        entry=old.get(name);reused=False
        if type(entry)is dict and entry.get('programDigest')==stage['programDigest']and entry.get('inputDigest')==input_digest and 'result'in entry:
            value=entry['result'];reused=pin(value)==entry.get('outputDigest')
        if not reused:value=MODULES[name](actual_input)
        encoded=canonical(value)
        if len(encoded.encode('utf-8'))>LIMIT:raise ValueError('source stage output exceeds local extent')
        output_digest=hashlib.sha256(encoded.encode('utf-8')).hexdigest()
        output[name]=value;cache[name]={'programDigest':stage['programDigest'],'inputDigest':input_digest,'outputDigest':output_digest,'result':value}
        receipts.append({'component':name,'programDigest':stage['programDigest'],'inputDigest':input_digest,'outputDigest':output_digest,'executed':not reused})
    retained=len(canonical(cache).encode('utf-8'))<=LIMIT*2
    if not retained:cache={}
    for receipt in receipts:receipt['cacheRetained']=retained
    return output,cache,receipts
