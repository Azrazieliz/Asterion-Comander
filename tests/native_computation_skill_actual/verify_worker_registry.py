import json,pathlib,subprocess,hashlib,sys,tempfile,os
kernel=pathlib.Path(sys.argv[1]).resolve();solver=json.loads(pathlib.Path(sys.argv[2]).read_text());solver_report=json.loads(pathlib.Path(sys.argv[3]).read_text());chain=json.loads(pathlib.Path(sys.argv[4]).read_text());out=pathlib.Path(sys.argv[5]).resolve();out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated
 from asterion_remote import native_computation_skills as registry,skill_studio
 # Solver capsule's content exceeds the legacy 32k definition size; the
 # existing Skill Studio stores a compact versioned artifact reference.
 size=len(registry._canonical(solver));assert size>32000
 sid='native:portable-solver';draft=registry.create(sid,'Portable native instrument constraint solver',solver,0);assert draft['state']=='draft' and draft['version']==1
 assert any(row['id']==sid for row in skill_studio.index()['items'])
 assert registry.load(sid,draft['version'],draft['sha256'])['capsule']==solver
 try:registry.load_approved(sid,draft['version'],draft['sha256'],1);raise AssertionError('unapproved registered skill loaded')
 except PermissionError:pass
 # Existing owner approval mechanism exercised ONLY in isolated fixture
 # store; never grants real owner authority in production.
 skill_studio.approve(sid,draft['sha256']);entry=skill_studio.details(sid);approved=registry.load_approved(sid,entry['version'],entry['sha256'],entry['approved_ms']);assert approved['capsule']==solver and approved['exactApprovedPortableDefinitionObserved'] and not approved['nativeProgramExecutedByWorker']
 # The stored capsule is actually executed through a fresh native kernel,
 # not by worker eval, shell, Python runtime or a copied result.
 case=solver_report['actualStandaloneConstraintCases'][0];p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 def call(q):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
 d=call({'operation':'cognition.integration.native_skill.start','capsule':approved['capsule'],'requestId':'registry-fresh-native-run','inputs':{'step1':{'problem':case['input']}},'grant':{'memoryBytes':768<<20}})
 for i in range(500):
  d=call({'operation':'cognition.integration.native_skill.resume','checkpoint':d['checkpoint'],'grant':{'memoryBytes':768<<20,'steps':1000}})
  if d['state']!='suspended':break
 assert d['state']=='completed' and {r['id']:r['value'] for r in d['results']['step1']['assignment']} in case['independentlyEnumeratedSolutions'];p.stdin.close();p.wait()
 # A changed exact version is a new draft and cannot inherit an old
 # approval. An immutable historical artifact remains retained.
 nextdraft=registry.create(sid,'Replacement native computation graph',chain,1);assert nextdraft['state']=='draft' and nextdraft['version']==2 and nextdraft['artifactSha256']!=draft['artifactSha256']
 try:registry.load_approved(sid,entry['version'],entry['sha256'],entry['approved_ms']);raise AssertionError('prior approval followed new version')
 except ValueError:pass
 try:registry.create(sid,'Wrong stale replacement',solver,1);raise AssertionError('stale version accepted')
 except ValueError:pass
 assert skill_studio.versions(sid)['current_version']==2;historical=skill_studio.versions(sid)['versions'];assert {row['version'] for row in historical}=={1,2}
 # Tampered artifact bytes cannot be loaded as the pinned original.
 db=skill_studio._db();try_raw=registry._canonical(chain)+b' ';db.execute('UPDATE native_skill_capsule_artifacts SET capsule=? WHERE artifact_sha256=?',(try_raw,nextdraft['artifactSha256']));db.close()
 try:registry.load(sid,nextdraft['version'],nextdraft['sha256']);raise AssertionError('tampered source bytes accepted')
 except ValueError as exc:assert 'identity_changed' in str(exc)
 report={'schema':'asterion.control.native-skill-registry-assessment/1','isolatedWorkerStoreOnly':True,'existingSkillStudioStorageUsed':True,'originalArtifactBytes':size,'firstDraft':draft,'actualLoadedApprovalIdentity':{k:approved[k] for k in ('skillId','version','revision','approvalMs','artifactSha256','exactApprovedPortableDefinitionObserved','nativeProgramExecutedByWorker')},'actualFreshNativeExecution':d,'nextDraft':nextdraft,'historicalVersions':historical,'changedVersionDidNotInheritApproval':True,'staleVersionRejected':True,'tamperedArtifactRejected':True,'noRealUserApprovalGranted':True,'workerExecutesNativePrograms':False,'externalEffectsAuthorized':False};(out/'worker-registry-assessment.json').write_text(json.dumps(report,indent=2));print('actual versioned native portable skill storage -> fixture exact approval -> fresh native execution; oversized source retained, version invalidation and tamper rejection',flush=True)
