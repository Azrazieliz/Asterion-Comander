"""Actual Control native acquisition binding-scope recursion, not a toy.
Usage: verify.py <kernel> <repo> <output> [--baseline]
Native source-only autonomous discovery, structured literal requirements,
recursive Rust enum/iterator/early-return semantics; actual rustc host.
"""
import hashlib,json,os,pathlib,re,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
root='native/control-intelligence/src/cognition';target=f'{root}/acquisition.rs'
allpaths=subprocess.check_output(['git','-C',str(repo),'ls-files',root],text=True).splitlines()
paths=sorted(p for p in allpaths if p.endswith('.rs') and pathlib.Path(p).parent.as_posix()==root)
extras=('element_fit_search.rs','program_service.rs','repository_api_scenarios.rs','source_role_learning.rs','output_visual_plan.rs','relational_report.rs','graph_formula.rs','repository_contracts.rs','repository.rs','mechanism_invention.rs','system_contract.rs','system_workflows.rs','constrained_scheduler.rs','transfer_learning.rs','system_inference.rs','integrated_product.rs','repository_probe_objective.rs','source_projection.rs','repository_probes.rs','rust_source.rs','rust_source_frontier.rs')
paths+=sorted(f'{root}/engineering/{name}' for name in extras if (repo/f'{root}/engineering/{name}').is_file())
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-native-recursive-acquisition-source-subset','files':[{'path':p,'source':v} for p,v in files.items()]}
hole={'$hole':'x','bind':{'local':'integer'}}
requirements=[({'op':'const','nested':hole},False),(hole,True),({'$hole':'x','bind':{}},False),({'a':[hole]},True),({'op':'match','pattern':hole},False),({'op':'match','body':hole},True),([{'op':'const','body':hole},{'other':None}],False),('plain',False)]
objective=' '.join(f'When value is {json.dumps(value,separators=(",",":"))}, the acquisition binds scope decision must return {str(expected).lower()}.' for value,expected in requirements)
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'targetedObjectiveProbes':True,'grant':{'steps':16384,'work':32,'memoryBytes':768<<20}}
baseline='--baseline' in sys.argv[4:];p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());return res
for i in range(100 if baseline else 500):
 res=invoke(q);assert res['ok'],res.get('error');d=res['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
(out/'diagnosis.json').write_text(json.dumps(d,indent=2))
if baseline:
 p.stdin.close();p.wait();print('Previous native recursive Rust source baseline:',d['state'],flush=True);sys.exit(0)
assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['originalSnapshotModified']==False,d['state']
selected=d['entryDiscovery']['selectedEntries'];assert len(selected)==1 and selected[0]['language']=='rust' and selected[0]['path']==target and selected[0]['symbol']=='binds_scope',selected
assert d['explicitObjectiveContractCount']==8 and d['objectiveCoveredCases']>=8 and d['objectiveContradictions']==0
source=files[target];original=re.search(r'(?m)^fn binds_scope\([^\n]*\n[\s\S]*?^\}',source).group(0)
host='use serde_json::Value;\n'+original+'\nfn main(){let args:Vec<String>=std::env::args().collect();let value:Value=serde_json::from_str(&args[1]).unwrap();println!("{}",binds_scope(&value));}\n'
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
def host_out(value):return subprocess.check_output([str(out/'actual_original'),json.dumps(value,ensure_ascii=False)],text=True).strip()=='true'
generated=[]
for report in d['sourceEntries']:
 if report['entry']['symbol']!='binds_scope':continue
 for row in report['cases']:
  value=row['input']['value'];actual=host_out(value);assert row['state']=='observed-completion' and row['output']==actual,(row,actual)
  generated.append({'nativeGeneratedInput':row['input'],'independentCompiledOriginalHostOutcome':actual})
assert len(generated)>=8
# Source-independent host cases beyond the declared structured objective.
deep={'nested':[{'one':{'two':[{'three':hole}]}}]}
rows=[None,False,True,0,'x',[],{}, {'$hole':None,'bind':{'x':False}}, {'$hole':'x','bind':[]},{'$hole':'x','bind':None},{'$hole':'x','bind':{'x':None}},{'$hole':'x','other':hole},{'op':'const','$hole':'x','bind':{'x':'int'}},{'op':'match','pattern':hole,'body':False},{'op':'match','pattern':hole,'other':{'z':hole}},deep, [None,False,hole], {'k':[{'op':'const','child':hole}, {'nest':[None,hole]}]}, {'op':'match','pattern':[hole],'ignored':[]}, {'op':'ordinary','pattern':hole}, {'op':'const','body':[hole]}, {'not_a_hole':{'binding':{}}}, {'$hole':'x'}, {'$hole':'x','bind':{'nested':{}}}, {'op':'match','pattern':hole,'body':{'op':'match','pattern':hole,'body':hole}}]
linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':{'language':'rust','path':target,'symbol':'binds_scope'},'grant':{'memoryBytes':768<<20}});assert linked['ok'],linked.get('error')
l=linked['result'];assert l['state']=='linked' and not l['ambientModuleCodeExecuted']
independent=[]
for value in rows:
 actual=host_out(value);request={'operation':'cognition.program.run','program':l['program'],'input':{'value':value},'grant':{'steps':100000,'memoryBytes':256<<20}}
 for _ in range(120):
  res=invoke(request);assert res['ok'],res.get('error');result=res['result']
  if result['state']!='suspended':break
  request={'operation':'cognition.program.resume','checkpoint':result['checkpoint'],'grant':{'steps':100000,'memoryBytes':256<<20}}
 assert result['state']=='completed' and result['result']==actual,(value,actual,result.get('blocker'))
 independent.append({'independentlyAuthoredInput':value,'compiledOriginalHostOutcome':actual,'nativeOriginalOutcome':result['result']})
p.stdin.close();p.wait()
summary={'schema':'asterion.control.actual-native-rust-recursive-acquisition-source-diagnosis/1','originalSourcePath':target,'originalSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'actualOriginalRustSourceSubsetFileCount':len(files),'originalNaturalObjective':objective,'nativeNoSuppliedEntryPoints':True,'nativeDiscoveredActualOriginalFunction':selected[0],'objectiveCoveredCases':d['objectiveCoveredCases'],'objectiveContradictions':d['objectiveContradictions'],'nativeGeneratedActualCompiledHostComparedCases':generated,'actualIndependentOriginalRustcHostCases':independent,'actualOriginalRustFunctionCompiledWithSerdeJson':True,'scope':'Actual original Control recursive binding-scope analysis across nested JSON arrays/maps, explicit source early returns and finite iterator predicates. Independent compiled original source, not a complete native repository proof.'}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(generated),'native-generated structured cases and',len(independent),'independently authored actual recursive Rust host cases.')
