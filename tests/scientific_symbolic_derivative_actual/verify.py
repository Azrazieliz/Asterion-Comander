"""Exact source-aware symbolic differentiation of owned native numerical
programs; independent analytic derivative expressions used only in evaluation.
Usage: verify.py KERNEL OUTDIR [DYNAMIC_DISCOVERY_CANDIDATE]
"""
import hashlib,json,math,random,subprocess,sys
from pathlib import Path
kernel,out=map(lambda p:Path(p).resolve(),sys.argv[1:3]);out.mkdir(parents=True,exist_ok=True)
grant={'memoryBytes':768<<20,'steps':3000000}
def invoke(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
def c(x):return {'op':'const','value':x}
def v(n):return {'op':'var','name':n}
def inp(path):return {'op':'input','path':path}
def ar(op,*args):return {'op':'arithmetic','operator':op,'args':list(args)}
def call(name,*args):return {'op':'call','name':name,'args':list(args)}
def program(body,functions={}):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':functions,'body':body}
# Independent source function with multiple nested owned numerical calls.
functions={
 'inner':{'parameters':['x','y'],'body':ar('add',ar('exp',ar('mul',v('x'),v('y'))),ar('log',ar('add',ar('pow',v('x'),c(2.)),c(2.))),ar('sin',v('y')))},
 'outer':{'parameters':['x','y'],'body':{'op':'record','fields':{'response':call('inner',v('x'),v('y')),'power':ar('pow',v('x'),v('y')),'piece':ar('add',ar('abs',ar('sub',v('x'),c(2.))),ar('sqrt',v('y')))}}}
}
p=program(call('outer',inp('/x'),inp('/y')),functions)
def analytic(q):
    x,y=q['x'],q['y'];return [
      {'response':y*math.exp(x*y)+2*x/(x*x+2),'power':y*x**(y-1),'piece':1 if x>2 else -1},
      {'response':x*math.exp(x*y)+math.cos(y),'power':x**y*math.log(x),'piece':.5/math.sqrt(y)}]
def check_close(actual,want):
    if isinstance(want,dict):
        assert actual.keys()==want.keys()
        for k in want:check_close(actual[k],want[k])
    else:assert abs(actual-want)<=1e-8*(1+abs(want)),(actual,want)
cases=[{'x':.8,'y':.4},{'x':1.4,'y':1.1},{'x':2.8,'y':.8},{'x':2.,'y':1.1}]
d=invoke({'operation':'cognition.science.differentiate','sourceRoot':'owned-synthetic-numeric-composition','program':p,'differentiateWithRespectTo':['/x','/y'],'qualificationInputs':cases,'grant':grant});assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-symbolic-derivative-source-proposed'
assert candidate['actualDifferentialDomainRejections']==1 and candidate['actualIndependentDerivativeChecks']==6
rng=random.Random(920334);rows=[]
for _ in range(24):
    q={'x':rng.uniform(.4,3.8),'y':rng.uniform(.3,1.5)}
    r=invoke({'operation':'cognition.program.run','program':candidate['program'],'input':q,'grant':grant});assert r['ok']and r['result']['state']=='completed';actual=r['result']['result'];want=analytic(q)
    for result,expected in zip(actual['derivatives'],want):check_close(result['value'],expected)
    rows.append({'input':q,'actualNativeSymbolicGradient':actual,'independentAnalyticGradient':want})
# Raw scalar root remains an admitted mathematical source, not a string parser.
scalar=program(ar('div',ar('pow',inp(''),c(3.)),ar('add',inp(''),c(1.))))
d2=invoke({'operation':'cognition.science.differentiate','sourceRoot':'owned-synthetic-scalar','program':scalar,'differentiateWithRespectTo':[''],'qualificationInputs':[.5,2.,5.,-1.],'grant':grant});assert d2['ok'],d2.get('error')
c2=d2['result'];assert c2['actualIndependentDerivativeChecks']>=3
for x in [.2,1.5,4.7]:
    value=invoke({'operation':'cognition.program.run','program':c2['program'],'input':x,'grant':grant})['result']['result']['derivatives'][0]['value'];check_close(value,(3*x*x*(x+1)-x**3)/(x+1)**2)
# Variable-dependent piecewise boundary is explicitly unresolved, not a
# derivative silently asserted at a discontinuity.
bad=program({'op':'if','condition':{'op':'compare','operator':'gt','args':[inp('/x'),c(0.)]},'then':inp('/x'),'else':ar('neg',inp('/x'))})
r=invoke({'operation':'cognition.science.differentiate','sourceRoot':'owned-piecewise-source','program':bad,'differentiateWithRespectTo':['/x'],'qualificationInputs':[{'x':1.},{'x':-1.}],'grant':grant});assert not r['ok'],r
dynamic=None
if len(sys.argv)>3:
    prior=json.loads(Path(sys.argv[3]).read_text());source=prior['selectedNativeSimulationProgram'];fields=prior['declaredStates'];controls=prior['declaredControls']
    variables=[f'/state/{r["name"]}'for r in fields]+[f'/controls/{r["name"]}'for r in controls]
    inputs=[{'state':{r['name']:r['minimum']+(r['maximum']-r['minimum'])*f for r in fields},'controls':{r['name']:r['minimum']+(r['maximum']-r['minimum'])*f for r in controls}}for f in [.2,.45,.7]]
    d=invoke({'operation':'cognition.science.differentiate','sourceRoot':prior['sourceRoot'],'program':source,'entry':{'function':'derivative','parameterInputPaths':{'state':'/state','controls':'/controls'}},'differentiateWithRespectTo':variables,'qualificationInputs':inputs,'grant':grant});assert d['ok'],d.get('error');dynamic=d['result'];assert dynamic['actualIndependentDerivativeChecks']>=len(variables)*2
report={'actualOwnedNativeSourceCalculusModels':2+(dynamic is not None),'actualSourceCallableAndRecordDerivative':True,'actualChainProductQuotientAndVariablePowerRules':True,'actualDifferentialDomainRejection':True,'actualVariableDependentBranchRejected':True,'actualFreshIndependentAnalyticGradientCases':len(rows),'actualSymbolicDerivativeOfDiscoveredDynamicVectorField':dynamic is not None,'candidate':candidate,'scalarCandidate':c2,'actualIndependentAnalyticCases':rows,'dynamicVectorFieldCandidate':dynamic,'globalMathematicalProofClaimed':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
