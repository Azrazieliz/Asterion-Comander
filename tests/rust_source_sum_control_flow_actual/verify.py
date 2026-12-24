"""Actual Control original scheduling error Result and connected owned Rust
Result/Option workflow. No owner-supplied entry paths, inputs or outputs.
Separately compile exact original source using rustc and compare tagged values.
"""
import hashlib,json,os,pathlib,re,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
root='native/control-intelligence/src/cognition';target=f'{root}/hybrid_workflow_scheduling.rs'
allpaths=subprocess.check_output(['git','-C',str(repo),'ls-files',root],text=True).splitlines()
paths=sorted(p for p in allpaths if p.endswith('.rs') and pathlib.Path(p).parent.as_posix()==root)
extras=('element_fit_search.rs','program_service.rs','repository_api_scenarios.rs','source_role_learning.rs','output_visual_plan.rs','relational_report.rs','graph_formula.rs','repository_contracts.rs','repository.rs','mechanism_invention.rs','system_contract.rs','system_workflows.rs','constrained_scheduler.rs','transfer_learning.rs','system_inference.rs','integrated_product.rs','repository_probe_objective.rs','source_projection.rs','repository_probes.rs','rust_source.rs','rust_source_frontier.rs')
paths+=sorted(f'{root}/engineering/{name}' for name in extras if (repo/f'{root}/engineering/{name}').is_file())
real={p:(repo/p).read_text(encoding='utf-8') for p in paths}
fixture={
'src/lib.rs':'pub mod input; pub mod gate; pub mod report; pub mod optional;',
'src/input.rs':'''use serde_json::Value;
pub fn ready(v:&Value)->Result<bool,String>{let x=v["ready"].as_bool().ok_or("missing ready")?;Ok(x)}
''',
'src/gate.rs':'''use serde_json::Value;use crate::input::ready;
pub fn gate(v:&Value)->Result<bool,String>{let allowed=ready(v)?;if !allowed{return Err("not ready".into());}let enabled=v["enabled"].as_bool().ok_or("missing enabled")?;Ok(enabled)}
''',
'src/report.rs':'''use serde_json::{json,Value};use crate::gate::gate;
pub fn workflow_report(v:&Value)->Result<Value,String>{let allowed=gate(v)?;Ok(json!({"allowed":allowed}))}
''',
'src/optional.rs':'''use serde_json::{json,Value};
pub fn optional_ready(v:&Value)->Option<bool>{let x=v["optional"].as_bool()?;Some(x)}
pub fn optional_report(v:&Value)->Value{match optional_ready(v){Some(v)=>json!({"known":true,"value":v}),None=>json!({"known":false})}}
''',
}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def diagnose(files,objective,path,symbol):
 snapshot={'repositoryId':'Azrazieliz/Asterion-Comander' if files is real else 'fixture/connected-fallible-rust-workflow','revision':'exact-source-sum-control-flow','files':[{'path':p,'source':v} for p,v in files.items()]}
 q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'diagnoseOnly':True,'observeSourceBehavior':True,'targetedObjectiveProbes':True,'grant':{'steps':100000,'work':32,'memoryBytes':768<<20}}
 for i in range(500):
  d=invoke(q)
  if d['complete']:break
  q['checkpoint']=d['checkpoint']
  if i%10==0:print(symbol,'step',i,d.get('progress'),flush=True)
 (out/f'{symbol}-native.json').write_text(json.dumps(d,indent=2))
 assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'] and d['explicitObjectiveContractCount']==0,d['state']
 sel=d['entryDiscovery']['selectedEntries'];assert len(sel)==1 and sel[0]['path']==path and sel[0]['symbol']==symbol,sel
 return d
actual=diagnose(real,'Investigate the hybrid workflow scheduling key behavior.',target,'key')
partial='--partial' in sys.argv[4:]
connected=None if partial else diagnose(fixture,'Investigate the workflow report behavior.','src/report.rs','workflow_report')
optional=diagnose(fixture,'Investigate the optional report behavior.','src/optional.rs','optional_report')
toolchain=k.parents[2];env=dict(os.environ)
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
rustc=env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
libs=sorted((toolchain/'target/debug').rglob('libserde_json-*.rlib'));assert libs
dep_dirs=sorted({str(path.parent) for path in (toolchain/'target/debug').rglob('*.rlib')})
original=re.search(r'(?m)^fn key\([^\n]*',real[target]).group(0)
for path,src in fixture.items():
 dest=out/path;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_text(src)
host='''use serde_json::{json,Value};
#[path="src/input.rs"] mod input;
#[path="src/gate.rs"] mod gate;
#[path="src/report.rs"] mod report;
#[path="src/optional.rs"] mod optional;
'''+original+'''
fn main(){let args:Vec<String>=std::env::args().collect();let v:Value=serde_json::from_str(&args[2]).unwrap();
let outcome=match args[1].as_str(){
 "key"=>match key(&v){Ok(x)=>json!({"variant":"Ok","value":x}),Err(e)=>json!({"variant":"Err","error":e})},
 "workflow_report"=>match report::workflow_report(&v){Ok(x)=>json!({"variant":"Ok","value":x}),Err(e)=>json!({"variant":"Err","error":e})},
 "optional_report"=>optional::optional_report(&v),_=>unreachable!()};
 println!("{}",outcome);}
'''
(out/'host.rs').write_text(host)
cmd=[rustc,'--edition=2021',str(out/'host.rs'),'--extern',f'serde_json={libs[0]}','-o',str(out/'actual_original')]
for directory in dep_dirs:cmd.extend(['-L',f'dependency={directory}'])
subprocess.run(cmd,env=env,check=True)
rows={}
for name,d in [('key',actual),('workflow_report',connected),('optional_report',optional)]:
 if d is None:continue
 observed=[]
 for case in d['sourceEntries'][0]['cases']:
  data=case['input']['v'];host=json.loads(subprocess.check_output([str(out/'actual_original'),name,json.dumps(data,ensure_ascii=False)],text=True));assert case['state']=='observed-completion' and case['output']==host,(name,case,host)
  observed.append({'sourceGeneratedInput':data,'exactCompiledHostOutput':host})
 rows[name]=observed
assert {r['exactCompiledHostOutput']['variant'] for r in rows['key']}=={'Ok','Err'}
if not partial:
 assert {r['exactCompiledHostOutput']['variant'] for r in rows['workflow_report']}=={'Ok','Err'}
 assert {r['exactCompiledHostOutput'].get('error') for r in rows['workflow_report']}>= {'missing ready','not ready','missing enabled'}
assert {r['exactCompiledHostOutput']['known'] for r in rows['optional_report']}=={True,False}
p.stdin.close();p.wait()
summary={'schema':'asterion.control.actual-rust-sum-control-flow/1','originalSourcePath':target,'originalSourceSha256':hashlib.sha256(real[target].encode()).hexdigest(),'actualOriginalRustSourceSubsetFileCount':len(real),'fixtureSourceCount':len(fixture),'connectedResultPropagationQualified':not partial,'noOwnerSuppliedInputsOrExpectedOutputs':True,'actualCompiledOriginalHostParityByRole':rows,'sourceTaggedSumProjection':'Ok/Err exact variant, payload/error; Some/None matches retained absence; static source-owned calls with explicit ? propagation','independentIntendedCorrectnessEstablished':False,'actualHostCompilation':True}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));print({name:len(rs) for name,rs in rows.items()},'all actual compiled host outcomes matched.')
