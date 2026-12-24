"""Original multi-source research goal, actual controlled crawler reads,
resumable claim reasoning and independently reopened conventional document."""
import json,pathlib,subprocess,hashlib,sys,io,zipfile,os,tempfile
from unittest.mock import patch
from fastapi import FastAPI
from fastapi.testclient import TestClient
from asterion_remote import browser_crawler,control_v2_routes
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];out=pathlib.Path(sys.argv[3]).resolve()
urls=['https://example.org/report-a','https://example.net/report-b','https://example.com/report-c','https://example.edu/missing']
html={urls[0]:b'<html><body><p>Orion uses memory.</p><p>Mira owns a radio.</p></body></html>',urls[1]:b'<html><body><p>Orion uses memory.</p><p>Mira does not own a radio.</p></body></html>',urls[2]:b'<html><body><p>Orion uses memory.</p><p>Ada owns a parcel.</p></body></html>'}
def fetch(url,limit):
 if url.endswith('/robots.txt'):return browser_crawler.Fetched(200,b'User-agent: *\nAllow: /\n',{'content-type':'text/plain'})
 if url in html:return browser_crawler.Fetched(200,html[url],{'content-type':'text/html; charset=utf-8'})
 return browser_crawler.Fetched(404,b'',{'content-type':'text/plain'})
grant={'memoryBytes':768<<20,'steps':16384,'work':100000,'transitions':12};dialogue_grant={**grant,'transitions':20};p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def raw(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def call(op,grant_override=None,**kw):return raw({'operation':'cognition.integration.hybrid_workflow.'+op,'grant':grant_override or grant,**kw})
def talk(text,ctx,t,catalog=None):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((str(t)+':'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':dialogue_grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
 if catalog is not None:q['integrationCatalog']=catalog
 for _ in range(500):
  d=raw(q)
  if d['state'] not in ('suspended','in_progress'):return d
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':dialogue_grant}
 raise AssertionError('ordinary chat did not settle')
with tempfile.TemporaryDirectory() as isolated:
 os.environ['ASTERION_SKILL_STUDIO_ROOT']=isolated;os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
 app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';cat=client.get(prefix+'/capabilities',headers=headers).json()
 objective='Research and compare claims in the public sources '+', '.join(urls)+' and create a report on agreements and contradictions'
 built=talk('Build hybrid workflow research-brief to '+objective,ctx,1,cat);assert built['answers']['status']=='hybrid-workflow-constructed',built.get('answer');definition=built['context']['discourse']['hybridWorkflowCatalog']['research-brief']['body']['definition'];nodes=definition['body']['nodes'];assert [n['kind'] for n in nodes]==['read','research-analysis','report'],nodes
 assert nodes[0]['descriptor']['id']=='crawler.research' and set(nodes[0]['inputs']['urls'])==set(urls)
 run=talk('Run hybrid workflow research-brief',built['context'],2);assert run['state']=='awaiting-action';state=call('start',definition=definition,requestId=run['plan']['request_id']);reads=[];iterations=0;renewed=False
 while state['state']!='completed':
  iterations+=1;assert iterations<500,state.get('blocker')
  if state['state']=='awaiting-read':
   request={k:state['request'][k] for k in ('capability','revision','request_id','inputs')}
   with patch.object(browser_crawler,'validated_public_https',lambda *_:None),patch.object(browser_crawler,'_fetch',fetch):resp=client.post(prefix+'/read',headers=headers,json=request)
   assert resp.status_code==200,resp.text;receipt=resp.json();reads.append(receipt);state=call('advance',checkpoint=state['checkpoint'],observation=receipt,sourceRoot='fixture:'+receipt['requestId'])
  elif state.get('blocker',{} ) and state['blocker'].get('kind')=='primitive-grant' and 'DOCX' in state['blocker'].get('basis',''):
   assert state['checkpoint']['body']['next']==2;required=state['blocker']['requestedPrimitiveWork'];state=call('advance',grant_override={**grant,'primitiveWork':required},checkpoint=state['checkpoint']);renewed=True
  else:state=call('advance',checkpoint=state['checkpoint'])
 assert len(reads)==1 and len(state['receipts'])==3 and renewed
 analysis=state['outputs']['analysis'];assert len(analysis['sourceRows'])==3 and len(analysis['failures'])==1 and not analysis['sourceTruthIndependentlyEstablished'];assert any(x['atom']['predicate']=='use' and len({w['sourceRoot'] for w in x['witnesses']})==3 for x in analysis['agreements']);assert any(x['atom']['predicate']=='own' and {w['url'] for w in x['affirmedBy']}=={urls[0]} and {w['url'] for w in x['deniedBy']}=={urls[1]} for x in analysis['oppositions'])
 for claim in analysis['claims']:
  row=next(r for r in reads[0]['payload']['sources'] if r.get('source_url')==claim['url']);a,b=claim['sourceSpan'];assert row['text'].encode()[a:b].decode()==claim['originalSpan'] and hashlib.sha256(row['text'].encode()).hexdigest()==claim['sourceTextSha256'] and claim['sourceReceiptSha256']==reads[0]['payloadSha256']
 report=state['outputs']['report'];artifacts={a['filename']:a for a in report['generatedArtifacts']};docx=bytes(artifacts['evidence-report.docx']['bytes']);md=artifacts['evidence-report.md']['source']
 with zipfile.ZipFile(io.BytesIO(docx)) as package:xml=package.read('word/document.xml').decode('utf-8')
 for text in ['Agreement across independent sources','Opposition across independent sources','Orion uses memory.','Mira does not own a radio.',reads[0]['payloadSha256']]:assert text in xml and text in md,text
 for name,a in artifacts.items():
  b=bytes(a['bytes']) if 'bytes' in a else a['source'].encode();assert hashlib.sha256(b).hexdigest()==a['sha256'];(out/('research-'+name)).write_bytes(b)
 (out/'research-presentation-fixture.json').write_text(json.dumps({'definition':definition,'execution':state,'actualNativeRunResult':run},indent=2))
 p.stdin.close();p.wait();summary={'originalOwnerObjective':objective,'userSuppliedGraphOrSequence':False,'actualDerivedFrontiers':definition['body']['executionFrontiers'],'actualCrawlerObservationCount':len(reads),'actualResearchAnalysis':analysis,'actualReportReceipt':state['receipts'][-1],'actualGeneratedArtifactHashes':{n:a['sha256'] for n,a in artifacts.items()},'explicitPrimitiveGrantRenewed':renewed,'actualDocxPackageReopened':True,'controlledFixtureNetworkOnly':True,'physicalAndroidExecution':False}
 (out/'autonomous-research-workflow-assessment.json').write_text(json.dumps(summary,indent=2));print('verified natural source research goal, actual controlled crawler receipt, native claims and agreement/opposition, explicit codec grant renewal and original source spans in real editable DOCX')
