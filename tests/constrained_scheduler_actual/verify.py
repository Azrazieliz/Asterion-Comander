"""Actual transfer of native scheduling construction to two role vocabularies.
Supply kernel and output directory, plus javac/java/json.jar for Java execution.
Independent event-boundary scheduling verification uses a time-slot oracle for
small data and checks actual interval feasibility and precedence independently.
"""
import copy, hashlib, importlib.util, json, subprocess, sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6])
out.mkdir(parents=True,exist_ok=True)
objectives=[
 ('Build a constrained scheduler. Activities use name for identity, effort for duration, needs for prerequisites, available for release, weight for priority, category for resource, units for demand. Workers use kind for identity, seats for capacity. Schedule prerequisites before dependents. Honor release times. Respect resource capacities. Prefer higher priority.',
  'activities','workers',{'identity':'name','duration':'effort','prerequisites':'needs','release':'available','priority':'weight','resource':'category','demand':'units'},{'identity':'kind','capacity':'seats'},True),
 ('Build a constrained scheduler. Transfers use uri for identity, ticks for duration, blocked_by for prerequisites, arrival for release, rank for priority, channel for resource, bandwidth for demand. Channels use key for identity, limit for capacity. Finish prerequisites before dependents. Respect release times. Honor resource capacities. Prefer lower priority.',
  'transfers','channels',{'identity':'uri','duration':'ticks','prerequisites':'blocked_by','release':'arrival','priority':'rank','resource':'channel','demand':'bandwidth'},{'identity':'key','capacity':'limit'},False)]
grant={'memoryBytes':768<<20,'transitions':16,'work':100000,'steps':100000}
def native(objective):
    q={'operation':'cognition.engineering.project.constrained-scheduler','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'grant':grant}
    proc=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    response=json.loads(proc.stdout.splitlines()[0]);assert response['ok'],response.get('error');candidate=response['result'];assert candidate['state']=='native-constrained-scheduler-source-proposed',json.dumps(candidate)[:3000];return candidate
def fixtures():
    j=lambda key,t,d,r,p,c,b:dict(identity=key,duration=t,prerequisites=d,release=r,priority=p,resource=c,demand=b)
    a=[j('import',7,[],1,12,'cpu',2),j('read',5,[],0,9,'disk',2),j('process',9,['import','read'],0,5,'cpu',3),j('thumbnail',4,['read'],3,18,'cpu',1),j('index',13,['read'],0,7,'disk',1),j('export',4,['process','index'],2,20,'cpu',2),j('monitor',8,[],2,5,'cpu',2),j('relay',6,[],2,9,'disk',1)]
    caps={'cpu':4,'disk':3}
    missing=copy.deepcopy(a);missing[2]['prerequisites']=['not_found']
    cycle=copy.deepcopy(a);cycle[0]['prerequisites']=['export']
    impossible=copy.deepcopy(a);impossible[3]['demand']=5
    duplicate=copy.deepcopy(a);duplicate[4]['identity']=duplicate[3]['identity']
    return [(a,caps),(list(reversed(a)),caps),(missing,caps),(cycle,caps),(impossible,caps),(duplicate,caps),([],caps)]
def oracle(jobs,caps,higher):
    ids=[j['identity']for j in jobs]
    if len(set(ids))!=len(ids) or any(j['demand']>caps.get(j['resource'],0) or j['demand']<=0 or j['duration']<=0 or j['release']<0 or any(d not in ids for d in j['prerequisites']) for j in jobs):return {'state':'invalid','schedule':[],'unscheduled':ids}
    timeline={k:{} for k in caps};ends={};result=[]
    while True:
        candidates=[j for j in jobs if j['identity']not in ends and all(dep in ends for dep in j['prerequisites'])]
        if not candidates:break
        j=(max if higher else min)(candidates,key=lambda x:x['priority']);resource=j['resource'];start=max([j['release']]+[ends[x]for x in j['prerequisites']]);duration=j['duration'];demand=j['demand'];used=timeline[resource]
        while any(used.get(t,0)+demand>caps[resource]for t in range(start,start+duration)):start+=1
        for t in range(start,start+duration):used[t]=used.get(t,0)+demand
        ends[j['identity']]=start+duration;result.append({'id':j['identity'],'resource':resource,'demand':demand,'start':start,'end':start+duration})
    unscheduled=[i for i in ids if i not in ends]
    return {'state':'cycle' if unscheduled else 'scheduled','schedule':result,'unscheduled':unscheduled}
def invariant(jobs,caps,answer):
    index={j['identity']:j for j in jobs};placed={p['id']:p for p in answer['schedule']};assert len(placed)==len(answer['schedule'])
    for p in answer['schedule']:
        j=index[p['id']];assert p['start']>=j['release'] and p['end']-p['start']==j['duration'] and p['resource']==j['resource'] and p['demand']==j['demand']
        for d in j['prerequisites']:assert placed[d]['end']<=p['start']
        intervals=[q for q in answer['schedule']if q['resource']==p['resource']and q['start']<=p['start']<q['end']];assert sum(q['demand']for q in intervals)<=caps[p['resource']]
wrapper='''import org.json.*;import java.util.*;import java.io.*;public class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){Object out=@CLASS@.solve(val(new JSONObject(line)));System.out.println(jsonval(out));}}}'''
reports=[]
for i,(objective,collection,resources,roles,rr,higher)in enumerate(objectives):
    dest=out/str(i);dest.mkdir(exist_ok=True);cand=native(objective);(dest/'candidate.json').write_text(json.dumps(cand,indent=2));assert cand['contract']['jobRoles']==roles and cand['contract']['resourceRoles']==rr
    for f in cand['generatedFiles']:
        path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    subprocess.run([sys.executable,'-m','py_compile',dest/'source_program.py'],check=True)
    spec=importlib.util.spec_from_file_location('generated'+str(i),dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    rows=[]
    for jobs,caps in fixtures():
        data={collection:[{roles[k]:v for k,v in j.items()}for j in jobs],resources:[{rr['identity']:k,rr['capacity']:v}for k,v in caps.items()]}
        want=oracle(jobs,caps,higher);actual=module.solve(data);assert actual==want,(actual,want);invariant(jobs,caps,actual);rows.append({'input':{'problem':data},'independentlyAuthoredTimeSlotExpected':want,'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
    for row,text in zip(rows,run.stdout.splitlines(),strict=True):row['actualJava']=json.loads(text);assert row['actualJava']==row['independentlyAuthoredTimeSlotExpected']
    reports.append({'originalObjective':objective,'nativeContract':cand['contract'],'programDigest':cand['mechanismDigest'],'actualCases':rows,'nativeProspectives':len(cand['prospectiveEvaluation'])})
report={'actualIndependentOriginalObjectives':len(reports),'actualPythonSourceCompiledAndExecuted':True,'actualJavaCompiledAndExecuted':True,'actualIndependentTimeSlotOracleCases':sum(len(x['actualCases'])for x in reports),'actualIntervalAndPrecedenceInvariantsMatched':True,'nativeRoleTransferAcrossDifferentApplicationVocabulary':True,'reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
