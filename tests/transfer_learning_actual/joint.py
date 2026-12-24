"""Acquire a jointly needed mechanism that cannot be qualified as independent
causal rules. Separate original source corrections exhibit overlapping effects;
full repair and all leave-one-out observations qualify an inseparable bundle.
Native transfers only complete joint constructions to a fresh original source
workflow, generates comparator labels from independent original reference, and
exact source/JVM validation verifies all cases. Usage: KERNEL JDK_BIN OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':128,'maxTransferCandidates':128}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(pkg,names,shift=False,corrected=False):
 trace,a,b,c,d=names;decl=f'boolean {trace},' if shift else '';prefix=f'{trace},' if shift else '';params=', '.join(f'boolean {n}' for n in names)
 return {pkg+'/Approval.java':f'package {pkg}; public class Approval {{public static boolean all({decl}boolean {a},boolean {b}) {{return {a} {"&&" if corrected else "||"} {b};}}}}\n',pkg+'/Route.java':f'package {pkg}; public class Route {{public static boolean exclusive({decl}boolean {c},boolean {d}) {{return {c} {"!=" if corrected else "||"} {d};}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static boolean eligible({params}) {{return Approval.all({prefix}{a},{b}) && Route.exclusive({prefix}{c},{d});}}}}\n'}
def reference(pkg,names):
 refpkg=pkg+'reference';trace,a,b,c,d=names;params=', '.join(f'boolean {n}' for n in names)
 return {refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static boolean eligible({params}) {{if(!{a}){{return false;}}else{{if(!{b}){{return false;}}else{{if({c}){{return !{d};}}else{{return {d};}}}}}}}}}}\n'}
def snapshot(pkg,rev,files):return {'repositoryId':'fixture/'+pkg,'revision':rev,'files':[{'path':p,'source':v} for p,v in files.items()]}
def entry(owner):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'eligible','parameterTypes':['boolean']*5}
def example(pkg,names,shift):return {'sourceRoot':'original-joint-training:'+pkg,'originalSnapshot':snapshot(pkg,'original',source(pkg,names,shift)),'correctedSnapshot':snapshot(pkg,'corrected',source(pkg,names,shift,True)),'entry':entry(pkg+'.Workflow'),'referenceSnapshot':snapshot(pkg+'reference','independent-reference',reference(pkg,names)),'referenceEntry':entry(pkg+'reference.Reference'),'referenceSourceRoot':'independent-reference:'+pkg}
def host(pkg,names,files,corrected,ref,cases):
 actual={}
 for mode,sources in [('baseline',files),('repaired',corrected)]:
  root=OUT/pkg/mode;root.mkdir(parents=True,exist_ok=True)
  for p,s in {**sources,**ref}.items():
   f=root/p;f.parent.mkdir(exist_ok=True);f.write_text(s)
  lines=[]
  for row in cases:
   args=', '.join(str(row['input'][n]).lower() for n in names);lines.append(f'System.out.println(Workflow.eligible({args})+":"+Reference.eligible({args}));')
  (root/'Independent.java').write_text(f'import {pkg}.*; import {pkg}reference.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',root,*sorted((root/pkg).glob('*.java')),*sorted((root/(pkg+'reference')).glob('*.java')),root/'Independent.java'],check=True)
  actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines()
  for row,line in zip(cases,actual[mode],strict=True):
   observed,expected=line.split(':');assert expected==str(row['expected']).lower()
   if mode=='repaired':assert observed==expected
 assert len(actual['baseline'])==len(cases) and any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);return actual
training=[('jointwarehouse',['audit','authorized','paid','road','rail'],False),('jointstorage',['trace','verified','consent','disk','cloud'],True)]
q={'operation':'cognition.engineering.transfer.learn_joint_source_pairs','examples':[example(p,n,s) for p,n,s in training],'grant':GRANT};r=invoke(q);(OUT/'acquired.json').write_text(json.dumps(r,indent=2));assert r['state']=='candidate-joint-source-mechanism-acquired',r['state'];b=r['bundle']['body'];assert len(b['components'])==2 and b['interactionActuallyObserved'] and b['allComponentsNecessaryInEachObservedFullCorrection'] and not b['independentComponentRulesQualified'];assert all(not x['component']['independentRuleQualified'] and x['component']['body']['holeCount']>=2 for x in b['components'])
actual_training=[]
for (pkg,names,shift),ev in zip(training,r['sourceRevisionEvidence'],strict=True):
 proof=ev['actualIndependentReferenceEvidence'];cases=proof['selectionCases']+proof['evaluationCases'];actual_training.append({'repository':pkg,'actualJvm':host(pkg,names,source(pkg,names,shift),source(pkg,names,shift,True),reference(pkg,names),cases)})
print('Native learned two jointly necessary components from original source revisions; overlapping source effects actually observed and recorded, no standalone rule certified',flush=True)
pkg='jointmedia';names=['trace','rights','approval','local','remote'];files=source(pkg,names);ref=reference(pkg,names)
t=invoke({'operation':'cognition.engineering.transfer.repository','jointBundle':r['bundle'],'snapshot':snapshot(pkg,'original',files),'entry':entry(pkg+'.Workflow'),'targetSourceRoot':'new-original-joint:'+pkg,'referenceSnapshot':snapshot(pkg+'reference','independent-reference',ref),'referenceEntry':entry(pkg+'reference.Reference'),'referenceSourceRoot':'independent-reference:'+pkg,'grant':GRANT});(OUT/'target.json').write_text(json.dumps(t,indent=2));assert t['state']=='learned-repository-transfer-source-proposed',t['state'];nt=t['nativeTransfer'];assert nt['allJointComponentsRequired'] and len(nt['selectedEdits'])==2 and not nt['independentComponentRulesQualified'] and nt['candidateCount']==2 and nt['candidateFrozenBeforeHeldout'] and nt['heldoutPassed']
changes={v['path']:v['replacementSource'] for v in t['candidate']['sourceEdits']};assert set(changes)=={pkg+'/Approval.java',pkg+'/Route.java'};ev=t['referenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];actual=host(pkg,names,files,{**files,**changes},ref,cases)
P.stdin.close();P.wait();(OUT/'assessment.json').write_text(json.dumps({'actualJointAcquisition':r,'actualTrainingJvmComparisons':actual_training,'actualJointSourceTransfer':t,'actualTargetJvmComparison':actual,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Actual transfer instantiated only full inseparable joint candidates, unique fit, exact original source patches and real JVM matched all',len(cases),'independent comparator observations',flush=True)
