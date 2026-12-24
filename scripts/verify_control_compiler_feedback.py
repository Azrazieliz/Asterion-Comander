#!/usr/bin/env python3
"""Actual independent compilation evidence -> native source candidate ->
actual compiler and independent behavioral reassessment. No publication."""
import argparse,pathlib,json,hashlib,subprocess,tempfile,os
def sha(x):return hashlib.sha256(x).hexdigest()
def run(cmd):return subprocess.run(list(map(str,cmd)),capture_output=True,text=True)
def require(cmd):
 r=run(cmd)
 if r.returncode:raise RuntimeError('command failed '+str(cmd)+'\n'+r.stdout+r.stderr)
 return r.stdout
def materialize(root,sources):
 result=[]
 for path,source in sources.items():
  p=pathlib.PurePosixPath(path);assert not p.is_absolute() and all(x not in ('..','.')for x in p.parts)
  file=root/p;file.parent.mkdir(parents=True,exist_ok=True);file.write_text(source);result.append(file)
 return result
def compiler_request(label,sources,cp,owners,root,a):
 actual=materialize(root/'original',sources);destination=root/'original-classes';destination.mkdir(parents=True)
 cmd=[a.javac,'--release','17','-cp',cp,'-d',destination,*actual];r=run(cmd)
 assert r.returncode!=0 and r.stderr.count(': error:')>=2, (label,r.stdout,r.stderr)
 (root/'original-javac.log').write_text(r.stdout+r.stderr)
 pins={p:sha(s.encode())for p,s in sources.items()};signatures=[]
 for owner,artifact in owners:
  signature=require([a.javap,'-classpath',artifact,owner])
  signatures.append({'class':owner,'javap':signature,'signatureSha256':sha(signature.encode()),'artifactSha256':sha(pathlib.Path(artifact).read_bytes())})
 return {'operation':'cognition.engineering.repository.objective_repair','snapshot':{'repositoryId':label,'revision':sha(json.dumps(pins,sort_keys=True).encode()),'files':[{'path':p,'source':s,'sha256':pins[p]}for p,s in sources.items()]},'compilerObservation':{'compiler':'javac','compilerArtifactSha256':sha(pathlib.Path(a.javac).read_bytes()),'dependencyArtifactSha256s':sorted({x['artifactSha256']for x in signatures}),'exitCode':r.returncode,'diagnosticText':r.stderr,'diagnosticSha256':sha(r.stderr.encode()),'sourcePins':pins},'dependencySignatures':signatures,'objective':'Restore successful compilation against the actual supplied dependency interfaces without changing original application behavior.','grant':{'memoryBytes':128<<20}}
def main():
 p=argparse.ArgumentParser();p.add_argument('stage',choices=['prepare','verify']);p.add_argument('--android-draft',type=pathlib.Path,required=True);p.add_argument('--fixture',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--javac',required=True);p.add_argument('--javap',required=True);p.add_argument('--java',required=True);p.add_argument('--jar',required=True);p.add_argument('--android-jar',required=True);a=p.parse_args()
 a.out=a.out.resolve();fixture=json.loads(a.fixture.read_text());a.out.mkdir(parents=True,exist_ok=True)
 request_path=a.out/'requests.json';dependency=a.out/'independent-library.jar'
 if a.stage=='prepare':
  dep=a.out/'dependency';classes=a.out/'dependency-classes';classes.mkdir(exist_ok=True)
  library=materialize(dep,fixture['dependencySources']);require([a.javac,'--release','17','-d',classes,*library]);require([a.jar,'--create','--file',dependency,'-C',classes,'.'])
  draft=json.loads(a.android_draft.read_text());sources={f['path']:f['source']for f in draft['generatedFiles']if f['path'].endswith('.java')}
  assert all(sha(sources[f['path']].encode())==f['sha256']for f in draft['generatedFiles']if f['path'].endswith('.java'))
  requests=[compiler_request('original-generated-android-project',sources,str(pathlib.Path(a.android_jar).resolve()),[('org.json.JSONObject',str(pathlib.Path(a.android_jar).resolve()))],a.out/'android',a),compiler_request('unfamiliar-independent-java-repository',fixture['originalSources'],str(dependency),[(c,str(dependency))for c in ('catalogue.Catalogue','catalogue.Archive')],a.out/'independent',a)]
  request_path.write_text(json.dumps(requests,indent=2));print(json.dumps({'actualFailedCompilations':len(requests),'actualCompilerDiagnostics':[r['compilerObservation']['diagnosticText'].count(': error:')for r in requests],'sourceSnapshotFiles':[len(r['snapshot']['files'])for r in requests],'behaviorCasesWithheldFromNative':True}));return
 requests=json.loads(request_path.read_text());results=json.loads((a.out/'native-candidates.json').read_text());assert len(results)==len(requests)==2
 reports=[]
 for index,(q,r) in enumerate(zip(requests,results)):
  assert r['state']=='compiler-guided-source-candidate' and not r['unresolvedDiagnostics'] and not r['candidateCompilerReexecutionObserved'] and not r['publicationAuthorized'] and not r['originalSnapshotModified']
  raw={f['path']:f['source']for f in q['snapshot']['files']};changed={}
  for f in r['candidateFiles']:
   assert f['path'] in raw and sha(raw[f['path']].encode())==f['beforeSha256'] and sha(f['source'].encode())==f['sha256'];changed[f['path']]=f['source']
  assert len(changed)>=2 and len(r['sourceAdaptations'])==q['compilerObservation']['diagnosticText'].count(': error:')
  source={**raw,**changed};root=a.out/('android'if index==0 else 'independent');src=materialize(root/'candidate',source);classes=root/'candidate-classes';classes.mkdir(exist_ok=True)
  cp=str(pathlib.Path(a.android_jar).resolve())if index==0 else str(dependency)
  comp=run([a.javac,'--release','17','-cp',cp,'-d',classes,*src]);(root/'candidate-javac.log').write_text(comp.stdout+comp.stderr)
  if comp.returncode:raise RuntimeError('native candidate actual compilation failed: '+comp.stdout+comp.stderr)
  behavior=None
  if index==1:
   test=root/'IndependentBehavior.java';test.write_text(fixture['independentBehaviorSource']);require([a.javac,'--release','17','-cp',str(classes)+os.pathsep+cp,'-d',classes,test])
   behavior=require([a.java,'-cp',str(classes)+os.pathsep+cp,'IndependentBehavior']).strip();assert behavior=='6 independent behavioral checks passed'
  reports.append({'repositoryId':q['snapshot']['repositoryId'],'originalSourceFiles':len(raw),'originalCompilerDiagnostics':r['originalCompilerDiagnostics'],'nativeAdaptations':r['sourceAdaptations'],'changedSourcePins':{p:sha(s.encode())for p,s in changed.items()},'actualOriginalCompilationFailed':True,'actualNativeCandidateCompilationSucceeded':True,'independentHostBehavior':behavior,'androidDeviceExecuted':False})
 evidence={'schema':'asterion.control.compiler-feedback-repair-assessment/1','originalRequestsSha256':sha(request_path.read_bytes()),'nativeCandidatesSha256':sha((a.out/'native-candidates.json').read_bytes()),'independentFixtureSha256':sha(a.fixture.read_bytes()),'reports':reports,'actualCompilerReexecutionObserved':True,'originalSourceModified':False,'publicationAuthorized':False,'generalEngineeringQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(evidence,indent=2));print(json.dumps({'actualNativeCandidateCompilationSucceeded':len(reports),'nativeSourceAdaptations':sum(len(r['nativeAdaptations'])for r in reports),'independentBehaviorChecks':6,'androidDeviceExecuted':False}))
if __name__=='__main__':main()
