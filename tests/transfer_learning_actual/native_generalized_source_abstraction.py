"""Actual native invention of a common typed source abstraction over distinct
original computations containing different nontrivial values. No shared helper,
rule, target expression, or manually chosen varying literals supplied.
Usage KERNEL OUT RUSTC BUILD_DEPS_ROOT."""
import json,pathlib,subprocess,sys,itertools
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3];DEPS=pathlib.Path(sys.argv[4]).resolve();GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':512}
policy='''pub fn dispatch(quantity:i64, label:&str, verified:bool, approved:bool, local:bool, remote:bool, urgent:bool)->bool {
 if urgent { true } else { if quantity > 5 && label=="dispatch" { if verified && approved { if local { !remote } else { remote && verified } } else { if !verified && approved { local && remote } else { !local && !remote } } } else { false } }
}
pub fn archive(locked:bool, token:&str, count:i64, proof:bool, disk:bool, cloud:bool, confirmed:bool)->bool {
 if locked { false } else { if count > 12 && token=="archive" { if confirmed && proof { if disk { !cloud } else { cloud && confirmed } } else { if !confirmed && proof { disk && cloud } else { !disk && !cloud } } } else { true } }
}
''';files={'src/lib.rs':'pub mod policy;\npub mod workflow;\n','src/policy.rs':policy,'src/workflow.rs':'''use crate::policy::{dispatch as dispatch_policy,archive as archive_policy};
use serde_json::{json,Value};
pub fn classify(quantity:i64,label:&str,verified:bool,approved:bool,local:bool,remote:bool,urgent:bool,locked:bool)->Value {
 json!({"dispatch":dispatch_policy(quantity,label,verified,approved,local,remote,urgent),"archive":archive_policy(locked,label,quantity,approved,local,remote,verified)})
}
'''}
q={'operation':'cognition.engineering.self.source_abstraction.generalize','snapshot':{'repositoryId':'fixture/related-distinct-original-policy-computations','revision':'original-unabstracted','files':[{'path':p,'source':s}for p,s in files.items()]},'entry':{'language':'rust','path':'src/workflow.rs','symbol':'classify'},'grant':GRANT};(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.run([K,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);raw=json.loads(p.stdout);assert raw['ok'],raw.get('error');r=raw['result'];(OUT/'result.json').write_text(json.dumps(r,indent=2));assert r['state']=='native-discovered-rust-shared-abstraction-source-proposed',r;assert r['nativeGeneralizedNonidenticalRepeatedComputations'] and r['inertLiteralParameterization'] and r['actualStructuralNodeReduction']>0;sites=r['inventedSharedDeclaration']['actualSelectedOriginalSites'];assert len(sites)>=2;literal_args=[{json.dumps(x['value']) for x in s['actualOriginalLiteralArguments']}for s in sites];assert any('5' in x and '"dispatch"' in x for x in literal_args) and any('12' in x and '"archive"' in x for x in literal_args),literal_args
candidate=r['candidate'];name=candidate['newDeclaration']['symbol'];new=candidate['replacementSource'];assert name not in policy and new.count('fn '+name+'(')==1 and new.count(name)>=3
base=OUT/'baseline';fixed=OUT/'generalized';roots=[(base,policy),(fixed,new)];checks=[]
for root,text in roots:
 for path,s in files.items():f=root/path;f.parent.mkdir(exist_ok=True,parents=True);f.write_text(text if path=='src/policy.rs' else s)
for n,label,values in itertools.product([-20,5,6,12,13,99],['dispatch','archive','other'],itertools.product([False,True],repeat=6)):
 vals=', '.join(str(v).lower() for v in values);checks.append(f'println!("{{}}",workflow::classify({n}i64,{json.dumps(label)},{vals}));')
libs=list(DEPS.glob('serde_json/*/out/libserde_json-*.rlib'));assert libs;dirs=sorted(set(str(p.parent) for p in DEPS.glob('*/*/out/*.rlib')));actual={}
for root,_ in roots:
 host='#[path="src/policy.rs"] mod policy;\n#[path="src/workflow.rs"] mod workflow;\nfn main(){\n'+'\n'.join(checks)+'\n}';(root/'host.rs').write_text(host);cmd=[RUSTC,'--edition=2021',str(root/'host.rs'),'--extern','serde_json='+str(libs[0]),'-o',str(root/'host')];cmd.extend(x for d in dirs for x in ('-L','dependency='+d));subprocess.run(cmd,check=True);actual[root.name]=subprocess.check_output([root/'host'],text=True).splitlines();assert len(actual[root.name])==len(checks)
assert actual['baseline']==actual['generalized'];assert [p for p in files if (base/p).read_bytes()!=(fixed/p).read_bytes()]==['src/policy.rs'];(OUT/'assessment.json').write_text(json.dumps({'actualNativeGeneralizedAbstractionReceipt':r,'actualIndependentOriginalAndRefactoredRustcOutputs':actual,'actualIndependentHostCases':len(checks),'actualStructuralNodeReduction':r['actualStructuralNodeReduction'],'actualInferredVaryingLiteralArgumentSets':[sorted(x) for x in literal_args],'publicationAuthorized':False},indent=2));print('Native invented a generalized shared original-source callable across distinct policy values, actual typed literal captures and exact source beta-equivalence;',len(checks),'independent Rustc original/refactored workflows.',flush=True)
