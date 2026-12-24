"""Authenticated real worker service over stdio with separately authored public HTML transport fixture."""
import json,sys,os
from unittest.mock import patch
from fastapi import FastAPI
from fastapi.testclient import TestClient
from asterion_remote import browser_crawler,control_v2_routes
os.environ['ASTERION_API_TOKEN']='local-fixture-credential-not-real-user-token-123456'
app=FastAPI();app.include_router(control_v2_routes.router);client=TestClient(app);headers={'Authorization':'Bearer '+os.environ['ASTERION_API_TOKEN']};prefix='/api/v1/v2/intelligence';base='https://research.example';pages={base+'/seed':b'<html><body>Yeast raises yield. <a href="/measure-yeast">measured yeast yield</a> <a href="https://elsewhere.example/yield">outside yeast yield</a> <a href="/noise">Terms</a></body></html>',base+'/measure-yeast':b'<html><body>Yeast raises yield. <a href="/method">yeast yield measurement and calibration</a> <a href="/seed">yeast yield index</a></body></html>',base+'/method':b'<html><body>Yeast does not raise yield. Measurement is observed. <a href="/extra">yeast yield depth excess</a></body></html>'}
def fetch(url,limit):
 if url==base+'/robots.txt':return browser_crawler.Fetched(200,b'User-agent: *\nAllow: /\n',{})
 if url not in pages:raise AssertionError('unexpected fetch '+url)
 return browser_crawler.Fetched(200,pages[url],{'content-type':'text/html'})
def valid(url):
 assert url.startswith(base+'/'),url;return ('research.example','8.8.8.8','/')
with patch.object(browser_crawler,'validated_public_https',side_effect=valid),patch.object(browser_crawler,'_fetch',side_effect=fetch):
 for line in sys.stdin:
  try:
   q=json.loads(line)
   if q['operation']=='catalog':r=client.get(prefix+'/capabilities',headers=headers)
   elif q['operation']=='read':r=client.post(prefix+'/read',headers=headers,json={k:q['plan'][k] for k in ('capability','revision','request_id','inputs')})
   else:raise ValueError('unsupported fixture operation')
   print(json.dumps({'status':r.status_code,'body':r.json()}),flush=True)
  except Exception as exc:print(json.dumps({'status':500,'body':{'error':str(exc)}}),flush=True)
