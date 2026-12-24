#!/usr/bin/env python3
"""Actual Chromium layout and behavior assessment of native-generated UI files.
Independent author cases are loaded after generation. No external service."""
import argparse,functools,hashlib,http.server,json,pathlib,re,tempfile,threading,os
from playwright.sync_api import sync_playwright
from verify_control_invented_mechanisms import check as independent_check
def sha(x):return hashlib.sha256(x).hexdigest()
class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self,*a):pass
def contrast(fg,bg):
    def lum(s):
        vals=[int(x)/255 for x in re.findall(r'\d+',s)[:3]]
        if len(vals)!=3:return 0
        vals=[x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in vals]
        return .2126*vals[0]+.7152*vals[1]+.0722*vals[2]
    a,b=lum(fg),lum(bg);return (max(a,b)+.05)/(min(a,b)+.05)
def inspect(page):
    return page.evaluate("""() => {
      const shown=e=>!!(e.offsetWidth||e.offsetHeight||e.getClientRects().length);
      const controls=[...document.querySelectorAll('button,input,select')].filter(shown).map(e=>({id:e.id||e.getAttribute('aria-label')||e.textContent,height:Math.round(e.getBoundingClientRect().height),width:Math.round(e.getBoundingClientRect().width)}));
      const b=document.getElementById('solve'),r=b.getBoundingClientRect(),s=getComputedStyle(b);
      return {viewport:{width:innerWidth,height:innerHeight},documentWidth:document.documentElement.scrollWidth,primaryVisibleInitial:r.top>=0&&r.bottom<=innerHeight,primaryColor:s.color,primaryBackground:s.backgroundColor,controls,heading:document.querySelector('h1').textContent,layout:document.querySelector('.workspace')?'persistent-split-workspace':'focused-stages-plus-result',labels:[...document.querySelectorAll('input,select')].filter(shown).every(e=>!!document.querySelector('label[for="'+e.id+'"]'))}
    }""")
def add_problem(page,plan,case):
    p=case['problem'];kind=plan['informationStructure'];field=plan['variableField']
    for value in p[field]:
        if kind=='ordered-sequence':page.locator('#member-name').fill(value)
        else:
            page.locator('#member-name').fill(value['id']);page.locator('#member-domain').fill(', '.join(map(str,value['domain'])))
        page.locator('#add-member').click()
    if page.locator('[data-nav="relations"]').count():page.locator('[data-nav="relations"]').click()
    for rel in plan['relations']:
        for edge in p[rel['field']]:
            page.locator('#relation-type').select_option(rel['field'])
            for spec in rel['arguments']:
                control=page.locator('#'+spec['field']);value=edge[spec['field']]
                if spec['kind']=='member-id' or spec['valueKind']=='boolean':control.select_option(str(value).lower() if isinstance(value,bool) else str(value))
                else:control.fill(str(value))
            page.locator('#add-relation').click()
def result_check(page,plan,case,contract):
    expected=case['expectedSatisfiable'];p=case['problem'];kind=plan['informationStructure']
    page.locator('#solve').click()
    if expected is False:
        page.locator('#status[data-state="error"]').wait_for(timeout=45000)
        assert page.locator('#status').inner_text().startswith('No feasible'),page.locator('#status').inner_text()
        return
    page.locator('#status[data-state="success"]').wait_for(timeout=45000)
    if kind=='ordered-sequence':
        order=page.locator('.step-text').all_text_contents()
        assert len(order)==len(p['items']) and set(order)==set(p['items'])
        for edge in p['before']:assert order.index(edge['left'])<order.index(edge['right'])
    else:
        rows=page.locator('.assignment-card').all()
        def decode(value):
            if plan.get('memberDomainKind') in ('integer','unsignedInteger'):return int(value)
            if plan.get('memberDomainKind')=='number':return float(value)
            if plan.get('memberDomainKind')=='boolean':return value=='true'
            return value
        generated={'ok':True,'assignment':[{'id':r.locator('b').inner_text(),'value':decode(r.locator('.assigned').inner_text())}for r in rows]}
        independent_check(contract,case,generated)
def main():
    a=argparse.ArgumentParser();a.add_argument('work',type=pathlib.Path);a.add_argument('held',type=pathlib.Path);a.add_argument('--report',type=pathlib.Path,required=True);a.add_argument('--screens',type=pathlib.Path,required=True);args=a.parse_args()
    args.screens.mkdir(parents=True,exist_ok=True);data=json.loads(args.work.read_text());held=json.loads(args.held.read_text());results=[]
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path=os.environ.get('CONTROL_CHROMIUM_BINARY','/usr/bin/chromium'),args=['--no-sandbox','--disable-dev-shm-usage','--disable-background-networking'])
        for generated in data:
            plan=generated['interfacePlan'];contract=generated['mechanismContract'];mode=contract['domainMode']
            symbol=next((p['sourceIdentity']['entry']['symbol']for p in contract['predicates']if p['quantifier']=='owned-program-relation'),None)
            group=next(g for g in held['groups']if g['domainMode']==mode and g.get('predicateSourceSymbol')==symbol and (g.get('objective') is None or g['objective']==generated['originalObjective']));cases=json.loads(json.dumps(group['cases']))
            if group.get('relationPlaceholder'):
                field=next(p['relationField']for p in contract['predicates']if p['quantifier']=='owned-program-relation')
                for case in cases:case['problem'][field]=case['problem'].pop(group['relationPlaceholder'])
            good=next(c for c in cases if c['expectedSatisfiable'] is True);bad=next(c for c in cases if c['expectedSatisfiable'] is False)
            with tempfile.TemporaryDirectory(prefix='control-interface-') as tmp:
                directory=pathlib.Path(tmp)
                for f in generated['generatedFiles']:
                    raw=f['source'].encode();assert sha(raw)==f['sha256'];path=directory/f['path'];assert path.parent==directory;path.write_bytes(raw)
                handler=functools.partial(Quiet,directory=str(directory));server=http.server.ThreadingHTTPServer(('127.0.0.1',0),handler)
                thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
                url=f'http://127.0.0.1:{server.server_port}/index.html'
                error=[]
                context=browser.new_context(viewport={'width':1280,'height':900})
                page=context.new_page();page.on('pageerror',lambda e:error.append(str(e)))
                page.goto(url);page.locator('#member-name').wait_for()
                initial=inspect(page);add_problem(page,plan,good);result_check(page,plan,good,contract)
                desktop=inspect(page)
                stem=generated['originalMechanismDigest'][:12];screenshot=args.screens/(stem+'-desktop.png');page.screenshot(path=str(screenshot),full_page=True)
                count=page.locator('#member-count').inner_text()
                page.reload();page.locator('#member-name').wait_for();assert page.locator('#member-count').inner_text()==count
                page.set_viewport_size({'width':390,'height':844});page.reload();page.locator('#member-name').wait_for()
                mobile=inspect(page);result_check(page,plan,good,contract);mobile_result=inspect(page)
                shot_mobile=args.screens/(stem+'-mobile.png');page.screenshot(path=str(shot_mobile),full_page=True)
                context.close()
                context=browser.new_context(viewport={'width':390,'height':844});page=context.new_page();page.on('pageerror',lambda e:error.append(str(e)))
                page.goto(url);page.locator('#member-name').wait_for();add_problem(page,plan,bad);result_check(page,plan,bad,contract)
                context.close();server.shutdown();server.server_close()
                for metrics in [initial,desktop,mobile,mobile_result]:
                    metrics['contrastRatio']=contrast(metrics['primaryColor'],metrics['primaryBackground'])
                    metrics['overflowPx']=max(0,metrics['documentWidth']-metrics['viewport']['width'])
                    metrics['smallControls']=[c for c in metrics['controls'] if c['height']<44]
                    assert metrics['layout']==plan['layout'],metrics
                assert not error,error
                results.append({'mechanismDigest':generated['originalMechanismDigest'],'actualChromiumRendered':True,'sourcePins':{f['path']:f['sha256'] for f in generated['generatedFiles']},'layout':plan['layout'],'title':plan['title'],'desktop':desktop,'mobile':mobile,'mobileAfterSolve':mobile_result,'initial':initial,
                    'feasibleIndependentCase':good['id'],'infeasibleIndependentCase':bad['id'],'actualAsyncComputationObserved':True,'persistenceObserved':True,'screenshots':{'desktop':{'path':screenshot.name,'sha256':sha(screenshot.read_bytes())},'mobile':{'path':shot_mobile.name,'sha256':sha(shot_mobile.read_bytes())}}})
        browser.close()
    report={'schema':'asterion.control.interface-render-assessment/1','sourceWorkSha256':sha(args.work.read_bytes()),'developerAuthoredHeldSha256':sha(args.held.read_bytes()),'actualChromiumRendered':True,'results':results,'androidDeviceExecuted':False,'userFacingQualityEstablished':False}
    args.report.write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
    print(json.dumps({'interfaces':len(results),'layouts':[r['layout'] for r in results],'behaviorChecks':2*len(results),'renderInspections':4*len(results),'overflow':[r['mobile']['overflowPx'] for r in results],'smallControls':[len(r['mobile']['smallControls']) for r in results],'primaryVisibleInitially':[r['mobile']['primaryVisibleInitial'] for r in results],'ok':True}))
if __name__=='__main__':main()
