"""Original natural actions/goals, invented complete cost-optimal planner.
No supplied route/search algorithm; independent exact exhaustive path oracle.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,heapq,importlib.util,itertools,json,random,subprocess,sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
objectives=[
 'Build a minimum cost planning algorithm. State water integer from 0 to 4. State battery integer from 0 to 4. Action refill when water less than 4 and battery greater than 0 then water becomes water plus 1, battery becomes battery minus 1 costs 1. Action charge when battery less than 4 then battery becomes battery plus 1 costs 2. Action efficient when water at most 2 and battery at least 2 then water becomes water plus 2, battery becomes battery minus 2 costs 1. Goal water equals 4 and battery at least 1. Return minimum cost plan.',
 'Build a minimum cost planning algorithm. State position integer from 0 to 6. State access integer from 0 to 1. State cargo integer from 0 to 2. Action walk when position less than 6 then position becomes position plus 1 costs 2. Action backtrack when position greater than 0 then position becomes position minus 1 costs 1. Action badge when position equals 2 and access equals 0 then access becomes 1 costs 1. Action collect when position equals 1 and cargo less than 2 then cargo becomes cargo plus 1 costs 3. Action transfer when position equals 2 and access equals 1 and cargo equals 2 then position becomes 6 costs 1. Goal position equals 6 and cargo equals 2 and access equals 1. Return minimum cost plan.',
 'Build a minimum cost planning algorithm. State phase integer from 0 to 3. State token integer from 0 to 2. Action reserve when phase equals 0 and token at least 1 then phase becomes 1 costs 0. Action advance when phase equals 1 and token at least 1 then phase becomes 2, token becomes token minus 1 costs 2. Action finish when phase equals 2 and token at least 1 then phase becomes 3, token becomes token minus 1 costs 1. Action reset when phase equals 0 and token equals 0 then token becomes 1 costs 1. Action wait when phase equals 1 then phase becomes 1 costs 0. Goal phase equals 3 and token equals 0. Return minimum cost plan.'
]
fields=[('water','battery'),('position','access','cargo'),('phase','token')]
limits=[(4,4),(6,1,2),(3,2)]
def edges(i,v):
    if i==0:
        w,b=v
        if w<4 and b>0:yield 'refill',(w+1,b-1),1
        if b<4:yield 'charge',(w,b+1),2
        if w<=2 and b>=2:yield 'efficient',(w+2,b-2),1
    elif i==1:
        p,a,c=v
        if p<6:yield 'walk',(p+1,a,c),2
        if p>0:yield 'backtrack',(p-1,a,c),1
        if p==2 and a==0:yield 'badge',(p,1,c),1
        if p==1 and c<2:yield 'collect',(p,a,c+1),3
        if p==2 and a==1 and c==2:yield 'transfer',(6,a,c),1
    else:
        p,t=v
        if p==0 and t>=1:yield 'reserve',(1,t),0
        if p==1 and t>=1:yield 'advance',(2,t-1),2
        if p==2 and t>=1:yield 'finish',(3,t-1),1
        if p==0 and t==0:yield 'reset',(0,1),1
        if p==1:yield 'wait',(1,t),0
def goal(i,s):return (s[0]==4 and s[1]>=1)if i==0 else s==(6,1,2)if i==1 else s==(3,0)
def expected(i,s):
    if not all(0<=v<=lim for v,lim in zip(s,limits[i])):return 'invalid',None
    # Independently authored heap-search on concrete original semantics,
    # separate from native IR and its independent Bellman-Ford oracle.
    queue=[(0,s)];best={s:0}
    while queue:
        cost,v=heapq.heappop(queue)
        if cost!=best[v]:continue
        if goal(i,v):return 'planned',cost
        for _,n,price in edges(i,v):
            if cost+price<best.get(n,10**9):best[n]=cost+price;heapq.heappush(queue,(cost+price,n))
    return 'unreachable',None
def check(i,start,result):
    status,cost=expected(i,start);assert (result['status'],result['cost'])==(status,cost),result
    if status!='planned':assert result['actions']==result['states']==[];return
    state=start;total=0;assert len(result['states'])==len(result['actions'])+1
    assert tuple(result['states'][0][k]for k in fields[i])==start
    for action,following in zip(result['actions'],result['states'][1:]):
        options={a:(n,c)for a,n,c in edges(i,state)};assert action in options
        state,c=options[action];total+=c;assert tuple(following[k]for k in fields[i])==state
    assert total==cost and goal(i,state)
def native(objective):
    q={'operation':'cognition.engineering.project.minimum-cost-planning','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'grant':{'memoryBytes':768<<20,'steps':3000000}}
    r=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(r.stdout.splitlines()[0])
wrapper='''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;)System.out.println(jsonval(@CLASS@.solve(val(new JSONObject(line)))));}}'''
reports=[]
for i,objective in enumerate(objectives):
    d=native(objective);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-minimum-cost-planning-source-proposed',json.dumps(candidate)[:2000]
    dest=out/str(i);dest.mkdir(exist_ok=True);(dest/'candidate.json').write_text(json.dumps(candidate,indent=2));assert candidate['independentOptimalityAndTransitionTraceValidated']and not candidate['contract']['originalAlgorithmSpecified']
    for f in candidate['generatedFiles']:
        path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    spec=importlib.util.spec_from_file_location('planning_generated'+str(i),dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    rows=[]
    for start in list(itertools.product(*(range(v+1)for v in limits[i])))+[tuple(v+1 for v in limits[i])]:
        data={'initial':dict(zip(fields[i],start))};actual=module.solve(data);check(i,start,actual);rows.append({'input':{'problem':data},'independentlyAuthoredOptimalStatusCost':expected(i,start),'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):
        row['actualJava']=json.loads(line);start=tuple(row['input']['problem']['initial'][k]for k in fields[i]);check(i,start,row['actualJava']);assert row['actualJava']==row['actualPython']
    reports.append({'nativeContract':candidate['contract'],'actualIndependentCases':rows,'nativeProspectives':len(candidate['prospectiveEvaluation'])})
    print('actual native + Python + Java',i,len(rows),flush=True)
bad=objectives[0].replace('battery becomes battery plus 1 costs 2','battery becomes battery plus 1 costs -2');d=native(bad);assert d['ok'] and d['result']['complete']==False,d
report={'actualIndependentOriginalPlanningObjectives':len(reports),'actualOriginalSearchAlgorithmNotProvided':True,'actualNativeProspectiveCases':sum(r['nativeProspectives']for r in reports),'actualIndependentExternalStateSpaceCases':sum(len(r['actualIndependentCases'])for r in reports),'actualCompleteActionPathsAndStateTracesIndependentlyValidated':True,'actualNegativeCostRejected':True,'actualPythonAndJavaCompiledAndExecuted':True,'reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
