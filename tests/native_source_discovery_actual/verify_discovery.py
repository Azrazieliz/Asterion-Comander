"""Actual authenticated worker capture + native evidence-directed next frontier.
Controlled independent HTML with no external network; actual crawler parsing,
robots and TLS target decision boundary exercised, transport fixture only."""
import hashlib,json,pathlib,subprocess,sys,os
from unittest.mock import patch
from fastapi import FastAPI
from fastapi.testclient import TestClient
from asterion_remote import browser_crawler,control_v2_routes
kernel=sys.argv[1];out=pathlib.Path(sys.argv[2]);proc=subprocess.Popen([kernel] if '--module' in sys.argv else [kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def native(q,expected=True):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r['ok']==expected,r;return r.get('result',r.get('error'))
os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456';app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';base='https://research.example';root=base+'/seed'
pages={root:b'<html><body>The original indexes <a href="/measure-yeast">measured yeast yield</a> <a href="/noise">Terms and privacy</a> <a href="https://outside.example/yeast">independent yeast yield</a> <a href="/redirect-yeast">external yeast yield</a></body></html>',base+'/measure-yeast':b'<html><body>Yeast raises yield. <a href="/method">yeast yield measurement and calibration</a> <a href="/seed#loop">yeast yield index</a> <a href="/measure-yeast#dup">yeast yield self duplicate</a></body></html>',base+'/method':b'<html><body>Yeast raises yield. The measurement procedure was recorded. <a href="/other">yeast yield depth excess</a></body></html>'}
seen=[]
def fetch(url,limit):
 seen.append(url)
 if url==base+'/robots.txt':return browser_crawler.Fetched(200,b'User-agent: *\nAllow: /\n',{})
 if url==base+'/redirect-yeast':return browser_crawler.Fetched(302,b'',{'location':'https://outside.example/redirected'})
 if url not in pages:raise AssertionError('unexpected fetch '+url)
 return browser_crawler.Fetched(200,pages[url],{'content-type':'text/html; charset=utf-8'})
def valid(url):
 assert url.startswith(base+'/'),url;return ('research.example','8.8.8.8','/')
catalog=client.get(prefix+'/capabilities',headers=headers).json();desc=next(d for d in catalog['descriptors'] if d['id']=='crawler.scoped_capture')
objective='Research measured yeast yield and calibration';scope={'schema':'asterion.control.reviewed-public-discovery-scope/1','originalObjective':objective,'origin':base,'seedUrls':[root],'maxPages':5,'maxDepth':2,'sameOriginOnly':True,'externalEffectsAuthorized':False}
review=native({'operation':'cognition.integration.discovery.scope','reviewedScope':scope});assert review['state']=='review-required' and not review['authorityGranted'];q={'operation':'cognition.integration.discovery.plan','objective':objective,'reviewedScope':scope,'reviewedScopeSha256':review['scopeSha256'],'observations':[]}
with patch.object(browser_crawler,'validated_public_https',side_effect=valid),patch.object(browser_crawler,'_fetch',side_effect=fetch):
 for n in range(5):
  p=native(q)
  if p['state']=='frontier-exhausted':break
  picked=p['nextCandidates'][0];assert picked['origin']==base
  response=client.post(prefix+'/read',headers=headers,json={'capability':desc['id'],'revision':desc['revision'],'request_id':f'discovery-fixture-{n}','inputs':{'url':picked['url'],'same_origin':base,'text_limit':3000}});assert response.status_code==200,response.text
  q['observations'].append(response.json())
 p=native(q);assert p['state']=='frontier-exhausted' and len(p['actualCompletedObservations'])==4,p
 expected={root,base+'/measure-yeast',base+'/method',base+'/redirect-yeast'};assert {x for x in seen if not x.endswith('/robots.txt')}==expected,seen
 assert any(x.get('actualErrorCode')==403 for x in p['actualCompletedObservations']);assert len(p['crossOriginProposals'])==1 and p['crossOriginProposals'][0]['url']=='https://outside.example/yeast';assert all(not x.startswith('https://outside.example') for x in seen)
 original=q['observations'][0]['payload'];link=original['links'][0];assert original['text'][link['anchorStart']:link['anchorEnd']]==link['anchorText']=='measured yeast yield'
 bad={**q,'reviewedScope':{**scope,'maxPages':16}};native(bad,False);native({**q,'observations':q['observations']+q['observations'][:1]},False)
 badreceipt=json.loads(json.dumps(q['observations'][0]));badreceipt['payload']['links'][0]['anchorText']='invented';badreceipt['payloadJson']=json.dumps(badreceipt['payload'],sort_keys=True,separators=(',',':'),ensure_ascii=False);badreceipt['payloadSha256']=hashlib.sha256(badreceipt['payloadJson'].encode()).hexdigest();native({**q,'observations':[badreceipt]},False)
 assert client.post(prefix+'/read',json={'capability':desc['id'],'revision':desc['revision'],'request_id':'unauthenticated-fixture','inputs':{'url':root,'same_origin':base}}).status_code in (401,403)
 proc.stdin.close();proc.wait();out.write_text(json.dumps({'actualReviewedScope':review,'actualFinalNativeFrontier':p,'actualWorkerReceipts':q['observations'],'actualTransportCalls':seen,'actualIndependentPageContentUsed':True,'workerTransportFixture':True,'actualPublicInternetAccess':False,'outsideOriginNotFetched':True,'actualNativeAnchorWitnessValidation':True,'actualRetainedFailure':True,'scopeModificationRejected':True,'forgedAnchorRejected':True,'externalEffectsAuthorized':False,'physicalAndroidExecution':False},indent=2));print('verified native selected three actual relevant same-origin pages and recorded blocked redirect; exact anchor provenance, bounded frontier/depth/cycles, cross-origin proposals not fetched, unauthorized and forged evidence rejected')
