"""Actual native invention of a new source architecture module across two
independent original Rust source files. No module name, call route, helper
name, code, target expression, rule, or dependent caller list supplied.
Compile the actual original and revised crate ROOTS, so the new module's
visibility/import declaration is exercised by rustc, not a harness bypass.
Usage KERNEL OUT RUSTC BUILD_DEPS_ROOT."""
import json,pathlib,subprocess,sys,itertools,hashlib
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3];DEPS=pathlib.Path(sys.argv[4]).resolve();GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':128,'maxProbesPerPublicEntry':128}
files={'src/lib.rs':'pub mod dispatch;\npub mod archive;\npub mod workflow;\n','src/dispatch.rs':'''pub fn evaluate(verified:bool, approved:bool, local:bool, remote:bool, audit:bool)->bool {
 if audit { true } else { if verified && approved { if local { !remote } else { remote && verified } } else { if !verified && approved { local && remote } else { !local && !remote } } }
}
''','src/archive.rs':'''pub fn decide(locked:bool, cloud:bool, confirmed:bool, disk:bool, proof:bool)->bool {
 if locked { false } else { if confirmed && proof { if disk { !cloud } else { cloud && confirmed } } else { if !confirmed && proof { disk && cloud } else { !disk && !cloud } } }
}
''','src/workflow.rs':'''use crate::dispatch::evaluate;
use crate::archive::decide;
use serde_json::{json,Value};
pub fn classify(verified:bool,approved:bool,local:bool,remote:bool,audit:bool,locked:bool)->Value {
 json!({"dispatch":evaluate(verified,approved,local,remote,audit),"archive":decide(locked,remote,verified,local,approved)})
}
pub fn dispatch_summary(a:bool,b:bool,c:bool,d:bool,e:bool)->bool {evaluate(a,b,c,d,e)}
pub fn archive_summary(a:bool,b:bool,c:bool,d:bool,e:bool)->bool {decide(a,b,c,d,e)}
'''}
q={'operation':'cognition.engineering.self.source_abstraction.cross_module','snapshot':{'repositoryId':'fixture/connected-distinct-original-source-modules','revision':'original-unabstracted','files':[{'path':p,'source':s}for p,s in files.items()]},'entry':{'language':'rust','path':'src/workflow.rs','symbol':'classify'},'grant':GRANT};(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();v=json.loads(p.stdout.readline());assert v['ok'],v.get('error');return v['result']
r=invoke(q);(OUT/'result.json').write_text(json.dumps(r,indent=2));assert r['state']=='native-discovered-rust-shared-abstraction-source-proposed',r;assert r['nativeInventedNewSharedSourceModule'] and r['actualStructuralNodeReduction']>0;candidate=r['candidate'];assert candidate['schema']=='asterion.control.discovered-cross-source-rust-module/1';module=candidate['newModuleName'];path=candidate['newModulePath'];name=candidate['newDeclaration']['symbol'];new=candidate['newSourceUnit']['source'];assert path not in files and f'pub(crate) fn {name}(' in new and candidate['newDeclaration']['visibility']=='pub(crate)';edits={x['path']:x for x in candidate['sourceEdits']};assert set(edits)=={'src/lib.rs','src/dispatch.rs','src/archive.rs'};assert f'mod {module};' in edits['src/lib.rs']['replacementSource'];assert all(f'crate::{module}::{name}(' in edits[owner]['replacementSource'] for owner in ('src/dispatch.rs','src/archive.rs'));assert r['sourceLinkage']['allOriginalAndExactlyOneNewSignatureIndependentlyLinked'];assert r['sourceLinkage']['actualDeclarationCount']==r['sourceLinkage']['originalDeclarationCount']+1
qualification=invoke({'operation':'cognition.engineering.self.source_abstraction.qualify','snapshot':q['snapshot'],'discoveryEntry':q['entry'],'abstractionReceipt':r,'grant':GRANT});p.stdin.close();p.wait();(OUT/'qualification.json').write_text(json.dumps(qualification,indent=2));assert qualification['state']=='native-discovered-source-abstraction-public-surfaces-qualified',qualification.get('unqualifiedOriginalPublicSourceSurfaces');rows=qualification['actualPublicSurfaceQualifications'];assert {x['entry']['symbol']for x in rows}=={'evaluate','decide','classify','dispatch_summary','archive_summary'};assert all(x['passed'] and x['newSharedHelperActuallyReached'] for x in rows);assert sum(len(x['actualIndependentSourceDomainReplay'])for x in rows)==192
baseline=OUT/'baseline';rewritten=OUT/'shared';roots=[(baseline,files),(rewritten,{**files,**{p:e['replacementSource']for p,e in edits.items()},path:new})];checks=[]
for root,source in roots:
 for p,s in source.items():f=root/p;f.parent.mkdir(exist_ok=True,parents=True);f.write_text(s)
for values in itertools.product([False,True],repeat=6):
 a,b,c,d,e,f=values;vals=', '.join(str(v).lower() for v in values);dispatch=', '.join(str(v).lower() for v in (a,b,c,d,e));archive=', '.join(str(v).lower() for v in (f,d,a,c,b));checks.append(f'println!("{{}}:{{}}:{{}}",original_app::workflow::classify({vals}),original_app::workflow::dispatch_summary({dispatch}),original_app::workflow::archive_summary({archive}));')
libs=list(DEPS.glob('serde_json/*/out/libserde_json-*.rlib'));assert libs;dirs=sorted(set(str(p.parent) for p in DEPS.glob('*/*/out/*.rlib')));args=[x for d in dirs for x in ('-L','dependency='+d)];actual={}
for root,_ in roots:
 lib=root/'liboriginal_app.rlib';subprocess.run([RUSTC,'--edition=2021','--crate-name','original_app','--crate-type=rlib',str(root/'src/lib.rs'),'--extern','serde_json='+str(libs[0]),'-o',str(lib),*args],check=True)
 host='fn main(){\n'+'\n'.join(checks)+'\n}';(root/'host.rs').write_text(host);subprocess.run([RUSTC,'--edition=2021',str(root/'host.rs'),'--extern','original_app='+str(lib),'--extern','serde_json='+str(libs[0]),'-o',str(root/'host'),*args],check=True);actual[root.name]=subprocess.check_output([root/'host'],text=True).splitlines();assert len(actual[root.name])==64
assert actual['baseline']==actual['shared'];assert (rewritten/path).is_file();assert hashlib.sha256((rewritten/path).read_bytes()).hexdigest()==candidate['newSourceUnit']['sha256'];(OUT/'assessment.json').write_text(json.dumps({'actualNativeNewModuleInvention':r,'actualIndependentWholePublicSurfaceQualification':qualification,'actualIndependentOriginalAndRevisedRustCrateRootCompiled':True,'actualIndependentOriginalAndRefactoredRustcOutputs':actual,'actualIndependentHostCases':64,'actualIndependentNativePublicSourceCases':192,'actualNewCratePrivateSourceModulePath':path,'actualOriginalSourceFilesChanged':sorted(edits),'actualStructuralNodeReduction':r['actualStructuralNodeReduction'],'publicationAuthorized':False},indent=2));print('Native invented a new crate-private source module, independently rewired two distinct original source units and original root declaration, actual rustc compiled both complete crate roots, 64 dependent workflows and 192 independently discovered public source comparisons.',flush=True)
