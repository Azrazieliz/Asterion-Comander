"""Self-learning directly from Control's own earlier actual native repairs.
Prepare: two distinct original multi-file repositories; no repaired originals,
function target or test labels are supplied. Native independently discovers
and repairs each from natural public behavior requirements. A separate
reference implementation gives actual generated comparator evidence and real
JVM checks. Learn: reconstruct exact prior source changes from the native
repair receipts, re-link and execute before/after evidence, acquire a reusable
rule; then transfer it into a distinct original source project.
Usage: repair_learning.py KERNEL JDK_BIN OUT prepare|learn|both|direct
"""
import json,pathlib,subprocess,sys,hashlib
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve();OUT.mkdir(parents=True,exist_ok=True);mode=sys.argv[4] if len(sys.argv)>4 else 'both'
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
GRANT={'memoryBytes':768<<20,'steps':200000,'primitiveWork':20000000,'maxProbes':128}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(package,n,names,method):
 params=', '.join('boolean '+arg for arg in names);args=', '.join(names);a,b=names[-2:]
 files={package+'/Dependency.java':f'package {package};\npublic class Dependency {{public static boolean ready({params}) {{return {a} || {b};}}}}\n',package+'/Workflow.java':f'package {package};\npublic class Workflow {{public static boolean {method}({params}) {{return Dependency.ready({args});}}}}\n',package+'/Retained.java':f'package {package};\npublic class Retained {{public static boolean originalFlag(boolean observed) {{return observed;}}}}\n'}
 obj=f'When {a} is false, {method} must return false. When {b} is false, {method} must return false. When {a} is true and {b} is true, {method} must return true.'
 snapshot={'repositoryId':'fixture/'+package,'revision':'independent-original-unrepaired','files':[{'path':p,'source':v} for p,v in files.items()]}
 entry={'language':'java','path':package+'/Workflow.java','type':package+'.Workflow','symbol':method,'parameterTypes':['boolean']*n}
 return files,obj,snapshot,entry

def reference(package,n,names,method):
 p=package+'reference';params=', '.join('boolean '+arg for arg in names);a,b=names[-2:]
 files={p+'/Reference.java':f'package {p};\npublic class Reference {{public static boolean {method}({params}) {{if(!{a}){{return false;}}else{{if(!{b}){{return false;}}else{{return true;}}}}}}}}\n'}
 snapshot={'repositoryId':'independent-reference/'+p,'revision':'separately-authored-original','files':[{'path':path,'source':v} for path,v in files.items()]}
 entry={'language':'java','path':p+'/Reference.java','type':p+'.Reference','symbol':method,'parameterTypes':['boolean']*n}
 return files,snapshot,entry

def native_repair(snapshot,obj):
 q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':obj,'grant':GRANT}
 for i in range(600):
  r=invoke(q)
  if r['complete']==True:break
  q['checkpoint']=r['checkpoint']
  if i%50==0:print('repair native progress',i,r.get('progress'),flush=True)
 assert r['state']=='objective-derived-isolated-repair-proposed' and not r['ownerSuppliedEntryPoints'],r;return r

def verify_host(root,files,ref_files,candidate,cases,package,method,names):
 actual={};changed=[];target=package+'/Dependency.java';assert candidate['sourcePath']==target and candidate['interproceduralExactHelperEdit'] and candidate['actualCallerRelinkAlphaEquivalent']
 assert candidate['beforeSha256']==hashlib.sha256(files[target].encode()).hexdigest()
 assert candidate['replacementSource']==files[target].replace(f'{names[-2]} || {names[-1]}',f'{names[-2]} && {names[-1]}')
 for mode in ('baseline','repaired'):
  src=root/mode;src.mkdir(parents=True,exist_ok=True)
  for path,body in {**files,**ref_files}.items():
   p=src/path;p.parent.mkdir(exist_ok=True);p.write_text(candidate['replacementSource'] if mode=='repaired' and path==target else body)
  lines=[]
  for row in cases:
   args=', '.join(str(row['input'][name]).lower() for name in names);lines.append(f'    System.out.println(Workflow.{method}({args})+":"+Reference.{method}({args}));')
  (src/'Independent.java').write_text(f'import {package}.*; import {package}reference.*; public class Independent {{ public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n')
  subprocess.run([JDK/'javac','-d',src,*sorted((src/package).glob('*.java')),*sorted((src/(package+'reference')).glob('*.java')),src/'Independent.java'],check=True)
  actual[mode]=subprocess.check_output([JDK/'java','-cp',src,'Independent'],text=True).splitlines();assert len(actual[mode])==len(cases)
  for row,val in zip(cases,actual[mode],strict=True):
   observed,expected=val.split(':');assert expected==str(row['expected']).lower();
   if mode=='repaired':assert observed==expected
 changed=[path for path in files if (root/'baseline'/path).read_bytes()!=(root/'repaired'/path).read_bytes()];assert changed==[target] and any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);return actual

def prepare():
 examples=[];host=[]
 for package,names,method in [('repairdelivery',['addressVerified','carrierAvailable'],'canDispatch'),('repairarchive',['preview','consent','storageReady'],'canArchive')]:
  files,obj,snapshot,entry=source(package,len(names),names,method);ref_files,rs,re=reference(package,len(names),names,method)
  root='native-repair-experience:'+package;reference_root='independent-reference:'+package
  evidence=invoke({'operation':'cognition.engineering.transfer.reference','targetSnapshot':snapshot,'targetEntry':entry,'referenceSnapshot':rs,'referenceEntry':re,'targetSourceRoot':root,'referenceSourceRoot':reference_root,'grant':GRANT})
  assert evidence['state']=='native-generated-source-disjoint-reference-evidence',evidence
  receipt=native_repair(snapshot,obj);candidate=receipt['candidate'];cases=evidence['selectionCases']+evidence['evaluationCases']
  actual=verify_host(OUT/package,files,ref_files,candidate,cases,package,method,names)
  assert candidate['originalPublicEntry']['symbol']==entry['symbol'];examples.append({'sourceRoot':root,'snapshot':snapshot,'entry':entry,'repairReceipt':receipt,'referenceEvidence':evidence});host.append({'sourceRoot':root,'caseCount':len(cases),'actualJvmExecutions':actual,'sourcePath':candidate['sourcePath'],'nativeCandidateFoundWithoutEntryPoints':True});print(package,'Control repaired own original source and validated',len(cases),'independent reference inputs on real JVM',flush=True)
 (OUT/'prepared.json').write_text(json.dumps({'examples':examples,'actualSourceRepairHostValidation':host},indent=2));return examples

def learn():
 prepared=json.loads((OUT/'prepared.json').read_text());result=invoke({'operation':'cognition.engineering.transfer.learn_repository_repairs','examples':prepared['examples'],'grant':GRANT});(OUT/'learned.json').write_text(json.dumps(result,indent=2));assert result['state']=='candidate-transfer-rule-acquired' and not result['activationAuthorized'] and len(result['sourceRepairs'])==2,result
 assert result['rule']['body']['holeCount']>=2 and result['actualTransferAcquisition']['crossProjectBehavioralEvidence'];print('Native learned transferable structural rule from its own prior exact source repairs',result['rule']['digest'],flush=True)
 # Newly unfamiliar public source goal; neither code nor evaluation inputs
 # were present in acquisition. Native builds independently sourced evidence
 # before using its acquired rule to reconstruct exact original source.
 package='repairhandoff';names=['trace','cached','manifestValid','handoffReady'];method='canHandoff'
 files,obj,snapshot,entry=source(package,len(names),names,method);ref_files,rs,re=reference(package,len(names),names,method)
 root='native-learned-transfer:'+package;reference_root='independent-reference:'+package
 evidence=invoke({'operation':'cognition.engineering.transfer.reference','targetSnapshot':snapshot,'targetEntry':entry,'referenceSnapshot':rs,'referenceEntry':re,'targetSourceRoot':root,'referenceSourceRoot':reference_root,'grant':GRANT});assert evidence['state']=='native-generated-source-disjoint-reference-evidence'
 r=invoke({'operation':'cognition.engineering.transfer.repository','rule':result['rule'],'snapshot':snapshot,'entry':entry,'targetSourceRoot':root,'selectionCases':evidence['selectionCases'],'evaluationCases':evidence['evaluationCases'],'grant':GRANT});assert r['state']=='learned-repository-transfer-source-proposed',r
 cases=evidence['selectionCases']+evidence['evaluationCases'];actual=verify_host(OUT/package,files,ref_files,r['candidate'],cases,package,method,names)
 (OUT/'assessment.json').write_text(json.dumps({'actualPriorOwnRepairsHostValidation':prepared['actualSourceRepairHostValidation'],'actualAcquiredRule':result,'actualNewTargetReferenceEvidence':evidence,'actualNewTargetTransfer':r,'actualIndependentJvmExecutions':actual,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Learned own prior repair experience transferred to distinct original repository and matched all',len(cases),'reference-generated cases in real JVM',flush=True)
def direct():
 learned=json.loads((OUT/'learned.json').read_text());assert learned['state']=='candidate-transfer-rule-acquired'
 package='repairaudit';names=['preview','background','documentReady','integrityVerified'];method='canProcess'
 files,obj,snapshot,entry=source(package,len(names),names,method);ref_files,rs,re=reference(package,len(names),names,method)
 root='native-learned-direct-transfer:'+package;reference_root='independent-reference:'+package
 # This call supplies neither a case, output label nor repair target. The
 # native operation itself generates and partitions source-reference cases,
 # transfers its own learned earlier repair, emits source and relinks.
 r=invoke({'operation':'cognition.engineering.transfer.repository','rule':learned['rule'],'snapshot':snapshot,'entry':entry,'targetSourceRoot':root,'referenceSnapshot':rs,'referenceEntry':re,'referenceSourceRoot':reference_root,'grant':GRANT})
 assert r['state']=='learned-repository-transfer-source-proposed' and r['referenceEvidence']['state']=='native-generated-source-disjoint-reference-evidence',r
 evidence=r['referenceEvidence'];cases=evidence['selectionCases']+evidence['evaluationCases'];assert len(cases)==16 and len(r['actualSourceReproduction'])==8
 actual=verify_host(OUT/package,files,ref_files,r['candidate'],cases,package,method,names)
 (OUT/'direct-assessment.json').write_text(json.dumps({'actualDirectTransfer':r,'actualIndependentJvmExecutions':actual,'originalSnapshotModified':False,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Single native operation generated independent reference inputs/outputs, transferred own learned prior repair and compiled exact source patch, 16 checks verified.',flush=True)
if mode in ('prepare','both'):prepare()
if mode in ('learn','both'):learn()
if mode=='direct':direct()
P.stdin.close();P.wait()
