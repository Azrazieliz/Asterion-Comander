#!/usr/bin/env python3
"""Actual independent two-language dependency graph and incremental assessment."""
import argparse,pathlib,tempfile,hashlib,json,sys,subprocess,importlib.util
def sha(x):return hashlib.sha256(x).hexdigest()
DRIVER=r'''
import java.util.*;import java.nio.file.*;import org.json.*;
public final class GraphAssessment{
 public static void main(String[] args)throws Exception{
  var type=Class.forName(args[0]);Object session=type.getConstructor(Path.class).newInstance(Path.of(args[1]));
  var replace=type.getMethod("replace",JSONArray.class);var snapshot=type.getMethod("snapshot");
  JSONArray commands=new JSONArray(new String(System.in.readAllBytes(),java.nio.charset.StandardCharsets.UTF_8));JSONArray results=new JSONArray();
  for(int i=0;i<commands.length();i++){JSONObject c=commands.getJSONObject(i);String op=c.getString("op");
   if("snapshot".equals(op)){Object state=snapshot.invoke(session);results.put(state==null?JSONObject.NULL:state);}
   else if("replace".equals(op))results.put(replace.invoke(session,c.getJSONArray("nodes")));
   else if("reject".equals(op)){Object prior=snapshot.invoke(session);boolean rejected=false;try{replace.invoke(session,c.getJSONArray("nodes"));}catch(java.lang.reflect.InvocationTargetException expected){rejected=true;}
    if(!rejected||!prior.toString().equals(snapshot.invoke(session).toString()))throw new AssertionError("invalid graph candidate damaged committed state");results.put(new JSONObject().put("rejected",true));}
  }System.out.println(results.toString());
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('work',type=pathlib.Path);p.add_argument('fixture',type=pathlib.Path);p.add_argument('--javac',required=True);p.add_argument('--java',required=True);p.add_argument('--json-jar',required=True);p.add_argument('--report',type=pathlib.Path,required=True);a=p.parse_args()
 x=json.loads(a.work.read_text());fixture=json.loads(a.fixture.read_text());reports=[]
 for mechanism in x['mechanisms']:
  expected=next(r for r in fixture['groups']if r['objective']==mechanism['originalObjective']);local=expected['localField'];deps=expected['dependencyField']
  assert mechanism['contract']['localField']==local and mechanism['contract']['dependencyField']==deps and mechanism['contract']['resultField']==expected['resultField'] and not mechanism['publicationAuthorized']
  def node(id,v,ds=()):return {'id':id,local:v,deps:list(ds)}
  v=expected['initialLocals'];nodes=[node('a',v[0]),node('b',v[1],['a']),node('c',v[2],['a']),node('d',v[3],['b','c']),node('e',v[4])]
  changed=json.loads(json.dumps(nodes));changed[0][local]=expected['changedLocal']
  invalid=[];cycle=json.loads(json.dumps(changed));cycle[0][deps]=['d'];invalid.append(cycle)
  missing=json.loads(json.dumps(changed));missing[0][deps]=['unavailable'];invalid.append(missing)
  duplicate=json.loads(json.dumps(changed));duplicate[1][deps]=['a','a'];invalid.append(duplicate)
  overflow=json.loads(json.dumps(changed));overflow[0][local]=(1<<63)-1;invalid.append(overflow)
  with tempfile.TemporaryDirectory(prefix='actual-generated-incremental-graph-')as tmp:
   root=pathlib.Path(tmp);files={};pins={}
   for f in mechanism['generatedFiles']:
    path=root/f['path'];assert path.parent==root;raw=f['source'].encode();assert sha(raw)==f['sha256'];path.write_bytes(raw);files[f['language']]=path;pins[f['path']]=f['sha256']
   sys.path.insert(0,str(root))
   for name in ('graph_session','recurrence'):sys.modules.pop(name,None)
   spec=importlib.util.spec_from_file_location('graph_session',files['python-graph']);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
   generated_cases=mechanism['nativeGeneratedGraphScenarios']
   assert generated_cases and all(not c['independentlyAuthored'] for c in generated_cases)
   for case in generated_cases:
    if case['expected']['accepted']:assert module.evaluate(case['nodes'])['values']==case['expected']['values']
    else:
     try:module.evaluate(case['nodes'])
     except ValueError:pass
     else:raise AssertionError('generated invalid graph scenario failed')
   journal=root/'journal.json';session=module.GraphSession(journal)
   first=session.replace(nodes);assert first['values']==expected['initialValues'] and len(first['recomputed'])==5
   second=session.replace(changed);assert second['values']==expected['updatedValues'] and set(second['recomputed'])=={'a','b','c','d'}
   for bad in invalid:
    try:session.replace(bad)
    except ValueError:pass
    else:raise AssertionError('Python accepted invalid dependency candidate')
    assert session.snapshot()==second
   driver=root/'GraphAssessment.java';driver.write_text(DRIVER)
   subprocess.run([a.javac,'-cp',a.json_jar,'-d',str(root),str(files['java']),str(files['java-graph']),str(driver)],check=True,capture_output=True,text=True)
   # Java reopens exact Python state; perform independent reverse update and invalid candidates.
   commands=[{'op':'snapshot'},{'op':'replace','nodes':nodes}]+[{'op':'reject','nodes':bad}for bad in invalid]
   result=subprocess.run([a.java,'-cp',str(root)+':'+a.json_jar,'GraphAssessment',files['java-graph'].stem,str(journal)],input=json.dumps(commands),capture_output=True,text=True,check=True)
   checks=json.loads(result.stdout);assert checks[0]==second and checks[1]['values']==expected['initialValues'] and set(checks[1]['recomputed'])=={'a','b','c','d'}
   assert all(r=={'rejected':True}for r in checks[2:])
   reopened=module.GraphSession(journal);assert reopened.snapshot()==checks[1]
   # 4096 real linked records, not independent arithmetic examples.
   chain=[node(f'n{i:04}',expected.get('largeChainLocal',1),[]if i==0 else [f'n{i-1:04}'])for i in range(4096)]
   large=reopened.replace(chain);assert large['values']['n4095']==expected.get('largeChainLast',4096) and len(large['values'])==4096
   chain[-1][local]=expected.get('largeChainTailLocal',2);commands=[{'op':'snapshot'},{'op':'replace','nodes':chain}]
   r=subprocess.run([a.java,'-cp',str(root)+':'+a.json_jar,'GraphAssessment',files['java-graph'].stem,str(journal)],input=json.dumps(commands),capture_output=True,text=True,check=True)
   restored,tail=json.loads(r.stdout);assert restored==large and tail['values']['n4095']==expected.get('largeChainTailValue',4097) and tail['recomputed']==['n4095']
   assert module.GraphSession(journal).snapshot()==tail
   reports.append({'originalObjective':mechanism['originalObjective'],'mechanismDigest':mechanism['mechanismDigest'],'actualGeneratedSourcePins':pins,'actualPythonAndJavaExecuted':True,'nativeGeneratedProspectiveGraphCasesExecuted':len(generated_cases),'exactIndependentBranchValues':True,'transitiveInvalidationOnly':True,'crossLanguageDurableRestart':True,'invalidTransactionPreservedGraphChecks':8,'largeGraphNodes':4096,'largeGraphTailRecomputationCount':1})
   sys.path.remove(str(root))
 result={'schema':'asterion.control.independent-incremental-graph-host-assessment/1','originalNativeWorkSha256':sha(a.work.read_bytes()),'independentFixtureSha256':sha(a.fixture.read_bytes()),'reports':reports,'actualHostExecution':True,'androidDeviceExecuted':False,'generalEngineeringQualified':False}
 a.report.write_text(json.dumps(result,indent=2));print(json.dumps({'actualGraphs':len(reports),'largeLinkedNodes':sum(r['largeGraphNodes']for r in reports),'invalidTransactionChecks':sum(r['invalidTransactionPreservedGraphChecks']for r in reports),'actualCrossLanguageRecovery':True}))
if __name__=='__main__':main()
