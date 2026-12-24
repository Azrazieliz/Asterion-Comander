"""Native self-development cycle from ACTUAL earlier invented callable source.
Retain two independently invented/validated own-source implementations,
including exact new declaration receipts. New independent comparator source
evaluates each original again; native re-links original plus invented callable,
proves immutable capture abstraction and lexical normalization, learns the
underlying richer multi-branch algorithm from its own actual source outputs.
A fresh kernel solves a new source repository objective from the retained
checkpoint alone and invents another reusable callable. Real JVM validates
both original public callers. Usage: KERNEL JDK_BIN EARLIER_INVENTION_DIR OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); PRIOR=pathlib.Path(sys.argv[3]).resolve(); OUT=pathlib.Path(sys.argv[4]).resolve();OUT.mkdir(parents=True,exist_ok=True)
GRANT={'memoryBytes':768<<20,'steps':400000,'primitiveWork':40000000,'maxProbes':64,'maxTransferCandidates':128,'maxTransferEdits':3}
def invoke(q):
 p=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());p.stdin.close();p.wait();assert r['ok'],r.get('error');return r['result']
def params(names):return ', '.join('boolean '+n for n in names)
def entry(owner,names):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'decide','parameterTypes':['boolean']*len(names)}
def snap(pkg,rev,files):return {'repositoryId':'fixture/'+pkg,'revision':rev,'files':[{'path':p,'source':v} for p,v in files.items()]}
def source(pkg,names):
 a,b,u=names[-3:];outer=['preview']+names;args=', '.join(names);logic=f'if({a} || {b}){{if({u}){{return "rush";}}else{{return "standard";}}}}else{{return "blocked";}}'
 return {pkg+'/Policy.java':f'package {pkg}; public class Policy {{public static String decide({params(names)}) {{{logic}}}}}\n',pkg+'/Preview.java':f'package {pkg}; public class Preview {{public static String decide({params(names)}) {{{logic}}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static String decide({params(outer)}) {{if(preview){{return Preview.decide({args});}}else{{return Policy.decide({args});}}}}}}\n',pkg+'/Secondary.java':f'package {pkg}; public class Secondary {{public static String decide({params(names)}) {{return Policy.decide({args});}}}}\n'}
def reference(pkg,names,variant):
 a,b,u=names[-3:];outer=['preview']+names;refpkg=pkg+'reference'+variant
 if variant=='fresh':logic=f'return preview ? ({a} || {b} ? ({u} ? "rush" : "standard") : "blocked") : (!{a} ? "blocked" : (!{b} ? "review" : ({u} ? "rush" : "standard")));'
 else:logic=f'if(preview){{if({a} || {b}){{if({u}){{return "rush";}}else{{return "standard";}}}}else{{return "blocked";}}}}else{{if({a}){{if({b}){{if({u}){{return "rush";}}else{{return "standard";}}}}else{{return "review";}}}}else{{return "blocked";}}}}'
 return refpkg,{refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static String decide({params(outer)}) {{{logic}}}}}\n'}
def request(pkg,names,files,refpkg,ref,variant):return {'snapshot':snap(pkg,'original',files),'entry':entry(pkg+'.Workflow',['preview']+names),'targetSourceRoot':'own-invented-original:'+pkg,'referenceSnapshot':snap(refpkg,'independent-'+variant,ref),'referenceEntry':entry(refpkg+'.Reference',['preview']+names),'referenceSourceRoot':'independent-reference:'+pkg+':'+variant,'grant':GRANT}
def comparator(q):return invoke({'operation':'cognition.engineering.transfer.reference','targetSnapshot':q['snapshot'],'targetEntry':q['entry'],'targetSourceRoot':q['targetSourceRoot'],'referenceSnapshot':q['referenceSnapshot'],'referenceEntry':q['referenceEntry'],'referenceSourceRoot':q['referenceSourceRoot'],'grant':GRANT})
def host(pkg,names,files,refpkg,ref,receipt,ev):
 patch=receipt['candidate'];cases=ev['selectionCases']+ev['evaluationCases'];actual={};outer=['preview']+names
 for mode in ('baseline','repaired'):
  root=OUT/pkg/mode;root.mkdir(parents=True,exist_ok=True)
  for p,s in {**files,**ref}.items():
   f=root/p;f.parent.mkdir(exist_ok=True);f.write_text(patch['replacementSource'] if mode=='repaired' and p==patch['sourcePath'] else s)
  lines=[]
  for row in cases:
   inp=row['input'];args=', '.join(str(inp[n]).lower() for n in outer);secondary=', '.join(str(inp[n]).lower() for n in names);refargs=', '.join(['false']+[str(inp[n]).lower() for n in names]);lines.append(f'System.out.println(Workflow.decide({args})+":"+Reference.decide({args})+":"+Secondary.decide({secondary})+":"+Reference.decide({refargs}));')
  (root/'Independent.java').write_text(f'import {pkg}.*; import {refpkg}.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',root,*sorted((root/pkg).glob('*.java')),*sorted((root/refpkg).glob('*.java')),root/'Independent.java'],check=True)
  actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines();assert len(actual[mode])==len(cases)
  for row,line in zip(cases,actual[mode],strict=True):
   got,expected,secondary,secondaryref=line.split(':');assert expected==row['expected']
   if mode=='repaired':assert got==expected and secondary==secondaryref
 assert any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);return actual
old_rule=json.loads((PRIOR/'learned.json').read_text())['rule'];state=None;checkpoint=OUT/'retained.json';actual_observations=[];actual_inventions=[]
for i,(pkg,names) in enumerate([('inventpublication',['trace','verified','consent','urgent']),('owninventiondelivery',['addressReady','approved','urgent'])]):
 if i==0:files={f'{pkg}/{n}.java':(PRIOR/'baseline'/pkg/(n+'.java')).read_text() for n in ['Policy','Preview','Workflow','Secondary']};receipt=json.loads((PRIOR/'source-result.json').read_text())
 else:
  files=source(pkg,names);refpkg,ref=reference(pkg,names,'prior');q=request(pkg,names,files,refpkg,ref,'prior');receipt=invoke({'operation':'cognition.engineering.transfer.invent_callable','rule':old_rule,**q});assert receipt['state']=='learned-invented-callable-source-proposed',receipt['state'];(OUT/'second-invented-source.json').write_text(json.dumps(receipt,indent=2))
 # Actual previously invented source is not the independent fresh training
 # comparator. Use a distinct ternary-expression implementation instead.
 refpkg,ref=reference(pkg,names,'fresh');q=request(pkg,names,files,refpkg,ref,'fresh');ev=comparator(q);assert ev['state']=='native-generated-source-disjoint-reference-evidence';actual=host(pkg,names,files,refpkg,ref,receipt,ev);actual_inventions.append({'repository':pkg,'nativeInventedName':receipt['inventedDeclaration']['sourceName'],'actualIndependentJvmComparison':actual})
 if i:state=json.loads(checkpoint.read_text())
 retained=invoke({'operation':'cognition.engineering.transfer.repertoire.observe','repertoire':state,'examples':[{'sourceRoot':q['targetSourceRoot'],'snapshot':q['snapshot'],'entry':q['entry'],'repairReceipt':receipt,'referenceEvidence':ev}],'grant':GRANT});(OUT/f'observation-{i}.json').write_text(json.dumps(retained,indent=2));assert retained['state']=='native-source-competence-retained' and retained['newObservationCount']==1 and retained['newMechanismCount']==i,retained['state']
 observation=retained['retainedRepertoire']['body']['observations'][-1];proof=observation['sourceEvidence']['actualSourceNormalizationProof'];assert proof['actualInventedCallableAbstraction']['state']=='invented-callable-immutable-beta-equivalent' and proof['restoredOriginalLexicalVocabularyProof']['state']=='lexical-source-equivalent'
 if i:assert retained['newAcquiredMechanisms'][0]['kind']=='single' and retained['newAcquiredMechanisms'][0]['sealedMechanism']['body']['holeCount']>=3
 checkpoint.write_text(json.dumps(retained['retainedRepertoire'],indent=2));actual_observations.append({'repository':pkg,'actualSourceNormalizationProof':proof,'observationCount':retained['totalObservationCount'],'newMechanismCount':retained['newMechanismCount'],'receipt':retained['receipt']});print('Retained and learned from own previously invented exact source declaration:',pkg,'new acquired mechanisms',retained['newMechanismCount'],flush=True)
state=json.loads(checkpoint.read_text());pkg='owninventiondocuments';names=['trace','metadataReady','licenseVerified','expedite'];files=source(pkg,names);refpkg,ref=reference(pkg,names,'third');q=request(pkg,names,files,refpkg,ref,'third');r=invoke({'operation':'cognition.engineering.transfer.repertoire.solve','repertoire':state,'originalObjective':'Invent a reusable helper for verified source decision and review workflow, preserving the original preview behavior.',**q});(OUT/'final-source.json').write_text(json.dumps(r,indent=2));assert r['state']=='retained-source-competence-proposed' and r['inventedDeclaration']['newDeclarationPreviouslyAbsent'] and r['sourceLinkage']['allOriginalAndExactlyOneNewSignatureIndependentlyLinked'] and len(r['selectedMechanisms'])==1
assert r['candidateCount']==3 and sum(x['passedSelection'] for x in r['actualSelection'])==1 and r['candidateSetFrozenBeforeSelection'] and r['candidateFrozenBeforeHeldout'];actual=host(pkg,names,files,refpkg,ref,r,r['referenceEvidence']);checkpoint.write_text(json.dumps(r['retainedRepertoire'],indent=2));final=invoke({'operation':'cognition.engineering.transfer.repertoire.inspect','repertoire':json.loads(checkpoint.read_text())});assert final['observationCount']==2 and final['mechanismCount']==1 and final['experimentCount']==1
(OUT/'assessment.json').write_text(json.dumps({'actualPriorOwnInventedSourceHostValidation':actual_inventions,'actualLearnedOwnInventionObservations':actual_observations,'actualRetainedNewCallableSolution':r,'actualIndependentJvmComparison':actual,'actualFinalRepertoireInspection':final,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Actual learn→invent→validate→learn cycle consolidated two native invented source implementations, then automatically invented another fresh callable from its retained self-acquired competence; both original public workflows real JVM verified.',flush=True)
