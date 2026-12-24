"""Evidence-qualified invention of a previously absent reusable source callable.
Native acquires a multi-branch decision algorithm from two separate corrected
original source projects, discovers two possible matching original declarations
in a new repository, abstracts lexical parameters into a new native function
BEFORE target behavior labels, selects one function-invention candidate,
actually inserts its new private static declaration into the exact original
Java source, independently re-links every old plus the new signature, proves
strict semantic correspondence and runs actual JVM workflows. No target repair,
new declaration, signature, candidate patch or expected values are supplied.
Usage: invent_callable.py KERNEL JDK_BIN OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':64,'maxTransferCandidates':64}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def old_logic(a,b,u):return f'if({a} || {b}){{if({u}){{return "rush";}}else{{return "standard";}}}}else{{return "blocked";}}'
def corrected_logic(a,b,u):return f'if(!{a}){{return "blocked";}}else{{if(!{b}){{return "review";}}else{{if({u}){{return "rush";}}else{{return "standard";}}}}}}'
def params(names):return ', '.join('boolean '+n for n in names)
def training(pkg,names,corrected=False):
 a,b,u=names[-3:];logic=corrected_logic(a,b,u) if corrected else old_logic(a,b,u)
 return {pkg+'/Policy.java':f'package {pkg}; public class Policy {{public static String decide({params(names)}) {{{logic}}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static String decide({params(names)}) {{return Policy.decide({", ".join(names)});}}}}\n'}
def snap(pkg,rev,files):return {'repositoryId':'fixture/'+pkg,'revision':rev,'files':[{'path':p,'source':v} for p,v in files.items()]}
def entry(owner,names):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'decide','parameterTypes':['boolean']*len(names)}
def linked(pkg,names,rev,files):
 r=invoke({'operation':'cognition.engineering.repository.import','snapshot':snap(pkg,rev,files),'entry':entry(pkg+'.Workflow',names),'grant':GRANT});assert r['state']=='linked';return r['program']
examples=[]
for pkg,names in [('inventshipping',['address','approved','urgent']),('inventarchive',['trace','source','consent','expedite'])]:
 before=linked(pkg,names,'original',training(pkg,names));after=linked(pkg,names,'corrected',training(pkg,names,True));cases=[]
 for i in range(1<<len(names)):
  inp={n:bool(i&(1<<k)) for k,n in enumerate(names)};a,b,u=(inp[n] for n in names[-3:]);expected='blocked' if not a else 'review' if not b else 'rush' if u else 'standard';cases.append({'sourceRoot':f'independent-original-training:{pkg}:{i}','input':inp,'expected':expected})
 examples.append({'sourceRoot':'original-training:'+pkg,'beforeProgram':before,'afterProgram':after,'cases':cases})
learn=invoke({'operation':'cognition.engineering.transfer.learn','examples':examples,'grant':GRANT});(OUT/'learned.json').write_text(json.dumps(learn,indent=2));assert learn['state']=='candidate-transfer-rule-acquired',learn['state'];assert learn['rule']['body']['holeCount']>=3
pkg='inventpublication';names=['trace','verified','consent','urgent'];outer=['preview']+names;a,b,u=names[-3:];args=', '.join(names);logic=old_logic(a,b,u)
files={pkg+'/Policy.java':f'package {pkg}; public class Policy {{public static String decide({params(names)}) {{{logic}}}}}\n',pkg+'/Preview.java':f'package {pkg}; public class Preview {{public static String decide({params(names)}) {{{logic}}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static String decide({params(outer)}) {{if(preview){{return Preview.decide({args});}}else{{return Policy.decide({args});}}}}}}\n',pkg+'/Secondary.java':f'package {pkg}; public class Secondary {{public static String decide({params(names)}) {{return Policy.decide({args});}}}}\n'}
refpkg=pkg+'reference';ref={refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static String decide({params(outer)}) {{if(preview){{if(verified || consent){{if(urgent){{return "rush";}}else{{return "standard";}}}}else{{return "blocked";}}}}else{{if(verified){{if(consent){{if(urgent){{return "rush";}}else{{return "standard";}}}}else{{return "review";}}}}else{{return "blocked";}}}}}}}}\n'}
r=invoke({'operation':'cognition.engineering.transfer.invent_callable','rule':learn['rule'],'snapshot':snap(pkg,'original',files),'entry':entry(pkg+'.Workflow',outer),'targetSourceRoot':'new-original:'+pkg,'referenceSnapshot':snap(refpkg,'independent-reference',ref),'referenceEntry':entry(refpkg+'.Reference',outer),'referenceSourceRoot':'independent-reference:'+pkg,'grant':GRANT});(OUT/'source-result.json').write_text(json.dumps(r,indent=2));assert r['state']=='learned-invented-callable-source-proposed',r['state'];assert r['candidateCount']==2 and sum(x['passedSelection'] for x in r['actualSelection'])==1 and r['candidateSetFrozenBeforeSelection'] and r['candidateFrozenBeforeHeldout']
decl=r['inventedDeclaration'];assert decl['sourceOwner']['path']==pkg+'/Policy.java' and decl['newDeclarationPreviouslyAbsent'] and decl['sourceLexicalCaptureDerived'] and len(decl['parameters'])==3
source=r['candidate'];assert source['nativeInventedCallable'] and source['sourcePath']==pkg+'/Policy.java' and source['helperInsertion']['newDeclaration']['returnType']=='String' and source['helperInsertion']['newDeclaration']['parameterTypes']==['boolean']*3
name=decl['sourceName'];assert name not in files[pkg+'/Policy.java'] and f'private static String {name}(' in source['replacementSource'] and source['replacementSource'].count(name)==2
link=r['sourceLinkage'];assert link['allOriginalAndExactlyOneNewSignatureIndependentlyLinked'] and link['actualDeclarationCount']==link['originalDeclarationCount']+1 and (link['exactWithCompleteNewSignatureMapping'] or link['actualLexicalAliasProof']['state']=='lexical-source-equivalent')
ev=r['referenceEvidence'];cases=ev['selectionCases']+ev['evaluationCases'];assert len(cases)==32 and all(x['passed'] for x in r['actualSourceReproduction']);actual={}
for mode in ('baseline','repaired'):
 root=OUT/mode;root.mkdir(exist_ok=True)
 for p,s in {**files,**ref}.items():
  f=root/p;f.parent.mkdir(exist_ok=True);f.write_text(source['replacementSource'] if mode=='repaired' and p==source['sourcePath'] else s)
 lines=[]
 for row in cases:
  inp=row['input'];args=', '.join(str(inp[n]).lower() for n in outer);secondary=', '.join(str(inp[n]).lower() for n in names);refargs=', '.join(['false']+[str(inp[n]).lower() for n in names]);lines.append(f'System.out.println(Workflow.decide({args})+":"+Reference.decide({args})+":"+Secondary.decide({secondary})+":"+Reference.decide({refargs}));')
 (root/'Independent.java').write_text(f'import {pkg}.*; import {refpkg}.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',root,*sorted((root/pkg).glob('*.java')),*sorted((root/refpkg).glob('*.java')),root/'Independent.java'],check=True)
 actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines();assert len(actual[mode])==len(cases)
 for row,line in zip(cases,actual[mode],strict=True):
  got,expected,secondary,secondaryref=line.split(':');assert expected==row['expected']
  if mode=='repaired':assert got==expected and secondary==secondaryref
assert any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);assert [p for p in files if (OUT/'baseline'/p).read_bytes()!=(OUT/'repaired'/p).read_bytes()]==[pkg+'/Policy.java']
P.stdin.close();P.wait();(OUT/'assessment.json').write_text(json.dumps({'actualAcquiredRule':learn,'actualInventedSourceCallable':r,'actualIndependentJvmComparison':actual,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Native invented previously absent reusable callable',name,'from acquired multi-branch source algorithm; exact original source insertion, complete new signature linkage, two original public caller workflows and 32 actual JVM observations verified.',flush=True)
