"""Original source constraint preview. An explicit finite domain and desired
source result are required. Proposals never modify the draft/application.
"""
import argparse, copy, json, pathlib, sys
from interfaces import shape
from source_inverse_kernel import solve
PLAN=json.loads(pathlib.Path(__file__).with_name('source_inverse_architecture.json').read_text(encoding='utf-8'))
INPUT=PLAN['actualOriginalInputShape'];COMPONENTS={r['id']:r for r in PLAN['actualSourceConstraintComponents']}
def wire(value):return json.dumps(value,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def exact(text):
    def pairs(rows):
        out={}
        for k,v in rows:
            if k in out:raise ValueError('duplicate original source JSON field')
            out[k]=v
        return out
    return json.loads(text,object_pairs_hook=pairs,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('finite source JSON required')))
def grants(work,pending):
    if type(work) is not int or type(pending) is not int or not 1<=work<2**63 or not 1<=pending<2**63:raise ValueError('explicit positive inverse work and pending frontier extents required')
def request(base,goals,domains):
    if not isinstance(base,dict) or not isinstance(goals,list) or not goals or not isinstance(domains,dict):raise ValueError('explicit original typed draft, source goals and finite domains required')
    fields=INPUT['fields']
    for k,v in base.items():
        if k not in fields and not INPUT.get('additional',False) or k in fields and not shape(fields[k],v):raise ValueError('original base input role mismatch')
    seen=set()
    for g in goals:
        if not isinstance(g,dict) or set(g)!={'role','equals'} or g['role'] not in COMPONENTS or g['role'] in seen or not shape(COMPONENTS[g['role']]['actualOriginalOutputShape'],g['equals']):raise ValueError('original desired source output role mismatch')
        seen.add(g['role'])
    normalized={}
    for role,values in domains.items():
        if role not in fields or not isinstance(values,list) or not values or any(not shape(fields[role],v) for v in values):raise ValueError('original finite editable source role domain mismatch')
        choices=([base[role]] if role in base else [])+values;unique={}
        for item in choices:unique.setdefault(wire(item),copy.deepcopy(item))
        normalized[role]=list(unique.values())
    if any(k not in base and k not in normalized and k not in INPUT.get('optionalFields',[]) for k in fields):raise ValueError('missing original required input role without explicit finite domain')
    return {'base':copy.deepcopy(base),'roles':sorted(normalized),'domains':normalized,'goals':copy.deepcopy(goals)}
class InversePreview:
    def __init__(self):self._request=None;self._cursor=None;self._result=None
    def start(self,base,goals,domains,max_expansions,max_pending):
        grants(max_expansions,max_pending);frozen=request(base,goals,domains)
        result=solve({**frozen,'cursor':None,'maxExpansions':max_expansions,'maxPending':max_pending});self._request=frozen;self._cursor=result['cursor'];self._result=result;return self.summary()
    def resume(self,max_expansions,max_pending):
        grants(max_expansions,max_pending)
        if self._request is None:raise ValueError('start an explicit original inverse preview')
        if self._result['status']!='resource-frontier-pending':return self.summary()
        if len(self._cursor['frontier'])>max_pending:raise ValueError('renew the pending frontier extent to retain all exact unfinished source work')
        result=solve({**self._request,'cursor':self._cursor,'maxExpansions':max_expansions,'maxPending':max_pending});self._cursor=result['cursor'];self._result=result;return self.summary()
    def summary(self):
        r=self._result
        if r['executionAuthorized'] is not False or r['draftModified'] is not False:raise ValueError('source inverse cannot authorize draft changes')
        proposal=r['proposal'];patch=None
        if proposal is not None:
            value=proposal['input']
            if not shape(INPUT,value):raise ValueError('exact inverse proposal input shape mismatch')
            patch={k:value[k] for k in self._request['roles'] if k not in self._request['base'] or wire(value[k])!=wire(self._request['base'][k])}
            if len(patch)!=proposal['cost']:raise ValueError('exact inverse proposal change count mismatch')
        return copy.deepcopy({'status':r['status'],'proposedPatch':patch,'proposedOutput':proposal['output'] if proposal else None,'minimumChangedRolesWithinSuppliedDomain':proposal['cost'] if proposal else None,'pendingFrontier':len(self._cursor['frontier']),'expanded':self._cursor['expanded'],'workThisGrant':r['workThisGrant'],'draftModified':False,'externalEffectsAuthorized':False})
def main():
    preview=InversePreview()
    for line in sys.stdin:
        try:
            r=exact(line)
            if r.get('operation')=='start':result=preview.start(r['base'],r['goals'],r['domains'],r['maxExpansions'],r['maxPending'])
            elif r.get('operation')=='resume':result=preview.resume(r['maxExpansions'],r['maxPending'])
            else:raise ValueError('explicit inverse preview operation required')
        except Exception as error:result={'error':str(error),'draftModified':False}
        print(wire(result),flush=True)
if __name__=='__main__':main()
