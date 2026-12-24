"""Independent actual persistent workflow test, using retained source programs.

Usage: python verify.py KERNEL PRIOR_CHAT_RESULT OUTDIR [JAVAC JAVA JSON_JAR]
The independent oracle is written from the original three-stage dependency
requirements, not from the native candidate or prospective evaluations. The
standalone generated source and real SQLite host must both agree. Optional
Java compilation independently executes the same original candidate AST.
"""
import copy
import hashlib
import importlib.util
import json
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess
import sys

kernel, prior_file, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve()
out.mkdir(parents=True, exist_ok=True)
parent = json.loads(prior_file.read_text())
ctx = parent['context']
objective = ('Build a persistent event system. When quotation arrives, run the first project. '
             'When adjustment arrives, run the second project. When settlement arrives, run the first project. '
             'When review arrives, run the second project. '
             "Connect quotation's stage3 output to adjustment's stage1 local input. "
             "Connect adjustment's stage2 output to settlement's stage1 local input. "
             "Connect quotation's stage1 output to review's stage1 local input.")
grant = {'memoryBytes':768<<20,'transitions':16,'work':100000,'steps':100000}
q = {'operation':'cognition.interact','text':objective,'sourceId':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),
     'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
if (out/'chat-result.json').is_file():
    d=json.loads((out/'chat-result.json').read_text())
else:
    with subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True) as proc:
        for i in range(120):
            proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush()
            res=json.loads(proc.stdout.readline());assert res['ok'],res.get('error');d=res['result']
            if d['state'] not in ('suspended','in_progress'):break
            q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
        proc.stdin.close();proc.wait()
    (out/'chat-result.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2))
cand=d['answers']['candidate']; assert cand['state']=='native-event-project-source-proposed',json.dumps(cand)[:3000]
assert cand['actualNativeCompositionMatched'] and cand['contract']['complete'] and len(cand['contract']['events'])==4
for f in cand['generatedFiles']:
    filename=out/f['path'];filename.write_text(f['source']);assert hashlib.sha256(filename.read_bytes()).hexdigest()==f['sha256']
subprocess.run([sys.executable,'-m','py_compile',out/'source_program.py',out/'event_store.py'],check=True)
spec=importlib.util.spec_from_file_location('event_generated_source',out/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)

# Original retained project requirements, independently transcribed:
# first:  local+sum(deps), then local+maximum(deps), then local-sum(deps).
# second: local+maximum(deps), then local+sum(deps), then local+sum(deps).
def original(kind,raw,override=None):
    p=raw['problem'];s1,d2,d3=p['stage1'],p['stage2']['dependencyValues'],p['stage3']['dependencyValues']
    local=s1['local'] if override is None else override;d1=s1['dependencyValues']
    if kind in ('quotation','settlement'):
        a=local+sum(d1);b=a+(max(d2) if d2 else 0);c=b-sum(d3)
    else:
        a=local+(max(d1) if d1 else 0);b=a+sum(d2);c=b+sum(d3)
    return {'stage1':a,'stage2':b,'stage3':c}

def sample(seed):
    return {'problem':{'stage1':{'local':seed,'dependencyValues':[seed-2,-3,9]},
                       'stage2':{'local':999,'dependencyValues':[-4,2,seed+7]},
                       'stage3':{'local':-888,'dependencyValues':[seed+1,-1,4]}}}
def event(i,kind,rev,seed):return {'id':i,'kind':kind,'expectedRevision':rev,'input':sample(seed)}
state={'revision':0,'latest':{x:{'present':False,'result':None} for x in ('quotation','adjustment','settlement','review')},'history':[],'outcome':None}

def oracle(prior,e):
    state=copy.deepcopy(prior);rev=state['revision'];kind=e['kind'];stored=next((x for x in state['history'] if x['event']['id']==e['id']),None)
    result=None;receipt_rev=rev
    if not e['id']:status='invalid-identity'
    elif stored:
        if e==stored['event']:status='duplicate';result=stored['result'];receipt_rev=stored['revision']
        else:status='identity-conflict'
    elif e['expectedRevision']!=rev:status='revision-conflict'
    elif kind not in state['latest']:status='unknown-event'
    else:
        binding={'adjustment':('quotation','stage3'),'settlement':('adjustment','stage2'),'review':('quotation','stage1')}.get(kind)
        if binding and not state['latest'][binding[0]]['present']:status='missing-prerequisite'
        else:
            override=None if binding is None else state['latest'][binding[0]]['result'][binding[1]]
            result=original(kind,e['input'],override);state['revision']+=1;receipt_rev=state['revision'];status='committed'
            state['latest'][kind]={'present':True,'result':result};state['history'].append({'event':copy.deepcopy(e),'revision':receipt_rev,'result':result})
    state['outcome']={'status':status,'eventId':e['id'],'revision':receipt_rev,'result':result}
    return state

db=out/'isolated.sqlite3';db.unlink(missing_ok=True)
def invoke(e):
    run=subprocess.run([sys.executable,out/'event_store.py',db],input=json.dumps(e)+'\n',text=True,capture_output=True,check=True)
    data=json.loads(run.stdout);assert 'executionError' not in data,(run.stdout,run.stderr);return data

quote=event('quote-01','quotation',0,42)
sequence=[event('missing','settlement',0,31),quote,event('review-01','review',1,-27),event('adjust-01','adjustment',2,134),event('settle-01','settlement',3,9100),quote,event('quote-01','quotation',4,7000),event('stale','quotation',2,900),event('unknown','unmapped',4,1),event('quote-02','quotation',4,-58),event('adjust-02','adjustment',5,175)]
observations=[];java_cases=[]
for e in sequence:
    prior=copy.deepcopy(state)
    prediction=oracle(prior,e)
    generated=module.solve({'prior':prior,'events':[e]}); assert generated==prediction,(e,generated,prediction)
    actual=invoke(e);assert actual==prediction,(e,actual,prediction)
    # The host persists only actual commits, not rejection/duplicate outcomes.
    if actual['outcome']['status']=='committed':state=actual
    observations.append({'event':e,'expectedIndependentOutcome':prediction['outcome'],'actual':actual['outcome'],'revision':actual['revision']})
    java_cases.append({'input':{'problem':{'prior':prior,'events':[e]}},'expected':prediction})
# Two actual isolated processes contend for the same expected revision. Exactly
# one may commit, and every later read runs against the committed state.
rev=state['revision'];races=[event('race-A','review',rev,71),event('race-B','review',rev,-99)]
with ThreadPoolExecutor(max_workers=2) as pool: actual=list(pool.map(invoke,races))
assert sorted(x['outcome']['status'] for x in actual)==['committed','revision-conflict'],actual
winner=next(x for x in actual if x['outcome']['status']=='committed');winner_event=next(e for e in races if e['id']==winner['outcome']['eventId']);assert winner==oracle(state,winner_event)
loser=next(x for x in actual if x['outcome']['status']=='revision-conflict');loser_event=next(e for e in races if e['id']==loser['outcome']['eventId']);assert loser==oracle(winner,loser_event)
assert invoke(winner_event)==oracle(winner,winner_event)
java_compiled=False
if len(sys.argv)>=7:
    javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[4:7]);source=next(out.glob('SourceProgram*.java'));class_name=source.stem
    wrapper=out/'Independent.java';wrapper.write_text('''import org.json.*;import java.util.*;import java.io.*;public class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){Object out='''+class_name+'''.solve(val(new JSONObject(line)));System.out.println(jsonval(out));}}}''')
    subprocess.run([javac,'-cp',jar,source,wrapper],check=True,cwd=out)
    run=subprocess.run([java,'-cp',str(out)+':'+str(jar),'Independent'],input=''.join(json.dumps(c['input'])+'\n' for c in java_cases),text=True,capture_output=True,check=True)
    assert len(run.stdout.splitlines())==len(java_cases)
    for c,line in zip(java_cases,run.stdout.splitlines(),strict=True):assert json.loads(line)==c['expected'],(line,c)
    java_compiled=True
report={'originalObjective':objective,'nativeContract':cand['contract'],'nativeProspectiveCount':len(cand['prospectiveEvaluation']),'actualIndependentEventSequence':observations,'actualSeparatePythonProcesses':len(sequence)+3,'actualConcurrentProcessRevisionConflict':True,'actualPersistenceAcrossRestarts':True,'actualJavaCompiledAndIndependentExecution':java_compiled,'actualJavaCases':len(java_cases) if java_compiled else 0,'independentOracle':'original source requirements and independent event transaction rules, no candidate-derived outputs','sourceCandidateScope':'four event kinds and branching state dataflow, independently retained programs; local only','actualGeneratedFiles':[{k:f[k] for k in ('path','sha256','language')} for f in cand['generatedFiles']],'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items() if not isinstance(v,(list,dict))}),flush=True)
