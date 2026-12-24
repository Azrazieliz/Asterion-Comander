"""Independent multi-table relational report oracle using actual SQLite SQL.
Usage: verify.py KERNEL OUTDIR [JAVAC JAVA JSON_JAR]
The natural objective specifies relationships and report semantics, not the
join execution plan. The native candidate must infer the two-hop join,
grouping, selection and aggregate implementation from the original clauses.
"""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import sqlite3
import subprocess
import sys

kernel, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
out.mkdir(parents=True,exist_ok=True)
objective=('Build a relational reporting system. '
 'Customers have customer_id string, region string. Customers key is customer_id. '
 'Orders have order_id string, customer_id string, status string. Orders key is order_id. '
 'Lines have line_id string, order_id string, quantity integer. Lines key is line_id. '
 'Orders customer_id references Customers customer_id. Lines order_id references Orders order_id. '
 'Report Lines. Group by Customers region and Orders status. '
 'Sum Lines quantity as units. Count Lines as entries. Minimum Lines quantity as smallest. Maximum Lines quantity as largest. '
 'Filter Lines quantity at least -10.')
grant={'memoryBytes':768<<20,'transitions':16,'work':100000,'steps':100000}
q={'operation':'cognition.interact','text':objective,'sourceId':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant}
proc=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(120):
    proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res.get('error');d=res['result']
    if i%10==0:print('native transition',i,d['state'],d.get('phase'),flush=True)
    if d['state'] not in ('suspended','in_progress'):break
    q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
proc.stdin.close();proc.wait()
(out/'chat-result.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2))
cand=d['answers']['candidate'];assert cand['state']=='native-relational-report-source-proposed',json.dumps(cand)[:3000]
assert [(r['fromEntity'],r['toEntity']) for r in cand['contract']['inferredJoinPlan']]==[('lines','orders'),('orders','customers')] and cand['actualNativeCompositionMatched']
for f in cand['generatedFiles']:
    path=out/f['path'];path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
subprocess.run([sys.executable,'-m','py_compile',out/'source_program.py'],check=True)
spec=importlib.util.spec_from_file_location('relational_generated',out/'source_program.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)

# Independently stated real SQL: unique root identities; referenced order and
# customer must resolve exactly once. No candidate-derived plan is used.
CTE='''WITH lc AS (SELECT line_id,count(*) AS n FROM lines GROUP BY line_id),
oc AS (SELECT order_id,count(*) AS n FROM orders GROUP BY order_id),
cc AS (SELECT customer_id,count(*) AS n FROM customers GROUP BY customer_id),
uo AS (SELECT o.* FROM orders o JOIN oc ON o.order_id=oc.order_id WHERE oc.n=1),
uc AS (SELECT c.* FROM customers c JOIN cc ON c.customer_id=cc.customer_id WHERE cc.n=1),
joined AS (SELECT l.rowid AS seq,l.line_id,l.order_id,l.quantity,lc.n AS ln,oc.n AS onum,uo.customer_id,uo.status,cc.n AS cn,uc.region,
 CASE WHEN lc.n != 1 THEN 'duplicate-root-key' WHEN oc.n IS NULL THEN 'missing-reference' WHEN oc.n != 1 THEN 'ambiguous-reference'
 WHEN cc.n IS NULL THEN 'missing-reference' WHEN cc.n != 1 THEN 'ambiguous-reference' END AS err
 FROM lines l JOIN lc ON l.line_id=lc.line_id LEFT JOIN oc ON l.order_id=oc.order_id LEFT JOIN uo ON l.order_id=uo.order_id
 LEFT JOIN cc ON uo.customer_id=cc.customer_id LEFT JOIN uc ON uo.customer_id=uc.customer_id) '''

def independent_sql(data):
    with sqlite3.connect(':memory:') as db:
        db.row_factory=sqlite3.Row
        db.executescript('CREATE TABLE customers(customer_id TEXT,region TEXT);CREATE TABLE orders(order_id TEXT,customer_id TEXT,status TEXT);CREATE TABLE lines(line_id TEXT,order_id TEXT,quantity INTEGER);')
        db.executemany('INSERT INTO customers VALUES(?,?)',[(x['customer_id'],x['region']) for x in data['customers']]);db.executemany('INSERT INTO orders VALUES(?,?,?)',[(x['order_id'],x['customer_id'],x['status']) for x in data['orders']]);db.executemany('INSERT INTO lines VALUES(?,?,?)',[(x['line_id'],x['order_id'],x['quantity']) for x in data['lines']])
        groups=[];errors=[]
        for r in db.execute(CTE+'SELECT region,status,sum(quantity) AS units,count(*) AS entries,min(quantity) AS smallest,max(quantity) AS largest,min(seq) AS first_seq FROM joined WHERE err IS NULL AND quantity>=-10 GROUP BY region,status ORDER BY first_seq'):
            groups.append({'key':{'customers_region':r['region'],'orders_status':r['status']},'metrics':{k:r[k] for k in ('units','entries','smallest','largest')}})
        for r in db.execute(CTE+'SELECT * FROM joined WHERE err IS NOT NULL ORDER BY seq'):
            if r['err']=='duplicate-root-key':e,f,val='lines','line_id',r['line_id']
            elif r['onum']!=1:e,f,val='lines','order_id',r['order_id']
            else:e,f,val='orders','customer_id',r['customer_id']
            errors.append({'rootKey':r['line_id'],'problem':{'code':r['err'],'entity':e,'field':f,'value':val}})
        stats=db.execute(CTE+'SELECT count(CASE WHEN err IS NULL AND quantity>=-10 THEN 1 END) AS matched, count(CASE WHEN err IS NULL AND quantity < -10 THEN 1 END) AS filtered FROM joined').fetchone()
        return {'groups':groups,'errors':errors,'matchedRows':stats['matched'],'filteredRows':stats['filtered']}
base={'customers':[{'customer_id':'c-a','region':'north'},{'customer_id':'c-b','region':'west'},{'customer_id':'c-c','region':'north'}],
      'orders':[{'order_id':'o-a','customer_id':'c-a','status':'open'},{'order_id':'o-b','customer_id':'c-b','status':'paid'},{'order_id':'o-c','customer_id':'c-c','status':'open'},{'order_id':'o-d','customer_id':'c-a','status':'paid'}],
      'lines':[{'line_id':f'l-{i}','order_id':order,'quantity':amount} for i,(order,amount) in enumerate([('o-a',50),('o-b',10),('o-c',-5),('o-a',34),('o-d',8),('o-c',-11),('o-d',1_000_000),('o-b',9)])]}
inputs=[base,copy.deepcopy(base),copy.deepcopy(base),copy.deepcopy(base),copy.deepcopy(base),copy.deepcopy(base)]
inputs[1]['orders'].append({'order_id':'o-orphan','customer_id':'never','status':'open'});inputs[1]['lines'].extend([{'line_id':'oops-a','order_id':'o-orphan','quantity':200},{'line_id':'oops-b','order_id':'never','quantity':200}])
inputs[2]['orders'].append(copy.deepcopy(inputs[2]['orders'][0]));inputs[2]['customers'].append(copy.deepcopy(inputs[2]['customers'][1]))
inputs[3]['lines'].append(copy.deepcopy(inputs[3]['lines'][1]));inputs[4]['lines']=[]
inputs[5]['customers'].reverse();inputs[5]['orders'].reverse();inputs[5]['lines'].reverse()
results=[]
for case in inputs:
    expected=independent_sql(case);actual=module.solve(case);assert actual==expected,(actual,expected)
    results.append({'input':{'problem':case},'independentlyAuthoredSqlExpected':expected,'actualPython':actual})
java_compiled=False
if len(sys.argv)>=6:
    javac,java,jar=map(lambda p:Path(p).resolve(),sys.argv[3:6]);source=next(out.glob('SourceProgram*.java'));class_name=source.stem
    wrapper=out/'Independent.java';wrapper.write_text('''import org.json.*;import java.util.*;import java.io.*;public class Independent{
static Object val(Object v){if(v instanceof JSONObject j){Map<String,Object>m=new LinkedHashMap<>();for(String k:j.keySet())m.put(k,val(j.get(k)));return m;}if(v instanceof JSONArray a){List<Object>l=new ArrayList<>();for(int i=0;i<a.length();i++)l.add(val(a.get(i)));return l;}if(v==JSONObject.NULL)return null;if(v instanceof Number n)return n.longValue();return v;}
static Object jsonval(Object v){if(v==null)return JSONObject.NULL;if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),jsonval(e.getValue()));return o;}if(v instanceof List<?> l){JSONArray a=new JSONArray();for(Object x:l)a.put(jsonval(x));return a;}return v;}
public static void main(String[] args)throws Exception{var b=new BufferedReader(new InputStreamReader(System.in));for(String line;(line=b.readLine())!=null;){Object out='''+class_name+'''.solve(val(new JSONObject(line)));System.out.println(jsonval(out));}}}''')
    subprocess.run([javac,'-cp',jar,source,wrapper],check=True,cwd=out)
    run=subprocess.run([java,'-cp',str(out)+':'+str(jar),'Independent'],input=''.join(json.dumps(c['input'])+'\n' for c in results),text=True,capture_output=True,check=True)
    for c,line in zip(results,run.stdout.splitlines(),strict=True):actual=json.loads(line);assert actual==c['independentlyAuthoredSqlExpected'],(actual,c);c['actualJava']=actual
    java_compiled=True
report={'originalObjective':objective,'nativeContract':cand['contract'],'nativeProspectiveCount':len(cand['prospectiveEvaluation']),'actualSqlOracleCases':len(results),'actualPythonSourceCompiledAndExecuted':True,'actualJavaCompiledAndExecuted':java_compiled,'actualIndependentCases':results,'actualGeneratedFiles':[{k:f[k] for k in ('path','sha256','language')} for f in cand['generatedFiles']],'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items() if not isinstance(v,(list,dict))}),flush=True)
