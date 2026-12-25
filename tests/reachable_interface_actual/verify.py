"""Generate two interfaces from original pure action sources. All UI checks and
the two held-out workflows are independently authored here and NOT sent to Control.
Host Chromium only; source contracts, not unconstrained natural-language briefs.
Usage: verify.py KERNEL OUTPUT_DIR [CHROMIUM]"""
import functools,hashlib,http.server,json,pathlib,subprocess,sys,threading
from playwright.sync_api import sync_playwright,expect
kernel,out=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:3])
chrome=sys.argv[3] if len(sys.argv)>3 else '/usr/bin/chromium'
out.mkdir(parents=True,exist_ok=True)
def const(v):return {'op':'const','value':v}
def field(k):return {'op':'input','path':'/state/'+k}
def arg(k):return {'op':'input','path':'/arguments/'+k}
def eq(a,b):return {'op':'compare','operator':'eq','args':[a,b]}
def neq(a,b):return {'op':'compare','operator':'ne','args':[a,b]}
def both(a,b):return {'op':'if','condition':a,'then':b,'else':const(False)}
def neg(a):return {'op':'if','condition':a,'then':const(False),'else':const(True)}
def when(k,v):return eq(field(k),const(v))
def rec(**fields):return {'op':'record','fields':fields}
def program(body):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':body}
def action(key,label,guard,step,samples=None):return {'id':key,'label':label,'available':program(guard),'transition':program(step),'argumentExamples':samples or [{}]}
def document(phase,note=None):return rec(phase=const(phase),note=note if note is not None else field('note'))
def assertion(test,next):return {'op':'assert','code':'E_EMPTY_SOURCE_NOTE','condition':test,'value':next}
doc={'title':'Proof desk','objective':'Move an editor’s proof from draft through independent review before releasing it.','sourceRoot':'original-owned-proof-desk','initialState':{'note':'','phase':'blank'},'goalPredicate':program(when('phase','released')),'actions':[
    action('write','Write a proof',when('phase','blank'),assertion(neg(eq(arg('caption'),const(''))),document('draft',arg('caption'))),[{'caption':'Pine'},{'caption':'Cedar'},{'caption':''}]),
    action('review','Send for review',when('phase','draft'),document('review')),
    action('revise','Request revisions',when('phase','review'),document('draft')),
    action('release','Release proof',when('phase','review'),document('released'))]}
def checklist(**items):
    return rec(**{k:items.get(k,field(k)) for k in ('identity','parcel','released')})
active=neg(field('released'))
desk={'title':'Parcel handover','objective':'Record both handover checks in either order before releasing a parcel.','sourceRoot':'original-owned-handover','initialState':{'identity':False,'parcel':False,'released':False},'goalPredicate':program(field('released')),'actions':[
    action('identify','Check identity',both(active,neg(field('identity'))),checklist(identity=const(True))),
    action('match','Match parcel',both(active,neg(field('parcel'))),checklist(parcel=const(True))),
    action('clear','Reopen identity check',both(active,field('identity')),checklist(identity=const(False))),
    action('handover','Hand over parcel',both(active,both(field('identity'),field('parcel'))),checklist(released=const(True)))]}
def invoke(q):
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    r=json.loads(p.stdout.splitlines()[0]);assert r['ok'],r.get('error');return r['result']
candidates=[]
for q in (doc,desk):
    q['operation']='cognition.engineering.interface.reachable';q['grant']={'states':40,'calls':800,'stepsPerCall':4000,'workPerCall':50000,'memoryBytes':64<<20}
    r=invoke(q);dest=out/q['sourceRoot'];dest.mkdir(exist_ok=True)
    for f in r['generatedFiles']:
        path=dest/f['path'];path.parent.mkdir(exist_ok=True,parents=True);path.write_bytes(f['source'].encode());assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256']
    ev=r['evidence'];assert ev['sampledArgumentGraphClosed'] and ev['goalReachableInWitnessGraph'],ev
    (dest/'plan-evidence.json').write_text(json.dumps({'evidence':ev,'interfacePlan':r['interfacePlan']},indent=2));candidates.append(r);print(q['title'],ev,flush=True)
d,h=candidates
assert d['evidence']['distinctSampledStates']==7 and d['evidence']['behavioralPhases']==4 and d['evidence']['actualRejectedOriginalArguments']==1
assert h['evidence']['behavioralPhases']==5 and h['evidence']['distinctSampledStates']==5
class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self,*a):pass
server=http.server.ThreadingHTTPServer(('127.0.0.1',0),functools.partial(Quiet,directory=str(out)));thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
url='http://127.0.0.1:'+str(server.server_port)
def actions(p):return set(p.locator('form[data-action]').evaluate_all('(fs)=>fs.map(f=>f.dataset.action)'))
def click(p,id):p.locator('[data-action="'+id+'"] button').click()
def wait(p,title):expect(p.locator('#heading')).to_have_text(title);expect(p.locator('#work')).to_have_attribute('aria-busy','false')
def metrics(p):
    m=p.evaluate('''()=>({viewport:innerWidth,content:document.documentElement.scrollWidth,buttons:[...document.querySelectorAll("button:not([hidden])")].map(b=>Math.round(b.getBoundingClientRect().height)),primary:document.querySelector(".leading button")?.innerText??null})''')
    assert m['content']<=m['viewport'] and all(h>=44 for h in m['buttons']),m
    return m
report={}
try:
  with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=chrome,args=['--no-sandbox'])
    mobile=browser.new_page(viewport={'width':378,'height':750},is_mobile=True,has_touch=True)
    mobile.goto(url+'/original-owned-proof-desk/');wait(mobile,'Write a proof');assert actions(mobile)=={'write'}
    click(mobile,'write');expect(mobile.locator('#message')).to_contain_text('E_EMPTY_SOURCE_NOTE')
    assert actions(mobile)=={'write'} # failed original transition is not committed
    novel='Proof <unseen> & original';mobile.get_by_label('caption').fill(novel);click(mobile,'write')
    wait(mobile,'Send for review');assert actions(mobile)=={'review'}
    click(mobile,'review');wait(mobile,'Choose your next step');assert actions(mobile)=={'release','revise'}
    click(mobile,'revise');wait(mobile,'Send for review');click(mobile,'review');wait(mobile,'Choose your next step')
    click(mobile,'release');wait(mobile,'Goal reached');assert not actions(mobile)
    expect(mobile.locator('#facts')).to_contain_text(novel);mobile.locator('#back').click();wait(mobile,'Choose your next step');assert actions(mobile)=={'release','revise'}
    report['document']=metrics(mobile);mobile.screenshot(path=str(out/'proof-mobile.png'))
    # A fresh reroute never demonstrated to the planner: matching before checking,
    # reopening identity and then finishing; no supplied UI navigation.
    desktop=browser.new_page(viewport={'width':1100,'height':720})
    desktop.goto(url+'/original-owned-handover/');wait(desktop,'Choose your next step');assert actions(desktop)=={'identify','match'}
    click(desktop,'match');wait(desktop,'Check identity');assert actions(desktop)=={'identify'}
    click(desktop,'identify');wait(desktop,'Choose your next step');assert actions(desktop)=={'clear','handover'}
    report['parcel']=metrics(desktop);assert report['parcel']['primary']=='Hand over parcel';desktop.screenshot(path=str(out/'handover-desktop.png'))
    click(desktop,'clear');wait(desktop,'Check identity');click(desktop,'identify');wait(desktop,'Choose your next step');click(desktop,'handover');wait(desktop,'Goal reached')
    assert not actions(desktop);expect(desktop.locator('#facts')).to_contain_text('true')
    # Guard enforcement is in the actual runtime too; not just hidden buttons.
    blocked=desktop.evaluate("""async()=>{const {apply}=await import('./engine.mjs'),{default:m}=await import('./model.mjs');try{apply(m.initial,3,{});return false}catch(e){return String(e.message).includes('unavailable')}}""");assert blocked
    browser.close()
finally:server.shutdown();server.server_close();thread.join(2)
result={'actualHostChromiumWorkflows':2,'originalScreenMapsSupplied':0,'actualSourceGuardRejectedPrematureEffect':True,'actualFailurePreservedState':True,'actualUnseenTextPreserved':True,'actualUndo':True,'mobileAndDesktopMetrics':report,'androidDeviceExecuted':False,'unrestrictedUiOrProductInventionEstablished':False}
(out/'assessment.json').write_text(json.dumps(result,indent=2));print(json.dumps(result),flush=True)
