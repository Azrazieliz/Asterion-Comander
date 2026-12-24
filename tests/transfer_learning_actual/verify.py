"""Actual source-only transfer qualification, not a feature-specific rule.
Three distinct, independently authored multi-file Java projects are imported
into the owned native representation. The first two provide actual repaired
programs and independent cases. A third has two structurally compatible sites;
only target behavioral evidence may select between them. The selected candidate
is evaluated on an untouched held-out partition, then re-emitted as Java and
executed in a separate real JVM. Usage: verify.py CONTROL_KERNEL JDK_BIN OUT.
"""
import hashlib,json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
GRANT={'memoryBytes':768<<20,'steps':200000,'primitiveWork':20000000}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(repo,revision,sources,owner,method,types):
 result=invoke({'operation':'cognition.engineering.repository.import','snapshot':{'repositoryId':repo,'revision':revision,'files':[{'path':path,'source':body} for path,body in sources.items()]},'entry':{'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':method,'parameterTypes':types},'grant':GRANT})
 assert result['state']=='linked';return result['program']
def rows(name,cases):return [{'sourceRoot':f'{name}:{i}','input':irow,'expected':expected} for i,(irow,expected) in enumerate(cases)]
def support_a(op):
 return {'delivery/Requirements.java':f'''package delivery;
public class Requirements {{ public static boolean permitted(boolean addressVerified, boolean carrierAvailable) {{ return addressVerified {op} carrierAvailable; }} }}
''','delivery/Dispatch.java':'''package delivery;
public class Dispatch { public static String run(boolean addressVerified,boolean carrierAvailable) { if (Requirements.permitted(addressVerified,carrierAvailable)) {return "dispatch";} else {return "hold";} } }
'''}
def support_b(op):
 return {'archive/Admission.java':f'''package archive;
public class Admission {{ public static boolean permit(boolean preview, boolean ownerConsent, boolean archiveReady) {{ return ownerConsent {op} archiveReady; }} }}
''','archive/Workflow.java':'''package archive;
public class Workflow { public static String open(boolean preview,boolean ownerConsent,boolean archiveReady) { if(Admission.permit(preview,ownerConsent,archiveReady)) {if(preview){return "preview";}else{return "open";}} else{return "closed";} } }
'''}
a_cases=[({'addressVerified':True,'carrierAvailable':False},'hold'),({'addressVerified':False,'carrierAvailable':True},'hold'),({'addressVerified':True,'carrierAvailable':True},'dispatch'),({'addressVerified':False,'carrierAvailable':False},'hold')]
b_cases=[({'preview':True,'ownerConsent':False,'archiveReady':True},'closed'),({'preview':False,'ownerConsent':True,'archiveReady':False},'closed'),({'preview':False,'ownerConsent':True,'archiveReady':True},'open'),({'preview':True,'ownerConsent':True,'archiveReady':True},'preview')]
examples=[{'sourceRoot':'independent-project:delivery','beforeProgram':source('fixture/dispatch','before',support_a('||'),'delivery.Dispatch','run',['boolean']*2),'afterProgram':source('fixture/dispatch','after',support_a('&&'),'delivery.Dispatch','run',['boolean']*2),'cases':rows('independent-delivery-experiment',a_cases)},
 {'sourceRoot':'independent-project:archive','beforeProgram':source('fixture/archive','before',support_b('||'),'archive.Workflow','open',['boolean']*3),'afterProgram':source('fixture/archive','after',support_b('&&'),'archive.Workflow','open',['boolean']*3),'cases':rows('independent-archive-experiment',b_cases)}]
learned=invoke({'operation':'cognition.engineering.transfer.learn','examples':examples,'grant':GRANT});(OUT/'learned.json').write_text(json.dumps(learned,indent=2));assert learned['state']=='candidate-transfer-rule-acquired',learned
assert learned['rule']['body']['holeCount']>=2 and not learned['activationAuthorized'];print('learned',learned['rule']['digest'], 'holes',learned['rule']['body']['holeCount'],flush=True)
# An unrelated legitimate OR operator shares the same learned geometry.
# Neither site names nor target function identities appeared in acquisition.
target={'publication/Permissions.java':'''package publication;
public class Permissions { public static boolean canPublish(boolean cache, boolean urgent, boolean metadata, boolean session) { return metadata || session; } }
''','publication/Priority.java':'''package publication;
public class Priority { public static boolean preferred(boolean cache, boolean urgent) { return cache || urgent; } }
''','publication/Workflow.java':'''package publication;
public class Workflow { public static String classify(boolean cache,boolean urgent,boolean metadata,boolean session) { if(Permissions.canPublish(cache,urgent,metadata,session)){if(Priority.preferred(cache,urgent)){return "priority";}else{return "ordinary";}}else{return "denied";} } }
'''}
def task(cache,urgent,metadata,session):return {'cache':cache,'urgent':urgent,'metadata':metadata,'session':session}
selection=[(task(False,False,True,False),'denied'),(task(False,True,True,True),'priority')]
held=[(task(True,True,False,True),'denied'),(task(True,False,True,True),'priority'),(task(False,False,False,False),'denied'),(task(False,False,True,True),'ordinary'),(task(True,True,True,False),'denied')]
original=source('fixture/publication','original',target,'publication.Workflow','classify',['boolean']*4)
q={'operation':'cognition.engineering.transfer.propose','rule':learned['rule'],'targetSourceRoot':'independent-project:publication','targetProgram':original,'selectionCases':rows('publication-selection',selection),'evaluationCases':rows('publication-heldout',held),'grant':GRANT}
result=invoke(q);(OUT/'transfer.json').write_text(json.dumps(result,indent=2));assert result['state']=='source-transfer-candidate-heldout-verified',result
assert result['structuralMatches']==2 and len(result['selection'])==2 and sum(x['passedSelection'] for x in result['selection'])==1
assert len(result['actualHeldout'])==len(held) and result['candidateFrozenBeforeHeldout'] and not result['activationAuthorized']
# Target still has legitimate OR; learned edit introduced exactly one AND.
old=original['functions'];new=result['candidateProgram']['functions'];changed=[k for k in old if old[k]!=new[k]];assert len(changed)==1 and old[changed[0]]['body']['op']=='or' and new[changed[0]]['body']['op']=='and'
# No per-challenge program generator: the separately maintained generic Java
# backend emits the exact selected native program for independent JVM checks.
compiled=invoke({'operation':'cognition.engineering.mechanism.emit','language':'java','program':result['candidateProgram'],'grant':GRANT});assert compiled['nativeSourceLowered']
for f in compiled['generatedFiles']:
 path=OUT/f['path'];path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
java_src=next(OUT.glob('SourceProgram*.java'));class_name=java_src.stem
all_cases=selection+held
java_cases='\n'.join('    System.out.println('+class_name+'.solve(Map.of('+', '.join('"'+k+'", '+str(v).lower() for k,v in inp.items())+')));' for inp,_ in all_cases)
(OUT/'Independent.java').write_text('import java.util.*; public class Independent { public static void main(String[] args) {\n'+java_cases+'\n}}\n')
subprocess.run([JDK/'javac','-d',OUT,java_src,OUT/'Independent.java'],check=True)
actual=subprocess.check_output([JDK/'java','-cp',OUT,'Independent'],text=True).splitlines();assert actual==[v for _,v in all_cases],actual
print('independent JVM verified',len(actual),'fresh cases, unique transfer site with two candidate proposals',flush=True)
# Conflicting learned-rule digests and held-out overlap cannot be accepted.
for mutant in ({**q,'targetSourceRoot':'independent-project:archive'}, {**q,'evaluationCases':rows('new-eval',selection)}, {**q,'rule':{**learned['rule'],'digest':'tampered'}}):
 P.stdin.write(json.dumps(mutant)+'\n');P.stdin.flush();denial=json.loads(P.stdout.readline());assert not denial['ok'],denial
P.stdin.close();P.wait();print('source/evidence overlap and tampered rule rejection verified',flush=True)
