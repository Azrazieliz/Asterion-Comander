"""Build only new source-operator machinery, reusing original store/interpreter
and pinned integrated host source importer. No duplicate package builds.
RUSTC CARGO_FINAL_MAIN_INVOCATION_LOG PINNED_KERNEL TREE BUILD_ROOT OUT.
"""
import json,pathlib,re,shlex,subprocess,sys
RC,LOG,K,T,BUILD,O=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]);O.mkdir(exist_ok=True,parents=True)
C=T/'native/control-intelligence/src/cognition/engineering';E=C.with_suffix('.rs')
ex={}
for line in reversed(LOG.read_text().splitlines()):
 if 'control_intelligence' not in line or '--extern ' not in line or 'asterion_store=' not in line:continue
 for name,path in re.findall(r'--extern\s+(\w+)=([^\s\x27\x60"]+)',line):
  if name not in ex:ex[name]=pathlib.Path(path.rstrip(','))
 if {'serde','serde_json','asterion_store','syn'}<=set(ex):break
need=('serde','serde_json','asterion_store','syn','sha2');assert all(i in ex and ex[i].is_file() for i in need),{k:str(ex.get(k)) for k in need}
deps=sorted({str(f.parent) for f in BUILD.rglob('*.rlib')}|{str(f.parent) for f in BUILD.rglob('*.so')});assert deps
def path(p):return json.dumps(str(p))
eng=E.read_text();start=eng.index('pub(crate) fn required');end=eng.index('/// Rebase both',start);helpers=eng[start:end]
tr=(C/'transfer_learning.rs').read_text();budget=tr[tr.index('pub(super) struct Budget '):tr.index('pub(super) fn prefix')];(O/'budget.rs').write_text('use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};use super::resident_bytes;use asterion_store::native_program::continuation;\n'+budget)
# The full repository importer is already the pinned host. Include the exact
# projection implementation except its unused importer delegation wrapper;
# source hashes use the exact original hashing implementation.
projection=(C/'source_projection.rs').read_text();start=projection.index('pub(crate) fn rust_declaration_profiles(');end=projection.index('pub(crate) fn rust(',start)
(O/'projection.rs').write_text(projection[:start]+projection[end:])
src='''use serde_json::{json,Value};use std::{io::{Read,Write},sync::atomic::AtomicBool};
mod engineering {use serde_json::{json,Value};use std::collections::BTreeMap;
#[path=RESOURCE] mod resource; pub(super) use resource::{resident_bytes,digest};
HELPERS
#[path=ANALYSIS] mod analysis; #[path=BUDGET] mod transfer_learning;
#[path=MECH] mod mechanism_linker;#[path=SURFACE] mod source_project_surface;#[path=PROJECTION] mod source_projection;
#[path=AUTHORED] mod repository_rust_authored_evidence;mod python_source {use sha2::{Digest,Sha256};RAW_DIGEST}
mod rust_linker {use serde_json::{json,Value};use std::sync::atomic::AtomicBool;
pub(super) fn import(s:&Value,p:&str,n:&str,m:u64,_c:&AtomicBool)->Result<Value,String>{
 let q=json!({"operation":"cognition.engineering.repository.import","snapshot":s,"entry":{"language":"rust","path":p,"symbol":n},"grant":{"memoryBytes":m}});let mut r=crate::original(&q)?;if r["state"]!="linked"{return Err(format!("E_SOURCE: upstream native original could not link: {}",r["state"]));}r["binding"]=r["originalEntryBinding"].clone();Ok(r)}}
#[path=LATENT] mod latent_associative_invention;#[path=DIFFERENTIAL] mod repository_semantic_search;#[path=SYSTEM_INVENTION] mod repository_system_invention;#[path=RUST_EMITTER] mod mechanism_rust;#[path=OBJECTIVE] mod repository_probe_objective;mod repository_autodiscovery{use std::collections::BTreeSet;ROLE_WORDS}
pub fn run(q:&Value,c:&std::sync::atomic::AtomicBool)->Result<Value,String>{match q["operation"].as_str(){
Some("cognition.engineering.self.learning.compose_source_operators_for_hidden_state")=>latent_associative_invention::composition::run(q,c),
Some("cognition.engineering.self.learning.invent_hidden_associative_state")=>latent_associative_invention::run(q,c),
Some("cognition.engineering.self.learning.actively_reconstruct_hidden_state")=>latent_associative_invention::active::run(q,c),
Some("cognition.engineering.project.invent_source_system")=>repository_system_invention::run(q,c),
Some("cognition.engineering.repository.differential_semantic_repair")=>repository_semantic_search::run(q,c),
Some("cognition.engineering.repository.objective_repair")=>repository_semantic_search::documented::try_run(q,c)?.ok_or("E_SCOPE: focused documented engine requires typed original requirements".into()),
Some("cognition.engineering.repository.import")=>crate::original(q),
Some("cognition.program.run")=>asterion_store::native_program::continuation::run(&q["program"],&q["input"],&q["grant"],c),_=>Err("E_SCOPE: focused result only".into())}}}
fn original(q:&Value)->Result<Value,String>{use std::process::{Command,Stdio};let mut k=Command::new(KERNEL).arg("--host-continuation").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e|e.to_string())?;k.stdin.take().ok_or("stdin")?.write_all(format!("{}\\n",q).as_bytes()).map_err(|e|e.to_string())?;let o=k.wait_with_output().map_err(|e|e.to_string())?;let v:Value=serde_json::from_slice(&o.stdout).map_err(|e|e.to_string())?;if v["ok"]!=true{return Err(format!("E_SOURCE: {}",v["error"]));}Ok(v["result"].clone())}
fn main(){let mut s=String::new();std::io::stdin().read_to_string(&mut s).unwrap();let q=serde_json::from_str(&s).unwrap();let r=engineering::run(&q,&AtomicBool::new(false));println!("{}",match r{Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e})});}
'''
for a,b in [('RESOURCE',path(T/'native/control-perception-core/src/resource.rs')),('HELPERS',helpers),('ANALYSIS',path(C/'analysis.rs')),('BUDGET',path(O/'budget.rs')),('MECH',path(C/'mechanism_linker.rs')),('SURFACE',path(C/'source_project_surface.rs')),('PROJECTION',path(O/'projection.rs')),('RAW_DIGEST',next(x for x in (C/'python_source.rs').read_text().splitlines() if x.startswith('pub(super) fn raw_digest('))),('AUTHORED',path(C/'repository_rust_authored_evidence.rs')),('LATENT',path(C/'latent_associative_invention.rs')),('DIFFERENTIAL',path(C/'repository_semantic_search.rs')),('SYSTEM_INVENTION',path(C/'repository_system_invention.rs')),('RUST_EMITTER',path(C/'mechanism_rust.rs')),('OBJECTIVE',path(C/'repository_probe_objective.rs')),('ROLE_WORDS',(C/'repository_autodiscovery.rs').read_text().split('pub(super) fn words(',1)[1].split('fn unit_candidates(',1)[0].join(['pub(super) fn words(',''])),('KERNEL',path(K))]:src=src.replace(a,b)
(O/'main.rs').write_text(src);cmd=[str(RC),'--edition=2021','-Awarnings','-C','debuginfo=0','-C','codegen-units=8',str(O/'main.rs'),'-o',str(O/'kernel')]
for n in need:cmd+=['--extern',f'{n}={ex[n]}']
for p in deps:cmd+=['-L','dependency='+p]
subprocess.run(cmd,check=True)
