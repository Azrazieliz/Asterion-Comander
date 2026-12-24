"""Ordinary Chat direct document creation must suspend before actual codec,
retain exact original objective/receipts, and finish only with explicit grant."""
import json,pathlib,subprocess,hashlib,sys,io,zipfile
kernel=pathlib.Path(sys.argv[1]).resolve();ctx=json.loads(pathlib.Path(sys.argv[2]).read_text())['created']['context'];receipt=json.loads(pathlib.Path(sys.argv[3]).read_text());out=pathlib.Path(sys.argv[4]).resolve();p=None
def restart():
 global p
 if p is not None:p.stdin.close();p.wait()
 p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
restart();source='tool:'+hashlib.sha256(receipt['payloadJson'].encode()).hexdigest();plan={'request_id':receipt['requestId'],'capability':receipt['capability'],'revision':receipt['revision'],'access':receipt['access']}
observed=invoke({'operation':'cognition.integration.observe','receipt':receipt,'plan':plan,'sourceRoot':source,'knowledge':ctx['knowledge'],'grant':{'memoryBytes':768<<20}});assert observed['state']=='observed';ctx['knowledge']=observed['knowledge'];ctx['discourse'].pop('pendingIntegrationIntent',None);ctx['discourse']['lastEvidenceObservationKind']='single';ctx['discourse']['lastIntegrationObservation']={'sourceRoot':source,'originalSource':'utterance:'+hashlib.sha256(b'isolated original research objective').hexdigest(),'receipt':receipt}
text='Create a report about the observed sources';grant={'memoryBytes':768<<20,'transitions':12,'work':50000,'steps':16384};q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:ctx[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in ctx}}
for i in range(150):
 d=invoke(q)
 if d['phase']=='integration-document-report':break
 assert d['state'] in ('suspended','in_progress'),d.get('answer');q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
assert d['state']=='suspended' and d['answers']['status']=='original-native-document-resource-suspended' and 'candidate' not in d['answers'];requested=d['blocker']['requestedPrimitiveWork'];cp=d['checkpoint'];identity=d['answers']['documentObjectiveDigest'];restart()
q={'operation':'cognition.interact','checkpoint':cp,'grant':{**grant,'work':requested,'primitiveWork':requested}}
for i in range(150):
 d=invoke(q)
 if d['state'] not in ('suspended','in_progress'):break
 q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':q['grant']}
assert d['state']=='answered' and d['answers']['status']=='original-native-document-created';report=d['answers']['candidate'];assert report['sourceReceiptDigests']==[receipt['payloadSha256']] and report['actualConventionalDocumentEncoded']
art=next(a for a in report['generatedArtifacts'] if a['filename']=='evidence-report.docx');raw=bytes(art['bytes']);assert hashlib.sha256(raw).hexdigest()==art['sha256'];with_package=zipfile.ZipFile(io.BytesIO(raw));xml=with_package.read('word/document.xml').decode();assert receipt['payloadSha256'] in xml and text in xml
p.stdin.close();p.wait();summary={'originalOwnerObjective':text,'exactRetainedObjectiveDigest':identity,'originalReceiptSha256':receipt['payloadSha256'],'actualSuspensionWithoutArtifact':True,'requestedPrimitiveWork':requested,'explicitGrantAfterFreshProcess':True,'actualReopenedDocxSha256':art['sha256'],'externalEffectsAuthorized':False,'physicalAndroidExecution':False};(out/'direct-report-resume-assessment.json').write_text(json.dumps(summary,indent=2));print('verified direct Chat source report suspended truthfully, exact receipt retained across fresh process, actual DOCX reopened after admitted grant')
