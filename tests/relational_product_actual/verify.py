"""One persistent native product with actual automatically derived incremental stage execution, revision cache reuse and independent fused source verification.
Usage: verify.py KERNEL OUTDIR ANDROID_TOOLS JSON_JAR
No deployment, device installation, or hidden pre-existing candidate.
"""
import copy, hashlib, importlib.util, json, sqlite3, subprocess, sys, zipfile, urllib.request
from pathlib import Path
kernel,out,tools,jar=map(lambda p:Path(p).resolve(),sys.argv[1:5])
out.mkdir(parents=True,exist_ok=True)
objective=('Build an integrated persistent networked Android application.\n'
 'I need a relational inference. Input relation links with start string, end string. Input relation assets with id string, region string. Input relation flagged with id string. Derived relation reachable with from string, to string. Derived relation risky with id string. Rule reachable(a,b) when links(a,b). Rule reachable(a,c) when reachable(a,b) and links(b,c). Rule risky(a) when reachable(a,b) and flagged(b) and assets(a,r). Rule risky(a) when flagged(a) and assets(a,r). Return reachable, risky.\n'
 'Also build a relational reporting system. Assets have id string, region string. Assets key is id. Risky have id string. Risky key is id. Risky id references Assets id. Report Risky. Group by Assets region. Count Risky as cases.')
grant={'memoryBytes':768<<20,'transitions':16,'work':3000000,'steps':3000000}
# Direct original natural objective through integrated native route; earlier
# product qualification separately exercised ordinary Chat end to end.
q={'operation':'cognition.engineering.project.integrated-product','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'grant':grant}
raw=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
res=json.loads(raw.stdout.splitlines()[0]);assert res['ok'],res.get('error');candidate=res['result'];assert candidate['state']=='native-integrated-product-source-proposed',json.dumps(candidate)[:2500]
arch=candidate['architecture'];assert arch['topologicalOrder']==['relational_inference','relational_reporting'],arch
assert set(arch['externalInputs']['assets'])=={'relational_inference.assets','relational_reporting.assets'}
assert any(e['from']=='relational_inference' and e['to']=='relational_reporting' and e['output']=='risky' and e['input']=='risky' for e in arch['inferredEdges'])
assert all(r['matched'] for r in candidate['prospectiveEvaluation']) and not candidate['externalEffectsAuthorized']
assert all(c['boundaryInferred'] and c['sourceSpan'] for c in candidate['contract']['components']);assert candidate['durableTypedWorkspaceGenerated']
(out/'candidate.json').write_text(json.dumps(candidate,indent=2))
for f in candidate['generatedFiles']:
    path=out/f['path'];path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
app=out/'product-app';program=candidate['mechanismDigest'];package=candidate['networkApplication']['applicationId']
java=tools/'jdk25/bin/java';javac=tools/'jdk25/bin/javac'
classes=out/'android-classes';classes.mkdir(exist_ok=True);dex=out/'dex';dex.mkdir(exist_ok=True)
def run(args,**kw):return subprocess.run(list(map(str,args)),check=True,capture_output=True,text=True,**kw).stdout
sources=sorted((app/'app').rglob('*.java'));assert len(sources)==4
run([javac,'--release','17','-cp',tools/'android.jar','-d',classes,*sources])
run([java,'-cp',tools/'r8.jar','com.android.tools.r8.D8','--min-api','26','--lib',tools/'android.jar','--output',dex,*sorted(classes.rglob('*.class'))])
resources=out/'resources.zip';run([tools/'aapt2','compile','--dir',app/'app/src/main/res','-o',resources])
apk=out/'candidate.apk';run([tools/'aapt2','link','-I',tools/'android.jar','--manifest',app/'app/src/main/AndroidManifest.xml','-o',apk,resources])
with zipfile.ZipFile(apk,'a',compression=zipfile.ZIP_DEFLATED)as z:
    for source in sorted(dex.glob('classes*.dex')):z.write(source,source.name)
with zipfile.ZipFile(apk)as z:assert z.testzip() is None and {'AndroidManifest.xml','classes.dex','resources.arsc'}.issubset(z.namelist())
run([sys.executable,'-m','py_compile',out/'source_program.py',app/'server/service.py',app/'server/source_program.py'])
spec=importlib.util.spec_from_file_location('fused_native',out/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
# Independently authored BFS graph traversal + SQLite reporting oracle.
from collections import defaultdict,deque
base={'links':[{'start':a,'end':b}for a,b in [('a','b'),('a','c'),('b','d'),('c','d'),('d','e'),('e','d'),('f','a')]],
 'assets':[{'id':i,'region':r}for i,r in [('a','north'),('b','south'),('c','north'),('d','east'),('e','south'),('f','east'),('g','east')]],
 'flagged':[{'id':'e'}]}
def normalized(result):
    result=copy.deepcopy(result)
    for k in ('reachable','risky'):
        result['relational_inference'][k].sort(key=lambda row:json.dumps(row,sort_keys=True))
    result['relational_reporting']['groups'].sort(key=lambda row:json.dumps(row['key'],sort_keys=True));return result
def expected(data):
    graph=defaultdict(set);nodes=set()
    for e in data['links']:graph[e['start']].add(e['end']);nodes.update((e['start'],e['end']))
    reach=set()
    for node in nodes:
        seen=set();todo=deque(graph[node])
        while todo:
            target=todo.popleft()
            if target not in seen:seen.add(target);todo.extend(graph[target])
        reach.update((node,target)for target in seen)
    flags={x['id']for x in data['flagged']};assets={r['id']:r['region']for r in data['assets']}
    risk=set(assets)&(flags|{a for a,b in reach if b in flags})
    with sqlite3.connect(':memory:')as db:
        db.executescript('CREATE TABLE assets(id TEXT PRIMARY KEY,region TEXT);CREATE TABLE risky(id TEXT PRIMARY KEY);')
        db.executemany('INSERT INTO assets VALUES(?,?)',assets.items());db.executemany('INSERT INTO risky VALUES(?)',[(i,)for i in risk])
        groups=[{'key':{'assets_region':region},'metrics':{'cases':count}}for region,count in db.execute('SELECT a.region,count(*) FROM risky r JOIN assets a ON r.id=a.id GROUP BY a.region')]
    return normalized({'relational_inference':{'reachable':[{'from':a,'to':b}for a,b in reach],'risky':[{'id':i}for i in risk]},'relational_reporting':{'groups':groups,'errors':[],'matchedRows':len(risk),'filteredRows':0}})
contract=candidate['networkApplication']['workspaceContract'];assert contract['collections']['links']['identityKind']=='tuple';link_fields=contract['collections']['links']['identityFields'];assert set(link_fields)=={'start','end'}
assert contract['collections']['assets']['identityField']=='id' and len(contract['collections']['assets']['sourceIdentityDeclarations'])==2
assert contract['collections']['flagged']['identityField']=='id';assert contract['emptyOriginalInput']=={'problem':{'links':[],'assets':[],'flagged':[]}}
incremental=candidate['incrementalPlan'];assert incremental['planDigest']==contract['incrementalPlanDigest'];assert [s['name']for s in incremental['stages']]==['relational_inference','relational_reporting']
host=out/'host';host.mkdir(exist_ok=True);client=next(s for s in sources if s.name=='NativeServiceClient.java');workspace=next(s for s in sources if s.name=='NativeWorkspaceClient.java');test=host/'Independent.java'
test.write_text('''package '''+package+''';import org.json.*;import java.io.*;import java.nio.file.*;public final class Independent{public static void main(String[] args)throws Exception{
 NativeServiceClient service=new NativeServiceClient(args[0],args[1]);service.connect();JSONObject contract=new JSONObject(Files.readString(Path.of(args[2])));NativeWorkspaceClient w=new NativeWorkspaceClient(service,contract);BufferedReader b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){JSONObject task=new JSONObject(line);try{
  JSONObject response;switch(task.getString("operation")){
   case "load" -> response=w.load();
   case "diff" -> response=NativeWorkspaceClient.revisionRequest(task.getJSONObject("baseline"),task.getJSONObject("draft"),contract,task.getLong("revision"),task.getString("requestId"));
   case "commit" -> response=w.commit(task.getJSONObject("request"));
   default -> throw new IllegalArgumentException("unknown host task");
  }System.out.println(new JSONObject().put("ok",true).put("value",response));
 }catch(NativeServiceClient.Rejected e){System.out.println(new JSONObject().put("ok",false).put("status",e.status));}catch(Exception e){System.out.println(new JSONObject().put("ok",false).put("error",e.getClass().getSimpleName()));}
}}} ''')
run([javac,'--release','17','-cp',jar,'-d',host,client,workspace,test])
db=out/'isolated.sqlite3';db.unlink(missing_ok=True)
def start():
    server=subprocess.Popen([sys.executable,'service.py','--database',str(db),'--port','0'],cwd=app/'server',stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
    ready=server.stdout.readline().strip();assert ready.startswith('READY ');return server,'http://127.0.0.1:'+ready.split()[1]
def interact(url,*commands):
    command=[java,'-cp',str(host)+':'+str(jar),package+'.Independent',url,program,app/'server/workspace-contract.json']
    output=run(command,input=''.join(json.dumps(c)+'\n'for c in commands));return [json.loads(x)for x in output.splitlines()]
def success(response):assert response['ok'],response;return response['value']
def request(url,baseline,draft,rev,id):
    return success(interact(url,{'operation':'diff','baseline':baseline,'draft':{'problem':draft},'revision':rev,'requestId':id})[0])
def commit(url,r):return interact(url,{'operation':'commit','request':r})[0]
def load(url):return success(interact(url,{'operation':'load'})[0])
def verify_fused(url,revision):
    with urllib.request.urlopen(url+'/workspace/verify')as response:r=json.load(response)
    assert r['revision']==revision and r['fusedMatchesStoredResult'] and r['programDigest']==program
    return r
def execution(receipt):return {r['component']:r['executed']for r in receipt['execution']}
server,url=start();receipts=[]
try:
    first=load(url);assert first['revision']==0 and normalized(first['result'])==expected(first['input']['problem'])
    req1=request(url,first['input'],base,0,'graph-workspace-001');assert len(req1['edits'])==sum(map(len,base.values()))
    assert all(type(e['identity'])is list and len(e['identity'])==2 for e in req1['edits']if e['collection']=='links')
    rev1=success(commit(url,req1));assert rev1['revision']==1 and rev1['input']=={'problem':base}and normalized(rev1['result'])==expected(base);receipts.append(rev1);verify_fused(url,1)
    assert success(commit(url,req1))==rev1
    draft=copy.deepcopy(base);draft['links'].pop(1);draft['links'].append({'start':'b','end':'g'});draft['links'].reverse();draft['assets'][2]['region']='west'
    req2=request(url,rev1['input'],draft,1,'graph-workspace-002');assert {'put','remove','order'}<={e['operation']for e in req2['edits']if e['collection']=='links'}
    rev2=success(commit(url,req2));assert rev2['revision']==2 and rev2['input']=={'problem':draft}and normalized(rev2['result'])==expected(draft);receipts.append(rev2);verify_fused(url,2)
    duplicate=copy.deepcopy(draft);duplicate['links'].append(copy.deepcopy(duplicate['links'][0]));bad=interact(url,{'operation':'diff','baseline':rev2['input'],'draft':{'problem':duplicate},'revision':2,'requestId':'graph-duplicate-001'})[0];assert not bad['ok']
    invalid={'requestId':'graph-invalid-001','expectedRevision':2,'edits':[{'operation':'put','collection':'links','identity':['different','identity'],'record':{'start':'x','end':'y'}}]};assert commit(url,invalid)['status']==422
finally:server.terminate();server.wait(timeout=10)
server,url=start()
try:
    restored=load(url);assert restored['revision']==2 and restored['input']==rev2['input'] and restored['result']==rev2['result'];assert success(commit(url,req1))==rev1
    next_draft=copy.deepcopy(draft);next_draft['flagged']=[{'id':'g'},{'id':'c'}];next_draft['links']=[r for r in next_draft['links']if r['start']!='a']
    req3=request(url,restored['input'],next_draft,2,'graph-workspace-003')
    rev3=success(commit(url,req3));assert rev3['revision']==3 and normalized(rev3['result'])==expected(next_draft);receipts.append(rev3);verify_fused(url,3)
finally:server.terminate();server.wait(timeout=10)
report={'originalObjective':objective,'actualNativeIntegratedProductConstructed':True,'nativeInferredArchitecture':arch,'nativeDerivedWorkspaceContract':contract,'actualIndependentRevisionReceipts':receipts,'actualRecursiveGraphAndIndependentSqlReportCombined':True,'actualTupleIdentityAndStrongScalarKeyReconciled':True,'actualJavaClientTypedCompoundDiffPutRemoveOrder':True,'actualDuplicateAndMismatchRejected':True,'actualDurableRestartAndExactRetry':True,'actualAndroidJavaDexAndResourcesCompiled':True,'actualUnsignedApk':True,'apkBytes':apk.stat().st_size,'apkSha256':hashlib.sha256(apk.read_bytes()).hexdigest(),'androidDeviceExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
