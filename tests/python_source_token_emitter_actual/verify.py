"""Verify exact native emitter on an independently authored source program.
This explicitly supplies a hypothetical semantic candidate to the emitter;
it is not proof of autonomous candidate discovery.
Usage: verify.py <kernel> <repo> <output>
"""
import ast, hashlib, json, pathlib, subprocess, sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
path='orderflow/rules/eligibility.py'
source='''"""Original developer-maintained source; retain unrelated text."""
def unrelated(n: int) -> int:
    return n + 4

def reservation_allowed(credit: int, approved: bool, active: bool) -> bool:
    # Preserve this independently owned policy commentary and source layout.
    return credit > 0 and approved and active
'''
# Native imports exact original, with generic control source as distractor.
snapshot={'repositoryId':'fixture/independent-source-preservation','revision':'original','files':[{'path':path,'source':source},{'path':'asterion_remote/context_requirements.py','source':(repo/'asterion_remote/context_requirements.py').read_text(encoding='utf-8')}]}
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');return r['result']
entry={'language':'python','module':'orderflow.rules.eligibility','symbol':'reservation_allowed'}
q={'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':{'memoryBytes':768<<20}}
linked=invoke(q);original=linked['program']
# Independently authored hypothetical semantic candidate. Use native source
# import solely to obtain its semantic representation, because manually
# changing every compiler-generated gt would alter unrelated synthetic tests.
expected=source.replace('credit > 0','credit >= 0')
candidate=invoke({'operation':'cognition.engineering.python.import','entry':'reservation_allowed','sourcePath':path,'source':expected,'grant':{'memoryBytes':64<<20}})['program']
assert candidate!=original
proposal=invoke({'operation':'cognition.engineering.python.emit','source':source,'binding':linked['originalEntryBinding'],'program':candidate})
assert proposal['minimalSourceTokenEdits']==True,proposal.get('sourceConstruction')
actual=proposal['replacementSource'];expected=source.replace('credit > 0','credit >= 0');assert actual==expected
new_snapshot=json.loads(json.dumps(snapshot));new_snapshot['files'][0]['source']=actual;new_snapshot['revision']='isolated-candidate'
relinked=invoke(dict(q,snapshot=new_snapshot));assert relinked['program']==candidate
# Independent real Python execution, untouched other function and comment retained.
old={};new={};exec(compile(source,path,'exec'),old);exec(compile(actual,path,'exec'),new)
inputs=[(c,a,b) for c in (-20,-1,0,1,5,1000) for a in (False,True) for b in (False,True)]
for c,a,b in inputs:
 assert old['reservation_allowed'](c,a,b)==(c>0 and a and b)
 assert new['reservation_allowed'](c,a,b)==(c>=0 and a and b)
 assert old['unrelated'](c)==new['unrelated'](c)==c+4
p.stdin.close();p.wait()
r={'schema':'asterion.control.python-source-token-emission-qualification/1','originalSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'replacementSourceSha256':hashlib.sha256(actual.encode()).hexdigest(),'exactNativeProgramRelinked':True,'exactOriginalUnaffectedBytesRetained':True,'actualIndependentHostCases':len(inputs),'nativeProposal':proposal,'semanticCandidateIndependentlySuppliedForEmitterQualification':True,'nativeAutonomousCandidateDiscoveryQualifiedByThisTest':False}
(out/'assessment.json').write_text(json.dumps(r,indent=2));print('Verified exact original-source surgical emitter, full native relink, and',len(inputs),'independent original/revised host cases.')
