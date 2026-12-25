"""Actual native symbolic architecture invention over the COMPLETE declared
typed integer/string/Boolean domain (not a sampled equivalence claim).
Structurally different original workflow algorithms, no supplied root
symbols, thresholds, equivalence claim, helper or module name. Actual
original/revised crate roots compile, every native representative cell and
an independent boundary grid execute in Rust.
Usage KERNEL OUT RUSTC."""
import json,pathlib,subprocess,sys,itertools
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3]
files={'src/lib.rs':'pub mod dispatch;\npub mod storage;\npub mod unrelated;\n','src/dispatch.rs':'''pub fn permit(quantity:i64, mode:&str, verified:bool, approved:bool, locked:bool)->bool {
 let base:bool = if quantity < 5 { false } else { if quantity <= 10 { if mode=="priority" {verified && approved} else {verified && !locked} } else { if mode=="archive" {!locked && approved} else {verified || approved} } };
 let retention:bool = if mode=="archive" { if quantity < 0 {false} else {approved && !locked} } else { if quantity > 100 {verified && approved} else {!locked || verified} };
 if locked {base && retention && mode=="priority"} else {base || retention}
}
''','src/storage.rs':'''pub fn authorized(count:i64, label:&str, valid:bool, proof:bool, closed:bool)->bool {
 let middle = count >= 5 && count <= 10;
 let high = count >= 11;
 let priority = label=="priority";
 let archive = label=="archive";
 let middle_allow = (priority && valid && proof) || (!priority && valid && !closed);
 let high_allow = (archive && !closed && proof) || (!archive && (valid || proof));
 let base = (middle && middle_allow) || (high && high_allow);
 let archive_retention = count >= 0 && proof && !closed;
 let different_retention = (count >= 101 && valid && proof) || (count <= 100 && (!closed || valid));
 let retention = (archive && archive_retention) || (!archive && different_retention);
 (closed && base && retention && priority) || (!closed && (base || retention))
}
''','src/unrelated.rs':'''pub fn restricted(quantity:i64, mode:&str, verified:bool, approved:bool, locked:bool)->bool {
 let base:bool = if quantity < 5 { false } else { if quantity <= 10 { if mode=="priority" {verified && approved} else {verified && !locked} } else { if mode=="archive" {!locked && approved} else {verified || approved} } };
 let retention:bool = if mode=="archive" { if quantity < 0 {false} else {approved && !locked} } else { if quantity > 100 {verified && approved} else {!locked || verified} };
 if locked {false} else {base || retention}
}
'''}
q={'operation':'cognition.engineering.self.source_abstraction.symbolic_roots','snapshot':{'repositoryId':'fixture/structurally-different-equivalent-symbolic-source-policies','revision':'original-unabstracted','files':[{'path':p,'source':s}for p,s in files.items()]},'grant':{'memoryBytes':768<<20,'steps':500000,'primitiveWork':50000000,'maxOriginalRoots':32,'maxSymbolicCells':1024}};(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.run([K,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);raw=json.loads(p.stdout);assert raw['ok'],raw.get('error');r=raw['result'];(OUT/'result.json').write_text(json.dumps(r,indent=2));assert r['state']=='native-discovered-symbolically-equivalent-independent-roots-shared-module-source-proposed',r.get('actualUnqualifiedRootBlockers');assert r['nativeProvedDistinctOriginalAlgorithmsEquivalentOnCompleteTypedSymbolicDomain'] and r['actualOriginalRootsFullyEvaluated']==3;domain=r['actualCompleteSymbolicOriginalSourceDomain'];assert domain['completeDeclaredTypedScalarDomainCovered'] and domain['sourceResultProvenConstantWithinEachCell'] and not domain['sampleBasedEquivalenceClaim'];assert domain['originalFormalTypes']==['i64','&str','bool','bool','bool'];extent=domain['completeSymbolicCellCount'];assert extent>=100;integer_axis=domain['actualDisjointExhaustiveAxisPartitions'][0];assert integer_axis[0]['class']['minimum']==-(1<<63) and integer_axis[-1]['class']['maximum']==(1<<63)-1;assert {c['class']['value']for c in integer_axis if c['class']['kind']=='integer-singleton'}=={0,5,10,11,100,101};string_axis=domain['actualDisjointExhaustiveAxisPartitions'][1];assert {c['class']['value']for c in string_axis if c['class']['kind']=='string-singleton'}=={'archive','priority'} and any(c['class']['kind']=='all-other-strings'for c in string_axis)
rows=r['actualIndependentOriginalRootQualifications'];assert {x['entry']['symbol']for x in rows}=={'permit','authorized'} and all(x['completeOriginalTypedSymbolicDomain'] and x['actualRootForwardingReduction']['actualRepresentativeSymbolicProgramRestored'] and len(x['actualCompleteSymbolicOriginalAndSharedSourceDomain'])==extent for x in rows);assert any(not x['actualRootForwardingReduction']['exactOriginalProgramRestored']for x in rows);candidate=r['candidate'];assert candidate['nativeInventedSharedModule'];edits={x['path']:x for x in candidate['sourceEdits']};assert set(edits)=={'src/lib.rs','src/dispatch.rs','src/storage.rs'};new=candidate['newSourceUnit'];assert new['path'] not in files
cases=[tuple(c['representatives'])for c in domain['actualPositionalCellWitnesses']];known=len(cases);cases+= [(qty,label,*flags)for qty,label,flags in itertools.product([-(1<<63),-1,0,1,4,5,6,9,10,11,12,99,100,101,102,(1<<63)-1],['priority','archive','other',''],itertools.product([False,True],repeat=3))]
roots=[(OUT/'baseline',files),(OUT/'shared',{**files,**{p:e['replacementSource'] for p,e in edits.items()},new['path']:new['source']})];actual={}
for root,source in roots:
 for p,s in source.items():f=root/p;f.parent.mkdir(exist_ok=True,parents=True);f.write_text(s)
 lib=root/'libexample_app.rlib';subprocess.run([RUSTC,'--edition=2021','--crate-name','example_app','--crate-type=rlib',str(root/'src/lib.rs'),'-o',str(lib)],check=True)
 checks=[]
 for qty,label,*flags in cases:
  args=f'{qty}i64, {json.dumps(label)}, '+', '.join(str(v).lower()for v in flags);checks.append(f'println!("{{}}:{{}}:{{}}",example_app::dispatch::permit({args}),example_app::storage::authorized({args}),example_app::unrelated::restricted({args}));')
 host='fn main(){\n'+'\n'.join(checks)+'\n}';(root/'host.rs').write_text(host);subprocess.run([RUSTC,'--edition=2021',str(root/'host.rs'),'--extern','example_app='+str(lib),'-o',str(root/'host')],check=True);actual[root.name]=subprocess.check_output([root/'host'],text=True).splitlines()
assert actual['baseline']==actual['shared'] and len(actual['baseline'])==len(cases);assert all(a==b for a,b,_ in (line.split(':')for line in actual['shared']));assert any(a!=other for a,b,other in (line.split(':')for line in actual['shared']));
for row in rows:
 column=0 if row['entry']['symbol']=='permit' else 1
 for x in row['actualCompleteSymbolicOriginalAndSharedSourceDomain']:assert x['actualOriginalOutput']==x['actualRevisedOutput']==(actual['baseline'][x['completeSymbolicCellIndex']].split(':')[column]=='true')
(OUT/'assessment.json').write_text(json.dumps({'actualNativeSymbolicSemanticArchitectureInvention':r,'actualIndependentOriginalAndRevisedRustCratesCompiled':True,'actualCompleteSymbolicNativeCellWitnessesPerRoot':extent,'actualIndependentNativeOriginalAndRevisedCells':extent*2,'actualIndependentOriginalAndRevisedRustcCasesPerRoot':len(cases),'actualIndependentlyRustcCheckedEveryNativeCell':True,'actualDeclaredTypedScalarDomainProofNotSampling':True,'actualStructurallyDifferentOriginalAlgorithms':True,'unrelatedNonEquivalentSourceRootUnchanged':True,'actualIndependentHostOutputs':actual,'publicationAuthorized':False},indent=2));print('Native exact symbolic source partition proved complete original scalar-domain equivalence, discovered new shared source architecture, independently compiled both original/revised crates;',extent,'native symbolic cells per root and',len(cases),'actual independent Rustc profiles per root.',flush=True)
