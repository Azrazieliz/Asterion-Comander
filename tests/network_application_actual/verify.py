"""Actual generated client-server app verification, independent relational SQL oracle.
Usage: verify.py KERNEL PRIOR_CHAT_JSON OUTDIR ANDROID_TOOLS JSON_JAR
No deployment or Android device execution.
"""
import copy, hashlib, json, sqlite3, subprocess, sys, zipfile, shutil
from pathlib import Path
kernel,previous,out,tools,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6])
out.mkdir(parents=True,exist_ok=True)
prior=json.loads(previous.read_text())['answers']['candidate']
objective='Turn the first project into a networked Android application.'
q={'operation':'cognition.engineering.project.network-application','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'projects':[{'label':'first project','candidate':prior}],'grant':{'memoryBytes':768<<20,'steps':100000}}
result=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
d=json.loads(result.stdout.splitlines()[0]);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-network-application-source-proposed',json.dumps(candidate)[:2000]
assert candidate['program']==prior['program'] and not candidate['externalEffectsAuthorized']
(out/'candidate.json').write_text(json.dumps(candidate,indent=2))
for f in candidate['generatedFiles']:
    path=out/f['path'];path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
program=candidate['mechanismDigest'];package=candidate['applicationId'];assert not list(out.rglob('GeneratedProgram.java'))
java=tools/'jdk25/bin/java';javac=tools/'jdk25/bin/javac'
classes=out/'android-classes';classes.mkdir(exist_ok=True);dex=out/'dex';dex.mkdir(exist_ok=True)
def run(args,**kw):
    p=subprocess.run(list(map(str,args)),check=True,capture_output=True,text=True,**kw);return p.stdout
sources=sorted((out/'app').rglob('*.java'));assert len(sources)==2
run([javac,'--release','17','-cp',tools/'android.jar','-d',classes,*sources])
run([java,'-cp',tools/'r8.jar','com.android.tools.r8.D8','--min-api','26','--lib',tools/'android.jar','--output',dex,*sorted(classes.rglob('*.class'))])
resources=out/'resources.zip';run([tools/'aapt2','compile','--dir',out/'app/src/main/res','-o',resources])
apk=out/'candidate.apk';run([tools/'aapt2','link','-I',tools/'android.jar','--manifest',out/'app/src/main/AndroidManifest.xml','-o',apk,resources])
with zipfile.ZipFile(apk,'a',compression=zipfile.ZIP_DEFLATED) as z:
    for source in sorted(dex.glob('classes*.dex')):z.write(source,source.name)
with zipfile.ZipFile(apk) as z:assert z.testzip() is None and {'AndroidManifest.xml','classes.dex','resources.arsc'}.issubset(z.namelist())
permissions=run([tools/'aapt2','dump','permissions',apk]);assert "android.permission.INTERNET" in permissions
run([sys.executable,'-m','py_compile',out/'server/service.py',out/'server/source_program.py'])
# Host Java compiles the very same emitted Android source client, without Android dependencies.
host=out/'host';host.mkdir(exist_ok=True);client=next(s for s in sources if s.name=='NativeServiceClient.java')
test=host/'Independent.java';test.write_text('''package '''+package+''';
import java.io.*;import org.json.*;
public final class Independent{
public static void main(String[] args)throws Exception{
 NativeServiceClient service=new NativeServiceClient(args[0],args[1]);service.connect();
 if(args[2].equals("recover")){System.out.println(service.status("report-job-000"));return;}
 try{new NativeServiceClient(args[0],"0".repeat(64)).connect();throw new AssertionError("digest mismatch accepted");}catch(IOException expected){}
 try{new NativeServiceClient("http://example.org",args[1]);throw new AssertionError("remote cleartext accepted");}catch(IllegalArgumentException expected){}
 BufferedReader lines=new BufferedReader(new InputStreamReader(System.in));int i=0;
 for(String line;(line=lines.readLine())!=null;){
  String id=String.format("report-job-%03d",i++);JSONObject value=new JSONObject(line);JSONObject initial=service.submit(id,value);
  JSONObject receipt=initial;for(int n=0;n<200&&java.util.Set.of("queued","running").contains(receipt.optString("state"));n++){Thread.sleep(20);receipt=service.status(id);}
  if(!receipt.optString("state").equals("completed"))throw new AssertionError(receipt);
  JSONObject duplicate=service.submit(id,value);if(!duplicate.optString("inputSha256").equals(receipt.optString("inputSha256"))||!duplicate.optString("state").equals("completed"))throw new AssertionError(duplicate);
  try{JSONObject changed=new JSONObject(line);changed.put("different",true);service.submit(id,changed);throw new AssertionError("conflicting identity accepted");}catch(NativeServiceClient.Rejected expected){if(expected.status!=409)throw expected;}
  System.out.println(receipt);
 }
}}''')
run([javac,'--release','17','-cp',jar,'-d',host,client,test])
# Independent real relational SQL, not the native generated implementation or plan.
base={'customers':[{'customer_id':'甲','region':'Québec'},{'customer_id':'c2','region':'Osaka'},{'customer_id':'c3','region':'Québec'}],
      'orders':[{'order_id':'a','customer_id':'甲','status':'shipped'},{'order_id':'b','customer_id':'c2','status':'queued'},{'order_id':'c','customer_id':'c3','status':'shipped'}],
      'lines':[{'line_id':str(i),'order_id':key,'quantity':num} for i,(key,num) in enumerate([('a',100),('b',9000),('a',-3),('c',45),('b',-11),('c',9),('b',-10)])]}
inputs=[base,copy.deepcopy(base),copy.deepcopy(base),copy.deepcopy(base)]
inputs[1]['lines'].reverse();inputs[2]['lines']=[];inputs[3]['lines'].append({'line_id':'bad','order_id':'missing','quantity':3})
def oracle(data):
    with sqlite3.connect(':memory:') as db:
        db.executescript('CREATE TABLE customers(customer_id TEXT,region TEXT);CREATE TABLE orders(order_id TEXT,customer_id TEXT,status TEXT);CREATE TABLE lines(line_id TEXT,order_id TEXT,quantity INTEGER);')
        db.executemany('INSERT INTO customers VALUES(?,?)',[(x['customer_id'],x['region'])for x in data['customers']]);db.executemany('INSERT INTO orders VALUES(?,?,?)',[(x['order_id'],x['customer_id'],x['status'])for x in data['orders']]);db.executemany('INSERT INTO lines VALUES(?,?,?)',[(x['line_id'],x['order_id'],x['quantity'])for x in data['lines']])
        groups=[{'key':{'customers_region':a,'orders_status':b},'metrics':{'units':s,'entries':n,'smallest':mi,'largest':ma}} for a,b,s,n,mi,ma in db.execute('SELECT c.region,o.status,sum(l.quantity),count(*),min(l.quantity),max(l.quantity) FROM lines l JOIN orders o USING(order_id) JOIN customers c USING(customer_id) WHERE l.quantity>=-10 GROUP BY c.region,o.status ORDER BY min(l.rowid)')]
        errors=[{'rootKey':key,'problem':{'code':'missing-reference','entity':'lines','field':'order_id','value':ref}}for key,ref in db.execute('SELECT l.line_id,l.order_id FROM lines l LEFT JOIN orders o USING(order_id) WHERE o.order_id IS NULL ORDER BY l.rowid')]
        matched=sum(g['metrics']['entries'] for g in groups);filtered=db.execute('SELECT count(*) FROM lines l JOIN orders o USING(order_id) JOIN customers c USING(customer_id) WHERE l.quantity<-10').fetchone()[0]
        return {'groups':groups,'errors':errors,'matchedRows':matched,'filteredRows':filtered}
db=out/'isolated.sqlite3';db.unlink(missing_ok=True)
def start():
    p=subprocess.Popen([sys.executable,'service.py','--database',str(db),'--port','0'],cwd=out/'server',stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
    ready=p.stdout.readline().strip();assert ready.startswith('READY ');return p,'http://127.0.0.1:'+ready.split()[1]
server,url=start();cmd=[java,'-cp',str(host)+':'+str(jar),package+'.Independent']
try:
    raw=run([*cmd,url,program,'verify'],input=''.join(json.dumps({'problem':x})+'\n' for x in inputs));receipts=list(map(json.loads,raw.splitlines()))
    assert len(receipts)==len(inputs)
    for data,receipt in zip(inputs,receipts,strict=True):assert receipt['result']==oracle(data),(receipt,oracle(data))
finally:server.terminate();server.wait(timeout=10)
server,url=start()
try:
    restored=json.loads(run([*cmd,url,program,'recover']));assert restored==receipts[0]
finally:server.terminate();server.wait(timeout=10)
wrong=out/'wrong-program';shutil.copytree(out/'server',wrong,dirs_exist_ok=True);contract=wrong/'api-contract.json';changed=json.loads(contract.read_text());changed['programDigest']='0'*64;contract.write_text(json.dumps(changed))
foreign=subprocess.run([sys.executable,'service.py','--database',str(db),'--port','0'],cwd=wrong,capture_output=True,text=True,timeout=10)
assert foreign.returncode!=0 and 'different source program' in foreign.stderr,foreign.stderr
report={'actualCrossProgramPersistentReceiptRejected':True,'originalObjective':objective,'exactProgramDigest':program,'nativeInterfacePlan':candidate['interfacePlan'],'actualAndroidJavaCompilation':True,'actualDexCompiled':True,'actualUnsignedApkAssembled':True,'apkBytes':apk.stat().st_size,'apkSha256':hashlib.sha256(apk.read_bytes()).hexdigest(),'actualNetworkCases':[{'input':x,'independentlyAuthoredSqlExpected':oracle(x),'actualJavaClientReceipt':y}for x,y in zip(inputs,receipts)],'actualJavaClientPythonServiceHttpExecution':True,'actualExactProgramIdentityMismatchRejected':True,'actualCleartextNonlocalEndpointRejected':True,'actualIdempotentSameJobReceipt':True,'actualConflictingJobInputRejected':True,'actualPersistentReceiptAfterServerRestart':True,'androidDeviceExecuted':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
