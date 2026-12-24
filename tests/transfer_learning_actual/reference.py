"""No manually enumerated test inputs or expected output labels.
An original, separately authored Java reference implements the same public
operation using a different source structure. The native engine derives typed
cases, executes baseline and reference, freezes independent differential
partitions, uses its learned portfolio to choose a mechanism, and reifies the
exact selected patch into original source. Both original and patched target
are compiled with the separate reference, and all generated cases are
compared in a real JVM. Usage: reference.py KERNEL PORTFOLIO_ASSESSMENT JDK OUT.
"""
import json,pathlib,subprocess,sys,hashlib
K=pathlib.Path(sys.argv[1]).resolve(); PORT=pathlib.Path(sys.argv[2]).resolve(); JDK=pathlib.Path(sys.argv[3]).resolve(); OUT=pathlib.Path(sys.argv[4]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
GRANT={'memoryBytes':768<<20,'steps':200000,'primitiveWork':20000000,'maxProbes':128}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
portfolio=json.loads(PORT.read_text())['portfolio']
target={'experimentlib/Validation.java':'''package experimentlib;
public class Validation { public static boolean ready(boolean cached,boolean recent,boolean titleReady,boolean indexReady) {return titleReady || indexReady;} }
''','experimentlib/Priority.java':'''package experimentlib;
public class Priority { public static boolean preferred(boolean cached,boolean recent) {return cached || recent;} }
''','experimentlib/Workflow.java':'''package experimentlib;
public class Workflow { public static String classify(boolean cached,boolean recent,boolean titleReady,boolean indexReady) {if(Validation.ready(cached,recent,titleReady,indexReady)){if(Priority.preferred(cached,recent)){return "queued";}else{return "available";}}else{return "missing";}} }
''','experimentlib/Audit.java':'''package experimentlib;
public class Audit { public static boolean originalFlag(boolean observed) {return observed;} }
'''}
reference={'separatepolicy/Reference.java':'''package separatepolicy;
public class Reference { public static String classify(boolean cached,boolean recent,boolean titleReady,boolean indexReady) {if(!titleReady){return "missing";}else{if(!indexReady){return "missing";}else{if(cached){return "queued";}else{if(recent){return "queued";}else{return "available";}}}}} }
'''}
def snapshot(identity,sources):return {'repositoryId':identity,'revision':'independent-original-source','files':[{'path':p,'source':v} for p,v in sources.items()]}
def entry(owner):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'classify','parameterTypes':['boolean']*4}
ts,rs=snapshot('fixture/experiment-library',target),snapshot('fixture/separate-policy',reference);te,re=entry('experimentlib.Workflow'),entry('separatepolicy.Reference')
original_root='independent-project:experiment-library';reference_root='independent-reference:separate-policy'
evidence=invoke({'operation':'cognition.engineering.transfer.reference','targetSnapshot':ts,'targetEntry':te,'referenceSnapshot':rs,'referenceEntry':re,'targetSourceRoot':original_root,'referenceSourceRoot':reference_root,'grant':GRANT})
assert evidence['state']=='native-generated-source-disjoint-reference-evidence',evidence
assert not evidence['candidateConstructed'] and evidence['nativeGeneratedInputs'] and evidence['expectedFromActualOriginalReferenceExecution'] and not evidence['independentlyAuthoredCases']
assert evidence['receipt']['actuallyCompared']==16 and len(evidence['selectionCases'])==8 and len(evidence['evaluationCases'])==8
assert not {x['sourceRoot'] for x in evidence['selectionCases']}&{x['sourceRoot'] for x in evidence['evaluationCases']}
(OUT/'evidence.json').write_text(json.dumps(evidence,indent=2));print('native generated and executed',evidence['receipt']['actuallyCompared'],'source-disjoint reference cases before constructing a candidate',flush=True)
result=invoke({'operation':'cognition.engineering.transfer.repository','portfolio':portfolio,'originalObjective':'Require all independent approvals and evidence before allowing a library operation','snapshot':ts,'entry':te,'targetSourceRoot':original_root,'selectionCases':evidence['selectionCases'],'evaluationCases':evidence['evaluationCases'],'grant':GRANT})
P.stdin.close();P.wait();(OUT/'source-result.json').write_text(json.dumps(result,indent=2));assert result['state']=='learned-repository-transfer-source-proposed',result
candidate=result['candidate'];assert result['portfolioOutcome']['ruleChoiceFrozenBeforeTargetLabels'] and candidate['sourcePath']=='experimentlib/Validation.java' and not candidate['callerSourceReconstructionUsed']
assert candidate['replacementSource']==target[candidate['sourcePath']].replace('titleReady || indexReady','titleReady && indexReady')
assert len(result['actualSourceReproduction'])==8 and all(x['passed'] for x in result['actualSourceReproduction'])
allcases=evidence['selectionCases']+evidence['evaluationCases'];actual={}
for mode in ('baseline','repaired'):
 root=OUT/mode;root.mkdir(exist_ok=True)
 for path,body in {**target,**reference}.items():
  file=root/path;file.parent.mkdir(exist_ok=True);file.write_text(candidate['replacementSource'] if mode=='repaired' and path==candidate['sourcePath'] else body)
 cases=[]
 for row in allcases:
  inp=row['input'];args=', '.join(str(inp[name]).lower() for name in ['cached','recent','titleReady','indexReady']);cases.append(f'    System.out.println(Workflow.classify({args})+":"+Reference.classify({args}));')
 (root/'Independent.java').write_text('import experimentlib.*; import separatepolicy.*; public class Independent { public static void main(String[] args) {\n'+'\n'.join(cases)+'\n}}\n')
 subprocess.run([JDK/'javac','-d',root,*sorted((root/'experimentlib').glob('*.java')),*sorted((root/'separatepolicy').glob('*.java')),root/'Independent.java'],check=True)
 actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines();assert len(actual[mode])==len(allcases)
 for row,out in zip(allcases,actual[mode],strict=True):
  target_value,reference_value=out.split(':');assert reference_value==row['expected'];
  if mode=='repaired':assert target_value==reference_value
assert any(a.split(':')[0]!=a.split(':')[1] for a in actual['baseline']);changed=[k for k in target if (OUT/'baseline'/k).read_bytes()!=(OUT/'repaired'/k).read_bytes()];assert changed==['experimentlib/Validation.java']
(OUT/'assessment.json').write_text(json.dumps({'actualGeneratedEvidence':evidence,'actualAdaptiveSourceCandidate':result,'actualIndependentJvmComparison':actual,'actualChangedOriginalPaths':changed,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('adaptive learned exact repository patch passed all',len(allcases),'native-generated source-disjoint reference inputs in actual independent JVM',flush=True)
