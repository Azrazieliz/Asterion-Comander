"""Resource-separated C/C++ source compiler qualification. This does not
claim the full newly integrated Control binary compiled. It compiles the exact
new source module, exact original shared lexer and original WP09 digest library
in a small standalone adapter. Source semantic analysis and program execution
are performed by the already verified actual native Control kernel. Existing
fixture original host C/C++ independently compiled by GCC/G++ is compared.
Usage: standalone_preflight.py <existing-kernel> <repo> <fixture-output> <output>
Generate fixture-output using verify.py ... --host-baseline-only first.
"""
import hashlib,itertools,json,os,pathlib,shutil,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();fixtures=pathlib.Path(sys.argv[3]).resolve();out=pathlib.Path(sys.argv[4]).resolve();out.mkdir(parents=True,exist_ok=True)
source_root=repo/'native/control-intelligence/src';compiler=repo/'native/control-source-compiler/src'
engineering=(source_root/'cognition/engineering.rs').read_text();a=engineering.index('pub(crate) fn resident_bytes(');b=engineering.index('\n#[derive',a);resident=engineering[a:b]
source_pins={str(p.relative_to(repo)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (compiler/'lib.rs',compiler/'lexer.rs',compiler/'typescript.rs',compiler/'c_values.rs')}
module_sha=source_pins[str((compiler/'c_values.rs').relative_to(repo))]
wrapper=out/'standalone.rs';wrapper.write_text('''extern crate serde_json;extern crate asterion_store;extern crate control_source_compiler;
use serde_json::{Value,json};use std::io::Write;
'''+resident+'''
fn analyze_program(program:&Value)->Result<Value,String>{
 let kernel=std::env::var("CONTROL_PREEXISTING_KERNEL").map_err(|e|e.to_string())?;let mut child=std::process::Command::new(kernel).arg("--host-continuation").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().map_err(|e|e.to_string())?;
 let request=json!({"operation":"cognition.engineering.analyze","program":program});
 writeln!(child.stdin.take().ok_or("E_STATE: actual existing native analysis adapter")?,"{}",request).map_err(|e|e.to_string())?;
 let result=child.wait_with_output().map_err(|e|e.to_string())?;if !result.status.success(){return Err("E_STATE: actual existing native analysis failed".into())}let envelope:Value=serde_json::from_slice(&result.stdout).map_err(|e|e.to_string())?;if envelope["ok"]!=true{return Err(envelope["error"].as_str().unwrap_or("actual analysis unavailable").into())}Ok(envelope["result"].clone())}
struct ActualKernelHost;
impl control_source_compiler::HostSemantics for ActualKernelHost{
 fn digest(&self,domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
 fn resident_bytes(&self,v:&Value)->Result<u64,String>{resident_bytes(v)}
 fn validate_projection(&self,_:&Value)->Result<(),String>{Err("E_UNSUPPORTED: C-only standalone preflight does not qualify separate projection validation".into())}
 fn pure_closed(&self,p:&Value)->Result<(),String>{let r=analyze_program(p)?;if r["pure"]==true&&r["lexicallyClosed"]==true&&r["callsWellBound"]==true{Ok(())}else{Err("E_SCOPE: actual native analysis did not establish a closed program".into())}}
 fn analyze_program(&self,p:&Value)->Result<Value,String>{analyze_program(p)}
}
fn main(){use std::io::Read;let mut input=String::new();std::io::stdin().read_to_string(&mut input).unwrap();let q=serde_json::from_str(&input).unwrap();println!("{}",match control_source_compiler::c_values::import(&ActualKernelHost,&q,&std::sync::atomic::AtomicBool::new(false)){Ok(v)=>v,Err(e)=>serde_json::json!({"error":e})});}''')
toolchain=k.parents[2];env=dict(os.environ);env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'));env.setdefault('CARGO_HOME',str(toolchain/'cargo'));env['CONTROL_PREEXISTING_KERNEL']=str(k)
rustc=pathlib.Path(env['CARGO_HOME'])/'bin/rustc';assert rustc.is_file();debug=toolchain/'target/debug';serde=next(debug.rglob('libserde_json-*.rlib'));sha2=next(debug.rglob('libsha2-*.rlib'));store=next(debug.rglob('libasterion_store.rlib'));dep_dirs=sorted({str(p.parent) for p in debug.rglob('*.rlib')});native_dirs=sorted({str(p.parent) for p in debug.rglob('*.a')});exe=out/'standalone_source_compiler';compiler_lib=out/'libcontrol_source_compiler.rlib'
base=[str(rustc),'--edition=2021','-C','debuginfo=0','-C','codegen-units=32']
dependencies=[arg for d in dep_dirs for arg in ('-L',f'dependency={d}')]
subprocess.run(base+['--crate-name','control_source_compiler','--crate-type=rlib',str(compiler/'lib.rs'),'--extern',f'serde_json={serde}','--extern',f'sha2={sha2}','-o',str(compiler_lib)]+dependencies,env=env,check=True)
cmd=base+[str(wrapper),'--extern',f'serde_json={serde}','--extern',f'asterion_store={store}','--extern',f'control_source_compiler={compiler_lib}','-o',str(exe)]+dependencies
for dep in native_dirs:cmd.extend(['-L',f'native={dep}'])
subprocess.run(cmd,env=env,check=True)
assert all(hashlib.sha256((repo/p).read_bytes()).hexdigest()==sha for p,sha in source_pins.items())
proc=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'steps':100000,'primitiveWork':10000000,'memoryBytes':512<<20}
def invoke(q):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res;return res['result']
reports=[]
for lang in ('c','cpp'):
 folder=fixtures/lang;manifest=json.loads((folder/'source-manifest.json').read_text());host=folder/'actual_original';assert host.is_file()
 for row in manifest['files']:
  if row['path'].startswith('src/'):assert (folder/row['path']).read_text()==row['source']
 ext='.c' if lang=='c' else '.cpp';entry={'language':lang,'path':f'src/aggregate{ext}','symbol':'packetSummaryAggregation'}
 linked=json.loads(subprocess.check_output([exe],input=json.dumps({'snapshot':manifest,'entry':entry,'grant':grant}),text=True,env=env));assert 'error' not in linked,linked
 (out/(lang+'-linked.json')).write_text(json.dumps(linked,indent=2));assert len(linked['sourceClosure'])==4 and len(linked['resolvedSymbols'])==3 and linked['originalEntryBinding']['originalFiniteLoopProofs'][0]['originalUnitIncrement']
 inputs=[{'packet':{'values':v,'limit':l,'active':a}} for v,l,a in itertools.product(([0]*8,[1,2,3,4,5,6,7,8],[4294967295]*8,[4294967295,0,1,7,1048576,2147483648,3,5]),(0,4,4294967295),(False,True))]
 raw=''.join(' '.join(map(str,[x['packet']['limit'],int(x['packet']['active']),*x['packet']['values']]))+'\n' for x in inputs);expected=[json.loads(line) for line in subprocess.check_output([host],input=raw,text=True).splitlines()]
 for data,wanted in zip(inputs,expected):
  q={'operation':'cognition.program.run','program':linked['program'],'input':data,'grant':grant}
  for i in range(120):
   actual=invoke(q)
   if actual['state']!='suspended':break
   q={'operation':'cognition.program.resume','checkpoint':actual['checkpoint'],'grant':grant}
  assert actual['state']=='completed' and actual['result']==wanted,(data,wanted,actual)
 reports.append({'language':lang,'actualOriginalIndependentCompilerScenarios':len(inputs),'nativeOriginalSourceClosure':linked['sourceClosure'],'nativeOriginalFiniteLoopProofs':linked['originalEntryBinding']['originalFiniteLoopProofs'],'actualNativePureProgramDigest':linked['programDigest'],'actualCompilerModuleSourceSha256':module_sha})
proc.stdin.close();proc.wait();report={'schema':'asterion.control.standalone-exact-c-family-compiler-actual/1','actualExactNewSourceCompilerCompiled':True,'exactCompilerSourcePins':source_pins,'actualExistingNativeAnalysisAndExecution':True,'fullNewControlBinaryIntegrated':False,'androidExecuted':False,'sourceModuleResults':reports,'originalSnapshotModified':False,'publicationAuthorized':False};(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report,indent=2))
