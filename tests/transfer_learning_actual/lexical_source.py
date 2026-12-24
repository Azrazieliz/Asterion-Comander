"""Actual sound lexical source proof enabling re-emission beyond operator
replacement without weakening original source validation. Learns a new
structural transformation from two original source programs, reuses it on a
fresh original multi-file repository with independent comparator source, then
compiles original baseline/candidate/reference in a real JVM. Negative proof
controls retain eager failing computations and prevent capture.
Usage: lexical_source.py KERNEL JDK_BIN OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);GRANT={'memoryBytes':768<<20,'steps':200000,'primitiveWork':20000000,'maxProbes':64}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(pkg,names,corrected=False):
 a,b=names[-2:];args=', '.join(names);params=', '.join('boolean '+x for x in names);expr=f'!({a} && {b})' if corrected else f'{a} || {b}'
 return {pkg+'/Policy.java':f'package {pkg}; public class Policy {{public static boolean reject({params}) {{return {expr};}} }}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static boolean canProceed({params}) {{return !Policy.reject({args});}} }}\n'}
def entry(owner,names):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':'canProceed','parameterTypes':['boolean']*len(names)}
def snapshot(pkg,rev,files):return {'repositoryId':'fixture/'+pkg,'revision':rev,'files':[{'path':p,'source':v} for p,v in files.items()]}
def linked(pkg,names,rev,files):
 r=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot(pkg,rev,files),'entry':entry(pkg+'.Workflow',names),'grant':GRANT});assert r['state']=='linked';return r['program']
examples=[]
for pkg,names in [('lexicalapproval',['one','two']),('lexicalrouting',['trace','primary','secondary'])]:
 p=linked(pkg,names,'original',source(pkg,names));r=linked(pkg,names,'corrected',source(pkg,names,True));cases=[]
 for i in range(1<<len(names)):
  inp={n:bool(i&(1<<k)) for k,n in enumerate(names)};cases.append({'sourceRoot':f'externally-authored-training:{pkg}:{i}','input':inp,'expected':inp[names[-2]] and inp[names[-1]]})
 examples.append({'sourceRoot':'original-training:'+pkg,'beforeProgram':p,'afterProgram':r,'cases':cases})
learn=invoke({'operation':'cognition.engineering.transfer.learn','examples':examples,'grant':GRANT});assert learn['state']=='candidate-transfer-rule-acquired',learn['state']
pkg='lexicalmedia';names=['trace','watermark','licenseVerified','sourceVerified'];params=', '.join('boolean '+x for x in names);files=source(pkg,names);refpkg=pkg+'reference';ref={refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static boolean canProceed({params}) {{if(licenseVerified){{return sourceVerified;}}else{{return false;}}}} }}\n'}
result=invoke({'operation':'cognition.engineering.transfer.repository','rule':learn['rule'],'snapshot':snapshot(pkg,'original',files),'entry':entry(pkg+'.Workflow',names),'targetSourceRoot':'original-unfamiliar:'+pkg,'referenceSnapshot':snapshot(refpkg,'independent-reference',ref),'referenceEntry':entry(refpkg+'.Reference',names),'referenceSourceRoot':'independent-reference:'+pkg,'grant':GRANT});(OUT/'source-result.json').write_text(json.dumps(result,indent=2));assert result['state']=='learned-repository-transfer-source-proposed',result['state']
assert result['lexicalAliasEquivalent'] and not result['exactSourceCandidateRelinked'];proof=result['lexicalAliasProof'];assert proof['state']=='lexical-source-equivalent' and proof['canonicalEquality'] and proof['right']['removedBoundVariableAliases']>=2 and not proof['executionResourceReceiptsEquivalent']
patch=result['candidate'];assert patch['sourcePath']==pkg+'/Policy.java' and not patch.get('minimalSourceTokenEdits',False) and patch['actualCallerRelinkLexicalAliasEquivalent'] and not patch['actualCallerRelinkAlphaEquivalent']
assert 'final boolean' in patch['replacementSource'] and '!(' in patch['replacementSource']
refe=result['referenceEvidence'];cases=refe['selectionCases']+refe['evaluationCases'];actual={}
for mode in ('baseline','repaired'):
 root=OUT/mode;root.mkdir(exist_ok=True)
 for path,text in {**files,**ref}.items():
  f=root/path;f.parent.mkdir(exist_ok=True);f.write_text(patch['replacementSource'] if mode=='repaired' and path==patch['sourcePath'] else text)
 lines=[]
 for row in cases:
  args=', '.join(str(row['input'][n]).lower() for n in names);lines.append(f'System.out.println(Workflow.canProceed({args})+":"+Reference.canProceed({args}));')
 (root/'Independent.java').write_text(f'import {pkg}.*; import {refpkg}.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',root,*sorted((root/pkg).glob('*.java')),*sorted((root/refpkg).glob('*.java')),root/'Independent.java'],check=True)
 actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines();assert len(actual[mode])==len(cases)
 for row,out in zip(cases,actual[mode],strict=True):
  observed,expected=out.split(':');assert expected==str(row['expected']).lower()
  if mode=='repaired':assert observed==expected
assert any(x.split(':')[0]!=x.split(':')[1] for x in actual['baseline']);assert (OUT/'baseline'/f'{pkg}/Workflow.java').read_bytes()==(OUT/'repaired'/f'{pkg}/Workflow.java').read_bytes()
print('Native learned new composite expression, re-emitted original helper with lexical aliases, proved canonical equivalence and matched all',len(cases),'actual JVM comparator cases',flush=True)
def lit(i):return {'op':'const','value':i}
def var(n):return {'op':'var','name':n}
def let(bindings,body):return {'op':'let','bindings':[{'name':k,'value':v} for k,v in bindings],'body':body}
def program(body):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','body':body}
def check(left,right):return invoke({'operation':'cognition.engineering.source.lexical_equivalence','leftProgram':program(left),'rightProgram':program(right),'grant':GRANT})
# Capture avoidance: alias y retains original x even after shadowing x.
left=let([('x',lit(1)),('y',var('x')),('x',lit(2))],var('y'));right=let([('first',lit(1)),('second',lit(2))],var('first'));same=check(left,right);assert same['state']=='lexical-source-equivalent'
wrong=check(left,let([('first',lit(1)),('second',lit(2))],var('second')));assert wrong['state']=='lexical-source-not-equivalent'
# Do not eliminate unused eager initializer: missing input selection can fail.
eager=check(let([('unused',{'op':'input','path':'/missing'})],lit(5)),lit(5));assert eager['state']=='lexical-source-not-equivalent'
P.stdin.close();P.wait();(OUT/'assessment.json').write_text(json.dumps({'actualAcquiredRule':learn,'actualRepositoryTransfer':result,'actualIndependentJvmComparison':actual,'captureAvoidancePositive':same,'captureMutationRejected':wrong,'eagerInitializerRemovalRejected':eager,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Capture-safe alias, incorrect capture rejection, and preservation of potentially failing eager input proven.',flush=True)
