"""Native architecture refactoring by discovery, not a supplied repair rule.
Find repeated complex original Rust computation across distinct reached
source declarations with differently ordered formal parameters; invent exactly
one private shared helper, independently source re-link every original and new
signature, exact beta proof preserving original behavior. Actual rustc verifies
complete finite workflow inputs and two original dependent public callers.
Usage KERNEL OUT RUSTC BUILD_DEPS_ROOT."""
import json,pathlib,subprocess,sys,itertools
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3];DEPS=pathlib.Path(sys.argv[4]).resolve();GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':128}
policy='''// Original separately authored public policy functions.
pub fn dispatch(verified:bool, approved:bool, local:bool, remote:bool, audit:bool)->bool {
 if audit { true } else { if verified && approved { if local { !remote } else { remote && verified } } else { if !verified && approved { local && remote } else { !local && !remote } } }
}
pub fn archive(locked:bool, cloud:bool, confirmed:bool, disk:bool, proof:bool)->bool {
 if locked { false } else { if confirmed && proof { if disk { !cloud } else { cloud && confirmed } } else { if !confirmed && proof { disk && cloud } else { !disk && !cloud } } }
}
''';files={'src/lib.rs':'pub mod policy;\npub mod workflow;\npub mod secondary;\n','src/policy.rs':policy,'src/workflow.rs':'''use crate::policy::{dispatch as dispatch_policy,archive as archive_policy};
use serde_json::{json,Value};
pub fn classify(verified:bool, approved:bool, local:bool, remote:bool, audit:bool, locked:bool)->Value {
 json!({"dispatch":dispatch_policy(verified,approved,local,remote,audit),"archive":archive_policy(locked,remote,verified,local,approved)})
}
''','src/secondary.rs':'''use crate::policy::{dispatch,archive};
pub fn dispatch_summary(a:bool,b:bool,c:bool,d:bool,e:bool)->bool {dispatch(a,b,c,d,e)}
pub fn archive_summary(a:bool,b:bool,c:bool,d:bool,e:bool)->bool {archive(a,b,c,d,e)}
'''}
# The output contract requests no target function, body, clone location or
# helper name. Exact original source is the only architecture evidence.
q={'operation':'cognition.engineering.self.source_abstraction','snapshot':{'repositoryId':'fixture/connected-original-repeated-workflows','revision':'original-unrefactored-source','files':[{'path':p,'source':s}for p,s in files.items()]},'entry':{'language':'rust','path':'src/workflow.rs','symbol':'classify'},'grant':GRANT};(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);raw,_=p.communicate(json.dumps(q)+'\n');r=json.loads(raw);assert r['ok'],r.get('error');r=r['result'];(OUT/'result.json').write_text(json.dumps(r,indent=2));assert r['state']=='native-discovered-rust-shared-abstraction-source-proposed',r['state'];assert r['nativeDiscoveredRepeatedComputations'] and not r['callerSuppliedRepairRule'] and not r['callerSuppliedTargetExpression'] and r['actualStructuralNodeReduction']>0;assert r['sourceLinkage']['allOriginalAndExactlyOneNewSignatureIndependentlyLinked'] and r['sourceLinkage']['actualDeclarationCount']==r['sourceLinkage']['originalDeclarationCount']+1;assert len(r['inventedSharedDeclaration']['actualSelectedOriginalSites'])>=2 and len({s['owner'] for s in r['inventedSharedDeclaration']['actualSelectedOriginalSites']})>=2;candidate=r['candidate'];assert candidate['sourcePath']=='src/policy.rs';name=candidate['newDeclaration']['symbol'];new=candidate['replacementSource'];assert name not in policy and new.count('fn '+name+'(')==1 and new.count(name)>=3
base=OUT/'baseline';fixed=OUT/'shared';for_root=[(base,policy),(fixed,new)]
for root,text in for_root:
 for path,s in files.items():f=root/path;f.parent.mkdir(exist_ok=True,parents=True);f.write_text(text if path=='src/policy.rs' else s)
checks=[]
for values in itertools.product([False,True],repeat=6):
 a,b,c,d,e,f=values;vals=', '.join(str(v).lower() for v in values);dispatch=', '.join(str(v).lower() for v in (a,b,c,d,e));archive=', '.join(str(v).lower() for v in (f,d,a,c,b));checks.append(f'let row=workflow::classify({vals}); println!("{{}}:{{}}:{{}}",row,secondary::dispatch_summary({dispatch}),secondary::archive_summary({archive}));')
libs=list(DEPS.glob('serde_json/*/out/libserde_json-*.rlib'));assert libs;dirs=sorted(set(str(p.parent) for p in DEPS.glob('*/*/out/*.rlib')));actual={}
for root,_ in for_root:
 host='\n'.join(f'#[path="src/{m}.rs"] mod {m};' for m in ['policy','workflow','secondary'])+'\nfn main(){\n'+'\n'.join(checks)+'\n}';(root/'host.rs').write_text(host);cmd=[RUSTC,'--edition=2021',str(root/'host.rs'),'--extern','serde_json='+str(libs[0]),'-o',str(root/'host')];cmd.extend(x for d in dirs for x in ('-L','dependency='+d));subprocess.run(cmd,check=True);actual[root.name]=subprocess.check_output([root/'host'],text=True).splitlines();assert len(actual[root.name])==64
assert actual['baseline']==actual['shared'];assert [p for p in files if (base/p).read_bytes()!=(fixed/p).read_bytes()]==['src/policy.rs'];(OUT/'assessment.json').write_text(json.dumps({'actualNativeDiscoveredAbstraction':r,'actualIndependentOriginalAndRefactoredRustcOutputs':actual,'actualIndependentHostCases':64,'actualOriginalPublicWorkflowSurfaces':3,'actualStructuralNodeReduction':r['actualStructuralNodeReduction'],'executionSpeedImprovementEstablished':False,'publicationAuthorized':False},indent=2));print('Native discovered and invented one shared original-source abstraction across distinct public callable declarations, exact beta-equivalence and 64 actual Rust workflow/dependent caller cases.',flush=True)
