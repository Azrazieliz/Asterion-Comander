"""Native composition of independently acquired non-token Rust mechanisms
in two original reached dependency units. Exact semantic source materializer
constructs both new owned bodies, preserves original signatures and other
files, and re-links the entire original public workflow. Actual Rust host
verifies both original helper APIs, main workflow and dependent callers across
256 complete Boolean inputs. Usage KERNEL OUT RUSTC BUILD_DEPS_ROOT."""
import json,pathlib,subprocess,sys,itertools
K,OUT=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3]);OUT.mkdir(exist_ok=True,parents=True);RUSTC=sys.argv[3];DEPS=pathlib.Path(sys.argv[4]).resolve();GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':256,'maxTransferEdits':2,'maxTransferCandidates':128}
p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');return r['result']
def snap(pkg,rev,files):return {'repositoryId':'fixture/rust-structural-multi-source/'+pkg,'revision':rev,'files':[{'path':k,'source':v} for k,v in sorted(files.items())]}
def params(names):return ', '.join(n+': bool' for n in names)
def entry(path='src/workflow.rs',symbol='classify'):return {'language':'rust','path':path,'symbol':symbol}
def logic(names,mode,after=False):
 a,b,c,d=names
 if mode==1:return f'if {a} && {b} {{ if {c} {{ !{d} }} else {{ {d} }} }} else {{ false }}' if after else f'if {a} || {b} {{ if {c} {{ true }} else {{ {d} }} }} else {{ false }}'
 return f'if {c} {{ {d} && {a} }} else {{ {a} || {b} }}' if after else f'if {a} && {b} {{ !{c} }} else {{ {d} }}'
def expected(vals,mode):
 a,b,c,d=vals
 return a and b and (c!=d) if mode==1 else (d and a if c else a or b)
def training(names,mode,after):return {'src/lib.rs':'pub mod policy;\npub mod workflow;\n','src/policy.rs':f'pub fn decision({params(names)}) -> bool {{ {logic(names,mode,after)} }}\n','src/workflow.rs':f'use crate::policy::decision;\npub fn classify({params(names)}) -> bool {{ decision({", ".join(names)}) }}\n'}
rules=[]
for mode,projects in [(1,[('firstcargo',['manifest','license','road','rail']),('secondarchive',['verified','consent','disk','cloud'])]),(2,[('thirdnotice',['read','urgent','muted','override_flag']),('fourthqueue',['visible','ready','paused','fallback'])])]:
 examples=[]
 for pkg,names in projects:
  programs=[]
  for rev,after in [('original',False),('corrected',True)]:
   source=invoke({'operation':'cognition.engineering.repository.import','snapshot':snap(pkg,rev,training(names,mode,after)),'entry':entry(),'grant':GRANT});assert source['state']=='linked';programs.append(source['program'])
  cases=[{'sourceRoot':f'original-independent-training:{pkg}:{i}','input':dict(zip(names,v)),'expected':expected(v,mode)} for i,v in enumerate(itertools.product([False,True],repeat=4))];examples.append({'sourceRoot':'original-training:'+pkg,'beforeProgram':programs[0],'afterProgram':programs[1],'cases':cases})
 result=invoke({'operation':'cognition.engineering.transfer.learn','examples':examples,'grant':GRANT});(OUT/f'learned-{mode}.json').write_text(json.dumps(result,indent=2));assert result['state']=='candidate-transfer-rule-acquired',result['state'];rules.append(result['rule'])
assert rules[0]['digest']!=rules[1]['digest'];policy=['verified','consented','local','remote'];notice=['reviewed','urgent','muted','fallback'];names=policy+notice;pa=', '.join(policy);na=', '.join(notice)
files={'src/lib.rs':'pub mod policy;\npub mod notice;\npub mod workflow;\npub mod secondary;\n','src/policy.rs':f'// Original gate source retained.\npub fn admit({params(policy)}) -> bool {{ {logic(policy,1)} }}\n','src/notice.rs':f'// Original notice source retained.\npub fn notify({params(notice)}) -> bool {{ {logic(notice,2)} }}\n','src/workflow.rs':f'use crate::policy::admit;\nuse crate::notice::notify;\nuse serde_json::{{json,Value}};\npub fn classify({params(names)}) -> Value {{ json!({{"admitted":admit({pa}),"notified":notify({na})}}) }}\n','src/secondary.rs':f'use crate::policy::admit;\nuse crate::notice::notify;\npub fn admission({params(policy)}) -> bool {{ admit({pa}) }}\npub fn notification({params(notice)}) -> bool {{ notify({na}) }}\n'}
# Independent reference code structurally differs in spelling and control
# order; neither new native target expression nor source patch is supplied.
a,b,c,d=policy;e,f,g,h=notice
ref={'src/reference.rs':f'use serde_json::{{json,Value}};\npub fn classify({params(names)}) -> Value {{ json!({{"admitted":if !{a} {{ false }} else {{ if !{b} {{ false }} else {{ {c} != {d} }} }},"notified":if !{g} {{ {e} || {f} }} else {{ {e} && {h} }}}}) }}'}
result=invoke({'operation':'cognition.engineering.transfer.repository','composeLearnedRules':True,'rules':rules,'originalObjective':'Make independent publication eligibility and notification preferences behave according to their respective actual reference decisions.','snapshot':snap('targetoriginal','original',files),'entry':entry(),'targetSourceRoot':'rust-new-connected-workflow','referenceSnapshot':snap('targetreference','independent',ref),'referenceEntry':entry('src/reference.rs'),'referenceSourceRoot':'rust-independent-workflow-reference','grant':GRANT});(OUT/'source-result.json').write_text(json.dumps(result,indent=2));p.stdin.close();p.wait();assert result['state']=='learned-repository-transfer-source-proposed',result['state'];n=result['nativeTransfer'];assert len(n['selectedEdits'])==2 and len(n['selectedRuleDigests'])==2 and n['candidateFrozenBeforeHeldout'];candidate=result['candidate'];assert candidate['nativeStructuralMultiDeclarationReconstruction'] and candidate['entireOriginalRustRepositoryClosureRelinked'] and candidate['actualCallerRelinkExactProgramDigest'];changes={v['path']:v for v in candidate['sourceEdits']};assert set(changes)=={'src/policy.rs','src/notice.rs'}
libs=list(DEPS.glob('serde_json/*/out/libserde_json-*.rlib'));assert libs;dirs=sorted(set(str(p.parent) for p in DEPS.glob('*/*/out/*.rlib')));root=OUT/'repaired';root.mkdir(exist_ok=True)
for path,text in {**files,**ref}.items():f=root/path;f.parent.mkdir(exist_ok=True,parents=True);f.write_text(changes[path]['replacementSource'] if path in changes else text)
checks=[]
for values in itertools.product([False,True],repeat=8):
 vals=', '.join(str(v).lower() for v in values);a=', '.join(str(v).lower() for v in values[:4]);b=', '.join(str(v).lower() for v in values[4:]);checks.append(f'assert_eq!(workflow::classify({vals}),reference::classify({vals})); assert_eq!(secondary::admission({a}),{str(expected(values[:4],1)).lower()}); assert_eq!(secondary::notification({b}),{str(expected(values[4:],2)).lower()});')
(root/'host.rs').write_text('\n'.join(f'#[path="src/{m}.rs"] mod {m};' for m in ['policy','notice','workflow','secondary','reference'])+'\nfn main(){\n'+'\n'.join(checks)+'\n}\n');cmd=[RUSTC,'--edition=2021',str(root/'host.rs'),'--extern','serde_json='+str(libs[0]),'-o',str(root/'host')];cmd.extend(x for d in dirs for x in ('-L','dependency='+d));subprocess.run(cmd,check=True);subprocess.run([root/'host'],check=True);(OUT/'assessment.json').write_text(json.dumps({'actualNativeCoordinatedStructuralRepair':result,'actualIndependentHostCases':256,'actualIndependentOriginalPublicCallerWorkflows':3,'actualChangedOriginalPaths':sorted(changes),'activationAuthorized':False},indent=2));print('Native independently acquired and composed two new Rust source algorithms in exact original modules; 256 actual independent rustc workflow cases and dependent callers verified.',flush=True)
