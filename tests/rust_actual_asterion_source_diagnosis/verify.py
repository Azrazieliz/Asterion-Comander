"""No-entry diagnosis of Asterion's own original Rust induction code.
Usage: verify.py <kernel> <repo> <output> [--baseline]
Original repository source bytes, natural objective; independent rustc
compiles exact existing function in isolated host program.
"""
import hashlib,json,os,pathlib,re,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
target='native/control-intelligence/src/cognition/induction.rs';root='native/control-intelligence/src/cognition'
allpaths=subprocess.check_output(['git','-C',str(repo),'ls-files',root],text=True).splitlines()
paths=sorted(p for p in allpaths if p.endswith('.rs') and pathlib.Path(p).parent.as_posix()==root)
extras=('element_fit_search.rs','program_service.rs','repository_api_scenarios.rs','source_role_learning.rs','output_visual_plan.rs','relational_report.rs','graph_formula.rs','repository_contracts.rs','repository.rs','mechanism_invention.rs','system_contract.rs','system_workflows.rs','constrained_scheduler.rs','transfer_learning.rs','system_inference.rs','integrated_product.rs','repository_probe_objective.rs','source_projection.rs','repository_probes.rs','rust_source.rs')
paths+=sorted(f'{root}/engineering/{name}' for name in extras if (repo/f'{root}/engineering/{name}').is_file())
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-native-Rust-cognition-source-subset','files':[{'path':p,'source':v} for p,v in files.items()]}
objective=('When wanted is "any", the induction compatible decision must return true. '
'When actual is "any", the induction compatible decision must return true. '
'When wanted is "number" and actual is "integer", the induction compatible decision must return true. '
'When wanted is "integer" and actual is "number", the induction compatible decision must return false. '
'When wanted is "string" and actual is "boolean", the induction compatible decision must return false. '
'When wanted is equal to actual, the induction compatible decision must return true.')
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'targetedObjectiveProbes':True,'grant':{'steps':16384,'work':32,'memoryBytes':768<<20}}
baseline='--baseline' in sys.argv[4:];p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(100 if baseline else 500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
p.stdin.close();p.wait();(out/'result.json').write_text(json.dumps(d,indent=2))
if baseline:
 print('Previous native Rust discovery baseline:',d['state'],flush=True);sys.exit(0)
assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['originalSnapshotModified']==False,d['state']
selected=d['entryDiscovery']['selectedEntries'];assert len(selected)==1 and selected[0]['language']=='rust' and selected[0]['path']==target and selected[0]['symbol']=='compatible',selected
assert d['explicitObjectiveContractCount']==6 and d['objectiveCoveredCases']>=6 and d['objectiveContradictions']==0
source=files[target];original=re.search(r'(?m)^fn compatible\([^\n]*\) -> bool \{[\s\S]*?^\}',source).group(0)
host=original+'\nfn main(){let args:Vec<String>=std::env::args().collect();println!("{}",compatible(&args[1], &args[2]));}\n'
(out/'actual_original.rs').write_text(host,encoding='utf-8')
toolchain=k.parents[2];env=dict(os.environ)
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
rustc=env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
subprocess.run([rustc,'--edition=2021',str(out/'actual_original.rs'),'-o',str(out/'actual_original')],env=env,check=True)
observations=[]
for report in d['sourceEntries']:
 if report['entry']['symbol']!='compatible':continue
 for row in report['cases']:
  args=row['input'];actual=subprocess.check_output([str(out/'actual_original'),args['wanted'],args['actual']],text=True).strip()=='true'
  assert row['state']=='observed-completion' and row['output']==actual,(row,actual)
  observations.append({'nativeGeneratedInput':args,'independentCompiledOriginalHostOutcome':actual})
assert len(observations)>=6
summary={'schema':'asterion.control.actual-native-rust-own-source-diagnosis/1','originalSourcePath':target,'originalSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'actualOriginalRustSourceSubsetFileCount':len(files),'originalNaturalObjective':objective,'nativeNoSuppliedEntryPoints':True,'nativeDiscoveredActualOriginalFunction':selected[0],'objectiveCoveredCases':d['objectiveCoveredCases'],'objectiveContradictions':d['objectiveContradictions'],'actualOriginalSourceFunctionCompiledByIndependentRustc':True,'nativeGeneratedActualCompiledHostComparedCases':observations,'scope':'Actual original Control induction compatibility function, not a surrogate; native no-entry diagnosis of typed Rust source subset; independent exact original source rustc execution. No entire repository proof.'}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print('Verified',len(observations),'native-generated actual original Rust cognition cases against independently compiled original function.')
