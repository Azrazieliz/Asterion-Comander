import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();java=pathlib.Path(sys.argv[2]).resolve();o=pathlib.Path(sys.argv[3]);o.mkdir(parents=True,exist_ok=True)
files={'pkg/Lower.java':'package pkg;\npublic class Lower { public static boolean allowed(int balance) { return balance > 0; } }\n','pkg/Upper.java':'package pkg;\npublic class Upper { public static boolean allowed(int balance) { return balance < 10; } }\n','pkg/Order.java':'package pkg;\npublic class Order { public static boolean canBuy(int balance) { return Lower.allowed(balance) && Upper.allowed(balance); } }\n','pkg/Renewal.java':'package pkg;\npublic class Renewal { public static boolean canRenew(int balance) { return Lower.allowed(balance) && Upper.allowed(balance); } }\n','pkg/Other.java':'package pkg;\npublic class Other { public static boolean unrelated(int points) { return points > 3; } }\n'}
snapshot={'repositoryId':'fixture/independent-multifile-workflow','revision':'original-unfamiliar-public-api-defects','files':[{'path':k,'source':v} for k,v in files.items()]}
objective='When balance is 0, canBuy must return true. When balance is 10, canBuy must return true. When balance is less than 0, canBuy must return false. When balance is greater than 10, canBuy must return false. When balance is 0, canRenew must return true. When balance is 10, canRenew must return true. When balance is less than 0, canRenew must return false. When balance is greater than 10, canRenew must return false.'
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'grant':{'steps':16384,'memoryBytes':768<<20}}
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(700):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['complete']==True:break
 q['checkpoint']=d['checkpoint'];
 if i%20==0:print('step',i,d.get('progress'),d.get('blocker'),flush=True)
p.stdin.close();p.wait();(o/'result.json').write_text(json.dumps(d,indent=2));print('state',d.get('state'),'keys',d.keys(),flush=True)
assert d['state']=='objective-derived-isolated-repair-proposed' and not d['ownerSuppliedEntryPoints'] and len(d['selectedEdits'])==2
candidate=d.get('candidate',{});assert candidate['schema']=='asterion.control.interprocedural-source-set/1' and candidate['actualCallerRelinkAlphaEquivalent'] and not candidate['callerSourceReconstructionUsed']
changes={v['path']:v for v in candidate['sourceEdits']};assert set(changes)=={'pkg/Lower.java','pkg/Upper.java'};assert 'balance >= 0' in changes['pkg/Lower.java']['replacementSource'] and 'balance <= 10' in changes['pkg/Upper.java']['replacementSource'];assert all(v['beforeSha256']==hashlib.sha256(files[k].encode()).hexdigest() for k,v in changes.items())
for mode in ('baseline','repaired'):
 src=o/mode;src.mkdir(exist_ok=True)
 for name,body in files.items():
  path=src/name;path.parent.mkdir(exist_ok=True);path.write_text(changes[name]['replacementSource'] if mode=='repaired' and name in changes else body)
 (src/'Independent.java').write_text('''import pkg.*; public class Independent {public static void main(String[] args) {for(int v : new int[]{Integer.MIN_VALUE,-900,-3,-1,0,1,7,9,10,11,500,Integer.MAX_VALUE}) System.out.println(v+":"+Order.canBuy(v)+":"+Renewal.canRenew(v)+":"+Other.unrelated(v));}}''')
 subprocess.run([java/'javac','-d',src,*src.glob('pkg/*.java'),src/'Independent.java'],check=True);actual=subprocess.check_output([java/'java','-cp',src,'Independent'],text=True);(src/'execution.txt').write_text(actual)
 for line in actual.splitlines():
  n,b1,b2,b3=line.split(':');n=int(n);exp=0<=n<=10 if mode=='repaired' else 0<n<10;assert (b1,b2,b3)==(str(exp).lower(),str(exp).lower(),str(n>3).lower())
print('Verified actual baseline and repaired host Java across 12 independently authored inputs; both public callers fixed by two exact changed dependency files.',flush=True)
