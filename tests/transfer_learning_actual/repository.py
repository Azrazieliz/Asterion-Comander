"""Transfer an actual independently acquired repair to a fourth original repository.
The original six Java source blocks are not supplied as a target patch. Only
natural owner-relevant input/expected observations are provided; the native
transfer must select a unique source site, reify it into its exact original
helper file, and relink the frozen candidate. Real baseline and candidate
Java compilation/execution then validate the exact source patch, while the
other source files remain byte-for-byte unchanged.
Usage: repository.py KERNEL FIRST_RULE_JSON JDK_BIN OUT.
"""
import hashlib,json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); FIRST=pathlib.Path(sys.argv[2]).resolve(); JDK=pathlib.Path(sys.argv[3]).resolve(); OUT=pathlib.Path(sys.argv[4]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
GRANT={'memoryBytes':768<<20,'steps':200000,'primitiveWork':20000000}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
learned=json.loads(FIRST.read_text());rule=learned.get('rule');portfolio=learned.get('portfolio')
sources={'newlibrary/Validation.java':'''package newlibrary;
public class Validation { public static boolean ready(boolean cached,boolean recent,boolean titleReady,boolean indexReady) {return titleReady || indexReady;} }
''','newlibrary/Priority.java':'''package newlibrary;
public class Priority { public static boolean preferred(boolean cached,boolean recent) {return cached || recent;} }
''','newlibrary/Workflow.java':'''package newlibrary;
public class Workflow { public static String classify(boolean cached,boolean recent,boolean titleReady,boolean indexReady) {if(Validation.ready(cached,recent,titleReady,indexReady)){if(Priority.preferred(cached,recent)){return "queued";}else{return "available";}}else{return "missing";}} }
''','newlibrary/Audit.java':'''package newlibrary;
public class Audit { public static boolean originalFlag(boolean observed) {return observed;} }
'''}
def task(cached,recent,titleReady,indexReady):return dict(cached=cached,recent=recent,titleReady=titleReady,indexReady=indexReady)
selection=[(task(False,False,True,False),'missing'),(task(True,False,True,True),'queued')]
held=[(task(True,True,False,True),'missing'),(task(False,False,True,True),'available'),(task(False,True,True,True),'queued'),(task(True,False,False,False),'missing'),(task(False,True,True,False),'missing')]
def rows(name,cases):return [{'sourceRoot':f'{name}:{i}','input':irow,'expected':expected} for i,(irow,expected) in enumerate(cases)]
q={'operation':'cognition.engineering.transfer.repository','snapshot':{'repositoryId':'fixture/new-library-transfer','revision':'exact-unfamiliar-original','files':[{'path':path,'source':body} for path,body in sources.items()]},'entry':{'language':'java','path':'newlibrary/Workflow.java','type':'newlibrary.Workflow','symbol':'classify','parameterTypes':['boolean']*4},'targetSourceRoot':'independent-project:newlibrary','selectionCases':rows('newlibrary-select',selection),'evaluationCases':rows('newlibrary-heldout',held),'grant':GRANT}
if portfolio is not None:q['portfolio']=portfolio;q['originalObjective']='Require all independent approvals and evidence before allowing a library operation'
else:q['rule']=rule
result=invoke(q);P.stdin.close();P.wait();(OUT/'source-result.json').write_text(json.dumps(result,indent=2));assert result['state']=='learned-repository-transfer-source-proposed' and result['sourceCandidateRelinkedToFrozenProgram'],result
candidate=result['candidate'];assert candidate['sourcePath']=='newlibrary/Validation.java' and candidate['interproceduralExactHelperEdit'] and candidate['actualCallerRelinkAlphaEquivalent'] and not candidate['callerSourceReconstructionUsed']
assert candidate['replacementSource']==sources[candidate['sourcePath']].replace('titleReady || indexReady','titleReady && indexReady') and candidate['beforeSha256']==hashlib.sha256(sources[candidate['sourcePath']].encode()).hexdigest()
if portfolio is not None:assert result['portfolioOutcome']['ruleChoiceFrozenBeforeTargetLabels'] and result['portfolioOutcome']['actualTransfer']['ruleDigest']==result['acquiredRuleDigest']
assert len(result['actualSourceReproduction'])==len(held) and all(v['passed'] for v in result['actualSourceReproduction']) and not result['activationAuthorized']
all_cases=selection+held;executions={}
for mode in ('baseline','repaired'):
 root=OUT/mode;root.mkdir(exist_ok=True)
 for path,body in sources.items():
  file=root/path;file.parent.mkdir(exist_ok=True);file.write_text(candidate['replacementSource'] if mode=='repaired' and path==candidate['sourcePath'] else body)
 cases='\n'.join('    System.out.println(Workflow.classify('+', '.join(str(v).lower() for v in inp.values())+')+":"+Audit.originalFlag('+str(inp['recent']).lower()+'));' for inp,_ in all_cases)
 (root/'Independent.java').write_text('import newlibrary.*; public class Independent { public static void main(String[] args) {\n'+cases+'\n}}\n')
 subprocess.run([JDK/'javac','-d',root,*sorted((root/'newlibrary').glob('*.java')),root/'Independent.java'],check=True)
 output=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines();executions[mode]=output
 for (inp,expect),value in zip(all_cases,output,strict=True):
  baseline='queued' if inp['cached'] or inp['recent'] else 'available';baseline=baseline if inp['titleReady'] or inp['indexReady'] else 'missing';assert value==(expect if mode=='repaired' else baseline)+':'+str(inp['recent']).lower()
changed=[]
for path in sources:
 old=(OUT/'baseline'/path).read_bytes();new=(OUT/'repaired'/path).read_bytes();
 if old!=new:changed.append(path)
assert changed==['newlibrary/Validation.java'];assert executions['baseline']!=executions['repaired']
(OUT/'assessment.json').write_text(json.dumps({'actualNativeTransfer':result,'actualIndependentJvmInputs':all_cases,'actualJvmExecutions':executions,'actualChangedOriginalPaths':changed,'originalSnapshotModified':False,'publicationAuthorized':False,'externalEffectsAuthorized':False},indent=2));print('Learned repair selected unique helper and reconstructed exact original repository patch; compiled baseline and candidate JVM verified',len(all_cases),'fresh cases, unchanged three non-target files.',flush=True)
