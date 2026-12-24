"""A single high-level document goal, no operation sequence or graph.
Actual native independently chooses two live source reads, schedules
their frontier, creates a conventional editable report and evidence map
from the actual receipts. Independently decode and verify artifacts."""
import json,pathlib,subprocess,hashlib,sys,tempfile,os,io,zipfile
from fastapi import FastAPI
from fastapi.testclient import TestClient
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve()
cap=ctx['discourse']['nativeComputationSkillCatalog']['portable-chain'];grant={'memoryBytes':768<<20,'steps':1000,'work':2000000,'transitions':12};dialogue_grant={**grant,'work':50000,'transitions':20};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def call(op,**kw):return raw({'operation':'cognition.integration.hybrid_workflow.'+op,'grant':grant,**kw})
def talk(text,ctx,t,catalog=None):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':dialogue_grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 if catalog is not None:q['integrationCatalog']=catalog
 for _ in range(500):
  d=raw(q)
  if d['state'] not in ('suspended','in_progress'):return d
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':dialogue_grant}
 raise AssertionError('conversation did not settle')
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 from asterion_remote import control_v2_routes,native_computation_skills
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence'
 for i in range(4):native_computation_skills.create('native:brief-'+str(i),'Actual isolated fixture artifact '+str(i),cap,0)
 catalog=client.get(prefix+'/capabilities',headers=headers).json()
 office=os.getenv('CONTROL_OFFICE_REPORT')=='1';objective='Create a spreadsheet and presentation comparing paired computer resource health and the current catalog of reusable skills' if office else 'Create a report comparing paired computer resource health and the current catalog of reusable skills'
 built=talk('Build hybrid workflow brief to '+objective,ctx,1,catalog)
 assert built['answers']['status']=='hybrid-workflow-constructed',built.get('answer')
 plan=built['answers']['candidate']['nativeObjectivePlan'];assert not plan['userSuppliedGraph'] and plan['graphNodeCount']==3
 defn=built['context']['discourse']['hybridWorkflowCatalog']['brief']['body']['definition'];nodes=defn['body']['nodes'];assert nodes[-1]['kind']=='report'
 assert {n['descriptor']['id'] for n in nodes if n['kind']=='read'}=={'device.health','skills.catalog'}
 assert set(defn['body']['executionFrontiers'][0])=={n['id'] for n in nodes if n['kind']=='read'} and defn['body']['executionFrontiers'][1]==[nodes[-1]['id']]
 run=talk('Run hybrid workflow brief',built['context'],2);assert run['state']=='awaiting-action' and run['plan']['definition']==defn
 state=call('start',definition=defn,requestId=run['plan']['request_id']);reads=[];iterations=0
 while state['state']!='completed':
  iterations+=1;assert iterations<40,state.get('blocker')
  if state['state'] in ('awaiting-read','awaiting-reads'):
   batch=state['state']=='awaiting-reads';plan_read=state['requests'][-1]['request'] if batch else state['request'];request={k:plan_read[k] for k in ('capability','revision','request_id','inputs')}
   resp=client.post(prefix+'/read',headers=headers,json=request);assert resp.status_code==200,resp.text;receipt=resp.json();reads.append(receipt);source='fixture:'+receipt['requestId']
   if batch:state=call('advance',checkpoint=state['checkpoint'],observations=[{'receipt':receipt,'sourceRoot':source}])
   else:state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot=source)
  else:state=call('advance',checkpoint=state['checkpoint'])
 assert len(reads)==2 and len(state['receipts'])==3;report=state['outputs'][nodes[-1]['id']];assert report['schema']=='asterion.control.source-evidence-document/1' and report['actualConventionalDocumentEncoded'] and not report['publicationAuthorized']
 artifacts={a['filename']:a for a in report['generatedArtifacts']};assert set(artifacts)==({'evidence-report.docx','evidence-report.md','evidence-map.svg','evidence-workbook.xlsx','evidence-brief.pptx'} if office else {'evidence-report.docx','evidence-report.md','evidence-map.svg'})
 if office:assert report['actualEditableOfficeArtifactsEncoded']
 docx=bytes(artifacts['evidence-report.docx']['bytes']);md=artifacts['evidence-report.md']['source'];svg=artifacts['evidence-map.svg']['source']
 with zipfile.ZipFile(io.BytesIO(docx)) as package:xml=package.read('word/document.xml').decode('utf-8')
 health=next(r for r in reads if r['capability']=='device.health');skills=next(r for r in reads if r['capability']=='skills.catalog')
 for receipt in reads:assert receipt['payloadSha256'] in md and receipt['payloadSha256'] in xml
 assert 'native:brief-0' in md and 'native:brief-0' in xml
 assert str(health['payload']['memory']['availableBytes']) in md and str(health['payload']['memory']['availableBytes']) in xml
 assert 'device.health' in svg and 'skills.catalog' in svg
 for name,a in artifacts.items():
  b=bytes(a['bytes']) if 'bytes' in a else a['source'].encode();assert hashlib.sha256(b).hexdigest()==a['sha256'];(out/(('autonomous-office-' if office else 'autonomous-')+name)).write_bytes(b)
 p.stdin.close();p.wait();summary={'originalOwnerObjective':objective,'userSuppliedGraphOrSequence':False,'actualNativeGoalPlan':built['answers']['candidate']['nativeObjectivePlan'],'actualDerivedFrontiers':defn['body']['executionFrontiers'],'actualWorkerObservations':reads,'actualReportReceipt':state['receipts'][-1],'actualGeneratedArtifactHashes':{n:a['sha256'] for n,a in artifacts.items()},'actualDocxPackageReopened':True,'actualObservedResourceAndSkillDataInDocx':True,'actualMarkdownAndSvgChecked':True,'publicationAuthorized':False,'physicalAndroidExecution':False}
 (out/('autonomous-office-workflow-assessment.json' if office else 'autonomous-report-workflow-assessment.json')).write_text(json.dumps(summary,indent=2));print('verified original single natural report goal -> independent live source plan -> actual read frontier -> actual editable Office artifacts with source measurements and provenance')
