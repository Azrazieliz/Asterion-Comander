#!/usr/bin/env python3
"""Actual cross-mechanism inverse invention, proof, and witness recovery."""
import json,sys,subprocess,pathlib,math
kernel,out=map(pathlib.Path,sys.argv[1:]);kernel=kernel.resolve();out.mkdir(parents=True,exist_ok=True)
def invoke(q):
    p=subprocess.run([str(kernel),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    r=json.loads(p.stdout.splitlines()[0]);assert r['ok'],r.get('error');return r['result']
def i(name):return {'op':'input','path':'/'+name}
def c(n):return {'op':'const','value':n}
def a(op,*n):return {'op':'arithmetic','operator':op,'args':list(n)}
def record(**fields):return {'op':'record','fields':fields}
def program(body):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','body':body}
x,y=i('x'),i('y')
model=program(record(energy=a('add',a('pow',x,c(2.)),a('pow',y,c(2.))),coupling=a('mul',x,y)))
q={'operation':'cognition.science.certified_design','objective':'Solve bounded targets for an original synthetic two-parameter mathematical response; recover a local stationary failure or establish exact-real impossibility.','sourceRoot':'original-owned-coupled-synthetic-response','program':model,'parameters':[{'name':'x','minimum':-2.,'maximum':2.},{'name':'y','minimum':-2.,'maximum':2.}],'outputs':[{'path':'/energy','scale':1.},{'path':'/coupling','scale':1.}],'qualificationInputs':[{'x':.4,'y':.8},{'x':1.1,'y':.7}],'qualificationProblems':[{'initials':[{'x':0.,'y':0.}],'targets':[1.25,.5]},{'initials':[{'x':0.,'y':0.}],'targets':[9.,0.]}],'weightedResidualTolerance':1e-7}
r=invoke(q);cases=r['actualDesignInvestigations'];assert len(cases)==2
first,second=cases
assert not first['localNativeDesignResult']['withinTargetTolerance'],first
assert first['state']=='actual-native-solver-recovered-by-exact-witness',first
assert first['exactRealProof']['exactRealFeasibleWitnessProved'] and first['actualRefinedOriginalSourceReplay']['state']=='completed'
point=first['recoveredOriginalModelInput'];x,y=point['x'],point['y'];assert abs(x*x+y*y-1.25)<1e-7 and abs(x*y-.5)<1e-7
assert second['state']=='exact-real-bounded-joint-design-infeasibility-proved' and second['exactRealProof']['exactRealBoundedInfeasibilityProved']
assert not second['binary64InfeasibilityProved']
(out/'coupled-candidate.json').write_text(json.dumps(r,indent=2))
# Original source has a variable-dependent branch; calculus deliberately
# rejects the local differentiation route. The separate exact proof recovers
# an actual original-source witness, without claiming a reusable inverse
# solver was generated from an unsupported derivative.
xp=i('x');model2=program({'op':'if','condition':{'op':'compare','operator':'ge','args':[xp,c(0.)]},'then':xp,'else':a('neg',xp)})
q2={'operation':'cognition.science.certified_design','objective':'Resolve bounded original piecewise synthetic response despite unavailable symbolic local calculus.','sourceRoot':'original-owned-piecewise-response','program':model2,'parameters':[{'name':'x','minimum':-2.,'maximum':2.}],'outputs':[{'path':'','scale':1.}],'qualificationInputs':[{'x':.4},{'x':-.8}],'qualificationProblems':[{'initials':[{'x':0.}],'targets':[1.]},{'initials':[{'x':0.}],'targets':[3.]}],'weightedResidualTolerance':1e-7}
r2=invoke(q2);assert r2['actualLocalInverseConstruction'] is None and 'variable-dependent branch' in r2['localInverseUnavailable']
p1,p2=r2['actualDesignInvestigations'];assert p1['state']=='actual-native-original-source-witness-recovered' and abs(abs(p1['recoveredOriginalModelInput']['x'])-1.)<1e-7
assert p2['state']=='exact-real-bounded-joint-design-infeasibility-proved' and not p2['binary64InfeasibilityProved']
(out/'piecewise-candidate.json').write_text(json.dumps(r2,indent=2))
report={'actualIndependentOriginalBenignModelSources':2,'actualJointTwoParameterLocalStationaryFailureRecovered':True,'actualExactIntervalWitnessAutonomouslyReusedAsNativeSolverStart':True,'actualFreshOriginalSourceJointTargetReplay':True,'actualIndependentExactRealInfeasibleObjectives':2,'actualUnsupportedDerivativeRecoveredViaSeparateExactProofAndNativeWitness':True,'actualRecoveredCoupledModelInput':point,'localFailureAloneClaimedInfeasible':False,'binary64GlobalInfeasibilityClaimed':False,'physicalExperimentExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
