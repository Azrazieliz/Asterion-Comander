#!/usr/bin/env python3
"""Independent exact Fraction validation of a generated source interval proof."""
from fractions import Fraction as F
import json,pathlib,subprocess,sys
kernel,out=map(pathlib.Path,sys.argv[1:]);kernel=kernel.resolve();out.mkdir(parents=True,exist_ok=True)
def invoke(q):
    p=subprocess.run([str(kernel),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    r=json.loads(p.stdout.splitlines()[0]);assert r['ok'],r.get('error');return r['result']
def i(name):return {'op':'input','path':'/'+name}
def c(n):return {'op':'const','value':n}
def a(op,*n):return {'op':'arithmetic','operator':op,'args':list(n)}
def program(body,functions={}):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','body':body,'functions':functions}
def q(p,lo,hi,tlo,thi,**more):return {'operation':'cognition.science.exact_interval','interpretation':'exact-real-rational-source','objective':'Establish bounded exact-real feasibility of an original benign mathematical response without assuming a local optimizer proves impossibility.','sourceRoot':'synthetic-owned-exact-model:original','program':p,'parameters':[{'name':'x','minimum':lo,'maximum':hi}],'outputs':[{'path':'','minimum':tlo,'maximum':thi}],'grant':{'intervalOperations':100000,'rationalBits':2048,'boxes':512,'depth':24},**more}
# The true maximum of x(1-x) over [0,1] is 1/4. Dependency prevents
# a single naive interval from proving the goal ≥3/10 impossible.
source=program(a('mul',i('x'),a('sub',c(1),i('x'))))
r=invoke(q(source,0,1,'3/10','2/5'))
assert r['exactRealBoundedInfeasibilityProved'] and r['exactRealWholeDomainClassified'] and not r['exactRealFeasibleWitnessProved'],r
assert len(r['splitPartition'])>1 and not r['unexploredRegions']
# Verify split partition leaves cover complete original real domain and
# independently check each exact enclosure using Fraction analytic extrema.
leaves={'':(F(0),F(1))}
for split in r['splitPartition']:
    path=split['parentPath'];lo,hi=leaves.pop(path);mid=F(split['exactSplit']);assert lo<mid<hi
    leaves[path+'0']=(lo,mid);leaves[path+'1']=(mid,hi)
assert set(leaves)=={x['region']['path']for x in r['terminalRegionCertificates']}
for entry in r['terminalRegionCertificates']:
    lo,hi=leaves[entry['region']['path']];assert tuple(F(entry['region']['parameterBox']['x'][k])for k in ('minimum','maximum'))==(lo,hi)
    vals=[lo*(1-lo),hi*(1-hi)]
    if lo<=F(1,2)<=hi:vals.append(F(1,4))
    bound=entry['exactOutputBounds'][0];assert F(bound['minimum'])<=min(vals)<=max(vals)<=F(bound['maximum'])<F(3,10)
    assert entry['classification']=='excluded-target-disjoint'
(out/'infeasible-proof.json').write_text(json.dumps(r,indent=2))
# Exact rational witness and separate actual native source execution.
feasible=invoke(q(source,0,1,'6/25','13/50'))
assert feasible['exactRealFeasibleWitnessProved'] and not feasible['exactRealBoundedInfeasibilityProved']
assert feasible['witness']['actualNativeBinary64TargetMatched'] and feasible['witness']['binary64ReplayNotExactRealProof']
assert F(feasible['witness']['exactRealWitnessOutputBounds'][0]['minimum'])==F(1,4)
(out/'feasible-proof.json').write_text(json.dumps(feasible,indent=2))
# Singular domain: no false proof from a local or undefined evaluation.
singular=invoke(q(program(a('div',c(1),i('x'))),-1,1,'1/10','1/5',grant={'intervalOperations':10000,'rationalBits':1024,'boxes':128,'depth':8}))
assert singular['state']=='exact-real-bounded-feasibility-unresolved' and not singular['exactRealBoundedInfeasibilityProved']
assert singular['unresolvedTerminalRegionCount'] or singular['unexploredRegions']
(out/'singular-unknown.json').write_text(json.dumps(singular,indent=2))
# Original eager lexical source must not be simplified away when undefined.
bad=program({'op':'let','bindings':[{'name':'unused','value':a('div',c(1),i('x'))}],'body':c(1)})
undefined=invoke(q(bad,0,0,1,1));assert undefined['exactRealBoundedInfeasibilityProved'] and undefined['excludedUndefinedRegionCount']==1
# Resource exhaustion leaves a live unresolved region rather than a proof.
bounded=invoke(q(source,0,1,'3/10','2/5',grant={'intervalOperations':2,'rationalBits':1024,'boxes':128,'depth':24}))
assert bounded['state']=='exact-real-bounded-feasibility-unresolved' and bounded['unexploredRegions']
# Actual piecewise source/owned function reasoning. Absolute-value style
# branches yield range ≤1 on -1..1 and therefore reject desired value ≥2.
v={'op':'var','name':'z'}
f={'parameters':['z'],'body':{'op':'if','condition':{'op':'compare','operator':'ge','args':[v,c(0)]},'then':v,'else':a('neg',v)}}
branch=invoke(q(program({'op':'call','name':'magnitude','args':[i('x')]},{'magnitude':f}),-1,1,2,3))
assert branch['exactRealBoundedInfeasibilityProved']
report={'actualIndependentBoundedMathematicalObjectives':6,'actualExactRationalSubdivisionProof':True,'actualIndependentlyVerifiedCompletePartitionLeaves':len(leaves),'actualExactWitnessAndSeparateNativeExecution':True,'actualLiveSingularDomainRemainedUnresolved':True,'actualOriginalEagerUndefinedSourcePreserved':True,'actualResourceExhaustionRemainedUnresolved':True,'actualOwnedCallablePiecewiseProof':True,'binary64GlobalProofClaimed':False,'physicalExperimentExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
