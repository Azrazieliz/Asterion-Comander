"""One unlabeled natural product description, discovered feature boundaries, independent architecture and visual output plans.
Usage: verify.py KERNEL OUTDIR ANDROID_TOOLS JSON_JAR
No deployment, device installation, or hidden pre-existing candidate.
"""
import copy, hashlib, importlib.util, json, sqlite3, subprocess, sys, zipfile
from pathlib import Path
kernel,out,tools,jar=map(lambda p:Path(p).resolve(),sys.argv[1:5])
out.mkdir(parents=True,exist_ok=True)
objective=('Build an integrated networked Android application.\n'
 'I need a relational reporting system. Workers have kind string, seats integer. Workers key is kind. Schedule have id string, resource string, demand integer, end integer. Schedule key is id. Schedule resource references Workers kind. Report Schedule. Group by Workers kind. Sum Schedule demand as assigned. Maximum Schedule end as latest. Count Schedule as entries.\n'
 'Also build a constrained scheduler. Activities use name for identity, effort for duration, needs for prerequisites, available for release, weight for priority, category for resource, units for demand. Workers use kind for identity, seats for capacity. Schedule prerequisites before dependents. Honor release times. Respect resource capacities. Prefer higher priority.')
grant={'memoryBytes':768<<20,'transitions':16,'work':100000,'steps':100000}
# Actual ordinary Chat path receives one product objective, with feature requirements but
# no supplied source program, target architecture, wiring, or evaluation cases.
q={'operation':'cognition.interact','text':objective,'sourceId':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant}
proc=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
try:
    for i in range(160):
        proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res.get('error');d=res['result']
        if i%10==0:print('native interaction',i,d['state'],d.get('phase'),flush=True)
        if d['state'] not in ('suspended','in_progress'):break
        q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
finally:proc.stdin.close();proc.wait()
(out/'chat-result.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2))
candidate=d['answers']['candidate'];assert candidate['state']=='native-integrated-product-source-proposed',json.dumps(candidate)[:2500]
arch=candidate['architecture'];assert arch['topologicalOrder']==['constrained_scheduler','relational_reporting'];assert arch['externalInputs']['activities']==['constrained_scheduler.activities'] and set(arch['externalInputs']['workers'])=={'constrained_scheduler.workers','relational_reporting.workers'}
assert len(arch['inferredEdges'])==1 and arch['inferredEdges'][0]['from']=='constrained_scheduler' and arch['inferredEdges'][0]['to']=='relational_reporting'
assert arch['inferredEdges'][0]['output']=='schedule' and arch['inferredEdges'][0]['input']=='schedule'
assert 'start' in arch['inferredEdges'][0]['originalSourceShape']['item']['fields'] and 'start' not in arch['inferredEdges'][0]['destinationShape']['item']['fields']
assert all(r['matched'] for r in candidate['prospectiveEvaluation']) and not candidate['externalEffectsAuthorized']
assert all(c['boundaryInferred'] and c['sourceSpan'] for c in candidate['contract']['components'])
views=candidate['networkApplication']['interfacePlan']['outputVisualizations']['views'];by_path={v['path']:v for v in views};assert by_path['/constrained_scheduler/schedule']['kind']=='interval-timeline' and by_path['/relational_reporting/groups']['kind']=='grouped-metric-table'
assert by_path['/constrained_scheduler/schedule']['startField']=='start' and by_path['/constrained_scheduler/schedule']['endField']=='end'
(out/'candidate.json').write_text(json.dumps(candidate,indent=2))
for f in candidate['generatedFiles']:
    path=out/f['path'];path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
app=out/'product-app';program=candidate['mechanismDigest'];package=candidate['networkApplication']['applicationId']
java=tools/'jdk25/bin/java';javac=tools/'jdk25/bin/javac'
classes=out/'android-classes';classes.mkdir(exist_ok=True);dex=out/'dex';dex.mkdir(exist_ok=True)
def run(args,**kw):return subprocess.run(list(map(str,args)),check=True,capture_output=True,text=True,**kw).stdout
sources=sorted((app/'app').rglob('*.java'));assert len(sources)==3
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
host=out/'host';host.mkdir(exist_ok=True);client=next(s for s in sources if s.name=='NativeServiceClient.java');test=host/'Independent.java'
test.write_text('''package '''+package+''';import org.json.*;import java.io.*;public final class Independent{public static void main(String[] args)throws Exception{NativeServiceClient c=new NativeServiceClient(args[0],args[1]);c.connect();BufferedReader b=new BufferedReader(new InputStreamReader(System.in));int i=0;for(String line;(line=b.readLine())!=null;){String id="product-job-"+(++i);JSONObject r=c.submit(id,new JSONObject(line));for(int n=0;n<200&&java.util.Set.of("queued","running").contains(r.optString("state"));n++){Thread.sleep(30);r=c.status(id);}if(!r.optString("state").equals("completed"))throw new AssertionError(r);System.out.println(r);}}}''')
run([javac,'--release','17','-cp',jar,'-d',host,client,test])
(out/'isolated.sqlite3').unlink(missing_ok=True)
server=subprocess.Popen([sys.executable,'service.py','--database',str(out/'isolated.sqlite3'),'--port','0'],cwd=app/'server',stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
ready=server.stdout.readline().strip();assert ready.startswith('READY ');url='http://127.0.0.1:'+ready.split()[1]
try:raw=run([java,'-cp',str(host)+':'+str(jar),package+'.Independent',url,program],input=''.join(json.dumps({'problem':x})+'\n'for x in variants));receipts=list(map(json.loads,raw.splitlines()))
finally:server.terminate();server.wait(timeout=10)
assert len(receipts)==len(variants);cases=[]
for data,receipt in zip(variants,receipts,strict=True):
    want=expected(data);assert module.solve(data)==want and receipt['result']==want,(want,receipt)
    cases.append({'originalExternalInput':data,'independentTimeSlotAndSQLExpected':want,'actualJavaClientSourceServiceReceipt':receipt})
negative=objective+' Unknown final requirement with no admitted implementation.'
negq={'operation':'cognition.engineering.project.integrated-product','objective':negative,'sourceRoot':'utterance:'+hashlib.sha256(negative.encode()).hexdigest(),'grant':grant}
negresult=json.loads(run([kernel,'--host-continuation'],input=json.dumps(negq)+'\n').splitlines()[0]);assert negresult['ok'] and negresult['result']['complete']==False,negresult
report={'unlabeledFeaturePartitionInferred':True,'unresolvedOriginalFeatureClauseNotDiscarded':True,'actualSourceVisualizationPlans':views,'androidVisualRendererSourceCompiled':True,'androidVisualRenderingObserved':False,'originalObjective':objective,'ordinaryChatConstructedNativeIntegratedProduct':True,'noPriorProjectSupplied':True,'nativeInferredArchitecture':arch,'actualIndependentIntegratedCases':cases,'actualPythonAndJavaClientServerExecution':True,'actualAndroidJavaDexAndResourcesCompiled':True,'actualUnsignedApk':True,'apkBytes':apk.stat().st_size,'apkSha256':hashlib.sha256(apk.read_bytes()).hexdigest(),'androidDeviceExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
