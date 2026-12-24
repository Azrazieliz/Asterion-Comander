"""Actual Control original bounded scheduling algorithm, multiple mutable owned
sets/vectors, stable ordering and finite monotonic while lowered to pure state.
No owner-supplied entry, examples or outputs; independent exact host graph
construction and independently authored larger graph cases.
"""
import hashlib,json,os,pathlib,re,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
root='native/control-intelligence/src/cognition';target=f'{root}/hybrid_workflow_scheduling.rs'
paths=sorted(p for p in subprocess.check_output(['git','-C',str(repo),'ls-files',root],text=True).splitlines() if p.endswith('.rs') and pathlib.Path(p).parent.as_posix()==root)
extras=('element_fit_search.rs','program_service.rs','repository_api_scenarios.rs','source_role_learning.rs','output_visual_plan.rs','relational_report.rs','graph_formula.rs','repository_contracts.rs','repository.rs','mechanism_invention.rs','system_contract.rs','system_workflows.rs','constrained_scheduler.rs','transfer_learning.rs','system_inference.rs','integrated_product.rs','repository_probe_objective.rs','source_projection.rs','repository_probes.rs','rust_source.rs','rust_source_frontier.rs')
paths+=sorted(f'{root}/engineering/{name}' for name in extras if (repo/f'{root}/engineering/{name}').is_file())
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-native-original-scheduling-collection-source-subset','files':[{'path':p,'source':v} for p,v in files.items()]}
objective='Investigate the hybrid workflow scheduling schedule behavior.'
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'observeSourceBehavior':True,'targetedObjectiveProbes':True,'grant':{'steps':100000,'work':32,'memoryBytes':768<<20}}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
for i in range(500):
 d=invoke(q)
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
(out/'native.json').write_text(json.dumps(d,indent=2))
assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['explicitObjectiveContractCount']==0,d['state']
selected=d['entryDiscovery']['selectedEntries'];assert len(selected)==1 and selected[0]['path']==target and selected[0]['symbol']=='schedule',selected
report=d['sourceEntries'][0];e=report['sourceDerivedStructureEvidence']
assert any(r['arrayPath']==['nodes'] and {'field':'id'} in r['elementPath'] for r in e['sourceObservedArrayElementAccesses']),e
assert any(r['arrayPath']==['links'] and {'field':'fromNode'} in r['elementPath'] for r in e['sourceObservedArrayElementAccesses']),e
assert any(r['arrayPath']==['links'] and {'field':'toNode'} in r['elementPath'] for r in e['sourceObservedArrayElementAccesses']),e
source=files[target];key=re.search(r'(?m)^fn key\([^\n]*',source).group(0);original=re.search(r'(?m)^pub\(crate\) fn dependencies\([^\n]*\n[\s\S]*?^\}',source).group(0);schedule=re.search(r'(?m)^pub\(crate\) fn schedule\([^\n]*\n[\s\S]*?^\}',source).group(0)
host='''use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
'''+key+'\n'+original+'\n'+schedule+'''
fn main(){let args:Vec<String>=std::env::args().collect();let v:Value=serde_json::from_str(&args[1]).unwrap();let outcome=match schedule(v["nodes"].as_array().unwrap().clone(),v["links"].as_array().unwrap()){Ok(x)=>json!({"variant":"Ok","value":x}),Err(e)=>json!({"variant":"Err","error":e})};println!("{}",outcome);}
'''
(out/'actual_original.rs').write_text(host,encoding='utf-8')
toolchain=k.parents[2];env=dict(os.environ)
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
rustc=env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
libs=sorted((toolchain/'target/debug').rglob('libserde_json-*.rlib'));assert libs
dep_dirs=sorted({str(path.parent) for path in (toolchain/'target/debug').rglob('*.rlib')})
cmd=[rustc,'--edition=2021',str(out/'actual_original.rs'),'--extern',f'serde_json={libs[0]}','-o',str(out/'actual_original')]
for directory in dep_dirs:cmd.extend(['-L',f'dependency={directory}'])
subprocess.run(cmd,env=env,check=True)
def actual(data):return json.loads(subprocess.check_output([str(out/'actual_original'),json.dumps(data,ensure_ascii=False)],text=True))
generated=[]
for case in report['cases']:
 data=case['input'];result=actual(data);assert case['state']=='observed-completion' and case['output']==result,(case,result)
 generated.append({'nativeGeneratedInput':data,'exactCompiledOriginalHostOutcome':result})
assert {r['exactCompiledOriginalHostOutcome']['variant'] for r in generated}=={'Ok','Err'}
assert any(r['exactCompiledOriginalHostOutcome']['variant']=='Ok' and len(r['exactCompiledOriginalHostOutcome']['value'][0])>=2 for r in generated),generated
# Larger independent actual host cases: connected nodes, multiple dependency
# families, duplicate insertion, lexical escaped/Unicode ordering, early
# errors from different loop stages, and actual ignored nonarray after.
def node(id,after=None,kind='native'):return {'id':id,'kind':kind,**({} if after is None else {'after':after})}
def link(a,b):return {'fromNode':a,'toNode':b}
def case(n,l=[]):return {'nodes':n,'links':l}
independent_inputs=[
 case([]),case([node('a')]),case([node('a'),node('b')],[link('a','b')]),
 case([node('a'),node('b',['a']),node('c',['a','b'])],[link('a','c'),link('b','c')]),
 case([node('a'),node('b',['a','a'])],[link('a','b'),link('a','b')]),
 case([node('a'),node('a')]),case([{}]),case([node('')]),case([node(7)]),
 case([node('a',['a'])]),case([node('a',['missing'])]),case([node('a',[None])]),case([node('a',{'x':1})]),
 case([node('a'),node('b')],[link('missing','b')]),case([node('a'),node('b')],[link('a','missing')]),
 case([node('a'),node('b')],[link('a','a')]),case([node('a'),node('b')],[{'toNode':'b'}]),
 case([node('a'),node('b')],[{'fromNode':'a'}]),case([node('a'),node('b')],[link('b','a'),link('a','b')]),
 case([node('\\'),node('"'),node('\n'),node('α'),node('😀'),node('end',['😀','α','"','\\','\n'])]),
 case([node(f'n{i}',[f'n{i-1}'] if i else None) for i in range(35)],[link('n0',f'n{i}') for i in range(1,35)]),
 case([node('a'),node('b')],[link('a','b'),link('a','bad')]),
 case([node('a',kind='native'),node('b',kind='read'),node('c',kind='native'),node('d',kind='read')]),
 case([node('a',kind='native'),node('b',kind='read'),node('c',['a','b'],'read'),node('d',['a'],'native')]),
 case([node('a',['b']),node('b',['a'])]),
]
linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':{'language':'rust','path':target,'symbol':'schedule'},'grant':{'memoryBytes':768<<20}});assert linked['state']=='linked' and not linked['ambientModuleCodeExecuted']
assert any(r.get('growingVector')=='result' and r.get('immutableBoundCollection')=='nodes' for r in linked['originalEntryBinding']['originalStateControlProofs']),linked['originalEntryBinding']
independent=[]
for data in independent_inputs:
 expected=actual(data);request={'operation':'cognition.program.run','program':linked['program'],'input':data,'grant':{'steps':100000,'primitiveWork':10000000,'memoryBytes':512<<20}}
 for _ in range(120):
  result=invoke(request)
  if result['state']!='suspended':break
  request={'operation':'cognition.program.resume','checkpoint':result['checkpoint'],'grant':{'steps':100000,'primitiveWork':10000000,'memoryBytes':512<<20}}
 assert result['state']=='completed' and result['result']==expected,(data,expected,result.get('result'),result.get('blocker'))
 independent.append({'independentlyAuthoredGraphInput':data,'compiledOriginalHostOutcome':expected,'nativeOriginalOutcome':result['result']})
p.stdin.close();p.wait()
summary={'schema':'asterion.control.actual-native-rust-bounded-stable-scheduling-source/1','originalSourcePath':target,'originalSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'actualOriginalRustSourceSubsetFileCount':len(files),'nativeNoOwnerEntryInputsOrOutputs':True,'sourceDerivedStructureEvidence':e,'nativeGeneratedActualHostComparedCases':generated,'actualIndependentOriginalRustcHostCases':independent,'actualOriginalRustFunctionCompiledWithSerdeJson':True,'nativePureLocalStateTransition':True,'nativeOriginalMonotonicLoopProofs':linked['originalEntryBinding']['originalStateControlProofs'],'actualDeviceOrAmbientCodeExecuted':False,'intendedCorrectnessEstablished':False}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(generated),'source-derived graph inputs and',len(independent),'independently authored actual original Rust source host bounded scheduling cases.')
