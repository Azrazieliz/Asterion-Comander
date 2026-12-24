#!/usr/bin/env python3
"""One actual native architecture exercise: new mechanisms from source clauses,
source-port composition, independent host execution, and ordered obligations.
No APK or general intelligence qualification is inferred from these results.
"""
import argparse, hashlib, json, pathlib, subprocess, sys
from verify_control_subplan_transfer import Native, fit_rows, HELD

def write(path,result): path.write_text(json.dumps(result,indent=2))
def sha(data): return hashlib.sha256(data).hexdigest()
def resume(native,request,cap=2000):
    for i in range(cap):
        r=native.call(request)
        if r.get('state') != 'suspended': return r
        if (r.get('blocker') or {}).get('kind') in ('memory','owner-cost-grant','interrupted'): return r
        request['checkpoint']=r['checkpoint']
    return r

def construct(native,out,javac,java):
    objective='Create a dependency graph. Each station has fee and inputs. Derive price as fee plus sum of price over inputs with empty zero. Reject missing references and cyclic dependencies. Recompute affected stations after changes. Retain state across restarts. Then create a dependency graph. Each order has price and inputs. Derive total as price plus maximum of total over inputs with empty zero. Reject missing references and cyclic dependencies. Recompute affected orders after changes. Retain state across restarts. Then create a dependency graph. Each account has total and inputs. Derive balance as total minus sum of balance over inputs with empty zero. Reject missing references and cyclic dependencies. Recompute affected accounts after changes. Retain state across restarts.'
    q={'operation':'cognition.engineering.mechanism.compose','objective':objective,'sourceRoot':'original-three-system-recurrence-composition:20261224','grant':{'steps':65536,'executionSteps':65536,'memoryBytes':512<<20}}
    result=resume(native,q);write(out/'original-composition-native.json',result)
    if result.get('complete') is not True: return {'nativeState':result.get('state'),'reason':result.get('reason')}
    for f in result['generatedFiles']:
        assert sha(f['source'].encode())==f['sha256'];(out/f['path']).write_text(f['source'])
    # Independently authored, structurally different held inputs. Each result
    # is calculated outside generated mechanism source and native evaluator.
    args=[(9,[3,-6,9],[7,2],[-9,4]),(-11,[],[-8,-5],[]),(4,[2,2,-1],[],[3,3,4]),(0,[-10,-2],[0,9],[-6]),(17,[8,1,1],[5,4,8],[20,-7])]
    cases=[]
    for fee,first,second,third in args:
        price=fee+sum(first);total=price+(max(second) if second else 0);balance=total-sum(third)
        cases.append({'input':{'stage1':{'local':fee,'dependencyValues':first},'stage2':{'dependencyValues':second},'stage3':{'dependencyValues':third}},'expected':{'stage1':price,'stage2':total,'stage3':balance}})
    write(out/'independent-cases.json',cases)
    p=subprocess.run([sys.executable,'-c','import json,composition; print(json.dumps([composition.solve(x["input"]) for x in json.load(open("independent-cases.json"))]))'],cwd=out,text=True,capture_output=True,check=True)
    python_values=json.loads(p.stdout)
    j=next(f for f in result['generatedFiles'] if f['language']=='java');klass=pathlib.Path(j['path']).stem
    def jarray(vals):return 'List.of('+','.join(str(v)+'L' for v in vals)+')'
    def jinput(c):
        x=c['input'];return 'Map.of("problem",Map.of("stage1",Map.of("local",'+str(x['stage1']['local'])+'L,"dependencyValues",'+jarray(x['stage1']['dependencyValues'])+'),"stage2",Map.of("dependencyValues",'+jarray(x['stage2']['dependencyValues'])+'),"stage3",Map.of("dependencyValues",'+jarray(x['stage3']['dependencyValues'])+')))'
    lines=['import java.util.*; public class IndependentComposition {public static void main(String[] args){']
    for c in cases:
        expected=c['expected'];lines.append('if(!'+klass+'.solve('+jinput(c)+').equals(Map.of("stage1",'+str(expected['stage1'])+'L,"stage2",'+str(expected['stage2'])+'L,"stage3",'+str(expected['stage3'])+'L)))throw new AssertionError('+json.dumps(str(c))+');')
    lines.append('System.out.println("'+str(len(cases))+' independent Java cases passed");}}')
    (out/'IndependentComposition.java').write_text('\n'.join(lines))
    cp=subprocess.run([javac,j['path'],'IndependentComposition.java'],cwd=out,text=True,capture_output=True)
    run=subprocess.run([java,'IndependentComposition'],cwd=out,text=True,capture_output=True) if cp.returncode==0 else None
    durability=None
    if result.get('durableProject'):
        # Independently authored persistence and partial recomputation scenario.
        # This is actual generated project runtime execution in separate Python
        # processes, not the native prospective cases or source compilation.
        scenario="""import json,pathlib,copy
from composition_session import CompositionSession
p=pathlib.Path('session-state.json')
if p.exists(): p.unlink()
cases=json.load(open('independent-cases.json'))
a=CompositionSession(p);first=a.apply(cases[0]['input']);assert first['outputs']==cases[0]['expected'] and first['recomputed']==['stage1','stage2','stage3']
# A replacement runtime restores the exact state and reuses unchanged stages.
b=CompositionSession(p);second=b.apply(cases[0]['input']);assert second['reused']==['stage1','stage2','stage3'] and second['revision']==2
# Change only downstream external inputs; upstream source computations survive.
changed=copy.deepcopy(cases[0]['input']);changed['stage3']['dependencyValues']=[1,2,3]
third=b.apply(changed);assert third['reused']==['stage1','stage2'] and third['recomputed']==['stage3'] and third['outputs']['stage3']==third['outputs']['stage2']-6
before=p.read_bytes();bad=copy.deepcopy(changed);del bad['stage3']['dependencyValues']
try:b.apply(bad)
except (KeyError,ValueError,TypeError):pass
else:raise AssertionError('missing source port accepted')
assert p.read_bytes()==before
print(json.dumps({'actualDurableRevision':third['revision'],'restartReuse':second['reused'],'downstreamRecomputed':third['recomputed'],'failedRevisionPreservedPriorBytes':True}))
"""
        run_durable=subprocess.run([sys.executable,'-c',scenario],cwd=out,text=True,capture_output=True)
        durability={'exit':run_durable.returncode,'result':json.loads(run_durable.stdout)if run_durable.returncode==0 else None,'stderr':run_durable.stderr}
    summary={'nativeState':result['state'],'inferredEdges':result['architecture']['edges'],'nativeProspectiveCases':len(result['prospectiveEvaluation']),'pythonIndependentPassing':sum(a==b['expected']for a,b in zip(python_values,cases)),'javaCompileExit':cp.returncode,'javaIndependentExit':None if run is None else run.returncode,'javaStdout':None if run is None else run.stdout,'javaStderr':cp.stderr if run is None else run.stderr,'durableProjectIndependentHostResult':durability,'fullApplicationQualified':False}
    write(out/'composition-assessment.json',summary);return summary

def plan(native,out):
    # Already-live user software starts and must end live; an ordered
    # source review, isolated staging, independent check and release milestone
    # cannot be skipped simply because the final state was initially true.
    def a(p): return {'predicate':p,'arguments':['revision']}
    live,protected,review,stage,checked,release=map(a,('live','original_source_intact','reviewed','staged','independent_checks_passed','released'))
    def op(name,pre,add,delete):return {'id':name,'action':name,'preconditions':pre,'add':add,'delete':delete,'sources':['independent-workflow-scenario/'+name]}
    ops=[op('unsafe-direct-release',[live],[release],[protected]),op('review-original',[live,protected],[review],[]),op('stage-isolated',[review,protected],[stage],[]),op('run-independent-checks',[stage],[checked],[]),op('controlled-cutover',[checked],[release],[live]),op('restore-live',[release],[live],[])]
    q={'operation':'cognition.plan.search','initial':[live,protected],'goal':[live,release],'operators':ops,'milestones':[[review],[stage],[checked],[release]],'invariants':[protected],'workGrant':32768,'memoryBytes':128<<20}
    r=resume(native,q);write(out/'ordered-plan-native.json',r)
    return {'nativeState':r['state'],'plan':[x['operator']for x in r.get('plan',[])],'verification':r.get('verification'),'actualHostChanges':False}

def investigate(native,out,original):
    m=json.loads((original/'manifest.json').read_text());files=[]
    for path,pin in sorted(m['sourceFilesSha256'].items()):
        raw=(original/'src'/path).read_bytes();assert sha(raw)==pin;files.append({'path':path,'source':raw.decode('utf-8')})
    q={'operation':'cognition.engineering.repository.investigate','objective':'Investigate how the date validation field and validation result flow through the validator, including the code that callers depend on.','snapshot':{'repositoryId':'apache/commons-validator','revision':'1.3.0','files':files},'grant':{'work':2048,'steps':4096,'memoryBytes':768<<20}}
    r=resume(native,q,200);write(out/'original-repository-investigation.json',r)
    return {'nativeState':r['state'],'originalSourceUnits':r.get('originalSourceUnits'),'structuralLinks':r.get('structuralLinks'),'impactedSourceFiles':r.get('impactedSourceFiles'),'uniqueCrossFileSourceCandidates':r.get('uniqueCrossFileSourceCandidates'),'directSourceAnchors':r.get('directSourceAnchors'),'topPaths':[x['path']for x in r.get('rankedSourceSlice',[])[:12]],'defectEstablished':False}

def agenda(native,out,acquisition):
    src=json.loads(acquisition.read_text());q={'operation':'cognition.engineering.behavioral.agenda','grammar':src['learnedGrammar'],'observations':fit_rows(src),'grant':{'steps':16384,'executionSteps':16384,'memoryBytes':128<<20,'maximumCost':6}}
    r=resume(native,q,2500);write(out/'behavioral-agenda-native.json',r)
    return {'nativeState':r['state'],'actualExecutedCandidates':r.get('actualExecutedCandidates'),'retainedBehaviorVectors':r.get('retainedBehaviorVectors'),'heldOpened':False,'candidateActivation':False}

def main():
    p=argparse.ArgumentParser();p.add_argument('--kernel',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--phase',choices=['composition','plan','repository','agenda'],required=True);p.add_argument('--original',type=pathlib.Path);p.add_argument('--acquisition',type=pathlib.Path);p.add_argument('--javac',default='javac');p.add_argument('--java',default='java');a=p.parse_args();a.out=a.out.resolve();a.out.mkdir(parents=True,exist_ok=True);n=Native(a.kernel.resolve())
    try:
        report={'composition':lambda:construct(n,a.out,a.javac,a.java),'plan':lambda:plan(n,a.out),'repository':lambda:investigate(n,a.out,a.original),'agenda':lambda:agenda(n,a.out,a.acquisition)}[a.phase]();write(a.out/(a.phase+'-summary.json'),report);print(json.dumps(report),flush=True)
    finally:n.close()
if __name__=='__main__':main()
