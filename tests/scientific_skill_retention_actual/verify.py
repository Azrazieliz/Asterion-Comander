#!/usr/bin/env python3
"""Replay source-qualified scientific candidates without equating predictions and observations."""
import json,sys,subprocess,pathlib
kernel,out,static_dir,dynamic_dir,derivative_dir=map(pathlib.Path,sys.argv[1:]);kernel=kernel.resolve();out.mkdir(parents=True,exist_ok=True)
grant={'steps':5000000,'memoryBytes':256<<20,'modelTurns':1024}
def invoke(q,good=True):
    p=subprocess.run([str(kernel),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    r=json.loads(p.stdout.splitlines()[0])
    assert bool(r['ok'])==good,(q['operation'],r.get('error'))
    return r['result'] if good else r
def read(directory,filename='assessment.json'):return json.loads((directory/filename).read_text())
def retain(q):
    r=invoke({'operation':'cognition.science.retain_model','grant':grant,**q})
    assert r['state']=='source-qualified-scientific-skill-proposed',r['scientificPredictiveQualification']['metrics'] if 'metrics' in r['scientificPredictiveQualification'] else r
    s=r['sourceSkillCandidate'];assert s['complete'] and not s['objectiveComplete'] and s['sourceExamplesAreExecutablePredictions'] and not s['publicationAuthorized']
    assert all(x['matched'] and x['evidenceKind']=='source-executable-prediction-replay' for x in s['prospectiveEvaluation'])
    assert not r['predictionReplayEstablishesMeasuredObservation'] and not r['causalClaim']
    return r
static=read(static_dir)['reports'][0];discovery=read(static_dir,'0-candidate.json')
measurements=[static['independentlySimulatedNewMeasurement'],*static['independentHeldoutObservations']]
s=invoke({'operation':'cognition.science.extend','checkpoint':discovery['independentInvestigation']['checkpoint'],'measurements':measurements,'experiments':[]})
for _ in range(32):
    s=invoke({'operation':'cognition.science.resume','checkpoint':s['checkpoint'],'grant':grant})
    if s['computationComplete']:break
assert s['computationComplete']
r=retain({'kind':'static-hypothesis','discovery':discovery,'assessmentCheckpoint':s['checkpoint']})
assert len(r['sourceSkillCandidate']['prospectiveEvaluation'])==len(measurements)
assert r['scientificPredictiveQualification']['predictiveAdmissionPassed']
(out/'static-candidate.json').write_text(json.dumps(r['sourceSkillCandidate'],indent=2))
# Adversarial model modification can't reuse the independent checkpoint.
tampered=json.loads(json.dumps(discovery));selected=r['scientificPredictiveQualification']['selectedHypothesis']
next(m for m in tampered['derivedHypotheses'] if m['id']==selected)['program']['body']={'op':'const','value':999}
invoke({'operation':'cognition.science.retain_model','kind':'static-hypothesis','discovery':tampered,'assessmentCheckpoint':s['checkpoint'],'grant':grant},False)
dynamic=read(dynamic_dir)['reports'][0];q={'kind':'dynamic-simulator','discovery':dynamic['nativeDiscoveredModel'],'assessmentTrajectories':dynamic['independentAssessmentTrajectories']}
dr=retain(q)
assert dr['scientificPredictiveQualification']['initialObservationExcludedFromResiduals']
(out/'dynamic-candidate.json').write_text(json.dumps(dr['sourceSkillCandidate'],indent=2))
# Deliberately nonmatching observations reject admission, not execution.
incorrect=json.loads(json.dumps(q));incorrect['assessmentTrajectories'][0]['samples'][2]['state']['position']+=.1
rejected=invoke({'operation':'cognition.science.retain_model','grant':grant,**incorrect})
assert rejected['state']=='unqualified-scientific-source-retained-as-hypothesis' and rejected['sourceSkillCandidate'] is None
overlap=json.loads(json.dumps(q));overlap['assessmentTrajectories'][0]['sourceRoot']=q['discovery']['fitTrajectorySourceRoots'][0]
invoke({'operation':'cognition.science.retain_model','grant':grant,**overlap},False)
derivative=read(derivative_dir)['candidate'];der=retain({'kind':'symbolic-derivative','derivative':derivative})
assert not der['scientificPredictiveQualification']['priorPerturbationVerificationRepeated']
(out/'derivative-candidate.json').write_text(json.dumps(der['sourceSkillCandidate'],indent=2))
report={'actualScientificSourceProgramsReplayed':3,'actualStaticModelIndependentMeasurementSources':len(measurements),'actualDynamicIndependentTrajectorySources':len(q['assessmentTrajectories']),'actualSymbolicPriorPerturbationChecksRetained':der['scientificPredictiveQualification']['priorSourceNumericalPerturbationComparisons'],'actualTamperedOriginalModelRejected':True,'actualConstructionMeasurementOverlapRejected':True,'actualBadPredictiveModelAdmissionRejected':True,'predictionReplayEstablishesMeasuredObservation':False,'physicalExperimentExecuted':False,'globalScientificTruthClaimed':False,'externalEffectsAuthorized':False,'staticQualifiedSource':r,'dynamicQualifiedSource':dr,'derivativeQualifiedSource':der}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,dict)}),flush=True)
