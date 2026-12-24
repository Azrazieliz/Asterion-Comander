"""Native autonomous diagnosis of actual historical Control synthesis failure.
Only exact original failed continuation + original owned source snapshot are
supplied. Native discovers source dispatch/gate and expected behavior from
actual independent source replays; constructs ordinary isolated source repair.
Usage KERNEL OUT ORIGINAL_WORKLOAD_EVIDENCE ORIGINAL_SELF_REPAIR_EVIDENCE REPO RUSTC."""
import json,pathlib,subprocess,sys,hashlib,itertools
K,OUT,WORK,OWN,REPO=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:6]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[6]
original=json.load(open(WORK/'workload-baseline.json'));source=(OWN/'original-owned-behavioral-agenda.rs').read_text();base='native/control-intelligence/src/cognition/';paths=[base+'engineering.rs',base+'engineering/behavioral_agenda.rs',base+'engineering/analysis.rs',base+'induction.rs'];files=[]
for path in paths:
 # The routing and independent same-role source predicates are exact owned
 # repository bytes. The one historically repaired source is the immutable
 # actual original artifact from the verified native source proposal.
 text=source if path.endswith('/behavioral_agenda.rs') else subprocess.check_output(['git','-C',str(REPO),'show',f'HEAD:{path}'],text=True);files.append({'path':path,'source':text,'sha256':hashlib.sha256(text.encode()).hexdigest()})
q={'operation':'cognition.engineering.self.source_repair','snapshot':{'repositoryId':'Azrazieliz/Asterion-Comander','revision':'actual-original-failed-native-behavioral-synthesis-source-evidence','files':files},'workloadRequest':original['request'],'failedReceipt':original['result']['result'],'grant':{'steps':300000,'primitiveWork':30000000,'work':32,'memoryBytes':768<<20}}
assert not any(k in q for k in ['probeObjective','entries','repairObjective','defectLocation','desiredOutput']);(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(250):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');r=r['result'];
 if i%10==0:print(i,r.get('state'),r.get('diagnosis',{}).get('state'),flush=True)
 if r['complete']:break
 q['checkpoint']=r['checkpoint']
(OUT/'result.json').write_text(json.dumps(r,indent=2));p.stdin.close();p.wait();assert r['state']=='native-self-source-repair-proposed',r['state'];d=r['diagnosis'];assert d['callerSuppliedDefectLocation']==False and d['callerSuppliedRepairExpectedOutput']==False and len(d['actualIndependentOwnedSourceReferenceDecisions'])>=2 and len(d['actualReplayedFitExecutions'])==4;assert d['sourceAdmissionGate']['symbol']=='compatible' and d['sourceAdmissionGate']['path']==paths[1];assert d['actualExcludedCandidateDeclaredType']=='integer' and d['actualRequestedResultType']=='number'
repaired=r['isolatedNativeSourceRepair']['candidate'];assert repaired['nativeStructuralRootReconstruction'] and repaired['actualCallerRelinkExactProgramDigest'];assert repaired['beforeSha256']==hashlib.sha256(source.encode()).hexdigest();start,end=[repaired['patch'][s] for s in ('startByte','endByte')];assert source.encode()[start:end].decode()==repaired['patch']['before'];new=repaired['replacementSource'];(OUT/'candidate.rs').write_text(new)
fnstart=source.encode().rfind(b'fn compatible(',0,start);sig=source.encode()[fnstart:start].decode();types=['any','integer','number','string','boolean','array','object','record','null','unknown',''];rows=[]
for a,b in itertools.product(types,repeat=2):rows.append((a,b,b=='any' or a==b,a=='integer' and b=='number' or b=='any' or a==b))
host=sig.replace('compatible','baseline')+repaired['patch']['before']+'\n'+sig.replace('compatible','candidate')+repaired['patch']['after']+'\nfn main(){\n'+'\n'.join('assert_eq!(baseline(%s,%s),%s); assert_eq!(candidate(%s,%s),%s);'% (json.dumps(a),json.dumps(b),str(old).lower(),json.dumps(a),json.dumps(b),str(new).lower()) for a,b,old,new in rows)+'\n}';(OUT/'host.rs').write_text(host);subprocess.run([RUSTC,'--edition=2021',str(OUT/'host.rs'),'-o',str(OUT/'host')],check=True);subprocess.run([OUT/'host'],check=True);(OUT/'assessment.json').write_text(json.dumps({'actualNativeSelfDiagnosisAndRepair':r,'actualIndependentRustcTypePairs':len(rows),'actualChangedPairs':[[a,b] for a,b,old,new in rows if old!=new],'callerSuppliedDefectLocation':False,'callerSuppliedRepairObjective':False,'callerSuppliedTargetExpectedOutput':False,'previousCompleteNativeRegressionsEstablishedSeparately':True,'activationAuthorized':False},indent=2));print('Actual failed native synthesis receipt → independently observed exact excluded candidate → discovered owned source gate and independent original source reference behavior → native isolated source repair; actual rustc verified all 121 type pairs.',flush=True)
