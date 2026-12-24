import os,tempfile,json,pathlib,subprocess,time,sys
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();o=pathlib.Path(sys.argv[2]);o.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory() as tmp:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=tmp+'/skills';os.environ['ASTERION_MODEL_LAB_ROOT']=tmp+'/lab';os.environ['ASTERION_CONTROL_STATE']=tmp+'/pairing';os.environ['ASTERION_API_TOKEN']='local-isolated-dependent-skill-credential'
 from asterion_remote import control_v2_routes,skill_studio,intelligence_services,service_skills
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']}
 cat=client.get('/api/v1/v2/intelligence/capabilities',headers=headers).json();desc={d['id']:d for d in cat['descriptors']}
 seed={'schema':'asterion.control.integration-skill/1','externalEffectsAuthorized':False,'inputSchema':{'type':'object','properties':{},'required':[]},'steps':[{'id':'step1','capability':'laboratory.inventory','revision':desc['laboratory.inventory']['revision'],'bindings':{}}]}
 service_skills.create('fixture:sample-first','Independent example skill',seed);time.sleep(.02)
 receipt=intelligence_services.read(intelligence_services.ReadRequest(capability='skills.catalog',revision=desc['skills.catalog']['revision'],inputs={},request_id='catalog-provenance-01'))
 assert receipt['payload']['items'][0]['id']=='fixture:sample-first'
 p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 q={'operation':'cognition.integration.skill.create','objective':'Create a reusable skill to discover reusable skills and list the Skill Studio definitions, then inspect the first discovered skill and read its exact version and definition.','catalog':cat,'observations':[receipt],'grant':{'memoryBytes':768<<20,'steps':100000,'work':100000}}
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');candidate=res['result'];(o/'candidate.json').write_text(json.dumps(candidate,indent=2));print(candidate['state'],candidate.get('selectedSourceCapabilities'),candidate.get('workflow'),flush=True)
 assert candidate['state']=='typed-workflow-source-proposed' and candidate['selectedSourceCapabilities']==['skills.catalog','skills.inspect'];w=candidate['workflow'];assert w['steps'][1]['bindings']['skill_id']=={'result':{'step':'step1','path':'/payload/items/0/id'}};assert 'skill_id' not in w['inputSchema']['properties'];assert w['observedResultBindingWitnesses'][0]['sampleValueNotCopied']
 # The fixture approval is only within the isolated test database.
 sid='fixture:generated-dependent'; draft=service_skills.create(sid,'Generated dependent skill',w);skill_studio.approve(sid,draft['sha256']);entry=skill_studio.details(sid)
 def run(rid):return service_skills.run(sid,entry['sha256'],entry['version'],entry['approved_ms'],rid,{})
 one=run('dependent-run-first');assert one['state']=='observed';identity1=one['observations'][0]['observation']['payload']['items'][0]['id'];assert one['observations'][1]['observation']['payload']['id']==identity1
 time.sleep(.02);service_skills.create('fixture:sample-new','Independent new skill',seed)
 two=run('dependent-run-second');assert two['state']=='observed';identity2=two['observations'][0]['observation']['payload']['items'][0]['id'];assert two['observations'][1]['observation']['payload']['id']==identity2 and identity1!=identity2
 assert run('dependent-run-first')==one
 record={'nativeCandidate':candidate,'observedPriorReceipt':receipt,'firstRun':one,'secondRun':two,'identities':[identity1,identity2],'runtimeSelectedDifferentValues':True,'exactApprovalFixtureOnly':True,'realUserAuthorityGranted':False,'externalEffectsAuthorized':False};(o/'assessment.json').write_text(json.dumps(record,indent=2));print('Actual dynamically selected:',identity1,identity2,flush=True)
 p.stdin.close();p.wait()
