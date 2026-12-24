import json,pathlib,subprocess,hashlib,os,tempfile,sys
from unittest.mock import patch
from fastapi import HTTPException
kernel=pathlib.Path(sys.argv[1]).resolve();context_path=pathlib.Path(sys.argv[2]);o=pathlib.Path(sys.argv[3]);o.mkdir(parents=True,exist_ok=True)
from asterion_remote import browser_crawler,intelligence_services
html={'https://example.org/report-a':b'<html><head><title>Report A</title></head><body><p>Orion uses memory.</p><p>Mira owns a radio.</p></body></html>','https://example.net/report-b':b'<html><head><title>Report B</title></head><body><p>Orion uses memory.</p><p>Mira does not own a radio.</p></body></html>','https://example.com/report-c':b'<html><head><title>Report C</title></head><body><p>Orion uses memory.</p><p>Ada owns a parcel.</p></body></html>'}
def fetch(url,limit):
 if url.endswith('/robots.txt'):return browser_crawler.Fetched(200,b'User-agent: *\nAllow: /\n',{'content-type':'text/plain'})
 if url in html:return browser_crawler.Fetched(200,html[url],{'content-type':'text/html; charset=utf-8'})
 return browser_crawler.Fetched(404,b'',{'content-type':'text/plain'})
cat=intelligence_services.catalog();desc=next(d for d in cat['descriptors'] if d['id']=='crawler.research')
with patch.object(browser_crawler,'validated_public_https',lambda *_:None),patch.object(browser_crawler,'_fetch',fetch):
 receipt=intelligence_services.read(intelligence_services.ReadRequest(capability='crawler.research',revision=desc['revision'],inputs={'urls':list(html)+['https://example.edu/missing'],'terms':['memory','radio']},request_id='research-claims-actual'))
 assert receipt['payload']['captured']==3 and receipt['payload']['requested']==4 and receipt['payload']['sources'][3]['ok']==False
 for row in receipt['payload']['sources'][:3]:assert row['content_sha256']==hashlib.sha256(html[row['source_url']]).hexdigest()
(o/'receipt.json').write_text(json.dumps(receipt,indent=2));ctx=json.loads(context_path.read_text())['context'];p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
source='tool:'+hashlib.sha256(receipt['payloadJson'].encode()).hexdigest();plan={'request_id':receipt['requestId'],'capability':receipt['capability'],'revision':receipt['revision'],'access':receipt['access']}
observed=invoke({'operation':'cognition.integration.observe','receipt':receipt,'plan':plan,'sourceRoot':source,'knowledge':ctx['knowledge'],'grant':{'memoryBytes':768<<20}});assert observed['state']=='observed';ctx['knowledge']=observed['knowledge'];ctx['discourse'].pop('pendingIntegrationIntent',None);ctx['discourse']['lastEvidenceObservationKind']='single';ctx['discourse']['lastIntegrationObservation']={'sourceRoot':source,'originalSource':'utterance:'+hashlib.sha256(b'isolated original research objective').hexdigest(),'receipt':receipt}
text='Compare the claims from these research sources. Where do they agree or disagree?';grant={'memoryBytes':768<<20,'transitions':12,'work':100000,'steps':16384};q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'integrationCatalog':cat,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
for i in range(150):
 d=invoke(q)
 if d['state'] not in ('suspended','in_progress'):break
 q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 print('continuation',i,d['phase'],str(d['answers'].get('nextSource')) if isinstance(d['answers'],dict) else '',flush=True)
(o/'result.json').write_text(json.dumps({k:d[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked')},indent=2));print(json.dumps({'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'agreements':len(d['answers'].get('agreements',[])),'oppositions':len(d['answers'].get('oppositions',[])),'coverage':d['answers'].get('coverage')}),flush=True)
a=d['answers'];assert d['state']=='answered' and a['status']=='research-claim-comparison-completed' and len(a['sourceRows'])==3 and len(a['failures'])==1 and not a['sourceTruthIndependentlyEstablished'];assert any(x['atom']['predicate']=='use' and len({w['sourceRoot'] for w in x['witnesses']})==3 for x in a['agreements']);assert any(x['atom']['predicate']=='own' and {w['url'] for w in x['affirmedBy']}=={'https://example.org/report-a'} and {w['url'] for w in x['deniedBy']}=={'https://example.net/report-b'} for x in a['oppositions'])
p.stdin.close();p.wait()
