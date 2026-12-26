"""One complete independently composed source package from original NL
objective examples. KERNEL OUT RUSTC SERDE_JSON_RLIB DEPENDENCY_DIR.
No preselected operator names, wiring, state role or application engine.
"""
import json,pathlib,subprocess,hashlib,sys,random
K,O,RC,JSON_LIB,DEPS=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]);O.mkdir(exist_ok=True,parents=True)
def call(q):
 p=subprocess.run([str(K),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
 r=json.loads(p.stdout);assert r['ok'],r;return r['result']
def repo(root,text):
 return {'sourceRoot':root,'snapshot':{'repositoryId':root,'revision':'independent-original-v1','files':[{'path':'src/lib.rs','source':text,'sha256':hashlib.sha256(text.encode()).hexdigest()}]}}
donors=[
 repo('independent-inventory-budget-library','use serde_json::{json,Value};\npub fn allocate(available:i64, units:i64)->Value { if units < available { json!(units) } else { json!(0) } }\npub fn below(value:i64,watermark:i64)->bool { value<watermark }'),
 repo('independent-label-format-library','use serde_json::{json,Value};\npub fn compose(head:&str,tail:&str)->Value { json!(format!("{}:{}",head,tail)) }'),
 repo('independent-journal-library','use serde_json::{json,Value};\npub fn extend(previous:&str,entry:&str)->Value { json!(format!("{}|{}",previous,entry)) }')
]
def x(quota,log,units,head,tail,floor):return {'journal':{'quota':quota,'log':log},'intake':{'units':units,'head':head,'tail':tail,'floor':floor}}
def reference(v):
 j,i=v['journal'],v['intake'];quota=i['units'] if i['units']<j['quota'] else 0;label=i['head']+':'+i['tail'];return {'journal':{'quota':quota,'log':j['log']+'|'+label},'receipt':{'classification':quota<i['floor'],'label':label}}
fit=[x(20,'start',3,'tag','one',15),x(4,'before',9,'file','two',5),x(8,'other',2,'case','blue',1),x(24,'empty',4,'in','box',4),x(33,'last',1,'new','title',2),x(2,'late',10,'other','y',1),x(7,'odd',7,'read','this',0)]
def phrase(rows):
 return ' '.join('Given '+json.dumps(v,ensure_ascii=False)+', produce '+json.dumps(reference(v),ensure_ascii=False)+'.' for v in rows)
objective='Build a durable resumable intake ledger. Update the journal and produce a receipt, preserving document labels and the allocated capacity (requested units below available capacity, otherwise zero). Persist the evolving journal across invocations. '+phrase(fit)
held=[x(9,'cold',1,'doc','x',8),x(101,'previous',15,'parcel','y',90),x(2,'z',8,'','a',-3)]
text=phrase(held)
grant={'memoryBytes':192<<20,'steps':4000000,'primitiveWork':150000000,'maxAssignments':18000,'maxObservationClasses':2600,'maxCompositionDepth':2}
q={'operation':'cognition.engineering.project.invent_source_system','objective':objective,'sourceRoot':'new-durable-intake-system','reviewedSourceRepositories':donors,'independentEvaluationDocument':{'sourceRoot':'independently-authored-acceptance','text':text,'sha256':hashlib.sha256(text.encode()).hexdigest()},'grant':grant}
r=call(q);(O/'initial-native.json').write_text(json.dumps(r));clarifications=0
if r['state']=='native-source-system-objective-architecture-ambiguous':
 questions=r['nativeDiscriminatingObjectiveQuestions'];assert questions and not r['independentAcceptanceUsedToChooseArchitecture']
 # Exact native-authored counterfactual questions answered by a separate
 # independent original objective evaluator, not by the held acceptance doc.
 fresh=[question['newInput'] for question in questions];assert all(v not in fit and v not in held for v in fresh)
 clarifications=len(fresh);q['objective']=objective+' Original objective clarification: '+phrase(fresh);r=call(q)
(O/'actual-native.json').write_text(json.dumps(r));assert r['state']=='native-independent-source-system-package-proposed',r
assert r['derivedStateRoundtripPort']=='journal' and r['independentlyWiredSourcePortCount']==4 and len(r['independentFrozenObjectiveEvaluation'])==3
package=O/'package';package.mkdir(exist_ok=True)
for f in r['generatedFiles']:
 p=package/f['path'];p.parent.mkdir(parents=True,exist_ok=True);p.write_text(f['source']);assert hashlib.sha256(p.read_bytes()).hexdigest()==f['sha256']
binary=package/'system'
cmd=[str(RC),'--edition=2021',str(package/'src/main.rs'),'--extern','serde_json='+str(JSON_LIB),'-o',str(binary)]
for directory in sorted({str(f.parent) for f in DEPS.rglob('*.rlib')}|{str(f.parent) for f in DEPS.rglob('*.so')}):cmd+=['-L','dependency='+directory]
subprocess.run(cmd,check=True)
def invoke(value,args=(),success=True):
 run=subprocess.run([str(binary),*map(str,args)],input=json.dumps(value),text=True,capture_output=True)
 if success:assert run.returncode==0,run.stderr;return json.loads(run.stdout)
 assert run.returncode!=0
rng=random.Random(938221);count=0
for i in range(25):
 v=x(rng.randrange(-40,80),f'journal-{i}',rng.randrange(12),rng.choice(('Ω','tag','doc')),f'new-{i}',rng.randrange(-5,50));assert invoke(v)==reference(v);count+=1
# Persist actual emitted program across separate OS processes, with no supplied
# prior state after the first invocation. Invalid requests must preserve it.
state=O/'journal.json'
initial=x(50,'initial',3,'file','a',20);want=reference(initial);assert invoke(initial,('--state',state))==want
for j in range(5):
 new={'intake':{'units':2+j,'head':'doc','tail':str(j),'floor':30}};want=reference(dict(new,journal=want['journal']));assert invoke(new,('--state',state))==want;assert json.loads(state.read_text())==want['journal']
before=state.read_bytes();invoke({'intake':{'units':'invalid'}},('--state',state),False);assert state.read_bytes()==before
summary={'kernelSha256':hashlib.sha256(K.read_bytes()).hexdigest(),'actualEmittedSystemSha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'inferredSourceInterfacesCombined':r['independentlyWiredSourcePortCount'],'originalAcceptanceCasesAfterFreeze':len(r['independentFrozenObjectiveEvaluation']),'nativeAuthoredClarificationQuestions':clarifications,'generatedSourceFiles':len(r['generatedFiles']),'actualCompiledPortableSource':True,'independentCompleteSystemExecutions':count,'actualPersistentCrossProcessInvocations':6,'invalidInputPreservedPriorState':True,'inferredDurablePort':r['derivedStateRoundtripPort'],'device':False}
(O/'assessment.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary))
