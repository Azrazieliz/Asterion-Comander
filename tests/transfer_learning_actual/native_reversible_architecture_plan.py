"""Actual multi-stage native source planning without supplying any root, rule,
strategy or target expression. Two distinct original implementation families
must be organized on successive generated source snapshots, including exact
rollback, and preserved in two separately compiled whole crates.
Usage KERNEL RUSTC OUT [--focused-b21-upstream]."""
import hashlib,itertools,json,pathlib,subprocess,sys
K,RC,O=(pathlib.Path(x).resolve() for x in sys.argv[1:4]);O.mkdir(exist_ok=True,parents=True);focused='--focused-b21-upstream' in sys.argv[4:]
# Distinct motifs from independent source owners: interval scheduling and
# fixed capability selection. Groups deliberately share their implementation;
# the challenge is to discover and compose both changes, not invent these inputs.
intbody='''{
 let within_lower_bound = sample >= floor;
 let within_upper_bound = sample <= ceiling;
 let ordinary_window = within_lower_bound && within_upper_bound && open;
 let after_hours_window = !open && override_access && sample == ceiling;
 let invalid_limits = floor > ceiling;
 let forbidden_lower_boundary = sample == floor && !allow_boundary;
 let admitted = ordinary_window || after_hours_window;
 !invalid_limits && !forbidden_lower_boundary && admitted
}
'''
boolbody='''{
 let normal_route = if portable {
     if connected { onboard && !offline } else { onboard && offline }
 } else {
     if connected { onboard || !offline } else { !onboard && offline }
 };
 let alternate_route = if degraded {
     if compact { offline && !connected } else { connected && !portable }
 } else {
     if compact { onboard && portable } else { !onboard || connected }
 };
 let permit = normal_route || alternate_route;
 let incomplete = degraded && portable && !offline && !onboard;
 permit && !incomplete
}
'''
files={'src/lib.rs':'pub mod appointments;\npub mod telemetry;\npub mod preview;\npub mod export;\n'}
for module,fn in [('appointments','fits'),('telemetry','within')]:files['src/'+module+'.rs']='pub fn '+fn+'(sample:i64,floor:i64,ceiling:i64,open:bool,override_access:bool,allow_boundary:bool)->bool '+intbody
for module,fn in [('preview','renderable'),('export','writable')]:files['src/'+module+'.rs']='pub fn '+fn+'(portable:bool,connected:bool,onboard:bool,offline:bool,degraded:bool,compact:bool)->bool '+boolbody
q={'operation':'cognition.engineering.self.architecture.plan','originalObjective':'Reorganize independently maintained scheduling and device logic without changing any public decision. Return a reversible source proposal.','snapshot':{'repositoryId':'fixture/offline-session-coordination','revision':'authored-original','files':[{'path':p,'source':s}for p,s in files.items()]},'grant':{'memoryBytes':768<<20,'steps':900000,'primitiveWork':90000000,'maxArchitectureStages':2,'maxArchitectureAttempts':1,'maxOriginalRoots':32,'maxProbesPerRoot':64}}
(O/'request.json').write_text(json.dumps(q));p=subprocess.run([K,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);raw=json.loads(p.stdout);assert raw['ok'],raw.get('error');r=raw['result'];(O/'result.json').write_text(json.dumps(r));assert r['state']=='native-independently-qualified-reversible-source-architecture-plan',r.get('lastUnselectedOrBlockedStage');assert r['actualIndependentSourceStages']==2 and r['actualDistinctOriginalOwnersReorganized']==4,(r['stopReason'],r['actualStageReceipts'],r['lastUnselectedOrBlockedStage'])
tx=r['actualReversibleSourceTransaction'];assert tx['forwardSourceInventoryReconstructedExactly'] and tx['reverseSourceInventoryReconstructedExactly'] and not r['productionActivationAuthorized'];edited=dict(files);h=lambda s:hashlib.sha256(s.encode()).hexdigest()
for e in tx['sourceEdits']:
 p=e['path'];before=files.get(p);assert before==e['beforeSource'] and (None if before is None else h(before))==e['beforeSha256'];after=e['afterSource'];assert h(after)==e['afterSha256'];edited[p]=after
reverse=dict(edited)
for e in reversed(tx['sourceEdits']):
 assert reverse[e['path']]==e['afterSource']
 if e['beforeSource'] is None:del reverse[e['path']]
 else:reverse[e['path']]=e['beforeSource']
assert reverse==files;assert len(set(edited)-set(files))==2
states={}
for label,fs in [('baseline',files),('candidate',edited)]:
 d=O/label
 for p,s in fs.items():f=d/p;f.parent.mkdir(exist_ok=True,parents=True);f.write_text(s)
 lib=d/'libsession.rlib';subprocess.run([RC,'--edition=2021','--crate-name','session','--crate-type=rlib',d/'src/lib.rs','-o',lib],check=True)
 host=d/'host.rs';host.write_text('fn main(){ for n in [-1,0,1,2,3] {for lo in [-1,0,1,2,3] {for hi in [-1,0,1,2,3]{for m in 0..8{let a=m&1!=0;let b=m&2!=0;let c=m&4!=0;println!("{}:{}",session::appointments::fits(n,lo,hi,a,b,c),session::telemetry::within(n,lo,hi,a,b,c));}}}} for m in 0..64{let a=m&1!=0;let b=m&2!=0;let c=m&4!=0;let d=m&8!=0;let e=m&16!=0;let f=m&32!=0;println!("{}:{}",session::preview::renderable(a,b,c,d,e,f),session::export::writable(a,b,c,d,e,f));}}')
 subprocess.run([RC,'--edition=2021',host,'--extern','session='+str(lib),'-o',d/'host'],check=True);states[label]=subprocess.check_output([d/'host'],text=True).splitlines()
assert states['baseline']==states['candidate'] and len(states['baseline'])==1064 and len(set(states['baseline']))==2
report={'actualIndependentReorganizationsComposed':2,'actualOriginalOwnersReorganized':4,'actualNativeInventedSourceModules':2,'actualForwardAndRollbackVerifiedIndependently':True,'actualOriginalAndFinalWholeRustCratesCompiled':True,'actualIndependentOriginalAndRevisedHostProfiles':1064,'actualOriginalAndRevisedPublicOutputComparisons':2128,'fullIntegratedKernel':not focused,'focusedExactPlannerAndPinnedNativeUpstream':focused,'ownerSourcePublication':False,'productionActivation':False};(O/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
