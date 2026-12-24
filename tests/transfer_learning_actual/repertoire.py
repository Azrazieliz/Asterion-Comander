"""Native retained source competence across fresh kernel processes.
Two independent previously own-repaired repositories are ingested separately,
with exact original source bytes and actual native repair receipts, plus fresh
source comparator evidence. Neither group nor rule nor acquisition type is
supplied. Sealed checkpoint is saved/reloaded between independent native
processes; second observation automatically induces causal competence. A new
unfamiliar repository objective supplies only retained checkpoint and original
source/reference, not mechanism IDs. Unified candidate frontier selects and
relinks original source; real JVM verifies. Usage KERNEL JDK_BIN EARLIER_CAUSAL_OWN_DIR OLD_RECEIPT OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); PRIOR=pathlib.Path(sys.argv[3]).resolve(); OLD=pathlib.Path(sys.argv[4]).resolve(); OUT=pathlib.Path(sys.argv[5]).resolve();OUT.mkdir(parents=True,exist_ok=True)
GRANT={'memoryBytes':768<<20,'steps':400000,'primitiveWork':40000000,'maxProbes':128,'maxTransferEdits':3,'maxTransferCandidates':128}
def invoke(q):
 p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());p.stdin.close();p.wait();assert r['ok'],r.get('error');return r['result']
def snap(id,rev,source):return {'repositoryId':id,'revision':rev,'files':[{'path':p,'source':v} for p,v in source.items()]}
def entry(owner,method,types):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':method,'parameterTypes':types}
first=OLD;second=PRIOR/'new-own-repair.json';checkpoint=OUT/'retained.json';state=None;observations=[]
for i,(pkg,repo,rev,ordered,receipt_path) in enumerate([('pkg','fixture/independent-multifile-workflow','original-unfamiliar-public-api-defects',['Lower','Upper','Order','Renewal','Other'],first),('rating','fixture/independent-rating-workflow','unfamiliar-original',['Minimum','Maximum','Export','Schedule','Other'],second)]):
 receipt=json.loads(receipt_path.read_text());e=receipt['candidate']['originalPublicEntry'];root='retained-own-original:'+pkg
 original={f'{pkg}/{n}.java':(PRIOR/pkg/'baseline'/pkg/(n+'.java')).read_text() for n in ordered};refpkg=pkg+'reference';ref={f'{refpkg}/Reference.java':(PRIOR/pkg/'baseline'/refpkg/'Reference.java').read_text()}
 source=snap(repo,rev,original);reference=snap('reference/'+pkg,'independent-original',ref)
 expected=invoke({'operation':'cognition.engineering.transfer.reference','targetSnapshot':source,'targetEntry':e,'targetSourceRoot':root,'referenceSnapshot':reference,'referenceEntry':entry(refpkg+'.Reference',e['symbol'],['int']),'referenceSourceRoot':'retained-independent-reference:'+pkg,'grant':GRANT});assert expected['state']=='native-generated-source-disjoint-reference-evidence'
 # A fresh native process receives exactly the sealed previous state loaded
 # from disk. No rule IDs, structural grouping or acquisition path chosen.
 if i:state=json.loads(checkpoint.read_text());before=invoke({'operation':'cognition.engineering.transfer.repertoire.inspect','repertoire':state});assert before['observationCount']==1 and before['mechanismCount']==0
 result=invoke({'operation':'cognition.engineering.transfer.repertoire.observe','repertoire':state,'examples':[{'sourceRoot':root,'snapshot':source,'entry':e,'repairReceipt':receipt,'referenceEvidence':expected}],'grant':GRANT});(OUT/f'observation-{i}.json').write_text(json.dumps(result,indent=2));assert result['state']=='native-source-competence-retained' and result['newObservationCount']==1 and result['totalObservationCount']==i+1
 assert result['newMechanismCount']==i
 if i:assert result['newAcquiredMechanisms'][0]['kind']=='causal' and result['automaticAcquisitionAttempts'][0]['qualified']
 checkpoint.write_text(json.dumps(result['retainedRepertoire'],indent=2));observations.append({'observationCount':result['totalObservationCount'],'newMechanismCount':result['newMechanismCount'],'receipt':result['receipt'],'repertoireDigest':result['retainedRepertoire']['digest']});print('Retained original own-source experience',pkg,'native automatically acquired mechanisms:',result['newMechanismCount'],flush=True)
state=json.loads(checkpoint.read_text());before=invoke({'operation':'cognition.engineering.transfer.repertoire.inspect','repertoire':state});assert before['mechanismCount']==1 and before['observationCount']==2 and before['experimentCount']==0
pkg='retainedinventory';refpkg=pkg+'reference';files={pkg+'/Available.java':f'package {pkg}; public class Available {{public static boolean allowed(int quantity) {{return quantity > 3;}}}}\n',pkg+'/Capacity.java':f'package {pkg}; public class Capacity {{public static boolean allowed(int quantity) {{return quantity < 22;}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static String classify(boolean trace,int quantity) {{if(!Available.allowed(quantity)){{return "below";}}else{{if(!Capacity.allowed(quantity)){{return "above";}}else{{return "eligible";}}}}}}}}\n'};ref={refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static String classify(boolean trace,int quantity) {{if(quantity < 3){{return "below";}}else{{if(quantity > 22){{return "above";}}else{{return "eligible";}}}}}}}}\n'}
r=invoke({'operation':'cognition.engineering.transfer.repertoire.solve','repertoire':state,'originalObjective':'Make inventory available when quantity is between the inclusive availability and capacity boundaries, retaining below and above status.','snapshot':snap('fixture/'+pkg,'original',files),'entry':entry(pkg+'.Workflow','classify',['boolean','int']),'targetSourceRoot':'retained-new-original:'+pkg,'referenceSnapshot':snap('reference/'+pkg,'independent',ref),'referenceEntry':entry(refpkg+'.Reference','classify',['boolean','int']),'referenceSourceRoot':'retained-independent-reference:'+pkg,'grant':GRANT});(OUT/'solution.json').write_text(json.dumps(r,indent=2));assert r['state']=='retained-source-competence-proposed',r['state'];assert r['automaticMechanismSelection'] and r['candidateSetFrozenBeforeSelection'] and r['candidateFrozenBeforeHeldout'] and len(r['selectedEdits'])==2 and len(r['selectedMechanisms'])==1 and sum(x['passedSelection'] for x in r['actualSelection'])==1
changes={v['path']:v['replacementSource'] for v in r['candidate']['sourceEdits']};assert set(changes)=={pkg+'/Available.java',pkg+'/Capacity.java'}
ev=r['referenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];actual={}
for mode in ('baseline','repaired'):
 root=OUT/pkg/mode;root.mkdir(parents=True,exist_ok=True)
 for p,s in {**files,**ref}.items():
  f=root/p;f.parent.mkdir(exist_ok=True);f.write_text(changes[p] if mode=='repaired' and p in changes else s)
 lines=[]
 for row in cases:
  inp=row['input'];args=f'{str(inp["trace"]).lower()}, {inp["quantity"]}';lines.append(f'System.out.println(Workflow.classify({args})+":"+Reference.classify({args}));')
 (root/'Independent.java').write_text(f'import {pkg}.*; import {refpkg}.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',root,*sorted((root/pkg).glob('*.java')),*sorted((root/refpkg).glob('*.java')),root/'Independent.java'],check=True)
 actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines();assert len(actual[mode])==len(cases)
 for row,line in zip(cases,actual[mode],strict=True):
  observed,expected=line.split(':');assert expected==row['expected']
  if mode=='repaired':assert observed==expected
assert any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);checkpoint.write_text(json.dumps(r['retainedRepertoire'],indent=2));final=invoke({'operation':'cognition.engineering.transfer.repertoire.inspect','repertoire':json.loads(checkpoint.read_text())});assert final['observationCount']==2 and final['mechanismCount']==1 and final['experimentCount']==1 and final['observedExperiments'][0]['outcome']=='retained-source-competence-proposed'
(OUT/'assessment.json').write_text(json.dumps({'actualRetainedObservations':observations,'actualPreTargetRepertoireInspection':before,'actualAutonomousRetainedSolution':r,'actualTargetJvmComparison':actual,'actualFreshProcessFinalInspection':final,'hostDurableStorageRequired':True,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Fresh native processes retained two own-source repair observations, independently chose causal mechanism acquisition, then selected actual learned source solution without rule IDs; physical checkpoint reload preserved experiment; real JVM matched',len(cases),'new comparator cases.',flush=True)
