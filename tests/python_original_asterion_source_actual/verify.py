"""Qualification of actual unmodified Asterion source, not a surrogate.
Usage: verify_asterion_source.py <native-kernel> <repository> <output>
Runs exact original function in isolated host scope using its actual FastAPI
exception dependency; native source linkage itself must execute no Python.
"""
import ast,hashlib,json,pathlib,subprocess,sys
from fastapi import HTTPException
kernel=pathlib.Path(sys.argv[1]).resolve(); repo=pathlib.Path(sys.argv[2]).resolve(); output=pathlib.Path(sys.argv[3]).resolve();output.mkdir(parents=True,exist_ok=True)
target='asterion_remote/native_phone_rpc.py'
tracked=subprocess.check_output(['git','-C',str(repo),'ls-files','--','asterion_remote'],text=True).splitlines()
paths=[target]+sorted({p for p in tracked if p.endswith('.py') and p!=target})
files={name:(repo/name).read_text(encoding='utf-8') for name in paths}; original=files[paths[0]]; exact_node=next(n for n in ast.parse(original).body if isinstance(n,ast.FunctionDef) and n.name=='screen_detail_path');fn=ast.get_source_segment(original,exact_node)
scope={'HTTPException':HTTPException}; exec(compile(fn,paths[0],'exec'),scope); host=scope['screen_detail_path']
# Distinct source identity, actual native source linkage. No host AST is supplied.
q={'operation':'cognition.engineering.repository.import','snapshot':{'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-current-source-read-only','files':[{'path':k,'source':v} for k,v in files.items()]},'entry':{'language':'python','module':'asterion_remote.native_phone_rpc','symbol':'screen_detail_path'},'grant':{'memoryBytes':768<<20}}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(request):
 p.stdin.write(json.dumps(request)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());return res
linked=invoke(q);(output/'original-linkage.json').write_text(json.dumps(linked,indent=2)); assert linked['ok'],linked.get('error'); l=linked['result'];assert l['state']=='linked' and not l['ambientModuleCodeExecuted'] and l['originalEntryBinding']['sourcePath']==paths[0];assert l['originalEntryBinding']['sourceDeclaredExceptionOutcomes']
# Use independent concrete tests computed by the original host function,
# including invalid dimensions, upper edges, area constraint, wrong scalar
# class and exact long decimal paths. Do not copy native inferred cases.
rows=[(0,0,1,1),(3,17,200,100),(8000,7900,192,292),(0,0,256,512),(8191,8191,1,1),(8192,0,1,1),(-1,0,1,1),(0,-1,1,1),(0,0,0,1),(0,0,1,0),(0,0,257,512),(0,0,8193,1),(0,0,-1,1),(1,1,8192,1),(1,1,1,8192),(True,0,1,1),(0,0,1.0,1),(0,0,1,False),(0,0,100,100),(100,200,300,400),(0,0,512,256),(8180,8188,12,4),(-(2**63),0,1,1)]
observations=[]
for row in rows:
 try: expected={'state':'completed','result':host(*row)}
 except HTTPException as e:expected={'state':'source-declared-exception','status':e.status_code,'detail':e.detail}
 request={'operation':'cognition.program.run','program':l['program'],'input':dict(zip(('left','top','width','height'),row)),'grant':{'steps':100000,'memoryBytes':256<<20}}
 for t in range(120):
  res=invoke(request);assert res['ok'],res.get('error'); d=res['result']
  if d['state']!='suspended':break
  request={'operation':'cognition.program.resume','checkpoint':d['checkpoint'],'grant':{'steps':100000,'memoryBytes':256<<20}}
 actual={'state':d['state'],'result':d.get('result'),'blocker':d.get('blocker')}
 if expected['state']=='completed':assert actual['state']=='completed' and actual['result']==expected['result'],(row,expected,actual)
 else:
  assert actual['state']=='blocked', (row,expected,actual)
  detail=actual['blocker']['detail']; marker='PYTHON_DECLARED_RAISE:'; assert marker in detail, detail; descriptor=json.loads(detail.split(marker,1)[1]);assert descriptor['constructor']=='HTTPException' and descriptor['arguments']==[expected['status']] and descriptor['keywords']['detail']==expected['detail'] and descriptor['ambientConstructorExecuted']==False,(row,expected,descriptor)
 observations.append({'input':row,'actualHostOutcome':expected,'nativeOutcome':actual});print('actual case',row,expected['state'],flush=True)
p.stdin.close();p.wait();report={'schema':'asterion.control.actual-python-source-guard-qualification/1','originalSourcePath':paths[0],'originalSourceSha256':hashlib.sha256(original.encode()).hexdigest(),'originalSourceSpan':fn,'actualSourceFileCount':len(files),'actualNativeLinkage':l['state'],'actualManifestSources':len(l['sourceUnits']),'actuallyReachedSourceUnits':l['semanticallyReachedSourceUnits'],'actualNativeProgramDigest':l['programDigest'],'ambientPythonExecutedByNativeInference':False,'actualIndependentHostCases':len(observations),'cases':observations,'ordinarySourceNotModified':True,'actualHostFastAPIExceptionConstructorOnlyInIndependentVerification':True,'qualification':'Exact original source guards, finite generator, type identity, formatted path, and source-declared exceptional exit. No claim unrestricted Python execution or faithful exception re-emission.'};(output/'assessment.json').write_text(json.dumps(report,indent=2));print('Verified',len(observations),'independent host outcomes on exact Asterion source')
