"""Actual affine source-derived optimization of independently declared transition algorithms.
No existing target algorithm, source program, or externally supplied examples.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,importlib.util,json,random,sqlite3,subprocess,sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
objectives=[
 ('Build a declarative stateful optimization algorithm. State fields reserve, allocated_a, allocated_b, count. Event fields request_a, request_b, replenishment. Choose grant_a integer from 0 to 8. Choose grant_b integer from 0 to 8. Require grant_a at most request_a. Require grant_b at most request_b. Require grant_a plus grant_b at most reserve plus replenishment. Maximize grant_a plus grant_b. Then maximize grant_a. Next reserve equals reserve plus replenishment minus grant_a minus grant_b. Next allocated_a equals allocated_a plus grant_a. Next allocated_b equals allocated_b plus grant_b. Next count equals count plus one. If no feasible decision preserve state. Return updated state after each event.'),
 ('Build a declarative stateful optimization algorithm. State fields budget, units, quality, rounds. Event fields required, price, limit. Choose x integer from 0 to 5. Choose y integer from 0 to 5. Choose z integer from 0 to 5. Require x plus y plus z at least required. Require x times 3 plus y times 2 plus z times 4 at most budget plus price. Require x plus z at most limit. Minimize x times 3 plus y times 2 plus z times 4. Then maximize x times 2 plus y plus z times 3. Then minimize z. Next budget equals budget plus price minus x times 3 minus y times 2 minus z times 4. Next units equals units plus x plus y plus z. Next quality equals quality plus x times 2 plus y plus z times 3. Next rounds equals rounds plus one. If no feasible decision preserve state. Return state after each event.'),
 ('Build a declarative stateful optimization algorithm. State fields backlog, allocated, rounds. Event fields request, refill, factor. Choose grant integer from -10 to 30. Require grant at least zero. Require grant at most request. Require grant times factor at most backlog plus refill. Maximize grant. Next backlog equals backlog plus refill minus grant times factor. Next allocated equals allocated plus grant. Next rounds equals rounds plus one. If no feasible decision preserve state. Return updated state after each event.')]
grant={'memoryBytes':768<<20,'steps':1000000}
def native(objective):
    q={'operation':'cognition.engineering.project.declarative-transition','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'grant':grant}
    r=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    d=json.loads(r.stdout.splitlines()[0]);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-declarative-transition-source-proposed',json.dumps(candidate)[:2000];return candidate
def independent_allocation(data):
    state=dict(data['initial']);trace=[]
    for e in data['events']:
        available=state['reserve']+e['replenishment'];a=e['request_a'];b=e['request_b']
        # Independent analytic solution of the original lexicographic
        # constraints, not exhaustive enumeration used by generated source.
        if available>=0 and a>=0 and b>=0:
            limit_a=min(a,8);limit_b=min(b,8);total=min(available,limit_a+limit_b)
            first=min(limit_a,total);second=total-first
            state={'reserve':available-first-second,'allocated_a':state['allocated_a']+first,'allocated_b':state['allocated_b']+second,'count':state['count']+1}
        trace.append(dict(state))
    return trace
def independent_quality(data):
    state=dict(data['initial']);trace=[]
    # Independent actual SQL optimization over three finite decision domains.
    # Objective ordering derives directly from the separately expressed goal.
    with sqlite3.connect(':memory:')as db:
        db.execute('CREATE TABLE d(n INTEGER PRIMARY KEY)');db.executemany('INSERT INTO d VALUES(?)',[(i,)for i in range(6)])
        for e in data['events']:
            available=state['budget']+e['price']
            result=db.execute('SELECT x.n,y.n,z.n,3*x.n+2*y.n+4*z.n AS cost,2*x.n+y.n+3*z.n AS quality FROM d x CROSS JOIN d y CROSS JOIN d z WHERE x.n+y.n+z.n>=? AND 3*x.n+2*y.n+4*z.n<=? AND x.n+z.n<=? ORDER BY cost ASC,quality DESC,z.n ASC,x.n ASC,y.n ASC LIMIT 1',(e['required'],available,e['limit'])).fetchone()
            if result is not None:
                x,y,z,cost,quality=result;state={'budget':available-cost,'units':state['units']+x+y+z,'quality':state['quality']+quality,'rounds':state['rounds']+1}
            trace.append(dict(state))
    return trace
def independent_endpoint(data):
    state=dict(data['initial']);trace=[]
    for e in data['events']:
        # Direct independent exhaustive mathematical oracle for the original
        # dynamic signed coefficient; generated optimized source eliminates it.
        feasible=[n for n in range(-10,31)if 0<=n<=e['request']and n*e['factor']<=state['backlog']+e['refill']]
        if feasible:
            n=max(feasible);state={'backlog':state['backlog']+e['refill']-n*e['factor'],'allocated':state['allocated']+n,'rounds':state['rounds']+1}
        trace.append(dict(state))
    return trace
def cases(i):
    rng=random.Random(632346+i);out=[]
    for n in range(8):
        if i==0:
            data={'initial':{'reserve':rng.randrange(-5,25),'allocated_a':rng.randrange(100),'allocated_b':rng.randrange(100),'count':rng.randrange(100)},'events':[{'request_a':rng.randrange(-3,15),'request_b':rng.randrange(-3,15),'replenishment':rng.randrange(-6,13)}for _ in range(9+n)]}
        elif i==1:
            data={'initial':{'budget':rng.randrange(-5,35),'units':rng.randrange(100),'quality':rng.randrange(100),'rounds':rng.randrange(100)},'events':[{'required':rng.randrange(-2,19),'price':rng.randrange(-6,20),'limit':rng.randrange(-1,15)}for _ in range(9+n)]}
        else:
            data={'initial':{'backlog':rng.randrange(-50,100),'allocated':rng.randrange(100),'rounds':rng.randrange(100)},'events':[{'request':rng.randrange(-5,45),'refill':rng.randrange(-30,60),'factor':rng.randrange(-7,8)}for _ in range(9+n)]}
        out.append(data)
    if i==0:out.append({'initial':{'reserve':0,'allocated_a':0,'allocated_b':0,'count':0},'events':[{'request_a':8,'request_b':8,'replenishment':7},{'request_a':8,'request_b':8,'replenishment':16},{'request_a':-1,'request_b':4,'replenishment':8}]})
    elif i==1:out.append({'initial':{'budget':0,'units':0,'quality':0,'rounds':0},'events':[{'required':8,'price':20,'limit':4},{'required':15,'price':30,'limit':2},{'required':20,'price':80,'limit':20}]})
    else:out.append({'initial':{'backlog':0,'allocated':0,'rounds':0},'events':[{'request':28,'refill':-5,'factor':-2},{'request':40,'refill':30,'factor':0},{'request':12,'refill':3,'factor':5}]})
    outside=json.loads(json.dumps(out[0]));outside['initial'][next(iter(outside['initial']))]=10017;out.append(outside)
    return out
wrapper='''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){Object out=@CLASS@.solve(val(new JSONObject(line)));System.out.println(jsonval(out));}}}'''
reports=[]
for i,objective in enumerate(objectives):
    dest=out/str(i);dest.mkdir(exist_ok=True);cand=native(objective);(dest/'candidate.json').write_text(json.dumps(cand,indent=2));assert cand['originalAlgorithmInferredFromConstraints'] and not cand['contract']['originalAlgorithmSpecified']
    assert len(cand['contract']['semantics']['decisions'])==([2,3,1][i]) and len(cand['prospectiveEvaluation'])>=9;assert all(r['matched']for r in cand['prospectiveEvaluation'])
    selection=cand['algorithmSelection'];assert selection['selected']=='affine-derived' and selection['actualMeasuredImprovement'] and selection['actualMatchedAllIndependentProspectives'],selection
    assert selection['sourceDerivedOptimization']['singleDecisionEndpointElimination']==(i==2)
    assert selection['baselineProspectiveNativeSteps']>selection['affineProspectiveNativeSteps']
    print('native constructed optimized',i,'decision space',cand['contract']['candidateDecisionSpace'],'steps',selection['baselineProspectiveNativeSteps'],selection['affineProspectiveNativeSteps'],flush=True)
    for f in cand['generatedFiles']:
        path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    subprocess.run([sys.executable,'-m','py_compile',dest/'source_program.py'],check=True)
    spec=importlib.util.spec_from_file_location('declarative_generated'+str(i),dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    rows=[]
    for x in cases(i):
        want=([independent_allocation,independent_quality,independent_endpoint][i])(x);actual=module.solve(x);assert actual==want,(actual,want);rows.append({'input':{'problem':x},'independentlyAuthoredOptimizationExpected':want,'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actualJava']=json.loads(line);assert row['actualJava']==row['independentlyAuthoredOptimizationExpected']
    reports.append({'originalObjective':objective,'nativeContract':cand['contract'],'actualAlgorithmSelection':selection,'actualIndependentCases':rows,'nativeProspectiveCount':len(cand['prospectiveEvaluation'])})
report={'actualSourceDerivedAffineAlgorithmSelection':True,'actualExactEndpointElimination':True,'actualOutsideEnvelopeFallback':True,'actualIndependentOriginalOptimizationObjectives':len(reports),'actualOriginalAlgorithmNotProvided':True,'actualNativeProspectiveCases':sum(r['nativeProspectiveCount']for r in reports),'actualIndependentExternalTraceCases':sum(len(r['actualIndependentCases'])for r in reports),'actualIndependentExternalTransitionSteps':sum(len(c['input']['problem']['events'])for r in reports for c in r['actualIndependentCases']),'actualPythonJavaCompiledAndExecuted':True,'reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
