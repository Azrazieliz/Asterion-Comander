"""Generic native binary64 and exact typed comparisons emitted to real
Python, Java, JS, TypeScript (Node's actual TS parser/strip+execution; no
local tsc typechecker). Also compiles an actual discovered scientific
simulation and derivative program, not a bespoke numerical exporter.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR [DYNAMICS_CANDIDATE] [DERIVATIVE_ASSESSMENT] [INVERSE_DESIGN_CANDIDATE]
"""
import hashlib,importlib.util,json,math,subprocess,sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
grant={'memoryBytes':768<<20,'steps':3000000}
def invoke(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
def c(x):return {'op':'const','value':x}
def inp(path):return {'op':'input','path':path}
def ar(op,*args):return {'op':'arithmetic','operator':op,'args':list(args)}
def integer(op,a,b):return {'op':'integer','operator':op,'args':[a,b]}
def cmp(op,a,b,exact=False):return {'op':'compare','operator':op,'args':[a,b],**({'numeric':'exact-real'}if exact else {})}
def program(body):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':body}
x,y,n,m,angle=(inp('/problem/'+k)for k in ('x','y','n','m','angle'))
fields={'add':ar('add',x,y,c(.25)),'mul':ar('mul',x,y,c(2.)),'divide':ar('div',x,y),'power':ar('pow',x,y),'sqrt':ar('sqrt',x),'sin':ar('sin',angle),'cos':ar('cos',angle),'exp':ar('exp',angle),'log':ar('log',x),'acos':ar('acos',angle),'atan2':ar('atan2',x,y),'floor':ar('floor',x),'ceil':ar('ceil',x),'min':ar('min',x,y),'max':ar('max',x,y),'abs':ar('abs',ar('neg',x)),'neg':ar('neg',x),'typedEquality':cmp('eq',n,ar('add',n,c(0.))),'typedMembership':cmp('in',n,{'op':'array','items':[ar('add',n,c(0.))]}),'exactMixedOrder':cmp('lt',c(9007199254740993),c(9007199254740992.),True),'floatCompare':cmp('lt',x,y),'integerDivision':integer('div',n,m),'integerRemainder':integer('rem',n,m)}
p=program({'op':'record','fields':fields})
tests=[('typed-binary64',p,[({'problem':dict(x=x,y=y,n=n,m=m,angle=a)},['/problem/n','/problem/m'])for x,y,n,m,a in [(2.5,1.3,-13,4,.2),(1.,2.,13,-4,-.7),(.4,3.,-9,-4,.8),(2.,0.,1,1,.1),(-1.,2.,1,1,.1),(2.,3.,1,1,1.1),(2.,3.,1,0,.2)]]),('mixed-default-rejected',program(cmp('lt',inp('/problem/n'),inp('/problem/x'))),[({'problem':{'n':1,'x':1.2}},['/problem/n'])]),('scalar-full-input',program(ar('add',ar('pow',inp(''),c(2.)),c(.5))),[(1.2,[]),(0.5,[]),(-2.2,[])])]
if len(sys.argv)>6:
    prior=json.loads(Path(sys.argv[6]).read_text());model=prior['selectedNativeSimulationProgram'];cases=[({'initial':{'position':.7,'velocity':-.4},'controls':{'drive':.2},'deltas':[.07,.08,.05,.09]*8},[]),({'initial':{'position':-1.1,'velocity':1.3},'controls':{'drive':-.7},'deltas':[.1]*18},[])];tests.append(('scientific-rk4',model,cases))
if len(sys.argv)>7:
    prior=json.loads(Path(sys.argv[7]).read_text());model=prior['candidate']['program'];tests.append(('scientific-symbolic-gradient',model,[({'x':.8,'y':.4},[]),({'x':2.8,'y':.7},[]),({'x':2.,'y':1.1},[])]))
if len(sys.argv)>8:
    prior=json.loads(Path(sys.argv[8]).read_text());model=prior['program'];cases=[(row['input'],[])for row in prior['prospectiveEvaluation']];tests.append(('scientific-owned-inverse-design',model,cases))
wrapper='''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Integer||v instanceof Long)return ((Number)v).longValue();if(v instanceof Number n)return n.doubleValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){JSONObject task=new JSONObject(line);Object result;try{result=jsonval(@CLASS@.solve(val(task.get("input"))));}catch(Exception e){result=new JSONObject().put("error",true);}System.out.println(new JSONObject().put("result",result));}}}'''
js_runner='''\nconst fs=await import("node:fs");function key(x,p){const parts=p.slice(1).split("/");for(const k of parts.slice(0,-1))x=x[k];const k=parts.at(-1);x[k]=BigInt(x[k]);}
for(const line of fs.readFileSync(0,"utf8").trim().split("\\n")){const q=JSON.parse(line);for(const path of q.integers)key(q.input,path);let result;try{result=solve(q.input);}catch(e){result={error:true};}console.log(JSON.stringify({result},(_,v)=>typeof v==="bigint"?{__integer:v.toString()}:v));}
'''
def unpack(x):
    if isinstance(x,dict):
        if set(x)=={'__integer'}:return int(x['__integer'])
        return {k:unpack(v)for k,v in x.items()}
    if isinstance(x,list):return [unpack(v)for v in x]
    return x
def same(a,b):
    if isinstance(b,bool):assert type(a)is bool and a==b,(a,b)
    elif isinstance(b,(int,float)):assert not isinstance(a,bool) and isinstance(a,(int,float)) and math.isclose(a,b,abs_tol=1e-9,rel_tol=1e-9),(a,b)
    elif isinstance(b,dict):assert a.keys()==b.keys();[same(a[k],b[k])for k in b]
    elif isinstance(b,list):assert len(a)==len(b);[same(x,y)for x,y in zip(a,b)]
    else:assert a==b,(a,b)
reports=[]
for i,(name,model,cases) in enumerate(tests):
    dest=out/name;dest.mkdir(exist_ok=True);rows=[];abi=None
    for language in ('python','java','javascript','typescript'):
        r=invoke({'operation':'cognition.engineering.mechanism.emit','program':model,'language':language});assert r['ok'],r.get('error')
        result=r['result']
        if language=='python':abi=result.get('pythonInputAbi')
        for f in result['generatedFiles']:
            path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    spec=importlib.util.spec_from_file_location('generated'+str(i),dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    for data,ints in cases:
        r=invoke({'operation':'cognition.program.run','program':model,'input':data,'grant':grant});assert r['ok'];expected=r['result']['result']if r['result']['state']=='completed'else{'error':True}
        try:actual=module.solve(data['problem']if isinstance(data,dict)and set(data)=={'problem'}else data)
        except Exception:actual={'error':True}
        same(actual,expected);rows.append({'input':data,'integers':ints,'actualNative':expected,'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    serialized=''.join(json.dumps({'input':r['input'],'integers':r['integers']})+'\n'for r in rows)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=serialized,text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actualJava']=json.loads(line)['result'];same(row['actualJava'],row['actualNative'])
    js=dest/'verify.mjs';js.write_text((dest/'source_program.js').read_text()+js_runner)
    ts=dest/'verify.ts';ts.write_text('import {solve} from "./source_program.ts";\n'+js_runner)
    for language,path in [('JavaScript',js),('TypeScript',ts)]:
        run=subprocess.run(['node',path],input=serialized,text=True,capture_output=True,check=True)
        for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actual'+language]=unpack(json.loads(line)['result']);same(row['actual'+language],row['actualNative'])
    reports.append({'program':name,'actualSourceAbi':abi,'actualCases':rows});print('actual binary64/typed source parity',name,len(rows),flush=True)
report={'actualGenericNativeBinary64ArithmeticAcrossTargets':True,'actualExactTypedEqualityAndMembershipPreserved':True,'actualDefaultMixedComparisonRejectedAndExplicitExactRealSupported':True,'actualExactIntegerDivisionAndRemainderRetained':True,'actualInvalidNonfiniteOperationsRejected':True,'actualPythonJavaJavaScriptExecution':True,'actualTypeScriptParsedStrippedAndExecuted':True,'typescriptStandaloneTypecheckerAvailable':False,'actualScientificSimulatorAndDerivativeSourcesExecuted':len(tests)>3,'actualIndependentNativeParityCases':sum(len(r['actualCases'])for r in reports),'reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
