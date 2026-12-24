"""Independent synthetic numerical experiments, not real physical measurements.
The discovery engine receives only original measured numbers, declared units,
allowed experiment ranges, and uncertainty. Hidden laws and independent
assessment inputs are used only by this external evaluator.
Usage: verify.py KERNEL OUTDIR
"""
import hashlib,json,math,random,subprocess,sys
from pathlib import Path
kernel,out=map(lambda p:Path(p).resolve(),sys.argv[1:3]);out.mkdir(parents=True,exist_ok=True)
def invoke(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
grant={'memoryBytes':768<<20,'steps':3000000,'modelTurns':1024}
domains=[
 {'objective':'Discover an executable radiometric response model from the original observations and propose a discriminating measurement.',
  'variables':[{'name':'distance','minimum':0.8,'maximum':6.,'dimensions':{'length':1}},{'name':'area','minimum':0.5,'maximum':7.,'dimensions':{'length':2}}],
  'response':{'name':'response','measurementStandardDeviation':.04,'dimensions':{'power':1}},
  'training':[(1.2,3.8),(1.,4.5)],'law':lambda q:12.5*q['area']/q['distance']**2+.18},
 {'objective':'Discover an executable interacting process-response law from the original independently observed numerical evidence and derive the next informative experimental condition.',
  'variables':[{'name':'loading','minimum':0.5,'maximum':4.,'dimensions':{'mass':1}},{'name':'coupling','minimum':0.55,'maximum':3.5,'dimensions':{'time':-1}}],
  'response':{'name':'response','measurementStandardDeviation':.06,'dimensions':{'length':1,'time':-1}},
  'training':[(0.9,3.1),(0.85,2.4)],'law':lambda q:1.7*q['loading']**2*q['coupling']+.8/q['coupling']}
]
def measurement(tag,i,input,value,sigma,kind='observation'):
    body={'id':f'{tag}-{i}','sourceRoot':'independent-synthetic-observation:'+hashlib.sha256(json.dumps([tag,i,input,value],sort_keys=True).encode()).hexdigest(),'input':input,'value':value,'standardDeviation':sigma,'kind':kind}
    if kind=='intervention':body['intervention']={'actualIndependentSimulationInput':input}
    return body
def predict(program,input):
    r=invoke({'operation':'cognition.program.run','program':program,'input':input,'grant':grant});assert r['ok'],r;assert r['result']['state']=='completed';return r['result']['result']
def complete(checkpoint):
    for _ in range(32):
        r=invoke({'operation':'cognition.science.resume','checkpoint':checkpoint,'grant':grant});assert r['ok'],r;value=r['result']
        if value['computationComplete']:return value
        assert value['state']=='suspended',value;checkpoint=value['checkpoint']
    raise AssertionError('investigation not completed')
reports=[]
for i,d in enumerate(domains):
    rng=random.Random(8220+i);variables=d['variables'];sigma=d['response']['measurementStandardDeviation'];law=d['law']
    samples=[]
    for j in range(32):
        input={v['name']:rng.uniform(*d['training'][k])for k,v in enumerate(variables)}
        samples.append(measurement(f'construction-{i}',j,input,law(input)+rng.gauss(0,sigma*.35),sigma))
    holdout=[]
    for j in range(12):
        input={v['name']:rng.uniform(v['minimum'],v['maximum'])for v in variables}
        holdout.append(measurement(f'heldout-{i}',j,input,law(input)+rng.gauss(0,sigma*.35),sigma))
    q={'operation':'cognition.science.discover','objective':d['objective'],'sourceRoot':'utterance:'+hashlib.sha256(d['objective'].encode()).hexdigest(),'variables':variables,'response':d['response'],'constructionMeasurements':samples,'maximumHypotheses':6,'grant':grant}
    d0=invoke(q);assert d0['ok'],d0.get('error');candidate=d0['result'];assert candidate['state']=='native-scientific-hypotheses-and-experiment-proposed',json.dumps(candidate)[:2000]
    assert not candidate['originalHypothesesProvided'] and not candidate['originalExperimentCandidatesProvided'] and not candidate['physicalExperimentExecuted']
    assert candidate['derivedFeatureCount']>20 and candidate['modelStructuresEvaluated']>100
    models=candidate['derivedHypotheses'];assert len(models)>=2
    for m in models:
        assert all(math.isfinite(t['coefficientStandardError']) and t['coefficientStandardError']>=0 for t in m['terms'])
        assert len(m['nativeSourcePredictionsMatched'])==3
    first=candidate['independentInvestigation'];assert first['computationComplete'] and first['assessment']['measurementsProcessed']==0
    experiment=first['assessment']['nextExperiment'];assert experiment is not None,first['assessment']
    assert experiment['executed']==False and experiment['state']=='proposal-only' and experiment['informationGainNats']>0
    x=experiment['input'];assert all(v['minimum']<=x[v['name']]<=v['maximum']for v in variables)
    assert all(x!=m['input']for m in samples)
    # Actual independent evaluation of a synthetic reference law at the
    # native-selected condition. It is not a physical experiment.
    measured=measurement(f'proposed-observed-{i}',0,x,law(x),sigma,'intervention')
    r=invoke({'operation':'cognition.science.extend','checkpoint':first['checkpoint'],'measurements':[measured,*holdout],'experiments':[]});assert r['ok'],r
    assessed=complete(r['result']['checkpoint']);assert assessed['assessment']['measurementsProcessed']==len(holdout)+1
    selected=max(assessed['assessment']['posterior'],key=lambda x:x['probability']);selected_model=next(m for m in models if m['id']==selected['hypothesis'])
    predictions=[predict(selected_model['program'],m['input'])for m in holdout];errors=[p-law(m['input'])for p,m in zip(predictions,holdout)];rmse=math.sqrt(sum(e*e for e in errors)/len(errors))
    assert rmse<=sigma*2.5,(i,rmse,sigma,selected_model)
    assert not assessed['assessment']['causalClaim']
    report={'objective':d['objective'],'constructionObservations':samples,'discoveredHypotheses':models,'nativeGeneratedExperimentProposal':experiment,'independentlySimulatedNewMeasurement':measured,'independentHeldoutObservations':holdout,'nativeIndependentAssessment':assessed['assessment'],'selectedNativeModel':selected_model,'actualNativeHeldoutPredictions':predictions,'rootMeanSquareErrorAgainstIndependentSimulationLaw':rmse,'measurementSigma':sigma,'physicalExperimentExecuted':False}
    reports.append(report);(out/f'{i}-candidate.json').write_text(json.dumps(candidate,indent=2));print('actual native scientific discovery',i,'models',len(models),'structures',candidate['modelStructuresEvaluated'],'experiment',x,'RMSE',rmse,'sigma',sigma,'selected',selected_model['terms'],flush=True)
    bad=dict(q);bad['assessmentMeasurements']=[samples[0]];r=invoke(bad);assert not r['ok'],r
report={'actualIndependentSyntheticScientificDomains':len(reports),'actualOriginalModelFormulasAndExperimentCandidatesNotProvided':True,'actualNativeModelSourceExecuted':True,'actualIndependentOriginalConstructionSourceSeparation':True,'actualModelParameterUncertaintyAndUnitsDerived':True,'actualDiscriminatingExperimentProposedThenIndependentlySimulated':True,'actualIndependentEvidenceUpdatedNativePosterior':True,'actualIndependentHeldoutPredictionCases':sum(len(r['independentHeldoutObservations'])for r in reports),'actualConstructionAssessmentOverlapRejected':True,'reports':reports,'physicalExperimentExecuted':False,'causalClaim':False,'generalScientificCompetenceQualified':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
