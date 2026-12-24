"""Actual native/source-backend iteration semantics (state/index, lazy body, completeness)."""
import hashlib,importlib.util,json,subprocess,sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
def inp(k):return {'op':'input','path':'/problem/'+k}
def literal(v):return {'op':'const','value':v}
def var(n):return {'op':'var','name':n}
def compare(op,a,b):return {'op':'compare','operator':op,'args':[a,b]}
def number(op,a,b):return {'op':'integer','operator':op,'args':[a,b]}
program={'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':{'op':'iterate','stateName':'current','indexName':'ordinal','initial':inp('initial'),'maximum':inp('maximum'),'condition':{'op':'and','items':[inp('enabled'),compare('lt',var('current'),inp('limit'))]},'body':{'op':'if','condition':inp('danger'),'then':number('div',var('current'),literal(0)),'else':number('add',var('current'),number('add',var('ordinal'),literal(1)))}}}
def invoke(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
for language in ('python','java','javascript','typescript'):
    r=invoke({'operation':'cognition.engineering.mechanism.emit','program':program,'language':language});assert r['ok'],r.get('error')
    for f in r['result']['generatedFiles']:
        path=out/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
spec=importlib.util.spec_from_file_location('iterate_source',out/'source_program.py');py=importlib.util.module_from_spec(spec);spec.loader.exec_module(py)
rows=[]
for initial,maximum,enabled,limit,danger in [(0,0,True,0,True),(0,0,True,1,True),(0,1,True,1,False),(0,2,True,100,False),(-5,10,True,4,False),(2,5,False,100,True),(0,1,True,100,True),(0,-1,False,0,True),(0,20,True,55,False)]:
    value=dict(initial=initial,maximum=maximum,enabled=enabled,limit=limit,danger=danger)
    if maximum<0:want={'error':True}
    else:
        state=initial;index=0
        while True:
            active=enabled and state<limit
            if not active or index==maximum:want={'state':state,'iterations':index,'complete':not active};break
            if danger:want={'error':True};break
            state+=index+1;index+=1
    r=invoke({'operation':'cognition.program.run','program':program,'input':{'problem':value},'grant':{'memoryBytes':768<<20,'steps':100000}});assert r['ok']
    observed=r['result']['result']if r['result']['state']=='completed'else{'error':True};assert observed==want,(observed,want)
    try:actual=py.solve(value)
    except Exception:actual={'error':True}
    assert actual==want,(actual,want);rows.append({'input':value,'expected':want,'native':observed,'python':actual})
src=next(out.glob('SourceProgram*.java'));test=out/'Independent.java';test.write_text('''import org.json.*;import java.util.*;import java.io.*;public final class Independent{public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){JSONObject q=new JSONObject(line);Object result;try{Object v=@CLASS@.solve(Map.of("problem",Map.of("initial",q.getLong("initial"),"maximum",q.getLong("maximum"),"enabled",q.getBoolean("enabled"),"limit",q.getLong("limit"),"danger",q.getBoolean("danger"))));Map<?,?> m=(Map<?,?>)v;result=new JSONObject().put("state",m.get("state")).put("iterations",m.get("iterations")).put("complete",m.get("complete"));}catch(Exception e){result=new JSONObject().put("error",true);}System.out.println(result);}}}'''.replace('@CLASS@',src.stem))
subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=out)
run=subprocess.run([java,'-cp',str(out)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['java']=json.loads(line);assert row['java']==row['expected']
js=out/'source_program.js';testjs=out/'verify.js';testjs.write_text(js.read_text()+'''\nconst fs=require("fs");for(const line of fs.readFileSync(0,"utf8").trim().split("\\n")){const q=JSON.parse(line);for(const k of ["initial","maximum","limit"])q[k]=BigInt(q[k]);let result;try{result=solve({problem:q});}catch(e){result={error:true}}console.log(JSON.stringify(result,(_,v)=>typeof v==="bigint"?v.toString():v));}\n''')
run=subprocess.run(['node',testjs],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
for row,line in zip(rows,run.stdout.splitlines(),strict=True):
    z=json.loads(line);row['javascript']={k:int(v)if k in ('state','iterations')else v for k,v in z.items()};assert row['javascript']==row['expected']
report={'actualCanonicalIterateStateIndexCompleteParity':True,'actualLazyUnexecutedBodyAtZeroAndFalseCondition':True,'actualNegativeMaximumRejected':True,'actualPythonJavaJavaScriptExecution':True,'typescriptSourceEmitted':True,'actualIndependentCases':rows,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
