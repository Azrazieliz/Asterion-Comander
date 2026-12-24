import json,pathlib,subprocess,hashlib,sys
kernel=pathlib.Path(sys.argv[1]).resolve();two=json.loads(pathlib.Path(sys.argv[2]).read_text());source=json.loads(pathlib.Path(sys.argv[3]).read_text())['context']['discourse']['originalConstructionProjectCatalog'][0]['body'];o=pathlib.Path(sys.argv[4]).resolve();o.mkdir(parents=True,exist_ok=True)
assert len(two['body']['stages'])==2 and len(two['body']['links'])==1
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(q,expected_ok=True):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok']==expected_ok,res.get('error');return res['result'] if expected_ok else res.get('error')
solo=call({'operation':'cognition.integration.native_skill.create','name':'separate-original-computation','objective':'Create a standalone skill from one previously invented original program.','sourceRoot':'utterance:'+hashlib.sha256(b'separate standalone skill').hexdigest(),'candidates':[source],'grant':{'memoryBytes':768<<20}})['capsule'];(o/'single-capsule.json').write_text(json.dumps(solo,indent=2));p.stdin.close();p.wait()
# New process: original project catalog isn't provided; only the two actual
# portable skill files are reintroduced, with an explicit cross-skill edge.
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
q={'operation':'cognition.integration.native_skill.compose','name':'composed-three-program-system','objective':'Combine the already portable two-program chain with the standalone original computation and pass the final output to its next input.','sourceRoot':'utterance:'+hashlib.sha256(b'derived skill composition').hexdigest(),'capsules':[two,solo],'links':[{'fromStage':'skill1:step2','fromPath':'/stage3','toStage':'skill2:step1','toPath':'/problem/stage1/local'}],'grant':{'memoryBytes':768<<20}}
created=call(q);cap=created['capsule'];assert created['portableCompositionEstablished'] and len(cap['body']['stages'])==3 and len(cap['body']['links'])==2 and cap['body']['retainedOriginalInternalLinkCount']==1;assert [s['programDigest'] for s in cap['body']['stages']]==[s['programDigest'] for s in two['body']['stages']+solo['body']['stages']];assert {s['sourceSkillDigest'] for s in cap['body']['sourceSkillCapsules']}=={two['digest'],solo['digest']};assert two['body']['creationSource'] in cap['body']['derivedSkillSources'];(o/'composed-capsule.json').write_text(json.dumps(cap,indent=2));p.stdin.close();p.wait()
# Third fresh process to prove standalone execution of the newly assembled
# chain. The three native programs each contain three real computation
# stages, nine linked components in total. Oracle authored independently.
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
rows=[]
for i in [-200,50,819]:
 a=[i-2,4];b=[i+6,-1];c=[1,i-3];d=[i*2,-i];e=[4,-2];f=[i,5];g=[11,-9];h=[i,-7];j=[2,i-8]
 x1=7+i+sum(a);x2=x1+max(b);x3=x2-sum(c);y1=x3+max(d);y2=y1+sum(e);y3=y2+sum(f);z1=y3+sum(g);z2=z1+max(h);z3=z2-sum(j)
 def inp(local,sa,sb,sc):
  first={'dependencyValues':sa}
  if local is not None:first['local']=local
  return {'problem':{'stage1':first,'stage2':{'local':0,'dependencyValues':sb},'stage3':{'local':0,'dependencyValues':sc}}}
 inputs={'step1':inp(7+i,a,b,c),'step2':inp(None,d,e,f),'step3':inp(None,g,h,j)};expected={'step1':{'stage1':x1,'stage2':x2,'stage3':x3},'step2':{'stage1':y1,'stage2':y2,'stage3':y3},'step3':{'stage1':z1,'stage2':z2,'stage3':z3}}
 d=call({'operation':'cognition.integration.native_skill.start','capsule':cap,'requestId':'composed-case-'+str(i),'inputs':inputs,'grant':{'memoryBytes':768<<20}})
 for n in range(500):
  d=call({'operation':'cognition.integration.native_skill.resume','checkpoint':d['checkpoint'],'grant':{'steps':23,'memoryBytes':768<<20}})
  if d['state']!='suspended':break
 assert d['state']=='completed' and d['results']==expected and len(d['stageReceipts'])==3,(d['results'],expected);rows.append({'freshInput':inputs,'independentExpected':expected,'actualExecution':d,'actualGrantCount':n+1});print('composed skill 9 stages',i,d['results']['step3'],n+1,'grants',flush=True)
p.stdin.close();p.wait();(o/'composition-assessment.json').write_text(json.dumps({'actualPortableComponentCapsules':[two['digest'],solo['digest']],'composedCapsule':cap,'standaloneProcesses':3,'actualFreshCases':rows},indent=2))
