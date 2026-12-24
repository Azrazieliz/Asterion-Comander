"""Actual Control native cross-domain field/error interfaces. Broad natural
roles only; exact original source dynamic key and lazy formatted Result
errors inferred and sampled natively, independent actual Rust host.
"""
import hashlib,json,os,pathlib,re,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
root='native/control-intelligence/src/cognition'
paths=sorted(p for p in subprocess.check_output(['git','-C',str(repo),'ls-files',root],text=True).splitlines() if p.endswith('.rs') and pathlib.Path(p).parent.as_posix()==root)
extras=('element_fit_search.rs','program_service.rs','repository_api_scenarios.rs','source_role_learning.rs','output_visual_plan.rs','relational_report.rs','graph_formula.rs','repository_contracts.rs','repository.rs','mechanism_invention.rs','system_contract.rs','system_workflows.rs','constrained_scheduler.rs','transfer_learning.rs','system_inference.rs','integrated_product.rs','repository_probe_objective.rs','source_projection.rs','repository_probes.rs','rust_source.rs','rust_source_frontier.rs')
paths+=sorted(f'{root}/engineering/{name}' for name in extras if (repo/f'{root}/engineering/{name}').is_file())
files={p:(repo/p).read_text(encoding='utf-8') for p in paths}
targets={'hybrid_workflow':f'{root}/hybrid_workflow.rs','native_skill_observation':f'{root}/native_skill_observation.rs'}
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-native-original-dynamic-source-result-subset','files':[{'path':p,'source':v} for p,v in files.items()]}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
diagnoses={}
for name,target in targets.items():
 objective=f'Investigate the {name.replace("_"," ")} field behavior.'
 q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'observeSourceBehavior':True,'targetedObjectiveProbes':True,'grant':{'steps':100000,'work':32,'memoryBytes':768<<20}}
 for i in range(500):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['complete']:break
  q['checkpoint']=d['checkpoint']
  if i%10==0:print(name,'step',i,d.get('progress'),flush=True)
 (out/f'{name}-native.json').write_text(json.dumps(d,indent=2))
 assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['explicitObjectiveContractCount']==0,d['state']
 sel=d['entryDiscovery']['selectedEntries'];assert len(sel)==1 and sel[0]['path']==target and sel[0]['symbol']=='field',sel
 report=d['sourceEntries'][0];e=report['sourceDerivedStructureEvidence']
 assert any(r['containerPath']==['v'] and r['keyInputPath']==['k'] and 'dynamic-field-access' in r['observations'] for r in e['sourceObservedDynamicAccesses']),e
 diagnoses[name]=d
p.stdin.close();p.wait()
host=''
for name,target in targets.items():
 original=re.search(r'(?m)^fn field\([^\n]*',files[target])
 if original is None:original=re.search(r"(?m)^fn field<'a>\([^\n]*",files[target])
 assert original,target
 host+=f'mod {name} {{ use serde_json::{{json,Value}};\n'+original.group(0)+'\npub fn run(v:&Value,k:&str)->Value{match field(v,k){Ok(x)=>json!({"variant":"Ok","value":x}),Err(e)=>json!({"variant":"Err","error":e})}}}\n'
host+='''fn main(){let args:Vec<String>=std::env::args().collect();let v:serde_json::Value=serde_json::from_str(&args[2]).unwrap();let key=&args[3];let out=match args[1].as_str(){"hybrid_workflow"=>hybrid_workflow::run(&v,key),"native_skill_observation"=>native_skill_observation::run(&v,key),_=>unreachable!()};println!("{}",out);}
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
results={}
for name,d in diagnoses.items():
 report=d['sourceEntries'][0];cases=[]
 for case in report['cases']:
  val,key=case['input']['v'],case['input']['k'];actual=json.loads(subprocess.check_output([str(out/'actual_original'),name,json.dumps(val,ensure_ascii=False),key],text=True));assert case['state']=='observed-completion' and case['output']==actual,(name,case,actual)
  cases.append({'nativeGeneratedInput':case['input'],'compiledOriginalHostOutcome':actual})
 errors={r['compiledOriginalHostOutcome']['error'] for r in cases if r['compiledOriginalHostOutcome']['variant']=='Err'}
 assert len(errors)>=3 and any(r['compiledOriginalHostOutcome']['variant']=='Ok' for r in cases)
 assert any(r['nativeGeneratedInput']['k']=='αβ' and r['compiledOriginalHostOutcome']['variant']=='Ok' for r in cases)
 results[name]={'sourcePath':targets[name],'sourceSha256':hashlib.sha256(files[targets[name]].encode()).hexdigest(),'sourceDerivedStructureEvidence':report['sourceDerivedStructureEvidence'],'nativeGeneratedHostComparedCases':cases}
summary={'schema':'asterion.control.actual-native-rust-dynamic-result-source-diagnosis/1','actualOriginalSourceFiles':len(files),'nativeNoOwnerInputsOrExpectedOutputs':True,'actualExactOriginalRustcHostCompilation':True,'sourceDistinctOriginalRoles':results,'intendedCorrectnessEstablished':False}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print({name:len(r['nativeGeneratedHostComparedCases']) for name,r in results.items()},'exact dynamic field and lazy formatted error host outcomes matched.')
