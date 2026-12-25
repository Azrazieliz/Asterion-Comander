"""Actual integrated scoped original captures -> native natural-source acquisitions
-> multi-source conditional rule proof. Only the HTTPS transport is a controlled
fixture. No expected semantic atom, rule, training pair, or answer is sent to Control."""
import argparse,hashlib,json,os,pathlib,subprocess
from unittest.mock import patch
from fastapi import FastAPI
from fastapi.testclient import TestClient
from asterion_remote import browser_crawler,control_v2_routes
ap=argparse.ArgumentParser();ap.add_argument('kernel');ap.add_argument('output');ap.add_argument('--with-report',action='store_true');args=ap.parse_args()
proc=subprocess.Popen([args.kernel,'--host-continuation'],stdin=-1,stdout=-1,text=True)
def native(q):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r['ok'],r;return r['result']
base='https://records.example'; docs={'policy':'If a device serves a city, the city trusts the device.','commissioning':'Atlas serves Paris. Atlas is a device.','register':'Paris is a city.','separate':'Paris does not trust Atlas.'}; scope={base+'/'+key:value for key,value in docs.items()}
def fetch(url,limit):
 if url==base+'/robots.txt':return browser_crawler.Fetched(200,b'User-agent: *\nAllow: /\n',{})
 assert url in scope,url
 return browser_crawler.Fetched(200,('<html><body>'+scope[url]+'</body></html>').encode(),{'content-type':'text/html; charset=utf-8'})
def allowed(url):
 assert url.startswith(base+'/'),url;return ('records.example','8.8.8.8','/')
try:
 os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456';app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';desc=next(d for d in client.get(prefix+'/capabilities',headers=headers).json()['descriptors'] if d['id']=='crawler.scoped_capture')
 with patch.object(browser_crawler,'validated_public_https',side_effect=allowed),patch.object(browser_crawler,'_fetch',side_effect=fetch):
  obs=[]
  for i,url in enumerate(scope):
   reply=client.post(prefix+'/read',headers=headers,json={'capability':desc['id'],'revision':desc['revision'],'request_id':f'original-policy-{i}','inputs':{'url':url,'same_origin':base,'text_limit':3000}});assert reply.status_code==200,reply.text;obs.append(reply.json())
 objective='Does Paris trust Atlas under the original policy, and is there a contrary report?';req={'operation':'cognition.integration.hybrid_workflow.research_start','objective':objective,'observations':obs};grants=[]
 r=native(req)
 for _ in range(512):
  if r['state']=='completed':break
  cp=r['checkpoint'];joint=cp['body'].get('jointProofCursor') or {};grants.append({'nextOriginal':cp['body']['nextSource'],'jointPhase':joint.get('phase')})
  # The first actual proof stage uses small metered quanta; full source parse
  # grants remain large enough to avoid retesting the same parse repeatedly.
  work=2 if cp['body']['nextSource']==len(docs) else 50000
  r=native({'operation':'cognition.integration.hybrid_workflow.research_advance','checkpoint':cp,'grant':{'work':work,'memoryBytes':768<<20}})
 assert r['state']=='completed',r.get('blocker');cp=r['crossSourceProof'];assert cp['independentlyReplayed'] and not cp['sourceTruthIndependentlyEstablished'],(cp,[(v['originalSpan'],v['atom']) for v in r['claims']])
 conclusions=[v for v in cp['crossSourceDerivations'] if v['conditionalConclusion']=={'predicate':'trust','arguments':['paris','atlas'],'negative':False}];assert conclusions,cp
 byid={s['sourceRoot']:s['url'] for s in r['sourceRows']};used={byid[w['sourceRoot']] for w in conclusions[0]['originalSupports']};assert used=={base+'/policy',base+'/commissioning',base+'/register'},used
 assert any(c['url']==base+'/separate' and c['atom']=={'predicate':'trust','arguments':['paris','atlas'],'negative':True} for c in r['claims']),r['claims']
 assert any(g['jointPhase']=='verify' for g in grants) and not r['sourceTruthIndependentlyEstablished'] and not r['externalEffectsAuthorized']
 out={'originalObjective':objective,'independentlyWrittenDocuments':scope,'acquiredOriginalWorkerReceipts':obs,'actualNativeResearch':r,'actualCursorPhases':grants,'noSemanticRuleOrExpectedConclusionSent':True,'actualPinnedKernelSha256':hashlib.file_digest(open(args.kernel,'rb'),'sha256').hexdigest(),'controlledTransportOnly':True,'physicalAndroidExecution':False,'sourceTruthEstablished':False}
 if args.with_report:
  import io,zipfile,xml.etree.ElementTree as ET
  reconciled=r['crossSourceSynthesis'];assert any(f['status']=='direct-source-opposes-conditional-derivation' and f['signature']=={'predicate':'trust','arguments':['paris','atlas']} for f in reconciled['findings']),reconciled
  report=native({'operation':'cognition.integration.report','objective':'Create an editable report answering: '+objective,'observations':obs,'researchAnalyses':[r],'grant':{'memoryBytes':768<<20,'primitiveWork':50000000}})
  assert report['actualConventionalDocumentEncoded'] and not report['publicationAuthorized'];arts={a['filename']:a for a in report['generatedArtifacts']};raw=bytes(arts['evidence-report.docx']['bytes']);md=arts['evidence-report.md']['source']
  assert hashlib.sha256(raw).hexdigest()==arts['evidence-report.docx']['sha256']
  tree=ET.fromstring(zipfile.ZipFile(io.BytesIO(raw)).read('word/document.xml'));txt=' '.join(t.text or '' for t in tree.iter() if t.tag.rsplit('}',1)[-1]=='t')
  for term in ('Direct report contradicts a conditional inference','Paris does not trust Atlas.',docs['policy'],'Atlas serves Paris.','Paris is a city.',base+'/separate',base+'/policy'):
   assert term in txt and term in md,term
  destination=pathlib.Path(args.output).with_suffix('.docx');destination.write_bytes(raw);out['verifiedEditableConditionalResearchDocument']={'filename':destination.name,'sha256':hashlib.sha256(raw).hexdigest(),'independentlyReopened':True,'directAndDerivedEvidenceAndOriginalCitationsPresent':True,'publicationAuthorized':False}
 pathlib.Path(args.output).write_text(json.dumps(out,indent=2));print('verified original natural-language policy, field evidence and independent contrary source, actual separate native proof over three original sources; no rule supplied')
finally:proc.stdin.close();proc.wait()
