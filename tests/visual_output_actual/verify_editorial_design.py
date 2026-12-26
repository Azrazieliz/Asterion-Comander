"""One independent native-host + actual Chromium gate for editorial composition.
Args: KERNEL CHROMIUM OUT
Two unrelated original objectives exercise one generic component inventor and
layout solver, source coverage, actual bounds, hierarchy and exact undo.
"""
from pathlib import Path
import hashlib,json,subprocess,sys
from playwright.sync_api import sync_playwright
kernel,chrome,out=map(lambda s:Path(s).resolve(),sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
grant={'work':20000,'primitiveWork':1_000_000,'transitions':8,'memoryBytes':96<<20}
def generate(text,name):
    q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'objectiveAnalysisAuthorized':True,'language':'en','grant':grant}
    p=subprocess.Popen([str(kernel),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    try:
        for _ in range(50):
            p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r;d=r['result']
            if d['state'] not in ('in_progress','suspended'):break
            q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
    finally:p.stdin.close();p.wait()
    assert d['state']=='answered' and d['answers']['status']=='original-native-document-created',d.get('blocker')
    c=d['answers']['candidate'];assert c['sourceKind']=='editorial-design' and c['actualDocumentSourceCreated'] and not c['actualVisualRenderedInThisRequest']
    f=c['generatedFiles'][0];path=out/(name+'.html');path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    return path
goals=[
 ('repair', 'Design a compact modern landscape editorial flyer titled "Fix what lasts"; emphasize "Repair window" using this original copy:\n# Fix what lasts\nRepair window: 14–18 January\nBring a lamp, fan, or damaged jacket. A volunteer will inspect it before work begins.\n## How to prepare\n- Disconnect electrical equipment.\n- Bring any spare pieces.\n## Collection\nReserve a slot at the community desk.'),
 ('reading','Design a calm premium portrait typographic poster titled "Winter reading exchange"; emphasize "Open shelf" using this original copy:\n# Winter reading exchange\nOpen shelf: 6 weeks\nTrade a well-loved book for a new discovery.\n## Reading circles\nShare a passage that changed your perspective.\n- No required genre.\n- Keep conversations respectful.\n## Join\nLeave a note at the library front desk.')
]
proofs={}
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=str(chrome),headless=True,args=['--no-sandbox'])
    for name,goal in goals:
        path=generate(goal,name)
        page=browser.new_page(viewport={'width':1000,'height':1000})
        page.add_init_script('window.proofs=[];document.addEventListener("control-visual-rendered",e=>window.proofs.push(e.detail));')
        page.goto(path.as_uri(),wait_until='load')
        page.wait_for_function('window.proofs.length>0',timeout=20000)
        before=page.evaluate('window.proofs.at(-1)')
        assert before['passMeasuredConstraints'],before['actualGeometry']
        assert before['sourceLinesRepresented']==before['sourceLineCount'] and not before['unmappedSourceLines']
        assert len(before['generatedLayoutCandidates'])>=8 and before['actualGeometry']['actualSvgBoundsObserved']
        assert not before['actualGeometry']['clipped'] and not before['actualGeometry']['overlaps'] and not before['actualGeometry']['weakContrast']
        focus=max(before['derivedComponents'],key=lambda x:x['focusMatches'])
        assert focus['focusMatches']>0 and focus['importance']>.5
        svg=page.locator('#art svg').inner_html()
        page.locator('#editorial-component').select_option(focus['id'])
        page.locator('#editorial-priority').select_option('.2')
        page.locator('#editorial-apply').click()
        page.wait_for_function('window.proofs.at(-1).revision.kind==="edit"',timeout=20000)
        revised=page.evaluate('window.proofs.at(-1)')
        assert revised['passMeasuredConstraints'] and revised['originalCopy']==before['originalCopy']
        assert next(x for x in revised['derivedComponents'] if x['id']==focus['id'])['importance']==.2
        page.locator('#editorial-undo').click()
        page.wait_for_function('window.proofs.at(-1).revision.kind==="undo"',timeout=20000)
        assert page.locator('#art svg').inner_html()==svg
        page.screenshot(path=str(out/(name+'.png')),full_page=True)
        proofs[name]={'original':before,'revised':revised,'exactUndoRestored':True};page.close()
    assert proofs['repair']['original']['inferredDesignPolicy']['aspect']!=proofs['reading']['original']['inferredDesignPolicy']['aspect']
    browser.close()
(out/'assessment.json').write_text(json.dumps({'kernelSha256':hashlib.file_digest(kernel.open('rb'),'sha256').hexdigest(),'objectives':proofs},indent=2))
print('PASS: independent editorial objectives, actual readable SVG, complete copy provenance and exact hierarchy undo')
