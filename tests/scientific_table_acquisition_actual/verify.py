#!/usr/bin/env python3
"""Actual natural objective + original source CSV → scientific contract/model."""
import csv,io,json,sys,subprocess,pathlib,random,math
kernel,out=map(pathlib.Path,sys.argv[1:]);kernel=kernel.resolve();out.mkdir(parents=True,exist_ok=True)
grant={'steps':5000000,'memoryBytes':512<<20,'primitiveWork':10000000,'modelTurns':1024}
def invoke(q):
    p=subprocess.run([str(kernel),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    r=json.loads(p.stdout.splitlines()[0]);assert r['ok'],r.get('error');return r['result']
def table(headers,rows):
    b=io.StringIO();w=csv.writer(b,lineterminator='\r\n');w.writerow(headers);w.writerows(rows);return b.getvalue()
rng=random.Random(9217);rows=[];law=lambda area,distance:.2+12.5*area/(distance*distance)
for j in range(32):
    area=rng.uniform(1.,7.);distance=rng.uniform(.8,1.8);value=law(area,distance)+rng.gauss(0.,.012)
    rows.append([f'acquisition:synthetic,run-{j}',area*10000,distance*100,value,.04])
headers=['source_root','area [cm^2]','distance [cm]','emitted power [W]','emitted power standard deviation [W]']
objective='Predict emitted power from area and distance using the original measurements.'
q={'operation':'cognition.science.discover_table','objective':objective,'sourceRoot':'original-owner-objective:table','tableRoot':'original-authorized-synthetic-observations:csv','tableCsv':table(headers,rows),'rowSourcesDeclaredIndependent':True,'proposeReusableSkill':True,'grant':grant}
r=invoke(q);assert r['state']=='native-scientific-source-contract-and-discovery-completed',r
role=r['roleEvidence'];assert not role['responseSupplied'] and not role['predictorsSupplied'] and role['responseHeader']==headers[3] and role['predictorHeaders']==headers[1:3]
units={u['nativeColumn']:u for u in r['predictorUnitEvidence']}
assert math.isclose(units['area']['numericScaleToNative'],.0001) and math.isclose(units['distance']['numericScaleToNative'],.01)
assert units['area']['dimensions']=={'length':2} and units['distance']['dimensions']=={'length':1}
assert r['responseUnitEvidence']['dimensions']=={'mass':1,'length':2,'time':-3}
req=r['derivedScientificDiscoveryRequest'];construction=req['constructionMeasurements'];heldout=req['assessmentMeasurements']
assert len(construction)==24 and len(heldout)==8 and not ({v['sourceRoot']for v in construction}&{v['sourceRoot']for v in heldout})
assert all(v['sourceRoot'].startswith('acquisition:synthetic,run-')for v in construction+heldout)
skill=r['actualSourceQualifiedSkillProposal'];assert skill['state']=='source-qualified-scientific-skill-proposed' and len(skill['sourceSkillCandidate']['prospectiveEvaluation'])==8 and not skill['predictionReplayEstablishesMeasuredObservation']
(out/'source-skill-candidate.json').write_text(json.dumps(skill['sourceSkillCandidate'],indent=2))
d=r['actualScientificDiscovery'];assessed=d['independentInvestigation'];assert assessed['computationComplete'] and assessed['assessment']['measurementsProcessed']==8
native_model_id=max(assessed['assessment']['posterior'],key=lambda x:x['probability'])['hypothesis']
model=next(m for m in d['derivedHypotheses']if m['id']==native_model_id)
errors=[]
for m in heldout:
    prediction=invoke({'operation':'cognition.program.run','program':model['program'],'input':m['input'],'grant':grant});assert prediction['state']=='completed'
    independent=law(m['input']['area'],m['input']['distance']);errors.append(prediction['result']-independent)
rmse=math.sqrt(sum(e*e for e in errors)/len(errors));assert rmse<.1,(rmse,model)
(out/'candidate.json').write_text(json.dumps(r,indent=2))
# Correlated source roots and ambiguous objective never acquire a model.
dup=[list(row)for row in rows];dup[1][0]=dup[0][0]
bad=invoke({**q,'tableCsv':table(headers,dup),'contractOnly':True});assert bad['state']=='scientific-source-contract-unresolved'
amb=invoke({**q,'objective':'Study the relationship between emitted power and area and distance.','contractOnly':True});assert amb['state']=='scientific-source-contract-unresolved' and not amb['scientificHypothesisExecuted']
negated=invoke({**q,'objective':'Predict emitted power from area but not distance.','contractOnly':True});assert negated['state']=='scientific-source-contract-unresolved' and not negated['scientificHypothesisExecuted']
missing=invoke({**q,'tableCsv':table(headers[:-1],[row[:-1]for row in rows]),'contractOnly':True});assert missing['state']=='scientific-source-contract-unresolved' and 'deviations absent' in missing['unresolvedReason']
# Exact repeat measurements permit construction-only empirical variation,
# not a fabricated instrument accuracy or an independently measured sigma.
rep=[]
for j in range(5):
    for k in range(4):rep.append([f'independent-repeat:{j}:{k}',1.+j,2.+j*.4+[-.08,.04,.12,-.03][k]])
r2=invoke({**q,'objective':'Model response from flow.','sourceRoot':'original-owner-objective:replicates','tableRoot':'original-repeat-table','tableCsv':table(['source_root','flow [L]','response [1]'],rep),'contractOnly':True})
assert r2['state']=='native-scientific-source-contract-acquired' and 'pooled within-identical-input construction replicate' in r2['uncertaintyBasis']
assert all(x['standardDeviation']>0 for x in r2['derivedScientificDiscoveryRequest']['constructionMeasurements'])
# A separate source-bound language role trace can be accepted only if its
# exact byte spans ground to original source headers, not blindly trusted.
objective2='Given area and distance, investigate emitted power.'
def span(word):
    start=objective2.index(word);return {'startByte':start,'endByte':start+len(word)}
trace={'sourceRoot':'original-owner-objective:trace','originalText':objective2,'responseSpan':span('emitted power'),'predictorSpans':[span('area'),span('distance')]}
r3=invoke({**q,'objective':objective2,'sourceRoot':trace['sourceRoot'],'objectiveRoleEvidence':trace,'contractOnly':True})
assert r3['state']=='native-scientific-source-contract-acquired' and r3['roleEvidence']['suppliedRoleTraceEvidence']['reportedRoleInterpretationNotReauthenticated']
report={'actualOriginalNumericTableRows':len(rows),'actualOriginalResponseAndPredictorRolesInferredFromObjectiveHeaderMentions':True,'actualKnownSourceUnitsDerivedAndNumericValuesConverted':True,'actualIndependentDeclaredAcquisitionSourcesPartitioned':True,'actualOriginalConstructionSources':len(construction),'actualReservedIndependentAssessmentSources':len(heldout),'actualNativeHypothesisAndExperimentDerived':True,'actualHeldoutNumericalPredictionRmseAgainstIndependentSimulationLaw':rmse,'actualDuplicateAcquisitionSourceRejected':True,'actualNaturalTableSourceSkillProposalReplayed':True,'actualNegatedRoleScopeRemainedUnresolved':True,'actualAmbiguousResponseRoleUnresolved':True,'actualMissingUnsupportedUncertaintyUnresolved':True,'actualEmpiricalConstructionOnlyReplicateScaleDerived':True,'actualSuppliedLanguageTraceSourceSpansVerifiedNotReauthenticated':True,'physicalExperimentExecuted':False,'causalClaim':False,'unrestrictedNaturalLanguageUnderstandingClaimed':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
