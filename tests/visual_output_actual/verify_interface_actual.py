"""One future exact native-host + actual Chromium qualification for a derived
local interface and its primary multi-entity interaction path.
Args: KERNEL CHROMIUM OUT
No app/domain template, example records, network or external model.
"""
from pathlib import Path
import hashlib,json,subprocess,sys
from playwright.sync_api import sync_playwright
kernel,chrome,out=map(lambda s:Path(s).resolve(),sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
objective='Design a dark interactive interface titled "Field observations":\nRecord samples with name required, status (Pending, Verified), amount, collection date, notes. Record sites with name required, capacity. Each sample belongs to a site. Users can review samples, edit samples, search samples, filter samples by status, compare samples. Summarize samples by status. Users can view sites. Never remove samples. Users can remove sites.'
grant={'work':20000,'primitiveWork':1_000_000,'transitions':12,'memoryBytes':96<<20}
q={'operation':'cognition.interact','text':objective,'sourceId':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'objectiveAnalysisAuthorized':True,'language':'en','grant':grant}
p=subprocess.Popen([str(kernel),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
try:
    for _ in range(50):
        p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r;d=r['result']
        if d['state'] not in ('in_progress','suspended'):break
        q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
finally:p.stdin.close();p.wait()
assert d['state']=='answered' and d['answers']['status']=='original-native-document-created',d.get('blocker')
c=d['answers']['candidate'];assert c['sourceKind']=='interaction-design' and not c['actualVisualRenderedInThisRequest']
f=c['generatedFiles'][0];path=out/'field-observations.html';path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=str(chrome),headless=True,args=['--no-sandbox'])
    page=browser.new_page(viewport={'width':1080,'height':800})
    page.add_init_script('window.proofs=[];window.actions=[];document.addEventListener("control-visual-rendered",e=>window.proofs.push(e.detail));document.addEventListener("control-interface-action",e=>window.actions.push(e.detail));')
    page.goto(path.as_uri(),wait_until='load')
    page.wait_for_function('window.proofs.length>0',timeout=20000)
    before=page.evaluate('window.proofs.at(-1)')
    assert before['intentInterpretation']=='interpreted' and before['actualRecordCount']==0 and before['passMeasuredConstraints']
    page.locator('[data-route="view-site"]').click()
    page.get_by_role('button',name='New site',exact=True).first.click()
    page.locator('#field-site-name').fill('West plot')
    page.get_by_role('button',name='Create site',exact=True).click()
    page.locator('[data-route="view-sample"]').click()
    page.get_by_role('button',name='New sample',exact=True).first.click()
    page.locator('#field-sample-name').fill('River edge')
    page.locator('#field-sample-status').select_option('Pending')
    page.locator('#field-sample-amount').fill('3')
    page.get_by_role('button',name='Create sample',exact=True).click()
    assert page.locator('#field-sample-site-reference').get_attribute('aria-invalid')=='true'
    page.locator('#field-sample-site-reference').select_option(label='West plot')
    page.get_by_role('button',name='Create sample',exact=True).click()
    page.get_by_role('button',name='Edit sample',exact=True).click()
    page.locator('#field-sample-status').select_option('Verified')
    page.get_by_role('button',name='Save changes',exact=True).click()
    assert page.get_by_role('button',name='Remove…',exact=True).count()==0
    page.locator('[data-route="overview-sample"]').click()
    assert 'Verified' in page.locator('main').inner_text()
    page.wait_for_function('window.proofs.at(-1).actualRecordCount===2',timeout=15000)
    desktop=page.evaluate('window.proofs.at(-1)');assert desktop['passMeasuredConstraints']
    page.screenshot(path=str(out/'desktop.png'),full_page=True)
    page.set_viewport_size({'width':390,'height':720})
    page.wait_for_function('window.proofs.at(-1).viewport[0]===390',timeout=15000)
    mobile=page.evaluate('window.proofs.at(-1)');assert mobile['passMeasuredConstraints']
    page.screenshot(path=str(out/'mobile.png'),full_page=True)
    actions=page.evaluate('window.actions')
    assert any(v['action']=='create' and not v['accepted'] for v in actions)
    assert any(v['action']=='update' and v['accepted'] for v in actions)
    browser.close()
(out/'assessment.json').write_text(json.dumps({'kernelSha256':hashlib.file_digest(kernel.open('rb'),'sha256').hexdigest(),'initial':before,'desktop':desktop,'mobile':mobile,'actualActions':actions},indent=2))
print('PASS: native original interface objective, actual local UI interactions and desktop/mobile DOM measurements')
