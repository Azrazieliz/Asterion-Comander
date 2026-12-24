"""Plan new objectives over retained learned dynamic source; external original
reference semantics never passed to planner. Actual Python and compiled Java.
Usage: verify.py KERNEL PRIOR_LEARNED_CANDIDATE OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,importlib.util,json,random,subprocess,sys
from collections import deque
from pathlib import Path
kernel,prior_path,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:7]);out.mkdir(parents=True,exist_ok=True)
prior=json.loads(prior_path.read_text())
reference_path=Path(__file__).resolve().parents[1]/'symbolic_transducer_actual/reference_register_workflow.py'
spec=importlib.util.spec_from_file_location('external_reference',reference_path);reference=importlib.util.module_from_spec(spec);spec.loader.exec_module(reference)
objectives=[('Build a shortest state planner from learned register workflow. Goal balance at least 8 and streak at least 2. Within 4 actions.',lambda s:s['balance']>=8 and s['streak']>=2),('Build a shortest state planner from learned register workflow. Goal floor at most -5 and accepted at least 2 and peak at least 4. Within 4 actions.',lambda s:s['floor']<=-5 and s['accepted']>=2 and s['peak']>=4)]
def initial(b):return {'balance':b,'peak':b,'floor':b,'accepted':0,'rejected':0,'streak':0,'version':0,'last_ok':True}
def event(kind,amount,limit=20):return {'kind':kind,'amount':amount,'limit':limit}
alphabet={'credit','debit','fee','limited','reset'}
def independent(start,actions,goal,horizon=4):
    if len(actions)>16 or any(a['kind']not in alphabet for a in actions):return 'invalid',None
    q=deque([(start,0)]);seen={json.dumps(start,sort_keys=True)};hit=False
    while q:
        state,d=q.popleft()
        if goal(state):return 'planned',d
        if d==horizon:hit=True;continue
        for a in actions:
            n=reference.step(state,a);key=json.dumps(n,sort_keys=True)
            if key not in seen:seen.add(key);q.append((n,d+1))
    return ('horizon_exhausted' if hit else 'unreachable'),None
def check(start,actions,goal,result):
    want=independent(start,actions,goal);assert (result['status'],result['cost'])==want,(start,actions,result,want)
    if want[0]!='planned':assert result['actions']==result['states']==[];return
    state=start;assert result['states'][0]==state and len(result['states'])==len(result['actions'])+1==want[1]+1
    for a,n in zip(result['actions'],result['states'][1:]):assert a in actions;state=reference.step(state,a);assert state==n
    assert goal(state)
def native(original):
    q={'operation':'cognition.engineering.project.learned-state-goal-planning','objective':original,'sourceRoot':'utterance:'+hashlib.sha256(original.encode()).hexdigest(),'projects':[{'label':'learned register workflow','candidate':prior}],'grant':{'memoryBytes':768<<20,'steps':3000000}}
    r=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(r.stdout.splitlines()[0])
wrapper='''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;)System.out.println(jsonval(@CLASS@.solve(val(new JSONObject(line)))));}}'''
reports=[]
for i,(original,goal) in enumerate(objectives):
    d=native(original);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-learned-state-goal-planning-source-proposed',json.dumps(candidate)[:2000]
    assert candidate['exactLearnedTransitionSourceLinked'] and candidate['independentSourceExecutionShortestPathValidated']
    dest=out/str(i);dest.mkdir(exist_ok=True);(dest/'candidate.json').write_text(json.dumps(candidate,indent=2))
    for f in candidate['generatedFiles']:
        path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    spec=importlib.util.spec_from_file_location('planning_generated'+str(i),dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    rows=[];rng=random.Random(8220+i)
    cases=[(initial(0),[event('credit',3),event('credit',5),event('fee',10)]),(initial(-4),[event('credit',3),event('credit',5),event('fee',10)]),(initial(0),[event('credit',1)]),(initial(10),[]),(initial(0),[event('unknown',1)])]
    for _ in range(32):
        state=initial(rng.randint(-8,8));actions=[event(rng.choice(sorted(alphabet)),rng.randint(-5,12),rng.randint(-6,18))for _ in range(rng.randint(1,4))];cases.append((state,actions))
    for state,actions in cases:
        data={'initial':state,'actions':actions};actual=module.solve(data);check(state,actions,goal,actual);rows.append({'input':{'problem':data},'independentlyAuthoredOriginalSourceOptimalStatusCost':independent(state,actions,goal),'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):
        row['actualJava']=json.loads(line);data=row['input']['problem'];check(data['initial'],data['actions'],goal,row['actualJava']);assert row['actualJava']==row['actualPython']
    reports.append({'nativeContract':candidate['contract'],'actualIndependentCases':rows,'nativeProspectives':len(candidate['prospectiveEvaluation'])})
    print('actual learned dynamic source + Python + Java',i,len(rows),flush=True)
d=native('Build a shortest state planner from learned register workflow. Goal unavailable_field at least 1. Within 4 actions.');assert d['ok'] and d['result']['complete']==False,d
report={'actualIndependentNewDynamicStateGoals':len(reports),'actualOriginalSearchAlgorithmAndHiddenSourceImplementationNotProvided':True,'actualNativeProspectiveCases':sum(r['nativeProspectives']for r in reports),'actualIndependentOriginalSourceFreshDynamicCases':sum(len(r['actualIndependentCases'])for r in reports),'actualCompleteParameterizedActionPathsAndStateTracesValidated':True,'actualInvalidUnavailableGoalRejected':True,'actualPythonAndJavaCompiledAndExecuted':True,'reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
