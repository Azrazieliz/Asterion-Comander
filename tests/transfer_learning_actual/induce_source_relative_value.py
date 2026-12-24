"""Native observed structured-output induction in actual Rust source.
Only a source-relative outcome objective is supplied, not guard, output
representation, output values, data fields or computation. Native must infer
record, nested array, dynamic projections and conditional output from actual
fit trace, then independently source-link. Actual rustc host test verifies all
588 cross-domain records. Usage KERNEL OUT RUSTC BUILD_DEPS_ROOT."""
import json,pathlib,subprocess,sys
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3];DEPS=pathlib.Path(sys.argv[4]).resolve()
source='''use serde_json::{json, Value};
pub fn dispatch_record(available: i64, required: i64, verified: bool, blocked: bool, owner: &str) -> Value {
 if available == required { json!({"state":"held"}) }
 else { json!({"state": if verified && !blocked {"ready"} else {"pending"}, "request":required, "owner":owner, "audit":[verified,blocked]}) }
}
''';entry={'language':'rust','path':'src/dispatch_record.rs','symbol':'dispatch_record'};objective='When available is equal to required, dispatch_record must behave the same as when available is one more than required.'
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':{'repositoryId':'fixture/dispatch-structured-output-region','revision':'original-unqualified-record','files':[{'path':entry['path'],'source':source}]},'entries':[entry],'probeObjective':objective,'grant':{'steps':32768,'work':32,'memoryBytes':768<<20,'maxProbes':128}}
(OUT/'request.json').write_text(json.dumps(q,indent=2));p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(250):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');r=r['result'];
 if i%10==0:print(i,r.get('state'),r.get('progress'),flush=True)
 if r['complete']:break
 q['checkpoint']=r['checkpoint']
(OUT/'result.json').write_text(json.dumps(r,indent=2));p.stdin.close();p.wait();assert r['state']=='objective-derived-isolated-repair-proposed',r['state'];assert r['selectedEdit']['sourceNodeOperation']=='paired-observed-structured-output-induction',r['selectedEdit'];assert r['selectedEdit']['selectionAndFinalEvidenceRead']==False and r['selectedEdit']['actualFitEvidenceOnly'];assert r['selectedEdit']['nativeInducedOutputExpression']['op']=='record' and r['selectedEdit']['nativeInducedOutputExpression']['fields']['audit']['op']=='array';assert r['candidate']['nativeStructuralValueReconstruction'] and r['candidate']['actualCallerRelinkExactProgramDigest'];
new=r['candidate']['replacementSource'];(OUT/'candidate.rs').write_text(new);host='mod baseline {\n'+source+'\n}\nmod repaired {\n'+new+'\n}\n'+'''use serde_json::json;
fn main(){let mut count=0;for a in -3i64..=3{for b in -3i64..=3{for verified in [false,true]{for blocked in [false,true]{for owner in ["Gaia","archive/user", "Ω-new"]{let expected=json!({"state":if verified&&!blocked{"ready"}else{"pending"}, "request":b, "owner":owner,"audit":[verified,blocked]});let old=baseline::dispatch_record(a,b,verified,blocked,owner);assert_eq!(old,if a==b{json!({"state":"held"})}else{expected.clone()});assert_eq!(repaired::dispatch_record(a,b,verified,blocked,owner),expected);count+=1;}}}}}println!("{count} independent Rust structured outputs verified");}
''';(OUT/'host.rs').write_text(host);libs=list(DEPS.glob('serde_json/*/out/libserde_json-*.rlib'));assert libs;dirs=sorted(set(str(p.parent) for p in DEPS.glob('*/*/out/*.rlib')));cmd=[RUSTC,'--edition=2021',str(OUT/'host.rs'),'--extern','serde_json='+str(libs[0]),'-o',str(OUT/'host')];cmd.extend(x for d in dirs for x in ('-L','dependency='+d));subprocess.run(cmd,check=True);actual=subprocess.check_output([OUT/'host'],text=True);assert '588 independent Rust structured outputs verified' in actual,actual;(OUT/'assessment.json').write_text(json.dumps({'actualNativeCandidate':r,'actualIndependentRustcOutput':actual,'independentHostCaseCount':588,'targetLiteralOutputSupplied':False,'targetOutputStructureSupplied':False,'activationAuthorized':False},indent=2));print(actual,flush=True)
