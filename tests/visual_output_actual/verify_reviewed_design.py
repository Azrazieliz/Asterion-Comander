"""Qualify reviewed document geometry -> native editable redesign -> local SVG.
Args: KERNEL CHROMIUM ORIGINAL_DOCUMENT_PROJECTION OUT [PAGE]
The input is an actual PDF render/text-layer projection from the existing
project_pdf.py helper; this gate runs native source perception, not an authored
diagram node/edge fixture. No external model or image reconstruction is used.
"""
from pathlib import Path
import hashlib,json,subprocess,sys
from playwright.sync_api import sync_playwright
kernel,chrome,original,out=map(lambda s:Path(s).resolve(),sys.argv[1:5]);out.mkdir(parents=True,exist_ok=True)
page_number=int(sys.argv[5]) if len(sys.argv)>5 else 1
doc=json.loads(original.read_text())
doc['pages']=[v for v in doc['pages'] if v['page']==page_number]
assert doc['pages'],'select an actual projected page'
grant={'work':20000,'primitiveWork':4_000_000,'transitions':12,'memoryBytes':192<<20}
p=subprocess.Popen([str(kernel),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def send(q):
    p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r;return r['result']
try:
    observation=send({'operation':'cognition.vision.document_diagram_topology','document':doc,'grant':grant})
    source=observation['reviewedSourceProjection']
    assert source['kind']=='local-image-measurement' and source['facts']
    actual=observation['actualPages'][0]
    assert len(actual['sourceFramedNodeCandidates'])>=2 and actual['sourceConnectionHypotheses']
    title='Redesign the reviewed original document diagram as a readable dark visual layout from page '+str(page_number)+'. Emphasize the conditional source connections.'
    q={'operation':'cognition.interact','text':title,'sourceId':'utterance:'+hashlib.sha256(title.encode()).hexdigest(),'objectiveAnalysisAuthorized':True,'language':'en','reviewedSources':[source],'grant':grant}
    for _ in range(50):
        d=send(q)
        if d['state'] not in ('in_progress','suspended'):break
        q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
finally:p.stdin.close();p.wait()
assert d['state']=='answered' and d['answers']['status']=='original-native-document-created',d.get('blocker')
c=d['answers']['candidate'];assert c['sourceKind']=='reviewed-visual-design' and not c['actualVisualRenderedInThisRequest'] and not c['externalEffectsAuthorized']
f=c['generatedFiles'][0];path=out/'reviewed-design.html';path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=str(chrome),headless=True,args=['--no-sandbox'])
    page=browser.new_page(viewport={'width':1100,'height':1000})
    page.add_init_script('window.proofs=[];document.addEventListener("control-visual-rendered",e=>window.proofs.push(e.detail));')
    page.goto(path.as_uri(),wait_until='load')
    page.wait_for_function('window.proofs.length>0',timeout=30000)
    before=page.evaluate('window.proofs.at(-1)')
    assert before['passMeasuredConstraints'],before['actualGeometry']
    assert before['sourceRoots']==[source['sourceRoot']]
    assert before['originalSourceNodesRepresented']==len(actual['sourceFramedNodeCandidates'])
    assert len(before['originalRelations'])==len(actual['sourceConnectionHypotheses'])
    assert not before['worldTruthEstablished'] and all(not e['semanticDependencyEstablished'] for e in before['originalRelations'])
    assert before['actualGeometry']['actualSvgBoundsObserved']
    assert not before['actualGeometry']['connectorRoutesThroughUnrelatedComponents']
    assert len(before['layoutCandidates'])>1 and not before['originalPixelsReconstructed']
    svg=page.locator('#art svg').inner_html()
    component=before['derivedConceptComponents'][0]['id']
    page.locator('#reviewed-design-component').select_option(component)
    page.locator('#reviewed-design-priority').select_option('.95')
    page.locator('#reviewed-design-apply').click()
    page.wait_for_function('window.proofs.at(-1).revision.kind==="edit"',timeout=30000)
    after=page.evaluate('window.proofs.at(-1)')
    assert after['passMeasuredConstraints'] and after['sourceNodeLineage']==before['sourceNodeLineage'] and after['originalRelations']==before['originalRelations']
    assert next(v for v in after['derivedConceptComponents'] if v['id']==component)['priority']==.95
    page.locator('#reviewed-design-undo').click()
    page.wait_for_function('window.proofs.at(-1).revision.kind==="undo"',timeout=30000)
    assert page.locator('#art svg').inner_html()==svg
    page.screenshot(path=str(out/'reviewed-design.png'),full_page=True)
    browser.close()
(out/'assessment.json').write_text(json.dumps({'kernelSha256':hashlib.file_digest(kernel.open('rb'),'sha256').hexdigest(),'sourceRoot':source['sourceRoot'],'originalDocumentSha256':doc['documentSha256'],'before':before,'after':after,'exactUndoRestored':True},indent=2))
print('PASS: actual reviewed document perception to native source-linked editable visual, real local SVG and exact undo')
