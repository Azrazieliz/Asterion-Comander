"""Qualify original constructive geometry, two measured apertures, and retained spatial edits.
Run against the next exact integrated native host and local Chromium:
  python verify_constructive_revision.py KERNEL CHROMIUM OUT
No external model, network, or original raster input is used.
"""
from pathlib import Path
import json,re,hashlib,base64,subprocess,sys
from playwright.sync_api import sync_playwright
kernel,chrome,out=map(lambda s:Path(s).resolve(),sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
objective='Design a dark geometric composition "Pocket constellation":\nCreate "Frame" from a copper disk with two circular holes arranged across a row. Create "Pin" from a teal triangle. Create "Seal" from a cream diamond. Pin inside an aperture of Frame. Seal inside an aperture of Frame.'
grant={'work':20000,'primitiveWork':1_000_000,'transitions':8,'memoryBytes':96<<20}
q={'operation':'cognition.interact','text':objective,'sourceId':'utterance:'+hashlib.sha256(objective.encode()).hexdigest(),'objectiveAnalysisAuthorized':True,'language':'en','grant':grant}
p=subprocess.Popen([str(kernel),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
try:
    for _ in range(50):
        p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r;d=r['result']
        if d['state'] not in ('in_progress','suspended'):break
        q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
finally:p.stdin.close();p.wait()
assert d['state']=='answered' and d['answers']['status']=='original-native-document-created',d.get('blocker')
c=d['answers']['candidate'];assert c['sourceKind']=='constructive-illustration' and not c['actualVisualRenderedInThisRequest'] and not c['externalEffectsAuthorized']
f=c['generatedFiles'][0];file=out/'constructive.html';file.write_text(f['source']);assert hashlib.sha256(file.read_bytes()).hexdigest()==f['sha256']
with sync_playwright() as pw:
 browser=pw.chromium.launch(executable_path=str(chrome),headless=True,args=['--no-sandbox'])
 page=browser.new_page(viewport={'width':1000,'height':750})
 page.add_init_script('window.proofs=[]; document.addEventListener("control-visual-rendered",e=>window.proofs.push(e.detail));')
 page.on('pageerror',lambda e: print('PAGE ERROR',e))
 page.on('console',lambda msg: print('CONSOLE',msg.text) if msg.type=='error' else None)
 page.goto(file.as_uri(),wait_until='load')
 page.wait_for_function('window.proofs.length || document.getElementById("note").textContent.includes("No successful")',timeout=20000)
 print('STATE', page.locator('#state').inner_text())
 reports=page.evaluate('window.proofs')
 assert reports, 'no actual scene'
 before=reports[-1]; print('BEFORE',json.dumps({'pass':before['passMeasuredConstraints'],'relations':before['sourceRelationVerification'],'forms':[(x['name'],x['selectedPixelTopology']) for x in before['generatedFormPrograms']]}))
 assert before['passMeasuredConstraints']
 ids=[x['aperture']['id'] for x in before['sourceRelationVerification']]
 assert len(set(ids))==2
 svgbefore=page.locator('#art svg').inner_html()
 page.locator('#visual-edit').fill('Remove Pin inside an aperture of Frame. Pin left of Frame. Keep Frame fixed.')
 page.locator('button',has_text='Apply revision').click()
 page.wait_for_function('window.proofs.length>1 || document.querySelector("fieldset [role=status]").textContent.length>0',timeout=20000)
 print('EDIT STATUS',page.locator('fieldset [role=status]').inner_text())
 reports=page.evaluate('window.proofs')
 assert len(reports)>1, 'revision withheld'
 after=reports[-1]; print('AFTER',json.dumps({'pass':after['passMeasuredConstraints'],'relations':after['sourceRelationVerification'],'reused':after['originalFormProgramsReused'],'revision':after['retainedRevision']}))
 assert after['passMeasuredConstraints'] and after['originalFormProgramsReused']
 assert before['generatedFormPrograms']==after['generatedFormPrograms']
 assert any(x['op']=='left' for x in after['sourceRelationVerification'])
 page.get_by_role('button',name='Undo',exact=True).click()
 assert page.locator('#art svg').inner_html()==svgbefore
 print('PASS: independently measured nested apertures, multi-object relational revision, retained geometry, and exact undo')
 (out/'assessment.json').write_text(json.dumps({'before':before,'after':after,'exactUndoRestored':True,'kernelSha256':hashlib.file_digest(kernel.open('rb'),'sha256').hexdigest()},indent=2));browser.close()
