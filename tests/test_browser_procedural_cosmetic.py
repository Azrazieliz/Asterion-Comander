"""Actual rule parser and fixed interpreter with an offline DOM boundary.
The pinned source is real; no web requests or physical WebView are exercised.
"""
from pathlib import Path
import tempfile,subprocess,unittest,shutil

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"
NODE=r'''
const vm=require('vm'),fs=require('fs'),assert=require('assert/strict');
class Element{
 constructor(text='',classes=[],children=[]){
  this.textContent=text;this.children=children;this.isConnected=false;
  const set=new Set(classes);
  this.classList={contains:x=>set.has(x),add:x=>set.add(x),remove:x=>set.delete(x)};
 }
 querySelectorAll(s){assert.equal(s,':scope > span');return this.children;}
 appendChild(el){el.isConnected=true;}
 remove(){this.isConnected=false;}
}
const ad=new Element('Sponsored story',['ad']),regular=new Element('Ordinary story',['ad']),
 nested=new Element('', ['card'],[new Element('Ad')]),
 wrong=new Element('', ['card'],[new Element('Regular')]),
 owned=new Element('Sponsored prior marker',['ad','as-proc-fixture']);
const ads=[ad,regular,owned],cards=[nested,wrong],head=new Element(),extra=new Element('Promoted',['extra']);
let observe,scheduled;
const doc={head,documentElement:head,hidden:false,createElement:()=>new Element(),
 querySelectorAll:s=>s==='.ad'?ads:s==='.card'?cards:s==='.extra'?[extra]:[],addEventListener(){},removeEventListener(){}};
const ctx={document:doc,location:{href:'about:blank'},Set,
 MutationObserver:class{constructor(f){observe=f;}observe(){}disconnect(){}},
 setTimeout:f=>{scheduled=f;return 1},clearTimeout:()=>{scheduled=null},addEventListener(){},removeEventListener(){}};
ctx.window=ctx;ctx.__asterionCosmeticV2={generation:1,nodes:[],observer:null,procCleanup:null};
vm.createContext(ctx);
const script=fs.readFileSync(process.argv[2],'utf8'),marker='as-proc-fixture';
assert.equal(vm.runInContext(script,ctx),true);
assert.equal(ad.classList.contains(marker),true);
assert.equal(regular.classList.contains(marker),false);
assert.equal(nested.classList.contains(marker),true);
assert.equal(wrong.classList.contains(marker),false);
const append=fs.readFileSync(process.argv[2]+'.append','utf8');
assert.equal(vm.runInContext(append,ctx),true);
scheduled();
assert.equal(extra.classList.contains(marker),true);
assert.equal(ad.classList.contains(marker),true);
ad.textContent='Ordinary now';
const dynamic=new Element('Sponsored later',['ad']);ads.push(dynamic);
observe();scheduled();
assert.equal(ad.classList.contains(marker),false);
assert.equal(dynamic.classList.contains(marker),true);
ctx.__asterionCosmeticV2.procCleanup();
assert.equal(dynamic.classList.contains(marker),false);
assert.equal(nested.classList.contains(marker),false);
assert.equal(extra.classList.contains(marker),false);
assert.equal(owned.classList.contains(marker),true);
ctx.__asterionCosmeticV2.generation=2;
assert.equal(vm.runInContext(script,ctx),false);
console.log("Fixed DOM interpreter: exact matching, dynamic re-evaluation, ownership cleanup, stale generation passed");
'''
class BrowserProceduralCosmeticTest(unittest.TestCase):
 def test_pinned_rule_subset_and_fixed_dom_interpreter(self):
  java=shutil.which("java");javac=shutil.which("javac");node=shutil.which("node")
  if not java or not node:self.skipTest("JVM and node required")
  compiler=[javac] if javac else [java,"-m","jdk.compiler/com.sun.tools.javac.Main"]
  with tempfile.TemporaryDirectory() as work:
   work=Path(work);script=work/"interpreter.js";test=work/"proof.cjs";test.write_text(NODE)
   subprocess.run([*compiler,"-source","17","-target","17","-d",str(work),
       str(ROOT/"tests/java/com/asterion/control/BrowserProceduralCosmeticProof.java"),
       *map(str,[SRC/(n+".java") for n in ("BrowserCosmeticFilters","BrowserSiteBoundary","BrowserProceduralCosmeticFilters","BrowserProceduralCosmeticScript")])],cwd=ROOT,check=True)
   subprocess.run([java,"-cp",str(work),"com.asterion.control.BrowserProceduralCosmeticProof",str(script)],cwd=ROOT,check=True)
   subprocess.run([node,str(test),str(script)],check=True)
 def test_ordinary_policy_binding(self):
  source=(SRC/"BrowserProtection.java").read_text()
  self.assertIn("procedural.accept(rule)",source)
  self.assertIn("if((exceptions&BrowserNetworkRules.SPECIFIC_HIDE)==0)",source)
  self.assertIn("if(old.procCleanup)old.procCleanup()",source)
  self.assertIn("if(rules.isEmpty()||!visualCurrent(view,page,generation,observed))return;",source)
  self.assertIn("JSONObject.quote(rule.literal())",source)
  self.assertNotIn("eval(",(SRC/"BrowserProceduralCosmeticScript.java").read_text())
if __name__=="__main__":unittest.main()
