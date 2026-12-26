"""One ordinary objective execution on a source repository with original
documentation and separately authored assertions. No second implementation,
expected response table, function name selection or repair edit supplied."""
import hashlib,json,pathlib,subprocess,sys,random
K,O=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]);O.mkdir(exist_ok=True,parents=True)
def call(q):
 p=subprocess.run([str(K),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
 r=json.loads(p.stdout);assert r['ok'],r;return r['result']
source={
'src/lib.rs':'pub mod routing;\npub mod display;\npub mod workspace;\n',
'src/routing.rs':'''pub fn within_budget(estimated:i64, available:i64)->bool { estimated < available }
#[cfg(test)] mod independently_written_checks {use super::*; #[test] fn exactly_available(){assert_eq!(within_budget(431,431),true);}}
''',
'src/display.rs':'''use serde_json::{json,Value};
fn assemble(left:&str,right:&str)->Value { json!(format!("{}{}",left,right)) }
pub fn display_label(prefix:&str,name:&str)->Value { assemble(name,prefix) }
#[cfg(test)] mod independently_written_checks {use super::*; #[test] fn original_label(){assert_eq!(display_label("inventory-","E42"),json!("inventory-E42"));}}
''',
'src/workspace.rs':'''use crate::routing::within_budget;
use crate::display::display_label;
use serde_json::{json,Value};
pub fn shipment_status(estimated:i64, available:i64, prefix:&str,name:&str)->Value {
 json!({"allowed":within_budget(estimated,available),"label":display_label(prefix,name)})
}
''',
'README.md':'''The display label must return prefix followed by name.
When estimated is 7 and available is 7 and prefix is "route-" and name is "id", the shipment status must return {"allowed":true,"label":"route-id"}.
The interface should inspire confidence and remain ergonomic.
'''}
def snapshot(files,label):
 return {'repositoryId':label,'revision':'original-reviewed-source','files':[{'path':p,'source':v,'sha256':hashlib.sha256(v.encode()).hexdigest()} for p,v in files.items()]}
objective="The within budget decision must return true exactly when estimated is at most available. Also preserve the user's operational workflow."
grant={'memoryBytes':192<<20,'steps':4000000,'primitiveWork':140000000,'maxSourceAlternatives':128,'maxCandidateEvaluations':640,'maxRetainedRepairFrontier':16,'maxChangedSourceExpressions':3}
r=call({'operation':'cognition.engineering.repository.objective_repair','probeObjective':objective,'snapshot':snapshot(source,'dispatch-workspace'),'grant':grant})
(O/'actual-native.json').write_text(json.dumps(r));assert r['state']=='native-documentary-repository-source-candidate-needs-independent-objective-evidence',r
assert r['explicitOwnerObjectiveRules']>=2 and len(r['originalObjectiveEvidence']['derivedRequirements'])>=3
assert len(r['originalObjectiveEvidence']['unresolvedOriginalIntent'])>=1 and r['completeOriginalIntentMapped'] is False
assert r['independentDisjointAuthoredInputs']>=1 and r['allExplicitContractAndAuthoredChecksMatched']
artifact=r['editableCandidateArtifact'];assert artifact['objectiveMeaningUnresolved'] and not artifact['externalHostExecutionAuthorized']
assert {e['path'] for e in artifact['sourceEdits']}=={'src/routing.rs','src/display.rs'}
edited=source.copy()
for e in artifact['sourceEdits']:
 assert hashlib.sha256(edited[e['path']].encode()).hexdigest()==e['beforeSha256'];edited[e['path']]=e['replacementSource']
 assert hashlib.sha256(edited[e['path']].encode()).hexdigest()==e['afterSha256']
assert edited['README.md']==source['README.md'] and edited['src/workspace.rs']==source['src/workspace.rs']
# Separate executable review after source construction, not passed to fitting.
p=call({'operation':'cognition.engineering.repository.import','snapshot':snapshot(edited,'frozen-candidate'),'entry':{'language':'rust','path':'src/workspace.rs','symbol':'shipment_status'},'grant':grant})['program']
rng=random.Random(92154);count=0
for i in range(25):
 x={'estimated':rng.randrange(-5,40),'available':rng.randrange(-5,40),'prefix':rng.choice(('Ω-','', 'cargo/')),'name':f'number-{i}'}
 expected={'allowed':x['estimated']<=x['available'],'label':x['prefix']+x['name']}
 actual=call({'operation':'cognition.program.run','program':p,'input':x,'grant':grant});assert actual['result']==expected;count+=1
summary={'kernelSha256':hashlib.sha256(K.read_bytes()).hexdigest(),'actualCrossFileEdits':len(artifact['sourceEdits']),'independentDisjointAuthoredAssertions':r['independentDisjointAuthoredInputs'],'derivedRequirementCount':len(r['originalObjectiveEvidence']['derivedRequirements']),'unresolvedOriginalIntentCount':len(r['originalObjectiveEvidence']['unresolvedOriginalIntent']),'actualCandidateComparisons':r.get('actualCandidateComparisons'),'independentlyEvaluatedCompleteWorkflowInvocations':count,'referenceSourceSupplied':False,'originalSecondAuthoredMacroAssertionNotStaticallyQualified':len(r['independentlyAuthoredOriginalAssertionsAfterFreeze'])<2,'originalIntentFullyMapped':False,'candidateEditable':True,'device':False}
(O/'assessment.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary))
