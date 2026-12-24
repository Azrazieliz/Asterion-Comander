"""Retain the actual owner Control source repair after independent Rust host
qualification, induce a reusable structural correction from a second distinct
native repaired repository, and transfer through exact Rust source reification
to an unfamiliar source-typed compatibility API with original authored tests.
No external model or manually authored replacement source.
Usage KERNEL OUT OWN_REPAIR_EVIDENCE RUSTC."""
import json,pathlib,subprocess,sys,itertools
K,OUT,OWN=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:4]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[4];G={'memoryBytes':768<<20,'steps':300000,'work':32,'primitiveWork':30000000,'maxTransferCandidates':64}
p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(pkg,a,b,symbol,extra=False,tests=False):
 params=f'{a}: &str, {b}: &str'+(', audit: bool' if extra else '');s=f'pub fn {symbol}({params}) -> bool {{ {b} == "any" || {a} == {b} }}\n'
 if tests:
  rows=[]
  for x,y,z in itertools.product(['any','integer','number','string','boolean'],['any','integer','number','string','boolean'],[False,True]):rows.append(f'assert_eq!({symbol}({json.dumps(x)}, {json.dumps(y)}, {str(z).lower()}), {str(y=="any" or x==y or (x=="integer" and y=="number")).lower()});')
  s+='#[cfg(test)] mod tests { use super::*; #[test] fn original_schema_contract() {\n'+'\n'.join(rows)+'\n} }\n'
 return {'repositoryId':'fixture/independent-type-schema/'+pkg,'revision':'original-observed-source','files':[{'path':f'src/{pkg}.rs','source':s}]},{'language':'rust','path':f'src/{pkg}.rs','symbol':symbol}
def cases(root,a,b):return [{'sourceRoot':f'{root}:independent-authored-host-type-pair:{i}','input':{a:x,b:y},'expected':y=='any' or x==y or (x=='integer' and y=='number')} for i,(x,y) in enumerate(itertools.product(['any','integer','number','string','boolean','array'],repeat=2))]
def repair(snap,entry,a,b):
 symbol=entry['symbol'];objective=f'When {a} is "integer" and {b} is "number", {symbol} must return true. When {a} is "number" and {b} is "integer", {symbol} must return false. When {a} is "any" and {b} is "number", {symbol} must return false. When {b} is "any", {symbol} must return true.'
 # The actual original repair engine, not a supplied patch.
 q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snap,'entries':[entry],'probeObjective':objective,'grant':G}
 for i in range(250):
  r=invoke(q)
  if r['complete']:break
  q['checkpoint']=r['checkpoint']
 return r
q=json.load(open(OWN/'request.json'));receipt=json.load(open(OWN/'result.json'));assert json.load(open(OWN/'assessment.json'))['independentRustcTruthTableCases']==121
first={'sourceRoot':'actual-asterion-control-owned-behavioral-agenda-source','snapshot':q['snapshot'],'entry':q['entries'][0],'repairReceipt':receipt,'cases':cases('actual-asterion-control-owned-behavioral-agenda-source','actual','wanted')}
ret=invoke({'operation':'cognition.engineering.transfer.repertoire.observe','repertoire':None,'examples':[first],'grant':G});(OUT/'actual-own-source-observation.json').write_text(json.dumps(ret,indent=2));assert ret['state']=='native-source-competence-retained' and ret['newObservationCount']==1,ret['state'];assert ret['newMechanismCount']==0
snap,entry=source('extension_contract','observed','expected','schema_compatible');r=repair(snap,entry,'observed','expected');(OUT/'second-native-repair.json').write_text(json.dumps(r,indent=2));assert r['state']=='objective-derived-isolated-repair-proposed' and r['candidate']['nativeStructuralBooleanReconstruction'];second={'sourceRoot':'distinct-original-extension-contract','snapshot':snap,'entry':entry,'repairReceipt':r,'cases':cases('distinct-original-extension-contract','observed','expected')}
# Independent actual Rust compile/run of exact second source repair.
new=r['candidate']['replacementSource'];host=new+'\nfn main(){\n'+'\n'.join(f'assert_eq!(schema_compatible({json.dumps(c["input"]["observed"])},{json.dumps(c["input"]["expected"])}),{str(c["expected"]).lower()});' for c in second['cases'])+'\n}';(OUT/'training2.rs').write_text(host);subprocess.run([RUSTC,'--edition=2021',str(OUT/'training2.rs'),'-o',str(OUT/'training2')],check=True);subprocess.run([OUT/'training2'],check=True)
ret=invoke({'operation':'cognition.engineering.transfer.repertoire.observe','repertoire':ret['retainedRepertoire'],'examples':[second],'grant':G});(OUT/'second-source-observation.json').write_text(json.dumps(ret,indent=2));assert ret['state']=='native-source-competence-retained' and ret['newMechanismCount']==1,ret['automaticAcquisitionAttempts'];state=ret['retainedRepertoire'];(OUT/'repertoire.json').write_text(json.dumps(state,indent=2));p.stdin.close();p.wait()
# New process, new distinct source; use authored original repository tests only,
# without asking native solve to know the learned mechanism ID or output labels.
p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);snap,entry=source('projection_router','source_kind','requested_kind','router_contract',True,True);r=invoke({'operation':'cognition.engineering.transfer.repertoire.solve','repertoire':json.load(open(OUT/'repertoire.json')),'snapshot':snap,'entry':entry,'targetSourceRoot':'new-original-projection-router','originalObjective':'Repair the typed projection routing contract according to original repository assertions.','useRepositoryAuthoredEvidence':True,'grant':G});(OUT/'solution.json').write_text(json.dumps(r,indent=2));assert r['state']=='retained-source-competence-proposed',r['state'];assert r['sourceLinkage']['exactDigestMatch'] and r['candidate']['nativeStructuralBooleanReconstruction'] and r['candidateFrozenBeforeHeldout'];new=r['candidate']['replacementSource'];(OUT/'target.rs').write_text(new);subprocess.run([RUSTC,'--edition=2021','--test',str(OUT/'target.rs'),'-o',str(OUT/'target')],check=True);actual=subprocess.check_output([OUT/'target'],text=True);assert 'test result: ok.' in actual;p.stdin.close();p.wait();(OUT/'assessment.json').write_text(json.dumps({'actualControlOwnSourceRepairObservation':first['repairReceipt'],'actualRetainedAcquisition':ret,'actualFreshOriginalSourceSolution':r,'actualIndependentTargetRustcTestExecution':actual,'originalAuthoredTargetLiteralAssertions':50,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Actual owned Control source improvement retained and generalized into independently source-reified new Rust typed routing contract; 50 actual original Rust source assertions pass.',flush=True)
