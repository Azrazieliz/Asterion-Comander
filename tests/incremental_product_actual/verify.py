"""One persistent native product with actual automatically derived incremental stage execution, revision cache reuse and independent fused source verification.
Usage: verify.py KERNEL OUTDIR ANDROID_TOOLS JSON_JAR
No deployment, device installation, or hidden pre-existing candidate.
"""
import copy, hashlib, importlib.util, json, sqlite3, subprocess, sys, zipfile, urllib.request
from pathlib import Path
kernel,out,tools,jar=map(lambda p:Path(p).resolve(),sys.argv[1:5])
out.mkdir(parents=True,exist_ok=True)
objective=('Build an integrated persistent networked Android application.\n'
 'I need a relational reporting system. Workers have kind string, seats integer. Workers key is kind. Allocations have allocation_id string, resource string, demand integer, finish integer. Allocations key is allocation_id. Allocations resource references Workers kind. Report Allocations. Group by Workers kind. Sum Allocations demand as assigned. Maximum Allocations finish as latest. Count Allocations as entries.\n'
 'Also build a constrained scheduler. Activities use name for identity, effort for duration, needs for prerequisites, available for release, weight for priority, category for resource, units for demand. Workers use kind for identity, seats for capacity. Schedule prerequisites before dependents. Honor release times. Respect resource capacities. Prefer higher priority.')
grant={'memoryBytes':768<<20,'transitions':16,'work':100000,'steps':100000}
# Direct original natural objective through integrated native route; earlier
# product qualification separately exercised ordinary Chat end to end.
q={'operation':'cognition.engineering.project.integrated-product','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'grant':grant}
raw=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
res=json.loads(raw.stdout.splitlines()[0]);assert res['ok'],res.get('error');candidate=res['result'];assert candidate['state']=='native-integrated-product-source-proposed',json.dumps(candidate)[:2500]
arch=candidate['architecture'];assert arch['topologicalOrder']==['constrained_scheduler','relational_reporting'];assert arch['externalInputs']['activities']==['constrained_scheduler.activities'] and set(arch['externalInputs']['workers'])=={'constrained_scheduler.workers','relational_reporting.workers'}
assert len(arch['inferredEdges'])==1 and arch['inferredEdges'][0]['from']=='constrained_scheduler' and arch['inferredEdges'][0]['to']=='relational_reporting'
assert arch['inferredEdges'][0]['output']=='schedule' and arch['inferredEdges'][0]['input']=='allocations'
projection=arch['inferredEdges'][0]['projectionPlan']['item']['fields'];assert projection['allocation_id']['sourceField']=='id' and projection['finish']['sourceField']=='end';assert arch['inferredEdges'][0]['semanticAliasFields']==2
assert 'start' in arch['inferredEdges'][0]['originalSourceShape']['item']['fields'] and 'start' not in arch['inferredEdges'][0]['destinationShape']['item']['fields']
assert all(r['matched'] for r in candidate['prospectiveEvaluation']) and not candidate['externalEffectsAuthorized']
assert all(c['boundaryInferred'] and c['sourceSpan'] for c in candidate['contract']['components']);assert candidate['durableTypedWorkspaceGenerated']
views=candidate['networkApplication']['interfacePlan']['outputVisualizations']['views'];by_path={v['path']:v for v in views};assert by_path['/constrained_scheduler/schedule']['kind']=='interval-timeline' and by_path['/relational_reporting/groups']['kind']=='grouped-metric-table'
assert by_path['/constrained_scheduler/schedule']['startField']=='start' and by_path['/constrained_scheduler/schedule']['endField']=='end'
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
# Independently stated objective interpretation: simple integer-slot resource
# scheduling followed by actual SQL aggregation, not generated IR or source.
activities=[{'name':name,'effort':duration,'needs':deps,'available':release,'weight':priority,'category':res,'units':demand}for name,duration,deps,release,priority,res,demand in[
 ('scan',6,[],1,12,'CPU',2),('extract',8,['scan'],0,15,'CPU',2),('index',4,['scan'],2,8,'GPU',1),('merge',5,['extract','index'],0,20,'CPU',3),('preview',7,[],0,10,'GPU',2),('archive',3,['merge'],0,5,'GPU',2),('validate',3,[],5,7,'CPU',2)]]
base={'activities':activities,'workers':[{'kind':'CPU','seats':4},{'kind':'GPU','seats':3}]}
variants=[base,copy.deepcopy(base),copy.deepcopy(base),copy.deepcopy(base)]
variants[1]['activities'].reverse();variants[2]['activities'][0]['needs']=['archive'];variants[3]['activities'][3]['units']=99
def expected(data):
    jobs=data['activities'];workers={r['kind']:r['seats'] for r in data['workers']};ids=[j['name']for j in jobs]
    if len(set(ids))!=len(ids)or any(j['units']>workers.get(j['category'],0)or any(n not in ids for n in j['needs'])for j in jobs):dispatch={'state':'invalid','schedule':[],'unscheduled':ids}
    else:
        timeline={k:{}for k in workers};ends={};placed=[]
        while True:
            eligible=[j for j in jobs if j['name']not in ends and all(n in ends for n in j['needs'])]
            if not eligible:break
            j=max(eligible,key=lambda j:j['weight']);res=j['category'];s=max([j['available']]+[ends[n]for n in j['needs']]);unit=j['units'];duration=j['effort']
            while any(timeline[res].get(t,0)+unit>workers[res]for t in range(s,s+duration)):s+=1
            for t in range(s,s+duration):timeline[res][t]=timeline[res].get(t,0)+unit
            ends[j['name']]=s+duration;placed.append({'id':j['name'],'resource':res,'demand':unit,'start':s,'end':s+duration})
        waiting=[n for n in ids if n not in ends];dispatch={'state':'cycle'if waiting else'scheduled','schedule':placed,'unscheduled':waiting}
    with sqlite3.connect(':memory:')as db:
        db.executescript('CREATE TABLE workers(kind TEXT PRIMARY KEY,seats INTEGER);CREATE TABLE schedule(id TEXT,resource TEXT,demand INTEGER,end INTEGER);')
        db.executemany('INSERT INTO workers VALUES(?,?)',workers.items());db.executemany('INSERT INTO schedule VALUES(?,?,?,?)',[(r['id'],r['resource'],r['demand'],r['end'])for r in dispatch['schedule']])
        groups=[{'key':{'workers_kind':kind},'metrics':{'assigned':assigned,'latest':latest,'entries':entries}}for kind,assigned,latest,entries in db.execute('SELECT w.kind,sum(s.demand),max(s.end),count(*) FROM schedule s JOIN workers w ON s.resource=w.kind GROUP BY w.kind ORDER BY min(s.rowid)')]
        analytics={'groups':groups,'errors':[],'matchedRows':len(dispatch['schedule']),'filteredRows':0}
    return {'constrained_scheduler':dispatch,'relational_reporting':analytics}
contract=candidate['networkApplication']['workspaceContract'];assert contract['collections']['activities']['identityField']=='name' and contract['collections']['workers']['identityField']=='kind';assert contract['emptyOriginalInput']=={'problem':{'activities':[],'workers':[]}}
incremental=candidate['incrementalPlan'];assert incremental['planDigest']==contract['incrementalPlanDigest'];assert [s['name']for s in incremental['stages']]==['constrained_scheduler','relational_reporting']
assert all((app/'server/components'/f"{s['name']}.py").is_file()for s in incremental['stages'])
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
    first=load(url);assert first['revision']==0 and first['input']==contract['emptyOriginalInput'] and first['result']==expected(first['input']['problem'])
    # Two independent clients initially observe the same base revision.
    stale=load(url);assert stale==first
    req1=request(url,first['input'],base,0,'workspace-first-0001');assert len(req1['edits'])==len(base['activities'])+len(base['workers'])
    rev1=success(commit(url,req1));assert rev1['revision']==1 and rev1['input']=={'problem':base}and rev1['result']==expected(base);receipts.append(rev1);assert execution(rev1)=={'constrained_scheduler':True,'relational_reporting':True};verify_fused(url,1)
    assert success(commit(url,req1))==rev1
    conflicting=copy.deepcopy(req1);conflicting['edits'][0]['record']['units']=987
    assert commit(url,conflicting)['status']==409
    stale_req=request(url,stale['input'],copy.deepcopy(base),0,'workspace-stale-0001');assert commit(url,stale_req)['status']==409
    assert load(url)['revision']==1
    # Change resource capacity, remove an independent activity, add a new
    # dependent activity, edit a duration and explicitly reorder records.
    draft=copy.deepcopy(base);draft['workers'][0]['seats']=5
    draft['activities']=[j for j in draft['activities']if j['name']!='validate']
    draft['activities'][0]['effort']=8;draft['activities'].append({'name':'finalize','effort':2,'needs':['archive'],'available':0,'weight':3,'category':'CPU','units':2});draft['activities'].reverse()
    req2=request(url,rev1['input'],draft,1,'workspace-second-002');ops={e['operation']for e in req2['edits']};assert {'put','remove','order'}.issubset(ops)
    rev2=success(commit(url,req2));assert rev2['revision']==2 and rev2['input']=={'problem':draft}and rev2['result']==expected(draft);receipts.append(rev2)
    duplicate=copy.deepcopy(draft);duplicate['activities'].append(copy.deepcopy(duplicate['activities'][0]))
    bad=interact(url,{'operation':'diff','baseline':rev2['input'],'draft':{'problem':duplicate},'revision':2,'requestId':'workspace-bad-0001'})[0];assert not bad['ok']
    invalid={'requestId':'workspace-invalid-001','expectedRevision':2,'edits':[{'operation':'put','collection':'activities','identity':'bad','record':{'name':'bad'}}]};assert commit(url,invalid)['status']==422
    assert load(url)['revision']==2
finally:server.terminate();server.wait(timeout=10)
server,url=start()
try:
    restored=load(url);assert restored['revision']==2 and restored['input']==rev2['input'] and restored['result']==rev2['result'];assert success(commit(url,req1))==rev1
    # Change a source input while preserving actual scheduled output: a
    # different priority for the terminal dependent activity leaves the
    # original projected report input unchanged. The persistent dependency
    # cache must re-run dispatch but reuse independently owned analytics.
    reuse_draft=copy.deepcopy(draft);next(j for j in reuse_draft['activities']if j['name']=='finalize')['weight']=2
    assert expected(reuse_draft)==expected(draft)
    reuse_req=request(url,restored['input'],reuse_draft,2,'workspace-reuse-003')
    rev3=success(commit(url,reuse_req));assert rev3['revision']==3 and rev3['result']==expected(reuse_draft)
    assert execution(rev3)=={'constrained_scheduler':True,'relational_reporting':False};receipts.append(rev3);verify_fused(url,3)
finally:server.terminate();server.wait(timeout=10)
# Simulate accidental corruption of a cached result while preserving the
# durable user's actual state. The cache's own output hash must invalidate it.
with sqlite3.connect(db)as connection:
    raw=connection.execute('SELECT cache FROM product_workspace WHERE singleton=1').fetchone()[0];cache=json.loads(raw);cache['relational_reporting']['result']={'corrupt':True};connection.execute('UPDATE product_workspace SET cache=? WHERE singleton=1',(json.dumps(cache),))
server,url=start()
try:
    restored=load(url);assert restored['revision']==3 and restored['result']==rev3['result']
    repaired_draft=copy.deepcopy(reuse_draft);next(j for j in repaired_draft['activities']if j['name']=='finalize')['weight']=1
    repair_req=request(url,restored['input'],repaired_draft,3,'workspace-corruption-004')
    rev4=success(commit(url,repair_req));assert rev4['result']==expected(repaired_draft)and rev4['revision']==4
    assert execution(rev4)=={'constrained_scheduler':True,'relational_reporting':True};receipts.append(rev4);verify_fused(url,4)
    from concurrent.futures import ThreadPoolExecutor
    drafts=[copy.deepcopy(repaired_draft),copy.deepcopy(repaired_draft)];drafts[0]['workers'][0]['seats']=6;drafts[1]['workers'][0]['seats']=7
    requests=[request(url,rev4['input'],d,4,'workspace-race-'+str(i))for i,d in enumerate(drafts)]
    with ThreadPoolExecutor(max_workers=2)as pool:responses=list(pool.map(lambda q:commit(url,q),requests))
    assert sum(r['ok']for r in responses)==1 and sum(r.get('status')==409 for r in responses)==1
    winner=next(i for i,r in enumerate(responses)if r['ok']);rev5=success(responses[winner]);assert rev5['revision']==5 and rev5['result']==expected(drafts[winner]);receipts.append(rev5)
    current=load(url);assert current['input']==rev5['input'] and current['result']==rev5['result'];verify_fused(url,5)
finally:server.terminate();server.wait(timeout=10)
report={'actualSourceDerivedIncrementalStageImplementations':True,'actualChangedStageRecomputedUnchangedDownstreamReused':True,'actualStageCacheRetainedAcrossRestart':True,'actualCorruptedCacheOutputHashDetectedAndRecomputed':True,'actualIndependentFusedVerificationEndpoint':True,'nativeIncrementalPlan':incremental,'originalObjective':objective,'actualNativeIntegratedProductConstructed':True,'nativeInferredArchitecture':arch,'nativeDerivedWorkspaceContract':contract,'actualIndependentRevisionReceipts':receipts,'actualSourceSemanticUnequalInterfaceProjection':True,'actualEmptyInitialWorkspaceNoSyntheticData':True,'actualNativeJavaClientTypedDiffPutRemoveOrder':True,'actualAtomicRevisionConflictRejected':True,'actualIdempotentExactRetryAcrossRestart':True,'actualDuplicateIdentityAndMalformedRecordRejected':True,'actualConcurrentSameRevisionOneWinner':True,'actualComposedSourceRecomputedOnEachCommit':True,'actualAndroidJavaDexAndResourcesCompiled':True,'actualUnsignedApk':True,'apkBytes':apk.stat().st_size,'apkSha256':hashlib.sha256(apk.read_bytes()).hexdigest(),'androidDeviceExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
