"""Reuse learned executable interaction skill for shortest new multi-step goals.
Original hidden source model never provided to planner; independent fixture
transition semantics used only by external evaluation.
Usage: verify.py KERNEL PRIOR_LEARNED_CANDIDATE OUTDIR JAVAC JAVA JSON_JAR
"""
import copy,hashlib,importlib.util,json,random,subprocess,sys
from collections import deque
from pathlib import Path
kernel,prior_path,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:7]);out.mkdir(parents=True,exist_ok=True)
prior=json.loads(prior_path.read_text())
reference_path=Path(__file__).resolve().parents[1]/'active_automaton_actual/reference_sync.py'
spec=importlib.util.spec_from_file_location('original_independent_reference',reference_path);reference=importlib.util.module_from_spec(spec);spec.loader.exec_module(reference)
alphabet=['close','connect','disconnect','edit','failure','remote_change','resolve_local','resolve_remote','success','sync']
goals=[(['edited','uploading','completed'],{'conflict','closed','offline'}),(['completed','connected'],{'closed','offline'}),(['completed','connected'],{'closed','offline','pending','retry'})]
def objective(goal,avoid):return 'Build a shortest action planner from learned protocol. Observe '+' then '.join(goal)+'. Avoid '+', '.join(sorted(avoid))+'.'
def native(original,model):
    q={'operation':'cognition.engineering.project.protocol-goal-planning','objective':original,'sourceRoot':'utterance:'+hashlib.sha256(original.encode()).hexdigest(),'projects':[{'label':'learned protocol','candidate':model}],'grant':{'memoryBytes':768<<20,'steps':3000000}}
    r=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(r.stdout.splitlines()[0])
def initial(history):
    state='idle'
    for action in history:
        if action not in alphabet:return None
        state=reference.transition(state,action)['next']
    return state
def independent_distance(history,goal,avoid):
    state=initial(history)
    if state is None:return 'invalid',None
    q=deque([(state,0,0)]);seen={(state,0)}
    while q:
        s,p,d=q.popleft()
        if p==len(goal):return 'planned',d
        for a in alphabet:
            r=reference.transition(s,a);o=r['observation']
            if o in avoid:continue
            nxt=(r['next'],p+(o==goal[p]))
            if nxt not in seen:seen.add(nxt);q.append((*nxt,d+1))
    return 'unreachable',None
def check(history,goal,avoid,result):
    status,cost=independent_distance(history,goal,avoid);assert (result['status'],result['cost'])==(status,cost),(history,result,status,cost)
    if status!='planned':assert result['actions']==result['observations']==[];return
    state=initial(history);progress=0;assert len(result['actions'])==len(result['observations'])==cost
    for a,o in zip(result['actions'],result['observations']):
        assert a in alphabet;change=reference.transition(state,a);assert change['observation']==o and o not in avoid
        state=change['next'];progress+=progress<len(goal) and o==goal[progress]
    assert progress==len(goal)
wrapper='''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;)System.out.println(jsonval(@CLASS@.solve(val(new JSONObject(line)))));}}'''
reports=[]
for i,(goal,avoid)in enumerate(goals):
    d=native(objective(goal,avoid),prior);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-protocol-goal-planning-source-proposed',json.dumps(candidate)[:2000]
    assert candidate['learnedSourceTopologyReconstructedExact'] and candidate['allLearnedStatePlansIndependentlyQualified'] and not candidate['actualOriginalExternalActionsExecuted']
    dest=out/str(i);dest.mkdir(exist_ok=True);(dest/'candidate.json').write_text(json.dumps(candidate,indent=2))
    for f in candidate['generatedFiles']:
        path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    spec=importlib.util.spec_from_file_location('planning_generated'+str(i),dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    rows=[];rng=random.Random(8220+i);histories=[[],['unknown-action']]+[[rng.choice(alphabet)for _ in range(rng.randint(1,60))]for _ in range(80)]
    for history in histories:
        data={'history':history};actual=module.solve(data);check(history,goal,avoid,actual);rows.append({'input':{'problem':data},'independentlyAuthoredOriginalSourceOptimalStatusCost':independent_distance(history,goal,avoid),'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):
        row['actualJava']=json.loads(line);check(row['input']['problem']['history'],goal,avoid,row['actualJava']);assert row['actualJava']==row['actualPython']
    reports.append({'nativeContract':candidate['contract'],'actualIndependentCases':rows,'nativeProspectives':len(candidate['prospectiveEvaluation'])})
    print('actual learned policy + Python + Java',i,len(rows),flush=True)
d=native('Build a shortest action planner from learned protocol. Observe completed. Avoid completed.',prior);assert d['ok'] and d['result']['complete']==False,d
bad=copy.deepcopy(prior);bad['learnedTopology']['transitions'][0]['output']='tampered'
d=native(objective(*goals[0]),bad);assert not d['ok'],d
report={'actualIndependentNewProtocolGoals':len(reports),'actualOriginalSearchAlgorithmAndHiddenStatesNotProvided':True,'actualNativeProspectiveCases':sum(r['nativeProspectives']for r in reports),'actualIndependentOriginalSourceFreshHistories':sum(len(r['actualIndependentCases'])for r in reports),'actualCompleteActionPlansAndAvoidedObservationsValidated':True,'actualTamperedTopologyRejected':True,'actualConflictingGoalRejected':True,'actualPythonAndJavaCompiledAndExecuted':True,'reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
