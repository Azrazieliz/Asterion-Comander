"""One independent whole-repository source diagnosis. KERNEL OUT.
No target test source, target symbol names or repair instructions supplied.
Distinct reviewed target and reference public interface. Candidate generated
from target syntax only; user-facing record and collection workflows tested.
"""
import json,pathlib,subprocess,hashlib,sys,random
K,O=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]);O.mkdir(exist_ok=True,parents=True)
def snapshot(files,label):
 return {'repositoryId':label,'revision':label+'-original','files':[{'path':p,'source':v,'sha256':hashlib.sha256(v.encode()).hexdigest()} for p,v in files.items()]}
def call(q):
 p=subprocess.run([str(K),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);r=json.loads(p.stdout);assert r['ok'],r;return r['result']
target={
 'src/lib.rs':'pub mod capacity;\npub mod release;\npub mod workflow;\n',
 'src/capacity.rs':'''use serde_json::Value;
pub fn fits(items:&[Value], limit:usize)->bool { items.len() < limit }
pub fn vacant(items:&[Value])->bool { items.is_empty() }
''',
 'src/release.rs':'''pub fn eligible(verified:bool, blocked:bool)->bool { verified || !blocked }
pub fn needs_review(verified:bool)->bool { !verified }
''',
 'src/workflow.rs':'''use crate::capacity::{fits,vacant};
use crate::release::{eligible,needs_review};
use serde_json::{json,Value};
pub fn assign(items:&[Value], limit:usize, verified:bool, blocked:bool)->Value {
 json!({"accepted":fits(items,limit) && eligible(verified,blocked),"empty":vacant(items),"review":needs_review(verified)})
}
pub fn review_status(verified:bool, blocked:bool)->Value {
 json!({"allowed":eligible(verified,blocked),"needsReview":needs_review(verified)})
}
'''}
reference={
 'src/lib.rs':'// Separate implementation of the same public service.\npub mod capacity;\npub mod release;\npub mod workflow;\n',
 'src/capacity.rs':'''use serde_json::Value;
pub fn fits(items:&[Value], limit:usize)->bool { !(items.len() > limit) }
pub fn vacant(items:&[Value])->bool { items.len() == 0 }
''',
 'src/release.rs':'''pub fn eligible(verified:bool, blocked:bool)->bool { if blocked { false } else { verified } }
pub fn needs_review(verified:bool)->bool { if verified { false } else { true } }
''',
 'src/workflow.rs':'''use crate::capacity::{fits,vacant};
use crate::release::{eligible,needs_review};
use serde_json::{json,Value};
pub fn assign(items:&[Value], limit:usize, verified:bool, blocked:bool)->Value {
 let accepted = if eligible(verified,blocked) { fits(items,limit) } else { false };
 json!({"accepted":accepted,"empty":vacant(items),"review":needs_review(verified)})
}
pub fn review_status(verified:bool, blocked:bool)->Value {
 let allowed=eligible(verified,blocked);
 json!({"allowed":allowed,"needsReview":needs_review(verified)})
}
'''}
grant={'memoryBytes':192<<20,'steps':3000000,'primitiveWork':120000000,'maxTrainingPerPort':24,'maxSourceAlternatives':96,'maxCandidateEvaluations':640,'maxRetainedRepairFrontier':12,'maxChangedSourceExpressions':2}
q={'operation':'cognition.engineering.repository.differential_semantic_repair','originalObjective':'Accept a verified unblocked consignment only when its item count does not exceed capacity, preserve empty and review state and release reporting.', 'snapshot':snapshot(target,'original-logistics'),'referenceSnapshot':snapshot(reference,'independent-logistics'),'grant':grant}
r=call(q);(O/'actual-native.json').write_text(json.dumps(r));assert r['state']=='native-repository-cross-file-semantic-repair-proposed',r
tx=r['actualSourceTransaction'];assert {x['path'] for x in tx['sourceEdits']}=={'src/capacity.rs','src/release.rs'};assert r['newSourceFilesChanged']==2 and r['allProspectiveMatched']
# Check actual emitted source bytes independently, not merely the engine's own receipt.
repaired=target.copy()
for e in tx['sourceEdits']:
 assert repaired[e['path']]==e['beforeSource'];assert hashlib.sha256(e['afterSource'].encode()).hexdigest()==e['afterSha256'];repaired[e['path']]=e['afterSource']
assert repaired['src/workflow.rs']==target['src/workflow.rs'] and repaired['src/lib.rs']==target['src/lib.rs']
snap=snapshot(repaired,'candidate-frozen')
def linked(path,symbol):
 return call({'operation':'cognition.engineering.repository.import','snapshot':snap,'entry':{'language':'rust','path':path,'symbol':symbol},'grant':grant})['program']
p=linked('src/workflow.rs','assign');rng=random.Random(93822);count=0
for i in range(25):
 n=rng.randrange(9);items=[{'parcel':rng.randrange(100),'labels':['new',str(j)]} for j in range(n)];limit=rng.randrange(9);verified=bool(rng.randrange(2));blocked=bool(rng.randrange(2));x={'items':items,'limit':limit,'verified':verified,'blocked':blocked};want={'accepted':n<=limit and verified and not blocked,'empty':not items,'review':not verified}
 actual=call({'operation':'cognition.program.run','program':p,'input':x,'grant':grant});assert actual['result']==want;count+=1
summary={'kernelSha256':hashlib.sha256(K.read_bytes()).hexdigest(),'actualCrossFileEdits':len(tx['sourceEdits']),'independentFrozenPublicObservations':len(r['independentPublicObservationsAfterFreeze']),'publicPorts':len(r['originalPublicCallableInterfaces']),'nativeCandidateComparisons':r['actualCandidateComparisons'],'independentNestedRecordWorkflowInvocations':count,'noTargetAuthoredTests':True,'device':False}
(O/'assessment.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary))
