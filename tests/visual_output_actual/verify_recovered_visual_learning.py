"""Fresh qualification of the reconstructed visual learning, replay and active experiment.
The December 25 historical receipts were lost; this intentionally produces new evidence.
Run only once against the next exact integrated native host and local Chromium.
Args: KERNEL CHROMIUM OUT
"""
from pathlib import Path
import math,json,hashlib,subprocess,sys
from PIL import Image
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
 c=d['answers']['candidate'];assert not c['actualVisualRenderedInThisRequest'] and not c['externalEffectsAuthorized'];f=c['generatedFiles'][0];path=out/(name+'.html');path.write_text(f['source']);assert hashlib.sha256(path.read_bytes()).hexdigest()==f['sha256'];return path
colors={'heather':(132,47,105),'reed':(24,128,116)}
def original(row,world):
 center=38+6*row[world];side=20+8*math.sqrt(row['load']);mask=Image.new('1',(128,128));p=mask.load()
 for y in range(128):
  for x in range(128):
   u=(x+.5-center)/side+.5;v=(y+.5-64)/side+.5
   if 0<=u<=1 and 0<=v<=1:p[x,y]=(not(.3<u<.65 and v<.55) and not(u>.74 and v>.70)) if row['contour']=='fern' else (abs(u-.5)*1.1+abs(v-.5)<=.575 and not(.39<u<.61 and .39<v<.61))
 im=Image.new('RGB',(128,128),'white');im.paste(colors[row['batch']],(0,0,128,128),mask=mask);return im,mask
raw=[(1,1,'fern','heather'),(2,4,'slate','reed'),(3,9,'fern','reed'),(4,16,'slate','heather'),(5,16,'fern','heather'),(6,1,'slate','reed'),(7,4,'fern','reed'),(8,9,'slate','heather')]
row=lambda a:{'drift':a[0],'shadow':a[0],'load':a[1],'contour':a[2],'batch':a[3]}
refs=[row(a)for a in raw];targets=[row((3.5,6,'slate','reed')),row((6.5,12,'fern','heather'))];fields=list(refs[0])
text='Learn the visual notation titled "Delta specimens" from my reference glyphs and draw the new records:\nreference | '+' | '.join(fields)+'\n'+'\n'.join(' | '.join([('reference '+str(i+1) if i<len(raw)else '?'),*[str(r[k])for k in fields]]) for i,r in enumerate(refs+targets))
first=generate(text,'learn');sources=[]
for i,x in enumerate(refs):
 assert original(x,'drift')[0].tobytes()==original(x,'shadow')[0].tobytes();f=out/f'own-{i+1}.png';original(x,'drift')[0].save(f);sources.append(f)
def output_mask(p,i,expected,world):
 data=p.locator('[data-glyph-tile="'+str(i)+'"]').evaluate("""async el=>{const x=el.cloneNode(true);for(const [k,v]of Object.entries({x:0,y:0,width:128,height:128}))x.setAttribute(k,v);const u=URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(x)],{type:'image/svg+xml'}));try{const im=new Image();im.src=u;await im.decode();const c=document.createElement('canvas');c.width=c.height=128;const ctx=c.getContext('2d');ctx.drawImage(im,0,0);return Array.from(ctx.getImageData(0,0,128,128).data);}finally{URL.revokeObjectURL(u);}}""")
 predicted=Image.frombytes('RGBA',(128,128),bytes(data)).convert('RGB');truth,mm=original(expected,world);pig=colors[expected['batch']];z=predicted.load();hit=union=0
 for y in range(128):
  for x in range(128):
   near=sum((z[x,y][i]-pig[i])**2 for i in range(3))<80**2;m=bool(mm.getpixel((x,y)));hit+=near and m;union+=near or m
 return hit/union,predicted,truth
seen=[];opts={'executable_path':str(chrome),'args':['--no-sandbox','--disable-dev-shm-usage']}
def page(b,path):
 p=b.new_page(viewport={'width':680,'height':1000},accept_downloads=True);p.on('request',lambda r:seen.append(r.url)if r.url.startswith(('http:','https:'))else None);p.add_init_script("document.addEventListener('control-visual-rendered',e=>{window.score=e.detail;document.documentElement.dataset.judge='ok';if(e.detail.latestExplicitOriginalExperiment)document.documentElement.dataset.revised='yes';});document.addEventListener('control-visual-unresolved',e=>{window.gap=e.detail;document.documentElement.dataset.judge='no';});");p.goto(path.as_uri());return p
result={'historicalProofReused':False,'originalTargetImagesSuppliedToControl':False}
with sync_playwright()as api:
 b=api.chromium.launch(**opts);p=page(b,first)
 for i,f in enumerate(sources):p.locator('input[type=file]').nth(i).set_input_files(f)
 p.locator('html[data-judge]').wait_for(state='attached',timeout=20000);assert p.evaluate('document.documentElement.dataset.judge')=='ok',p.evaluate('window.gap')
 a=p.evaluate('window.score');assert {x['field']for x in a['learnedRules']['x']}=={'drift','shadow'};assert {x['field']for x in a['learnedRules']['pigment']}=={'batch'};assert {x['field']for x in a['learnedRules']['shape']}=={'contour'}
 result['heldMarks']=[]
 for i,rec in enumerate(targets):
  score,pred,truth=output_mask(p,i,rec,'drift');assert score>.88;pred.save(out/f'predicted-{i}.png');truth.save(out/f'held-{i}.png');result['heldMarks'].append(score)
 with p.expect_download() as save:p.locator('#save-grammar').click()
 frozen=out/'selected-notation.json';save.value.save_as(frozen);m=json.loads(frozen.read_text());b.close()
 pin=hashlib.sha256(frozen.read_bytes()).hexdigest();target={'drift':7,'shadow':2,'load':9,'contour':'slate','batch':'heather'}
 goal='Apply my saved visual notation sha256 '+pin+' to these new records:\n'+' | '.join(fields)+'\n'+' | '.join(map(str,target.values()));fresh=generate(goal,'fresh-replay')
 result['worlds']={};b=api.chromium.launch(**opts);plans=[]
 for world in ('drift','shadow'):
  z=page(b,fresh);assert z.locator('input[type=file]').count()==1;z.locator('#notation-file').set_input_files(frozen);z.locator('html[data-judge]').wait_for(state='attached',timeout=15000);assert z.evaluate('document.documentElement.dataset.judge')=='ok',z.evaluate('window.gap')
  a=z.evaluate('window.score');plan=a['activeExperimentProposal'];assert not a['originalPixelsObservedInThisOpen'] and a['outputRecords'][0]['projected'] is None and plan['row'] not in refs and plan['row']!=target;plans.append(plan['row'])
  probe=out/(world+'-probe.png');original(plan['row'],world)[0].save(probe);z.locator('#contrast-source').set_input_files(probe);z.locator('html[data-revised="yes"]').wait_for(state='attached',timeout=15000);v=z.evaluate('window.score');assert [r['field']for r in v['learnedRules']['x']]==[world];score,pred,truth=output_mask(z,0,target,world);assert score>.88
  pred.save(out/(world+'-prediction.png'));truth.save(out/(world+'-held.png'));result['worlds'][world]={'actualCenterX':v['outputRecords'][0]['projected']['x'],'independentIoU':score,'probe':plan,'receipt':v['latestExplicitOriginalExperiment']};z.close()
 assert plans[0]==plans[1] and not seen;b.close()
result['kernelSha256']=hashlib.file_digest(kernel.open('rb'),'sha256').hexdigest();result['httpRequests']=seen;(out/'assessment.json').write_text(json.dumps(result,indent=2));print('PASS: new actual visual learning and counterfactual probe qualification',result['heldMarks'])
