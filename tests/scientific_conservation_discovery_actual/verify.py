"""Independent synthetic coupled reaction with unknown weighted conservation.
Original noisy trajectories are the only evidence passed to native discovery.
Usage: verify.py KERNEL OUTDIR
"""
import hashlib,json,math,random,subprocess,sys
from pathlib import Path
kernel,out=map(lambda p:Path(p).resolve(),sys.argv[1:3]);out.mkdir(parents=True,exist_ok=True)
grant={'memoryBytes':768<<20,'steps':3000000}
def invoke(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
def rate(s,c):
    a=-.5*c['rate']*s['left']+.3*s['right']
    return {'left':a,'right':-2*a/3}
def advance(s,k,h):return {name:v+h*k[name]for name,v in s.items()}
def reference(initial,control,deltas):
    s=dict(initial);trace=[dict(s)]
    for dt in deltas:
        n=max(1,math.ceil(dt/.002));h=dt/n
        for _ in range(n):
            k1=rate(s,control);k2=rate(advance(s,k1,h/2),control);k3=rate(advance(s,k2,h/2),control);k4=rate(advance(s,k3,h),control)
            s={k:s[k]+h*(k1[k]+2*k2[k]+2*k3[k]+k4[k])/6 for k in s}
        trace.append(dict(s))
    return trace
def make(tag,i,initial,control,rng):
    ds=[.1]*40;trace=reference(initial,control,ds);sigma=.0008;rows=[]
    for j,s in enumerate(trace):rows.append({'time':j*.1,'state':{k:v+rng.gauss(0,sigma*.35)for k,v in s.items()},'standardDeviations':{k:sigma for k in s}})
    root='independent-synthetic-conservation-trajectory:'+hashlib.sha256(json.dumps([tag,i,rows,control],sort_keys=True).encode()).hexdigest()
    return {'id':f'{tag}-{i}','sourceRoot':root,'controls':control,'samples':rows}
rng=random.Random(9203344)
params=[({'left':3.,'right':.8},{'rate':.4}),({'left':.8,'right':2.8},{'rate':1.5}),({'left':2.2,'right':1.2},{'rate':.9}),({'left':3.5,'right':.6},{'rate':1.2}),({'left':.6,'right':3.5},{'rate':.6}),({'left':2.8,'right':.9},{'rate':1.7}),({'left':1.4,'right':2.2},{'rate':.75}),({'left':1.8,'right':1.9},{'rate':1.1}),({'left':3.2,'right':.7},{'rate':.7})]
construction=[make('construction',i,*v,rng)for i,v in enumerate(params[:7])];assessment=[make('heldout',i,*v,rng)for i,v in enumerate(params[7:])]
states=[{'name':'left','minimum':0.,'maximum':5.,'dimensions':{'mass':1}},{'name':'right','minimum':0.,'maximum':5.,'dimensions':{'mass':1}}]
controls=[{'name':'rate','minimum':.2,'maximum':2.,'dimensions':{'time':-1}}]
objective='Discover the unknown coupled reaction differential model and any source-supported conserved physical state combination from actual original observations.'
q={'operation':'cognition.science.discover_dynamics','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'states':states,'controls':controls,'timeDimension':'time','experimentDuration':1.8,'constructionTrajectories':construction,'assessmentTrajectories':assessment,'grant':grant}
r=invoke(q);assert r['ok'],r.get('error');candidate=r['result'];assert candidate['state']=='native-differential-model-and-experiment-proposed'
invariant=candidate['sourceInvariantDiscovery'];assert invariant['trajectoryDisjointSupport'] and not invariant['physicalConservationProven']
terms=[{x['state']:x['coefficient']for x in a['terms']}for a in invariant['sourceConsistentConservationCandidates']];assert {'left':2,'right':3}in terms,terms
assert candidate['invariantProjectionSelected'],candidate.get('invariantOptimization')
initial={'left':2.5,'right':1.4};control={'rate':1.25};ds=[.07,.08,.05,.09]*10
def native(program):
    r=invoke({'operation':'cognition.program.run','program':program,'input':{'initial':initial,'controls':control,'deltas':ds},'grant':grant});assert r['ok']and r['result']['state']=='completed';return r['result']['result']
actual=native(candidate['selectedNativeSimulationProgram']);baseline=native(candidate['unconstrainedBaselineSimulationProgram']);want=reference(initial,control,ds)
def drift(trace):return max(abs(2*(s['left']-trace[0]['left'])+3*(s['right']-trace[0]['right']))for s in trace)
def rmse(a,b):return math.sqrt(sum((x[k]-y[k])**2 for x,y in zip(a,b)for k in x)/(2*len(a)))
assert drift(actual)<1e-8 and drift(actual)<.1*drift(baseline),(drift(actual),drift(baseline))
assert rmse(actual,want)<.025,(rmse(actual,want),candidate['derivedVectorFields'])
assert all(max(r['predictionRmse'].values())<.025 for r in candidate['actualTrajectoryEvidence']if r['role']=='independent-assessment-trajectory')
report={'actualUnknownWeightedConservationLawDiscovered':True,'actualOriginalEquationsAndConservationCoefficientsNotProvided':True,'actualDimensionCompatibleConservationSupportedAcrossTrajectorySources':True,'actualConstrainedNativeVectorFieldSelectedByWholeTrajectoryEvidence':True,'actualFreshIndependentModelPredictionRmse':rmse(actual,want),'actualUnconstrainedInvariantDrift':drift(baseline),'actualConstrainedInvariantDrift':drift(actual),'nativeCandidate':candidate,'actualFreshIndependentReferenceStates':want,'actualNativeConstrainedStates':actual,'actualNativeUnconstrainedStates':baseline,'physicalExperimentExecuted':False,'causalClaim':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
