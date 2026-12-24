import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();java=pathlib.Path(sys.argv[2]).resolve();o=pathlib.Path(sys.argv[3]);o.mkdir(parents=True,exist_ok=True)
files={'pkg/Limit.java':'package pkg;\npublic class Limit { public static boolean eligible(int balance) { return balance > 0; } }\n','pkg/Order.java':'package pkg;\npublic class Order { public static boolean canBuy(int balance) { return Limit.eligible(balance); } }\n','pkg/Renewal.java':'package pkg;\npublic class Renewal { public static boolean canRenew(int balance) { return Limit.eligible(balance); } }\n','pkg/Other.java':'package pkg;\npublic class Other { public static boolean unrelated(int points) { return points > 3; } }\n'}
snapshot={'repositoryId':'fixture/independent-shared-eligibility','revision':'original-unfamiliar-public-api-defect','files':[{'path':k,'source':v} for k,v in files.items()]}
objective='When balance is 0, canBuy must return true. When balance is less than 0, canBuy must return false. When balance is greater than 0, canBuy must return true. When balance is 0, canRenew must return true. When balance is less than 0, canRenew must return false. When balance is greater than 0, canRenew must return true.'
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'grant':{'steps':16384,'memoryBytes':768<<20}}
if '--explicit-entries' in sys.argv:q['entries']=[{'language':'java','path':'pkg/Order.java','type':'pkg.Order','symbol':'canBuy','parameterTypes':['int']},{'language':'java','path':'pkg/Renewal.java','type':'pkg.Renewal','symbol':'canRenew','parameterTypes':['int']}]
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']==True:break
 q['checkpoint']=d['checkpoint'];
 if i%20==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
p.stdin.close();p.wait();(o/'result.json').write_text(json.dumps(d,indent=2));print('state',d.get('state'),'keys',d.keys(),flush=True)
result=d
# Auto-discovery wraps the ordinary source objective repair candidate.
for key in ('repair','repairResult','result','sourceRepair','objectiveRepair'):
 if isinstance(result.get(key),dict) and 'candidate' in result[key]:result=result[key];break
candidate=result.get('candidate',{})
if not candidate:
 print('result',json.dumps(result)[:3000],flush=True);raise AssertionError('no source candidate')
if not candidate.get('interproceduralExactHelperEdit'):
 print('candidate',json.dumps(candidate)[:3000],flush=True);raise AssertionError('not an actual independently localized helper repair')
assert candidate['sourcePath']=='pkg/Limit.java' and candidate['callerSourceReconstructionUsed']==False and candidate['actualCallerRelinkAlphaEquivalent']==True
assert 'balance >= 0' in candidate['replacementSource'];assert candidate['beforeSha256']==hashlib.sha256(files['pkg/Limit.java'].encode()).hexdigest()
for mode in ('baseline','repaired'):
 src=o/mode;src.mkdir(exist_ok=True)
 for name,body in files.items():
  path=src/name;path.parent.mkdir(exist_ok=True);path.write_text(candidate['replacementSource'] if mode=='repaired' and name==candidate['sourcePath'] else body)
 (src/'Independent.java').write_text('''import pkg.*; public class Independent {public static void main(String[] args) {for(int v : new int[]{Integer.MIN_VALUE,-900,-3,-1,0,1,7,500,Integer.MAX_VALUE}) System.out.println(v+":"+Order.canBuy(v)+":"+Renewal.canRenew(v)+":"+Other.unrelated(v));}}''')
 subprocess.run([java/'javac','-d',src,*src.glob('pkg/*.java'),src/'Independent.java'],check=True);actual=subprocess.check_output([java/'java','-cp',src,'Independent'],text=True);(src/'execution.txt').write_text(actual)
 for line in actual.splitlines():
  n,b1,b2,b3=line.split(':');n=int(n);exp=n>=0 if mode=='repaired' else n>0;assert (b1,b2,b3)==(str(exp).lower(),str(exp).lower(),str(n>3).lower())
print('Verified actual baseline and repaired host Java across 9 independently authored inputs; both public callers fixed, unrelated source unchanged.',flush=True)
