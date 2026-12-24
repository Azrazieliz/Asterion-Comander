"""Existing actual isolated worker service exposed over test stdio transport."""
import json,sys,tempfile,os,pathlib
from fastapi import FastAPI
from fastapi.testclient import TestClient
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,native_computation_skills
 fixture=json.loads(pathlib.Path(sys.argv[1]).read_text());cap=fixture['capsule']
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
 for i in range(26):native_computation_skills.create('native:dialogue-'+str(i),'Actual isolated fixture artifact '+str(i),cap,0)
 native_computation_skills.create('native:dialogue-0','Actual revision two',cap,1)
 for line in sys.stdin:
  try:
   q=json.loads(line)
   if q['operation']=='catalog':r=client.get(prefix+'/capabilities',headers=headers)
   elif q['operation']=='read':r=client.post(prefix+'/read',headers=headers,json={k:q['plan'][k] for k in ('capability','revision','request_id','inputs')})
   else:raise ValueError('unsupported fixture operation')
   print(json.dumps({'status':r.status_code,'body':r.json()}),flush=True)
  except Exception as exc:print(json.dumps({'status':500,'body':{'error':str(exc)}}),flush=True)
