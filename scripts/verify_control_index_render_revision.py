#!/usr/bin/env python3
"""Actual Chromium geometry -> native generic layout correction -> actual
render and behavior evaluation. Native receives metrics and exact source pins,
not implementation instructions."""
import argparse,pathlib,json,sys,subprocess
from playwright.sync_api import sync_playwright
from verify_control_index_invention import CASES,sha,write,materialize,load_catalog,browser_eval
def measure(root,result,case,chromium):
 pins=materialize(root,result["generatedFiles"]);catalog=load_catalog(root)();catalog.put("alpha",case["data"][0]);catalog.put("beta",case["data"][1]);store=root/"measured.catalog";catalog.save(store)
 server=subprocess.Popen([sys.executable,str(root/"server.py"),"--store",str(store),"--port","0"],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
 try:
  port=int(server.stdout.readline().strip());url=f"http://127.0.0.1:{port}/"
  with sync_playwright()as pw:
   browser=pw.chromium.launch(executable_path=chromium,args=["--no-sandbox"]);page=browser.new_page(viewport={"width":1200,"height":850});page.goto(url);page.wait_for_function("document.querySelectorAll('.record').length===2")
   def geometry():
    return page.evaluate("""() => {
      const cards=[...document.querySelectorAll('.record')],ratios=[];
      for(const card of cards){const width=card.getBoundingClientRect().width;for(const field of card.querySelectorAll('.field span')){const range=document.createRange();range.selectNodeContents(field);ratios.push(Math.min(1,range.getBoundingClientRect().width/width));}}
      return {layout:document.documentElement.dataset.layout,width:innerWidth,documentWidth:document.documentElement.scrollWidth,
       recordWidth:Math.min(...cards.map(e=>e.getBoundingClientRect().width)),meanRecordHeight:cards.reduce((n,e)=>n+e.getBoundingClientRect().height,0)/cards.length,
       maxFieldTextWidthRatio:Math.max(...ratios),buttonMinimum:Math.min(...[...document.querySelectorAll('button:not([hidden])')].filter(e=>e.getBoundingClientRect().height>0).map(e=>e.getBoundingClientRect().height)),
       primaryContrast:(()=>{const lum=s=>{const c=s.match(/\\d+/g).slice(0,3).map(v=>{const n=Number(v)/255;return n<=.04045?n/12.92:((n+.055)/1.055)**2.4;});return .2126*c[0]+.7152*c[1]+.0722*c[2]};const e=document.querySelector('#new-record'),a=lum(getComputedStyle(e).color),b=lum(getComputedStyle(e).backgroundColor);return(Math.max(a,b)+.05)/(Math.min(a,b)+.05)})()}
    }""")
   desktop=geometry();page.screenshot(path=str(root/"desktop.png"),full_page=True);page.set_viewport_size({"width":390,"height":844});mobile=geometry();page.screenshot(path=str(root/"mobile.png"),full_page=True);browser.close()
  return {"actualChromiumRendered":True,"mechanismDigest":result["mechanismDigest"],"sourcePins":pins,"desktop":desktop,"mobile":mobile,"screenshotSha256":{"desktop":sha((root/"desktop.png").read_bytes()),"mobile":sha((root/"mobile.png").read_bytes())}}
 finally:server.terminate();server.wait(timeout=10)
def native(kernel,result,evidence):
 req={"operation":"cognition.engineering.interface.revise","interface":result,"renderEvidence":evidence,"grant":{"memoryBytes":128<<20}}
 with subprocess.Popen([str(kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p:
  p.stdin.write(json.dumps(req)+"\n");p.stdin.flush();r=json.loads(p.stdout.readline())
 assert r["ok"],r
 return r["result"]
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--original",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--chromium",required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True);reports={}
 for name in ("media","project"):
  case=CASES[name]
  prior=json.loads((a.original/(name+"-case")/name/"native.json").read_text());root=a.out/name;before=root/"before";before.mkdir(parents=True,exist_ok=True);ev=measure(before,prior,case,a.chromium);write(root/"render-evidence.json",ev)
  revised=native(a.kernel,prior,ev);write(root/"native-revision.json",revised)
  assert revised["actualPriorRenderObserved"]and not revised["revisedRenderObserved"]and not revised["sourceMechanismChanged"]and revised["mechanismDigest"]==prior["mechanismDigest"]and revised["androidCandidate"]==prior["androidCandidate"]
  changed=[x["path"]for x in revised["sourceChanges"]];assert changed==(["web/style.css"]if name=="project"else [])
  after=root/"after";after.mkdir();new=measure(after,revised,case,a.chromium)
  assert new["desktop"]["documentWidth"]==new["desktop"]["width"]and new["mobile"]["documentWidth"]==new["mobile"]["width"]
  assert new["desktop"]["primaryContrast"]>=4.5 and new["mobile"]["buttonMinimum"]>=44
  if name=="project":assert new["desktop"]["meanRecordHeight"]<ev["desktop"]["meanRecordHeight"]*.85,(new,ev)
  else:assert new["desktop"]["meanRecordHeight"]==ev["desktop"]["meanRecordHeight"]
  interaction=root/"revised-interaction";interaction.mkdir();materialize(interaction,revised["generatedFiles"]);actual=browser_eval(interaction,case,a)
  reports[name]={"actualPriorRender":ev,"nativeRevisionReasons":revised["renderDerivedRevisionReasons"],"nativeSourceChanges":revised["sourceChanges"],"actualRevisedRender":new,"actualRevisedInteraction":actual,"originalAndroidSourcesUnchanged":True}
  print(json.dumps({"case":name,"beforeHeight":ev["desktop"]["meanRecordHeight"],"afterHeight":new["desktop"]["meanRecordHeight"],"changed":changed,"actualInteraction":True}),flush=True)
 write(a.out/"assessment.json",{"schema":"asterion.control.record-index-render-revision-assessment/1","cases":reports,"actualPriorRendered":True,"actualNativeRevision":True,"actualRevisedRendered":True,"generalUserFacingQualityEstablished":False,"androidDeviceExecuted":False})
if __name__=="__main__":main()
