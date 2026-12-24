#!/usr/bin/env python3
"""Independent source-derived bounded nonlinear inverse design qualification."""
import json,sys,subprocess,pathlib,math
kernel,out=map(pathlib.Path,sys.argv[1:]);kernel=kernel.resolve();out.mkdir(parents=True,exist_ok=True)
grant={'steps':12000000,'memoryBytes':256<<20}
def invoke(q):
    p=subprocess.run([str(kernel),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    r=json.loads(p.stdout.splitlines()[0]);assert r['ok'],r.get('error');return r['result']
def i(name):return {'op':'input','path':'/'+name}
def c(n):return {'op':'const','value':float(n)}
def a(op,*n):return {'op':'arithmetic','operator':op,'args':list(n)}
def rec(**fields):return {'op':'record','fields':fields}
def program(body):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','body':body}
# Benign synthetic process model: solve unknown components of a coating recipe
# from desired model outputs. No real material or physical design claim.
x,y=i('mixture'),i('curing')
source=program(rec(finish=a('add',a('mul',x,x),a('mul',c(.4),y)),drying=a('add',a('mul',c(1.3),x),a('mul',y,y))))
law=lambda x,y:[x*x+.4*y,1.3*x+y*y]
starts=[{'mixture':.3,'curing':.4},{'mixture':1.8,'curing':1.5}]
def goal(x,y):return {'initials':starts,'targets':law(x,y)}
q={'operation':'cognition.science.inverse_design','objective':'Derive a reusable solver for a synthetic coating model to meet numerical finish and drying objectives within stated ingredient bounds.','sourceRoot':'synthetic-owned-coating-model:original','program':source,'parameters':[{'name':'mixture','minimum':.2,'maximum':2.},{'name':'curing','minimum':.2,'maximum':2.}],'outputs':[{'path':'/finish','scale':1.},{'path':'/drying','scale':1.}],'qualificationInputs':[{'mixture':.5,'curing':.6},{'mixture':1.4,'curing':1.2}],'qualificationProblems':[goal(.9,1.1),goal(1.5,.7)],'grant':grant}
r=invoke(q);assert r['complete'] and not r['originalSolverAlgorithmProvided'] and not r['originalJacobianProvided']
assert all(row['actual']['best']['withinTargetTolerance'] and row['localIdentifiability']['locallyIdentifiableAtCandidate'] for row in r['prospectiveEvaluation']),r['prospectiveEvaluation']
(out/'coating-candidate.json').write_text(json.dumps(r,indent=2))
fresh=[]
for t in [goal(1.2,1.6),goal(.7,.9),{'initials':starts,'targets':[100.,100.]}]:
    result=invoke({'operation':'cognition.program.run','program':r['program'],'input':t,'grant':grant});assert result['state']=='completed',result.get('blocker');best=result['result']['best'];p=best['candidateInput'];actual=law(p['mixture'],p['curing'])
    assert .2<=p['mixture']<=2. and .2<=p['curing']<=2.
    if t['targets'][0]<100.:assert best['withinTargetTolerance'] and max(abs(v-w)for v,w in zip(actual,t['targets']))<1e-6,(t,best)
    else:assert not best['withinTargetTolerance']
    fresh.append({'independentlySpecifiedTargets':t['targets'],'actualNativeSolverResult':best,'independentSourceLawPrediction':actual})
# Separate original source contains a rank deficient inverse problem:
# two controls enter a single scalar sum, never claim unique parameters.
p1,p2=i('left'),i('right');source2=program(a('mul',a('add',p1,p2),a('add',p1,p2)))
q2={'operation':'cognition.science.inverse_design','objective':'Identify input combinations for a synthetic combined brightness simulation while reporting local non-identifiability.','sourceRoot':'synthetic-owned-brightness-model:original','program':source2,'parameters':[{'name':'left','minimum':.1,'maximum':2.},{'name':'right','minimum':.1,'maximum':2.}],'outputs':[{'path':'','scale':1.}],'qualificationInputs':[{'left':.3,'right':.8},{'left':1.2,'right':1.3}],'qualificationProblems':[{'initials':[{'left':.3,'right':.4},{'left':1.4,'right':1.2}],'targets':[2.25]},{'initials':[{'left':.4,'right':.7},{'left':1.2,'right':1.6}],'targets':[4.]}],'grant':grant}
r2=invoke(q2);assert all(row['actual']['best']['withinTargetTolerance'] and row['localIdentifiability']['numericalRank']==1 and not row['localIdentifiability']['locallyIdentifiableAtCandidate'] for row in r2['prospectiveEvaluation']),r2['prospectiveEvaluation']
(out/'brightness-candidate.json').write_text(json.dumps(r2,indent=2))
report={'actualIndependentOriginalBenignModelSources':2,'actualOriginalSolverAndJacobianNotSupplied':True,'actualNativeEmittedProjectedGaussNewtonSourceExecuted':True,'actualNativeSourceQualificationObjectives':4,'actualFreshIndependentTargets':fresh,'actualLocalRankDeficiencyReportedWithoutUniqueSolutionClaim':True,'actualOriginalModelReplayVerified':True,'globalOptimalityClaimed':False,'physicalExperimentExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(dict,list))}),flush=True)
