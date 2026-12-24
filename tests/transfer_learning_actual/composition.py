"""Native composition of distinct independently acquired repair mechanisms.
New original repo needs AND admission plus exclusive (XOR) route selection,
with two matching OR sites in separate original dependency files. No target
repair, candidate combinations, inputs or expected labels are provided to the
native call. Its existing portfolio gives learned source transformations, an
independently authored comparator supplies actual reference outputs, and the
native engine must compose the unique coordinated edit, relink actual source,
then pass independent real JVM comparison on every generated input.
Usage: composition.py KERNEL PORTFOLIO_ASSESSMENT JDK_BIN OUT.
"""
import json,pathlib,subprocess,sys,hashlib
K=pathlib.Path(sys.argv[1]).resolve(); PORT=pathlib.Path(sys.argv[2]).resolve(); JDK=pathlib.Path(sys.argv[3]).resolve(); OUT=pathlib.Path(sys.argv[4]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
GRANT={'memoryBytes':768<<20,'steps':200000,'primitiveWork':20000000,'maxProbes':128,'maxTransferEdits':2,'maxTransferCandidates':128}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
portfolio=json.loads(PORT.read_text())['portfolio']
target={'coordinated/Admission.java':'''package coordinated;
public class Admission { public static boolean allowed(boolean approval,boolean evidence) {return approval || evidence;} }
''','coordinated/Routing.java':'''package coordinated;
public class Routing { public static boolean single(boolean local,boolean remote) {return local || remote;} }
''','coordinated/Workflow.java':'''package coordinated;
public class Workflow { public static String classify(boolean trace,boolean approval,boolean evidence,boolean local,boolean remote) {if(Admission.allowed(approval,evidence)){if(Routing.single(local,remote)){return "selected";}else{return "needs-choice";}}else{return "blocked";}} }
''','coordinated/Audit.java':'''package coordinated;
public class Audit { public static boolean originalFlag(boolean observed) {return observed;} }
'''}
reference={'independentroute/Reference.java':'''package independentroute;
public class Reference { public static String classify(boolean trace,boolean approval,boolean evidence,boolean local,boolean remote) {if(!approval){return "blocked";}else{if(!evidence){return "blocked";}else{if(local){if(remote){return "needs-choice";}else{return "selected";}}else{if(remote){return "selected";}else{return "needs-choice";}}}}} }
'''}
def snapshot(identity,sources):return {'repositoryId':identity,'revision':'exact-unfamiliar-original','files':[{'path':p,'source':v} for p,v in sources.items()]}
def entry(owner):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'classify','parameterTypes':['boolean']*5}
result=invoke({'operation':'cognition.engineering.transfer.repository','composeLearnedRules':True,'portfolio':portfolio,'originalObjective':'Require all independent approvals and evidence before admitting a workflow, then select exactly one mutually exclusive route and reject simultaneous routes.','snapshot':snapshot('fixture/coordinated-admission-route',target),'entry':entry('coordinated.Workflow'),'targetSourceRoot':'independent-project:coordinated-admission-route','referenceSnapshot':snapshot('reference/independent-admission-route',reference),'referenceEntry':entry('independentroute.Reference'),'referenceSourceRoot':'independent-reference:coordinated-admission-route','grant':GRANT})
P.stdin.close();P.wait();(OUT/'source-result.json').write_text(json.dumps(result,indent=2));assert result['state']=='learned-repository-transfer-source-proposed',result
native=result['nativeTransfer'];assert native['composedKnowledge'] and native['candidateSetFrozenBeforeSelection'] and native['candidateFrozenBeforeHeldout'] and native['heldoutPassed']
assert native['candidateCount']==8 and len(native['selectedEdits'])==2 and len(native['selectedRuleDigests'])==2 and sum(x['passedSelection'] for x in native['selection'])==1
assert len([x for x in native['selection'] if len(x['edits'])==1 and x['passedSelection']])==0
candidate=result['candidate'];assert candidate['schema']=='asterion.control.interprocedural-source-set/1' and candidate['actualCallerRelinkAlphaEquivalent'] and not candidate['callerSourceReconstructionUsed']
changes={v['path']:v for v in candidate['sourceEdits']};assert set(changes)=={'coordinated/Admission.java','coordinated/Routing.java'}
assert 'approval && evidence' in changes['coordinated/Admission.java']['replacementSource']
assert all(v['beforeSha256']==hashlib.sha256(target[k].encode()).hexdigest() for k,v in changes.items())
evidence=result['referenceEvidence'];assert evidence['state']=='native-generated-source-disjoint-reference-evidence' and evidence['receipt']['actuallyCompared']==32
assert len(evidence['selectionCases'])==16 and len(evidence['evaluationCases'])==16 and len(result['actualSourceReproduction'])==16
assert all(s['selectionCount']>=1 and s['evaluationCount']>=1 for s in evidence['observedOutcomeStrata'])
print('native generated 32 comparator inputs, froze',native['candidateCount'],'structural combinations, uniquely selected two different acquired mechanisms at two original dependencies',flush=True)
allcases=evidence['selectionCases']+evidence['evaluationCases'];actual={}
for mode in ('baseline','repaired'):
 root=OUT/mode;root.mkdir(exist_ok=True)
 for path,body in {**target,**reference}.items():
  file=root/path;file.parent.mkdir(exist_ok=True);file.write_text(changes[path]['replacementSource'] if mode=='repaired' and path in changes else body)
 cases=[]
 for row in allcases:
  inp=row['input'];args=', '.join(str(inp[name]).lower() for name in ['trace','approval','evidence','local','remote']);cases.append(f'    System.out.println(Workflow.classify({args})+":"+Reference.classify({args})+":"+Audit.originalFlag({str(inp["trace"]).lower()}));')
 (root/'Independent.java').write_text('import coordinated.*; import independentroute.*; public class Independent { public static void main(String[] args) {\n'+'\n'.join(cases)+'\n}}\n')
 subprocess.run([JDK/'javac','-d',root,*sorted((root/'coordinated').glob('*.java')),*sorted((root/'independentroute').glob('*.java')),root/'Independent.java'],check=True)
 actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines();assert len(actual[mode])==len(allcases)
 for row,out in zip(allcases,actual[mode],strict=True):
  target_value,reference_value,audit=out.split(':');assert reference_value==row['expected'] and audit==str(row['input']['trace']).lower()
  if mode=='repaired':assert target_value==reference_value
assert any(a.split(':')[0]!=a.split(':')[1] for a in actual['baseline']);changed=[k for k in target if (OUT/'baseline'/k).read_bytes()!=(OUT/'repaired'/k).read_bytes()];assert set(changed)==set(changes)
(OUT/'assessment.json').write_text(json.dumps({'actualCoordinatedSourceTransfer':result,'actualIndependentJvmComparison':actual,'actualChangedOriginalPaths':changed,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('actual separately compiled JVM repaired all 32 native-generated comparator cases with two source patches; original caller and audit files unchanged.',flush=True)
