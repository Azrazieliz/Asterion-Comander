"""Actual encrypted host competence persistence and native source learning.
Fresh JVM sessions use real ControlCognitiveStore + ControlSourceCompetence;
prior Work resolver is built from actual earlier native source repair results.
Native kernel invokes reference-source observation and repertoire learning;
no manual learned state supplied. Real source proposal is compiled in an
independent JVM. Verify project isolation, caller injection rejection, and
source deletion revocation. Usage KERNEL JDK_BIN JSON_JAR PRIOR_OWN_CAUSAL_DIR OLD_RECEIPT OUT.
"""
import json,pathlib,subprocess,sys,os
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); JAR=pathlib.Path(sys.argv[3]).resolve(); PRIOR=pathlib.Path(sys.argv[4]).resolve(); OLD=pathlib.Path(sys.argv[5]).resolve(); OUT=pathlib.Path(sys.argv[6]).resolve();OUT.mkdir(parents=True,exist_ok=True)
ROOT=pathlib.Path(__file__).resolve().parents[2];JAVA=ROOT/'android/app/src/main/java/com/asterion/control';GRANT={'memoryBytes':768<<20,'steps':400000,'primitiveWork':40000000,'maxProbes':128,'maxTransferEdits':3,'maxTransferCandidates':128};PROJECT='ControlCompetenceProof'
def snap(id,rev,source):return {'repositoryId':id,'revision':rev,'files':[{'path':p,'source':v} for p,v in source.items()]}
def entry(owner,method,types):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':method,'parameterTypes':types}
fixture={'actualPriorWork':{}}
for phase,pkg,repo,rev,ordered,receipt_path in [('observe-one','pkg','fixture/independent-multifile-workflow','original-unfamiliar-public-api-defects',['Lower','Upper','Order','Renewal','Other'],OLD),('observe-two','rating','fixture/independent-rating-workflow','unfamiliar-original',['Minimum','Maximum','Export','Schedule','Other'],PRIOR/'new-own-repair.json')]:
 receipt=json.loads(receipt_path.read_text());e=receipt['candidate']['originalPublicEntry'];tid='actual-prior-native-repair:'+pkg
 original={f'{pkg}/{n}.java':(PRIOR/pkg/'baseline'/pkg/(n+'.java')).read_text() for n in ordered};refpkg=pkg+'reference';ref={f'{refpkg}/Reference.java':(PRIOR/pkg/'baseline'/refpkg/'Reference.java').read_text()}
 fixture['actualPriorWork'][tid]={'id':tid,'status':'blocked','workerActive':False,'request':{'project':PROJECT,'operation':'cognition.engineering.repository.objective_repair'},'result':receipt}
 fixture[phase]={'operation':'cognition.engineering.transfer.repertoire.observe','examples':[{'repairTaskId':tid,'sourceRoot':'durable-host-own-original:'+pkg,'snapshot':snap(repo,rev,original),'entry':e,'referenceSnapshot':snap('reference/'+pkg,'independent-original',ref),'referenceEntry':entry(refpkg+'.Reference',e['symbol'],['int']),'referenceSourceRoot':'durable-host-independent-reference:'+pkg}],'grant':GRANT}
pkg='durablehostinventory';refpkg=pkg+'reference';files={pkg+'/Available.java':f'package {pkg}; public class Available {{public static boolean allowed(int quantity) {{return quantity > 6;}}}}\n',pkg+'/Capacity.java':f'package {pkg}; public class Capacity {{public static boolean allowed(int quantity) {{return quantity < 25;}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static String classify(boolean trace,int quantity) {{if(!Available.allowed(quantity)){{return "below";}}else{{if(!Capacity.allowed(quantity)){{return "above";}}else{{return "eligible";}}}}}}}}\n'};ref={refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static String classify(boolean trace,int quantity) {{if(quantity < 6){{return "below";}}else{{if(quantity > 25){{return "above";}}else{{return "eligible";}}}}}}}}\n'}
fixture['solve']={'operation':'cognition.engineering.transfer.repertoire.solve','originalObjective':'Make inventory quantity boundaries inclusive and preserve status categories.','snapshot':snap('fixture/'+pkg,'original',files),'entry':entry(pkg+'.Workflow','classify',['boolean','int']),'targetSourceRoot':'durable-host-new-original:'+pkg,'referenceSnapshot':snap('reference/'+pkg,'independent',ref),'referenceEntry':entry(refpkg+'.Reference','classify',['boolean','int']),'referenceSourceRoot':'durable-host-independent-reference:'+pkg,'grant':GRANT}
(OUT/'fixture.json').write_text(json.dumps(fixture,indent=2));classes=OUT/'classes';classes.mkdir(exist_ok=True)
subprocess.run([JDK/'javac','-encoding','UTF-8','-cp',JAR,'-d',classes,*[JAVA/(name+'.java') for name in ('ControlCognitiveStore','ControlAffect','ControlSourceCompetence')],ROOT/'tests/native_control/ControlSourceCompetenceHostTest.java'],check=True)
for phase in ('observe-one','observe-two','solve','inspect'):
 subprocess.run([JDK/'java','-Xmx512m','-cp',str(classes)+os.pathsep+str(JAR),'com.asterion.control.ControlSourceCompetenceHostTest',phase,K,OUT,OUT/'fixture.json'],check=True)
r=json.loads((OUT/'solve.json').read_text());assert r['hostPersistentRepertoire'] and r['automaticMechanismSelection'];changes={v['path']:v['replacementSource'] for v in r['candidate']['sourceEdits']};assert set(changes)=={pkg+'/Available.java',pkg+'/Capacity.java'};ev=r['referenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];actual={}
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
  got,expected=line.split(':');assert expected==row['expected']
  if mode=='repaired':assert got==expected
assert any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline'])
subprocess.run([JDK/'java','-Xmx512m','-cp',str(classes)+os.pathsep+str(JAR),'com.asterion.control.ControlSourceCompetenceHostTest','revoke',K,OUT,OUT/'fixture.json'],check=True)
(OUT/'assessment.json').write_text(json.dumps({'actualHostObserveOne':json.loads((OUT/'observe-one.json').read_text()),'actualHostObserveTwo':json.loads((OUT/'observe-two.json').read_text()),'actualHostSolve':r,'actualFreshHostInspect':json.loads((OUT/'inspect.json').read_text()),'actualSourceDeletionRevocation':json.loads((OUT/'revoked.json').read_text()),'actualIndependentJvmComparison':actual,'activationAuthorized':False,'publicationAuthorized':False,'androidDeviceExecutionEstablished':False},indent=2));print('Actual encrypted host store recovered repertoire across fresh JVMs, native auto-learning and source solve succeeded, independent Java comparator',len(cases),'actual cases passed; exact project isolation and deletion revocation verified.',flush=True)
