"""Actual Chromium-rendered interface before/after native Elysium feedback.
Only this isolated local fixture is changed, not any user app or repository."""
import pathlib,subprocess,sys,json,hashlib
from playwright.sync_api import sync_playwright
repo=pathlib.Path(__file__).resolve().parents[2];kernel=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]).resolve();out.mkdir(parents=True,exist_ok=True);jar=pathlib.Path(sys.argv[3]).resolve();browser_path=sys.argv[4] if len(sys.argv)>4 else '/usr/bin/chromium'
html='''<!doctype html><meta charset="utf-8"><style>body{margin:0;background:#f8fafc;color:#17233b;font-family:Arial,sans-serif;}h1{margin:32px 36px;font-size:30px}main{display:flex;gap:40px;margin:58px 50px}button{border:0;border-radius:4px;width:340px;height:80px;background:#E7E7E7;font:700 26px Arial,sans-serif;}#low{color:#AAAAAA}#high{color:#171717}</style><h1>Review workspace</h1><main><button id="low">Archive item</button><button id="high">Review notes</button></main>'''
def render(path,change=None):
 with sync_playwright() as pw:
  browser=pw.chromium.launch(executable_path=browser_path,headless=True,args=['--no-sandbox','--disable-dev-shm-usage'])
  page=browser.new_page(viewport={'width':840,'height':430},device_scale_factor=1)
  page.set_content(html)
  if change:page.locator('#low').evaluate('(e,c)=>e.style.color=c',change)
  page.screenshot(path=str(path))
  oracle=page.evaluate("""()=>Object.fromEntries(['low','high'].map(id=>{let e=document.getElementById(id),r=e.getBoundingClientRect(),s=getComputedStyle(e);return[id,{bounds:[r.left,r.top,r.right,r.bottom],fg:s.color,bg:s.backgroundColor}]}))""")
  browser.close();return oracle
def run(raster,report):
 subprocess.run([sys.executable,str(repo/'tests/elysium_screen_actual/verify.py'),str(kernel),str(raster),str(report),str(jar),'InterfaceFeedbackHarness'],check=True,timeout=240)
 return json.loads(report.read_text())
def candidates(result):return [c for source in result['answers']['sourceAudits'] for c in source['candidates']]
def locate(result,box):
 found=[c for c in candidates(result) if c['sampleBounds'][0]>=box[0] and c['sampleBounds'][2]<=box[2] and c['sampleBounds'][1]>=box[1] and c['sampleBounds'][3]<=box[3]]
 assert found,('actual raster candidate not found',box,candidates(result));return min(found,key=lambda c:c['measuredContrast'])
before=out/'before.png';after=out/'after.png';oracle_before=render(before);first=run(before,out/'before-result.json')
low=locate(first,oracle_before['low']['bounds']);high=locate(first,oracle_before['high']['bounds'])
assert low['measuredContrast']<4.5 and high['measuredContrast']>4.5,(low,high)
proposal=low['proposedColorAlternative'];assert proposal['predictedContrast']>=4.5
oracle_after=render(after,proposal['proposedForeground']);second=run(after,out/'after-result.json');changed=locate(second,oracle_after['low']['bounds']);assert changed['measuredContrast']>low['measuredContrast']+1.5
# Run same shared native engine with both exact independently rendered sources.
p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'memoryBytes':768<<20,'work':50000,'steps':50000,'transitions':20}
q={'operation':'cognition.interact','text':'Compare the interface revision readability and quality.','sourceId':'utterance:'+hashlib.sha256(b'actual interface comparison').hexdigest(),'objectiveAnalysisAuthorized':True,'language':'en','grant':grant,'reviewedSources':[first['source'],second['source']]}
for _ in range(150):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
 if d['state'] not in ('suspended','in_progress'):break
 q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
p.stdin.close();p.wait();a=d['answers'];assert a['status']=='visual-interface-feedback' and len(a['comparisonCandidates'])>=2
assert any(c['contrastDelta']>1.5 for c in a['comparisonCandidates'])
report={'actualChromiumRenderedBeforeAndAfter':True,'independentDomColorAndBoundsBefore':oracle_before,'independentDomColorAndBoundsAfter':oracle_after,'actualOriginalLowContrast':low,'actualOriginalHighContrast':high,'nativeSuggestedForegroundAppliedToIsolatedFixture':proposal,'actualRevisedContrast':changed,'nativeComparison':a['comparisonCandidates'],'actualRevisedContrastMetReference':changed['measuredContrast']>=4.5,'sameSharedElysiumVisualAndNativePipeline':True,'actualUserFacingQualityEstablished':False,'originalProjectSourceModified':False,'physicalAndroidExecution':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print('actual Chromium-rendered interface -> native Elysium visual feedback -> applied minimal color correction -> actual second screenshot -> native observed improvement')
