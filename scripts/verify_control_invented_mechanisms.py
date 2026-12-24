#!/usr/bin/env python3
"""Verify actual generated Python/Java source and native Work execution on
developer-authored held objectives. The cases are never sent to construction."""
import argparse,hashlib,importlib.util,json,pathlib,py_compile,subprocess,tempfile
def sha(data):return hashlib.sha256(data).hexdigest()
JAVA=r'''
import java.util.*;
import org.json.*;
public final class MechanismAssessment {
 static Object decode(Object x)throws Exception{
  if(x==JSONObject.NULL)return null;
  if(x instanceof JSONObject o){LinkedHashMap<String,Object> m=new LinkedHashMap<>();for(String key:o.keySet())m.put(key,decode(o.get(key)));return m;}
  if(x instanceof JSONArray a){ArrayList<Object> list=new ArrayList<>();for(int i=0;i<a.length();i++)list.add(decode(a.get(i)));return list;}
  if(x instanceof Number n)return n.longValue();return x;
 }
 static Object encode(Object x)throws Exception{
  if(x==null)return JSONObject.NULL;
  if(x instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),encode(e.getValue()));return o;}
  if(x instanceof List<?> list){JSONArray a=new JSONArray();for(Object value:list)a.put(encode(value));return a;}
  return x;
 }
 public static void main(String[] args)throws Exception{
  var method=Class.forName(args[0]).getMethod("solve",Object.class);
  var reader=new java.io.BufferedReader(new java.io.InputStreamReader(System.in,java.nio.charset.StandardCharsets.UTF_8));
  for(String line;(line=reader.readLine())!=null;){Object input=decode(new JSONObject(line));Object result=method.invoke(null,input);System.out.println(encode(result));}
 }
}
'''
def check(contract,case,result):
    expected=case['expectedSatisfiable'];problem=case['problem'];mode=contract['domainMode']
    if expected is None:
        assert result.get('ok') is False and result.get('error')=='invalid-variable-or-relation-identity',(case,result)
        return
    assert result.get('ok') is expected,(case,result)
    if not expected:
        assert result.get('assignment')==[],(case,result);return
    rows=result['assignment'];assignment={r['id']:r['value'] for r in rows}
    assert len(assignment)==len(rows)
    if mode=='positional':
        ids=problem['items'];assert set(assignment)==set(ids)
        assert sorted(assignment.values())==list(range(len(ids)))
        assert result['order']==sorted(ids,key=assignment.__getitem__)
    else:
        domains={r['id']:r['domain'] for r in problem['variables']}
        assert set(assignment)==set(domains)
        assert all(value in domains[key] for key,value in assignment.items())
    # This is deliberately separate from native generated solver and oracle.
    for p in contract['predicates']:
        if p['quantifier']=='all-pairwise-distinct':
            assert len({json.dumps(x,sort_keys=True) for x in assignment.values()})==len(rows)
            continue
        for edge in problem[p['relationField']]:
            if p['quantifier']=='owned-program-relation':
                # Independent author expectation for the actual reviewed Control
                # source compatibility relation; this evaluation-only oracle
                # is never supplied to generation or its runtime.
                symbol=p['sourceIdentity']['entry']['symbol'];actual=assignment[edge['id']]
                if symbol=='compatible':
                    expected=edge['expected'];assert expected=='any' or actual=='any' or expected==actual or (expected=='number' and actual=='integer'),(case,result)
                elif symbol=='native_inferred_expression':
                    # Independent author interpretation of the original
                    # quantity/price/fee/budget/minimum objective.
                    if contract['originalDomainLabel']=='order':
                        assert actual*edge['price']+edge['fee']<=edge['budget'] and actual>=edge['minimum'],(case,result)
                    elif contract['originalDomainLabel']=='sample':
                        assert actual-edge['offset']>=edge['threshold'] or actual*edge['factor']<=edge['ceiling'],(case,result)
                    else:raise AssertionError('No independent semantic-expression objective oracle')
                else:raise AssertionError('No independently authored oracle for this original predicate')
                continue
            a,b=assignment[edge['left']],assignment[edge['right']]
            assert {'lt':lambda:a<b,'ne':lambda:a!=b,'eq':lambda:a==b}[p['operator']](),(case,result)
def main():
    parser=argparse.ArgumentParser();parser.add_argument('work',type=pathlib.Path);parser.add_argument('held',type=pathlib.Path);parser.add_argument('--javac',required=True);parser.add_argument('--java',required=True);parser.add_argument('--json-jar',required=True);parser.add_argument('--report',type=pathlib.Path,required=True);a=parser.parse_args()
    work=json.loads(a.work.read_text());held=json.loads(a.held.read_text());results=[]
    if isinstance(work,dict):
        mechanisms=work['mechanisms'];native=work.get('nativeHeld',{})
    else:mechanisms=work;native={}
    for mechanism in mechanisms:
        assert mechanism['state']=='constraint-derived-mechanism-source-proposed' and not mechanism['provenance']['predefinedApplicationFrameworkUsed']
        contract=mechanism['contract'];mode=contract['domainMode']
        symbol=next((p['sourceIdentity']['entry']['symbol'] for p in contract['predicates'] if p['quantifier']=='owned-program-relation'),None)
        group=next(g for g in held['groups'] if g['domainMode']==mode and g.get('predicateSourceSymbol')==symbol and (g.get('objective') is None or g['objective']==mechanism['originalObjective']))
        cases=json.loads(json.dumps(group['cases']))
        if group.get('relationPlaceholder'):
            field=next(p['relationField'] for p in contract['predicates'] if p['quantifier']=='owned-program-relation')
            for case in cases:case['problem'][field]=case['problem'].pop(group['relationPlaceholder'])
        # Native automatically generated cases and independent developer-authored
        # cases are separately counted, not pooled as if independent.
        auto=[{'id':x['id'],'problem':x['input'],'expectedSatisfiable':x['expectedSatisfiable']} for x in mechanism['prospectiveEvaluation']]
        with tempfile.TemporaryDirectory(prefix='control-invented-source-') as tmp:
            d=pathlib.Path(tmp);files=mechanism['generatedFiles'];paths={}
            for f in files:
                data=f['source'].encode();assert sha(data)==f['sha256']
                path=d/f['path'];assert path.parent==d;path.write_bytes(data);paths[f['language']]=path
            py_compile.compile(str(paths['python']),doraise=True)
            spec=importlib.util.spec_from_file_location('invented',paths['python']);mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
            (d/'MechanismAssessment.java').write_text(JAVA)
            subprocess.run([a.javac,'-cp',a.json_jar,'-d',str(d),str(paths['java']),str(d/'MechanismAssessment.java')],check=True,capture_output=True,text=True)
            all_cases=auto+cases
            run=subprocess.run([a.java,'-cp',str(d)+':'+a.json_jar,'MechanismAssessment',paths['java'].stem],input=''.join(json.dumps({'problem':c['problem']},ensure_ascii=False)+'\n' for c in all_cases),capture_output=True,text=True,check=True)
            java=[json.loads(line) for line in run.stdout.splitlines()];assert len(java)==len(all_cases)
            checks=[]
            for case,j in zip(all_cases,java):
                p=mod.solve(case['problem']);check(contract,case,p);check(contract,case,j)
                check_native=False
                if case['id'] in native.get(mechanism['mechanismDigest'],{}):check(contract,case,native[mechanism['mechanismDigest']][case['id']]);check_native=True
                checks.append({'id':case['id'],'pythonPassed':True,'javaPassed':True,'nativeWorkPassed':check_native,'independentlyAuthored':case in cases,'sourceOutputsAgree':p==j})
            results.append({'mechanismDigest':mechanism['mechanismDigest'],'domainMode':mode,'originalObjective':mechanism['originalObjective'],'pythonCompiled':True,'javaCompiled':True,'checks':checks,'autoCases':len(auto),'independentCases':len(cases),'sourcePins':{f['path']:f['sha256'] for f in files}})
    report={'schema':'asterion.control.cross-language-mechanism-host-assessment/1','developerAuthoredHeldSha256':sha(a.held.read_bytes()),'sourceWorkSha256':sha(a.work.read_bytes()),'results':results,'hostExecutionObserved':True,'androidDeviceExecuted':False,'independentApplicationQualityEstablished':False,'generalEngineeringQualified':False}
    a.report.write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print(json.dumps({'mechanisms':len(results),'autoCases':sum(x['autoCases'] for x in results),'independentlyAuthoredCases':sum(x['independentCases'] for x in results),'pythonJavaChecks':2*sum(len(x['checks']) for x in results),'nativeIndependentChecks':sum(sum(c['nativeWorkPassed'] for c in x['checks']) for x in results),'ok':True}))
if __name__=='__main__':main()
