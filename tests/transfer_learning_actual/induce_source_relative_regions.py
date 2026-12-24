"""Infer a previously absent multi-factor Rust Boolean correction region from
original source-relative behavior, not target conditions/expected outputs.
Actual independent Rust host checks boundary, both original decision branches,
all combinations of three independent approval constraints and preservation.
Usage KERNEL OUT RUSTC."""
import json,pathlib,subprocess,sys,itertools
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3]
source='''pub fn can_dispatch(available: i64, required: i64, reviewed: bool, expedited: bool, blocked: bool) -> bool {
    if available == required { false }
    else { if reviewed && !blocked { true } else { !expedited && !blocked } }
}
'''
objective='When available is equal to required, can_dispatch must behave the same as when available is one more than required.'
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':{'repositoryId':'fixture/dispatch-source-relative-region','revision':'original-unqualified-dispatch','files':[{'path':'src/dispatch.rs','source':source}]},'entries':[{'language':'rust','path':'src/dispatch.rs','symbol':'can_dispatch'}],'probeObjective':objective,'grant':{'steps':32768,'work':32,'memoryBytes':768<<20,'maxProbes':128}}
(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(250):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');r=r['result'];
 if i%10==0:print(i,r.get('state'),r.get('progress'),flush=True)
 if r['complete']:break
 q['checkpoint']=r['checkpoint']
(OUT/'result.json').write_text(json.dumps(r,indent=2));p.stdin.close();p.wait();assert r['state']=='objective-derived-isolated-repair-proposed',r['state'];assert r['selectedEdit']['sourceNodeOperation']=='observed-fit-correction-region-induction',r['selectedEdit'];assert r['selectedEdit']['selectionAndFinalEvidenceRead']==False and r['selectedEdit']['actualFitEvidenceOnly'];assert r['candidate']['nativeStructuralBooleanReconstruction'] and r['candidate']['actualCallerRelinkExactProgramDigest'];
new=r['candidate']['replacementSource'];(OUT/'candidate.rs').write_text(new);old=source.replace('can_dispatch','baseline');new=new.replace('can_dispatch','candidate');rows=[];checks=[]
for a,b,x,y,z in itertools.product(range(-3,4),range(-3,4),[False,True],[False,True],[False,True]):
 expected=(x or not y) and not z;baseline=expected and a!=b;args=', '.join([str(a),str(b),str(x).lower(),str(y).lower(),str(z).lower()]);checks.append(f'assert_eq!(baseline({args}),{str(baseline).lower()}); assert_eq!(candidate({args}),{str(expected).lower()});');rows.append({'input':[a,b,x,y,z],'expected':expected,'original':baseline})
host=old+'\n'+new+'\nfn main(){\n'+'\n'.join(checks)+'\n}';(OUT/'host.rs').write_text(host);subprocess.run([RUSTC,'--edition=2021',str(OUT/'host.rs'),'-o',str(OUT/'host')],check=True);subprocess.run([OUT/'host'],check=True);(OUT/'assessment.json').write_text(json.dumps({'actualNativeCandidate':r,'independentHostCases':rows,'independentHostCaseCount':len(rows),'targetLiteralOutputSupplied':False,'targetGuardConjunctionSupplied':False,'activationAuthorized':False},indent=2));print('Actual Rust independently induced multi-factor source correction from paired observed behavior; 392 Rust host cases verified.',flush=True)
