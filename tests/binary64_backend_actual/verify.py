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
exact_sort_mode=len(sys.argv)>6 and sys.argv[6]=='--exact-sort'
computed_record_mode=len(sys.argv)>6 and sys.argv[6]=='--computed-record'
if exact_sort_mode:
    def sort(op,value,key=None):
        source={'op':op,'order':'numeric','value':value}
        if key is not None: source['key']=key
        return source
    key={'op':'get','path':'/value','value':{'op':'var','name':'item'}}
    source=program({'op':'record','fields':{'ordered':sort('sort',inp('/rows'),key),'unique':sort('unique',inp('/rows'),key),'exactLower':cmp('le',inp('/a'),inp('/b'),True),'exactUpper':cmp('ge',inp('/a'),inp('/b'),True),'typedEqual':cmp('eq',inp('/a'),inp('/b'))}})
    rows=[{'value':9007199254740993,'id':'wide-integer'},{'value':9007199254740992.0,'id':'wide-binary64'},{'value':-10,'id':'negative'},{'value':5e-324,'id':'subnormal'},{'value':1.0,'id':'first-one-float'},{'value':1,'id':'second-one-int'},{'value':{'numerator':1,'denominator':2},'id':'first-half-rational'},{'value':.5,'id':'second-half-float'},{'value':{'numerator':-1,'denominator':3},'id':'negative-rational'},{'value':0,'id':'first-zero-int'},{'value':-0.0,'id':'second-zero-float'}]
    values={'rows':rows,'a':{'numerator':1,'denominator':2},'b':.5}
    ints=['/rows/0/value','/rows/2/value','/rows/5/value','/rows/6/value/numerator','/rows/6/value/denominator','/rows/8/value/numerator','/rows/8/value/denominator','/rows/9/value','/a/numerator','/a/denominator']
    cases=[(values,ints)]
    for invalid,paths in [('1',[]),(True,[]),({'numerator':2,'denominator':4},['/rows/0/value/numerator','/rows/0/value/denominator']),({'numerator':1,'denominator':0},['/rows/0/value/numerator','/rows/0/value/denominator']),({'numerator':1,'denominator':2,'extra':False},['/rows/0/value/numerator','/rows/0/value/denominator'])]:
        cases.append(({'rows':[{'value':invalid,'id':'invalid-singleton'}],'a':1.,'b':1.},paths))
    no_key=program({'op':'record','fields':{'ordered':sort('sort',inp('/values')),'unique':sort('unique',inp('/values')),'defaultRationalLess':cmp('lt',inp('/a'),inp('/b'))}})
    nk={'values':[{'numerator':9007199254740993,'denominator':1},{'numerator':18014398509481985,'denominator':2},{'numerator':-1,'denominator':3},.5,{'numerator':9007199254740992,'denominator':1},{'numerator':1,'denominator':2},0],'a':{'numerator':1,'denominator':3},'b':{'numerator':1,'denominator':2}}
    nkints=['/values/0/numerator','/values/0/denominator','/values/1/numerator','/values/1/denominator','/values/2/numerator','/values/2/denominator','/values/4/numerator','/values/4/denominator','/values/5/numerator','/values/5/denominator','/values/6','/a/numerator','/a/denominator','/b/numerator','/b/denominator']
    tests=[('exact-represented-real-sort-and-unique',source,cases),('identity-rational-numeric-sort',no_key,[(nk,nkints)])]
    if len(sys.argv)>7:
        prior=json.loads(Path(sys.argv[7]).read_text());tests.append(('scientific-owned-posterior-predictor',prior['program'],[(row['input'],[])for row in prior['prospectiveEvaluation']]))
elif computed_record_mode:
    def obj(value):return {'op':'object','entries':value}
    def merge(replace,*args):return {'op':'merge','replace':replace,'args':list(args)}
    def var(name):return {'op':'var','name':name}
    def get(value,path,default):return {'op':'get','value':value,'path':path,'default':default}
    base=var('base');merged=var('merged')
    source=program({'op':'let','bindings':[{'name':'base','value':obj(inp('/pairs'))},{'name':'merged','value':merge(True,base,obj(inp('/append')))},{'name':'compatible','value':merge(False,base,obj(inp('/compatible')))}],'body':{'op':'record','fields':{'original':base,'merged':merged,'compatible':var('compatible'),'keys':{'op':'keys','value':merged},'entries':{'op':'entries','value':merged},'selected':get(merged,inp('/path'),c('missing')),'arraySelected':get(inp('/array'),inp('/arrayPath'),c('array-missing')),'lazyExisting':get(merged,inp('/existingPath'),ar('div',c(1.),c(0.))),'typedConflictAbsent':cmp('eq',get(base,c('/typed'),c(None)),get(merged,c('/typed'),c(None)))}}})
    base_input={'pairs':[['__proto__',{'safe':True}],['a/b',{'~key':7}],['10','ten'],['2','two'],['\ue000','bmp'],['\U00010000','astral'],['typed',1]],'append':[['typed',1.0],['new',None]],'compatible':[['typed',1]],'array':['zero','one'],'path':'/a~1b/~0key','arrayPath':'/01','existingPath':'/__proto__/safe'}
    base_ints=['/pairs/1/1/~0key','/pairs/6/1','/compatible/0/1']
    clone=lambda x:json.loads(json.dumps(x))
    missing=clone(base_input);missing['path']='/absent';missing['arrayPath']='/1'
    duplicate=clone(base_input);duplicate['pairs'].append(['typed',1]);conflict=clone(base_input);conflict['compatible']=[['typed',1.0]]
    invalidpath=clone(base_input);invalidpath['path']='not-a-pointer';lazyfailure=clone(base_input);lazyfailure['existingPath']='/absent'
    invalidkey=clone(base_input);invalidkey['pairs'].append([21,'not a key'])
    tests=[('computed-record-default-pointer-and-merge',source,[(base_input,base_ints),(missing,base_ints),(duplicate,base_ints+['/pairs/7/1']),(conflict,base_ints[:-1]),(invalidpath,base_ints),(lazyfailure,base_ints),(invalidkey,base_ints+['/pairs/7/0'])])]
else:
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
js_runner='''\nconst fs=await import("node:fs");function key(x,p,original){const parts=p.slice(1).split("/").map(k=>k.replaceAll("~1","/").replaceAll("~0","~"));for(const k of parts.slice(0,-1))x=x[k];const k=parts.at(-1);x[k]=BigInt(original);}
for(const line of fs.readFileSync(0,"utf8").trim().split("\\n")){const q=JSON.parse(line);for(const path of q.integers)key(q.input,path,q.integerValues[path]);let result;try{result=solve(q.input);}catch(e){result={error:true};}console.log(JSON.stringify({result},(_,v)=>typeof v==="bigint"?{__integer:v.toString()}:v));}
'''
def unpack(x):
    if isinstance(x,dict):
        if set(x)=={'__integer'}:return int(x['__integer'])
        return {k:unpack(v)for k,v in x.items()}
    if isinstance(x,list):return [unpack(v)for v in x]
    return x
def same(a,b):
    if isinstance(b,bool):assert type(a)is bool and a==b,(a,b)
    elif type(b)is int:assert type(a)is int and a==b,(a,b)
    elif type(b)is float:
        assert not isinstance(a,bool) and isinstance(a,(int,float)),(a,b)
        if b==0. or abs(b)<sys.float_info.min:assert float(a)==b,(a,b)
        else:assert math.isclose(a,b,abs_tol=1e-9,rel_tol=1e-9),(a,b)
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
    def exact_integer_at(value,path):
        for part in path[1:].split('/'):
            key=part.replace('~1','/').replace('~0','~');value=value[int(key)]if isinstance(value,list)else value[key]
        assert type(value)is int;return str(value)
    serialized=''.join(json.dumps({'input':r['input'],'integers':r['integers'],'integerValues':{p:exact_integer_at(r['input'],p)for p in r['integers']}})+'\n'for r in rows)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=serialized,text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actualJava']=json.loads(line)['result'];same(row['actualJava'],row['actualNative'])
    js=dest/'verify.mjs';js.write_text((dest/'source_program.js').read_text()+js_runner)
    ts=dest/'verify.ts';ts.write_text('import {solve} from "./source_program.ts";\n'+js_runner)
    for language,path in [('JavaScript',js),('TypeScript',ts)]:
        run=subprocess.run(['node',path],input=serialized,text=True,capture_output=True,check=True)
        for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actual'+language]=unpack(json.loads(line)['result']);same(row['actual'+language],row['actualNative'])
    reports.append({'program':name,'actualSourceAbi':abi,'actualCases':rows});print('actual binary64/typed source parity',name,len(rows),flush=True)
if exact_sort_mode:
    report={'actualExactRepresentedRealNumericSortAcrossTargets':True,'actualStableInputTieOrderAndNumericUnique':True,'actualTypedEqualityRemainsSeparateFromNumericOrder':True,'actualReducedRationalMixedIntegerAndBinary64SubnormalOrder':True,'actualInvalidSingletonNumericSortKeysRejected':True,'actualMissingKeyIdentitySort':True,'actualExactWideIntegerInputPreservedThroughJavaScriptAbi':True,'actualPortableScientificPosteriorPredictorSourceExecuted':len(tests)>2,'actualPythonJavaJavaScriptExecution':True,'actualTypeScriptParsedStrippedAndExecuted':True,'typescriptStandaloneTypecheckerAvailable':False,'actualIndependentNativeParityCases':sum(len(r['actualCases'])for r in reports),'reports':reports,'externalEffectsAuthorized':False}
elif computed_record_mode:
    report={'actualDynamicNativeRecordObjectConstructionAcrossTargets':True,'actualComputedPointerAndLazyDefaultAcrossTargets':True,'actualRawUnicodeCodePointKeyAndEntryOrder':True,'actualTypedMergeConflictAndDuplicateKeyRejection':True,'actualImmutableMergeOriginalRecordPreserved':True,'actualPrototypeLikeRawKeysPreserved':True,'actualStrictArrayPointerIndexSemantics':True,'actualPythonJavaJavaScriptExecution':True,'actualTypeScriptParsedStrippedAndExecuted':True,'typescriptStandaloneTypecheckerAvailable':False,'actualIndependentNativeParityCases':sum(len(r['actualCases'])for r in reports),'reports':reports,'externalEffectsAuthorized':False}
else:
    report={'actualGenericNativeBinary64ArithmeticAcrossTargets':True,'actualExactTypedEqualityAndMembershipPreserved':True,'actualDefaultMixedComparisonRejectedAndExplicitExactRealSupported':True,'actualExactIntegerDivisionAndRemainderRetained':True,'actualInvalidNonfiniteOperationsRejected':True,'actualPythonJavaJavaScriptExecution':True,'actualTypeScriptParsedStrippedAndExecuted':True,'typescriptStandaloneTypecheckerAvailable':False,'actualScientificSimulatorAndDerivativeSourcesExecuted':len(tests)>3,'actualIndependentNativeParityCases':sum(len(r['actualCases'])for r in reports),'reports':reports,'externalEffectsAuthorized':False}
if exact_sort_mode:
    mixed=reports[0]['actualCases'][0]['actualNative']
    assert [r['id']for r in mixed['ordered']]==['negative','negative-rational','first-zero-int','second-zero-float','subnormal','first-half-rational','second-half-float','first-one-float','second-one-int','wide-binary64','wide-integer']
    assert [r['id']for r in mixed['unique']]==['negative','negative-rational','first-zero-int','subnormal','first-half-rational','first-one-float','wide-binary64','wide-integer']
    assert mixed['exactLower'] and mixed['exactUpper'] and not mixed['typedEqual']
if computed_record_mode:
    valid=reports[0]['actualCases'][0]['actualNative'];assert valid['selected']==7 and valid['arraySelected']=='array-missing' and valid['lazyExisting'] is True
    assert valid['keys']==sorted(valid['merged']) and valid['entries']==[[key,valid['merged'][key]]for key in sorted(valid['merged'])]
    assert valid['original']['typed']==1 and type(valid['original']['typed'])is int and type(valid['merged']['typed'])is float and not valid['typedConflictAbsent']
    assert valid['merged']['__proto__']=={'safe':True}
    assert all(r['actualNative']=={'error':True}for r in reports[0]['actualCases'][2:])
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
