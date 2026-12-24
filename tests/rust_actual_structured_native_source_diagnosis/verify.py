"""Actual Control native relational computation: Rust serde_json Option,
lexical tuple closure and exhaustive match semantics from exact source.
Usage: verify.py <kernel> <repo> <output> [--baseline]
Independent actual original Rust function compiled with the existing
toolchain's serde_json crate, no native host module execution.
"""
import hashlib,json,os,pathlib,re,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
root='native/control-intelligence/src/cognition';target=f'{root}/engineering/relational_report.rs'
allpaths=subprocess.check_output(['git','-C',str(repo),'ls-files',root],text=True).splitlines()
paths=sorted(p for p in allpaths if p.endswith('.rs') and pathlib.Path(p).parent.as_posix()==root)
extras=('element_fit_search.rs','program_service.rs','repository_api_scenarios.rs','source_role_learning.rs','output_visual_plan.rs','relational_report.rs','graph_formula.rs','repository_contracts.rs','repository.rs','mechanism_invention.rs','system_contract.rs','system_workflows.rs','constrained_scheduler.rs','transfer_learning.rs','system_inference.rs','integrated_product.rs','repository_probe_objective.rs','source_projection.rs','repository_probes.rs','rust_source.rs','rust_source_frontier.rs')
paths+=sorted(f'{root}/engineering/{name}' for name in extras if (repo/f'{root}/engineering/{name}').is_file())
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-native-relational-source-subset','files':[{'path':p,'source':v} for p,v in files.items()]}
objective=('When op is "lt" and a is 1 and b is 3, the relational report comparison decision must return true. '
'When op is "gt" and a is 1 and b is 3, the relational report comparison decision must return false. '
'When op is "le" and a is 3 and b is 3, the relational report comparison decision must return true. '
'When op is "ge" and a is 3 and b is 3, the relational report comparison decision must return true. '
'When op is "eq" and a is true and b is true, the relational report comparison decision must return true. '
'When op is "lt" and a is "1" and b is 3, the relational report comparison decision must return false. '
'When op is "lt" and a is null and b is 3, the relational report comparison decision must return false. '
'When op is "unknown" and a is 1 and b is 1, the relational report comparison decision must return false.')
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'targetedObjectiveProbes':True,'grant':{'steps':16384,'work':32,'memoryBytes':768<<20}}
baseline='--baseline' in sys.argv[4:];direct_only='--direct-only' in sys.argv[4:];p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());return res
if not direct_only:
 for i in range(100 if baseline else 500):
  res=invoke(q);assert res['ok'],res.get('error');d=res['result']
  if d['complete']:break
  q['checkpoint']=d['checkpoint']
  if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
 (out/'diagnosis.json').write_text(json.dumps(d,indent=2))
 if baseline:
  p.stdin.close();p.wait();print('Previous native structured Rust source baseline:',d['state'],flush=True);sys.exit(0)
 assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['originalSnapshotModified']==False,d['state']
 selected=d['entryDiscovery']['selectedEntries'];assert len(selected)==1 and selected[0]['language']=='rust' and selected[0]['path']==target and selected[0]['symbol']=='cmp',selected
 assert d['explicitObjectiveContractCount']==8 and d['objectiveCoveredCases']>=8 and d['objectiveContradictions']==0
else:
 d={'state':'direct-core-only','sourceEntries':[],'objectiveCoveredCases':0,'objectiveContradictions':0};selected=[]
source=files[target];original=re.search(r'(?m)^fn cmp\([^\n]*$',source).group(0)
host='use serde_json::Value;\n'+original+'\nfn main(){let args:Vec<String>=std::env::args().collect();let a:Value=serde_json::from_str(&args[2]).unwrap();let b:Value=serde_json::from_str(&args[3]).unwrap();println!("{}",cmp(&args[1], &a, &b));}\n'
(out/'actual_original.rs').write_text(host,encoding='utf-8')
toolchain=k.parents[2];env=dict(os.environ)
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
rustc=env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
libs=sorted((toolchain/'target/debug').rglob('libserde_json-*.rlib'));assert libs,'existing serde_json host rlib unavailable'
dep_dirs=sorted({str(path.parent) for path in (toolchain/'target/debug').rglob('*.rlib')})
cmd=[rustc,'--edition=2021',str(out/'actual_original.rs'),'--extern',f'serde_json={libs[0]}','-o',str(out/'actual_original')]
for directory in dep_dirs:cmd.extend(['-L',f'dependency={directory}'])
subprocess.run(cmd,env=env,check=True)
def host_out(input):
 return subprocess.check_output([str(out/'actual_original'),input['op'],json.dumps(input['a'],ensure_ascii=False),json.dumps(input['b'],ensure_ascii=False)],text=True).strip()=='true'
generated=[]
for report in d['sourceEntries']:
 if report['entry']['symbol']!='cmp':continue
 for row in report['cases']:
  actual=host_out(row['input']);assert row['state']=='observed-completion' and row['output']==actual,(row,actual)
  generated.append({'nativeGeneratedInput':row['input'],'independentCompiledOriginalHostOutcome':actual})
if not direct_only:assert len(generated)>=8
# Additional independently authored original host behavior on structured JSON,
# signed extrema, explicit unsigned outside i64, floating/integer distinction,
# nonnumeric values, unknown match arm and exact nested object equality.
entry={'language':'rust','path':target,'symbol':'cmp'}
linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':{'memoryBytes':768<<20}});assert linked['ok'],linked.get('error')
l=linked['result'];assert l['state']=='linked' and not l['ambientModuleCodeExecuted']
rows=[('eq',{'x':[1,'a',None]},{'x':[1,'a',None]}),('eq',{'x':[1]},{'x':[2]}),('eq',1,1.0),('eq',False,0),('eq',None,None),('lt',-(2**63),2**63-1),('gt',2**63-1,-1),('ge',2**63-1,2**63-1),('le',-(2**63),-(2**63)),('lt',2**63,2**64-1),('gt',2**64-1,0),('lt',0,2**64-1),('lt',1.0,2),('gt',3,2.0),('le',False,0),('ge',0,False),('lt','1',2),('lt',None,2),('le',[],[]),('gt',{},{}),('unknown',1,1),('eq','α','α'),('eq','é','é'),('lt',-5,-2)]
independent=[]
for op,a,b in rows:
 input={'op':op,'a':a,'b':b};actual=host_out(input)
 request={'operation':'cognition.program.run','program':l['program'],'input':input,'grant':{'steps':100000,'memoryBytes':256<<20}}
 for _ in range(80):
  res=invoke(request);assert res['ok'],res.get('error');result=res['result']
  if result['state']!='suspended':break
  request={'operation':'cognition.program.resume','checkpoint':result['checkpoint'],'grant':{'steps':100000,'memoryBytes':256<<20}}
 assert result['state']=='completed' and result['result']==actual,(input,actual,result.get('blocker'))
 independent.append({'independentlyAuthoredInput':input,'compiledOriginalHostOutcome':actual,'nativeOriginalOutcome':result['result']})
p.stdin.close();p.wait()
summary={'schema':'asterion.control.actual-native-rust-structured-relational-source-diagnosis/1','originalSourcePath':target,'originalSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'actualOriginalRustSourceSubsetFileCount':len(files),'originalNaturalObjective':objective,'nativeNoSuppliedEntryPoints':not direct_only,'nativeDiscoveredActualOriginalFunction':selected[0] if selected else None,'objectiveCoveredCases':d['objectiveCoveredCases'],'objectiveContradictions':d['objectiveContradictions'],'nativeGeneratedActualCompiledHostComparedCases':generated,'actualIndependentOriginalRustcHostCases':independent,'actualOriginalRustFunctionCompiledWithSerdeJson':True,'scope':'Actual original Control relational comparison code, exact serde_json Value match/Option/zip/tuple closure semantics, independent compiled host; no entire Rust engine qualification.'}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(generated),'native-generated and',len(independent),'independently authored exact original compiled Rust structured cases.')
