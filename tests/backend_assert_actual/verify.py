"""Actual canonical native assertion and exact signed division/remainder parity.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,importlib.util,json,subprocess,sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
a={'op':'input','path':'/problem/a'};b={'op':'input','path':'/problem/b'}
program={'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':{'op':'assert','condition':{'op':'input','path':'/problem/ok'},'code':'OUTER','value':{'op':'assert','condition':{'op':'input','path':'/problem/inner'},'value':{'op':'record','fields':{'division':{'op':'integer','operator':'div','args':[a,b]},'remainder':{'op':'integer','operator':'rem','args':[a,b]}}}}}}
def call(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
for language in ('python','java','javascript','typescript'):
    r=call({'operation':'cognition.engineering.mechanism.emit','program':program,'language':language});assert r['ok'],r.get('error')
    for f in r['result']['generatedFiles']:
        path=out/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
cases=[(True,True,-7,3),(True,True,-7,-3),(True,True,7,-3),(True,True,-(2**63),1),(True,True,-(2**63),-(2**63)),(True,True,7,0),(False,False,7,0),(True,False,7,0)]
rows=[]
def expected(ok,inner,a,b):
    if not ok:return {'error':'OUTER'}
    if not inner:return {'error':'required owned constraint'}
    if b==0:return {'error':'arithmetic'}
    div=abs(a)//abs(b);div=-div if (a<0)!=(b<0)else div
    return {'division':div,'remainder':a%abs(b)}
spec=importlib.util.spec_from_file_location('assert_source',out/'source_program.py');py=importlib.util.module_from_spec(spec);spec.loader.exec_module(py)
def errcat(text):
    if 'OUTER'in text:return 'OUTER'
    if 'required owned constraint'in text:return 'required owned constraint'
    return 'arithmetic'
for ok,inner,a,b in cases:
    value={'ok':ok,'inner':inner,'a':a,'b':b};want=expected(ok,inner,a,b);r=call({'operation':'cognition.program.run','program':program,'input':{'problem':value},'grant':{'memoryBytes':768<<20,'steps':100000}});assert r['ok']
    observed=r['result']['result']if r['result']['state']=='completed'else{'error':errcat(r['result']['blocker']['detail'])};assert observed==want,(observed,want)
    try:actual=py.solve(value)
    except Exception as e:actual={'error':errcat(str(e))}
    assert actual==want,(actual,want);rows.append({'input':value,'expected':want,'native':observed,'python':actual})
src=next(out.glob('SourceProgram*.java'));test=out/'Independent.java';test.write_text('''import org.json.*;import java.util.*;import java.io.*;public final class Independent{public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){JSONObject q=new JSONObject(line);Object result;try{Object v=@CLASS@.solve(Map.of("problem",Map.of("ok",q.getBoolean("ok"),"inner",q.getBoolean("inner"),"a",q.getLong("a"),"b",q.getLong("b"))));Map<?,?> m=(Map<?,?>)v;result=new JSONObject().put("division",m.get("division")).put("remainder",m.get("remainder"));}catch(Exception e){String m=String.valueOf(e.getMessage());result=new JSONObject().put("error",m.contains("OUTER")?"OUTER":m.contains("required owned constraint")?"required owned constraint":"arithmetic");}System.out.println(result);}}}'''.replace('@CLASS@',src.stem))
subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=out)
run=subprocess.run([java,'-cp',str(out)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['java']=json.loads(line);assert row['java']==row['expected']
js=out/'source_program.js';js_test=out/'verify.js';js_test.write_text(js.read_text()+'''\nconst fs=require("fs");for(const line of fs.readFileSync(0,"utf8").trim().split("\\n")){const q=JSON.parse(line);q.a=BigInt(q.a);q.b=BigInt(q.b);let result;try{result=solve({problem:q});}catch(e){let m=String(e);result={error:m.includes("OUTER")?"OUTER":m.includes("required owned constraint")?"required owned constraint":"arithmetic"}}console.log(JSON.stringify(result,(_,v)=>typeof v==="bigint"?v.toString():v));}\n''')
run=subprocess.run(['node',js_test],input=''.join(json.dumps({**r['input'],'a':str(r['input']['a']),'b':str(r['input']['b'])})+'\n'for r in rows),text=True,capture_output=True,check=True)
for row,line in zip(rows,run.stdout.splitlines(),strict=True):
    z=json.loads(line);row['javascript']={k:int(v)if k!='error'else v for k,v in z.items()};assert row['javascript']==row['expected']
# The core also admits unsigned-positive JSON results, while Java and
# exact-i64 JS targets explicitly limit output to signed 64-bit. Preserve
# that honest capability boundary instead of narrowing core arithmetic.
wide={'ok':True,'inner':True,'a':-(2**63),'b':-1}
native_wide=call({'operation':'cognition.program.run','program':program,'input':{'problem':wide},'grant':{'memoryBytes':768<<20,'steps':100000}});assert native_wide['result']['state']=='completed' and native_wide['result']['result']=={'division':2**63,'remainder':0};assert py.solve(wide)==native_wide['result']['result']
java_wide=json.loads(subprocess.run([java,'-cp',str(out)+':'+str(jar),'Independent'],input=json.dumps(wide)+'\n',text=True,capture_output=True,check=True).stdout);assert java_wide=={'error':'arithmetic'}
js_wide=json.loads(subprocess.run(['node',js_test],input=json.dumps({**wide,'a':str(wide['a']),'b':str(wide['b'])})+'\n',text=True,capture_output=True,check=True).stdout);assert js_wide=={'error':'arithmetic'}
report={'actualCanonicalNativeAssertionTrueFalseLazyParity':True,'actualExactSignedDivRemParity':True,'actualUnsignedPositiveCorePythonResultOutsideSignedJavaJsAbi':True,'actualPythonJavaJavaScriptExecution':True,'typescriptSourceEmitted':True,'actualIndependentCases':rows,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
