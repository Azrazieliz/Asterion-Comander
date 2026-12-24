"""Actual active invention of an unfamiliar executable's interaction topology.
The exact independent Python source is imported by native RustPython and
queried as an executable. A separately authored branch implementation is the
behavior oracle; the learner receives no state labels or transition records.
Usage: verify.py KERNEL OUTDIR JAVAC JAVA JSON_JAR
"""
import hashlib,importlib.util,json,random,subprocess,sys
from pathlib import Path
kernel,out,javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[1:6]);out.mkdir(parents=True,exist_ok=True)
here=Path(__file__).resolve().parent
def load(path,name):
    spec=importlib.util.spec_from_file_location(name,path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);return module
reference=load(here/'reference_sync.py','independent_reference');original=load(here/'reference_sync_compact.py','original_executable')
source=(here/'reference_sync_compact.py').read_text();(out/'original-python-source.py').write_text(source)
grant={'memoryBytes':768<<20,'steps':100000}
def native(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
imported=native({'operation':'cognition.engineering.python.import','source':source,'entry':'run_protocol','grant':grant});assert imported['ok'],imported.get('error');bound=imported['result'];assert bound['sourceSemanticLoweringPerformed'] and bound['binding']['sourceAstDerivedFromOriginalBytes']
(out/'imported-native-source.json').write_text(json.dumps(bound,indent=2));program=bound['program']
alphabet=['connect','disconnect','edit','remote_change','sync','success','failure','resolve_local','resolve_remote','close']
seeds=[[],['connect','edit','sync','success'],['disconnect','connect','sync'],['edit','connect','sync'],['connect','edit','remote_change','resolve_local','sync','failure','sync','success'],['connect','remote_change','failure','connect','sync'],['connect','edit','remote_change','resolve_remote','success','close','connect']]
assert set(v for word in seeds for v in word)==set(alphabet)
observations=[]
for word in seeds:
    expected=reference.run_protocol(word);assert original.run_protocol(word)==expected;observations.append({'input':{'actions':word},'expected':expected})
objective='Infer and implement the executable interaction protocol of this unfamiliar original synchronization source from its observable behavior.'
q={'operation':'cognition.engineering.mechanism.active-automaton','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'sourceProgram':program,'observations':observations,'queryBudget':3500,'maxStates':24,'maxWordLength':64,'validationWalks':64,'grant':grant}
print('Actual owned source imported; starting active membership experiments.',flush=True)
d=native(q);(out/'native-result.json').write_text(json.dumps(d,indent=2));assert d['ok'],d.get('error');candidate=d['result'];(out/'candidate.json').write_text(json.dumps(candidate,indent=2));assert candidate['state']=='native-active-automaton-source-proposed',json.dumps(candidate)[:2000]
topology=candidate['learnedTopology']
print('learned states',len(topology['states']),'queries',candidate['sourceMembershipQueries'],'counterexamples',len(candidate['counterexamples']),flush=True)
assert 7<=len(topology['states'])<=11 and len(topology['transitions'])==len(topology['states'])*len(alphabet)
assert candidate['generatedHoldoutTraceCount']>=8 and candidate['counterexamples'], 'hidden-state discrimination should require actual counterexample refinement'
assert not candidate['originalSourceStateDefinitionsReadForTopology'] and not candidate['unboundedEquivalenceProven'] and not candidate['externalEffectsAuthorized']
for f in candidate['generatedFiles']:
    path=out/f['path'];path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
subprocess.run([sys.executable,'-m','py_compile',out/'source_program.py'],check=True);module=load(out/'source_program.py','synthesized_protocol')
# Independently authored scenarios and fresh, externally generated long walks.
# This is not the learner's own deterministic generated validation set.
rng=random.Random(920137)
fresh=[['disconnect','edit','connect','sync','failure','connect','sync','success'],
       ['connect','remote_change','failure','sync','edit','resolve_local','sync','success','close'],
       ['connect','edit','remote_change','resolve_remote','disconnect','connect','sync','success'],
       ['edit','disconnect','remote_change','connect','sync','failure','disconnect','connect','sync'],
       ['close','connect','edit','sync','disconnect','connect','sync','success','remote_change','success']]
fresh += [[rng.choice(alphabet) for _ in range(rng.randrange(1,120))]for _ in range(120)]
fresh=[x for x in fresh if x not in seeds]
rows=[]
for word in fresh:
    expected=reference.run_protocol(word);assert original.run_protocol(word)==expected;actual=module.solve({'actions':word});assert actual==expected,(word,actual,expected)
    rows.append({'input':{'actions':word},'independentlyAuthoredReferenceExpected':expected,'actualGeneratedPython':actual})
try:module.solve({'actions':['never-observed-action']});raise AssertionError('unobserved input action silently accepted')
except ValueError:pass
src=next(out.glob('SourceProgram*.java'));test=out/'Independent.java';test.write_text('''import org.json.*;import java.util.*;import java.io.*;public final class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){Object out=@CLASS@.solve(val(new JSONObject(line)));System.out.println(jsonval(out));}}}'''.replace('@CLASS@',src.stem))
subprocess.run([javac,'--release','17','-cp',jar,src,test],check=True,cwd=out)
run=subprocess.run([java,'-cp',str(out)+':'+str(jar),'Independent'],input=''.join(json.dumps(r['input'])+'\n'for r in rows),text=True,capture_output=True,check=True)
for row,line in zip(rows,run.stdout.splitlines(),strict=True):row['actualGeneratedJava']=json.loads(line);assert row['actualGeneratedJava']==row['independentlyAuthoredReferenceExpected']
# An actual noncausal pure source cannot be represented as a prefix-observable
# protocol and must be rejected, even though its outputs have the right length.
inp={'op':'input','path':'/actions'}
noncausal={'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':{'op':'map','value':inp,'itemName':'a','indexName':'i','body':{'op':'at','value':inp,'key':{'op':'integer','operator':'sub','args':[{'op':'length','value':inp},{'op':'const','value':1}]}}}}
negative=native({'operation':'cognition.engineering.mechanism.active-automaton','objective':'Infer observable workflow','sourceRoot':'utterance:'+'1'*64,'sourceProgram':noncausal,'observations':[{'input':{'actions':['A']},'expected':['A']},{'input':{'actions':['A','B']},'expected':['B','B']}],'grant':grant})
assert not negative['ok'] and 'prefix causal' in str(negative['error']),negative
report={'originalObjective':objective,'originalPythonSourceSha256':hashlib.sha256(source.encode()).hexdigest(),'originalSourceImportedByNativeCompiler':True,'actualNativeSourceProgramDigest':candidate['sourceProgramDigest'],'learnedProgramDigest':candidate['mechanismDigest'],'actualLearnedStates':len(topology['states']),'actualLearnedTransitions':len(topology['transitions']),'actualSourceMembershipQueries':candidate['sourceMembershipQueries'],'actualCounterexampleRefinements':len(candidate['counterexamples']),'actualGeneratedSourceHoldouts':candidate['generatedHoldoutTraceCount'],'actualIndependentExternalBehaviorCases':len(rows),'actualGeneratedPythonAndJavaCompiledAndExecuted':True,'actualUnobservedActionRejected':True,'actualNoncausalSourceRejected':True,'independentCases':rows,'learnedTopology':topology,'counterexamples':candidate['counterexamples'],'originalTopologySuppliedToLearner':False,'unboundedEquivalenceProven':False,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
