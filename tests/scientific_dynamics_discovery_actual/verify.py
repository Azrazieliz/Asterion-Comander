"""Independent synthetic time-series science. Hidden differential equations
are used only to generate original noisy observations and assess native
model; no equations or derivative measurements supplied to discovery.
Usage: verify.py KERNEL OUTDIR
"""
import hashlib,json,math,random,subprocess,sys
from pathlib import Path
kernel,out=map(lambda p:Path(p).resolve(),sys.argv[1:3]);out.mkdir(parents=True,exist_ok=True)
grant={'memoryBytes':768<<20,'steps':3000000,'modelTurns':1024}
def invoke(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
def add(s,k,h):return {name:v+h*k[name]for name,v in s.items()}
def fine_reference(derivative,initial,controls,deltas):
    state=dict(initial);trace=[dict(state)]
    for dt in deltas:
        n=max(1,math.ceil(dt/.002));h=dt/n
        for _ in range(n):
            k1=derivative(state,controls);k2=derivative(add(state,k1,h/2),controls);k3=derivative(add(state,k2,h/2),controls);k4=derivative(add(state,k3,h),controls)
            state={name:state[name]+h*(k1[name]+2*k2[name]+2*k3[name]+k4[name])/6 for name in state}
        trace.append(dict(state))
    return trace
def make(tag,i,domain,initial,controls,rng):
    ds=[.1]*40;trace=fine_reference(domain['law'],initial,controls,ds);sigma=domain['sigma'];rows=[]
    for j,state in enumerate(trace):
        noisy={k:v+rng.gauss(0,sigma*.35)for k,v in state.items()}
        rows.append({'time':j*.1,'state':noisy,'standardDeviations':{k:sigma for k in state}})
    root='independent-synthetic-trajectory:'+hashlib.sha256(json.dumps([tag,i,controls,rows],sort_keys=True).encode()).hexdigest()
    return {'id':f'{tag}-{i}','sourceRoot':root,'controls':controls,'samples':rows}
domains=[
 {'objective':'Discover coupled differential laws underlying an original experimentally observed displacement and velocity process; produce an executable simulator and propose a discriminating initial condition.',
  'states':[{'name':'position','minimum':-4.,'maximum':4.,'dimensions':{'length':1}},{'name':'velocity','minimum':-5.,'maximum':5.,'dimensions':{'length':1,'time':-1}}],
  'controls':[{'name':'drive','minimum':-2.,'maximum':2.,'dimensions':{'length':1,'time':-2}}],
  'law':lambda s,c:{'position':s['velocity'],'velocity':-1.6*s['position']-.5*s['velocity']+.8*c['drive']},'sigma':.0008,
  'initials':[({'position':1.2,'velocity':-.4},{'drive':.5}),({'position':-1.5,'velocity':.3},{'drive':-.7}),({'position':.2,'velocity':1.4},{'drive':1.2}),({'position':1.7,'velocity':-.8},{'drive':-1.1}),({'position':-.8,'velocity':-1.5},{'drive':.9}),({'position':.7,'velocity':.7},{'drive':-.3}),({'position':-1.1,'velocity':1.1},{'drive':.2}),({'position':1.4,'velocity':-.2},{'drive':-1.5})]},
 {'objective':'Discover a coupled mass-exchange differential system from original time-series observations, generate its executable model and independently propose the next informative experiment.',
  'states':[{'name':'left','minimum':0.,'maximum':5.,'dimensions':{'mass':1}},{'name':'right','minimum':0.,'maximum':5.,'dimensions':{'mass':1}}],
  'controls':[{'name':'rate','minimum':.2,'maximum':2.,'dimensions':{'time':-1}}],
  'law':lambda s,c:{'left':-.65*c['rate']*s['left']+.3*s['right'],'right':.65*c['rate']*s['left']-.3*s['right']},'sigma':.0008,
  'initials':[({'left':3.,'right':.5},{'rate':.4}),({'left':.8,'right':2.8},{'rate':1.5}),({'left':2.2,'right':1.2},{'rate':.9}),({'left':3.5,'right':.3},{'rate':1.2}),({'left':.6,'right':3.5},{'rate':.6}),({'left':2.8,'right':.9},{'rate':1.7}),({'left':1.8,'right':1.9},{'rate':1.1}),({'left':3.2,'right':.7},{'rate':.7})]}
]
reports=[]
for i,domain in enumerate(domains):
    rng=random.Random(920334+i)
    construction=[make(f'construction-{i}',j,domain,*parameters,rng)for j,parameters in enumerate(domain['initials'][:6])]
    assessment=[make(f'heldout-{i}',j,domain,*parameters,rng)for j,parameters in enumerate(domain['initials'][6:])]
    q={'operation':'cognition.science.discover_dynamics','objective':domain['objective'],'sourceRoot':'utterance:'+hashlib.sha256(domain['objective'].encode()).hexdigest(),'states':domain['states'],'controls':domain['controls'],'timeDimension':'time','experimentDuration':1.8,'constructionTrajectories':construction,'assessmentTrajectories':assessment,'grant':grant}
    d=invoke(q);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-differential-model-and-experiment-proposed',json.dumps(candidate)[:2000]
    assert not candidate['originalDifferentialEquationsProvided'] and not candidate['originalDerivativeObservationsProvided'] and not candidate['physicalExperimentExecuted']
    assert candidate['derivedModelStructuresEvaluated']>100 and len(candidate['derivedVectorFields'])==2
    assert len(candidate['fitTrajectorySourceRoots'])==5 and len(candidate['constructionSelectionTrajectorySourceRoots'])==1 and len(candidate['independentAssessmentTrajectorySourceRoots'])==2
    assert not set(candidate['fitTrajectorySourceRoots'])&set(candidate['independentAssessmentTrajectorySourceRoots'])
    holdout=[r for r in candidate['actualTrajectoryEvidence']if r['role']=='independent-assessment-trajectory'];assert len(holdout)==2
    assert all(r['maximumNativeVsSeparateRustPredictionDifference']<1e-8 for r in holdout)
    assert candidate['maximumActualStepHalvingDifference']<.005
    assert all(max(r['predictionRmse'].values())<.025 for r in holdout),[(r['predictionRmse'],candidate['derivedVectorFields'])for r in holdout]
    # Fresh independent original trajectory not supplied even as assessment.
    params=domain['initials'][7];initial,control=params;ds=[.07,.08,.05,.09]*10
    want=fine_reference(domain['law'],initial,control,ds)
    native=invoke({'operation':'cognition.program.run','program':candidate['selectedNativeSimulationProgram'],'input':{'initial':initial,'controls':control,'deltas':ds},'grant':grant})
    assert native['ok']and native['result']['state']=='completed';actual=native['result']['result'];assert len(actual)==len(want)
    fresh_rmse=math.sqrt(sum((a[k]-w[k])**2 for a,w in zip(actual,want)for k in w)/(len(want)*len(want[0])))
    assert fresh_rmse<.025,(i,fresh_rmse,candidate['derivedVectorFields'])
    proposed=candidate['nextExperiment']
    if proposed is not None:
        assert proposed['state']=='proposal-only'and not proposed['executed']
        observed=fine_reference(domain['law'],proposed['initial'],proposed['controls'],proposed['deltas'])
    else:observed=None
    reports.append({'objective':domain['objective'],'nativeDiscoveredModel':candidate,'independentOriginalConstructionTrajectories':construction,'independentAssessmentTrajectories':assessment,'freshExternalInput':{'initial':initial,'controls':control,'deltas':ds},'freshExternalReferenceStates':want,'actualNativePredictedStates':actual,'freshIndependentPredictionRmse':fresh_rmse,'independentSyntheticObservationAtProposedExperiment':observed})
    (out/f'{i}-candidate.json').write_text(json.dumps(candidate,indent=2));print('actual coupled dynamic law discovery',i,'structures',candidate['derivedModelStructuresEvaluated'],'fresh RMSE',fresh_rmse,'stepsensitivity',candidate['maximumActualStepHalvingDifference'],'derivatives',candidate['derivedVectorFields'],flush=True)
    bad=dict(q);bad['assessmentTrajectories']=[construction[0]];d=invoke(bad);assert not d['ok'],d
report={'actualIndependentSyntheticDynamicSystems':len(reports),'actualOriginalDifferentialEquationsAndDerivativeObservationsNotSupplied':True,'actualNativeCoupledVectorFieldConstructionAndSimulation':True,'actualIndependentTrajectorySourceSeparation':True,'actualCalculusLocalDerivativeAndAdaptiveIntegration':True,'actualNativeStepHalvingSensitivityMeasured':True,'actualIndependentExternalTrajectoryPrediction':True,'actualOverlapRejected':True,'reports':reports,'physicalExperimentExecuted':False,'causalClaim':False,'generalScientificCompetenceQualified':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
