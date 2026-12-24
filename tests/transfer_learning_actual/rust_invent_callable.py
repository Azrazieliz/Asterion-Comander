"""Native learned Rust callable source invention. Acquire a higher-level
conditional decision mechanism from two distinct corrected original Rust
source projects; in a fresh connected original repository construct previously
absent callable candidates before target labels, select unique source site,
insert actual typed private module function and independently re-link every
original plus exactly new declaration; actual rustc verifies original public
workflows. No target expected values or new callable declaration given.
Usage KERNEL OUT [RUSTC]."""
import json,pathlib,subprocess,sys,os,shutil,itertools
K=pathlib.Path(sys.argv[1]).resolve();OUT=pathlib.Path(sys.argv[2]).resolve();OUT.mkdir(parents=True,exist_ok=True)
env=dict(os.environ);toolchain=K.parents[2]
if (toolchain/'rustup').is_dir():env.setdefault('RUSTUP_HOME',str(toolchain/'rustup'))
if (toolchain/'cargo').is_dir():env.setdefault('CARGO_HOME',str(toolchain/'cargo'))
RUSTC=sys.argv[3] if len(sys.argv)>3 else env.get('RUSTC') or shutil.which('rustc') or str(pathlib.Path(env.get('CARGO_HOME',str(toolchain/'cargo')))/'bin/rustc')
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':64,'maxTransferCandidates':64}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def params(names):return ', '.join(n+': bool' for n in names)
def original_logic(names,corrected=False):
 a,b,c,d=names
 return f'if {a} && {b} {{ if {c} {{ !{d} }} else {{ {d} }} }} else {{ false }}' if corrected else f'if {a} || {b} {{ if {c} {{ true }} else {{ {d} }} }} else {{ false }}'
def training(names,corrected=False):return {'src/lib.rs':'pub mod policy;\npub mod workflow;\n','src/policy.rs':f'// Original connected decision source.\npub fn admit({params(names)}) -> bool {{ {original_logic(names,corrected)} }}\n','src/workflow.rs':f'use crate::policy::admit;\npub fn classify({params(names)}) -> bool {{ admit({", ".join(names)}) }}\n'}
def snap(pkg,rev,files):return {'repositoryId':'fixture/rust-learned-invention/'+pkg,'revision':rev,'files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
def entry(path='src/workflow.rs'):return {'language':'rust','path':path,'symbol':'classify'}
def linked(pkg,names,rev,files):
 r=invoke({'operation':'cognition.engineering.repository.import','snapshot':snap(pkg,rev,files),'entry':entry(),'grant':GRANT});assert r['state']=='linked';return r['program']
examples=[]
for pkg,names in [('inventshipping',['manifest','license','road','rail']),('inventarchive',['verified','consent','disk','cloud'])]:
 before=linked(pkg,names,'original',training(names));after=linked(pkg,names,'corrected',training(names,True));cases=[]
 for i,vals in enumerate(itertools.product([False,True],repeat=4)):
  a,b,c,d=vals;cases.append({'sourceRoot':f'original-independent-training:{pkg}:{i}','input':dict(zip(names,vals)),'expected':a and b and (c!=d)})
 examples.append({'sourceRoot':'original-training:'+pkg,'beforeProgram':before,'afterProgram':after,'cases':cases})
learn=invoke({'operation':'cognition.engineering.transfer.learn','examples':examples,'grant':GRANT});(OUT/'learned.json').write_text(json.dumps(learn,indent=2));assert learn['state']=='candidate-transfer-rule-acquired',learn['state'];assert learn['rule']['body']['holeCount']>=4
pkg='inventpublication';names=['verified','consented','local','remote'];outer=['preview']+names;args=', '.join(names);logic=original_logic(names);a,b,c,d=names
files={'src/lib.rs':'pub mod policy;\npub mod preview;\npub mod workflow;\npub mod secondary;\n','src/policy.rs':f'// Preserve original policy source comments.\npub fn admit({params(names)}) -> bool {{ {logic} }}\n','src/preview.rs':f'pub fn admit({params(names)}) -> bool {{ {logic} }}\n','src/workflow.rs':f'use crate::policy::admit as policy_decide;\nuse crate::preview::admit as preview_decide;\npub fn classify({params(outer)}) -> bool {{ if preview {{ preview_decide({args}) }} else {{ policy_decide({args}) }} }}\n','src/secondary.rs':f'use crate::policy::admit;\npub fn classify({params(names)}) -> bool {{ admit({args}) }}\n'}
ref={'src/lib.rs':'pub mod reference;\n','src/reference.rs':f'pub fn classify({params(outer)}) -> bool {{ if preview {{ {logic} }} else {{ if !{a} {{ false }} else {{ if !{b} {{ false }} else {{ if {c} {{ !{d} }} else {{ {d} }} }} }} }} }}\n'}
r=invoke({'operation':'cognition.engineering.transfer.invent_callable','rule':learn['rule'],'snapshot':snap(pkg,'original',files),'entry':entry(),'targetSourceRoot':'rust-new-original:'+pkg,'referenceSnapshot':snap(pkg+'reference','independent-reference',ref),'referenceEntry':entry('src/reference.rs'),'referenceSourceRoot':'rust-independent-reference:'+pkg,'grant':GRANT});(OUT/'source-result.json').write_text(json.dumps(r,indent=2));assert r['state']=='learned-invented-callable-source-proposed',r['state'];assert r['candidateCount']==2 and sum(x['passedSelection'] for x in r['actualSelection'])==1 and r['candidateSetFrozenBeforeSelection'] and r['candidateFrozenBeforeHeldout']
decl=r['inventedDeclaration'];assert decl['sourceOwner']['path']=='src/policy.rs' and len(decl['parameters'])==4 and decl['sourceLexicalCaptureDerived'];source=r['candidate'];assert source['schema']=='asterion.control.invented-rust-source-callable/1' and source['sourcePath']=='src/policy.rs' and source['nativeInventedCallable'] and source['helperInsertion']['newDeclaration']['returnType']=='bool' and source['helperInsertion']['newDeclaration']['parameterTypes']==['bool']*4
name=decl['sourceName'];assert name not in files['src/policy.rs'] and f'fn {name}(' in source['replacementSource'] and source['replacementSource'].count(name)==2
link=r['sourceLinkage'];assert link['allOriginalAndExactlyOneNewSignatureIndependentlyLinked'] and link['actualDeclarationCount']==link['originalDeclarationCount']+1 and (link['exactWithCompleteNewSignatureMapping'] or link['actualLexicalAliasProof']['state']=='lexical-source-equivalent')
ev=r['referenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];assert len(cases)==32 and all(x['passed'] for x in r['actualSourceReproduction']);actual={}
for mode in ('baseline','repaired'):
 root=OUT/mode;root.mkdir(exist_ok=True)
 for p,s in {**files,'src/reference.rs':ref['src/reference.rs']}.items():
  f=root/p;f.parent.mkdir(exist_ok=True);f.write_text(source['replacementSource'] if mode=='repaired' and p==source['sourcePath'] else s)
 lines=[]
 for row in cases:
  inp=row['input'];a=', '.join(str(inp[n]).lower() for n in outer);b=', '.join(str(inp[n]).lower() for n in names);lines.append(f'println!("{{}}:{{}}:{{}}:{{}}",workflow::classify({a}),reference::classify({a}),secondary::classify({b}),reference::classify(false,{b}));')
 (root/'host.rs').write_text('\n'.join(f'#[path="src/{n}.rs"] mod {n};' for n in ['policy','preview','workflow','secondary','reference'])+'\nfn main(){\n'+'\n'.join(lines)+'\n}\n');subprocess.run([RUSTC,'--edition=2021',str(root/'host.rs'),'-o',str(root/'host')],check=True,env=env)
 actual[mode]=subprocess.check_output([root/'host'],text=True,env=env).splitlines();assert len(actual[mode])==len(cases)
 for row,line in zip(cases,actual[mode],strict=True):
  got,expected,secondary,secondaryref=line.split(':');assert expected==str(row['expected']).lower()
  if mode=='repaired':assert got==expected and secondary==secondaryref
assert any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);assert [p for p in files if (OUT/'baseline'/p).read_bytes()!=(OUT/'repaired'/p).read_bytes()]==['src/policy.rs']
P.stdin.close();P.wait();(OUT/'assessment.json').write_text(json.dumps({'actualAcquiredRule':learn,'actualInventedRustSourceCallable':r,'actualIndependentRustcComparison':actual,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Native invented previously absent reusable Rust callable',name,'from acquired multi-branch source algorithm; exact original module insertion, complete original+new signature linkage, two original public workflows and 32 actual rustc observations verified.',flush=True)
