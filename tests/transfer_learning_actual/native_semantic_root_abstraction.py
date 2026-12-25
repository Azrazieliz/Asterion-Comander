"""Actual native discovery of structurally DIFFERENT but semantically
equivalent complete finite typed source algorithms in independent modules.
No supplied root symbols, equivalence claim, target expressions, helper or
module name. Actual original/revised crate roots compile and execute.
Usage KERNEL OUT RUSTC."""
import json,pathlib,subprocess,sys,itertools
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3]
files={'src/lib.rs':'pub mod dispatch;\npub mod storage;\npub mod independent;\n','src/dispatch.rs':'''pub fn permit(verified:bool, approved:bool, local:bool, remote:bool, audit:bool, locked:bool)->bool {
 let dispatch:bool = if locked { false } else { if audit { true } else { if verified && approved { if local { !remote } else { remote && verified } } else { if !verified && approved { local && remote } else { !local && !remote } } } };
 let retention:bool = if local && !remote { if audit && !locked { verified || approved } else { verified && approved } } else { if remote && approved { !verified } else { !audit && !locked } };
 if audit { dispatch && retention } else { if locked {false} else {dispatch || retention} }
}
''','src/storage.rs':'''pub fn authorized(valid:bool, proof:bool, disk:bool, cloud:bool, trace:bool, closed:bool)->bool {
 let primary = valid && proof;
 let secondary = !valid && proof;
 let one = (disk && !cloud) || (!disk && cloud && valid);
 let two = (secondary && disk && cloud) || (!secondary && !disk && !cloud);
 let dispatch = !closed && (trace || (!trace && ((primary && one) || (!primary && two))));
 let local_only = disk && !cloud;
 let audited = trace && !closed;
 let retention_one = (audited && (valid || proof)) || (!audited && valid && proof);
 let remote_proved = cloud && proof;
 let retention_two = (remote_proved && !valid) || (!remote_proved && !trace && !closed);
 let retention = (local_only && retention_one) || (!local_only && retention_two);
 (trace && dispatch && retention) || (!trace && !closed && (dispatch || retention))
}
''','src/independent.rs':'''pub fn other(verified:bool, approved:bool, local:bool, remote:bool, audit:bool, locked:bool)->bool {
 if locked { false } else { if audit { false } else { if verified && approved { if local { !remote } else { remote && verified } } else { if !verified && approved { local && remote } else { !local && !remote } } } }
}
'''}
q={'operation':'cognition.engineering.self.source_abstraction.semantic_roots','snapshot':{'repositoryId':'fixture/structurally-different-equivalent-workflow-source-roots','revision':'original-unabstracted','files':[{'path':p,'source':s}for p,s in files.items()]},'grant':{'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxOriginalRoots':32,'maxBooleanDomain':128}};(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.run([K,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);raw=json.loads(p.stdout);assert raw['ok'],raw.get('error');r=raw['result'];(OUT/'result.json').write_text(json.dumps(r,indent=2));assert r['state']=='native-discovered-semantically-equivalent-independent-roots-shared-module-source-proposed',r.get('actualUnqualifiedRootBlockers');assert r['nativeProvedDistinctOriginalAlgorithmsEquivalentOnCompleteTypedFiniteDomain'] and r['actualOriginalRootsFullyEvaluated']==3;rows=r['actualIndependentOriginalRootQualifications'];assert {x['entry']['symbol']for x in rows}=={'permit','authorized'} and all(x['completeOriginalTypedBooleanDomain'] and len(x['actualCompleteFiniteOriginalAndSharedSourceDomain'])==64 for x in rows);assert any(x['actualRootForwardingReduction']['completeFiniteTypedOriginalBehaviorQualificationRequired'] for x in rows);c=r['candidate'];assert c['nativeInventedSharedModule'];edits={x['path']:x for x in c['sourceEdits']};assert set(edits)=={'src/lib.rs','src/dispatch.rs','src/storage.rs'};new=c['newSourceUnit'];assert new['path'] not in files
roots=[(OUT/'baseline',files),(OUT/'shared',{**files,**{p:e['replacementSource'] for p,e in edits.items()},new['path']:new['source']})];actual={}
for root,source in roots:
 for p,s in source.items():f=root/p;f.parent.mkdir(exist_ok=True,parents=True);f.write_text(s)
 lib=root/'libexample_app.rlib';subprocess.run([RUSTC,'--edition=2021','--crate-name','example_app','--crate-type=rlib',str(root/'src/lib.rs'),'-o',str(lib)],check=True)
 checks=[]
 for values in itertools.product([False,True],repeat=6):
  args=', '.join(str(v).lower()for v in values);checks.append(f'println!("{{}}:{{}}:{{}}",example_app::dispatch::permit({args}),example_app::storage::authorized({args}),example_app::independent::other({args}));')
 host='fn main(){\n'+'\n'.join(checks)+'\n}';(root/'host.rs').write_text(host);subprocess.run([RUSTC,'--edition=2021',str(root/'host.rs'),'--extern','example_app='+str(lib),'-o',str(root/'host')],check=True);actual[root.name]=subprocess.check_output([root/'host'],text=True).splitlines()
assert actual['baseline']==actual['shared'] and len(actual['baseline'])==64;assert all(a==b for a,b,_ in (line.split(':')for line in actual['shared']));assert any(a!=other for a,b,other in (line.split(':')for line in actual['shared']));(OUT/'assessment.json').write_text(json.dumps({'actualNativeSemanticArchitectureInvention':r,'actualIndependentOriginalAndRevisedRustCratesCompiled':True,'actualEntireFiniteDomainOriginalAndRevisedRustcCasesPerRoot':64,'actualIndependentNativeCompleteEquivalenceCases':128,'actualStructurallyDifferentOriginalAlgorithms':True,'unrelatedNonEquivalentSourceRootUnchanged':True,'actualIndependentHostOutputs':actual,'publicationAuthorized':False},indent=2));print('Native discovered semantically equivalent structurally different original workflow roots through complete finite execution, invented one new shared module, and independently compiled/executed the exact original/revised source crates. All 64 inputs across three original public roots preserved.',flush=True)
