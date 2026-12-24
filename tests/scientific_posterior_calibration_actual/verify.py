#!/usr/bin/env python3
"""Compare original native posterior source against independent dense integration."""
import json,sys,math,random,subprocess,pathlib
kernel,out=map(pathlib.Path,sys.argv[1:]);kernel=kernel.resolve();out.mkdir(parents=True,exist_ok=True)
grant={'steps':80000000,'primitiveWork':100000000,'memoryBytes':512<<20}
def invoke(q):
    p=subprocess.run([str(kernel),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    r=json.loads(p.stdout.splitlines()[0]);assert r['ok'],r.get('error');return r['result']
def i(name):return {'op':'input','path':'/'+name}
def v(name):return {'op':'var','name':name}
def c(n):return {'op':'const','value':n}
def a(op,*n):return {'op':'arithmetic','operator':op,'args':list(n)}
def call(name,*args):return {'op':'call','name':name,'args':list(args)}
# Original synthetic observation law only; native calibration algorithm,
# posterior and covariance are derived by Control itself.
f={'parameters':['base','gain','x'],'body':a('add',v('base'),a('mul',v('gain'),v('x')),a('mul',c(.1),a('pow',v('gain'),c(2.)),a('pow',v('x'),c(2.))))}
source={'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{'response':f},'body':call('response',i('base'),i('gain'),i('x'))}
def law(base,gain,x):return base+gain*x+.1*gain*gain*x*x
params=[{'name':'base','minimum':0.,'maximum':3.,'prior':{'kind':'uniform'}},{'name':'gain','minimum':0.,'maximum':2.,'prior':{'kind':'truncated-gaussian','mean':1.,'standardDeviation':.8}}]
cases=[]
for k,(base,gain) in enumerate([(1.1,.7),(2.,.4)]):
    rng=random.Random(44+k)
    def rows(xs,prefix):
        return [{'sourceRoot':f'original-synthetic:{k}:{prefix}:{j}','context':{'x':x},'measurements':[{'value':law(base,gain,x)+rng.gauss(0,.1),'standardDeviation':.2}]}for j,x in enumerate(xs)]
    cases.append({'observations':rows([-.8,-.4,0.,.4,.8,1.1],'construction'),'independentAssessmentMeasurements':rows([-.7,.3,1.0],'assessment')})
q={'operation':'cognition.science.posterior_calibration','objective':'Calibrate unknown coefficients of an owned synthetic growth-response simulation from independent noisy measurements and quantify conditional posterior uncertainty at unseen contexts.','sourceRoot':'original-owned-synthetic-response','program':source,'parameters':params,'outputs':[{'path':''}],'measurementNoiseAssumption':'independent-gaussian-with-reported-standard-deviation','calibrationCases':cases,'coarseGridCellsPerParameter':15,'grant':grant}
r=invoke(q);assert r['complete'],[(e['gridRefinementEvidence'],e['predictiveAdmission'],e['portablePosteriorQualification'])for e in r['calibrationEvidence']]
assert r['originalModelSourcePreserved'] and not r['originalCalibrationAlgorithmProvided'] and not r['scientificTruthEstablished']
# Independent dense midpoint grid (different resolution) computes reference
# posterior, covariance, and predictions without using generated source.
def oracle(observations,xs):
    samples=[];N=161
    for j in range(N):
        base=(j+.5)*3/N
        for k in range(N):
            gain=(k+.5)*2/N
            cost=((gain-1.)/.8)**2+sum(((law(base,gain,o['context']['x'])-o['measurements'][0]['value'])/.2)**2 for o in observations)
            samples.append((base,gain,math.exp(-.5*cost)))
    total=sum(w for _,_,w in samples);means=[sum(t[i]*t[2]for t in samples)/total for i in [0,1]]
    std=[math.sqrt(sum((t[i]-means[i])**2*t[2]for t in samples)/total)for i in [0,1]]
    covariance=sum((b-means[0])*(g-means[1])*w for b,g,w in samples)/total
    predictions=[sum(law(b,g,x)*w for b,g,w in samples)/total for x in xs]
    return means,std,covariance,predictions
checks=[]
for case,actual in zip(cases,r['calibrationEvidence']):
    xs=[m['context']['x']for m in case['independentAssessmentMeasurements']]
    means,std,cov,predict=oracle(case['observations'],xs);posterior=actual['actualFullPosterior']
    for i,name in enumerate(('base','gain')):
        m=posterior['parameterMarginals'][name];assert abs(m['mean']-means[i])<.025 and abs(m['standardDeviation']-std[i])<.025,(m,means,std)
        assert m['credibleLower']<=m['mean']<=m['credibleUpper']
    assert abs(posterior['parameterCovariance'][0][1]-cov)<.012
    assert all(abs(posterior['latentPosteriorPredictions'][i][0]['mean']-v)<.025 for i,v in enumerate(predict))
    checks.append({'independentDenseGridReferenceMeans':means,'independentDenseGridReferenceStdDev':std,'independentCovariance':cov,'independentPosteriorPredictionMeans':predict,'actualNativePosterior':posterior,'actualSourceIndependentAssessment':actual['independentPredictiveAssessment'],'actualGridRefinementEvidence':actual['gridRefinementEvidence']})
(out/'candidate.json').write_text(json.dumps(r,indent=2))
# New context, independently computed posterior latent prediction without a
# supplied target measurement; actual reuse of generated calibration source.
fresh_input={'posteriorPoints':r['prospectiveEvaluation'][0]['input']['posteriorPoints'],'predictionContexts':[{'x':1.4}]}
p=invoke({'operation':'cognition.program.run','program':r['program'],'input':fresh_input,'grant':grant})
assert p['state']=='completed';reference=oracle(cases[0]['observations'],[1.4])[3][0]
assert abs(p['result']['latentPosteriorPredictions'][0][0]['mean']-reference)<.03
overlap=json.loads(json.dumps(q));overlap['calibrationCases'][0]['independentAssessmentMeasurements'][0]['sourceRoot']=overlap['calibrationCases'][0]['observations'][0]['sourceRoot']
proc=subprocess.run([str(kernel),'--host-continuation'],input=json.dumps(overlap)+'\n',text=True,capture_output=True,check=True);assert not json.loads(proc.stdout.splitlines()[0])['ok']
report={'actualIndependentOriginalCalibrationDatasets':2,'actualOriginalCalibrationAlgorithmNotProvided':True,'actualNativeWeightedCredibleIntervalsAndCovariance':True,'actualPortablePosteriorPredictorQualified':True,'actualNativeBatchExecutionSteps':r['aggregateActualNativeSteps'],'actualNativeBatchPrimitiveWork':r['aggregateActualNativePrimitiveWork'],'actualIndependentDenseNumericalPosteriorComparisons':checks,'actualNovelPredictiveContextReuse':p['result']['latentPosteriorPredictions'][0][0],'independentNovelContextPrediction':reference,'actualConstructionAssessmentOverlapRejected':True,'latentPredictionIsActualObservation':False,'globalScientificTruthClaimed':False,'physicalExperimentExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(dict,list))}),flush=True)
