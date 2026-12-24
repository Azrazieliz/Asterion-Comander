"""Independently constructed disparate source mechanisms cooperatively solve
new engineering state objectives with heterogeneous typed action interfaces.
No source transition implementation or plan algorithm supplied to composer.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,importlib.util,json,random,subprocess,sys
from collections import deque
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
originals=[
('supply acquisition','Build a declarative stateful optimization algorithm. State fields inventory, budget, progress. Event fields price, limit. Choose buy integer from 0 to 4. Require buy times price at most budget and buy at most limit. Maximize buy. Next inventory equals inventory plus buy. Next budget equals budget minus buy times price. Next progress equals progress. If no feasible decision preserve state. Return state after each event.'),
('product assembly','Build a declarative stateful optimization algorithm. State fields inventory, budget, progress. Event fields demand, revenue. Choose process integer from 0 to 3. Require process at most inventory and process at most demand. Maximize process. Next inventory equals inventory minus process. Next budget equals budget plus process times revenue. Next progress equals progress plus process. If no feasible decision preserve state. Return state after each event.')]
objectives=[('Build a shortest multi-skill planner from supply acquisition and product assembly. Goal progress at least 5 and budget at least 3. Within 4 actions.',lambda s:s['progress']>=5 and s['budget']>=3),('Build a shortest multi-skill planner from supply acquisition and product assembly. Goal inventory at least 4 and budget at least 10 and progress at least 3. Within 4 actions.',lambda s:s['inventory']>=4 and s['budget']>=10 and s['progress']>=3)]
def native(operation,objective,**extra):
    q={'operation':operation,'objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'grant':{'memoryBytes':768<<20,'steps':3000000},**extra}
    r=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(r.stdout.splitlines()[0])
def initial(inventory,budget,progress=0):return {'inventory':inventory,'budget':budget,'progress':progress}
def step(state,skill,event):
    inv,budget,progress=(state[k]for k in ('inventory','budget','progress'))
    if skill=='supply_acquisition':
        candidates=[x for x in range(5)if x*event['price']<=budget and x<=event['limit']]
        if not candidates:return state
        x=max(candidates);return initial(inv+x,budget-x*event['price'],progress)
    if skill=='product_assembly':
        candidates=[x for x in range(4)if x<=inv and x<=event['demand']]
        if not candidates:return state
        x=max(candidates);return initial(inv-x,budget+x*event['revenue'],progress+x)
    raise AssertionError(skill)
def independent(start,available,goal,horizon=4):
    actions=[(skill,index,event)for skill,values in available.items()for index,event in enumerate(values)]
    if len(actions)>16:return 'invalid',None
    q=deque([(start,0)]);seen={json.dumps(start,sort_keys=True)};hit=False
    while q:
        state,d=q.popleft()
        if goal(state):return 'planned',d
        if d==horizon:hit=True;continue
        for skill,index,event in actions:
            n=step(state,skill,event);key=json.dumps(n,sort_keys=True)
            if key not in seen:seen.add(key);q.append((n,d+1))
    return ('horizon_exhausted' if hit else 'unreachable'),None
def check(start,available,goal,result):
    want=independent(start,available,goal);assert (result['status'],result['cost'])==want,(start,available,result,want)
    if want[0]!='planned':assert result['actions']==result['states']==[];return
    state=start;assert result['states'][0]==state and len(result['states'])==len(result['actions'])+1==want[1]+1
    for a,n in zip(result['actions'],result['states'][1:]):
        skill=a['skill'];index=a['actionIndex'];assert skill in available and 0<=index<len(available[skill]);state=step(state,skill,available[skill][index]);assert state==n
    assert goal(state)
def files(candidate,dest):
    dest.mkdir(exist_ok=True);(dest/'candidate.json').write_text(json.dumps(candidate,indent=2))
    for f in candidate['generatedFiles']:
        path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    spec=importlib.util.spec_from_file_location('generated_'+dest.name,dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);return module
projects=[];source_reports=[]
for i,(label,original) in enumerate(originals):
    d=native('cognition.engineering.project.declarative-transition',original);assert d['ok'],d;candidate=d['result'];assert candidate['complete'] and not candidate['contract']['originalAlgorithmSpecified']
    module=files(candidate,out/f'source-{i}');skill=label.replace(' ','_');state=initial(2,10,1)
    events=[{'price':2,'limit':3},{'price':1,'limit':4}]if i==0 else[{'demand':3,'revenue':2},{'demand':2,'revenue':4}]
    expected=[];current=state
    for event in events:current=step(current,skill,event);expected.append(current)
    assert module.solve({'initial':state,'events':events})==expected
    source_reports.append({'label':label,'nativeProgramDigest':candidate['mechanismDigest'],'actualIndependentOriginalSourceTransitionTrace':expected})
    projects.append({'label':label,'candidate':candidate})
wrapper='''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;)System.out.println(jsonval(@CLASS@.solve(val(new JSONObject(line)))));}}'''
reports=[]
for i,(original,goal) in enumerate(objectives):
    d=native('cognition.engineering.project.multi-skill-goal-planning',original,projects=projects);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-multi-skill-goal-planning-source-proposed',json.dumps(candidate)[:2000]
    assert candidate['sourceSkillInterfacesIndependentlyDerived']and candidate['exactPriorSkillProgramsLinked']and candidate['differentActionSchemasPreserved']
    dest=out/f'plan-{i}';module=files(candidate,dest)
    base={'supply_acquisition':[{'price':2,'limit':3},{'price':1,'limit':4}],'product_assembly':[{'demand':3,'revenue':2},{'demand':2,'revenue':4}]}
    cases=[(initial(0,10),base),(initial(2,8),base),(initial(0,10),{'supply_acquisition':[],'product_assembly':base['product_assembly']}),(initial(0,10),{'supply_acquisition':base['supply_acquisition'],'product_assembly':[]}),(initial(0,10),{'supply_acquisition':[],'product_assembly':[]})]
    rng=random.Random(8220+i)
    for _ in range(32):
        state=initial(rng.randint(0,4),rng.randint(0,14),rng.randint(0,3));available={'supply_acquisition':[{'price':rng.randint(1,5),'limit':rng.randint(0,4)}for _ in range(rng.randint(0,3))],'product_assembly':[{'demand':rng.randint(0,3),'revenue':rng.randint(0,5)}for _ in range(rng.randint(0,3))]};cases.append((state,available))
    rows=[]
    for state,available in cases:
        data={'initial':state,'available':available};actual=module.solve(data);check(state,available,goal,actual);rows.append({'input':{'problem':data},'independentlyAuthoredOptimalStatusCost':independent(state,available,goal),'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):
        row['actualJava']=json.loads(line);data=row['input']['problem'];check(data['initial'],data['available'],goal,row['actualJava']);assert row['actualJava']==row['actualPython']
    assert any(len({a['skill']for a in row['actualPython']['actions']})==2 for row in rows),'No independently validated cross-skill plan'
    reports.append({'nativeContract':candidate['contract'],'actualIndependentCases':rows,'nativeProspectives':len(candidate['prospectiveEvaluation'])})
    print('actual multi-skill native + Python + Java',i,len(rows),flush=True)
d=native('cognition.engineering.project.multi-skill-goal-planning','Build a shortest multi-skill planner from supply acquisition and product assembly. Goal unknown_field at least 1. Within 4 actions.',projects=projects);assert d['ok'] and d['result']['complete']==False,d
report={'actualIndependentlyConstructedSourceSkills':len(projects),'actualIndependentNewMultiSkillGoals':len(reports),'actualOriginalSearchAlgorithmAndSkillTransitionImplementationsNotProvided':True,'actualNativeProspectiveCases':sum(r['nativeProspectives']for r in reports),'actualIndependentFreshEngineeringCases':sum(len(r['actualIndependentCases'])for r in reports),'actualCompleteCrossSkillActionPathsAndStateTracesValidated':True,'actualHeterogeneousEventTypesPreserved':True,'actualInvalidUnavailableGoalRejected':True,'actualPythonAndJavaCompiledAndExecuted':True,'sourceSkillReports':source_reports,'reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
