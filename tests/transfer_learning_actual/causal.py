"""Evidence-backed learning of multiple mechanisms from jointly corrected
original source pairs, with actual causal interventions and independent source
transfer. Input source corrections are explicitly supplied training material;
none of the target edits or expected case labels are supplied. Includes one
negative control where the same effects cannot be independently attributed.
Usage: causal.py KERNEL JDK_BIN OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':128,'maxTransferEdits':2,'maxTransferCandidates':128}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(pkg,names,interdependent=False):
 mode,a,b,c,d=names
 # Native linker canonicalizes parameters to arg0/arg1, regardless of
 # spelling. Include an actual distinct unused source parameter in the
 # second independent project so acquired holes generalize binding slots.
 shifted=pkg in {"causaldelivery","causaloverlap"};decl=(f"boolean {mode}," if shifted else "");call=(f"{mode}," if shifted else "")
 files={f'{pkg}/Permission.java':f'package {pkg}; public class Permission {{ public static boolean allowed({decl}boolean {a},boolean {b}) {{return {a} || {b};}} }}\n',f'{pkg}/Route.java':f'package {pkg}; public class Route {{ public static boolean only({decl}boolean {c},boolean {d}) {{return {c} || {d};}} }}\n',f'{pkg}/Workflow.java':f'package {pkg}; public class Workflow {{ public static boolean decide(boolean {mode},boolean {a},boolean {b},boolean {c},boolean {d}) {{'+(f'return Permission.allowed({call}{a},{b}) && Route.only({call}{c},{d});' if interdependent else f'if({mode}){{return Permission.allowed({call}{a},{b});}}else{{return Route.only({call}{c},{d});}}')+'} }\n'}
 corrected={**files,f'{pkg}/Permission.java':files[f'{pkg}/Permission.java'].replace(' || ',' && '),f'{pkg}/Route.java':files[f'{pkg}/Route.java'].replace(' || ',' != ')}
 refpkg=pkg+'reference';ref={f'{refpkg}/Reference.java':f'package {refpkg}; public class Reference {{ public static boolean decide(boolean {mode},boolean {a},boolean {b},boolean {c},boolean {d}) {{'+(f'if(!{a}){{return false;}}else{{if(!{b}){{return false;}}else{{if({c}){{return !{d};}}else{{return {d};}}}}}}' if interdependent else f'if({mode}){{if({a}){{return {b};}}else{{return false;}}}}else{{if({c}){{return !{d};}}else{{return {d};}}}}')+'} }\n'}
 return files,corrected,ref

def snapshot(id,rev,files):return {'repositoryId':id,'revision':rev,'files':[{'path':p,'source':v} for p,v in files.items()]}
def entry(owner):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'decide','parameterTypes':['boolean']*5}
def example(pkg,names,interdependent=False):
 files,corrected,ref=source(pkg,names,interdependent);repo='source/'+pkg
 return {'originalSnapshot':snapshot(repo,'original',files),'correctedSnapshot':snapshot(repo,'corrected',corrected),'entry':entry(pkg+'.Workflow'),'referenceSnapshot':snapshot('reference/'+pkg,'independent-original',ref),'referenceEntry':entry(pkg+'reference.Reference'),'sourceRoot':'original-source:'+pkg,'referenceSourceRoot':'independent-reference:'+pkg}
def host(pkg,names,files,corrected,ref,cases):
 outcomes={}
 for mode,sources in [('baseline',files),('repaired',corrected)]:
  folder=OUT/pkg/mode;folder.mkdir(parents=True,exist_ok=True)
  for p,s in {**sources,**ref}.items():
   f=folder/p;f.parent.mkdir(exist_ok=True);f.write_text(s)
  lines=[]
  for row in cases:
   args=', '.join(str(row['input'][n]).lower() for n in names);lines.append(f'System.out.println(Workflow.decide({args})+":"+Reference.decide({args}));')
  (folder/'Independent.java').write_text(f'import {pkg}.*; import {pkg}reference.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n')
  subprocess.run([JDK/'javac','-d',folder,*sorted((folder/pkg).glob('*.java')),*sorted((folder/(pkg+'reference')).glob('*.java')),folder/'Independent.java'],check=True)
  outcomes[mode]=subprocess.check_output([JDK/'java','-cp',folder,'Independent'],text=True).splitlines();assert len(outcomes[mode])==len(cases)
  for row,result in zip(cases,outcomes[mode],strict=True):
   observed,expected=result.split(':');assert expected==str(row['expected']).lower()
   if mode=='repaired':assert observed==expected
 assert any(a.split(':')[0]!=a.split(':')[1] for a in outcomes['baseline']);return outcomes
training=[('causalrecords',['permissionMode','recordValid','approval','localSave','remoteSave']),('causaldelivery',['reviewMode','addressValid','paymentReady','rail','road'])]
req={'operation':'cognition.engineering.transfer.learn_causal_source_pairs','examples':[example(p,n) for p,n in training],'grant':GRANT}
result=invoke(req);(OUT/'acquired.json').write_text(json.dumps(result,indent=2));assert result['state']=='candidate-causal-rule-bundle-acquired',result['state']
assert result['externallySuppliedCorrectedSource'] and len(result['bundle']['body']['rules'])==2 and all(r['rule']['body']['holeCount']>=2 for r in result['bundle']['body']['rules'])
assert result['bundle']['body']['allObservedDefectsUniquelyAttributed'] and result['bundle']['body']['unresolvedInteractions']==[]
actual_training=[]
for (pkg,names),proof in zip(training,result['sourceRevisionEvidence'],strict=True):
 f,c,r=source(pkg,names);ev=proof['actualIndependentReferenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];actual_training.append({'repository':pkg,'actualJvm':host(pkg,names,f,c,r,cases)})
print('Native separated both causal mechanisms in two independently corrected original source projects; all actual full revision JVM comparisons passed',flush=True)
pkg='causalexport';names=['permissionOnly','verified','signed','archive','network'];files,_,ref=source(pkg,names);target=invoke({'operation':'cognition.engineering.transfer.repository','causalBundle':result['bundle'],'snapshot':snapshot('source/'+pkg,'original',files),'entry':entry(pkg+'.Workflow'),'targetSourceRoot':'original-source:'+pkg,'referenceSnapshot':snapshot('reference/'+pkg,'independent-original',ref),'referenceEntry':entry(pkg+'reference.Reference'),'referenceSourceRoot':'independent-reference:'+pkg,'grant':GRANT});(OUT/'target.json').write_text(json.dumps(target,indent=2));assert target['state']=='learned-repository-transfer-source-proposed',target
assert target['nativeTransfer']['causalAcquisitionBundleUsed'] and len(target['nativeTransfer']['selectedRuleDigests'])==2 and target['nativeTransfer']['heldoutPassed']
changes={v['path']:v['replacementSource'] for v in target['candidate']['sourceEdits']};assert set(changes)=={pkg+'/Permission.java',pkg+'/Route.java'}
ev=target['referenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];actual_target=host(pkg,names,files,{**files,**changes},ref,cases)
negative=[('causaljoint',['trace','ticket','confirmed','primary','backup']),('causaloverlap',['audit','token','trusted','offline','online'])]
reject=invoke({'operation':'cognition.engineering.transfer.learn_causal_source_pairs','examples':[example(p,n,True) for p,n in negative],'grant':GRANT});assert reject['state']=='causal-acquisition-interaction-unresolved' and reject['actualCausalAcquisition']['unresolvedInteractions'],reject
P.stdin.close();P.wait();(OUT/'assessment.json').write_text(json.dumps({'actualCausalLearning':result,'actualTrainingJvmComparisons':actual_training,'actualCausalSourceTransfer':target,'actualTargetJvmComparison':actual_target,'actualInteractionRejected':reject,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Actual learned joint-revision mechanisms composed at two new original dependency files, 32 independent comparator cases passed in JVM; causal ambiguity negative control rejected.',flush=True)
