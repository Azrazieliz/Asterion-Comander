"""Native retained source learning and transfer from exact existing original
Rust static literal tests, without a separate reference-program comparator or
caller-prepared target labels. The fixture tests are authored independently of
native candidate generation by the development harness, not claimed upstream
third-party or owner-authored. Two actual native original multi-source repairs
learn interacting mechanisms; a new Rust workflow is repaired from its original
authored test source alone via retained repertoire. Real rustc compiles/runs
actual original and repaired repository tests. Usage KERNEL OUT [RUSTC].
"""
import json,pathlib,subprocess,sys,os,shutil,itertools
K=pathlib.Path(sys.argv[1]).resolve();OUT=pathlib.Path(sys.argv[2]).resolve();OUT.mkdir(parents=True,exist_ok=True)
env=dict(os.environ);toolchain=K.parents[2]
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
MODE='prepare' if '--prepare' in sys.argv else 'learn' if '--learn' in sys.argv else 'target' if '--target-only' in sys.argv else 'both'
RUSTC=sys.argv[3] if len(sys.argv)>3 and not sys.argv[3].startswith('--') else env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
GRANT={'memoryBytes':768<<20,'steps':400000,'primitiveWork':40000000,'maxProbes':128,'maxTransferCandidates':128,'maxTransferEdits':3}
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(pkg,names,shift=False):
 used,limit,accepted,paused=names;trace='trace';prefix=f'{trace},' if shift else '';predecl=f'{trace}: bool,' if shift else '';extra=f'{trace}: bool,' if shift else '';public_args=f'{prefix}{used}, {limit}, {accepted}, {paused}';name1=f'{pkg}_dispatch';name2=f'{pkg}_queue';params=f'{extra}{used}: i64, {limit}: i64, {accepted}: bool, {paused}: bool'
 files={'src/lib.rs':'pub mod gate;\npub mod quota;\npub mod dispatch;\npub mod queue;\n',
 'src/gate.rs':f'// Original gate boundary: preserve owner-authored source comment.\npub fn authorized({predecl}{accepted}: bool, {paused}: bool) -> bool {{\n    {accepted} || !{paused}\n}}\n',
 'src/quota.rs':f'// Original quota boundary: preserve this source comment.\npub fn within({predecl}{used}: i64, {limit}: i64) -> bool {{\n    {used} <= {limit}\n}}\n',
 'src/dispatch.rs':f'use crate::gate::authorized;\nuse crate::quota::within;\npub fn {name1}({params}) -> bool {{\n    authorized({prefix}{accepted}, {paused}) && within({prefix}{used}, {limit})\n}}\n',
 'src/queue.rs':f'use crate::gate::authorized;\nuse crate::quota::within;\npub fn {name2}({params}) -> bool {{\n    within({prefix}{used}, {limit}) && authorized({prefix}{accepted}, {paused})\n}}\n'}
 # Static literal assertions preexist in original fixture source. Native must
 # extract actual values rather than Python handing it a target case array.
 fixture=[(0,3,True,False),(1,3,True,False),(0,3,True,True),(1,3,False,False),(2,2,True,False),(3,3,False,False),(4,3,True,False),(4,3,False,True),(2,5,True,True),(5,5,True,False),(0,1,True,False),(6,5,False,False)]
 for path,method in [('src/dispatch.rs',name1),('src/queue.rs',name2)]:
  tests=[]
  for i,(u,l,a,p) in enumerate(fixture):
   args=(['true' if i%2 else 'false'] if shift else [])+[str(u),str(l),str(a).lower(),str(p).lower()];expected=str(a and not p and u<l).lower();tests.append(f'    #[test] fn original_behavior_{i}() {{ assert_eq!({method}({", ".join(args)}), {expected}); }}')
  files[path]+='\n#[cfg(test)]\nmod tests {\n    use super::*;\n'+'\n'.join(tests)+'\n}\n'
 return files,name1,name2

def snapshot(pkg,files):return {'repositoryId':'fixture/rust-authored-'+pkg,'revision':'original-unfamiliar-source-with-authored-tests','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
def entry(path,name):return {'language':'rust','path':path,'symbol':name}
def native_repair(snap,pkg,files,names,entries):
 u,l,a,p=names;requirements=[]
 for n in entries:requirements.extend([f'When {a} is true and {p} is false and {u} is less than {l}, {n["symbol"]} must return true.',f'When {a} is false, {n["symbol"]} must return false.',f'When {p} is true, {n["symbol"]} must return false.',f'When {u} is equal to {l}, {n["symbol"]} must return false.',f'When {u} is greater than {l}, {n["symbol"]} must return false.'])
 q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snap,'probeObjective':' '.join(requirements),'entries':entries,'includeRepositoryAuthoredEvidence':True,'grant':{'steps':32768,'work':32,'memoryBytes':768<<20}}
 for i in range(600):
  d=invoke(q)
  if d['complete']:break
  q['checkpoint']=d['checkpoint']
  if i%100==0:print(pkg,'native own repair progress',i,d.get('progress'),flush=True)
 (OUT/f'{pkg}-repair.json').write_text(json.dumps(d,indent=2));assert d['state']=='objective-derived-isolated-repair-proposed',d['state'];assert len(d['candidate']['sourceEdits'])==2
 return d

def host(pkg,files,receipt,test_count):
 changes={x['path']:x['replacementSource'] for x in receipt['candidate']['sourceEdits']};assert set(changes)=={'src/gate.rs','src/quota.rs'};actual={}
 for mode in ('baseline','repaired'):
  root=OUT/pkg/mode;root.mkdir(parents=True,exist_ok=True)
  for path,source in files.items():
   f=root/path;f.parent.mkdir(exist_ok=True);f.write_text(changes.get(path,source) if mode=='repaired' else source)
  binary=root/'actual_tests';subprocess.run([RUSTC,'--edition=2021','--test',str(root/'src/lib.rs'),'-o',str(binary)],check=True,env=env);r=subprocess.run([binary,'--test-threads=1'],capture_output=True,text=True);actual[mode]={'returncode':r.returncode,'stdout':r.stdout,'stderr':r.stderr};assert f'running {test_count} tests' in r.stdout
  if mode=='repaired':assert r.returncode==0,r.stdout
  else:assert r.returncode!=0 and 'FAILED' in r.stdout
 assert all((OUT/pkg/'baseline'/p).read_bytes()==(OUT/pkg/'repaired'/p).read_bytes() for p in ['src/dispatch.rs','src/queue.rs','src/lib.rs']);return actual
state=None;checkpoint=OUT/'retained.json';previous=[];training=[('receipt',['used','limit','approved','paused'],False),('archive',['count','capacity','consented','suspended'],True)];prepared=[]
if MODE in ('learn','target'):prepared=json.loads((OUT/'prepared.json').read_text())
for i,(pkg,names,shift) in enumerate(training):
 files,n1,n2=source(pkg,names,shift);snap=snapshot(pkg,files);entries=[entry('src/dispatch.rs',n1),entry('src/queue.rs',n2)]
 if MODE in ('learn','target'):repair=prepared[i]['actualNativeRepair'];actual=prepared[i]['actualHostTests']
 else:
  repair=native_repair(snap,pkg,files,names,entries);actual=host(pkg,files,repair,24);prepared.append({'repository':pkg,'actualNativeRepair':repair,'actualHostTests':actual})
 if MODE=='prepare':continue
 if MODE=='target':
  observation=json.loads((OUT/f'{pkg}-observation.json').read_text());o=observation['retainedRepertoire']['body']['observations'][-1];previous.append({'repository':pkg,'actualPriorOwnRustRepairHostTests':actual,'actualAuthoredEvidence':o['sourceEvidence']['actualRepositoryAuthoredEvidence'],'actualAcquisitionAttempts':observation['automaticAcquisitionAttempts']});continue
 e=repair['candidate']['originalPublicEntry'];assert e['symbol'] in [n1,n2]
 if i:state=json.loads(checkpoint.read_text())
 observation=invoke({'operation':'cognition.engineering.transfer.repertoire.observe','repertoire':state,'examples':[{'sourceRoot':'own-rust-authored-original:'+pkg,'snapshot':snap,'entry':e,'repairReceipt':repair,'useRepositoryAuthoredEvidence':True}],'grant':GRANT});(OUT/f'{pkg}-observation.json').write_text(json.dumps(observation,indent=2));assert observation['state']=='native-source-competence-retained' and observation['newMechanismCount']==i,observation['state'];o=observation['retainedRepertoire']['body']['observations'][-1];assert o['sourceEvidence']['actualRepositoryAuthoredEvidence']['expectedFromOriginalRepositoryAuthoredLiteralAssertions'];previous.append({'repository':pkg,'actualPriorNativeRepairHostTests':actual,'actualAuthoredEvidence':o['sourceEvidence']['actualRepositoryAuthoredEvidence'],'actualAcquisitionAttempts':observation['automaticAcquisitionAttempts']});checkpoint.write_text(json.dumps(observation['retainedRepertoire'],indent=2));print(pkg,'actual native own Rust source repair and authored test evidence retained; new mechanisms',observation['newMechanismCount'],flush=True)
if MODE=='prepare':
 (OUT/'prepared.json').write_text(json.dumps(prepared,indent=2));P.stdin.close();P.wait();print('Actual separate Rust original source repairs and host tests prepared for authored repertoire acquisition.',flush=True);sys.exit(0)
pkg='newdispatch';names=['attempts','maximum','permitted','blocked'];files,n1,n2=source(pkg,names,False);r=invoke({'operation':'cognition.engineering.transfer.repertoire.solve','repertoire':json.loads(checkpoint.read_text()),'originalObjective':'Repair the dispatch admission and quota behavior according to original repository tests.','snapshot':snapshot(pkg,files),'entry':entry('src/dispatch.rs',n1),'targetSourceRoot':'new-rust-authored-original:'+pkg,'useRepositoryAuthoredEvidence':True,'grant':GRANT});(OUT/'solution.json').write_text(json.dumps(r,indent=2));assert r['state']=='retained-source-competence-proposed',r['state'];assert r['referenceEvidence']['expectedFromOriginalRepositoryAuthoredLiteralAssertions'] and r['referenceEvidence']['nativeGeneratedInputs']==False and r['automaticMechanismSelection'] and r['candidateFrozenBeforeHeldout'];actual=host(pkg,files,r,24);P.stdin.close();P.wait();(OUT/'assessment.json').write_text(json.dumps({'actualPriorOwnRustRepairAndAuthoredEvidence':previous,'actualRetainedAuthoredRustSourceSolution':r,'actualTargetRustcTestExecution':actual,'sourceAuthorship':'development-authored original static test fixtures, independent of current native generation; not upstream or owner authorship','activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Actual Rust source-authored-only retained competence: two prior native original multi-file repairs, automatic acquisition, new original Rust workflow exact source repair without external comparator or supplied target labels, all 24 original compiled host tests passed.',flush=True)
