#!/usr/bin/env python3
"""Independent graph/UI and APK assessment of original generated source."""
import argparse,pathlib,json,subprocess,sys,hashlib
def sha(x):return hashlib.sha256(x).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('work',type=pathlib.Path);p.add_argument('fixture',type=pathlib.Path);p.add_argument('--javac',required=True);p.add_argument('--java',required=True);p.add_argument('--android-jar',required=True);p.add_argument('--aapt2',required=True);p.add_argument('--r8-jar',required=True);p.add_argument('--out',required=True,type=pathlib.Path);a=p.parse_args()
 work=json.loads(a.work.read_bytes());fixture=json.loads(a.fixture.read_bytes());reports=[];a.out.mkdir(parents=True,exist_ok=True)
 assert len(work['interfaces'])==len(fixture['cases'])==len(work['mechanisms'])
 for draft in work['interfaces']:
  plan=draft['interfacePlan'];entity=plan['entity'];case=next(x for x in fixture['cases']if x['entity']==entity);original=next(x for x in work['mechanisms']if x['mechanismDigest']==draft['originalMechanismDigest'])
  assert draft['originalObjective']==original['originalObjective'] and plan['originalMechanismDigest']==original['mechanismDigest']
  assert plan['createAction']['event']==case['createEvent']
  assert [s['state']for s in plan['stateViews']]==case['stateOrder']
  assert {s['state']:[a['binding']for a in s['actions']]for s in plan['stateViews']}==case['actions']
  assert [s['state']for s in plan['stateViews']if s['progress']=='observed-indeterminate']==[case['activeState']]
  assert [(f['id'],f['kind'])for f in plan['inputControls']]==[('source_url','http-address'),('destination_file','local-filename')]
  assert plan['background']['networkStartsOnlyAfterExplicitAction'] and plan['background']['recoverExplicit'] and not draft['externalEffectsAuthorized'] and not draft['publicationAuthorized']
  for f in original['generatedFiles']:
   if f['language'].startswith('java'):
    platform=next(x for x in draft['generatedFiles']if x['path'].endswith('/'+f['path']))
    assert platform['source']=='package '+draft['namespace']+';\n'+f['source']
  file=a.out/(entity+'.json');file.write_text(json.dumps(draft));apk=a.out/(entity+'.apk');report=a.out/(entity+'-apk.json')
  command=[sys.executable,str(pathlib.Path(__file__).with_name('verify_control_generated_system_apk.py')), str(file),'--javac',a.javac,'--java',a.java,'--android-jar',a.android_jar,'--aapt2',a.aapt2,'--r8-jar',a.r8_jar,'--apk',str(apk),'--report',str(report)]
  result=subprocess.run(command,capture_output=True,text=True);(a.out/(entity+'-apk.log')).write_text(result.stdout+result.stderr)
  if result.returncode:raise RuntimeError('Actual native-generated Android APK compile failed for '+entity+': '+result.stdout[-3000:]+result.stderr[-1000:])
  reports.append({'entity':entity,'originalObjective':draft['originalObjective'],'originalMechanismDigest':draft['originalMechanismDigest'],'actualInterfacePlan':plan,'independentGraphAndInteractionChecksPassed':True,'exactOriginalJavaMechanismPackageProjection':True,'apkAssessment':json.loads(report.read_text())})
 summary={'schema':'asterion.control.original-lifecycle-android-interface-assessment/1','originalNativeWorkSha256':sha(a.work.read_bytes()),'independentInterfaceFixtureSha256':sha(a.fixture.read_bytes()),'reports':reports,'actualAndroidApkAssembly':True,'actualDeviceExecution':False,'actualRenderObserved':False,'userFacingQualityEstablished':False,'generalEngineeringQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(summary,indent=2,sort_keys=True));print(json.dumps({'compiledUnsignedApks':len(reports),'independentGraphAndInteractionChecksPassed':True,'androidDeviceExecuted':False,'actualRenderObserved':False}))
if __name__=='__main__':main()
