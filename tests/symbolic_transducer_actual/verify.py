"""Actual symbolic stateful algorithm invention from unfamiliar source execution.
No target update expressions or transition rules provided to the synthesizer.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,importlib.util,json,random,subprocess,sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
here=Path(__file__).resolve().parent
def load(path,name):
    spec=importlib.util.spec_from_file_location(name,path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);return module
source=(here/'reference_register_workflow.py').read_text();reference=load(here/'reference_register_workflow.py','original_reference')
(out/'original-python-source.py').write_text(source)
grant={'memoryBytes':768<<20,'steps':100000}
def native(q):
    run=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(run.stdout.splitlines()[0])
bound=native({'operation':'cognition.engineering.python.import','source':source,'entry':'run_workflow','grant':grant});assert bound['ok'],bound.get('error')
imported=bound['result'];assert imported['sourceSemanticLoweringPerformed'] and imported['binding']['sourceAstDerivedFromOriginalBytes'];(out/'imported-native-source.json').write_text(json.dumps(imported,indent=2))
# Independent reference implementation used to verify both imported original
# behavior and the synthesized dynamic algorithm on unfamiliar values.
def independent(initial,events):
    before=dict(initial);trace=[]
    for e in events:
        k=e['kind'];a=e['amount'];limit=e['limit'];after=dict(before);after['version']+=1
        if k=='reset':
            after.update(balance=a,peak=a,floor=a,accepted=0,rejected=0,streak=0,last_ok=True)
        else:
            passed=(k!='debit'or 0<=a<=before['balance'])and(k!='limited'or before['balance']+a<=limit)
            after['last_ok']=passed
            if passed:
                after['accepted']+=1;after['streak']+=1
                after['balance']+=(-a if k in ('debit','fee')else a)
                if k=='credit':after['peak']=max(before['peak'],after['balance'])
                if k=='fee':after['floor']=min(before['floor'],after['balance'])
            else:
                after['rejected']+=1;after['streak']=0
        trace.append(after);before=after
    return trace
def initial(b=8,p=10,f=-3,a=0,r=0,s=0,v=0,ok=True):return {'balance':b,'peak':p,'floor':f,'accepted':a,'rejected':r,'streak':s,'version':v,'last_ok':ok}
def event(k,a,limit=15):return {'kind':k,'amount':a,'limit':limit}
seed=[
 {'initial':initial(),'events':[event('credit',4),event('debit',3),event('limited',8,20),event('debit',-1),event('fee',9),event('reset',4),event('limited',40,8)]},
 {'initial':initial(-3,4,-7,8,2,4,9,False),'events':[event('debit',1),event('credit',13),event('fee',5),event('limited',2,14),event('reset',-4),event('debit',0),event('credit',-2)]},
 {'initial':initial(21,9,0,2,7,3,29,True),'events':[event('credit',5),event('limited',-7,1),event('fee',-4),event('debit',8),event('limited',1,30),event('reset',9),event('fee',6)]},
 {'initial':initial(0,0,0,0,0,0,-1,False),'events':[event('credit',0),event('debit',0),event('limited',0,0),event('fee',0),event('reset',0)]}
]
observations=[]
for x in seed:
    want=independent(x['initial'],x['events']);assert reference.run_workflow(x['initial'],x['events'])==want
    observations.append({'input':x,'expected':want})
objective='Infer the original executable transaction-register update algorithm from actual observable dynamic source traces, then independently implement it.'
q={'operation':'cognition.engineering.mechanism.symbolic-transducer','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'sourceProgram':imported['program'],'observations':observations,'trainingTraces':10,'validationTraces':16,'grant':grant}
print('Actual dynamic original executable imported; synthesizing multi-register transitions.',flush=True)
d=native(q);(out/'native-result.json').write_text(json.dumps(d,indent=2));assert d['ok'],d.get('error');candidate=d['result'];(out/'candidate.json').write_text(json.dumps(candidate,indent=2));assert candidate['state']=='native-symbolic-transducer-source-proposed',json.dumps(candidate)[:2000]
updates=candidate['inferredRegisterUpdates'];assert len(updates)==5*8 and len(candidate['prospectiveEvaluation'])>=8
assert not candidate['originalSourceTransitionExpressionsReadForInvention'] and not candidate['constantOutputReplayUsed'];assert any(u['expression']['op']=='if'for u in updates)and any(u['expression']['op']=='integer'for u in updates)
print('inferred',len(updates),'register updates, source queries',candidate['sourceBehaviorQueries'],'counterexamples',len(candidate['counterexamples']),flush=True)
for f in candidate['generatedFiles']:
    path=out/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
subprocess.run([sys.executable,'-m','py_compile',out/'source_program.py'],check=True);module=load(out/'source_program.py','synthesized_registers')
rng=random.Random(826713);modes=['credit','debit','limited','fee','reset'];fresh=[]
for n in range(100):
    b,p,f,a,r,st,v=(rng.randint(-1000,1000)for _ in range(7));x={'initial':initial(b,p,f,a,r,st,v,bool(n%2)),'events':[event(rng.choice(modes),rng.randint(-2500,2500),rng.randint(-3000,3000))for _ in range(rng.randrange(1,100))]};fresh.append(x)
rows=[]
for x in fresh:
    expected=independent(x['initial'],x['events']);assert reference.run_workflow(x['initial'],x['events'])==expected;actual=module.solve(x);assert actual==expected,(x,actual,expected);rows.append({'input':x,'independentlyAuthoredReferenceExpected':expected,'actualGeneratedPython':actual})
try:module.solve({'initial':initial(),'events':[event('unobserved-action',1)]});raise AssertionError('unobserved category silently accepted')
except ValueError:pass
src=next(out.glob('SourceProgram*.java'));test=out/'Independent.java';test.write_text('''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){Object out=@CLASS@.solve(val(new JSONObject(line)));System.out.println(jsonval(out));}}}'''.replace('@CLASS@',src.stem))
subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=out)
run=subprocess.run([java,'-cp',str(out)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actualGeneratedJava']=json.loads(line);assert row['actualGeneratedJava']==row['independentlyAuthoredReferenceExpected']
report={'originalObjective':objective,'originalPythonSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'actualOriginalSourceImportedByNativeCompiler':True,'actualInferredDynamicRegisterUpdates':len(updates),'actualDistinctActionBranches':5,'actualSourceBehaviorQueries':candidate['sourceBehaviorQueries'],'actualNativeGeneratedHoldoutTraces':len(candidate['prospectiveEvaluation']),'actualCounterexampleRefinements':len(candidate['counterexamples']),'actualExternallyGeneratedIndependentLongTraces':len(rows),'actualTotalIndependentTransitionSteps':sum(len(row['input']['events'])for row in rows),'actualGeneratedPythonAndJavaCompiledAndExecuted':True,'actualUnobservedActionRejected':True,'inferredRegisterUpdates':updates,'independentCases':rows,'unboundedEquivalenceProven':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
