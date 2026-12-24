"""Actual arbitrary recursive relational inference from natural declarative rules.
No graph traversal implementation or source algorithm supplied.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,importlib.util,json,random,subprocess,sys
from collections import defaultdict,deque
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
objectives=[
 'Build a relational inference algorithm. Input relation links with start string, end string. Input relation assets with id string. Input relation flagged with id string. Derived relation reachable with from string, to string. Derived relation risky with id string. Derived relation safe with id string. Rule reachable(a,b) when links(a,b). Rule reachable(a,c) when reachable(a,b) and links(b,c). Rule risky(a) when reachable(a,b) and flagged(b). Rule risky(a) when flagged(a). Rule safe(a) when assets(a) and not risky(a). Return reachable, risky, safe.',
 'Build a relational inference algorithm. Input relation edges with from string, to string. Input relation permits with from string, to string. Input relation blocks with from string, to string. Derived relation odd with from string, to string. Derived relation even with from string, to string. Derived relation verified with from string, to string. Rule odd(a,b) when edges(a,b). Rule even(a,c) when odd(a,b) and edges(b,c). Rule odd(a,c) when even(a,b) and edges(b,c). Rule verified(a,b) when even(a,b) and permits(a,b) and not blocks(a,b). Return odd, even, verified.'
]
grant={'memoryBytes':768<<20,'steps':3000000}
def native(objective):
    q={'operation':'cognition.engineering.project.relational-fixed-point','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'grant':grant}
    r=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(r.stdout.splitlines()[0])
def canonical(result):
    out={}
    for k,rows in result.items():
        encoded=[json.dumps(r,sort_keys=True,separators=(',',':'))for r in rows];assert len(set(encoded))==len(encoded)
        out[k]=[json.loads(r)for r in sorted(encoded)]
    return out
def independent_risk(data):
    graph=defaultdict(set);nodes=set()
    for e in data['links']:graph[e['start']].add(e['end']);nodes.update((e['start'],e['end']))
    reach=set()
    for node in nodes:
        seen=set();todo=deque(graph[node])
        while todo:
            target=todo.popleft()
            if target not in seen:seen.add(target);todo.extend(graph[target])
        reach.update((node,target)for target in seen)
    flags={x['id']for x in data['flagged']};risk=flags|{a for a,b in reach if b in flags};safe={x['id']for x in data['assets']}-risk
    return canonical({'reachable':[{'from':a,'to':b}for a,b in reach],'risky':[{'id':i}for i in risk],'safe':[{'id':i}for i in safe]})
def independent_parity(data):
    graph=defaultdict(set);nodes=set()
    for e in data['edges']:graph[e['from']].add(e['to']);nodes.update((e['from'],e['to']))
    even=set();odd=set()
    for node in nodes:
        todo=deque((target,1)for target in graph[node]);seen=set()
        while todo:
            target,parity=todo.popleft()
            if (target,parity)not in seen:
                seen.add((target,parity));todo.extend((next,1-parity)for next in graph[target])
        for target,parity in seen:(odd if parity else even).add((node,target))
    permits={(r['from'],r['to'])for r in data['permits']};blocks={(r['from'],r['to'])for r in data['blocks']};verified=even&permits-blocks
    def rows(values):return [{'from':a,'to':b}for a,b in values]
    return canonical({'odd':rows(odd),'even':rows(even),'verified':rows(verified)})
def cases(i):
    rng=random.Random(92034+i);out=[]
    for n in range(7):
        nodes=[f'node-{x}'for x in range(6+n)];edges=[(nodes[j],nodes[j+1])for j in range(len(nodes)-1)]
        edges += [(rng.choice(nodes),rng.choice(nodes))for _ in range(n+3)]
        if n%2==0:edges.append(edges[0])
        if i==0:out.append({'links':[{'start':a,'end':b}for a,b in edges],'assets':[{'id':x}for x in nodes+['isolated']],'flagged':[{'id':nodes[-1]},{'id':'outside'}]if n%3 else[]})
        else:out.append({'edges':[{'from':a,'to':b}for a,b in edges],'permits':[{'from':a,'to':b}for a in nodes for b in nodes if rng.randrange(3)==0],'blocks':[{'from':a,'to':b}for a,b in edges[:3]]})
    if i==0:out.append({'links':[],'assets':[{'id':'one'},{'id':'two'}],'flagged':[{'id':'one'}]})
    else:out.append({'edges':[],'permits':[{'from':'a','to':'b'}],'blocks':[]})
    return out
wrapper='''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){Object out=@CLASS@.solve(val(new JSONObject(line)));System.out.println(jsonval(out));}}}'''
reports=[]
for i,objective in enumerate(objectives):
    d=native(objective);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-relational-fixed-point-source-proposed',json.dumps(candidate)[:2000]
    dest=out/str(i);dest.mkdir(exist_ok=True);(dest/'candidate.json').write_text(json.dumps(candidate,indent=2));assert candidate['originalJoinBindingsAndStrataInferred']and not candidate['contract']['originalAlgorithmSpecified']
    print('native inferred rules',i,len(candidate['contract']['semantics']['rules']),candidate['contract']['semantics']['strata'],flush=True)
    for f in candidate['generatedFiles']:
        path=dest/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    subprocess.run([sys.executable,'-m','py_compile',dest/'source_program.py'],check=True)
    spec=importlib.util.spec_from_file_location('relational_generated'+str(i),dest/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    rows=[]
    for x in cases(i):
        want=(independent_risk if i==0 else independent_parity)(x);actual=canonical(module.solve(x));assert actual==want,(actual,want);rows.append({'input':{'problem':x},'independentlyAuthoredGraphOracleExpected':want,'actualPython':actual})
    src=next(dest.glob('SourceProgram*.java'));test=dest/'Independent.java';test.write_text(wrapper.replace('@CLASS@',src.stem))
    subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=dest)
    run=subprocess.run([java,'-cp',str(dest)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
    for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actualJava']=canonical(json.loads(line));assert row['actualJava']==row['independentlyAuthoredGraphOracleExpected']
    reports.append({'nativeContract':candidate['contract'],'actualIndependentCases':rows,'nativeProspectives':len(candidate['prospectiveEvaluation']),'recursiveAlgorithmOptimization':candidate.get('recursiveAlgorithmOptimization')})
bad='Build a relational inference algorithm. Input relation nodes with id string. Derived relation left with id string. Derived relation right with id string. Rule left(a) when nodes(a) and not right(a). Rule right(a) when nodes(a) and not left(a). Return left, right.'
d=native(bad);assert d['ok'] and d['result']['complete']==False,d
report={'actualIndependentOriginalRecursiveObjectives':len(reports),'actualOriginalAlgorithmNotProvided':True,'actualNativeProspectiveCases':sum(r['nativeProspectives']for r in reports),'actualIndependentExternalGraphCases':sum(len(r['actualIndependentCases'])for r in reports),'actualSafeNegationStratification':True,'actualMutuallyRecursivePositiveRelations':True,'actualNegativeCycleRejected':True,'actualPythonAndJavaCompiledAndExecuted':True,'reports':reports,'externalEffectsAuthorized':False}
optimizations=[r['recursiveAlgorithmOptimization']for r in reports if r['recursiveAlgorithmOptimization']is not None]
if optimizations:
    assert all(r['selected'] and r['allOriginalContractCasesMatched'] and r['optimizedNativeSteps']<r['baselineNativeSteps']for r in optimizations)
    report.update(actualAutomaticSemiNaiveSelected=True,actualOptimizationProofs=optimizations,nativeBaselineSteps=sum(r['baselineNativeSteps']for r in optimizations),nativeOptimizedSteps=sum(r['optimizedNativeSteps']for r in optimizations))
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
