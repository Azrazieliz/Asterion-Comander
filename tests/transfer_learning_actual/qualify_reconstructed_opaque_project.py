"""One independent end-to-end gate for the reconstructed active-source learner.
KERNEL OUT. Real pure original (keeps every event, rescans historical writes)
vs generated dynamic keyed storage vs separately implemented dictionary. No
expected results, address roles or action names enter the native learner."""
import hashlib, json, pathlib, random, struct, subprocess, sys
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]);OUT.mkdir(exist_ok=True,parents=True)
def digest(domain,value):
    raw=json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode();d=domain.encode();return hashlib.sha256(b'ASTERION/request/v1\0'+struct.pack('<Q',len(d))+d+struct.pack('<Q',len(raw))+raw).hexdigest()
def op(name,**args):return dict(op=name,**args)
def lit(x):return op('const',value=x)
def var(n):return op('var',name=n)
def get(x,k):return op('get',value=x,path='/'+k)
def eq(x,y):return op('compare',operator='eq',args=[x,y])
def iff(c,a,b):return op('if',condition=c,then=a,**{'else':b})
def let(n,v,b):return op('let',bindings=[{'name':n,'value':v}],body=b)
def record(**fields):return op('record',fields=fields)
def push(old,x):return op('concat',args=[old,op('array',items=[x])])
def fold(xs,initial,item,acc,body):return op('fold',value=xs,initial=initial,itemName=item,accumulatorName=acc,indexName='index_'+acc,body=body)
def teacher():
    event,now=var('priorEvent'),var('event');previous=var('lastObserved');matches=op('and',items=[eq(get(event,'floor'),get(now,'floor')),eq(get(event,'slot'),get(now,'slot'))]);mode=get(event,'badge')
    # This original does NOT maintain a table. It scans its prior audit log at every public event.
    prev=fold(get(var('ledger'),'audit'),lit({'exists':False,'stored':None}),'priorEvent','lastObserved',iff(matches,iff(eq(mode,lit('lumen')),record(exists=lit(True),stored=get(event,'color')),iff(eq(mode,lit('slate')),lit({'exists':False,'stored':None}),previous)),previous))
    x=var('observed');read=iff(eq(get(now,'badge'),lit('cobalt')),get(x,'stored'),get(x,'exists'))
    st=let('observed',prev,record(audit=push(get(var('ledger'),'audit'),now),presentations=push(get(var('ledger'),'presentations'),read)))
    body=record(view=get(fold(op('input',path='/job/log'),lit({'audit':[],'presentations':[]}),'event','ledger',st),'presentations'))
    return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':body}
def training(r):
    # The opaque source is queried with unlabeled inputs only. The first few
    # histories independently vary both dimensions; names do not describe these roles.
    ans=[];write='lumen';look='cobalt';erase='slate'
    for k in range(6):
        x,y,z='f'+str(k),'g'+str(k),'s'+str(k);b='t'+str(k);v='v'+str(k);w='w'+str(k)
        seq=[(look,x,z,v),(write,x,z,v),(look,y,z,w),(look,x,b,w),(look,x,z,w),(write,y,z,w),(write,x,z,None),(look,x,z,v),(erase,x,z,w),(look,y,z,v),(look,x,z,v),(erase,x,z,w)]
        if k%2:seq.insert(6,(write,x,b,'other'+str(k)))
        ans.append({'job':{'log':[{'badge':a,'floor':f,'slot':s,'color':p} for a,f,s,p in seq]},'scope':'indoor'})
    return ans
def dictionary(events):
    cells={};y=[]
    for e in events:
        k=(e['floor'],e['slot']);a=e['badge'];y.append(cells.get(k) if a=='cobalt' else k in cells)
        if a=='lumen':cells[k]=e['color']
        if a=='slate':cells.pop(k,None)
    return y
def call(q):
    p=subprocess.run([str(K),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    raw=json.loads(p.stdout);assert raw['ok'],raw.get('error');return raw['result']
grant={'memoryBytes':192<<20,'steps':2000000,'primitiveWork':90000000,'maxInductionWork':6000000,'maxOriginalQueries':40}
src=teacher();samples=training(None);ask={'operation':'cognition.engineering.self.learning.actively_reconstruct_hidden_state','originalProgram':src,'originalProgramDigest':digest('control.engineering.source',src),'originalInputs':samples,'grant':grant}
r=call(ask);(OUT/'native-result.json').write_text(json.dumps(r));assert r['state']=='native-actively-reconstructed-hidden-project-proposed',r['state'];assert r['originalExpectedOutputsSupplied'] is False
candidate=r['program'];arch=r['inferredArchitecture'];assert arch['discriminator']=='badge' and sorted(arch['keyFields'])==['floor','slot'];assert candidate!=src and len(r['prospectiveAfterFreeze'])>=4
# Independently chosen only after native returns, disjoint IDs/values/history sizes.
rng=random.Random(437903);total=0
for n in (15,23,34):
    new=[{'badge':rng.choice(('lumen','cobalt','slate')),'floor':rng.choice(('new-tier-3','new-tier-8')),'slot':rng.randrange(4),'color':rng.choice((None,'fresh-silver','fresh-gold',12))} for _ in range(n)]
    x={'job':{'log':new},'scope':'indoor'};assert digest('control.project-observation-input',x) not in r['allQueriedOriginalInvocationDigests']
    pure=lambda p:call({'operation':'cognition.program.run','program':p,'input':x,'grant':grant})['result']['view']
    assert pure(src)==pure(candidate)==dictionary(new);total+=n
report={'kernelSha256':hashlib.sha256(K.read_bytes()).hexdigest(),'originalWasSeparatelyWrittenAuditRescan':True,'unlabeledOriginalInputs':len(samples),'actualQueries':len(r['actualOriginalQueryOrigins']),'independentAfterFreezeTransitions':total,'prospectiveNativeChecks':len(r['prospectiveAfterFreeze']),'actualIrrelevantProgramChanges':False,'originalProjectModified':False,'device':False,'workflowHost':False,'privateFieldRolesGiven':False,'generalMechanismInventionEstablished':False}
(OUT/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
