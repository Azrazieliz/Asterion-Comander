"""Learn two mechanisms from actual native multi-source repair receipts.
The first original repair was already independently source-repaired and JVM
validated. A second unseen project has a different range and native independently
constructs its two source patches from natural behavioral requirements. The
causal acquisition mechanism receives exact original snapshots, own receipts,
and independent comparator observations, never a hand-supplied corrected
training program. It learns both distinct mechanisms, then transfers to a new
original status-returning source repository. Usage: KERNEL JDK_BIN OLD_RECEIPT OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); JDK=pathlib.Path(sys.argv[2]).resolve(); OLD=pathlib.Path(sys.argv[3]).resolve(); OUT=pathlib.Path(sys.argv[4]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);GRANT={'memoryBytes':768<<20,'steps':300000,'primitiveWork':30000000,'maxProbes':128,'maxTransferEdits':2,'maxTransferCandidates':128}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(pkg,v,lo,hi,names):
 low,high,public,other,first,second=names
 return {f'{pkg}/{low}.java':f'package {pkg};\npublic class {low} {{ public static boolean allowed(int {v}) {{ return {v} > {lo}; }} }}\n',f'{pkg}/{high}.java':f'package {pkg};\npublic class {high} {{ public static boolean allowed(int {v}) {{ return {v} < {hi}; }} }}\n',f'{pkg}/{public}.java':f'package {pkg};\npublic class {public} {{ public static boolean {first}(int {v}) {{ return {low}.allowed({v}) && {high}.allowed({v}); }} }}\n',f'{pkg}/{other}.java':f'package {pkg};\npublic class {other} {{ public static boolean {second}(int {v}) {{ return {low}.allowed({v}) && {high}.allowed({v}); }} }}\n',f'{pkg}/Other.java':f'package {pkg};\npublic class Other {{ public static boolean unrelated(int points) {{ return points > 3; }} }}\n'}
def snapshot(id,rev,files):return {'repositoryId':id,'revision':rev,'files':[{'path':p,'source':v} for p,v in files.items()]}
def entry(owner,method,types):return {'language':'java','path':owner.replace('.','/')+'.java','type':owner,'symbol':method,'parameterTypes':types}
def reference(pkg,v,lo,hi,method):
 refpkg=pkg+'reference';files={f'{refpkg}/Reference.java':f'package {refpkg}; public class Reference {{public static boolean {method}(int {v}) {{if({v} < {lo}){{return false;}}else{{return {v} <= {hi};}}}} }}\n'};return files,snapshot('reference/'+pkg,'independent-original',files),entry(refpkg+'.Reference',method,['int'])
def objective(v,lo,hi,methods):
 return ' '.join(f'When {v} is {lo}, {m} must return true. When {v} is {hi}, {m} must return true. When {v} is less than {lo}, {m} must return false. When {v} is greater than {hi}, {m} must return false.' for m in methods)
def native_repair(snap,obj):
 q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snap,'probeObjective':obj,'grant':{'steps':16384,'memoryBytes':768<<20}}
 for i in range(750):
  d=invoke(q)
  if d['complete']:break
  q['checkpoint']=d['checkpoint']
  if i%100==0:print('Native new prior repair progress',i,d.get('progress'),flush=True)
 assert d['state']=='objective-derived-isolated-repair-proposed' and len(d['selectedEdits'])==2 and not d['ownerSuppliedEntryPoints'],d['state'];return d

def host(pkg,v,files,ref,r,names,cases):
 changes={y['path']:y['replacementSource'] for y in r['candidate']['sourceEdits']};assert len(changes)==2;actual={};pub,other,method,othermethod=names[2:]
 for mode in ('baseline','repaired'):
  root=OUT/pkg/mode;root.mkdir(parents=True,exist_ok=True)
  for p,s in {**files,**ref}.items():
   f=root/p;f.parent.mkdir(exist_ok=True);f.write_text(changes[p] if mode=='repaired' and p in changes else s)
  lines=[]
  for row in cases:
   x=str(row['input'][v]);lines.append(f'System.out.println({pub}.{method}({x})+":"+{other}.{othermethod}({x})+":"+Reference.{method}({x}));')
  (root/'Independent.java').write_text(f'import {pkg}.*; import {pkg}reference.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',root,*sorted((root/pkg).glob('*.java')),*sorted((root/(pkg+'reference')).glob('*.java')),root/'Independent.java'],check=True)
  actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines()
  for row,line in zip(cases,actual[mode],strict=True):
   first,second,expected=line.split(':');assert expected==str(row['expected']).lower() and first==second
   if mode=='repaired':assert first==expected
 assert any(a.split(':')[0]!=a.split(':')[2] for a in actual['baseline']);return actual
examples=[];host_proof=[]
for pkg,v,lo,hi,names in [('pkg','balance',0,10,['Lower','Upper','Order','Renewal','canBuy','canRenew']),('rating','score',5,20,['Minimum','Maximum','Export','Schedule','canExport','canSchedule'])]:
 files=source(pkg,v,lo,hi,names)
 if pkg=='pkg':
  snap=snapshot('fixture/independent-multifile-workflow','original-unfamiliar-public-api-defects',files);receipt=json.loads(OLD.read_text())
 else:
  snap=snapshot('fixture/independent-rating-workflow','unfamiliar-original',files);receipt=native_repair(snap,objective(v,lo,hi,names[-2:]));(OUT/'new-own-repair.json').write_text(json.dumps(receipt,indent=2))
 e=receipt['candidate']['originalPublicEntry'];assert e['symbol'] in names[-2:];method=e['symbol'];othermethod=names[-1] if method==names[-2] else names[-2];ref,ref_s,ref_e=reference(pkg,v,lo,hi,method)
 root='own-native-coordinated-repair:'+pkg;proof=invoke({'operation':'cognition.engineering.transfer.reference','targetSnapshot':snap,'targetEntry':e,'referenceSnapshot':ref_s,'referenceEntry':ref_e,'targetSourceRoot':root,'referenceSourceRoot':'independent-reference:'+pkg,'grant':GRANT});assert proof['state']=='native-generated-source-disjoint-reference-evidence',proof['state']
 cases=proof['selectionCases']+proof['evaluationCases'];actual=host(pkg,v,files,ref,receipt,names if method==names[-2] else names[:2]+[names[3],names[2],method,othermethod],cases);host_proof.append({'repository':pkg,'actualJvm':actual,'cases':len(cases)});examples.append({'sourceRoot':root,'snapshot':snap,'entry':e,'repairReceipt':receipt,'referenceEvidence':proof});print('Verified actual own prior repair receipt:',pkg,len(cases),'reference cases; both original public workflows real JVM match',flush=True)
result=invoke({'operation':'cognition.engineering.transfer.learn_causal_repository_repairs','examples':examples,'grant':GRANT});(OUT/'causal-own-rule.json').write_text(json.dumps(result,indent=2));assert result['state']=='candidate-causal-rule-bundle-acquired',result['state']
assert len(result['bundle']['body']['rules'])==2 and len(result['sourceRepairs'])==2;print('Control causally acquired two distinct reusable rules from own native multi-file repair receipts',flush=True)
# Novel public status interface leaves lower and upper defect classes
# separately observable in source-disjoint reference partitions.
pkg='inventory';files={pkg+'/Available.java':f'package {pkg}; public class Available {{public static boolean allowed(int quantity) {{return quantity > 4;}}}}\n',pkg+'/Capacity.java':f'package {pkg}; public class Capacity {{public static boolean allowed(int quantity) {{return quantity < 17;}}}}\n',pkg+'/Workflow.java':f'package {pkg}; public class Workflow {{public static String classify(boolean trace,int quantity) {{if(!Available.allowed(quantity)){{return "below";}}else{{if(!Capacity.allowed(quantity)){{return "above";}}else{{return "eligible";}}}}}}}}\n'};refpkg=pkg+'reference';ref={refpkg+'/Reference.java':f'package {refpkg}; public class Reference {{public static String classify(boolean trace,int quantity) {{if(quantity < 4){{return "below";}}else{{if(quantity > 17){{return "above";}}else{{return "eligible";}}}}}}}}\n'}
target=invoke({'operation':'cognition.engineering.transfer.repository','causalBundle':result['bundle'],'snapshot':snapshot('fixture/'+pkg,'original',files),'entry':entry(pkg+'.Workflow','classify',['boolean','int']),'targetSourceRoot':'new-original:'+pkg,'referenceSnapshot':snapshot('reference/'+pkg,'independent',ref),'referenceEntry':entry(refpkg+'.Reference','classify',['boolean','int']),'referenceSourceRoot':'independent-reference:'+pkg,'grant':GRANT});(OUT/'target.json').write_text(json.dumps(target,indent=2));assert target['state']=='learned-repository-transfer-source-proposed',target['state'];assert len(target['nativeTransfer']['selectedRuleDigests'])==2
changes={y['path']:y['replacementSource'] for y in target['candidate']['sourceEdits']};assert set(changes)=={pkg+'/Available.java',pkg+'/Capacity.java'}
evidence=target['referenceEvidence'];cases=evidence['selectionCases']+evidence['evaluationCases'];actual={}
for mode in ('baseline','repaired'):
 root=OUT/pkg/mode;root.mkdir(parents=True,exist_ok=True)
 for p,s in {**files,**ref}.items():
  f=root/p;f.parent.mkdir(exist_ok=True);f.write_text(changes[p] if mode=='repaired' and p in changes else s)
 lines=[]
 for row in cases:
  inp=row['input'];args=f'{str(inp["trace"]).lower()}, {inp["quantity"]}';lines.append(f'System.out.println(Workflow.classify({args})+":"+Reference.classify({args}));')
 (root/'Independent.java').write_text(f'import {pkg}.*; import {refpkg}.*; public class Independent {{public static void main(String[] args) {{\n'+'\n'.join(lines)+'\n}}\n');subprocess.run([JDK/'javac','-d',root,*sorted((root/pkg).glob('*.java')),*sorted((root/refpkg).glob('*.java')),root/'Independent.java'],check=True)
 actual[mode]=subprocess.check_output([JDK/'java','-cp',root,'Independent'],text=True).splitlines()
 for row,line in zip(cases,actual[mode],strict=True):
  observed,expected=line.split(':');assert expected==row['expected']
  if mode=='repaired':assert observed==expected
P.stdin.close();P.wait();(OUT/'assessment.json').write_text(json.dumps({'actualOwnRepairsHostValidation':host_proof,'actualCausalOwnRepairLearning':result,'actualTargetSourceTransfer':target,'actualTargetJvmComparison':actual,'activationAuthorized':False,'publicationAuthorized':False},indent=2));print('Native own multi-source repair causal acquisition transferred to novel status-facing source workflow, actual JVM',len(cases),'independent comparator observations',flush=True)
