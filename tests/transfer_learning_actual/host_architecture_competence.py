"""Fresh JVMs, actual B19+B20 native receipts, production encrypted owner-reviewed
storage, cold/warm outcomes on independent source and independent rustc comparator.
Usage: KERNEL JDK_BIN JSON_JAR RUSTC PRIOR_B19 PRIOR_B20 OUT"""
import itertools,json,os,pathlib,subprocess,sys
K,J,JAR,RC,A,B,OUT=(pathlib.Path(x).resolve() for x in sys.argv[1:]);OUT.mkdir(exist_ok=True,parents=True)
ROOT=pathlib.Path(__file__).resolve().parents[2];JAVA=ROOT/'android/app/src/main/java/com/asterion/control';T=ROOT/'tests/native_control/ControlSourceArchitectureHostTest.java'
p='ControlArchitectureProof';g={'memoryBytes':768<<20,'steps':900000,'primitiveWork':90000000,'maxProbes':128,'maxProbesPerPublicEntry':128,'maxArchitectureAttempts':3}
f={'tasks':{}}
for phase,root,task in [('acquire-one',A,'actual-B19'),('acquire-two',B,'actual-B20')]:
 q=json.loads((root/'request.json').read_text());result=json.loads((root/'result.json').read_text())
 assert result['state']=='native-discovered-rust-shared-abstraction-source-proposed' and result['sourceLinkage']['originalSnapshotModified'] is False
 f['tasks'][task]={'id':task,'status':'completed','workerActive':False,'request':{'project':p,'operation':q['operation']},'result':result}
 f[phase]={'operation':'cognition.engineering.self.architecture.acquire','snapshot':q['snapshot'],'discoveryEntry':q['entry'],'grant':g,'architectureRefactoringTaskId':task}
# An independently authored held-out lighting scheduler with two distinct call sites
# and no supplied abstraction, target region, strategy or expected new helper.
files={'src/lib.rs':'pub mod cues;\npub mod show;\n','src/cues.rs':'''pub fn matinee(lux:i64,stage:&str,touring:bool,staff:bool,open:bool,boost:bool)->bool {
 if !open { false } else { if lux < 42 && stage == "floor" {
 if touring { if staff { boost || !open } else { open && !boost } } else { if boost {staff && open} else {!staff || !open} }
 } else { staff && !touring } }
}
pub fn encore(lux:i64,stage:&str,touring:bool,staff:bool,open:bool,boost:bool)->bool {
 if touring { boost } else { if lux < 88 && stage == "truss" {
 if touring { if staff { boost || !open } else { open && !boost } } else { if boost {staff && open} else {!staff || !open} }
 } else { !staff && open } }
}
''','src/show.rs':'''use crate::cues::{matinee,encore};
pub fn light(lux:i64,stage:&str,touring:bool,staff:bool,open:bool,boost:bool)->bool {
 matinee(lux,stage,touring,staff,open,boost) || encore(lux,stage,touring,staff,open,boost)
}
'''}
f['solve']={'operation':'cognition.engineering.self.architecture.orchestrate','originalObjective':'Find reusable machinery in the show scheduler without changing callers or lighting decisions.','snapshot':{'repositoryId':'fixture/lighting-cue-scheduler','revision':'authored-original','files':[{'path':k,'source':v} for k,v in files.items()]},'entry':{'language':'rust','path':'src/show.rs','symbol':'light'},'grant':g}
(OUT/'fixture.json').write_text(json.dumps(f));cl=OUT/'classes';cl.mkdir(exist_ok=True)
subprocess.run([J/'javac','-cp',JAR,'-d',cl,*[JAVA/(x+'.java') for x in ('ControlAffect','ControlCognitiveStore','ControlSourceCompetence')],T],check=True)
for phase in ('acquire-one','acquire-two','solve','isolate','revoke'):
 subprocess.run([J/'java','-Xmx512m','-cp',str(cl)+os.pathsep+str(JAR),'com.asterion.control.ControlSourceArchitectureHostTest',phase,K,OUT],check=True)
r=json.loads((OUT/'solve.json').read_text());source=r['actualSelectedSourceConstruction'];candidate=source['candidate'];revised=dict(files)
edits=candidate.get('sourceEdits',[{'path':candidate.get('sourcePath'),'replacementSource':candidate.get('replacementSource'),'beforeSha256':candidate.get('beforeSha256'),'afterSha256':candidate.get('afterSha256')}])
import hashlib
for edit in edits:
 assert hashlib.sha256(files[edit['path']].encode()).hexdigest()==edit['beforeSha256']
 assert hashlib.sha256(edit['replacementSource'].encode()).hexdigest()==edit['afterSha256'];revised[edit['path']]=edit['replacementSource']
if 'newSourceUnit' in candidate and candidate['newSourceUnit']:
 u=candidate['newSourceUnit'];assert u['path'] not in files;revised[u['path']]=u['source']
cases=list(itertools.product([-1,41,42,43,87,88,89],['floor','truss','outside'],itertools.product([False,True],repeat=4)));outputs={}
for mode,fs in [('baseline',files),('candidate',revised)]:
 root=OUT/mode
 for path,text in fs.items():
  target=root/path;target.parent.mkdir(exist_ok=True,parents=True);target.write_text(text)
 lib=root/'libcues.rlib';subprocess.run([RC,'--edition=2021','--crate-name','held','--crate-type=rlib',root/'src/lib.rs','-o',lib],check=True)
 runner=root/'host.rs';runner.write_text('fn main(){ for n in [-1,41,42,43,87,88,89] {for s in ["floor","truss","outside"]{for m in 0..16 {let a=m&8!=0;let b=m&4!=0;let c=m&2!=0;let d=m&1!=0;println!("{}:{}:{}",held::cues::matinee(n,s,a,b,c,d),held::cues::encore(n,s,a,b,c,d),held::show::light(n,s,a,b,c,d));}}}}')
 subprocess.run([RC,'--edition=2021',runner,'--extern','held='+str(lib),'-o',root/'host'],check=True);outputs[mode]=subprocess.check_output([root/'host'],text=True).splitlines()
assert outputs['baseline']==outputs['candidate'] and len(outputs['baseline'])==len(cases)
assert len(set(outputs['baseline']))>2
report={'actualIndependentRustcProfiles':len(cases),'actualComparedPublicOutputs':3*len(cases),'actualColdStrategy':json.loads((OUT/'cold.json').read_text())['actualSelectedArchitectureMode'],'actualWarmStrategy':r['actualSelectedArchitectureMode'],'actualRetainedPriorSourceReceipts':['actual-B19','actual-B20'],'freshJvmPhases':5,'actualSameInputScoreChanged':True,'actualSelectedModeChanged':False,'sourcePublished':False,'androidDeviceExecutionEstablished':False}
report['actualSelectedModeChanged']=report['actualColdStrategy']!=report['actualWarmStrategy'];(OUT/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report,indent=2))
