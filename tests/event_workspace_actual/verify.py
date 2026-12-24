"""Actual browser qualification of source-derived persistent event workspace.
Usage: verify.py KERNEL ORIGINAL_EVENT_CHAT_RESULT OUTDIR [CHROMIUM]
The prior candidate was independently constructed by native ordinary Chat;
new native natural objective derives task-specific form/navigation source from
its contract and inputs. Chromium exercises the generated real local service.
"""
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import re
import sys
import urllib.request
from playwright.sync_api import sync_playwright,expect

kernel, previous, out=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve(),Path(sys.argv[3]).resolve()
out.mkdir(parents=True,exist_ok=True)
prior=json.loads(previous.read_text())['answers']['candidate'];objective='Turn the first project into a browser workspace.'
q={'operation':'cognition.engineering.project.event-workspace','objective':objective,'sourceRoot':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'projects':[{'label':'first project','candidate':prior}],'grant':{'memoryBytes':768<<20,'steps':100000}}
proc=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);d=json.loads(proc.stdout.splitlines()[0]);assert d['ok'],d.get('error');candidate=d['result'];assert candidate['state']=='native-event-workspace-source-proposed',json.dumps(candidate)[:3000]
(out/'candidate.json').write_text(json.dumps(candidate,indent=2));plan=candidate['interfacePlan'];assert len(plan['stages'])==4 and candidate['program']==prior['program']
for f in candidate['generatedFiles']:
    path=out/f['path'];path.parent.mkdir(parents=True,exist_ok=True);path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
subprocess.run([sys.executable,'-m','py_compile',out/'source_program.py',out/'event_store.py',out/'workspace_server.py'],check=True)
subprocess.run(['node','--check',out/'web/workspace.js'],check=True)
db=out/'isolated.sqlite3';db.unlink(missing_ok=True)
server=subprocess.Popen([sys.executable,'workspace_server.py','--database',str(db),'--port','0'],cwd=out,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
ready=server.stdout.readline().strip();assert ready.startswith('READY ');url='http://127.0.0.1:'+ready.split()[1]

def state():
    with urllib.request.urlopen(url+'/api/state') as response:return json.load(response)

def stage(kind):return next(r for r in plan['stages'] if r['kind']==kind)
def independent(kind,raw,override=None):
    p=raw['problem'];s1,d2,d3=p['stage1'],p['stage2']['dependencyValues'],p['stage3']['dependencyValues'];local=s1['local'] if override is None else override;d1=s1['dependencyValues']
    if kind in ('quotation','settlement'):
        a=local+sum(d1);b=a+(max(d2) if d2 else 0);c=b-sum(d3)
    else:
        a=local+(max(d1) if d1 else 0);b=a+sum(d2);c=b+sum(d3)
    return {'stage1':a,'stage2':b,'stage3':c}

browser_path=sys.argv[4] if len(sys.argv)>4 else '/usr/bin/chromium';events=[];page_errors=[]
try:
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path=browser_path,headless=True,args=['--no-sandbox','--disable-dev-shm-usage'])
        page=browser.new_page(viewport={'width':1366,'height':850});page.on('pageerror',lambda e:page_errors.append(str(e)));page.goto(url,wait_until='networkidle');page.wait_for_selector('[data-kind="quotation"]');assert page.locator('[data-kind]').count()==4
        # A dependent stage may be explored but its commit is unavailable
        # until the original referenced event result exists.
        page.locator('[data-kind="adjustment"]').click();assert page.locator('#commit').is_disabled();assert 'Awaiting Quotation' in page.locator('#dependency-status').inner_text();assert page.locator('[data-bound-path="/problem/stage1/local"]').count()==1;assert page.locator('input[data-path="/problem/stage1/local"]').count()==0
        page.locator('[data-kind="quotation"]').click();assert page.locator('#commit').is_enabled();assert page.locator('#stage-title').inner_text()=='Quotation'
        raw=copy.deepcopy(stage('quotation')['defaultSourceInput']);raw['problem']['stage1']['local']=47;page.locator('input[data-path="/problem/stage1/local"]').fill('47')
        # Add an actual collection element through the per-source field UI.
        array=page.locator('fieldset').filter(has=page.locator('legend',has_text='Stage1'))
        # Scope the add control by the nearest Stage1 fieldset, not a generic JSON editor.
        add=page.locator('fieldset').filter(has=page.locator('legend',has_text='Stage1')).last.get_by_role('button',name='Add DependencyValues',exact=True)
        if add.count()!=1:
            add=page.locator('fieldset').filter(has=page.locator('legend',has_text='Stage1')).last.locator('button').filter(has_text='Add DependencyValues')
        count=len(raw['problem']['stage1']['dependencyValues']);add.click();new_path=f'/problem/stage1/dependencyValues/{count}';page.locator(f'input[data-path="{new_path}"]').fill('13');raw['problem']['stage1']['dependencyValues'].append(13)
        # Another tab retains revision 0. First submission commits over real HTTP.
        stale=browser.new_page(viewport={'width':1100,'height':800});stale.goto(url,wait_until='networkidle');stale.wait_for_selector('[data-kind="quotation"]');stale.locator('[data-kind="quotation"]').click();
        page.locator('#commit').click();expect(page.locator("#revision")).to_have_text("1");first=state();expected=independent('quotation',raw);assert first['latest']['quotation']['result']==expected and first['history'][0]['event']['input']==raw;events.append({'kind':'quotation','actual':first['latest']['quotation']['result'],'expectedIndependent':expected})
        assert page.locator('#history li').count()==1 and 'Committed' in page.locator('#event-status').inner_text()
        stale.locator('#commit').click();expect(stale.locator("#event-status")).to_contain_text(re.compile("conflict",re.I));assert state()['revision']==1 and stale.locator('#revision').inner_text()=='1';stale.close()
        # Independent review branch is available immediately after quotation;
        # its bound local field must use quote stage1, not the user default.
        page.locator('[data-kind="review"]').click();assert page.locator('#commit').is_enabled();value=expected['stage1'];assert str(value) in page.locator('[data-bound-path="/problem/stage1/local"]').inner_text();review_raw=stage('review')['defaultSourceInput'];review_expected=independent('review',review_raw,value);page.locator('#commit').click();expect(page.locator("#revision")).to_have_text("2");actual=state();assert actual['latest']['review']['result']==review_expected;events.append({'kind':'review','actual':actual['latest']['review']['result'],'expectedIndependent':review_expected})
        page.locator('[data-kind="settlement"]').click();assert page.locator('#commit').is_disabled();page.locator('[data-kind="adjustment"]').click();assert page.locator('#commit').is_enabled();bound=expected['stage3'];assert str(bound) in page.locator('[data-bound-path="/problem/stage1/local"]').inner_text();adjust_expected=independent('adjustment',stage('adjustment')['defaultSourceInput'],bound);page.locator('#commit').click();expect(page.locator("#revision")).to_have_text("3");actual=state();assert actual['latest']['adjustment']['result']==adjust_expected;events.append({'kind':'adjustment','actual':actual['latest']['adjustment']['result'],'expectedIndependent':adjust_expected})
        page.locator('[data-kind="settlement"]').click();assert page.locator('#commit').is_enabled();settle_expected=independent('settlement',stage('settlement')['defaultSourceInput'],adjust_expected['stage2']);page.locator('#commit').click();expect(page.locator("#revision")).to_have_text("4");actual=state();assert actual['latest']['settlement']['result']==settle_expected;events.append({'kind':'settlement','actual':actual['latest']['settlement']['result'],'expectedIndependent':settle_expected})
        assert page.locator('#history li').count()==4;page.screenshot(path=out/'desktop.png',full_page=True)
        desktop=page.evaluate('({viewport:innerWidth,scrollWidth:document.documentElement.scrollWidth,stageButtons:document.querySelectorAll("[data-kind]").length})');assert desktop['scrollWidth']<=desktop['viewport']+1
        mobile=browser.new_page(viewport={'width':430,'height':780},is_mobile=True,has_touch=True);mobile.goto(url,wait_until='networkidle');mobile.wait_for_selector('[data-kind="settlement"]');assert mobile.locator('#revision').inner_text()=='4';mobile.locator('[data-kind="settlement"]').click();assert str(settle_expected['stage3']) in mobile.locator('#result-values').inner_text();mobile.screenshot(path=out/'mobile.png',full_page=True);mobile_geometry=mobile.evaluate('({viewport:innerWidth,scrollWidth:document.documentElement.scrollWidth,stageButtons:document.querySelectorAll("[data-kind]").length})');assert mobile_geometry['scrollWidth']<=mobile_geometry['viewport']+1;assert not page_errors,page_errors;browser.close()
finally:
    server.terminate();server.wait(timeout=10)
# Actual HTTP server restart opens exactly the persistent original state.
server=subprocess.Popen([sys.executable,'workspace_server.py','--database',str(db),'--port','0'],cwd=out,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
ready=server.stdout.readline().strip();url='http://127.0.0.1:'+ready.split()[1]
try:assert state()['revision']==4 and len(state()['history'])==4 and state()['latest']['settlement']['result']==settle_expected
finally:server.terminate();server.wait(timeout=10)
report={'originalObjective':objective,'originalNativeProgramDigest':plan['programDigest'],'nativeInterfacePlan':plan,'actualChromiumRendered':True,'actualBrowserSubmittedEvents':events,'actualBoundPortReadOnly':True,'actualPrerequisiteNavigationDisabled':True,'actualArrayElementEdited':True,'actualSecondTabStaleRevisionRejected':True,'actualPersistentStateAcrossServerRestart':True,'actualDesktopGeometry':desktop,'actualMobileGeometry':mobile_geometry,'actualPageErrors':page_errors,'actualDesktopScreenshotSha256':hashlib.sha256((out/'desktop.png').read_bytes()).hexdigest(),'actualMobileScreenshotSha256':hashlib.sha256((out/'mobile.png').read_bytes()).hexdigest(),'genericInterfaceRendererReused':True,'sourceDerivedNavigationAndForms':True,'actualGeneratedFiles':[{k:f[k] for k in ('path','sha256','language')} for f in candidate['generatedFiles']],'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items() if not isinstance(v,(list,dict))}),flush=True)
