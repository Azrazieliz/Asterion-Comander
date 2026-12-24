"""Native self-source repair of Control's real typed synthesis admission.
Use exact owned source (not a rewritten fixture), original requirement and
native objective-repair continuation. Compile the exact original/candidate
function bodies with a separately authored exhaustive type truth table.
Then a subsequent full native build must replay the actual workload request.
Usage KERNEL OUT OWNED_SOURCE RUSTC."""
import json,pathlib,subprocess,sys,hashlib,itertools,os
K,OUT,SRC=map(lambda s:pathlib.Path(s).resolve(),sys.argv[1:4]);OUT.mkdir(parents=True,exist_ok=True);rustc=sys.argv[4]
source=SRC.read_text();path='native/control-intelligence/src/cognition/engineering/behavioral_agenda.rs'
objective='When actual is "integer" and wanted is "number", compatible must return true. When actual is "number" and wanted is "integer", compatible must return false. When actual is "any" and wanted is "number", compatible must return false. When actual is "string" and wanted is "number", compatible must return false. When wanted is "any", compatible must return true. When actual is "integer" and wanted is "integer", compatible must return true.'
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':{'repositoryId':'Azrazieliz/Asterion-Comander','revision':'current-owned-source-subtype-regression','files':[{'path':path,'source':source}]},'entries':[{'language':'rust','path':path,'symbol':'compatible'}],'probeObjective':objective,'grant':{'memoryBytes':768<<20,'steps':100000,'primitiveWork':30000000,'maxProbes':64}}
# Preserve actual source and request before consuming any candidate output.
(OUT/'request.json').write_text(json.dumps(q,indent=2));P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(250):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');r=r['result'];
 if i%10==0:print(i,r.get('state'),r.get('progress'),flush=True)
 if r['complete']:break
 q['checkpoint']=r['checkpoint']
(OUT/'result.json').write_text(json.dumps(r,indent=2));P.stdin.close();P.wait();assert r['state']=='objective-derived-isolated-repair-proposed',r['state'];assert r['selectedEdit']['sourceNodeOperation']=='original-objective-contradiction-region-construction';p=r['candidate'];assert p['nativeStructuralBooleanReconstruction'] and p['actualCallerRelinkExactProgramDigest'] and p['sourcePath']==path
assert p['beforeSha256']==hashlib.sha256(source.encode()).hexdigest();start,end=[p['patch'][s] for s in ('startByte','endByte')];assert source.encode()[start:end].decode()==p['patch']['before'];revised=p['replacementSource'];assert revised==source.encode()[:start].decode()+p['patch']['after']+source.encode()[end:].decode();(OUT/'candidate.rs').write_text(revised)
# Actual original exact signature, exact candidate patch, and disjoint independent
# truth-table expectations. Nothing from native labels is used by this test.
fnstart=source.encode().rfind(b'fn compatible(',0,start);assert fnstart>=0;sig=source.encode()[fnstart:start].decode();types=['any','integer','number','string','boolean','array','object','record','null','unknown',''];rows=[]
for a,b in itertools.product(types,repeat=2):rows.append((a,b,b=='any' or a==b,a=='integer' and b=='number' or b=='any' or a==b))
fn='\n'.join('assert_eq!(baseline(%s,%s),%s); assert_eq!(candidate(%s,%s),%s);'% (json.dumps(a),json.dumps(b),str(old).lower(),json.dumps(a),json.dumps(b),str(new).lower()) for a,b,old,new in rows)
host=sig.replace('compatible','baseline')+p['patch']['before']+'\n'+sig.replace('compatible','candidate')+p['patch']['after']+'\nfn main(){\n'+fn+'\n}\n';(OUT/'host.rs').write_text(host);subprocess.run([rustc,'--edition=2021',str(OUT/'host.rs'),'-o',str(OUT/'host')],check=True);subprocess.run([OUT/'host'],check=True)
(OUT/'assessment.json').write_text(json.dumps({'actualNativeCandidate':r,'independentRustcTruthTableCases':len(rows),'changedBehaviorPairs':[[a,b] for a,b,old,new in rows if old!=new],'actualCompleteNativeKernelRegressionPending':True,'activationAuthorized':False},indent=2));print('Actual owned source candidate independently compiled, 121 type pairs; only integer->number changed. Full native agenda regression pending.',flush=True)
