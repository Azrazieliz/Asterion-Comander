"""Close actual retained-source self-learning cycle. Prior autonomously selected
native solution becomes new learning evidence only after fresh independent
source comparator and exact match of prior retained experiment. The resulting
three-experience cohort is automatically re-induced; fresh process uses the
newly qualified current competence on a new original repository, no manual
mechanism selection. Original source never modified. Usage KERNEL JDK_BIN EARLIER_REPERTOIRE_DIR OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); PRIOR=pathlib.Path(sys.argv[3]).resolve(); OUT=pathlib.Path(sys.argv[4]).resolve();OUT.mkdir(parents=True,exist_ok=True)
GRANT={'memoryBytes':768<<20,'steps':400000,'primitiveWork':40000000,'maxProbes':128,'maxTransferEdits':3,'maxTransferCandidates':128}
def invoke(q,deny=False):
 p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());p.stdin.close();p.wait()
 if deny:return r
 assert r['ok'],r.get('error');return r['result']
def snap(id,rev,source):return {'repositoryId':id,'revision':rev,'files':[{'path':p,'source':v} for p,v in source.items()]}
def entry(owner):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'classify','parameterTypes':['boolean','int']}
state=json.loads((PRIOR/'retained.json').read_text());receipt=json.loads((PRIOR/'solution.json').read_text());pkg='retainedinventory';root='retained-new-original:'+pkg
files={f'{pkg}/{n}.java':(PRIOR/pkg/'baseline'/pkg/(n+'.java')).read_text() for n in ['Available','Capacity','Workflow']};snapshot=snap('fixture/'+pkg,'original',files);e=entry(pkg+'.Workflow')
def evidence(refpkg,reference,refroot):return invoke({'operation':'cognition.engineering.transfer.reference','targetSnapshot':snapshot,'targetEntry':e,'targetSourceRoot':root,'referenceSnapshot':reference,'referenceEntry':entry(refpkg+'.Reference'),'referenceSourceRoot':refroot,'grant':GRANT})
# A new name on the same actual comparator bytes/program cannot establish
# independent feedback, even if its generated observation source IDs differ.
priorref=pkg+'reference';oldfiles={priorref+'/Reference.java':(PRIOR/pkg/'baseline'/priorref/'Reference.java').read_text()};repeated=evidence(priorref,snap('reference/'+pkg,'independent',oldfiles),'renamed-prior-comparator');assert repeated['state']=='native-generated-source-disjoint-reference-evidence'
q={'operation':'cognition.engineering.transfer.repertoire.observe','repertoire':state,'examples':[{'sourceRoot':root,'snapshot':snapshot,'entry':e,'repairReceipt':receipt,'referenceEvidence':repeated}],'grant':GRANT};denied=invoke(q,True);assert not denied['ok'] and 'promotion requires actually different independent reference' in denied['error'],denied
freshpkg='promotionreference';fresh={freshpkg+'/Reference.java':f'package {freshpkg}; public class Reference {{public static String classify(boolean trace,int quantity) {{if(quantity >= 3 && quantity <= 22){{return "eligible";}}else{{if(quantity < 3){{return "below";}}else{{return "above";}}}}}}}}\n'};fresh_evidence=evidence(freshpkg,snap('reference/fresh-promotion-inventory','independent-revision',fresh),'fresh-independent-promotion-comparator');assert fresh_evidence['state']=='native-generated-source-disjoint-reference-evidence';q['examples'][0]['referenceEvidence']=fresh_evidence
r=invoke(q);(OUT/'promoted.json').write_text(json.dumps(r,indent=2));assert r['state']=='native-source-competence-retained' and r['totalObservationCount']==3 and r['newMechanismCount']==1 and r['totalMechanismCount']==2
body=r['retainedRepertoire']['body'];assert body['observations'][-1]['promotedFromExperimentDigest']==state['body']['experiments'][0]['digest'];assert len(r['newAcquiredMechanisms'][0]['observations'])==3;checkpoint=OUT/'retained.json';checkpoint.write_text(json.dumps(r['retainedRepertoire'],indent=2));current=invoke({'operation':'cognition.engineering.transfer.repertoire.inspect','repertoire':json.loads(checkpoint.read_text())});assert current['observationCount']==3 and current['mechanismCount']==2 and current['experimentCount']==1 and len(current['activeCandidateMechanisms'])==1 and current['activeCandidateMechanisms'][0]['actualTrainingObservationCount']==3
print('Prior retained native source solution promoted using new independent source/program; renamed old comparator rejected; automatically re-acquired current competence across 3 actual original experiences',flush=True)
pkg='promoteddispatch';refpkg=pkg+'reference';files={pkg+'/Minimum.java':f'package {pkg}; public class Minimum {{public static boolean allowed(int weight) {{return weight > 8;}}}}\n',pkg+'/Maximum.java':f'package {pkg}; public class Maximum {{public static boolean allowed(int weight) {{return weight < 31;}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static String classify(boolean trace,int weight) {{if(!Minimum.allowed(weight)){{return "below";}}else{{if(!Maximum.allowed(weight)){{return "above";}}else{{return "eligible";}}}}}}}}\n'};ref={refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static String classify(boolean trace,int weight) {{if(weight < 8){{return "below";}}else{{if(weight > 31){{return "above";}}else{{return "eligible";}}}}}}}}\n'}
target=invoke({'operation':'cognition.engineering.transfer.repertoire.solve','repertoire':json.loads(checkpoint.read_text()),'originalObjective':'Make dispatch weight boundaries inclusive, preserving independent below/above status.','snapshot':snap('fixture/'+pkg,'original',files),'entry':entry(pkg+'.Workflow'),'targetSourceRoot':'promoted-new-original:'+pkg,'referenceSnapshot':snap('reference/'+pkg,'independent',ref),'referenceEntry':entry(refpkg+'.Reference'),'referenceSourceRoot':'independent-reference:'+pkg,'grant':GRANT});(OUT/'target.json').write_text(json.dumps(target,indent=2));assert target['state']=='retained-source-competence-proposed' and target['selectedMechanisms']==[current['activeCandidateMechanisms'][0]['id']],target['state']
changes={v['path']:v['replacementSource'] for v in target['candidate']['sourceEdits']};assert set(changes)=={pkg+'/Minimum.java',pkg+'/Maximum.java'};ev=target['referenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];actual={}
for mode in ('baseline','repaired'):
 folder=OUT/pkg/mode;folder.mkdir(parents=True,exist_ok=True)
 for p,s in {**files,**ref}.items():
  f=folder/p;f.parent.mkdir(exist_ok=True);f.write_text(changes[p] if mode=='repaired' and p in changes else s)
 lines=[]
 for row in cases:
  inp=row['input'];args=f'{str(inp["trace"]).lower()}, {inp["weight"]}';lines.append(f'System.out.println(Workflow.classify({args})+":"+Reference.classify({args}));')
 (folder/'Independent.java').write_text(f'import {pkg}.*; import {refpkg}.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',folder,*sorted((folder/pkg).glob('*.java')),*sorted((folder/refpkg).glob('*.java')),folder/'Independent.java'],check=True)
 actual[mode]=subprocess.check_output([JDK/'java','-cp',folder,'Independent'],text=True).splitlines();assert len(actual[mode])==len(cases)
 for row,line in zip(cases,actual[mode],strict=True):
  got,expected=line.split(':');assert expected==row['expected']
  if mode=='repaired':assert got==expected
assert any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);checkpoint.write_text(json.dumps(target['retainedRepertoire'],indent=2));final=invoke({'operation':'cognition.engineering.transfer.repertoire.inspect','repertoire':json.loads(checkpoint.read_text())});assert final['observationCount']==3 and final['mechanismCount']==2 and final['experimentCount']==2
(OUT/'assessment.json').write_text(json.dumps({'actualRepeatedComparatorRejected':denied,'actualPromotedPriorSource':r,'actualCurrentCompetence':current,'actualNextRetainedSolution':target,'actualIndependentJvmComparison':actual,'actualFinalRepertoireInspection':final,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Actual promote→relearn→reuse cycle confirmed: prior native solution validated under new independent comparator, re-induced 3-experience competence, selected new current mechanism on fresh original source, actual real JVM',len(cases),'new comparator cases passed.',flush=True)
